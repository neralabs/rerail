//! Python's cone executors (decision 0765, `facts::vtab::syntax::cones`): Rust that makes a cone of the library's rules
//! in place of them, registered at load (`boot`). The rules stay each cone's definition and its executor's oracle
//! (`tests::reference_tests`: the rules' rows and the executor's are equal, exit by exit).
//!
//! `python.scopes` is P1 of the reference cone (the design's step 6): python/scopes.rerail whole, one pass down each
//! document's tape and its layers after it, and none of its internal relations made. Its value is each exit's rows,
//! typed, for the executors that call it; the exits a rule still reads are emitted as rows from it.

use super::Projected;
use super::cones::{ExecCall, Executor};
use super::forms::{FieldSet, FormRows, KindSet};
use crate::code_rule_dsl::facts::core::NONE;
use rustc_hash::{FxHashMap, FxHashSet};
use std::any::Any;
use std::sync::Arc;

/// Python's executors.
pub const EXECUTORS: &[&dyn Executor] = &[&Scopes];

/// The key of python/scopes' cone in a program that reads the exits below (`program_image::cones::Graph::key`), with
/// the imports' `impmod` and `import_alias` and the string annotations' `ann_host` read as rows: the rules as
/// python/scopes, python/imports and python/annotation have them.
pub const SCOPES_KEY: [u8; 32] = [
    0x5d, 0xc9, 0x55, 0xc6, 0xef, 0x99, 0xc7, 0x4f, 0xe1, 0x08, 0xd8, 0x88, 0xef, 0x93, 0x9a, 0x3a,
    0xbc, 0x01, 0xb5, 0x4c, 0xdb, 0xf1, 0xc2, 0x6f, 0x92, 0x6d, 0x70, 0xd1, 0x49, 0xe4, 0x3e, 0x6a,
];

/// `python.scopes`: python/scopes' layers 1 to 4 and its binding interface, per document, off the tape.
pub struct Scopes;

/// The batches `python.scopes` has run (its tests' evidence that the swap took its cone).
pub static SCOPES_RUNS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

const READS: &[&str] = &["impmod", "import_alias", "ann_host"];

/// The exits, in `Value`'s order, with their columns.
const EXITS: &[(&str, &[&str])] = &[
    ("nameref", &["node", "sym"]),
    ("param", &["node", "sym", "int"]),
    ("param_list", &["node", "node"]),
    ("defn", &["node", "sym", "node"]),
    ("asg", &["node", "sym", "node", "node"]),
    ("tp_ref", &["node", "sym"]),
    ("bind_only", &["node"]),
    ("look", &["node", "sym", "node"]),
    ("binding", &["node", "sym", "node", "sym"]),
    ("del_site", &["node", "node", "node"]),
    ("del_unbinds", &["node", "node"]),
];

/// The kinds the rules name, by bit.
const KINDS: &[&str] = &[
    "module",                   // 0
    "function_definition",      // 1
    "class_definition",         // 2
    "lambda",                   // 3
    "list_comprehension",       // 4
    "set_comprehension",        // 5
    "dictionary_comprehension", // 6
    "generator_expression",     // 7
    "identifier",               // 8
    "assignment",               // 9
    "augmented_assignment",     // 10
    "for_statement",            // 11
    "for_in_clause",            // 12
    "named_expression",         // 13
    "as_pattern_target",        // 14
    "dotted_name",              // 15
    "splat_pattern",            // 16
    "as_pattern",               // 17
    "case_pattern",             // 18
    "type_alias_statement",     // 19
    "generic_type",             // 20
    "keyword_pattern",          // 21
    "union_pattern",            // 22
    "class_pattern",            // 23
    "dict_pattern",             // 24
    "import_from_statement",    // 25
    "import_statement",         // 26
    "aliased_import",           // 27
    "relative_import",          // 28
    "global_statement",         // 29
    "nonlocal_statement",       // 30
    "typed_parameter",          // 31
    "type_parameter",           // 32
    "type",                     // 33
    "type_default",             // 34
    "splat_type",               // 35
    "constrained_type",         // 36
    "delete_statement",         // 37
    "expression_list",          // 38
    "parenthesized_expression", // 39
    "tuple",                    // 40
    "list",                     // 41
    "if_statement",             // 42
    "while_statement",          // 43
    "match_statement",          // 44
    "else_clause",              // 45
    "try_statement",            // 46
    "except_clause",            // 47
    "except_group_clause",      // 48
    "with_item",                // 49
    "case_clause",              // 50
    "pattern_list",             // 51
    "tuple_pattern",            // 52
    "list_pattern",             // 53
    "list_splat_pattern",       // 54
    "future_import_statement",  // 55
];

const fn bit(i: u32) -> u64 {
    1 << i
}
const MODULE: u64 = bit(0);
const FUNC: u64 = bit(1);
const CLASS: u64 = bit(2);
const LAMBDA: u64 = bit(3);
const COMP: u64 = bit(4) | bit(5) | bit(6) | bit(7);
const IDENT: u64 = bit(8);
const ASSIGN: u64 = bit(9);
const AUG: u64 = bit(10);
const FOR: u64 = bit(11);
const FOR_IN: u64 = bit(12);
const NAMED: u64 = bit(13);
const AS_TARGET: u64 = bit(14);
const DOTTED: u64 = bit(15);
const SPLAT_PAT: u64 = bit(16);
const AS_PAT: u64 = bit(17);
const CASE_PAT: u64 = bit(18);
const TYPE_ALIAS: u64 = bit(19);
const GENERIC: u64 = bit(20);
const KW_PAT: u64 = bit(21);
const UNION_PAT: u64 = bit(22);
const CLASS_PAT: u64 = bit(23);
const DICT_PAT: u64 = bit(24);
const IMPORT_FROM: u64 = bit(25);
const IMPORT: u64 = bit(26);
const ALIASED: u64 = bit(27);
const RELATIVE: u64 = bit(28);
const GLOBAL: u64 = bit(29);
const NONLOCAL: u64 = bit(30);
const TYPED_PARAM: u64 = bit(31);
const TYPE_PARAM: u64 = bit(32);
const TYPE: u64 = bit(33);
const TYPE_DEFAULT: u64 = bit(34);
const SPLAT_TYPE: u64 = bit(35);
const CONSTRAINED: u64 = bit(36);
const DELETE: u64 = bit(37);
const DEL_LIST: u64 = bit(38) | bit(39) | bit(40) | bit(41);
const IF_WHILE_MATCH: u64 = bit(42) | bit(43) | bit(44);
const ELSE: u64 = bit(45);
const FOR_WHILE_TRY: u64 = bit(11) | bit(43) | bit(46);
const EXCEPT: u64 = bit(47) | bit(48);
const WITH_ITEM: u64 = bit(49);
const EXCEPT_CLAUSE: u64 = bit(47);
const CASE_CLAUSE: u64 = bit(50);
const FUTURE_IMPORT: u64 = bit(55);
/// scopes' kind sets: `scope`, `fscope`, `comp_scope`, `lscope`, `lfscope`; `patkind`; `capture_parent`; `pat_tail`'s
/// parents; `target_stmt`.
const SCOPE: u64 = MODULE | FUNC | CLASS | LAMBDA;
const FSCOPE: u64 = MODULE | FUNC | LAMBDA;
const LSCOPE: u64 = SCOPE | COMP;
const LFSCOPE: u64 = FSCOPE | COMP;
const PATKIND: u64 = bit(51) | bit(52) | bit(53) | bit(54) | bit(39) | bit(40) | bit(41) | bit(38);
const CAPTURE_PARENT: u64 = CASE_PAT | KW_PAT | UNION_PAT;
const PAT_TAIL_PARENT: u64 = CASE_PAT | CLASS_PAT | DICT_PAT | KW_PAT | UNION_PAT;
const TARGET_STMT: u64 = ASSIGN | AUG | FOR | FOR_IN | NAMED | WITH_ITEM | EXCEPT_CLAUSE | CASE_CLAUSE | TYPE_ALIAS;

/// The fields the rules name, by index.
const FIELDS: &[&str] = &["name", "left", "right", "attribute", "parameters", "return_type", "type_parameters", "alias", "module_name"];
const F_NAME: usize = 0;
const F_LEFT: usize = 1;
const F_RIGHT: usize = 2;
const F_ATTRIBUTE: usize = 3;
const F_PARAMETERS: usize = 4;
const F_RETURN_TYPE: usize = 5;
const F_TYPE_PARAMETERS: usize = 6;
const F_ALIAS: usize = 7;
const F_MODULE_NAME: usize = 8;

/// `binding`'s forms, by index.
const FORMS: &[&str] = &["def", "class", "assign", "param", "import", "augassign", "for", "walrus", "with", "except", "match", "type"];

/// A symbol of the batch: its text's index in `Value::syms`.
pub type Sym = u32;

/// The value of `python.scopes` for a batch: each exit's rows, node cells and symbols (`syms`), for the executors that
/// call it and for the rows of the exits rules read.
#[derive(Default)]
pub struct Value {
    pub syms: Vec<String>,
    pub nameref: Vec<(i64, Sym)>,
    pub param: Vec<(i64, Sym, i64)>,
    pub param_list: Vec<(i64, i64)>,
    pub defn: Vec<(i64, Sym, i64)>,
    pub asg: Vec<(i64, Sym, i64, i64)>,
    pub tp_ref: Vec<(i64, Sym)>,
    pub bind_only: Vec<i64>,
    pub look: Vec<(i64, Sym, i64)>,
    pub binding: Vec<(i64, Sym, i64, u8)>,
    pub del_site: Vec<(i64, i64, i64)>,
    pub del_unbinds: Vec<(i64, i64)>,
}

/// The batch's symbols: each text once.
#[derive(Default)]
struct Interner {
    syms: Vec<String>,
    of: FxHashMap<String, Sym>,
}

impl Interner {
    fn sym(&mut self, t: &str) -> Sym {
        if let Some(&s) = self.of.get(t) {
            return s;
        }
        let s = self.syms.len() as Sym;
        self.syms.push(t.to_owned());
        self.of.insert(t.to_owned(), s);
        s
    }
}

/// Kinds and fields asked by atom, each atom's answers kept.
struct Names {
    kinds: Vec<KindSet<'static>>,
    masks: FxHashMap<u32, u64>,
    fields: FieldSet<'static>,
    codes: FxHashMap<u32, [u16; FIELDS.len()]>,
}

impl Names {
    fn new() -> Names {
        Names { kinds: KINDS.iter().map(std::slice::from_ref).map(KindSet::new).collect(), masks: FxHashMap::default(), fields: FieldSet::new(FIELDS), codes: FxHashMap::default() }
    }
    fn mask(&mut self, atom: u32) -> u64 {
        if let Some(&m) = self.masks.get(&atom) {
            return m;
        }
        let mut m = 0u64;
        for (i, k) in self.kinds.iter_mut().enumerate() {
            if k.has(atom) {
                m |= 1 << i;
            }
        }
        self.masks.insert(atom, m);
        m
    }
    /// The rules' fields' codes in the dialect of a node of kind `atom` (0: none).
    fn codes(&mut self, atom: u32) -> [u16; FIELDS.len()] {
        if let Some(&c) = self.codes.get(&atom) {
            return c;
        }
        let got = self.fields.codes(atom);
        let c: [u16; FIELDS.len()] = std::array::from_fn(|i| got[i].unwrap_or(0));
        self.codes.insert(atom, c);
        c
    }
}

fn rows<const W: usize>(r: &Arc<dyn crate::code_rule_dsl::facts::vtab::Source>) -> Vec<[i64; W]> {
    (0..r.len()).map(|i| std::array::from_fn(|c| r.value(i, c))).collect()
}

/// One document's tape, read once: each local id's tape node, kind mask, parent, place, the field it hangs by (a bit
/// per `FIELDS`), children, and nearest strict ancestor of each kind set.
struct Doc<'p> {
    p: &'p Projected,
    x: Vec<u32>,
    mask: Vec<u64>,
    par: Vec<u32>,
    idx: Vec<u32>,
    field: Vec<u16>,
    children: Vec<Vec<u32>>,
    near_scope: Vec<u32>,
    near_fscope: Vec<u32>,
    near_lscope: Vec<u32>,
    near_lfscope: Vec<u32>,
    near_tstmt: Vec<u32>,
    /// The child of `near_lscope`'s node that holds this one (itself, when its parent is that node).
    lscope_child: Vec<u32>,
}

impl<'p> Doc<'p> {
    fn read(p: &'p Projected, names: &mut Names) -> Doc<'p> {
        let n = p.len() as usize;
        let f = p.f();
        let mut d = Doc {
            p,
            x: Vec::with_capacity(n),
            mask: Vec::with_capacity(n),
            par: Vec::with_capacity(n),
            idx: Vec::with_capacity(n),
            field: vec![0; n],
            children: vec![Vec::new(); n],
            near_scope: Vec::with_capacity(n),
            near_fscope: Vec::with_capacity(n),
            near_lscope: Vec::with_capacity(n),
            near_lfscope: Vec::with_capacity(n),
            near_tstmt: Vec::with_capacity(n),
            lscope_child: Vec::with_capacity(n),
        };
        for l in 0..n {
            let x = p.node(l as u32);
            let atom = f.kind(x);
            let mask = names.mask(atom);
            let par = p.parent(l);
            d.x.push(x);
            d.mask.push(mask);
            d.par.push(par);
            d.idx.push(p.idx(l));
            let near = |of: &[u32], set: u64, masks: &[u64]| -> u32 {
                if par == NONE {
                    NONE
                } else if masks[par as usize] & set != 0 {
                    par
                } else {
                    of[par as usize]
                }
            };
            let ns = near(&d.near_scope, SCOPE, &d.mask);
            let nf = near(&d.near_fscope, FSCOPE, &d.mask);
            let nl = near(&d.near_lscope, LSCOPE, &d.mask);
            let nlf = near(&d.near_lfscope, LFSCOPE, &d.mask);
            let nt = near(&d.near_tstmt, TARGET_STMT, &d.mask);
            d.near_scope.push(ns);
            d.near_fscope.push(nf);
            d.near_lscope.push(nl);
            d.near_lfscope.push(nlf);
            d.near_tstmt.push(nt);
            let held = if par == NONE {
                NONE
            } else if d.mask[par as usize] & LSCOPE != 0 {
                l as u32
            } else {
                d.lscope_child[par as usize]
            };
            d.lscope_child.push(held);
            if par != NONE {
                d.children[par as usize].push(l as u32);
            }
            // Each child's field, as the rules name them.
            let codes = names.codes(atom);
            if codes.iter().any(|&c| c != 0) {
                let field = &mut d.field;
                f.each_child_field(x, |c, fc| {
                    if fc == 0 {
                        return;
                    }
                    let cl = p.local_of_node(c);
                    if cl == NONE || cl as usize >= n {
                        return;
                    }
                    for (i, &k) in codes.iter().enumerate() {
                        if k == fc {
                            field[cl as usize] |= 1 << i;
                        }
                    }
                });
            }
        }
        d
    }
    fn len(&self) -> usize {
        self.x.len()
    }
    fn is(&self, l: u32, set: u64) -> bool {
        l != NONE && self.mask[l as usize] & set != 0
    }
    fn hangs(&self, l: u32, which: usize) -> bool {
        l != NONE && self.field[l as usize] & (1 << which) != 0
    }
    fn cell(&self, l: u32) -> i64 {
        self.p.global(l)
    }
    fn text(&self, l: u32) -> &str {
        self.p.f().text(self.x[l as usize])
    }
    /// The children of `l` at place `i`.
    fn child_at(&self, l: u32, i: u32) -> impl Iterator<Item = u32> + '_ {
        self.children[l as usize].iter().copied().filter(move |&c| self.idx[c as usize] == i)
    }
    /// The children of `l` hanging by field `which`.
    fn child_by(&self, l: u32, which: usize) -> impl Iterator<Item = u32> + '_ {
        self.children[l as usize].iter().copied().filter(move |&c| self.hangs(c, which))
    }
    /// `within(n, a)`: n strictly below a.
    fn within(&self, n: u32, a: u32) -> bool {
        let (xa, xn) = (self.x[a as usize], self.x[n as usize]);
        xn > xa && xn < self.p.f().subtree_end(xa)
    }
    /// The ancestors of `l`, nearest first.
    fn ancestors(&self, l: u32) -> impl Iterator<Item = u32> + '_ {
        std::iter::successors(Some(self.par[l as usize]).filter(|&p| p != NONE), move |&p| Some(self.par[p as usize]).filter(|&q| q != NONE))
    }
}

impl Executor for Scopes {
    fn name(&self) -> &'static str {
        "python.scopes"
    }
    fn version(&self) -> u32 {
        1
    }
    fn key(&self) -> [u8; 32] {
        SCOPES_KEY
    }
    fn exits(&self) -> &'static [(&'static str, &'static [&'static str])] {
        EXITS
    }
    fn reads(&self) -> &'static [&'static str] {
        READS
    }
    fn tape(&self) -> &'static [&'static str] {
        &["kind"]
    }
    fn run(&self, call: &ExecCall<'_>) -> Result<Arc<dyn Any + Send + Sync>, String> {
        SCOPES_RUNS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let batch = call.batch();
        let mut span = None;
        let mut phase = |name: &'static str| {
            span = None;
            span = Some(crate::code_rule_dsl::logic::profile::span(|| format!("python.scopes: {name}")));
        };
        phase("rows read");
        // The imports' rows (python/imports): impmod(i, m), import_alias(i, a, m, x, local); their symbols' texts asked
        // once. ann_host(h, s) is read for the cone's boundary: no name of a string annotation's tree is a node of the
        // batch's documents, so none starts a lookup here.
        let impmod = rows::<2>(call.read("impmod")?);
        let import_alias = rows::<5>(call.read("import_alias")?);
        let mut atoms: Vec<i64> = import_alias.iter().map(|r| r[4]).collect();
        atoms.sort_unstable();
        atoms.dedup();
        let texts = (call.call.texts)(&atoms)?;
        let mut syms = Interner::default();
        let atom_sym: FxHashMap<i64, Sym> = atoms.iter().zip(&texts).map(|(&a, t)| (a, syms.sym(t))).collect();
        let with_module: FxHashSet<i64> = impmod.iter().map(|r| r[0]).collect();
        let mut site_of: FxHashMap<i64, Vec<Sym>> = FxHashMap::default();
        for [_, a, _, _, l] in import_alias {
            site_of.entry(a).or_default().push(atom_sym[&l]);
        }
        let magic = (syms.sym("__qualname__"), syms.sym("__module__"));
        let mut names = Names::new();
        let mut v = Value::default();
        phase("documents");
        for (di, p) in (&batch.docs).into_iter().enumerate() {
            if batch.docs.withheld(di) || p.len() == 0 {
                continue;
            }
            let d = Doc::read(p, &mut names);
            document(&d, &mut syms, &with_module, &site_of, magic, &mut v);
        }
        phase("sorted");
        for rows in [&mut v.bind_only] {
            rows.sort_unstable();
            rows.dedup();
        }
        v.look.sort_unstable();
        v.look.dedup();
        v.binding.sort_unstable();
        v.binding.dedup();
        v.syms = syms.syms;
        drop(span);
        Ok(Arc::new(v))
    }
    fn rows(&self, value: &(dyn Any + Send + Sync), exit: usize, out: &mut FormRows) -> Result<(), String> {
        let v = value.downcast_ref::<Value>().ok_or("python.scopes: a value of another executor")?;
        let mut texts: Vec<Option<i64>> = vec![None; v.syms.len()];
        let mut s = |x: Sym, out: &mut FormRows| -> i64 { *texts[x as usize].get_or_insert_with(|| out.text(v.syms[x as usize].clone())) };
        match EXITS.get(exit).map(|e| e.0) {
            Some("nameref") => v.nameref.iter().for_each(|&(n, x)| {
                let x = s(x, out);
                out.push(&[n, x]);
            }),
            Some("param") => v.param.iter().for_each(|&(f, x, i)| {
                let x = s(x, out);
                out.push(&[f, x, i]);
            }),
            Some("param_list") => v.param_list.iter().for_each(|&(f, ps)| out.push(&[f, ps])),
            Some("defn") => v.defn.iter().for_each(|&(sc, x, f)| {
                let x = s(x, out);
                out.push(&[sc, x, f]);
            }),
            Some("asg") => v.asg.iter().for_each(|&(sc, x, r, a)| {
                let x = s(x, out);
                out.push(&[sc, x, r, a]);
            }),
            Some("tp_ref") => v.tp_ref.iter().for_each(|&(n, x)| {
                let x = s(x, out);
                out.push(&[n, x]);
            }),
            Some("bind_only") => v.bind_only.iter().for_each(|&n| out.push(&[n])),
            Some("look") => v.look.iter().for_each(|&(n, x, sc)| {
                let x = s(x, out);
                out.push(&[n, x, sc]);
            }),
            Some("binding") => {
                let forms: Vec<i64> = FORMS.iter().map(|f| out.text((*f).to_owned())).collect();
                v.binding.iter().for_each(|&(sc, x, site, form)| {
                    let x = s(x, out);
                    out.push(&[sc, x, site, forms[form as usize]]);
                })
            }
            Some("del_site") => v.del_site.iter().for_each(|&(sc, n, st)| out.push(&[sc, n, st])),
            Some("del_unbinds") => v.del_unbinds.iter().for_each(|&(st, n)| out.push(&[st, n])),
            _ => return Err(format!("python.scopes: no exit {exit}")),
        }
        Ok(())
    }
}

/// One document's layers (python/scopes' numbering), its exits' rows into `v`.
fn document(d: &Doc, syms: &mut Interner, with_module: &FxHashSet<i64>, site_of: &FxHashMap<i64, Vec<Sym>>, (qualname, module): (Sym, Sym), v: &mut Value) {
    let n = d.len();
    let all = || 0..n as u32;
    let root_modules: Vec<u32> = all().filter(|&l| d.is(l, MODULE)).collect();
    // ---- layer 1: names read, raw bindings, targets. One pass in tape order: a parent before its children.
    let mut nameref: Vec<(u32, Sym)> = Vec::new();
    let mut rdefn: Vec<(u32, Sym, u32)> = Vec::new();
    let mut rasg: Vec<(u32, Sym, u32, u32)> = Vec::new();
    let mut param: Vec<(u32, Sym, u32)> = Vec::new();
    let mut param_list: Vec<(u32, u32)> = Vec::new();
    let mut tgt = vec![false; n];
    let mut aug_target = vec![false; n];
    let mut walrus = vec![false; n];
    for l in all() {
        let li = l as usize;
        let par = d.par[li];
        let m = d.mask[li];
        if m & IDENT != 0 && !d.hangs(l, F_ATTRIBUTE) && !d.hangs(l, F_NAME) {
            // kwpat_key(n): a keyword pattern's first child. pat_tail(n): a later part of a dotted name in a pattern.
            let kwpat = d.is(par, KW_PAT) && d.idx[li] == 0;
            let tail = d.is(par, DOTTED) && d.idx[li] > 0 && d.is(d.par[par as usize], PAT_TAIL_PARENT);
            if !kwpat && !tail {
                nameref.push((l, syms.sym(d.text(l))));
            }
        }
        if m & (FUNC | CLASS) != 0 {
            let s = d.near_scope[li];
            if s != NONE {
                for nm in d.child_by(l, F_NAME) {
                    rdefn.push((s, syms.sym(d.text(nm)), l));
                }
            }
        }
        if m & ASSIGN != 0 {
            let s = d.near_scope[li];
            if s != NONE {
                for lhs in d.child_by(l, F_LEFT).filter(|&c| d.is(c, IDENT)) {
                    let x = syms.sym(d.text(lhs));
                    for r in d.child_by(l, F_RIGHT) {
                        rasg.push((s, x, r, l));
                    }
                }
            }
        }
        if m & (FUNC | LAMBDA) != 0 {
            for ps in d.child_by(l, F_PARAMETERS) {
                param_list.push((l, ps));
                for &pc in &d.children[ps as usize] {
                    let i = d.idx[pc as usize];
                    if d.is(pc, IDENT) {
                        param.push((l, syms.sym(d.text(pc)), i));
                    }
                    for id in d.child_at(pc, 0).filter(|&c| d.is(c, IDENT)) {
                        param.push((l, syms.sym(d.text(id)), i));
                    }
                    if d.is(pc, TYPED_PARAM) {
                        for sp in d.child_at(pc, 0) {
                            for id in d.child_at(sp, 0).filter(|&c| d.is(c, IDENT)) {
                                param.push((l, syms.sym(d.text(id)), i));
                            }
                        }
                    }
                }
            }
        }
        // tgt(t): each statement form's top targets, then down the patterns.
        if par != NONE {
            let pm = d.mask[par as usize];
            let gp = d.par[par as usize];
            let left = d.hangs(l, F_LEFT);
            tgt[li] = (pm & ASSIGN != 0 && left && m & IDENT == 0)
                || (pm & (AUG | FOR | FOR_IN) != 0 && left)
                || (pm & NAMED != 0 && d.hangs(l, F_NAME))
                || m & AS_TARGET != 0
                || (pm & DOTTED != 0 && d.idx[li] == 0 && d.child_at(par, 1).next().is_none() && d.is(gp, CAPTURE_PARENT))
                || (pm & SPLAT_PAT != 0 && m & IDENT != 0)
                || (pm & AS_PAT != 0 && m & IDENT != 0 && d.is(gp, CASE_PAT))
                || (m & IDENT != 0 && d.idx[li] == 0 && d.hangs(par, F_LEFT) && d.is(gp, TYPE_ALIAS))
                || (m & IDENT != 0 && d.idx[li] == 0 && pm & GENERIC != 0 && d.idx[par as usize] == 0 && d.hangs(gp, F_LEFT) && gp != NONE && d.is(d.par[gp as usize], TYPE_ALIAS))
                || (tgt[par as usize] && pm & (PATKIND | AS_TARGET) != 0);
            aug_target[li] = pm & AUG != 0 && left;
            walrus[li] = pm & NAMED != 0 && d.hangs(l, F_NAME);
        }
    }
    // tscope(t, s): a target's scope: its nearest scope, or the comprehension it is a target of (a walrus there binds
    // in the nearest real scope). rotgt(s, x): an identifier target's.
    let mut tscope: Vec<(u32, u32)> = Vec::new();
    let mut rotgt: FxHashSet<(u32, Sym)> = FxHashSet::default();
    for t in all() {
        if !tgt[t as usize] {
            continue;
        }
        let c = d.near_lscope[t as usize];
        if c == NONE {
            continue;
        }
        let s = if d.is(c, SCOPE) || !walrus[t as usize] { c } else { d.near_scope[c as usize] };
        if s != NONE {
            tscope.push((t, s));
            if d.is(t, IDENT) {
                rotgt.insert((s, syms.sym(d.text(t))));
            }
        }
    }
    // The imports' raw bindings (python/imports): ribind's (by name: no exit reads its qualified name) and irel_open's
    // untracked targets.
    let mut ribind: FxHashSet<(u32, Sym)> = FxHashSet::default();
    for i in all() {
        let im = d.mask[i as usize];
        if im & (IMPORT | IMPORT_FROM) == 0 {
            continue;
        }
        let s = d.near_scope[i as usize];
        if s == NONE {
            continue;
        }
        if im & IMPORT_FROM != 0 {
            // rifrom needs impmod; irel_open is a relative import without one.
            let has_mod = with_module.contains(&d.cell(i));
            let rel_open = !has_mod && d.child_by(i, F_MODULE_NAME).any(|mn| d.is(mn, RELATIVE));
            for nm in d.child_by(i, F_NAME) {
                if d.is(nm, DOTTED) {
                    let x = syms.sym(d.text(nm));
                    if has_mod {
                        ribind.insert((s, x));
                    }
                    if rel_open {
                        rotgt.insert((s, x));
                    }
                } else if d.is(nm, ALIASED) {
                    let named = d.child_by(nm, F_NAME).next().is_some();
                    for al in d.child_by(nm, F_ALIAS) {
                        let x = syms.sym(d.text(al));
                        if has_mod && named {
                            ribind.insert((s, x));
                        }
                        if rel_open {
                            rotgt.insert((s, x));
                        }
                    }
                }
            }
        } else {
            for nm in d.child_by(i, F_NAME) {
                if d.is(nm, DOTTED) {
                    for c in d.child_at(nm, 0) {
                        ribind.insert((s, syms.sym(d.text(c))));
                    }
                } else if d.is(nm, ALIASED) && d.child_by(nm, F_NAME).next().is_some() {
                    for al in d.child_by(nm, F_ALIAS) {
                        ribind.insert((s, syms.sym(d.text(al))));
                    }
                }
            }
        }
    }
    // ---- layer 2: global and nonlocal homes. decl(s, x, t); rbound; nl_try/nl_owns.
    let mut rbound: FxHashSet<(u32, Sym)> = FxHashSet::default();
    rbound.extend(rdefn.iter().map(|&(s, x, _)| (s, x)));
    rbound.extend(rasg.iter().map(|&(s, x, _, _)| (s, x)));
    rbound.extend(rotgt.iter().copied());
    rbound.extend(ribind.iter().copied());
    let params: FxHashSet<(u32, Sym)> = param.iter().map(|&(f, x, _)| (f, x)).collect();
    let mut decl: FxHashMap<(u32, Sym), Vec<u32>> = FxHashMap::default();
    let mut rnl: FxHashSet<(u32, Sym)> = FxHashSet::default();
    for g in all() {
        let gm = d.mask[g as usize];
        if gm & (GLOBAL | NONLOCAL) == 0 {
            continue;
        }
        let s = d.near_scope[g as usize];
        if s == NONE {
            continue;
        }
        for &c in &d.children[g as usize] {
            let x = syms.sym(d.text(c));
            if gm & GLOBAL != 0 {
                decl.entry((s, x)).or_default().extend(root_modules.iter().copied());
            } else {
                rnl.insert((s, x));
            }
        }
    }
    let nl_owns = |p: u32, x: Sym| (rbound.contains(&(p, x)) || params.contains(&(p, x))) && !rnl.contains(&(p, x));
    for &(s, x) in &rnl {
        let mut p = d.near_fscope[s as usize];
        while p != NONE && !d.is(p, MODULE) {
            if nl_owns(p, x) {
                decl.entry((s, x)).or_default().push(p);
                break;
            }
            p = d.near_fscope[p as usize];
        }
    }
    for t in decl.values_mut() {
        t.sort_unstable();
        t.dedup();
    }
    // home(s, x, t): where a raw binding of x in s binds.
    let home = |s: u32, x: Sym| -> Vec<u32> {
        if !rbound.contains(&(s, x)) {
            return Vec::new();
        }
        decl.get(&(s, x)).cloned().unwrap_or_else(|| vec![s])
    };
    // ---- layer 3: owned bindings.
    let mut defn: FxHashMap<(u32, Sym), Vec<u32>> = FxHashMap::default();
    for &(s, x, f) in &rdefn {
        for t in home(s, x) {
            defn.entry((t, x)).or_default().push(f);
        }
    }
    let mut asg: FxHashMap<(u32, Sym), Vec<(u32, u32)>> = FxHashMap::default();
    for &(s, x, r, a) in &rasg {
        for t in home(s, x) {
            asg.entry((t, x)).or_default().push((r, a));
        }
    }
    let otgt: FxHashSet<(u32, Sym)> = rotgt.iter().flat_map(|&(s, x)| home(s, x).into_iter().map(move |t| (t, x))).collect();
    let ibind: FxHashSet<(u32, Sym)> = ribind.iter().flat_map(|&(s, x)| home(s, x).into_iter().map(move |t| (t, x))).collect();
    let bound_in = |s: u32, x: Sym| -> bool {
        defn.contains_key(&(s, x)) || asg.contains_key(&(s, x)) || params.contains(&(s, x)) || otgt.contains(&(s, x)) || ibind.contains(&(s, x)) || (d.is(s, CLASS) && (x == qualname || x == module))
    };
    // ---- PEP 695 type parameters: tp_owner, tp_list (tp_decl) and tp_ident (tp_decl_id), tp_site.
    let mut owners: Vec<(u32, u32)> = Vec::new();
    for o in all() {
        let om = d.mask[o as usize];
        if om & (FUNC | CLASS) != 0 {
            owners.extend(d.child_by(o, F_TYPE_PARAMETERS).filter(|&c| d.is(c, TYPE_PARAM)).map(|tp| (o, tp)));
        }
        if om & TYPE_ALIAS != 0 {
            for l in d.child_by(o, F_LEFT) {
                for g in d.child_at(l, 0).filter(|&c| d.is(c, GENERIC)) {
                    owners.extend(d.children[g as usize].iter().copied().filter(|&c| d.is(c, TYPE_PARAM)).map(|tp| (o, tp)));
                }
            }
        }
    }
    let mut tp_names: FxHashMap<u32, Vec<Sym>> = FxHashMap::default();
    let mut tp_sites: FxHashMap<u32, FxHashSet<u32>> = FxHashMap::default();
    for &(o, tp) in &owners {
        let mut decls: Vec<u32> = Vec::new();
        for &c in &d.children[tp as usize] {
            if d.is(c, TYPE) {
                decls.extend(d.child_at(c, 0));
            }
            if d.is(c, TYPE_DEFAULT) {
                for ty in d.child_by(c, F_NAME) {
                    decls.extend(d.child_at(ty, 0));
                }
            }
        }
        for dn in decls {
            let mut ids: Vec<u32> = Vec::new();
            if d.is(dn, IDENT) {
                ids.push(dn);
            }
            if d.is(dn, SPLAT_TYPE) {
                ids.extend(d.children[dn as usize].iter().copied().filter(|&c| d.is(c, IDENT)));
            }
            if d.is(dn, CONSTRAINED) {
                for ty in d.child_at(dn, 0) {
                    ids.extend(d.child_at(ty, 0).filter(|&c| d.is(c, IDENT)));
                }
            }
            for id in ids {
                tp_names.entry(o).or_default().push(syms.sym(d.text(id)));
                tp_sites.entry(o).or_default().insert(id);
            }
        }
    }
    let tp_site: FxHashSet<u32> = tp_sites.values().flatten().copied().collect();
    // ---- bind_only(n): identifiers that bind and do not read.
    let mut bind_only = vec![false; n];
    for l in all() {
        let li = l as usize;
        if d.mask[li] & IDENT == 0 {
            continue;
        }
        let par = d.par[li];
        let pp = if par == NONE { NONE } else { d.par[par as usize] };
        let ppp = if pp == NONE { NONE } else { d.par[pp as usize] };
        let mut b = (d.is(par, ASSIGN) && d.hangs(l, F_LEFT))
            || (tgt[li] && !aug_target[li])
            || tp_site.contains(&l)
            // A parameter's name (p, or p's first child, p a child of some node's `parameters`), a typed splat's.
            || d.hangs(par, F_PARAMETERS)
            || (d.hangs(pp, F_PARAMETERS) && d.idx[li] == 0)
            || (d.is(pp, TYPED_PARAM) && d.idx[par as usize] == 0 && d.idx[li] == 0 && d.hangs(ppp, F_PARAMETERS))
            || d.is(par, GLOBAL | NONLOCAL);
        if !b {
            for a in d.ancestors(l) {
                if d.is(a, IMPORT | IMPORT_FROM | FUTURE_IMPORT) {
                    b = true;
                    break;
                }
                // A type alias's left side, but for a type parameter's bound or default (tp_alias_read).
                let t = d.par[a as usize];
                if d.hangs(a, F_LEFT) && d.is(t, TYPE_ALIAS) {
                    let in_param = d.child_at(a, 0).filter(|&g| d.is(g, GENERIC)).any(|g| d.children[g as usize].iter().any(|&tp| d.is(tp, TYPE_PARAM) && d.within(l, tp)));
                    let alias_read = in_param && !tp_sites.get(&t).is_some_and(|s| s.contains(&l));
                    if !alias_read {
                        b = true;
                        break;
                    }
                }
            }
        }
        bind_only[li] = b;
    }
    // ---- lookup starts: wstart (def_outside, in_first_iter, first_for).
    let first_for = |c: u32| -> Option<u32> { d.children[c as usize].iter().copied().filter(|&fc| d.is(fc, FOR_IN)).min_by_key(|&fc| d.idx[fc as usize]) };
    let mut starts: Vec<(u32, u32)> = Vec::new();
    for &(nn, _) in &nameref {
        let ni = nn as usize;
        let c = d.near_lscope[ni];
        if c == NONE {
            continue;
        }
        let held = d.lscope_child[ni];
        let outside = !bind_only[ni] && d.is(c, FUNC | LAMBDA) && (d.hangs(held, F_PARAMETERS) || d.hangs(held, F_RETURN_TYPE));
        let first_iter = d.is(c, COMP) && first_for(c).is_some_and(|fc| d.child_by(fc, F_RIGHT).any(|e| e == nn || d.within(nn, e)));
        if (d.is(c, SCOPE) && !outside) || (d.is(c, COMP) && !first_iter) {
            starts.push((nn, c));
        }
        if outside || first_iter {
            let s = d.near_lscope[c as usize];
            if s != NONE {
                starts.push((nn, s));
            }
        }
    }
    starts.sort_unstable();
    starts.dedup();
    // ---- tp_ref(n, x): n names a type parameter x of a definition it is inside.
    let mut tp_ref: FxHashSet<(u32, Sym)> = FxHashSet::default();
    if !tp_names.is_empty() {
        for &(nn, x) in &nameref {
            if d.ancestors(nn).any(|o| tp_names.get(&o).is_some_and(|xs| xs.contains(&x))) {
                tp_ref.insert((nn, x));
            }
        }
    }
    // ---- gbind(s, x, b): s declares x global and binds it at b.
    let global = |s: u32, x: Sym| decl.get(&(s, x)).is_some_and(|ts| ts.iter().any(|&t| d.is(t, MODULE)));
    let mut gbind: FxHashMap<(u32, Sym), Vec<u32>> = FxHashMap::default();
    if decl.keys().any(|&(s, x)| global(s, x)) {
        for &(s, x, _, a) in &rasg {
            if global(s, x) {
                gbind.entry((s, x)).or_default().push(a);
            }
        }
        for &(s, x, f) in &rdefn {
            if global(s, x) {
                gbind.entry((s, x)).or_default().push(f);
            }
        }
        for &(t, s) in &tscope {
            if d.is(t, IDENT) {
                let x = syms.sym(d.text(t));
                if global(s, x) {
                    gbind.entry((s, x)).or_default().push(t);
                }
            }
        }
    }
    // ---- layer 4: LEGB, walk and look, with the class bodies' late bindings and the globals bound before a read.
    let cell = |l: u32| d.cell(l);
    let mut names_of: FxHashMap<u32, Vec<Sym>> = FxHashMap::default();
    for &(nn, x) in &nameref {
        names_of.entry(nn).or_default().push(x);
    }
    let mut walk: Vec<u32> = Vec::new();
    for &(nn, s0) in &starts {
        let ncell = cell(nn);
        for &x in names_of.get(&nn).into_iter().flatten() {
            if tp_ref.contains(&(nn, x)) {
                continue;
            }
            walk.clear();
            walk.push(s0);
            let mut at = 0;
            while at < walk.len() {
                let s = walk[at];
                at += 1;
                let bound = bound_in(s, x);
                let gbefore = gbind.get(&(s, x)).is_some_and(|bs| bs.iter().any(|&b| cell(b) < ncell && !d.within(nn, b)));
                let cls_late = bound
                    && d.is(s, CLASS)
                    && starts.binary_search(&(nn, s)).is_ok()
                    && !otgt.contains(&(s, x))
                    && !ibind.contains(&(s, x))
                    && x != qualname
                    && x != module
                    && !defn.get(&(s, x)).is_some_and(|fs| fs.iter().any(|&f| cell(f) < ncell))
                    && !asg.get(&(s, x)).is_some_and(|as_| as_.iter().any(|&(_, a)| cell(a) < ncell && !d.within(nn, a)));
                if (bound && !cls_late) || (!bound && gbefore) {
                    v.look.push((ncell, x, cell(s)));
                }
                if (!bound && !gbefore) || cls_late {
                    let up = if d.is(s, LSCOPE) { d.near_lfscope[s as usize] } else { NONE };
                    if up != NONE && !walk.contains(&up) {
                        walk.push(up);
                    }
                }
            }
        }
    }
    // ---- binding(s, x, site, form).
    for (&(s, x), fs) in &defn {
        for &f in fs {
            if d.is(f, FUNC) {
                v.binding.push((cell(s), x, cell(f), 0));
            }
            if d.is(f, CLASS) {
                v.binding.push((cell(s), x, cell(f), 1));
            }
        }
    }
    for (&(s, x), as_) in &asg {
        for &(_, a) in as_ {
            v.binding.push((cell(s), x, cell(a), 2));
        }
    }
    for &(f, x, i) in &param {
        for ps in d.child_by(f, F_PARAMETERS) {
            for pc in d.child_at(ps, i) {
                v.binding.push((cell(f), x, cell(pc), 3));
            }
        }
    }
    for a in all() {
        let Some(locals) = site_of.get(&cell(a)) else { continue };
        let s0 = d.near_scope[a as usize];
        if s0 == NONE {
            continue;
        }
        for &x in locals {
            for s in home(s0, x) {
                v.binding.push((cell(s), x, cell(a), 4));
            }
        }
    }
    for &(t, s0) in &tscope {
        if !d.is(t, IDENT) {
            continue;
        }
        let a = d.near_tstmt[t as usize];
        if a == NONE {
            continue;
        }
        let am = d.mask[a as usize];
        let form = if am & ASSIGN != 0 {
            2
        } else if am & AUG != 0 {
            5
        } else if am & (FOR | FOR_IN) != 0 {
            6
        } else if am & NAMED != 0 {
            7
        } else if am & WITH_ITEM != 0 {
            8
        } else if am & EXCEPT_CLAUSE != 0 {
            9
        } else if am & CASE_CLAUSE != 0 {
            10
        } else {
            11
        };
        let x = syms.sym(d.text(t));
        for s in home(s0, x) {
            v.binding.push((cell(s), x, cell(t), form));
        }
    }
    // ---- deletions: del_unbinds(st, n); del_site(s, n, st) where the `del` is unconditional (del_conditional).
    for st in all() {
        if !d.is(st, DELETE) {
            continue;
        }
        let mut unbinds: Vec<u32> = Vec::new();
        for &c in &d.children[st as usize] {
            if d.is(c, IDENT) {
                unbinds.push(c);
            }
            if d.is(c, DEL_LIST) {
                unbinds.extend(d.children[c as usize].iter().copied().filter(|&g| d.is(g, IDENT)));
            }
        }
        unbinds.sort_unstable();
        unbinds.dedup();
        v.del_unbinds.extend(unbinds.iter().map(|&u| (cell(st), cell(u))));
        let ancestors: Vec<u32> = d.ancestors(st).collect();
        let conditional = ancestors.iter().enumerate().any(|(i, &a)| {
            d.is(a, IF_WHILE_MATCH) || (d.is(a, ELSE) && d.is(d.par[a as usize], FOR_WHILE_TRY)) || (d.is(a, EXCEPT) && !ancestors[..i].iter().any(|&f| d.is(f, FUNC | CLASS)))
        });
        let s = d.near_scope[st as usize];
        if !conditional && s != NONE {
            v.del_site.extend(unbinds.iter().map(|&u| (cell(s), cell(u), cell(st))));
        }
    }
    // ---- the other exits' rows.
    v.nameref.extend(nameref.iter().map(|&(nn, x)| (cell(nn), x)));
    v.param.extend(param.iter().map(|&(f, x, i)| (cell(f), x, i64::from(i))));
    v.param_list.extend(param_list.iter().map(|&(f, ps)| (cell(f), cell(ps))));
    for (&(s, x), fs) in &defn {
        v.defn.extend(fs.iter().map(|&f| (cell(s), x, cell(f))));
    }
    for (&(s, x), as_) in &asg {
        v.asg.extend(as_.iter().map(|&(r, a)| (cell(s), x, cell(r), cell(a))));
    }
    v.tp_ref.extend(tp_ref.iter().map(|&(nn, x)| (cell(nn), x)));
    v.bind_only.extend(all().filter(|&l| bind_only[l as usize]).map(cell));
}
