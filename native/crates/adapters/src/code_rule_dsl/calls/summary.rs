//! One Python file's call summary: its definitions, what each calls by qualified name, the
//! module- and class-level names it binds, and its classes' bases. Rule-independent and
//! file-local: callees are names, not definitions, so a summary changes only when its own file
//! does.
//!
//! A callee is named where its binding is statically decided, else it is open (unknown), never
//! absent. `f()`, `mod.f()`, `a.b.C.m()` are named through the file's scope table, a name bound to
//! another (`run = helper`) through that name; a method's `self.m()`, `cls.m()` and `cls()` are
//! late bound (`pkg.C.m^`: the class's method and every override a workspace subclass declares).
//! A builtin, and a literal's method, name nothing and give no edge. Open: an unbound name (a star
//! import may bind it), a parameter, a value no name denotes (`obj.m()` of a local or a call's
//! result, `f()()`, `a[0]()`, a lambda, `super().m()`), a name bound on several paths unless all
//! are definitions, and a definition read before a later binding replaces it.
//!
//! A definition a decorator may replace is `DECORATED` (its call runs what the decorator
//! returned: open, though that usually calls it); one a later unconditional binding of its scope
//! replaces is `SHADOWED` (the name, read once the scope ran, is no longer it).

use crate::code_rule_dsl::language::Family;
use crate::code_rule_dsl::module_path::ModulePath;
use crate::code_rule_dsl::scope::{Binding, Form, Import, ScopeKind, ScopeTable};
use crate::code_rule_dsl::tree::Tree;
use ast_grep_core::{Doc, Node};
use foldhash::{HashMap, HashMapExt};

/// Bumped whenever extraction changes what a summary holds for the same file.
pub const EXTRACTOR_VERSION: u32 = 18;

pub const ASYNC: u8 = 1;
pub const CLASS: u8 = 2;
/// The definition's body calls something unknown.
pub const OPEN: u8 = 4;
/// Python: a decorator that is not known to return the definition itself binds its name.
pub const DECORATED: u8 = 32;
/// Python: a later binding of the name that runs whenever its scope's body runs to its end
/// replaces the definition.
pub const SHADOWED: u8 = 64;

/// Python `supers` kinds, `(class, target, kind)`: a base, in order (`php::PARENT`'s value: the
/// graph indexes subclasses alike); a base or class keyword no static name denotes (`(class,
/// class)`); the metaclass.
pub const BASE: u8 = 0;
pub const UNKNOWN_BASE: u8 = 6;
pub const METACLASS: u8 = 7;

/// Decorators that return the definition they decorate (`functools.wraps(f)` when called).
pub const TRANSPARENT: [&str; 6] = [
    "abc.abstractmethod",
    "typing.final",
    "typing.override",
    "typing.no_type_check",
    "typing_extensions.final",
    "typing_extensions.override",
];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Summary {
    /// The name others import the module by (`pkg.mod`; `pkg` for `pkg/__init__.py`).
    pub module: Option<u32>,
    /// Names used by this summary, each once: the file's own (`SummaryNames`), made into the graph's when it is
    /// linked (`closure::LinkNames`), never interned in a shared table.
    pub names: SummaryNames,
    /// Functions and classes, by node start.
    pub defs: Vec<Def>,
    /// `(definition, callee name)`: what each definition's own body calls. Sorted, distinct.
    pub edges: Vec<(u32, u32)>,
    /// Resolved value references, including callbacks and returned function values.
    pub references: Vec<(u32, u32)>,
    pub reference_targets: Vec<u32>,
    /// Imported declarations, without run-time assignment aliases.
    pub reference_aliases: Vec<(u32, u32)>,
    /// Decorated methods and their syntactic decorator names.
    pub reference_decorators: Vec<(u32, u32)>,
    /// Every callee name any call of the file names, in a definition or not. Sorted, distinct.
    pub targets: Vec<u32>,
    /// Module- and class-level names other code may call through: `(this module's name for it,
    /// the name it denotes)`, from imports and from assignments of a name.
    pub aliases: Vec<(u32, u32)>,
    /// Module- and class-level names bound, on some path that may be the last, to a value no name
    /// denotes (a call's result, a lambda, a loop target): a call through one is unknown. Sorted,
    /// distinct.
    pub opaque: Vec<u32>,
    /// Modules `from m import *` reads at module level.
    pub stars: Vec<u32>,
    /// PHP: what each class-like extends, implements and uses, and its trait adaptations:
    /// `(class or class.method, target, kind)` (`php::PARENT` and the other kinds), in
    /// declaration order. Python: each class's bases and metaclass (`BASE` and the other kinds).
    pub supers: Vec<(u32, u32, u8)>,
    /// The file has syntax errors, or its scope table could not be built: what its definitions
    /// call is not all known.
    pub open: bool,
    /// A call of the file names something unknown: its `calls` verdict is unknown there.
    pub open_sites: bool,
    /// The source's length, which a code rule's `maxSourceBytes` reads.
    pub bytes: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Def {
    /// The qualified name (`pkg.mod.Class.method`, `pkg.mod.f.<locals>.g`).
    pub name: u32,
    /// The `function_definition` or `class_definition` node's start.
    pub start: u32,
    /// And its end.
    pub end: u32,
    pub flags: u8,
}

impl Def {
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn is_async(&self) -> bool {
        self.flags & ASYNC != 0
    }
}

/// What a call's callee denotes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Callee {
    Name(String),
    /// Unknown: the name is unbound, or a relative import outside a package.
    Open,
}

impl Summary {
    pub fn as_references(&self, links: super::contracts::Key) -> Self {
        let mut summary = self.clone();
        summary.edges = self.references.clone();
        summary.targets = self.reference_targets.clone();
        summary.aliases.clear();
        summary.supers.clear();
        summary.stars.clear();
        let latest = self
            .defs
            .iter()
            .enumerate()
            .map(|(index, def)| (def.name, index))
            .collect::<HashMap<_, _>>();
        let class_starts = self
            .defs
            .iter()
            .filter(|def| def.flags & CLASS != 0)
            .map(|def| (self.name(def.name), def.start))
            .collect::<HashMap<_, _>>();
        let mut names = self
            .names
            .iter()
            .enumerate()
            .map(|(index, name)| (name.to_owned(), index as u32))
            .collect::<HashMap<_, _>>();
        let mut intern = |text: &str| {
            if let Some(id) = names.get(text) {
                return *id;
            }
            let id = summary.names.push(text);
            names.insert(text.to_owned(), id);
            id
        };
        for &(alias, target) in &self.reference_aliases {
            let name = self.name(alias);
            if let Some((class, rest)) = name.split_once(".<field-declaration>.") {
                if let Some((start, field)) = rest.split_once(':')
                    && start.parse::<u32>().ok().as_ref() == class_starts.get(class)
                {
                    summary
                        .aliases
                        .push((intern(&format!("{class}.{field}")), target));
                }
            } else if let Some((class, rest)) = name.split_once(".<base-slot>.") {
                if let Some((start, _)) = rest.split_once(':')
                    && start.parse::<u32>().ok().as_ref() == class_starts.get(class)
                {
                    summary.supers.push((intern(class), target, BASE));
                }
            } else {
                summary.aliases.push((alias, target));
            }
        }
        let contracts = super::contracts::get(links);
        for group in self
            .reference_decorators
            .chunk_by(|left, right| left.0 == right.0)
        {
            let owner = group[0].0;
            let def = &self.defs[owner as usize];
            let decorators = group
                .iter()
                .map(|(_, name)| self.name(*name))
                .collect::<Vec<_>>();
            if let Some(target) = contracts.sibling(self.name(def.name), &decorators) {
                let id = intern(&target);
                summary.edges.push((owner, id));
                summary.targets.push(id);
            }
        }
        summary.edges.sort_unstable();
        summary.edges.dedup();
        summary.targets.sort_unstable();
        summary.targets.dedup();
        summary.open_sites = false;
        for (index, def) in summary.defs.iter_mut().enumerate() {
            def.flags &= !OPEN;
            if latest.get(&def.name) == Some(&index) {
                def.flags &= !SHADOWED;
            }
        }
        if !summary.names.linked() {
            summary.names.link_parents();
        }
        summary
    }
    pub fn name(&self, id: u32) -> &str {
        self.names.text(id)
    }

    /// Name `id` with its family: what a graph is asked by (`closure::AsLink`).
    pub fn interned(&self, id: u32) -> NameOf<'_> {
        NameOf {
            family: self.names.family,
            text: self.names.text(id),
        }
    }

    /// The functions (not classes) whose node holds `at`, innermost first.
    pub fn functions_around(&self, at: u32) -> impl Iterator<Item = &Def> {
        let before = self.defs.partition_point(|def| def.start <= at);
        self.defs[..before]
            .iter()
            .rev()
            .filter(move |def| at < def.end && def.flags & CLASS == 0)
    }

    /// The definition whose node starts at `start`.
    pub fn def_at(&self, start: u32) -> Option<&Def> {
        let index = self.defs.partition_point(|def| def.start < start);
        self.defs.get(index).filter(|def| def.start == start)
    }

    /// A stable serialization for the content store.
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(
            62 + self.names.iter().map(|name| name.len() + 4).sum::<usize>()
                + 13 * self.defs.len()
                + 8 * (self.edges.len()
                    + self.references.len()
                    + self.aliases.len()
                    + self.reference_aliases.len()
                    + self.reference_decorators.len())
                + 4 * (self.targets.len()
                    + self.reference_targets.len()
                    + self.opaque.len()
                    + self.stars.len())
                + 9 * self.supers.len(),
        );
        let put = |out: &mut Vec<u8>, value: u32| out.extend_from_slice(&value.to_le_bytes());
        put(&mut out, EXTRACTOR_VERSION);
        out.push(u8::from(self.open));
        put(&mut out, self.module.unwrap_or(u32::MAX));
        out.push(u8::from(self.open_sites));
        put(&mut out, self.bytes);
        put(&mut out, self.names.len() as u32);
        for name in self.names.iter() {
            put(&mut out, name.len() as u32);
            out.extend_from_slice(name.as_bytes());
        }
        put(&mut out, self.defs.len() as u32);
        for def in &self.defs {
            put(&mut out, def.name);
            put(&mut out, def.start);
            put(&mut out, def.end);
            out.push(def.flags);
        }
        for pairs in [
            &self.edges,
            &self.references,
            &self.aliases,
            &self.reference_aliases,
            &self.reference_decorators,
        ] {
            put(&mut out, pairs.len() as u32);
            for (a, b) in pairs {
                put(&mut out, *a);
                put(&mut out, *b);
            }
        }
        for ids in [
            &self.targets,
            &self.reference_targets,
            &self.opaque,
            &self.stars,
        ] {
            put(&mut out, ids.len() as u32);
            for id in ids {
                put(&mut out, *id);
            }
        }
        put(&mut out, self.supers.len() as u32);
        for (key, target, kind) in &self.supers {
            put(&mut out, *key);
            put(&mut out, *target);
            out.push(*kind);
        }
        out
    }

    /// The inverse of `encode`; `None` for another extractor version or corrupt bytes.
    pub fn decode(bytes: &[u8], family: Family) -> Option<Self> {
        let mut reader = Reader { bytes, at: 0 };
        if reader.u32()? != EXTRACTOR_VERSION {
            return None;
        }
        let open = reader.u8()? != 0;
        let module = Some(reader.u32()?).filter(|id| *id != u32::MAX);
        let open_sites = reader.u8()? != 0;
        let source_bytes = reader.u32()?;
        let texts = (0..reader.count(4)?)
            .map(|_| {
                let len = reader.u32()? as usize;
                std::str::from_utf8(reader.take(len)?).ok()
            })
            .collect::<Option<Vec<_>>>()?;
        let names = SummaryNames::from_texts(family, texts);
        let known = |id: u32| (id as usize) < names.len();
        if module.is_some_and(|id| !known(id)) {
            return None;
        }
        let defs = (0..reader.count(13)?)
            .map(|_| {
                let def = Def {
                    name: reader.u32()?,
                    start: reader.u32()?,
                    end: reader.u32()?,
                    flags: reader.u8()?,
                };
                (known(def.name) && def.start <= def.end).then_some(def)
            })
            .collect::<Option<Vec<_>>>()?;
        let mut pairs = |first: &dyn Fn(u32) -> bool| {
            (0..reader.count(8)?)
                .map(|_| {
                    let pair = (reader.u32()?, reader.u32()?);
                    (first(pair.0) && known(pair.1)).then_some(pair)
                })
                .collect::<Option<Vec<_>>>()
        };
        let edges = pairs(&|def| (def as usize) < defs.len())?;
        let references = pairs(&|def| (def as usize) < defs.len())?;
        let aliases = pairs(&known)?;
        let reference_aliases = pairs(&known)?;
        let reference_decorators = pairs(&|def| (def as usize) < defs.len())?;
        let mut ids = || {
            (0..reader.count(4)?)
                .map(|_| reader.u32().filter(|id| known(*id)))
                .collect::<Option<Vec<_>>>()
        };
        let targets = ids()?;
        let reference_targets = ids()?;
        let opaque = ids()?;
        let stars = ids()?;
        let supers = (0..reader.count(9)?)
            .map(|_| {
                let entry = (reader.u32()?, reader.u32()?, reader.u8()?);
                (known(entry.0) && known(entry.1)).then_some(entry)
            })
            .collect::<Option<Vec<_>>>()?;
        (reader.at == bytes.len()).then_some(Self {
            module,
            names,
            defs,
            edges,
            references,
            reference_targets,
            reference_aliases,
            reference_decorators,
            targets,
            aliases,
            opaque,
            stars,
            supers,
            open,
            open_sites,
            bytes: source_bytes,
        })
    }
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, len: usize) -> Option<&'a [u8]> {
        let slice = self.bytes.get(self.at..self.at.checked_add(len)?)?;
        self.at += len;
        Some(slice)
    }
    fn u8(&mut self) -> Option<u8> {
        self.take(1).map(|bytes| bytes[0])
    }
    fn u32(&mut self) -> Option<u32> {
        self.take(4)
            .map(|bytes| u32::from_le_bytes(bytes.try_into().expect("four bytes")))
    }
    /// A count of items of at least `size` bytes each, bounded by the bytes left so a corrupt
    /// count cannot allocate.
    fn count(&mut self, size: usize) -> Option<usize> {
        let count = self.u32()? as usize;
        (count.checked_mul(size)? <= self.bytes.len() - self.at).then_some(count)
    }
}

// Python's extraction of a file's summary (`python`, the Python crate's).
// cratify: `python` is rerail-lang-python's (it mounts it)

/// A summary's names: each text once in one arena, numbered in order, of one family, each with its parent (the name
/// of its text up to its last dot: one of these, a prefix no other name gave added as a name). File-local: nothing is
/// interned when a summary is made or read back; a graph makes each name its own by one probe, (its parent's id, its
/// last segment), parents first (`closure::ids_of`; interning every name's text segment by segment was 1,990 samples
/// on idc_db28n).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SummaryNames {
    pub family: Family,
    bytes: String,
    ends: Vec<u32>,
    /// How many names the summary gave: those after are prefixes `link_parents` added (not encoded, not listed).
    given: u32,
    /// Each name's parent (`NO_PARENT`: none); made by `link_parents`, empty before.
    parents: Vec<u32>,
}

/// A name with no dot.
pub const NO_PARENT: u32 = u32::MAX;

impl Default for SummaryNames {
    fn default() -> Self {
        Self::new(Family::Python)
    }
}

impl SummaryNames {
    pub fn new(family: Family) -> Self {
        Self {
            family,
            bytes: String::new(),
            ends: Vec::new(),
            given: 0,
            parents: Vec::new(),
        }
    }

    /// Names whose parents their maker knew (Python's extractor builds names by parent and segment): `ends` the
    /// texts' ends in `bytes`, the first `given` the summary's names, the rest the prefixes no name gave, each name's
    /// parent in `parents`. What `from_texts` makes of the given texts, the parents not found again.
    pub fn from_parts(
        family: Family,
        bytes: String,
        ends: Vec<u32>,
        given: u32,
        parents: Vec<u32>,
    ) -> Self {
        debug_assert_eq!(ends.len(), parents.len());
        Self {
            family,
            bytes,
            ends,
            given,
            parents,
        }
    }

    /// `texts` (distinct), each with its parent.
    pub fn from_texts<'t>(family: Family, texts: impl IntoIterator<Item = &'t str>) -> Self {
        let mut names = Self::new(family);
        for text in texts {
            names.bytes.push_str(text);
            names.ends.push(names.bytes.len() as u32);
        }
        names.given = names.ends.len() as u32;
        names.link_parents();
        names
    }

    /// Adds `text` (not already here: the caller keeps them distinct) and returns its number; its parents are found
    /// again (`link_parents`).
    pub fn push(&mut self, text: &str) -> u32 {
        // The added prefixes go: the given names stay numbered from 0, and this one after them.
        let given = self.given as usize;
        self.bytes.truncate(if given == 0 {
            0
        } else {
            self.ends[given - 1] as usize
        });
        self.ends.truncate(given);
        self.bytes.push_str(text);
        self.ends.push(self.bytes.len() as u32);
        self.given += 1;
        self.parents.clear();
        self.given - 1
    }

    /// Finds each name's parent by its text's hash in a map of this file's names, adding a prefix no name gave.
    pub fn link_parents(&mut self) {
        use std::hash::BuildHasher;
        let state = foldhash::fast::FixedState::with_seed(3);
        let mut heads = HashMap::<u64, u32>::with_capacity(self.ends.len() * 2);
        // Each name's next of the same hash.
        let mut chain = Vec::with_capacity(self.ends.len() * 2);
        for id in 0..self.ends.len() as u32 {
            chain.push(
                heads
                    .insert(state.hash_one(self.text(id)), id)
                    .unwrap_or(NO_PARENT),
            );
        }
        self.parents.clear();
        let mut id = 0;
        while (id as usize) < self.ends.len() {
            let text = self.text(id);
            let parent = match text.rfind('.') {
                None => NO_PARENT,
                Some(dot) => {
                    let prefix = &text[..dot];
                    let hash = state.hash_one(prefix);
                    let mut at = heads.get(&hash).copied().unwrap_or(NO_PARENT);
                    while at != NO_PARENT && self.text(at) != prefix {
                        at = chain[at as usize];
                    }
                    if at == NO_PARENT {
                        let prefix = prefix.to_owned();
                        self.bytes.push_str(&prefix);
                        self.ends.push(self.bytes.len() as u32);
                        at = self.ends.len() as u32 - 1;
                        chain.push(heads.insert(hash, at).unwrap_or(NO_PARENT));
                    }
                    at
                }
            };
            self.parents.push(parent);
            id += 1;
        }
    }

    /// Name `id`'s parent (`NO_PARENT`: none); `link_parents` first.
    #[inline]
    pub fn parent(&self, id: u32) -> u32 {
        self.parents[id as usize]
    }

    /// Name `id`'s last segment.
    #[inline]
    pub fn segment(&self, id: u32) -> &str {
        let text = self.text(id);
        text.rfind('.').map_or(text, |dot| &text[dot + 1..])
    }

    /// Whether each name's parent is known (`link_parents` since the last `push`).
    pub fn linked(&self) -> bool {
        self.parents.len() == self.ends.len()
    }

    #[inline]
    pub fn text(&self, id: u32) -> &str {
        let end = self.ends[id as usize] as usize;
        let start = if id == 0 {
            0
        } else {
            self.ends[id as usize - 1] as usize
        };
        &self.bytes[start..end]
    }

    /// How many names the summary gave.
    pub fn len(&self) -> usize {
        self.given as usize
    }

    /// How many names with the prefixes `link_parents` added: the ids a parent may be.
    pub fn all(&self) -> usize {
        self.ends.len()
    }

    pub fn is_empty(&self) -> bool {
        self.given == 0
    }

    /// The names the summary gave, in order.
    pub fn iter(&self) -> impl Iterator<Item = &str> + '_ {
        (0..self.given).map(|id| self.text(id))
    }
}

/// A summary's name with its family (`Summary::interned`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NameOf<'s> {
    pub family: Family,
    pub text: &'s str,
}

impl NameOf<'_> {
    pub fn text(&self) -> &str {
        self.text
    }

    pub fn family(&self) -> Family {
        self.family
    }
}

impl super::closure::AsLink for NameOf<'_> {
    fn link_id(&self, names: &super::link_names::LinkNames) -> super::link_names::LinkId {
        names.intern(self.family, self.text)
    }
}
