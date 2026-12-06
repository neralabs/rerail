//! The learned join model as the planner's batch pricer (decision 0354, C1 & C2): the cost model trains & validates
//! it on stored steps (`costs::join_steps::install_model`), and this puts it in place with bucketized `StepKey`
//! `O(1)` memoization (`ModelMemo`) so repeated chunk/stratum rounds reuse cached residual fanouts without re-running
//! forest inference whenever quantized features remain in the same split bucket.

use std::collections::HashMap;
use std::hash::{BuildHasher, Hash, Hasher};
use std::sync::Mutex;

use crate::code_rule_dsl::logic::costs::join_steps::{StepSample, model_price};

/// Quantizes a non-negative continuous feature into a compact log2 bucket index (4 sub-buckets per power of two).
#[inline]
fn quantize_log2(x: f64) -> u32 {
    if !x.is_finite() || x <= 0.0 {
        return 0;
    }
    (((x + 1.0).log2() * 4.0).clamp(0.0, 255.0) as u32) + 1
}

#[inline]
fn fnv64(s: &str, mut h: u64) -> u64 {
    for b in s.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// Bucketized key for one `StepSample` (C2), mirroring `forest/src/cost_model.rs::CostKey`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SampleKey {
    cat_hash: u64,
    bound_mask: u64,
    packed_meta: u64,
    packed_buckets: u64,
}

impl SampleKey {
    #[inline]
    fn of(s: &StepSample) -> Self {
        let mut h = 0xcbf29ce484222325u64;
        h = fnv64(&s.relation, h);
        h = fnv64("\x1f", h);
        h = fnv64(&s.access, h);
        h = fnv64("\x1f", h);
        h = fnv64(&s.source, h);
        h = fnv64("\x1f", h);
        h = fnv64(&s.basis, h);
        let packed_meta = (u64::from(s.bound & 0xff))
            | (u64::from(s.cols & 0xff) << 8)
            | (u64::from(s.step & 0xff) << 16)
            | (u64::from(s.steps & 0xff) << 24)
            | (u64::from(s.solving) << 32) // bits: solving flag in packed memo key
            | (u64::from(s.seed) << 33);
        let c = u64::from(quantize_log2(s.card) & 0xffff);
        let i = u64::from(quantize_log2(s.est_in) & 0xffff);
        let n = u64::from(quantize_log2(s.key_ndv) & 0xffff);
        let f = u64::from(quantize_log2(s.est_fan) & 0xffff);
        let packed_buckets = c | (i << 16) | (n << 32) | (f << 48); // bits: 4x16-bit log2 feature buckets
        Self { cat_hash: h, bound_mask: s.bound_mask, packed_meta, packed_buckets }
    }
}

impl Hash for SampleKey {
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        let m = 0x9E37_79B9_7F4A_7C15u64;
        let v = (((self.cat_hash.wrapping_mul(m) ^ self.bound_mask).wrapping_mul(m) ^ self.packed_meta).wrapping_mul(m)) ^ self.packed_buckets;
        state.write_u64(v);
    }
}

#[derive(Default)]
struct WordHash(u64);
impl Hasher for WordHash {
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = self.0.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ u64::from(b);
        }
    }
    #[inline]
    fn write_u64(&mut self, i: u64) {
        self.0 = i;
    }
    #[inline]
    fn finish(&self) -> u64 {
        self.0
    }
}

#[derive(Clone, Copy, Default)]
struct Words;
impl BuildHasher for Words {
    type Hasher = WordHash;
    fn build_hasher(&self) -> WordHash {
        WordHash(0)
    }
}

#[derive(Default)]
struct ModelMemo {
    map: HashMap<SampleKey, f64, Words>,
    hits: u64,
    misses: u64,
}

impl ModelMemo {
    const MAX: usize = 65_536;
}

/// Puts a trained model in place as the batch pricer.
pub fn install(m: rerail_accel::join_model::JoinModel) {
    super::set_pricer(Some(std::sync::Arc::new(ModelPricer { model: m, memo: Mutex::new(ModelMemo::default()) })));
}

/// The learned join model as the batch pricer (decision 0354) with bucketized `StepKey` memoization (C2).
struct ModelPricer {
    model: rerail_accel::join_model::JoinModel,
    memo: Mutex<ModelMemo>,
}

impl super::Pricer for ModelPricer {
    /// Looks up cached quantized bucket residuals first (`O(1)` hash lookup); dispatches only unseen buckets to the
    /// forest in one batch (`JoinModel::fanouts`), then computes each candidate's price from its steps' targets.
    fn price(&self, round: &[super::Choice]) -> Option<Vec<rerail_blocks::vector::Vector<f64>>> {
        let steps: Vec<&StepSample> = round.iter().flat_map(|c| c.candidates.iter().flat_map(|k| &k.steps)).collect();
        if steps.is_empty() {
            return None;
        }
        let keys: Vec<SampleKey> = steps.iter().map(|s| SampleKey::of(s)).collect();
        let mut targets = vec![0.0f64; steps.len()];
        let mut miss_pos: Vec<usize> = Vec::new();
        let mut miss_steps: Vec<&StepSample> = Vec::new();
        {
            let mut memo = self.memo.lock().unwrap_or_else(|e| e.into_inner());
            for (idx, (&k, &s)) in keys.iter().zip(&steps).enumerate() {
                if let Some(&cached) = memo.map.get(&k) {
                    targets[idx] = cached;
                    memo.hits += 1;
                } else {
                    miss_pos.push(idx);
                    miss_steps.push(s);
                    memo.misses += 1;
                }
            }
        }
        if !miss_steps.is_empty() {
            let predicted = self.model.fanouts(&miss_steps).ok()?;
            let mut memo = self.memo.lock().unwrap_or_else(|e| e.into_inner());
            if memo.map.len() + predicted.len() > ModelMemo::MAX {
                memo.map.clear();
            }
            for (&idx, &val) in miss_pos.iter().zip(&predicted) {
                let clamped = val.clamp(-6.0, 6.0);
                targets[idx] = clamped;
                memo.map.insert(keys[idx], clamped);
            }
        }
        let [asked, dispatched, walked] = self.model.counts();
        if asked > 0 && asked.is_power_of_two() {
            let [rows, waiting, predicting] = self.model.cpu();
            let (hits, misses) = {
                let m = self.memo.lock().unwrap_or_else(|e| e.into_inner());
                (m.hits, m.misses)
            };
            super::log(|| {
                format!(
                    "join model: {asked} rounds, {dispatched} dispatches, {walked} walked on host; memo {hits} hits / {misses} misses; CPU {rows:.3} s bucketing, {waiting:.3} s waiting, {predicting:.3} s predicting"
                )
            });
        }
        let mut at = 0;
        Some(
            round
                .iter()
                .map(|c| {
                    c.candidates
                        .iter()
                        .map(|k| {
                            let t = &targets[at..at + k.steps.len()];
                            at += k.steps.len();
                            model_price(k.est, &k.steps, t).unwrap_or(k.est)
                        })
                        .collect()
                })
                .collect(),
        )
    }

    fn flat_residual_forest(&self) -> Option<std::sync::Arc<(Vec<(i32, u32, u32, f32)>, Vec<u32>)>> {
        self.model.flat_residual_forest()
    }
}
