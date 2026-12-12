//! A program read from its image (`body::Placed::whole`, decision 0173): its other fields beside its rules, by
//! name, as the tree passes read `Program`'s (`keeps::choose`, `demand::split_negations`; t36 item 6), and as `plan::run`
//! reads them (t36 item 7). A maintained program's `again` and `together` are not here: they are `body::Maint`'s.

use rerail_blocks::vector::Vector;
use super::super::program_image::{About, AtomId, Cell, DeclRef, FactsRef, ArchivedGateRef, ArchivedNativeRef, ArchivedShapeRef, LatticeRef, RelId, Version};
use super::body::Placed;
use std::collections::BTreeSet;

/// What a version's fields read once: its `About`, and its inputs and outputs. Held by its `Placed`, and shared by
/// every clone of it; or a pipeline's analysis (decision 0281 §2).
#[derive(Debug, PartialEq, Eq)]
pub struct FieldsData {
    pub about: About,
    lists: rerail_section::Section<Lists>,
}

/// A version's inputs and outputs, in order and sorted, and its derived relations, sorted: a section (decision 0628
/// §4), searched in place.
#[derive(rerail_section::Archive)]
#[archive(derive(Debug, PartialEq, Eq))]
struct Lists {
    #[archive(flat)]
    inputs: Vec<AtomId>,
    #[archive(flat)]
    outputs: Vec<AtomId>,
    #[archive(flat)]
    input_set: Vec<AtomId>,
    #[archive(flat)]
    output_set: Vec<AtomId>,
    /// The relations a rule derives (its head's).
    #[archive(flat)]
    heads: Vec<RelId>,
}

/// `v` sorted, without repeats.
fn sorted<T: Ord>(mut v: Vec<T>) -> Vec<T> {
    v.sort_unstable();
    v.dedup();
    v
}

impl FieldsData {
    fn of(v: &Version) -> FieldsData {
        let about = About::of(v);
        // A part's relations another part derives (decision 0345 stage 2, `GIVEN`): derived, by rules elsewhere, to
        // every analysis; never an input.
        let given: BTreeSet<AtomId> = match v.find(GIVEN) {
            Some(w) => about.qualifiers.iter().filter(|q| q.1 == w).map(|q| q.0).collect(),
            None => BTreeSet::new(),
        };
        let inputs: Vec<AtomId> = v.inputs().filter(|a| !given.contains(a)).collect();
        let outputs: Vec<AtomId> = v.outputs().collect();
        let heads = sorted(v.rules().map(|r| r.head().rel()).chain(given.iter().filter_map(|&a| v.rel(v.text(a)))).collect());
        let lists = Lists { input_set: sorted(inputs.clone()), output_set: sorted(outputs.clone()), inputs, outputs, heads };
        FieldsData { about, lists: rerail_section::Section::of(&lists) }
    }
}

/// The qualifier of a part's relation another part derives (decision 0345 stage 2): every analysis reads it as
/// derived, its place in the file-local split given by the part's other `part:` qualifiers (`file_local`'s
/// `given_split`).
pub const GIVEN: &str = "part:given";
/// A part's output another part reads, not an output of the program (decision 0345 stage 2): kept, never handed
/// on for that alone.
pub const PART_OUT: &str = "part:out";
/// A part's relation a cross-file rule of another part reads: an export.
pub const PART_CROSS_READ: &str = "part:cross-read";
/// A part's relation a file-local rule of another part reads: never located.
pub const PART_LOCAL_READ: &str = "part:local-read";
/// The name a part's whole-program decisions qualify (no relation's): `PUSH_BASE`, `PUSH_DECIDED`.
pub const PART_WHOLE: &str = "part:whole";
/// The run pushes in the mode for a cross-file part that reads base relations (`file_local::PushLocalJoins`).
pub const PUSH_BASE: &str = "part:push-base";
/// The run decided the push's mode for every part: `PUSH_BASE` or not.
pub const PUSH_DECIDED: &str = "part:push-decided";
/// A relation the run reads by name at a chunk's end (decision 0597 rule 8: a pass's fresh roots and its tape-local
/// rows, which a tape value's entry keeps): its rules, its name and its columns stay as written.
pub const BY_NAME: &str = "rr:by-name";

/// A version's fields, read once (at the first `of` of its `Placed`) and borrowed after.
#[derive(Clone, Copy)]
pub struct Fields<'v> {
    pub v: &'v Version,
    pub about: &'v About,
    d: &'v FieldsData,
}

impl super::super::program_image::manager::Analysis for FieldsData {
    const NAME: &'static str = "fields";
    const READS: super::super::program_image::manager::Reads = {
        use super::super::program_image::manager::Reads;
        Reads::RULES.or(Reads::ABOUT).or(Reads::INPUTS).or(Reads::OUTPUTS)
    };
    fn compute(cx: &super::super::program_image::manager::Cx<'_>) -> Result<FieldsData, String> {
        Ok(FieldsData::of(cx.v()))
    }
}

impl Placed {
    /// This version's fields (`Fields::of`), or an error where it is its rules alone: a program the image has no form
    /// for.
    pub fn fields(&self) -> super::Result<Fields<'_>> {
        Fields::of(self).ok_or_else(|| super::Error::Plan("the program has no image: its fields are read from its version".into()))
    }
}

impl<'v> Fields<'v> {
    /// `p`'s fields: `None` where its version is its rules alone (`Placed::whole`).
    pub fn of(p: &'v Placed) -> Option<Fields<'v>> {
        if !p.whole {
            return None;
        }
        let v: &Version = &p.v;
        // The version's (decision 0281 §2), so every `Placed` of it shares one.
        let d: &FieldsData = p.fields.get_or_init(|| super::super::program_image::manager::analysis::<FieldsData>(&p.v).expect("a version's fields are read"));
        Some(Fields { v, about: &d.about, d })
    }
    /// The fields of `v` as `d` read them: a pipeline's (`cx.get::<FieldsData>()`), for a whole version.
    pub fn over(v: &'v Version, d: &'v FieldsData) -> Fields<'v> {
        Fields { v, about: &d.about, d }
    }
    fn atom(&self, name: &str) -> Option<AtomId> {
        self.v.find(name)
    }
    fn rel(&self, rel: &str) -> Option<RelId> {
        self.v.rel(rel)
    }
    /// An atom's text.
    pub fn text(&self, a: AtomId) -> &'v str {
        self.v.text(a)
    }
    /// A relation's name.
    pub fn rel_name(&self, r: RelId) -> &'v str {
        self.v.rel_name(r)
    }

    // -- inputs and outputs --

    /// The inputs, in the program's order (`Program::inputs`).
    pub fn inputs(&self) -> impl ExactSizeIterator<Item = &'v str> + 'v {
        let v = self.v;
        self.d.lists.inputs.iter().map(move |&a| v.text(a))
    }
    /// The outputs, in the program's order (`Program::outputs`).
    pub fn outputs(&self) -> impl ExactSizeIterator<Item = &'v str> + 'v {
        let v = self.v;
        self.d.lists.outputs.iter().map(move |&a| v.text(a))
    }
    pub fn is_output(&self, rel: &str) -> bool {
        self.atom(rel).is_some_and(|a| self.d.lists.output_set.binary_search(&a).is_ok())
    }
    pub fn is_input(&self, rel: &str) -> bool {
        self.atom(rel).is_some_and(|a| self.d.lists.input_set.binary_search(&a).is_ok())
    }

    /// Whether `rel` is a part's relation another part derives (`GIVEN`): derived here, by no rule of this version.
    pub fn given(&self, rel: &str) -> bool {
        self.qualified(rel, GIVEN)
    }

    /// Whether a rule of the program derives `rel` (a rule's head), or another part does (`given`).
    pub fn derives(&self, rel: &str) -> bool {
        self.rel(rel).is_some_and(|r| self.d.lists.heads.binary_search(&r).is_ok())
    }

    // -- declarations --

    /// `rel`'s declaration (`Program::decls`).
    pub fn decl(&self, rel: &str) -> Option<DeclRef<'v>> {
        self.v.decl_of(rel)
    }
    /// Every declaration, by atom.
    pub fn decls(&self) -> Vec<DeclRef<'v>> {
        self.v.decls()
    }
    pub fn declared(&self, rel: &str) -> bool {
        self.decl(rel).is_some()
    }
    /// `rel`'s declared columns' count, if it is declared.
    pub fn arity(&self, rel: &str) -> Option<usize> {
        self.decl(rel).map(|d| d.cols().len())
    }
    /// `rel`'s declared columns, (name, type) each.
    pub fn columns(&self, rel: &str) -> Option<Vec<(&'v str, &'v str)>> {
        let v = self.v;
        self.decl(rel).map(|d| d.cols().map(|(n, t)| (v.text(n), v.text(t))).collect())
    }
    /// `rel`'s declared columns' count, failing where it is not declared (as `Program::decls[rel]` does).
    pub fn width(&self, rel: &str) -> usize {
        self.arity(rel).unwrap_or_else(|| panic!("no declaration of {rel}"))
    }
    /// `rel`'s declared columns' types, in order, failing where it is not declared.
    pub fn types(&self, rel: &str) -> Vec<&'v str> {
        let v = self.v;
        self.decl(rel).unwrap_or_else(|| panic!("no declaration of {rel}")).cols().map(|(_, t)| v.text(t)).collect()
    }
    /// Every declaration's relation and its columns' types, by name (`Program::decls`' order).
    pub fn decls_by_name(&self) -> Vec<(&'v str, Vec<&'v str>)> {
        let v = self.v;
        let mut out: Vec<(&'v str, Vec<&'v str>)> = self.v.decls().into_iter().map(|d| (v.text(d.name()), d.cols().map(|(_, t)| v.text(t)).collect())).collect();
        out.sort_unstable_by(|a, b| a.0.cmp(b.0));
        out
    }
    /// `rel`'s column `c`'s type.
    pub fn column_type(&self, rel: &str, c: usize) -> Option<&'v str> {
        self.decl(rel).and_then(|d| d.cols().nth(c)).map(|(_, t)| self.v.text(t))
    }

    // -- facts --

    /// `rel`'s stated facts (`Program::facts`), if it has an entry.
    pub fn facts(&self, rel: &str) -> Option<FactsRef<'v>> {
        self.atom(rel).and_then(|a| self.v.facts(a))
    }
    /// Every relation with an entry of facts (some may have no rows), by atom.
    pub fn fact_rels(&self) -> Vec<FactsRef<'v>> {
        self.v.all_facts()
    }
    /// Whether `rel` has facts, one row or more.
    pub fn has_facts(&self, rel: &str) -> bool {
        self.facts(rel).is_some_and(|f| f.rows().len() > 0)
    }
    /// A fact cell's text, as `Value`'s `Display` writes it (a string quoted, a number bare).
    pub fn cell_text(&self, c: Cell) -> String {
        match c {
            Cell::Int(i) => i.to_string(),
            Cell::Str(a) => format!("{:?}", self.v.text(a)),
            Cell::Branded(b) => b.to_string(),
        }
    }

    // -- the other fields --

    /// `Program::qualified`.
    pub fn qualified(&self, rel: &str, word: &str) -> bool {
        self.atom(rel).zip(self.atom(word)).is_some_and(|(r, w)| self.about.qualified(r, w))
    }
    /// `rel`'s qualifiers (`Program::qualifiers`), in atom order.
    pub fn qualifiers_of(&self, rel: &str) -> Vec<&'v str> {
        let Some(r) = self.atom(rel) else { return Vec::new() };
        let about: &'v About = self.about;
        // Sorted by relation then word (`About::qualifiers`): the relation's range, where a scan of every qualifier
        // per relation made the split's keys (`Program::head_key`) quadratic in the relations.
        let q = &about.qualifiers[..];
        let from = q.partition_point(|x| x.0 < r);
        let to = from + q[from..].partition_point(|x| x.0 == r);
        q[from..to].iter().map(|q| self.v.text(q.1)).collect()
    }
    /// Whether `rel` is demanded (`Program::demand`) or a gate (`Program::gates`' keys).
    pub fn demanded_or_gate(&self, rel: &str) -> bool {
        self.demanded(rel) || self.gate(rel)
    }
    /// Whether `rel` is demanded (`Program::demand`).
    pub fn demanded(&self, rel: &str) -> bool {
        self.atom(rel).is_some_and(|a| self.about.demand.binary_search(&a).is_ok())
    }
    /// The demanded relations in the program's order (`Program::demand`).
    pub fn demand(&self) -> impl ExactSizeIterator<Item = &'v str> + 'v {
        let v = self.v;
        self.about.demand_list.iter().map(move |&a| v.text(a))
    }
    /// Whether `rel` is a gate (`Program::gates`' keys).
    pub fn gate(&self, rel: &str) -> bool {
        self.atom(rel).is_some_and(|a| self.about.gate_keys.binary_search(&a).is_ok())
    }
    /// The gates in the program's order (`Program::gates`).
    pub fn gates(&self) -> &'v [ArchivedGateRef] {
        &self.about.gate_list
    }
    /// Whether `rel` is a request or a relation an answer produces (`Program::answers`).
    pub fn answer(&self, rel: &str) -> bool {
        self.rel(rel).is_some_and(|r| self.about.answers.iter().any(|&(q, p)| q == r || p == r))
    }
    /// Whether `rel` is a request (`Program::answers`' keys).
    pub fn request(&self, rel: &str) -> bool {
        self.rel(rel).is_some_and(|r| self.about.answers.iter().any(|&(q, _)| q == r))
    }
    /// The relations request `req` produces, in order (`Program::answers[req]`).
    pub fn answers_of(&self, req: &str) -> Vec<&'v str> {
        let Some(q) = self.rel(req) else { return Vec::new() };
        let about: &'v About = self.about;
        about.answers.iter().filter(|a| a.0 == q).map(|a| self.v.rel_name(a.1)).collect()
    }
    /// Whether `rel` is a relation an answer produces (`answers::produced`' keys).
    pub fn produced(&self, rel: &str) -> bool {
        self.rel(rel).is_some_and(|r| self.about.answers.iter().any(|&(_, p)| p == r))
    }
    /// The request that produces `rel`, as `answers::produced` maps it: of several, the last by name.
    pub fn request_of(&self, rel: &str) -> Option<&'v str> {
        let r = self.rel(rel)?;
        let v = self.v;
        self.about.answers.iter().filter(|&&(_, p)| p == r).map(|&(q, _)| v.rel_name(q)).max()
    }
    /// Every request and a relation it produces, by request then in order (`Program::answers`).
    pub fn answers(&self) -> &'v [(RelId, RelId)] {
        &self.about.answers
    }
    pub fn nullary(&self, rel: &str) -> bool {
        self.rel(rel).is_some_and(|r| self.about.nullary.binary_search(&r).is_ok())
    }
    /// The relations of no columns (`Program::nullary`).
    pub fn nullaries(&self) -> impl Iterator<Item = &'v str> + 'v {
        let v = self.v;
        self.about.nullary.iter().map(move |&r| v.rel_name(r))
    }
    pub fn lattice(&self, rel: &str) -> bool {
        self.lattice_decl(rel).is_some()
    }
    /// `rel`'s lattice declaration (`Program::lattice[rel]`).
    pub fn lattice_decl(&self, rel: &str) -> Option<&'v LatticeRef> {
        let about: &'v About = self.about;
        self.rel(rel).and_then(|r| about.lattice_decl(r))
    }
    /// `LatticeDecl::lattice`: `rel`'s merge's name, else its value column's type.
    pub fn lattice_name(&self, rel: &str) -> Option<&'v str> {
        self.lattice_decl(rel).map(|l| self.v.text(l.lattice))
    }
    /// Every lattice relation, by relation id.
    pub fn lattices(&self) -> &'v [LatticeRef] {
        &self.about.lattice
    }
    pub fn native(&self, rel: &str) -> Option<&'v ArchivedNativeRef> {
        let about: &'v About = self.about;
        self.rel(rel).and_then(|r| about.native(r))
    }
    /// Every native relation, by relation id (`Program::natives`).
    pub fn natives(&self) -> &'v [ArchivedNativeRef] {
        &self.about.natives
    }
    /// The relations natives read (`Native::reads`), by name.
    pub fn natives_read(&self) -> BTreeSet<&'v str> {
        self.about.natives.iter().flat_map(|n| n.reads.iter()).map(|&r| self.v.rel_name(r)).collect()
    }
    /// `rel`'s columns declared `tape` (`Program::tapes[rel]`), in order.
    pub fn tapes_of(&self, rel: &str) -> Vector<usize> {
        let Some(r) = self.rel(rel) else { return rerail_blocks::vector::Vector::new() };
        self.about.tapes.iter().filter(|t| t.0 == r).map(|t| t.1).collect()
    }
    /// Every relation's columns declared `tape`, sorted.
    pub fn tapes(&self) -> &'v [(RelId, usize)] {
        &self.about.tapes
    }
    /// Kind set `set`'s kinds, in order (`Program::kindsets[set]`).
    pub fn kindset(&self, set: &str) -> Option<&'v [AtomId]> {
        let about: &'v About = self.about;
        about.kindsets.iter().find(|k| self.v.text(k.0) == set).map(|k| k.1.as_slice())
    }
    /// Every kind set and its kinds, by name.
    pub fn kindsets(&self) -> &'v [rerail_section::Tuple2<AtomId, rerail_section::RelList<AtomId>>] {
        &self.about.kindsets
    }
    /// The join shape directives, in the program's order (`Program::shapes`).
    pub fn shapes(&self) -> &'v [ArchivedShapeRef] {
        &self.about.shapes
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::front::{LatticeDecl, Native};
    use super::super::super::program_facts::Field;
    use super::super::super::program_image::{Builder, T, fields::FieldsMut};
    use super::super::body::{Freeze as _, Placed, Versions};
    use super::Fields;

    /// A version's fields are read once, shared by its clones, and say what was written.
    #[test]
    fn fields_are_read_once_and_say_what_was_written() {
        let mut b = Builder::base();
        b.fields().declare("e", &[("a", "int"), ("b", "sym")]);
        b.fields().add_input("e");
        b.fields().add_input("s");
        b.fields().add_output("best");
        b.fields().add_output("far");
        b.rule().head("best", &[T::Var("x"), T::Var("y")]).atom("e", &[T::Var("x"), T::Var("y")]).finish().unwrap();
        b.fields().set_field(Field::Lattice(&[("best".to_owned(), LatticeDecl { keys: 1, ty: "sym".into(), merge: Some("type_join".into()), widen: Some(2) })].into()));
        b.fields().set_field(Field::Natives(&[("far".to_owned(), Native::DfsFirst { edge: "e".into(), target: "s".into(), roots: Some("s".into()) })].into()));
        let placed = b.freeze().unwrap();
        let f = Fields::of(&placed).unwrap();
        assert!(std::ptr::eq(f.about, Fields::of(&placed.clone()).unwrap().about));
        assert_eq!(f.inputs().collect::<Vec<_>>(), ["e", "s"]);
        assert_eq!(f.outputs().collect::<Vec<_>>(), ["best", "far"]);
        assert_eq!(f.columns("e"), Some(vec![("a", "int"), ("b", "sym")]));
        let l = f.lattice_decl("best").unwrap();
        assert_eq!((l.keys, f.text(l.ty), l.merge.map(|m| f.text(m)), l.widen, f.lattice_name("best")), (1, "sym", Some("type_join"), Some(2), Some("type_join")));
        match &f.native("far").unwrap().spec {
            super::super::super::program_image::ArchivedNativeSpec::DfsFirst { edge, target, roots } => {
                assert_eq!((f.rel_name(*edge), f.rel_name(*target), roots.map(|r| f.rel_name(r))), ("e", "s", Some("s")));
            }
            s => panic!("{s:?}"),
        }
        // The run's version 0 is the program's.
        let vs = Versions::of_placed(placed.clone());
        assert!(std::ptr::eq(vs.fields(0).unwrap().about, f.about));
        assert!(vs.fields(1).is_none());
        // A whole program added (a maintained form) is a whole version of its own.
        let mut vs = vs;
        let mut form = Builder::base();
        form.fields().declare("e", &[("a", "int")]);
        form.fields().add_input("e");
        let k = vs.push(form.freeze().unwrap());
        assert_eq!(k, 1);
        assert_eq!((vs.whole(k).inputs().collect::<Vec<_>>(), vs.whole(k).columns("e")), (vec!["e"], Some(vec![("a", "int")])));
        assert!(vs.fields(2).is_none());
    }
}
