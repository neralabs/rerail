//! randomforest.h and randomforest.cc, in Rust.
//!
//! Mathieu Marquis Bolduc, 11 March 2016; Jeremy Barnes. Copyright (c) 2016 mldb.ai inc. This file is part of
//! MLDB. Apache-2.0 (see the LICENSE at `forest/src/mldb/`).
//!
//! Optimized random forest algorithm for dense data and binary classification.
//!
//! Here so far: `compareTrees`; `PartitionData` and its recursive training (`train`: the best split over every
//! feature, the rows split, each side trained; `split`, re-indexing when the example numbers are sparse), and the
//! partitioned trainer that runs on the device: `FeatureSamplingTrainerKernel` (the rows decoded on the device, the
//! bucket data moved there once) and `FeatureSamplingTrainerPartition` (the device memory pools; per tree, `init`
//! fills the training info and the root's buckets, `scheduleTraining` enqueues every depth's kernels with no wait
//! between them and copies the results out, and `finish` awaits them and builds the tree from the splits),
//! `trainPartitionedEndToEnd`, `PartitionData::trainPartitioned` and `trainMultipleSamplings`, and
//! `reweightAndCompact` (a bag's rows and buckets).
//!
//! The device is Metal (the shared device); upstream's choice among OpenCL, Metal, the CPU and the comparing `MULTI`
//! runtime is not kept, nor the `DEBUG_RF_KERNELS` checks of each kernel against the host (the grid kernels' test
//! makes them), nor the timings. The device trains every level while the tree's width (its active partitions)
//! fits its partitions and the levels' splits fit its pool; before a level that would not, it stops
//! (`TREE_DEPTH_STATUS_STOPPED`), and the tree continues on the host's partitioned trainer from the partitions the
//! device left, each tree from its own copy of them. Upstream's continuation was behind an early return (the tree
//! came back unfinished), and the device ran every level, dropping the partitions past its width, unread. Training below the root (`depth != 0`) goes to the CPU's partitioned trainer, as
//! upstream. The recursive trainer's sides are trained one after the other, as upstream (`singleThreadOnly`); the
//! trees of `trainMultipleSamplings` in parallel.

use rerail_context::CarriedExt;
use crate::compute_kernel_grid::ComputeKernelArgument::{self, Buffer as B, Float, Int};
use crate::device::{alloc_uninitialized_array_sync, transfer_to_device_immutable, transfer_to_host_sync, ComputeEvent, ComputeQueue};
use crate::dataset_feature_space::DatasetFeatureSpace;
use crate::memory_region::FrozenMemoryRegionT;
use crate::compute_kernel_grid::{GridComputeKernelSpecialization, GridLaunchPlan};
use crate::randomforest_kernels_metal::kernel;
use crate::bucket::{BucketList, WritableBucketList};
use crate::memory_region::{MappedSerializer, MemorySerializer};
#[cfg(test)]
use crate::randomforest_recursive::test_all;
use crate::randomforest_recursive::{extract_tree, side_of, split_and_recurse_partitioned};
use crate::randomforest_types::*;
use crate::tree::{Ptr, Tree};
use crate::device::Buffer;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

static KERNEL_PROFILE_ON: AtomicBool = AtomicBool::new(false);

#[derive(Default, Clone, Debug)]
pub struct ForestProfileSnapshot {
    /// `(kernel_name, depth)` -> `(calls, gpu_seconds, wall_seconds)`
    pub kernels: BTreeMap<(&'static str, u32), (u64, f64, f64)>,
    pub trees_total: u64,
    pub trees_host_continued: u64,
    pub host_continue_s: f64,
    pub flat_build_s: f64,
    pub device_depth_sum: u64,
    pub active_parts_at_stop_sum: u64,
}

static KERNEL_PROFILE: Mutex<Option<ForestProfileSnapshot>> = Mutex::new(None);

pub fn set_kernel_profiling(on: bool) {
    if on {
        *KERNEL_PROFILE.lock().unwrap() = Some(ForestProfileSnapshot::default());
    }
    KERNEL_PROFILE_ON.store(on, Ordering::SeqCst);
}

pub fn take_kernel_profile() -> ForestProfileSnapshot {
    KERNEL_PROFILE_ON.store(false, Ordering::SeqCst);
    KERNEL_PROFILE.lock().unwrap().take().unwrap_or_default()
}

fn record_kernel(name: &'static str, depth: u32, gpu_s: f64, wall_s: f64) {
    if let Ok(mut g) = KERNEL_PROFILE.lock()
        && let Some(ref mut snap) = *g
    {
        let e = snap.kernels.entry((name, depth)).or_default();
        e.0 += 1;
        e.1 += gpu_s;
        e.2 += wall_s;
    }
}
use std::fmt::Write;
use std::sync::Arc;

/// Compares the subtrees at `left` (in `lt`) and `right` (in `rt`): true when they are the same; the differences
/// are written to `stream`.
pub fn compare_trees(lt: &Tree, left: Ptr, rt: &Tree, right: Ptr, index: PartitionIndex, fs: &DatasetFeatureSpace, stream: &mut String) -> bool {
    let depth = index.depth();
    let summary = |t: &Tree, p: Ptr| -> String {
        if !p.is_some() {
            return "null".into();
        }
        let pred = t.pred(p);
        let mut r = format!("ex={} pred={} {}", t.examples(p), pred.first().unwrap_or(&0.0), pred.get(1).unwrap_or(&0.0));
        if let Some(n) = t.node(p) {
            let _ = write!(r, " z={:.12} {} {:?} {} ex {}:{}", n.z, fs.print_feature(n.split.feature()), n.split.op(), n.split.split_val(), t.examples(n.child_false) as i32, t.examples(n.child_true) as i32);
        }
        r
    };
    let do_print = |stream: &mut String| -> bool {
        let _ = writeln!(stream, "difference at depth {depth} index {index}\n  rec:  {}\n  part: {}", summary(lt, left), summary(rt, right));
        false
    };
    let mut different = false;
    if lt.pred(left) != rt.pred(right) {
        let _ = writeln!(stream, "different predictions at depth {depth} index {index}: {:?} vs {:?}", lt.pred(left), rt.pred(right));
        different = true;
    }
    if lt.examples(left) != rt.examples(right) {
        let _ = writeln!(stream, "different examples at depth {depth} index {index}: {} vs {}", lt.examples(left), rt.examples(right));
        different = true;
    }
    match (lt.node(left), rt.node(right)) {
        (Some(l), Some(r)) => {
            if l.split != r.split || l.split_subset != r.split_subset {
                let _ = writeln!(stream, "different split: {:?} {:?} vs {:?} {:?}", l.split, l.split_subset, r.split, r.split_subset);
                different = true;
            }
            if l.z != r.z {
                let _ = writeln!(stream, "different z: {} vs {}", l.z, r.z);
                different = true;
            }
            if !different {
                if !compare_trees(lt, l.child_true, rt, r.child_true, index.left_child(), fs, stream) {
                    let _ = writeln!(stream, "different left");
                    return do_print(stream);
                }
                if !compare_trees(lt, l.child_false, rt, r.child_false, index.right_child(), fs, stream) {
                    let _ = writeln!(stream, "different right");
                    return do_print(stream);
                }
            }
            if different { do_print(stream) } else { true }
        }
        _ if left.is_leaf() && right.is_leaf() => {
            // Already compared.
            if different { do_print(stream) } else { true }
        }
        _ => {
            let _ = writeln!(stream, "different type at depth {depth}");
            do_print(stream)
        }
    }
}

/// Holds the set of data for a partition of a decision tree.
#[derive(Clone, Debug, Default)]
pub struct PartitionData {
    pub fs: Arc<DatasetFeatureSpace>,
    pub rows: Rows,
    pub bucket_memory: FrozenMemoryRegionT<u32>,
    pub features: Vec<Feature>,
}

/// `PartitionData::TrainingScheme`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrainingScheme {
    /// Train by partitioning and doing a single pass through the partitions.
    Partitioned = 1,
    /// Train by recursively descending each split.
    Recursive = 2,
    /// Train both of the above, and compare the two results.
    BothAndCompare = 3,
}

fn bytes_of<T: crate::memory_region::Pod>(v: &[T]) -> &[u8] {
    unsafe { std::slice::from_raw_parts(v.as_ptr().cast::<u8>(), std::mem::size_of_val(v)) }
}

fn shared() -> Result<&'static crate::gpu::shared::Shared, String> {
    crate::gpu::shared::get().ok_or_else(|| "no Metal device".to_string())
}

/// The trainer over one set of rows and features: what every tree trained from them shares.
pub struct FeatureSamplingTrainerKernel<'a> {
    pub bucket_memory: FrozenMemoryRegionT<u32>,
    pub fs: &'a DatasetFeatureSpace,
    pub max_partition_count: u32,
    pub rows: Rows,
    pub features: &'a [Feature],
    pub num_rows: u32,
    pub nf: u32,
    /// The depth of the trees (`maxDepth` as asked).
    pub tree_max_depth: u32,
    /// Upstream's `maxDepth`: one more than the trees' depth (the levels of a schedule that finishes the tree,
    /// the last only searching splits).
    pub max_depth: u32,
    /// The levels the device splits at most (`device_levels <= tree_max_depth`); a deeper tree, or one the device
    /// stops on (its width), continues on the host.
    pub device_levels: u32,
    pub expanded_row_data: Buffer,
    /// Offset in the buckets memory blob per feature [nf + 1].
    pub bucket_memory_offsets: Vec<u32>,
    /// How many bits per bucket [nf].
    pub bucket_entry_bits: Vec<u32>,
    /// For each feature: is it ordinal (1) vs categorical (0) [nf].
    pub feature_is_ordinal: Vec<u32>,
    pub bucket_data: Buffer,
    pub row_data: Buffer,
    pub weight_data: Buffer,
    pub device_bucket_entry_bits: Buffer,
    pub device_bucket_data_offsets: Buffer,
    pub device_feature_is_ordinal: Buffer,
}

impl<'a> FeatureSamplingTrainerKernel<'a> {
    /// The most levels the device splits (a partition's index, 2^depth plus its path, is 32 bits). The device's
    /// bound is the tree's width, not its depth: `assignPartitionNumbers` reuses the numbers of partitions that stop,
    /// so it needs as many partitions as are active at a level (`MAX_DEVICE_WIDTH`, and the bucket budget), and
    /// records the partitions that stop at a level in its threadgroup list of `INACTIVE_PARTITIONS_LENGTH` (16300),
    /// which a width under that never overflows. Before a level past either bound the device stops, and the host
    /// continues. Deep trees are narrow: 200,000 rows of noisy data to depth 20 are at most 7630 wide (depth 17).
    pub const MAX_DEVICE_LEVELS: u32 = 30;
    /// The most partitions active at a level on the device (under `INACTIVE_PARTITIONS_LENGTH`).
    pub const MAX_DEVICE_WIDTH: u32 = 16256;

    pub fn init(debug_name: &str, max_depth: i32, rows: &Rows, features: &'a [Feature], bucket_memory: FrozenMemoryRegionT<u32>, fs: &'a DatasetFeatureSpace) -> Result<Self, String> {
        Self::init_with_device_levels(debug_name, max_depth, rows, features, bucket_memory, fs, Self::MAX_DEVICE_LEVELS)
    }

    /// `init`, the device splitting at most `max_device_levels` levels (at most `MAX_DEVICE_LEVELS`).
    pub fn init_with_device_levels(debug_name: &str, max_depth: i32, rows: &Rows, features: &'a [Feature], bucket_memory: FrozenMemoryRegionT<u32>, fs: &'a DatasetFeatureSpace, max_device_levels: u32) -> Result<Self, String> {
        // The kernels read each row's buckets at its row number.
        if rows.example_num_bits != 0 && (0..rows.row_count()).any(|i| rows.get_example_num(i) != i as u32) {
            return Err("the rows' example numbers are not their row numbers".into());
        }
        Self::init_over(debug_name, max_depth, rows, None, features, bucket_memory, fs, max_device_levels)
    }

    /// A trainer for trees that each weigh the rows themselves (`TreeRows`, `init_with_rows`): over every example
    /// number of the rows (a tree's row r is example r; the examples the rows leave out have no weight in any
    /// tree), the rows not decoded.
    pub fn init_for_tree_rows(debug_name: &str, max_depth: i32, rows: &Rows, features: &'a [Feature], bucket_memory: FrozenMemoryRegionT<u32>, fs: &'a DatasetFeatureSpace) -> Result<Self, String> {
        let num_examples = (0..rows.row_count()).map(|i| rows.get_example_num(i) + 1).max().unwrap_or(0);
        Self::init_over(debug_name, max_depth, rows, Some(num_examples), features, bucket_memory, fs, Self::MAX_DEVICE_LEVELS)
    }

    #[allow(clippy::too_many_arguments)]
    fn init_over(_debug_name: &str, max_depth: i32, rows: &Rows, num_examples: Option<u32>, features: &'a [Feature], bucket_memory: FrozenMemoryRegionT<u32>, fs: &'a DatasetFeatureSpace, max_device_levels: u32) -> Result<Self, String> {
        let shared = shared()?;
        let device = &shared.device;
        let num_rows = num_examples.unwrap_or(rows.row_count() as u32);
        let nf = features.len() as u32;
        if max_depth < 1 {
            return Err(format!("max depth {max_depth}"));
        }
        let device_levels = (max_depth as u32).min(max_device_levels.clamp(1, Self::MAX_DEVICE_LEVELS));
        let max_partition_count = (1u32 << device_levels).min(Self::MAX_DEVICE_WIDTH);

        let (mut bucket_entry_bits, mut feature_is_ordinal, mut bucket_memory_offsets) = (Vec::new(), Vec::new(), Vec::new());
        let mut last_bucket_data_offset = 0u32;
        let base = bucket_memory.data().as_ptr() as usize;
        for f in features {
            let buckets = &f.buckets;
            bucket_entry_bits.push(buckets.entry_bits as u32);
            feature_is_ordinal.push(f.kind());
            if f.active && !f.ordinal && f.subsets && f.buckets.num_buckets as usize > MAX_CATEGORICAL_BUCKETS {
                return Err(format!("a categorical feature with {} buckets (at most {MAX_CATEGORICAL_BUCKETS})", f.buckets.num_buckets));
            }
            if !f.active {
                // Never read: its buckets need not be in the bucket memory (a bag carries none).
                bucket_memory_offsets.push(0);
                continue;
            }
            let p = buckets.storage.data().as_ptr() as usize;
            if p < base || p > base + bucket_memory.length() * 4 {
                return Err("a feature's buckets are not in the bucket memory".into());
            }
            let offset = ((p - base) / 4) as u32;
            bucket_memory_offsets.push(offset);
            last_bucket_data_offset = offset + bucket_memory.length() as u32;
        }
        bucket_memory_offsets.push(last_bucket_data_offset);

        let row_data = transfer_to_device_immutable(device, rows.row_data.data());
        let weight_data = transfer_to_device_immutable(device, rows.weight_encoder.weight_format_table.data());
        let bucket_data = transfer_to_device_immutable(device, bucket_memory.data());
        let device_feature_is_ordinal = transfer_to_device_immutable(device, &feature_is_ordinal);
        // Each row's weights to false and true (`RowWeights`).
        let expanded_row_data = alloc_uninitialized_array_sync::<f32>(device, 2 * num_rows as usize);
        let targets: &[f32] = rows.targets.as_deref().map_or(&[], |t| &t[..]);
        let device_targets = transfer_to_device_immutable(device, if targets.is_empty() { &[0f32][..] } else { targets });

        let mut queue = ComputeQueue::new(&shared.queue);
        if num_examples.is_none() {
        run(&queue, "decompressRowsKernel", &[
            ("rowData", B(&row_data)),
            ("rowDataLength", Int(rows.row_data.length() as i64)),
            ("weightBits", Int(rows.weight_encoder.weight_bits as i64)),
            ("exampleNumBits", Int(rows.example_num_bits as i64)),
            ("numRows", Int(num_rows as i64)),
            ("weightFormat", Int(rows.weight_encoder.weight_format as i64)),
            ("weightMultiplier", Float(rows.weight_encoder.weight_multiplier as f64)),
            ("weightData", B(&weight_data)),
            ("numTargets", Int(targets.len() as i64)),
            ("targets", B(&device_targets)),
            ("decodedRowsOut", B(&expanded_row_data)),
        ], &[num_rows])?;
        }
        let device_bucket_entry_bits = transfer_to_device_immutable(device, &bucket_entry_bits);
        let device_bucket_data_offsets = transfer_to_device_immutable(device, &bucket_memory_offsets);
        queue.flush().await_()?;

        Ok(FeatureSamplingTrainerKernel {
            bucket_memory,
            fs,
            max_partition_count,
            rows: rows.clone(),
            features,
            num_rows,
            nf,
            tree_max_depth: max_depth as u32,
            max_depth: max_depth as u32 + 1,
            device_levels,
            expanded_row_data,
            bucket_memory_offsets,
            bucket_entry_bits,
            feature_is_ordinal,
            bucket_data,
            row_data,
            weight_data,
            device_bucket_entry_bits,
            device_bucket_data_offsets,
            device_feature_is_ordinal,
        })
    }

    /// Trains one tree per set of active features, all scheduled before any is awaited.
    pub fn train_partitioned(&self, feature_vector_sampling: i32, debug_name_in: &str, all_active_features_in: &[Vec<i32>]) -> Result<Vec<Tree>, String> {
        Ok(self.train_partitioned_with_depths(feature_vector_sampling, debug_name_in, all_active_features_in)?.into_iter().map(|t| t.0).collect())
    }

    /// `train_partitioned`, with the depth the device reached in each tree.
    pub fn train_partitioned_with_depths(&self, _feature_vector_sampling: i32, _debug_name_in: &str, all_active_features_in: &[Vec<i32>]) -> Result<Vec<(Tree, u32)>, String> {
        let bags: Vec<(u32, &[i32])> = all_active_features_in.iter().map(|af| (0u32, af.as_slice())).collect();
        let src = ForestBagSource {
            num_bags: 1,
            device_draw: None,
            host_decoded_rows: Some(&self.expanded_row_data),
            host_w_all_per_bag: std::slice::from_ref(&self.rows.w_all),
        };
        let trained = self.train_forest_uglycl(&bags, &src, None)?;
        Ok(trained.into_iter().map(|(t, d, _)| match t {
            UglyclTree::Tree(tree) => (tree, d),
            UglyclTree::Flat(_) => unreachable!(),
        }).collect())
    }

    /// Trains a full forest of `(bag_idx, active_features)` trees through the UglyCL `train-forest` program
    /// (`randomforest_train.scm`) and `rerail_gpu::uglycl::DeviceRun`: batches trees in lockstep on one queue,
    /// allocates working pools via UglyCL `(buffer ...)`, and finishes trees (including host continuation if any
    /// tree stopped early on width or `device_levels`).
    pub fn train_forest_uglycl(
        &self,
        trees: &[(u32, &[i32])],
        bags: &ForestBagSource<'_>,
        flat_cols: Option<&crate::randomforest_predict::FlatColumns>,
    ) -> Result<Vec<(UglyclTree, u32, W)>, String> {
        match self.train_forest_uglycl_inner(trees, bags, trees.len().max(1), flat_cols)? {
            UglyclForestResult::Trees(v) => Ok(v),
            UglyclForestResult::FlatForests(_) => unreachable!("single-tree return requested"),
        }
    }

    /// Trains one or more `FlatForest`s in a single batched UglyCL run, building `PredictNode[]`, `leaf_preds[]`,
    /// `subsets[]`, and `roots[]` directly on the GPU (`buildFlatTreesBatchKernel`) with zero host `FlatBuilder`
    /// work whenever all trees finish on the device.
    pub fn train_flat_forests_uglycl(
        &self,
        trees: &[(u32, &[i32])],
        bags: &ForestBagSource<'_>,
        trees_per_forest: usize,
        cols: &crate::randomforest_predict::FlatColumns,
    ) -> Result<Vec<crate::randomforest_predict::FlatForest>, String> {
        match self.train_forest_uglycl_inner(trees, bags, trees_per_forest, Some(cols))? {
            UglyclForestResult::FlatForests(v) => Ok(v),
            UglyclForestResult::Trees(_) => unreachable!("flat forests return requested"),
        }
    }

    fn train_forest_uglycl_inner(
        &self,
        trees: &[(u32, &[i32])],
        bags: &ForestBagSource<'_>,
        trees_per_forest: usize,
        flat_cols: Option<&crate::randomforest_predict::FlatColumns>,
    ) -> Result<UglyclForestResult, String> {
        use crate::randomforest_kernels_metal::function;
        use rerail_gpu::uglycl::{DeviceRun, KeptRooms};
        let total_trees = trees.len();
        if total_trees == 0 {
            return Ok(if flat_cols.is_some() {
                UglyclForestResult::FlatForests(Vec::new())
            } else {
                UglyclForestResult::Trees(Vec::new())
            });
        }
        let build_flat = flat_cols.is_some();
        let trees_per_forest = trees_per_forest.max(1);
        let shared = shared()?;
        let device = &shared.device;
        let nf = self.nf as usize;
        let nr = self.num_rows as usize;
        let mut max_naf = 1usize;
        let mut max_sub_naf = 0usize;
        let mut max_nab = 1usize;
        let mut per_tree_af: Vec<Vec<i32>> = Vec::with_capacity(total_trees);
        let mut per_tree_bn: Vec<Vec<u32>> = Vec::with_capacity(total_trees);
        let mut per_tree_fia: Vec<Vec<u32>> = Vec::with_capacity(total_trees);
        let mut per_tree_nab: Vec<u32> = Vec::with_capacity(total_trees);
        let mut per_tree_sub: Vec<Vec<u32>> = Vec::with_capacity(total_trees);
        let mut has_subsets = false;
        let mut active_mask = vec![false; nf];
        for &(_bag_idx, af_in) in trees {
            let mut af = af_in.to_vec();
            af.sort_unstable();
            af.dedup();
            if af.is_empty() {
                return Err("no active features".into());
            }
            active_mask.fill(false);
            let mut sub_fidx = Vec::new();
            for (fidx, &f) in af.iter().enumerate() {
                let fu = f as usize;
                active_mask[fu] = true;
                if self.features[fu].subsets {
                    has_subsets = true;
                    sub_fidx.push(fidx as u32);
                }
            }
            let mut bn = Vec::with_capacity(nf + 1);
            let mut fia = vec![0u32; nf];
            bn.push(0);
            let mut nab = 0u32;
            for i in 0..nf {
                if active_mask[i] {
                    nab += self.features[i].buckets.num_buckets as u32;
                    fia[i] = 1;
                }
                bn.push(nab);
            }
            max_naf = max_naf.max(af.len());
            max_sub_naf = max_sub_naf.max(sub_fidx.len());
            max_nab = max_nab.max(nab as usize);
            per_tree_af.push(af);
            per_tree_bn.push(bn);
            per_tree_fia.push(fia);
            per_tree_nab.push(nab);
            per_tree_sub.push(sub_fidx);
        }
        let max_sub_naf_buf = max_sub_naf.max(1);

        let single_width = device_width(self.max_partition_count, max_nab);
        let max_possible = self.max_partition_count.min(self.num_rows.max(2));
        let width = if total_trees > 1 {
            let cap = if nr <= 25_000 { 512 } else { 1024 };
            single_width.min(max_possible).min(cap).max(2)
        } else {
            single_width
        };
        let (splits_pool, all_splits_fit) = device_splits_pool(self.device_levels, width);
        let can_stop = !all_splits_fit || (width as u64) < (1u64 << self.device_levels.min(40));
        let depth_continues = self.device_levels < self.tree_max_depth;
        let continues = depth_continues || can_stop;

        let mask_words = max_nab.div_ceil(32).div_ceil(32).max(1);
        let active_row_words = nr.div_ceil(32).div_ceil(32).max(1);
        let init_len = max_nab.max((width as usize) * mask_words).max(active_row_words);
        let max_packed_splits = total_trees * splits_pool;
        let max_packed_subsets = if has_subsets { total_trees * splits_pool } else { 1 };

        let is_cpu = rerail_gpu::vec::on(device);
        let simd_w: i64 = if is_cpu { i64::from(crate::randomforest_kernels_metal::forest_cpu_group()) } else { 32 };
        let assign_threads: i64 = if is_cpu { simd_w } else { 128 };
        let upn_threads: i64 = if is_cpu { simd_w } else { 256 };
        let clear_block: i64 = if is_cpu { 1024 } else { 256 };
        let clear_threads: i64 = if is_cpu { simd_w } else { 256 };
        // Pick batch size so working buffers fit comfortably within cache/VRAM budget:
        // on GPU <= 240 MB and <= 100 trees/batch; on CPU <= 96 MB and 20..50 trees/batch to amortize launches across cores.
        let batch_budget: usize = if is_cpu { 96 << 20 } else { 240 << 20 };
        let max_batch_cap: usize = if is_cpu { 50 } else { 100 };
        let min_batch_floor: usize = if is_cpu { total_trees.min(20) } else { 1 };
        let per_tree_bytes = (width as usize)
            * (max_nab * std::mem::size_of::<W>()
                + max_naf * std::mem::size_of::<CompactPartitionSplit>()
                + mask_words * 4
                + 40)
            + nr * (std::mem::size_of::<RowPartitionInfo>() + 9);
        let default_batch = (batch_budget / per_tree_bytes.max(1)).clamp(min_batch_floor, total_trees.min(max_batch_cap));
        let raw_batch = std::env::var("RERAIL_RF_BATCH_SIZE")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
            .filter(|&b| b >= 1)
            .map_or(default_batch, |b| b.min(total_trees));
        let num_batches = total_trees.div_ceil(raw_batch);
        let batch_size = total_trees.div_ceil(num_batches);
        // On CPU, trees in `batch_size` already parallelize across cores; launching 196 row blocks per tree caused
        // severe atomic cache-line contention on `numNonZeroDirectionIndices[slot]` and `activeRowBlocks[slot]`.
        // Use 1 block/tree whenever `batch_size` already saturates cores (unlocking the zero-atomic `numBlocks == 1`
        // fast path), and only split rows across blocks when `batch_size` is smaller than the core count.
        let upn_blocks: i64 = if is_cpu {
            let cores = std::thread::available_parallelism().map_or(8, |n| n.get()) as i64;
            let bs = (batch_size as i64).max(1);
            if bs >= cores {
                1
            } else {
                ((cores * 2 + bs - 1) / bs).clamp(1, ((nr as i64 + 1023) / 1024).max(1)).min(16)
            }
        } else {
            ((nr as i64 + 1023) / 1024).clamp(4, 96)
        };
        let use_dynamic_grid: i64 = std::env::var("RERAIL_RF_DYNAMIC_GRID")
            .ok()
            .and_then(|v| v.parse::<i64>().ok())
            .unwrap_or(if is_cpu { 1 } else { 0 });

        // Pack all trees' metadata once.
        let mut all_tti = Vec::with_capacity(total_trees);
        let mut all_bn = vec![0u32; total_trees * (nf + 1)];
        let mut all_afl = vec![0u32; total_trees * max_naf];
        let mut all_sub_fidx = vec![0xffff_ffffu32; total_trees * max_sub_naf_buf];
        let mut host_init_w = vec![W::default(); total_trees];
        let criterion = SplitCriterion::of(self.fs).0;
        for t in 0..total_trees {
            let bag_idx = trees[t].0;
            all_tti.push(TreeTrainingInfo {
                num_rows: self.num_rows,
                max_depth: self.max_depth as u16,
                num_active_features: per_tree_af[t].len() as u16,
                num_features: nf as u16,
                max_num_active_partitions: width as u16,
                num_active_buckets: per_tree_nab[t],
                feature_sampling: t as u16,
                feature_vector_sampling: bag_idx as u16,
                max_num_finished_partitions: splits_pool as u32,
                split_criterion: criterion,
            });
            all_bn[t * (nf + 1)..(t + 1) * (nf + 1)].copy_from_slice(&per_tree_bn[t]);
            for (k, &f) in per_tree_af[t].iter().enumerate() {
                all_afl[t * max_naf + k] = f as u32;
            }
            for (k, &fidx) in per_tree_sub[t].iter().enumerate() {
                all_sub_fidx[t * max_sub_naf_buf + k] = fidx;
            }
            if bags.device_draw.is_none() {
                host_init_w[t] = bags.host_w_all_per_bag[bag_idx as usize];
            }
        }

        // Reuse UglyCL working & output buffers (KeptRooms) plus the bag decoded-rows buffer across trainings.
        // Pop from a free-list instead of holding a mutex across execution: holding a mutex across
        // `rerail_context::on_cores` / `cores_map` deadlocks if rayon work-steals another training job onto
        // the same worker thread.
        #[derive(Default)]
        struct ForestKept {
            rooms: KeptRooms,
            decoded_rows: Option<(crate::device::Buffer, usize)>,
            dummy_base: Option<crate::device::Buffer>,
        }
        static KEPT: std::sync::OnceLock<Mutex<Vec<ForestKept>>> = std::sync::OnceLock::new();
        struct KeptLease(Option<ForestKept>);
        impl Drop for KeptLease {
            fn drop(&mut self) {
                if let Some(kept) = self.0.take() {
                    let mut pool = KEPT.get_or_init(Default::default).lock().unwrap_or_else(|p| p.into_inner());
                    if pool.len() < 8 {
                        pool.push(kept);
                    }
                }
            }
        }
        let mut kept_lease = KeptLease(Some(
            KEPT.get_or_init(Default::default)
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .pop()
                .unwrap_or_default(),
        ));
        let ForestKept { rooms: kept_rooms, decoded_rows: kept_decoded_rows, dummy_base: kept_dummy_base } =
            kept_lease.0.as_mut().unwrap();

        let d_all_tti = transfer_to_device_immutable(device, &all_tti);
        let d_all_bn = transfer_to_device_immutable(device, &all_bn);
        let d_all_afl = transfer_to_device_immutable(device, &all_afl);
        let d_all_sub_fidx = transfer_to_device_immutable(device, &all_sub_fidx);
        let d_host_init_w = transfer_to_device_immutable(device, &host_init_w);
        let flat_cols_meta_vec: Vec<u32> = match flat_cols {
            Some(c) => (0..nf)
                .map(|f| u32::from(c.column[f]) | (u32::from(c.bits[f]) << 16) | (u32::from(c.kind[f]) << 24))
                .collect(),
            None => vec![0u32; nf.max(1)],
        };
        let d_flat_cols_meta = transfer_to_device_immutable(device, &flat_cols_meta_vec);

        let (draw_bags, bags_per_forest, seed_base, keep24, sample, scale_bits);
        let base_rows_ref: &crate::device::BufferRef;
        let decoded_rows_ref: &crate::device::BufferRef;
        if let Some(draw) = &bags.device_draw {
            draw_bags = 1i64;
            bags_per_forest = i64::from(draw.bags_per_forest.max(1));
            seed_base = i64::from(draw.seed_base);
            keep24 = i64::from(draw.keep24);
            sample = i64::from(draw.sample);
            scale_bits = i64::from(draw.scale.to_bits());
            base_rows_ref = draw.base_rows;
            let need = (bags.num_bags as usize) * nr * 2;
            if kept_decoded_rows.as_ref().is_none_or(|(_, have)| *have < need) {
                *kept_decoded_rows = Some((alloc_uninitialized_array_sync::<f32>(device, need), need));
            }
            decoded_rows_ref = &kept_decoded_rows.as_ref().unwrap().0;
        } else {
            draw_bags = 0;
            bags_per_forest = i64::from(bags.num_bags.max(1));
            seed_base = 0;
            keep24 = 0;
            sample = 0;
            scale_bits = 0;
            if kept_dummy_base.is_none() {
                *kept_dummy_base = Some(alloc_uninitialized_array_sync::<f32>(device, 2));
            }
            base_rows_ref = kept_dummy_base.as_ref().unwrap();
            decoded_rows_ref = bags.host_decoded_rows.ok_or("missing host decoded_rows buffer")?;
        }

        let program = train_forest_program()?;
        let named_bufs: [(&str, &crate::device::BufferRef); 12] = [
            ("base-rows", base_rows_ref),
            ("decoded-rows", decoded_rows_ref),
            ("bucket-data", &self.bucket_data),
            ("bucket-data-offsets", &self.device_bucket_data_offsets),
            ("bucket-entry-bits", &self.device_bucket_entry_bits),
            ("feature-is-ordinal", &self.device_feature_is_ordinal),
            ("flat-cols-meta", &d_flat_cols_meta),
            ("all-tree-training-info", &d_all_tti),
            ("all-bucket-numbers", &d_all_bn),
            ("all-active-feature-list", &d_all_afl),
            ("all-subset-fidx", &d_all_sub_fidx),
            ("host-init-w-all", &d_host_init_w),
        ];
        let mut params: Vec<Option<&crate::device::BufferRef>> = vec![None; program.program.params.len()];
        for (name, b) in named_bufs {
            let idx = program.param(name).ok_or_else(|| format!("train-forest has no parameter {name}"))?;
            params[idx] = Some(b);
        }
        let scalars = [
            ("num-bags", i64::from(bags.num_bags)),
            ("bags-per-forest", bags_per_forest),
            ("total-trees", total_trees as i64),
            ("trees-per-forest", trees_per_forest as i64),
            ("batch-size", batch_size as i64),
            ("num-batches", num_batches as i64),
            ("levels", i64::from(self.device_levels)),
            ("tree-max-depth", i64::from(self.tree_max_depth)),
            ("num-rows", nr as i64),
            ("nf", nf as i64),
            ("max-naf", max_naf as i64),
            ("max-sub-naf", max_sub_naf_buf as i64),
            ("max-nab", max_nab as i64),
            ("width", i64::from(width)),
            ("mask-words", mask_words as i64),
            ("active-row-words", active_row_words as i64),
            ("init-len", init_len as i64),
            ("max-packed-splits", max_packed_splits as i64),
            ("max-packed-subsets", max_packed_subsets as i64),
            ("build-flat", i64::from(build_flat)),
            ("draw-bags", draw_bags),
            ("has-subsets", i64::from(has_subsets)),
            ("continues", i64::from(continues)),
            ("depth-continues", i64::from(depth_continues)),
            ("use-dynamic-grid", use_dynamic_grid),
            ("simd-w", simd_w),
            ("assign-threads", assign_threads),
            ("upn-threads", upn_threads),
            ("upn-blocks", upn_blocks),
            ("clear-block", clear_block),
            ("clear-threads", clear_threads),
            ("seed-base", seed_base),
            ("keep24", keep24),
            ("sample", sample),
            ("scale", scale_bits),
        ];

        let profiling = KERNEL_PROFILE_ON.load(Ordering::Relaxed);
        let mut prof_depth = 0u32;
        let mut prof_hook = |name: &'static str, gpu_s: f64, wall_s: f64| {
            if name == "initBatchTreesKernel" {
                prof_depth = 0;
            }
            record_kernel(name, prof_depth, gpu_s, wall_s);
            if name == "fixupBucketsBatchKernel" {
                prof_depth += 1;
            }
        };
        {
            let run_program = || -> Result<(), String> {
                let mut queue = ComputeQueue::new(&shared.queue);
                let mut run = DeviceRun::new(&mut queue, &function, forest_structs(), params)
                    .keeping(kept_rooms)
                    .with_batch(|done| if done == 0 { 14 } else { 6 });
                if profiling {
                    run = run.with_profile(&mut prof_hook);
                }
                rerail_uglycl::run(program, &scalars, &mut run).map(|_| ())
            };
            if is_cpu {
                // Keep all CPU kernel launches inside the machine's pool so `cores_map` uses lock-free
                // `cores_scope` (~5 us) instead of spawning tasks via `offered()` (~600 us/call).
                rerail_context::on_cores(run_program)?;
            } else {
                run_program()?;
            }
        }

        // Read results directly from UglyCL's kept output buffers (one sync already done by DeviceRun::end).
        let buf_of = |name: &str| -> Result<&crate::device::Buffer, String> {
            let idx = program.buffer(name).ok_or_else(|| format!("train-forest has no buffer {name}"))?;
            kept_rooms.buffer(idx).ok_or_else(|| format!("train-forest buffer {name} was not kept"))
        };
        let d_packed_splits = buf_of("packed-splits")?;
        let d_packed_subsets = buf_of("packed-subsets")?;
        let d_level_ranges = buf_of("level-ranges")?;
        let d_all_tdi = buf_of("all-tree-depth-info")?;
        let d_all_root_w = buf_of("all-root-w-all")?;
        let d_cont_partitions = buf_of("cont-partitions")?;
        let d_cont_w_all = buf_of("cont-w-all")?;
        let d_cont_indexes = buf_of("cont-partition-indexes")?;

        let tdis = transfer_to_host_sync::<TreeDepthInfo>(d_all_tdi, total_trees);
        let root_ws = transfer_to_host_sync::<W>(d_all_root_w, total_trees);
        let levels_usize = self.device_levels as usize;
        let level_ranges = unsafe {
            std::slice::from_raw_parts(d_level_ranges.contents().cast::<LevelSplitRange>(), total_trees * levels_usize)
        };
        let packed_splits = unsafe {
            std::slice::from_raw_parts(d_packed_splits.contents().cast::<CompactIndexedSplit>(), max_packed_splits)
        };
        let packed_subsets_len = if has_subsets { 16 + max_packed_subsets * 16 } else { 16 };
        let packed_subsets = unsafe {
            std::slice::from_raw_parts(d_packed_subsets.contents().cast::<u32>(), packed_subsets_len)
        };

        // Fast path: when building FlatForests on GPU, copy completed forests directly out of flat-nodes/leaf-preds/subsets!
        if flat_cols.is_some() {
            let t0_flat = std::time::Instant::now();
            let d_flat_meta = buf_of("flat-meta")?;
            let d_flat_nodes = buf_of("flat-nodes")?;
            let d_flat_leaf_preds = buf_of("flat-leaf-preds")?;
            let d_flat_subsets = buf_of("flat-subsets")?;
            let metas = transfer_to_host_sync::<FlatTreeMeta>(d_flat_meta, total_trees);
            for t in 0..total_trees {
                let tdi = tdis[t];
                let stopped = tdi.status == TREE_DEPTH_STATUS_STOPPED;
                if tdi.status != 0 && !stopped {
                    return Err(format!("tree {t}: device stopped with status {}: {}", tdi.status as i32, print_tree_depth_info(&tdi)));
                }
                let finished_early = !stopped && tdi.num_active_partitions == 0 && tdi.depth <= self.device_levels;
                if !finished_early && ((!stopped && tdi.depth != self.device_levels) || (stopped && tdi.depth >= self.device_levels)) {
                    return Err(format!("tree {t}: device reached depth {} of {} (status {}, active {})", tdi.depth, self.device_levels, tdi.status, tdi.num_active_partitions));
                }
            }
            let total_nodes = metas.last().map_or(0, |m| (m.node_offset + m.node_count) as usize);
            let total_leaves = metas.last().map_or(0, |m| (m.leaf_offset + m.leaf_count) as usize);
            let total_subsets = metas.last().map_or(0, |m| (m.subset_offset + m.subset_count) as usize);
            let all_nodes = unsafe {
                std::slice::from_raw_parts(d_flat_nodes.contents().cast::<crate::randomforest_predict::PredictNode>(), total_nodes)
            };
            let all_leaves = unsafe {
                std::slice::from_raw_parts(d_flat_leaf_preds.contents().cast::<f32>(), total_leaves * 2)
            };
            let all_subsets = unsafe {
                std::slice::from_raw_parts(d_flat_subsets.contents().cast::<u32>(), total_subsets * 16)
            };

            let nf_cols = self.fs.column_info.len();
            let feature_bits: Vec<u32> = (0..nf_cols)
                .map(|i| self.fs.column(i).map_or(0, crate::randomforest_predict::prediction_bucket_bits))
                .collect();
            let num_forests = total_trees.div_ceil(trees_per_forest);
            let mut decoded_cache: Vec<Option<Vec<RowWeights>>> = vec![None; bags.num_bags as usize];
            let mut forests = Vec::with_capacity(num_forests);
            for f_idx in 0..num_forests {
                let f0 = f_idx * trees_per_forest;
                let f1 = (f0 + trees_per_forest).min(total_trees);
                let count = f1 - f0;
                let all_built = metas[f0..f1].iter().all(|m| m.built());
                if all_built {
                    let n_start = metas[f0].node_offset as usize;
                    let n_end = (metas[f1 - 1].node_offset + metas[f1 - 1].node_count) as usize;
                    let l_start = metas[f0].leaf_offset as usize * 2;
                    let l_end = (metas[f1 - 1].leaf_offset + metas[f1 - 1].leaf_count) as usize * 2;
                    let s_start = metas[f0].subset_offset as usize * 16;
                    let s_end = (metas[f1 - 1].subset_offset + metas[f1 - 1].subset_count) as usize * 16;
                    let roots: Vec<i32> = metas[f0..f1].iter().map(|m| m.root).collect();
                    let max_depth = metas[f0..f1].iter().map(|m| m.depth()).max().unwrap_or(0);
                    forests.push(crate::randomforest_predict::FlatForest {
                        nodes: all_nodes[n_start..n_end].to_vec(),
                        roots,
                        weights: vec![1.0 / count as f32; count],
                        leaf_preds: all_leaves[l_start..l_end].to_vec(),
                        subsets: all_subsets[s_start..s_end].to_vec(),
                        max_depth,
                        num_features: nf_cols,
                        feature_bits: feature_bits.clone(),
                    });
                    if profiling
                        && let Ok(mut g) = KERNEL_PROFILE.lock()
                        && let Some(ref mut snap) = *g
                    {
                        snap.trees_total += count as u64;
                        snap.flat_build_s += t0_flat.elapsed().as_secs_f64();
                        snap.device_depth_sum += tdis[f0..f1].iter().map(|t| t.depth as u64).sum::<u64>();
                    }
                } else {
                    let f_node_base = metas[f0].node_offset;
                    let f_leaf_base = metas[f0].leaf_offset;
                    let f_sub_base = metas[f0].subset_offset;
                    let mut flat_trees = Vec::with_capacity(count);
                    for t in f0..f1 {
                        let m = metas[t];
                        let tdi = tdis[t];
                        if m.built() {
                            let rel_n = (m.node_offset - f_node_base) as i32;
                            let rel_l = (m.leaf_offset - f_leaf_base) as i32;
                            let rel_s = m.subset_offset - f_sub_base;
                            let unmove = |c: i32| if c >= 0 { c - rel_n } else { c + rel_l };
                            let n0 = m.node_offset as usize;
                            let n1 = n0 + m.node_count as usize;
                            let nodes: Vec<crate::randomforest_predict::PredictNode> = all_nodes[n0..n1]
                                .iter()
                                .map(|n| crate::randomforest_predict::PredictNode {
                                    child_true: unmove(n.child_true),
                                    child_false: unmove(n.child_false),
                                    split_bucket: if n.ordinal == 2 { n.split_bucket - rel_s } else { n.split_bucket },
                                    ..*n
                                })
                                .collect();
                            let l0 = m.leaf_offset as usize * 2;
                            let l1 = l0 + m.leaf_count as usize * 2;
                            let s0 = m.subset_offset as usize * 16;
                            let s1 = s0 + m.subset_count as usize * 16;
                            flat_trees.push(crate::randomforest_predict::FlatTree {
                                nodes,
                                leaf_preds: all_leaves[l0..l1].to_vec(),
                                subsets: all_subsets[s0..s1].to_vec(),
                                root: unmove(m.root),
                                depth: m.depth(),
                            });
                            if profiling
                                && let Ok(mut g) = KERNEL_PROFILE.lock()
                                && let Some(ref mut snap) = *g
                            {
                                snap.trees_total += 1;
                                snap.device_depth_sum += tdi.depth as u64;
                            }
                        } else {
                            if !continues {
                                return Err(format!("tree {t}: stopped at depth {} with nothing to continue from", tdi.depth));
                            }
                            let t0 = std::time::Instant::now();
                            let nap = tdi.num_active_partitions as usize;
                            let bag_idx = trees[t].0 as usize;
                            let decoded_rows = decoded_cache[bag_idx].get_or_insert_with(|| {
                                let all_dec = unsafe {
                                    std::slice::from_raw_parts(decoded_rows_ref.contents().cast::<RowWeights>(), (bags.num_bags as usize) * nr)
                                };
                                all_dec[bag_idx * nr..(bag_idx + 1) * nr].to_vec()
                            });
                            let cont_parts = unsafe {
                                let s = std::slice::from_raw_parts(d_cont_partitions.contents().cast::<RowPartitionInfo>(), total_trees * nr);
                                &s[t * nr..(t + 1) * nr]
                            };
                            let cont_w = unsafe {
                                let s = std::slice::from_raw_parts(d_cont_w_all.contents().cast::<W>(), total_trees * width as usize);
                                &s[t * width as usize..t * width as usize + nap]
                            };
                            let cont_idx = unsafe {
                                let s = std::slice::from_raw_parts(d_cont_indexes.contents().cast::<PartitionIndex>(), total_trees * width as usize);
                                &s[t * width as usize..t * width as usize + nap]
                            };
                            let mut features = self.features.to_vec();
                            for (i, f) in features.iter_mut().enumerate() {
                                f.active = per_tree_fia[t][i] != 0;
                            }
                            let tree_ranges = &level_ranges[t * levels_usize..t * levels_usize + tdi.depth as usize];
                            let mut tree = Tree::new();
                            let mut leaves = finished_leaves_compact(&mut tree, tree_ranges, packed_splits, packed_subsets);
                            let new_leaves = split_and_recurse_partitioned(
                                tdi.depth as i32,
                                self.tree_max_depth as i32,
                                &mut tree,
                                None,
                                per_tree_nab[t],
                                &per_tree_bn[t],
                                &features,
                                &per_tree_af[t],
                                decoded_rows,
                                cont_parts,
                                cont_w,
                                cont_idx,
                                self.fs,
                            )?;
                            leaves.1.extend(new_leaves);
                            tree.root = extract_tree(0, &mut tree, PartitionIndex::root(), &leaves.0, &leaves.1, self.features, self.fs)?;
                            if !tree.root.is_some() {
                                tree.root = get_leaf(&mut tree, &root_ws[t]);
                            }
                            flat_trees.push(crate::randomforest_predict::FlatTree::from_tree(self.fs, &tree)?);
                            if profiling
                                && let Ok(mut g) = KERNEL_PROFILE.lock()
                                && let Some(ref mut snap) = *g
                            {
                                snap.trees_total += 1;
                                snap.trees_host_continued += 1;
                                snap.host_continue_s += t0.elapsed().as_secs_f64();
                                snap.device_depth_sum += tdi.depth as u64;
                                snap.active_parts_at_stop_sum += tdi.num_active_partitions as u64;
                            }
                        }
                    }
                    forests.push(crate::randomforest_predict::FlatForest::from_trees(self.fs, flat_trees, vec![1.0 / count as f32; count]));
                }
            }
            return Ok(UglyclForestResult::FlatForests(forests));
        }

        let mut decoded_cache: Vec<Option<Vec<RowWeights>>> = vec![None; bags.num_bags as usize];
        let mut out = Vec::with_capacity(total_trees);
        for t in 0..total_trees {
            let tdi = tdis[t];
            let stopped = tdi.status == TREE_DEPTH_STATUS_STOPPED;
            if tdi.status != 0 && !stopped {
                return Err(format!("tree {t}: device stopped with status {}: {}", tdi.status as i32, print_tree_depth_info(&tdi)));
            }
            let finished_early = !stopped && tdi.num_active_partitions == 0 && tdi.depth <= self.device_levels;
            if !finished_early && ((!stopped && tdi.depth != self.device_levels) || (stopped && tdi.depth >= self.device_levels)) {
                return Err(format!("tree {t}: device reached depth {} of {} (status {}, active {})", tdi.depth, self.device_levels, tdi.status, tdi.num_active_partitions));
            }
            let n = tdi.num_finished_partitions as usize;
            if n > splits_pool {
                return Err(format!("tree {t}: {n} finished partitions past splits pool {splits_pool}"));
            }
            let tree_ranges = &level_ranges[t * levels_usize..t * levels_usize + tdi.depth as usize];
            let needs_cont = tdi.depth < self.tree_max_depth && tdi.num_active_partitions > 0;
            if needs_cont {
                if !continues {
                    return Err(format!("tree {t}: stopped at depth {} with nothing to continue from", tdi.depth));
                }
                let t0 = std::time::Instant::now();
                let nap = tdi.num_active_partitions as usize;
                let bag_idx = trees[t].0 as usize;
                let decoded_rows = decoded_cache[bag_idx].get_or_insert_with(|| {
                    let all_dec = unsafe {
                        std::slice::from_raw_parts(decoded_rows_ref.contents().cast::<RowWeights>(), (bags.num_bags as usize) * nr)
                    };
                    all_dec[bag_idx * nr..(bag_idx + 1) * nr].to_vec()
                });
                let cont_parts = unsafe {
                    let s = std::slice::from_raw_parts(d_cont_partitions.contents().cast::<RowPartitionInfo>(), total_trees * nr);
                    &s[t * nr..(t + 1) * nr]
                };
                let cont_w = unsafe {
                    let s = std::slice::from_raw_parts(d_cont_w_all.contents().cast::<W>(), total_trees * width as usize);
                    &s[t * width as usize..t * width as usize + nap]
                };
                let cont_idx = unsafe {
                    let s = std::slice::from_raw_parts(d_cont_indexes.contents().cast::<PartitionIndex>(), total_trees * width as usize);
                    &s[t * width as usize..t * width as usize + nap]
                };
                let mut features = self.features.to_vec();
                for (i, f) in features.iter_mut().enumerate() {
                    f.active = per_tree_fia[t][i] != 0;
                }
                let mut tree = Tree::new();
                let mut leaves = finished_leaves_compact(&mut tree, tree_ranges, packed_splits, packed_subsets);
                let new_leaves = split_and_recurse_partitioned(
                    tdi.depth as i32,
                    self.tree_max_depth as i32,
                    &mut tree,
                    None,
                    per_tree_nab[t],
                    &per_tree_bn[t],
                    &features,
                    &per_tree_af[t],
                    decoded_rows,
                    cont_parts,
                    cont_w,
                    cont_idx,
                    self.fs,
                )?;
                leaves.1.extend(new_leaves);
                tree.root = extract_tree(0, &mut tree, PartitionIndex::root(), &leaves.0, &leaves.1, self.features, self.fs)?;
                if profiling
                    && let Ok(mut g) = KERNEL_PROFILE.lock()
                    && let Some(ref mut snap) = *g
                {
                    snap.trees_total += 1;
                    snap.trees_host_continued += 1;
                    snap.host_continue_s += t0.elapsed().as_secs_f64();
                    snap.device_depth_sum += tdi.depth as u64;
                    snap.active_parts_at_stop_sum += tdi.num_active_partitions as u64;
                }
                out.push((UglyclTree::Tree(tree), tdi.depth, root_ws[t]));
            } else {
                let mut tree = Tree::new();
                let leaves = finished_leaves_compact(&mut tree, tree_ranges, packed_splits, packed_subsets);
                tree.root = extract_tree(0, &mut tree, PartitionIndex::root(), &leaves.0, &leaves.1, self.features, self.fs)?;
                out.push((UglyclTree::Tree(tree), tdi.depth, root_ws[t]));
            }
        }
        Ok(UglyclForestResult::Trees(out))
    }
}

enum UglyclForestResult {
    Trees(Vec<(UglyclTree, u32, W)>),
    FlatForests(Vec<crate::randomforest_predict::FlatForest>),
}

/// Device-side bag drawing parameters for `train_forest_uglycl`.
pub struct DeviceBagSpec<'b> {
    pub base_rows: &'b crate::device::BufferRef,
    pub bags_per_forest: u32,
    pub seed_base: u32,
    pub keep24: u32,
    pub sample: u32,
    pub scale: f32,
}

/// Bag source for `train_forest_uglycl`: either device-drawn (`device_draw: Some`) or host-uploaded (`host_decoded_rows`).
pub struct ForestBagSource<'b> {
    pub num_bags: u32,
    pub device_draw: Option<DeviceBagSpec<'b>>,
    pub host_decoded_rows: Option<&'b Buffer>,
    pub host_w_all_per_bag: &'b [W],
}

/// A tree returned by `train_forest_uglycl`.
pub enum UglyclTree {
    Tree(Tree),
    Flat(crate::randomforest_predict::FlatTree),
}

/// All `DeclaredStruct`s for `randomforest_kernels`: the reflected `ARGS` structs plus the forest's buffer element
/// structs (so UglyCL `(buffer ...)` and `(slice ...)` know every element size).
pub(crate) fn forest_structs() -> &'static [rerail_ukl::declared::DeclaredStruct] {
    use crate::randomforest_kernels_metal::declared;
    use rerail_ukl::declared::DeclaredStruct;
    static STRUCTS: std::sync::OnceLock<Vec<DeclaredStruct>> = std::sync::OnceLock::new();
    STRUCTS.get_or_init(|| {
        const U32_24: [&str; 24] = ["uint32_t"; 24];
        const U32_25: [&str; 25] = ["uint32_t"; 25];
        const F_24: [&str; 24] = ["w"; 24];
        const F_25: [&str; 25] = ["w"; 25];
        const U32_8: [&str; 8] = ["uint32_t"; 8];
        const U32_10: [&str; 10] = ["uint32_t"; 10];
        const F_8: [&str; 8] = ["w"; 8];
        const F_10: [&str; 10] = ["w"; 10];
        let extra: [DeclaredStruct; 16] = [
            DeclaredStruct { name: "W32", fields: &["v0", "v1", "count"], types: &["int32_t", "int32_t", "int32_t"] },
            DeclaredStruct { name: "WIndexed", fields: &["v0", "v1", "count", "index"], types: &["int32_t", "int32_t", "int32_t", "int32_t"] },
            DeclaredStruct { name: "PartitionIndex", fields: &["index"], types: &["uint32_t"] },
            DeclaredStruct { name: "PartitionInfo", fields: &["left", "right"], types: &["int32_t", "int32_t"] },
            DeclaredStruct { name: "RowPartitionInfo", fields: &["num"], types: &["int16_t"] },
            DeclaredStruct { name: "UpdateWorkEntry", fields: &["row", "partition", "smallSideIndex", "d0", "d1"], types: &["uint32_t", "uint16_t", "uint16_t", "float", "float"] },
            DeclaredStruct { name: "TreeDepthInfo", fields: &["depth", "prevNumFinishedPartitions", "prevNumActivePartitions", "numFinishedPartitions", "numActivePartitions", "numSmallSideRows", "status"], types: &["uint32_t"; 7] },
            DeclaredStruct { name: "TreeTrainingInfo", fields: &["numRows", "maxDepth", "numActiveFeatures", "numFeatures", "maxNumActivePartitions", "numActiveBuckets", "featureSampling", "featureVectorSampling", "maxNumFinishedPartitions", "splitCriterion"], types: &["uint32_t", "uint16_t", "uint16_t", "uint16_t", "uint16_t", "uint32_t", "uint16_t", "uint16_t", "uint32_t", "uint32_t"] },
            DeclaredStruct { name: "PartitionSplit", fields: &F_24, types: &U32_24 },
            DeclaredStruct { name: "IndexedPartitionSplit", fields: &F_25, types: &U32_25 },
            DeclaredStruct { name: "CompactPartitionSplit", fields: &F_8, types: &U32_8 },
            DeclaredStruct { name: "CompactIndexedSplit", fields: &F_10, types: &U32_10 },
            DeclaredStruct { name: "LevelSplitRange", fields: &["offset", "count"], types: &["uint32_t", "uint32_t"] },
            DeclaredStruct { name: "SplitChildren", fields: &["leftSlot", "rightSlot"], types: &["int16_t", "int16_t"] },
            DeclaredStruct { name: "FlatTreeMeta", fields: &["nodeOffset", "nodeCount", "leafOffset", "leafCount", "subsetOffset", "subsetCount", "root", "depthFlags"], types: &["uint32_t", "uint32_t", "uint32_t", "uint32_t", "uint32_t", "uint32_t", "int32_t", "uint32_t"] },
            DeclaredStruct { name: "PredictNode", fields: &["feature", "bucketBits", "ordinal", "splitBucket", "childTrue", "childFalse"], types: &["uint16_t", "uint8_t", "uint8_t", "uint32_t", "int32_t", "int32_t"] },
        ];
        let mut all = declared::STRUCTS.to_vec();
        all.extend_from_slice(&extra);
        all
    })
}

/// The full outer forest training program (`train-forest` in `randomforest_train.scm`), linked and checked once.
pub(crate) fn train_forest_program() -> Result<&'static rerail_uglycl::Checked, String> {
    use crate::randomforest_kernels_metal::declared;
    static PROGRAM: std::sync::OnceLock<Result<rerail_uglycl::Checked, String>> = std::sync::OnceLock::new();
    PROGRAM
        .get_or_init(|| {
            let programs = rerail_uglycl::parse_programs(include_str!("randomforest_train.scm"))?;
            let p = rerail_uglycl::link(&programs, "train-forest")?;
            rerail_uglycl::check(p, declared::KERNELS, forest_structs()).map_err(|e| e.join("\n"))
        })
        .as_ref()
        .map_err(Clone::clone)
}

/// Enqueues grid kernel `name` on the queue.
fn run(queue: &ComputeQueue, name: &str, args: &[(&str, ComputeKernelArgument)], grid: &[u32]) -> Result<(), String> {
    let k = kernel(name)?;
    let mut ctx = queue.new_bind_context(k.function);
    k.enqueue(args, grid, &mut ctx)
}

/// The levels of a tree's training: `randomforest_train.scm`, read and checked against the kernels' declared rows
/// (once).
pub(crate) fn train_levels() -> Result<&'static rerail_uglycl::Checked, String> {
    use crate::randomforest_kernels_metal::declared;
    static PROGRAM: std::sync::OnceLock<Result<rerail_uglycl::Checked, String>> = std::sync::OnceLock::new();
    PROGRAM
        .get_or_init(|| {
            let p = rerail_uglycl::parse(include_str!("randomforest_train.scm"))?;
            rerail_uglycl::check(p, declared::KERNELS, declared::STRUCTS).map_err(|e| e.join("\n"))
        })
        .as_ref()
        .map_err(Clone::clone)
}

/// The interpreted lowering's launches for one tree: each kernel's buffer rows bound to the buffers the program's
/// arguments name (`buffers`, by the program's parameter), and each site planned once per shape of tree
/// (`launch_site`).
struct Levels<'t, 'o, 'a, 'b> {
    part: &'t FeatureSamplingTrainerPartition<'o, 'a>,
    buffers: Vec<Option<ComputeKernelArgument<'b>>>,
    params: &'static [String],
    depth: u32,
    has_subsets: bool,
}

impl rerail_uglycl::Launcher for Levels<'_, '_, '_, '_> {
    /// The levels are decided by the host (`begin` refuses a program with words, gates or queues): every launch is
    /// direct, its buffers the program's parameters. Partition-parallel kernels bound their grid by the maximum
    /// active partitions at `self.depth` (at most `2^depth`), and trees without CART subset features use the lean
    /// 2 KB-shared-memory `getPartitionSplitsOrdinalKernel`.
    fn launch(&mut self, l: &rerail_uglycl::Launch) -> Result<(), String> {
        let mut named = Vec::with_capacity(l.buffers.len());
        for &(row, a) in l.buffers {
            let rerail_uglycl::Arg::Param(p) = a else { return Err(format!("#:{row}: {a:?} is not a parameter")) };
            let b = self.buffers[p].ok_or_else(|| format!("#:{row}: no buffer for {}", self.params[p]))?;
            named.push((row, b));
        }
        let name = if l.kernel.name == "getPartitionSplitsKernel" && !self.has_subsets {
            "getPartitionSplitsOrdinalKernel"
        } else {
            l.kernel.name
        };
        let mut scalars_buf = [("", 0i64); 4];
        let n = l.scalars.len();
        scalars_buf[..n].copy_from_slice(l.scalars);
        let max_parts = |d: u32| -> i64 { (1i64 << d.min(16)).min(self.part.width as i64).min(256) };
        let len = match l.kernel.name {
            "getPartitionSplitsKernel" => {
                scalars_buf[n] = ("numPartitionsInParallel", max_parts(self.depth));
                n + 1
            }
            "bestPartitionSplitKernel" | "fixupBucketsKernel" => {
                scalars_buf[n] = ("numPartitionsAtOnce", max_parts(self.depth));
                n + 1
            }
            "clearBucketsKernel" => {
                scalars_buf[n] = ("numPartitionsAtOnce", max_parts(self.depth + 1));
                n + 1
            }
            _ => n,
        };
        let res = self.part.launch_site(name, &named, &scalars_buf[..len]);
        if l.kernel.name == "fixupBucketsKernel" {
            self.depth += 1;
        }
        res
    }
}

/// What one tree's training is set up with.
#[derive(Clone, Debug, Default)]
pub struct PartitionControlData {
    pub active_features_in: Vec<i32>,
    pub bucket_numbers: Vec<u32>,
    pub feature_is_active: Vec<u32>,
    pub active_feature_list: Vec<u32>,
    pub tree_training_info: TreeTrainingInfo,
    pub tree_depth_info0: TreeDepthInfo,
    pub num_active_features: u32,
    pub num_active_buckets: u32,
    /// The tree's own row weights (`TreeRows`), when it has them; else the trainer's rows.
    pub rows: Option<TreeRows>,
    /// The root's weights as the device summed them (a bag the device drew: `TreeRows::w_all` is none), once the
    /// tree's work is done.
    pub root_w: Option<Buffer>,
}

/// A tree's rows as the weights it gives the trainer's rows (a row sample per tree, `train_weighted`): each row's
/// weights to false and true (`row_weights`; both zero for a row the tree leaves out, which then counts nothing and
/// goes in no partition), on the device, and their total.
#[derive(Clone, Debug)]
pub struct TreeRows {
    pub decoded_rows: Buffer,
    /// Their total, when the host knows it; none for a bag the device drew (`bagRows`), whose root the device sums
    /// (`rootWeights`).
    pub w_all: Option<W>,
}

impl TreeRows {
    /// The rows weighed by `weight(i)` (zero to leave row i out), with the targets `target(i)`.
    pub fn new(num_rows: usize, weight: impl Fn(usize) -> f32, target: impl Fn(usize) -> f32) -> Result<Self, String> {
        let shared = shared()?;
        let decoded_rows = alloc_uninitialized_array_sync::<RowWeights>(&shared.device, num_rows);
        let out = unsafe { std::slice::from_raw_parts_mut(decoded_rows.contents().cast::<RowWeights>(), num_rows) };
        let mut w_all = W::default();
        for (i, o) in out.iter_mut().enumerate() {
            let w = weight(i);
            *o = if w == 0.0 { [0.0; 2] } else { row_weights(w, target(i)) };
            if w != 0.0 {
                w_all.add_weights(*o);
            }
        }
        Ok(TreeRows { decoded_rows, w_all: Some(w_all) })
    }

    /// Rows the device weighs (`bagRows`), their total summed there.
    pub fn on_device(decoded_rows: Buffer) -> Self {
        TreeRows { decoded_rows, w_all: None }
    }
}

impl PartitionControlData {
    /// The tree's rows' weights on the device.
    pub fn decoded_rows<'b>(&'b self, o: &'b FeatureSamplingTrainerKernel) -> &'b Buffer {
        self.rows.as_ref().map_or(&o.expanded_row_data, |r| &r.decoded_rows)
    }

    /// The tree's rows' total weight, when the host knows it.
    pub fn w_all(&self, o: &FeatureSamplingTrainerKernel) -> Option<W> {
        match &self.rows {
            None => Some(o.rows.w_all),
            Some(r) => r.w_all,
        }
    }

    /// The tree's rows' total weight: the host's, else the device's sum (read once the tree's work is done).
    pub fn root_w_all(&self, o: &FeatureSamplingTrainerKernel) -> Result<W, String> {
        if let Some(w) = self.w_all(o) {
            return Ok(w);
        }
        let b = self.root_w.as_ref().ok_or("a tree with no weights for its root")?;
        Ok(transfer_to_host_sync::<W>(b, 1)[0])
    }
}

/// The device memory one tree's training works in, reused tree after tree (each tree's work is queued after the
/// last's).
pub struct FeatureSamplingTrainerPartition<'o, 'a> {
    pub owner: &'o FeatureSamplingTrainerKernel<'a>,
    /// The most partitions active at a level (`device_width`).
    pub width: u32,
    /// The length of the pool of every level's splits (`device_splits_pool`).
    pub splits_pool: usize,
    /// Whether the device can stop before its levels (on width or on the splits pool).
    pub can_stop: bool,
    pub depth_queue: std::cell::RefCell<ComputeQueue>,
    pub device_tree_training_info: Buffer,
    pub device_bucket_numbers: Buffer,
    pub device_feature_is_active: Buffer,
    pub device_active_feature_list: Buffer,
    pub device_w_all_pool: Buffer,
    pub device_partition_bucket_pool: Buffer,
    pub device_tree_depth_info: Buffer,
    pub device_partition_index_pool: Buffer,
    pub device_partition_info_pool: Buffer,
    pub device_partitions: Buffer,
    pub directions: Buffer,
    pub non_zero_direction_indices: Buffer,
    pub num_non_zero_direction_indices: Buffer,
    pub small_side_indexes: Buffer,
    pub small_side_index_to_partition_numbers: Buffer,
    pub device_feature_partition_splits_pool: Buffer,
    /// The trees' results' memory, reused (`release`): each tree's kernels write its splits into its slot's pool
    /// (so the next tree's work does not touch them, and nothing is copied out), its depth info and continuation
    /// copied to its slot.
    slots: std::cell::RefCell<Vec<ResultSlot>>,
    /// `finish_flat`'s partition table, kept from tree to tree.
    table: std::cell::RefCell<PartitionTable>,
    /// The launches planned so far (`launch`): a tree's launches are the last tree's, so after the first tree each
    /// replays its plan, binding only buffers.
    plans: std::cell::RefCell<Vec<(PlanKey, &'static GridComputeKernelSpecialization, GridLaunchPlan)>>,
    profile_depth: std::cell::Cell<u32>,
}

/// A planned launch: its kernel's name (by address: a literal), grid, and value arguments' bits.
type PlanKey = (usize, [u32; 3], [u64; 4]);

fn plan_key(name: &'static str, args: &[(&str, ComputeKernelArgument)], grid: &[u32]) -> Option<PlanKey> {
    if grid.len() > 3 {
        return None;
    }
    let mut g = [u32::MAX; 3];
    g[..grid.len()].copy_from_slice(grid);
    let mut v = [0u64; 4];
    let mut n = 0;
    for (_, a) in args {
        let bits = match a {
            ComputeKernelArgument::Buffer(_) => continue,
            ComputeKernelArgument::Int(i) => *i as u64,
            ComputeKernelArgument::Float(f) => f.to_bits(),
        };
        if n == 3 {
            return None;
        }
        v[n] = bits;
        n += 1;
    }
    v[3] = n as u64;
    Some((name.as_ptr() as usize, g, v))
}

/// The bytes of a tree's partitions' buckets on the device (per bag in training); the width is cut to fit.
pub const DEVICE_BUCKET_POOL_BYTES: usize = 64 << 20;
/// The most partition splits a tree keeps on the device (2.4 MB each, per tree in flight); the device stops before
/// a level whose splits would not fit.
pub const DEVICE_SPLITS_POOL_MAX: usize = 1 << 16;

/// The device's width (active partitions at a level) for trees of `max_num_active_buckets` buckets: the
/// trainer's width, cut so that the buckets of every partition fit `DEVICE_BUCKET_POOL_BYTES` (at least 2).
pub fn device_width(max_partition_count: u32, max_num_active_buckets: usize) -> u32 {
    let fit = DEVICE_BUCKET_POOL_BYTES / (max_num_active_buckets.max(1) * std::mem::size_of::<W>());
    max_partition_count.min(fit.min(u32::MAX as usize) as u32).max(2)
}

/// The device's pool of every level's partition splits (`deviceAllPartitionSplitsPool`) for `levels` levels of at
/// most `width` partitions: the finished partitions of every level and the last level's search, written after them,
/// up to `DEVICE_SPLITS_POOL_MAX`; and whether that is all of them. Upstream had 256000 entries whatever the depth,
/// and overran them from depth 18.
pub fn device_splits_pool(levels: u32, width: u32) -> (usize, bool) {
    let all: usize = (0..=levels + 1).map(|d| (1usize << d.min(40)).min(width as usize)).sum();
    (all.min(DEVICE_SPLITS_POOL_MAX), all <= DEVICE_SPLITS_POOL_MAX)
}

/// The trees a partition keeps result memory for at once (`ResultSlot`): more than the trees a trainer keeps in
/// flight (`train_weighted`'s four, and the one it schedules before finishing the oldest).
pub const RESULT_SLOTS: usize = 6;

/// One tree's result memory: its splits pool (written by its kernels), its depth info, and its continuation's
/// copies.
struct ResultSlot {
    splits: Buffer,
    depth_info: Buffer,
    continuation: Option<(Buffer, Buffer, Buffer)>,
    busy: bool,
}

impl ResultSlot {
    fn new(d: &crate::device::DeviceRef, splits_pool: usize, continuation: Option<[u64; 3]>, busy: bool) -> Self {
        let bytes = |n: u64| alloc_uninitialized_array_sync::<u8>(d, n as usize);
        ResultSlot {
            splits: alloc_uninitialized_array_sync::<IndexedPartitionSplit>(d, splits_pool),
            depth_info: alloc_uninitialized_array_sync::<TreeDepthInfo>(d, 1),
            continuation: continuation.map(|[a, b, c]| (bytes(a), bytes(b), bytes(c))),
            busy,
        }
    }
}

/// One tree's scheduled training: its event, and the memory its results land in, in queue order (so the next
/// tree's use of the pools does not touch them). When the device leaves levels for the host, the rows' partitions,
/// and the active partitions' weights and places in the tree, as the last device level left them.
pub struct ScheduledTree {
    pub event: ComputeEvent,
    pub partition_splits: Buffer,
    pub tree_depth_info: Buffer,
    pub continuation: Option<(Buffer, Buffer, Buffer)>,
    /// Its result slot, given back by `release` (none: memory of its own).
    pub slot: Option<usize>,
}

impl<'o, 'a> FeatureSamplingTrainerPartition<'o, 'a> {
    pub fn allocate(owner: &'o FeatureSamplingTrainerKernel<'a>, active_features_in: &[Vec<i32>], _debug_name: &str) -> Result<Self, String> {
        let shared = shared()?;
        let d = &shared.device;
        let (nf, nr) = (owner.nf as usize, owner.num_rows as usize);
        let mut max_num_active_buckets = 0usize;
        let mut max_num_active_features = 0usize;
        for af in active_features_in {
            max_num_active_features = max_num_active_features.max(af.len());
            let n: usize = af.iter().map(|&f| owner.features[f as usize].buckets.num_buckets as usize).sum();
            max_num_active_buckets = max_num_active_buckets.max(n);
        }
        let width = device_width(owner.max_partition_count, max_num_active_buckets);
        let mpc = width as usize;
        let (splits_pool, all_splits_fit) = device_splits_pool(owner.device_levels, width);
        let can_stop = !all_splits_fit || (width as u64) < (1u64 << owner.device_levels);
        Ok(FeatureSamplingTrainerPartition {
            owner,
            width,
            splits_pool,
            can_stop,
            depth_queue: std::cell::RefCell::new(ComputeQueue::new(&shared.queue)),
            device_tree_training_info: alloc_uninitialized_array_sync::<TreeTrainingInfo>(d, 1),
            device_bucket_numbers: alloc_uninitialized_array_sync::<u32>(d, nf + 1),
            device_feature_is_active: alloc_uninitialized_array_sync::<u32>(d, nf),
            device_active_feature_list: alloc_uninitialized_array_sync::<u32>(d, max_num_active_features),
            device_w_all_pool: alloc_uninitialized_array_sync::<W>(d, mpc),
            device_partition_bucket_pool: alloc_uninitialized_array_sync::<W>(d, mpc * max_num_active_buckets),
            device_tree_depth_info: alloc_uninitialized_array_sync::<TreeDepthInfo>(d, 1),
            device_partition_index_pool: alloc_uninitialized_array_sync::<PartitionIndex>(d, mpc),
            device_partition_info_pool: alloc_uninitialized_array_sync::<PartitionInfo>(d, mpc),
            device_partitions: alloc_uninitialized_array_sync::<RowPartitionInfo>(d, nr),
            directions: alloc_uninitialized_array_sync::<u32>(d, nr.div_ceil(32)),
            non_zero_direction_indices: alloc_uninitialized_array_sync::<UpdateWorkEntry>(d, nr / 2 + 2),
            num_non_zero_direction_indices: alloc_uninitialized_array_sync::<u32>(d, 1),
            small_side_indexes: alloc_uninitialized_array_sync::<u8>(d, mpc),
            small_side_index_to_partition_numbers: alloc_uninitialized_array_sync::<u16>(d, 256),
            device_feature_partition_splits_pool: alloc_uninitialized_array_sync::<PartitionSplit>(d, mpc * nf),
            plans: Default::default(),
            profile_depth: std::cell::Cell::new(0),
            slots: Default::default(),
            table: Default::default(),
        })
    }

    /// A free result slot (one made while there are fewer than `RESULT_SLOTS`), marked busy; `None` when all are
    /// busy (the tree then gets memory of its own).
    fn take_slot(&self) -> Option<usize> {
        let mut slots = self.slots.borrow_mut();
        if let Some(i) = slots.iter().position(|s| !s.busy) {
            slots[i].busy = true;
            return Some(i);
        }
        if slots.len() >= RESULT_SLOTS {
            return None;
        }
        let d = &shared().ok()?.device;
        slots.push(ResultSlot::new(d, self.splits_pool, self.continues().then(|| self.continuation_lengths()), true));
        Some(slots.len() - 1)
    }

    /// Gives a finished tree's result slot back, for a later tree's results (the tree's results are not read after).
    pub fn release(&self, scheduled: &ScheduledTree) {
        if let Some(i) = scheduled.slot {
            self.slots.borrow_mut()[i].busy = false;
        }
    }

    /// Whether a tree's partitions are copied out for the host to continue (`ScheduledTree::continuation`).
    fn continues(&self) -> bool {
        self.owner.device_levels < self.owner.tree_max_depth || self.can_stop
    }

    fn continuation_lengths(&self) -> [u64; 3] {
        [self.device_partitions.length(), self.device_w_all_pool.length(), self.device_partition_index_pool.length()]
    }

    /// Enqueues grid kernel `name` on the tree's queue, from its plan (made the first time this launch is seen):
    /// no solve, no lookup by name.
    pub fn launch(&self, name: &'static str, args: &[(&str, ComputeKernelArgument)], grid: &[u32]) -> Result<(), String> {
        let mut q = self.depth_queue.borrow_mut();
        let Some(key) = plan_key(name, args, grid) else { return run(&q, name, args, grid) };
        let mut plans = self.plans.borrow_mut();
        let at = match plans.iter().position(|(k, _, _)| *k == key) {
            Some(at) => at,
            None => {
                let k = kernel(name)?;
                let plan = k.plan(args, grid)?;
                plans.push((key, k, plan));
                plans.len() - 1
            }
        };
        let (_, k, plan) = &plans[at];
        let mut ctx = q.new_bind_context(k.function);
        k.launch_plan_in_order(plan, args, &mut ctx)?;
        if KERNEL_PROFILE_ON.load(Ordering::Relaxed) {
            let t0 = std::time::Instant::now();
            let ev = q.flush();
            ev.await_()?;
            record_kernel(name, 0, ev.gpu_seconds(), t0.elapsed().as_secs_f64());
        }
        Ok(())
    }

    /// Enqueues kernel `name` (a declared name: by address) with these host scalars as its knowns, from its plan (made
    /// the first time this kernel is launched with these scalars).
    fn launch_site(&self, name: &'static str, args: &[(&str, ComputeKernelArgument)], scalars: &[(&str, i64)]) -> Result<(), String> {
        let mut v = [0u64; 4];
        for (v, (_, s)) in v.iter_mut().zip(scalars) {
            *v = *s as u64;
        }
        let key = (name.as_ptr() as usize, [u32::MAX; 3], v);
        let mut plans = self.plans.borrow_mut();
        let at = match plans.iter().position(|(k, _, _)| *k == key) {
            Some(at) => at,
            None => {
                let k = kernel(name)?;
                let plan = k.plan_with(args, &[], scalars)?;
                plans.push((key, k, plan));
                plans.len() - 1
            }
        };
        let (_, k, plan) = &plans[at];
        let mut q = self.depth_queue.borrow_mut();
        let mut ctx = q.new_bind_context(k.function);
        k.launch_plan_in_order(plan, args, &mut ctx)?;
        if KERNEL_PROFILE_ON.load(Ordering::Relaxed) {
            let d = self.profile_depth.get();
            let t0 = std::time::Instant::now();
            let ev = q.flush();
            ev.await_()?;
            record_kernel(name, d, ev.gpu_seconds(), t0.elapsed().as_secs_f64());
            if name == "fixupBucketsKernel" {
                self.profile_depth.set(d + 1);
            }
        }
        Ok(())
    }

    /// Sets up one tree: its training info, active features and bucket numbering, the root's wAll and buckets, and
    /// the root's buckets accumulated (`testFeature`), all enqueued.
    pub fn init(&mut self, feature_sampling: i32, feature_vector_sampling: i32, debug_name: &str, active_features_in: &[i32]) -> Result<PartitionControlData, String> {
        self.init_with_rows(feature_sampling, feature_vector_sampling, debug_name, active_features_in, None)
    }

    /// `init`, the tree weighing the rows as `rows` does (else as the trainer's rows are).
    pub fn init_with_rows(&mut self, feature_sampling: i32, feature_vector_sampling: i32, _debug_name: &str, active_features_in: &[i32], rows: Option<TreeRows>) -> Result<PartitionControlData, String> {
        self.profile_depth.set(0);
        let o = self.owner;
        let nf = o.nf as usize;
        // In feature order: the kernels take the first of equal scores in this list's order, and the tree of a set of
        // features should not depend on the order it is listed in (upstream took the bag's shuffle order, so ties
        // went another way than in the recursive trainer).
        let mut active_features_in = active_features_in.to_vec();
        active_features_in.sort_unstable();
        active_features_in.dedup();
        let mut data = PartitionControlData { active_feature_list: active_features_in.iter().map(|&f| f as u32).collect(), active_features_in, bucket_numbers: vec![0], feature_is_active: vec![0; nf], rows, ..Default::default() };
        let active_feature_set: BTreeSet<i32> = data.active_features_in.iter().copied().collect();
        let num_active_features = data.active_feature_list.len() as u32;
        let mut num_active_buckets = 0u32;
        for i in 0..nf {
            if active_feature_set.contains(&(i as i32)) {
                num_active_buckets += o.features[i].buckets.num_buckets as u32;
                data.feature_is_active[i] = 1;
            }
            data.bucket_numbers.push(num_active_buckets);
        }
        if num_active_features == 0 {
            return Err("no active features".into());
        }
        data.num_active_features = num_active_features;
        data.num_active_buckets = num_active_buckets;
        data.tree_training_info = TreeTrainingInfo {
            max_depth: o.max_depth as u16,
            num_active_features: num_active_features as u16,
            num_active_buckets,
            num_features: nf as u16,
            max_num_active_partitions: self.width as u16,
            max_num_finished_partitions: self.splits_pool as u32,
            num_rows: o.num_rows,
            feature_sampling: feature_sampling as u16,
            feature_vector_sampling: feature_vector_sampling as u16,
            split_criterion: SplitCriterion::of(o.fs).0,
        };
        data.tree_depth_info0.num_active_partitions = 1;

        {
            let q = self.depth_queue.borrow();
            q.enqueue_copy_from_host(&self.device_tree_training_info, 0, bytes_of(std::slice::from_ref(&data.tree_training_info)));
            q.enqueue_copy_from_host(&self.device_bucket_numbers, 0, bytes_of(&data.bucket_numbers));
            q.enqueue_copy_from_host(&self.device_feature_is_active, 0, bytes_of(&data.feature_is_active));
            q.enqueue_copy_from_host(&self.device_active_feature_list, 0, bytes_of(&data.active_feature_list));
            let host_w_all = data.w_all(o);
            q.enqueue_fill_array(&self.device_w_all_pool, &host_w_all.unwrap_or_default(), 0, Some(1));
            q.enqueue_fill_array(&self.device_partition_bucket_pool, &W::default(), 0, Some(num_active_buckets as usize));
            q.enqueue_fill_array(&self.device_tree_depth_info, &data.tree_depth_info0, 0, Some(1));
        }
        let host_w_all = data.w_all(o);
        self.launch("testFeatureKernel", &[
            ("decodedRows", B(data.decoded_rows(o))),
            ("numRows", Int(o.num_rows as i64)),
            ("bucketData", B(&o.bucket_data)),
            ("bucketDataOffsets", B(&o.device_bucket_data_offsets)),
            ("bucketNumbers", B(&self.device_bucket_numbers)),
            ("bucketEntryBits", B(&o.device_bucket_entry_bits)),
            ("activeFeatureList", B(&self.device_active_feature_list)),
            ("partitionBuckets", B(&self.device_partition_bucket_pool)),
        ], &[num_active_features, o.num_rows])?;
        if host_w_all.is_none() {
            // The bag the device drew: its root's weights summed there, and kept for the host's root leaf.
            self.launch("rootWeightsKernel", &[
                ("bucketNumbers", B(&self.device_bucket_numbers)),
                ("activeFeatureList", B(&self.device_active_feature_list)),
                ("partitionBuckets", B(&self.device_partition_bucket_pool)),
                ("wAllOut", B(&self.device_w_all_pool)),
            ], &[])?;
            let root_w = alloc_uninitialized_array_sync::<W>(&shared()?.device, 1);
            self.depth_queue.borrow().enqueue_copy_between_device_regions(&self.device_w_all_pool, &root_w, 0, 0, std::mem::size_of::<W>() as u64);
            data.root_w = Some(root_w);
        }
        Ok(data)
    }

    /// Enqueues every device level of the tree's training (no waiting between them), then the copies of the results
    /// out of the pools; commits, and gives the event and the results' memory. The levels are the UglyCL program
    /// `train_levels` (`randomforest_train.uglycl`), run by its interpreter: the device splits `device_levels`
    /// levels, then searches the next level's splits (unused: upstream's schedule; they are written past the
    /// finished partitions and not read).
    pub fn schedule_training(&mut self, _debug_name: &str, data: &PartitionControlData) -> Result<ScheduledTree, String> {
        let o = self.owner;
        let shared = shared()?;
        let (naf, nab, nr) = (data.num_active_features, data.num_active_buckets, o.num_rows);
        let slot = self.take_slot();
        let own;
        let (splits_pool, result_tree_depth_info, continuation_to) = match slot {
            Some(i) => {
                let slots = self.slots.borrow();
                (slots[i].splits.clone(), slots[i].depth_info.clone(), slots[i].continuation.clone())
            }
            None => {
                own = ResultSlot::new(&shared.device, self.splits_pool, self.continues().then(|| self.continuation_lengths()), false);
                (own.splits.clone(), own.depth_info.clone(), own.continuation.clone())
            }
        };
        let program = train_levels()?;
        let buffers = [
            ("tree-training-info", B(&self.device_tree_training_info)),
            ("tree-depth-info", B(&self.device_tree_depth_info)),
            ("bucket-numbers", B(&self.device_bucket_numbers)),
            ("active-feature-list", B(&self.device_active_feature_list)),
            ("feature-is-ordinal", B(&o.device_feature_is_ordinal)),
            ("bucket-data", B(&o.bucket_data)),
            ("bucket-data-offsets", B(&o.device_bucket_data_offsets)),
            ("bucket-entry-bits", B(&o.device_bucket_entry_bits)),
            ("decoded-rows", B(data.decoded_rows(o))),
            ("buckets", B(&self.device_partition_bucket_pool)),
            ("w-all", B(&self.device_w_all_pool)),
            ("feature-partition-splits", B(&self.device_feature_partition_splits_pool)),
            ("all-partition-splits", B(&splits_pool)),
            ("partition-indexes", B(&self.device_partition_index_pool)),
            ("partition-info", B(&self.device_partition_info_pool)),
            ("small-side-indexes", B(&self.small_side_indexes)),
            ("small-side-index-to-partition", B(&self.small_side_index_to_partition_numbers)),
            ("partitions", B(&self.device_partitions)),
            ("directions", B(&self.directions)),
            ("non-zero-direction-indices", B(&self.non_zero_direction_indices)),
            ("num-non-zero-direction-indices", B(&self.num_non_zero_direction_indices)),
        ];
        let scalars = [("levels", o.device_levels as i64 + 1), ("num-rows", nr as i64), ("num-active-features", naf as i64), ("num-active-buckets", nab as i64)];
        let params = &program.program.params[..];
        let mut bound = vec![None; params.len()];
        for (name, b) in buffers {
            *bound.get_mut(program.param(name).ok_or_else(|| format!("train-levels has no parameter {name}"))?).unwrap() = Some(b);
        }
        let has_subsets = data.active_features_in.iter().any(|&f| o.features[f as usize].subsets);
        let mut launcher = Levels { part: self, buffers: bound, params, depth: 0, has_subsets };
        rerail_uglycl::run(program, &scalars, &mut launcher)?;
        let mut q = self.depth_queue.borrow_mut();
        q.enqueue_copy_between_device_regions(&self.device_tree_depth_info, &result_tree_depth_info, 0, 0, std::mem::size_of::<TreeDepthInfo>() as u64);
        let continuation = continuation_to.map(|(a, b, c)| {
            for (src, dst) in [(&self.device_partitions, &a), (&self.device_w_all_pool, &b), (&self.device_partition_index_pool, &c)] {
                q.enqueue_copy_between_device_regions(src, dst, 0, 0, src.length());
            }
            (a, b, c)
        });
        Ok(ScheduledTree { event: q.flush(), partition_splits: splits_pool, tree_depth_info: result_tree_depth_info, continuation, slot })
    }

    /// Builds the tree from the finished partitions' splits (the work must have completed), continuing on the host
    /// the partitions the device left active when the tree is deeper than its levels (from their depth, to the
    /// tree's: upstream's continuation, behind its early return, started a level too deep and went a level too
    /// far, and read pools the next tree had since overwritten).
    pub fn finish(&self, tree_number: i32, debug_name: &str, data: &PartitionControlData, scheduled: &ScheduledTree) -> Result<Tree, String> {
        Ok(self.finish_with_depth(tree_number, debug_name, data, scheduled)?.0)
    }

    /// `finish`, with the depth the device reached (the host trained the levels from there).
    pub fn finish_with_depth(&self, _tree_number: i32, _debug_name: &str, data: &PartitionControlData, scheduled: &ScheduledTree) -> Result<(Tree, u32), String> {
        let o = self.owner;
        let tree_depth_info = transfer_to_host_sync::<TreeDepthInfo>(&scheduled.tree_depth_info, 1)[0];
        let stopped = tree_depth_info.status == TREE_DEPTH_STATUS_STOPPED;
        if tree_depth_info.status != 0 && !stopped {
            return Err(format!("the device stopped with status {}: {}", tree_depth_info.status as i32, print_tree_depth_info(&tree_depth_info)));
        }
        if !stopped && tree_depth_info.depth != o.device_levels || stopped && tree_depth_info.depth >= o.device_levels {
            return Err(format!("the device reached depth {} of {} (status {})", tree_depth_info.depth, o.device_levels, tree_depth_info.status));
        }
        let device_depth = tree_depth_info.depth;
        if device_depth < o.tree_max_depth && scheduled.continuation.is_none() {
            return Err(format!("the device stopped at depth {device_depth} with nothing to continue from"));
        }
        let num_finished_partitions = tree_depth_info.num_finished_partitions as usize;
        let all_partition_splits = transfer_to_host_sync::<IndexedPartitionSplit>(&scheduled.partition_splits, num_finished_partitions);
        let mut tree = Tree::new();
        let mut leaves = finished_leaves(&mut tree, &all_partition_splits);
        if let Some((partitions, w_all, indexes)) = &scheduled.continuation {
            let nap = tree_depth_info.num_active_partitions as usize;
            let partitions = transfer_to_host_sync::<RowPartitionInfo>(partitions, o.num_rows as usize);
            let w_all = transfer_to_host_sync::<W>(w_all, nap);
            let indexes = transfer_to_host_sync::<PartitionIndex>(indexes, nap);
            let decoded_rows = transfer_to_host_sync::<RowWeights>(data.decoded_rows(o), o.num_rows as usize);
            let mut features = o.features.to_vec();
            for (i, f) in features.iter_mut().enumerate() {
                f.active = data.feature_is_active[i] != 0;
            }
            let new_leaves = split_and_recurse_partitioned(device_depth as i32, o.tree_max_depth as i32, &mut tree, None, data.num_active_buckets, &data.bucket_numbers, &features, &data.active_features_in, &decoded_rows, &partitions, &w_all, &indexes, o.fs)?;
            leaves.1.extend(new_leaves);
        }
        tree.root = extract_tree(0, &mut tree, PartitionIndex::root(), &leaves.0, &leaves.1, o.features, o.fs)?;
        Ok((tree, device_depth))
    }
}

impl<'o, 'a> FeatureSamplingTrainerPartition<'o, 'a> {
    /// `finish`, the tree built flat (`FlatTree`) straight from the device's splits: no `Tree`, no maps. A tree the
    /// host continues (deeper than the device's levels) is built as a `Tree` and flattened. `None` for a tree with no
    /// root, which the caller makes a leaf of.
    pub fn finish_flat(&self, data: &PartitionControlData, scheduled: &ScheduledTree, cols: &crate::randomforest_predict::FlatColumns) -> Result<Option<crate::randomforest_predict::FlatTree>, String> {
        let o = self.owner;
        let tree_depth_info = transfer_to_host_sync::<TreeDepthInfo>(&scheduled.tree_depth_info, 1)[0];
        let stopped = tree_depth_info.status == TREE_DEPTH_STATUS_STOPPED;
        if tree_depth_info.status != 0 && !stopped {
            return Err(format!("the device stopped with status {}: {}", tree_depth_info.status as i32, print_tree_depth_info(&tree_depth_info)));
        }
        if !stopped && tree_depth_info.depth != o.device_levels || stopped && tree_depth_info.depth >= o.device_levels {
            return Err(format!("the device reached depth {} of {} (status {})", tree_depth_info.depth, o.device_levels, tree_depth_info.status));
        }
        // Partitions left active short of the tree's depth: the host continues them, on a `Tree`.
        if tree_depth_info.depth < o.tree_max_depth && tree_depth_info.num_active_partitions > 0 {
            let t0 = std::time::Instant::now();
            let tree = self.finish(0, "flat", data, scheduled)?;
            let out = tree.root.is_some().then(|| crate::randomforest_predict::FlatTree::from_tree(o.fs, &tree)).transpose();
            if KERNEL_PROFILE_ON.load(Ordering::Relaxed)
                && let Ok(mut g) = KERNEL_PROFILE.lock()
                && let Some(ref mut snap) = *g
            {
                snap.trees_total += 1;
                snap.trees_host_continued += 1;
                snap.host_continue_s += t0.elapsed().as_secs_f64();
                snap.device_depth_sum += tree_depth_info.depth as u64;
                snap.active_parts_at_stop_sum += tree_depth_info.num_active_partitions as u64;
            }
            return out;
        }
        // Read in place: the tree's work is done, and its slot is not reused before `release`.
        let n = tree_depth_info.num_finished_partitions as usize;
        if n * std::mem::size_of::<IndexedPartitionSplit>() > scheduled.partition_splits.length() as usize {
            return Err(format!("{n} finished partitions past the splits pool"));
        }
        let t0 = std::time::Instant::now();
        let splits = unsafe { std::slice::from_raw_parts(scheduled.partition_splits.contents().cast::<IndexedPartitionSplit>(), n) };
        let res = FlatBuilder::new(splits, &mut self.table.borrow_mut(), cols).build();
        if KERNEL_PROFILE_ON.load(Ordering::Relaxed)
            && let Ok(mut g) = KERNEL_PROFILE.lock()
            && let Some(ref mut snap) = *g
        {
            snap.trees_total += 1;
            snap.flat_build_s += t0.elapsed().as_secs_f64();
            snap.device_depth_sum += tree_depth_info.depth as u64;
        }
        res
    }
}

/// `finished_leaves` and `extract_tree` then `FlatTree::from_tree`, at once: each partition's split and leaf in an
/// open-addressed table by partition index (`PartitionTable`: a split's insert replaces the partition's split and
/// removes its leaf, its sides insert their leaves, as the maps did), and the tree emitted in preorder from the root.
struct FlatBuilder<'s> {
    splits: &'s [IndexedPartitionSplit],
    table: &'s mut PartitionTable,
    cols: &'s crate::randomforest_predict::FlatColumns,
    tree: crate::randomforest_predict::FlatTree,
}

/// A partition's entry: its split (a place in the splits, `NO_SPLIT` for none) and its leaf's weights.
#[derive(Clone, Copy, Default)]
struct PartitionEntry {
    key: u32,
    generation: u32,
    split: u32,
    leaf: Option<W>,
}

const NO_SPLIT: u32 = u32::MAX;

/// Partitions' entries by index, kept from tree to tree (a tree's are those of its generation: nothing is
/// cleared), linear probing in a power of two at least twice the entries.
#[derive(Default)]
pub struct PartitionTable {
    entries: Vec<PartitionEntry>,
    generation: u32,
}

impl PartitionTable {
    /// Starts a tree of at most `n` partitions.
    fn start(&mut self, n: usize) {
        let want = (2 * n + 16).next_power_of_two();
        self.generation = self.generation.wrapping_add(1);
        if self.entries.len() < want || self.generation == 0 {
            self.entries = vec![PartitionEntry::default(); want.max(self.entries.len())];
            self.generation = 1;
        }
    }

    fn slot(&self, key: u32) -> usize {
        let mask = self.entries.len() - 1;
        let mut at = (key.wrapping_mul(0x9E37_79B1) as usize) & mask;
        loop {
            let e = &self.entries[at];
            if e.generation != self.generation || e.key == key {
                return at;
            }
            at = (at + 1) & mask;
        }
    }

    fn entry(&mut self, key: u32) -> &mut PartitionEntry {
        let at = self.slot(key);
        let g = self.generation;
        let e = &mut self.entries[at];
        if e.generation != g {
            *e = PartitionEntry { key, generation: g, split: NO_SPLIT, leaf: None };
        }
        e
    }

    fn get(&self, key: u32) -> Option<&PartitionEntry> {
        let e = &self.entries[self.slot(key)];
        (e.generation == self.generation).then_some(e)
    }
}

impl<'s> FlatBuilder<'s> {
    fn new(all: &'s [IndexedPartitionSplit], table: &'s mut PartitionTable, cols: &'s crate::randomforest_predict::FlatColumns) -> Self {
        // Each valid split and its two sides: at most three partitions a split.
        table.start(3 * all.len());
        for (at, s) in all.iter().enumerate() {
            if s.index == PartitionIndex::none() || !s.split.valid() {
                continue;
            }
            let e = table.entry(s.index.index);
            e.split = at as u32;
            e.leaf = None;
            if s.split.left.count() == 0 && s.split.right.count() == 0 {
                continue;
            }
            table.entry(s.index.left_child().index).leaf = Some(s.split.left);
            table.entry(s.index.right_child().index).leaf = Some(s.split.right);
        }
        FlatBuilder { splits: all, table, cols, tree: Default::default() }
    }

    fn build(mut self) -> Result<Option<crate::randomforest_predict::FlatTree>, String> {
        let root = self.emit(PartitionIndex::root(), 0)?;
        Ok(root.map(|r| {
            self.tree.root = r;
            self.tree
        }))
    }

    fn leaf(&mut self, w: &W, depth: u32) -> i32 {
        let total = w.v[0].to_f32() + w.v[1].to_f32();
        let leaf = (self.tree.leaf_preds.len() / 2) as i32;
        self.tree.leaf_preds.extend_from_slice(&[w.v[0].to_f32() / total, w.v[1].to_f32() / total]);
        self.tree.depth = self.tree.depth.max(depth);
        -(leaf + 1)
    }

    /// The subtree at `p` (`extract_tree`'s cases), `None` where there is none.
    fn emit(&mut self, p: PartitionIndex, depth: u32) -> Result<Option<i32>, String> {
        let Some(&e) = self.table.get(p.index) else { return Ok(None) };
        if let Some(w) = e.leaf {
            return Ok(Some(self.leaf(&w, depth)));
        }
        if e.split == NO_SPLIT {
            return Ok(None);
        }
        let s = self.splits[e.split as usize].split;
        if s.left.count() + s.right.count() == 0 {
            return Ok(None);
        }
        let total = s.left + s.right;
        if total.v[0].to_f32() == 0.0 || total.v[1].to_f32() == 0.0 {
            return Ok(None);
        }
        let f = s.feature as usize;
        let (column, bits, kind) = (self.cols.column[f], self.cols.bits[f], self.cols.kind[f]);
        if column == u16::MAX {
            return Err("get_node: feature without a column".into());
        }
        if s.value < 0 {
            return Err("a node with no split bucket (not from the random forest trainer)".into());
        }
        let split_bucket = if kind == 2 {
            let at = (self.tree.subsets.len() / 16) as u32;
            self.tree.subsets.extend_from_slice(&s.subset);
            at
        } else {
            s.value as u32
        };
        let at = self.tree.nodes.len();
        self.tree.nodes.push(crate::randomforest_predict::PredictNode { feature: column, bucket_bits: bits, ordinal: kind, split_bucket, child_true: 0, child_false: 0 });
        let t = match self.emit(p.left_child(), depth + 1)? {
            Some(t) => t,
            None => self.leaf(&s.left, depth + 1),
        };
        let f = match self.emit(p.right_child(), depth + 1)? {
            Some(f) => f,
            None => self.leaf(&s.right, depth + 1),
        };
        self.tree.nodes[at].child_true = t;
        self.tree.nodes[at].child_false = f;
        Ok(Some(at as i32))
    }
}

/// Same as `finished_leaves`, over packed `CompactIndexedSplit` level ranges + `packed_subsets`.
pub fn finished_leaves_compact(
    tree: &mut Tree,
    ranges: &[LevelSplitRange],
    packed_splits: &[CompactIndexedSplit],
    packed_subsets: &[u32],
) -> (BTreeMap<PartitionIndex, PartitionSplit>, BTreeMap<PartitionIndex, Ptr>) {
    let mut all_splits: BTreeMap<PartitionIndex, PartitionSplit> = BTreeMap::new();
    let mut leaves: BTreeMap<PartitionIndex, Ptr> = BTreeMap::new();
    for r in ranges {
        let start = r.offset as usize;
        let end = start + r.count as usize;
        for s in &packed_splits[start..end] {
            if s.index == PartitionIndex::none() || !s.valid() {
                continue;
            }
            let mut subset = [0u32; 16];
            if s.subset_idx != u32::MAX {
                let src = (s.subset_idx as usize) * 16;
                subset.copy_from_slice(&packed_subsets[src..src + 16]);
            }
            let full = PartitionSplit {
                score: s.score,
                feature: s.feature,
                value: s.value,
                left: s.left,
                right: s.right,
                subset,
            };
            let index = s.index;
            all_splits.insert(index, full);
            leaves.remove(&index);
            if s.left.count() == 0 && s.right.count() == 0 {
                continue;
            }
            leaves.insert(index.left_child(), get_leaf(tree, &s.left));
            leaves.insert(index.right_child(), get_leaf(tree, &s.right));
        }
    }
    (all_splits, leaves)
}

/// `finish`'s reading of the finished partitions: each one's split, and leaves for its sides until a deeper split
/// replaces them.
pub fn finished_leaves(tree: &mut Tree, all_partition_splits: &[IndexedPartitionSplit]) -> (BTreeMap<PartitionIndex, PartitionSplit>, BTreeMap<PartitionIndex, Ptr>) {
    let mut all_splits: BTreeMap<PartitionIndex, PartitionSplit> = BTreeMap::new();
    let mut leaves: BTreeMap<PartitionIndex, Ptr> = BTreeMap::new();
    for split in all_partition_splits {
        if split.index == PartitionIndex::none() || !split.split.valid() {
            continue;
        }
        let index = split.index;
        all_splits.insert(index, split.split);
        leaves.remove(&index);
        if split.split.left.count() == 0 && split.split.right.count() == 0 {
            continue;
        }
        leaves.insert(index.left_child(), get_leaf(tree, &split.split.left));
        leaves.insert(index.right_child(), get_leaf(tree, &split.split.right));
    }
    (all_splits, leaves)
}

/// The tree from a schedule the device finished (`tree_depth_info.depth + 1 == max_depth`).
pub fn tree_from_splits(tree_depth_info: &TreeDepthInfo, all_partition_splits: &[IndexedPartitionSplit], max_depth: u32, features: &[Feature], fs: &DatasetFeatureSpace) -> Result<Tree, String> {
    assert_eq!(tree_depth_info.depth + 1, max_depth);
    let mut tree = Tree::new();
    let (all_splits, leaves) = finished_leaves(&mut tree, &all_partition_splits[..tree_depth_info.num_finished_partitions as usize]);
    tree.root = extract_tree(0, &mut tree, PartitionIndex::root(), &all_splits, &leaves, features, fs)?;
    Ok(tree)
}

/// Trains a tree over the rows on the device, from the root.
#[allow(clippy::too_many_arguments)]
pub fn train_partitioned_end_to_end(feature_vector_sampling: i32, _feature_sampling: i32, debug_name: &str, depth: i32, max_depth: i32, tree: &mut Tree, rows: &Rows, features: &[Feature], bucket_memory: FrozenMemoryRegionT<u32>, fs: &DatasetFeatureSpace) -> Result<Ptr, String> {
    #[cfg(test)]
    if depth != 0 {
        return crate::randomforest_recursive::train_partitioned_end_to_end_cpu(depth, max_depth, tree, rows, features, fs);
    }
    #[cfg(not(test))]
    if depth != 0 {
        return Err("train_partitioned_end_to_end requires depth == 0 (device/UglyKL path)".into());
    }
    let features_active: Vec<i32> = features.iter().enumerate().filter(|(_, f)| f.active).map(|(i, _)| i as i32).collect();
    let trainer = FeatureSamplingTrainerKernel::init(debug_name, max_depth, rows, features, bucket_memory, fs)?;
    *tree = trainer.train_partitioned(feature_vector_sampling, debug_name, &[features_active])?.remove(0);
    Ok(tree.root)
}

impl PartitionData {
    /// The features of the feature space: active when the column has more than one value, ordinal when its values
    /// are only numeric.
    pub fn new(fs: Arc<DatasetFeatureSpace>) -> Self {
        let mut features = vec![Feature::default(); fs.column_info.len()];
        for (hash, c) in &fs.column_info {
            let f = &mut features[c.index as usize];
            f.active = c.distinct_values > 1;
            f.buckets = c.buckets.clone();
            f.info = Some(*hash);
            f.ordinal = c.bucket_descriptions.is_only_numeric();
        }
        PartitionData { fs, rows: Rows::default(), bucket_memory: Default::default(), features }
    }

    /// Whether the categorical features' splits are CART's subsets (rerail's extension) or upstream's one bucket
    /// against the rest (the default).
    pub fn set_categorical_subsets(&mut self, subsets: bool) {
        for f in &mut self.features {
            f.subsets = subsets && !f.ordinal;
        }
    }

    pub fn clear(&mut self) {
        self.rows.clear();
        self.features.clear();
    }

    /// A bag: the rows reweighted by `counts` (each row's weight times its count times `scale`) and compacted to those
    /// with weight, numbered from zero, with the active features' buckets re-encoded over them in one block of
    /// memory (one device transfer). The weights are encoded as int multiples of the smallest when every one is
    /// exactly that, else as a table when there are fewer than 4096 of them, else as floats: the first format in
    /// which each weight decodes as itself.
    ///
    /// Departures, each a fault upstream: the int-multiple check was disabled (`!isInt && false`), so every bag
    /// was int multiples and weights that are not were rounded to them; the table's weight bits were those of zero
    /// weights (it was never chosen); a row with a count but no weight was left out of the rows but not of the
    /// buckets, so the two disagreed; the bucket lists were sized by the column's distinct values but written with
    /// the feature's bucket count. Inactive features carry no buckets (upstream kept the old ones, outside the
    /// bag's memory). The weights must total less than 2 (W32 accumulates them with 30 fraction bits).
    /// The data with its active features' buckets in one block (`bucket_memory`, as the device trainer takes
    /// them), copied as they are (every example's bucket; the rows unchanged).
    pub fn with_bucket_memory(&self, serializer: &mut MemorySerializer) -> PartitionData {
        let words: usize = self.features.iter().filter(|f| f.active).map(|f| f.buckets.storage.data().len()).sum();
        let mut block = serializer.allocate_writable_t::<u32>(words.max(1), 4096 /* page aligned */);
        let mut spans = Vec::new();
        let mut at = 0;
        for f in &self.features {
            spans.push(f.active.then(|| {
                let d = f.buckets.storage.data();
                block.data_mut()[at..at + d.len()].copy_from_slice(d);
                at += d.len();
                (at - d.len(), d.len())
            }));
        }
        let bucket_memory = serializer.freeze_t(&mut block);
        let features = self.features.iter().zip(spans).map(|(f, span)| {
            let buckets = match span {
                Some((start, len)) => BucketList { storage: FrozenMemoryRegionT::new(bucket_memory.raw().range(start * 4, (start + len) * 4)), ..f.buckets.clone() },
                None => BucketList::default(),
            };
            Feature { buckets, ..f.clone() }
        }).collect();
        PartitionData { fs: self.fs.clone(), rows: self.rows.clone(), bucket_memory, features }
    }

    pub fn reweight_and_compact(&self, counts: &[u32], scale: f64, serializer: &mut MemorySerializer) -> Result<PartitionData, String> {
        let n = self.rows.row_count();
        if counts.len() != n {
            return Err(format!("{} counts for {n} rows", counts.len()));
        }
        let weight_of = |i: usize| (self.rows.get_weight(i) as f64 * counts[i] as f64 * scale) as f32;
        let mut uniques = Vec::new();
        let mut total = 0f64;
        let mut keep = Vec::new();
        for i in 0..n {
            let w = weight_of(i);
            if !w.is_finite() || w < 0.0 {
                return Err(format!("row {i}: weight {w}"));
            }
            if w != 0.0 {
                keep.push(i);
                uniques.push(w);
                total += w as f64;
            }
        }
        if keep.is_empty() {
            return Err("no rows with weight".into());
        }
        if total >= 2.0 {
            return Err(format!("the weights total {total}: they must total less than 2"));
        }
        uniques.sort_by(f32::total_cmp);
        uniques.dedup();
        let min_weight = uniques[0];
        let int_multiple = || -> Option<WeightEncoder> {
            let max_factor = (uniques[uniques.len() - 1] / min_weight).round();
            if max_factor >= (1u64 << 32) as f32 {
                return None;
            }
            let enc = WeightEncoder { weight_format: WeightFormat::WfIntMultiple, weight_multiplier: min_weight, weight_bits: 32 - (max_factor as u32).leading_zeros() as i32, ..Default::default() };
            uniques.iter().all(|&w| enc.encode_weight(w).is_ok()).then_some(enc)
        };
        let weight_encoder = int_multiple().unwrap_or_else(|| {
            if uniques.len() < 4096 {
                // At most 16kb of table, in the cache.
                let mut t = serializer.allocate_writable_t::<f32>(uniques.len(), 4);
                t.data_mut().copy_from_slice(&uniques);
                let bits = 32 - (uniques.len() as u32 - 1).leading_zeros() as i32;
                WeightEncoder { weight_format: WeightFormat::WfTable, weight_format_table: serializer.freeze_t(&mut t), weight_bits: bits, weight_multiplier: 0.0 }
            } else {
                WeightEncoder { weight_format: WeightFormat::WfFloat, weight_bits: 32, ..Default::default() }
            }
        });
        let num_non_zero = keep.len();
        let mut src_rows = Rows { weight_encoder, targets: self.rows.targets.clone(), ..Default::default() };
        let mut writer = src_rows.get_row_writer(num_non_zero, num_non_zero, serializer, false, 1.0);
        for (k, &i) in keep.iter().enumerate() {
            let row = self.rows.get_row(i);
            let encoded_weight_ = src_rows.weight_encoder.encode_weight(weight_of(i))?;
            writer.add_row_with(&Row { label_: row.label(), encoded_weight_, example_num_: k as u32 }, self.rows.target_of(row.label(), row.example_num()));
        }
        src_rows = writer.freeze(serializer);

        // The active features' buckets over the kept rows, each encoded on its own (in parallel), then in one block.
        use rayon::prelude::*;
        let lists: Vec<Option<(Vec<u32>, i32, i32)>> = rerail_context::on_cores(|| {
            self.features.par_iter().carried().map(|f| {
                if !f.active {
                    return None;
                }
                let mut s = MemorySerializer;
                let mut bl = WritableBucketList::new(num_non_zero, f.buckets.num_buckets as u32, &mut s);
                for &i in &keep {
                    bl.write(f.buckets.get(self.rows.get_example_num(i)));
                }
                let frozen = bl.freeze(&mut s);
                Some((frozen.storage.data().to_vec(), frozen.entry_bits, frozen.num_buckets))
            }).collect()
        });
        let words: usize = lists.iter().flatten().map(|l| l.0.len()).sum();
        let mut block = serializer.allocate_writable_t::<u32>(words.max(1), 4096 /* page aligned */);
        let mut spans = Vec::new();
        let mut at = 0;
        for l in &lists {
            spans.push(l.as_ref().map(|l| {
                block.data_mut()[at..at + l.0.len()].copy_from_slice(&l.0);
                at += l.0.len();
                (at - l.0.len(), l.0.len(), l.1, l.2)
            }));
        }
        let bucket_memory = serializer.freeze_t(&mut block);
        let features = self.features.iter().zip(spans).map(|(f, span)| {
            let buckets = match span {
                Some((start, len, entry_bits, num_buckets)) => BucketList { storage: FrozenMemoryRegionT::new(bucket_memory.raw().range(start * 4, (start + len) * 4)), entry_bits, num_buckets, num_entries: num_non_zero },
                None => BucketList::default(),
            };
            Feature { active: f.active, ordinal: f.ordinal, subsets: f.subsets, info: f.info, buckets }
        }).collect();
        Ok(PartitionData { fs: self.fs.clone(), rows: src_rows, bucket_memory, features })
    }

    /// Splits the rows between two datasets by the split, keeping the example numbers (so the buckets are shared).
    pub fn split_without_reindex(&self, feature_to_split_on: usize, split_value: i32, subset: &CategorySet, serializer: &mut MemorySerializer) -> [PartitionData; 2] {
        let f = &self.features[feature_to_split_on];
        let highest = self.rows.highest_example_num() as usize;
        let mut writers = [0, 1].map(|_| self.rows.get_row_writer(self.rows.row_count(), highest, serializer, false, 1.0));
        let mut it = self.rows.get_row_iterator();
        for _ in 0..self.rows.row_count() {
            let row = it.get_row();
            let side = side_of(f.buckets.get(row.example_num()), split_value, subset, f);
            writers[side as usize].add_row_with(&row, self.rows.target_of(row.label(), row.example_num()));
        }
        let [w0, w1] = writers;
        [w0, w1].map(|w| PartitionData { fs: self.fs.clone(), rows: w.freeze(serializer), bucket_memory: self.bucket_memory.clone(), features: self.features.clone() })
    }

    /// Splits the rows between two datasets by the split, numbering each side's examples from zero and re-encoding
    /// the active features' buckets over each side's rows.
    pub fn split_and_reindex(&self, feature_to_split_on: usize, split_value: i32, subset: &CategorySet, serializer: &mut MemorySerializer) -> [PartitionData; 2] {
        let f = &self.features[feature_to_split_on];
        let n = self.rows.row_count();
        let mut lr = vec![false; n];
        let mut num_on_side = [0usize; 2];
        let mut writers = [0, 1].map(|_| self.rows.get_row_writer(n, n, serializer, true, 1.0));
        let mut it = self.rows.get_row_iterator();
        for side_of_row in lr.iter_mut() {
            let mut row = it.get_row();
            let side = side_of(f.buckets.get(row.example_num()), split_value, subset, f);
            *side_of_row = side;
            // The target by the row's example number here, before the side numbers it.
            let target = self.rows.target_of(row.label(), row.example_num());
            row.example_num_ = num_on_side[side as usize] as u32;
            num_on_side[side as usize] += 1;
            writers[side as usize].add_row_with(&row, target);
        }
        let mut sides = [self.features.clone(), self.features.clone()];
        for (i, feat) in self.features.iter().enumerate() {
            if !feat.active {
                continue;
            }
            let nb = feat.buckets.num_buckets as u32;
            let mut new_features = [WritableBucketList::new(num_on_side[0], nb, serializer), WritableBucketList::new(num_on_side[1], nb, serializer)];
            for (j, &side) in lr.iter().enumerate() {
                new_features[side as usize].write(feat.buckets.get(self.rows.get_example_num(j)));
            }
            for side in 0..2 {
                sides[side][i].buckets = new_features[side].freeze(serializer);
            }
        }
        let [w0, w1] = writers;
        let [f0, f1] = sides;
        [(w0, f0), (w1, f1)].map(|(w, features)| PartitionData { fs: self.fs.clone(), rows: w.freeze(serializer), bucket_memory: Default::default(), features })
    }

    /// Splits the rows by the split: re-indexed when the example numbers are sparse (fewer than a quarter used),
    /// when random access over the old ones would kill the cache.
    pub fn split(&self, feature_to_split_on: i32, split_value: i32, subset: &CategorySet, serializer: &mut MemorySerializer) -> Result<[PartitionData; 2], String> {
        if feature_to_split_on < 0 || feature_to_split_on as usize >= self.features.len() {
            return Err(format!("split on feature {feature_to_split_on} of {}", self.features.len()));
        }
        let use_ratio = self.rows.row_count() as f64 / self.rows.highest_example_num() as f64;
        Ok(if use_ratio < 0.25 { self.split_and_reindex(feature_to_split_on as usize, split_value, subset, serializer) } else { self.split_without_reindex(feature_to_split_on as usize, split_value, subset, serializer) })
    }

    /// Trains the tree under this data: partitioned (from the root, on the device), or recursively (test oracle only).
    #[cfg(test)]
    #[allow(clippy::too_many_arguments)]
    pub fn train(&self, feature_vector_sampling: i32, feature_sampling: i32, debug_name: &str, depth: i32, max_depth: i32, tree: &mut Tree, training_scheme: TrainingScheme) -> Result<Ptr, String> {
        if self.rows.row_count() == 0 {
            return Ok(Ptr::Null);
        }
        if self.rows.row_count() < 2 || depth >= max_depth {
            return Ok(get_leaf(tree, &self.rows.w_all));
        }
        let mut partitioned = None;
        match training_scheme {
            TrainingScheme::Partitioned => return self.train_partitioned(feature_vector_sampling, feature_sampling, debug_name, depth, max_depth, tree),
            TrainingScheme::BothAndCompare if depth == 0 => {
                let mut t = Tree::new();
                let p = self.train_partitioned(feature_vector_sampling, feature_sampling, debug_name, depth, max_depth, &mut t)?;
                partitioned = Some((t, p));
            }
            _ => {}
        }
        let (best_score, best_feature, best_split, w_left, w_right, _new_active, best_subset) = test_all(depth, &self.features, &self.rows, SplitCriterion::of(&self.fs));
        if best_feature == -1 {
            return Ok(get_leaf(tree, &self.rows.w_all));
        }
        let mut serializer = MemorySerializer;
        let [mut left_data, mut right_data] = self.split(best_feature, best_split, &best_subset, &mut serializer)?;
        let (left_rows, right_rows) = (left_data.rows.row_count(), right_data.rows.row_count());
        if left_rows == 0 || right_rows == 0 {
            return Err(format!("Invalid split in random forest: leftRows {left_rows} rightRows {right_rows} bestFeature {best_feature} bestSplit {best_split} wLeft {:?} wRight {:?}", w_left, w_right));
        }
        let scheme = if training_scheme == TrainingScheme::BothAndCompare { TrainingScheme::Recursive } else { training_scheme };
        let left = left_data.train(feature_vector_sampling, feature_sampling, debug_name, depth + 1, max_depth, tree, scheme)?;
        left_data.clear();
        let right = right_data.train(feature_vector_sampling, feature_sampling, debug_name, depth + 1, max_depth, tree, scheme)?;
        right_data.clear();
        let result = if left.is_some() && right.is_some() {
            get_node(tree, best_score as f32, best_feature, best_split, &best_subset, left, right, w_left, w_right, &self.features, &self.fs)?
        } else {
            get_leaf(tree, &(w_left + w_right))
        };
        if let Some((t, p)) = partitioned {
            let mut why = String::new();
            if !compare_trees(tree, result, &t, p, PartitionIndex::root(), &self.fs, &mut why) {
                return Err(format!("the recursive and partitioned trees differ:\n{why}"));
            }
        }
        Ok(result)
    }

    pub fn train_partitioned(&self, feature_vector_sampling: i32, feature_sampling: i32, debug_name: &str, depth: i32, max_depth: i32, tree: &mut Tree) -> Result<Ptr, String> {
        train_partitioned_end_to_end(feature_vector_sampling, feature_sampling, debug_name, depth, max_depth, tree, &self.rows, &self.features, self.bucket_memory.clone(), &self.fs)
    }

    /// Trains one tree per set of active features (`featuresActive`): partitioned, on the device in one trainer;
    /// otherwise each tree on its own copy of the data with only its features active (in parallel). A tree whose
    /// features give no split at the root is one leaf, the rows' distribution (upstream: no tree from the
    /// partitioned trainer, which a committee reads as 0/0, and an error from the recursive one).
    pub fn train_multiple_samplings(&self, feature_vector_sampling: i32, debug_name: &str, max_depth: i32, features_active: &[Vec<i32>], training_scheme: TrainingScheme) -> Result<Vec<Tree>, String> {
        let mut trees = self.train_multiple_samplings_raw(feature_vector_sampling, debug_name, max_depth, features_active, training_scheme)?;
        for t in &mut trees {
            if !t.root.is_some() {
                t.root = get_leaf(t, &self.rows.w_all);
            }
        }
        Ok(trees)
    }

    fn train_multiple_samplings_raw(&self, feature_vector_sampling: i32, debug_name: &str, max_depth: i32, features_active: &[Vec<i32>], training_scheme: TrainingScheme) -> Result<Vec<Tree>, String> {
        #[cfg(not(test))]
        let _ = training_scheme;
        #[cfg(test)]
        if training_scheme != TrainingScheme::Partitioned {
            use rayon::prelude::*;
            return rerail_context::on_cores(|| {
                features_active.par_iter().carried().enumerate().map(|(i, af)| {
                    let mut my_data = self.clone();
                    for f in my_data.features.iter_mut() {
                        f.active = false;
                    }
                    for &f in af {
                        my_data.features[f as usize].active = true;
                    }
                    let mut tree = Tree::new();
                    tree.root = my_data.train(feature_vector_sampling, i as i32, debug_name, 0, max_depth, &mut tree, training_scheme).map_err(|e| format!("Error training tree {i}: {e}"))?;
                    Ok(tree)
                }).collect()
            });
        }
        let trainer = FeatureSamplingTrainerKernel::init(debug_name, max_depth, &self.rows, &self.features, self.bucket_memory.clone(), &self.fs).map_err(|e| format!("Error training partition {debug_name}: {e}"))?;
        trainer.train_partitioned(feature_vector_sampling, debug_name, features_active).map_err(|e| format!("Error training partition {debug_name}: {e}"))
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::dataset_feature_space::{ColumnInfo, FeatureType};
    use crate::memory_region::FrozenMemoryRegion;
    use crate::randomforest_kernels as host;

    /// Rows with int-multiple weights (as the device decodes them) and the features given (bucket count, ordinal,
    /// the bucket of each row), their buckets in one blob; example numbers are row numbers.
    pub(crate) fn dataset_from(nr: u32, specs: &[(u32, bool)], bucket_of: &dyn Fn(usize, u32) -> u32, label: &dyn Fn(u32) -> bool, weight_multiplier: f32) -> PartitionData {
        let mut s = MemorySerializer;
        let enc = WeightEncoder { weight_format: WeightFormat::WfIntMultiple, weight_bits: 5, weight_multiplier, ..Default::default() };
        let mut w = RowWriter::new(&enc, nr as usize, nr as usize, &mut s, true, 1.0);
        for r in 0..nr {
            w.add_row_values(label(r), (1 + r % 3) as f32 * weight_multiplier, r).unwrap();
        }
        let rows = w.freeze(&mut s);
        let mut blob: Vec<u32> = Vec::new();
        let mut spans = Vec::new();
        for (f, &(nb, _)) in specs.iter().enumerate() {
            let mut bl = WritableBucketList::new(nr as usize, nb, &mut s);
            for r in 0..nr {
                bl.write(bucket_of(f, r));
            }
            let frozen = bl.freeze(&mut s);
            spans.push((blob.len(), frozen.storage.length(), frozen.entry_bits));
            blob.extend_from_slice(frozen.storage.data());
        }
        let mut whole = s.allocate_writable_t::<u32>(blob.len(), 4096);
        whole.data_mut().copy_from_slice(&blob);
        let bucket_memory = s.freeze_t(&mut whole);
        let mut fs = DatasetFeatureSpace::default();
        let mut features = Vec::new();
        for (f, &(start, len, entry_bits)) in spans.iter().enumerate() {
            let (nb, ordinal) = specs[f];
            let raw: FrozenMemoryRegion = bucket_memory.raw().range(start * 4, (start + len) * 4);
            let buckets = BucketList { storage: FrozenMemoryRegionT::new(raw), entry_bits, num_buckets: nb as i32, num_entries: nr as usize };
            let mut bucket_descriptions = crate::bucket::BucketDescriptions::default();
            bucket_descriptions.initialize_from(false, (0..nb).map(|v| v as f64).collect(), vec![], nb as i32).unwrap();
            let info = fs.add_column(ColumnInfo { column_name: format!("f{f}"), info: if ordinal { FeatureType::Real } else { FeatureType::Categorical }, index: -1, distinct_values: nb as i32, buckets: buckets.clone(), bucket_descriptions });
            features.push(Feature { active: true, ordinal, subsets: false, info: Some(info), buckets });
        }
        PartitionData { fs: Arc::new(fs), rows, bucket_memory, features }
    }

    /// Four features (8, 3 categorical, 50 and 16 buckets) over a label that is a function of them and a little
    /// noise.
    pub(crate) fn dataset(nr: u32) -> PartitionData {
        let bucket_of = move |f: usize, r: u32| match f {
            0 => r % 8,
            1 => r % 3,
            2 => (r * 7) % 50,
            _ => r * 16 / nr,
        };
        dataset_from(nr, &[(8, true), (3, false), (50, true), (16, true)], &bucket_of, &|r| ((r % 8 >= 3) ^ ((r * 7) % 50 < 10)) || r % 13 == 0, 1.0 / 4096.0)
    }

    fn hash(r: u32, f: u32) -> u32 {
        let mut x = r.wrapping_mul(0x9E37_79B9) ^ f.wrapping_mul(0x85EB_CA6B);
        x ^= x >> 15;
        x = x.wrapping_mul(0x2C1B_3C6D);
        x ^= x >> 12;
        x = x.wrapping_mul(0x297A_2D39);
        x ^ (x >> 15)
    }

    /// Fourteen coarse hashed features (4 to 8 buckets; two categorical with 3) over a label that depends on
    /// three of them and on heavy noise (3 rows in 8 flipped). Every partition stays impure and no split can peel
    /// off a few pure rows, so splits stay balanced and the width doubles level after level.
    pub(crate) fn deep_dataset(nr: u32) -> PartitionData {
        let mut specs: Vec<(u32, bool)> = (0..12).map(|f| (4 + f % 5, true)).collect();
        specs.extend([(3, false), (3, false)]);
        let nbs: Vec<u32> = specs.iter().map(|s| s.0).collect();
        let bucket_of = move |f: usize, r: u32| hash(r, f as u32) % nbs[f];
        let label = move |r: u32| {
            let (a, b, c) = (hash(r, 0) % 4, hash(r, 3) % 7, hash(r, 12) % 3);
            let noise = (r as u64).wrapping_mul(0xD6E8_FEB8_6659_FD93).rotate_right(29).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 61;
            (a < 2) ^ (b >= 4) ^ (c == 1) ^ (noise < 3)
        };
        // Totals stay below 2 (W32): weights 1..3 multiples, nr * 2 * m < 2.
        let m = 1.0 / (1u32 << (32 - nr.leading_zeros() + 1)) as f32;
        dataset_from(nr, &specs, &bucket_of, &label, m)
    }

    /// The same schedule as `schedule_training`, over the kernels' host forms; its tree.
    fn train_on_host(d: &PartitionData, max_depth_in: i32) -> Tree {
        let nr = d.rows.row_count() as u32;
        let nf = d.features.len();
        let max_depth = max_depth_in as u32 + 1;
        let mpc = 65535u32.min(1 << 16u32.min(max_depth_in as u32)) as usize;
        let decoded = host::decode_rows(&d.rows);
        let base = d.bucket_memory.data().as_ptr() as usize;
        let all: &[u32] = d.bucket_memory.data();
        let offsets: Vec<u32> = d.features.iter().map(|f| ((f.buckets.storage.data().as_ptr() as usize - base) / 4) as u32).chain([all.len() as u32 * 2]).collect();
        let entry_bits: Vec<u32> = d.features.iter().map(|f| f.buckets.entry_bits as u32).collect();
        let ordinal: Vec<u32> = d.features.iter().map(|f| f.kind()).collect();
        let active: Vec<u32> = (0..nf as u32).collect();
        let mut numbers = vec![0u32];
        for f in &d.features {
            numbers.push(numbers.last().unwrap() + f.buckets.num_buckets as u32);
        }
        let nab = *numbers.last().unwrap();
        let tti = [TreeTrainingInfo { num_rows: nr, max_depth: max_depth as u16, num_active_features: nf as u16, num_features: nf as u16, max_num_active_partitions: mpc as u16, num_active_buckets: nab, max_num_finished_partitions: u32::MAX, split_criterion: SplitCriterion::of(&d.fs).0, ..Default::default() }];
        let mut tdi = [TreeDepthInfo { num_active_partitions: 1, ..Default::default() }];
        let mut buckets = vec![W::default(); mpc * nab as usize];
        let mut w_all = vec![W::default(); mpc];
        w_all[0] = d.rows.w_all;
        for fidx in 0..nf as u32 {
            host::test_feature_kernel_host(fidx, nf as u32, 0..nr, &decoded, nr, all, &offsets, &numbers, &entry_bits, &active, &mut buckets);
        }
        let mut splits = vec![PartitionSplit::default(); mpc * nf];
        let mut all_splits = vec![IndexedPartitionSplit::default(); 4096];
        let mut indexes = vec![PartitionIndex::none(); mpc];
        let mut info = vec![PartitionInfo::default(); mpc];
        let mut ssi = vec![0u8; mpc];
        let mut ssi2p = vec![0u16; 256];
        let mut partitions = vec![RowPartitionInfo::default(); nr as usize];
        let mut work = vec![UpdateWorkEntry::default(); nr as usize / 2 + 2];
        let mut nndi = [0u32];
        for depth in 0..max_depth {
            for fidx in 0..nf as u32 {
                host::get_partition_splits_kernel(fidx, nf as u32, &tti, &numbers, &active, &ordinal, &buckets, &w_all, &mut splits, &tdi);
            }
            host::best_partition_split_kernel(&tti, &tdi, &active, &splits, &indexes, &mut all_splits);
            if depth == max_depth - 1 {
                continue;
            }
            host::assign_partition_numbers_kernel(&tti, &mut tdi, &all_splits, &mut indexes, &mut info, &mut ssi, &mut ssi2p);
            host::clear_buckets_kernel(0..nab, &tti, &tdi, &mut buckets, &mut w_all, &mut nndi, &ssi);
            host::update_partition_numbers_kernel(0..nr, &tti, &tdi, &mut partitions, &mut [], &mut nndi, &mut work, &ssi, &all_splits, &info, all, &offsets, &numbers, &entry_bits, &ordinal, &decoded);
            for fidxp1 in 0..=nf as u32 {
                host::update_buckets_kernel(0..nr, fidxp1, nf as u32 + 1, &tti, &tdi, &partitions, &[], &nndi, &work, &mut buckets, &mut w_all, &ssi, &ssi2p, &decoded, all, &offsets, &numbers, &entry_bits, &active, &ordinal);
            }
            host::fixup_buckets_kernel(0..nab, &tti, &tdi, &mut buckets, &mut w_all, &info, &ssi);
        }
        tree_from_splits(&tdi[0], &all_splits, max_depth, &d.features, &d.fs).unwrap()
    }

    fn depth_of(t: &Tree, p: Ptr) -> usize {
        match t.node(p) {
            Some(n) => 1 + depth_of(t, n.child_true).max(depth_of(t, n.child_false)),
            None => 0,
        }
    }

    /// Trees trained on Metal, every depth scheduled with no wait between them, are the trees the kernels' host forms
    /// train over the same schedule; several trees (feature samplings) scheduled before any is awaited each come
    /// out the same as trained alone.
    #[test]
    fn trees_trained_on_the_device_match_the_host_schedule() {
        if crate::gpu::shared::get().is_none() {
            eprintln!("no Metal device: skipped");
            return;
        }
        let d = dataset(2000);
        for max_depth in [1, 3, 5] {
            let mut tree = Tree::new();
            d.train_partitioned(0, 0, "test", 0, max_depth, &mut tree).unwrap_or_else(|e| panic!("{e}"));
            let reference = train_on_host(&d, max_depth);
            let mut why = String::new();
            assert!(compare_trees(&reference, reference.root, &tree, tree.root, PartitionIndex::root(), &d.fs, &mut why), "max depth {max_depth}:\n{why}");
            assert!(tree.node(tree.root).is_some(), "max depth {max_depth}: a root split");
            assert_eq!(depth_of(&tree, tree.root), max_depth as usize, "max depth {max_depth}");
        }
        let samplings = vec![vec![0, 1, 2, 3], vec![1, 2], vec![0, 3]];
        let trees = d.train_multiple_samplings(0, "test", 3, &samplings, TrainingScheme::Partitioned).unwrap();
        for (i, af) in samplings.iter().enumerate() {
            let mut one = d.clone();
            for (f, feat) in one.features.iter_mut().enumerate() {
                feat.active = af.contains(&(f as i32));
            }
            let mut alone = Tree::new();
            one.train_partitioned(0, 0, "alone", 0, 3, &mut alone).unwrap();
            let mut why = String::new();
            assert!(compare_trees(&alone, alone.root, &trees[i], trees[i].root, PartitionIndex::root(), &d.fs, &mut why), "sampling {i}:\n{why}");
            let used = |t: &Tree| {
                let mut fs = BTreeSet::new();
                let mut stack = vec![t.root];
                while let Some(p) = stack.pop() {
                    if let Some(n) = t.node(p) {
                        fs.insert(d.fs.print_feature(n.split.feature()));
                        stack.extend([n.child_true, n.child_false]);
                    }
                }
                fs
            };
            for f in used(&trees[i]) {
                assert!(af.iter().any(|&a| format!("f{a}") == f), "sampling {i} split on {f}");
            }
        }
    }

    fn train_with(d: &PartitionData, max_depth: i32, how: &str) -> Tree {
        let mut tree = Tree::new();
        match how {
            "device" => {
                d.train_partitioned(0, 0, how, 0, max_depth, &mut tree).unwrap_or_else(|e| panic!("{e}"));
            }
            "cpu" => {
                tree.root = crate::randomforest_recursive::train_partitioned_end_to_end_cpu(0, max_depth, &mut tree, &d.rows, &d.features, &d.fs).unwrap_or_else(|e| panic!("{e}"));
            }
            _ => {
                tree.root = d.train(0, 0, how, 0, max_depth, &mut tree, TrainingScheme::Recursive).unwrap_or_else(|e| panic!("{e}"));
            }
        }
        tree
    }

    fn same(a: &Tree, b: &Tree, fs: &DatasetFeatureSpace, what: &str) {
        let mut why = String::new();
        assert!(compare_trees(a, a.root, b, b.root, PartitionIndex::root(), fs, &mut why), "{what}:\n{why}");
    }

    /// The CPU's partitioned trainer (breadth first, small partitions depth first, then recursing per partition) and
    /// the recursive trainer (split the rows, train each side) give the tree the device gives. The deep data takes
    /// the CPU through the depth-first descent (partitions smaller than the bucket count) and the device past 254
    /// small sides at a level.
    #[test]
    fn cpu_partitioned_and_recursive_trees_match_the_device() {
        if crate::gpu::shared::get().is_none() {
            eprintln!("no Metal device: skipped");
            return;
        }
        // Upstream's categorical splits (one bucket against the rest), then CART's subsets.
        for d in with_both_categorical_splits(dataset(2000)) {
            let cart = d.features.iter().any(|f| f.subsets);
                let kind = if cart { "subsets" } else { "one vs rest" };
            for max_depth in [1, 3, 6] {
                let device = train_with(&d, max_depth, "device");
                // (Its categorical feature's 3 buckets split best one against two here; the regression test finds
                // wider subsets.)
                assert!(cart || subset_splits(&device) == 0, "{kind}, max depth {max_depth}: subset splits");
                same(&device, &train_with(&d, max_depth, "cpu"), &d.fs, &format!("{kind}: cpu, max depth {max_depth}"));
                same(&device, &train_with(&d, max_depth, "recursive"), &d.fs, &format!("{kind}: recursive, max depth {max_depth}"));
            }
        }
        let d = deep_dataset(20000);
        let device = train_with(&d, 10, "device");
        same(&device, &train_with(&d, 10, "cpu"), &d.fs, "deep, cpu");
        same(&device, &train_with(&d, 10, "recursive"), &d.fs, "deep, recursive");
        let mut widths = vec![0usize; 12];
        let mut stack = vec![(device.root, 0usize)];
        while let Some((p, k)) = stack.pop() {
            if let Some(n) = device.node(p) {
                widths[k] += 1;
                stack.extend([(n.child_true, k + 1), (n.child_false, k + 1)]);
            }
        }
        assert!(widths.iter().any(|&w| w > 254), "a level wider than 254 partitions: {widths:?}");
    }

    /// `d` with upstream's categorical splits, and with CART's.
    pub(crate) fn with_both_categorical_splits(d: PartitionData) -> [PartitionData; 2] {
        let mut cart = d.clone();
        cart.set_categorical_subsets(true);
        [d, cart]
    }

    /// `d` with leaves of at least `m` rows.
    pub(crate) fn with_min_leaf(d: &PartitionData, m: u32) -> PartitionData {
        let mut d = d.clone();
        d.fs = Arc::new(DatasetFeatureSpace { min_leaf_examples: m, ..(*d.fs).clone() });
        d
    }

    /// The nodes of a tree.
    pub(crate) fn node_count(t: &Tree) -> usize {
        let mut n = 0;
        let mut stack = vec![t.root];
        while let Some(p) = stack.pop() {
            if let Some(node) = t.node(p) {
                n += 1;
                stack.extend([node.child_true, node.child_false]);
            }
        }
        n
    }

    /// The nodes whose split is a categorical subset of more than one bucket (CART's).
    pub(crate) fn subset_splits(t: &Tree) -> usize {
        let mut n = 0;
        let mut stack = vec![t.root];
        while let Some(p) = stack.pop() {
            if let Some(node) = t.node(p) {
                n += (node.split_subset.iter().map(|w| w.count_ones()).sum::<u32>() > 1) as usize;
                stack.extend([node.child_true, node.child_false]);
            }
        }
        n
    }

    /// `d` as a regression: each row's target in [0, 1] a function of its buckets with noise, its weight kept, the
    /// label real.
    pub(crate) fn as_regression(d: &PartitionData) -> PartitionData {
        let nr = d.rows.row_count() as u32;
        let mut s = MemorySerializer;
        let mut w = RowWriter::new(&d.rows.weight_encoder, nr as usize, nr as usize, &mut s, true, 1.0);
        let b = |f: usize, r: u32| d.features[f].buckets.get(r) as f32 / d.features[f].buckets.num_buckets as f32;
        for r in 0..nr {
            let t = (0.4 * b(0, r) + 0.3 * b(1, r) * b(3 % d.features.len(), r) + 0.2 * b(2, r) + 0.1 * (hash(r, 99) % 10) as f32 / 10.0).clamp(0.0, 1.0);
            w.add_row_target(t, d.rows.get_weight(r as usize), r).unwrap();
        }
        let mut fs = (*d.fs).clone();
        fs.label_info = FeatureType::Real;
        PartitionData { fs: Arc::new(fs), rows: w.freeze(&mut s), bucket_memory: d.bucket_memory.clone(), features: d.features.clone() }
    }

    /// Regression trees: the device, the device's schedule over the kernels' host forms, the CPU's partitioned
    /// trainer and the recursive trainer give the same tree.
    #[test]
    fn regression_trees_match_on_every_trainer() {
        if crate::gpu::shared::get().is_none() {
            eprintln!("no Metal device: skipped");
            return;
        }
        let sets = [(as_regression(&dataset(2000)), vec![1, 3, 6]), (as_regression(&deep_dataset(20000)), vec![10])];
        for (d0, depths) in sets {
            let mut variants: Vec<PartitionData> = with_both_categorical_splits(d0).into();
            variants.push(with_min_leaf(&variants[0], 5));
            for d in variants {
                let min_leaf = d.fs.min_leaf_examples;
                let cart = d.features.iter().any(|f| f.subsets);
                let kind = format!("{}, min leaf {min_leaf}", if cart { "subsets" } else { "one vs rest" });
                for &max_depth in &depths {
                    let device = train_with(&d, max_depth, "device");
                    assert!(device.node(device.root).is_some(), "a root split");
                    if max_depth >= 6 {
                        assert_eq!(subset_splits(&device) > 0, cart, "{kind}, max depth {max_depth}: subset splits");
                    }
                    if max_depth <= 6 {
                        same(&device, &train_on_host(&d, max_depth), &d.fs, &format!("{kind}: host schedule, max depth {max_depth}"));
                    }
                    if min_leaf > 1 {
                        let unlimited = train_with(&with_min_leaf(&d, 1), max_depth, "device");
                        if max_depth >= 10 {
                            assert!(node_count(&device) < node_count(&unlimited), "min leaf {min_leaf}, max depth {max_depth}: {} nodes, {} without", node_count(&device), node_count(&unlimited));
                        }
                    }
                    same(&device, &train_with(&d, max_depth, "cpu"), &d.fs, &format!("{kind}: cpu, max depth {max_depth}"));
                    same(&device, &train_with(&d, max_depth, "recursive"), &d.fs, &format!("{kind}: recursive, max depth {max_depth}"));
                }
            }
        }
    }

    fn train_device_levels(d: &PartitionData, max_depth: i32, levels: u32, samplings: &[Vec<i32>]) -> Vec<Tree> {
        let trainer = FeatureSamplingTrainerKernel::init_with_device_levels("levels", max_depth, &d.rows, &d.features, d.bucket_memory.clone(), &d.fs, levels).unwrap();
        assert_eq!(trainer.device_levels, levels.min(max_depth as u32));
        trainer.train_partitioned(0, "levels", samplings).unwrap_or_else(|e| panic!("{e}"))
    }

    /// Spike measurement for deep trees on the device: per tree depth, the nodes (the device's active partitions
    /// at that level), and the time of the device's 14 levels against the tree to depth 20 (the rest on the host).
    #[test]
    #[ignore = "spike measurement (deep trees on the device); run by name with --nocapture"]
    fn spike_deep_tree_widths_and_times() {
        if crate::gpu::shared::get().is_none() {
            return;
        }
        fn widths(t: &Tree, p: Ptr, d: usize, w: &mut Vec<usize>) {
            if let Some(n) = t.node(p) {
                if w.len() <= d {
                    w.resize(d + 1, 0);
                }
                w[d] += 1;
                let (a, b) = (n.child_true, n.child_false);
                widths(t, a, d + 1, w);
                widths(t, b, d + 1, w);
            }
        }
        let n: u32 = std::env::var("SPIKE_ROWS").ok().and_then(|v| v.parse().ok()).unwrap_or(20000);
        let d = deep_dataset(n);
        let all: Vec<Vec<i32>> = vec![(0..d.features.len() as i32).collect()];
        let _warm = train_device_levels(&d, 4, 4, &all);
        let t0 = std::time::Instant::now();
        let t14 = train_device_levels(&d, 14, 14, &all).remove(0);
        let device14 = t0.elapsed();
        let t0 = std::time::Instant::now();
        let t20 = train_device_levels(&d, 20, 14, &all).remove(0);
        let device14_host6 = t0.elapsed();
        let t0 = std::time::Instant::now();
        let trainer = FeatureSamplingTrainerKernel::init("spike", 20, &d.rows, &d.features, d.bucket_memory.clone(), &d.fs).unwrap();
        let (t20d, reached) = trainer.train_partitioned_with_depths(0, "spike", &all).unwrap().remove(0);
        let device20 = t0.elapsed();
        same(&t20, &t20d, &d.fs, "depth 20: 14 device levels and all on the device");
        eprintln!("rows {n}: depth 20 all on the device {device20:?} (reached {reached})");
        let mut w = Vec::new();
        widths(&t20, t20.root, 0, &mut w);
        let mut w14 = Vec::new();
        widths(&t14, t14.root, 0, &mut w14);
        eprintln!("rows {n}: depth 14 on the device {device14:?}; depth 20 (14 device + host) {device14_host6:?}");
        eprintln!("nodes per depth (depth 20): {w:?}");
        eprintln!("max width {}; widest level {}", w.iter().max().unwrap(), w.iter().enumerate().max_by_key(|x| x.1).unwrap().0);
    }

    /// A tree deeper than the device's levels continues on the host from the partitions the device left (the
    /// upstream fault: an early return gave the tree unfinished, and the code behind it was wrong). Whatever level
    /// the device stops at, the tree is the one the device gives alone; trees scheduled together continue each from
    /// its own partitions (they share the device's pools); and a tree deeper than the device's 14 levels is the one
    /// the CPU's partitioned trainer gives.
    #[test]
    fn deeper_trees_continue_on_the_host_where_the_device_stops() {
        if crate::gpu::shared::get().is_none() {
            eprintln!("no Metal device: skipped");
            return;
        }
        let all: Vec<i32> = (0..4).collect();
        let d = dataset(2000);
        let full = train_device_levels(&d, 6, 14, std::slice::from_ref(&all)).remove(0);
        for levels in [1, 2, 4, 5] {
            same(&full, &train_device_levels(&d, 6, levels, std::slice::from_ref(&all))[0], &d.fs, &format!("max depth 6, {levels} device levels"));
        }

        let d = deep_dataset(20000);
        let samplings: Vec<Vec<i32>> = vec![(0..14).collect(), vec![0, 3, 12, 5, 7], vec![1, 2, 3, 4, 13]];
        let alone: Vec<Tree> = samplings.iter().map(|s| train_device_levels(&d, 10, 14, std::slice::from_ref(s)).remove(0)).collect();
        for levels in [3, 7] {
            let together = train_device_levels(&d, 10, levels, &samplings);
            for (i, t) in together.iter().enumerate() {
                same(&alone[i], t, &d.fs, &format!("sampling {i}, {levels} device levels"));
            }
        }

        // Past the 14 levels that are never wider than the device's partitions: the device trains all 17 (this
        // tree is at most 735 wide), and the tree is the CPU's.
        let device = train_with(&d, 17, "device");
        let mut trainer = FeatureSamplingTrainerKernel::init("deep", 17, &d.rows, &d.features, d.bucket_memory.clone(), &d.fs).unwrap();
        assert_eq!(trainer.device_levels, 17);
        let cpu = train_with(&d, 17, "cpu");
        same(&device, &cpu, &d.fs, "max depth 17");
        assert!(depth_of(&device, device.root) > 14, "deeper than 14 levels: {}", depth_of(&device, device.root));
        let all14: Vec<Vec<i32>> = vec![(0..14).collect()];
        let (t, reached) = trainer.train_partitioned_with_depths(0, "deep", &all14).unwrap().remove(0);
        assert_eq!(reached, 17, "the device trains every level");
        same(&t, &cpu, &d.fs, "max depth 17, on the device");

        // A narrower device stops before the first level wider than its partitions, and the host continues from
        // there: the same tree.
        for width in [16, 100, 500] {
            trainer.max_partition_count = width;
            let (t, reached) = trainer.train_partitioned_with_depths(0, "narrow", &all14).unwrap().remove(0);
            assert!(reached < 17, "width {width}: the device stopped at {reached}");
            assert!(reached as usize >= (width as f64).log2() as usize, "width {width}: the device stopped at {reached}");
            same(&t, &cpu, &d.fs, &format!("max depth 17, width {width}"));
        }
    }
}
