//! Node paths (decision 0722): a node named by its granule and the steps down to it, coded by its language's tables
//! (`path_tables`, each language's source).
//!
//! This part holds what both directions read: a parent's **path children** (its named children, extras such as
//! comments left out, ERROR and MISSING nodes kept), each one's slot, and each grammar's tables made into codes by kind
//! and field once (`Codes`, held by its `Dialect`).

use crate::code_rule_dsl::facts::core::FactsIn;
use rerail_lang::code_rule_dsl::path_tables::PathTables;
use rerail_blocks::frame::InlineVec;
use rustc_hash::FxHashMap;
use std::collections::HashMap;

/// A chain's nodes, steps or anchors, in place up to `CHAIN` (a deeper chain spills to the heap): no allocation an
/// ask on a path of ordinary depth.
const CHAIN: usize = 32;
type ChainVec<T> = InlineVec<T, CHAIN>;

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
/// a path is decoded), `step_at`'s for one child.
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

/// The anchors on a node's path, by their index in its chain (the nodes from the granule's start down to it; decision
/// 0722 §5, amended), from each chain node's step (its length and bits, and whether it is its parent's only child;
/// `None`, no path step): down the chain from the start, where a node's steps from its base would pass a word, its
/// deepest ancestor within `ANCHOR_REACH` bits of that base becomes an anchor (the shallowest below the base where none
/// is), again until its steps fit. Of the chain alone: no other node of the granule moves its base.
fn cuts_of(lens: &[Option<(Len, bool)>]) -> ChainVec<usize> {
    let (mut cuts, mut downs): (ChainVec<usize>, ChainVec<Down>) = (ChainVec::new(), ChainVec::new());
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

/// A document's E ordinals where they are not its nodes' held places (TS-001): format 17's list (`g17::e_list`, its
/// writer's), read in place, or, for a tape without one (format 16's, or a writer given no plan), the same list made
/// here by one pass over its parents. The nodes whose step codes an ordinal (in a kind-grouped slot, or a slot holding
/// more than one child) and whose E ordinal (0722 §2: among their slot's children of their kind where the slot is
/// kind-grouped, else among their slot's) is not their held place, with it; the parents with a path child in a field
/// their table lacks.
pub struct EOrds {
    differ: Vec<(u32, u32)>,
    escaped: Vec<u32>,
    /// Read from the tape's list: nothing made here.
    tape: bool,
}

/// Language `tag`'s plan for format 17's writer (`g17::EPlan`, TS-001): each slot by its parent's kind and the child's
/// field, from its node path tables (`Codes`). Registered by boot (`g17::set_e_planner`).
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
    /// The tape's list, where its writer laid one.
    pub fn from_tape(f: FactsIn<'_>) -> Option<EOrds> {
        f.held_e(0).map(|_| EOrds { differ: Vec::new(), escaped: Vec::new(), tape: true })
    }
    /// The list made by one pass over the document's parents, as format 17's writer makes it.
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
                esc |= parent.is_some() && slot.is_none();
                let grouped = slot.is_some_and(|sl| parent.is_some_and(|p| p.slots[sl].grouped));
                let n = match in_field.iter_mut().find(|e| e.0 == field) {
                    Some(e) => {
                        e.1 += 1;
                        e.1 - 1
                    }
                    None => {
                        in_field.push((field, 1));
                        0
                    }
                };
                let e = if grouped {
                    let code = dialect.code(f, c);
                    match in_kind.iter_mut().find(|e| e.0 == (field, code)) {
                        Some(e) => {
                            e.1 += 1;
                            e.1 - 1
                        }
                        None => {
                            in_kind.push(((field, code), 1));
                            0
                        }
                    }
                } else {
                    n
                };
                kids.push((c, e, field, grouped));
            });
            if esc {
                escaped.push(q);
            }
            for (i, &(c, e, field, grouped)) in kids.iter().enumerate() {
                let coded = grouped || in_field.iter().any(|x| x.0 == field && x.1 > 1);
                // As the writer's (`g17::e_list`): an entry where the node's path siblings either side do not show
                // its slot holds more than one.
                let shown = grouped || kids.get(i + 1).is_some_and(|x| x.2 == field) || e > 0 && i > 0 && kids[i - 1].2 == field;
                if coded && (e != f.place(c) || !shown) {
                    differ.push((c, e));
                }
            }
        }
        differ.sort_unstable();
        EOrds { differ, escaped, tape: false }
    }
    /// Whether it is the tape's list.
    pub fn is_tape(&self) -> bool {
        self.tape
    }
    /// The entries (nodes whose E ordinal is not their place) and the escaped parents, of a list made here.
    pub fn sizes(&self) -> (usize, usize) {
        (self.differ.len(), self.escaped.len())
    }
    /// Node `c`'s ordinal, where its step codes one: its entry's, else its place; and whether it has an entry.
    fn ordinal(&self, f: FactsIn<'_>, c: u32) -> (u32, bool) {
        let entry = if self.tape { f.held_e(c).flatten() } else { self.differ.binary_search_by_key(&c, |e| e.0).ok().map(|i| self.differ[i].1) };
        match entry {
            Some(o) => (o, true),
            None => (f.place(c), false),
        }
    }
    /// Node `c`'s ordinal and whether it has an entry (`ordinal`): a test's view.
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn ordinal_of(&self, f: FactsIn<'_>, c: u32) -> (u32, bool) {
        self.ordinal(f, c)
    }
    /// Whether parent `q` has a path child in a field its table lacks.
    fn escaped(&self, f: FactsIn<'_>, q: u32) -> bool {
        if self.tape { f.held_e_escaped(q) == Some(true) } else { self.escaped.binary_search(&q).is_ok() }
    }
}

/// The path child of `q` before `c`: the node before `c` in preorder, climbed to `q`'s child.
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

/// The step from parent `q` to its path child `c` (0722 §2's form E, `steps_of`'s for that child), written into `B`,
/// and whether `c` is `q`'s only child (its step no bits). `None` where `c` is no path child of `q`. Reads, no sibling
/// counted (TS-001): the child's field and slot, its kind and rank, its ordinal (its held place, or its entry in the
/// document's `EOrds`), whether its slot holds more than one (an entry, or a path sibling next to it in its field),
/// the parent's escape (`EOrds`).
fn step_at<B: Sink>(f: FactsIn<'_>, dialect: &super::Dialect, eo: &EOrds, q: u32, c: u32) -> Option<(B, bool)> {
    if !is_path_child(f, c) || f.parent(c) != Some(q) {
        return None;
    }
    let codes = &dialect.paths;
    let parent = codes.parent(dialect.code(f, q));
    let n = parent.map_or(0, |p| p.slots.len());
    let field = f.field(c);
    let slot = parent.and_then(|p| p.slot(field));
    let w = width(if eo.escaped(f, q) { n + 1 } else { n });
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
    // An only child: its step has no bits (no slot width, no ordinal: no other child in a listed slot or out of one).
    let only = b.bits() == 0;
    Some((b, only))
}

/// The bits of a run of chain steps (`step_at`'s), where a run of only children is how many the path takes, less one,
/// in gamma. `None` where a step is no path step.
fn run_bits<B: Sink>(steps: &[Option<(Len, bool)>]) -> Option<B> {
    let mut b = B::default();
    let mut i = 0;
    while i < steps.len() {
        let (step, only) = steps[i]?;
        if only {
            let mut k = 0;
            while i < steps.len() && steps[i].is_some_and(|s| s.1) {
                i += 1;
                k += 1;
            }
            b.gamma(k - 1);
        } else {
            b.put(step.1, step.0);
            i += 1;
        }
    }
    Some(b)
}

/// Each step's oracle (tests): the nodes of `p` whose step `step_at` makes is not the one `Steps::of` counts among its
/// siblings, and how many steps were checked.
#[cfg(any(test, feature = "test-hooks"))]
pub fn steps_unlike_counted(p: &super::Projected, dialect: &super::Dialect, eo: &EOrds) -> (Vec<u32>, usize) {
    let f = p.f();
    let (mut bad, mut n) = (Vec::new(), 0);
    for q in 0..f.len() as u32 {
        let st = Steps::of(f, dialect, q);
        for &c in &st.kids {
            n += 1;
            let at = step_at::<Bits>(f, dialect, eo, q, c).map(|(b, _)| b);
            if at.as_ref() != st.to(c) {
                bad.push(c);
            }
        }
    }
    (bad, n)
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

/// One document's node paths (decision 0722, TS-001), held with its projection (`Projected::doc_paths`), which holds
/// its granules and their keys (`path_keyed`): its root, its granules' base atoms, its keys found by key for a path
/// read back, and its E ordinals where its tape holds none. Nothing of a node is kept: a path is made from the node's
/// chain on each ask, each step a few reads.
pub struct DocPaths {
    path: String,
    /// Its granules by key: made the first time a path is read back or spelled, not by every document whose paths
    /// are only made.
    by_key: std::sync::OnceLock<HashMap<String, u32>>,
    /// Its E ordinals: the tape's list, else made the first time a path is placed (`EOrds`).
    eords: std::sync::OnceLock<EOrds>,
    /// Each granule's base atom, by granule, with the table they are of: the document's interned in one batch, the
    /// first time one is asked (or a chunk of asks, `Batch::node_paths_ahead`).
    granule_atoms: std::sync::OnceLock<(usize, Vec<u32>)>,
}

/// A node placed in its document's paths (`DocPaths::place`).
struct Placed {
    g: usize,
    start: u32,
    chain: ChainVec<u32>,
    /// Each chain node's step (`step_at`'s length and bits, and whether it is an only child).
    steps: ChainVec<Option<(Len, bool)>>,
    /// The chain's anchors, by index.
    cuts: ChainVec<usize>,
    low: u64,
}

impl DocPaths {
    /// `p`'s paths, the document at `path`; `None` where it has no granules (`RERAIL_NODE_IDS=preorder`).
    pub fn new(p: &super::Projected, dialect: &super::Dialect, path: &str) -> Option<DocPaths> {
        p.path_keyed(dialect)?;
        Some(DocPaths { path: path.to_owned(), by_key: Default::default(), eords: Default::default(), granule_atoms: Default::default() })
    }

    /// Its granules' keys (`Projected::path_keyed`).
    fn keys<'p>(p: &'p super::Projected, dialect: &super::Dialect) -> Option<&'p super::granules::Texts> {
        Some(&p.path_keyed(dialect)?.1)
    }

    /// These paths with their E ordinals made here (`EOrds::of`) whatever the tape holds: a test's, to read the
    /// writer's list against.
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn with_made_eords(self, p: &super::Projected, dialect: &super::Dialect) -> DocPaths {
        let _ = self.eords.set(EOrds::of(p.f(), dialect));
        self
    }

    /// Its E ordinals: its tape's list, else made once (`EOrds::of`).
    pub fn eords(&self, p: &super::Projected, dialect: &super::Dialect) -> &EOrds {
        self.eords.get_or_init(|| {
            EOrds::from_tape(p.f()).unwrap_or_else(|| {
                let _s = crate::code_rule_dsl::logic::profile::span(|| "node paths: E ordinals made (a tape without its list)".into());
                EOrds::of(p.f(), dialect)
            })
        })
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

    fn by_key(&self, keys: &super::granules::Texts) -> &HashMap<String, u32> {
        self.by_key.get_or_init(|| keys.iter().enumerate().map(|(g, k)| (k.to_owned(), g as u32)).collect())
    }

    /// The text of granule `g`'s base atom: the document's path, a tab, its key.
    fn base_text(&self, keys: &super::granules::Texts, g: usize) -> String {
        format!("{}\t{}", self.path, keys.get(g))
    }

    /// Its granules' base texts, by granule, where their atoms are not made yet (`Batch::node_paths_ahead` interns a
    /// chunk's documents' together); `None` where they are.
    pub fn granule_texts(&self, p: &super::Projected, dialect: &super::Dialect) -> Option<super::granules::Texts> {
        if self.granule_atoms.get().is_some() {
            return None;
        }
        let keys = Self::keys(p, dialect)?;
        let mut texts = super::granules::Texts::with_capacity(keys.len(), keys.len() * (self.path.len() + 1) + keys.iter().map(str::len).sum::<usize>());
        keys.iter().for_each(|k| texts.push(&[&self.path, "\t", k]));
        Some(texts)
    }

    /// Its granules' base atoms, made together (`granule_texts`'), of the atoms' table `table`.
    pub fn set_granule_atoms(&self, table: usize, atoms: Vec<u32>) {
        let _ = self.granule_atoms.set((table, atoms));
    }

    /// Granule `g`'s base atom: the document's granules' made in one batch the first time one is asked.
    fn granule_atom(&self, p: &super::Projected, dialect: &super::Dialect, atoms: &dyn Atoms, g: usize) -> Option<u32> {
        if self.granule_atoms.get().is_none() {
            let texts = self.granule_texts(p, dialect)?;
            self.set_granule_atoms(atoms.table(), atoms.atoms(&texts.iter().collect::<Vec<_>>()));
        }
        let (table, made) = self.granule_atoms.get()?;
        debug_assert_eq!(*table, atoms.table(), "a document's granule atoms are of the run's one table");
        made.get(g).copied()
    }

    /// Node `x`'s path: its base's atom, then its stop bit and steps. `None` for a node no path reaches (an extra, an
    /// anonymous node, one outside the document's granules). A base with no anchor is its granule's atom; an anchored
    /// one's text is spelled from the chain's steps and found among the atoms.
    pub fn encode(&self, p: &super::Projected, dialect: &super::Dialect, atoms: &dyn Atoms, x: u32) -> Option<u64> {
        let at = self.place(p, dialect, x)?;
        let atom = if at.cuts.is_empty() { self.granule_atom(p, dialect, atoms, at.g)? } else { atoms.atom(&self.base_of(p, dialect, &at)?) };
        // The one encoding of a node path (`located::path`, 0b23621012): no hand split of its bits.
        Some(rerail_blocks::located::path(i64::from(atom), at.low as u32) as u64)
    }

    /// Node `x`'s path as its parts (`encode`'s, its base's text not yet an atom): the base's text, and the stop bit
    /// and steps. What names the node whatever the run's atoms, as a guest's key is hashed from (decision 0729 step 5).
    pub fn spelled(&self, p: &super::Projected, dialect: &super::Dialect, x: u32) -> Option<(String, u64)> {
        let at = self.place(p, dialect, x)?;
        Some((self.base_of(p, dialect, &at)?, at.low))
    }

    /// Node `x` placed: its granule, the chain from the granule's start down to it and each one's step, read once, the
    /// anchors on that chain, and its stop bit and steps below the deepest.
    fn place(&self, p: &super::Projected, dialect: &super::Dialect, x: u32) -> Option<Placed> {
        let (f, table) = (p.f(), p.path_table(dialect)?);
        let g = table.granule_of(x)?;
        let (start, _) = table.start_up(g);
        let mut chain = ChainVec::new();
        let mut c = x;
        while c != start {
            if !is_path_child(f, c) {
                return None;
            }
            chain.push(c);
            c = f.parent(c)?;
        }
        chain.reverse();
        let eo = self.eords(p, dialect);
        // A step's bits as a number (`Len`): no step passes 64 bits where a path fits its word.
        let steps: ChainVec<Option<(Len, bool)>> = (0..chain.len()).map(|i| step_at::<Len>(f, dialect, eo, if i == 0 { start } else { chain[i - 1] }, chain[i])).collect();
        let cuts = cuts_of(&steps);
        let own = run_bits::<Len>(&steps[cuts.last().map_or(0, |&i| i + 1)..])?;
        debug_assert!(own.0 <= WORD_STEPS, "anchors keep a path's steps in its word");
        (own.0 <= WORD_STEPS).then(|| Placed { g, start, chain, steps, cuts, low: 1u64 << own.0 | own.1 })
    }

    /// A placed node's base text: the granule's, then each anchor's steps from the one above it.
    fn base_of(&self, p: &super::Projected, dialect: &super::Dialect, at: &Placed) -> Option<String> {
        let mut base = self.base_text(Self::keys(p, dialect)?, at.g);
        let mut lo = 0;
        for &i in &at.cuts {
            let steps = run_bits::<Bits>(&at.steps[lo..=i])?;
            base = format!("{base}\t@{}.{}", steps.hex(), steps.len());
            lo = i + 1;
        }
        debug_assert!(at.cuts.is_empty() || at.start != at.chain[at.cuts[0]], "an anchor below its granule's start");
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
        let g = *self.by_key(Self::keys(p, dialect)?).get(key)? as usize;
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
        let (f, table, keys) = (p.f(), p.path_table(dialect)?, Self::keys(p, dialect)?);
        let tables = dialect.path_tables();
        let quote = |s: &str| if s.is_empty() || s.contains(['.', '/', '#', ':', ' ', '`']) { format!("`{}`", s.replace('`', "``")) } else { s.to_owned() };
        let g = table.granule_of(x)?;
        // The units, the outermost first: each granule's own part of its key, `/kind:name#ord`.
        let mut units = Vec::new();
        let mut at = g;
        while let (_, Some(up)) = table.start_up(at) {
            let (key, parent) = (keys.get(at), keys.get(up));
            let own = key.strip_prefix(parent)?.strip_prefix('/')?;
            let (base, ord) = own.rsplit_once('#')?;
            let (kind, name) = base.split_once(':')?;
            let kind = dialect.names.iter().copied().find(|k| *k == kind).unwrap_or("");
            let mut unit = if name.is_empty() { quote(rerail_lang::code_rule_dsl::path_tables::kind_label(tables, kind)) } else { quote(name) };
            if self.by_key(keys).contains_key(&format!("{parent}/{base}#1")) {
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

/// The bits from a base down a chain to a node, carried a step at a time (`cuts_of`): the bits of the steps closed
/// (their length and, while they fit 64, their value), and the run of only children open (written as its length less
/// one, in gamma, when it closes). `None` where a step is no path step.
#[derive(Clone, Copy)]
struct Down(Option<(u32, u64, u32)>);

impl Down {
    /// At the base: no bits.
    const START: Down = Down(Some((0, 0, 0)));
    /// The bits after this, one step further, by the step there (`step_at`'s: its length and bits, and whether it is
    /// its parent's only child; `None`, no path step).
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

