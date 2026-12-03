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

use std::collections::{BTreeMap, BTreeSet, HashMap};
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
pub fn kernels(p: &rerail_ukl::Preprocess, main: &str) -> R<Vec<Kernel>> {
    let source = crate::source_of(p, main)?;
    let tape = crate::c_tape(&source)?;
    let c = C::new(&tape, &source.expanded.text);
    let unit = Unit::new(&c, &source)?;
    unit.kernels.iter().map(|&k| Writer::new(&unit).kernel(k)).collect()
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
        }
    }

    fn int(&self) -> bool {
        matches!(self, T::U32 | T::I32 | T::Abstract)
    }

    fn float(&self) -> bool {
        matches!(self, T::F32 | T::AbstractFloat)
    }

    /// C's usual arithmetic conversions on two operands' types (32-bit only).
    fn common(a: &T, b: &T) -> T {
        if a.float() || b.float() {
            return if *a == T::F32 || *b == T::F32 { T::F32 } else { T::AbstractFloat };
        }
        match (a, b) {
            (T::U32, _) | (_, T::U32) => T::U32,
            (T::I32, _) | (_, T::I32) | (T::Bool, _) | (_, T::Bool) => T::I32,
            _ => T::Abstract,
        }
    }
}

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
}

// --- The translation unit ------------------------------------------------------------------------------------------

/// The unit's declarations by name: typedefs, structures, functions and kernels.
struct Unit<'a, 't> {
    c: &'a C<'t>,
    source: &'a Source,
    /// A typedef's name, and the type node it names (its `type_definition`).
    typedefs: HashMap<String, usize>,
    /// A structure's name, and its `struct_specifier` with a body.
    structs: HashMap<String, usize>,
    /// A function's name, and its definition.
    functions: HashMap<String, usize>,
    /// The kernels' definitions, in order.
    kernels: Vec<usize>,
}

impl<'a, 't> Unit<'a, 't> {
    fn new(c: &'a C<'t>, source: &'a Source) -> R<Self> {
        let mut u = Unit { c, source, typedefs: HashMap::new(), structs: HashMap::new(), functions: HashMap::new(), kernels: Vec::new() };
        for d in c.named_children(c.root()) {
            match c.kind(d) {
                "type_definition" => {
                    if let Some(t) = c.child(d, "type") {
                        u.note_struct(t);
                    }
                    for n in c.children_in(d, "declarator") {
                        if c.kind(n) == "type_identifier" {
                            u.typedefs.insert(c.text(n).to_string(), d);
                        }
                    }
                }
                "struct_specifier" => u.note_struct(d),
                "function_definition" => {
                    let name = u.function_name(d)?;
                    if u.has_attr(d, "ukl_kernel") {
                        u.kernels.push(d);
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
        Ok(u)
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
                None => Err(self.err(t, "an unnamed structure")),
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
            ["uint8_t" | "int8_t" | "uint16_t" | "int16_t" | "char" | "short" | "unsigned char" | "unsigned short"] => {
                return Err(self.err(at, &format!("a value of the narrow type `{name}`")))
            }
            ["uint64_t" | "int64_t" | "size_t" | "long" | "ulong" | "double"] | ["unsigned", "long"] | ["long", "long"] | ["unsigned", "long", "long"] => {
                return Err(self.err(at, &format!("a value of the 64-bit type `{name}`")))
            }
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
}

impl E {
    fn new(s: impl Into<String>, ty: T, form: Form) -> E {
        E { s: s.into(), ty, form }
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
/// returns, from its first argument's type where it is that, and whether its value must be used.
enum Builtin {
    /// An atomic read-modify-write or load: a `u32` (or the word's type), its value may go unused.
    Atomic,
    /// `atomicStore`.
    Store,
    /// A barrier.
    Barrier,
    /// A function of its operand's type, whose value must be used.
    Same,
}

fn builtin(f: &str) -> Option<Builtin> {
    Some(match f {
        "atomicAdd" | "atomicSub" | "atomicOr" | "atomicAnd" | "atomicXor" | "atomicMin" | "atomicMax" | "atomicExchange" | "atomicLoad" => Builtin::Atomic,
        "atomicStore" => Builtin::Store,
        "workgroupBarrier" | "storageBarrier" => Builtin::Barrier,
        "countOneBits" | "countLeadingZeros" | "countTrailingZeros" | "reverseBits" | "firstLeadingBit" | "firstTrailingBit" | "min" | "max" | "abs" => Builtin::Same,
        _ => return None,
    })
}

// --- The writer --------------------------------------------------------------------------------------------------------

struct Writer<'u, 'a, 't> {
    u: &'u Unit<'a, 't>,
    c: &'a C<'t>,
    scopes: Vec<HashMap<String, Sym>>,
    /// The locals and parameters assigned after their declaration (by declarator node): `var`s.
    assigned: BTreeSet<usize>,
    /// The rows an atomic touches (by parameter node): `atomic<u32>`.
    atomic: BTreeSet<usize>,
    /// The functions the kernel reaches, in the order they are first called, and the structures its types name.
    reached: Vec<String>,
    structs: BTreeSet<String>,
    /// The return type of the function being written.
    ret: T,
    /// The names of the positions' builtins, chosen apart from the kernel's own names.
    names: BTreeMap<&'static str, String>,
}

impl<'u, 'a, 't> Writer<'u, 'a, 't> {
    fn new(u: &'u Unit<'a, 't>) -> Self {
        Writer { u, c: u.c, scopes: Vec::new(), assigned: BTreeSet::new(), atomic: BTreeSet::new(), reached: Vec::new(), structs: BTreeSet::new(), ret: T::Void, names: BTreeMap::new() }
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
                        (_, Some(t)) => Sym::Value { ty: t.clone(), decl: d },
                        _ => Sym::Value { ty: T::Void, decl: d },
                    };
                    let n = self.text(id).to_string();
                    self.declare(&n, sym);
                }
                return Ok(());
            }
            "assignment_expression" | "update_expression" => {
                let target = self.bare(self.child(x, if self.kind(x) == "assignment_expression" { "left" } else { "argument" })?);
                if self.kind(target) == "identifier"
                    && let Some(Sym::Value { decl, .. }) = self.lookup(self.text(target))
                {
                    self.assigned.insert(*decl);
                }
            }
            "pointer_expression" if self.op(x)? == "&" => {
                let target = self.bare(self.child(x, "argument")?);
                if self.kind(target) == "identifier" {
                    return Err(self.err(x, "the address of a local (a pointer into function memory)"));
                }
            }
            "call_expression" => {
                let f = self.bare(self.child(x, "function")?);
                let fname = self.text(f);
                if let Some(Builtin::Atomic | Builtin::Store) = builtin(fname) {
                    let args = self.c.named_children(self.child(x, "arguments")?);
                    let p = self.bare(*args.first().ok_or_else(|| self.err(x, "an atomic without its word"))?);
                    let row = self.atomic_row(p)?;
                    self.atomic.insert(row);
                } else if builtin(fname).is_none() {
                    if self.u.functions.contains_key(fname) {
                        if !self.reached.iter().any(|r| r == fname) {
                            self.reached.push(fname.to_string());
                            let d = self.u.functions[fname];
                            let saved = std::mem::take(&mut self.scopes);
                            self.scopes.push(HashMap::new());
                            let r = self.survey_function(d);
                            self.scopes = saved;
                            r?;
                        }
                    } else {
                        return Err(self.err(x, &format!("a call of `{fname}`, which neither the program nor WGSL defines")));
                    }
                }
            }
            _ => {}
        }
        for k in self.c.children(x) {
            self.survey(k)?;
        }
        Ok(())
    }

    fn survey_function(&mut self, d: usize) -> R<()> {
        for p in self.params(d)? {
            let n = self.text(self.declarator_name(p)?).to_string();
            let t = self.u.ty(self.child(p, "type")?)?;
            if self.kind(self.child(p, "declarator")?) != "identifier" {
                return Err(self.err(p, "a pointer or array parameter of a function"));
            }
            self.declare(&n, Sym::Value { ty: t, decl: p });
        }
        self.survey(self.child(d, "body")?)
    }

    /// The row an atomic's word `p` (`&a[i]`, or `a`: its first word) is in.
    fn atomic_row(&self, p: usize) -> R<usize> {
        let base = match self.kind(p) {
            "pointer_expression" => {
                let a = self.bare(self.child(p, "argument")?);
                if self.kind(a) != "subscript_expression" {
                    return Err(self.err(p, "an atomic on a word that is not an array's element"));
                }
                self.bare(self.child(a, "argument")?)
            }
            "identifier" => p,
            _ => return Err(self.err(p, "an atomic on a pointer computed at run time")),
        };
        match self.lookup(self.text(base)) {
            Some(Sym::Array { row, .. }) => Ok(*row),
            _ => Err(self.err(p, "an atomic on a word outside the kernel's buffers and workgroup arrays")),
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
        for (b, n) in [("global", "global_id"), ("local", "local_id"), ("group", "group_id"), ("groups", "num_groups"), ("x", "group_x"), ("y", "group_y"), ("z", "group_z")] {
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
                "ro" | "rw" | "shared" => self.declare(&n, Sym::Array { elem: ty, row: p }),
                "args" => self.declare(&n, Sym::Uniform { ty }),
                "local" => return Err(self.err(p, "a `LOCAL` row (threadgroup memory sized by the launch)")),
                "lane" | "nlanes" => return Err(self.err(p, "a SIMD-group position row")),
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
            let elem = if at {
                if !matches!(ty, T::U32 | T::I32) {
                    return Err(self.err(p, "an atomic on a word that is not 32-bit"));
                }
                format!("atomic<{}>", ty.wgsl())
            } else {
                ty.wgsl()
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
        for (p, kind, n, ty) in &positions {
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
        self.ret = T::Void;
        let mut text = String::new();
        writeln!(text, "@compute @workgroup_size({})", axes.join(", ")).unwrap();
        writeln!(text, "fn {}({}) {{", name(&kname), params.join(", ")).unwrap();
        for l in &lets {
            writeln!(text, "    {l}").unwrap();
        }
        self.block_body(body, 1, &mut text)?;
        text.push_str("}\n");

        // The functions it reaches, each written once, in the source's order.
        let mut functions = String::new();
        let mut reached: Vec<usize> = self.reached.iter().map(|f| self.u.functions[f]).collect();
        reached.sort();
        for d in reached {
            let saved = std::mem::take(&mut self.scopes);
            let r = self.function(d, &mut functions);
            self.scopes = saved;
            r?;
            functions.push('\n');
        }

        // The structures its types name, in the source's order.
        let mut structs: Vec<(usize, String)> = self.structs.iter().map(|s| (self.u.structs.get(s).copied().unwrap_or(0), s.clone())).collect();
        structs.sort();
        for (d, s) in &structs {
            self.structure(*d, s, &mut out)?;
            out.push('\n');
        }
        for part in [decls, shared, overrides] {
            if !part.is_empty() {
                out.push_str(&part);
                out.push('\n');
            }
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
            if !matches!(t, T::U32 | T::I32 | T::F32) {
                return Err(self.err(f, "a structure's field that is not a 32-bit scalar"));
            }
            for n in self.c.children_in(f, "declarator") {
                if self.kind(n) != "field_identifier" {
                    return Err(self.err(n, "a structure's field that is an array, a pointer or a bit field"));
                }
                writeln!(out, "    {}: {},", name(self.text(n)), t.wgsl()).unwrap();
            }
        }
        out.push_str("}\n");
        Ok(())
    }

    fn function(&mut self, d: usize, out: &mut String) -> R<()> {
        let n = self.u.function_name(d)?;
        let ret = self.u.ty(self.child(d, "type")?)?;
        self.note_type(&ret);
        self.scopes.push(HashMap::new());
        let mut ps = Vec::new();
        let mut copies = Vec::new();
        for p in self.params(d)? {
            let pn = self.text(self.declarator_name(p)?).to_string();
            let t = self.u.ty(self.child(p, "type")?)?;
            self.note_type(&t);
            // A parameter the body assigns: WGSL's are values, so it is a `var` of the argument.
            if self.assigned.contains(&p) {
                ps.push(format!("{}_in: {}", name(&pn), t.wgsl()));
                copies.push(format!("var {} = {}_in;", name(&pn), name(&pn)));
            } else {
                ps.push(format!("{}: {}", name(&pn), t.wgsl()));
            }
            self.declare(&pn, Sym::Value { ty: t, decl: p });
        }
        let r = if ret == T::Void { String::new() } else { format!(" -> {}", ret.wgsl()) };
        writeln!(out, "fn {}({}){r} {{", name(&n), ps.join(", ")).unwrap();
        for c in copies {
            writeln!(out, "    {c}").unwrap();
        }
        self.ret = ret;
        self.block_body(self.child(d, "body")?, 1, out)?;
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
                for l in self.declaration(s)? {
                    Self::line(out, depth, &l);
                }
            }
            "expression_statement" => {
                if let Some(&e) = self.c.named_children(s).first() {
                    for l in self.effects(e)? {
                        Self::line(out, depth, &format!("{l};"));
                    }
                }
            }
            "if_statement" => {
                let mut s = s;
                let mut head = format!("if ({}) {{", self.cond(self.child(s, "condition")?)?);
                loop {
                    Self::line(out, depth, &head);
                    self.block_body(self.child(s, "consequence")?, depth + 1, out)?;
                    let Some(alt) = self.c.child(s, "alternative") else { break };
                    let alt = self.c.named_children(alt).first().copied().unwrap_or(alt);
                    if self.kind(alt) == "if_statement" {
                        head = format!("}} else if ({}) {{", self.cond(self.child(alt, "condition")?)?);
                        s = alt;
                    } else {
                        Self::line(out, depth, "} else {");
                        self.block_body(alt, depth + 1, out)?;
                        break;
                    }
                }
                Self::line(out, depth, "}");
            }
            "for_statement" => self.for_loop(s, depth, out)?,
            "while_statement" => {
                Self::line(out, depth, &format!("while ({}) {{", self.cond(self.child(s, "condition")?)?));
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
                Some(&e) => {
                    let ret = self.ret.clone();
                    let v = convert(&self.expr(e)?, &ret);
                    Self::line(out, depth, &format!("return {};", v.s));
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
                    let value = self.c.child(d, "value").map(|v| self.expr(v)).transpose()?;
                    let keyword = if self.assigned.contains(&d) || value.is_none() { "var" } else { "let" };
                    let line = match value {
                        // The value's own type is the declared one: WGSL infers it.
                        Some(v) if v.ty == base => format!("{keyword} {} = {};", name(&n), v.s),
                        Some(v) => format!("{keyword} {}: {} = {};", name(&n), base.wgsl(), convert(&v, &base).s),
                        None => format!("var {}: {};", name(&n), base.wgsl()),
                    };
                    lines.push(line);
                    self.declare(&n, Sym::Value { ty: base.clone(), decl: d });
                }
                "array_declarator" => {
                    if self.kind(d) == "init_declarator" {
                        return Err(self.err(d, "an array's initializer"));
                    }
                    let size = self.expr(self.child(inner, "size")?)?;
                    lines.push(format!("var {}: array<{}, {}>;", name(&n), base.wgsl(), size.s));
                    self.declare(&n, Sym::LocalArray { elem: base.clone() });
                }
                k => return Err(self.err(d, &format!("a local declared by a `{k}` (a pointer)"))),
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
            let ends = body.last().is_some_and(|&b| matches!(self.kind(b), "break_statement" | "return_statement" | "continue_statement"));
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
                let mut v = self.effects(self.child(e, "left")?)?;
                v.extend(self.effects(self.child(e, "right")?)?);
                v
            }
            "assignment_expression" => {
                let op = self.op(e)?;
                let left = self.bare(self.child(e, "left")?);
                let right = self.expr(self.child(e, "right")?)?;
                if let Some(word) = self.atomic_word(left)? {
                    // A plain write of a word atomics touch.
                    let v = if op == "=" {
                        right
                    } else {
                        let old = E::new(format!("atomicLoad(&{word})"), self.lvalue(left)?.ty, Form::Primary);
                        self.binary(&op[..op.len() - 1], old, right)?
                    };
                    let t = self.lvalue(left)?.ty;
                    return Ok(vec![format!("atomicStore(&{word}, {})", convert(&v, &t).s)]);
                }
                let l = self.lvalue(left)?;
                let r = match op {
                    "=" => convert(&right, &l.ty),
                    // `x op= y` is `x = x op y` in C's types; WGSL's compound assignment where the types agree.
                    _ => {
                        let o = &op[..op.len() - 1];
                        let common = if matches!(o, "<<" | ">>") { l.ty.clone() } else { T::common(&l.ty, &right.ty) };
                        if common == l.ty {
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
                if let Some(word) = self.atomic_word(a)? {
                    let f = if op == "++" { "atomicAdd" } else { "atomicSub" };
                    return Ok(vec![format!("{f}(&{word}, 1)")]);
                }
                let l = self.lvalue(a)?;
                vec![format!("{}{op}", l.s)]
            }
            "call_expression" => {
                let v = self.call(e)?;
                let f = self.text(self.bare(self.child(e, "function")?));
                match builtin(f) {
                    Some(Builtin::Same) => vec![format!("_ = {}", v.s)],
                    _ => vec![v.s],
                }
            }
            // `(void)x`: nothing to do.
            "cast_expression" if self.text(self.child(e, "type")?).trim() == "void" => Vec::new(),
            k => return Err(self.err(e, &format!("the expression `{k}` as a statement"))),
        })
    }

    /// The word `x` names, when it is an element of an array atomics touch: its text (`a[i]`).
    fn atomic_word(&mut self, x: usize) -> R<Option<String>> {
        if self.kind(x) != "subscript_expression" {
            return Ok(None);
        }
        let base = self.bare(self.child(x, "argument")?);
        if self.kind(base) != "identifier" {
            return Ok(None);
        }
        match self.lookup(self.text(base)) {
            Some(Sym::Array { row, .. }) if self.atomic.contains(row) => {
                let i = self.index(x)?;
                Ok(Some(format!("{}[{}]", name(self.text(base)), i.s)))
            }
            _ => Ok(None),
        }
    }

    /// An assignment's target: a local, an array's element, a structure's field.
    fn lvalue(&mut self, x: usize) -> R<E> {
        match self.kind(x) {
            "identifier" => match self.lookup(self.text(x)) {
                Some(Sym::Value { ty, .. }) => Ok(E::new(name(self.text(x)), ty.clone(), Form::Primary)),
                _ => Err(self.err(x, "an assignment to what is not a local")),
            },
            "subscript_expression" | "field_expression" => self.expr(x),
            k => Err(self.err(x, &format!("an assignment to a `{k}`"))),
        }
    }

    /// A condition: a `bool`, as C's `x` tests `x != 0`.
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
            "identifier" => {
                let n = self.text(x);
                match self.lookup(n) {
                    Some(Sym::Value { ty, .. } | Sym::Uniform { ty }) => E::new(name(n), ty.clone(), Form::Primary),
                    Some(Sym::Array { .. } | Sym::LocalArray { .. }) => return Err(self.err(x, "an array used as a pointer")),
                    None => return Err(self.err(x, &format!("the unknown name `{n}`"))),
                }
            }
            "number_literal" => literal(self.text(x)).ok_or_else(|| self.err(x, "a number WGSL has no literal for (64-bit, or a suffix)"))?,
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
                let base = self.bare(self.child(x, "argument")?);
                if self.kind(base) != "identifier" {
                    return Err(self.err(x, "an index into a pointer computed at run time"));
                }
                let (elem, atomic) = match self.lookup(self.text(base)) {
                    Some(Sym::Array { elem, row }) => (elem.clone(), self.atomic.contains(row)),
                    Some(Sym::LocalArray { elem, .. }) => (elem.clone(), false),
                    _ => return Err(self.err(x, "an index into what is not an array")),
                };
                let i = self.index(x)?;
                let el = format!("{}[{}]", name(self.text(base)), i.s);
                if atomic { E::new(format!("atomicLoad(&{el})"), elem, Form::Primary) } else { E::new(el, elem, Form::Primary) }
            }
            "field_expression" => {
                if self.op(x)? != "." {
                    return Err(self.err(x, "a field through a pointer (`->`)"));
                }
                let a = self.expr(self.child(x, "argument")?)?;
                let T::Struct(s) = &a.ty else { return Err(self.err(x, "a field of what is not a structure")) };
                let f = self.text(self.child(x, "field")?);
                let ty = self.field_ty(x, s, f)?;
                E::new(format!("{}.{}", a.as_operand(Form::Primary, false), name(f)), ty, Form::Primary)
            }
            "binary_expression" => {
                let op = self.op(x)?;
                let l = self.expr(self.child(x, "left")?)?;
                let r = self.expr(self.child(x, "right")?)?;
                self.binary(op, l, r).map_err(|e| Error(format!("{} ({})", e.0, self.err(x, "here").0)))?
            }
            "unary_expression" => {
                let op = self.op(x)?;
                let a = self.expr(self.child(x, "argument")?)?;
                match op {
                    "!" => E::new(format!("!{}", convert(&a, &T::Bool).as_operand(Form::Unary, true)), T::Bool, Form::Unary),
                    "~" => {
                        let a = promote(a);
                        E::new(format!("~{}", a.as_operand(Form::Unary, true)), a.ty, Form::Unary)
                    }
                    "-" => {
                        let a = promote(a);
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
                let v = self.expr(self.child(x, "value")?)?;
                convert(&v, &to)
            }
            "conditional_expression" => {
                let c = self.cond(self.child(x, "condition")?)?;
                let a = self.expr(self.child(x, "consequence")?)?;
                let b = self.expr(self.child(x, "alternative")?)?;
                for arm in [self.child(x, "consequence")?, self.child(x, "alternative")?] {
                    if !self.effect_free(arm) {
                        return Err(self.err(arm, "an arm of `?:` with an effect (its `if` form is not written yet)"));
                    }
                }
                let t = if a.ty == T::Bool && b.ty == T::Bool { T::Bool } else { T::common(&a.ty, &b.ty) };
                let t = if t == T::Abstract { T::I32 } else { t };
                E::new(format!("select({}, {}, {c})", convert(&b, &t).s, convert(&a, &t).s), t, Form::Primary)
            }
            "call_expression" => self.call(x)?,
            "pointer_expression" => {
                if self.op(x)? != "&" {
                    return Err(self.err(x, "a read through a pointer (`*p`)"));
                }
                let a = self.bare(self.child(x, "argument")?);
                if self.kind(a) != "subscript_expression" {
                    return Err(self.err(x, "an address that is not an array's element"));
                }
                // An atomic's word: the element itself, not its load.
                let base = self.bare(self.child(a, "argument")?);
                let elem = match self.lookup(self.text(base)) {
                    Some(Sym::Array { elem, .. }) => elem.clone(),
                    _ => return Err(self.err(x, "an address into what is not a buffer or a workgroup array")),
                };
                let i = self.index(a)?;
                E::new(format!("&{}[{}]", name(self.text(base)), i.s), elem, Form::Unary)
            }
            "assignment_expression" | "update_expression" | "comma_expression" => {
                return Err(self.err(x, "an assignment or an increment inside an expression"));
            }
            k => return Err(self.err(x, &format!("the expression `{k}`"))),
        })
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
            "call_expression" => self.c.child(i, "function").is_some_and(|f| matches!(builtin(self.text(f)), Some(Builtin::Same))),
            _ => true,
        })
    }

    fn binary(&mut self, op: &str, l: E, r: E) -> R<E> {
        let form = Form::of(op);
        Ok(match form {
            Form::And | Form::Or => {
                let (l, r) = (convert(&l, &T::Bool), convert(&r, &T::Bool));
                E::new(format!("{} {op} {}", l.as_operand(form, false), r.as_operand(form, true)), T::Bool, form)
            }
            Form::Shift => {
                let l = promote(l);
                let r = shift_amount(&r);
                E::new(format!("{} {op} {}", l.as_operand(form, false), r.as_operand(form, true)), l.ty.clone(), form)
            }
            Form::Rel => {
                let t = if l.ty == T::Bool && r.ty == T::Bool { T::Bool } else { T::common(&l.ty, &r.ty) };
                let (l, r) = (convert(&l, &t), convert(&r, &t));
                E::new(format!("{} {op} {}", l.as_operand(form, false), r.as_operand(form, true)), T::Bool, form)
            }
            Form::Primary | Form::Unary => return Err(Error(format!("WGSL: the operator `{op}`"))),
            _ => {
                let t = T::common(&l.ty, &r.ty);
                if t.float() && matches!(op, "%" | "&" | "|" | "^") {
                    return Err(Error(format!("WGSL: `{op}` on a float")));
                }
                let (l, r) = (convert(&l, &t), convert(&r, &t));
                E::new(format!("{} {op} {}", l.as_operand(form, false), r.as_operand(form, true)), t, form)
            }
        })
    }

    fn call(&mut self, x: usize) -> R<E> {
        let f = self.text(self.bare(self.child(x, "function")?));
        let args: Vec<usize> = self.c.named_children(self.child(x, "arguments")?);
        match builtin(f) {
            Some(b) => {
                let mut a = Vec::new();
                for &arg in &args {
                    a.push(self.expr(arg)?);
                }
                let ty = match b {
                    Builtin::Barrier | Builtin::Store => T::Void,
                    Builtin::Atomic | Builtin::Same => a.first().map_or(T::Void, |e| promote(e.clone()).ty),
                };
                // An atomic's value is the word's type: convert its operand to it.
                if matches!(b, Builtin::Atomic | Builtin::Store) {
                    let t = ty.clone();
                    let word_ty = a.first().map(|e| e.ty.clone()).unwrap_or(T::U32);
                    for v in a.iter_mut().skip(1) {
                        *v = convert(v, &word_ty);
                    }
                    let s = format!("{f}({})", a.iter().map(|e| e.s.clone()).collect::<Vec<_>>().join(", "));
                    return Ok(E::new(s, if b == Builtin::Store { T::Void } else { t }, Form::Primary));
                }
                if f == "min" || f == "max" {
                    let t = T::common(&a[0].ty, &a[1].ty);
                    a = a.iter().map(|e| convert(e, &t)).collect();
                    let s = format!("{f}({})", a.iter().map(|e| e.s.clone()).collect::<Vec<_>>().join(", "));
                    return Ok(E::new(s, t, Form::Primary));
                }
                let s = format!("{f}({})", a.iter().map(|e| e.s.clone()).collect::<Vec<_>>().join(", "));
                Ok(E::new(s, ty, Form::Primary))
            }
            None => {
                let d = *self.u.functions.get(f).ok_or_else(|| self.err(x, &format!("a call of `{f}`, which neither the program nor WGSL defines")))?;
                let params = self.params(d)?;
                if params.len() != args.len() {
                    return Err(self.err(x, &format!("a call of `{f}` with {} arguments for {} parameters", args.len(), params.len())));
                }
                let mut a = Vec::new();
                for (&arg, &p) in args.iter().zip(&params) {
                    let t = self.u.ty(self.child(p, "type")?)?;
                    a.push(convert(&self.expr(arg)?, &t).s);
                }
                let ret = self.u.ty(self.child(d, "type")?)?;
                Ok(E::new(format!("{}({})", name(f), a.join(", ")), ret, Form::Primary))
            }
        }
    }
}

impl PartialEq for Builtin {
    fn eq(&self, other: &Self) -> bool {
        std::mem::discriminant(self) == std::mem::discriminant(other)
    }
}

/// C's integer promotion: a `bool` operand of arithmetic is an `int`.
fn promote(e: E) -> E {
    if e.ty == T::Bool { convert(&e, &T::I32) } else { e }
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
    match (&e.ty, to) {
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
            E::new(format!("{}({s})", to.wgsl()), to.clone(), Form::Primary)
        }
    }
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
    if suffix.contains('l') {
        return None;
    }
    let value: u64 = if hex {
        u64::from_str_radix(&digits[2..], 16).ok()?
    } else if digits.len() > 1 && digits.starts_with('0') {
        u64::from_str_radix(&digits[1..], 8).ok()?
    } else {
        digits.parse().ok()?
    };
    if value > u32::MAX as u64 {
        return None;
    }
    let shown = if hex { format!("0x{}", &digits[2..]) } else { value.to_string() };
    if suffix == "u" {
        Some(E::new(format!("{shown}u"), T::U32, Form::Primary))
    } else if value > i32::MAX as u64 {
        // C's type of a constant too large for `int`: an unsigned one (hex), or `long` (decimal).
        if hex { Some(E::new(format!("{shown}u"), T::U32, Form::Primary)) } else { None }
    } else {
        Some(E::new(shown, T::Abstract, Form::Primary))
    }
}
