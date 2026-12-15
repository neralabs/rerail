//! UKL as WGSL, source to source (the WebGPU design, 2026-12-03).
//!
//! A kernel is preprocessed for WebGPU (`rerail_ukl::Backend::WebGpu`: `ukl_webgpu_shim.h`, and `ukl/backend.h`'s
//! `UKL_WEBGPU` section, whose intrinsics are WGSL's builtins by name), parsed to its C tape, and printed: each C
//! construct as the WGSL construct that says the same, in the source's order, with the source's names. A function is a
//! function, a loop a loop, a statement a statement. Nothing is inlined, unrolled or renamed.
//!
//! What the syntax needs beside the tape is found on it first, as tables by node:
//! - each identifier's declaration (scopes), and whether a local is assigned after it (a `var`) or not (a `let`);
//! - which of a kernel's buffers and workgroup arrays an atomic touches: only those are `atomic<u32>`, and a plain
//!   read or write of one is `atomicLoad` or `atomicStore`;
//! - each expression's C type, as it is printed: where C converts implicitly, WGSL is told (`u32(x)`, `x != 0u`).
//!
//! Parentheses are WGSL's: the tape's own (the source's, and its macros') are dropped, and WGSL's grammar puts back
//! those it needs, so the tree's order is kept and the text has no more than it must.
//!
//! A construct this printer does not write yet is an error naming it and its place in the source, never a guess.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;

use crate::ctape::C;
use crate::{Error, Source};

type R<T> = Result<T, Error>;

/// The preprocessing for WebGPU at a subgroup size of `width` lanes (the device's).
pub fn preprocess(width: u32) -> rerail_ukl::Preprocess {
    let w = format!("{width}u");
    rerail_ukl::Preprocess::new(rerail_ukl::Backend::WebGpu).define("UKL_SIMD_WIDTH", Some(w.as_str()))
}

/// A kernel's WGSL: a module of the kernel's entry and what it reaches, and its bindings in order.
#[derive(Debug)]
pub struct Kernel {
    pub name: String,
    pub wgsl: String,
    pub bindings: Vec<Binding>,
}

/// A binding of group 0: its number, the row's name, and what it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Binding {
    pub binding: u32,
    pub name: String,
    pub kind: BindingKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BindingKind {
    /// An argument (`ARGS`): a uniform buffer.
    Uniform,
    /// A buffer read only (`ROBUFFER`).
    Read,
    /// A buffer read and written.
    ReadWrite,
}

/// Each kernel of `main`, preprocessed by `p` (`preprocess`), as WGSL.
/// How the WGSL is read: by wgpu (naga), or by a browser (Tint in Chrome), which asks for the subgroups extension by
/// name (`enable subgroups;`, which naga does not implement: wgpu's device turns its subgroups on itself).
#[derive(Clone, Copy, Debug, Default)]
pub struct Options {
    pub browser: bool,
}

pub fn kernels(p: &rerail_ukl::Preprocess, main: &str, options: Options) -> R<Vec<Kernel>> {
    let source = crate::source_of(p, main)?;
    let tape = crate::c_tape(&source)?;
    let c = C::new(&tape, &source.expanded.text);
    let unit = Unit::new(&c, &source)?;
    unit.kernels.iter().map(|&k| Writer::new(&unit, options).kernel(k)).collect()
}

/// A development hook, the WGSL census (`RERAIL_WGSL_CENSUS`, `rerail-gpu`'s `kernels::program_with`): program
/// `name`'s text with `defines`, as the engine assembles it, printed as WGSL at a subgroup of `width` lanes, each
/// kernel validated by naga in the tests' builds. One line: `name`, its defines, then `ok` with its kernels and WGSL
/// lines, or `print` / `naga` and the first line of what stopped it.
pub fn census(name: &str, text: &str, defines: &[(&str, &str)], width: u32) -> String {
    let main = format!("/<kernels>/{name}");
    let mut p = preprocess(width).file(&main, text);
    for (n, v) in defines {
        p = p.define(n, Some(v));
    }
    let d: String = defines.iter().map(|(n, v)| format!(" -D{n}={v}")).collect();
    let first = |e: &str| e.lines().find(|l| !l.trim().is_empty()).unwrap_or("").trim().to_string();
    match kernels(&p, &main, Options::default()) {
        Err(e) => format!("{name}\t{d}\tprint\t{}", first(&e.0)),
        Ok(ks) => {
            let lines: usize = ks.iter().map(|k| k.wgsl.lines().count()).sum();
            for k in &ks {
                if let Err(e) = validate(&k.wgsl) {
                    return format!("{name}\t{d}\tnaga\t{}: {}", k.name, first(&e));
                }
            }
            format!("{name}\t{d}\tok\t{} kernels, {lines} lines", ks.len())
        }
    }
}

/// `text` parsed and validated by naga (wgpu's compiler), its every capability allowed: the tests' builds only.
fn validate(text: &str) -> Result<(), String> {
    #[cfg(feature = "test-hooks")]
    {
        let module = naga::front::wgsl::parse_str(text).map_err(|e| e.emit_to_string(text))?;
        naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all())
            .validate(&module)
            .map_err(|e| e.emit_to_string(text))?;
    }
    #[cfg(not(feature = "test-hooks"))]
    let _ = text;
    Ok(())
}

// --- Types -----------------------------------------------------------------------------------------------------------

/// A value's type, as WGSL has it. `Abstract` is a C integer constant written without a suffix: WGSL's abstract
/// integer, which takes the type it meets as C's `int` converts to it.
#[derive(Clone, Debug, PartialEq, Eq)]
enum T {
    Void,
    Bool,
    U32,
    I32,
    F32,
    Abstract,
    AbstractFloat,
    Struct(String),
    /// A ballot's lanes (`subgroupBallot`).
    Vec4U32,
    /// A C `int` known not negative (a narrow unsigned value promoted, and what C computes from such values without
    /// a subtraction), held in a `u32`: it is a `u32` where it meets one, with no conversion, and an `i32` where it
    /// meets one, converted.
    Small,
    /// An 8- or 16-bit integer, as declared (a local, an array's element): held in a `u32` (an `i32` if signed), or
    /// packed four or two to a `u32` in an array. Read, it is C's promotion of it (`Small`, or `i32`).
    Narrow { bits: u32, signed: bool },
    /// A 64-bit integer: a `vec2u`, its low word `x` and its high word `y` (C's layout in memory, as WGSL lays a
    /// `vec2u`: 8 bytes, 8-aligned). Its operations are WGSL's on both words (`&`, `|`, `^`, `~`), the words
    /// written out where a shift's amount is a constant or a cast takes one word, and functions written once a
    /// kernel uses them (`HELPERS`) for the rest.
    Wide { signed: bool },
}

impl T {
    fn wgsl(&self) -> String {
        match self {
            T::Void => "void".into(),
            T::Bool => "bool".into(),
            T::U32 => "u32".into(),
            T::I32 | T::Abstract => "i32".into(),
            T::F32 | T::AbstractFloat => "f32".into(),
            T::Struct(s) => s.clone(),
            T::Vec4U32 => "vec4<u32>".into(),
            T::Small | T::Narrow { signed: false, .. } => "u32".into(),
            T::Wide { .. } => "vec2u".into(),
            T::Narrow { signed: true, .. } => "i32".into(),
        }
    }

    /// The type a value of this type is read as: C's integer promotion.
    /// The type's name in a function's copy's name (`u32`, `u64`).
    fn c_name(&self) -> String {
        match self {
            T::Wide { signed: false } => "u64".into(),
            T::Wide { signed: true } => "i64".into(),
            T::Narrow { bits, signed } => format!("{}{bits}", if *signed { "i" } else { "u" }),
            t => t.wgsl(),
        }
    }

    fn read(&self) -> T {
        match self {
            T::Narrow { signed: false, .. } | T::Bool => T::Small,
            T::Narrow { signed: true, .. } => T::I32,
            t => t.clone(),
        }
    }

    fn int(&self) -> bool {
        matches!(self, T::U32 | T::I32 | T::Abstract | T::Small | T::Narrow { .. } | T::Wide { .. })
    }

    fn wide(&self) -> bool {
        matches!(self, T::Wide { .. })
    }

    fn float(&self) -> bool {
        matches!(self, T::F32 | T::AbstractFloat)
    }

    /// C's usual arithmetic conversions on two operands' types (32-bit only).
    fn common(a: &T, b: &T) -> T {
        if a.float() || b.float() {
            return if *a == T::F32 || *b == T::F32 { T::F32 } else { T::AbstractFloat };
        }
        match (&a.read(), &b.read()) {
            (T::Wide { signed: false }, _) | (_, T::Wide { signed: false }) => T::Wide { signed: false },
            (T::Wide { .. }, _) | (_, T::Wide { .. }) => T::Wide { signed: true },
            (T::U32, _) | (_, T::U32) => T::U32,
            (T::I32, _) | (_, T::I32) => T::I32,
            (T::Small, _) | (_, T::Small) => T::Small,
            _ => T::Abstract,
        }
    }
}

/// The 64-bit operations WGSL has not, as functions: each its name, those it calls, and its text, in an order
/// where each follows those it calls. A kernel's text has those it calls.
const HELPERS: &[(&str, &[&str], &str)] = &[
    (
        "u32_mul_wide",
        &[],
        "// The 64-bit product of two 32-bit words, of their 16-bit halves.
fn u32_mul_wide(a: u32, b: u32) -> vec2u {
    let a0 = a & 0xffffu;
    let a1 = a >> 16u;
    let b0 = b & 0xffffu;
    let b1 = b >> 16u;
    let lh = a0 * b1;
    let hl = a1 * b0;
    let mid = ((a0 * b0) >> 16u) + (lh & 0xffffu) + (hl & 0xffffu);
    return vec2u(a * b, a1 * b1 + (lh >> 16u) + (hl >> 16u) + (mid >> 16u));
}
",
    ),
    (
        "u64_add",
        &[],
        "fn u64_add(a: vec2u, b: vec2u) -> vec2u {
    let lo = a.x + b.x;
    return vec2u(lo, a.y + b.y + select(0u, 1u, lo < a.x));
}
",
    ),
    (
        "u64_sub",
        &[],
        "fn u64_sub(a: vec2u, b: vec2u) -> vec2u {
    return vec2u(a.x - b.x, a.y - b.y - select(0u, 1u, a.x < b.x));
}
",
    ),
    (
        "u64_mul",
        &["u32_mul_wide"],
        "fn u64_mul(a: vec2u, b: vec2u) -> vec2u {
    let p = u32_mul_wide(a.x, b.x);
    return vec2u(p.x, p.y + a.x * b.y + a.y * b.x);
}
",
    ),
    (
        "u64_shl",
        &[],
        "fn u64_shl(a: vec2u, s: u32) -> vec2u {
    if (s >= 32u) {
        return vec2u(0u, a.x << (s - 32u));
    }
    if (s == 0u) {
        return a;
    }
    return vec2u(a.x << s, (a.y << s) | (a.x >> (32u - s)));
}
",
    ),
    (
        "u64_shr",
        &[],
        "fn u64_shr(a: vec2u, s: u32) -> vec2u {
    if (s >= 32u) {
        return vec2u(a.y >> (s - 32u), 0u);
    }
    if (s == 0u) {
        return a;
    }
    return vec2u((a.x >> s) | (a.y << (32u - s)), a.y >> s);
}
",
    ),
    (
        "i64_shr",
        &[],
        "fn i64_shr(a: vec2u, s: u32) -> vec2u {
    let h = bitcast<i32>(a.y);
    if (s >= 32u) {
        return vec2u(bitcast<u32>(h >> (s - 32u)), bitcast<u32>(h >> 31u));
    }
    if (s == 0u) {
        return a;
    }
    return vec2u((a.x >> s) | (a.y << (32u - s)), bitcast<u32>(h >> s));
}
",
    ),
    (
        "u64_lt",
        &[],
        "fn u64_lt(a: vec2u, b: vec2u) -> bool {
    return a.y < b.y || (a.y == b.y && a.x < b.x);
}
",
    ),
    (
        "i64_lt",
        &[],
        "fn i64_lt(a: vec2u, b: vec2u) -> bool {
    return bitcast<i32>(a.y) < bitcast<i32>(b.y) || (a.y == b.y && a.x < b.x);
}
",
    ),
    (
        "u64_divrem",
        &["u64_lt", "u64_sub"],
        "// The quotient and the remainder: of the words where both are 32-bit, else a bit at a time.
fn u64_divrem(a: vec2u, b: vec2u) -> array<vec2u, 2> {
    if (a.y == 0u && b.y == 0u) {
        return array(vec2u(a.x / b.x, 0u), vec2u(a.x % b.x, 0u));
    }
    var q = vec2u();
    var r = vec2u();
    for (var i = 63i; i >= 0i; i--) {
        let k = u32(i);
        r = vec2u((r.x << 1u) | ((select(a.x, a.y, k >= 32u) >> (k & 31u)) & 1u), (r.y << 1u) | (r.x >> 31u));
        if (!u64_lt(r, b)) {
            r = u64_sub(r, b);
            q[k / 32u] |= 1u << (k & 31u);
        }
    }
    return array(q, r);
}
",
    ),
    (
        "i64_divrem",
        &["u64_divrem", "u64_sub"],
        "// C's: the quotient toward zero, the remainder of the dividend's sign.
fn i64_divrem(a: vec2u, b: vec2u) -> array<vec2u, 2> {
    let na = bitcast<i32>(a.y) < 0i;
    let nb = bitcast<i32>(b.y) < 0i;
    let d = u64_divrem(select(a, u64_sub(vec2u(), a), na), select(b, u64_sub(vec2u(), b), nb));
    return array(select(d[0], u64_sub(vec2u(), d[0]), na != nb), select(d[1], u64_sub(vec2u(), d[1]), na));
}
",
    ),
    (
        "wgsl_dot2_f16",
        &[],
        "// Two packed f16 pairs multiplied and accumulated into f32 via core WGSL unpack2x16float + fma.
fn wgsl_dot2_f16(a: u32, b: u32, acc: f32) -> f32 {
    let pa = unpack2x16float(a);
    let pb = unpack2x16float(b);
    return fma(pa.y, pb.y, fma(pa.x, pb.x, acc));
}
",
    ),
];

/// What a name declared in a kernel is.
#[derive(Clone, Debug)]
enum Sym {
    /// A local or a parameter of a value type; `decl` its declarator's node.
    Value { ty: T, decl: usize },
    /// A buffer row (`array<T>` in storage) or a workgroup array (`array<T, n>`): `row` its parameter's node.
    Array { elem: T, row: usize },
    /// A uniform argument row.
    Uniform { ty: T },
    /// A local array: `array<T, n>` in function memory.
    LocalArray { elem: T },
    /// A pointer: its elements' type, its base, and the name of its index (`None`: the base's first element).
    Ptr { elem: T, base: Base, index: Option<String>, decl: usize },
    /// A parameter that points to a structure holding pointers (`const UklBlocks8* B`): the structure itself, by
    /// value (its shape `decl`'s), read through `->`.
    HandlePtr { elem: T, decl: usize },
}

/// What a pointer points into: one of the kernel's buffers or workgroup arrays (its row), which WGSL names where it
/// reads it, or a function variable, which WGSL passes as a `ptr<function, T>`.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Base {
    Global { name: String, row: usize },
    /// A local array of the function (`array<T, n>`): indexed where it is, never passed.
    Private { name: String },
    /// The null pointer (`0`): a function given it is written for it, its tests of the pointer constants and the code
    /// they guard left out.
    Null,
    /// `pass`: the pointer as an argument (`&x`, or a parameter `p`); `deref`: the variable (`x`, `*p`).
    Local { pass: String, deref: String },
    /// A fixed-size array field of a struct (`(*c).x`, `acc.x`): indexed in place, never passed.
    ArrayField { expr: String, elem: T },
    /// A runtime-selected global row (from a pointer-returning function like `ukl_block8_in`, or a `?:`
    /// choosing between global rows): `rows` are the distinct `(name, row_node)` candidates (1-based; 0 = null),
    /// and `slot` is the WGSL `u32` expression naming the active slot at run time.
    Tagged { rows: Vec<(String, usize)>, slot: String },
}

/// A base as a function's copies are told apart by: the array, or a function variable (any: it is passed).
#[derive(Clone, Debug, PartialEq, Eq)]
enum Key {
    Global(usize),
    Local,
    Private,
    Null,
    Tagged(Vec<usize>),
}

impl Base {
    fn key(&self) -> Key {
        match self {
            Base::Global { row, .. } => Key::Global(*row),
            Base::Local { .. } => Key::Local,
            Base::Private { .. } | Base::ArrayField { .. } => Key::Private,
            Base::Null => Key::Null,
            Base::Tagged { rows, .. } => Key::Tagged(rows.iter().map(|(_, r)| *r).collect()),
        }
    }
}

/// A pointer's value: its base, its elements' type, and its index (`None`: the first element).
#[derive(Clone, Debug)]
struct Place {
    base: Base,
    elem: T,
    at: Option<E>,
}

/// A function as the kernel calls it: one copy for each set of bases its pointer parameters are given. A pointer into
/// an array is the array's name in the copy's body, and its index a `u32` parameter where a caller passes one other
/// than the first element (`offset`).
struct Spec {
    func: String,
    d: usize,
    /// By parameter: its base, for a pointer.
    bases: Vec<Option<Base>>,
    /// By parameter: the rows its pointer fields point into, for a structure that holds pointers (by value or
    /// through a pointer); and those of the structure it returns.
    shapes: Vec<Shape>,
    ret: Shape,
    /// For a function returning a pointer: the base it returns (`Base::Tagged` over the global rows it can return).
    ret_base: Option<Base>,
    offset: Vec<bool>,
    wgsl: String,
}

/// A structure that holds pointers, as WGSL has it: a `struct` whose pointer fields are their indices (`u32`), each
/// field's row a fact of the value, by the field's path (`tf.rtypes`). No address is ever in it (decision 0749): its
/// rows are the kernel's, named where a copy of a function reads them.
type Shape = BTreeMap<String, Base>;

// --- The translation unit ------------------------------------------------------------------------------------------

/// The unit's declarations by name: typedefs, structures, functions and kernels.
struct Unit<'a, 't> {
    c: &'a C<'t>,
    source: &'a Source,
    /// A typedef's name, and the type node it names (its `type_definition`).
    typedefs: HashMap<String, usize>,
    /// Each structure without a tag of its own (`typedef struct { ... } Name;`): the typedef's name, which names it.
    anonymous: HashMap<usize, String>,
    /// A structure's name, and its `struct_specifier` with a body.
    structs: HashMap<String, usize>,
    /// A function's name, and its definition.
    functions: HashMap<String, usize>,
    /// The names defined more than once (C's overloads, `UKL_OVERLOAD`): every definition, a call taking the one its
    /// arguments' types fit best.
    overloads: HashMap<String, Vec<usize>>,
    /// The kernels' definitions, in order.
    kernels: Vec<usize>,
    /// The functions that only pass their parameters on to another (`return g(b, a);`): the callee, and which
    /// parameter each of its arguments is.
    forwarders: HashMap<String, (String, Vec<usize>)>,
}

impl<'a, 't> Unit<'a, 't> {
    fn new(c: &'a C<'t>, source: &'a Source) -> R<Self> {
        let mut u = Unit { c, source, typedefs: HashMap::new(), anonymous: HashMap::new(), structs: HashMap::new(), functions: HashMap::new(), overloads: HashMap::new(), kernels: Vec::new(), forwarders: HashMap::new() };
        for d in c.named_children(c.root()) {
            match c.kind(d) {
                "type_definition" => {
                    if let Some(t) = c.child(d, "type") {
                        u.note_struct(t);
                    }
                    for n in c.children_in(d, "declarator") {
                        if c.kind(n) == "type_identifier" {
                            u.typedefs.insert(c.text(n).to_string(), d);
                            if let Some(t) = c.child(d, "type")
                                && c.kind(t) == "struct_specifier"
                                && c.child(t, "name").is_none()
                                && c.child(t, "body").is_some()
                                && !u.anonymous.contains_key(&t)
                            {
                                u.anonymous.insert(t, c.text(n).to_string());
                                u.structs.insert(c.text(n).to_string(), t);
                            }
                        }
                    }
                }
                "struct_specifier" => u.note_struct(d),
                "function_definition" => {
                    let name = u.function_name(d)?;
                    if u.has_attr(d, "ukl_kernel") {
                        u.kernels.push(d);
                    } else if let Some(&first) = u.functions.get(&name) {
                        u.overloads.entry(name).or_insert_with(|| vec![first]).push(d);
                    } else {
                        u.functions.insert(name, d);
                    }
                }
                // Declarations at file scope: prototypes, and what the printer reaches by name when it writes them.
                "declaration" | "comment" | "expression_statement" => {}
                ";" => {}
                k => return Err(u.err(d, &format!("a `{k}` at file scope"))),
            }
        }
        let fs: Vec<(String, usize)> = u.functions.iter().filter(|(n, _)| !u.overloads.contains_key(*n)).map(|(n, &d)| (n.clone(), d)).collect();
        for (n, d) in fs {
            if let Some(f) = u.forwarder(d)
                && f.0 != n
            {
                u.forwarders.insert(n, f);
            }
        }
        Ok(u)
    }

    /// Function `d` as a forwarder: its body `return g(p...);`, each argument one of its parameters, once.
    fn forwarder(&self, d: usize) -> Option<(String, Vec<usize>)> {
        let c = self.c;
        let body = c.named_children(c.child(d, "body")?);
        let [r] = body.as_slice() else { return None };
        if c.kind(*r) != "return_statement" {
            return None;
        }
        let call = *c.named_children(*r).first()?;
        if c.kind(call) != "call_expression" {
            return None;
        }
        let f = c.child(call, "function")?;
        if c.kind(f) != "identifier" {
            return None;
        }
        let mut x = c.child(d, "declarator")?;
        while c.kind(x) != "function_declarator" {
            x = c.child(x, "declarator")?;
        }
        let params: Vec<&str> = c
            .named_children(c.child(x, "parameters")?)
            .into_iter()
            .filter(|&p| c.kind(p) == "parameter_declaration")
            .map(|p| c.child(p, "declarator").filter(|&n| c.kind(n) == "identifier").map(|n| c.text(n)))
            .collect::<Option<_>>()?;
        let mut order = Vec::new();
        for a in c.named_children(c.child(call, "arguments")?) {
            if c.kind(a) != "identifier" {
                return None;
            }
            let k = params.iter().position(|&p| p == c.text(a))?;
            if order.contains(&k) {
                return None;
            }
            order.push(k);
        }
        Some((c.text(f).to_string(), order))
    }

    /// Whether function `f` has no effect: it writes only its own locals, and calls no atomic, barrier or function
    /// that has one. A `?:` may then evaluate a call of it in both arms (`select`).
    fn pure(&self, f: &str, seen: &mut Vec<String>) -> bool {
        let f = self.target(f);
        if let Some(b) = builtin(f) {
            return !matches!(b, Builtin::Atomic | Builtin::Store | Builtin::Barrier);
        }
        let Some(&d) = self.functions.get(f) else { return false };
        if seen.iter().any(|s| s == f) {
            return false;
        }
        seen.push(f.to_string());
        let c = self.c;
        let ds = self.overloads.get(f).cloned().unwrap_or_else(|| vec![d]);
        ds.into_iter().all(|d| (d..d + c.size(d)).all(|i| match c.kind(i) {
            "assignment_expression" | "update_expression" => {
                let t = c.child(i, if c.kind(i) == "assignment_expression" { "left" } else { "argument" });
                t.is_some_and(|t| c.kind(t) == "identifier")
            }
            "call_expression" => c.child(i, "function").is_some_and(|g| c.kind(g) == "identifier" && self.pure(c.text(g), seen)),
            _ => true,
        }))
    }

    /// Whether function `f` (any of its overloads) has a loop, or calls a function that has.
    fn loops(&self, f: &str, seen: &mut Vec<String>) -> bool {
        let f = self.target(f);
        let Some(&d) = self.functions.get(f) else { return false };
        if seen.iter().any(|s| s == f) {
            return false;
        }
        seen.push(f.to_string());
        let c = self.c;
        let ds = self.overloads.get(f).cloned().unwrap_or_else(|| vec![d]);
        ds.into_iter().any(|d| {
            (d..d + c.size(d)).any(|i| match c.kind(i) {
                "for_statement" | "while_statement" | "do_statement" => true,
                "call_expression" => c.child(i, "function").is_some_and(|g| c.kind(g) == "identifier" && self.loops(c.text(g), seen)),
                _ => false,
            })
        })
    }

    /// The function a call of `f` reaches: through forwarders, the one that does the work.
    fn target<'s>(&'s self, mut f: &'s str) -> &'s str {
        while let Some((g, _)) = self.forwarders.get(f) {
            f = g;
        }
        f
    }

    fn note_struct(&mut self, t: usize) {
        if self.c.kind(t) == "struct_specifier"
            && self.c.child(t, "body").is_some()
            && let Some(n) = self.c.child(t, "name")
        {
            self.structs.insert(self.c.text(n).to_string(), t);
        }
    }

    fn function_name(&self, d: usize) -> R<String> {
        let mut x = self.c.child(d, "declarator").ok_or_else(|| self.err(d, "a function without a declarator"))?;
        while self.c.kind(x) != "identifier" {
            x = self.c.child(x, "declarator").ok_or_else(|| self.err(d, "a function's declarator without a name"))?;
        }
        Ok(self.c.text(x).to_string())
    }

    fn has_attr(&self, i: usize, attr: &str) -> bool {
        self.c.children(i).into_iter().any(|c| self.c.kind(c) == "attribute_specifier" && self.c.text(c).contains(attr))
    }

    /// A parameter's row kind (`ukl_row_<kind>`), if it is a kernel's row.
    fn row_kind(&self, p: usize) -> Option<&'t str> {
        self.c.children(p).into_iter().find_map(|c| {
            let t = self.c.text(c);
            (self.c.kind(c) == "attribute_specifier").then(|| t.find("ukl_row_").map(|at| t[at + 8..].trim_end_matches(')').trim())).flatten()
        })
    }

    fn err(&self, i: usize, what: &str) -> Error {
        Error(format!("WGSL: {what}, at {}: `{}`", self.source.place(self.c.start(i) as u32), short(self.c.text(i))))
    }

    /// The type a type node names (`primitive_type`, `type_identifier`, `sized_type_specifier`, `struct_specifier`).
    fn ty(&self, t: usize) -> R<T> {
        let text = self.c.text(t);
        match self.c.kind(t) {
            "primitive_type" | "type_identifier" | "sized_type_specifier" => self.named_ty(t, text),
            "struct_specifier" => match self.c.child(t, "name") {
                Some(n) => Ok(T::Struct(self.c.text(n).to_string())),
                None => self.anonymous.get(&t).map(|n| T::Struct(n.clone())).ok_or_else(|| self.err(t, "an unnamed structure")),
            },
            k => Err(self.err(t, &format!("the type `{k}`"))),
        }
    }

    fn named_ty(&self, at: usize, name: &str) -> R<T> {
        let words: Vec<&str> = name.split_whitespace().collect();
        Ok(match words.as_slice() {
            ["uint32_t"] | ["unsigned"] | ["unsigned", "int"] | ["uint"] | ["atomic_uint"] => T::U32,
            ["int32_t"] | ["int"] | ["signed"] | ["signed", "int"] | ["atomic_int"] => T::I32,
            ["bool"] | ["_Bool"] => T::Bool,
            ["float"] => T::F32,
            ["void"] => T::Void,
            ["uint8_t"] | ["unsigned", "char"] | ["uchar"] => T::Narrow { bits: 8, signed: false },
            ["int8_t"] | ["char"] | ["signed", "char"] => T::Narrow { bits: 8, signed: true },
            ["uint16_t"] | ["unsigned", "short"] | ["ushort"] => T::Narrow { bits: 16, signed: false },
            ["int16_t"] | ["short"] => T::Narrow { bits: 16, signed: true },
            ["uint64_t" | "size_t" | "ulong" | "uintptr_t"] | ["unsigned", "long"] | ["unsigned", "long", "long"] => T::Wide { signed: false },
            ["int64_t" | "long" | "intptr_t" | "ptrdiff_t"] | ["long", "long"] => T::Wide { signed: true },
            ["double"] => return Err(self.err(at, "a `double`, which WGSL has not")),
            [one] => match self.typedefs.get(*one) {
                Some(&d) => {
                    let t = self.c.child(d, "type").ok_or_else(|| self.err(d, "a typedef without a type"))?;
                    self.ty(t)?
                }
                None if self.structs.contains_key(*one) => T::Struct(one.to_string()),
                None => return Err(self.err(at, &format!("the unknown type `{name}`"))),
            },
            _ => return Err(self.err(at, &format!("the type `{name}`"))),
        })
    }
}

fn short(s: &str) -> String {
    let s: String = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.len() > 100 { format!("{}...", &s[..s.floor_char_boundary(100)]) } else { s }
}

// --- WGSL's grammar ---------------------------------------------------------------------------------------------------

/// An expression's form, as WGSL's grammar places it: which forms may stand as which operand without parentheses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Form {
    Primary,
    Unary,
    Mul,
    Add,
    Shift,
    Rel,
    And,
    Or,
    BitAnd,
    BitOr,
    BitXor,
}

impl Form {
    fn of(op: &str) -> Form {
        match op {
            "*" | "/" | "%" => Form::Mul,
            "+" | "-" => Form::Add,
            "<<" | ">>" => Form::Shift,
            "<" | ">" | "<=" | ">=" | "==" | "!=" => Form::Rel,
            "&&" => Form::And,
            "||" => Form::Or,
            "&" => Form::BitAnd,
            "|" => Form::BitOr,
            "^" => Form::BitXor,
            _ => Form::Primary,
        }
    }

    /// Whether `child` may stand as `parent`'s operand (`right`: its right one) without parentheses (WGSL's grammar:
    /// unary, multiplicative, additive, shift, relational, short-circuit and bitwise expressions).
    fn fits(parent: Form, right: bool, child: Form) -> bool {
        use Form::*;
        let unary = matches!(child, Primary | Unary);
        match parent {
            Primary | Unary => unary,
            Mul => unary || (!right && child == Mul),
            Add => unary || child == Mul || (!right && child == Add),
            Shift => unary,
            Rel => matches!(child, Primary | Unary | Mul | Add | Shift),
            And | Or => matches!(child, Primary | Unary | Mul | Add | Shift | Rel) || (!right && child == parent),
            BitAnd | BitOr | BitXor => unary || (!right && child == parent),
        }
    }
}

/// An expression written: its text, type and form.
#[derive(Clone, Debug)]
struct E {
    s: String,
    ty: T,
    form: Form,
    /// The bits its value fits in, unsigned, where that is known to be fewer than its type's (a narrow value read):
    /// a store into a narrow place needs no mask then.
    fits: u32,
    /// A packed element read whole: its word's text and its shift, so a signed view of it is one `extractBits`.
    packed: Option<(String, String)>,
    /// A 64-bit value's words, where they are written out (`vec2u(lo, hi)`): a cast or an operation takes them
    /// without the vector.
    halves: Option<Box<(E, E)>>,
}

impl E {
    fn new(s: impl Into<String>, ty: T, form: Form) -> E {
        E { s: s.into(), ty, form, fits: 32, packed: None, halves: None }
    }

    /// A 64-bit value of its words.
    fn wide(lo: E, hi: E, signed: bool) -> E {
        let s = format!("vec2u({}, {})", lo.s, hi.s);
        E { halves: Some(Box::new((lo, hi))), ..E::new(s, T::Wide { signed }, Form::Primary) }
    }

    /// A 64-bit value's low and high words.
    fn words(&self) -> (E, E) {
        match &self.halves {
            Some(h) => (h.0.clone(), h.1.clone()),
            None => {
                let v = if self.form == Form::Primary { self.s.clone() } else { format!("({})", self.s) };
                (E::new(format!("{v}.x"), T::U32, Form::Primary), E::new(format!("{v}.y"), T::U32, Form::Primary))
            }
        }
    }

    fn u(s: impl Into<String>) -> E {
        E::new(s, T::U32, Form::Primary)
    }

    fn is(&self, s: &str) -> bool {
        self.s == s
    }

    fn fitting(mut self, bits: u32) -> E {
        self.fits = bits;
        self
    }

    fn as_operand(&self, parent: Form, right: bool) -> String {
        if Form::fits(parent, right, self.form) { self.s.clone() } else { format!("({})", self.s) }
    }
}

/// WGSL's keywords and reserved words: a C name that is one is written with `_` after it.
const RESERVED: &[&str] = &[
    "alias", "break", "case", "const", "const_assert", "continue", "continuing", "default", "diagnostic", "discard", "else", "enable", "false", "fn", "for", "if", "let", "loop", "override", "requires", "return", "struct", "switch", "true", "var", "while",
    "NULL", "Self", "abstract", "active", "alignas", "alignof", "as", "asm", "asm_fragment", "async", "attribute", "auto", "await", "become", "cast", "catch", "class", "co_await", "co_return", "co_yield", "coherent", "column_major", "common", "compile", "compile_fragment", "concept", "const_cast", "consteval", "constexpr", "constinit", "crate", "debugger", "decltype", "delete", "demote", "demote_to_helper", "do", "dynamic_cast", "enum", "explicit", "export", "extends", "extern", "external", "fallthrough", "filter", "final", "finally", "friend", "from", "fxgroup", "get", "goto", "groupshared", "highp", "impl", "implements", "import", "inline", "instanceof", "interface", "layout", "lowp", "macro", "macro_rules", "match", "mediump", "meta", "mod", "module", "move", "mut", "mutable", "namespace", "new", "nil", "noexcept", "noinline", "nointerpolation", "non_coherent", "noncoherent", "noperspective", "null", "nullptr", "of", "operator", "package", "packoffset", "partition", "pass", "patch", "pixelfragment", "precise", "precision", "premerge", "priv", "protected", "pub", "public", "readonly", "ref", "regardless", "register", "reinterpret_cast", "require", "resource", "restrict", "self", "set", "shared", "sizeof", "smooth", "snorm", "static", "static_assert", "static_cast", "std", "subroutine", "super", "target", "template", "this", "thread_local", "throw", "trait", "try", "type", "typedef", "typeid", "typename", "typeof", "union", "unless", "unorm", "unsafe", "unsized", "use", "using", "varying", "virtual", "volatile", "wgsl", "where", "with", "writeonly", "yield",
];

fn name(n: &str) -> String {
    if RESERVED.contains(&n) { format!("{n}_") } else { n.to_string() }
}

/// WGSL's builtin functions a kernel calls by name (through `ukl/backend.h`'s `UKL_WEBGPU` section): what each
/// returns, and how its operands convert.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Builtin {
    /// An atomic read-modify-write or load: the word's type; its value may go unused.
    Atomic,
    /// `atomicStore`.
    Store,
    /// A barrier.
    Barrier,
    /// A function of its operand's type, whose value must be used (a bit count, a subgroup's reduction or scan).
    Same,
    /// `min`, `max`: its operands' common type.
    Common,
    /// A subgroup's exchange (`subgroupShuffle`, `...Up`, `...Down`, `...Xor`): its value's type, from the lane or
    /// distance a `u32`.
    Lane,
    /// A subgroup's vote on a `bool` (`subgroupAll`, `subgroupAny`).
    Vote,
    /// `__wgsl_invocation` (backend.h's `ukl_invocation`): the invocation's index in the dispatch, a private set at
    /// the entry.
    Invocation,
    /// `subgroupBallot`: a `vec4<u32>` of the lanes.
    Ballot,
    /// The thread's lane in its subgroup: `ukl/backend.h`'s name for it, which the entry's builtin sets (a private
    /// variable, written only where a function reads it).
    LaneId,
    /// `fma(a, b, c)` on `f32`.
    Fma,
    /// Bit-reinterpreting casts between 32-bit float and integer (`reinterpretIntAsFloat`, `reinterpretUIntAsFloat`, `reinterpretFloatAsInt`).
    BitcastF32,
    BitcastI32,
    /// Native WGSL f16 unpack (`unpack2x16float(h).x`) and 2-way f16 dot product (`wgsl_dot2_f16`).
    F16ToF32,
    Dot2F16,
}

impl Builtin {
    fn subgroup(f: &str) -> bool {
        f.starts_with("subgroup")
    }
}

fn builtin(f: &str) -> Option<Builtin> {
    Some(match f {
        "atomicAdd" | "atomicSub" | "atomicOr" | "atomicAnd" | "atomicXor" | "atomicMin" | "atomicMax" | "atomicExchange" | "atomicLoad" => Builtin::Atomic,
        "atomicStore" => Builtin::Store,
        // C's compare-and-swap (backend.h's `ukl_atomic_cas`), which the printer writes for its row.
        "__wgsl_cas" => Builtin::Atomic,
        "workgroupBarrier" | "storageBarrier" => Builtin::Barrier,
        "countOneBits" | "countLeadingZeros" | "countTrailingZeros" | "reverseBits" | "firstLeadingBit" | "firstTrailingBit" | "abs" => Builtin::Same,
        "subgroupAdd" | "subgroupMin" | "subgroupMax" | "subgroupAnd" | "subgroupOr" | "subgroupXor" | "subgroupInclusiveAdd" | "subgroupExclusiveAdd" | "subgroupBroadcastFirst" => Builtin::Same,
        "min" | "max" => Builtin::Common,
        "subgroupShuffle" | "subgroupShuffleUp" | "subgroupShuffleDown" | "subgroupShuffleXor" => Builtin::Lane,
        "subgroupAll" | "subgroupAny" => Builtin::Vote,
        "subgroupBallot" => Builtin::Ballot,
        "subgroupInvocationId" => Builtin::LaneId,
        "__wgsl_invocation" => Builtin::Invocation,
        "fma" => Builtin::Fma,
        "reinterpretIntAsFloat" | "reinterpretUIntAsFloat" => Builtin::BitcastF32,
        "reinterpretFloatAsInt" => Builtin::BitcastI32,
        "__wgsl_f16_to_f32" => Builtin::F16ToF32,
        "__wgsl_dot2_f16" => Builtin::Dot2F16,
        _ => return None,
    })
}

// --- The writer --------------------------------------------------------------------------------------------------------

struct Writer<'u, 'a, 't> {
    options: Options,
    u: &'u Unit<'a, 't>,
    c: &'a C<'t>,
    scopes: Vec<HashMap<String, Sym>>,
    /// The locals and parameters assigned after their declaration (by declarator node): `var`s.
    assigned: BTreeSet<usize>,
    /// The rows an atomic touches (by parameter node): `atomic<u32>`.
    atomic: BTreeSet<usize>,
    /// Each buffer or workgroup row's element type.
    row_elems: HashMap<usize, T>,
    /// The functions the kernel reaches, each copy once; and the structures its types name.
    specs: Vec<Spec>,
    structs: BTreeSet<String>,
    /// The return type of the function being written.
    ret: T,
    /// The names of the positions' builtins, chosen apart from the kernel's own names.
    names: BTreeMap<&'static str, String>,
    /// Whether the kernel calls a subgroup builtin, and reads the thread's lane.
    subgroups: bool,
    lane: bool,
    /// Whether a function reads the invocation's index in the dispatch (`__wgsl_invocation`).
    invocation: bool,
    /// The 64-bit operations' functions the kernel calls (`HELPERS`).
    helpers: BTreeSet<&'static str>,
    /// The rows the function copy being written names directly (its pointer parameters' bases).
    rows: HashSet<String>,
    /// Where the statement being written evaluates its expressions once: the statements a `?:` written as an `if`
    /// puts before it (`None` where it may not: a loop's condition, the right of `&&`). And the temporaries made.
    pre: Option<Vec<String>>,
    temps: usize,
    /// The shapes of the values of structures holding pointers, by declarator; and, in a function returning one,
    /// the shape it returns.
    shapes: HashMap<usize, Shape>,
    ret_shape: Option<Shape>,
    /// In a pointer-returning function's survey: the candidate global rows its returns reach.
    ret_ptr: Option<Vec<(String, usize)>>,
    /// In a pointer-returning function's text: its candidate rows and pointee type (`return vec2u(slot, at)`).
    ret_tagged: Option<(Vec<(String, usize)>, T)>,
    /// Generated `switch (slot)` helpers for reading/writing runtime-selected (`Base::Tagged`) global rows.
    tagged_helpers: Vec<(String, String)>,
    tagged_map: HashMap<(bool, Vec<usize>, String), String>,
    /// The rows a compare-and-swap is on.
    cas: BTreeSet<String>,
}

impl<'u, 'a, 't> Writer<'u, 'a, 't> {
    fn new(u: &'u Unit<'a, 't>, options: Options) -> Self {
        Writer { options, u, c: u.c, scopes: Vec::new(), assigned: BTreeSet::new(), atomic: BTreeSet::new(), row_elems: HashMap::new(), specs: Vec::new(), structs: BTreeSet::new(), ret: T::Void, names: BTreeMap::new(), subgroups: false, lane: false, invocation: false, helpers: BTreeSet::new(), rows: HashSet::new(), pre: None, temps: 0, shapes: HashMap::new(), ret_shape: None, ret_ptr: None, ret_tagged: None, tagged_helpers: Vec::new(), tagged_map: HashMap::new(), cas: BTreeSet::new() }
    }

    /// A local's or a parameter's name in WGSL: in a function's copy, apart from the rows it names directly where C
    /// passed them (`ukl_ld_window`'s byte `a` beside the row `a` its copy reads).
    fn local(&self, n: &str) -> String {
        let w = name(n);
        if self.rows.contains(&w) { format!("{w}_") } else { w }
    }

    fn err(&self, i: usize, what: &str) -> Error {
        self.u.err(i, what)
    }

    fn kind(&self, i: usize) -> &'static str {
        self.c.kind(i)
    }

    fn text(&self, i: usize) -> &'t str {
        self.c.text(i)
    }

    fn child(&self, i: usize, f: &str) -> R<usize> {
        self.c.child(i, f).ok_or_else(|| self.err(i, &format!("a `{}` without its {f}", self.kind(i))))
    }

    fn op(&self, i: usize) -> R<&'t str> {
        Ok(self.text(self.child(i, "operator")?))
    }

    /// `x` without the parentheses around it.
    fn bare(&self, mut x: usize) -> usize {
        while self.kind(x) == "parenthesized_expression" {
            match self.c.named_children(x).first() {
                Some(&y) => x = y,
                None => break,
            }
        }
        x
    }

    fn lookup(&self, n: &str) -> Option<&Sym> {
        self.scopes.iter().rev().find_map(|s| s.get(n))
    }

    fn declare(&mut self, n: &str, s: Sym) {
        self.scopes.last_mut().expect("a scope").insert(n.to_string(), s);
    }

    fn scoped<X>(&mut self, f: impl FnOnce(&mut Self) -> R<X>) -> R<X> {
        self.scopes.push(HashMap::new());
        let r = f(self);
        self.scopes.pop();
        r
    }

    // The tables, found before the text: what is assigned, what atomics touch, what is reached.

    /// Walks `x`'s subtree with its scopes, noting assigned locals, the rows atomics touch and the functions called.
    fn survey(&mut self, x: usize) -> R<()> {
        match self.kind(x) {
            "compound_statement" | "for_statement" => {
                return self.scoped(|w| {
                    for k in w.c.children(x) {
                        w.survey(k)?;
                    }
                    Ok(())
                });
            }
            "declaration" => {
                let base = self.u.ty(self.child(x, "type")?).ok();
                for d in self.c.children_in(x, "declarator") {
                    if let Some(v) = self.c.child(d, "value") {
                        self.survey(v)?;
                    }
                    let id = self.declarator_name(d)?;
                    let inner = if self.kind(d) == "init_declarator" { self.child(d, "declarator")? } else { d };
                    let sym = match (self.kind(inner), &base) {
                        ("array_declarator", Some(t)) => Sym::LocalArray { elem: t.clone() },
                        ("pointer_declarator", Some(t)) => {
                            let v = self.c.child(d, "value").ok_or_else(|| self.err(d, "a pointer declared without its value"))?;
                            Sym::Ptr { elem: t.clone(), base: self.base_of(v)?, index: None, decl: d }
                        }
                        (_, Some(t)) => Sym::Value { ty: t.clone(), decl: d },
                        _ => Sym::Value { ty: T::Void, decl: d },
                    };
                    if let (Some(v), Some(t)) = (self.c.child(d, "value"), &base)
                        && self.handle(t)
                    {
                        let sh = self.shape_of(v)?;
                        self.shapes.insert(d, sh);
                    }
                    let n = self.text(id).to_string();
                    self.declare(&n, sym);
                }
                return Ok(());
            }
            "return_statement" if self.ret_shape.is_some() || self.ret_ptr.is_some() => {
                if let Some(&e) = self.c.named_children(x).first() {
                    self.survey(e)?;
                    if self.ret_shape.is_some() {
                        let sh = self.shape_of(e)?;
                        if let Some(r) = self.ret_shape.as_mut() {
                            for (k, b) in sh {
                                r.insert(k, b);
                            }
                        }
                    }
                    if self.ret_ptr.is_some() {
                        let b = self.base_of(e)?;
                        if let Some(rows) = self.ret_ptr.as_mut() {
                            match b {
                                Base::Global { name, row } => {
                                    if !rows.iter().any(|(_, r)| *r == row) {
                                        rows.push((name, row));
                                    }
                                }
                                Base::Tagged { rows: more, .. } => {
                                    for (name, row) in more {
                                        if !rows.iter().any(|(_, r)| *r == row) {
                                            rows.push((name, row));
                                        }
                                    }
                                }
                                Base::Null => {}
                                _ => return Err(self.err(e, "a function returning a pointer to what is not a global row")),
                            }
                        }
                    }
                }
                return Ok(());
            }
            "assignment_expression" | "update_expression" => {
                if self.kind(x) == "assignment_expression" {
                    for k in self.c.children(x) {
                        self.survey(k)?;
                    }
                    self.note_shape(self.bare(self.child(x, "left")?), self.child(x, "right")?)?;
                }
                let target = self.bare(self.child(x, if self.kind(x) == "assignment_expression" { "left" } else { "argument" })?);
                if self.kind(target) == "identifier"
                    && let Some(Sym::Value { decl, .. } | Sym::Ptr { decl, .. }) = self.lookup(self.text(target))
                {
                    self.assigned.insert(*decl);
                } else {
                    let mut root = target;
                    loop {
                        root = self.bare(root);
                        match self.kind(root) {
                            "field_expression" if self.op(root).ok() == Some(".") => root = self.child(root, "argument")?,
                            "subscript_expression" => root = self.child(root, "argument")?,
                            _ => break,
                        }
                    }
                    if root != target
                        && self.kind(root) == "identifier"
                        && let Some(Sym::Value { decl, .. }) = self.lookup(self.text(root))
                    {
                        self.assigned.insert(*decl);
                    }
                }
                // A store of a packed element into a buffer or workgroup array: other threads write its word's other
                // bits, so the word is an atomic's.
                let ptr = match self.kind(target) {
                    "subscript_expression" => Some(self.child(target, "argument")?),
                    "pointer_expression" if self.op(target)? == "*" => Some(self.child(target, "argument")?),
                    _ => None,
                };
                if let Some(ptr) = ptr
                    && let T::Narrow { .. } = self.pointee(ptr)?
                {
                    match self.base_of(ptr)? {
                        Base::Global { row, .. } => {
                            self.atomic.insert(row);
                        }
                        Base::Tagged { rows, .. } => {
                            for (_, row) in rows {
                                self.atomic.insert(row);
                            }
                        }
                        _ => {}
                    }
                }
            }
            // A call that does nothing (`ukl_msg_release(m)` on WebGPU): not written, nor its function.
            "call_expression" if self.idle(x)? => return Ok(()),
            "call_expression" => {
                let f = self.bare(self.child(x, "function")?);
                let fname = self.u.target(self.text(f));
                // Through forwarders, the arguments each passes on.
                let mut args = self.c.named_children(self.child(x, "arguments")?);
                let mut g = self.text(f);
                while let Some((h, order)) = self.u.forwarders.get(g) {
                    args = order.iter().map(|&k| args[k]).collect();
                    g = h;
                }
                if let Some(Builtin::Atomic | Builtin::Store) = builtin(fname) {
                    let p = *args.first().ok_or_else(|| self.err(x, "an atomic without its word"))?;
                    match self.base_of(p)? {
                        Base::Global { row, .. } => {
                            self.atomic.insert(row);
                        }
                        Base::Tagged { rows, .. } => {
                            for (_, row) in rows {
                                self.atomic.insert(row);
                            }
                        }
                        Base::Local { .. } | Base::Private { .. } | Base::ArrayField { .. } => return Err(self.err(p, "an atomic on a function variable")),
                        Base::Null => return Err(self.err(p, "an atomic on the null pointer")),
                    }
                } else if builtin(fname).is_none() {
                    let d = self.resolve(x, fname, &args)?;
                    let params = self.params(d)?;
                    if params.len() != args.len() {
                        return Err(self.err(x, &format!("a call of `{fname}` with {} arguments for {} parameters", args.len(), params.len())));
                    }
                    let mut bases = Vec::new();
                    for (&a, &p) in args.iter().zip(&params) {
                        bases.push(if self.pointer_param(p)?.is_some() && !self.handle_param(p)? { Some(self.base_of(a)?) } else { None });
                    }
                    let shapes = self.arg_shapes(&params, &args)?;
                    if self.spec_of(d, &bases, &shapes).is_none() {
                        let k = self.specs.len();
                        let n = params.len();
                        self.specs.push(Spec { func: fname.to_string(), d, bases, shapes, ret: Shape::new(), ret_base: None, offset: vec![false; n], wgsl: String::new() });
                        let saved = (std::mem::take(&mut self.scopes), std::mem::take(&mut self.shapes), self.ret_shape.take(), self.ret_ptr.take());
                        self.scopes.push(HashMap::new());
                        let r = self.survey_function(k);
                        self.specs[k].ret = self.ret_shape.take().unwrap_or_default();
                        self.specs[k].ret_base = self.ret_ptr.take().map(|rows| Base::Tagged { rows, slot: String::new() });
                        (self.scopes, self.shapes, self.ret_shape, self.ret_ptr) = saved;
                        r?;
                    }
                }
            }
            // A local whose address is taken (`f(&v)`): what is at it may be written there, so it is a `var`.
            "pointer_expression" if self.op(x)? == "&" => {
                let a = self.bare(self.child(x, "argument")?);
                if self.kind(a) == "identifier"
                    && let Some(Sym::Value { decl, .. }) = self.lookup(self.text(a))
                {
                    self.assigned.insert(*decl);
                }
            }
            _ => {}
        }
        for k in self.c.children(x) {
            self.survey(k)?;
        }
        Ok(())
    }

    /// The definition a call of `f` on `args` reaches: its one, or of its overloads the one whose parameters' types
    /// the arguments' fit best (each the same type, else an integer for an integer).
    fn resolve(&self, x: usize, f: &str, args: &[usize]) -> R<usize> {
        let Some(&d) = self.u.functions.get(f) else {
            return Err(self.err(x, &format!("a call of `{f}`, which neither the program nor WGSL defines")));
        };
        let Some(ds) = self.u.overloads.get(f) else { return Ok(d) };
        let mut best: Vec<(u32, usize)> = Vec::new();
        'defs: for &d in ds {
            let params = self.params(d)?;
            if params.len() != args.len() {
                continue;
            }
            let mut score = 0;
            for (&a, &p) in args.iter().zip(&params) {
                if self.pointer_param(p)?.is_some() {
                    continue;
                }
                let pt = self.u.ty(self.child(p, "type")?)?;
                let at = self.ty_of(a)?.read();
                let same = at == pt || (at == T::Abstract && matches!(pt, T::I32 | T::U32)) || (at == T::Small && pt == T::U32);
                score += if same {
                    2
                } else if at.int() && pt.int() {
                    1
                } else {
                    continue 'defs;
                };
            }
            best.push((score, d));
        }
        best.sort_by_key(|a| std::cmp::Reverse(a.0));
        match best.as_slice() {
            [(_, d)] => Ok(*d),
            [(a, d), (b, _), ..] if a > b => Ok(*d),
            [] => Err(self.err(x, &format!("a call of `{f}` that none of its definitions takes"))),
            _ => Err(self.err(x, &format!("a call of `{f}` that two of its definitions take alike"))),
        }
    }

    /// The C type of expression `x`, without writing it: what a call's overload is chosen by.
    fn ty_of(&self, x: usize) -> R<T> {
        let x = self.bare(x);
        Ok(match self.kind(x) {
            "identifier" => match self.lookup(self.text(x)) {
                Some(Sym::Value { ty, .. }) => ty.clone(),
                Some(_) => T::U32,
                None => return Err(self.err(x, &format!("the unknown name `{}`", self.text(x)))),
            },
            "number_literal" => literal(self.text(x)).ok_or_else(|| self.err(x, "a number WGSL has no literal for"))?.ty,
            "char_literal" => T::Abstract,
            "true" | "false" => T::Bool,
            "cast_expression" => {
                let t = self.child(x, "type")?;
                if self.c.child(t, "declarator").is_some() { T::U32 } else { self.u.ty(self.child(t, "type")?)? }
            }
            "binary_expression" => match Form::of(self.op(x)?) {
                Form::Rel | Form::And | Form::Or => T::Bool,
                Form::Shift => self.ty_of(self.child(x, "left")?)?.read(),
                _ => T::common(&self.ty_of(self.child(x, "left")?)?.read(), &self.ty_of(self.child(x, "right")?)?.read()),
            },
            "unary_expression" => {
                if self.op(x)? == "!" {
                    T::Bool
                } else {
                    self.ty_of(self.child(x, "argument")?)?.read()
                }
            }
            "conditional_expression" => T::common(&self.ty_of(self.child(x, "consequence")?)?, &self.ty_of(self.child(x, "alternative")?)?),
            "subscript_expression" => self.pointee(self.child(x, "argument")?)?,
            "pointer_expression" if self.op(x)? == "*" => self.pointee(self.child(x, "argument")?)?,
            "field_expression" => {
                let a = self.child(x, "argument")?;
                let st = if self.op(x)? == "->" { self.pointee(a)? } else { self.ty_of(a)? };
                let T::Struct(sn) = st else { return Err(self.err(x, "a field of what is not a structure")) };
                self.field_ty(x, &sn, self.text(self.child(x, "field")?))?
            }
            "call_expression" => {
                let f = self.u.target(self.text(self.bare(self.child(x, "function")?)));
                match builtin(f) {
                    Some(Builtin::Fma | Builtin::BitcastF32 | Builtin::F16ToF32 | Builtin::Dot2F16) => T::F32,
                    Some(Builtin::BitcastI32) => T::I32,
                    _ => match self.u.functions.get(f) {
                        Some(_) => {
                            let args = self.c.named_children(self.child(x, "arguments")?);
                            let d = self.resolve(x, f, &args)?;
                            self.u.ty(self.child(d, "type")?)?
                        }
                        None => T::U32,
                    },
                }
            }
            "assignment_expression" => self.ty_of(self.child(x, "left")?)?,
            "update_expression" => self.ty_of(self.child(x, "argument")?)?,
            _ => T::U32,
        })
    }

    /// The copy of the function defined at `d` for pointer arguments of these bases.
    fn spec_of(&self, d: usize, bases: &[Option<Base>], shapes: &[Shape]) -> Option<usize> {
        self.specs.iter().position(|s| s.d == d && s.shapes == shapes && s.bases.iter().zip(bases).all(|(a, b)| a.as_ref().map(Base::key) == b.as_ref().map(Base::key)))
    }

    /// Copy `k`'s body walked, its pointer parameters declared with their bases. A pointer parameter the body moves
    /// (`p++`) is an index it is given.
    fn survey_function(&mut self, k: usize) -> R<()> {
        let d = self.specs[k].d;
        let params = self.params(d)?;
        let ret = self.u.ty(self.child(d, "type")?)?;
        if self.returns_pointer(d) {
            self.ret_ptr = Some(Vec::new());
        } else if self.handle(&ret) {
            self.ret_shape = Some(Shape::new());
        }
        for (j, &p) in params.iter().enumerate() {
            if !self.specs[k].shapes[j].is_empty() {
                self.shapes.insert(p, self.specs[k].shapes[j].clone());
            }
            let n = self.text(self.declarator_name(p)?).to_string();
            match (self.pointer_param(p)?, self.specs[k].bases[j].clone()) {
                (Some(elem), Some(base)) => self.declare(&n, Sym::Ptr { elem, base, index: None, decl: p }),
                (Some(elem), None) if self.handle(&elem) => self.declare(&n, Sym::HandlePtr { elem, decl: p }),
                _ => {
                    let t = self.u.ty(self.child(p, "type")?)?;
                    self.declare(&n, Sym::Value { ty: t, decl: p });
                }
            }
        }
        self.survey(self.child(d, "body")?)?;
        for (j, &p) in params.iter().enumerate() {
            if self.assigned.contains(&p) && matches!(self.specs[k].bases[j], Some(Base::Global { .. })) {
                self.specs[k].offset[j] = true;
            }
        }
        Ok(())
    }

    /// Whether function definition `d` returns a pointer (`T* f(...)`).
    fn returns_pointer(&self, d: usize) -> bool {
        self.c.child(d, "declarator").is_some_and(|x| self.kind(x) == "pointer_declarator")
    }

    /// A parameter's elements' type, where it is a pointer (or an array, which C passes as one).
    fn pointer_param(&self, p: usize) -> R<Option<T>> {
        let d = self.child(p, "declarator")?;
        match self.kind(d) {
            "pointer_declarator" | "array_declarator" => {
                if self.kind(self.child(d, "declarator")?) != "identifier" {
                    return Err(self.err(p, "a pointer to a pointer"));
                }
                Ok(Some(self.u.ty(self.child(p, "type")?)?))
            }
            _ => Ok(None),
        }
    }

    /// The base a pointer expression points into, found without writing it.
    /// The structure a pointer to a structure holding pointers points to (`&B`, or such a parameter).
    fn handle_value(&mut self, a: usize) -> R<E> {
        let a = self.bare(a);
        match self.kind(a) {
            "pointer_expression" if self.op(a)? == "&" => self.expr(self.child(a, "argument")?),
            "identifier" => match self.lookup(self.text(a)).cloned() {
                Some(Sym::HandlePtr { elem, .. }) => Ok(E::new(self.local(self.text(a)), elem, Form::Primary)),
                _ => Err(self.err(a, "a pointer to a structure holding pointers that is not one's address")),
            },
            _ => Err(self.err(a, "a pointer to a structure holding pointers that is not one's address")),
        }
    }

    /// Whether function `d`'s body never writes through its parameter `p` (`p->f = ...`).
    fn effect_free_through(&self, d: usize, p: &str) -> bool {
        let Some(body) = self.c.child(d, "body") else { return true };
        (body..body + self.c.size(body)).all(|i| {
            if !matches!(self.kind(i), "assignment_expression" | "update_expression") {
                return true;
            }
            let t = self.c.child(i, if self.kind(i) == "assignment_expression" { "left" } else { "argument" });
            !t.is_some_and(|t| (t..t + self.c.size(t)).any(|j| self.kind(j) == "identifier" && self.text(j) == p))
        })
    }

    /// Whether `t` is a structure that holds pointers (or structures that do).
    fn handle(&self, t: &T) -> bool {
        let T::Struct(s) = t else { return false };
        let Some(&d) = self.u.structs.get(s) else { return false };
        let Some(body) = self.c.child(d, "body") else { return false };
        self.c.named_children(body).into_iter().filter(|&f| self.kind(f) == "field_declaration").any(|f| {
            self.c.children_in(f, "declarator").iter().any(|&n| self.kind(n) == "pointer_declarator")
                || self.u.ty(self.child(f, "type").unwrap_or(f)).is_ok_and(|ft| ft != *t && self.handle(&ft))
        })
    }

    /// Whether parameter `p` points to a structure holding pointers (passed as the structure).
    fn handle_param(&self, p: usize) -> R<bool> {
        Ok(match self.pointer_param(p)? {
            Some(t) => self.handle(&t),
            None => false,
        })
    }

    /// Field `f` of structure `s`: its elements' type where it is a pointer.
    fn field_pointer(&self, at: usize, s: &str, f: &str) -> R<Option<T>> {
        let d = *self.u.structs.get(s).ok_or_else(|| self.err(at, &format!("the unknown structure `{s}`")))?;
        for fd in self.c.named_children(self.child(d, "body")?) {
            if self.kind(fd) != "field_declaration" {
                continue;
            }
            for n in self.c.children_in(fd, "declarator") {
                if self.kind(n) == "pointer_declarator" && self.c.child(n, "declarator").is_some_and(|i| self.text(i) == f) {
                    return Ok(Some(self.u.ty(self.child(fd, "type")?)?));
                }
            }
        }
        Ok(None)
    }

    /// Field `f` of structure `s`: its elements' type where it is a fixed-size array (`T f[N]`).
    fn field_array(&self, at: usize, s: &str, f: &str) -> R<Option<T>> {
        let d = *self.u.structs.get(s).ok_or_else(|| self.err(at, &format!("the unknown structure `{s}`")))?;
        for fd in self.c.named_children(self.child(d, "body")?) {
            if self.kind(fd) != "field_declaration" {
                continue;
            }
            for n in self.c.children_in(fd, "declarator") {
                if self.kind(n) == "array_declarator" && self.declarator_name(n).is_ok_and(|i| self.text(i) == f) {
                    return Ok(Some(self.u.ty(self.child(fd, "type")?)?));
                }
            }
        }
        Ok(None)
    }

    /// Whether `x` is a fixed-size array field read (`c->x`, `acc.x`).
    fn array_field(&self, x: usize) -> bool {
        self.kind(x) == "field_expression"
            && self.field_owner(x).is_ok_and(|s| self.c.child(x, "field").is_some_and(|f| self.field_array(x, &s, self.text(f)).is_ok_and(|p| p.is_some())))
    }

    /// The structure type a field expression's argument is (through `->` too).
    fn field_owner(&self, x: usize) -> R<String> {
        let a = self.child(x, "argument")?;
        let t = if self.op(x)? == "->" { self.pointee(a)? } else { self.ty_of(a)? };
        match t {
            T::Struct(s) => Ok(s),
            _ => Err(self.err(x, "a field of what is not a structure")),
        }
    }

    /// Whether `x` is a pointer field read (`q.slots`).
    fn pointer_field(&self, x: usize) -> bool {
        self.kind(x) == "field_expression"
            && self.field_owner(x).is_ok_and(|s| self.c.child(x, "field").is_some_and(|f| self.field_pointer(x, &s, self.text(f)).is_ok_and(|p| p.is_some())))
    }

    /// The shape of a value of a structure holding pointers: its pointer fields' rows.
    fn shape_of(&self, x: usize) -> R<Shape> {
        let x = self.bare(x);
        Ok(match self.kind(x) {
            "identifier" => match self.lookup(self.text(x)) {
                Some(Sym::Value { decl, .. } | Sym::HandlePtr { decl, .. }) => self.shapes.get(decl).cloned().unwrap_or_default(),
                _ => Shape::new(),
            },
            "pointer_expression" if self.op(x)? == "&" => self.shape_of(self.child(x, "argument")?)?,
            "field_expression" => {
                let whole = self.shape_of(self.child(x, "argument")?)?;
                let prefix = format!("{}.", self.text(self.child(x, "field")?));
                whole.into_iter().filter_map(|(k, b)| k.strip_prefix(&prefix).map(|r| (r.to_string(), b))).collect()
            }
            "call_expression" => {
                let f = self.u.target(self.text(self.bare(self.child(x, "function")?)));
                if builtin(f).is_some() || !self.u.functions.contains_key(f) {
                    return Ok(Shape::new());
                }
                let args = self.c.named_children(self.child(x, "arguments")?);
                let d = self.resolve(x, f, &args)?;
                let params = self.params(d)?;
                let mut bases = Vec::new();
                for (&a, &p) in args.iter().zip(&params) {
                    bases.push(if self.pointer_param(p)?.is_some() && !self.handle_param(p)? { Some(self.base_of(a)?) } else { None });
                }
                let shapes = self.arg_shapes(&params, &args)?;
                self.spec_of(d, &bases, &shapes).map(|k| self.specs[k].ret.clone()).unwrap_or_default()
            }
            "conditional_expression" => {
                let a = self.shape_of(self.child(x, "consequence")?)?;
                if a != self.shape_of(self.child(x, "alternative")?)? {
                    return Err(self.err(x, "a choice between structures whose pointers point into different rows"));
                }
                a
            }
            _ => Shape::new(),
        })
    }

    /// The root declarator of an assignment's target (`q` of `q.a.b`) and the path below it.
    fn shape_target(&self, x: usize) -> Option<(usize, String)> {
        let x = self.bare(x);
        match self.kind(x) {
            "identifier" => match self.lookup(self.text(x)) {
                Some(Sym::Value { decl, .. }) => Some((*decl, String::new())),
                _ => None,
            },
            "field_expression" if self.op(x).ok()? == "." => {
                let (d, path) = self.shape_target(self.c.child(x, "argument")?)?;
                let f = self.text(self.c.child(x, "field")?);
                Some((d, if path.is_empty() { f.to_string() } else { format!("{path}.{f}") }))
            }
            _ => None,
        }
    }

    /// An assignment's effect on shapes: a pointer field set (`q.slots = p`), or a structure holding pointers
    /// set whole or in part.
    fn note_shape(&mut self, left: usize, right: usize) -> R<()> {
        let Some((d, path)) = self.shape_target(left) else { return Ok(()) };
        if self.pointer_field(left) {
            let b = self.base_of(right)?;
            let sh = self.shapes.entry(d).or_default();
            if let Some(old) = sh.get(&path)
                && *old != b
                && *old != Base::Null
                && b != Base::Null
            {
                return Err(self.err(left, "a pointer field set to point into two rows"));
            }
            sh.insert(path, b);
        } else if self.handle(&self.ty_of(left)?) {
            let sub = self.shape_of(right)?;
            let sh = self.shapes.entry(d).or_default();
            let prefix = if path.is_empty() { String::new() } else { format!("{path}.") };
            sh.retain(|k, _| !k.starts_with(&prefix));
            for (k, b) in sub {
                sh.insert(format!("{prefix}{k}"), b);
            }
        }
        Ok(())
    }

    /// The shapes a call's arguments give its parameters that hold pointers (by value or through a pointer).
    fn arg_shapes(&self, params: &[usize], args: &[usize]) -> R<Vec<Shape>> {
        let mut v = Vec::new();
        for (&p, &a) in params.iter().zip(args) {
            let t = self.u.ty(self.child(p, "type")?)?;
            v.push(if self.handle(&t) { self.shape_of(a)? } else { Shape::new() });
        }
        Ok(v)
    }

    /// Whether `x` is a pointer: a pointer or array named, an address, a pointer moved, a cast to a pointer.
    fn is_pointer(&self, x: usize) -> bool {
        let x = self.bare(x);
        match self.kind(x) {
            "identifier" => matches!(self.lookup(self.text(x)), Some(Sym::Ptr { .. } | Sym::Array { .. } | Sym::LocalArray { .. })),
            "pointer_expression" => self.op(x).is_ok_and(|o| o == "&"),
            "binary_expression" => {
                self.op(x).is_ok_and(|o| o == "+" || o == "-")
                    && (self.c.child(x, "left").is_some_and(|l| self.is_pointer(l)) || self.c.child(x, "right").is_some_and(|r| self.is_pointer(r)))
            }
            "cast_expression" => self.c.child(x, "type").and_then(|t| self.c.child(t, "declarator")).is_some(),
            "conditional_expression" => self.c.child(x, "consequence").is_some_and(|c| self.is_pointer(c)),
            "field_expression" => self.pointer_field(x) || self.array_field(x),
            "call_expression" => {
                let Some(fn_node) = self.c.child(x, "function") else { return false };
                let f = self.u.target(self.text(self.bare(fn_node)));
                if builtin(f).is_some() || !self.u.functions.contains_key(f) {
                    return false;
                }
                let Some(args_node) = self.c.child(x, "arguments") else { return false };
                let args = self.c.named_children(args_node);
                self.resolve(x, f, &args).is_ok_and(|d| self.returns_pointer(d))
            }
            _ => false,
        }
    }

    /// The type a pointer expression points to.
    fn pointee(&self, x: usize) -> R<T> {
        let x = self.bare(x);
        match self.kind(x) {
            "identifier" => match self.lookup(self.text(x)) {
                Some(Sym::Array { elem, .. } | Sym::Ptr { elem, .. } | Sym::LocalArray { elem } | Sym::HandlePtr { elem, .. }) => Ok(elem.clone()),
                _ => Err(self.err(x, "a value used as a pointer")),
            },
            "pointer_expression" => {
                let a = self.bare(self.child(x, "argument")?);
                match self.kind(a) {
                    "subscript_expression" => self.pointee(self.child(a, "argument")?),
                    "identifier" => match self.lookup(self.text(a)) {
                        Some(Sym::Value { ty, .. }) => Ok(ty.clone()),
                        _ => Err(self.err(x, "the address of what is not a local value")),
                    },
                    _ => Err(self.err(x, "the address of a structure's field")),
                }
            }
            "binary_expression" => {
                let l = self.child(x, "left")?;
                self.pointee(if self.is_pointer(l) { l } else { self.child(x, "right")? })
            }
            "cast_expression" => {
                let t = self.child(x, "type")?;
                self.u.ty(self.child(t, "type")?)
            }
            "conditional_expression" => self.pointee(self.child(x, "consequence")?),
            "number_literal" => Ok(T::U32),
            "field_expression" => {
                let s = self.field_owner(x)?;
                let f = self.text(self.child(x, "field")?);
                if let Some(t) = self.field_pointer(x, &s, f)? {
                    Ok(t)
                } else if let Some(t) = self.field_array(x, &s, f)? {
                    Ok(t)
                } else {
                    Err(self.err(x, "a field used as a pointer that is not one"))
                }
            }
            "call_expression" => {
                let f = self.u.target(self.text(self.bare(self.child(x, "function")?)));
                let args = self.c.named_children(self.child(x, "arguments")?);
                let d = self.resolve(x, f, &args)?;
                if !self.returns_pointer(d) {
                    return Err(self.err(x, "a call that does not return a pointer used as one"));
                }
                self.u.ty(self.child(d, "type")?)
            }
            k => Err(self.err(x, &format!("a pointer computed by a `{k}`"))),
        }
    }

    fn base_of(&self, x: usize) -> R<Base> {
        let x = self.bare(x);
        match self.kind(x) {
            "identifier" => match self.lookup(self.text(x)) {
                Some(Sym::Array { row, .. }) => Ok(Base::Global { name: name(self.text(x)), row: *row }),
                Some(Sym::Ptr { base, .. }) => Ok(base.clone()),
                Some(Sym::LocalArray { .. }) => Ok(Base::Private { name: self.local(self.text(x)) }),
                _ => Err(self.err(x, "a value used as a pointer")),
            },
            "pointer_expression" if self.op(x)? == "&" => {
                let a = self.bare(self.child(x, "argument")?);
                match self.kind(a) {
                    "subscript_expression" => self.base_of(self.child(a, "argument")?),
                    "identifier" => match self.lookup(self.text(a)) {
                        Some(Sym::Value { .. }) => Ok(Base::Local { pass: format!("&{}", self.local(self.text(a))), deref: self.local(self.text(a)) }),
                        _ => Err(self.err(x, "the address of what is not a local value")),
                    },
                    _ => Err(self.err(x, "the address of a structure's field")),
                }
            }
            "binary_expression" if matches!(self.op(x)?, "+" | "-") => {
                let l = self.base_of(self.child(x, "left")?);
                if l.is_ok() || self.op(x)? == "-" { l } else { self.base_of(self.child(x, "right")?) }
            }
            "cast_expression" => self.base_of(self.child(x, "value")?),
            "field_expression" if self.pointer_field(x) => {
                let a = self.child(x, "argument")?;
                let f = self.text(self.child(x, "field")?);
                self.shape_of(a)?.get(f).cloned().ok_or_else(|| self.err(x, "a pointer field whose row is not known (never set)"))
            }
            "field_expression" if self.array_field(x) => {
                let s = self.field_owner(x)?;
                let f = self.text(self.child(x, "field")?);
                let elem = self.field_array(x, &s, f)?.expect("array field");
                Ok(Base::ArrayField { expr: String::new(), elem })
            }
            "number_literal" if literal_value(self.text(x).trim_end_matches(['u', 'U', 'l', 'L'])) == Some(0) => Ok(Base::Null),
            "call_expression" => {
                let f = self.u.target(self.text(self.bare(self.child(x, "function")?)));
                let args = self.c.named_children(self.child(x, "arguments")?);
                let d = self.resolve(x, f, &args)?;
                if !self.returns_pointer(d) {
                    return Err(self.err(x, "a call that does not return a pointer used as one"));
                }
                let params = self.params(d)?;
                let mut bases = Vec::new();
                for (&a, &p) in args.iter().zip(&params) {
                    bases.push(if self.pointer_param(p)?.is_some() && !self.handle_param(p)? { Some(self.base_of(a)?) } else { None });
                }
                let shapes = self.arg_shapes(&params, &args)?;
                let k = self.spec_of(d, &bases, &shapes).ok_or_else(|| self.err(x, "a pointer-returning call the survey did not see"))?;
                self.specs[k].ret_base.clone().ok_or_else(|| self.err(x, "a pointer-returning function whose return rows are unknown"))
            }
            "conditional_expression" => {
                let a = self.base_of(self.child(x, "consequence")?)?;
                let b = self.base_of(self.child(x, "alternative")?)?;
                if a.key() == b.key() && a.key() != Key::Local {
                    return Ok(a);
                }
                let mut rows = Vec::new();
                for side in [a, b] {
                    match side {
                        Base::Global { name, row } => {
                            if !rows.iter().any(|(_, r)| *r == row) {
                                rows.push((name, row));
                            }
                        }
                        Base::Tagged { rows: more, .. } => {
                            for (name, row) in more {
                                if !rows.iter().any(|(_, r)| *r == row) {
                                    rows.push((name, row));
                                }
                            }
                        }
                        Base::Null => {}
                        _ => return Err(self.err(x, "a pointer chosen at run time between two bases")),
                    }
                }
                Ok(Base::Tagged { rows, slot: String::new() })
            }
            k => Err(self.err(x, &format!("a pointer computed by a `{k}`"))),
        }
    }

    fn params(&self, d: usize) -> R<Vec<usize>> {
        let mut x = self.child(d, "declarator")?;
        while self.kind(x) != "function_declarator" {
            x = self.child(x, "declarator")?;
        }
        Ok(self.c.named_children(self.child(x, "parameters")?).into_iter().filter(|&p| self.kind(p) == "parameter_declaration").collect())
    }

    /// The identifier a declarator declares (through pointers, arrays and an initializer).
    fn declarator_name(&self, mut d: usize) -> R<usize> {
        loop {
            match self.kind(d) {
                "identifier" | "field_identifier" | "type_identifier" => return Ok(d),
                "init_declarator" | "pointer_declarator" | "array_declarator" | "parenthesized_declarator" | "parameter_declaration" => d = self.child(d, "declarator")?,
                k => return Err(self.err(d, &format!("the declarator `{k}`"))),
            }
        }
    }

    // The kernel.

    fn kernel(mut self, k: usize) -> R<Kernel> {
        let kname = self.u.function_name(k)?;
        let rows = self.params(k)?;
        // Every name the kernel's text uses, so the builtins' are apart from them.
        let used: BTreeSet<&str> = (k..k + self.c.size(k)).filter(|&i| self.kind(i) == "identifier").map(|i| self.text(i)).collect();
        for (b, n) in [("global", "global_id"), ("local", "local_id"), ("group", "group_id"), ("groups", "num_groups"), ("x", "group_x"), ("y", "group_y"), ("z", "group_z"), ("lane", "subgroup_lane"), ("lane_in", "subgroup_lane_in"), ("invocation", "invocation")] {
            let mut n = n.to_string();
            while used.contains(n.as_str()) {
                n.push('_');
            }
            self.names.insert(b, n);
        }
        self.scopes.push(HashMap::new());
        let mut bindings = Vec::new();
        let mut positions = Vec::new();
        let mut dims = 1u32;
        for &p in &rows {
            let kind = self.u.row_kind(p).ok_or_else(|| self.err(p, "a kernel's parameter that is no row"))?;
            let n = self.text(self.declarator_name(p)?).to_string();
            let ty = self.u.ty(self.child(p, "type")?)?;
            match kind {
                "ro" | "rw" | "shared" => {
                    self.row_elems.insert(p, ty.clone());
                    self.declare(&n, Sym::Array { elem: ty, row: p });
                }
                "args" => self.declare(&n, Sym::Uniform { ty }),
                "local" => return Err(self.err(p, "a `LOCAL` row (threadgroup memory sized by the launch)")),
                "lane" | "nlanes" => {
                    positions.push((p, kind, n.clone(), ty.clone()));
                    self.declare(&n, Sym::Value { ty, decl: p });
                }
                _ => {
                    let d = kind.as_bytes()[kind.len() - 1].wrapping_sub(b'0') as u32;
                    if d > 2 {
                        return Err(self.err(p, &format!("the row kind `{kind}`")));
                    }
                    dims = dims.max(d + 1);
                    positions.push((p, kind, n.clone(), ty.clone()));
                    self.declare(&n, Sym::Value { ty, decl: p });
                }
            }
        }
        let body = self.child(k, "body")?;
        self.survey(body)?;

        let mut out = String::new();
        // The bindings: arguments uniform, buffers storage; workgroup arrays after them.
        let mut decls = String::new();
        let mut shared = String::new();
        for &p in &rows {
            let kind = self.u.row_kind(p).expect("a row");
            let n = self.text(self.declarator_name(p)?).to_string();
            let ty = self.u.ty(self.child(p, "type")?)?;
            self.note_type(&ty);
            let at = self.atomic.contains(&p);
            // A narrow row is packed: its words are `u32`s, four or two elements to each.
            let word = if let T::Narrow { .. } = ty { T::U32 } else { ty.clone() };
            let elem = if at {
                if !matches!(word, T::U32 | T::I32) {
                    return Err(self.err(p, "an atomic on a word that is not 32-bit"));
                }
                format!("atomic<{}>", word.wgsl())
            } else {
                word.wgsl()
            };
            let binding = bindings.len() as u32;
            match kind {
                "args" => {
                    writeln!(decls, "@group(0) @binding({binding}) var<uniform> {}: {};", name(&n), ty.wgsl()).unwrap();
                    bindings.push(Binding { binding, name: n, kind: BindingKind::Uniform });
                }
                "ro" => {
                    if at {
                        return Err(self.err(p, "an atomic on a read-only buffer"));
                    }
                    writeln!(decls, "@group(0) @binding({binding}) var<storage, read> {}: array<{elem}>;", name(&n)).unwrap();
                    bindings.push(Binding { binding, name: n, kind: BindingKind::Read });
                }
                "rw" => {
                    writeln!(decls, "@group(0) @binding({binding}) var<storage, read_write> {}: array<{elem}>;", name(&n)).unwrap();
                    bindings.push(Binding { binding, name: n, kind: BindingKind::ReadWrite });
                }
                "shared" => {
                    let d = self.child(p, "declarator")?;
                    let size = self.expr(self.child(d, "size")?)?;
                    writeln!(shared, "var<workgroup> {}: array<{elem}, {}>;", name(&n), size.s).unwrap();
                }
                _ => {}
            }
        }
        // The group's size: overrides the host sets when it makes the pipeline.
        let axes: Vec<String> = ["x", "y", "z"][..dims as usize].iter().map(|a| self.names[a].clone()).collect();
        let mut overrides = String::new();
        for a in &axes {
            writeln!(overrides, "override {a}: u32;").unwrap();
        }

        // The entry: the positions' builtins, then each position row a `let`, then the body.
        let mut params = Vec::new();
        let mut lets = Vec::new();
        let mut want = BTreeSet::new();
        // The lane's builtin parameter, where a row or a function reads it.
        let mut lane_param: Option<String> = None;
        for (p, kind, n, ty) in &positions {
            if matches!(*kind, "lane" | "nlanes") {
                let builtin = if *kind == "lane" { "subgroup_invocation_id" } else { "subgroup_size" };
                if *ty == T::U32 && !self.assigned.contains(p) {
                    // The row is the builtin itself.
                    params.push(format!("@builtin({builtin}) {}: u32", name(n)));
                    if *kind == "lane" {
                        lane_param = Some(name(n));
                    }
                } else {
                    let b = if *kind == "lane" { self.names["lane_in"].clone() } else { format!("{}_size", self.names["lane"]) };
                    params.push(format!("@builtin({builtin}) {b}: u32"));
                    let keyword = if self.assigned.contains(p) { "var" } else { "let" };
                    lets.push(format!("{keyword} {} = {};", name(n), convert(&E::new(b.clone(), T::U32, Form::Primary), ty).s));
                    if *kind == "lane" {
                        lane_param = Some(b);
                    }
                }
                continue;
            }
            let axis = ["x", "y", "z"][(kind.as_bytes()[kind.len() - 1] - b'0') as usize];
            let v = match &kind[..kind.len() - 1] {
                "gid" => { want.insert("global"); format!("{}.{axis}", self.names["global"]) }
                "lid" => { want.insert("local"); format!("{}.{axis}", self.names["local"]) }
                "tgid" => { want.insert("group"); format!("{}.{axis}", self.names["group"]) }
                "gsz" => { want.insert("groups"); format!("{}.{axis} * {}", self.names["groups"], self.names[axis]) }
                "lsz" => self.names[axis].clone(),
                _ => return Err(self.err(*p, &format!("the row kind `{kind}`"))),
            };
            let v = if *ty == T::U32 { v } else { convert(&E::new(v, T::U32, Form::Primary), ty).s };
            let keyword = if self.assigned.contains(p) { "var" } else { "let" };
            lets.push(format!("{keyword} {} = {v};", name(n)));
        }
        for (b, builtin) in [("global", "global_invocation_id"), ("local", "local_invocation_id"), ("group", "workgroup_id"), ("groups", "num_workgroups")] {
            if want.contains(b) {
                params.push(format!("@builtin({builtin}) {}: vec3u", self.names[b]));
            }
        }
        // Each copy's name: the function's, or with its arrays' where it has several copies.
        for k in 0..self.specs.len() {
            let f = self.specs[k].func.clone();
            let d = self.specs[k].d;
            let mut n = name(&f);
            // An overload's: its parameters' types where the definitions used differ in them.
            let defs: BTreeSet<usize> = self.specs.iter().filter(|s| s.func == f).map(|s| s.d).collect();
            if defs.len() > 1 {
                let types = |w: &Self, d: usize| -> R<Vec<String>> { w.params(d)?.into_iter().map(|p| Ok(w.u.ty(w.child(p, "type")?)?.c_name())).collect() };
                let mine = types(&self, d)?;
                let others: Vec<Vec<String>> = defs.iter().filter(|&&e| e != d).map(|&e| types(&self, e)).collect::<R<_>>()?;
                for (j, t) in mine.iter().enumerate() {
                    if others.iter().any(|o| o.get(j) != Some(t)) {
                        n.push('_');
                        n.push_str(t);
                    }
                }
            }
            let copies = self.specs.iter().filter(|s| s.d == d).count();
            if copies > 1 {
                let differs = |j: usize| self.specs.iter().filter(|s| s.d == d).any(|s| s.bases[j] != self.specs[k].bases[j]);
                for b in self.specs[k].bases.iter().enumerate().filter(|&(j, _)| differs(j)).filter_map(|(_, b)| b.as_ref()) {
                    n.push('_');
                    n.push_str(match b {
                        Base::Global { name, .. } => name,
                        Base::Local { .. } | Base::Private { .. } | Base::ArrayField { .. } => "local",
                        Base::Tagged { .. } => "blk",
                        Base::Null => "null",
                    });
                }
            }
            self.specs[k].wgsl = n;
        }
        // Written twice: the first time finds which copies are given an index for a pointer (by every call), the
        // second writes them so.
        let mut body_text = String::new();
        let mut functions = String::new();
        for _ in 0..2 {
            self.ret = T::Void;
            body_text.clear();
            functions.clear();
            self.tagged_helpers.clear();
            self.tagged_map.clear();
            self.temps = 0;
            self.block_body(body, 1, &mut body_text)?;
            // The functions it reaches, each copy once, in the source's order.
            let mut order: Vec<(usize, usize)> = self.specs.iter().enumerate().map(|(k, s)| (s.d, k)).collect();
            order.sort();
            for (_, k) in order {
                let saved = std::mem::take(&mut self.scopes);
                let r = self.function(k, &mut functions);
                self.scopes = saved;
                r?;
                functions.push('\n');
            }
        }

        // The entry, now that what its body and functions read is known: the subgroup's lane, set first.
        let mut text = String::new();
        if self.lane {
            let from = match &lane_param {
                Some(p) => p.clone(),
                None => {
                    params.push(format!("@builtin(subgroup_invocation_id) {}: u32", self.names["lane_in"]));
                    self.names["lane_in"].clone()
                }
            };
            lets.insert(0, format!("{} = {from};", self.names["lane"]));
        }
        // The invocation's index in the dispatch, x fastest: its global position over the dispatch's threads.
        if self.invocation {
            for b in ["global", "groups"] {
                if !params.iter().any(|p| p.contains(&format!(" {}: vec3u", self.names[b]))) {
                    let builtin = if b == "global" { "global_invocation_id" } else { "num_workgroups" };
                    params.push(format!("@builtin({builtin}) {}: vec3u", self.names[b]));
                }
            }
            // The dispatch's width and height in threads: each axis's groups times its size (1 past the kernel's axes).
            let (g, n) = (&self.names["global"], &self.names["groups"]);
            let size = |k: usize, a: &str| if k < axes.len() { format!("{n}.{a} * {}", axes[k]) } else { format!("{n}.{a}") };
            let at = match axes.len() {
                1 => format!("{g}.x + {} * ({g}.y + {n}.y * {g}.z)", size(0, "x")),
                _ => format!("{g}.x + {} * ({g}.y + {} * {g}.z)", size(0, "x"), size(1, "y")),
            };
            lets.insert(0, format!("{} = {at};", self.names["invocation"]));
        }
        writeln!(text, "@compute @workgroup_size({})", axes.join(", ")).unwrap();
        writeln!(text, "fn {}({}) {{", name(&kname), params.join(", ")).unwrap();
        for l in &lets {
            writeln!(text, "    {l}").unwrap();
        }
        text.push_str(&body_text);
        text.push_str("}\n");

        // Subgroups: the extension (a browser names it), and the uniformity WGSL would ask of their calls, which UKL
        // asks of the kernel instead (every lane of a SIMD group calls its operations, decision 0440 §3.1).
        if self.subgroups {
            if self.options.browser {
                out.push_str("enable subgroups;\n");
            }
            out.push_str("diagnostic(off, subgroup_uniformity);\n\n");
        }
        // The structures its types name, in the source's order.
        let mut structs: Vec<(usize, String)> = self.structs.iter().map(|s| (self.u.structs.get(s).copied().unwrap_or(0), s.clone())).collect();
        structs.sort();
        for (d, s) in &structs {
            self.structure(*d, s, &mut out)?;
            out.push('\n');
        }
        let mut private = if self.lane { format!("var<private> {}: u32;\n", self.names["lane"]) } else { String::new() };
        if self.invocation {
            writeln!(private, "var<private> {}: u32;", self.names["invocation"]).unwrap();
        }
        for part in [decls, shared, private, overrides] {
            if !part.is_empty() {
                out.push_str(&part);
                out.push('\n');
            }
        }
        // Each row's compare-and-swap.
        for r in &self.cas {
            writeln!(out, "// C's compare-and-swap on `{r}`: WGSL's weak one, again while it fails with the expected value seen.").unwrap();
            writeln!(out, "fn atomic_cas_{r}(i: u32, e: u32, n: u32) -> u32 {{\n    var r = atomicCompareExchangeWeak(&{r}[i], e, n);\n    while (!r.exchanged && r.old_value == e) {{\n        r = atomicCompareExchangeWeak(&{r}[i], e, n);\n    }}\n    return r.old_value;\n}}\n").unwrap();
        }
        // The 64-bit operations' functions, each after those it calls.
        for (h, _, text) in HELPERS {
            if self.helpers.contains(h) {
                out.push_str(text);
                out.push('\n');
            }
        }
        for (_, text) in &self.tagged_helpers {
            out.push_str(text);
            out.push('\n');
        }
        out.push_str(&functions);
        out.push_str(&text);
        Ok(Kernel { name: kname, wgsl: out, bindings })
    }

    fn note_type(&mut self, t: &T) {
        if let T::Struct(s) = t {
            self.structs.insert(s.clone());
        }
    }

    /// A structure, its fields as WGSL's, which must lie where C's do: 32-bit scalars, or structures of them.
    fn structure(&mut self, d: usize, s: &str, out: &mut String) -> R<()> {
        writeln!(out, "struct {} {{", name(s)).unwrap();
        for f in self.c.named_children(self.child(d, "body")?) {
            if self.kind(f) != "field_declaration" {
                continue;
            }
            let t = self.u.ty(self.child(f, "type")?)?;
            // A pointer field: its index in its row (the row a fact of the value, `Shape`). Such a structure is never
            // in memory but the function's.
            if self.c.children_in(f, "declarator").iter().all(|&n| self.kind(n) == "pointer_declarator") {
                for n in self.c.children_in(f, "declarator") {
                    writeln!(out, "    {}: u32,", name(self.text(self.child(n, "declarator")?))).unwrap();
                }
                continue;
            }
            // Fields lie where C's do: 32- and 64-bit scalars, and structures of them (aligned as their widest field,
            // in WGSL as in C).
            if !matches!(t, T::U32 | T::I32 | T::F32 | T::Wide { .. } | T::Struct(_)) {
                return Err(self.err(f, "a structure's field that is not a 32- or 64-bit scalar or a structure"));
            }
            for n in self.c.children_in(f, "declarator") {
                if self.kind(n) == "array_declarator" {
                    let fname = self.text(self.declarator_name(n)?);
                    let size = self.expr(self.child(n, "size")?)?;
                    writeln!(out, "    {}: array<{}, {}>,", name(fname), t.wgsl(), size.s).unwrap();
                    continue;
                }
                if self.kind(n) != "field_identifier" {
                    return Err(self.err(n, "a structure's field that is an array, a bit field, or a pointer beside a value"));
                }
                writeln!(out, "    {}: {},", name(self.text(n)), t.wgsl()).unwrap();
            }
        }
        out.push_str("}\n");
        Ok(())
    }

    fn function(&mut self, k: usize, out: &mut String) -> R<()> {
        // The rows the copy names directly: its pointers' bases, and its structures' pointer fields'.
        let fields = self.specs[k].shapes.iter().flat_map(|s| s.values());
        let mut rows_set: HashSet<String> = HashSet::new();
        for b in self.specs[k].bases.iter().flatten().chain(fields).chain(self.specs[k].ret_base.iter()) {
            match b {
                Base::Global { name, .. } => {
                    rows_set.insert(name.clone());
                }
                Base::Tagged { rows, .. } => {
                    for (name, _) in rows {
                        rows_set.insert(name.clone());
                    }
                }
                _ => {}
            }
        }
        self.rows = rows_set;
        let saved = std::mem::take(&mut self.shapes);
        let r = self.function_text(k, out);
        self.shapes = saved;
        self.rows.clear();
        r
    }

    fn function_text(&mut self, k: usize, out: &mut String) -> R<()> {
        self.temps = 0;
        let d = self.specs[k].d;
        let ret = self.u.ty(self.child(d, "type")?)?;
        self.note_type(&ret);
        self.scopes.push(HashMap::new());
        let mut ps = Vec::new();
        let mut copies = Vec::new();
        for (j, p) in self.params(d)?.into_iter().enumerate() {
            let pn = self.text(self.declarator_name(p)?).to_string();
            let assigned = self.assigned.contains(&p);
            if !self.specs[k].shapes[j].is_empty() {
                self.shapes.insert(p, self.specs[k].shapes[j].clone());
            }
            // A pointer to a structure holding pointers: the structure, by value (a copy of the function never writes
            // through it).
            if let Some(elem) = self.pointer_param(p)?
                && self.handle(&elem)
            {
                if !self.effect_free_through(d, &pn) {
                    return Err(self.err(p, "a structure holding pointers written through a pointer to it"));
                }
                self.note_type(&elem);
                ps.push(format!("{}: {}", self.local(&pn), elem.wgsl()));
                self.declare(&pn, Sym::HandlePtr { elem, decl: p });
                continue;
            }
            if let (Some(elem), Some(base)) = (self.pointer_param(p)?, self.specs[k].bases[j].clone()) {
                self.note_type(&elem);
                let index = match &base {
                    // A pointer into an array: the array by its name, and its index where a caller gives one.
                    Base::Global { name: array, .. } => {
                        if !self.specs[k].offset[j] {
                            None
                        } else {
                            let mut i = self.local(&pn);
                            if i == *array {
                                i.push_str("_at");
                            }
                            if assigned {
                                ps.push(format!("{i}_in: u32"));
                                copies.push(format!("var {i} = {i}_in;"));
                            } else {
                                ps.push(format!("{i}: u32"));
                            }
                            Some(i)
                        }
                    }
                    Base::Private { .. } | Base::ArrayField { .. } => return Err(self.err(p, "a function's own array passed to a function")),
                    Base::Tagged { .. } => {
                        let i = self.local(&pn);
                        if assigned {
                            ps.push(format!("{i}_in: vec2u"));
                            copies.push(format!("var {i} = {i}_in;"));
                        } else {
                            ps.push(format!("{i}: vec2u"));
                        }
                        Some(format!("{i}.y"))
                    }
                    Base::Null => None,
                    Base::Local { .. } => {
                        if assigned {
                            return Err(self.err(p, "a pointer to a function variable that the function moves"));
                        }
                        ps.push(format!("{}: ptr<function, {}>", self.local(&pn), elem.wgsl()));
                        None
                    }
                };
                let base = match base {
                    Base::Local { .. } => Base::Local { pass: self.local(&pn), deref: format!("*{}", self.local(&pn)) },
                    Base::Tagged { rows, .. } => Base::Tagged { rows, slot: format!("{}.x", self.local(&pn)) },
                    b => b,
                };
                self.declare(&pn, Sym::Ptr { elem, base, index, decl: p });
                continue;
            }
            let t = self.u.ty(self.child(p, "type")?)?;
            self.note_type(&t);
            // A parameter the body assigns: WGSL's are values, so it is a `var` of the argument.
            if assigned {
                ps.push(format!("{}_in: {}", self.local(&pn), t.wgsl()));
                copies.push(format!("var {} = {}_in;", self.local(&pn), self.local(&pn)));
            } else {
                ps.push(format!("{}: {}", self.local(&pn), t.wgsl()));
            }
            self.declare(&pn, Sym::Value { ty: t, decl: p });
        }
        let ret_tagged = match &self.specs[k].ret_base {
            Some(Base::Tagged { rows, .. }) => Some((rows.clone(), ret.clone())),
            _ => None,
        };
        let r = if ret_tagged.is_some() {
            " -> vec2u".to_string()
        } else if ret == T::Void {
            String::new()
        } else {
            format!(" -> {}", ret.wgsl())
        };
        writeln!(out, "fn {}({}){r} {{", self.specs[k].wgsl, ps.join(", ")).unwrap();
        for c in copies {
            writeln!(out, "    {c}").unwrap();
        }
        self.ret = ret;
        let tagged = ret_tagged.is_some();
        self.ret_tagged = ret_tagged;
        let body = self.child(d, "body")?;
        let body_res = self.block_body(body, 1, out);
        self.ret_tagged = None;
        body_res?;
        // A function that ends in a loop no condition ends (`while (1)`, CLIF's blocks), every way out a `return` in
        // it: naga takes a function's end as reached unless its last statement returns, so a return of the type's
        // zero after it, never run.
        let last = self.c.named_children(body).into_iter().rfind(|&c| self.kind(c) != "comment");
        if self.ret != T::Void && last.is_some_and(|l| self.kind(l) == "while_statement" && self.c.child(l, "condition").is_some_and(|c| matches!(self.text(self.bare(c)).trim(), "1" | "true"))) {
            // A tagged pointer's return is its two words ().
            Self::line(out, 1, &if tagged { "return vec2u();".to_string() } else { format!("return {}();", self.ret.wgsl()) });
        }
        out.push_str("}\n");
        self.scopes.pop();
        Ok(())
    }

    // Statements.

    /// A compound statement's statements, in a scope, at `depth`.
    fn block_body(&mut self, s: usize, depth: usize, out: &mut String) -> R<()> {
        self.scoped(|w| {
            if w.kind(s) == "compound_statement" {
                for k in w.c.named_children(s) {
                    w.stmt(k, depth, out)?;
                }
                Ok(())
            } else {
                w.stmt(s, depth, out)
            }
        })
    }

    /// An `if` (`chained`: an `else if` of one before it, whose `}` it writes): a branch its condition decides
    /// (a pointer's test) written alone, the other left out.
    /// The arm a `?:` takes where its condition is a constant (`true` or `false` as written), else `None`.
    fn constant_cond(&mut self, x: usize) -> R<Option<usize>> {
        let c = self.child(x, "condition")?;
        if !self.effect_free(c) {
            return Ok(None);
        }
        let (text, pre) = self.hoisting(|w| w.cond(c))?;
        Ok(match (text.as_str(), pre.is_empty()) {
            ("true", true) => Some(self.child(x, "consequence")?),
            ("false", true) => Some(self.child(x, "alternative")?),
            _ => None,
        })
    }

    fn if_stmt(&mut self, s: usize, depth: usize, out: &mut String, chained: bool) -> R<()> {
        // The first condition of a chain is evaluated once, before it; an `else if`'s only where it is reached.
        let c = if chained {
            self.cond(self.child(s, "condition")?)?
        } else {
            let (c, pre) = self.hoisting(|w| w.cond(w.child(s, "condition")?))?;
            for l in pre {
                Self::line(out, depth, &l);
            }
            c
        };
        let cons = self.child(s, "consequence")?;
        let alt = self.c.child(s, "alternative").map(|a| self.c.named_children(a).first().copied().unwrap_or(a));
        let otherwise = |w: &mut Self, a: usize, out: &mut String| -> R<()> {
            if chained {
                Self::line(out, depth, "} else {");
                w.block_body(a, depth + 1, out)?;
                Self::line(out, depth, "}");
                Ok(())
            } else {
                w.inline(a, depth, out)
            }
        };
        match c.as_str() {
            "true" => return otherwise(self, cons, out),
            "false" => {
                return match alt {
                    Some(a) if self.kind(a) == "if_statement" => self.if_stmt(a, depth, out, chained),
                    Some(a) => otherwise(self, a, out),
                    None => {
                        if chained {
                            Self::line(out, depth, "}");
                        }
                        Ok(())
                    }
                };
            }
            _ => {}
        }
        // An arm whose body writes nothing (its statements a backend's no-ops: a fence where none is made) is not
        // written: no empty `else`, and no `if` at all where it has neither arm and its condition no effect.
        let mut then = String::new();
        self.block_body(cons, depth + 1, &mut then)?;
        let mut other = String::new();
        let alt = match alt {
            Some(a) if self.kind(a) != "if_statement" => {
                self.block_body(a, depth + 1, &mut other)?;
                if other.is_empty() { None } else { Some(a) }
            }
            a => a,
        };
        if !chained && then.is_empty() && alt.is_none() && self.effect_free(self.child(s, "condition")?) {
            return Ok(());
        }
        Self::line(out, depth, &format!("{}if ({c}) {{", if chained { "} else " } else { "" }));
        out.push_str(&then);
        match alt {
            None => Self::line(out, depth, "}"),
            Some(a) if self.kind(a) == "if_statement" => self.if_stmt(a, depth, out, true)?,
            Some(_) => {
                Self::line(out, depth, "} else {");
                out.push_str(&other);
                Self::line(out, depth, "}");
            }
        }
        Ok(())
    }

    /// A branch written in place of its `if`: in a block of its own where it declares names.
    fn inline(&mut self, b: usize, depth: usize, out: &mut String) -> R<()> {
        let declares = self.kind(b) == "compound_statement" && self.c.named_children(b).iter().any(|&k| self.kind(k) == "declaration");
        if declares {
            Self::line(out, depth, "{");
            self.block_body(b, depth + 1, out)?;
            Self::line(out, depth, "}");
            Ok(())
        } else {
            self.block_body(b, depth, out)
        }
    }

    /// `f` with the statements a `?:` it writes as an `if` collected, to be written before its statement.
    fn hoisting<X>(&mut self, f: impl FnOnce(&mut Self) -> R<X>) -> R<(X, Vec<String>)> {
        let saved = self.pre.replace(Vec::new());
        let r = f(self);
        let pre = std::mem::replace(&mut self.pre, saved).unwrap_or_default();
        Ok((r?, pre))
    }

    /// `f` where nothing may be put before the statement.
    fn unhoisted<X>(&mut self, f: impl FnOnce(&mut Self) -> R<X>) -> R<X> {
        let saved = self.pre.take();
        let r = f(self);
        self.pre = saved;
        r
    }

    /// Whether `x` calls a function of the program that loops (or calls one that does): one `select` should not
    /// run where C would not.
    fn calls_program(&self, x: usize) -> bool {
        (x..x + self.c.size(x)).any(|i| {
            self.kind(i) == "call_expression" && self.c.child(i, "function").is_some_and(|f| self.u.loops(self.text(self.bare(f)), &mut Vec::new()))
        })
    }

    fn line(out: &mut String, depth: usize, s: &str) {
        for _ in 0..depth {
            out.push_str("    ");
        }
        out.push_str(s);
        out.push('\n');
    }

    fn stmt(&mut self, s: usize, depth: usize, out: &mut String) -> R<()> {
        match self.kind(s) {
            "comment" => {}
            "compound_statement" => {
                Self::line(out, depth, "{");
                self.block_body(s, depth + 1, out)?;
                Self::line(out, depth, "}");
            }
            "declaration" => {
                let (lines, pre) = self.hoisting(|w| w.declaration(s))?;
                for l in pre.iter().chain(&lines) {
                    Self::line(out, depth, l);
                }
            }
            "expression_statement" => {
                if let Some(&e) = self.c.named_children(s).first() {
                    let (lines, pre) = self.hoisting(|w| w.effects(e))?;
                    for l in pre {
                        Self::line(out, depth, &l);
                    }
                    for l in lines {
                        Self::line(out, depth, &format!("{l};"));
                    }
                }
            }
            "if_statement" => self.if_stmt(s, depth, out, false)?,
            "for_statement" => self.for_loop(s, depth, out)?,
            "while_statement" => {
                // `while (1)` (CLIF's blocks' loop): WGSL's `loop`, which ends only by its jumps, so a function whose
                // every way out is a `return` in it does not fall off its end.
                let c = self.cond(self.child(s, "condition")?)?;
                Self::line(out, depth, &if c == "true" { "loop {".to_string() } else { format!("while ({c}) {{") });
                self.block_body(self.child(s, "body")?, depth + 1, out)?;
                Self::line(out, depth, "}");
            }
            "do_statement" => {
                Self::line(out, depth, "loop {");
                self.block_body(self.child(s, "body")?, depth + 1, out)?;
                let c = self.cond(self.child(s, "condition")?)?;
                Self::line(out, depth + 1, "continuing {");
                Self::line(out, depth + 2, &format!("break if !({c});"));
                Self::line(out, depth + 1, "}");
                Self::line(out, depth, "}");
            }
            "return_statement" => match self.c.named_children(s).first() {
                Some(&e) if self.ret_tagged.is_some() => {
                    let (rows, _) = self.ret_tagged.clone().expect("tagged return");
                    let (p, pre) = self.hoisting(|w| w.place(e))?;
                    for l in pre {
                        Self::line(out, depth, &l);
                    }
                    let at = p.at.map_or_else(|| "0u".to_string(), |a| convert(&a, &T::U32).s);
                    let (slot, off) = match &p.base {
                        Base::Null => ("0u".to_string(), "0u".to_string()),
                        Base::Global { row, .. } => {
                            let idx = rows.iter().position(|(_, r)| r == row).ok_or_else(|| self.err(e, "returned row missing from tagged set"))?;
                            (format!("{}u", idx + 1), at)
                        }
                        Base::Tagged { rows: r2, slot } if *r2 == rows => (slot.clone(), at),
                        _ => return Err(self.err(e, "unsupported pointer returned from tagged function")),
                    };
                    Self::line(out, depth, &format!("return vec2u({slot}, {off});"));
                }
                Some(&e) => {
                    let ret = self.ret.clone();
                    // A `?:` whose condition is a constant (a backend's switch, `UKL_SHARE`): its arm alone.
                    let mut e = e;
                    while self.kind(self.bare(e)) == "conditional_expression" {
                        match self.constant_cond(self.bare(e))? {
                            Some(arm) => e = arm,
                            None => break,
                        }
                    }
                    // `return c ? a : b` of an arm that must not run where C does not: a return in each branch.
                    let b = self.bare(e);
                    if self.kind(b) == "conditional_expression" {
                        let (ax, bx) = (self.child(b, "consequence")?, self.child(b, "alternative")?);
                        if !self.effect_free(ax) || !self.effect_free(bx) || self.calls_program(ax) || self.calls_program(bx) {
                            let (c, pre) = self.hoisting(|w| w.cond(w.child(b, "condition")?))?;
                            for l in pre {
                                Self::line(out, depth, &l);
                            }
                            Self::line(out, depth, &format!("if ({c}) {{"));
                            for (arm, last) in [(ax, false), (bx, true)] {
                                let (v, pre) = self.hoisting(|w| w.expr(arm))?;
                                for l in pre {
                                    Self::line(out, depth + 1, &l);
                                }
                                Self::line(out, depth + 1, &format!("return {};", convert(&v, &ret).s));
                                Self::line(out, depth, if last { "}" } else { "} else {" });
                            }
                            return Ok(());
                        }
                    }
                    let (v, pre) = self.hoisting(|w| w.expr(e))?;
                    for l in pre {
                        Self::line(out, depth, &l);
                    }
                    Self::line(out, depth, &format!("return {};", convert(&v, &ret).s));
                }
                None => Self::line(out, depth, "return;"),
            },
            "break_statement" => Self::line(out, depth, "break;"),
            "continue_statement" => Self::line(out, depth, "continue;"),
            "switch_statement" => self.switch(s, depth, out)?,
            ";" => {}
            k => return Err(self.err(s, &format!("the statement `{k}`"))),
        }
        Ok(())
    }

    /// A declaration's lines: each declarator a `let` (never assigned again) or a `var`.
    fn declaration(&mut self, s: usize) -> R<Vec<String>> {
        let tn = self.child(s, "type")?;
        let base = self.u.ty(tn)?;
        self.note_type(&base);
        let mut lines = Vec::new();
        for d in self.c.children_in(s, "declarator") {
            let id = self.declarator_name(d)?;
            let n = self.text(id).to_string();
            let inner = if self.kind(d) == "init_declarator" { self.child(d, "declarator")? } else { d };
            match self.kind(inner) {
                "identifier" => {
                    if let Some(v) = self.c.child(d, "value")
                        && self.handle(&base)
                    {
                        let sh = self.shape_of(v)?;
                        self.shapes.insert(d, sh);
                    }
                    let value = self.c.child(d, "value").map(|v| self.expr(v)).transpose()?;
                    let keyword = if self.assigned.contains(&d) || value.is_none() { "var" } else { "let" };
                    let line = match value {
                        // The value's own type is the declared one in WGSL (a narrow value read is a `u32`): WGSL
                        // infers it.
                        Some(v) if !matches!(v.ty, T::Abstract | T::AbstractFloat) => {
                            format!("{keyword} {} = {};", self.local(&n), convert(&v, &base).s)
                        }
                        Some(v) => format!("{keyword} {}: {} = {};", self.local(&n), base.wgsl(), convert(&v, &base).s),
                        None => format!("var {}: {};", self.local(&n), base.wgsl()),
                    };
                    lines.push(line);
                    self.declare(&n, Sym::Value { ty: base.clone(), decl: d });
                }
                "array_declarator" => {
                    if self.kind(d) == "init_declarator" {
                        return Err(self.err(d, "an array's initializer"));
                    }
                    let size = self.expr(self.child(inner, "size")?)?;
                    lines.push(format!("var {}: array<{}, {}>;", self.local(&n), base.wgsl(), size.s));
                    self.declare(&n, Sym::LocalArray { elem: base.clone() });
                }
                "pointer_declarator" => {
                    // A pointer: its index a `u32` where it is moved or starts past its base's first element.
                    let v = self.c.child(d, "value").ok_or_else(|| self.err(d, "a pointer declared without its value"))?;
                    let place = self.place(v)?;
                    let assigned = self.assigned.contains(&d);
                    if assigned && matches!(place.base, Base::Local { .. }) {
                        return Err(self.err(d, "a pointer to a function variable that is moved"));
                    }
                    if let Base::Tagged { rows, slot } = place.base {
                        let at = place.at.clone().map_or_else(|| "0u".to_string(), |e| convert(&e, &T::U32).s);
                        let kw = if assigned { "var" } else { "let" };
                        let ln = self.local(&n);
                        lines.push(format!("{kw} {ln} = vec2u({slot}, {at});"));
                        self.declare(
                            &n,
                            Sym::Ptr {
                                elem: base.clone(),
                                base: Base::Tagged { rows, slot: format!("{ln}.x") },
                                index: Some(format!("{ln}.y")),
                                decl: d,
                            },
                        );
                        continue;
                    }
                    let index = if assigned || place.at.is_some() {
                        let at = place.at.clone().map_or_else(|| "0u".to_string(), |e| convert(&e, &T::U32).s);
                        lines.push(format!("{} {} = {at};", if assigned { "var" } else { "let" }, self.local(&n)));
                        Some(self.local(&n))
                    } else {
                        None
                    };
                    self.declare(&n, Sym::Ptr { elem: base.clone(), base: place.base, index, decl: d });
                }
                k => return Err(self.err(d, &format!("a local declared by a `{k}`"))),
            }
        }
        Ok(lines)
    }

    fn for_loop(&mut self, s: usize, depth: usize, out: &mut String) -> R<()> {
        self.scoped(|w| {
            let mut init = Vec::new();
            for i in w.c.children_in(s, "initializer") {
                if w.kind(i) == "declaration" {
                    init.extend(w.declaration(i)?);
                } else {
                    init.extend(w.effects(i)?.into_iter().map(|l| format!("{l};")));
                }
            }
            let cond = w.c.child(s, "condition").map(|c| w.cond(c)).transpose()?;
            let update = match w.c.child(s, "update") {
                Some(u) => w.effects(u)?,
                None => Vec::new(),
            };
            if init.len() <= 1 && update.len() <= 1 {
                // WGSL's `for`, as C's.
                let i = init.first().map_or(String::new(), |l| l.trim_end_matches(';').to_string());
                let c = cond.unwrap_or_default();
                let u = update.first().cloned().unwrap_or_default();
                Self::line(out, depth, &format!("for ({i}; {c}; {u}) {{"));
                w.block_body(w.child(s, "body")?, depth + 1, out)?;
                Self::line(out, depth, "}");
            } else {
                // Several initializers or updates: the loop's parts written out.
                Self::line(out, depth, "{");
                for l in &init {
                    Self::line(out, depth + 1, l);
                }
                Self::line(out, depth + 1, "loop {");
                if let Some(c) = cond {
                    Self::line(out, depth + 2, &format!("if !({c}) {{ break; }}"));
                }
                w.block_body(w.child(s, "body")?, depth + 2, out)?;
                if !update.is_empty() {
                    Self::line(out, depth + 2, "continuing {");
                    for u in &update {
                        Self::line(out, depth + 3, &format!("{u};"));
                    }
                    Self::line(out, depth + 2, "}");
                }
                Self::line(out, depth + 1, "}");
                Self::line(out, depth, "}");
            }
            Ok(())
        })
    }

    /// Whether every way through statement `x` ends in a jump (`break`, `continue`, `return`): a block whose last
    /// statement does, an `if` whose arms both do (CLIF's blocks: a case that ends `if (c) {..continue;} else
    /// {..continue;}`).
    fn always_jumps(&self, x: usize) -> bool {
        match self.kind(x) {
            "break_statement" | "return_statement" | "continue_statement" => true,
            "compound_statement" => self.c.named_children(x).into_iter().rfind(|&c| self.kind(c) != "comment").is_some_and(|c| self.always_jumps(c)),
            "if_statement" => {
                let alt = self.c.child(x, "alternative").map(|a| self.c.named_children(a).first().copied().unwrap_or(a));
                self.c.child(x, "consequence").is_some_and(|c| self.always_jumps(c)) && alt.is_some_and(|a| self.always_jumps(a))
            }
            _ => false,
        }
    }

    /// A `switch`: each case's values, its statements without the `break` that ends them. A case that falls into the
    /// next with statements of its own is not written yet.
    fn switch(&mut self, s: usize, depth: usize, out: &mut String) -> R<()> {
        let subject = self.expr(self.child(s, "condition")?)?;
        Self::line(out, depth, &format!("switch ({}) {{", subject.s));
        let cases = self.c.named_children(self.child(s, "body")?);
        let mut selectors: Vec<String> = Vec::new();
        for (k, &case) in cases.iter().enumerate() {
            if self.kind(case) != "case_statement" {
                return Err(self.err(case, "a statement in a `switch` outside its cases"));
            }
            let value = self.c.child(case, "value");
            selectors.push(match value {
                Some(v) => convert(&self.expr(v)?, &subject.ty).s,
                None => "default".into(),
            });
            let body: Vec<usize> = self.c.named_children(case).into_iter().filter(|&b| Some(b) != value).collect();
            if body.is_empty() && k + 1 < cases.len() {
                continue;
            }
            let ends = body.last().is_some_and(|&b| self.always_jumps(b));
            if !ends && k + 1 < cases.len() {
                return Err(self.err(case, "a case that falls through into the next"));
            }
            let sel = if selectors.iter().any(|s| s == "default") { "default".to_string() } else { format!("case {}", selectors.join(", ")) };
            Self::line(out, depth + 1, &format!("{sel}: {{"));
            self.scoped(|w| {
                for &b in &body {
                    if w.kind(b) == "break_statement" && Some(&b) == body.last() {
                        continue;
                    }
                    w.stmt(b, depth + 2, out)?;
                }
                Ok(())
            })?;
            Self::line(out, depth + 1, "}");
            selectors.clear();
        }
        if !cases.iter().any(|&c| self.c.child(c, "value").is_none()) {
            Self::line(out, depth + 1, "default: {}");
        }
        Self::line(out, depth, "}");
        Ok(())
    }

    /// An expression as statements: assignments, increments and calls, each WGSL's statement; a comma's parts in
    /// order.
    fn effects(&mut self, e: usize) -> R<Vec<String>> {
        let e = self.bare(e);
        Ok(match self.kind(e) {
            "comma_expression" => {
                // The right after the left's effects: nothing of it put before the statement.
                let mut v = self.effects(self.child(e, "left")?)?;
                v.extend(self.unhoisted(|w| w.effects(w.child(e, "right")?))?);
                v
            }
            "assignment_expression" => {
                let op = self.op(e)?;
                let left = self.bare(self.child(e, "left")?);
                self.note_shape(left, self.child(e, "right")?)?;
                if self.pointer_field(left) {
                    // A pointer field set: its index (its row the value's shape's).
                    if op != "=" {
                        return Err(self.err(e, &format!("`{op}` on a pointer field")));
                    }
                    let p = self.place(self.child(e, "right")?)?;
                    let at = p.at.map_or_else(|| "0u".to_string(), |a| convert(&a, &T::U32).s);
                    let arg = self.child(left, "argument")?;
                    let owner = self.lvalue(self.bare(arg))?;
                    return Ok(vec![format!("{}.{} = {at}", owner.s, name(self.text(self.child(left, "field")?)))]);
                }
                if let Some(i) = self.moved_pointer(left)? {
                    // A pointer moved: its index.
                    let r = self.child(e, "right")?;
                    return Ok(vec![match op {
                        "=" => {
                            let p = self.place(r)?;
                            format!("{i} = {}", p.at.map_or_else(|| "0u".to_string(), |e| convert(&e, &T::U32).s))
                        }
                        "+=" | "-=" => format!("{i} {op} {}", convert(&self.expr(r)?, &T::U32).s),
                        _ => return Err(self.err(e, &format!("`{op}` on a pointer"))),
                    }]);
                }
                let right = self.expr(self.child(e, "right")?)?;
                if let Some(p) = self.element_place(left)?
                    && self.special(&p)
                {
                    // A write of a word atomics touch, of a packed element, or through a pointer of another type.
                    let v = if op == "=" {
                        right
                    } else {
                        let old = self.element(left, &p)?;
                        self.binary(&op[..op.len() - 1], old, right)?
                    };
                    return self.store(left, &p, v);
                }
                let l = self.lvalue(left)?;
                let r = match op {
                    "=" => convert(&right, &l.ty),
                    // `x op= y` is `x = x op y` in C's types; WGSL's compound assignment where the types agree.
                    _ => {
                        let o = &op[..op.len() - 1];
                        let common = if matches!(o, "<<" | ">>") { l.ty.clone() } else { T::common(&l.ty, &right.ty) };
                        // WGSL's own compound assignment where the types agree; never on a 64-bit value, whose
                        // operations are on its words.
                        if common == l.ty && !l.ty.wide() {
                            let r = if matches!(o, "<<" | ">>") { shift_amount(&right) } else { convert(&right, &l.ty) };
                            return Ok(vec![format!("{} {op} {}", l.s, r.s)]);
                        }
                        let v = self.binary(o, l.clone(), right)?;
                        convert(&v, &l.ty)
                    }
                };
                vec![format!("{} = {}", l.s, r.s)]
            }
            "update_expression" => {
                let a = self.bare(self.child(e, "argument")?);
                let op = self.op(e)?;
                if let Some(i) = self.moved_pointer(a)? {
                    return Ok(vec![format!("{i}{op}")]);
                }
                if let Some(p) = self.element_place(a)?
                    && self.special(&p)
                {
                    if let Some(word) = self.atomic_word(a)?
                        && !matches!(p.elem, T::Narrow { .. })
                    {
                        let f = if op == "++" { "atomicAdd" } else { "atomicSub" };
                        return Ok(vec![format!("{f}(&{word}, 1u)")]);
                    }
                    let old = self.element(a, &p)?;
                    let v = self.binary(&op[..1], old, E::new("1", T::Abstract, Form::Primary))?;
                    return self.store(a, &p, v);
                }
                let l = self.lvalue(a)?;
                if matches!(l.ty, T::Narrow { .. }) || l.ty.wide() {
                    // A narrow local wraps at its width; a 64-bit local is a `vec2u`, which WGSL cannot `++`/`--`.
                    let v = self.binary(&op[..1], l.clone(), E::new("1", T::Abstract, Form::Primary))?;
                    return Ok(vec![format!("{} = {}", l.s, convert(&v, &l.ty).s)]);
                }
                vec![format!("{}{op}", l.s)]
            }
            "call_expression" if self.idle(e)? => Vec::new(),
            "call_expression" => {
                let v = self.call(e)?;
                let f = self.text(self.bare(self.child(e, "function")?));
                match builtin(f) {
                    Some(Builtin::Same) => vec![format!("_ = {}", v.s)],
                    _ => vec![v.s],
                }
            }
            // `(void)x`: its value unused; what it does, done (a call's effects, `(void)f(&v)`).
            "cast_expression" if self.text(self.child(e, "type")?).trim() == "void" => {
                let v = self.bare(self.child(e, "value")?);
                match self.kind(v) {
                    "identifier" | "number_literal" | "true" | "false" => Vec::new(),
                    _ => self.effects(v)?,
                }
            }
            k => return Err(self.err(e, &format!("the expression `{k}` as a statement"))),
        })
    }

    /// Whether call `x` does nothing: a function of the program whose body only voids its parameters (`(void)m;`),
    /// its arguments names and constants.
    fn idle(&self, x: usize) -> R<bool> {
        let f = self.text(self.bare(self.child(x, "function")?));
        if builtin(f).is_some() || self.u.forwarders.contains_key(f) || self.u.overloads.contains_key(f) {
            return Ok(false);
        }
        let Some(&d) = self.u.functions.get(f) else { return Ok(false) };
        let plain = |a: usize| matches!(self.kind(self.bare(a)), "identifier" | "number_literal" | "true" | "false");
        // Its arguments with no effect: dropping the call drops nothing else.
        if !self.c.named_children(self.child(x, "arguments")?).into_iter().all(|a| self.effect_free(a)) {
            return Ok(false);
        }
        let Some(body) = self.c.child(d, "body") else { return Ok(false) };
        Ok(self.c.named_children(body).into_iter().all(|st| match self.kind(st) {
            "comment" => true,
            "expression_statement" => self.c.named_children(st).first().is_some_and(|&e| {
                self.kind(e) == "cast_expression" && self.c.child(e, "type").is_some_and(|t| self.text(t).trim() == "void") && self.c.child(e, "value").is_some_and(plain)
            }),
            _ => false,
        }))
    }

    /// The index of the pointer `x` names, where `x` is a pointer that is moved.
    fn moved_pointer(&self, x: usize) -> R<Option<String>> {
        if self.kind(x) != "identifier" {
            return Ok(None);
        }
        match self.lookup(self.text(x)) {
            Some(Sym::Ptr { index: Some(i), .. }) => Ok(Some(i.clone())),
            Some(Sym::Ptr { .. }) => Err(self.err(x, "a pointer moved that has no index")),
            _ => Ok(None),
        }
    }

    /// The place an element access `x` (`a[i]`, `p[i]`, `*p`) reads, where it is one.
    fn element_place(&mut self, x: usize) -> R<Option<Place>> {
        match self.kind(x) {
            "subscript_expression" => {
                let a = self.bare(self.child(x, "argument")?);
                let p = self.place(a)?;
                let i = self.index(x)?;
                let at = self.offset(p.at.clone(), i, false)?;
                Ok(Some(Place { at: Some(at), ..p }))
            }
            "pointer_expression" if self.op(x)? == "*" => Ok(Some(self.place(self.child(x, "argument")?)?)),
            _ => Ok(None),
        }
    }

    /// The word `x` names, when it is an element of an array atomics touch: its text (`a[i]`).
    fn atomic_word(&mut self, x: usize) -> R<Option<String>> {
        match self.element_place(x)? {
            Some(p) => match &p.base {
                Base::Global { row, .. } if self.atomic.contains(row) => Ok(Some(self.word(&p))),
                _ => Ok(None),
            },
            None => Ok(None),
        }
    }

    /// An element's text, as a reference (`a[i]`, `x`, `*p`): of a 32-bit element.
    fn word(&self, p: &Place) -> String {
        match &p.base {
            Base::Global { name, .. } | Base::Private { name } | Base::ArrayField { expr: name, .. } if self.word_ty(&p.base, &p.elem).wide() && !p.elem.wide() => {
                // A 32-bit word of an array of 64-bit ones: the vector's, then its word.
                match p.at.as_ref().and_then(|e| literal_value(&e.s)) {
                    Some(k) => format!("{name}[{}u][{}]", k / 2, k % 2),
                    None => {
                        let a = p.at.as_ref().map_or_else(|| "0u".to_string(), |e| e.as_operand(Form::Mul, false));
                        format!("{name}[{a} / 2u][{a} % 2u]")
                    }
                }
            }
            Base::Global { name, .. } | Base::Private { name } | Base::ArrayField { expr: name, .. } => format!("{name}[{}]", p.at.as_ref().map_or("0", |e| e.s.as_str())),
            Base::Local { deref, .. } => deref.clone(),
            Base::Tagged { .. } => "tagged".into(),
            Base::Null => "null".into(),
        }
    }

    /// The type an array's words are in WGSL: a row's element (`u32` for a narrow one, which is packed).
    fn word_ty(&self, base: &Base, elem: &T) -> T {
        match base {
            Base::Global { row, .. } => match self.row_elems.get(row) {
                Some(T::Narrow { .. }) | None => T::U32,
                Some(t) => t.clone(),
            },
            Base::Private { name } => match self.lookup_array(name) {
                Some(T::Narrow { .. }) | None => T::U32,
                Some(t) => t,
            },
            Base::ArrayField { elem, .. } => match elem {
                T::Narrow { .. } => T::U32,
                t => t.clone(),
            },
            Base::Local { .. } | Base::Null | Base::Tagged { .. } => elem.clone(),
        }
    }

    fn lookup_array(&self, n: &str) -> Option<T> {
        self.scopes.iter().rev().find_map(|s| s.iter().find(|(k, _)| name(k) == n).map(|(_, v)| v.clone())).and_then(|s| match s {
            Sym::LocalArray { elem } => Some(elem),
            _ => None,
        })
    }

    /// Where a narrow element of `p` lies: its word's index and its shift in the word, folded where the index is a
    /// constant.
    fn packed_at(&mut self, p: &Place, bits: u32) -> R<(String, E)> {
        let per = 32 / bits;
        let at = p.at.clone().unwrap_or_else(|| E::new("0u", T::U32, Form::Primary));
        let (w, sh) = if let Some(k) = literal_value(&at.s) {
            (E::u(format!("{}u", k / per)), E::u(format!("{}u", (k % per) * bits)))
        } else {
            let at = convert(&at, &T::U32);
            let w = self.binary("/", at.clone(), E::u(format!("{per}u")))?;
            let m = self.binary("%", at, E::u(format!("{per}u")))?;
            (w, self.binary("*", m, E::u(format!("{bits}u")))?)
        };
        let word = Place { base: p.base.clone(), elem: T::U32, at: Some(w) };
        Ok((self.word(&word), sh))
    }

    /// An element read: a load of a word atomics touch; a narrow element its bits of its word; an element read as
    /// another 32-bit type than its array's, its bits (`bitcast`).
    fn element(&mut self, x: usize, p: &Place) -> R<E> {
        if p.base == Base::Null {
            return Err(self.err(x, "a read through the null pointer"));
        }
        let atomic = matches!(&p.base, Base::Global { row, .. } if self.atomic.contains(row));
        let load = |w: String| if atomic { format!("atomicLoad(&{w})") } else { w };
        match &p.base {
            Base::Global { .. } | Base::Private { .. } | Base::ArrayField { .. } => {
                let word_ty = self.word_ty(&p.base, &p.elem);
                if let T::Narrow { bits, signed } = p.elem {
                    let (w, sh) = self.packed_at(p, bits)?;
                    let mut word = load(w);
                    if word_ty.wgsl() != if signed { "i32" } else { "u32" } {
                        word = format!("bitcast<{}>({word})", if signed { "i32" } else { "u32" });
                    }
                    let mut e = E::new(format!("extractBits({word}, {}, {bits}u)", sh.s), if signed { T::I32 } else { T::Small }, Form::Primary);
                    if !signed {
                        e.packed = Some((word, sh.s));
                        e.fits = bits;
                    }
                    return Ok(e);
                }
                if p.elem.wide() && !word_ty.wide() {
                    // A 64-bit element of an array of 32-bit words: its two words.
                    let T::Wide { signed } = p.elem else { unreachable!() };
                    let at = convert(&p.at.clone().unwrap_or_else(|| E::u("0u")), &T::U32);
                    let lo = self.binary("*", at, E::u("2u"))?;
                    let hi = self.binary("+", lo.clone(), E::u("1u"))?;
                    let word = |w: &Self, at: E| load(w.word(&Place { base: p.base.clone(), elem: T::U32, at: Some(at) }));
                    let (lo, hi) = (word(self, lo), word(self, hi));
                    let as_u32 = |t: String| if word_ty == T::U32 { t } else { format!("bitcast<u32>({t})") };
                    return Ok(E::wide(E::u(as_u32(lo)), E::u(as_u32(hi)), signed));
                }
                let w = load(self.word(p));
                if p.elem.wgsl() != word_ty.wgsl() {
                    if matches!(p.elem, T::Struct(_)) || matches!(word_ty, T::Struct(_)) {
                        return Err(self.err(x, "a structure read through a pointer of another type"));
                    }
                    return Ok(E::new(format!("bitcast<{}>({w})", p.elem.wgsl()), p.elem.clone(), Form::Primary));
                }
                Ok(E::new(w, p.elem.clone(), Form::Primary))
            }
            Base::Tagged { rows, slot } => {
                let helper = self.ensure_tagged_read(x, rows, &p.elem)?;
                let at = p.at.as_ref().map_or_else(|| "0u".to_string(), |a| convert(a, &T::U32).s);
                let res_ty = match p.elem {
                    T::Narrow { signed: true, .. } => T::I32,
                    T::Narrow { signed: false, .. } => T::Small,
                    ref t => t.clone(),
                };
                Ok(E::new(format!("{helper}({slot}, {at})"), res_ty, Form::Primary))
            }
            Base::Null => unreachable!(),
            Base::Local { deref, .. } => {
                if p.at.as_ref().is_some_and(|e| e.s != "0" && e.s != "0u") {
                    return Err(self.err(x, "an element past a function variable"));
                }
                Ok(E::new(deref.clone(), p.elem.clone(), if deref.starts_with('*') { Form::Unary } else { Form::Primary }))
            }
        }
    }

    /// Whether a store into `p` is more than `x = v`: an atomic's word, a packed element, a pointer of another type.
    fn special(&self, p: &Place) -> bool {
        matches!(p.elem, T::Narrow { .. })
            || matches!(&p.base, Base::Tagged { .. })
            || matches!(&p.base, Base::Global { row, .. } if self.atomic.contains(row))
            || p.elem.wgsl() != self.word_ty(&p.base, &p.elem).wgsl()
    }

    fn ensure_tagged_read(&mut self, x: usize, rows: &[(String, usize)], elem: &T) -> R<String> {
        let key = (false, rows.iter().map(|(_, r)| *r).collect::<Vec<_>>(), elem.c_name());
        if let Some(name) = self.tagged_map.get(&key) {
            return Ok(name.clone());
        }
        let id = self.tagged_helpers.len();
        let fname = format!("read_blk_{}_{id}", elem.c_name());
        self.tagged_map.insert(key, fname.clone());
        let ret_ty = elem.wgsl();
        let zero = match elem {
            T::U32 | T::Small | T::Narrow { signed: false, .. } => "0u".to_string(),
            T::I32 | T::Abstract | T::Narrow { signed: true, .. } => "0i".to_string(),
            T::F32 | T::AbstractFloat => "0.0f".to_string(),
            T::Wide { .. } => "vec2u()".to_string(),
            T::Struct(s) => format!("{}()", name(s)),
            _ => "0u".to_string(),
        };
        let mut s = format!("fn {fname}(slot: u32, at: u32) -> {ret_ty} {{\n    switch (slot) {{\n");
        for (idx, (rname, row)) in rows.iter().enumerate() {
            let gp = Place { base: Base::Global { name: rname.clone(), row: *row }, elem: elem.clone(), at: Some(E::u("at")) };
            let e = self.element(x, &gp)?;
            let ret_e = match elem {
                T::Narrow { signed: true, .. } => convert(&e, &T::I32),
                T::Narrow { signed: false, .. } => convert(&e, &T::U32),
                _ => convert(&e, elem),
            };
            writeln!(s, "        case {}u: {{ return {}; }}", idx + 1, ret_e.s).unwrap();
        }
        writeln!(s, "        default: {{ return {zero}; }}\n    }}\n}}").unwrap();
        self.tagged_helpers.push((fname.clone(), s));
        Ok(fname)
    }

    fn ensure_tagged_write(&mut self, x: usize, rows: &[(String, usize)], elem: &T) -> R<String> {
        let key = (true, rows.iter().map(|(_, r)| *r).collect::<Vec<_>>(), elem.c_name());
        if let Some(name) = self.tagged_map.get(&key) {
            return Ok(name.clone());
        }
        let id = self.tagged_helpers.len();
        let fname = format!("write_blk_{}_{id}", elem.c_name());
        self.tagged_map.insert(key, fname.clone());
        let val_ty = elem.wgsl();
        let mut s = format!("fn {fname}(slot: u32, at: u32, val: {val_ty}) {{\n    switch (slot) {{\n");
        for (idx, (rname, row)) in rows.iter().enumerate() {
            let gp = Place { base: Base::Global { name: rname.clone(), row: *row }, elem: elem.clone(), at: Some(E::u("at")) };
            let stmts = self.store(x, &gp, E::new("val", elem.clone(), Form::Primary))?;
            let body = stmts.into_iter().map(|l| format!("{l};")).collect::<Vec<_>>().join(" ");
            writeln!(s, "        case {}u: {{ {body} }}", idx + 1).unwrap();
        }
        writeln!(s, "        default: {{}}\n    }}\n}}").unwrap();
        self.tagged_helpers.push((fname.clone(), s));
        Ok(fname)
    }

    /// A store of `v` into the element `p` names, as statements: a narrow one into its bits of its word (atomics
    /// where other threads write the word's other bits; `insertBits` in a function's own array).
    fn store(&mut self, x: usize, p: &Place, v: E) -> R<Vec<String>> {
        if p.base == Base::Null {
            return Err(self.err(x, "a write through the null pointer"));
        }
        if let Base::Tagged { rows, slot } = &p.base {
            let helper = self.ensure_tagged_write(x, rows, &p.elem)?;
            let at = p.at.as_ref().map_or_else(|| "0u".to_string(), |a| convert(a, &T::U32).s);
            let vv = convert(&v, &p.elem);
            return Ok(vec![format!("{helper}({slot}, {at}, {})", vv.s)]);
        }
        let atomic = matches!(&p.base, Base::Global { row, .. } if self.atomic.contains(row));
        if let T::Narrow { bits, .. } = p.elem {
            let mask = if bits == 8 { "0xffu" } else { "0xffffu" };
            let v = convert(&convert(&v, &T::Narrow { bits, signed: false }), &T::U32);
            match &p.base {
                Base::Global { .. } | Base::Private { .. } | Base::ArrayField { .. } => {
                    let (word, sh) = self.packed_at(p, bits)?;
                    if matches!(p.base, Base::Private { .. } | Base::ArrayField { .. }) {
                        return Ok(vec![format!("{word} = insertBits({word}, {}, {}, {bits}u)", v.s, sh.s)]);
                    }
                    if !atomic {
                        return Err(self.err(x, "a narrow store into an array no atomic was found for"));
                    }
                    let (clear, set) = if sh.s == "0u" {
                        (format!("~{mask}"), v.s.clone())
                    } else {
                        let m = self.binary("<<", E::new(mask, T::U32, Form::Primary), sh.clone())?;
                        let set = self.binary("<<", v.clone(), sh)?;
                        (format!("~({})", m.s), set.s)
                    };
                    return Ok(vec![format!("atomicAnd(&{word}, {clear})"), format!("atomicOr(&{word}, {set})")]);
                }
                Base::Local { deref, .. } => return Ok(vec![format!("{deref} = {}", convert(&v, &p.elem).s)]),
                Base::Null | Base::Tagged { .. } => unreachable!(),
            }
        }
        let word_ty = self.word_ty(&p.base, &p.elem);
        let mut v = convert(&v, &p.elem);
        if p.elem.wgsl() != word_ty.wgsl() {
            v = E::new(format!("bitcast<{}>({})", word_ty.wgsl(), v.s), word_ty.clone(), Form::Primary);
        }
        let w = self.word(p);
        Ok(vec![if atomic { format!("atomicStore(&{w}, {})", v.s) } else { format!("{w} = {}", v.s) }])
    }

    /// `at` moved by `k` elements (back, `sub`), as a `u32`.
    fn offset(&mut self, at: Option<E>, k: E, sub: bool) -> R<E> {
        let k = convert(&k, &T::U32);
        if let Some(a) = &at
            && literal_value(&k.s) == Some(0)
        {
            return Ok(a.clone());
        }
        match at {
            None if !sub => Ok(k),
            None => self.binary("-", E::new("0u", T::U32, Form::Primary), k),
            Some(a) => self.binary(if sub { "-" } else { "+" }, convert(&a, &T::U32), k),
        }
    }

    /// A pointer expression's place: its base, and its index written.
    fn place(&mut self, x: usize) -> R<Place> {
        let x = self.bare(x);
        match self.kind(x) {
            "identifier" => match self.lookup(self.text(x)).cloned() {
                Some(Sym::Array { elem, row }) => Ok(Place { base: Base::Global { name: name(self.text(x)), row }, elem, at: None }),
                Some(Sym::Ptr { elem, base, index, .. }) => Ok(Place { base, elem, at: index.map(|i| E::new(i, T::U32, Form::Primary)) }),
                Some(Sym::LocalArray { elem }) => Ok(Place { base: Base::Private { name: self.local(self.text(x)) }, elem, at: None }),
                _ => Err(self.err(x, "a value used as a pointer")),
            },
            "pointer_expression" if self.op(x)? == "&" => {
                let a = self.bare(self.child(x, "argument")?);
                match self.kind(a) {
                    "subscript_expression" => self.element_place(a)?.ok_or_else(|| self.err(x, "the address of a local array's element")),
                    "identifier" => match self.lookup(self.text(a)) {
                        Some(Sym::Value { ty, .. }) => {
                            let n = self.local(self.text(a));
                            Ok(Place { base: Base::Local { pass: format!("&{n}"), deref: n }, elem: ty.clone(), at: None })
                        }
                        _ => Err(self.err(x, "the address of what is not a local value")),
                    },
                    _ => Err(self.err(x, "the address of a structure's field")),
                }
            }
            "binary_expression" if matches!(self.op(x)?, "+" | "-") => {
                let sub = self.op(x)? == "-";
                let (pl, kx) = if self.is_pointer(self.child(x, "left")?) { (self.child(x, "left")?, self.child(x, "right")?) } else { (self.child(x, "right")?, self.child(x, "left")?) };
                let p = self.place(pl)?;
                let k = self.expr(kx)?;
                if !k.ty.int() {
                    return Err(self.err(x, "a pointer moved by what is not an integer"));
                }
                let at = self.offset(p.at.clone(), k, sub)?;
                Ok(Place { at: Some(at), ..p })
            }
            "number_literal" if literal_value(self.text(x).trim_end_matches(['u', 'U', 'l', 'L'])) == Some(0) => Ok(Place { base: Base::Null, elem: T::U32, at: None }),
            "cast_expression" => {
                let p = self.place(self.child(x, "value")?)?;
                let t = self.child(x, "type")?;
                let to = self.u.ty(self.child(t, "type")?)?;
                if p.base == Base::Null {
                    return Ok(Place { elem: to, ..p });
                }
                if to == p.elem {
                    return Ok(p);
                }
                // A view of the same memory as another scalar type: its index in the new type's units.
                if matches!(to, T::Struct(_)) || matches!(p.elem, T::Struct(_)) || matches!(p.base, Base::Local { .. }) {
                    return Err(self.err(x, &format!("a pointer to {} read as a pointer to {}", p.elem.wgsl(), to.wgsl())));
                }
                let (from, into) = (self.size_of(x, &p.elem)?, self.size_of(x, &to)?);
                let at = match p.at {
                    None => None,
                    Some(a) if from > into => Some(self.binary("*", convert(&a, &T::U32), E::new(format!("{}u", from / into), T::U32, Form::Primary))?),
                    Some(a) if from < into => Some(self.binary("/", convert(&a, &T::U32), E::new(format!("{}u", into / from), T::U32, Form::Primary))?),
                    Some(a) => Some(a),
                };
                Ok(Place { base: p.base, elem: to, at })
            }
            "field_expression" if self.pointer_field(x) => {
                // A pointer field: its row the value's shape's, its index the field.
                let base = self.base_of(x)?;
                let elem = self.pointee(x)?;
                let arg = self.child(x, "argument")?;
                let owner = if self.op(x)? == "->" { self.handle_value(arg)? } else { self.expr(arg)? };
                let f = name(self.text(self.child(x, "field")?));
                let at = if base == Base::Null { None } else { Some(E::u(format!("{}.{f}", owner.as_operand(Form::Primary, false)))) };
                Ok(Place { base, elem, at })
            }
            "field_expression" if self.array_field(x) => {
                let arg = self.child(x, "argument")?;
                let owner = if self.op(x)? == "->" {
                    let p = self.place(arg)?;
                    self.element(x, &p)?
                } else {
                    self.expr(arg)?
                };
                let T::Struct(s) = &owner.ty else { return Err(self.err(x, "a field of what is not a structure")) };
                let f = self.text(self.child(x, "field")?);
                let elem = self.field_array(x, s, f)?.ok_or_else(|| self.err(x, "a field used as an array that is not one"))?;
                let base_s = if owner.form == Form::Primary { owner.s.clone() } else { format!("({})", owner.s) };
                let expr = format!("{base_s}.{}", name(f));
                Ok(Place { base: Base::ArrayField { expr, elem: elem.clone() }, elem, at: None })
            }
            "call_expression" => {
                let f = self.u.target(self.text(self.bare(self.child(x, "function")?)));
                let args = self.c.named_children(self.child(x, "arguments")?);
                let d = self.resolve(x, f, &args)?;
                if !self.returns_pointer(d) {
                    return Err(self.err(x, "a call that does not return a pointer used as one"));
                }
                let Base::Tagged { rows, .. } = self.base_of(x)? else {
                    return Err(self.err(x, "a pointer-returning function without tagged rows"));
                };
                let ret = self.u.ty(self.child(d, "type")?)?;
                let call = self.call_program(x, f, &args)?;
                let v = format!("ptr_{}", self.temps);
                self.temps += 1;
                if let Some(pre) = self.pre.as_mut() {
                    pre.push(format!("let {v} = {};", call.s));
                    Ok(Place { base: Base::Tagged { rows, slot: format!("{v}.x") }, elem: ret, at: Some(E::u(format!("{v}.y"))) })
                } else {
                    Err(self.err(x, "a pointer-returning call where its statement cannot bind it first"))
                }
            }
            "conditional_expression" => {
                let c = self.cond(self.child(x, "condition")?)?;
                let a = self.place(self.child(x, "consequence")?)?;
                let b = self.place(self.child(x, "alternative")?)?;
                let zero = || E::new("0u", T::U32, Form::Primary);
                let (ai, bi) = (a.at.clone().unwrap_or_else(zero), b.at.clone().unwrap_or_else(zero));
                if a.base.key() == b.base.key() && a.base.key() != Key::Local {
                    let at = E::new(format!("select({}, {}, {c})", convert(&bi, &T::U32).s, convert(&ai, &T::U32).s), T::U32, Form::Primary);
                    return Ok(Place { at: Some(at), ..a });
                }
                let Base::Tagged { rows, .. } = self.base_of(x)? else {
                    return Err(self.err(x, "a pointer chosen at run time between two bases"));
                };
                let slot_of = |base: &Base| -> R<String> {
                    match base {
                        Base::Null => Ok("0u".into()),
                        Base::Global { row, .. } => {
                            let idx = rows.iter().position(|(_, r)| r == row).ok_or_else(|| self.err(x, "branch row missing"))?;
                            Ok(format!("{}u", idx + 1))
                        }
                        Base::Tagged { rows: r2, slot } if *r2 == rows => Ok(slot.clone()),
                        _ => Err(self.err(x, "a pointer chosen at run time between incompatible bases")),
                    }
                };
                let (sa, sb) = (slot_of(&a.base)?, slot_of(&b.base)?);
                let slot = format!("select({sb}, {sa}, {c})");
                let at = E::new(format!("select({}, {}, {c})", convert(&bi, &T::U32).s, convert(&ai, &T::U32).s), T::U32, Form::Primary);
                Ok(Place { base: Base::Tagged { rows, slot }, elem: a.elem, at: Some(at) })
            }
            k => Err(self.err(x, &format!("a pointer computed by a `{k}`"))),
        }
    }

    /// An assignment's target: a local, an array's element, a structure's field.
    fn lvalue(&mut self, x: usize) -> R<E> {
        match self.kind(x) {
            "identifier" => match self.lookup(self.text(x)) {
                Some(Sym::Value { ty, .. }) => Ok(E::new(self.local(self.text(x)), ty.clone(), Form::Primary)),
                _ => Err(self.err(x, "an assignment to what is not a local")),
            },
            "subscript_expression" | "field_expression" | "pointer_expression" => self.expr(x),
            k => Err(self.err(x, &format!("an assignment to a `{k}`"))),
        }
    }

    /// A condition: a `bool`, as C's `x` tests `x != 0`.
    /// A test of a pointer that the bases decide: `p == 0`, `p != q`, `p` as a condition. `None` where `x` is no
    /// test of pointers.
    fn pointer_test(&self, x: usize) -> R<Option<bool>> {
        let pointer = |w: &Self, e: usize| {
            let e = w.bare(e);
            match w.kind(e) {
                "identifier" => matches!(w.lookup(w.text(e)), Some(Sym::Ptr { .. } | Sym::Array { .. } | Sym::LocalArray { .. })),
                "number_literal" | "cast_expression" | "null" => w.base_of(e).is_ok(),
                "field_expression" => w.pointer_field(e),
                _ => false,
            }
        };
        match self.kind(x) {
            "identifier" | "field_expression" if pointer(self, x) => Ok(Some(self.base_of(x)? != Base::Null)),
            "binary_expression" if matches!(self.op(x)?, "==" | "!=") => {
                let (l, r) = (self.child(x, "left")?, self.child(x, "right")?);
                let named = |w: &Self, e: usize| matches!(w.kind(w.bare(e)), "identifier" | "field_expression");
                if !(pointer(self, l) && pointer(self, r) && (named(self, l) || named(self, r))) {
                    return Ok(None);
                }
                let (a, b) = (self.base_of(l)?, self.base_of(r)?);
                let same = match (&a, &b) {
                    (Base::Null, Base::Null) => true,
                    (Base::Null, _) | (_, Base::Null) => false,
                    _ if a.key() != b.key() => false,
                    _ => return Err(self.err(x, "a comparison of two pointers into one array")),
                };
                Ok(Some(same == (self.op(x)? == "==")))
            }
            _ => Ok(None),
        }
    }

    fn cond(&mut self, x: usize) -> R<String> {
        let e = self.expr(x)?;
        Ok(convert(&e, &T::Bool).s)
    }

    fn index(&mut self, x: usize) -> R<E> {
        let i = match self.c.child(x, "index") {
            Some(i) => i,
            None => *self.c.named_children(self.child(x, "indices")?).first().ok_or_else(|| self.err(x, "a subscript without an index"))?,
        };
        let i = self.expr(i)?;
        if !i.ty.int() {
            return Err(self.err(x, "an index that is not an integer"));
        }
        Ok(i)
    }

    // Expressions.

    fn expr(&mut self, x: usize) -> R<E> {
        let x = self.bare(x);
        Ok(match self.kind(x) {
            "identifier" if let Some(v) = self.pointer_test(x)? => E::new(if v { "true" } else { "false" }, T::Bool, Form::Primary),
            "identifier" => {
                let n = self.text(x);
                match self.lookup(n) {
                    Some(Sym::Value { ty, .. }) => E::new(self.local(n), ty.clone(), Form::Primary),
                    Some(Sym::Uniform { ty }) => E::new(name(n), ty.clone(), Form::Primary),
                    Some(Sym::Array { .. } | Sym::LocalArray { .. } | Sym::Ptr { .. } | Sym::HandlePtr { .. }) => return Err(self.err(x, "a pointer used as a value")),
                    None => return Err(self.err(x, &format!("the unknown name `{n}`"))),
                }
            }
            // A sign the parser took into the literal (`-2`): C's negation of the constant.
            "number_literal" if let Some(t) = self.text(x).strip_prefix('-') => {
                let v = literal(t).ok_or_else(|| self.err(x, "a number WGSL has no literal for"))?;
                match v.ty {
                    T::Abstract | T::I32 | T::F32 | T::AbstractFloat => E::new(format!("-{}", v.s), v.ty, Form::Unary),
                    _ => self.binary("-", E::new("0", T::Abstract, Form::Primary), v)?,
                }
            }
            "number_literal" => literal(self.text(x)).ok_or_else(|| self.err(x, "a number WGSL has no literal for"))?,
            "char_literal" => {
                let t = self.text(x);
                let b = t.as_bytes();
                if b.len() == 3 {
                    E::new((b[1] as u32).to_string(), T::Abstract, Form::Primary)
                } else {
                    return Err(self.err(x, "an escaped character literal"));
                }
            }
            "true" | "false" => E::new(self.text(x), T::Bool, Form::Primary),
            "subscript_expression" => {
                let p = self.element_place(x)?.ok_or_else(|| self.err(x, "an index into what is not an array"))?;
                self.element(x, &p)?
            }
            "field_expression" => {
                if self.pointer_field(x) {
                    // As a condition: whether it is set, which its row decides.
                    let v = self.pointer_test(x)?.ok_or_else(|| self.err(x, "a pointer field used as a value"))?;
                    return Ok(E::new(if v { "true" } else { "false" }, T::Bool, Form::Primary));
                }
                let arg = self.child(x, "argument")?;
                let a = if self.op(x)? == "->" && matches!(self.lookup(self.text(self.bare(arg))), Some(Sym::HandlePtr { .. })) {
                    self.handle_value(arg)?
                } else if self.op(x)? == "->" {
                    let p = self.place(arg)?;
                    self.element(x, &p)?
                } else {
                    self.expr(arg)?
                };
                let f = self.text(self.child(x, "field")?);
                if a.ty == T::Vec4U32 && matches!(f, "x" | "y" | "z" | "w") {
                    return Ok(E::new(format!("{}.{f}", a.as_operand(Form::Primary, false)), T::U32, Form::Primary));
                }
                let T::Struct(s) = &a.ty else { return Err(self.err(x, "a field of what is not a structure")) };
                let ty = self.field_ty(x, s, f)?;
                E::new(format!("{}.{}", a.as_operand(Form::Primary, false), name(f)), ty, Form::Primary)
            }
            "binary_expression" if let Some(v) = self.pointer_test(x)? => E::new(if v { "true" } else { "false" }, T::Bool, Form::Primary),
            "binary_expression" => {
                let op = self.op(x)?;
                let l = self.expr(self.child(x, "left")?)?;
                // The right of `&&` and `||` is evaluated only where the left leaves it to decide.
                let r = if matches!(op, "&&" | "||") { self.unhoisted(|w| w.expr(w.child(x, "right")?))? } else { self.expr(self.child(x, "right")?)? };
                self.binary(op, l, r).map_err(|e| Error(format!("{} ({})", e.0, self.err(x, "here").0)))?
            }
            "unary_expression" => {
                let op = self.op(x)?;
                let a = self.expr(self.child(x, "argument")?)?;
                match op {
                    "!" if a.s == "true" || a.s == "false" => E::new(if a.s == "true" { "false" } else { "true" }, T::Bool, Form::Primary),
                    "!" => E::new(format!("!{}", convert(&a, &T::Bool).as_operand(Form::Unary, true)), T::Bool, Form::Unary),
                    "~" if a.ty.wide() => match &a.halves {
                        Some(h) => {
                            let T::Wide { signed } = a.ty else { unreachable!() };
                            let not = |w: &E| E::u(format!("~{}", w.as_operand(Form::Unary, true)));
                            E::wide(not(&h.0), not(&h.1), signed)
                        }
                        None => E::new(format!("~{}", a.as_operand(Form::Unary, true)), a.ty.clone(), Form::Unary),
                    },
                    "-" if a.ty.wide() => {
                        let zero = E::wide(E::u("0u"), E::u("0u"), false);
                        self.binary("-", zero, a)?
                    }
                    "~" => {
                        let a = promote(a);
                        // C's `~` on a promoted narrow value is a negative `int`.
                        let a = if a.ty == T::Small { convert(&a, &T::I32) } else { a };
                        E::new(format!("~{}", a.as_operand(Form::Unary, true)), a.ty, Form::Unary)
                    }
                    "-" => {
                        let a = promote(a);
                        let a = if a.ty == T::Small { convert(&a, &T::I32) } else { a };
                        if a.ty == T::U32 {
                            // C's negation of an unsigned value wraps: WGSL has no `-` on `u32`.
                            E::new(format!("0u - {}", a.as_operand(Form::Add, true)), T::U32, Form::Add)
                        } else {
                            E::new(format!("-{}", a.as_operand(Form::Unary, true)), a.ty, Form::Unary)
                        }
                    }
                    "+" => promote(a),
                    _ => return Err(self.err(x, &format!("the operator `{op}`"))),
                }
            }
            "cast_expression" => {
                let t = self.child(x, "type")?;
                let tn = self.child(t, "type")?;
                if self.c.child(t, "declarator").is_some() {
                    return Err(self.err(x, "a cast to a pointer"));
                }
                let to = self.u.ty(tn)?;
                let value = self.child(x, "value")?;
                if self.is_pointer(value) && to.int() {
                    // A pointer as an integer: its place's byte in its row (a row binds at an offset WebGPU aligns to
                    // 256 bytes, so its low bits are the address's).
                    let p = self.place(value)?;
                    let at = match p.at {
                        None => E::u("0u"),
                        Some(a) => {
                            let size = self.size_of(x, &p.elem)?;
                            let a = convert(&a, &T::U32);
                            if size == 1 { a } else { self.binary("*", a, E::u(format!("{size}u")))? }
                        }
                    };
                    return Ok(convert(&at, &to));
                }
                let v = self.expr(value)?;
                convert(&v, &to)
            }
            "conditional_expression" => {
                // A constant condition (a backend's switch, `UKL_SHARE`): its arm alone, as the expression's type.
                if let Some(arm) = self.constant_cond(x)? {
                    let t = self.ty_of(x)?;
                    let v = self.expr(arm)?;
                    return Ok(if t == T::Abstract { v } else { convert(&v, &t) });
                }
                let (ax, bx) = (self.child(x, "consequence")?, self.child(x, "alternative")?);
                // An arm that calls a function of the program, or has an effect, is run only where C runs it: a
                // `var` set by an `if` before the statement, where the statement evaluates its expressions once.
                let heavy = |w: &Self, arm: usize| !w.effect_free(arm) || w.calls_program(arm);
                if self.pre.is_some() && (heavy(self, ax) || heavy(self, bx)) {
                    let c = self.cond(self.child(x, "condition")?)?;
                    let (a, apre) = self.hoisting(|w| w.expr(ax))?;
                    let (b, bpre) = self.hoisting(|w| w.expr(bx))?;
                    let t = if a.ty == T::Bool && b.ty == T::Bool { T::Bool } else { T::common(&a.ty, &b.ty) };
                    let t = if t == T::Abstract { T::I32 } else { t };
                    let v = format!("pick_{}", self.temps);
                    self.temps += 1;
                    let mut lines = vec![format!("var {v}: {};", t.wgsl()), format!("if ({c}) {{")];
                    lines.extend(apre.iter().map(|l| format!("    {l}")));
                    lines.push(format!("    {v} = {};", convert(&a, &t).s));
                    lines.push("} else {".into());
                    lines.extend(bpre.iter().map(|l| format!("    {l}")));
                    lines.push(format!("    {v} = {};", convert(&b, &t).s));
                    lines.push("}".into());
                    self.pre.as_mut().expect("hoisting").extend(lines);
                    return Ok(E::new(v, t, Form::Primary));
                }
                let c = self.cond(self.child(x, "condition")?)?;
                let a = self.expr(ax)?;
                let b = self.expr(bx)?;
                for arm in [ax, bx] {
                    if !self.effect_free(arm) {
                        return Err(self.err(arm, "an arm of `?:` with an effect where its statement cannot run it first (a loop's condition)"));
                    }
                }
                let t = if a.ty == T::Bool && b.ty == T::Bool { T::Bool } else { T::common(&a.ty, &b.ty) };
                let t = if t == T::Abstract { T::I32 } else { t };
                E::new(format!("select({}, {}, {c})", convert(&b, &t).s, convert(&a, &t).s), t, Form::Primary)
            }
            "call_expression" => self.call(x)?,
            "pointer_expression" => {
                if self.op(x)? != "*" {
                    return Err(self.err(x, "an address used as a value"));
                }
                let p = self.place(self.child(x, "argument")?)?;
                self.element(x, &p)?
            }
            "sizeof_expression" => {
                // `sizeof(T)`: a type, or a name the parser read as an expression (a typedef's).
                let ty = match self.c.child(x, "type") {
                    Some(t) => self.u.ty(self.child(t, "type")?)?,
                    None => {
                        let v = self.bare(self.child(x, "value")?);
                        if self.kind(v) != "identifier" || self.lookup(self.text(v)).is_some() {
                            return Err(self.err(x, "`sizeof` of an expression"));
                        }
                        self.u.named_ty(v, self.text(v))?
                    }
                };
                E::new(format!("{}u", self.size_of(x, &ty)?), T::U32, Form::Primary)
            }
            "assignment_expression" | "update_expression" | "comma_expression" => {
                return Err(self.err(x, "an assignment or an increment inside an expression"));
            }
            k => return Err(self.err(x, &format!("the expression `{k}`"))),
        })
    }

    /// A type's size in bytes, as C lays it out (WGSL's too, for the types the printer writes).
    fn size_of(&self, at: usize, t: &T) -> R<u32> {
        match t {
            T::U32 | T::I32 | T::F32 => Ok(4),
            T::Narrow { bits, .. } => Ok(bits / 8),
            T::Wide { .. } => Ok(8),
            T::Struct(s) => {
                let d = *self.u.structs.get(s).ok_or_else(|| self.err(at, &format!("the unknown structure `{s}`")))?;
                let mut n = 0;
                for fd in self.c.named_children(self.child(d, "body")?) {
                    if self.kind(fd) == "field_declaration" {
                        let ft = self.u.ty(self.child(fd, "type")?)?;
                        n += self.size_of(fd, &ft)? * self.c.children_in(fd, "declarator").len() as u32;
                    }
                }
                Ok(n)
            }
            _ => Err(self.err(at, &format!("the size of {}", t.wgsl()))),
        }
    }

    fn field_ty(&self, at: usize, s: &str, f: &str) -> R<T> {
        let d = *self.u.structs.get(s).ok_or_else(|| self.err(at, &format!("the unknown structure `{s}`")))?;
        for fd in self.c.named_children(self.child(d, "body")?) {
            if self.kind(fd) == "field_declaration" && self.c.children_in(fd, "declarator").into_iter().any(|n| self.text(n) == f) {
                return self.u.ty(self.child(fd, "type")?);
            }
        }
        Err(self.err(at, &format!("`{s}` has no field `{f}`")))
    }

    /// Whether `x` has no effect: no call but WGSL's pure builtins, no assignment, no increment.
    fn effect_free(&self, x: usize) -> bool {
        (x..x + self.c.size(x)).all(|i| match self.kind(i) {
            "assignment_expression" | "update_expression" => false,
            "call_expression" => self.c.child(i, "function").is_some_and(|f| self.u.pure(self.text(self.bare(f)), &mut Vec::new())),
            _ => true,
        })
    }

    fn binary(&mut self, op: &str, l: E, r: E) -> R<E> {
        let form = Form::of(op);
        if !matches!(form, Form::And | Form::Or) && (l.ty.wide() || (r.ty.wide() && form != Form::Shift)) {
            return self.binary_wide(op, promote(l), promote(r));
        }
        let r = if form == Form::Shift && r.ty.wide() { r.words().0 } else { r };
        // A negative constant, or a subtraction, can make C's `int` negative: a `Small` is then an `i32`.
        let negative = |e: &E| e.ty == T::Abstract && e.s.starts_with('-');
        Ok(match form {
            Form::And | Form::Or => {
                let (l, r) = (convert(&l, &T::Bool), convert(&r, &T::Bool));
                // A pointer's test folded: `false && x`, `true || x`, and the side that decides nothing dropped.
                let (absorb, unit) = if form == Form::And { ("false", "true") } else { ("true", "false") };
                if l.s == absorb {
                    return Ok(l);
                }
                if l.s == unit {
                    return Ok(r);
                }
                if r.s == unit {
                    return Ok(l);
                }
                E::new(format!("{} {op} {}", l.as_operand(form, false), r.as_operand(form, true)), T::Bool, form)
            }
            Form::Shift => {
                let l = promote(l);
                let r = shift_amount(&r);
                let fits = if op == ">>" && let Ok(k) = r.s.trim_end_matches('u').parse::<u32>() { l.fits.saturating_sub(k) } else { 32 };
                let t = if l.ty == T::Abstract && op == ">>" { T::Abstract } else { l.ty.clone() };
                E::new(format!("{} {op} {}", l.as_operand(form, false), r.as_operand(form, true)), t, form).fitting(fits.max(1))
            }
            Form::Rel => {
                let (l, r) = if l.ty == T::Bool && r.ty == T::Bool { (l, r) } else { (promote(l), promote(r)) };
                let mut t = if l.ty == T::Bool && r.ty == T::Bool { T::Bool } else { T::common(&l.ty, &r.ty) };
                if t == T::Small && (negative(&l) || negative(&r)) {
                    t = T::I32;
                }
                let (l, r) = (convert(&l, &t), convert(&r, &t));
                E::new(format!("{} {op} {}", l.as_operand(form, false), r.as_operand(form, true)), T::Bool, form)
            }
            Form::Primary | Form::Unary => return Err(Error(format!("WGSL: the operator `{op}`"))),
            _ => {
                let (l, r) = (promote(l), promote(r));
                let mut t = T::common(&l.ty, &r.ty);
                if t == T::Small && (op == "-" || negative(&l) || negative(&r)) {
                    t = T::I32;
                }
                if t.float() && matches!(op, "%" | "&" | "|" | "^") {
                    return Err(Error(format!("WGSL: `{op}` on a float")));
                }
                // What `&` with a constant mask leaves: the mask's bits.
                let fits = match op {
                    "&" => [&l, &r].iter().filter_map(|e| literal_value(&e.s)).map(|v| 32 - v.leading_zeros()).min().unwrap_or(32).min(l.fits.max(r.fits)).max(1),
                    "|" | "^" => l.fits.max(r.fits),
                    "/" | "%" if t == T::Small || t == T::U32 => l.fits,
                    _ => 32,
                };
                let (l, r) = (convert(&l, &t), convert(&r, &t));
                E::new(format!("{} {op} {}", l.as_operand(form, false), r.as_operand(form, true)), t, form).fitting(fits)
            }
        })
    }

    /// A helper's call, the helper (and those it calls) noted for the kernel.
    fn helper(&mut self, f: &'static str, args: &[&E], ty: T) -> E {
        self.use_helper(f);
        E::new(format!("{f}({})", args.iter().map(|a| a.s.as_str()).collect::<Vec<_>>().join(", ")), ty, Form::Primary)
    }

    fn use_helper(&mut self, f: &'static str) {
        if self.helpers.insert(f) {
            let (_, deps, _) = HELPERS.iter().find(|(h, _, _)| *h == f).expect("a helper");
            for d in *deps {
                self.use_helper(d);
            }
        }
    }

    /// A binary operation of which an operand is 64-bit (a shift's left one): C's usual conversions to the 64-bit
    /// type, then WGSL's operation on the words.
    fn binary_wide(&mut self, op: &str, l: E, r: E) -> R<E> {
        let form = Form::of(op);
        if form == Form::Shift {
            let T::Wide { signed } = l.ty else { unreachable!() };
            let r = if r.ty.wide() { r.words().0 } else { shift_amount(&r) };
            let (lo, hi) = l.words();
            let k = literal_value(&r.s).filter(|_| r.ty != T::I32 || !r.s.starts_with('-'));
            // A word shifted: nothing where it is 0, or where its known bits are shifted out.
            let sh = |w: &E, o: &str, k: u32| {
                if w.is("0u") || (o == ">>" && w.fits <= k) {
                    E::u("0u")
                } else {
                    let fits = if o == ">>" { w.fits - k } else { (w.fits + k).min(32) };
                    E::new(format!("{} {o} {k}u", w.as_operand(Form::Shift, false)), T::U32, Form::Shift).fitting(fits)
                }
            };
            let or = |a: E, b: E| {
                if a.is("0u") {
                    b
                } else if b.is("0u") {
                    a
                } else {
                    let fits = a.fits.max(b.fits);
                    E::new(format!("{} | {}", a.as_operand(Form::BitOr, false), b.as_operand(Form::BitOr, true)), T::U32, Form::BitOr).fitting(fits)
                }
            };
            let sar = |k: u32| E::u(format!("bitcast<u32>(bitcast<i32>({}) >> {k}u)", hi.s));
            return Ok(match (op, k) {
                (_, Some(0)) => l,
                ("<<", Some(k)) if k < 32 => E::wide(sh(&lo, "<<", k), or(sh(&hi, "<<", k), sh(&lo, ">>", 32 - k)), signed),
                ("<<", Some(k)) if k < 64 => E::wide(E::u("0u"), if k == 32 { lo } else { sh(&lo, "<<", k - 32) }, signed),
                (">>", Some(k)) if k < 32 => {
                    let h = if signed { sar(k) } else { sh(&hi, ">>", k) };
                    E::wide(or(sh(&lo, ">>", k), sh(&hi, "<<", 32 - k)), h, signed)
                }
                (">>", Some(k)) if k < 64 => {
                    if signed {
                        E::wide(if k == 32 { hi.clone() } else { sar(k - 32) }, sar(31), signed)
                    } else {
                        E::wide(if k == 32 { hi } else { sh(&hi, ">>", k - 32) }, E::u("0u"), signed)
                    }
                }
                ("<<", _) => self.helper("u64_shl", &[&l, &r], l.ty.clone()),
                (_, _) if signed => self.helper("i64_shr", &[&l, &r], l.ty.clone()),
                _ => self.helper("u64_shr", &[&l, &r], l.ty.clone()),
            });
        }
        let t = T::common(&l.ty, &r.ty);
        let T::Wide { signed } = t else { unreachable!() };
        let (l, r) = (convert(&l, &t), convert(&r, &t));
        let ((ll, lh), (rl, rh)) = (l.words(), r.words());
        let narrow = lh.is("0u") && rh.is("0u");
        // Constants' sums, differences and products: written as the constant (C's `-9223372036854775807L - 1L`,
        // a negated literal).
        let value = |lo: &E, hi: &E| Some(u64::from(word_value(lo)?) | u64::from(word_value(hi)?) << 32);
        if let (Some(a), Some(b), "+" | "-" | "*") = (value(&ll, &lh), value(&rl, &rh), op) {
            let v = match op {
                "+" => a.wrapping_add(b),
                "-" => a.wrapping_sub(b),
                _ => a.wrapping_mul(b),
            };
            return Ok(E::wide(E::u(word_literal(v as u32)), E::u(word_literal((v >> 32) as u32)), signed));
        }
        let word_op = |o: &str, a: &E, b: &E| -> E {
            let f = Form::of(o);
            match o {
                "&" if a.is("0u") || b.is("0u") => E::u("0u"),
                "&" if a.is("0xffffffffu") => b.clone(),
                "&" if b.is("0xffffffffu") => a.clone(),
                "|" | "^" if a.is("0u") => b.clone(),
                "|" | "^" if b.is("0u") => a.clone(),
                _ => E::new(format!("{} {o} {}", a.as_operand(f, false), b.as_operand(f, true)), T::U32, f).fitting(if o == "&" { a.fits.min(b.fits) } else { a.fits.max(b.fits) }),
            }
        };
        Ok(match op {
            "&" | "|" | "^" if l.halves.is_some() || r.halves.is_some() => E::wide(word_op(op, &ll, &rl), word_op(op, &lh, &rh), signed),
            "&" | "|" | "^" => E::new(format!("{} {op} {}", l.as_operand(form, false), r.as_operand(form, true)), t, form),
            "==" | "!=" => {
                let eq = op == "==";
                if l.halves.is_some() || r.halves.is_some() {
                    let lo = E::new(format!("{} {op} {}", ll.as_operand(Form::Rel, false), rl.as_operand(Form::Rel, true)), T::Bool, Form::Rel);
                    if lh.s == rh.s {
                        lo
                    } else {
                        let hi = E::new(format!("{} {op} {}", lh.as_operand(Form::Rel, false), rh.as_operand(Form::Rel, true)), T::Bool, Form::Rel);
                        self.binary(if eq { "&&" } else { "||" }, lo, hi)?
                    }
                } else {
                    E::new(format!("{}({} {op} {})", if eq { "all" } else { "any" }, l.s, r.s), T::Bool, Form::Primary)
                }
            }
            "<" | ">" | "<=" | ">=" => {
                if narrow && !signed {
                    return self.binary(op, ll, rl);
                }
                // Against a value whose high word is 0 (a 32-bit one widened): the other's high word decides, else
                // the low words.
                if !signed && (rh.is("0u") || lh.is("0u")) {
                    let ((vl, vh), k, op) = if rh.is("0u") { ((&ll, &lh), &rl, op) } else { ((&rl, &rh), &ll, match op { "<" => ">", ">" => "<", "<=" => ">=", _ => "<=" }) };
                    let low = self.binary(op, vl.clone(), k.clone())?;
                    return if matches!(op, "<" | "<=") {
                        let hi0 = self.binary("==", vh.clone(), E::u("0u"))?;
                        self.binary("&&", hi0, low)
                    } else {
                        let hi = self.binary("!=", vh.clone(), E::u("0u"))?;
                        self.binary("||", hi, low)
                    };
                }
                let f = if signed { "i64_lt" } else { "u64_lt" };
                let (a, b, not) = match op {
                    "<" => (&l, &r, false),
                    ">" => (&r, &l, false),
                    "<=" => (&r, &l, true),
                    _ => (&l, &r, true),
                };
                let lt = self.helper(f, &[a, b], T::Bool);
                if not { E::new(format!("!{}", lt.s), T::Bool, Form::Unary) } else { lt }
            }
            "+" if ll.is("0u") && lh.is("0u") => r,
            "+" | "-" if rl.is("0u") && rh.is("0u") => l,
            "+" => self.helper("u64_add", &[&l, &r], t),
            "-" => self.helper("u64_sub", &[&l, &r], t),
            "*" if narrow => E { ty: t, ..self.helper("u32_mul_wide", &[&ll, &rl], T::Wide { signed }) },
            "*" => self.helper("u64_mul", &[&l, &r], t),
            "/" | "%" if narrow && !signed => E::wide(self.binary(op, ll, rl)?, E::u("0u"), signed),
            "/" | "%" => {
                let d = self.helper(if signed { "i64_divrem" } else { "u64_divrem" }, &[&l, &r], t.clone());
                E::new(format!("{}[{}]", d.s, if op == "/" { 0 } else { 1 }), t, Form::Primary)
            }
            _ => return Err(Error(format!("WGSL: the operator `{op}` on 64-bit values"))),
        })
    }

    fn call(&mut self, x: usize) -> R<E> {
        let f = self.text(self.bare(self.child(x, "function")?));
        let args: Vec<usize> = self.c.named_children(self.child(x, "arguments")?);
        // C's compare-and-swap, strong: WGSL's is weak (it may fail with the expected value seen), and a function may
        // not take a pointer to a buffer's atomic, so a function of the row's retries it (`atomic_cas_<row>`).
        if f == "__wgsl_cas" {
            let p = self.place(*args.first().ok_or_else(|| self.err(x, "a compare-and-swap without its word"))?)?;
            let Base::Global { name, .. } = &p.base else { return Err(self.err(x, "a compare-and-swap on what is not a buffer's or a workgroup's word")) };
            self.cas.insert(name.clone());
            let at = p.at.as_ref().map_or_else(|| "0u".to_string(), |a| convert(a, &T::U32).s);
            let (e, n) = (self.expr(args[1])?, self.expr(args[2])?);
            return Ok(E::new(format!("atomic_cas_{name}({at}, {}, {})", convert(&e, &T::U32).s, convert(&n, &T::U32).s), T::U32, Form::Primary));
        }
        // An atomic's word: the element itself, by reference.
        if let Some(Builtin::Atomic | Builtin::Store) = builtin(f) {
            let p = self.place(*args.first().ok_or_else(|| self.err(x, "an atomic without its word"))?)?;
            let mut a = vec![E::new(format!("&{}", self.word(&p)), p.elem.clone(), Form::Unary)];
            for &arg in &args[1..] {
                a.push(self.expr(arg)?);
            }
            return self.call_named(x, f, a, &args);
        }
        // A function of the program with pointer parameters: its copy for the arguments' bases.
        if builtin(f).is_none() && !self.u.forwarders.contains_key(f) {
            return self.call_program(x, f, &args);
        }
        let mut a = Vec::new();
        for &arg in &args {
            a.push(self.expr(arg)?);
        }
        self.call_named(x, f, a, &args)
    }

    fn call_program(&mut self, x: usize, f: &str, args: &[usize]) -> R<E> {
        let d = self.resolve(x, f, args)?;
        let params = self.params(d)?;
        if params.len() != args.len() {
            return Err(self.err(x, &format!("a call of `{f}` with {} arguments for {} parameters", args.len(), params.len())));
        }
        let mut places = Vec::new();
        for (&a, &p) in args.iter().zip(&params) {
            places.push(if self.pointer_param(p)?.is_some() && !self.handle_param(p)? { Some(self.place(a)?) } else { None });
        }
        let bases: Vec<Option<Base>> = places.iter().map(|p| p.as_ref().map(|p| p.base.clone())).collect();
        let shapes = self.arg_shapes(&params, args)?;
        let k = self.spec_of(d, &bases, &shapes).ok_or_else(|| self.err(x, "a call the survey did not see"))?;
        let mut out = Vec::new();
        for (j, (&a, &p)) in args.iter().zip(&params).enumerate() {
            match &places[j] {
                Some(pl) => match &pl.base {
                    Base::Global { .. } => {
                        if pl.at.is_some() {
                            self.specs[k].offset[j] = true;
                        }
                        if self.specs[k].offset[j] {
                            out.push(pl.at.clone().map_or_else(|| "0u".to_string(), |e| convert(&e, &T::U32).s));
                        }
                    }
                    Base::Local { pass, .. } => out.push(pass.clone()),
                    Base::Tagged { slot, .. } => {
                        let at = pl.at.clone().map_or_else(|| "0u".to_string(), |e| convert(&e, &T::U32).s);
                        out.push(format!("vec2u({slot}, {at})"));
                    }
                    Base::Private { .. } | Base::ArrayField { .. } => return Err(self.err(a, "a function's own array passed to a function")),
                    Base::Null => {}
                },
                None if self.handle_param(p)? => out.push(self.handle_value(a)?.s),
                None => {
                    let t = self.u.ty(self.child(p, "type")?)?;
                    out.push(convert(&self.expr(a)?, &t).s);
                }
            }
        }
        let ret = self.u.ty(self.child(d, "type")?)?;
        Ok(E::new(format!("{}({})", self.specs[k].wgsl, out.join(", ")), ret, Form::Primary))
    }

    /// A call of `f` on the arguments `a` (written already; `nodes` theirs). A function that only passes its
    /// parameters on to another (`ukl_sg_sum` to `subgroupAdd`) is that call, written where it is called.
    fn call_named(&mut self, x: usize, f: &str, a: Vec<E>, nodes: &[usize]) -> R<E> {
        let join = |a: &[E]| a.iter().map(|e| e.s.clone()).collect::<Vec<_>>().join(", ");
        if let Some(b) = builtin(f) {
            if Builtin::subgroup(f) {
                self.subgroups = true;
            }
            let first = a.first().map(|e| promote(e.clone()));
            return Ok(match b {
                Builtin::Barrier => E::new(format!("{f}()"), T::Void, Form::Primary),
                Builtin::Invocation => {
                    self.invocation = true;
                    E::new(self.names["invocation"].clone(), T::U32, Form::Primary)
                }
                Builtin::LaneId => {
                    self.lane = true;
                    E::new(self.names["lane"].clone(), T::U32, Form::Primary)
                }
                Builtin::Atomic | Builtin::Store => {
                    // The operands as the word's type.
                    let word = a.first().map_or(T::U32, |e| e.ty.clone());
                    let ops: Vec<E> = a.iter().enumerate().map(|(k, e)| if k == 0 { e.clone() } else { convert(e, &word) }).collect();
                    E::new(format!("{f}({})", join(&ops)), if b == Builtin::Store { T::Void } else { word }, Form::Primary)
                }
                Builtin::Same => {
                    let t = first.map_or(T::Void, |e| e.ty);
                    let t = if t == T::Abstract { T::I32 } else { t };
                    E::new(format!("{f}({})", join(&[convert(&a[0], &t)])), t, Form::Primary)
                }
                Builtin::Common => {
                    let t = T::common(&a[0].ty, &a[1].ty);
                    let ops: Vec<E> = a.iter().map(|e| convert(e, &t)).collect();
                    E::new(format!("{f}({})", join(&ops)), t, Form::Primary)
                }
                Builtin::Lane => {
                    let t = first.map_or(T::Void, |e| e.ty);
                    let t = if t == T::Abstract { T::U32 } else { t };
                    let ops = [convert(&a[0], &t), convert(&a[1], &T::U32)];
                    E::new(format!("{f}({})", join(&ops)), t, Form::Primary)
                }
                Builtin::Vote => E::new(format!("{f}({})", convert(&a[0], &T::Bool).s), T::Bool, Form::Primary),
                Builtin::Ballot => E::new(format!("{f}({})", convert(&a[0], &T::Bool).s), T::Vec4U32, Form::Primary),
                Builtin::Fma => {
                    let ops: Vec<E> = a.iter().map(|e| convert(e, &T::F32)).collect();
                    E::new(format!("fma({})", join(&ops)), T::F32, Form::Primary)
                }
                Builtin::BitcastF32 => E::new(format!("bitcast<f32>({})", a[0].s), T::F32, Form::Primary),
                Builtin::BitcastI32 => E::new(format!("bitcast<i32>({})", a[0].s), T::I32, Form::Primary),
                Builtin::F16ToF32 => E::new(format!("unpack2x16float({}).x", convert(&a[0], &T::U32).s), T::F32, Form::Primary),
                Builtin::Dot2F16 => {
                    let ops = [convert(&a[0], &T::U32), convert(&a[1], &T::U32), convert(&a[2], &T::F32)];
                    self.helper("wgsl_dot2_f16", &[&ops[0], &ops[1], &ops[2]], T::F32)
                }
            });
        }
        let d = *self.u.functions.get(f).ok_or_else(|| self.err(x, &format!("a call of `{f}`, which neither the program nor WGSL defines")))?;
        let params = self.params(d)?;
        if params.len() != a.len() {
            return Err(self.err(x, &format!("a call of `{f}` with {} arguments for {} parameters", a.len(), params.len())));
        }
        let mut conv = Vec::new();
        for (e, &p) in a.iter().zip(&params) {
            let t = self.u.ty(self.child(p, "type")?)?;
            conv.push(convert(e, &t));
        }
        let ret = self.u.ty(self.child(d, "type")?)?;
        if let Some((inner, order)) = self.u.forwarders.get(f) {
            // A forwarder: its callee on the arguments it passes on. One it drops must have no effect.
            for (k, &n) in nodes.iter().enumerate() {
                if !order.contains(&k) && !self.effect_free(n) {
                    return Err(self.err(n, &format!("an argument with an effect that `{f}` drops")));
                }
            }
            let (inner, order) = (inner.clone(), order.clone());
            let passed: Vec<E> = order.iter().map(|&k| conv[k].clone()).collect();
            let picked: Vec<usize> = order.iter().filter_map(|&k| nodes.get(k).copied()).collect();
            let v = self.call_named(x, &inner, passed, &picked)?;
            return Ok(convert(&v, &ret));
        }
        let shapes = self.arg_shapes(&params, nodes)?;
        let k = self.spec_of(d, &vec![None; conv.len()], &shapes).ok_or_else(|| self.err(x, "a call the survey did not see"))?;
        Ok(E::new(format!("{}({})", self.specs[k].wgsl, join(&conv)), ret, Form::Primary))
    }
}

/// C's integer promotion: a `bool` operand of arithmetic is an `int`.
fn promote(e: E) -> E {
    match &e.ty {
        T::Bool => convert(&e, &T::Small).fitting(1),
        T::Narrow { bits, signed: false } => {
            let b = *bits;
            E { ty: T::Small, fits: e.fits.min(b), ..e }
        }
        T::Narrow { signed: true, .. } => E { ty: T::I32, ..e },
        _ => e,
    }
}

/// A shift's amount: WGSL's is a `u32`.
fn shift_amount(r: &E) -> E {
    match r.ty {
        T::U32 | T::Abstract => r.clone(),
        _ => convert(r, &T::U32),
    }
}

/// `e` as type `to`, as C converts it: nothing where WGSL has it so already, or an abstract constant that takes it.
fn convert(e: &E, to: &T) -> E {
    if e.ty == *to {
        return e.clone();
    }
    if matches!(e.ty, T::Narrow { .. }) {
        return convert(&promote(e.clone()), to);
    }
    if e.ty.wide() || to.wide() {
        return convert_wide(e, to);
    }
    match (&e.ty, to) {
        // A store into a narrow place: C's conversion, the low bits (sign-extended where signed).
        (_, T::Narrow { bits, signed: false }) => {
            let v = convert(e, &T::U32);
            if v.fits <= *bits {
                E { ty: to.clone(), ..v }
            } else {
                let mask = if *bits == 8 { "0xffu" } else { "0xffffu" };
                E::new(format!("{} & {mask}", v.as_operand(Form::BitAnd, false)), to.clone(), Form::BitAnd).fitting(*bits)
            }
        }
        (_, T::Narrow { bits, signed: true }) => {
            if let Some((word, sh)) = &e.packed
                && e.fits == *bits
            {
                // The element's own bits, sign-extended from its word.
                return E::new(format!("extractBits(bitcast<i32>({word}), {sh}, {bits}u)"), to.clone(), Form::Primary);
            }
            let v = convert(e, &T::I32);
            E::new(format!("extractBits({}, 0u, {bits}u)", v.s), to.clone(), Form::Primary)
        }
        // A `Small` is a `u32` in WGSL already.
        (T::Small, T::U32) | (T::Abstract, T::Small) => E { ty: to.clone(), ..e.clone() },
        (T::Bool, T::Small) => E::new(format!("u32({})", e.s), T::Small, Form::Primary).fitting(1),
        (T::Abstract, t) if t.int() => E::new(e.s.clone(), to.clone(), e.form),
        (T::Abstract, T::F32) | (T::AbstractFloat, T::F32) => E::new(e.s.clone(), to.clone(), e.form),
        (T::Abstract, T::Bool) => E::new(if e.s == "0" { "false" } else { "true" }, T::Bool, Form::Primary),
        (_, T::Bool) => {
            let zero = if e.ty.float() { "0.0" } else { "0" };
            E::new(format!("{} != {zero}", e.as_operand(Form::Rel, false)), T::Bool, Form::Rel)
        }
        (_, T::Void) => e.clone(),
        _ => {
            let s = e.s.clone();
            E::new(format!("{}({s})", to.wgsl()), to.clone(), Form::Primary).fitting(if e.ty == T::Bool { 1 } else { e.fits })
        }
    }
}

/// A word's constant: decimal while short, else hex.
fn word_literal(v: u32) -> String {
    if v < 1 << 16 { format!("{v}u") } else { format!("{v:#x}u") }
}

/// The value of a word `word_literal` wrote; `None` for any other expression.
fn word_value(e: &E) -> Option<u32> {
    let digits = e.s.strip_suffix('u')?;
    match digits.strip_prefix("0x") {
        Some(hex) => u32::from_str_radix(hex, 16).ok(),
        None => digits.parse().ok(),
    }
}

/// `convert` where either type is 64-bit.
fn convert_wide(e: &E, to: &T) -> E {
    match (&e.ty, to) {
        (T::Wide { .. }, T::Wide { signed }) => e.clone().retag(*signed),
        (T::Wide { .. }, T::Bool) => {
            let (lo, hi) = e.words();
            if hi.is("0u") {
                convert(&lo, &T::Bool)
            } else if e.halves.is_some() {
                E::new(format!("{} || {}", convert(&lo, &T::Bool).as_operand(Form::Or, false), convert(&hi, &T::Bool).as_operand(Form::Or, true)), T::Bool, Form::Or)
            } else {
                E::new(format!("any({} != vec2u())", e.s), T::Bool, Form::Primary)
            }
        }
        (T::Wide { signed }, T::F32) => {
            let (lo, hi) = e.words();
            let hi = if *signed { convert(&hi, &T::I32) } else { hi };
            E::new(format!("f32({}) * 4294967296.0 + f32({})", hi.s, lo.s), T::F32, Form::Add)
        }
        (T::Wide { .. }, t) => convert(&e.words().0, t),
        (T::Abstract, T::Wide { signed }) if let Some(v) = abstract_value(&e.s) => {
            E::wide(E::u(word_literal(v as u64 as u32)), E::u(word_literal(((v as u64) >> 32) as u32)), *signed)
        }
        (T::I32 | T::Abstract, T::Wide { signed }) => {
            let v = convert(e, &T::I32);
            let sign = E::new(format!("{} >> 31u", v.as_operand(Form::Shift, false)), T::I32, Form::Shift);
            E::wide(E::u(format!("bitcast<u32>({})", v.s)), E::u(format!("bitcast<u32>({})", sign.s)), *signed)
        }
        (T::F32 | T::AbstractFloat, T::Wide { signed }) => {
            let hi = E::u(format!("u32({} / 4294967296.0)", e.as_operand(Form::Mul, false)));
            let lo = E::u(format!("u32({} - f32({}) * 4294967296.0)", e.as_operand(Form::Add, false), hi.s));
            E::wide(lo, hi, *signed)
        }
        (_, T::Wide { signed }) => E::wide(convert(e, &T::U32), E::u("0u"), *signed),
        _ => unreachable!(),
    }
}

impl E {
    fn retag(mut self, signed: bool) -> E {
        self.ty = T::Wide { signed };
        self
    }
}

/// The value of a C integer constant written as text (`5`, `-1`, `0x10u`), as a 64-bit integer.
fn abstract_value(s: &str) -> Option<i64> {
    let (neg, t) = match s.strip_prefix('-') {
        Some(t) => (true, t),
        None => (false, s),
    };
    let t = t.trim_end_matches('u');
    let v = if let Some(h) = t.strip_prefix("0x") { i64::from_str_radix(h, 16).ok()? } else { t.parse::<i64>().ok()? };
    Some(if neg { -v } else { v })
}

/// The value of an integer literal as written (`255u`, `0xffu`, `8`).
fn literal_value(s: &str) -> Option<u32> {
    let t = s.trim_end_matches('u');
    if let Some(h) = t.strip_prefix("0x") { u32::from_str_radix(h, 16).ok() } else { t.parse().ok() }
}

/// A C integer or float literal as WGSL's: `u` kept, a decimal without a suffix an abstract integer, octal written in
/// decimal. `None` for a 64-bit one.
fn literal(t: &str) -> Option<E> {
    let lower = t.to_ascii_lowercase();
    let hex = lower.starts_with("0x");
    let float = !hex && (lower.contains('.') || lower.contains('e')) || (!hex && lower.ends_with('f'));
    if float {
        let body = lower.trim_end_matches('f');
        let suffix = lower.ends_with('f');
        let body = if body.ends_with('.') { format!("{body}0") } else { body.to_string() };
        let body = if body.starts_with('.') { format!("0{body}") } else { body };
        return Some(if suffix { E::new(format!("{body}f"), T::F32, Form::Primary) } else { E::new(body, T::AbstractFloat, Form::Primary) });
    }
    let digits = lower.trim_end_matches(['u', 'l']);
    let suffix = &lower[digits.len()..];
    let value: u64 = if hex {
        u64::from_str_radix(&digits[2..], 16).ok()?
    } else if digits.len() > 1 && digits.starts_with('0') {
        u64::from_str_radix(&digits[1..], 8).ok()?
    } else {
        digits.parse().ok()?
    };
    // A 64-bit constant: C's `long` (or `unsigned long`) where its suffix or its value says so.
    let unsigned = suffix.contains('u');
    if suffix.contains('l') || value > u32::MAX as u64 || (value > i32::MAX as u64 && !hex && !unsigned) {
        let signed = !unsigned && !(hex && value > i64::MAX as u64);
        return Some(E::wide(E::u(word_literal(value as u32)), E::u(word_literal((value >> 32) as u32)), signed));
    }
    let shown = if hex { format!("0x{}", &digits[2..]) } else { value.to_string() };
    let fits = (64 - value.leading_zeros()).max(1);
    if suffix == "u" {
        Some(E::new(format!("{shown}u"), T::U32, Form::Primary).fitting(fits))
    } else if value > i32::MAX as u64 {
        // C's type of a constant too large for `int`: an unsigned one (hex), or `long` (decimal).
        if hex { Some(E::new(format!("{shown}u"), T::U32, Form::Primary)) } else { None }
    } else {
        Some(E::new(shown, T::Abstract, Form::Primary).fitting(fits))
    }
}
