//! The summary's names as the extractor builds them (design "Reference Graph in One Sweep", R1): each a parent and a
//! last segment, made once; no text is formed until the summary is written (`Extractor::finish`). A name's parent is
//! its text before its last dot, as `SummaryNames::link_parents` would find it, so a segment holds no dot.

use rustc_hash::FxHashMap;
use std::hash::BuildHasher;

/// The parent of a name with no dot.
pub(super) const ROOT: u32 = u32::MAX;
const NONE: u32 = u32::MAX;

#[derive(Default)]
pub(super) struct NameTree<'t> {
    parent: Vec<u32>,
    /// Each name's last segment: its span in `segments`.
    segment: Vec<(u32, u32)>,
    /// Each name's text's length.
    length: Vec<u32>,
    segments: String,
    /// The hash of (parent, segment) to the last name made with it; `next` chains the earlier ones.
    heads: FxHashMap<u64, u32>,
    next: Vec<u32>,
    /// `concat`'s answers.
    joined: FxHashMap<(u32, u32), u32>,
    /// `import_path`'s answers, by the table's texts.
    imports: FxHashMap<&'t str, u32>,
    scratch: String,
    /// Names' texts as `render` made them: each name's span in `texts` (`NONE`: not yet), its parent's text copied
    /// and its segment appended.
    texts: String,
    spans: Vec<(u32, u32)>,
}

impl<'t> NameTree<'t> {
    /// A tree sized for about `names` names.
    pub(super) fn with_capacity(names: usize) -> Self {
        let names = names.max(16);
        let mut heads = FxHashMap::default();
        heads.reserve(names);
        Self {
            parent: Vec::with_capacity(names),
            segment: Vec::with_capacity(names),
            length: Vec::with_capacity(names),
            segments: String::with_capacity(names * 8),
            heads,
            next: Vec::with_capacity(names),
            texts: String::with_capacity(names * 24),
            spans: Vec::with_capacity(names),
            ..Self::default()
        }
    }

    fn key(parent: u32, segment: &str) -> u64 {
        foldhash::fast::FixedState::with_seed(5).hash_one((parent, segment))
    }

    fn find_child(&self, parent: u32, segment: &str, key: u64) -> Option<u32> {
        let mut at = self.heads.get(&key).copied().unwrap_or(NONE);
        while at != NONE {
            if self.parent[at as usize] == parent && self.segment(at) == segment {
                return Some(at);
            }
            at = self.next[at as usize];
        }
        None
    }

    /// `parent`'s child `segment` (under `ROOT`: the name `segment`).
    pub(super) fn child(&mut self, parent: u32, segment: &str) -> u32 {
        debug_assert!(!segment.contains('.'));
        let key = Self::key(parent, segment);
        if let Some(id) = self.find_child(parent, segment, key) {
            return id;
        }
        let id = self.parent.len() as u32;
        let start = self.segments.len() as u32;
        self.segments.push_str(segment);
        self.parent.push(parent);
        self.segment.push((start, self.segments.len() as u32));
        let above = if parent == ROOT { 0 } else { self.length[parent as usize] + 1 };
        self.length.push(above + segment.len() as u32);
        self.next.push(self.heads.insert(key, id).unwrap_or(NONE));
        id
    }

    pub(super) fn segment(&self, id: u32) -> &str {
        let (start, end) = self.segment[id as usize];
        &self.segments[start as usize..end as usize]
    }

    pub(super) fn parent(&self, id: u32) -> u32 {
        self.parent[id as usize]
    }

    /// The name `text` under `parent`: a segment at each dot.
    pub(super) fn path(&mut self, parent: u32, text: &str) -> u32 {
        text.split('.').fold(parent, |at, segment| self.child(at, segment))
    }

    /// `path(ROOT, text)` for a binding's import path, found again by its text.
    pub(super) fn import_path(&mut self, text: &'t str) -> u32 {
        if let Some(&id) = self.imports.get(text) {
            return id;
        }
        let id = self.path(ROOT, text);
        self.imports.insert(text, id);
        id
    }

    /// `base` followed by the names `tail` (attribute names: no dot).
    pub(super) fn tail(&mut self, base: u32, tail: &[String]) -> u32 {
        tail.iter().fold(base, |at, segment| self.child(at, segment))
    }

    /// `id`'s text followed by `suffix` (no dot): its last segment grown.
    pub(super) fn suffix(&mut self, id: u32, suffix: &str) -> u32 {
        let mut scratch = std::mem::take(&mut self.scratch);
        scratch.clear();
        scratch.push_str(self.segment(id));
        scratch.push_str(suffix);
        let out = self.child(self.parent(id), &scratch);
        self.scratch = scratch;
        out
    }

    /// `a`'s text followed by `b`'s: `b`'s first segment continues `a`'s last (`x=>` and `pkg.f`: `x=>pkg.f`).
    pub(super) fn concat(&mut self, a: u32, b: u32) -> u32 {
        if let Some(&id) = self.joined.get(&(a, b)) {
            return id;
        }
        let mut chain = Vec::new();
        let mut at = b;
        while at != ROOT {
            chain.push(at);
            at = self.parent(at);
        }
        let first = chain.pop().expect("a name");
        let segment = self.segment(first).to_owned();
        let mut out = self.suffix(a, &segment);
        while let Some(next) = chain.pop() {
            let segment = self.segment(next).to_owned();
            out = self.child(out, &segment);
        }
        self.joined.insert((a, b), out);
        out
    }

    /// The name `text` is, if it was made.
    pub(super) fn find(&self, text: &str) -> Option<u32> {
        let mut at = ROOT;
        for segment in text.split('.') {
            at = self.find_child(at, segment, Self::key(at, segment))?;
        }
        Some(at)
    }

    /// Room for rendering `ids` and their parents (at most their texts' lengths twice over).
    pub(super) fn reserve(&mut self, ids: impl Iterator<Item = u32>, parents: bool) {
        let total: usize = ids.map(|id| self.length[id as usize] as usize).sum();
        self.texts.reserve(if parents { total * 2 } else { total });
    }

    /// Makes `id`'s text (and its parents'), once; `rendered` reads it.
    pub(super) fn render(&mut self, id: u32) {
        if self.spans.len() < self.parent.len() {
            self.spans.resize(self.parent.len(), (NONE, NONE));
        }
        if self.spans[id as usize].0 != NONE {
            return;
        }
        // The names from `id` up to its first rendered ancestor (or a name with no dot), rendered from the top.
        let mut chain = Vec::new();
        let mut at = id;
        while at != ROOT && self.spans[at as usize].0 == NONE {
            chain.push(at);
            at = self.parent(at);
        }
        while let Some(at) = chain.pop() {
            let start = self.texts.len();
            let parent = self.parent(at);
            if parent != ROOT {
                let (from, to) = self.spans[parent as usize];
                self.texts.extend_from_within(from as usize..to as usize);
                self.texts.push('.');
            }
            let (from, to) = self.segment[at as usize];
            self.texts.push_str(&self.segments[from as usize..to as usize]);
            self.spans[at as usize] = (start as u32, self.texts.len() as u32);
        }
    }

    /// `id`'s text; `render(id)` made it.
    pub(super) fn rendered(&self, id: u32) -> &str {
        let (from, to) = self.spans[id as usize];
        &self.texts[from as usize..to as usize]
    }

    pub(super) fn text(&mut self, id: u32) -> String {
        self.render(id);
        self.rendered(id).to_owned()
    }
}
