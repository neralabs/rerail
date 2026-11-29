//! A launch's runs' chains of stage records (`rerail_ukl_rust::join_program::records`), read in place: what a class's
//! parts are set up from, and the rows the program left in each run's last table (the class's oracle).

use rerail_ukl_rust::join_program::{Record, Stage, item_kind_name};

/// A run's stage records, first to last: each one's `in_slot` the one before's `out_slot`.
pub struct Chain {
    pub records: Vec<Record>,
}

impl Chain {
    /// The stage record `k`.
    pub fn stage(&self, k: usize) -> &Stage {
        // SAFETY: a record's stage, in the launch's buffers, which the `Loaded` it came from holds.
        unsafe { &*self.records[k].stage }
    }

    /// The rows its last stage left (its `out_slot`'s table): each row's `width` values.
    pub fn out_rows(&self) -> (usize, Vec<i64>) {
        self.rows_of(self.records.len() - 1)
    }

    /// The slots its first `upto` stages bind, in order.
    pub fn bound(&self, upto: usize) -> Vec<usize> {
        let mut b = std::collections::BTreeSet::new();
        for k in 0..upto {
            let s = self.stage(k);
            b.extend(s.bind_slot[..s.nbinds.min(16) as usize].iter().map(|&x| x as usize));
            if s.mode == 6 {
                b.insert(s.bind_slot[0] as usize);
            }
        }
        b.into_iter().collect()
    }

    /// The rows stage `k` left (its `out_slot`'s table): each row's `width` values.
    pub fn rows_of(&self, k: usize) -> (usize, Vec<i64>) {
        let r = &self.records[k];
        let s = self.stage(k);
        let w = width(s);
        // SAFETY: the launch's totals and the stage's rows out, `cap_out` rows a column.
        let n = unsafe { *r.totals.add(s.out_slot as usize) }.min(s.cap_out) as usize;
        let mut rows = Vec::with_capacity(n * w);
        for t in 0..n {
            for k in 0..w {
                rows.push(unsafe { *r.o.add(k * s.cap_out as usize + t) });
            }
        }
        (w, rows)
    }
}

/// A stage's rows' width: its slots, and its binds' slots past them.
pub fn width(s: &Stage) -> usize {
    let binds = s.bind_slot[..s.nbinds.min(16) as usize].iter().map(|&b| b as usize + 1).max().unwrap_or(0);
    (s.nslots as usize).max(binds)
}

/// `records`' chains. Slots are numbered within a run (two runs' stages share slot numbers, each its own tables), so a
/// record's rows in are those of the latest record before it (in job order) whose table out is its table in; a chain
/// begins at a record none feeds and follows each one to the first record it feeds.
pub fn chains(mut records: Vec<Record>) -> Vec<Chain> {
    records.sort_by_key(|r| r.job);
    let feeder: Vec<Option<usize>> = (0..records.len()).map(|i| (0..i).rev().find(|&j| records[j].o == records[i].l)).collect();
    let mut left: Vec<Option<Record>> = records.into_iter().map(Some).collect();
    let mut out = Vec::new();
    for i in 0..left.len() {
        if feeder[i].is_some() || left[i].is_none() {
            continue;
        }
        let (mut c, mut at) = (vec![left[i].take().expect("taken once")], i);
        while let Some(n) = (at + 1..left.len()).find(|&n| feeder[n] == Some(at) && left[n].is_some()) {
            c.push(left[n].take().expect("taken once"));
            at = n;
        }
        out.push(Chain { records: c });
    }
    out
}

/// A record's line: its kind and the stage's fields a part's setup reads.
pub fn line(r: &Record) -> String {
    // SAFETY: as `Chain::stage`'s.
    let s = unsafe { &*r.stage };
    let n = |k: u32, m: usize| k.min(m as u32) as usize;
    let keys: Vec<String> = (0..n(s.nkeys, 8)).map(|i| match s.key_kind[i] {
        1 => format!("slot{}=r{}", s.key_slot[i], s.key_rcol[i]),
        _ => format!("{}=r{}", s.key_const[i], s.key_rcol[i]),
    }).collect();
    let tests: Vec<String> = (0..n(s.ntests, 8)).map(|i| format!("r{}=r{}", s.test_a[i], s.test_b[i])).collect();
    let binds: Vec<String> = (0..n(s.nbinds, 16)).map(|b| format!("{}<-{}:{}", s.bind_slot[b], ["col", "par", "rget", "arith"].get(s.bind_kind[b] as usize).unwrap_or(&"?"), s.bind_idx[b])).collect();
    let cols: Vec<String> = (0..n(s.ncols, 16)).map(|k| format!("{}{}{}", if s.col_kind[k] == 0 { "r" } else { "s" }, s.col_idx[k], if s.col_doc[k] != 0 { ">>32" } else { "" })).collect();
    let pars: Vec<String> = (0..n(s.nparams, 16)).map(|k| if s.par_kind[k] == 0 { format!("{}", s.par_const[k]) } else { format!("s{}{}", s.par_slot[k], if s.par_doc[k] != 0 { ">>32" } else { "" }) }).collect();
    let ops: Vec<String> = (0..n(s.nops, 64)).map(|x| format!("{:?}", s.ops[x])).collect();
    // SAFETY: the launch's totals.
    let (tin, tout) = unsafe { (*r.totals.add(s.in_slot as usize), *r.totals.add(s.out_slot as usize)) };
    // The relation it probes or scans, where it has one: its own rows, those it reads by id, its chain.
    let rel = if s.mode == 0 || s.mode == 1 || s.mode == 2 || s.mode == 4 || r.kind == 10 {
        if r.r.is_null() || s.r_view != 0 || s.v_has != 0 {
            String::new()
        } else {
            // SAFETY: its descriptor, at `r_at` in its block (`rel_get`'s).
            let rel = unsafe { &*(r.r.add(s.r_at as usize) as *const rerail_blocks::relation::Relation) };
            // A small relation's rows, and its indexes' shapes: what a difference on a few rows is read from.
            let small = if rel.len_all() <= 4 && !rel.continues() {
                let rows: Vec<Vec<i64>> = (0..rel.rows.len()).map(|id| (0..rel.arity as usize).map(|c| rel.get(id, c)).collect()).collect();
                let ixs: Vec<String> = rel.indexes.as_slice().iter().filter(|ix| ix.ncols > 0).map(|ix| format!("key {:?} ordered {} buckets {:?} rows {:?} marks {:x?} mask {} from {} state {}", &ix.key[..ix.ncols.min(8) as usize], ix.ordered, ix.offs.as_slice(), ix.rows.as_slice(), ix.marks.as_slice(), ix.mask, ix.from, ix.state)).collect();
                format!(" rows {rows:?} indexes [{}]", ixs.join("; "))
            } else {
                String::new()
            };
            format!(" rel own {} all {} continues {} far {} dead {}{small}", rel.rows.len(), rel.len_all(), rel.continues(), rel.far_base(), s.r_dead != 0)
        }
    } else {
        String::new()
    };
    format!(
        "job {} {} mode {} slots {} in {}({tin}) out {}({tout}) cap {}/{} nr {} r_from {} r_len {} index {} view {} parent {} has {} nset {} screen {} last {} counter {} agg {:?}{rel}\n    key0 {} {} {} bind0 {}\n    keys [{}] tests [{}] cols [{}] params [{}] binds [{}] passed {:?} outputs {:?}\n    ops [{}]",
        r.job, item_kind_name(r.kind as usize), s.mode, s.nslots, s.in_slot, s.out_slot, s.cap_in, s.cap_out, s.nr, s.r_from, s.r_len, s.r_index, s.r_view, s.v_parent, s.v_has, s.v_nset, s.screen, s.last as i32, s.counter as i32, s.agg, s.key_kind[0], s.key_slot[0], s.key_const[0], s.bind_slot[0],
        keys.join(" "), tests.join(" "), cols.join(" "), pars.join(" "), binds.join(" "), &s.passed[..n(s.npassed, 16)], &s.outputs[..n(s.noutputs, 16)], ops.join(" ")
    )
}

impl crate::Loaded {
    /// Its launch's stage records (`records`), read in its buffers where the lab placed them.
    pub fn records(&self) -> Vec<Record> {
        let items = self.wave.regions.iter().find(|r| r.role == "items").map_or(0, |r| r.len / 16);
        let argv: Vec<*const u8> = self.binds_argv();
        // SAFETY: the program's buffers' addresses where the lab placed them, its items region `items` long.
        unsafe { rerail_ukl_rust::join_program::records(argv.as_ptr(), items) }
    }

    /// Its launch's runs' chains (`chains`).
    pub fn chains(&self) -> Vec<Chain> {
        chains(self.records())
    }
}
