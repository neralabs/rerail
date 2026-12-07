//! A library's functions as Rust written once, generic over their elements' widths, their arguments' shapes and the
//! lanes (rerail-ukl-lanes' `V<T, S, N>`): what a kernel's Rust calls instead of carrying the functions' instances.
//!
//! Each function of the kernel tape (the C lowered, one machine type a node, before any vectorizing) becomes one
//! `pub unsafe fn name<K: Shape, P0: Shape, .., const N: usize>(k: C<K, N>, a0: V<T0, P0, N>, ..)`: `k` the lanes
//! that run the call, each parameter's shape a type parameter. Rust's monomorphization then makes, at each call, the
//! instance of the shapes it is called with: one value's arithmetic, branches and loads where an argument is one value
//! for every lane, the lanes' where it is a lane each.
//!
//! What rustc cannot work out for itself is a variable's shape: associated types do not normalize in generic code, so
//! `J<J<A, B>, A>` is not `J<A, B>` to it. The generator works it out: a value's shape is the set of the parameters it
//! depends on (`Set`, a bit each, `LANES` for a lane each whatever the arguments), a variable's the union of what is
//! assigned to it and of the conditions it is assigned under, and it declares each variable at its shape, every
//! assignment converting into it (`V::set`, `V::at`).
//!
//! Control flow is the running lanes': every branch, loop and early exit keeps a condition of the lanes still running
//! it (`m*`), and a statement that leaves (`return`, `break`, `continue`) takes its lanes off each condition up to where
//! they go. Each condition has its own shape (`Fun::msets`): its enclosing one's and its test's, and those of the
//! conditions lanes leave it from. So a test of one value (a width, a flag) stays a branch of one value however its
//! function's other tests vary; where every shape is one value, every condition is a `bool`: the scalar C.
//!
//! Memory is as C's (the design "Structs and a Lean SSA", part 1): a variable that is an aggregate, or whose address is
//! taken, or that is read in parts, is a place in the function's frame (`faddr`), one for the call where what it holds
//! is one value, else each lane's own; an aggregate's value is its address. An aggregate parameter is the address of
//! its caller's copy, read there, and copied into the frame where the function writes it; an aggregate result is
//! copied to the place its caller passes last (`r`). Constant memory is the library's own (`static G*`).
//!
//! A function this does not yet write (threadgroup memory, a switch, a barrier, a thread's id, a float) is refused with
//! why, and so is every function that calls it: those stay each kernel's own.

use crate::k::{Builtin, Kind, M, Op, View};
use crate::lower::Program;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;

/// Where a function comes from, by the file its body is written in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Origin {
    /// The UglyKL library: its headers (`ukl/`) and its shims.
    Ukl,
    /// The engine's own reads, written in UglyKL (the tape and its formats' reads, `ukl/reads`, `ukl/body`).
    Rerail,
    /// A kernel's own source.
    Kernel,
}

/// The headers under `ukl/` that are the engine's, not UglyKL's: its tapes' and its lexers' reads and writers.
const RERAIL_HEADERS: &[&str] = &[
    "tape_view.h", "clif.h", "writer.h", "writer_mid.h", "lex_run.h", "lex_pool.h", "token.h", "z16_pieces.h", "join_common.h", "blx64.h", "long.h",
    "warp.h", "pp.h", "lane.h",
];

/// Where the function written in `file` comes from.
pub fn origin(file: &str) -> Origin {
    if let Some(rest) = file.split("/lib/ukl/").nth(1) {
        if rest.starts_with("reads/") || rest.starts_with("body/") || RERAIL_HEADERS.contains(&rest) {
            return Origin::Rerail;
        }
        return Origin::Ukl;
    }
    if file.contains("/mldb/builtin/") || file.contains("/mldb/block/") { Origin::Ukl } else { Origin::Kernel }
}

/// Each function's origin, one for all of a name's overloads: the UglyKL library's where any is (a macro's overloads,
/// as `ukl_min`'s, have the place of each use of the macro), else the engine's where any is.
pub fn origins(p: &Program) -> Vec<Origin> {
    let mut by_name: HashMap<&str, Origin> = HashMap::new();
    for f in p.funcs.iter().filter(|f| f.node.is_some()) {
        let o = origin(&f.file);
        let e = by_name.entry(f.name.as_str()).or_insert(o);
        if o == Origin::Ukl || (o == Origin::Rerail && *e == Origin::Kernel) {
            *e = o;
        }
    }
    p.funcs.iter().map(|f| by_name.get(f.name.as_str()).copied().unwrap_or(Origin::Kernel)).collect()
}

/// A library's Rust: its text, the functions written (by id) and those refused, with why.
pub struct Library {
    pub text: String,
    pub written: Vec<u32>,
    pub refused: Vec<(String, String)>,
    /// How each function written is called.
    pub callees: HashMap<u32, Callee>,
    /// Each function's shapes, as its callers see them.
    pub sums: HashMap<u32, Summary>,
}

/// The functions of `p` that `take` names (and that have bodies), as one module of generic Rust headed by `head`.
///
/// `below`: a library of the same program these functions may call (its functions named as it names them).
pub fn library(p: &Program, take: impl Fn(u32) -> bool, head: &str, below: Option<&Library>) -> Library {
    let v = View::new(&p.tape);
    let ids: Vec<u32> = (0..p.funcs.len() as u32).filter(|&i| p.funcs[i as usize].node.is_some() && !p.funcs[i as usize].kernel && take(i)).collect();
    // Callees first: a function's shape summary is its callers' (no function of a kernel recurses).
    let mut order: Vec<u32> = Vec::new();
    let mut seen = HashSet::new();
    fn visit(p: &Program, v: &View, id: u32, ids: &HashSet<u32>, seen: &mut HashSet<u32>, order: &mut Vec<u32>) {
        if !seen.insert(id) {
            return;
        }
        let n = p.funcs[id as usize].node.unwrap();
        for i in n..n + v.size(n) {
            if v.kind(i) == Kind::Call && ids.contains(&v.w(i, 0)) {
                visit(p, v, v.w(i, 0), ids, seen, order);
            }
        }
        order.push(id);
    }
    let set: HashSet<u32> = ids.iter().copied().collect();
    for &id in &ids {
        visit(p, &v, id, &set, &mut seen, &mut order);
    }
    // C's overloads of one name (`ukl_min` of each integer type) are one function generic over the element types in
    // which their Rust differs, where it differs in nothing else. Families are written callees first.
    let mut fams: Vec<String> = Vec::new();
    let mut members: HashMap<String, Vec<u32>> = HashMap::new();
    for &id in &order {
        let n = p.funcs[id as usize].name.clone();
        if !members.contains_key(&n) {
            fams.push(n.clone());
        }
        members.entry(n).or_default().push(id);
    }
    let fam_of = |id: u32| p.funcs[id as usize].name.clone();
    let mut fam_order: Vec<String> = Vec::new();
    let mut fseen: HashSet<String> = HashSet::new();
    fn fvisit(p: &Program, v: &View, f: &str, members: &HashMap<String, Vec<u32>>, fam_of: &dyn Fn(u32) -> String, seen: &mut HashSet<String>, order: &mut Vec<String>) {
        if !seen.insert(f.to_string()) {
            return;
        }
        for &id in &members[f] {
            let n = p.funcs[id as usize].node.unwrap();
            for i in n..n + v.size(n) {
                if v.kind(i) == Kind::Call {
                    let g = fam_of(v.w(i, 0));
                    if members.contains_key(&g) {
                        fvisit(p, v, &g, members, fam_of, seen, order);
                    }
                }
            }
        }
        order.push(f.to_string());
    }
    for f in &fams {
        fvisit(p, &v, f, &members, &fam_of, &mut fseen, &mut fam_order);
    }
    // The hot path (`UKL_HOT`): each function declared on it, and what it calls but a rare case (`UKL_COLD`).
    let mut hot: HashSet<u32> = HashSet::new();
    let mut todo: Vec<u32> = (0..p.funcs.len() as u32).filter(|&id| p.funcs[id as usize].hot).collect();
    while let Some(id) = todo.pop() {
        let f = &p.funcs[id as usize];
        if f.cold || !hot.insert(id) {
            continue;
        }
        if let Some(n) = f.node {
            todo.extend((n..n + v.size(n)).filter(|&i| v.kind(i) == Kind::Call).map(|i| v.w(i, 0)));
        }
    }
    let mut out = String::from(head);
    let mut sums: HashMap<u32, Summary> = below.map_or_else(HashMap::new, |b| b.sums.clone());
    let mut callees: HashMap<u32, Callee> = below.map_or_else(HashMap::new, |b| b.callees.clone());
    let (mut written, mut refused) = (Vec::new(), Vec::new());
    let mut globals: BTreeSet<u32> = BTreeSet::new();
    for fam in fam_order {
        // Each member's Rust, its name left to fill.
        let mut texts: Vec<(u32, Vec<String>)> = Vec::new();
        for &id in &members[&fam] {
            let r = Fun::new(p, &v, id, &sums, &callees).and_then(|mut e| e.write().map(|t| (t, e.summary(), std::mem::take(&mut e.globals))));
            match r {
                Ok((text, sum, gs)) => {
                    sums.insert(id, sum);
                    texts.push((id, tokens(&text)));
                    globals.extend(gs);
                }
                Err(why) => refused.push((fam.clone(), why)),
            }
        }
        // Members whose Rust differs only in element types, together.
        let mut groups: Vec<Vec<usize>> = Vec::new();
        for (m, (_, t)) in texts.iter().enumerate() {
            match groups.iter_mut().find(|g| same_but_elements(&texts[g[0]].1, t)) {
                Some(g) => g.push(m),
                None => groups.push(vec![m]),
            }
        }
        let many = groups.len() > 1;
        for g in groups {
            let first = &texts[g[0]].1;
            let name = if many { format!("{fam}_{}", texts[g[0]].0) } else { fam.clone() };
            // Each position where the members differ, by the members' types there: a type parameter each.
            let mut params: Vec<Vec<&str>> = Vec::new();
            let mut at: Vec<Option<usize>> = vec![None; first.len()];
            for (q, a) in at.iter_mut().enumerate() {
                let col: Vec<&str> = g.iter().map(|&m| texts[m].1[q].as_str()).collect();
                if col.contains(&"cast") {
                    continue;
                }
                if col.iter().any(|&x| x != col[0]) {
                    let k = params.iter().position(|c| *c == col).unwrap_or_else(|| {
                        params.push(col.clone());
                        params.len() - 1
                    });
                    *a = Some(k);
                }
            }
            let mut text = String::new();
            for (q, tok) in first.iter().enumerate() {
                match at[q] {
                    Some(k) => text += &format!("T{k}"),
                    None if g.iter().any(|&m| texts[m].1[q] == "cast") => text += "cast",
                    None => text += tok,
                }
            }
            let gens: String = (0..params.len()).map(|k| format!("T{k}: El, ")).collect();
            let mut files: Vec<&str> = g.iter().map(|&m| { let f = &p.funcs[texts[m].0 as usize].file; f.rsplit("/lib/").next().unwrap_or(f) }).collect();
            files.dedup();
            text = text.replacen("(FILES)", &format!("({})", files.join(", ")), 1);
            // A function `#[inline]`, whether a call is inlined the compiler's, by the code each instance simplifies
            // to; one on the hot path (`UKL_HOT`, and what it calls) `#[inline(always)]` (backend.h).
            if g.iter().all(|&m| hot.contains(&texts[m].0)) {
                text = text.replacen("#[inline]\n", "#[inline(always)]\n", 1);
            }
            text = text.replacen("pub unsafe fn NAME<", &format!("pub unsafe fn {name}<{gens}"), 1);
            for (j, &m) in g.iter().enumerate() {
                let id = texts[m].0;
                let types = params.iter().map(|c| el_name(c[j])).collect();
                callees.insert(id, Callee { name: name.clone(), types });
                written.push(id);
            }
            out.push('\n');
            out.push_str(&unmark(&text));
        }
    }
    // The constant memory its functions read: each variable of static storage, or string, the library's own.
    if !globals.is_empty() {
        out.push_str("\n// Constant memory.\n");
        for &off in &globals {
            let bytes = global_bytes(p, off);
            let list: Vec<String> = bytes.iter().map(|b| b.to_string()).collect();
            let _ = writeln!(out, "static G{off}: Bytes<{}> = Bytes([{}]);", bytes.len(), list.join(", "));
        }
    }
    if !refused.is_empty() {
        out.push_str("\n// Not written generic yet (each kernel's Rust carries its own):\n");
        let mut r = refused.clone();
        r.sort();
        r.dedup();
        for (n, why) in r {
            let _ = writeln!(out, "// - `{n}`: {why}");
        }
    }
    let mine: HashSet<u32> = written.iter().copied().collect();
    callees.retain(|id, _| mine.contains(id));
    sums.retain(|id, _| mine.contains(id));
    Library { text: out, written, refused, callees, sums }
}

/// How a library function is called: its Rust name and the element types it is generic over, for this instance.
#[derive(Clone, Debug)]
pub struct Callee {
    pub name: String,
    pub types: Vec<&'static str>,
}

impl Callee {
    /// A call's Rust with arguments `args` (the running lanes first), its types given: the shapes and lanes inferred.
    /// `lanes`: the lanes' count's text (`N` in a library's own functions).
    pub fn call(&self, args: &[String], lanes: &str) -> String {
        if self.types.is_empty() {
            return format!("{}({})", self.name, args.join(", "));
        }
        let shapes = vec!["_"; args.len()].join(", ");
        format!("{}::<{}, {shapes}, {lanes}>({})", self.name, self.types.join(", "), args.join(", "))
    }
}

const ELEMENTS: &[&str] = &["i8", "u8", "i16", "u16", "i32", "u32", "i64", "u64", "usize"];

fn el_name(t: &str) -> &'static str {
    ELEMENTS.iter().find(|&&e| e == t).copied().unwrap_or("u8")
}

/// A text's tokens: words (identifiers, numbers) and every other character alone.
fn tokens(s: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut word = String::new();
    for c in s.chars() {
        if c.is_ascii_alphanumeric() || c == '_' {
            word.push(c);
        } else {
            if !word.is_empty() {
                out.push(std::mem::take(&mut word));
            }
            out.push(c.to_string());
        }
    }
    if !word.is_empty() {
        out.push(word);
    }
    out
}

/// Whether two functions' tokens differ only in element types.
fn same_but_elements(a: &[String], b: &[String]) -> bool {
    let conv = |x: &str| x == "cast" || x == "same";
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x == y || (ELEMENTS.contains(&x.as_str()) && ELEMENTS.contains(&y.as_str())) || (conv(x) && conv(y)))
}

/// `text` with its conversions to their own type's marks gone.
fn unmark(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find(".same::<") {
        out += &rest[..i];
        let after = &rest[i..];
        rest = after.find(">()").map_or("", |j| &after[j + 3..]);
    }
    out + rest
}

/// A set of shapes: bit `i` parameter `i`'s, `LANES` a lane each whatever the arguments.
pub type Set = u64;
pub const LANES: Set = 1 << 63;

/// A function's shapes as its callers see them: its result's, over its parameters'.
#[derive(Clone, Copy)]
pub struct Summary {
    pub ret: Set,
}

/// The shape a set is: `U`, `L`, a parameter's, or their joins.
fn shape(s: Set) -> String {
    if s & LANES != 0 {
        return "L".into();
    }
    let ps: Vec<u32> = (0..63).filter(|i| s >> i & 1 != 0).collect();
    match ps.split_last() {
        None => "U".into(),
        // One parameter's, as plain lanes or one value (`Pl`): a variable's or a result's, whatever is assigned to
        // it (a shape of known lanes, `Seq`, `Lin`, `At`, is a parameter's own only as passed, `Fun::write`).
        Some((last, [])) => format!("Pl<P{last}>"),
        Some((last, rest)) => rest.iter().rev().fold(format!("P{last}"), |acc, p| format!("J<P{p}, {acc}>")),
    }
}

/// Parameter `i`'s type, of its own shape `P{i}` (an aggregate's, its address).
fn param_ty(m: M, i: usize) -> Result<String, String> {
    if m.is_agg() {
        return Ok(format!("V<usize, P{i}, N>"));
    }
    Ok(match el(m)? {
        Some(t) => format!("V<{t}, P{i}, N>"),
        None => format!("C<P{i}, N>"),
    })
}

/// A machine type's Rust element (`None`: a condition, a `bool`).
fn el(m: M) -> Result<Option<&'static str>, String> {
    Ok(Some(match m {
        M::B => return Ok(None),
        M::I8 => "i8",
        M::U8 => "u8",
        M::I16 => "i16",
        M::U16 => "u16",
        M::I32 => "i32",
        M::U32 => "u32",
        M::I64 => "i64",
        M::U64 => "u64",
        M::PTR => "usize",
        M::F32 | M::F64 => return Err("a float".into()),
        M::VOID => return Err("a void value".into()),
        _ => return Err("an aggregate by value".into()),
    }))
}

/// A value's Rust type at shape `s`.
fn ty(m: M, s: Set) -> Result<String, String> {
    Ok(match el(m)? {
        Some(t) => format!("V<{t}, {}, N>", shape(s)),
        None => format!("C<{}, N>", shape(s)),
    })
}

/// An expression's Rust, and its shape and machine type.
struct Ex {
    code: String,
    set: Set,
    m: M,
}

/// One function being written.
struct Fun<'a> {
    p: &'a Program,
    v: &'a View<'a>,
    id: u32,
    node: usize,
    sums: &'a HashMap<u32, Summary>,
    callees: &'a HashMap<u32, Callee>,
    params: Vec<M>,
    ret: M,
    /// Each variable's type and shape, by its number.
    vars: BTreeMap<u32, (M, Set)>,
    /// Each running-lanes condition's shape, by its name (the passes name them alike): its enclosing condition's, its
    /// test's, and the conditions' lanes leave it from.
    msets: HashMap<String, Set>,
    /// The parameters assigned in the body (the others are bound as passed).
    reassigned: std::collections::HashSet<u32>,
    /// The shape of its result.
    ret_set: Set,
    /// The variables in the frame (an aggregate, one whose address is taken, one read in parts; an aggregate
    /// parameter the function writes, copied there): each one's bytes and the shape of what it holds (`LANES` where its
    /// address goes elsewhere than a read, a write, a copy or a call's aggregate argument).
    frame: BTreeMap<u32, (u32, Set)>,
    /// The aggregate parameters copied into the frame (written, or their address taken further).
    copied: HashSet<u32>,
    /// The frame's places for calls (an aggregate argument's copy, an aggregate result), by name: bytes and shape.
    temps: BTreeMap<String, (u32, Set)>,
    /// The constant memory it reads: offsets into the program's.
    globals: BTreeSet<u32>,
    out: String,
    ind: usize,
    tmp: u32,
    /// The running-lanes conditions in scope, outermost first, each with what leaves through it (`Exit`).
    stack: Vec<(String, Scope)>,
    /// Whether the analysis (no text) is running.
    dry: bool,
    /// The running-lanes conditions that hold every lane where the code being written runs, by name: the function's
    /// own until a `return` leaves it; one of one value (a `bool`) under the `if m.any()` that guards it; a branch's
    /// of such a condition on a test of one value. An assignment under one is the value, not a select of the lanes.
    full: HashMap<String, bool>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Scope {
    Function,
    Loop,
    Round,
    Branch,
}

impl<'a> Fun<'a> {
    fn new(p: &'a Program, v: &'a View<'a>, id: u32, sums: &'a HashMap<u32, Summary>, callees: &'a HashMap<u32, Callee>) -> Result<Fun<'a>, String> {
        let node = p.funcs[id as usize].node.ok_or("no body")?;
        let np = v.w(node, 4) as usize;
        let params: Vec<M> = (0..np).map(|i| M(v.w(node, 6 + 2 * i))).collect();
        let ret = M(v.w(node, 3));
        let mut vars = BTreeMap::new();
        for (i, &m) in params.iter().enumerate().filter(|(_, m)| !m.is_agg()) {
            vars.insert(i as u32, (m, 1u64 << i));
        }
        if np > 62 {
            return Err("more than 62 parameters".into());
        }
        let mut f = Fun {
            p,
            v,
            id,
            node,
            sums,
            callees,
            params,
            ret,
            vars,
            msets: HashMap::new(),
            reassigned: Default::default(),
            ret_set: 0,
            frame: BTreeMap::new(),
            copied: HashSet::new(),
            temps: BTreeMap::new(),
            globals: BTreeSet::new(),
            out: String::new(),
            ind: 0,
            tmp: 0,
            stack: Vec::new(),
            dry: true,
            full: HashMap::new(),
        };
        f.places();
        Ok(f)
    }

    /// Whether variable `var` is an aggregate parameter.
    fn agg_param(&self, var: u32) -> bool {
        self.params.get(var as usize).is_some_and(|m| m.is_agg())
    }

    /// Whether variable `var` is a value (read and written whole, never by address): not the frame's.
    fn plain(&self, var: u32) -> bool {
        !self.frame.contains_key(&var) && !self.agg_param(var)
    }

    /// The variables the frame holds (`frame`, `copied`): each variable read or written other than whole, by how its
    /// address is used. A use of the address (through constant offsets, a field's) as a read's, a write's, a copy's or
    /// a call's aggregate argument (which the call copies) keeps the variable's shape what is written to it; any other
    /// (a pointer passed on, stored, compared) gives it a place each lane.
    fn places(&mut self) {
        let (v, n) = (self.v, self.node);
        let mut parent: HashMap<usize, usize> = HashMap::new();
        for q in n..n + v.size(n) {
            for c in v.children(q) {
                parent.insert(c, q);
            }
        }
        for i in n + 1..n + v.size(n) {
            if v.kind(i) != Kind::Local {
                continue;
            }
            let (size, inner, var) = (v.w(i, 1), v.w(i, 2), v.w(i, 3));
            let agg = self.agg_param(var);
            let q = parent[&i];
            let whole = !agg
                && inner == 0
                && v.child(q, 0) == i
                && match v.kind(q) {
                    Kind::Load | Kind::Store => !M(v.w(q, 0)).is_agg() && M(v.w(q, 0)).bytes() == size,
                    Kind::Update => M(v.w(q, 1)).bytes() == size,
                    _ => false,
                };
            if whole {
                continue;
            }
            // The address's use, past its constant offsets.
            let mut t = i;
            while let Some(&q) = parent.get(&t)
                && v.kind(q) == Kind::Bin
                && Op::of(v.w(q, 0)) == Op::Add
                && v.child(q, 0) == t
                && v.kind(v.child(q, 1)) == Kind::Const
            {
                t = q;
            }
            let q = parent[&t];
            let pos = v.children(q).position(|c| c == t).unwrap_or(usize::MAX);
            let (written, escapes) = match v.kind(q) {
                Kind::Load => (false, pos != 0),
                Kind::Store | Kind::Update | Kind::Zero => (pos == 0, pos != 0),
                Kind::Copy => (pos == 0, pos > 1),
                Kind::Call => {
                    let callee = self.p.funcs[v.w(q, 0) as usize].node.expect("a callee's body");
                    let agg_arg = pos < v.w(callee, 4) as usize && M(v.w(callee, 6 + 2 * pos)).is_agg();
                    (false, !agg_arg)
                }
                Kind::Return => (false, !self.ret.is_agg()),
                _ => (false, true),
            };
            if agg && (written || escapes) {
                self.copied.insert(var);
            }
            if !agg || written || escapes {
                let bytes = if agg { self.params[var as usize].bytes() } else { size };
                let e = self.frame.entry(var).or_insert((bytes, if agg { 1 << var } else { 0 }));
                if escapes {
                    e.1 |= LANES;
                }
            }
        }
    }

    /// Whether node `n` is an arm of a `?:`.
    fn arm(&self, n: usize) -> bool {
        let v = self.v;
        (self.node..n).rev().find(|&q| q + v.size(q) > n && v.children(q).any(|c| c == n)).is_some_and(|q| v.kind(q) == Kind::Cond && v.child(q, 0) != n)
    }

    /// Whether function `c` is written once for its calls in the kernels' Rust (`rs`'s `joins`): one the source
    /// declares a call, or one of more than `JOIN_NODES` nodes.
    fn joins(&self, c: u32) -> bool {
        let f = &self.p.funcs[c as usize];
        f.called || f.node.is_some_and(|b| self.v.size(b) > crate::vector::JOIN_NODES)
    }

    /// Whether function `c` (and every function it calls) reads no lane's id, no SIMD group's lanes, meets no barrier
    /// and makes no atomic read-modify-write: a lane's call of it at one value is that lane's answer and its effects
    /// (`rs`'s `lane_free`).
    fn lane_free(&self, c: u32, seen: &mut Vec<u32>) -> bool {
        if seen.contains(&c) {
            return true;
        }
        seen.push(c);
        let v = self.v;
        let Some(b) = self.p.funcs[c as usize].node else { return false };
        (b..b + v.size(b)).all(|i| match v.kind(i) {
            Kind::Builtin => !matches!(
                Builtin::of(v.w(i, 0)),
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
            Kind::Call => self.lane_free(v.w(i, 0), seen),
            _ => true,
        })
    }

    /// The frame's variable a write's address (`n`, through constant offsets) is in, if any.
    fn frame_var(&self, mut n: usize) -> Option<u32> {
        let v = self.v;
        while v.kind(n) == Kind::Bin && Op::of(v.w(n, 0)) == Op::Add && v.kind(v.child(n, 1)) == Kind::Const {
            n = v.child(n, 0);
        }
        (v.kind(n) == Kind::Local && self.frame.contains_key(&v.w(n, 3))).then(|| v.w(n, 3))
    }

    /// The frame's variable `var` written with a value of shape `s` under the lanes running here.
    fn assigned_frame(&mut self, var: u32, s: Set) {
        let under = self.mset(&self.cur());
        if let Some(e) = self.frame.get_mut(&var) {
            e.1 |= s | under;
        }
    }

    /// The frame's place `name` for a call, of `bytes`, holding a value of shape `s` (with the lanes running here):
    /// its address's Rust.
    fn temp(&mut self, name: String, bytes: u32, s: Set) -> String {
        let under = self.mset(&self.cur());
        let e = self.temps.entry(name.clone()).or_insert((bytes, 0));
        e.1 |= s | under;
        format!("x{name}")
    }

    fn summary(&self) -> Summary {
        Summary { ret: self.ret_set }
    }

    fn line(&mut self, s: impl AsRef<str>) {
        if !self.dry {
            let _ = writeln!(self.out, "{:w$}{}", "", s.as_ref(), w = 4 * self.ind);
        }
    }

    fn t(&mut self) -> String {
        self.tmp += 1;
        format!("t{}", self.tmp)
    }

    /// The lanes running here: the innermost condition, with the call's.
    fn cur(&self) -> String {
        self.stack.last().map_or("k".into(), |(m, _)| m.clone())
    }

    /// Whether the lanes running here are every lane (`full`).
    fn is_full(&self) -> bool {
        self.full.get(&self.cur()).copied().unwrap_or(false)
    }

    /// Variable `name` given `x` where the lanes running here run: `x` itself where they are every lane, else a
    /// select of the lanes.
    fn assign(&self, name: &str, x: &str) -> String {
        if self.is_full() { format!("{name} = {x}.at();") } else { format!("{name} = {name}.set({}, {x});", self.cur()) }
    }

    /// The lanes the code here runs for: the caller's (`k`), and the running condition's unless that is every lane.
    fn run(&self) -> String {
        if self.is_full() { "k".into() } else { format!("(k & {})", self.cur()) }
    }

    /// The function's Rust: its shapes found (each pass may widen a variable's; they only grow), then written.
    fn write(&mut self) -> Result<String, String> {
        self.check()?;
        let body = self.v.child(self.node, 0);
        for _ in 0..64 {
            let before = (self.vars.clone(), self.msets.clone(), self.ret_set, self.frame.clone(), self.temps.clone());
            self.dry = true;
            self.tmp = 0;
            self.stack = vec![("mf".into(), Scope::Function)];
            self.full = HashMap::from([("mf".to_string(), true)]);
            self.stmt(body, false)?;
            if (self.vars.clone(), self.msets.clone(), self.ret_set, self.frame.clone(), self.temps.clone()) == before {
                break;
            }
        }
        self.dry = false;
        self.tmp = 0;
        let f = &self.p.funcs[self.id as usize];
        let mut gens: Vec<String> = (0..self.params.len()).map(|i| format!("P{i}: Shape")).collect();
        let mut args = vec!["k: C<K, N>".to_string()];
        for (i, &m) in self.params.clone().iter().enumerate() {
            args.push(format!("a{i}: {}", param_ty(m, i)?));
        }
        // An aggregate's result: copied to the place its caller passes, last.
        if self.ret.is_agg() {
            gens.push("R: Shape".into());
            args.push("r: V<usize, R, N>".into());
        }
        let ret = if self.ret == M::VOID || self.ret.is_agg() { String::new() } else { format!(" -> {}", ty(self.ret, self.ret_set)?) };
        let _ = writeln!(self.out, "/// `{}` (FILES).", f.name);
        let _ = writeln!(self.out, "#[inline]");
        let generics = if gens.is_empty() { String::new() } else { format!("{}, ", gens.join(", ")) };
        let _ = writeln!(self.out, "pub unsafe fn NAME<K: Shape, {generics}const N: usize>({}){ret} {{", args.join(", "));
        self.ind = 1;
        self.line(format!("let mut mf: C<{}, N> = every::<N>().at();", shape(self.mset("mf"))));
        if self.ret != M::VOID && !self.ret.is_agg() {
            self.line(format!("let mut res: {} = {};", ty(self.ret, self.ret_set)?, zero(self.ret, self.ret_set)?));
        }
        // The frame: each variable's place (`[[u64; W]; N]`, one place used where what it holds is one value), an
        // aggregate parameter the function writes copied there, one it only reads read where its caller's copy is.
        let places: Vec<(String, u32, Set)> = self.frame.iter().map(|(&n, &(b, s))| (n.to_string(), b, s)).chain(self.temps.iter().map(|(n, &(b, s))| (n.clone(), b, s))).collect();
        for (n, bytes, s) in places {
            let w = bytes.div_ceil(8).max(1);
            self.line(format!("let mut fr{n} = [[0u64; {w}]; N];"));
            self.line(format!("let x{n}: V<usize, {sh}, N> = faddr::<{sh}, N>(fr{n}.as_mut_ptr() as usize, {});", 8 * w, sh = shape(s)));
        }
        for i in 0..self.params.len() as u32 {
            if self.copied.contains(&i) {
                self.line(format!("copy::<{}, _, _, _, N>(k, x{i}, a{i});", self.params[i as usize].bytes()));
            } else if self.agg_param(i) {
                self.line(format!("let x{i} = a{i};"));
            }
        }
        for (&n, &(m, s)) in &self.vars.clone() {
            if (n as usize) < self.params.len() && !self.reassigned.contains(&n) {
                // A parameter never assigned: as passed, its shape its own (a shape of known lanes kept).
                self.line(format!("let v{n} = a{n};"));
            } else if (n as usize) < self.params.len() {
                self.line(format!("let mut v{n}: {} = a{n}.at();", ty(m, s)?));
            } else {
                self.line(format!("let mut v{n}: {} = {};", ty(m, s)?, zero(m, s)?));
            }
        }
        self.stack = vec![("mf".into(), Scope::Function)];
        self.full = HashMap::from([("mf".to_string(), true)]);
        self.stmt(body, false)?;
        if self.ret != M::VOID && !self.ret.is_agg() {
            self.line("res");
        }
        self.ind = 0;
        self.line("}");
        Ok(std::mem::take(&mut self.out))
    }

    /// What this writer refuses, found before writing anything.
    fn check(&self) -> Result<(), String> {
        let (v, n) = (self.v, self.node);
        if self.ret != M::VOID && !self.ret.is_agg() {
            el(self.ret)?;
        }
        for &m in self.params.iter().filter(|m| !m.is_agg()) {
            el(m)?;
        }
        for i in n + 1..n + v.size(n) {
            match v.kind(i) {
                Kind::Shared => return Err("threadgroup memory".into()),
                Kind::Switch | Kind::Case => return Err("a switch".into()),
                Kind::Inline | Kind::Code | Kind::Body => return Err("a vector tape's node".into()),
                Kind::Call => {
                    let c = v.w(i, 0);
                    if !self.callees.contains_key(&c) {
                        return Err(format!("a call of `{}`, not written generic", self.p.funcs[c as usize].name));
                    }
                }
                Kind::Builtin => {
                    let b = Builtin::of(v.w(i, 0));
                    if matches!(b, Builtin::LocalId | Builtin::LocalSize | Builtin::GlobalId | Builtin::GlobalSize | Builtin::GroupId | Builtin::NumGroups | Builtin::SubGroupLocalId) {
                        return Err("a thread's id or the grid's size".into());
                    }
                    if matches!(b, Builtin::Barrier | Builtin::Yield | Builtin::SubGroupBarrier) {
                        return Err("a barrier".into());
                    }
                    if matches!(b, Builtin::Fma | Builtin::Sqrt | Builtin::AtomicInc | Builtin::AtomicDec | Builtin::LocalAtomicAdd | Builtin::LocalAtomicSub | Builtin::LocalAtomicInc | Builtin::LocalAtomicDec | Builtin::SubGroupShuffleUp | Builtin::SubGroupShuffleDown | Builtin::ClockNs | Builtin::Prefetch | Builtin::LanesAllEqual | Builtin::LanesFirst | Builtin::MatrixGemmTile | Builtin::MatrixSgMma) {
                        return Err(format!("{b:?}"));
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Condition `m`'s shape (none yet: one value).
    fn mset(&self, m: &str) -> Set {
        self.msets.get(m).copied().unwrap_or(0)
    }

    /// Condition `m`'s shape, with `s`'s.
    fn widen(&mut self, m: &str, s: Set) {
        *self.msets.entry(m.to_string()).or_insert(0) |= s;
    }

    /// Variable `var` assigned a value of shape `s`, under the lanes running here.
    fn assigned(&mut self, var: u32, m: M, s: Set) {
        if (var as usize) < self.params.len() {
            self.reassigned.insert(var);
        }
        let under = self.mset(&self.cur());
        let e = self.vars.entry(var).or_insert((m, 0));
        e.1 |= s | under;
    }

    /// Whether a statement within `n` leaves it (a `return`, `break` or `continue`).
    fn leaves(&self, n: usize) -> bool {
        (n..n + self.v.size(n)).any(|i| matches!(self.v.kind(i), Kind::Return | Kind::Break | Kind::Continue))
    }

    fn stmt(&mut self, n: usize, _in_loop: bool) -> Result<(), String> {
        let v = self.v;
        match v.kind(n) {
            Kind::Block => {
                let kids: Vec<usize> = v.children(n).collect();
                let mut opened = 0;
                for (j, &c) in kids.iter().enumerate() {
                    self.stmt(c, _in_loop)?;
                    // Past a statement that may leave: the rest only where a lane still runs.
                    if self.leaves(c) && j + 1 < kids.len() && !matches!(v.kind(c), Kind::Return | Kind::Break | Kind::Continue) {
                        let r = self.cur();
                        self.line(format!("if {r}.any() {{"));
                        self.ind += 1;
                        opened += 1;
                        // A condition of one value that holds here holds in every lane.
                        if self.mset(&r) == 0 {
                            self.full.insert(r, true);
                        }
                    }
                }
                for _ in 0..opened {
                    self.ind -= 1;
                    self.line("}");
                }
                if opened > 0 {
                    // Past the guard, nothing known.
                    self.full.insert(self.cur(), false);
                }
            }
            Kind::Expr => {
                let e = self.expr(v.child(n, 0), &self.run())?;
                self.discard(&e.code);
            }
            Kind::Empty => {}
            Kind::If => {
                let c = self.cond(v.child(n, 0))?;
                let cn = self.t();
                self.line(format!("let {cn} = {};", c.code));
                let cur = self.cur();
                for (j, neg) in [(1usize, ""), (2, "!")] {
                    if j >= v.children(n).count() {
                        break;
                    }
                    let mt = self.t();
                    self.widen(&format!("m{mt}"), self.mset(&cur) | c.set);
                    let s = shape(self.mset(&format!("m{mt}")));
                    self.line(format!("{{ let mut m{mt}: C<{s}, N> = ({cur} & {neg}{cn}).at();"));
                    self.ind += 1;
                    // A branch is taken where its condition holds, whatever lanes run: what it does to memory is
                    // the running lanes' (`k`), so it does nothing where none run; and a test of one value is a
                    // `bool`'s, which the compiler follows (a loop's test keeps `k`: its rounds end by what it reads).
                    self.line(format!("if m{mt}.any() {{"));
                    self.ind += 1;
                    // Every lane where it is one value (held, under its `any`), or its enclosing condition's every
                    // lane on a test of one value.
                    let full = self.mset(&format!("m{mt}")) == 0 || (self.is_full() && c.set == 0);
                    self.full.insert(format!("m{mt}"), full);
                    self.stack.push((format!("m{mt}"), Scope::Branch));
                    self.stmt(v.child(n, j), _in_loop)?;
                    self.stack.pop();
                    self.ind -= 1;
                    self.line("}");
                    self.ind -= 1;
                    self.line("}");
                }
            }
            Kind::While | Kind::For | Kind::Do => {
                let kind = v.kind(n);
                let (cond, body, step) = match kind {
                    Kind::Do => (v.child(n, 1), v.child(n, 0), None),
                    Kind::For => (v.child(n, 0), v.child(n, 1), Some(v.child(n, 2))),
                    _ => (v.child(n, 0), v.child(n, 1), None),
                };
                let cur = self.cur();
                let ml = format!("m{}", self.t());
                self.widen(&ml, self.mset(&cur));
                self.line(format!("{{ let mut {ml}: C<{}, N> = {cur}.at();", shape(self.mset(&ml))));
                self.ind += 1;
                self.line("loop {");
                self.ind += 1;
                self.full.insert(ml.clone(), false);
                self.stack.push((ml.clone(), Scope::Loop));
                let first = format!("f{}", self.t());
                if kind == Kind::Do {
                    self.line(format!("let mut {first} = true;"));
                }
                let test = |me: &mut Self| -> Result<(), String> {
                    let c = me.cond(cond)?;
                    me.widen(&ml, c.set);
                    me.line(format!("{ml} = ({ml} & {}).at();", c.code));
                    me.line(format!("if !(k & {ml}).any() {{ break; }}"));
                    Ok(())
                };
                if kind == Kind::Do {
                    self.line(format!("if !{first} {{"));
                    self.ind += 1;
                    test(self)?;
                    self.ind -= 1;
                    self.line("}");
                    self.line(format!("{first} = false;"));
                } else {
                    test(self)?;
                }
                let mi = format!("m{}", self.t());
                self.widen(&mi, self.mset(&ml));
                self.line(format!("{{ let mut {mi}: C<{}, N> = {ml}.at();", shape(self.mset(&mi))));
                self.ind += 1;
                // A round's lanes of one value are every lane: it runs where `(k & ml).any()`.
                let full = self.mset(&mi) == 0;
                self.full.insert(mi.clone(), full);
                self.stack.push((mi.clone(), Scope::Round));
                self.stmt(body, true)?;
                self.stack.pop();
                self.ind -= 1;
                self.line("}");
                if let Some(st) = step {
                    self.stmt_or_expr(st)?;
                }
                self.stack.pop();
                self.ind -= 1;
                self.line("}");
                self.ind -= 1;
                self.line("}");
            }
            Kind::Break | Kind::Continue | Kind::Return => {
                let target = match v.kind(n) {
                    Kind::Break => Scope::Loop,
                    Kind::Continue => Scope::Round,
                    _ => Scope::Function,
                };
                if v.kind(n) == Kind::Return && v.w(n, 0) == 1 {
                    let e = self.expr(v.child(n, 0), &self.run())?;
                    let under = self.mset(&self.cur());
                    self.ret_set |= e.set | under;
                    let cur = self.cur();
                    if self.ret.is_agg() {
                        // An aggregate's: its bytes to the caller's place.
                        let run = self.run();
                        self.line(format!("copy::<{}, _, _, _, N>({run}, r, {});", self.ret.bytes(), e.code));
                    } else {
                        let _ = &cur;
                        let l = self.assign("res", &e.code);
                        self.line(l);
                    }
                }
                let b = self.t();
                let cur = self.cur();
                self.line(format!("let {b} = {cur};"));
                // The lanes leave every condition up to the one they go to (a `break` its loop's too).
                let upto = self.stack.iter().rposition(|(_, s)| *s == target).ok_or("a break or continue out of no loop")?;
                let names: Vec<String> = self.stack[upto..].iter().map(|(m, _)| m.clone()).collect();
                let leaving = self.mset(&cur);
                for m in names {
                    // A condition lanes leave no longer holds every lane.
                    self.full.insert(m.clone(), false);
                    // A condition lanes of another shape leave is of theirs too.
                    self.widen(&m, leaving);
                    self.line(format!("{m} = ({m} & !{b}).at();"));
                }
            }
            _ => {
                self.stmt_or_expr(n)?;
            }
        }
        Ok(())
    }

    fn stmt_or_expr(&mut self, n: usize) -> Result<(), String> {
        if matches!(self.v.kind(n), Kind::Block | Kind::Expr | Kind::If | Kind::While | Kind::For | Kind::Do | Kind::Return | Kind::Break | Kind::Continue | Kind::Empty) {
            return self.stmt(n, false);
        }
        let e = self.expr(n, &self.run())?;
        self.discard(&e.code);
        Ok(())
    }

    /// A value no one reads, where computing it may do something (a name alone does nothing).
    fn discard(&mut self, code: &str) {
        if !code.is_empty() && !code.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            self.line(format!("let _ = {code};"));
        }
    }

    /// Expression `n` as a condition.
    fn cond(&mut self, n: usize) -> Result<Ex, String> {
        let e = self.expr(n, &self.run())?;
        Ok(if e.m == M::B { e } else { Ex { code: format!("{}.nz()", e.code), set: e.set, m: M::B } })
    }

    /// Expression `n` evaluated where lanes `run` run (its loads', stores' and calls' lanes); its statements (a
    /// variable's assignment) written before it.
    fn expr(&mut self, n: usize, run: &str) -> Result<Ex, String> {
        let v = self.v;
        let kids: Vec<usize> = v.children(n).collect();
        Ok(match v.kind(n) {
            Kind::Const => {
                let m = M(v.w(n, 0));
                let x = v.w(n, 1) as u64 | (v.w(n, 2) as u64) << 32;
                match el(m)? {
                    None => Ex { code: format!("C::<U, N>({})", x != 0), set: 0, m },
                    Some(t) => Ex { code: format!("c::<{t}, N>({})", lit(t, x)), set: 0, m },
                }
            }
            Kind::Local => {
                // A variable's address: its place in the frame, or where its caller's copy is (an aggregate parameter
                // the function only reads), at byte `inner`.
                let (inner, var) = (v.w(n, 2), v.w(n, 3));
                let set = match self.frame.get(&var) {
                    Some(&(_, s)) => s,
                    None if self.agg_param(var) => 1 << var,
                    None => return Err("a variable by address".into()),
                };
                let code = if inner == 0 { format!("x{var}") } else { format!("(x{var} + u::<usize, N>({inner}))") };
                Ex { code, set, m: M::PTR }
            }
            Kind::Global => {
                let at = v.w(n, 0);
                self.globals.insert(at);
                Ex { code: format!("u::<usize, N>(G{at}.0.as_ptr() as usize)"), set: 0, m: M::PTR }
            }
            Kind::Copy => {
                // A structure's assignment: its bytes, each running lane's; the value its destination's address.
                let bytes = v.w(n, 0);
                let to = self.expr(kids[0], run)?;
                let from = self.expr(kids[1], run)?;
                if let Some(var) = self.frame_var(kids[0]) {
                    self.assigned_frame(var, from.set);
                }
                let t = self.t();
                self.line(format!("let {t} = {};", to.code));
                self.line(format!("copy::<{bytes}, _, _, _, N>({run}, {t}, {});", from.code));
                Ex { code: t, set: to.set, m: M::PTR }
            }
            Kind::Zero => {
                let bytes = v.w(n, 1);
                let to = self.expr(kids[0], run)?;
                if let Some(var) = self.frame_var(kids[0]) {
                    self.assigned_frame(var, 0);
                }
                self.line(format!("zero::<{bytes}, _, _, N>({run}, {});", to.code));
                Ex { code: String::new(), set: 0, m: M::VOID }
            }
            Kind::Load => {
                let m = M(v.w(n, 0));
                let a = kids[0];
                if v.kind(a) == Kind::Local && self.plain(v.w(a, 3)) {
                    let var = v.w(a, 3);
                    let s = self.vars.get(&var).map_or(0, |x| x.1);
                    self.vars.entry(var).or_insert((m, 0));
                    return Ok(Ex { code: format!("v{var}"), set: s, m });
                }
                // A scalar of constant memory, which nothing writes: its value (as the kernels' Rust reads it).
                if v.kind(a) == Kind::Global
                    && !m.float()
                    && m != M::PTR
                    && let Some(t) = el(m)?
                    && let Some(b) = self.p.data().get(v.w(a, 0) as usize..).and_then(|d| d.get(..m.bytes() as usize))
                {
                    let x = b.iter().rev().fold(0u64, |x, &y| x << 8 | u64::from(y));
                    return Ok(Ex { code: format!("c::<{t}, N>({})", lit(t, x)), set: 0, m });
                }
                let at = self.expr(a, run)?;
                match el(m)? {
                    Some(t) => Ex { code: format!("load::<{t}, _, _, N>({run}, {})", at.code), set: at.set, m },
                    None => Ex { code: format!("load::<u8, _, _, N>({run}, {}).nz()", at.code), set: at.set, m },
                }
            }
            Kind::Store => {
                let m = M(v.w(n, 0));
                let (a, x) = (kids[0], kids[1]);
                let val = self.expr(x, run)?;
                let val = self.as_m(val, m)?;
                if v.kind(a) == Kind::Local && self.plain(v.w(a, 3)) {
                    let var = v.w(a, 3);
                    self.assigned(var, m, val.set);
                    let cur = self.cur();
                    let t = self.t();
                    self.line(format!("let {t} = {};", val.code));
                    let _ = &cur;
                    let l = self.assign(&format!("v{var}"), &t);
                    self.line(l);
                    let s = self.vars[&var].1;
                    return Ok(Ex { code: t, set: s | val.set, m });
                }
                if let Some(var) = self.frame_var(a) {
                    self.assigned_frame(var, val.set);
                }
                let at = self.expr(a, run)?;
                let t = self.t();
                self.line(format!("let {t} = {};", val.code));
                let x = if m == M::B { format!("{t}.int::<u8>()") } else { t.clone() };
                self.line(format!("store({run}, {}, {x});", at.code));
                Ex { code: t, set: val.set, m }
            }
            Kind::Update => {
                // `a op= b` (or `++`, `--`: `Op::None`, `+= 1`): the new value, or the old (`post`).
                let (op, lm, om, post) = (Op::of(v.w(n, 0)), M(v.w(n, 1)), M(v.w(n, 2)), v.w(n, 3) != 0);
                let a = kids[0];
                if !(v.kind(a) == Kind::Local && self.plain(v.w(a, 3))) {
                    // Through memory: its element read, the operation, written back, by the running lanes.
                    let at = self.expr(a, run)?;
                    let b = self.expr(kids[1], run)?;
                    let b = self.as_m(b, om)?;
                    let (lt, ot) = (el(lm)?.ok_or("a condition's update")?, el(om)?.ok_or("a condition's update")?);
                    let o = match op {
                        Op::None => "+",
                        op => binop(op).ok_or("an update's operator")?,
                    };
                    if let Some(var) = self.frame_var(a) {
                        self.assigned_frame(var, at.set | b.set);
                    }
                    let (an, old, new) = (self.t(), self.t(), self.t());
                    self.line(format!("let {an} = {};", at.code));
                    self.line(format!("let {old} = load::<{lt}, _, _, N>({run}, {an});"));
                    let value = if lt == ot { format!("({old} {o} {})", b.code) } else { format!("({old}.cast::<{ot}>() {o} {}).cast::<{lt}>()", b.code) };
                    self.line(format!("let {new} = {value};"));
                    self.line(format!("store({run}, {an}, {new});"));
                    return Ok(Ex { code: if post { old } else { new }, set: at.set | b.set, m: lm });
                }
                let var = v.w(a, 3);
                let old = self.vars.get(&var).map_or(0, |x| x.1);
                let b = self.expr(kids[1], run)?;
                let b = self.as_m(b, om)?;
                let (lt, ot) = (el(lm)?.ok_or("a condition's update")?, el(om)?.ok_or("a condition's update")?);
                let o = match op {
                    Op::None => "+",
                    op => binop(op).ok_or("an update's operator")?,
                };
                // In the operation's type, then back to the variable's (C's `x op= y`).
                let new = if lt == ot { format!("(v{var} {o} {})", b.code) } else { format!("(v{var}.cast::<{ot}>() {o} {}).cast::<{lt}>()", b.code) };
                self.assigned(var, lm, b.set | old);
                let (o, cur) = (self.t(), self.cur());
                self.line(format!("let {o} = v{var};"));
                let _ = &cur;
                let l = self.assign(&format!("v{var}"), &new);
                self.line(l);
                let s = self.vars[&var].1;
                Ex { code: if post { o } else { format!("v{var}") }, set: s, m: lm }
            }
            Kind::Bin => {
                let (op, m) = (Op::of(v.w(n, 0)), M(v.w(n, 1)));
                let a = self.expr(kids[0], run)?;
                let b = self.expr(kids[1], run)?;
                let set = a.set | b.set;
                if m == M::B {
                    // Of conditions: `==`, `!=`, `&`, `|`, `^`.
                    let f = match op {
                        Op::Eq => format!("!({} ^ {})", a.code, b.code),
                        Op::Ne | Op::Xor => format!("({} ^ {})", a.code, b.code),
                        Op::And => format!("({} & {})", a.code, b.code),
                        Op::Or => format!("({} | {})", a.code, b.code),
                        _ => return Err(format!("{op:?} of conditions")),
                    };
                    return Ok(Ex { code: f, set, m: M::B });
                }
                let (a, b) = (self.as_m(a, m)?, self.as_m(b, m)?);
                if op.compares() {
                    let f = match op {
                        Op::Eq => "eq",
                        Op::Ne => "ne",
                        Op::Lt => "lt",
                        Op::Le => "le",
                        Op::Gt => "gt",
                        _ => "ge",
                    };
                    Ex { code: format!("{}.{f}({})", a.code, b.code), set, m: M::B }
                } else {
                    let o = binop(op).ok_or_else(|| format!("{op:?}"))?;
                    Ex { code: format!("({} {o} {})", a.code, b.code), set, m }
                }
            }
            Kind::Un => {
                let (op, m) = (Op::of(v.w(n, 0)), M(v.w(n, 1)));
                let a = self.expr(kids[0], run)?;
                match op {
                    Op::LNot => {
                        let c = if a.m == M::B { a.code } else { format!("{}.nz()", a.code) };
                        Ex { code: format!("(!{c})"), set: a.set, m: M::B }
                    }
                    Op::Neg => {
                        let a = self.as_m(a, m)?;
                        Ex { code: format!("(-{})", a.code), set: a.set, m }
                    }
                    Op::Not if m == M::B => Ex { code: format!("(!{})", a.code), set: a.set, m },
                    Op::Not => {
                        let a = self.as_m(a, m)?;
                        Ex { code: format!("(!{})", a.code), set: a.set, m }
                    }
                    op => return Err(format!("unary {op:?}")),
                }
            }
            Kind::Cast => {
                let to = M(v.w(n, 1));
                let a = self.expr(kids[0], run)?;
                self.as_m(a, to)?
            }
            Kind::Cond => {
                let m = M(v.w(n, 0));
                let c = self.expr(kids[0], run)?;
                let c = if c.m == M::B { c } else { Ex { code: format!("{}.nz()", c.code), set: c.set, m: M::B } };
                let cn = self.t();
                self.line(format!("let {cn} = {};", c.code));
                let a = self.expr(kids[1], &format!("({run} & {cn})"))?;
                let b = self.expr(kids[2], &format!("({run} & !{cn})"))?;
                let (a, b) = (self.as_m(a, m)?, self.as_m(b, m)?);
                let f = if m == M::B { "select_c" } else { "select" };
                Ex { code: format!("{f}({cn}, {}, {})", a.code, b.code), set: c.set | a.set | b.set, m }
            }
            Kind::Logic => {
                let and = v.w(n, 0) == 1;
                let a = self.expr(kids[0], run)?;
                let a = if a.m == M::B { a } else { Ex { code: format!("{}.nz()", a.code), set: a.set, m: M::B } };
                let an = self.t();
                self.line(format!("let {an} = {};", a.code));
                let r2 = if and { format!("({run} & {an})") } else { format!("({run} & !{an})") };
                let b = self.expr(kids[1], &r2)?;
                let b = if b.m == M::B { b } else { Ex { code: format!("{}.nz()", b.code), set: b.set, m: M::B } };
                let o = if and { "&" } else { "|" };
                Ex { code: format!("({an} {o} {})", b.code), set: a.set | b.set, m: M::B }
            }
            Kind::Comma => {
                let a = self.expr(kids[0], run)?;
                self.discard(&a.code);
                self.expr(kids[1], run)?
            }
            Kind::Call => {
                let (c, m) = (v.w(n, 0), M(v.w(n, 1)));
                let np = self.p.funcs[c as usize].params.len();
                let callee = self.p.funcs[c as usize].node.unwrap();
                let mut args = vec![run.to_string()];
                let mut sets = Vec::new();
                for (j, &kid) in kids.iter().take(np).enumerate() {
                    let pm = M(v.w(callee, 6 + 2 * j));
                    let a = self.expr(kid, run)?;
                    if pm.is_agg() {
                        // An aggregate's: a copy of its bytes in the frame, the callee's own, its address passed.
                        let at = self.temp(format!("c{n}_{j}"), pm.bytes(), a.set);
                        self.line(format!("copy::<{}, _, _, _, N>({run}, {at}, {});", pm.bytes(), a.code));
                        sets.push(self.temps[&format!("c{n}_{j}")].1);
                        args.push(at);
                        continue;
                    }
                    let a = self.as_m(a, pm)?;
                    sets.push(a.set);
                    args.push(a.code);
                }
                let sum = self.sums[&c];
                let mut set = sum.ret & LANES;
                for (j, s) in sets.iter().enumerate() {
                    if sum.ret >> j & 1 != 0 {
                        set |= s;
                    }
                }
                if m.is_agg() {
                    // An aggregate's result: copied to a place of the frame, passed last; the value its address.
                    let at = self.temp(format!("c{n}"), m.bytes(), set);
                    args.push(at.clone());
                    let call = self.callees[&c].call(&args, "N");
                    self.line(format!("{call};"));
                    let set = self.temps[&format!("c{n}")].1;
                    return Ok(Ex { code: at, set, m: M::PTR });
                }
                let call = self.callees[&c].call(&args, "N");
                // A rare call (as the kernels' Rust makes it, `FEW`): of a `?:`'s arm, or of a function written as a
                // call under a branch or loop of this function's (where its lanes may part, `rs`'s `divergent`); where
                // at most 2 of the lanes run and they are each lane's, each one's call of one value in turn; where none
                // runs, none.
                let el_ret = if m == M::VOID { Some("") } else if m == M::B { None } else { el(m)? };
                if let Some(t) = el_ret
                    && (self.arm(n) || (self.joins(c) && self.stack.len() > 1))
                    && !sets.is_empty()
                    && (0..np).all(|j| !M(v.w(callee, 6 + 2 * j)).is_agg())
                    && self.lane_free(c, &mut Vec::new())
                {
                    let mut one = vec!["every::<N>()".to_string()];
                    one.extend(args[1..].iter().map(|a| format!("({a}).lane(j)")));
                    let one = self.callees[&c].call(&one, "N");
                    let (b, left) = (self.t(), self.t());
                    let r = self.t();
                    let ty_r = if m == M::VOID { String::new() } else { ty(m, set)? };
                    if m != M::VOID {
                        self.line(format!("let {r}: {ty_r};"));
                    }
                    // No lane: no call, and none of `few`'s count (the common case of a rare call, as `rs`'s).
                    self.line(format!("if !({run}).any() {{"));
                    if m != M::VOID {
                        self.line(format!("    {r} = V::<{t}, U, N>(Default::default()).at();"));
                    }
                    self.line(format!("}} else if let Some({b}) = few({run}, 2) {{"));
                    self.ind += 1;
                    if m != M::VOID {
                        self.line(format!("let (mut rr, mut first) = ([<{t} as Default>::default(); N], true);"));
                    }
                    self.line(format!("let mut {left} = {b};"));
                    self.line(format!("while {left} != 0 {{"));
                    self.ind += 1;
                    self.line(format!("let j = {left}.trailing_zeros() as usize;"));
                    self.line(format!("{left} &= {left} - 1;"));
                    if m == M::VOID {
                        self.line(format!("{one};"));
                    } else {
                        self.line(format!("put(&mut rr, &mut first, j, ({one}).lanes()[0]);"));
                    }
                    self.ind -= 1;
                    self.line("}");
                    if m != M::VOID {
                        self.line(format!("{r} = V::<{t}, L, N>(rr).at();"));
                    }
                    self.ind -= 1;
                    self.line("} else {");
                    self.ind += 1;
                    if m == M::VOID {
                        self.line(format!("{call};"));
                    } else {
                        self.line(format!("{r} = ({call}).at();"));
                    }
                    self.ind -= 1;
                    self.line("}");
                    return Ok(if m == M::VOID { Ex { code: String::new(), set: 0, m } } else { Ex { code: r, set, m } });
                }
                if m == M::VOID {
                    self.line(format!("{call};"));
                    Ex { code: String::new(), set: 0, m }
                } else {
                    let t = self.t();
                    self.line(format!("let {t} = {call};"));
                    Ex { code: t, set, m }
                }
            }
            Kind::Builtin => self.builtin(n, &kids, run)?,
            k => return Err(format!("{k:?} as an expression")),
        })
    }

    /// `e` as machine type `to`: C's conversion (a condition's 1 or 0, an integer's truth).
    fn as_m(&mut self, e: Ex, to: M) -> Result<Ex, String> {
        if e.m == to {
            // A conversion to its own type, marked: where an overload of another type converts there, the generic
            // function does (`library`); where none does, the mark goes.
            return Ok(match el(to)? {
                Some(t) if !e.code.ends_with(&format!("::<{t}>()")) => Ex { code: format!("{}.same::<{t}>()", e.code), ..e },
                _ => e,
            });
        }
        Ok(match (el(e.m)?, el(to)?) {
            (None, Some(t)) => Ex { code: format!("{}.int::<{t}>()", e.code), set: e.set, m: to },
            (Some(_), None) => Ex { code: format!("{}.nz()", e.code), set: e.set, m: to },
            (Some(_), Some(t)) => Ex { code: format!("{}.cast::<{t}>()", e.code), set: e.set, m: to },
            (None, None) => e,
        })
    }

    fn builtin(&mut self, n: usize, kids: &[usize], run: &str) -> Result<Ex, String> {
        let v = self.v;
        let b = Builtin::of(v.w(n, 0));
        let m = M(v.w(n, 1));
        let na = v.w(n, 2) as usize;
        let mut a = Vec::new();
        for (j, &kid) in kids.iter().take(na).enumerate() {
            let am = M(v.w(n, 4 + j));
            let e = self.expr(kid, run)?;
            a.push(if am.0 != 0 { self.as_m(e, am)? } else { e });
        }
        let set = a.iter().fold(0, |s, e| s | e.set);
        let rmw = |r: &str| format!("Rmw::{r}");
        let t = self.t();
        let ex = |code: String, set: Set, m: M| Ex { code, set, m };
        Ok(match b {
            Builtin::Likely | Builtin::Unlikely => a.into_iter().next().ok_or("a hint of nothing")?,
            Builtin::MemFence => ex(String::new(), 0, M::VOID),
            Builtin::Popcount => {
                let x = &a[0];
                ex(format!("{}.count_ones()", x.code), x.set, x.m)
            }
            Builtin::Clz => {
                let x = &a[0];
                ex(format!("{}.leading_zeros()", x.code), x.set, x.m)
            }
            Builtin::MulHi => ex(format!("{}.mul_hi({})", a[0].code, a[1].code), set, a[0].m),
            Builtin::Min => ex(format!("{}.min({})", a[0].code, a[1].code), set, a[0].m),
            Builtin::Max => ex(format!("{}.max({})", a[0].code, a[1].code), set, a[0].m),
            Builtin::As => {
                let to = el(m)?.ok_or("a condition's bits")?;
                ex(format!("{}.bits::<{to}>()", a[0].code), a[0].set, m)
            }
            Builtin::AtomicLoad => {
                let tt = el(m)?.ok_or("an atomic condition")?;
                self.line(format!("let {t} = atomic::<{tt}, _, _, _, _, N>({run}, {}, {}, u(0), u(0));", rmw("Load"), a[0].code));
                ex(t, LANES, m)
            }
            Builtin::AtomicStore => {
                self.line(format!("let _ = atomic({run}, {}, {}, {}, {});", rmw("Store"), a[0].code, a[1].code, a[1].code));
                ex(String::new(), 0, M::VOID)
            }
            Builtin::AtomicAdd | Builtin::AtomicSub | Builtin::AtomicAnd | Builtin::AtomicOr | Builtin::AtomicXor | Builtin::AtomicXchg | Builtin::AtomicMin | Builtin::AtomicMax => {
                let r = format!("{b:?}").trim_start_matches("Atomic").to_string();
                self.line(format!("let {t} = atomic({run}, {}, {}, {}, {});", rmw(&r), a[0].code, a[1].code, a[1].code));
                ex(t, LANES, a[1].m)
            }
            Builtin::AtomicCmpxchg => {
                self.line(format!("let {t} = atomic({run}, {}, {}, {}, {});", rmw("Cas"), a[0].code, a[1].code, a[2].code));
                ex(t, LANES, a[1].m)
            }
            Builtin::SubGroupBallot => {
                let c = if a[0].m == M::B { a[0].code.clone() } else { format!("{}.nz()", a[0].code) };
                let tt = el(m)?.ok_or("a ballot's condition")?;
                ex(format!("ballot({run}, {c}).cast::<{tt}>()"), 0, m)
            }
            Builtin::SubGroupShuffle => ex(format!("shuffle({}, {}.cast::<u32>())", a[0].code, a[1].code), LANES, a[0].m),
            Builtin::SubGroupShuffleXor => {
                // Lane `i` takes lane `i ^ x`'s: a shuffle from each lane's id, which this writer has not.
                return Err("a shuffle by xor".into());
            }
            Builtin::SubGroupReduceAdd | Builtin::SubGroupReduceMin | Builtin::SubGroupReduceMax => {
                let r = match b {
                    Builtin::SubGroupReduceAdd => "Add",
                    Builtin::SubGroupReduceMin => "Min",
                    _ => "Max",
                };
                ex(format!("reduce({run}, {}, {})", rmw(r), a[0].code), 0, a[0].m)
            }
            b => return Err(format!("{b:?}")),
        })
    }
}

/// The bytes of program `p`'s constant memory at `off`: its variable of static storage there, or its string (to its
/// end, the 0 with it).
fn global_bytes(p: &Program, off: u32) -> Vec<u8> {
    let data = p.data();
    if let Some((ty, _)) = p.globals.values().find(|(_, at)| *at == off) {
        let (size, _) = ty.layout(&p.structs);
        return data[off as usize..][..size as usize].to_vec();
    }
    let s = &data[off as usize..];
    s[..s.iter().position(|&b| b == 0).map_or(s.len(), |e| e + 1)].to_vec()
}

/// A binary operator's Rust.
fn binop(op: Op) -> Option<&'static str> {
    Some(match op {
        Op::Add => "+",
        Op::Sub => "-",
        Op::Mul => "*",
        Op::Div => "/",
        Op::Rem => "%",
        Op::Shl => "<<",
        Op::Shr => ">>",
        Op::And => "&",
        Op::Or => "|",
        Op::Xor => "^",
        _ => return None,
    })
}

/// A constant as element `t` (its bits `x`): its value as C reads it, the same text at every type it is.
fn lit(t: &str, x: u64) -> String {
    let v: i128 = match t {
        "i8" => x as u8 as i8 as i128,
        "i16" => x as u16 as i16 as i128,
        "i32" => x as u32 as i32 as i128,
        "i64" => x as i64 as i128,
        "u8" => x as u8 as i128,
        "u16" => x as u16 as i128,
        "u32" => x as u32 as i128,
        _ => x as i128,
    };
    v.to_string()
}

/// A variable's first value: zero, at its shape.
fn zero(m: M, s: Set) -> Result<String, String> {
    Ok(match el(m)? {
        Some(t) => format!("V(<{} as Shape>::one::<{t}, N>(Default::default()))", shape(s)),
        None => format!("C(<{} as Shape>::cone::<N>(false))", shape(s)),
    })
}

// ---- The libraries a kernel's Rust calls. ----

/// The headers a kernel includes with its own defines (templates, a set of reads apart, the views' walks over them,
/// tier 2's phases over a grammar's printed tier), which no one source holds.
const NOT_IN_SOURCE: &[&str] = &[
    "brackets.h", "lex_run.h", "long.h", "pp.h", "tape_z.h", "tape_f16z.h", "view.h", "view_walks.h", "part1.h", "part1_run.h", "part2.h",
    "part2_run.h", "part2_walk.h", "part2_struct.h", "part2_chunk.h", "finish_run.h", "writer_mid.h",
];

/// Every library header's functions in one source (`rerail_ukl::LIBRARY`'s headers): the UglyKL library's (`ukl/`)
/// and the engine's reads (`ukl/reads`, the tape's view, its writers' and lexers' headers), but for the templates a
/// kernel includes with its own defines (`ukl/body/`, the lexer's runs, the long pass, the preprocessor's), and the
/// 16z reads and the views' reads on them (a source has one set of tape reads: format 16's), with the CPU's tape
/// format (16) as the label passes' Rust has it.
pub fn source() -> crate::Source {
    let mut text = format!(
        "#define UKL_CONSTANT_0 16\n#define clif_view(v,a) ((tape_format!=0u&&(a)=={}u)?tape_format:(v)[(a)/4u])\n#include <ukl/tape_view.h>\n",
        std::mem::offset_of!(rerail_reads::view::TapeView, format)
    );
    let mut hs: Vec<&str> = rerail_ukl::LIBRARY
        .iter()
        .map(|(p, _)| *p)
        .filter(|p| p.ends_with(".h"))
        .filter(|p| p.strip_prefix("ukl/").is_some_and(|r| !r.contains('/') || r.strip_prefix("reads/").is_some_and(|r| !r.contains('/'))))
        .filter(|p| !NOT_IN_SOURCE.iter().any(|n| p.ends_with(&format!("/{n}"))))
        .collect();
    // The library's own headers, then the reads', each in name order.
    hs.sort_by_key(|p| (p.matches('/').count(), *p));
    for h in hs {
        text += &format!("#include <{h}>\n");
    }
    crate::source("/<kernels>/library.uglykl", &text, &[]).unwrap_or_else(|e| panic!("the libraries' source: {}", e.0))
}

/// A library function as a kernel's Rust calls it: the Rust module it is in, its name and types, and its result's
/// shape (`Summary::ret`) over its parameters'.
#[derive(Clone, Debug)]
pub struct Entry {
    pub module: &'static str,
    pub callee: Callee,
    pub ret: Set,
}

/// The libraries, written once a process: the UglyKL library's (rerail-ukl-lanes' `lib_ukl`) and the engine's reads'
/// (rerail-reads' `lanes`), and each written function by its body's digest (`digests`).
pub struct Libraries {
    pub ukl: Library,
    pub reads: Library,
    pub by_digest: HashMap<u64, Entry>,
}

const ALLOW: &str = "#![allow(unused_mut, unused_variables, unused_parens, unused_assignments, unsafe_op_in_unsafe_fn, clippy::all)]\n";

/// The libraries (once a process).
pub fn libraries() -> &'static Libraries {
    static LIBS: std::sync::OnceLock<Libraries> = std::sync::OnceLock::new();
    LIBS.get_or_init(|| {
        let src = source();
        let tape = crate::c_tape(&src).unwrap_or_else(|e| panic!("the libraries' source: {}", e.0));
        let p = crate::lower::lower(&src, &tape).unwrap_or_else(|e| panic!("the libraries' source: {e}"));
        let of = origins(&p);
        let generated = |what: &str| format!("// @generated by rerail-ukl-vec (`lib_rs`) from {what}. DO NOT EDIT.\n// UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec the_librarys_generic_rust writes it again.\n{ALLOW}");
        let ukl = library(&p, |id| of[id as usize] == Origin::Ukl, &format!("{}use crate::*;\n", generated("the UglyKL library's headers")), None);
        let reads = library(&p, |id| of[id as usize] == Origin::Rerail, &format!("{}use rerail_ukl_lanes::lib_ukl::*;\nuse rerail_ukl_lanes::*;\n", generated("the engine's reads in UglyKL (`ukl/reads`, `ukl/tape_view.h`, ..)")), Some(&ukl));
        let digest = digests(&p);
        let mut by_digest = HashMap::new();
        for (lib, module) in [(&ukl, "::rerail_ukl_lanes::lib_ukl"), (&reads, "::rerail_reads::lanes")] {
            for (&id, c) in &lib.callees {
                by_digest.insert(digest[id as usize], Entry { module, callee: c.clone(), ret: lib.sums[&id].ret });
            }
        }
        Libraries { ukl, reads, by_digest }
    })
}

/// Each function of `p` the libraries have, the same body (its digest the library's): what a kernel's Rust calls.
pub fn matches(p: &Program) -> Vec<Option<Entry>> {
    let libs = libraries();
    digests(p).into_iter().map(|d| libs.by_digest.get(&d).cloned()).collect()
}

/// Each function's digest: its name, its signature and its body's nodes, every callee by its own digest and every
/// constant memory by its bytes; the places in the source (sites) and in the program's constant memory left out, so
/// the same function of two programs has one.
fn digests(p: &Program) -> Vec<u64> {
    let v = View::new(&p.tape);
    let mut memo: Vec<Option<u64>> = vec![None; p.funcs.len()];
    (0..p.funcs.len() as u32).map(|id| digest(p, &v, id, &mut memo)).collect()
}

fn digest(p: &Program, v: &View, id: u32, memo: &mut Vec<Option<u64>>) -> u64 {
    if let Some(d) = memo[id as usize] {
        return d;
    }
    // A cycle (none in a kernel's program) digests as its name alone.
    memo[id as usize] = Some(fnv(p.funcs[id as usize].name.as_bytes(), 0xcbf2_9ce4_8422_2325));
    let f = &p.funcs[id as usize];
    let mut h = fnv(f.name.as_bytes(), 0xcbf2_9ce4_8422_2325);
    if let Some(n) = f.node {
        for i in n..n + v.size(n) {
            let k = v.kind(i);
            let words = if i + 1 < v.len() { v.start(i + 1) - v.start(i) } else { v.p(i).len() };
            let ws = v.ws(i, 0, words);
            h = fnv(&(k as u16).to_le_bytes(), h);
            h = fnv(&(v.size(i) as u32).to_le_bytes(), h);
            for (j, &w) in ws.iter().enumerate() {
                let site = match k {
                    Kind::Func => j == 0,
                    Kind::Expr | Kind::If | Kind::While | Kind::Do | Kind::For | Kind::Break | Kind::Continue | Kind::Switch => j == 0,
                    Kind::Return => j == 1,
                    Kind::Builtin => j == 3,
                    _ => false,
                };
                let w = if site {
                    0
                } else if k == Kind::Call && j == 0 {
                    digest(p, v, w, memo)
                } else if k == Kind::Global && j == 0 {
                    fnv(&global_bytes(p, w), 0xcbf2_9ce4_8422_2325)
                } else {
                    w as u64
                };
                h = fnv(&w.to_le_bytes(), h);
            }
        }
    }
    memo[id as usize] = Some(h);
    h
}

fn fnv(bytes: &[u8], mut h: u64) -> u64 {
    for &b in bytes {
        h = (h ^ b as u64).wrapping_mul(0x100_0000_01b3);
    }
    h
}
