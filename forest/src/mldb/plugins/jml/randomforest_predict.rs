//! Prediction with a trained random forest (rerail's addition; upstream predicted through the committee the
//! procedure saved, one example at a time, on the host).
//!
//! The rows to predict come as one bucket column per feature (`RowBuckets`: each column's values in the training's
//! buckets, `ColumnInfo::bucketize`), and every row goes the way training sent rows with its buckets
//! (`DecisionTree::predict_buckets`). Two forms, which give the same predictions:
//! - the committee of decision trees on the host (`Forest::committee`, `predict_host`), the reference;
//! - the forest flattened (`FlatForest`: nodes, roots, weights and the leaves' distributions) and predicted on the
//!   device, a batch of rows at once (`predictForestKernel`, a UKL kernel in randomforest_kernels_common.h, one
//!   thread per row over every tree; `predict_device`).
//!
//! A prediction is the two labels' weighted leaf distributions (label 1's is the probability the row is true).

#[cfg(test)]
use rerail_context::CarriedExt;
use std::collections::HashMap;

use crate::bucket::{BucketList, CellValue};
use crate::compute_kernel_grid::ComputeKernelArgument;
use crate::device::{alloc_uninitialized_array_sync, transfer_to_device_immutable, ComputeEvent, ComputeQueue};
use crate::dataset_feature_space::{ColumnData, DatasetFeatureSpace};
use crate::jml::committee::Committee;
use crate::jml::decision_tree::DecisionTree;
use crate::jml::split::Op;
use crate::jml::tree::{Ptr, Tree};
use crate::randomforest_kernels_metal::kernel;
use crate::randomforest_procedure::Forest;

/// The rows to predict: per feature (in the feature space's column order), the rows' buckets.
pub struct RowBuckets {
    pub columns: Vec<BucketList>,
    pub num_rows: usize,
}

impl RowBuckets {
    /// The rows given as values, per column in the feature space's column order, each bucketed as in training.
    pub fn from_values(fs: &DatasetFeatureSpace, columns: &[Vec<CellValue>]) -> Result<Self, String> {
        let num_rows = columns.first().map_or(0, |c| c.len());
        if columns.len() != fs.column_info.len() {
            return Err(format!("{} columns for a feature space of {}", columns.len(), fs.column_info.len()));
        }
        let mut out = Vec::with_capacity(columns.len());
        for (i, values) in columns.iter().enumerate() {
            if values.len() != num_rows {
                return Err("the columns differ in length".into());
            }
            out.push(fs.column(i).ok_or_else(|| format!("no column {i}"))?.bucketize(values));
        }
        Ok(RowBuckets { columns: out, num_rows })
    }
}

/// The bits of a column's buckets at prediction (`ColumnInfo::bucketize`: its buckets and the unseen one).
pub fn prediction_bucket_bits(column: &crate::dataset_feature_space::ColumnInfo) -> u32 {
    crate::bucket::highest_bit(crate::dataset_feature_space::unseen_bucket(&column.bucket_descriptions) + 1, 0) as u32 + 1
}

/// The column index of a feature.
fn column_index(fs: &DatasetFeatureSpace, feature: &crate::jml::feature::Feature) -> Result<usize, String> {
    let hash = fs.get_hash(*feature)?;
    Ok(fs.column_info.get(&hash).ok_or("a split's feature is not in the feature space")?.index as usize)
}

impl Forest {
    /// The forest as a committee of decision trees (two labels), each tree with its weight.
    pub fn committee(&self) -> Committee {
        let mut c = Committee::new(2);
        for (t, &w) in self.trees.iter().zip(&self.weights) {
            c.add(DecisionTree::new(t.clone(), 2), w);
        }
        c
    }

    /// The predictions on the host: the committee, each tree routing the row by its buckets.
    /// Retired from production now that UglyKL CPU AOT/JIT handles CPU prediction; kept as a test oracle.
    #[cfg(test)]
    pub fn predict_host(&self, rows: &RowBuckets) -> Result<Vec<[f32; 2]>, String> {
        HostForest::new(self).predict(rows)
    }
}

/// The committee on the host, built once (its trees and the features' columns), predicting batch after batch.
/// Retired from production; kept under `#[cfg(test)]` as a reference oracle for device parity tests.
#[cfg(test)]
pub struct HostForest {
    committee: Committee,
    index: std::collections::HashMap<crate::jml::feature::Feature, usize>,
}

#[cfg(test)]
impl HostForest {
    pub fn new(forest: &Forest) -> Self {
        let mut index = std::collections::HashMap::new();
        for (hash, c) in &forest.fs.column_info {
            index.insert(forest.fs.get_feature(*hash), c.index as usize);
        }
        HostForest { committee: forest.committee(), index }
    }

    /// The predictions for a batch of rows (in parallel from 256 rows).
    pub fn predict(&self, rows: &RowBuckets) -> Result<Vec<[f32; 2]>, String> {
        use rayon::prelude::*;
        let one = |r: usize| {
            let p = self.committee.predict(&|tree| tree.predict_buckets(&|f| rows.columns[self.index[f]].get(r as u32)));
            [p[0], p[1]]
        };
        Ok(if rows.num_rows < 256 { (0..rows.num_rows).map(one).collect() } else { rerail_context::on_cores(|| (0..rows.num_rows).into_par_iter().carried().map(one).collect()) })
    }
}

/// One node of a flattened forest (`PredictNode` in randomforest_kernels_common.h).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PredictNode {
    pub feature: u16,
    /// The bits of each of the feature's buckets (`RowBuckets` packs the feature's column with them).
    pub bucket_bits: u8,
    /// 1: true is below the split bucket; 0: true is the split bucket; 2: true is in subset `split_bucket`.
    pub ordinal: u8,
    pub split_bucket: u32,
    /// A node's index when at least 0; leaf -(child + 1) when below 0.
    pub child_true: i32,
    pub child_false: i32,
}
crate::memory_region::pod_struct!(PredictNode { feature, bucket_bits, ordinal, split_bucket, child_true, child_false });

/// A forest flattened for the device: every tree's nodes in one array, each tree's root, the trees' weights and
/// the leaves' distributions (two per leaf).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FlatForest {
    pub nodes: Vec<PredictNode>,
    pub roots: Vec<i32>,
    pub weights: Vec<f32>,
    pub leaf_preds: Vec<f32>,
    /// The categorical subset splits' sets, 16 words each (`PredictNode::split_bucket` of an `ordinal` 2 node).
    pub subsets: Vec<u32>,
    /// The deepest walk (nodes from a root to a leaf).
    pub max_depth: u32,
    pub num_features: usize,
    /// Each feature's bucket bits at prediction (`prediction_bucket_bits`), which the rows' columns must have.
    pub feature_bits: Vec<u32>,
}

impl FlatForest {
    /// The forest's prediction for one row on the host, from the row's bucket in each feature (the device's walk,
    /// `predictForestImpl`, tree after tree: the same leaves; the sums may differ in the last bit, in another order).
    pub fn predict_row(&self, buckets: &[u32]) -> Result<[f32; 2], String> {
        let (mut p0, mut p1) = (0f32, 0f32);
        for (&root, &w) in self.roots.iter().zip(&self.weights) {
            let mut at = root;
            for _ in 0..self.max_depth + 1 {
                if at < 0 {
                    break;
                }
                let n = &self.nodes[at as usize];
                let b = buckets[n.feature as usize];
                let is_true = match n.ordinal {
                    1 => b < n.split_bucket,
                    0 => b == n.split_bucket,
                    _ => b < 512 && (self.subsets[n.split_bucket as usize * 16 + (b >> 5) as usize] >> (b & 31)) & 1 != 0,
                };
                at = if is_true { n.child_true } else { n.child_false };
            }
            if at >= 0 {
                return Err("a walk did not reach a leaf".into());
            }
            let leaf = (-(at + 1)) as usize;
            p0 += w * self.leaf_preds[2 * leaf];
            p1 += w * self.leaf_preds[2 * leaf + 1];
        }
        Ok([p0, p1])
    }

    pub fn new(forest: &Forest) -> Result<Self, String> {
        let trees = forest.trees.iter().map(|t| FlatTree::from_tree(&forest.fs, t)).collect::<Result<Vec<_>, _>>()?;
        Ok(FlatForest::from_trees(&forest.fs, trees, forest.weights.clone()))
    }

    /// The forest of flat trees (each tree's arrays after the last's), each with its weight.
    pub fn from_trees(fs: &DatasetFeatureSpace, trees: Vec<FlatTree>, weights: Vec<f32>) -> Self {
        let nf = fs.column_info.len();
        let feature_bits = (0..nf).map(|i| fs.column(i).map_or(0, prediction_bucket_bits)).collect();
        let mut f = FlatForest { num_features: nf, feature_bits, weights, ..Default::default() };
        for t in trees {
            let (node, leaf, set) = (f.nodes.len() as i32, (f.leaf_preds.len() / 2) as i32, (f.subsets.len() / 16) as u32);
            let moved = |c: i32| if c >= 0 { c + node } else { c - leaf };
            f.roots.push(moved(t.root));
            f.nodes.extend(t.nodes.into_iter().map(|mut n| {
                n.child_true = moved(n.child_true);
                n.child_false = moved(n.child_false);
                if n.ordinal == 2 {
                    n.split_bucket += set;
                }
                n
            }));
            f.leaf_preds.extend(t.leaf_preds);
            f.subsets.extend(t.subsets);
            f.max_depth = f.max_depth.max(t.depth);
        }
        f
    }

    fn flatten(&mut self, fs: &DatasetFeatureSpace, tree: &Tree, p: Ptr, depth: u32) -> Result<i32, String> {
        match p {
            Ptr::Null => Err(format!("a tree with no node or leaf where one is needed (depth {depth}, {} nodes so far)", self.nodes.len())),
            Ptr::Leaf(_) => {
                let pred = tree.pred(p);
                if pred.len() != 2 {
                    return Err(format!("a leaf with {} labels (2 expected)", pred.len()));
                }
                let leaf = (self.leaf_preds.len() / 2) as i32;
                self.leaf_preds.extend_from_slice(pred);
                self.max_depth = self.max_depth.max(depth);
                Ok(-(leaf + 1))
            }
            Ptr::Node(_) => {
                let node = tree.node(p).unwrap();
                if node.split_bucket < 0 {
                    return Err("a node with no split bucket (not from the random forest trainer)".into());
                }
                let at = self.nodes.len();
                let feature = column_index(fs, node.split.feature())?;
                let column = fs.column(feature).ok_or("a split's feature has no column")?;
                if node.split_bucket > u16::MAX as i32 || feature > u16::MAX as usize {
                    return Err("a split past 65535 buckets or features".into());
                }
                // A categorical subset split: its set's place among the subsets.
                let (split_bucket, ordinal) = if !node.split_subset.is_empty() {
                    let at = self.subsets.len() / 16;
                    if node.split_subset.len() != 16 {
                        return Err("a subset not of 512 buckets".into());
                    }
                    self.subsets.extend_from_slice(&node.split_subset);
                    (at as u32, 2)
                } else {
                    (node.split_bucket as u32, (node.split.op() == Op::Less) as u8)
                };
                self.nodes.push(PredictNode {
                    feature: feature as u16,
                    bucket_bits: prediction_bucket_bits(column) as u8,
                    split_bucket,
                    ordinal,
                    child_true: 0,
                    child_false: 0,
                });
                let t = self.flatten(fs, tree, node.child_true, depth + 1)?;
                let f = self.flatten(fs, tree, node.child_false, depth + 1)?;
                self.nodes[at].child_true = t;
                self.nodes[at].child_false = f;
                Ok(at as i32)
            }
        }
    }

    /// The predictions on the device, every row at once (the forest uploaded for this call; `DeviceForest` keeps it
    /// there).
    pub fn predict_device(&self, rows: &RowBuckets) -> Result<Vec<[f32; 2]>, String> {
        DeviceForest::new(self)?.predict(rows)
    }
}

/// One tree flattened (`FlatForest`'s layout, its indexes its own): its nodes, leaves' distributions and subsets,
/// its root, and its deepest walk.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FlatTree {
    pub nodes: Vec<PredictNode>,
    pub leaf_preds: Vec<f32>,
    pub subsets: Vec<u32>,
    pub root: i32,
    pub depth: u32,
}

impl FlatTree {
    /// A tree flattened (preorder: a node, then its true side, then its false side).
    pub fn from_tree(fs: &DatasetFeatureSpace, tree: &Tree) -> Result<FlatTree, String> {
        let mut f = FlatForest::default();
        let root = f.flatten(fs, tree, tree.root, 0)?;
        Ok(FlatTree { nodes: f.nodes, leaf_preds: f.leaf_preds, subsets: f.subsets, root, depth: f.max_depth })
    }
}

/// What a flat node needs of each trainer feature (by its index among the trainer's features), found once: its
/// column, its bucket bits at prediction, and its split's kind (`PredictNode::ordinal`).
#[derive(Clone, Debug, Default)]
pub struct FlatColumns {
    pub column: Vec<u16>,
    pub bits: Vec<u8>,
    pub kind: Vec<u8>,
}

impl FlatColumns {
    pub fn new(features: &[crate::randomforest_types::Feature], fs: &DatasetFeatureSpace) -> Result<FlatColumns, String> {
        let mut c = FlatColumns::default();
        for f in features {
            let (column, bits) = match f.info.and_then(|h| fs.column_info.get(&h)) {
                Some(info) if info.index <= u16::MAX as _ => (info.index as u16, prediction_bucket_bits(info) as u8),
                Some(_) => return Err("a feature past 65535 columns".into()),
                // A feature with no column is never split on (`get_node` refuses it).
                None => (u16::MAX, 0),
            };
            c.column.push(column);
            c.bits.push(bits);
            c.kind.push(if f.ordinal { 1 } else if f.subsets { 2 } else { 0 });
        }
        Ok(c)
    }
}

/// The threads of a prediction group: `predictForestKernel`'s `threadsPerGroup` row (rows times their lanes).
pub fn predict_group_threads() -> u32 {
    let k = crate::randomforest_kernels_metal::declared::KERNELS.iter().find(|k| k.name == "predictForestKernel").expect("predictForestKernel is declared");
    k.row("threadsPerGroup").and_then(|r| r.bounds.parse().ok()).expect("predictForestKernel's threadsPerGroup row is a number")
}

/// The threads a row takes in `predictForestKernel`: enough that a batch keeps the device's threads busy (about
/// 64k of them), at most one a tree and at most the group's threads; a power of 2.
pub fn lanes_per_row(num_rows: usize, num_trees: usize) -> u32 {
    let group = predict_group_threads() as usize;
    let want = (65536 / num_rows.max(1)).clamp(1, group).min(num_trees.max(1).next_power_of_two());
    // The largest power of 2 not above `want`.
    1 << (usize::BITS - 1 - want.leading_zeros())
}

/// `(lanes_per_row, threads_per_group)` for prediction on the active device: on CPU, uses `lanes_per_row = 1`
/// (each scalar `w = 1` thread walks all trees of one row with zero SIMD divergence, zero shuffles, and zero
/// barriers, sizing groups so small batches run inline and large batches balance evenly across CPU cores);
/// on GPU, uses the full 128-thread workgroup with tree-level lane splitting for small batches.
fn predict_shape(items: usize, num_trees: usize) -> (u32, u32) {
    let is_cpu = crate::gpu::shared::get().is_some_and(|s| rerail_gpu::vec::on(&s.device));
    if is_cpu {
        if std::env::var("RERAIL_CPU_RUST").is_ok_and(|v| v == "0") {
            // In CPU SSA JIT mode, launching with `block = [1, 1, 1]` selects `sg_lanes = 1`, compiling the
            // 1-lane prediction kernels once at `w = 1` scalar with real branches and zero tree-walk divergence.
            (1, 1)
        } else if items <= 16 {
            (1, 1)
        } else {
            let tpg = (items / 64).clamp(1, 64) as u32;
            (1, tpg)
        }
    } else {
        (lanes_per_row(items, num_trees), predict_group_threads())
    }
}

/// Flattened forests resident on the device, uploaded once and predicting batch after batch: every forest over
/// every row in one dispatch (a model of several forests, such as the K-bucket regressor's, is one wait). The rows'
/// and the predictions' buffers are kept from call to call (grown when a batch needs more), so a call allocates
/// nothing on the device: it writes the rows into the kept buffer, dispatches, waits and reads the predictions.
pub struct DeviceForest {
    nodes: crate::device::Buffer,
    roots: crate::device::Buffer,
    weights: crate::device::Buffer,
    leaves: crate::device::Buffer,
    subsets: crate::device::Buffer,
    forest_tree_start: crate::device::Buffer,
    feature_bits_buf: crate::device::Buffer,
    num_forests: u32,
    /// The most trees a forest has (the lanes a prediction takes).
    max_trees: u32,
    max_depth: u32,
    num_features: usize,
    feature_bits: Vec<u32>,
    scratch: std::sync::Mutex<Scratch>,
}

/// What a forest keeps from call to call: the rows' bucket columns and the predictions (with their capacities, in
/// u32 and f32), its queue (whose next command buffer is made as the last commits), and the launch plans by
/// (items, lanes a row, column stride): a call whose batch shape was seen before skips the grid's solve.
#[derive(Default)]
struct Scratch {
    data: Option<(crate::device::Buffer, usize)>,
    out: Option<(crate::device::Buffer, usize)>,
    queue: Option<ComputeQueue>,
    plans: HashMap<(usize, u32, usize), crate::compute_kernel_grid::GridLaunchPlan>,
    /// `predictValuesForestKernel` plans by `(items, lanes)`.
    fused_plans: HashMap<(usize, u32), crate::compute_kernel_grid::GridLaunchPlan>,
    /// `predict_values`: rowBuckets' plans by (rows, stride), and the columns' descriptions, numbers, codes and
    /// code tables.
    row_plans: HashMap<(usize, usize), crate::compute_kernel_grid::GridLaunchPlan>,
    columns: Option<(crate::device::Buffer, usize)>,
    numbers: Option<(crate::device::Buffer, usize)>,
    codes: Option<(crate::device::Buffer, usize)>,
    tables: Option<(crate::device::Buffer, usize)>,
    /// `predict_values`' next prediction, committed ahead and waiting on `event` (`Armed`), on the process's waiting queue (`gpu::shared`):
    /// a command buffer waiting on an event holds back the ones its queue commits after it.
    armed: Option<Armed>,
    armed_queue: Option<ComputeQueue>,
    event: Option<(crate::device::SharedEvent, u64)>,
}

/// A prediction of values encoded and committed before its rows are known (`predict_values`): its command buffer
/// waits on the forest's event reaching `value`, then buckets and predicts. A call writes its rows into the buffers it
/// reads and signals: the device starts at once, nothing encoded or committed on the call's path, and the next is
/// armed after. Its sizes are fixed when it is armed (the kernels' launch plans take `rows` and the stride): a call
/// of fewer rows packs only its own (`RB_WORDS`), the rest are bucket 0, and only its own are read back.
struct Armed {
    rows: usize,
    /// Each column's kind (categorical), and the code tables' room, as armed.
    categorical: Vec<bool>,
    tables: usize,
    /// Its categorical columns take buckets (`predict_columns`): their code tables are the identity, written when
    /// armed, not a call's names.
    identity: bool,
    bufs: ArmedBuffers,
    value: u64,
    pending: ComputeEvent,
}

/// An armed prediction's own buffers (none shared with the calls that are not armed).
struct ArmedBuffers {
    columns: crate::device::Buffer,
    numbers: crate::device::Buffer,
    codes: crate::device::Buffer,
    tables: crate::device::Buffer,
    data: crate::device::Buffer,
    out: crate::device::Buffer,
}

/// A column of rows to predict (`DeviceForest::predict_columns_timed`).
pub enum PredictColumn<'a> {
    /// Values, bucketed on the device by the feature space's numeric splits (a NaN is a null).
    Numbers(&'a [f64]),
    /// Buckets found by the caller (a categorical column's, `BucketRules::bucket_of_name`), passed through.
    Buckets(&'a [u32]),
}

impl PredictColumn<'_> {
    pub fn len(&self) -> usize {
        match self {
            PredictColumn::Numbers(v) => v.len(),
            PredictColumn::Buckets(v) => v.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// The words describing a column to `rowBuckets` (`ROW_BUCKET_WORDS` in the kernels).
const ROW_BUCKET_WORDS: usize = 8;

/// A feature space's bucket rules for prediction rows (`ColumnInfo::bucket_of`): numbers by the numeric splits,
/// strings by name, a null in bucket 0 when the column had nulls, anything else in the unseen bucket. Plain data,
/// built once per feature space: the host bucketizes by them (`bucket_of_number`, `bucket_of_name`) and the device
/// takes them (`DeviceBucketizer`), and they give the same buckets.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BucketRules {
    pub columns: Vec<BucketizerColumn>,
    /// Every numeric column's split keys (`order_key`), column after column.
    pub split_keys: Vec<i64>,
}

/// One column's rules (`BucketRules`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BucketizerColumn {
    pub bits: u32,
    pub split_start: u32,
    pub num_splits: u32,
    pub numeric_offset: u32,
    pub null_bucket: u32,
    pub unseen: u32,
    pub strings: HashMap<String, u32>,
}

impl BucketRules {
    pub fn new(fs: &DatasetFeatureSpace) -> Result<Self, String> {
        use crate::dataset_feature_space::{order_key, unseen_bucket};
        let mut keys: Vec<i64> = Vec::new();
        let mut columns = Vec::new();
        for i in 0..fs.column_info.len() {
            let c = fs.column(i).ok_or_else(|| format!("no column {i}"))?;
            let d = &c.bucket_descriptions;
            let unseen = unseen_bucket(d);
            let numeric = d.numeric.active;
            columns.push(BucketizerColumn {
                bits: prediction_bucket_bits(c),
                split_start: keys.len() as u32,
                num_splits: if numeric { d.numeric.splits.len() as u32 } else { 0 },
                numeric_offset: if numeric { d.numeric.offset } else { unseen },
                null_bucket: if d.has_nulls { 0 } else { unseen },
                unseen,
                strings: d.strings.buckets.iter().enumerate().map(|(j, s)| (s.clone(), d.strings.offset + j as u32)).collect(),
            });
            if numeric {
                keys.extend(d.numeric.splits.iter().map(|&s| order_key(s)));
            }
        }
        Ok(BucketRules { columns, split_keys: keys })
    }

    /// Column `c`'s bucket for a number (a NaN is a null), as `rowBucketOf` gives it.
    pub fn bucket_of_number(&self, c: usize, v: f64) -> u32 {
        let col = &self.columns[c];
        if v.is_nan() {
            return col.null_bucket;
        }
        let k = crate::dataset_feature_space::order_key(v);
        let splits = &self.split_keys[col.split_start as usize..(col.split_start + col.num_splits) as usize];
        col.numeric_offset + splits.partition_point(|&s| s < k) as u32
    }

    /// Column `c`'s bucket for a string (`None`: a null).
    pub fn bucket_of_name(&self, c: usize, name: Option<&str>) -> u32 {
        let col = &self.columns[c];
        match name {
            None => col.null_bucket,
            Some(n) => col.strings.get(n).copied().unwrap_or(col.unseen),
        }
    }
}

/// The bucket rules on the device (`DeviceForest::predict_values`).
pub struct DeviceBucketizer {
    columns: Vec<BucketizerColumn>,
    split_keys: crate::device::Buffer,
}

impl DeviceBucketizer {
    pub fn new(fs: &DatasetFeatureSpace) -> Result<Self, String> {
        Self::from_rules(&BucketRules::new(fs)?)
    }

    pub fn from_rules(rules: &BucketRules) -> Result<Self, String> {
        let shared = crate::gpu::shared::get().ok_or("no Metal device")?;
        let mut keys = rules.split_keys.clone();
        keys.push(0);
        Ok(DeviceBucketizer { columns: rules.columns.clone(), split_keys: transfer_to_device_immutable(&shared.device, &keys) })
    }
}

/// A kept buffer of at least `n` elements of `T` (`slot`'s when it is big enough, else a new one, twice the size).
fn kept<T>(device: &crate::device::DeviceRef, slot: &mut Option<(crate::device::Buffer, usize)>, n: usize) -> crate::device::Buffer {
    match slot {
        Some((b, cap)) if *cap >= n => b.clone(),
        _ => {
            let cap = (n * 2).max(1024);
            let b = alloc_uninitialized_array_sync::<T>(device, cap);
            *slot = Some((b.clone(), cap));
            b
        }
    }
}

impl DeviceForest {
    pub fn new(flat: &FlatForest) -> Result<Self, String> {
        Self::new_many(&[flat])
    }

    /// Several forests over the same feature space, predicted together: `predict` gives each row's predictions
    /// forest after forest.
    pub fn new_many(flats: &[&FlatForest]) -> Result<Self, String> {
        let first = flats.first().ok_or("no forest")?;
        let mut all = FlatForest { num_features: first.num_features, feature_bits: first.feature_bits.clone(), ..Default::default() };
        let mut starts = vec![0u32];
        for f in flats {
            if f.num_features != first.num_features || f.feature_bits != first.feature_bits {
                return Err("forests over different feature spaces".into());
            }
            let (node0, leaf0, subset0) = (all.nodes.len() as i32, (all.leaf_preds.len() / 2) as i32, (all.subsets.len() / 16) as u32);
            // A child is a node (at least 0) or a leaf (-(leaf + 1)): each moves past the forests before.
            let moved = |c: i32| if c >= 0 { c + node0 } else { c - leaf0 };
            all.nodes.extend(f.nodes.iter().map(|n| PredictNode {
                child_true: moved(n.child_true),
                child_false: moved(n.child_false),
                split_bucket: if n.ordinal == 2 { n.split_bucket + subset0 } else { n.split_bucket },
                ..*n
            }));
            all.roots.extend(f.roots.iter().map(|&r| moved(r)));
            all.weights.extend_from_slice(&f.weights);
            all.leaf_preds.extend_from_slice(&f.leaf_preds);
            all.subsets.extend_from_slice(&f.subsets);
            all.max_depth = all.max_depth.max(f.max_depth);
            starts.push(all.roots.len() as u32);
        }
        let shared = crate::gpu::shared::get().ok_or("no Metal device")?;
        let device = &shared.device;
        let one = [PredictNode::default()];
        Ok(DeviceForest {
            nodes: transfer_to_device_immutable(device, if all.nodes.is_empty() { &one[..] } else { &all.nodes }),
            roots: transfer_to_device_immutable(device, &all.roots),
            weights: transfer_to_device_immutable(device, &all.weights),
            leaves: transfer_to_device_immutable(device, &all.leaf_preds),
            subsets: transfer_to_device_immutable(device, if all.subsets.is_empty() { &[0u32; 16][..] } else { &all.subsets }),
            forest_tree_start: transfer_to_device_immutable(device, &starts),
            feature_bits_buf: transfer_to_device_immutable(device, if all.feature_bits.is_empty() { &[0u32][..] } else { &all.feature_bits }),
            num_forests: flats.len() as u32,
            max_trees: starts.windows(2).map(|w| w[1] - w[0]).max().unwrap_or(0),
            max_depth: all.max_depth,
            num_features: all.num_features,
            feature_bits: all.feature_bits,
            scratch: Default::default(),
        })
    }

    pub fn num_forests(&self) -> usize {
        self.num_forests as usize
    }

    /// The predictions for a batch of rows: their buckets written to the kept buffer, one dispatch, one wait. Row
    /// `r`'s prediction by forest `f` is at `r * num_forests() + f`.
    pub fn predict(&self, rows: &RowBuckets) -> Result<Vec<[f32; 2]>, String> {
        Ok(self.predict_timed(rows)?.0)
    }

    /// `predict`, with the seconds the GPU spent on the dispatch.
    pub fn predict_timed(&self, rows: &RowBuckets) -> Result<(Vec<[f32; 2]>, f64), String> {
        if rows.columns.len() != self.num_features {
            return Err(format!("{} columns for a forest over {}", rows.columns.len(), self.num_features));
        }
        if rows.num_rows == 0 {
            return Ok((Vec::new(), 0.0));
        }
        if let Some(i) = (0..self.num_features).find(|&i| rows.columns[i].entry_bits as u32 != self.feature_bits[i]) {
            return Err(format!("column {i} has {}-bit buckets, the forest's {}", rows.columns[i].entry_bits, self.feature_bits[i]));
        }
        let shared = crate::gpu::shared::get().ok_or("no Metal device")?;
        if Self::use_unified_scalar(&shared.device, rows.num_rows) {
            return self.predict_unified_scalar(rows);
        }
        let mut scratch = self.scratch.lock().map_err(|_| "a prediction panicked")?;
        // Every column at the same stride (the widest column's words), so a node finds its column without a load.
        let stride = rows.columns.iter().map(|c| c.storage.data().len()).max().unwrap_or(0) + 1;
        let words = stride * rows.columns.len() + 1;
        // Release any pending armed prediction before growing device buffers or lazily loading an uncached kernel
        // (avoids CUDA's context-wide sync during allocation / lazy module loading deadlocking against
        // `cuStreamWaitValue64` on `shared.waiting`).
        let items = rows.num_rows * self.num_forests as usize;
        let (lanes, _) = predict_shape(items, self.max_trees as usize);
        let kernel_name = if lanes == 1 || rerail_gpu::vec::on(&shared.device) { "predictForest1LaneKernel" } else { "predictForestKernel" };
        if (scratch.data.as_ref().is_none_or(|(_, cap)| *cap < words)
            || scratch.out.as_ref().is_none_or(|(_, cap)| *cap < items * 2)
            || !crate::randomforest_kernels_metal::kernel_cached(kernel_name))
            && let Some(a) = scratch.armed.take()
        {
            let _ = Self::fire(&scratch, &a);
        }
        let d_data = kept::<u32>(&shared.device, &mut scratch.data, words);
        let data = unsafe { std::slice::from_raw_parts_mut(d_data.contents().cast::<u32>(), words) };
        for (i, c) in rows.columns.iter().enumerate() {
            data[i * stride..i * stride + c.storage.data().len()].copy_from_slice(c.storage.data());
        }
        self.launch(&mut scratch, &d_data, rows.num_rows, stride)
    }

    /// The predictions on rows of values (`RowBuckets::from_values`'s columns as `ColumnData`, in the feature
    /// space's column order), bucketized on the device (`rowBuckets`) in the command buffer that predicts them; the
    /// host only copies the values and maps each categorical column's names (not its rows) to buckets.
    pub fn predict_values(&self, b: &DeviceBucketizer, columns: &[ColumnData]) -> Result<Vec<[f32; 2]>, String> {
        Ok(self.predict_values_timed(b, columns)?.0)
    }

    /// The predictions on rows given as columns of numbers (bucketed on the device by the feature space's splits) or
    /// of buckets (a categorical column's buckets the caller found, `BucketRules::bucket_of_name`), always through an
    /// armed prediction (`Armed`): the host copies the columns into its buffers and signals, nothing else. A call
    /// larger than the armed rows, or of other kinds, arms a larger one first.
    pub fn predict_columns_timed(&self, b: &DeviceBucketizer, columns: &[PredictColumn<'_>]) -> Result<(Vec<[f32; 2]>, f64), String> {
        if columns.len() != self.num_features || b.columns.len() != self.num_features {
            return Err(format!("{} columns and a bucketizer of {} for a forest over {}", columns.len(), b.columns.len(), self.num_features));
        }
        if let Some(i) = (0..self.num_features).find(|&i| b.columns[i].bits != self.feature_bits[i]) {
            return Err(format!("column {i} has {}-bit buckets, the forest's {}", b.columns[i].bits, self.feature_bits[i]));
        }
        let num_rows = columns.first().map_or(0, PredictColumn::len);
        if columns.iter().any(|c| c.len() != num_rows) {
            return Err("the columns differ in length".into());
        }
        if num_rows == 0 {
            return Ok((Vec::new(), 0.0));
        }
        let shared = crate::gpu::shared::get().ok_or("no Metal device")?;
        if Self::use_unified_scalar(&shared.device, num_rows) && self.use_fused() {
            let categorical: Vec<bool> = columns.iter().map(|c| matches!(c, PredictColumn::Buckets(_))).collect();
            return self.predict_direct_unified_scalar(b, &categorical, num_rows, |numbers, codes, stride| {
                let (mut num_at, mut code_at) = (0usize, 0usize);
                for c in columns {
                    match c {
                        PredictColumn::Numbers(v) => {
                            let at = num_at * stride;
                            numbers[at..at + v.len()].copy_from_slice(v);
                            num_at += 1;
                        }
                        PredictColumn::Buckets(v) => {
                            let at = code_at * stride;
                            codes[at..at + v.len()].copy_from_slice(v);
                            code_at += 1;
                        }
                    }
                }
            });
        }
        if rerail_gpu::vec::on(&shared.device) {
            let categorical: Vec<bool> = columns.iter().map(|c| matches!(c, PredictColumn::Buckets(_))).collect();
            return self.predict_direct_timed(b, &categorical, num_rows, |numbers, codes, stride| {
                let (mut num_at, mut code_at) = (0usize, 0usize);
                for c in columns {
                    match c {
                        PredictColumn::Numbers(v) => {
                            let at = num_at * stride;
                            numbers[at..at + v.len()].copy_from_slice(v);
                            num_at += 1;
                        }
                        PredictColumn::Buckets(v) => {
                            let at = code_at * stride;
                            codes[at..at + v.len()].copy_from_slice(v);
                            code_at += 1;
                        }
                    }
                }
            });
        }
        let mut scratch = self.scratch.lock().map_err(|_| "a prediction panicked")?;
        let categorical: Vec<bool> = columns.iter().map(|c| matches!(c, PredictColumn::Buckets(_))).collect();
        let a = match scratch.armed.take() {
            Some(a) if a.identity && a.rows >= num_rows && a.categorical == categorical => a,
            other => {
                if let Some(a) = other {
                    let _ = Self::fire(&scratch, &a);
                }
                let tables = Self::identity_words(b, &categorical);
                self.arm(&mut scratch, b, num_rows.next_power_of_two().max(64), categorical, tables, true, None)?
            }
        };
        let words: Vec<usize> = b.columns.iter().map(|c| crate::bucket::WritableBucketList::words_required(num_rows, (1u32 << c.bits) - 1)).collect();
        let fused = self.use_fused();
        Self::write_columns(b, columns, &a.bufs, a.rows, num_rows, &words, fused);
        let got = Self::fire(&scratch, &a).and_then(|()| {
            let items = num_rows * self.num_forests as usize;
            let out = unsafe { std::slice::from_raw_parts(a.bufs.out.contents().cast::<[f32; 2]>(), items) };
            if out.iter().any(|v| v[0].is_nan()) {
                return Err("a walk did not reach a leaf".to_owned());
            }
            Ok((out.to_vec(), a.pending.gpu_seconds()))
        });
        let Armed { rows, categorical, tables, bufs, .. } = a;
        scratch.armed = self.arm(&mut scratch, b, rows, categorical, tables, true, Some(bufs)).ok();
        got
    }

    /// Zero-allocation direct prediction into the armed GPU buffers: `write(numbers, codes, col_stride)` writes
    /// numeric columns (at `num_col * col_stride + r`) and pre-resolved bucket columns (at `cat_col * col_stride + r`)
    /// directly into mapped device memory, then fires one fused bucketize+walk kernel (no intermediate `Vec`s, no
    /// string hashing, no `rowBucketsKernel`).
    pub fn predict_direct_timed(
        &self,
        b: &DeviceBucketizer,
        categorical: &[bool],
        num_rows: usize,
        write: impl FnOnce(&mut [f64], &mut [u32], usize),
    ) -> Result<(Vec<[f32; 2]>, f64), String> {
        if categorical.len() != self.num_features || b.columns.len() != self.num_features {
            return Err(format!("{} columns and a bucketizer of {} for a forest over {}", categorical.len(), b.columns.len(), self.num_features));
        }
        if num_rows == 0 {
            return Ok((Vec::new(), 0.0));
        }
        let shared = crate::gpu::shared::get().ok_or("no Metal device")?;
        if Self::use_unified_scalar(&shared.device, num_rows) && self.use_fused() {
            return self.predict_direct_unified_scalar(b, categorical, num_rows, write);
        }
        let mut scratch = self.scratch.lock().map_err(|_| "a prediction panicked")?;
        if rerail_gpu::vec::on(&shared.device) {
            // On CPU there is no GPU driver submission latency to hide: run directly on `num_rows` without
            // pre-arming a 64-row background-queue command buffer.
            let device = &shared.device;
            let ncat = categorical.iter().filter(|&&c| c).count();
            let nnum = categorical.len() - ncat;
            let fused = self.use_fused();
            let d_columns = kept::<u32>(device, &mut scratch.columns, categorical.len() * ROW_BUCKET_WORDS);
            let d_numbers = kept::<u64>(device, &mut scratch.numbers, (nnum * num_rows).max(1));
            let d_codes = kept::<u32>(device, &mut scratch.codes, (ncat * num_rows).max(1));
            let table_words = if fused { 1 } else { Self::identity_words(b, categorical).max(1) };
            let d_tables = kept::<u32>(device, &mut scratch.tables, table_words);
            let desc = unsafe { std::slice::from_raw_parts_mut(d_columns.contents().cast::<u32>(), categorical.len() * ROW_BUCKET_WORDS) };
            let numbers = unsafe { std::slice::from_raw_parts_mut(d_numbers.contents().cast::<f64>(), nnum.max(1) * num_rows) };
            let codes = unsafe { std::slice::from_raw_parts_mut(d_codes.contents().cast::<u32>(), ncat.max(1) * num_rows) };
            write(numbers, codes, num_rows);
            let (mut num_at, mut code_at, mut at_table) = (0usize, 0usize, 0usize);
            let mut max_words = 0usize;
            for (i, (&is_cat, bc)) in categorical.iter().zip(&b.columns).enumerate() {
                let d = &mut desc[i * ROW_BUCKET_WORDS..(i + 1) * ROW_BUCKET_WORDS];
                d[1] = bc.bits;
                if fused {
                    d[7] = num_rows as u32;
                } else {
                    let w = crate::bucket::WritableBucketList::words_required(num_rows, (1u32 << bc.bits) - 1);
                    max_words = max_words.max(w);
                    d[7] = w as u32;
                }
                if is_cat {
                    let at = code_at * num_rows;
                    let n = 1u32 << bc.bits;
                    let kind = if fused { 2u32 } else { 1u32 };
                    (d[0], d[2], d[3], d[4], d[5], d[6]) = (kind, at as u32, n, at_table as u32, 0, bc.null_bucket);
                    if !fused {
                        let t = unsafe { std::slice::from_raw_parts_mut(d_tables.contents().cast::<u32>(), table_words) };
                        for v in 0..n as usize {
                            t[at_table + v] = v as u32;
                        }
                        t[at_table + n as usize] = bc.null_bucket;
                    }
                    code_at += 1;
                    at_table += n as usize + 1;
                } else {
                    let at = num_at * num_rows;
                    (d[0], d[2], d[3], d[4], d[5], d[6]) = (0, at as u32, bc.num_splits, bc.split_start, bc.numeric_offset, bc.null_bucket);
                    num_at += 1;
                }
            }
            let items = num_rows * self.num_forests as usize;
            let mut run_exec = || -> Result<(Vec<[f32; 2]>, f64), String> {
                if fused {
                    let Scratch { queue, fused_plans, out, .. } = &mut *scratch;
                    let d_out = kept::<f32>(device, out, items * 2);
                    let queue = queue.get_or_insert_with(|| ComputeQueue::new(&shared.queue));
                    self.encode_values_forest(fused_plans, queue, &d_columns, &d_numbers, &d_codes, &b.split_keys, &d_tables, &d_out, num_rows)?;
                    let event = queue.flush();
                    event.await_()?;
                    let out = unsafe { std::slice::from_raw_parts(d_out.contents().cast::<[f32; 2]>(), items) };
                    if out.iter().any(|v| v[0].is_nan()) {
                        return Err("a walk did not reach a leaf".into());
                    }
                    return Ok((out.to_vec(), event.gpu_seconds()));
                }
                use ComputeKernelArgument::{Buffer as B, Int};
                let stride = max_words + 1;
                let d_data = kept::<u32>(device, &mut scratch.data, stride * categorical.len() + 1);
                let k = kernel("rowBucketsKernel")?;
                let buffers: [(&str, &crate::device::BufferRef); 6] =
                    [("columns", &d_columns), ("numbers", &d_numbers), ("codes", &d_codes), ("splitKeys", &b.split_keys), ("codeTables", &d_tables), ("bucketDataOut", &d_data)];
                let key = (num_rows, stride);
                if !scratch.row_plans.contains_key(&key) {
                    let mut named = vec![("numRows", Int(num_rows as i64)), ("numColumns", Int(categorical.len() as i64)), ("columnStride", Int(stride as i64))];
                    named.extend(buffers.iter().map(|&(n, b)| (n, B(b))));
                    if scratch.row_plans.len() >= 64 {
                        scratch.row_plans.clear();
                    }
                    scratch.row_plans.insert(key, k.plan(&named, &[(categorical.len() * stride) as u32])?);
                }
                {
                    let Scratch { queue, row_plans: plans, .. } = &mut *scratch;
                    let queue = queue.get_or_insert_with(|| ComputeQueue::new(&shared.queue));
                    let mut ctx = queue.new_bind_context(k.function);
                    k.launch_plan(&plans[&key], &buffers, &mut ctx)?;
                }
                self.launch(&mut scratch, &d_data, num_rows, stride)
            };
            return run_exec();
        }
        let a = match scratch.armed.take() {
            Some(a) if a.identity && a.rows >= num_rows && a.categorical.as_slice() == categorical => a,
            other => {
                if let Some(a) = other {
                    let _ = Self::fire(&scratch, &a);
                }
                let tables = Self::identity_words(b, categorical);
                self.arm(&mut scratch, b, num_rows.next_power_of_two().max(64), categorical.to_vec(), tables, true, None)?
            }
        };
        let ncat = categorical.iter().filter(|&&c| c).count();
        let nnum = categorical.len() - ncat;
        let fused = self.use_fused();
        let desc = unsafe { std::slice::from_raw_parts_mut(a.bufs.columns.contents().cast::<u32>(), categorical.len() * ROW_BUCKET_WORDS) };
        let numbers = unsafe { std::slice::from_raw_parts_mut(a.bufs.numbers.contents().cast::<f64>(), nnum.max(1) * a.rows) };
        let codes = unsafe { std::slice::from_raw_parts_mut(a.bufs.codes.contents().cast::<u32>(), ncat.max(1) * a.rows) };
        write(numbers, codes, a.rows);
        let (mut num_at, mut code_at, mut at_table) = (0usize, 0usize, 0usize);
        for (i, (&is_cat, bc)) in categorical.iter().zip(&b.columns).enumerate() {
            let d = &mut desc[i * ROW_BUCKET_WORDS..(i + 1) * ROW_BUCKET_WORDS];
            d[1] = bc.bits;
            d[7] = if fused { num_rows as u32 } else { crate::bucket::WritableBucketList::words_required(num_rows, (1u32 << bc.bits) - 1) as u32 };
            if is_cat {
                let at = code_at * a.rows;
                let n = 1u32 << bc.bits;
                let kind = if fused { 2u32 } else { 1u32 };
                (d[0], d[2], d[3], d[4], d[5], d[6]) = (kind, at as u32, n, at_table as u32, 0, bc.null_bucket);
                code_at += 1;
                at_table += n as usize + 1;
            } else {
                let at = num_at * a.rows;
                (d[0], d[2], d[3], d[4], d[5], d[6]) = (0, at as u32, bc.num_splits, bc.split_start, bc.numeric_offset, bc.null_bucket);
                num_at += 1;
            }
        }
        let got = Self::fire(&scratch, &a).and_then(|()| {
            let items = num_rows * self.num_forests as usize;
            let out = unsafe { std::slice::from_raw_parts(a.bufs.out.contents().cast::<[f32; 2]>(), items) };
            if out.iter().any(|v| v[0].is_nan()) {
                return Err("a walk did not reach a leaf".to_owned());
            }
            Ok((out.to_vec(), a.pending.gpu_seconds()))
        });
        let Armed { rows, categorical, tables, bufs, .. } = a;
        scratch.armed = self.arm(&mut scratch, b, rows, categorical, tables, true, Some(bufs)).ok();
        got
    }

    fn use_fused(&self) -> bool {
        self.num_features <= 16
    }

    /// Arms a prediction for `predict_columns` of up to `rows` rows of these kinds (true: buckets), so its first
    /// call is already committed. Nothing if one is armed.
    pub fn prepare_columns(&self, b: &DeviceBucketizer, buckets: &[bool], rows: usize) -> Result<(), String> {
        if buckets.len() != self.num_features || b.columns.len() != self.num_features {
            return Err(format!("{} columns and a bucketizer of {} for a forest over {}", buckets.len(), b.columns.len(), self.num_features));
        }
        if crate::gpu::shared::get().is_some_and(|s| rerail_gpu::vec::on(&s.device)) {
            return Ok(());
        }
        let mut scratch = self.scratch.lock().map_err(|_| "a prediction panicked")?;
        if scratch.armed.is_none() {
            let tables = Self::identity_words(b, buckets);
            scratch.armed = Some(self.arm(&mut scratch, b, rows.next_power_of_two().max(64), buckets.to_vec(), tables, true, None)?);
        }
        Ok(())
    }

    /// The identity code tables' words (`Armed::identity`): each bucket column's buckets and its null.
    fn identity_words(b: &DeviceBucketizer, buckets: &[bool]) -> usize {
        b.columns.iter().zip(buckets).filter(|(_, c)| **c).map(|(bc, _)| (1usize << bc.bits) + 1).sum()
    }

    /// Writes a call's columns into an armed prediction's buffers (`Armed::identity`'s tables, written when armed).
    fn write_columns(b: &DeviceBucketizer, columns: &[PredictColumn<'_>], bufs: &ArmedBuffers, rows: usize, num_rows: usize, words: &[usize], fused: bool) {
        let ncat = columns.iter().filter(|c| matches!(c, PredictColumn::Buckets(_))).count();
        let nnum = columns.len() - ncat;
        let desc = unsafe { std::slice::from_raw_parts_mut(bufs.columns.contents().cast::<u32>(), columns.len() * ROW_BUCKET_WORDS) };
        let numbers = unsafe { std::slice::from_raw_parts_mut(bufs.numbers.contents().cast::<f64>(), nnum.max(1) * rows) };
        let codes_out = unsafe { std::slice::from_raw_parts_mut(bufs.codes.contents().cast::<u32>(), ncat.max(1) * rows) };
        let (mut num_at, mut code_at, mut at_table) = (0usize, 0usize, 0usize);
        for (i, (c, bc)) in columns.iter().zip(&b.columns).enumerate() {
            let d = &mut desc[i * ROW_BUCKET_WORDS..(i + 1) * ROW_BUCKET_WORDS];
            d[1] = bc.bits;
            d[7] = if fused { num_rows as u32 } else { words[i] as u32 };
            match c {
                PredictColumn::Numbers(v) => {
                    let at = num_at * rows;
                    numbers[at..at + v.len()].copy_from_slice(v);
                    (d[0], d[2], d[3], d[4], d[5], d[6]) = (0, at as u32, bc.num_splits, bc.split_start, bc.numeric_offset, bc.null_bucket);
                    num_at += 1;
                }
                PredictColumn::Buckets(v) => {
                    let at = code_at * rows;
                    codes_out[at..at + v.len()].copy_from_slice(v);
                    let n = 1u32 << bc.bits;
                    let kind = if fused { 2u32 } else { 1u32 };
                    (d[0], d[2], d[3], d[4], d[5], d[6]) = (kind, at as u32, n, at_table as u32, 0, bc.null_bucket);
                    code_at += 1;
                    at_table += n as usize + 1;
                }
            }
        }
    }

    /// Arms a prediction of up to `rows` rows of columns of `like`'s kinds (`Armed`), so the first call is
    /// already committed: the device starts as soon as its rows are written. Nothing if one is armed.
    pub fn prepare_values(&self, b: &DeviceBucketizer, like: &[ColumnData], rows: usize) -> Result<(), String> {
        if like.len() != self.num_features || b.columns.len() != self.num_features {
            return Err(format!("{} columns and a bucketizer of {} for a forest over {}", like.len(), b.columns.len(), self.num_features));
        }
        if crate::gpu::shared::get().is_some_and(|s| rerail_gpu::vec::on(&s.device)) {
            return Ok(());
        }
        let mut scratch = self.scratch.lock().map_err(|_| "a prediction panicked")?;
        if scratch.armed.is_none() {
            let categorical = like.iter().map(|c| matches!(c, ColumnData::Categorical { .. })).collect();
            scratch.armed = Some(self.arm(&mut scratch, b, rows.next_power_of_two().max(64), categorical, 256, false, None)?);
        }
        Ok(())
    }

    /// `predict_values`, with the GPU's seconds (bucketizing and predicting).
    pub fn predict_values_timed(&self, b: &DeviceBucketizer, columns: &[ColumnData]) -> Result<(Vec<[f32; 2]>, f64), String> {
        if columns.len() != self.num_features || b.columns.len() != self.num_features {
            return Err(format!("{} columns and a bucketizer of {} for a forest over {}", columns.len(), b.columns.len(), self.num_features));
        }
        if let Some(i) = (0..self.num_features).find(|&i| b.columns[i].bits != self.feature_bits[i]) {
            return Err(format!("column {i} has {}-bit buckets, the forest's {}", b.columns[i].bits, self.feature_bits[i]));
        }
        let num_rows = columns.first().map_or(0, |c| c.len());
        if columns.iter().any(|c| c.len() != num_rows) {
            return Err("the columns differ in length".into());
        }
        if num_rows == 0 {
            return Ok((Vec::new(), 0.0));
        }
        let shared = crate::gpu::shared::get().ok_or("no Metal device")?;
        if Self::use_unified_scalar(&shared.device, num_rows) && self.use_fused() {
            return self.predict_values_unified_scalar(b, columns, num_rows);
        }
        let is_cpu = rerail_gpu::vec::on(&shared.device);
        let mut scratch = self.scratch.lock().map_err(|_| "a prediction panicked")?;
        let words: Vec<usize> = if is_cpu && self.use_fused() {
            Vec::new()
        } else {
            b.columns.iter().map(|c| crate::bucket::WritableBucketList::words_required(num_rows, (1u32 << c.bits) - 1)).collect()
        };
        if is_cpu {
            return self.predict_values_now(&mut scratch, b, columns, num_rows, &words);
        }
        let categorical: Vec<bool> = columns.iter().map(|c| matches!(c, ColumnData::Categorical { .. })).collect();
        let table_words: usize = columns.iter().map(|c| if let ColumnData::Categorical { names, .. } = c { names.len() + 1 } else { 0 }).sum();
        if let Some(a) = scratch.armed.take() {
            if !a.identity && a.rows >= num_rows && a.categorical == categorical && a.tables >= table_words {
                let fused = self.use_fused();
                Self::write_values(b, columns, &a.bufs, a.rows, num_rows, &words, fused);
                let fired = Self::fire(&scratch, &a);
                let got = fired.and_then(|()| {
                    let items = num_rows * self.num_forests as usize;
                    let out = unsafe { std::slice::from_raw_parts(a.bufs.out.contents().cast::<[f32; 2]>(), items) };
                    if out.iter().any(|v| v[0].is_nan()) {
                        return Err("a walk did not reach a leaf".to_owned());
                    }
                    Ok((out.to_vec(), a.pending.gpu_seconds()))
                });
                let Armed { rows, categorical, tables, bufs, .. } = a;
                scratch.armed = self.arm(&mut scratch, b, rows, categorical, tables, false, Some(bufs)).ok();
                return got;
            }
            // Too small, or columns of other kinds: released (on the last call's rows, unread), and armed anew below.
            let _ = Self::fire(&scratch, &a);
        }
        let got = self.predict_values_now(&mut scratch, b, columns, num_rows, &words);
        if got.is_ok() {
            let rows = num_rows.next_power_of_two().max(64);
            scratch.armed = self.arm(&mut scratch, b, rows, categorical, (table_words * 2).max(256), false, None).ok();
        }
        got
    }

    /// Writes a call's values into an armed prediction's buffers (`rows` a column), described to pack `words` words
    /// a column (its own rows').
    fn write_values(b: &DeviceBucketizer, columns: &[ColumnData], bufs: &ArmedBuffers, rows: usize, num_rows: usize, words: &[usize], fused: bool) {
        let ncat = columns.iter().filter(|c| matches!(c, ColumnData::Categorical { .. })).count();
        let nnum = columns.len() - ncat;
        let desc = unsafe { std::slice::from_raw_parts_mut(bufs.columns.contents().cast::<u32>(), columns.len() * ROW_BUCKET_WORDS) };
        let numbers = unsafe { std::slice::from_raw_parts_mut(bufs.numbers.contents().cast::<f64>(), nnum.max(1) * rows) };
        let codes_out = unsafe { std::slice::from_raw_parts_mut(bufs.codes.contents().cast::<u32>(), ncat.max(1) * rows) };
        let tables = unsafe { std::slice::from_raw_parts_mut(bufs.tables.contents().cast::<u32>(), (bufs.tables.length() / 4) as usize) };
        let (mut num_at, mut code_at, mut at_table) = (0usize, 0usize, 0usize);
        for (i, (c, bc)) in columns.iter().zip(&b.columns).enumerate() {
            let d = &mut desc[i * ROW_BUCKET_WORDS..(i + 1) * ROW_BUCKET_WORDS];
            d[1] = bc.bits;
            d[7] = if fused { num_rows as u32 } else { words[i] as u32 };
            match c {
                ColumnData::Numeric(v) => {
                    let at = num_at * rows;
                    numbers[at..at + v.len()].copy_from_slice(v);
                    (d[0], d[2], d[3], d[4], d[5], d[6]) = (0, at as u32, bc.num_splits, bc.split_start, bc.numeric_offset, bc.null_bucket);
                    num_at += 1;
                }
                ColumnData::Categorical { codes, names } => {
                    let at = code_at * rows;
                    codes_out[at..at + codes.len()].copy_from_slice(codes);
                    let t = &mut tables[at_table..at_table + names.len() + 1];
                    for (e, name) in t.iter_mut().zip(names) {
                        *e = bc.strings.get(name.as_str()).copied().unwrap_or(bc.unseen);
                    }
                    t[names.len()] = bc.null_bucket;
                    (d[0], d[2], d[3], d[4], d[5], d[6]) = (1, at as u32, names.len() as u32, at_table as u32, 0, bc.null_bucket);
                    code_at += 1;
                    at_table += names.len() + 1;
                }
            }
        }
    }

    /// `predict_values`, encoded and committed now (no armed prediction fits).
    fn predict_values_now(&self, scratch: &mut Scratch, b: &DeviceBucketizer, columns: &[ColumnData], num_rows: usize, words: &[usize]) -> Result<(Vec<[f32; 2]>, f64), String> {
        self.predict_values_now_with_fused(scratch, b, columns, num_rows, words, self.use_fused())
    }

    fn predict_values_now_with_fused(
        &self,
        scratch: &mut Scratch,
        b: &DeviceBucketizer,
        columns: &[ColumnData],
        num_rows: usize,
        words: &[usize],
        fused: bool,
    ) -> Result<(Vec<[f32; 2]>, f64), String> {
        use ComputeKernelArgument::{Buffer as B, Int};
        // Release any pending armed prediction before allocating scratch buffers or lazily loading kernels
        // (`rowBucketsKernel` / `predictValuesForest*Kernel`): CUDA allocations and lazy module loading
        // synchronize the context and deadlock against `cuStreamWaitValue64` on `shared.waiting`.
        if let Some(a) = scratch.armed.take() {
            let _ = Self::fire(scratch, &a);
        }
        let shared = crate::gpu::shared::get().ok_or("no Metal device")?;
        let device = &shared.device;
        let stride = words.iter().copied().max().unwrap_or(0) + 1;
        let (mut num_numbers, mut num_codes, mut num_table) = (0usize, 0usize, 0usize);
        for c in columns {
            match c {
                ColumnData::Numeric(v) => num_numbers += v.len(),
                ColumnData::Categorical { codes, names } => {
                    num_codes += codes.len();
                    num_table += names.len() + 1;
                }
            }
        }
        let d_columns = kept::<u32>(device, &mut scratch.columns, columns.len() * ROW_BUCKET_WORDS);
        let d_numbers = kept::<u64>(device, &mut scratch.numbers, num_numbers.max(1));
        let d_codes = kept::<u32>(device, &mut scratch.codes, num_codes.max(1));
        let d_tables = kept::<u32>(device, &mut scratch.tables, num_table.max(1));
        let view = |buf: &crate::device::Buffer, n: usize| unsafe { std::slice::from_raw_parts_mut(buf.contents().cast::<u32>(), n) };
        let desc = view(&d_columns, columns.len() * ROW_BUCKET_WORDS);
        let numbers = unsafe { std::slice::from_raw_parts_mut(d_numbers.contents().cast::<f64>(), num_numbers) };
        let codes_out = view(&d_codes, num_codes);
        let tables = view(&d_tables, num_table);
        let (mut at_number, mut at_code, mut at_table) = (0usize, 0usize, 0usize);
        for (i, (c, bc)) in columns.iter().zip(&b.columns).enumerate() {
            let d = &mut desc[i * ROW_BUCKET_WORDS..(i + 1) * ROW_BUCKET_WORDS];
            d[1] = bc.bits;
            d[7] = if fused { num_rows as u32 } else { words[i] as u32 };
            match c {
                ColumnData::Numeric(v) => {
                    numbers[at_number..at_number + v.len()].copy_from_slice(v);
                    d[0] = 0;
                    d[2] = at_number as u32;
                    d[3] = bc.num_splits;
                    d[4] = bc.split_start;
                    d[5] = bc.numeric_offset;
                    d[6] = bc.null_bucket;
                    at_number += v.len();
                }
                ColumnData::Categorical { codes, names } => {
                    codes_out[at_code..at_code + codes.len()].copy_from_slice(codes);
                    let t = &mut tables[at_table..at_table + names.len() + 1];
                    for (e, name) in t.iter_mut().zip(names) {
                        *e = bc.strings.get(name.as_str()).copied().unwrap_or(bc.unseen);
                    }
                    t[names.len()] = bc.null_bucket;
                    d[0] = 1;
                    d[2] = at_code as u32;
                    d[3] = names.len() as u32;
                    d[4] = at_table as u32;
                    d[5] = 0;
                    d[6] = bc.null_bucket;
                    at_code += codes.len();
                    at_table += names.len() + 1;
                }
            }
        }
        if fused {
            let items = num_rows * self.num_forests as usize;
            let Scratch { queue, fused_plans, out, .. } = scratch;
            let d_out = kept::<f32>(device, out, items * 2);
            let queue = queue.get_or_insert_with(|| ComputeQueue::new(&shared.queue));
            self.encode_values_forest(fused_plans, queue, &d_columns, &d_numbers, &d_codes, &b.split_keys, &d_tables, &d_out, num_rows)?;
            let event = queue.flush();
            event.await_()?;
            let out = unsafe { std::slice::from_raw_parts(d_out.contents().cast::<[f32; 2]>(), items) };
            if out.iter().any(|v| v[0].is_nan()) {
                return Err("a walk did not reach a leaf".into());
            }
            return Ok((out.to_vec(), event.gpu_seconds()));
        }
        let d_data = kept::<u32>(device, &mut scratch.data, stride * columns.len() + 1);
        let k = kernel("rowBucketsKernel")?;
        let buffers: [(&str, &crate::device::BufferRef); 6] =
            [("columns", &d_columns), ("numbers", &d_numbers), ("codes", &d_codes), ("splitKeys", &b.split_keys), ("codeTables", &d_tables), ("bucketDataOut", &d_data)];
        let key = (num_rows, stride);
        if !scratch.row_plans.contains_key(&key) {
            let mut named = vec![("numRows", Int(num_rows as i64)), ("numColumns", Int(columns.len() as i64)), ("columnStride", Int(stride as i64))];
            named.extend(buffers.iter().map(|&(n, b)| (n, B(b))));
            if scratch.row_plans.len() >= 64 {
                scratch.row_plans.clear();
            }
            scratch.row_plans.insert(key, k.plan(&named, &[(columns.len() * stride) as u32])?);
        }
        {
            let Scratch { queue, row_plans: plans, .. } = &mut *scratch;
            let queue = queue.get_or_insert_with(|| ComputeQueue::new(&shared.queue));
            let mut ctx = queue.new_bind_context(k.function);
            k.launch_plan(&plans[&key], &buffers, &mut ctx)?;
        }
        self.launch(scratch, &d_data, num_rows, stride)
    }

    /// Whether small batches on Apple Silicon unified memory (`Metal`) or host-memory CPU (`rerail_gpu::vec`)
    /// should execute UglyKL's scalar AOT (`rerail_ukl_rust::forest_scalar`) directly over the resident buffers,
    /// avoiding the ~110-120 us Metal command-buffer round-trip (and CPU queue/plan dispatch overhead at tiny batches)
    /// while staying 100% on the compiled UglyKL kernel (no hand-coded Rust).
    fn use_unified_scalar(device: &crate::device::Device, num_rows: usize) -> bool {
        const UNIFIED_SCALAR_MAX_ROWS: usize = 64;
        if num_rows > UNIFIED_SCALAR_MAX_ROWS {
            return false;
        }
        if rerail_gpu::vec::on(device) {
            return true;
        }
        #[cfg(target_os = "macos")]
        {
            static ALLOW: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
            let allow = *ALLOW.get_or_init(|| !std::env::var("RERAIL_METAL_SMALL_BATCH").is_ok_and(|v| v == "0"));
            allow && device.metal().is_some()
        }
        #[cfg(not(target_os = "macos"))]
        {
            false
        }
    }

    fn scalar_predict_kernels() -> (rerail_ukl_rust::Kernel, rerail_ukl_rust::Kernel) {
        static KS: std::sync::OnceLock<(rerail_ukl_rust::Kernel, rerail_ukl_rust::Kernel)> = std::sync::OnceLock::new();
        *KS.get_or_init(|| {
            let ks = rerail_ukl_rust::forest_scalar::kernels(rerail_ukl_rust::forest_scalar::DIGEST);
            let f1 = ks.iter().find(|(n, _)| *n == "predictForest1LaneKernel").expect("forest_scalar predictForest1LaneKernel").1;
            let f2 = ks.iter().find(|(n, _)| *n == "predictValuesForest1LaneKernel").expect("forest_scalar predictValuesForest1LaneKernel").1;
            (f1, f2)
        })
    }

    fn run_scalar_w1(
        k: rerail_ukl_rust::Kernel,
        argv: &[*const u8],
        items: usize,
    ) -> f64 {
        struct SyncArgv(*const *const u8);
        unsafe impl Sync for SyncArgv {}
        impl SyncArgv {
            #[inline(always)]
            fn as_ptr(&self) -> *const *const u8 {
                self.0
            }
        }
        let argv_sync = SyncArgv(argv.as_ptr());
        let argv_ref = &argv_sync;
        let t0 = std::time::Instant::now();
        let grid = [items as u32, 1, 1];
        let block = [1u32, 1, 1];
        let run_range = |range: std::ops::Range<usize>| {
            let p = argv_ref.as_ptr();
            for idx in range {
                let l = rerail_ukl_rust::Launch { group: [idx as u32, 0, 0], block, groups: grid };
                unsafe { k(p, &l) };
            }
        };
        if rerail_context::on_engine_pool() && items >= 16 {
            rerail_context::cores_map(items, 1, 0, run_range);
        } else {
            run_range(0..items);
        }
        t0.elapsed().as_secs_f64()
    }

    /// Lock-free UglyKL `forest_scalar::predictForest1LaneKernel_w1` over resident Metal unified-memory buffers.
    fn predict_unified_scalar(&self, rows: &RowBuckets) -> Result<(Vec<[f32; 2]>, f64), String> {
        #[repr(C)]
        struct PredictForest1LaneArgs {
            num_items: u32,
            num_forests: u32,
            num_features: u32,
            max_depth: u32,
            lanes_per_row: u32,
            column_stride: u32,
        }
        let items = rows.num_rows * self.num_forests as usize;
        let stride = rows.columns.iter().map(|c| c.storage.data().len()).max().unwrap_or(0) + 1;
        let mut data = vec![0u32; stride * rows.columns.len() + 1];
        for (i, c) in rows.columns.iter().enumerate() {
            data[i * stride..i * stride + c.storage.data().len()].copy_from_slice(c.storage.data());
        }
        let mut out = vec![[0.0f32; 2]; items];
        let args = PredictForest1LaneArgs {
            num_items: items as u32,
            num_forests: self.num_forests,
            num_features: self.num_features as u32,
            max_depth: self.max_depth + 1,
            lanes_per_row: 1,
            column_stride: stride as u32,
        };
        let p_data = data.as_ptr() as u64;
        let p_fbits = self.feature_bits_buf.contents() as u64;
        let p_nodes = self.nodes.contents() as u64;
        let p_subsets = self.subsets.contents() as u64;
        let p_fts = self.forest_tree_start.contents() as u64;
        let p_roots = self.roots.contents() as u64;
        let p_weights = self.weights.contents() as u64;
        let p_leaves = self.leaves.contents() as u64;
        let p_out = out.as_mut_ptr() as u64;
        let (counts, first): (*const u32, u32) = (std::ptr::null(), 0);
        let argv: [*const u8; 12] = [
            (&raw const args).cast(),
            (&raw const p_data).cast(),
            (&raw const p_fbits).cast(),
            (&raw const p_nodes).cast(),
            (&raw const p_subsets).cast(),
            (&raw const p_fts).cast(),
            (&raw const p_roots).cast(),
            (&raw const p_weights).cast(),
            (&raw const p_leaves).cast(),
            (&raw const p_out).cast(),
            (&raw const counts).cast(),
            (&raw const first).cast(),
        ];
        let secs = Self::run_scalar_w1(Self::scalar_predict_kernels().0, &argv, items);
        if out.iter().any(|v| v[0].is_nan()) {
            return Err("a walk did not reach a leaf".into());
        }
        Ok((out, secs))
    }

    /// Lock-free UglyKL `forest_scalar::predictValuesForest1LaneKernel_w1` over resident Metal unified-memory buffers.
    fn predict_direct_unified_scalar(
        &self,
        b: &DeviceBucketizer,
        categorical: &[bool],
        num_rows: usize,
        write: impl FnOnce(&mut [f64], &mut [u32], usize),
    ) -> Result<(Vec<[f32; 2]>, f64), String> {
        #[repr(C)]
        struct PredictValuesForest1LaneArgs {
            num_items: u32,
            num_forests: u32,
            num_features: u32,
            max_depth: u32,
            lanes_per_row: u32,
        }
        let ncat = categorical.iter().filter(|&&c| c).count();
        let nnum = categorical.len() - ncat;
        let mut desc_stack = [0u32; 32 * ROW_BUCKET_WORDS];
        let mut desc_vec = Vec::new();
        let desc: &mut [u32] = if categorical.len() <= 32 {
            &mut desc_stack[..categorical.len() * ROW_BUCKET_WORDS]
        } else {
            desc_vec.resize(categorical.len() * ROW_BUCKET_WORDS, 0);
            &mut desc_vec
        };
        let mut numbers = vec![0.0f64; nnum.max(1) * num_rows];
        let mut codes = vec![0u32; ncat.max(1) * num_rows];
        write(&mut numbers, &mut codes, num_rows);
        let (mut num_at, mut code_at) = (0usize, 0usize);
        for (i, (&is_cat, bc)) in categorical.iter().zip(&b.columns).enumerate() {
            let d = &mut desc[i * ROW_BUCKET_WORDS..(i + 1) * ROW_BUCKET_WORDS];
            d[1] = bc.bits;
            d[7] = num_rows as u32;
            if is_cat {
                let at = code_at * num_rows;
                (d[0], d[2], d[3], d[4], d[5], d[6]) = (2, at as u32, 1u32 << bc.bits, 0, 0, bc.null_bucket);
                code_at += 1;
            } else {
                let at = num_at * num_rows;
                (d[0], d[2], d[3], d[4], d[5], d[6]) = (0, at as u32, bc.num_splits, bc.split_start, bc.numeric_offset, bc.null_bucket);
                num_at += 1;
            }
        }
        let items = num_rows * self.num_forests as usize;
        let mut out = vec![[0.0f32; 2]; items];
        let dummy_table: u32 = 0;
        let args = PredictValuesForest1LaneArgs {
            num_items: items as u32,
            num_forests: self.num_forests,
            num_features: self.num_features as u32,
            max_depth: self.max_depth + 1,
            lanes_per_row: 1,
        };
        let p_cols = desc.as_ptr() as u64;
        let p_nums = numbers.as_ptr() as u64;
        let p_codes = codes.as_ptr() as u64;
        let p_splits = b.split_keys.contents() as u64;
        let p_tables = (&raw const dummy_table) as u64;
        let p_nodes = self.nodes.contents() as u64;
        let p_subsets = self.subsets.contents() as u64;
        let p_fts = self.forest_tree_start.contents() as u64;
        let p_roots = self.roots.contents() as u64;
        let p_weights = self.weights.contents() as u64;
        let p_leaves = self.leaves.contents() as u64;
        let p_out = out.as_mut_ptr() as u64;
        let (counts, first): (*const u32, u32) = (std::ptr::null(), 0);
        let argv: [*const u8; 15] = [
            (&raw const args).cast(),
            (&raw const p_cols).cast(),
            (&raw const p_nums).cast(),
            (&raw const p_codes).cast(),
            (&raw const p_splits).cast(),
            (&raw const p_tables).cast(),
            (&raw const p_nodes).cast(),
            (&raw const p_subsets).cast(),
            (&raw const p_fts).cast(),
            (&raw const p_roots).cast(),
            (&raw const p_weights).cast(),
            (&raw const p_leaves).cast(),
            (&raw const p_out).cast(),
            (&raw const counts).cast(),
            (&raw const first).cast(),
        ];
        let secs = Self::run_scalar_w1(Self::scalar_predict_kernels().1, &argv, items);
        if out.iter().any(|v| v[0].is_nan()) {
            return Err("a walk did not reach a leaf".into());
        }
        Ok((out, secs))
    }

    /// Lock-free UglyKL `forest_scalar::predictValuesForest1LaneKernel_w1` for `predict_values` over resident
    /// Metal unified-memory or CPU buffers (`num_rows <= UNIFIED_SCALAR_MAX_ROWS`).
    fn predict_values_unified_scalar(
        &self,
        b: &DeviceBucketizer,
        columns: &[ColumnData],
        num_rows: usize,
    ) -> Result<(Vec<[f32; 2]>, f64), String> {
        #[repr(C)]
        struct PredictValuesForest1LaneArgs {
            num_items: u32,
            num_forests: u32,
            num_features: u32,
            max_depth: u32,
            lanes_per_row: u32,
        }
        let (mut num_numbers, mut num_codes, mut num_table) = (0usize, 0usize, 0usize);
        for c in columns {
            match c {
                ColumnData::Numeric(v) => num_numbers += v.len(),
                ColumnData::Categorical { codes, names } => {
                    num_codes += codes.len();
                    num_table += names.len() + 1;
                }
            }
        }
        let mut desc_stack = [0u32; 32 * ROW_BUCKET_WORDS];
        let mut desc_vec = Vec::new();
        let desc: &mut [u32] = if columns.len() <= 32 {
            &mut desc_stack[..columns.len() * ROW_BUCKET_WORDS]
        } else {
            desc_vec.resize(columns.len() * ROW_BUCKET_WORDS, 0);
            &mut desc_vec
        };
        let mut numbers = vec![0.0f64; num_numbers.max(1)];
        let mut codes_out = vec![0u32; num_codes.max(1)];
        let mut tables = vec![0u32; num_table.max(1)];
        let (mut at_number, mut at_code, mut at_table) = (0usize, 0usize, 0usize);
        for (i, (c, bc)) in columns.iter().zip(&b.columns).enumerate() {
            let d = &mut desc[i * ROW_BUCKET_WORDS..(i + 1) * ROW_BUCKET_WORDS];
            d[1] = bc.bits;
            d[7] = num_rows as u32;
            match c {
                ColumnData::Numeric(v) => {
                    numbers[at_number..at_number + v.len()].copy_from_slice(v);
                    (d[0], d[2], d[3], d[4], d[5], d[6]) = (0, at_number as u32, bc.num_splits, bc.split_start, bc.numeric_offset, bc.null_bucket);
                    at_number += v.len();
                }
                ColumnData::Categorical { codes, names } => {
                    codes_out[at_code..at_code + codes.len()].copy_from_slice(codes);
                    let t = &mut tables[at_table..at_table + names.len() + 1];
                    for (e, name) in t.iter_mut().zip(names) {
                        *e = bc.strings.get(name.as_str()).copied().unwrap_or(bc.unseen);
                    }
                    t[names.len()] = bc.null_bucket;
                    (d[0], d[2], d[3], d[4], d[5], d[6]) = (1, at_code as u32, names.len() as u32, at_table as u32, 0, bc.null_bucket);
                    at_code += codes.len();
                    at_table += names.len() + 1;
                }
            }
        }
        let items = num_rows * self.num_forests as usize;
        let mut out = vec![[0.0f32; 2]; items];
        let args = PredictValuesForest1LaneArgs {
            num_items: items as u32,
            num_forests: self.num_forests,
            num_features: self.num_features as u32,
            max_depth: self.max_depth + 1,
            lanes_per_row: 1,
        };
        let p_cols = desc.as_ptr() as u64;
        let p_nums = numbers.as_ptr() as u64;
        let p_codes = codes_out.as_ptr() as u64;
        let p_splits = b.split_keys.contents() as u64;
        let p_tables = tables.as_ptr() as u64;
        let p_nodes = self.nodes.contents() as u64;
        let p_subsets = self.subsets.contents() as u64;
        let p_fts = self.forest_tree_start.contents() as u64;
        let p_roots = self.roots.contents() as u64;
        let p_weights = self.weights.contents() as u64;
        let p_leaves = self.leaves.contents() as u64;
        let p_out = out.as_mut_ptr() as u64;
        let (counts, first): (*const u32, u32) = (std::ptr::null(), 0);
        let argv: [*const u8; 15] = [
            (&raw const args).cast(),
            (&raw const p_cols).cast(),
            (&raw const p_nums).cast(),
            (&raw const p_codes).cast(),
            (&raw const p_splits).cast(),
            (&raw const p_tables).cast(),
            (&raw const p_nodes).cast(),
            (&raw const p_subsets).cast(),
            (&raw const p_fts).cast(),
            (&raw const p_roots).cast(),
            (&raw const p_weights).cast(),
            (&raw const p_leaves).cast(),
            (&raw const p_out).cast(),
            (&raw const counts).cast(),
            (&raw const first).cast(),
        ];
        let secs = Self::run_scalar_w1(Self::scalar_predict_kernels().1, &argv, items);
        if out.iter().any(|v| v[0].is_nan()) {
            return Err("a walk did not reach a leaf".into());
        }
        Ok((out, secs))
    }

    /// Predicts the rows whose bucket columns are (or will be, earlier in the queue's command buffer) in `d_data`
    /// at `stride` words a column, and commits the command buffer.
    fn launch(&self, scratch: &mut Scratch, d_data: &crate::device::BufferRef, num_rows: usize, stride: usize) -> Result<(Vec<[f32; 2]>, f64), String> {
        let shared = crate::gpu::shared::get().ok_or("no Metal device")?;
        let items = num_rows * self.num_forests as usize;
        let Scratch { queue, plans, out, .. } = scratch;
        let d_out = kept::<f32>(&shared.device, out, items * 2);
        let queue = queue.get_or_insert_with(|| ComputeQueue::new(&shared.queue));
        self.encode_forest(plans, queue, d_data, &d_out, num_rows, stride)?;
        let event = queue.flush();
        event.await_()?;
        let out = unsafe { std::slice::from_raw_parts(d_out.contents().cast::<[f32; 2]>(), items) };
        if out.iter().any(|v| v[0].is_nan()) {
            return Err("a walk did not reach a leaf".into());
        }
        Ok((out.to_vec(), event.gpu_seconds()))
    }

    /// Encodes the forests' walk of `num_rows` rows (their buckets in `d_data`) into `queue`, the predictions into
    /// `d_out`.
    #[allow(clippy::too_many_arguments)]
    fn encode_forest(
        &self,
        plans: &mut HashMap<(usize, u32, usize), crate::compute_kernel_grid::GridLaunchPlan>,
        queue: &mut ComputeQueue,
        d_data: &crate::device::BufferRef,
        d_out: &crate::device::BufferRef,
        num_rows: usize,
        stride: usize,
    ) -> Result<(), String> {
        use ComputeKernelArgument::{Buffer as B, Int};
        let items = num_rows * self.num_forests as usize;
        let (lanes, tpg) = predict_shape(items, self.max_trees as usize);
        let is_cpu = crate::gpu::shared::get().is_some_and(|s| rerail_gpu::vec::on(&s.device));
        let k = kernel(if lanes == 1 || is_cpu { "predictForest1LaneKernel" } else { "predictForestKernel" })?;
        let buffers: [(&str, &crate::device::BufferRef); 9] = [
            ("bucketData", d_data),
            ("featureBits", &self.feature_bits_buf),
            ("nodes", &self.nodes),
            ("subsets", &self.subsets),
            ("forestTreeStart", &self.forest_tree_start),
            ("treeRoots", &self.roots),
            ("treeWeights", &self.weights),
            ("leafPreds", &self.leaves),
            ("predictionsOut", d_out),
        ];
        let key = (items, lanes, stride);
        if !plans.contains_key(&key) {
            let mut named = vec![
                ("numItems", Int(items as i64)),
                ("numForests", Int(self.num_forests as i64)),
                ("numFeatures", Int(self.num_features as i64)),
                ("maxDepth", Int(self.max_depth as i64 + 1)),
                ("lanesPerRow", Int(lanes as i64)),
                ("columnStride", Int(stride as i64)),
            ];
            named.extend(buffers.iter().map(|&(n, b)| (n, B(b))));
            if plans.len() >= 64 {
                plans.clear();
            }
            plans.insert(key, k.plan_with(&named, &[items as u32], &[("threadsPerGroup", tpg as i64)])?);
        }
        let mut ctx = queue.new_bind_context(k.function);
        k.launch_plan(&plans[&key], &buffers, &mut ctx)?;
        Ok(())
    }

    /// Encodes the fused bucketize + forest walk (`predictValuesForestKernel` / `predictValuesForest1LaneKernel`) for `num_features <= 16`.
    #[allow(clippy::too_many_arguments)]
    fn encode_values_forest(
        &self,
        plans: &mut HashMap<(usize, u32), crate::compute_kernel_grid::GridLaunchPlan>,
        queue: &mut ComputeQueue,
        d_columns: &crate::device::BufferRef,
        d_numbers: &crate::device::BufferRef,
        d_codes: &crate::device::BufferRef,
        d_split_keys: &crate::device::BufferRef,
        d_tables: &crate::device::BufferRef,
        d_out: &crate::device::BufferRef,
        num_rows: usize,
    ) -> Result<(), String> {
        use ComputeKernelArgument::{Buffer as B, Int};
        let items = num_rows * self.num_forests as usize;
        let (lanes, tpg) = predict_shape(items, self.max_trees as usize);
        let is_cpu = crate::gpu::shared::get().is_some_and(|s| rerail_gpu::vec::on(&s.device));
        let k = kernel(if lanes == 1 || is_cpu { "predictValuesForest1LaneKernel" } else { "predictValuesForestKernel" })?;
        let buffers: [(&str, &crate::device::BufferRef); 12] = [
            ("columns", d_columns),
            ("numbers", d_numbers),
            ("codes", d_codes),
            ("splitKeys", d_split_keys),
            ("codeTables", d_tables),
            ("nodes", &self.nodes),
            ("subsets", &self.subsets),
            ("forestTreeStart", &self.forest_tree_start),
            ("treeRoots", &self.roots),
            ("treeWeights", &self.weights),
            ("leafPreds", &self.leaves),
            ("predictionsOut", d_out),
        ];
        let key = (items, lanes);
        if !plans.contains_key(&key) {
            let mut named = vec![
                ("numItems", Int(items as i64)),
                ("numForests", Int(self.num_forests as i64)),
                ("numFeatures", Int(self.num_features as i64)),
                ("maxDepth", Int(self.max_depth as i64 + 1)),
                ("lanesPerRow", Int(lanes as i64)),
            ];
            named.extend(buffers.iter().map(|&(n, b)| (n, B(b))));
            if plans.len() >= 64 {
                plans.clear();
            }
            plans.insert(key, k.plan_with(&named, &[items as u32], &[("threadsPerGroup", tpg as i64)])?);
        }
        let mut ctx = queue.new_bind_context(k.function);
        k.launch_plan(&plans[&key], &buffers, &mut ctx)?;
        Ok(())
    }

    /// Encodes and commits a prediction of `rows` rows of columns of these kinds (`Armed`), waiting on the forest's
    /// event: the buffers are `bufs` (or new ones), their descriptions those of the last call (or none packed).
    #[allow(clippy::too_many_arguments)]
    fn arm(&self, scratch: &mut Scratch, b: &DeviceBucketizer, rows: usize, categorical: Vec<bool>, tables: usize, identity: bool, bufs: Option<ArmedBuffers>) -> Result<Armed, String> {
        use ComputeKernelArgument::{Buffer as B, Int};
        // Never leave a prior armed wait pending across buffer allocation / kernel loading / re-arming.
        if let Some(a) = scratch.armed.take() {
            let _ = Self::fire(scratch, &a);
        }
        let shared = crate::gpu::shared::get().ok_or("no Metal device")?;
        let device = &shared.device;
        let ncat = categorical.iter().filter(|&&c| c).count();
        let nnum = categorical.len() - ncat;
        let stride = b.columns.iter().map(|c| crate::bucket::WritableBucketList::words_required(rows, (1u32 << c.bits) - 1)).max().unwrap_or(0) + 1;
        let fused = self.use_fused();
        let bufs = match bufs {
            Some(bufs) => bufs,
            None => {
                let bufs = ArmedBuffers {
                    columns: alloc_uninitialized_array_sync::<u32>(device, categorical.len() * ROW_BUCKET_WORDS),
                    numbers: alloc_uninitialized_array_sync::<u64>(device, nnum.max(1) * rows),
                    codes: alloc_uninitialized_array_sync::<u32>(device, ncat.max(1) * rows),
                    tables: alloc_uninitialized_array_sync::<u32>(device, tables.max(1)),
                    data: alloc_uninitialized_array_sync::<u32>(device, if fused { 4 } else { stride * categorical.len() + 1 }),
                    out: alloc_uninitialized_array_sync::<f32>(device, rows * self.num_forests as usize * 2),
                };
                // Described as packing nothing (each column's words 0): a prediction signalled before a call wrote
                // its rows reads no value.
                let desc = unsafe { std::slice::from_raw_parts_mut(bufs.columns.contents().cast::<u32>(), categorical.len() * ROW_BUCKET_WORDS) };
                if identity {
                    // Each categorical column's code is its bucket: the table maps a code to itself, a code past
                    // the column's buckets (and the table's last entry) to its null bucket.
                    let t = unsafe { std::slice::from_raw_parts_mut(bufs.tables.contents().cast::<u32>(), tables.max(1)) };
                    let mut at = 0;
                    for (bc, _) in b.columns.iter().zip(&categorical).filter(|(_, c)| **c) {
                        let n = 1usize << bc.bits;
                        for (j, e) in t[at..at + n].iter_mut().enumerate() {
                            *e = j as u32;
                        }
                        t[at + n] = bc.null_bucket;
                        at += n + 1;
                    }
                }
                for (i, bc) in b.columns.iter().enumerate() {
                    let d = &mut desc[i * ROW_BUCKET_WORDS..(i + 1) * ROW_BUCKET_WORDS];
                    d.fill(0);
                    d[1] = bc.bits;
                }
                bufs
            }
        };
        let (event, value) = {
            let (e, v) = scratch.event.get_or_insert_with(|| (device.new_shared_event(), 0));
            *v += 1;
            (e.clone(), *v)
        };
        if fused {
            let Scratch { armed_queue, fused_plans, .. } = scratch;
            let queue = armed_queue.get_or_insert_with(|| ComputeQueue::new(&shared.waiting));
            // First in the command buffer, before any encoder: the device waits here for the call's rows.
            queue.wait_for_event(&event, value);
            self.encode_values_forest(fused_plans, queue, &bufs.columns, &bufs.numbers, &bufs.codes, &b.split_keys, &bufs.tables, &bufs.out, rows)?;
            let pending = queue.flush();
            return Ok(Armed { rows, categorical, tables, identity, bufs, value, pending });
        }
        let k = kernel("rowBucketsKernel")?;
        let buffers: [(&str, &crate::device::BufferRef); 6] =
            [("columns", &bufs.columns), ("numbers", &bufs.numbers), ("codes", &bufs.codes), ("splitKeys", &b.split_keys), ("codeTables", &bufs.tables), ("bucketDataOut", &bufs.data)];
        let key = (rows, stride);
        if !scratch.row_plans.contains_key(&key) {
            let mut named = vec![("numRows", Int(rows as i64)), ("numColumns", Int(categorical.len() as i64)), ("columnStride", Int(stride as i64))];
            named.extend(buffers.iter().map(|&(n, b)| (n, B(b))));
            if scratch.row_plans.len() >= 64 {
                scratch.row_plans.clear();
            }
            scratch.row_plans.insert(key, k.plan(&named, &[(categorical.len() * stride) as u32])?);
        }
        let Scratch { armed_queue, row_plans, plans, .. } = scratch;
        let queue = armed_queue.get_or_insert_with(|| ComputeQueue::new(&shared.waiting));
        // First in the command buffer, before any encoder: the device waits here for the call's rows.
        queue.wait_for_event(&event, value);
        {
            let mut ctx = queue.new_bind_context(k.function);
            k.launch_plan(&row_plans[&key], &buffers, &mut ctx)?;
        }
        self.encode_forest(plans, queue, &bufs.data, &bufs.out, rows, stride)?;
        let pending = queue.flush();
        Ok(Armed { rows, categorical, tables, identity, bufs, value, pending })
    }

    /// Signals an armed prediction and waits for it: its predictions, or an error if it did not complete.
    fn fire(scratch: &Scratch, a: &Armed) -> Result<(), String> {
        let (event, _) = scratch.event.as_ref().ok_or("an armed prediction with no event")?;
        event.set_signaled_value(a.value);
        a.pending.await_()
    }
}

#[cfg(test)]
impl DeviceForest {
    /// Releases the armed prediction: the next call encodes its own (`predict_values_now`).
    pub(crate) fn release_armed(&self) {
        let mut scratch = self.scratch.lock().unwrap();
        if let Some(a) = scratch.armed.take() {
            Self::fire(&scratch, &a).unwrap();
        }
    }

    /// The event's value: each prediction armed adds one.
    fn armed_count(&self) -> u64 {
        self.scratch.lock().unwrap().event.as_ref().map_or(0, |e| e.1)
    }
}

impl Drop for DeviceForest {
    /// An armed prediction is released (its command buffer completes, on stale rows, unread).
    fn drop(&mut self) {
        if let Ok(scratch) = self.scratch.get_mut()
            && let (Some(a), Some((event, _))) = (&scratch.armed, &scratch.event)
        {
            event.set_signaled_value(a.value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dataset_feature_space::FeatureType;
    use crate::randomforest_procedure::{train_forest, train_regression_forest, training_data, RandomForestProcedureConfig};
    use std::sync::Arc;

    /// Columns of values: real (with more distinct values than 255 buckets), real with nulls, categorical with
    /// nulls, small integers; the label depends on the first three.
    fn columns(n: usize, seed: u64) -> (Vec<Vec<CellValue>>, Vec<f32>) {
        let h = |i: usize, k: u64| ((i as u64 ^ seed).wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(k.wrapping_mul(0xD6E8_FEB8_6659_FD93))).rotate_right(23).wrapping_mul(0x2C1B_3C6D_297A_2D39) >> 33;
        let cats = ["red", "green", "blue", "grey"];
        let mut cols = vec![Vec::new(); 4];
        let mut labels = Vec::new();
        for i in 0..n {
            let a = (h(i, 1) % 100_000) as f64 / 1000.0;
            let b = if h(i, 2) % 10 == 0 { CellValue::Empty } else { CellValue::Float((h(i, 3) % 50) as f64 * 0.5) };
            let c = if h(i, 4) % 9 == 0 { CellValue::Empty } else { CellValue::String(cats[(h(i, 5) % 4) as usize].into()) };
            let d = CellValue::Integer((h(i, 6) % 6) as i64);
            let noise = h(i, 7) % 8 == 0;
            let label = ((a > 40.0) ^ matches!(&c, CellValue::String(s) if s == "blue") ^ matches!(b, CellValue::Empty)) ^ noise;
            cols[0].push(CellValue::Float(a));
            cols[1].push(b);
            cols[2].push(c);
            cols[3].push(d);
            labels.push(label as u8 as f32);
        }
        (cols, labels)
    }

    /// A forest trained from column values (feature space from the values), predicted on training rows and on
    /// unseen rows (with a category training never saw): the device's predictions are the host committee's, the
    /// value walk (upstream's) agrees with the bucket walk where their splits agree, and the forest has learned.
    #[test]
    fn device_predictions_are_the_committee_s() {
        if crate::gpu::shared::get().is_none() {
            eprintln!("no Metal device: skipped");
            return;
        }
        let n = 4000;
        let (cols, labels) = columns(n, 1);
        let named: Vec<(String, Vec<CellValue>)> = cols.iter().enumerate().map(|(i, c)| (format!("c{i}"), c.clone())).collect();
        let fs = Arc::new(DatasetFeatureSpace::from_columns(&named, FeatureType::Boolean).unwrap());
        assert_eq!(fs.column(0).unwrap().info, FeatureType::Real);
        assert_eq!(fs.column(2).unwrap().info, FeatureType::Categorical);
        assert!(fs.column(0).unwrap().distinct_values <= 256);
        let all = training_data(fs.clone(), &labels, None, None).unwrap();
        let mut flats = Vec::new();
        for subsets in [false, true] {
        let config = RandomForestProcedureConfig { feature_vector_samplings: 3, feature_samplings: 4, max_depth: 10, feature_sampling_prop: 0.7, categorical_subsets: subsets, ..Default::default() };
        let forest = train_forest(&all, &config).unwrap();
        let flat = FlatForest::new(&forest).unwrap();
        flats.push(flat.clone());
        assert!(flat.max_depth >= 3, "{}", flat.max_depth);
        assert_eq!(!flat.subsets.is_empty(), subsets, "categorical subset splits to predict with");

        let (mut test, test_labels) = columns(3000, 2);
        test[2][7] = CellValue::String("violet".into());
        test[1][8] = CellValue::String("text".into());
        for (what, c, l) in [("training", &cols, &labels), ("unseen", &test, &test_labels)] {
            let rows = RowBuckets::from_values(&fs, c).unwrap();
            let host = forest.predict_host(&rows).unwrap();
            let device = flat.predict_device(&rows).unwrap();
            for r in 0..host.len() {
                for k in 0..2 {
                    assert!((host[r][k] - device[r][k]).abs() < 1e-5, "{what} row {r}: host {:?}, device {:?}", host[r], device[r]);
                }
                assert!((host[r][0] + host[r][1] - 1.0).abs() < 1e-4, "{what} row {r}: {:?}", host[r]);
            }
            // Small batches take many lanes a row (up to one a tree): the same predictions.
            let resident = DeviceForest::new(&flat).unwrap();
            for b in [1usize, 2, 5, 33, 300] {
                assert!(lanes_per_row(b, flat.roots.len()) > 1 || b == 300);
                let few: Vec<Vec<CellValue>> = c.iter().map(|col| col[..b].to_vec()).collect();
                let p = resident.predict(&RowBuckets::from_values(&fs, &few).unwrap()).unwrap();
                for r in 0..b {
                    assert!((p[r][1] - host[r][1]).abs() < 1e-5, "{what}, batch {b}, row {r}: {:?} {:?}", p[r], host[r]);
                }
            }
            let right = host.iter().zip(l).filter(|(p, l)| (p[1] > 0.5) == (**l != 0.0)).count() as f64 / host.len() as f64;
            assert!(right > 0.75, "{what}: {right} right");
            eprintln!("{what}, subsets {subsets}: {right:.3} right");
        }
        }
        // Both forests (one with subset splits) in one dispatch: each row's predictions are each forest's alone, and
        // the kept buffers serve batches that shrink and grow.
        let both = DeviceForest::new_many(&[&flats[0], &flats[1]]).unwrap();
        let alone: Vec<DeviceForest> = flats.iter().map(|f| DeviceForest::new(f).unwrap()).collect();
        for b in [3000usize, 7, 3000, 1] {
            let few: Vec<Vec<CellValue>> = cols.iter().map(|col| col[..b].to_vec()).collect();
            let rows = RowBuckets::from_values(&fs, &few).unwrap();
            let p = both.predict(&rows).unwrap();
            assert_eq!(p.len(), 2 * b);
            for (f, a) in alone.iter().enumerate() {
                let q = a.predict(&rows).unwrap();
                for r in 0..b {
                    // (Within rounding: more items give a row fewer lanes, so its trees sum in another order.)
                    assert!((p[2 * r + f][1] - q[r][1]).abs() < 1e-6, "batch {b}, row {r}, forest {f}: {:?} {:?}", p[2 * r + f], q[r]);
                }
            }
        }
        let config = RandomForestProcedureConfig { feature_vector_samplings: 3, feature_samplings: 4, max_depth: 10, feature_sampling_prop: 0.7, ..Default::default() };

        // Upstream's value walk, on the columns whose values and buckets agree (no nulls, no strings): numbers as
        // themselves. Only column 0 and 3 qualify; a forest over them alone.
        let named: Vec<(String, Vec<CellValue>)> = [0, 3].iter().map(|&i| (format!("c{i}"), cols[i].clone())).collect();
        let fs2 = Arc::new(DatasetFeatureSpace::from_columns(&named, FeatureType::Boolean).unwrap());
        let forest2 = train_forest(&training_data(fs2.clone(), &labels, None, None).unwrap(), &config).unwrap();
        let rows = RowBuckets::from_values(&fs2, &[cols[0].clone(), cols[3].clone()]).unwrap();
        let by_buckets = forest2.predict_host(&rows).unwrap();
        let committee = forest2.committee();
        let mut differ = 0;
        for r in 0..n {
            let p = committee.predict(&|t| t.predict_values(&|f| {
                let i = column_index(&fs2, f).unwrap();
                [&cols[0], &cols[3]][i][r].to_double() as f32
            }));
            if (p[1] - by_buckets[r][1]).abs() > 1e-5 {
                differ += 1;
            }
        }
        // Column 0's split points are values once it has more distinct values than buckets: a row on one goes
        // left by its bucket and right by `<`. Those rows are few.
        assert!(differ * 100 < n, "{differ} rows differ");
    }

    fn h(i: usize, k: u64) -> u64 {
        let mut x = (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ k.wrapping_mul(0xD6E8_FEB8_6659_FD93);
        x ^= x >> 31;
        x = x.wrapping_mul(0x2C1B_3C6D_297A_2D39);
        x ^ (x >> 29)
    }

    /// A CSV line's fields (sqlite3 -csv: quoted when they hold spaces or commas).
    fn fields(line: &str) -> Vec<String> {
        let (mut out, mut cur, mut quoted) = (Vec::new(), String::new(), false);
        for c in line.chars() {
            match c {
                '"' => quoted = !quoted,
                ',' if !quoted => out.push(std::mem::take(&mut cur)),
                c => cur.push(c),
            }
        }
        out.push(cur);
        out
    }

    /// A job sample: lane, forms, launches, units, estimate, wall, cpu, cold, load, threads.
    #[derive(Clone)]
    struct Job { lane: String, forms: String, launches: i64, units: f64, estimate: f64, wall: f64, cold: i64, load: f64, threads: i64 }

    fn real_jobs() -> Vec<Job> {
        let Ok(path) = std::env::var("BENCH_SAMPLES") else { return Vec::new() };
        std::fs::read_to_string(path).unwrap().lines().filter_map(|l| {
            let f = fields(l);
            if f.len() != 10 { return None; }
            Some(Job { lane: f[0].clone(), forms: f[1].clone(), launches: f[2].parse().ok()?, units: f[3].parse().ok()?, estimate: f[4].parse().ok()?, wall: f[5].parse().ok()?, cold: f[7].parse().ok()?, load: f[8].parse().ok()?, threads: f[9].parse().ok()? })
        }).collect()
    }

    const LANES: [&str; 4] = ["cpu", "gpu", "sme", "ane"];

    /// The modelled wall of a job on a lane: the lane's submission plus the form's rate on the lane per unit,
    /// slowed by load, plus a compile when cold.
    fn modelled_wall(form: &str, lane: usize, units: f64, load: f64, cold: bool, noise: f64) -> f64 {
        let fh = form.bytes().fold(7u64, |a, b| a.wrapping_mul(31).wrapping_add(b as u64));
        let rate = 1e-9 * (1u64 << (h(fh as usize, lane as u64) % 10)) as f64;
        let overhead = [2e-6, 30e-6, 5e-6, 100e-6][lane];
        let slow = if lane == 0 { 1.0 + load / 20.0 } else { 1.0 };
        (overhead + rate * units * slow + if cold { 1e-3 } else { 0.0 }) * noise
    }

    /// `n` synthetic jobs drawn from the real ones (their units, loads, launches, threads): four lanes, about 300
    /// forms; labelled "this lane beats the CPU for this job" (the pairwise question).
    fn synthetic(real: &[Job], n: usize, seed: u64) -> (Vec<Job>, Vec<f32>) {
        let mut jobs = Vec::with_capacity(n);
        let mut labels = Vec::with_capacity(n);
        for i in 0..n {
            let r = &real[(h(i, seed) % real.len() as u64) as usize];
            let lane = (h(i, seed + 1) % 4) as usize;
            let forms = if h(i, seed + 2).is_multiple_of(3) { r.forms.clone() } else { format!("form{}", h(i, seed + 3) % 300) };
            let units = (r.units.max(1.0) * 2f64.powi((h(i, seed + 4) % 9) as i32 - 4)).round();
            let cold = h(i, seed + 5).is_multiple_of(50);
            let noise = 1.0 + (h(i, seed + 6) % 1000) as f64 / 2000.0;
            let wall = modelled_wall(&forms, lane, units, r.load, cold, noise);
            let cpu_wall = modelled_wall(&forms, 0, units, r.load, false, 1.25);
            labels.push((wall < cpu_wall) as u8 as f32);
            jobs.push(Job { lane: LANES[lane].into(), forms, launches: r.launches, units, estimate: 0.0, wall, cold: cold as i64, load: r.load, threads: r.threads });
        }
        (jobs, labels)
    }

    fn columns_of(jobs: &[Job]) -> Vec<Vec<CellValue>> {
        vec![
            jobs.iter().map(|j| CellValue::String(j.lane.clone())).collect(),
            jobs.iter().map(|j| CellValue::String(j.forms.clone())).collect(),
            jobs.iter().map(|j| CellValue::Integer(j.launches)).collect(),
            jobs.iter().map(|j| CellValue::Float(j.units)).collect(),
            jobs.iter().map(|j| CellValue::Integer(j.cold)).collect(),
            jobs.iter().map(|j| CellValue::Float(j.load)).collect(),
            jobs.iter().map(|j| CellValue::Integer(j.threads)).collect(),
        ]
    }

    fn timed<T>(f: impl FnOnce() -> T) -> (T, f64, f64) {
        let (w, c) = (std::time::Instant::now(), crate::process_cpu());
        let r = f();
        (r, w.elapsed().as_secs_f64(), crate::process_cpu() - c)
    }

    /// `timed`, with the GPU seconds of the forest kernels' command buffers the run awaited.
    fn timed_gpu<T>(f: impl FnOnce() -> T) -> (T, f64, f64, f64) {
        let g = crate::device::gpu_seconds_awaited();
        let (r, w, c) = timed(f);
        (r, w, c, crate::device::gpu_seconds_awaited() - g)
    }

    fn train_bench(what: &str, cols: &[Vec<CellValue>], labels: &[f32], config: &RandomForestProcedureConfig) -> (Arc<DatasetFeatureSpace>, Forest) {
        let names = ["lane", "forms", "launches", "units", "cold", "load", "threads"];
        let named: Vec<(String, Vec<CellValue>)> = names.iter().zip(cols).map(|(n, c)| (n.to_string(), c.clone())).collect();
        let (fs, w0, c0) = timed(|| Arc::new(DatasetFeatureSpace::from_columns(&named, FeatureType::Boolean).unwrap()));
        let typed: Vec<(String, crate::dataset_feature_space::ColumnData)> = named.iter().map(|(n, v)| (n.clone(), crate::dataset_feature_space::ColumnData::from_values(n, v).unwrap())).collect();
        let _ = DatasetFeatureSpace::from_columns_device(&typed[..1], FeatureType::Boolean).unwrap();
        let (fsd, wd, cd) = timed(|| DatasetFeatureSpace::from_columns_device(&typed, FeatureType::Boolean).unwrap());
        for i in 0..names.len() {
            assert_eq!(format!("{:?}", fs.column(i).unwrap().bucket_descriptions), format!("{:?}", fsd.column(i).unwrap().bucket_descriptions));
        }
        eprintln!("feature space {what}, {} rows: host {:.0} ms ({:.0} ms CPU), device {:.0} ms ({:.0} ms CPU)", labels.len(), w0 * 1e3, c0 * 1e3, wd * 1e3, cd * 1e3);
        let (all, w1, c1) = timed(|| training_data(fs.clone(), labels, None, None).unwrap());
        let (forest, w2, c2) = timed(|| train_forest(&all, config).unwrap());
        for (i, t) in forest.trees.iter().enumerate() {
            if let Err(e) = FlatForest::new(&Forest { fs: forest.fs.clone(), trees: vec![t.clone()], weights: vec![1.0], target_scale: None }) {
                let r = t.node(t.root).map(|n| (n.child_true, n.child_false, n.child_missing, n.split_bucket, n.base.examples));
                panic!("{what}: tree {i}: {e}; root {:?} {r:?}", t.root);
            }
        }
        let flat = FlatForest::new(&forest).unwrap();
        eprintln!("train {what}: {} rows, {} bags x {} trees, depth {}: feature space {:.0} ms ({:.0} ms CPU), rows {:.0} ms ({:.0} ms CPU), forest {:.0} ms wall, {:.0} ms CPU; {} nodes, deepest {}",
            labels.len(), config.feature_vector_samplings, config.feature_samplings, config.max_depth, w0 * 1e3, c0 * 1e3, w1 * 1e3, c1 * 1e3, w2 * 1e3, c2 * 1e3, flat.nodes.len(), flat.max_depth);
        (fs, forest)
    }

    fn right(p: &[[f32; 2]], l: &[f32]) -> f64 {
        p.iter().zip(l).filter(|(p, l)| (p[1] > 0.5) == (**l != 0.0)).count() as f64 / l.len() as f64
    }

    /// Training and prediction on the engine's job samples (`BENCH_SAMPLES`, a CSV of costs.sqlite's samples) and
    /// on synthetic jobs drawn from them at the fit's window (20,000) and the store's size (500,000), sizes in
    /// `BENCH_SIZES`; prediction in batches from 1 to 65,536 rows: on the host (the committee), on the device with
    /// the forest uploaded per call, and with the forest resident.
    #[test]
    #[ignore = "benchmark: run by name with --ignored --nocapture, BENCH_SAMPLES set"]
    fn bench_training_and_prediction() {
        if crate::gpu::shared::get().is_none() {
            return;
        }
        let real = real_jobs();
        assert!(!real.is_empty(), "BENCH_SAMPLES");
        let fsp: f32 = std::env::var("BENCH_FSP").ok().and_then(|v| v.parse().ok()).unwrap_or(0.3);
        let full = RandomForestProcedureConfig { feature_sampling_prop: fsp, ..Default::default() };
        let shallow = RandomForestProcedureConfig { max_depth: 8, feature_sampling_prop: fsp, ..Default::default() };
        // Warm the kernels.
        let (wj, wl) = synthetic(&real, 2000, 99);
        train_bench("warm-up", &columns_of(&wj), &wl, &shallow);

        // The real samples: did the job take longer than its price said?
        let labels: Vec<f32> = real.iter().map(|j| (j.wall > j.estimate) as u8 as f32).collect();
        eprintln!("real: {} samples, {:.2} over their price", real.len(), labels.iter().sum::<f32>() / labels.len() as f32);
        for c in [&full, &shallow] {
            train_bench("real", &columns_of(&real), &labels, c);
        }

        let sizes: Vec<usize> = std::env::var("BENCH_SIZES").ok().map(|v| v.split(',').map(|x| x.parse().unwrap()).collect()).unwrap_or(vec![20000]);
        let (test_jobs, test_labels) = synthetic(&real, 65536, 7);
        let test_cols = columns_of(&test_jobs);
        let mut kept = None;
        for &n in &sizes {
            let (jobs, labels) = synthetic(&real, n, 1);
            for c in [&full, &shallow] {
                let (fs, forest) = train_bench("synthetic", &columns_of(&jobs), &labels, c);
                let rows = RowBuckets::from_values(&fs, &test_cols).unwrap();
                eprintln!("  held out: {:.3} right ({:.2} of the labels true)", right(&FlatForest::new(&forest).unwrap().predict_device(&rows).unwrap(), &test_labels), test_labels.iter().sum::<f32>() / test_labels.len() as f32);
                if n == sizes[0] && std::ptr::eq(c, &full) {
                    kept = Some((fs, forest));
                }
            }
        }

        let (fs, forest) = kept.unwrap();
        let flat = FlatForest::new(&forest).unwrap();
        let ((), wr, _) = timed(|| ());
        let _ = wr;
        let (resident, wu, _) = timed(|| DeviceForest::new(&flat).unwrap());
        eprintln!("predict: forest of {} trees, {} nodes, uploaded once in {:.0} us", flat.roots.len(), flat.nodes.len(), wu * 1e6);
        let host_forest = HostForest::new(&forest);
        for b in [1usize, 16, 256, 4096, 65536] {
            let cols: Vec<Vec<CellValue>> = test_cols.iter().map(|c| c[..b].to_vec()).collect();
            let reps = (2000 / b).clamp(3, 20);
            let per = |w: f64| w / reps as f64 * 1e6;
            let (rows, wb, cb) = timed(|| { let mut r = None; for _ in 0..reps { r = Some(RowBuckets::from_values(&fs, &cols).unwrap()); } r.unwrap() });
            eprintln!("  batch {b:>6} x{reps}: bucketize {:>9.1} us ({:>9.1} CPU)", per(wb), per(cb));
            let hreps = if b > 256 { 0 } else { reps };
            let (host, wh, ch) = timed(|| { let mut r = Vec::new(); for _ in 0..hreps { r = host_forest.predict(&rows).unwrap(); } r });
            let per = |w: f64| if hreps == 0 { 0.0 } else { w / reps as f64 * 1e6 };
            eprintln!("  batch {b:>6}: host {:>9.1} us ({:>9.1} CPU), {:>7.1} ns/row", per(wh), per(ch), per(wh) * 1e3 / b as f64);
            let per = |w: f64| w / reps as f64 * 1e6;
            let mut gpu = 0.0;
            let (res, wres, cres) = timed(|| { let mut r = Vec::new(); for _ in 0..reps { let (p, g) = resident.predict_timed(&rows).unwrap(); r = p; gpu += g; } r });
            eprintln!("  batch {b:>6}: resident {:>8.1} us wall ({:>7.1} CPU), GPU {:>7.1} us, {:>6.1} ns/row on the GPU", per(wres), per(cres), per(gpu), per(gpu) * 1e3 / b as f64);
            let (dev, wd, cd) = timed(|| { let mut r = Vec::new(); for _ in 0..reps.min(5) { r = flat.predict_device(&rows).unwrap(); } r });
            let per5 = |w: f64| w / reps.min(5) as f64 * 1e6;
            eprintln!("  batch {b:>6}: device+upload {:>8.1} us wall ({:>7.1} CPU)", per5(wd), per5(cd));
            let per = |w: f64| w / reps as f64 * 1e6;
            let _ = per;
            for r in 0..b {
                assert!((host.get(r).map_or(dev[r][1], |h| h[1]) - dev[r][1]).abs() < 1e-5 && (res[r][1] - dev[r][1]).abs() < 1e-5);
            }
        }
    }

    /// One data set of the comparison with other libraries: rows to train on and rows held out, each with a label
    /// (classification) and a target (regression).
    struct Suite {
        name: String,
        train: Vec<Job>,
        test: Vec<Job>,
        train_labels: Vec<f32>,
        test_labels: Vec<f32>,
        train_targets: Vec<f32>,
        test_targets: Vec<f32>,
    }

    const NAMES: [&str; 7] = ["lane", "forms", "launches", "units", "cold", "load", "threads"];

    fn named(cols: Vec<Vec<CellValue>>) -> Vec<(String, Vec<CellValue>)> {
        NAMES.iter().zip(cols).map(|(n, c)| (n.to_string(), c)).collect()
    }

    fn regression_scores(p: &[f64], t: &[f32]) -> (f64, f64) {
        let mean = t.iter().map(|&t| t as f64).sum::<f64>() / t.len() as f64;
        let se: f64 = p.iter().zip(t).map(|(p, &t)| (p - t as f64).powi(2)).sum();
        let st: f64 = t.iter().map(|&t| (t as f64 - mean).powi(2)).sum();
        ((se / t.len() as f64).sqrt(), 1.0 - se / st)
    }

    /// `x` solved from `a x = b` (n x n, row major), by elimination with partial pivoting.
    fn solve(mut a: Vec<f64>, mut b: Vec<f64>) -> Vec<f64> {
        let n = b.len();
        for c in 0..n {
            let p = (c..n).max_by(|&i, &j| a[i * n + c].abs().total_cmp(&a[j * n + c].abs())).unwrap();
            for k in 0..n { a.swap(c * n + k, p * n + k); }
            b.swap(c, p);
            let d = a[c * n + c];
            if d.abs() < 1e-300 { continue; }
            for r in 0..n {
                if r != c {
                    let f = a[r * n + c] / d;
                    for k in 0..n { a[r * n + k] -= f * a[c * n + k]; }
                    b[r] -= f * b[c];
                }
            }
        }
        (0..n).map(|i| if a[i * n + i].abs() < 1e-300 { 0.0 } else { b[i] / a[i * n + i] }).collect()
    }

    /// A probability's log odds, the probability kept off 0 and 1 (a leaf of one label's rows gives either).
    fn log_odds(p: f32) -> f64 {
        let p = (p as f64).clamp(1e-4, 1.0 - 1e-4);
        (p / (1.0 - p)).ln()
    }

    /// The logistic curve `1 / (1 + exp(-(a x + b)))` of least log loss over `(x, label)` (Platt 1999): the labels
    /// smoothed to Platt's targets, `(n+ + 1) / (n+ + 2)` and `1 / (n- + 2)`, so that separable data has a finite
    /// fit; Newton's method, each step halved until the loss falls.
    fn platt(x: &[f64], labels: &[f32]) -> (f64, f64) {
        let pos = labels.iter().filter(|&&l| l != 0.0).count() as f64;
        let neg = labels.len() as f64 - pos;
        let (hi, lo) = ((pos + 1.0) / (pos + 2.0), 1.0 / (neg + 2.0));
        let y: Vec<f64> = labels.iter().map(|&l| if l != 0.0 { hi } else { lo }).collect();
        let loss = |a: f64, b: f64| -> f64 {
            x.iter().zip(&y).map(|(&x, &y)| {
                let z = a * x + b;
                // log(1 + e^z) - y z, stably
                (if z > 0.0 { z + (-z).exp().ln_1p() } else { z.exp().ln_1p() }) - y * z
            }).sum()
        };
        let (mut a, mut b) = (1.0, 0.0);
        let mut current = loss(a, b);
        for _ in 0..100 {
            let (mut ga, mut gb, mut haa, mut hab, mut hbb) = (0.0, 0.0, 1e-12, 0.0, 1e-12);
            for (&x, &y) in x.iter().zip(&y) {
                let q = 1.0 / (1.0 + (-(a * x + b)).exp());
                let (g, h) = (q - y, q * (1.0 - q));
                ga += g * x;
                gb += g;
                haa += h * x * x;
                hab += h * x;
                hbb += h;
            }
            let det = haa * hbb - hab * hab;
            let (da, db) = ((hbb * ga - hab * gb) / det, (haa * gb - hab * ga) / det);
            let mut step = 1.0;
            while step > 1e-8 && loss(a - step * da, b - step * db) > current {
                step /= 2.0;
            }
            if step <= 1e-8 {
                break;
            }
            a -= step * da;
            b -= step * db;
            let next = loss(a, b);
            let done = current - next < 1e-12 * current.abs().max(1.0);
            current = next;
            if done {
                break;
            }
        }
        (a, b)
    }

    /// `cols` cycled to `n` rows.
    fn cycled(cols: &[Vec<CellValue>], n: usize) -> Vec<Vec<CellValue>> {
        cols.iter().map(|c| (0..n).map(|i| c[i % c.len()].clone()).collect()).collect()
    }

    /// Batch prediction on resident forests (one dispatch and wait each): per batch size, the call's wall and CPU
    /// and the GPU's time, the mean of several calls.
    /// Batch prediction at each size, three ways: the values bucketized on the host (`RowBuckets::from_values`,
    /// timed alone), the forest on those buckets (`predict`), and values to predictions on the device
    /// (`predict_values`: bucketizing in the same command buffer). The values come as typed columns
    /// (`ColumnData`), as a caller holds them; turning cells into them is not timed.
    fn batch_timings(what: &str, fs: &DatasetFeatureSpace, forests: &DeviceForest, test_cols: &[Vec<CellValue>]) {
        let bucketizer = DeviceBucketizer::new(fs).unwrap();
        for b in [1usize, 16, 256, 4096, 65536] {
            let cells = cycled(test_cols, b);
            let typed = typed_columns(&cells);
            let reps = if b <= 256 { 20 } else { 3 };
            let r = reps as f64;
            let (rows, hw, hc) = timed(|| {
                let mut rows = None;
                for _ in 0..reps {
                    rows = Some(RowBuckets::from_values(fs, &cells).unwrap());
                }
                rows.unwrap()
            });
            let (gpu, w, c) = timed(|| (0..reps).map(|_| forests.predict_timed(&rows).unwrap().1).sum::<f64>());
            let (dgpu, dw, dc) = timed(|| (0..reps).map(|_| forests.predict_values_timed(&bucketizer, &typed).unwrap().1).sum::<f64>());
            eprintln!("BATCH {what} batch {b:6}: host bucketize {:8.1} us wall {:8.1} us CPU; predict buckets {:8.1} us wall {:8.1} us CPU {:8.1} us GPU; \
                device bucketize+predict {:8.1} us wall {:8.1} us CPU {:8.1} us GPU a call; {:8.1} ns/row wall",
                hw / r * 1e6, hc / r * 1e6, w / r * 1e6, c / r * 1e6, gpu / r * 1e6, dw / r * 1e6, dc / r * 1e6, dgpu / r * 1e6, dw / r / b as f64 * 1e9);
        }
    }

    /// Cells as the typed columns a caller holds (`ColumnData`).
    fn typed_columns(cols: &[Vec<CellValue>]) -> Vec<ColumnData> {
        cols.iter().enumerate().map(|(i, c)| ColumnData::from_values(&format!("c{i}"), c).unwrap()).collect()
    }

    /// One data set: exported for the other libraries (`BENCH_EXPORT`), then this forest's runs.
    /// - classification and regression, upstream's categorical split and CART's, depth 20 and 8;
    /// - the K-bucket regressor for each K in `BENCH_K`: K - 1 forests, forest k predicting "the target is above
    ///   the training targets' k/K quantile", trained on 80% of the training rows; the value from those
    ///   probabilities by the bucket medians (expected value) and by least squares fitted on the other 20%;
    /// - batch prediction for the regression and K-bucket forests.
    fn run_suite(s: &Suite) {
        if let Ok(dir) = std::env::var("BENCH_EXPORT") {
            for (part, jobs, labels, targets) in [("train", &s.train, &s.train_labels, &s.train_targets), ("test", &s.test, &s.test_labels, &s.test_targets)] {
                let mut out = String::from("lane,forms,launches,units,cold,load,threads,label,target\n");
                for ((j, l), t) in jobs.iter().zip(labels.iter()).zip(targets.iter()) {
                    out += &format!("{},{},{},{},{},{},{},{},{}\n", j.lane, j.forms.replace(',', ";"), j.launches, j.units, j.cold, j.load, j.threads, l, t);
                }
                std::fs::write(format!("{dir}/{}_{part}.csv", s.name), out).unwrap();
            }
        }
        let only = std::env::var("BENCH_ONLY").unwrap_or_default();
        let want = |w: &str| only.is_empty() || only.split(',').any(|o| o == w);
        let (train_cols, test_cols) = (named(columns_of(&s.train)), columns_of(&s.test));
        let fsp: f32 = std::env::var("BENCH_FSP").ok().and_then(|v| v.parse().ok()).unwrap_or(1.0);
        let fs_class = Arc::new(DatasetFeatureSpace::from_columns(&train_cols, FeatureType::Boolean).unwrap());
        let fs_real = Arc::new(DatasetFeatureSpace::from_columns(&train_cols, FeatureType::Real).unwrap());
        // Warm the kernels.
        train_forest(&training_data(fs_class.clone(), &s.train_labels, None, None).unwrap(), &RandomForestProcedureConfig { feature_vector_samplings: 1, feature_samplings: 2, ..Default::default() }).unwrap();
        let nt = s.test.len();
        // The rows a calibrated model trains on (80% of the training rows) and calibrates on (the other 20%).
        let fit: Vec<usize> = (0..s.train.len()).filter(|&i| !h(i, 13).is_multiple_of(5)).collect();
        let cal: Vec<usize> = (0..s.train.len()).filter(|&i| h(i, 13).is_multiple_of(5)).collect();
        let pick = |cols: &[(String, Vec<CellValue>)], rows: &[usize]| -> Vec<Vec<CellValue>> { cols.iter().map(|(_, c)| rows.iter().map(|&i| c[i].clone()).collect()).collect() };
        let fit_cols = named(pick(&train_cols, &fit));
        let cal_cols: Vec<Vec<CellValue>> = pick(&train_cols, &cal);
        let fs_fit = Arc::new(DatasetFeatureSpace::from_columns(&fit_cols, FeatureType::Boolean).unwrap());
        // BENCH_MIN_LEAF: the fewest rows a leaf may have; BENCH_PER_TREE: a row sample per tree (100 bags of one
        // tree) rather than upstream's 5 bags of 20.
        let min_leaf: u32 = std::env::var("BENCH_MIN_LEAF").ok().and_then(|v| v.parse().ok()).unwrap_or(1);
        let per_tree = std::env::var("BENCH_PER_TREE").is_ok();
        let depths: Vec<i32> = std::env::var("BENCH_DEPTHS").ok().map(|v| v.split(',').map(|x| x.parse().unwrap()).collect()).unwrap_or(vec![20, 8]);
        let tag = format!("{}{}", if min_leaf > 1 { format!("-leaf{min_leaf}") } else { String::new() }, if per_tree { "-pertree" } else { "" });
        for &depth in &depths {
            for subsets in [false, true] {
                let mut config = RandomForestProcedureConfig { max_depth: depth, categorical_subsets: subsets, feature_sampling_prop: fsp, min_leaf_examples: min_leaf, ..Default::default() };
                if per_tree {
                    config.feature_vector_samplings = 100;
                    config.feature_samplings = 1;
                }
                let kind = format!("{}{tag}", if subsets { "cart" } else { "one-vs-rest" });
                if want("classification") {
                    let (forest, w, c, tg) = timed_gpu(|| train_forest(&training_data(fs_class.clone(), &s.train_labels, None, None).unwrap(), &config).unwrap());
                    let flat = FlatForest::new(&forest).unwrap();
                    let rows = RowBuckets::from_values(&fs_class, &test_cols).unwrap();
                    let resident = DeviceForest::new(&flat).unwrap();
                    let ((p, gpu), pw, pc) = timed(|| resident.predict_timed(&rows).unwrap());
                    let ll = p.iter().zip(&s.test_labels).map(|(p, &l)| -((if l != 0.0 { p[1] } else { p[0] }).clamp(1e-6, 1.0) as f64).ln()).sum::<f64>() / p.len() as f64;
                    eprintln!("RESULT {} rerail-{kind} classification depth {depth}: train {:.0} ms wall {:.0} ms CPU {:.0} ms GPU; {} nodes; predict {nt} {:.1} ms wall {:.1} ms CPU {:.2} ms GPU; accuracy {:.4} logloss {:.4}",
                        s.name, w * 1e3, c * 1e3, tg * 1e3, flat.nodes.len(), pw * 1e3, pc * 1e3, gpu * 1e3, right(&p, &s.test_labels), ll);
                }
                if want("calibrated") {
                    // The forest on 80% of the training rows; a logistic curve over its log odds fitted on the other
                    // 20% (Platt's calibration, mldb's GLZ probabilizer with a logit link).
                    let fit_labels: Vec<f32> = fit.iter().map(|&i| s.train_labels[i]).collect();
                    let cal_labels: Vec<f32> = cal.iter().map(|&i| s.train_labels[i]).collect();
                    let ((resident, a, b), w, c, tg) = timed_gpu(|| {
                        let forest = train_forest(&training_data(fs_fit.clone(), &fit_labels, None, None).unwrap(), &config).unwrap();
                        let resident = DeviceForest::new(&FlatForest::new(&forest).unwrap()).unwrap();
                        let p = resident.predict(&RowBuckets::from_values(&fs_fit, &cal_cols).unwrap()).unwrap();
                        let (a, b) = platt(&p.iter().map(|p| log_odds(p[1])).collect::<Vec<_>>(), &cal_labels);
                        (resident, a, b)
                    });
                    let rows = RowBuckets::from_values(&fs_fit, &test_cols).unwrap();
                    let ((p, gpu), pw, pc) = timed(|| {
                        let (p, gpu) = resident.predict_timed(&rows).unwrap();
                        (p.iter().map(|p| { let q = 1.0 / (1.0 + (-(a * log_odds(p[1]) + b)).exp()); [(1.0 - q) as f32, q as f32] }).collect::<Vec<_>>(), gpu)
                    });
                    let ll = p.iter().zip(&s.test_labels).map(|(p, &l)| -((if l != 0.0 { p[1] } else { p[0] }).clamp(1e-6, 1.0) as f64).ln()).sum::<f64>() / p.len() as f64;
                    eprintln!("RESULT {} rerail-{kind}-platt classification depth {depth}: train {:.0} ms wall {:.0} ms CPU {:.0} ms GPU; curve {a:.3} x + {b:.3}; predict {nt} {:.1} ms wall {:.1} ms CPU {:.2} ms GPU; accuracy {:.4} logloss {:.4}",
                        s.name, w * 1e3, c * 1e3, tg * 1e3, pw * 1e3, pc * 1e3, gpu * 1e3, right(&p, &s.test_labels), ll);
                }
                if want("regression") {
                    let (forest, w, c, tg) = timed_gpu(|| train_regression_forest(fs_real.clone(), &s.train_targets, None, None, &config).unwrap());
                    let flat = FlatForest::new(&forest).unwrap();
                    let rows = RowBuckets::from_values(&fs_real, &test_cols).unwrap();
                    let resident = DeviceForest::new(&flat).unwrap();
                    let ((p, gpu), pw, pc) = timed(|| resident.predict_timed(&rows).unwrap());
                    let values: Vec<f64> = p.iter().map(|p| forest.regression_value(*p).unwrap()).collect();
                    let (rmse, r2) = regression_scores(&values, &s.test_targets);
                    eprintln!("RESULT {} rerail-{kind} regression depth {depth}: train {:.0} ms wall {:.0} ms CPU {:.0} ms GPU; {} nodes; predict {nt} {:.1} ms wall {:.1} ms CPU {:.2} ms GPU; rmse {rmse:.4} r2 {r2:.4}",
                        s.name, w * 1e3, c * 1e3, tg * 1e3, flat.nodes.len(), pw * 1e3, pc * 1e3, gpu * 1e3);
                    if depth == 20 && !subsets && want("batch") {
                        batch_timings(&format!("{} regression depth {depth}", s.name), &fs_real, &resident, &test_cols);
                    }
                }
                if !want("kbucket") {
                    continue;
                }
                let ks: Vec<usize> = std::env::var("BENCH_K").ok().map(|v| v.split(',').map(|x| x.parse().unwrap()).collect()).unwrap_or(vec![2, 4, 8, 16]);
                let fs = &fs_fit;
                let mut sorted: Vec<f32> = fit.iter().map(|&i| s.train_targets[i]).collect();
                sorted.sort_by(f32::total_cmp);
                for &k in &ks {
                    let thresholds: Vec<f32> = (1..k).map(|q| sorted[q * sorted.len() / k]).collect();
                    // Each bucket's median target, bucket b holding the targets between thresholds b - 1 and b.
                    let medians: Vec<f64> = (0..k).map(|b| sorted[(2 * b + 1) * sorted.len() / (2 * k)] as f64).collect();
                    // The K - 1 forests, resident together: one dispatch predicts them all.
                    let ((forests, nodes), w, c, tg) = timed_gpu(|| {
                        let mut flats = Vec::new();
                        for &t in &thresholds {
                            let labels: Vec<f32> = fit.iter().map(|&i| (s.train_targets[i] > t) as u8 as f32).collect();
                            let forest = train_forest(&training_data(fs.clone(), &labels, None, None).unwrap(), &config).unwrap();
                            flats.push(FlatForest::new(&forest).unwrap());
                        }
                        let nodes: usize = flats.iter().map(|f| f.nodes.len()).sum();
                        (DeviceForest::new_many(&flats.iter().collect::<Vec<_>>()).unwrap(), nodes)
                    });
                    // The probabilities "above threshold k", per row, for a set of rows (bucketized on the device).
                    let bucketizer = DeviceBucketizer::new(fs).unwrap();
                    let probs = |cols: &[ColumnData]| -> (Vec<Vec<f64>>, f64) {
                        let (p, gpu) = forests.predict_values_timed(&bucketizer, cols).unwrap();
                        (p.chunks(k - 1).map(|r| r.iter().map(|p| p[1] as f64).collect()).collect(), gpu)
                    };
                    // Least squares over [1, p_1 .. p_{K-1}] on the calibration rows (a little ridge).
                    let (cal_p, _) = probs(&typed_columns(&cal_cols));
                    let test_typed = typed_columns(&test_cols);
                    let n = k;
                    let (mut a, mut b) = (vec![0.0; n * n], vec![0.0; n]);
                    for (p, &i) in cal_p.iter().zip(&cal) {
                        let x: Vec<f64> = std::iter::once(1.0).chain(p.iter().copied()).collect();
                        for r in 0..n {
                            b[r] += x[r] * s.train_targets[i] as f64;
                            for q in 0..n {
                                a[r * n + q] += x[r] * x[q];
                            }
                        }
                    }
                    for r in 1..n {
                        a[r * n + r] += 1e-3;
                    }
                    let coef = solve(a, b);
                    let ((test_p, gpu), pw, pc) = timed(|| probs(&test_typed));
                    let expected: Vec<f64> = test_p.iter().map(|p| medians[0] + p.iter().enumerate().map(|(q, &pq)| pq * (medians[q + 1] - medians[q])).sum::<f64>()).collect();
                    let fitted: Vec<f64> = test_p.iter().map(|p| coef[0] + p.iter().zip(&coef[1..]).map(|(p, c)| p * c).sum::<f64>()).collect();
                    let (rmse_e, r2_e) = regression_scores(&expected, &s.test_targets);
                    let (rmse_l, r2_l) = regression_scores(&fitted, &s.test_targets);
                    eprintln!("RESULT {} rerail-{kind}-k{k} kbucket depth {depth}: train {:.0} ms wall {:.0} ms CPU {:.0} ms GPU; {nodes} nodes; predict {nt} {:.1} ms wall {:.1} ms CPU {:.2} ms GPU; expected rmse {rmse_e:.4} r2 {r2_e:.4}; least squares rmse {rmse_l:.4} r2 {r2_l:.4}",
                        s.name, w * 1e3, c * 1e3, tg * 1e3, pw * 1e3, pc * 1e3, gpu * 1e3);
                    if depth == 20 && !subsets && k == 8 && want("batch") {
                        batch_timings(&format!("{} kbucket k{k} depth {depth}", s.name), fs, &forests, &test_cols);
                    }
                }
            }
        }
    }

    /// The comparison with other libraries (`BENCH_DATA`: `synthetic`, `real` or both, the default):
    /// - synthetic: the synthetic jobs, `BENCH_SIZES[0]` rows to train on and 20,000 held out; the label "the lane
    ///   beats the CPU", the target ln(wall);
    /// - real: the job samples (`BENCH_SAMPLES`), 70% to train on and 30% held out; the label "slower than its
    ///   price", the target ln(wall).
    #[test]
    #[ignore = "benchmark: run by name with --ignored --nocapture, BENCH_SAMPLES and BENCH_EXPORT set"]
    fn compare_with_libraries() {
        if crate::gpu::shared::get().is_none() {
            return;
        }
        let real = real_jobs();
        assert!(!real.is_empty(), "BENCH_SAMPLES");
        let data = std::env::var("BENCH_DATA").unwrap_or("synthetic,real".into());
        let target = |j: &Job| j.wall.max(1e-9).ln() as f32;
        if data.split(',').any(|d| d == "synthetic") {
            let n: usize = std::env::var("BENCH_SIZES").ok().and_then(|v| v.split(',').next()?.parse().ok()).unwrap_or(20000);
            let (train, train_labels) = synthetic(&real, n, 1);
            let (test, test_labels) = synthetic(&real, 20000, 7);
            let (train_targets, test_targets) = (train.iter().map(target).collect(), test.iter().map(target).collect());
            run_suite(&Suite { name: format!("synthetic{n}"), train, test, train_labels, test_labels, train_targets, test_targets });
        }
        if data.split(',').any(|d| d == "real") {
            let (train, test): (Vec<_>, Vec<_>) = real.iter().enumerate().partition(|(i, _)| h(*i, 11) % 10 < 7);
            let train: Vec<Job> = train.into_iter().map(|(_, j)| j.clone()).collect();
            let test: Vec<Job> = test.into_iter().map(|(_, j)| j.clone()).collect();
            let label = |j: &Job| (j.wall > j.estimate) as u8 as f32;
            run_suite(&Suite {
                name: "real".into(),
                train_labels: train.iter().map(label).collect(),
                test_labels: test.iter().map(label).collect(),
                train_targets: train.iter().map(target).collect(),
                test_targets: test.iter().map(target).collect(),
                train,
                test,
            });
        }
    }

    /// Rows of values bucketized on the device give the host's bucket words (`RowBuckets::from_values`) and
    /// predictions, with values training never saw: numbers past the splits, unseen strings, nulls in a column that
    /// had none, and numbers in a categorical column.
    #[test]
    fn device_bucketizing_is_the_host_s() {
        if crate::gpu::shared::get().is_none() {
            return;
        }
        let (cols, labels) = columns(3000, 3);
        let named: Vec<(String, Vec<CellValue>)> = cols.iter().enumerate().map(|(i, c)| (format!("c{i}"), c.clone())).collect();
        let fs = Arc::new(DatasetFeatureSpace::from_columns(&named, FeatureType::Boolean).unwrap());
        let forest = train_forest(&training_data(fs.clone(), &labels, None, None).unwrap(), &RandomForestProcedureConfig::default()).unwrap();
        let f = DeviceForest::new(&FlatForest::new(&forest).unwrap()).unwrap();
        let b = DeviceBucketizer::new(&fs).unwrap();
        let (mut test, _) = columns(777, 9);
        for (i, c) in test.iter_mut().enumerate() {
            for (r, v) in c.iter_mut().enumerate() {
                match (r % 11, i) {
                    (0, _) => *v = CellValue::Empty,
                    (1, _) if matches!(v, CellValue::String(_)) => *v = CellValue::String(format!("never seen {r}")),
                    (2, _) if matches!(v, CellValue::Float(_) | CellValue::Integer(_)) => *v = CellValue::Float(1e300 * if r % 2 == 0 { 1.0 } else { -1.0 }),
                    (3, _) if matches!(v, CellValue::Float(_) | CellValue::Integer(_)) => *v = CellValue::Float(-0.0),
                    _ => {}
                }
            }
        }
        for n in [777usize, 1, 33] {
            let part: Vec<Vec<CellValue>> = test.iter().map(|c| c[..n].to_vec()).collect();
            // A categorical column given numbers: every number is unseen there.
            let mut values: Vec<ColumnData> = part.iter().enumerate().map(|(i, c)| ColumnData::from_values(&format!("c{i}"), c).unwrap()).collect();
            let host = RowBuckets::from_values(&fs, &part).unwrap();
            let want = f.predict(&host).unwrap();
            // Unarmed: check both the default (`predict_values`, fused on <= 64 features) and the unfused
            // `rowBucketsKernel` path (poisoning `scratch.data` first so we verify the device actually wrote it).
            f.release_armed();
            let got = f.predict_values(&b, &values).unwrap();
            assert_eq!(got, want, "{n} rows");
            let words: Vec<usize> = b.columns.iter().map(|c| crate::bucket::WritableBucketList::words_required(n, (1u32 << c.bits) - 1)).collect();
            let unfused = {
                let mut scratch = f.scratch.lock().unwrap();
                scratch.data = None;
                f.predict_values_now_with_fused(&mut scratch, &b, &values, n, &words, false).unwrap().0
            };
            assert_eq!(unfused, want, "{n} rows (unfused)");
            let stride = host.columns.iter().map(|c| c.storage.data().len()).max().unwrap() + 1;
            let data = f.scratch.lock().unwrap().data.clone().unwrap().0;
            let data = unsafe { std::slice::from_raw_parts(data.contents().cast::<u32>(), stride * host.columns.len()) };
            for (i, c) in host.columns.iter().enumerate() {
                assert_eq!(&data[i * stride..i * stride + c.storage.data().len()], c.storage.data(), "{n} rows, column {i}");
            }
            if let Some(i) = values.iter().position(|v| matches!(v, ColumnData::Categorical { .. })) {
                values[i] = ColumnData::Numeric((0..n).map(|r| r as f64).collect());
                let mut swapped = part.clone();
                swapped[i] = (0..n).map(|r| CellValue::Float(r as f64)).collect();
                assert_eq!(f.predict_values(&b, &values).unwrap(), f.predict(&RowBuckets::from_values(&fs, &swapped).unwrap()).unwrap());
            }
        }
    }

    /// A prediction armed ahead (`Armed`) gives what one encoded on the call gives: calls of fewer rows than armed,
    /// more (armed anew, larger), columns of another kind (released, armed anew), and a call long after arming.
    #[test]
    fn an_armed_prediction_is_the_unarmed_ones() {
        if crate::gpu::shared::get().is_none() {
            return;
        }
        let (cols, labels) = columns(3000, 3);
        let named: Vec<(String, Vec<CellValue>)> = cols.iter().enumerate().map(|(i, c)| (format!("c{i}"), c.clone())).collect();
        let fs = Arc::new(DatasetFeatureSpace::from_columns(&named, FeatureType::Boolean).unwrap());
        let forest = train_forest(&training_data(fs.clone(), &labels, None, None).unwrap(), &RandomForestProcedureConfig::default()).unwrap();
        let f = DeviceForest::new(&FlatForest::new(&forest).unwrap()).unwrap();
        let b = DeviceBucketizer::new(&fs).unwrap();
        let (test, _) = columns(3000, 9);
        let mut armed_before = 0;
        for (k, n) in [100usize, 1, 64, 80, 700, 3000, 2, 3000].into_iter().enumerate() {
            let part: Vec<Vec<CellValue>> = test.iter().map(|c| c[k..k + n.min(3000 - k)].to_vec()).collect();
            let n = part[0].len();
            let mut values: Vec<ColumnData> = part.iter().enumerate().map(|(i, c)| ColumnData::from_values(&format!("c{i}"), c).unwrap()).collect();
            let want = f.predict(&RowBuckets::from_values(&fs, &part).unwrap()).unwrap();
            if k == 3 {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            let (got, gpu) = f.predict_values_timed(&b, &values).unwrap();
            // The same buckets; the trees summed over lanes chosen for the armed rows (`lanes_per_row`), not the
            // call's, so in another order: equal to rounding.
            assert_eq!(got.len(), want.len(), "{n} rows, call {k}");
            for (g, w) in got.iter().zip(&want) {
                assert!((g[0] - w[0]).abs() <= 1e-6 && (g[1] - w[1]).abs() <= 1e-6, "{n} rows, call {k}: {g:?} against {w:?}");
            }
            if k == 3 {
                eprintln!("an armed prediction 20 ms after arming: {:.3} ms of the GPU", gpu * 1e3);
            }
            if !crate::gpu::shared::get().is_some_and(|s| rerail_gpu::vec::on(&s.device) || DeviceForest::use_unified_scalar(&s.device, n)) {
                assert!(f.armed_count() > armed_before, "call {k}: armed after");
                armed_before = f.armed_count();
            }
            if k == 4 && let Some(i) = values.iter().position(|v| matches!(v, ColumnData::Categorical { .. })) {
                values[i] = ColumnData::Numeric((0..n).map(|r| r as f64).collect());
                let mut swapped = part.clone();
                swapped[i] = (0..n).map(|r| CellValue::Float(r as f64)).collect();
                let (got, want) = (f.predict_values(&b, &values).unwrap(), f.predict(&RowBuckets::from_values(&fs, &swapped).unwrap()).unwrap());
                assert!(got.iter().zip(&want).all(|(g, w)| (g[0] - w[0]).abs() <= 1e-6) && got.len() == want.len(), "kinds changed");
            }
        }
    }

    /// Columns of buckets the caller found (`predict_columns_timed`) predict as the values they came from, at sizes
    /// under and over the armed rows.
    #[test]
    fn bucket_columns_predict_as_their_values() {
        if crate::gpu::shared::get().is_none() {
            return;
        }
        let (cols, labels) = columns(3000, 3);
        let named: Vec<(String, Vec<CellValue>)> = cols.iter().enumerate().map(|(i, c)| (format!("c{i}"), c.clone())).collect();
        let fs = Arc::new(DatasetFeatureSpace::from_columns(&named, FeatureType::Boolean).unwrap());
        let forest = train_forest(&training_data(fs.clone(), &labels, None, None).unwrap(), &RandomForestProcedureConfig::default()).unwrap();
        let f = DeviceForest::new(&FlatForest::new(&forest).unwrap()).unwrap();
        let rules = BucketRules::new(&fs).unwrap();
        let b = DeviceBucketizer::from_rules(&rules).unwrap();
        let (test, _) = columns(3000, 9);
        for n in [5usize, 100, 2000, 1] {
            let part: Vec<Vec<CellValue>> = test.iter().map(|c| c[..n].to_vec()).collect();
            let values: Vec<ColumnData> = part.iter().enumerate().map(|(i, c)| ColumnData::from_values(&format!("c{i}"), c).unwrap()).collect();
            let want = f.predict(&RowBuckets::from_values(&fs, &part).unwrap()).unwrap();
            let buckets: Vec<Vec<u32>> = values
                .iter()
                .enumerate()
                .map(|(i, v)| match v {
                    ColumnData::Categorical { codes, names } => codes.iter().map(|&c| rules.bucket_of_name(i, names.get(c as usize).map(String::as_str))).collect(),
                    ColumnData::Numeric(_) => Vec::new(),
                })
                .collect();
            let given: Vec<PredictColumn<'_>> = values
                .iter()
                .zip(&buckets)
                .map(|(v, bk)| match v {
                    ColumnData::Numeric(x) => PredictColumn::Numbers(x),
                    ColumnData::Categorical { .. } => PredictColumn::Buckets(bk),
                })
                .collect();
            let (got, _) = f.predict_columns_timed(&b, &given).unwrap();
            assert_eq!(got.len(), want.len(), "{n} rows");
            for (g, w) in got.iter().zip(&want) {
                assert!((g[0] - w[0]).abs() <= 1e-6, "{n} rows: {g:?} against {w:?}");
            }
        }
    }

    /// Where a single-row call's time goes: each phase of `predict_timed`, the mean over many calls (wall and the
    /// process's CPU).
    #[test]
    #[ignore = "benchmark: run by name with --ignored --nocapture"]
    fn single_row_call_phases() {
        use ComputeKernelArgument::{Buffer as B, Int};
        if crate::gpu::shared::get().is_none() {
            return;
        }
        let (cols, labels) = columns(4000, 1);
        let named: Vec<(String, Vec<CellValue>)> = cols.iter().enumerate().map(|(i, c)| (format!("c{i}"), c.clone())).collect();
        let fs = Arc::new(DatasetFeatureSpace::from_columns(&named, FeatureType::Boolean).unwrap());
        let forest = train_forest(&training_data(fs.clone(), &labels, None, None).unwrap(), &RandomForestProcedureConfig::default()).unwrap();
        let f = DeviceForest::new(&FlatForest::new(&forest).unwrap()).unwrap();
        let one: Vec<Vec<CellValue>> = cols.iter().map(|c| c[..1].to_vec()).collect();
        let rows = RowBuckets::from_values(&fs, &one).unwrap();
        for _ in 0..20 {
            f.predict(&rows).unwrap();
        }
        let n = 300;
        let thread_cpu = rerail_gpu::os::thread_cpu;
        let wait = std::env::var("WAIT").unwrap_or("wait".into());
        let mut t = [(0.0f64, 0.0f64); 8];
        let mut tt = [0.0f64; 8];
        let names = ["lock + write rows", "queue (command buffer)", "encoder", "grid enqueue", "end encoder", "commit", "wait", "read out"];
        let shared = crate::gpu::shared::get().unwrap();
        for _ in 0..n {
            let mut mark = (std::time::Instant::now(), crate::process_cpu(), thread_cpu());
            let mut phase = |i: usize, t: &mut [(f64, f64); 8]| {
                let now = (std::time::Instant::now(), crate::process_cpu(), thread_cpu());
                t[i].0 += (now.0 - mark.0).as_secs_f64();
                t[i].1 += now.1 - mark.1;
                tt[i] += now.2 - mark.2;
                mark = now;
            };
            let mut scratch = f.scratch.lock().unwrap();
            let stride = rows.columns.iter().map(|c| c.storage.data().len()).max().unwrap_or(0) + 1;
            let words = stride * rows.columns.len() + 1;
            let d_data = kept::<u32>(&shared.device, &mut scratch.data, words);
            let data = unsafe { std::slice::from_raw_parts_mut(d_data.contents().cast::<u32>(), words) };
            for (i, c) in rows.columns.iter().enumerate() {
                data[i * stride..i * stride + c.storage.data().len()].copy_from_slice(c.storage.data());
            }
            let d_out = kept::<f32>(&shared.device, &mut scratch.out, 2);
            phase(0, &mut t);
            let mut queue = ComputeQueue::new(&shared.queue);
            phase(1, &mut t);
            let k = kernel("predictForestKernel").unwrap();
            let mut ctx = queue.new_bind_context(k.function);
            phase(2, &mut t);
            k.enqueue(&[
                ("numItems", Int(1)), ("numForests", Int(1)), ("numFeatures", Int(f.num_features as i64)), ("maxDepth", Int(f.max_depth as i64 + 1)),
                ("lanesPerRow", Int(lanes_per_row(1, f.max_trees as usize) as i64)), ("columnStride", Int(stride as i64)),
                ("bucketData", B(&d_data)), ("featureBits", B(&f.feature_bits_buf)), ("nodes", B(&f.nodes)), ("subsets", B(&f.subsets)), ("forestTreeStart", B(&f.forest_tree_start)),
                ("treeRoots", B(&f.roots)), ("treeWeights", B(&f.weights)), ("leafPreds", B(&f.leaves)), ("predictionsOut", B(&d_out)),
            ], &[1], &mut ctx).unwrap();
            phase(3, &mut t);
            drop(ctx);
            phase(4, &mut t);
            let event = queue.flush();
            phase(5, &mut t);
            match wait.as_str() {
                // Spinning on the status: the thread's CPU while the GPU works, no wake-up.
                "spin" => while !event.is_complete() { std::hint::spin_loop() },
                "yield" => while !event.is_complete() { std::thread::yield_now() },
                _ => event.await_().unwrap(),
            }
            phase(6, &mut t);
            let _ = unsafe { std::slice::from_raw_parts(d_out.contents().cast::<[f32; 2]>(), 1) }.to_vec();
            drop(queue);
            phase(7, &mut t);
        }
        for (name, (w, c)) in names.iter().zip(t) {
            let i = names.iter().position(|x| x == name).unwrap();
            eprintln!("PHASE {wait} {name:24} {:7.1} us wall {:7.1} us process CPU {:7.1} us this thread", w / n as f64 * 1e6, c / n as f64 * 1e6, tt[i] / n as f64 * 1e6);
        }
        // The whole call as `predict` makes it (a kept queue, a cached plan).
        let (w0, c0, t0) = (std::time::Instant::now(), crate::process_cpu(), thread_cpu());
        for _ in 0..n {
            f.predict(&rows).unwrap();
        }
        eprintln!("PHASE predict() whole call           {:7.1} us wall {:7.1} us process CPU {:7.1} us this thread", w0.elapsed().as_secs_f64() / n as f64 * 1e6, (crate::process_cpu() - c0) / n as f64 * 1e6, (thread_cpu() - t0) / n as f64 * 1e6);
    }
}
