//! UKL as Rust, ahead of time (decision 0567 step 3): a kernel's vector tape written as Rust whose lanes are the
//! target's SIMD registers, each operation its intrinsic (aarch64's NEON, `core::arch::aarch64`), for a comparison
//! with kernels vectorized by hand.
//!
//! The Rust is written from the vector tape, the vectorizer's own form of the kernel (its statements, each value's
//! level), not from an IR made of it: a uniform `if` or loop is Rust's, a varying one a mask of the lanes that take
//! it and a test that any do; a variable a value of every lane (a register a 4 lanes, `[uint32x4_t; P]`) or, if every
//! lane has the same, one; a function of the program a Rust function the lanes' mask is passed to, which the compiler
//! inlines. Memory is read in place: a lane's address of a uniform base and its 32-bit index is a load of the index's
//! element (`ldr w, [x, w, uxtw #2]`), consecutive lanes' a register's (`vld1q_u32`).
//!
//! A kernel is a function of a launch's group: its threads, `W` at a time (`W` lanes, `P = W / 4` registers), each
//! chunk of its first dimension. A threadgroup barrier at the top of the kernel's function parts it in phases: the
//! kernel runs every chunk's phase before any chunk's next (as the group's threads all meet at the barrier), each
//! chunk's lanes that go on and its variables saved at a phase's end and read at the next's start, and its
//! threadgroup memory is the group's array (`tg`). A barrier elsewhere (in a branch, a loop, a function the kernel's
//! calls), a SIMD-group operation, and a thread's variables whose address is taken are refused, but in a group of one
//! chunk (`kernel_group`, at any width): one SIMD group of `W` lanes, whose threads run in step.

use crate::Error;
use crate::k::{Builtin, Kind, M, NO_SLOT, Op, View};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

type R<T> = Result<T, Error>;

/// The processor the Rust is written for: its registers' lanes of 32 bits, the module its operations come from and
/// the features its functions are compiled with (decision 0747). The operations are named as NEON's, which is the
/// generator's vocabulary of them: on x86 each is the module's (`rerail_ukl_rust::x86`), of the same lanes' meaning
/// at the target's width, and the register's type takes the module's name (`Reg`) in the text written.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Target {
    /// aarch64's NEON: 4 lanes a register.
    Neon,
    /// x86-64's AVX2: 8 lanes a register (ymm).
    Avx2,
    /// x86-64's AVX-512: 16 lanes a register (zmm).
    Avx512,
    /// WebAssembly's 128-bit SIMD (`simd128`): 4 lanes a register (v128), NEON's shape.
    Wasm,
    /// AArch64's SVE2 (128-bit `v`/`z` shared register file, predicated memory/gathers, `umulh`, `cnt`, `eor3`).
    Sve2,
    /// Portable 1-lane scalar target (`w = 1`, `Reg = u32`) for pointer-chasing / divergent kernels.
    Scalar,
}

impl Target {
    /// A register's 32-bit lanes.
    pub fn lanes(self) -> u32 {
        match self {
            Target::Neon => 4,
            Target::Avx2 => 8,
            Target::Avx512 => 16,
            Target::Wasm => 4,
            Target::Sve2 => 4,
            Target::Scalar => 1,
        }
    }
    /// The module whose operations the Rust's are.
    pub(crate) fn arch(self) -> &'static str {
        match self {
            Target::Neon => "core::arch::aarch64::*",
            Target::Avx2 => "rerail_ukl_lanes::x86::avx2::*",
            Target::Avx512 => "rerail_ukl_lanes::x86::avx512::*",
            Target::Wasm => "rerail_ukl_lanes::wasm::simd128::*",
            Target::Sve2 => "rerail_ukl_lanes::sve2::sve2::*",
            Target::Scalar => "rerail_ukl_lanes::scalar::ops::*",
        }
    }
    /// The widths whose prelude is the library's (`prelude`): each a whole number of registers.
    pub fn widths(self) -> &'static [u32] {
        match self {
            Target::Neon => &NEON_WIDTHS,
            Target::Avx2 => &[8, 16, 32],
            Target::Avx512 => &[16, 32],
            Target::Wasm => &NEON_WIDTHS,
            Target::Sve2 => &NEON_WIDTHS,
            Target::Scalar => &[1],
        }
    }
    /// The library's module of the prelude at `w` lanes (`prelude`), which a kernel's module reads, if it has one.
    pub fn prelude_module(self, w: u32) -> Option<String> {
        if !self.widths().contains(&w) {
            return None;
        }
        Some(match self {
            Target::Neon => format!("rerail_ukl_lanes::neon::w{w}"),
            Target::Avx2 => format!("rerail_ukl_lanes::x86::avx2_w{w}"),
            Target::Avx512 => format!("rerail_ukl_lanes::x86::avx512_w{w}"),
            Target::Wasm => format!("rerail_ukl_lanes::wasm::w{w}"),
            Target::Sve2 => format!("rerail_ukl_lanes::sve2::w{w}"),
            Target::Scalar => format!("rerail_ukl_lanes::scalar::w{w}"),
        })
    }
    /// The module's name in rerail-ukl-lanes (`neon`, `x86::avx2`) and its file's path there.
    pub fn prelude_file(self, w: u32) -> String {
        match self {
            Target::Neon => format!("neon/w{w}.rs"),
            Target::Avx2 => format!("x86/avx2_w{w}.rs"),
            Target::Avx512 => format!("x86/avx512_w{w}.rs"),
            Target::Wasm => format!("wasm/w{w}.rs"),
            Target::Sve2 => format!("sve2/w{w}.rs"),
            Target::Scalar => format!("scalar/w{w}.rs"),
        }
    }
    /// The features a function not always inlined is compiled with (`#[target_feature]`): the always-inlined ones,
    /// which rustc refuses the attribute on, are compiled with their callers'.
    pub fn features(self) -> Option<&'static str> {
        match self {
            Target::Neon | Target::Scalar => None,
            Target::Avx2 => Some("avx2,bmi1,bmi2,lzcnt,popcnt"),
            Target::Avx512 => Some("avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt"),
            Target::Wasm => Some("simd128"),
            Target::Sve2 => Some("sve,sve2"),
        }
    }
    /// The registers' name in the text written (the generator's own, `uint32x4_t`, is NEON's).
    fn reg(self) -> &'static str {
        if self == Target::Neon { "uint32x4_t" } else { "Reg" }
    }
    /// Target-specific register file capacities for the pressure model (`narrow_calls_for`, P12).
    pub fn reg_files(self) -> crate::pressure::Files {
        match self {
            // AArch64 NEON / SVE2: 32 vector regs (28 allocatable), 24 GPRs.
            Target::Neon | Target::Sve2 => crate::pressure::Files { vec: 28, int: 24, float: 0 },
            // x86-64 AVX2: only 16 YMM vector regs (14 allocatable) and 12 GPRs -> spills much earlier.
            Target::Avx2 => crate::pressure::Files { vec: 14, int: 12, float: 0 },
            // x86-64 AVX-512: 32 ZMM vector regs (28 allocatable, 16 lanes each) and 12 GPRs.
            Target::Avx512 => crate::pressure::Files { vec: 28, int: 12, float: 0 },
            // WASM SIMD128: virtual v128 locals lowered by host JIT (modelled as 28 vec / 24 int).
            Target::Wasm => crate::pressure::Files { vec: 28, int: 24, float: 0 },
            // Scalar: 1-lane GPR execution.
            Target::Scalar => crate::pressure::Files { vec: 16, int: 16, float: 0 },
        }
    }
    /// Narrowing chunk width for a 32-lane shared kernel on this target (`narrow_calls_for`, P12).
    pub fn narrow_width(self) -> u32 {
        match self {
            Target::Neon | Target::Sve2 | Target::Wasm => 8,
            // AVX2 (8 lanes/reg) & AVX-512 (16 lanes/reg): narrow to 16 lanes (2 YMM or 1 ZMM/val).
            Target::Avx2 | Target::Avx512 => 16,
            Target::Scalar => 1,
        }
    }
}

/// A strided read's index (`Em::strided`): its first lane's, the step between lanes and the scale it is multiplied by.
struct Stride<'a> {
    first: &'a str,
    stride: &'a str,
    scale: u32,
}

fn err<T>(what: impl std::fmt::Display) -> R<T> {
    Err(Error(format!("the Rust of a kernel: {what}")))
}

/// A statement of a function's phase (`Em::phases`): its own, phase `j` of the call of a function with phases, or
/// an unrolled loop's counter (its node) set to a round's value.
#[derive(Clone, Copy, Debug)]
enum Part {
    S(usize),
    Sub(usize, u32),
    Set(usize, u32),
}

/// A value as the Rust being written holds it.
#[derive(Clone, Debug)]
enum V {
    /// The same in every lane: a Rust expression of `m`'s scalar type (`bool` for `M::B`).
    S(String, M),
    /// Each lane's own: a name of `[uint32x4_t; P]` (32-bit `m`), or of `[uint32x4_t; 2P]` (64-bit `m`, a pointer
    /// too: each lane's address, an integer), its lanes' low halves the first `P` registers and their high halves
    /// the next: lane `j` in register `j / 4`'s element `j % 4` of each, as a 32-bit lane is, so a mask's register
    /// selects both halves and a value cut to 32 bits is its low ones.
    L(String, M),
    /// Each lane's 64-bit `m` whose high half is 0 (a 32-bit value widened, a value masked to 32 bits or fewer): a
    /// name of its low halves' `[uint32x4_t; P]`, the operations on it of 32 bits where their high halves stay 0.
    Z(String),
    /// Lanes `first + j`, `j` the lane: a thread's id along its group's first dimension.
    Iota(String, M),
    /// A mask (a `bool` of each lane, or a C comparison's 0 or 1): `[uint32x4_t; P]`, a lane all ones where true.
    K(String),
    /// Lanes `first + j * stride` (`u32`s, wrapping), `stride` one value known as the program runs: consecutive
    /// lanes times a value (a row of a table of a width read from memory).
    Lin(String, String),
    /// Each lane's address: a uniform base (a pointer, or none: a 64-bit offset, an integer) plus its 32-bit index
    /// (consecutive lanes, `Lin`'s, or each lane's) times `scale` bytes.
    At { base: String, idx: Box<V>, scale: u32 },
    /// Lanes `first + j` (`u32`s) compared with one value `y` (unsigned): a mask, which a chunk of consecutive
    /// lanes may decide at once (all on one side of `y`).
    Cmp { op: Op, first: String, y: String },
    /// A thread's variable's address, each lane's its own variable (`C`'s `&x`): the Rust place of its registers
    /// (each lane's, `[uint32x4_t; P]` or `2P`), and the variable's type. A function it is passed to takes the
    /// registers by `&mut` (`Sh::Ref`); a load, store or update through it is one of the variable, in place.
    Ref(String, M),
    /// A thread's array's address (`array`): the Rust place of its registers, its elements and their bytes. A
    /// function it is passed to takes them by `&mut` (`Sh::Arr`); its accesses through it are its elements'.
    Arr(String, u32, u32),
    /// No value (a call of a function without one).
    None,
}

/// Each lane's 64-bit value as its halves, an expression of each register: the low halves', and the high halves'
/// unless they are 0.
#[derive(Clone, Debug)]
struct H {
    lo: Vec<String>,
    hi: Option<Vec<String>>,
}

/// A thread's variable, kept in a Rust variable.
#[derive(Clone, Debug)]
struct Var {
    name: String,
    m: M,
    /// Each lane's (else one, the same in every lane).
    lanes: bool,
    /// Lanes `first + j` (`j` the lane) where it is not each lane's: a `u32` of `first`, every store of it one of
    /// consecutive lanes where all of them run (else each lane's, from the next pass).
    iota: bool,
    /// A parameter whose value has a shape the caller kept (consecutive lanes, each lane's address): it.
    fixed: Option<V>,
}

/// How a function's parameter is passed: as its calls' arguments all are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Sh {
    /// One value, the same in every lane.
    S,
    /// Lanes `x + j` (`x` a `u32`).
    Iota,
    /// Lanes `x + j` (`x` a `u32`) of a chunk that crosses no multiple of `2^K`: lanes that share their bits from
    /// `K` up, so their shift by `K` or more is one value, and their low bits up to `K` or more consecutive lanes.
    /// A caller passes it where it tested its chunk (`Em::wants`).
    Run(u32),
    /// Lanes `first + j * stride` (`V::Lin`): two `u32`s, `{name}f` and `{name}s`.
    Lin,
    /// The thread's id in its launch, `gid0`, which the function has as the kernel does: no parameter.
    Gid,
    /// Each lane's value.
    L,
    /// The kernel's buffer argument `k`, named as the kernel's (`arg{k}`).
    Arg(u32),
    /// One pointer into the kernel's buffer `k` (`arg{k}_{name}`), so its writes are known to be that buffer's.
    In(u32),
    /// Each lane's address: a base (the kernel's buffer `k`, if it is one), and an index of each lane (its own, of
    /// consecutive lanes from a `u32`, or `gid0`), times the scale.
    At(u32, Ix, Option<u32>),
    /// A caller's thread variable's address (`V::Ref`), its type's word: its registers, by `&mut`.
    Ref(u32),
    /// A caller's thread array (`V::Arr`): its elements and their bytes, its registers by `&mut`.
    Arr(u32, u32),
}

/// An index of each lane, as a parameter passes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Ix {
    L,
    Iota,
    Lin,
    Gid,
}

/// The thread's id in its launch's first dimension, as every function names it.
const GID: &str = "gid0";

/// The kernel's buffer argument `s` is, if it is one (`arg{k}`).
fn root(s: &str) -> Option<u32> {
    s.strip_prefix("arg").and_then(|k| k.parse().ok())
}

/// Address `a` (one lane's or each lane's) plus `inner` bytes.
fn offset_addr(a: V, inner: u32) -> R<V> {
    Ok(match a {
        a if inner == 0 => a,
        V::S(s, _) => V::S(format!("{s}.wrapping_add({inner})"), M::PTR),
        V::At { base, idx, scale } if !base.is_empty() => V::At { base: format!("{base}.wrapping_add({inner})"), idx, scale },
        a => return err(format!("byte {inner} of a structure at {a:?}")),
    })
}

/// An element of a thread's array (`Em::elem`): one for every lane (a Rust place), or each lane's own.
enum Elem {
    One(String),
    Lanes(LaneElems),
}

/// Each running lane's element of a thread's array, at an offset of each lane (`Em::lane_elems`): the array (a Rust
/// place), its elements' bytes, and the elements (a `[u32; w]` of the lanes'), each within the array. Made once an
/// access: its index evaluated once (`buf[i++]`, `a[n++] += c`), its loads and stores `Em::lane_load`'s and
/// `Em::lane_store`'s.
struct LaneElems {
    name: String,
    bytes: u32,
    es: String,
}

/// Whether Rust expression `s` names `j` (a lane's turn's index, of a loop over the lanes).
fn names_j(s: &str) -> bool {
    let b = s.as_bytes();
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    (0..b.len()).any(|i| b[i] == b'j' && (i == 0 || !word(b[i - 1])) && (i + 1 == b.len() || !word(b[i + 1])))
}

/// The kernel's buffer argument an address `s` lies in (`arg{k}` plus an offset), if it does.
fn root_of(s: &str) -> Option<u32> {
    let k = s.strip_prefix("arg")?;
    let d = k.find(|c: char| !c.is_ascii_digit()).unwrap_or(k.len());
    (d > 0 && (d == k.len() || k[d..].starts_with(['.', '_']))).then(|| k[..d].parse().ok()).flatten()
}

impl Sh {
    fn code(self) -> String {
        match self {
            Sh::S => "s".into(),
            Sh::Iota => "i".into(),
            Sh::Run(k) => format!("u{k}"),
            Sh::Lin => "n".into(),
            Sh::Gid => "g".into(),
            Sh::L => "l".into(),
            Sh::Arg(k) => format!("r{k}"),
            Sh::In(k) => format!("o{k}"),
            Sh::Ref(m) => format!("p{m}"),
            Sh::Arr(e, b) => format!("q{e}x{b}"),
            Sh::At(k, ix, r) => format!("a{}{k}{}", match ix { Ix::L => "l", Ix::Iota => "i", Ix::Lin => "n", Ix::Gid => "g" }, r.map(|r| format!("r{r}")).unwrap_or_default()),
        }
    }

    fn of(x: &V) -> Sh {
        match x {
            // A buffer, or a structure argument (its address: an aggregate's value).
            V::S(s, m) if (*m == M::PTR || m.is_agg()) && root(s).is_some() => Sh::Arg(root(s).unwrap()),
            V::S(s, M::PTR | M::U64) if root_of(s).is_some() => Sh::In(root_of(s).unwrap()),
            V::S(..) | V::None => Sh::S,
            V::Iota(f, _) if f == GID => Sh::Gid,
            V::Iota(..) => Sh::Iota,
            V::Lin(..) => Sh::Lin,
            V::At { base, idx, scale } => Sh::At(
                *scale,
                match &**idx {
                    V::Iota(f, _) if f == GID => Ix::Gid,
                    V::Iota(..) => Ix::Iota,
                    V::Lin(..) => Ix::Lin,
                    _ => Ix::L,
                },
                root(base),
            ),
            V::L(..) | V::Z(..) | V::K(..) | V::Cmp { .. } => Sh::L,
            V::Ref(_, m) => Sh::Ref(m.0),
            V::Arr(_, e, b) => Sh::Arr(*e, *b),
        }
    }

    /// The kernel's buffer the parameter is (or is an address in), if it is one.
    fn root(self) -> Option<u32> {
        match self {
            Sh::Arg(k) | Sh::At(_, _, Some(k)) => Some(k),
            _ => None,
        }
    }

    /// The shape without its buffer (a second parameter of one buffer is passed as any other pointer).
    fn rootless(self) -> Sh {
        match self {
            Sh::Arg(_) => Sh::S,
            Sh::At(k, ix, _) => Sh::At(k, ix, None),
            sh => sh,
        }
    }
}

/// Whether a call's parameters' shapes `shapes` are each one value: a value or a pointer the same in every lane.
/// A function written once for its calls (`Em::joins`) has one instance for such calls and one for the others, so
/// that a call of one value is not each lane's because another call is: joined into one, `desc_row`'s table and id
/// were each lane's 64 bits at every call.
fn one_valued(shapes: &[Sh]) -> bool {
    shapes.iter().all(|s| matches!(s, Sh::S | Sh::Arg(_) | Sh::In(_)))
}

/// The shape a parameter of calls of shapes `a` and `b` is passed as (`Em::joins`), if one serves both: as any pointer
/// where they are of two buffers or of one and none (`Sh::rootless`); else a value's or a pointer's (not an aggregate's,
/// `agg`) each lane's where they differ.
fn join_shapes(a: Sh, b: Sh, agg: bool, pointers: bool) -> Option<Sh> {
    // A value's, or (`pointers`, of kernels whose instances are shared) a pointer's (one, a kernel's buffer, each lane's
    // address): each lane's. Elsewhere a pointer keeps its shape (a label pass's reads, joined so, took 24% more
    // instructions).
    let value = |sh: Sh| (matches!(sh, Sh::S | Sh::Iota | Sh::Lin | Sh::Gid | Sh::L) || pointers && matches!(sh, Sh::Arg(_) | Sh::At(..))) && !agg;
    if a == b {
        Some(a)
    } else if !pointers {
        value(a).then_some(Sh::L).filter(|_| value(b))
    } else if a.rootless() == b.rootless() {
        Some(a.rootless())
    } else if value(a) && value(b) {
        Some(Sh::L)
    } else {
        None
    }
}

/// Each function written once for its calls (`Em::joins`), by name and whether the calls' arguments are each one
/// value (`one_valued`): its parameters' shapes joined, whether every call's lanes all run, and which parameters are
/// aggregates. A kernel's, given to the next kernels' (`kernel_group_joined`), makes their instances one where their
/// programs' functions are one.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Joins(BTreeMap<(String, bool), Joined>);

/// A function's calls joined (`Joins`): its parameters' shapes, whether every call's lanes all run, and which
/// parameters are aggregates.
type Joined = (Vec<Sh>, bool, Vec<bool>);

impl Joins {
    /// The functions joined.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether none is.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Function `name`'s shapes taken out (of both its instances), if it has them.
    pub fn remove(&mut self, name: &str) -> bool {
        let a = self.0.remove(&(name.to_string(), false)).is_some();
        self.0.remove(&(name.to_string(), true)).is_some() || a
    }

    /// `other`'s joined into these: each function's shapes, where both have it with as many parameters.
    pub fn join(&mut self, other: &Joins) {
        for (name, (shapes, full, agg)) in &other.0 {
            match self.0.get_mut(name) {
                Some(j) if j.0.len() == shapes.len() => {
                    for k in 0..shapes.len() {
                        if let Some(s) = join_shapes(j.0[k], shapes[k], agg[k], true) {
                            j.0[k] = s;
                        }
                    }
                    j.1 &= *full;
                }
                Some(_) => {}
                None => {
                    self.0.insert(name.clone(), (shapes.clone(), *full, agg.clone()));
                }
            }
        }
    }
}

/// A function being written: the scope its statements run in.
#[derive(Clone)]
struct Cx {
    /// The mask of the lanes the statements run for (a `[uint32x4_t; P]` variable).
    cur: String,
    /// Whether lanes may be apart here (in a varying `if` or loop): a variable's write keeps the other lanes'.
    divergent: bool,
    /// The function's lanes that have not returned (a variable), and its result (a variable), if it has one.
    live: String,
    res: Option<(String, M, bool)>,
    /// The loop's lanes that broke out of it and that went on to its next round (variables), in a varying loop.
    brk: Option<String>,
    cont: Option<String>,
    /// The label of the loop whose `break` all its lanes take together (Rust's `break`), where `brk` is not.
    exit: Option<String>,
    /// The label of the block of a round of the loop whose `continue` all its lanes take together (Rust's `break` of
    /// the block, its step after it), where `cont` is not.
    next: Option<String>,
    /// Whether the function is the kernel's own (`Func`): its parameters are the launch's arguments.
    kernel: bool,
    /// The variables' function: its instance's number (`u32::MAX`: the kernel's), and its `Body`'s number.
    ctx: u32,
    body: u32,
    /// Whether every lane runs the statements here (known as they are written): no mask is read.
    full: bool,
    /// The varying loop whose lanes the statements run for, and the varying statement (a loop, a branch of an
    /// `if`) whose lanes they are, if the statements are at its level: what a variable's write may skip a mask by.
    looped: Option<usize>,
    region: Option<usize>,
    /// Whether the statements are a chunk's of the kernel's own (a return of its lanes ends the chunk).
    chunk: bool,
    /// Whether the statements are a phase's, between a function's barriers (a return of its lanes ends the phase,
    /// whose end saves the lanes that go on).
    phased: bool,
    /// Whether the lanes are apart only by returns, at the function's own level (no loop or branch of lanes
    /// around): a lane off has returned, so it reads none of the function's variables again.
    left: bool,
    /// Whether few lanes run the statements, as they are written: a cold path's (the side of an `if` its hint says
    /// few lanes take, `UKL_UNLIKELY`'s first, `UKL_LIKELY`'s second, where its lanes part), or at most one lane's (the
    /// side of a lane's id equal to one value, `lid == 0`, and what follows a return of the others). A call there runs
    /// its instance of one value once a lane (`one_calls`).
    cold: bool,
}

/// A function's instance: its number, its parameters' shapes, whether all its lanes run (`_f`, else `_p`), and the
/// kernel's buffers whose every lane's own element (at `gid0`) the caller has accessed, so is valid (`_v{k}`).
/// A function's instance: its id, its parameters' shapes, whether all lanes run it, the buffers known valid, its width.
type Inst = (u32, Vec<Sh>, bool, Vec<u32>, u32);

struct Em<'a> {
    /// The program's constant memory (`Program::data`): what a `Global` addresses.
    data: &'a [u8],
    /// Each source function the libraries' Rust has (`Program::library`): its calls are the library's.
    lib: Vec<Option<crate::lib_rs::Entry>>,
    /// Each of the program's functions: whether it is declared `noinline` (`UKL_SHARED`, `UKL_LARGE`, `UKL_COLD`:
    /// `lower::Func::called`). An instance of one longer than `CALLED_LINES` is a call (`Em::body`); every other
    /// instance is inlined. The library's functions it calls are the compiler's to inline, but the hot path's
    /// (`UKL_HOT`, `lib_rs`): left to LLVM, the label passes' reads stayed calls (decision 0567: 8% more
    /// instructions; with the library's reads, 50%).
    called: Vec<bool>,
    /// Each function's name in the source.
    names: Vec<String>,
    v: View<'a>,
    w: u32,
    p: u32,
    /// The target, and its registers' lanes (`Target::lanes`): a value of `w` lanes is `p = w / l` registers.
    t: Target,
    l: u32,
    /// Each function's `Body` node, by number.
    bodies: HashMap<u32, usize>,
    /// What one pass found, for the next: each variable's lanes, each function's instances (one of each shape of
    /// its calls' arguments, as inlining would make) and each one's result's lanes.
    lanes: HashMap<(u32, u32), bool>,
    /// The variables found consecutive lanes (`Var::iota`), for the next pass.
    iotas: std::collections::HashSet<(u32, u32)>,
    /// Pointer variables that only ever hold one thread variable's address (`p = &x`): `x`, through them (`V::Ref`).
    refs: HashMap<(u32, u32), V>,
    /// A thread's structures held as their fields (`fields`), by instance and variable: each field's byte and type.
    structs: HashMap<(u32, u32), Vec<(u32, M)>>,
    /// A thread's structures held in memory of the chunk's (`mem`), by instance and variable: the Rust name of their
    /// bytes, a row a lane (`[[u8; size]; W]`), and the size. Those of one value wherever a lane holds them (the
    /// analysis's `ONE`, at each of their nodes) are one copy (`[u8; size]`), at one address (`mem_one`).
    mems: HashMap<(u32, u32), (String, u32)>,
    /// In a function with phases, its structures read where a call's result lies (`aliases`), by instance and
    /// variable: the Rust name of their bytes in the chunk's saved state, one row for every lane, where the call's
    /// result is copied once (a later phase's frame has not the first's).
    state_aliases: HashMap<(u32, u32), String>,
    mem_one: HashSet<(u32, u32)>,
    /// The function being written's parameters of consecutive lanes: of a chunk known to cross no `2^K`
    /// (`Sh::Run`), each one's `K`; of any (`Sh::Iota`), each one's function and parameter number.
    runs: HashMap<String, u32>,
    iota_params: HashMap<String, (u32, usize)>,
    /// The `?:`s and short circuits of one condition (by instance and node) found an arm or a right side of lanes,
    /// for the next pass: the others' value is one, though the tape's level says lanes (an instance of uniform
    /// arguments).
    lane_conds: std::collections::HashSet<(u32, usize)>,
    /// The names of the lanes' variables' copies of one lane, while a loop's scalar rounds are written
    /// (`finish_scalar`), and whether a store there was of lanes (the rounds then not written).
    shadows: std::collections::HashSet<String>,
    shadow_fail: bool,
    /// The masks each exit written as one names (a `continue`'s or `break`'s lanes, `live` of a return's), as they are
    /// written: a statement sequence refreshes its lanes after a statement that wrote one of its own, whatever the
    /// exit's level (`sk_few_remove`'s `if (few[i][0] != v) continue;`, of one lane, went on to the rest of its body).
    mask_exits: Vec<String>,
    /// Where the function being written began in `mask_exits`: a return after one of its own (`live`'s) is of
    /// the lanes left only.
    fn_exits: usize,
    /// The `K` each function's parameter of consecutive lanes would take `Sh::Run` of (its smallest shift or mask
    /// that wants it, or its callee's), kept from pass to pass: a call that has such lanes tests its chunk.
    wants: HashMap<(u32, usize), u32>,
    params: std::collections::BTreeSet<Inst>,
    /// This pass's calls' shapes (the next pass's `params`).
    seen: std::collections::BTreeSet<Inst>,
    /// Each instance's number, kept from pass to pass.
    insts: BTreeMap<Inst, u32>,
    rets: HashMap<u32, bool>,
    /// The function being written's start (where its arguments' fields are read, once), and those read there.
    top: usize,
    hoisted: HashMap<String, String>,
    /// Lanes made of a value that does not change (consecutive lanes, a constant's): their name, and the depth
    /// of the block that made them.
    memo: Vec<(String, String, usize)>,
    /// The kernel's buffers whose every lane's own element is valid here (accessed in each), and the depth of the
    /// block that found it (a found one ends with its block, as `memo`'s).
    valid: Vec<(u32, usize)>,
    /// This pass's writes of memory: the buffer (if known) and whether at the thread's own element; the last pass's
    /// buffers that only their own threads write (each at its own element), so no thread writes another's.
    writes: Vec<(Option<u32>, bool)>,
    disjoint: std::collections::BTreeSet<u32>,
    /// The kernel's buffers the last pass wrote (`None`: a write it did not know the buffer of): a copy of a
    /// structure from another is read where it lies (`aliases`, the variables so read).
    written: Option<std::collections::BTreeSet<u32>>,
    aliases: std::collections::HashSet<(u32, u32)>,
    /// A thread's array (a variable reached at a byte offset of one value for all lanes, its every access of 4 bytes,
    /// or of 8): its Rust name, its elements, and their bytes, each element the chunk's lanes' registers (`elem`).
    arrays: HashMap<(u32, u32), (String, u32, u32)>,
    /// Whether the code written since it was cleared may read where no lane of it runs (a gather whose lanes that
    /// do not run take a running one's address: with none running, an address none named); the instances that may,
    /// as the last pass found them.
    risky: bool,
    risky_insts: std::collections::BTreeSet<u32>,
    /// Loops being written as Rust's whose exits are not known to be one value's (`Em::stmt`'s `While`), each its
    /// label and the lanes that run it (`Cx::cur`): an exit of one taken by fewer refuses the try (`spec_fail`),
    /// which is then written as lanes' rounds.
    spec: Vec<(String, String)>,
    spec_fail: bool,
    /// The store being written (`Kind::Store` of a variable), for `dead_off`'s reads after it.
    store_at: Option<usize>,
    again: bool,
    /// The variables whose address a pass took and made each lane's (`expr_at`'s `V::Ref`): named where the lanes do
    /// not settle (a parameter's address: its lanes are its caller's, so marking it changes nothing).
    addressed: BTreeSet<String>,
    out: String,
    ind: usize,
    n: u32,
    vars: BTreeMap<(u32, u32), Var>,
    /// The kernel's threadgroup memory, if it has any: the argument number it is named by (`arg{k}`, after the
    /// launch's), as a buffer.
    shared: Option<u32>,
    /// The phase of a called function with phases the call being written runs, and its state's offset in the
    /// caller's (`Part::Sub`).
    sub: Option<(u32, usize)>,
    /// What this pass could not write, which a later pass may (a call's result it finds of each lane): an error if the
    /// passes settle with it.
    pending: Option<String>,
    /// The program's sites (`Program::sites`), the statement being written's (its index), and the operations of
    /// each lane's 64 bits this pass wrote (`wide_op`): by function, its site and the operation.
    sites: Vec<String>,
    site: Option<u32>,
    wide_ops: std::collections::BTreeSet<(String, String, String)>,
    /// Each source function's `cold` (`UKL_COLD`, `UKL_RARE`): a call of it runs its instance of one value once a
    /// lane (`one_calls`).
    cold: Vec<bool>,
    /// Whether the `if` whose sides are written next (`sides`) tests a lane's id equal to one value: at most one lane
    /// takes its first side. The masks of one lane at most (`mask`): of such a test, and of its `&&` with another.
    one_side: bool,
    one_lane: HashSet<String>,
    /// The group is one chunk, one SIMD group (`kernel_group`): its threads run in step, so a barrier is met where
    /// it is written, and a SIMD group's operation is one across the chunk's lanes.
    one: bool,
    /// The structures (by context and variable) copied into whole where the copy cannot read them where they lie (its
    /// source's bytes a write of the kernel reaches): fields, though only read after (`fields`).
    unaliased: HashSet<(u32, u32)>,
    /// Each function written once for its calls' shapes joined (`joins`): its parameters' shapes, and whether every
    /// call's lanes all run.
    joined: HashMap<(u32, bool), Joined>,
    /// The function whose instance is being written (`body`): the one a refusal is of.
    cur: Option<u32>,
    /// Of kernels whose functions' instances are shared (`kernel_group_joined`): each function of one instance for its
    /// calls (`vector::GROUP_JOIN_NODES`), and one of more than `INLINE_LINES` lines a call.
    sharing: bool,
    /// The functions whose calls run their instance at `NARROW` lanes a chunk at a time (`narrow_calls`), and the
    /// module's width.
    narrow: HashSet<u32>,
    mw: u32,
    /// The function's arrays of a 64-bit value's `2P` registers whose halves its operations read (`halves`): an
    /// operation of `P` registers reads its low half (`lo`), not it (`each_register`).
    wide: HashSet<String>,
}

/// A variable's offset, from its name: `x{off}`, a written parameter's `x{off}_w`, a field's `x{off}_{byte}` (its
/// aggregate's). `x2_w` read as no variable made `dead_off` find no access of it, and a step's write of `v >>= 7` in
/// `sk_vput`'s loop went unmasked to the lanes that had left it.
fn var_off(name: &str) -> u32 {
    let digits = name[1..].split('_').next().unwrap_or("");
    digits.parse::<u32>().unwrap_or(u32::MAX)
}

/// Kernel `k` as Rust at `w` lanes on target `t` (`kernel`'s, of `t`'s registers and its features, `for_target`):
/// a module's text, its entry `pub unsafe fn {name}_w{w}(argv: *const *const u8, l: &Launch)`.
pub fn kernel_for(prog: &crate::lower::Program, k: &crate::vector::Kernel, w: u32, t: Target) -> R<String> {
    crate::rsa::kernel_for(prog, k, w, t)
}

/// Kernel `name`'s vector tape `k` (of program `prog`, whose constant memory it reads) as Rust at `w` lanes (4, 8, 16
/// or 32): a module's text, its entry
/// `pub unsafe fn {name}_w{w}(argv: *const *const u8, l: &Launch)`.
pub fn kernel(prog: &crate::lower::Program, k: &crate::vector::Kernel, w: u32) -> R<String> {
    crate::rsa::kernel_for(prog, k, w, Target::Neon)
}

/// The operations of each lane's 64 bits in kernel `k`'s Rust of groups of one SIMD group of `w` lanes
/// (`kernel_group`): each `site: function: operation`, once. Vector code holds a 64-bit lane in two registers' halves,
/// so each is two or more operations of 32 bits, a carry between them, and twice the registers: a compiler's warning.
pub fn wide_ops(prog: &crate::lower::Program, k: &crate::vector::Kernel, w: u32) -> R<Vec<String>> {
    Ok(emit(prog, k, w, Target::Neon, true, &Joins::default(), false, &mut None)?.2)
}

/// The Rust of kernel `k` for groups of one SIMD group of `w` threads (4, 8, 16 or 32: `UKL_SIMD_WIDTH`, which `k`
/// was vectorized at), each group one chunk of `w` lanes: its barriers, anywhere (in a loop, a branch every thread
/// takes, a called function), are met in step, and its SIMD groups' operations are the chunk's. A launch of other
/// groups is refused where it runs.
pub fn kernel_group(prog: &crate::lower::Program, k: &crate::vector::Kernel, w: u32) -> R<String> {
    crate::rsa::kernel_for(prog, k, w, Target::Neon)
}

/// `kernel_group`'s Rust, each function written once for its calls (`Em::joins`) of the shapes `seed` joined with
/// this kernel's calls' (other kernels', so their instances are one), those shapes, and its 64-bit lane operations
/// (`wide_ops`), for target `t`. A refusal names, in `failed`, the function whose instance it is of.
pub fn kernel_group_joined(prog: &crate::lower::Program, k: &crate::vector::Kernel, w: u32, t: Target, seed: &Joins, failed: &mut Option<String>) -> R<(String, Joins, Vec<String>)> {
    emit(prog, k, w, t, true, seed, true, failed)
}

#[allow(clippy::too_many_arguments)]
fn emit(prog: &crate::lower::Program, k: &crate::vector::Kernel, w: u32, t: Target, one: bool, seed: &Joins, sharing: bool, failed: &mut Option<String>) -> R<(String, Joins, Vec<String>)> {
    if !matches!(w, 4 | 8 | 16 | 32) {
        return err(format!("{w} lanes: 4, 8, 16 or 32"));
    }
    // A value is whole registers of the target's: never part of one (a group of 8 on AVX-512 would be half a zmm).
    if w < t.lanes() {
        return err(format!("{w} lanes on {t:?}, whose registers are {} lanes", t.lanes()));
    }
    let v = View::new(&k.tape);
    let mut bodies = HashMap::new();
    for i in 0..v.len() {
        if v.kind(i) == Kind::Body {
            bodies.insert(v.w(i, 0), i);
        }
    }
    let mut e = Em { data: prog.data(), lib: prog.library().to_vec(), called: prog.funcs.iter().map(|f| f.called).collect(), names: prog.funcs.iter().map(|f| f.name.clone()).collect(), v, w, p: w / t.lanes(), t, l: t.lanes(), bodies, lanes: HashMap::new(), iotas: Default::default(), refs: HashMap::new(), structs: HashMap::new(), mems: HashMap::new(), mem_one: HashSet::new(), state_aliases: HashMap::new(), runs: HashMap::new(), lane_conds: Default::default(), shadows: Default::default(), shadow_fail: false, mask_exits: Vec::new(), fn_exits: 0, iota_params: HashMap::new(), wants: HashMap::new(), params: Default::default(), seen: Default::default(), insts: BTreeMap::new(), rets: HashMap::new(), top: 0, hoisted: HashMap::new(), memo: Vec::new(), valid: Vec::new(), writes: Vec::new(), disjoint: Default::default(), written: Some(Default::default()), aliases: Default::default(), arrays: HashMap::new(), risky: false, risky_insts: Default::default(), spec: Vec::new(), spec_fail: false, store_at: None, again: true, addressed: Default::default(), out: String::new(), ind: 0, n: 0, vars: BTreeMap::new(), shared: None, sub: None, pending: None, one, unaliased: HashSet::new(), joined: HashMap::new(), cur: None, sharing, wide: HashSet::new(), narrow: HashSet::new(), mw: w, sites: prog.sites.clone(), site: None, wide_ops: Default::default(), cold: prog.funcs.iter().map(|f| f.cold).collect(), one_side: false, one_lane: HashSet::new() };
    // A4/P12: Target-aware register pressure narrowing (`narrow_calls_for` respects each target's
    // actual register file count & vector width: AVX-512 32x16, AVX2 16x8, NEON/SVE2 32x4).
    if sharing && w == 32 && matches!(t, Target::Neon | Target::Sve2 | Target::Avx2 | Target::Avx512) {
        e.narrow = narrow_calls_for(prog, &k.tape, t);
    }
    // Each tape function's source function's name (its body's `w1`): the tape numbers its functions its own way.
    let tape_names: HashMap<u32, String> = e.bodies.iter().filter_map(|(&id, &b)| Some((id, prog.funcs.get(e.v.w(b, 1) as usize)?.name.clone()))).collect();
    for (id, name) in &tape_names {
        for one in [false, true] {
            if let Some(j) = seed.0.get(&(name.clone(), one)) {
                e.joined.insert((*id, one), j.clone());
            }
        }
    }
    if !e.v.is_empty() && e.v.kind(0) == Kind::Func && e.v.w(0, 2) > 0 {
        e.shared = Some(e.v.w(0, 4));
    }
    // Each pass finds lanes the one before did not (a variable written a lane's value, or apart); until none. A
    // pass finds at least a function's instances a call deeper than the last's (format 16's parent read, through
    // its slot, its array's value and column, the window load: 17 passes; the delta operations' sketch: 83).
    let mut refused = None;
    for _ in 0..256 {
        if !e.again {
            break;
        }
        e.again = false;
        e.addressed.clear();
        e.out.clear();
        e.n = 0;
        e.seen.clear();
        e.writes.clear();
        e.pending = None;
        e.wide_ops.clear();
        e.site = None;
        e.one_lane.clear();
        e.one_side = false;
        // Where the last pass stopped, if a refusal ended it: nothing of it goes on.
        e.ind = 0;
        e.memo.clear();
        e.valid.clear();
        e.sub = None;
        // A pass that learned something (`again`) and then refused a statement: the refusal may be of what it learned
        // too late in it to apply (a structure found to need its fields after a statement read it whole). The next
        // pass applies it; a refusal that stays is the last pass's.
        match e.module(&k.name) {
            Err(x) if e.again => {
                refused = Some(x);
                continue;
            }
            Err(x) => {
                *failed = e.cur.and_then(|id| tape_names.get(&id)).cloned();
                return Err(x);
            }
            Ok(()) => {}
        }
        refused = None;
        // The buffers only their own threads write: none written where the writes' buffer is not known.
        let mut d: std::collections::BTreeSet<u32> = e.writes.iter().filter_map(|w| w.0).collect();
        if e.writes.iter().any(|w| w.0.is_none()) {
            d.clear();
        }
        let written = (!e.writes.iter().any(|w| w.0.is_none())).then(|| e.writes.iter().filter_map(|w| w.0).collect());
        if written != e.written {
            e.written = written;
            e.again = true;
        }
        d.retain(|k| e.writes.iter().all(|w| w.0 != Some(*k) || w.1));
        if d != e.disjoint {
            e.disjoint = d;
            e.again = true;
        }
        if e.seen != e.params {
            e.params = std::mem::take(&mut e.seen);
            e.again = true;
        }
    }
    if let Some(x) = refused {
        *failed = e.cur.and_then(|id| tape_names.get(&id)).cloned();
        return Err(x);
    }
    if e.again {
        let named = if e.addressed.is_empty() { String::new() } else { format!(" (the address taken of {}: a parameter's? copy it into a local first)", e.addressed.iter().cloned().collect::<Vec<_>>().join(", ")) };
        return err(format!("the variables' lanes did not settle{named}"));
    }
    if let Some(p) = e.pending.take() {
        return err(p);
    }
    // The calls at `NARROW` lanes are NEON's two registers (`Em::narrow`): another target's module has none.
    let out = merge_instances(&tidy(&typed(&fold(&std::mem::take(&mut e.out)), e.p, e.sharing && e.w == 32 && e.t == Target::Neon)));
    // Its arguments named and typed as its source declares them (`sig`).
    let out = crate::sig::apply(&out, prog, &k.name);
    let mut joins = Joins::default();
    for ((id, one), j) in &e.joined {
        if let Some(name) = tape_names.get(id) {
            joins.join(&Joins([((name.clone(), *one), j.clone())].into_iter().collect()));
        }
    }
    let wide = e.wide_ops.iter().map(|(f, site, op)| format!("{}: {f}: {op}", if site.is_empty() { "?" } else { site })).collect();
    Ok((split_phases(&out), joins, wide))
}

/// A module's text as target `t` compiles it (decision 0747): NEON's as written; another target's with its registers'
/// types the module's names (`uint32x4_t` its `Reg`, `int32x4_t` `RegI`, `uint32x4x2_t` `Reg2`), and each function
/// at the module's top level not always inlined compiled with the target's features (`#[target_feature]`, which
/// rustc refuses with `#[inline(always)]`: those take their callers').
pub fn for_target(text: &str, t: Target) -> String {
    if t == Target::Neon {
        return text.to_string();
    }
    let features = t.features();
    let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let mut o = String::with_capacity(text.len() + text.len() / 16);
    let mut always = false;
    for line in text.split_inclusive('\n') {
        // Only an `unsafe fn`: a safe one of a target's features is no `fn` pointer (`mod.rs`'s `kernels` is one).
        let fun = ["unsafe fn ", "pub unsafe fn ", "pub(super) unsafe fn ", "unsafe extern \"C\" fn ", "pub(super) unsafe extern \"C\" fn "].iter().any(|f| line.starts_with(f));
        if let Some(features) = features
            && fun
            && !always
        {
            o.push_str(&format!("#[target_feature(enable = \"{features}\")]\n"));
        }
        if line.starts_with("#[") {
            always |= line.starts_with("#[inline(always)]");
        } else if !line.starts_with("///") {
            always = false;
        }
        // The registers' types, as whole words.
        let mut rest = line;
        while !rest.is_empty() {
            let at = ["uint32x4x2_t", "uint32x4_t", "int32x4_t"].iter().filter_map(|n| rest.find(n).map(|k| (k, *n))).min();
            let Some((k, n)) = at else {
                o.push_str(rest);
                break;
            };
            let b = rest.as_bytes();
            let whole = (k == 0 || !ident(b[k - 1])) && b.get(k + n.len()).is_none_or(|&c| !ident(c));
            o.push_str(&rest[..k]);
            o.push_str(if !whole { n } else if n == "uint32x4_t" { t.reg() } else if n == "int32x4_t" { "RegI" } else { "Reg2" });
            rest = &rest[k + n.len()..];
        }
    }
    o
}

/// The widths whose prelude on NEON is `rerail_ukl_lanes::neon`'s (`neon_prelude`), which a kernel's Rust at one of them
/// reads (`use rerail_ukl_lanes::neon::w{w}::*`), not writing it.
pub const NEON_WIDTHS: [u32; 4] = [4, 8, 16, 32];

/// The prelude of every kernel's Rust at `w` lanes of NEON (`NEON_WIDTHS`), as `rerail_ukl_lanes::neon::w{w}`'s module:
/// the lanes' indexes, the registers' type and its operators, and the functions of masks, of lanes and of their
/// words (`helpers`); at 32 lanes those at `NARROW` lanes too and a chunk's (`narrow_prelude`, `chunk_prelude`), which
/// the calls of a shared kernel's functions of no cross-lane operation use. Its text is what `Em::module` wrote in each
/// kernel's module, by the same passes, each item public.
pub fn neon_prelude(w: u32) -> String {
    prelude(Target::Neon, w)
}

/// The prelude of every kernel's Rust at `w` lanes of target `t` (`Target::widths`), as rerail-ukl-lanes'
/// `Target::prelude_module`: NEON's as `neon_prelude` says; another target's the same items, of its registers, each
/// function not always inlined compiled with its features (`for_target`).
pub fn prelude(t: Target, w: u32) -> String {
    let p = w / t.lanes();
    let narrow = w == 32 && t == Target::Neon;
    let mut text = format!("{}

{}
", lane_const(t.lanes(), p), helpers(t, p, true).trim_end());
    if narrow {
        text.push_str(narrow_prelude().trim_end());
        text.push('\n');
        text.push_str(chunk_prelude().trim_end());
        text.push('\n');
    }
    let body = merge_instances(&tidy(&typed(&fold(&text), p, narrow)));
    let public: String = body
        .split_inclusive('\n')
        .map(|l| {
            let l = l.replace("pub(super) ", "pub ");
            if ["unsafe fn ", "const ", "static ", "fn "].iter().any(|f| l.starts_with(f)) { format!("pub {l}") } else { l }
        })
        .collect();
    let (name, ops, public) = match t {
        Target::Neon => ("NEON", "core::arch::aarch64::*", public),
        Target::Avx2 => ("AVX2", "crate::x86::avx2::*", for_target(&public, t)),
        Target::Avx512 => ("AVX-512", "crate::x86::avx512::*", for_target(&public, t)),
        Target::Wasm => ("wasm SIMD", "crate::wasm::simd128::*", for_target(&public, t)),
        Target::Sve2 => ("SVE2", "crate::sve2::sve2::*", for_target(&public, t)),
        Target::Scalar => ("scalar", "crate::scalar::ops::*", for_target(&public, t)),
    };
    format!(
        "//! The prelude of every kernel's Rust at {w} lanes on {name} ({p} registers a value), written by rerail-ukl-vec's Rust\n\
         //! (`rs::prelude`): do not edit; `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _checked_in_one` writes it again.\n\n\
         #![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]\n\n\
         use {ops};\n\n{public}"
    )
}

/// The lanes' indexes, `LANE`: register `r`'s lanes `l * r..l * (r + 1)`, `l` a register's (`Target::lanes`).
fn lane_const(l: u32, p: u32) -> String {
    let rows: Vec<String> = (0..p).map(|r| format!("[{}]", (l * r..l * (r + 1)).map(|j| j.to_string()).collect::<Vec<_>>().join(", "))).collect();
    format!("/// Lane `j`'s index in its register's `j`: `[0, 1, 2, 3]`, then `[4, 5, 6, 7]`, ...: a chunk's lanes.\nconst LANE: [[u32; {l}]; {p}] = [{}];", rows.join(", "))
}

/// The prelude's functions at `p` registers of target `t`: of masks, of lanes' values (`each_prelude`, with `generic`
/// its functions of no width too: those of a register, over the registers, and the zero), and of their words.
fn helpers(t: Target, p: u32, generic: bool) -> String {
    let l = t.lanes();
    let mut o = String::new();
    let mut line = |s: String| {
        o.push_str(&s);
        o.push('\n');
    };
    line("/// Whether a lane of mask `k` is on: a comparison of its bits, which the compiler folds where it knows `k`.".to_string());
    line("#[inline(always)]".to_string());
    line(format!("unsafe fn any(k: &[uint32x4_t; {p}]) -> bool {{"));
    let (any, all) = match t {
        Target::Neon => ("core::mem::transmute::<uint32x4_t, u128>(x) != 0", "core::mem::transmute::<uint32x4_t, u128>(x) == u128::MAX"),
        // Wasm's own tests of a register (`v128.any_true`, `i32x4.all_true`).
        Target::Wasm => ("v128_any_true(x)", "i32x4_all_true(x)"),
        // AVX-512 native k-mask tests (`vptestmd` / `vpmovd2m`, P10) avoiding horizontal reductions.
        Target::Avx512 => ("vanyq_u32(x)", "vallq_u32(x)"),
        Target::Scalar => ("x != 0", "x == u32::MAX"),
        _ => ("vmaxvq_u32(x) != 0", "vminvq_u32(x) == u32::MAX"),
    };
    line(format!("    let mut x = k[0];\n    for r in 1..{p} {{\n        x = vorrq_u32(x, k[r]);\n    }}\n    {any}"));
    line("}".to_string());
    line("".to_string());
    line("/// Whether every lane of mask `k` is on, the same way.".to_string());
    line("#[inline(always)]".to_string());
    line(format!("unsafe fn all(k: &[uint32x4_t; {p}]) -> bool {{"));
    line(format!("    let mut x = k[0];\n    for r in 1..{p} {{\n        x = vandq_u32(x, k[r]);\n    }}\n    {all}"));
    line("}".to_string());
    line("".to_string());
    line("/// Mask `k`'s lanes as bits, lane `j` bit `j`.".to_string());
    line("#[inline(always)]".to_string());
    line(format!("unsafe fn bits(k: &[uint32x4_t; {p}]) -> u32 {{"));
    if t == Target::Neon && p == 8 {
        // P10: Fast 32-lane NEON ballot via vuzp1 narrowing + pairwise vpaddq_u8 bit-pack
        // (eliminates 8 horizontal vaddvq_u32 stalls and 8 scalar shifts/ORs).
        line(
            "    let u0 = vuzp1q_u16(vreinterpretq_u16_u32(k[0]), vreinterpretq_u16_u32(k[1]));\n\
                 let u1 = vuzp1q_u16(vreinterpretq_u16_u32(k[2]), vreinterpretq_u16_u32(k[3]));\n\
                 let u2 = vuzp1q_u16(vreinterpretq_u16_u32(k[4]), vreinterpretq_u16_u32(k[5]));\n\
                 let u3 = vuzp1q_u16(vreinterpretq_u16_u32(k[6]), vreinterpretq_u16_u32(k[7]));\n\
                 let b0 = vuzp1q_u8(vreinterpretq_u8_u16(u0), vreinterpretq_u8_u16(u1));\n\
                 let b1 = vuzp1q_u8(vreinterpretq_u8_u16(u2), vreinterpretq_u8_u16(u3));\n\
                 let w = vld1q_u8([1u8, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128].as_ptr());\n\
                 let p0 = vpaddq_u8(vandq_u8(b0, w), vandq_u8(b1, w));\n\
                 let p1 = vpaddq_u8(p0, p0);\n\
                 let p2 = vpaddq_u8(p1, p1);\n\
                 vgetq_lane_u32(vreinterpretq_u32_u8(p2), 0)"
                .to_string(),
        );
    } else if t == Target::Neon && p == 4 {
        // Fast 16-lane NEON ballot via vuzp1 narrowing + pairwise vpaddq_u8 bit-pack
        // (eliminates 4 horizontal vaddvq_u32 stalls and 4 NEON->GPR transfers).
        line(
            "    let u0 = vuzp1q_u16(vreinterpretq_u16_u32(k[0]), vreinterpretq_u16_u32(k[1]));\n\
                 let u1 = vuzp1q_u16(vreinterpretq_u16_u32(k[2]), vreinterpretq_u16_u32(k[3]));\n\
                 let b0 = vuzp1q_u8(vreinterpretq_u8_u16(u0), vreinterpretq_u8_u16(u1));\n\
                 let w = vld1q_u8([1u8, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128].as_ptr());\n\
                 let m = vandq_u8(b0, w);\n\
                 let p0 = vpaddq_u8(m, m);\n\
                 let p1 = vpaddq_u8(p0, p0);\n\
                 let p2 = vpaddq_u8(p1, p1);\n\
                 vgetq_lane_u16(vreinterpretq_u16_u8(p2), 0) as u32"
                .to_string(),
        );
    } else if t == Target::Neon && p == 2 {
        // Fast 8-lane NEON ballot via single vuzp1 + vaddvq_u16 (1 NEON->GPR transfer instead of 2).
        line(
            "    let u0 = vuzp1q_u16(vreinterpretq_u16_u32(k[0]), vreinterpretq_u16_u32(k[1]));\n\
                 let w = vld1q_u16([1u16, 2, 4, 8, 16, 32, 64, 128].as_ptr());\n\
                 vaddvq_u16(vandq_u16(u0, w)) as u32"
                .to_string(),
        );
    } else if t == Target::Neon {
        line(format!("    let w = vld1q_u32([1u32, 2, 4, 8].as_ptr());\n    let mut b = 0u32;\n    for r in 0..{p} {{\n        b |= vaddvq_u32(vandq_u32(k[r], w)) << (4 * r);\n    }}\n    b"));
    } else {
        // The target's own: a register's lanes' top bits (`vmaskq_u32`, the module's).
        line(format!("    let mut b = 0u32;\n    for r in 0..{p} {{\n        b |= vmaskq_u32(k[r]) << ({l} * r);\n    }}\n    b"));
    }
    line("}".to_string());
    line("".to_string());
    line("/// The largest and the least of the lanes of `a`; the largest of those mask `k` has on (0 for one off).".to_string());
    line(format!("#[inline(always)]\nunsafe fn maxv(a: &[uint32x4_t; {p}]) -> u32 {{\n    let mut m = a[0];\n    for r in 1..{p} {{\n        m = vmaxq_u32(m, a[r]);\n    }}\n    vmaxvq_u32(m)\n}}"));
    line(format!("#[inline(always)]\nunsafe fn minv(a: &[uint32x4_t; {p}]) -> u32 {{\n    let mut m = a[0];\n    for r in 1..{p} {{\n        m = vminq_u32(m, a[r]);\n    }}\n    vminvq_u32(m)\n}}"));
    line(format!("#[inline(always)]\nunsafe fn maxv_on(k: &[uint32x4_t; {p}], a: &[uint32x4_t; {p}]) -> u32 {{\n    let mut m = vandq_u32(k[0], a[0]);\n    for r in 1..{p} {{\n        m = vmaxq_u32(m, vandq_u32(k[r], a[r]));\n    }}\n    vmaxvq_u32(m)\n}}"));
    line("".to_string());
    line(each_prelude(t, p, generic).trim_end().to_string());
    line("/// Registers' lanes as words, and words as registers' lanes.".to_string());
    for n in [p, 2 * p] {
        for (name, from, to) in [("words", format!("[uint32x4_t; {n}]"), format!("[u32; {}]", l * n)), ("regs", format!("[u32; {}]", l * n), format!("[uint32x4_t; {n}]"))] {
            line(format!("#[inline(always)]\nunsafe fn {name}{n}(a: {from}) -> {to} {{\n    core::mem::transmute::<{from}, {to}>(a)\n}}"));
        }
    }
    o
}

/// The functions of kernel tape `tape` whose calls run their instances at `t.narrow_width()` lanes
/// (`Em::narrow`): those of no cross-lane operation, nor an atomic once for the group, there or in
/// a function they call (`ssa::Func::cross`), whose code (theirs and their callees') costs a lane
/// less at `t.narrow_width()` than at 32 (`pressure::lane_cost`, parameterized by `t.reg_files()`
/// and `t.lanes()`, P12).
pub fn narrow_calls_for(prog: &crate::lower::Program, tape: &crate::k::Tape, t: Target) -> HashSet<u32> {
    let names = |f: u32| prog.funcs.get(f as usize).map_or_else(|| "kernel".to_string(), |f| f.name.clone());
    let Ok(ssa) = crate::ssa::build(tape, prog.data(), &names, &|_| true) else { return HashSet::new() };
    let ps = crate::pressure::of(&ssa);
    let files = t.reg_files();
    // Scale pressure widths to account for targets with wider vector registers (AVX2=8, AVX-512=16):
    // `pressure::of` counts 4-lane (NEON) register chunks, so a 32-lane value on AVX-512 (16 lanes/reg)
    // uses the same number of vector registers (2) as an 8-lane value on NEON (4 lanes/reg).
    let lane_scale = (t.lanes() / 4).max(1);
    let at = |w: u32| {
        let eff = (w / lane_scale).max(4);
        crate::pressure::WIDTHS.iter().position(|&x| x == eff).expect("a width")
    };
    let nw = t.narrow_width();
    let (kn, k32) = (at(nw), at(32));
    let cost = |f: usize, k: usize| -> f64 {
        let (mut seen, mut stack, mut c) = (HashSet::new(), vec![f], 0.0);
        while let Some(g) = stack.pop() {
            if seen.insert(g) {
                c += crate::pressure::lane_cost(std::slice::from_ref(&ps[g]), k, files);
                stack.extend(ps[g].across.iter().map(|a| a.0 as usize));
            }
        }
        c
    };
    let mut out = HashSet::new();
    let why = std::env::var_os("RERAIL_RS_NARROW").is_some();
    // The vector tape's functions (not their uniform-pointer or site versions, `Ssa::versions`), each its body's.
    for (f, func) in ssa.funcs.iter().enumerate().skip(1) {
        if ssa.versions[f] as usize != f {
            continue;
        }
        let (at_n, at32) = (cost(f, kn), cost(f, k32));
        let narrow = !func.cross && at_n < at32;
        if narrow {
            out.insert(func.tape_body);
        }
        if why {
            eprintln!("NARROW [{t:?}] {} cross {} at {nw} {at_n:.1} at 32 {at32:.1}{}", func.name, func.cross, if narrow { " narrow" } else { "" });
        }
    }
    out
}

#[allow(dead_code)]
fn narrow_calls(prog: &crate::lower::Program, tape: &crate::k::Tape) -> HashSet<u32> {
    narrow_calls_for(prog, tape, Target::Neon)
}

/// The width of a call of a function of no cross-lane operation that runs its instance a chunk at a time (`Em::narrow`).
const NARROW: u32 = 8;

/// The prelude at `NARROW` lanes, its names `_n`'s (`narrow_names`): its lanes, and the functions of a width
/// (`helpers`'), not those of none, which are the module's own.
fn narrow_prelude() -> String {
    let text = narrow_text();
    narrow_names(&text, &text)
}

/// The prelude at `NARROW` lanes, its names its own (`narrow_prelude`).
fn narrow_text() -> String {
    let p = NARROW / 4;
    let lane: Vec<String> = (0..p).map(|r| format!("[{}, {}, {}, {}]", 4 * r, 4 * r + 1, 4 * r + 2, 4 * r + 3)).collect();
    format!("/// The prelude at {NARROW} lanes, for a call that runs a chunk of {NARROW} at a time.\nconst LANE: [[u32; 4]; {p}] = [{}];\n{}", lane.join(", "), helpers(Target::Neon, p, false))
}

/// `text` with each name the prelude at `NARROW` lanes (`prelude`) defines (`fn`, `const`) its `_n`'s (a constant's
/// `_N`), where it is not a method's or a path's, but those of registers' words.
fn narrow_names(text: &str, prelude: &str) -> String {
    let defined: HashSet<&str> = prelude
        .lines()
        .filter_map(|l| l.strip_prefix("unsafe fn ").or_else(|| l.strip_prefix("unsafe extern \"C\" fn ")).or_else(|| l.strip_prefix("const ")))
        .map(|l| &l[..l.bytes().take_while(|c| c.is_ascii_alphanumeric() || *c == b'_').count()])
        // Of the registers' words (`words2`, `regs4`), named by their count, not the module's: as a later pass writes them.
        .filter(|n| !n.starts_with("words") && !n.starts_with("regs"))
        .collect();
    let b = text.as_bytes();
    let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let mut r = String::with_capacity(text.len() + 64);
    let (mut i, mut copied) = (0, 0);
    while i < b.len() {
        if ident(b[i]) && (i == 0 || !ident(b[i - 1])) {
            let mut j = i;
            while j < b.len() && ident(b[j]) {
                j += 1;
            }
            let after_path = i > 0 && (b[i - 1] == b'.' || (i > 1 && &text[i - 2..i] == "::"));
            if !after_path && defined.contains(&text[i..j]) {
                r.push_str(&text[copied..j]);
                // A constant's name stays upper case (`LANE_N`).
                r.push_str(if text[i..j].bytes().all(|c| !c.is_ascii_lowercase()) { "_N" } else { "_n" });
                copied = j;
            }
            i = j;
        } else {
            i += 1;
        }
    }
    r.push_str(&text[copied..]);
    r
}

/// Build an `R<n>` value without `core::array::from_fn`: `core::array::try_from_fn` is `#[inline]`
/// (not `#[inline(always)]`) and compiled without target features such as `avx512f`, so LLVM refuses
/// to inline it inside large AVX-512 kernels and emits out-of-line calls that spill live ZMM registers.
fn loop_regs(n: &str, body: &str) -> String {
    if n == "1" {
        format!("R([{{ let r = 0usize; {body} }}])")
    } else {
        format!("{{ let mut _o = R([Z; {n}]); let mut r = 0usize; while r < {n} {{ _o.0[r] = {body}; r += 1; }} _o }}")
    }
}

/// The prelude's functions of a call at `NARROW` lanes (`Em::call`): chunk `c`'s registers of a value of 32 lanes (`n32`)
/// or of 64-bit lanes (`n64`, its halves'), and the chunks' values joined (`j32`, `j64`).
fn chunk_prelude() -> String {
    let (p, n) = (8, NARROW / 4);
    let c = 32 / NARROW;
    let q = 2 * p;
    let m = 2 * n;
    let n32_b = loop_regs(&n.to_string(), &format!("a[{n} * c + r]"));
    let n64_b = loop_regs(&m.to_string(), &format!("a[{n} * c + r % {n} + {p} * (r / {n})]"));
    let j32_b = loop_regs(&p.to_string(), &format!("a[r / {n}][r % {n}]"));
    let j64_b = loop_regs(&q.to_string(), &format!("a[r % {p} / {n}][r % {n} + {n} * (r / {p})]"));
    format!(
        "/// Chunk `c`'s registers of a value, at {NARROW} lanes; the chunks' values joined.\n\
         #[inline(always)]\nunsafe fn n32(a: [uint32x4_t; {p}], c: usize) -> [uint32x4_t; {n}] {{\n\t{n32_b}\n}}\n\
         #[inline(always)]\nunsafe fn n64(a: [uint32x4_t; {q}], c: usize) -> [uint32x4_t; {m}] {{\n\t{n64_b}\n}}\n\
         #[inline(always)]\nunsafe fn j32(a: [[uint32x4_t; {n}]; {c}]) -> [uint32x4_t; {p}] {{\n\t{j32_b}\n}}\n\
         #[inline(always)]\nunsafe fn j64(a: [[uint32x4_t; {m}]; {c}]) -> [uint32x4_t; {q}] {{\n\t{j64_b}\n}}\n"
    )
}

/// The operations over the registers that are `R`'s operators (`typed`): each register's bitwise ones (of any
/// count), and each lane's arithmetic, a 32-bit lane's of `p` registers (`add_r`) and a 64-bit one's of `2p`
/// (`add64`); `mvn_r` is `!`.
const OPERATORS: [(&str, &str); 13] = [("and_r", "&"), ("orr_r", "|"), ("eor_r", "^"), ("bic_r", "& !"), ("add_r", "+"), ("sub_r", "-"), ("mul_r", "*"), ("add64", "+"), ("sub64", "-"), ("mul64", "*"), ("add64_n", "+"), ("sub64_n", "-"), ("mul64_n", "*")];

/// `out`, a module's text, with its arrays of registers (`[uint32x4_t; n]`) the prelude's type `R<n>` (`r_type`):
/// each value made of registers (`core::array::from_fn(|r| ...)`, a list or a repeat of them) one, the zeros of `p`
/// and `2p` registers `Z{p}` and `Z{2p}`, and each operation of `OPERATORS` its operator.
fn typed(out: &str, p: u32, narrow: bool) -> String {
    let np = if narrow { NARROW / 4 } else { p };
    let mut o = String::with_capacity(out.len());
    for line in out.split_inclusive('\n') {
        let t = line.trim_start();
        if t.starts_with("//") {
            o.push_str(line);
            continue;
        }
        o.push_str(&raw_registers(&operators(&regs_made(&retype(line), p, np))));
        if t.starts_with("const LANE: ") {
            o.push_str(&r_type(p, narrow));
        }
    }
    o
}

/// The prelude's type of registers `R`, its operators, and its zeros of `p` and of `2p` registers; with `narrow`, of
/// `NARROW` lanes' too (`narrow_prelude`).
fn r_type(p: u32, narrow: bool) -> String {
    let q = 2 * p;
    let mut o = format!(
        "\n/// Registers: a value's lanes, `{p}` of them each lane's 32 bits, `{q}` each lane's 64 (its low halves, then its high).\n\
         /// `&`, `|`, `^` and `!` are each register's; `+`, `-` and `*` each lane's.\n\
         #[derive(Clone, Copy)]\n#[repr(transparent)]\npub(super) struct R<const K: usize>(pub(super) [uint32x4_t; K]);\n\
         impl<const K: usize> core::ops::Deref for R<K> {{\n\ttype Target = [uint32x4_t; K];\n\t#[inline(always)]\n\tfn deref(&self) -> &[uint32x4_t; K] {{\n\t\t&self.0\n\t}}\n}}\n\
         impl<const K: usize> core::ops::DerefMut for R<K> {{\n\t#[inline(always)]\n\tfn deref_mut(&mut self) -> &mut [uint32x4_t; K] {{\n\t\t&mut self.0\n\t}}\n}}\n\
         impl<const K: usize> core::ops::Not for R<K> {{\n\ttype Output = R<K>;\n\t#[inline(always)]\n\tfn not(self) -> R<K> {{\n\t\tunsafe {{ let mut _o = R([Z; K]); let mut r = 0usize; while r < K {{ _o.0[r] = vmvnq_u32(self.0[r]); r += 1; }} _o }}\n\t}}\n}}\n"
    );
    for (tr, f, op) in [("BitAnd", "bitand", "vandq_u32"), ("BitOr", "bitor", "vorrq_u32"), ("BitXor", "bitxor", "veorq_u32")] {
        o.push_str(&format!("impl<const K: usize> core::ops::{tr} for R<K> {{\n\ttype Output = R<K>;\n\t#[inline(always)]\n\tfn {f}(self, b: R<K>) -> R<K> {{\n\t\tunsafe {{ let mut _o = R([Z; K]); let mut r = 0usize; while r < K {{ _o.0[r] = {op}(self.0[r], b.0[r]); r += 1; }} _o }}\n\t}}\n}}\n"));
    }
    let np = NARROW / 4;
    for (n, sfx) in [(p, "_r"), (q, "64")].into_iter().chain([(np, "_r"), (2 * np, "64_n")].into_iter().filter(|_| narrow)) {
        for (tr, f, h) in [("Add", "add", "add"), ("Sub", "sub", "sub"), ("Mul", "mul", "mul")] {
            o.push_str(&format!("impl core::ops::{tr} for R<{n}> {{\n\ttype Output = R<{n}>;\n\t#[inline(always)]\n\tfn {f}(self, b: R<{n}>) -> R<{n}> {{\n\t\tunsafe {{ {h}{sfx}(self, b) }}\n\t}}\n}}\n"));
        }
    }
    for n in [p, q].into_iter().chain([np, 2 * np].into_iter().filter(|_| narrow)) {
        o.push_str(&format!("const Z{n}: R<{n}> = R([Z; {n}]);\n"));
    }
    o
}

/// Line `s` with each register of a place through a raw pointer (`(*(x as *mut [R<n>; m]))[i][r]`, `(*(x as *mut
/// R<n>))[r]`) read through `R`'s field (`[i].0[r]`, `.0[r]`): an array's own index, where `R`'s `Deref` would take a
/// reference to the pointer's target implicitly (rustc's `dangerous_implicit_autorefs`, an error).
fn raw_registers(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    let mut at = 0;
    while let Some(k) = s[at..].find(" as *mut ") {
        let ty = at + k + " as *mut ".len();
        o.push_str(&s[at..ty]);
        at = ty;
        // The type: `[R<n>; m]` (an array of values, its element indexed first) or `R<n>`.
        let (array, rest) = if s[ty..].starts_with("[R<") {
            (true, s[ty..].find("]))").map(|e| ty + e + 3))
        } else if s[ty..].starts_with("R<") {
            (false, s[ty..].find(">))").map(|e| ty + e + 3))
        } else {
            continue;
        };
        let Some(mut end) = rest else { continue };
        if array {
            // The element's index.
            match s[end..].starts_with('[').then(|| closing(s, end)).flatten() {
                Some(c) => end = c + 1,
                None => continue,
            }
        }
        if s[end..].starts_with('[') {
            o.push_str(&s[ty..end]);
            o.push_str(".0");
            at = end;
        }
    }
    o.push_str(&s[at..]);
    o
}

/// Line `s` with each array type of registers (`[uint32x4_t; n]`, `n` a number or a generic's `N` or `M`) `R<n>`.
fn retype(s: &str) -> String {
    const T: &str = "[uint32x4_t; ";
    let mut o = String::with_capacity(s.len());
    let mut at = 0;
    while let Some(k) = s[at..].find(T) {
        let from = at + k + T.len();
        let n: &str = &s[from..from + s[from..].bytes().take_while(|c| c.is_ascii_alphanumeric()).count()];
        if s[from + n.len()..].starts_with(']') && (n.bytes().all(|c| c.is_ascii_digit()) && !n.is_empty() || n == "N" || n == "M") {
            o.push_str(&s[at..at + k]);
            o.push_str(&format!("R<{n}>"));
            at = from + n.len() + 1;
        } else {
            o.push_str(&s[at..from]);
            at = from;
        }
    }
    o.push_str(&s[at..]);
    o
}

/// The end (past its closing quote) of the string literal at `s[i]`.
fn string_end(s: &str, i: usize) -> usize {
    let b = s.as_bytes();
    let mut k = i + 1;
    while k < b.len() {
        match b[k] {
            b'\\' => k += 2,
            b'"' => return k + 1,
            _ => k += 1,
        }
    }
    b.len()
}

/// The index of the bracket that closes the one at `s[open]`, in `s` (outside its strings).
fn closing(s: &str, open: usize) -> Option<usize> {
    let b = s.as_bytes();
    let mut depth = 0i32;
    let mut k = open;
    while k < b.len() {
        match b[k] {
            b'"' => {
                k = string_end(s, k);
                continue;
            }
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(k);
                }
            }
            _ => {}
        }
        k += 1;
    }
    None
}

/// Whether expression `t` begins with a register: the zero `Z`, or a NEON operation whose value is one (not a
/// lanes' sum, largest or least, `vaddvq_u32`, nor one of signed lanes).
fn register_first(t: &str) -> bool {
    let t = t.trim_start();
    if let Some(r) = t.strip_prefix('Z') {
        return r.starts_with([';', ',', ']']);
    }
    let name = &t[..t.bytes().take_while(|c| c.is_ascii_alphanumeric() || *c == b'_').count()];
    let rest = &t[name.len()..];
    // A register of an array of them (`x[0]`), where a list's elements are each such a register or a NEON operation's.
    // A register of an array (`x[0]`) or a pair (`x.0`) of them, where each of a list's elements is one or a NEON operation's.
    let pick = |e: &str| {
        let n = e.bytes().take_while(|c| c.is_ascii_alphanumeric() || *c == b'_').count();
        let d = |x: &str| !x.is_empty() && x.bytes().all(|c| c.is_ascii_digit());
        n > 0 && !e.starts_with('v') && (e[n..].strip_prefix('[').and_then(|x| x.strip_suffix(']')).is_some_and(d) || e[n..].strip_prefix('.').is_some_and(d))
    };
    // A register of an array of arrays of them, by a pointer or not (`(*x)[i][0]`, `x[i][0]`).
    let nested = |e: &str| {
        let e = match e.strip_prefix("(*") {
            Some(r) => match r.find(')') {
                Some(c) if c > 0 && r[..c].bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') => &r[c + 1..],
                _ => return false,
            },
            None => &e[e.bytes().take_while(|c| c.is_ascii_alphanumeric() || *c == b'_').count()..],
        };
        let groups: Vec<&str> = e.strip_prefix('[').and_then(|x| x.strip_suffix(']')).map_or(Vec::new(), |x| x.split("][").collect());
        groups.len() >= 2 && groups.iter().all(|g| !g.is_empty() && g.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')) && groups.last().is_some_and(|g| g.bytes().all(|c| c.is_ascii_digit()))
    };
    // A register of a place through a raw pointer (`(*(x as *mut R<n>))[0]`, `raw_registers`' form).
    let raw = |e: &str| {
        e.starts_with("(*(")
            && closing(e, 0).is_some_and(|c| {
                e[..c].contains(" as *mut R<") && e[c + 1..].strip_prefix('[').and_then(|x| x.strip_suffix(']')).is_some_and(|x| !x.is_empty() && x.bytes().all(|b| b.is_ascii_digit()))
            })
    };
    if t.starts_with("(*") {
        let list = &t[..closing(&format!("[{t}"), 0).map_or(t.len(), |e| e - 1)];
        return top_args(list).iter().all(|e| nested(e) || raw(e));
    }
    if !name.is_empty() && !name.starts_with('v') && (rest.starts_with('[') || rest.starts_with('.')) {
        let list = &t[..closing(&format!("[{t}"), 0).map_or(t.len(), |e| e - 1)];
        return top_args(list).iter().all(|e| pick(e) || (!e.starts_with('v') && nested(e)) || (e.starts_with('v') && register_first(e)));
    }
    name.starts_with('v')
        && (rest.starts_with('(') || rest.starts_with("::<"))
        && ((name.ends_with("q_u32") && !name.ends_with("vq_u32")) || name.ends_with("q_n_u32") || name.starts_with("vreinterpretq_u32_") || name.starts_with("vmovl_") || (name.starts_with("vc") && name.ends_with("q_s32")))
}

/// Expression text `s` with each value made of registers an `R`: `core::array::from_fn(|r| ...)`, and a list or a
/// repeat of registers (`[vandq_u32(a[0], b[0]), ...]`, `[Z; n]`; of `p` and `2p` zeros `Z{p}`, `Z{2p}`).
fn regs_made(s: &str, p: u32, np: u32) -> String {
    const F: &str = "core::array::from_fn(|r| ";
    let b = s.as_bytes();
    let mut o = String::with_capacity(s.len() + 16);
    let (mut i, mut copied) = (0, 0);
    while i < b.len() {
        if b[i] == b'"' {
            i = string_end(s, i);
            continue;
        }
        let word = i > 0 && (b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_' || b[i - 1] == b':');
        if !word && s[i..].starts_with(F) {
            let open = i + F.len() - "|r| ".len() - 1;
            if let Some(end) = closing(s, open) {
                o.push_str(&s[copied..i]);
                o.push_str(&format!("R(core::array::from_fn(|r| {}))", regs_made(&s[open + 1 + "|r| ".len()..end], p, np)));
                i = end + 1;
                copied = i;
                continue;
            }
        }
        if b[i] == b'[' {
            let before = s[..i].trim_end();
            let keyword = ["return", "break", "in", "else"].iter().any(|k| before.strip_suffix(k).is_some_and(|r| !r.ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_')));
            let index = !keyword && before.as_bytes().last().is_some_and(|&c| c.is_ascii_alphanumeric() || c == b'_' || c == b']' || c == b')');
            if !index
                && !before.ends_with("R(")
                && register_first(&s[i + 1..])
                && let Some(end) = closing(s, i)
            {
                let inner = &s[i + 1..end];
                o.push_str(&s[copied..i]);
                let zero = ["Z; ", "vdupq_n_u32(0); ", "vdupq_n_u32(0u32); "].iter().find_map(|z| inner.strip_prefix(z)).filter(|n| [p, 2 * p, np, 2 * np].iter().any(|z| *n == z.to_string()));
                if let Some(n) = zero {
                    o.push_str(&format!("Z{n}"));
                } else {
                    o.push_str(&format!("R([{}])", regs_made(inner, p, np)));
                }
                i = end + 1;
                copied = i;
                continue;
            }
        }
        i += 1;
    }
    o.push_str(&s[copied..]);
    o
}

/// Expression text `s`'s operands split at its top's commas.
fn top_args(s: &str) -> Vec<&str> {
    let b = s.as_bytes();
    let (mut depth, mut from, mut out) = (0i32, 0, Vec::new());
    let mut k = 0;
    while k < b.len() {
        match b[k] {
            b'"' => {
                k = string_end(s, k);
                continue;
            }
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            b',' if depth == 0 => {
                out.push(s[from..k].trim());
                from = k + 1;
            }
            _ => {}
        }
        k += 1;
    }
    out.push(s[from..].trim());
    out
}

/// Operand `x` of an operator: parenthesized where its top has a space (an operator's, a cast's).
fn operand(x: &str) -> String {
    let b = x.as_bytes();
    let mut depth = 0i32;
    let mut k = 0;
    while k < b.len() {
        match b[k] {
            b'"' => {
                k = string_end(x, k);
                continue;
            }
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            b' ' if depth == 0 => return format!("({x})"),
            _ => {}
        }
        k += 1;
    }
    x.to_string()
}

/// Expression text `s` with each call of an operation of `OPERATORS` (and `mvn_r`) its operator, parenthesized
/// (`tidy` takes off the parentheses its place does not need).
fn operators(s: &str) -> String {
    let b = s.as_bytes();
    let mut o = String::with_capacity(s.len());
    let (mut i, mut copied) = (0, 0);
    while i < b.len() {
        if b[i] == b'"' {
            i = string_end(s, i);
            continue;
        }
        let word = i > 0 && (b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_' || b[i - 1] == b'.' || b[i - 1] == b':');
        let defined = s[..i].ends_with("fn ");
        let op = OPERATORS.iter().map(|&(f, op)| (f, Some(op))).chain([("mvn_r", None)]).find(|(f, _)| s[i..].starts_with(f) && s[i + f.len()..].starts_with('('));
        if !word
            && !defined
            && let Some((f, op)) = op
            && let Some(end) = closing(s, i + f.len())
        {
            let args: Vec<String> = top_args(&s[i + f.len() + 1..end]).into_iter().map(|a| operand(&operators(a))).collect();
            let e = match (op, args.as_slice()) {
                (None, [a]) => Some(format!("(!{a})")),
                (Some("& !"), [a, x]) => Some(format!("({a} & !{x})")),
                (Some(op), [a, x]) => Some(format!("({a} {op} {x})")),
                _ => None,
            };
            if let Some(e) = e {
                o.push_str(&s[copied..i]);
                o.push_str(&e);
                i = end + 1;
                copied = i;
                continue;
            }
        }
        i += 1;
    }
    o.push_str(&s[copied..]);
    o
}

/// `out`, a module's text, each line without the grouping parentheses (not a call's, a macro's, an index's) that
/// its precedence does not need (`tidy_line`).
fn tidy(out: &str) -> String {
    let mut s = String::with_capacity(out.len());
    for line in out.lines() {
        s.push_str(&tidy_line(line));
        s.push('\n');
    }
    s
}

/// `out`, a module's text, without its comment lines (`//`; its documentation's, `///` and `//!`, kept): the delta
/// kernels' shared Rust (`share_parts`), which no reader reads for the comments' marks of what each part is (the
/// tests of other kernels' Rust find their parts by them).
fn uncomment(out: &str) -> String {
    out.split_inclusive('\n')
        .filter(|line| {
            let t = line.trim_start();
            !t.starts_with("//") || t.starts_with("///") || t.starts_with("//!")
        })
        .collect()
}

/// Line `line` without the grouping parentheses that need not be: one around an operand of no operator at its top
/// (`(x)`, `(f(y))`, `((a + b))`: an identifier, a literal, a call, an index, a field, one parenthesized), and one
/// that fills a whole expression's place (an argument, an element, a value set or bound, `x = (a + b);`, an `if`'s
/// or `while`'s condition), unless it holds a tuple. A line whose parentheses do not pair, as written (outside its
/// strings), is as it is.
fn tidy_line(line: &str) -> String {
    let mut cur = fold_casts(line);
    for _ in 0..4 {
        let next = tidy_once(&cur);
        if next == cur {
            break;
        }
        cur = next;
    }
    cur
}

/// Whether `s` is an integer literal of its type (`4u64`): a method's receiver as it is (`4u64.wrapping_mul(x)`).
fn suffixed(s: &str) -> bool {
    let d = s.bytes().take_while(u8::is_ascii_digit).count();
    d > 0 && matches!(&s[d..], "u8" | "u16" | "u32" | "u64" | "usize" | "i8" | "i16" | "i32" | "i64" | "isize")
}

/// Line `line` with each cast of an unsigned literal that fits its type the literal of it (`32u64 as u32`, `32u32`)
/// and each cast to the type a cast just gave (`x as u32 as u32`) one cast. A cast binds tighter than every binary
/// operator, so the literal takes its place as it stands.
fn fold_casts(line: &str) -> String {
    if !line.contains(" as ") {
        return line.to_string();
    }
    let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let ty = |t: &str| match t {
        "u8" => Some(8u32),
        "u16" => Some(16),
        "u32" => Some(32),
        "u64" | "usize" => Some(64),
        _ => None,
    };
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(k) = rest.find(" as ") {
        let (head, tail) = rest.split_at(k);
        let tl = &tail[4..];
        let t_end = tl.bytes().take_while(|&c| ident(c)).count();
        let t = &tl[..t_end];
        // The literal just before ` as`.
        let hb = head.as_bytes();
        let start = hb.iter().rposition(|&c| !ident(c)).map_or(0, |p| p + 1);
        let lit = &head[start..];
        let d = lit.bytes().take_while(u8::is_ascii_digit).count();
        let lit_ty = if d > 0 && lit.as_bytes().get(d) == Some(&b'u') { ty(&lit[d..]) } else { None };
        let pre = if start > 0 { hb[start - 1] } else { b' ' };
        if let (Some(_), Some(bits), Ok(v)) = (lit_ty, ty(t), lit[..d].parse::<u128>())
            && pre != b'.'
            && pre != b'-'
            && v < (1u128 << bits)
        {
            out.push_str(&head[..start]);
            out.push_str(&format!("{v}{t}"));
            rest = &tl[t_end..];
            continue;
        }
        // `as T as T`: one.
        if tl[t_end..].starts_with(&format!(" as {t}")) && tl[t_end + 4 + t.len()..].bytes().next().is_none_or(|c| !ident(c)) && !t.is_empty() {
            out.push_str(head);
            out.push_str(" as ");
            out.push_str(t);
            rest = &tl[t_end + 4 + t.len()..];
            continue;
        }
        out.push_str(head);
        out.push_str(" as ");
        rest = tl;
    }
    out.push_str(rest);
    out
}

fn tidy_once(line: &str) -> String {
    let b = line.as_bytes();
    let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    // Each bracket's partner (`()`, `[]`, `{}`), outside string literals.
    let mut partner = vec![usize::MAX; b.len()];
    let mut parent = vec![usize::MAX; b.len()];
    let mut stack: Vec<usize> = Vec::new();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'"' => {
                i += 1;
                while i < b.len() && b[i] != b'"' {
                    i += if b[i] == b'\\' { 2 } else { 1 };
                }
            }
            b'(' | b'[' | b'{' => {
                parent[i] = stack.last().copied().unwrap_or(usize::MAX);
                stack.push(i);
            }
            b')' | b']' | b'}' => {
                let Some(o) = stack.pop() else { return line.to_string() };
                if !matches!((b[o], b[i]), (b'(', b')') | (b'[', b']') | (b'{', b'}')) {
                    return line.to_string();
                }
                partner[o] = i;
                partner[i] = o;
            }
            _ => {}
        }
        i += 1;
    }
    if !stack.is_empty() {
        return line.to_string();
    }
    // A `(` that calls (or is a macro's, or a function's parameters): after an identifier, a `)`, `]`, `>` (`::<T>(`),
    // or an identifier's `!`.
    let calls = |o: usize| {
        o > 0
            && (ident(b[o - 1]) || matches!(b[o - 1], b')' | b']' | b'>' | b'\'')
                || b[o - 1] == b'!' && o > 1 && ident(b[o - 2]))
    };
    // What `o..=c` holds at its top: whether a space, a comma, or `..` (a range); its first byte.
    let top = |o: usize, c: usize| {
        let (mut space, mut comma, mut range) = (false, false, false);
        let mut k = o + 1;
        while k < c {
            match b[k] {
                b'(' | b'[' | b'{' => k = partner[k],
                b'"' => {
                    k += 1;
                    while k < c && b[k] != b'"' {
                        k += if b[k] == b'\\' { 2 } else { 1 };
                    }
                }
                b' ' => space = true,
                b',' => comma = true,
                b'.' if b.get(k + 1) == Some(&b'.') => range = true,
                b'|' => space = true,
                _ => {}
            }
            k += 1;
        }
        (space, comma, range)
    };
    let mut drop = vec![false; b.len()];
    for o in 0..b.len() {
        if b[o] != b'(' || calls(o) {
            continue;
        }
        let c = partner[o];
        if c == usize::MAX || c == o + 1 {
            continue;
        }
        let (space, comma, range) = top(o, c);
        if comma {
            continue;
        }
        let first = b[o + 1];
        let after = b.get(c + 1).copied();
        // An operand of no operator at its top: as tight as its parentheses.
        let tight = !space
            && !range
            && !matches!(first, b'-' | b'!' | b'*' | b'&' | b'|')
            && !(first.is_ascii_digit() && after == Some(b'.') && !suffixed(&line[o + 1..c]));
        // A whole expression's place.
        let before = line[..o].trim_end();
        let p = parent[o];
        let element = p != usize::MAX
            && (b[p] == b'[' || b[p] == b'(' && (calls(p) || top(p, partner[p]).1))
            && (before.ends_with(',') || before.len() == p + 1)
            && matches!(after, Some(b',') | Some(b')') | Some(b']'));
        let assigned = before.ends_with('=')
            && !before.ends_with("==")
            && !before.ends_with("!=")
            && !before.ends_with("<=")
            && !before.ends_with(">=")
            && after == Some(b';');
        let cond = (before.ends_with(" if") || before.ends_with("\tif") || before.ends_with("(if") || before == "if" || before.ends_with("while") || before.ends_with("return"))
            && !line[o..c].contains('{')
            && (matches!(after, Some(b';')) || line[c + 1..].starts_with(" {"));
        if tight || element || assigned || cond {
            drop[o] = true;
            drop[c] = true;
        }
    }
    let mut out = String::with_capacity(line.len());
    for (k, ch) in line.char_indices() {
        if !drop[k] {
            out.push(ch);
        }
    }
    out
}

/// Whether `name` (or a line from it) is a function's instance's (`body`'s): `b`, the function's number, `_`. The
/// prelude's functions (`bits`, `bsl_r`) are not.
fn is_instance(name: &str) -> bool {
    name.strip_prefix('b').is_some_and(|r| {
        let digits = r.bytes().take_while(u8::is_ascii_digit).count();
        digits > 0 && r.as_bytes().get(digits) == Some(&b'_')
    })
}

/// `out`, a module's text, each value a temporary takes and a variable is then set to (`let t = e;`, `x = t;`) written
/// as the variable's (`x = e;`), and a temporary declared and then set (`let mut t = [Z; 8];`, `t = e;`) as its value
/// (`let t = e;`): a temporary (`t` and a number) read nowhere else in its function, set nowhere else.
fn fold(out: &str) -> String {
    let temp = |n: &str| n.len() > 1 && n.starts_with('t') && n[1..].bytes().all(|c| c.is_ascii_digit());
    let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    module_items(out)
        .into_iter()
        .map(|(_, text)| {
            // Each temporary's uses (its name's occurrences) in the item.
            let mut uses: HashMap<&str, usize> = HashMap::new();
            let b = text.as_bytes();
            let mut i = 0;
            while i < b.len() {
                if ident(b[i]) && (i == 0 || !ident(b[i - 1])) {
                    let mut j = i;
                    while j < b.len() && ident(b[j]) {
                        j += 1;
                    }
                    if temp(&text[i..j]) {
                        *uses.entry(&text[i..j]).or_default() += 1;
                    }
                    i = j;
                } else {
                    i += 1;
                }
            }
            let mut lines: Vec<String> = text.split_inclusive('\n').map(str::to_string).collect();
            let mut k = 0;
            while k + 1 < lines.len() {
                let (l, n) = (lines[k].trim_end_matches('\n').to_string(), lines[k + 1].trim_end_matches('\n').to_string());
                let ind = &l[..l.len() - l.trim_start().len()];
                let same = n.len() - n.trim_start().len() == ind.len() && n.starts_with(ind);
                let (lt, nt) = (l.trim_start(), n.trim_start());
                // `let mut t = …;` then `t = e;`: `let t = e;` (its uses then 2 fewer).
                if same
                    && let Some(rest) = lt.strip_prefix("let mut ")
                    && let Some(t) = rest.split([' ', ':']).next().map(str::to_string)
                    && temp(&t)
                    && let Some(e) = nt.strip_prefix(&format!("{t} = "))
                    && e.ends_with(';')
                    && !text.contains(&format!("&mut {t}"))
                    && lines.iter().filter(|x| x.trim_start().starts_with(&format!("{t} = "))).count() == 1
                {
                    lines[k] = format!("{ind}let {t} = {e}\n");
                    lines.remove(k + 1);
                    k = k.saturating_sub(1);
                    if let Some(u) = uses.get_mut(t.as_str()) {
                        *u -= 1;
                    }
                    continue;
                }
                // `let a = addrs_w(e, k);` then a load through `a` alone: the load of `e` (`lda_u32(e, k)`).
                if same
                    && let Some(rest) = lt.strip_prefix("let ")
                    && let Some((a, call)) = rest.split_once(" = addrs_w(")
                    && temp(a)
                    && uses.get(a) == Some(&2)
                    && let Some(args) = call.strip_suffix(");")
                    && let Some((t, load)) = nt.strip_prefix("let ").and_then(|x| x.split_once(" = ldj_"))
                    && let Some(f) = load.strip_suffix(&format!("(|j| ({a}[j] as *const u8) as *const u8);"))
                {
                    lines[k] = format!("{ind}let {t} = lda_{f}({args});\n");
                    lines.remove(k + 1);
                    continue;
                }
                // `let t = e;` then `x = t;`, `t` read nowhere else: `x = e;`.
                if same
                    && let Some(rest) = lt.strip_prefix("let ")
                    && !rest.starts_with("mut ")
                    && let Some(t) = rest.split([' ', ':']).next().map(str::to_string)
                    && temp(&t)
                    && uses.get(t.as_str()) == Some(&2)
                    && let Some(x) = nt.strip_suffix(&format!(" = {t};"))
                    && x.bytes().all(ident)
                    && let Some(eq) = rest.find(" = ")
                    && rest.ends_with(';')
                {
                    let e = rest[eq + 3..].to_string();
                    lines[k] = format!("{ind}{x} = {e}\n");
                    lines.remove(k + 1);
                    continue;
                }
                k += 1;
            }
            lines.concat()
        })
        .collect()
}

/// A module's items (`out`, its text): the text outside functions, and each instance (`name`, its text from its
/// doc line to its closing brace).
/// A function's line past its `unsafe fn ` (or a C one's `unsafe extern "C" fn `): its name and signature.
fn fn_rest(l: &str) -> Option<&str> {
    l.strip_prefix("unsafe fn ").or_else(|| l.strip_prefix("unsafe extern \"C\" fn "))
}

fn module_items(out: &str) -> Vec<(Option<String>, String)> {
    let lines: Vec<&str> = out.split_inclusive('\n').collect();
    let mut items: Vec<(Option<String>, String)> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let mut j = i;
        // An instance's doc, then its attributes (`#[inline`, and a target's `#[target_feature`: `for_target`).
        while j < lines.len() && (lines[j].starts_with("/// `") || lines[j].starts_with("#[inline") || lines[j].starts_with("#[target_feature")) {
            j += 1;
        }
        let name = lines.get(j).and_then(|l| fn_rest(l)).filter(|l| is_instance(l)).map(|l| l[..l.find('(').unwrap_or(l.len())].to_string());
        match name {
            Some(name) => {
                let mut k = j;
                while k < lines.len() && lines[k] != "}\n" && lines[k] != "}" {
                    k += 1;
                }
                items.push((Some(name), lines[i..=k.min(lines.len() - 1)].concat()));
                i = k + 1;
            }
            None => {
                match items.last_mut() {
                    Some((None, t)) => t.push_str(lines[i]),
                    _ => items.push((None, lines[i].to_string())),
                }
                i += 1;
            }
        }
    }
    items
}

/// `out`, a module's text, with each function of phases (`phase: u32`, its code an `if phase == j` block a phase,
/// `Em::phased_chunks`) written once for each phase it is called in: the instance `{name}_ph{j}` holds that phase's
/// block alone. A call's phase is its literal (`{k}u32`: a called function's phase), or the kernel's own (`let phase
/// = {j}u32;` before it), or its caller's (in an instance of one phase). A function called with a phase neither says
/// stays as it is.
///
/// Written whole, each phase's call inlined every phase's code for the compiler to fold away: `label_parents`'
/// phase function, 14 calls of 7 phases, each inlining 7 steps of 7 phases, was 92,000 lines inlined that the
/// compiler built down to each phase's (minutes, gigabytes). Each instance is that phase's code, as the compiler made
/// it, and nothing more.
fn split_phases(out: &str) -> String {
    let items = module_items(out);
    // Each function of phases: its name's item, and where `phase` lies in its parameters.
    let params = |t: &str| -> Vec<String> {
        let Some(sig) = t.lines().find(|l| fn_rest(l).is_some()) else { return Vec::new() };
        let Some(open) = sig.find('(') else { return Vec::new() };
        split_args(&sig[open..]).into_iter().map(|a| a.split(':').next().unwrap_or("").trim().to_string()).collect()
    };
    let phased: HashMap<String, (usize, usize)> = items
        .iter()
        .enumerate()
        .filter_map(|(k, (n, t))| {
            let n = n.as_ref()?;
            let at = params(t).iter().position(|p| p == "phase")?;
            t.lines().any(|l| l.starts_with("\tif phase == ")).then(|| (n.clone(), (k, at)))
        })
        .collect();
    if phased.is_empty() {
        return out.to_string();
    }
    let mut order: Vec<(&String, &(usize, usize))> = phased.iter().collect();
    order.sort();
    // A text's calls of functions of phases renamed to their phase's instance, where its phase is known (`own`, the
    // phase of the instance the text is); the instances it asks for, each once.
    let rename = |t: &str, own: Option<u32>, asked: &mut Vec<(String, u32)>| -> String {
        let mut o = String::with_capacity(t.len());
        let mut kernel_phase: Option<u32> = None;
        for line in t.split_inclusive('\n') {
            if let Some(j) = line.trim().strip_prefix("let phase = ").and_then(|r| r.strip_suffix("u32;")).and_then(|d| d.parse::<u32>().ok()) {
                kernel_phase = Some(j);
            }
            let mut l = line.to_string();
            for &(name, &(_, at)) in &order {
                let mut from = 0;
                while let Some(i) = l[from..].find(&format!("{name}(")).map(|i| i + from) {
                    let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
                    if i > 0 && ident(l.as_bytes()[i - 1]) {
                        from = i + name.len();
                        continue;
                    }
                    let args = split_args(&l[i + name.len()..]);
                    let phase = args.get(at).and_then(|a| match a.as_str() {
                        "phase" => own.or(kernel_phase),
                        a => a.strip_suffix("u32").and_then(|d| d.parse::<u32>().ok()),
                    });
                    match phase {
                        Some(j) => {
                            let inst = format!("{name}_ph{j}");
                            if !asked.contains(&(name.clone(), j)) {
                                asked.push((name.clone(), j));
                            }
                            l.replace_range(i..i + name.len(), &inst);
                            from = i + inst.len();
                        }
                        None => from = i + name.len(),
                    }
                }
            }
            o.push_str(&l);
        }
        o
    };
    // Function `k`'s instance of phase `j`: its other phases' blocks gone, its own the body's.
    let instance = |k: usize, j: u32| -> String {
        let (name, t) = (items[k].0.as_ref().unwrap(), &items[k].1);
        let mut o = String::with_capacity(t.len());
        let mut skip = false;
        for line in t.split_inclusive('\n') {
            if skip {
                if line == "\t}\n" {
                    skip = false;
                }
                continue;
            }
            if let Some(rest) = line.strip_prefix("\tif phase == ") {
                if rest.trim_end().strip_suffix(" {").and_then(|d| d.parse::<u32>().ok()) == Some(j) {
                    o.push_str("\t{\n");
                } else {
                    skip = true;
                }
                continue;
            }
            if line == "\tif phase > 0 {\n" {
                if j > 0 {
                    o.push_str("\t{\n");
                } else {
                    skip = true;
                }
                continue;
            }
            // Inlined, whatever the function's hint: a phase's code, run once a chunk in that phase's loop of the
            // chunks, is what the split is for. Left to LLVM, each stayed a call of some 20 arguments a chunk a phase
            // (`label_parents`: 117 instructions a node, against 79 inlined).
            if line.starts_with("#[inline") {
                continue;
            }
            if fn_rest(line).is_some() {
                o.push_str("#[inline(always)]\n");
                o.push_str(&line.replacen(&format!(" fn {name}("), &format!(" fn {name}_ph{j}("), 1));
                continue;
            }
            o.push_str(line);
        }
        o
    };
    let mut asked: Vec<(String, u32)> = Vec::new();
    let mut texts: Vec<String> = items.iter().map(|(n, t)| if n.as_ref().is_some_and(|n| phased.contains_key(n)) { t.clone() } else { rename(t, None, &mut asked) }).collect();
    // The instances, each asked once, each renaming its own calls (a step's phase, its caller's).
    let mut made: Vec<String> = Vec::new();
    let mut done = 0;
    while done < asked.len() {
        let (name, j) = asked[done].clone();
        done += 1;
        let (k, _) = phased[&name];
        made.push(rename(&instance(k, j), Some(j), &mut asked));
    }
    // A function of phases every call of which is now an instance's goes; its instances follow it.
    let called = |name: &str, texts: &[String], made: &[String]| {
        let pat = format!("{name}(");
        texts.iter().chain(made).any(|t| t.match_indices(&pat).any(|(i, _)| !t[..i].ends_with("fn ") && !t.as_bytes().get(i.wrapping_sub(1)).is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'_')))
    };
    let mut out = String::with_capacity(out.len());
    for (k, (n, _)) in items.iter().enumerate() {
        let mut insts: Vec<(u32, &String)> = asked.iter().zip(&made).filter(|((m, _), _)| Some(m) == n.as_ref()).map(|((_, j), t)| (*j, t)).collect();
        insts.sort_by_key(|&(j, _)| j);
        if let Some(n) = n
            && phased.contains_key(n)
        {
            let others: Vec<String> = texts.iter().enumerate().filter(|&(i, _)| i != k).map(|(_, t)| t.clone()).collect();
            if !called(n, &others, &made) {
                texts[k].clear();
            }
        }
        out.push_str(&texts[k]);
        for (_, t) in insts {
            out.push_str(t);
        }
    }
    out
}

/// A call's or a signature's arguments, from its opening parenthesis (`text` starts there): each, trimmed, split at
/// its top level's commas.
fn split_args(text: &str) -> Vec<String> {
    let b = text.as_bytes();
    let (mut depth, mut from, mut out) = (0i32, 1, Vec::new());
    for (e, &c) in b.iter().enumerate() {
        match c {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => {
                depth -= 1;
                if depth == 0 {
                    let a = text[from..e].trim();
                    if !a.is_empty() {
                        out.push(a.to_string());
                    }
                    break;
                }
            }
            b',' if depth == 1 => {
                out.push(text[from..e].trim().to_string());
                from = e + 1;
            }
            _ => {}
        }
    }
    out
}

/// `out`, a module's text, with each set of a function's instances whose text is one (but for their temporaries'
/// numbers and their callees, each of which is one too) written once: instances are keyed by what a call knows of its
/// arguments (`Em::inst`), and some of that changes nothing written (a valid buffer the function does not read).
fn merge_instances(out: &str) -> String {
    let items = module_items(out);
    let names: HashSet<String> = items.iter().filter_map(|it| it.0.clone()).collect();
    // Each function's representative: the first of those whose text is its own, until none changes.
    let mut canon: HashMap<String, String> = names.iter().map(|n| (n.clone(), n.clone())).collect();
    loop {
        let mut first: HashMap<String, String> = HashMap::new();
        let mut next = canon.clone();
        for (name, text) in &items {
            let Some(name) = name else { continue };
            let key = rename(text, |id| {
                if id == name {
                    Some("SELF".into())
                } else if names.contains(id) {
                    canon.get(id).cloned()
                } else {
                    None
                }
            }, true);
            let rep = first.entry(key).or_insert_with(|| name.clone()).clone();
            next.insert(name.clone(), rep);
        }
        if next == canon {
            break;
        }
        canon = next;
    }
    let mut r = String::with_capacity(out.len());
    for (name, text) in &items {
        if name.as_ref().is_some_and(|n| canon[n] != *n) {
            continue;
        }
        // A function's temporaries numbered in it, from 0 (names it alone declares).
        r.push_str(&rename(text, |id| if names.contains(id) { canon.get(id).cloned() } else { None }, name.is_some()));
    }
    r
}

/// `text` with each identifier `f` names renamed, and with `temps` each temporary (`t12`, `t12w`) numbered by its first
/// place in it.
fn rename(text: &str, f: impl Fn(&str) -> Option<String>, temps: bool) -> String {
    let b = text.as_bytes();
    let mut r = String::with_capacity(text.len());
    let mut nums: HashMap<&str, usize> = HashMap::new();
    let mut i = 0;
    let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    while i < b.len() {
        if ident(b[i]) && (i == 0 || !ident(b[i - 1])) {
            let mut j = i;
            while j < b.len() && ident(b[j]) {
                j += 1;
            }
            let id = &text[i..j];
            if let Some(n) = f(id) {
                r.push_str(&n);
            } else if temps && b[i] == b't' && j > i + 1 && b[i + 1].is_ascii_digit() {
                let mut d = i + 1;
                while d < j && b[d].is_ascii_digit() {
                    d += 1;
                }
                let k = nums.len();
                let n = *nums.entry(&text[i..d]).or_insert(k);
                r.push_str(&format!("t{n}{}", &text[d..j]));
            } else {
                r.push_str(id);
            }
            i = j;
        } else {
            let c = text[i..].chars().next().expect("a char");
            r.push(c);
            i += c.len_utf8();
        }
    }
    r
}

/// The line that starts a kernel's entry, its doc's (`Em::module`): what `share` keeps in the kernel's module.
const ENTRY_DOC: &str = "/// The group `l.group`'s threads, ";

/// Kernels' modules (`kernel_group`'s, each its name and text) as one module of what they share, `shared` (its doc
/// comment `doc`), and each kernel's module its entry, reading it (`use super::{shared}::*`): their prelude once, and
/// each function's instance once, named by its text (`i` and a digest of it, its callees named so in it). Two
/// kernels' instances of one text are one, compiled once, and two of one name in two kernels and two texts are two.
/// A module of its program's constant memory (`DATA`, which its instances read) is kept whole. The delta operations'
/// 118 kernels' 5,996 instances (15.4 MB) are 1,170 (3.7 MB with the entries); their crate's cold build on an arm64
/// host took 168 s, 514 s of CPU and 5.4 GB at its peak, and takes 134 s, 482 s and 2.9 GB: LLVM's work on each
/// kernel's inlined code is the rest (the front end's is 6 s).
pub fn share(modules: &[(String, String)], shared: &str, doc: &str) -> R<(String, Vec<(String, String)>)> {
    let (parts, out) = share_parts(modules, shared, doc, usize::MAX)?;
    Ok((parts.into_iter().next().map(|p| p.1).unwrap_or_default(), out))
}

/// `share`, the instances in modules of about `part_bytes` each beside `shared` (`{shared}_1` and on, each its
/// siblings' through `shared`): a module is a codegen unit of its own, and LLVM's work on one is serial (the delta
/// operations' kernels' 2 MB in one: 108 s of a build of 162 s of CPU). `shared`'s module first, then the parts';
/// and each kernel's module.
pub fn share_parts(modules: &[(String, String)], shared: &str, doc: &str, part_bytes: usize) -> R<(Modules, Modules)> {
    let mut prelude: Option<(String, String)> = None;
    let mut structs: BTreeMap<String, String> = BTreeMap::new();
    let mut kept: BTreeMap<String, String> = BTreeMap::new();
    let mut out = Vec::new();
    for (module, whole) in modules {
        let text = &uncomment(whole);
        let Some(at) = text.find(&format!("\n{ENTRY_DOC}")) else {
            return err(format!("{module}: no entry ({ENTRY_DOC:?})"));
        };
        let (body, entry) = (&text[..at + 1], &text[at + 1..]);
        let items = module_items(body);
        let Some((None, first)) = items.first() else {
            return err(format!("{module}: no prelude"));
        };
        // Its header (its doc, its attributes and its uses), then its prelude.
        let mut split = 0;
        let mut o = 0;
        for line in first.split_inclusive('\n') {
            o += line.len();
            if line.starts_with("use ") {
                split = o;
            }
        }
        let (head, pre) = first.split_at(split);
        // The structures its arguments are (`sig::apply`'s, after its uses): each kernel's own, one of each name kept
        // in the shared module, which its module and the shared instances that take them read.
        let (defs, pre) = struct_defs(pre);
        for (n, d) in defs {
            match structs.get(&n) {
                Some(was) if *was != d => return err(format!("{module}: structure {n} laid out unlike another kernel's")),
                Some(_) => {}
                None => {
                    structs.insert(n, d);
                }
            }
        }
        let pre = pre.as_str();
        if let Some((_, t)) = items[1..].iter().find(|(n, t)| n.is_none() && !t.trim().is_empty()) {
            return err(format!("{module}: text between its instances: {t:?}"));
        }
        if pre.contains("\nstatic DATA") {
            out.push((module.clone(), whole.clone()));
            continue;
        }
        let uses: String = head.split_inclusive('\n').filter(|l| !l.starts_with("//!")).collect();
        match &prelude {
            None => prelude = Some((uses.trim_start().to_string(), pre.to_string())),
            Some((u, p)) if *u != uses.trim_start() || p != pre => {
                // The first line that differs, the other kernels' and this one's.
                let first = |a: &str, b: &str| a.lines().zip(b.lines()).find(|(x, y)| x != y).map(|(x, y)| format!("{x:?} against {y:?}")).unwrap_or_else(|| format!("{} lines against {}", a.lines().count(), b.lines().count()));
                let what = if *u != uses.trim_start() { format!("its uses: {}", first(u, uses.trim_start())) } else { format!("its prelude: {}", first(p, pre)) };
                return err(format!("{module}: a prelude not the other kernels' ({what})"));
            }
            Some(_) => {}
        }
        // Each instance's name: a digest of its text with its own name `SELF` and its callees' theirs.
        let texts: HashMap<&str, &str> = items.iter().filter_map(|(n, t)| n.as_deref().map(|n| (n, t.as_str()))).collect();
        let mut names: HashMap<String, String> = HashMap::new();
        fn name_of(n: &str, texts: &HashMap<&str, &str>, names: &mut HashMap<String, String>, stack: &mut Vec<String>) -> R<String> {
            if let Some(d) = names.get(n) {
                return Ok(d.clone());
            }
            if stack.iter().any(|s| s == n) {
                return err(format!("{n}: an instance that calls itself"));
            }
            stack.push(n.to_string());
            let text = texts[n];
            let callees: std::cell::RefCell<Vec<String>> = Default::default();
            rename(text, |id| {
                let mut c = callees.borrow_mut();
                if id != n && texts.contains_key(id) && !c.iter().any(|c| c == id) {
                    c.push(id.to_string());
                }
                None
            }, false);
            for c in &callees.into_inner() {
                name_of(c, texts, names, stack)?;
            }
            stack.pop();
            let key = rename(text, |id| if id == n { Some("SELF".into()) } else { names.get(id).cloned() }, false);
            let d = format!("i{:016x}", fnv(&key));
            names.insert(n.to_string(), d.clone());
            Ok(d)
        }
        for n in texts.keys() {
            name_of(n, &texts, &mut names, &mut Vec::new())?;
        }
        for (n, t) in &texts {
            let t = rename(t, |id| names.get(id).cloned(), false);
            let d = &names[*n];
            match kept.get(d) {
                Some(was) if *was != t => return err(format!("{module}: two instances' texts of one digest ({d})")),
                Some(_) => {}
                None => {
                    kept.insert(d.clone(), t);
                }
            }
        }
        let entry = rename(entry, |id| names.get(id).cloned(), false);
        out.push((module.clone(), format!("{head}use super::{shared}::*;\n\n{entry}")));
    }
    let Some((uses, pre)) = prelude else {
        return Ok((vec![(shared.to_string(), String::new())], out));
    };
    // Its items seen from the kernels' modules, its siblings.
    let visible = |t: &str| -> String {
        t.split_inclusive('\n')
            .map(|l| match fn_rest(l).or_else(|| l.strip_prefix("const ")).or_else(|| l.strip_prefix("struct ")).or_else(|| l.strip_prefix("static ")) {
                Some(_) => format!("pub(super) {l}"),
                None => l.to_string(),
            })
            .collect()
    };
    let defs: String = structs.values().map(|d| format!("{d}\n")).collect();
    let mut s = format!("{}\n{uses}{defs}{}", doc.trim_end(), visible(&pre));
    // Each instance once, a call where it is longer than a few lines (`Em::body`'s `INLINE_LINES`): inlined, a kernel's
    // module that called one compiled a copy of it (the delta operations' kernels: 779,000 lines inlined, of 81,000).
    let mut parts: Vec<String> = Vec::new();
    for t in kept.values() {
        let t = visible(t);
        if part_bytes == usize::MAX {
            s.push_str(&t);
            s.push('\n');
            continue;
        }
        if parts.last().is_none_or(|p| p.len() + t.len() > part_bytes) {
            parts.push(format!("//! Some of `{shared}`'s instances (`rs::share_parts`), each its siblings' through it.\n\n{uses}use super::{shared}::*;\n\n"));
        }
        let p = parts.last_mut().unwrap();
        p.push_str(&t);
        p.push('\n');
    }
    for k in 0..parts.len() {
        s.push_str(&format!("pub(super) use super::{shared}_{}::*;\n", k + 1));
    }
    let mut all = vec![(shared.to_string(), s)];
    all.extend(parts.into_iter().enumerate().map(|(k, p)| (format!("{shared}_{}", k + 1), p)));
    Ok((all, out))
}

/// Modules of Rust, each its name and text.
pub type Modules = Vec<(String, String)>;

/// The structure definitions at the start of a kernel module's prelude (`sig::apply`'s, each from its doc line through
/// its layout's assertion), each by its Rust name, and the prelude without them.
fn struct_defs(pre: &str) -> (Vec<(String, String)>, String) {
    let mut defs = Vec::new();
    let mut rest = pre;
    loop {
        let t = rest.trim_start_matches('\n');
        let Some(first) = t.lines().next() else { break };
        if !(first.starts_with("/// `") && first.ends_with("`, as C lays it out.")) {
            break;
        }
        let Some(end) = t.find("\nconst _: () = assert!(").and_then(|a| t[a + 1..].find('\n').map(|e| a + 1 + e + 1)) else { break };
        let def = &t[..end];
        let name = def.lines().find_map(|l| l.strip_prefix("pub struct ").or_else(|| l.strip_prefix("pub union "))).and_then(|l| l.split_whitespace().next()).unwrap_or("").to_string();
        defs.push((name, def.to_string()));
        rest = &t[end..];
    }
    (defs, rest.to_string())
}

/// A 64-bit digest of `text` (FNV-1a): a name, which `share` checks names one text.
fn fnv(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}

impl Em<'_> {
    fn line(&mut self, s: impl AsRef<str>) {
        let mut r = if self.rolled() { each_call(&roll(s.as_ref(), self.p as usize), self.p as usize, &self.wide) } else { s.as_ref().to_string() };
        // A register array's lanes as words and back: the prelude's functions (`words8`, `regs8`).
        if r.contains("core::mem::transmute::<[") {
            for n in [self.p, 2 * self.p] {
                r = r.replace(&format!("core::mem::transmute::<[uint32x4_t; {n}], [u32; {}]>(", 4 * n), &format!("words{n}("));
                r = r.replace(&format!("core::mem::transmute::<[u32; {}], [uint32x4_t; {n}]>(", 4 * n), &format!("regs{n}("));
            }
        }
        let r = if self.rolled() { splats(&r, self.p) } else { r };
        self.line_at(untyped(&r))
    }

    fn line_at(&mut self, s: impl AsRef<str>) {
        // A block's end: the lanes it made are out of scope.
        if s.as_ref().starts_with('}') {
            let d = self.ind;
            self.memo.retain(|m| m.2 <= d);
            self.valid.retain(|m| m.1 <= d);
        }
        for _ in 0..self.ind {
            self.out.push('\t');
        }
        self.out.push_str(s.as_ref());
        self.out.push('\n');
    }

    fn tmp(&mut self) -> String {
        self.n += 1;
        format!("t{}", self.n)
    }

    /// `f(a[p], ...)` for each register `p`, as a new name.
    fn map(&mut self, f: impl Fn(u32) -> String) -> String {
        let t = self.tmp();
        let parts: Vec<String> = (0..self.p).map(&f).collect();
        // Of more than two registers, the same expression of each: written once, over the registers (`from_fn`,
        // which the compiler unrolls), so a chunk of 32 lanes is not eight copies of each operation's text.
        if self.p > 2
            && let Some(e) = per_register(&parts, 0)
        {
            self.line(format!("let {t}: [uint32x4_t; {}] = core::array::from_fn(|r| {e});", self.p));
            return t;
        }
        self.line(format!("let {t}: [uint32x4_t; {}] = [{}];", self.p, parts.join(", ")));
        t
    }

    /// Each lane's `m` (1, 2, 4 or 8 bytes) loaded from the address `at` of lane `j` (an expression of `j`, a pointer)
    /// into `t` (`[uint32x4_t; P]`, or `2P` its halves, declared): a loop over the lanes (`rolled`).
    fn load_lanes(&mut self, t: &str, m: M, at: &str) -> R<()> {
        let (w, p) = (self.w, self.p);
        if self.rolled() {
            let f = match (m.bytes(), m.signed()) {
                (8, _) => "u64",
                (1, true) => "i8",
                (2, true) => "i16",
                (1, false) => "u8",
                (2, false) => "u16",
                _ => "u32",
            };
            self.line(format!("{t} = ldj_{f}(|j| {at} as *const u8);"));
            return Ok(());
        }
        let n = if wide(m) { 2 * p } else { p };
        let g = self.tmp();
        self.line(format!("let mut {g} = [0u32; {}];", 4 * n));
        let (ty, ext) = match (m.bytes(), m.signed()) {
            (8, _) => ("u64", ""),
            (1, true) => ("i8", " as i32"),
            (2, true) => ("i16", " as i32"),
            (1, false) => ("u8", ""),
            (2, false) => ("u16", ""),
            _ => ("u32", ""),
        };
        let put = if wide(m) { format!("{g}[j] = v as u32; {g}[{w} + j] = (v >> 32) as u32;") } else { format!("{g}[j] = v{ext} as u32;") };
        self.line(format!("for j in 0..{w} {{ let v = ({at} as *const {ty}).read_unaligned(); {put} }}"));
        self.line(format!("{t} = core::mem::transmute::<[u32; {}], [uint32x4_t; {n}]>({g});", 4 * n));
        Ok(())
    }

    /// Registers `regs` (`n` of them) as an array of their lanes' words, a new name: what a loop over the lanes reads.
    fn lane_words(&mut self, regs: &str, n: u32) -> String {
        let a = self.tmp();
        self.line(format!("let {a} = core::mem::transmute::<[uint32x4_t; {n}], [u32; {}]>({regs});", 4 * n));
        a
    }

    /// Whether a lane's or a register's operations are written as loops over them (more than two registers, 8
    /// lanes), not each one's text.
    /// Whether a value's registers are written over the registers (`core::array::from_fn`, the prelude's), not each:
    /// of more than 2, and of a call at `NARROW` lanes in a module of more (`Em::narrow`).
    /// Whether an operation of the chunk's registers is written as the prelude's over them (`addrs`, `gather`,
    /// `splat64`, ...), not each register's and lane's text: of more than two registers, at `NARROW` lanes in a
    /// module of more, and in a group of one SIMD group at any width (its instances shared by every kernel: written
    /// out at two registers, the delta kernels' Rust was 3.4 times as large).
    fn rolled(&self) -> bool {
        self.p > 2 || self.w != self.mw || self.one
    }

    fn any(&self, k: &str) -> String {
        format!("any(&{k})")
    }

    fn all(&self, k: &str) -> String {
        format!("all(&{k})")
    }

    fn ones(&self) -> String {
        format!("[vdupq_n_u32(u32::MAX); {}]", self.p)
    }

    fn on(&self, k: &str, j: u32) -> String {
        format!("vgetq_lane_u32::<{}>({k}[{}]) != 0", j % self.l, j / self.l)
    }

    fn zeros(&self) -> String {
        format!("[vdupq_n_u32(0); {}]", self.p)
    }

    /// Zeros of each lane's `m`.
    fn zeros_of(&self, m: M) -> String {
        format!("[vdupq_n_u32(0); {}]", if wide(m) { 2 * self.p } else { self.p })
    }

    /// `a` where mask `k`'s lanes are on, else `b`: the registers of each lane's `m`, as an array (a 64-bit
    /// value's halves each by the mask's register of their lanes).
    fn blend(&self, m: M, k: &str, a: &str, b: &str) -> String {
        let n = if wide(m) { 2 * self.p } else { self.p };
        let parts: Vec<String> = (0..n).map(|r| format!("vbslq_u32({k}[{}], {a}[{r}], {b}[{r}])", r % self.p)).collect();
        format!("[{}]", parts.join(", "))
    }

    /// Each lane's 64-bit value `x` (of `m`) as its halves: each register's expression of the low halves, and of
    /// the high ones unless they are 0.
    fn halves(&mut self, x: &V, m: M) -> R<H> {
        let p = self.p;
        let regs = |l: &str, from: u32| (0..p).map(|r| format!("{l}[{}]", from + r)).collect::<Vec<_>>();
        if let V::L(l, lm) = x
            && wide(*lm)
        {
            self.wide.insert(l.clone());
        }
        Ok(match x {
            V::L(l, lm) if wide(*lm) => H { lo: regs(l, 0), hi: Some(regs(l, p)) },
            V::Z(l) => H { lo: regs(l, 0), hi: None },
            V::L(l, lm) if lm.signed() => {
                let l = l.clone();
                let s = self.map(|r| format!("vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32({l}[{r}])))"));
                H { lo: regs(&l, 0), hi: Some(regs(&s, 0)) }
            }
            V::S(s, sm) => {
                let v = if *sm == M::B { format!("if {s} {{ 1u64 }} else {{ 0 }}") } else { conv(s, *sm, M::U64) };
                let c = konst64(&v);
                // A constant: its halves' splats.
                if let Some(c) = c {
                    let lo = self.lanes(&V::S(format!("{}u32", c as u32), M::U32), M::U32)?;
                    if c >> 32 == 0 {
                        return Ok(H { lo: regs(&lo, 0), hi: None });
                    }
                    let hi = self.lanes(&V::S(format!("{}u32", (c >> 32) as u32), M::U32), M::U32)?;
                    return Ok(H { lo: regs(&lo, 0), hi: Some(regs(&hi, 0)) });
                }
                let t = self.tmp();
                self.line(format!("let {t}: u64 = {v};"));
                let lo = self.lanes(&V::S(format!("({t}) as u32"), M::U32), M::U32)?;
                if c.is_some_and(|c| c >> 32 == 0) {
                    H { lo: regs(&lo, 0), hi: None }
                } else {
                    let hi = self.lanes(&V::S(format!("(({t}) >> 32) as u32"), M::U32), M::U32)?;
                    H { lo: regs(&lo, 0), hi: Some(regs(&hi, 0)) }
                }
            }
            // A lane's 32-bit index widened and scaled: the high half the bits the scale shifts out.
            V::At { base, idx, scale } if base.is_empty() => {
                let l = self.lanes(idx, M::U32)?;
                match *scale {
                    1 => H { lo: regs(&l, 0), hi: None },
                    k if k.is_power_of_two() => {
                        let s = k.trailing_zeros();
                        H { lo: (0..p).map(|r| format!("vshlq_n_u32::<{s}>({l}[{r}])")).collect(), hi: Some((0..p).map(|r| format!("vshrq_n_u32::<{}>({l}[{r}])", 32 - s)).collect()) }
                    }
                    k => {
                        let (lo, hi) = (self.map(|r| format!("vmulq_u32({l}[{r}], vdupq_n_u32({k}))")), self.mulhi32(&regs(&l, 0), &vec![format!("vdupq_n_u32({k})"); p as usize]));
                        H { lo: regs(&lo, 0), hi: Some(regs(&hi, 0)) }
                    }
                }
            }
            // Of a base: the offset's, plus the base.
            V::At { base, idx, scale } => {
                let o = self.halves(&V::At { base: String::new(), idx: idx.clone(), scale: *scale }, M::U64)?;
                let o = self.of_halves(o, M::U64);
                let s = self.bin64(Op::Add, M::U64, &V::S(format!("(({base}) as usize as u64)"), M::U64), &o)?;
                return self.halves(&s, m);
            }
            x => {
                let l = self.lanes(x, M::U32)?;
                H { lo: regs(&l, 0), hi: None }
            }
        })
        .map(|h| if m.signed() || wide(m) { h } else { H { hi: None, ..h } })
    }

    /// Halves `h` as a value of each lane's 64-bit `m`: `Z` where the high ones are 0.
    fn of_halves(&mut self, h: H, m: M) -> V {
        let t = self.tmp();
        match h.hi {
            None => {
                self.line(format!("let {t}: [uint32x4_t; {}] = [{}];", self.p, h.lo.join(", ")));
                V::Z(t)
            }
            Some(hi) if self.rolled() => {
                let (lo, hi) = (self.regs_expr(&h.lo), self.regs_expr(&hi));
                self.line(format!("let {t} = cat_w({lo}, {hi});"));
                V::L(t, m)
            }
            Some(hi) => {
                self.line(format!("let {t}: [uint32x4_t; {}] = [{}, {}];", 2 * self.p, h.lo.join(", "), hi.join(", ")));
                V::L(t, m)
            }
        }
    }

    /// Registers' expressions `parts` as one expression of their array: an array's first registers or its high half's
    /// (`lo`, `hi`), one splat, or else a new name's (`map`).
    fn regs_expr(&mut self, parts: &[String]) -> String {
        let p = self.p as usize;
        let name = |shift: usize| -> Option<String> {
            let n = parts[0].strip_suffix(&format!("[{shift}]"))?;
            (n.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') && parts.iter().enumerate().all(|(r, e)| *e == format!("{n}[{}]", r + shift))).then(|| n.to_string())
        };
        if let Some(n) = name(0) {
            return format!("lo({n})");
        }
        if let Some(n) = name(p) {
            return format!("hi({n})");
        }
        if parts.iter().all(|e| *e == parts[0]) && parts[0].starts_with("vdupq_n_u32(") {
            return format!("[{}; {p}]", parts[0]);
        }
        self.map(|r| parts[r as usize].clone())
    }

    /// The high 32 bits of each lane's product of 32-bit `a` and `b` (each register's expression).
    fn mulhi32(&mut self, a: &[String], b: &[String]) -> String {
        self.map(|r| {
            let (a, b) = (&a[r as usize], &b[r as usize]);
            format!("vmulhiq_u32({a}, {b})")
        })
    }

    fn module(&mut self, name: &str) -> R<()> {
        let (w, p, t) = (self.w, self.p, self.t);
        let regs = match (t, p) {
            (Target::Neon, _) => "NEON registers",
            (Target::Avx2, 1) => "AVX2 register",
            (Target::Avx2, _) => "AVX2 registers",
            (Target::Avx512, 1) => "AVX-512 register",
            (Target::Avx512, _) => "AVX-512 registers",
            (Target::Wasm, 1) => "wasm SIMD register",
            (Target::Wasm, _) => "wasm SIMD registers",
            (Target::Sve2, 1) => "SVE2 register",
            (Target::Sve2, _) => "SVE2 registers",
            (Target::Scalar, 1) => "scalar register",
            (Target::Scalar, _) => "scalar registers",
        };
        self.line(format!("//! `{name}` at {w} lanes ({p} {regs}), written by rerail-ukl-vec's Rust (`rs.rs`) from its vector tape: do"));
        self.line("//! not edit; `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _kernels_rust_is` writes it again.");
        self.line("");
        self.line("#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]");
        self.line("");
        self.line("use crate::Launch;");
        self.line(format!("use {};", t.arch()));
        self.line("use core::sync::atomic::{AtomicU32, Ordering::Relaxed};");
        // The prelude at the kernel's width is the library's (`prelude`) where it has one; else the module's own.
        let library = t.prelude_module(w);
        if let Some(m) = &library {
            self.line(format!("use {m}::*;"));
        }
        let library = library.is_some();
        if !library {
            self.line("");
            self.line(lane_const(self.l, p));
        }
        if (0..self.v.len()).any(|i| self.v.kind(i) == Kind::Global) {
            self.line("");
            self.line("/// The program's constant memory, which its `__constant` variables are.");
            let bytes: Vec<String> = self.data.iter().map(|b| b.to_string()).collect();
            self.line(format!("static DATA: [u8; {}] = [{}];", self.data.len(), bytes.join(", ")));
        }
        if !library {
            self.line("");
            self.line_at(helpers(t, p, true).trim_end());
        }
        // Of the kernels whose instances are shared, the prelude at 8 lanes too, its names `_n`'s: a call of a function
        // of no cross-lane operation runs its instance at 8 lanes a chunk at a time (`Em::narrow`).
        if self.sharing && self.w == 32 && !library {
            self.line_at(narrow_prelude().trim_end());
            self.line_at(chunk_prelude().trim_end());
        }
        self.line("");
        // The functions' instances, in their numbers' and shapes' order, then the kernel's.
        let insts: Vec<Inst> = self.params.iter().cloned().collect();
        for (id, sh, full, valid, w) in insts {
            self.body(id, &sh, full, &valid, w)?;
            self.line("");
        }
        self.line(format!("{ENTRY_DOC}{w} at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,"));
        self.line("/// a value's bytes).");
        self.line("///");
        self.line("/// # Safety");
        self.line("///");
        self.line("/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.");
        self.line(format!("pub unsafe fn {name}_w{w}(argv: *const *const u8, l: &Launch) {{"));
        self.ind += 1;
        self.line("let n = l.block[0] * l.block[1] * l.block[2];");
        if self.one {
            self.line(format!("assert!(n == {w} && l.block[0] == {w}, \"{name}: a 1-D group of one SIMD group ({w} threads)\");"));
        }
        self.top = self.out.len();
        self.hoisted.clear();
        self.runs.clear();
        self.iota_params.clear();
        self.one_run();
        let cx = Cx { cur: "live".into(), divergent: false, live: "live".into(), res: None, brk: None, exit: None, next: None, cont: None, kernel: true, ctx: u32::MAX, body: u32::MAX, full: false, looped: None, region: None, chunk: false, phased: false, left: false, cold: false };
        self.stmt(0, &cx)?;
        self.ind -= 1;
        self.line("}");
        Ok(())
    }

    /// The kernel's statement `n`, which its lanes run: for each chunk of `W` of the group's threads, all of whose
    /// lanes run, then the group's last threads (under `n`), if any, as some lanes of a chunk.
    fn chunks(&mut self, n: usize, cx: &Cx) -> R<()> {
        let w = self.w;
        // A group of one chunk, all of whose lanes run.
        if self.one {
            self.line("{");
            self.ind += 1;
            self.line("let lid0 = 0u32;");
            self.line(format!("let mut live = {};", self.ones()));
            self.line(format!("let {GID} = l.group[0] * l.block[0];"));
            self.line("'chunk: {");
            self.ind += 1;
            self.stmt(n, &Cx { full: true, chunk: true, ..cx.clone() })?;
            self.ind -= 1;
            self.line("}");
            self.ind -= 1;
            self.line("}");
            return Ok(());
        }
        self.line("let mut lid0 = 0u32;");
        self.line(format!("while lid0 + {w} <= n {{"));
        self.ind += 1;
        self.line(format!("let mut live = {};", self.ones()));
        self.line(format!("let {GID} = l.group[0] * l.block[0] + lid0;"));
        self.line("'chunk: {");
        self.ind += 1;
        self.stmt(n, &Cx { full: true, chunk: true, ..cx.clone() })?;
        self.ind -= 1;
        self.line("}");
        self.line(format!("lid0 += {w};"));
        self.ind -= 1;
        self.line("}");
        self.line("if lid0 < n {");
        self.ind += 1;
        self.line("// Lanes part: the group's last threads, those under `n`.");
        let t = self.map(|r| format!("vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[{r}].as_ptr())), vdupq_n_u32(n))"));
        self.line(format!("let mut live = {t};"));
        self.line(format!("let {GID} = l.group[0] * l.block[0] + lid0;"));
        self.line("'chunk: {");
        self.ind += 1;
        self.stmt(n, &Cx { full: false, chunk: true, ..cx.clone() })?;
        self.ind -= 1;
        self.line("}");
        self.ind -= 1;
        self.line("}");
        Ok(())
    }

    /// The kernel's statement `n` for each chunk; if it calls a function with barriers, once a phase of it: every
    /// chunk's phase before any chunk's next, as every thread of a group meets the others at a barrier. A chunk's
    /// lanes that go on and its variables are saved at a phase's end (in `st`, a slot of each), and read again at
    /// the next's start: what the GPU keeps in its threads' registers across a barrier.
    fn phased_chunks(&mut self, n: usize, cx: &Cx) -> R<()> {
        let called = (n..n + self.v.size(n)).filter(|&i| self.v.kind(i) == Kind::Call).find_map(|i| self.phases(self.v.w(i, 3)).map(|p| (self.v.w(i, 3), p.len())));
        let Some((id, np)) = called else { return self.chunks(n, cx) };
        let bytes = self.state_bytes(id);
        let w = self.w;
        self.line("// Phases: each chunk's, then the next phase's (its barriers).");
        self.line(format!("let mut state: Vec<u8> = Vec::with_capacity(n.div_ceil({w}) as usize * {bytes});"));
        self.line("let st: *mut u8 = state.as_mut_ptr();");
        // Each phase's own loop of the chunks, its number a constant: the function inlined there is that phase's.
        for j in 0..np {
            self.line("{");
            self.ind += 1;
            self.line(format!("let phase = {j}u32;"));
            self.chunks(n, cx)?;
            self.ind -= 1;
            self.line("}");
        }
        Ok(())
    }

    /// Whether statement `s` is a barrier of the group's threads (a call of a function that is only one).
    fn is_barrier(&self, s: usize) -> bool {
        if self.v.kind(s) != Kind::Expr {
            return false;
        }
        let e = self.v.child(s, 0);
        let only = |a: usize, b: usize| {
            (a..b).any(|i| self.v.kind(i) == Kind::Builtin && Builtin::of(self.v.w(i, 0)) == Builtin::Barrier)
                && (a..b).all(|i| match self.v.kind(i) {
                    Kind::Block | Kind::Expr | Kind::Empty => true,
                    Kind::Return => self.v.w(i, 0) == 0,
                    Kind::Builtin => Builtin::of(self.v.w(i, 0)) == Builtin::Barrier,
                    Kind::Const => true,
                    _ => false,
                })
        };
        match self.v.kind(e) {
            Kind::Builtin => only(e, e + self.v.size(e)),
            Kind::Call => self.bodies.get(&self.v.w(e, 3)).is_some_and(|&b| self.v.w(b, 6) == 0 && only(b + 1, b + self.v.size(b))),
            _ => false,
        }
    }

    /// Function `id`'s statements in phases, if barriers part them: its top-level statements between them
    /// (`phase_parts`).
    fn phases(&self, id: u32) -> Option<Vec<Vec<Part>>> {
        // A group of one chunk: its barriers met where they are, no phases.
        if self.one {
            return None;
        }
        let &b = self.bodies.get(&id)?;
        let block = self.v.child(b, 0);
        if self.v.kind(block) != Kind::Block {
            return None;
        }
        let mut out = vec![Vec::new()];
        for c in self.v.children(block) {
            self.phase_parts(c, &mut out);
        }
        // A function that is only a barrier (`ukl_tg_barrier`) is one, not phases: a call of it elsewhere is refused.
        (out.len() > 1 && out.iter().any(|p| !p.is_empty())).then_some(out)
    }

    /// Top-level statement `c`'s parts, onto the phases `out`: a barrier ends a phase. A call of a function with
    /// phases (its arguments without effects, evaluated again in each) spans that function's: its first phase in
    /// the statement's phase, each next one a phase of its own. A loop of a constant count whose body's statements
    /// a barrier parts (`unrolled`) is its rounds one after another: each its counter set, then its body's parts.
    fn phase_parts(&self, c: usize, out: &mut Vec<Vec<Part>>) {
        if self.is_barrier(c) {
            out.push(Vec::new());
        } else if let Some((r, values, body)) = self.unrolled(c) {
            for x in values {
                out.last_mut().unwrap().push(Part::Set(r, x));
                for d in self.v.children(body) {
                    self.phase_parts(d, out);
                }
            }
        } else if let Some((_, np)) = self.phased_call(c) {
            out.last_mut().unwrap().push(Part::Sub(c, 0));
            for j in 1..np {
                out.push(vec![Part::Sub(c, j as u32)]);
            }
        } else {
            out.last_mut().unwrap().push(Part::S(c));
        }
    }

    /// Statement `c` as a loop of a constant count of rounds whose body a barrier parts: `{ r = a; for (; r < b;
    /// r++) body }`, its counter `r` written by nothing else and the body left by nothing but its end (at most 16
    /// rounds). Its counter's node, the counter's value in each round, and the body's block.
    fn unrolled(&self, c: usize) -> Option<(usize, Vec<u32>, usize)> {
        let v = &self.v;
        if v.kind(c) != Kind::Block || v.children(c).count() != 2 {
            return None;
        }
        let (init, f) = (v.child(c, 0), v.child(c, 1));
        let init = if v.kind(init) == Kind::Block && v.children(init).count() == 1 { v.child(init, 0) } else { init };
        if v.kind(init) != Kind::Expr || v.kind(f) != Kind::For || v.children(f).count() != 3 {
            return None;
        }
        let konst = |i: usize| (v.kind(i) == Kind::Const && v.w(i, 2) == 0).then(|| v.w(i, 1));
        let local = |i: usize| (v.kind(i) == Kind::Local && v.w(i, 2) == 0).then(|| v.w(i, 3));
        // `r = a`.
        let st = v.child(init, 0);
        if v.kind(st) != Kind::Store {
            return None;
        }
        let r = v.child(st, 0);
        let (var, a) = (local(r)?, konst(v.child(st, 1))?);
        // `r < b`.
        let (cond, body, step) = (v.child(f, 0), v.child(f, 1), v.child(f, 2));
        let cmp = if v.kind(cond) == Kind::Cast { v.child(cond, 0) } else { cond };
        if v.kind(cmp) != Kind::Bin || v.w(cmp, 0) != Op::Lt as u32 || M(v.w(cmp, 1)).signed() {
            return None;
        }
        let ld = v.child(cmp, 0);
        if v.kind(ld) != Kind::Load || local(v.child(ld, 0)) != Some(var) {
            return None;
        }
        let b = konst(v.child(cmp, 1))?;
        // `r++`.
        let up = if v.kind(step) == Kind::Expr { v.child(step, 0) } else { step };
        if v.kind(up) != Kind::Update || v.w(up, 0) != Op::Add as u32 || local(v.child(up, 0)) != Some(var) || konst(v.child(up, 1)) != Some(1) {
            return None;
        }
        // The body: a block that holds a barrier at its top, reads the counter only, and is left only at its end.
        if v.kind(body) != Kind::Block || !v.children(body).any(|d| self.is_barrier(d)) || b <= a || b - a > 16 {
            return None;
        }
        let end = body + v.size(body);
        // A `break` or `continue` of an inner loop (or a `break` of a switch) stays in the round.
        let inner = |i: usize, brk: bool| (body + 1..i).any(|q| (matches!(v.kind(q), Kind::While | Kind::For | Kind::Do) || (brk && v.kind(q) == Kind::Switch)) && i < q + v.size(q));
        if (body..end).any(|i| match v.kind(i) {
            Kind::Return => true,
            Kind::Break => !inner(i, true),
            Kind::Continue => !inner(i, false),
            _ => false,
        }) {
            return None;
        }
        if (body..end).any(|i| matches!(v.kind(i), Kind::Store | Kind::Update | Kind::Copy) && {
            let t = v.child(i, 0);
            (t..t + v.size(t)).any(|j| local(j) == Some(var))
        }) {
            return None;
        }
        Some((r, (a..b).collect(), body))
    }

    /// A slot of a phase's saved value: the bytes of the widest lanes, 8 a lane (`[uint32x4_t; 2P]` of NEON's
    /// 4-lane registers; AVX2's and AVX-512's hold 8 and 16 lanes a register, so not of `P`).
    fn slot(&self) -> usize {
        8 * self.w as usize
    }

    /// Variable node `local`'s number in its function (its parameters first, then its declarations in order):
    /// what names a variable, not its offset in the frame, which variables of scopes apart share (a loop's counter
    /// and a later declaration's), each its own Rust variable, of one value or each lane's apart.
    fn vid(&self, local: usize) -> u32 {
        self.v.w(local, 3) & crate::vector::VAR_IN_FUNCTION
    }

    /// The variables function `id` keeps (its locals but its parameters), by number (`vid`).
    fn kept(&self, id: u32) -> Vec<u32> {
        let b = self.bodies[&id];
        let np = self.v.w(b, 6) as usize;
        let mut offs: Vec<u32> = (b + 1..b + self.v.size(b)).filter(|&i| self.v.kind(i) == Kind::Local).map(|i| self.vid(i)).filter(|&o| o as usize >= np).collect();
        offs.sort();
        offs.dedup();
        offs
    }

    /// The slots function `id`'s kept variables take in its saved state, at most: a thread's structure of fields one
    /// a field (`locals` declares each field a variable of its own, and the state keeps each), anything else one.
    fn kept_slots(&self, id: u32) -> usize {
        let b = self.bodies[&id];
        self.kept(id)
            .into_iter()
            .map(|off| match self.mem_size(b, off) {
                // A thread's structure in memory: its rows, in the state itself (`locals`); one read where a call's
                // result lies, its variable's slot too.
                // One an instance's copy found cannot be read where it lies (`unaliased`) is memory too, as `locals`
                // declares it (an instance's, counted for every one: the state at most).
                Some(size) if !self.aliasable(b, off) || self.unaliased.iter().any(|&(_, o)| o == off) => self.mem_slots(size),
                Some(size) if self.copied_from_call(b, off) => self.mem_slots(size) + 1,
                Some(_) => 1,
                None => [true, false].map(|alias| self.fields(b, off, alias).map_or(1, |f| f.len())).into_iter().max().unwrap_or(1),
            })
            .sum()
    }

    /// Variable `off` of function `f` as a thread's structure kept in memory (`locals`' `mems` and `state_aliases`:
    /// neither fields nor an array, more than 8 bytes): its size.
    fn mem_size(&self, f: usize, off: u32) -> Option<u32> {
        if [true, false].iter().any(|&alias| self.fields(f, off, alias).is_some()) || self.array(f, off).is_some() {
            return None;
        }
        let end = f + self.v.size(f);
        let i = (f + 1..end).find(|&i| self.v.kind(i) == Kind::Local && self.vid(i) == off)?;
        let size = self.v.w(i, 1);
        // As `locals` keeps it: more than 8 bytes, or accessed past its first byte.
        let inner = (i..end).any(|j| self.v.kind(j) == Kind::Local && self.vid(j) == off && self.v.w(j, 2) != 0);
        (size > 8 || inner).then_some(size)
    }

    /// The state's slots a thread's structure in memory of `size` bytes takes: its row of each lane.
    fn mem_slots(&self, size: u32) -> usize {
        (size as usize * self.w as usize).div_ceil(self.slot())
    }

    /// A chunk's saved state of function `id`'s phases: its lanes that go on, then each variable kept.
    fn state_bytes(&self, id: u32) -> usize {
        let own = (1 + self.kept_slots(id)) * self.slot();
        // A called function's with phases after its own (`Part::Sub`).
        let sub = self.phases(id).into_iter().flatten().flatten().filter_map(|p| match p {
            Part::Sub(s, _) => self.phased_call(s).map(|(g, _)| self.state_bytes(g)),
            Part::S(_) | Part::Set(..) => None,
        });
        own + sub.max().unwrap_or(0)
    }

    /// Statement `s` as a call of a function with phases (its number and its phases' count), its arguments
    /// without effects.
    fn phased_call(&self, s: usize) -> Option<(u32, usize)> {
        if self.v.kind(s) != Kind::Expr {
            return None;
        }
        let e = self.v.child(s, 0);
        if self.v.kind(e) != Kind::Call || self.v.children(e).any(|a| self.effects(a)) {
            return None;
        }
        let g = self.v.w(e, 3);
        self.phases(g).map(|p| (g, p.len()))
    }

    /// Whether statement `n` reads the lanes' ids or calls a function (of the lanes' mask).
    fn of_lanes(&self, n: usize) -> bool {
        (n..n + self.v.size(n)).any(|i| match self.v.kind(i) {
            Kind::Call | Kind::Inline => true,
            Kind::Builtin => matches!(Builtin::of(self.v.w(i, 0)), Builtin::LocalId | Builtin::GlobalId | Builtin::SubGroupLocalId),
            _ => false,
        })
    }

    /// Function number `id`'s `Body`: a Rust function of the caller's mask and its parameters.
    /// Function `id`'s instance (`Inst`) at width `w`: the module's, or `NARROW` (`Em::narrow`), its prelude's names
    /// `_n`'s.
    fn body(&mut self, id: u32, shapes: &[Sh], full: bool, valid: &[u32], w: u32) -> R<()> {
        let (mw, mp) = (self.w, self.p);
        (self.w, self.p) = (w, w / self.l);
        let at = self.out.len();
        let done = self.body_at(id, shapes, full, valid);
        (self.w, self.p) = (mw, mp);
        done?;
        if w != mw {
            let text = narrow_names(&self.out[at..], &narrow_text());
            self.out.replace_range(at.., &text);
        }
        Ok(())
    }

    fn body_at(&mut self, id: u32, shapes: &[Sh], full: bool, valid: &[u32]) -> R<()> {
        self.cur = Some(id);
        let n = self.bodies[&id];
        let ctx = self.inst(id, shapes, full, valid, self.w);
        let v = &self.v;
        let ret = M(v.w(n, 4));
        let np = v.w(n, 6) as usize;
        let params: Vec<(u32, M)> = (0..np).map(|k| (k as u32, M(v.w(n, 8 + 2 * k)))).collect();
        let mut ps = vec!["l: &Launch".to_string(), "lid0: u32".to_string()];
        if !full {
            ps.push(format!("k: [uint32x4_t; {}]", self.p));
        }
        self.runs.clear();
        self.iota_params.clear();
        self.one_run();
        for (k, &(off, m)) in params.iter().enumerate() {
            let name = format!("x{off}");
            // A parameter the function writes: a mutable binding.
            let mt = if self.writes_var(n, off) { "mut " } else { "" };
            let var = if m.is_agg() && matches!(shapes.get(k), Some(Sh::L)) {
                // An aggregate at each lane's own address (an element of a thread's array of structures, at each
                // lane's index): those addresses, its fields read at each.
                ps.push(format!("{name}: [uint32x4_t; {}]", 2 * self.p));
                Var { name: name.clone(), m: M::PTR, lanes: false, iota: false, fixed: Some(V::L(name, M::PTR)) }
            } else if m.is_agg() && let Some(&Sh::Arg(r)) = shapes.get(k) {
                // The kernel's structure argument `r`: its name, as a buffer's.
                let name = format!("arg{r}");
                ps.push(format!("{name}: *const u8"));
                Var { name, m: M::PTR, lanes: false, iota: false, fixed: None }
            } else if m.is_agg() && !matches!(shapes.get(k), Some(Sh::At(..))) {
                ps.push(format!("{name}: *const u8"));
                Var { name, m: M::PTR, lanes: false, iota: false, fixed: None }
            } else {
                match shapes.get(k).copied().unwrap_or(Sh::S) {
                    Sh::Arg(r) => {
                        let name = format!("arg{r}");
                        ps.push(format!("{mt}{name}: *const u8"));
                        Var { name, m, lanes: false, iota: false, fixed: None }
                    }
                    Sh::Gid => Var { name, m, lanes: false, iota: false, fixed: Some(V::Iota(GID.into(), m)) },
                    Sh::Ref(r) => {
                        ps.push(format!("{name}: &mut {}", self.ty(M(r), true)?));
                        Var { name: name.clone(), m: M::PTR, lanes: false, iota: false, fixed: Some(V::Ref(format!("(*{name})"), M(r))) }
                    }
                    Sh::Arr(e, b) => {
                        let regs = if b == 8 { 2 * self.p } else { self.p };
                        ps.push(format!("{name}: &mut [[uint32x4_t; {regs}]; {e}]"));
                        Var { name: name.clone(), m: M::PTR, lanes: false, iota: false, fixed: Some(V::Arr(format!("(*{name})"), e, b)) }
                    }
                    Sh::In(r) => {
                        let name = format!("arg{r}_{name}");
                        ps.push(format!("{mt}{name}: {}", self.ty(m, false)?));
                        Var { name, m, lanes: false, iota: false, fixed: None }
                    }
                    Sh::S => {
                        ps.push(format!("{mt}{name}: {}", self.ty(m, false)?));
                        Var { name, m, lanes: false, iota: false, fixed: None }
                    }
                    Sh::L => {
                        ps.push(format!("{mt}{name}: {}", self.ty(m, true)?));
                        self.lanes.insert((ctx, off), true);
                        Var { name, m, lanes: true, iota: false, fixed: None }
                    }
                    Sh::Iota | Sh::Run(_) => {
                        ps.push(format!("{name}: u32"));
                        if let Sh::Run(b) = shapes[k] {
                            self.runs.insert(name.clone(), b);
                        } else {
                            self.iota_params.insert(name.clone(), (id, k));
                        }
                        Var { name: name.clone(), m, lanes: false, iota: false, fixed: Some(V::Iota(name, m)) }
                    }
                    Sh::Lin => {
                        ps.push(format!("{name}f: u32"));
                        ps.push(format!("{name}s: u32"));
                        Var { name: name.clone(), m, lanes: false, iota: false, fixed: Some(V::Lin(format!("{name}f"), format!("{name}s"))) }
                    }
                    Sh::At(scale, ix, r) => {
                        let (b, i) = (r.map(|r| format!("arg{r}")).unwrap_or(format!("{name}b")), format!("{name}i"));
                        ps.push(format!("{b}: *const u8"));
                        let idx = match ix {
                            Ix::Gid => V::Iota(GID.into(), M::U32),
                            Ix::Iota => {
                                ps.push(format!("{i}: u32"));
                                V::Iota(i, M::U32)
                            }
                            Ix::Lin => {
                                ps.push(format!("{i}f: u32"));
                                ps.push(format!("{i}s: u32"));
                                V::Lin(format!("{i}f"), format!("{i}s"))
                            }
                            Ix::L => {
                                ps.push(format!("{i}: {}", self.ty(M::U32, true)?));
                                V::L(i, M::U32)
                            }
                        };
                        Var { name, m, lanes: false, iota: false, fixed: Some(V::At { base: b, idx: Box::new(idx), scale }) }
                    }
                }
            };
            self.vars.insert((ctx, off), var);
        }
        let phases = self.phases(id);
        if phases.is_some() {
            if ret != M::VOID {
                return err("a function with barriers that returns a value");
            }
            ps.push("phase: u32".into());
            ps.push("st: *mut u8".into());
        }
        let rl = self.rets.get(&ctx).copied().unwrap_or(false);
        let rt = if ret == M::VOID { String::new() } else { format!(" -> {}", self.result_ty(ret, rl)?) };
        let called = self.called.get(self.v.w(n, 1) as usize).copied().unwrap_or(false);
        if let Some(name) = self.names.get(self.v.w(n, 1) as usize) {
            self.line(format!("/// `{name}`."));
        }
        let attr = self.out.len();
        self.line("#[inline(always)]");
        let body = self.out.len();
        self.line(format!("unsafe fn {}({}){rt} {{", fname(id, shapes, full, valid, self.w != self.mw), ps.join(", ")));
        self.ind += 1;
        self.wide.clear();
        let gid = self.out.len();
        self.line(format!("let {GID} = l.group[0] * l.block[0] + lid0;"));
        let gid_end = self.out.len();
        self.top = self.out.len();
        self.hoisted.clear();
        self.valid = valid.iter().map(|&k| (k, 1)).collect();
        // Its variables, each declared once at its start (a scope's are its function's in C's sense here).
        let locals = self.locals(n, ctx, &params, phases.is_some())?;
        // A parameter of a shape its calls give (consecutive lanes, each lane's address) that the function writes, or
        // one of one value it writes each lane's value to (as a pass found): a variable of each lane's, from it.
        for &(off, _) in &params {
            let Some(var) = self.vars.get(&(ctx, off)).cloned() else { continue };
            let f = match var.fixed.clone() {
                Some(V::Ref(..) | V::Arr(..)) => continue,
                Some(f) => f,
                None if !var.lanes && !var.m.is_agg() && self.lanes.get(&(ctx, off)).copied().unwrap_or(false) => V::S(var.name.clone(), var.m),
                None => continue,
            };
            if !self.writes_var(n, off) {
                continue;
            }
            let name = format!("{}_w", var.name);
            let l = if var.m == M::B { self.mask(&f)? } else { self.lanes(&f, var.m)? };
            self.line(format!("let mut {name}: {} = {l};", self.ty(var.m, true)?));
            self.vars.insert((ctx, off), Var { name, m: var.m, lanes: true, iota: false, fixed: None });
        }
        if phases.is_some() && self.arrays.keys().any(|k| k.0 == ctx) {
            return err("a thread's array in a function with barriers");
        }
        // Each type's lane variables declared in one line (`let [mut x1, mut x2] = [[Z; 8]; 2];`).
        let mut groups: BTreeMap<u32, Vec<&str>> = BTreeMap::new();
        for var in &locals {
            if var.lanes {
                groups.entry(if wide(var.m) { 2 * self.p } else { self.p }).or_default().push(&var.name);
                continue;
            }
            let init = if var.m == M::B { "false".into() } else if var.m == M::PTR { "core::ptr::null()".into() } else { "0".to_string() };
            self.line(format!("let mut {}: {} = {init};", var.name, self.ty(var.m, var.lanes)?));
        }
        for (regs, names) in groups {
            match names.as_slice() {
                [one] => self.line(format!("let mut {one} = [Z; {regs}];")),
                names => self.line(format!("let [{}] = [[Z; {regs}]; {}];", names.iter().map(|n| format!("mut {n}")).collect::<Vec<_>>().join(", "), names.len())),
            }
        }
        self.fn_exits = self.mask_exits.len();
        if full {
            self.line(format!("let mut live = {};", self.ones()));
        } else {
            self.line("let mut live = k;");
        }
        let res = if ret == M::VOID {
            None
        } else {
            let init = if ret.is_agg() {
                if rl { format!("[[0u8; {}]; {}]", ret.bytes(), self.w) } else { format!("[0u8; {}]", ret.bytes()) }
            } else if rl {
                self.zeros_of(ret)
            } else if ret == M::B {
                "false".into()
            } else if ret == M::PTR {
                "core::ptr::null()".into()
            } else {
                "0".into()
            };
            self.line(format!("let mut res: {} = {init};", self.result_ty(ret, rl)?));
            Some(("res".to_string(), ret, rl))
        };
        // An instance of some lanes called where none runs (a side that rejoins runs whether or not a lane takes it,
        // `sides`) does nothing: its loads and stores of one value would run, at addresses no lane has (`sk_vput`'s
        // through a null block, under `sk_group_emit`'s `if (b != 0 && lid == 0)` in its counting pass). Only its own:
        // a function it calls returns so itself.
        if !full && phases.is_none() && self.reads_out_here(n) {
            let any = self.any("live");
            self.line(format!("if !{any} {{ return{}; }}", if res.is_some() { " res" } else { "" }));
        }
        let cx = Cx { cur: "live".into(), divergent: false, live: "live".into(), res: res.clone(), brk: None, exit: None, next: None, cont: None, kernel: false, ctx, body: id, full, looped: None, region: None, chunk: false, phased: false, left: false, cold: false };
        self.risky = false;
        if let Some(phases) = phases {
            // Its phases, between its barriers: the one the kernel runs now, its state the last phase's.
            // Each phase reads back the locals its own code names, and keeps those it writes that a later phase names
            // (phase 0: every one a later phase names, so a local first read there reads its start). The state lies
            // where it is between phases, so a local a phase does not write keeps the value it was kept with.
            let slot = self.slot();
            let p = self.p;
            self.line("if phase > 0 {");
            self.ind += 1;
            self.line(format!("live = (st as *const [uint32x4_t; {p}]).read_unaligned();"));
            self.line(format!("if !{} {{ return; }}", self.any("live")));
            self.ind -= 1;
            self.line("}");
            let mut blocks: Vec<(usize, usize, usize)> = Vec::new();
            for (j, stmts) in phases.iter().enumerate() {
                self.line(format!("if phase == {j} {{"));
                self.ind += 1;
                let reads_at = self.out.len();
                self.line("'phase: {");
                self.ind += 1;
                // A later phase's lanes are those that went on: a mask, whatever the instance's.
                let pcx = Cx { phased: true, full: full && j == 0, ..cx.clone() };
                // Its own statements in runs; a called function's phase `k`, its state after this one's.
                let mut run: Vec<usize> = Vec::new();
                for part in stmts.iter().copied().chain([Part::Sub(usize::MAX, 0)]) {
                    match part {
                        Part::S(s) => run.push(s),
                        Part::Set(r, x) => {
                            if !run.is_empty() {
                                self.seq(&std::mem::take(&mut run), &pcx, None)?;
                            }
                            let Some(var) = self.vars.get(&(ctx, self.vid(r))).cloned() else { return err("an unrolled loop's counter undeclared") };
                            let x = literal(var.m, u64::from(x))?;
                            if var.lanes {
                                self.line(format!("{} = [vdupq_n_u32({x}); {}];", var.name, self.p));
                            } else {
                                self.line(format!("{} = {x};", var.name));
                            }
                        }
                        Part::Sub(s, k) => {
                            if !run.is_empty() {
                                self.seq(&std::mem::take(&mut run), &pcx, None)?;
                            }
                            if s != usize::MAX {
                                // After this function's own state: its lanes, then each variable `locals` declares.
                                if locals.len() > self.kept_slots(id) {
                                    return err("a function's state of phases past its slots");
                                }
                                self.sub = Some((k, (1 + self.kept_slots(id)) * slot));
                                self.seq(&[s], &pcx, None)?;
                                self.sub = None;
                            }
                        }
                    }
                }
                self.ind -= 1;
                self.line("}");
                let keeps_at = self.out.len();
                self.ind -= 1;
                self.line("}");
                blocks.push((reads_at, keeps_at, self.ind + 1));
            }
            // Which locals each phase's code names, then its reads and keeps written in, the last phase's first.
            let named: Vec<Vec<bool>> = blocks.iter().map(|&(a, b, _)| locals.iter().map(|v| names(&self.out[a..b], &v.name)).collect()).collect();
            let written: Vec<Vec<bool>> = blocks.iter().map(|&(a, b, _)| locals.iter().map(|v| writes(&self.out[a..b], &v.name)).collect()).collect();
            let ind = self.ind;
            for (j, &(reads_at, keeps_at, at)) in blocks.iter().enumerate().rev() {
                self.ind = at;
                let mark = self.out.len();
                if j + 1 < blocks.len() {
                    self.line(format!("(st as *mut [uint32x4_t; {p}]).write_unaligned(live);"));
                    for (i, var) in locals.iter().enumerate() {
                        if named[j + 1..].iter().any(|n| n[i]) && (j == 0 || written[j][i]) {
                            let t = self.ty(var.m, var.lanes)?;
                            self.line(format!("(st.add({}) as *mut {t}).write_unaligned({});", (i + 1) * slot, var.name));
                        }
                    }
                }
                let keeps = self.out.split_off(mark);
                self.out.insert_str(keeps_at, &keeps);
                let mark = self.out.len();
                if j > 0 {
                    for (i, var) in locals.iter().enumerate().filter(|&(i, _)| named[j][i]) {
                        let t = self.ty(var.m, var.lanes)?;
                        self.line(format!("{} = (st.add({}) as *const {t}).read_unaligned();", var.name, (i + 1) * slot));
                    }
                }
                let reads = self.out.split_off(mark);
                self.out.insert_str(reads_at, &reads);
            }
            self.ind = ind;
        } else {
            self.stmt(self.v.child(n, 0), &cx)?;
        }
        if self.risky != self.risky_insts.contains(&ctx) {
            if self.risky { self.risky_insts.insert(ctx) } else { self.risky_insts.remove(&ctx) };
            self.again = true;
        }
        if res.is_some() && !self.out.ends_with("return res;\n") {
            self.line("res");
        }
        self.ind -= 1;
        self.line("}");
        // The thread's id, where the function reads it.
        if !self.out[gid_end..].contains(GID) {
            self.out.replace_range(gid..gid_end, "");
        }
        // Of the kernels whose instances are shared (`sharing`, the delta operations'), whether a call is inlined is
        // Rust's: a function the source declares a call (`noinline`: `UKL_SHARED`, `UKL_LARGE`, `UKL_COLD`) one,
        // `#[inline(never)]`; another (`UKL_INLINE`) of `INLINE_LINES` lines or fewer `#[inline]`, a longer one no
        // hint. Of other kernels, an instance is inlined (its own code, specialized by its shapes), but one the source
        // declares a call past `CALLED_LINES`: the library's functions it calls are the compiler's (`lib_rs`).
        let lines = self.out[body..].matches('\n').count();
        let ind = "    ".repeat(self.ind);
        if self.sharing {
            let hint = if called { format!("{ind}#[inline(never)]\n") } else if lines <= INLINE_LINES { format!("{ind}#[inline]\n") } else { String::new() };
            self.out.replace_range(attr..body, &hint);
        } else if called && lines > CALLED_LINES {
            self.out.replace_range(attr..body, &format!("{ind}#[inline(never)]\n"));
        }
        Ok(())
    }

    /// Whether function body `b` is written once for its calls, their arguments' shapes joined (`Em::joined`): a
    /// function the source declares a call, or one of more than `JOIN_NODES` nodes, whose instances' text would
    /// outweigh what one value's specialization saves.
    fn joins(&self, b: usize) -> bool {
        self.called.get(self.v.w(b, 1) as usize).copied().unwrap_or(false) || self.v.size(b) > if self.sharing { crate::vector::GROUP_JOIN_NODES } else { crate::vector::JOIN_NODES }
    }

    /// Function `id`'s instance of `shapes`' number.
    fn inst(&mut self, id: u32, shapes: &[Sh], full: bool, valid: &[u32], w: u32) -> u32 {
        let k = self.insts.len() as u32;
        *self.insts.entry((id, shapes.to_vec(), full, valid.to_vec(), w)).or_insert(k)
    }

    /// Whether every lane's own element of the kernel's buffer `k` is valid here.
    fn is_valid(&self, k: u32) -> bool {
        self.valid.iter().any(|v| v.0 == k)
    }

    /// Whether address `a`, of `m`, is every lane's own element of the kernel's buffer: that buffer.
    fn own(&self, a: &V, m: M) -> Option<u32> {
        match a {
            V::At { base, idx, scale } if *scale == m.bytes() && matches!(&**idx, V::Iota(f, _) if f == GID) => root(base),
            _ => None,
        }
    }

    /// An access of `a` (of `m`) where all lanes run: every lane's own element of its buffer is valid after it.
    fn accessed(&mut self, a: &V, m: M, cx: &Cx) {
        if cx.full
            && let Some(k) = self.own(a, m)
            && !self.is_valid(k)
        {
            let d = self.ind;
            self.valid.push((k, d));
        }
    }

    /// Whether function `b`'s first statement, which every call runs, reads or writes through its parameter `k`.
    fn first_access(&self, b: usize, k: usize) -> bool {
        let off = k as u32;
        let mut s = self.v.child(b, 0);
        while self.v.kind(s) == Kind::Block {
            let Some(c) = self.v.children(s).next() else { return false };
            s = c;
        }
        if !matches!(self.v.kind(s), Kind::Expr | Kind::Return) || (s..s + self.v.size(s)).any(|i| matches!(self.v.kind(i), Kind::Logic | Kind::Cond | Kind::Comma)) {
            return false;
        }
        (s..s + self.v.size(s)).any(|i| {
            let through = |a: usize| self.loaded(a) == Some(off);
            match self.v.kind(i) {
                Kind::Builtin => matches!(Builtin::of(self.v.w(i, 0)), Builtin::AtomicLoad | Builtin::AtomicStore) && through(self.v.child(i, 0)),
                Kind::Load | Kind::Store => !M(self.v.w(i, 0)).is_agg() && through(self.v.child(i, 0)),
                _ => false,
            }
        })
    }

    /// Function `n`'s (context `ctx`'s) variables but its parameters, as accessed: each a Rust variable.
    /// In a function with phases (`phased`), a thread's structure in memory lives in the chunk's saved state, after
    /// its variables' slots: its address, which a pointer kept across a barrier holds, is the same in every phase,
    /// and its bytes are kept with it (in the frame, a later phase's call would read a new frame's zeros).
    fn locals(&mut self, n: usize, ctx: u32, params: &[(u32, M)], phased: bool) -> R<Vec<Var>> {
        let mut out: BTreeMap<u32, Var> = BTreeMap::new();
        let mut arrays = std::collections::BTreeSet::new();
        let mut in_state: Vec<(String, u32)> = Vec::new();
        let end = n + self.v.size(n);
        for i in n + 1..end {
            if self.v.kind(i) != Kind::Local {
                continue;
            }
            let off = self.vid(i);
            if params.iter().any(|&(o, _)| o == off) || out.contains_key(&off) || arrays.contains(&off) {
                continue;
            }
            // A thread's structure: each field its own variable, as a scalar is.
            if let Some(fields) = self.fields(n, off, !self.unaliased.contains(&(ctx, off))) {
                for &(byte, m) in &fields {
                    let key = field_key(off, byte);
                    let lanes = self.lanes.get(&(ctx, key)).copied().unwrap_or(false);
                    let iota = !lanes && m.bytes() == 4 && self.iotas.contains(&(ctx, key));
                    out.insert(key, Var { name: format!("x{off}_{byte}"), m, lanes, iota, fixed: self.refs.get(&(ctx, key)).cloned() });
                }
                self.structs.insert((ctx, off), fields);
                arrays.insert(off);
                continue;
            }
            // A thread's array: each element the chunk's lanes' registers (of 8 bytes, its halves').
            if let Some((elems, bytes)) = self.array(n, off) {
                let name = format!("x{off}");
                let (regs, zero) = if bytes == 8 { (2 * self.p, self.zeros_of(M::U64)) } else { (self.p, self.zeros_of(M::U32)) };
                self.line(format!("let mut {name}: [[uint32x4_t; {regs}]; {elems}] = [{zero}; {elems}];"));
                self.arrays.insert((ctx, off), (name, elems, bytes));
                arrays.insert(off);
                continue;
            }
            // A thread's structure of other uses (copied into more than once, its address passed, or copied once from
            // bytes it cannot be read where they lie: `unaliased`, as each lane's choice of two structures): its bytes,
            // a row a lane, read and written as memory is. (One of a pointer's size or less is one, not a scalar,
            // where it is accessed past its first byte.)
            let inner = (i..end).any(|j| self.v.kind(j) == Kind::Local && self.vid(j) == off && self.v.w(j, 2) != 0);
            // One its copy found cannot be read where it lies (`unaliased`) is memory too: past `FIELDS_BYTES` it is
            // not held as fields.
            let aliased = self.aliasable(n, off) && !self.unaliased.contains(&(ctx, off));
            if self.v.w(i, 1) > 8 && aliased && phased && self.copied_from_call(n, off) {
                in_state.push((format!("x{off}_st"), self.v.w(i, 1)));
                self.state_aliases.insert((ctx, off), format!("x{off}_st"));
            }
            if (self.v.w(i, 1) > 8 || inner) && !aliased {
                let (name, size) = (format!("x{off}"), self.v.w(i, 1));
                // An alias an earlier pass took (its source then unwritten) is not one now.
                self.aliases.remove(&(ctx, off));
                // In a function with phases it lies in the chunk's saved state, a row a lane (a later phase's frame has
                // not the first's).
                if phased {
                    in_state.push((name.clone(), size));
                    self.mem_one.remove(&(ctx, off));
                // One copy where every write of it is of one value (`ONE`): its bytes are the same in every lane.
                } else if (i..end).all(|j| self.v.kind(j) != Kind::Local || self.vid(j) != off || self.v.one(j)) {
                    self.line(format!("let mut {name} = [0u8; {size}];"));
                    self.mem_one.insert((ctx, off));
                } else {
                    self.line(format!("let mut {name} = [[0u8; {size}]; {}];", self.w));
                    self.mem_one.remove(&(ctx, off));
                }
                self.mems.insert((ctx, off), (name, size));
                arrays.insert(off);
                continue;
            }
            // Its type: an access's (a load's, a store's, an update's) of its size, else its first access's, else (a
            // variable only its address passed, a callee writing it) the unsigned integer of its size.
            let size = self.v.w(i, 1);
            let m = (i..end)
                .filter(|&j| self.v.kind(j) == Kind::Local && self.vid(j) == off && self.v.w(j, 2) == 0)
                .filter_map(|j| self.access_type(j))
                .find(|m| m.bytes() == size && !m.is_agg())
                .or_else(|| self.access_type(i))
                .unwrap_or(match size {
                    1 => M::U8,
                    2 => M::U16,
                    8 => M::U64,
                    _ => M::U32,
                });
            let lanes = self.lanes.get(&(ctx, off)).copied().unwrap_or(false);
            let iota = !lanes && m.bytes() == 4 && self.iotas.contains(&(ctx, off));
            out.insert(off, Var { name: format!("x{off}"), m, lanes, iota, fixed: self.refs.get(&(ctx, off)).cloned() });
        }
        // After the lanes' slot and each variable's (`kept_slots` counts them all). Not zeroed: a C local's bytes are
        // what it writes first.
        let mut at = (1 + out.len()) * self.slot();
        for (name, size) in in_state {
            let ty = format!("[[u8; {size}]; {}]", self.w);
            self.line(format!("let {name}: &mut {ty} = &mut *(st.add({at}) as *mut {ty});"));
            at += self.mem_slots(size) * self.slot();
        }
        for (off, var) in &out {
            self.vars.insert((ctx, *off), var.clone());
        }
        Ok(out.into_values().collect())
    }

    /// The bytes past which a structure read or written whole is held in memory, not as fields (`fields`).
    const FIELDS_BYTES: u32 = 64;

    /// If variable `off` of function `f` is a thread's structure of fields (more than one): each field's byte and
    /// type, in order. Each access of it is a scalar's load, store or update at it plus a constant (a field), or a
    /// copy of it whole (from bytes or into them), or a read of it whole (an aggregate argument): its address is
    /// not otherwise passed or kept. Its fields do not overlap. Where it is read whole (copied from, passed, returned,
    /// loaded) every byte is a field's: the bytes no access names are fields too (`gaps`), which a copy into it
    /// fills and a read of it whole writes.
    fn fields(&self, f: usize, off: u32, alias: bool) -> Option<Vec<(u32, M)>> {
        let mut size = 0;
        let mut whole = false;
        let mut fields: Vec<(u32, M)> = Vec::new();
        for i in f + 1..f + self.v.size(f) {
            if self.v.kind(i) != Kind::Local || self.vid(i) != off {
                continue;
            }
            size = self.v.w(i, 1);
            // Its address: it, plus constants (a field of a field).
            let (mut at, mut byte) = (i, self.v.w(i, 2));
            let mut r = self.parent(i)?;
            while let Some((l, b)) = self.local_field(r)
                && l == i
            {
                (at, byte) = (r, b);
                r = self.parent(r)?;
            }
            let m = match self.v.kind(r) {
                Kind::Load | Kind::Store => M(self.v.w(r, 0)),
                Kind::Update => M(self.v.w(r, 1)),
                // Whole: copied into, or from (read whole).
                Kind::Copy if at == i && byte == 0 => {
                    whole |= self.v.child(r, 1) == i;
                    continue;
                }
                // Its bytes zeroed (an initializer list's fill): each field's in them set to 0 (`zero`).
                Kind::Zero if at == i => continue,
                // Whole: an aggregate argument (passed as its bytes' address), or the function's result.
                Kind::Call | Kind::Return if at == i && byte == 0 && (self.v.kind(r) == Kind::Return || self.agg_arg(r, i)) => {
                    whole = true;
                    continue;
                }
                _ => return None,
            };
            if self.v.child(r, 0) != at {
                return None;
            }
            if m.is_agg() {
                // Read whole (an aggregate argument).
                if at == i && byte == 0 && self.v.kind(r) == Kind::Load {
                    whole = true;
                    continue;
                }
                return None;
            }
            if !fields.contains(&(byte, m)) {
                fields.push((byte, m));
            }
        }
        if fields.is_empty() || (fields.len() == 1 && fields[0].1.bytes() == size) {
            return None;
        }
        fields.sort_by_key(|f| f.0);
        let fits = fields.windows(2).all(|w| w[0].0 + w[0].1.bytes() <= w[1].0) && fields.last().is_some_and(|l| l.0 + l.1.bytes() <= size);
        if !fits {
            return None;
        }
        if whole {
            // Copied into from memory and only read: read where it is (`aliasable`), not each byte loaded; unless
            // its copy found it cannot be (`unaliased`).
            if alias && self.aliasable(f, off) {
                return None;
            }
            // A large one copied, passed or returned whole: its bytes a row a lane (`mem`), each copy of it whole a
            // row's, its fields read and written where they lie. Held as fields, a copy is a load and a write a
            // field (`Ix`'s 184 bytes of keys, 46 gathers), and a read of it whole (a call's argument, the result)
            // builds its rows from them.
            if size > Self::FIELDS_BYTES {
                return None;
            }
            let named = fields.clone();
            let mut at = 0;
            for (b, m) in named.iter().copied().chain([(size, M::VOID)]) {
                fields.extend(gaps(at, b));
                at = b + m.bytes();
            }
            fields.sort_by_key(|f| f.0);
        }
        Some(fields)
    }

    /// Whether node `a` is call `call`'s argument for an aggregate parameter.
    fn agg_arg(&self, call: usize, a: usize) -> bool {
        let Some(&b) = self.bodies.get(&self.v.w(call, 3)) else { return false };
        let Some(k) = self.v.children(call).position(|c| c == a) else { return false };
        M(self.v.w(b, 8 + 2 * k)).is_agg()
    }

    /// Whether function `f` copies a call's result whole into its variable `off`.
    fn copied_from_call(&self, f: usize, off: u32) -> bool {
        (f + 1..f + self.v.size(f)).any(|i| {
            self.v.kind(i) == Kind::Copy && {
                let (d, s) = (self.v.child(i, 0), self.v.child(i, 1));
                self.v.kind(d) == Kind::Local && self.vid(d) == off && self.v.w(d, 2) == 0 && self.v.kind(s) == Kind::Call
            }
        })
    }

    /// Whether call `call`'s callee may write through its argument `a` (a pointer): a store, an update, a zeroing or a
    /// copy whose address holds its parameter, a builtin given it, or a call that may write through it in turn. Where
    /// the tape does not say, it may.
    fn writes_arg(&self, call: usize, a: usize, depth: u32) -> bool {
        let Some(&b) = self.bodies.get(&self.v.w(call, 3)) else { return true };
        let Some(k) = self.v.children(call).position(|c| c == a) else { return true };
        if depth > 32 {
            return true;
        }
        let has = |t: usize| (t..t + self.v.size(t)).any(|j| self.v.kind(j) == Kind::Local && self.vid(j) == k as u32);
        (b..b + self.v.size(b)).any(|i| match self.v.kind(i) {
            Kind::Store | Kind::Update | Kind::Zero | Kind::Copy => has(self.v.child(i, 0)),
            Kind::Builtin => self.v.children(i).any(has),
            Kind::Call => self.v.children(i).any(|c| has(c) && self.writes_arg(i, c, depth + 1)),
            _ => false,
        })
    }

    /// Whether variable `off` of function `f` is copied into whole, from memory or a call's result (not another
    /// variable), and only read after (`Kind::Copy`'s alias).
    fn aliasable(&self, f: usize, off: u32) -> bool {
        (f + 1..f + self.v.size(f)).any(|i| {
            self.v.kind(i) == Kind::Copy && {
                let (d, s) = (self.v.child(i, 0), self.v.child(i, 1));
                self.v.kind(d) == Kind::Local && self.vid(d) == off && self.v.w(d, 2) == 0 && self.v.kind(s) != Kind::Local && self.only_read(d, i)
            }
        })
    }

    /// Whether function `n` writes its variable `off` (a store or an update of it).
    fn writes_var(&self, n: usize, off: u32) -> bool {
        (n + 1..n + self.v.size(n)).any(|i| {
            matches!(self.v.kind(i), Kind::Store | Kind::Update) && {
                let a = self.v.child(i, 0);
                self.v.kind(a) == Kind::Local && self.v.w(a, 2) == 0 && self.vid(a) == off
            }
        })
    }

    /// If node `a` is a thread's structure whole (`fields`): its fields.
    fn struct_of(&self, a: usize, cx: &Cx) -> Option<Vec<(u32, M)>> {
        (self.v.kind(a) == Kind::Local && self.v.w(a, 2) == 0).then(|| self.structs.get(&(cx.ctx, self.vid(a))).cloned()).flatten()
    }

    /// Field `byte` of the thread's structure at node `a`: its value.
    fn field_value(&mut self, a: usize, byte: u32, cx: &Cx) -> R<V> {
        let Some(var) = self.vars.get(&(cx.ctx, field_key(self.vid(a), byte))).cloned() else { return err("a structure's field undeclared") };
        Ok(if var.lanes {
            if var.m == M::B { V::K(var.name) } else { V::L(var.name, var.m) }
        } else if var.iota {
            V::Iota(var.name, var.m)
        } else {
            V::S(var.name, var.m)
        })
    }

    /// A thread's structure at node `a`, read whole (an aggregate argument, passed as its bytes' address): its
    /// fields written to bytes of the thread's own, one value's or each lane's (then `V::At`, a lane's at its row).
    fn struct_bytes(&mut self, a: usize, cx: &Cx) -> R<V> {
        let fields = self.struct_of(a, cx).expect("a structure");
        let size = self.v.w(a, 1);
        let vals: Vec<(u32, M, V)> = fields.iter().map(|&(b, m)| Ok((b, m, self.field_value(a, b, cx)?))).collect::<R<_>>()?;
        let t = self.tmp();
        if vals.iter().all(|v| matches!(v.2, V::S(..))) {
            self.line(format!("let mut {t} = [0u8; {size}];"));
            for (b, m, v) in vals {
                let V::S(x, xm) = v else { unreachable!() };
                self.line(format!("({t}.as_mut_ptr().add({b}) as *mut {}).write_unaligned({});", self.ty(m, false)?, conv(&x, xm, m)));
            }
            return Ok(V::S(format!("{t}.as_ptr()"), M::PTR));
        }
        let w = self.w;
        self.line(format!("let mut {t} = [[0u8; {size}]; {w}];"));
        let mut each = Vec::new();
        for (b, m, v) in &vals {
            let V::S(x, xm) = self.lane_of(v)? else { return err("a field's value at a lane") };
            each.push(format!("({t}[j].as_mut_ptr().add({b}) as *mut {}).write_unaligned({});", self.ty(*m, false)?, conv(&x, xm, *m)));
        }
        self.line(format!("for j in 0..{w} {{ {} }}", each.join(" ")));
        Ok(V::At { base: format!("({t}.as_ptr() as *const u8)"), idx: Box::new(V::Iota("0u32".into(), M::U32)), scale: size })
    }

    /// Address `a` as a variable plus constants (`Local` plus `Const`s): the variable's node and the byte.
    fn local_field(&self, a: usize) -> Option<(usize, u32)> {
        if self.v.kind(a) != Kind::Bin || Op::of(self.v.w(a, 0)) != Op::Add {
            return None;
        }
        let (l, c) = (self.v.child(a, 0), self.v.child(a, 1));
        if self.v.kind(c) != Kind::Const || self.v.w(c, 2) != 0 {
            return None;
        }
        let (l, at) = match self.v.kind(l) {
            Kind::Local => (l, self.v.w(l, 2)),
            _ => self.local_field(l)?,
        };
        Some((l, at + self.v.w(c, 1)))
    }

    /// If variable `off` of function `f` is a thread's array: its elements and their bytes (4 or 8). It is more than
    /// 8 bytes, and each access of it is an integer's of that size, a load, store or update at it or at it plus an
    /// offset (`elem`), which nothing else reads (its address is not passed or kept).
    fn array(&self, f: usize, off: u32) -> Option<(u32, u32)> {
        let mut size = 0;
        let mut bytes = 0;
        for i in f + 1..f + self.v.size(f) {
            if self.v.kind(i) != Kind::Local || self.vid(i) != off {
                continue;
            }
            size = self.v.w(i, 1);
            let q = self.parent(i)?;
            let at = if self.v.kind(q) == Kind::Bin && Op::of(self.v.w(q, 0)) == Op::Add && self.v.child(q, 0) == i { q } else { i };
            let r = if at == q { self.parent(q)? } else { q };
            let m = match self.v.kind(r) {
                Kind::Load | Kind::Store => M(self.v.w(r, 0)),
                Kind::Update => M(self.v.w(r, 1)),
                // Passed whole to a function, as a pointer it reads its elements through (`V::Arr`).
                Kind::Call if at == i && self.v.w(i, 2) == 0 && !self.agg_arg(r, i) => continue,
                _ => return None,
            };
            if self.v.child(r, 0) != at || !matches!(m.bytes(), 4 | 8) || m.float() || m.is_agg() || m == M::PTR || (bytes != 0 && bytes != m.bytes()) {
                return None;
            }
            bytes = m.bytes();
        }
        (size > bytes && bytes != 0 && size % bytes == 0).then(|| (size / bytes, bytes))
    }

    /// If address `a` is in a thread's array: the array (a Rust place), its elements and their bytes, and the
    /// node of the byte offset in it (none: its first byte).
    fn elem_base(&mut self, a: usize, cx: &Cx) -> Option<(String, u32, u32, Option<usize>)> {
        // The array (its variable, or a parameter it was passed as), and the index.
        let (base, ix) = match self.v.kind(a) {
            Kind::Local | Kind::Load => (a, None),
            Kind::Bin if Op::of(self.v.w(a, 0)) == Op::Add && matches!(self.v.kind(self.v.child(a, 0)), Kind::Local | Kind::Load) => (self.v.child(a, 0), Some(self.v.child(a, 1))),
            _ => return None,
        };
        let found = match self.v.kind(base) {
            Kind::Local => self.arrays.get(&(cx.ctx, self.vid(base))).cloned(),
            _ => {
                let l = self.v.child(base, 0);
                match (self.v.kind(l), M(self.v.w(base, 0))) {
                    (Kind::Local, M::PTR) if self.v.w(l, 2) == 0 => match self.vars.get(&(cx.ctx, self.vid(l))) {
                        Some(Var { fixed: Some(V::Arr(place, e, b)), .. }) => Some((place.clone(), *e, *b)),
                        // A thread scalar's address, indexed (an array of one, as C's `&x` is): its registers as
                        // that one element (an index past it Rust's bounds check refuses).
                        Some(Var { fixed: Some(V::Ref(place, m)), .. }) if matches!(m.bytes(), 4 | 8) && !m.float() && *m != M::B => {
                            let regs = if m.bytes() == 8 { 2 * self.p } else { self.p };
                            Some((format!("(*(core::ptr::addr_of_mut!({place}) as *mut [[uint32x4_t; {regs}]; 1]))"), 1, m.bytes()))
                        }
                        _ => None,
                    },
                    _ => None,
                }
            }
        };
        found.map(|(n, e, b)| (n, e, b, ix))
    }

    /// If address `a` is an element of a thread's array (`array`): the element, as a Rust place; at an offset of each
    /// lane, each lane's (`lane_elems`). Its index is evaluated once here, whichever it is.
    fn elem(&mut self, a: usize, cx: &Cx) -> R<Option<Elem>> {
        let Some((name, elems, bytes, ix)) = self.elem_base(a, cx) else { return Ok(None) };
        // The access's width: the elements' or (of 8-byte elements) a word, its element's half (the low word's
        // registers, then the high's).
        let am = self.parent(a).and_then(|r| match self.v.kind(r) {
            Kind::Load | Kind::Store => Some(M(self.v.w(r, 0)).bytes()),
            Kind::Update => Some(M(self.v.w(r, 1)).bytes()),
            _ => None,
        });
        // (Of 4-byte elements, an 8-byte access is two of them, which lie as an 8-byte value's registers do.)
        if am.is_some_and(|b| b != bytes) {
            let p = self.p;
            let s = match ix {
                None => "0u64".to_string(),
                Some(ix) => match self.expr(ix, cx)? {
                    V::S(s, _) => s,
                    _ => return err("a word of a thread's array at an offset of each lane"),
                },
            };
            let k = konst64(&s);
            return Ok(Some(Elem::One(match (am, bytes) {
                (Some(4), 8) => {
                    let half = |e: String, h: String| format!("(*({name}[{e}].as_mut_ptr().add(({h}) * {p}) as *mut [uint32x4_t; {p}]))");
                    match k {
                        Some(k) if k % 4 != 0 || k / 8 >= u64::from(elems) => return err(format!("a word of a thread's array at byte {k}")),
                        Some(k) => half((k / 8).to_string(), ((k % 8) / 4).to_string()),
                        None => {
                            let t = self.tmp();
                            self.line(format!("let {t} = ({s}) as usize;"));
                            half(format!("{t} / 8"), format!("{t} % 8 / 4"))
                        }
                    }
                }
                (Some(8), 4) => {
                    let pair = |e: String| format!("(*({name}.as_mut_ptr().add({e}) as *mut [uint32x4_t; {}]))", 2 * p);
                    match k {
                        Some(k) if k % 4 != 0 || k / 4 + 1 >= u64::from(elems) => return err(format!("a double word of a thread's array at byte {k}")),
                        Some(k) => pair((k / 4).to_string()),
                        None => {
                            let t = self.tmp();
                            self.line(format!("let {t} = ({s}) as usize / 4;"));
                            self.line(format!("assert!({t} + 1 < {elems});"));
                            pair(t)
                        }
                    }
                }
                _ => return err(format!("a {}-byte access of a thread's array of {bytes}-byte elements", am.unwrap_or(0))),
            })));
        }
        let Some(ix) = ix else { return Ok(Some(Elem::One(format!("{name}[0]")))) };
        // One value in the lanes that run, kept as each lane's (a variable set where lanes are apart): an index
        // times the element's bytes, the index the largest of the running lanes' (they all hold it). The index is
        // evaluated once, alone: evaluating the offset first would run its effects (`buf[i++]`) twice.
        if self.v.level(ix) == crate::k::Level::Uniform
            && self.v.kind(ix) == Kind::Bin
            && Op::of(self.v.w(ix, 0)) == Op::Mul
            && self.v.kind(self.v.child(ix, 0)) == Kind::Cast
            && M(self.v.w(self.v.child(ix, 0), 0)).bytes() == 4
            && self.v.kind(self.v.child(ix, 1)) == Kind::Const
            && self.v.w(self.v.child(ix, 1), 1) == bytes
            && self.v.w(self.v.child(ix, 1), 2) == 0
        {
            let t = self.tmp();
            match self.expr(self.v.child(self.v.child(ix, 0), 0), cx)? {
                V::S(s, _) => {
                    if let Some(k) = konst64(&s) {
                        if k >= u64::from(elems) {
                            return err(format!("an element of a thread's array at byte {}", k * u64::from(bytes)));
                        }
                        return Ok(Some(Elem::One(format!("{name}[{k}]"))));
                    }
                    self.line(format!("let {t} = ({s}) as usize;"));
                }
                x => {
                    let l = self.lanes(&x, M::U32)?;
                    self.line(format!("let {t} = maxv_on(&{}, &{l}) as usize;", cx.cur));
                }
            }
            return Ok(Some(Elem::One(format!("{name}[{t}]"))));
        }
        // Its byte offset: one value for all lanes, else each lane's.
        let s = match self.expr(ix, cx)? {
            V::S(s, _) => s,
            x => return Ok(Some(Elem::Lanes(self.lane_elems(name, elems, bytes, &x, cx)?))),
        };
        if let Some(k) = konst64(&s) {
            let b = u64::from(bytes);
            if k % b != 0 || k / b >= u64::from(elems) {
                return err(format!("an element of a thread's array at byte {k}"));
            }
            return Ok(Some(Elem::One(format!("{name}[{}]", k / b))));
        }
        let t = self.tmp();
        self.line(format!("let {t} = ({s}) as usize / {bytes};"));
        Ok(Some(Elem::One(format!("{name}[{t}]"))))
    }

    /// Array `name` (of `elems` elements of `bytes`) at byte offset `x`, each lane's (`elem`'s): each running lane's
    /// element (a `[u32; w]`), each within the array.
    fn lane_elems(&mut self, name: String, elems: u32, bytes: u32, x: &V, cx: &Cx) -> R<LaneElems> {
        let l = self.lanes(x, M::U64)?;
        let (p, w) = (self.p, self.w);
        let (es, on) = (self.tmp(), self.tmp());
        let cur = if cx.full { self.ones() } else { cx.cur.clone() };
        self.line(format!("let {on}: [u32; {w}] = words{p}({cur});"));
        // Each running lane's element (its byte offset's, the low word's: an array's offsets are small), checked.
        self.line(format!("let {es}: [u32; {w}] = core::array::from_fn(|j| if {on}[j] != 0 {{ let e = words{p}(lo({l}))[j] / {bytes}; assert!(e < {elems}); e }} else {{ 0 }});"));
        Ok(LaneElems { name, bytes, es })
    }

    /// Each lane's element of a thread's array at its own offset (`lane_elems`): its registers' word at the lane.
    fn lane_load(&mut self, at: &LaneElems, m: M) -> R<V> {
        let LaneElems { name, bytes, es } = at;
        let bytes = Self::lane_width(m, *bytes)?;
        let (p, w) = (self.p, self.w);
        let t = self.tmp();
        if bytes == 8 {
            self.line(format!("let {t}: [uint32x4_t; {}] = regs{}(core::array::from_fn(|i| {{ let (j, h) = (i % {w}, i / {w}); *(({name}).as_ptr() as *const u32).add({es}[j] as usize * {} + h * {w} + j) }}));", 2 * p, 2 * p, 2 * w));
        } else {
            self.line(format!("let {t}: [uint32x4_t; {p}] = regs{p}(core::array::from_fn(|j| *(({name}).as_ptr() as *const u32).add({es}[j] as usize * {w} + j)));"));
        }
        Ok(V::L(t, m))
    }

    /// An access of `m` to elements of `bytes` at an offset of each lane: of their width only.
    fn lane_width(m: M, bytes: u32) -> R<u32> {
        if m.bytes() != bytes {
            return err(format!("a {}-byte access of a thread's array of {bytes}-byte elements at an offset of each lane", m.bytes()));
        }
        Ok(bytes)
    }

    /// Each running lane's element of a thread's array at its own offset (`lane_elems`) set to its `x`.
    fn lane_store(&mut self, at: &LaneElems, m: M, x: &V, cx: &Cx) -> R<()> {
        let LaneElems { name, bytes, es } = at;
        let bytes = Self::lane_width(m, *bytes)?;
        let l = self.lanes(x, m)?;
        let (p, w) = (self.p, self.w);
        let cur = if cx.full { self.ones() } else { cx.cur.clone() };
        let (on, xs) = (self.tmp(), self.tmp());
        self.line(format!("let {on}: [u32; {w}] = words{p}({cur});"));
        let regs = if bytes == 8 { 2 * p } else { p };
        self.line(format!("let {xs} = words{regs}({l});"));
        let halves = bytes / 4;
        self.line(format!(
            "for j in 0..{w} {{ if {on}[j] != 0 {{ for h in 0..{halves} {{ *(({name}).as_mut_ptr() as *mut u32).add({es}[j] as usize * {} + h * {w} + j) = {xs}[h * {w} + j]; }} }} }}",
            halves * w
        ));
        Ok(())
    }

    /// Element `e` of a thread's array set to `x`: in the lanes that run.
    fn set_elem(&mut self, e: &str, m: M, x: &V, cx: &Cx) -> R<()> {
        let l = self.lanes(x, m)?;
        // Where not every lane runs (an instance of some lanes, `_p`), the element's other lanes are kept: it may be
        // the caller's (a thread variable passed by its address, `text_utf8`'s `*u`), whose lanes that did not call
        // hold their own values.
        if cx.divergent || !cx.full {
            let b = self.blend(m, &cx.cur, &l, e);
            self.line(format!("{e} = {b};"));
        } else {
            self.line(format!("{e} = {l};"));
        }
        Ok(())
    }

    /// The type node `local`'s parent reads or writes there.
    fn access_type(&self, local: usize) -> Option<M> {
        // The parent: the nearest node before it whose subtree holds it.
        let mut q = local;
        while q > 0 {
            q -= 1;
            if q + self.v.size(q) > local {
                return match self.v.kind(q) {
                    Kind::Load | Kind::Store => Some(M(self.v.w(q, 0))),
                    Kind::Update => Some(M(self.v.w(q, 1))),
                    _ => None,
                };
            }
        }
        None
    }

    /// A function's result's Rust type: a value's (`ty`), or an aggregate's bytes, one value's or each lane's.
    fn result_ty(&self, m: M, lanes: bool) -> R<String> {
        if m.is_agg() {
            return Ok(if lanes { format!("[[u8; {}]; {}]", m.bytes(), self.w) } else { format!("[u8; {}]", m.bytes()) });
        }
        self.ty(m, lanes)
    }

    fn ty(&self, m: M, lanes: bool) -> R<String> {
        Ok(match (lanes, m) {
            (_, m) if m.is_agg() => "*const u8".into(),
            (false, M::B) => "bool".into(),
            (false, M::PTR) => "*const u8".into(),
            (false, m) => scalar(m)?.into(),
            // A narrower integer's lanes: 32-bit ones, holding it extended (`narrowed`).
            (true, m) if m == M::B || matches!(m.bytes(), 1 | 2 | 4) => format!("[uint32x4_t; {}]", self.p),
            (true, m) if wide(m) => format!("[uint32x4_t; {}]", 2 * self.p),
            (true, m) => return err(format!("lanes of {m:?}")),
        })
    }

    // Statements.

    fn stmt(&mut self, n: usize, cx: &Cx) -> R<()> {
        let v = &self.v;
        let kids: Vec<usize> = v.children(n).collect();
        // The statement's place in the source, for a warning of what it is written as (`wide_op`).
        match v.kind(n) {
            Kind::Expr | Kind::If | Kind::While | Kind::For | Kind::Do | Kind::Switch => self.site = Some(v.w(n, 0)),
            Kind::Return => self.site = Some(v.w(n, 1)),
            _ => {}
        }
        match v.kind(n) {
            Kind::Func => {
                // The kernel's: its parameters the launch's arguments, then its body.
                let np = v.w(n, 4) as usize;
                let ps: Vec<(u32, M)> = (0..np).map(|k| (k as u32, M(v.w(n, 6 + 2 * k)))).collect();
                for (k, (off, m)) in ps.into_iter().enumerate() {
                    // A buffer or a structure: `arg{k}`, as every function that is passed it names it (`sig` names it
                    // as its source does once the module is written).
                    let name = if m == M::PTR || m.is_agg() { format!("arg{k}") } else { format!("x{off}") };
                    let val = if m.is_agg() { format!("*argv.add({k})") } else if m == M::PTR { format!("(*argv.add({k}) as *const *const u8).read_unaligned()") } else { format!("(*argv.add({k}) as *const {}).read_unaligned()", scalar(m)?) };
                    self.line(format!("let {name}: {} = {val};", self.ty(if m.is_agg() { M::PTR } else { m }, false)?));
                    self.vars.insert((u32::MAX, off), Var { name, m: if m.is_agg() { M::PTR } else { m }, lanes: false, iota: false, fixed: None });
                }
                if let Some(k) = self.shared {
                    // The group's threadgroup memory: its threads', as a buffer of the launch's.
                    let words = self.v.w(n, 2).div_ceil(8);
                    self.line(format!("let mut tg = [0u64; {words}];"));
                    self.line(format!("let arg{k}: *const u8 = tg.as_mut_ptr() as *const u8;"));
                }
                self.top = self.out.len();
                // Its statements: one the lanes run, for each chunk of them; one of none (the launch's checks), once.
                let stmts: Vec<usize> = kids.into_iter().filter(|&c| self.v.kind(c) != Kind::Body).collect();
                let block = stmts.len() == 1 && self.v.kind(stmts[0]) == Kind::Block;
                let inner: Vec<usize> = if block { self.v.children(stmts[0]).collect() } else { stmts.clone() };
                if block && !(stmts[0]..stmts[0] + self.v.size(stmts[0])).any(|i| self.v.kind(i) == Kind::Local && !self.vars.contains_key(&(u32::MAX, self.vid(i)))) {
                    for c in inner {
                        if self.of_lanes(c) { self.phased_chunks(c, cx)? } else { self.stmt(c, cx)? }
                    }
                } else {
                    for c in stmts {
                        self.phased_chunks(c, cx)?;
                    }
                }
            }
            Kind::Block => self.seq(&kids, cx, None)?,
            Kind::Expr => {
                self.expr(kids[0], cx)?;
            }
            Kind::Empty => {}
            Kind::If => {
                if self.identity_guard(n) {
                    // Its lanes that do not take it add the reduction's identity: all of them run it.
                    return self.stmt(kids[1], cx);
                }
                let c = self.expr(kids[0], cx)?;
                self.if_with(n, c, cx)?;
            }
            Kind::While | Kind::For => {
                let (cond, body, step) = (kids[0], kids[1], kids.get(2).copied());
                // A variable the loop sets: its lanes' addresses made before it are not its next rounds' (`addrs`).
                for i in n..n + v.size(n) {
                    if matches!(v.kind(i), Kind::Store | Kind::Update) && v.kind(v.child(i, 0)) == Kind::Local {
                        let key = format!("addr x{}", self.vid(v.child(i, 0)));
                        self.memo.retain(|m| m.0 != key);
                    }
                }
                // Where all lanes run, a condition with no effects and a body none leaves but by it: rounds unmasked
                // while every lane's condition holds, then (the chunk's last rounds) each lane its own. Its test is
                // the loop's own where the condition is one value, or consecutive lanes against one; it is worth
                // another where the hint says the lanes go on together (`UKL_LIKELY`), and not otherwise (lanes
                // that part early make it a second branch of each chunk's that the processor guesses wrong).
                // A condition of one value (the tape's, or this instance's: of uniform arguments), and nothing in the
                // loop that ends some lanes' rounds: all its lanes go on or none, so its rounds are Rust's, their
                // lanes the statement's. A condition of lanes here: what was written of it goes, as below.
                let uniform = v.level(cond) == crate::k::Level::Uniform;
                // A `continue` of this loop (not of a loop inside it) ends some lanes' round, not their rounds: every
                // lane comes to the step. In rounds of one condition each round's lanes that continue skip the rest
                // of its body (`cont`), and the step is the statement's lanes'.
                let end = n + v.size(n);
                let inner = |i: usize| (n + 1..i).any(|q| matches!(v.kind(q), Kind::While | Kind::For | Kind::Do) && i < q + v.size(q));
                // A `break` of a switch in the loop stays in its round.
                let switched = |i: usize| v.kind(i) == Kind::Break && (n + 1..i).any(|q| v.kind(q) == Kind::Switch && i < q + v.size(q) && !(q + 1..i).any(|r| matches!(v.kind(r), Kind::While | Kind::For | Kind::Do) && i < r + v.size(r)));
                // A `continue` of this loop: in full rounds, the end of the round's block (`Cx::next`).
                let continues = (n + 1..end).any(|i| v.kind(i) == Kind::Continue && !inner(i));
                let skips = uniform
                    && (n..end).any(|i| v.kind(i) == Kind::Continue)
                    && (n..end).all(|i| match v.kind(i) {
                        Kind::Break | Kind::Return => false,
                        Kind::Continue => !inner(i) && v.level(i) != crate::k::Level::Uniform,
                        _ => true,
                    });
                // A `break` of this loop that the lanes in a round take together (each statement between the loop
                // and it an `if` of a condition of one value, a block or an expression), and no other exit of it:
                // all its lanes leave at once, so it is Rust's `break` of the loop (its label). (A statement's level
                // is its control's, the loop's lanes apart or not; its conditions' are the values'.)
                let together = |i: usize| {
                    (n + 1..i).filter(|&q| i < q + v.size(q)).all(|q| match v.kind(q) {
                        Kind::If => v.level(v.child(q, 0)) == crate::k::Level::Uniform,
                        Kind::Block | Kind::Expr => true,
                        _ => q == body,
                    })
                };
                let breaks = uniform
                    && !skips
                    && (n..end).any(|i| v.kind(i) == Kind::Break && !inner(i) && !switched(i))
                    && (n..end).all(|i| match v.kind(i) {
                        Kind::Break => inner(i) || switched(i) || together(i),
                        Kind::Continue => inner(i),
                        Kind::Return => false,
                        _ => true,
                    });
                let leaves = !skips && !breaks && (n..end).any(|i| matches!(v.kind(i), Kind::Break | Kind::Continue | Kind::Return) && !switched(i));
                if !leaves && !self.effects(cond) {
                    let (at, top) = (self.out.len(), self.top);
                    let label = if breaks { Some(format!("'{}", self.tmp())) } else { None };
                    self.line(match &label { Some(l) => format!("{l}: loop {{"), None => "loop {".into() });
                    self.ind += 1;
                    self.line("// Rounds of one condition: every lane goes on.");
                    let c = self.expr(cond, cx)?;
                    // One value in the lanes that run, held as each lane's (a variable set where lanes were apart):
                    // theirs, any one's.
                    let c = match c {
                        c @ V::S(..) => c,
                        c if uniform => {
                            let k = self.mask(&c)?;
                            let on = if cx.full { k } else { let cur = cx.cur.clone(); self.map(|r| format!("vandq_u32({k}[{r}], {cur}[{r}])")) };
                            V::S(self.any(&on), M::B)
                        }
                        c => c,
                    };
                    match c {
                        V::S(c, _) => {
                            self.line(format!("if !({}) {{ break; }}", truth(&c, M::B)));
                            if skips {
                                let cont = self.tmp();
                                self.line(format!("let mut {cont} = {};", self.zeros()));
                                self.stmt(body, &Cx { cont: Some(cont), ..cx.clone() })?;
                            } else if let Some(l) = &label {
                                // Its breaks are its label's: an outer loop's lanes that break (`brk`) are not its.
                                self.stmt(body, &Cx { exit: Some(l.clone()), brk: None, ..cx.clone() })?;
                            } else {
                                self.stmt(body, cx)?;
                            }
                            if let Some(s) = step {
                                self.stmt(s, cx)?;
                            }
                            self.ind -= 1;
                            self.line("}");
                            return Ok(());
                        }
                        c if uniform => return err(format!("a uniform loop's condition of lanes: {c:?}")),
                        _ => {
                            self.out.truncate(at + (self.top - top));
                            self.ind -= 1;
                            let d = self.ind;
                            self.memo.retain(|m| m.2 <= d);
                            self.valid.retain(|m| m.1 <= d);
                        }
                    }
                }
                // A loop of exits (`leaves`) whose condition is one value here (of a function's fallback body, its
                // level is varying though its arguments are one value), and whose exits are taken where its lanes
                // are together: Rust's loop, its breaks a label's. Tried, and written as lanes' rounds below if an
                // exit is taken where lanes are apart (`spec_fail`) or the condition is each lane's.
                if leaves && !self.effects(cond) {
                    let (at, top) = (self.out.len(), self.top);
                    let label = format!("'{}", self.tmp());
                    self.line(format!("{label}: loop {{"));
                    self.ind += 1;
                    let c = self.expr(cond, cx);
                    if let Ok(V::S(c, _)) = &c {
                        self.line(format!("if !({}) {{ break; }}", truth(c, M::B)));
                        let next = continues.then(|| format!("'{}", self.tmp()));
                        let failed = std::mem::replace(&mut self.spec_fail, false);
                        self.spec.push((label.clone(), cx.cur.clone()));
                        let round = Cx { exit: Some(label.clone()), brk: None, cont: None, next: next.clone(), ..cx.clone() };
                        let mut done = match &next {
                            Some(l) => {
                                self.line(format!("{l}: {{"));
                                self.ind += 1;
                                let d = self.stmt(body, &round);
                                self.ind -= 1;
                                self.line("}");
                                d
                            }
                            None => self.stmt(body, &round),
                        };
                        if let (Ok(()), Some(s)) = (&done, step) {
                            done = self.stmt(s, &Cx { next: None, ..round.clone() });
                        }
                        self.spec.pop();
                        let refused = std::mem::replace(&mut self.spec_fail, failed);
                        done?;
                        if !refused {
                            self.ind -= 1;
                            self.line("}");
                            return Ok(());
                        }
                    }
                    self.out.truncate(at + (self.top - top));
                    self.ind -= 1;
                    let d = self.ind;
                    self.memo.retain(|m| m.2 <= d);
                    self.valid.retain(|m| m.1 <= d);
                }
                let (at, top) = (self.out.len(), self.top);
                if cx.full && !self.effects(cond) && !self.exits(body) && step.is_none_or(|s| !self.exits(s)) {
                    self.line("loop {");
                    self.ind += 1;
                    self.line("// Full rounds: every lane goes on.");
                    // A `continue` all its lanes take together ends the round's block: its step runs after it.
                    let next = continues.then(|| format!("'{}", self.tmp()));
                    let round = Cx { looped: Some(n), next: next.clone(), ..cx.clone() };
                    let c = self.expr(cond, &round)?;
                    let together = self.v.w(n, 1) & crate::k::IF_LIKELY != 0;
                    let test = match &c {
                        V::S(c, _) => Some(format!("!({})", truth(c, M::B))),
                        V::Cmp { .. } => Some(self.mask(&c)?),
                        c if together => Some(self.mask(c)?),
                        _ => None,
                    }
                    .map(|k| if k.starts_with("!(") { k } else { format!("!{}", self.all(&k)) });
                    let Some(test) = test else {
                        // No full rounds: what was written of them goes (after what the function's top gained
                        // since), and with it what it found.
                        self.out.truncate(at + (self.top - top));
                        self.ind -= 1;
                        let d = self.ind;
                        self.memo.retain(|m| m.2 <= d);
                        self.valid.retain(|m| m.1 <= d);
                        return self.stmt_loop(n, cx);
                    };
                    self.line(format!("if {test} {{ break; }}"));
                    if let Some(l) = &next {
                        self.line(format!("{l}: {{"));
                        self.ind += 1;
                        self.stmt(body, &round)?;
                        self.ind -= 1;
                        self.line("}");
                    } else {
                        self.stmt(body, &round)?;
                    }
                    let round = Cx { next: None, ..round };
                    if let Some(s) = step {
                        self.stmt(s, &round)?;
                    }
                    self.ind -= 1;
                    self.line("}");
                }
                self.stmt_loop(n, cx)?;
            }
            Kind::Return => {
                let has = v.w(n, 0) != 0;
                let x = if has { Some(self.expr(kids[0], cx)?) } else { None };
                if cx.kernel {
                    // The thread ends.
                    if cx.divergent {
                        let cur = cx.cur.clone();
                        let live = cx.live.clone();
                        self.line(format!("{live} = [{}];", (0..self.p).map(|r| format!("vbicq_u32({live}[{r}], {cur}[{r}])")).collect::<Vec<_>>().join(", ")));
                        self.mask_exits.push(live);
                    } else if cx.chunk {
                        self.line("break 'chunk;");
                    } else {
                        self.line("return;");
                    }
                    return Ok(());
                }
                // A value no call reads (an atomic's whose old value none does) is none.
                let x = x.filter(|x| !matches!(x, V::None));
                if let (Some(x), Some((res, m, lanes))) = (x, cx.res.clone()) {
                    if m.is_agg() {
                        // An aggregate's bytes, from its address: one value's, or each running lane's from its own.
                        let size = m.bytes();
                        match (&x, lanes) {
                            (V::S(a, _), false) if !cx.divergent => self.line(format!("{res} = ({a} as *const [u8; {size}]).read_unaligned();")),
                            (_, false) => {
                                self.again = true;
                                self.rets.insert(cx.ctx, true);
                            }
                            (x, true) => {
                                let w = self.w;
                                let V::S(a, am) = self.lane_of(x)? else { return err("an aggregate result's address at a lane") };
                                let a = if am == M::PTR { a } else { format!("({a} as usize as *const u8)") };
                                // Each running lane's, as a value's above: lanes that left before keep theirs.
                                let guard = if self.left_before(cx) {
                                    let k = self.mask(&V::K(cx.cur.clone()))?;
                                    let km = self.tmp();
                                    self.line(format!("let {km} = core::mem::transmute::<[uint32x4_t; {}], [u32; {w}]>({k});", self.p));
                                    format!("if {km}[j] != 0 ")
                                } else {
                                    String::new()
                                };
                                self.line(format!("for j in 0..{w} {{ {guard}{{ {res}[j] = ({a} as *const [u8; {size}]).read_unaligned(); }} }}"));
                            }
                        }
                    } else if lanes {
                        // The running lanes' results only, even where they return together, if lanes may have left
                        // before (a loop's rounds, `state_owner`'s `return id < l.end ? k : NONE`): those keep theirs,
                        // and the `return NONE` after the loop is only the rest's.
                        let l = if m == M::B { self.mask(&x)? } else { self.lanes(&x, m)? };
                        if self.left_before(cx) {
                            let cur = cx.cur.clone();
                            let b = self.blend(m, &cur, &l, &res);
                            self.line(format!("{res} = {b};"));
                        } else {
                            self.line(format!("{res} = {l};"));
                        }
                    } else {
                        match x {
                            // Where lanes are apart, those returning here are some of them: the others return
                            // elsewhere, before or after, so the result is each lane's (`killed_above`'s, whose
                            // lanes leave its loop at their own rounds, was the last lanes' for all).
                            V::S(..) if cx.divergent => {
                                self.again = true;
                                self.rets.insert(cx.ctx, true);
                            }
                            V::S(s, xm) => self.line(format!("{res} = {};", conv(&s, xm, m))),
                            _ => {
                                self.again = true;
                                self.rets.insert(cx.ctx, true);
                            }
                        }
                    }
                }
                if cx.divergent {
                    // Some lanes' return in a loop tried as Rust's: its next rounds would run them again.
                    if !self.spec.is_empty() {
                        self.spec_fail = true;
                    }
                    let cur = cx.cur.clone();
                    let live = cx.live.clone();
                    self.line(format!("{live} = [{}];", (0..self.p).map(|r| format!("vbicq_u32({live}[{r}], {cur}[{r}])")).collect::<Vec<_>>().join(", ")));
                    self.mask_exits.push(live);
                } else if let Some((res, ..)) = &cx.res {
                    self.line(format!("return {res};"));
                } else if cx.phased {
                    // Its lanes end: none goes on to the next phase.
                    let live = cx.live.clone();
                    self.line(format!("{live} = {};", self.zeros()));
                    self.line("break 'phase;");
                } else {
                    self.line("return;");
                }
            }
            Kind::Break | Kind::Continue => {
                // A round's block (a `continue` all its lanes take together): Rust's `break` of it.
                if v.kind(n) == Kind::Continue
                    && let Some(l) = &cx.next
                    && (v.level(n) == crate::k::Level::Uniform || self.spec.last().is_some_and(|s| s.1 == cx.cur))
                {
                    self.line(format!("break {l};"));
                    return Ok(());
                }
                // Some lanes' continue of a loop tried as Rust's: it refuses the try.
                if v.kind(n) == Kind::Continue && cx.next.is_some() && cx.cont.is_none() && !self.spec.is_empty() {
                    self.spec_fail = true;
                    return Ok(());
                }
                // A loop's label (a `break` all its lanes take together): Rust's.
                if v.kind(n) == Kind::Break
                    && let Some(l) = &cx.exit
                    && (cx.brk.is_none() || v.level(n) == crate::k::Level::Uniform)
                {
                    // Some lanes' break of a loop tried as Rust's: not its label's.
                    if self.spec.iter().any(|s| s.0 == *l && s.1 != cx.cur) {
                        self.spec_fail = true;
                    }
                    self.line(format!("break {l};"));
                    return Ok(());
                }
                let to = if v.kind(n) == Kind::Break { cx.brk.clone() } else { cx.cont.clone() };
                let Some(to) = to else { return err("a break or continue out of no loop") };
                let cur = cx.cur.clone();
                self.line(format!("{to} = [{}];", (0..self.p).map(|r| format!("vorrq_u32({to}[{r}], {cur}[{r}])")).collect::<Vec<_>>().join(", ")));
                self.mask_exits.push(to.clone());
            }
            Kind::Switch => self.switch(n, cx)?,
            Kind::Do => self.stmt_do(n, cx)?,
            k => return err(format!("a {k:?} statement")),
        }
        Ok(())
    }

    /// Switch `n`: each case entered at the case of its value (else the default, else none) and run by the lanes
    /// entered at it or before it (falling through), until they break. Its breaks that all its lanes take (of one
    /// level) are Rust's `break` of its block; others, its mask of the lanes that broke.
    fn switch(&mut self, n: usize, cx: &Cx) -> R<()> {
        let v = &self.v;
        let kids: Vec<usize> = v.children(n).collect();
        let (value, cases) = (kids[0], &kids[1..]);
        let m = M(v.w(n, 1));
        if m.bytes() > 4 {
            return err("a switch of a 64-bit value");
        }
        let end = n + v.size(n);
        // Its own breaks: none of a loop or a switch inside it.
        let own: Vec<usize> = (n + 1..end).filter(|&i| v.kind(i) == Kind::Break && !(n + 1..i).any(|q| matches!(v.kind(q), Kind::While | Kind::For | Kind::Do | Kind::Switch) && i < q + v.size(q))).collect();
        let apart = own.iter().any(|&i| v.level(i) != crate::k::Level::Uniform);
        let labels: Vec<Option<u32>> = cases.iter().map(|&c| (v.w(c, 0) == 0).then(|| v.w(c, 1))).collect();
        let default = labels.iter().position(Option::is_none).unwrap_or(cases.len());
        let x = self.expr(value, cx)?;
        let label = format!("'{}", self.tmp());
        let brk = apart.then(|| self.tmp());
        if let Some(b) = &brk {
            self.line(format!("let mut {b} = {};", self.zeros()));
        }
        let e = self.tmp();
        match &x {
            V::S(s, xm) => {
                let arms: Vec<String> = labels.iter().enumerate().filter_map(|(j, l)| l.map(|l| format!("{l}u32 => {j}u32"))).collect();
                self.line(format!("let {e}: u32 = match {} {{ {}{}_ => {default}u32 }};", conv(s, *xm, M::U32), arms.join(", "), if arms.is_empty() { "" } else { ", " }));
            }
            x => {
                let l = self.lanes(x, M::U32)?;
                // The first case of each lane's value: the cases' tests from the last to the first.
                let mut at = self.map(|_| format!("vdupq_n_u32({default})"));
                for (j, l2) in labels.iter().enumerate().rev() {
                    let Some(lv) = l2 else { continue };
                    at = self.map(|r| format!("vbslq_u32(vceqq_u32({l}[{r}], vdupq_n_u32({lv}u32)), vdupq_n_u32({j}), {at}[{r}])"));
                }
                self.line(format!("let {e} = {at};"));
            }
        }
        self.line(format!("{label}: {{"));
        self.ind += 1;
        let uniform = matches!(x, V::S(..));
        for (j, &c) in cases.iter().enumerate() {
            let body = self.v.child(c, 0);
            if uniform {
                self.line(format!("if {e} <= {j}u32 {{"));
                self.ind += 1;
                let cur = match &brk {
                    Some(b) => {
                        let cur = cx.cur.clone();
                        self.map(|r| format!("vbicq_u32({cur}[{r}], {b}[{r}])"))
                    }
                    None => cx.cur.clone(),
                };
                let divergent = cx.divergent || brk.is_some();
                let inner = Cx { cur, divergent, full: cx.full && brk.is_none(), brk: brk.clone(), exit: Some(label.clone()), ..cx.clone() };
                self.stmt(body, &inner)?;
            } else {
                let cur = cx.cur.clone();
                let on = self.map(|r| {
                    let k = format!("vandq_u32({cur}[{r}], vcleq_u32({e}[{r}], vdupq_n_u32({j})))");
                    match &brk {
                        Some(b) => format!("vbicq_u32({k}, {b}[{r}])"),
                        None => k,
                    }
                });
                self.line(format!("if {} {{", self.any(&on)));
                self.ind += 1;
                let inner = Cx { cur: on, divergent: true, full: false, left: false, brk: brk.clone(), exit: Some(label.clone()), region: Some(n), ..cx.clone() };
                self.stmt(body, &inner)?;
            }
            self.ind -= 1;
            self.line("}");
        }
        self.ind -= 1;
        self.line("}");
        Ok(())
    }

    /// Loop `n`'s rounds, each lane its own: the lanes still in it, those whose condition holds; none, it ends.
    /// Whether lanes loop `n`'s rounds may be each lane's in turn (`finish_scalar`): it leaves only by its condition,
    /// calls nothing, writes only variables, and reads no lane's id, SIMD group, barrier or atomic (a lane's rounds
    /// run alone are one interleaving of the threads').
    fn scalar_loop(&self, n: usize) -> bool {
        (n..n + self.v.size(n)).all(|i| match self.v.kind(i) {
            Kind::Break | Kind::Continue | Kind::Return | Kind::Call | Kind::Inline => false,
            Kind::Store | Kind::Update => {
                let a = self.v.child(i, 0);
                self.v.kind(a) == Kind::Local && self.v.w(a, 2) == 0
            }
            Kind::Builtin => {
                let b = Builtin::of(self.v.w(i, 0));
                matches!(b, Builtin::LocalSize | Builtin::GlobalSize | Builtin::GroupId | Builtin::NumGroups | Builtin::MemFence) || (b as u32 >= Builtin::Popcount as u32 && !matches!(b, Builtin::ClockNs | Builtin::Prefetch | Builtin::MatrixGemmTile | Builtin::MatrixSgMma))
            }
            _ => true,
        })
    }

    /// At a lanes loop `n`'s round, `lm` its lanes that go on: where at most `FEW` do, each one's rounds to the
    /// loop's end in turn, as Rust's rounds of one value (a round of all the chunk's lanes costs as much as of all of
    /// them: its gathers a load a lane either way), then the loop left. Each variable the loop reads that is each
    /// lane's (consecutive lanes, an address of each lane's) is the lane's copy for those rounds, and each it writes
    /// one, written back to the lane after; a variable of one value it writes (dead past the loop, or it would be each
    /// lane's) is a copy, each lane's rounds from its value now. Not written where a round's value is of lanes.
    /// Whether node `n`'s condition (a short circuit, `?:`) is of lanes where its first operand is one value, as a
    /// pass learned: never in a lane's scalar rounds (`finish_scalar`), whose values are that lane's.
    fn lane_cond(&self, ctx: u32, n: usize) -> bool {
        self.shadows.is_empty() && self.lane_conds.contains(&(ctx, n))
    }

    /// Node `n`'s condition found of lanes: learned for the next pass; in a lane's scalar rounds, those rounds not
    /// written.
    fn learn_lane_cond(&mut self, ctx: u32, n: usize) {
        if self.shadows.is_empty() {
            self.lane_conds.insert((ctx, n));
            self.again = true;
        } else {
            self.shadow_fail = true;
        }
    }

    fn finish_scalar(&mut self, n: usize, lm: &str, cx: &Cx) -> R<()> {
        if !self.scalar_loop(n) {
            return Ok(());
        }
        let kids: Vec<usize> = self.v.children(n).collect();
        let (cond, body, step) = (kids[0], kids[1], kids.get(2).copied());
        let (at, top, ind) = (self.out.len(), self.top, self.ind);
        let (w, p) = (self.w, self.p);
        let (bits, left) = (self.tmp(), self.tmp());
        self.line(format!("let {bits} = bits(&{lm});"));
        self.line(format!("if {bits}.count_ones() <= {} {{", Self::FEW));
        self.ind += 1;
        self.line(format!("let mut {left} = {bits};"));
        self.line(format!("while {left} != 0 {{"));
        self.ind += 1;
        self.line(format!("let j = {left}.trailing_zeros() as usize;"));
        self.line(format!("{left} &= {left} - 1;"));
        let end = n + self.v.size(n);
        let mut ids: Vec<u32> = (n..end).filter(|&i| self.v.kind(i) == Kind::Local).map(|i| self.vid(i)).collect();
        ids.sort();
        ids.dedup();
        let written: Vec<u32> = (n..end).filter(|&i| matches!(self.v.kind(i), Kind::Store | Kind::Update) && self.v.kind(self.v.child(i, 0)) == Kind::Local).map(|i| self.vid(self.v.child(i, 0))).collect();
        let mut saved = Vec::new();
        let mut back = Vec::new();
        let mut ok = true;
        for id in ids {
            let Some(var) = self.vars.get(&(cx.ctx, id)).cloned() else { continue };
            let writes = written.contains(&id);
            let now = match &var.fixed {
                Some(V::S(..)) => None,
                Some(f) => Some(f.clone()),
                None if var.lanes => Some(if var.m == M::B { V::K(var.name.clone()) } else { V::L(var.name.clone(), var.m) }),
                None if var.iota => Some(V::Iota(var.name.clone(), var.m)),
                None if writes => Some(V::S(var.name.clone(), var.m)),
                None => None,
            };
            let Some(now) = now else { continue };
            // A thread variable's address (its registers) is no lane's: the loop's rounds stay the lanes'.
            if matches!(now, V::Ref(..) | V::Arr(..)) {
                ok = false;
                break;
            }
            let V::S(e, em) = self.lane_of(&now)? else {
                ok = false;
                break;
            };
            let copy = if var.fixed.is_some() && !writes {
                Var { fixed: Some(V::S(conv(&e, em, var.m), var.m)), ..var.clone() }
            } else {
                let name = format!("{}_j", var.name);
                self.line(format!("let mut {name}: {} = {};", scalar(var.m)?, conv(&e, em, var.m)));
                self.shadows.insert(name.clone());
                if var.lanes && writes {
                    back.push((var.clone(), name.clone()));
                }
                Var { name, m: var.m, lanes: false, iota: false, fixed: None }
            };
            saved.push((id, var));
            self.vars.insert((cx.ctx, id), copy);
        }
        if ok {
            let one = Cx { cur: self.ones(), divergent: false, left: false, brk: None, exit: None, cont: None, full: true, looped: None, region: None, ..cx.clone() };
            self.shadow_fail = false;
            self.line("loop {");
            self.ind += 1;
            match self.expr(cond, &one)? {
                V::S(c, _) => {
                    self.line(format!("if !({}) {{ break; }}", truth(&c, M::B)));
                    self.stmt(body, &one)?;
                    if let Some(s) = step {
                        self.stmt(s, &one)?;
                    }
                }
                _ => ok = false,
            }
            self.ind -= 1;
            self.line("}");
            // The lane's values back in their lanes.
            for (var, copy) in &back {
                let regs = if wide(var.m) { 2 * p } else { p };
                let (lo, hi) = if var.m == M::B {
                    (format!("if {copy} {{ u32::MAX }} else {{ 0 }}"), None)
                } else if wide(var.m) {
                    (format!("{copy} as u32"), Some(format!("({copy} as u64 >> 32) as u32")))
                } else if var.m.float() {
                    (format!("{copy}.to_bits()"), None)
                } else {
                    (format!("{copy} as u32"), None)
                };
                let a = self.tmp();
                self.line(format!("let mut {a} = core::mem::transmute::<[uint32x4_t; {regs}], [u32; {}]>({});", 4 * regs, var.name));
                self.line(format!("{a}[j] = {lo};"));
                if let Some(hi) = hi {
                    self.line(format!("{a}[{w} + j] = {hi};"));
                }
                self.line(format!("{} = core::mem::transmute::<[u32; {}], [uint32x4_t; {regs}]>({a});", var.name, 4 * regs));
            }
            self.ind -= 1;
            self.line("}");
            self.line("break;");
            self.ind -= 1;
            self.line("}");
        }
        for (id, var) in saved {
            self.vars.insert((cx.ctx, id), var);
        }
        self.shadows.clear();
        if !ok || std::mem::take(&mut self.shadow_fail) {
            // Rounds of lanes: what was written of them goes (after what the function's top gained since).
            self.out.truncate(at + (self.top - top));
            self.ind = ind;
            self.memo.retain(|m| m.2 <= ind);
            self.valid.retain(|m| m.1 <= ind);
        }
        Ok(())
    }

    fn stmt_loop(&mut self, n: usize, cx: &Cx) -> R<()> {
        let kids: Vec<usize> = self.v.children(n).collect();
        let (cond, body, step) = (kids[0], kids[1], kids.get(2).copied());
        let lm = self.tmp();
        self.line(format!("let mut {lm} = {};", cx.cur));
        let has = |k: Kind| (n..n + self.v.size(n)).any(|i| self.v.kind(i) == k);
        let (hb, hc) = (has(Kind::Break), has(Kind::Continue));
        let brk = self.tmp();
        if hb {
            self.line(format!("let mut {brk} = {};", self.zeros()));
        }
        self.line("loop {");
        self.ind += 1;
        self.line("// Lanes part: each its own rounds.");
        let head = Cx { cur: lm.clone(), divergent: true, left: false, brk: hb.then(|| brk.clone()), exit: None, cont: None, full: false, looped: Some(n), region: Some(n), next: None, ..cx.clone() };
        let c = self.expr(cond, &head)?;
        let k = self.mask(&c)?;
        if hb {
            self.line(format!("{lm} = [{}];", (0..self.p).map(|r| format!("vandq_u32(vbicq_u32({lm}[{r}], {brk}[{r}]), {k}[{r}])")).collect::<Vec<_>>().join(", ")));
        } else {
            self.line(format!("{lm} = [{}];", (0..self.p).map(|r| format!("vandq_u32({lm}[{r}], {k}[{r}])")).collect::<Vec<_>>().join(", ")));
        }
        self.line(format!("if !({}) {{ break; }}", self.any(&lm)));
        // The lanes this round runs (its condition held): where few, each one's rounds alone (its condition, which
        // reads and writes no memory, tested again). Lanes that run none of its rounds leave above, not one by one.
        self.finish_scalar(n, &lm, cx)?;
        let cont = self.tmp();
        if hc {
            self.line(format!("let mut {cont} = {};", self.zeros()));
        }
        let inner = Cx { cur: lm.clone(), divergent: true, left: false, brk: hb.then(|| brk.clone()), exit: None, cont: hc.then(|| cont.clone()), full: false, looped: Some(n), region: Some(n), next: None, ..cx.clone() };
        self.stmt(body, &inner)?;
        if let Some(s) = step {
            let t = self.refresh(&Cx { cont: None, ..inner.clone() });
            // Its lanes, where the body may have ended all of them (a return, a break): some lane runs wherever a
            // statement does, or a gather's lanes have no address of a running lane's to read (`rr_child`'s step,
            // `rr_next`, read lane 0's stale node past the last child its lanes returned).
            if t != lm && self.reads_out_here(s) {
                self.line(format!("if {} {{", self.any(&t)));
                self.ind += 1;
                self.stmt(s, &Cx { cur: t, cont: None, ..inner.clone() })?;
                self.ind -= 1;
                self.line("}");
                let d = self.ind;
                self.memo.retain(|m| m.2 <= d);
                self.valid.retain(|m| m.1 <= d);
            } else {
                self.stmt(s, &Cx { cur: t, cont: None, ..inner.clone() })?;
            }
        }
        // The lanes that returned leave it too (a return of one value too: here, where lanes are apart, it ends the
        // lanes that run it).
        if cx.live != lm && self.any_return(body) {
            let live = cx.live.clone();
            self.line(format!("{lm} = [{}];", (0..self.p).map(|r| format!("vandq_u32({lm}[{r}], {live}[{r}])")).collect::<Vec<_>>().join(", ")));
        }
        self.ind -= 1;
        self.line("}");
        Ok(())
    }

    /// Loop `do body while (cond)`, node `n`: its body, then its condition, in the lanes still in it. A condition of
    /// one value and nothing that leaves it but its end: Rust's loop, its lanes the statement's.
    fn stmt_do(&mut self, n: usize, cx: &Cx) -> R<()> {
        let v = &self.v;
        let kids: Vec<usize> = v.children(n).collect();
        let (body, cond) = (kids[0], kids[1]);
        let end = n + v.size(n);
        let leaves = (n + 1..end).any(|i| matches!(v.kind(i), Kind::Break | Kind::Continue | Kind::Return));
        // A variable the loop sets: its lanes' addresses made before it are not its next rounds' (`addrs`).
        for i in n..end {
            if matches!(v.kind(i), Kind::Store | Kind::Update) && v.kind(v.child(i, 0)) == Kind::Local {
                let key = format!("addr x{}", self.vid(v.child(i, 0)));
                self.memo.retain(|m| m.0 != key);
            }
        }
        if v.level(cond) == crate::k::Level::Uniform && !leaves && !self.effects(cond) {
            self.line("loop {");
            self.ind += 1;
            self.stmt(body, cx)?;
            if let V::S(c, cm) = self.expr(cond, cx)? {
                self.line(format!("if !({}) {{ break; }}", truth(&c, cm)));
                self.ind -= 1;
                self.line("}");
                return Ok(());
            }
            return err("a do loop's condition of one value, of lanes here");
        }
        let has = |k: Kind| (n..end).any(|i| self.v.kind(i) == k);
        let (hb, hc) = (has(Kind::Break), has(Kind::Continue));
        let lm = self.tmp();
        self.line(format!("let mut {lm} = {};", cx.cur));
        let brk = self.tmp();
        if hb {
            self.line(format!("let mut {brk} = {};", self.zeros()));
        }
        self.line("loop {");
        self.ind += 1;
        let cont = self.tmp();
        if hc {
            self.line(format!("let mut {cont} = {};", self.zeros()));
        }
        let inner = Cx { cur: lm.clone(), divergent: true, left: false, brk: hb.then(|| brk.clone()), exit: None, cont: hc.then(|| cont.clone()), full: false, looped: Some(n), region: Some(n), next: None, ..cx.clone() };
        self.stmt(body, &inner)?;
        // The lanes that broke or returned leave; those that continued come to the condition.
        if hb {
            self.line(format!("{lm} = [{}];", (0..self.p).map(|r| format!("vbicq_u32({lm}[{r}], {brk}[{r}])")).collect::<Vec<_>>().join(", ")));
        }
        if cx.live != lm && self.any_return(body) {
            let live = cx.live.clone();
            self.line(format!("{lm} = [{}];", (0..self.p).map(|r| format!("vandq_u32({lm}[{r}], {live}[{r}])")).collect::<Vec<_>>().join(", ")));
        }
        let head = Cx { cur: lm.clone(), divergent: true, left: false, brk: None, exit: None, cont: None, full: false, looped: Some(n), region: Some(n), next: None, ..cx.clone() };
        self.line(format!("if {} {{", self.any(&lm)));
        self.ind += 1;
        let c = self.expr(cond, &head)?;
        let k = self.mask(&c)?;
        self.line(format!("{lm} = [{}];", (0..self.p).map(|r| format!("vandq_u32({lm}[{r}], {k}[{r}])")).collect::<Vec<_>>().join(", ")));
        self.ind -= 1;
        self.line("}");
        self.line(format!("if !({}) {{ break; }}", self.any(&lm)));
        self.ind -= 1;
        self.line("}");
        Ok(())
    }

    /// Statements `kids` in turn, the first's condition `pre` if it is an `if` whose condition is already evaluated.
    /// Where lanes leave (a return, a break), the rest runs for those that remain, if any. Where all lanes run,
    /// an `if` of consecutive lanes against one value is decided for the chunk: none take it, all do, or (the
    /// slow path) some, each with the rest of the statements after it.
    fn seq(&mut self, kids: &[usize], cx: &Cx, mut pre: Option<V>) -> R<()> {
        let mut cx = cx.clone();
        let mut open = 0;
        for (j, &c) in kids.iter().enumerate() {
            let rest = &kids[j + 1..];
            let mark = self.mask_exits.len();
            // Whether statement `c` returns every lane but one: `if (lid != k) return;` (consecutive lanes' id unequal
            // to one value, its only side a return).
            let mut all_but_one = false;
            if self.v.kind(c) == Kind::If && !self.identity_guard(c) {
                let cond = match pre.take() {
                    Some(x) => x,
                    None => {
                        let k0 = self.v.child(c, 0);
                        self.expr(k0, &cx)?
                    }
                };
                all_but_one = matches!(cond, V::Cmp { op: Op::Ne, .. }) && self.v.children(c).count() == 2 && {
                    let t = self.v.child(c, 1);
                    let r = if self.v.kind(t) == Kind::Block && self.v.children(t).count() == 1 { self.v.child(t, 0) } else { t };
                    self.v.kind(r) == Kind::Return
                };
                if let (V::Cmp { op, first, y }, true) = (&cond, cx.full) {
                    let (all, none) = self.decided(*op, first, y);
                    let kids_c: Vec<usize> = self.v.children(c).collect();
                    let exits = self.exits(c);
                    // A side no chunk takes whole (its test `false`: `!=`'s none, `==`'s all) is not written.
                    let mut word = "if";
                    if none != "false" {
                        self.line(format!("{word} {none} {{"));
                        self.ind += 1;
                        if let Some(&e) = kids_c.get(2) {
                            self.stmt(e, &cx)?;
                        }
                        if exits && !kids_c.get(2).is_some_and(|&e| self.ends(e)) {
                            self.seq(rest, &cx, None)?;
                        }
                        self.ind -= 1;
                        word = "} else if";
                    }
                    if all != "false" {
                        self.line(format!("{word} {all} {{"));
                        self.ind += 1;
                        self.stmt(kids_c[1], &cx)?;
                        if exits && !self.ends(kids_c[1]) {
                            self.seq(rest, &cx, None)?;
                        }
                        self.ind -= 1;
                        word = "} else if";
                    }
                    self.line(if word == "if" { "{" } else { "} else {" });
                    self.ind += 1;
                    self.line("// Lanes part: the chunk's lanes on both sides of the bound.");
                    let part = Cx { full: false, ..cx.clone() };
                    if exits {
                        let mut all_kids = vec![c];
                        all_kids.extend_from_slice(rest);
                        self.seq(&all_kids, &part, Some(cond))?;
                    } else {
                        self.if_with(c, cond, &part)?;
                    }
                    self.ind -= 1;
                    self.line("}");
                    if exits {
                        break;
                    }
                    if !self.masked_exit(mark, &cx) {
                        continue;
                    }
                } else {
                    self.if_with(c, cond, &cx)?;
                }
            } else {
                pre = None;
                self.stmt(c, &cx)?;
            }
            // An exit written as Rust's (`return`, a label's `break`: under control of one value, all the lanes that
            // run it or none) ends them all: the rest needs no mask. One written as a mask may end some.
            let masked = self.masked_exit(mark, &cx);
            let varying = self.exits(c) && masked;
            if !rest.is_empty() && masked {
                // Lanes left: the rest runs for those that remain, if any.
                let t = self.refresh(&cx);
                self.line(format!("if {} {{", self.any(&t)));
                self.ind += 1;
                open += 1;
                // An exit of one value, written as a mask, ends all the lanes that run it or none: those that go on
                // are all of them.
                if !varying {
                    continue;
                }
                // Lanes that left are not these: a write of the rest (a result too) is these lanes' alone.
                let returns = !(c..c + self.v.size(c)).any(|i| matches!(self.v.kind(i), Kind::Break | Kind::Continue));
                cx.left = (!cx.divergent || cx.left) && returns && cx.looped.is_none() && cx.region.is_none();
                cx.divergent = cx.divergent || cx.cur != t || cx.res.is_some();
                cx.cur = t;
                cx.full = false;
                // The others returned: one lane at most goes on.
                cx.cold |= all_but_one;
            }
        }
        for _ in 0..open {
            self.ind -= 1;
            self.line("}");
        }
        Ok(())
    }

    /// Whether some of `cx`'s lanes may have left before a statement where they run (lanes apart, or a return of some
    /// written as a mask in this function): a result there is the running lanes' alone. A lane an instance of some
    /// lanes does not run reads no result of it.
    fn left_before(&self, cx: &Cx) -> bool {
        cx.divergent || self.mask_exits[self.fn_exits..].contains(&cx.live)
    }

    /// Whether an exit written since `mark` (`mask_exits`) is one of `cx`'s: a return's (its `live`), or its
    /// loop's `continue` or `break`. One of one value, written as a mask (no Rust label of its loop to take), ends the
    /// lanes that run it as one of each lane's does.
    fn masked_exit(&self, mark: usize, cx: &Cx) -> bool {
        self.mask_exits[mark..].iter().any(|t| *t == cx.live || cx.cont.as_ref() == Some(t) || cx.brk.as_ref() == Some(t))
    }

    /// Whether statement `n`, run by all lanes, ends their run of the statements after it (it ends in a return,
    /// a break or a continue on every path).
    fn ends(&self, n: usize) -> bool {
        match self.v.kind(n) {
            Kind::Return | Kind::Break | Kind::Continue => true,
            Kind::Block => self.v.children(n).last().is_some_and(|c| self.ends(c)),
            Kind::If => {
                let k: Vec<usize> = self.v.children(n).collect();
                k.len() == 3 && self.ends(k[1]) && self.ends(k[2])
            }
            _ => false,
        }
    }

    /// Whether all, and whether none, of the chunk's lanes `first + j` are `op y`, as Rust conditions (a lane past
    /// `u32::MAX` wraps, so a chunk that does is neither).
    fn decided(&self, op: Op, first: &str, y: &str) -> (String, String) {
        let w1 = self.w - 1;
        let (f, e, y) = (format!("(({first}) as u64)"), format!("(({first}) as u64 + {w1})"), format!("(({y}) as u64)"));
        let nw = format!("{e} <= u32::MAX as u64");
        let between = format!("({nw} && ({y} < {f} || {y} > {e}))");
        match op {
            Op::Ge => (format!("({nw} && {f} >= {y})"), format!("{e} < {y}")),
            Op::Gt => (format!("({nw} && {f} > {y})"), format!("{e} <= {y}")),
            Op::Lt => (format!("{e} < {y}"), format!("({nw} && {f} >= {y})")),
            Op::Le => (format!("{e} <= {y}"), format!("({nw} && {f} > {y})")),
            Op::Eq => ("false".into(), between),
            _ => (between, "false".into()),
        }
    }

    /// `if` statement `n` whose condition is `c`: Rust's, of one value; else its lanes' mask, each branch run if
    /// any lane takes it.
    fn if_with(&mut self, n: usize, c: V, cx: &Cx) -> R<()> {
        let kids: Vec<usize> = self.v.children(n).collect();
        // A condition of one value held as each lane's (a variable set where lanes were apart, or from a private
        // array's registers): any running lane's, so that its sides' exits are the statement's (a return of a probe
        // loop, `cache_find`'s, otherwise ends lanes in rounds that never test them, and the loop never leaves).
        let c = match c {
            c @ V::S(..) => c,
            c if self.v.level(kids[0]) == crate::k::Level::Uniform => {
                let k = self.mask(&c)?;
                let on = if cx.full { k } else { let cur = cx.cur.clone(); self.map(|r| format!("vandq_u32({k}[{r}], {cur}[{r}])")) };
                V::S(self.any(&on), M::B)
            }
            c => c,
        };
        if let V::S(c, _) = &c {
            self.line(format!("if {} {{", truth(c, M::B)));
            self.ind += 1;
            self.stmt(kids[1], cx)?;
            self.ind -= 1;
            if kids.len() > 2 {
                self.line("} else {");
                self.ind += 1;
                self.stmt(kids[2], cx)?;
                self.ind -= 1;
            }
            self.line("}");
            return Ok(());
        }
        // A lane's id equal to one value (consecutive lanes', `V::Cmp`), alone or with another condition (`one_lane`):
        // at most one lane takes the first side.
        let k = self.mask(&c)?;
        self.one_side = self.one_lane.contains(&k);
        let hint = self.v.w(n, 1);
        if cx.full && hint != 0 && !self.exits(n) {
            // A chunk whose lanes all go the way the hint says runs that side unmasked; another, both masked.
            let (test, side) = if hint & crate::k::IF_LIKELY != 0 { (self.all(&k), Some(kids[1])) } else { (format!("!{}", self.any(&k)), kids.get(2).copied()) };
            self.line(format!("if {test} {{"));
            self.ind += 1;
            if let Some(side) = side {
                self.stmt(side, cx)?;
            }
            self.ind -= 1;
            self.line("} else {");
            self.ind += 1;
            self.line("// Lanes part: the chunk's lanes go both ways.");
            self.sides(n, &k, &Cx { full: false, ..cx.clone() })?;
            self.ind -= 1;
            self.line("}");
            return Ok(());
        }
        self.sides(n, &k, cx)
    }

    /// `if` statement `n`'s sides, the lanes of `cx` whose mask `k` holds taking the first, the others the second.
    /// Where it rejoins, each side runs masked, whether or not a lane takes it, unless it may read where no lane
    /// runs; where it may end lanes, each side runs where some lane takes it.
    fn sides(&mut self, n: usize, k: &str, cx: &Cx) -> R<()> {
        let kids: Vec<usize> = self.v.children(n).collect();
        let cur = cx.cur.clone();
        let one = std::mem::take(&mut self.one_side);
        let rejoins = !self.exits(n);
        let t = if cx.full { k.to_string() } else { self.map(|r| format!("vandq_u32({cur}[{r}], {k}[{r}])")) };
        let hint = self.v.w(n, 1);
        let inner = Cx { cur: t.clone(), divergent: true, left: false, full: false, looped: None, region: Some(kids[1]), cold: cx.cold || one || hint & crate::k::IF_UNLIKELY != 0, ..cx.clone() };
        self.side(kids[1], &t, &inner, rejoins)?;
        if kids.len() > 2 {
            let e = if cx.full { self.map(|r| format!("vmvnq_u32({k}[{r}])")) } else { self.map(|r| format!("vbicq_u32({cur}[{r}], {k}[{r}])")) };
            let inner = Cx { cur: e.clone(), divergent: true, left: false, full: false, looped: None, region: Some(kids[2]), cold: cx.cold || hint & crate::k::IF_LIKELY != 0, ..cx.clone() };
            self.side(kids[2], &e, &inner, rejoins)?;
        }
        Ok(())
    }

    /// One side `s` of an `if`, its lanes `t`: run masked, or (where it may end lanes, or read where none runs)
    /// where any lane takes it.
    fn side(&mut self, s: usize, t: &str, cx: &Cx, rejoins: bool) -> R<()> {
        let (at, top) = (self.out.len(), self.top);
        self.line("{");
        let open = self.out[at..].to_string();
        let before = std::mem::replace(&mut self.risky, false);
        self.ind += 1;
        self.stmt(s, cx)?;
        self.ind -= 1;
        self.line("}");
        if self.risky || (!rejoins && !self.merged_exit(s)) {
            // Its opening, past what the function's top gained since (hoisted loads).
            let at = at + (self.top - top);
            self.out.replace_range(at..at + open.len(), &open.replacen('{', &format!("if {} {{", self.any(t)), 1));
        }
        self.risky |= before;
        Ok(())
    }

    /// Whether side `s`, which ends some lanes, is a value merged by its mask and those lanes let off: a `return`
    /// (or a value set, then one) of expressions with no loop, call or effect. Run masked, it costs less than a test of
    /// whether any lane takes it: the test is a reduction across the lanes and a branch, each of a chain of returns.
    fn merged_exit(&self, s: usize) -> bool {
        let n = s + self.v.size(s);
        self.ends(s)
            && self.v.size(s) <= 24
            && (s..n).all(|i| !matches!(self.v.kind(i), Kind::While | Kind::Do | Kind::For | Kind::Call | Kind::Inline | Kind::Update | Kind::Break | Kind::Continue | Kind::If))
            && !self.effects(s)
    }

    /// Node `n` with its casts stripped.
    fn bare(&self, mut n: usize) -> usize {
        while self.v.kind(n) == Kind::Cast {
            n = self.v.child(n, 0);
        }
        n
    }

    /// The variable whose whole value node `n` loads, if it is one.
    fn loaded(&self, n: usize) -> Option<u32> {
        let n = self.bare(n);
        (self.v.kind(n) == Kind::Load && self.v.kind(self.v.child(n, 0)) == Kind::Local && self.v.w(self.v.child(n, 0), 2) == 0).then(|| self.vid(self.v.child(n, 0)))
    }

    /// Whether `if` statement `n` is `if (x > 0) r(x)` (or `x != 0`), `x` unsigned and `r` the unread reduction of
    /// `x` at one address (an atomic maximum, sum or or, or a function of one): a lane that does not take it adds
    /// the reduction's identity, so all may run it, and the reduction is skipped where its result is the identity.
    fn identity_guard(&self, n: usize) -> bool {
        let v = &self.v;
        let kids: Vec<usize> = v.children(n).collect();
        if kids.len() != 2 || v.level(n) == crate::k::Level::Uniform {
            return false;
        }
        let c = self.bare(kids[0]);
        if v.kind(c) != Kind::Bin || !matches!(Op::of(v.w(c, 0)), Op::Gt | Op::Ne) || M(v.w(c, 1)) != M::U32 {
            return false;
        }
        let (a, z) = (v.child(c, 0), self.bare(v.child(c, 1)));
        let Some(x) = self.loaded(a) else { return false };
        if v.kind(z) != Kind::Const || v.w(z, 1) != 0 || v.w(z, 2) != 0 {
            return false;
        }
        let reduces = |b: usize, val: u32, via_param: bool| -> bool {
            v.kind(b) == Kind::Builtin
                && matches!(Builtin::of(v.w(b, 0)), Builtin::AtomicMax | Builtin::AtomicAdd | Builtin::AtomicOr)
                && M(v.w(b, 1)) == M::U32
                && self.loaded(v.child(b, 1)) == Some(val)
                && (via_param || self.unread(b))
        };
        // The branch: one expression statement.
        let mut t = kids[1];
        while v.kind(t) == Kind::Block && v.children(t).count() == 1 {
            t = v.child(t, 0);
        }
        if v.kind(t) != Kind::Expr {
            return false;
        }
        let e = v.child(t, 0);
        match v.kind(e) {
            Kind::Builtin => reduces(e, x, false),
            Kind::Call => {
                let Some(&b) = self.bodies.get(&v.w(e, 3)) else { return false };
                let args: Vec<usize> = v.children(e).collect();
                let Some(k) = args.iter().position(|&a| self.loaded(a) == Some(x)) else { return false };
                let pk = k as u32;
                // Its body: one statement, the reduction of the parameter (its value, if returned, read by none).
                let mut s = v.child(b, 0);
                while v.kind(s) == Kind::Block && v.children(s).count() == 1 {
                    s = v.child(s, 0);
                }
                matches!(v.kind(s), Kind::Expr | Kind::Return) && v.children(s).count() == 1 && reduces(v.child(s, 0), pk, true) && self.unread(e)
            }
            _ => false,
        }
    }

    /// Node range of `cx`'s function, and its variable `off`'s accesses there (not its inner functions').
    fn accesses(&self, cx: &Cx, off: u32) -> Vec<usize> {
        let f = if cx.kernel { 0 } else { self.bodies[&cx.body] };
        let mut out = Vec::new();
        let mut i = f + 1;
        while i < f + self.v.size(f) {
            if self.v.kind(i) == Kind::Body {
                i += self.v.size(i);
                continue;
            }
            if self.v.kind(i) == Kind::Local && self.vid(i) == off {
                out.push(i);
            }
            i += 1;
        }
        out
    }

    /// Parameter `p` (a function's number and the parameter's) of consecutive lanes would take a chunk that crosses
    /// no `2^k`: its callers test theirs from the next pass (the smallest `k` asked, which serves every larger).
    /// A chunk's lanes' ids in the group from a multiple of its width (`lid0`, each chunk's first), and of a kernel of
    /// a group of one SIMD group (`one`) their ids in the grid too (`l.group[0] * w`): their chunk crosses no `2^k` of
    /// `w` or more (`Sh::Run`), so an id shifted down by them (`i / 32`, the delta operations' item's threadgroup) is
    /// one value, and what it reaches its SIMD group's.
    fn one_run(&mut self) {
        self.runs.insert("lid0".into(), self.w.trailing_zeros());
        if self.one {
            self.runs.insert(GID.into(), self.w.trailing_zeros());
        }
    }

    fn want(&mut self, p: (u32, usize), k: u32) {
        let w = self.wants.entry(p).or_insert(u32::MAX);
        if k < *w {
            *w = k;
            self.again = true;
        }
    }

    /// Node `n`'s parent.
    fn parent(&self, n: usize) -> Option<usize> {
        (0..n).rev().find(|&q| q + self.v.size(q) > n)
    }

    /// Whether every read of variable `off` of `cx`'s function (a load of it, an update) is of one value in the lanes
    /// that run it (the vector tape's `Uniform`: where control rejoins, a variable written apart is raised to the
    /// level that split it, so a read there is not). Then one value holds it, whatever lanes run its writes: a lane
    /// that did not run one never reads what it wrote as its own.
    fn read_uniform(&self, cx: &Cx, off: u32) -> bool {
        let f = if cx.kernel { 0 } else { self.bodies[&cx.body] };
        let inner = |i: usize| self.bodies.values().any(|&b| b != f && b > f && b < i && i < b + self.v.size(b));
        let mut any = false;
        for i in f..f + self.v.size(f) {
            if self.v.kind(i) != Kind::Local || self.vid(i) != off || inner(i) {
                continue;
            }
            let Some(q) = self.parent(i) else { return false };
            match self.v.kind(q) {
                Kind::Load | Kind::Update if self.v.child(q, 0) == i && self.v.w(i, 2) == 0 => {
                    if self.v.level(q) != crate::k::Level::Uniform {
                        return false;
                    }
                    any = true;
                }
                Kind::Store if self.v.child(q, 0) == i && self.v.w(i, 2) == 0 => {}
                _ => return false,
            }
        }
        any
    }

    /// Whether variable `off`, written where `cx`'s lanes run (lanes apart), is read by none of the lanes that do
    /// not: then its write needs no mask. Either the lanes off have returned (`Cx::left`); or the statements are a
    /// varying loop's (at its level), the loop holds
    /// no `continue` nor lies in a loop, and no access of the variable follows it (a lane that leaves never reads
    /// it again); or every access lies in the statement whose lanes run, the first a write of it there on every
    /// path (each entry writes it before it reads it).
    fn dead_off(&self, cx: &Cx, off: u32) -> bool {
        if cx.left {
            return true;
        }
        let acc = self.accesses(cx, off);
        let within = |s: usize, i: usize| s <= i && i < s + self.v.size(s);
        if let Some(l) = cx.looped {
            let f = if cx.kernel { 0 } else { self.bodies[&cx.body] };
            let nested = (f..l).any(|q| matches!(self.v.kind(q), Kind::While | Kind::For) && within(q, l));
            let cont = (l..l + self.v.size(l)).any(|i| self.v.kind(i) == Kind::Continue);
            if !nested && !cont && acc.iter().all(|&i| i < l + self.v.size(l)) {
                return true;
            }
        }
        // Outside the statement, writes, and reads no lane reaches after it: before it, in no loop around it (the C
        // written from CLIF declares every variable at its function's top, `uint64_t v14 = 0;`).
        let write = |i: usize| self.parent(i).is_some_and(|q| self.v.kind(q) == Kind::Store && self.v.child(q, 0) == i && self.v.w(i, 2) == 0);
        let f = if cx.kernel { 0 } else { self.bodies[&cx.body] };
        // Every read after the store being written (`store_at`), in its block (the C's values are defined where they
        // dominate their reads): the lanes that read it wrote it, the store a statement of the block, run by its
        // lanes. Each other write outside the block, before it, in no loop around it.
        if let Some(w) = self.store_at
            && self.v.kind(self.v.child(w, 0)) == Kind::Local
            && self.v.w(self.v.child(w, 0), 2) == 0
            && self.vid(self.v.child(w, 0)) == off
            && let Some(st) = self.parent(w).filter(|&q| self.v.kind(q) == Kind::Expr).or(Some(w))
            && let Some(b) = self.parent(st).filter(|&q| self.v.kind(q) == Kind::Block)
        {
            // A block of a block (the C's scope of its temporaries, `{uint64_t t0=v106;v84=t0;}`): its lanes the
            // outer's.
            let (mut st, mut b) = (st, b);
            while let Some(q) = self.parent(b).filter(|&q| self.v.kind(q) == Kind::Block) {
                (st, b) = (b, q);
            }
            let end = st + self.v.size(st);
            let loops = |i: usize| (f..b).any(|q| matches!(self.v.kind(q), Kind::While | Kind::For | Kind::Do) && within(q, b) && within(q, i));
            let write = |i: usize| self.parent(i).is_some_and(|q| matches!(self.v.kind(q), Kind::Store | Kind::Update) && self.v.child(q, 0) == i && self.v.w(i, 2) == 0);
            let ok = acc.iter().all(|&i| {
                if i == self.v.child(w, 0) {
                    true
                } else if write(i) {
                    i < b && !loops(i)
                } else {
                    within(b, i) && (i >= end || within(self.v.child(w, 1), i))
                }
            });
            if ok {
                return true;
            }
        }
        // The store being written, in a branch where lanes are apart (`Cx::region`, an `if`'s side), under blocks and
        // `if`s of one value (else the region would be theirs) and no loop: it runs once a time the branch runs, by
        // each of its lanes that has not left. Every read of the variable in the branch after it, not on another side
        // of an `if` it is in: the lanes that read it wrote it then. Each other write is its own (`dead_off` of it).
        if let Some(w) = self.store_at
            && let Some(rg) = cx.region
            && self.parent(rg).is_some_and(|q| self.v.kind(q) == Kind::If)
            && self.v.kind(self.v.child(w, 0)) == Kind::Local
            && self.v.w(self.v.child(w, 0), 2) == 0
            && self.vid(self.v.child(w, 0)) == off
            && within(rg, w)
        {
            let mut path = Vec::new();
            let mut q = self.parent(w);
            let mut ok = true;
            while let Some(x) = q {
                path.push(x);
                if x == rg {
                    break;
                }
                if !matches!(self.v.kind(x), Kind::Expr | Kind::Block | Kind::If) {
                    ok = false;
                    break;
                }
                q = self.parent(x);
            }
            let (lhs, rhs) = (self.v.child(w, 0), self.v.child(w, 1));
            let end = w + self.v.size(w);
            let write = |i: usize| self.parent(i).is_some_and(|q| matches!(self.v.kind(q), Kind::Store | Kind::Update) && self.v.child(q, 0) == i && self.v.w(i, 2) == 0 && self.v.kind(q) == Kind::Store);
            ok &= path.last() == Some(&rg);
            if ok
                && acc.iter().all(|&i| {
                    i == lhs
                        || write(i)
                        || within(rhs, i)
                        || within(rg, i) && i >= end && path.iter().find(|&&x| within(x, i)).is_some_and(|&x| self.v.kind(x) != Kind::If)
                })
            {
                return true;
            }
        }
        // A loop holds both node `s` and `i`.
        let around = |s: usize, i: usize| (f..s).any(|q| matches!(self.v.kind(q), Kind::While | Kind::For | Kind::Do) && within(q, s) && within(q, i));
        if let Some(s) = cx.region
            && acc.iter().all(|&i| within(s, i) || write(i) || i < s && !around(s, i))
            && let Some(&first) = acc.iter().find(|&&i| within(s, i))
            && let Some(st) = self.parent(first)
            && self.v.kind(st) == Kind::Store
            && self.v.child(st, 0) == first
            && !acc.iter().any(|&i| within(self.v.child(st, 1), i))
        {
            // Unconditional in the statement: only blocks and an expression statement between them.
            let mut q = self.parent(st);
            while let Some(x) = q {
                if x == s || (matches!(self.v.kind(s), Kind::While | Kind::For) && x == self.v.child(s, 1)) {
                    return true;
                }
                if !matches!(self.v.kind(x), Kind::Block | Kind::Expr) {
                    return false;
                }
                q = self.parent(x);
            }
        }
        false
    }

    /// Whether builtin node `i` reaches past its lanes' values: memory (an atomic) or the other threads (a sync point,
    /// a yield). Ids, sizes, bit counts and the like are values; a fence is nothing on the CPU.
    fn builtin_reaches(&self, i: usize) -> bool {
        let b = Builtin::of(self.v.w(i, 0));
        b.syncs()
            || matches!(
                b,
                Builtin::Barrier
                    | Builtin::Yield
                    | Builtin::AtomicAdd
                    | Builtin::AtomicSub
                    | Builtin::AtomicAnd
                    | Builtin::AtomicOr
                    | Builtin::AtomicXor
                    | Builtin::AtomicXchg
                    | Builtin::AtomicMin
                    | Builtin::AtomicMax
                    | Builtin::AtomicCmpxchg
                    | Builtin::AtomicInc
                    | Builtin::AtomicDec
                    | Builtin::LocalAtomicAdd
                    | Builtin::LocalAtomicSub
                    | Builtin::LocalAtomicInc
                    | Builtin::LocalAtomicDec
                    | Builtin::AtomicLoad
                    | Builtin::AtomicStore
            )
    }

    /// Whether expression `n` reads or writes memory itself (a load, a store, a copy that is not a local's, a builtin
    /// that reaches memory, a call inlined here), not through a function it calls: an instance of some lanes returns
    /// where none runs (`body`) where this holds.
    fn reads_out_here(&self, n: usize) -> bool {
        (n..n + self.v.size(n)).any(|i| match self.v.kind(i) {
            Kind::Inline => true,
            Kind::Builtin => self.builtin_reaches(i),
            Kind::Load | Kind::Store | Kind::Update => self.v.kind(self.v.child(i, 0)) != Kind::Local,
            Kind::Copy => self.v.kind(self.v.child(i, 0)) != Kind::Local || self.v.kind(self.v.child(i, 1)) != Kind::Local,
            _ => false,
        })
    }

    /// Whether expression `n` writes memory or meets other threads (a store, an atomic, a barrier, a call).
    fn effects(&self, n: usize) -> bool {
        (n..n + self.v.size(n)).any(|i| match self.v.kind(i) {
            Kind::Store | Kind::Update | Kind::Call | Kind::Inline => true,
            Kind::Builtin => !matches!(Builtin::of(self.v.w(i, 0)), Builtin::LocalId | Builtin::LocalSize | Builtin::GlobalId | Builtin::GlobalSize | Builtin::GroupId | Builtin::NumGroups | Builtin::SubGroupLocalId),
            _ => false,
        })
    }

    /// Whether statement `n` may end some lanes' run of the statements after it (a return, break or continue in it).
    fn exits(&self, n: usize) -> bool {
        (n..n + self.v.size(n)).any(|i| matches!(self.v.kind(i), Kind::Return | Kind::Break | Kind::Continue) && self.v.level(i) != crate::k::Level::Uniform)
    }

    /// Whether statement `n` holds a return, of some lanes or of one value.
    fn any_return(&self, n: usize) -> bool {
        (n..n + self.v.size(n)).any(|i| self.v.kind(i) == Kind::Return)
    }

    /// The lanes of `cx` that remain: not returned, broken out or gone on.
    fn refresh(&mut self, cx: &Cx) -> String {
        if cx.cur == cx.live && cx.brk.is_none() && cx.cont.is_none() {
            return cx.live.clone();
        }
        let cur = cx.cur.clone();
        let live = cx.live.clone();
        let brk = cx.brk.clone();
        let cont = cx.cont.clone();
        self.map(|r| {
            let mut e = format!("vandq_u32({cur}[{r}], {live}[{r}])");
            if let Some(b) = &brk {
                e = format!("vbicq_u32({e}, {b}[{r}])");
            }
            if let Some(c) = &cont {
                e = format!("vbicq_u32({e}, {c}[{r}])");
            }
            e
        })
    }

    // Expressions.

    fn expr(&mut self, n: usize, cx: &Cx) -> R<V> {
        self.expr_at(n, cx).map_err(|e| if e.0.contains(" (node ") { e } else { Error(format!("{} (node {n})", e.0)) })
    }

    /// `v`, a call's argument, one value's expression of more than `NAMED_EXPR` bytes as a name's (bound where the call
    /// is), so the call's text is not its text again.
    fn named_arg(&mut self, v: V) -> R<V> {
        Ok(match v {
            V::S(s, m) if s.len() > NAMED_EXPR && !m.is_agg() => {
                let t = self.tmp();
                let ty = if m == M::B { "bool".to_string() } else { self.ty(m, false)? };
                self.line(format!("let {t}: {ty} = {s};"));
                V::S(t, m)
            }
            v => v,
        })
    }

    /// Whether expression `n` reads memory (a load of anything but a variable) or calls (a function, an inlined one, a
    /// builtin) or writes: what a short circuit's right side runs only where the left side does not decide.
    fn reads_or_calls(&self, n: usize) -> bool {
        (n..n + self.v.size(n)).any(|i| match self.v.kind(i) {
            Kind::Load => self.v.kind(self.v.child(i, 0)) != Kind::Local,
            Kind::Call | Kind::Inline | Kind::Builtin | Kind::Store | Kind::Update => true,
            _ => false,
        })
    }

    fn expr_at(&mut self, n: usize, cx: &Cx) -> R<V> {
        let v = &self.v;
        let p = v.p(n);
        let kids: Vec<usize> = v.children(n).collect();
        Ok(match v.kind(n) {
            Kind::Const => {
                // A pointer's constant: an integer (an offset, or null), as `u64`.
                let m = if M(p[0]) == M::PTR { M::U64 } else { M(p[0]) };
                let x = u64::from(p[1]) | u64::from(p[2]) << 32;
                V::S(literal(m, x)?, m)
            }
            Kind::Local if self.struct_of(n, cx).is_some() => return self.struct_bytes(n, cx),
            // A structure in memory, not an alias: each lane's row, plus the byte.
            Kind::Local if self.mems.contains_key(&(cx.ctx, self.vid(n))) && !self.aliases.contains(&(cx.ctx, self.vid(n))) => {
                let (name, size) = self.mems[&(cx.ctx, self.vid(n))].clone();
                if self.mem_one.contains(&(cx.ctx, self.vid(n))) {
                    return self.at_byte(V::S(format!("({name}.as_mut_ptr() as *const u8)"), M::PTR), p[2]);
                }
                let a = V::At { base: format!("({name}.as_mut_ptr() as *const u8)"), idx: Box::new(V::Iota("0u32".into(), M::U32)), scale: size };
                return self.at_byte(a, p[2]);
            }
            Kind::Local if self.v.w(n, 2) == 0 && self.arrays.contains_key(&(cx.ctx, self.vid(n))) => {
                let (name, e, b) = self.arrays[&(cx.ctx, self.vid(n))].clone();
                V::Arr(name, e, b)
            }
            Kind::Local => {
                let off = self.vid(n);
                // A structure read where it lies (`Kind::Copy`), or a parameter of one at each lane's address: its
                // address, plus the byte asked.
                if (self.aliases.contains(&(cx.ctx, off)) || self.agg_param(cx, off))
                    && let Some(Var { fixed: Some(a), .. }) = self.vars.get(&(cx.ctx, off)).cloned()
                {
                    return self.at_byte(a, p[2]);
                }
                match self.vars.get(&(cx.ctx, off)).cloned() {
                    // An aggregate's (a structure's bytes where they are, or a parameter of one, of any size): its
                    // address.
                    Some(var) if var.m == M::PTR && !var.lanes && (self.v.w(n, 1) > 8 || self.agg_param(cx, off)) => self.at_byte(V::S(var.name.clone(), M::PTR), p[2])?,
                    // A variable's own (not one of a parameter's shape): each lane's, passed by `&mut` (`V::Ref`).
                    Some(var) if var.fixed.is_none() && p[2] == 0 => {
                        if !var.lanes {
                            self.lanes.insert((cx.ctx, off), true);
                            self.addressed.insert(var.name.clone());
                            self.again = true;
                        }
                        V::Ref(var.name.clone(), var.m)
                    }
                    _ => return err(format!("the address of a thread's variable (at {off})")),
                }
            }
            Kind::Load => {
                let m = M(p[0]);
                match self.elem(kids[0], cx)? {
                    Some(Elem::One(e)) => return Ok(V::L(e, m)),
                    Some(Elem::Lanes(at)) => return self.lane_load(&at, m),
                    None => {}
                }
                if m.is_agg() {
                    if self.struct_of(kids[0], cx).is_some() {
                        return self.struct_bytes(kids[0], cx);
                    }
                    return self.expr(kids[0], cx);
                }
                // A scalar of constant memory (a `__constant` variable's), which nothing writes: its value.
                if self.v.kind(kids[0]) == Kind::Global
                    && !m.float()
                    && m != M::PTR
                    && let Some(b) = self.data.get(self.v.w(kids[0], 0) as usize..).and_then(|d| d.get(..m.bytes() as usize))
                {
                    let x = b.iter().rev().fold(0u64, |x, &y| x << 8 | u64::from(y));
                    return Ok(V::S(literal(m, x)?, m));
                }
                if let Some(var) = self.var_of(kids[0], cx) {
                    if let Some(f) = var.fixed {
                        return Ok(f);
                    }
                    return Ok(if var.lanes {
                        if var.m == M::B { V::K(var.name) } else { V::L(var.name, var.m) }
                    } else if var.iota {
                        V::Iota(var.name, var.m)
                    } else {
                        V::S(var.name, var.m)
                    });
                }
                let a = self.expr(kids[0], cx)?;
                // Through a variable's address: the variable.
                if let V::Ref(place, rm) = &a {
                    if rm.bytes() != m.bytes() {
                        return err(format!("a load of {m:?} from a variable of {rm:?}"));
                    }
                    return Ok(if m == M::B { V::K(place.clone()) } else { V::L(place.clone(), m) });
                }
                // A field of a struct passed by value (its bytes the caller's, which nothing here writes): read once,
                // at the function's start; not one lane's (`j`'s, of a call of each lane in turn), which is made in
                // that lane's turn.
                if let V::S(at, _) = &a
                    && self.of_value(kids[0], cx)
                    && !names_j(at)
                {
                    {
                        let e = format!("({at} as *const {}).read_unaligned()", scalar(m)?);
                        if let Some(h) = self.hoisted.get(&e) {
                            return Ok(V::S(h.clone(), m));
                        }
                        let h = format!("a{}", self.hoisted.len());
                        let text = format!("    let {h}: {} = {e};\n", scalar(m)?);
                        self.out.insert_str(self.top, &text);
                        self.top += text.len();
                        self.hoisted.insert(e, h.clone());
                        return Ok(V::S(h, m));
                    }
                }
                self.load(m, &a, cx)?
            }
            Kind::Store => {
                let m = M(p[0]);
                let x = self.expr(kids[1], cx)?;
                match self.elem(kids[0], cx)? {
                    Some(Elem::One(e)) => {
                        self.set_elem(&e, m, &x, cx)?;
                        return Ok(x);
                    }
                    Some(Elem::Lanes(at)) => {
                        self.lane_store(&at, m, &x, cx)?;
                        return Ok(x);
                    }
                    None => {}
                }
                if let Some(var) = self.var_of(kids[0], cx) {
                    let at = self.store_at.replace(n);
                    let done = self.assign(&var, x.clone(), cx);
                    self.store_at = at;
                    done?;
                    return Ok(x);
                }
                let a = self.expr(kids[0], cx)?;
                // Through a variable's address: the variable, as its own store in the lanes that run.
                if let V::Ref(place, rm) = a {
                    let var = Var { name: place, m: rm, lanes: true, iota: false, fixed: None };
                    self.assign(&var, x.clone(), cx)?;
                    return Ok(x);
                }
                self.store(m, &a, &x, cx)?;
                x
            }
            Kind::Update => {
                let (op, lm, om, post) = (Op::of(p[0]), M(p[1]), M(p[2]), p[3] != 0);
                // An element of each lane's own: its old value gathered, the operation, the new scattered.
                let elem = self.elem(kids[0], cx)?;
                if let Some(Elem::Lanes(at)) = &elem {
                    let old = self.lane_load(at, lm)?;
                    let x = self.expr(kids[1], cx)?;
                    let op = if op == Op::None { Op::Add } else { op };
                    let saved = if post { Some(self.hold(&old)?) } else { None };
                    let new = self.bin(op, om, &old, &x)?;
                    self.lane_store(at, lm, &new, cx)?;
                    return Ok(saved.unwrap_or(new));
                }
                if let Some(Elem::One(e)) = elem {
                    let old = V::L(e.clone(), lm);
                    let x = self.expr(kids[1], cx)?;
                    let op = if op == Op::None { Op::Add } else { op };
                    let saved = if post { Some(self.hold(&old)?) } else { None };
                    let new = self.bin(op, om, &old, &x)?;
                    self.set_elem(&e, lm, &new, cx)?;
                    return Ok(saved.unwrap_or(new));
                }
                let var = match self.var_of(kids[0], cx) {
                    Some(var) => var,
                    // Through a variable's address: the variable.
                    None => match self.expr(kids[0], cx)? {
                        V::Ref(place, rm) => Var { name: place, m: rm, lanes: true, iota: false, fixed: None },
                        // Memory's: its value loaded, the operation, the value stored (in the lanes that run).
                        a => {
                            let old = self.load(lm, &a, cx)?;
                            let x = self.expr(kids[1], cx)?;
                            let op = if op == Op::None { Op::Add } else { op };
                            let saved = if post { Some(self.hold(&old)?) } else { None };
                            let new = self.bin(op, om, &old, &x)?;
                            self.store(lm, &a, &new, cx)?;
                            return Ok(saved.unwrap_or(new));
                        }
                    },
                };
                let old = if var.lanes { V::L(var.name.clone(), var.m) } else if var.iota { V::Iota(var.name.clone(), var.m) } else { V::S(var.name.clone(), var.m) };
                let x = self.expr(kids[1], cx)?;
                let op = if op == Op::None { Op::Add } else { op };
                let _ = lm;
                // A count of each lane where lanes are apart, which a lane that does not run reads again: its
                // mask added (all ones a lane that runs, -1), not a select.
                let off = var_off(&var.name);
                if var.lanes && !wide(var.m) && cx.divergent && matches!(op, Op::Add | Op::Sub) && !self.dead_off(cx, off)
                    && let V::S(c, _) = &x
                    && let Some(c) = konst(c)
                {
                    let saved = if post { Some(self.hold(&old)?) } else { None };
                    let (name, cur) = (var.name.clone(), cx.cur.clone());
                    let f = |r: u32| match (op, c) {
                        (Op::Add, 1) => format!("vsubq_u32({name}[{r}], {cur}[{r}])"),
                        (Op::Sub, 1) => format!("vaddq_u32({name}[{r}], {cur}[{r}])"),
                        (Op::Add, c) => format!("vaddq_u32({name}[{r}], vandq_u32({cur}[{r}], vdupq_n_u32({c})))"),
                        (_, c) => format!("vsubq_u32({name}[{r}], vandq_u32({cur}[{r}], vdupq_n_u32({c})))"),
                    };
                    let parts: Vec<String> = (0..self.p).map(f).collect();
                    self.line(format!("{name} = [{}];", parts.join(", ")));
                    return Ok(saved.unwrap_or(V::L(name, var.m)));
                }
                let new = self.bin(op, om, &old, &x)?;
                let saved = if post { Some(self.hold(&old)?) } else { None };
                self.assign(&var, new.clone(), cx)?;
                saved.unwrap_or(new)
            }
            Kind::Bin => {
                let (op, m) = (Op::of(p[0]), M(p[1]));
                let a = self.expr(kids[0], cx)?;
                let b = self.expr(kids[1], cx)?;
                // A thread's array past its first elements (a constant of whole elements): the array of the rest,
                // its registers in place.
                if op == Op::Add
                    && let (V::Arr(place, e, eb), V::S(k, _)) = (&a, &b)
                    && let Some(k) = konst64(k)
                    && k % u64::from(*eb) == 0
                    && k / u64::from(*eb) < u64::from(*e)
                {
                    let (skip, regs) = ((k / u64::from(*eb)) as u32, if *eb == 8 { 2 * self.p } else { self.p });
                    let rest = e - skip;
                    return Ok(V::Arr(format!("(*({place}[{skip}..].as_mut_ptr() as *mut [[uint32x4_t; {regs}]; {rest}]))"), rest, *eb));
                }
                // A pointer and an offset: an address.
                if op == Op::Add
                    && m == M::PTR
                    && let Some(at) = self.address(&a, &b, cx)?
                {
                    return Ok(at);
                }
                let r = self.bin(op, m, &a, &b)?;
                // Each lane's pointer plus one offset, where the pointer's lanes' addresses are made (`addrs`): its
                // lanes' addresses, theirs plus it.
                if op == Op::Add
                    && m == M::PTR
                    && let (V::L(an, _), V::S(off, _), V::L(rn, _)) = (&a, &b, &r)
                    && let Some(base) = self.memo.iter().find(|e| e.0 == format!("addr {an}")).map(|e| e.1.clone())
                {
                    let t = self.tmp();
                    self.line(format!("let {t}: [usize; {w}] = core::array::from_fn(|j| {base}[j].wrapping_add(({off}) as u64 as usize));", w = self.w));
                    let d = self.ind;
                    self.memo.push((format!("addr {rn}"), t, d));
                }
                r
            }
            Kind::Un => {
                let (op, m) = (Op::of(p[0]), M(p[1]));
                let a = self.expr(kids[0], cx)?;
                match (op, a) {
                    (Op::LNot, V::S(s, am)) => V::S(format!("!({})", truth(&s, am)), M::B),
                    (Op::LNot, V::K(k)) => V::K(self.map(|r| format!("vmvnq_u32({k}[{r}])"))),
                    (Op::LNot, V::Cmp { op, first, y }) => V::Cmp { op: negated(op), first, y },
                    (Op::Not, V::S(s, _)) => V::S(format!("!({s})"), m),
                    (Op::Neg, V::S(s, _)) => V::S(format!("({s}).wrapping_neg()"), m),
                    // Of 64-bit lanes: each half's complement; a negation, 0 minus the value (its borrow between them).
                    (Op::Not, a) if wide(m) => {
                        let l = self.lanes(&a, m)?;
                        let t = self.tmp();
                        self.line(format!("let {t}: [uint32x4_t; {n}] = core::array::from_fn(|r| vmvnq_u32({l}[r]));", n = 2 * self.p));
                        V::L(t, m)
                    }
                    (Op::Neg, a) if wide(m) => self.bin64(Op::Sub, m, &V::S("0u64".into(), M::U64), &a)?,
                    (op, a) => {
                        let l = self.lanes(&a, m)?;
                        match op {
                            Op::Not => V::L(self.map(|r| format!("vmvnq_u32({l}[{r}])")), m),
                            Op::Neg if m == M::F32 => V::L(self.map(|r| format!("veorq_u32({l}[{r}], vdupq_n_u32(0x8000_0000))")), m),
                            Op::Neg => V::L(self.map(|r| format!("vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32({l}[{r}])))")), m),
                            Op::LNot => V::K(self.map(|r| format!("vceqzq_u32({l}[{r}])"))),
                            _ => return err(format!("a unary {op:?}")),
                        }
                    }
                }
            }
            Kind::Cast => {
                let (from, to) = (M(p[0]), M(p[1]));
                let a = self.expr(kids[0], cx)?;
                self.cast(a, from, to)?
            }
            Kind::Logic => {
                let and = p[0] != 0;
                let a = self.expr(kids[0], cx)?;
                if let V::S(x, xm) = &a {
                    // One value of every lane: C's short circuit as Rust's, the right side run only when it decides;
                    // of a right side of lanes (as the last pass found it), a mask, the left side's in every lane
                    // until the right side's decides.
                    let t = self.tmp();
                    let lanes = self.lane_cond(cx.ctx, n);
                    let x = truth(x, *xm);
                    // A right side of lanes that reads no memory (but variables) and calls nothing: evaluated whole,
                    // the left side's mask and its (no branch to skip a few operations).
                    let cheap = !self.reads_or_calls(kids[1]);
                    if lanes && cheap {
                        let b = self.expr(kids[1], cx)?;
                        let kb = self.mask(&b)?;
                        let f = if and { "vandq_u32" } else { "vorrq_u32" };
                        let k = self.map(|r| format!("{f}(vdupq_n_u32(if {x} {{ u32::MAX }} else {{ 0 }}), {kb}[{r}])"));
                        // Of one lane at most where the right side is (`b != 0 && lid == 0`).
                        if and && self.one_lane.contains(&kb) {
                            self.one_lane.insert(k.clone());
                        }
                        return Ok(V::K(k));
                    }
                    if lanes {
                        self.line(format!("let mut {t}: [uint32x4_t; {}] = [vdupq_n_u32(if {x} {{ u32::MAX }} else {{ 0 }}); {}];", self.p, self.p));
                        self.line(format!("if {}({x}) {{", if and { "" } else { "!" }));
                    } else {
                        self.line(format!("let mut {t}: bool = {x};"));
                        self.line(format!("if {}{t} {{", if and { "" } else { "!" }));
                    }
                    self.ind += 1;
                    let b = self.expr(kids[1], cx)?;
                    match b {
                        b if lanes => {
                            let k = self.mask(&b)?;
                            self.line(format!("{t} = {k};"));
                        }
                        V::S(y, ym) => self.line(format!("{t} = {};", truth(&y, ym))),
                        _ => {
                            self.learn_lane_cond(cx.ctx, n);
                        }
                    }
                    self.ind -= 1;
                    self.line("}");
                    return Ok(if lanes { V::K(t) } else { V::S(t, M::B) });
                }
                // Each lane's: a right side with no effect that reads only variables evaluated whole and combined;
                // one with an effect, or that reads memory or calls (a load the left side guards, `n > 0 && d[n - 1]`,
                // is out of its array in the lanes the left side decides), under its lanes (the next step).
                // Evaluated in the lanes that run whose left side does not decide (none, none evaluate it).
                if self.effects(kids[1]) || self.reads_or_calls(kids[1]) {
                    let ka = self.mask(&a)?;
                    let cur = cx.cur.clone();
                    let on = match (and, cx.full) {
                        (true, true) => ka.clone(),
                        (true, false) => self.map(|r| format!("vandq_u32({cur}[{r}], {ka}[{r}])")),
                        (false, true) => self.map(|r| format!("vmvnq_u32({ka}[{r}])")),
                        (false, false) => self.map(|r| format!("vbicq_u32({cur}[{r}], {ka}[{r}])")),
                    };
                    let t = self.tmp();
                    self.line(format!("let mut {t}: [uint32x4_t; {}] = {ka};", self.p));
                    self.line(format!("if {} {{", self.any(&on)));
                    self.ind += 1;
                    let inner = Cx { cur: on.clone(), divergent: true, left: false, full: false, looped: None, region: None, ..cx.clone() };
                    let b = self.expr(kids[1], &inner)?;
                    let kb = self.mask(&b)?;
                    // The lanes evaluated take the right side's truth; the others keep the left's.
                    self.line(format!("{t} = [{}];", (0..self.p).map(|r| format!("vbslq_u32({on}[{r}], {kb}[{r}], {t}[{r}])")).collect::<Vec<_>>().join(", ")));
                    self.ind -= 1;
                    self.line("}");
                    return Ok(V::K(t));
                }
                let b = self.expr(kids[1], cx)?;
                let (ka, kb) = (self.mask(&a)?, self.mask(&b)?);
                let f = if and { "vandq_u32" } else { "vorrq_u32" };
                let k = self.map(|r| format!("{f}({ka}[{r}], {kb}[{r}])"));
                // Of one lane at most where either side is (`lid == 0 && made > 0`).
                if and && (self.one_lane.contains(&ka) || self.one_lane.contains(&kb)) {
                    self.one_lane.insert(k.clone());
                }
                V::K(k)
            }
            Kind::Call => {
                let id = p[3];
                let Some(&b) = self.bodies.get(&id) else { return err(format!("a call of function {id}, which has no body")) };
                let np = self.v.w(b, 6) as usize;
                let mut vals = Vec::new();
                for &c in kids.iter().take(np) {
                    vals.push(self.expr(c, cx)?);
                }
                // A cold path's call, or a cold function's: each lane's call of its scalar version, in turn. A call of
                // a function written as a call, where lanes may be apart: the scalar version where few lanes run.
                // A function the libraries have: their function, called (its instance not written here).
                if let Some(r) = self.library_call(b, &vals, cx)? {
                    return Ok(r);
                }
                let cold = cx.cold || self.cold.get(self.v.w(b, 1) as usize).copied().unwrap_or(false);
                if (cold || (!cx.full && cx.divergent && self.joins(b))) && self.one_callable(id, &vals) {
                    return self.one_calls(id, vals, cx, (!cold).then_some(Self::FEW));
                }
                return self.call(id, vals, cx);
            }
            Kind::Builtin => return self.builtin(n, cx),
            Kind::Cond => return self.cond(n, cx),
            Kind::Comma => {
                self.expr(kids[0], cx)?;
                return self.expr(kids[1], cx);
            }
            // An initializer list's elements (`lower`'s `init`: a comma of the zero and this block), each an
            // expression of its own.
            Kind::Block => {
                for c in kids {
                    let e = if self.v.kind(c) == Kind::Expr { self.v.child(c, 0) } else { c };
                    self.expr(e, cx)?;
                }
                return Ok(V::None);
            }
            Kind::Global => V::S(format!("DATA.as_ptr().wrapping_add({})", p[0]), M::PTR),
            Kind::Shared => {
                // The group's threadgroup memory, the kernel's (`tg`), as a buffer.
                let Some(k) = self.shared else { return err("threadgroup memory of a kernel with none") };
                V::S(if p[0] == 0 { format!("arg{k}") } else { format!("arg{k}.wrapping_add({})", p[0]) }, M::PTR)
            }
            Kind::Copy => {
                // A structure copied whole into a variable that is only read after, from bytes no write of the
                // kernel reaches (a buffer's, or a call's result): the variable is those bytes, read where they lie
                // (its address each lane's where the source's is), nothing copied (decision 0353).
                let (dst, src) = (kids[0], kids[1]);
                // A thread's array: its elements, each from the other array's or from bytes (or to bytes).
                let arr = |e: &Self, a: usize| (e.v.kind(a) == Kind::Local && e.v.w(a, 2) == 0).then(|| e.arrays.get(&(cx.ctx, e.vid(a))).cloned()).flatten();
                let (ad, asrc) = (arr(self, dst), arr(self, src));
                if ad.is_some() || asrc.is_some() {
                    let (_, elems, bytes) = ad.clone().or(asrc.clone()).expect("an array");
                    if ad.as_ref().is_some_and(|a| (a.1, a.2) != (elems, bytes)) || asrc.as_ref().is_some_and(|a| (a.1, a.2) != (elems, bytes)) || elems * bytes != p[0] {
                        return err("a copy between arrays of other shapes");
                    }
                    let m = if bytes == 8 { M::U64 } else { M::U32 };
                    let (da, sa) = (if ad.is_some() { None } else { Some(self.expr(dst, cx)?) }, if asrc.is_some() { None } else { Some(self.expr(src, cx)?) });
                    for e in 0..elems {
                        let x = match (&asrc, &sa) {
                            (Some((name, ..)), _) => V::L(format!("{name}[{e}]"), m),
                            (None, Some(a)) => {
                                let at = self.at_byte(a.clone(), e * bytes)?;
                                self.load(m, &at, cx)?
                            }
                            _ => unreachable!(),
                        };
                        match (&ad, &da) {
                            (Some((name, ..)), _) => self.set_elem(&format!("{name}[{e}]"), m, &x, cx)?,
                            (None, Some(a)) => {
                                let at = self.at_byte(a.clone(), e * bytes)?;
                                self.store(m, &at, &x, cx)?;
                            }
                            _ => unreachable!(),
                        }
                    }
                    return Ok(V::None);
                }
                // A thread's structure's fields: copied each.
                let sd = self.struct_of(dst, cx);
                let ss = self.struct_of(src, cx);
                if sd.is_some() || ss.is_some() {
                    // The fields the copy's bytes hold: its first member's, where it is one (`it.x = text_in(..)`, a
                    // 24-byte text into the first bytes of a 32-byte item, wrote the item's flags from past the text).
                    let size = p[0];
                    let fields: Vec<(u32, M)> = sd.clone().or(ss.clone()).expect("a structure").into_iter().filter(|&(byte, _)| byte < size).collect();
                    if fields.iter().any(|&(byte, m)| byte + m.bytes() > size) {
                        return err("a copy of part of a structure's field");
                    }
                    let (da, sa) = (if sd.is_some() { None } else { Some(self.expr(dst, cx)?) }, if ss.is_some() { None } else { Some(self.expr(src, cx)?) });
                    for (byte, m) in fields {
                        let x = match (&ss, &sa) {
                            (Some(f), _) => match f.iter().find(|f| f.0 == byte && f.1 == m) {
                                Some(_) => self.field_value(src, byte, cx)?,
                                None => return err("a copy between structures of other fields"),
                            },
                            (None, Some(a)) => {
                                let at = self.at_byte(a.clone(), byte)?;
                                self.load(m, &at, cx)?
                            }
                            _ => unreachable!(),
                        };
                        match &da {
                            None => {
                                let var = self.vars.get(&(cx.ctx, field_key(self.vid(dst), byte))).cloned().expect("a field");
                                self.assign(&var, x, cx)?;
                            }
                            Some(a) => {
                                let at = self.at_byte(a.clone(), byte)?;
                                self.store(m, &at, &x, cx)?;
                            }
                        }
                    }
                    return Ok(V::None);
                }
                // Only a copy of the whole of it: a first member's leaves the rest of its bytes its own.
                let id = self.vid(dst);
                let f = if cx.kernel { 0 } else { self.bodies[&cx.body] };
                let whole = !(f..f + self.v.size(f)).any(|i| self.v.kind(i) == Kind::Local && self.vid(i) == id && self.v.w(i, 2) >= p[0]);
                if self.v.kind(dst) == Kind::Local && self.v.w(dst, 2) == 0 && whole && self.only_read(dst, n) {
                    let a = self.expr(src, cx)?;
                    let k = match &a {
                        V::S(s, _) => root_of(s),
                        V::At { base, .. } => root_of(base),
                        _ => None,
                    };
                    // A call's result: its bytes the call's own, which nothing writes after.
                    if k.is_some_and(|k| self.unwritten(k)) || self.v.kind(src) == Kind::Call {
                        let id = self.vid(dst);
                        // In a function with phases: one value's bytes into its row in the state, read there in
                        // every phase.
                        let a = match (self.state_aliases.get(&(cx.ctx, id)).cloned(), &a) {
                            (Some(row), V::S(s, m)) if self.v.kind(src) == Kind::Call => {
                                let s = if *m == M::PTR { s.clone() } else { format!("({s} as usize as *const u8)") };
                                let at = format!("({row}.as_mut_ptr() as *const u8)");
                                self.line(format!("core::ptr::copy({s}, {at} as *mut u8, {});", p[0]));
                                V::S(at, M::PTR)
                            }
                            (Some(_), x) if self.v.kind(src) == Kind::Call => {
                                return err(format!("a structure of each lane's call result in a function with phases: {x:?}"));
                            }
                            // A buffer's bytes: read where they lie in every phase.
                            _ => a,
                        };
                        self.aliases.insert((cx.ctx, id));
                        self.vars.insert((cx.ctx, id), Var { name: format!("x{id}"), m: M::PTR, lanes: false, iota: false, fixed: Some(a.clone()) });
                        return Ok(a);
                    }
                }
                // A structure copied whole that `fields` left to be read where it lies, which it cannot be here: its
                // fields, from the next pass.
                if self.v.kind(dst) == Kind::Local && self.v.w(dst, 2) == 0 && self.unaliased.insert((cx.ctx, self.vid(dst))) {
                    self.again = true;
                    return Ok(V::None);
                }
                // Bytes to bytes: each running lane's (one copy where both addresses are one value's).
                let (d, s) = (self.expr(dst, cx)?, self.expr(src, cx)?);
                let k = match &d {
                    V::S(s, _) => root_of(s),
                    V::At { base, .. } => root_of(base),
                    _ => None,
                };
                if self.v.kind(dst) != Kind::Local {
                    self.writes.push((k, false));
                }
                let bytes = p[0];
                let ptr = |x: V| match x {
                    V::S(a, M::PTR) => Ok(V::S(a, M::PTR)),
                    V::S(a, _) => Ok(V::S(format!("({a} as usize as *const u8)"), M::PTR)),
                    x => Ok(x),
                };
                let (d, s) = (ptr(d)?, ptr(s)?);
                if let (V::S(da, _), V::S(sa, _)) = (&d, &s) {
                    let guard = if cx.full { "true".to_string() } else { self.any(&cx.cur.clone()) };
                    self.line(format!("if {guard} {{ core::ptr::copy({sa}, {da} as *mut u8, {bytes}); }}"));
                    return Ok(d);
                }
                // A thread's array (its registers) from bytes, or to them: each element's word, of each lane.
                if let V::Arr(place, e, b) = &d
                    && bytes.is_multiple_of(*b)
                    && bytes / b <= *e
                    && !matches!(s, V::Ref(..) | V::Arr(..))
                {
                    let m = if *b == 8 { M::U64 } else { M::U32 };
                    for i in 0..bytes / b {
                        let a = self.at_byte(s.clone(), i * b)?;
                        let x = self.load(m, &a, cx)?;
                        self.set_elem(&format!("{place}[{i}]"), m, &x, cx)?;
                    }
                    return Ok(d);
                }
                if let V::Arr(place, e, b) = &s
                    && bytes.is_multiple_of(*b)
                    && bytes / b <= *e
                    && !matches!(d, V::Ref(..) | V::Arr(..))
                {
                    let m = if *b == 8 { M::U64 } else { M::U32 };
                    for i in 0..bytes / b {
                        let a = self.at_byte(d.clone(), i * b)?;
                        self.store(m, &a, &V::L(format!("{place}[{i}]"), m), cx)?;
                    }
                    return Ok(d);
                }
                let w = self.w;
                let (V::S(dj, djm), V::S(sj, sjm)) = (self.lane_of(&d)?, self.lane_of(&s)?) else { return err("a copy's addresses at a lane") };
                let addr = |a: String, m: M| if m == M::PTR { a } else { format!("({a} as usize as *const u8)") };
                let (dj, sj) = (addr(dj, djm), addr(sj, sjm));
                let guard = if cx.full {
                    String::new()
                } else {
                    let k = self.mask(&V::K(cx.cur.clone()))?;
                    let km = self.tmp();
                    self.line(format!("let {km} = core::mem::transmute::<[uint32x4_t; {}], [u32; {w}]>({k});", self.p));
                    format!("if {km}[j] != 0 ")
                };
                self.line(format!("for j in 0..{w} {{ {guard}{{ core::ptr::copy({sj}, {dj} as *mut u8, {bytes}); }} }}"));
                return Ok(d);
            }
            Kind::Zero => return self.zero(kids[0], p[1], cx),
            k => return err(format!("a {k:?} value")),
        })
    }

    /// Address `a` plus `inner` bytes: `offset_addr`'s, and an address of each lane's own (a structure each lane
    /// passed at its own address) plus the bytes in each lane.
    fn at_byte(&mut self, a: V, inner: u32) -> R<V> {
        match a {
            V::L(x, M::PTR) if inner > 0 => match self.bin64(Op::Add, M::U64, &V::L(x, M::U64), &V::S(literal(M::U64, u64::from(inner))?, M::U64))? {
                V::L(t, _) => Ok(V::L(t, M::PTR)),
                y => err(format!("byte {inner} of a structure at each lane's address, as {y:?}")),
            },
            a => offset_addr(a, inner),
        }
    }

    /// `bytes` zero bytes at node `dst`'s address (an initializer list's start, `{0}`): a thread's structure's fields
    /// and array's elements in those bytes each 0, a thread's scalar 0, else the bytes at each running lane's address.
    fn zero(&mut self, dst: usize, bytes: u32, cx: &Cx) -> R<V> {
        if self.v.kind(dst) == Kind::Local {
            let (id, inner) = (self.vid(dst), self.v.w(dst, 2));
            let within = |b: u32| b >= inner && b < inner + bytes;
            if let Some(fields) = self.structs.get(&(cx.ctx, id)).cloned() {
                for (byte, m) in fields.into_iter().filter(|f| within(f.0)) {
                    let Some(var) = self.vars.get(&(cx.ctx, field_key(id, byte))).cloned() else { return err("a structure's field undeclared") };
                    self.assign(&var, V::S(literal(m, 0)?, m), cx)?;
                }
                return Ok(V::None);
            }
            if let Some((name, elems, eb)) = self.arrays.get(&(cx.ctx, id)).cloned() {
                let m = if eb == 8 { M::U64 } else { M::U32 };
                for e in (0..elems).filter(|&e| within(e * eb)) {
                    self.set_elem(&format!("{name}[{e}]"), m, &V::S(literal(m, 0)?, m), cx)?;
                }
                return Ok(V::None);
            }
            if inner == 0 && !self.mems.contains_key(&(cx.ctx, id)) && let Some(var) = self.var_of(dst, cx) {
                let m = var.m;
                self.assign(&var, V::S(literal(m, 0)?, m), cx)?;
                return Ok(V::None);
            }
        }
        // Bytes: each running lane's (one write where every lane's address is one value).
        let d = self.expr(dst, cx)?;
        if self.v.kind(dst) != Kind::Local {
            let k = match &d {
                V::S(s, _) => root_of(s),
                V::At { base, .. } => root_of(base),
                _ => None,
            };
            self.writes.push((k, false));
        }
        let d = match d {
            V::S(a, M::PTR) => V::S(a, M::PTR),
            V::S(a, _) => V::S(format!("({a} as usize as *const u8)"), M::PTR),
            x => x,
        };
        if let V::S(da, _) = &d {
            let guard = if cx.full { "true".to_string() } else { self.any(&cx.cur.clone()) };
            self.line(format!("if {guard} {{ core::ptr::write_bytes({da} as *mut u8, 0, {bytes}); }}"));
            return Ok(V::None);
        }
        let w = self.w;
        let V::S(dj, djm) = self.lane_of(&d)? else { return err("a zeroed address at a lane") };
        let dj = if djm == M::PTR { dj } else { format!("({dj} as usize as *const u8)") };
        let guard = if cx.full {
            String::new()
        } else {
            let k = self.mask(&V::K(cx.cur.clone()))?;
            let km = self.tmp();
            self.line(format!("let {km} = core::mem::transmute::<[uint32x4_t; {}], [u32; {w}]>({k});", self.p));
            format!("if {km}[j] != 0 ")
        };
        self.line(format!("for j in 0..{w} {{ {guard}{{ core::ptr::write_bytes({dj} as *mut u8, 0, {bytes}); }} }}"));
        Ok(V::None)
    }

    /// Whether variable node `dst`'s variable (its every node of the same number and instance) is, but by copy `copy`
    /// into it, only read: each other node of it is the address (plus offsets) of a load, or a copy's source.
    fn only_read(&self, dst: usize, copy: usize) -> bool {
        let var = self.v.w(dst, 3);
        (0..self.v.len()).filter(|&i| i != dst && self.v.kind(i) == Kind::Local && self.v.w(i, 3) == var).all(|i| {
            let mut top = i;
            let mut q = self.parent(top);
            while let Some(p) = q
                && matches!(self.v.kind(p), Kind::Bin | Kind::Cast)
            {
                top = p;
                q = self.parent(p);
            }
            match q {
                Some(p) if self.v.kind(p) == Kind::Load => self.v.child(p, 0) == top,
                Some(p) if self.v.kind(p) == Kind::Copy => p != copy && self.v.child(p, 1) == top,
                // An argument: an aggregate is passed as its address (a write through it is the source buffer's, which
                // the pass finds); a pointer to it, where the callee writes none of its bytes. A callee that writes
                // through it writes the variable's own bytes, each lane's: never an alias's (one value's, or a buffer's).
                Some(p) if self.v.kind(p) == Kind::Call => self.agg_arg(p, top) || !self.writes_arg(p, top, 0),
                _ => false,
            }
        })
    }

    /// Whether the last pass wrote no byte of the kernel's buffer `k` (and no write of a buffer it did not know).
    /// Whether address `a` (its text) is in the thread's own memory: a structure in memory (`mems`, its rows or its
    /// one copy) or a phased function's state row (`state_aliases`), never a buffer.
    fn own_memory(&self, a: &str) -> bool {
        let name: String = a.trim_start_matches('(').chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
        !name.is_empty()
            && a.trim_start_matches('(')[name.len()..].starts_with(".as_mut_ptr()")
            && (self.mems.values().any(|(n, _)| *n == name) || self.state_aliases.values().any(|n| *n == name))
    }

    fn unwritten(&self, k: u32) -> bool {
        self.written.as_ref().is_some_and(|w| !w.contains(&k))
    }

    /// The lanes at which the vector side of a rare call costs more than its one-value instance once a lane.
    const FEW: u32 = 2;

    /// An operation `what` of each lane's 64 bits, written: a warning, at the statement's site and of the function
    /// whose instance is being written (`wide_ops`).
    fn wide_op(&mut self, what: String) {
        let f = match self.cur.and_then(|id| self.bodies.get(&id)) {
            Some(&b) => self.names.get(self.v.w(b, 1) as usize).cloned().unwrap_or_default(),
            None => "the kernel".into(),
        };
        let site = self.site.and_then(|s| self.sites.get(s as usize)).cloned().unwrap_or_default();
        self.wide_ops.insert((f, site, what));
    }

    /// Whether a call of function `id` at `vals` may run its instance of one value once a lane (`one_calls`): a
    /// function that reads no lane's id, SIMD group, barrier or atomic (`lane_free`), of a value of 32 bits or fewer,
    /// 64 or none, its arguments no thread variable's address.
    fn one_callable(&self, id: u32, vals: &[V]) -> bool {
        self.bodies.get(&id).is_some_and(|&b| {
            let r = M(self.v.w(b, 4));
            r == M::VOID || (!r.is_agg() && !r.float() && (r.bytes() == 4 || wide(r) || r == M::B))
        }) && !vals.iter().any(|x| matches!(x, V::Ref(..) | V::Arr(..)))
            && self.lane_free(id, &mut Vec::new())
    }

    /// A call of function `id` at `vals` in the lanes of `cx`, each running lane's call of its instance of one value
    /// in turn (its scalar version, a loop over the lanes): always (`few` none: a cold path's, a cold function's), or
    /// where at most `few` lanes run, the lanes' instance otherwise.
    fn one_calls(&mut self, id: u32, vals: Vec<V>, cx: &Cx, few: Option<u32>) -> R<V> {
        let b = self.bodies[&id];
        let m = M(self.v.w(b, 4));
        let (w, p) = (self.w, self.p);
        let void = m == M::VOID;
        let n = if wide(m) { 2 * p } else { p };
        let (t, bits) = (self.tmp(), self.tmp());
        if !void {
            self.line(format!("let {t}: [uint32x4_t; {n}];"));
        }
        self.line(format!("let {bits} = bits(&{});", cx.cur));
        if let Some(few) = few {
            self.line(format!("if {bits}.count_ones() <= {few} {{"));
            self.ind += 1;
        }
        let mut one = Vec::new();
        for x in &vals {
            one.push(self.lane_of(x)?);
        }
        let (ra, left) = (self.tmp(), self.tmp());
        if !void {
            self.line(format!("let mut {ra} = [0u32; {}];", n * self.l));
        }
        self.line(format!("let mut {left} = {bits};"));
        self.line(format!("while {left} != 0 {{"));
        self.ind += 1;
        self.line(format!("let j = {left}.trailing_zeros() as usize;"));
        self.line(format!("{left} &= {left} - 1;"));
        let r = self.call(id, one, &Cx { full: true, cold: false, ..cx.clone() })?;
        if !void {
            // Its value: one, or (an instance whose result is each lane's) its first lane's, every lane's the same.
            let (lo, hi) = match &r {
                V::S(s, sm) if m == M::B => (format!("if {} {{ u32::MAX }} else {{ 0 }}", truth(s, *sm)), None),
                V::S(s, sm) if wide(m) => {
                    let v = self.tmp();
                    self.line(format!("let {v}: u64 = {};", conv(s, *sm, M::U64)));
                    (format!("{v} as u32"), Some(format!("({v} >> 32) as u32")))
                }
                V::S(s, sm) => (conv(s, *sm, M::U32), None),
                V::K(k) => (format!("vgetq_lane_u32::<0>({k}[0])"), None),
                V::L(l, _) if wide(m) => (format!("vgetq_lane_u32::<0>({l}[0])"), Some(format!("vgetq_lane_u32::<0>({l}[{p}])"))),
                V::L(l, _) => (format!("vgetq_lane_u32::<0>({l}[0])"), None),
                x => return err(format!("a lane's call's value {x:?}")),
            };
            self.line(format!("{ra}[j] = {lo};"));
            if let Some(hi) = hi {
                self.line(format!("{ra}[{w} + j] = {hi};"));
            }
        }
        self.ind -= 1;
        self.line("}");
        if !void {
            self.line(format!("{t} = core::mem::transmute::<[u32; {}], [uint32x4_t; {n}]>({ra});", n * self.l));
        }
        if few.is_some() {
            self.ind -= 1;
            self.line("} else {");
            self.ind += 1;
            let r = self.call(id, vals, cx)?;
            if !void {
                let l = if m == M::B { self.mask(&r)? } else { self.lanes(&r, m)? };
                self.line(format!("{t} = {l};"));
            }
            self.ind -= 1;
            self.line("}");
        }
        Ok(if void { V::None } else if m == M::B { V::K(t) } else { V::L(t, m) })
    }

    /// An arm of a `?:` of each lane's condition (`cx` its lanes), node `arm`. A call of a function that reads no
    /// lane's id or SIMD group (`lane_free`): where few of the chunk's lanes take it (`FEW`, as the program finds
    /// them), its instance of one value, once a lane at its arguments (a rare case: a side list's search the
    /// chunk's other lanes do not take), else the lanes' instance.
    fn arm(&mut self, arm: usize, cx: &Cx) -> R<V> {
        let id = self.v.w(arm, 3);
        let eligible = self.v.kind(arm) == Kind::Call
            && self.bodies.get(&id).is_some_and(|&b| {
                let r = M(self.v.w(b, 4));
                r != M::VOID && !r.is_agg() && !r.float() && (r.bytes() == 4 || wide(r) || r == M::B)
            })
            && self.lane_free(id, &mut Vec::new());
        if !eligible {
            return self.expr(arm, cx);
        }
        let b = self.bodies[&id];
        let np = self.v.w(b, 6) as usize;
        let kids: Vec<usize> = self.v.children(arm).collect();
        let mut vals = Vec::new();
        for &c in kids.iter().take(np) {
            vals.push(self.expr(c, cx)?);
        }
        // A thread variable's address (its registers, by `&mut`) is no lane's own: every lane's call at once.
        if vals.iter().any(|x| matches!(x, V::Ref(..) | V::Arr(..))) {
            return self.call(id, vals, cx);
        }
        self.one_calls(id, vals, cx, Some(Self::FEW))
    }

    /// Whether function `id` (and every function it calls) reads no lane's id, no SIMD group's lanes, meets no
    /// barrier and makes no atomic read-modify-write: a lane's call of its instance of one value is that lane's answer
    /// and its effects. (That instance is every lane's at those values: its atomic is once a lane, so a lane's call of
    /// `runs_claim` claimed 32 times its rows.)
    fn lane_free(&self, id: u32, seen: &mut Vec<u32>) -> bool {
        if seen.contains(&id) {
            return true;
        }
        seen.push(id);
        let Some(&b) = self.bodies.get(&id) else { return false };
        if self.phases(id).is_some() {
            return false;
        }
        (b..b + self.v.size(b)).all(|i| match self.v.kind(i) {
            Kind::Builtin => !matches!(
                Builtin::of(self.v.w(i, 0)),
                Builtin::LocalId
                    | Builtin::GlobalId
                    | Builtin::SubGroupLocalId
                    | Builtin::Barrier
                    | Builtin::Yield
                    | Builtin::SubGroupBarrier
                    | Builtin::SubGroupBallot
                    | Builtin::SubGroupShuffle
                    | Builtin::SubGroupShuffleUp
                    | Builtin::SubGroupShuffleDown
                    | Builtin::SubGroupShuffleXor
                    | Builtin::SubGroupReduceAdd
                    | Builtin::SubGroupReduceMin
                    | Builtin::SubGroupReduceMax
                    | Builtin::AtomicAdd
                    | Builtin::AtomicSub
                    | Builtin::AtomicAnd
                    | Builtin::AtomicOr
                    | Builtin::AtomicXor
                    | Builtin::AtomicXchg
                    | Builtin::AtomicMin
                    | Builtin::AtomicMax
                    | Builtin::AtomicCmpxchg
                    | Builtin::AtomicInc
                    | Builtin::AtomicDec
                    | Builtin::LocalAtomicAdd
                    | Builtin::LocalAtomicSub
                    | Builtin::LocalAtomicInc
                    | Builtin::LocalAtomicDec
            ),
            Kind::Call => self.lane_free(self.v.w(i, 3), seen),
            _ => true,
        })
    }

    /// Value `x` (of each lane) at lane `j` (a `usize` the code names `j`): one value, of lanes read from an array
    /// bound here (before the loop over the lanes).
    #[track_caller]
    fn lane_of(&mut self, x: &V) -> R<V> {
        let w = self.w;
        Ok(match x {
            V::S(..) | V::None => x.clone(),
            V::Ref(..) | V::Arr(..) => return err(format!("a thread variable's address at one lane, {x:?} (rs.rs:{})", std::panic::Location::caller().line())),
            V::Iota(f, _) => V::S(format!("({f}).wrapping_add(j as u32)"), M::U32),
            V::Lin(f, s) => V::S(format!("({f}).wrapping_add(({s}).wrapping_mul(j as u32))"), M::U32),
            V::At { base, idx, scale } => {
                let i = self.lane_of(idx)?;
                let V::S(i, im) = i else { return err("a lane's index") };
                let off = format!("(({}) as usize).wrapping_mul({scale})", conv(&i, im, M::U32));
                if base.is_empty() { V::S(format!("({off} as u64)"), M::U64) } else { V::S(format!("({base} as *const u8).wrapping_add({off})"), M::PTR) }
            }
            V::K(..) | V::Cmp { .. } => {
                let k = self.mask(x)?;
                let a = self.tmp();
                self.line(format!("let {a} = core::mem::transmute::<[uint32x4_t; {}], [u32; {w}]>({k});", self.p));
                V::S(format!("({a}[j] != 0)"), M::B)
            }
            V::L(l, m) if wide(*m) => {
                let a = self.tmp();
                self.line(format!("let {a} = core::mem::transmute::<[uint32x4_t; {}], [u32; {}]>({l});", 2 * self.p, 2 * w));
                let x = format!("(({a}[{w} + j] as u64) << 32 | {a}[j] as u64)");
                // A pointer's halves: its address.
                V::S(if *m == M::PTR { format!("({x} as usize as *const u8)") } else if *m == M::U64 { x } else { format!("({x} as {})", scalar(*m)?) }, *m)
            }
            V::Z(l) => {
                let a = self.tmp();
                self.line(format!("let {a} = core::mem::transmute::<[uint32x4_t; {}], [u32; {w}]>({l});", self.p));
                V::S(format!("({a}[j] as u64)"), M::U64)
            }
            V::L(l, m) => {
                let a = self.tmp();
                self.line(format!("let {a} = core::mem::transmute::<[uint32x4_t; {}], [u32; {w}]>({l});", self.p));
                if m.float() { V::S(format!("f32::from_bits({a}[j])"), M::F32) } else if m.signed() { V::S(format!("({a}[j] as i32)"), M::I32) } else { V::S(format!("{a}[j]"), M::U32) }
            }
        })
    }

    /// A call of function `id` with its arguments' values `vals`: the instance of their shapes, its result.
    /// A call (`b` its callee's body) of a function the libraries' Rust has (`lib_rs`), as the library's function: its
    /// arguments as their values (`rerail_ukl_lanes::V`): one value's held once, each lane's from its registers; the
    /// lanes that run it; its result's registers from its lanes, or its one value. None: not the libraries', or an
    /// argument they do not take (a variable's place, an aggregate), or a function with phases.
    fn library_call(&mut self, b: usize, vals: &[V], cx: &Cx) -> R<Option<V>> {
        let Some(e) = self.lib.get(self.v.w(b, 1) as usize).cloned().flatten() else { return Ok(None) };
        let ret = M(self.v.w(b, 4));
        if ret.is_agg() || self.phases(self.v.w(b, 0)).is_some() {
            return Ok(None);
        }
        let (n, p) = (self.w, self.p);
        let ul = "::rerail_ukl_lanes";
        let mut args = vec![if cx.full { format!("{ul}::every::<{n}>()") } else { format!("{ul}::of_mask::<{n}>(core::mem::transmute::<[uint32x4_t; {p}], [u32; {n}]>({}))", cx.cur) }];
        let mut lanes: u64 = 0;
        for (j, a) in vals.iter().enumerate() {
            let pm = M(self.v.w(b, 8 + 2 * j));
            if pm.is_agg() || matches!(a, V::Ref(..) | V::Arr(..) | V::None) {
                return Ok(None);
            }
            let (x, l) = self.lib_arg(a, pm)?;
            lanes |= (l as u64) << j;
            args.push(x);
        }
        let call = format!("{}::{}", e.module, e.callee.call(&args, &n.to_string()));
        // Where every lane runs, a parameter of each lane's own element its body reads first: every lane's is valid
        // from here (`Em::valid`), as a call of rs's own instance makes it.
        if cx.full {
            for (j, a) in vals.iter().enumerate() {
                if let Sh::At(_, Ix::Gid, Some(r)) = Sh::of(a)
                    && !self.is_valid(r)
                    && self.first_access(b, j)
                {
                    let d = self.ind;
                    self.valid.push((r, d));
                }
            }
        }
        // Its result each lane's where the library's is of a parameter given each lane's (or of the lanes).
        let each = e.ret & crate::lib_rs::LANES != 0 || e.ret & lanes != 0;
        Ok(Some(self.lib_result(&call, ret, each)))
    }

    /// A library function's argument of type `pm` (`rerail_ukl_lanes`'s), and whether it is each lane's.
    fn lib_arg(&mut self, a: &V, pm: M) -> R<(String, bool)> {
        let (n, p) = (self.w, self.p);
        let ul = "::rerail_ukl_lanes";
        let t = match pm {
            M::B => None,
            M::PTR => Some("usize"),
            m => Some(scalar(m)?),
        };
        let mut each = false;
        let x = match (a, t) {
            (V::S(x, am), None) => format!("{ul}::C::<{ul}::U, {n}>({})", truth(x, *am)),
            (V::S(x, am), Some(t)) if pm == M::PTR => format!("{ul}::V::<{t}, {ul}::U, {n}>(({}) as usize)", conv(x, *am, pm)),
            (V::S(x, am), Some(t)) => format!("{ul}::V::<{t}, {ul}::U, {n}>({})", conv(x, *am, pm)),
            (a, None) => {
                each = true;
                let k = self.mask(a)?;
                format!("{ul}::of_mask::<{n}>(core::mem::transmute::<[uint32x4_t; {p}], [u32; {n}]>({k}))")
            }
            // What rs knows of an argument's lanes, as the library's shapes of known lanes: consecutive lanes
            // (`Seq`: the thread's id, `Iota`), a stride (`Lin`), each lane's address of an index (`At`, its
            // index's shape and scale; `OWN` where it is each thread's own element and every lane's is valid).
            (V::Iota(f, _), Some(t)) if pm.bytes() == 4 && !pm.float() => {
                each = true;
                format!("{ul}::seq::<{t}, {n}>(({f}) as {t})")
            }
            (V::Lin(f, st), Some(t)) if pm.bytes() == 4 && !pm.float() => {
                each = true;
                format!("{ul}::lin::<{t}, {n}>(({f}) as {t}, ({st}) as {t})")
            }
            (V::At { base, idx, scale }, Some(_)) if pm == M::PTR && !base.is_empty() => {
                each = true;
                let own = matches!(Sh::of(a), Sh::At(_, Ix::Gid, Some(r)) if self.is_valid(r));
                let (shape, ix) = match &**idx {
                    V::Iota(f, _) => ("Seq", format!("{ul}::seq::<u32, {n}>(({f}) as u32)")),
                    V::Lin(f, st) => ("Lin", format!("{ul}::lin::<u32, {n}>(({f}) as u32, ({st}) as u32)")),
                    i => {
                        let l = self.lanes(i, M::U32)?;
                        ("L", format!("{ul}::of32::<u32, {n}>(core::mem::transmute::<[uint32x4_t; {p}], [u32; {n}]>({l}))"))
                    }
                };
                format!("{ul}::addr::<{ul}::{shape}, {scale}, {own}, {n}>(({base}) as usize, {ix})")
            }
            (a, Some(t)) => {
                each = true;
                let l = self.lanes(a, pm)?;
                if wide(pm) {
                    format!("{ul}::of64::<{t}, {n}>(core::mem::transmute::<[uint32x4_t; {}], [[u32; {n}]; 2]>({l}))", 2 * p)
                } else {
                    format!("{ul}::of32::<{t}, {n}>(core::mem::transmute::<[uint32x4_t; {p}], [u32; {n}]>({l}))")
                }
            }
        };
        Ok((x, each))
    }

    /// The value of a library function's call `call`, of type `ret`, each lane's where `each`.
    fn lib_result(&mut self, call: &str, ret: M, each: bool) -> V {
        let (n, p) = (self.w, self.p);
        let ul = "::rerail_ukl_lanes";
        let t = self.tmp();
        match ret {
            M::VOID => {
                self.line(format!("{call};"));
                V::None
            }
            M::B if each => {
                self.line(format!("let {t} = core::mem::transmute::<[u32; {n}], [uint32x4_t; {p}]>({ul}::mask_words({call}));"));
                V::K(t)
            }
            m if each && wide(m) => {
                self.line(format!("let {t} = core::mem::transmute::<[[u32; {n}]; 2], [uint32x4_t; {}]>({ul}::words64({call}));", 2 * p));
                V::L(t, m)
            }
            m if each => {
                self.line(format!("let {t} = core::mem::transmute::<[u32; {n}], [uint32x4_t; {p}]>({ul}::words32({call}));"));
                V::L(t, m)
            }
            M::PTR => {
                self.line(format!("let {t} = {call}.0 as *const u8;"));
                V::S(t, M::PTR)
            }
            m => {
                self.line(format!("let {t} = {call}.0;"));
                V::S(t, m)
            }
        }
    }

    fn call(&mut self, id: u32, vals: Vec<V>, cx: &Cx) -> R<V> {
        let Some(&b) = self.bodies.get(&id) else { return err(format!("a call of function {id}, which has no body")) };
        let vals = vals.into_iter().map(|v| self.named_arg(v)).collect::<R<Vec<V>>>()?;
        let ret = M(self.v.w(b, 4));
        let mut args = vec!["l".to_string(), "lid0".to_string()];
        // A function with barriers: the kernel's phase of it, and the chunk's state.
        let phased = self.phases(id).is_some();
        // From a function with phases, its statement's phase of the callee's (`Part::Sub`); else the kernel's.
        let sub = if phased { self.sub.take() } else { None };
        if phased && !cx.kernel && sub.is_none() {
            return err(format!("a barrier in function {id}, called where its caller's phases do not part it (in a branch or a loop)"));
        }
        // The instance of its arguments' shapes (an aggregate's, its address: one, or each lane's, `Sh::At`, or each
        // lane's own, `Sh::L`).
        let mut shapes: Vec<Sh> = vals
            .iter()
            .enumerate()
            .map(|(k, a)| match a {
                V::L(_, am) if M(self.v.w(b, 8 + 2 * k)).is_agg() && wide(*am) => Sh::L,
                // The kernel's structure argument: by its name, as a buffer is (`Sh::Arg`); another one value.
                a if M(self.v.w(b, 8 + 2 * k)).is_agg() && !matches!(a, V::At { .. }) => match Sh::of(a) {
                    Sh::Arg(r) => Sh::Arg(r),
                    _ => Sh::S,
                },
                a => Sh::of(a),
            })
            .collect();
        // One parameter of each buffer by its name; another of it as any pointer.
        for k in 1..shapes.len() {
            if shapes[k].root().is_some() && shapes[..k].iter().any(|s| s.root() == shapes[k].root()) {
                shapes[k] = shapes[k].rootless();
            }
        }
        // A function written once for its calls (`joins`): a value's parameter each lane's where its calls' shapes of
        // it differ, and the instance of a mask where some call's lanes do not all run.
        let mut full = cx.full;
        if self.joins(b) {
            let agg: Vec<bool> = (0..shapes.len()).map(|k| M(self.v.w(b, 8 + 2 * k)).is_agg()).collect();
            // Calls of one value each (`one_valued`) share one instance, and the others another.
            let key = (id, one_valued(&shapes));
            let (mut js, mut jf) = self.joined.get(&key).map(|j| (j.0.clone(), j.1)).unwrap_or_else(|| (shapes.clone(), full));
            if js.len() == shapes.len() {
                let before = (js.clone(), jf);
                for k in 0..js.len() {
                    if let Some(j) = join_shapes(js[k], shapes[k], agg[k], self.sharing) {
                        js[k] = j;
                    }
                }
                jf &= full;
                if (js.clone(), jf) != before || !self.joined.contains_key(&key) {
                    if self.joined.contains_key(&key) {
                        self.again = true;
                    }
                    self.joined.insert(key, (js.clone(), jf, agg.clone()));
                }
                for k in 0..js.len() {
                    if join_shapes(js[k], shapes[k], agg[k], self.sharing) == Some(js[k]) {
                        shapes[k] = js[k];
                    }
                }
                full = jf;
            }
        }
        // Where all lanes run, the instance of all lanes (no mask); else the mask's (all on where they all run here).
        if !full {
            args.push(if cx.full { self.ones() } else { cx.cur.clone() });
        }
        let valid: Vec<u32> = {
            let mut v: Vec<u32> = shapes.iter().filter_map(|s| s.root()).filter(|&k| self.is_valid(k)).collect();
            v.sort();
            v
        };
        // A parameter of consecutive lanes that would take a chunk crossing no `2^K` (`Em::wants`): lanes
        // known so are passed so (`Sh::Run`); a parameter's that are not, its own callers are asked to test;
        // others this call tests, and calls the instance that knows where they pass (one test of a chunk).
        // A function of no cross-lane operation whose instance spills at 32 lanes: its instance at `NARROW`, a chunk at a time.
        let narrow = self.w == 32 && self.narrow.contains(&id) && !phased && !ret.is_agg() && self.narrowable(b, &vals, &shapes);
        let w = if narrow { NARROW } else { self.w };
        let mut test = None;
        for k in 0..if narrow { 0 } else { shapes.len() } {
            let (Sh::Iota, Some(&want), V::Iota(f, _)) = (shapes[k], self.wants.get(&(id, k)), &vals[k]) else { continue };
            if let Some(&b) = self.runs.get(f) {
                if b <= want {
                    shapes[k] = Sh::Run(b);
                }
            } else if let Some(&p) = self.iota_params.get(f) {
                self.want(p, want);
            } else if test.is_none() {
                test = Some((k, f.clone(), want));
            }
        }
        let run = test.as_ref().map(|(k, f, want)| {
            let mut s = shapes.clone();
            s[*k] = Sh::Run(*want);
            let ctx = self.inst(id, &s, full, &valid, w);
            self.seen.insert((id, s.clone(), full, valid.clone(), w));
            (s, ctx, f.clone(), *want)
        });
        self.seen.insert((id, shapes.clone(), full, valid.clone(), w));
        let ctx = self.inst(id, &shapes, full, &valid, w);
        // Both instances' results of one shape: each lane's, if either's is.
        if let Some((_, rc, ..)) = &run
            && self.rets.get(rc).copied().unwrap_or(false) != self.rets.get(&ctx).copied().unwrap_or(false)
        {
            self.rets.insert(*rc, true);
            self.rets.insert(ctx, true);
            self.again = true;
        }
        if let Some((_, rc, ..)) = &run
            && self.risky_insts.contains(rc)
        {
            self.risky = true;
        }
        if self.risky_insts.contains(&ctx) {
            self.risky = true;
        }
        // Its first statement's access, through a parameter of every lane's own element, where all lanes run.
        let first: Vec<u32> = (0..shapes.len()).filter(|&k| matches!(shapes[k], Sh::At(_, Ix::Gid, Some(_))) && self.first_access(b, k)).filter_map(|k| shapes[k].root()).collect();
        if narrow {
            let r = self.narrow_call(id, b, vals, &shapes, full, &valid, ret, ctx, cx)?;
            if cx.full {
                for k in first {
                    if !self.is_valid(k) {
                        let d = self.ind;
                        self.valid.push((k, d));
                    }
                }
            }
            return Ok(r);
        }
        for (k, a) in vals.into_iter().enumerate() {
            let pm = M(self.v.w(b, 8 + 2 * k));
            match (shapes[k], a) {
                // An aggregate at its address: one lane's of a wide value, an integer's.
                (_, V::S(s, sm)) if pm.is_agg() => args.push(conv(&s, sm, M::PTR)),
                (Sh::L, V::L(s, am)) if pm.is_agg() && wide(am) => args.push(s),
                (sh, a) if pm.is_agg() && !matches!(sh, Sh::At(..)) => return err(format!("an aggregate argument of each lane, not at an address of each: {a:?} as {sh:?}")),
                (Sh::S, V::S(s, am)) => args.push(conv(&s, am, pm)),
                // A buffer's parameter that another call passes a pointer: this call's address may be an integer's.
                (Sh::Arg(_), V::S(s, am)) => args.push(conv(&s, am, pm)),
                (Sh::In(_), V::S(s, am)) => args.push(conv(&s, am, pm)),
                (Sh::Gid, _) => {}
                (Sh::Ref(_), V::Ref(place, _)) | (Sh::Arr(..), V::Arr(place, ..)) => args.push(format!("&mut {place}")),
                (Sh::Iota | Sh::Run(_), V::Iota(f, _)) => args.push(f),
                (Sh::L, a) => {
                    let l = if pm == M::B { self.mask(&a)? } else { self.lanes(&a, pm)? };
                    args.push(l);
                }
                (Sh::Lin, V::Lin(f, s)) => {
                    args.push(f);
                    args.push(s);
                }
                (Sh::At(_, ix, _), V::At { base, idx, .. }) => {
                    // An offset of no base: one of a null pointer, the same bits.
                    args.push(if base.is_empty() { "core::ptr::null::<u8>()".into() } else { base });
                    match (ix, *idx) {
                        (Ix::Gid, _) => {}
                        (_, V::Iota(f, _)) => args.push(f),
                        (_, V::Lin(f, s)) => {
                            args.push(f);
                            args.push(s);
                        }
                        (_, i) => args.push(self.lanes(&i, M::U32)?),
                    }
                }
                (sh, a) => return err(format!("{a:?} passed as {sh:?}")),
            }
        }
        // A variable passed by `&mut`: the other arguments first, as values (one may read that variable).
        if args.iter().any(|a| a.starts_with("&mut ")) {
            for a in args.iter_mut().skip(2) {
                if !a.starts_with("&mut ") && a.chars().any(|c| !c.is_alphanumeric() && c != '_') {
                    let t = self.tmp();
                    self.line(format!("let {t} = {a};"));
                    *a = t;
                }
            }
        }
        if phased {
            if let Some((k, at)) = sub {
                args.push(format!("{k}u32"));
                args.push(format!("st.add({at})"));
            } else {
                args.push("phase".into());
                args.push(format!("st.add((lid0 / {}) as usize * {})", self.w, self.state_bytes(id)));
            }
        }
        let call = match &run {
            // The chunk's first lane's bits below `K` leave room for its others: it crosses no `2^K`.
            Some((s, _, f, k)) => {
                let m = if *k >= 32 { u32::MAX } else { (1u32 << k) - 1 };
                let a = args.join(", ");
                format!("if ({f} & {m}u32) <= {}u32 {{ {}({a}) }} else {{ {}({a}) }}", m - (self.w - 1), fname(id, s, full, &valid, self.w != self.mw), fname(id, &shapes, full, &valid, self.w != self.mw))
            }
            None => format!("{}({})", fname(id, &shapes, full, &valid, self.w != self.mw), args.join(", ")),
        };
        let r = if ret == M::VOID {
            self.line(format!("{call};"));
            V::None
        } else {
            let t = self.tmp();
            self.line(format!("let {t} = {call};"));
            let rl = self.rets.get(&ctx).copied().unwrap_or(false);
            if ret.is_agg() {
                // Its bytes, here: their address, one value's or each lane's at its row.
                if rl { V::At { base: format!("({t}.as_ptr() as *const u8)"), idx: Box::new(V::Iota("0u32".into(), M::U32)), scale: ret.bytes() } } else { V::S(format!("{t}.as_ptr()"), M::PTR) }
            } else if rl {
                if ret == M::B { V::K(t) } else { V::L(t, ret) }
            } else {
                V::S(t, ret)
            }
        };
        if cx.full {
            for k in first {
                if !self.is_valid(k) {
                    let d = self.ind;
                    self.valid.push((k, d));
                }
            }
        }
        Ok(r)
    }

    /// Whether a call of body `b` with `vals` as `shapes` can pass each at `NARROW` lanes, a chunk's (`narrow_call`): a
    /// value, a buffer, lanes' values and addresses, not a thread variable's address (its registers are the 32 lanes').
    fn narrowable(&self, b: usize, vals: &[V], shapes: &[Sh]) -> bool {
        vals.iter().zip(shapes).enumerate().all(|(k, (a, sh))| {
            let pm = M(self.v.w(b, 8 + 2 * k));
            match (sh, a) {
                (_, V::S(..)) if pm.is_agg() => true,
                (Sh::L, V::L(_, am)) if pm.is_agg() => wide(*am),
                _ if pm.is_agg() => false,
                (Sh::S | Sh::Arg(_) | Sh::In(_), V::S(..)) | (Sh::Gid, _) | (Sh::Iota | Sh::Run(_), V::Iota(..)) | (Sh::Lin, V::Lin(..)) | (Sh::At(..), V::At { .. }) => true,
                (Sh::L, a) => !matches!(a, V::Ref(..) | V::Arr(..)),
                _ => false,
            }
        })
    }

    /// A call of function `id` (body `b`, of no cross-lane operation) at `NARROW` lanes, its instance once a chunk of the
    /// 32 (`Em::narrow`): each argument its chunk's (`n32`, `n64`; consecutive lanes' first `f + NARROW c`), the call's
    /// mask its chunk's, a chunk none of whose lanes run skipped, and the result the chunks' joined (`j32`, `j64`; one
    /// value, the first chunk's that ran).
    #[allow(clippy::too_many_arguments)]
    fn narrow_call(&mut self, id: u32, b: usize, vals: Vec<V>, shapes: &[Sh], full: bool, valid: &[u32], ret: M, ctx: u32, cx: &Cx) -> R<V> {
        enum A {
            Same(String),
            Iota(String),
            Lin(String, String),
            N32(String),
            N64(String),
        }
        fn bind(e: &mut Em, x: String) -> String {
            if x.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') {
                return x;
            }
            let t = e.tmp();
            e.line(format!("let {t} = {x};"));
            t
        }
        let mut args: Vec<A> = Vec::new();
        for (k, a) in vals.into_iter().enumerate() {
            let pm = M(self.v.w(b, 8 + 2 * k));
            match (shapes[k], a) {
                (_, V::S(s, sm)) if pm.is_agg() => args.push(A::Same(bind(self, conv(&s, sm, M::PTR)))),
                (Sh::L, V::L(s, am)) if pm.is_agg() && wide(am) => args.push(A::N64(bind(self, s))),
                (Sh::S | Sh::In(_), V::S(s, am)) => args.push(A::Same(bind(self, conv(&s, am, pm)))),
                (Sh::Arg(_), V::S(s, am)) => args.push(A::Same(conv(&s, am, pm))),
                (Sh::Gid, _) => {}
                (Sh::Iota | Sh::Run(_), V::Iota(f, _)) => args.push(A::Iota(bind(self, f))),
                (Sh::Lin, V::Lin(f, s)) => args.push(A::Lin(bind(self, f), bind(self, s))),
                (Sh::L, a) => {
                    let l = if pm == M::B { self.mask(&a)? } else { self.lanes(&a, pm)? };
                    let l = bind(self, l);
                    args.push(if pm != M::B && wide(pm) { A::N64(l) } else { A::N32(l) });
                }
                (Sh::At(_, ix, _), V::At { base, idx, .. }) => {
                    args.push(A::Same(if base.is_empty() { "core::ptr::null::<u8>()".into() } else { bind(self, base) }));
                    match (ix, *idx) {
                        (Ix::Gid, _) => {}
                        (_, V::Iota(f, _)) => args.push(A::Iota(bind(self, f))),
                        (_, V::Lin(f, s)) => args.push(A::Lin(bind(self, f), bind(self, s))),
                        (_, i) => {
                            let l = self.lanes(&i, M::U32)?;
                            args.push(A::N32(bind(self, l)));
                        }
                    }
                }
                (sh, a) => return err(format!("{a:?} passed as {sh:?} at {NARROW} lanes")),
            }
        }
        let mask = if full { None } else { Some(bind(self, if cx.full { self.ones() } else { cx.cur.clone() })) };
        let name = fname(id, shapes, full, valid, true);
        let rl = self.rets.get(&ctx).copied().unwrap_or(false);
        let (n, c) = (NARROW / 4, 32 / NARROW);
        let mut rs = Vec::new();
        for ch in 0..c {
            let off = |f: &str| if ch == 0 { f.to_string() } else { format!("{}.wrapping_add({}u32)", operand(f), ch * NARROW) };
            let mut a = vec!["l".to_string(), off("lid0")];
            let k = mask.as_ref().map(|m| {
                let t = self.tmp();
                self.line(format!("let {t} = n32({m}, {ch});"));
                a.push(t.clone());
                t
            });
            for x in &args {
                match x {
                    A::Same(s) => a.push(s.clone()),
                    A::Iota(f) => a.push(off(f)),
                    A::Lin(f, s) => {
                        a.push(if ch == 0 { f.clone() } else { format!("{}.wrapping_add({}u32.wrapping_mul({s}))", operand(f), ch * NARROW) });
                        a.push(s.clone());
                    }
                    A::N32(l) => a.push(format!("n32({l}, {ch})")),
                    A::N64(l) => a.push(format!("n64({l}, {ch})")),
                }
            }
            let call = format!("{name}({})", a.join(", "));
            let zero = if ret != M::B && wide(ret) { format!("[Z; {}]", 2 * n) } else { format!("[Z; {n}]") };
            match (ret == M::VOID, rl, &k) {
                (true, _, None) => self.line(format!("{call};")),
                (true, _, Some(k)) => self.line(format!("if any_n(&{k}) {{ {call}; }}")),
                (false, true, None) | (false, false, None) => {
                    let t = self.tmp();
                    self.line(format!("let {t} = {call};"));
                    rs.push(t);
                }
                (false, true, Some(k)) => {
                    let t = self.tmp();
                    self.line(format!("let {t} = if any_n(&{k}) {{ {call} }} else {{ {zero} }};"));
                    rs.push(t);
                }
                (false, false, Some(k)) => {
                    let t = self.tmp();
                    self.line(format!("let {t} = if any_n(&{k}) {{ Some({call}) }} else {{ None }};"));
                    rs.push(t);
                }
            }
        }
        if ret == M::VOID {
            return Ok(V::None);
        }
        let t = self.tmp();
        if rl {
            let j = if ret != M::B && wide(ret) { "j64" } else { "j32" };
            self.line(format!("let {t} = {j}([{}]);", rs.join(", ")));
            return Ok(if ret == M::B { V::K(t) } else { V::L(t, ret) });
        }
        if mask.is_some() {
            let first = rs.iter().skip(1).fold(rs[0].clone(), |a, r| format!("{a}.or({r})"));
            self.line(format!("let {t} = {first}.unwrap();"));
        } else {
            self.line(format!("let {t} = {};", rs[0]));
        }
        Ok(V::S(t, ret))
    }

    /// `c ? a : b` (node `n`). Of one condition: Rust's `if`, its value each lane's where the arms' may be. Of each
    /// lane's: each arm under its lanes (an arm with a call, or one that may read where no lane runs, only where
    /// some lane takes it), the lanes' value a select of the two.
    fn cond(&mut self, n: usize, cx: &Cx) -> R<V> {
        // Of an aggregate: a choice of its addresses.
        let m = M(self.v.w(n, 0));
        let m = if m.is_agg() { M::PTR } else { m };
        let kids: Vec<usize> = self.v.children(n).collect();
        let lanes = self.v.level(n) != crate::k::Level::Uniform;
        let c = self.expr(kids[0], cx)?;
        let t = self.tmp();
        if let V::S(c, cm) = &c {
            let c = truth(c, *cm);
            // Of lanes by the tape, but one value where both arms are (as the last pass found them).
            let varying = lanes;
            let lanes = lanes && self.lane_cond(cx.ctx, n);
            self.line(format!("let {t}: {};", self.ty(m, lanes)?));
            self.line(format!("if {c} {{"));
            for (j, &arm) in kids[1..].iter().enumerate() {
                if j == 1 {
                    self.line("} else {");
                }
                self.ind += 1;
                let x = self.expr(arm, cx)?;
                let e = if !lanes {
                    match x {
                        V::S(s, xm) => conv(&s, xm, m),
                        _ if varying => {
                            self.learn_lane_cond(cx.ctx, n);
                            "0".into()
                        }
                        // One value in the lanes that run, held as each lane's: the first running lane's.
                        x => self.one_of(&x, m, cx)?,
                    }
                } else if m == M::B {
                    self.mask(&x)?
                } else {
                    self.lanes(&x, m)?
                };
                self.line(format!("{t} = {e};"));
                self.ind -= 1;
            }
            self.line("}");
            return Ok(if !lanes { V::S(t, m) } else if m == M::B { V::K(t) } else { V::L(t, m) });
        }
        let k = self.mask(&c)?;
        let cur = cx.cur.clone();
        self.line(format!("let mut {t}: {} = {};", self.ty(m, true)?, self.zeros_of(m)));
        let ka = if cx.full { k.clone() } else { self.map(|r| format!("vandq_u32({cur}[{r}], {k}[{r}])")) };
        let kb = if cx.full { self.map(|r| format!("vmvnq_u32({k}[{r}])")) } else { self.map(|r| format!("vbicq_u32({cur}[{r}], {k}[{r}])")) };
        for (arm, ka) in [(kids[1], ka), (kids[2], kb)] {
            let calls = (arm..arm + self.v.size(arm)).any(|i| matches!(self.v.kind(i), Kind::Call | Kind::Inline));
            let at = self.out.len();
            self.line("{");
            let open = self.out[at..].to_string();
            let top = self.top;
            let before = std::mem::replace(&mut self.risky, false);
            self.ind += 1;
            let inner = Cx { cur: ka.clone(), divergent: true, left: false, full: false, looped: None, region: None, ..cx.clone() };
            let x = self.arm(arm, &inner)?;
            let l = if m == M::B { self.mask(&x)? } else { self.lanes(&x, m)? };
            let b = self.blend(m, &ka, &l, &t);
            self.line(format!("{t} = {b};"));
            self.ind -= 1;
            self.line("}");
            if calls || self.risky {
                let at = at + (self.top - top);
                self.out.replace_range(at..at + open.len(), &open.replacen('{', &format!("if {} {{", self.any(&ka)), 1));
            }
            self.risky |= before;
        }
        Ok(if m == M::B { V::K(t) } else { V::L(t, m) })
    }

    /// The thread's variable node `a` is the address of, whole.
    fn var_of(&mut self, a: usize, cx: &Cx) -> Option<Var> {
        // A structure's field.
        let (l, byte) = if self.v.kind(a) == Kind::Local { (a, self.v.w(a, 2)) } else { self.local_field(a)? };
        if self.structs.contains_key(&(cx.ctx, self.vid(l))) {
            return self.vars.get(&(cx.ctx, field_key(self.vid(l), byte))).cloned();
        }
        if self.v.kind(a) != Kind::Local || self.v.w(a, 2) != 0 {
            return None;
        }
        if self.aliases.contains(&(cx.ctx, self.vid(a))) || self.mems.contains_key(&(cx.ctx, self.vid(a))) {
            return None;
        }
        let var = self.vars.get(&(cx.ctx, self.vid(a)))?.clone();
        (!self.agg_param(cx, self.vid(a))).then_some(var)
    }

    /// Whether address `a` is an aggregate parameter's plus constants, and the function writes none of its bytes.
    fn of_value(&self, a: usize, cx: &Cx) -> bool {
        let mut agg = None;
        for i in a..a + self.v.size(a) {
            match self.v.kind(i) {
                Kind::Const | Kind::Cast | Kind::Bin => {}
                Kind::Local if self.agg_param(cx, self.vid(i)) => agg = Some(self.vid(i)),
                _ => return false,
            }
        }
        let Some(off) = agg else { return false };
        let f = if cx.kernel { 0 } else { self.bodies[&cx.body] };
        // Its writes: a store or an update whose address holds it, in the function (not its inner functions').
        !(f..f + self.v.size(f)).any(|i| {
            matches!(self.v.kind(i), Kind::Store | Kind::Update) && {
                let t = self.v.child(i, 0);
                (t..t + self.v.size(t)).any(|j| self.v.kind(j) == Kind::Local && self.vid(j) == off)
            } && (cx.kernel || !self.bodies.values().any(|&b| b != f && b > f && b < i && i < b + self.v.size(b)))
        })
    }

    /// Whether variable `off` (a number, `vid`) of `cx`'s function is an aggregate parameter (its value its address):
    /// parameter `off`, a function's parameters its first variables.
    fn agg_param(&self, cx: &Cx, off: u32) -> bool {
        let n = if cx.kernel { 0 } else { self.bodies[&cx.body] };
        let (at, k0) = if cx.kernel { (4, 5) } else { (6, 7) };
        let np = self.v.w(n, at) as usize;
        (off as usize) < np && M(self.v.w(n, k0 + 1 + 2 * off as usize)).is_agg()
    }

    fn assign(&mut self, var: &Var, x: V, cx: &Cx) -> R<()> {
        // A thread variable's (or array's) address: the pointer an alias of that variable, if it is only ever that
        // one's.
        if let V::Ref(place, _) | V::Arr(place, ..) = &x {
            let key = (cx.ctx, var_off(&var.name));
            return match (self.refs.get(&key), &var.fixed) {
                (Some(V::Ref(p, _) | V::Arr(p, ..)), _) if p == place => Ok(()),
                (Some(_), _) | (None, Some(_)) => err(format!("{} holds another variable's address", var.name)),
                (None, None) => {
                    self.refs.insert(key, x.clone());
                    self.again = true;
                    Ok(())
                }
            };
        }
        if var.fixed.is_some() {
            return err(format!("a write of parameter {}, passed as its calls' shape", var.name));
        }
        let key = (cx.ctx, self.vars.iter().find(|(k, v)| k.0 == cx.ctx && v.name == var.name).map(|(k, _)| k.1).unwrap_or(0));
        let off = var_off(&var.name);
        if !var.lanes {
            match x {
                V::S(s, xm) if (!cx.divergent || self.dead_off(cx, off) || self.read_uniform(cx, off)) && !var.iota => {
                    self.line(format!("{} = {};", var.name, conv(&s, xm, var.m)));
                    return Ok(());
                }
                // Consecutive lanes where all of them run, or where those that do not never read it again: their
                // first, the variable's (`Var::iota`); found so, a variable of one value is one of them from the next
                // pass.
                V::Iota(f, _) if (!cx.divergent || self.dead_off(cx, off)) && var.m.bytes() == 4 && !self.shadows.contains(&var.name) => {
                    if var.iota {
                        self.line(format!("{} = {f};", var.name));
                    } else {
                        self.iotas.insert(key);
                        self.again = true;
                    }
                    return Ok(());
                }
                _ => {
                    // A lane's copy in a loop's scalar rounds (`finish_scalar`): those rounds are not one lane's.
                    if self.shadows.contains(&var.name) {
                        self.shadow_fail = true;
                        return Ok(());
                    }
                    // A lane's value, or a value set where lanes are apart: each lane's, from the next pass.
                    self.lanes.insert(key, true);
                    self.again = true;
                    return Ok(());
                }
            }
        }
        let l = if var.m == M::B { self.mask(&x)? } else { self.lanes(&x, var.m)? };
        let off = var_off(&var.name);
        if cx.divergent && !self.dead_off(cx, off) {
            let b = self.blend(var.m, &cx.cur, &l, &var.name);
            self.line(format!("{} = {b};", var.name));
        } else {
            self.line(format!("{} = {l};", var.name));
        }
        // Its lanes' addresses, a pointer's: made here, once for the reads of it in this block (`addrs`).
        let key = format!("addr {}", var.name);
        self.memo.retain(|m| m.0 != key);
        if var.m == M::PTR {
            self.addrs(&V::L(var.name.clone(), var.m), cx)?;
        }
        Ok(())
    }

    /// `x` kept as it is now (a post-increment's old value).
    fn hold(&mut self, x: &V) -> R<V> {
        Ok(match x {
            V::S(s, m) => {
                let t = self.tmp();
                self.line(format!("let {t} = {s};"));
                V::S(t, *m)
            }
            V::L(l, m) => {
                let t = self.tmp();
                self.line(format!("let {t} = {l};"));
                V::L(t, *m)
            }
            x => x.clone(),
        })
    }

    /// Pointer `a` plus offset `b` (each lane's, or one): an address, if it is a base and lanes' 32-bit indexes;
    /// or each lane's own, a base and each lane's 64-bit offset, where a lane that does not run (of `cx`) has the
    /// offset 0 (the base's first bytes, not an address none named).
    fn address(&mut self, a: &V, b: &V, cx: &Cx) -> R<Option<V>> {
        let (base, off) = match (a, b) {
            (V::S(s, M::PTR), o) => (s.clone(), o.clone()),
            (o, V::S(s, M::PTR)) => (s.clone(), o.clone()),
            _ => return Ok(None),
        };
        Ok(match off {
            V::S(o, _) => Some(V::S(format!("{base}.wrapping_add({o} as usize)"), M::PTR)),
            V::At { base: b2, idx, scale } if b2.is_empty() => Some(V::At { base, idx, scale }),
            V::At { base: b2, idx, scale } => Some(V::At { base: format!("({base}).wrapping_add(({b2}) as usize)"), idx, scale }),
            o @ (V::L(..) | V::Z(..)) if matches!(&o, V::Z(..)) || matches!(&o, V::L(_, lm) if wide(*lm)) => {
                let o = if cx.full {
                    o
                } else {
                    // The mask as a 64-bit value: all ones in both halves of a running lane.
                    let (cur, t, p) = (cx.cur.clone(), self.tmp(), self.p);
                    self.line(format!("let {t}: [uint32x4_t; {}] = [{}];", 2 * p, (0..2 * p).map(|r| format!("{cur}[{}]", r % p)).collect::<Vec<_>>().join(", ")));
                    self.bin64(Op::And, M::U64, &o, &V::L(t, M::U64))?
                };
                Some(self.bin64(Op::Add, M::U64, &V::S(format!("(({base}) as usize as u64)"), M::U64), &o)?)
            }
            _ => None,
        })
    }

    fn bin(&mut self, op: Op, m: M, a: &V, b: &V) -> R<V> {
        // A lane's 32-bit index widened and scaled: an offset of each lane (an address once a base is added).
        // A pointer's operation on integers (offsets): theirs, at `u64`; a comparison with a pointer, of pointers.
        let real = |x: &V| matches!(x, V::S(_, M::PTR));
        let m = if m == M::PTR && !real(a) && !real(b) { M::U64 } else { m };
        if m == M::PTR || m == M::U64 || m == M::I64 {
            match (op, a, b) {
                // A lane's index times a scale (a constant of 32 bits): still an index; times another value, the
                // lanes' product below.
                (Op::Mul, V::At { base, idx, scale: 1 }, V::S(k, _)) | (Op::Mul, V::S(k, _), V::At { base, idx, scale: 1 }) if base.is_empty() && konst(k).is_some() => {
                    return Ok(V::At { base: String::new(), idx: idx.clone(), scale: konst(k).unwrap_or(1) });
                }
                (_, V::S(x, xm), V::S(y, ym)) => {
                    let (x, y) = (conv(x, *xm, m), conv(y, *ym, m));
                    return Ok(V::S(scalar_bin(op, m, &x, &y)?, if op.compares() { M::B } else { m }));
                }
                // An offset of each lane plus one value: the value its base (an address's, once a pointer is added).
                (Op::Add, V::S(y, ym), V::At { base, idx, scale }) | (Op::Add, V::At { base, idx, scale }, V::S(y, ym)) if m == M::U64 && *ym != M::PTR => {
                    let y = conv(y, *ym, M::U64);
                    let base = if base.is_empty() { format!("(({y}) as usize as *const u8)") } else { format!("({base}).wrapping_add(({y}) as usize)") };
                    return Ok(V::At { base, idx: idx.clone(), scale: *scale });
                }
                _ => return self.bin64(op, m, a, b),
            }
        }
        match (a, b) {
            // Two constants of 32 bits: the constant (so a mask or a count written `1024 - 1` is one, `konst`'s).
            (V::S(x, _), V::S(y, _)) if m == M::U32 && fold32(op, x, y).is_some() => {
                return Ok(V::S(format!("{}u32", fold32(op, x, y).unwrap_or(0)), m));
            }
            (V::S(x, xm), V::S(y, ym)) => {
                let (x, y) = (conv(x, *xm, m), conv(y, *ym, m));
                return Ok(V::S(scalar_bin(op, m, &x, &y)?, if op.compares() { M::B } else { m }));
            }
            // Consecutive lanes compared with one value: a mask a chunk may decide at once.
            (V::Iota(f, _), V::S(y, ym)) if op.compares() && m.bytes() == 4 && !m.signed() => {
                return Ok(V::Cmp { op, first: f.clone(), y: conv(y, *ym, M::U32) });
            }
            (V::S(y, ym), V::Iota(f, _)) if op.compares() && m.bytes() == 4 && !m.signed() => {
                return Ok(V::Cmp { op: swapped(op), first: f.clone(), y: conv(y, *ym, M::U32) });
            }
            // A thread id plus a uniform value: still consecutive.
            (V::Iota(f, fm), V::S(y, ym)) | (V::S(y, ym), V::Iota(f, fm)) if op == Op::Add => {
                return Ok(V::Iota(format!("{f}.wrapping_add({})", conv(y, *ym, *fm)), m));
            }
            (V::Iota(f, fm), V::S(y, ym)) if op == Op::Sub => {
                return Ok(V::Iota(format!("{f}.wrapping_sub({})", conv(y, *ym, *fm)), m));
            }
            // Consecutive lanes times one value, and such lanes plus, minus or times one value or shifted up by a
            // constant: lanes `first + j * stride` still (each wrapping as the lanes' would).
            (V::Iota(f, _), V::S(y, ym)) | (V::S(y, ym), V::Iota(f, _)) if op == Op::Mul && m == M::U32 => {
                let y = conv(y, *ym, m);
                return Ok(V::Lin(format!("{f}.wrapping_mul({y})"), y));
            }
            (V::Lin(f, s), V::S(y, ym)) | (V::S(y, ym), V::Lin(f, s)) if matches!(op, Op::Add | Op::Mul) && m == M::U32 => {
                let y = conv(y, *ym, m);
                return Ok(if op == Op::Add { V::Lin(format!("{f}.wrapping_add({y})"), s.clone()) } else { V::Lin(format!("{f}.wrapping_mul({y})"), format!("{s}.wrapping_mul({y})")) });
            }
            (V::Lin(f, s), V::S(y, ym)) if op == Op::Sub && m == M::U32 => {
                return Ok(V::Lin(format!("{f}.wrapping_sub({})", conv(y, *ym, m)), s.clone()));
            }
            (V::Lin(f, s), V::S(y, _)) if op == Op::Shl && m == M::U32 && konst(y).is_some_and(|c| c < 32) => {
                return Ok(V::Lin(format!("{f}.wrapping_shl({y})"), format!("{s}.wrapping_shl({y})")));
            }
            // Consecutive lanes shifted down by `c`, or masked to their bits below `c`: where their chunk crosses no
            // `2^c` (`Sh::Run`), one value, or consecutive lanes; of a parameter that does not know, its callers are
            // asked to test their chunk (`Em::wants`).
            // A quotient or remainder by a power of two is the shift or the mask.
            (V::Iota(f, _), V::S(y, _)) | (V::S(y, _), V::Iota(f, _))
                if (matches!(op, Op::Shr | Op::Div | Op::Rem) && matches!(a, V::Iota(..)) || op == Op::And) && m == M::U32 =>
            {
                let pow = |c: u32| c.is_power_of_two().then(|| c.trailing_zeros());
                if let Some(c) = konst(y)
                    && let Some(k) = match op {
                        Op::Shr => Some(c),
                        Op::Div | Op::Rem => pow(c),
                        _ => (c != u32::MAX).then(|| pow(c + 1)).flatten(),
                    }
                    && k < 32
                    && (1u32 << k) >= self.w
                {
                    if let Some(&b) = self.runs.get(f)
                        && b <= k
                    {
                        return Ok(match op {
                            Op::Shr | Op::Div => V::S(format!("({f} >> {k})"), m),
                            Op::Rem => V::Iota(format!("({f} & {}u32)", (1u64 << k) - 1), m),
                            _ => V::Iota(format!("({f} & {c}u32)"), m),
                        });
                    }
                    if let Some(&p) = self.iota_params.get(f) {
                        self.want(p, k);
                    }
                }
            }
            _ => {}
        }
        if m == M::F32 {
            let (x, y) = (self.lanes(a, m)?, self.lanes(b, m)?);
            let (w, p) = (self.w, self.p);
            let (xa, ya, out) = (self.tmp(), self.tmp(), self.tmp());
            self.line(format!("let {xa} = core::mem::transmute::<[uint32x4_t; {p}], [u32; {w}]>({x});"));
            self.line(format!("let {ya} = core::mem::transmute::<[uint32x4_t; {p}], [u32; {w}]>({y});"));
            self.line(format!("let mut {out} = [0u32; {w}];"));
            let (expr, cmp) = match op {
                Op::Add => (format!("(f32::from_bits({xa}[j]) + f32::from_bits({ya}[j])).to_bits()"), false),
                Op::Sub => (format!("(f32::from_bits({xa}[j]) - f32::from_bits({ya}[j])).to_bits()"), false),
                Op::Mul => (format!("(f32::from_bits({xa}[j]) * f32::from_bits({ya}[j])).to_bits()"), false),
                Op::Div => (format!("(f32::from_bits({xa}[j]) / f32::from_bits({ya}[j])).to_bits()"), false),
                Op::Eq => (format!("if f32::from_bits({xa}[j]) == f32::from_bits({ya}[j]) {{ u32::MAX }} else {{ 0 }}"), true),
                Op::Ne => (format!("if f32::from_bits({xa}[j]) != f32::from_bits({ya}[j]) {{ u32::MAX }} else {{ 0 }}"), true),
                Op::Lt => (format!("if f32::from_bits({xa}[j]) < f32::from_bits({ya}[j]) {{ u32::MAX }} else {{ 0 }}"), true),
                Op::Le => (format!("if f32::from_bits({xa}[j]) <= f32::from_bits({ya}[j]) {{ u32::MAX }} else {{ 0 }}"), true),
                Op::Gt => (format!("if f32::from_bits({xa}[j]) > f32::from_bits({ya}[j]) {{ u32::MAX }} else {{ 0 }}"), true),
                Op::Ge => (format!("if f32::from_bits({xa}[j]) >= f32::from_bits({ya}[j]) {{ u32::MAX }} else {{ 0 }}"), true),
                _ => return err(format!("{op:?} of lanes of {m:?}")),
            };
            self.line(format!("for j in 0..{w} {{ {out}[j] = {expr}; }}"));
            let r = self.tmp();
            self.line(format!("let {r} = core::mem::transmute::<[u32; {w}], [uint32x4_t; {p}]>({out});"));
            return Ok(if cmp { V::K(r) } else { V::L(r, M::F32) });
        }
        if m.bytes() != 4 || m.float() {
            return err(format!("{op:?} of lanes of {m:?}"));
        }
        let s = m.signed();
        if matches!(op, Op::Div | Op::Rem) {
            return self.div(op, m, a, b);
        }
        // A shift by a uniform count.
        if matches!(op, Op::Shl | Op::Shr) {
            let x = self.lanes(a, m)?;
            let c = match b {
                V::S(c, _) => format!("vdupq_n_s32((({c}) & 31) as i32)"),
                _ => {
                    // Each lane's count (C's, masked to 31): a shift left by it, or right by its negation (an
                    // arithmetic one for a signed type).
                    let l = self.lanes(b, m)?;
                    let k = |r: u32| format!("vreinterpretq_s32_u32(vandq_u32({l}[{r}], vdupq_n_u32(31)))");
                    return Ok(V::L(
                        match (op, s) {
                            (Op::Shl, _) => self.map(|r| format!("vshlq_u32({x}[{r}], {})", k(r))),
                            (_, false) => self.map(|r| format!("vshlq_u32({x}[{r}], vnegq_s32({}))", k(r))),
                            _ => self.map(|r| format!("vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32({x}[{r}]), vnegq_s32({})))", k(r))),
                        },
                        m,
                    ));
                }
            };
            return Ok(V::L(
                match (op, s) {
                    (Op::Shl, _) => self.map(|r| format!("vshlq_u32({x}[{r}], {c})")),
                    (_, false) => self.map(|r| format!("vshlq_u32({x}[{r}], vnegq_s32({c}))")),
                    (_, true) => self.map(|r| format!("vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32({x}[{r}]), vnegq_s32({c})))")),
                },
                m,
            ));
        }
        let (x, y) = (self.lanes(a, m)?, self.lanes(b, m)?);
        let si = |f: &str, r: u32| format!("{f}(vreinterpretq_s32_u32({x}[{r}]), vreinterpretq_s32_u32({y}[{r}]))");
        Ok(match op {
            Op::Add => V::L(self.map(|r| format!("vaddq_u32({x}[{r}], {y}[{r}])")), m),
            Op::Sub => V::L(self.map(|r| format!("vsubq_u32({x}[{r}], {y}[{r}])")), m),
            Op::Mul => V::L(self.map(|r| format!("vmulq_u32({x}[{r}], {y}[{r}])")), m),
            Op::And => V::L(self.map(|r| format!("vandq_u32({x}[{r}], {y}[{r}])")), m),
            Op::Or => V::L(self.map(|r| format!("vorrq_u32({x}[{r}], {y}[{r}])")), m),
            Op::Xor => V::L(self.map(|r| format!("veorq_u32({x}[{r}], {y}[{r}])")), m),
            Op::Eq => V::K(self.map(|r| format!("vceqq_u32({x}[{r}], {y}[{r}])"))),
            Op::Ne => V::K(self.map(|r| format!("vcneq_u32({x}[{r}], {y}[{r}])"))),
            Op::Lt if !s => V::K(self.map(|r| format!("vcltq_u32({x}[{r}], {y}[{r}])"))),
            Op::Le if !s => V::K(self.map(|r| format!("vcleq_u32({x}[{r}], {y}[{r}])"))),
            Op::Gt if !s => V::K(self.map(|r| format!("vcgtq_u32({x}[{r}], {y}[{r}])"))),
            Op::Ge if !s => V::K(self.map(|r| format!("vcgeq_u32({x}[{r}], {y}[{r}])"))),
            Op::Lt => V::K(self.map(|r| si("vcltq_s32", r))),
            Op::Le => V::K(self.map(|r| si("vcleq_s32", r))),
            Op::Gt => V::K(self.map(|r| si("vcgtq_s32", r))),
            Op::Ge => V::K(self.map(|r| si("vcgeq_s32", r))),
            op => return err(format!("{op:?} of lanes")),
        })
    }

    /// `x`, each lane's 64-bit `m`, as an expression of its `2P` registers: a name, a splat, or a value of 32 bits
    /// widened (`cat_w`).
    fn wide_expr(&mut self, x: &V, m: M) -> R<String> {
        Ok(match x {
            V::L(l, lm) if wide(*lm) => {
                self.wide.insert(l.clone());
                l.clone()
            }
            V::Z(l) => format!("cat_w({l}, [Z; {}])", self.p),
            V::L(l, lm) if lm.signed() => format!("sx64({l})"),
            V::L(l, _) => format!("cat_w({l}, [Z; {}])", self.p),
            V::S(v, vm) if *vm != M::B => format!("splat64({})", conv(v, *vm, M::U64)),
            x => {
                let h = self.halves(x, m)?;
                let v = self.of_halves(h, m);
                return self.wide_expr(&v, m);
            }
        })
    }

    /// `x` as halves whose expressions are each a register of a name (an operand read more than once is computed
    /// once).
    fn named(&mut self, x: &V, m: M) -> R<H> {
        let h = self.halves(x, m)?;
        let simple = |v: &Vec<String>| v.iter().all(|e| e.ends_with(']') && !e.contains('('));
        if simple(&h.lo) && h.hi.as_ref().is_none_or(simple) {
            return Ok(h);
        }
        let v = self.of_halves(h, m);
        self.halves(&v, m)
    }

    /// `a op b` of each lane's 64-bit `m`, on the lanes' halves: an operation of 32 bits on each, a carry or a borrow
    /// between them, and none on a high half that is 0.
    fn bin64(&mut self, op: Op, m: M, a: &V, b: &V) -> R<V> {
        let ln = self.l;
        let (s, p) = (m.signed(), self.p as usize);
        let warn = format!("a 64-bit {op:?} of each lane ({})", scalar(m).unwrap_or("value"));
        // Of more than two registers, one line: the prelude's operation of 64-bit values (`add64`), each operand its
        // `2P` registers. One of a value whose high halves are 0 that keeps them 0 (an `&` with it, a `|` or `^` of two,
        // a shift of it down) stays one of 32 bits, below.
        let full = |v: &V| matches!(v, V::L(_, vm) if wide(*vm));
        let zhi = |v: &V| match v {
            V::Z(_) => true,
            V::L(_, vm) => !wide(*vm) && !vm.signed(),
            V::S(c, cm) => konst64(&conv(c, *cm, M::U64)).is_some_and(|c| c >> 32 == 0),
            V::At { base, scale: 1, .. } => base.is_empty(),
            _ => false,
        };
        let narrow = match op {
            Op::And => zhi(a) || zhi(b),
            Op::Or | Op::Xor => zhi(a) && zhi(b),
            Op::Shr => zhi(a),
            _ => false,
        };
        if !narrow {
            self.wide_op(warn);
        }
        if self.rolled() && matches!(op, Op::Shl | Op::Shr) && !narrow && matches!(b, V::S(..)) {
            let V::S(c, cm) = b else { unreachable!() };
            let x = self.wide_expr(a, m)?;
            let f = match (op, s) {
                (Op::Shl, _) => "shl64",
                (_, false) => "shr64",
                _ => "sar64",
            };
            let t = self.tmp();
            self.line(format!("let {t} = {f}({x}, {});", conv(c, *cm, M::U32)));
            return Ok(V::L(t, m));
        }
        if self.rolled() && matches!(op, Op::Shl | Op::Shr) && !narrow {
            let x = self.wide_expr(a, m)?;
            let c = self.lanes(b, M::U32)?;
            let f = match (op, s) {
                (Op::Shl, _) => "shlv64",
                (_, false) => "shrv64",
                _ => "sarv64",
            };
            let t = self.tmp();
            self.line(format!("let {t} = {f}({x}, {c});"));
            return Ok(V::L(t, m));
        }
        if matches!(op, Op::Shl | Op::Shr) {
            let x = self.named(a, m)?;
            return self.shift64(op, s, m, x, b);
        }
        if self.rolled() && matches!(op, Op::Add | Op::Sub | Op::Mul | Op::And | Op::Or | Op::Xor | Op::Eq | Op::Ne | Op::Lt | Op::Le | Op::Gt | Op::Ge) && !narrow && (full(a) || full(b) || !matches!(op, Op::And | Op::Or | Op::Xor)) {
            let (x, y) = (self.wide_expr(a, m)?, self.wide_expr(b, m)?);
            let sg = if s { "s" } else { "" };
            let (f, x, y) = match op {
                Op::Add => ("add64".to_string(), x, y),
                Op::Sub => ("sub64".to_string(), x, y),
                Op::Mul => ("mul64".to_string(), x, y),
                Op::And => ("and_r".to_string(), x, y),
                Op::Or => ("orr_r".to_string(), x, y),
                Op::Xor => ("eor_r".to_string(), x, y),
                Op::Eq => ("eq64".to_string(), x, y),
                Op::Ne => ("ne64".to_string(), x, y),
                Op::Lt => (format!("lt64{sg}"), x, y),
                Op::Gt => (format!("lt64{sg}"), y, x),
                Op::Ge => (format!("ge64{sg}"), x, y),
                _ => (format!("ge64{sg}"), y, x),
            };
            let t = self.tmp();
            self.line(format!("let {t} = {f}({x}, {y});"));
            return Ok(if op.compares() { V::K(t) } else { V::L(t, m) });
        }
        let (x, y) = (self.named(a, m)?, self.named(b, m)?);
        let zero = || "vdupq_n_u32(0)".to_string();
        let hi = |h: &H, r: usize| h.hi.as_ref().map_or_else(zero, |v| v[r].clone());
        let each = |f: &dyn Fn(usize) -> String| (0..p).map(f).collect::<Vec<_>>();
        let (lo, hi) = match op {
            Op::And | Op::Or | Op::Xor => {
                let f = match op {
                    Op::And => "vandq_u32",
                    Op::Or => "vorrq_u32",
                    _ => "veorq_u32",
                };
                let lo = each(&|r| format!("{f}({}, {})", x.lo[r], y.lo[r]));
                let hi = match (&x.hi, &y.hi) {
                    (None, None) => None,
                    (None, Some(_)) | (Some(_), None) if op == Op::And => None,
                    (Some(h), None) | (None, Some(h)) => Some(h.clone()),
                    (Some(a), Some(b)) => Some(each(&|r| format!("{f}({}, {})", a[r], b[r]))),
                };
                (lo, hi)
            }
            // A carry out of the low halves: their sum below an addend (all ones, -1, where it is).
            Op::Add => {
                let l = self.map(|r| format!("vaddq_u32({}, {})", x.lo[r as usize], y.lo[r as usize]));
                let c = self.map(|r| format!("vcltq_u32({l}[{r}], {})", x.lo[r as usize]));
                let hi = match (&x.hi, &y.hi) {
                    (None, None) => each(&|r| format!("vshrq_n_u32::<31>({c}[{r}])")),
                    _ => each(&|r| format!("vadcq_u32({}, {}, {c}[{r}])", hi(&x, r), hi(&y, r))),
                };
                (each(&|r| format!("{l}[{r}]")), Some(hi))
            }
            // A borrow: the low half subtracted past the other (all ones, -1, where it is).
            Op::Sub => {
                let c = self.map(|r| format!("vcltq_u32({}, {})", x.lo[r as usize], y.lo[r as usize]));
                (each(&|r| format!("vsubq_u32({}, {})", x.lo[r], y.lo[r])), Some(each(&|r| format!("vsbcq_u32({}, {}, {c}[{r}])", hi(&x, r), hi(&y, r)))))
            }
            // The low 64 bits of the product: the low halves' whole product, and each high half times the other's low.
            Op::Mul => {
                let h = self.mulhi32(&x.lo, &y.lo);
                let mut hi = each(&|r| format!("{h}[{r}]"));
                for (a, b) in [(&x.lo, &y.hi), (&y.lo, &x.hi)] {
                    if let Some(b) = b {
                        hi = each(&|r| format!("vmlaq_u32({}, {}, {})", hi[r], a[r], b[r]));
                    }
                }
                (each(&|r| format!("vmulq_u32({}, {})", x.lo[r], y.lo[r])), Some(hi))
            }
            // NEON divides no integers: each lane's own (a divisor of 0 gives 0).
            Op::Div | Op::Rem => {
                let (st, f, w) = (if s { "i64" } else { "u64" }, if op == Op::Div { "checked_div" } else { "checked_rem" }, self.w);
                let t = self.tmp();
                self.line(format!("let (mut {t}xl, mut {t}xh, mut {t}yl, mut {t}yh) = ([0u32; {w}], [0u32; {w}], [0u32; {w}], [0u32; {w}]);"));
                for r in 0..p {
                    let o = ln as usize * r;
                    self.line(format!(
                        "vst1q_u32({t}xl.as_mut_ptr().add({o}), {}); vst1q_u32({t}xh.as_mut_ptr().add({o}), {}); vst1q_u32({t}yl.as_mut_ptr().add({o}), {}); vst1q_u32({t}yh.as_mut_ptr().add({o}), {});",
                        x.lo[r],
                        hi(&x, r),
                        y.lo[r],
                        hi(&y, r)
                    ));
                }
                self.line(format!("for j in 0..{w} {{ let q = ((({t}xh[j] as u64) << 32 | {t}xl[j] as u64) as {st}).{f}((({t}yh[j] as u64) << 32 | {t}yl[j] as u64) as {st}).unwrap_or(0) as u64; {t}xl[j] = q as u32; {t}xh[j] = (q >> 32) as u32; }}"));
                (each(&|r| format!("vld1q_u32({t}xl.as_ptr().add({}))", ln as usize * r)), Some(each(&|r| format!("vld1q_u32({t}xh.as_ptr().add({}))", ln as usize * r))))
            }
            Op::Eq | Op::Ne => {
                let k = self.map(|r| {
                    let r = r as usize;
                    if x.hi.is_none() && y.hi.is_none() { format!("vceqq_u32({}, {})", x.lo[r], y.lo[r]) } else { format!("veq64q_u32({}, {}, {}, {})", x.lo[r], hi(&x, r), y.lo[r], hi(&y, r)) }
                });
                return Ok(V::K(if op == Op::Ne { self.map(|r| format!("vmvnq_u32({k}[{r}])")) } else { k }));
            }
            // An order: the high halves' (signed, of a signed type), or where they are equal the low halves'.
            Op::Lt | Op::Le | Op::Gt | Op::Ge => {
                let (a, b, not) = match op {
                    Op::Lt => (&x, &y, false),
                    Op::Gt => (&y, &x, false),
                    Op::Ge => (&x, &y, true),
                    _ => (&y, &x, true),
                };
                let k = self.map(|r| {
                    let r = r as usize;
                    let lo = format!("vcltq_u32({}, {})", a.lo[r], b.lo[r]);
                    if a.hi.is_none() && b.hi.is_none() {
                        return lo;
                    }
                    let (ha, hb) = (hi(a, r), hi(b, r));
                    format!("{}({}, {ha}, {}, {hb})", if s { "vlt64sq_u32" } else { "vlt64q_u32" }, a.lo[r], b.lo[r])
                });
                return Ok(V::K(if not { self.map(|r| format!("vmvnq_u32({k}[{r}])")) } else { k }));
            }
            op => return err(format!("{op:?} of 64-bit lanes")),
        };
        Ok(self.of_halves(H { lo, hi }, m))
    }

    /// `x << c` or `x >> c` of each lane's 64-bit `m` (arithmetic, `s`, of a signed one) on its halves, `c` (C's,
    /// below 64) a constant, one value, or each lane's: a constant's shifts by their counts, else NEON's shift by
    /// each lane's signed count, whose count past a half's width gives 0 (or the sign).
    fn shift64(&mut self, op: Op, s: bool, m: M, x: H, b: &V) -> R<V> {
        let p = self.p as usize;
        let each = |f: &dyn Fn(usize) -> String| (0..p).map(f).collect::<Vec<_>>();
        let zero = || "vdupq_n_u32(0)".to_string();
        let hi = |r: usize| x.hi.as_ref().map_or_else(zero, |v| v[r].clone());
        let sr = |e: &str, k: u32| format!("vreinterpretq_u32_s32(vshrq_n_s32::<{k}>(vreinterpretq_s32_u32({e})))");
        let (lo, h) = if let V::S(c, cm) = b
            && let Some(k) = konst64(&conv(c, *cm, M::U64))
        {
            let k = (k & 63) as u32;
            match (op, s) {
                _ if k == 0 => (x.lo.clone(), x.hi.clone()),
                (Op::Shl, _) if k < 32 => (
                    each(&|r| format!("vshlq_n_u32::<{k}>({})", x.lo[r])),
                    Some(each(&|r| if x.hi.is_some() { format!("vorrq_u32(vshlq_n_u32::<{k}>({}), vshrq_n_u32::<{}>({}))", hi(r), 32 - k, x.lo[r]) } else { format!("vshrq_n_u32::<{}>({})", 32 - k, x.lo[r]) })),
                ),
                (Op::Shl, _) => (each(&|_| zero()), Some(each(&|r| if k == 32 { x.lo[r].clone() } else { format!("vshlq_n_u32::<{}>({})", k - 32, x.lo[r]) }))),
                (_, false) if k < 32 => (
                    each(&|r| if x.hi.is_some() { format!("vorrq_u32(vshrq_n_u32::<{k}>({}), vshlq_n_u32::<{}>({}))", x.lo[r], 32 - k, hi(r)) } else { format!("vshrq_n_u32::<{k}>({})", x.lo[r]) }),
                    x.hi.as_ref().map(|v| v.iter().map(|e| format!("vshrq_n_u32::<{k}>({e})")).collect()),
                ),
                (_, false) => (each(&|r| if k == 32 { hi(r) } else { format!("vshrq_n_u32::<{}>({})", k - 32, hi(r)) }), None),
                (_, true) if k < 32 => (each(&|r| format!("vorrq_u32(vshrq_n_u32::<{k}>({}), vshlq_n_u32::<{}>({}))", x.lo[r], 32 - k, hi(r))), Some(each(&|r| sr(&hi(r), k)))),
                (_, true) => (each(&|r| if k == 32 { hi(r) } else { sr(&hi(r), k - 32) }), Some(each(&|r| sr(&hi(r), 31)))),
            }
        } else {
            // Each lane's count as a signed 32-bit lane.
            let c = match b {
                V::S(c, cm) => {
                    let t = self.tmp();
                    self.line(format!("let {t} = vdupq_n_s32((({}) & 63) as i32);", conv(c, *cm, M::U32)));
                    (0..p).map(|_| t.clone()).collect::<Vec<_>>()
                }
                _ => {
                    let y = self.lanes(b, M::U32)?;
                    let t = self.map(|r| format!("vandq_u32({y}[{r}], vdupq_n_u32(63))"));
                    (0..p).map(|r| format!("vreinterpretq_s32_u32({t}[{r}])")).collect()
                }
            };
            let less = |r: usize, d: i32| format!("vsubq_s32({}, vdupq_n_s32({d}))", c[r]);
            let neg = |r: usize| format!("vnegq_s32({})", c[r]);
            let from = |r: usize, d: i32| format!("vsubq_s32(vdupq_n_s32({d}), {})", c[r]);
            match (op, s) {
                (Op::Shl, _) => (
                    each(&|r| format!("vshlq_u32({}, {})", x.lo[r], c[r])),
                    Some(each(&|r| {
                        let up = format!("vshlq_u32({}, {})", x.lo[r], less(r, 32));
                        if x.hi.is_some() { format!("vorrq_u32(vshlq_u32({}, {}), {up})", hi(r), c[r]) } else { up }
                    })),
                ),
                (_, false) => (
                    each(&|r| {
                        let down = format!("vshlq_u32({}, {})", x.lo[r], neg(r));
                        if x.hi.is_some() { format!("vorrq_u32({down}, vshlq_u32({}, {}))", hi(r), from(r, 32)) } else { down }
                    }),
                    x.hi.as_ref().map(|v| (0..p).map(|r| format!("vshlq_u32({}, {})", v[r], neg(r))).collect()),
                ),
                (_, true) => {
                    let big = self.map(|r| format!("vcgeq_s32({}, vdupq_n_s32(32))", c[r as usize]));
                    let si = |e: &str, k: &str| format!("vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32({e}), {k}))");
                    (
                        each(&|r| format!("vbslq_u32({big}[{r}], {}, vorrq_u32(vshlq_u32({}, {}), vshlq_u32({}, {})))", si(&hi(r), &from(r, 32)), x.lo[r], neg(r), hi(r), from(r, 32))),
                        Some(each(&|r| si(&hi(r), &neg(r)))),
                    )
                }
            }
        };
        Ok(self.of_halves(H { lo, hi: h }, m))
    }

    /// A division of lanes: each lane's own (NEON has none of integers); a lane whose divisor is 0 gets 0, as one
    /// that does not run may hold one.
    fn div(&mut self, op: Op, m: M, a: &V, b: &V) -> R<V> {
        let ln = self.l;
        // Unsigned by a power of two the program names: a shift, or a mask of the bits below it.
        if !m.signed()
            && let V::S(c, _) = b
            && let Some(k) = konst(c).filter(|k| k.is_power_of_two())
        {
            let x = self.lanes(a, m)?;
            return Ok(V::L(
                if op == Op::Div {
                    self.map(|r| format!("vshlq_u32({x}[{r}], vdupq_n_s32(-{}))", k.trailing_zeros()))
                } else {
                    self.map(|r| format!("vandq_u32({x}[{r}], vdupq_n_u32({}u32))", k - 1))
                },
                m,
            ));
        }
        let (x, y) = (self.lanes(a, m)?, self.lanes(b, m)?);
        let t = self.tmp();
        let (w, p) = (self.w, self.p);
        let st = if m.signed() { "i32" } else { "u32" };
        let f = if op == Op::Div { "checked_div" } else { "checked_rem" };
        self.line(format!("let mut {t}x = [0u32; {w}];"));
        self.line(format!("let mut {t}y = [0u32; {w}];"));
        self.line(format!("for r in 0..{p} {{ vst1q_u32({t}x.as_mut_ptr().add({rl} * r), {x}[r]); vst1q_u32({t}y.as_mut_ptr().add({rl} * r), {y}[r]); }}", rl = ln));
        self.line(format!("for j in 0..{w} {{ {t}x[j] = ({t}x[j] as {st}).{f}({t}y[j] as {st}).unwrap_or(0) as u32; }}"));
        Ok(V::L(self.map(|r| format!("vld1q_u32({t}x.as_ptr().add({}))", ln * r)), m))
    }

    /// 32-bit lanes `l` as `to`, of 4 bytes or fewer: a narrower type's bits, zero- or sign-extended in its lane.
    fn narrowed(&mut self, l: String, to: M) -> V {
        let b = to.bytes();
        if b >= 4 {
            return V::L(l, to);
        }
        let s = 32 - 8 * b;
        V::L(
            if to.signed() {
                self.map(|r| format!("vreinterpretq_u32_s32(vshrq_n_s32::<{s}>(vreinterpretq_s32_u32(vshlq_n_u32::<{s}>({l}[{r}]))))"))
            } else {
                self.map(|r| format!("vandq_u32({l}[{r}], vdupq_n_u32({}))", (1u64 << (8 * b)) - 1))
            },
            to,
        )
    }

    fn cast(&mut self, a: V, from: M, to: M) -> R<V> {
        if from.is_agg() || to.is_agg() {
            return Ok(a);
        }
        Ok(match a {
            // An integer as a pointer: an offset, an integer still (`u64`).
            V::S(s, sm) if to == M::PTR && sm != M::PTR => {
                let s = match konst(&s) { Some(c) => literal(M::U64, u64::from(c))?, None => conv(&s, sm, M::U64) };
                V::S(s, M::U64)
            }
            // A constant's: the constant (a dimension's position, a scale stay literals).
            V::S(s, sm) if sm != M::B && !sm.float() && !to.float() && to != M::B && konst(&s).is_some_and(|c| !sm.signed() || (c as i32) >= 0) => {
                V::S(literal(to, u64::from(konst(&s).unwrap()))?, to)
            }
            V::S(s, sm) => {
                if to == M::B {
                    V::S(truth(&s, sm), M::B)
                } else {
                    V::S(conv(&s, sm, to), to)
                }
            }
            // A comparison's 0 or 1 and its truth: the mask, either way.
            V::K(k) if to == M::B || from == M::B || to.bytes() == 4 => V::K(k),
            c @ V::Cmp { .. } if to == M::B || from == M::B || to.bytes() == 4 => c,
            V::K(k) if wide(to) => V::Z(self.lanes(&V::K(k), M::U32)?),
            // As a narrower integer: its 0 or 1, in 32-bit lanes (as a narrower one's are held).
            V::K(k) if matches!(to.bytes(), 1 | 2) && !to.float() => V::L(self.lanes(&V::K(k), M::U32)?, to),
            c @ V::Cmp { .. } if matches!(to.bytes(), 1 | 2) && !to.float() => V::L(self.lanes(&c, M::U32)?, to),
            V::K(_) => return err(format!("a mask as {to:?}")),
            // 64-bit lanes: as other 64 bits, the same; as 32 or fewer, each lane's low half; as a truth, whether
            // any bit of either half is set.
            V::L(l, _) if wide(from) && wide(to) => V::L(l, to),
            V::Z(l) if wide(to) => V::Z(l),
            V::L(l, _) if wide(from) && to == M::B => {
                let p = self.p;
                V::K(self.map(|r| format!("vtstq_u32(vorrq_u32({l}[{r}], {l}[{}]), vorrq_u32({l}[{r}], {l}[{}]))", p + r, p + r)))
            }
            V::Z(l) if to == M::B => V::K(self.map(|r| format!("vtstq_u32({l}[{r}], {l}[{r}])"))),
            V::L(l, _) if wide(from) && to.bytes() <= 4 => {
                let lo = self.map(|r| format!("{l}[{r}]"));
                self.narrowed(lo, to)
            }
            V::Z(l) if to.bytes() <= 4 => self.narrowed(l, to),
            V::At { .. } if wide(from) && wide(to) => a,
            V::At { .. } if to.bytes() <= 4 => {
                let h = self.halves(&a, M::U64)?;
                let lo = self.map(|r| h.lo[r as usize].clone());
                self.narrowed(lo, to)
            }
            // Widened from a signed one of 32 bits or fewer (held sign-extended in 32): of more than two registers,
            // the prelude's (`sx64`).
            V::L(l, _) if wide(to) && from.bytes() <= 4 && from.signed() && self.rolled() => {
                self.wide_op(format!("a {} of each lane sign-extended to {}", scalar(from).unwrap_or("value"), scalar(to).unwrap_or("value")));
                let t = self.tmp();
                self.line(format!("let {t} = sx64({l});"));
                V::L(t, to)
            }
            V::L(..) if wide(to) && from.bytes() == 4 && from.signed() => {
                self.wide_op(format!("a {} of each lane sign-extended to {}", scalar(from).unwrap_or("value"), scalar(to).unwrap_or("value")));
                let h = self.halves(&a, from)?;
                self.of_halves(h, to)
            }
            // A narrower signed one's: held sign-extended in 32 bits, widened as an `i32` is.
            V::L(l, _) if wide(to) && matches!(from.bytes(), 1 | 2) && from.signed() => {
                self.wide_op(format!("a {} of each lane sign-extended to {}", scalar(from).unwrap_or("value"), scalar(to).unwrap_or("value")));
                let h = self.halves(&V::L(l, M::I32), M::I32)?;
                self.of_halves(h, to)
            }
            V::L(l, _) if to == M::B => V::K(self.map(|r| format!("vtstq_u32({l}[{r}], {l}[{r}])"))),
            V::L(l, _) if (from == M::F32 || to == M::F32) && from != to && from.bytes() <= 4 && to.bytes() <= 4 => {
                let (w, p) = (self.w, self.p);
                let (xa, out) = (self.tmp(), self.tmp());
                self.line(format!("let {xa} = core::mem::transmute::<[uint32x4_t; {p}], [u32; {w}]>({l});"));
                self.line(format!("let mut {out} = [0u32; {w}];"));
                let body = if to == M::F32 {
                    if from.signed() {
                        format!("(({xa}[j] as i32) as f32).to_bits()")
                    } else {
                        format!("({xa}[j] as f32).to_bits()")
                    }
                } else if to.signed() {
                    format!("(f32::from_bits({xa}[j]) as i32) as u32")
                } else {
                    format!("f32::from_bits({xa}[j]) as u32")
                };
                self.line(format!("for j in 0..{w} {{ {out}[j] = {body}; }}"));
                let r = self.tmp();
                self.line(format!("let {r} = core::mem::transmute::<[u32; {w}], [uint32x4_t; {p}]>({out});"));
                if to.bytes() < 4 { self.narrowed(r, to) } else { V::L(r, to) }
            }
            V::L(l, _) if to.bytes() <= 4 && from.bytes() == 4 => self.narrowed(l, to),
            V::L(l, _) if to.bytes() == 4 && from.bytes() < 4 => V::L(l, to),
            V::Iota(f, _) if to.bytes() == 4 => V::Iota(f, to),
            V::Lin(f, s) if to.bytes() == 4 && to != M::B && !to.float() => V::Lin(f, s),
            // A lane's 32-bit index widened: an offset, scaled 1 so far.
            V::L(..) | V::Iota(..) | V::Lin(..) if to.bytes() == 8 && from.bytes() == 4 && !from.signed() => V::At { base: String::new(), idx: Box::new(a), scale: 1 },
            // A narrower unsigned one's: its lanes hold it zero-extended, a 32-bit lane's the same.
            V::L(l, _) if to.bytes() == 8 && from.bytes() < 4 && !from.signed() && from != M::B => V::At { base: String::new(), idx: Box::new(V::L(l, M::U32)), scale: 1 },
            // Otherwise, lanes `first + j * stride` as each lane's.
            V::Lin(..) => {
                let l = self.lanes(&a, M::U32)?;
                return self.cast(V::L(l, from), from, to);
            }
            a => return err(format!("{a:?} from {from:?} to {to:?}")),
        })
    }

    /// Value `x` of `m`, one value in the lanes of `cx` that run (the tape's level) but held as each lane's: the
    /// first running lane's, as a scalar expression.
    fn one_of(&mut self, x: &V, m: M, cx: &Cx) -> R<String> {
        if let V::S(s, xm) = x {
            return Ok(conv(s, *xm, m));
        }
        let first = if cx.full {
            "0usize".to_string()
        } else {
            let t = self.tmp();
            self.line(format!("let {t} = (bits(&{}).trailing_zeros() as usize).min({});", cx.cur, self.w - 1));
            t
        };
        let first = first.as_str();
        let V::S(e, em) = self.lane_of(x)? else { return err("a value at its first lane") };
        let t = self.tmp();
        self.line(format!("let {t} = {{ let j = {first}; {} }};", conv(&e, em, m)));
        Ok(t)
    }

    /// SIMD group operation `b` (of `m`) on `args`, the group the chunk's `W` lanes (`one`), in the lanes that run:
    /// a ballot their bits where the argument holds; a reduction theirs folded (one value); a shuffle each lane's
    /// read of its source lane's value, 0 where that lane does not run (its own, past the group's ends, for `up`
    /// and `down`), as the vector tape's interpreter has it.
    fn sg_op(&mut self, b: Builtin, m: M, args: &[V], cx: &Cx) -> R<V> {
        let w = self.w;
        let p = self.p;
        // The running lanes' bits.
        let on = if cx.full {
            format!("{}u32", if w == 32 { u32::MAX } else { (1u32 << w) - 1 })
        } else {
            let t = self.tmp();
            self.line(format!("let {t} = bits(&{});", cx.cur));
            t
        };
        if b == Builtin::SubGroupBallot {
            let k = self.mask(&args[0])?;
            let t = self.tmp();
            self.line(format!("let {t} = bits(&{k}) & {on};"));
            return Ok(V::S(t, M::U32));
        }
        let wide = wide(m);
        if wide && !matches!(args[0], V::S(..)) {
            self.wide_op(format!("{b:?} of each lane's 64-bit {}", scalar(m).unwrap_or("value")));
        }
        let (regs, n) = if wide { (2 * p, 2 * w) } else { (p, w) };
        // A value of one lane's: the same in every lane.
        if let V::S(x, xm) = &args[0]
            && matches!(b, Builtin::SubGroupReduceMin | Builtin::SubGroupReduceMax)
        {
            return Ok(V::S(conv(x, *xm, m), m));
        }
        let l = self.lanes(&args[0], m)?;
        let xa = self.tmp();
        self.line(format!("let {xa} = core::mem::transmute::<[uint32x4_t; {regs}], [u32; {n}]>({l});"));
        let lane = |j: &str| if wide { format!("(({xa}[{w} + {j}] as u64) << 32 | {xa}[{j}] as u64)") } else { format!("{xa}[{j}]") };
        let ty = if wide { "u64" } else { "u32" };
        match b {
            Builtin::SubGroupReduceAdd | Builtin::SubGroupReduceMin | Builtin::SubGroupReduceMax => {
                let st = if m.float() {
                    return err(format!("{b:?} of {m:?}"));
                } else if m.signed() {
                    if wide { "i64" } else { "i32" }
                } else {
                    ty
                };
                let (init, f) = match b {
                    Builtin::SubGroupReduceAdd => ("0".to_string(), "r.wrapping_add(x)"),
                    Builtin::SubGroupReduceMin => (format!("{st}::MAX"), "r.min(x)"),
                    _ => (format!("{st}::MIN"), "r.max(x)"),
                };
                let t = self.tmp();
                self.line(format!("let mut {t}: {st} = {init};"));
                self.line(format!("for j in 0..{w} {{ if ({on} >> j) & 1 != 0 {{ let (r, x) = ({t}, {} as {st}); {t} = {f}; }} }}", lane("j")));
                Ok(V::S(format!("({t} as {})", scalar(m)?), m))
            }
            _ => {
                let i = self.lanes(&args[1], M::U32)?;
                let ia = self.tmp();
                self.line(format!("let {ia} = core::mem::transmute::<[uint32x4_t; {p}], [u32; {w}]>({i});"));
                let (src, keep) = match b {
                    Builtin::SubGroupShuffle => (format!("Some({ia}[j] as usize & {})", w - 1), false),
                    Builtin::SubGroupShuffleXor => (format!("Some((j ^ {ia}[j] as usize) & {})", w - 1), false),
                    Builtin::SubGroupShuffleUp => (format!("(j as usize).checked_sub({ia}[j] as usize)"), true),
                    _ => (format!("Some(j + {ia}[j] as usize).filter(|&s| s < {w})"), true),
                };
                let out = self.tmp();
                self.line(format!("let mut {out} = [0u32; {n}];"));
                let other = if keep { lane("j") } else { "0".into() };
                let put = if wide { format!("{out}[j] = v as u32; {out}[{w} + j] = (v >> 32) as u32;") } else { format!("{out}[j] = v;") };
                self.line(format!(
                    "for j in 0..{w} {{ let v: {ty} = match {src} {{ Some(s) if ({on} >> s) & 1 != 0 => {}, Some(_) if !{keep} => 0, _ => {other} }}; {put} }}",
                    lane("s")
                ));
                let r = self.tmp();
                self.line(format!("let {r} = core::mem::transmute::<[u32; {n}], [uint32x4_t; {regs}]>({out});"));
                Ok(V::L(r, m))
            }
        }
    }

    /// `x` as each lane's `m` (a uniform value in every lane, a thread id's lanes made).
    fn lanes(&mut self, x: &V, m: M) -> R<String> {
        // Lanes of a value that does not change, made once in their block.
        let key = match x {
            V::Iota(f, _) => Some(format!("iota {f}")),
            V::S(s, _) if konst(s).is_some() || self.hoisted.values().any(|h| h == s) => Some(format!("dup {s}")),
            _ => None,
        }
        .map(|k| if wide(m) { format!("wide {k}") } else { k });
        if let Some(k) = &key
            && let Some(e) = self.memo.iter().find(|e| &e.0 == k)
        {
            return Ok(e.1.clone());
        }
        let l = if wide(m) { self.lanes64(x, m)? } else { self.lanes_of(x, m)? };
        if let Some(k) = key {
            let d = self.ind;
            self.memo.push((k, l.clone(), d));
        }
        Ok(l)
    }

    /// `x` as each lane's 64-bit `m`: its halves' `[uint32x4_t; 2P]`.
    fn lanes64(&mut self, x: &V, m: M) -> R<String> {
        if let V::L(l, lm) = x
            && wide(*lm)
        {
            return Ok(l.clone());
        }
        // One value's: its halves' splats.
        if self.rolled()
            && let V::S(s, sm) = x
        {
            let v = if *sm == M::B { format!("if {s} {{ 1u64 }} else {{ 0 }}") } else { conv(s, *sm, M::U64) };
            let t = self.tmp();
            self.line(format!("let {t} = splat64({v});"));
            return Ok(t);
        }
        let h = self.halves(x, m)?;
        let hi = h.hi.unwrap_or_else(|| vec!["vdupq_n_u32(0)".into(); self.p as usize]);
        let t = self.tmp();
        if self.rolled() {
            let (lo, hi) = (self.regs_expr(&h.lo), self.regs_expr(&hi));
            self.line(format!("let {t} = cat_w({lo}, {hi});"));
            return Ok(t);
        }
        self.line(format!("let {t}: [uint32x4_t; {}] = [{}, {}];", 2 * self.p, h.lo.join(", "), hi.join(", ")));
        Ok(t)
    }

    fn lanes_of(&mut self, x: &V, m: M) -> R<String> {
        Ok(match x {
            // 64-bit lanes as 32: each lane's low half.
            V::L(l, lm) if wide(*lm) => {
                let l = l.clone();
                self.wide.insert(l.clone());
                self.map(|r| format!("{l}[{r}]"))
            }
            V::Z(l) => l.clone(),
            V::At { .. } => {
                let h = self.halves(x, M::U64)?;
                self.map(|r| h.lo[r as usize].clone())
            }
            V::L(l, _) => l.clone(),
            V::S(s, sm) => {
                let e = if *sm == M::B {
                    format!("if {s} {{ 1 }} else {{ 0 }}")
                } else if *sm == M::F32 {
                    format!("({s}).to_bits()")
                } else {
                    conv(s, *sm, M::U32)
                };
                let t = self.tmp();
                self.line(format!("let {t} = [vdupq_n_u32({e}); {}];", self.p));
                t
            }
            V::Iota(f, _) if self.rolled() => {
                let t = self.tmp();
                self.line(format!("let {t} = iota({f});"));
                t
            }
            V::Iota(f, _) => {
                let f = f.clone();
                self.map(|r| format!("vaddq_u32(vdupq_n_u32({f}), vld1q_u32(LANE[{r}].as_ptr()))"))
            }
            V::Lin(f, s) => {
                let (f, s) = (f.clone(), s.clone());
                self.map(|r| format!("vmlaq_u32(vdupq_n_u32({f}), vld1q_u32(LANE[{r}].as_ptr()), vdupq_n_u32({s}))"))
            }
            V::Cmp { .. } => {
                let k = self.mask(x)?;
                self.map(|r| format!("vshrq_n_u32::<31>({k}[{r}])"))
            }
            // A comparison's 0 or 1.
            V::K(k) => {
                let k = k.clone();
                self.map(|r| format!("vshrq_n_u32::<31>({k}[{r}])"))
            }
            x => return err(format!("{x:?} as lanes of {m:?}")),
        })
    }

    /// `x`'s truth in each lane, as a mask. That of consecutive lanes' id equal to one value is of one lane at most
    /// (`one_lane`).
    fn mask(&mut self, x: &V) -> R<String> {
        let k = self.mask_of(x)?;
        if matches!(x, V::Cmp { op: Op::Eq, .. }) {
            self.one_lane.insert(k.clone());
        }
        Ok(k)
    }

    fn mask_of(&mut self, x: &V) -> R<String> {
        Ok(match x {
            V::K(k) => k.clone(),
            V::Cmp { op, first, y } => {
                let l = self.lanes(&V::Iota(first.clone(), M::U32), M::U32)?;
                let yl = self.lanes(&V::S(y.clone(), M::U32), M::U32)?;
                let f = match op {
                    Op::Eq => "vceqq_u32",
                    Op::Lt => "vcltq_u32",
                    Op::Le => "vcleq_u32",
                    Op::Gt => "vcgtq_u32",
                    Op::Ge => "vcgeq_u32",
                    _ => "",
                };
                if f.is_empty() {
                    self.map(|r| format!("vcneq_u32({l}[{r}], {yl}[{r}])"))
                } else {
                    self.map(|r| format!("{f}({l}[{r}], {yl}[{r}])"))
                }
            }
            V::S(s, sm) => {
                let t = self.tmp();
                self.line(format!("let {t} = [vdupq_n_u32(if {} {{ u32::MAX }} else {{ 0 }}); {}];", truth(s, *sm), self.p));
                t
            }
            // A 64-bit value's: whether either half has a bit set.
            V::L(l, lm) if wide(*lm) => {
                let (l, p) = (l.clone(), self.p);
                self.map(|r| format!("vtstq_u32(vorrq_u32({l}[{r}], {l}[{}]), vorrq_u32({l}[{r}], {l}[{}]))", p + r, p + r))
            }
            x => {
                let l = self.lanes(x, M::U32)?;
                self.map(|r| format!("vtstq_u32({l}[{r}], {l}[{r}])"))
            }
        })
    }

    /// A load of `m` at `a` in the lanes of `cx` that run.
    fn load(&mut self, m: M, a: &V, cx: &Cx) -> R<V> {
        let r = self.load_at(m, a, cx);
        self.accessed(a, m, cx);
        if let Ok(V::L(_, lm)) = &r
            && wide(*lm)
        {
            self.wide_op(format!("a load of each lane's 64-bit {}", scalar(m).unwrap_or("value")));
        }
        r
    }

    fn load_at(&mut self, m: M, a: &V, cx: &Cx) -> R<V> {
        let ln = self.l;
        match a {
            V::S(s, _) => Ok(V::S(format!("({s} as *const {}).read_unaligned()", scalar(m)?), m)),
            V::At { base, idx, scale } if m.bytes() == 4 && *scale == 4 => {
                let cur = cx.cur.clone();
                match &**idx {
                    // Consecutive: a register's 4 lanes at once where all run, else a gather of their indexes.
                    V::Iota(first, _) if cx.full => {
                        let q = self.tmp();
                        self.line(format!("let {q} = ({base} as *const u32).add(({first}) as usize);"));
                        Ok(V::L(self.map(|r| format!("vld1q_u32({q}.add({}))", ln * r)), m))
                    }
                    V::Iota(first, _) => {
                        let first = first.clone();
                        let t = self.tmp();
                        self.line(format!("let mut {t}: [uint32x4_t; {}];", self.p));
                        self.line(format!("if {} {{", self.all(&cur)));
                        self.ind += 1;
                        let q = self.tmp();
                        self.line(format!("let {q} = ({base} as *const u32).add(({first}) as usize);"));
                        let parts: Vec<String> = (0..self.p).map(|r| format!("vld1q_u32({q}.add({}))", ln * r)).collect();
                        self.line(format!("{t} = [{}];", parts.join(", ")));
                        self.ind -= 1;
                        self.line("} else {");
                        self.ind += 1;
                        let l = self.lanes(&V::Iota(first, M::U32), M::U32)?;
                        let g = self.gather(base, &l, &cur);
                        self.line(format!("{t} = {g};"));
                        self.ind -= 1;
                        self.line("}");
                        Ok(V::L(t, m))
                    }
                    // Lanes a stride apart: each lane's at its step from the first's.
                    i @ V::Lin(f, s) => {
                        let (base, i) = (base.clone(), i.clone());
                        let g = self.strided(m, &base, Stride { first: f, stride: s, scale: 4 }, cx, |me| {
                            let l = me.lanes(&i, M::U32)?;
                            Ok(if cx.full { me.gather_all(&base, &l) } else { me.gather(&base, &l, &cur) })
                        })?;
                        Ok(V::L(g, m))
                    }
                    i => {
                        let l = self.lanes(i, M::U32)?;
                        let g = if cx.full { self.gather_all(base, &l) } else { self.gather(base, &l, &cur) };
                        Ok(V::L(g, m))
                    }
                }
            }
            V::At { base, idx, scale } if matches!(m.bytes(), 1 | 2 | 4 | 8) => self.load_elems(m, &base.clone(), &idx.clone(), *scale, cx),
            // Each lane's address: a load of each. A lane that does not run reads a running one's address (some lane
            // of `cur` runs wherever a statement does), as a gather's: its own may be anything.
            a @ (V::L(..) | V::Z(..)) if matches!(a, V::Z(..)) || matches!(a, V::L(_, am) if wide(*am)) => {
                let (p, w) = (self.p, self.w);
                let addr = self.addrs(a, cx)?;
                let t = self.tmp();
                self.line(format!("let mut {t}: [uint32x4_t; {}] = {};", if wide(m) { 2 * p } else { p }, self.zeros_of(m)));
                if self.rolled() {
                    self.load_lanes(&t, m, &format!("({addr}[j] as *const u8)"))?;
                    return Ok(V::L(t, m));
                }
                for j in 0..w {
                    let (r, q) = (j / ln, j % ln);
                    if wide(m) {
                        self.line(format!("{{ let v = ({addr}[{j}] as *const u64).read_unaligned(); {t}[{r}] = vsetq_lane_u32::<{q}>(v as u32, {t}[{r}]); {t}[{}] = vsetq_lane_u32::<{q}>((v >> 32) as u32, {t}[{}]); }}", p + r, p + r));
                    } else {
                        self.line(format!("{t}[{r}] = vsetq_lane_u32::<{q}>(({addr}[{j}] as *const {}).read_unaligned() as u32, {t}[{r}]);", scalar(m)?));
                    }
                }
                Ok(V::L(t, m))
            }
            a => err(format!("a load of {m:?} at {a:?}")),
        }
    }

    /// Each lane's address of `a` (64-bit lanes) as a `[usize; W]`. A lane that does not run has the first running
    /// one's (some lane of `cx` runs wherever a statement does), as a gather's: its own may be anything. Made once
    /// for a value in its block (`memo`): a variable's where it is set (`assign`), which every read of it in that
    /// block reads, under the lanes there or fewer.
    fn addrs(&mut self, a: &V, cx: &Cx) -> R<String> {
        let key = match a {
            V::L(n, _) => Some(format!("addr {n}")),
            _ => None,
        };
        if let Some(k) = &key
            && let Some(e) = self.memo.iter().find(|e| &e.0 == k)
        {
            return Ok(e.1.clone());
        }
        let (p, w) = (self.p, self.w);
        if self.rolled() {
            let e = self.wide_expr(a, M::U64)?;
            let k = if cx.full { self.ones() } else { cx.cur.clone() };
            let addr = self.tmp();
            self.line(format!("let {addr} = addrs_w({e}, {k});"));
            if let Some(k) = key {
                let d = self.ind;
                self.memo.push((k, addr.clone(), d));
            }
            return Ok(addr);
        }
        let h = self.named(a, M::U64)?;
        let lanes = |hs: &[String]| hs.join(", ");
        let (lo, hi) = (self.tmp(), self.tmp());
        self.line(format!("let {lo} = core::mem::transmute::<[uint32x4_t; {p}], [u32; {w}]>([{}]);", lanes(&h.lo)));
        match &h.hi {
            Some(hs) => self.line(format!("let {hi} = core::mem::transmute::<[uint32x4_t; {p}], [u32; {w}]>([{}]);", lanes(hs))),
            None => self.line(format!("let {hi} = [0u32; {w}];")),
        }
        let addr = self.tmp();
        // Of more than 8 lanes: a loop over them (`from_fn`), not each lane's text.
        if self.rolled() {
            let j = if cx.full {
                "j".to_string()
            } else {
                let (b, f) = (self.tmp(), self.tmp());
                self.line(format!("let {b} = bits(&{});", cx.cur));
                self.line(format!("let {f} = {b}.trailing_zeros() as usize % {w};"));
                format!("(if {b} >> j & 1 != 0 {{ j }} else {{ {f} }})")
            };
            // None running: `NO_LANE`'s zeros (`addrs`).
            let none = if cx.full { String::new() } else { format!("if bits(&{}) == 0 {{ return NO_LANE.as_ptr() as usize; }} ", cx.cur) };
            self.line(format!("let {addr}: [usize; {w}] = core::array::from_fn(|j| {{ {none}let j = {j}; (({hi}[j] as u64) << 32 | {lo}[j] as u64) as usize }});"));
        } else if cx.full {
            let at = (0..w).map(|j| format!("(({hi}[{j}] as u64) << 32 | {lo}[{j}] as u64) as usize")).collect::<Vec<_>>().join(", ");
            self.line(format!("let {addr}: [usize; {w}] = [{at}];"));
        } else {
            let (b, f) = (self.tmp(), self.tmp());
            self.line(format!("let {b} = bits(&{});", cx.cur));
            self.line(format!("let {f} = {b}.trailing_zeros() as usize % {w};"));
            // A lane that does not run: the first running one's address (its halves' select, before the pair); none
            // running (a block entered under a uniform branch none of its lanes takes), `NO_LANE`'s zeros.
            let at = (0..w).map(|j| format!("{{ let j = if {b} >> {j} & 1 != 0 {{ {j} }} else {{ {f} }}; (({hi}[j] as u64) << 32 | {lo}[j] as u64) as usize }}")).collect::<Vec<_>>().join(", ");
            self.line(format!("let {addr}: [usize; {w}] = if {b} == 0 {{ [NO_LANE.as_ptr() as usize; {w}] }} else {{ [{at}] }};"));
        }
        if let Some(k) = key {
            let d = self.ind;
            self.memo.push((k, addr.clone(), d));
        }
        Ok(addr)
    }

    /// Each lane's `m` at `base` plus its index `first + j * stride` times `scale` (lane `j`'s), in a register's lanes
    /// one load each at a step of the stride's bytes, where every lane of `cx` runs and no lane's index wraps (as the
    /// program finds them); else `other`'s (each lane's index).
    fn strided(&mut self, m: M, base: &str, Stride { first, stride, scale }: Stride<'_>, cx: &Cx, other: impl FnOnce(&mut Self) -> R<String>) -> R<String> {
        let (e, p, w) = (m.bytes(), self.p, self.w);
        let n = if e == 8 { 2 * p } else { p };
        let t = self.tmp();
        let all = if cx.full { String::new() } else { format!(" && {}", self.all(&cx.cur)) };
        self.line(format!("let mut {t}: [uint32x4_t; {n}] = [vdupq_n_u32(0); {n}];"));
        self.line(format!("if (({first}) as u64) + {} * (({stride}) as u64) <= u32::MAX as u64{all} {{", w - 1));
        self.ind += 1;
        let (q, st) = (self.tmp(), self.tmp());
        self.line(format!("let {q} = ({base} as *const u8).add((({first}) as usize) * {scale});"));
        self.line(format!("let {st} = (({stride}) as usize) * {scale};"));
        let ut = ["u8", "u16", "", "u32", "", "", "", "u64"][e as usize - 1];
        let rolled = self.rolled();
        if rolled {
            self.load_lanes(&t, m, &format!("{q}.add(j * {st})"))?;
        }
        for j in (0..w).filter(|_| !rolled) {
            let (r, l) = (j / self.l, j % self.l);
            let a = format!("{q}.add({j} * {st})");
            match (e, m.signed()) {
                (4, _) => self.line(format!("{t}[{r}] = vld1q_lane_u32::<{l}>({a} as *const u32, {t}[{r}]);")),
                (8, _) => self.line(format!("{{ let v = ({a} as *const u64).read_unaligned(); {t}[{r}] = vsetq_lane_u32::<{l}>(v as u32, {t}[{r}]); {t}[{}] = vsetq_lane_u32::<{l}>((v >> 32) as u32, {t}[{}]); }}", p + r, p + r)),
                (1, true) => self.line(format!("{t}[{r}] = vsetq_lane_u32::<{l}>(({a} as *const i8).read() as i32 as u32, {t}[{r}]);")),
                (2, true) => self.line(format!("{t}[{r}] = vsetq_lane_u32::<{l}>(({a} as *const i16).read_unaligned() as i32 as u32, {t}[{r}]);")),
                _ => self.line(format!("{t}[{r}] = vsetq_lane_u32::<{l}>(({a} as *const {ut}).read_unaligned() as u32, {t}[{r}]);")),
            }
        }
        self.ind -= 1;
        self.line("} else {");
        self.ind += 1;
        let g = other(self)?;
        self.line(format!("{t} = {g};"));
        self.ind -= 1;
        self.line("}");
        Ok(t)
    }

    /// Each lane's `u32` at `base` plus its index `l` times 4, every lane running.
    fn gather_all(&mut self, base: &str, l: &str) -> String {
        let b = self.tmp();
        self.line(format!("let {b} = {base} as *const u32;"));
        let t = self.tmp();
        self.line(format!("let mut {t}: [uint32x4_t; {}] = {};", self.p, self.zeros()));
        if self.rolled() {
            let ia = self.lane_words(l, self.p);
            self.load_lanes(&t, M::U32, &format!("{b}.add({ia}[j] as usize)")).expect("a u32's lanes");
            return t;
        }
        for j in 0..self.w {
            let (r, q) = (j / self.l, j % self.l);
            self.line(format!("{t}[{r}] = vld1q_lane_u32::<{q}>({b}.add(vgetq_lane_u32::<{q}>({l}[{r}]) as usize), {t}[{r}]);"));
        }
        t
    }

    /// Each lane's `u32` at `base` plus its index `l` times 4, without a branch: a lane that does not run (in
    /// `cur`) loads a running one's element (the largest index of those), as some lane of `cur` runs wherever a
    /// statement does (each is under a test that any does).
    fn gather(&mut self, base: &str, l: &str, cur: &str) -> String {
        // A lane's own element, where every lane's is valid: its address for a lane that does not run.
        if let Some(k) = root(base)
            && self.is_valid(k)
        {
            let own = self.lanes(&V::Iota(GID.into(), M::U32), M::U32).unwrap_or_default();
            let ix = self.map(|r| format!("vbslq_u32({cur}[{r}], {l}[{r}], {own}[{r}])"));
            return self.gather_all(base, &ix);
        }
        self.risky = true;
        let ix = self.ix_on(cur, l);
        let b = self.tmp();
        self.line(format!("let {b} = {base} as *const u32;"));
        let t = self.tmp();
        self.line(format!("let mut {t}: [uint32x4_t; {}] = {};", self.p, self.zeros()));
        if self.rolled() {
            let ia = self.lane_words(&ix, self.p);
            self.load_lanes(&t, M::U32, &format!("{b}.add({ia}[j] as usize)")).expect("a u32's lanes");
            return t;
        }
        for j in 0..self.w {
            let (r, q) = (j / self.l, j % self.l);
            self.line(format!("{t}[{r}] = vld1q_lane_u32::<{q}>({b}.add(vgetq_lane_u32::<{q}>({ix}[{r}]) as usize), {t}[{r}]);"));
        }
        t
    }

    /// A store of `x` (of `m`) at `a` in the lanes of `cx` that run.
    fn store(&mut self, m: M, a: &V, x: &V, cx: &Cx) -> R<()> {
        if wide(m) && matches!(x, V::L(_, xm) if wide(*xm)) {
            self.wide_op(format!("a store of each lane's 64-bit {}", scalar(m).unwrap_or("value")));
        }
        let k = match a {
            V::S(s, _) => root_of(s),
            V::At { base, .. } => root_of(base),
            _ => None,
        };
        let own = self.own(a, m).is_some();
        // The thread's own memory (a structure in memory, `mems`): no buffer's, so no buffer written.
        let base = match a {
            V::S(s, _) => Some(s.as_str()),
            V::At { base, .. } => Some(base.as_str()),
            _ => None,
        };
        if k.is_some() || !base.is_some_and(|b| self.own_memory(b)) {
            self.writes.push((k, own));
        }
        // A lane that does not run writes nothing, not even what is there: another thread may read its element, and
        // a store the program did not make races that read.
        let r = self.store_at(m, a, x, cx);
        self.accessed(a, m, cx);
        r
    }

    fn store_at(&mut self, m: M, a: &V, x: &V, cx: &Cx) -> R<()> {
        match a {
            V::S(s, _) => {
                let x = match x {
                    V::S(e, xm) => conv(e, *xm, m),
                    _ if m.bytes() == 4 => {
                        // Lanes' values at one address: C's threads race there, and any one's value stands. The
                        // last running lane's, as each running lane's in lane order would leave it: one store, where
                        // a lane runs (its mask's bits tested once).
                        let l = self.lanes(x, m)?;
                        let (w, p) = (self.w, self.p);
                        if cx.full {
                            self.line(format!("({s} as *mut u32).write_unaligned(vgetq_lane_u32::<{}>({l}[{}]));", (w - 1) % self.l, (w - 1) / self.l));
                        } else {
                            let b = self.tmp();
                            self.line(format!("let {b} = bits(&{});", cx.cur));
                            self.line(format!("if {b} != 0 {{"));
                            self.line(format!("    let j = 31 - {b}.leading_zeros() as usize;"));
                            self.line(format!("    ({s} as *mut u32).write_unaligned(core::mem::transmute::<[uint32x4_t; {p}], [u32; {w}]>({l})[j]);"));
                            self.line("}");
                        }
                        return Ok(());
                    }
                    // Another size's: the last running lane's, as above.
                    x if matches!(m.bytes(), 1 | 2 | 8) && !m.is_agg() => {
                        let w = self.w;
                        let V::S(xj, xm) = self.lane_of(x)? else { return err("a stored value at a lane") };
                        let (t, xv) = if m == M::B { ("u8".to_string(), format!("({}) as u8", truth(&xj, xm))) } else { (scalar(m)?.to_string(), conv(&xj, xm, m)) };
                        if cx.full {
                            self.line(format!("{{ let j = {}; ({s} as *mut {t}).write_unaligned({xv}); }}", w - 1));
                        } else {
                            let b = self.tmp();
                            self.line(format!("let {b} = bits(&{});", cx.cur));
                            self.line(format!("if {b} != 0 {{ let j = 31 - {b}.leading_zeros() as usize; ({s} as *mut {t}).write_unaligned({xv}); }}"));
                        }
                        return Ok(());
                    }
                    _ => {
                        // An address this pass takes for one value, a call's result a later pass may find each lane's.
                        self.pending.get_or_insert_with(|| "a store of lanes' values at one address".into());
                        return Ok(());
                    }
                };
                // Where lanes are apart, a side runs whether or not a lane takes it (`sides`): one value stored only
                // where some lane does (`sk_group_emit`'s `if (b != 0 && lid == 0) b[at] = ...` wrote through a null
                // `b` in its counting pass).
                if cx.divergent {
                    self.line(format!("if {} {{ ({s} as *mut {}).write_unaligned({x}); }}", self.any(&cx.cur), scalar(m)?));
                } else {
                    self.line(format!("({s} as *mut {}).write_unaligned({x});", scalar(m)?));
                }
                Ok(())
            }
            V::At { base, idx, scale } if m.bytes() == 4 && *scale == 4 => {
                let l = self.lanes(x, m)?;
                let cur = cx.cur.clone();
                match &**idx {
                    V::Iota(first, _) if cx.full => {
                        let q = self.tmp();
                        self.line(format!("let {q} = ({base} as *mut u32).add(({first}) as usize);"));
                        for r in 0..self.p {
                            self.line(format!("vst1q_u32({q}.add({}), {l}[{r}]);", self.l * r));
                        }
                    }
                    // Lanes a stride apart: each lane's word stored from its lane at its step from the first's (a lane
                    // that does not run, to a word of the stack's), where no lane's index wraps; else each lane's.
                    i @ V::Lin(f, s) => {
                        let i = i.clone();
                        self.line(format!("if (({f}) as u64) + {} * (({s}) as u64) <= u32::MAX as u64 {{", self.w - 1));
                        self.ind += 1;
                        let (q, st) = (self.tmp(), self.tmp());
                        self.line(format!("let {q} = ({base} as *mut u32).add(({f}) as usize);"));
                        self.line(format!("let {st} = ({s}) as usize;"));
                        let sink = (!cx.full).then(|| self.tmp());
                        if let Some(sink) = sink.as_ref().filter(|_| !self.rolled()) {
                            self.line(format!("let mut {sink}w = 0u32;"));
                            self.line(format!("let {sink} = core::hint::black_box(&raw mut {sink}w);"));
                        }
                        if self.rolled() {
                            match &sink {
                                Some(_) => self.line(format!("stj_u32({cur}, {l}, |j| {q}.add(j * {st}) as *mut u8);")),
                                None => self.line(format!("stjf_u32({l}, |j| {q}.add(j * {st}) as *mut u8);")),
                            }
                        }
                        for j in 0..if self.rolled() { 0 } else { self.w } {
                            let at = format!("{q}.add({j} * {st})");
                            let at = match &sink {
                                Some(sink) => format!("core::hint::select_unpredictable({}, {at}, {sink})", self.on(&cur, j)),
                                None => at,
                            };
                            self.line(format!("vst1q_lane_u32::<{}>({at}, {l}[{}]);", j % self.l, j / self.l));
                        }
                        self.ind -= 1;
                        self.line("} else {");
                        self.ind += 1;
                        self.scatter4(base, &i, &l, &cur, cx.full)?;
                        self.ind -= 1;
                        self.line("}");
                    }
                    i if cx.full => self.scatter4(base, i, &l, &cur, true)?,
                    V::Iota(first, _) => {
                        let q = self.tmp();
                        self.line(format!("let {q} = ({base} as *mut u32).add(({first}) as usize);"));
                        self.line(format!("if {} {{", self.all(&cur)));
                        self.ind += 1;
                        for r in 0..self.p {
                            self.line(format!("vst1q_u32({q}.add({}), {l}[{r}]);", self.l * r));
                        }
                        self.ind -= 1;
                        self.line("} else {");
                        self.ind += 1;
                        // Each lane's element, or (a lane that does not run) a word of the stack's: no branch.
                        // (its address opaque, so the compiler keeps the select and does not branch instead).
                        if self.rolled() {
                            self.line(format!("stj_u32({cur}, {l}, |j| {q}.add(j) as *mut u8);"));
                            self.ind -= 1;
                            self.line("}");
                            return Ok(());
                        }
                        let sink = self.tmp();
                        self.line(format!("let mut {sink}w = 0u32;"));
                        self.line(format!("let {sink} = core::hint::black_box(&raw mut {sink}w);"));
                        for j in 0..if self.rolled() { 0 } else { self.w } {
                            let on = self.on(&cur, j);
                            self.line(format!("core::hint::select_unpredictable({on}, {q}.add({j}), {sink}).write(vgetq_lane_u32::<{}>({l}[{}]));", j % self.l, j / self.l));
                        }
                        self.ind -= 1;
                        self.line("}");
                    }
                    i => self.scatter4(base, i, &l, &cur, false)?,
                }
                Ok(())
            }
            V::At { base, idx, scale } if matches!(m.bytes(), 1 | 2 | 4 | 8) => self.store_elems(m, &base.clone(), &idx.clone(), *scale, x, cx),
            // Each lane's address (a pointer held as each lane's): each running lane's value at its own, in turn.
            // Of more than two registers, one call: the prelude's store at each lane's address (`sta_u32`).
            a @ (V::L(..) | V::Z(..)) if self.rolled() && matches!(m.bytes(), 1 | 2 | 4 | 8) && !m.is_agg() && m != M::B && !m.float() => {
                let a = self.wide_expr(a, M::U64)?;
                let t = match m.bytes() {
                    1 => "u8",
                    2 => "u16",
                    4 => "u32",
                    _ => "u64",
                };
                let x = self.lanes(x, if m.bytes() == 8 { M::U64 } else { M::U32 })?;
                if cx.full {
                    self.line(format!("staf_{t}({a}, {x});"));
                } else {
                    let k = self.mask(&V::K(cx.cur.clone()))?;
                    self.line(format!("sta_{t}({a}, {k}, {x});"));
                }
                Ok(())
            }
            a @ (V::L(..) | V::Z(..)) if matches!(m.bytes(), 1 | 2 | 4 | 8) && !m.is_agg() => {
                let w = self.w;
                let V::S(aj, am) = self.lane_of(a)? else { return err("a store's address at a lane") };
                let V::S(xj, xm) = self.lane_of(x)? else { return err("a store's value at a lane") };
                let aj = if am == M::PTR { aj } else { format!("({aj} as usize as *const u8)") };
                let guard = if cx.full {
                    String::new()
                } else {
                    let k = self.mask(&V::K(cx.cur.clone()))?;
                    let km = self.tmp();
                    self.line(format!("let {km} = core::mem::transmute::<[uint32x4_t; {}], [u32; {w}]>({k});", self.p));
                    format!("if {km}[j] != 0 ")
                };
                let t = if m == M::B { "u8".to_string() } else { scalar(m)?.to_string() };
                let xv = if m == M::B { format!("({}) as u8", truth(&xj, xm)) } else { conv(&xj, xm, m) };
                self.line(format!("for j in 0..{w} {{ {guard}{{ ({aj} as *mut {t}).write_unaligned({xv}); }} }}"));
                Ok(())
            }
            a => err(format!("a store of {m:?} at {a:?}")),
        }
    }

    /// Each lane's `u32` of `l` at `base` plus its index of `i` times 4: in the lanes of `cur` that run, unless `full`
    /// (all do).
    fn scatter4(&mut self, base: &str, i: &V, l: &str, cur: &str, full: bool) -> R<()> {
        let ix = self.lanes(i, M::U32)?;
        if self.rolled() {
            let ia = self.lane_words(&ix, self.p);
            let at = format!("|j| ({base} as *mut u32).add({ia}[j] as usize) as *mut u8");
            if full {
                self.line(format!("stjf_u32({l}, {at});"));
            } else {
                self.line(format!("stj_u32({cur}, {l}, {at});"));
            }
            return Ok(());
        }
        if full {
            for j in 0..self.w {
                let (r, q) = (j / self.l, j % self.l);
                self.line(format!("({base} as *mut u32).add(vgetq_lane_u32::<{q}>({ix}[{r}]) as usize).write(vgetq_lane_u32::<{q}>({l}[{r}]));"));
            }
            return Ok(());
        }
        // (its address opaque, so the compiler keeps the select and does not branch instead).
        let sink = self.tmp();
        self.line(format!("let mut {sink}w = 0u32;"));
        self.line(format!("let {sink} = core::hint::black_box(&raw mut {sink}w);"));
        for j in 0..self.w {
            let on = self.on(cur, j);
            let (r, q) = (j / self.l, j % self.l);
            self.line(format!("core::hint::select_unpredictable({on}, ({base} as *mut u32).add(vgetq_lane_u32::<{q}>({ix}[{r}]) as usize), {sink}).write(vgetq_lane_u32::<{q}>({l}[{r}]));"));
        }
        Ok(())
    }

    /// Each lane's element of `m` (1, 2, 4 or 8 bytes) at `base` plus its index `idx` times `scale` bytes, the
    /// lanes' own element (`scale` its size, `idx` consecutive) where they are.
    fn elem_at(&mut self, m: M, base: &str, idx: &V, scale: u32, cx: &Cx) -> R<(String, Option<String>, Option<String>)> {
        // A register's lanes at once: their first element's address. Else each lane's index, a lane that does
        // not run one that does (its element valid wherever a running lane's is).
        if scale == m.bytes()
            && let V::Iota(first, _) = idx
        {
            let q = self.tmp();
            self.line(format!("let {q} = ({base} as *const u8).add((({first}) as usize) * {scale});"));
            return Ok((q, None, None));
        }
        let l = self.lanes(idx, M::U32)?;
        if cx.full {
            return Ok((base.to_string(), Some(l), None));
        }
        let cur = cx.cur.clone();
        let ix = self.ix_on(&cur, &l);
        Ok((base.to_string(), Some(ix), Some(cur)))
    }

    /// Indexes `l` where mask `k` is on, else the largest of those, a new name (`ix_on`).
    fn ix_on(&mut self, k: &str, l: &str) -> String {
        if self.rolled() {
            let t = self.tmp();
            self.line(format!("let {t} = ix_on({k}, {l});"));
            return t;
        }
        let s = self.tmp();
        self.line(format!("let {s} = vdupq_n_u32(maxv_on(&{k}, &{l}));"));
        self.map(|r| format!("vbslq_u32({k}[{r}], {l}[{r}], {s})"))
    }

    /// A load of each lane's `m` (1, 2 or 8 bytes, or 4 at a scale not its own) at `base` plus its index times
    /// `scale`: consecutive elements a register's lanes at once where all run (8-byte ones parted in their halves,
    /// `vld2q_u32`), else each lane's element.
    fn load_elems(&mut self, m: M, base: &str, idx: &V, scale: u32, cx: &Cx) -> R<V> {
        let (e, p) = (m.bytes(), self.p);
        // Lanes `first + j * stride`: where the stride makes the elements consecutive and no lane's index wraps (as
        // the program finds them), a register's lanes at once; else each lane's.
        if let V::Lin(f, s) = idx
            && scale > 0
            && e % scale == 0
        {
            let n = if e == 8 { 2 * p } else { p };
            let t = self.tmp();
            let all = if cx.full { String::new() } else { format!(" && {}", self.all(&cx.cur)) };
            self.line(format!("let {t}: [uint32x4_t; {n}];"));
            self.line(format!("if ({s}) == {}u32 && (({f}) as u64) + {} * (({s}) as u64) <= u32::MAX as u64{all} {{", e / scale, self.w - 1));
            self.ind += 1;
            let q = self.tmp();
            self.line(format!("let {q} = ({base} as *const u8).add((({f}) as usize) * {scale});"));
            let l = self.consecutive(m, &q)?;
            self.line(format!("{t} = {l};"));
            self.ind -= 1;
            self.line("} else {");
            self.ind += 1;
            let idx = idx.clone();
            let g = self.strided(m, base, Stride { first: f, stride: s, scale }, cx, |me| {
                let l = me.lanes(&idx, M::U32)?;
                let V::L(g, _) = me.load_elems(m, base, &V::L(l, M::U32), scale, cx)? else { unreachable!() };
                Ok(g)
            })?;
            self.line(format!("{t} = {g};"));
            self.ind -= 1;
            self.line("}");
            return Ok(V::L(t, m));
        }
        // Lanes a stride apart (at a scale no stride makes consecutive): each lane's at its step from the first's.
        if let V::Lin(f, s) = idx
            && scale > 0
        {
            let idx = idx.clone();
            let g = self.strided(m, base, Stride { first: f, stride: s, scale }, cx, |me| {
                let l = me.lanes(&idx, M::U32)?;
                let V::L(g, _) = me.load_elems(m, base, &V::L(l, M::U32), scale, cx)? else { unreachable!() };
                Ok(g)
            })?;
            return Ok(V::L(g, m));
        }
        let (at, ix, _) = self.elem_at(m, base, idx, scale, cx)?;
        let n = if e == 8 { 2 * p } else { p };
        let t = self.tmp();
        let Some(ix) = ix else {
            // Consecutive elements.
            if cx.full {
                let l = self.consecutive(m, &at)?;
                return Ok(V::L(l, m));
            }
            self.line(format!("let mut {t}: [uint32x4_t; {n}];"));
            self.line(format!("if {} {{", self.all(&cx.cur)));
            self.ind += 1;
            let l = self.consecutive(m, &at)?;
            self.line(format!("{t} = {l};"));
            self.ind -= 1;
            self.line("} else {");
            self.ind += 1;
            let first = match idx {
                V::Iota(f, _) => f.clone(),
                _ => unreachable!(),
            };
            let lanes = self.lanes(&V::Iota(first, M::U32), M::U32)?;
            let g = self.load_elems(m, base, &V::L(lanes, M::U32), scale, cx)?;
            let V::L(g, _) = g else { unreachable!() };
            self.line(format!("{t} = {g};"));
            self.ind -= 1;
            self.line("}");
            return Ok(V::L(t, m));
        };
        if !cx.full {
            self.risky = true;
        }
        let ut = ["u8", "u16", "", "u32", "", "", "", "u64"][e as usize - 1];
        let ext = |v: &str| match (e, m.signed()) {
            (1, true) => format!("({v} as i8 as i32 as u32)"),
            (2, true) => format!("({v} as i16 as i32 as u32)"),
            _ => format!("({v} as u32)"),
        };
        // Where the lanes are a loop's: the prelude's load of an element at each lane's index (`ld_u32`).
        if self.rolled() {
            let f = match (e, m.signed()) {
                (1, true) => "i8",
                (1, false) => "u8",
                (2, true) => "i16",
                (2, false) => "u16",
                (8, _) => "u64",
                _ => "u32",
            };
            self.line(format!("let {t} = ld_{f}({at} as *const u8, {ix}, {scale});"));
            return Ok(V::L(t, m));
        }
        self.line(format!("let mut {t}: [uint32x4_t; {n}] = [vdupq_n_u32(0); {n}];"));
        // Every lane's index one (a lane that does not run holds a running one's): one element for all, as a
        // uniform load's (a document's view where a group's words are one file's).
        let u = self.tmp();
        self.line(format!("let {u} = minv(&{ix});"));
        self.line(format!("if {u} == maxv(&{ix}) {{"));
        self.ind += 1;
        let one = format!("(({at} as *const u8).add({u} as usize * {scale}) as *const {ut}).read_unaligned()");
        if e == 8 {
            let v = self.tmp();
            self.line(format!("let {v} = {one};"));
            self.line(format!("{t} = [{}];", (0..n).map(|r| if r < p { format!("vdupq_n_u32({v} as u32)") } else { format!("vdupq_n_u32(({v} >> 32) as u32)") }).collect::<Vec<_>>().join(", ")));
        } else {
            self.line(format!("{t} = [vdupq_n_u32({}); {n}];", ext(&one)));
        }
        self.ind -= 1;
        self.line("} else {");
        self.ind += 1;
        let rolled = self.rolled();
        if rolled {
            let ia = self.tmp();
            self.line(format!("let {ia} = core::mem::transmute::<[uint32x4_t; {p}], [u32; {}]>({ix});", self.w));
            self.load_lanes(&t, m, &format!("({at} as *const u8).add({ia}[j] as usize * {scale})"))?;
        }
        for j in (0..self.w).filter(|_| !rolled) {
            let (r, q) = (j / self.l, j % self.l);
            let a = format!("(({at} as *const u8).add(vgetq_lane_u32::<{q}>({ix}[{r}]) as usize * {scale}) as *const {ut}).read_unaligned()");
            if e == 8 {
                self.line(format!("{{ let v = {a}; {t}[{r}] = vsetq_lane_u32::<{q}>(v as u32, {t}[{r}]); {t}[{}] = vsetq_lane_u32::<{q}>((v >> 32) as u32, {t}[{}]); }}", p + r, p + r));
            } else {
                self.line(format!("{t}[{r}] = vsetq_lane_u32::<{q}>({}, {t}[{r}]);", ext(&a)));
            }
        }
        self.ind -= 1;
        self.line("}");
        Ok(V::L(t, m))
    }

    /// The lanes' consecutive elements of `m` from address `q`: its registers (8-byte elements' low halves, then
    /// their high halves; narrower ones zero- or sign-extended to their lanes).
    fn consecutive(&mut self, m: M, q: &str) -> R<String> {
        let (e, p, s) = (m.bytes(), self.p, m.signed());
        let t = self.tmp();
        match e {
            8 => {
                for r in 0..p {
                    self.line(format!("let {t}{r} = vld2q_u32(({q} as *const u32).add({}));", 2 * self.l * r));
                }
                let lo: Vec<String> = (0..p).map(|r| format!("{t}{r}.0")).collect();
                let hi: Vec<String> = (0..p).map(|r| format!("{t}{r}.1")).collect();
                self.line(format!("let {t}: [uint32x4_t; {}] = [{}, {}];", 2 * p, lo.join(", "), hi.join(", ")));
            }
            4 => self.line(format!("let {t}: [uint32x4_t; {p}] = core::array::from_fn(|r| vld1q_u32(({q} as *const u32).add({rl} * r)));", rl = self.l)),
            2 if s => self.line(format!("let {t}: [uint32x4_t; {p}] = core::array::from_fn(|r| vreinterpretq_u32_s32(vmovl_s16(vld1_s16(({q} as *const i16).add({rl} * r)))));", rl = self.l)),
            2 => self.line(format!("let {t}: [uint32x4_t; {p}] = core::array::from_fn(|r| vmovl_u16(vld1_u16(({q} as *const u16).add({rl} * r))));", rl = self.l)),
            // Another target's: each register's lanes' bytes, widened (the module's `vldw_u8`, `vldw_s8`).
            1 if self.t != Target::Neon => {
                let f = if s { "vldw_s8" } else { "vldw_u8" };
                self.line(format!("let {t}: [uint32x4_t; {p}] = core::array::from_fn(|r| {f}(({q} as *const u8).add({rl} * r)));", rl = self.l));
            }
            1 => {
                // Eight bytes a pair of registers; a last register alone, its four.
                let mut regs = Vec::new();
                for r in (0..p).step_by(2) {
                    let b = self.tmp();
                    if r + 1 < p {
                        self.line(format!("let {b} = {};", if s { format!("vreinterpretq_u16_s16(vmovl_s8(vld1_s8(({q} as *const i8).add({}))))", self.l * r) } else { format!("vmovl_u8(vld1_u8({q}.add({})))", self.l * r) }));
                        for h in ["low", "high"] {
                            regs.push(if s { format!("vreinterpretq_u32_s32(vmovl_s16(vget_{h}_s16(vreinterpretq_s16_u16({b}))))") } else { format!("vmovl_u16(vget_{h}_u16({b}))") });
                        }
                    } else {
                        let v = format!("vcreate_u8(({q}.add({}) as *const u32).read_unaligned() as u64)", self.l * r);
                        regs.push(if s { format!("vreinterpretq_u32_s32(vmovl_s16(vget_low_s16(vmovl_s8(vreinterpret_s8_u8({v})))))") } else { format!("vmovl_u16(vget_low_u16(vmovl_u8({v})))") });
                    }
                }
                self.line(format!("let {t}: [uint32x4_t; {p}] = [{}];", regs.join(", ")));
            }
            e => return err(format!("consecutive elements of {e} bytes")),
        }
        Ok(t)
    }

    /// A store of each lane's `x` of `m` (1, 2, 4 or 8 bytes) at `base` plus its index times `scale`, in the lanes
    /// of `cx` that run: consecutive elements a register's lanes at once where all run, else each lane's own write
    /// (a lane that does not run writes a word of the stack's, no branch).
    fn store_elems(&mut self, m: M, base: &str, idx: &V, scale: u32, x: &V, cx: &Cx) -> R<()> {
        let ln = self.l;
        let (e, p) = (m.bytes(), self.p);
        let l = self.lanes(x, m)?;
        let ut = ["u8", "u16", "", "u32", "", "", "", "u64"][e as usize - 1];
        let val = |j: u32| {
            let (r, q) = (j / ln, j % ln);
            if e == 8 { format!("((vgetq_lane_u32::<{q}>({l}[{}]) as u64) << 32 | vgetq_lane_u32::<{q}>({l}[{r}]) as u64)", p + r) } else { format!("(vgetq_lane_u32::<{q}>({l}[{r}]) as {ut})") }
        };
        let consecutive = scale == e && matches!(idx, V::Iota(..));
        let rolled = self.rolled();
        let whole = |this: &mut Self, q: &str| {
            if rolled && e == 1 {
                this.line(format!("stjf_u8({l}, |j| ({q} as *mut u8).add(j));"));
                return;
            }
            for r in 0..p {
                match e {
                    8 => this.line(format!("vst2q_u32(({q} as *mut u32).add({}), uint32x4x2_t({l}[{r}], {l}[{}]));", 2 * ln * r, p + r)),
                    4 => this.line(format!("vst1q_u32(({q} as *mut u32).add({}), {l}[{r}]);", ln * r)),
                    2 => this.line(format!("vst1_u16(({q} as *mut u16).add({}), vmovn_u32({l}[{r}]));", ln * r)),
                    _ => {
                        for j in ln * r..ln * (r + 1) {
                            this.line(format!("({q} as *mut u8).add({j}).write({});", val(j)));
                        }
                    }
                }
            }
        };
        if consecutive {
            let (q, _, _) = self.elem_at(m, base, idx, scale, &Cx { full: true, ..cx.clone() })?;
            if cx.full {
                whole(self, &q);
                return Ok(());
            }
            self.line(format!("if {} {{", self.all(&cx.cur)));
            self.ind += 1;
            whole(self, &q);
            self.ind -= 1;
            self.line("} else {");
            self.ind += 1;
            if rolled {
                self.line(format!("stj_{ut}({}, {l}, |j| ({q} as *mut {ut}).add(j) as *mut u8);", cx.cur));
                self.ind -= 1;
                self.line("}");
                return Ok(());
            }
            let sink = self.tmp();
            self.line(format!("let mut {sink}w = 0u64;"));
            self.line(format!("let {sink} = core::hint::black_box(&raw mut {sink}w) as *mut {ut};"));
            for j in (0..self.w).filter(|_| !rolled) {
                let on = self.on(&cx.cur, j);
                self.line(format!("core::hint::select_unpredictable({on}, ({q} as *mut {ut}).add({j}), {sink}).write_unaligned({});", val(j)));
            }
            self.ind -= 1;
            self.line("}");
            return Ok(());
        }
        let ix = self.lanes(idx, M::U32)?;
        if rolled {
            let ia = self.lane_words(&ix, p);
            let at = format!("|j| ({base} as *mut u8).add({ia}[j] as usize * {scale})");
            if cx.full {
                self.line(format!("stjf_{ut}({l}, {at});"));
            } else {
                self.line(format!("stj_{ut}({}, {l}, {at});", cx.cur));
            }
            return Ok(());
        }
        let sink = self.tmp();
        self.line(format!("let mut {sink}w = 0u64;"));
        self.line(format!("let {sink} = core::hint::black_box(&raw mut {sink}w) as *mut {ut};"));
        for j in 0..self.w {
            let (r, q) = (j / ln, j % ln);
            let at = format!("(({base} as *mut u8).add(vgetq_lane_u32::<{q}>({ix}[{r}]) as usize * {scale}) as *mut {ut})");
            if cx.full {
                self.line(format!("{at}.write_unaligned({});", val(j)));
            } else {
                let on = self.on(&cx.cur, j);
                self.line(format!("core::hint::select_unpredictable({on}, {at}, {sink}).write_unaligned({});", val(j)));
            }
        }
        Ok(())
    }

    fn builtin(&mut self, n: usize, cx: &Cx) -> R<V> {
        let ln = self.l;
        let b = Builtin::of(self.v.w(n, 0));
        let m = M(self.v.w(n, 1));
        let kids: Vec<usize> = self.v.children(n).collect();
        let mut args = Vec::new();
        for &c in &kids {
            args.push(self.expr(c, cx)?);
        }
        let dim = |a: &V| -> R<usize> {
            match a {
                V::S(s, _) => konst(s).map(|d| d as usize).ok_or_else(|| Error(format!("the Rust of a kernel: a position of a dimension not constant: {s}"))),
                _ => err("a position of each lane's dimension"),
            }
        };
        Ok(match b {
            Builtin::LocalId | Builtin::GlobalId => {
                let d = dim(&args[0])?;
                match (b, d) {
                    (Builtin::GlobalId, 0) => V::Iota(GID.into(), M::U32),
                    (_, 0) => V::Iota("lid0".into(), M::U32),
                    (Builtin::GlobalId, d) => V::S(format!("(l.group[{d}] * l.block[{d}])"), M::U32),
                    _ => V::S("0u32".into(), M::U32),
                }
            }
            Builtin::LocalSize => V::S(format!("l.block[{}]", dim(&args[0])?), M::U32),
            Builtin::GroupId => V::S(format!("l.group[{}]", dim(&args[0])?), M::U32),
            Builtin::NumGroups => V::S(format!("l.groups[{}]", dim(&args[0])?), M::U32),
            Builtin::GlobalSize => {
                let d = dim(&args[0])?;
                V::S(format!("(l.groups[{d}] * l.block[{d}])"), M::U32)
            }
            Builtin::Yield => V::None,
            // A trace's clock: the JIT's and the interpreter's only (a kernel's Rust has none to read).
            Builtin::ClockNs => return err("the device's clock"),
            Builtin::Prefetch => V::None,
            Builtin::LanesAllEqual => {
                if let V::S(_, _) = &args[0] {
                    V::S("true".into(), M::B)
                } else {
                    let v = self.lanes(&args[0], M::U32)?;
                    let k = &cx.cur;
                    V::S(format!("all_eq_r(&{v}, &{k})"), M::B)
                }
            }
            Builtin::LanesFirst => {
                if let V::S(s, _) = &args[0] {
                    V::S(s.clone(), M::U32)
                } else {
                    let v = self.lanes(&args[0], M::U32)?;
                    let k = &cx.cur;
                    V::S(format!("words{}({v})[first(&{k})]", self.p), M::U32)
                }
            }
            Builtin::MatrixGemmTile | Builtin::MatrixSgMma => return err("CPU matrix unit op"),
            // A group of one chunk: its threads in step.
            Builtin::Barrier | Builtin::SubGroupBarrier if self.one => V::None,
            // The thread's lane in its SIMD group of 32: its chunk's lanes from `lid0`'s (a chunk lies in one group).
            Builtin::SubGroupLocalId => V::Iota(if self.one { "lid0".into() } else { "(lid0 % 32)".into() }, M::U32),
            // The SIMD group's operations, its lanes the chunk's (a group of one chunk): across the registers.
            Builtin::SubGroupBallot | Builtin::SubGroupReduceAdd | Builtin::SubGroupReduceMin | Builtin::SubGroupReduceMax | Builtin::SubGroupShuffle | Builtin::SubGroupShuffleUp | Builtin::SubGroupShuffleDown | Builtin::SubGroupShuffleXor => {
                if !self.one {
                    return err(format!("{b:?} where a SIMD group is not the chunk"));
                }
                self.sg_op(b, m, &args, cx)?
            }
            // The device's fence (`ukl_msg_fence_device`, `<ukl/msg.h>`'s): the kernel's groups run on the machine's threads.
            Builtin::MemFence => {
                self.line("core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);");
                V::None
            }
            // Each running lane's own atomic, never a plain access: other threads may access the same elements, and
            // a plain load or store there is a data race the compiler may hoist, merge, tear or reorder.
            Builtin::AtomicLoad | Builtin::AtomicStore => {
                let ul = "::rerail_ukl_lanes";
                let (n, p) = (self.w, self.p);
                let t = scalar(m)?;
                let mask = if cx.full { format!("{ul}::every::<{n}>()") } else { format!("{ul}::of_mask::<{n}>(core::mem::transmute::<[uint32x4_t; {p}], [u32; {n}]>({}))", cx.cur) };
                let (at, _) = self.lib_arg(&args[0], M::PTR)?;
                let (op, x) = if b == Builtin::AtomicLoad {
                    ("Load", format!("{ul}::u::<{t}, {n}>(Default::default())"))
                } else {
                    let (x, _) = self.lib_arg(&args[1], m)?;
                    let v = self.tmp();
                    self.line(format!("let {v} = {x};"));
                    ("Store", v)
                };
                let call = format!("{ul}::atomic::<{t}, _, _, _, _, {n}>({mask}, {ul}::Rmw::{op}, {at}, {x}, {x})");
                if b == Builtin::AtomicStore {
                    let k = match &args[0] {
                        V::S(s, _) => root_of(s),
                        V::At { base, .. } => root_of(base),
                        _ => None,
                    };
                    self.writes.push((k, false));
                }
                self.accessed(&args[0], m, cx);
                if b == Builtin::AtomicLoad { self.lib_result(&call, m, true) } else { self.lib_result(&call, M::VOID, false) }
            }
            Builtin::AtomicAdd | Builtin::AtomicMax | Builtin::AtomicMin | Builtin::AtomicOr | Builtin::AtomicAnd
                if m.bytes() == 4
                    && !m.signed()
                    && match (&args[0], &args[1]) {
                        (V::S(..), V::S(..)) | (V::At { .. }, _) => true,
                        (V::S(..), _) => matches!(b, Builtin::AtomicAdd | Builtin::AtomicMax | Builtin::AtomicMin) && self.unread(n),
                        _ => false,
                    } =>
            {
                let unread = self.unread(n);
                let k = match &args[0] {
                    V::S(s, _) => root_of(s),
                    V::At { base, .. } => root_of(base),
                    _ => None,
                };
                self.writes.push((k, false));
                let f = match b {
                    Builtin::AtomicAdd => "fetch_add",
                    Builtin::AtomicMax => "fetch_max",
                    Builtin::AtomicMin => "fetch_min",
                    Builtin::AtomicOr => "fetch_or",
                    _ => "fetch_and",
                };
                match (&args[0], &args[1]) {
                    // One address and one value: each running lane's own atomic, in lane order. An add is one atomic
                    // of the value times the running lanes, each lane's old value the first plus the value times the
                    // running lanes below it; another operation, one atomic a running lane.
                    (V::S(p, _), V::S(x, xm)) if b == Builtin::AtomicAdd => {
                        let x = conv(x, *xm, M::U32);
                        let (w, pp) = (self.w, self.p);
                        let (rank, count) = if cx.full {
                            let rk = self.map(|r| format!("vld1q_u32(LANE[{r}].as_ptr())"));
                            (rk, format!("{w}u32"))
                        } else {
                            let cur = cx.cur.clone();
                            let (km, rm, c) = (self.tmp(), self.tmp(), self.tmp());
                            self.line(format!("let mut {km} = [0u32; {w}];"));
                            self.line(format!("for r in 0..{pp} {{ vst1q_u32({km}.as_mut_ptr().add({rl} * r), {cur}[r]); }}", rl = ln));
                            self.line(format!("let mut {rm} = [0u32; {w}];"));
                            self.line(format!("let mut {c} = 0u32;"));
                            self.line(format!("for j in 0..{w} {{ {rm}[j] = {c}; {c} += {km}[j] & 1; }}"));
                            let rk = self.map(|r| format!("vld1q_u32({rm}.as_ptr().add({}))", ln * r));
                            (rk, c)
                        };
                        let t = self.tmp();
                        self.line(format!("let {t} = AtomicU32::from_ptr({p} as *mut u32).fetch_add(({x}).wrapping_mul({count}), Relaxed);"));
                        if unread {
                            return Ok(V::S(t, m));
                        }
                        V::L(self.map(|r| format!("vmlaq_u32(vdupq_n_u32({t}), {rank}[{r}], vdupq_n_u32({x}))")), m)
                    }
                    // Another operation: each running lane's atomic in turn, its old value its own.
                    (V::S(p, _), V::S(x, xm)) => {
                        let x = conv(x, *xm, M::U32);
                        let (w, pp) = (self.w, self.p);
                        let (km, ov) = (self.tmp(), self.tmp());
                        let on = if cx.full { "vdupq_n_u32(u32::MAX)".to_string() } else { format!("{}[r]", cx.cur) };
                        self.line(format!("let mut {km} = [0u32; {w}];"));
                        self.line(format!("for r in 0..{pp} {{ vst1q_u32({km}.as_mut_ptr().add({rl} * r), {on}); }}", rl = ln));
                        self.line(format!("let mut {ov} = [0u32; {w}];"));
                        self.line(format!("for j in 0..{w} {{ if {km}[j] != 0 {{ {ov}[j] = AtomicU32::from_ptr({p} as *mut u32).{f}({x}, Relaxed); }} }}"));
                        V::L(self.map(|r| format!("vld1q_u32({ov}.as_ptr().add({}))", ln * r)), m)
                    }
                    // One address, each lane's value, its old value read by none: the lanes' combination, one atomic.
                    (V::S(p, _), x) if unread => {
                        let l = self.lanes(x, m)?;
                        let cur = cx.cur.clone();
                        let (id, op, red) = match b {
                            Builtin::AtomicAdd => ("0", "vaddq_u32", "vaddvq_u32"),
                            Builtin::AtomicMax => ("0", "vmaxq_u32", "vmaxvq_u32"),
                            Builtin::AtomicMin => ("u32::MAX", "vminq_u32", "vminvq_u32"),
                            Builtin::AtomicOr => ("0", "vorrq_u32", "vmaxvq_u32"),
                            _ => return err("an and of lanes at one address"),
                        };
                        if b == Builtin::AtomicOr {
                            return err("an or of lanes at one address");
                        }
                        // Lanes that do not run add the identity (none where all run); the atomic is skipped where the
                        // lanes' combination is the identity (it would change nothing).
                        let k = if cx.full { l } else { self.map(|r| format!("vbslq_u32({cur}[{r}], {l}[{r}], vdupq_n_u32({id}))")) };
                        let mut e = format!("{k}[0]");
                        for r in 1..self.p {
                            e = format!("{op}({e}, {k}[{r}])");
                        }
                        let t = self.tmp();
                        self.line(format!("let {t} = {red}({e});"));
                        self.line(format!("if {t} != {id} {{ AtomicU32::from_ptr({p} as *mut u32).{f}({t}, Relaxed); }}"));
                        V::None
                    }
                    // Each lane's address: each running lane's atomic in turn, its old value its own.
                    (V::At { base, idx, scale }, x) => {
                        let (base, scale, idx) = (base.clone(), *scale, (**idx).clone());
                        let (il, xl) = (self.lanes(&idx, M::U32)?, self.lanes(x, M::U32)?);
                        let (w, pp) = (self.w, self.p);
                        let (km, ia, xa, ov) = (self.tmp(), self.tmp(), self.tmp(), self.tmp());
                        let on = if cx.full { "vdupq_n_u32(u32::MAX)".to_string() } else { format!("{}[r]", cx.cur) };
                        self.line(format!("let (mut {km}, mut {ia}, mut {xa}, mut {ov}) = ([0u32; {w}], [0u32; {w}], [0u32; {w}], [0u32; {w}]);"));
                        self.line(format!("for r in 0..{pp} {{ vst1q_u32({km}.as_mut_ptr().add({rl} * r), {on}); vst1q_u32({ia}.as_mut_ptr().add({rl} * r), {il}[r]); vst1q_u32({xa}.as_mut_ptr().add({rl} * r), {xl}[r]); }}", rl = ln));
                        self.line(format!("for j in 0..{w} {{ if {km}[j] != 0 {{ {ov}[j] = AtomicU32::from_ptr(({base} as *mut u8).add({ia}[j] as usize * {scale}) as *mut u32).{f}({xa}[j], Relaxed); }} }}"));
                        V::L(self.map(|r| format!("vld1q_u32({ov}.as_ptr().add({}))", ln * r)), m)
                    }
                    _ => return err(format!("{b:?} of each lane's address")),
                }
            }
            // Another atomic of a 32-bit word (or one of the above signed): each running lane's in turn, at its
            // address, its old value its own.
            Builtin::AtomicAdd
            | Builtin::AtomicSub
            | Builtin::AtomicAnd
            | Builtin::AtomicOr
            | Builtin::AtomicXor
            | Builtin::AtomicXchg
            | Builtin::AtomicMin
            | Builtin::AtomicMax
            | Builtin::AtomicCmpxchg
            | Builtin::AtomicInc
            | Builtin::AtomicDec
            | Builtin::LocalAtomicAdd
            | Builtin::LocalAtomicSub
            | Builtin::LocalAtomicInc
            | Builtin::LocalAtomicDec
                if m.bytes() == 4 && !m.float() =>
            {
                let k = match &args[0] {
                    V::S(s, _) => root_of(s),
                    V::At { base, .. } => root_of(base),
                    _ => None,
                };
                self.writes.push((k, false));
                let (at, t) = if m.signed() { ("core::sync::atomic::AtomicI32", "i32") } else { ("AtomicU32", "u32") };
                let w = self.w;
                // Each lane's address and operands, read at lane `j`.
                let addr = match self.lane_of(&args[0])? {
                    V::S(a, M::U64) => format!("({a} as usize as *mut {t})"),
                    V::S(a, _) => format!("({a} as *mut {t})"),
                    _ => return err("an atomic's address at a lane"),
                };
                let mut ops = Vec::new();
                for a in &args[1..] {
                    let V::S(x, xm) = self.lane_of(a)? else { return err("an atomic's operand at a lane") };
                    ops.push(format!("({} as {t})", conv(&x, xm, m)));
                }
                let op = |i: usize| ops.get(i).cloned().unwrap_or_default();
                let call = match b {
                    Builtin::AtomicAdd | Builtin::LocalAtomicAdd => format!("fetch_add({}, Relaxed)", op(0)),
                    Builtin::AtomicSub | Builtin::LocalAtomicSub => format!("fetch_sub({}, Relaxed)", op(0)),
                    Builtin::AtomicAnd => format!("fetch_and({}, Relaxed)", op(0)),
                    Builtin::AtomicOr => format!("fetch_or({}, Relaxed)", op(0)),
                    Builtin::AtomicXor => format!("fetch_xor({}, Relaxed)", op(0)),
                    Builtin::AtomicXchg => format!("swap({}, Relaxed)", op(0)),
                    Builtin::AtomicMin => format!("fetch_min({}, Relaxed)", op(0)),
                    Builtin::AtomicMax => format!("fetch_max({}, Relaxed)", op(0)),
                    Builtin::AtomicInc | Builtin::LocalAtomicInc => "fetch_add(1, Relaxed)".into(),
                    Builtin::AtomicDec | Builtin::LocalAtomicDec => "fetch_sub(1, Relaxed)".into(),
                    _ => format!("compare_exchange({}, {}, Relaxed, Relaxed).unwrap_or_else(|x| x)", op(0), op(1)),
                };
                let on = if cx.full { None } else { Some(self.mask(&V::K(cx.cur.clone()))?) };
                let ov = self.tmp();
                self.line(format!("let mut {ov} = [0u32; {w}];"));
                let guard = match &on {
                    Some(k) => {
                        let km = self.tmp();
                        self.line(format!("let {km} = core::mem::transmute::<[uint32x4_t; {}], [u32; {w}]>({k});", self.p));
                        format!("if {km}[j] != 0 ")
                    }
                    None => String::new(),
                };
                self.line(format!("for j in 0..{w} {{ {guard}{{ {ov}[j] = {at}::from_ptr({addr}).{call} as u32; }} }}"));
                if self.unread(n) {
                    V::None
                } else {
                    V::L(self.map(|r| format!("vld1q_u32({ov}.as_ptr().add({}))", ln * r)), m)
                }
            }
            // The ones of each lane's `m`: each byte's (`vcnt`), summed pairwise up to the lane's width.
            Builtin::Popcount => match &args[0] {
                V::S(s, _) => V::S(format!("((({s}) as {}).count_ones() as {})", scalar(m).unwrap_or("u32"), scalar(m).unwrap_or("u32")), m),
                // Of 64 bits: its halves' ones summed, a count of 32 bits.
                a if wide(m) => {
                    let h = self.named(a, m)?;
                    let cnt = |e: &str| format!("vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32({e}))))");
                    let p = self.p as usize;
                    let lo = (0..p).map(|r| match &h.hi { Some(hi) => format!("vaddq_u32({}, {})", cnt(&h.lo[r]), cnt(&hi[r])), None => cnt(&h.lo[r]) }).collect();
                    self.of_halves(H { lo, hi: None }, m)
                }
                a => {
                    let l = self.lanes(a, m)?;
                    V::L(self.map(|r| format!("vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32({l}[{r}]))))")), m)
                }
            },
            // The zeros above a value's highest one: of 64 bits, its high half's, or past a high half of none,
            // 32 and its low half's.
            Builtin::Clz => match &args[0] {
                V::S(s, _) => V::S(format!("((({s}) as {}).leading_zeros() as {})", scalar(m)?, scalar(m)?), m),
                a if wide(m) => {
                    let h = self.named(a, m)?;
                    let lo = (0..self.p as usize)
                        .map(|r| match &h.hi {
                            Some(hi) => format!("vbslq_u32(vceqzq_u32({}), vaddq_u32(vclzq_u32({}), vdupq_n_u32(32)), vclzq_u32({}))", hi[r], h.lo[r], hi[r]),
                            None => format!("vaddq_u32(vclzq_u32({}), vdupq_n_u32(32))", h.lo[r]),
                        })
                        .collect();
                    self.of_halves(H { lo, hi: None }, m)
                }
                a if m.bytes() == 4 => {
                    let l = self.lanes(a, m)?;
                    V::L(self.map(|r| format!("vclzq_u32({l}[{r}])")), m)
                }
                a => return err(format!("the zeros above {a:?} of {m:?}")),
            },
            // The high half of a product: of 64 bits, each lane's own (NEON has no 64-bit multiply); of 32, the halves
            // of each pair's product.
            Builtin::MulHi => match (&args[0], &args[1]) {
                (V::S(a, am), V::S(b, bm)) => {
                    let (wt, st) = (if m.signed() { "i128" } else { "u128" }, scalar(m)?);
                    let bits = 8 * m.bytes();
                    V::S(format!("((({} as {st}) as {wt} * ({} as {st}) as {wt}) >> {bits}) as {st}", conv(a, *am, m), conv(b, *bm, m)), m)
                }
                (a, b) if wide(m) => {
                    let (x, y, w, p) = (self.named(a, m)?, self.named(b, m)?, self.w, self.p as usize);
                    let (wt, st) = if m.signed() { ("i128", "i64") } else { ("u128", "u64") };
                    let t = self.tmp();
                    self.line(format!("let (mut {t}l, mut {t}h) = ([0u32; {w}], [0u32; {w}]);"));
                    let hv = |h: &H, r: usize| h.hi.as_ref().map_or_else(|| "vdupq_n_u32(0)".to_string(), |v| v[r].clone());
                    for j in 0..w {
                        let (r, q) = ((j / ln) as usize, j % ln);
                        let v = |h: &H| format!("((vgetq_lane_u32::<{q}>({}) as u64) << 32 | vgetq_lane_u32::<{q}>({}) as u64)", hv(h, r), h.lo[r]);
                        self.line(format!("{{ let v = ((({} as {st}) as {wt} * ({} as {st}) as {wt}) >> 64) as u64; {t}l[{j}] = v as u32; {t}h[{j}] = (v >> 32) as u32; }}", v(&x), v(&y)));
                    }
                    let lo = (0..p).map(|r| format!("vld1q_u32({t}l.as_ptr().add({}))", ln as usize * r)).collect();
                    let hi = (0..p).map(|r| format!("vld1q_u32({t}h.as_ptr().add({}))", ln as usize * r)).collect();
                    self.of_halves(H { lo, hi: Some(hi) }, m)
                }
                (a, b) if m.bytes() == 4 && !m.signed() => {
                    let (x, y) = (self.lanes(a, m)?, self.lanes(b, m)?);
                    let (xs, ys): (Vec<String>, Vec<String>) = (0..self.p).map(|r| (format!("{x}[{r}]"), format!("{y}[{r}]"))).unzip();
                    V::L(self.mulhi32(&xs, &ys), m)
                }
                (a, _) => return err(format!("the high half of {a:?}'s product of {m:?}")),
            },
            Builtin::As => match &args[0] {
                V::S(s, sm) if *sm == m => V::S(s.clone(), m),
                V::S(s, _) if m == M::F32 => V::S(format!("f32::from_bits(({s}) as u32)"), M::F32),
                V::S(s, sm) if *sm == M::F32 => V::S(format!("(({s}).to_bits() as {})", scalar(m)?), m),
                V::S(s, _) if m == M::F64 => V::S(format!("f64::from_bits(({s}) as u64)"), M::F64),
                V::S(s, sm) if *sm == M::F64 => V::S(format!("(({s}).to_bits() as {})", scalar(m)?), m),
                V::S(s, sm) => V::S(conv(s, *sm, m), m),
                a if m.bytes() == 4 => V::L(self.lanes(a, m)?, m),
                a if wide(m) => V::L(self.lanes(a, m)?, m),
                a => return err(format!("As of {a:?} to {m:?}")),
            },
            Builtin::Fma => match (&args[0], &args[1], &args[2]) {
                (V::S(a, _), V::S(b, _), V::S(c, _)) => V::S(format!("(({a}) * ({b}) + ({c}))"), m),
                (a, b, c) if m == M::F32 => {
                    let (al, bl, cl) = (self.lanes(a, m)?, self.lanes(b, m)?, self.lanes(c, m)?);
                    let (w, p) = (self.w, self.p);
                    let (aa, ba, ca, out) = (self.tmp(), self.tmp(), self.tmp(), self.tmp());
                    self.line(format!("let {aa} = core::mem::transmute::<[uint32x4_t; {p}], [u32; {w}]>({al});"));
                    self.line(format!("let {ba} = core::mem::transmute::<[uint32x4_t; {p}], [u32; {w}]>({bl});"));
                    self.line(format!("let {ca} = core::mem::transmute::<[uint32x4_t; {p}], [u32; {w}]>({cl});"));
                    self.line(format!("let mut {out} = [0u32; {w}];"));
                    self.line(format!("for j in 0..{w} {{ {out}[j] = (f32::from_bits({aa}[j]) * f32::from_bits({ba}[j]) + f32::from_bits({ca}[j])).to_bits(); }}"));
                    let r = self.tmp();
                    self.line(format!("let {r} = core::mem::transmute::<[u32; {w}], [uint32x4_t; {p}]>({out});"));
                    V::L(r, M::F32)
                }
                _ => return err(format!("Fma of {m:?}")),
            },
            Builtin::Sqrt => match &args[0] {
                V::S(a, _) => V::S(format!("({a}).sqrt()"), m),
                a if m == M::F32 => {
                    let al = self.lanes(a, m)?;
                    let r = self.tmp();
                    self.line(format!("let {r} = core::array::from_fn::<_, {}, _>(|r| vsqrtq_f32_bits({al}[r]));", self.p));
                    V::L(r, M::F32)
                }
                _ => return err(format!("Sqrt of {m:?}")),
            },
            b => return err(format!("the intrinsic {b:?}")),
        })
    }

    /// Whether node `n`'s value is read by none (its parent an expression statement).
    fn unread(&self, n: usize) -> bool {
        let mut q = n;
        while q > 0 {
            q -= 1;
            if q + self.v.size(q) > n {
                return self.v.kind(q) == Kind::Expr || (self.v.kind(q) == Kind::Return && self.v.w(q, 2) != NO_SLOT && self.body_unread(q));
            }
        }
        false
    }

    /// Whether the function whose `Return` is node `ret` has its result read by none of its calls.
    fn body_unread(&self, ret: usize) -> bool {
        let Some((&id, _)) = self.bodies.iter().filter(|&(_, &b)| b < ret && ret < b + self.v.size(b)).max_by_key(|&(_, &b)| b) else { return false };
        (0..self.v.len()).filter(|&i| self.v.kind(i) == Kind::Call && self.v.w(i, 3) == id).all(|i| self.unread(i))
    }
}

/// Whether each lane's `m` takes 64 bits (two lanes a register): a 64-bit integer, or an address.
fn wide(m: M) -> bool {
    m.bytes() == 8 && !m.is_agg() && !m.float()
}

/// Function `id`'s instance of `shapes`' name.
fn fname(id: u32, shapes: &[Sh], full: bool, valid: &[u32], narrow: bool) -> String {
    let mut s = format!("b{id}_");
    for sh in shapes {
        s.push_str(&sh.code());
    }
    s.push_str(if full { "_f" } else { "_p" });
    for k in valid {
        s.push_str(&format!("_v{k}"));
    }
    if narrow {
        s.push_str("_n");
    }
    s
}


/// The lines past which an instance of the kernels of groups is a call, not inlined (`Em::body`).
const INLINE_LINES: usize = 12;

/// The bytes past which one value's expression is bound to a name where it is computed (`Em::expr`).
const NAMED_EXPR: usize = 96;

/// The lines past which an instance of a function the source declares a call (`Em::called`) is the Rust compiler's
/// to inline or not: a steer for code size, not a rule.
const CALLED_LINES: usize = 200;

/// Bytes `from..to` of a structure that no access names, as fields: each the widest of 4, 2 or 1 bytes that its
/// byte's alignment and the end allow.
fn gaps(from: u32, to: u32) -> Vec<(u32, M)> {
    let mut out = Vec::new();
    let mut b = from;
    while b < to {
        let n = [4u32, 2, 1].into_iter().find(|&n| b.is_multiple_of(n) && b + n <= to).unwrap_or(1);
        out.push((b, [M::U8, M::U16, M::VOID, M::U32][n as usize - 1]));
        b += n;
    }
    out
}

/// Line `s` with each list of `p` registers' expressions (`[e0, e1, ...]`) that are one expression of the
/// register's index (`per_register`) written once, over the registers (`from_fn`), where the list's type is known:
/// a typed `let`'s value, an assignment's, a transmute's argument.
fn roll(s: &str, p: usize) -> String {
    let b = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut at = 0;
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'[' {
            let before = s[..i].trim_end();
            let typed = before.ends_with("] =") || before.ends_with(">(") || (before.ends_with(" =") && !before.contains("let "));
            // The list's end and its elements at its own depth.
            let mut depth = 0i32;
            let mut parts = Vec::new();
            let mut from = i + 1;
            let mut end = None;
            for k in i..b.len() {
                match b[k] {
                    b'[' | b'(' | b'{' => depth += 1,
                    b']' | b')' | b'}' => {
                        depth -= 1;
                        if depth == 0 {
                            parts.push(s[from..k].trim().to_string());
                            end = Some(k);
                            break;
                        }
                    }
                    b',' if depth == 1 => {
                        parts.push(s[from..k].trim().to_string());
                        from = k + 1;
                    }
                    b';' if depth == 1 => break,
                    _ => {}
                }
            }
            // Of `p` registers, or of `2p` (a 64-bit value's halves): one expression, or one of each half.
            let rolled = match parts.len() {
                n if n == p => per_register(&parts, 0),
                n if n == 2 * p => per_register(&parts, 0).or_else(|| {
                    let (a, b) = (per_register(&parts[..p], 0)?, per_register(&parts[p..], p)?);
                    Some(format!("if r < {p} {{ {a} }} else {{ {b} }}"))
                }),
                _ => None,
            };
            if let Some(e) = end
                && typed
                && let Some(t) = rolled
            {
                out.push_str(&s[at..i]);
                out.push_str(&format!("core::array::from_fn(|r| {t})"));
                at = e + 1;
                i = e + 1;
                continue;
            }
        }
        i += 1;
    }
    out.push_str(&s[at..]);
    out
}

/// The operations on each register that the prelude has as one of the registers' arrays (`and_r`): each of
/// `uint32x4_t`s to a `uint32x4_t`, and its number of operands.
const EACH: [(&str, usize); 27] = [
    ("vcneq_u32", 2), ("vmulhiq_u32", 2), ("vadcq_u32", 3), ("vsbcq_u32", 3), ("vlt64q_u32", 4), ("vlt64sq_u32", 4), ("veq64q_u32", 4),
    ("vandq_u32", 2), ("vorrq_u32", 2), ("veorq_u32", 2), ("vbicq_u32", 2), ("vmvnq_u32", 1), ("vbslq_u32", 3),
    ("vaddq_u32", 2), ("vsubq_u32", 2), ("vmulq_u32", 2), ("vmlaq_u32", 3), ("vmaxq_u32", 2), ("vminq_u32", 2),
    ("vceqq_u32", 2), ("vcltq_u32", 2), ("vcleq_u32", 2), ("vcgtq_u32", 2), ("vcgeq_u32", 2), ("vtstq_u32", 2),
    ("vuzp1q_u32", 2), ("vuzp2q_u32", 2),
];

/// Operation `op`'s name as the prelude's function over the registers (`vandq_u32`: `and_r`).
fn each_name(op: &str) -> String {
    format!("{}_r", &op[1..op.len() - 5])
}

/// The prelude's functions of each register (`EACH`), and of a 64-bit value's `2 * p` registers: one blended under a
/// mask of `p` (`bsl_w`), and the halves joined (`cat_w`).
/// A gather's or scatter's function of the prelude, `name`, of arguments `args` (each a name, its registers, or a scalar's
/// type) and its result's registers, its body `body` over them: inlined, and called as `{name}_o` (a library of many
/// kernels' functions: `rsa`'s `Mo::called`). On NEON the called one is a function of the C ABI, each register an
/// argument (in `v0`-`v7`, where the Rust ABI passes vectors through memory), behind a wrapper of the arrays inlined: a
/// gather is a load a lane either way, the call's cost a few of them, and inlined each was some 350 bytes of code.
/// Elsewhere both are inlined, as the target's own gathers are.
fn called(o: &mut String, t: Target, name: &str, args: &[(&str, u32, Option<&str>)], ret: Option<u32>, body: &str) {
    let ty = |n: u32, s: Option<&str>| s.map_or_else(|| format!("[uint32x4_t; {n}]"), str::to_string);
    let decl: Vec<String> = args.iter().map(|&(a, n, s)| format!("{a}: {}", ty(n, s))).collect();
    let names: Vec<&str> = args.iter().map(|&(a, _, _)| a).collect();
    let ret = ret.map_or_else(String::new, |n| format!(" -> [uint32x4_t; {n}]"));
    o.push_str(&format!("#[inline(always)]\nunsafe fn {name}({}){ret} {{\n\t{body}\n}}\n", decl.join(", ")));
    if t != Target::Neon {
        o.push_str(&format!("#[inline(always)]\nunsafe fn {name}_o({}){ret} {{\n\t{name}({})\n}}\n", decl.join(", "), names.join(", ")));
        return;
    }
    let regs: Vec<String> = args.iter().flat_map(|&(a, n, s)| if s.is_some() { vec![format!("{a}: {}", ty(n, s))] } else { (0..n).map(|r| format!("{a}{r}: uint32x4_t")).collect() }).collect();
    let pass: Vec<String> = args.iter().flat_map(|&(a, n, s)| if s.is_some() { vec![a.to_string()] } else { (0..n).map(|r| format!("{a}[{r}]")).collect() }).collect();
    let rebuild: Vec<String> = args.iter().filter(|&&(_, _, s)| s.is_none()).map(|&(a, n, _)| format!("let {a} = R([{}]);", (0..n).map(|r| format!("{a}{r}")).collect::<Vec<_>>().join(", "))).collect();
    o.push_str(&format!("#[inline(always)]\nunsafe fn {name}_o({}){ret} {{\n\t{name}_c({})\n}}\n", decl.join(", "), pass.join(", ")));
    o.push_str(&format!("#[inline(never)]\nunsafe extern \"C\" fn {name}_c({}){ret} {{\n\t{}\n\t{name}({})\n}}\n", regs.join(", "), rebuild.join("\n\t"), names.join(", ")));
}

fn each_prelude(t: Target, p: u32, generic: bool) -> String {
    let l = t.lanes();
    let mut o = String::new();
    if generic {
    o.push_str("/// Operations of one register NEON has as several: `!=`; a product's high half; a 64-bit value's high half of a sum\n/// (less its low half's carry) and of a difference (plus its borrow); and the order and the equality of 64-bit values\n/// of their halves (the high halves' order, signed or not, or where they are equal the low halves').\n");
    for (name, args, body) in [
        ("vcneq_u32", "a: uint32x4_t, b: uint32x4_t", "vmvnq_u32(vceqq_u32(a, b))"),
        // NEON's of its widening products; another target's module has its own.
        ("vmulhiq_u32", "a: uint32x4_t, b: uint32x4_t", "vuzp2q_u32(vreinterpretq_u32_u64(vmull_u32(vget_low_u32(a), vget_low_u32(b))), vreinterpretq_u32_u64(vmull_high_u32(a, b)))"),
        // P2/P3/P9: NEON popcnt, f32 arithmetic/FMA, and intra-register shuffles (other targets export their own).
        ("vpopcntq_u32", "a: uint32x4_t", "vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(a))))"),
        ("vfaddq_f32_bits", "a: uint32x4_t, b: uint32x4_t", "vreinterpretq_u32_f32(vaddq_f32(vreinterpretq_f32_u32(a), vreinterpretq_f32_u32(b)))"),
        ("vfsubq_f32_bits", "a: uint32x4_t, b: uint32x4_t", "vreinterpretq_u32_f32(vsubq_f32(vreinterpretq_f32_u32(a), vreinterpretq_f32_u32(b)))"),
        ("vfmulq_f32_bits", "a: uint32x4_t, b: uint32x4_t", "vreinterpretq_u32_f32(vmulq_f32(vreinterpretq_f32_u32(a), vreinterpretq_f32_u32(b)))"),
        ("vfdivq_f32_bits", "a: uint32x4_t, b: uint32x4_t", "vreinterpretq_u32_f32(vdivq_f32(vreinterpretq_f32_u32(a), vreinterpretq_f32_u32(b)))"),
        ("vsqrtq_f32_bits", "a: uint32x4_t", "vreinterpretq_u32_f32(vsqrtq_f32(vreinterpretq_f32_u32(a)))"),
        ("vfmaq_f32_bits", "a: uint32x4_t, b: uint32x4_t, c: uint32x4_t", "vreinterpretq_u32_f32(vfmaq_f32(vreinterpretq_f32_u32(c), vreinterpretq_f32_u32(a), vreinterpretq_f32_u32(b)))"),
        ("vfminq_f32_bits", "a: uint32x4_t, b: uint32x4_t", "vreinterpretq_u32_f32(vminnmq_f32(vreinterpretq_f32_u32(a), vreinterpretq_f32_u32(b)))"),
        ("vfmaxq_f32_bits", "a: uint32x4_t, b: uint32x4_t", "vreinterpretq_u32_f32(vmaxnmq_f32(vreinterpretq_f32_u32(a), vreinterpretq_f32_u32(b)))"),
        ("vfcmpeqq_f32_bits", "a: uint32x4_t, b: uint32x4_t", "vceqq_f32(vreinterpretq_f32_u32(a), vreinterpretq_f32_u32(b))"),
        ("vfcmpneq_f32_bits", "a: uint32x4_t, b: uint32x4_t", "vmvnq_u32(vceqq_f32(vreinterpretq_f32_u32(a), vreinterpretq_f32_u32(b)))"),
        ("vfcmpltq_f32_bits", "a: uint32x4_t, b: uint32x4_t", "vcltq_f32(vreinterpretq_f32_u32(a), vreinterpretq_f32_u32(b))"),
        ("vfcmpleq_f32_bits", "a: uint32x4_t, b: uint32x4_t", "vcleq_f32(vreinterpretq_f32_u32(a), vreinterpretq_f32_u32(b))"),
        ("vfcmpgtq_f32_bits", "a: uint32x4_t, b: uint32x4_t", "vcgtq_f32(vreinterpretq_f32_u32(a), vreinterpretq_f32_u32(b))"),
        ("vfcmpgeq_f32_bits", "a: uint32x4_t, b: uint32x4_t", "vcgeq_f32(vreinterpretq_f32_u32(a), vreinterpretq_f32_u32(b))"),
        ("vcvtq_f32_s32_bits", "a: uint32x4_t", "vreinterpretq_u32_f32(vcvtq_f32_s32(vreinterpretq_s32_u32(a)))"),
        ("vcvtq_f32_u32_bits", "a: uint32x4_t", "vreinterpretq_u32_f32(vcvtq_f32_u32(a))"),
        ("vcvtq_s32_f32_bits", "a: uint32x4_t", "vreinterpretq_u32_s32(vcvtq_s32_f32(vreinterpretq_f32_u32(a)))"),
        ("vcvtq_u32_f32_bits", "a: uint32x4_t", "vcvtq_u32_f32(vreinterpretq_f32_u32(a))"),
        ("vshuf_xor1_u32", "a: uint32x4_t", "vrev64q_u32(a)"),
        ("vshuf_xor2_u32", "a: uint32x4_t", "vextq_u32::<2>(a, a)"),
        ("vshuf_up1_u32", "prev: uint32x4_t, cur: uint32x4_t", "vextq_u32::<3>(prev, cur)"),
        ("vshuf_up1_first_u32", "cur: uint32x4_t", "vextq_u32::<3>(vdupq_laneq_u32::<0>(cur), cur)"),
        ("vshuf_up2_u32", "prev: uint32x4_t, cur: uint32x4_t", "vextq_u32::<2>(prev, cur)"),
        ("vshuf_up2_first_u32", "cur: uint32x4_t", "vcombine_u32(vget_low_u32(cur), vget_low_u32(cur))"),
        ("vadcq_u32", "a: uint32x4_t, b: uint32x4_t, c: uint32x4_t", "vsubq_u32(vaddq_u32(a, b), c)"),
        ("vsbcq_u32", "a: uint32x4_t, b: uint32x4_t, c: uint32x4_t", "vaddq_u32(vsubq_u32(a, b), c)"),
        ("vlt64q_u32", "al: uint32x4_t, ah: uint32x4_t, bl: uint32x4_t, bh: uint32x4_t", "vorrq_u32(vcltq_u32(ah, bh), vandq_u32(vceqq_u32(ah, bh), vcltq_u32(al, bl)))"),
        ("vlt64sq_u32", "al: uint32x4_t, ah: uint32x4_t, bl: uint32x4_t, bh: uint32x4_t", "vorrq_u32(vcltq_s32(vreinterpretq_s32_u32(ah), vreinterpretq_s32_u32(bh)), vandq_u32(vceqq_u32(ah, bh), vcltq_u32(al, bl)))"),
        ("veq64q_u32", "al: uint32x4_t, ah: uint32x4_t, bl: uint32x4_t, bh: uint32x4_t", "vandq_u32(vceqq_u32(al, bl), vceqq_u32(ah, bh))"),
    ] {
        if t == Target::Avx512 && matches!(name, "vlt64q_u32" | "vlt64sq_u32" | "veq64q_u32") {
            continue;
        }
        if t != Target::Neon
            && matches!(
                name,
                "vmulhiq_u32"
                    | "vpopcntq_u32"
                    | "vfaddq_f32_bits"
                    | "vfsubq_f32_bits"
                    | "vfmulq_f32_bits"
                    | "vfdivq_f32_bits"
                    | "vsqrtq_f32_bits"
                    | "vfmaq_f32_bits"
                    | "vfminq_f32_bits"
                    | "vfmaxq_f32_bits"
                    | "vfcmpeqq_f32_bits"
                    | "vfcmpneq_f32_bits"
                    | "vfcmpltq_f32_bits"
                    | "vfcmpleq_f32_bits"
                    | "vfcmpgtq_f32_bits"
                    | "vfcmpgeq_f32_bits"
                    | "vcvtq_f32_s32_bits"
                    | "vcvtq_f32_u32_bits"
                    | "vcvtq_s32_f32_bits"
                    | "vcvtq_u32_f32_bits"
                    | "vshuf_xor1_u32"
                    | "vshuf_xor2_u32"
                    | "vshuf_up1_u32"
                    | "vshuf_up1_first_u32"
                    | "vshuf_up2_u32"
                    | "vshuf_up2_first_u32"
            )
        {
            continue;
        }
        o.push_str(&format!("#[inline(always)]\nunsafe fn {name}({args}) -> uint32x4_t {{\n\t{body}\n}}\n"));
    }
    o.push_str(&format!("/// The zero register.\nconst Z: uint32x4_t = unsafe {{ core::mem::transmute::<[u32; {l}], uint32x4_t>([0; {l}]) }};\n"));
    }
    let ps = p.to_string();
    let qs = (2 * p).to_string();
    o.push_str(&format!("/// A value in every lane.\n#[inline(always)]\nunsafe fn splat(x: u32) -> [uint32x4_t; {p}] {{\n\t[vdupq_n_u32(x); {p}]\n}}\n"));
    o.push_str(&format!("/// A 64-bit value in every lane: its halves.\n#[inline(always)]\nunsafe fn splat64(v: u64) -> [uint32x4_t; {q}] {{\n\t{}\n}}\n", loop_regs(&qs, &format!("vdupq_n_u32(if r < {p} {{ v as u32 }} else {{ (v >> 32) as u32 }})")), q = 2 * p));
    o.push_str(&format!("/// Lanes `f + j`.\n#[inline(always)]\nunsafe fn iota(f: u32) -> [uint32x4_t; {p}] {{\n\t{}\n}}\n", loop_regs(&ps, "vaddq_u32(vdupq_n_u32(f), vld1q_u32(LANE[r].as_ptr()))")));
    o.push_str(&format!("/// An array's first registers, and those from its {p}th (a 64-bit value's halves).\n#[inline(always)]\nunsafe fn lo<const N: usize, const M: usize>(a: [uint32x4_t; M]) -> [uint32x4_t; N] {{\n\t{}\n}}\n#[inline(always)]\nunsafe fn hi<const N: usize, const M: usize>(a: [uint32x4_t; M]) -> [uint32x4_t; N] {{\n\t{}\n}}\n", loop_regs("N", "a[r]"), loop_regs("N", &format!("a[r + {p}]"))));
    for (op, n) in EACH.iter().filter(|_| generic) {
        let args: Vec<String> = (0..*n).map(|k| format!("a{k}: [uint32x4_t; N]")).collect();
        let at: Vec<String> = (0..*n).map(|k| format!("a{k}[r]")).collect();
        o.push_str(&format!("/// `{op}` over the registers.\n#[inline(always)]\nunsafe fn {}<const N: usize>({}) -> [uint32x4_t; N] {{\n\t{}\n}}\n", each_name(op), args.join(", "), loop_regs("N", &format!("{op}({})", at.join(", ")))));
    }
    if t == Target::Scalar && p == 1 {
        o.push_str("/// At 1 lane, the active lane's index is `a` directly.\n#[inline(always)]\nunsafe fn ix_on(_k: [uint32x4_t; 1], a: [uint32x4_t; 1]) -> [uint32x4_t; 1] {\n\ta\n}\n");
    } else {
        o.push_str(&format!("/// The lanes' indexes `a` where mask `k` is on, else the largest of those (a lane that does not run loads where one that does\n/// does).\n#[inline(always)]\nunsafe fn ix_on(k: [uint32x4_t; {p}], a: [uint32x4_t; {p}]) -> [uint32x4_t; {p}] {{\n\tlet s = vdupq_n_u32(maxv_on(&k, &a));\n\t{}\n}}\n", loop_regs(&ps, "vbslq_u32(k[r], a[r], s)")));
    }
    // Each lane's element at `b` plus its index times `s`: a load a lane, into its lane (no test of whether the lanes'
    // indexes are one: a gather's are each lane's own, and its test cost more than the loads it saved).
    for (name, ty, ext) in [("u8", "u8", ""), ("i8", "i8", " as i32"), ("u16", "u16", ""), ("i16", "i16", " as i32"), ("u32", "u32", ""), ("u64", "u64", "")] {
        let wide = ty == "u64";
        let (n, w) = if wide { (2 * p, 2 * l * p) } else { (p, l * p) };
        let put = if wide { format!("g[j] = v as u32;\n\t\tg[{} + j] = (v >> 32) as u32;", l * p) } else { format!("g[j] = v{ext} as u32;") };
        if t == Target::Scalar && p == 1 {
            let ret_expr = if wide { "regs2([v as u32, (v >> 32) as u32])".to_string() } else { format!("regs1([v{ext} as u32])") };
            o.push_str(&format!(
                "#[inline(always)]\nunsafe fn ld_{name}(b: *const u8, ix: [uint32x4_t; 1], s: usize) -> [uint32x4_t; {n}] {{\n\tlet v = (b.add(ix[0] as usize * s) as *const {ty}).read_unaligned();\n\t{ret_expr}\n}}\n"
            ));
        } else if name == "u32" && t == Target::Sve2 {
            // P2: Hardware SVE2 `ld1w` SIMD gather when stride == 4 (on x86-64, straight-line unrolled loads
            // below avoid `gather_u32`'s serial `while k != 0` bit-scan chain when all lanes are active).
            o.push_str(&format!(
                "#[inline]\nunsafe fn ld_{name}(b: *const u8, ix: [uint32x4_t; {p}], s: usize) -> [uint32x4_t; {n}] {{\n\tif s == 4 {{\n\t\tlet all = vdupq_n_u32(u32::MAX);\n\t\treturn {};\n\t}}\n\tlet a = words{p}(ix);\n\tlet mut g = [0u32; {w}];\n\tfor j in 0..{} {{\n\t\tlet v = (b.add(a[j] as usize * s) as *const {ty}).read_unaligned();\n\t\t{put}\n\t}}\n\tregs{n}(g)\n}}\n",
                loop_regs(&n.to_string(), "gather_u32(b as *const u32, ix[r], all)"),
                l * p
            ));
        } else if !wide && p == 1 && matches!(t, Target::Avx512 | Target::Avx2) {
            let pack = if t == Target::Avx512 { "vpack16_u32" } else { "vpack8_u32" };
            o.push_str(&format!("#[inline]\nunsafe fn ld_{name}(b: *const u8, ix: [uint32x4_t; {p}], s: usize) -> [uint32x4_t; {n}] {{\n\tlet a = words{p}(ix);\n\tlet mut g = [0u32; {w}];\n\tfor j in 0..{} {{\n\t\tlet v = (b.add(a[j] as usize * s) as *const {ty}).read_unaligned();\n\t\t{put}\n\t}}\n\tR([{pack}(g)])\n}}\n", l * p));
        } else if wide && p == 1 && matches!(t, Target::Avx512 | Target::Avx2) {
            let pack = if t == Target::Avx512 { "vpack16_u32" } else { "vpack8_u32" };
            o.push_str(&format!("#[inline]\nunsafe fn ld_{name}(b: *const u8, ix: [uint32x4_t; {p}], s: usize) -> [uint32x4_t; {n}] {{\n\tlet a = words{p}(ix);\n\tlet (mut gl, mut gh) = ([0u32; {l}], [0u32; {l}]);\n\tfor j in 0..{l} {{\n\t\tlet v = (b.add(a[j] as usize * s) as *const {ty}).read_unaligned();\n\t\tgl[j] = v as u32;\n\t\tgh[j] = (v >> 32) as u32;\n\t}}\n\tR([{pack}(gl), {pack}(gh)])\n}}\n"));
        } else {
            o.push_str(&format!("#[inline]\nunsafe fn ld_{name}(b: *const u8, ix: [uint32x4_t; {p}], s: usize) -> [uint32x4_t; {n}] {{\n\tlet a = words{p}(ix);\n\tlet mut g = [0u32; {w}];\n\tfor j in 0..{} {{\n\t\tlet v = (b.add(a[j] as usize * s) as *const {ty}).read_unaligned();\n\t\t{put}\n\t}}\n\tregs{n}(g)\n}}\n", l * p));
        }
    }
    // Each lane's element at its address (`at(j)`, lane `j`'s), and stores there: in the lanes mask `k` has on (a
    // lane off writes a word of the stack's, no branch: its address opaque, so the select stays one), or in all.
    let has_all_eq = matches!(t, Target::Avx512 | Target::Avx2 | Target::Neon | Target::Sve2);
    for (name, ty, ext) in [("u8", "u8", ""), ("i8", "i8", " as i32"), ("u16", "u16", ""), ("i16", "i16", " as i32"), ("u32", "u32", ""), ("u64", "u64", "")] {
        let wide = ty == "u64";
        let (n, w) = if wide { (2 * p, 2 * l * p) } else { (p, l * p) };
        let put = if wide { format!("g[j] = v as u32;\n\t\tg[{} + j] = (v >> 32) as u32;", l * p) } else { format!("g[j] = v{ext} as u32;") };
        if t == Target::Scalar && p == 1 {
            let ret_expr = if wide { "regs2([v as u32, (v >> 32) as u32])".to_string() } else { format!("regs1([v{ext} as u32])") };
            o.push_str(&format!("#[inline(always)]\nunsafe fn ldj_{name}(mut at: impl FnMut(usize) -> *const u8) -> [uint32x4_t; {n}] {{\n\tlet v = (at(0) as *const {ty}).read_unaligned();\n\t{ret_expr}\n}}\n"));
        } else if !wide && p == 1 && matches!(t, Target::Avx512 | Target::Avx2) {
            let pack = if t == Target::Avx512 { "vpack16_u32" } else { "vpack8_u32" };
            o.push_str(&format!("#[inline]\nunsafe fn ldj_{name}(mut at: impl FnMut(usize) -> *const u8) -> [uint32x4_t; {n}] {{\n\tlet mut g = [0u32; {w}];\n\tfor j in 0..{} {{\n\t\tlet v = (at(j) as *const {ty}).read_unaligned();\n\t\t{put}\n\t}}\n\tR([{pack}(g)])\n}}\n", l * p));
        } else if wide && p == 1 && matches!(t, Target::Avx512 | Target::Avx2) {
            let pack = if t == Target::Avx512 { "vpack16_u32" } else { "vpack8_u32" };
            o.push_str(&format!("#[inline]\nunsafe fn ldj_{name}(mut at: impl FnMut(usize) -> *const u8) -> [uint32x4_t; {n}] {{\n\tlet (mut gl, mut gh) = ([0u32; {l}], [0u32; {l}]);\n\tfor j in 0..{l} {{\n\t\tlet v = (at(j) as *const {ty}).read_unaligned();\n\t\tgl[j] = v as u32;\n\t\tgh[j] = (v >> 32) as u32;\n\t}}\n\tR([{pack}(gl), {pack}(gh)])\n}}\n"));
        } else {
            o.push_str(&format!("#[inline]\nunsafe fn ldj_{name}(mut at: impl FnMut(usize) -> *const u8) -> [uint32x4_t; {n}] {{\n\tlet mut g = [0u32; {w}];\n\tfor j in 0..{} {{\n\t\tlet v = (at(j) as *const {ty}).read_unaligned();\n\t\t{put}\n\t}}\n\tregs{n}(g)\n}}\n", l * p));
        }
        let splat_ret = if wide { "splat64(v)".to_string() } else { format!("splat(v{ext} as u32)") };
        let zero_ret = if wide { "splat64(0)".to_string() } else { "splat(0)".to_string() };
        let lda_body = if has_all_eq {
            format!("let (eq, p0) = all_eq_w(a);\n\tif eq {{\n\t\tif !any(&k) {{\n\t\t\treturn {zero_ret};\n\t\t}}\n\t\tlet v = (p0 as *const {ty}).read_unaligned();\n\t\treturn {splat_ret};\n\t}}\n\tlet at = addrs_w(a, k);\n\tldj_{name}(|j| at[j] as *const u8)")
        } else {
            format!("let at = addrs_w(a, k);\n\tldj_{name}(|j| at[j] as *const u8)")
        };
        let ldaf_body = if has_all_eq {
            format!("let (eq, p0) = all_eq_w(a);\n\tif eq {{\n\t\tlet v = (p0 as *const {ty}).read_unaligned();\n\t\treturn {splat_ret};\n\t}}\n\tlet at = addrs_w(a, [vdupq_n_u32(u32::MAX); {p}]);\n\tldj_{name}(|j| at[j] as *const u8)")
        } else {
            format!("let at = addrs_w(a, [vdupq_n_u32(u32::MAX); {p}]);\n\tldj_{name}(|j| at[j] as *const u8)")
        };
        called(&mut o, t, &format!("lda_{name}"), &[("a", 2 * p, None), ("k", p, None)], Some(n), &lda_body);
        called(&mut o, t, &format!("ldaf_{name}"), &[("a", 2 * p, None)], Some(n), &ldaf_body);
        called(&mut o, t, &format!("ldg_{name}"), &[("b", 0, Some("*const u8")), ("ix", p, None), ("s", 0, Some("usize"))], Some(n), &format!("ld_{name}(b, ix, s)"));
        if ext.is_empty() {
            let val = if wide { format!("(x[{} + j] as u64) << 32 | x[j] as u64", l * p) } else { format!("x[j] as {ty}") };
            if t == Target::Scalar && p == 1 {
                let sval = if wide { "(v[1] as u64) << 32 | v[0] as u64".to_string() } else { format!("v[0] as {ty}") };
                o.push_str(&format!("#[inline(always)]\nunsafe fn stj_{name}(k: [uint32x4_t; 1], v: [uint32x4_t; {n}], mut at: impl FnMut(usize) -> *mut u8) {{\n\tif k[0] != 0 {{\n\t\t(at(0) as *mut {ty}).write_unaligned({sval});\n\t}}\n}}\n"));
                o.push_str(&format!("#[inline(always)]\nunsafe fn stjf_{name}(v: [uint32x4_t; {n}], mut at: impl FnMut(usize) -> *mut u8) {{\n\t(at(0) as *mut {ty}).write_unaligned({sval});\n}}\n"));
            } else {
                o.push_str(&format!("#[inline]\nunsafe fn stj_{name}(k: [uint32x4_t; {p}], v: [uint32x4_t; {n}], mut at: impl FnMut(usize) -> *mut u8) {{\n\tlet (m, x) = (words{p}(k), words{n}(v));\n\tlet mut z = 0u64;\n\tlet sink = core::hint::black_box(&raw mut z) as *mut u8;\n\tfor j in 0..{} {{\n\t\t(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut {ty}).write_unaligned({val});\n\t}}\n}}\n", l * p));
                o.push_str(&format!("#[inline]\nunsafe fn stjf_{name}(v: [uint32x4_t; {n}], mut at: impl FnMut(usize) -> *mut u8) {{\n\tlet x = words{n}(v);\n\tfor j in 0..{} {{\n\t\t(at(j) as *mut {ty}).write_unaligned({val});\n\t}}\n}}\n", l * p));
            }
            called(&mut o, t, &format!("sta_{name}"), &[("a", 2 * p, None), ("k", p, None), ("v", n, None)], None, &format!("let at = addrs_w(a, k);\n\tstj_{name}(k, v, |j| at[j] as *mut u8)"));
            called(&mut o, t, &format!("staf_{name}"), &[("a", 2 * p, None), ("v", n, None)], None, &format!("let at = addrs_w(a, [vdupq_n_u32(u32::MAX); {p}]);\n\tstjf_{name}(v, |j| at[j] as *mut u8)"));
            called(&mut o, t, &format!("stg_{name}"), &[("b", 0, Some("*mut u8")), ("ix", p, None), ("s", 0, Some("usize")), ("k", p, None), ("v", n, None)], None, &format!("let i = words{p}(ix);\n\tstj_{name}(k, v, |j| b.wrapping_add(i[j] as usize * s))"));
            called(&mut o, t, &format!("stgf_{name}"), &[("b", 0, Some("*mut u8")), ("ix", p, None), ("s", 0, Some("usize")), ("v", n, None)], None, &format!("let i = words{p}(ix);\n\tstjf_{name}(v, |j| b.wrapping_add(i[j] as usize * s))"));
        }
    }
    if generic {
        o.push_str("/// Where a load reads when no lane of its mask runs (a block entered under a uniform branch none of its lanes\n/// takes): zeros, as a store's lanes that are off write to a sink. Its loads' constant offsets lie inside it.\npub(super) static NO_LANE: [u8; 4096] = [0; 4096];\n");
    }
    if t == Target::Scalar && p == 1 {
        o.push_str("/// The lane's address of its halves `lo` and `hi`; when mask `k` is off, `NO_LANE`'s.\n#[inline(always)]\nunsafe fn addrs(lo: [uint32x4_t; 1], hi: [uint32x4_t; 1], k: [uint32x4_t; 1]) -> [usize; 1] {\n\t[if k[0] != 0 { ((hi[0] as u64) << 32 | lo[0] as u64) as usize } else { NO_LANE.as_ptr() as usize }]\n}\n");
    } else if matches!(t, Target::Neon | Target::Sve2) {
        // Each pair of lanes' halves zipped into 64-bit lanes, a lane that does not run `NO_LANE`'s by a select, each
        // lane's address one move: an index of the first lane that runs read the halves through the stack, 47
        // instructions a gather of 8 lanes, 11% of the delta library's code.
        o.push_str(&format!("/// Each lane's address of its halves `lo` and `hi`; a lane mask `k` has off, `NO_LANE`'s.\n#[inline(always)]\nunsafe fn addrs(lo: [uint32x4_t; {p}], hi: [uint32x4_t; {p}], k: [uint32x4_t; {p}]) -> [usize; {w}] {{\n\tlet z = vdupq_n_u64(NO_LANE.as_ptr() as u64);\n\tlet mut a = [0usize; {w}];\n\tfor r in 0..{p} {{\n\t\tlet (v0, m0) = (vzip1q_u32(lo[r], hi[r]), vzip1q_u32(k[r], k[r]));\n\t\tlet (v1, m1) = (vzip2q_u32(lo[r], hi[r]), vzip2q_u32(k[r], k[r]));\n\t\tlet v0 = vbslq_u64(vreinterpretq_u64_u32(m0), vreinterpretq_u64_u32(v0), z);\n\t\tlet v1 = vbslq_u64(vreinterpretq_u64_u32(m1), vreinterpretq_u64_u32(v1), z);\n\t\ta[4 * r] = vgetq_lane_u64::<0>(v0) as usize;\n\t\ta[4 * r + 1] = vgetq_lane_u64::<1>(v0) as usize;\n\t\ta[4 * r + 2] = vgetq_lane_u64::<0>(v1) as usize;\n\t\ta[4 * r + 3] = vgetq_lane_u64::<1>(v1) as usize;\n\t}}\n\ta\n}}\n", w = l * p));
    } else if matches!(t, Target::Avx512 | Target::Avx2) {
        if p == 1 {
            o.push_str(&format!("/// Each lane's address of its halves `lo` and `hi`; a lane mask `k` has off, `NO_LANE`'s.\n#[inline(always)]\nunsafe fn addrs(lo: [uint32x4_t; 1], hi: [uint32x4_t; 1], k: [uint32x4_t; 1]) -> [usize; {l}] {{\n\tvzip_addrs_u64(lo[0], hi[0], k[0], NO_LANE.as_ptr() as u64)\n}}\n"));
        } else {
            o.push_str(&format!("/// Each lane's address of its halves `lo` and `hi`; a lane mask `k` has off, `NO_LANE`'s.\n#[inline(always)]\nunsafe fn addrs(lo: [uint32x4_t; {p}], hi: [uint32x4_t; {p}], k: [uint32x4_t; {p}]) -> [usize; {w}] {{\n\tlet mut a = [0usize; {w}];\n\tlet fb = NO_LANE.as_ptr() as u64;\n\tfor r in 0..{p} {{\n\t\tlet part = vzip_addrs_u64(lo[r], hi[r], k[r], fb);\n\t\tfor j in 0..{l} {{\n\t\t\ta[{l} * r + j] = part[j];\n\t\t}}\n\t}}\n\ta\n}}\n", w = l * p));
        }
    } else {
    o.push_str(&format!("/// Each lane's address of its halves `lo` and `hi`; a lane mask `k` has off, the first on's (none on: `NO_LANE`).\n#[inline(always)]\nunsafe fn addrs(lo: [uint32x4_t; {p}], hi: [uint32x4_t; {p}], k: [uint32x4_t; {p}]) -> [usize; {w}] {{\n\tlet (l, h, b) = (words{p}(lo), words{p}(hi), bits(&k));\n\tif b == 0 {{\n\t\treturn [NO_LANE.as_ptr() as usize; {w}];\n\t}}\n\tlet f = b.trailing_zeros() as usize % {w};\n\tlet mut a = [0usize; {w}];\n\tfor j in 0..{w} {{\n\t\tlet i = if b >> j & 1 != 0 {{ j }} else {{ f }};\n\t\ta[j] = ((h[i] as u64) << 32 | l[i] as u64) as usize;\n\t}}\n\ta\n}}\n", w = l * p));
    }
    if matches!(t, Target::Avx512 | Target::Avx2) {
        let q = 2 * p;
        if p == 1 {
            o.push_str(&format!("/// Whether every lane of 64-bit address vector `a` holds the same pointer, and lane 0's address.\n#[inline(always)]\nunsafe fn all_eq_w(a: [uint32x4_t; {q}]) -> (bool, u64) {{\n\tvpair_all_eq(a[0], a[1])\n}}\n"));
        } else {
            o.push_str(&format!("/// Whether every lane of 64-bit address vector `a` holds the same pointer, and lane 0's address.\n#[inline(always)]\nunsafe fn all_eq_w(a: [uint32x4_t; {q}]) -> (bool, u64) {{\n\tlet (mut eq, p0) = vpair_all_eq(a[0], a[{p}]);\n\tfor r in 1..{p} {{\n\t\tlet (er, pr) = vpair_all_eq(a[r], a[r + {p}]);\n\t\teq &= er && pr == p0;\n\t}}\n\t(eq, p0)\n}}\n"));
        }
    } else if matches!(t, Target::Neon | Target::Sve2) {
        let q = 2 * p;
        o.push_str(&format!("/// Whether every lane of 64-bit address vector `a` holds the same pointer, and lane 0's address.\n#[inline(always)]\nunsafe fn all_eq_w(a: [uint32x4_t; {q}]) -> (bool, u64) {{\n\tlet (l0, h0) = (vgetq_lane_u32::<0>(a[0]), vgetq_lane_u32::<0>(a[{p}]));\n\tlet (vl, vh) = (vdupq_n_u32(l0), vdupq_n_u32(h0));\n\tlet mut eq = vandq_u32(vceqq_u32(a[0], vl), vceqq_u32(a[{p}], vh));\n\tfor r in 1..{p} {{\n\t\teq = vandq_u32(eq, vandq_u32(vceqq_u32(a[r], vl), vceqq_u32(a[r + {p}], vh)));\n\t}}\n\t(vminvq_u32(eq) != 0, ((h0 as u64) << 32) | (l0 as u64))\n}}\n"));
    }
    if matches!(t, Target::Avx512 | Target::Avx2) {
        let q = 2 * p;
        let w = l * p;
        o.push_str("/// Software L1 prefetch of a uniform pointer (`ukl_prefetch`).\n#[inline(always)]\nunsafe fn prefetch_u(p: *const u8) {\n\tvprefetch_t0(p);\n}\n");
        o.push_str(&format!("/// Software L1 prefetch of each active lane's 64-bit pointer (`ukl_prefetch`).\n#[inline(always)]\nunsafe fn prefetch_w(a: [uint32x4_t; {q}], k: [uint32x4_t; {p}]) {{\n\tlet (eq, p0) = all_eq_w(a);\n\tif eq {{\n\t\tif any(&k) {{ vprefetch_t0(p0 as *const u8); }}\n\t\treturn;\n\t}}\n\tlet at = addrs_w(a, k);\n\tfor j in 0..{w} {{ vprefetch_t0(at[j] as *const u8); }}\n}}\n"));
    } else {
        let q = 2 * p;
        o.push_str("/// Software L1 prefetch of a uniform pointer (`ukl_prefetch`).\n#[inline(always)]\nunsafe fn prefetch_u(_p: *const u8) {}\n");
        o.push_str(&format!("/// Software L1 prefetch of each active lane's 64-bit pointer (`ukl_prefetch`).\n#[inline(always)]\nunsafe fn prefetch_w(_a: [uint32x4_t; {q}], _k: [uint32x4_t; {p}]) {{}}\n"));
    }
    o.push_str(&format!("/// Each lane's address of its 64-bit value `a`'s halves (`addrs`).\n#[inline(always)]\nunsafe fn addrs_w(a: [uint32x4_t; {q}], k: [uint32x4_t; {p}]) -> [usize; {w}] {{\n\taddrs(lo(a), hi(a), k)\n}}\n", q = 2 * p, w = l * p));
    if t == Target::Scalar && p == 1 {
        o.push_str("/// Whether every active lane of `k` holds the same `u32` value in `v` (1 lane: always true).\n#[inline(always)]\nunsafe fn all_eq_r(_v: &[uint32x4_t; 1], _k: &[uint32x4_t; 1]) -> bool {\n\ttrue\n}\n");
    } else {
        o.push_str(&format!("/// Whether every active lane of `k` holds the same `u32` value in `v` (empty mask: `true`).\n#[inline(always)]\nunsafe fn all_eq_r(v: &[uint32x4_t; {p}], k: &[uint32x4_t; {p}]) -> bool {{\n\tlet b = bits(k);\n\tif b == 0 {{\n\t\treturn true;\n\t}}\n\tlet f = b.trailing_zeros() as usize % {w};\n\tlet v0 = vdupq_n_u32(words{p}(*v)[f]);\n\tlet mut diff = [Z; {p}];\n\tfor r in 0..{p} {{\n\t\tdiff[r] = vandq_u32(k[r], veorq_u32(v[r], v0));\n\t}}\n\t!any(&diff)\n}}\n", w = l * p));
    }
    o.push_str(&format!("#[inline(always)]\nunsafe fn bsl_w(k: [uint32x4_t; {p}], a: [uint32x4_t; {q}], b: [uint32x4_t; {q}]) -> [uint32x4_t; {q}] {{\n\t{}\n}}\n", loop_regs(&qs, &format!("vbslq_u32(k[r % {p}], a[r], b[r])")), q = 2 * p));
    // A 64-bit value's sum (a carry out of the low halves where their sum is below an addend), difference (a
    // borrow where the low half is below the other), product, shifts, order and equality in each lane, of its halves.
    let q = 2 * p;
    if t == Target::Avx512 {
        o.push_str(&format!("/// Each lane's 64-bit values' sum, difference, product, shifts, order and equality, of their halves.\n#[inline(always)]\nunsafe fn add64(a: [uint32x4_t; {q}], b: [uint32x4_t; {q}]) -> [uint32x4_t; {q}] {{\n\tlet mut out = [Z; {q}];\n\tfor r in 0..{p} {{\n\t\tlet (lo, hi) = vadd64_pair(a[r], a[r + {p}], b[r], b[r + {p}]);\n\t\tout[r] = lo;\n\t\tout[r + {p}] = hi;\n\t}}\n\tout\n}}\n"));
        o.push_str(&format!("#[inline(always)]\nunsafe fn sub64(a: [uint32x4_t; {q}], b: [uint32x4_t; {q}]) -> [uint32x4_t; {q}] {{\n\tlet mut out = [Z; {q}];\n\tfor r in 0..{p} {{\n\t\tlet (lo, hi) = vsub64_pair(a[r], a[r + {p}], b[r], b[r + {p}]);\n\t\tout[r] = lo;\n\t\tout[r + {p}] = hi;\n\t}}\n\tout\n}}\n"));
    } else {
        o.push_str(&format!("/// Each lane's 64-bit values' sum, difference, product, shifts, order and equality, of their halves.\n#[inline(always)]\nunsafe fn add64(a: [uint32x4_t; {q}], b: [uint32x4_t; {q}]) -> [uint32x4_t; {q}] {{\n\tlet mut out = [Z; {q}];\n\tfor r in 0..{p} {{\n\t\tlet lo = vaddq_u32(a[r], b[r]);\n\t\tout[r] = lo;\n\t\tout[r + {p}] = vadcq_u32(a[r + {p}], b[r + {p}], vcltq_u32(lo, a[r]));\n\t}}\n\tout\n}}\n"));
        o.push_str(&format!("#[inline(always)]\nunsafe fn sub64(a: [uint32x4_t; {q}], b: [uint32x4_t; {q}]) -> [uint32x4_t; {q}] {{\n\t{}\n}}\n", loop_regs(&qs, &format!("if r < {p} {{ vsubq_u32(a[r], b[r]) }} else {{ vsbcq_u32(a[r], b[r], vcltq_u32(a[r - {p}], b[r - {p}])) }}"))));
    }
    if matches!(t, Target::Avx2 | Target::Avx512 | Target::Wasm) {
        o.push_str(&format!("#[inline(always)]\nunsafe fn mul64(a: [uint32x4_t; {q}], b: [uint32x4_t; {q}]) -> [uint32x4_t; {q}] {{\n\tlet mut out = [Z; {q}];\n\tfor r in 0..{p} {{\n\t\tlet (lo, hi) = vmul64_pair(a[r], a[r + {p}], b[r], b[r + {p}]);\n\t\tout[r] = lo;\n\t\tout[r + {p}] = hi;\n\t}}\n\tout\n}}\n"));
    } else if t == Target::Neon {
        o.push_str(&format!("#[inline(always)]\nunsafe fn mul64(a: [uint32x4_t; {q}], b: [uint32x4_t; {q}]) -> [uint32x4_t; {q}] {{\n\tlet mut out = [Z; {q}];\n\tfor r in 0..{p} {{\n\t\tlet p0 = vreinterpretq_u32_u64(vmull_u32(vget_low_u32(a[r]), vget_low_u32(b[r])));\n\t\tlet p1 = vreinterpretq_u32_u64(vmull_high_u32(a[r], b[r]));\n\t\tout[r] = vuzp1q_u32(p0, p1);\n\t\tout[r + {p}] = vmlaq_u32(vmlaq_u32(vuzp2q_u32(p0, p1), a[r], b[r + {p}]), b[r], a[r + {p}]);\n\t}}\n\tout\n}}\n"));
    } else {
        o.push_str(&format!("#[inline(always)]\nunsafe fn mul64(a: [uint32x4_t; {q}], b: [uint32x4_t; {q}]) -> [uint32x4_t; {q}] {{\n\t{}\n}}\n", loop_regs(&qs, &format!("if r < {p} {{ vmulq_u32(a[r], b[r]) }} else {{ vmlaq_u32(vmlaq_u32(vmulhiq_u32(a[r - {p}], b[r - {p}]), a[r - {p}], b[r]), b[r - {p}], a[r]) }}"))));
    }
    // A shift by one count `c` below 64: `c == 0` and `c == 32` fold to zero-instruction register moves,
    // and x86 uses single-direction scalar-count shifts (`vpslld`/`vpsrld`/`vpsrad`) instead of 5-op `vshlq_u32`.
    // Built with `loop_regs` (no `core::array::from_fn`) so AVX-512 functions never emit out-of-line `try_from_fn` calls.
    if matches!(t, Target::Avx2 | Target::Avx512) {
        o.push_str(&format!("#[inline(always)]\nunsafe fn shl64(a: [uint32x4_t; {q}], c: u32) -> [uint32x4_t; {q}] {{\n\tlet c = c & 63;\n\tif c == 0 {{ return a; }}\n\tif c == 32 {{ return {}; }}\n\tif c > 32 {{ return {}; }}\n\t{}\n}}\n",
            loop_regs(&qs, &format!("if r < {p} {{ Z }} else {{ a[r - {p}] }}")),
            loop_regs(&qs, &format!("if r < {p} {{ Z }} else {{ vshl_u32_s(a[r - {p}], c - 32) }}")),
            loop_regs(&qs, &format!("if r < {p} {{ vshl_u32_s(a[r], c) }} else {{ vorrq_u32(vshl_u32_s(a[r], c), vshr_u32_s(a[r - {p}], 32 - c)) }}"))));
        o.push_str(&format!("#[inline(always)]\nunsafe fn shr64(a: [uint32x4_t; {q}], c: u32) -> [uint32x4_t; {q}] {{\n\tlet c = c & 63;\n\tif c == 0 {{ return a; }}\n\tif c == 32 {{ return {}; }}\n\tif c > 32 {{ return {}; }}\n\t{}\n}}\n",
            loop_regs(&qs, &format!("if r < {p} {{ a[r + {p}] }} else {{ Z }}")),
            loop_regs(&qs, &format!("if r < {p} {{ vshr_u32_s(a[r + {p}], c - 32) }} else {{ Z }}")),
            loop_regs(&qs, &format!("if r < {p} {{ vorrq_u32(vshr_u32_s(a[r], c), vshl_u32_s(a[r + {p}], 32 - c)) }} else {{ vshr_u32_s(a[r], c) }}"))));
        o.push_str(&format!("#[inline(always)]\nunsafe fn sar64(a: [uint32x4_t; {q}], c: u32) -> [uint32x4_t; {q}] {{\n\tlet c = c & 63;\n\tif c == 0 {{ return a; }}\n\tif c >= 32 {{ return {}; }}\n\t{}\n}}\n",
            loop_regs(&qs, &format!("if r < {p} {{ vsar_u32_s(a[r + {p}], c - 32) }} else {{ vsar_u32_s(a[r], 31) }}")),
            loop_regs(&qs, &format!("if r < {p} {{ vorrq_u32(vshr_u32_s(a[r], c), vshl_u32_s(a[r + {p}], 32 - c)) }} else {{ vsar_u32_s(a[r], c) }}"))));
    } else {
        o.push_str(&format!("#[inline(always)]\nunsafe fn shl64(a: [uint32x4_t; {q}], c: u32) -> [uint32x4_t; {q}] {{\n\tlet c = c & 63;\n\tif c == 0 {{ return a; }}\n\tif c == 32 {{ return {}; }}\n\tlet (s, d) = (vdupq_n_s32(c as i32), vdupq_n_s32(c as i32 - 32));\n\t{}\n}}\n",
            loop_regs(&qs, &format!("if r < {p} {{ Z }} else {{ a[r - {p}] }}")),
            loop_regs(&qs, &format!("if r < {p} {{ vshlq_u32(a[r], s) }} else {{ vorrq_u32(vshlq_u32(a[r], s), vshlq_u32(a[r - {p}], d)) }}"))));
        o.push_str(&format!("#[inline(always)]\nunsafe fn shr64(a: [uint32x4_t; {q}], c: u32) -> [uint32x4_t; {q}] {{\n\tlet c = c & 63;\n\tif c == 0 {{ return a; }}\n\tif c == 32 {{ return {}; }}\n\tlet (n, u) = (vdupq_n_s32(-(c as i32)), vdupq_n_s32(32 - c as i32));\n\t{}\n}}\n",
            loop_regs(&qs, &format!("if r < {p} {{ a[r + {p}] }} else {{ Z }}")),
            loop_regs(&qs, &format!("if r < {p} {{ vorrq_u32(vshlq_u32(a[r], n), vshlq_u32(a[r + {p}], u)) }} else {{ vshlq_u32(a[r], n) }}"))));
        o.push_str(&format!("#[inline(always)]\nunsafe fn sar64(a: [uint32x4_t; {q}], c: u32) -> [uint32x4_t; {q}] {{\n\tlet c = c & 63;\n\tif c == 0 {{ return a; }}\n\tlet sr = |x: uint32x4_t, k: i32| vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32(x), vdupq_n_s32(-k)));\n\tif c >= 32 {{\n\t\treturn {};\n\t}}\n\t{}\n}}\n",
            loop_regs(&qs, &format!("if r < {p} {{ sr(a[r + {p}], c as i32 - 32) }} else {{ sr(a[r], 31) }}")),
            loop_regs(&qs, &format!("if r < {p} {{ vorrq_u32(vshlq_u32(a[r], vdupq_n_s32(-(c as i32))), vshlq_u32(a[r + {p}], vdupq_n_s32(32 - c as i32))) }} else {{ sr(a[r], c as i32) }}"))));
    }
    // A shift by each lane's count (below 64).
    o.push_str(&format!("#[inline(always)]\nunsafe fn shlv64(a: [uint32x4_t; {q}], c: [uint32x4_t; {p}]) -> [uint32x4_t; {q}] {{\n\tlet mut _o = R([Z; {q}]);\n\tlet mut r = 0usize;\n\twhile r < {q} {{\n\t\tlet c = vreinterpretq_s32_u32(vandq_u32(c[r % {p}], vdupq_n_u32(63)));\n\t\t_o.0[r] = if r < {p} {{ vshlq_u32(a[r], c) }} else {{ vorrq_u32(vshlq_u32(a[r], c), vshlq_u32(a[r - {p}], vsubq_s32(c, vdupq_n_s32(32)))) }};\n\t\tr += 1;\n\t}}\n\t_o\n}}\n"));
    o.push_str(&format!("#[inline(always)]\nunsafe fn shrv64(a: [uint32x4_t; {q}], c: [uint32x4_t; {p}]) -> [uint32x4_t; {q}] {{\n\tlet mut _o = R([Z; {q}]);\n\tlet mut r = 0usize;\n\twhile r < {q} {{\n\t\tlet c = vreinterpretq_s32_u32(vandq_u32(c[r % {p}], vdupq_n_u32(63)));\n\t\t_o.0[r] = if r < {p} {{ vorrq_u32(vshlq_u32(a[r], vnegq_s32(c)), vshlq_u32(a[r + {p}], vsubq_s32(vdupq_n_s32(32), c))) }} else {{ vshlq_u32(a[r], vnegq_s32(c)) }};\n\t\tr += 1;\n\t}}\n\t_o\n}}\n"));
    o.push_str(&format!("#[inline(always)]\nunsafe fn sarv64(a: [uint32x4_t; {q}], c: [uint32x4_t; {p}]) -> [uint32x4_t; {q}] {{\n\tlet sr = |x: uint32x4_t, k: int32x4_t| vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32(x), vnegq_s32(k)));\n\tlet mut _o = R([Z; {q}]);\n\tlet mut r = 0usize;\n\twhile r < {q} {{\n\t\tlet c = vreinterpretq_s32_u32(vandq_u32(c[r % {p}], vdupq_n_u32(63)));\n\t\t_o.0[r] = if r < {p} {{\n\t\t\tlet big = vcgeq_s32(c, vdupq_n_s32(32));\n\t\t\tvbslq_u32(big, sr(a[r + {p}], vsubq_s32(c, vdupq_n_s32(32))), vorrq_u32(vshlq_u32(a[r], vnegq_s32(c)), vshlq_u32(a[r + {p}], vsubq_s32(vdupq_n_s32(32), c))))\n\t\t}} else {{\n\t\t\tsr(a[r], c)\n\t\t}};\n\t\tr += 1;\n\t}}\n\t_o\n}}\n"));
    o.push_str(&format!("/// Each lane's signed 32-bit value as 64 bits.\n#[inline(always)]\nunsafe fn sx64(a: [uint32x4_t; {p}]) -> [uint32x4_t; {q}] {{\n\t{}\n}}\n", loop_regs(&qs, &format!("if r < {p} {{ a[r] }} else {{ vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(a[r - {p}]))) }}"))));
    for (name, f, not) in [("lt64", "vlt64q_u32", false), ("lt64s", "vlt64sq_u32", false), ("ge64", "vlt64q_u32", true), ("ge64s", "vlt64sq_u32", true), ("eq64", "veq64q_u32", false), ("ne64", "veq64q_u32", true)] {
        let e = format!("{f}(a[r], a[r + {p}], b[r], b[r + {p}])");
        let e = if not { format!("vmvnq_u32({e})") } else { e };
        o.push_str(&format!("#[inline(always)]\nunsafe fn {name}(a: [uint32x4_t; {q}], b: [uint32x4_t; {q}]) -> [uint32x4_t; {p}] {{\n\t{}\n}}\n", loop_regs(&ps, &e)));
    }
    o.push_str(&format!("#[inline(always)]\nunsafe fn cat_w(a: [uint32x4_t; {p}], b: [uint32x4_t; {p}]) -> [uint32x4_t; {q}] {{\n\t{}\n}}\n", loop_regs(&qs, &format!("if r < {p} {{ a[r] }} else {{ b[r - {p}] }}")), q = 2 * p));
    o
}

/// Line `s` with the prelude's names of splats: the zero register `Z`, and a value in every lane of the `p` registers
/// (`[vdupq_n_u32(x); p]`) `splat(x)`.
fn splats(s: &str, p: u32) -> String {
    let s = s.replace("vdupq_n_u32(0u32)", "Z").replace("vdupq_n_u32(0)", "Z");
    let open = "[vdupq_n_u32(";
    let close = format!("); {p}]");
    let mut out = String::with_capacity(s.len());
    let mut at = 0;
    while let Some(k) = s[at..].find(open) {
        let from = at + k + open.len();
        // The splat's value: to its call's closing parenthesis.
        let mut depth = 1i32;
        let end = s[from..].bytes().position(|c| {
            match c {
                b'(' => depth += 1,
                b')' => depth -= 1,
                _ => {}
            }
            depth == 0
        });
        out.push_str(&s[at..at + k]);
        match end.map(|e| from + e).filter(|&e| s[e..].starts_with(&close)) {
            Some(e) => {
                out.push_str(&format!("splat({})", &s[from..e]));
                at = e + close.len();
            }
            None => {
                out.push_str(open);
                at = from;
            }
        }
    }
    out.push_str(&s[at..]);
    out
}

/// Line `s` without its `let`'s type of registers (`: [uint32x4_t; N]`) where its value says it: a call of a function
/// of the prelude's that returns them, a splat or a list of registers, a transmute that names it. Not a closure's
/// (`from_fn`), which takes it from there.
fn untyped(s: &str) -> String {
    let Some(rest) = s.strip_prefix("let ") else { return s.to_string() };
    let (m, rest) = rest.strip_prefix("mut ").map_or(("", rest), |r| ("mut ", r));
    let Some(colon) = rest.find(": [uint32x4_t; ") else { return s.to_string() };
    let name = &rest[..colon];
    if !name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') {
        return s.to_string();
    }
    let after = &rest[colon + ": [uint32x4_t; ".len()..];
    let Some(eq) = after.find("] = ") else { return s.to_string() };
    if !after[..eq].bytes().all(|c| c.is_ascii_digit()) {
        return s.to_string();
    }
    let value = &after[eq + 4..];
    let helper = value.split('(').next().is_some_and(|f| f.ends_with("_r") || f.ends_with("_w") || f.starts_with("words") || f.starts_with("regs") || f.starts_with("ld"));
    if helper || value.starts_with("[vdupq_n_u32(") || value.starts_with("[Z; ") || value.starts_with("splat(") || value.starts_with("core::mem::transmute::<") {
        return format!("let {m}{name} = {value}");
    }
    s.to_string()
}

/// Line `s` with each operation over the registers (`core::array::from_fn(|r| ...)`) that is a call of the prelude's
/// function of it (`each_register`) written as that call.
fn each_call(s: &str, p: usize, wide: &HashSet<String>) -> String {
    const F: &str = "core::array::from_fn(|r| ";
    let mut out = String::with_capacity(s.len());
    let mut at = 0;
    while let Some(k) = s[at..].find(F) {
        let from = at + k + F.len();
        // The closure's body: to its call's closing parenthesis.
        let mut depth = 1i32;
        let mut end = None;
        for (i, c) in s[from..].bytes().enumerate() {
            match c {
                b'(' | b'[' | b'{' => depth += 1,
                b')' | b']' | b'}' => {
                    depth -= 1;
                    if depth == 0 {
                        end = Some(from + i);
                        break;
                    }
                }
                _ => {}
            }
        }
        let Some(end) = end else { break };
        out.push_str(&s[at..at + k]);
        match each_register(&s[from..end], p, wide) {
            Some(e) => out.push_str(&e),
            None => out.push_str(&s[at + k..=end]),
        }
        at = end + 1;
    }
    out.push_str(&s[at..]);
    out
}

/// Rolled expression `t` of register `r` (`per_register`) as a call of the prelude's function of it, where it is
/// one: an operation of `EACH` on arrays' registers `r` (`a[r]`), or a 64-bit value's halves (`if r < p`) joined or
/// blended under a mask of `p` registers.
fn each_register(t: &str, p: usize, wide: &HashSet<String>) -> Option<String> {
    // `t`'s operation and its operands at depth 0, if it is a call.
    fn call(t: &str) -> Option<(&str, Vec<&str>)> {
        let open = t.find('(')?;
        if !t.ends_with(')') || !t[..open].bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') {
            return None;
        }
        let inner = &t[open + 1..t.len() - 1];
        let (mut depth, mut from, mut args) = (0i32, 0, Vec::new());
        for (k, c) in inner.bytes().enumerate() {
            match c {
                b'(' | b'[' | b'{' => depth += 1,
                b')' | b']' | b'}' => {
                    depth -= 1;
                    if depth < 0 {
                        return None;
                    }
                }
                b',' if depth == 0 => {
                    args.push(inner[from..k].trim());
                    from = k + 1;
                }
                _ => {}
            }
        }
        args.push(inner[from..].trim());
        Some((&t[..open], args))
    }
    // Operand `a`'s array, where it is its register `at` (`x[r]`, `x[(r - 8)]`) of an array that is not of `r`.
    fn array<'a>(a: &'a str, at: &str) -> Option<&'a str> {
        let e = a.strip_suffix(&format!("[{at}]"))?;
        let free = e.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).all(|w| w != "r");
        (free && !e.is_empty()).then_some(e)
    }
    // An operand of `P` registers: an array's (`x[r]`), a 64-bit value's low half (`lo(x)`, of an array `wide` names)
    // or its high half (`hi(x)`, `x[(r + P)]`).
    let high = format!("(r + {p})");
    let operand = |a: &str, at: &str| -> Option<(String, bool)> {
        if let Some(x) = array(a, at) {
            return Some(if wide.contains(x) { (format!("lo({x})"), true) } else { (x.to_string(), false) });
        }
        (at == "r").then(|| array(a, &high)).flatten().map(|x| (format!("hi({x})"), true))
    };
    let of = |t: &str, at: &str| -> Option<String> {
        let (op, args) = call(t)?;
        let n = EACH.iter().find(|e| e.0 == op)?.1;
        let arrays: Option<Vec<(String, bool)>> = args.iter().map(|a| operand(a, at)).collect();
        let arrays = arrays?;
        // One operand at least of `P` registers, which says the result's.
        (arrays.len() == n && arrays.iter().any(|a| !a.1)).then(|| format!("{}({})", each_name(op), arrays.iter().map(|a| a.0.as_str()).collect::<Vec<_>>().join(", ")))
    };
    if let Some(e) = of(t, "r") {
        return Some(e);
    }
    // An array's first registers, or those of its high half.
    if let Some(a) = array(t, "r") {
        return Some(format!("lo({a})"));
    }
    if let Some(a) = array(t, &high) {
        return Some(format!("hi({a})"));
    }
    // A 64-bit value's halves.
    let rest = t.strip_prefix(&format!("if r < {p} {{ "))?;
    let (lo, hi) = rest.strip_suffix(" }")?.split_once(" } else { ")?;
    let shifted = format!("(r - {p})");
    if let (Some(a), Some(b)) = (array(lo, "r"), array(hi, &shifted)) {
        return Some(format!("cat_w({a}, {b})"));
    }
    let (("vbslq_u32", l), ("vbslq_u32", h)) = (call(lo)?, call(hi)?) else { return None };
    if l.len() == 3 && h.len() == 3 && l[1] == h[1] && l[2] == h[2] {
        let (k, kh, a, b) = (array(l[0], "r")?, array(h[0], &shifted)?, array(l[1], "r")?, array(l[2], "r")?);
        if k == kh {
            return Some(format!("bsl_w({k}, {a}, {b})"));
        }
    }
    None
}

/// The registers' expressions `parts` (`map`) as one of a variable `r`, if they are one text but for numbers that
/// are each its register's index (an element's, `x[r]`). Not where that number is a constant's (`::<r>`).
fn per_register(parts: &[String], shift: usize) -> Option<String> {
    // Each text's runs of digits and of other characters.
    fn runs(x: &str) -> Vec<&str> {
        let mut out = Vec::new();
        let mut at = 0;
        let b = x.as_bytes();
        while at < b.len() {
            let d = b[at].is_ascii_digit();
            let end = (at..b.len()).find(|&k| b[k].is_ascii_digit() != d).unwrap_or(b.len());
            out.push(&x[at..end]);
            at = end;
        }
        out
    }
    let all: Vec<Vec<&str>> = parts.iter().map(|x| runs(x)).collect();
    let first = &all[0];
    if all.iter().any(|r| r.len() != first.len()) {
        return None;
    }
    let mut out = String::new();
    let mut varies = false;
    for (t, run) in first.iter().enumerate() {
        if all.iter().all(|r| r[t] == *run) {
            out.push_str(run);
            continue;
        }
        let digits = run.as_bytes()[0].is_ascii_digit();
        // A number that is each register's index (`r`, part `k` register `k + shift`), or its index in its half
        // (`r - shift`); not part of a name (`t12`) nor a constant parameter's.
        // Nor a tuple's field (`x.0`, `x.1`: a pair's halves).
        let named = t > 0 && first[t - 1].ends_with(|c: char| c.is_ascii_alphabetic() || c == '_' || c == '.');
        if !digits || named || out.ends_with("::<") {
            return None;
        }
        // Part `k`'s number `k + c`, `c` 0 or the parts' count (a 64-bit value's other half's register, `x[8 + r]`):
        // `r` less the shift, plus `c`.
        let Ok(c) = first[t].parse::<i64>() else { return None };
        if !all.iter().enumerate().all(|(k, r)| r[t].parse::<i64>().ok() == Some(k as i64 + c)) || (c != 0 && c as usize != parts.len()) {
            return None;
        }
        match c - shift as i64 {
            0 => out.push('r'),
            d if d > 0 => out.push_str(&format!("(r + {d})")),
            d => out.push_str(&format!("(r - {})", -d)),
        }
        varies = true;
    }
    varies.then_some(out)
}

/// A structure's field's key among its function's variables (`Em::structs`): above every variable's number.
fn field_key(var: u32, byte: u32) -> u32 {
    1 << 31 | byte << 20 | var
}

/// `!(a op b)` as `a op' b`.
fn negated(op: Op) -> Op {
    match op {
        Op::Lt => Op::Ge,
        Op::Ge => Op::Lt,
        Op::Le => Op::Gt,
        Op::Gt => Op::Le,
        Op::Eq => Op::Ne,
        _ => Op::Eq,
    }
}

/// `a op b` as `b op' a`.
fn swapped(op: Op) -> Op {
    match op {
        Op::Lt => Op::Gt,
        Op::Gt => Op::Lt,
        Op::Le => Op::Ge,
        Op::Ge => Op::Le,
        op => op,
    }
}

/// The value of a constant as `literal` writes it (`4u32`, `(4usize as *const u8)`), if `s` is one.
fn konst(s: &str) -> Option<u32> {
    let s = s.strip_prefix('(').and_then(|s| s.strip_suffix(" as *const u8)")).unwrap_or(s);
    let digits = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
    ["", "u8", "i8", "u16", "i16", "u32", "i32", "u64", "i64", "usize"].contains(&&s[digits..]).then(|| s[..digits].parse().ok()).flatten()
}

/// `x op y` of two constants of `u32` (`konst`'s), if both are and `op` is an integer's operation that cannot fail.
fn fold32(op: Op, x: &str, y: &str) -> Option<u32> {
    let (x, y) = (konst(x)?, konst(y)?);
    Some(match op {
        Op::Add => x.wrapping_add(y),
        Op::Sub => x.wrapping_sub(y),
        Op::Mul => x.wrapping_mul(y),
        Op::And => x & y,
        Op::Or => x | y,
        Op::Xor => x ^ y,
        Op::Shl => x.wrapping_shl(y),
        Op::Shr => x.wrapping_shr(y),
        _ => return None,
    })
}

/// A constant of 64 bits, an unsigned literal or one cast to an unsigned type no narrower than its value.
fn konst64(s: &str) -> Option<u64> {
    let mut s = s.trim();
    while let Some(i) = s.strip_prefix('(').and_then(|i| i.strip_suffix("as u64)")) {
        s = i.trim_end();
        while let Some(i) = s.strip_prefix('(').and_then(|i| i.strip_suffix(')')) {
            s = i;
        }
    }
    let digits = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
    ["", "u8", "u16", "u32", "u64"].contains(&&s[digits..]).then(|| s[..digits].parse().ok()).flatten()
}

/// `m`'s Rust scalar type.
fn scalar(m: M) -> R<&'static str> {
    Ok(match m {
        M::B => "bool",
        M::I8 => "i8",
        M::U8 => "u8",
        M::I16 => "i16",
        M::U16 => "u16",
        M::I32 => "i32",
        M::U32 => "u32",
        M::I64 => "i64",
        M::U64 => "u64",
        M::F32 => "f32",
        M::F64 => "f64",
        M::PTR => "*const u8",
        m => return err(format!("a scalar of {m:?}")),
    })
}

/// Constant `x` of `m` as a Rust literal.
/// Whether Rust text `text` may write the local `name`: an assignment to it or to an element of it, or a mutable
/// borrow of it (a value passed to a call is not one).
fn writes(text: &str, name: &str) -> bool {
    let ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
    text.match_indices(name).any(|(at, _)| {
        let before = &text[..at];
        if before.chars().next_back().is_some_and(ident) {
            return false;
        }
        let mut rest = &text[at + name.len()..];
        if rest.starts_with(|c: char| ident(c)) {
            return false;
        }
        if before.ends_with("&mut ") || before.ends_with("&raw mut ") {
            return true;
        }
        while let Some(r) = rest.strip_prefix('[') {
            let Some(end) = r.find(']') else { return true };
            rest = &r[end + 1..];
        }
        rest.starts_with(" = ") || rest.starts_with(" += ") || rest.starts_with(" -= ") || rest.starts_with(" |= ") || rest.starts_with(" &= ")
    })
}

/// Whether Rust text `text` names the identifier `name`: a use of it, not of a longer name it begins or ends.
fn names(text: &str, name: &str) -> bool {
    let ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
    text.match_indices(name).any(|(at, _)| {
        !text[..at].chars().next_back().is_some_and(ident) && !text[at + name.len()..].chars().next().is_some_and(ident)
    })
}

fn literal(m: M, x: u64) -> R<String> {
    Ok(match m {
        M::B => (x != 0).to_string(),
        M::F32 => format!("f32::from_bits({:#x})", x as u32),
        M::F64 => format!("f64::from_bits({x:#x})"),
        M::PTR => format!("({x}usize as *const u8)"),
        m if m.signed() => format!("{}{}", crate::ops::norm(m, x) as i64, scalar(m)?),
        m => format!("{}{}", crate::ops::norm(m, x), scalar(m)?),
    })
}

/// Scalar `s` of `from` as `to`.
fn conv(s: &str, from: M, to: M) -> String {
    if from == to || (from == M::PTR && to == M::PTR) {
        return s.to_string();
    }
    match (from, to) {
        (M::B, t) => format!("(({s}) as {})", scalar(t).unwrap_or("u32")),
        (_, M::B) => format!("(({s}) != 0)"),
        (f, M::PTR) => format!("(({s}) as {} as usize as *const u8)", scalar(f).unwrap_or("u64")),
        (M::PTR, t) => format!("(({s}) as usize as {})", scalar(t).unwrap_or("u64")),
        (_, t) => format!("(({s}) as {})", scalar(t).unwrap_or("u32")),
    }
}

/// Scalar `s` of `m` as a `bool`.
fn truth(s: &str, m: M) -> String {
    if m == M::B { s.to_string() } else if m == M::PTR { format!("!({s}).is_null()") } else { format!("(({s}) != 0)") }
}

fn scalar_bin(op: Op, m: M, x: &str, y: &str) -> R<String> {
    let t = scalar(m)?;
    if m == M::PTR {
        return Ok(match op {
            Op::Add => format!("({x}).wrapping_add(({y}) as usize)"),
            Op::Eq => format!("(({x}) == ({y}))"),
            Op::Ne => format!("(({x}) != ({y}))"),
            // An offset, typed a pointer: its integer's.
            Op::Sub => format!("(({x}) as usize).wrapping_sub(({y}) as usize) as *const u8"),
            Op::Mul => format!("((({x}) as usize).wrapping_mul(({y}) as usize) as *const u8)"),
            Op::Shl => format!("((({x}) as usize).wrapping_shl(({y}) as u32) as *const u8)"),
            _ => return err(format!("{op:?} of pointers")),
        });
    }
    Ok(match op {
        Op::Add if m.float() => format!("(({x}) + ({y}))"),
        Op::Add => format!("({x}).wrapping_add({y})"),
        Op::Sub if m.float() => format!("(({x}) - ({y}))"),
        Op::Sub => format!("({x}).wrapping_sub({y})"),
        Op::Mul if m.float() => format!("(({x}) * ({y}))"),
        Op::Mul => format!("({x}).wrapping_mul({y})"),
        Op::Div if m.float() => format!("(({x}) / ({y}))"),
        Op::Div => format!("({x}).checked_div({y}).unwrap_or(0)"),
        Op::Rem => format!("({x}).checked_rem({y}).unwrap_or(0)"),
        Op::Shl => format!("({x}).wrapping_shl(({y}) as u32)"),
        Op::Shr => format!("({x}).wrapping_shr(({y}) as u32)"),
        Op::And => format!("(({x}) & ({y}))"),
        Op::Or => format!("(({x}) | ({y}))"),
        Op::Xor => format!("(({x}) ^ ({y}))"),
        Op::Eq => format!("(({x}) == ({y}))"),
        Op::Ne => format!("(({x}) != ({y}))"),
        Op::Lt => format!("(({x}) < ({y}))"),
        Op::Le => format!("(({x}) <= ({y}))"),
        Op::Gt => format!("(({x}) > ({y}))"),
        Op::Ge => format!("(({x}) >= ({y}))"),
        op => return err(format!("a binary {op:?} of {t}")),
    })
}

#[cfg(test)]
mod typed_tests {
    /// A list of registers read through a pointer cast to registers (a thread's array of 8-byte elements read 4
    /// bytes at a time) is an `R`, as a list of an array's registers is: a bare array where `R<n>` is wanted does
    /// not compile (the AVX2 and AVX-512 delta Rust did not).
    #[test]
    fn a_list_of_registers_read_through_a_cast_pointer_is_an_r() {
        let line = "\tlet t2: [uint32x4_t; 1] = [(*(x1[t0 / 8].as_mut_ptr().add((t0 % 8 / 4) * 1) as *mut [uint32x4_t; 1]))[0]];\n";
        assert_eq!(super::typed(line, 1, false), "\tlet t2: R<1> = R([(*(x1[t0 / 8].as_mut_ptr().add((t0 % 8 / 4) * 1) as *mut R<1>)).0[0]]);\n");
        let array = "\tlet t1: [uint32x4_t; 1] = [x3[0]];\n";
        assert_eq!(super::typed(array, 1, false), "\tlet t1: R<1> = R([x3[0]]);\n");
    }
}
