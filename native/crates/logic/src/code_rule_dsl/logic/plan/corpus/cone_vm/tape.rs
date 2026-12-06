//! One-pass SIMD `DocTape` builder for generic per-document compiled cones.
//!
//! Reads a document's format-17 `Projected` tape ONCE via `FactsIn::preorder_kept_visit`, computing:
//! - flat CSR children (`child_off`/`child_buf`) and parent/sibling-index arrays (`par`/`idx`/`counts_in_place`),
//! - flat CSR nodes-by-kind (`by_kind_off`/`by_kind_buf`) so `kind(n, "K")` scans ONLY nodes of kind `K`,
//! - byte spans (`start`/`stop`) and tape subtree-end (`tid`/`end`) for O(1) `within(n, a)` range tests,
//! - fused preorder `nearest(n, a, ks)` and `rr_near_child_ks(a, c, n)` arrays for every kind-set `ks` used in the cone.

use crate::code_rule_dsl::facts::core::{FactsIn, kind_code, kind_tag};
use crate::code_rule_dsl::facts::vtab::syntax::{PlaceAmong, Projected};
use rustc_hash::FxHashMap;

pub const NONE: u32 = u32::MAX;
pub const NO_ID: u16 = u16::MAX;

/// What kind names, field names, and kind sets a `CompiledCone` needs from each document's tape.
#[derive(Clone, Debug, Default)]
pub struct TapeSchema {
    /// Distinct kind names referenced by `kind(n, "K")` or `kind(n, k)` constants in the cone.
    pub kinds: Vec<String>,
    pub kind_index: FxHashMap<String, u16>,
    /// Distinct field names referenced by `field(p, "F", c)` constants in the cone.
    pub fields: Vec<String>,
    pub field_index: FxHashMap<String, u16>,
    /// Kind sets referenced by `Lit::Nearest` or `rr_near_child_*` / `rr_inside_*` / `rr_has_*` / fused `CheckInKs`.
    /// `(sorted kind names, needs_near, needs_near_child)`.
    pub kind_sets: Vec<(Vec<String>, bool, bool)>,
    /// Whether any rule reads `kind(n, var)` with a non-constant kind variable (needs `kind_name_str` per code).
    pub reads_kind_var: bool,
    /// Whether any rule reads `field(p, var, c)` with a non-constant field variable.
    pub reads_field_var: bool,
}

impl TapeSchema {
    pub fn intern_kind(&mut self, name: &str) -> u16 {
        if let Some(&id) = self.kind_index.get(name) {
            return id;
        }
        let id = self.kinds.len() as u16;
        self.kinds.push(name.to_owned());
        self.kind_index.insert(name.to_owned(), id);
        id
    }

    pub fn intern_field(&mut self, name: &str) -> u16 {
        if let Some(&id) = self.field_index.get(name) {
            return id;
        }
        let id = self.fields.len() as u16;
        self.fields.push(name.to_owned());
        self.field_index.insert(name.to_owned(), id);
        id
    }

    pub fn intern_kind_set(&mut self, names: Vec<String>, needs_child: bool) -> usize {
        self.intern_kind_set_mode(names, true, needs_child)
    }

    /// Registers a kind set used only for membership checks (`in_ks` / `HasKs` / fused `CheckInKs`),
    /// avoiding allocating or computing `near_ks` during `DocTape::read_into`.
    pub fn intern_kind_set_in_only(&mut self, names: Vec<String>) -> usize {
        self.intern_kind_set_mode(names, false, false)
    }

    pub fn intern_kind_set_mode(&mut self, mut names: Vec<String>, needs_near: bool, needs_child: bool) -> usize {
        names.sort();
        names.dedup();
        if let Some(pos) = self.kind_sets.iter().position(|(ns, _, _)| *ns == names) {
            if needs_near || needs_child {
                self.kind_sets[pos].1 = true;
            }
            if needs_child {
                self.kind_sets[pos].2 = true;
            }
            return pos;
        }
        let pos = self.kind_sets.len();
        self.kind_sets.push((names, needs_near || needs_child, needs_child));
        pos
    }
}

/// Precomputed per-tape-code metadata cached per worker across documents sharing a language `CodeTable`.
#[derive(Clone)]
pub struct CodeInfo {
    pub kind_id: u16,
    pub field_id: u16,
    pub ks_mask: u64,
    pub kind_name: &'static str,
    pub field_name: &'static str,
    pub named: bool,
    pub is_comment: bool,
}

/// Per-worker cache of decoded `CodeInfo` tables keyed by `(code_table_key, tag)`.
pub struct TapeCodeCache<'a> {
    schema: &'a TapeSchema,
    cached_key: (usize, u8),
    cached_info: Vec<CodeInfo>,
    /// Extra kind-set membership when `schema.kind_sets.len() > 64`: `[code][word]`.
    extra_ks: Vec<Vec<u64>>,
}

impl<'a> TapeCodeCache<'a> {
    pub fn new(schema: &'a TapeSchema) -> Self {
        TapeCodeCache { schema, cached_key: (0, 0), cached_info: Vec::new(), extra_ks: Vec::new() }
    }

    pub fn info_for(&mut self, f: FactsIn<'_>) -> (&[CodeInfo], &[Vec<u64>]) {
        let key = (f.code_table_key(), f.tag);
        if key.0 != 0 && self.cached_key == key && !self.cached_info.is_empty() {
            return (&self.cached_info, &self.extra_ks);
        }
        let nc = f.code_count();
        self.cached_info.clear();
        self.cached_info.reserve(nc);
        let extra_words = self.schema.kind_sets.len().saturating_sub(64).div_ceil(64);
        self.extra_ks.clear();
        if extra_words > 0 {
            self.extra_ks.reserve(nc);
        }
        let lang_kinds = crate::code_rule_dsl::language::from_tape_tag(f.tag).map(|d| d.kinds());
        for c in 0..nc as u32 {
            let (atom, fc) = f.code_entry(c);
            let ktable = if kind_tag(atom) == f.tag {
                lang_kinds
            } else {
                crate::code_rule_dsl::language::from_tape_tag(kind_tag(atom)).map(|d| d.kinds())
            };
            let kname = ktable.and_then(|k| k.kind_name(kind_code(atom))).unwrap_or("");
            let fname = if fc == 0 { "" } else { ktable.and_then(|k| k.field_name(fc)).unwrap_or("") };
            let kind_id = self.schema.kind_index.get(kname).copied().unwrap_or(NO_ID);
            let field_id = if fname.is_empty() { NO_ID } else { self.schema.field_index.get(fname).copied().unwrap_or(NO_ID) };
            let mut ks_mask = 0u64;
            let mut extra = if extra_words > 0 { vec![0u64; extra_words] } else { Vec::new() };
            for (ksi, (names, _, _)) in self.schema.kind_sets.iter().enumerate() {
                if names.binary_search_by(|s| s.as_str().cmp("*")).is_ok()
                    || names.binary_search_by(|s| s.as_str().cmp(kname)).is_ok()
                {
                    if ksi < 64 {
                        ks_mask |= 1u64 << ksi;
                    } else {
                        let w = (ksi - 64) / 64;
                        let b = (ksi - 64) % 64;
                        extra[w] |= 1u64 << b;
                    }
                }
            }
            let named = f.code_flags(c) & 1 != 0;
            let is_comment = kname == "comment";
            self.cached_info.push(CodeInfo { kind_id, field_id, ks_mask, kind_name: kname, field_name: fname, named, is_comment });
            if extra_words > 0 {
                self.extra_ks.push(extra);
            }
        }
        self.cached_key = key;
        (&self.cached_info, &self.extra_ks)
    }
}

/// Reusable per-worker scratch allocations backing `DocTape<'a>`, avoiding ~40 `Vec` allocations per document!
#[derive(Default)]
pub struct DocTapeBuf {
    /// Exclusive local-ID end of subtree `l` (`l + 1 .. sub_end[l]` are all strict descendants of `l`).
    sub_end: Vec<u32>,
    start: Vec<u32>,
    stop: Vec<u32>,
    par: Vec<u32>,
    idx: Vec<u32>,
    counts_in_place: Vec<bool>,
    kind_id: Vec<u16>,
    field_id: Vec<u16>,
    kind_name: Vec<&'static str>,
    field_name: Vec<&'static str>,
    deg: Vec<u32>,
    kind_cnt: Vec<u32>,
    child_off: Vec<u32>,
    child_buf: Vec<u32>,
    cursor: Vec<u32>,
    by_kind_off: Vec<u32>,
    by_kind_buf: Vec<u32>,
    kcur: Vec<u32>,
    ks_masks: Vec<u64>,
    node_codes: Vec<u32>,
    extra_ks_per_node: Vec<Vec<u64>>,
    open: Vec<(u32, u32, u32)>,
}

/// One document's syntax tape materialized in a single preorder pass into dense `u32` arrays.
pub struct DocTape<'a> {
    pub p: &'a Projected,
    pub source: &'a str,
    /// Node document key (`p.key()`, used for `@doc(n)`).
    pub doc_key: i64,
    /// Host file key (`p.file()`, used for `docof(n, d)` and per-file external lookups).
    pub file_key: i64,
    /// True iff this document is a guest fragment (`p.key() != p.file()`).
    pub is_guest: bool,
    pub n: usize,
    pub sub_end: &'a [u32],
    pub start: &'a [u32],
    pub stop: &'a [u32],
    pub par: &'a [u32],
    pub idx: &'a [u32],
    pub counts_in_place: &'a [bool],
    pub kind_id: &'a [u16],
    pub field_id: &'a [u16],
    pub kind_name: &'a [&'static str],
    pub field_name: &'a [&'static str],
    /// Flat CSR children: children of `l` are `&child_buf[child_off[l]..child_off[l+1]]`.
    pub child_off: &'a [u32],
    pub child_buf: &'a [u32],
    /// Flat CSR nodes by `kind_id`: nodes of kind `k` are `&by_kind_buf[by_kind_off[k]..by_kind_off[k+1]]`.
    pub by_kind_off: &'a [u32],
    pub by_kind_buf: &'a [u32],
    /// Per-node kind-set bitmask (for `ks < 64`) enabling O(1) `in_ks(l, ks)`.
    pub ks_masks: &'a [u64],
    /// Union of `ks_masks` over all nodes in this document (bit `ks` == 0 means no node in this doc is in kind set `ks`).
    pub ks_present_mask: u64,
    /// Per-node extra kind-set membership for `ks >= 64` (empty when `nks <= 64`).
    pub extra_ks_per_node: &'a [Vec<u64>],
}

impl<'a> DocTape<'a> {
    pub fn read_into(
        buf: &'a mut DocTapeBuf,
        p: &'a Projected,
        doc_key: i64,
        schema: &TapeSchema,
        cache: &mut TapeCodeCache<'_>,
    ) -> Self {
        let cap = p.len() as usize;
        let f = p.f();
        let (code_info, extra_ks) = cache.info_for(f);
        let nk = schema.kinds.len();
        let nks = schema.kind_sets.len();
        let skip_comments = p.place_kind() == PlaceAmong::PastComments;

        buf.sub_end.clear(); buf.sub_end.resize(cap, 0);
        buf.start.clear(); buf.start.reserve(cap);
        buf.stop.clear(); buf.stop.reserve(cap);
        buf.par.clear(); buf.par.reserve(cap);
        buf.idx.clear(); buf.idx.reserve(cap);
        buf.counts_in_place.clear(); buf.counts_in_place.reserve(cap);
        buf.kind_id.clear(); buf.kind_id.reserve(cap);
        buf.field_id.clear(); buf.field_id.reserve(cap);
        buf.kind_name.clear();
        if schema.reads_kind_var { buf.kind_name.reserve(cap); }
        buf.field_name.clear();
        if schema.reads_field_var { buf.field_name.reserve(cap); }
        buf.deg.clear(); buf.deg.resize(cap, 0);
        buf.kind_cnt.clear(); buf.kind_cnt.resize(nk, 0);
        buf.ks_masks.clear();
        if nks > 0 { buf.ks_masks.reserve(cap); }
        buf.node_codes.clear();
        if nks > 64 { buf.node_codes.reserve(cap); }

        // Stack of open projected ancestors: `(local_id, tape_subtree_end, sibling_place_counter)`.
        buf.open.clear();
        let mut any_ks_mask = 0u64;
        let mut proj = p.nodes().peekable();
        f.preorder_kept_visit(|t_id, code, tend, tstart, tstop| {
            let Some(&(_, px)) = proj.peek() else { return };
            if px != t_id {
                return;
            }
            let (l, _) = proj.next().unwrap();
            while buf.open.last().is_some_and(|&(_, oe, _)| oe <= t_id) {
                let (ol, _, _) = buf.open.pop().unwrap();
                buf.sub_end[ol as usize] = l;
            }
            let ci = &code_info[code as usize];
            let p_id = buf.open.last().map_or(NONE, |o| o.0);
            let cip = ci.named && (!skip_comments || !ci.is_comment);
            let child_idx = match buf.open.last_mut() {
                None => 0,
                Some(o) => {
                    let cur = o.2;
                    if cip {
                        o.2 += 1;
                    }
                    cur
                }
            };
            if p_id != NONE {
                buf.deg[p_id as usize] += 1;
            }
            if ci.kind_id != NO_ID {
                buf.kind_cnt[ci.kind_id as usize] += 1;
            }
            buf.start.push(tstart);
            buf.stop.push(tstop);
            buf.par.push(p_id);
            buf.idx.push(child_idx);
            buf.counts_in_place.push(cip);
            buf.kind_id.push(ci.kind_id);
            buf.field_id.push(ci.field_id);
            if schema.reads_kind_var {
                buf.kind_name.push(ci.kind_name);
            }
            if schema.reads_field_var {
                buf.field_name.push(ci.field_name);
            }
            if nks > 0 {
                any_ks_mask |= ci.ks_mask;
                buf.ks_masks.push(ci.ks_mask);
            }
            if nks > 64 {
                buf.node_codes.push(code);
            }
            buf.open.push((l, tend, 0));
        });

        let n = buf.par.len();
        for &(ol, _, _) in &buf.open {
            buf.sub_end[ol as usize] = n as u32;
        }
        buf.sub_end.truncate(n);
        // Flat CSR children.
        buf.child_off.clear();
        buf.child_off.reserve(n + 1);
        let mut total = 0u32;
        buf.child_off.push(0);
        for &d in &buf.deg[..n] {
            total += d;
            buf.child_off.push(total);
        }
        buf.child_buf.clear();
        buf.child_buf.resize(total as usize, 0);
        buf.cursor.clear();
        buf.cursor.extend_from_slice(&buf.child_off[..n]);
        for l in 0..n {
            let p_id = buf.par[l];
            if p_id != NONE {
                let slot = buf.cursor[p_id as usize];
                buf.child_buf[slot as usize] = l as u32;
                buf.cursor[p_id as usize] = slot + 1;
            }
        }

        // Flat CSR nodes-by-kind.
        buf.by_kind_off.clear();
        buf.by_kind_off.reserve(nk + 1);
        let mut ktot = 0u32;
        buf.by_kind_off.push(0);
        for &c in &buf.kind_cnt {
            ktot += c;
            buf.by_kind_off.push(ktot);
        }
        buf.by_kind_buf.clear();
        buf.by_kind_buf.resize(ktot as usize, 0);
        buf.kcur.clear();
        buf.kcur.extend_from_slice(&buf.by_kind_off[..nk]);
        for l in 0..n {
            let kid = buf.kind_id[l];
            if kid != NO_ID {
                let slot = buf.kcur[kid as usize];
                buf.by_kind_buf[slot as usize] = l as u32;
                buf.kcur[kid as usize] = slot + 1;
            }
        }

        buf.extra_ks_per_node.clear();
        if nks > 64 {
            buf.extra_ks_per_node.reserve(n);
            for &c in &buf.node_codes {
                buf.extra_ks_per_node.push(extra_ks[c as usize].clone());
            }
        }

        let file_key = i64::from(p.file());
        let is_guest = p.key() != p.file();
        DocTape {
            p,
            source: p.facts.source.as_str(),
            doc_key,
            file_key,
            is_guest,
            n,
            sub_end: &buf.sub_end,
            start: &buf.start,
            stop: &buf.stop,
            par: &buf.par,
            idx: &buf.idx,
            counts_in_place: &buf.counts_in_place,
            kind_id: &buf.kind_id,
            field_id: &buf.field_id,
            kind_name: &buf.kind_name,
            field_name: &buf.field_name,
            child_off: &buf.child_off,
            child_buf: &buf.child_buf,
            by_kind_off: &buf.by_kind_off,
            by_kind_buf: &buf.by_kind_buf,
            ks_masks: &buf.ks_masks,
            ks_present_mask: any_ks_mask,
            extra_ks_per_node: &buf.extra_ks_per_node,
        }
    }

    #[inline]
    pub fn ks_is_absent(&self, ks: usize) -> bool {
        ks < 64 && (self.ks_present_mask & (1u64 << ks)) == 0
    }

    /// On-demand nearest strict ancestor in kind set `ks` (walks ~4-6 parent hops in L1 cache instead of
    /// eagerly materializing 15-25 full-document `near_ks` arrays across all 9.6M nodes!).
    #[inline]
    pub fn near_of(&self, ks: usize, l: usize) -> u32 {
        if self.ks_is_absent(ks) || l >= self.n {
            return NONE;
        }
        if ks < 64 {
            let bit = 1u64 << ks;
            let mut cur = self.par[l];
            while cur != NONE {
                if (self.ks_masks[cur as usize] & bit) != 0 {
                    return cur;
                }
                cur = self.par[cur as usize];
            }
            NONE
        } else {
            let mut cur = self.par[l];
            while cur != NONE {
                if self.in_ks(cur, ks) {
                    return cur;
                }
                cur = self.par[cur as usize];
            }
            NONE
        }
    }

    /// On-demand `(nearest_anc, child_of_anc_holding_l)` for `rr_near_child_ks`.
    #[inline]
    pub fn near_and_child_of(&self, ks: usize, l: usize) -> (u32, u32) {
        if self.ks_is_absent(ks) || l >= self.n {
            return (NONE, NONE);
        }
        let mut child = l as u32;
        let mut cur = self.par[l];
        if ks < 64 {
            let bit = 1u64 << ks;
            while cur != NONE {
                if (self.ks_masks[cur as usize] & bit) != 0 {
                    return (cur, child);
                }
                child = cur;
                cur = self.par[cur as usize];
            }
            (NONE, NONE)
        } else {
            while cur != NONE {
                if self.in_ks(cur, ks) {
                    return (cur, child);
                }
                child = cur;
                cur = self.par[cur as usize];
            }
            (NONE, NONE)
        }
    }

    #[inline]
    pub fn children(&self, l: u32) -> &[u32] {
        let i = l as usize;
        &self.child_buf[self.child_off[i] as usize..self.child_off[i + 1] as usize]
    }

    #[inline]
    pub fn nodes_of_kind(&self, kid: u16) -> &[u32] {
        let i = kid as usize;
        &self.by_kind_buf[self.by_kind_off[i] as usize..self.by_kind_off[i + 1] as usize]
    }

    #[inline]
    pub fn text(&self, l: u32) -> &'a str {
        let i = l as usize;
        let s = self.start[i] as usize;
        let e = self.stop[i] as usize;
        self.source.get(s..e).unwrap_or("")
    }

    /// Whether `n` is strictly within ancestor `a` (`within(n, a)`).
    #[inline]
    pub fn within(&self, n: u32, a: u32) -> bool {
        let (ni, ai) = (n as usize, a as usize);
        ni > ai && ai < self.n && ni < self.sub_end[ai] as usize
    }

    /// Whether node `l` belongs to kind set `ks`.
    #[inline]
    pub fn in_ks(&self, l: u32, ks: usize) -> bool {
        let i = l as usize;
        if i >= self.n {
            return false;
        }
        if ks < 64 {
            (self.ks_masks[i] & (1u64 << ks)) != 0
        } else {
            let w = (ks - 64) / 64;
            let b = (ks - 64) % 64;
            (self.extra_ks_per_node[i][w] & (1u64 << b)) != 0
        }
    }

    /// `node_order(n, k)` / `@rr_node_order(n)`: `(doc_key << 32) | order(n)`.
    #[inline]
    pub fn node_order(&self, l: u32) -> i64 {
        (self.doc_key << 32) | i64::from(self.p.order(l))
    }
}
