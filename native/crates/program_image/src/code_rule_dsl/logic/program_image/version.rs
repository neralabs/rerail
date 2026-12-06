//! A program's versions (decision 0173 §7): a base image, a view of a parent's rules (ranges of its rule ids; the
//! parent a base or an overlay, decision 0244), or an overlay (a parent and a delta image: the rules it adds, the
//! parent's it removes, the parts it replaces). A shared image is never
//! changed; a version is made by an edit (`build::Builder`) and costs the edit. An overlay whose edit reaches half its
//! parent is folded into a new base, which keeps the stack's atom and relation ids.
//!
//! Everything is looked up by id, through the stack: texts, relations, rules (by id, by head, by the literals that
//! read a relation), declarations, facts, inputs and outputs. A version's digest is kept as it is made: its parent's,
//! less what the edit removes or replaces, plus what it adds.
use rerail_blocks::vector::Vector;
use super::handles::{AtomRef, IdMap, RuleRef};
use super::{AtomId, Cell, Image, RelId, RuleId, bad};
use crate::code_rule_dsl::logic::front::name::Lists;
use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

/// Fewest ranges a view may have; it may have up to a quarter of its parent's rules (`max_ranges`, decision 0244).
/// Past that a subset is an overlay.
pub const MAX_RANGES: usize = 32;

/// Most ranges a view of a parent of `rules` rules may have: a quarter of them, never fewer than `MAX_RANGES`.
pub fn max_ranges(rules: usize) -> usize {
    (rules / 4).max(MAX_RANGES)
}

/// A version's slot for what a layer above keeps of it, dropped with it: the pass manager's analyses
/// (`manager::Store`), of a type this crate does not know.
#[derive(Default)]
pub struct Held(pub std::sync::OnceLock<Box<dyn std::any::Any + Send + Sync>>);

/// Each form holds its analyses (in its `held` slot, decision 0281 §2), made as they are asked for and dropped with it.
pub enum Version {
    Base { image: Arc<Image>, digest: u64, analyses: Held },
    /// Ranges of `parent`'s rule ids, ascending; `parent` is never a view (a view of a view is of its parent).
    View { parent: Arc<Version>, ranges: Vec<(u32, u32)>, size: usize, digest: u64, analyses: Held },
    Overlay { parent: Arc<Version>, delta: Arc<Image>, size: usize, depth: usize, digest: u64, analyses: Held },
    /// The union of versions encoded apart (decision 0639 §4, a program linked from its modules' images): `header`, a
    /// version of no rules, holds every name of every part and the program's fields, and its ids are the union's;
    /// each part's kept rules are the union's, read through its `IdMap`, part `k`'s rule `j` the union's rule
    /// `base_k + j`. No rule is copied. `extends`: the union whose parts this one's begin with (a program's link of
    /// its library's union and its own module, `Version::union_on`), by which what is kept of the library is found.
    Union { header: Arc<Version>, parts: Vec<(Arc<UnionPart>, u32)>, end: u32, size: usize, digest: u64, analyses: Held, extends: Option<Arc<Version>> },
}

/// A part of a union (`Version::Union`): a version of ids of its own, the ranges of its rule ids the union keeps
/// (ascending), its ids in the union's, and the union's relations in its own.
pub struct UnionPart {
    pub version: Arc<Version>,
    pub keep: Vec<(u32, u32)>,
    pub map: IdMap,
    back: std::collections::HashMap<u32, u32>,
}

/// A version's rules where they lie (`Version::rule_places`): each rule's image (a layer of the version, a union's
/// part's with the part's ids) and its number there. The images are held, so the places outlive no image.
#[derive(Default)]
pub struct RulePlaces {
    layers: Vec<(Arc<Image>, Option<Arc<UnionPart>>)>,
    /// Each rule: its layer, its number in the layer's image, its id in the version.
    rules: Vec<(u32, u32, RuleId)>,
}

impl RulePlaces {
    pub fn len(&self) -> usize {
        self.rules.len()
    }
    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }
    /// The `i`th rule, read where it lies.
    pub fn get(&self, i: usize) -> RuleRef<'_> {
        let (l, k, id) = self.rules[i];
        let (image, part) = &self.layers[l as usize];
        let r = RuleRef::new(image, k, id);
        match part {
            Some(p) => r.in_union(id, &p.map),
            None => r,
        }
    }
    fn layer(&mut self, image: &Arc<Image>, part: Option<&Arc<UnionPart>>) -> u32 {
        self.layers.push((Arc::clone(image), part.cloned()));
        (self.layers.len() - 1) as u32
    }
    /// The rules from `start` on, each kept where `id` gives its id (kept, as it reads in the version above), else
    /// left out.
    fn keep_from(&mut self, start: usize, id: impl Fn(RuleId) -> Option<RuleId>) {
        let tail = self.rules.split_off(start);
        self.rules.extend(tail.into_iter().filter_map(|(l, k, r)| id(r).map(|r| (l, k, r))));
    }
}

impl UnionPart {
    /// Part `version`, its rules in `keep` kept, its ids in the union's `map`.
    pub fn new(version: Arc<Version>, keep: Vec<(u32, u32)>, map: IdMap) -> Result<UnionPart, String> {
        if matches!(*version, Version::Union { .. }) {
            return Err(bad("a union's part is no union"));
        }
        if map.atoms.len() != version.atom_end() as usize || map.rels.len() != version.rel_end() as usize {
            return Err(bad("a union's part's map is not of its ids"));
        }
        let back = map.rels.iter().enumerate().map(|(local, &u)| (u, local as u32)).collect();
        Ok(UnionPart { version, keep, map, back })
    }
    /// Part `version` as the union of header `header` names it: each of its atoms and relations found there by its
    /// text (a stored union read back).
    pub fn found_in(header: &Version, version: Arc<Version>, keep: Vec<(u32, u32)>) -> Result<UnionPart, String> {
        let atoms = (0..version.atom_end()).map(|a| header.find(version.text(AtomId(a))).map(|x| x.0).ok_or_else(|| bad("a union's part names a text its header does not"))).collect::<Result<_, _>>()?;
        let rels = (0..version.rel_end()).map(|r| header.rel(version.rel_name(RelId(r))).map(|x| x.0).ok_or_else(|| bad("a union's part names a relation its header does not"))).collect::<Result<_, _>>()?;
        UnionPart::new(version, keep, IdMap { atoms, rels })
    }
    /// The whole of `version`'s rules, as `keep` ranges.
    pub fn all(version: &Version) -> Vec<(u32, u32)> {
        vec![(0, version.rule_end())]
    }
    fn kept(&self, id: RuleId) -> bool {
        Version::in_ranges(&self.keep, id.0)
    }
    /// The union's relation `rel` in this part's ids.
    fn local(&self, rel: RelId) -> Option<RelId> {
        self.back.get(&rel.0).map(|&r| RelId(r))
    }
}

/// A version as its size and digest: what tells two apart (`differences` shows them).
impl std::fmt::Debug for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Version {{ rules: {}, digest: {:#x} }}", self.size(), self.digest())
    }
}

/// What a version is made of over its parent (`Version::layer`).
pub enum Layer<'v> {
    Base(&'v [u8]),
    Overlay(&'v Arc<Version>, &'v [u8]),
    View(&'v Arc<Version>, &'v [(u32, u32)]),
    /// A union's header and its parts, each with its base.
    Union(&'v Arc<Version>, &'v [(Arc<UnionPart>, u32)]),
}

/// What made a version: which form an edit took.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Made {
    View,
    Overlay,
    Folded,
}

/// A declaration: its relation's name, and its columns' names and types.
#[derive(Clone, Copy)]
pub struct DeclRef<'v> {
    im: &'v Image,
    k: usize,
}

impl<'v> DeclRef<'v> {
    pub fn name(self) -> AtomId {
        self.im.decl_name(self.k)
    }
    pub fn cols(self) -> impl ExactSizeIterator<Item = (AtomId, AtomId)> + 'v {
        self.im.decl_cols(self.k)
    }
    pub fn arity(self) -> usize {
        self.cols().len()
    }
    pub fn hash(self) -> u64 {
        self.im.decl_hash(self.k)
    }
}

/// A fact relation: its name, whether it is one of the `.about` rows, and its rows.
#[derive(Clone, Copy)]
pub struct FactsRef<'v> {
    im: &'v Image,
    k: usize,
}

impl<'v> FactsRef<'v> {
    pub fn name(self) -> AtomId {
        self.im.fact_key(self.k).0
    }
    pub fn about(self) -> bool {
        self.im.fact_key(self.k).1
    }
    pub fn rows(self) -> impl ExactSizeIterator<Item = impl ExactSizeIterator<Item = Cell> + 'v> + 'v {
        self.im.fact_rows(self.k)
    }
    pub fn hash(self) -> u64 {
        self.im.fact_hash(self.k)
    }
}

/// A version's images, its own first, then its parent's.
struct Down<'v>(Option<&'v Version>);

impl<'v> Iterator for Down<'v> {
    type Item = &'v Image;
    fn next(&mut self) -> Option<&'v Image> {
        loop {
            match self.0? {
                Version::Base { image, .. } => {
                    self.0 = None;
                    return Some(image);
                }
                // A view has no image of its own: its ids are its parent's.
                Version::View { parent, .. } => self.0 = Some(parent),
                Version::Overlay { parent, delta, .. } => {
                    self.0 = Some(parent);
                    return Some(delta);
                }
                // A union's names are its header's.
                Version::Union { header, .. } => self.0 = Some(header),
            }
        }
    }
}

impl Version {
    /// The base `bytes` hold.
    pub fn open(bytes: &[u8]) -> Result<Arc<Version>, String> {
        Version::base_of(Image::open(bytes)?)
    }

    /// The base `bytes` hold, read where they are, not copied (`Image::open_shared`, decision 0394).
    pub fn open_shared(bytes: super::SharedBytes) -> Result<Arc<Version>, String> {
        Version::base_of(Image::open_shared(bytes)?)
    }

    /// The base its writer wrote (`Builder::image`), read where it was written: no copy, and the writer's own checks
    /// (`Placing::finish`, decision 0464).
    pub fn of_image(image: Image) -> Result<Arc<Version>, String> {
        Version::base_of(image)
    }

    /// The overlay of `parent` and the delta its writer wrote (`Builder::image`), read where it was written.
    pub fn over_image(parent: &Arc<Version>, delta: Image) -> Result<Arc<Version>, String> {
        Version::overlay_of(parent, delta)
    }

    fn base_of(image: Image) -> Result<Arc<Version>, String> {
        if image.is_delta() {
            return Err(bad("a delta is opened over its parent (`Version::over`)"));
        }
        let digest = image.own_sum();
        Ok(Arc::new(Version::Base { image: Arc::new(image), digest, analyses: Held::default() }))
    }

    /// The overlay of `parent` and the delta `bytes` hold, read where they are (`Image::open_shared`, decision 0394).
    pub fn over_shared(parent: &Arc<Version>, bytes: super::SharedBytes) -> Result<Arc<Version>, String> {
        Version::overlay_of(parent, Image::open_shared(bytes)?)
    }

    /// Whether its own image (a base's, or an overlay's delta) is read where a store holds it, not copied.
    pub fn is_shared(&self) -> bool {
        self.top().is_shared()
    }

    /// The overlay of `parent` and the delta `bytes` hold: the delta's bases must be `parent`'s id spaces, and what
    /// it removes `parent`'s rules.
    pub fn over(parent: &Arc<Version>, bytes: &[u8]) -> Result<Arc<Version>, String> {
        Version::overlay_of(parent, Image::open(bytes)?)
    }

    fn overlay_of(parent: &Arc<Version>, delta: Image) -> Result<Arc<Version>, String> {
        if !delta.is_delta() || delta.atom_base() != parent.atom_end() || delta.rel_base() != parent.rel_end() || delta.rule_base() != parent.rule_end() {
            return Err(bad("a delta over another parent"));
        }
        let removed = delta.removed();
        if !removed.iter().all(|&g| parent.contains(RuleId(g))) {
            return Err(bad("a delta removes a rule its parent does not have"));
        }
        let mut d = parent.digest();
        for &g in removed {
            d = d.wrapping_sub(parent.rule(RuleId(g)).expect("checked").hash());
        }
        for k in 0..delta.decl_count() {
            if let Some(old) = parent.decl(delta.decl_name(k)) {
                d = d.wrapping_sub(old.hash());
            }
        }
        for &a in delta.u32s(super::R::DeclGone) {
            if let Some(old) = parent.decl(AtomId(a)) {
                d = d.wrapping_sub(old.hash());
            }
        }
        for k in 0..delta.fact_count() {
            let (a, about) = delta.fact_key(k);
            if !about && let Some(old) = parent.facts(a) {
                d = d.wrapping_sub(old.hash());
            }
        }
        for &key in delta.u32s(super::R::FactGone) {
            if let Some(old) = parent.facts(AtomId(key)) {
                d = d.wrapping_sub(old.hash());
            }
        }
        if delta.owns() & 1 != 0 {
            d = d.wrapping_sub(parent.inputs_hash());
        }
        if delta.owns() & 2 != 0 {
            d = d.wrapping_sub(parent.outputs_hash());
        }
        if delta.owns() & 4 != 0 {
            for f in parent.about_facts() {
                d = d.wrapping_sub(f.hash());
            }
        }
        d = d.wrapping_add(delta.own_sum());
        let size = parent.size() - removed.len() + delta.rules();
        Ok(Arc::new(Version::Overlay { parent: parent.clone(), size, depth: parent.depth() + 1, digest: d, delta: Arc::new(delta), analyses: Held::default() }))
    }

    /// A view of `parent`'s rules in `ranges` (of its rule ids), of `size` rules and digest `digest` (the builder's).
    pub fn view(parent: &Arc<Version>, ranges: Vec<(u32, u32)>, size: usize, digest: u64) -> Arc<Version> {
        debug_assert!(!matches!(**parent, Version::View { .. }), "a view of a view is of its parent");
        Arc::new(Version::View { parent: parent.clone(), ranges, size, digest, analyses: Held::default() })
    }
    /// The union of `parts` named by `header` (`Version::Union`): `header` holds no rules, and every part's map is
    /// into its ids. Its digest is the header's and each kept rule's, as a fold of it has.
    pub fn union(header: Arc<Version>, parts: Vec<Arc<UnionPart>>) -> Result<Arc<Version>, String> {
        if header.size() != 0 {
            return Err(bad("a union's header holds no rules"));
        }
        let mut digest = header.digest();
        let (mut size, mut end) = (0, 0u32);
        let mut out = Vec::with_capacity(parts.len());
        for p in parts {
            if p.map.atoms.iter().any(|&a| a >= header.atom_end()) || p.map.rels.iter().any(|&r| r >= header.rel_end()) {
                return Err(bad("a union's part's map is past its header"));
            }
            for r in p.version.rules().filter(|r| p.kept(r.id())) {
                size += 1;
                digest = digest.wrapping_add(r.hash());
            }
            let base = end;
            end += p.version.rule_end();
            out.push((p, base));
        }
        Ok(Arc::new(Version::Union { header, parts: out, end, size, digest, analyses: Held::default(), extends: None }))
    }
    /// The union of `parts` named by `header` (`union`) whose parts begin with union `base`'s, the same parts: a
    /// program's link of its library's union and its own module. Its size and digest are `base`'s with its own parts'
    /// added, and it `extends` `base`.
    pub fn union_on(base: &Arc<Version>, header: Arc<Version>, parts: Vec<Arc<UnionPart>>) -> Result<Arc<Version>, String> {
        let Version::Union { parts: had, end: had_end, size: had_size, digest: had_digest, header: had_header, .. } = &**base else { return Err(bad("a union on a version that is no union")) };
        if parts.len() < had.len() || !had.iter().zip(&parts).all(|((a, _), b)| Arc::ptr_eq(a, b)) {
            return Err(bad("a union on another whose parts are not its first"));
        }
        if header.size() != 0 {
            return Err(bad("a union's header holds no rules"));
        }
        let mut digest = had_digest.wrapping_sub(had_header.digest()).wrapping_add(header.digest());
        let (mut size, mut end) = (*had_size, *had_end);
        let mut out: Vec<(Arc<UnionPart>, u32)> = had.clone();
        for p in parts.into_iter().skip(had.len()) {
            if p.map.atoms.iter().any(|&a| a >= header.atom_end()) || p.map.rels.iter().any(|&r| r >= header.rel_end()) {
                return Err(bad("a union's part's map is past its header"));
            }
            for r in p.version.rules().filter(|r| p.kept(r.id())) {
                size += 1;
                digest = digest.wrapping_add(r.hash());
            }
            let base = end;
            end += p.version.rule_end();
            out.push((p, base));
        }
        Ok(Arc::new(Version::Union { header, parts: out, end, size, digest, analyses: Held::default(), extends: Some(Arc::clone(base)) }))
    }
    /// The union this version's union extends (`union_on`): of this version, or of the version it is an edit of.
    pub fn extends(&self) -> Option<&Arc<Version>> {
        match self {
            Version::Union { extends, .. } => extends.as_ref(),
            Version::View { parent, .. } | Version::Overlay { parent, .. } => parent.extends(),
            Version::Base { .. } => None,
        }
    }
    /// A union's header and parts (`Version::union`); `None` for any other version.
    pub fn union_parts(&self) -> Option<(&Arc<Version>, impl Iterator<Item = &Arc<UnionPart>>)> {
        match self {
            Version::Union { header, parts, .. } => Some((header, parts.iter().map(|(p, _)| p))),
            _ => None,
        }
    }
    /// The part of a union that numbers rule `id`, and its base.
    fn part_of(parts: &[(Arc<UnionPart>, u32)], id: RuleId) -> Option<(&UnionPart, u32)> {
        let at = parts.partition_point(|(_, base)| *base <= id.0);
        let (p, base) = parts.get(at.checked_sub(1)?)?;
        (id.0 - base < p.version.rule_end()).then_some((&**p, *base))
    }

    /// Its twin: the same layer (its image or delta, its parent, its ranges, its digest), as a version of its own
    /// with an empty slot (`held`). What a version's analysis makes over it is made over its twin: kept in the
    /// version's slot, it would hold its parent, the version itself, which then never drops (Q377).
    pub fn twin(&self) -> Arc<Version> {
        Arc::new(match self {
            Version::Base { image, digest, .. } => Version::Base { image: image.clone(), digest: *digest, analyses: Held::default() },
            Version::View { parent, ranges, size, digest, .. } => Version::View { parent: parent.clone(), ranges: ranges.clone(), size: *size, digest: *digest, analyses: Held::default() },
            Version::Overlay { parent, delta, size, depth, digest, .. } => {
                Version::Overlay { parent: parent.clone(), delta: delta.clone(), size: *size, depth: *depth, digest: *digest, analyses: Held::default() }
            }
            Version::Union { header, parts, end, size, digest, extends, .. } => Version::Union { header: header.clone(), parts: parts.clone(), end: *end, size: *size, digest: *digest, analyses: Held::default(), extends: extends.clone() },
        })
    }
    /// Whether rule id `k` is in `ranges`.
    fn in_ranges(ranges: &[(u32, u32)], k: u32) -> bool {
        let at = ranges.partition_point(|&(s, _)| s <= k);
        at > 0 && k < ranges[at - 1].1
    }

    fn down(&self) -> Down<'_> {
        Down(Some(self))
    }
    /// The image this version's own ids are numbered in: a base's, a view's parent's, an overlay's delta.
    fn top(&self) -> &Image {
        self.down().next().expect("a version has an image")
    }
    /// The base image this version is over, at the bottom of its stack.
    pub fn root(&self) -> &Arc<Image> {
        match self {
            Version::Base { image, .. } => image,
            Version::View { parent, .. } | Version::Overlay { parent, .. } => parent.root(),
            Version::Union { header, .. } => header.root(),
        }
    }
    /// Whether `im` is one of this version's images: its ids are this version's.
    pub fn holds_image(&self, im: &Image) -> bool {
        self.down().any(|x| std::ptr::eq(x, im))
    }

    /// The slot its analyses are kept in (decision 0281 §2): the pass manager's store, which it puts there on first use
    /// (`manager::VersionAnalyses`).
    pub fn held(&self) -> &Held {
        match self {
            Version::Base { analyses, .. } | Version::View { analyses, .. } | Version::Overlay { analyses, .. } | Version::Union { analyses, .. } => analyses,
        }
    }
    /// The number of rules.
    pub fn size(&self) -> usize {
        match self {
            Version::Base { image, .. } => image.rules(),
            Version::View { size, .. } | Version::Overlay { size, .. } | Version::Union { size, .. } => *size,
        }
    }
    /// O(depth) estimate of the version's declared relations (base/header count), used to size header-heavy edits
    /// against `Builder::size` without materializing `decls()`.
    pub(crate) fn approx_decl_count(&self) -> usize {
        match self {
            Version::Base { image, .. } => image.decl_count(),
            Version::View { parent, .. } => parent.approx_decl_count(),
            Version::Overlay { parent, delta, .. } => parent.approx_decl_count().max(delta.decl_count()),
            Version::Union { header, .. } => header.approx_decl_count(),
        }
    }
    /// Every rule its stack numbers, by id, ascending: its own and those an overlay above removed (decision 0385,
    /// `build::flat`).
    pub(crate) fn stack_rules(&self) -> Vec<RuleRef<'_>> {
        if let Version::Union { parts, .. } = self {
            return parts.iter().flat_map(|(p, base)| p.version.rules().map(move |r| r.in_union(RuleId(base + r.id().0), &p.map))).collect();
        }
        let mut layers: Vec<&Image> = self.down().collect();
        layers.reverse();
        layers.into_iter().flat_map(|im| {
            let base = if im.is_delta() { im.rule_base() } else { 0 };
            (0..im.rules() as u32).map(move |k| RuleRef::new(im, k, RuleId(base + k)))
        }).collect()
    }
    /// How many deltas are stacked on the base.
    pub fn depth(&self) -> usize {
        match self {
            Version::Base { .. } => 0,
            Version::View { parent, .. } => parent.depth(),
            Version::Overlay { depth, .. } => *depth,
            Version::Union { header, .. } => header.depth(),
        }
    }
    /// A base's image bytes, as they are stored (`program_text::encode_version`); `None` for a view or an overlay.
    pub fn base_bytes(&self) -> Option<&[u8]> {
        match self {
            Version::Base { image, .. } => Some(image.bytes()),
            _ => None,
        }
    }
    /// Its own image, as it is held (decision 0464: a record's piece takes it so, uncopied): a base's, or an overlay's
    /// delta; `None` for a view, which has none.
    pub fn own_image(&self) -> Option<&Arc<Image>> {
        match self {
            Version::Base { image, .. } => Some(image),
            Version::Overlay { delta, .. } => Some(delta),
            Version::View { .. } | Version::Union { .. } => None,
        }
    }
    /// What it is made of over its parent (decision 0333 §2): a base's image bytes, an overlay's parent and delta
    /// bytes, or a view's parent and ranges.
    pub fn layer(&self) -> Layer<'_> {
        match self {
            Version::Base { image, .. } => Layer::Base(image.bytes()),
            Version::Overlay { parent, delta, .. } => Layer::Overlay(parent, delta.bytes()),
            Version::View { parent, ranges, .. } => Layer::View(parent, ranges),
            Version::Union { header, parts, .. } => Layer::Union(header, parts),
        }
    }
    /// The view of `parent` less its rules `removed` (ascending): a view stored by what it leaves out, reopened.
    pub fn view_without(parent: &Arc<Version>, removed: &[u32]) -> Result<Arc<Version>, String> {
        super::build::view(parent, removed).ok_or_else(|| bad("a stored view is more ranges than a view holds"))
    }
    /// One past the last id of each id space: atoms, relations, rules.
    pub fn atom_end(&self) -> u32 {
        self.top().atom_end()
    }
    pub fn rel_end(&self) -> u32 {
        self.top().rel_end()
    }
    pub fn rule_end(&self) -> u32 {
        match self {
            Version::Union { end, .. } => *end,
            // A view's ids are its parent's, which may be a union's (past its header's image).
            Version::View { parent, .. } => parent.rule_end(),
            _ => self.top().rule_end(),
        }
    }
    /// The version's digest: the sum of its rules', declarations', fact relations' hashes, and its inputs' and
    /// outputs'. Kept as the version is made; equal programs have equal digests, whatever their stacks.
    pub fn digest(&self) -> u64 {
        match self {
            Version::Base { digest, .. } | Version::View { digest, .. } | Version::Overlay { digest, .. } | Version::Union { digest, .. } => *digest,
        }
    }

    // -- names --

    /// The text of atom `a`.
    pub fn text(&self, a: AtomId) -> &str {
        self.down().find(|im| a.0 >= im.atom_base()).expect("an atom of the stack").text(a)
    }
    /// The atom of `text`, if the version holds it.
    pub fn find(&self, text: &str) -> Option<AtomId> {
        self.down().find_map(|im| im.find(text))
    }
    /// The relation atom `a` names, if it names one.
    pub fn rel_of(&self, a: AtomId) -> Option<RelId> {
        self.down().find_map(|im| im.rel_of(a)).flatten()
    }
    /// The relation named `name`.
    pub fn rel(&self, name: &str) -> Option<RelId> {
        self.rel_of(self.find(name)?)
    }
    /// The atom naming relation `r`.
    pub fn rel_atom(&self, r: RelId) -> AtomId {
        self.down().find(|im| r.0 >= im.rel_base()).expect("a relation of the stack").rel_atom(r)
    }
    pub fn rel_name(&self, r: RelId) -> &str {
        let mut it = self.down();
        let im = it.find(|im| r.0 >= im.rel_base()).expect("a relation of the stack");
        let a = im.rel_atom(r);
        if a.0 >= im.atom_base() {
            return im.text(a);
        }
        it.find(|anc| a.0 >= anc.atom_base()).expect("an atom of the stack").text(a)
    }

    // -- rules --

    /// Each rule, in order: a base's, then each delta's added rules after what is left of its parent's.
    pub fn rules(&self) -> Box<dyn Iterator<Item = RuleRef<'_>> + '_> {
        match self {
            Version::Base { image, .. } => Box::new((0..image.rules() as u32).map(move |k| RuleRef::new(image, k, RuleId(k)))),
            Version::View { parent, ranges, .. } => match &**parent {
                Version::Base { image, .. } => Box::new(ranges.iter().flat_map(move |&(s, e)| (s..e).map(move |k| RuleRef::new(image, k, RuleId(k))))),
                _ => Box::new(parent.rules().filter(move |r| Self::in_ranges(ranges, r.id().0))),
            },
            Version::Overlay { parent, delta, .. } => {
                let removed = delta.removed();
                let base = delta.rule_base();
                Box::new(parent.rules().filter(move |r| removed.binary_search(&r.id().0).is_err()).chain((0..delta.rules() as u32).map(move |k| RuleRef::new(delta, k, RuleId(base + k)))))
            }
            Version::Union { parts, .. } => Box::new(parts.iter().flat_map(|(p, base)| p.version.rules().filter(|r| p.kept(r.id())).map(move |r| r.in_union(RuleId(base + r.id().0), &p.map)))),
        }
    }
    /// Each rule, in `rules`' order, where it lies (`RulePlaces`): a reader that reads rules by their place many
    /// times reads each in place, without the walk through the layers `rule` makes.
    pub fn rule_places(&self) -> RulePlaces {
        let mut places = RulePlaces::default();
        self.places_into(None, &mut places);
        places
    }
    fn places_into(&self, part: Option<&Arc<UnionPart>>, out: &mut RulePlaces) {
        let start = out.rules.len();
        match self {
            Version::Base { image, .. } => {
                let l = out.layer(image, part);
                out.rules.extend((0..image.rules() as u32).map(|k| (l, k, RuleId(k))));
            }
            Version::View { parent, ranges, .. } => {
                parent.places_into(part, out);
                out.keep_from(start, |id| Self::in_ranges(ranges, id.0).then_some(id));
            }
            Version::Overlay { parent, delta, .. } => {
                parent.places_into(part, out);
                let removed = delta.removed();
                out.keep_from(start, |id| removed.binary_search(&id.0).is_err().then_some(id));
                let (l, base) = (out.layer(delta, part), delta.rule_base());
                out.rules.extend((0..delta.rules() as u32).map(|k| (l, k, RuleId(base + k))));
            }
            Version::Union { parts, .. } => {
                for (p, base) in parts {
                    let at = out.rules.len();
                    p.version.places_into(Some(p), out);
                    out.keep_from(at, |id| p.kept(id).then_some(RuleId(base + id.0)));
                }
            }
        }
    }
    /// Whether rule `id` is one of this version's.
    pub fn contains(&self, id: RuleId) -> bool {
        self.rule(id).is_some()
    }
    /// Rule `id`, if it is one of this version's.
    pub fn rule(&self, id: RuleId) -> Option<RuleRef<'_>> {
        match self {
            Version::Base { image, .. } => (id.index() < image.rules()).then(|| RuleRef::new(image, id.0, id)),
            Version::View { parent, ranges, .. } => Self::in_ranges(ranges, id.0).then(|| parent.rule(id)).flatten(),
            Version::Overlay { parent, delta, .. } => {
                if id.0 >= delta.rule_base() {
                    (id.0 < delta.rule_end()).then(|| RuleRef::new(delta, id.0 - delta.rule_base(), id))
                } else if delta.removed().binary_search(&id.0).is_ok() {
                    None
                } else {
                    parent.rule(id)
                }
            }
            Version::Union { parts, .. } => {
                let (p, base) = Self::part_of(parts, id)?;
                let local = RuleId(id.0 - base);
                if !p.kept(local) {
                    return None;
                }
                p.version.rule(local).map(|r| r.in_union(id, &p.map))
            }
        }
    }
    /// The rules whose head is relation `rel`, in the order `rules` gives them.
    pub fn heads(&self, rel: RelId) -> Box<dyn Iterator<Item = RuleRef<'_>> + '_> {
        match self {
            Version::Base { image, .. } => Box::new(image.heads(rel).iter().map(move |&k| RuleRef::new(image, k, RuleId(k)))),
            Version::View { parent, ranges, .. } => Box::new(parent.heads(rel).filter(move |r| Self::in_ranges(ranges, r.id().0))),
            Version::Overlay { parent, delta, .. } => {
                let removed = delta.removed();
                let base = delta.rule_base();
                Box::new(parent.heads(rel).filter(move |r| removed.binary_search(&r.id().0).is_err()).chain(delta.heads(rel).iter().map(move |&k| RuleRef::new(delta, k, RuleId(base + k)))))
            }
            Version::Union { parts, .. } => Box::new(parts.iter().flat_map(move |(p, base)| {
                p.local(rel).into_iter().flat_map(move |local| p.version.heads(local).filter(|r| p.kept(r.id())).map(move |r| r.in_union(RuleId(base + r.id().0), &p.map)))
            })),
        }
    }
    /// The rules that came from rule `src` of the derivation's input (§9), in the order `rules` gives them.
    pub fn derived(&self, src: RuleId) -> Box<dyn Iterator<Item = RuleRef<'_>> + '_> {
        match self {
            Version::Base { image, .. } => Box::new(image.derived(src).map(move |k| RuleRef::new(image, k, RuleId(k)))),
            Version::View { parent, ranges, .. } => Box::new(parent.derived(src).filter(move |r| Self::in_ranges(ranges, r.id().0))),
            Version::Overlay { parent, delta, .. } => {
                let removed = delta.removed();
                let base = delta.rule_base();
                Box::new(parent.derived(src).filter(move |r| removed.binary_search(&r.id().0).is_err()).chain(delta.derived(src).map(move |k| RuleRef::new(delta, k, RuleId(base + k)))))
            }
            // A union's parts are encoded apart: none is a derivation of an input of the union's ids.
            Version::Union { .. } => Box::new(std::iter::empty()),
        }
    }
    /// The atoms in rules' bodies that read relation `rel` (an aggregate's included), each with its rule.
    pub fn readers(&self, rel: RelId) -> Box<dyn Iterator<Item = (RuleRef<'_>, AtomRef<'_>)> + '_> {
        match self {
            Version::Base { image, .. } => Box::new(image.reads(rel).map(move |(k, n)| (RuleRef::new(image, k, RuleId(k)), AtomRef::new(image, n)))),
            Version::View { parent, ranges, .. } => Box::new(parent.readers(rel).filter(move |(r, _)| Self::in_ranges(ranges, r.id().0))),
            Version::Overlay { parent, delta, .. } => {
                let removed = delta.removed();
                let base = delta.rule_base();
                Box::new(parent.readers(rel).filter(move |(r, _)| removed.binary_search(&r.id().0).is_err()).chain(delta.reads(rel).map(move |(k, n)| (RuleRef::new(delta, k, RuleId(base + k)), AtomRef::new(delta, n)))))
            }
            Version::Union { parts, .. } => Box::new(parts.iter().flat_map(move |(p, base)| {
                p.local(rel).into_iter().flat_map(move |local| {
                    p.version.readers(local).filter(|(r, _)| p.kept(r.id())).map(move |(r, a)| (r.in_union(RuleId(base + r.id().0), &p.map), AtomRef::mapped(r.image(), a.node(), Some(&p.map))))
                })
            })),
        }
    }

    // -- parts --

    /// The declaration of the relation named `a`.
    pub fn decl(&self, a: AtomId) -> Option<DeclRef<'_>> {
        for im in self.down() {
            if let Some(k) = im.decl(a) {
                return Some(DeclRef { im, k });
            }
            if im.decl_gone(a) {
                return None;
            }
        }
        None
    }
    pub fn decl_of(&self, name: &str) -> Option<DeclRef<'_>> {
        self.decl(self.find(name)?)
    }
    /// Every declaration, by atom.
    pub fn decls(&self) -> Vec<DeclRef<'_>> {
        // One image (a base): its declarations as it holds them, by atom.
        let mut down = self.down();
        if let (Some(im), None) = (down.next(), down.next()) {
            return (0..im.decl_count()).map(|k| DeclRef { im, k }).collect();
        }
        let mut out: BTreeMap<u32, DeclRef<'_>> = BTreeMap::new();
        let mut hidden: HashSet<u32> = HashSet::new();
        for im in self.down() {
            for k in 0..im.decl_count() {
                let a = im.decl_name(k).0;
                if !hidden.contains(&a) {
                    out.entry(a).or_insert(DeclRef { im, k });
                }
            }
            for k in 0..im.decl_count() {
                hidden.insert(im.decl_name(k).0);
            }
            hidden.extend(im.u32s(super::R::DeclGone).iter().copied());
        }
        out.into_values().collect()
    }
    /// The facts of relation `a` (not the `.about` rows).
    pub fn facts(&self, a: AtomId) -> Option<FactsRef<'_>> {
        for im in self.down() {
            if let Some(k) = im.fact(a, false) {
                return Some(FactsRef { im, k });
            }
            if im.fact_gone(a, false) {
                return None;
            }
        }
        None
    }
    /// Every fact relation (not the `.about` rows), by atom.
    pub fn all_facts(&self) -> Vec<FactsRef<'_>> {
        let mut out: BTreeMap<u32, FactsRef<'_>> = BTreeMap::new();
        let mut hidden: HashSet<u32> = HashSet::new();
        for im in self.down() {
            for k in 0..im.fact_count() {
                let (a, about) = im.fact_key(k);
                if !about && !hidden.contains(&a.0) {
                    out.entry(a.0).or_insert(FactsRef { im, k });
                }
            }
            // An image's `.about` rows hide no fact relation of the same name (a program may hold facts named
            // `tape_column`, beside its about rows of that name).
            for k in 0..im.fact_count() {
                let (a, about) = im.fact_key(k);
                if !about {
                    hidden.insert(a.0);
                }
            }
            hidden.extend(im.u32s(super::R::FactGone).iter().copied());
        }
        out.into_values().collect()
    }
    /// The `.about` rows: the program's other fields, as facts; all of them the image's that owns them.
    pub fn about_facts(&self) -> Vec<FactsRef<'_>> {
        let im = self.down().find(|im| im.owns() & 4 != 0).expect("a base owns its `.about` rows");
        (0..im.fact_count()).filter(|&k| im.fact_key(k).1).map(|k| FactsRef { im, k }).collect()
    }
    fn owner(&self, bit: u64) -> &Image {
        self.down().find(|im| im.owns() & bit != 0).expect("a base owns its inputs and outputs")
    }
    pub fn inputs(&self) -> impl ExactSizeIterator<Item = AtomId> + '_ {
        self.owner(1).inputs().iter().map(|&a| AtomId(a))
    }
    pub fn outputs(&self) -> impl ExactSizeIterator<Item = AtomId> + '_ {
        self.owner(2).outputs().iter().map(|&a| AtomId(a))
    }
    pub fn inputs_hash(&self) -> u64 {
        self.owner(1).inputs_hash()
    }
    pub fn outputs_hash(&self) -> u64 {
        self.owner(2).outputs_hash()
    }

    /// A new base of this version's program, keeping its atom and relation ids (rule ids are renumbered from 0).
    pub fn fold(&self) -> Result<Arc<Version>, String> {
        super::Builder::folding(self).finish().map(|(v, _)| v)
    }
}

/// Whether `a` and `b` are one program, as a debug check compares a version with the tree's image: the same size, the
/// same digest apart from the request record's `asked` rows, and the record the same by rule. The digest is a sum,
/// blind to the rules' order, but the record states each request rule's readers by its place among its relation's
/// rules (decision 0331). So a version whose passes put a rule elsewhere than the tree's (a rule pass run as an edit
/// writes its rules after the rest) holds the same record in other rows, and one whose readers sit on the wrong rules
/// can hold the same rows, and the same digest.
pub fn same_program(a: &Version, b: &Version) -> bool {
    if a.size() != b.size() {
        return false;
    }
    let asked_hash = |v: &Version| v.about_facts().into_iter().filter(|f| v.text(f.name()) == "asked").fold(0u64, |h, f| h.wrapping_add(f.hash()));
    // Each request relation's rules by content, each with its readers, in order.
    let by_rule = |v: &Version| -> BTreeMap<String, Vec<(u64, Vec<String>)>> {
        v.asked()
            .into_iter()
            .map(|(req, by)| {
                let hashes: Vector<u64> = v.rel(&req).into_iter().flat_map(|rel| v.heads(rel)).map(|r| r.hash()).collect();
                let mut rules: Vec<(u64, Vec<String>)> = by.into_iter().enumerate().map(|(k, readers)| (hashes.get(k).copied().unwrap_or(0), readers.into_iter().collect())).collect();
                rules.sort();
                (req, rules)
            })
            .collect()
    };
    a.digest().wrapping_sub(asked_hash(a)) == b.digest().wrapping_sub(asked_hash(b)) && by_rule(a) == by_rule(b)
}

/// What two versions differ in, by text: the rules, declarations, facts and about rows only one has (a debug check's
/// message).
pub fn differences(a: &Version, b: &Version) -> String {
    // Each text with how often it is held: a part held twice digests twice.
    let texts = |v: &Version| -> std::collections::BTreeMap<String, usize> {
        let mut out = std::collections::BTreeMap::<String, usize>::new();
        let mut add = |t: String| *out.entry(t).or_default() += 1;
        for r in v.rules() {
            add(format!("rule {}", v.show_rule(r)));
        }
        for d in v.decls() {
            add(format!("decl {}({})", v.text(d.name()), d.cols().map(|(n, t)| format!("{}: {}", v.text(n), v.text(t))).collect::<Vec<_>>().join(", ")));
        }
        let cell = |c: Cell| match c {
            Cell::Int(i) => i.to_string(),
            Cell::Str(x) => format!("{:?}", v.text(x)),
            Cell::Branded(b) => b.to_string(),
        };
        for f in v.all_facts().into_iter().chain(v.about_facts()) {
            // Named, rows or none: an empty relation is one too.
            add(format!("{} {} ({} rows)", if f.about() { "about" } else { "fact" }, v.text(f.name()), f.rows().count()));
            for (k, row) in f.rows().enumerate() {
                add(format!("{} {} #{k} ({})", if f.about() { "about" } else { "fact" }, v.text(f.name()), row.map(cell).collect::<Vec<_>>().join(", ")));
            }
        }
        add(format!("inputs {:?}", v.inputs().map(|a| v.text(a)).collect::<Vec<_>>()));
        add(format!("outputs {:?}", v.outputs().map(|a| v.text(a)).collect::<Vec<_>>()));
        out
    };
    let (ta, tb) = (texts(a), texts(b));
    let only = |x: &std::collections::BTreeMap<String, usize>, y: &std::collections::BTreeMap<String, usize>| {
        x.iter()
            .filter(|(t, n)| y.get(*t).is_none_or(|m| m < *n))
            .take(40)
            .map(|(t, n)| if y.contains_key(t) { format!("{t} (×{n}, against ×{})", y[t]) } else { t.clone() })
            .collect::<Vec<_>>()
            .join("\n    ")
    };
    // The same texts may lie in another order: the first rule out of place.
    let order = |v: &Version| v.rules().map(|r| v.show_rule(r)).collect::<Vec<_>>();
    let (oa, ob) = (order(a), order(b));
    let moved = oa.iter().zip(&ob).position(|(x, y)| x != y).map_or(String::new(), |k| format!("\n  rule #{k} first differs:\n    {}\n    {}", oa[k], ob[k]));
    // The request record by rule (`same_program`): the same rows may state readers of other rules.
    let record = |v: &Version| -> std::collections::BTreeMap<String, Vec<(String, Vec<String>)>> {
        v.asked()
            .into_iter()
            .map(|(req, by)| {
                let rules: Vec<String> = v.rel(&req).into_iter().flat_map(|rel| v.heads(rel)).map(|r| v.show_rule(r)).collect();
                let mut pairs: Vec<(String, Vec<String>)> = by.into_iter().enumerate().map(|(k, readers)| (rules.get(k).cloned().unwrap_or_default(), readers.into_iter().collect())).collect();
                pairs.sort();
                (req, pairs)
            })
            .collect()
    };
    let (ra, rb) = (record(a), record(b));
    let readers = ra
        .iter()
        .filter(|(req, by)| rb.get(*req) != Some(by))
        .take(4)
        .map(|(req, by)| format!("\n  {req}'s readers by rule:\n    {by:?}\n    {:?}", rb.get(req)))
        .collect::<String>();
    format!("\n  only the first:\n    {}\n  only the second:\n    {}{moved}{readers}", only(&ta, &tb), only(&tb, &ta))
}
