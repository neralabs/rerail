//! What the process keeps of each program it runs, by the program's key (decision 0786): its combined program, its
//! prepared program, and its plans' choices (`PROGRAMS_KEPT`).

/// How many programs the process keeps combined, prepared and planned (`combine_version`, `keep_prepared`,
/// `choices::keep`): every program a resident session's check runs (decision 0727), its phases' and its constants' runs
/// among them, so that a check after an edit combines, prepares and plans none again. At 32 and 16 the Python pack's
/// check, about 60 programs, cleared them at every check (decision 0728); at 128 the four TypeScript-tree packs', 163
/// programs, did. Past the bound, a program the latest check did not use goes, else the new one is not kept
/// (`ProgramsKept`, decision 0786).
pub const PROGRAMS_KEPT: usize = 256;

/// The checks begun in this process, in any of its sessions (`check`, `batch_begins`): what the process keeps of each
/// program it ran (`ProgramsKept`) goes first where no check has used it since the latest began.
static CHECKS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// The checks begun in this process so far (`CHECKS`).
pub fn checks() -> u64 {
    CHECKS.load(std::sync::atomic::Ordering::Relaxed)
}

/// Records that a check of a session began (`PhaseExportsInner::begin`).
pub fn check_begins() {
    CHECKS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

/// What the process keeps of each program it runs, by the program's key, at most `bound` of them (decision 0786): its
/// combined program, its prepared program, its plans' choices (`PROGRAMS_KEPT`). A check runs its programs in
/// turn and the next check runs them all again, so a cache that let one go for each new one would hold none of them
/// when they came round (as one cleared whole past its bound did, at every check of a set of packs with more
/// programs than the bound). Past the bound, the program no check has used since the latest began and used longest
/// ago goes; where every one held was used in this check, the new one is not kept.
pub struct ProgramsKept<V> {
    bound: usize,
    held: std::collections::HashMap<[u8; 32], (V, u64)>,
}

impl<V> Default for ProgramsKept<V> {
    fn default() -> Self {
        Self::new(PROGRAMS_KEPT)
    }
}

impl<V> ProgramsKept<V> {
    pub fn new(bound: usize) -> Self {
        ProgramsKept { bound, held: Default::default() }
    }

    /// What is kept for `key`, used in this check.
    pub fn used(&mut self, key: &[u8; 32]) -> Option<&mut V> {
        self.used_in(key, checks())
    }

    /// Keeps `value` for `key`, used in this check, where it fits (`ProgramsKept`).
    pub fn keep(&mut self, key: [u8; 32], value: V) {
        self.keep_in(key, value, checks());
    }

    fn used_in(&mut self, key: &[u8; 32], check: u64) -> Option<&mut V> {
        let (value, used) = self.held.get_mut(key)?;
        *used = check;
        Some(value)
    }

    fn keep_in(&mut self, key: [u8; 32], value: V, check: u64) {
        if !self.held.contains_key(&key) && self.held.len() >= self.bound {
            let Some(oldest) = self.held.iter().filter(|(_, (_, used))| *used < check).min_by_key(|(_, (_, used))| *used).map(|(k, _)| *k) else {
                return;
            };
            self.held.remove(&oldest);
        }
        self.held.insert(key, (value, check));
    }

    pub fn get(&self, key: &[u8; 32]) -> Option<&V> {
        self.held.get(key).map(|(value, _)| value)
    }

    pub fn keys(&self) -> impl Iterator<Item = &[u8; 32]> {
        self.held.keys()
    }

    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.held.values().map(|(value, _)| value)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&[u8; 32], &V)> {
        self.held.iter().map(|(key, (value, _))| (key, value))
    }

    pub fn clear(&mut self) {
        self.held.clear();
    }
}

#[cfg(test)]
mod programs_kept_tests {
    use super::ProgramsKept;

    /// Past its bound, what the process keeps per program holds the programs its checks ran first (decision 0786).
    /// Cleared whole past the bound, it held none of a check's programs when the next check came round to them: a
    /// check of more programs than the bound combined, prepared and planned every one of them again.
    #[test]
    fn past_its_bound_the_programs_a_check_ran_first_stay() {
        let mut kept = ProgramsKept::new(3);
        let programs: Vec<[u8; 32]> = (0..5u8).map(|p| [p; 32]).collect();
        for check in 1..=3 {
            for (n, program) in programs.iter().enumerate() {
                if kept.used_in(program, check).is_none() {
                    kept.keep_in(*program, n, check);
                }
            }
        }
        let held: Vec<usize> = programs.iter().filter_map(|p| kept.used_in(p, 3).copied()).collect();
        assert_eq!(held, [0, 1, 2], "the first three, kept from the first check on");
        // A check that runs other programs lets go those no check has used since it began.
        kept.keep_in([9; 32], 9, 4);
        assert_eq!(kept.used_in(&[9; 32], 4), Some(&mut 9));
        assert_eq!(kept.iter().count(), 3);
    }
}
