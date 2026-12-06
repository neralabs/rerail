//! `python.links` (decision 0766): python/references.rerail's cross-file part (its "across files" and "the graph"
//! sections, and `rf_open`), in place of its rules: from every file's per-file exits (python.refs', read as rows) and
//! the cross part's staged relations a stage before made, `reference_edge` and `reference_open`, and the names'
//! chains (`rf_want`, `rf_link_via`, `rf_hit`, ...) where a later stage reads them. It runs in the run's cross part,
//! over no batch (`Executor::cross`): one value a run, each exit read off it.
//!
//! Each relation is computed as its rules state it, over symbols' texts: `split_dot(q, m, x)` splits at the last dot
//! (`m` empty where there is none), `@dot` joins with one, routes are the shortlex least (`rf_shortlex`), and a
//! comparison of two symbols (`s < r`) is of their texts.

use super::Batch;
use super::cones::{CrossCall, ExecCall, Executor};
use super::forms::FormRows;
use super::python_cones::{Regexes, dot, strlen, substr};
use rustc_hash::{FxHashMap, FxHashSet};
use std::any::Any;
use std::sync::Arc;

/// How many times python.links has made a value (its tests read it).
pub static LINKS_RUNS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// python.links' relations (`Executor::relations`), pinned from a run's report.
pub const LINKS_RELATIONS: &[(&str, u64)] = &[
    ("reference_edge", 0x1f7bdfced936354f),
    ("reference_open", 0x0f454491314a15d0),
    ("rf_alias_target", 0x4d03378d9acf2ebe),
    ("rf_aliased", 0x5932d4c4fd0aa0e0),
    ("rf_bare_imported", 0xf4ba20d7ef3283b5),
    ("rf_base_class", 0x6090347cae7a3281),
    ("rf_base_spelled", 0x86289641b897fb93),
    ("rf_binder", 0xde02d92272d2eef8),
    ("rf_by_class", 0x80a1ea37ab460873),
    ("rf_by_import", 0xc60da0fc76147590),
    ("rf_class_field", 0xd8e4e21baf9ac800),
    ("rf_compose", 0xbe2cc36afa6ecd6d),
    ("rf_compose_at", 0xc948a6c38e0f6c58),
    ("rf_compose_later", 0x8dd076f1fab67ee1),
    ("rf_edge", 0xc388d81fabd4737b),
    ("rf_field_cand", 0x2219813562ea2282),
    ("rf_field_first", 0x5519ff7d9010222c),
    ("rf_field_later", 0x0f6816bf4d0a7d9f),
    ("rf_field_type", 0x740fad7612ea09e2),
    ("rf_field_want", 0x0996a1ef518cda63),
    ("rf_fq_class", 0x23587faf71ea8719),
    ("rf_fq_want", 0xadfa0b0f1bf1725e),
    ("rf_global_class", 0x6ac0c5f963f1218c),
    ("rf_has_method", 0x5568673c7fbd9aaf),
    ("rf_has_type_import", 0xfae06ede5409a15b),
    ("rf_hit", 0xefe6cacca9426650),
    ("rf_link", 0xfe135bee2095afaa),
    ("rf_link_via", 0xaec39fe413040697),
    ("rf_member_fn", 0xb29afe6d03444e7c),
    ("rf_method", 0x64fffb7894b68c51),
    ("rf_method_at", 0x88775148d77d9e8a),
    ("rf_method_first", 0xea63f36e4a9cbf1f),
    ("rf_method_later", 0x8e495c7d079fb375),
    ("rf_module_alias", 0xf283910589f97692),
    ("rf_only_classes", 0xe0e2cb27117213d9),
    ("rf_open", 0x496097d55f0c2512),
    ("rf_open_name", 0x4697b3710dea5b16),
    ("rf_order", 0xbbc2eefd2243b6ee),
    ("rf_own_fn", 0x9282a09a63b54803),
    ("rf_renamed", 0x19a6d47dbf13bf06),
    ("rf_super_at", 0xf90d024c2054a680),
    ("rf_super_first", 0xb557b396cb93ceda),
    ("rf_super_later", 0x96a718fd3dd718e6),
    ("rf_super_method", 0xc02a38c5692593ed),
    ("rf_target", 0xd32e81a1e6f6eced),
    ("rf_type_by_import", 0x2791e8e4bb970c82),
    ("rf_type_class", 0xe9f8f72ce7736f22),
    ("rf_type_want", 0x6a19eb53254768a0),
    ("rf_via_import", 0xbb3533f7b4358f71),
    ("rf_via_member", 0xe09a7023c16a2016),
    ("rf_walk", 0x5c97c84a7a3ee72f),
    ("rf_want", 0x33c8873d90085317),
    ("rr_any_rf_any_named_1", 0xd69a4300c475c4a5),
    ("rr_any_rf_bare_declared_1_2", 0xcf6c3fcc79b49ef4),
    ("rr_any_rf_base_1_2_3_4", 0x97a3f9326cde2e26),
    ("rr_any_rf_class_name_1", 0xad6a9577c60fe0ba),
    ("rr_any_rf_class_named_1_2_3", 0xcf1c9ec54fc5b8b3),
    ("rr_any_rf_class_own_1_2", 0x452878b8ac744d82),
    ("rr_any_rf_declared_1_2_3", 0xb6ea22fec830143a),
    ("rr_any_rf_field_decl_1_2_3", 0xa0606817248483fa),
    ("rr_any_rf_imported_1_2", 0x2a9937c4ee561d5e),
    ("rr_any_rf_imported_1_2_3", 0xa78b6c5edfc8669c),
    ("rr_any_rf_init_named_1_2", 0x923b618d9d683933),
    ("rr_any_rf_init_param_1_2_3", 0x04013178329157e8),
    ("rr_any_rf_member_import_1_2", 0x56ff3121ad93722c),
    ("rr_any_rf_member_key_1", 0xb944f680fc98ed75),
    ("rr_any_rf_module_name_1", 0xaeeef7648f628c5a),
    ("rr_any_rf_named_fn_1", 0xed64b6aed4efd20c),
    ("rr_any_rf_named_fn_1_2", 0x279a3b39f5eb37a7),
    ("rr_any_rf_named_sym_1_2", 0x21f1f3b979ecc2ca),
    ("rr_any_rf_nonclass_name_1", 0x89d0ea02fec76797),
    ("rr_any_rf_opaque_1", 0xfacd2b22578499a2),
    ("rr_any_rf_ref_sym_1_2_3", 0x55a8a22304b78172),
    ("rr_any_rf_ref_sym_1_2_3_4", 0x6f9ff3f65aac6436),
    ("rr_any_rf_ref_sym_1_2_3_4_5", 0x7f1851a0a38664ff),
    ("rr_any_rf_ref_sym_2_3", 0x9ad19538b883fba1),
    ("rr_any_rf_ref_sym_2_3_4", 0xa2fbd71db33bd478),
    ("rr_any_rf_ref_sym_2_5", 0xf6c718ef9048e21b),
    ("rr_any_rf_sib_sym_1_2", 0xe255e57d17114c9d),
    ("rr_any_rf_sib_sym_2", 0x3807e35a867b19e7),
    ("rr_any_rf_sym_open_1", 0x4214c78f0fad6e0c),
    ("rr_any_rf_unq_sym_1_2_3_4_5", 0x24d8cb8b5f6815aa),
    ("rr_any_rf_unq_sym_1_2_3_5", 0xf1266ea081b5d313),
    ("rr_any_rf_unq_sym_3_5", 0x74bf95d73f6989ed),
];

const LINKS_EXITS: &[(&str, &[&str])] = &[
    ("reference_edge", &["sym", "sym", "sym"]),
    ("reference_open", &["sym"]),
    ("rf_want", &["sym", "int"]),
    ("rf_hit", &["sym", "sym", "sym", "int"]),
    ("rf_link_via", &["sym", "sym", "int"]),
    ("rf_bare_imported", &["sym", "sym"]),
    ("rf_via_import", &["sym", "sym", "int"]),
    ("rf_via_member", &["sym", "sym", "int"]),
    ("rf_walk", &["sym", "sym", "int"]),
    ("rf_renamed", &["sym", "sym", "int"]),
    ("rf_module_alias", &["int", "sym"]),
    ("rf_alias_target", &["int", "sym", "sym"]),
    ("rf_aliased", &["int", "sym"]),
    ("rf_binder", &["int", "sym"]),
];
const X_EDGE: usize = 0;
const X_OPEN: usize = 1;
const X_WANT: usize = 2;
const X_HIT: usize = 3;
const X_LINK_VIA: usize = 4;
const X_BARE_IMPORTED: usize = 5;
const X_VIA_IMPORT: usize = 6;
const X_VIA_MEMBER: usize = 7;
const X_WALK: usize = 8;
const X_RENAMED: usize = 9;
const X_MODULE_ALIAS: usize = 10;
const X_ALIAS_TARGET: usize = 11;
const X_ALIASED: usize = 12;
const X_BINDER: usize = 13;

/// What it reads, every file's rows, each with its columns: `d` a document (an `int` kept), `s` a symbol, `i` a number.
const LINKS_READS: &[(&str, &str)] = &[
    ("rf_imported", "dsss"),
    ("rf_class_name", "ds"),
    ("rf_nonclass_name", "ds"),
    ("rf_class_named", "dsss"),
    ("rf_named_class", "dsss"),
    ("rf_base", "dsiss"),
    ("rf_class_own", "dss"),
    ("rf_named_fn", "dss"),
    ("rf_ref_sym", "dsssss"),
    ("rf_unq_sym", "dsssss"),
    ("rf_sib_sym", "dss"),
    ("rf_named_sym", "dss"),
    ("rf_any_named", "ds"),
    ("rf_member_import", "dss"),
    ("rf_member_key", "ds"),
    ("rf_module_name", "ds"),
    ("rf_field_key", "ds"),
    ("rf_opaque", "ds"),
    ("rf_field_decl", "dsss"),
    ("rf_init_param", "dsss"),
    ("rf_init_named", "dss"),
    ("rf_declared", "dsss"),
    ("rf_bare_declared", "dss"),
    ("rf_doc_name", "ds"),
    ("rf_file_open", "d"),
    ("rf_sym_open", "ds"),
    ("references_field", "ss"),
];

const READ_NAMES: &[&str] = &[
    "rf_imported",
    "rf_class_name",
    "rf_nonclass_name",
    "rf_class_named",
    "rf_named_class",
    "rf_base",
    "rf_class_own",
    "rf_named_fn",
    "rf_ref_sym",
    "rf_unq_sym",
    "rf_sib_sym",
    "rf_named_sym",
    "rf_any_named",
    "rf_member_import",
    "rf_member_key",
    "rf_module_name",
    "rf_field_key",
    "rf_opaque",
    "rf_field_decl",
    "rf_init_param",
    "rf_init_named",
    "rf_declared",
    "rf_bare_declared",
    "rf_doc_name",
    "rf_file_open",
    "rf_sym_open",
    "references_field",
];

pub struct Links;

/// A symbol: its index in the value's texts.
type S = u32;

#[inline]
fn hash_str(s: &str) -> u64 {
    use std::hash::{BuildHasher, Hasher};
    let mut h = rustc_hash::FxBuildHasher.build_hasher();
    h.write(s.as_bytes());
    h.finish()
}

#[derive(Default)]
struct Interner {
    texts: Vec<String>,
    at: hashbrown::HashTable<S>,
}

impl Interner {
    #[inline]
    fn sym(&mut self, s: &str) -> S {
        let h = hash_str(s);
        if let Some(&x) = self.at.find(h, |&idx| self.texts[idx as usize] == s) {
            return x;
        }
        let x = self.texts.len() as S;
        self.texts.push(s.to_owned());
        let texts = &self.texts;
        self.at.insert_unique(h, x, |&idx| hash_str(&texts[idx as usize]));
        x
    }
    #[inline]
    fn sym_owned(&mut self, s: String) -> S {
        let h = hash_str(&s);
        if let Some(&x) = self.at.find(h, |&idx| self.texts[idx as usize] == s) {
            return x;
        }
        let x = self.texts.len() as S;
        self.texts.push(s);
        let texts = &self.texts;
        self.at.insert_unique(h, x, |&idx| hash_str(&texts[idx as usize]));
        x
    }
    #[inline]
    fn get(&self, s: &str) -> Option<S> {
        let h = hash_str(s);
        self.at.find(h, |&idx| self.texts[idx as usize] == s).copied()
    }
    #[inline]
    fn text(&self, x: S) -> &str {
        &self.texts[x as usize]
    }
}

/// python.links' value: its symbols' texts, and each exit's rows, flat, its columns as `LINKS_EXITS` types them (a
/// symbol by its index in `syms`, a number as it is).
pub struct LinksValue {
    syms: Vec<String>,
    rows: Vec<Vec<i64>>,
}

/// A read's rows, stored flat (`cols` values per row, zero per-row `Vec` allocations), its symbols as the value's,
/// its documents and numbers as they are.
struct Read {
    cols: usize,
    data: Vec<i64>,
}

impl Read {
    fn rows(&self) -> std::slice::ChunksExact<'_, i64> {
        self.data.chunks_exact(self.cols.max(1))
    }
}

impl Executor for Links {
    fn name(&self) -> &'static str {
        "python.links"
    }
    fn version(&self) -> u32 {
        1
    }
    fn relations(&self) -> &'static [(&'static str, u64)] {
        LINKS_RELATIONS
    }
    fn exits(&self) -> &'static [(&'static str, &'static [&'static str])] {
        LINKS_EXITS
    }
    fn reads(&self) -> &'static [&'static str] {
        READ_NAMES
    }
    fn cross(&self) -> bool {
        true
    }
    fn run(&self, _call: &ExecCall<'_>) -> Result<Arc<dyn Any + Send + Sync>, String> {
        Err("python.links runs in the cross part, over no batch".to_owned())
    }
    fn rows(&self, _batch: &Batch, _value: &(dyn Any + Send + Sync), _exit: usize, _out: &mut FormRows) -> Result<(), String> {
        Err("python.links runs in the cross part, over no batch".to_owned())
    }
    fn run_cross(&self, call: &CrossCall<'_>) -> Result<Arc<dyn Any + Send + Sync>, String> {
        LINKS_RUNS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let _span = crate::code_rule_dsl::logic::profile::span(|| "python.links".to_owned());
        // Every read's rows into one flat buffer per relation (zero per-row Vec allocations), then remap symbol
        // columns in-place after one batched atom->text lookup.
        let mut raw: Vec<(&'static str, &'static str, Vec<i64>)> = Vec::with_capacity(LINKS_READS.len());
        let mut atoms: Vec<i64> = Vec::new();
        for &(n, cols) in LINKS_READS {
            let ncols = cols.len();
            let mut data = Vec::new();
            if let Some(r) = call.read_opt(n) {
                let len = r.len();
                data.reserve(len * ncols);
                let mut sym_cols = [false; 8];
                for (c, b) in cols.bytes().enumerate() {
                    sym_cols[c] = b == b's';
                }
                for i in 0..len {
                    for c in 0..ncols {
                        let v = r.value(i, c);
                        data.push(v);
                        if sym_cols[c] {
                            atoms.push(v);
                        }
                    }
                }
            }
            raw.push((n, cols, data));
        }
        atoms.sort_unstable();
        atoms.dedup();
        let texts = (call.texts)(&atoms)?;
        let mut syms = Interner::default();
        syms.texts.reserve(atoms.len());
        syms.at.reserve(atoms.len(), |&idx| hash_str(&syms.texts[idx as usize]));
        let mut of: FxHashMap<i64, S> = FxHashMap::with_capacity_and_hasher(atoms.len(), Default::default());
        for (&a, t) in atoms.iter().zip(texts) {
            of.insert(a, syms.sym_owned(t));
        }
        let mut reads: FxHashMap<&str, Read> = FxHashMap::with_capacity_and_hasher(LINKS_READS.len(), Default::default());
        for (n, cols, mut data) in raw {
            let ncols = cols.len();
            if !data.is_empty() && cols.as_bytes().contains(&b's') {
                let mut sym_cols = [false; 8];
                for (c, b) in cols.bytes().enumerate() {
                    sym_cols[c] = b == b's';
                }
                for row in data.chunks_exact_mut(ncols) {
                    for c in 0..ncols {
                        if sym_cols[c] {
                            row[c] = i64::from(of[&row[c]]);
                        }
                    }
                }
            }
            reads.insert(n, Read { cols: ncols, data });
        }
        let given = |n: &str| call.read_opt(n).is_some();
        let rows = links(&reads, &given, &mut syms)?;
        Ok(Arc::new(LinksValue { syms: syms.texts, rows }))
    }
    fn rows_cross(&self, value: &(dyn Any + Send + Sync), exit: usize, out: &mut FormRows) -> Result<(), String> {
        let v = value.downcast_ref::<LinksValue>().ok_or("python.links: a value of another executor")?;
        let cols = LINKS_EXITS.get(exit).ok_or_else(|| format!("python.links: no exit {exit}"))?.1;
        let mut texts: Vec<Option<i64>> = vec![None; v.syms.len()];
        let mut row = vec![0i64; cols.len()];
        for r in v.rows[exit].chunks(cols.len()) {
            for (c, ty) in cols.iter().enumerate() {
                row[c] = if *ty == "sym" { *texts[r[c] as usize].get_or_insert_with(|| out.text(v.syms[r[c] as usize].clone())) } else { r[c] };
            }
            out.push(&row);
        }
        Ok(())
    }
}

/// `split_dot(q, m, x)`: `q` is `@dot(m, x)`, `x` holding no dot: at the last dot, else `m` empty.
fn split_dot(q: &str) -> (&str, &str) {
    match q.rfind('.') {
        Some(at) => (&q[..at], &q[at + 1..]),
        None => ("", q),
    }
}

/// The shortlex order of two routes (`rf_shortlex`, and the rules' "later" tests): the shorter first, then by text.
#[inline]
fn shortlex(a: &str, b: &str) -> std::cmp::Ordering {
    if a.is_ascii() && b.is_ascii() {
        a.len().cmp(&b.len()).then_with(|| a.cmp(b))
    } else {
        strlen(a).cmp(&strlen(b)).then_with(|| a.cmp(b))
    }
}

/// Compact 1-or-more unique bucket to avoid per-key heap `Vec` allocations when >95% of keys hold 1 value.
enum OneOrMore<T> {
    One(T),
    Many(Vec<T>),
}

impl<T: PartialEq> OneOrMore<T> {
    #[inline]
    fn push_uniq(&mut self, v: T) {
        match self {
            OneOrMore::One(first) => {
                if *first == v {
                    return;
                }
                let mut vec = Vec::with_capacity(2);
                let prev = std::mem::replace(self, OneOrMore::Many(Vec::new()));
                if let OneOrMore::One(x) = prev {
                    vec.push(x);
                }
                vec.push(v);
                *self = OneOrMore::Many(vec);
            }
            OneOrMore::Many(vec) => {
                if !vec.contains(&v) {
                    vec.push(v);
                }
            }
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

type Map1<V> = FxHashMap<S, OneOrMore<V>>;
type Map2<V> = FxHashMap<(S, S), OneOrMore<V>>;

#[inline]
fn push<K: std::hash::Hash + Eq, V: PartialEq>(m: &mut FxHashMap<K, OneOrMore<V>>, k: K, v: V) {
    match m.entry(k) {
        std::collections::hash_map::Entry::Occupied(mut e) => e.get_mut().push_uniq(v),
        std::collections::hash_map::Entry::Vacant(e) => {
            e.insert(OneOrMore::One(v));
        }
    }
}

#[inline]
fn slice_of<'a, K: std::hash::Hash + Eq, V: PartialEq>(m: &'a FxHashMap<K, OneOrMore<V>>, k: &K) -> &'a [V] {
    m.get(k).map_or(&[], OneOrMore::as_slice)
}

/// The cross part, its exits' rows.
#[allow(clippy::too_many_lines)]
fn links(reads: &FxHashMap<&str, Read>, given: &dyn Fn(&str) -> bool, syms: &mut Interner) -> Result<Vec<Vec<i64>>, String> {
    let empty_read = Read { cols: 1, data: Vec::new() };
    let r = |n: &str| reads.get(n).unwrap_or(&empty_read).rows();
    let s = |v: i64| v as S;
    let set1 = |n: &str, c: usize| -> FxHashSet<S> { r(n).map(|row| s(row[c])).collect() };
    let empty = syms.sym("");
    let class_name = set1("rf_class_name", 1);
    let nonclass = set1("rf_nonclass_name", 1);
    let is_class = |b: S| class_name.contains(&b) && !nonclass.contains(&b);
    let any_named = set1("rf_any_named", 1);
    let member_key = set1("rf_member_key", 1);
    let opaque = set1("rf_opaque", 1);
    let module_name = set1("rf_module_name", 1);
    let mut imported: Map2<S> = FxHashMap::default();
    let mut bare_imported: FxHashSet<(S, S)> = FxHashSet::default();
    for row in r("rf_imported") {
        push(&mut imported, (s(row[1]), s(row[2])), s(row[3]));
        bare_imported.insert((s(row[1]), s(row[2])));
    }
    let mut class_named: Map2<S> = FxHashMap::default();
    for row in r("rf_class_named") {
        push(&mut class_named, (s(row[1]), s(row[2])), s(row[3]));
    }
    let mut class_own: Map1<S> = FxHashMap::default();
    for row in r("rf_class_own") {
        push(&mut class_own, s(row[1]), s(row[2]));
    }
    let mut named_fn: Map1<S> = FxHashMap::default();
    for row in r("rf_named_fn") {
        push(&mut named_fn, s(row[1]), s(row[2]));
    }
    let mut named_sym: Map1<S> = FxHashMap::default();
    for row in r("rf_named_sym") {
        push(&mut named_sym, s(row[1]), s(row[2]));
    }
    let mut member_import: Map1<S> = FxHashMap::default();
    let mut module_alias_rows: FxHashSet<(i64, S)> = FxHashSet::default();
    let mut module_alias_set: FxHashSet<S> = FxHashSet::default();
    for row in r("rf_member_import") {
        let (d, p, t) = (row[0], s(row[1]), s(row[2]));
        push(&mut member_import, p, t);
        if module_name.contains(&t) && !any_named.contains(&t) {
            module_alias_rows.insert((d, t));
            module_alias_set.insert(t);
        }
    }
    let mut alias_target: Map1<S> = FxHashMap::default();
    let mut alias_target_rows: FxHashSet<(i64, S, S)> = FxHashSet::default();
    let mut aliased: FxHashSet<S> = FxHashSet::default();
    let mut aliased_rows: FxHashSet<(i64, S)> = FxHashSet::default();
    for row in r("rf_member_import") {
        let (d, p, t) = (row[0], s(row[1]), s(row[2]));
        if t != p && !module_alias_set.contains(&t) {
            push(&mut alias_target, p, t);
            alias_target_rows.insert((d, p, t));
            aliased.insert(p);
            aliased_rows.insert((d, p));
        }
    }
    for row in r("rf_field_key") {
        let (d, p) = (row[0], s(row[1]));
        aliased.insert(p);
        aliased_rows.insert((d, p));
    }
    let mut binder_rows: FxHashSet<(i64, S)> = aliased_rows.clone();
    let mut binder: FxHashSet<S> = aliased.clone();
    for name in ["rf_any_named", "rf_opaque", "rf_module_name"] {
        for row in r(name) {
            let (d, p) = (row[0], s(row[1]));
            binder_rows.insert((d, p));
            binder.insert(p);
        }
    }
    let mut declared: Map2<S> = FxHashMap::default();
    for row in r("rf_declared") {
        push(&mut declared, (s(row[1]), s(row[2])), s(row[3]));
    }
    let bare_declared: FxHashSet<(S, S)> = r("rf_bare_declared").map(|row| (s(row[1]), s(row[2]))).collect();
    let mut field_decl: Map2<S> = FxHashMap::default();
    for row in r("rf_field_decl") {
        push(&mut field_decl, (s(row[1]), s(row[2])), s(row[3]));
    }
    let mut init_param: Map2<S> = FxHashMap::default();
    for row in r("rf_init_param") {
        push(&mut init_param, (s(row[1]), s(row[2])), s(row[3]));
    }
    let init_named: FxHashSet<(S, S)> = r("rf_init_named").map(|row| (s(row[1]), s(row[2]))).collect();
    let refs_field: Vec<(S, S)> = r("references_field").map(|row| (s(row[0]), s(row[1]))).collect();
    let _ = given;
    let only_classes: FxHashSet<S> = class_name.iter().copied().filter(|&c| is_class(c)).collect();
    let mut by_class: Map2<S> = FxHashMap::default();
    for (&(m, x), bs) in &class_named {
        for &b in bs.iter().filter(|&&b| is_class(b)) {
            push(&mut by_class, (m, x), b);
        }
    }
    let mut global_class: Map1<S> = FxHashMap::default();
    {
        let mut by_short: FxHashMap<S, FxHashSet<(i64, S, S)>> = FxHashMap::default();
        for row in r("rf_named_class") {
            by_short.entry(s(row[1])).or_default().insert((row[0], s(row[2]), s(row[3])));
        }
        for (x, entries) in by_short {
            if entries.len() == 1
                && let Some(&(_, b, _)) = entries.iter().next()
            {
                push(&mut global_class, x, b);
            }
        }
    }
    let ref_sym: Vec<[S; 5]> = r("rf_ref_sym").map(|row| [s(row[1]), s(row[2]), s(row[3]), s(row[4]), s(row[5])]).collect();
    let unq_sym: Vec<[S; 5]> = r("rf_unq_sym").map(|row| [s(row[1]), s(row[2]), s(row[3]), s(row[4]), s(row[5])]).collect();
    let sib_sym: Vec<(S, S)> = r("rf_sib_sym").map(|row| (s(row[1]), s(row[2]))).collect();
    let mut scratch = String::new();
    let own_fn: FxHashSet<(S, S)> = {
        let unq = syms.sym("unq");
        let mut out = FxHashSet::default();
        for &[_, form, c, x, _] in &ref_sym {
            if form == unq {
                scratch.clear();
                scratch.push_str(syms.text(c));
                scratch.push('.');
                scratch.push_str(syms.text(x));
                if syms.get(&scratch).is_some_and(|q| named_fn.contains_key(&q)) {
                    out.insert((c, x));
                }
            }
        }
        out
    };
    let form = |t: &str, syms: &mut Interner| syms.sym(t);
    let (f_name, f_bare, f_unq, f_self, f_super, f_field, f_type) = (form("name", syms), form("bare", syms), form("unq", syms), form("self", syms), form("super", syms), form("field", syms), form("type", syms));

    // ---- classes: a base's class, and the bases breadth first.
    // rf_by_import(m, x, b), then rf_base_spelled(c, i, b) and rf_base_class(c, i, q).
    let mut base_edges: Map1<(i64, S)> = FxHashMap::default();
    for row in r("rf_base") {
        let (c, i, x, m) = (s(row[1]), row[2], s(row[3]), s(row[4]));
        let by_import: Vec<S> = slice_of(&imported, &(m, x)).iter().copied().filter(|&b| is_class(b)).collect();
        let spelled: &[S] = if !by_import.is_empty() {
            &by_import
        } else if let Some(bs) = by_class.get(&(m, x)) {
            bs.as_slice()
        } else {
            slice_of(&global_class, &x)
        };
        for &b in spelled {
            for &q in slice_of(&class_own, &b) {
                push(&mut base_edges, c, (i, q));
            }
        }
    }
    let mut sub_of: Map1<S> = FxHashMap::default();
    for (&k, es) in &base_edges {
        for &(_, b) in es.as_slice() {
            push(&mut sub_of, b, k);
        }
    }
    // rf_order(c, b, route): breadth first from each class, each base at its least route.
    let mut order: FxHashMap<S, Vec<(S, String)>> = FxHashMap::default();
    for &c in &class_name {
        let mut best: FxHashMap<S, String> = FxHashMap::default();
        best.insert(c, String::new());
        let mut frontier = vec![c];
        while !frontier.is_empty() {
            let mut next: FxHashMap<S, String> = FxHashMap::default();
            for x in &frontier {
                let r0 = best[x].clone();
                for &(i, b) in slice_of(&base_edges, x) {
                    if best.contains_key(&b) {
                        continue;
                    }
                    let route = format!("{r0}{i:06}.");
                    match next.get(&b) {
                        Some(o) if shortlex(o, &route).is_le() => {}
                        _ => {
                            next.insert(b, route);
                        }
                    }
                }
            }
            frontier = next.keys().copied().collect();
            best.extend(next);
        }
        order.insert(c, best.into_iter().collect());
    }
    // rf_member_fn(b, f), rf_method(c, f, d) and rf_super_method(c, f, d): the least route's.
    let mut member_fn: Map1<S> = FxHashMap::default();
    for &q in named_fn.keys() {
        let (b, f) = split_dot(syms.text(q));
        let (b, f) = (b.to_owned(), f.to_owned());
        if let Some(b) = syms.get(&b).filter(|b| class_name.contains(b)) {
            let f = syms.sym(&f);
            push(&mut member_fn, b, f);
        }
    }
    let mut method: Map2<S> = FxHashMap::default();
    let mut super_method: Map2<S> = FxHashMap::default();
    for (&c, bs) in &order {
        for sup in [false, true] {
            let mut first: FxHashMap<S, &str> = FxHashMap::default();
            for (b, route) in bs {
                if sup && route.is_empty() {
                    continue;
                }
                for &f in slice_of(&member_fn, b) {
                    match first.get(&f) {
                        Some(o) if shortlex(o, route).is_le() => {}
                        _ => {
                            first.insert(f, route);
                        }
                    }
                }
            }
            for (f, route) in first {
                for (b, _) in bs.iter().filter(|(_, r)| r == route) {
                    scratch.clear();
                    scratch.push_str(syms.text(*b));
                    scratch.push('.');
                    scratch.push_str(syms.text(f));
                    if let Some(ds) = syms.get(&scratch).and_then(|q| named_fn.get(&q)) {
                        for &d in ds.as_slice() {
                            push(if sup { &mut super_method } else { &mut method }, (c, f), d);
                        }
                    }
                }
            }
        }
    }
    let has_method = |c: S, f: S| method.contains_key(&(c, f));

    // ---- names to definitions: rf_want and the chains from it, to a fixpoint.
    let mut want: FxHashSet<(S, i64)> = FxHashSet::default();
    let mut todo: Vec<(S, i64)> = Vec::new();
    let add = |q: S, h: i64, want: &mut FxHashSet<(S, i64)>, todo: &mut Vec<(S, i64)>| {
        if want.insert((q, h)) {
            todo.push((q, h));
        }
    };
    for &[_, form, a, b, q] in &ref_sym {
        if form == f_name {
            add(a, 0, &mut want, &mut todo);
        } else if (form == f_bare || form == f_unq) && q != empty {
            add(q, 0, &mut want, &mut todo);
        }
        if form == f_bare {
            for &q in slice_of(&declared, &(a, b)) {
                add(q, 1, &mut want, &mut todo);
            }
            if !bare_declared.contains(&(a, b)) {
                for &q in slice_of(&imported, &(a, b)) {
                    add(q, 1, &mut want, &mut todo);
                }
            }
        }
    }
    for &(_, q) in &sib_sym {
        add(q, 0, &mut want, &mut todo);
    }
    for &[_, _, x, _, m] in &unq_sym {
        for &q in slice_of(&declared, &(m, x)).iter().chain(slice_of(&imported, &(m, x))) {
            add(q, 1, &mut want, &mut todo);
        }
    }
    let mut via_import: FxHashSet<(S, S, i64)> = FxHashSet::default();
    let mut via_member: FxHashSet<(S, S, i64)> = FxHashSet::default();
    let mut walk: FxHashSet<(S, S, i64)> = FxHashSet::default();
    let mut hit: FxHashSet<(S, S, S, i64)> = FxHashSet::default();
    let mut renamed: FxHashSet<(S, S, i64)> = FxHashSet::default();
    let mut link_via: FxHashSet<(S, S, i64)> = FxHashSet::default();
    while let Some((q, h)) = todo.pop() {
        if any_named.contains(&q) {
            continue;
        }
        let (m, x) = {
            let (ms, xs) = split_dot(syms.text(q));
            if let (Some(m), Some(x)) = (syms.get(ms), syms.get(xs)) {
                (m, x)
            } else {
                scratch.clear();
                scratch.push_str(syms.text(q));
                let (ms, xs) = split_dot(&scratch);
                (syms.sym(ms), syms.sym(xs))
            }
        };
        let mut via: Vec<S> = Vec::new();
        for &t in slice_of(&imported, &(m, x)) {
            via_import.insert((q, t, h));
            via.push(t);
        }
        if !bare_imported.contains(&(m, x)) {
            for &t in slice_of(&member_import, &q) {
                via_member.insert((q, t, h));
                via.push(t);
            }
            if !member_key.contains(&q) && !opaque.contains(&q) {
                // The walk: the prefix one dot at a time, to the first something binds.
                let mut p = m;
                loop {
                    walk.insert((q, p, h));
                    if binder.contains(&p) {
                        scratch.clear();
                        scratch.push_str(syms.text(q));
                        let pl = strlen(syms.text(p));
                        let rest = substr(&scratch, pl + 1, strlen(&scratch).saturating_sub(pl + 1));
                        let rs = syms.sym(&rest);
                        hit.insert((q, p, rs, h));
                        for &t in slice_of(&alias_target, &p) {
                            let t2 = dot(syms.text(t), &rest);
                            let t2 = syms.sym(&t2);
                            renamed.insert((q, t2, h));
                            via.push(t2);
                        }
                        break;
                    }
                    let p2 = {
                        let head = split_dot(syms.text(p)).0;
                        if let Some(p2) = syms.get(head) {
                            p2
                        } else {
                            scratch.clear();
                            scratch.push_str(head);
                            syms.sym(&scratch)
                        }
                    };
                    if p2 == p {
                        break;
                    }
                    p = p2;
                }
            }
        }
        for t in via {
            if link_via.insert((q, t, h)) && h < 16 {
                add(t, h + 1, &mut want, &mut todo);
            }
        }
    }

    // ---- types: rf_fq_class, rf_type_class, rf_field_type, on what asks them.
    // rf_fq_class(q, k) over every name the types reach, to a fixpoint.
    let mut fq: FxHashMap<S, FxHashSet<S>> = FxHashMap::default();
    let fq_closure = |starts: &[S], fq: &mut FxHashMap<S, FxHashSet<S>>, syms: &mut Interner| {
        let mut reach: Vec<S> = Vec::new();
        let mut seen: FxHashSet<S> = FxHashSet::default();
        let mut stack: Vec<S> = starts.to_vec();
        while let Some(q) = stack.pop() {
            if fq.contains_key(&q) || !seen.insert(q) {
                continue;
            }
            reach.push(q);
            if !any_named.contains(&q) {
                let (m, x) = split_dot(syms.text(q));
                if let (Some(m), Some(x)) = (syms.get(m), syms.get(x)) {
                    stack.extend(slice_of(&imported, &(m, x)));
                }
            }
        }
        for &q in &reach {
            let own: FxHashSet<S> = if only_classes.contains(&q) { slice_of(&class_own, &q).iter().copied().collect() } else { FxHashSet::default() };
            fq.insert(q, own);
        }
        loop {
            let mut changed = false;
            for &q in &reach {
                if any_named.contains(&q) {
                    continue;
                }
                let (m, x) = split_dot(syms.text(q));
                let (Some(m), Some(x)) = (syms.get(m), syms.get(x)) else { continue };
                let mut more: Vec<S> = Vec::new();
                for t in slice_of(&imported, &(m, x)) {
                    more.extend(fq.get(t).into_iter().flatten().copied());
                }
                let e = fq.get_mut(&q).expect("reached");
                for k in more {
                    changed |= e.insert(k);
                }
            }
            if !changed {
                break;
            }
        }
    };
    let mut type_class_of: FxHashMap<(S, S), Vec<S>> = FxHashMap::default();
    let mut type_class = |m: S, ty: S, fq: &mut FxHashMap<S, FxHashSet<S>>, syms: &mut Interner| -> Vec<S> {
        if let Some(v) = type_class_of.get(&(m, ty)) {
            return v.clone();
        }
        let by_import = slice_of(&imported, &(m, ty));
        let named = slice_of(&class_named, &(m, ty));
        fq_closure(&by_import.iter().chain(named).copied().collect::<Vec<_>>(), fq, syms);
        let mut ks: Vec<S> = by_import.iter().flat_map(|q| fq.get(q).into_iter().flatten().copied()).collect();
        if ks.is_empty() {
            ks = named.iter().flat_map(|q| fq.get(q).into_iter().flatten().copied()).collect();
        }
        ks.sort_unstable();
        ks.dedup();
        type_class_of.insert((m, ty), ks.clone());
        ks
    };
    // rf_field_want(c, x): a "field" reference's, and each class field a hit reads (rf_class_field).
    let mut field_want: FxHashSet<(S, S)> = FxHashSet::default();
    for &[_, form, c, x, _] in &ref_sym {
        if form == f_field {
            field_want.insert((c, x));
        }
    }
    let mut class_field: Vec<(S, S, S, S)> = Vec::new();
    let mut class_link: Vec<(S, S)> = Vec::new();
    for &(q, c, rest, _) in &hit {
        if aliased.contains(&c) || !only_classes.contains(&c) {
            continue;
        }
        let rt = syms.text(rest).to_owned();
        for &k in slice_of(&class_own, &c) {
            if !rt.contains('.') {
                for &d in slice_of(&method, &(k, rest)) {
                    class_link.push((q, d));
                }
            }
            let (x, f) = split_dot(&rt);
            if !x.contains('.') {
                let (x, f) = (syms.sym(x), syms.sym(f));
                class_field.push((q, k, x, f));
                field_want.insert((k, x));
            }
        }
    }
    let unannotated = syms.sym("<unannotated>");
    let mut rx = Regexes::default();
    let mut field_type_of: FxHashMap<(S, S), Vec<(S, S)>> = FxHashMap::default();
    let mut field_type = |c: S, x: S, syms: &mut Interner, rx: &mut Regexes| -> Vec<(S, S)> {
        if let Some(v) = field_type_of.get(&(c, x)) {
            return v.clone();
        }
        let mut cands: Vec<(String, S)> = Vec::new();
        let routes = order.get(&c).map_or(&[][..], Vec::as_slice);
        for (b, route) in routes {
            for &ty in slice_of(&field_decl, &(*b, x)) {
                cands.push((format!("{route}c"), ty));
            }
        }
        if field_want.contains(&(c, x)) {
            if !refs_field.is_empty() {
                for (b, route) in routes {
                    for &ty in slice_of(&init_param, &(*b, x)).iter().filter(|&&t| t != unannotated) {
                        cands.push((format!("{route}a"), ty));
                    }
                }
            }
            for &(re, by) in &refs_field {
                let xt = syms.text(x).to_owned();
                let Some(x1) = rx.replace(&xt, syms.text(re), syms.text(by)) else { continue };
                if x1 == xt {
                    continue;
                }
                let Some(x1) = syms.get(&x1) else { continue };
                for (b, route) in routes {
                    if init_named.contains(&(*b, x)) {
                        continue;
                    }
                    for &ty in slice_of(&init_param, &(*b, x1)).iter().filter(|&&t| t != unannotated) {
                        cands.push((format!("{route}b"), ty));
                    }
                }
            }
        }
        let mut out = Vec::new();
        if let Some(least) = cands.iter().map(|(k, _)| k.as_str()).min_by(|a, b| shortlex(a, b)).map(str::to_owned) {
            let ct = syms.text(c).to_owned();
            let m = syms.sym(split_dot(&ct).0);
            for (_, ty) in cands.iter().filter(|(k, _)| *k == least) {
                if !syms.text(*ty).contains('.') && !out.contains(&(*ty, m)) {
                    out.push((*ty, m));
                }
            }
        }
        field_type_of.insert((c, x), out.clone());
        out
    };

    // rf_link(q, d): what the name names, a class's member a hit reaches, a class field's type's member, and through
    // the chains (rf_link_via) to a fixpoint.
    let mut link: FxHashMap<S, FxHashSet<S>> = FxHashMap::default();
    for &(q, _) in &want {
        for &d in slice_of(&named_sym, &q) {
            link.entry(q).or_default().insert(d);
        }
    }
    for &(q, d) in &class_link {
        link.entry(q).or_default().insert(d);
    }
    for &(q, c, x, f) in &class_field {
        for (ty, m) in field_type(c, x, syms, &mut rx) {
            for k in type_class(m, ty, &mut fq, syms) {
                for &d in slice_of(&method, &(k, f)) {
                    link.entry(q).or_default().insert(d);
                }
            }
        }
    }
    let mut via_of: Map1<S> = FxHashMap::default();
    for &(q, t, _) in &link_via {
        push(&mut via_of, q, t);
    }
    let mut more_buf: Vec<S> = Vec::new();
    loop {
        let mut changed = false;
        for (&q, ts) in &via_of {
            more_buf.clear();
            for t in ts.as_slice() {
                if let Some(ds) = link.get(t) {
                    more_buf.extend(ds.iter().copied());
                }
            }
            if more_buf.is_empty() {
                continue;
            }
            let e = link.entry(q).or_default();
            for &d in &more_buf {
                changed |= e.insert(d);
            }
        }
        if !changed {
            break;
        }
    }
    let links_of = |q: S| link.get(&q).into_iter().flatten().copied();

    // ---- each reference's definitions: rf_target, as rf_edge and reference_edge.
    let mut edge: FxHashSet<(S, S, S)> = FxHashSet::default();
    let via = |t: &str, syms: &mut Interner| syms.sym(t);
    let (v_name, v_sibling, v_bare, v_unq, v_self, v_super, v_field, v_type) =
        (via("name", syms), via("sibling", syms), via("bare", syms), via("unqualified", syms), via("self", syms), via("super", syms), via("field", syms), via("param_type", syms));
    // The ways a bare or unqualified name names its definitions (rf_target's and rf_open's bodies alike).
    let bare_names = |m: S, x: S, q: S| -> Vec<S> {
        let mut qs: Vec<S> = slice_of(&declared, &(m, x)).to_vec();
        if !bare_declared.contains(&(m, x)) {
            qs.extend_from_slice(slice_of(&imported, &(m, x)));
            if q != empty && !bare_imported.contains(&(m, x)) {
                qs.push(q);
            }
        }
        qs
    };
    for &(t, q) in &sib_sym {
        for d in links_of(q) {
            edge.insert((t, d, v_sibling));
        }
    }
    let mut compose_at: FxHashMap<(S, S), Vec<(String, S)>> = FxHashMap::default();
    for &[t, form, a, b, q] in &ref_sym {
        if form == f_name {
            for d in links_of(a) {
                edge.insert((t, d, v_name));
            }
        } else if form == f_bare {
            for q in bare_names(a, b, q) {
                for d in links_of(q) {
                    edge.insert((t, d, v_bare));
                }
            }
        } else if form == f_unq {
            if own_fn.contains(&(a, b)) {
                scratch.clear();
                scratch.push_str(syms.text(a));
                scratch.push('.');
                scratch.push_str(syms.text(b));
                if let Some(ds) = syms.get(&scratch).and_then(|q| named_sym.get(&q)) {
                    for &d in ds.as_slice() {
                        edge.insert((t, d, v_unq));
                    }
                }
            }
        } else if form == f_self {
            let (c, f) = (a, b);
            for &d in slice_of(&method, &(c, f)) {
                edge.insert((t, d, v_self));
            }
            if !has_method(c, f) {
                let ats = compose_at.entry((c, f)).or_insert_with(|| {
                    let mut ats = Vec::new();
                    for &k in slice_of(&sub_of, &c) {
                        for &(i, b2) in slice_of(&base_edges, &k) {
                            if b2 != c && has_method(b2, f) {
                                ats.push((format!("{}\t{:06}", syms.text(k), i), b2));
                            }
                        }
                    }
                    ats
                });
                if let Some(least) = ats.iter().map(|(k, _)| k.as_str()).min().map(str::to_owned) {
                    for (_, b2) in ats.iter().filter(|(k, _)| *k == least) {
                        for &d in slice_of(&method, &(*b2, f)) {
                            edge.insert((t, d, v_self));
                        }
                    }
                }
            }
        } else if form == f_super {
            for &d in slice_of(&super_method, &(a, b)) {
                edge.insert((t, d, v_super));
            }
        } else if form == f_field {
            for (ty, m) in field_type(a, b, syms, &mut rx) {
                for k in type_class(m, ty, &mut fq, syms) {
                    for &d in slice_of(&method, &(k, q)) {
                        edge.insert((t, d, v_field));
                    }
                }
            }
        } else if form == f_type {
            for k in type_class(a, b, &mut fq, syms) {
                for &d in slice_of(&method, &(k, q)) {
                    edge.insert((t, d, v_type));
                }
            }
        }
    }
    for &[t, c, x, q, m] in &unq_sym {
        if own_fn.contains(&(c, x)) {
            continue;
        }
        for q in bare_names(m, x, q) {
            for d in links_of(q) {
                edge.insert((t, d, v_unq));
            }
        }
    }

    // ---- open definitions: rf_open_name to a fixpoint, then rf_open.
    let file_open: FxHashSet<i64> = r("rf_file_open").map(|row| row[0]).collect();
    let mut open_doc_names: FxHashSet<S> = FxHashSet::default();
    for row in r("rf_doc_name") {
        if file_open.contains(&row[0]) {
            open_doc_names.insert(s(row[1]));
        }
    }
    let mut open_name: FxHashSet<S> = FxHashSet::default();
    for &(q, _) in &want {
        if any_named.contains(&q) || !opaque.contains(&q) {
            continue;
        }
        let (m, x) = split_dot(syms.text(q));
        if !syms.get(m).zip(syms.get(x)).is_some_and(|mx| bare_imported.contains(&mx)) {
            open_name.insert(q);
        }
    }
    for &(q, p, _, _) in &hit {
        if aliased.contains(&p) {
            continue;
        }
        let named = any_named.contains(&p);
        if (named && !only_classes.contains(&p)) || (!named && opaque.contains(&p)) || (!named && !opaque.contains(&p) && open_doc_names.contains(&p)) {
            open_name.insert(q);
        }
    }
    for &(q, _, h) in &link_via {
        if h == 16 {
            open_name.insert(q);
        }
    }
    loop {
        let mut changed = false;
        for &(q, t, _) in &link_via {
            if open_name.contains(&t) && open_name.insert(q) {
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    let mut open: FxHashSet<S> = r("rf_sym_open").map(|row| s(row[1])).collect();
    for &(t, q) in &sib_sym {
        if open_name.contains(&q) {
            open.insert(t);
        }
    }
    for &[t, form, a, b, q] in &ref_sym {
        if (form == f_name && open_name.contains(&a)) || (form == f_bare && bare_names(a, b, q).iter().any(|q| open_name.contains(q))) {
            open.insert(t);
        }
    }
    for &[t, c, x, q, m] in &unq_sym {
        if !own_fn.contains(&(c, x)) && bare_names(m, x, q).iter().any(|q| open_name.contains(q)) {
            open.insert(t);
        }
    }

    // ---- the exits' rows, each sorted (flat fixed-width arrays: zero per-row heap Vec allocations).
    let mut rows: Vec<Vec<i64>> = vec![Vec::new(); LINKS_EXITS.len()];
    let i = |x: S| i64::from(x);
    fn put_arr<const W: usize>(rows: &mut [Vec<i64>], e: usize, mut all: Vec<[i64; W]>) {
        all.sort_unstable();
        let mut flat = Vec::with_capacity(all.len() * W);
        for r in all {
            flat.extend_from_slice(&r);
        }
        rows[e] = flat;
    }
    put_arr(&mut rows, X_EDGE, edge.iter().map(|&(t, d, v)| [i(t), i(d), i(v)]).collect());
    put_arr(&mut rows, X_OPEN, open.iter().map(|&t| [i(t)]).collect());
    put_arr(&mut rows, X_WANT, want.iter().map(|&(q, h)| [i(q), h]).collect());
    put_arr(&mut rows, X_HIT, hit.iter().map(|&(q, p, r, h)| [i(q), i(p), i(r), h]).collect());
    put_arr(&mut rows, X_LINK_VIA, link_via.iter().map(|&(q, t, h)| [i(q), i(t), h]).collect());
    put_arr(&mut rows, X_BARE_IMPORTED, bare_imported.iter().map(|&(m, x)| [i(m), i(x)]).collect());
    put_arr(&mut rows, X_VIA_IMPORT, via_import.iter().map(|&(q, t, h)| [i(q), i(t), h]).collect());
    put_arr(&mut rows, X_VIA_MEMBER, via_member.iter().map(|&(q, t, h)| [i(q), i(t), h]).collect());
    put_arr(&mut rows, X_WALK, walk.iter().map(|&(q, p, h)| [i(q), i(p), h]).collect());
    put_arr(&mut rows, X_RENAMED, renamed.iter().map(|&(q, t, h)| [i(q), i(t), h]).collect());
    put_arr(&mut rows, X_MODULE_ALIAS, module_alias_rows.iter().map(|&(d, t)| [d, i(t)]).collect());
    put_arr(&mut rows, X_ALIAS_TARGET, alias_target_rows.iter().map(|&(d, p, t)| [d, i(p), i(t)]).collect());
    put_arr(&mut rows, X_ALIASED, aliased_rows.iter().map(|&(d, p)| [d, i(p)]).collect());
    put_arr(&mut rows, X_BINDER, binder_rows.iter().map(|&(d, p)| [d, i(p)]).collect());
    Ok(rows)
}
