//! A program's cones (decision 0765): for a set of exits E, `cone(E)` is every derived relation that reaches E and
//! reaches nothing that leaves the program but through E. Nothing outside it reads a relation of it but its exits,
//! so a cone can be run as one unit (an executor, decision 0765 §4) whose internal relations are never made: no rows,
//! no symbols interned, no store entries. It is convex by construction: no path leaves it and comes back.
//!
//! The analysis is the program's, shared: the read graph of its strata (`analyses::strata`, natives included), what
//! leaves the program (its outputs, and what the caller names), and three ways of proposing exit sets, each checked
//! by the same `cone_of`:
//!
//! - **Subtrees**: the post-dominator tree of the read graph (rooted at what leaves the program): each relation's
//!   subtree is the cone of that one exit.
//! - **Groups**: under one post-dominator, its children whose subtrees read each other, together: a cone of several
//!   exits, all read by that post-dominator (the reference graph's `reference_edge` and `reference_open`).
//! - **Modules**: each library file (decision 0639), by the relations it declares (`module_of`, the caller's: a
//!   combined program is folded into one image, so its rules no longer tell their module): its relations that other
//!   modules' rules read, or that leave the program, as exits. A cone whose exits are read
//!   by several relations (`scopes.rerail`'s `look`, `asg`, `binding`, read across the reference graph's per-file
//!   part) is found here, where no post-dominator holds it.
//!
//! Cones are listed with the smallest cone holding each (`parent`), and the calls between them: a cone reads another's
//! exits (`Call`), the interface an executor of the one reads of the other's (decision 0765 §3).
use super::about::About;
use super::analyses::strata;
use super::version::Version;
use super::RelId;
use std::collections::{BTreeMap, BTreeSet};

/// How a cone was proposed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Found {
    /// A relation's subtree of the post-dominator tree.
    Subtree,
    /// Children of one post-dominator whose subtrees read each other.
    Group,
    /// A module's relations read outside it.
    Module,
    /// Exits a caller named (`Graph::cone_of`).
    Named,
}

/// One cone of the program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cone {
    /// Its relations, exits included, sorted by id.
    pub relations: Vec<RelId>,
    /// Those read outside it, or leaving the program, sorted.
    pub exits: Vec<RelId>,
    /// The derived relations outside it that it reads, sorted.
    pub inputs: Vec<RelId>,
    /// The relations of no rule (inputs, facts) it reads, sorted.
    pub bases: Vec<RelId>,
    pub found: Found,
    /// The smallest other cone that holds every relation of this one.
    pub parent: Option<usize>,
    /// Its rules' digest (`Graph::key`).
    pub key: [u8; 32],
}

/// Cone `caller` reads exits of cone `callee` (`through`), which it does not hold: the largest such cone, for each
/// relation it reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    pub caller: usize,
    pub callee: usize,
    pub through: Vec<RelId>,
}

#[derive(Clone, Debug, Default)]
pub struct Cones {
    pub cones: Vec<Cone>,
    pub calls: Vec<Call>,
}

/// The read graph by component: each derived relation's component, the components dependencies first, what reads
/// each, and what leaves the program.
pub struct Graph {
    /// Each relation's component, `NONE` for a relation of no rule.
    comp: Vec<usize>,
    comps: Vec<Vec<RelId>>,
    /// Each component's readers (components), distinct.
    readers: Vec<Vec<usize>>,
    /// The relations each component's rules and natives read, distinct, sorted.
    reads: Vec<Vec<RelId>>,
    /// The component holds a relation that leaves the program.
    leaving: Vec<bool>,
    /// The component reaches something that leaves the program (else nothing needs it).
    live: Vec<bool>,
    /// Each relation's module: the library file that declares it (`of`'s `module_of`).
    module: Vec<Option<usize>>,
    /// Each relation's rules' canonical texts, sorted (`canonical`).
    rule_texts: Vec<Vec<String>>,
    names: Vec<String>,
}

const NONE: usize = usize::MAX;

impl Graph {
    /// `v`'s read graph, the relations `leaves` names leaving the program with its outputs; `module_of` names the module
    /// (a library file's number) that declares a relation, by its name.
    pub fn of(v: &Version, about: &About, leaves: &dyn Fn(RelId) -> bool, module_of: &dyn Fn(&str) -> Option<usize>) -> Result<Graph, crate::code_rule_dsl::logic::front::Error> {
        Self::taking(v, about, leaves, module_of, &|_| false)
    }

    /// `of`, the relations `taken` names read as inputs: exits another cone's executor makes (decision 0765 §3), which
    /// no cone of this graph holds and whose rules it does not follow.
    pub fn taking(v: &Version, about: &About, leaves: &dyn Fn(RelId) -> bool, module_of: &dyn Fn(&str) -> Option<usize>, taken: &dyn Fn(RelId) -> bool) -> Result<Graph, crate::code_rule_dsl::logic::front::Error> {
        let n = v.rel_end() as usize;
        let s = strata(v, about)?;
        let mut comp = vec![NONE; n];
        let comps: Vec<Vec<RelId>> = s.sccs.iter().map(|c| c.iter().copied().filter(|r| !taken(*r)).collect::<Vec<_>>()).filter(|c: &Vec<RelId>| !c.is_empty()).collect();
        for (i, c) in comps.iter().enumerate() {
            for r in c {
                comp[r.index()] = i;
            }
        }
        let m = comps.len();
        let mut reads: Vec<BTreeSet<RelId>> = vec![BTreeSet::new(); m];
        let mut rule_texts: Vec<Vec<String>> = vec![Vec::new(); n];
        for r in v.rules() {
            let h = r.head().rel();
            rule_texts[h.index()].push(canonical(&v.show_rule(r)));
            if comp[h.index()] != NONE {
                reads[comp[h.index()]].extend(r.reads().map(|a| a.rel()));
            }
        }
        for nat in about.natives.iter() {
            if comp[nat.rel.index()] != NONE {
                reads[comp[nat.rel.index()]].extend(nat.reads.iter().copied());
            }
        }
        for t in &mut rule_texts {
            t.sort_unstable();
        }
        let reads: Vec<Vec<RelId>> = reads.into_iter().map(|r| r.into_iter().collect()).collect();
        let mut readers: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); m];
        for (c, rs) in reads.iter().enumerate() {
            for r in rs {
                let d = comp[r.index()];
                if d != NONE && d != c {
                    readers[d].insert(c);
                }
            }
        }
        let outputs: BTreeSet<RelId> = v.outputs().filter_map(|a| v.rel_of(a)).collect();
        let leaving: Vec<bool> = comps.iter().map(|c| c.iter().any(|r| outputs.contains(r) || leaves(*r))).collect();
        let readers: Vec<Vec<usize>> = readers.into_iter().map(|r| r.into_iter().collect()).collect();
        // Readers come after what they read (dependencies first): live from the last.
        let mut live = vec![false; m];
        for c in (0..m).rev() {
            live[c] = leaving[c] || readers[c].iter().any(|&r| live[r]);
        }
        let names: Vec<String> = (0..n as u32).map(|r| v.rel_name(RelId(r)).to_owned()).collect();
        let module = names.iter().map(|n| module_of(n)).collect();
        Ok(Graph { comp, comps, readers, reads, leaving, live, module, rule_texts, names })
    }

    pub fn name(&self, r: RelId) -> &str {
        &self.names[r.index()]
    }

    /// Every relation of the program, by id.
    pub fn relations(&self) -> impl Iterator<Item = RelId> {
        (0..self.names.len() as u32).map(RelId)
    }

    /// `r`'s rules as a cone's key reads them (`canonical`), sorted: none for a relation of no rule.
    pub fn rules(&self, r: RelId) -> &[String] {
        &self.rule_texts[r.index()]
    }

    /// The relation named `name`.
    pub fn rel(&self, name: &str) -> Option<RelId> {
        self.names.iter().position(|n| n == name).map(|i| RelId(i as u32))
    }

    /// Whether `r` is made by rules (a component's), not an input or a fact.
    pub fn derived(&self, r: RelId) -> bool {
        self.comp.get(r.index()).is_some_and(|&c| c != NONE)
    }

    /// `cone(exits)`: every live component that reaches `exits` and reaches nothing leaving the program but through
    /// them; its exits are those of `exits` that something outside it reads, or that leave. `None` where it holds no
    /// relation.
    pub fn cone_of(&self, exits: &[RelId]) -> Option<Cone> {
        let m = self.comps.len();
        let mut is_exit = vec![false; m];
        for r in exits {
            if let Some(&c) = self.comp.get(r.index()).filter(|&&c| c != NONE) {
                is_exit[c] = true;
            }
        }
        // avoid[c]: c reaches what leaves the program without passing an exit; hits[c]: c reaches an exit.
        let (mut avoid, mut hits) = (vec![false; m], vec![false; m]);
        for c in (0..m).rev() {
            if !self.live[c] {
                continue;
            }
            hits[c] = is_exit[c] || self.readers[c].iter().any(|&r| hits[r]);
            avoid[c] = !is_exit[c] && (self.leaving[c] || self.readers[c].iter().any(|&r| avoid[r]));
        }
        let inside: Vec<usize> = (0..m).filter(|&c| self.live[c] && hits[c] && !avoid[c]).collect();
        self.cone_from(&inside, Found::Named)
    }

    /// The cone of components `inside`: its exits, inputs and bases read off the graph.
    fn cone_from(&self, inside: &[usize], found: Found) -> Option<Cone> {
        if inside.is_empty() {
            return None;
        }
        let mut held = vec![false; self.comps.len()];
        for &c in inside {
            held[c] = true;
        }
        let mut relations: Vec<RelId> = inside.iter().flat_map(|&c| self.comps[c].iter().copied()).collect();
        relations.sort_unstable();
        let mut exits: Vec<RelId> = inside
            .iter()
            .filter(|&&c| self.leaving[c] || self.readers[c].iter().any(|&r| self.live[r] && !held[r]))
            .flat_map(|&c| self.comps[c].iter().copied())
            .collect();
        exits.sort_unstable();
        let (mut inputs, mut bases) = (BTreeSet::new(), BTreeSet::new());
        for &c in inside {
            for r in &self.reads[c] {
                match self.comp[r.index()] {
                    NONE => {
                        bases.insert(*r);
                    }
                    d if !held[d] => {
                        inputs.insert(*r);
                    }
                    _ => {}
                }
            }
        }
        let key = self.key(&relations);
        Some(Cone { relations, exits, inputs: inputs.into_iter().collect(), bases: bases.into_iter().collect(), found, parent: None, key })
    }

    /// A cone's key: its relations by name, each with its rules' canonical texts (`canonical`). Two programs whose cones have
    /// the same rules have the same key, whatever ids their versions give the relations; which of its relations a
    /// program reads outside it (its exits) is the program's, and an executor makes any it can.
    pub fn key(&self, relations: &[RelId]) -> [u8; 32] {
        use sha2::Digest as _;
        let mut named: Vec<(&str, &[String])> = relations.iter().map(|r| (self.name(*r), self.rule_texts[r.index()].as_slice())).collect();
        named.sort_unstable();
        let mut h = sha2::Sha256::new();
        for (name, rules) in named {
            h.update(name.as_bytes());
            h.update([0]);
            for k in rules {
                h.update(k.as_bytes());
                h.update([0]);
            }
            h.update([1]);
        }
        h.finalize().into()
    }

    /// Relation `r`'s digest: its name and its rules' canonical texts (`canonical`), as `key` digests each, 64 bits. An
    /// executor names the relations whose rules it makes by these (`cones::Executor::relations`): any cone made of them
    /// alone is its to make, whichever of them a program or a stage cut from it holds (decision 0765).
    pub fn digest(&self, r: RelId) -> u64 {
        use sha2::Digest as _;
        let mut h = sha2::Sha256::new();
        h.update(self.name(r).as_bytes());
        h.update([0]);
        for k in &self.rule_texts[r.index()] {
            h.update(k.as_bytes());
            h.update([0]);
        }
        let d: [u8; 32] = h.finalize().into();
        u64::from_le_bytes(d[..8].try_into().unwrap_or_default())
    }

    /// Every cone the three proposals find (module docs), each once by its relations, with parents and calls.
    pub fn cones(&self) -> Cones {
        let m = self.comps.len();
        let sink = m;
        // The post-dominator tree, readers first (they come after what they read).
        let mut ipdom = vec![NONE; m + 1];
        let mut depth = vec![0usize; m + 1];
        let lca = |mut a: usize, mut b: usize, ipdom: &[usize], depth: &[usize]| {
            while a != b {
                if depth[a] < depth[b] {
                    std::mem::swap(&mut a, &mut b);
                }
                a = ipdom[a];
            }
            a
        };
        for c in (0..m).rev() {
            if !self.live[c] {
                continue;
            }
            let mut up: Option<usize> = self.leaving[c].then_some(sink);
            for &r in self.readers[c].iter().filter(|&&r| self.live[r]) {
                up = Some(match up {
                    None => r,
                    Some(u) => lca(u, r, &ipdom, &depth),
                });
            }
            let u = up.expect("a live component is read or leaves");
            ipdom[c] = u;
            depth[c] = depth[u] + 1;
        }
        let mut children: Vec<Vec<usize>> = vec![Vec::new(); m + 1];
        for c in 0..m {
            if self.live[c] {
                children[ipdom[c]].push(c);
            }
        }
        // Each component's subtree, readers before what they read: a child's subtree is done before its parent's.
        let mut subtree: Vec<Vec<usize>> = vec![Vec::new(); m];
        for c in 0..m {
            if !self.live[c] {
                continue;
            }
            let mut s = vec![c];
            for &k in &children[c] {
                s.extend_from_slice(&subtree[k]);
            }
            subtree[c] = s;
        }
        let mut found: Vec<Cone> = Vec::new();
        let mut seen: BTreeSet<Vec<RelId>> = BTreeSet::new();
        let mut add = |cone: Option<Cone>, found: &mut Vec<Cone>| {
            if let Some(cone) = cone.filter(|c| c.relations.len() > 1) {
                if seen.insert(cone.relations.clone()) {
                    found.push(cone);
                }
            }
        };
        for c in 0..m {
            if self.live[c] && subtree[c].len() > 1 {
                add(self.cone_from(&subtree[c], Found::Subtree), &mut found);
            }
        }
        // Groups: under each post-dominator p, its children joined where one's subtree reads another's.
        for p in 0..=m {
            let ch = &children[p];
            if ch.len() < 2 {
                continue;
            }
            let mut of_child = BTreeMap::new();
            for (i, &k) in ch.iter().enumerate() {
                for &c in &subtree[k] {
                    of_child.insert(c, i);
                }
            }
            let mut uf: Vec<usize> = (0..ch.len()).collect();
            fn root(uf: &mut [usize], mut i: usize) -> usize {
                while uf[i] != i {
                    uf[i] = uf[uf[i]];
                    i = uf[i];
                }
                i
            }
            for (&c, &i) in &of_child {
                for &r in &self.readers[c] {
                    if let Some(&j) = of_child.get(&r) {
                        let (a, b) = (root(&mut uf, i), root(&mut uf, j));
                        if a != b {
                            uf[a] = b;
                        }
                    }
                }
            }
            let mut groups: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
            for i in 0..ch.len() {
                let g = root(&mut uf, i);
                groups.entry(g).or_default().push(i);
            }
            for members in groups.values().filter(|g| g.len() > 1) {
                let inside: Vec<usize> = members.iter().flat_map(|&i| subtree[ch[i]].iter().copied()).collect();
                add(self.cone_from(&inside, Found::Group), &mut found);
            }
        }
        // Modules: each module's relations read by another module's rules (or rules of none), or leaving, as exits.
        let mut by_module: BTreeMap<usize, Vec<RelId>> = BTreeMap::new();
        for (c, rels) in self.comps.iter().enumerate() {
            if !self.live[c] {
                continue;
            }
            for r in rels {
                let Some(mine) = self.module[r.index()] else { continue };
                let read_elsewhere = self.leaving[c]
                    || self.readers[c].iter().any(|&k| self.live[k] && self.comps[k].iter().any(|h| self.module[h.index()] != Some(mine)));
                if read_elsewhere {
                    by_module.entry(mine).or_default().push(*r);
                }
            }
        }
        let mut modules: Vec<Vec<RelId>> = by_module.into_values().collect();
        modules.sort_unstable();
        for exits in &modules {
            let cone = self.cone_of(exits).map(|mut c| {
                c.found = Found::Module;
                c
            });
            add(cone, &mut found);
        }
        let parents = parents(&found);
        for (c, p) in found.iter_mut().zip(parents) {
            c.parent = p;
        }
        let calls = self.calls(&found);
        Cones { cones: found, calls }
    }

    /// For each cone and each derived relation it reads, the largest cone that exits by it and shares no relation
    /// with the reader.
    fn calls(&self, cones: &[Cone]) -> Vec<Call> {
        let mut by_exit: BTreeMap<RelId, Vec<usize>> = BTreeMap::new();
        for (i, c) in cones.iter().enumerate() {
            for e in &c.exits {
                by_exit.entry(*e).or_default().push(i);
            }
        }
        let n = self.names.len();
        let mut out = Vec::new();
        for (a, cone) in cones.iter().enumerate() {
            let mut held = vec![false; n];
            for r in &cone.relations {
                held[r.index()] = true;
            }
            let mut through: BTreeMap<usize, Vec<RelId>> = BTreeMap::new();
            for r in &cone.inputs {
                let callee = by_exit
                    .get(r)
                    .into_iter()
                    .flatten()
                    .copied()
                    .filter(|&b| cones[b].relations.iter().all(|x| !held[x.index()]))
                    .max_by_key(|&b| (cones[b].relations.len(), std::cmp::Reverse(b)));
                if let Some(b) = callee {
                    through.entry(b).or_default().push(*r);
                }
            }
            out.extend(through.into_iter().map(|(callee, through)| Call { caller: a, callee, through }));
        }
        out
    }
}

/// Each cone's smallest other cone holding all of its relations.
fn parents(cones: &[Cone]) -> Vec<Option<usize>> {
    let mut holding: BTreeMap<RelId, Vec<usize>> = BTreeMap::new();
    for (i, c) in cones.iter().enumerate() {
        for r in &c.relations {
            holding.entry(*r).or_default().push(i);
        }
    }
    cones
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let first = c.relations[0];
            holding[&first]
                .iter()
                .copied()
                .filter(|&j| j != i && cones[j].relations.len() >= c.relations.len() && cones[j].relations != c.relations)
                .filter(|&j| c.relations.iter().all(|r| cones[j].relations.binary_search(r).is_ok()))
                .min_by_key(|&j| (cones[j].relations.len(), j))
        })
        .collect()
}

/// The cones as a table, a row each: its number, how it was found, its parent, its relations', exits', inputs' and
/// bases' counts, its key's first bytes, its exits by name, then every relation by name (for a report's attribution of
/// samples, decision 0765 §1); then a row per call.
pub fn table(g: &Graph, cones: &Cones) -> String {
    use std::fmt::Write as _;
    let names = |rs: &[RelId]| rs.iter().map(|r| g.name(*r)).collect::<Vec<_>>().join(" ");
    let mut s = String::from("cone\tfound\tparent\trelations\texits\tinputs\tbases\tkey\texit_names\trelation_names\n");
    for (i, c) in cones.cones.iter().enumerate() {
        let key: String = c.key[..6].iter().map(|b| format!("{b:02x}")).collect();
        let parent = c.parent.map_or("-".to_owned(), |p| p.to_string());
        let _ = writeln!(
            s,
            "{i}\t{:?}\t{parent}\t{}\t{}\t{}\t{}\t{key}\t{}\t{}",
            c.found,
            c.relations.len(),
            c.exits.len(),
            c.inputs.len(),
            c.bases.len(),
            names(&c.exits),
            names(&c.relations)
        );
    }
    s.push_str("call\tcaller\tcallee\tthrough\n");
    for c in &cones.calls {
        let _ = writeln!(s, "call\t{}\t{}\t{}", c.caller, c.callee, names(&c.through));
    }
    s
}

/// A rule's text (`Version::show_rule`) as a cone's key reads it: the engine's own id-range tests that the split adds
/// (`$d < 1610612736`, `$n < 6917529027641081856`; `profile::dropped`'s `engine_test`) dropped, and the body's
/// literals sorted: the rule as written, whatever passes ordered or guarded it in a program.
pub fn canonical(rule: &str) -> String {
    let Some((head, body)) = rule.split_once(" :- ") else { return rule.to_owned() };
    let mut lits: Vec<&str> = Vec::new();
    let (mut depth, mut quoted, mut start) = (0i32, false, 0usize);
    let bytes = body.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' if quoted => i += 1,
            b'"' => quoted = !quoted,
            b'(' | b'[' | b'{' if !quoted => depth += 1,
            b')' | b']' | b'}' if !quoted => depth -= 1,
            b',' if !quoted && depth == 0 => {
                lits.push(body[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    lits.push(body[start..].trim());
    let engine_test = |l: &str| {
        let w: Vec<&str> = l.split_whitespace().collect();
        matches!(w.as_slice(), [v, "<", n] if (v.starts_with('$') || v.starts_with("@doc(")) && n.len() >= 9 && n.bytes().all(|b| b.is_ascii_digit()))
    };
    let mut kept: Vec<&str> = lits.into_iter().filter(|l| !l.is_empty() && !engine_test(l)).collect();
    kept.sort_unstable();
    format!("{head} :- {}", kept.join(", "))
}
