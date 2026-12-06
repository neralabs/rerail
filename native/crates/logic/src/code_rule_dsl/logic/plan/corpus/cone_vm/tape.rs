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
    /// Kind sets referenced by `Lit::Nearest` or `rr_near_child_*` / `rr_inside_*` / `rr_has_*`.
    /// `(sorted kind names, needs_near_child)`.
    pub kind_sets: Vec<(Vec<String>, bool)>,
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

    pub fn intern_kind_set(&mut self, mut names: Vec<String>, needs_child: bool) -> usize {
        names.sort();
        names.dedup();
        if let Some(pos) = self.kind_sets.iter().position(|(ns, _)| *ns == names) {
            if needs_child {
                self.kind_sets[pos].1 = true;
            }
            return pos;
        }
        let pos = self.kind_sets.len();
        self.kind_sets.push((names, needs_child));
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
            for (ksi, (names, _)) in self.schema.kind_sets.iter().enumerate() {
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
    pub tid: Vec<u32>,
    pub end: Vec<u32>,
    pub start: Vec<u32>,
    pub stop: Vec<u32>,
    pub par: Vec<u32>,
    pub idx: Vec<u32>,
    pub counts_in_place: Vec<bool>,
    pub kind_id: Vec<u16>,
    pub field_id: Vec<u16>,
    pub kind_name: Vec<&'static str>,
    pub field_name: Vec<&'static str>,
    /// Flat CSR children: children of `l` are `&child_buf[child_off[l]..child_off[l+1]]`.
    pub child_off: Vec<u32>,
    pub child_buf: Vec<u32>,
    /// Flat CSR nodes by `kind_id`: nodes of kind `k` are `&by_kind_buf[by_kind_off[k]..by_kind_off[k+1]]`.
    pub by_kind_off: Vec<u32>,
    pub by_kind_buf: Vec<u32>,
    /// Precomputed `nearest(l, a, ks)` per kind set `ks`: `near_ks[ks][l]`.
    pub near_ks: Vec<Vec<u32>>,
    /// Precomputed `rr_near_child_ks(a, c, l)` (`c` = child of `a` holding `l`) when `schema.kind_sets[ks].1`.
    pub near_child_ks: Vec<Vec<u32>>,
    /// Per-node kind-set bitmask (for `ks < 64`) enabling O(1) `in_ks(l, ks)`.
    pub ks_masks: Vec<u64>,
    /// Per-node extra kind-set membership for `ks >= 64` (empty when `nks <= 64`).
    pub extra_ks_per_node: Vec<Vec<u64>>,
}

impl<'a> DocTape<'a> {
    pub fn read(p: &'a Projected, doc_key: i64, schema: &TapeSchema, cache: &mut TapeCodeCache<'_>) -> Self {
        let cap = p.len() as usize;
        let f = p.f();
        let (code_info, extra_ks) = cache.info_for(f);
        let nk = schema.kinds.len();
        let nks = schema.kind_sets.len();
        let skip_comments = p.place_kind() == PlaceAmong::PastComments;

        let mut tid = Vec::with_capacity(cap);
        let mut end = Vec::with_capacity(cap);
        let mut start = Vec::with_capacity(cap);
        let mut stop = Vec::with_capacity(cap);
        let mut par = Vec::with_capacity(cap);
        let mut idx = Vec::with_capacity(cap);
        let mut counts_in_place = Vec::with_capacity(cap);
        let mut kind_id = Vec::with_capacity(cap);
        let mut field_id = Vec::with_capacity(cap);
        let mut kind_name = if schema.reads_kind_var { Vec::with_capacity(cap) } else { Vec::new() };
        let mut field_name = if schema.reads_field_var { Vec::with_capacity(cap) } else { Vec::new() };
        let mut deg = vec![0u32; cap];
        let mut kind_cnt = vec![0u32; nk];
        let mut ks_masks: Vec<u64> = if nks > 0 { Vec::with_capacity(cap) } else { Vec::new() };
        let mut node_codes: Vec<u32> = if nks > 64 { Vec::with_capacity(cap) } else { Vec::new() };

        // Stack of open projected ancestors: `(local_id, tape_subtree_end, sibling_place_counter)`.
        let mut open: Vec<(u32, u32, u32)> = Vec::with_capacity(64);
        let mut proj = p.nodes().peekable();
        f.preorder_kept_visit(|t_id, code, tend, tstart, tstop| {
            let Some(&(_, px)) = proj.peek() else { return };
            if px != t_id {
                return;
            }
            let (l, _) = proj.next().unwrap();
            while open.last().is_some_and(|&(_, oe, _)| oe <= t_id) {
                open.pop();
            }
            let ci = &code_info[code as usize];
            let p_id = open.last().map_or(NONE, |o| o.0);
            let cip = ci.named && (!skip_comments || !ci.is_comment);
            let child_idx = match open.last_mut() {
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
                deg[p_id as usize] += 1;
            }
            if ci.kind_id != NO_ID {
                kind_cnt[ci.kind_id as usize] += 1;
            }
            tid.push(t_id);
            end.push(tend);
            start.push(tstart);
            stop.push(tstop);
            par.push(p_id);
            idx.push(child_idx);
            counts_in_place.push(cip);
            kind_id.push(ci.kind_id);
            field_id.push(ci.field_id);
            if schema.reads_kind_var {
                kind_name.push(ci.kind_name);
            }
            if schema.reads_field_var {
                field_name.push(ci.field_name);
            }
            if nks > 0 {
                ks_masks.push(ci.ks_mask);
            }
            if nks > 64 {
                node_codes.push(code);
            }
            open.push((l, tend, 0));
        });

        let n = tid.len();
        // Flat CSR children.
        let mut child_off = Vec::with_capacity(n + 1);
        let mut total = 0u32;
        child_off.push(0);
        for &d in &deg[..n] {
            total += d;
            child_off.push(total);
        }
        let mut child_buf = vec![0u32; total as usize];
        let mut cursor = child_off[..n].to_vec();
        for l in 0..n {
            let p_id = par[l];
            if p_id != NONE {
                let slot = cursor[p_id as usize];
                child_buf[slot as usize] = l as u32;
                cursor[p_id as usize] = slot + 1;
            }
        }

        // Flat CSR nodes-by-kind.
        let mut by_kind_off = Vec::with_capacity(nk + 1);
        let mut ktot = 0u32;
        by_kind_off.push(0);
        for &c in &kind_cnt {
            ktot += c;
            by_kind_off.push(ktot);
        }
        let mut by_kind_buf = vec![0u32; ktot as usize];
        let mut kcur = by_kind_off[..nk].to_vec();
        for l in 0..n {
            let kid = kind_id[l];
            if kid != NO_ID {
                let slot = kcur[kid as usize];
                by_kind_buf[slot as usize] = l as u32;
                kcur[kid as usize] = slot + 1;
            }
        }

        // Fused preorder nearest + near_child arrays for all kind sets (outer loop over `ksi` so each `near` array is
        // written strictly sequentially in L1 cache with zero inner-loop branches on `ksi < 64` or `needs_child`!).
        let mut near_ks: Vec<Vec<u32>> = (0..nks).map(|_| vec![NONE; n]).collect();
        let mut near_child_ks: Vec<Vec<u32>> = schema
            .kind_sets
            .iter()
            .map(|(_, need_c)| if *need_c { vec![NONE; n] } else { Vec::new() })
            .collect();
        for ksi in 0..nks {
            let near = &mut near_ks[ksi];
            let has_child = !near_child_ks[ksi].is_empty();
            if ksi < 64 {
                let bit = 1u64 << ksi;
                if !has_child {
                    for l in 0..n {
                        let p_id = par[l];
                        if p_id != NONE {
                            let pi = p_id as usize;
                            near[l] = if (ks_masks[pi] & bit) != 0 { p_id } else { near[pi] };
                        }
                    }
                } else {
                    let nchild = &mut near_child_ks[ksi];
                    for l in 0..n {
                        let p_id = par[l];
                        if p_id != NONE {
                            let pi = p_id as usize;
                            if (ks_masks[pi] & bit) != 0 {
                                near[l] = p_id;
                                nchild[l] = l as u32;
                            } else {
                                near[l] = near[pi];
                                nchild[l] = nchild[pi];
                            }
                        }
                    }
                }
            } else {
                let w = (ksi - 64) / 64;
                let bit = 1u64 << ((ksi - 64) % 64);
                let nchild = &mut near_child_ks[ksi];
                for l in 0..n {
                    let p_id = par[l];
                    if p_id != NONE {
                        let pi = p_id as usize;
                        if (extra_ks[node_codes[pi] as usize][w] & bit) != 0 {
                            near[l] = p_id;
                            if has_child {
                                nchild[l] = l as u32;
                            }
                        } else {
                            near[l] = near[pi];
                            if has_child {
                                nchild[l] = nchild[pi];
                            }
                        }
                    }
                }
            }
        }

        let extra_ks_per_node = if nks > 64 {
            node_codes.iter().map(|&c| extra_ks[c as usize].clone()).collect()
        } else {
            Vec::new()
        };

        let file_key = i64::from(p.file());
        let is_guest = p.key() != p.file();
        DocTape {
            p,
            source: p.facts.source.as_str(),
            doc_key,
            file_key,
            is_guest,
            n,
            tid,
            end,
            start,
            stop,
            par,
            idx,
            counts_in_place,
            kind_id,
            field_id,
            kind_name,
            field_name,
            child_off,
            child_buf,
            by_kind_off,
            by_kind_buf,
            near_ks,
            near_child_ks,
            ks_masks,
            extra_ks_per_node,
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
        ni > ai && ni < self.n && ai < self.n && self.tid[ni] < self.end[ai]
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
