//! A grammar's tier 1, its token pass and its long pass on the device (decision 0726): the programs Bitlex generates
//! (`bitlex_lex_rust`'s UKL), run from a file's bytes alone, in buffers kept from file to file.
//!
//! A run is nine launches in one command buffer (`PHASES`): tier 1's three (in the masks' shape CARRY, WRITE_G and
//! BASES), then the token pass and the long pass at once, with no barrier between them (`TOKENS_PHASE`), then tier 2's
//! B, the brackets (`<ukl/brackets.h>`: COUNT, CHECK; a thread a run of `Options::run` records), and Part 1, the walk
//! from every place (`<ukl/part1_run.h>`: WALK, SUM; a SIMD group a chunk of runs, a lane a run, by the step's
//! table). Runs are of records, never of bytes. The host
//! waits for the run and reads its pool's header: a file past its records' room, or its long tokens', runs again with
//! the room it says it needs (`Lex::done`). Every buffer a file uses is a part of one block (`Lexer::lay`); a batch's
//! files share it, each its row in the batch's table of places.
//!
//! The grammar's knowledge comes in as values (`Grammar`): its programs' text and the constants its generator emits
//! beside them. Nothing here knows a language.

use crate::Pod;
use crate::kernels::{Program, alloc, launch};
use crate::device::msg_words as msg;

/// What the device's passes take from a grammar: its generated programs and the constants emitted beside them (a
/// grammar's crate's, as `rerail_json_aot`'s).
#[derive(Clone, Copy, Debug)]
pub struct Grammar {
    /// Its kernels' prefix: `{name}_t1_carry`, `{name}_t2_tokens`, `{name}_t2_long`, ...
    pub name: &'static str,
    /// Tier 1's UKL (its three phases' kernels) and the token passes' (the token pass and the long pass).
    pub tier1: &'static str,
    pub tier2: &'static str,
    /// Its record types.
    pub types: usize,
    /// The masks' shape's 16-bit words a lane block (`bitlex_lex_rust`'s `w::put_mask`).
    pub slots: usize,
    /// The token-bearing types.
    pub bears: &'static [bool],
    /// The size past which a record is long (its `long N`).
    pub long: u32,
    /// A long piece's summary's words (`<ukl/long.h>`).
    pub long_sum_words: usize,
    /// Tier 1's lane carries' bits for "in a region" and "escaped" (the long pass's state at a chunk's start).
    pub lane_escaped: u32,
    pub lane_inside: u32,
    /// Tier 2's walk's places (`STEP_PLACES`): Part 1's lanes (`<ukl/part1_run.h>`).
    pub places: usize,
    /// The places a run is walked from at most (`STEP_REACH_MAX`): WALK's slots, each span's rows stored for SUM.
    pub reach: usize,
}

impl Grammar {
    /// The token-bearing types as bits, for the pool's header (word 7's top byte).
    fn bear_bits(&self) -> usize {
        self.bears.iter().enumerate().filter(|(_, b)| **b).map(|(t, _)| 1 << t).sum()
    }
}

/// How the passes run: the stored shape, the lanes' and spans' widths, and the measurements' knobs. `Default` is the
/// product's; `from_env` the tests' and measurements' (`RERAIL_T1_*`).
#[derive(Clone, Debug)]
pub struct Options {
    /// Tier 1's stored shape (`<ukl/warp.h>`'s `UKL_T1_SHAPE`): 2 each lane block's masks and ranks (CARRY, WRITE_G,
    /// BASES, then the token pass a thread a lane block), 0 the records' lists.
    pub shape: u32,
    /// A lane block's bytes (`<ukl/lane.h>`'s `UKL_LANE_BITS`): 16, 32 or 64.
    pub lane_bytes: usize,
    /// A tier 1 thread's blocks of 64 bytes: a SIMD group's spans a chunk.
    pub span: usize,
    /// Tier 2's spans' records (B's and Part 1's, `<ukl/brackets.h>`'s `UKL_B_RUN`): a SIMD group's spans a chunk.
    pub run: usize,
    /// The size past which a record is long: the grammar's where `None`.
    pub long: Option<u32>,
    /// The long pass's form: the file's where `None` (`Lexer::long_group`), else a SIMD group a piece (`true`) or a
    /// thread (`false`).
    pub group: Option<bool>,
    /// Shape 0's WRITE kernel: `write` a span a lane, `write_g` the SIMD group's, `write_l` a span a lane through its
    /// ring.
    pub write: &'static str,
    /// The masks' shape's tokens a type at a time (else each record in order).
    pub by_type: bool,
    /// Tier 1's other defines: the measurements' knobs (`UKL_T1_RESIDENT`, `UKL_T1_UNI`, ...).
    pub defines: Vec<(&'static str, String)>,
}

impl Default for Options {
    fn default() -> Options {
        Options { shape: 2, lane_bytes: 16, span: 2, run: 32, long: None, group: None, write: "write", by_type: true, defines: Vec::new() }
    }
}

impl Options {
    /// The default, each knob a measurement's where its variable is set: `RERAIL_T1_SHAPE`, `RERAIL_T1_BITS`,
    /// `RERAIL_T1_SPAN`, `RERAIL_T2_RUN`, `RERAIL_T1_LONG`, `RERAIL_T1_WRITE` (`g`, `l`), `RERAIL_T2_BY_TYPE`; and tier 1's defines
    /// `RERAIL_T1_RESIDENT` (the threads resident on a core), `RERAIL_T1_SMEM_SPILL` (CUDA's spills into shared
    /// memory), `RERAIL_T1_UNI` (WRITE_G's uniform words: 0 registers, 1 the group's block, 2 packed across the
    /// lanes), `RERAIL_T1_RC` (those recomputed), `RERAIL_T1_WG_WRITE=0` (its stores off), `RERAIL_T1_BALLOT` (the
    /// classes a byte a lane, by ballots), `RERAIL_T1_STAGE=0` (its stores each lane's in place); and tier 2's
    /// `RERAIL_P2D_KW` and `RERAIL_P2D_ROOM` (Part 2b's deferred cells' words of children's bits, and words used: fewer
    /// walks runs again, the tests' way to reach the re-walk), `RERAIL_P2_IMG_ROWS` (the walk's write image's rows: 0
    /// stores each cell where it lies).
    pub fn from_env() -> Options {
        let var = |v: &str| std::env::var(v).ok();
        let num = |v: &str| var(v).and_then(|x| x.parse().ok());
        let mut o = Options::default();
        o.shape = num("RERAIL_T1_SHAPE").unwrap_or(o.shape as usize) as u32;
        o.lane_bytes = num("RERAIL_T1_BITS").unwrap_or(o.lane_bytes);
        o.span = num("RERAIL_T1_SPAN").unwrap_or(o.span);
        o.run = num("RERAIL_T2_RUN").unwrap_or(o.run);
        o.long = num("RERAIL_T1_LONG").map(|l| l as u32);
        o.write = match var("RERAIL_T1_WRITE").as_deref() {
            Some("g") => "write_g",
            Some("l") => "write_l",
            _ => "write",
        };
        o.by_type = var("RERAIL_T2_BY_TYPE").is_none_or(|v| v != "0");
        for (env, define) in [("RERAIL_T1_RESIDENT", "UKL_T1_RESIDENT"), ("RERAIL_T1_UNI", "UKL_T1_UNI"), ("RERAIL_T1_RC", "UKL_T1_RC"), ("RERAIL_T1_WG_WRITE", "UKL_T1_WG_WRITE"), ("RERAIL_T1_BALLOT", "UKL_L_BALLOT"), ("RERAIL_T1_STAGE", "UKL_T1_STAGE"), ("RERAIL_P1_PROBE", "UKL_P1_PROBE"), ("RERAIL_P1_LOOKBACK", "UKL_P1_LOOKBACK"), ("RERAIL_C2_PROBE", "UKL_C2_PROBE"), ("RERAIL_P2D_KW", "UKL_P2D_KW"), ("RERAIL_P2D_ROOM", "UKL_P2D_ROOM"), ("RERAIL_P2_IMG_ROWS", "UKL_P2_IMG_ROWS")] {
            if let Some(v) = var(env) {
                o.defines.push((define, v));
            }
        }
        if var("RERAIL_T1_SMEM_SPILL").is_some() {
            o.defines.push(("UKL_T1_SMEM_SPILL", "1".into()));
        }
        o
    }
}

/// A grammar's passes on the device: its two programs, compiled for the options (each set of defines a program of its
/// own, compiled the first time it is asked for: `kernels::program_with`).
pub struct Lexer {
    pub grammar: Grammar,
    pub opts: Options,
    tier1: &'static Program,
    tier2: &'static Program,
    /// Tier 1's kernels, a phase each.
    kernels: [String; 3],
}

/// Part 2's phases (`<ukl/part2_run.h>`'s `UKL_P2_PH_*`): Part 2b, then Part 2c's two.
pub const PART2_PHASES: u32 = 3;
/// Part 2b's rare tokens' phase (`UKL_P2_PH_RARE`), launched after its rows in phase 0.
const PART2_RARE: u32 = 3;
/// Part 2b's fix-up (`UKL_P2_PH_FIX`), a thread a run, after the walk in phase 0.
const PART2_FIX: u32 = 4;
/// The re-walk's SIMD groups at most (the groups the fix-up lists, `ukl_p2_groups`): more than a GPU holds of the
/// walk's kernel at once (the GB10 768: 16 an SM, 48 SMs), so a file with many runs over walks them all at once.
const REWALK_GROUPS: usize = 4096;
/// The frames open at each chunk's start, found once before the walk (`UKL_P2_PH_STARTS`, `UKL_P2_PH_OPENERS`): each
/// chunk's levels placed, a thread a chunk; then each level's opener, a thread a level over a launch of at most
/// `REWALK_GROUPS`.
const PART2_STARTS: u32 = 5;
const PART2_OPENERS: u32 = 6;
/// Part 2b's lists' words (`<ukl/part2_run.h>`'s `UKL_P2_*`): the re-walk's count, the levels placed, their room, where
/// the chunks' rows and the levels start; the re-walk's groups from `REDO_LIST`; then the chunks' rows (`S_CW` words
/// each), the levels (`S_EW` each).
const REDO_LIST: usize = 5;
const S_CW: usize = 3;
const S_EW: usize = 3;
/// The levels' room, a chunk's: a chunk past it reads the tree for its levels, as without. 200 MB of ordinary JSON
/// places 2.7 a chunk (149,721 for 55,300 chunks), of short strings 1 (54,614).
const START_LEVELS: usize = 4;

impl Lexer {
    /// Part 2b and 2c (`<ukl/part2_run.h>`) of `lex`, its Part 1 run: its rows written into the writer's region `wt`
    /// (its state at the row's byte, its blocks made: `f16::Writer::make_blocks`), its side entries kept in the scratch
    /// `aux` from the row's word (`writer16::kept_init`'s, room for `room` entries), then placed; `rows` its row
    /// (`UKL_P2_ROW` words: the state's byte, the scratch's word, its nodes). Three launches: a thread a span, a thread
    /// a block (its side area made), a thread an entry kept (placed). A scratch past its room fails the writer
    /// (`writer16::kept_count` says the room the next run needs).
    #[allow(clippy::too_many_arguments)]
    pub fn part2(&self, q: &mut crate::device::ComputeQueue, kept: &mut Kept, lex: &Lex, wt: &crate::device::Buffer, aux: &crate::device::Buffer, rows: &crate::device::Buffer, nodes: usize, room: usize) {
        for phase in 0..PART2_PHASES {
            self.part2_phase(q, kept, lex, wt, aux, rows, nodes, room, phase);
        }
    }

    /// Part 2's phase `phase` (0: Part 2b, 1 and 2: Part 2c), as `part2`; a barrier after.
    #[allow(clippy::too_many_arguments)]
    pub fn part2_phase(&self, q: &mut crate::device::ComputeQueue, kept: &mut Kept, lex: &Lex, wt: &crate::device::Buffer, aux: &crate::device::Buffer, rows: &crate::device::Buffer, nodes: usize, room: usize, phase: u32) {
        let sw = crate::device::simd_width() as usize;
        // `lex`'s tier 1 row alone, as a batch of one.
        let file = kept.get("Part 2's file", 24);
        // SAFETY: no launch runs on these buffers while the host writes or reads them, and no other slice of them is live.
        unsafe { words_of(&file, 6).copy_from_slice(&words_of(&lex.table, 6 * (lex.row + 1))[6 * lex.row..]) };
        // Part 2b's lists: the SIMD groups the fix-up lists to be walked again, their count then each one (the re-walk
        // a launch of at most `REWALK_GROUPS`, each taking every so many of those listed); the frames open at each
        // chunk's start, a row a chunk and its levels.
        let (chunks, levels, level_room) = (REDO_LIST + lex.rchunks, REDO_LIST + lex.rchunks + S_CW * lex.rchunks, START_LEVELS * lex.rchunks);
        let redo = kept.get("Part 2b's lists", 4 * (levels + S_EW * level_room));
        if phase == 0 {
            // SAFETY: no launch runs on these buffers while the host writes or reads them, and no other slice of them is live.
            unsafe { words_of(&redo, REDO_LIST).copy_from_slice(&[0, 0, level_room as u32, chunks as u32, levels as u32]) };
        }
        // Part 2b a SIMD group 32 runs, its cells gathered and stored together (`<ukl/part2_walk.h>`), then its fix-up a
        // thread a run, the runs it lists walked again, its rare tokens a thread an entry kept (`UKL_P2_PH_RARE`); Part
        // 2c a thread a block, then a thread an entry.
        let launch = |q: &mut crate::device::ComputeQueue, kernel: &str, groups: usize, phase: u32| {
            crate::kernels::launch(q, self.tier2.function(&format!("{}_t2_{kernel}", self.grammar.name)).unwrap())
                .value("args", &BArgs { n: groups as u32, phase })
                .buffer("blk", &lex.src)
                .buffer("files", &file)
                .buffer("wt", wt)
                .buffer("aux", aux)
                .buffer("rows", rows)
                .buffer("redo", &redo)
                .run(&[groups as u64, 1], &[sw as u64, 1])
                .unwrap();
        };
        let rewalk = lex.rchunks.clamp(1, REWALK_GROUPS);
        match phase {
            // The frames open at each chunk's start, the walk (each run's cells but those on frames open at its start),
            // the fix-up (those, from the chunks' frames), the runs it listed walked again, the rare tokens.
            0 => {
                launch(q, "p2", lex.rchunks.div_ceil(sw), PART2_STARTS);
                q.memory_barrier();
                // The walk reads none of the chunks' frames: no barrier between.
                launch(q, "p2", rewalk, PART2_OPENERS);
                launch(q, "p2w", lex.rchunks, 0);
                q.memory_barrier();
                launch(q, "p2", lex.rchunks, PART2_FIX);
                q.memory_barrier();
                launch(q, "p2w", rewalk, 1);
                q.memory_barrier();
                launch(q, "p2", room.div_ceil(sw).max(1), PART2_RARE);
            }
            1 => launch(q, "p2", nodes.div_ceil(1024).max(1).div_ceil(sw), 1),
            _ => launch(q, "p2", room.div_ceil(sw).max(1), phase),
        }
        // Part 2c reads every run's marks and kept entries, each phase the one before's: the queue may run launches at
        // once.
        q.memory_barrier();
    }

    /// Tier 2's finish on the device (`<ukl/finish_run.h>`) for a file whose writer's region holds `region` bytes and
    /// whose tape has at most `most` blocks: its pool (the runner's header and the program's, the blocks' and the
    /// pieces' trees), arrivals, arrays and 16z's tape laid, the header set for a new run.
    /// Part 2b in structural form (`<ukl/part2_struct.h>`, decision 0726 §48), in place of phase 0's walk: the same
    /// cells and kept entries from the records' places by their siblings, sorts and scans, then the rare walk. `count`
    /// the file's records, `len` its bytes. Each step awaited (the library's launches keep no order of their own): the
    /// events' count read back. Returns the events.
    #[allow(clippy::too_many_arguments, clippy::too_many_lines)]
    pub fn part2_struct(&self, q: &mut crate::device::ComputeQueue, kept: &mut Kept, lex: &Lex, wt: &crate::device::Buffer, aux: &crate::device::Buffer, rows: &crate::device::Buffer, count: usize, len: usize, nodes: usize, room: usize) -> usize {
        // The host's view of a buffer's words (`crate::lex::words_of`'s contract): each step here is awaited before the
        // host reads or writes a buffer, and no two views of one buffer are live at once.
        #[allow(clippy::mut_from_ref)]
        fn words_of(b: &crate::device::Buffer, n: usize) -> &mut [u32] {
            // SAFETY: as above.
            unsafe { crate::lex::words_of(b, n) }
        }
        use crate::library::{radix_sort_pairs, scan_exclusive_u32, Sorted};
        let file = kept.get("Part 2's file", 24);
        words_of(&file, 6).copy_from_slice(&words_of(&lex.table, 6 * (lex.row + 1))[6 * lex.row..]);
        let r = count + 1;
        let w = |n: usize| 4 * (n + 1);
        let mut rec: Vec<crate::device::Buffer> = Vec::new();
        const NAMES: [&str; 16] = ["s2 rpos", "s2 rtok", "s2 lv", "s2 skey", "s2 sval", "s2 flag", "s2 segk", "s2 segh", "s2 rx", "s2 nn", "s2 ne", "s2 fd", "s2 ea", "s2 evv", "s2 tmp", "s2 hd"];
        for name in NAMES {
            rec.push(kept.get(name, w(r)));
        }
        words_of(&rec[15], 4).fill(0);
        let (tk, tv) = (kept.get("s2 tmp keys", w(r)), kept.get("s2 tmp values", w(r)));
        let run = |q: &mut crate::device::ComputeQueue, a: &[&crate::device::Buffer; 16], phase: u32, n: usize| {
            let mut l = crate::kernels::launch(q, self.tier2.function(&format!("{}_t2_s2", self.grammar.name)).unwrap())
                .value("args", &BArgs { n: n as u32, phase })
                .buffer("blk", &lex.src)
                .buffer("files", &file)
                .buffer("wt", wt)
                .buffer("aux", aux)
                .buffer("rows", rows);
            for (k, b) in a.iter().enumerate() {
                l = l.buffer(&format!("a{k}"), b);
            }
            l.run(&[n.div_ceil(64).max(1) as u64, 1], &[64, 1]).unwrap();
            let g = crate::device::gpu_seconds_awaited();
            q.flush().await_().unwrap_or_else(|e| panic!("Part 2b in structural form, phase {phase}: {e}"));
            if std::env::var_os("RERAIL_S2_STEPS").is_some() {
                eprintln!("    s2 phase {phase:2}: {:7.3} ms", 1e3 * (crate::device::gpu_seconds_awaited() - g));
            }
        };
        let done = |q: &mut crate::device::ComputeQueue| {
            let g = crate::device::gpu_seconds_awaited();
            q.flush().await_().unwrap_or_else(|e| panic!("Part 2b in structural form: {e}"));
            if std::env::var_os("RERAIL_S2_STEPS").is_some() {
                eprintln!("    s2 scan/sort: {:7.3} ms", 1e3 * (crate::device::gpu_seconds_awaited() - g));
            }
        };
        let base: [&crate::device::Buffer; 16] = std::array::from_fn(|k| &rec[k]);
        // Records, levels, the sort by level.
        run(q, &base, 0, len / 16 + 2);
        run(q, &base, 1, r);
        scan_exclusive_u32(q, &rec[2], &rec[3], r as u32).unwrap();
        done(q);
        run(q, &base, 11, r);
        // The keys' bits: an 8-bit pass a byte of the deepest level's.
        let bits = |v: u32| (32 - v.leading_zeros()).max(1).next_multiple_of(8);
        // The brackets alone, sorted by level: each one's kind after it; the records' places by the two before each.
        scan_exclusive_u32(q, &rec[5], &rec[5], r as u32).unwrap();
        done(q);
        let nb = words_of(&rec[5], r + 1)[r] as usize;
        run(q, &base, 12, r);
        let sorted = radix_sort_pairs::<u32>(q, &rec[7], &rec[9], &tk, &tv, nb as u32, bits(words_of(&rec[15], 4)[1])).unwrap();
        done(q);
        let sv = match sorted {
            Sorted::InPlace => &rec[9],
            _ => &tv,
        };
        let mut a = base;
        a[9] = sv;
        run(q, &a, 13, nb);
        scan_exclusive_u32(q, &rec[10], &rec[10], nb as u32).unwrap();
        done(q);
        run(q, &a, 14, nb);
        run(q, &a, 15, nb);
        run(q, &base, 16, r);
        if std::env::var_os("RERAIL_S2_STEPS").is_some() {
            eprintln!("    s2 brackets: {nb} of {r} records");
        }
        // Ops, their scans, the last ends.
        run(q, &base, 5, r);
        for buf in &rec[9..=12] {
            scan_exclusive_u32(q, buf, buf, r as u32).unwrap();
        }
        done(q);
        run(q, &base, 6, r);
        let e = words_of(&rec[10], r + 1)[r] as usize;
        let got_nodes = words_of(&rec[9], r + 1)[r] as usize;
        assert_eq!(got_nodes, nodes, "Part 2b in structural form: its nodes, Part 1's");
        // Events.
        let ev: Vec<crate::device::Buffer> = ["s2 ekey", "s2 eval", "s2 erec", "s2 einfo", "s2 enode", "s2 nstart", "s2 gflag", "s2 nr", "s2 gpar", "s2 ghead", "s2 inv"].iter().map(|n| kept.get(n, w(e.max(nodes)))).collect();
        let (etk, etv) = (kept.get("s2 tmp ekeys", w(e)), kept.get("s2 tmp evalues", w(e)));
        let mut a = base;
        (a[2], a[3], a[4], a[5], a[6], a[7]) = (&ev[0], &ev[1], &ev[2], &ev[3], &ev[4], &ev[5]);
        run(q, &a, 7, r);
        let sorted = radix_sort_pairs::<u32>(q, &ev[0], &ev[1], &etk, &etv, e as u32, bits(words_of(&rec[15], 4)[2])).unwrap();
        done(q);
        let (ek, evs) = match sorted {
            Sorted::InPlace => (&ev[0], &ev[1]),
            _ => (&etk, &etv),
        };
        let mut a = base;
        (a[2], a[3], a[4], a[5], a[6], a[7], a[9], a[10], a[11], a[12]) = (ek, evs, &ev[2], &ev[3], &ev[4], &ev[5], &ev[6], &ev[7], &ev[8], &ev[9]);
        a[14] = &ev[10];
        run(q, &a, 8, e);
        scan_exclusive_u32(q, &ev[6], &ev[6], e as u32).unwrap();
        scan_exclusive_u32(q, &ev[7], &ev[7], e as u32).unwrap();
        done(q);
        run(q, &a, 9, e);
        run(q, &a, 10, e);
        let bad = words_of(&rec[15], 1)[0];
        assert_eq!(bad, 0, "Part 2b in structural form: records whose places refused them");
        // The rare walk.
        let sw = crate::device::simd_width() as usize;
        let redo = kept.get("Part 2b's lists", 4 * (REDO_LIST + lex.rchunks + S_CW * lex.rchunks + S_EW * START_LEVELS * lex.rchunks));
        crate::kernels::launch(q, self.tier2.function(&format!("{}_t2_p2", self.grammar.name)).unwrap())
            .value("args", &BArgs { n: room.div_ceil(sw).max(1) as u32, phase: PART2_RARE })
            .buffer("blk", &lex.src)
            .buffer("files", &file)
            .buffer("wt", wt)
            .buffer("aux", aux)
            .buffer("rows", rows)
            .buffer("redo", &redo)
            .run(&[room.div_ceil(sw).max(1) as u64, 1], &[sw as u64, 1])
            .unwrap();
        done(q);
        e
    }

    /// Part 2b by chunks (`<ukl/part2_chunk.h>`, decision 0726 §49), in place of phase 0's walk: the records' starts
    /// and tokens' words (the structural form's REC), pass A (the frames each run leaves open), the frames open at each
    /// chunk's start, pass B (the cells), the rare walk. Each step awaited.
    #[allow(clippy::too_many_arguments)]
    pub fn part2_chunk(&self, q: &mut crate::device::ComputeQueue, kept: &mut Kept, lex: &Lex, wt: &crate::device::Buffer, aux: &crate::device::Buffer, rows: &crate::device::Buffer, count: usize, len: usize, room: usize) {
        // The host's view of a buffer's words (`crate::lex::words_of`'s contract): each step here is awaited before the
        // host reads or writes a buffer, and no two views of one buffer are live at once.
        #[allow(clippy::mut_from_ref)]
        fn words_of(b: &crate::device::Buffer, n: usize) -> &mut [u32] {
            // SAFETY: as above.
            unsafe { crate::lex::words_of(b, n) }
        }
        let sw = crate::device::simd_width() as usize;
        let file = kept.get("Part 2's file", 24);
        words_of(&file, 6).copy_from_slice(&words_of(&lex.table, 6 * (lex.row + 1))[6 * lex.row..]);
        let (chunks, levels, level_room) = (REDO_LIST + lex.rchunks, REDO_LIST + lex.rchunks + S_CW * lex.rchunks, START_LEVELS * lex.rchunks);
        let redo = kept.get("Part 2b's lists", 4 * (levels + S_EW * level_room));
        words_of(&redo, REDO_LIST).copy_from_slice(&[0, 0, level_room as u32, chunks as u32, levels as u32]);
        let r = count + 1;
        let (rpos, rtok, hd) = (kept.get("s2 rpos", 4 * (r + 1)), kept.get("s2 rtok", 4 * (r + 1)), kept.get("s2 hd", 16));
        words_of(&hd, 4).fill(0);
        let steps = std::env::var_os("RERAIL_S2_STEPS").is_some();
        let done = |q: &mut crate::device::ComputeQueue, what: &str| {
            let g = crate::device::gpu_seconds_awaited();
            q.flush().await_().unwrap_or_else(|e| panic!("Part 2b by chunks, {what}: {e}"));
            if steps {
                eprintln!("    c2 {what:10}: {:7.3} ms", 1e3 * (crate::device::gpu_seconds_awaited() - g));
            }
        };
        let mut l = crate::kernels::launch(q, self.tier2.function(&format!("{}_t2_s2", self.grammar.name)).unwrap())
            .value("args", &BArgs { n: (len / 16 + 2) as u32, phase: 0 })
            .buffer("blk", &lex.src)
            .buffer("files", &file)
            .buffer("wt", wt)
            .buffer("aux", aux)
            .buffer("rows", rows)
            .buffer("a0", &rpos)
            .buffer("a1", &rtok);
        for k in 2..16 {
            l = l.buffer(&format!("a{k}"), &hd);
        }
        l.run(&[(len / 16 + 2).div_ceil(64) as u64, 1], &[64, 1]).unwrap();
        done(q, "records");
        let c2 = |q: &mut crate::device::ComputeQueue, pass: u32| {
            crate::kernels::launch(q, self.tier2.function(&format!("{}_t2_c2", self.grammar.name)).unwrap())
                .value("args", &BArgs { n: lex.rchunks as u32, phase: pass })
                .buffer("blk", &lex.src)
                .buffer("files", &file)
                .buffer("wt", wt)
                .buffer("aux", aux)
                .buffer("rows", rows)
                .buffer("redo", &redo)
                .buffer("rpos", &rpos)
                .buffer("rtok", &rtok)
                .buffer("hd", &hd)
                .run(&[lex.rchunks as u64, 1], &[sw as u64, 1])
                .unwrap();
        };
        let p2 = |q: &mut crate::device::ComputeQueue, groups: usize, phase: u32| {
            crate::kernels::launch(q, self.tier2.function(&format!("{}_t2_p2", self.grammar.name)).unwrap())
                .value("args", &BArgs { n: groups as u32, phase })
                .buffer("blk", &lex.src)
                .buffer("files", &file)
                .buffer("wt", wt)
                .buffer("aux", aux)
                .buffer("rows", rows)
                .buffer("redo", &redo)
                .run(&[groups as u64, 1], &[sw as u64, 1])
                .unwrap();
        };
        c2(q, 0);
        done(q, "pass A");
        p2(q, lex.rchunks.div_ceil(sw), PART2_STARTS);
        q.memory_barrier();
        p2(q, lex.rchunks.clamp(1, REWALK_GROUPS), PART2_OPENERS);
        done(q, "starts");
        c2(q, 1);
        done(q, "pass B");
        p2(q, room.div_ceil(sw).max(1), PART2_RARE);
        done(q, "rare");
        assert_eq!(words_of(&hd, 1)[0], 0, "Part 2b by chunks: chunks refused");
    }

    pub fn fin_lay(&self, kept: &mut Kept, most: usize, region: usize) -> Fin {
        let most = most.max(1);
        // A tree's nodes of `n` leaves (`UKL_PH_NODES`), each a message of its width (`<ukl/phases_run.h>`): the blocks'
        // five words, the pieces' one. A leaf's sum is its thread's own words: no sums laid out (word 1 unused).
        let nodes = |n: usize| 2 * n + 40;
        let (tbv, tbs) = (FIN_H, 0);
        let (tzv, tzs) = (tbv + msg(5 * nodes(most)), 0);
        let words = tzv + msg(nodes(4 * most));
        let ms = nodes(4 * most);
        let zroom = region + 9 * 4 * most + 256;
        let pool = kept.get("the finish's pool", 4 * words);
        let meet = kept.meet("the finish's arrivals", 2 * ms);
        let arrays = kept.get("the finish's arrays", 4 * 40 * most);
        let z = kept.get("the finish's 16z tape", zroom);
        let row = kept.get("the finish's row", 4 * FIN_ROW);
        // SAFETY: no launch runs on these buffers while the host writes or reads them, and no other slice of them is live.
        unsafe { words_of(&row, FIN_ROW).fill(0) };
        // SAFETY: no launch runs on these buffers while the host writes or reads them, and no other slice of them is live.
        let h = unsafe { words_of(&pool, FIN_H) };
        h.fill(0);
        (h[0], h[1]) = (kept.next_epoch(), ms as u32);
        h[PH_H..PH_H + 6].copy_from_slice(&[most as u32, zroom as u32, tbv as u32, tbs as u32, tzv as u32, tzs as u32]);
        Fin { pool, meet, arrays, z, row, most, zroom }
    }

    /// The finish's phase `phase` (`UKL_FIN_PH_*`) for `lex`'s file, its writer's region `wt`; a barrier after.
    pub fn fin(&self, q: &mut crate::device::ComputeQueue, kept: &mut Kept, lex: &Lex, wt: &crate::device::Buffer, fin: &Fin, phase: u32) {
        let sw = crate::device::simd_width() as u64;
        let file = kept.get("the finish's file", 24);
        // SAFETY: no launch runs on these buffers while the host writes or reads them, and no other slice of them is live.
        unsafe { words_of(&file, 6).copy_from_slice(&words_of(&lex.table, 6 * (lex.row + 1))[6 * lex.row..]) };
        // Each phase's items by ticket: any grid is right; 16z's a SIMD group a piece.
        let group = phase >= FIN_ZKEY;
        let (name, groups, width) = if group { ("zfin", (4 * fin.most as u64 + 64).min(1024), sw) } else { ("fin", 256, 64) };
        crate::kernels::launch(q, self.tier2.function(&format!("{}_t2_{name}", self.grammar.name)).unwrap())
            .value("args", &BArgs { n: groups as u32, phase })
            .buffer("blk", &lex.src)
            .buffer("files", &file)
            .buffer("wt", wt)
            .buffer("pool", &fin.pool)
            .buffer("meet", &fin.meet)
            .buffer("arrays", &fin.arrays)
            .buffer("z", &fin.z)
            .buffer("rows", &fin.row)
            .run(&[groups, 1], &[width, 1])
            .unwrap();
        q.memory_barrier();
    }

    /// Each tier's defines under `opts`: tier 1's, then tier 2's.
    pub fn tier_defines(opts: &Options) -> [Vec<(&'static str, String)>; 2] {
        // A lane block's bytes are its masks' bits (`UKL_LANE_BITS`).
        let (shape, bits) = (opts.shape.to_string(), opts.lane_bytes.to_string());
        let mut d1 = vec![("UKL_LANE_BITS", bits.clone()), ("UKL_T1_SHAPE", shape.clone())];
        d1.extend(opts.defines.iter().map(|(k, v)| (*k, v.clone())));
        let by = if opts.by_type { "1" } else { "0" };
        // Tier 2's spans' records (B's stacks hold a span's opens).
        let mut d2 = vec![("UKL_T1_SHAPE", shape), ("UKL_T2_BY_TYPE", by.to_string()), ("UKL_B_RUN", format!("{}u", opts.run)), ("UKL_LANE_BITS", bits)];
        d2.extend(opts.defines.iter().map(|(k, v)| (*k, v.clone())));
        [d1, d2]
    }

    pub fn new(grammar: Grammar, opts: Options) -> Result<Lexer, String> {
        let [d1, d2] = Self::tier_defines(&opts);
        fn borrowed<'a>(d: &'a [(&'static str, String)]) -> Vec<(&'static str, &'a str)> {
            d.iter().map(|(k, v)| (*k, v.as_str())).collect()
        }
        let tier1 = crate::kernels::program_with(&format!("{}_tier1.uglykl", grammar.name), grammar.tier1, &borrowed(&d1))?;
        let tier2 = crate::kernels::program_with(&format!("{}_tier2.uglykl", grammar.name), grammar.tier2, &borrowed(&d2))?;
        let n = grammar.name;
        let kernels = if opts.shape == 2 { [format!("{n}_t1_carry"), format!("{n}_t1_write_g"), format!("{n}_t1_bases")] } else { [format!("{n}_t1_carry"), format!("{n}_t1_count"), format!("{n}_t1_{}", opts.write)] };
        Ok(Lexer { grammar, opts, tier1, tier2, kernels })
    }

    /// Its programs: tier 1's, and the token passes'.
    pub fn tier1(&self) -> &'static Program {
        self.tier1
    }
    pub fn tier2(&self) -> &'static Program {
        self.tier2
    }

    /// Tier 1's kernel of phase `phase` (0 to 2).
    pub fn kernel(&self, phase: usize) -> &str {
        &self.kernels[phase]
    }

    /// The size past which a record is long.
    pub fn long_size(&self) -> u32 {
        self.opts.long.unwrap_or(self.grammar.long)
    }

    /// Whether a file of `chunks` chunks has its long records' pieces walked a SIMD group a piece (`<ukl/lex_pool.h>`'s
    /// `UKL_LONG_FORM`): where it has at most `LONG_GROUP_CHUNKS`, unless the options say.
    pub fn long_group(&self, chunks: usize) -> bool {
        self.opts.group.unwrap_or(chunks <= LONG_GROUP_CHUNKS)
    }

    /// The long records' state's words (`<ukl/lex_pool.h>`): its header, each chunk's eight, each long record's work,
    /// the pieces' summaries (two places a chunk), the shared records' list (a word a record at most).
    fn long_state_words(&self, chunks: usize, longs: usize) -> usize {
        16 + 8 * chunks + (LONG_WORK_WORDS + 1) * longs + msg(2 * self.grammar.long_sum_words * chunks)
    }

    /// Tier 1, the token pass and the long pass of the file `buf` (`n` bytes, padded), in buffers `kept` holds; the
    /// host waits for them. Past a room it runs again with what it says it needs.
    pub fn lex(&self, q: &mut crate::device::ComputeQueue, kept: &mut Kept, buf: &[u8], n: usize) -> Lex {
        let mut records = kept.records_room(n);
        // The token pass and the long pass at once (no barrier between them); the queue serial again after.
        q.set_concurrent(true);
        loop {
            let mut lex = self.lay(kept, LEX_ALONE, &[(buf, n, records)]);
            for phase in 0..PHASES {
                lex.launch(q, self, phase);
                if phase != TOKENS_PHASE {
                    q.memory_barrier();
                }
            }
            q.flush().await_().unwrap();
            match lex.files[0].done(kept) {
                Some(need) => records = need,
                None => {
                    q.set_concurrent(false);
                    return lex.files.pop().unwrap();
                }
            }
        }
    }

    /// Files `files` (each padded, its length, its records' room) laid out in `kept`'s buffers named `names`, each
    /// part of each file at its own place (256-byte aligned) in the batch's one block: every file's source first (their
    /// offsets bytes', under 4 GiB), then every pool, every file's records, types and tokens (words' offsets, under 16
    /// GiB); the arrivals in their own buffer (only ever epochs). The sources uploaded (the one thing the host sends),
    /// each pool's layout and header, the table of places. Each `Lex`'s parts are the block, at their places.
    pub fn lay(&self, kept: &mut Kept, names: [&'static str; 3], files: &[(&[u8], usize, usize)]) -> Lexes {
        let (g, o) = (&self.grammar, &self.opts);
        let (sw, k, blocks, lb) = (crate::device::simd_width() as usize, g.types + 2, o.span, o.lane_bytes);
        // The masks' shape numbers a chunk's records, newlines and tokens in 16 bits: a chunk of 64 KB at most.
        assert!(o.shape != 2 || 64 * blocks * sw <= 1 << 16, "a chunk of {} bytes: the masks' 16-bit ranks reach 64 KB", 64 * blocks * sw);
        assert!(o.run > 0, "tier 2's spans of no records");
        let span = k + 2;
        let up = |x: usize| x.next_multiple_of(256);
        // Each file's chunks, tree nodes and parts' bytes.
        let shapes: Vec<(usize, usize, [usize; 6])> = files
            .iter()
            .map(|&(buf, n, records)| {
                // A span a thread, a SIMD group's spans a chunk: tier 1's of bytes, tier 2's of records (the room's).
                let chunks = n.div_ceil(64).div_ceil(blocks).div_ceil(sw).max(1);
                let tn = 2 * chunks + 64;
                let rtn = 2 * r_chunks(records, o.run, sw) + 64;
                // The maps' tree (a word a node), the spans' words, the counts' tree (`K` words a node); B's area,
                // Part 1's.
                let rc = r_chunks(records, o.run, sw);
                let pool = b_at(chunks, sw, k) + b_words(rc, sw, records) + p1_words(rc, sw, g.places, kept.frames_room(records)) + slot_rows_words(rc * sw, g.reach);
                // The records' list (and its three words after), or the masks' shape's lane blocks' words.
                let recs = if o.shape == 2 { (4 * (records + 3)).max(2 * g.slots * n.div_ceil(lb)) } else { 4 * (records + 3) };
                // The tokens: a word a record, the long tokens' area (`<ukl/token.h>`), the long records' work, the
                // pieces' map and summaries (`<ukl/lex_pool.h>`).
                let lr = long_room(kept, records);
                let tokens = 4 * records + 4 * rerail_simd8::token::LONG_WORDS * lr + 4 * self.long_state_words(chunks, lr);
                // The arrivals: tier 1's two trees', B's and Part 1's (their chunks').
                (chunks, tn, [buf.len(), 4 * pool, recs, 4 * records, tokens, 4 * (2 * tn + 2 * rtn)])
            })
            .collect();
        let mut ends = [0usize; 6];
        let at: Vec<[u64; 6]> = shapes
            .iter()
            .map(|(_, _, b)| {
                core::array::from_fn(|k| {
                    let a = ends[k];
                    ends[k] = up(a + b[k]);
                    a as u64
                })
            })
            .collect();
        // The parts' places in the block: each kind's after the kinds before it.
        let mut base = [0usize; 5];
        for k in 1..5 {
            base[k] = up(base[k - 1] + ends[k - 1]);
        }
        let size = base[4] + ends[4];
        assert!(base[1] <= u32::MAX as usize && size / 4 <= u32::MAX as usize, "a batch's block past its offsets' reach ({size} bytes)");
        let at: Vec<[u64; 6]> = at.into_iter().map(|a| core::array::from_fn(|k| a[k] + if k < 5 { base[k] as u64 } else { 0 })).collect();
        let blk = kept.get(names[0], size);
        let meet = kept.meet(names[1], ends[5] / 4);
        let table = kept.get(names[2], 24 * files.len());
        let epoch = kept.next_epoch();
        // SAFETY: no launch runs on the table while its rows are read here.
        let rows = unsafe { words_of(&table, 6 * files.len()) };
        let mut out = Vec::new();
        for (f, (&(buf, n, records), &(chunks, _, _))) in files.iter().zip(&shapes).enumerate() {
            let a = at[f];
            // SAFETY: the buffer holds the file's padded bytes from its place; no launch runs while the host writes.
            unsafe { std::ptr::copy_nonoverlapping(buf.as_ptr(), blk.contents().cast::<u8>().add(a[0] as usize), buf.len()) };
            let lr = long_room(kept, records);
            {
                // The layout, and the header's words the phases count into.
                // SAFETY: the pool holds the file's header at its place; no launch runs.
                let pool = unsafe { std::slice::from_raw_parts_mut(blk.contents().cast::<u8>().add(a[1] as usize).cast::<u32>(), 32) };
                let tn = 2 * chunks + 64;
                let (om, os) = (32, 32 + msg(tn));
                let op = os + span * sw * chunks;
                pool[..6].copy_from_slice(&[chunks as u32, n as u32, blocks as u32, os as u32, om as u32, op as u32]);
                pool[6..32].fill(0);
                // The token pass's reading of the masks' shape: a span's words, a lane block's bytes, its 16-bit words
                // and the types.
                (pool[6], pool[7]) = (span as u32, (lb | g.slots << 8 | g.types << 16 | g.bear_bits() << 24) as u32);
                (pool[21], pool[22]) = (epoch, records as u32);
                pool[25] = lr as u32;
                // B's area, its refusal (none yet), its kinds' room (a record's each).
                (pool[26], pool[27], pool[28]) = (b_at(chunks, sw, k) as u32, u32::MAX, records as u32);
                // Part 1's area, after B's.
                pool[29] = (b_at(chunks, sw, k) + b_words(r_chunks(records, o.run, sw), sw, records)) as u32;
            }
            {
                // Part 2a's frames' room, and the frames pushed (none yet: SUM's).
                let at = a[1] as usize + 4 * (b_at(chunks, sw, k) + b_words(r_chunks(records, o.run, sw), sw, records) + p1_words(r_chunks(records, o.run, sw), sw, g.places, 0) - 2);
                // SAFETY: the pool holds Part 1's area from its place; no launch runs.
                let h = unsafe { std::slice::from_raw_parts_mut(blk.contents().cast::<u8>().add(at).cast::<u32>(), 2) };
                h.copy_from_slice(&[kept.frames_room(records) as u32, 0]);
            }
            {
                // The long records' state's header (`<ukl/lex_pool.h>`'s `UKL_LONG_*`), after the long tokens' area.
                let at = a[4] as usize + 4 * (records + rerail_simd8::token::LONG_WORDS * lr);
                // SAFETY: the tokens' part holds the state from its place; no launch runs.
                let h = unsafe { std::slice::from_raw_parts_mut(blk.contents().cast::<u8>().add(at).cast::<u32>(), 16) };
                let per = sw * blocks * 64 / lb;
                let off = if n >= 3 && buf.starts_with(&[0xef, 0xbb, 0xbf]) { 3 } else { 0 };
                let work = 16 + 8 * chunks;
                let sums = work + LONG_WORK_WORDS * lr;
                let list = sums + msg(2 * g.long_sum_words * chunks);
                let form = u32::from(self.long_group(chunks));
                h.copy_from_slice(&[self.long_size(), off, 0, 0, lr as u32, list as u32, (per * lb) as u32, form, 0, n as u32, work as u32, 0, sums as u32, g.lane_escaped, g.lane_inside, 0]);
            }
            // Its row: the source's place in the block in bytes, the rest in words (the arrivals' in theirs).
            rows[6 * f] = a[0] as u32;
            for k in 1..6 {
                rows[6 * f + k] = (a[k] / 4) as u32;
            }
            let rchunks = r_chunks(records, o.run, sw);
            let frames = kept.frames_room(records);
            out.push(Lex { pool: blk.clone(), src: blk.clone(), starts: blk.clone(), types: blk.clone(), tokens: blk.clone(), meet: meet.clone(), at: a, n, chunks, rchunks, records, frames, places: g.places, table: table.clone(), row: f, shape: o.shape, bears: g.bears });
        }
        Lexes { files: out, table }
    }
}

/// A grammar's passes' run of one file: its pool (the header's layout, and what the phases said), the source, the
/// records (`starts`), each type's records (`types`, one list after another), each record's token, and the source's
/// length. Every buffer is sized by the length: a file of `n` bytes has at most `n + 1` records.
pub struct Lex {
    pub pool: crate::device::Buffer,
    pub src: crate::device::Buffer,
    pub starts: crate::device::Buffer,
    pub types: crate::device::Buffer,
    pub tokens: crate::device::Buffer,
    /// The tree's arrivals (`ukl_lex_meet`).
    pub meet: crate::device::Buffer,
    /// Where its parts lie in those buffers, in bytes (a batch's files share them): its source, pool, records, types,
    /// tokens and arrivals.
    pub at: [u64; 6],
    pub n: usize,
    pub chunks: usize,
    /// Tier 2's chunks (B's and Part 1's: spans of records) as its areas are laid out, by the records' room.
    pub rchunks: usize,
    /// The records' room.
    pub records: usize,
    /// Part 2a's frames' room, and the walk's places (Part 1's area is laid out by them).
    pub frames: usize,
    pub places: usize,
    /// Its batch's table of places (`Lexes`'), and its row in it.
    pub table: crate::device::Buffer,
    pub row: usize,
    /// Its stored shape, and its grammar's token-bearing types (to read its tokens).
    shape: u32,
    bears: &'static [bool],
}

/// A batch's files' passes, in one block (`Lexer::lay`): each file's parts where its row of `table` says (the
/// kernels' `files`), launched as one grid of the widest file's by the files.
pub struct Lexes {
    pub files: Vec<Lex>,
    pub table: crate::device::Buffer,
}

/// The device's buffers kept from file to file, as the CPU's writer is: each made once and grown (by a quarter more)
/// only when a file needs more room than it has, so a file that fits makes none. A run sets again only the words it
/// reads before it writes them (its counters, arrivals and layout); the rest it writes first.
pub struct Kept {
    bufs: std::collections::HashMap<&'static str, crate::device::Buffer>,
    /// The buffers made, and their bytes.
    pub made: usize,
    pub bytes: usize,
    /// The run's epoch (`ukl_ph_meet`, `ukl_lex_meet`): new each run, never 0 (a new arrivals buffer's words) nor 0xa5a5a5a5.
    pub epoch: u32,
    /// What files so far took: their bytes and records; the room for a file is twice what they say on average, and a
    /// bit more.
    pub seen: [f64; 2],
    /// The runs that bailed past a room, and the room each said it needs (records).
    pub bails: Vec<(&'static str, usize)>,
    /// The long tokens' room a file needed (`<ukl/token.h>`): at least that many a file after.
    pub longs: usize,
    /// Part 2a's frames' room a record (`<ukl/part1_run.h>`): raised past what a file needed.
    pub frames: f64,
    /// A new buffer's bytes all one byte (`RERAIL_T2_POISON` where set: its value in hex, else 0xa5): the tests' check
    /// that the device writes before it reads. `ff` makes an unwritten token word a long token far past the area.
    pub poison: Option<u8>,
}

impl Default for Kept {
    fn default() -> Kept {
        // Before any file, JSON's average: 0.3 records a byte.
        Kept { bufs: Default::default(), made: 0, bytes: 0, epoch: 0, seen: [1e6, 3e5], bails: Vec::new(), longs: 0, frames: 0.25, poison: std::env::var("RERAIL_T2_POISON").ok().map(|v| u8::from_str_radix(&v, 16).unwrap_or(0xa5)) }
    }
}

impl Kept {
    /// Kept buffers whose averages say far too little (a record in 10,000 bytes), so a run bails past its room and
    /// runs again with what it says it needs.
    pub fn tight() -> Kept {
        Kept { seen: [1e6, 100.0], ..Kept::default() }
    }

    /// Buffer `name`, of at least `bytes` bytes.
    pub fn get(&mut self, name: &'static str, bytes: usize) -> crate::device::Buffer {
        let bytes = bytes.max(64);
        if let Some(b) = self.bufs.get(name)
            && b.length() as usize >= bytes
        {
            return b.clone();
        }
        let size = bytes + bytes / 4;
        let b = alloc::<u8>(size).unwrap();
        if let Some(byte) = self.poison {
            // SAFETY: the buffer holds `size` bytes.
            unsafe { std::ptr::write_bytes(b.contents().cast::<u8>(), byte, size) };
        }
        self.made += 1;
        self.bytes += size;
        self.bufs.insert(name, b.clone());
        b
    }

    /// A new run's epoch.
    pub fn next_epoch(&mut self) -> u32 {
        loop {
            self.epoch = self.epoch.wrapping_add(1);
            if self.epoch != 0 && self.epoch != 0xa5a5_a5a5 {
                return self.epoch;
            }
        }
    }

    /// Arrivals buffer `name` of at least `words` words (only ever epochs: 0 where new, once, as it is made).
    pub fn meet(&mut self, name: &'static str, words: usize) -> crate::device::Buffer {
        let made = self.made;
        let b = self.get(name, 4 * words);
        if self.made != made {
            // SAFETY: the buffer is new, and holds its length's bytes.
            unsafe { std::ptr::write_bytes(b.contents().cast::<u8>(), 0, b.length() as usize) };
        }
        b
    }

    /// The records' room for a file of `n` bytes: twice the average so far, and a bit.
    pub fn records_room(&self, n: usize) -> usize {
        (2.0 * n as f64 * self.seen[1] / self.seen[0]) as usize + 1024
    }

    /// Part 2a's frames' room for a file of `records` records' room.
    pub fn frames_room(&self, records: usize) -> usize {
        (records as f64 * self.frames) as usize + 64
    }

    /// The bytes of the buffers held now.
    pub fn held(&self) -> usize {
        self.bufs.values().map(|b| b.length() as usize).sum()
    }
}

/// The phases runner's header words (`UKL_PH_H`), and the finish's (`UKL_FIN_H`, `UKL_FIN_ROW`, its first 16z phase).
const PH_H: usize = 200;
const FIN_H: usize = PH_H + 40;
const FIN_ROW: usize = 5;
pub const FIN_ZKEY: u32 = 4;

/// A file's finish on the device (`Lexer::fin_lay`): its pool, arrivals, arrays and 16z tape, its row, its blocks'
/// room and 16z's.
pub struct Fin {
    pub pool: crate::device::Buffer,
    pub meet: crate::device::Buffer,
    pub arrays: crate::device::Buffer,
    pub z: crate::device::Buffer,
    row: crate::device::Buffer,
    pub most: usize,
    pub zroom: usize,
}

impl Fin {
    /// The pool's header: the first failure (0 none), whether the tape finished, 16z's end.
    pub fn verdict(&self) -> (u32, u32, u32) {
        // SAFETY: no launch runs while the host reads the pool's header, and no other slice of it is live.
        let h = unsafe { words_of(&self.pool, FIN_H) };
        (h[2], h[PH_H + 15], h[PH_H + 17])
    }

    /// 16z's tape, its first `end` bytes.
    pub fn z_bytes(&self, end: usize) -> Vec<u8> {
        assert!(end <= self.zroom);
        // SAFETY: the buffer holds `zroom` bytes; no launch runs while the host reads them.
        unsafe { std::slice::from_raw_parts(self.z.contents().cast::<u8>(), end).to_vec() }
    }
}

/// A buffer's first `n` words, written in place (the host's view of the device's memory).
///
/// # Safety
/// No launch reads or writes `b` while the slice lives, and no other slice of its words is live at once.
// The device's memory, which a shared handle writes (`contents`): the contract above, not the borrow, keeps it one
// writer's.
#[allow(clippy::mut_from_ref)]
pub unsafe fn words_of(b: &crate::device::Buffer, n: usize) -> &mut [u32] {
    assert!(n * 4 <= b.length() as usize);
    // SAFETY: the buffer holds `n` words; the caller's contract keeps the slice the only access.
    unsafe { std::slice::from_raw_parts_mut(b.contents().cast::<u32>(), n) }
}

impl Lex {
    /// Its parts' words at byte `at` of `b`: `n` of them.
    fn part(b: &crate::device::Buffer, at: u64, n: usize) -> Vec<u32> {
        assert!(at as usize + 4 * n <= b.length() as usize);
        // SAFETY: the buffer holds `n` words from `at`; no launch runs while the host reads them.
        unsafe { std::slice::from_raw_parts(b.contents().cast::<u8>().add(at as usize).cast::<u32>(), n).to_vec() }
    }

    /// Its pool's first `n` words, records', types' and tokens'.
    pub fn pool_words(&self, n: usize) -> Vec<u32> {
        Lex::part(&self.pool, self.at[1], n)
    }
    pub fn starts_words(&self, n: usize) -> Vec<u32> {
        Lex::part(&self.starts, self.at[2], n)
    }
    pub fn types_words(&self, n: usize) -> Vec<u32> {
        Lex::part(&self.types, self.at[3], n)
    }

    /// Its first `n` records' tokens, each record's start `starts[r]` (`rerail_simd8::token`'s two words, the long
    /// ones after the records' room).
    ///
    /// The masks' shape's tokens are dense: a token a record of a token-bearing type (`types` each type's records), in
    /// record order; every other record's is none, as a token none unpacks.
    pub fn tokens(&self, n: usize, starts: &[u32], types: &[Vec<u32>]) -> Vec<[u32; 5]> {
        let w = Lex::part(&self.tokens, self.at[4], n);
        let longs = self.long_tokens();
        let long = Lex::part(&self.tokens, self.at[4] + 4 * self.records as u64, rerail_simd8::token::LONG_WORDS * longs);
        // Each long token's own words: its record's start and its token's place, which its word's slot names.
        let lw = rerail_simd8::token::LONG_WORDS;
        let place = |r: usize, k: usize| {
            if w[k] & 15 == rerail_simd8::token::LONG {
                let slot = (w[k] >> 4) as usize;
                assert_eq!((long[lw * slot], long[lw * slot + 1]), (starts[r], k as u32), "long token {slot}: its record's start and its token's place");
            }
        };
        if self.shape != 2 {
            return (0..n)
                .map(|r| {
                    place(r, r);
                    rerail_simd8::token::unpack(starts[r], w[r], &long)
                })
                .collect();
        }
        let mut bears = vec![false; n];
        for (_, list) in types.iter().enumerate().filter(|(t, _)| self.bears[*t]) {
            for &r in list {
                bears[r as usize] = true;
            }
        }
        let mut k = 0;
        (0..n)
            .map(|r| {
                if !bears[r] {
                    return rerail_simd8::token::unpack(starts[r], rerail_simd8::token::NO_TOKEN, &long);
                }
                k += 1;
                place(r, k - 1);
                rerail_simd8::token::unpack(starts[r], w[k - 1], &long)
            })
            .collect()
    }

    /// Its long tokens stored whole (`<ukl/token.h>`).
    pub fn long_tokens(&self) -> usize {
        self.pool_words(32)[24] as usize
    }

    /// The long records WRITE_G and BASES noted (`<ukl/warp.h>`'s `ukl_g_put_long`, `<ukl/lex_run.h>`'s
    /// `ukl_lex_longs`), by their starts: each one's start and bound, each of its pieces claimed (the long pass's,
    /// `<ukl/long.h>`: a chunk of its bytes a piece).
    pub fn long_work(&self) -> Vec<(u32, u32)> {
        let lh = self.long_head();
        let (count, off, cb) = (lh[2] as usize, lh[1], lh[6]);
        let w = Lex::part(&self.tokens, self.long_at() + 4 * lh[10] as u64, LONG_WORK_WORDS * count);
        let mut v: Vec<(u32, u32)> = (0..count)
            .map(|k| {
                let (s, e) = (w[4 * k], w[4 * k + 1]);
                let pieces = (e - 1 - off) / cb - (s - off) / cb + 1;
                assert!(w[4 * k + 2] >= pieces, "long record {k} ({s}..{e}): {} of its {pieces} pieces claimed", w[4 * k + 2]);
                (s, e)
            })
            .collect();
        v.sort();
        v
    }

    /// Where its long records' state is (bytes in the block), and its header's words.
    fn long_at(&self) -> u64 {
        let h = self.pool_words(32);
        self.at[4] + 4 * (h[22] as u64 + rerail_simd8::token::LONG_WORDS as u64 * h[25] as u64)
    }
    fn long_head(&self) -> Vec<u32> {
        Lex::part(&self.tokens, self.long_at(), 16)
    }

    /// After its run: `None` where its records fit (the averages updated), else the room it says it needs.
    pub fn done(&self, kept: &mut Kept) -> Option<usize> {
        let h = self.pool_words(32);
        let need = h[23] as usize;
        if need != 0 {
            kept.bails.push(("tier 1's records", need));
            return Some(need);
        }
        // Past its long tokens' room, its long records' or their pieces': again with room for them all.
        let lh = self.long_head();
        if h[24] > h[25] || lh[2] > lh[4] {
            kept.bails.push(("the long tokens", h[24].max(lh[2]) as usize));
            kept.longs = kept.longs.max(h[24].max(lh[2]) as usize);
            return Some(self.records);
        }
        // Past Part 2a's frames' room: again with room for them all.
        let [room, need] = self.p1_frames_head();
        if need > room {
            kept.bails.push(("Part 2a's frames", need as usize));
            kept.frames = kept.frames.max(1.25 * need as f64 / self.records.max(1) as f64);
            return Some(self.records);
        }
        kept.seen[0] += self.n as f64;
        kept.seen[1] += self.said().1 as f64;
        None
    }

    /// What tier 1 said: whether it refused the file, its records, its typed records.
    pub fn said(&self) -> (bool, usize, usize) {
        let h = self.pool_words(32);
        (h[8] != 0, h[9] as usize, h[10] as usize)
    }

    /// B's refusal: the first byte a bracket refuses the file at (`<ukl/brackets.h>`), if any.
    pub fn b_refusal(&self) -> Option<u32> {
        Some(self.pool_words(32)[27]).filter(|&b| b != u32::MAX)
    }

    /// B's spans as its area is laid out (a SIMD group's a chunk, `run` records a span), and span `s`'s words (its start
    /// depth, its first record's place, its own anti-opens and opens, its peak, its first record's byte).
    pub fn b_spans(&self, sw: usize) -> usize {
        self.rchunks * sw
    }
    pub fn b_span(&self, s: usize) -> [u32; B_SW] {
        let at = self.pool_words(32)[26] as u64 + msg(B_W * (2 * self.rchunks + 64)) as u64 + (B_SW * s) as u64;
        Lex::part(&self.pool, self.at[1] + 4 * at, B_SW).try_into().unwrap()
    }

    /// The kinds B pushed, a byte a record (`records` of them): from each span's first record's place, its
    /// anti-opens' kinds, then its opens'.
    pub fn b_kinds(&self, sw: usize, records: usize) -> Vec<u8> {
        let spans = self.b_spans(sw) as u64;
        let at = self.at[1] + 4 * (self.pool_words(32)[26] as u64 + msg(B_W * (2 * self.rchunks + 64)) as u64 + B_SW as u64 * spans);
        assert!(records <= self.records && at as usize + records <= self.pool.length() as usize);
        // SAFETY: the buffer holds `records` bytes from `at`; no launch runs while the host reads them.
        unsafe { std::slice::from_raw_parts(self.pool.contents().cast::<u8>().add(at as usize), records).to_vec() }
    }

    /// Part 1's area (bytes in the block), its chunks' tree's nodes.
    fn p1_at(&self) -> u64 {
        self.at[1] + 4 * self.pool_words(32)[29] as u64
    }

    /// Part 2a's frames (`<ukl/part1_run.h>`'s `ukl_p1_frames`): their room and the frames the file pushed, then the
    /// frames (the node, its children so far, its last child, its start), as many as were pushed (within the room).
    fn p1_frames_at(&self) -> u64 {
        let sw = crate::device::simd_width() as usize;
        self.p1_at() + 4 * (p1_words(self.rchunks, sw, self.places, 0) - 2) as u64
    }
    pub fn p1_frames_head(&self) -> [u32; 2] {
        Lex::part(&self.pool, self.p1_frames_at(), 2).try_into().unwrap()
    }
    pub fn p1_frames(&self) -> Vec<[u32; P1_FW]> {
        let [room, need] = self.p1_frames_head();
        let w = Lex::part(&self.pool, self.p1_frames_at() + 8, P1_FW * need.min(room) as usize);
        w.chunks(P1_FW).map(|f| f.try_into().unwrap()).collect()
    }

    /// Part 1's sum before chunk `c` (`<ukl/part1_run.h>`; the file's after its last chunk, `c` its chunks): its place
    /// (or past the walk's end: `places` refused, `places + 1` ended), the nodes before it, the frame summary (depth,
    /// low point, children at it, the last of them), the last node's start.
    pub fn p1_sum(&self, c: usize, places: usize) -> [u32; P1_W] {
        let at = self.p1_at() + 4 * (msg(P1_W * places * (2 * self.rchunks + 64)) + P1_W * c) as u64;
        Lex::part(&self.pool, at, P1_W).try_into().unwrap()
    }

    /// Part 1's place of each span (`spans` of them).
    pub fn p1_places(&self, spans: usize, places: usize) -> Vec<u32> {
        Lex::part(&self.pool, self.p1_span_places(places), spans)
    }
    fn p1_span_places(&self, places: usize) -> u64 {
        self.p1_at() + 4 * (msg(P1_W * places * (2 * self.rchunks + 64)) + P1_W * (self.rchunks + 1)) as u64
    }

    /// The byte the file's walk is refused at, as Part 1 found it (the walk again in the span it is refused in).
    pub fn p1_err(&self, sw: usize, places: usize) -> Option<u32> {
        let spans = self.rchunks * sw;
        let at = self.p1_span_places(places) + 4 * (spans + places.div_ceil(4) * spans + P1_RUNW * spans) as u64;
        Some(Lex::part(&self.pool, at, 1)[0]).filter(|&b| b != u32::MAX)
    }

    /// Span `s`'s own record (Part 2a's): its start depth, its low point, the children it starts there, the last of
    /// them, its frames' place, its first node, the start of the node before it.
    pub fn p1_run(&self, s: usize, places: usize) -> [u32; P1_RUNW] {
        let spans = self.rchunks * crate::device::simd_width() as usize;
        let at = self.p1_span_places(places) + 4 * (spans + places.div_ceil(4) * spans + P1_RUNW * s) as u64;
        Lex::part(&self.pool, at, P1_RUNW).try_into().unwrap()
    }

    /// The token pass's tokens' nodes, summed.
    pub fn token_nodes(&self) -> usize {
        self.pool_words(32)[20] as usize
    }
}

/// The buffers' names in `Kept`: a file alone's, and a batch's (apart, so a file of the batch run again alone lays
/// its own). A layout's buffers: the block (the files' sources, then their pools, records, types and tokens), the
/// arrivals and the table of places.
pub const LEX_ALONE: [&str; 3] = ["lex block", "lex meet", "lex files"];
pub const LEX_BATCH: [&str; 3] = ["batch lex block", "batch lex meet", "batch lex files"];

impl Lexes {
    /// Phase `phase`: tier 1's three (`Lexer::kernel`), each one launch of every file (a thread a span, a SIMD group a
    /// chunk, the grid the widest file's chunks by the files); then the token pass, one launch of every file (a thread
    /// a lane block, or a typed record, at most the widest file's, 64 a group, the grid by the files); then the long
    /// pass.
    pub fn launch(&self, q: &mut crate::device::ComputeQueue, lx: &Lexer, phase: u32) {
        let l = &self.files[0];
        let name = lx.grammar.name;
        if phase < 3 {
            let widest = self.files.iter().map(|f| f.chunks).max().unwrap_or(1);
            launch(q, lx.tier1.function(lx.kernel(phase as usize)).unwrap())
                .value("args", &T1Args { n: l.n as u32, phase })
                .buffer("blk", &l.src)
                .buffer("meet", &l.meet)
                .buffer("files", &self.table)
                .run(&[(widest * crate::device::simd_width() as usize).div_ceil(64) as u64, self.files.len() as u64], &[64, 1])
                .unwrap();
            return;
        }
        if phase >= P1_PHASE {
            // Part 1: a threadgroup a chunk (one SIMD group: WALK a lane a span, then a place; SUM a lane a span), the
            // widest file's chunks (its records' room's) by the files.
            let (sw, widest) = (crate::device::simd_width() as usize, self.files.iter().map(|f| f.rchunks).max().unwrap_or(1));
            launch(q, lx.tier2.function(&format!("{name}_t2_p1")).unwrap())
                .value("args", &BArgs { n: widest as u32, phase: phase - P1_PHASE })
                .buffer("blk", &l.src)
                .buffer("meet", &l.meet)
                .buffer("files", &self.table)
                .run(&[widest as u64, self.files.len() as u64], &[sw as u64, 1])
                .unwrap();
            return;
        }
        if phase >= B_PHASE {
            // B: a thread a span (of records), the widest file's spans (its records' room's), the grid by the files.
            let threads = (self.files.iter().map(|f| f.rchunks).max().unwrap_or(1) * crate::device::simd_width() as usize).next_multiple_of(64);
            launch(q, lx.tier2.function(&format!("{name}_t2_b")).unwrap())
                .value("args", &BArgs { n: threads as u32, phase: phase - B_PHASE })
                .buffer("blk", &l.src)
                .buffer("meet", &l.meet)
                .buffer("files", &self.table)
                .run(&[(threads / 64) as u64, self.files.len() as u64], &[64, 1])
                .unwrap();
            return;
        }
        if phase == 4 {
            // The long pass (`<ukl/long.h>`): a file's threads claim its long records' pieces, the grid by the files, in
            // each file's form (`Lexer::long_group`): a thread a chunk (its pieces at most), from `LONG_THREADS` to
            // `LONG_THREADS_MAX`, or a SIMD group a chunk, to `LONG_GROUPS_MAX`; the widest file's.
            let sw = crate::device::simd_width() as usize;
            let threads = self
                .files
                .iter()
                .map(|f| if lx.long_group(f.chunks) { f.chunks.clamp(1, LONG_GROUPS_MAX) * sw } else { f.chunks.clamp(LONG_THREADS, LONG_THREADS_MAX) })
                .max()
                .unwrap_or(LONG_THREADS)
                .next_multiple_of(64);
            launch(q, lx.tier2.function(&format!("{name}_t2_long")).unwrap())
                .value("args", &T2Args { n: threads as u32, count: threads as u32 })
                .buffer("src", &l.src)
                .buffer("starts", &l.starts)
                .buffer("lexed", &l.pool)
                .buffer("tokens", &l.tokens)
                .buffer("files", &self.table)
                .run(&[(threads / 64) as u64, self.files.len() as u64], &[64, 1])
                .unwrap();
            return;
        }
        let widest = if lx.opts.shape == 2 { self.files.iter().map(|f| f.n.div_ceil(lx.opts.lane_bytes)).max().unwrap_or(1) } else { self.files.iter().map(|f| f.records).max().unwrap_or(1) }.next_multiple_of(64);
        launch(q, lx.tier2.function(&format!("{name}_t2_tokens")).unwrap())
            .value("args", &T2Args { n: widest as u32, count: widest as u32 })
            .buffer("src", &l.src)
            .buffer("starts", &l.starts)
            .buffer("list", &l.types)
            .buffer("lexed", &l.pool)
            .buffer("tokens", &l.tokens)
            .buffer("files", &self.table)
            .run(&[(widest / 64) as u64, self.files.len() as u64], &[64, 1])
            .unwrap();
    }
}

/// Where B's area starts in a file's pool (words): after the header, the maps' tree, the spans' words and the counts'
/// tree (`<ukl/lex_pool.h>`'s `UKL_LEX_B`), each tree's node a message (`<ukl/lex_run.h>`).
fn b_at(chunks: usize, sw: usize, k: usize) -> usize {
    let tn = 2 * chunks + 64;
    32 + msg(tn) + (k + 2) * sw * chunks + msg(k * tn) + 64
}

/// B's area's words (`<ukl/brackets.h>`): its chunks' tree (a node a message of `B_W` values), each span's `B_SW`
/// words, the kinds pushed (a byte a record); its chunks tier 2's (`r_chunks`).
fn b_words(chunks: usize, sw: usize, records: usize) -> usize {
    msg(B_W * (2 * chunks + 64)) + B_SW * chunks * sw + records.div_ceil(4)
}

/// Part 1's area's words (`<ukl/part1_run.h>`): its chunks' tree (a record a place a node, each a message), each chunk's sum (a
/// record) and the file's, each span's place, each span's end places (a byte a place), each span's own record (Part
/// 2a's), the byte refused at; Part 2a's
/// frames' room and the frames pushed, then `frames` frames (`P1_FW` words each).
fn p1_words(chunks: usize, sw: usize, places: usize, frames: usize) -> usize {
    msg(P1_W * places * (2 * chunks + 64)) + P1_W * (chunks + 1) + chunks * sw * (1 + places.div_ceil(4) + P1_RUNW) + 1 + 2 + P1_FW * frames
}

/// WALK's slots' rows' words (`<ukl/part1_run.h>`'s `UKL_P1_SRW` a span: its places' mask, a row of `P1_RW` words a
/// slot), which SUM reads; Part 2b's deferred cells (`<ukl/part2_walk.h>`'s `UKL_P2D_W`, as many a run) after, in the
/// same words.
fn slot_rows_words(spans: usize, reach: usize) -> usize {
    spans * (1 + reach * P1_RW)
}

/// A slot's row's words in WALK (`<ukl/part1_run.h>`'s `UKL_P1_RW`).
const P1_RW: usize = 5;


/// A span's own record's words in Part 2a (`<ukl/part1_run.h>`'s `UKL_P1_RUNW`).
pub const P1_RUNW: usize = 7;

/// A frame's words in Part 2a (`<ukl/part1_run.h>`'s `UKL_P1_FW`).
pub const P1_FW: usize = 4;

/// A place's record's words in Part 1 (`<ukl/part1_run.h>`'s `UKL_P1_W`).
pub const P1_W: usize = 8;

/// Tier 2's chunks (B's and Part 1's) as their areas are laid out: spans of `run` records of the room's `records`, a
/// SIMD group's a chunk, one at least (`<ukl/brackets.h>`'s `ukl_b_file`).
fn r_chunks(records: usize, run: usize, sw: usize) -> usize {
    records.div_ceil(run).div_ceil(sw).max(1)
}

/// A node's values (a message's: `msg` words) and a span's words in B's area (`<ukl/brackets.h>`'s `UKL_B_W`,
/// `UKL_B_SW`).
const B_W: usize = 2;
const B_SW: usize = 6;

/// A long record's words in its work (`<ukl/lex_pool.h>`'s `UKL_LONG_WORK_WORDS`): its start, its bound, its pieces
/// claimed, its pieces done.
const LONG_WORK_WORDS: usize = 4;

/// A file's room for long tokens (`<ukl/token.h>`): a record in 64 of its room, at least 64, at least what a file
/// needed before.
fn long_room(kept: &Kept, records: usize) -> usize {
    (records / 64).max(64).max(kept.longs)
}

/// Tier 1's three phases (its carries, its counts, its writes), the token pass and the long pass, B's two, Part 1's two.
pub const PHASES: u32 = 9;
/// Part 1's first phase (`<ukl/part1_run.h>`'s `UKL_P1_PH_WALK`).
pub const P1_PHASE: u32 = 7;
/// B's first phase (`<ukl/brackets.h>`'s `UKL_B_PH_COUNT`).
pub const B_PHASE: u32 = 5;
/// The token pass's phase: no barrier after it, so the long pass (the next) runs at once with it (their tokens apart).
pub const TOKENS_PHASE: u32 = 3;
/// The long pass's threads a file, at least.
const LONG_THREADS: usize = 1024;
/// And at most: past it a thread walks pieces in turn. Each thread reads its piece's bytes as a stream of its own, and
/// too many streams at once starve the memory: one 200 MB number on the GB10, its 51,200 pieces, took the pass 89 ms
/// a thread a piece, 2.6 at 16,384 threads, 3.6 at 8,192, 6.6 at 4,096 (20 MB in 40-byte to 1 MB records alike).
const LONG_THREADS_MAX: usize = 16384;
/// A file of no more chunks than this has its long records' pieces walked a SIMD group a piece, a lane a span of it:
/// fewer pieces than threads, each one's walk the pass's time. The pass at 2 MB on the GB10, a thread a piece against a
/// group: a 1 MB number 0.82 -> 0.09 ms, escapes 0.55 -> 0.11, one string 0.10 -> 0.06 (the M3 alike; the M1 Max
/// 3.2 -> 1.0, 2.2 -> 0.6, loaded); at 20 MB numbers 1.14 -> 0.39; at 60 MB alike; at 200 MB (51,200 chunks) a group's
/// lanes, each walking the automaton from the states the byte before allows, lose (numbers 2.6 -> 3.3 ms).
pub const LONG_GROUP_CHUNKS: usize = LONG_THREADS_MAX;
/// The groups a file's pass runs at most (measured at 20 and 60 MB).
const LONG_GROUPS_MAX: usize = 2048;

/// The token passes' arguments: the threads, the records' room.
#[repr(C)]
#[derive(Clone, Copy)]
struct T2Args {
    n: u32,
    count: u32,
}
unsafe impl Pod for T2Args {}

/// B's arguments: the threads a file, the phase.
#[repr(C)]
#[derive(Clone, Copy)]
struct BArgs {
    n: u32,
    phase: u32,
}
unsafe impl Pod for BArgs {}

/// Tier 1's arguments: the file's bytes, the phase.
#[repr(C)]
#[derive(Clone, Copy)]
struct T1Args {
    n: u32,
    phase: u32,
}
unsafe impl Pod for T1Args {}
