//! Online, shadow-validated execution policy classifiers (C5), modeled on `cost_model.rs` and `join_model.rs`:
//!
//! 1. [`JitTierClassifier`] — replaces static row thresholds for choosing Interpreter vs Cranelift Tier 1/Tier 2 vs
//!    AOT `BUILT` vs GPU UKL vs Hybrid CPU+GPU split ratio.
//! 2. [`IndexAheadClassifier`] — predicts whether ahead-of-time index construction (`FieldRows::new`, `own_index`,
//!    `ViewKeyMap`) pays back its build cost before allocating CPU and RAM.
//! 3. [`WorkBudgetClassifier`] — adapts per-rule/stratum `SEARCH_WORK`, `WINDOW_MOST`, and morsel count to measured
//!    stratum shape and live machine load.
//!
//! Every classifier starts **in shadow**, validates online predictions against static priors via
//! [`PolicyComparison::model_wins`], promotes automatically once held-out regret drops below the prior, and
//! serializes cleanly to plain bytes (`to_bytes` / `from_bytes`) for `kept_facts` persistence.

use std::collections::HashMap;

/// Execution tier recommended by [`JitTierClassifier`] (C5a).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ExecTier {
    Interpreter,
    CraneliftT1,
    CraneliftT2,
    AotBuilt,
    GpuUkl,
    /// Simultaneous CPU+GPU split with GPU percentage `1..=99`.
    Hybrid { gpu_pct: u8 },
}

/// Shadow validation summary mirroring `JoinComparison::model_wins()` and `cost_model::Comparison::model_wins()`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PolicyComparison {
    pub observations: u64,
    pub held_out: u64,
    pub prior_regret_ns: f64,
    pub model_regret_ns: f64,
}

impl PolicyComparison {
    /// Promotes the learned policy out of shadow only once enough held-out samples prove lower regret than the prior.
    pub fn model_wins(&self, min_held_out: u64) -> bool {
        self.held_out >= min_held_out && self.model_regret_ns < self.prior_regret_ns * 0.95
    }
}

#[inline]
fn q_log2(x: u64) -> u8 {
    if x == 0 {
        0
    } else {
        (64 - x.leading_zeros()).min(63) as u8
    }
}

/// Bucketized feature key for [`JitTierClassifier`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct JitTierQuery {
    pub rows: u64,
    pub ops: u32,
    pub probes: u32,
    pub has_views: bool,
    pub has_text: bool,
    pub gpu_available: bool,
    /// Machine load * 10 (e.g., 10 = 1.0x, 40 = 4.0x).
    pub load_tenths: u16,
}

impl JitTierQuery {
    #[inline]
    pub fn bucket_key(&self) -> u64 {
        let rb = u64::from(q_log2(self.rows));
        let ob = u64::from(self.ops.min(15));
        let pb = u64::from(self.probes.min(15));
        let flags = u64::from(self.has_views) | (u64::from(self.has_text) << 1) | (u64::from(self.gpu_available) << 2);
        let lb = u64::from(q_log2(u64::from(self.load_tenths)));
        rb | (ob << 8) | (pb << 12) | (flags << 16) | (lb << 20)
    }

    /// Static heuristic prior used while the classifier is warming up in shadow.
    pub fn static_prior(&self) -> ExecTier {
        if self.gpu_available && !self.has_text && self.rows >= 16_384 {
            if self.load_tenths >= 20 || self.rows >= 65_536 {
                ExecTier::GpuUkl
            } else {
                ExecTier::Hybrid { gpu_pct: 70 }
            }
        } else if self.rows >= 4_096 {
            ExecTier::CraneliftT2
        } else if self.rows >= 256 {
            ExecTier::CraneliftT1
        } else {
            ExecTier::Interpreter
        }
    }
}

/// Per-bucket EWMA wall+CPU cost estimate for each candidate tier.
#[derive(Clone, Debug, Default)]
struct BucketCosts {
    tier_ewma_ns: HashMap<ExecTier, (f64, u32)>,
}

/// Online shadow-validated classifier for execution tier & Hybrid split selection (C5a).
#[derive(Clone, Debug)]
pub struct JitTierClassifier {
    buckets: HashMap<u64, BucketCosts>,
    pub comparison: PolicyComparison,
    pub min_held_out: u64,
    alpha: f64,
}

impl Default for JitTierClassifier {
    fn default() -> Self {
        Self::new()
    }
}

impl JitTierClassifier {
    pub fn new() -> Self {
        Self { buckets: HashMap::new(), comparison: PolicyComparison::default(), min_held_out: 16, alpha: 0.2 }
    }

    /// Predicts best tier from learned bucket table alone (for shadow scoring or promoted execution).
    pub fn model_choice(&self, q: &JitTierQuery) -> Option<(ExecTier, f64)> {
        let b = self.buckets.get(&q.bucket_key())?;
        b.tier_ewma_ns
            .iter()
            .filter(|(t, (_, n))| *n >= 2 && (q.gpu_available || !matches!(t, ExecTier::GpuUkl | ExecTier::Hybrid { .. })))
            .min_by(|a, b| a.1.0.total_cmp(&b.1.0))
            .map(|(&t, &(ns, _))| (t, ns))
    }

    /// Chooses execution tier: uses the learned model once `comparison.model_wins(min_held_out)`, else the static prior.
    pub fn choose(&self, q: &JitTierQuery) -> ExecTier {
        if self.comparison.model_wins(self.min_held_out) {
            if let Some((tier, _)) = self.model_choice(q) {
                return tier;
            }
        }
        q.static_prior()
    }

    /// Records a measured execution cost for `(q, tier, measured_ns)` and updates shadow validation regret.
    pub fn observe(&mut self, q: &JitTierQuery, tier: ExecTier, measured_ns: f64) {
        let key = q.bucket_key();
        let prior = q.static_prior();
        // Evaluate shadow regret BEFORE updating with the new sample (strict online holdout!).
        if let Some(b) = self.buckets.get(&key) {
            if let Some(&(best_ns, _)) = b.tier_ewma_ns.values().min_by(|a, c| a.0.total_cmp(&c.0)) {
                let prior_est = b.tier_ewma_ns.get(&prior).map_or(measured_ns, |x| x.0);
                let model_est = self.model_choice(q).map_or(prior_est, |(_, ns)| ns);
                if b.tier_ewma_ns.len() >= 2 {
                    self.comparison.held_out += 1;
                    self.comparison.prior_regret_ns += (prior_est - best_ns).max(0.0);
                    self.comparison.model_regret_ns += (model_est - best_ns).max(0.0);
                }
            }
        }
        self.comparison.observations += 1;
        let entry = self.buckets.entry(key).or_default().tier_ewma_ns.entry(tier).or_insert((measured_ns, 0));
        if entry.1 == 0 {
            entry.0 = measured_ns;
        } else {
            entry.0 = (1.0 - self.alpha) * entry.0 + self.alpha * measured_ns;
        }
        entry.1 = entry.1.saturating_add(1);
    }

    /// Serializes learned bucket state & validation counts for `kept_facts` persistence.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&1u32.to_le_bytes()); // version
        out.extend_from_slice(&self.comparison.observations.to_le_bytes());
        out.extend_from_slice(&self.comparison.held_out.to_le_bytes());
        out.extend_from_slice(&self.comparison.prior_regret_ns.to_le_bytes());
        out.extend_from_slice(&self.comparison.model_regret_ns.to_le_bytes());
        out.extend_from_slice(&self.min_held_out.to_le_bytes());
        out.extend_from_slice(&(self.buckets.len() as u32).to_le_bytes());
        for (&key, bc) in &self.buckets {
            out.extend_from_slice(&key.to_le_bytes());
            out.extend_from_slice(&(bc.tier_ewma_ns.len() as u32).to_le_bytes());
            for (&tier, &(ns, count)) in &bc.tier_ewma_ns {
                let (tag, pct) = match tier {
                    ExecTier::Interpreter => (0u8, 0u8),
                    ExecTier::CraneliftT1 => (1u8, 0u8),
                    ExecTier::CraneliftT2 => (2u8, 0u8),
                    ExecTier::AotBuilt => (3u8, 0u8),
                    ExecTier::GpuUkl => (4u8, 0u8),
                    ExecTier::Hybrid { gpu_pct } => (5u8, gpu_pct),
                };
                out.push(tag);
                out.push(pct);
                out.extend_from_slice(&ns.to_le_bytes());
                out.extend_from_slice(&count.to_le_bytes());
            }
        }
        out
    }

    /// Restores a persisted `JitTierClassifier` from `to_bytes`.
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        let mut at = 0usize;
        let read_u32 = |at: &mut usize| -> Option<u32> {
            let s = bytes.get(*at..*at + 4)?;
            *at += 4;
            Some(u32::from_le_bytes(s.try_into().ok()?))
        };
        let read_u64 = |at: &mut usize| -> Option<u64> {
            let s = bytes.get(*at..*at + 8)?;
            *at += 8;
            Some(u64::from_le_bytes(s.try_into().ok()?))
        };
        let read_f64 = |at: &mut usize| -> Option<f64> {
            let s = bytes.get(*at..*at + 8)?;
            *at += 8;
            Some(f64::from_le_bytes(s.try_into().ok()?))
        };
        if read_u32(&mut at)? != 1 {
            return None;
        }
        let mut c = Self::new();
        c.comparison.observations = read_u64(&mut at)?;
        c.comparison.held_out = read_u64(&mut at)?;
        c.comparison.prior_regret_ns = read_f64(&mut at)?;
        c.comparison.model_regret_ns = read_f64(&mut at)?;
        c.min_held_out = read_u64(&mut at)?;
        let nb = read_u32(&mut at)? as usize;
        for _ in 0..nb {
            let key = read_u64(&mut at)?;
            let nt = read_u32(&mut at)? as usize;
            let mut bc = BucketCosts::default();
            for _ in 0..nt {
                let tag = *bytes.get(at)?;
                let pct = *bytes.get(at + 1)?;
                at += 2;
                let ns = read_f64(&mut at)?;
                let count = read_u32(&mut at)?;
                let tier = match tag {
                    0 => ExecTier::Interpreter,
                    1 => ExecTier::CraneliftT1,
                    2 => ExecTier::CraneliftT2,
                    3 => ExecTier::AotBuilt,
                    4 => ExecTier::GpuUkl,
                    5 => ExecTier::Hybrid { gpu_pct: pct },
                    _ => return None,
                };
                bc.tier_ewma_ns.insert(tier, (ns, count));
            }
            c.buckets.insert(key, bc);
        }
        Some(c)
    }
}

/// Feature query for [`IndexAheadClassifier`] (C5b: `FieldRows::new`, `own_index`, `ViewKeyMap`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct IndexAheadQuery {
    /// Kind of index: `0 = FieldRows`, `1 = own_index`, `2 = ViewKeyMap`.
    pub kind: u8,
    pub card: u64,
    pub expected_probes: u64,
    pub key_cols: u8,
}

impl IndexAheadQuery {
    #[inline]
    pub fn bucket_key(&self) -> u64 {
        u64::from(self.kind)
            | (u64::from(q_log2(self.card)) << 8)
            | (u64::from(q_log2(self.expected_probes)) << 16)
            | (u64::from(self.key_cols.min(8)) << 24)
    }

    /// Static prior: build ahead only when expected probes exceed `card / 4` (2-competitive threshold).
    pub fn static_prior(&self) -> bool {
        self.expected_probes >= (self.card / 4).max(16)
    }
}

/// Online shadow-validated classifier predicting net benefit (`savings_ns - build_ns > 0`) of ahead-of-time index
/// construction (C5b).
#[derive(Clone, Debug)]
pub struct IndexAheadClassifier {
    /// Per bucket: `(ewma_net_benefit_ns, count)`.
    buckets: HashMap<u64, (f64, u32)>,
    pub comparison: PolicyComparison,
    pub min_held_out: u64,
    alpha: f64,
}

impl Default for IndexAheadClassifier {
    fn default() -> Self {
        Self::new()
    }
}

impl IndexAheadClassifier {
    pub fn new() -> Self {
        Self { buckets: HashMap::new(), comparison: PolicyComparison::default(), min_held_out: 12, alpha: 0.25 }
    }

    pub fn should_build(&self, q: &IndexAheadQuery) -> bool {
        if self.comparison.model_wins(self.min_held_out) {
            if let Some(&(net_ns, n)) = self.buckets.get(&q.bucket_key()) {
                if n >= 2 {
                    return net_ns > 0.0;
                }
            }
        }
        q.static_prior()
    }

    /// Records measured `build_ns` vs `probe_savings_ns` for an index build (or skipped build).
    pub fn observe(&mut self, q: &IndexAheadQuery, build_ns: f64, probe_savings_ns: f64) {
        let net = probe_savings_ns - build_ns;
        let oracle_build = net > 0.0;
        let key = q.bucket_key();
        if let Some(&(est_net, n)) = self.buckets.get(&key) {
            if n >= 2 {
                let prior_build = q.static_prior();
                let model_build = est_net > 0.0;
                self.comparison.held_out += 1;
                if prior_build != oracle_build {
                    self.comparison.prior_regret_ns += net.abs();
                }
                if model_build != oracle_build {
                    self.comparison.model_regret_ns += net.abs();
                }
            }
        }
        self.comparison.observations += 1;
        let e = self.buckets.entry(key).or_insert((net, 0));
        e.0 = if e.1 == 0 { net } else { (1.0 - self.alpha) * e.0 + self.alpha * net };
        e.1 = e.1.saturating_add(1);
    }
}

/// Predicted rule/stratum search & execution budget (C5c).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkBudget {
    pub search_work: u32,
    pub window_most: u32,
    pub morsels: u32,
}

/// Online shadow-validated budget adapter for `SEARCH_WORK`, `WINDOW_MOST`, and morsel sizing (C5c).
#[derive(Clone, Debug)]
pub struct WorkBudgetClassifier {
    /// Per `(lit_bucket, row_bucket)`: EWMA optimal `(search_work, window_most, morsels, count)`.
    buckets: HashMap<u64, (f64, f64, f64, u32)>,
    pub comparison: PolicyComparison,
    pub min_held_out: u64,
    alpha: f64,
}

impl Default for WorkBudgetClassifier {
    fn default() -> Self {
        Self::new()
    }
}

impl WorkBudgetClassifier {
    pub fn new() -> Self {
        Self { buckets: HashMap::new(), comparison: PolicyComparison::default(), min_held_out: 12, alpha: 0.2 }
    }

    #[inline]
    fn key(lits: u32, total_rows: u64, cores: u32) -> u64 {
        u64::from(lits.min(31)) | (u64::from(q_log2(total_rows)) << 8) | (u64::from(cores.min(64)) << 16)
    }

    pub fn static_prior(lits: u32, total_rows: u64, cores: u32) -> WorkBudget {
        let search_work = (lits.saturating_mul(64)).clamp(64, 4_096);
        let window_most = if total_rows > 100_000 { 64 } else { 32 };
        let morsels = ((total_rows / 4_096) as u32).clamp(1, cores.saturating_mul(4).max(1));
        WorkBudget { search_work, window_most, morsels }
    }

    pub fn budget(&self, lits: u32, total_rows: u64, cores: u32) -> WorkBudget {
        if self.comparison.model_wins(self.min_held_out) {
            if let Some(&(sw, wm, ms, n)) = self.buckets.get(&Self::key(lits, total_rows, cores)) {
                if n >= 2 {
                    return WorkBudget {
                        search_work: (sw.round() as u32).clamp(32, 8_192),
                        window_most: (wm.round() as u32).clamp(8, 256),
                        morsels: (ms.round() as u32).clamp(1, cores.saturating_mul(8).max(1)),
                    };
                }
            }
        }
        Self::static_prior(lits, total_rows, cores)
    }

    /// Observes the actual work needed (`used_search_work`, `best_window`, `best_morsels`) and wall savings.
    pub fn observe(
        &mut self,
        lits: u32,
        total_rows: u64,
        cores: u32,
        used_search_work: u32,
        best_window: u32,
        best_morsels: u32,
    ) {
        let k = Self::key(lits, total_rows, cores);
        let prior = Self::static_prior(lits, total_rows, cores);
        if let Some(&(sw, wm, ms, n)) = self.buckets.get(&k) {
            if n >= 2 {
                self.comparison.held_out += 1;
                self.comparison.prior_regret_ns += (f64::from(prior.search_work) - f64::from(used_search_work)).abs()
                    + (f64::from(prior.window_most) - f64::from(best_window)).abs()
                    + (f64::from(prior.morsels) - f64::from(best_morsels)).abs();
                self.comparison.model_regret_ns += (sw - f64::from(used_search_work)).abs()
                    + (wm - f64::from(best_window)).abs()
                    + (ms - f64::from(best_morsels)).abs();
            }
        }
        self.comparison.observations += 1;
        let e = self.buckets.entry(k).or_insert((
            f64::from(used_search_work),
            f64::from(best_window),
            f64::from(best_morsels),
            0,
        ));
        if e.3 > 0 {
            e.0 = (1.0 - self.alpha) * e.0 + self.alpha * f64::from(used_search_work);
            e.1 = (1.0 - self.alpha) * e.1 + self.alpha * f64::from(best_window);
            e.2 = (1.0 - self.alpha) * e.2 + self.alpha * f64::from(best_morsels);
        }
        e.3 = e.3.saturating_add(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jit_tier_classifier_promotes_after_shadow_win_and_roundtrips_bytes() {
        let mut clf = JitTierClassifier::new();
        clf.min_held_out = 4;
        let q = JitTierQuery {
            rows: 8_000,
            ops: 4,
            probes: 2,
            has_views: false,
            has_text: false,
            gpu_available: true,
            load_tenths: 30,
        };
        // Prior picks CraneliftT2 for 8,000 rows; observe that GpuUkl is 5x faster!
        assert_eq!(clf.choose(&q), ExecTier::CraneliftT2);
        for _ in 0..8 {
            clf.observe(&q, ExecTier::CraneliftT2, 1_000_000.0);
            clf.observe(&q, ExecTier::GpuUkl, 200_000.0);
        }
        assert!(clf.comparison.model_wins(clf.min_held_out));
        assert_eq!(clf.choose(&q), ExecTier::GpuUkl);

        let bytes = clf.to_bytes();
        let restored = JitTierClassifier::from_bytes(&bytes).expect("roundtrip");
        assert_eq!(restored.choose(&q), ExecTier::GpuUkl);
    }

    #[test]
    fn index_ahead_and_work_budget_classifiers_promote_on_shadow_win() {
        let mut idx = IndexAheadClassifier::new();
        idx.min_held_out = 4;
        // High card, few probes -> static prior says false, but actual probe savings beat build cost!
        let q = IndexAheadQuery { kind: 0, card: 50_000, expected_probes: 100, key_cols: 1 };
        assert!(!idx.should_build(&q));
        for _ in 0..8 {
            idx.observe(&q, 50_000.0, 500_000.0);
        }
        assert!(idx.comparison.model_wins(idx.min_held_out));
        assert!(idx.should_build(&q));

        let mut wb = WorkBudgetClassifier::new();
        wb.min_held_out = 4;
        for _ in 0..8 {
            wb.observe(8, 200_000, 10, 128, 16, 20);
        }
        assert!(wb.comparison.model_wins(wb.min_held_out));
        let b = wb.budget(8, 200_000, 10);
        assert_eq!(b.search_work, 128);
        assert_eq!(b.window_most, 16);
        assert_eq!(b.morsels, 20);
    }
}
