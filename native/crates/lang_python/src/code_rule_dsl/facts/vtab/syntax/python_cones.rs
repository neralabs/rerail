//! Python's cone executors (decision 0766, `facts::vtab::syntax::cones`): Rust that makes a cone of the library's rules
//! in place of them, registered at load (`boot`). The rules stay each cone's definition and its executor's oracle
//! (`tests::reference_tests`: the rules' rows and the executor's are equal, exit by exit).
//!
//! `python.scopes` is P1 of the reference cone (the design's step 6): python/scopes.rerail whole, one pass down each
//! document's tape and its layers after it, and none of its internal relations made. Its value is each exit's rows,
//! typed, for the executors that call it; the exits a rule still reads are emitted as rows from it.

use super::Projected;
use super::Batch;
use super::cones::{ExecCall, Executor};
use super::forms::{FieldSet, FormRows, KindSet};
use crate::code_rule_dsl::facts::core::NONE;
use crate::code_rule_dsl::logic::profile::CarriedExt;
use rustc_hash::{FxHashMap, FxHashSet};
use std::any::Any;
use std::sync::Arc;

/// Python's executors.
pub const EXECUTORS: &[&dyn Executor] = &[&Scopes, &Refs, &super::python_links::Links];

/// The relations of python/scopes' cone `python.scopes` makes, each with its rules' digest (`cones::Graph::digest`):
/// python/scopes' layers 1 to 4, with the imports' `impmod` and `import_alias` and the string annotations' `ann_host`
/// read as rows. Pinned from a run's report (`RERAIL_CONES_REPORT`'s `pin` lines).
pub const SCOPES_RELATIONS: &[(&str, u64)] = &[
    ("ann_start", 0x41aaadeae9e91148),
    ("asg", 0xaf35a9cee4c1b905),
    ("aug_target", 0x28b2cc807bea793c),
    ("bind_only", 0x67a2927cbd16e7b6),
    ("binding", 0xa424513d5b2a8ece),
    ("bound_in", 0x6d5737c2c9053d36),
    ("capture_parent", 0x19bf533889085ffe),
    ("cls_early", 0x4921fbacfcd72eb2),
    ("cls_late", 0xcbfb4e91f11deacb),
    ("cls_read", 0x0c397034104ca671),
    ("decl", 0x5f5df0293dde48a2),
    ("def_outside", 0xa5b7504e4ce6321b),
    ("defn", 0xa15462905daa2ebc),
    ("del_conditional", 0xe7686a5759bdf91d),
    ("del_site", 0x7510472f1933d2a2),
    ("del_unbinds", 0xddfaf1839cf3ff8f),
    ("dotted", 0x256256a761445710),
    ("first_for", 0x41a4cecc6e52aca0),
    ("gbefore", 0x97a60625f62390df),
    ("gbind", 0xb6d12328247e23c4),
    ("home", 0xe657c57dcf392d4f),
    ("ibind", 0x057f57a145f11332),
    ("impmod", 0xb7e8fc59fb6b2c82),
    ("import_alias", 0x6eb94a0a08be102b),
    ("import_site", 0x250d626226719d30),
    ("in_first_iter", 0xcee0b7d50dd24e64),
    ("irel_open", 0x8bee7f04037a68c2),
    ("kwpat_key", 0x109af99a2f3ffd97),
    ("look", 0xeb6b73a24dd6f43a),
    ("lscope", 0xf540040694e43f43),
    ("modnode", 0x6c0ad42ce8117b9f),
    ("module_text", 0x74142e9fa18596a9),
    ("nameref", 0xad153b158ebaac96),
    ("nl_owns", 0xaa0915d63c7be292),
    ("nl_try", 0x007a6b32609b8cdb),
    ("otgt", 0xe8ffe4e4e1b0a4e8),
    ("param", 0x932ea0c575304f4f),
    ("param_list", 0x8c1b26b68d795ba1),
    ("pat_tail", 0xd4866daa1f89ce0a),
    ("rasg", 0x0be19d3cb85546df),
    ("rbound", 0x5e512a18ee4684ce),
    ("rdefn", 0x0e0472d5b1e30bed),
    ("rel_base", 0x25982ea5632cecd9),
    ("ribind", 0x3df7618f1e1699ca),
    ("rifrom", 0x55463118a6925939),
    ("rnl", 0x8dcd6b8d24178aca),
    ("rotgt", 0x48b61cda169dae0a),
    ("rr_h_agg_708067816498553b74f8bb07ce5ddbfd", 0xf391c82fa426c3dc),
    ("rr_h_agg_76d22989a15e4509dda055f22c750476", 0xaa4fd9483892d7f2),
    ("scope_up", 0x883f6bd4e61c8167),
    ("target_form", 0x62d3b15c0394a0e0),
    ("tgt", 0x23d1bf71e875a863),
    ("tp_alias_read", 0xcd160b84c3618901),
    ("tp_decl", 0x514529e56765ba5a),
    ("tp_decl_id", 0x505439f966656e71),
    ("tp_doc", 0x64088fc9bd99b709),
    ("tp_ident", 0x9390ff62b8c05583),
    ("tp_list", 0x4291a7b5ad423759),
    ("tp_name", 0xfc18436e7fcf4d2d),
    ("tp_owner", 0x984fc360ea16eee0),
    ("tp_ref", 0xf4d9862bd7e2ee33),
    ("tp_site", 0x4550c4674ae99956),
    ("tscope", 0x110a5e0e7e0370f3),
    ("walk", 0xf60b03070f00d236),
    ("walrus_tgt", 0x404dca984dc75141),
    ("wstart", 0xf7d5bd743ff9735d),
    ("wstart_tape", 0x7aef74cc1a0463a0),
];

/// `python.scopes`: python/scopes' layers 1 to 4 and its binding interface, per document, off the tape.
pub struct Scopes;

/// The batches `python.scopes` has run (its tests' evidence that the swap took its cone).
pub static SCOPES_RUNS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// How many times `python.refs` has run (its tests' check that the swap took it).
pub static REFS_RUNS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

const READS: &[&str] = &["pkg"];
const BOUNDARY: &[&str] = &["ann_host"];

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
    ("impmod", &["node", "sym"]),
    ("import_alias", &["node", "node", "sym", "sym", "sym"]),
    ("aug_target", &["node"]),
    ("bound_in", &["node", "sym"]),
    ("decl", &["node", "sym", "node"]),
    ("first_for", &["node", "node"]),
    ("ibind", &["node", "sym", "sym"]),
    ("modnode", &["int", "node"]),
    ("module_text", &["node", "sym"]),
    ("otgt", &["node", "sym"]),
    ("rasg", &["node", "sym", "node", "node"]),
    ("tgt", &["node"]),
    ("tscope", &["node", "node"]),
    ("walk", &["node", "sym", "node"]),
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

/// All 14 unique fields named by python/scopes and python/references, by bit index in `SharedTree::field` (`u16`).
const ALL_FIELDS: &[&str] = &[
    "name",            // 0
    "left",            // 1
    "right",           // 2
    "attribute",       // 3
    "parameters",      // 4
    "return_type",     // 5
    "type_parameters", // 6
    "alias",           // 7
    "module_name",     // 8
    "body",            // 9
    "function",        // 10
    "object",          // 11
    "type",            // 12
    "superclasses",    // 13
];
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

/// The value of `python.scopes` for a batch: its symbols' texts (`syms`), each document's exits' rows in its local
/// ids, and an optional hand-off slot for the flat `SharedTree`s when `python.refs` invoked `python.scopes`.
/// `python.refs` takes ownership of `trees` immediately and drops each tree per document so `static HELD` never
/// retains per-node AST arrays across chunks.
#[derive(Default)]
pub struct Value {
    pub syms: Vec<String>,
    pub docs: Vec<DocScopes>,
    pub trees: std::sync::Mutex<Option<Vec<SharedTree>>>,
}

/// One document's rows of `python.scopes`' exits, its nodes by local id (`Projected::node`'s), sorted and each once.
#[derive(Default)]
pub struct DocScopes {
    /// The document's index in the batch.
    pub doc: usize,
    pub nameref: Vec<(u32, Sym)>,
    pub param: Vec<(u32, Sym, u32)>,
    pub param_list: Vec<(u32, u32)>,
    pub defn: Vec<(u32, Sym, u32)>,
    pub asg: Vec<(u32, Sym, u32, u32)>,
    pub tp_ref: Vec<(u32, Sym)>,
    pub bind_only: Vec<u32>,
    pub look: Vec<(u32, Sym, u32)>,
    /// (scope, name, site, form: `FORMS`' index).
    pub binding: Vec<(u32, Sym, u32, u8)>,
    pub del_site: Vec<(u32, u32, u32)>,
    pub del_unbinds: Vec<(u32, u32)>,
    /// python/imports' `impmod(i, m)`.
    pub impmod: Vec<(u32, Sym)>,
    /// python/imports' `import_alias(i, a, m, x, local)`.
    pub import_alias: Vec<(u32, u32, Sym, Sym, Sym)>,
    pub aug_target: Vec<u32>,
    pub bound_in: Vec<(u32, Sym)>,
    pub decl: Vec<(u32, Sym, u32)>,
    pub first_for: Vec<(u32, u32)>,
    pub ibind: Vec<(u32, Sym, Sym)>,
    pub modnode: Vec<u32>,
    pub module_text: Vec<(u32, Sym)>,
    pub otgt: Vec<(u32, Sym)>,
    pub rasg: Vec<(u32, Sym, u32, u32)>,
    pub tgt: Vec<u32>,
    pub tscope: Vec<(u32, u32)>,
    pub walk: Vec<(u32, Sym, u32)>,
}

/// `binding`'s forms, by `DocScopes::binding`'s index.
pub const BINDING_FORMS: &[&str] = FORMS;

impl DocScopes {
    fn finish(&mut self) {
        fn tidy<T: Ord>(v: &mut Vec<T>) {
            v.sort_unstable();
            v.dedup();
        }
        tidy(&mut self.nameref);
        tidy(&mut self.param);
        tidy(&mut self.param_list);
        tidy(&mut self.defn);
        tidy(&mut self.asg);
        tidy(&mut self.tp_ref);
        tidy(&mut self.bind_only);
        tidy(&mut self.look);
        tidy(&mut self.binding);
        tidy(&mut self.del_site);
        tidy(&mut self.del_unbinds);
        tidy(&mut self.impmod);
        tidy(&mut self.import_alias);
        tidy(&mut self.aug_target);
        tidy(&mut self.bound_in);
        tidy(&mut self.decl);
        tidy(&mut self.first_for);
        tidy(&mut self.ibind);
        tidy(&mut self.modnode);
        tidy(&mut self.module_text);
        tidy(&mut self.otgt);
        tidy(&mut self.rasg);
        tidy(&mut self.tgt);
        tidy(&mut self.tscope);
        tidy(&mut self.walk);
    }
    fn remap_syms(&mut self, map: &[Sym]) {
        for r in &mut self.nameref { r.1 = map[r.1 as usize]; }
        for r in &mut self.param { r.1 = map[r.1 as usize]; }
        for r in &mut self.defn { r.1 = map[r.1 as usize]; }
        for r in &mut self.asg { r.1 = map[r.1 as usize]; }
        for r in &mut self.tp_ref { r.1 = map[r.1 as usize]; }
        for r in &mut self.look { r.1 = map[r.1 as usize]; }
        for r in &mut self.binding { r.1 = map[r.1 as usize]; }
        for r in &mut self.impmod { r.1 = map[r.1 as usize]; }
        for r in &mut self.import_alias {
            r.2 = map[r.2 as usize];
            r.3 = map[r.3 as usize];
            r.4 = map[r.4 as usize];
        }
        for r in &mut self.bound_in { r.1 = map[r.1 as usize]; }
        for r in &mut self.decl { r.1 = map[r.1 as usize]; }
        for r in &mut self.ibind {
            r.1 = map[r.1 as usize];
            r.2 = map[r.2 as usize];
        }
        for r in &mut self.module_text { r.1 = map[r.1 as usize]; }
        for r in &mut self.otgt { r.1 = map[r.1 as usize]; }
        for r in &mut self.rasg { r.1 = map[r.1 as usize]; }
        for r in &mut self.walk { r.1 = map[r.1 as usize]; }
    }
}

/// Compact 1-or-more bucket to avoid per-key heap `Vec` allocations in per-document maps where >95% of keys have 1 value.
enum OneOrMore<T> {
    One(T),
    Many(Vec<T>),
}

impl<T> OneOrMore<T> {
    #[inline]
    fn push(&mut self, v: T) {
        match self {
            OneOrMore::One(_) => {
                let mut vec = Vec::with_capacity(2);
                let prev = std::mem::replace(self, OneOrMore::Many(Vec::new()));
                if let OneOrMore::One(first) = prev {
                    vec.push(first);
                }
                vec.push(v);
                *self = OneOrMore::Many(vec);
            }
            OneOrMore::Many(vec) => vec.push(v),
        }
    }
    #[inline]
    fn as_slice(&self) -> &[T] {
        match self {
            OneOrMore::One(x) => std::slice::from_ref(x),
            OneOrMore::Many(v) => v.as_slice(),
        }
    }
    #[inline]
    fn iter(&self) -> std::slice::Iter<'_, T> {
        self.as_slice().iter()
    }
}

#[inline]
fn map_push<K: Eq + std::hash::Hash, V>(m: &mut FxHashMap<K, OneOrMore<V>>, k: K, v: V) {
    match m.entry(k) {
        std::collections::hash_map::Entry::Occupied(mut e) => e.get_mut().push(v),
        std::collections::hash_map::Entry::Vacant(e) => {
            e.insert(OneOrMore::One(v));
        }
    }
}

/// Fast FxHash64 of a `&str` for `hashbrown::HashTable`-backed interners (zero duplicate `String` keys).
#[inline]
fn hash_str(s: &str) -> u64 {
    use std::hash::{BuildHasher, Hasher};
    let mut h = rustc_hash::FxBuildHasher.build_hasher();
    h.write(s.as_bytes());
    h.finish()
}

/// The batch's symbols: each text stored once (`hashbrown::HashTable<Sym>` avoids duplicating every `String` key).
#[derive(Default)]
struct Interner {
    syms: Vec<String>,
    of: hashbrown::HashTable<Sym>,
}

impl Interner {
    #[inline]
    fn sym(&mut self, t: &str) -> Sym {
        let h = hash_str(t);
        if let Some(&s) = self.of.find(h, |&idx| self.syms[idx as usize] == t) {
            return s;
        }
        let s = self.syms.len() as Sym;
        self.syms.push(t.to_owned());
        let syms = &self.syms;
        self.of.insert_unique(h, s, |&idx| hash_str(&syms[idx as usize]));
        s
    }
}

/// Zero-copy layered interner for `python.refs`: shares `python.scopes`'s symbol table (`0..base_syms.len()`)
/// read-only so `s1` symbols never need re-hashing or re-interning, and interns only genuinely new strings into
/// a per-worker `extra` table.
struct RefInterner<'a> {
    base_syms: &'a [String],
    base_of: &'a FxHashMap<&'a str, Sym>,
    extra: Interner,
}

impl<'a> RefInterner<'a> {
    fn new(base_syms: &'a [String], base_of: &'a FxHashMap<&'a str, Sym>) -> Self {
        RefInterner { base_syms, base_of, extra: Interner::default() }
    }
    #[inline]
    fn get(&self, s: Sym) -> &str {
        let i = s as usize;
        if i < self.base_syms.len() {
            &self.base_syms[i]
        } else {
            &self.extra.syms[i - self.base_syms.len()]
        }
    }
    #[inline]
    fn sym(&mut self, t: &str) -> Sym {
        if let Some(&s) = self.base_of.get(t) {
            return s;
        }
        self.base_syms.len() as Sym + self.extra.sym(t)
    }
}

/// The most fields a tree's rules name (`SharedTree::field`'s bits).
const MAX_FIELDS: usize = 16;

/// Unified kind and field lookup tables for both `python.scopes` and `python.refs`, keyed by atom and cached
/// once per language `CodeTable` per worker so neither per-document table rebuilds nor per-node hash lookups occur.
struct UnifiedNames {
    s_kinds: Vec<KindSet<'static>>,
    r_kinds: Vec<KindSet<'static>>,
    comment: KindSet<'static>,
    masks: FxHashMap<u32, (u64, u64, bool)>,
    fields: FieldSet<'static>,
    nfields: usize,
    codes: FxHashMap<u32, [u16; MAX_FIELDS]>,
    with_refs: bool,
    cached_key: (usize, u8),
    cached_info: Vec<(u64, u64, u16, bool, bool)>,
}

impl UnifiedNames {
    fn new(with_refs: bool) -> UnifiedNames {
        assert!(KINDS.len() <= 64 && R_KINDS.len() <= 64 && ALL_FIELDS.len() <= MAX_FIELDS);
        UnifiedNames {
            s_kinds: KINDS.iter().map(std::slice::from_ref).map(KindSet::new).collect(),
            r_kinds: if with_refs { R_KINDS.iter().map(std::slice::from_ref).map(KindSet::new).collect() } else { Vec::new() },
            comment: KindSet::new(&["comment"]),
            masks: FxHashMap::default(),
            fields: FieldSet::new(ALL_FIELDS),
            nfields: ALL_FIELDS.len(),
            codes: FxHashMap::default(),
            with_refs,
            cached_key: (0, 0),
            cached_info: Vec::new(),
        }
    }
    fn code_info_for(&mut self, f: crate::code_rule_dsl::facts::core::FactsIn<'_>) -> &[(u64, u64, u16, bool, bool)] {
        let key = (f.code_table_key(), f.tag);
        if key.0 != 0 && self.cached_key == key && !self.cached_info.is_empty() {
            return &self.cached_info;
        }
        let nc = f.code_count();
        self.cached_info.clear();
        self.cached_info.reserve(nc);
        for c in 0..nc as u32 {
            let (atom, fc) = f.code_entry(c);
            let (sm, rm, is_comment) = self.masks(atom);
            let fb = self.field_bit(atom, fc);
            let named = f.code_flags(c) & 1 != 0;
            self.cached_info.push((sm, rm, fb, named, is_comment));
        }
        self.cached_key = key;
        &self.cached_info
    }
    fn masks(&mut self, atom: u32) -> (u64, u64, bool) {
        if let Some(&m) = self.masks.get(&atom) {
            return m;
        }
        let mut sm = 0u64;
        for (i, k) in self.s_kinds.iter_mut().enumerate() {
            if k.has(atom) {
                sm |= 1 << i;
            }
        }
        let mut rm = 0u64;
        if self.with_refs {
            for (i, k) in self.r_kinds.iter_mut().enumerate() {
                if k.has(atom) {
                    rm |= 1 << i;
                }
            }
        }
        let is_comment = if self.with_refs { rm & R_COMMENT != 0 } else { self.comment.has(atom) };
        self.masks.insert(atom, (sm, rm, is_comment));
        (sm, rm, is_comment)
    }
    fn field_bit(&mut self, atom: u32, fc: u16) -> u16 {
        if fc == 0 {
            return 0;
        }
        let codes = if let Some(&c) = self.codes.get(&atom) {
            c
        } else {
            let got = self.fields.codes(atom);
            let c: [u16; MAX_FIELDS] = std::array::from_fn(|i| if i < self.nfields { got[i].unwrap_or(0) } else { 0 });
            self.codes.insert(atom, c);
            c
        };
        let mut bit = 0u16;
        for (i, &k) in codes.iter().enumerate() {
            if k == fc {
                bit |= 1 << i;
            }
        }
        bit
    }
}

fn rows<const W: usize>(r: &Arc<dyn crate::code_rule_dsl::facts::vtab::Source>) -> Vec<[i64; W]> {
    (0..r.len()).map(|i| std::array::from_fn(|c| r.value(i, c))).collect()
}

/// One document's tape read ONCE via format 17's SIMD group sweep (`FactsIn::preorder_kept_visit`) and shared
/// directly between `python.scopes` and `python.refs`: flat CSR children (zero per-node `Vec` allocations),
/// cached byte spans (`start`/`stop`) and `subtree_end`, and both kind masks.
#[derive(Default)]
pub struct SharedTree {
    pub x: Vec<u32>,
    end: Vec<u32>,
    start: Vec<u32>,
    stop: Vec<u32>,
    s_mask: Vec<u64>,
    r_mask: Vec<u64>,
    par: Vec<u32>,
    idx: Vec<u32>,
    field: Vec<u16>,
    child_off: Vec<u32>,
    child_buf: Vec<u32>,
}

impl SharedTree {
    fn read(p: &Projected, names: &mut UnifiedNames) -> SharedTree {
        let n = p.len() as usize;
        let f = p.f();
        let with_refs = names.with_refs;
        let code_info = names.code_info_for(f);
        let mut x = Vec::with_capacity(n);
        let mut end = Vec::with_capacity(n);
        let mut start = Vec::with_capacity(n);
        let mut stop = Vec::with_capacity(n);
        let mut s_mask = Vec::with_capacity(n);
        let mut r_mask = if with_refs { Vec::with_capacity(n) } else { Vec::new() };
        let mut par = Vec::with_capacity(n);
        let mut idx = Vec::with_capacity(n);
        let mut field = Vec::with_capacity(n);
        let mut deg = vec![0u32; n];
        let skip_comments = p.place_kind() == super::PlaceAmong::PastComments;
        // Stack of open projected ancestors: `(local_id, tape_subtree_end, sibling_place_counter)`.
        let mut open: Vec<(u32, u32, u32)> = Vec::with_capacity(64);
        let mut proj = p.nodes().peekable();
        f.preorder_kept_visit(|tid, code, tend, tstart, tstop| {
            let Some(&(_, px)) = proj.peek() else { return };
            if px != tid {
                return;
            }
            let (l, _) = proj.next().unwrap();
            while open.last().is_some_and(|&(_, oe, _)| oe <= tid) {
                open.pop();
            }
            let (sm, rm, fb, named, is_comment) = code_info[code as usize];
            let p_id = open.last().map_or(NONE, |o| o.0);
            let counts_in_place = named && (!skip_comments || !is_comment);
            let child_idx = match open.last_mut() {
                None => 0,
                Some(o) => {
                    let cur = o.2;
                    if counts_in_place {
                        o.2 += 1;
                    }
                    cur
                }
            };
            if p_id != NONE {
                deg[p_id as usize] += 1;
            }
            x.push(tid);
            end.push(tend);
            start.push(tstart);
            stop.push(tstop);
            s_mask.push(sm);
            if with_refs {
                r_mask.push(rm);
            }
            par.push(p_id);
            idx.push(child_idx);
            field.push(fb);
            open.push((l, tend, 0));
        });
        // Build flat CSR child index in two linear passes (one `Vec` per doc instead of `n` heap `Vec`s).
        let actual = x.len();
        let mut child_off = Vec::with_capacity(actual + 1);
        let mut total = 0u32;
        child_off.push(0);
        for &d in &deg[..actual] {
            total += d;
            child_off.push(total);
        }
        let mut child_buf = vec![0u32; total as usize];
        let mut cursor = child_off[..actual].to_vec();
        for l in 0..actual {
            let p_id = par[l];
            if p_id != NONE {
                let slot = cursor[p_id as usize];
                child_buf[slot as usize] = l as u32;
                cursor[p_id as usize] = slot + 1;
            }
        }
        SharedTree { x, end, start, stop, s_mask, r_mask, par, idx, field, child_off, child_buf }
    }
}

/// Zero-cost borrowed view over a `SharedTree` for either `python.scopes` (`mask = &st.s_mask`) or `python.refs`
/// (`mask = &st.r_mask`).
struct Tree<'a> {
    p: &'a Projected,
    source: &'a str,
    x: &'a [u32],
    end: &'a [u32],
    start: &'a [u32],
    stop: &'a [u32],
    mask: &'a [u64],
    par: &'a [u32],
    idx: &'a [u32],
    field: &'a [u16],
    child_off: &'a [u32],
    child_buf: &'a [u32],
}

impl<'a> Tree<'a> {
    fn for_scopes(p: &'a Projected, st: &'a SharedTree) -> Tree<'a> {
        Tree { p, source: p.facts.source.as_str(), x: &st.x, end: &st.end, start: &st.start, stop: &st.stop, mask: &st.s_mask, par: &st.par, idx: &st.idx, field: &st.field, child_off: &st.child_off, child_buf: &st.child_buf }
    }
    fn for_refs(p: &'a Projected, st: &'a SharedTree) -> Tree<'a> {
        Tree { p, source: p.facts.source.as_str(), x: &st.x, end: &st.end, start: &st.start, stop: &st.stop, mask: &st.r_mask, par: &st.par, idx: &st.idx, field: &st.field, child_off: &st.child_off, child_buf: &st.child_buf }
    }
    #[inline]
    fn len(&self) -> usize {
        self.x.len()
    }
    #[inline]
    fn is(&self, l: u32, set: u64) -> bool {
        l != NONE && self.mask[l as usize] & set != 0
    }
    #[inline]
    fn hangs(&self, l: u32, which: usize) -> bool {
        l != NONE && self.field[l as usize] & (1 << which) != 0
    }
    #[inline]
    fn cell(&self, l: u32) -> i64 {
        self.p.global_node(l, self.x[l as usize])
    }
    #[inline]
    fn text(&self, l: u32) -> &'a str {
        &self.source[self.start[l as usize] as usize..self.stop[l as usize] as usize]
    }
    /// Node `l`'s start byte offset (cached from the SIMD sweep: zero tape reads).
    #[inline]
    fn start(&self, l: u32) -> u32 {
        self.start[l as usize]
    }
    /// All children of `l` in preorder (contiguous CSR slice).
    #[inline]
    fn children(&self, l: u32) -> &'a [u32] {
        let li = l as usize;
        &self.child_buf[self.child_off[li] as usize..self.child_off[li + 1] as usize]
    }
    /// The children of `l` at place `i`.
    fn child_at(&self, l: u32, i: u32) -> impl Iterator<Item = u32> + '_ {
        self.children(l).iter().copied().filter(move |&c| self.idx[c as usize] == i)
    }
    /// The children of `l` hanging by field `which`.
    fn child_by(&self, l: u32, which: usize) -> impl Iterator<Item = u32> + '_ {
        self.children(l).iter().copied().filter(move |&c| self.hangs(c, which))
    }
    /// `within(n, a)`: n strictly below a (cached `subtree_end`: zero tape reads).
    #[inline]
    fn within(&self, n: u32, a: u32) -> bool {
        let (xa, xn) = (self.x[a as usize], self.x[n as usize]);
        xn > xa && xn < self.end[a as usize]
    }
    /// The ancestors of `l`, nearest first.
    fn ancestors(&self, l: u32) -> impl Iterator<Item = u32> + '_ {
        std::iter::successors(Some(self.par[l as usize]).filter(|&p| p != NONE), move |&p| Some(self.par[p as usize]).filter(|&q| q != NONE))
    }
    /// `nearest(l, a, set)`: `l`'s nearest strict ancestor of a kind in `set`.
    fn nearest(&self, l: u32, set: u64) -> u32 {
        self.ancestors(l).find(|&a| self.is(a, set)).unwrap_or(NONE)
    }
}

/// python.scopes' document: its borrowed `Tree`, and each node's nearest strict ancestor of scopes' kind sets.
struct Doc<'a> {
    t: Tree<'a>,
    near_scope: Vec<u32>,
    near_fscope: Vec<u32>,
    near_lscope: Vec<u32>,
    near_lfscope: Vec<u32>,
    near_tstmt: Vec<u32>,
    /// The child of `near_lscope`'s node that holds this one (itself, when its parent is that node).
    lscope_child: Vec<u32>,
}

impl<'a> std::ops::Deref for Doc<'a> {
    type Target = Tree<'a>;
    fn deref(&self) -> &Tree<'a> {
        &self.t
    }
}

impl<'a> Doc<'a> {
    fn over(p: &'a Projected, st: &'a SharedTree) -> Doc<'a> {
        let t = Tree::for_scopes(p, st);
        let n = t.len();
        let mut near_scope = Vec::with_capacity(n);
        let mut near_fscope = Vec::with_capacity(n);
        let mut near_lscope = Vec::with_capacity(n);
        let mut near_lfscope = Vec::with_capacity(n);
        let mut near_tstmt = Vec::with_capacity(n);
        let mut lscope_child = Vec::with_capacity(n);
        for l in 0..n {
            let par = t.par[l];
            if par == NONE {
                near_scope.push(NONE);
                near_fscope.push(NONE);
                near_lscope.push(NONE);
                near_lfscope.push(NONE);
                near_tstmt.push(NONE);
                lscope_child.push(NONE);
            } else {
                let pi = par as usize;
                let pm = t.mask[pi];
                near_scope.push(if pm & SCOPE != 0 { par } else { near_scope[pi] });
                near_fscope.push(if pm & FSCOPE != 0 { par } else { near_fscope[pi] });
                near_lscope.push(if pm & LSCOPE != 0 { par } else { near_lscope[pi] });
                near_lfscope.push(if pm & LFSCOPE != 0 { par } else { near_lfscope[pi] });
                near_tstmt.push(if pm & TARGET_STMT != 0 { par } else { near_tstmt[pi] });
                lscope_child.push(if pm & LSCOPE != 0 { l as u32 } else { lscope_child[pi] });
            }
        }
        Doc { near_scope, near_fscope, near_lscope, near_lfscope, near_tstmt, lscope_child, t }
    }
}

impl Executor for Scopes {
    fn name(&self) -> &'static str {
        "python.scopes"
    }
    fn version(&self) -> u32 {
        1
    }
    fn relations(&self) -> &'static [(&'static str, u64)] {
        SCOPES_RELATIONS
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
    fn boundary(&self) -> &'static [&'static str] {
        BOUNDARY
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
        // Each document's package (`pkg(d, p)`), for its relative imports (python/imports' `rel_base`). ann_host(h, s)
        // is read for the cone's boundary: no name of a string annotation's tree is a node of the batch's documents,
        // so none starts a lookup here.
        let pkg = call.read_opt("pkg").map_or_else(Vec::new, rows::<2>);
        let mut atoms: Vec<i64> = pkg.iter().map(|r| r[1]).collect();
        atoms.sort_unstable();
        atoms.dedup();
        let texts = (call.call.texts)(&atoms)?;
        let text_of: FxHashMap<i64, &str> = atoms.iter().copied().zip(texts.iter().map(String::as_str)).collect();
        let mut pkg_of: FxHashMap<i64, Vec<&str>> = FxHashMap::default();
        for [d, p] in &pkg {
            pkg_of.entry(*d).or_default().push(text_of[p]);
        }
        let mut syms = Interner::default();
        let magic = (syms.sym("__qualname__"), syms.sym("__module__"));
        let mut v = Value::default();
        phase("documents");
        let for_refs = call.caller() == Some("python.refs");
        let active: Vec<usize> = (0..batch.docs.len()).filter(|&di| !batch.docs.withheld(di) && batch.docs[di].len() > 0).collect();
        let mut handoff_trees: Option<Vec<SharedTree>> = for_refs.then(|| Vec::with_capacity(active.len()));
        if active.len() >= 4 {
            use rayon::prelude::*;
            // Per-shard `Interner` + `UnifiedNames` via rayon `fold`: ~10-30 shard interners instead of 3,000+
            // per-document interners, followed by parallel `remap_syms`.
            let shards: Vec<(Vec<(usize, DocScopes, Option<SharedTree>)>, Interner)> = crate::code_rule_dsl::logic::profile::on_cores(|| {
                active
                    .par_iter()
                    .enumerate()
                    .carried()
                    .fold(
                        || {
                            let mut local = Interner::default();
                            let local_magic = (local.sym("__qualname__"), local.sym("__module__"));
                            (Vec::new(), local, local_magic, UnifiedNames::new(for_refs))
                        },
                        |(mut acc, mut local, local_magic, mut names), (pos, &di)| {
                            let p = &batch.docs[di];
                            let st = SharedTree::read(p, &mut names);
                            let d = Doc::over(p, &st);
                            let mut out = DocScopes { doc: di, ..DocScopes::default() };
                            imports(&d, pkg_of.get(&i64::from(batch.file(di))).map_or(&[][..], Vec::as_slice), &mut local, &mut out);
                            let mut impmods_of: FxHashMap<u32, Vec<Sym>> = FxHashMap::default();
                            for &(i, m) in &out.impmod {
                                impmods_of.entry(i).or_default().push(m);
                            }
                            let mut site_of: FxHashMap<i64, Vec<Sym>> = FxHashMap::default();
                            for &(_, a, _, _, l) in &out.import_alias {
                                site_of.entry(d.cell(a)).or_default().push(l);
                            }
                            document(&d, &mut local, &impmods_of, &site_of, local_magic, &mut out);
                            out.finish();
                            drop(d);
                            acc.push((pos, out, for_refs.then_some(st)));
                            (acc, local, local_magic, names)
                        },
                    )
                    .map(|(acc, local, _, _)| (acc, local))
                    .collect()
            });
            let mut shard_maps: Vec<Vec<Sym>> = Vec::with_capacity(shards.len());
            let mut shard_docs: Vec<Vec<(usize, DocScopes, Option<SharedTree>)>> = Vec::with_capacity(shards.len());
            for (acc, local) in shards {
                let map: Vec<Sym> = local.syms.iter().map(|s| syms.sym(s)).collect();
                shard_maps.push(map);
                shard_docs.push(acc);
            }
            crate::code_rule_dsl::logic::profile::on_cores(|| {
                shard_docs.par_iter_mut().enumerate().carried().for_each(|(i, acc)| {
                    let map = &shard_maps[i];
                    for (_, out, _) in acc.iter_mut() {
                        out.remap_syms(map);
                    }
                });
            });
            let mut ordered: Vec<Option<(DocScopes, Option<SharedTree>)>> = (0..active.len()).map(|_| None).collect();
            for acc in shard_docs {
                for (pos, out, st) in acc {
                    ordered[pos] = Some((out, st));
                }
            }
            v.docs.reserve(active.len());
            for item in ordered {
                if let Some((out, st)) = item {
                    v.docs.push(out);
                    if let (Some(trees), Some(st)) = (&mut handoff_trees, st) {
                        trees.push(st);
                    }
                }
            }
        } else {
            let mut names = UnifiedNames::new(for_refs);
            v.docs.reserve(active.len());
            for di in active {
                let p = &batch.docs[di];
                let st = SharedTree::read(p, &mut names);
                let d = Doc::over(p, &st);
                let mut out = DocScopes { doc: di, ..DocScopes::default() };
                // python/imports first: scopes reads what the imports bind (`impmod`'s statements, `import_site`'s names).
                imports(&d, pkg_of.get(&i64::from(batch.file(di))).map_or(&[][..], Vec::as_slice), &mut syms, &mut out);
                let mut impmods_of: FxHashMap<u32, Vec<Sym>> = FxHashMap::default();
                for &(i, m) in &out.impmod {
                    impmods_of.entry(i).or_default().push(m);
                }
                let mut site_of: FxHashMap<i64, Vec<Sym>> = FxHashMap::default();
                for &(_, a, _, _, l) in &out.import_alias {
                    site_of.entry(d.cell(a)).or_default().push(l);
                }
                document(&d, &mut syms, &impmods_of, &site_of, magic, &mut out);
                out.finish();
                drop(d);
                v.docs.push(out);
                if let Some(trees) = &mut handoff_trees {
                    trees.push(st);
                }
            }
        }
        v.syms = syms.syms;
        *v.trees.lock().unwrap_or_else(|p| p.into_inner()) = handoff_trees;
        drop(span);
        Ok(Arc::new(v))
    }
    fn rows(&self, batch: &Batch, value: &(dyn Any + Send + Sync), exit: usize, out: &mut FormRows) -> Result<(), String> {
        let v = value.downcast_ref::<Value>().ok_or("python.scopes: a value of another executor")?;
        let mut texts: Vec<Option<i64>> = vec![None; v.syms.len()];
        let mut s = |x: Sym, out: &mut FormRows| -> i64 { *texts[x as usize].get_or_insert_with(|| out.text(v.syms[x as usize].clone())) };
        let forms: Vec<i64> = if EXITS.get(exit).is_some_and(|e| e.0 == "binding") { FORMS.iter().map(|f| out.text((*f).to_owned())).collect() } else { Vec::new() };
        for d in &v.docs {
            let p = &batch.docs[d.doc];
            let c = |l: u32| p.global(l);
            match EXITS.get(exit).map(|e| e.0) {
                Some("nameref") => d.nameref.iter().for_each(|&(n, x)| {
                    let x = s(x, out);
                    out.push(&[c(n), x]);
                }),
                Some("param") => d.param.iter().for_each(|&(f, x, i)| {
                    let x = s(x, out);
                    out.push(&[c(f), x, i64::from(i)]);
                }),
                Some("param_list") => d.param_list.iter().for_each(|&(f, ps)| out.push(&[c(f), c(ps)])),
                Some("defn") => d.defn.iter().for_each(|&(sc, x, f)| {
                    let x = s(x, out);
                    out.push(&[c(sc), x, c(f)]);
                }),
                Some("asg") => d.asg.iter().for_each(|&(sc, x, r, a)| {
                    let x = s(x, out);
                    out.push(&[c(sc), x, c(r), c(a)]);
                }),
                Some("tp_ref") => d.tp_ref.iter().for_each(|&(n, x)| {
                    let x = s(x, out);
                    out.push(&[c(n), x]);
                }),
                Some("bind_only") => d.bind_only.iter().for_each(|&n| out.push(&[c(n)])),
                Some("look") => d.look.iter().for_each(|&(n, x, sc)| {
                    let x = s(x, out);
                    out.push(&[c(n), x, c(sc)]);
                }),
                Some("binding") => d.binding.iter().for_each(|&(sc, x, site, form)| {
                    let x = s(x, out);
                    out.push(&[c(sc), x, c(site), forms[form as usize]]);
                }),
                Some("del_site") => d.del_site.iter().for_each(|&(sc, n, st)| out.push(&[c(sc), c(n), c(st)])),
                Some("del_unbinds") => d.del_unbinds.iter().for_each(|&(st, n)| out.push(&[c(st), c(n)])),
                Some("impmod") => d.impmod.iter().for_each(|&(i, m)| {
                    let m = s(m, out);
                    out.push(&[c(i), m]);
                }),
                Some("import_alias") => d.import_alias.iter().for_each(|&(i, a, m, x, l)| {
                    let (m, x, l) = (s(m, out), s(x, out), s(l, out));
                    out.push(&[c(i), c(a), m, x, l]);
                }),
                Some("aug_target") => d.aug_target.iter().for_each(|&n| out.push(&[c(n)])),
                Some("bound_in") => d.bound_in.iter().for_each(|&(sc, x)| {
                    let x = s(x, out);
                    out.push(&[c(sc), x]);
                }),
                Some("decl") => d.decl.iter().for_each(|&(sc, x, t)| {
                    let x = s(x, out);
                    out.push(&[c(sc), x, c(t)]);
                }),
                Some("first_for") => d.first_for.iter().for_each(|&(co, fc)| out.push(&[c(co), c(fc)])),
                Some("ibind") => d.ibind.iter().for_each(|&(sc, x, q)| {
                    let (x, q) = (s(x, out), s(q, out));
                    out.push(&[c(sc), x, q]);
                }),
                Some("modnode") => {
                    let doc_key = i64::from(batch.file(d.doc));
                    d.modnode.iter().for_each(|&m| out.push(&[doc_key, c(m)]));
                }
                Some("module_text") => d.module_text.iter().for_each(|&(i, m)| {
                    let m = s(m, out);
                    out.push(&[c(i), m]);
                }),
                Some("otgt") => d.otgt.iter().for_each(|&(sc, x)| {
                    let x = s(x, out);
                    out.push(&[c(sc), x]);
                }),
                Some("rasg") => d.rasg.iter().for_each(|&(sc, x, r, a)| {
                    let x = s(x, out);
                    out.push(&[c(sc), x, c(r), c(a)]);
                }),
                Some("tgt") => d.tgt.iter().for_each(|&t| out.push(&[c(t)])),
                Some("tscope") => d.tscope.iter().for_each(|&(t, sc)| out.push(&[c(t), c(sc)])),
                Some("walk") => d.walk.iter().for_each(|&(n, x, sc)| {
                    let x = s(x, out);
                    out.push(&[c(n), x, c(sc)]);
                }),
                _ => return Err(format!("python.scopes: no exit {exit}")),
            }
        }
        Ok(())
    }
}

/// python/imports' statements of one document (`pkg`: its packages, `pkg(d, p)`): `impmod` and `import_alias` into
/// `v`, with `rel_base`, `module_text` and `dotted` as their rules state them.
fn imports(d: &Doc, pkg: &[&str], syms: &mut Interner, v: &mut DocScopes) {
    let text = |l: u32| d.text(l);
    for i in 0..d.len() as u32 {
        if d.is(i, IMPORT) {
            for n in d.child_by(i, F_NAME) {
                // `import a.b`: local "a" (`@head`); `import a.b as c`: local c.
                if d.is(n, DOTTED) {
                    let m = text(n);
                    let local = m.split('.').next().unwrap_or("");
                    let (m, e, local) = (syms.sym(m), syms.sym(""), syms.sym(local));
                    v.module_text.push((i, m));
                    v.import_alias.push((i, n, m, e, local));
                } else if d.is(n, ALIASED) {
                    for dn in d.child_by(n, F_NAME) {
                        let m = syms.sym(text(dn));
                        v.module_text.push((i, m));
                        for al in d.child_by(n, F_ALIAS) {
                            let (e, l) = (syms.sym(""), syms.sym(text(al)));
                            v.import_alias.push((i, n, m, e, l));
                        }
                    }
                }
            }
            continue;
        }
        if !d.is(i, IMPORT_FROM) {
            continue;
        }
        let mut impmod: Vec<String> = Vec::new();
        let mut module_text: Vec<String> = Vec::new();
        for mn in d.child_by(i, F_MODULE_NAME) {
            if d.is(mn, DOTTED) {
                impmod.push(text(mn).to_owned());
            }
            if !d.is(mn, RELATIVE) {
                continue;
            }
            // rel_base(i, @pkg_up(p, k)): the dots token's length less one packages up from the importer's package.
            let bases: Vec<String> = d
                .child_at(mn, 0)
                .flat_map(|pre| {
                    let k = text(pre).chars().count() as i64 - 1;
                    pkg.iter().map(move |p| crate::code_rule_dsl::logic::strings::functions::pkg_up(p, k))
                })
                .collect();
            let after: Vec<u32> = d.child_at(mn, 1).collect();
            for p in &bases {
                if after.is_empty() {
                    if !p.is_empty() {
                        impmod.push(p.clone());
                    }
                    module_text.push(p.clone());
                }
                for &dn in &after {
                    if !p.is_empty() {
                        impmod.push(dot(p, text(dn)));
                    }
                    module_text.push(dot(p, text(dn)));
                }
            }
        }
        module_text.extend(impmod.iter().cloned());
        for m in &impmod {
            let m = syms.sym(m);
            v.impmod.push((i, m));
        }
        for m in &module_text {
            let m = syms.sym(m);
            v.module_text.push((i, m));
        }
        for n in d.child_by(i, F_NAME) {
            for m in &module_text {
                if d.is(n, DOTTED) {
                    let (m, x) = (syms.sym(m), syms.sym(text(n)));
                    v.import_alias.push((i, n, m, x, x));
                } else if d.is(n, ALIASED) {
                    for dn in d.child_by(n, F_NAME) {
                        for al in d.child_by(n, F_ALIAS) {
                            let (m, x, l) = (syms.sym(m), syms.sym(text(dn)), syms.sym(text(al)));
                            v.import_alias.push((i, n, m, x, l));
                        }
                    }
                }
            }
        }
    }
}

/// One document's layers (python/scopes' numbering), its exits' rows into `v`.
fn document(d: &Doc, syms: &mut Interner, impmods_of: &FxHashMap<u32, Vec<Sym>>, site_of: &FxHashMap<i64, Vec<Sym>>, (qualname, module): (Sym, Sym), v: &mut DocScopes) {
    let n = d.len();
    let all = || 0..n as u32;
    let root_modules: Vec<u32> = all().filter(|&l| d.is(l, MODULE)).collect();
    v.modnode.extend(root_modules.iter().copied());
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
                for &pc in d.children(ps) {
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
    // The imports' raw bindings (python/imports): ribind's (with qualified name for `ibind`) and irel_open's
    // untracked targets.
    let mut ribind_q: Vec<(u32, Sym, Sym)> = Vec::new();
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
            let mods: &[Sym] = impmods_of.get(&i).map_or(&[][..], Vec::as_slice);
            let has_mod = !mods.is_empty();
            let rel_open = !has_mod && d.child_by(i, F_MODULE_NAME).any(|mn| d.is(mn, RELATIVE));
            for nm in d.child_by(i, F_NAME) {
                if d.is(nm, DOTTED) {
                    let y = d.text(nm);
                    let x = syms.sym(y);
                    if has_mod {
                        ribind.insert((s, x));
                        for &m in mods {
                            let ms = syms.syms[m as usize].clone();
                            let q = syms.sym(&dot(&ms, y));
                            ribind_q.push((s, x, q));
                        }
                    }
                    if rel_open {
                        rotgt.insert((s, x));
                    }
                } else if d.is(nm, ALIASED) {
                    let names: Vec<&str> = d.child_by(nm, F_NAME).map(|n| d.text(n)).collect();
                    for al in d.child_by(nm, F_ALIAS) {
                        let x = syms.sym(d.text(al));
                        if has_mod && !names.is_empty() {
                            ribind.insert((s, x));
                            for &m in mods {
                                let ms = syms.syms[m as usize].clone();
                                for &y in &names {
                                    let q = syms.sym(&dot(&ms, y));
                                    ribind_q.push((s, x, q));
                                }
                            }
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
                        let t = syms.sym(d.text(c));
                        ribind.insert((s, t));
                        ribind_q.push((s, t, t));
                    }
                } else if d.is(nm, ALIASED) {
                    let names: Vec<Sym> = d.child_by(nm, F_NAME).map(|n| syms.sym(d.text(n))).collect();
                    if !names.is_empty() {
                        for al in d.child_by(nm, F_ALIAS) {
                            let a = syms.sym(d.text(al));
                            ribind.insert((s, a));
                            for &m in &names {
                                ribind_q.push((s, a, m));
                            }
                        }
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
        for &c in d.children(g) {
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
    // home(s, x, t): where a raw binding of x in s binds (zero-alloc slice in the common non-global/nonlocal case).
    let mut defn: FxHashMap<(u32, Sym), OneOrMore<u32>> = FxHashMap::default();
    for &(s, x, f) in &rdefn {
        if !rbound.contains(&(s, x)) {
            continue;
        }
        let one = [s];
        let homes: &[u32] = decl.get(&(s, x)).map_or(&one, Vec::as_slice);
        for &t in homes {
            map_push(&mut defn, (t, x), f);
        }
    }
    let mut asg: FxHashMap<(u32, Sym), OneOrMore<(u32, u32)>> = FxHashMap::default();
    for &(s, x, r, a) in &rasg {
        if !rbound.contains(&(s, x)) {
            continue;
        }
        let one = [s];
        let homes: &[u32] = decl.get(&(s, x)).map_or(&one, Vec::as_slice);
        for &t in homes {
            map_push(&mut asg, (t, x), (r, a));
        }
    }
    let mut otgt: FxHashSet<(u32, Sym)> = FxHashSet::default();
    for &(s, x) in &rotgt {
        if !rbound.contains(&(s, x)) {
            continue;
        }
        let one = [s];
        let homes: &[u32] = decl.get(&(s, x)).map_or(&one, Vec::as_slice);
        for &t in homes {
            otgt.insert((t, x));
        }
    }
    let mut ibind: FxHashSet<(u32, Sym)> = FxHashSet::default();
    for &(s, x) in &ribind {
        if !rbound.contains(&(s, x)) {
            continue;
        }
        let one = [s];
        let homes: &[u32] = decl.get(&(s, x)).map_or(&one, Vec::as_slice);
        for &t in homes {
            ibind.insert((t, x));
        }
    }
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
                    owners.extend(d.children(g).iter().copied().filter(|&c| d.is(c, TYPE_PARAM)).map(|tp| (o, tp)));
                }
            }
        }
    }
    let mut tp_names: FxHashMap<u32, Vec<Sym>> = FxHashMap::default();
    let mut tp_sites: FxHashMap<u32, FxHashSet<u32>> = FxHashMap::default();
    for &(o, tp) in &owners {
        let mut decls: Vec<u32> = Vec::new();
        for &c in d.children(tp) {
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
                ids.extend(d.children(dn).iter().copied().filter(|&c| d.is(c, IDENT)));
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
                    let in_param = d.child_at(a, 0).filter(|&g| d.is(g, GENERIC)).any(|g| d.children(g).iter().any(|&tp| d.is(tp, TYPE_PARAM) && d.within(l, tp)));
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
    let first_for = |c: u32| -> Option<u32> { d.children(c).iter().copied().filter(|&fc| d.is(fc, FOR_IN)).min_by_key(|&fc| d.idx[fc as usize]) };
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
    // `nameref` emits at most one symbol per node `nn`: flat direct-indexed array instead of HashMap<u32, Vec<Sym>>.
    let mut name_of: Vec<Sym> = vec![u32::MAX; n];
    for &(nn, x) in &nameref {
        name_of[nn as usize] = x;
    }
    let mut walk: Vec<u32> = Vec::new();
    for &(nn, s0) in &starts {
        let x = name_of[nn as usize];
        if x == u32::MAX || tp_ref.contains(&(nn, x)) {
            continue;
        }
        let ncell = cell(nn);
        walk.clear();
        walk.push(s0);
        let mut at = 0;
        while at < walk.len() {
            let s = walk[at];
            at += 1;
            v.walk.push((nn, x, s));
            let bound = bound_in(s, x);
            let gbefore = gbind.get(&(s, x)).is_some_and(|bs| bs.iter().any(|&b| cell(b) < ncell && !d.within(nn, b)));
            let cls_late = bound
                && d.is(s, CLASS)
                && (s == s0 || starts.binary_search(&(nn, s)).is_ok())
                && !otgt.contains(&(s, x))
                && !ibind.contains(&(s, x))
                && x != qualname
                && x != module
                && !defn.get(&(s, x)).is_some_and(|fs| fs.iter().any(|&f| cell(f) < ncell))
                && !asg.get(&(s, x)).is_some_and(|as_| as_.iter().any(|&(_, a)| cell(a) < ncell && !d.within(nn, a)));
            if (bound && !cls_late) || (!bound && gbefore) {
                v.look.push((nn, x, s));
            }
            if (!bound && !gbefore) || cls_late {
                let up = if d.is(s, LSCOPE) { d.near_lfscope[s as usize] } else { NONE };
                if up != NONE && !walk.contains(&up) {
                    walk.push(up);
                }
            }
        }
    }
    // ---- binding(s, x, site, form).
    for (&(s, x), fs) in &defn {
        for &f in fs.as_slice() {
            if d.is(f, FUNC) {
                v.binding.push((s, x, f, 0));
            }
            if d.is(f, CLASS) {
                v.binding.push((s, x, f, 1));
            }
        }
    }
    for (&(s, x), as_) in &asg {
        for &(_, a) in as_.as_slice() {
            v.binding.push((s, x, a, 2));
        }
    }
    for &(f, x, i) in &param {
        for ps in d.child_by(f, F_PARAMETERS) {
            for pc in d.child_at(ps, i) {
                v.binding.push((f, x, pc, 3));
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
            if !rbound.contains(&(s0, x)) {
                continue;
            }
            let one = [s0];
            let homes: &[u32] = decl.get(&(s0, x)).map_or(&one, Vec::as_slice);
            for &s in homes {
                v.binding.push((s, x, a, 4));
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
        if rbound.contains(&(s0, x)) {
            let one = [s0];
            let homes: &[u32] = decl.get(&(s0, x)).map_or(&one, Vec::as_slice);
            for &s in homes {
                v.binding.push((s, x, t, form));
            }
        }
    }
    // ---- deletions: del_unbinds(st, n); del_site(s, n, st) where the `del` is unconditional (del_conditional).
    for st in all() {
        if !d.is(st, DELETE) {
            continue;
        }
        let mut unbinds: Vec<u32> = Vec::new();
        for &c in d.children(st) {
            if d.is(c, IDENT) {
                unbinds.push(c);
            }
            if d.is(c, DEL_LIST) {
                unbinds.extend(d.children(c).iter().copied().filter(|&g| d.is(g, IDENT)));
            }
        }
        unbinds.sort_unstable();
        unbinds.dedup();
        v.del_unbinds.extend(unbinds.iter().map(|&u| (st, u)));
        let ancestors: Vec<u32> = d.ancestors(st).collect();
        let conditional = ancestors.iter().enumerate().any(|(i, &a)| {
            d.is(a, IF_WHILE_MATCH) || (d.is(a, ELSE) && d.is(d.par[a as usize], FOR_WHILE_TRY)) || (d.is(a, EXCEPT) && !ancestors[..i].iter().any(|&f| d.is(f, FUNC | CLASS)))
        });
        let s = d.near_scope[st as usize];
        if !conditional && s != NONE {
            v.del_site.extend(unbinds.iter().map(|&u| (s, u, st)));
        }
    }
    // ---- the other exits' rows.
    v.nameref.extend(nameref.iter().copied());
    v.param.extend(param.iter().copied());
    v.param_list.extend(param_list.iter().copied());
    for (&(s, x), fs) in &defn {
        v.defn.extend(fs.iter().map(|&f| (s, x, f)));
    }
    for (&(s, x), as_) in &asg {
        v.asg.extend(as_.iter().map(|&(r, a)| (s, x, r, a)));
    }
    v.tp_ref.extend(tp_ref.iter().copied());
    v.bind_only.extend(all().filter(|&l| bind_only[l as usize]));
    v.aug_target.extend(all().filter(|&l| aug_target[l as usize]));
    for &(s, x) in defn.keys().chain(asg.keys()).chain(params.iter()).chain(otgt.iter()).chain(ibind.iter()) {
        v.bound_in.push((s, x));
    }
    for c in all() {
        if d.is(c, CLASS) {
            v.bound_in.push((c, qualname));
            v.bound_in.push((c, module));
        }
        if d.is(c, COMP) {
            if let Some(fc) = first_for(c) {
                let min_idx = d.idx[fc as usize];
                for &g in d.children(c) {
                    if d.is(g, FOR_IN) && d.idx[g as usize] == min_idx {
                        v.first_for.push((c, g));
                    }
                }
            }
        }
    }
    for (&(s, x), ts) in &decl {
        v.decl.extend(ts.iter().map(|&t| (s, x, t)));
    }
    for &(s, x, q) in &ribind_q {
        let one = [s];
        let homes: &[u32] = decl.get(&(s, x)).map_or(&one, Vec::as_slice);
        for &t in homes {
            v.ibind.push((t, x, q));
        }
    }
    v.otgt.extend(otgt.iter().copied());
    v.rasg.extend(rasg.iter().copied());
    v.tgt.extend(all().filter(|&l| tgt[l as usize]));
    v.tscope.extend(tscope.iter().copied());
}

/// The relations of python/references' per-file cone `python.refs` makes (P3: references-defs and references.rerail's
/// per-file relations), python.scopes' exits read by its value, with their digests (as `SCOPES_RELATIONS`).
pub const REFS_RELATIONS: &[(&str, u64)] = &[
    ("reference_def", 0x258e000f6ef8943c),
    ("rf_annot", 0xb91b8708902b5fab),
    ("rf_annot_head", 0x64985f6e5390fdbd),
    ("rf_any_named", 0xdde8b8a8ecff6bd8),
    ("rf_attr", 0x486bf8cbd3771ce7),
    ("rf_bare_declared", 0xe2925358e997060b),
    ("rf_base", 0xddbf73f51801f8ce),
    ("rf_bind", 0xea102eabc3a0d3a4),
    ("rf_bound_at", 0xfcd10d6e323ccdea),
    ("rf_bscope", 0x7ea970ef98df7fa4),
    ("rf_builtin", 0x51a60168d9da87c6),
    ("rf_class_name", 0x90058bcf2e7a980d),
    ("rf_class_named", 0xc5d9a211c437f752),
    ("rf_class_own", 0xf6e59d3bd0b2806b),
    ("rf_cls_at", 0xaa9e983d124e978d),
    ("rf_cond", 0x474d0d87c585cfc2),
    ("rf_crossing", 0x41d8b1aac57c99de),
    ("rf_dcond", 0x75aa89ee6196ef3e),
    ("rf_dead_import", 0xed00bf28d7158882),
    ("rf_dec_callee", 0xfcac61df1ca7d52a),
    ("rf_dec_child", 0xb6962154282b1e2e),
    ("rf_dec_code", 0x83272ed486cb76f1),
    ("rf_dec_fn", 0xbf1ac20044aee7b8),
    ("rf_dec_last", 0x560bf365930e9fe0),
    ("rf_dec_name", 0x1e523aea94878c06),
    ("rf_decl_cls", 0xba918e3e378784aa),
    ("rf_decl_def", 0xf27a23cdfcf5b396),
    ("rf_decl_fn", 0x66460a8dfb3c5f2c),
    ("rf_declared", 0x9eae0f0c0b13ab58),
    ("rf_def", 0xe8c56521e2570aba),
    ("rf_deleted", 0x5a584dfd20b2a49c),
    ("rf_doc_name", 0x5554da4e57108669),
    ("rf_expr", 0xcce7e783ae7cd14f),
    ("rf_fcond", 0x59a4f5b1461640db),
    ("rf_field_decl", 0x71eb69854a39c25c),
    ("rf_field_key", 0x304e4528fc2588a8),
    ("rf_file_open", 0x778a57b5187c27bb),
    ("rf_fn_at", 0x9aafbfa0f0644bf8),
    ("rf_fn_body", 0x6b1859ecb4b7e106),
    ("rf_fn_follows", 0x53213ed2bbfde101),
    ("rf_fn_in", 0xbf05295953d43e30),
    ("rf_fn_last", 0xb2e5acf03400b1c7),
    ("rf_fn_last_at", 0x62aa25c040e56704),
    ("rf_fn_n", 0x6892a5456cdf58f4),
    ("rf_fn_read", 0xb44f92f9ece64b25),
    ("rf_fn_seen", 0xd9c560df642e9d5c),
    ("rf_fn_seen_at", 0xb187dbce208b0a16),
    ("rf_forward", 0x3f0f52d3030fc3b1),
    ("rf_from_at", 0x32463c09b472be91),
    ("rf_from_function", 0x7d65a624a2ac2eec),
    ("rf_future", 0x0393cb12a0133d62),
    ("rf_has_resolved", 0xd9dcdc162de0da5d),
    ("rf_head", 0xa810890c7562f0a2),
    ("rf_head_open", 0x979c6642f5577429),
    ("rf_import_target", 0xa861a3c2be2a84b9),
    ("rf_imported", 0x14d96728e61871d5),
    ("rf_in", 0xc197d66d2bc709c2),
    ("rf_in_annot", 0x37f497ec487ac94b),
    ("rf_in_body", 0x7b158aac8a957110),
    ("rf_in_loop", 0xd9834cc92a263925),
    ("rf_init", 0xef7631c5fa362ee7),
    ("rf_init_arg", 0x92d58bed374dadf3),
    ("rf_init_def", 0x16972ddc63385e91),
    ("rf_init_later", 0x271717d9446e2a4a),
    ("rf_init_named", 0xb6858ba4c49d9320),
    ("rf_init_param", 0xdfb7510596fa1bab),
    ("rf_is_class", 0xe6ed88428aeaede3),
    ("rf_is_function", 0x497c1d7161fa8a44),
    ("rf_is_param_head", 0x80f029fa9455bd1a),
    ("rf_keyword_only", 0x3cbbf0366f778e18),
    ("rf_local", 0x8cde83f1ab169c6e),
    ("rf_mbind", 0xdab7e42016518db7),
    ("rf_member_import", 0x751ffdf3fcd02d7b),
    ("rf_member_key", 0xd2d5e8ba9c3adf29),
    ("rf_member_scope", 0xb21e277a8302e8c6),
    ("rf_mlast", 0x0681a32ee19302da),
    ("rf_mlatest", 0x819cc534536ba68f),
    ("rf_mlatest_at", 0x69a9c31ebae8f407),
    ("rf_mlive", 0xda5842eebb6de054),
    ("rf_mlive_n", 0x88cb39e84145e289),
    ("rf_mlive_other", 0x4165300d20bbbde4),
    ("rf_module", 0xbe2ae2875e451581),
    ("rf_module_name", 0x611b6bd667937244),
    ("rf_mreset", 0x542d5c0fedc72661),
    ("rf_muncond", 0x3bdc8bd0442c7854),
    ("rf_named", 0xc0228546966fcb9d),
    ("rf_named_class", 0x19ff6225ab5a3be7),
    ("rf_named_def", 0x9cb209b96900c725),
    ("rf_named_fn", 0xd00249a1cd37900e),
    ("rf_named_sym", 0x93bdb1ba27f73c5e),
    ("rf_names", 0x3761d9a0e86d4a1b),
    ("rf_nested", 0xc75139ec558d59ea),
    ("rf_nonclass_name", 0x20605d8a9d84f3e6),
    ("rf_object", 0x5e8cd2a161095cce),
    ("rf_opaque", 0x22bd78db2c997a43),
    ("rf_opaque_site", 0x569f3203c348e577),
    ("rf_owner", 0x4abd8bebb8f8a7b7),
    ("rf_owner_class", 0xd43ddd7d2572788d),
    ("rf_param_of", 0x583dfeed911ce5cc),
    ("rf_param_site", 0xde2228b36945908f),
    ("rf_param_splat", 0x47167db0428bd1d4),
    ("rf_path_module", 0x3b377b2962ef11fa),
    ("rf_plain_attr", 0x8816f4c879defb3d),
    ("rf_positional_only", 0x66c2a41fc3c0edf9),
    ("rf_pydoc", 0xcfbffc311bf08b22),
    ("rf_qn", 0xac1db6370833ded1),
    ("rf_read", 0xc7b4653501819fe6),
    ("rf_rebound", 0xd1f31cea34130968),
    ("rf_receiver_name", 0x9bc62c692fca22ca),
    ("rf_redefines", 0xd738b8bac5ecbdfa),
    ("rf_ref", 0x13fb3703b5c8fddd),
    ("rf_ref_sym", 0xe8ba189a828062e8),
    ("rf_resolved", 0x02da7ab81e1e3b25),
    ("rf_same_qn", 0x483eb1760a02e193),
    ("rf_scope_out", 0x6fbf46a94019af3d),
    ("rf_seen_at", 0x1c06f74cf1985cdb),
    ("rf_seen_bind", 0x766f31412c3099f6),
    ("rf_selfish", 0x4cd432f871858245),
    ("rf_shadowed", 0xd01e72b80d56b198),
    ("rf_sib_earlier", 0x2f15ca129d63cbbe),
    ("rf_sib_match", 0x845c9cc4ab81ab1d),
    ("rf_sib_sym", 0xc9269467baad6bb6),
    ("rf_sibling", 0x9364d52a1af17344),
    ("rf_site", 0xb6b7caacb15723e2),
    ("rf_spelled", 0x3710b6f0699a21da),
    ("rf_start", 0xb444e6ccbd113ce8),
    ("rf_sym", 0xf34a3470bafd8a53),
    ("rf_sym_open", 0xd5ace2f2534d9346),
    ("rf_top", 0x8788bb6d5ffcf92c),
    ("rf_unparen", 0xe109d66fa1e41eb1),
    ("rf_unparen_in", 0xe93d726ab5aaeea8),
    ("rf_unq_bare", 0xff5af8647484b223),
    ("rf_unq_sym", 0x2cf06c515fd3d855),
    ("rf_value_head", 0x2cf40b1c29230506),
    ("rf_value_last", 0xb42969d621891ccf),
    ("rr_h_agg_0548ce070cc82c1910f379d3af8cfa0f", 0xfb7cf7fee52b3c18),
    ("rr_h_agg_31a69a48d3698c7a757dfebb43523d5f", 0xf6e6c0cd69be2a74),
    ("rr_h_agg_93d80139c80f125520a1c7551d6c2de5", 0xc691f0bd27c18d82),
    ("start", 0xb444e6ccbd113ce8),
];

/// `python.refs`: the reference graph's per-file part, each document's definitions, references and what it binds for
/// other files, made from python.scopes' value (`calls`) and the tape, none of its internal relations made.
pub struct Refs;

/// The per-file relations the cross-file part reads, and the definitions' symbols (`reference_def`): column 0 of each
/// but `reference_def` is the document's key (a rule's `doc`, an `int`), the others in the value's row (a node's local
/// id, a symbol, a number).
const REFS_EXITS: &[(&str, &[&str])] = &[
    ("reference_def", &["node", "sym"]),
    ("rf_ref_sym", &["int", "sym", "sym", "sym", "sym", "sym"]),
    ("rf_unq_sym", &["int", "sym", "sym", "sym", "sym", "sym"]),
    ("rf_sib_sym", &["int", "sym", "sym"]),
    ("rf_named_sym", &["int", "sym", "sym"]),
    ("rf_named_fn", &["int", "sym", "sym"]),
    ("rf_named_class", &["int", "sym", "sym", "sym"]),
    ("rf_class_own", &["int", "sym", "sym"]),
    ("rf_class_name", &["int", "sym"]),
    ("rf_nonclass_name", &["int", "sym"]),
    ("rf_class_named", &["int", "sym", "sym", "sym"]),
    ("rf_imported", &["int", "sym", "sym", "sym"]),
    ("rf_base", &["int", "sym", "int", "sym", "sym"]),
    ("rf_any_named", &["int", "sym"]),
    ("rf_member_import", &["int", "sym", "sym"]),
    ("rf_member_key", &["int", "sym"]),
    ("rf_module_name", &["int", "sym"]),
    ("rf_field_key", &["int", "sym"]),
    ("rf_field_decl", &["int", "sym", "sym", "sym"]),
    ("rf_init_param", &["int", "sym", "sym", "sym"]),
    ("rf_init_named", &["int", "sym", "sym"]),
    ("rf_declared", &["int", "sym", "sym", "sym"]),
    ("rf_bare_declared", &["int", "sym", "sym"]),
    ("rf_doc_name", &["int", "sym"]),
    ("rf_opaque", &["int", "sym"]),
    ("rf_sym_open", &["int", "sym"]),
    ("rf_file_open", &["int"]),
];

const X_REFERENCE_DEF: usize = 0;
const X_REF_SYM: usize = 1;
const X_UNQ_SYM: usize = 2;
const X_SIB_SYM: usize = 3;
const X_NAMED_SYM: usize = 4;
const X_NAMED_FN: usize = 5;
const X_NAMED_CLASS: usize = 6;
const X_CLASS_OWN: usize = 7;
const X_CLASS_NAME: usize = 8;
const X_NONCLASS_NAME: usize = 9;
const X_CLASS_NAMED: usize = 10;
const X_IMPORTED: usize = 11;
const X_BASE: usize = 12;
const X_ANY_NAMED: usize = 13;
const X_MEMBER_IMPORT: usize = 14;
const X_MEMBER_KEY: usize = 15;
const X_MODULE_NAME: usize = 16;
const X_FIELD_KEY: usize = 17;
const X_FIELD_DECL: usize = 18;
const X_INIT_PARAM: usize = 19;
const X_INIT_NAMED: usize = 20;
const X_DECLARED: usize = 21;
const X_BARE_DECLARED: usize = 22;
const X_DOC_NAME: usize = 23;
const X_OPAQUE: usize = 24;
const X_SYM_OPEN: usize = 25;
const X_FILE_OPEN: usize = 26;

/// The kinds python/references' per-file rules name, by bit.
const R_KINDS: &[&str] = &[
    "module",                   // 0
    "function_definition",      // 1
    "class_definition",         // 2
    "lambda",                   // 3
    "call",                     // 4
    "attribute",                // 5
    "identifier",               // 6
    "typed_parameter",          // 7
    "typed_default_parameter",  // 8
    "assignment",               // 9
    "future_import_statement",  // 10
    "dotted_name",              // 11
    "import_from_statement",    // 12
    "import_statement",         // 13
    "aliased_import",           // 14
    "relative_import",          // 15
    "expression_statement",     // 16
    "block",                    // 17
    "keyword_argument",         // 18
    "list_splat",               // 19
    "dictionary_splat",         // 20
    "comment",                  // 21
    "list_splat_pattern",       // 22
    "dictionary_splat_pattern", // 23
    "positional_separator",     // 24
    "keyword_separator",        // 25
    "default_parameter",        // 26
    "decorated_definition",     // 27
    "decorator",                // 28
    "parenthesized_expression", // 29
    "(",                        // 30
    ")",                        // 31
    "if_statement",             // 32
    "elif_clause",              // 33
    "else_clause",              // 34
    "for_statement",            // 35
    "while_statement",          // 36
    "try_statement",            // 37
    "except_clause",            // 38
    "except_group_clause",      // 39
    "finally_clause",           // 40
    "with_statement",           // 41
    "match_statement",          // 42
    "case_clause",              // 43
    "conditional_expression",   // 44
    "boolean_operator",         // 45
    "list_comprehension",       // 46
    "dictionary_comprehension", // 47
    "set_comprehension",        // 48
    "generator_expression",     // 49
    "string",                   // 50
    "concatenated_string",      // 51
    "integer",                  // 52
    "float",                    // 53
    "true",                     // 54
    "false",                    // 55
    "none",                     // 56
    "ellipsis",                 // 57
    "list",                     // 58
    "dictionary",               // 59
    "set",                      // 60
    "tuple",                    // 61
];
const R_MODULE: u64 = bit(0);
const R_FUNC: u64 = bit(1);
const R_CLASS: u64 = bit(2);
const R_LAMBDA: u64 = bit(3);
const R_CALL: u64 = bit(4);
const R_ATTR: u64 = bit(5);
const R_IDENT: u64 = bit(6);
const R_TYPED_PARAM: u64 = bit(7);
const R_TYPED_DEFAULT: u64 = bit(8);
const R_ASSIGN: u64 = bit(9);
const R_FUTURE: u64 = bit(10);
const R_DOTTED: u64 = bit(11);
const R_IMPORT_FROM: u64 = bit(12);
const R_IMPORT: u64 = bit(13);
const R_ALIASED: u64 = bit(14);
const R_RELATIVE: u64 = bit(15);
const R_EXPR_STMT: u64 = bit(16);
const R_BLOCK: u64 = bit(17);
/// rf_base's skipped arguments: a keyword argument, a splat, a comment.
const R_BASE_SKIP: u64 = bit(18) | bit(19) | bit(20) | bit(21);
const R_COMMENT: u64 = bit(21);
const R_STAR_PAT: u64 = bit(22) | bit(23);
const R_POS_SEP: u64 = bit(24);
const R_KW_SEP: u64 = bit(25);
const R_DEFAULT_PARAM: u64 = bit(26);
const R_DECORATED: u64 = bit(27);
const R_DECORATOR: u64 = bit(28);
const R_PAREN: u64 = bit(29);
const R_PAREN_TOKEN: u64 = bit(30) | bit(31);
const R_FOR: u64 = bit(35);
const R_WHILE: u64 = bit(36);
/// rf_condk.
const R_CONDK: u64 = ((1u64 << 50) - 1) & !((1u64 << 32) - 1);
/// rf_literal.
const R_LITERAL: u64 = (((1u64 << 62) - 1) & !((1u64 << 50) - 1)) | bit(46) | bit(47) | bit(48) | bit(49);
const R_DC: u64 = R_FUNC | R_CLASS;
const R_FNL: u64 = R_FUNC | R_LAMBDA;
const R_SCOPE: u64 = R_MODULE | R_FUNC | R_CLASS | R_LAMBDA;
const R_CONDSTOP: u64 = R_CONDK | R_SCOPE;
const R_LOOPSTOP: u64 = R_FOR | R_WHILE | R_SCOPE;
const R_STAR_KIND: u64 = R_KW_SEP | R_STAR_PAT;

/// Field bit indices in `ALL_FIELDS` (`SharedTree::field`) used by python/references' per-file rules.
const RF_NAME: usize = 0;
const RF_LEFT: usize = 1;
const RF_ATTRIBUTE: usize = 3;
const RF_PARAMETERS: usize = 4;
const RF_RETURN_TYPE: usize = 5;
const RF_MODULE_NAME: usize = 8;
const RF_BODY: usize = 9;
const RF_FUNCTION: usize = 10;
const RF_OBJECT: usize = 11;
const RF_TYPE: usize = 12;
const RF_SUPERCLASSES: usize = 13;

/// python.scopes' binding forms (`FORMS`' indexes), and rf_mbind's deletion.
const F_DEF: u8 = 0;
const F_CLASS: u8 = 1;
const F_ASSIGN: u8 = 2;
const F_PARAM: u8 = 3;
const F_IMPORT: u8 = 4;
const F_DEL: u8 = 12;

/// The value of `python.refs` for a batch: its symbols' texts and each document's exits' rows.
#[derive(Default)]
pub struct RefsValue {
    pub syms: Vec<String>,
    pub docs: Vec<DocRefs>,
}

/// Sort and deduplicate a flat array of fixed-width `u32` rows in place, without allocating a pointer table or
/// concatenating into a second `Vec`.
fn sort_dedup_flat(rows: &mut Vec<u32>, w: usize) {
    fn sort_dedup_chunks<const W: usize>(rows: &mut Vec<u32>) {
        let (chunks, rem) = rows.as_chunks_mut::<W>();
        debug_assert!(rem.is_empty());
        chunks.sort_unstable();
        let mut keep = 0usize;
        for i in 0..chunks.len() {
            if keep == 0 || chunks[i] != chunks[keep - 1] {
                if keep != i {
                    chunks[keep] = chunks[i];
                }
                keep += 1;
            }
        }
        rows.truncate(keep * W);
    }
    if w == 0 {
        rows.clear();
        return;
    }
    if rows.is_empty() {
        return;
    }
    match w {
        1 => {
            rows.sort_unstable();
            rows.dedup();
        }
        2 => sort_dedup_chunks::<2>(rows),
        3 => sort_dedup_chunks::<3>(rows),
        4 => sort_dedup_chunks::<4>(rows),
        5 => sort_dedup_chunks::<5>(rows),
        _ => {
            let mut all: Vec<&[u32]> = rows.chunks(w).collect();
            all.sort_unstable();
            all.dedup();
            *rows = all.concat();
        }
    }
}

/// One document's rows of `python.refs`' exits: `rows[e]` exit `e`'s, flat, its columns but `doc` each (a node by
/// local id, a symbol, a number), sorted and each once.
#[derive(Default)]
pub struct DocRefs {
    pub doc: usize,
    /// The document's key, `doc` columns' value (`docof`'s: a guest's file's).
    pub key: i64,
    pub rows: Vec<Vec<u32>>,
    /// rf_file_open(d): its tree has an error.
    pub file_open: bool,
}

impl DocRefs {
    /// Whether exit `e`'s column 0 is the document's key.
    fn keyed(e: usize) -> bool {
        e != X_REFERENCE_DEF
    }
    fn width(e: usize) -> usize {
        REFS_EXITS[e].1.len() - usize::from(Self::keyed(e))
    }
    fn put(&mut self, e: usize, row: &[u32]) {
        debug_assert_eq!(row.len(), Self::width(e));
        self.rows[e].extend_from_slice(row);
    }
    fn finish(&mut self) {
        for (e, rows) in self.rows.iter_mut().enumerate() {
            sort_dedup_flat(rows, Self::width(e));
        }
    }
    fn remap_extra_syms(&mut self, base: u32, map: &[Sym]) {
        for (e, rows) in self.rows.iter_mut().enumerate() {
            let cols = REFS_EXITS[e].1;
            let skip = usize::from(Self::keyed(e));
            let w = Self::width(e);
            if w == 0 || rows.is_empty() {
                continue;
            }
            let mut sym_cols = [0usize; 8];
            let mut nsc = 0usize;
            for (k, &ty) in cols[skip..].iter().enumerate() {
                if ty == "sym" {
                    sym_cols[nsc] = k;
                    nsc += 1;
                }
            }
            if nsc == 0 {
                continue;
            }
            for r in rows.chunks_exact_mut(w) {
                for &k in &sym_cols[..nsc] {
                    if r[k] >= base {
                        r[k] = map[(r[k] - base) as usize];
                    }
                }
            }
        }
    }
}

/// What every document of the batch reads alike: the rows python.refs reads, keyed.
struct RefsIn {
    /// `doc(d, p, m)`: each file key's path and module.
    doc: FxHashMap<i64, (String, String)>,
    unpackaged: FxHashSet<i64>,
    tape_error: FxHashSet<i64>,
    guest_of: FxHashSet<i64>,
    builtin: FxHashSet<String>,
    given: bool,
    include: Vec<crate::code_rule_dsl::text::source::CompiledPathGlob>,
    exclude: Vec<crate::code_rule_dsl::text::source::CompiledPathGlob>,
    /// references_sibling(i, decorator, name, rename, by), by i.
    sibling: Vec<(i64, String, String, String, String)>,
    /// references_field has a row.
    fields: bool,
}

/// `@dot(m, x)`: `x` where `m` is empty, else `m.x`.
pub(super) fn dot(m: &str, x: &str) -> String {
    if m.is_empty() { x.to_owned() } else { format!("{m}.{x}") }
}

/// ASCII Python identifier segment: `[A-Za-z_][A-Za-z0-9_]*`.
fn is_py_ident(s: &str) -> bool {
    let mut bs = s.bytes();
    let Some(first) = bs.next() else { return false };
    (first.is_ascii_alphabetic() || first == b'_') && bs.all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// Exact zero-regex equivalent of `rf_path_module`'s four regex steps on a `.py`/`.pyi` path:
/// strip `.py`/`.pyi`, strip trailing `/__init__`, extract the longest trailing `/`-separated ASCII Python
/// identifier chain, replace `/` with `.`, and drop if equal to `module`.
fn path_module_of(path: &str, module: &str) -> Option<String> {
    let s = path.strip_suffix(".pyi").or_else(|| path.strip_suffix(".py")).unwrap_or(path);
    let s = s.strip_suffix("/__init__").unwrap_or(s);
    let mut start = None;
    let mut end = s.len();
    loop {
        let slash = s[..end].rfind('/');
        let seg_start = slash.map_or(0, |i| i + 1);
        if !is_py_ident(&s[seg_start..end]) {
            break;
        }
        start = Some(seg_start);
        match slash {
            Some(i) => end = i,
            None => break,
        }
    }
    let dotted = s[start?..].replace('/', ".");
    (dotted != module).then_some(dotted)
}

/// Exact zero-regex equivalent of `@trim(@rx_replace(at, "(?s)\\s*[\\[|].*$", ""))`.
fn fast_type_name(at: &str) -> &str {
    let head = match at.find(['[', '|']) {
        Some(i) => at[..i].trim_end(),
        None => at,
    };
    head.trim_matches(' ')
}

/// Exact zero-regex equivalent of `rx.replace(raw, r"(?s)\[.*$", "")` then `rx.replace(s, r"^.*\.", "")` then
/// `.trim_matches(' ')` (preserving single-line `^.*\.` behavior when `raw` contains `\n`).
fn short_base_name(raw: &str) -> &str {
    let s = match raw.find('[') {
        Some(i) => &raw[..i],
        None => raw,
    };
    let first_line = match s.find('\n') {
        Some(i) => &s[..i],
        None => s,
    };
    let tail = match first_line.rfind('.') {
        Some(i) => &s[i + 1..],
        None => s,
    };
    tail.trim_matches(' ')
}

/// Run-local compiled regex cache shared across all chunks and Rayon workers in a run (decision 0442: no
/// process-global state). Avoids re-compiling and determinizing DFAs once per chunk × worker.
#[derive(Default)]
struct SharedRegexes(std::sync::Mutex<FxHashMap<String, Option<Arc<regex::Regex>>>>);

/// The rule language's regex functions (`strings::functions`' `with_regex`): lock-free per-worker front-cache backed by
/// the run's `SharedRegexes`, so each pattern is compiled at most once per run.
#[derive(Default)]
pub(super) struct Regexes(FxHashMap<String, Option<Arc<regex::Regex>>>);

impl Regexes {
    fn get(&mut self, re: &str) -> Option<&regex::Regex> {
        if !self.0.contains_key(re) {
            let shared = crate::code_rule_dsl::logic::profile::shared::<SharedRegexes>();
            let compiled = {
                let guard = shared.0.lock().unwrap_or_else(|p| p.into_inner());
                guard.get(re).cloned()
            };
            let compiled = match compiled {
                Some(hit) => hit,
                None => {
                    let built = regex::Regex::new(re).ok().map(Arc::new);
                    let mut guard = shared.0.lock().unwrap_or_else(|p| p.into_inner());
                    guard.entry(re.to_owned()).or_insert_with(|| built.clone()).clone()
                }
            };
            self.0.insert(re.to_owned(), compiled);
        }
        self.0.get(re).and_then(|o| o.as_deref())
    }
    /// `@rx_matches(s, re) = 1`.
    fn matches(&mut self, s: &str, re: &str) -> bool {
        self.get(re).is_some_and(|r| r.is_match(s))
    }
    /// `@rx_replace(s, re, by)` (`@replace_all` too).
    pub(super) fn replace(&mut self, s: &str, re: &str, by: &str) -> Option<String> {
        self.get(re).map(|r| r.replace_all(s, by).into_owned())
    }
}

/// `@substr(s, start, n)` and `@strlen(s)` of the rule language: by characters.
pub(super) fn substr(s: &str, start: usize, n: usize) -> String {
    s.chars().skip(start).take(n).collect()
}
pub(super) fn strlen(s: &str) -> usize {
    s.chars().count()
}

impl Executor for Refs {
    fn name(&self) -> &'static str {
        "python.refs"
    }
    fn version(&self) -> u32 {
        1
    }
    fn relations(&self) -> &'static [(&'static str, u64)] {
        REFS_RELATIONS
    }
    fn exits(&self) -> &'static [(&'static str, &'static [&'static str])] {
        REFS_EXITS
    }
    fn reads(&self) -> &'static [&'static str] {
        &["doc", "guest_of", "builtin", "unpackaged", "tape_error", "references_given", "references_include", "references_exclude", "references_sibling", "references_field"]
    }
    fn tape(&self) -> &'static [&'static str] {
        &["kind"]
    }
    fn boundary(&self) -> &'static [&'static str] {
        BOUNDARY
    }
    fn calls(&self) -> &'static [&'static str] {
        &["python.scopes"]
    }
    fn run(&self, call: &ExecCall<'_>) -> Result<Arc<dyn Any + Send + Sync>, String> {
        REFS_RUNS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let batch = call.batch();
        let mut span = None;
        let mut phase = |name: &'static str| {
            span = None;
            span = Some(crate::code_rule_dsl::logic::profile::span(|| format!("python.refs: {name}")));
        };
        phase("python.scopes");
        let scopes = call.value::<Value>("python.scopes")?.ok_or("python.refs: python.scopes' value is of another type")?;
        phase("rows read");
        // Each read's rows, its symbol columns' texts asked once for all.
        let read = |name: &str, width: usize| -> Vec<Vec<i64>> {
            call.read_opt(name).map_or_else(Vec::new, |r| (0..r.len()).map(|i| (0..width).map(|c| r.value(i, c)).collect()).collect())
        };
        let doc = read("doc", 3);
        let builtin = read("builtin", 1);
        let include = read("references_include", 1);
        let exclude = read("references_exclude", 1);
        let sibling = read("references_sibling", 5);
        let mut atoms: Vec<i64> = Vec::new();
        atoms.extend(doc.iter().flat_map(|r| [r[1], r[2]]));
        atoms.extend(builtin.iter().map(|r| r[0]));
        atoms.extend(include.iter().chain(&exclude).map(|r| r[0]));
        atoms.extend(sibling.iter().flat_map(|r| [r[1], r[2], r[3], r[4]]));
        atoms.sort_unstable();
        atoms.dedup();
        let texts = (call.call.texts)(&atoms)?;
        let text: FxHashMap<i64, &str> = atoms.iter().copied().zip(texts.iter().map(String::as_str)).collect();
        let t = |a: i64| text.get(&a).copied().unwrap_or("").to_owned();
        let mut sib: Vec<(i64, String, String, String, String)> = sibling.iter().map(|r| (r[0], t(r[1]), t(r[2]), t(r[3]), t(r[4]))).collect();
        sib.sort();
        let ctx = RefsIn {
            doc: doc.iter().map(|r| (r[0], (t(r[1]), t(r[2])))).collect(),
            unpackaged: read("unpackaged", 1).iter().map(|r| r[0]).collect(),
            tape_error: read("tape_error", 1).iter().map(|r| r[0]).collect(),
            guest_of: read("guest_of", 2).iter().map(|r| r[0]).collect(),
            builtin: builtin.iter().map(|r| t(r[0])).collect(),
            given: read("references_given", 1).iter().any(|r| r[0] == 1),
            include: include.iter().filter_map(|r| crate::code_rule_dsl::text::source::compile_path_glob(&t(r[0]))).collect(),
            exclude: exclude.iter().filter_map(|r| crate::code_rule_dsl::text::source::compile_path_glob(&t(r[0]))).collect(),
            sibling: sib,
            fields: !read("references_field", 2).is_empty(),
        };
        phase("documents");
        let base_len = scopes.syms.len() as u32;
        let mut base_of: FxHashMap<&str, Sym> = FxHashMap::default();
        base_of.reserve(scopes.syms.len());
        for (i, s) in scopes.syms.iter().enumerate() {
            base_of.insert(s.as_str(), i as Sym);
        }
        let mut all_syms: Vec<String> = scopes.syms.clone();
        let mut docs: Vec<DocRefs> = Vec::with_capacity(scopes.docs.len());
        // Take ownership of `SharedTree`s handed off by `python.scopes` so each tree is dropped immediately after
        // `refs_document` finishes (nothing retained in `static HELD`). If `python.scopes` ran standalone first,
        // fall back to reading each document once on the fly via the same SIMD sweep and dropping it right away.
        let taken = scopes.trees.lock().unwrap_or_else(|p| p.into_inner()).take();
        if scopes.docs.len() >= 4 {
            use rayon::prelude::*;
            let shards: Vec<(Vec<(usize, DocRefs)>, Vec<String>)> = crate::code_rule_dsl::logic::profile::on_cores(|| match taken {
                Some(trees) => trees
                    .into_par_iter()
                    .enumerate()
                    .carried()
                    .fold(
                        || (Vec::new(), RefInterner::new(&scopes.syms, &base_of), Regexes::default()),
                        |(mut acc, mut local, mut rx), (idx, st)| {
                            let s1 = &scopes.docs[idx];
                            let p = &batch.docs[s1.doc];
                            let key = i64::from(batch.file(s1.doc));
                            let tree = Tree::for_refs(p, &st);
                            let mut out = DocRefs { doc: s1.doc, key, rows: vec![Vec::new(); REFS_EXITS.len()], file_open: false };
                            refs_document(&tree, s1, &scopes.syms, &ctx, &mut local, &mut rx, &mut out);
                            out.finish();
                            acc.push((idx, out));
                            (acc, local, rx)
                        },
                    )
                    .map(|(acc, local, _)| (acc, local.extra.syms))
                    .collect(),
                None => scopes
                    .docs
                    .par_iter()
                    .enumerate()
                    .carried()
                    .fold(
                        || (Vec::new(), RefInterner::new(&scopes.syms, &base_of), UnifiedNames::new(true), Regexes::default()),
                        |(mut acc, mut local, mut names, mut rx), (idx, s1)| {
                            let p = &batch.docs[s1.doc];
                            let key = i64::from(batch.file(s1.doc));
                            let st = SharedTree::read(p, &mut names);
                            let tree = Tree::for_refs(p, &st);
                            let mut out = DocRefs { doc: s1.doc, key, rows: vec![Vec::new(); REFS_EXITS.len()], file_open: false };
                            refs_document(&tree, s1, &scopes.syms, &ctx, &mut local, &mut rx, &mut out);
                            out.finish();
                            acc.push((idx, out));
                            (acc, local, names, rx)
                        },
                    )
                    .map(|(acc, local, _, _)| (acc, local.extra.syms))
                    .collect(),
            });
            let mut extra_merged = Interner::default();
            let mut shard_maps: Vec<Vec<Sym>> = Vec::with_capacity(shards.len());
            let mut shard_docs: Vec<Vec<(usize, DocRefs)>> = Vec::with_capacity(shards.len());
            for (acc, extra_syms) in shards {
                let map: Vec<Sym> = extra_syms.iter().map(|s| base_len + extra_merged.sym(s)).collect();
                shard_maps.push(map);
                shard_docs.push(acc);
            }
            all_syms.extend(extra_merged.syms);
            crate::code_rule_dsl::logic::profile::on_cores(|| {
                shard_docs.par_iter_mut().enumerate().carried().for_each(|(i, acc)| {
                    let map = &shard_maps[i];
                    if map.is_empty() {
                        return;
                    }
                    for (_, out) in acc.iter_mut() {
                        out.remap_extra_syms(base_len, map);
                    }
                });
            });
            let mut ordered: Vec<Option<DocRefs>> = (0..scopes.docs.len()).map(|_| None).collect();
            for acc in shard_docs {
                for (idx, out) in acc {
                    ordered[idx] = Some(out);
                }
            }
            for item in ordered {
                if let Some(out) = item {
                    docs.push(out);
                }
            }
        } else {
            let mut syms = RefInterner::new(&scopes.syms, &base_of);
            let mut rx = Regexes::default();
            match taken {
                Some(trees) => {
                    for (s1, st) in scopes.docs.iter().zip(trees) {
                        let p = &batch.docs[s1.doc];
                        let key = i64::from(batch.file(s1.doc));
                        let tree = Tree::for_refs(p, &st);
                        let mut out = DocRefs { doc: s1.doc, key, rows: vec![Vec::new(); REFS_EXITS.len()], file_open: false };
                        refs_document(&tree, s1, &scopes.syms, &ctx, &mut syms, &mut rx, &mut out);
                        out.finish();
                        docs.push(out);
                    }
                }
                None => {
                    let mut names = UnifiedNames::new(true);
                    for s1 in &scopes.docs {
                        let p = &batch.docs[s1.doc];
                        let key = i64::from(batch.file(s1.doc));
                        let st = SharedTree::read(p, &mut names);
                        let tree = Tree::for_refs(p, &st);
                        let mut out = DocRefs { doc: s1.doc, key, rows: vec![Vec::new(); REFS_EXITS.len()], file_open: false };
                        refs_document(&tree, s1, &scopes.syms, &ctx, &mut syms, &mut rx, &mut out);
                        out.finish();
                        docs.push(out);
                    }
                }
            }
            all_syms.extend(syms.extra.syms);
        }
        let v = RefsValue { syms: all_syms, docs };
        drop(span);
        Ok(Arc::new(v))
    }
    fn rows(&self, batch: &Batch, value: &(dyn Any + Send + Sync), exit: usize, out: &mut FormRows) -> Result<(), String> {
        let v = value.downcast_ref::<RefsValue>().ok_or("python.refs: a value of another executor")?;
        if exit >= REFS_EXITS.len() {
            return Err(format!("python.refs: no exit {exit}"));
        }
        if exit == X_FILE_OPEN {
            for d in v.docs.iter().filter(|d| d.file_open) {
                out.push(&[d.key]);
            }
            return Ok(());
        }
        refs_rows(batch, &v.syms, v.docs.iter().map(|d| (d, d.rows[exit].as_slice())), exit, out);
        Ok(())
    }
}

/// Exit `x`'s rows (`REFS_EXITS`' index), each document's given flat as `DocRefs::rows`, into `out`: its key in a keyed
/// exit's column 0, its nodes in the batch, its symbols as texts (each once).
fn refs_rows<'a>(batch: &Batch, syms: &[String], docs: impl Iterator<Item = (&'a DocRefs, &'a [u32])>, x: usize, out: &mut FormRows) {
    let cols = REFS_EXITS[x].1;
    let w = DocRefs::width(x);
    let mut texts: Vec<Option<i64>> = vec![None; syms.len()];
    let mut row: Vec<i64> = vec![0; cols.len()];
    for (d, rows) in docs {
        let p = &batch.docs[d.doc];
        for r in rows.chunks(w) {
            let mut k = 0;
            for (c, ty) in cols.iter().enumerate() {
                row[c] = if c == 0 && DocRefs::keyed(x) {
                    d.key
                } else {
                    let y = r[k];
                    k += 1;
                    match *ty {
                        "node" => p.global(y),
                        "int" => i64::from(y),
                        _ => *texts[y as usize].get_or_insert_with(|| out.text(syms[y as usize].clone())),
                    }
                };
            }
            out.push(&row);
        }
    }
}

/// One document's part of python/references and python/references-defs, its exits' rows into `out`: each relation as
/// its rules state it, over the tape (`t`), python.scopes' rows (`s1`, its symbols mapped by `of1`), and the batch's
/// read rows (`ctx`).
#[allow(clippy::too_many_lines, clippy::too_many_arguments)]
fn refs_document(t: &Tree, s1: &DocScopes, s1_syms: &[String], ctx: &RefsIn, syms: &mut RefInterner<'_>, rx: &mut Regexes, out: &mut DocRefs) {
    let n = t.len();
    let all = || 0..n as u32;
    let cell = |l: u32| t.cell(l);
    let start = |l: u32| t.start(l);
    out.file_open = ctx.tape_error.contains(&out.key);
    // ---- references-defs: the document's module (rf_pydoc, rf_scope_out, rf_module), its path's (rf_path_module).
    let Some((path, doc_module)) = ctx.doc.get(&out.key) else { return };
    let scoped = !ctx.given || (ctx.include.iter().any(|g| g.is_match(path)) && !ctx.exclude.iter().any(|g| g.is_match(path)));
    if !(path.ends_with(".py") || path.ends_with(".pyi")) || !scoped {
        return;
    }
    let unpackaged = ctx.unpackaged.contains(&out.key);
    let module: String = if unpackaged {
        let base = path.rsplit_once('/').map_or(path.as_str(), |(_, b)| b);
        let m = base.rsplit_once('.').map_or(base, |(stem, _)| stem);
        if m.is_empty() {
            return;
        }
        m.to_owned()
    } else {
        doc_module.clone()
    };
    let path_module: Option<String> = path_module_of(path, &module);
    let empty = syms.sym("");
    let m_sym = syms.sym(&module);
    let pm_sym = path_module.as_deref().map(|a| syms.sym(a));
    // rf_doc_name, rf_module_name.
    let mut doc_names: Vec<Sym> = vec![m_sym];
    doc_names.extend(pm_sym);
    for &d in &doc_names {
        out.put(X_DOC_NAME, &[d]);
    }
    let member_names: Vec<Sym> = doc_names.iter().copied().filter(|&d| d != empty).collect();
    for &d in &member_names {
        out.put(X_MODULE_NAME, &[d]);
    }
    // rf_spelled(d, q, a): q spelled with the path's module.
    let spelled = |q: &str| -> Option<String> {
        let a = path_module.as_deref()?;
        if module.is_empty() {
            return None;
        }
        if q == module {
            return Some(a.to_owned());
        }
        q.strip_prefix(module.as_str()).and_then(|rest| rest.strip_prefix('.')).map(|rest| format!("{a}.{rest}"))
    };
    // One fused preorder pass for all ancestor/context arrays used below.
    let mut near_dc = vec![NONE; n];
    let mut near_f = vec![NONE; n];
    let mut fchild = vec![NONE; n];
    let mut near_fnl = vec![NONE; n];
    let mut near_cs = vec![NONE; n];
    let mut near_ls = vec![NONE; n];
    let mut near_scope = vec![NONE; n];
    let mut in_annot = vec![false; n];
    for l in 0..n {
        let par = t.par[l];
        let l32 = l as u32;
        if par != NONE {
            let pi = par as usize;
            let pm = t.mask[pi];
            near_dc[l] = if pm & R_DC != 0 { par } else { near_dc[pi] };
            if pm & R_FUNC != 0 {
                near_f[l] = par;
                fchild[l] = l32;
            } else {
                near_f[l] = near_f[pi];
                fchild[l] = fchild[pi];
            }
            near_fnl[l] = if pm & R_FNL != 0 { par } else { near_fnl[pi] };
            near_cs[l] = if pm & R_CONDSTOP != 0 { par } else { near_cs[pi] };
            near_ls[l] = if pm & R_LOOPSTOP != 0 { par } else { near_ls[pi] };
            near_scope[l] = if pm & R_SCOPE != 0 { par } else { near_scope[pi] };
            let annot = (t.hangs(l32, RF_TYPE) && pm & (R_TYPED_PARAM | R_TYPED_DEFAULT | R_ASSIGN) != 0)
                || (t.hangs(l32, RF_RETURN_TYPE) && pm & R_FUNC != 0);
            in_annot[l] = annot || in_annot[pi];
        }
    }
    // rf_def, rf_qn (rf_nested), rf_sym, reference_def.
    let mut def_name: Vec<Option<Sym>> = vec![None; n];
    let mut defs: Vec<u32> = Vec::new();
    for l in all() {
        if t.is(l, R_DC)
            && let Some(nm) = t.child_by(l, RF_NAME).next()
        {
            def_name[l as usize] = Some(syms.sym(t.text(nm)));
            defs.push(l);
        }
    }
    let is_class = |l: u32| def_name[l as usize].is_some() && t.is(l, R_CLASS);
    let is_function = |l: u32| def_name[l as usize].is_some() && t.is(l, R_FUNC);
    let mut qn: Vec<Option<Sym>> = vec![None; n];
    for &f in &defs {
        let x = syms.get(def_name[f as usize].unwrap_or_default()).to_owned();
        let s = near_dc[f as usize];
        let q = if s == NONE {
            Some(dot(&module, &x))
        } else {
            qn[s as usize].map(|ps| {
                let p = syms.get(ps);
                if t.is(s, R_CLASS) { format!("{p}.{x}") } else { format!("{p}.<locals>.{x}") }
            })
        };
        qn[f as usize] = q.map(|q| syms.sym(&q));
    }
    let mut by_qn: FxHashMap<Sym, Vec<u32>> = FxHashMap::default();
    for &f in &defs {
        if let Some(q) = qn[f as usize] {
            by_qn.entry(q).or_default().push(f);
        }
    }
    let mut sym: Vec<Option<Sym>> = vec![None; n];
    for (&q, fs) in &by_qn {
        for &f in fs {
            let u = start(f);
            let k = fs.iter().filter(|&&g| start(g) < u).count();
            let s = format!("{path}:{}#{k}", syms.get(q));
            sym[f as usize] = Some(syms.sym(&s));
        }
    }
    for &f in &defs {
        if let Some(s) = sym[f as usize] {
            out.put(X_REFERENCE_DEF, &[f, s]);
            if out.file_open {
                out.put(X_SYM_OPEN, &[s]);
            }
        }
    }
    // ---- python.scopes' rows, by node and by scope and name.
    // `RefInterner` shares `scopes.syms` as IDs `0..base_len`, so every `s1` `Sym` is already valid with zero hashing.
    let mut nref: Vec<Option<Sym>> = vec![None; n];
    for &(l, x) in &s1.nameref {
        nref[l as usize] = Some(x);
    }
    let mut bind_only = vec![false; n];
    for &l in &s1.bind_only {
        bind_only[l as usize] = true;
    }
    let mut deleted = vec![false; n];
    for &(_, l) in &s1.del_unbinds {
        deleted[l as usize] = true;
    }
    // `s1.look` is already sorted by `l`: pack into one flat buffer + `(start, end)` span array instead of a HashMap of Vecs.
    let mut look_buf: Vec<(Sym, u32)> = Vec::with_capacity(s1.look.len());
    let mut look_span: Vec<(u32, u32)> = vec![(0, 0); n];
    {
        let mut idx = 0;
        while idx < s1.look.len() {
            let l = s1.look[idx].0;
            let a = look_buf.len() as u32;
            while idx < s1.look.len() && s1.look[idx].0 == l {
                look_buf.push((s1.look[idx].1, s1.look[idx].2));
                idx += 1;
            }
            look_span[l as usize] = (a, look_buf.len() as u32);
        }
    }
    let look_slice = |l: u32| -> &[(Sym, u32)] {
        let (a, b) = look_span[l as usize];
        &look_buf[a as usize..b as usize]
    };
    let mut params: FxHashMap<(u32, Sym), OneOrMore<u32>> = FxHashMap::default();
    for &(f, x, i) in &s1.param {
        map_push(&mut params, (f, x), i);
    }
    let mut defn: FxHashMap<(u32, Sym), OneOrMore<u32>> = FxHashMap::default();
    for &(s, x, f) in &s1.defn {
        map_push(&mut defn, (s, x), f);
    }
    let mut asg: FxHashMap<(u32, Sym), OneOrMore<(u32, u32)>> = FxHashMap::default();
    let mut asg_value: FxHashMap<u32, OneOrMore<u32>> = FxHashMap::default();
    for &(s, x, r, a) in &s1.asg {
        map_push(&mut asg, (s, x), (r, a));
        map_push(&mut asg_value, a, r);
    }
    let mut binding: FxHashMap<(u32, Sym), OneOrMore<(u32, u8)>> = FxHashMap::default();
    for &(s, x, site, form) in &s1.binding {
        map_push(&mut binding, (s, x), (site, form));
    }
    let del_sites: Vec<(u32, Sym, u32)> = s1.del_site.iter().map(|&(s, l, st)| (s, syms.sym(t.text(l)), st)).collect();
    let mut tp_ref = vec![false; n];
    for &(l, _) in &s1.tp_ref {
        tp_ref[l as usize] = true;
    }
    let mut param_list: FxHashMap<u32, OneOrMore<u32>> = FxHashMap::default();
    for &(f, ps) in &s1.param_list {
        map_push(&mut param_list, f, ps);
    }
    let text_sym = |syms: &mut RefInterner<'_>, l: u32| syms.sym(t.text(l));
    let builtin = |syms: &RefInterner<'_>, x: Sym| ctx.builtin.contains(syms.get(x));
    // ---- where a node's reference belongs: rf_site, rf_in_body, rf_fn_in, rf_top, rf_owner, rf_owner_class.
    let read = |l: u32| nref[l as usize].is_some() && !bind_only[l as usize] && !deleted[l as usize] && !ctx.guest_of.contains(&cell(l));
    let object = |l: u32| t.hangs(l, RF_OBJECT) && t.is(t.par[l as usize], R_ATTR);
    let site = |l: u32| {
        t.is(l, R_CALL)
            || (t.is(l, R_ATTR) && t.child_by(l, RF_OBJECT).any(|o| t.is(o, R_IDENT)) && !t.hangs(l, RF_FUNCTION))
            || (t.is(l, R_IDENT) && !t.hangs(l, RF_FUNCTION) && read(l) && !object(l))
    };
    let in_body = |l: u32| near_f[l as usize] != NONE && t.hangs(fchild[l as usize], RF_BODY);
    let mut fn_in = vec![NONE; n];
    let mut top = vec![NONE; n];
    for l in all() {
        if !is_function(l) {
            continue;
        }
        let h0 = near_f[l as usize];
        if h0 != NONE {
            fn_in[l as usize] = if in_body(l) { h0 } else { fn_in[h0 as usize] };
        }
        top[l as usize] = if fn_in[l as usize] == NONE { l } else { top[fn_in[l as usize] as usize] };
    }
    let owner = |l: u32| -> u32 {
        let g0 = near_f[l as usize];
        let g = if in_body(l) { g0 } else if g0 != NONE { fn_in[g0 as usize] } else { NONE };
        if g != NONE && is_function(g) { top[g as usize] } else { NONE }
    };
    let owner_class = |tt: u32| -> Option<Sym> {
        let c = near_dc[tt as usize];
        (top[tt as usize] == tt && t.is(c, R_CLASS)).then(|| qn[c as usize]).flatten()
    };
    // rf_expr(n, e, t), rf_head.
    let mut expr: Vec<(u32, u32, u32)> = Vec::new();
    for l in all() {
        if !site(l) {
            continue;
        }
        let tt = owner(l);
        if tt == NONE {
            continue;
        }
        if t.is(l, R_CALL) {
            expr.extend(t.child_by(l, RF_FUNCTION).map(|e| (l, e, tt)));
        } else {
            expr.push((l, l, tt));
        }
    }
    let mut head = vec![false; n];
    for &(_, e, _) in &expr {
        if t.is(e, R_IDENT) {
            head[e as usize] = true;
        }
        if t.is(e, R_ATTR) {
            for o in t.child_by(e, RF_OBJECT).filter(|&o| t.is(o, R_IDENT)) {
                head[o as usize] = true;
            }
        }
    }
    // ---- the module's bindings: rf_mbind (rf_bscope, rf_from_function), rf_cond, rf_mlast, rf_mlive, rf_mlatest.
    let from_function = |m: u32, site: u32| {
        let f = near_fnl[site as usize];
        f != NONE && t.within(f, m)
    };
    let mut mbind: FxHashMap<(u32, Sym), Vec<(u32, u8)>> = FxHashMap::default();
    for &(s, x, site, form) in &s1.binding {
        if t.is(s, R_MODULE | R_CLASS) && !from_function(s, site) {
            mbind.entry((s, x)).or_default().push((site, form));
        }
    }
    for &(s, x, st) in &del_sites {
        if t.is(s, R_MODULE | R_CLASS) && !from_function(s, st) {
            mbind.entry((s, x)).or_default().push((st, F_DEL));
        }
    }
    struct MInfo {
        latest: Vec<(u32, u8)>,
        last: Vec<u32>,
        live: Vec<(u32, u8)>,
        live_other: bool,
    }
    let mut minfo: FxHashMap<(u32, Sym), MInfo> = FxHashMap::default();
    for (&k, sites) in &mut mbind {
        sites.sort_unstable();
        sites.dedup();
        let at = sites.iter().map(|&(s, _)| start(s)).max().unwrap_or(0);
        let latest: Vec<(u32, u8)> = sites.iter().copied().filter(|&(s, _)| start(s) == at).collect();
        let reset = sites.iter().filter(|&&(s, _)| !t.is(near_cs[s as usize], R_CONDK)).map(|&(s, _)| start(s)).max();
        let mut last: Vec<u32> = sites.iter().filter(|&&(s, _)| reset.is_none_or(|r| start(s) >= r)).map(|&(s, _)| s).collect();
        last.dedup();
        let live: Vec<(u32, u8)> = sites.iter().copied().filter(|&(s, f)| f != F_DEL && last.contains(&s)).collect();
        let live_other = live.iter().any(|&(_, f)| f != F_DEF && f != F_CLASS);
        minfo.insert(k, MInfo { latest, last, live, live_other });
    }
    // ---- rf_annot, rf_in_annot, rf_future, rf_annot_head, rf_forward; rf_bind.
    let future = path.ends_with(".pyi")
        || all().filter(|&i| t.is(i, R_FUTURE)).any(|i| {
            let end_i = t.end[i as usize];
            ((i + 1)..n as u32)
                .take_while(|&l| t.x[l as usize] < end_i)
                .any(|l| t.is(l, R_DOTTED) && t.text(l) == "annotations")
        });
    let modules: Vec<u32> = all().filter(|&m| t.is(m, R_MODULE)).collect();
    let mut forward: FxHashMap<u32, Vec<(Sym, u32)>> = FxHashMap::default();
    if future {
        for i in all() {
            if !(in_annot[i as usize] && head[i as usize]) {
                continue;
            }
            let x = text_sym(syms, i);
            for &m in &modules {
                if minfo.get(&(m, x)).is_some_and(|mi| mi.latest.iter().any(|&(_, f)| f != F_DEL)) {
                    forward.entry(i).or_default().push((x, m));
                }
            }
        }
    }
    let bind = |i: u32| -> &[(Sym, u32)] {
        if !head[i as usize] {
            return &[];
        }
        match forward.get(&i) {
            Some(f) => f,
            None => look_slice(i),
        }
    };
    let has_param = |s: u32, x: Sym| params.contains_key(&(s, x));
    // ---- rf_dead_import, rf_import_target.
    let dead = |i: u32| t.is(i, R_IMPORT_FROM) && unpackaged && t.child_by(i, RF_MODULE_NAME).any(|r| t.is(r, R_RELATIVE));
    // Document-local index of python/imports' import_alias(i, a, m, y, l) by alias node a: avoids batch-wide string
    // cloning and per-node ancestor walks (imports() only emits direct children a of statement i).
    let mut alias_by_node: FxHashMap<u32, OneOrMore<(u32, Sym, Sym, Sym)>> = FxHashMap::default();
    for &(i, a, m, y, l) in &s1.import_alias {
        map_push(&mut alias_by_node, a, (i, m, y, l));
    }
    let aliases = |a: u32| -> &[(u32, Sym, Sym, Sym)] {
        alias_by_node.get(&a).map_or(&[], OneOrMore::as_slice)
    };
    let mut target_memo: FxHashMap<u32, Vec<Sym>> = FxHashMap::default();
    let mut import_target = |syms: &mut RefInterner<'_>, a: u32| -> Vec<Sym> {
        if let Some(q) = target_memo.get(&a) {
            return q.clone();
        }
        let mut q: Vec<Sym> = Vec::new();
        for &(i, m, y, l) in aliases(a) {
            let ms = &s1_syms[m as usize];
            let ys = &s1_syms[y as usize];
            if t.is(i, R_IMPORT_FROM) && !dead(i) {
                q.push(syms.sym(&dot(ms, ys)));
            }
            if t.is(i, R_IMPORT) && ys.is_empty() && t.is(a, R_DOTTED) {
                q.push(l);
            }
            if t.is(i, R_IMPORT) && ys.is_empty() && t.is(a, R_ALIASED) {
                q.push(m);
            }
        }
        q.sort_unstable();
        q.dedup();
        target_memo.insert(a, q.clone());
        q
    };
    // ---- a function's or class's bindings a read sees: rf_fn_at, rf_fn_read, rf_crossing, rf_fn_seen, rf_fn_follows.
    let mut fn_at: FxHashMap<(u32, Sym), Vec<(u32, u32)>> = FxHashMap::default();
    for (&(s, x), sites) in &binding {
        if !t.is(s, R_MODULE) {
            fn_at.entry((s, x)).or_default().extend(sites.iter().map(|&(site, _)| (site, start(site))));
        }
    }
    for &(s, x, st) in &del_sites {
        if !t.is(s, R_MODULE) {
            fn_at.entry((s, x)).or_default().push((st, start(st)));
        }
    }
    for v in fn_at.values_mut() {
        v.sort_unstable();
        v.dedup();
    }
    let crossing = |i: u32, s: u32| {
        let f = near_fnl[i as usize];
        f != NONE && f != s && t.within(f, s)
    };
    // rf_fn_seen(i, s, x, site) with rf_fn_follows, for each read i of a function or class scope s.
    let seen_of = |i: u32| -> Vec<(u32, Sym, u32, bool)> {
        let r = start(i);
        let reads: Vec<(Sym, u32)> = bind(i).iter().copied().filter(|&(_, s)| !t.is(s, R_MODULE)).collect();
        let mut us: Vec<u32> = Vec::new();
        for &(x, s) in &reads {
            let at = fn_at.get(&(s, x)).map_or(&[][..], Vec::as_slice);
            let u = if crossing(i, s) { at.iter().map(|&(_, u)| u).max() } else { at.iter().map(|&(_, u)| u).filter(|&u| u < r).max() };
            us.extend(u);
        }
        let mut out = Vec::new();
        for &(x, s) in &reads {
            let at = fn_at.get(&(s, x)).map_or(&[][..], Vec::as_slice);
            let k = at.len();
            let last_u = at.iter().map(|&(_, u)| u).max();
            for &(site, u) in at {
                if !us.contains(&u) {
                    continue;
                }
                let fcond = t.is(near_cs[site as usize], R_CONDK);
                let in_loop = t.is(near_ls[i as usize], R_FOR | R_WHILE);
                let follows = k == 1 || (k > 1 && !fcond && (crossing(i, s) || !in_loop || Some(u) == last_u));
                out.push((s, x, site, follows));
            }
        }
        out
    };
    let rebound = |s: u32, x: Sym, f: u32| -> bool {
        let a = start(f);
        !t.is(s, R_MODULE) && (binding.get(&(s, x)).is_some_and(|b| b.iter().any(|&(b, _)| start(b) > a)) || del_sites.iter().any(|&(ds, dx, st)| ds == s && dx == x && start(st) > a))
    };
    // ---- rf_names(i, q): what head name i denotes.
    let mut names_memo: FxHashMap<u32, Vec<Sym>> = FxHashMap::default();
    let mut names = |syms: &mut RefInterner<'_>, i: u32| -> Vec<Sym> {
        if let Some(q) = names_memo.get(&i) {
            return q.clone();
        }
        let mut q: Vec<Sym> = Vec::new();
        for &(x, m) in bind(i) {
            if !t.is(m, R_MODULE) {
                continue;
            }
            let Some(mi) = minfo.get(&(m, x)) else { continue };
            let live_n = mi.live.len();
            if live_n == 1 {
                for &(site, f) in &mi.latest {
                    if f == F_IMPORT {
                        q.extend(import_target(syms, site));
                    }
                }
            }
            if live_n >= 1 && !mi.live_other {
                q.extend(mi.latest.iter().filter(|&&(_, f)| f == F_DEF || f == F_CLASS).filter_map(|&(site, _)| qn[site as usize]));
            }
            if live_n > 1 && mi.live_other && mi.latest.iter().any(|&(_, f)| f != F_ASSIGN) && !module.is_empty() {
                let xs = syms.get(x).to_owned();
                q.push(syms.sym(&dot(&module, &xs)));
            }
        }
        for (s, x, site, follows) in seen_of(i) {
            if defn.get(&(s, x)).is_some_and(|fs| fs.as_slice().contains(&site)) && !rebound(s, x, site)
                && let Some(qf) = qn[site as usize]
            {
                q.push(qf);
            }
            if follows && binding.get(&(s, x)).is_some_and(|b| b.as_slice().contains(&(site, F_IMPORT))) {
                q.extend(import_target(syms, site));
            }
        }
        q.sort_unstable();
        q.dedup();
        names_memo.insert(i, q.clone());
        q
    };
    // ---- rf_local, rf_builtin, rf_named, rf_resolved; rf_ref's forms.
    let local = |i: u32, tt: u32| -> bool {
        let b = bind(i);
        b.iter().any(|&(x, s)| !t.is(s, R_MODULE) && !defn.contains_key(&(s, x)) && !has_param(s, x))
            || b.iter().any(|&(x, s)| s == tt && has_param(s, x))
            || b.iter().any(|&(x, s)| !t.is(s, R_MODULE) && has_param(s, x) && asg.get(&(s, x)).is_some_and(|v| v.iter().any(|&(_, a)| cell(a) < cell(i) && !t.within(i, a))))
            || b.iter().any(|&(x, s)| t.is(s, R_LAMBDA) && has_param(s, x) && near_f[s as usize] == tt)
            || (tp_ref[i as usize] && !forward.contains_key(&i))
    };
    const AFTER_310: &[&str] = &["BaseExceptionGroup", "ExceptionGroup", "PythonFinalizationError"];
    let mut named: Vec<(u32, u32)> = Vec::new();
    for &(nn, e, tt) in &expr {
        if !t.is(e, R_IDENT) {
            continue;
        }
        if t.is(nn, R_CALL) {
            named.push((e, tt));
        } else if nn == e && !local(e, tt) {
            let x = t.text(e);
            let built = ctx.builtin.contains(x) && !AFTER_310.contains(&x) && nref[e as usize].is_some_and(|r| syms.get(r) == x);
            if !built {
                named.push((e, tt));
            }
        }
    }
    named.sort_unstable();
    named.dedup();
    let f_bare = syms.sym("bare");
    let f_unq = syms.sym("unq");
    let f_name = syms.sym("name");
    let f_self = syms.sym("self");
    let f_field = syms.sym("field");
    let f_super = syms.sym("super");
    let f_type = syms.sym("type");
    let mut refs: Vec<(u32, [Sym; 4])> = Vec::new();
    let mut unq_bare: FxHashSet<(u32, Sym, Sym)> = FxHashSet::default();
    for &(e, tt) in &named {
        let x = text_sym(syms, e);
        let qs = names(syms, e);
        match owner_class(tt) {
            None => {
                if !module.is_empty() {
                    if qs.is_empty() {
                        refs.push((tt, [f_bare, m_sym, x, empty]));
                    }
                    refs.extend(qs.iter().map(|&q| (tt, [f_bare, m_sym, x, q])));
                } else {
                    refs.extend(qs.iter().map(|&q| (tt, [f_name, q, empty, empty])));
                }
            }
            Some(c) => {
                if qs.is_empty() {
                    refs.push((tt, [f_unq, c, x, empty]));
                }
                refs.extend(qs.iter().map(|&q| (tt, [f_unq, c, x, q])));
                unq_bare.insert((tt, c, x));
            }
        }
    }
    // rf_attr, rf_selfish, and the attribute forms.
    let selfish = |syms: &RefInterner<'_>, o: u32| nref[o as usize].is_some_and(|r| matches!(syms.get(r), "self" | "cls"));
    let mut param_site_memo: FxHashMap<u32, Vec<u32>> = FxHashMap::default();
    let param_site = |o: u32| -> Vec<u32> {
        let mut ps_out = Vec::new();
        for &(x, s) in bind(o) {
            for &i in params.get(&(s, x)).map_or(&[][..], OneOrMore::as_slice) {
                for ps in t.child_by(s, RF_PARAMETERS) {
                    ps_out.extend(t.child_at(ps, i));
                }
            }
        }
        ps_out
    };
    let param_splat = |p: u32| {
        t.children(p).iter().any(|&c| t.is(c, R_STAR_PAT)) || {
            let ps = t.par[p as usize];
            ps != NONE && t.hangs(ps, RF_PARAMETERS) && t.children(ps).iter().any(|&s| t.idx[s as usize] > t.idx[p as usize] && t.is(s, R_POS_SEP))
        }
    };
    for &(_, e, tt) in &expr {
        if !t.is(e, R_ATTR) {
            continue;
        }
        let oc = owner_class(tt);
        for o in t.child_by(e, RF_OBJECT) {
            for fa in t.child_by(e, RF_ATTRIBUTE) {
                let f = text_sym(syms, fa);
                if let Some(c) = oc {
                    if selfish(syms, o) {
                        refs.push((tt, [f_self, c, f, empty]));
                    }
                    if t.is(o, R_ATTR) && t.child_by(o, RF_OBJECT).any(|s| selfish(syms, s)) {
                        for xa in t.child_by(o, RF_ATTRIBUTE) {
                            let x = text_sym(syms, xa);
                            refs.push((tt, [f_field, c, x, f]));
                        }
                    }
                    if t.is(o, R_CALL) && t.child_by(o, RF_FUNCTION).any(|s| t.is(s, R_IDENT) && t.text(s) == "super") {
                        refs.push((tt, [f_super, c, f, empty]));
                    }
                }
                if t.is(o, R_IDENT) && !selfish(syms, o) {
                    let sites = param_site_memo.entry(o).or_insert_with(|| param_site(o)).clone();
                    for &p in &sites {
                        if near_f[p as usize] == tt && t.is(p, R_TYPED_PARAM | R_TYPED_DEFAULT) && !module.is_empty() && !param_splat(p) {
                            for an in t.child_by(p, RF_TYPE) {
                                let ty = fast_type_name(t.text(an));
                                if !ty.contains('.') {
                                    let ty = syms.sym(ty);
                                    refs.push((tt, [f_type, m_sym, ty, f]));
                                }
                            }
                        }
                    }
                    if sites.is_empty() {
                        let fs = syms.get(f).to_owned();
                        for qo in names(syms, o) {
                            let q = format!("{}.{fs}", syms.get(qo));
                            let q = syms.sym(&q);
                            refs.push((tt, [f_name, q, empty, empty]));
                        }
                    }
                }
            }
        }
    }
    refs.sort_unstable();
    refs.dedup();
    for &(tt, [form, a, b, c]) in &refs {
        let Some(s) = sym[tt as usize] else { continue };
        out.put(X_REF_SYM, &[s, form, a, b, c]);
        if form == f_unq && unq_bare.contains(&(tt, a, b)) {
            out.put(X_UNQ_SYM, &[s, a, b, c, m_sym]);
        }
    }
    // ---- what the file binds for other files.
    // rf_decl_def, rf_decl_fn, rf_decl_cls, rf_declared, rf_bare_declared.
    let locals = |syms: &RefInterner<'_>, f: u32| qn[f as usize].is_none_or(|q| syms.get(q).contains(".<locals>."));
    let mut by_name: FxHashMap<Sym, (Vec<u32>, Vec<u32>)> = FxHashMap::default();
    for &f in &defs {
        if qn[f as usize].is_some() && !locals(syms, f) {
            let x = def_name[f as usize].unwrap_or_default();
            if is_function(f) {
                by_name.entry(x).or_default().0.push(f);
            } else if is_class(f) {
                by_name.entry(x).or_default().1.push(f);
            }
        }
    }
    if !module.is_empty() {
        for (&x, (fns, classes)) in &by_name {
            let pick = if fns.is_empty() { classes } else { fns };
            let first = pick.iter().map(|&f| start(f)).min();
            for &f in pick.iter().filter(|&&f| Some(start(f)) == first) {
                if let Some(q) = qn[f as usize] {
                    out.put(X_DECLARED, &[m_sym, x, q]);
                    out.put(X_BARE_DECLARED, &[m_sym, x]);
                }
            }
        }
    }
    // rf_cls_at, rf_class_named.
    if !module.is_empty() {
        let mut first: FxHashMap<Sym, u32> = FxHashMap::default();
        for &f in defs.iter().filter(|&&f| is_class(f)) {
            let x = def_name[f as usize].unwrap_or_default();
            let u = start(f);
            first.entry(x).and_modify(|v| *v = (*v).min(u)).or_insert(u);
        }
        for &f in defs.iter().filter(|&&f| is_class(f)) {
            let x = def_name[f as usize].unwrap_or_default();
            if first.get(&x) == Some(&start(f))
                && let Some(q) = qn[f as usize]
            {
                out.put(X_CLASS_NAMED, &[m_sym, x, q]);
            }
        }
    }
    // rf_from_at, rf_imported.
    let mut from_at: FxHashMap<Sym, Vec<(u32, Sym)>> = FxHashMap::default();
    for &(i, a, m, y, l) in &s1.import_alias {
        let ys = &s1_syms[y as usize];
        if t.is(i, R_IMPORT_FROM) && !dead(i) && !ys.is_empty() {
            let q = syms.sym(&dot(&s1_syms[m as usize], ys));
            from_at.entry(l).or_default().push((start(a), q));
        }
    }
    for (&x, at) in &from_at {
        let s = at.iter().map(|&(s, _)| s).max().unwrap_or(0);
        for &(_, q) in at.iter().filter(|&&(u, _)| u == s) {
            for &dn in &member_names {
                out.put(X_IMPORTED, &[dn, x, q]);
            }
        }
    }
    // rf_member_scope; rf_member_import, rf_member_key.
    let member_scope = |syms: &mut RefInterner<'_>, m: u32| -> Vec<Sym> {
        if t.is(m, R_MODULE) {
            return member_names.clone();
        }
        let mut out = Vec::new();
        if t.is(m, R_CLASS)
            && let Some(q) = qn[m as usize]
        {
            out.push(q);
            let qs = syms.get(q).to_owned();
            if let Some(a) = spelled(&qs) {
                out.push(syms.sym(&a));
            }
        }
        out
    };
    let mut member_import: Vec<(Sym, Sym)> = Vec::new();
    let keys: Vec<(u32, Sym)> = minfo.keys().copied().collect();
    for &(m, x) in &keys {
        let mi = &minfo[&(m, x)];
        let sites: Vec<u32> = mbind[&(m, x)].iter().filter(|&&(s, f)| f == F_IMPORT && mi.last.contains(&s)).map(|&(s, _)| s).collect();
        if sites.is_empty() {
            continue;
        }
        let xs = syms.get(x).to_owned();
        for md in member_scope(syms, m) {
            let k = dot(syms.get(md), &xs);
            let k = syms.sym(&k);
            for &site in &sites {
                for q in import_target(syms, site) {
                    member_import.push((k, q));
                }
            }
        }
    }
    member_import.sort_unstable();
    member_import.dedup();
    for &(k, q) in &member_import {
        out.put(X_MEMBER_IMPORT, &[k, q]);
        out.put(X_MEMBER_KEY, &[k]);
    }
    // rf_field_decl, rf_field_key.
    for a in all() {
        if !t.is(a, R_ASSIGN) || t.idx[a as usize] != 0 {
            continue;
        }
        let st = t.par[a as usize];
        if !t.is(st, R_EXPR_STMT) {
            continue;
        }
        let b = t.par[st as usize];
        if !t.is(b, R_BLOCK) || !t.hangs(b, RF_BODY) {
            continue;
        }
        let k = t.par[b as usize];
        let Some(c) = (if t.is(k, R_CLASS) { qn[k as usize] } else { None }) else { continue };
        for an in t.child_by(a, RF_TYPE) {
            for l in t.child_by(a, RF_LEFT).filter(|&l| t.is(l, R_IDENT)) {
                let x = text_sym(syms, l);
                let ty = syms.sym(fast_type_name(t.text(an)));
                out.put(X_FIELD_DECL, &[c, x, ty]);
                let key = format!("{}.{}", syms.get(c), syms.get(x));
                let key = syms.sym(&key);
                out.put(X_FIELD_KEY, &[key]);
            }
        }
    }
    // rf_base.
    for k in all() {
        if !t.is(k, R_CLASS) {
            continue;
        }
        let Some(c) = qn[k as usize] else { continue };
        for al in t.child_by(k, RF_SUPERCLASSES) {
            for &e in t.children(al) {
                if t.is(e, R_BASE_SKIP) {
                    continue;
                }
                let short = syms.sym(short_base_name(t.text(e)));
                out.put(X_BASE, &[c, t.idx[e as usize], short, m_sym]);
            }
        }
    }
    // rf_named_def (rf_shadowed: rf_same_qn, rf_redefines, rf_dcond), and what reads it.
    for fs in by_qn.values() {
        for &f in fs {
            let shadowed = fs.iter().any(|&g| cell(g) > cell(f) && near_scope[f as usize] == near_scope[g as usize] && !t.is(near_cs[g as usize], R_CONDK));
            if shadowed {
                continue;
            }
            let Some(q) = qn[f as usize] else { continue };
            let qs = syms.get(q).to_owned();
            let mut spellings = vec![q];
            if let Some(a) = spelled(&qs) {
                spellings.push(syms.sym(&a));
            }
            for &name in &spellings {
                out.put(X_ANY_NAMED, &[name]);
                if let Some(s) = sym[f as usize] {
                    out.put(X_NAMED_SYM, &[name, s]);
                    if is_function(f) {
                        out.put(X_NAMED_FN, &[name, s]);
                    }
                }
                if is_class(f) {
                    out.put(X_CLASS_OWN, &[name, q]);
                    out.put(X_CLASS_NAME, &[name]);
                }
                if is_function(f) {
                    out.put(X_NONCLASS_NAME, &[name]);
                }
            }
        }
    }
    // rf_named_class.
    for &f in defs.iter().filter(|&&f| is_class(f)) {
        if let (Some(b), Some(s)) = (qn[f as usize], sym[f as usize]) {
            out.put(X_NAMED_CLASS, &[def_name[f as usize].unwrap_or_default(), b, s]);
        }
    }
    // ---- rf_init_param, rf_init_named: the constructor's parameters, with the setting's fields.
    if ctx.fields {
        let mut inits: FxHashMap<Sym, Vec<u32>> = FxHashMap::default();
        for &f in &defs {
            let k = near_dc[f as usize];
            if is_function(f) && syms.get(def_name[f as usize].unwrap_or_default()) == "__init__" && t.is(k, R_CLASS)
                && let Some(c) = qn[k as usize]
            {
                inits.entry(c).or_default().push(f);
            }
        }
        for (&c, fs) in &inits {
            for &f in fs {
                if fs.iter().any(|&g| cell(g) > cell(f)) {
                    continue;
                }
                let seps: Vec<u32> = t.child_by(f, RF_PARAMETERS).flat_map(|ps| t.children(ps).iter().copied()).collect();
                let mut args: Vec<(u32, Sym, Option<Sym>)> = Vec::new();
                for &ps in param_list.get(&f).map_or(&[][..], OneOrMore::as_slice) {
                    for &p in t.children(ps) {
                        if t.is(p, R_IDENT) {
                            args.push((p, text_sym(syms, p), None));
                        }
                        if t.is(p, R_DEFAULT_PARAM) {
                            for nm in t.child_by(p, RF_NAME).filter(|&nm| t.is(nm, R_IDENT)) {
                                args.push((p, text_sym(syms, nm), None));
                            }
                        }
                        let typed = |nm: u32, args: &mut Vec<(u32, Sym, Option<Sym>)>, syms: &mut RefInterner<'_>| {
                            for a in t.child_by(p, RF_TYPE) {
                                let ty = syms.sym(fast_type_name(t.text(a)));
                                args.push((p, syms.sym(t.text(nm)), Some(ty)));
                            }
                        };
                        if t.is(p, R_TYPED_PARAM) {
                            for nm in t.child_at(p, 0).filter(|&nm| t.is(nm, R_IDENT)) {
                                typed(nm, &mut args, syms);
                            }
                        }
                        if t.is(p, R_TYPED_DEFAULT) {
                            for nm in t.child_by(p, RF_NAME).filter(|&nm| t.is(nm, R_IDENT)) {
                                typed(nm, &mut args, syms);
                            }
                        }
                    }
                }
                let unannotated = syms.sym("<unannotated>");
                for (p, x, ty) in args {
                    let positional_only = seps.iter().any(|&s| t.is(s, R_POS_SEP) && cell(s) > cell(p));
                    let keyword_only = seps.iter().any(|&s| cell(s) < cell(p) && (t.is(s, R_STAR_KIND) || (t.is(s, R_TYPED_PARAM) && t.child_at(s, 0).any(|sp| t.is(sp, R_STAR_KIND)))));
                    let receiver = matches!(syms.get(x), "self" | "cls") && !keyword_only;
                    if positional_only || receiver {
                        continue;
                    }
                    let ty = ty.unwrap_or(unannotated);
                    out.put(X_INIT_PARAM, &[c, x, ty]);
                    out.put(X_INIT_NAMED, &[c, x]);
                }
            }
        }
    }
    // ---- rf_sibling, rf_sib_sym: a decorated method's sibling by the setting's links.
    if ctx.given && !ctx.sibling.is_empty() {
        let unparen = |e: u32| -> Vec<u32> {
            let mut e = e;
            loop {
                if !t.is(e, R_PAREN) {
                    return vec![e];
                }
                match t.child_at(e, 0).next() {
                    Some(i) => e = i,
                    None => return Vec::new(),
                }
            }
        };
        for &f in &defs {
            if !is_function(f) || !t.is(near_dc[f as usize], R_CLASS) {
                continue;
            }
            let (Some(qf), Some(s)) = (qn[f as usize], sym[f as usize]) else { continue };
            let qfs = syms.get(qf).to_owned();
            let Some((owner, nm)) = qfs.rsplit_once('.') else { continue };
            let dd = t.par[f as usize];
            if !t.is(dd, R_DECORATED) {
                continue;
            }
            let mut dec_names: Vec<String> = Vec::new();
            for &dec in t.children(dd).iter().filter(|&&d| t.is(d, R_DECORATOR)) {
                let kids: Vec<u32> = t.children(dec).iter().copied().filter(|&e| !t.is(e, R_COMMENT)).collect();
                let Some(first) = kids.iter().map(|&e| t.idx[e as usize]).min() else { continue };
                for &e in kids.iter().filter(|&&e| t.idx[e as usize] == first) {
                    for u in unparen(e) {
                        let callees: Vec<u32> = if t.is(u, R_CALL) { t.child_by(u, RF_FUNCTION).flat_map(&unparen).collect() } else { vec![u] };
                        for c in callees {
                            if t.is(c, R_IDENT) {
                                dec_names.push(t.text(c).to_owned());
                            }
                            if t.is(c, R_ATTR) {
                                dec_names.extend(t.child_by(c, RF_ATTRIBUTE).filter(|&a| t.is(a, R_IDENT)).map(|a| t.text(a).to_owned()));
                            }
                        }
                    }
                }
            }
            let matched: Vec<i64> = ctx.sibling.iter().filter(|(_, dre, nre, _, _)| dec_names.iter().any(|dx| rx.matches(dx, dre)) && rx.matches(nm, nre)).map(|r| r.0).collect();
            let Some(&i) = matched.iter().min() else { continue };
            for (_, _, _, re, by) in ctx.sibling.iter().filter(|r| r.0 == i) {
                if let Some(n2) = rx.replace(nm, re, by).filter(|n2| !n2.is_empty()) {
                    let q = syms.sym(&format!("{owner}.{n2}"));
                    out.put(X_SIB_SYM, &[s, q]);
                }
            }
        }
    }
    // ---- open definitions: rf_value_head, rf_value_last, rf_seen_at, rf_seen_bind, rf_head_open, rf_opaque_site, rf_opaque.
    let mut value_last: FxHashMap<u32, Vec<u32>> = FxHashMap::default();
    for &(_, _, r, _) in &s1.asg {
        if value_last.contains_key(&r) {
            continue;
        }
        let mut lasts = Vec::new();
        let mut stack = vec![r];
        while let Some(a) = stack.pop() {
            if t.is(a, R_ATTR) {
                stack.extend(t.child_by(a, RF_OBJECT));
            } else if t.is(a, R_PAREN) {
                stack.extend(t.children(a).iter().copied().filter(|&h| !t.is(h, R_PAREN_TOKEN)));
            } else {
                lasts.push(a);
            }
        }
        lasts.sort_unstable();
        lasts.dedup();
        value_last.insert(r, lasts);
    }
    let heads: Vec<u32> = {
        let mut h: Vec<u32> = value_last.values().flatten().copied().collect();
        h.sort_unstable();
        h.dedup();
        h
    };
    // rf_seen_bind(h, b, form).
    let seen_bind = |h: u32| -> Vec<(u32, u8)> {
        if !t.is(h, R_IDENT) {
            return Vec::new();
        }
        let r = start(h);
        let looks = look_slice(h);
        let us: Vec<u32> = looks.iter().filter_map(|&(x, s)| binding.get(&(s, x)).and_then(|b| b.iter().map(|&(b, _)| start(b)).filter(|&u| u < r).max())).collect();
        let mut out = Vec::new();
        for &(x, s) in looks {
            out.extend(binding.get(&(s, x)).map_or(&[][..], OneOrMore::as_slice).iter().filter(|&&(b, _)| us.contains(&start(b))).copied());
        }
        out
    };
    let mut open: FxHashMap<u32, bool> = FxHashMap::default();
    let seen: FxHashMap<u32, Vec<(u32, u8)>> = heads.iter().map(|&h| (h, seen_bind(h))).collect();
    for &h in &heads {
        let base = (!t.is(h, R_IDENT) && !t.is(h, R_LITERAL))
            || (t.is(h, R_IDENT) && look_slice(h).is_empty() && !ctx.builtin.contains(t.text(h)))
            || seen[&h].iter().any(|&(_, f)| f == F_PARAM || !matches!(f, F_DEF | F_CLASS | F_IMPORT | F_ASSIGN | F_PARAM | F_DEL));
        open.insert(h, base);
    }
    loop {
        let mut changed = false;
        for &h in &heads {
            if open[&h] {
                continue;
            }
            let via = seen[&h].iter().any(|&(b, f)| f == F_ASSIGN && asg_value.get(&b).map_or(&[][..], OneOrMore::as_slice).iter().any(|r| value_last.get(r).into_iter().flatten().any(|g| open.get(g) == Some(&true))));
            if via {
                open.insert(h, true);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    let mut opaque: Vec<Sym> = Vec::new();
    for &(m, x) in &keys {
        let mi = &minfo[&(m, x)];
        let site_open = mi.live.iter().any(|&(a, f)| {
            !matches!(f, F_DEF | F_CLASS | F_IMPORT | F_ASSIGN | F_PARAM)
                || (f == F_ASSIGN && asg.get(&(m, x)).map_or(&[][..], OneOrMore::as_slice).iter().any(|&(r, aa)| aa == a && value_last.get(&r).into_iter().flatten().any(|h| open.get(h) == Some(&true))))
                || (f == F_IMPORT && aliases(a).iter().any(|&(i, _, _, _)| dead(i)))
        });
        if site_open {
            let xs = syms.get(x).to_owned();
            for md in member_scope(syms, m) {
                let q = dot(syms.get(md), &xs);
                opaque.push(syms.sym(&q));
            }
        }
    }
    for q in opaque {
        out.put(X_OPAQUE, &[q]);
    }
    let _ = builtin;
}
