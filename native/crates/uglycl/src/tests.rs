use super::*;
use rerail_ukl_rows::{Declared, DeclaredRow, DeclaredStruct};

const fn row(access: &'static str, ty: &'static str, name: &'static str, bounds: &'static str) -> DeclaredRow {
    DeclaredRow { access, ty, name, bounds }
}

static SPLIT_ROWS: [DeclaredRow; 6] = [
    row("ROBUFFER", "W32", "buckets", "[n]"),
    row("RWBUFFER", "TreeDepthInfo", "depthInfo", "[1]"),
    row("DOMAIN", "uint32_t", "f", "[naf]"),
    row("TUNE", "uint32_t", "localBucketMem", "5500"),
    row("TUNE", "uint32_t", "wLocalSize", "localBucketMem / 16"),
    row("GRID", "uint32_t", "groups", "[naf]"),
];
static CLEAR_ROWS: [DeclaredRow; 5] = [
    row("RWBUFFER", "W32", "bucketsOut", "[n]"),
    row("ARGS", "ClearArgs", "args", ""),
    row("SOLVE", "uint32_t", "nab_plus_1", "nab + 1"),
    row("SOLVE", "uint32_t", "nab", "nab_plus_1 - 1"),
    row("GRID", "uint32_t", "groups", "[nab_plus_1]"),
];

// The device tests' kernels (`Sim` runs each as Rust).
static FILL_ROWS: [DeclaredRow; 4] =
    [row("RWBUFFER", "uint32_t", "out", "[n]"), row("ARGS", "FillArgs", "args", ""), row("DOMAIN", "uint32_t", "i", "[n]"), row("GRID", "uint32_t", "groups", "[ceilDiv(n, 4)]")];
static PUT_ROWS: [DeclaredRow; 3] = [row("WOBUFFER", "uint32_t", "out", "[n]"), row("ARGS", "FillArgs", "args", ""), row("GRID", "uint32_t", "groups", "[1]")];
static BUMP_ROWS: [DeclaredRow; 2] = [row("RWBUFFER", "uint32_t", "b", "[1]"), row("GRID", "uint32_t", "groups", "[1]")];
static COUNT_DOWN_ROWS: [DeclaredRow; 2] = [row("WORD", "uint32_t", "c", "[1]"), row("GRID", "uint32_t", "groups", "[1]")];
static SET_DEPTH_ROWS: [DeclaredRow; 3] = [row("WORD", "Depth", "depth", "[1]"), row("ARGS", "SetArgs", "args", ""), row("GRID", "uint32_t", "groups", "[1]")];
static VISIT_ROWS: [DeclaredRow; 5] = [
    row("RWBUFFER", "uint32_t", "slots", "[capacity]"),
    row("RWBUFFER", "uint32_t", "control", "[8]"),
    row("RWBUFFER", "uint32_t", "visits", "[nodes]"),
    row("ARGS", "VisitArgs", "args", ""),
    row("GRID", "uint32_t", "groups", "[workers]"),
];
static KIND_ROWS: [DeclaredRow; 6] = [
    row("ROBUFFER", "uint32_t", "kindSel", "[n]"),
    row("ROBUFFER", "uint32_t", "kindInfo", "[8]"),
    row("RWBUFFER", "uint32_t", "out", "[n]"),
    row("ARGS", "KindArgs", "args", ""),
    row("DOMAIN", "uint32_t", "item", "[n]"),
    row("GRID", "uint32_t", "groups", "[ceilDiv(n, 2)]"),
];

// Each item `i` emits `counts[i]` values (`i * 1000 + j`) into its room, taken at its need (`uglycl_room_take`);
// `sum`, where passed, the values' count, added to (an accumulating buffer).
static EMIT_ROWS: [DeclaredRow; 7] = [
    row("ROBUFFER", "uint32_t", "counts", "[n]"),
    row("ROOM", "uint32_t", "out", "[outRoom[0]]"),
    row("RWBUFFER", "uint32_t", "outRoom", "[2]"),
    row("SCRATCH", "uint32_t", "tmp", "[n]"),
    row("ARGS", "KindArgs", "args", ""),
    row("DOMAIN", "uint32_t", "i", "[n]"),
    row("GRID", "uint32_t", "groups", "[n]"),
];
static EMIT_SUM_ROWS: [DeclaredRow; 6] = [
    row("ROBUFFER", "uint32_t", "counts", "[n]"),
    row("ROOM", "uint32_t", "out", "[outRoom[0]]"),
    row("RWBUFFER", "uint32_t", "outRoom", "[2]"),
    row("RWBUFFER", "uint32_t", "sum", "[1]"),
    row("ARGS", "KindArgs", "args", ""),
    row("GRID", "uint32_t", "groups", "[n]"),
];

static KERNELS: [Declared; 12] = [
    Declared { library: "lib", name: "splitKernel", rows: &SPLIT_ROWS },
    Declared { library: "lib", name: "clearKernel", rows: &CLEAR_ROWS },
    Declared { library: "lib", name: "fill", rows: &FILL_ROWS },
    Declared { library: "lib", name: "bump", rows: &BUMP_ROWS },
    Declared { library: "lib", name: "countDown", rows: &COUNT_DOWN_ROWS },
    Declared { library: "lib", name: "setDepth", rows: &SET_DEPTH_ROWS },
    Declared { library: "lib", name: "visit", rows: &VISIT_ROWS },
    Declared { library: "lib", name: "kindA", rows: &KIND_ROWS },
    Declared { library: "lib", name: "kindB", rows: &KIND_ROWS },
    Declared { library: "lib", name: "emit", rows: &EMIT_ROWS },
    Declared { library: "lib", name: "emitSum", rows: &EMIT_SUM_ROWS },
    Declared { library: "lib", name: "put", rows: &PUT_ROWS },
];
static STRUCTS: [DeclaredStruct; 6] = [
    DeclaredStruct { name: "ClearArgs", fields: &["nab"], types: &["uint32_t"] },
    DeclaredStruct { name: "FillArgs", fields: &["n", "v"], types: &["uint32_t", "uint32_t"] },
    DeclaredStruct { name: "SetArgs", fields: &["active", "buckets"], types: &["uint32_t", "uint32_t"] },
    DeclaredStruct { name: "Depth", fields: &["active", "buckets"], types: &["uint32_t", "uint32_t"] },
    DeclaredStruct { name: "VisitArgs", fields: &["nodes", "capacity", "workers"], types: &["uint32_t", "uint32_t", "uint32_t"] },
    DeclaredStruct { name: "KindArgs", fields: &["n"], types: &["uint32_t"] },
];

const LEVELS: &str = "
;; A tree's levels.
(define (levels n-levels naf nab buckets depth)
  (do ((d 0 (+ d 1)))
      ((= d n-levels))
    (splitKernel #:buckets buckets #:depthInfo depth #:naf naf)
    (when (< d (- n-levels 1))
      (clearKernel #:bucketsOut buckets #:nab nab))))
";

/// The launches a run made: each kernel, its buffers and its scalars.
struct Record(Vec<String>);

impl Launcher for Record {
    fn launch(&mut self, l: &Launch) -> Result<(), String> {
        assert!(l.gated.is_none() && l.pre.is_empty(), "a host program's launches are the host's");
        let buffers: Vec<(&str, usize)> = l.buffers.iter().map(|(r, a)| (*r, if let Arg::Param(i) = a { *i } else { usize::MAX })).collect();
        self.0.push(format!("{} {buffers:?} {:?}", l.kernel.name, l.scalars));
        Ok(())
    }
}

fn checked(text: &str) -> Result<Checked, Vec<String>> {
    check(parse(text).map_err(|e| vec![e])?, &KERNELS, &STRUCTS)
}

#[test]
fn a_program_checks_and_runs_its_launches_with_their_arguments() {
    let c = checked(LEVELS).unwrap();
    assert_eq!(c.kinds, [Kind::Scalar, Kind::Scalar, Kind::Scalar, Kind::Buffer { ty: "W32".into(), written: true }, Kind::Buffer { ty: "TreeDepthInfo".into(), written: true }]);
    assert_eq!(c.launches.to_string(), "(* n-levels 2)");
    assert!(!c.device());
    let mut rec = Record(Vec::new());
    let report = run(&c, &[("n-levels", 3), ("naf", 4), ("nab", 9)], &mut rec).unwrap();
    assert_eq!((report.launches, report.bound, report.gates, report.runtime), (5, 6, 0, 0));
    let split = r#"splitKernel [("buckets", 3), ("depthInfo", 4)] [("naf", 4)]"#;
    let clear = r#"clearKernel [("bucketsOut", 3)] [("nab", 9)]"#;
    assert_eq!(rec.0, [split, clear, split, clear, split]);
}

#[test]
fn the_checker_names_each_difference_from_the_rows() {
    let text = LEVELS
        .replace("#:depthInfo depth #:naf naf", "#:depthInfo 3 #:naf naf #:threads 64")
        .replace("(clearKernel #:bucketsOut buckets #:nab nab)", "(clearKernel #:bucketsOut naf) (sortKernel #:keys buckets)");
    let errs = checked(&text).unwrap_err();
    let want = [
        "levels: line 6: splitKernel's #:depthInfo is a buffer: pass it a parameter",
        "levels: line 6: splitKernel: #:threads is none of its buffers or the scalars its rows use",
        "levels: line 8: no kernel sortKernel is declared",
        "levels: line 8: clearKernel: no argument for #:nab, which its rows use",
        "levels: line 6: splitKernel's #:naf names naf, a buffer: the host reads scalars only",
    ];
    for w in want {
        assert!(errs.iter().any(|e| e == w), "missing {w:?} in {errs:#?}");
    }
    assert_eq!(errs.len(), want.len(), "{errs:#?}");
}

#[test]
fn a_parameter_is_one_element_type() {
    static OTHER: [DeclaredRow; 1] = [row("ROBUFFER", "uint32_t", "keys", "[n]")];
    static KS: [Declared; 2] = [Declared { library: "lib", name: "splitKernel", rows: &SPLIT_ROWS }, Declared { library: "lib", name: "keysKernel", rows: &OTHER }];
    let p = parse("(define (p naf b d) (splitKernel #:buckets b #:depthInfo d #:naf naf) (keysKernel #:keys b))").unwrap();
    assert_eq!(check(p, &KS, &STRUCTS).unwrap_err(), ["p: line 1: b is passed as uint32_t to keysKernel's #:keys, and as W32 before"]);
}

#[test]
fn a_condition_reads_no_buffer() {
    let errs = checked(&LEVELS.replace("(when (< d (- n-levels 1))", "(when (= depth 0)")).unwrap_err();
    assert_eq!(errs, ["levels: line 7: a condition names depth, a buffer: the host reads scalars only"]);
}

#[test]
fn a_solved_scalar_need_not_be_passed_and_a_tuneable_may_be() {
    let c = checked(&LEVELS.replace("#:naf naf)", "#:naf naf #:wLocalSize 100)")).unwrap();
    let mut rec = Record(Vec::new());
    run(&c, &[("n-levels", 1), ("naf", 4), ("nab", 9)], &mut rec).unwrap();
    assert_eq!(rec.0, [r#"splitKernel [("buckets", 3), ("depthInfo", 4)] [("naf", 4), ("wLocalSize", 100)]"#]);
}

#[test]
fn parse_errors_name_their_line() {
    assert_eq!(parse("(define (p n)\n  (do ((d 0 (+ d 2))) ((= d n))))").unwrap_err(), "line 2: a loop is `(do ((v lo (+ v 1))) ((= v hi)) body ...)`");
    assert_eq!(parse("(define (p b)\n  (k b))").unwrap_err(), "line 2: k: each argument is by keyword (`#:row value`), or `...` (each row not passed bound by its name)");
    // The grammar's parser refuses a list left open where it stopped, and tier 1 a byte no class has.
    assert_eq!(parse("(define (p b)\n  (k #:x b)").unwrap_err(), "line 2: not an s-expression from here (byte 25)");
    assert_eq!(parse("(define (p b)\n  [k #:x b])").unwrap_err(), "line 1: not a program: a byte no program has");
    assert_eq!(parse("(define (p b)\n  (k #:x b)\n  (word w uint32_t))").unwrap_err(), "line 3: `word` is a declaration: a program's declarations come before its statements");
    assert_eq!(parse("(define (p b)\n  (loop (k #:x b)))").unwrap_err(), "line 2: a loop declares its most turns: `(loop #:most m [#:until c] body ...)`");
    assert_eq!(parse("(define (p b)\n  (k #:x b #:over d))").unwrap_err(), "line 2: k: #:over is `(dimension expression)`");
    assert_eq!(parse("(define (p b)\n  (by-kind #:kinds b #:n 2 (0 (k #:x b)) (1)))").unwrap_err(), "line 2: by-kind: an arm is `(code (kernel ...))`: `(by-kind #:kinds kinds #:n n [#:form compacted|strided] (code (kernel ...)) ...)`");
    assert_eq!(parse("").unwrap_err(), "line 1: not a program: a byte no program has");
}

/// The reader reads the grammar's tape: a comment is an extra, inside a list or between its items, and a keyword,
/// a number and a symbol are kinds of their own.
#[test]
fn comments_are_extras_and_atoms_are_kinds() {
    let text = "; a program\n(define (p ; its parameters\n  n b)\n  ; a launch\n  (do ((d 0 (+ d 1))) ((= d n)) (k #:x b #:n 12)))";
    let p = parse(text).unwrap();
    assert_eq!(p.params, ["n", "b"]);
    assert_eq!(p.sites, [Call { kernel: "k".into(), args: vec![("x".into(), Expr::Name("b".into())), ("n".into(), Expr::Int(12))], over: None, accumulates: Vec::new(), rest: false, scope: Vec::new(), line: 5 }]);
}

// --- The gate's bytecode.

/// Each operation of the gate's as `run` takes it: arithmetic that wraps, a quotient by 0 that is 0, comparisons and
/// logic of 0 and 1; and the programs it refuses.
#[test]
fn the_gates_operations() {
    use gate::*;
    let eval = |ops: &[u32]| {
        let mut code = ops.to_vec();
        code.extend([STORE, 0]);
        let mut c = vec![0u32; 1];
        run(&code, &mut c).unwrap();
        c[0]
    };
    let two = |a: u32, b: u32, op: u32| eval(&[CONST, a, CONST, b, op]);
    assert_eq!([two(7, 3, ADD), two(3, 7, SUB), two(6, 7, MUL), two(7, 2, DIV), two(7, 0, DIV)], [10, u32::MAX - 3, 42, 3, 0]);
    assert_eq!([two(7, 2, CEILDIV), two(8, 2, CEILDIV), two(7, 0, CEILDIV), two(3, 9, MIN), two(3, 9, MAX)], [4, 4, 0, 3, 9]);
    assert_eq!([two(1, 2, LT), two(2, 2, LE), two(2, 2, EQ), two(2, 2, NE), two(3, 2, GT), two(1, 2, GE)], [1, 1, 1, 0, 1, 0]);
    assert_eq!([two(5, 0, AND), two(5, 9, AND), two(0, 0, OR), two(0, 9, OR), eval(&[CONST, 0, NOT]), eval(&[CONST, 4, NOT])], [0, 1, 0, 1, 1, 0]);
    let mut c = vec![5u32, 0];
    run(&[LOAD, 0, CONST, 2, MUL, STORE, 1], &mut c).unwrap();
    assert_eq!(c, [5, 10]);
    assert_eq!(depth(&[ADD]).unwrap_err(), "operation 4 at 0 on a stack of 0");
    assert_eq!(depth(&[CONST]).unwrap_err(), "operation 1 at 0 without its operand");
    assert_eq!(depth(&[99]).unwrap_err(), "99 at 0 is no operation of the gate's");
    assert_eq!(depth(&[CONST, 1].repeat(17)).unwrap_err(), "a gate's stack of 17, past its 16");
    assert!(run(&[LOAD, 9, STORE, 0], &mut [0u32]).is_err());
}

/// A launch's counts: its groups where its guards hold, else 0; over a word, its `GRID groups` row of the word's
/// value, at most what the host planned.
#[test]
fn a_gated_launchs_counts() {
    use gate::*;
    let fill = &KERNELS[2];
    let mut c = vec![0u32; 12];
    c[0] = 1; // a flag that holds
    c[1] = 0; // one that does not
    c[2] = 9; // a word
    let chain = [Guard { slot: 0, negated: false }, Guard { slot: 1, negated: true }];
    run(&counts(4, &chain, &[5, 2], None).unwrap().0, &mut c).unwrap();
    assert_eq!(c[4..7], [5, 2, 1]);
    run(&counts(4, &[Guard { slot: 1, negated: false }], &[5, 2], None).unwrap().0, &mut c).unwrap();
    assert_eq!(c[4..7], [0, 0, 0]);
    let known = |n: &str| (n == "n").then_some(100);
    let value = [LOAD, 2];
    let over = Over { kernel: fill, extent: "n", value: &value, known: &known };
    run(&counts(8, &chain, &[25], Some(&over)).unwrap().0, &mut c).unwrap();
    assert_eq!(c[8..11], [3, 1, 1], "ceilDiv(9, 4)");
    run(&counts(8, &chain, &[2], Some(&over)).unwrap().0, &mut c).unwrap();
    assert_eq!(c[8], 2, "at most the host's");
}

// --- A device in Rust: what a launcher with the runtime does, the gate by its reference.

/// The run's memory: its buffers by parameter, its control words, rooms, queues' slots and launches by kind's
/// items; each launch that ran and with how many groups; and the library's calls.
#[derive(Default)]
struct Sim {
    params: Vec<Vec<u32>>,
    control: Vec<u32>,
    rooms: Vec<Vec<u32>>,
    buffers: Vec<Vec<u32>>,
    slots: Vec<Vec<u32>>,
    sels: Vec<Vec<u32>>,
    capacities: Vec<u32>,
    /// Each queue's control words' first, in the run's control words.
    queue_at: Vec<usize>,
    ran: Vec<(&'static str, u32)>,
    libs: Vec<String>,
    /// The scratch's arena: its bytes (the most a launch took), and each grow (room, bytes, kept).
    scratch: u64,
    grows: Vec<(usize, u64, u64)>,
    /// Each reset's fill (its buffer, words and value).
    fills: Vec<(Arg, u32, u32)>,
    /// Whether it parks a loop the device ends after each turn (a launcher whose park costs nothing).
    each: bool,
}

fn arg_of(l: &Launch, row: &str) -> Arg {
    l.buffers.iter().find(|(r, _)| *r == row).unwrap_or_else(|| panic!("{}: no row {row}", l.kernel.name)).1
}

fn scalar_of(l: &Launch, name: &str) -> u32 {
    l.scalars.iter().find(|(r, _)| *r == name).map(|(_, v)| *v as u32).unwrap_or_else(|| panic!("{}: no scalar {name}", l.kernel.name))
}

impl Sim {
    fn new(params: Vec<Vec<u32>>) -> Sim {
        Sim { params, ..Default::default() }
    }

    fn mem(&mut self, a: Arg) -> (&mut Vec<u32>, usize) {
        match a {
            Arg::Param(i) => (&mut self.params[i], 0),
            Arg::ParamSlice(i, off) => (&mut self.params[i], (off / 4) as usize),
            Arg::Buffer(b) => (&mut self.buffers[b], 0),
            Arg::BufferSlice(b, off) => (&mut self.buffers[b], (off / 4) as usize),
            Arg::Room(r) => (&mut self.rooms[r], 0),
            Arg::RoomSlice(r, off) => (&mut self.rooms[r], (off / 4) as usize),
            Arg::QueueSlots(q) => (&mut self.slots[q], 0),
            Arg::Sel(s) => (&mut self.sels[s], 0),
            Arg::Control(at) => (&mut self.control, at as usize),
            Arg::Word(_) | Arg::QueueControl(_) | Arg::Scratch => unreachable!("the lowering binds them as control words, the launcher its scratch"),
        }
    }
    fn get(&mut self, a: Arg, i: usize) -> u32 {
        let (m, o) = self.mem(a);
        m[o + i]
    }
    fn set(&mut self, a: Arg, i: usize, v: u32) {
        let (m, o) = self.mem(a);
        m[o + i] = v;
    }

    /// The groups of `l`: its `GRID groups` row over its scalars and its tuneables' defaults; gated, what the gate
    /// wrote. The gate's code runs first.
    fn groups(&mut self, l: &Launch) -> Result<u32, String> {
        let known = |n: &str| -> Option<i64> {
            if let Some((_, v)) = l.scalars.iter().find(|(r, _)| *r == n) {
                return Some(*v);
            }
            let r = l.kernel.rows.iter().find(|r| r.access == "TUNE" && r.name == n)?;
            gate::RowExpr::parse(r.bounds).ok()?.eval(&|_| None).ok().map(|v| v[0])
        };
        let most: Vec<u64> = gate::RowExpr::parse(gate::groups_row(l.kernel).unwrap())?.eval(&known)?.into_iter().map(|g| g as u64).collect();
        let mut code = l.pre.to_vec();
        if let Some(g) = l.gated.as_ref().filter(|_| !l.again) {
            let over = g.over.map(|(extent, value)| gate::Over { kernel: l.kernel, extent, value, known: &known });
            code.extend(gate::counts(g.counts, g.chain, &most, over.as_ref())?.0);
        }
        gate::run(&code, &mut self.control)?;
        Ok(match &l.gated {
            Some(g) => self.control[g.counts as usize..g.counts as usize + 3].iter().product(),
            None => most.iter().product::<u64>() as u32,
        })
    }
}

impl Launcher for Sim {
    fn begin(&mut self, layout: &Layout) -> Result<(), String> {
        self.control = layout.control.clone();
        self.rooms = layout.rooms.iter().map(|r| vec![0; r.bytes as usize / 4]).collect();
        self.buffers = layout.buffers.iter().map(|&b| vec![0; (b as usize).div_ceil(4)]).collect();
        self.slots = layout.queues.iter().map(|&(_, cap)| vec![0; cap as usize]).collect();
        self.capacities = layout.queues.iter().map(|q| q.1).collect();
        self.queue_at = layout.queues.iter().map(|q| q.0 as usize).collect();
        self.sels = vec![Vec::new(); layout.sels];
        Ok(())
    }

    fn gate(&mut self, code: &[u32]) -> Result<(), String> {
        gate::run(code, &mut self.control)
    }

    fn launch(&mut self, l: &Launch) -> Result<(), String> {
        let groups = self.groups(l)?;
        self.ran.push((l.kernel.name, groups));
        // Its scratch from the arena, its row's bytes: the arena the largest launch's.
        for r in l.kernel.rows.iter().filter(|r| r.access == "SCRATCH" && arg_of(l, r.name) == Arg::Scratch) {
            let n = gate::RowExpr::parse(r.bounds)?.eval(&|n| l.scalars.iter().find(|(m, _)| *m == n).map(|(_, v)| *v))?.iter().product::<i64>();
            self.scratch = self.scratch.max(4 * n as u64);
        }
        match l.kernel.name {
            "emit" | "emitSum" => {
                let (counts, out, room, n) = (arg_of(l, "counts"), arg_of(l, "out"), arg_of(l, "outRoom"), scalar_of(l, "n"));
                let mut total = 0;
                for i in 0..groups.min(n) {
                    let c = self.get(counts, i as usize);
                    total += c;
                    // `uglycl_room_take`: the need grows by all it asks; it writes only within the capacity.
                    let at = self.get(room, 1);
                    self.set(room, 1, at + c);
                    if at + c <= self.get(room, 0) {
                        for j in 0..c {
                            self.set(out, (at + j) as usize, i * 1000 + j);
                        }
                    }
                }
                if l.kernel.name == "emitSum" {
                    let sum = arg_of(l, "sum");
                    let had = self.get(sum, 0);
                    self.set(sum, 0, had + total);
                }
            }
            "put" => {
                let (n, v, out) = (scalar_of(l, "n"), scalar_of(l, "v"), arg_of(l, "out"));
                for i in 0..n {
                    self.set(out, i as usize, v);
                }
            }
            "fill" => {
                let (n, v, out) = (scalar_of(l, "n"), scalar_of(l, "v"), arg_of(l, "out"));
                for i in 0..groups * 4 {
                    if i < n {
                        self.set(out, i as usize, v);
                    }
                }
            }
            "bump" if groups > 0 => {
                let b = arg_of(l, "b");
                let v = self.get(b, 0);
                self.set(b, 0, v + 1);
            }
            "countDown" if groups > 0 => {
                let c = arg_of(l, "c");
                let v = self.get(c, 0);
                self.set(c, 0, v.saturating_sub(1));
            }
            "setDepth" if groups > 0 => {
                let d = arg_of(l, "depth");
                self.set(d, 0, scalar_of(l, "active"));
                self.set(d, 1, scalar_of(l, "buckets"));
            }
            // A worker of each group takes one item (a budget of 1): the queue's protocol, one thread at a time.
            "visit" => {
                let (slots, control, visits, nodes) = (arg_of(l, "slots"), arg_of(l, "control"), arg_of(l, "visits"), scalar_of(l, "nodes"));
                for _ in 0..groups {
                    let (head, tail) = (self.get(control, 0), self.get(control, 1));
                    if head >= tail {
                        break;
                    }
                    self.set(control, 0, head + 1);
                    let item = self.get(slots, head as usize) - 1;
                    let v = self.get(visits, item as usize);
                    self.set(visits, item as usize, v + 1);
                    for c in [2 * item + 1, 2 * item + 2] {
                        if c < nodes {
                            let t = self.get(control, 1);
                            self.set(slots, t as usize, c + 1);
                            self.set(control, 1, t + 1);
                            let a = self.get(control, 2);
                            self.set(control, 2, a + 1);
                        }
                    }
                    let a = self.get(control, 2);
                    self.set(control, 2, a - 1);
                }
            }
            // `ukl/uglycl.h`'s `uglycl_kind_item`: strided, a thread an item of the list, its own kind's; compacted,
            // a thread an item of its range.
            "kindA" | "kindB" => {
                let (sel, info, out) = (arg_of(l, "kindSel"), arg_of(l, "kindInfo"), arg_of(l, "out"));
                let inf: Vec<u32> = (0..5).map(|i| self.get(info, i)).collect();
                for t in 0..groups * 2 {
                    let item = if inf[0] == 0 {
                        (t < inf[4] && self.get(sel, t as usize) == inf[1]).then_some(t)
                    } else {
                        (t < inf[3]).then(|| self.get(sel, (inf[2] + t) as usize))
                    };
                    if let Some(i) = item {
                        self.set(out, i as usize, inf[1] * 100 + i);
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn runtime(&mut self, op: &Runtime, pre: &[u32], gated: Option<Gated>) -> Result<(), String> {
        let mut code = pre.to_vec();
        if let Some(g) = &gated {
            code.extend(gate::counts(g.counts, g.chain, &[1], None)?.0);
        }
        gate::run(&code, &mut self.control)?;
        if gated.is_some_and(|g| self.control[g.counts as usize] == 0) {
            return Ok(());
        }
        match *op {
            Runtime::Seed { queue, from, count } => {
                let cap = self.capacities[queue] as usize;
                for i in 0..cap {
                    let v = if i < count as usize { self.get(from, i) + 1 } else { 0 };
                    self.slots[queue][i] = v;
                }
                let ctl = self.queue_at[queue];
                self.control[ctl..ctl + 5].copy_from_slice(&[0, count, count, 0, 0]);
            }
            Runtime::KindCount { kinds, n, base, arms } => {
                for i in 0..n as usize {
                    let k = self.get(kinds, i);
                    for a in 0..arms {
                        if self.control[(base + 8 * a + 1) as usize] == k {
                            self.control[(base + 8 * a + 3) as usize] += 1;
                        }
                    }
                }
            }
            Runtime::Fill { target, words, value } => {
                self.fills.push((target, words, value));
                for i in 0..words as usize {
                    self.set(target, i, value);
                }
            }
            Runtime::KindScatter { kinds, n, base, arms, sel } => {
                self.sels[sel] = vec![u32::MAX; n as usize];
                for i in 0..n {
                    let k = self.get(kinds, i as usize);
                    for a in 0..arms {
                        if self.control[(base + 8 * a + 1) as usize] == k {
                            let at = (base + 8 * a + 5) as usize;
                            let p = self.control[at];
                            self.control[at] += 1;
                            self.sels[sel][p as usize] = i;
                        }
                    }
                }
            }
        }
        Ok(())
    }

    fn library(&mut self, op: &'static Declared, buffers: &[(&'static str, Arg)], scalars: &[(&'static str, i64)]) -> Result<(), String> {
        self.libs.push(format!("{} {buffers:?} {scalars:?}", op.name));
        if op.name == "scan" {
            let (i, o) = (buffers[0].1, buffers[1].1);
            let n = scalars[0].1 as usize;
            let mut sum = 0u32;
            for k in 0..=n {
                self.set(o, k, sum);
                if k < n {
                    sum = sum.wrapping_add(self.get(i, k));
                }
            }
        }
        Ok(())
    }

    fn end(&mut self) -> Result<Vec<u32>, String> {
        Ok(self.control.clone())
    }

    fn park(&mut self, slots: &[u32]) -> Result<Vec<u32>, String> {
        Ok(slots.iter().map(|&s| self.control[s as usize]).collect())
    }

    fn batch(&self, done: u64) -> u64 {
        if self.each { 1 } else { done.max(1) }
    }

    fn grow(&mut self, room: usize, bytes: u64, keep: u64) -> Result<(), String> {
        self.grows.push((room, bytes, keep));
        let mut grown = vec![u32::MAX; bytes as usize / 4];
        let keep = keep as usize / 4;
        grown[..keep].copy_from_slice(&self.rooms[room][..keep]);
        self.rooms[room] = grown;
        Ok(())
    }
}

/// `text` checked and run on a `Sim` holding `params` (each buffer parameter's values; a scalar's is empty).
fn sim(text: &str, params: Vec<Vec<u32>>, scalars: &[(&str, i64)]) -> (Checked, Report, Sim) {
    let c = checked(text).unwrap_or_else(|e| panic!("{e:#?}"));
    let mut s = Sim::new(params);
    let r = run(&c, scalars, &mut s).unwrap_or_else(|e| panic!("{e}"));
    (c, r, s)
}

/// A condition on a word is the device's: the gate writes its flag, and each launch under it is launched with the
/// counts the gate wrote. A grid over a word is that word's, at most the host's.
#[test]
fn a_condition_on_a_word_is_the_devices() {
    let text = "
(define (words n out flags)
  (word c uint32_t #:init 3)
  (word depth Depth)
  (setDepth #:depth depth #:active 2 #:buckets 6)
  (when (> depth.active 1)
    (fill #:out out #:n n #:v 7 #:over (i depth.buckets)))
  (if (= c 0)
      (fill #:out flags #:n 1 #:v 1)
      (fill #:out flags #:n 1 #:v 2)))";
    let (c, r, s) = sim(text, vec![vec![], vec![0; 16], vec![0]], &[("n", 16)]);
    assert!(c.device());
    assert_eq!(s.params[1], [[7; 8], [0; 8]].concat(), "ceilDiv(6, 4) groups of 4");
    assert_eq!(s.params[2], [2]);
    assert_eq!((r.launches, r.bound), (4, 4));
    assert_eq!(s.ran, [("setDepth", 1), ("fill", 2), ("fill", 0), ("fill", 1)]);
    assert_eq!(r.word(&c, "depth"), Some(&[2, 6][..]));
    assert_eq!(r.word(&c, "c"), Some(&[3][..]));
    // Over a word past the host's most: the host's.
    let (_, _, s) = sim(&text.replace("#:buckets 6", "#:buckets 600"), vec![vec![], vec![0; 16], vec![0]], &[("n", 16)]);
    assert_eq!(s.params[1], [7; 16]);
}

/// A loop until a word holds: the device decides its end, and the host launches its turns in batches (1, 1, 2, 4,
/// ...), a park reading the loop's flag after each: never its most turns. Its 3 turns are 4 launched (2 batches of 1,
/// one of 2, the last turn's launches running no groups), whatever its most.
#[test]
fn a_loop_until_a_word_ends_on_the_device() {
    let text = "
(define (countdown most b)
  (word c uint32_t #:init 3)
  (loop #:most most #:until (= c 0)
    (countDown #:c c)
    (bump #:b b)))";
    for most in [10, 100_000] {
        let (c, r, s) = sim(text, vec![vec![], vec![0]], &[("most", most)]);
        assert_eq!(c.launches.to_string(), "(* most 2)");
        assert_eq!((r.launches, r.bound, r.polls), (8, 2 * most, 3));
        assert_eq!(s.params[1], [3]);
        assert_eq!(r.word(&c, "c"), Some(&[0][..]));
        assert_eq!(s.ran.iter().filter(|(_, g)| *g > 0).count(), 6);
    }
    // Fewer turns than it needs: the word is where they left it.
    let (c, r, s) = sim(text, vec![vec![], vec![0]], &[("most", 2)]);
    assert_eq!((s.params[1][0], r.word(&c, "c")), (2, Some(&[1][..])));
    // A launcher that parks each turn launches the turns it needs and one more (the one that reads the word holds).
    let c = checked(text).unwrap_or_else(|e| panic!("{e:#?}"));
    let mut each = Sim { each: true, ..Sim::new(vec![vec![], vec![0]]) };
    let r = run(&c, &[("most", 100_000)], &mut each).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!((r.launches, r.polls, each.params[1][0]), (6, 3, 3));
}

/// A long loop's launches are at most twice the turns it runs and one more, its parks the log of them.
#[test]
fn a_long_loop_launches_twice_its_turns_at_most() {
    let text = "
(define (countdown most b)
  (word c uint32_t #:init 0)
  (put #:out b #:n 1 #:v 0)
  (loop #:most most #:until (= c 0)
    (countDown #:c c)
    (bump #:b b)))";
    for turns in [1u32, 2, 3, 5, 17, 100, 1000] {
        let t = text.replace("#:init 0", &format!("#:init {turns}"));
        let (_, r, s) = sim(&t, vec![vec![], vec![0]], &[("most", 1 << 20)]);
        assert_eq!(s.params[1][0], turns);
        let launched = (r.launches - 1) / 2;
        assert!(launched >= u64::from(turns) && launched <= 2 * u64::from(turns) + 1, "{turns} turns: {launched} launched");
        assert!(r.polls <= 2 + u64::from(32 - turns.leading_zeros()), "{turns} turns: {} parks", r.polls);
    }
}

/// `(at w)`: a word's place among the control words, the host's value, which a kernel that writes the word in the
/// control words is told.
#[test]
fn at_gives_a_words_control_index() {
    let text = "
(define (places out)
  (word a uint32_t)
  (word c uint32_t)
  (put #:out out #:n 1 #:v (at c)))";
    let (c, r, s) = sim(text, vec![vec![0]], &[]);
    let at = r.layout.words[c.words.iter().position(|w| w.name == "c").expect("c")];
    assert_eq!((s.params[0][0], at), (at, 4));
    assert_eq!(checked("(define (p out) (put #:out out #:n 1 #:v (at x)))").unwrap_err(), ["p: line 1: put's #:v takes (at x), and x is no word"]);
}

/// A break under a condition of the device's clears its loop's flag: the rest of the turn and the turns after are
/// launched and run no groups. A break under the host's ends the loop on the host.
#[test]
fn a_break_is_the_devices_or_the_hosts() {
    let text = "
(define (breaks n b hb)
  (word c uint32_t #:init 2)
  (do ((d 0 (+ d 1))) ((= d n))
    (bump #:b b)
    (when (= c d) (break))
    (bump #:b hb)))";
    let (_, r, s) = sim(text, vec![vec![], vec![0], vec![0]], &[("n", 5)]);
    // Its 3 turns in batches of 1, 1 and 2: 4 launched, the last running no groups.
    assert_eq!((s.params[1][0], s.params[2][0], r.launches, r.polls), (3, 2, 8, 3));
    let (c, r, s) = sim(&text.replace("(= c d)", "(= d 2)"), vec![vec![], vec![0], vec![0]], &[("n", 5)]);
    assert_eq!((s.params[1][0], s.params[2][0], r.launches, r.gates), (3, 2, 5, 0));
    assert!(!c.sites.iter().any(|s| s.over.is_some()));
    // A loop of its own: the inner break ends the inner loop.
    let nested = "
(define (nested n b)
  (word c uint32_t #:init 1)
  (do ((d 0 (+ d 1))) ((= d n))
    (loop #:most 3
      (bump #:b b)
      (when (= c 1) (break)))))";
    let (_, r, s) = sim(nested, vec![vec![], vec![0]], &[("n", 4)]);
    // Each inner loop parked after its first turn, which broke it.
    assert_eq!((s.params[1][0], r.launches, r.polls), (4, 4, 4));
}

/// A queue seeded from a buffer and drained: each drain's turn launches the worker while an item is active; a tree's
/// nodes, each pushing its children, are each visited once.
#[test]
fn a_queue_is_seeded_and_drained() {
    let text = "
(define (tree nodes workers visits start)
  (queue work #:capacity nodes)
  (seed work #:from start #:count 1)
  (drain work #:most nodes
    (visit #:slots work.slots #:control work.control #:visits visits
           #:nodes nodes #:capacity work.capacity #:workers workers)))";
    let (_, r, s) = sim(text, vec![vec![], vec![], vec![0; 10], vec![0]], &[("nodes", 10), ("workers", 2)]);
    assert_eq!(s.params[2], [1; 10]);
    let ctl = r.layout.queues[0].0 as usize;
    assert_eq!(r.control[ctl..ctl + 4], [10, 10, 0, 0], "head, tail, none active, no overflow");
    // Its 5 turns in batches of 1, 1, 2 and 4: 8 launched, never its most (10).
    assert_eq!((r.launches, r.polls), (8, 4));
    // Two workers a launch: 5 launches run, the rest none.
    assert_eq!(s.ran.iter().filter(|(_, g)| *g > 0).count(), 5);
    assert_eq!(r.runtime, 1);
}

/// A launch by kind, compacted or strided: each arm's kernel takes its own kind's items, and a kind no arm has is
/// left; both forms write the same.
#[test]
fn a_launch_by_kind_in_both_forms() {
    let text = "
(define (kinds n kinds out)
  (by-kind #:kinds kinds #:n n #:form compacted
    (0 (kindA #:out out #:n n))
    (1 (kindB #:out out #:n n))))";
    let list = vec![0, 1, 2, 1, 0, 0, 1, 2, 1];
    let want: Vec<u32> = list.iter().enumerate().map(|(i, &k)| if k < 2 { k * 100 + i as u32 } else { u32::MAX }).collect();
    let (c, r, s) = sim(text, vec![vec![], list.clone(), vec![u32::MAX; 9]], &[("n", 9)]);
    assert_eq!(s.params[2], want);
    assert_eq!((r.launches, r.runtime), (2, 2));
    assert_eq!(c.launches.to_string(), "2");
    // The arms' groups are their counts': 4 items of kind 1, 3 of kind 0, 2 a group.
    assert_eq!(s.ran, [("kindA", 2), ("kindB", 2)]);
    for form in ["strided", ""] {
        let t = text.replace("#:form compacted", if form.is_empty() { "" } else { "#:form strided" });
        let (_, r, s) = sim(&t, vec![vec![], list.clone(), vec![u32::MAX; 9]], &[("n", 9)]);
        assert_eq!((s.params[2].clone(), r.runtime), (want.clone(), 0), "{form:?}");
    }
}

/// A library operator is called with its buffers and scalars.
#[test]
fn a_library_operator_is_called() {
    let (_, r, s) = sim("(define (p n a b) (scan #:in a #:out b #:n n))", vec![vec![], vec![3, 1, 4, 1], vec![0; 5]], &[("n", 4)]);
    assert_eq!(s.params[2], [0, 3, 4, 8, 9]);
    assert_eq!(s.libs, [r#"scan [("in", Param(1)), ("out", Param(2))] [("n", 4)]"#]);
    assert_eq!(r.launches, 1);
}

/// A call of another program is its body, its parameters the call's arguments and its words its own.
#[test]
fn a_call_is_the_called_programs_body() {
    let text = "
(define (main n out)
  (call fillTwice #:o out #:m n)
  (call fillTwice #:o out #:m 2))
(define (fillTwice o m)
  (word c uint32_t #:init 1)
  (do ((d 0 (+ d 1))) ((= d 1))
    (when (= c 1) (fill #:out o #:n m #:v m))))";
    let (c, r, s) = sim(text, vec![vec![], vec![0; 4]], &[("n", 4)]);
    assert_eq!(s.params[1], [2, 2, 4, 4]);
    assert_eq!(c.words.iter().map(|w| w.name.as_str()).collect::<Vec<_>>(), ["fillTwice~1~c", "fillTwice~2~c"]);
    assert_eq!(r.launches, 2);
    let errs = parse("(define (a x) (call b #:y x))\n(define (b y) (call a #:x y))").unwrap_err();
    assert_eq!(errs, "a: line 2: a calls itself (through a → b)", "at the call that closes the cycle");
    assert_eq!(parse("(define (a x) (call b #:z x))\n(define (b y) (k #:y y))").unwrap_err(), "a: line 1: call b: #:z is none of its parameters");
}

/// The checker holds the device's names to the device: a word is no host value, a `WORD` row takes a word, a
/// field is a `uint32_t` one, a grid is made over a dimension, and a library operator is not gated.
#[test]
fn the_checker_keeps_words_on_the_device() {
    let base = "
(define (p n out b)
  (word c uint32_t)
  (word depth Depth)
  BODY)";
    let errs = |body: &str| checked(&base.replace("BODY", body)).unwrap_err();
    assert_eq!(errs("(fill #:out out #:n c #:v 1)"), ["p: line 5: fill's #:n names c, a word: the host reads no device data (decision 1)"]);
    assert_eq!(errs("(do ((d 0 (+ d 1))) ((= d c)) (bump #:b b))"), ["p: line 5: loop d's range names c, a word: the host reads no device data (decision 1)"]);
    assert_eq!(errs("(countDown #:c b)"), ["p: line 5: countDown's #:c is a WORD row: pass it a word (`(word name type)`), not the parameter b"]);
    assert_eq!(errs("(when (> depth.nothing 0) (bump #:b b))"), ["p: line 5: a condition names depth.nothing: depth is a Depth, read by its uint32_t fields (`depth.field`)"]);
    assert_eq!(errs("(when (> c 0) (scan #:in b #:out out #:n n))"), ["p: line 5: scan: a library operator under a condition of the device's: its launches are its own, not gated"]);
    assert_eq!(errs("(break)"), ["p: line 5: `(break)` outside a loop"]);
    assert_eq!(errs("(fill #:out out #:n n #:v 1 #:over (j c))"), ["p: line 5: fill: #:over j, which is none of its dimensions (`DOMAIN` rows)"]);
    assert_eq!(errs("(setDepth #:depth c #:active 1 #:buckets 1)"), ["p: line 5: setDepth's #:depth is a Depth, and c is a uint32_t"]);
    assert_eq!(errs("(by-kind #:kinds b #:n n (0 (kindA #:out out #:n n #:kindSel b)))"), ["p: line 5: kindA: #:kindSel is a launch by kind's: it binds it"]);
    assert_eq!(errs("(by-kind #:kinds b #:n n (0 (fill #:out out #:n n #:v 1)))").len(), 2, "fill reads no kindSel or kindInfo");
}

// --- Decision 0731 §3: rooms that park, grow and run again; restartable launches; scratch.

const EMIT: &str = "
(define (emits n counts)
  (room out uint32_t #:capacity 4)
  (emit #:counts counts #:out out #:outRoom out.control #:n n)
  (emit #:counts counts #:out out #:outRoom out.control #:n n))
";

/// A launch past its room parks the run; the room grows to what it needed (twice its average need, plus the
/// margin), keeping what the launches before wrote, and the launch runs again. The next run's room is sized from
/// this one's need, and comes up short no more.
#[test]
fn a_short_room_parks_grows_and_runs_again() {
    let c = checked(EMIT).unwrap_or_else(|e| panic!("{e:#?}"));
    let counts = vec![3, 0, 5, 2];
    let mut rooms = Rooms::default();
    let mut s = Sim::new(vec![vec![], counts.clone()]);
    let r = run_kept(&c, &[("n", 4)], &mut s, &mut rooms).unwrap_or_else(|e| panic!("{e}"));
    // The first emit (10 of 4) is short: grown to twice its need, plus the margin, nothing kept; the second fits.
    assert_eq!((r.parks, r.reruns, r.launches), (3, 1, 2));
    assert_eq!(s.grows, vec![(0, 4 * (2 * 10 + ROOM_MARGIN), 0)]);
    assert_eq!(r.needs, vec![20]);
    let want: Vec<u32> = [0u32, 2, 3].iter().flat_map(|&i| (0..counts[i as usize]).map(move |j| i * 1000 + j)).collect();
    let both: Vec<u32> = want.iter().chain(&want).copied().collect();
    assert_eq!(&s.rooms[0][..20], &both[..], "each emit's values, the rerun's in place of the short one's");
    assert_eq!(rooms.runs("out"), 1);
    let mut s2 = Sim::new(vec![vec![], counts]);
    let r2 = run_kept(&c, &[("n", 4)], &mut s2, &mut rooms).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!((r2.parks, r2.reruns), (2, 0), "sized from the run before: twice its need, plus the margin");
    assert_eq!(r2.layout.rooms[0].capacity as u64, 2 * 20 + ROOM_MARGIN);
}

/// A room kept short across the second launch: grown with what the first wrote kept.
#[test]
fn a_grow_keeps_what_the_launches_before_wrote() {
    let c = checked(EMIT).unwrap_or_else(|e| panic!("{e:#?}"));
    let mut s = Sim::new(vec![vec![], vec![1, 1, 1, 0]]);
    let mut rooms = Rooms::default();
    let r = run_kept(&c, &[("n", 4)], &mut s, &mut rooms).unwrap_or_else(|e| panic!("{e}"));
    // 3 fit the room of 4; the second emit's 3 more do not: the grow keeps the first's 3.
    assert_eq!(r.reruns, 1);
    assert_eq!(s.grows, vec![(0, 4 * (2 * 6 + ROOM_MARGIN), 12)], "twice its need, plus the margin");
    assert_eq!(&s.rooms[0][..6], &[0, 1000, 2000, 0, 1000, 2000]);
}

/// A grow past the run's budget ends the run at once, naming the memory it needs.
#[test]
fn a_grow_past_the_budget_dies_naming_its_need() {
    let c = checked(EMIT).unwrap_or_else(|e| panic!("{e:#?}"));
    let mut s = Sim::new(vec![vec![], vec![3, 0, 5, 2]]);
    let e = run_kept(&c, &[("n", 4)], &mut s, &mut Rooms::with_budget(64)).unwrap_err();
    assert!(e.contains("room out needs 10 elements (40 bytes") && e.contains("past its budget of 64 bytes"), "{e}");
    assert!(s.grows.is_empty());
}

/// A launch that may come up short runs again from its inputs: what it reads and writes is declared with its default
/// (`#:accumulates`), written before each run; its room's control words are its own; `#:accumulates` is only a short
/// one's, and only of what it reads and writes.
#[test]
fn a_launch_that_may_come_up_short_is_restartable() {
    let prog = |call: &str| format!("(define (p n counts total)\n  (room out uint32_t #:capacity 4)\n  {call})");
    let e = checked(&prog("(emitSum #:counts counts #:out out #:sum total #:n n)")).unwrap_err();
    assert!(e.iter().any(|e| e.contains("emitSum may come up short and run again, and it reads and writes total (#:sum): declare it `#:accumulates ((total default))`")), "{e:#?}");
    let c = checked(&prog("(emitSum #:counts counts #:out out #:sum total #:n n #:accumulates ((total 0)))")).unwrap_or_else(|e| panic!("{e:#?}"));
    assert_eq!(c.sites[0].rooms, vec![0]);
    // 8 values in a room of 4: the sum reset to 0 before the run again, so it is that run's, not both runs'.
    let mut s = Sim::new(vec![vec![], vec![4, 4], vec![5]]);
    let r = run(&c, &[("n", 2)], &mut s).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!((r.reruns, s.params[2][0]), (1, 8), "the rerun's sum, from its default");
    assert_eq!(s.fills, vec![(Arg::Param(2), 1, 0), (Arg::Param(2), 1, 0)], "the default before each run, over #:sum's [1]");
    let e = checked(&prog("(emitSum #:counts counts #:out out #:sum total #:n n #:accumulates ((counts 0) (total 0)))")).unwrap_err();
    assert!(e.iter().any(|e| e.contains("#:accumulates counts, which it does not read and write")), "{e:#?}");
    let e = checked(&prog("(emitSum #:counts counts #:out out #:sum total #:n n #:accumulates (total))")).unwrap_err();
    assert!(e.iter().any(|e| e.contains("#:accumulates total, a buffer: give its default")), "{e:#?}");
    let e = checked(&prog("(emit #:counts counts #:out out #:outRoom total #:n n)")).unwrap_err();
    assert!(e.iter().any(|e| e.contains("it writes room out (#:out), and is not passed out.control")), "{e:#?}");
    let e = checked("(define (p n v out) (fill #:out out #:n n #:v v #:accumulates ((out 0))))").unwrap_err();
    assert!(e.iter().any(|e| e.contains("#:accumulates on a launch that writes no room")), "{e:#?}");
}

/// A `SCRATCH` row not passed is the run's arena's, the arena the largest launch's scratch, not their sum; passed
/// (by hand), the buffer it is passed, and no part of the arena.
#[test]
fn scratch_is_the_arenas_and_its_peak_not_its_sum() {
    let text = "
(define (p counts)
  (room out uint32_t #:capacity 64)
  (emit #:counts counts #:out out #:n 8)
  (emit #:counts counts #:out out #:n 5))";
    let (_, _, s) = sim(text, vec![vec![0; 8]], &[]);
    assert_eq!(s.scratch, 4 * 8);
    let by_hand = "(define (p counts tmp) (room out uint32_t #:capacity 64) (emit #:counts counts #:out out #:tmp tmp #:n 8))";
    let (c, _, s) = sim(by_hand, vec![vec![0; 8], vec![0; 8]], &[]);
    assert_eq!(c.sites[0].buffers.iter().find(|(r, _)| *r == "tmp").map(|x| x.1), Some(Ref::Param(1)));
    assert_eq!(s.scratch, 0, "a scratch row passed takes no part of the arena");
}

/// `...` binds each row not passed by its name: the program's name spelled as the row, or in Scheme's spelling
/// (`numRows` by `num-rows`); what is passed is as passed; a name both ways, or none, is an error. A room's control
/// words and a scratch row are the run's without it.
#[test]
fn dots_bind_the_rows_not_passed_by_their_names() {
    let text = "(define (p n-levels naf buckets depth-info nab) (do ((d 0 (+ d 1))) ((= d n-levels)) (splitKernel ...) (clearKernel #:bucketsOut buckets ...)))";
    let c = checked(text).unwrap_or_else(|e| panic!("{e:#?}"));
    assert_eq!(c.sites[0].buffers, [("buckets", Ref::Param(2)), ("depthInfo", Ref::Param(3))]);
    assert_eq!(c.sites[0].scalars, [("naf", Expr::Name("naf".into()))]);
    assert_eq!(c.sites[1].buffers, [("bucketsOut", Ref::Param(2))]);
    assert_eq!(c.sites[1].scalars, [("nab", Expr::Name("nab".into()))]);
    let e = checked("(define (p naf buckets depth-info depthInfo) (splitKernel ...))").unwrap_err();
    assert!(e.iter().any(|e| e.contains("`...` binds #:depthInfo to depthInfo or depth-info, and both are names of the program's: pass it")), "{e:#?}");
    let e = checked("(define (p naf buckets) (splitKernel ...))").unwrap_err();
    assert!(e.iter().any(|e| e.contains("splitKernel: no argument for #:depthInfo, and `...` finds no depthInfo or depth-info to bind it to")), "{e:#?}");
    // A called program's `...` binds by its own names.
    let text = "(define (p n-levels naf b d) (call levels #:naf naf #:buckets b #:depth-info d))\n(define (levels naf buckets depth-info) (splitKernel ...))";
    let c = check(link(&parse_programs(text).unwrap(), "p").unwrap(), &KERNELS, &STRUCTS).unwrap_or_else(|e| panic!("{e:#?}"));
    assert_eq!(c.sites[0].buffers, [("buckets", Ref::Param(2)), ("depthInfo", Ref::Param(3))]);
    // The room's control words, from its row's bound (`[outRoom[0]]`), and the scratch: the run's.
    let c = checked("(define (p n counts) (room out #:capacity 4) (emit ...))").unwrap_or_else(|e| panic!("{e:#?}"));
    assert_eq!(c.sites[0].buffers, [("counts", Ref::Param(1)), ("out", Ref::Room(0)), ("tmp", Ref::Scratch), ("outRoom", Ref::RoomControl(0))]);
}

/// A word's and a room's type may be left out: it is the type of the rows it is passed to, which must agree.
#[test]
fn a_words_and_a_rooms_type_are_their_rows() {
    let c = checked("(define (p n counts) (room out #:capacity 4) (word depth) (setDepth #:depth depth #:active 1 #:buckets 1) (emit ...))").unwrap_or_else(|e| panic!("{e:#?}"));
    assert_eq!((c.rooms[0].ty.as_str(), c.rooms[0].element_bytes, c.words[0].ty.as_str()), ("uint32_t", 4, "Depth"));
    let e = checked("(define (p n out) (word c) (fill #:out out #:n n #:v 1))").unwrap_err();
    assert!(e.iter().any(|e| e.contains("word c: no row it is passed to gives its type: give it")), "{e:#?}");
    let e = checked("(define (p) (word c) (countDown #:c c) (setDepth #:depth c #:active 1 #:buckets 1))").unwrap_err();
    assert!(e.iter().any(|e| e.contains("word c is passed to rows of uint32_t and Depth: give its type")), "{e:#?}");
}

/// A phase parks once, at its end, and runs all its launches again where a room they write came up short: the rooms
/// back to their needs before the phase, what it reads and writes to its defaults (a buffer's by the runtime, a
/// word's to its `#:init` by the gate).
#[test]
fn a_phase_parks_once_and_runs_again_together() {
    let text = "
(define (p n counts total)
  (room out #:capacity 4)
  (word c uint32_t #:init 5)
  (phase #:accumulates ((total 0) c)
    (emitSum #:counts counts #:out out #:sum total #:n n)
    (countDown #:c c)
    (emit ...)))";
    let mut s = Sim::new(vec![vec![], vec![2, 3], vec![9]]);
    let c = checked(text).unwrap_or_else(|e| panic!("{e:#?}"));
    let r = run(&c, &[("n", 2)], &mut s).unwrap_or_else(|e| panic!("{e}"));
    // 5 then 5 more in a room of 4: one park finds 10, the room grows, the phase runs again, one park finds it fits.
    assert_eq!((r.parks, r.reruns, r.launches), (2, 1, 3));
    assert_eq!(s.grows, vec![(0, 4 * (2 * 10 + ROOM_MARGIN), 0)]);
    assert_eq!(r.needs, vec![10]);
    assert_eq!(s.params[2][0], 5, "total from its default, the last run's");
    assert_eq!(r.word(&c, "c"), Some(&[4][..]), "c from its #:init, counted down once");
    let want: Vec<u32> = [0u32, 0, 1, 1, 1].iter().zip([0, 1, 0, 1, 2]).map(|(i, j)| i * 1000 + j).collect();
    assert_eq!(&s.rooms[0][..10], &[&want[..], &want[..]].concat()[..]);
}

/// What a phase may not hold or leave unreset: each an error.
#[test]
fn a_phase_is_restartable_or_refused() {
    let prog = |body: &str| format!("(define (p n counts total out2 v)\n  (room out uint32_t #:capacity 4)\n  (word c uint32_t)\n  (queue q #:capacity 8)\n  {body})");
    let errs = |body: &str| checked(&prog(body)).unwrap_err();
    let has = |e: &[String], s: &str| assert!(e.iter().any(|e| e.contains(s)), "{s}: {e:#?}");
    has(&errs("(phase (fill #:out out2 #:n n #:v 1))"), "a phase whose launches write no room: it never runs again");
    has(&errs("(phase (when (= c 1) (emit ...)))"), "a condition of the device's in a phase");
    has(&errs("(phase (emit ...) (phase (emit ...)))"), "a phase in a phase");
    has(&errs("(do ((i 0 (+ i 1))) ((= i 2)) (phase (emit ...) (break)))"), "a break out of a phase");
    has(&errs("(phase (emit ...) (seed q #:from counts #:count 1))"), "no seed or launch by kind");
    has(&errs("(phase (emit ...) (countDown #:c c))"), "the phase may come up short and run again, and it reads and writes c (#:c)");
    has(&errs("(phase (emit ...) (bump #:b total #:accumulates ((total 0))))"), "bump: in a phase, #:accumulates is the phase's");
    // Written first by the phase's own launch, then read: nothing to reset. Written first in a loop: not sure.
    checked(&prog("(phase (put #:out out2 #:n n #:v 1) (bump #:b out2) (emit ...))")).unwrap_or_else(|e| panic!("{e:#?}"));
    has(&errs("(phase (do ((i 0 (+ i 1))) ((= i 2)) (put #:out out2 #:n n #:v 1)) (bump #:b out2) (emit ...))"), "reads and writes out2 (#:out)");
}

#[test]
fn working_buffers_slices_and_shifts() {
    let text = "
(define (p batches stride out)
  (buffer tmp uint32_t #:count (* batches stride))
  (do ((b 0 (+ b 1))) ((= b batches))
    (fill #:out (slice tmp (* b stride)) #:n stride #:v (+ (shl 1 b) (remainder b 2)))
    (fill #:out (slice out (* b stride)) #:n stride #:v (+ (shl 1 b) (remainder b 2)))))";
    let mut s = Sim::new(vec![vec![], vec![], vec![0; 12]]);
    let c = checked(text).unwrap_or_else(|e| panic!("{e:#?}"));
    let r = run(&c, &[("batches", 3), ("stride", 4)], &mut s).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(r.launches, 6);
    assert_eq!(s.params[2], vec![1, 1, 1, 1, 3, 3, 3, 3, 4, 4, 4, 4]);
    assert_eq!(s.buffers[0], vec![1, 1, 1, 1, 3, 3, 3, 3, 4, 4, 4, 4]);
}
