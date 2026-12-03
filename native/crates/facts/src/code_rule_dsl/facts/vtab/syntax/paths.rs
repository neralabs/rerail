//! Node paths (decision 0722): a node named by its granule and the steps down to it, coded by its language's tables
//! (`path_tables`, each language's source).
//!
//! This part holds what both directions read: a parent's **path children** (its named children, extras such as
//! comments left out, ERROR and MISSING nodes kept), each one's slot, and each grammar's tables made into codes by kind
//! and field once (`Codes`, held by its `Dialect`).

use crate::code_rule_dsl::facts::core::FactsIn;
use rerail_lang::code_rule_dsl::path_tables::PathTables;
use rustc_hash::FxHashMap;
use std::collections::HashMap;

/// The flags (`FactsIn::flags`) of a named node and of an extra.
const NAMED: u8 = 1;
const EXTRA: u8 = 2;

/// Whether node `c` is a path child of its parent: named, and no extra.
pub fn is_path_child(f: FactsIn<'_>, c: u32) -> bool {
    f.flags(c) & (NAMED | EXTRA) == NAMED
}

/// Node `id`'s path children in order, each with its field (0 for none).
pub fn path_children(f: FactsIn<'_>, id: u32, mut each: impl FnMut(u32, u16)) {
    f.each_child_field(id, |c, field| {
        if is_path_child(f, c) {
            each(c, field);
        }
    });
}

/// A slot of a parent kind as its grammar's codes: its field id (0 for none), whether it is kind-grouped, and its kinds
/// by name, most frequent first.
#[derive(Debug)]
pub struct SlotCode {
    pub field: u16,
    pub grouped: bool,
    pub kinds: Vec<&'static str>,
    /// Each kind's rank in `kinds`.
    pub rank: HashMap<&'static str, u32>,
}

/// A parent kind's slots, in its table's order.
#[derive(Debug, Default)]
pub struct ParentCode {
    pub slots: Vec<SlotCode>,
}

impl ParentCode {
    /// The index of the slot of `field`, if the table lists it.
    pub fn slot(&self, field: u16) -> Option<usize> {
        self.slots.iter().position(|s| s.field == field)
    }
}

/// A grammar's node path tables as its codes (`Dialect::paths`): each parent kind's, by kind code; a kind the tables
/// do not list has none, and all its children take the escape.
#[derive(Debug, Default)]
pub struct Codes {
    parents: Vec<Option<std::sync::Arc<ParentCode>>>,
    /// The grammar's field count: an escaped slot's field id is coded in `field_bits`.
    pub field_bits: u32,
    /// An escaped kind's code is coded in `kind_bits`: the grammar's codes, then one for ERROR.
    pub kind_bits: u32,
}

/// The bits a fixed-width code over `n` values takes.
pub fn width(n: usize) -> u32 {
    if n <= 1 { 0 } else { usize::BITS - (n - 1).leading_zeros() }
}

impl Codes {
    /// `tables` as the codes of a grammar of `kinds` kind names by code (`Dialect::names`) and `fields` field names by
    /// id (from 1); a name the grammar lacks is left out, so one family's tables serve each of its grammars.
    pub fn new(tables: &PathTables, kinds: &[&'static str], fields: &dyn Fn(&str) -> Option<u16>, field_count: usize) -> Codes {
        let mut by_name: HashMap<&str, std::sync::Arc<ParentCode>> = HashMap::new();
        let known: std::collections::HashSet<&str> = kinds.iter().copied().filter(|k| !k.is_empty()).collect();
        for p in tables.parents {
            if !known.contains(p.kind) {
                continue;
            }
            let slots = p
                .slots
                .iter()
                .filter_map(|s| {
                    let field = if s.field.is_empty() { 0 } else { fields(s.field)? };
                    let kinds: Vec<&'static str> = s.kinds.iter().copied().filter(|k| known.contains(k)).collect();
                    let rank = kinds.iter().enumerate().map(|(r, &k)| (k, r as u32)).collect();
                    Some(SlotCode { field, grouped: s.grouped, kinds, rank })
                })
                .collect();
            by_name.insert(p.kind, std::sync::Arc::new(ParentCode { slots }));
        }
        let parents = kinds.iter().map(|k| by_name.get(k).cloned()).collect();
        Codes { parents, field_bits: width(field_count + 1), kind_bits: width(kinds.len() + 1) }
    }

    /// The slots of parent kind `code`, where the tables list it.
    pub fn parent(&self, code: u16) -> Option<&ParentCode> {
        self.parents.get(usize::from(code)).and_then(|p| p.as_deref())
    }
}

/// What a sample's trees hold, slot by slot (`node-path-table`): each slot's children, the most one node's slot held,
/// and its children's kinds, counted.
#[derive(Default)]
pub struct Census {
    pub slots: std::collections::BTreeMap<(&'static str, &'static str), SlotCount>,
}

#[derive(Default)]
pub struct SlotCount {
    pub children: u64,
    pub most: u32,
    pub kinds: std::collections::BTreeMap<&'static str, u64>,
}

impl Census {
    /// Counts the slots of `f`'s tree: from its root, each path child's (`path_children`).
    pub fn add(&mut self, f: FactsIn<'_>, dialect: &super::Dialect) {
        if f.is_empty() {
            return;
        }
        let mut stack = vec![0u32];
        let mut here: Vec<(u16, u32)> = Vec::new();
        while let Some(p) = stack.pop() {
            let parent = dialect.code_name(dialect.code(f, p));
            here.clear();
            path_children(f, p, |c, field| {
                let name = if field == 0 { "" } else { dialect.catalog.field_name(field).unwrap_or("") };
                let s = self.slots.entry((parent, name)).or_default();
                s.children += 1;
                let kind = dialect.code_name(dialect.code(f, c));
                if kind != "ERROR" {
                    *s.kinds.entry(kind).or_default() += 1;
                }
                match here.iter_mut().find(|(g, _)| *g == field) {
                    Some((_, n)) => *n += 1,
                    None => here.push((field, 1)),
                }
                stack.push(c);
            });
            for &(field, n) in &here {
                let name = if field == 0 { "" } else { dialect.catalog.field_name(field).unwrap_or("") };
                let s = self.slots.get_mut(&(parent, name)).expect("counted");
                s.most = s.most.max(n);
            }
        }
    }
}

/// A grammar's node types (tree-sitter's `node-types.json`), as slots: each named kind's fields and children in no
/// field, each with the named kinds it may hold (supertypes expanded) and whether it holds several.
pub fn node_type_slots(json: &serde_json::Value) -> std::collections::BTreeMap<(String, String), (bool, std::collections::BTreeSet<String>)> {
    use std::collections::{BTreeMap, BTreeSet};
    let types = json.as_array().map_or(&[][..], Vec::as_slice);
    let mut sup: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for t in types {
        if let (Some(name), Some(subs)) = (t["type"].as_str(), t["subtypes"].as_array()) {
            sup.insert(name, subs.iter().filter(|s| s["named"] == true).filter_map(|s| s["type"].as_str()).collect());
        }
    }
    fn expand<'a>(t: &'a str, sup: &BTreeMap<&'a str, Vec<&'a str>>, seen: &mut Vec<&'a str>, out: &mut BTreeSet<String>) {
        match sup.get(t) {
            Some(subs) if !seen.contains(&t) => {
                seen.push(t);
                for s in subs {
                    expand(s, sup, seen, out);
                }
                seen.pop();
            }
            Some(_) => {}
            None => {
                out.insert(t.to_owned());
            }
        }
    }
    let mut slots = BTreeMap::new();
    for t in types {
        let Some(name) = t["type"].as_str() else { continue };
        if t["named"] != true || t.get("subtypes").is_some() {
            continue;
        }
        let mut add = |field: &str, spec: &serde_json::Value| {
            let mut kinds = BTreeSet::new();
            for k in spec["types"].as_array().map_or(&[][..], Vec::as_slice).iter().filter(|k| k["named"] == true) {
                if let Some(k) = k["type"].as_str() {
                    expand(k, &sup, &mut Vec::new(), &mut kinds);
                }
            }
            slots.insert((name.to_owned(), field.to_owned()), (spec["multiple"] == true, kinds));
        };
        if let Some(fields) = t["fields"].as_object() {
            for (f, spec) in fields {
                add(f, spec);
            }
        }
        if let Some(children) = t.get("children") {
            add("", children);
        }
    }
    slots
}

/// The Rust of a language's slots (`PathTables::parents`, `node-path-table`): every parent kind the sample or the node
/// types have, by name; its slots, the sample's most frequent first, then those it never had; a field is kind-grouped
/// where it holds several children (in its node types, or once in the sample), children in no field where the parent
/// is one of `lists`; a grouped slot's kinds the same way. A kind or field the family's grammars lack (`kind`, `field`:
/// a node type of another version of a grammar) is left out.
pub fn table_source(census: &Census, node_types: &[serde_json::Value], lists: &[&str], kind: &dyn Fn(&str) -> bool, field: &dyn Fn(&str) -> bool, header: &str) -> String {
    use std::collections::{BTreeMap, BTreeSet};
    let typed: Vec<_> = node_types.iter().map(node_type_slots).collect();
    // (parent, field) → (children seen, held several, kinds seen by count, kinds the node types allow)
    let mut slots: BTreeMap<(String, String), (u64, bool, BTreeMap<String, u64>, BTreeSet<String>)> = BTreeMap::new();
    for ((p, f), s) in &census.slots {
        let e = slots.entry(((*p).to_owned(), (*f).to_owned())).or_default();
        e.0 += s.children;
        e.1 |= s.most > 1;
        for (k, n) in &s.kinds {
            *e.2.entry((*k).to_owned()).or_default() += n;
        }
    }
    for t in &typed {
        for (key, (multiple, kinds)) in t {
            if !kind(&key.0) || !(key.1.is_empty() || field(&key.1)) {
                continue;
            }
            let e = slots.entry(key.clone()).or_default();
            e.1 |= *multiple;
            e.3.extend(kinds.iter().filter(|k| kind(k)).cloned());
        }
    }
    let mut parents: BTreeMap<&str, Vec<(&str, &(u64, bool, BTreeMap<String, u64>, BTreeSet<String>))>> = BTreeMap::new();
    for ((p, f), e) in &slots {
        parents.entry(p.as_str()).or_default().push((f.as_str(), e));
    }
    let quote = |s: &str| format!("{s:?}");
    let mut out = String::from(header);
    out.push_str("{\n    use ::rerail_lang::code_rule_dsl::path_tables::{PathParent as P, PathSlot as S};\n    &[\n");
    for (p, mut fs) in parents {
        fs.sort_by(|(a, x), (b, y)| y.0.cmp(&x.0).then(a.cmp(b)));
        out.push_str(&format!("        P {{ kind: {}, slots: &[\n", quote(p)));
        for (f, (_, several, seen, allowed)) in fs {
            let grouped = if f.is_empty() { lists.contains(&p) } else { *several };
            let kinds = if grouped {
                let mut ks: Vec<(&String, u64)> = seen.iter().map(|(k, n)| (k, *n)).collect();
                ks.sort_by(|(a, x), (b, y)| y.cmp(x).then(a.cmp(b)));
                let mut names: Vec<&str> = ks.iter().map(|(k, _)| k.as_str()).collect();
                names.extend(allowed.iter().filter(|k| !seen.contains_key(*k)).map(String::as_str));
                format!("&[{}]", names.iter().map(|k| quote(k)).collect::<Vec<_>>().join(", "))
            } else {
                "&[]".to_owned()
            };
            out.push_str(&format!("            S {{ field: {}, grouped: {grouped}, kinds: {kinds} }},\n", quote(f)));
        }
        out.push_str("        ] },\n");
    }
    out.push_str("    ]\n}\n");
    out
}

/// A path's steps as bits, the first step's first bit first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Bits(pub Vec<bool>);

impl Bits {
    /// `v`'s low `n` bits, its highest first.
    fn put(&mut self, v: u64, n: u32) {
        self.0.extend((0..n).rev().map(|i| v >> i & 1 != 0));
    }
    /// `v` in Elias gamma: `v + 1`'s length less one in zeros, then `v + 1`.
    fn gamma(&mut self, v: u32) {
        let x = u64::from(v) + 1;
        let n = u64::BITS - x.leading_zeros();
        self.put(0, n - 1);
        self.put(x, n);
    }
    pub fn len(&self) -> u32 {
        self.0.len() as u32
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    /// As hex digits, padded with zero bits to a whole digit (an anchor's text: its length says where they end).
    pub fn hex(&self) -> String {
        self.0.chunks(4).map(|c| char::from_digit(c.iter().enumerate().fold(0, |a, (i, &b)| a | u32::from(b) << (3 - i)), 16).unwrap()).collect()
    }
    /// `hex`'s inverse: the first `n` bits of `digits`.
    pub fn of_hex(digits: &str, n: u32) -> Option<Bits> {
        let mut b = Bits::default();
        for d in digits.chars() {
            b.put(u64::from(d.to_digit(16)?), 4);
        }
        (b.len() >= n && b.len() < n + 4).then(|| {
            b.0.truncate(n as usize);
            b
        })
    }
}

/// Bits read from the first: `None` past the end.
struct Reader<'a> {
    bits: &'a [bool],
    at: usize,
}

impl Reader<'_> {
    fn get(&mut self, n: u32) -> Option<u64> {
        let end = self.at.checked_add(n as usize).filter(|&e| e <= self.bits.len())?;
        let v = self.bits[self.at..end].iter().fold(0u64, |a, &b| a << 1 | u64::from(b));
        self.at = end;
        Some(v)
    }
    fn gamma(&mut self) -> Option<u32> {
        let mut zeros = 0;
        while !*self.bits.get(self.at)? {
            zeros += 1;
            self.at += 1;
            if zeros > 32 {
                return None;
            }
        }
        u32::try_from(self.get(zeros + 1)? - 1).ok()
    }
    fn done(&self) -> bool {
        self.at == self.bits.len()
    }
}

/// A parent's path children as its steps read them: each child, its slot's index in the parent's codes (`None`: a
/// slot the table lacks), its field and its kind code (ERROR's is the grammar's kind count).
struct Children {
    kids: Vec<(u32, Option<usize>, u16, u16)>,
    escaped: bool,
}

fn children_of(f: FactsIn<'_>, dialect: &super::Dialect, q: u32) -> Children {
    let parent = dialect.paths.parent(dialect.code(f, q));
    let mut kids = Vec::new();
    path_children(f, q, |c, field| {
        let code = dialect.code(f, c);
        let code = if code == u16::MAX { dialect.names.len() as u16 } else { code };
        kids.push((c, parent.and_then(|p| p.slot(field)), field, code));
    });
    let escaped = kids.iter().any(|k| k.1.is_none());
    Children { kids, escaped }
}

/// A parent's path children and each one's step (decision 0722 §2, as built), made in one pass: a slot's ordinals
/// counted as they go, so a parent of many children costs one read of them, not one each. Its only child, where that
/// step costs no bits (one child, in its kind's one slot, not kind-grouped): a path down a run of them codes how far it
/// goes as one number (`DocPaths::down`), or the decoder could not tell a node from its only child. Steps are prefix
/// free among siblings, so a step is read by its bits (`by_bits`).
pub struct Steps {
    pub kids: Vec<u32>,
    pub bits: Vec<Bits>,
    pub only: Option<u32>,
    by_bits: FxHashMap<Vec<bool>, u32>,
    index: FxHashMap<u32, u32>,
    longest: usize,
}

/// What a parent's steps are written into (`steps_into`): the bits (`Bits`), or their count alone (`Len`).
trait Sink: Default {
    fn put(&mut self, v: u64, n: u32);
    fn gamma(&mut self, v: u32);
    /// The bits written.
    fn bits(&self) -> u32;
}

impl Sink for Bits {
    fn put(&mut self, v: u64, n: u32) {
        Bits::put(self, v, n)
    }
    fn gamma(&mut self, v: u32) {
        Bits::gamma(self, v)
    }
    fn bits(&self) -> u32 {
        self.len()
    }
}

/// A step's bits as a number and its length (`DocPaths::anchors` places anchors by lengths, and keeps each node's low
/// bits): the bits past the low 64 are lost, and a step that long is never a word's (`WORD_STEPS`).
#[derive(Default, Clone, Copy)]
struct Len(u32, u64);

/// `v` with `n` bits put after it: `0` where they push all of it out.
fn shl(v: u64, n: u32) -> u64 {
    v.checked_shl(n).unwrap_or(0)
}

impl Sink for Len {
    fn put(&mut self, v: u64, n: u32) {
        self.0 += n;
        self.1 = shl(self.1, n) | if n >= 64 { v } else { v & ((1u64 << n) - 1) };
    }
    fn gamma(&mut self, v: u32) {
        // `Bits::gamma`: `v + 1`'s length less one in zeros, then `v + 1`.
        let n = gamma_len(v + 1);
        self.0 += n;
        self.1 = shl(self.1, n) | (u64::from(v) + 1);
    }
    fn bits(&self) -> u32 {
        self.0
    }
}

/// Parent `q`'s children and each one's step, written into `B`: the encoding of a step (`Steps::of`'s bits, read when
/// a path is decoded), `step_to`'s for one child.
fn steps_into<B: Sink>(f: FactsIn<'_>, dialect: &super::Dialect, q: u32) -> (Children, Vec<B>) {
    let ch = children_of(f, dialect, q);
    let mut bits = Vec::new();
    steps_of(dialect, dialect.code(f, q), &ch, &mut Tallies::default(), &mut bits);
    (ch, bits)
}

/// A parent's counts as its steps are made (`steps_of`).
#[derive(Default)]
struct Tallies {
    held: Tally<u16>,
    in_slot: Tally<u16>,
    of_kind: Tally<(u16, u16)>,
}

/// A running count by key: few keys a parent (its fields, its fields' kinds), found by a scan of them.
#[derive(Default)]
struct Tally<K>(Vec<(K, u32)>);

impl<K: PartialEq + Copy> Tally<K> {
    /// The count of `k` so far, then one more.
    fn bump(&mut self, k: K) -> u32 {
        match self.0.iter_mut().find(|e| e.0 == k) {
            Some(e) => {
                e.1 += 1;
                e.1 - 1
            }
            None => {
                self.0.push((k, 1));
                0
            }
        }
    }
    fn get(&self, k: K) -> u32 {
        self.0.iter().find(|e| e.0 == k).map_or(0, |e| e.1)
    }
}

/// The steps to its children `ch` of a parent of kind code `code` into `bits` (`steps_into`'s), counted in `t`.
fn steps_of<B: Sink>(dialect: &super::Dialect, code: u16, ch: &Children, t: &mut Tallies, bits: &mut Vec<B>) {
    let codes = &dialect.paths;
    let parent = codes.parent(code);
    let n = parent.map_or(0, |p| p.slots.len());
    let w = width(if ch.escaped { n + 1 } else { n });
    let Tallies { held, in_slot, of_kind, .. } = t;
    held.0.clear();
    in_slot.0.clear();
    of_kind.0.clear();
    for k in &ch.kids {
        held.bump(k.2);
    }
    bits.clear();
    bits.reserve(ch.kids.len());
    for &(_, slot, field, kind) in &ch.kids {
        let mut b = B::default();
        match slot {
            Some(s) => b.put(s as u64, w),
            None => {
                b.put(n as u64, w);
                b.put(u64::from(field), codes.field_bits);
            }
        }
        let ordinal = in_slot.bump(field);
        let ordinal_kind = of_kind.bump((field, kind));
        match slot.and_then(|s| parent.map(|p| &p.slots[s])).filter(|s| s.grouped) {
            Some(sc) => {
                let name = dialect.code_name(if usize::from(kind) == dialect.names.len() { u16::MAX } else { kind });
                match sc.rank.get(name) {
                    Some(&r) => b.gamma(r),
                    None => {
                        b.gamma(sc.kinds.len() as u32);
                        b.put(u64::from(kind), codes.kind_bits);
                    }
                }
                b.gamma(ordinal_kind);
            }
            None if held.get(field) > 1 => b.gamma(ordinal),
            None => {}
        }
        bits.push(b);
    }
}

/// The step from parent `q` to its path child `c`, written into `B` (`steps_into`'s, for that child alone), and whether
/// `c` is `q`'s only child (`Steps::only`: its one path child, its step no bits). `None` where `c` is no path child of
/// `q`. Two reads of `q`'s children, nothing kept: a path is made from its own chain (`chain_cuts`, `DocPaths::down`).
fn step_to<B: Sink>(f: FactsIn<'_>, dialect: &super::Dialect, q: u32, c: u32) -> Option<(B, bool)> {
    let codes = &dialect.paths;
    let parent = codes.parent(dialect.code(f, q));
    let n = parent.map_or(0, |p| p.slots.len());
    let code_of = |x: u32| {
        let code = dialect.code(f, x);
        if code == u16::MAX { dialect.names.len() as u16 } else { code }
    };
    // `c`'s field and kind; then its siblings in its field before it (and of its kind there), and all of them.
    let (mut at, mut kids, mut escaped) = (None, 0u32, false);
    path_children(f, q, |x, field| {
        kids += 1;
        escaped |= parent.and_then(|p| p.slot(field)).is_none();
        if x == c {
            at = Some((field, code_of(x)));
        }
    });
    let (field, kind) = at?;
    let (mut ordinal, mut ordinal_kind, mut held, mut past) = (0u32, 0u32, 0u32, false);
    path_children(f, q, |x, fd| {
        past |= x == c;
        if fd == field {
            held += 1;
            if !past {
                ordinal += 1;
                ordinal_kind += u32::from(code_of(x) == kind);
            }
        }
    });
    let slot = parent.and_then(|p| p.slot(field));
    let w = width(if escaped { n + 1 } else { n });
    let mut b = B::default();
    match slot {
        Some(sl) => b.put(sl as u64, w),
        None => {
            b.put(n as u64, w);
            b.put(u64::from(field), codes.field_bits);
        }
    }
    match slot.and_then(|sl| parent.map(|p| &p.slots[sl])).filter(|sc| sc.grouped) {
        Some(sc) => {
            let name = dialect.code_name(if usize::from(kind) == dialect.names.len() { u16::MAX } else { kind });
            match sc.rank.get(name) {
                Some(&r) => b.gamma(r),
                None => {
                    b.gamma(sc.kinds.len() as u32);
                    b.put(u64::from(kind), codes.kind_bits);
                }
            }
            b.gamma(ordinal_kind);
        }
        None if held > 1 => b.gamma(ordinal),
        None => {}
    }
    let empty = b.bits() == 0;
    Some((b, kids == 1 && empty))
}

/// The anchors on a node's path, by their index in its `chain` (the nodes from the granule's `start` down to it;
/// decision 0722 §5, amended): down the chain from the start, where a node's steps from its base would pass a word, its
/// deepest ancestor within `ANCHOR_REACH` bits of that base becomes an anchor (the shallowest below the base where none
/// is), again until its steps fit. Of the chain alone: no other node of the granule moves its base, so a path is made
/// from its own chain, each parent's children read once, and nothing is kept.
fn chain_cuts(f: FactsIn<'_>, dialect: &super::Dialect, start: u32, chain: &[u32]) -> Vec<usize> {
    // Each chain node's step from its parent, as a length, and whether it is its parent's only child; its bits from
    // its base.
    let lens: Vec<Option<(Len, bool)>> = (0..chain.len()).map(|i| step_to::<Len>(f, dialect, if i == 0 { start } else { chain[i - 1] }, chain[i])).collect();
    cuts_of(&lens)
}

/// `chain_cuts`, each chain node's step given (its length, and whether it is its parent's only child).
fn cuts_of(lens: &[Option<(Len, bool)>]) -> Vec<usize> {
    let (mut cuts, mut downs): (Vec<usize>, Vec<Down>) = (Vec::new(), Vec::with_capacity(lens.len()));
    let base_of = |cuts: &[usize]| cuts.last().map_or(0, |&c| c + 1);
    for i in 0..lens.len() {
        let before = if i == base_of(&cuts) { Down::START } else { downs[i - 1] };
        downs.push(before.then(lens[i]));
        loop {
            let base = base_of(&cuts);
            if base > i || downs[i].len() <= WORD_STEPS {
                break;
            }
            // Within reach of the base: the deepest strictly above the node; else the shallowest below the base.
            let a = (base..i).take_while(|&k| downs[k].len() <= ANCHOR_REACH).last().unwrap_or(base);
            cuts.push(a);
            // Below the new anchor, each node's bits are from it.
            for k in a + 1..=i {
                downs[k] = if k == a + 1 { Down::START } else { downs[k - 1] }.then(lens[k]);
            }
        }
    }
    cuts
}

/// SPIKE (design "E steps from the tape"): what format 17 would hold of a document's E steps, made here by one pass
/// over its parents as its writer would make it. The nodes whose E ordinal (within their kind in a kind-grouped slot,
/// else within their field) is not their held place, with it; the parents with a path child in a field their table
/// lacks (or no table).
pub struct EOrds {
    differ: Vec<(u32, u32)>,
    escaped: Vec<u32>,
    /// Read from the tape's E list (`g17::e_list`), its writer's: nothing made here.
    tape: bool,
}

/// SPIKE: language `tag`'s E plan for format 17's writer (`g17::EPlan`), from its node path tables (`Codes`).
pub fn e_plan(tag: u8) -> Option<rerail_tape_format::f16::g17::EPlan> {
    let d = super::Dialect::new(tag).ok()?;
    let fields = d.catalog.field_count() + 1;
    let (mut rows, mut slots) = (Vec::with_capacity(d.names.len()), Vec::new());
    for k in 0..d.names.len() {
        match d.paths.parent(k as u16) {
            Some(p) => {
                rows.push((slots.len() / fields) as u32);
                slots.extend((0..fields).map(|f| p.slot(f as u16).map_or(0u8, |s| if p.slots[s].grouped { 2 } else { 1 })));
            }
            None => rows.push(u32::MAX),
        }
    }
    Some(rerail_tape_format::f16::g17::EPlan { fields, rows, slots })
}

impl EOrds {
    /// The tape's E list, where its writer laid one.
    pub fn from_tape(f: FactsIn<'_>) -> Option<EOrds> {
        f.held_e(0).map(|_| EOrds { differ: Vec::new(), escaped: Vec::new(), tape: true })
    }
    pub fn of(f: FactsIn<'_>, dialect: &super::Dialect) -> EOrds {
        let codes = &dialect.paths;
        let (mut differ, mut escaped) = (Vec::new(), Vec::new());
        let mut in_field: Vec<(u16, u32)> = Vec::new();
        let mut in_kind: Vec<((u16, u16), u32)> = Vec::new();
        let mut kids: Vec<(u32, u32, u16, bool)> = Vec::new();
        for q in 0..f.len() as u32 {
            let parent = codes.parent(dialect.code(f, q));
            in_field.clear();
            in_kind.clear();
            kids.clear();
            let mut esc = false;
            path_children(f, q, |c, field| {
                let slot = parent.and_then(|p| p.slot(field));
                esc |= slot.is_none();
                let grouped = slot.is_some_and(|sl| parent.is_some_and(|p| p.slots[sl].grouped));
                let n = match in_field.iter_mut().find(|e| e.0 == field) {
                    Some(e) => { e.1 += 1; e.1 - 1 }
                    None => { in_field.push((field, 1)); 0 }
                };
                let e = if grouped {
                    let code = dialect.code(f, c);
                    match in_kind.iter_mut().find(|e| e.0 == (field, code)) {
                        Some(e) => { e.1 += 1; e.1 - 1 }
                        None => { in_kind.push(((field, code), 1)); 0 }
                    }
                } else { n };
                kids.push((c, e, field, grouped));
            });
            if esc && !kids.is_empty() {
                escaped.push(q);
            }
            // Only a step that codes its ordinal: in a kind-grouped slot, or a slot holding more than one child.
            for &(c, e, field, grouped) in &kids {
                let coded = grouped || in_field.iter().any(|x| x.0 == field && x.1 > 1);
                if coded && e != f.place(c) {
                    differ.push((c, e));
                }
            }
        }
        differ.sort_unstable();
        EOrds { differ, escaped, tape: false }
    }
    /// The entries (nodes whose E ordinal is not their place) and the escaped parents.
    pub fn sizes(&self) -> (usize, usize) {
        (self.differ.len(), self.escaped.len())
    }
    /// A coded step's ordinal: its entry's, else its place.
    fn ordinal(&self, f: FactsIn<'_>, c: u32) -> (u32, bool) {
        if self.tape {
            return match f.held_e(c).flatten() {
                Some(o) => (o, true),
                None => (f.place(c), false),
            };
        }
        match self.differ.binary_search_by_key(&c, |e| e.0) {
            Ok(i) => (self.differ[i].1, true),
            Err(_) => (f.place(c), false),
        }
    }
}

/// SPIKE: the path child of `q` before `c`: the node before `c` in preorder, climbed to `q`'s child.
fn prev_path_sibling(f: FactsIn<'_>, q: u32, mut c: u32) -> Option<u32> {
    loop {
        if c == q + 1 || c == 0 {
            return None;
        }
        let mut y = c - 1;
        while f.parent(y)? != q {
            y = f.parent(y)?;
        }
        if is_path_child(f, y) {
            return Some(y);
        }
        c = y;
    }
}

/// SPIKE: `step_to` from reads (`EOrds`): the child's field and slot, its kind and rank, its ordinal (its place, or
/// the list's), whether its slot holds more than one (its ordinal, or its next path sibling's field), the parent's
/// escape (the list). No sibling is read but the next.
fn step_at<B: Sink>(f: FactsIn<'_>, dialect: &super::Dialect, eo: &EOrds, q: u32, c: u32) -> Option<(B, bool)> {
    if !is_path_child(f, c) || f.parent(c) != Some(q) {
        return None;
    }
    let codes = &dialect.paths;
    let parent = codes.parent(dialect.code(f, q));
    let n = parent.map_or(0, |p| p.slots.len());
    let field = f.field(c);
    let escaped = if eo.tape { f.held_e_escaped(q) == Some(true) } else { eo.escaped.binary_search(&q).is_ok() };
    let slot = parent.and_then(|p| p.slot(field));
    let w = width(if escaped { n + 1 } else { n });
    let mut b = B::default();
    match slot {
        Some(sl) => b.put(sl as u64, w),
        None => {
            b.put(n as u64, w);
            b.put(u64::from(field), codes.field_bits);
        }
    }
    match slot.and_then(|sl| parent.map(|p| &p.slots[sl])).filter(|sc| sc.grouped) {
        Some(sc) => {
            let code = dialect.code(f, c);
            let kind = if code == u16::MAX { dialect.names.len() as u16 } else { code };
            let name = dialect.code_name(if usize::from(kind) == dialect.names.len() { u16::MAX } else { kind });
            match sc.rank.get(name) {
                Some(&r) => b.gamma(r),
                None => {
                    b.gamma(sc.kinds.len() as u32);
                    b.put(u64::from(kind), codes.kind_bits);
                }
            }
            b.gamma(eo.ordinal(f, c).0);
        }
        None => {
            // More than one in its slot: an entry says so (only coded steps have one), else a path sibling next to it
            // in its field.
            let (ord, entry) = eo.ordinal(f, c);
            let held = entry || {
                let (end, mut x) = (f.subtree_end(q), f.subtree_end(c));
                while x < end && !is_path_child(f, x) {
                    x = f.subtree_end(x);
                }
                x < end && f.field(x) == field
            } || ord > 0 && prev_path_sibling(f, q, c).is_some_and(|y| f.field(y) == field);
            if held {
                b.gamma(ord);
            }
        }
    }
    // An only child: the step has no bits (no slot width, no ordinal, so no other child in a listed slot or out of one).
    let only = b.bits() == 0;
    Some((b, only))
}

impl Steps {
    fn of(f: FactsIn<'_>, dialect: &super::Dialect, q: u32) -> Steps {
        let (ch, bits) = steps_into::<Bits>(f, dialect, q);
        let kids: Vec<u32> = ch.kids.iter().map(|k| k.0).collect();
        let only = (kids.len() == 1 && bits[0].is_empty()).then(|| kids[0]);
        let by_bits = kids.iter().zip(&bits).map(|(&c, b)| (b.0.clone(), c)).collect();
        let longest = bits.iter().map(|b| b.0.len()).max().unwrap_or(0);
        let index = kids.iter().enumerate().map(|(i, &c)| (c, i as u32)).collect();
        Steps { kids, bits, only, by_bits, index, longest }
    }
    /// The step to child `c`.
    pub fn to(&self, c: u32) -> Option<&Bits> {
        self.index.get(&c).map(|&i| &self.bits[i as usize])
    }
    /// The child whose step `r`'s next bits are, the bits read.
    fn read(&self, r: &mut Reader<'_>) -> Option<u32> {
        for n in 1..=self.longest.min(r.bits.len() - r.at) {
            if let Some(&c) = self.by_bits.get(&r.bits[r.at..r.at + n]) {
                r.at += n;
                return Some(c);
            }
        }
        None
    }
}

/// The steps a word holds past its stop bit: 31.
pub const WORD_STEPS: u32 = 31;
/// An anchor is placed at most this many bits below its base.
pub const ANCHOR_REACH: u32 = 16;

/// The atoms a path's bases are: the run's interning, or a test's.
pub trait Atoms {
    fn atom(&self, text: &str) -> u32;
    fn text(&self, atom: u32) -> Option<String>;
    /// What these atoms are, for a cache of their ids: the table's own place where the reader is a view of one
    /// (a reader made for each call has an address of its own each time).
    fn table(&self) -> usize {
        self as *const Self as *const () as usize
    }
    /// The atoms of `texts`, made together.
    fn atoms(&self, texts: &[&str]) -> Vec<u32> {
        texts.iter().map(|t| self.atom(t)).collect()
    }
}

/// A base's key in a document's paths (`DocPaths::encode`): its granule, its deepest anchor, and the atoms.
pub type BaseKey = (u32, u32, usize);

/// A node's path, placed (`DocPaths::ahead`): its base's atom, or its text where it has none yet, and its low bits.
pub enum Ahead {
    Word(u64),
    Base { key: BaseKey, text: String, low: u32 },
}

/// A base's text less its anchors' (`\t@<hex>.<bits>` each, after its granule's): its granule's base text.
pub fn unit_of(text: &str) -> Option<&str> {
    Some(&text[..text.find("\t@").unwrap_or(text.len())])
}

/// A tape value's root text (decision 0722 §7): its identity, its grammar and text (0431: one per grammar and text,
/// whatever holds it), after a `\u{1}`; the text escaped so the root holds no tab. A tape value is no file's.
pub fn tape_root(grammar: &str, text: &str) -> String {
    format!("\u{1}{grammar}:{}", text.replace('\\', "\\\\").replace('\t', "\\t"))
}

/// A tape value's grammar and text, from its root text (`tape_root`); `None` for a file's root.
pub fn tape_of_root(root: &str) -> Option<(&str, String)> {
    let (grammar, text) = root.strip_prefix('\u{1}')?.split_once(':')?;
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        match (c, c == '\\') {
            (_, true) => match chars.next() {
                Some('t') => out.push('\t'),
                Some(o) => out.push(o),
                None => out.push('\\'),
            },
            (c, false) => out.push(c),
        }
    }
    Some((grammar, out))
}

/// A base's root text: its document's path (and a guest's key), before its granule's key.
pub fn root_of(text: &str) -> Option<&str> {
    unit_of(text)?.rsplit_once('\t').map(|(root, _)| root)
}

/// One document's node paths (decision 0722): its granules' keys, found by key. Made over a whole projection of the document (`Projected::new`), so
/// its granules are the numbering's whatever a batch narrowed.
pub struct DocPaths {
    path: String,
    keys: Vec<String>,
    /// Its granules by key: made the first time a path is read back or spelled, not by every document whose paths
    /// are only made.
    by_key: std::sync::OnceLock<HashMap<String, u32>>,
    /// Each base's atom (`encode`), by its granule, its deepest anchor (the granule's start where none) and the atoms.
    bases: std::sync::RwLock<FxHashMap<(u32, u32, usize), u32>>,
    /// SPIKE: the document's E ordinals as format 17 would hold them (`RERAIL_E_TAPE=1`).
    pub eords: Option<EOrds>,
    /// SPIKE: each granule's base atom, by granule, interned in one batch on the document's first ask (with the
    /// atoms' table they are of): a path with no anchor reads its base here.
    granule_atoms: std::sync::OnceLock<(usize, Vec<u32>)>,
}

/// SPIKE: whether node paths read their steps from `EOrds` and keep no words or bases (`RERAIL_E_TAPE=1`).
pub fn e_tape() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("RERAIL_E_TAPE").is_ok_and(|v| v == "1"))
}

/// A node placed in its document's paths (`DocPaths::place`).
struct Placed {
    g: usize,
    start: u32,
    chain: Vec<u32>,
    /// The chain's anchors, by index.
    cuts: Vec<usize>,
    /// The deepest anchor (the start where none): the base's last node.
    from: u32,
    low: u64,
}

impl DocPaths {
    /// `p`'s paths, the document at `path`; `None` where it has no granules (`RERAIL_NODE_IDS=preorder`).
    pub fn new(p: &super::Projected, dialect: &super::Dialect, path: &str) -> Option<DocPaths> {
        let keys = p.path_keyed(dialect)?.1.clone();
        let eords = e_tape().then(|| {
            EOrds::from_tape(p.f()).unwrap_or_else(|| {
                let _s = crate::code_rule_dsl::logic::profile::span(|| "node paths: E ordinals made (the tape's, SPIKE)".into());
                EOrds::of(p.f(), dialect)
            })
        });
        Some(DocPaths { path: path.to_owned(), keys, by_key: Default::default(), bases: Default::default(), eords, granule_atoms: Default::default() })
    }

    /// SPIKE: these paths with `eords` made (tests: both ways over one document).
    pub fn with_eords(mut self, p: &super::Projected, dialect: &super::Dialect, on: bool) -> DocPaths {
        self.eords = on.then(|| EOrds::of(p.f(), dialect));
        self
    }

    /// The steps from `from` down through `nodes` (each a path child of the one before): each node's step, but where a
    /// node has an only child (`Steps::only`), how many nodes of that run the path takes, less one, in gamma.
    pub fn down(&self, f: FactsIn<'_>, dialect: &super::Dialect, from: u32, nodes: &[u32]) -> Option<Bits> {
        let mut b = Bits::default();
        let (mut q, mut i) = (from, 0);
        while i < nodes.len() {
            let (step, only) = step_to::<Bits>(f, dialect, q, nodes[i])?;
            if only {
                // A run of only children: how many the path takes, less one.
                let mut k = 0;
                while i < nodes.len() && step_to::<Len>(f, dialect, q, nodes[i]).is_some_and(|(_, o)| o) {
                    q = nodes[i];
                    i += 1;
                    k += 1;
                }
                b.gamma(k - 1);
            } else {
                b.0.extend_from_slice(&step.0);
                q = nodes[i];
                i += 1;
            }
        }
        Some(b)
    }

    /// The node `bits` name below `from` (`down`'s inverse): `None` where they name none.
    fn read_down(&self, f: FactsIn<'_>, dialect: &super::Dialect, from: u32, bits: &Bits) -> Option<u32> {
        let mut r = Reader { bits: &bits.0, at: 0 };
        let mut x = from;
        while !r.done() {
            let st = Steps::of(f, dialect, x);
            if st.only.is_some() {
                for _ in 0..r.gamma()? + 1 {
                    x = Steps::of(f, dialect, x).only?;
                }
            } else {
                x = st.read(&mut r)?;
            }
        }
        Some(x)
    }

    fn by_key(&self) -> &HashMap<String, u32> {
        self.by_key.get_or_init(|| self.keys.iter().enumerate().map(|(g, k)| (k.clone(), g as u32)).collect())
    }

    /// The text of granule `g`'s base atom: the document's path, a tab, its key.
    fn base_text(&self, g: usize) -> String {
        format!("{}\t{}", self.path, self.keys[g])
    }

    /// Node `x`'s path: its base's atom, then its stop bit and steps. `None` for a node no path reaches (an extra, an
    /// anonymous node, one outside the document's granules).
    pub fn encode(&self, p: &super::Projected, dialect: &super::Dialect, atoms: &dyn Atoms, x: u32) -> Option<u64> {
        let (g, from, low) = self.placed(p, dialect, x)?;
        // A base is its granule's and its deepest anchor's: every node below that anchor shares it. Spelled and
        // interned once a base (by these atoms), not once a node: as text, every path was a string made and interned
        // under the run's atoms' lock.
        if e_tape() {
            // SPIKE: a base with no anchor is its granule's atom, made with the document's others in one batch; an
            // anchored base's text is found among the atoms on its ask.
            let a = if p.path_table(dialect)?.start_up(g).0 == from {
                let (table, made) = self.granule_atoms.get_or_init(|| {
                    let texts: Vec<String> = (0..self.keys.len()).map(|g| self.base_text(g)).collect();
                    (atoms.table(), atoms.atoms(&texts.iter().map(String::as_str).collect::<Vec<_>>()))
                });
                debug_assert_eq!(*table, atoms.table(), "a document's granule atoms are of the run's one table");
                made[g]
            } else {
                atoms.atom(&self.base_at(p, dialect, x, g, from)?)
            };
            return Some(rerail_blocks::located::path(i64::from(a), low as u32) as u64);
        }
        let key = (g as u32, from, atoms.table());
        let known = self.bases.read().unwrap_or_else(std::sync::PoisonError::into_inner).get(&key).copied();
        let atom = match known {
            Some(a) => a,
            None => {
                let a = atoms.atom(&self.base_at(p, dialect, x, g, from)?);
                self.bases.write().unwrap_or_else(std::sync::PoisonError::into_inner).insert(key, a);
                a
            }
        };
        // The one encoding of a node path (`located::path`, 0b23621012): no hand split of its bits.
        Some(rerail_blocks::located::path(i64::from(atom), low as u32) as u64)
    }

    /// Node `x`'s granule, its base's last node and its low bits (`place`'s). `None` for a node no path reaches.
    fn placed(&self, p: &super::Projected, dialect: &super::Dialect, x: u32) -> Option<(usize, u32, u64)> {
        self.place(p, dialect, x).map(|at| (at.g, at.from, at.low))
    }

    /// Node `x` placed as `encode` places it: its word where its base has an atom, else its base's key and text, for
    /// a batch of them to be interned at once (`keep_base`). `None` for a node no path reaches.
    pub fn ahead(&self, p: &super::Projected, dialect: &super::Dialect, atoms: &dyn Atoms, x: u32) -> Option<Ahead> {
        let (g, from, low) = self.placed(p, dialect, x)?;
        let key = (g as u32, from, atoms.table());
        if let Some(&a) = self.bases.read().unwrap_or_else(std::sync::PoisonError::into_inner).get(&key) {
            return Some(Ahead::Word(rerail_blocks::located::path(i64::from(a), low as u32) as u64));
        }
        Some(Ahead::Base { key, text: self.base_at(p, dialect, x, g, from)?, low: low as u32 })
    }

    /// A base's atom, made in a batch (`ahead`), kept as `encode` keeps one.
    pub fn keep_base(&self, key: BaseKey, atom: u32) {
        self.bases.write().unwrap_or_else(std::sync::PoisonError::into_inner).insert(key, atom);
    }

    /// Node `x`'s path as its parts (`encode`'s, its base's text not yet an atom): the base's text, and the stop bit
    /// and steps. What names the node whatever the run's atoms, as a guest's key is hashed from (decision 0729 step 5).
    pub fn spelled(&self, p: &super::Projected, dialect: &super::Dialect, x: u32) -> Option<(String, u64)> {
        let at = self.place(p, dialect, x)?;
        Some((self.base_of(p.f(), dialect, &at)?, at.low))
    }

    /// Node `x` placed: its granule, the chain from the granule's start down to it, the anchors on that chain, and its
    /// stop bit and steps below the deepest.
    fn place(&self, p: &super::Projected, dialect: &super::Dialect, x: u32) -> Option<Placed> {
        let (f, table) = (p.f(), p.path_table(dialect)?);
        let g = table.granule_of(x)?;
        let (start, _) = table.start_up(g);
        // The chain from the granule's start down to x.
        let mut chain = Vec::new();
        let mut c = x;
        while c != start {
            if !is_path_child(f, c) {
                return None;
            }
            chain.push(c);
            c = f.parent(c)?;
        }
        chain.reverse();
        let (cuts, steps) = match &self.eords {
            Some(eo) => {
                // Each chain node's step read once; the anchors by their lengths, the bits below the deepest.
                // A step's bits are a number (`Len`): no step passes 64 bits where a path fits its word.
                let lens: Vec<Option<(Len, bool)>> = (0..chain.len()).map(|i| step_at::<Len>(f, dialect, eo, if i == 0 { start } else { chain[i - 1] }, chain[i])).collect();
                let cuts = cuts_of(&lens);
                let at = cuts.last().map_or(0, |&i| i + 1);
                let mut b = Len::default();
                let mut i = at;
                while i < chain.len() {
                    let (step, only) = lens[i]?;
                    if only {
                        let mut k = 0;
                        while i < chain.len() && lens[i].is_some_and(|s| s.1) {
                            i += 1;
                            k += 1;
                        }
                        b.gamma(k - 1);
                    } else {
                        b.put(step.1, step.0);
                        i += 1;
                    }
                }
                if b.0 > WORD_STEPS {
                    return None;
                }
                let from = cuts.last().map_or(start, |&i| chain[i]);
                return Some(Placed { g, start, chain, cuts, from, low: 1u64 << b.0 | b.1 });
            }
            None => {
                let cuts = chain_cuts(f, dialect, start, &chain);
                let at = cuts.last().map_or(0, |&i| i + 1);
                let from = if at == 0 { start } else { chain[at - 1] };
                (cuts, self.down(f, dialect, from, &chain[at..])?)
            }
        };
        let from = cuts.last().map_or(start, |&i| chain[i]);
        debug_assert!(steps.len() <= WORD_STEPS, "anchors keep a path's steps in its word");
        let low = steps.0.iter().fold(1u64, |a, &b| a << 1 | u64::from(b));
        Some(Placed { g, start, chain, cuts, from, low })
    }

    /// Node `x`'s base text, its granule `g` and its base's last node `from` (`placed`'s): the granule's where `from`
    /// is its start (no anchor above `x`), else spelled from its chain (`place`, `base_of`).
    fn base_at(&self, p: &super::Projected, dialect: &super::Dialect, x: u32, g: usize, from: u32) -> Option<String> {
        if p.path_table(dialect)?.start_up(g).0 == from {
            return Some(self.base_text(g));
        }
        let at = self.place(p, dialect, x)?;
        debug_assert_eq!((at.g, at.from), (g, from));
        self.base_of(p.f(), dialect, &at)
    }

    /// A placed node's base text: the granule's, then each anchor's steps from the one above it.
    fn base_of(&self, f: FactsIn<'_>, dialect: &super::Dialect, at: &Placed) -> Option<String> {
        let mut base = self.base_text(at.g);
        let (mut from, mut lo) = (at.start, 0);
        for &i in &at.cuts {
            let steps = self.down(f, dialect, from, &at.chain[lo..=i])?;
            base = format!("{base}\t@{}.{}", steps.hex(), steps.len());
            (from, lo) = (at.chain[i], i + 1);
        }
        Some(base)
    }

    /// The node path `word` names in this document: `None` for another document's path, or one whose granule or
    /// steps its tape no longer has.
    pub fn decode(&self, p: &super::Projected, dialect: &super::Dialect, atoms: &dyn Atoms, word: u64) -> Option<u32> {
        self.decode_text(p, dialect, atoms.text(rerail_blocks::located::path_atom(word as i64))?, rerail_blocks::located::path_steps(word as i64))
    }

    /// The node a path of base text `text` and low 32 bits `low` names (`decode`, its atom's text read).
    pub fn decode_text(&self, p: &super::Projected, dialect: &super::Dialect, mut text: String, low: u32) -> Option<u32> {
        let (f, table) = (p.f(), p.path_table(dialect)?);
        // Its anchors' steps, the outermost first.
        let mut anchored = Vec::new();
        while let Some(t) = text.rfind("\t@") {
            let (digits, n) = text[t + 2..].split_once('.')?;
            anchored.push(Bits::of_hex(digits, n.parse().ok()?)?);
            text.truncate(t);
        }
        anchored.reverse();
        let (path, key) = text.rsplit_once('\t')?;
        if path != self.path {
            return None;
        }
        let g = *self.by_key().get(key)? as usize;
        let (mut x, _) = table.start_up(g);
        let n = (u32::BITS - 1).checked_sub(low.leading_zeros())?;
        let mut own = Bits::default();
        own.put(u64::from(low), n);
        anchored.push(own);
        for bits in &anchored {
            x = self.read_down(f, dialect, x, bits)?;
        }
        Some(x)
    }

    /// Node `x`'s path spelled (decision 0722 §4): `file "::" unit ("." unit)* ["/" step ("." step)*]`. A unit is a
    /// granule's name, else its kind's label; a step its field's label, or its kind's where it has no field or its slot
    /// is kind-grouped. `#k` is the 0-based ordinal among siblings spelled the same, written only where there are
    /// several. A name holding `. / # :` or a space is backquoted. `None` where `x` has no path (`encode`'s).
    pub fn spell(&self, p: &super::Projected, dialect: &super::Dialect, x: u32) -> Option<String> {
        let (f, table) = (p.f(), p.path_table(dialect)?);
        let tables = dialect.path_tables();
        let quote = |s: &str| if s.is_empty() || s.contains(['.', '/', '#', ':', ' ', '`']) { format!("`{}`", s.replace('`', "``")) } else { s.to_owned() };
        let g = table.granule_of(x)?;
        // The units, the outermost first: each granule's own part of its key, `/kind:name#ord`.
        let mut units = Vec::new();
        let mut at = g;
        while let (_, Some(up)) = table.start_up(at) {
            let (key, parent) = (&self.keys[at], &self.keys[up]);
            let own = key.strip_prefix(parent.as_str())?.strip_prefix('/')?;
            let (base, ord) = own.rsplit_once('#')?;
            let (kind, name) = base.split_once(':')?;
            let kind = dialect.names.iter().copied().find(|k| *k == kind).unwrap_or("");
            let mut unit = if name.is_empty() { quote(rerail_lang::code_rule_dsl::path_tables::kind_label(tables, kind)) } else { quote(name) };
            if self.by_key().contains_key(&format!("{parent}/{base}#1")) {
                unit = format!("{unit}#{ord}");
            }
            units.push(unit);
            at = up;
        }
        units.reverse();
        // A guest's root, `path\t#key`, is spelled `path#key`; a tape value's, its grammar and its text quoted.
        let file = match tape_of_root(&self.path) {
            Some((grammar, text)) => format!("{grammar}:{}", quote(&text)),
            None => self.path.replace('\t', ""),
        };
        let mut out = format!("{file}::{}", units.join("."));
        // The steps from the granule's start down to x.
        let (start, _) = table.start_up(g);
        let mut chain = Vec::new();
        let mut c = x;
        while c != start {
            if !is_path_child(f, c) {
                return None;
            }
            chain.push(c);
            c = f.parent(c)?;
        }
        chain.reverse();
        let mut steps = Vec::with_capacity(chain.len());
        let mut q = start;
        for &c in &chain {
            let ch = children_of(f, dialect, q);
            let parent = dialect.paths.parent(dialect.code(f, q));
            let spelled = |&(k, slot, field, _): &(u32, Option<usize>, u16, u16)| -> String {
                let grouped = slot.and_then(|s| parent.map(|p| p.slots[s].grouped)).unwrap_or(false);
                match dialect.field_name(field).filter(|_| field != 0 && !grouped) {
                    Some(name) => rerail_lang::code_rule_dsl::path_tables::field_label(tables, name).to_owned(),
                    None => rerail_lang::code_rule_dsl::path_tables::kind_label(tables, dialect.name(f, k)).to_owned(),
                }
            };
            let names: Vec<String> = ch.kids.iter().map(spelled).collect();
            let i = ch.kids.iter().position(|k| k.0 == c)?;
            let same = names.iter().filter(|n| **n == names[i]).count();
            let ord = names[..i].iter().filter(|n| **n == names[i]).count();
            steps.push(if same > 1 { format!("{}#{ord}", quote(&names[i])) } else { quote(&names[i]) });
            q = c;
        }
        if !steps.is_empty() {
            out.push('/');
            out.push_str(&steps.join("."));
        }
        Some(out)
    }

}

/// `DocPaths::down`'s bits from a base to a node, carried a step at a time (`chain_cuts`): the bits of the steps
/// closed (their length and, while they fit 64, their value), and the run of only children open (written as its
/// length less one, in gamma, when it closes). `None` where `down` makes none.
#[derive(Clone, Copy)]
struct Down(Option<(u32, u64, u32)>);

impl Down {
    /// At the base: no bits.
    const START: Down = Down(Some((0, 0, 0)));
    /// The bits `down` makes after this, one step further, by the step there (`step_to`'s: its length and bits, and
    /// whether it is its parent's only child; `None`, no path step).
    fn then(self, step: Option<(Len, bool)>) -> Down {
        match step {
            Some((_, true)) => self.step(true, None),
            Some((n, false)) => self.step(false, Some((n.0, n.1))),
            None => self.step(false, None),
        }
    }
    /// `then`, the parent's steps read: whether it has an only child, else the child's step (`None`: none).
    fn step(self, only: bool, step: Option<(u32, u64)>) -> Down {
        let Some((closed, bits, run)) = self.0 else { return self };
        if only {
            // An only child continues the run.
            return Down(Some((closed, bits, run + 1)));
        }
        let (bits, _) = self.value();
        Down(step.map(|(n, v)| (closed + gamma_len(run) + n, shl(bits, n) | v, 0)))
    }
    /// Its bits' length (`u32::MAX` where none).
    fn len(self) -> u32 {
        self.0.map_or(u32::MAX, |(closed, _, run)| closed + gamma_len(run))
    }
    /// Its bits as a number (the low 64 where longer) and their length: the run open closed.
    fn value(self) -> (u64, u32) {
        self.0.map_or((0, u32::MAX), |(closed, bits, run)| {
            let g = gamma_len(run);
            (if run == 0 { bits } else { shl(bits, g) | u64::from(run) }, closed + g)
        })
    }
}

/// The bits a run of `run` only children takes (`Bits::gamma` of `run - 1`); none for no run.
fn gamma_len(run: u32) -> u32 {
    if run == 0 { 0 } else { 2 * (u32::BITS - run.leading_zeros()) - 1 }
}

/// A node path shown as text (`path_tables::path_text`: its base's text, a tab, `/`, its low bits in hex) read in
/// `facts`, the tape of the document whose root is `root` (a file's path; a guest's, its path, a tab and `#` its key,
/// `guest` its place and its file's lines): the path spelled (`DocPaths::spell`) and its node's first byte in its
/// file's text. What the writer puts in a message's `{p}` and `{p.line}` (decision 0722 §7). `None` for a text no
/// path's, or one the tape no longer has.
pub fn spell_text(facts: &std::sync::Arc<crate::code_rule_dsl::facts::core::Facts>, guest: Option<(&super::Guest, std::sync::Arc<crate::code_rule_dsl::lines::LineTable>)>, root: &str, shown: &str) -> Option<(String, u32)> {
    let (base, low) = shown.rsplit_once("\t/")?;
    let low = u32::from_str_radix(low, 16).ok()?;
    let dialect = super::Dialect::new(crate::code_rule_dsl::facts::core::facts_tag(facts)).ok()?;
    let place = guest.as_ref().map(|(g, _)| g.in_file.clone());
    let p = super::Projected::new(0, std::sync::Arc::clone(facts), Some(&dialect), super::Shape::Core, false, guest.as_ref().map(|(g, l)| (*g, std::sync::Arc::clone(l))));
    let paths = DocPaths::new(&p, &dialect, root)?;
    let x = paths.decode_text(&p, &dialect, base.to_owned(), low)?;
    let start = p.f().start(x);
    let at = place.map_or(start, |pl| pl.host([start, start])[0]);
    Some((paths.spell(&p, &dialect, x)?, at))
}

/// The file a node path's shown text names (`{p.file}`): its root's path, a guest's key left out.
pub fn file_of_text(shown: &str) -> Option<&str> {
    let (base, _) = shown.rsplit_once("\t/")?;
    let root = root_of(base)?;
    // A tape value is no file's.
    if root.starts_with('\u{1}') {
        return Some("");
    }
    Some(root.split_once("\t#").map_or(root, |(path, _)| path))
}

