//! A kernel's SSA as Rust (design "Lanes from the SSA", step 3): the SSA the JIT compiles (`ssa`, `cl`), printed as
//! Rust over the target's registers (`rs::prelude`'s: `R<K>`, NEON's operations by name, each target's own).
//!
//! - **A value is plain**: a uniform one a Rust scalar of its type (an address a `u64`); a lanes one the registers of
//!   its lanes (32 bits a lane, a narrower integer extended as its type is, a `bool` all ones or none; 64 bits two
//!   sets of registers, the low halves then the high); a mask its lanes all ones or none. No value is generic, and no
//!   operation converts one form to another but a cast the SSA has.
//! - **Control flow is Rust's**, made from the SSA's blocks by their dominator tree (Ramsey, "Beyond Relooper",
//!   2022): a loop's header a `loop`, a block two or more blocks jump to a labelled block's end, a branch an `if`.
//!   The SSA branches only on uniform values (`ssa`'s lane model: a varying side is masks and selects, or behind its
//!   guard, `Fb::guard_pays`), so the Rust has no other branch.
//! - **Memory by the address's form** (as `cl`'s): a uniform address is a scalar's; a uniform base and each lane's
//!   32-bit index (a frame variable's, a buffer's element) a gather of the index's elements (`ld_u32`), consecutive
//!   lanes' a register's where every lane runs; any other address each lane's.
//! - **A function the SSA calls** is a Rust function, its frame past its caller's, inlined where the compiler finds it pays; the rest is inlined
//!   in the SSA already, each in its context.
//! - **A kernel is its group's chunks of `w` threads**: a barrier ends a region (`ssa::regions`), and every chunk runs
//!   a region before any runs the next, its values live across it saved in its state. A kernel with an operation of
//!   its SIMD group's lanes as a whole runs groups of one chunk.

use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;

use crate::Error;
use crate::k::{Builtin, Kind, M, Op, View};
use crate::rs::Target;
use crate::ssa::{Func, Inst, Lab, NONE, O, Shape, Ssa, V};

type R<T> = Result<T, Error>;

/// Whether Rust text `s` reads a value (`v` and a digit, not inside a name).
fn refs_value(s: &str) -> bool {
    let b = s.as_bytes();
    (0..b.len().saturating_sub(1)).any(|j| b[j] == b'v' && b[j + 1].is_ascii_digit() && (j == 0 || !(b[j - 1].is_ascii_alphanumeric() || b[j - 1] == b'_')))
}

fn err<T>(what: impl std::fmt::Display) -> R<T> {
    Err(Error(format!("the Rust of a kernel's SSA: {what}")))
}

/// The SIMD group's lanes in the SSA's frame layout (`run::W`): a variable's lanes are `W` apart.
const SG: u32 = crate::run::W as u32;

/// The bounds, in turn, on a function's values in the SSA at which a kernel too large to compile with its library's
/// choices (`Lib`) makes the function a call of its own too.
const LARGE_VALUES: [usize; 3] = [64, 16, 0];

/// A function of at most this many values in the SSA (after its simplification) is inlined at every call, where its
/// call's values specialize it: never a library's.
const TINY_VALUES: usize = 32;

/// The lines of a function the kernels share (`one_group`) at most that is `#[inline]`, as `rs`'s tree printer's.
const INLINE_LINES: usize = 12;

/// The values a function's copies may come to, across every kernel written together, inlined at each call: past it, the
/// function is a library's (`Lib`). The label passes' parent chase is on their hot path, inlined: its read of a
/// node's slot (`clif_f16_ld`, 381 values with what it inlines, 9 calls) and of its document (`tape_doc_at`). A call
/// the compiler chose not to inline, the gate's records went from 95.7 to 97.0 instructions a node.
pub const INLINED_VALUES: usize = 4096;

/// `INLINED_VALUES` for the CPU's own Cranelift JIT (`exec::compiled_kept`): priced separately from rustc/LLVM
/// because Cranelift's compile time grows superlinearly with per-function size. At 256 (with `TINY_VALUES = 32`
/// still inlined everywhere), Cranelift compile time on JSON tier 2 drops 2.6x vs 4096 with slightly faster
/// execution (`json_tier2_part1` launch sum 1.085 s vs 1.099 s; at 0 execution slows down ~1.35x).
pub const JIT_INLINED_VALUES: usize = 256;

/// `INLINED_VALUES` of kernels that share their functions' text (`one_group`, the delta operations'): none but the tiny
/// ones (`TINY_VALUES`), the rest the compiler's to inline, as the tree printer's were. Their Rust was 13 MB a target,
/// built in 30 s (the tree printer's 6.3 MB, 31 s); at 1,024 values it was 13 MB and at 4,096 18 MB, and rustc crashed
/// on either (SIGSEGV, a recursion's cycle).
pub const SHARED_INLINED_VALUES: usize = 0;

/// The library of the kernels written together (a module's, or every delta operation's): the functions each kernel
/// calls rather than inlines, and each one's arguments' uniformity joined across all their calls. Every kernel
/// builds a library function alike, so its Rust is one text, written once (`rs::share`).
#[derive(Default)]
pub struct Lib {
    /// The library's functions, by name and arity.
    calls: HashSet<(String, usize)>,
    /// Each library function's arguments' uniformity, every kernel's calls joined.
    uniform: HashMap<(String, usize), Vec<bool>>,
    /// How the kernels' calls of each function pass its pointers in lanes (`ssa::Func::same_calls`' marks, joined):
    /// `ssa::build_with`'s `apart`.
    same: HashMap<(String, usize), Vec<u8>>,
}

impl Lib {
    /// Whether function `id` of `prog` is the library's: a call where a kernel calls it, not inlined.
    pub fn calls(&self, prog: &crate::lower::Program, id: u32) -> bool {
        self.calls.contains(&key(prog, id))
    }
}

/// A function of a program by its name and arity: what names it alike in every program of the kernels together.
fn key(prog: &crate::lower::Program, id: u32) -> (String, usize) {
    let f = &prog.funcs[id as usize];
    (f.name.clone(), f.params.len())
}

/// The functions (by their program's id) of vector tape `vt` that may be a library's: not declared calls already
/// (`declared`), and with no sync point in them or in what they call (a barrier in a called function makes its
/// kernel's groups one chunk), but where every group is one chunk already (`one_group`). With each one's calls in `vt`.
fn lib_candidates(vt: &crate::k::Tape, declared: &dyn Fn(u32) -> bool, one_group: bool) -> HashMap<u32, usize> {
    let v = View::new(vt);
    let mut calls: HashMap<u32, usize> = HashMap::new();
    for i in 0..v.len() {
        if v.kind(i) == Kind::Call {
            *calls.entry(v.w(i, 3)).or_default() += 1;
        }
    }
    let bodies: HashMap<u32, usize> = v.children(0).skip(1).map(|b| (v.w(b, 0), b)).collect();
    fn syncs(v: &View, id: u32, bodies: &HashMap<u32, usize>, seen: &mut HashMap<u32, bool>) -> bool {
        if let Some(&r) = seen.get(&id) {
            return r;
        }
        seen.insert(id, false);
        let b = bodies[&id];
        let r = (b..b + v.size(b)).any(|j| match v.kind(j) {
            Kind::Builtin => Builtin::of(v.w(j, 0)).syncs(),
            Kind::Call => syncs(v, v.w(j, 3), bodies, seen),
            _ => false,
        });
        seen.insert(id, r);
        r
    }
    let mut seen = HashMap::new();
    bodies
        .iter()
        .filter(|&(id, &b)| calls.contains_key(id) && !declared(v.w(b, 1)))
        .filter(|&(&id, _)| one_group || !syncs(&v, id, &bodies, &mut seen))
        .map(|(id, &b)| (v.w(b, 1), calls[id]))
        .collect()
}

/// The library of `kernels` (each its program and vector kernel), written together. Each kernel's SSA is made once
/// with every function that may be a library's a call, which gives each function's own values and the calls it makes.
/// Then, callees first, a function's size is its own values and those of each callee it inlines at each call; it is
/// inlined where tiny (`TINY_VALUES`) or where its copies, at each call of every function and kernel, come to no
/// more than `budget` (`INLINED_VALUES`, `SHARED_INLINED_VALUES`); else it is the library's. Its arguments' uniformity is then joined over every call of
/// every kernel, the library's functions calls. With `one_group` (every launch's group one SIMD group), a function
/// with a sync point may be the library's too (`lib_candidates`).
pub fn library(kernels: &[(&crate::lower::Program, &crate::vector::Kernel)], budget: usize, one_group: bool) -> R<Lib> {
    let mut cands: Vec<HashMap<u32, usize>> = Vec::new();
    // Each function that may be a library's, by name and arity.
    let mut may: HashSet<(String, usize)> = HashSet::new();
    let mut cands_all: HashSet<(String, usize)> = HashSet::new();
    for &(prog, k) in kernels {
        let c = lib_candidates(&k.tape, &|id| prog.funcs[id as usize].called, one_group);
        may.extend(c.keys().map(|&id| key(prog, id)));
        cands_all.extend(c.keys().map(|&id| key(prog, id)));
        cands.push(c);
    }
    // Each kernel's SSA, every candidate a call: each function's own values and calls (by name and arity), and the
    // kernel's own calls.
    type Calls = HashMap<(String, usize), usize>;
    let mut jobs: Vec<usize> = (0..kernels.len()).collect();
    let made = crate::par_map(&mut jobs, |&mut i| {
        let (prog, k) = kernels[i];
        let names = |id: u32| if id == u32::MAX { k.name.clone() } else { prog.funcs[id as usize].name.clone() };
        let c = &cands[i];
        let ssa = crate::ssa::build(&k.tape, prog.data(), &names, &|id| prog.funcs[id as usize].called || c.contains_key(&id)).map_err(|e| Error(format!("{}: {}", k.name, e.0)))?;
        let arity: HashMap<&str, usize> = prog.funcs.iter().map(|f| (f.name.as_str(), f.params.len())).collect();
        let key_of = |f: &Func| (f.name.clone(), arity.get(f.name.as_str()).copied().unwrap_or(f.args.len()));
        // Its calls as the source makes them, each body's in the vector tape (a call the SSA makes of a function's
        // two versions, its pointers in lanes or one for the lanes, is one call).
        let v = View::new(&k.tape);
        let calls_in = |b: usize| {
            let mut m: Calls = HashMap::new();
            for j in b..b + v.size(b) {
                if v.kind(j) == Kind::Call {
                    let callee = v.children(0).skip(1).find(|&c| v.w(c, 0) == v.w(j, 3)).map(|c| key(prog, v.w(c, 1)));
                    if let Some(c) = callee {
                        *m.entry(c).or_default() += 1;
                    }
                }
            }
            m
        };
        type OwnEntry = ((String, usize), (usize, usize), Calls);
        let mut own: Vec<OwnEntry> = ssa.funcs[1..].iter().map(|f| (key_of(f), (f.insts.len(), f.made), HashMap::new())).collect();
        for b in v.children(0).skip(1) {
            own.push((key(prog, v.w(b, 1)), (0, 0), calls_in(b)));
        }
        // Of the versions the kernel reaches (a function's in lanes that every call passes by is no call's).
        let reach = reached(&ssa);
        let same: Vec<((String, usize), Vec<u8>)> = ssa.funcs.iter().enumerate().filter(|&(id, _)| id == 0 || reach[id]).map(|(_, f)| f).flat_map(|f| f.same_calls.iter().map(|(c, m)| (key_of(&ssa.funcs[*c as usize]), m.clone()))).collect();
        Ok::<_, Error>((ssa.funcs[0].made, calls_in(v.children(0).next().expect("the kernel's body")), own, same))
    });
    // Each function's own values (and the values its build made) and calls, its largest version's, and every call of
    // it: each kernel's, and each function's once.
    type Key = (String, usize);
    let mut funcs: HashMap<Key, ((usize, usize), Calls)> = HashMap::new();
    let mut sites: Calls = HashMap::new();
    let mut tops: Vec<(usize, Calls)> = Vec::new();
    let mut same: HashMap<Key, Vec<u8>> = HashMap::new();
    for got in made {
        let (made, kernel, own, s) = got?;
        for (key, m) in s {
            let e = same.entry(key).or_default();
            if e.len() < m.len() {
                e.resize(m.len(), 0);
            }
            for (x, y) in e.iter_mut().zip(m) {
                *x |= y;
            }
        }
        for (key, &n) in &kernel {
            *sites.entry(key.clone()).or_default() += n;
        }
        tops.push((made, kernel));
        for (key, (n, m), calls) in own {
            let e = funcs.entry(key).or_insert_with(|| ((0, 0), HashMap::new()));
            e.0 = (e.0.0.max(n), e.0.1.max(m));
            for (c, k) in calls {
                let x = e.1.entry(c).or_default();
                *x = (*x).max(k);
            }
        }
    }
    for (_, calls) in funcs.values() {
        for (c, &n) in calls {
            *sites.entry(c.clone()).or_default() += n;
        }
    }
    // Callees first: each function's values and values made with what it inlines, and whether it is inlined.
    fn size(key: &Key, funcs: &HashMap<Key, ((usize, usize), Calls)>, sites: &Calls, may: &HashSet<Key>, budget: usize, done: &mut HashMap<Key, (usize, usize, bool)>) -> (usize, usize, bool) {
        if let Some(&r) = done.get(key) {
            return r;
        }
        done.insert(key.clone(), (0, 0, false));
        let Some(((own, made), calls)) = funcs.get(key) else { return (0, 0, false) };
        let (mut n, mut m) = (*own, *made);
        for (c, &k) in calls {
            let (cn, cm, inlined) = size(c, funcs, sites, may, budget, done);
            if inlined {
                n += k * cn;
                m += k * cm;
            }
        }
        let inlined = may.contains(key) && (n <= TINY_VALUES || n * sites.get(key).copied().unwrap_or(0) <= budget);
        done.insert(key.clone(), (n, m, inlined));
        (n, m, inlined)
    }
    // Each kernel built with the library's choices: where one is too large to compile, the largest function inlined
    // in the function its build refused (by its values with what it inlines) is the library's, for every kernel, and
    // the kernels refused are built again, until each is built.
    let mut done = HashMap::new();
    let mut check: Vec<usize> = (0..kernels.len()).collect();
    while !check.is_empty() {
        done.clear();
        let calls: HashSet<Key> = cands_all.iter().filter(|key| !size(key, &funcs, &sites, &may, budget, &mut done).2).cloned().collect();
        let refused: Vec<(usize, String)> = crate::par_map(&mut check, |&mut i| {
            let (prog, k) = kernels[i];
            let names = |id: u32| if id == u32::MAX { k.name.clone() } else { prog.funcs[id as usize].name.clone() };
            match crate::ssa::build(&k.tape, prog.data(), &names, &|id| prog.funcs[id as usize].called || calls.contains(&key(prog, id))) {
                Err(e) if e.0.contains("too large to compile") => Some((i, e.0.split(": ").next().unwrap_or_default().to_string())),
                _ => None,
            }
        })
        .into_iter()
        .flatten()
        .collect();
        let mut next = Vec::new();
        for (i, at) in refused {
            // What the refused function inlines: from the kernel's calls, or a library function's.
            let start: Vec<Key> = if at == kernels[i].1.name { tops[i].1.keys().cloned().collect() } else { funcs.iter().filter(|(k, _)| k.0 == at).flat_map(|(_, (_, c))| c.keys().cloned()).collect() };
            let mut stack = start;
            let mut seen = HashSet::new();
            let mut best: Option<(usize, Key)> = None;
            while let Some(c) = stack.pop() {
                let (cn, _, yes) = size(&c, &funcs, &sites, &may, budget, &mut done);
                if !seen.insert(c.clone()) || !(yes || !may.contains(&c) && !calls.contains(&c)) {
                    continue;
                }
                // The largest; of equal ones, by name (not the hash map's order: the same library each time).
                if yes && best.as_ref().is_none_or(|b| (cn, &c) > (b.0, &b.1)) {
                    best = Some((cn, c.clone()));
                }
                if let Some((_, cc)) = funcs.get(&c) {
                    stack.extend(cc.keys().cloned());
                }
            }
            let Some((_, c)) = best else { return err(format!("{}: {at} too large to compile, and it inlines no function a library's may be", kernels[i].1.name)) };
            may.remove(&c);
            next.push(i);
        }
        next.sort_unstable();
        next.dedup();
        check = next;
    }
    done.clear();
    let calls: HashSet<Key> = cands_all.iter().filter(|key| !size(key, &funcs, &sites, &may, budget, &mut done).2).cloned().collect();
    let mut uniform: HashMap<(String, usize), Vec<bool>> = HashMap::new();
    for &(prog, k) in kernels {
        let u = crate::ssa::call_uniformity(&k.tape, &|id| prog.funcs[id as usize].called || calls.contains(&key(prog, id)));
        // Every call's, a declared function's too: its version (and so its callers' text) alike in each kernel.
        for (id, u) in u {
            let key = key(prog, id);
            let e = uniform.entry(key).or_insert_with(|| u.clone());
            for (x, y) in e.iter_mut().zip(&u) {
                *x &= *y;
            }
        }
    }
    Ok(Lib { calls, uniform, same })
}

/// One kernel's SSA for the CPU's JIT (`exec::compiled_kept`), choosing which functions are calls by `budget` (as
/// `library` does) and returning the built SSA directly instead of discarding it and rebuilding.
pub fn jit_ssa(prog: &crate::lower::Program, k: &crate::vector::Kernel, budget: usize) -> R<crate::ssa::Ssa> {
    let mut times = Vec::new();
    let mut ssa = jit_ssa_built(prog, k, budget, &mut times)?;
    let t = std::time::Instant::now();
    // Its frame variables woven (`weave`), as the AOT's Rust has them, a woven 64-bit value's two words two loads or
    // stores (`weave::split_wide`): a field of every lane one run of words, a vector's load or store.
    crate::weave::weave(&mut ssa, &Default::default());
    times.push(("weave", t.elapsed().as_secs_f64()));
    let t = std::time::Instant::now();
    crate::weave::split_wide(&mut ssa);
    times.push(("split", t.elapsed().as_secs_f64()));
    let t = std::time::Instant::now();
    for f in &mut ssa.funcs {
        let h = crate::simplify::hoist(f);
        let fwd = crate::simplify::forward_frame(f);
        if h || fwd {
            crate::simplify::simplify(f);
        }
    }
    let h = crate::simplify::hoist(&mut ssa.full);
    let fwd = crate::simplify::forward_frame(&mut ssa.full);
    if h || fwd {
        crate::simplify::simplify(&mut ssa.full);
    }
    times.push(("hoist", t.elapsed().as_secs_f64()));
    // A development hook: the SSA build's steps' times (as `exec`'s COMPILE line, `RERAIL_UKL_VEC_TIMES`).
    if std::env::var("RERAIL_UKL_VEC_TIMES").is_ok() {
        let steps: Vec<String> = times.iter().map(|(n, s)| format!("{n} {s:.3}")).collect();
        eprintln!("SSASTEPS {}: {}", k.name, steps.join(", "));
    }
    Ok(ssa)
}

/// The JIT's SSA of kernel `k` as built, before its weaving.
fn jit_ssa_built(prog: &crate::lower::Program, k: &crate::vector::Kernel, budget: usize, times: &mut Vec<(&'static str, f64)>) -> R<crate::ssa::Ssa> {
    type Key = (String, usize);
    type Calls = HashMap<Key, usize>;
    let names = |id: u32| if id == u32::MAX { k.name.clone() } else { prog.funcs[id as usize].name.clone() };
    let cands = lib_candidates(&k.tape, &|id| prog.funcs[id as usize].called, false);
    if cands.is_empty() {
        let t = std::time::Instant::now();
        let r = crate::ssa::build(&k.tape, prog.data(), &names, &|id| prog.funcs[id as usize].called);
        times.push(("build", t.elapsed().as_secs_f64()));
        return r;
    }
    let t = std::time::Instant::now();
    let first = crate::ssa::build(&k.tape, prog.data(), &names, &|id| prog.funcs[id as usize].called || cands.contains_key(&id))?;
    times.push(("sizing build", t.elapsed().as_secs_f64()));
    let t = std::time::Instant::now();
    let mut may: HashSet<Key> = cands.keys().map(|&id| key(prog, id)).collect();
    let cands_all = may.clone();
    let arity: HashMap<&str, usize> = prog.funcs.iter().map(|f| (f.name.as_str(), f.params.len())).collect();
    let key_of = |f: &Func| (f.name.clone(), arity.get(f.name.as_str()).copied().unwrap_or(f.args.len()));
    let v = View::new(&k.tape);
    let body_by_id: HashMap<u32, usize> = v.children(0).skip(1).map(|b| (v.w(b, 0), b)).collect();
    let calls_in = |b: usize| {
        let mut m: Calls = HashMap::new();
        for j in b..b + v.size(b) {
            if v.kind(j) == Kind::Call
                && let Some(&cb) = body_by_id.get(&v.w(j, 3))
            {
                *m.entry(key(prog, v.w(cb, 1))).or_default() += 1;
            }
        }
        m
    };
    let mut funcs: HashMap<Key, ((usize, usize), Calls)> = HashMap::new();
    for f in &first.funcs[1..] {
        let e = funcs.entry(key_of(f)).or_insert_with(|| ((0, 0), HashMap::new()));
        e.0 = (e.0.0.max(f.insts.len()), e.0.1.max(f.made));
    }
    for b in v.children(0).skip(1) {
        let e = funcs.entry(key(prog, v.w(b, 1))).or_insert_with(|| ((0, 0), HashMap::new()));
        for (c, cnt) in calls_in(b) {
            let x = e.1.entry(c).or_default();
            *x = (*x).max(cnt);
        }
    }
    let kernel_calls = calls_in(v.children(0).next().expect("the kernel's body"));
    let mut sites: Calls = kernel_calls.clone();
    for (_, cs) in funcs.values() {
        for (c, &n) in cs {
            *sites.entry(c.clone()).or_default() += n;
        }
    }
    // Candidates called with at least one compile-time constant argument (e.g. `ukl_ld_window(..., 4u)` or
    // `clif_f16_column(..., 0u, ...)`): inlining lets constant folding collapse width/column dispatch to 1-3 ops.
    let mut const_arg_calls: HashSet<Key> = HashSet::new();
    for i in 0..v.len() {
        if v.kind(i) == Kind::Call
            && let Some(&cb) = body_by_id.get(&v.w(i, 3))
            && v.children(i).any(|c| v.kind(c) == Kind::Const)
        {
            const_arg_calls.insert(key(prog, v.w(cb, 1)));
        }
    }
    const CONST_FOLD_VALUES: usize = 96;
    fn size(
        key: &Key,
        funcs: &HashMap<Key, ((usize, usize), Calls)>,
        sites: &Calls,
        const_arg_calls: &HashSet<Key>,
        may: &HashSet<Key>,
        budget: usize,
        done: &mut HashMap<Key, (usize, usize, bool)>,
    ) -> (usize, usize, bool) {
        if let Some(&r) = done.get(key) {
            return r;
        }
        done.insert(key.clone(), (0, 0, false));
        let Some(((own, made), calls)) = funcs.get(key) else { return (0, 0, false) };
        let (mut n, mut m) = (*own, *made);
        for (c, &cnt) in calls {
            let (cn, cm, inlined) = size(c, funcs, sites, const_arg_calls, may, budget, done);
            if inlined {
                n += cnt * cn;
                m += cnt * cm;
            }
        }
        let s = sites.get(key).copied().unwrap_or(0);
        // Single-callsite bodies (such as `UKL_DEFINE_KERNEL`'s `*_inner` wrappers) have zero duplication cost when
        // inlined, and inlining them preserves `ssa.full` full-mask specialization and `Shape::Linear` stride info.
        // Small helpers called with constant arguments (e.g. `ukl_ld_window`) collapse to a single op once inlined.
        let inlined = may.contains(key)
            && (n <= TINY_VALUES
                || s == 1
                || (*own <= CONST_FOLD_VALUES && const_arg_calls.contains(key))
                || n * s <= budget);
        done.insert(key.clone(), (n, m, inlined));
        (n, m, inlined)
    }
    let mut done = HashMap::new();
    let calls: HashSet<Key> = cands_all.iter().filter(|k| !size(k, &funcs, &sites, &const_arg_calls, &may, budget, &mut done).2).cloned().collect();
    times.push(("choose", t.elapsed().as_secs_f64()));
    if calls.len() == cands_all.len() {
        return Ok(first);
    }
    loop {
        done.clear();
        let mut calls: HashSet<Key> = cands_all.iter().filter(|k| !size(k, &funcs, &sites, &const_arg_calls, &may, budget, &mut done).2).cloned().collect();
        // Development hooks, to find a call the JIT compiles wrong: the functions `RERAIL_JIT_KEEP_EXTRA` names kept
        // calls too, those `RERAIL_JIT_INLINE_EXTRA` names inlined (each a comma-separated list of names).
        if let Ok(extra) = std::env::var("RERAIL_JIT_KEEP_EXTRA") {
            calls.extend(cands_all.iter().filter(|k| extra.split(',').any(|e| e == k.0)).cloned());
        }
        if let Ok(fewer) = std::env::var("RERAIL_JIT_INLINE_EXTRA") {
            calls.retain(|k| !fewer.split(',').any(|e| e == k.0));
        }
        let t = std::time::Instant::now();
        let built = crate::ssa::build(&k.tape, prog.data(), &names, &|id| prog.funcs[id as usize].called || calls.contains(&key(prog, id)));
        times.push(("build", t.elapsed().as_secs_f64()));
        match built {
            Ok(ssa) => return Ok(ssa),
            Err(e) if e.0.contains("too large to compile") => {
                let at = e.0.split(": ").next().unwrap_or_default().to_string();
                let start: Vec<Key> = if at == k.name { kernel_calls.keys().cloned().collect() } else { funcs.iter().filter(|(fk, _)| fk.0 == at).flat_map(|(_, (_, c))| c.keys().cloned()).collect() };
                let mut stack = start;
                let mut seen = HashSet::new();
                let mut best: Option<(usize, Key)> = None;
                while let Some(c) = stack.pop() {
                    let (cn, _, yes) = size(&c, &funcs, &sites, &const_arg_calls, &may, budget, &mut done);
                    if !seen.insert(c.clone()) || !(yes || !may.contains(&c) && !calls.contains(&c)) {
                        continue;
                    }
                    if yes && best.as_ref().is_none_or(|b| (cn, &c) > (b.0, &b.1)) {
                        best = Some((cn, c.clone()));
                    }
                    if let Some((_, cc)) = funcs.get(&c) {
                        stack.extend(cc.keys().cloned());
                    }
                }
                let Some((_, c)) = best else { return err(format!("{}: {at} too large to compile, and it inlines no function a library's may be", k.name)) };
                may.remove(&c);
            }
            Err(e) => return Err(e),
        }
    }
}

/// Kernel `k` of program `prog` as Rust at `w` lanes on target `t`, alone: its own library (`library`).
pub fn kernel_for(prog: &crate::lower::Program, k: &crate::vector::Kernel, w: u32, t: Target) -> R<String> {
    let lib = library(&[(prog, k)], INLINED_VALUES, false)?;
    kernel_in(prog, k, w, t, &lib, false)
}

/// Kernel `k` of program `prog` as Rust at `w` lanes on target `t`, calling library `lib`'s functions: a module's
/// text, its entry `pub unsafe fn {name}_w{w}(argv: *const *const u8, l: &Launch)`. With `one_group`, every launch's
/// group is one SIMD group (`w` threads: the delta operations' on the CPU), which its entry checks: a chunk is every
/// lane, its version of some lanes never written.
pub fn kernel_in(prog: &crate::lower::Program, k: &crate::vector::Kernel, w: u32, t: Target, lib: &Lib, one_group: bool) -> R<String> {
    let mut ssa = kernel_ssa(prog, k, w, t, lib, one_group)?;
    crate::weave::weave(&mut ssa, &Default::default());
    kernel_text(prog, k, w, t, &ssa, one_group)
}

/// Kernel `k`'s SSA as `kernel_in` builds it, before its weaving.
pub fn kernel_ssa(prog: &crate::lower::Program, k: &crate::vector::Kernel, w: u32, t: Target, lib: &Lib, one_group: bool) -> R<Ssa> {
    if !t.widths().contains(&w) || w < t.lanes() {
        return err(format!("{w} lanes on {t:?}"));
    }
    let names = |id: u32| if id == u32::MAX { k.name.clone() } else { prog.funcs[id as usize].name.clone() };
    let declared = |id: u32| prog.funcs[id as usize].called;
    let in_lib = |id: u32| lib.calls.contains(&key(prog, id));
    let joined = |id: u32| lib.uniform.get(&key(prog, id)).cloned();
    // The functions built alike for every kernel (`ssa::build_with`'s `inside`): the library's, and, where the
    // kernels share their functions' text (`one_group`), the declared calls too.
    let shared = |id: u32| in_lib(id) || (one_group && declared(id));
    let apart = |id: u32| lib.same.get(&key(prog, id)).cloned();
    let cold = |id: u32| prog.funcs[id as usize].cold;
    let mut ssa = crate::ssa::build_with(&k.tape, prog.data(), &names, &|id| declared(id) || in_lib(id), &joined, &shared, &apart, &cold);
    // Too large to compile still: its own large functions calls too, the bound lowered until it fits.
    if matches!(&ssa, Err(e) if e.0.contains("too large to compile")) {
        let c = lib_candidates(&k.tape, &declared, false);
        let all = crate::ssa::build(&k.tape, prog.data(), &names, &|id| declared(id) || c.contains_key(&id))?;
        let values: HashMap<&str, usize> = all.funcs[1..].iter().map(|f| (f.name.as_str(), f.insts.len())).collect();
        for &least in &LARGE_VALUES {
            let big: HashSet<u32> = c.keys().copied().filter(|&id| values.get(prog.funcs[id as usize].name.as_str()).is_some_and(|&n| n > least)).collect();
            ssa = crate::ssa::build_with(&k.tape, prog.data(), &names, &|id| declared(id) || in_lib(id) || big.contains(&id), &joined, &shared, &apart, &cold);
            if !matches!(&ssa, Err(e) if e.0.contains("too large to compile")) {
                break;
            }
        }
    }
    ssa
}

/// Kernel `k`'s Rust (`kernel_in`) of its SSA (`kernel_ssa`), woven (`weave`).
pub fn kernel_text(prog: &crate::lower::Program, k: &crate::vector::Kernel, w: u32, t: Target, ssa: &Ssa, one_group: bool) -> R<String> {
    let never: HashSet<String> = prog.funcs.iter().filter(|f| f.called).map(|f| f.name.clone()).collect();
    let cv = View::new(&k.code);
    let words = cv.p(0);
    let (frame, tg, np) = (words[0], words[1], words[2] as usize);
    let params: Vec<(u32, M)> = (0..np).map(|j| (words[crate::code::HEADER + 2 * j], M(words[crate::code::HEADER + 2 * j + 1]))).collect();
    let mut m = Mo { ssa, t, w, p: w / t.lanes(), l: t.lanes(), name: k.name.clone(), frame, tg, params, data: prog.data(), out: String::new(), group: false, uses_frame: false, uses_data: false, state: 0, slots: HashMap::new(), never, one_group, called: one_group, kargs: HashMap::new() };
    m.kargs = kernel_args(ssa);
    m.module()?;
    Ok(crate::rs::for_target(&m.out, t))
}

/// A kernel's module being written.
struct Mo<'a> {
    ssa: &'a Ssa,
    t: Target,
    w: u32,
    /// Registers a value of 32-bit lanes; lanes a register.
    p: u32,
    l: u32,
    name: String,
    /// Frame bytes a lane, threadgroup bytes, the parameters' frame offsets and types (the code tape's header).
    frame: u32,
    tg: u32,
    params: Vec<(u32, M)>,
    data: &'a [u8],
    out: String,
    /// Groups of one chunk: the SIMD group's operations are the chunk's, its barriers met in step.
    group: bool,
    uses_frame: bool,
    uses_data: bool,
    /// A chunk's state bytes (its next region, its values kept across a region's end), and each version's values'
    /// places in it (`(version, value)`).
    state: u32,
    slots: HashMap<(u8, V), u32>,
    /// A called function's arguments every call passes as a frame variable's lanes (`Ad::At` of no index): the
    /// variable's first lane's address and its lanes' stride, `(function, argument)`.
    /// The functions declared calls (`noinline`: `UKL_SHARED`, `UKL_LARGE`, `UKL_COLD`): `#[inline(never)]`. Every
    /// other function an instance of its own is large: `#[inline]`.
    never: HashSet<String>,
    /// Every launch's group one SIMD group (`kernel_in`): only the chunk of every lane is written.
    one_group: bool,
    /// Gathers and scatters called, not inlined (the prelude's `_o`): a library of many kernels' functions, the CPU
    /// programs' (`one_group`), whose size each multiplies; a kernel alone (the label's) inlines its hot loop's.
    called: bool,
    /// A called function's uniform arguments every call passes the kernel's own argument `j` (`kernel_args`):
    /// `(function, argument) → j`, read where it is used, as the kernel reads it, not passed.
    kargs: HashMap<(usize, u32), u32>,
}

/// Each called function's uniform arguments that every call (of those the kernel's versions reach) passes the kernel's
/// argument `j`, or its caller's argument that is: `(function, argument) → j`. A kernel's arguments are read through
/// `cx.argv`, which every function has: such an argument passed was an integer register, or a stack slot, at each of
/// its calls, and one again in each function it is passed on to (`delta_tab` and every kernel's `_inner`, 24 to 33 of
/// the kernel's arguments, the delta library's calls 9,000 of them).
fn kernel_args(ssa: &Ssa) -> HashMap<(usize, u32), u32> {
    // Each argument's value: unknown yet (no call seen), the kernel's argument `j`, or another.
    #[derive(Clone, Copy, PartialEq)]
    enum K {
        Top,
        J(u32),
        No,
    }
    let reached = reached(ssa);
    let mut at: HashMap<(usize, u32), K> = HashMap::new();
    for (g, f) in ssa.funcs.iter().enumerate().skip(1).filter(|&(g, _)| reached[g]) {
        for (a, &(_, sh)) in f.args.iter().enumerate() {
            at.insert((g, a as u32), if sh == Shape::Uniform { K::Top } else { K::No });
        }
    }
    let callers: Vec<(Option<usize>, &Func)> = [(None, &ssa.funcs[0]), (None, &ssa.full)].into_iter().chain(ssa.funcs.iter().enumerate().skip(1).filter(|&(g, _)| reached[g]).map(|(g, f)| (Some(g), f))).collect();
    loop {
        let mut next = at.clone();
        for &(me, f) in &callers {
            for blk in &f.blocks {
                for &x in &blk.insts {
                    let i = f.inst(x);
                    if i.op != O::Call {
                        continue;
                    }
                    let g = i.a as usize;
                    for (a, &v) in f.args_of(i).iter().enumerate() {
                        let Some(&cur) = next.get(&(g, a as u32)) else { continue };
                        let u = f.inst(v);
                        let val = if u.op != O::Arg || u.shape != Shape::Uniform {
                            K::No
                        } else {
                            match me {
                                None => K::J(u.a),
                                Some(c) => at.get(&(c, u.a)).copied().unwrap_or(K::No),
                            }
                        };
                        let meet = match (cur, val) {
                            (K::Top, v) | (v, K::Top) => v,
                            (K::J(p), K::J(q)) if p == q => K::J(p),
                            _ => K::No,
                        };
                        next.insert((g, a as u32), meet);
                    }
                }
            }
        }
        if next == at {
            break;
        }
        at = next;
    }
    at.into_iter().filter_map(|(k, v)| if let K::J(j) = v { Some((k, j)) } else { None }).collect()
}

/// Where a function's hoisted reads go (`Fp::splice_hoisted`).
const HOIST: &str = "// (hoisted reads)";

/// A region's start, its number (0 the kernel's start, `END` the kernel's end).
const END: u32 = u32::MAX;

/// A block's successors, by its terminator.
fn succs_of(f: &Func, b: usize) -> Vec<usize> {
    let Some(&t) = f.blocks[b].insts.last() else { return Vec::new() };
    let i = f.inst(t);
    match i.op {
        O::Jump => vec![i.a as usize],
        O::Br => vec![i.b as usize, i.c as usize],
        O::Switch => f.labels(i).map(|(_, to)| to as usize).chain(std::iter::once(f.default_of(i) as usize)).collect(),
        _ => Vec::new(),
    }
}

/// Whether every lane of mask `x` is as the others are, of the lanes that run: made of uniform conditions and the
/// chunk's entry mask alone (an inlined function's `return` under a uniform test, its lanes all leaving at once).
fn agreed(f: &Func, x: V, seen: &mut HashSet<V>) -> bool {
    if x == NONE || !seen.insert(x) {
        return true;
    }
    let i = *f.inst(x);
    if i.shape == Shape::Uniform {
        return true;
    }
    match i.op {
        O::Entry | O::AllLanes | O::NoLanes | O::Const | O::Undef => true,
        O::Bin | O::Un | O::Select | O::Cast | O::Agree => i.uses().all(|u| agreed(f, u, seen)),
        O::Param => {
            let Some((b, k)) = f.blocks.iter().enumerate().find_map(|(b, blk)| blk.params.iter().position(|&p| p == x).map(|k| (b, k))) else { return false };
            f.blocks.iter().filter_map(|blk| blk.insts.last()).map(|&t| f.inst(t)).filter(|j| j.op == O::Jump && j.a as usize == b).all(|j| f.args_of(j).get(k).is_some_and(|&y| agreed(f, y, seen)))
        }
        _ => false,
    }
}

/// A barrier (`Bar`, `SgBar`) control dependent on a branch of the lanes' own conditions (`Any`'s): on every path
/// of one of its sides and not of the branch, one some lanes meet and others pass by.
fn barrier_where_lanes_part(f: &Func) -> Option<String> {
    let n = f.blocks.len();
    let succs: Vec<Vec<usize>> = (0..n).map(|b| succs_of(f, b)).collect();
    // The blocks that only end the chunk: no effect from them to the function's end (a chunk whose lanes all ended,
    // which meets no barrier; the group's others do).
    let effect = |b: usize| f.blocks[b].insts.iter().any(|&x| matches!(f.inst(x).op, O::Store | O::Copy | O::Zero | O::Atomic | O::Call | O::Bar | O::SgBar | O::Yield | O::MatrixGemm | O::MatrixSgMma));
    let mut ends: Vec<bool> = (0..n).map(|b| !effect(b)).collect();
    loop {
        let mut changed = false;
        for b in 0..n {
            if ends[b] && succs[b].iter().any(|&s| !ends[s]) {
                ends[b] = false;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    // Post-dominators to the barriers: each block's set, by a fixed point; a block that only ends the chunk is every
    // block's, and an exit of effects its own.
    let mut pdom: Vec<Vec<bool>> = (0..n).map(|b| if succs[b].is_empty() && !ends[b] { (0..n).map(|c| c == b).collect() } else { vec![true; n] }).collect();
    loop {
        let mut changed = false;
        for b in (0..n).rev() {
            if succs[b].is_empty() || ends[b] {
                continue;
            }
            let mut m = vec![true; n];
            for &s in &succs[b] {
                for c in 0..n {
                    m[c] &= pdom[s][c];
                }
            }
            m[b] = true;
            if m != pdom[b] {
                pdom[b] = m;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    let bars: Vec<usize> = (0..n).filter(|&b| f.blocks[b].insts.iter().any(|&x| matches!(f.inst(x).op, O::Bar | O::SgBar))).collect();
    for x in 0..n {
        let Some(&t) = f.blocks[x].insts.last() else { continue };
        let i = f.inst(t);
        // A test of the group's lanes (`AnyGroup`) is one for every thread: only a chunk's parts them.
        if i.op != O::Br || f.inst(i.a).op != O::Any || agreed(f, f.inst(i.a).a, &mut HashSet::new()) {
            continue;
        }
        // Control dependent on the branch: on every path of one side, not of the branch.
        // Skip `ends[s]` successors: an effectless exit never reaches any barrier, and its `pdom`
        // row is all-true only as the identity element for post-dominator intersection above.
        if let Some(&b) = bars.iter().find(|&&b| !pdom[x][b] && succs[x].iter().any(|&s| !ends[s] && pdom[s][b])) {
            return Some(format!("a Barrier where the lanes part in `{}` (block {b}, under the branch of block {x} on its lanes' condition)", f.name));
        }
    }
    None
}

impl<'a> Mo<'a> {
    fn module(&mut self) -> R<()> {
        let ssa = self.ssa;
        let all: Vec<&Func> = ssa.funcs.iter().chain(std::iter::once(&ssa.full)).collect();
        // The first operation of the SIMD group's lanes as a whole, if any: the kernel then runs groups of one chunk.
        let crossing = |f: &Func| {
            (0..f.insts.len() as V)
                .find(|&x| {
                    let i = f.inst(x);
                    matches!(i.op, O::AnyGroup | O::Bits | O::Shuffle | O::Reduce | O::MatrixSgMma) || (i.op == O::Atomic && i.shape == Shape::Uniform && crate::ssa::atomic_once(f, x))
                })
                .map(|x| format!("{} in `{}`", if f.inst(x).op == O::Atomic { "an atomic once for the group".to_string() } else { format!("{:?}", f.inst(x).op) }, f.name))
        };
        let why = all.iter().find_map(|f| crossing(f));
        self.group = why.is_some();
        if all.iter().any(|f| f.insts.iter().any(|i| i.op == O::Yield)) {
            return err("a poll of another group's progress");
        }
        let why = why.or_else(|| ssa.funcs[1..].iter().find(|f| f.insts.iter().any(|i| matches!(i.op, O::Bar | O::SgBar))).map(|f| format!("a barrier in `{}`, a called function", f.name)));
        // A barrier in a called function, of chunks apart, is refused too: its regions are the kernel's.
        self.group = why.is_some();
        // A barrier every thread of the group meets, or none: never where the lanes of a group of chunks part (UB in
        // C, and its chunks would wait at it apart). In a group of one chunk, a test of its lanes is the group's.
        if let Some(e) = all.iter().find_map(|f| barrier_where_lanes_part(f)).filter(|_| !self.group) {
            return err(e);
        }
        self.uses_frame = all.iter().any(|f| f.insts.iter().any(|i| i.op == O::FrameAddr));
        self.uses_data = all.iter().any(|f| f.insts.iter().any(|i| i.op == O::Global));
        let (w, p, name) = (self.w, self.p, self.name.clone());
        let regs = if self.t == Target::Neon { "NEON registers" } else { "registers" };
        let _ = writeln!(self.out, "//! `{name}` at {w} lanes ({p} {regs}), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;");
        let _ = writeln!(self.out, "//! `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _kernels_rust_is` writes it again.\n");
        if let Some(why) = &why {
            let _ = writeln!(self.out, "//!\n//! Groups of one chunk: {why}.\n");
        }
        self.out += "#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]\n\n";
        self.out += "use crate::Launch;\n";
        let _ = writeln!(self.out, "use {};", self.t.arch());
        self.out += "use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};\n";
        let _ = writeln!(self.out, "use {}::*;\n", self.t.prelude_module(w).expect("a prelude"));
        if self.uses_data {
            let bytes: Vec<String> = self.data.iter().map(|b| b.to_string()).collect();
            let _ = writeln!(self.out, "/// The program's constant memory.\n#[repr(align(16))]\nstruct Data([u8; {}]);\nstatic DATA: Data = Data([{}]);\n", self.data.len(), bytes.join(", "));
        }
        self.helpers();
        self.out += "/// What a function of the kernel reads of its launch: its group's, its chunk's first thread, its lanes' frame, the\n/// group's threadgroup memory, the kernel's arguments.\n#[derive(Clone, Copy)]\npub(super) struct Cx<'a> {\n\tpub(super) l: &'a Launch,\n\tpub(super) lid0: u32,\n\tpub(super) fp: *mut u8,\n\tpub(super) tg: *mut u8,\n\tpub(super) argv: *const *const u8,\n}\n\n";
        // The functions the SSA calls, then the kernel's versions (each chunk's, every lane's).
        // Each function printed again while a value it folded into its use needs a variable after all (`Fp::n`).
        // Only those its versions reach: a version a round of the build made that no call chose in the end, or one only
        // its function's test of whether its lanes' pointers are one called, which no longer makes it, is not printed.
        let reached = reached(ssa);
        for id in (1..ssa.funcs.len()).filter(|&id| reached[id]) {
            let mut keep = HashSet::new();
            let text = loop {
                let mut fp = Fp::new(self, &ssa.funcs[id], Role::Callee(id));
                fp.keep = keep.clone();
                let text = fp.function()?;
                let more = fp.unfold.take();
                if more.is_subset(&keep) {
                    break text;
                }
                keep.extend(more);
            };
            self.out += &text;
        }
        let mut regioned = false;
        for (v, f) in [(0u8, &ssa.funcs[0]), (1u8, &ssa.full)] {
            if v == 0 && self.one_group {
                continue;
            }
            let mut keep = HashSet::new();
            let text = loop {
                let mut fp = Fp::new(self, f, Role::Kernel(v));
                fp.keep = keep.clone();
                let text = fp.kernel()?;
                let more = fp.unfold.take();
                regioned |= fp.regioned;
                if more.is_subset(&keep) {
                    break text;
                }
                keep.extend(more);
            };
            self.out += &text;
        }
        self.entry(regioned);
        Ok(())
    }

    /// The module's own helpers: lanes' values as arrays and back, each lane's 64-bit value.
    fn helpers(&mut self) {
        let (w, p) = (self.w, self.p);
        let w2 = 2 * w;
        let _ = writeln!(
            self.out,
            "/// Each lane's 64-bit value of its halves' registers, and back.\n#[inline(always)]\nunsafe fn l64(a: R<{p2}>) -> [u64; {w}] {{\n\tlet x = words{p2}(a);\n\tlet mut _o = [0u64; {w}];\n\tlet mut j = 0usize;\n\twhile j < {w} {{ _o[j] = x[j] as u64 | (x[j + {w}] as u64) << 32; j += 1; }}\n\t_o\n}}\n#[inline(always)]\nunsafe fn r64(a: [u64; {w}]) -> R<{p2}> {{\n\tlet mut _o = [0u32; {w2}];\n\tlet mut j = 0usize;\n\twhile j < {w} {{ _o[j] = a[j] as u32; _o[j + {w}] = (a[j] >> 32) as u32; j += 1; }}\n\tregs{p2}(_o)\n}}\n/// The first lane mask `k` has on (none: 0).\n#[inline(always)]\nunsafe fn first(k: &R<{p}>) -> usize {{\n\tlet b = bits(k);\n\tif b == 0 {{ 0 }} else {{ b.trailing_zeros() as usize }}\n}}\n/// The last lane mask `k` has on (none: 0).\n#[inline(always)]\nunsafe fn last(k: &R<{p}>) -> usize {{\n\tlet b = bits(k);\n\tif b == 0 {{ 0 }} else {{ 31 - b.leading_zeros() as usize }}\n}}\n/// Where a lane that does not run reads: the uniform base `b`, or with no lane of `k` on, `NO_LANE`.\n#[inline(always)]\nunsafe fn base_on(k: &R<{p}>, b: u64) -> *const u8 {{\n\tif any(k) {{ b as *const u8 }} else {{ NO_LANE.as_ptr() }}\n}}\n/// Each lane's address: base `b` and its index of `i` times `s`.\n#[inline(always)]\nunsafe fn at(b: u64, i: R<{p}>, s: u64) -> [u64; {w}] {{\n\tlet i = words{p}(i);\n\tlet mut _o = [0u64; {w}];\n\tlet mut j = 0usize;\n\twhile j < {w} {{ _o[j] = b.wrapping_add((i[j] as u64).wrapping_mul(s)); j += 1; }}\n\t_o\n}}\n/// Each lane's 64-bit value at `b`, lane `j`'s at `b + 8 j` (memory's order, as a lane's pointer reads it), and\n/// back: the registers hold the lanes' low halves, then their high halves.\n#[inline(always)]\nunsafe fn ld64n(b: u64) -> R<{p2}> {{\n\tlet mut _o = [0u64; {w}];\n\tlet mut j = 0usize;\n\twhile j < {w} {{ _o[j] = (b.wrapping_add(8 * j as u64) as *const u64).read_unaligned(); j += 1; }}\n\tr64(_o)\n}}\n#[inline(always)]\nunsafe fn st64n(b: u64, v: R<{p2}>) {{\n\tlet a = l64(v);\n\tfor j in 0..{w} {{\n\t\t(b.wrapping_add(8 * j as u64) as *mut u64).write_unaligned(a[j]);\n\t}}\n}}\n/// Each lane's address `b` and its lane times `s`, as lanes of 64 bits.\n#[inline(always)]\nunsafe fn fla(b: u64, s: u64) -> R<{p2}> {{\n\tlet mut _o = [0u64; {w}];\n\tlet mut j = 0usize;\n\twhile j < {w} {{ _o[j] = b.wrapping_add((j as u64).wrapping_mul(s)); j += 1; }}\n\tr64(_o)\n}}\n/// Each running lane of `k`'s `n` bytes copied from `f[j]` to `t[j]`, in lane order.\n#[inline(always)]\nunsafe fn cpy(t: [u64; {w}], f: [u64; {w}], k: &R<{p}>, n: usize) {{\n\tlet b = bits(k);\n\tfor j in 0..{w} {{\n\t\tif b >> j & 1 != 0 {{\n\t\t\tcore::ptr::copy(f[j] as *const u8, t[j] as *mut u8, n);\n\t\t}}\n\t}}\n}}\n/// Each running lane of `k`'s `n` bytes at `t[j]` zeroed.\n#[inline(always)]\nunsafe fn zro(t: [u64; {w}], k: &R<{p}>, n: usize) {{\n\tlet b = bits(k);\n\tfor j in 0..{w} {{\n\t\tif b >> j & 1 != 0 {{\n\t\t\tcore::ptr::write_bytes(t[j] as *mut u8, 0, n);\n\t\t}}\n\t}}\n}}\n/// Lanes' places a block: lane `j`'s `n` bytes at `t + j n`, from `f + j n`. Every lane of `k` running, one copy of the\n/// block; else each running lane's.\n#[inline(always)]\nunsafe fn cpyb(t: u64, f: u64, k: &R<{p}>, n: usize) {{\n\tif all(k) {{\n\t\tcore::ptr::copy(f as *const u8, t as *mut u8, {w} * n);\n\t}} else {{\n\t\tlet mut b = bits(k);\n\t\twhile b != 0 {{\n\t\t\tlet j = b.trailing_zeros() as usize;\n\t\t\tcore::ptr::copy((f as usize).wrapping_add(j.wrapping_mul(n)) as *const u8, (t as usize).wrapping_add(j.wrapping_mul(n)) as *mut u8, n);\n\t\t\tb &= b - 1;\n\t\t}}\n\t}}\n}}\n/// Lanes' places a block (`cpyb`) zeroed.\n#[inline(always)]\nunsafe fn zrob(t: u64, k: &R<{p}>, n: usize) {{\n\tif all(k) {{\n\t\tcore::ptr::write_bytes(t as *mut u8, 0, {w} * n);\n\t}} else {{\n\t\tlet mut b = bits(k);\n\t\twhile b != 0 {{\n\t\t\tlet j = b.trailing_zeros() as usize;\n\t\t\tcore::ptr::write_bytes((t as usize).wrapping_add(j.wrapping_mul(n)) as *mut u8, 0, n);\n\t\t\tb &= b - 1;\n\t\t}}\n\t}}\n}}\n/// A thread's frames for a kernel's entry, at least `need` bytes: one buffer for every kernel (an entry runs no other).\n#[inline(never)]\nunsafe fn scratch(need: usize) -> *mut u8 {{\n\tthread_local! {{\n\t\tstatic SCRATCH: core::cell::RefCell<Vec<u8>> = const {{ core::cell::RefCell::new(Vec::new()) }};\n\t}}\n\tSCRATCH.with(|s| {{\n\t\tlet mut s = s.borrow_mut();\n\t\ts.reserve(need);\n\t\ts.as_mut_ptr()\n\t}})\n}}\n",
            p2 = 2 * p
        );
        let ld_s = map_r_expr(p, &format!("vld1q_u32(s.add({l} * r))", l = self.l));
        let ld_d = map_r_expr(p, &format!("vld1q_u32(d.add({l} * r))", l = self.l));
        let _ = writeln!(
            self.out,
            "/// Woven places (`weave`): lane `j`'s `n` bytes word by word, its word at byte `c` at `t + {sg} c + 4 j`, from\n/// `f`'s: each word's lanes a run, the lanes of `k` its, the others' as they were.\nunsafe fn cpyw(t: u64, f: u64, k: &R<{p}>, n: usize) {{\n\tfor c in (0..n).step_by(4) {{\n\t\tlet (s, d) = ((f as usize + {sg} * c) as *const u32, (t as usize + {sg} * c) as *mut u32);\n\t\tlet a: R<{p}> = {ld_s};\n\t\tlet o: R<{p}> = {ld_d};\n\t\tlet v: R<{p}> = bsl_r(*k, a, o);\n\t\tfor r in 0..{p} {{\n\t\t\tvst1q_u32(d.add({l} * r), v.0[r]);\n\t\t}}\n\t}}\n}}\n/// Woven places zeroed (`cpyw`).\nunsafe fn zrow(t: u64, k: &R<{p}>, n: usize) {{\n\tfor c in (0..n).step_by(4) {{\n\t\tlet d = (t as usize + {sg} * c) as *mut u32;\n\t\tlet o: R<{p}> = {ld_d};\n\t\tlet v: R<{p}> = bsl_r(*k, R([vdupq_n_u32(0); {p}]), o);\n\t\tfor r in 0..{p} {{\n\t\t\tvst1q_u32(d.add({l} * r), v.0[r]);\n\t\t}}\n\t}}\n}}\n/// Woven places at each lane's own address (`cpyw`).\n#[inline(always)]\nunsafe fn cpywg(t: [u64; {w}], f: [u64; {w}], k: &R<{p}>, n: usize) {{\n\tlet b = bits(k);\n\tfor j in 0..{w} {{\n\t\tif b >> j & 1 != 0 {{\n\t\t\tfor c in (0..n).step_by(4) {{\n\t\t\t\tcore::ptr::copy((f[j] as usize + {sg} * c) as *const u8, (t[j] as usize + {sg} * c) as *mut u8, 4);\n\t\t\t}}\n\t\t}}\n\t}}\n}}\n#[inline(always)]\nunsafe fn zrowg(t: [u64; {w}], k: &R<{p}>, n: usize) {{\n\tlet b = bits(k);\n\tfor j in 0..{w} {{\n\t\tif b >> j & 1 != 0 {{\n\t\t\tfor c in (0..n).step_by(4) {{\n\t\t\t\tcore::ptr::write_bytes((t[j] as usize + {sg} * c) as *mut u8, 0, 4);\n\t\t\t}}\n\t\t}}\n\t}}\n}}",
            sg = SG,
            l = self.l
        );
        let _ = writeln!(
            self.out,
            "/// The kernel's arguments into its frame (`argv`'s each): `(argument, offset, bytes, each lane's, a pointer)`, each\n/// lane's at its place and the lane times its bytes, else once, in the first lane's. A pointer is the host's `usize`\n/// widened to the device's 8 bytes (wasm32's 4-byte pointers; elsewhere the same 8 bytes).\n#[inline(never)]\nunsafe fn fill(fp: *mut u8, argv: *const *const u8, at: &[(usize, usize, usize, bool, bool)]) {{\n\tfor &(j, off, n, each, ptr) in at {{\n\t\tlet a = argv.wrapping_add(j).read_unaligned();\n\t\tlet wide = if ptr {{ (a as *const usize).read_unaligned() as u64 }} else {{ 0 }};\n\t\tlet s = if ptr {{ &wide as *const u64 as *const u8 }} else {{ a }};\n\t\tif each {{\n\t\t\tfor lane in 0..{w} {{\n\t\t\t\tcore::ptr::copy(s, fp.add(off + lane * n), n);\n\t\t\t}}\n\t\t}} else {{\n\t\t\tcore::ptr::copy(s, fp.add(off), n);\n\t\t}}\n\t}}\n}}"
        );
    }

    /// The kernel's entry: its arguments' checks, its group's frames and state, each chunk's run of its regions.
    fn entry(&mut self, regioned: bool) {
        let (w, name) = (self.w, self.name.clone());
        let mut o = String::new();
        let _ = writeln!(o, "/// The group `l.group`'s threads, {w} at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,\n/// a value's bytes).\n///\n/// # Safety\n///\n/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.");
        let _ = writeln!(o, "pub unsafe fn {name}_w{w}(argv: *const *const u8, l: &Launch) {{");
        o += "\tlet n = l.block[0] * l.block[1] * l.block[2];\n";
        o += "\tassert!(l.block[1] == 1 && l.block[2] == 1, \"a 1-D group\");\n";
        if self.group || self.one_group {
            let _ = writeln!(o, "\tassert!(n == {w}, \"{name}: a group of one SIMD group ({w} threads)\");");
        }
        let tgw = self.tg.div_ceil(8).max(1);
        let _ = writeln!(o, "\tlet mut tgm = core::mem::MaybeUninit::<[u64; {tgw}]>::uninit();\n\tlet tg = tgm.as_mut_ptr() as *mut u8;");
        let chunks = format!("n.div_ceil({w}) as usize");
        // A chunk's frame: its lanes' variables in the SSA's layout (`SG` lanes a variable, the chunk's the first `w`). Each chunk has its own where its
        // regions keep them across a barrier; else the chunks, one after another, share one.
        let fb = (self.frame.next_multiple_of(16) * SG).max(16);
        let st = self.state.next_multiple_of(16).max(16);
        let fstep = if regioned { fb } else { 0 };
        if regioned || self.uses_frame {
            let need = format!("{chunks} * {} + {fb}", if regioned { fb + st } else { 0 });
            let _ = writeln!(o, "\tlet frames: *mut u8 = scratch({need});");
        } else {
            o += "\tlet frames: *mut u8 = core::ptr::null_mut();\n";
        }
        if regioned {
            let _ = writeln!(o, "\tlet states = frames.add({chunks} * {fb} + {fb});");
        }
        // The arguments in each lane's place in a chunk's frame (`fp`), as the runtime's (`exec::run`). By
        // `core::ptr::copy`: `copy_nonoverlapping`'s check that the bytes do not overlap (a build's with debug
        // assertions) was five instructions of each lane's copy, a third of a kernel's entry.
        let mut fill = String::new();
        let mut table: Vec<String> = Vec::new();
        if self.uses_frame {
            let ssa = self.ssa;
            let addressed: Vec<(u32, bool)> = ssa.funcs.iter().chain(std::iter::once(&ssa.full)).flat_map(|f| f.insts.iter().filter(|i| i.op == O::FrameAddr).map(|i| (i.a, i.c != 0))).collect();
            for (j, &(off, m)) in self.params.iter().enumerate() {
                let bytes = m.bytes();
                let at: Vec<(u32, bool)> = addressed.iter().copied().filter(|&(a, _)| a >= off * SG && a < off * SG + SG * bytes).collect();
                // Only a parameter the kernel reads from its frame (not a value the SSA reads from `argv`).
                if at.is_empty() {
                    continue;
                }
                // Kept once for the lanes (`ssa::one_vars`): each address of it uniform, in the first lane's place.
                let each = !at.iter().all(|&(a, uni)| uni && a < off * SG + bytes);
                // A pointer is read as the host's `usize`, widened (`fill`): wasm32's are 4 bytes (`adcdd3c3d6`).
                table.push(format!("({j}, {}, {bytes}, {each}, {})", off * SG, m == M::PTR));
            }
        }
        // One call of the module's `fill` with the places' table: a loop unrolled for each argument and lane was 7% of
        // the delta library's code.
        if !table.is_empty() {
            let _ = write!(fill, "fill(fp, argv, &[{}]);", table.join(", "));
        }
        if regioned {
            let _ = writeln!(o, "\tfor c in 0..{chunks} {{\n\t\tlet fp = frames.add(c * {fb});\n\t\t{fill}\n\t\t(states.add(c * {st}) as *mut u32).write(0);\n\t}}");
        }
        let cx = format!("Cx {{ l, lid0, fp: frames.wrapping_add(c * {fstep}), tg, argv }}");
        let part = "clt_r(iota(lid0), splat(n))".to_string();
        // A group of one SIMD group: its one chunk of every lane.
        let (step, run) = if self.one_group {
            (format!("b0_{name}_f(cx, st)"), format!("b0_{name}_f(cx);"))
        } else {
            (format!("if lid0 + {w} <= n {{ b0_{name}_f(cx, st) }} else {{ b0_{name}_p(cx, {part}, st) }}"), format!("if lid0 + {w} <= n {{\n\t\t\tb0_{name}_f(cx);\n\t\t}} else {{\n\t\t\tb0_{name}_p(cx, {part});\n\t\t}}"))
        };
        if regioned {
            let _ = writeln!(o, "\tloop {{\n\t\tlet mut more = false;\n\t\tfor c in 0..{chunks} {{\n\t\t\tlet lid0 = (c * {w}) as u32;\n\t\t\tlet st = states.add(c * {st});\n\t\t\tif (st as *const u32).read() == {END} {{\n\t\t\t\tcontinue;\n\t\t\t}}\n\t\t\tlet cx = {cx};\n\t\t\tlet next = {step};\n\t\t\t(st as *mut u32).write(next);\n\t\t\tmore |= next != {END};\n\t\t}}\n\t\tif !more {{\n\t\t\tbreak;\n\t\t}}\n\t}}");
        } else {
            let _ = writeln!(o, "\tfor c in 0..{chunks} {{\n\t\tlet lid0 = (c * {w}) as u32;\n\t\tlet fp = frames;\n\t\t{fill}\n\t\tlet cx = {cx};\n\t\t{run}\n\t}}");
        }
        o += "}\n";
        self.out += &o;
    }

    /// A value's place in a chunk's state, of version `v` (its bytes `n`).
    fn slot(&mut self, v: u8, x: V, n: u32) -> u32 {
        if let Some(&s) = self.slots.get(&(v, x)) {
            return s;
        }
        let at = self.state.max(16).next_multiple_of(16);
        self.state = at + n;
        self.slots.insert((v, x), at);
        at
    }
}

/// What function a printer writes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    /// A function the SSA calls (its index).
    Callee(usize),
    /// The kernel's: 0 for a chunk of some lanes (`_p`), 1 for every lane (`_f`).
    Kernel(u8),
}

/// A node of a function's control flow: a block from its instruction `i` (a region's start may be part way in).
type Node = (usize, usize);

/// An address as its lanes' places (`Fp::form`).
#[derive(Clone, Debug)]
enum Ad {
    /// One for the lanes: a `u64`'s text.
    Uni(String),
    /// A uniform base (a `u64`'s text) and each lane's 32-bit index (a value of lanes, or the chunk's lane `j`),
    /// times a constant scale.
    At { base: String, ix: Option<V>, scale: u64 },
    /// Each lane's own 64-bit address.
    Gen,
}

/// A function's printer.
struct Fp<'m, 'a> {
    m: &'m mut Mo<'a>,
    f: &'a Func,
    role: Role,
    p: u32,
    w: u32,
    /// The control flow's nodes (a region's), their successors, order and dominators.
    nodes: Vec<Node>,
    at: HashMap<Node, usize>,
    succs: Vec<Vec<usize>>,
    order: Vec<usize>,
    rank: Vec<usize>,
    idom: Vec<usize>,
    merge: Vec<bool>,
    header: Vec<bool>,
    /// A region's ends (`Mo::slots`): the region a jump to a block starts (`ssa::regions`' `resume`), and the
    /// instructions that end one.
    resume: Vec<bool>,
    splits: HashSet<V>,
    reg_ids: HashMap<Lab, u32>,
    regioned: bool,
    live_out: Vec<Vec<bool>>,
    /// Values restored from `st` at the start of the current region: `form` must not look past them into earlier regions.
    restored: HashSet<V>,
    forms: HashMap<V, Ad>,
    steps: HashMap<V, Option<(String, u64)>>,
    /// Whether the function writes no frame variable (`frame_unwritten`): its frame variables' lanes then the same
    /// throughout, each read once at its top (`hoisted`, by the read's text).
    frame_ro: bool,
    hoisted: Vec<(String, String)>,
    /// Each lanes' pointer's count of the function's loads and stores at it and a uniform offset (`root`): a gather of
    /// one others share inlined (its lanes' addresses read out once for them all), alone called (`Mo::called`).
    roots: Option<HashMap<(bool, V), usize>>,
    /// Each block whether it is in a loop (`ssa::loop_blocks`): a gather there inlined, as it runs many times.
    looped: Vec<bool>,
    /// The masks known to have a lane where the code being printed runs: the side of a branch on `Any` of them.
    on: Vec<V>,
    /// The values printed in their one use, not kept in variables (`fold_candidates`); their expressions once made
    /// (`def`) and whether they were read; those found to need a variable after all, for the function's next print.
    fold: HashSet<V>,
    keep: HashSet<V>,
    folded: std::cell::RefCell<HashMap<V, (String, u32)>>,
    unfold: std::cell::RefCell<HashSet<V>>,
    out: String,
    ind: usize,
}

/// Expression `e` as an operand: in parentheses where its top level has more than one term.
fn wrap(e: &str) -> String {
    let mut depth = 0i32;
    let mut bare = e.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_');
    for c in e.chars() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ' ' if depth == 0 => bare = false,
            _ => {}
        }
    }
    if bare { e.to_string() } else { format!("({e})") }
}

impl<'m, 'a> Fp<'m, 'a> {
    fn new(m: &'m mut Mo<'a>, f: &'a Func, role: Role) -> Self {
        let (p, w) = (m.p, m.w);
        Fp { m, f, role, p, w, nodes: Vec::new(), at: HashMap::new(), succs: Vec::new(), order: Vec::new(), rank: Vec::new(), idom: Vec::new(), merge: Vec::new(), header: Vec::new(), resume: Vec::new(), splits: HashSet::new(), reg_ids: HashMap::new(), regioned: false, live_out: Vec::new(), restored: HashSet::new(), forms: HashMap::new(), steps: HashMap::new(), frame_ro: false, hoisted: Vec::new(), roots: None, looped: Vec::new(), on: Vec::new(), fold: HashSet::new(), keep: HashSet::new(), folded: Default::default(), unfold: Default::default(), out: String::new(), ind: 1 }
    }

    fn line(&mut self, s: impl AsRef<str>) {
        for _ in 0..self.ind {
            self.out.push('\t');
        }
        self.out += s.as_ref();
        self.out.push('\n');
    }

    fn inst(&self, x: V) -> &'a Inst {
        self.f.inst(x)
    }

    fn version(&self) -> u8 {
        match self.role {
            Role::Kernel(v) => v,
            Role::Callee(_) => 2,
        }
    }

    // Types.

    /// A uniform value's Rust type.
    fn uty(m: M) -> R<&'static str> {
        Ok(match m {
            _ if m.is_agg() => "u64",
            M::B => "bool",
            M::I8 => "i8",
            M::U8 => "u8",
            M::I16 => "i16",
            M::U16 => "u16",
            M::I32 => "i32",
            M::U32 => "u32",
            M::I64 => "i64",
            M::U64 | M::PTR => "u64",
            M::F32 => "f32",
            M::F64 => "f64",
            _ => return err(format!("a value of {m:?}")),
        })
    }

    fn wide(m: M) -> bool {
        m.bytes() == 8 || m == M::PTR || m.is_agg()
    }

    /// Registers of lanes of `m`.
    fn regs(&self, m: M) -> u32 {
        if Self::wide(m) { 2 * self.p } else { self.p }
    }

    fn lty(&self, m: M) -> String {
        format!("R<{}>", self.regs(m))
    }

    fn vty(&self, x: V) -> R<Option<String>> {
        let i = self.inst(x);
        Ok(match i.shape {
            Shape::None => None,
            Shape::Uniform if i.m == M::VOID => None,
            Shape::Uniform => Some(Self::uty(i.m)?.to_string()),
            Shape::Lanes => Some(self.lty(i.m)),
            Shape::Mask => Some(format!("R<{}>", self.p)),
        })
    }

    // Values.

    /// Value `x`'s text: its variable, or a folded value's expression (`fold`), which must be read once, after it
    /// is made; else it is one to keep a variable (`unfold`) when the function is printed again.
    fn n(&self, x: V) -> String {
        if let Some(e) = self.named(x) {
            return e;
        }
        if self.fold.contains(&x) {
            let mut folded = self.folded.borrow_mut();
            match folded.get_mut(&x) {
                Some((e, reads)) if *reads == 0 => {
                    *reads = 1;
                    return wrap(e);
                }
                _ => {
                    self.unfold.borrow_mut().insert(x);
                }
            }
        }
        format!("v{x}")
    }

    /// A value that needs no variable, its text at every use: a constant's literal, a called function's argument's
    /// parameter.
    fn named(&self, x: V) -> Option<String> {
        let i = self.inst(x);
        match i.op {
            O::Const => {
                let m = i.m;
                let v = crate::ops::norm(m, u64::from(i.a) | u64::from(i.b) << 32);
                Some(match m {
                    M::B => format!("{}", v != 0),
                    M::F32 => format!("f32::from_bits({}u32)", v as u32),
                    M::F64 => format!("f64::from_bits({v}u64)"),
                    _ if m.signed() => format!("({}i64 as {})", v as i64, Self::uty(m).ok()?),
                    _ => format!("{v}{}", Self::uty(m).ok()?),
                })
            }
            O::Arg if matches!(self.role, Role::Callee(_)) => Some(format!("a{}", i.a)),
            _ => None,
        }
    }

    /// The values that may be printed in their one use (`n`) rather than kept in variables: pure (a constant, an
    /// operation of values), read once, by a later instruction of their block that is no jump (whose block
    /// parameters' assignments are in turn) with no region's end between; an operation's, the next.
    fn fold_candidates(&self, not: &HashSet<V>) -> HashSet<V> {
        let f = self.f;
        let mut reads: HashMap<V, (u32, V)> = HashMap::new();
        for b in &f.blocks {
            for &y in &b.insts {
                for x in crate::ssa::reads(f, y) {
                    let e = reads.entry(x).or_insert((0, y));
                    e.0 += 1;
                    e.1 = y;
                }
            }
        }
        let mut out = HashSet::new();
        for b in &f.blocks {
            for (j, &x) in b.insts.iter().enumerate() {
                if not.contains(&x) || !matches!(self.inst(x).op, O::Bin | O::Un | O::Cast | O::Select) {
                    continue;
                }
                let Some(&(1, y)) = reads.get(&x) else { continue };
                if matches!(self.inst(y).op, O::Jump) {
                    continue;
                }
                let Some(k) = b.insts[j + 1..].iter().position(|&z| z == y) else { continue };
                // An operation where it is made: its use the next instruction (made later, the label passes' gate
                // went from 109.5 to 110.0 instructions a node).
                if k > 0 {
                    continue;
                }
                if b.insts[j + 1..j + 1 + k].iter().any(|z| self.splits.contains(z) || matches!(self.inst(*z).op, O::Bar | O::SgBar)) {
                    continue;
                }
                out.insert(x);
            }
        }
        out
    }

    /// Value `x` (uniform) as a `u64` (an address's arithmetic).
    fn u64_of(&self, x: V) -> String {
        let i = self.inst(x);
        if i.op == O::Const {
            return format!("{}u64", crate::ops::norm(i.m, u64::from(i.a) | u64::from(i.b) << 32));
        }
        match i.m {
            M::B => format!("({} as u64)", self.n(x)),
            M::F32 | M::F64 => format!("({}.to_bits() as u64)", self.n(x)),
            _ => format!("({} as u64)", self.n(x)),
        }
    }

    /// Value `x` as lanes of `m` (a uniform one in every lane).
    fn lanes(&self, x: V, m: M) -> String {
        let i = self.inst(x);
        if i.shape != Shape::Uniform {
            return self.n(x);
        }
        Self::splat_of(&self.n(x), i.m, m)
    }

    /// Uniform value `v` of type `vm` as lanes of `m`.
    fn splat_of(v: &str, vm: M, m: M) -> String {
        if Self::wide(m) {
            return match vm {
                M::F64 => format!("splat64({v}.to_bits())"),
                M::B => format!("splat64(if {v} {{ u64::MAX }} else {{ 0 }})"),
                _ => format!("splat64({v} as u64)"),
            };
        }
        match vm {
            M::B => format!("splat(if {v} {{ u32::MAX }} else {{ 0 }})"),
            M::F32 => format!("splat({v}.to_bits())"),
            M::I8 | M::I16 => format!("splat({v} as i32 as u32)"),
            M::U64 | M::I64 | M::PTR => format!("splat({v} as u32)"),
            _ if vm.is_agg() => format!("splat({v} as u32)"),
            _ => format!("splat({v} as u32)"),
        }
    }

    /// Mask `x`'s text (none: every lane).
    fn mask(&self, x: V) -> String {
        if x == NONE {
            return format!("R([vdupq_n_u32(u32::MAX); {}])", self.p);
        }
        let i = self.inst(x);
        match i.shape {
            Shape::Uniform => format!("splat(if {} {{ u32::MAX }} else {{ 0 }})", self.n(x)),
            Shape::Lanes => format!("cne_r({}, R([vdupq_n_u32(0); {}]))", self.n(x), self.p),
            _ => self.n(x),
        }
    }

    /// Whether mask `x` has every lane (the all-lanes version's entry, and what it makes).
    fn full(&self, x: V) -> bool {
        x == NONE || self.inst(x).op == O::AllLanes || (self.role == Role::Kernel(1) && self.inst(x).op == O::Entry)
    }

    /// Whether mask `x` has a lane wherever its code runs: a function's entry (a chunk has a lane; a call is behind
    /// its guard, `ssa`'s `guard_pays`, so a called function's has one).
    fn some(&self, x: V) -> bool {
        self.full(x) || self.inst(x).op == O::Entry || self.on.contains(&x)
    }

    fn zero(&self, m: M) -> String {
        format!("R([vdupq_n_u32(0); {}])", self.regs(m))
    }

    fn konst(&self, x: V) -> Option<u64> {
        let i = self.inst(x);
        (i.op == O::Const).then(|| crate::ops::norm(i.m, u64::from(i.a) | u64::from(i.b) << 32))
    }

    // Forms of lanes' values.

    /// Value `x`'s lanes as a uniform first lane's and a step (`first + j * step`), where it is so.
    fn steps(&mut self, x: V) -> Option<(String, u64)> {
        if let Some(s) = self.steps.get(&x) {
            return s.clone();
        }
        let i = *self.inst(x);
        if let Some(y) = self.one_source(x) {
            let r = self.steps(y);
            self.steps.insert(x, r.clone());
            return r;
        }
        let r = match i.op {
            _ if i.shape == Shape::Uniform => Some((self.u64_of(x), 0)),
            O::Lid if self.konst(i.a) == Some(0) => Some(("(cx.lid0 as u64)".to_string(), 1)),
            O::Gid if self.konst(i.a) == Some(0) => Some(("(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)".to_string(), 1)),
            O::Lane => Some(("((cx.lid0 % 32) as u64)".to_string(), 1)),
            O::Cast if !M(i.b).float() && !i.m.float() && M(i.b) != M::B && i.m.bytes() >= M(i.b).bytes() && !M(i.b).signed() => self.steps(i.a),
            O::Bin => {
                let op = Op::of(u32::from(i.sub));
                let om = M(i.d);
                if om.float() || om == M::B {
                    None
                } else {
                    match op {
                        Op::Add => match (self.steps(i.a), self.steps(i.b)) {
                            (Some((a, s)), Some((b, t))) => Some((format!("{a}.wrapping_add({b})"), s + t)),
                            _ => None,
                        },
                        Op::Sub if self.inst(i.b).shape == Shape::Uniform => self.steps(i.a).map(|(a, s)| (format!("{a}.wrapping_sub({})", self.u64_of(i.b)), s)),
                        Op::Mul => match (self.steps(i.a), self.konst(i.b)) {
                            (Some((a, s)), Some(c)) => Some((format!("{a}.wrapping_mul({c})"), s * c)),
                            _ => None,
                        },
                        Op::Shl => match (self.steps(i.a), self.konst(i.b)) {
                            (Some((a, s)), Some(c)) if c < 32 => Some((format!("({a} << {c})"), s << c)),
                            _ => None,
                        },
                        _ => None,
                    }
                }
            }
            _ => None,
        };
        // A step past what 32 bits hold is no step.
        let r = r.filter(|(_, s)| *s < 1 << 20);
        self.steps.insert(x, r.clone());
        r
    }

    /// Address `x`'s form.
    fn form(&mut self, x: V) -> Ad {
        if let Some(a) = self.forms.get(&x) {
            return a.clone();
        }
        let i = *self.inst(x);
        if self.restored.contains(&x) && i.shape != Shape::Uniform {
            self.forms.insert(x, Ad::Gen);
            return Ad::Gen;
        }
        if let Some(y) = self.one_source(x) {
            let r = self.form(y);
            self.forms.insert(x, r.clone());
            return r;
        }
        let un = |m: M| !m.float() && !m.is_agg() && m != M::B && !m.signed() && m.bytes() <= 4;
        let r = match i.op {
            _ if i.shape == Shape::Uniform => Ad::Uni(self.u64_of(x)),
            O::FrameAddr => Ad::At { base: format!("(fp as u64).wrapping_add({})", self.fr(i.a)), ix: None, scale: u64::from(i.b) },
            O::Cast if un(M(i.b)) && Self::wide(i.m) => Ad::At { base: "0u64".into(), ix: Some(i.a), scale: 1 },
            O::Bin => {
                let op = Op::of(u32::from(i.sub));
                let (fa, ub) = (i.a, i.b);
                match op {
                    Op::Add | Op::Sub => {
                        let (lane, uni) = if op == Op::Add && self.inst(fa).shape == Shape::Uniform { (ub, fa) } else { (fa, ub) };
                        if self.inst(uni).shape != Shape::Uniform || self.inst(lane).shape == Shape::Uniform {
                            Ad::Gen
                        } else {
                            match self.form(lane) {
                                Ad::At { base, ix, scale } => {
                                    let u = self.u64_of(uni);
                                    let base = if op == Op::Add { format!("{base}.wrapping_add({u})") } else { format!("{base}.wrapping_sub({u})") };
                                    Ad::At { base, ix, scale }
                                }
                                _ => Ad::Gen,
                            }
                        }
                    }
                    Op::Mul | Op::Shl => match (self.form(fa), self.konst(ub)) {
                        (Ad::At { base, ix, scale }, Some(c)) if base == "0u64" && ix.is_some() && (op == Op::Mul || c < 32) => {
                            Ad::At { base, ix, scale: if op == Op::Mul { scale * c } else { scale << c } }
                        }
                        _ => Ad::Gen,
                    },
                    _ => Ad::Gen,
                }
            }
            _ => Ad::Gen,
        };
        self.forms.insert(x, r.clone());
        r
    }

    /// The one value block parameter `x` is set to by every jump to its block, if one (a join of one value).
    fn one_source(&self, x: V) -> Option<V> {
        let f = self.f;
        let i = self.inst(x);
        // A value as it is: a cast to its own width's integer, an agreed value.
        let int = |m: M| !m.float() && m != M::B && !m.is_agg();
        if i.op == O::Cast && int(i.m) && int(M(i.b)) && (i.m.bytes() == M(i.b).bytes() || (Self::wide(i.m) && Self::wide(M(i.b)))) && self.inst(i.a).shape == i.shape {
            return Some(i.a);
        }
        if i.op == O::Agree && i.c != NONE && self.inst(i.c).shape == i.shape {
            return Some(i.c);
        }
        if i.op != O::Param || i.shape == Shape::Uniform {
            return None;
        }
        let (b, k) = f.blocks.iter().enumerate().find_map(|(b, blk)| blk.params.iter().position(|&p| p == x).map(|k| (b, k)))?;
        let mut one = None;
        for blk in &f.blocks {
            let Some(&t) = blk.insts.last() else { continue };
            let i = f.inst(t);
            if i.op != O::Jump || i.a as usize != b {
                continue;
            }
            let y = *f.args_of(i).get(k)?;
            if y == x {
                continue;
            }
            match one {
                None => one = Some(y),
                Some(o) if o == y => {}
                _ => return None,
            }
        }
        // Its source's value at each jump is the one it holds (an SSA value, defined once).
        one.filter(|&y| self.inst(y).shape == self.inst(x).shape)
    }

    /// An `At` form's index lanes.
    fn ix(&self, ix: Option<V>) -> String {
        match ix {
            Some(v) => self.lanes(v, M::U32),
            None => "iota(0)".into(),
        }
    }

    /// A frame offset of the SSA's: a chunk's frame is the SSA's layout, each variable's `SG` lanes, the chunk's the
    /// first `w`.
    fn fr(&self, a: u32) -> u64 {
        u64::from(a)
    }

    // Functions.

    /// A function the SSA calls.
    fn function(&mut self) -> R<String> {
        let Role::Callee(id) = self.role else { unreachable!() };
        let f = self.f;
        // On NEON, a C function, its mask's and lanes' registers each a parameter: the C ABI passes them in v0–v7
        // (Rust's passes each register array by a pointer to a copy the caller makes: 1.04 instructions a register a
        // call, and a pointer an integer register, the arguments past x7 then stored to the stack).
        let split = self.m.t == Target::Neon;
        let mut ps = vec!["cx: &Cx".to_string(), "fp: *mut u8".to_string()];
        let mut unsplit = String::new();
        let mut reads = String::new();
        let mut lanes = |ps: &mut Vec<String>, name: String, n: u32| {
            if split {
                let rs: Vec<String> = (0..n).map(|r| format!("{name}_{r}")).collect();
                ps.extend(rs.iter().map(|r| format!("{r}: uint32x4_t")));
                let _ = writeln!(unsplit, "\tlet {name} = R([{}]);", rs.join(", "));
            } else {
                ps.push(format!("{name}: R<{n}>"));
            }
        };
        lanes(&mut ps, "k".to_string(), self.p);
        for (j, &(m, sh)) in f.args.iter().enumerate() {
            match sh {
                Shape::Uniform if self.m.kargs.contains_key(&(id, j as u32)) => {
                    let _ = writeln!(reads, "\tlet a{j}: {} = {};", Self::uty(m)?, self.argv(self.m.kargs[&(id, j as u32)], m)?);
                }
                Shape::Uniform => ps.push(format!("a{j}: {}", Self::uty(m)?)),
                _ => lanes(&mut ps, format!("a{j}"), self.regs(m)),
            }
        }
        let ret = match f.ret.1 {
            Shape::Uniform if f.ret.0 != M::VOID => format!(" -> {}", Self::uty(f.ret.0)?),
            Shape::Lanes => format!(" -> {}", self.lty(f.ret.0)),
            _ => String::new(),
        };
        let mut head = String::new();
        self.graph((0, 0), &[]);
        self.fold = self.fold_candidates(&self.keep);
        self.declare()?;
        let entry = self.entry_node();
        self.tree(entry)?;
        // Declared a call (C's `noinline`): never inlined. Another, where the kernels share their functions' text
        // (`one_group`), the compiler's to inline: a hint (`#[inline]`, which has the compiler make it again in each
        // unit of code that calls it) only at `INLINE_LINES` lines or fewer, as the tree printer's. Else a function a
        // kernel inlines unless large (`#[inline]`).
        let never = if self.m.never.contains(&f.name) {
            "#[inline(never)]\n"
        } else if !self.m.one_group || self.out.matches('\n').count() <= INLINE_LINES {
            "#[inline]\n"
        } else {
            ""
        };
        let abi = if split { "extern \"C\" " } else { "" };
        let _ = writeln!(head, "/// `{}`, called.\n{never}unsafe {abi}fn b{id}_{}({}){ret} {{\n{unsplit}{reads}", f.name, f.name, ps.join(", "));
        head.pop();
        Ok(format!("{head}{}}}\n\n", self.out))
    }

    /// A version of the kernel's function: its regions, and their dispatch.
    fn kernel(&mut self) -> R<String> {
        let Role::Kernel(v) = self.role else { unreachable!() };
        let f = self.f;
        let suffix = if v == 1 { "f" } else { "p" };
        let name = self.m.name.clone();
        let kp = if v == 1 { String::new() } else { format!(", k: R<{}>", self.p) };
        let nb = f.blocks.len();
        let (starts, resume) = if self.m.group {
            (Vec::new(), vec![false; nb])
        } else {
            let dec = vec![false; nb];
            let (_, resume) = crate::ssa::regions(f, &dec);
            let mut starts = Vec::new();
            for (b, blk) in f.blocks.iter().enumerate() {
                for &x in &blk.insts {
                    if matches!(f.inst(x).op, O::Bar | O::SgBar) {
                        starts.push(Lab::Split(x, 0));
                    }
                }
                if resume[b] {
                    starts.push(Lab::Join(b));
                }
            }
            (starts, resume)
        };
        if starts.is_empty() {
            // One region: the chunk's run of the whole function.
            let mut head = String::new();
            let _ = writeln!(head, "/// `{name}`'s chunk of {}.\nunsafe fn b0_{name}_{suffix}(cx: Cx{kp}) {{\n\tlet (fp, cx) = (cx.fp, &cx);", if v == 1 { "every lane" } else { "some lanes" });
            self.graph((0, 0), &[]);
            self.fold = self.fold_candidates(&self.keep);
            self.declare()?;
            self.frame_ro = self.frame_unwritten();
            self.line(HOIST);
            let entry = self.entry_node();
            self.tree(entry)?;
            self.splice_hoisted();
            return Ok(format!("{head}{}}}\n\n", self.out));
        }
        self.regioned = true;
        self.resume = resume;
        self.live_out = crate::ssa::live_out(f);
        let mut labs = vec![Lab::Start];
        labs.extend(starts.iter().copied());
        for (k, &l) in labs.iter().enumerate() {
            self.reg_ids.insert(l, k as u32);
            if let Lab::Split(x, _) = l {
                self.splits.insert(x);
            }
        }
        self.fold = self.fold_candidates(&self.keep);
        let mut text = String::new();
        for (k, &l) in labs.iter().enumerate() {
            let (start, loads): (Node, Vec<V>) = match l {
                Lab::Start => ((0, 0), Vec::new()),
                Lab::Split(x, _) => {
                    let b = self.block_of(x);
                    let i = f.blocks[b].insts.iter().position(|&y| y == x).expect("the split's place") + 1;
                    ((b, i), self.live_after(b, i))
                }
                Lab::Join(b) => {
                    let mut ls = self.live_in(b);
                    ls.extend(f.blocks[b].params.iter().copied());
                    ((b, 0), ls)
                }
            };
            self.out.clear();
            self.ind = 1;
            self.forms.clear();
            self.restored = loads.iter().copied().collect();
            self.graph(start, &loads);
            let rem = self.remade(start);
            self.declare_with(&[loads.clone(), rem.clone()].concat())?;
            self.frame_ro = self.frame_unwritten();
            self.hoisted.clear();
            for x in rem {
                let i = *self.inst(x);
                self.one(x, &i)?;
            }
            for x in loads.iter().copied().filter(|&x| self.named(x).is_none()).collect::<Vec<_>>() {
                let n = self.bytes_of(x);
                let s = self.m.slot(v, x, n);
                let ty = self.vty(x)?.unwrap_or_default();
                self.line(format!("{} = (st.add({s}) as *const {ty}).read_unaligned();", self.n(x)));
            }
            self.line(HOIST);
            let entry = self.entry_node();
            self.tree(entry)?;
            self.splice_hoisted();
            // Out of line: its dispatch is a chunk's state's, and every region in one function spills across them.
            let _ = writeln!(text, "/// `{name}`'s region {k} ({l:?}) of a chunk of {}: the region it runs next.\n#[inline(never)]\nunsafe fn b0_{name}_{suffix}{k}(cx: Cx{kp}, st: *mut u8) -> u32 {{\n\tlet (fp, cx) = (cx.fp, &cx);\n{}}}\n", if v == 1 { "every lane" } else { "some lanes" }, self.out);
        }
        let ka = if v == 1 { "" } else { ", k" };
        let _ = writeln!(text, "/// `{name}`'s chunk of {}: its next region.\nunsafe fn b0_{name}_{suffix}(cx: Cx{kp}, st: *mut u8) -> u32 {{\n\tmatch (st as *const u32).read() {{", if v == 1 { "every lane" } else { "some lanes" });
        for k in 0..labs.len() {
            let _ = writeln!(text, "\t\t{k} => b0_{name}_{suffix}{k}(cx{ka}, st),");
        }
        let _ = writeln!(text, "\t\t_ => {END},\n\t}}\n}}\n");
        Ok(text)
    }

    /// The constants a region reads that an earlier one made: made again at its start (`kept` keeps none).
    fn remade(&self, start: Node) -> Vec<V> {
        let f = self.f;
        if start == (0, 0) {
            return Vec::new();
        }
        let mut defined = HashSet::new();
        for &(b, i) in &self.nodes {
            defined.extend(f.blocks[b].params.iter().copied());
            defined.extend(f.blocks[b].insts[i..].iter().copied());
        }
        let mut out: Vec<V> = Vec::new();
        for &(b, i) in &self.nodes {
            let succ: Vec<V> = f.succs(b).into_iter().filter(|&s| !self.resume.is_empty() && self.resume[s as usize]).flat_map(|s| self.live_in(s as usize)).collect();
            for x in f.blocks[b].insts[i..].iter().flat_map(|&x| crate::ssa::reads(f, x)).chain(succ) {
                if !defined.contains(&x) && self.remakeable(x, 4) && !out.contains(&x) {
                    // Its operands first.
                    for u in crate::ssa::reads(f, x) {
                        if !defined.contains(&u) && !out.contains(&u) {
                            out.push(u);
                        }
                    }
                    out.push(x);
                }
            }
        }
        out
    }

    /// The hoisted reads (`hoisted`) where the function's top's marker is.
    fn splice_hoisted(&mut self) {
        let mut h = String::new();
        for (e, n) in &self.hoisted {
            let _ = writeln!(h, "\tlet {n} = {e};");
        }
        self.out = self.out.replacen(&format!("\t{HOIST}\n"), &h, 1);
    }

    /// Whether the kernel's function (its region's nodes) writes no byte of its frame: each store's, copy's, zeroing's and atomic's
    /// address none of its frame's, and no call it passes a frame address to writes. A called function's frame is
    /// past its caller's.
    fn frame_unwritten(&self) -> bool {
        let f = self.f;
        if !matches!(self.role, Role::Kernel(_)) {
            return false;
        }
        // Each value whether it may be a frame address (to a fixed point: a block parameter's, its jumps').
        let n = f.insts.len();
        let mut d = vec![false; n];
        loop {
            let mut changed = false;
            for blk in &f.blocks {
                for &x in &blk.insts {
                    let i = f.inst(x);
                    let v = match i.op {
                        O::FrameAddr => true,
                        // A pointer read from memory or a call's may be any (an integer's offset to a buffer's
                        // address stays in its buffer).
                        O::Load | O::Call | O::Atomic | O::Shuffle | O::Reduce => i.m == M::PTR,
                        O::Bin | O::Un | O::Cast | O::Select | O::First | O::LaneOp => i.uses().any(|u| u != NONE && (u as usize) < n && d[u as usize]),
                        _ => false,
                    };
                    if v && !d[x as usize] {
                        d[x as usize] = true;
                        changed = true;
                    }
                    if i.op == O::Jump {
                        let ps = &f.blocks[i.a as usize].params;
                        for (k, &y) in f.args_of(i).iter().enumerate() {
                            if let Some(&p) = ps.get(k)
                                && d[y as usize]
                                && !d[p as usize]
                            {
                                d[p as usize] = true;
                                changed = true;
                            }
                        }
                    }
                }
            }
            if !changed {
                break;
            }
        }
        let writes = |id: usize| -> bool {
            // Whether a called function, or one it calls, writes memory at all.
            let mut seen = vec![false; self.m.ssa.funcs.len()];
            let mut todo = vec![id];
            while let Some(c) = todo.pop() {
                if std::mem::replace(&mut seen[c], true) {
                    continue;
                }
                for i in &self.m.ssa.funcs[c].insts {
                    match i.op {
                        O::Store | O::Copy | O::Zero | O::Atomic | O::MatrixGemm | O::MatrixSgMma => return true,
                        O::Call => todo.push(i.a as usize),
                        _ => {}
                    }
                }
            }
            false
        };
        // The function's (a region's) own instructions.
        let own: Vec<&Inst> = self.nodes.iter().flat_map(|&(b, i)| f.blocks[b].insts[i..].iter().map(|&x| f.inst(x))).collect();
        own.into_iter().all(|i| match i.op {
            O::Store | O::Copy | O::Zero | O::Atomic => !d[i.a as usize],
            O::MatrixGemm | O::MatrixSgMma => false,
            O::Call => !f.args_of(i).iter().any(|&y| d[y as usize]) || !writes(i.a as usize),
            _ => true,
        })
    }

    /// Whether address `x` is in the group's memory: the group's place plus an offset.
    fn in_group(&self, x: V, depth: u32) -> bool {
        if depth > 16 {
            return false;
        }
        let i = self.inst(x);
        if let Some(y) = self.one_source(x) {
            return self.in_group(y, depth + 1);
        }
        match i.op {
            O::Shared => true,
            O::Cast => self.in_group(i.a, depth + 1),
            O::Bin if Op::of(u32::from(i.sub)) == Op::Add => {
                (self.in_group(i.a, depth + 1) && self.no_pointer(i.b, &mut HashSet::new())) || (self.in_group(i.b, depth + 1) && self.no_pointer(i.a, &mut HashSet::new()))
            }
            _ => false,
        }
    }

    /// Whether value `x` derives from no pointer: an offset, whatever its type.
    fn no_pointer(&self, x: V, seen: &mut HashSet<V>) -> bool {
        // A value met again on a cycle (a loop's parameter) is what its other sources make it.
        if !seen.insert(x) {
            return true;
        }
        let i = *self.inst(x);
        match i.op {
            O::Const | O::Lane | O::Undef => true,
            O::Arg | O::Load => i.m != M::PTR,
            O::Param => self.sources(x).is_some_and(|v| v.into_iter().all(|y| self.no_pointer(y, seen))),
            O::Lid | O::Gid | O::GroupInfo | O::Bin | O::Un | O::Cast | O::Select | O::Agree => i.uses().all(|u| u == NONE || self.no_pointer(u, seen)),
            _ => false,
        }
    }

    /// The values a block parameter is set to by the jumps to its block (`None` for a function's own parameter).
    fn sources(&self, x: V) -> Option<Vec<V>> {
        let f = self.f;
        let (b, k) = f.blocks.iter().enumerate().find_map(|(b, blk)| blk.params.iter().position(|&p| p == x).map(|k| (b, k)))?;
        let mut out = Vec::new();
        for blk in &f.blocks {
            let Some(&t) = blk.insts.last() else { continue };
            let i = f.inst(t);
            if i.op == O::Jump && i.a as usize == b {
                out.push(*f.args_of(i).get(k)?);
            }
        }
        (!out.is_empty()).then_some(out)
    }

    /// The node an instruction is printed in.
    fn node_of(&self, y: V) -> Option<usize> {
        let b = self.block_of(y);
        let at = self.f.blocks[b].insts.iter().position(|&z| z == y)?;
        (0..self.nodes.len()).filter(|&k| self.nodes[k].0 == b && self.nodes[k].1 <= at).max_by_key(|&k| self.nodes[k].1)
    }

    /// For a store of lanes in the group's memory: a load of all lanes of the same place and type, on every path to
    /// the store, with no write of memory (or barrier, or call) between them, in no loop the load is not.
    fn loaded_before(&self, me: V, st: &Inst) -> Option<V> {
        let f = self.f;
        if !self.in_group(st.a, 0) {
            return None;
        }
        let sn = self.node_of(me)?;
        let writes = |i: &Inst| matches!(i.op, O::Store | O::Copy | O::Zero | O::Atomic | O::Call | O::Bar | O::SgBar | O::Yield | O::MatrixGemm | O::MatrixSgMma);
        let at = self.form_text(st.a, st.m)?;
        // Back along the dominators: the store's node's code before it, then each dominator's whole code.
        let mut k = sn;
        let mut upto = Some(me);
        loop {
            let (b, i0) = self.nodes[k];
            let code: Vec<V> = f.blocks[b].insts[i0..].to_vec();
            let end = match upto {
                Some(y) => code.iter().position(|&z| z == y)?,
                None => code.len(),
            };
            for &y in code[..end].iter().rev() {
                let i = f.inst(y);
                if i.op == O::Load && i.m == st.m && i.shape != Shape::Uniform && self.full(i.b) && self.form_text(i.a, i.m).as_deref() == Some(at.as_str()) {
                    // No write on another path between the two: nodes ranked between them, and no loop entered.
                    let (lo, hi) = (self.rank[k], self.rank[sn]);
                    let between = (0..self.nodes.len()).filter(|&q| self.rank[q] > lo && self.rank[q] < hi);
                    for q in between.clone() {
                        let (b, i0) = self.nodes[q];
                        if f.blocks[b].insts[i0..].iter().any(|&z| writes(f.inst(z))) {
                            return None;
                        }
                    }
                    if (0..self.nodes.len()).any(|q| self.rank[q] > lo && self.rank[q] <= hi && self.header[q]) {
                        return None;
                    }
                    return Some(y);
                }
                if writes(i) {
                    return None;
                }
            }
            if self.idom[k] == k {
                return None;
            }
            k = self.idom[k];
            upto = None;
        }
    }

    /// A consecutive lanes' address's text, if one.
    fn form_text(&self, x: V, m: M) -> Option<String> {
        let forms = &self.forms;
        let Some(Ad::At { base, ix, scale }) = forms.get(&x) else { return None };
        let f = match ix {
            None => String::new(),
            Some(v) => {
                let (f, s) = self.steps.get(v)?.clone()?;
                if s * scale != u64::from(m.bytes()) {
                    return None;
                }
                f
            }
        };
        if ix.is_none() && *scale != u64::from(m.bytes()) {
            return None;
        }
        Some(format!("{base}|{f}|{scale}"))
    }

    fn block_of(&self, x: V) -> usize {
        self.f.blocks.iter().position(|b| b.insts.contains(&x)).expect("an instruction's block")
    }

    /// The values live after the first `i` instructions of block `b`.
    fn live_after(&self, b: usize, i: usize) -> Vec<V> {
        let f = self.f;
        let mut l = self.live_out[b].clone();
        for &x in f.blocks[b].insts[i..].iter().rev() {
            l[x as usize] = false;
            for u in crate::ssa::reads(f, x) {
                l[u as usize] = true;
            }
        }
        self.kept(&l)
    }

    fn live_in(&self, b: usize) -> Vec<V> {
        let mut ls = self.live_after(b, 0);
        ls.retain(|x| !self.f.blocks[b].params.contains(x));
        ls
    }

    /// The values of a live set a region keeps: those with a value (not a constant, made again where it is read).
    fn kept(&self, l: &[bool]) -> Vec<V> {
        (0..l.len() as V).filter(|&x| l[x as usize] && self.inst(x).shape != Shape::None && !self.remakeable(x, 4)).collect()
    }

    /// Whether value `x` is made again where a region reads it, not kept: a constant, the chunk's threads' ids, the
    /// group's, a kernel argument, constant or threadgroup memory's address, of such values (`depth` deep). Made
    /// again, a lane's id keeps its form (`steps`).
    fn remakeable(&self, x: V, depth: u32) -> bool {
        let i = self.inst(x);
        match i.op {
            O::Const | O::AllLanes | O::NoLanes | O::Undef | O::Global | O::Shared | O::Lane => true,
            O::Arg => matches!(self.role, Role::Kernel(_)),
            O::Lid | O::Gid | O::GroupInfo => depth > 0 && self.remakeable(i.a, depth - 1),
            _ => false,
        }
    }

    fn bytes_of(&self, x: V) -> u32 {
        let i = self.inst(x);
        match i.shape {
            Shape::Uniform => 8,
            Shape::Lanes => 16 * self.regs(i.m) * self.m.l / 4,
            _ => 16 * self.p * self.m.l / 4,
        }
    }

    /// The control flow's nodes from `start`, their successors, order, dominators, merges and loops.
    fn graph(&mut self, start: Node, _loads: &[V]) {
        let f = self.f;
        self.nodes = vec![start];
        self.at = HashMap::from([(start, 0)]);
        self.succs = vec![Vec::new()];
        let mut k = 0;
        while k < self.nodes.len() {
            let (b, i) = self.nodes[k];
            let ends = f.blocks[b].insts[i..].iter().any(|x| self.splits.contains(x));
            let mut ss = Vec::new();
            if !ends {
                for s in f.succs(b) {
                    let s = s as usize;
                    if !self.resume.is_empty() && self.resume[s] {
                        continue;
                    }
                    let nd = (s, 0);
                    let id = *self.at.entry(nd).or_insert_with(|| {
                        self.nodes.push(nd);
                        self.succs.push(Vec::new());
                        self.nodes.len() - 1
                    });
                    ss.push(id);
                }
            }
            self.succs[k] = ss;
            k += 1;
        }
        let n = self.nodes.len();
        // Reverse postorder from the start.
        let mut seen = vec![false; n];
        let mut post = Vec::new();
        let mut stack = vec![(0usize, 0usize)];
        seen[0] = true;
        while let Some(&mut (x, ref mut j)) = stack.last_mut() {
            if *j < self.succs[x].len() {
                let s = self.succs[x][*j];
                *j += 1;
                if !seen[s] {
                    seen[s] = true;
                    stack.push((s, 0));
                }
            } else {
                post.push(x);
                stack.pop();
            }
        }
        post.reverse();
        self.order = post;
        self.rank = vec![usize::MAX; n];
        for (r, &x) in self.order.iter().enumerate() {
            self.rank[x] = r;
        }
        let mut preds = vec![Vec::new(); n];
        for x in 0..n {
            for &s in &self.succs[x] {
                preds[s].push(x);
            }
        }
        // Dominators (Cooper, Harvey and Kennedy).
        let mut idom = vec![usize::MAX; n];
        idom[0] = 0;
        loop {
            let mut changed = false;
            for &x in &self.order[1..] {
                let mut d = usize::MAX;
                for &q in &preds[x] {
                    if idom[q] == usize::MAX {
                        continue;
                    }
                    d = if d == usize::MAX { q } else { self.meet(&idom, d, q) };
                }
                if idom[x] != d {
                    idom[x] = d;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        self.idom = idom;
        self.header = (0..n).map(|x| preds[x].iter().any(|&q| self.rank[q] >= self.rank[x])).collect();
        self.merge = (0..n).map(|x| preds[x].iter().filter(|&&q| self.rank[q] < self.rank[x]).count() >= 2).collect();
    }

    fn meet(&self, idom: &[usize], mut a: usize, mut b: usize) -> usize {
        while a != b {
            while self.rank[a] > self.rank[b] {
                a = idom[a];
            }
            while self.rank[b] > self.rank[a] {
                b = idom[b];
            }
        }
        a
    }

    fn entry_node(&self) -> usize {
        0
    }

    /// Every value the nodes define, declared at the function's top.
    fn declare(&mut self) -> R<()> {
        self.declare_with(&[])
    }

    /// Every value the nodes define or read, and `more` (a region's loads), declared at the function's top.
    fn declare_with(&mut self, more: &[V]) -> R<()> {
        let f = self.f;
        let mut done = HashSet::new();
        let mut decls = Vec::new();
        for &x in more {
            if done.insert(x)
                && !self.fold.contains(&x)
                && self.named(x).is_none()
                && let Some(ty) = self.vty(x)?
            {
                decls.push(format!("let mut {}: {ty};", self.n(x)));
            }
        }
        for &(b, i) in &self.nodes.clone() {
            // A successor's parameters too: a block that starts another region is no node of this one, its
            // parameters set at the jump and kept.
            let succ: Vec<V> = f.succs(b).into_iter().flat_map(|s| f.blocks[s as usize].params.iter().copied()).collect();
            for &x in f.blocks[b].params.iter().chain(f.blocks[b].insts[i..].iter()).chain(succ.iter()) {
                if done.insert(x)
                    && !self.fold.contains(&x)
                    && self.named(x).is_none()
                    && let Some(ty) = self.vty(x)?
                {
                    decls.push(format!("let mut {}: {ty};", self.n(x)));
                }
            }
        }
        // The values a region reads that it does not make (a region's start's loads; a function's arguments are
        // its own instructions).
        if let Role::Kernel(_) = self.role {
            let used: Vec<V> = self.nodes.iter().flat_map(|&(b, i)| f.blocks[b].insts[i..].iter().flat_map(|&x| crate::ssa::reads(f, x))).collect();
            for x in used {
                if done.insert(x)
                    && !self.fold.contains(&x)
                    && self.named(x).is_none()
                    && let Some(ty) = self.vty(x)?
                {
                    decls.push(format!("let mut {}: {ty};", self.n(x)));
                }
            }
        }
        for d in decls {
            self.line(d);
        }
        Ok(())
    }

    // Control flow (Ramsey's): a node, its dominated merges after it in blocks of their own.

    fn tree(&mut self, x: usize) -> R<()> {
        let mut kids: Vec<usize> = (0..self.nodes.len()).filter(|&y| y != x && self.idom[y] == x && self.merge[y] && self.rank[y] != usize::MAX).collect();
        kids.sort_by_key(|&y| self.rank[y]);
        if self.header[x] {
            self.line(format!("'l{x}: loop {{"));
            self.ind += 1;
            self.within(x, &kids)?;
            self.ind -= 1;
            self.line("}");
        } else {
            self.within(x, &kids)?;
        }
        Ok(())
    }

    fn within(&mut self, x: usize, merges: &[usize]) -> R<()> {
        match merges.split_last() {
            None => self.code(x),
            Some((&y, rest)) => {
                self.line(format!("'b{y}: {{"));
                self.ind += 1;
                self.within(x, rest)?;
                self.ind -= 1;
                self.line("}");
                self.tree(y)
            }
        }
    }

    /// A branch from node `x` to block `to` with arguments `args`.
    fn branch(&mut self, x: usize, to: usize, args: &[V]) -> R<()> {
        let f = self.f;
        let params = &f.blocks[to].params;
        let mut lhs = Vec::new();
        let mut rhs = Vec::new();
        for (&a, &p) in args.iter().zip(params) {
            let pi = self.inst(p);
            let val = match pi.shape {
                Shape::Uniform => self.n(a),
                Shape::Lanes => self.lanes(a, pi.m),
                Shape::Mask => self.mask(a),
                Shape::None => continue,
            };
            lhs.push(self.n(p));
            rhs.push(val);
        }
        let assign = |s: &mut Self| match lhs.len() {
            0 => {}
            1 => s.line(format!("{} = {};", lhs[0], rhs[0])),
            _ => s.line(format!("({}) = ({});", lhs.join(", "), rhs.join(", "))),
        };
        if !self.resume.is_empty() && self.resume[to] {
            // A block that starts a region: its values and its parameters kept, the region the chunk runs next.
            assign(self);
            let mut keep = self.live_in(to);
            keep.extend(params.iter().copied());
            self.save(&keep)?;
            let k = self.reg_ids[&Lab::Join(to)];
            self.line(format!("return {k};"));
            return Ok(());
        }
        assign(self);
        let y = self.at[&(to, 0)];
        if self.rank[y] <= self.rank[x] {
            self.line(format!("continue 'l{y};"));
        } else if self.merge[y] {
            self.line(format!("break 'b{y};"));
        } else {
            self.tree(y)?;
        }
        Ok(())
    }

    fn save(&mut self, xs: &[V]) -> R<()> {
        let v = self.version();
        for x in xs.iter().copied().filter(|&x| self.named(x).is_none()).collect::<Vec<_>>() {
            let n = self.bytes_of(x);
            let s = self.m.slot(v, x, n);
            let ty = self.vty(x)?.unwrap_or_default();
            self.line(format!("(st.add({s}) as *mut {ty}).write_unaligned({});", self.n(x)));
        }
        Ok(())
    }

    /// Node `x`'s instructions and its terminator.
    fn code(&mut self, x: usize) -> R<()> {
        let f = self.f;
        let (b, i0) = self.nodes[x];
        for &y in &f.blocks[b].insts[i0..] {
            let i = *self.inst(y);
            if self.splits.contains(&y) {
                // A barrier: the region's end; the values live past it kept.
                let at = f.blocks[b].insts.iter().position(|&z| z == y).expect("its place") + 1;
                let keep = self.live_after(b, at);
                self.save(&keep)?;
                let k = self.reg_ids.iter().find(|(l, _)| matches!(l, Lab::Split(z, _) if *z == y)).map(|(_, &k)| k).expect("its region");
                self.line(format!("return {k};"));
                return Ok(());
            }
            match i.op {
                O::Jump => {
                    let args: Vec<V> = f.args_of(&i).to_vec();
                    return self.branch(x, i.a as usize, &args);
                }
                O::Br => {
                    let c = self.cond(i.a);
                    self.line(format!("if {c} {{"));
                    self.ind += 1;
                    // Its side where a lane of the mask it tests runs.
                    let ci = *self.inst(i.a);
                    let known = matches!(ci.op, O::Any | O::AnyGroup);
                    if known {
                        self.on.push(ci.a);
                    }
                    self.branch(x, i.b as usize, &[])?;
                    if known {
                        self.on.pop();
                    }
                    self.ind -= 1;
                    self.line("} else {");
                    self.ind += 1;
                    self.branch(x, i.c as usize, &[])?;
                    self.ind -= 1;
                    self.line("}");
                    return Ok(());
                }
                O::Switch => {
                    let t = Self::uty(self.inst(i.a).m)?;
                    self.line(format!("match {} {{", self.n(i.a)));
                    self.ind += 1;
                    for (val, to) in f.labels(&i).collect::<Vec<_>>() {
                        let lit = crate::ops::norm(self.inst(i.a).m, val);
                        let lit = if self.inst(i.a).m.signed() { format!("{}", lit as i64) } else { format!("{lit}") };
                        self.line(format!("{lit}{t} => {{"));
                        self.ind += 1;
                        self.branch(x, to as usize, &[])?;
                        self.ind -= 1;
                        self.line("}");
                    }
                    self.line("_ => {");
                    self.ind += 1;
                    self.branch(x, f.default_of(&i) as usize, &[])?;
                    self.ind -= 1;
                    self.line("}");
                    self.ind -= 1;
                    self.line("}");
                    return Ok(());
                }
                O::Ret => {
                    match self.role {
                        Role::Kernel(_) if self.regioned => self.line(format!("return {END};")),
                        Role::Kernel(_) => self.line("return;"),
                        Role::Callee(_) => {
                            let v = match self.f.ret.1 {
                                Shape::Uniform if i.a != NONE => self.n(i.a),
                                Shape::Lanes if i.a != NONE => self.lanes(i.a, self.f.ret.0),
                                Shape::Lanes => self.zero(self.f.ret.0),
                                _ => String::new(),
                            };
                            self.line(format!("return {v};"));
                        }
                    }
                    return Ok(());
                }
                O::Halt => {
                    self.line(if self.regioned { format!("return {END};") } else { "return;".into() });
                    return Ok(());
                }
                _ => self.one(y, &i)?,
            }
        }
        err("a block with no terminator")
    }

    /// A uniform branch's condition.
    fn cond(&self, c: V) -> String {
        let i = self.inst(c);
        match i.m {
            M::B => self.n(c),
            M::F32 | M::F64 => format!("({} != 0.0)", self.n(c)),
            _ => format!("({} != 0)", self.n(c)),
        }
    }

    /// The kernel's argument `j`, of type `m`: an aggregate's address, else its value.
    fn argv(&self, j: u32, m: M) -> R<String> {
        let (_, pm) = self.m.params[j as usize];
        Ok(if pm.is_agg() {
            format!("(*cx.argv.add({j}) as u64)")
        } else if m == M::PTR && self.m.t == Target::Wasm {
            // On wasm32 pointers are 32-bit; reading `usize` zero-extends both 4-byte `*const u8` slots
            // and little-endian 8-byte `u64` device addresses without reading past a 4-byte stack slot.
            format!("((*cx.argv.add({j}) as *const usize).read_unaligned() as u64)")
        } else {
            format!("(*cx.argv.add({j}) as *const {}).read_unaligned()", Self::uty(m)?)
        })
    }

    fn def(&mut self, x: V, e: impl AsRef<str>) {
        if self.fold.contains(&x) && !self.unfold.borrow().contains(&x) {
            self.folded.borrow_mut().insert(x, (e.as_ref().to_string(), 0));
            return;
        }
        self.line(format!("v{x} = {};", e.as_ref()));
    }

    // Instructions.

    fn one(&mut self, x: V, i: &Inst) -> R<()> {
        let m = i.m;
        let p = self.p;
        match i.op {
            // Named at each use (`named`).
            O::Const => {}
            O::Arg => match self.role {
                Role::Callee(_) => {}
                Role::Kernel(_) => {
                    let e = self.argv(i.a, m)?;
                    self.def(x, e);
                }
            },
            O::Entry => match self.role {
                Role::Kernel(1) => self.def(x, format!("R([vdupq_n_u32(u32::MAX); {p}])")),
                _ => self.def(x, "k"),
            },
            O::AllLanes => self.def(x, format!("R([vdupq_n_u32(u32::MAX); {p}])")),
            O::NoLanes => self.def(x, format!("R([vdupq_n_u32(0); {p}])")),
            O::Undef => {
                let e = match i.shape {
                    Shape::Uniform => match m {
                        M::B => "false".into(),
                        M::F32 => "0.0f32".into(),
                        M::F64 => "0.0f64".into(),
                        _ => format!("0{}", Self::uty(m)?),
                    },
                    Shape::Lanes => self.zero(m),
                    Shape::Mask => format!("R([vdupq_n_u32(0); {p}])"),
                    Shape::None => return Ok(()),
                };
                self.def(x, e);
            }
            O::Param => {}
            O::Bin => self.bin(x, i)?,
            O::Un => self.un(x, i)?,
            O::Cast => self.cast(x, i)?,
            O::Select => {
                if i.shape == Shape::Uniform {
                    let c = if self.inst(i.a).shape == Shape::Uniform { self.cond(i.a) } else { format!("any(&{})", self.mask(i.a)) };
                    self.def(x, format!("if {c} {{ {} }} else {{ {} }}", self.n(i.b), self.n(i.c)));
                } else {
                    let k = self.mask(i.a);
                    let (a, b) = (self.lanes(i.b, m), self.lanes(i.c, m));
                    let e = if Self::wide(m) { format!("bsl_w({k}, {a}, {b})") } else { format!("bsl_r({k}, {a}, {b})") };
                    self.def(x, e);
                }
            }
            O::First => {
                let sel = *self.inst(i.a);
                if self.inst(i.a).shape == Shape::Uniform {
                    self.def(x, self.n(i.a));
                } else if sel.op == O::Select && sel.a == i.b && self.inst(sel.b).shape == Shape::Uniform && self.inst(sel.b).m == m {
                    // The first lane of mask `k`'s of a select by `k`: its first side's.
                    self.def(x, self.n(sel.b));
                } else if let Some(at) = self.one_lane_of_frame(i.a, i.b) {
                    // The first lane's of a frame variable's lanes: its one load, not the lanes'.
                    let e = match m {
                        M::B => format!("((({at}) as *const u8).read_unaligned() != 0)"),
                        _ => format!("(({at}) as *const {}).read_unaligned()", Self::uty(m)?),
                    };
                    self.def(x, e);
                } else {
                    let k = self.mask(i.b);
                    let a = self.n(i.a);
                    let w1 = self.w - 1;
                    let e = if Self::wide(m) { format!("l64({a})[first(&{k}) & {w1}]") } else { format!("words{p}({a})[first(&{k}) & {w1}]") };
                    self.def(x, self.of_bits(m, &e)?);
                }
            }
            O::MaskOf => {
                let a = self.inst(i.a);
                let e = match a.shape {
                    Shape::Uniform => self.mask(i.a),
                    _ if a.m == M::B => self.n(i.a),
                    _ if Self::wide(a.m) => format!("ne64({}, {})", self.n(i.a), self.zero(a.m)),
                    _ => format!("cne_r({}, {})", self.n(i.a), self.zero(a.m)),
                };
                self.def(x, e);
            }
            O::MAnd | O::MOr | O::MAndNot => {
                let (a, b) = (self.mask(i.a), self.mask(i.b));
                let e = match i.op {
                    O::MAnd if self.full(i.a) => b,
                    O::MAnd if self.full(i.b) => a,
                    O::MAnd => format!("and_r({a}, {b})"),
                    O::MOr => format!("orr_r({a}, {b})"),
                    _ => format!("bic_r({a}, {b})"),
                };
                self.def(x, e);
            }
            O::Any | O::AnyGroup => {
                if self.full(i.a) {
                    self.def(x, "true");
                } else {
                    self.def(x, format!("any(&{})", self.mask(i.a)));
                }
            }
            O::Bits => self.def(x, format!("bits(&{}) as {}", self.mask(i.a), Self::uty(m)?)),
            O::Global => self.def(x, format!("(DATA.0.as_ptr() as u64).wrapping_add({})", i.a)),
            O::Shared => self.def(x, format!("(cx.tg as u64).wrapping_add({})", i.a)),
            O::FrameAddr if i.shape == Shape::Uniform => {
                // A variable one for the lanes (`Fb::ones`): the chunk's first lane's place.
                self.def(x, format!("(fp as u64).wrapping_add({})", self.fr(i.a)));
            }
            O::FrameAddr => {
                // Each lane's address: the chunk's lanes `j` at `j` strides (its loads and stores read the form).
                self.def(x, format!("fla((fp as u64).wrapping_add({}), {})", self.fr(i.a), i.b));
            }
            O::Load => self.load(x, i)?,
            O::Store => self.store(x, i)?,
            O::Copy | O::Zero => self.copy(i)?,
            O::Lid | O::Gid => {
                let gid = |d: &str| if i.op == O::Gid { format!(".wrapping_add(cx.l.group[{d}].wrapping_mul(cx.l.block[{d}]))") } else { String::new() };
                if i.shape == Shape::Uniform {
                    let d = self.n(i.a);
                    let e = format!("(if ({d} as usize) == 0 {{ cx.lid0 }} else {{ 0u32 }}){}", if i.op == O::Gid { format!(".wrapping_add(if ({d} as usize) < 3 {{ cx.l.group[{d} as usize].wrapping_mul(cx.l.block[{d} as usize]) }} else {{ 0 }})") } else { String::new() });
                    self.def(x, format!("({e}) as {}", Self::uty(m)?));
                } else if self.konst(i.a) == Some(0) {
                    let e = format!("iota(cx.lid0{})", gid("0"));
                    self.def(x, if Self::wide(m) { format!("cat_w({e}, {})", self.zero(M::U32)) } else { e });
                } else {
                    let d = self.u64_of(i.a);
                    let e = format!("(if {d} == 0 {{ iota(cx.lid0) }} else {{ {} }})", self.zero(M::U32));
                    let e = if i.op == O::Gid { format!("add_r({e}, splat(if {d} < 3 {{ cx.l.group[{d} as usize].wrapping_mul(cx.l.block[{d} as usize]) }} else {{ 0 }}))") } else { e };
                    self.def(x, if Self::wide(m) { format!("cat_w({e}, {})", self.zero(M::U32)) } else { e });
                }
            }
            O::Lane => self.def(x, "iota(cx.lid0 % 32)"),
            O::GroupInfo => {
                let bi = Builtin::of(u32::from(i.sub));
                let d = format!("({} as usize)", self.n(i.a));
                let e = match bi {
                    Builtin::LocalSize => format!("(if {d} < 3 {{ cx.l.block[{d}] }} else {{ 1 }})"),
                    Builtin::GroupId => format!("(if {d} < 3 {{ cx.l.group[{d}] }} else {{ 0 }})"),
                    Builtin::NumGroups => format!("(if {d} < 3 {{ cx.l.groups[{d}] }} else {{ 1 }})"),
                    _ => format!("(if {d} < 3 {{ cx.l.groups[{d}].wrapping_mul(cx.l.block[{d}]) }} else {{ 1 }})"),
                };
                self.def(x, format!("{e} as {}", Self::uty(m)?));
            }
            O::LaneOp => self.laneop(x, i)?,
            O::Shuffle => self.shuffle(x, i)?,
            O::Reduce => self.reduce(x, i)?,
            O::Atomic => self.atomic(x, i)?,
            O::Agree => {
                if m != M::VOID {
                    self.def(x, self.n(i.c));
                }
            }
            O::Bar | O::SgBar => {}
            O::Yield => return err("a poll"),
            O::Clock => return err("the device's clock"),
            O::Prefetch => {
                if self.inst(i.a).shape == Shape::Uniform {
                    let p = self.n(i.a);
                    self.line(format!("prefetch_u(({p}) as *const u8);"));
                } else {
                    let a = self.lanes(i.a, M::PTR);
                    let k = self.mask(i.b);
                    self.line(format!("prefetch_w({a}, {k});"));
                }
            }
            O::LanesAllEqual => {
                if self.inst(i.a).shape == Shape::Uniform {
                    self.def(x, "true");
                } else {
                    let v = self.lanes(i.a, M::U32);
                    let k = self.mask(i.b);
                    self.def(x, format!("all_eq_r(&{v}, &{k})"));
                }
            }
            O::MatrixGemm => {
                let kind = self.n(i.a);
                let k = self.mask(i.c);
                if self.inst(i.b).shape == Shape::Uniform {
                    let d = self.u64_of(i.b);
                    let call = format!("rerail_ukl_lanes::matrix::cpu_gemm_tile({kind} as u32, {d} as usize as *const rerail_ukl_lanes::matrix::UklGemmDesc);");
                    self.line(if self.some(i.c) { call } else { format!("if any(&{k}) {{ {call} }}") });
                } else {
                    let ds = self.addrs(i.b);
                    self.line(format!("{{ let _ds = {ds}; let mut _m = bits(&{k}); while _m != 0 {{ let _l = _m.trailing_zeros() as usize; _m &= _m - 1; rerail_ukl_lanes::matrix::cpu_gemm_tile({kind} as u32, _ds[_l] as usize as *const rerail_ukl_lanes::matrix::UklGemmDesc); }} }}"));
                }
            }
            O::MatrixSgMma => {
                let cp = self.addrs(i.a);
                let ap = self.addrs(i.b);
                let bp = self.addrs(i.c);
                let kind = i.sub;
                let w = self.w;
                self.line(format!("{{ let _cp = {cp}; let _ap = {ap}; let _bp = {bp}; rerail_ukl_lanes::matrix::cpu_sg_mma({kind}, {w}, _cp.as_ptr(), _ap.as_ptr(), _bp.as_ptr()); }}"));
            }
            O::Call => {
                let callee = &self.m.ssa.funcs[i.a as usize];
                let region = self.f.extra[(i.b + i.c) as usize];
                let split = self.m.t == Target::Neon;
                let mut args = vec!["cx".to_string(), format!("fp.wrapping_add({})", u64::from(region) * u64::from(SG))];
                // A callee's mask and lanes, on NEON each register an argument (`function`): an expression's value first
                // bound, in the arguments' order.
                let mut binds = Vec::new();
                let mut lanes = |args: &mut Vec<String>, e: String, n: u32| {
                    if !split {
                        return args.push(e);
                    }
                    let e = if e.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') {
                        e
                    } else {
                        binds.push(format!("let c{}: R<{n}> = {e};", binds.len()));
                        format!("c{}", binds.len() - 1)
                    };
                    args.extend((0..n).map(|r| format!("{e}[{r}]")));
                };
                lanes(&mut args, self.mask(i.d), self.p);
                for (j, &v) in self.f.args_of(i).to_vec().iter().enumerate() {
                    let (am, sh) = callee.args[j];
                    if self.m.kargs.contains_key(&(i.a as usize, j as u32)) {
                        continue;
                    }
                    match sh {
                        Shape::Uniform => args.push(self.n(v)),
                        _ => lanes(&mut args, self.lanes(v, am), self.regs(am)),
                    }
                }
                let call = format!("b{}_{}({})", i.a, self.m.ssa.funcs[i.a as usize].name, args.join(", "));
                let call = if binds.is_empty() { call } else { format!("{{ {} {call} }}", binds.join(" ")) };
                if i.shape == Shape::None || m == M::VOID || callee.ret.1 == Shape::None {
                    self.line(format!("{call};"));
                } else if callee.ret.1 == Shape::Uniform && i.shape == Shape::Lanes {
                    // A callee whose result its simplification made uniform after the call was built in lanes.
                    self.def(x, format!("{{ let r = {call}; {} }}", Self::splat_of("r", callee.ret.0, m)));
                } else {
                    self.def(x, call);
                }
            }
            O::Jump | O::Br | O::Switch | O::Ret | O::Halt => unreachable!("a terminator"),
        }
        Ok(())
    }

    /// Where the first lane of mask `k` reads, if `x` is a load of a frame variable's lanes (a lane's place always
    /// readable, so no lane of `k` reads lane 0's).
    fn one_lane_of_frame(&mut self, x: V, k: V) -> Option<String> {
        let i = *self.inst(x);
        if i.op != O::Load || i.shape != Shape::Lanes || i.m.is_agg() {
            return None;
        }
        match self.form(i.a) {
            Ad::At { base, ix: None, scale } if base.starts_with("(fp") || base.starts_with("(fa") => {
                Some(format!("{base}.wrapping_add(first(&{}) as u64 * {scale})", self.mask(k)))
            }
            _ => None,
        }
    }

    /// A scalar of `m` from a lane's bits (`u32` or `u64` text `e`).
    fn of_bits(&self, m: M, e: &str) -> R<String> {
        Ok(match m {
            M::B => format!("({e} != 0)"),
            M::F32 => format!("f32::from_bits({e} as u32)"),
            M::F64 => format!("f64::from_bits({e} as u64)"),
            _ => format!("({e} as {})", Self::uty(m)?),
        })
    }

    /// A scalar of `m`'s lane bits (`u32`, or `u64` where wide).
    fn to_bits(&self, m: M, e: &str) -> String {
        match m {
            M::B => format!("(if {e} {{ u32::MAX }} else {{ 0 }})"),
            M::F32 => format!("{e}.to_bits()"),
            M::F64 => format!("{e}.to_bits()"),
            _ if Self::wide(m) => format!("({e} as u64)"),
            M::I8 | M::I16 => format!("({e} as i32 as u32)"),
            _ => format!("({e} as u32)"),
        }
    }

    /// Lanes of `m` normalized: a narrower integer extended as its type is.
    fn norm(&self, m: M, e: String) -> String {
        let p = self.p;
        match m {
            M::U8 => format!("and_r({e}, splat(0xff))"),
            M::U16 => format!("and_r({e}, splat(0xffff))"),
            M::I8 => map_r_expr(p, &format!("vreinterpretq_u32_s32(vshrq_n_s32::<24>(vreinterpretq_s32_u32(vshlq_n_u32::<24>({e}.0[r]))))")),
            M::I16 => map_r_expr(p, &format!("vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>({e}.0[r]))))")),
            _ => e,
        }
    }

    /// Each lane's scalar operation: `f` of the lanes' scalars (`x0`, `x1`, `x2`, of their types), a scalar of `rm`.
    fn per_lane(&self, ops: &[(V, M)], rm: M, f: &str) -> R<String> {
        let (p, w) = (self.p, self.w);
        let mut lets = String::new();
        let mut args = Vec::new();
        for (k, &(v, om)) in ops.iter().enumerate() {
            let l = self.lanes(v, om);
            if Self::wide(om) {
                let _ = write!(lets, "let w{k} = l64({l}); ");
                args.push((k, self.of_bits(om, &format!("w{k}[j]"))?));
            } else {
                let _ = write!(lets, "let w{k} = words{p}({l}); ");
                args.push((k, self.of_bits(om, &format!("w{k}[j]"))?));
            }
        }
        let mut body = f.to_string();
        for (k, a) in &args {
            body = body.replace(&format!("x{k}"), &format!("({a})"));
        }
        let bits = self.to_bits(rm, &format!("({body})"));
        Ok(if Self::wide(rm) {
            format!("{{ {lets}r64({}) }}", map_arr_expr("u64", w, &bits))
        } else {
            format!("{{ {lets}regs{p}({}) }}", map_arr_expr("u32", w, &bits))
        })
    }

    /// Masked per-lane evaluation for expensive operations (e.g. 64-bit/32-bit integer division):
    /// only evaluates lanes active in `mask`, leaving inactive lanes zeroed (skipping dead divisions
    /// on sparse predicated histograms).
    fn per_lane_masked(&self, ops: &[(V, M)], rm: M, f: &str, mask: V) -> R<String> {
        let (p, w) = (self.p, self.w);
        let mut lets = String::new();
        let mut args = Vec::new();
        for (k, &(v, om)) in ops.iter().enumerate() {
            let l = self.lanes(v, om);
            if Self::wide(om) {
                let _ = write!(lets, "let w{k} = l64({l}); ");
                args.push((k, self.of_bits(om, &format!("w{k}[j]"))?));
            } else {
                let _ = write!(lets, "let w{k} = words{p}({l}); ");
                args.push((k, self.of_bits(om, &format!("w{k}[j]"))?));
            }
        }
        let mut body = f.to_string();
        for (k, a) in &args {
            body = body.replace(&format!("x{k}"), &format!("({a})"));
        }
        let bits = self.to_bits(rm, &format!("({body})"));
        let km = self.mask(mask);
        let ty = if Self::wide(rm) { "u64" } else { "u32" };
        let wrap = if Self::wide(rm) { "r64(_o)".to_string() } else { format!("regs{p}(_o)") };
        Ok(format!("{{ {lets}let mut _o = [0{ty}; {w}]; let mut _m = bits(&{km}); while _m != 0 {{ let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = {bits}; }} {wrap} }}"))
    }

    fn bin(&mut self, x: V, i: &Inst) -> R<()> {
        let op = Op::of(u32::from(i.sub));
        let om = M(i.d);
        if i.shape == Shape::Uniform {
            let (a, b) = (self.n(i.a), self.n(i.b));
            let int = !om.float() && om != M::B;
            let e = match op {
                Op::Add if int => format!("{a}.wrapping_add({b})"),
                Op::Sub if int => format!("{a}.wrapping_sub({b})"),
                Op::Mul if int => format!("{a}.wrapping_mul({b})"),
                Op::Div if int => format!("{a}.checked_div({b}).unwrap_or(0)"),
                Op::Rem if int => format!("{a}.checked_rem({b}).unwrap_or(0)"),
                Op::Shl if int => format!("{a}.wrapping_shl({b} as u32)"),
                Op::Shr if int => format!("{a}.wrapping_shr({b} as u32)"),
                Op::Add => format!("({a} + {b})"),
                Op::Sub => format!("({a} - {b})"),
                Op::Mul => format!("({a} * {b})"),
                Op::Div => format!("({a} / {b})"),
                Op::Rem => format!("({a} % {b})"),
                Op::And => format!("({a} & {b})"),
                Op::Or => format!("({a} | {b})"),
                Op::Xor => format!("({a} ^ {b})"),
                Op::Eq => format!("({a} == {b})"),
                Op::Ne => format!("({a} != {b})"),
                Op::Lt => format!("({a} < {b})"),
                Op::Le => format!("({a} <= {b})"),
                Op::Gt => format!("({a} > {b})"),
                Op::Ge => format!("({a} >= {b})"),
                _ => return err(format!("a binary {op:?}")),
            };
            self.def(x, e);
            return Ok(());
        }
        let p = self.p;
        let w64 = Self::wide(om);
        let (a, b) = (self.lanes(i.a, om), self.lanes(i.b, om));
        let s32 = |f: &str| map_r_expr(p, &format!("{f}(vreinterpretq_s32_u32({a}.0[r]), vreinterpretq_s32_u32({b}.0[r]))"));
        let signed = om.signed() && !om.float();
        if om.float() {
            // P9: Native SIMD f32 arithmetic and comparisons directly on vector registers (no words/regs transmute loop).
            if om == M::F32
                && let Some(vf) = match op {
                    Op::Add => Some("vfaddq_f32_bits"),
                    Op::Sub => Some("vfsubq_f32_bits"),
                    Op::Mul => Some("vfmulq_f32_bits"),
                    Op::Div => Some("vfdivq_f32_bits"),
                    Op::Eq => Some("vfcmpeqq_f32_bits"),
                    Op::Ne => Some("vfcmpneq_f32_bits"),
                    Op::Lt => Some("vfcmpltq_f32_bits"),
                    Op::Le => Some("vfcmpleq_f32_bits"),
                    Op::Gt => Some("vfcmpgtq_f32_bits"),
                    Op::Ge => Some("vfcmpgeq_f32_bits"),
                    _ => None,
                }
            {
                self.def(x, map_r_expr(p, &format!("{vf}({a}.0[r], {b}.0[r])")));
                return Ok(());
            }
            let f = match op {
                Op::Add => "x0 + x1",
                Op::Sub => "x0 - x1",
                Op::Mul => "x0 * x1",
                Op::Div => "x0 / x1",
                Op::Rem => "x0 % x1",
                Op::Eq => "x0 == x1",
                Op::Ne => "x0 != x1",
                Op::Lt => "x0 < x1",
                Op::Le => "x0 <= x1",
                Op::Gt => "x0 > x1",
                Op::Ge => "x0 >= x1",
                _ => return err(format!("{op:?} of floats")),
            };
            let e = self.per_lane(&[(i.a, om), (i.b, om)], i.m, f)?;
            self.def(x, e);
            return Ok(());
        }
        let e = match (op, w64) {
            (Op::And, _) => format!("and_r({a}, {b})"),
            (Op::Or, _) => format!("orr_r({a}, {b})"),
            (Op::Xor, _) => format!("eor_r({a}, {b})"),
            (Op::Add, false) => self.norm(om, format!("add_r({a}, {b})")),
            (Op::Sub, false) => self.norm(om, format!("sub_r({a}, {b})")),
            (Op::Mul, false) => self.norm(om, format!("mul_r({a}, {b})")),
            (Op::Add, true) => format!("add64({a}, {b})"),
            (Op::Sub, true) => format!("sub64({a}, {b})"),
            (Op::Mul, true) => format!("mul64({a}, {b})"),
            (Op::Shl | Op::Shr, false) => {
                let right = op == Op::Shr;
                let mask = om.bits().max(8) - 1;
                let e = if self.m.t == Target::Scalar && p == 1 {
                    let sh = if self.inst(i.b).shape == Shape::Uniform {
                        format!("(({} as u32) & {mask})", self.n(i.b))
                    } else {
                        format!("({b}.0[0] & {mask})")
                    };
                    if right && signed {
                        format!("R([({a}.0[0] as i32).wrapping_shr({sh}) as u32])")
                    } else if right {
                        format!("R([({a}.0[0]).wrapping_shr({sh})])")
                    } else {
                        format!("R([({a}.0[0]).wrapping_shl({sh})])")
                    }
                } else {
                    let c = if self.inst(i.b).shape == Shape::Uniform {
                        let n = format!("((({} as u32) % {}) as i32)", self.n(i.b), om.bits().max(8));
                        format!("vdupq_n_s32({}{n})", if right { "-" } else { "" })
                    } else {
                        let n = format!("vreinterpretq_s32_u32(vandq_u32({b}.0[r], vdupq_n_u32({mask})))");
                        if right { format!("vnegq_s32({n})") } else { n }
                    };
                    if right && signed {
                        map_r_expr(p, &format!("vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32({a}.0[r]), {c}))"))
                    } else {
                        map_r_expr(p, &format!("vshlq_u32({a}.0[r], {c})"))
                    }
                };
                if right { e } else { self.norm(om, e) }
            }
            (Op::Shl | Op::Shr, true) => {
                let f = match (op, signed) {
                    (Op::Shl, _) => "shl",
                    (_, true) => "sar",
                    _ => "shr",
                };
                if self.inst(i.b).shape == Shape::Uniform {
                    format!("{f}64({a}, ({} as u32) % 64)", self.n(i.b))
                } else {
                    let bm = self.inst(i.b).m;
                    let c = if Self::wide(bm) { format!("lo::<{p}, {}>({b})", 2 * p) } else { b.clone() };
                    format!("{f}v64({a}, and_r({c}, splat(63)))")
                }
            }
            (Op::Eq, false) => format!("ceq_r({a}, {b})"),
            (Op::Ne, false) => format!("cne_r({a}, {b})"),
            (Op::Lt, false) if signed => s32("vcltq_s32"),
            (Op::Le, false) if signed => s32("vcleq_s32"),
            (Op::Gt, false) if signed => s32("vcgtq_s32"),
            (Op::Ge, false) if signed => s32("vcgeq_s32"),
            (Op::Lt, false) => format!("clt_r({a}, {b})"),
            (Op::Le, false) => format!("cle_r({a}, {b})"),
            (Op::Gt, false) => format!("cgt_r({a}, {b})"),
            (Op::Ge, false) => format!("cge_r({a}, {b})"),
            (Op::Eq, true) => format!("eq64({a}, {b})"),
            (Op::Ne, true) => format!("ne64({a}, {b})"),
            (Op::Lt, true) => format!("lt64{}({a}, {b})", if signed { "s" } else { "" }),
            (Op::Gt, true) => format!("lt64{}({b}, {a})", if signed { "s" } else { "" }),
            (Op::Ge, true) => format!("ge64{}({a}, {b})", if signed { "s" } else { "" }),
            (Op::Le, true) => format!("ge64{}({b}, {a})", if signed { "s" } else { "" }),
            (Op::Div | Op::Rem, _) if !signed && self.konst(i.b).is_some_and(|c| c.is_power_of_two()) => {
                // By a power of two: a shift, or the low bits.
                let c = self.konst(i.b).unwrap_or(1);
                let n = c.trailing_zeros();
                match (op, w64) {
                    (Op::Div, false) => map_r_expr(p, &format!("vshlq_u32({a}.0[r], vdupq_n_s32(-{n}))")),
                    (Op::Div, true) => format!("shr64({a}, {n})"),
                    (_, false) => format!("and_r({a}, splat({}))", c - 1),
                    (_, true) => format!("and_r({a}, splat64({}))", c - 1),
                }
            }
            (Op::Div | Op::Rem, _) if self.konst(i.b).is_some_and(|c| c != 0 && !(signed && crate::ops::norm(om, c) as i64 == -1)) => {
                // By a constant no lane fails on: each lane's, the compiler's division by a constant.
                let f = if op == Op::Div { "x0 / x1" } else { "x0 % x1" };
                self.per_lane(&[(i.a, om), (i.b, om)], om, f)?
            }
            (Op::Div | Op::Rem, _) => {
                // Each running lane's (`mask` the SSA's), else 0.
                let f = if op == Op::Div { "x0.checked_div(x1).unwrap_or(0)" } else { "x0.checked_rem(x1).unwrap_or(0)" };
                if i.c != NONE && !self.full(i.c) {
                    self.per_lane_masked(&[(i.a, om), (i.b, om)], om, f, i.c)?
                } else {
                    self.per_lane(&[(i.a, om), (i.b, om)], om, f)?
                }
            }
            _ => return err(format!("{op:?} of lanes")),
        };
        self.def(x, e);
        Ok(())
    }

    fn un(&mut self, x: V, i: &Inst) -> R<()> {
        let op = Op::of(u32::from(i.sub));
        let om = M(i.d);
        if i.shape == Shape::Uniform {
            let a = self.n(i.a);
            let e = match (op, om) {
                (Op::Neg, m) if m.float() => format!("(-{a})"),
                (Op::Neg, _) => format!("{a}.wrapping_neg()"),
                (Op::Not, M::B) => format!("(!{a})"),
                (Op::Not, _) => format!("(!{a})"),
                (Op::LNot, M::B) => format!("(!{a})"),
                (Op::LNot, m) if m.float() => format!("({a} == 0.0)"),
                (Op::LNot, _) => format!("({a} == 0)"),
                _ => return err(format!("a unary {op:?}")),
            };
            self.def(x, e);
            return Ok(());
        }
        let a = self.lanes(i.a, om);
        let w64 = Self::wide(om);
        let e = match op {
            _ if om == M::F32 => match op {
                Op::Neg => format!("eor_r({a}, splat(0x8000_0000u32))"),
                Op::LNot => map_r_expr(self.p, &format!("vfcmpeqq_f32_bits({a}.0[r], Z)")),
                _ => return err("a float's not"),
            },
            _ if om.float() => {
                let f = match op {
                    Op::Neg => "-x0",
                    Op::LNot => "x0 == 0.0",
                    _ => return err("a float's not"),
                };
                self.per_lane(&[(i.a, om)], i.m, f)?
            }
            Op::Neg if w64 => format!("sub64({}, {a})", self.zero(om)),
            Op::Neg => self.norm(om, format!("sub_r({}, {a})", self.zero(om))),
            Op::Not if om == M::B => format!("mvn_r({a})"),
            Op::Not => self.norm(om, format!("mvn_r({a})")),
            Op::LNot if w64 => format!("eq64({a}, {})", self.zero(om)),
            Op::LNot => format!("ceq_r({a}, {})", self.zero(om)),
            _ => return err(format!("{op:?} of lanes")),
        };
        self.def(x, e);
        Ok(())
    }

    fn cast(&mut self, x: V, i: &Inst) -> R<()> {
        let (from, to) = (M(i.b), i.m);
        if i.shape == Shape::Uniform {
            let a = self.n(i.a);
            let e = match (from, to) {
                (f, t) if f == t => a,
                (M::B, t) if t.float() => format!("(if {a} {{ 1.0 }} else {{ 0.0 }} as {})", Self::uty(t)?),
                (M::B, t) => format!("({a} as {})", Self::uty(t)?),
                (f, M::B) if f.float() => format!("({a} != 0.0)"),
                (_, M::B) => format!("({a} != 0)"),
                (f, t) if f.is_agg() || t.is_agg() => format!("({a} as u64)"),
                (_, t) => format!("({a} as {})", Self::uty(t)?),
            };
            self.def(x, e);
            return Ok(());
        }
        let a = self.lanes(i.a, from);
        let p = self.p;
        let int = |m: M| !m.float() && m != M::B;
        let e = if from == M::F32 || to == M::F32 {
            match (from, to) {
                (M::F32, M::F32) => a,
                (M::I32 | M::I16 | M::I8, M::F32) => map_r_expr(p, &format!("vcvtq_f32_s32_bits({a}.0[r])")),
                (M::U32 | M::U16 | M::U8, M::F32) => map_r_expr(p, &format!("vcvtq_f32_u32_bits({a}.0[r])")),
                (M::F32, M::I32) => map_r_expr(p, &format!("vcvtq_s32_f32_bits({a}.0[r])")),
                (M::F32, M::U32) => map_r_expr(p, &format!("vcvtq_u32_f32_bits({a}.0[r])")),
                (M::F32, M::I16 | M::I8) => self.norm(to, map_r_expr(p, &format!("vcvtq_s32_f32_bits({a}.0[r])"))),
                (M::F32, M::U16 | M::U8) => self.norm(to, map_r_expr(p, &format!("vcvtq_u32_f32_bits({a}.0[r])"))),
                (M::F32, M::B) => map_r_expr(p, &format!("vfcmpneq_f32_bits({a}.0[r], Z)")),
                (M::B, M::F32) => format!("bsl_r({a}, splat(0x3f80_0000u32), {})", self.zero(M::F32)),
                _ => {
                    let f = match to {
                        M::B => "x0 != (0 as _)".to_string(),
                        _ => format!("x0 as {}", Self::uty(to)?),
                    };
                    self.per_lane(&[(i.a, from)], to, &f)?
                }
            }
        } else if from.float() || to.float() {
            let f = match to {
                M::B => "x0 != (0 as _)".to_string(),
                _ => format!("x0 as {}", Self::uty(to)?),
            };
            self.per_lane(&[(i.a, from)], to, &f)?
        } else if to == M::B {
            if Self::wide(from) { format!("ne64({a}, {})", self.zero(from)) } else if from == M::B { a } else { format!("cne_r({a}, {})", self.zero(from)) }
        } else if from == M::B {
            let one = format!("and_r({a}, splat(1))");
            if Self::wide(to) { format!("cat_w({one}, {})", self.zero(M::U32)) } else { one }
        } else if int(from) && int(to) {
            match (Self::wide(from), Self::wide(to)) {
                (false, false) => {
                    if to.bytes() >= from.bytes() && (to.signed() == from.signed() || to.bytes() > from.bytes() && !from.signed()) {
                        a
                    } else {
                        self.norm(to, a)
                    }
                }
                (false, true) => {
                    if from.signed() { format!("sx64({a})") } else { format!("cat_w({a}, {})", self.zero(M::U32)) }
                }
                (true, false) => self.norm(to, format!("lo::<{p}, {}>({a})", 2 * p)),
                (true, true) => a,
            }
        } else {
            return err(format!("a cast of lanes of {from:?} to {to:?}"));
        };
        self.def(x, e);
        Ok(())
    }

    fn laneop(&mut self, x: V, i: &Inst) -> R<()> {
        let bi = Builtin::of(u32::from(i.sub));
        let from = M(i.c);
        let m = i.m;
        if i.shape == Shape::Uniform {
            let a = self.n(i.a);
            let b = if i.b != NONE { self.n(i.b) } else { a.clone() };
            let e = match bi {
                Builtin::Popcount => format!("({a}.count_ones() as {})", Self::uty(m)?),
                Builtin::Clz => format!("({a}.leading_zeros() as {})", Self::uty(m)?),
                Builtin::MulHi => {
                    let w = if from.signed() { "i128" } else { "u128" };
                    format!("((({a} as {w}) * ({b} as {w})) >> {}) as {}", from.bits(), Self::uty(m)?)
                }
                Builtin::As => match (from, m) {
                    (M::F32, _) => format!("({a}.to_bits() as {})", Self::uty(m)?),
                    (M::F64, _) => format!("({a}.to_bits() as {})", Self::uty(m)?),
                    (_, M::F32) => format!("f32::from_bits({a} as u32)"),
                    (_, M::F64) => format!("f64::from_bits({a} as u64)"),
                    _ => format!("({a} as {})", Self::uty(m)?),
                },
                Builtin::Min if from.float() => format!("{a}.min({b})"),
                Builtin::Max if from.float() => format!("{a}.max({b})"),
                Builtin::Min => format!("{a}.min({b})"),
                Builtin::Max => format!("{a}.max({b})"),
                Builtin::Fma => format!("{a}.mul_add({b}, {})", self.n(i.d)),
                Builtin::Sqrt => format!("{a}.sqrt()"),
                _ => return err(format!("a lane's {bi:?}")),
            };
            self.def(x, e);
            return Ok(());
        }
        let p = self.p;
        let a = self.lanes(i.a, from);
        let e = match bi {
            Builtin::Popcount if from.bytes() == 4 => map_r_expr(p, &format!("vpopcntq_u32({a}.0[r])")),
            Builtin::Clz if from.bytes() == 4 => map_r_expr(p, &format!("vclzq_u32({a}.0[r])")),
            Builtin::MulHi if from == M::U32 => format!("mulhi_r({a}, {})", self.lanes(i.b, from)),
            Builtin::Min if matches!(from, M::U32 | M::U16 | M::U8) => format!("min_r({a}, {})", self.lanes(i.b, from)),
            Builtin::Max if matches!(from, M::U32 | M::U16 | M::U8) => format!("max_r({a}, {})", self.lanes(i.b, from)),
            Builtin::Min if matches!(from, M::I32 | M::I16 | M::I8) => {
                let b = self.lanes(i.b, from);
                format!("{{ let (_a, _b) = ({a}, {b}); {} }}", map_r_expr(p, "vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r])"))
            }
            Builtin::Max if matches!(from, M::I32 | M::I16 | M::I8) => {
                let b = self.lanes(i.b, from);
                format!("{{ let (_a, _b) = ({a}, {b}); {} }}", map_r_expr(p, "vbslq_u32(vcgtq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r])"))
            }
            Builtin::Min if from == M::F32 => map_r_expr(p, &format!("vfminq_f32_bits({a}.0[r], {}.0[r])", self.lanes(i.b, from))),
            Builtin::Max if from == M::F32 => map_r_expr(p, &format!("vfmaxq_f32_bits({a}.0[r], {}.0[r])", self.lanes(i.b, from))),
            Builtin::Fma if from == M::F32 => map_r_expr(p, &format!("vfmaq_f32_bits({a}.0[r], {}.0[r], {}.0[r])", self.lanes(i.b, from), self.lanes(i.d, from))),
            Builtin::Sqrt if from == M::F32 => map_r_expr(p, &format!("vsqrtq_f32_bits({a}.0[r])")),
            Builtin::As if !Self::wide(from) && !Self::wide(m) => a,
            Builtin::As if Self::wide(from) && Self::wide(m) => a,
            _ => {
                let second = if i.b != NONE { self.inst(i.b).m } else { from };
                let rt = Self::uty(m)?;
                let f = match bi {
                    Builtin::Popcount => format!("x0.count_ones() as {rt}"),
                    Builtin::Clz => format!("x0.leading_zeros() as {rt}"),
                    Builtin::MulHi => {
                        let w = if from.signed() { "i128" } else { "u128" };
                        format!("(((x0 as {w}) * (x1 as {w})) >> {}) as {rt}", from.bits())
                    }
                    Builtin::Min => "x0.min(x1)".to_string(),
                    Builtin::Max => "x0.max(x1)".into(),
                    Builtin::Fma => "x0.mul_add(x1, x2)".into(),
                    Builtin::Sqrt => "x0.sqrt()".into(),
                    Builtin::As => match (from, m) {
                        (M::F32 | M::F64, _) => format!("x0.to_bits() as {rt}"),
                        (_, M::F32) => "f32::from_bits(x0 as u32)".into(),
                        (_, M::F64) => "f64::from_bits(x0 as u64)".into(),
                        _ => format!("x0 as {rt}"),
                    },
                    _ => return err(format!("lanes' {bi:?}")),
                };
                let mut ops = vec![(i.a, from)];
                if i.b != NONE {
                    ops.push((i.b, second));
                }
                if i.d != NONE {
                    ops.push((i.d, self.inst(i.d).m));
                }
                let _ = p;
                self.per_lane(&ops, m, &f)?
            }
        };
        self.def(x, e);
        Ok(())
    }

    /// The SIMD group's (one chunk's) shuffle.
    fn shuffle(&mut self, x: V, i: &Inst) -> R<()> {
        let bi = Builtin::of(u32::from(i.sub));
        let (m, p, w, l) = (i.m, self.p, self.w, self.m.l);
        let k = self.mask(i.c);
        let xs = self.lanes(i.a, m);
        let full = self.full(i.c);
        // Helper expressions for single-op SIMD XOR and Up shuffles of an `R<p>` expression `src`.
        let xor_expr = |src: &str, d: u32| -> Option<String> {
            if d >= l {
                let step = (d / l) as usize;
                Some(map_r_expr(p, &format!("{src}.0[r ^ {step}]")))
            } else {
                let sf = match d {
                    1 => "vshuf_xor1_u32",
                    2 => "vshuf_xor2_u32",
                    4 if l >= 8 => "vshuf_xor4_u32",
                    8 if l >= 16 => "vshuf_xor8_u32",
                    _ => return None,
                };
                Some(map_r_expr(p, &format!("{sf}({src}.0[r])")))
            }
        };
        let up_expr = |src: &str, d: u32| -> Option<String> {
            if d.is_multiple_of(l) {
                let step = (d / l) as usize;
                Some(map_r_expr(p, &format!("if r >= {step} {{ {src}.0[r - {step}] }} else {{ {src}.0[r] }}")))
            } else {
                let (sf, sf0) = match d {
                    1 => ("vshuf_up1_u32", "vshuf_up1_first_u32"),
                    2 => ("vshuf_up2_u32", "vshuf_up2_first_u32"),
                    4 if l >= 8 => ("vshuf_up4_u32", "vshuf_up4_first_u32"),
                    8 if l >= 16 => ("vshuf_up8_u32", "vshuf_up8_first_u32"),
                    _ => return None,
                };
                Some(map_r_expr(p, &format!("if r == 0 {{ {sf0}({src}.0[0]) }} else {{ {sf}({src}.0[r - 1], {src}.0[r]) }}")))
            }
        };
        // P9 + A5: Fast constant-delta / constant-lane SIMD shuffles (both unmasked and masked):
        // - XOR power-of-2: `shift_xor(v)` when full, `and_r(shift_xor(k), shift_xor(v))` when masked.
        // - Broadcast (SubGroupShuffle with constant idx % 32 < w): single-register extract + splat.
        // - Up with constant 0 < d < w: `shift_up(v)` when full, `bsl_r(shift_up(k), shift_up(v), v)` when masked
        //   (for lanes j < d, `vshuf_up*_first` / register shift preserves `v[j]`, so blend yields `v[j]` identically).
        if !Self::wide(m)
            && let Some(d) = self.konst(i.b).map(|c| c as u32)
        {
            match bi {
                Builtin::SubGroupShuffleXor if d > 0 && d < w && d.is_power_of_two() => {
                    if let Some(sv) = xor_expr(if full { &xs } else { "_v" }, d) {
                        if full {
                            self.def(x, sv);
                        } else {
                            let sk = xor_expr("_k", d).unwrap();
                            self.def(x, format!("{{ let (_v, _k) = ({xs}, {k}); and_r({sk}, {sv}) }}"));
                        }
                        return Ok(());
                    }
                }
                Builtin::SubGroupShuffle if (d % 32) < w => {
                    let idx = d % 32;
                    let r_idx = (idx / l) as usize;
                    let lane_idx = (idx % l) as usize;
                    if full {
                        self.def(x, format!("{{ let mut _a = [0u32; {l}]; vst1q_u32(_a.as_mut_ptr(), {xs}.0[{r_idx}]); splat(_a[{lane_idx}]) }}"));
                    } else {
                        self.def(x, format!("{{ let (mut _a, mut _ka) = ([0u32; {l}], [0u32; {l}]); vst1q_u32(_a.as_mut_ptr(), {xs}.0[{r_idx}]); vst1q_u32(_ka.as_mut_ptr(), {k}.0[{r_idx}]); splat(if _ka[{lane_idx}] != 0 {{ _a[{lane_idx}] }} else {{ 0 }}) }}"));
                    }
                    return Ok(());
                }
                Builtin::SubGroupShuffleUp if d > 0 && d < w => {
                    if let Some(sv) = up_expr(if full { &xs } else { "_v" }, d) {
                        if full {
                            self.def(x, sv);
                        } else {
                            let sk = up_expr("_k", d).unwrap();
                            self.def(x, format!("{{ let (_v, _k) = ({xs}, {k}); bsl_r({sk}, {sv}, _v) }}"));
                        }
                        return Ok(());
                    }
                    if full {
                        let elems: Vec<String> = (0..w).map(|j| format!("v[{}]", if j >= d { j - d } else { j })).collect();
                        self.def(x, format!("{{ let v = words{p}({xs}); regs{p}([{}]) }}", elems.join(", ")));
                        return Ok(());
                    }
                }
                Builtin::SubGroupShuffleDown if full && d > 0 && d < w => {
                    if d.is_multiple_of(l) {
                        let step = (d / l) as usize;
                        self.def(x, map_r_expr(p, &format!("if r + {step} < {p} {{ {xs}.0[r + {step}] }} else {{ {xs}.0[r] }}")));
                        return Ok(());
                    }
                    let elems: Vec<String> = (0..w).map(|j| format!("v[{}]", if j + d < w { j + d } else { j })).collect();
                    self.def(x, format!("{{ let v = words{p}({xs}); regs{p}([{}]) }}", elems.join(", ")));
                    return Ok(());
                }
                _ => {}
            }
        }
        // A5: Fast uniform-delta `SubGroupShuffleUp` / `SubGroupShuffleXor` when `d` is a uniform loop
        // induction variable (e.g. `for (d = 1; d < 32; d <<= 1)` inside `ukl_sg_inclusive_sum_ref` and
        // `rfSimdShuffleXor` reduction loops): emits a `match _d` over power-of-two SIMD shifts/swaps.
        if matches!(bi, Builtin::SubGroupShuffleUp | Builtin::SubGroupShuffleXor)
            && !Self::wide(m)
            && self.inst(i.b).shape == Shape::Uniform
            && self.konst(i.b).is_none()
        {
            let du = self.n(i.b);
            let mut arms = String::new();
            let mut d = 1u32;
            while d < w {
                if bi == Builtin::SubGroupShuffleXor {
                    if let Some(sv) = xor_expr("_v", d) {
                        if full {
                            arms.push_str(&format!("{d} => {sv}, "));
                        } else {
                            let sk = xor_expr("_k", d).unwrap();
                            arms.push_str(&format!("{d} => and_r({sk}, {sv}), "));
                        }
                    }
                } else if let Some(sv) = up_expr("_v", d) {
                    if full {
                        arms.push_str(&format!("{d} => {sv}, "));
                    } else {
                        let sk = up_expr("_k", d).unwrap();
                        arms.push_str(&format!("{d} => bsl_r({sk}, {sv}, _v), "));
                    }
                }
                d <<= 1;
            }
            let fallback_src = if bi == Builtin::SubGroupShuffleXor { "((j as u32 ^ _d) as usize) % 32" } else { "((j as u32).wrapping_sub(_d) as usize) % 32" };
            let fallback_ok = if bi == Builtin::SubGroupShuffleXor { "true" } else { "_d <= j as u32" };
            let fallback_other = if bi == Builtin::SubGroupShuffleXor { "0" } else { "v[j]" };
            if full {
                let fb = map_arr_expr("u32", w, &format!("{{ let s = {fallback_src}; if {fallback_ok} && s < {w} {{ v[s] }} else {{ {fallback_other} }} }}"));
                self.def(
                    x,
                    format!(
                        "{{ let (_d, _v) = (({du}) as u32, {xs}); match _d {{ {arms}_ => {{ let v = words{p}(_v); regs{p}({fb}) }} }} }}"
                    ),
                );
            } else {
                let fb = map_arr_expr("u32", w, &format!("{{ let s = {fallback_src}; if {fallback_ok} && s < {w} && b >> s & 1 != 0 {{ v[s] }} else {{ {fallback_other} }} }}"));
                self.def(
                    x,
                    format!(
                        "{{ let (_d, _v, _k) = (({du}) as u32, {xs}, {k}); match _d {{ {arms}_ => {{ let v = words{p}(_v); let b = bits(&_k); regs{p}({fb}) }} }} }}"
                    ),
                );
            }
            return Ok(());
        }
        let ls = self.lanes(i.b, M::U32);
        let (src, ok, keep) = match bi {
            Builtin::SubGroupShuffle => ("(l[j] as usize) % 32", "true", false),
            Builtin::SubGroupShuffleXor => ("((j as u32 ^ l[j]) as usize) % 32", "true", false),
            Builtin::SubGroupShuffleUp => ("((j as u32).wrapping_sub(l[j]) as usize) % 32", "l[j] <= j as u32", true),
            _ => ("((j as u32).wrapping_add(l[j]) as usize) % 32", "(j as u32).wrapping_add(l[j]) < 32", true),
        };
        let get = if Self::wide(m) { format!("let v = l64({xs});") } else { format!("let v = words{p}({xs});") };
        let other = if keep { "v[j]" } else { "0" };
        let step_body = format!("{{ let s = {src}; if {ok} && s < {w} && b >> s & 1 != 0 {{ v[s] }} else {{ {other} }} }}");
        let e = if Self::wide(m) {
            format!("{{ {get} let l = words{p}({ls}); let b = bits(&{k}); r64({}) }}", map_arr_expr("u64", w, &step_body))
        } else {
            format!("{{ {get} let l = words{p}({ls}); let b = bits(&{k}); regs{p}({}) }}", map_arr_expr("u32", w, &step_body))
        };
        self.def(x, e);
        Ok(())
    }

    /// The SIMD group's (one chunk's) sum, minimum or maximum of its running lanes.
    fn reduce(&mut self, x: V, i: &Inst) -> R<()> {
        let bi = Builtin::of(u32::from(i.sub));
        let (m, p, w) = (i.m, self.p, self.w);
        let k = self.mask(i.b);
        let xs = self.lanes(i.a, m);
        // A5: Fast native SIMD vector reduction when all lanes are active (u32 / i32):
        // folds `p` registers with vector add/min/max into 1 register + single horizontal reduce!
        if self.full(i.b) && matches!(m, M::U32 | M::I32) {
            let expr = match (bi, m) {
                (Builtin::SubGroupReduceAdd, M::U32) => format!("{{ let mut _a = {xs}.0[0]; for _r in 1..{p} {{ _a = vaddq_u32(_a, {xs}.0[_r]); }} vaddvq_u32(_a) }}"),
                (Builtin::SubGroupReduceAdd, M::I32) => format!("{{ let mut _a = {xs}.0[0]; for _r in 1..{p} {{ _a = vaddq_u32(_a, {xs}.0[_r]); }} vaddvq_u32(_a) as i32 }}"),
                (Builtin::SubGroupReduceMin, M::U32) => format!("{{ let mut _a = {xs}.0[0]; for _r in 1..{p} {{ _a = vminq_u32(_a, {xs}.0[_r]); }} vminvq_u32(_a) }}"),
                (Builtin::SubGroupReduceMax, M::U32) => format!("{{ let mut _a = {xs}.0[0]; for _r in 1..{p} {{ _a = vmaxq_u32(_a, {xs}.0[_r]); }} vmaxvq_u32(_a) }}"),
                (Builtin::SubGroupReduceMin, M::I32) => format!("{{ let _s = vdupq_n_u32(0x8000_0000); let mut _a = veorq_u32({xs}.0[0], _s); for _r in 1..{p} {{ _a = vminq_u32(_a, veorq_u32({xs}.0[_r], _s)); }} (vminvq_u32(_a) ^ 0x8000_0000) as i32 }}"),
                (Builtin::SubGroupReduceMax, M::I32) => format!("{{ let _s = vdupq_n_u32(0x8000_0000); let mut _a = veorq_u32({xs}.0[0], _s); for _r in 1..{p} {{ _a = vmaxq_u32(_a, veorq_u32({xs}.0[_r], _s)); }} (vmaxvq_u32(_a) ^ 0x8000_0000) as i32 }}"),
                _ => String::new(),
            };
            if !expr.is_empty() {
                self.def(x, expr);
                return Ok(());
            }
        }
        let get = if Self::wide(m) { format!("l64({xs})") } else { format!("words{p}({xs})") };
        let lane = self.of_bits(m, "v[j]")?;
        let (init, f) = match bi {
            Builtin::SubGroupReduceAdd => ("None".to_string(), if m.float() { "a + x" } else { "a.wrapping_add(x)" }),
            Builtin::SubGroupReduceMin => ("None".into(), "a.min(x)"),
            _ => ("None".into(), "a.max(x)"),
        };
        let zero = if m.float() { "0.0".to_string() } else { format!("0{}", Self::uty(m)?) };
        self.def(x, format!("{{ let v = {get}; let b = bits(&{k}); let mut r: Option<{}> = {init}; for j in 0..{w} {{ if b >> j & 1 != 0 {{ let x = {lane}; r = Some(match r {{ Some(a) => {f}, None => x }}); }} }} r.unwrap_or({zero}) }}", Self::uty(m)?));
        Ok(())
    }

    fn atomic(&mut self, x: V, i: &Inst) -> R<()> {
        let bi = Builtin::of(u32::from(i.sub));
        let m = i.m;
        let (at, ty) = match m.bytes() {
            8 => ("AtomicU64", "u64"),
            _ => ("AtomicU32", "u32"),
        };
        let op = |a: &str, xv: &str, yv: &str| -> String {
            match bi {
                Builtin::AtomicAdd => format!("{at}::from_ptr({a} as *mut {ty}).fetch_add({xv}, Relaxed)"),
                Builtin::AtomicSub => format!("{at}::from_ptr({a} as *mut {ty}).fetch_sub({xv}, Relaxed)"),
                Builtin::AtomicAnd => format!("{at}::from_ptr({a} as *mut {ty}).fetch_and({xv}, Relaxed)"),
                Builtin::AtomicOr => format!("{at}::from_ptr({a} as *mut {ty}).fetch_or({xv}, Relaxed)"),
                Builtin::AtomicXor => format!("{at}::from_ptr({a} as *mut {ty}).fetch_xor({xv}, Relaxed)"),
                Builtin::AtomicXchg | Builtin::AtomicStore => format!("{at}::from_ptr({a} as *mut {ty}).swap({xv}, Relaxed)"),
                Builtin::AtomicMin if m.signed() => format!("({at}::from_ptr({a} as *mut {ty}).fetch_update(Relaxed, Relaxed, |o| Some(((o as i{b}).min({xv} as i{b})) as {ty})).unwrap_or(0))", b = 8 * m.bytes().max(4)),
                Builtin::AtomicMax if m.signed() => format!("({at}::from_ptr({a} as *mut {ty}).fetch_update(Relaxed, Relaxed, |o| Some(((o as i{b}).max({xv} as i{b})) as {ty})).unwrap_or(0))", b = 8 * m.bytes().max(4)),
                Builtin::AtomicMin => format!("{at}::from_ptr({a} as *mut {ty}).fetch_min({xv}, Relaxed)"),
                Builtin::AtomicMax => format!("{at}::from_ptr({a} as *mut {ty}).fetch_max({xv}, Relaxed)"),
                Builtin::AtomicCmpxchg => format!("match {at}::from_ptr({a} as *mut {ty}).compare_exchange({xv}, {yv}, Relaxed, Relaxed) {{ Ok(o) | Err(o) => o }}"),
                Builtin::AtomicInc => format!("{at}::from_ptr({a} as *mut {ty}).fetch_add(1, Relaxed)"),
                Builtin::AtomicDec => format!("{at}::from_ptr({a} as *mut {ty}).fetch_sub(1, Relaxed)"),
                Builtin::LocalAtomicAdd => format!("{{ let _p = ({a}) as *mut {ty}; let _o = _p.read_unaligned(); _p.write_unaligned(_o.wrapping_add({xv})); _o }}"),
                Builtin::LocalAtomicSub => format!("{{ let _p = ({a}) as *mut {ty}; let _o = _p.read_unaligned(); _p.write_unaligned(_o.wrapping_sub({xv})); _o }}"),
                Builtin::LocalAtomicInc => format!("{{ let _p = ({a}) as *mut {ty}; let _o = _p.read_unaligned(); _p.write_unaligned(_o.wrapping_add(1)); _o }}"),
                Builtin::LocalAtomicDec => format!("{{ let _p = ({a}) as *mut {ty}; let _o = _p.read_unaligned(); _p.write_unaligned(_o.wrapping_sub(1)); _o }}"),
                _ => format!("{at}::from_ptr({a} as *mut {ty}).load(Relaxed)"),
            }
        };
        let used = self.f.blocks.iter().any(|b| b.insts.iter().any(|&y| crate::ssa::reads(self.f, y).contains(&x)));
        if i.shape == Shape::Uniform {
            let a = self.u64_of(i.a);
            let xv = if i.b != NONE { format!("({} as {ty})", self.n(i.b)) } else { "0".into() };
            let yv = if i.c != NONE { format!("({} as {ty})", self.n(i.c)) } else { "0".into() };
            let call = op(&a, &xv, &yv);
            let guard = if self.some(i.d) { "true".to_string() } else { format!("any(&{})", self.mask(i.d)) };
            let e = format!("if {guard} {{ {call} }} else {{ 0 }}");
            if used && m != M::VOID { self.def(x, format!("({e}) as {}", Self::uty(m)?)) } else { self.line(format!("{e};")) }
            return Ok(());
        }
        let (p, w) = (self.p, self.w);
        let uniform = |s: &Self, v: V| v == NONE || s.inst(v).shape == Shape::Uniform;
        let is_local = matches!(bi, Builtin::LocalAtomicAdd | Builtin::LocalAtomicSub | Builtin::LocalAtomicInc | Builtin::LocalAtomicDec);
        if matches!(bi, Builtin::AtomicAdd | Builtin::AtomicSub | Builtin::AtomicInc | Builtin::AtomicDec | Builtin::LocalAtomicAdd | Builtin::LocalAtomicSub | Builtin::LocalAtomicInc | Builtin::LocalAtomicDec)
            && matches!(self.form(i.a), Ad::Uni(_))
            && uniform(self, i.b)
            && m.bytes() == 4
        {
            // Each running lane's add of one value at one place, in lane order: one add of their sum, each lane's
            // old value the first's and the adds of the lanes before it.
            let Ad::Uni(a) = self.form(i.a) else { unreachable!() };
            let k = self.mask(i.d);
            let xv = match bi {
                Builtin::AtomicInc | Builtin::AtomicDec | Builtin::LocalAtomicInc | Builtin::LocalAtomicDec => "1u32".to_string(),
                _ => format!("({} as u32)", self.n(i.b)),
            };
            let add = matches!(bi, Builtin::AtomicAdd | Builtin::AtomicInc | Builtin::LocalAtomicAdd | Builtin::LocalAtomicInc);
            let f = if add { "fetch_add" } else { "fetch_sub" };
            let step = if add { "wrapping_add" } else { "wrapping_sub" };
            let rmw = if is_local {
                format!("{{ let _p = ({a}) as *mut u32; let _o = _p.read_unaligned(); _p.write_unaligned(_o.{step}(x.wrapping_mul(b.count_ones()))); _o }}")
            } else {
                format!("AtomicU32::from_ptr({a} as *mut u32).{f}(x.wrapping_mul(b.count_ones()), Relaxed)")
            };
            if used {
                let arr = map_arr_expr("u32", w, &format!("o.{step}(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones()))"));
                self.def(x, format!("{{ let b = bits(&{k}); let x = {xv}; let o = if b == 0 {{ 0 }} else {{ {rmw} }}; regs{p}({arr}) }}"));
            } else {
                self.line(format!("{{ let b = bits(&{k}); if b != 0 {{ let x = {xv}; let _ = {rmw}; }} }}"));
            }
            return Ok(());
        }
        if matches!(bi, Builtin::AtomicMax | Builtin::AtomicMin | Builtin::AtomicAnd | Builtin::AtomicOr) && !m.signed() && m.bytes() == 4 && matches!(self.form(i.a), Ad::Uni(_)) {
            // Each running lane's at one place, in lane order: one of the lanes' combined value (the largest, the
            // smallest, their bits), each lane's old value the first's combined with the lanes' before it.
            let Ad::Uni(a) = self.form(i.a) else { unreachable!() };
            let k = self.mask(i.d);
            let v = self.lanes(i.b, m);
            let (f, id, comb) = match bi {
                Builtin::AtomicMax => ("fetch_max", "0u32", "r.max(x)"),
                Builtin::AtomicMin => ("fetch_min", "u32::MAX", "r.min(x)"),
                Builtin::AtomicAnd => ("fetch_and", "u32::MAX", "r & x"),
                _ => ("fetch_or", "0u32", "r | x"),
            };
            let all = format!("let b = bits(&{k}); let xs = words{p}({v}); let mut t = {id}; let mut _m = b; while _m != 0 {{ let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = {comb}; }} let o = if b == 0 {{ 0 }} else {{ AtomicU32::from_ptr({a} as *mut u32).{f}(t, Relaxed) }};");
            if used {
                self.def(x, format!("{{ {all} let mut r = o; let mut out = [0u32; {w}]; let mut _m = b; while _m != 0 {{ let j = _m.trailing_zeros() as usize; _m &= _m - 1; out[j] = r; let x = xs[j]; r = {comb}; }} regs{p}(out) }}"));
            } else {
                self.line(format!("{{ {all} }}"));
            }
            return Ok(());
        }
        // Each running lane's in order, at its own address (active lanes only via bit-scan; skip unused result array
        // and compute strided addresses lazily per active lane).
        let k = self.mask(i.d);
        let (addr_bind, addr_expr) = match self.form(i.a) {
            Ad::At { base, ix, scale } => {
                let ixv = self.ix(ix);
                (format!("let _ix = words{p}({ixv}); let _ab: u64 = {base};"), format!("_ab.wrapping_add((_ix[j] as u64).wrapping_mul({scale}))"))
            }
            _ => (format!("let a = {};", self.addrs(i.a)), "a[j]".to_string()),
        };
        let xs = if i.b != NONE { if Self::wide(m) { format!("let xs = l64({});", self.lanes(i.b, m)) } else { format!("let xs = words{p}({});", self.lanes(i.b, m)) } } else { String::new() };
        let ys = if i.c != NONE { if Self::wide(m) { format!("let ys = l64({});", self.lanes(i.c, m)) } else { format!("let ys = words{p}({});", self.lanes(i.c, m)) } } else { String::new() };
        let xv = if i.b != NONE { format!("(xs[j] as {ty})") } else { "0".to_string() };
        let yv = if i.c != NONE { format!("(ys[j] as {ty})") } else { "0".to_string() };
        let call = op(&addr_expr, &xv, &yv);
        if used {
            let back = if Self::wide(m) { "r64(o)".to_string() } else { format!("regs{p}(o)") };
            let e = format!("{{ let mut b = bits(&{k}); let mut o = [0; {w}]; if b != 0 {{ {addr_bind} {xs} {ys} while b != 0 {{ let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = {call} as _; }} }} {back} }}");
            self.def(x, e);
        } else {
            let e = format!("{{ let mut b = bits(&{k}); if b != 0 {{ {addr_bind} {xs} {ys} while b != 0 {{ let j = b.trailing_zeros() as usize; b &= b - 1; let _ = {call}; }} }} }}");
            self.line(e);
        }
        Ok(())
    }

    /// Each lane's address of `x` (lanes of addresses, or a form), as `[u64; w]`'s text.
    fn addrs(&mut self, x: V) -> String {
        let w = self.w;
        match self.form(x) {
            Ad::Uni(a) => format!("[{a}; {w}]"),
            Ad::At { base, ix, scale } => {
                let i = self.ix(ix);
                format!("at({base}, {i}, {scale})")
            }
            Ad::Gen => format!("l64({})", self.n(x)),
        }
    }

    /// The prelude's name of a load or store of `m`'s lanes.
    fn el(m: M, store: bool) -> R<&'static str> {
        Ok(match m {
            M::B | M::U8 => "u8",
            M::I8 if store => "u8",
            M::I8 => "i8",
            M::U16 => "u16",
            M::I16 if store => "u16",
            M::I16 => "i16",
            M::U32 | M::I32 | M::F32 => "u32",
            _ if Self::wide(m) => "u64",
            _ => return err(format!("lanes of {m:?} in memory")),
        })
    }

    /// Lanes' pointer `x` without a uniform offset added (`a + 8`'s `a`).
    fn root(&self, x: V) -> V {
        let i = self.inst(x);
        if i.op == O::Bin && Op::of(u32::from(i.sub)) == Op::Add {
            if self.inst(i.b).shape == Shape::Uniform && self.inst(i.a).shape != Shape::Uniform {
                return self.root(i.a);
            }
            if self.inst(i.a).shape == Shape::Uniform && self.inst(i.b).shape != Shape::Uniform {
                return self.root(i.b);
            }
        }
        x
    }

    /// What a gather or scatter at lanes' address `a` reads its lanes' places of: an index of lanes (`Ad::At`'s, `true`),
    /// or a pointer of lanes, without a uniform offset (`root`).
    fn key_of(&mut self, a: V) -> Option<(bool, V)> {
        match self.form(a) {
            Ad::At { ix: Some(v), .. } => Some((true, v)),
            Ad::Gen => Some((false, self.root(a))),
            _ => None,
        }
    }

    /// Whether gather or scatter `x` at lanes' address `a` is called, not inlined: in a library (`Mo::called`), in no
    /// loop of its function (it runs once a call), its index or pointer no other's (inlined, theirs are read out once
    /// for them all). A gather of those, called, cost l9 4-9% of its time.
    fn called_at(&mut self, x: V, a: V) -> bool {
        if !self.m.called {
            return false;
        }
        if self.roots.is_none() {
            self.looped = crate::ssa::loop_blocks(self.f);
            let mut roots: HashMap<(bool, V), usize> = HashMap::new();
            let f = self.f;
            for i in &f.insts {
                if matches!(i.op, O::Load | O::Store) && !i.m.is_agg() && self.inst(i.a).shape != Shape::Uniform && let Some(k) = self.key_of(i.a) {
                    *roots.entry(k).or_default() += 1;
                }
            }
            self.roots = Some(roots);
        }
        if self.looped.get(self.block_of(x)).copied().unwrap_or(true) {
            return false;
        }
        let Some(k) = self.key_of(a) else { return false };
        self.roots.as_ref().is_some_and(|m| m.get(&k).copied().unwrap_or(0) < 2)
    }

    fn load(&mut self, x: V, i: &Inst) -> R<()> {
        let m = i.m;
        let l = self.m.l;
        if m.is_agg() {
            return err("a structure's load");
        }
        if i.shape == Shape::Uniform {
            // One for the lanes: where no lane of its mask runs, it reads where a lane that does not run reads.
            let a = self.u64_of(i.a);
            let a = if self.some(i.b) || self.safe(i.a) { a } else { format!("(base_on(&{}, {a}) as u64)", self.mask(i.b)) };
            let e = match m {
                M::B => format!("((({a}) as *const u8).read_unaligned() != 0)"),
                _ => format!("(({a}) as *const {}).read_unaligned()", Self::uty(m)?),
            };
            self.def(x, e);
            return Ok(());
        }
        let el = Self::el(m, false)?;
        let full = self.full(i.b);
        let k = self.mask(i.b);
        let e = if i.d == crate::weave::WOVEN { self.woven_load(x, i)? } else { match self.form(i.a) {
            Ad::Uni(a) => {
                // Every lane's one address: one load, in every lane.
                let a = if self.some(i.b) || self.safe(i.a) { a } else { format!("(base_on(&{k}, {a}) as u64)") };
                let v = format!("(({a}) as *const {}).read_unaligned()", Self::uty(m)?);
                let v = self.to_bits(m, &v);
                if Self::wide(m) { format!("splat64({v})") } else { format!("splat({v})") }
            }
            Ad::At { base, ix, scale } => {
                let frame = base.starts_with("(fp") || base.starts_with("(fa");
                let contiguous = match ix {
                    None => scale == u64::from(m.bytes()),
                    Some(v) => self.steps(v).is_some_and(|(_, s)| s * scale == u64::from(m.bytes())),
                };
                if contiguous && (full || frame) && matches!(m.bytes(), 4 | 8) && m != M::B {
                    // Consecutive lanes, every one readable: the registers'.
                    let at = match ix {
                        None => base.clone(),
                        Some(v) => {
                            let (f, _) = self.steps(v).expect("steps");
                            format!("{base}.wrapping_add({f}.wrapping_mul({scale}))")
                        }
                    };
                    let n = self.regs(m);
                    if m.bytes() == 8 {
                        // Lanes of 64 bits in memory's order (each lane's 8 bytes), not the registers'.
                        format!("ld64n({at} as u64)")
                    } else {
                        map_r_expr(n, &format!("vld1q_u32((({at}) as *const u32).add({l} * r))"))
                    }
                } else if contiguous && !full && m.bytes() == 4 && m != M::B && matches!(self.m.t, Target::Sve2 | Target::Avx2 | Target::Avx512) {
                    // P2/P3: Hardware fault-free predicated contiguous load (ld1w / vpmaskmovd / vmovdqu32 {k}{z}).
                    let at = match ix {
                        None => base.clone(),
                        Some(v) => {
                            let (f, _) = self.steps(v).expect("steps");
                            format!("{base}.wrapping_add({f}.wrapping_mul({scale}))")
                        }
                    };
                    let n = self.regs(m);
                    map_r_expr(n, &format!("load_masked_u32((({at}) as *const u32).add({l} * r), {k}.0[r])"))
                } else if !contiguous && !full && scale == 4 && m.bytes() == 4 && m != M::B && matches!(self.m.t, Target::Sve2 | Target::Avx2 | Target::Avx512) {
                    // P2/P3: Hardware predicated 32-bit vector gather (SVE ld1w / AVX2 & AVX-512 vpgatherdd).
                    let ixs = self.ix(ix);
                    let n = self.regs(m);
                    map_r_expr(n, &format!("gather_u32(({base}) as *const u32, {ixs}.0[r], {k}.0[r])"))
                } else {
                    let ixs = self.ix(ix);
                    let (b, ixs) = if full || frame {
                        (format!("({base}) as *const u8"), ixs)
                    } else if self.some(i.b) {
                        (format!("({base}) as *const u8"), format!("ix_on({k}, {ixs})"))
                    } else {
                        (format!("base_on(&{k}, {base})"), format!("ix_on({k}, {ixs})"))
                    };
                    // Lanes a step apart (a frame variable's, an index of the lane's): its loop inlined; else a
                    // gather, called (`ldg_`).
                    let stepped = ix.is_none_or(|v| self.steps(v).is_some());
                    if stepped || !self.called_at(x, i.a) { format!("ld_{el}({b}, {ixs}, {scale})") } else { format!("ldg_{el}_o({b}, {ixs}, {scale})") }
                }
            }
            Ad::Gen => {
                let a = self.n(i.a);
                match (self.called_at(x, i.a), full) {
                    (true, true) => format!("ldaf_{el}_o({a})"),
                    (true, false) => format!("lda_{el}_o({a}, {k})"),
                    (false, true) => format!("lda_{el}({a}, R([vdupq_n_u32(u32::MAX); {}]))", self.p),
                    (false, false) => format!("lda_{el}({a}, {k})"),
                }
            }
        } };
        let e = if m == M::B { format!("cne_r({e}, {})", self.zero(M::U32)) } else { e };
        // A frame variable's lanes in a function that writes none: read once, at its top.
        let frame = matches!(self.form(i.a), Ad::At { ref base, ix: None, .. } if base.starts_with("(fp"));
        if frame && self.frame_ro && !refs_value(&e) {
            let n = match self.hoisted.iter().find(|(t, _)| *t == e) {
                Some((_, n)) => n.clone(),
                None => {
                    let n = format!("h{x}");
                    self.hoisted.push((e, n.clone()));
                    n
                }
            };
            self.def(x, n);
            return Ok(());
        }
        self.def(x, e);
        Ok(())
    }

    /// Whether uniform address `a` is readable wherever its code runs: the kernel's argument's bytes, constant or
    /// threadgroup memory, a lane's frame, at a constant offset.
    fn safe(&self, a: V) -> bool {
        let i = self.inst(a);
        match i.op {
            O::Global | O::Shared => true,
            O::Arg => {
                let j = match self.role {
                    Role::Kernel(_) => Some(i.a),
                    Role::Callee(id) => self.m.kargs.get(&(id, i.a)).copied(),
                };
                j.and_then(|j| self.m.params.get(j as usize)).is_some_and(|&(_, m)| m.is_agg())
            }
            O::Bin if Op::of(u32::from(i.sub)) == Op::Add => (self.safe(i.a) && self.konst(i.b).is_some()) || (self.safe(i.b) && self.konst(i.a).is_some()),
            _ => false,
        }
    }

    fn store(&mut self, x: V, i: &Inst) -> R<()> {
        let m = i.m;
        let (p, l) = (self.p, self.m.l);
        if m.is_agg() {
            return err("a structure's store");
        }
        let xi = self.inst(i.b);
        let full = self.full(i.c);
        let k = self.mask(i.c);
        let form = self.form(i.a);
        if let Ad::Uni(a) = &form {
            // One place: the last running lane's value, if a lane runs.
            let v = if xi.shape == Shape::Uniform {
                self.n(i.b)
            } else if Self::wide(m) {
                self.of_bits(m, &format!("l64({})[last(&{k})]", self.n(i.b)))?
            } else {
                self.of_bits(m, &format!("words{p}({})[last(&{k})]", self.n(i.b)))?
            };
            let v = if m == M::B { format!("({v} as u8)") } else { v };
            let ty = if m == M::B { "u8" } else { Self::uty(m)? };
            let s = format!("(({a}) as *mut {ty}).write_unaligned({v});");
            if self.some(i.c) {
                self.line(s);
            } else {
                self.line(format!("if any(&{k}) {{ {s} }}"));
            }
            return Ok(());
        }
        let el = Self::el(m, true)?;
        let v = self.lanes(i.b, m);
        let v = if m == M::B { format!("and_r({v}, splat(1))") } else { v };
        if i.d == crate::weave::WOVEN {
            let s = if m.bytes() == 8 {
                let lo = self.woven_store_word(x, i, &form, 0, "u32", "lo", full, &k);
                let hi = self.woven_store_word(x, i, &form, crate::weave::RUN, "u32", "hi", full, &k);
                format!(
                    "{{ let v: R<{n2}> = {v}; let lo: R<{p}> = {}; let hi: R<{p}> = {}; {lo} {hi} }}",
                    map_r_expr(p, "v.0[r]"),
                    map_r_expr(p, &format!("v.0[r + {p}]")),
                    n2 = 2 * p
                )
            } else {
                let one = self.woven_store_word(x, i, &form, 0, el, "v", full, &k);
                format!("{{ let v = {v}; {one} }}")
            };
            self.line(s);
            return Ok(());
        }
        match form {
            Ad::At { base, ix, scale } => {
                let contiguous = match ix {
                    None => scale == u64::from(m.bytes()),
                    Some(v) => self.steps(v).is_some_and(|(_, s)| s * scale == u64::from(m.bytes())),
                };
                let old = if contiguous && !full && matches!(m.bytes(), 4 | 8) { self.loaded_before(x, i) } else { None };
                if let Some(o) = old {
                    // The place's lanes read in full since nothing wrote it, in the group's memory (its chunks run
                    // in turn, on this thread): the lanes that do not run store what they read.
                    let at = match ix {
                        None => base.clone(),
                        Some(v) => {
                            let (f, _) = self.steps(v).expect("steps");
                            format!("{base}.wrapping_add({f}.wrapping_mul({scale}))")
                        }
                    };
                    let n = self.regs(m);
                    let old = self.lanes(o, m);
                    let sel = if Self::wide(m) { "bsl_w" } else { "bsl_r" };
                    if m.bytes() == 8 {
                        self.line(format!("st64n({at} as u64, {sel}({k}, {v}, {old}));"));
                    } else {
                        self.line(format!("{{ let v: R<{n}> = {sel}({k}, {v}, {old}); for r in 0..{n} {{ vst1q_u32((({at}) as *mut u32).add({l} * r), v.0[r]); }} }}"));
                    }
                } else if contiguous && full && matches!(m.bytes(), 4 | 8) {
                    let at = match ix {
                        None => base.clone(),
                        Some(v) => {
                            let (f, _) = self.steps(v).expect("steps");
                            format!("{base}.wrapping_add({f}.wrapping_mul({scale}))")
                        }
                    };
                    let n = self.regs(m);
                    if m.bytes() == 8 {
                        // Lanes of 64 bits in memory's order, as a load reads them (`ld64n`).
                        self.line(format!("st64n({at} as u64, {v});"));
                    } else {
                        self.line(format!("{{ let v: R<{n}> = {v}; for r in 0..{n} {{ vst1q_u32((({at}) as *mut u32).add({l} * r), v.0[r]); }} }}"));
                    }
                } else if ix.is_none() && contiguous && !full && matches!(m.bytes(), 4 | 8) {
                    // Thread-private stack frame slot (`O::FrameAddr` with `scale == m.bytes()`): all `w` lanes are
                    // in-bounds and never shared across threads, so a masked load-blend-store avoids `stj_*`
                    // (`black_box` + scalar loop) and lets LLVM forward/promote frame slots into SIMD registers.
                    let n = self.regs(m);
                    if m.bytes() == 8 {
                        self.line(format!("{{ let o = ld64n({base} as u64); st64n({base} as u64, bsl_w({k}, {v}, o)); }}"));
                    } else {
                        self.line(format!("{{ let p = ({base}) as *mut u32; let v: R<{n}> = {v}; for r in 0..{n} {{ let o = vld1q_u32(p.add({l} * r)); vst1q_u32(p.add({l} * r), vbslq_u32({k}.0[r], v.0[r], o)); }} }}"));
                    }
                } else if contiguous && !full && m.bytes() == 4 && m != M::B && matches!(self.m.t, Target::Sve2 | Target::Avx2 | Target::Avx512) {
                    // P2/P3: Hardware predicated contiguous store (SVE st1w / AVX2 vpmaskmovd / AVX-512 vmovdqu32 {k}).
                    let at = match ix {
                        None => base.clone(),
                        Some(v) => {
                            let (f, _) = self.steps(v).expect("steps");
                            format!("{base}.wrapping_add({f}.wrapping_mul({scale}))")
                        }
                    };
                    let n = self.regs(m);
                    self.line(format!("{{ let v: R<{n}> = {v}; for r in 0..{n} {{ store_masked_u32((({at}) as *mut u32).add({l} * r), v.0[r], {k}.0[r]); }} }}"));
                } else if !contiguous && scale == 4 && m.bytes() == 4 && m != M::B && matches!(self.m.t, Target::Sve2 | Target::Avx512) {
                    // P2/P3: Hardware predicated 32-bit vector scatter (SVE st1w / AVX-512 vpscatterdd).
                    let ixs = self.ix(ix);
                    let n = self.regs(m);
                    let km = if full { format!("R([vdupq_n_u32(u32::MAX); {n}])") } else { k.clone() };
                    self.line(format!("{{ let (v, ix, km): (R<{n}>, R<{n}>, R<{n}>) = ({v}, {ixs}, {km}); for r in 0..{n} {{ scatter_u32(({base}) as *mut u32, ix.0[r], v.0[r], km.0[r]); }} }}"));
                } else if ix.is_none() && self.m.called {
                    // A frame variable's lanes, its size apart: inlined (a stride, not a scatter).
                    let at = format!("|j| (({base}).wrapping_add(j as u64 * {scale})) as *mut u8");
                    if full {
                        self.line(format!("stjf_{el}({v}, {at});"));
                    } else {
                        self.line(format!("stj_{el}({k}, {v}, {at});"));
                    }
                } else if let Some((f0, st)) = ix.and_then(|v| self.steps(v)) {
                    // Lanes a step apart: each lane's place of the first's and its step, no lane's index read out.
                    let at = format!("|j| (({base}).wrapping_add(((({f0}) as u32).wrapping_add(j as u32 * {st}) as u64) * {scale})) as *mut u8");
                    if full {
                        self.line(format!("stjf_{el}({v}, {at});"));
                    } else {
                        self.line(format!("stj_{el}({k}, {v}, {at});"));
                    }
                } else {
                    // A scatter: called in a library (`stg_`), else its loop inlined.
                    let ixs = self.ix(ix);
                    let at = format!("|j| (({base}).wrapping_add(i[j] as u64 * {scale})) as *mut u8");
                    match (self.called_at(x, i.a), full) {
                        (true, true) => self.line(format!("stgf_{el}_o(({base}) as *mut u8, {ixs}, {scale}, {v});")),
                        (true, false) => self.line(format!("stg_{el}_o(({base}) as *mut u8, {ixs}, {scale}, {k}, {v});")),
                        (false, true) => self.line(format!("{{ let i = words{}({ixs}); stjf_{el}({v}, {at}); }}", self.p)),
                        (false, false) => self.line(format!("{{ let i = words{}({ixs}); stj_{el}({k}, {v}, {at}); }}", self.p)),
                    }
                }
            }
            _ => {
                let a = self.n(i.a);
                let o = if self.called_at(x, i.a) { "_o" } else { "" };
                if full {
                    self.line(format!("staf_{el}{o}({a}, {v});"));
                } else {
                    self.line(format!("sta_{el}{o}({a}, {k}, {v});"));
                }
            }
        }
        Ok(())
    }

    /// A read of woven address `i.a` (`weave`): a word's lanes (a run where the address is the lanes' base and `4 j`),
    /// or a 64-bit value's two words, a run apart. Woven places are a frame's: every lane's readable.
    fn woven_load(&mut self, x: V, i: &Inst) -> R<String> {
        let (m, p, l) = (i.m, self.p, self.m.l);
        let form = self.form(i.a);
        let word = |s: &mut Self, off: u64, m: M| -> R<String> {
            let el = Self::el(m, false)?;
            Ok(match &form {
                Ad::At { base, ix: None, scale: 4 } if m.bytes() == 4 => {
                    map_r_expr(p, &format!("vld1q_u32((({base}).wrapping_add({off}) as *const u32).add({l} * r))"))
                }
                Ad::At { base, ix: None, scale: 4 } => format!("ld_{el}((({base}).wrapping_add({off})) as *const u8, iota(0), 4)"),
                _ => {
                    let a = if off == 0 { s.n(i.a) } else { format!("add64({}, splat64({off}u64))", s.n(i.a)) };
                    let (called, full) = (s.called_at(x, i.a), s.full(i.b));
                    let k = s.mask(i.b);
                    match (called, full) {
                        (true, true) => format!("ldaf_{el}_o({a})"),
                        (true, false) => format!("lda_{el}_o({a}, {k})"),
                        (false, true) => format!("lda_{el}({a}, R([vdupq_n_u32(u32::MAX); {p}]))"),
                        (false, false) => format!("lda_{el}({a}, {k})"),
                    }
                }
            })
        };
        if m.bytes() == 8 {
            let lo = word(self, 0, M::U32)?;
            let hi = word(self, crate::weave::RUN, M::U32)?;
            return Ok(format!(
                "{{ let lo: R<{p}> = {lo}; let hi: R<{p}> = {hi}; {} }}",
                map_r_expr(2 * p, &format!("if r < {p} {{ lo.0[r] }} else {{ hi.0[r - {p}] }}"))
            ));
        }
        word(self, 0, m)
    }

    /// A write of one word's lanes `v` (of `el`) at woven address `i.a` and `off` bytes (`woven_load`): a run where
    /// the address is the lanes' base and `4 j`, the lanes that do not run writing what they read.
    #[allow(clippy::too_many_arguments)]
    fn woven_store_word(&mut self, x: V, i: &Inst, form: &Ad, off: u64, el: &str, v: &str, full: bool, k: &str) -> String {
        let (p, l) = (self.p, self.m.l);
        match form {
            Ad::At { base, ix: None, scale: 4 } if el == "u32" || el == "i32" || el == "f32" => {
                let at = format!("({base}).wrapping_add({off})");
                if full {
                    format!("for r in 0..{p} {{ vst1q_u32(({at} as *mut u32).add({l} * r), {v}.0[r]); }}")
                } else {
                    format!(
                        "{{ let o: R<{p}> = {}; let w: R<{p}> = bsl_r({k}, {v}, o); for r in 0..{p} {{ vst1q_u32(({at} as *mut u32).add({l} * r), w.0[r]); }} }}",
                        map_r_expr(p, &format!("vld1q_u32(({at} as *const u32).add({l} * r))"))
                    )
                }
            }
            Ad::At { base, ix: None, scale: 4 } => {
                let at = format!("|j| (({base}).wrapping_add({off}).wrapping_add(j as u64 * 4)) as *mut u8");
                if full { format!("stjf_{el}({v}, {at});") } else { format!("stj_{el}({k}, {v}, {at});") }
            }
            _ => {
                let a = if off == 0 { self.n(i.a) } else { format!("add64({}, splat64({off}u64))", self.n(i.a)) };
                let o = if self.called_at(x, i.a) { "_o" } else { "" };
                if full { format!("staf_{el}{o}({a}, {v});") } else { format!("sta_{el}{o}({a}, {k}, {v});") }
            }
        }
    }

    fn copy(&mut self, i: &Inst) -> R<()> {
        let n = i.m.0;
        let copy = i.op == O::Copy;
        let mask = if copy { i.c } else { i.b };
        let k = self.mask(mask);
        let to = self.addrs(i.a);
        let from = if copy { self.addrs(i.b) } else { String::new() };
        let uniform = matches!(self.inst(i.a).shape, Shape::Uniform);
        if uniform {
            // One place: once, if a lane runs.
            let t = self.u64_of(i.a);
            // From one place too: it; else the first running lane's (its index masked to the lanes: no bounds check).
            let s = if copy && matches!(self.inst(i.b).shape, Shape::Uniform) {
                format!("core::ptr::copy({} as *const u8, {t} as *mut u8, {n});", self.u64_of(i.b))
            } else if copy {
                let (f, w1) = (self.addrs(i.b), self.w - 1);
                format!("{{ let f = {f}; core::ptr::copy(f[first(&{k}) & {w1}] as *const u8, {t} as *mut u8, {n}); }}")
            } else {
                format!("core::ptr::write_bytes({t} as *mut u8, 0, {n});")
            };
            self.line(if self.some(mask) { s } else { format!("if any(&{k}) {{ {s} }}") });
            return Ok(());
        }
        if i.d == crate::weave::WOVEN {
            // Woven (`weave`): word by word, each word's lanes a run.
            let run = |a: Ad| match a {
                Ad::At { base, ix: None, scale: 4 } => Some(base),
                _ => None,
            };
            let tb = run(self.form(i.a));
            let fb = if copy { run(self.form(i.b)) } else { None };
            self.line(match (tb, fb, copy) {
                (Some(t), Some(f), true) => format!("cpyw({t}, {f}, &{k}, {n});"),
                (Some(t), _, false) => format!("zrow({t}, &{k}, {n});"),
                (_, _, true) => format!("cpywg({to}, {from}, &{k}, {n});"),
                (_, _, false) => format!("zrowg({to}, &{k}, {n});"),
            });
            return Ok(());
        }
        // Lanes' places a block (lane `j`'s at its base and `j` times the size copied, as the frame's lanes' copies of
        // a variable are): one copy of the block where every lane runs (`cpyb`).
        let block = |a: Ad| match a {
            Ad::At { base, ix: None, scale } if scale == n as u64 => Some(base),
            _ => None,
        };
        let tb = block(self.form(i.a));
        let fb = if copy { block(self.form(i.b)) } else { None };
        match (tb, fb) {
            (Some(t), Some(f)) => self.line(format!("cpyb({t}, {f}, &{k}, {n});")),
            (Some(t), None) if !copy => self.line(format!("zrob({t}, &{k}, {n});")),
            _ => self.line(if copy { format!("cpy({to}, {from}, &{k}, {n});") } else { format!("zro({to}, &{k}, {n});") }),
        }
        Ok(())
    }
}

/// Each of `ssa`'s functions, whether its kernel's versions (each chunk's, every lane's) call it, or a function they
/// call does.
fn reached(ssa: &crate::ssa::Ssa) -> Vec<bool> {
    let mut reached = vec![false; ssa.funcs.len()];
    let mut todo: Vec<&Func> = vec![&ssa.funcs[0], &ssa.full];
    while let Some(f) = todo.pop() {
        for i in &f.insts {
            if i.op == O::Call && !reached[i.a as usize] {
                reached[i.a as usize] = true;
                todo.push(&ssa.funcs[i.a as usize]);
            }
        }
    }
    reached
}

/// Build an `R<n>` expression over register index `r` without `core::array::from_fn`:
/// `core::array::try_from_fn` is only `#[inline]` and compiled without target features such as
/// `avx512f`, so LLVM emits out-of-line calls and spills live ZMM registers inside large kernels.
fn map_r_expr(n: u32, body: &str) -> String {
    if n == 1 {
        format!("R([{{ let r = 0usize; {body} }}])")
    } else {
        format!("{{ let mut _o = [Z; {n}]; let mut r = 0usize; while r < {n} {{ _o[r] = {body}; r += 1; }} R(_o) }}")
    }
}

/// Build a `[ty; w]` array expression over lane index `j` without `core::array::from_fn`.
fn map_arr_expr(ty: &str, w: u32, body: &str) -> String {
    format!("{{ let mut _o = [0{ty}; {w}]; let mut j = 0usize; while j < {w} {{ _o[j] = {body}; j += 1; }} _o }}")
}
