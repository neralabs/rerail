//! Spike: hardware ray-tracing acceleration of decision-tree forest inference via UKL (`<ukl/rt.h>`).
//!
//! Encodes a `FlatForest` (or several forests over the same feature space, such as `CostModel`'s wall + CPU
//! forests) as a 3D triangle mesh and builds a static BLAS (`AccelerationStructure::build_triangles`).
//!
//! **Geometric encoding (`RtSubtree3D`).**
//! Each decision tree is decomposed into maximal connected subtrees over at most 3 features `(fx, fy, fz)`:
//! - A subtree's root binds `fx = root.feature`; `fy` and `fz` are chosen greedily to maximize the number of
//!   connected nodes absorbed in this subtree (minimizing portal hops / rays per tree).
//! - Each leaf of a 3-feature subtree is a disjoint axis-aligned box `[x0, x1) x [y0, y1) x [z0, z1)` in integer
//!   bucket space `[0, Bx) x [0, By) x [0, Bz)`, where `B = 1 << feature_bits[f]` is a power of two.
//! - Subtree `s` is placed in a non-overlapping unit cube `[ox, ox+1] x [oy, oy+1] x [oz, oz+1]` on a 3D grid with
//!   cell stride 2.0, scaling axis `a` by `inv_b = 1.0 / B` (an exact power-of-two float32).
//! - Each box emits **2 triangles** (a quad) on its top face `z = oz + z1 * inv_bz`. Because boxes partition the
//!   unit cube without overlap, a closest-hit ray from `(ox + (bx+0.5)*inv_bx, oy + (by+0.5)*inv_by, oz + (bz+0.5)*inv_bz)`
//!   in direction `(0, 0, +1)` hits the top face of the unique containing box dead-center (0.5 buckets from every
//!   edge), with 100% fixed-function triangle RT hardware and zero shader callbacks.
//! - Each box's payload (`box_targets[prim_id >> 1]`) is either negative (`-(leaf + 1)`: terminal forest leaf) or
//!   non-negative (portal to the next 3-feature subtree).
//!
//! **Control baseline.**
//! Alongside the RT kernel (`rt_predict_forest`), this module compiles a register-cached pure-compute kernel
//! (`rt_predict_forest_cached`) with the exact same thread/SIMD layout and per-row feature register pre-unpacking,
//! isolating true RT-core speedups from memory-caching improvements over `predictForestKernel`.

use std::collections::HashMap;

use crate::device::{
    alloc_uninitialized_array_sync, transfer_to_device_immutable, AccelerationStructure, Buffer, ComputeQueue,
};
use crate::randomforest_predict::{FlatForest, PredictNode, RowBuckets};

const UNUSED_FEATURE: u16 = 0xffff;
const MAX_CACHED_FEATURES: usize = 32;
/// Cap boxes emitted inside a single 3-feature subtree to prevent degenerate equality/subset chains from blowing up
/// triangle count; nodes past the cap become portals to fresh subtrees.
const MAX_BOXES_PER_SUBTREE: usize = 2048;

/// GPU-side metadata for one 3-feature subtree cell in the BLAS.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RtSubtreeDesc {
    pub ox: f32,
    pub oy: f32,
    pub oz: f32,
    pub inv_bx: f32,
    pub inv_by: f32,
    pub inv_bz: f32,
    pub fx: u16,
    pub fy: u16,
    pub fz: u16,
    pub pad: u16,
}
crate::memory_region::pod_struct!(RtSubtreeDesc { ox, oy, oz, inv_bx, inv_by, inv_bz, fx, fy, fz, pad });

/// Statistics describing a compiled RT forest geometry.
#[derive(Clone, Debug, Default)]
pub struct RtStats {
    pub num_forests: usize,
    pub num_trees: usize,
    pub num_nodes: usize,
    pub num_leaves: usize,
    pub max_depth: u32,
    pub num_subtrees: usize,
    pub num_boxes: usize,
    pub num_triangles: usize,
    pub max_portals: u32,
    pub blas_bytes: u64,
    pub compile_host_ms: f64,
    pub blas_build_ms: f64,
}

/// CPU-side compiled 3D-subtree triangle representation of one or more forests.
pub struct RtForestGeometry {
    pub num_forests: u32,
    pub num_features: usize,
    pub feature_bits: Vec<u32>,
    pub forest_tree_start: Vec<u32>,
    /// Per tree: `>= 0` root subtree index, `< 0` direct leaf `-(leaf + 1)`.
    pub tree_roots: Vec<i32>,
    pub tree_weights: Vec<f32>,
    pub leaf_preds: Vec<f32>,
    pub subtrees: Vec<RtSubtreeDesc>,
    /// Per box (`prim_id >> 1`): `< 0` terminal leaf `-(leaf + 1)`, `>= 0` portal subtree index.
    pub box_targets: Vec<i32>,
    pub vertices: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
    pub stats: RtStats,
}

/// Concatenates one or more `FlatForest`s into a single combined `FlatForest` + `forest_tree_start`.
pub fn combine_flats(flats: &[&FlatForest]) -> Result<(FlatForest, Vec<u32>), String> {
    let first = flats.first().ok_or("no forest")?;
    let mut all = FlatForest {
        num_features: first.num_features,
        feature_bits: first.feature_bits.clone(),
        ..Default::default()
    };
    let mut starts = vec![0u32];
    for f in flats {
        if f.num_features != first.num_features || f.feature_bits != first.feature_bits {
            return Err("forests over different feature spaces".into());
        }
        let (node0, leaf0, subset0) = (
            all.nodes.len() as i32,
            (all.leaf_preds.len() / 2) as i32,
            (all.subsets.len() / 16) as u32,
        );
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
    Ok((all, starts))
}

impl RtForestGeometry {
    /// Compiles one or more `FlatForest`s into 3D top-face triangle geometry.
    pub fn compile(flats: &[&FlatForest]) -> Result<Self, String> {
        let t0 = std::time::Instant::now();
        let (all, starts) = combine_flats(flats)?;
        if all.num_features > MAX_CACHED_FEATURES {
            return Err(format!("{} features exceeds spike limit {MAX_CACHED_FEATURES}", all.num_features));
        }

        let mut builder = Compiler {
            forest: &all,
            node_to_subtree: HashMap::new(),
            subtrees: Vec::new(),
            boxes: Vec::new(),
            box_targets: Vec::new(),
            max_portals: 0,
        };

        let mut tree_roots = Vec::with_capacity(all.roots.len());
        for &r in &all.roots {
            if r < 0 {
                tree_roots.push(r);
            } else {
                let st = builder.compile_subtree(r as usize, 1);
                tree_roots.push(st as i32);
            }
        }

        // Lay out subtrees on a compact 3D grid with cell stride 2.0 (1.0 unit cell + 1.0 unit gap).
        let n_st = builder.subtrees.len().max(1);
        let side = (n_st as f64).cbrt().ceil() as usize;
        let side = side.max(1);

        let mut subtrees = Vec::with_capacity(builder.subtrees.len());
        for (idx, st) in builder.subtrees.iter().enumerate() {
            let ix = idx % side;
            let iy = (idx / side) % side;
            let iz = idx / (side * side);
            let ox = (ix * 2) as f32;
            let oy = (iy * 2) as f32;
            let oz = (iz * 2) as f32;
            let inv_b = |f: u16| -> f32 {
                if f == UNUSED_FEATURE {
                    1.0
                } else {
                    let bits = all.feature_bits[f as usize];
                    1.0 / ((1u32 << bits) as f32)
                }
            };
            subtrees.push(RtSubtreeDesc {
                ox,
                oy,
                oz,
                inv_bx: inv_b(st.feats[0]),
                inv_by: inv_b(st.feats[1]),
                inv_bz: inv_b(st.feats[2]),
                fx: st.feats[0],
                fy: st.feats[1],
                fz: st.feats[2],
                pad: 0,
            });
        }

        // Emit 4 vertices and 2 triangles (6 indices) per box on its top face z = oz + z1 * inv_bz.
        let n_boxes = builder.boxes.len();
        let mut vertices = Vec::with_capacity(n_boxes * 4);
        let mut indices = Vec::with_capacity(n_boxes * 6);
        for b in &builder.boxes {
            let d = &subtrees[b.subtree];
            let x0 = d.ox + b.lo[0] as f32 * d.inv_bx;
            let x1 = d.ox + b.hi[0] as f32 * d.inv_bx;
            let y0 = d.oy + b.lo[1] as f32 * d.inv_by;
            let y1 = d.oy + b.hi[1] as f32 * d.inv_by;
            let z1 = d.oz + b.hi[2] as f32 * d.inv_bz;
            let v = vertices.len() as u32;
            vertices.push([x0, y0, z1]);
            vertices.push([x1, y0, z1]);
            vertices.push([x1, y1, z1]);
            vertices.push([x0, y1, z1]);
            indices.extend_from_slice(&[v, v + 1, v + 2, v, v + 2, v + 3]);
        }

        let stats = RtStats {
            num_forests: flats.len(),
            num_trees: all.roots.len(),
            num_nodes: all.nodes.len(),
            num_leaves: all.leaf_preds.len() / 2,
            max_depth: all.max_depth,
            num_subtrees: subtrees.len(),
            num_boxes: n_boxes,
            num_triangles: n_boxes * 2,
            max_portals: builder.max_portals,
            blas_bytes: 0,
            compile_host_ms: t0.elapsed().as_secs_f64() * 1e3,
            blas_build_ms: 0.0,
        };
        let box_targets = builder.box_targets;

        Ok(RtForestGeometry {
            num_forests: flats.len() as u32,
            num_features: all.num_features,
            feature_bits: all.feature_bits,
            forest_tree_start: starts,
            tree_roots,
            tree_weights: all.weights,
            leaf_preds: all.leaf_preds,
            subtrees,
            box_targets,
            vertices,
            indices,
            stats,
        })
    }

    /// Simulates the RT traversal on the host for `rows` to report exact average and max rays per tree walk.
    pub fn measure_rays(&self, rows: &RowBuckets) -> (f64, u32) {
        let mut total_rays: u64 = 0;
        let mut total_walks: u64 = 0;
        let mut max_rays: u32 = 0;
        // Build per-subtree box index only for host simulation.
        let mut boxes_by_st: Vec<Vec<(usize, [f32; 4], f32)>> = vec![Vec::new(); self.subtrees.len()];
        for (bi, chunk) in self.vertices.as_chunks::<4>().0.iter().enumerate() {
            // Recover subtree from grid coordinates.
            let n_st = self.subtrees.len().max(1);
            let side = (n_st as f64).cbrt().ceil() as usize;
            let ix = (chunk[0][0] / 2.0).floor() as usize;
            let iy = (chunk[0][1] / 2.0).floor() as usize;
            let iz = (chunk[0][2] / 2.0 - 1e-6).max(0.0).floor() as usize;
            let st = ix + iy * side + iz * side * side;
            boxes_by_st[st].push((bi, [chunk[0][0], chunk[1][0], chunk[0][1], chunk[2][1]], chunk[0][2]));
        }
        let sample_rows = rows.num_rows.min(256);
        let mut buckets = vec![0u32; self.num_features];
        for r in 0..sample_rows {
            for (bucket, col) in buckets.iter_mut().zip(&rows.columns) {
                *bucket = col.get(r as u32);
            }
            for &root in &self.tree_roots {
                let mut at = root;
                let mut rays = 0u32;
                while at >= 0 {
                    rays += 1;
                    let d = &self.subtrees[at as usize];
                    let rx = d.ox + (if d.fx != UNUSED_FEATURE { buckets[d.fx as usize] as f32 } else { 0.0 } + 0.5) * d.inv_bx;
                    let ry = d.oy + (if d.fy != UNUSED_FEATURE { buckets[d.fy as usize] as f32 } else { 0.0 } + 0.5) * d.inv_by;
                    let rz = d.oz + (if d.fz != UNUSED_FEATURE { buckets[d.fz as usize] as f32 } else { 0.0 } + 0.5) * d.inv_bz;
                    let mut best_t = f32::INFINITY;
                    let mut best_box = usize::MAX;
                    for &(bi, [x0, x1, y0, y1], z1) in &boxes_by_st[at as usize] {
                        if rx >= x0 && rx <= x1 && ry >= y0 && ry <= y1 && z1 > rz && (z1 - rz) < best_t {
                            best_t = z1 - rz;
                            best_box = bi;
                        }
                    }
                    assert!(best_box != usize::MAX, "host ray simulation missed in subtree {at}");
                    at = self.box_targets[best_box];
                }
                total_rays += rays as u64;
                total_walks += 1;
                max_rays = max_rays.max(rays);
            }
        }
        (total_rays as f64 / total_walks.max(1) as f64, max_rays)
    }
}

struct SubtreeBuild {
    feats: [u16; 3],
}

struct BoxRec {
    subtree: usize,
    lo: [u32; 3],
    hi: [u32; 3],
}

struct Compiler<'a> {
    forest: &'a FlatForest,
    node_to_subtree: HashMap<usize, usize>,
    subtrees: Vec<SubtreeBuild>,
    boxes: Vec<BoxRec>,
    box_targets: Vec<i32>,
    max_portals: u32,
}

impl<'a> Compiler<'a> {
    fn domain(&self, f: u16) -> u32 {
        if f == UNUSED_FEATURE {
            1
        } else {
            1u32 << self.forest.feature_bits[f as usize]
        }
    }

    /// Counts connected nodes reachable from `root` when only features in `allowed` are traversed.
    fn count_absorbed(&self, root: usize, allowed: [u16; 3]) -> usize {
        let mut stack = vec![root];
        let mut count = 0usize;
        while let Some(idx) = stack.pop() {
            let n = &self.forest.nodes[idx];
            if !allowed.contains(&n.feature) {
                continue;
            }
            count += 1;
            if n.child_true >= 0 {
                stack.push(n.child_true as usize);
            }
            if n.child_false >= 0 {
                stack.push(n.child_false as usize);
            }
        }
        count
    }

    /// Collects up to `limit` distinct candidate features appearing in the top levels under `root`.
    fn candidate_features(&self, root: usize, fx: u16, limit: usize) -> Vec<u16> {
        let mut counts: HashMap<u16, usize> = HashMap::new();
        let mut queue = std::collections::VecDeque::new();
        queue.push_back((root, 0u32));
        let mut visited = 0usize;
        while let Some((idx, depth)) = queue.pop_front() {
            if visited >= 256 {
                break;
            }
            visited += 1;
            let n = &self.forest.nodes[idx];
            if n.feature != fx {
                // Weight shallower nodes higher so top-level features are preferred.
                let w = 1usize << (10u32.saturating_sub(depth.min(10)));
                *counts.entry(n.feature).or_default() += w;
            }
            if n.child_true >= 0 {
                queue.push_back((n.child_true as usize, depth + 1));
            }
            if n.child_false >= 0 {
                queue.push_back((n.child_false as usize, depth + 1));
            }
        }
        let mut ranked: Vec<(u16, usize)> = counts.into_iter().collect();
        ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        ranked.into_iter().take(limit).map(|(f, _)| f).collect()
    }

    /// Picks the best `(fx, fy, fz)` for the subtree rooted at `root`.
    fn choose_features(&self, root: usize) -> [u16; 3] {
        let fx = self.forest.nodes[root].feature;
        let cands = self.candidate_features(root, fx, 10);
        if cands.is_empty() {
            return [fx, UNUSED_FEATURE, UNUSED_FEATURE];
        }
        if cands.len() == 1 {
            return [fx, cands[0], UNUSED_FEATURE];
        }
        let mut best = [fx, cands[0], cands[1]];
        let mut best_score = 0usize;
        for i in 0..cands.len() {
            for j in (i + 1)..cands.len() {
                let triple = [fx, cands[i], cands[j]];
                let s = self.count_absorbed(root, triple);
                if s > best_score {
                    best_score = s;
                    best = triple;
                }
            }
        }
        // Order (fx, fy, fz) so Z gets the feature with the FEWEST splits in this subtree:
        // rays travel along +Z, so minimizing splits along Z minimizes overlapping BVH slabs along each ray.
        let mut split_counts = [0usize; 3];
        let mut stack = vec![root];
        while let Some(idx) = stack.pop() {
            let n = &self.forest.nodes[idx];
            if let Some(a) = best.iter().position(|&f| f == n.feature) {
                split_counts[a] += 1;
                if n.child_true >= 0 {
                    stack.push(n.child_true as usize);
                }
                if n.child_false >= 0 {
                    stack.push(n.child_false as usize);
                }
            }
        }
        let mut order = [0usize, 1, 2];
        order.sort_by(|&a, &b| split_counts[b].cmp(&split_counts[a]));
        [best[order[0]], best[order[1]], best[order[2]]]
    }

    fn compile_subtree(&mut self, root: usize, depth_hops: u32) -> usize {
        if let Some(&existing) = self.node_to_subtree.get(&root) {
            return existing;
        }
        self.max_portals = self.max_portals.max(depth_hops);
        let feats = self.choose_features(root);
        let st_id = self.subtrees.len();
        self.subtrees.push(SubtreeBuild { feats });
        self.node_to_subtree.insert(root, st_id);

        let lo = [0u32; 3];
        let hi = [self.domain(feats[0]), self.domain(feats[1]), self.domain(feats[2])];
        let mut emitted = 0usize;
        let mut portals: Vec<(usize, usize)> = Vec::new(); // (box_idx, target_node_idx)
        self.emit_node(st_id, feats, root as i32, lo, hi, true, &mut emitted, &mut portals);

        for (box_idx, target_node) in portals {
            let child_st = self.compile_subtree(target_node, depth_hops + 1);
            self.box_targets[box_idx] = child_st as i32;
        }
        st_id
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_node(
        &mut self,
        st_id: usize,
        feats: [u16; 3],
        at: i32,
        lo: [u32; 3],
        hi: [u32; 3],
        is_root: bool,
        emitted: &mut usize,
        portals: &mut Vec<(usize, usize)>,
    ) {
        if at < 0 {
            self.boxes.push(BoxRec { subtree: st_id, lo, hi });
            self.box_targets.push(at);
            *emitted += 1;
            return;
        }
        let n = self.forest.nodes[at as usize];
        let axis = feats.iter().position(|&f| f == n.feature);
        let Some(axis) = axis else {
            // 4th feature: emit a portal box to a child subtree.
            let box_idx = self.boxes.len();
            self.boxes.push(BoxRec { subtree: st_id, lo, hi });
            self.box_targets.push(0); // patched after recursion
            portals.push((box_idx, at as usize));
            *emitted += 1;
            return;
        };

        if !is_root && *emitted >= MAX_BOXES_PER_SUBTREE {
            let box_idx = self.boxes.len();
            self.boxes.push(BoxRec { subtree: st_id, lo, hi });
            self.box_targets.push(0);
            portals.push((box_idx, at as usize));
            *emitted += 1;
            return;
        }

        let (a_lo, a_hi) = (lo[axis], hi[axis]);
        match n.ordinal {
            1 => {
                // True: bucket < split_bucket; False: bucket >= split_bucket.
                let s = n.split_bucket;
                if s <= a_lo {
                    self.emit_node(st_id, feats, n.child_false, lo, hi, false, emitted, portals);
                } else if s >= a_hi {
                    self.emit_node(st_id, feats, n.child_true, lo, hi, false, emitted, portals);
                } else {
                    let mut hi_t = hi;
                    hi_t[axis] = s;
                    self.emit_node(st_id, feats, n.child_true, lo, hi_t, false, emitted, portals);
                    let mut lo_f = lo;
                    lo_f[axis] = s;
                    self.emit_node(st_id, feats, n.child_false, lo_f, hi, false, emitted, portals);
                }
            }
            0 => {
                // True: bucket == split_bucket; False: bucket != split_bucket.
                let s = n.split_bucket;
                if s < a_lo || s >= a_hi {
                    self.emit_node(st_id, feats, n.child_false, lo, hi, false, emitted, portals);
                } else {
                    if a_lo < s {
                        let mut hi_l = hi;
                        hi_l[axis] = s;
                        self.emit_node(st_id, feats, n.child_false, lo, hi_l, false, emitted, portals);
                    }
                    let mut lo_m = lo;
                    let mut hi_m = hi;
                    lo_m[axis] = s;
                    hi_m[axis] = s + 1;
                    self.emit_node(st_id, feats, n.child_true, lo_m, hi_m, false, emitted, portals);
                    if s + 1 < a_hi {
                        let mut lo_r = lo;
                        lo_r[axis] = s + 1;
                        self.emit_node(st_id, feats, n.child_false, lo_r, hi, false, emitted, portals);
                    }
                }
            }
            _ => {
                // Categorical subset bitmask (512 bits = 16 u32 words).
                let set = &self.forest.subsets[n.split_bucket as usize * 16..(n.split_bucket as usize + 1) * 16];
                let in_set = |b: u32| b < 512 && ((set[(b >> 5) as usize] >> (b & 31)) & 1) != 0;
                // Partition [a_lo, a_hi) into contiguous runs of equal truth value.
                let mut runs: Vec<(u32, u32, bool)> = Vec::new();
                let mut cur_start = a_lo;
                let mut cur_val = in_set(a_lo);
                for b in (a_lo + 1)..a_hi {
                    let v = in_set(b);
                    if v != cur_val {
                        runs.push((cur_start, b, cur_val));
                        cur_start = b;
                        cur_val = v;
                    }
                }
                runs.push((cur_start, a_hi, cur_val));
                if !is_root && *emitted + runs.len() > MAX_BOXES_PER_SUBTREE {
                    let box_idx = self.boxes.len();
                    self.boxes.push(BoxRec { subtree: st_id, lo, hi });
                    self.box_targets.push(0);
                    portals.push((box_idx, at as usize));
                    *emitted += 1;
                    return;
                }
                for (r0, r1, val) in runs {
                    let mut rlo = lo;
                    let mut rhi = hi;
                    rlo[axis] = r0;
                    rhi[axis] = r1;
                    let child = if val { n.child_true } else { n.child_false };
                    self.emit_node(st_id, feats, child, rlo, rhi, false, emitted, portals);
                }
            }
        }
    }
}

/// UKL kernels for RT forest inference and register-cached compute baseline.
const RT_FOREST_UKL: &str = r#"
#include <ukl/rt.h>

typedef struct RtSubtreeDesc {
    float ox;
    float oy;
    float oz;
    float inv_bx;
    float inv_by;
    float inv_bz;
    uint16_t fx;
    uint16_t fy;
    uint16_t fz;
    uint16_t pad;
} RtSubtreeDesc;

typedef struct PredictNode {
    uint16_t feature;
    uint8_t bucketBits;
    uint8_t ordinal;
    uint32_t splitBucket;
    int32_t childTrue;
    int32_t childFalse;
} PredictNode;

typedef struct RtPredictArgs {
    uint32_t numItems;
    uint32_t numForests;
    uint32_t numFeatures;
    uint32_t lanesPerRow;
    uint32_t columnStride;
    uint32_t maxHops;
} RtPredictArgs;
UKL_REFLECT_STRUCT(RtPredictArgs, numItems, numForests, numFeatures, lanesPerRow, columnStride, maxHops)

UKL_INLINE uint16_t rt_extract16(ROBUFFER(uint32_t) data, uint16_t numBits, uint32_t entry)
{
    uint32_t bit = (uint32_t)numBits * entry;
    uint32_t word = bit >> 5;
    uint16_t off = (uint16_t)(bit & 31u);
    uint16_t mask = numBits >= 16u ? 0xffffu : (uint16_t)((1u << numBits) - 1u);
    uint32_t lo = data[word] >> off;
    if (off + numBits <= 32u)
        return (uint16_t)(lo & mask);
    uint32_t hi = data[word + 1u] << (32u - off);
    return (uint16_t)((lo | hi) & mask);
}

UKL_INLINE uint16_t rt_pick8(uint16_t f, uint16_t r0, uint16_t r1, uint16_t r2, uint16_t r3,
                             uint16_t r4, uint16_t r5, uint16_t r6, uint16_t r7)
{
    return f == 0u ? r0 : f == 1u ? r1 : f == 2u ? r2 : f == 3u ? r3
         : f == 4u ? r4 : f == 5u ? r5 : f == 6u ? r6 : r7;
}

// Hardware ray-tracing forest prediction (spill-free):
// Uses scalar registers r0..r7 when numFeatures <= 8 (zero thread-local stack array), else loads the 3 active
// subtree features directly from bucketData.
UKL_DEFINE_KERNEL(rt_forest, rt_predict_forest,
                  ARGS,     RtPredictArgs,   args,            ,
                  RTACCEL,  ukl_rt_accel_t,  bvh,             "[1]",
                  ROBUFFER, uint32_t,        bucketData,      "[bucketDataLength]",
                  ROBUFFER, uint32_t,        featureBits,     "[numFeatures]",
                  ROBUFFER, RtSubtreeDesc,   subtrees,        "[numSubtrees]",
                  ROBUFFER, int32_t,         boxTargets,      "[numBoxes]",
                  ROBUFFER, uint32_t,        forestTreeStart, "[numForests + 1]",
                  ROBUFFER, int32_t,         treeRoots,       "[numTrees]",
                  ROBUFFER, float,           treeWeights,     "[numTrees]",
                  ROBUFFER, float,           leafPreds,       "[numLeafPreds]",
                  RWBUFFER, float,           predictionsOut,  "[numItems * 2]",
                  SHARED,   float,           partials,        256,
                  TGID0,    uint32_t,        groupId,         ,
                  LID0,     uint32_t,        tid,             ,
                  LSZ0,     uint32_t,        ntid,            )
{
    uint32_t rowsPerGroup = ntid / args.lanesPerRow;
    uint32_t localRow = tid % rowsPerGroup;
    uint32_t lane = tid / rowsPerGroup;
    uint32_t r = groupId * rowsPerGroup + localRow;
    uint32_t row = r / args.numForests;

    float p0 = 0.0f, p1 = 0.0f;
    if (r < args.numItems) {
        uint32_t nf = args.numFeatures;
        uint32_t stride = args.columnStride;
        bool useReg = nf <= 8u;
        uint16_t r0 = (useReg && 0u < nf) ? rt_extract16(bucketData + 0u * stride, (uint16_t)featureBits[0u], row) : 0u;
        uint16_t r1 = (useReg && 1u < nf) ? rt_extract16(bucketData + 1u * stride, (uint16_t)featureBits[1u], row) : 0u;
        uint16_t r2 = (useReg && 2u < nf) ? rt_extract16(bucketData + 2u * stride, (uint16_t)featureBits[2u], row) : 0u;
        uint16_t r3 = (useReg && 3u < nf) ? rt_extract16(bucketData + 3u * stride, (uint16_t)featureBits[3u], row) : 0u;
        uint16_t r4 = (useReg && 4u < nf) ? rt_extract16(bucketData + 4u * stride, (uint16_t)featureBits[4u], row) : 0u;
        uint16_t r5 = (useReg && 5u < nf) ? rt_extract16(bucketData + 5u * stride, (uint16_t)featureBits[5u], row) : 0u;
        uint16_t r6 = (useReg && 6u < nf) ? rt_extract16(bucketData + 6u * stride, (uint16_t)featureBits[6u], row) : 0u;
        uint16_t r7 = (useReg && 7u < nf) ? rt_extract16(bucketData + 7u * stride, (uint16_t)featureBits[7u], row) : 0u;

        uint32_t forest = r - row * args.numForests;
        uint32_t startTree = forestTreeStart[forest];
        uint32_t endTree = forestTreeStart[forest + 1u];

        for (uint32_t t = startTree + lane; t < endTree; t += args.lanesPerRow) {
            int32_t at = treeRoots[t];
            for (uint32_t hop = 0u; hop < args.maxHops && at >= 0; ++hop) {
                RtSubtreeDesc d = subtrees[at];
                float bx = d.fx == 0xffffu ? 0.0f : (float)(useReg ? rt_pick8(d.fx, r0, r1, r2, r3, r4, r5, r6, r7) : rt_extract16(bucketData + (uint32_t)d.fx * stride, (uint16_t)featureBits[d.fx], row));
                float by = d.fy == 0xffffu ? 0.0f : (float)(useReg ? rt_pick8(d.fy, r0, r1, r2, r3, r4, r5, r6, r7) : rt_extract16(bucketData + (uint32_t)d.fy * stride, (uint16_t)featureBits[d.fy], row));
                float bz = d.fz == 0xffffu ? 0.0f : (float)(useReg ? rt_pick8(d.fz, r0, r1, r2, r3, r4, r5, r6, r7) : rt_extract16(bucketData + (uint32_t)d.fz * stride, (uint16_t)featureBits[d.fz], row));
                float z_local = (bz + 0.5f) * d.inv_bz;
                float rx = d.ox + (bx + 0.5f) * d.inv_bx;
                float ry = d.oy + (by + 0.5f) * d.inv_by;
                float rz = d.oz + z_local;
                float tmax = (1.01f - z_local);
                ukl_rt_hit_t hit = ukl_rt_trace_closest(bvh, rx, ry, rz, 0.0f, 0.0f, 1.0f, 0.0f, tmax);
                if (!hit.hit) {
                    at = 0x7fffffff;
                    break;
                }
                at = boxTargets[hit.prim_id >> 1];
            }
            if (at >= 0) {
                p0 = p1 = NAN;
                break;
            }
            uint32_t leaf = (uint32_t)(-(at + 1));
            float w = treeWeights[t];
            p0 += w * leafPreds[2u * leaf];
            p1 += w * leafPreds[2u * leaf + 1u];
        }
    }

    if (args.lanesPerRow == 1u) {
        if (r < args.numItems) {
            predictionsOut[2u * r] = p0;
            predictionsOut[2u * r + 1u] = p1;
        }
        return;
    }

    partials[2u * tid] = p0;
    partials[2u * tid + 1u] = p1;
    ukl_threadgroup_barrier();

    if (r < args.numItems && lane == 0u) {
        float s0 = 0.0f, s1 = 0.0f;
        for (uint32_t l = 0u; l < args.lanesPerRow; ++l) {
            uint32_t idx = l * rowsPerGroup + localRow;
            s0 += partials[2u * idx];
            s1 += partials[2u * idx + 1u];
        }
        predictionsOut[2u * r] = s0;
        predictionsOut[2u * r + 1u] = s1;
    }
}

// Control baseline: pure compute tree walk with the exact same spill-free scalar register cache and thread layout.
UKL_DEFINE_KERNEL(rt_forest, rt_predict_forest_cached,
                  ARGS,     RtPredictArgs,   args,            ,
                  ROBUFFER, uint32_t,        bucketData,      "[bucketDataLength]",
                  ROBUFFER, uint32_t,        featureBits,     "[numFeatures]",
                  ROBUFFER, PredictNode,     nodes,           "[numNodes]",
                  ROBUFFER, uint32_t,        subsets,         "[numSubsets]",
                  ROBUFFER, uint32_t,        forestTreeStart, "[numForests + 1]",
                  ROBUFFER, int32_t,         treeRoots,       "[numTrees]",
                  ROBUFFER, float,           treeWeights,     "[numTrees]",
                  ROBUFFER, float,           leafPreds,       "[numLeafPreds]",
                  RWBUFFER, float,           predictionsOut,  "[numItems * 2]",
                  SHARED,   float,           partials,        256,
                  TGID0,    uint32_t,        groupId,         ,
                  LID0,     uint32_t,        tid,             ,
                  LSZ0,     uint32_t,        ntid,            )
{
    uint32_t rowsPerGroup = ntid / args.lanesPerRow;
    uint32_t localRow = tid % rowsPerGroup;
    uint32_t lane = tid / rowsPerGroup;
    uint32_t r = groupId * rowsPerGroup + localRow;
    uint32_t row = r / args.numForests;

    float p0 = 0.0f, p1 = 0.0f;
    if (r < args.numItems) {
        uint32_t nf = args.numFeatures;
        uint32_t stride = args.columnStride;
        bool useReg = nf <= 8u;
        uint16_t r0 = (useReg && 0u < nf) ? rt_extract16(bucketData + 0u * stride, (uint16_t)featureBits[0u], row) : 0u;
        uint16_t r1 = (useReg && 1u < nf) ? rt_extract16(bucketData + 1u * stride, (uint16_t)featureBits[1u], row) : 0u;
        uint16_t r2 = (useReg && 2u < nf) ? rt_extract16(bucketData + 2u * stride, (uint16_t)featureBits[2u], row) : 0u;
        uint16_t r3 = (useReg && 3u < nf) ? rt_extract16(bucketData + 3u * stride, (uint16_t)featureBits[3u], row) : 0u;
        uint16_t r4 = (useReg && 4u < nf) ? rt_extract16(bucketData + 4u * stride, (uint16_t)featureBits[4u], row) : 0u;
        uint16_t r5 = (useReg && 5u < nf) ? rt_extract16(bucketData + 5u * stride, (uint16_t)featureBits[5u], row) : 0u;
        uint16_t r6 = (useReg && 6u < nf) ? rt_extract16(bucketData + 6u * stride, (uint16_t)featureBits[6u], row) : 0u;
        uint16_t r7 = (useReg && 7u < nf) ? rt_extract16(bucketData + 7u * stride, (uint16_t)featureBits[7u], row) : 0u;

        uint32_t forest = r - row * args.numForests;
        uint32_t startTree = forestTreeStart[forest];
        uint32_t endTree = forestTreeStart[forest + 1u];

        for (uint32_t t = startTree + lane; t < endTree; t += args.lanesPerRow) {
            int32_t at = treeRoots[t];
            for (uint32_t d = 0u; d < args.maxHops && at >= 0; ++d) {
                PredictNode node = nodes[at];
                uint16_t b = useReg ? rt_pick8(node.feature, r0, r1, r2, r3, r4, r5, r6, r7)
                                    : rt_extract16(bucketData + (uint32_t)node.feature * stride, node.bucketBits, row);
                bool isTrue = node.ordinal == 1u ? (b < node.splitBucket)
                    : node.ordinal == 0u ? (b == node.splitBucket)
                    : (b < 512u && ((subsets[node.splitBucket * 16u + (b >> 5)] >> (b & 31u)) & 1u) != 0u);
                at = isTrue ? node.childTrue : node.childFalse;
            }
            if (at >= 0) {
                p0 = p1 = NAN;
                break;
            }
            uint32_t leaf = (uint32_t)(-(at + 1));
            float w = treeWeights[t];
            p0 += w * leafPreds[2u * leaf];
            p1 += w * leafPreds[2u * leaf + 1u];
        }
    }

    if (args.lanesPerRow == 1u) {
        if (r < args.numItems) {
            predictionsOut[2u * r] = p0;
            predictionsOut[2u * r + 1u] = p1;
        }
        return;
    }

    partials[2u * tid] = p0;
    partials[2u * tid + 1u] = p1;
    ukl_threadgroup_barrier();

    if (r < args.numItems && lane == 0u) {
        float s0 = 0.0f, s1 = 0.0f;
        for (uint32_t l = 0u; l < args.lanesPerRow; ++l) {
            uint32_t idx = l * rowsPerGroup + localRow;
            s0 += partials[2u * idx];
            s1 += partials[2u * idx + 1u];
        }
        predictionsOut[2u * r] = s0;
        predictionsOut[2u * r + 1u] = s1;
    }
}

typedef struct AluStressArgs {
    uint32_t count;
    uint32_t iters;
} AluStressArgs;
UKL_REFLECT_STRUCT(AluStressArgs, count, iters)

// Pure ALU-bound co-workload (registers only, 1 float store at end) to test whether RT traversal
// genuinely leaves FP32/INT32 execution units free for concurrent compute kernels.
UKL_DEFINE_KERNEL(rt_forest, rt_alu_stress,
                  ARGS,     AluStressArgs, args, ,
                  RWBUFFER, float,         out,  "[count]",
                  GID0,     uint32_t,      gid,  )
{
    if (gid >= args.count)
        return;
    float a = (float)(gid & 1023u) * 0.001f + 1.0f;
    float b = (float)((gid >> 10) & 1023u) * 0.001f + 0.5f;
    float c = 0.999991f;
    float d = 1.000007f;
    for (uint32_t i = 0u; i < args.iters; ++i) {
        a = a * c + b;
        b = b * d - a * 0.25f;
        a = a * d + 0.125f;
        b = b * c - 0.0625f;
    }
    out[gid] = a + b;
}

typedef struct FusedArgs {
    uint32_t numItems;
    uint32_t numForests;
    uint32_t numFeatures;
    uint32_t columnStride;
    uint32_t maxHops;
    uint32_t aluIters;
    uint32_t mode; // 1 = forest only (even warps), 2 = ALU only (odd warps), 3 = both simultaneously
    uint32_t pad;
} FusedArgs;
UKL_REFLECT_STRUCT(FusedArgs, numItems, numForests, numFeatures, columnStride, maxHops, aluIters, mode, pad)

// Same-core warp-split test (Metal): even warps execute RT forest traversal, odd warps execute pure FP32 ALU,
// inside the exact same threadgroup on the exact same GPU core.
UKL_DEFINE_KERNEL(rt_forest, rt_fused_warp_split,
                  ARGS,     FusedArgs,     args,            ,
                  RTACCEL,  ukl_rt_accel_t, bvh,            "[1]",
                  ROBUFFER, uint32_t,      bucketData,      "[bucketDataLength]",
                  ROBUFFER, uint32_t,      featureBits,     "[numFeatures]",
                  ROBUFFER, RtSubtreeDesc, subtrees,        "[numSubtrees]",
                  ROBUFFER, int32_t,       boxTargets,      "[numBoxes]",
                  ROBUFFER, uint32_t,      forestTreeStart, "[numForests + 1]",
                  ROBUFFER, int32_t,       treeRoots,       "[numTrees]",
                  ROBUFFER, float,         treeWeights,     "[numTrees]",
                  ROBUFFER, float,         leafPreds,       "[numLeafPreds]",
                  RWBUFFER, float,         predictionsOut,  "[numItems * 2]",
                  RWBUFFER, float,         aluOut,          "[numItems]",
                  GID0,     uint32_t,      gid,             )
{
    uint32_t warp = gid >> 5;
    uint32_t lane = gid & 31u;
    bool isAlu = (warp & 1u) != 0u;
    uint32_t r = ((warp >> 1) << 5) + lane;
    if (r >= args.numItems)
        return;

    if (isAlu) {
        if ((args.mode & 2u) == 0u) return;
        float a = (float)(r & 1023u) * 0.001f + 1.0f;
        float b = (float)((r >> 10) & 1023u) * 0.001f + 0.5f;
        float c = 0.999991f, d = 1.000007f;
        for (uint32_t i = 0u; i < args.aluIters; ++i) {
            a = a * c + b;
            b = b * d - a * 0.25f;
            a = a * d + 0.125f;
            b = b * c - 0.0625f;
        }
        aluOut[r] = a + b;
    } else {
        if ((args.mode & 1u) == 0u) return;
        uint32_t nf = args.numFeatures;
        uint32_t stride = args.columnStride;
        uint32_t row = r / args.numForests;
        uint32_t forest = r - row * args.numForests;
        bool useReg = nf <= 8u;
        uint16_t r0 = (useReg && 0u < nf) ? rt_extract16(bucketData + 0u * stride, (uint16_t)featureBits[0u], row) : 0u;
        uint16_t r1 = (useReg && 1u < nf) ? rt_extract16(bucketData + 1u * stride, (uint16_t)featureBits[1u], row) : 0u;
        uint16_t r2 = (useReg && 2u < nf) ? rt_extract16(bucketData + 2u * stride, (uint16_t)featureBits[2u], row) : 0u;
        uint16_t r3 = (useReg && 3u < nf) ? rt_extract16(bucketData + 3u * stride, (uint16_t)featureBits[3u], row) : 0u;
        uint16_t r4 = (useReg && 4u < nf) ? rt_extract16(bucketData + 4u * stride, (uint16_t)featureBits[4u], row) : 0u;
        uint16_t r5 = (useReg && 5u < nf) ? rt_extract16(bucketData + 5u * stride, (uint16_t)featureBits[5u], row) : 0u;
        uint16_t r6 = (useReg && 6u < nf) ? rt_extract16(bucketData + 6u * stride, (uint16_t)featureBits[6u], row) : 0u;
        uint16_t r7 = (useReg && 7u < nf) ? rt_extract16(bucketData + 7u * stride, (uint16_t)featureBits[7u], row) : 0u;
        uint32_t startTree = forestTreeStart[forest];
        uint32_t endTree = forestTreeStart[forest + 1u];
        float p0 = 0.0f, p1 = 0.0f;
        for (uint32_t t = startTree; t < endTree; ++t) {
            int32_t at = treeRoots[t];
            for (uint32_t hop = 0u; hop < args.maxHops && at >= 0; ++hop) {
                RtSubtreeDesc d = subtrees[at];
                float bx = d.fx == 0xffffu ? 0.0f : (float)(useReg ? rt_pick8(d.fx, r0, r1, r2, r3, r4, r5, r6, r7) : rt_extract16(bucketData + (uint32_t)d.fx * stride, (uint16_t)featureBits[d.fx], row));
                float by = d.fy == 0xffffu ? 0.0f : (float)(useReg ? rt_pick8(d.fy, r0, r1, r2, r3, r4, r5, r6, r7) : rt_extract16(bucketData + (uint32_t)d.fy * stride, (uint16_t)featureBits[d.fy], row));
                float bz = d.fz == 0xffffu ? 0.0f : (float)(useReg ? rt_pick8(d.fz, r0, r1, r2, r3, r4, r5, r6, r7) : rt_extract16(bucketData + (uint32_t)d.fz * stride, (uint16_t)featureBits[d.fz], row));
                float z_local = (bz + 0.5f) * d.inv_bz;
                float rx = d.ox + (bx + 0.5f) * d.inv_bx;
                float ry = d.oy + (by + 0.5f) * d.inv_by;
                float rz = d.oz + z_local;
                ukl_rt_hit_t hit = ukl_rt_trace_closest(bvh, rx, ry, rz, 0.0f, 0.0f, 1.0f, 0.0f, 1.01f - z_local);
                if (!hit.hit) { at = 0x7fffffff; break; }
                at = boxTargets[hit.prim_id >> 1];
            }
            if (at >= 0) { p0 = p1 = NAN; break; }
            uint32_t leaf = (uint32_t)(-(at + 1));
            float w = treeWeights[t];
            p0 += w * leafPreds[2u * leaf];
            p1 += w * leafPreds[2u * leaf + 1u];
        }
        predictionsOut[2u * r] = p0;
        predictionsOut[2u * r + 1u] = p1;
    }
}

// Control: even warps execute pure-compute forest traversal, odd warps execute pure FP32 ALU, in the same core.
UKL_DEFINE_KERNEL(rt_forest, comp_fused_warp_split,
                  ARGS,     FusedArgs,     args,            ,
                  ROBUFFER, uint32_t,      bucketData,      "[bucketDataLength]",
                  ROBUFFER, uint32_t,      featureBits,     "[numFeatures]",
                  ROBUFFER, PredictNode,   nodes,           "[numNodes]",
                  ROBUFFER, uint32_t,      subsets,         "[numSubsets]",
                  ROBUFFER, uint32_t,      forestTreeStart, "[numForests + 1]",
                  ROBUFFER, int32_t,       treeRoots,       "[numTrees]",
                  ROBUFFER, float,         treeWeights,     "[numTrees]",
                  ROBUFFER, float,         leafPreds,       "[numLeafPreds]",
                  RWBUFFER, float,         predictionsOut,  "[numItems * 2]",
                  RWBUFFER, float,         aluOut,          "[numItems]",
                  GID0,     uint32_t,      gid,             )
{
    uint32_t warp = gid >> 5;
    uint32_t lane = gid & 31u;
    bool isAlu = (warp & 1u) != 0u;
    uint32_t r = ((warp >> 1) << 5) + lane;
    if (r >= args.numItems)
        return;

    if (isAlu) {
        if ((args.mode & 2u) == 0u) return;
        float a = (float)(r & 1023u) * 0.001f + 1.0f;
        float b = (float)((r >> 10) & 1023u) * 0.001f + 0.5f;
        float c = 0.999991f, d = 1.000007f;
        for (uint32_t i = 0u; i < args.aluIters; ++i) {
            a = a * c + b;
            b = b * d - a * 0.25f;
            a = a * d + 0.125f;
            b = b * c - 0.0625f;
        }
        aluOut[r] = a + b;
    } else {
        if ((args.mode & 1u) == 0u) return;
        uint32_t nf = args.numFeatures;
        uint32_t stride = args.columnStride;
        uint32_t row = r / args.numForests;
        uint32_t forest = r - row * args.numForests;
        bool useReg = nf <= 8u;
        uint16_t r0 = (useReg && 0u < nf) ? rt_extract16(bucketData + 0u * stride, (uint16_t)featureBits[0u], row) : 0u;
        uint16_t r1 = (useReg && 1u < nf) ? rt_extract16(bucketData + 1u * stride, (uint16_t)featureBits[1u], row) : 0u;
        uint16_t r2 = (useReg && 2u < nf) ? rt_extract16(bucketData + 2u * stride, (uint16_t)featureBits[2u], row) : 0u;
        uint16_t r3 = (useReg && 3u < nf) ? rt_extract16(bucketData + 3u * stride, (uint16_t)featureBits[3u], row) : 0u;
        uint16_t r4 = (useReg && 4u < nf) ? rt_extract16(bucketData + 4u * stride, (uint16_t)featureBits[4u], row) : 0u;
        uint16_t r5 = (useReg && 5u < nf) ? rt_extract16(bucketData + 5u * stride, (uint16_t)featureBits[5u], row) : 0u;
        uint16_t r6 = (useReg && 6u < nf) ? rt_extract16(bucketData + 6u * stride, (uint16_t)featureBits[6u], row) : 0u;
        uint16_t r7 = (useReg && 7u < nf) ? rt_extract16(bucketData + 7u * stride, (uint16_t)featureBits[7u], row) : 0u;
        uint32_t startTree = forestTreeStart[forest];
        uint32_t endTree = forestTreeStart[forest + 1u];
        float p0 = 0.0f, p1 = 0.0f;
        for (uint32_t t = startTree; t < endTree; ++t) {
            int32_t at = treeRoots[t];
            for (uint32_t d = 0u; d < args.maxHops && at >= 0; ++d) {
                PredictNode node = nodes[at];
                uint16_t b = useReg ? rt_pick8(node.feature, r0, r1, r2, r3, r4, r5, r6, r7)
                                    : rt_extract16(bucketData + (uint32_t)node.feature * stride, node.bucketBits, row);
                bool isTrue = node.ordinal == 1u ? (b < node.splitBucket)
                    : node.ordinal == 0u ? (b == node.splitBucket)
                    : (b < 512u && ((subsets[node.splitBucket * 16u + (b >> 5)] >> (b & 31u)) & 1u) != 0u);
                at = isTrue ? node.childTrue : node.childFalse;
            }
            if (at >= 0) { p0 = p1 = NAN; break; }
            uint32_t leaf = (uint32_t)(-(at + 1));
            float w = treeWeights[t];
            p0 += w * leafPreds[2u * leaf];
            p1 += w * leafPreds[2u * leaf + 1u];
        }
        predictionsOut[2u * r] = p0;
        predictionsOut[2u * r + 1u] = p1;
    }
}
"#;

#[cfg(not(target_os = "macos"))]
const RT_FOREST_OPTIX_UKL: &str = r#"
#include <ukl/rt.h>

typedef struct RtSubtreeDesc {
    float ox;
    float oy;
    float oz;
    float inv_bx;
    float inv_by;
    float inv_bz;
    uint16_t fx;
    uint16_t fy;
    uint16_t fz;
    uint16_t pad;
} RtSubtreeDesc;

typedef struct OptixRtParams {
    ukl_rt_accel_t bvh;
    const uint32_t* bucketData;
    const uint32_t* featureBits;
    const RtSubtreeDesc* subtrees;
    const int32_t* boxTargets;
    const uint32_t* forestTreeStart;
    const int32_t* treeRoots;
    const float* treeWeights;
    const float* leafPreds;
    float* predictionsOut;
    uint32_t numItems;
    uint32_t numForests;
    uint32_t numFeatures;
    uint32_t columnStride;
    uint32_t maxHops;
    uint32_t pad;
} OptixRtParams;

extern "C" {
__constant__ OptixRtParams optix_params;
}

UKL_INLINE uint16_t rt_extract16(const uint32_t* data, uint16_t numBits, uint32_t entry)
{
    uint32_t bit = (uint32_t)numBits * entry;
    uint32_t word = bit >> 5;
    uint16_t off = (uint16_t)(bit & 31u);
    uint16_t mask = numBits >= 16u ? 0xffffu : (uint16_t)((1u << numBits) - 1u);
    uint32_t lo = data[word] >> off;
    if (off + numBits <= 32u)
        return (uint16_t)(lo & mask);
    uint32_t hi = data[word + 1u] << (32u - off);
    return (uint16_t)((lo | hi) & mask);
}

UKL_INLINE uint16_t rt_pick8(uint16_t f, uint16_t r0, uint16_t r1, uint16_t r2, uint16_t r3,
                             uint16_t r4, uint16_t r5, uint16_t r6, uint16_t r7)
{
    return f == 0u ? r0 : f == 1u ? r1 : f == 2u ? r2 : f == 3u ? r3
         : f == 4u ? r4 : f == 5u ? r5 : f == 6u ? r6 : r7;
}

extern "C" __global__ void __raygen__rt_predict_forest()
{
    uint32_t r = ukl_optix_launch_index_x();
    if (r >= optix_params.numItems)
        return;

    uint32_t nf = optix_params.numFeatures;
    uint32_t stride = optix_params.columnStride;
    uint32_t row = r / optix_params.numForests;
    uint32_t forest = r - row * optix_params.numForests;
    const uint32_t* bucketData = optix_params.bucketData;
    const uint32_t* featureBits = optix_params.featureBits;

    bool useReg = nf <= 8u;
    uint16_t r0 = (useReg && 0u < nf) ? rt_extract16(bucketData + 0u * stride, (uint16_t)featureBits[0u], row) : 0u;
    uint16_t r1 = (useReg && 1u < nf) ? rt_extract16(bucketData + 1u * stride, (uint16_t)featureBits[1u], row) : 0u;
    uint16_t r2 = (useReg && 2u < nf) ? rt_extract16(bucketData + 2u * stride, (uint16_t)featureBits[2u], row) : 0u;
    uint16_t r3 = (useReg && 3u < nf) ? rt_extract16(bucketData + 3u * stride, (uint16_t)featureBits[3u], row) : 0u;
    uint16_t r4 = (useReg && 4u < nf) ? rt_extract16(bucketData + 4u * stride, (uint16_t)featureBits[4u], row) : 0u;
    uint16_t r5 = (useReg && 5u < nf) ? rt_extract16(bucketData + 5u * stride, (uint16_t)featureBits[5u], row) : 0u;
    uint16_t r6 = (useReg && 6u < nf) ? rt_extract16(bucketData + 6u * stride, (uint16_t)featureBits[6u], row) : 0u;
    uint16_t r7 = (useReg && 7u < nf) ? rt_extract16(bucketData + 7u * stride, (uint16_t)featureBits[7u], row) : 0u;

    uint32_t startTree = optix_params.forestTreeStart[forest];
    uint32_t endTree = optix_params.forestTreeStart[forest + 1u];
    const RtSubtreeDesc* subtrees = optix_params.subtrees;
    const int32_t* boxTargets = optix_params.boxTargets;
    const int32_t* treeRoots = optix_params.treeRoots;
    const float* treeWeights = optix_params.treeWeights;
    const float* leafPreds = optix_params.leafPreds;
    ukl_rt_accel_t bvh = optix_params.bvh;

    float p0 = 0.0f, p1 = 0.0f;
    for (uint32_t t = startTree; t < endTree; ++t) {
        int32_t at = treeRoots[t];
        for (uint32_t hop = 0u; hop < optix_params.maxHops && at >= 0; ++hop) {
            RtSubtreeDesc d = subtrees[at];
            float bx = d.fx == 0xffffu ? 0.0f : (float)(useReg ? rt_pick8(d.fx, r0, r1, r2, r3, r4, r5, r6, r7) : rt_extract16(bucketData + (uint32_t)d.fx * stride, (uint16_t)featureBits[d.fx], row));
            float by = d.fy == 0xffffu ? 0.0f : (float)(useReg ? rt_pick8(d.fy, r0, r1, r2, r3, r4, r5, r6, r7) : rt_extract16(bucketData + (uint32_t)d.fy * stride, (uint16_t)featureBits[d.fy], row));
            float bz = d.fz == 0xffffu ? 0.0f : (float)(useReg ? rt_pick8(d.fz, r0, r1, r2, r3, r4, r5, r6, r7) : rt_extract16(bucketData + (uint32_t)d.fz * stride, (uint16_t)featureBits[d.fz], row));
            float z_local = (bz + 0.5f) * d.inv_bz;
            float rx = d.ox + (bx + 0.5f) * d.inv_bx;
            float ry = d.oy + (by + 0.5f) * d.inv_by;
            float rz = d.oz + z_local;
            float tmax = (1.01f - z_local);
            ukl_rt_hit_t hit = ukl_rt_trace_closest(bvh, rx, ry, rz, 0.0f, 0.0f, 1.0f, 0.0f, tmax);
            if (!hit.hit) {
                at = 0x7fffffff;
                break;
            }
            at = boxTargets[hit.prim_id >> 1];
        }
        if (at >= 0) {
            p0 = p1 = NAN;
            break;
        }
        uint32_t leaf = (uint32_t)(-(at + 1));
        float w = treeWeights[t];
        p0 += w * leafPreds[2u * leaf];
        p1 += w * leafPreds[2u * leaf + 1u];
    }
    optix_params.predictionsOut[2u * r] = p0;
    optix_params.predictionsOut[2u * r + 1u] = p1;
}
"#;

#[cfg(not(target_os = "macos"))]
fn optix_pipeline(device: &crate::device::Device) -> Result<std::sync::Arc<rerail_gpu::optix_rt::OptixPipelineHandle>, String> {
    static PIPE: std::sync::OnceLock<Result<std::sync::Arc<rerail_gpu::optix_rt::OptixPipelineHandle>, String>> = std::sync::OnceLock::new();
    PIPE.get_or_init(|| {
        let cuda = device.cuda().ok_or("OptiX requires a CUDA device")?;
        let pre = rerail_gpu::kernels::preprocess_with("rt_forest_optix.uglykl", RT_FOREST_OPTIX_UKL, &[("UKL_OPTIX", "1")])?;
        rerail_gpu::optix_rt::OptixPipelineHandle::compile_from_source(
            cuda,
            &pre,
            "rt_forest_optix.cu",
            "__raygen__rt_predict_forest",
            "optix_params",
        )
    })
    .clone()
}

#[repr(C)]
#[derive(Clone, Copy)]
struct RtPredictArgs {
    num_items: u32,
    num_forests: u32,
    num_features: u32,
    lanes_per_row: u32,
    column_stride: u32,
    max_hops: u32,
}
crate::memory_region::pod_struct!(RtPredictArgs { num_items, num_forests, num_features, lanes_per_row, column_stride, max_hops });

#[repr(C)]
#[derive(Clone, Copy)]
struct AluStressArgs {
    count: u32,
    iters: u32,
}
crate::memory_region::pod_struct!(AluStressArgs { count, iters });

#[repr(C)]
#[derive(Clone, Copy)]
struct FusedArgs {
    num_items: u32,
    num_forests: u32,
    num_features: u32,
    column_stride: u32,
    max_hops: u32,
    alu_iters: u32,
    mode: u32,
    pad: u32,
}
crate::memory_region::pod_struct!(FusedArgs { num_items, num_forests, num_features, column_stride, max_hops, alu_iters, mode, pad });

/// Resident RT-accelerated forest on the GPU, plus the flat buffers for the register-cached compute control.
pub struct RtDeviceForest {
    pub stats: RtStats,
    accel: AccelerationStructure,
    feature_bits: Buffer,
    subtrees: Buffer,
    box_targets: Buffer,
    forest_tree_start: Buffer,
    rt_tree_roots: Buffer,
    tree_weights: Buffer,
    leaf_preds: Buffer,
    // Control baseline buffers:
    nodes: Buffer,
    subsets: Buffer,
    flat_tree_roots: Buffer,
    num_forests: u32,
    max_trees: u32,
    max_depth: u32,
    num_features: usize,
    expected_bits: Vec<u32>,
    scratch: std::sync::Mutex<RtScratch>,
}

#[derive(Default)]
struct RtScratch {
    data: Option<(Buffer, usize)>,
    out: Option<(Buffer, usize)>,
    queue: Option<ComputeQueue>,
}

fn kept<T>(device: &crate::device::DeviceRef, slot: &mut Option<(Buffer, usize)>, n: usize) -> Buffer {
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

fn rt_lanes_per_row(num_items: usize, max_trees: usize) -> u32 {
    const GROUP: usize = 128;
    let want = (65536 / num_items.max(1)).clamp(1, GROUP).min(max_trees.max(1).next_power_of_two());
    1 << (usize::BITS - 1 - want.leading_zeros())
}

impl RtDeviceForest {
    /// Compiles `flats` to 3D subtree triangles, builds the GPU BLAS (optionally compacted), and uploads metadata.
    pub fn new_many(flats: &[&FlatForest], compact: bool) -> Result<Self, String> {
        let shared = crate::gpu::shared::get().ok_or("no GPU device")?;
        let mut geom = RtForestGeometry::compile(flats)?;
        let (all, _) = combine_flats(flats)?;
        let (accel, build_s) = AccelerationStructure::build_triangles(
            &shared.device,
            &shared.queue,
            &geom.vertices,
            Some(&geom.indices),
            compact,
        )?;
        geom.stats.blas_bytes = accel.size_bytes();
        geom.stats.blas_build_ms = build_s * 1e3;

        let dev = &shared.device;
        let one_st = [RtSubtreeDesc::default()];
        let one_node = [PredictNode::default()];
        let max_trees = geom.forest_tree_start.windows(2).map(|w| w[1] - w[0]).max().unwrap_or(0);
        Ok(RtDeviceForest {
            stats: geom.stats,
            accel,
            feature_bits: transfer_to_device_immutable(dev, &geom.feature_bits),
            subtrees: transfer_to_device_immutable(dev, if geom.subtrees.is_empty() { &one_st[..] } else { &geom.subtrees }),
            box_targets: transfer_to_device_immutable(dev, if geom.box_targets.is_empty() { &[0i32][..] } else { &geom.box_targets }),
            forest_tree_start: transfer_to_device_immutable(dev, &geom.forest_tree_start),
            rt_tree_roots: transfer_to_device_immutable(dev, &geom.tree_roots),
            tree_weights: transfer_to_device_immutable(dev, &geom.tree_weights),
            leaf_preds: transfer_to_device_immutable(dev, &geom.leaf_preds),
            nodes: transfer_to_device_immutable(dev, if all.nodes.is_empty() { &one_node[..] } else { &all.nodes }),
            subsets: transfer_to_device_immutable(dev, if all.subsets.is_empty() { &[0u32; 16][..] } else { &all.subsets }),
            flat_tree_roots: transfer_to_device_immutable(dev, &all.roots),
            num_forests: geom.num_forests,
            max_trees,
            max_depth: all.max_depth,
            num_features: geom.num_features,
            expected_bits: geom.feature_bits,
            scratch: Default::default(),
        })
    }

    fn upload_rows(&self, scratch: &mut RtScratch, rows: &RowBuckets) -> Result<(Buffer, usize), String> {
        if rows.columns.len() != self.num_features {
            return Err(format!("{} columns for a forest over {}", rows.columns.len(), self.num_features));
        }
        if let Some(i) = (0..self.num_features).find(|&i| rows.columns[i].entry_bits as u32 != self.expected_bits[i]) {
            return Err(format!("column {i} has {}-bit buckets, forest expects {}", rows.columns[i].entry_bits, self.expected_bits[i]));
        }
        let shared = crate::gpu::shared::get().ok_or("no GPU device")?;
        let stride = rows.columns.iter().map(|c| c.storage.data().len()).max().unwrap_or(0) + 1;
        let words = stride * rows.columns.len() + 1;
        let d_data = kept::<u32>(&shared.device, &mut scratch.data, words);
        let data = unsafe { std::slice::from_raw_parts_mut(d_data.contents().cast::<u32>(), words) };
        for (i, c) in rows.columns.iter().enumerate() {
            data[i * stride..i * stride + c.storage.data().len()].copy_from_slice(c.storage.data());
        }
        Ok((d_data, stride))
    }

    /// Predicts `rows` using the hardware ray-tracing UKL kernel, returning `(predictions, gpu_seconds)`.
    pub fn predict_rt_timed(&self, rows: &RowBuckets) -> Result<(Vec<[f32; 2]>, f64), String> {
        if rows.num_rows == 0 {
            return Ok((Vec::new(), 0.0));
        }
        let shared = crate::gpu::shared::get().ok_or("no GPU device")?;
        let mut scratch = self.scratch.lock().map_err(|_| "rt scratch poisoned")?;
        let (d_data, stride) = self.upload_rows(&mut scratch, rows)?;
        let items = rows.num_rows * self.num_forests as usize;
        let d_out = kept::<f32>(&shared.device, &mut scratch.out, items * 2);

        #[cfg(not(target_os = "macos"))]
        let gpu_s = {
            let pipe = optix_pipeline(&shared.device)?;
            let mut pack = rerail_gpu::optix_rt::OptixParamPack::default();
            pack.push_accel(&self.accel)?
                .push_buffer(&d_data)?
                .push_buffer(&self.feature_bits)?
                .push_buffer(&self.subtrees)?
                .push_buffer(&self.box_targets)?
                .push_buffer(&self.forest_tree_start)?
                .push_buffer(&self.rt_tree_roots)?
                .push_buffer(&self.tree_weights)?
                .push_buffer(&self.leaf_preds)?
                .push_buffer(&d_out)?
                .push_u32(items as u32)
                .push_u32(self.num_forests)
                .push_u32(self.num_features as u32)
                .push_u32(stride as u32)
                .push_u32(self.stats.max_portals + 2)
                .push_u32(0);
            pipe.launch_timed(pack.finish(), items as u32, 1, 1)?
        };

        #[cfg(target_os = "macos")]
        let gpu_s = {
            let prog = rerail_gpu::kernels::program("rt_forest.uglykl", RT_FOREST_UKL)?;
            let func = prog.function("rt_predict_forest")?;
            let lanes = rt_lanes_per_row(items, self.max_trees as usize);
            let group_threads = 128u64;
            let rows_per_group = group_threads / lanes as u64;
            let groups = (items as u64).div_ceil(rows_per_group);
            let queue = scratch.queue.get_or_insert_with(|| ComputeQueue::new(&shared.queue));
            let args = RtPredictArgs {
                num_items: items as u32,
                num_forests: self.num_forests,
                num_features: self.num_features as u32,
                lanes_per_row: lanes,
                column_stride: stride as u32,
                max_hops: self.stats.max_portals + 2,
            };
            rerail_gpu::kernels::launch(queue, func)
                .value("args", &args)
                .accel("bvh", &self.accel)
                .buffer("bucketData", &d_data)
                .buffer("featureBits", &self.feature_bits)
                .buffer("subtrees", &self.subtrees)
                .buffer("boxTargets", &self.box_targets)
                .buffer("forestTreeStart", &self.forest_tree_start)
                .buffer("treeRoots", &self.rt_tree_roots)
                .buffer("treeWeights", &self.tree_weights)
                .buffer("leafPreds", &self.leaf_preds)
                .buffer("predictionsOut", &d_out)
                .run(&[groups], &[group_threads])?;
            let event = queue.flush();
            event.await_()?;
            event.gpu_seconds()
        };

        let out = unsafe { std::slice::from_raw_parts(d_out.contents().cast::<[f32; 2]>(), items) };
        if out.iter().any(|v| v[0].is_nan()) {
            return Err("an RT walk missed or did not reach a leaf".into());
        }
        Ok((out.to_vec(), gpu_s))
    }

    /// Predicts `rows` using the register-cached pure-compute control kernel, returning `(predictions, gpu_seconds)`.
    pub fn predict_cached_compute_timed(&self, rows: &RowBuckets) -> Result<(Vec<[f32; 2]>, f64), String> {
        if rows.num_rows == 0 {
            return Ok((Vec::new(), 0.0));
        }
        let shared = crate::gpu::shared::get().ok_or("no GPU device")?;
        let prog = rerail_gpu::kernels::program("rt_forest.uglykl", RT_FOREST_UKL)?;
        let func = prog.function("rt_predict_forest_cached")?;
        let mut scratch = self.scratch.lock().map_err(|_| "rt scratch poisoned")?;
        let (d_data, stride) = self.upload_rows(&mut scratch, rows)?;
        let items = rows.num_rows * self.num_forests as usize;
        let lanes = rt_lanes_per_row(items, self.max_trees as usize);
        let group_threads = 128u64;
        let rows_per_group = group_threads / lanes as u64;
        let groups = (items as u64).div_ceil(rows_per_group);
        let d_out = kept::<f32>(&shared.device, &mut scratch.out, items * 2);
        let queue = scratch.queue.get_or_insert_with(|| ComputeQueue::new(&shared.queue));
        let args = RtPredictArgs {
            num_items: items as u32,
            num_forests: self.num_forests,
            num_features: self.num_features as u32,
            lanes_per_row: lanes,
            column_stride: stride as u32,
            max_hops: self.max_depth + 2,
        };
        rerail_gpu::kernels::launch(queue, func)
            .value("args", &args)
            .buffer("bucketData", &d_data)
            .buffer("featureBits", &self.feature_bits)
            .buffer("nodes", &self.nodes)
            .buffer("subsets", &self.subsets)
            .buffer("forestTreeStart", &self.forest_tree_start)
            .buffer("treeRoots", &self.flat_tree_roots)
            .buffer("treeWeights", &self.tree_weights)
            .buffer("leafPreds", &self.leaf_preds)
            .buffer("predictionsOut", &d_out)
            .run(&[groups], &[group_threads])?;
        let event = queue.flush();
        event.await_()?;
        let out = unsafe { std::slice::from_raw_parts(d_out.contents().cast::<[f32; 2]>(), items) };
        if out.iter().any(|v| v[0].is_nan()) {
            return Err("a cached compute walk did not reach a leaf".into());
        }
        Ok((out.to_vec(), event.gpu_seconds()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bucket::CellValue;
    use crate::cost_model::{CostConfig, CostModel, CostSample, FEATURES};
    use crate::dataset_feature_space::{DatasetFeatureSpace, FeatureType};
    use crate::randomforest_predict::DeviceForest;
    use crate::randomforest_procedure::{train_forest, train_regression_flat, training_data, RandomForestProcedureConfig};
    use std::sync::Arc;

    fn cost_samples(n: usize) -> Vec<CostSample> {
        let lanes = ["cpu", "gpu", "sme"];
        let forms = ["closure", "histogram", "bit product", "count table"];
        (0..n)
            .map(|i| {
                let (l, f) = (i % 3, (i / 3) % 4);
                let units = 10f64.powi((i % 7) as i32 + 2) * (1.0 + ((i * 31) % 97) as f64 * 0.01);
                let rate = [5e-10, 2e-11, 8e-11][l] * (1.0 + f as f64);
                let noise = 1.0 + ((i * 7919) % 13) as f64 * 0.01;
                let wall = (2e-5 + rate * units) * noise;
                CostSample {
                    lane: lanes[l].into(),
                    forms: forms[f].into(),
                    launches: 1 + (i % 3) as u32,
                    units,
                    cold: i % 29 == 0,
                    ok: true,
                    load: 1.0 + (i % 17) as f64 * 0.15,
                    threads: 18,
                    wall,
                    cpu: wall * if l == 0 { 1.0 } else { 0.3 },
                }
            })
            .collect()
    }

    fn cost_cells(samples: &[CostSample]) -> Vec<Vec<CellValue>> {
        let mut c = vec![Vec::with_capacity(samples.len()); FEATURES.len()];
        for s in samples {
            c[0].push(CellValue::String(s.lane.clone()));
            c[1].push(CellValue::String(s.forms.clone()));
            c[2].push(CellValue::Integer(s.launches as i64));
            c[3].push(CellValue::Float(s.units));
            c[4].push(CellValue::Integer(s.cold as i64));
            c[5].push(CellValue::Float(s.load));
            c[6].push(CellValue::Integer(s.threads as i64));
        }
        c
    }

    fn assert_close(a: &[[f32; 2]], b: &[[f32; 2]], what: &str) {
        assert_eq!(a.len(), b.len(), "{what}: length mismatch");
        for (i, (x, y)) in a.iter().zip(b).enumerate() {
            assert!(
                (x[0] - y[0]).abs() < 1e-4 && (x[1] - y[1]).abs() < 1e-4,
                "{what} item {i}: {x:?} vs {y:?}"
            );
        }
    }

    /// Exact parity check: RT prediction matches both the host walk and `predictForestKernel` on
    /// `CostModel` (7 features, 2 forests) and on a CART categorical-subset forest (`ordinal == 2`).
    #[test]
    fn rt_forest_matches_compute_and_host_exactly() {
        let Some(shared) = crate::gpu::shared::get() else { return };
        if !AccelerationStructure::supported(&shared.device) {
            eprintln!("no RT support on {}: skipped", crate::device::backend());
            return;
        }
        // 1) CostModel (2 regression forests, ordinal + equality splits).
        let train = cost_samples(4000);
        let cfg = CostConfig {
            forest: RandomForestProcedureConfig { feature_vector_samplings: 20, ..CostConfig::default().forest },
            ..Default::default()
        };
        let model = CostModel::train(&train, &cfg).unwrap();
        let named: Vec<(String, Vec<CellValue>)> = FEATURES.iter().map(|n| n.to_string()).zip(cost_cells(&train)).collect();
        let fs = Arc::new(DatasetFeatureSpace::from_columns(&named, FeatureType::Real).unwrap());
        let test_samples = cost_samples(512);
        let rows = RowBuckets::from_values(&fs, &cost_cells(&test_samples)).unwrap();

        let geom = RtForestGeometry::compile(&[&model.wall, &model.cpu]).unwrap();
        let (avg_rays, max_rays) = geom.measure_rays(&rows);
        eprintln!("CostModel parity geom: {:?}, avg_rays={avg_rays:.3}, max_rays={max_rays}", geom.stats);

        let rt = RtDeviceForest::new_many(&[&model.wall, &model.cpu], true).unwrap();
        let compute = DeviceForest::new_many(&[&model.wall, &model.cpu]).unwrap();
        let (p_comp, _) = compute.predict_timed(&rows).unwrap();
        let (p_cached, _) = rt.predict_cached_compute_timed(&rows).unwrap();
        let (p_rt, _) = rt.predict_rt_timed(&rows).unwrap();
        assert_close(&p_rt, &p_comp, "CostModel RT vs compute");
        assert_close(&p_cached, &p_comp, "CostModel cached vs compute");

        // 2) Classification forest with CART categorical subsets (`ordinal == 2`).
        let mut cols = vec![Vec::new(); 4];
        let mut labels = Vec::new();
        let cats = ["alpha", "beta", "gamma", "delta", "eps", "zeta"];
        for i in 0..2000usize {
            let a = ((i * 73) % 1000) as f64 / 10.0;
            let b = cats[(i * 19) % cats.len()].to_owned();
            let c = ((i * 37) % 50) as f64;
            let d = (i % 5) as i64;
            let lbl = ((a > 45.0) ^ (b == "beta" || b == "eps") ^ (c > 25.0)) as u8 as f32;
            cols[0].push(CellValue::Float(a));
            cols[1].push(CellValue::String(b));
            cols[2].push(CellValue::Float(c));
            cols[3].push(CellValue::Integer(d));
            labels.push(lbl);
        }
        let named2: Vec<(String, Vec<CellValue>)> = cols.iter().enumerate().map(|(i, c)| (format!("f{i}"), c.clone())).collect();
        let fs2 = Arc::new(DatasetFeatureSpace::from_columns(&named2, FeatureType::Boolean).unwrap());
        let td = training_data(fs2.clone(), &labels, None, None).unwrap();
        let cfg2 = RandomForestProcedureConfig {
            feature_vector_samplings: 10,
            feature_samplings: 1,
            feature_sampling_prop: 1.0,
            max_depth: 10,
            categorical_subsets: true,
            ..Default::default()
        };
        let f2 = train_forest(&td, &cfg2).unwrap();
        let flat2 = FlatForest::new(&f2).unwrap();
        assert!(!flat2.subsets.is_empty(), "expected subset splits");
        let rows2 = RowBuckets::from_values(&fs2, &cols).unwrap();
        let rt2 = RtDeviceForest::new_many(&[&flat2], true).unwrap();
        let comp2 = DeviceForest::new(&flat2).unwrap();
        let (p_comp2, _) = comp2.predict_timed(&rows2).unwrap();
        let (p_rt2, _) = rt2.predict_rt_timed(&rows2).unwrap();
        assert_close(&p_rt2, &p_comp2, "CART subset RT vs compute");
    }

    fn bench_one(label: &str, flats: &[&FlatForest], fs: &DatasetFeatureSpace, base_cols: &[Vec<CellValue>], batches: &[usize]) {
        let geom = RtForestGeometry::compile(flats).unwrap();
        let sample_rows = RowBuckets::from_values(fs, &base_cols.iter().map(|c| c[..c.len().min(256)].to_vec()).collect::<Vec<_>>()).unwrap();
        let (avg_rays, max_rays) = geom.measure_rays(&sample_rows);

        let rt = RtDeviceForest::new_many(flats, true).unwrap();
        let compute = DeviceForest::new_many(flats).unwrap();
        eprintln!(
            "\n=== {label} ===\n  trees={} nodes={} leaves={} max_depth={} | subtrees={} boxes={} tris={} avg_rays={avg_rays:.2} max_rays={max_rays}\n  host_compile={:.2} ms  blas_build={:.2} ms  blas_size={:.1} KB",
            rt.stats.num_trees,
            rt.stats.num_nodes,
            rt.stats.num_leaves,
            rt.stats.max_depth,
            rt.stats.num_subtrees,
            rt.stats.num_boxes,
            rt.stats.num_triangles,
            rt.stats.compile_host_ms,
            rt.stats.blas_build_ms,
            rt.stats.blas_bytes as f64 / 1024.0,
        );
        eprintln!("  {:>7} | {:>12} {:>12} {:>12} | {:>9} {:>9}", "batch", "ukl_gpu_us", "cache_gpu_us", "rt_gpu_us", "rt/ukl", "rt/cache");
        for &b in batches {
            let cols: Vec<Vec<CellValue>> = base_cols.iter().map(|c| (0..b).map(|i| c[i % c.len()].clone()).collect()).collect();
            let rows = RowBuckets::from_values(fs, &cols).unwrap();
            // Warmup + parity check once per batch.
            let (p0, _) = compute.predict_timed(&rows).unwrap();
            let (p1, _) = rt.predict_cached_compute_timed(&rows).unwrap();
            let (p2, _) = rt.predict_rt_timed(&rows).unwrap();
            assert_close(&p2, &p0, &format!("{label} b={b} rt"));
            assert_close(&p1, &p0, &format!("{label} b={b} cached"));

            let reps = if b <= 4096 { 20 } else if b <= 65536 { 10 } else { 5 };
            let mut g_ukl = 0.0;
            let mut g_cache = 0.0;
            let mut g_rt = 0.0;
            for _ in 0..reps {
                g_ukl += compute.predict_timed(&rows).unwrap().1;
                g_cache += rt.predict_cached_compute_timed(&rows).unwrap().1;
                g_rt += rt.predict_rt_timed(&rows).unwrap().1;
            }
            let (u, c, r) = (g_ukl / reps as f64 * 1e6, g_cache / reps as f64 * 1e6, g_rt / reps as f64 * 1e6);
            eprintln!("  {:>7} | {:>10.1} us {:>10.1} us {:>10.1} us | {:>8.2}x {:>8.2}x", b, u, c, r, u / r, c / r);
        }
    }

    /// Head-to-head benchmark of hardware RT vs current `predictForestKernel` vs register-cached compute
    /// across three regimes:
    /// 1) 3-feature deep forest (100 trees, depth 20 -> 1.00 ray/tree theoretical RT ceiling);
    /// 2) CostModel (7 features, 200 trees, depth 20 -> actual production cost classifier);
    /// 3) 16-feature deep forest (100 trees, depth 20 -> JoinModel-like higher-dimensional workload).
    #[test]
    #[ignore = "benchmark: run with --ignored --nocapture"]
    fn bench_rt_vs_compute_forests() {
        let Some(shared) = crate::gpu::shared::get() else { return };
        if !AccelerationStructure::supported(&shared.device) {
            eprintln!("no RT support on {}: skipped", crate::device::backend());
            return;
        }
        eprintln!("Device: {} ({})", shared.device.name(), crate::device::backend());
        let batches = [256usize, 1024, 4096, 16384, 65536, 262144];

        // Regime 1: 3 continuous features, 100 trees, depth 20 (exact 1.00 ray/tree ceiling).
        {
            let n = 12000usize;
            let mut cols: Vec<Vec<CellValue>> = (0..3).map(|_| Vec::with_capacity(n)).collect();
            let mut targets = Vec::with_capacity(n);
            for i in 0..n {
                let x = ((i * 7919) % 10000) as f64 / 10000.0;
                let y = ((i * 104729) % 10000) as f64 / 10000.0;
                let z = ((i * 15485863) % 10000) as f64 / 10000.0;
                let t = (x * 3.0 + (y * std::f64::consts::TAU).sin() + z * z * 2.0) as f32;
                cols[0].push(CellValue::Float(x));
                cols[1].push(CellValue::Float(y));
                cols[2].push(CellValue::Float(z));
                targets.push(t);
            }
            let named: Vec<(String, Vec<CellValue>)> = ["x", "y", "z"].iter().map(|s| s.to_string()).zip(cols.clone()).collect();
            let fs = Arc::new(DatasetFeatureSpace::from_columns(&named, FeatureType::Real).unwrap());
            let (flat, _) = train_regression_flat(fs.clone(), &targets, None, None, &CostConfig::default().forest).unwrap();
            bench_one("Regime 1a: 3-feature deep forest (100 trees, random rows)", &[&flat], &fs, &cols, &batches);

            // Same forest, spatially coherent (sorted by x,y,z) query rows: measures RT ray-coherence ceiling.
            let mut order: Vec<usize> = (0..n).collect();
            order.sort_by(|&a, &b| {
                cols[0][a].to_double().total_cmp(&cols[0][b].to_double())
                    .then_with(|| cols[1][a].to_double().total_cmp(&cols[1][b].to_double()))
            });
            let sorted_cols: Vec<Vec<CellValue>> = cols.iter().map(|c| order.iter().map(|&i| c[i].clone()).collect()).collect();
            bench_one("Regime 1b: 3-feature deep forest (100 trees, COHERENT sorted rows)", &[&flat], &fs, &sorted_cols, &batches);

            // Regime 1c: deeper trees (min_leaf=1 -> ~3000 leaves/tree, avg depth ~12-16, ~300K nodes).
            let deep_cfg = RandomForestProcedureConfig { min_leaf_examples: 1, max_depth: 20, ..CostConfig::default().forest };
            let (flat_deep, _) = train_regression_flat(fs.clone(), &targets, None, None, &deep_cfg).unwrap();
            bench_one("Regime 1c: 3-feature VERY deep forest (min_leaf=1, random rows)", &[&flat_deep], &fs, &cols, &batches);
            bench_one("Regime 1d: 3-feature VERY deep forest (min_leaf=1, COHERENT rows)", &[&flat_deep], &fs, &sorted_cols, &batches);
        }

        // Regime 2: CostModel (7 features, 2 forests x 100 trees = 200 trees, depth 20).
        {
            let train = cost_samples(12000);
            let model = CostModel::train(&train, &CostConfig::default()).unwrap();
            let base_cols = cost_cells(&train);
            let named: Vec<(String, Vec<CellValue>)> = FEATURES.iter().map(|n| n.to_string()).zip(base_cols.clone()).collect();
            let fs = Arc::new(DatasetFeatureSpace::from_columns(&named, FeatureType::Real).unwrap());
            bench_one("Regime 2: CostModel (7 features, 200 trees, depth 20)", &[&model.wall, &model.cpu], &fs, &base_cols, &batches);
        }

        // Regime 3: 16 features (JoinModel-like), 100 trees, depth 20.
        {
            let n = 12000usize;
            let nf = 16usize;
            let mut cols: Vec<Vec<CellValue>> = (0..nf).map(|_| Vec::with_capacity(n)).collect();
            let mut targets = Vec::with_capacity(n);
            for i in 0..n {
                let mut sum = 0.0f64;
                for (f, col) in cols.iter_mut().enumerate() {
                    let h = ((i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (f as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9)) >> 40;
                    let v = (h % 1000) as f64 / 1000.0;
                    col.push(CellValue::Float(v));
                    sum += v * (1.0 / (f as f64 + 1.0));
                }
                targets.push(sum as f32);
            }
            let named: Vec<(String, Vec<CellValue>)> = (0..nf).map(|f| format!("f{f}")).zip(cols.clone()).collect();
            let fs = Arc::new(DatasetFeatureSpace::from_columns(&named, FeatureType::Real).unwrap());
            let (flat, _) = train_regression_flat(fs.clone(), &targets, None, None, &CostConfig::default().forest).unwrap();
            bench_one("Regime 3: 16-feature deep forest (100 trees, depth 20)", &[&flat], &fs, &cols, &batches);
        }
    }

    /// Slices trees `range` out of a `FlatForest` (reusing its nodes/leaves/subsets unchanged).
    fn slice_trees(f: &FlatForest, range: std::ops::Range<usize>) -> FlatForest {
        FlatForest {
            nodes: f.nodes.clone(),
            roots: f.roots[range.clone()].to_vec(),
            weights: f.weights[range].to_vec(),
            leaf_preds: f.leaf_preds.clone(),
            subsets: f.subsets.clone(),
            max_depth: f.max_depth,
            num_features: f.num_features,
            feature_bits: f.feature_bits.clone(),
        }
    }

    /// Hypothesis B: test whether running RT cores and compute ALUs CONCURRENTLY (`set_concurrent(true)`)
    /// on disjoint subsets of a forest's trees yields net aggregate throughput above 100% compute.
    #[test]
    #[ignore = "benchmark: run with --ignored --nocapture"]
    fn bench_concurrent_rt_plus_compute() {
        let Some(shared) = crate::gpu::shared::get() else { return };
        if !AccelerationStructure::supported(&shared.device) {
            return;
        }
        eprintln!("Device: {} ({}) — Concurrent Compute + RT split test", shared.device.name(), crate::device::backend());
        let batch = 262144usize;
        let reps = 8usize;

        // Build both a 3-feature forest (100 trees) and CostModel (2x100 trees).
        let n = 12000usize;
        let mut cols3: Vec<Vec<CellValue>> = (0..3).map(|_| Vec::with_capacity(n)).collect();
        let mut targets3 = Vec::with_capacity(n);
        for i in 0..n {
            let x = ((i * 7919) % 10000) as f64 / 10000.0;
            let y = ((i * 104729) % 10000) as f64 / 10000.0;
            let z = ((i * 15485863) % 10000) as f64 / 10000.0;
            cols3[0].push(CellValue::Float(x));
            cols3[1].push(CellValue::Float(y));
            cols3[2].push(CellValue::Float(z));
            targets3.push((x * 3.0 + (y * std::f64::consts::TAU).sin() + z * z * 2.0) as f32);
        }
        let named3: Vec<(String, Vec<CellValue>)> = ["x", "y", "z"].iter().map(|s| s.to_string()).zip(cols3.clone()).collect();
        let fs3 = Arc::new(DatasetFeatureSpace::from_columns(&named3, FeatureType::Real).unwrap());
        let (flat3, _) = train_regression_flat(fs3.clone(), &targets3, None, None, &CostConfig::default().forest).unwrap();
        let q3: Vec<Vec<CellValue>> = cols3.iter().map(|c| (0..batch).map(|i| c[i % c.len()].clone()).collect()).collect();
        let rows3 = RowBuckets::from_values(&fs3, &q3).unwrap();

        let prog = rerail_gpu::kernels::program("rt_forest.uglykl", RT_FOREST_UKL).unwrap();
        let fn_rt = prog.function("rt_predict_forest").unwrap();
        let fn_comp = prog.function("rt_predict_forest_cached").unwrap();

        let run_split = |label: &str, flat: &FlatForest, rows: &RowBuckets| {
            eprintln!("\n=== {label} (batch={batch}) ===");
            let ntrees = flat.roots.len();
            let stride = rows.columns.iter().map(|c| c.storage.data().len()).max().unwrap_or(0) + 1;
            let words = stride * rows.columns.len() + 1;
            let d_data = alloc_uninitialized_array_sync::<u32>(&shared.device, words);
            let data = unsafe { std::slice::from_raw_parts_mut(d_data.contents().cast::<u32>(), words) };
            for (i, c) in rows.columns.iter().enumerate() {
                data[i * stride..i * stride + c.storage.data().len()].copy_from_slice(c.storage.data());
            }
            let d_out_c = alloc_uninitialized_array_sync::<f32>(&shared.device, batch * 2);
            let d_out_r = alloc_uninitialized_array_sync::<f32>(&shared.device, batch * 2);

            let mut base_us = 0.0f64;
            for pct_rt in [0usize, 20, 30, 40, 50, 100] {
                let n_rt = ntrees * pct_rt / 100;
                let n_c = ntrees - n_rt;
                let comp_f = (n_c > 0).then(|| RtDeviceForest::new_many(&[&slice_trees(flat, 0..n_c)], true).unwrap());
                let rt_f = (n_rt > 0).then(|| RtDeviceForest::new_many(&[&slice_trees(flat, n_c..ntrees)], true).unwrap());
                let mut q = ComputeQueue::new(&shared.queue);
                q.set_concurrent(true);

                // Warmup + timed reps.
                let mut total_s = 0.0f64;
                for rep in 0..=reps {
                    if let Some(ref cf) = comp_f {
                        let args = RtPredictArgs { num_items: batch as u32, num_forests: 1, num_features: cf.num_features as u32, lanes_per_row: 1, column_stride: stride as u32, max_hops: cf.max_depth + 2 };
                        rerail_gpu::kernels::launch(&q, fn_comp)
                            .value("args", &args)
                            .buffer("bucketData", &d_data)
                            .buffer("featureBits", &cf.feature_bits)
                            .buffer("nodes", &cf.nodes)
                            .buffer("subsets", &cf.subsets)
                            .buffer("forestTreeStart", &cf.forest_tree_start)
                            .buffer("treeRoots", &cf.flat_tree_roots)
                            .buffer("treeWeights", &cf.tree_weights)
                            .buffer("leafPreds", &cf.leaf_preds)
                            .buffer("predictionsOut", &d_out_c)
                            .run(&[(batch as u64).div_ceil(128)], &[128])
                            .unwrap();
                    }
                    if let Some(ref rf) = rt_f {
                        let args = RtPredictArgs { num_items: batch as u32, num_forests: 1, num_features: rf.num_features as u32, lanes_per_row: 1, column_stride: stride as u32, max_hops: rf.stats.max_portals + 2 };
                        rerail_gpu::kernels::launch(&q, fn_rt)
                            .value("args", &args)
                            .accel("bvh", &rf.accel)
                            .buffer("bucketData", &d_data)
                            .buffer("featureBits", &rf.feature_bits)
                            .buffer("subtrees", &rf.subtrees)
                            .buffer("boxTargets", &rf.box_targets)
                            .buffer("forestTreeStart", &rf.forest_tree_start)
                            .buffer("treeRoots", &rf.rt_tree_roots)
                            .buffer("treeWeights", &rf.tree_weights)
                            .buffer("leafPreds", &rf.leaf_preds)
                            .buffer("predictionsOut", &d_out_r)
                            .run(&[(batch as u64).div_ceil(128)], &[128])
                            .unwrap();
                    }
                    let ev = q.flush();
                    ev.await_().unwrap();
                    if rep > 0 {
                        total_s += ev.gpu_seconds();
                    }
                }
                let us = total_s / reps as f64 * 1e6;
                if pct_rt == 0 {
                    base_us = us;
                }
                eprintln!("  rt={pct_rt:3}% ({n_rt:3} RT + {n_c:3} compute): {:8.1} us GPU ({:.2}x vs 100% compute)", us, base_us / us);
            }
        };

        run_split("3-feature 100-tree forest", &flat3, &rows3);

        let train_c = cost_samples(12000);
        let model_c = CostModel::train(&train_c, &CostConfig::default()).unwrap();
        let base_c = cost_cells(&train_c);
        let named_c: Vec<(String, Vec<CellValue>)> = FEATURES.iter().map(|n| n.to_string()).zip(base_c.clone()).collect();
        let fs_c = Arc::new(DatasetFeatureSpace::from_columns(&named_c, FeatureType::Real).unwrap());
        let qc: Vec<Vec<CellValue>> = base_c.iter().map(|c| (0..batch).map(|i| c[i % c.len()].clone()).collect()).collect();
        let rows_c = RowBuckets::from_values(&fs_c, &qc).unwrap();
        run_split("CostModel wall forest (7 features, 100 trees)", &model_c.wall, &rows_c);
    }

    /// Tests whether offloading forest inference to RT units frees FP32/INT32 compute units for a
    /// concurrent pure-ALU workload (higher aggregate throughput / overlap) on BOTH Metal and CUDA/OptiX.
    #[test]
    #[ignore = "benchmark: run with --ignored --nocapture"]
    fn bench_throughput_overlap() {
        let Some(shared) = crate::gpu::shared::get() else { return };
        if !AccelerationStructure::supported(&shared.device) {
            return;
        }
        eprintln!("Device: {} ({}) — RT vs Compute co-execution with pure-ALU workload", shared.device.name(), crate::device::backend());

        let prog = rerail_gpu::kernels::program("rt_forest.uglykl", RT_FOREST_UKL).unwrap();
        let fn_alu = prog.function("rt_alu_stress").unwrap();
        let fn_comp = prog.function("rt_predict_forest_cached").unwrap();
        #[cfg(target_os = "macos")]
        let fn_rt = prog.function("rt_predict_forest").unwrap();
        #[cfg(not(target_os = "macos"))]
        let optix_pipe = optix_pipeline(&shared.device).unwrap();

        let alu_count = 262144u32;
        let alu_out = alloc_uninitialized_array_sync::<f32>(&shared.device, (alu_count * 2) as usize);

        // Calibrate ALU kernel to ~3.5-4.5 ms alone on both M5 Max and GB10.
        let alu_iters = if cfg!(target_os = "macos") { 18000u32 } else { 36000u32 };
        let alu_args = AluStressArgs { count: alu_count, iters: alu_iters };

        let reps = 5usize;

        let run_case = |label: &str, flats: &[&FlatForest], fs: &DatasetFeatureSpace, cols: &[Vec<CellValue>], batch: usize| {
            let rf = RtDeviceForest::new_many(flats, true).unwrap();
            let qcols: Vec<Vec<CellValue>> = cols.iter().map(|c| (0..batch).map(|i| c[i % c.len()].clone()).collect()).collect();
            let rows = RowBuckets::from_values(fs, &qcols).unwrap();
            let stride = rows.columns.iter().map(|c| c.storage.data().len()).max().unwrap_or(0) + 1;
            let words = stride * rows.columns.len() + 1;
            let d_data = alloc_uninitialized_array_sync::<u32>(&shared.device, words);
            let data = unsafe { std::slice::from_raw_parts_mut(d_data.contents().cast::<u32>(), words) };
            for (i, c) in rows.columns.iter().enumerate() {
                data[i * stride..i * stride + c.storage.data().len()].copy_from_slice(c.storage.data());
            }
            let items = batch * rf.num_forests as usize;
            let d_out = alloc_uninitialized_array_sync::<f32>(&shared.device, items * 2);

            let comp_args = RtPredictArgs {
                num_items: items as u32,
                num_forests: rf.num_forests,
                num_features: rf.num_features as u32,
                lanes_per_row: 1,
                column_stride: stride as u32,
                max_hops: rf.max_depth + 2,
            };
            let comp_groups = (items as u64).div_ceil(128);
            let alu_groups = (alu_count as u64).div_ceil(128);

            // 1) ALU alone
            let mut q = ComputeQueue::new(&shared.queue);
            let mut t_alu = 0.0;
            for r in 0..=reps {
                rerail_gpu::kernels::launch(&q, fn_alu).value("args", &alu_args).buffer("out", &alu_out).run(&[alu_groups], &[128]).unwrap();
                let ev = q.flush();
                ev.await_().unwrap();
                if r > 0 { t_alu += ev.gpu_seconds(); }
            }
            t_alu = t_alu / reps as f64 * 1e6;

            // 2) Compute forest alone
            let mut t_comp = 0.0;
            for r in 0..=reps {
                rerail_gpu::kernels::launch(&q, fn_comp)
                    .value("args", &comp_args)
                    .buffer("bucketData", &d_data)
                    .buffer("featureBits", &rf.feature_bits)
                    .buffer("nodes", &rf.nodes)
                    .buffer("subsets", &rf.subsets)
                    .buffer("forestTreeStart", &rf.forest_tree_start)
                    .buffer("treeRoots", &rf.flat_tree_roots)
                    .buffer("treeWeights", &rf.tree_weights)
                    .buffer("leafPreds", &rf.leaf_preds)
                    .buffer("predictionsOut", &d_out)
                    .run(&[comp_groups], &[128])
                    .unwrap();
                let ev = q.flush();
                ev.await_().unwrap();
                if r > 0 { t_comp += ev.gpu_seconds(); }
            }
            t_comp = t_comp / reps as f64 * 1e6;

            // 3) RT forest alone
            let mut t_rt = 0.0;
            for r in 0..=reps {
                let (_, s) = rf.predict_rt_timed(&rows).unwrap();
                if r > 0 { t_rt += s; }
            }
            t_rt = t_rt / reps as f64 * 1e6;

            // 4) Concurrent: ALU + Compute forest
            q.set_concurrent(true);
            let mut t_alu_comp = 0.0;
            for r in 0..=reps {
                let t0 = std::time::Instant::now();
                rerail_gpu::kernels::launch(&q, fn_alu).value("args", &alu_args).buffer("out", &alu_out).run(&[alu_groups], &[128]).unwrap();
                rerail_gpu::kernels::launch(&q, fn_comp)
                    .value("args", &comp_args)
                    .buffer("bucketData", &d_data)
                    .buffer("featureBits", &rf.feature_bits)
                    .buffer("nodes", &rf.nodes)
                    .buffer("subsets", &rf.subsets)
                    .buffer("forestTreeStart", &rf.forest_tree_start)
                    .buffer("treeRoots", &rf.flat_tree_roots)
                    .buffer("treeWeights", &rf.tree_weights)
                    .buffer("leafPreds", &rf.leaf_preds)
                    .buffer("predictionsOut", &d_out)
                    .run(&[comp_groups], &[128])
                    .unwrap();
                let ev = q.flush();
                ev.await_().unwrap();
                let dt = if cfg!(target_os = "macos") { ev.gpu_seconds() } else { t0.elapsed().as_secs_f64() };
                if r > 0 { t_alu_comp += dt; }
            }
            t_alu_comp = t_alu_comp / reps as f64 * 1e6;

            // 5) Concurrent: ALU + RT forest
            let mut t_alu_rt = 0.0;
            #[allow(unused_mut)]
            let mut alu_during_rt_us = 0.0;
            #[allow(unused_mut)]
            let mut rt_during_alu_us = 0.0;
            #[cfg(target_os = "macos")]
            {
                let rt_args = RtPredictArgs {
                    num_items: items as u32,
                    num_forests: rf.num_forests,
                    num_features: rf.num_features as u32,
                    lanes_per_row: 1,
                    column_stride: stride as u32,
                    max_hops: rf.stats.max_portals + 2,
                };
                for r in 0..=reps {
                    rerail_gpu::kernels::launch(&q, fn_alu).value("args", &alu_args).buffer("out", &alu_out).run(&[alu_groups], &[128]).unwrap();
                    rerail_gpu::kernels::launch(&q, fn_rt)
                        .value("args", &rt_args)
                        .accel("bvh", &rf.accel)
                        .buffer("bucketData", &d_data)
                        .buffer("featureBits", &rf.feature_bits)
                        .buffer("subtrees", &rf.subtrees)
                        .buffer("boxTargets", &rf.box_targets)
                        .buffer("forestTreeStart", &rf.forest_tree_start)
                        .buffer("treeRoots", &rf.rt_tree_roots)
                        .buffer("treeWeights", &rf.tree_weights)
                        .buffer("leafPreds", &rf.leaf_preds)
                        .buffer("predictionsOut", &d_out)
                        .run(&[comp_groups], &[128])
                        .unwrap();
                    let ev = q.flush();
                    ev.await_().unwrap();
                    if r > 0 { t_alu_rt += ev.gpu_seconds(); }
                }
                t_alu_rt = t_alu_rt / reps as f64 * 1e6;
            }
            #[cfg(not(target_os = "macos"))]
            {
                let mut pack = rerail_gpu::optix_rt::OptixParamPack::default();
                pack.push_accel(&rf.accel).unwrap()
                    .push_buffer(&d_data).unwrap()
                    .push_buffer(&rf.feature_bits).unwrap()
                    .push_buffer(&rf.subtrees).unwrap()
                    .push_buffer(&rf.box_targets).unwrap()
                    .push_buffer(&rf.forest_tree_start).unwrap()
                    .push_buffer(&rf.rt_tree_roots).unwrap()
                    .push_buffer(&rf.tree_weights).unwrap()
                    .push_buffer(&rf.leaf_preds).unwrap()
                    .push_buffer(&d_out).unwrap()
                    .push_u32(items as u32)
                    .push_u32(rf.num_forests)
                    .push_u32(rf.num_features as u32)
                    .push_u32(stride as u32)
                    .push_u32(rf.stats.max_portals + 2)
                    .push_u32(0);
                let pbytes = pack.finish().to_vec();
                let plen = optix_pipe.prepare_params(&pbytes).unwrap();
                q.set_concurrent(false);
                for r in 0..=reps {
                    let t0 = std::time::Instant::now();
                    // Launch OptiX FIRST on its non-blocking stream, then ALU immediately on shared.queue's non-blocking stream.
                    let ev_rt = optix_pipe.launch_async_prepared(plen, items as u32, 1, 1).unwrap();
                    rerail_gpu::kernels::launch(&q, fn_alu).value("args", &alu_args).buffer("out", &alu_out).run(&[alu_groups], &[128]).unwrap();
                    let ev_alu = q.flush();
                    ev_alu.await_().unwrap();
                    let rt_s = ev_rt.wait_gpu_seconds().unwrap();
                    let wall_s = t0.elapsed().as_secs_f64();
                    if r > 0 {
                        t_alu_rt += wall_s;
                        alu_during_rt_us += ev_alu.gpu_seconds();
                        rt_during_alu_us += rt_s;
                    }
                }
                t_alu_rt = t_alu_rt / reps as f64 * 1e6;
                alu_during_rt_us = alu_during_rt_us / reps as f64 * 1e6;
                rt_during_alu_us = rt_during_alu_us / reps as f64 * 1e6;
            }

            let ov_comp = (t_alu + t_comp) / t_alu_comp;
            let ov_rt = (t_alu + t_rt) / t_alu_rt;
            let net_gain = t_alu_comp / t_alu_rt;
            eprintln!("\n=== {label} (batch={batch}) ===");
            eprintln!("  Separate-dispatch alone:      ALU={t_alu:7.1} us | CompForest={t_comp:7.1} us | RtForest={t_rt:7.1} us");
            eprintln!("  Separate-dispatch concurrent: ALU+Comp={t_alu_comp:7.1} us (overlap {ov_comp:.2}x) | ALU+RT={t_alu_rt:7.1} us (overlap {ov_rt:.2}x)");
            if alu_during_rt_us > 0.0 {
                eprintln!("  Per-stream during ALU+RT:     ALU_stream={alu_during_rt_us:7.1} us ({:.2}x alone) | RT_stream={rt_during_alu_us:7.1} us ({:.2}x alone)", alu_during_rt_us / t_alu, rt_during_alu_us / t_rt);
            }
            eprintln!("  Separate-dispatch net throughput (ALU+RT vs ALU+Comp): {net_gain:.2}x  (>1.0x = RT wins)");

            // 6) Same-core warp-split fused test (even warps = forest, odd warps = ALU in the EXACT same threadgroup!)
            #[cfg(target_os = "macos")]
            {
                let fn_fused_rt = prog.function("rt_fused_warp_split").unwrap();
                let fn_fused_comp = prog.function("comp_fused_warp_split").unwrap();
                let fused_groups = ((items * 2) as u64).div_ceil(128);
                let run_fused_rt = |q: &mut ComputeQueue, mode: u32| -> f64 {
                    let fa = FusedArgs { num_items: items as u32, num_forests: rf.num_forests, num_features: rf.num_features as u32, column_stride: stride as u32, max_hops: rf.stats.max_portals + 2, alu_iters, mode, pad: 0 };
                    let mut sum = 0.0;
                    for r in 0..=reps {
                        rerail_gpu::kernels::launch(q, fn_fused_rt)
                            .value("args", &fa)
                            .accel("bvh", &rf.accel)
                            .buffer("bucketData", &d_data)
                            .buffer("featureBits", &rf.feature_bits)
                            .buffer("subtrees", &rf.subtrees)
                            .buffer("boxTargets", &rf.box_targets)
                            .buffer("forestTreeStart", &rf.forest_tree_start)
                            .buffer("treeRoots", &rf.rt_tree_roots)
                            .buffer("treeWeights", &rf.tree_weights)
                            .buffer("leafPreds", &rf.leaf_preds)
                            .buffer("predictionsOut", &d_out)
                            .buffer("aluOut", &alu_out)
                            .run(&[fused_groups], &[128])
                            .unwrap();
                        let ev = q.flush();
                        ev.await_().unwrap();
                        if r > 0 { sum += ev.gpu_seconds(); }
                    }
                    sum / reps as f64 * 1e6
                };
                let run_fused_comp = |q: &mut ComputeQueue, mode: u32| -> f64 {
                    let fa = FusedArgs { num_items: items as u32, num_forests: rf.num_forests, num_features: rf.num_features as u32, column_stride: stride as u32, max_hops: rf.max_depth + 2, alu_iters, mode, pad: 0 };
                    let mut sum = 0.0;
                    for r in 0..=reps {
                        rerail_gpu::kernels::launch(q, fn_fused_comp)
                            .value("args", &fa)
                            .buffer("bucketData", &d_data)
                            .buffer("featureBits", &rf.feature_bits)
                            .buffer("nodes", &rf.nodes)
                            .buffer("subsets", &rf.subsets)
                            .buffer("forestTreeStart", &rf.forest_tree_start)
                            .buffer("treeRoots", &rf.flat_tree_roots)
                            .buffer("treeWeights", &rf.tree_weights)
                            .buffer("leafPreds", &rf.leaf_preds)
                            .buffer("predictionsOut", &d_out)
                            .buffer("aluOut", &alu_out)
                            .run(&[fused_groups], &[128])
                            .unwrap();
                        let ev = q.flush();
                        ev.await_().unwrap();
                        if r > 0 { sum += ev.gpu_seconds(); }
                    }
                    sum / reps as f64 * 1e6
                };
                let f_rt_only = run_fused_rt(&mut q, 1);
                let f_alu_in_rt = run_fused_rt(&mut q, 2);
                let f_rt_both = run_fused_rt(&mut q, 3);
                let f_comp_only = run_fused_comp(&mut q, 1);
                let f_alu_in_comp = run_fused_comp(&mut q, 2);
                let f_comp_both = run_fused_comp(&mut q, 3);
                eprintln!("  Same-core warp-split (RT+ALU):   RT_only={f_rt_only:7.1} us | ALU_only={f_alu_in_rt:7.1} us | BOTH={f_rt_both:7.1} us (silicon overlap {:.2}x)", (f_rt_only + f_alu_in_rt) / f_rt_both);
                eprintln!("  Same-core warp-split (Comp+ALU): Comp_only={f_comp_only:7.1} us | ALU_only={f_alu_in_comp:7.1} us | BOTH={f_comp_both:7.1} us (silicon overlap {:.2}x)", (f_comp_only + f_alu_in_comp) / f_comp_both);
                eprintln!("  Same-core net throughput (RT+ALU vs Comp+ALU): {:.2}x  (>1.0x = RT wins)", f_comp_both / f_rt_both);
            }
        };

        // Case 1: 3-feature 100-tree forest (random) + pure ALU
        let n = 12000usize;
        let mut cols3: Vec<Vec<CellValue>> = (0..3).map(|_| Vec::with_capacity(n)).collect();
        let mut targets3 = Vec::with_capacity(n);
        for i in 0..n {
            let x = ((i * 7919) % 10000) as f64 / 10000.0;
            let y = ((i * 104729) % 10000) as f64 / 10000.0;
            let z = ((i * 15485863) % 10000) as f64 / 10000.0;
            cols3[0].push(CellValue::Float(x));
            cols3[1].push(CellValue::Float(y));
            cols3[2].push(CellValue::Float(z));
            targets3.push((x * 3.0 + (y * std::f64::consts::TAU).sin() + z * z * 2.0) as f32);
        }
        let named3: Vec<(String, Vec<CellValue>)> = ["x", "y", "z"].iter().map(|s| s.to_string()).zip(cols3.clone()).collect();
        let fs3 = Arc::new(DatasetFeatureSpace::from_columns(&named3, FeatureType::Real).unwrap());
        let (flat3, _) = train_regression_flat(fs3.clone(), &targets3, None, None, &CostConfig::default().forest).unwrap();
        run_case("3-feat 100 trees + pure ALU (large batch)", &[&flat3], &fs3, &cols3, 262144);
        run_case("3-feat 100 trees + pure ALU (medium batch)", &[&flat3], &fs3, &cols3, 65536);

        // Case 2: Production CostModel (7 features, 200 trees) + pure ALU
        let train_c = cost_samples(12000);
        let model_c = CostModel::train(&train_c, &CostConfig::default()).unwrap();
        let base_c = cost_cells(&train_c);
        let named_c: Vec<(String, Vec<CellValue>)> = FEATURES.iter().map(|n| n.to_string()).zip(base_c.clone()).collect();
        let fs_c = Arc::new(DatasetFeatureSpace::from_columns(&named_c, FeatureType::Real).unwrap());
        run_case("CostModel (7-feat, 200 trees) + pure ALU (large batch)", &[&model_c.wall, &model_c.cpu], &fs_c, &base_c, 262144);
        run_case("CostModel (7-feat, 200 trees) + pure ALU (medium batch)", &[&model_c.wall, &model_c.cpu], &fs_c, &base_c, 32768);
    }

    /// Profiles every random-forest training & prediction kernel (per-kernel and per-depth GPU time + host time)
    /// across production CostModel, Large-N, and Wide 16-feature regimes.
    #[test]
    #[ignore = "profiler: run with --ignored --nocapture"]
    fn profile_forest_kernels() {
        let Some(shared) = crate::gpu::shared::get() else { return };
        eprintln!("=== Random Forest Kernel Profile on {} ({}) ===", shared.device.name(), crate::device::backend());

        let profile_train = |label: &str, fs: Arc<DatasetFeatureSpace>, targets: &[f32], cfg: RandomForestProcedureConfig| {
            // 1a) Cold/first batched run (may allocate/fault larger UglyCL KeptRooms buffers on first touch)
            let g0 = crate::device::gpu_seconds_awaited();
            let c0 = crate::process_cpu();
            let w0 = std::time::Instant::now();
            let (flat, _) = train_regression_flat(fs.clone(), targets, None, None, &cfg).unwrap();
            let cold_wall_ms = w0.elapsed().as_secs_f64() * 1e3;
            let cold_cpu_ms = (crate::process_cpu() - c0) * 1e3;
            let cold_gpu_ms = (crate::device::gpu_seconds_awaited() - g0) * 1e3;

            // 1b) Warm batched run (steady-state reused UglyCL buffers)
            let g0 = crate::device::gpu_seconds_awaited();
            let c0 = crate::process_cpu();
            let w0 = std::time::Instant::now();
            let _ = train_regression_flat(fs.clone(), targets, None, None, &cfg).unwrap();
            let wall_ms = w0.elapsed().as_secs_f64() * 1e3;
            let cpu_ms = (crate::process_cpu() - c0) * 1e3;
            let gpu_ms = (crate::device::gpu_seconds_awaited() - g0) * 1e3;

            // 2) Per-kernel profiled run (1 thread so per-kernel flushes don't contend across threads)
            let total_trees = cfg.feature_vector_samplings * cfg.feature_samplings;
            let prof_cfg = RandomForestProcedureConfig { max_threads: 1, feature_vector_samplings: 4, feature_samplings: 5, ..cfg };
            crate::randomforest::set_kernel_profiling(true);
            let pw0 = std::time::Instant::now();
            let _ = train_regression_flat(fs.clone(), targets, None, None, &prof_cfg).unwrap();
            let prof_wall_ms = pw0.elapsed().as_secs_f64() * 1e3;
            let snap = crate::randomforest::take_kernel_profile();

            let mut by_kernel: std::collections::BTreeMap<&'static str, (u64, f64, f64)> = Default::default();
            let mut total_gpu_s = 0.0;
            for (&(name, _d), &(calls, gs, ws)) in &snap.kernels {
                let e = by_kernel.entry(name).or_default();
                e.0 += calls;
                e.1 += gs;
                e.2 += ws;
                total_gpu_s += gs;
            }
            let mut ranked: Vec<(&'static str, u64, f64, f64)> = by_kernel.into_iter().map(|(k, (c, g, w))| (k, c, g, w)).collect();
            ranked.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap());

            eprintln!("\n--- TRAIN: {label} (trees={}, nodes={}, leaves={}, max_depth={}) ---", flat.roots.len(), flat.nodes.len(), flat.leaf_preds.len() / 2, flat.max_depth);
            eprintln!("  Batched real run ({total_trees} trees, warm): wall={wall_ms:.1} ms | CPU={cpu_ms:.1} ms | GPU={gpu_ms:.1} ms  (first: wall={cold_wall_ms:.1} CPU={cold_cpu_ms:.1} GPU={cold_gpu_ms:.1})");
            eprintln!(
                "  Per-kernel profile ({} trees, wall={prof_wall_ms:.1} ms, sum_kernel_gpu={:.1} ms): avg_dev_depth={:.1} host_continued={}/{} host_cont={:.1} ms flat_build={:.2} ms",
                snap.trees_total,
                total_gpu_s * 1e3,
                snap.device_depth_sum as f64 / snap.trees_total.max(1) as f64,
                snap.trees_host_continued,
                snap.trees_total,
                snap.host_continue_s * 1e3,
                snap.flat_build_s * 1e3,
            );
            eprintln!("  {:30} | {:>5} | {:>9} | {:>6} | {:>8} | {:>9}", "kernel", "calls", "gpu_ms", "share", "us/call", "wall_ms");
            for (name, calls, gs, ws) in &ranked {
                let pct = if total_gpu_s > 0.0 { gs / total_gpu_s * 100.0 } else { 0.0 };
                eprintln!("  {:30} | {:>5} | {:>9.2} | {:>5.1}% | {:>8.1} | {:>9.2}", name, calls, gs * 1e3, pct, gs / *calls as f64 * 1e6, ws * 1e3);
            }
            // Depth breakdown for top 3 kernels
            eprintln!("  Top-3 kernels by depth (us/call per depth):");
            for (name, _, _, _) in ranked.iter().take(3) {
                let mut line = format!("    {name:28}:");
                for d in 0..16u32 {
                    if let Some(&(c, gs, _)) = snap.kernels.get(&(*name, d)) {
                        line.push_str(&format!(" d{d}={:.0}", gs / c as f64 * 1e6));
                    }
                }
                eprintln!("{line}");
            }
            flat
        };

        // Warm up kernels first
        let warm_s = cost_samples(1000);
        let warm_c = cost_cells(&warm_s);
        let warm_named: Vec<(String, Vec<CellValue>)> = FEATURES.iter().map(|n| n.to_string()).zip(warm_c).collect();
        let warm_fs = Arc::new(DatasetFeatureSpace::from_columns(&warm_named, FeatureType::Real).unwrap());
        let warm_t: Vec<f32> = warm_s.iter().map(|s| s.wall.max(1e-9).ln() as f32).collect();
        let _ = train_regression_flat(warm_fs, &warm_t, None, None, &RandomForestProcedureConfig { feature_vector_samplings: 2, feature_samplings: 2, ..CostConfig::default().forest }).unwrap();

        // A) Production CostModel (7 features, 12K rows, 100 trees, depth 20)
        let s12 = cost_samples(12000);
        let c12 = cost_cells(&s12);
        let named12: Vec<(String, Vec<CellValue>)> = FEATURES.iter().map(|n| n.to_string()).zip(c12.clone()).collect();
        let fs12 = Arc::new(DatasetFeatureSpace::from_columns(&named12, FeatureType::Real).unwrap());
        let t12: Vec<f32> = s12.iter().map(|s| s.wall.max(1e-9).ln() as f32).collect();
        let flat_cm = profile_train("CostModel (7 feat, 12K rows, 100T, depth 20)", fs12.clone(), &t12, CostConfig::default().forest);

        // B) Large-N (7 features, 50K rows, 40 trees, depth 20)
        let s50 = cost_samples(50000);
        let c50 = cost_cells(&s50);
        let named50: Vec<(String, Vec<CellValue>)> = FEATURES.iter().map(|n| n.to_string()).zip(c50).collect();
        let fs50 = Arc::new(DatasetFeatureSpace::from_columns(&named50, FeatureType::Real).unwrap());
        let t50: Vec<f32> = s50.iter().map(|s| s.wall.max(1e-9).ln() as f32).collect();
        let _ = profile_train("Large-N (7 feat, 50K rows, 40T, depth 20)", fs50, &t50, RandomForestProcedureConfig { feature_vector_samplings: 8, feature_samplings: 5, ..CostConfig::default().forest });

        // C) Wide 16-feature (4 categorical + 12 real, 12K rows, 40 trees, depth 20, categorical subsets ON)
        let nw = 12000usize;
        let nf = 16usize;
        let mut wcols: Vec<Vec<CellValue>> = (0..nf).map(|_| Vec::with_capacity(nw)).collect();
        let mut wt = Vec::with_capacity(nw);
        for i in 0..nw {
            let mut sum = 0.0f64;
            for (f, col) in wcols.iter_mut().enumerate() {
                let h = ((i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (f as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9)) >> 40;
                if f < 4 {
                    let cat = h % 32;
                    col.push(CellValue::String(format!("c{cat}")));
                    sum += if cat < 16 { 0.5 } else { -0.5 };
                } else {
                    let v = (h % 1000) as f64 / 1000.0;
                    col.push(CellValue::Float(v));
                    sum += v * (1.0 / (f as f64 + 1.0));
                }
            }
            wt.push(sum as f32);
        }
        let wnamed: Vec<(String, Vec<CellValue>)> = (0..nf).map(|f| format!("f{f}")).zip(wcols.clone()).collect();
        let wfs = Arc::new(DatasetFeatureSpace::from_columns(&wnamed, FeatureType::Real).unwrap());
        let flat_wide = profile_train(
            "Wide 16-feat (4 cat-subset + 12 real, 12K rows, 40T, depth 20)",
            wfs.clone(),
            &wt,
            RandomForestProcedureConfig { feature_vector_samplings: 8, feature_samplings: 5, categorical_subsets: true, ..CostConfig::default().forest },
        );

        // D) Prediction breakdown: two distinct CostModel forests (wall + cpu, 2x100 trees, 7 features),
        // with numerical parity verification against FlatForest::predict_row and apples-to-apples host timings.
        eprintln!("\n--- PREDICT BREAKDOWN (CostModel 2x100 distinct trees, 7 features) ---");
        let t12_cpu: Vec<f32> = s12.iter().map(|s| s.cpu.max(1e-9).ln() as f32).collect();
        let (flat_cm_cpu, _) = train_regression_flat(fs12.clone(), &t12_cpu, None, None, &CostConfig::default().forest).unwrap();
        let df_cm = DeviceForest::new_many(&[&flat_cm, &flat_cm_cpu]).unwrap();
        let rt_cm = RtDeviceForest::new_many(&[&flat_cm, &flat_cm_cpu], true).ok();
        let bm = crate::randomforest_predict::DeviceBucketizer::new(&fs12).unwrap();
        for batch in [1usize, 16, 256, 1024, 4096, 16384, 65536] {
            let reps = if batch >= 65536 { 3 } else if batch >= 4096 { 10 } else { 30 };
            let stride = (c12[0].len().saturating_sub(batch)).max(1);
            // Build rotating windows for small batches so CPU branch predictor cannot memorize one row.
            let n_win = if batch >= 4096 { 1 } else { reps.min(16) };
            let mut rbs = Vec::with_capacity(n_win);
            let mut num_col_wins = Vec::with_capacity(n_win);
            let mut host_bkt_us = 0.0;
            for w in 0..n_win {
                let off = (w * batch.max(17)) % stride;
                let qcols: Vec<Vec<CellValue>> = c12.iter().map(|c| (0..batch).map(|i| c[(off + i) % c.len()].clone()).collect()).collect();
                let t_bkt = std::time::Instant::now();
                let rb = RowBuckets::from_values(&fs12, &qcols).unwrap();
                if w == 0 {
                    host_bkt_us = t_bkt.elapsed().as_secs_f64() * 1e6;
                }
                let num_cols: Vec<crate::dataset_feature_space::ColumnData> = qcols
                    .iter()
                    .enumerate()
                    .map(|(ci, vals)| crate::dataset_feature_space::ColumnData::from_values(FEATURES[ci], vals).unwrap())
                    .collect();
                rbs.push(rb);
                num_col_wins.push(num_cols);
            }
            // Verify numerical parity between FlatForest::predict_row, predict_timed, and predict_values_timed.
            let ref_ukl = df_cm.predict_timed(&rbs[0]).unwrap().0;
            let ref_pv = df_cm.predict_values_timed(&bm, &num_col_wins[0]).unwrap().0;
            assert_eq!(ref_ukl.len(), batch * 2);
            assert_eq!(ref_pv.len(), batch * 2);
            let mut row_bkts = vec![0u32; flat_cm.num_features];
            for r in 0..batch.min(64) {
                for (fi, col) in rbs[0].columns.iter().enumerate() {
                    row_bkts[fi] = col.get(r as u32);
                }
                let h0 = flat_cm.predict_row(&row_bkts).unwrap();
                let h1 = flat_cm_cpu.predict_row(&row_bkts).unwrap();
                for (fi, h) in [h0, h1].into_iter().enumerate() {
                    let u = ref_ukl[r * 2 + fi];
                    let p = ref_pv[r * 2 + fi];
                    assert!((h[0] - u[0]).abs() < 1e-4 && (h[1] - u[1]).abs() < 1e-4, "predict_timed parity mismatch b={batch} r={r} f={fi}: host={h:?} ukl={u:?}");
                    assert!((h[0] - p[0]).abs() < 1e-4 && (h[1] - p[1]).abs() < 1e-4, "predict_values parity mismatch b={batch} r={r} f={fi}: host={h:?} pv={p:?}");
                }
            }
            // Time FlatForest::predict_row (1-core and multi-core rayon on_cores) on the same pre-bucketed rows.
            let flat_par_us = {
                use rayon::prelude::*;
                let run_flat = |rb: &RowBuckets| -> f32 {
                    if batch < 64 {
                        let mut acc = 0.0f32;
                        let mut b = vec![0u32; flat_cm.num_features];
                        for r in 0..batch {
                            for (fi, col) in rb.columns.iter().enumerate() {
                                b[fi] = col.get(r as u32);
                            }
                            acc += flat_cm.predict_row(&b).unwrap()[0] + flat_cm_cpu.predict_row(&b).unwrap()[0];
                        }
                        acc
                    } else {
                        rerail_context::on_cores(|| {
                            (0..batch)
                                .into_par_iter()
                                .map(|r| {
                                    let mut b = [0u32; 16];
                                    for (fi, col) in rb.columns.iter().enumerate() {
                                        b[fi] = col.get(r as u32);
                                    }
                                    flat_cm.predict_row(&b[..flat_cm.num_features]).unwrap()[0]
                                        + flat_cm_cpu.predict_row(&b[..flat_cm_cpu.num_features]).unwrap()[0]
                                })
                                .sum::<f32>()
                        })
                    }
                };
                let _ = run_flat(&rbs[0]);
                let tw = std::time::Instant::now();
                let mut sink = 0.0f32;
                for rep in 0..reps {
                    sink += run_flat(&rbs[rep % n_win]);
                }
                std::hint::black_box(sink);
                tw.elapsed().as_secs_f64() / reps as f64 * 1e6
            };
            // Warm device paths.
            let _ = df_cm.predict_timed(&rbs[0]).unwrap();
            if let Some(rt) = &rt_cm {
                let _ = rt.predict_cached_compute_timed(&rbs[0]).unwrap();
            }
            let (mut ukl_gpu, mut ukl_wall, mut cache_gpu, mut cache_wall) = (0.0, 0.0, 0.0, 0.0);
            for rep in 0..reps {
                let rb = &rbs[rep % n_win];
                let tw = std::time::Instant::now();
                let (_, g) = df_cm.predict_timed(rb).unwrap();
                ukl_wall += tw.elapsed().as_secs_f64();
                ukl_gpu += g;
                if let Some(rt) = &rt_cm {
                    let tw = std::time::Instant::now();
                    let (_, g) = rt.predict_cached_compute_timed(rb).unwrap();
                    cache_wall += tw.elapsed().as_secs_f64();
                    cache_gpu += g;
                }
            }
            let _ = df_cm.predict_values_timed(&bm, &num_col_wins[0]).unwrap();
            let (mut pv_gpu, mut pv_wall) = (0.0, 0.0);
            for rep in 0..reps {
                let nc = &num_col_wins[rep % n_win];
                let tw = std::time::Instant::now();
                let (_, g) = df_cm.predict_values_timed(&bm, nc).unwrap();
                pv_wall += tw.elapsed().as_secs_f64();
                pv_gpu += g;
            }
            df_cm.release_armed();
            eprintln!(
                "  batch={batch:6}: host_bkt={host_bkt_us:7.1} us | flat_rust={flat_par_us:7.1} us | predictForest(gpu={:7.1} wall={:7.1} us) | cached(gpu={:7.1} wall={:7.1} us) | predict_values(gpu={:7.1} wall={:7.1} us)",
                ukl_gpu / reps as f64 * 1e6,
                ukl_wall / reps as f64 * 1e6,
                cache_gpu / reps as f64 * 1e6,
                cache_wall / reps as f64 * 1e6,
                pv_gpu / reps as f64 * 1e6,
                pv_wall / reps as f64 * 1e6,
            );
        }
        let _ = flat_wide;
    }
}
