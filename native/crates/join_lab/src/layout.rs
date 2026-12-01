//! The join program's records in a captured launch, as the device's program lays them out (`metal_join`'s `Stage`,
//! `Job`, `Item`; `join_stages.uglykl`): its items' kinds, its stages' records and the buffers each job reaches.
//! The lab reads them in place (`records`) to name a launch's parts and set its classes up (`chain`, `catalogue`).
#![allow(unsafe_op_in_unsafe_fn, clippy::missing_safety_doc)]

use rerail_reads::views::ViewDir;

// What an item runs (`Item::what >> 24`).
pub const PK_COPY: u32 = 1;
pub const PK_IX_KEY: u32 = 2;
pub const PK_RADIX_HIST: u32 = 3;
pub const PK_RADIX_SCATTER: u32 = 4;
pub const PK_IX_PLACE: u32 = 5;
pub const PK_IX_OFFS: u32 = 30;
pub const PK_IX_MARK: u32 = 31;
pub const PK_DEDUP_KEY: u32 = 32;
pub const PK_SET_PLACE: u32 = 33;
pub const PK_DEDUP_CLEAR: u32 = 6;
pub const PK_DEDUP_CLAIM: u32 = 7;
pub const PK_MAP: u32 = 8;
pub const PK_STAGE_COUNT: u32 = 9;
pub const PK_SCAN_COUNT: u32 = 10;
pub const PK_WITNESS_COUNT: u32 = 11;
pub const PK_ROW_TEXT: u32 = 12;
pub const PK_DEDUP_MARK: u32 = 13;
pub const PK_SCAN_SUMS: u32 = 14;
pub const PK_SCAN_TILES: u32 = 15;
pub const PK_STAGE_SCATTER: u32 = 16;
pub const PK_SCAN_SCATTER: u32 = 17;
pub const PK_ROW_SCATTER: u32 = 18;
pub const PK_DEDUP_SCATTER: u32 = 19;
pub const PK_LAT_HCLEAR: u32 = 20;
pub const PK_LAT_REHASH: u32 = 21;
pub const PK_LAT_CLEAR: u32 = 22;
pub const PK_LAT_CLAIM: u32 = 23;
pub const PK_LAT_BEST: u32 = 24;
pub const PK_LAT_MERGE: u32 = 25;
pub const PK_SUM: u32 = 26;
pub const PK_GATE: u32 = 27;
pub const PK_ROUND: u32 = 28;
pub const PK_SIZE: u32 = 29;

/// A stage's record, as the host lays it out (`metal_join::Stage`).
#[repr(C)]
pub struct Stage {
    pub key_const: [i64; 8],
    pub par_const: [i64; 16],
    pub r_at: u64,
    pub r_dead: u64,
    pub ops: [[u32; 4]; 64],
    pub mode: u32,
    pub nslots: u32,
    pub cap_in: u32,
    pub cap_out: u32,
    pub in_slot: u32,
    pub out_slot: u32,
    pub nr: u32,
    pub nkeys: u32,
    pub r_index: u32,
    pub ntests: u32,
    pub nops: u32,
    pub nparams: u32,
    pub nbinds: u32,
    pub npassed: u32,
    pub last: u32,
    pub counter: u32,
    pub key_kind: [u32; 8],
    pub key_slot: [u32; 8],
    pub key_rcol: [u32; 8],
    pub test_a: [u32; 8],
    pub test_b: [u32; 8],
    pub col_kind: [u32; 16],
    pub col_idx: [u32; 16],
    pub col_doc: [u32; 16],
    pub par_kind: [u32; 16],
    pub par_slot: [u32; 16],
    pub par_doc: [u32; 16],
    pub bind_slot: [u32; 16],
    pub bind_kind: [u32; 16],
    pub bind_idx: [u32; 16],
    pub passed: [u32; 16],
    pub outputs: [u32; 16],
    pub noutputs: u32,
    pub ncols: u32,
    pub agg: [u32; 2],
    pub arith: [[u32; 4]; 8],
    pub v_dir: *const ViewDir,
    pub r_view: u32,
    pub v_parent: u32,
    pub screen: u32,
    pub screen_at: u32,
    pub v_set: *const i64,
    pub v_has: u32,
    pub v_nset: u32,
    pub r_from: u32,
    pub r_len: u32,
}
const _: () = assert!(size_of::<Stage>() == 2352 && core::mem::offset_of!(Stage, ops) == 208);
const _: () = assert!(core::mem::offset_of!(Stage, arith) == 2176 && core::mem::offset_of!(Stage, v_dir) == 2304);

/// A job's buffers and words, as the host lays them out (`metal_join`'s job record).
#[repr(C)]
struct Job {
    l: *const i64,
    r: *const i64,
    totals: *mut u32,
    counters: *mut u32,
    o: *mut i64,
    a: *mut u32,
    d: *const u8,
    f: *const u8,
    w: [*const i64; 3],
    g: *const u8,
    s_: *mut u8,
    vc: *mut u8,
    v: *mut i64,
    h: *mut u32,
    s: *const Stage,
    ws: *const Stage,
    bs: *const Stage,
    dd: *const u8,
    p: *const u32,
    cnt: *const u32,
    // Its words (`JobWords`): base, n, kb, eb, l_at, o_at, v_at, h_at.
    at: [u32; 8],
    // The blocks the far bases of the relations it reads lie in (decision 0353 step 6, `far_of`): `rf` the stage's
    // `r`'s (a copy's or an index's, `l`'s), `wf` the witness probes'. Null: the relation's own block.
    rf: *const u8,
    wf: [*const u8; 3],
}
const _: () = assert!(size_of::<Job>() == 240);

#[repr(C)]
#[derive(Clone, core::marker::Copy)]
struct Item {
    what: u32,
    group: u32,
    phase: u32,
    seg: u32,
}

/// An item kind's name (`PK_*`, lower case), `?` for one the program has not.
pub fn item_kind_name(kind: usize) -> &'static str {
    match kind as u32 {
        PK_COPY => "copy",
        PK_IX_KEY => "ix_key",
        PK_RADIX_HIST => "radix_hist",
        PK_RADIX_SCATTER => "radix_scatter",
        PK_IX_PLACE => "ix_place",
        PK_IX_OFFS => "ix_offs",
        PK_IX_MARK => "ix_mark",
        PK_DEDUP_KEY => "dedup_key",
        PK_SET_PLACE => "set_place",
        PK_DEDUP_CLEAR => "dedup_clear",
        PK_DEDUP_CLAIM => "dedup_claim",
        PK_MAP => "map",
        PK_STAGE_COUNT => "stage_count",
        PK_SCAN_COUNT => "scan_count",
        PK_WITNESS_COUNT => "witness_count",
        PK_ROW_TEXT => "row_text",
        PK_DEDUP_MARK => "dedup_mark",
        PK_SCAN_SUMS => "scan_sums",
        PK_SCAN_TILES => "scan_tiles",
        PK_STAGE_SCATTER => "stage_scatter",
        PK_SCAN_SCATTER => "scan_scatter",
        PK_ROW_SCATTER => "row_scatter",
        PK_DEDUP_SCATTER => "dedup_scatter",
        PK_LAT_HCLEAR => "lat_hclear",
        PK_LAT_REHASH => "lat_rehash",
        PK_LAT_CLEAR => "lat_clear",
        PK_LAT_CLAIM => "lat_claim",
        PK_LAT_BEST => "lat_best",
        PK_LAT_MERGE => "lat_merge",
        PK_SUM => "sum",
        PK_GATE => "gate",
        PK_ROUND => "round",
        PK_SIZE => "size",
        _ => "?",
    }
}

/// A stage's record in a launch, and the buffers its job reaches there (the program's `Bufs`): what the join lab
/// sets a class's parts up from, read in place.
pub struct Record {
    /// The kind of its job's items (`item_kind_name`'s): a stage's count, a scan's, a witness's, a row text's, a map's.
    pub kind: u32,
    /// Its job's place in the launch's jobs.
    pub job: u32,
    pub stage: *const Stage,
    /// Its left rows (its `in_slot`'s table) and its rows out (its `out_slot`'s), each a column `cap_in` (`cap_out`)
    /// rows long.
    pub l: *const i64,
    pub o: *const i64,
    /// The relation it probes: its block, where `Stage::r_at` places its descriptor, and its chain's far base's.
    pub r: *const u8,
    pub rf: *const u8,
    /// The launch's tables' row counts, by slot.
    pub totals: *const u32,
    /// Its texts' symbols, arena and atoms (`Job::d`, `a`, `f`).
    pub d: *const u8,
    pub a: *const u32,
    pub f: *const u8,
    /// A witness's probes (`Stage::agg[0]` of them): each one's record and the blocks its relation and far base lie
    /// in (`Job::bs`, `w`, `wf`).
    pub witness: Vec<(*const Stage, *const u8, *const u8)>,
    /// A row text's automaton (`Job::g`) and its numbers (`P[1..5]`: its scratch's states, a test table's states,
    /// classes, start): none for another job.
    pub auto: Option<(*const u8, [u32; 4])>,
    /// A row text's rolling cache (`Job::vc`) and its id there (`P[5]`: a test's, or its text functions'); none for
    /// another job.
    pub kept: Option<(*const u8, u32)>,
}

/// The stage records of the launch whose buffers `argv` holds (`join_run`'s), each once, in its jobs' order: the jobs
/// of the first `items` items whose kind is a stage's.
///
/// # Safety
///
/// As `join_run`'s: `argv` the kernel's arguments, its items buffer at least `items` long.
pub unsafe fn records(argv: *const *const u8, items: usize) -> Vec<Record> {
    let buf = |i: usize| (*argv.add(i) as *const *mut u8).read_unaligned();
    let (jobs, its, counts) = (buf(0) as *const Job, buf(1) as *const Item, buf(8) as *mut u32);
    let mut seen = std::collections::BTreeMap::new();
    for i in 0..items {
        let it = *its.add(i);
        let (kind, x) = (it.what >> 24, it.what & 0xff_ffff);
        if matches!(kind, PK_STAGE_COUNT | PK_SCAN_COUNT | PK_WITNESS_COUNT | PK_ROW_TEXT | PK_MAP) {
            seen.entry(x).or_insert(kind);
        }
    }
    let arena = counts as *mut i64;
    seen.into_iter()
        .map(|(x, kind)| {
            let j = &*jobs.add(x as usize);
            let jw = |k: usize| core::ptr::addr_of!(j.at).cast::<u32>().add(k).read_volatile();
            let pick = |at: u32, own: *mut i64| if at != 0 { arena.add(at as usize - 1) } else { own };
            let witness = if kind == PK_WITNESS_COUNT { (0..(*j.s).agg[0].min(3) as usize).map(|k| (j.bs.add(k), j.w[k] as *const u8, j.wf[k])).collect() } else { Vec::new() };
            let auto = (kind == PK_ROW_TEXT && !j.g.is_null() && !j.p.is_null()).then(|| (j.g as *const u8, [1, 2, 3, 4].map(|k| *j.p.add(k))));
            let kept = (kind == PK_ROW_TEXT && !j.vc.is_null() && !j.p.is_null()).then(|| (j.vc as *const u8, *j.p.add(5)));
            Record { kind, job: x, stage: j.s, l: pick(jw(4), j.l as *mut i64), o: pick(jw(5), j.o), r: j.r as *const u8, rf: j.rf, totals: j.totals, d: j.d, a: j.a, f: j.f, witness, auto, kept }
        })
        .collect()
}
