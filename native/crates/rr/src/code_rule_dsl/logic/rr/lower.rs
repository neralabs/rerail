//! `.rerail` statements to the engine's `Program`: the same program the engine plans whatever the syntax.
//!
//! Soufflé spellings map to the engine's forms:
//! - `number`, `symbol` are `int`, `sym`; `span` and `loc` are `node`;
//! - a lattice column `v: flat<>` (or `min<>`, `max<>`), or `v: L<>` for `.lattice L<base> { Lub -> @f }`, is the
//!   engine's lattice on that relation, and `widen k` after the declaration bounds it;
//! - `.pragma "magic-transform" "a, b"` is demand on `a` and `b` (`"*"`: every derived relation);
//! - the text tests `glob(p, s)`, `prefix`, `suffix`, `contains`, `word` and their `i` forms, and `match(re, s)`,
//!   are the engine's tests (`logic::strings`), pattern first; a disjunction of one test over several patterns
//!   `(glob("a", s) ; glob("b", s))` is one test of the set, and so are adjacent negations of one test;
//!   `(s = "a" ; s = "b")` is one membership test;
//! - a relation of facts given to `nearest`, `inside` or `has` is a kind set, which the transducer answers:
//!   `inside(n, a, s)` is `rr_inside_<s>(n, a)`, and `has(a, n, s)` is `rr_has_<s>(n, a)`, the set tested on n; a
//!   set of nodes is read as climbs up the tree (`Lowerer::node_axis`), and a set of kinds rules derive as rules
//!   over `child` (`Lowerer::derived_axes`), which read the set negated, so it is complete first;
//! - `@dot` is the engine's `@cat`, and `split_dot(q, m, x)` is `q = @dot(m, x)` with x dot-free (it runs either
//!   way);
//! - `count : { … }`, `min x : { … }`, `max x : { … }`, `sum x : { … }` and `join x by k sep "s" : { … }` are
//!   aggregates; a body of more than one atom, or of one built-in the lowering writes out, gets a helper relation
//!   (count and sum keep every variable: they read a multiset of rows; join reads the distinct rows of its value
//!   and keys); a value or key that is an expression is a variable the body computes; join's keys are variables of
//!   its body, ordered by text for symbols and by value for numbers, ties by the value;
//! - an aggregate inside a term (`1 + count : { … }`, in a head or a comparison) is a variable bound beside it
//!   (`Lowerer::hoist`); an aggregate on one side of a comparison gets a variable;
//! - `!(a, b)` is a helper relation of the variables it shares with the rule, negated
//!   (`Lowerer::negated_conjunction`); `!(a ; b)` is one per alternative;
//! - other disjunctions are one rule per alternative.
//!
//! - `.violation V(at: place, …)` declares V as an output, and each row of V is a finding
//!   `violation(policy, V, code, path, line)`: at a node, its document's path and its line; at a span, its `docof`
//!   document and its line; a head `V(@place(path, line), …)` writes V's place relation, and a `@place(path, line)`
//!   value elsewhere (the loc value `-2 - (path << 32 | line)`) is found at that path and line. The code is V,
//!   `code "X"`, or the `code {c}` column. `suppress TOOL "rule", … [over {c}]`, `code {c} in "re"` and
//!   `fix [safe] F "title"` are kept as the settings `suppress V …`, `code_in V …` and `fix V …` for the findings
//!   layer, which applies them;
//! - a rule ending in `=> edits` defines a fix, and fixes are not run: it is left out;
//! - `.input r(IO=…, filename="…")` is an input, its parameters kept as the setting `input`;
//! - core.rerail is the prelude (`rr::program` reads it before every file): the program keeps the core relations it reads
//!   (a relation read and not declared takes its declaration there); `next_sibling`, `precedes`, `earlier` and
//!   `syntax_error` lower to the relations the engine has (`core`), negated through a relation of their rows;
//!   `kind` and T's `docof` over nodes are projections of `node`, and core.rerail's `docof(x: loc, d)` an input;
//! - `within(n, a)` is the engine's relation read off the tree, and `within_stop(n, a, stop)` that less a stop
//!   between (`Lowerer::within`, decision 0050), and so is its negation; `!nearest(n, a, s)` is a helper relation;
//!   `precedes_stop(a, b, S)` is a relation over `child` (`Lowerer::precedes_stop`);
//! - `unset(x)` is the empty value -1, whose text is "", and `!unset(x)` is `x != -1`;
//! - `match("(?<x>…)", s)` binds x to the named group (`Lowerer::captures`); `match_all` and `match_group` are the
//!   text layer's relations (`preparation::text::TextRelations`); `+ - * / %` and Soufflé's `cat` of any arity (`concat`
//!   folded from the left), `strlen`, `to_string`, `substr`, `to_number`, `to_float`, `max/2` and `min/2` are
//!   functors. `to_number` reads as Soufflé's `symbol2numeric`; where Soufflé stops with an error (no digits, out
//!   of range, `x % 0`) there is no value, and so no row. `@lower` is Unicode lowercase; `@dot("", b)` is b; a
//!   decimal number is its float's key (`float_key`).
//!
//! Not lowered yet, each a named error: patterns (``n ~ `…` ``), `ordered by`, `mean` (a decimal number),
//! `dfs_first`/`dfs_first_memo`, and a negated built-in with its other node unnamed (`!within_stop(n, _, s)`,
//! `!split_dot(q, _, x)`).

use rerail_blocks::vector::Vector;
pub mod core;
pub mod engine_version;
pub mod first;
#[cfg(any(test, feature = "test-hooks"))]
pub use self::core::drop_unread_core;
pub use self::core::is_core;

use std::collections::{BTreeMap, BTreeSet};

use super::from_tape::{S, Statements, Stmt};
use rerail_rr_syntax::syntax::quote;
use crate::code_rule_dsl::logic::front::{AXIS, AggOp, DESCENDANTS, Error, LatticeDecl, List, Native, RESERVED, SCOPE_NOT, SpanIn, Value, axis};
use crate::code_rule_dsl::facts::vtab::syntax::GUEST_POLICY;
use crate::code_rule_dsl::logic::strings::SET;
use crate::code_rule_dsl::logic::program_facts::Field;
use crate::code_rule_dsl::logic::program_image::fields::{FieldsMut, ProgramFields};
pub mod findings;
pub mod edits;
pub mod fixes;
use super::clause::{self as reads, At, HeadAt, L, LitAt, Reads, T};
mod bound_family;

/// The text tests: their `.rerail` names and the engine's.
pub const TESTS: [(&str, &str); 11] = [
    ("glob", "glob"),
    ("iglob", "iglob"),
    ("prefix", "prefix"),
    ("iprefix", "iprefix"),
    ("suffix", "suffix"),
    ("isuffix", "isuffix"),
    ("contains", "contains"),
    ("icontains", "icontains"),
    ("word", "word"),
    ("iword", "iword"),
    ("match", "rx"),
];

pub(super) fn test_of(rel: &str) -> Option<&'static str> {
    TESTS.iter().find(|(rr, _)| *rr == rel).map(|(_, engine)| *engine)
}

/// The built-ins that take a relation, and its position.
/// Relations the lowering makes itself rather than a `.decl` (`check::undeclared`): regex matches, tree axes and
/// walks, the dotted-name split.
pub(super) const BUILT_INS: &[&str] = &["match_all", "match_group", "nearest", "nearest_in_field", "inside", "has", "within", "within_stop", "precedes_stop", "split_dot", "ast", "unset"];

/// Whether `rel` is one of the engine's built-ins (`BUILT_INS`): a function of strings or an axis, evaluated where it
/// is read, no relation of rows the run holds.
pub fn built_in(rel: &str) -> bool {
    BUILT_INS.contains(&rel)
}

pub(super) const RELATION_ARG: [(&str, &[usize]); 14] = [
    ("within_stop", &[2]),
    ("nearest", &[2]),
    ("nearest_in_field", &[2]),
    ("precedes_stop", &[2]),
    ("inside", &[2]),
    ("has", &[2]),
    ("dfs_first", &[3, 4]),
    ("dfs_first_memo", &[3, 4, 5]),
    ("components", &[3, 4]),
    ("python_candidates", &[4,5]),
    ("python_qualified", &[2,3]),
    ("python_origins", &[2]),
    ("python_assigned", &[2]),
    ("python_arguments", &[5]),
];

fn not_yet<T>(what: impl std::fmt::Display) -> Result<T, Error> {
    Err(Error::Syntax(format!("not lowered yet: {what}")))
}

/// What a set given to an axis holds (`Lowerer::members`).
enum Members {
    /// Kinds known when the program is read: a kind set, which the transducer answers.
    Kinds(Vec<String>),
    /// Kinds that rules derive from the tree (`doc_code_kind(k) :- kind(_, k), k != "comment"`).
    Derived,
}

/// `by_path`'s word as a relation keeps it, with the column naming the key its file reads (`by_path 1`), which must be
/// one of the relation's `width`.
fn by_path_word(name: &str, width: usize, column: Option<&String>) -> Result<String, Error> {
    use crate::code_rule_dsl::logic::front::ast::BY_PATH;
    match column.and_then(|k| k.parse::<usize>().ok()) {
        Some(c) if c >= width => Err(Error::Syntax(format!(".decl {name}: `by_path {c}` names no column"))),
        Some(c) => Ok(format!("{BY_PATH} {c}")),
        None => Ok(BY_PATH.to_owned()),
    }
}

/// Whether a column keeps declared type `t` (`Field::ColumnTypes`): a place (decision 0724 §3, `node` too, which the
/// engine's names share with the other places), or a type the engine's names collapse with another (`ty`). `number`
/// and `symbol` are the engine's `int` and `sym` by other names.
fn kept_as_declared(t: &str) -> bool {
    super::place_type::is_place(t) || (!matches!(t, "number" | "symbol") && ty(t) != t)
}

/// A column type in the engine's names.
pub fn ty(t: &str) -> String {
    match t {
        // A document key (decision 0729) is a number to the engine; the type check (`place_type`) keeps it apart.
        "number" | "unsigned" | "doc" => "int".to_owned(),
        // A tape, a digest and a blob are stored as symbols (their content keys, decision 0103 §3); `tape_type` checks
        // them before lowering.
        "symbol" | "tape" | "digest" | "blob" => "sym".to_owned(),
        // The place types (decision 0724 §3) are ids alike to the engine; the type check (`place_type`) keeps them
        // apart in the rules. `place` is core.rerail's own: a read of the engine's that takes any of them. `span` and
        // `loc` are kept for existing user programs.
        "line" | "match" | "token" | "place" | "span" | "loc" => "node".to_owned(),
        // A float column holds floats' keys (`float_key`).
        "float" => "int".to_owned(),
        other => other.to_owned(),
    }
}

/// A `.violation V(at, …)`: its relation, its columns, its code, and whether its `at` is a node (else a span or a
/// place); `places`: whether a rule gives it a `@place(path, line)`, kept in its place relation (`place_relation`).
#[derive(Clone, Debug)]
struct Violation {
    name: String,
    arity: usize,
    code: FindingCode,
    node: bool,
    places: bool,
    columns: Vec<(String, String)>,
    message: String,
    tag: Option<usize>,
    /// Declared `cross_file`: its findings and their rows are the cross part's (decision 0729 rule 3).
    cross: bool,
}

impl Violation {
    /// Whether its findings are at a tool call: its `at` is the call's id (`.scope tool_calls`).
    fn call(&self) -> bool {
        self.columns.first().is_some_and(|(_, ty)| ty == "symbol")
    }
}

/// A finding's code: the violation's name, a column's value, or a constant.
#[derive(Clone, Debug)]
enum FindingCode {
    Name,
    Column(usize),
    Constant(String),
}

/// The relation of the `@place(path, line)` rows of a violation V: `(path, line, V's other columns)`.
fn place_relation(v: &str) -> String {
    format!("rr_place_{v}")
}

fn commit_location_relation(v: &str) -> String {
    format!("rr_commit_location_{v}")
}

/// What a deciding walk logs for its writing walks to read again (decision 0276 A3.3).
#[derive(Clone, Debug)]
enum Logged {
    /// A fresh name, in the order made.
    Name(String),
    /// A conjunction's literals' counts of alternatives, and whether each is outlined (`conjunction_put`): a replay
    /// reads them before it lowers the literals, to split its combination into each one's pick.
    Counts(Vec<(usize, bool)>),
    /// What a lowering made once a program logged, which a replay skips: it reads none of it again
    /// (`within_stop_relation`).
    Skip(usize),
    /// An outlined literal's alternatives (`outline_put`): those kept in the rule, those of the helper relation, and
    /// the variables it shares with the rule, its columns.
    Kept(Box<(Vector<usize>, Vector<usize>, Vec<String>)>),
}

/// What the literals a helper's rules are written with say of their variables, in the order written (decision 0276
/// A3.4): each variable's type, from the first literal that gives one, and the variables it is equated to, in order
/// (`Scan::type_of`), what they bind (`Scan::grounds`) and the empty values they set.
#[derive(Clone)]
struct Scan {
    types: BTreeMap<String, (Option<String>, Vec<String>)>,
    /// Every variable the literals name.
    vars: BTreeSet<String>,
    /// The variables a positive atom binds.
    bound: BTreeSet<String>,
    /// The equalities `x = t`, each with t's variables, and the `nearest(n, a)`, which bind x and a from them.
    binds: Vec<(String, BTreeSet<String>)>,
    /// Whether an `unset` is among them, and the variables of the positive ones (`unset_vars`).
    unset: bool,
    unset_vars: Result<BTreeSet<String>, Error>,
}

impl Default for Scan {
    fn default() -> Self {
        Scan { types: BTreeMap::new(), vars: BTreeSet::new(), bound: BTreeSet::new(), binds: Vec::new(), unset: false, unset_vars: Ok(BTreeSet::new()) }
    }
}

impl Scan {
    /// Whether the literals, as a rule body of their own, bind each of `vars`: by a positive atom, `nearest` from a
    /// bound node, or an equality from bound ones, to a fixed point.
    fn grounds(&self, vars: &[String]) -> bool {
        let mut bound = self.bound.clone();
        loop {
            let before = bound.len();
            for (x, from) in &self.binds {
                if !bound.contains(x) && from.iter().all(|v| bound.contains(v)) {
                    bound.insert(x.clone());
                }
            }
            if bound.len() == before {
                break;
            }
        }
        vars.iter().all(|v| bound.contains(v))
    }

    /// A helper column's type: the first literal's that gives `v` one (the column it fills in an atom, else the type
    /// of the aggregate or the computation that assigns it: `k = 0 - i` is a number, which a `join` orders by value),
    /// else its first equal's, not one already followed (a context's `$F = $n` gives F n's type, a node, not the
    /// symbol a column no literal types falls back to, which an ordered comparison refuses), else a symbol.
    fn type_of(&self, v: &str) -> String {
        self.type_through(v, &mut BTreeSet::new())
    }

    fn type_through(&self, v: &str, seen: &mut BTreeSet<String>) -> String {
        if !seen.insert(v.to_owned()) {
            return "sym".to_owned();
        }
        let Some((ty, equals)) = self.types.get(v) else { return "sym".to_owned() };
        if let Some(ty) = ty {
            return ty.clone();
        }
        match equals.iter().find(|y| !seen.contains(*y)) {
            Some(y) => self.type_through(&y.clone(), seen),
            None => "sym".to_owned(),
        }
    }
}

/// Where a writing walk's literals go (`Lowerer::open`). A lowerer is copied (its seeds) with none.
#[derive(Default)]
struct Writing(Option<Sink>);

/// A term the walk writes: the builder's (`program_image::T`), its texts interned in the builder (`Builder::atom`), so
/// it borrows none.
type Tm = crate::code_rule_dsl::logic::program_image::T<'static>;

/// The name of variable `t`, where it is one.
fn tm_var<'b>(b: &'b crate::code_rule_dsl::logic::program_image::Builder<'static>, t: &Tm) -> Option<&'b str> {
    match t {
        Tm::VarAtom(a) => Some(b.text(*a)),
        Tm::Var(v) => Some(v),
        _ => None,
    }
}

/// The variables of `t`, into `out`.
fn tm_vars(b: &crate::code_rule_dsl::logic::program_image::Builder<'static>, t: &Tm, out: &mut BTreeSet<String>) {
    match t {
        Tm::Call(_, args) | Tm::CallAtom(_, args) => args.iter().for_each(|a| tm_vars(b, a, out)),
        t => {
            if let Some(v) = tm_var(b, t) {
                out.insert(v.to_owned());
            }
        }
    }
}

/// `t`'s function and arguments, where it is a call.
fn tm_call<'b, 't>(b: &'b crate::code_rule_dsl::logic::program_image::Builder<'static>, t: &'t Tm) -> Option<(&'b str, &'t [Tm])>
where
    't: 'b,
{
    match t {
        Tm::CallAtom(f, args) => Some((b.text(*f), args)),
        Tm::Call(f, args) => Some((f, args)),
        _ => None,
    }
}

/// `t` with each variable of `vars` the empty value (`UNSET`).
fn tm_unset(b: &crate::code_rule_dsl::logic::program_image::Builder<'static>, t: &mut Tm, vars: &BTreeSet<String>) {
    match t {
        Tm::Call(_, args) | Tm::CallAtom(_, args) => args.iter_mut().for_each(|a| tm_unset(b, a, vars)),
        _ => {
            if tm_var(b, t).is_some_and(|v| vars.contains(v)) {
                *t = Tm::Int(UNSET);
            }
        }
    }
}

enum Sink {
    /// The rule open on the header, its variables `unset(x)` binds empty, and the negated test held back.
    /// (`None`: `unset(x)` written as it is, in a helper's rule.)
    Rule(crate::code_rule_dsl::logic::program_image::Open, Option<BTreeSet<String>>, Option<Tm>),
}

impl Clone for Writing {
    fn clone(&self) -> Self {
        assert!(self.0.is_none(), "a lowerer is copied with no rule open");
        Writing(None)
    }
}

#[derive(Clone, Default)]
struct Lowerer {
    /// The rules the walk writes onto its header, a text's version (`Written`, decision 0377 step 3).
    out: Written,
    /// The fresh names the clause's deciding walk made, in order, which its writing walks read again (decision 0276
    /// A3.3).
    log: Vec<Logged>,
    /// While a writing walk replays the clause: the next name of `log` it reads. Its rule writes then do nothing:
    /// the deciding walk wrote them.
    replay: Option<usize>,
    /// The rule a writing walk writes into (`emit`), its variables `unset(x)` binds empty (`unset_vars`), and the
    /// negated test held back until the next literal shows whether it merges with it (`merge_negated_test`).
    open: Writing,
    /// Whether `emit` writes: off in the alternatives of a lowering other than the one it is told to write (`alt`).
    off: bool,
    /// While a helper's rules are written: what their literals say of their variables (`Scan`).
    scan: Option<Scan>,
    /// Its header (decision 0276 §3): a module's declarations, inputs, facts and fields as the walk states them, its
    /// rules then written onto it (`Written`); the scope's, seeded; the modules' linked so far.
    prog: crate::code_rule_dsl::logic::program_image::Builder<'static>,
    /// `.lattice` declarations: name → (base type, its `Lub` functor).
    lattices: BTreeMap<String, (String, String)>,
    /// Relations given as a kind set.
    sets: BTreeSet<String>,
    /// `.violation`s, by relation.
    violations: Vec<Violation>,
    next: usize,
    /// The literals beside the one being lowered, in its conjunction and those enclosing it: what binds an
    /// aggregate's shared variables (`aggregate`). Positions in the clause's tape (`reads`).
    siblings: Vec<LitAt>,
    /// The file of the clause being lowered, whose tape its literals are read off (`reads`).
    file: Option<std::sync::Arc<super::from_tape::RrFile>>,
    /// The clause's substitution sets: the variables standing for the terms its hoistings moved (`reads::Sub`).
    subs: Vec<reads::Sub>,
    /// The relations the clause being lowered writes: a context leaves their atoms out where it can (`context`).
    heads: BTreeSet<String>,
    /// The variables of the clause's heads: a derived atom over them alone filters the clause by its own columns
    /// (a demand), and a context may read it (`context`).
    head_vars: BTreeSet<String>,
    /// The clause's first body literal, where it is a positive atom: a translated helper's demand stands there
    /// (`demand_alt_8(p, N) :- demand_read_elsewhere(n, S), …`), and a context may read it (`context`).
    first_atom: Option<String>,
    /// Each derived relation's body relations, over every clause (`context`: a derived atom joins a context only
    /// where it does not depend on the clause's heads).
    deps: BTreeMap<String, BTreeSet<String>>,
    /// Seeded scope dependency map shared read-only across modules lowered in the same scope.
    seed_deps: Option<std::sync::Arc<BTreeMap<String, BTreeSet<String>>>>,
    /// Seeded scope natives shared read-only across modules lowered in the same scope.
    seed_natives: Option<std::sync::Arc<BTreeMap<String, Native>>>,
    /// Seeded scope declarations and inputs shared read-only across modules lowered in the same scope so per-module
    /// lowering starts with an empty `Builder` instead of cloning and later unseeding hundreds of library declarations.
    seed_prog: Option<std::sync::Arc<SeedProg>>,
    /// Natives added by this module during lowering (mirrors `prog`'s own natives for O(log N) lookup).
    own_natives: BTreeMap<String, Native>,
    /// Dirty flags tracking whether this module wrote to each `.about` field in `prog` (so `unseed` skips untouched fields).
    dirty_kindsets: bool,
    dirty_lattice: bool,
    dirty_tapes: bool,
    dirty_column_types: bool,
    dirty_qualifiers: bool,
    /// A context for a `match_all` over a span (`aggregate`): made of the rule's literals, not inputs alone, so it
    /// binds the span where the rule does and `span_patterns` finds its containers (decision 0081).
    span_context: bool,
    /// A context for a request (`demand`: a guest to parse, a value to make): made of every literal beside it, own
    /// heads and derived relations included. A request's context is all that limits what is asked for, so the
    /// narrowing an ordinary context may take (inputs alone, which the rule joins with its own literals again)
    /// would ask for every row the inputs give: `type_ctx(r) :- type_ctx(s), str_node(s), parsed(s, …)` asked to
    /// parse every string of a file.
    request_context: bool,
    /// Whether the clause being lowered binds a variable named `top` (`path_part(d, top)`); otherwise `top` is a
    /// lattice's top value (`v != top`), as the translated programs write it.
    top_is_var: bool,
    /// The later-relation each first-of-a-group relation's rule is read without (decision 0515, `first::Firsts`).
    without: BTreeMap<String, String>,
    /// Whether `docof` is declared over `loc`s, as `core.rerail` declares it: an input that spans have rows in
    /// (decision 0046), not the projection of `node`.
    docof_of_locs: bool,
    /// The relations declared `must, may`, and the rules a `must` or `may` head wrote (by index).
    three: BTreeSet<String>,
    modal: BTreeMap<usize, String>,
    /// The relations the program derives (rules or facts): core.rerail's names among them are the program's own.
    derived: BTreeSet<String>,
    /// The demand relations the text declares itself (O101): a printed program (`rr::print`) carries the demands
    /// it was lowered with, so reading it back makes none again.
    printed_demands: BTreeSet<String>,
    /// The helpers the walk declared that a walk may merge, in the order made: each name, its stem and its rules'
    /// count then. Their content names them at the walk's end (`content_names`).
    once: Vec<(String, String, usize)>,
    /// The names `fresh` made in the walk, by stem and number, which the walk's end renames (`name_helpers`).
    made: Vec<(String, usize)>,
    /// The module's helpers, by the names its walk's end gave them (decision 0639 §4): by content or by module, so a
    /// link unites them by name, whatever was linked before.
    named: Vec<String>,
    /// The declarations its clauses' lowering makes for them (decision 0639 §4, a module's interface): `tape`,
    /// `rx_span`, a kind set of one kind, a demand's or the file system's request. The module keeps each as its own
    /// though its scope's lowering made it too (`unseed`), so its image is the same against its scope's headers alone.
    uses: BTreeSet<String>,
    /// How many of its inputs, first in `prog.inputs`, its `.input` statements state: the rest are those its clauses'
    /// lowering added. Linking keeps every module's stated inputs before the added ones, as one lowering of them all
    /// would order them.
    stated: usize,
    /// The rules linked as versions so far (`link`), which `prog` does not hold: a `must` or `may` rule's place.
    appended: usize,
    /// The fields the walk's declarations edit (`decl`), kept here until the walk ends (`state_decl_fields`).
    decl_fields: DeclFields,
}

/// The header's fields a walk's declarations edit (`Lowerer::decl`): each read off the header at its first edit, edited
/// here, and stated on it once the walk ends (`Lowerer::state_decl_fields`). Read and stated again for each declaration
/// (each column of one), the whole field was decoded and encoded again every time: 3,932 of the lowering's 4,409
/// samples on the 50-file data layer. Nothing reads them on the header during the walk, and each edit is a set's insert
/// or a map's (the last one stands), so the fields stated are those the edits one at a time made.
#[derive(Clone, Default)]
struct DeclFields {
    qualifiers: Option<BTreeMap<String, BTreeSet<String>>>,
    tapes: Option<BTreeMap<String, BTreeSet<usize>>>,
    column_types: Option<BTreeMap<String, BTreeMap<usize, String>>>,
    lattice: Option<BTreeMap<String, LatticeDecl>>,
}

impl DeclFields {
    fn qualifiers(&mut self, prog: &crate::code_rule_dsl::logic::program_image::Builder<'static>) -> &mut BTreeMap<String, BTreeSet<String>> {
        self.qualifiers.get_or_insert_with(|| prog.qualifiers())
    }
    fn tapes(&mut self, prog: &crate::code_rule_dsl::logic::program_image::Builder<'static>) -> &mut BTreeMap<String, BTreeSet<usize>> {
        self.tapes.get_or_insert_with(|| prog.tapes())
    }
    fn column_types(&mut self, prog: &crate::code_rule_dsl::logic::program_image::Builder<'static>) -> &mut BTreeMap<String, BTreeMap<usize, String>> {
        self.column_types.get_or_insert_with(|| prog.column_types())
    }
    fn lattice(&mut self, prog: &crate::code_rule_dsl::logic::program_image::Builder<'static>) -> &mut BTreeMap<String, LatticeDecl> {
        self.lattice.get_or_insert_with(|| prog.lattice())
    }
}

/// The lowerer's edits of its header (`Lowerer::prog`), on the builder through the fields API (decision 0276 §3): a
/// field read, changed and stated again.
trait Header: ProgramFields {
    /// Declares `rel` with these columns (names and types), replacing a declaration it had.
    fn declare_cols<C: AsRef<str>, T: AsRef<str>>(&mut self, rel: &str, cols: impl IntoIterator<Item = (C, T)>);
    /// Field `read` reads, changed by `f` and stated again as `field` makes it.
    fn edit<X>(&mut self, read: impl FnOnce(&Self) -> X, field: for<'a> fn(&'a X) -> Field<'a>, f: impl FnOnce(&mut X));
    fn push_setting(&mut self, key: String, text: String) {
        self.edit(|b| ProgramFields::settings(b), |s| Field::Settings(s), |s| s.push((key, text)));
    }
    fn set_engine_version(&mut self, quoted: String, ver: &engine_version::Version) {
        self.edit(|b| ProgramFields::settings(b), |s| Field::Settings(s), |s| {
            if let Some(slot) = s.iter_mut().find(|(k, _)| k == "engine") {
                if engine_version::parse_setting(&slot.1).is_ok_and(|(_, prev)| *ver > prev) {
                    slot.1 = quoted;
                }
            } else {
                s.push(("engine".to_owned(), quoted));
            }
        });
    }
    fn set_native(&mut self, rel: &str, native: Native) {
        self.edit(|b| ProgramFields::natives(b), |n| Field::Natives(n), |n| {
            n.insert(rel.to_owned(), native);
        });
    }
    fn set_kindset(&mut self, rel: &str, kinds: Vec<String>) {
        self.edit(|b| ProgramFields::kindsets(b), |k| Field::Kindsets(k), |k| {
            k.insert(rel.to_owned(), kinds);
        });
    }
}

impl Header for crate::code_rule_dsl::logic::program_image::Builder<'static> {
    fn declare_cols<C: AsRef<str>, T: AsRef<str>>(&mut self, rel: &str, cols: impl IntoIterator<Item = (C, T)>) {
        let cols: Vec<(C, T)> = cols.into_iter().collect();
        let pairs: Vec<(&str, &str)> = cols.iter().map(|(c, t)| (c.as_ref(), t.as_ref())).collect();
        self.fields().declare(rel, &pairs);
    }
    fn edit<X>(&mut self, read: impl FnOnce(&Self) -> X, field: for<'a> fn(&'a X) -> Field<'a>, f: impl FnOnce(&mut X)) {
        let mut x = read(self);
        f(&mut x);
        self.fields().set_field(field(&x));
    }
}

/// The rules the walk writes onto the lowerer's header (`Lowerer::prog`), through its open-rule writer
/// (`Builder::open_rule`, decision 0276 A3).
#[derive(Clone, Default)]
pub struct Written {
    /// How many rules it wrote: a `must` or `may` head's rules are known by their place (`modal`).
    n: usize,
    /// The hashes of the rules written once (`Builder::close_rule_once`): a demand is written once (`demand`,
    /// `world_demand`).
    seen: std::collections::HashSet<u64>,
    /// The first rule the builder refused.
    error: Option<String>,
}

impl Written {
    /// Ends rule `o` open on `b`; once, when `once` (left out when a rule of its hash was written once before).
    fn close(&mut self, b: &mut crate::code_rule_dsl::logic::program_image::Builder<'static>, o: crate::code_rule_dsl::logic::program_image::Open, once: bool) {
        let closed = if once { b.close_rule_once(o, &mut self.seen) } else { b.close_rule(o).map(Some) };
        match closed {
            Ok(Some(_)) => self.n += 1,
            Ok(None) => {}
            Err(e) => {
                self.error.get_or_insert(e);
            }
        }
    }

    /// The version written: `b`, the lowerer's header with the rules written onto it.
    fn version(self, b: crate::code_rule_dsl::logic::program_image::Builder<'static>) -> Result<std::sync::Arc<crate::code_rule_dsl::logic::program_image::Version>, Error> {
        if let Some(e) = self.error {
            return Err(Error::Syntax(e));
        }
        b.base_version().map_err(Error::Syntax)
    }
}

/// Writes `b` onto `out`, its length first.
fn put_bytes(out: &mut Vec<u8>, b: &[u8]) {
    out.extend_from_slice(&(b.len() as u32).to_le_bytes());
    out.extend_from_slice(b);
}

/// Rule `r`'s template (decision 0276 A3.4) written onto `out`: its nodes, the head's relation left out and each
/// variable by its slot (its first appearance's order), each relation named as `named` says. Each node is its kind,
/// its size and its value, the value length-prefixed (decision 0639, Collisions 3), so no two templates write the same
/// bytes (`template_nodes` reads them back).
fn template_into(v: &crate::code_rule_dsl::logic::program_image::Version, r: crate::code_rule_dsl::logic::program_image::RuleRef<'_>, named: &dyn Fn(&str) -> String, out: &mut Vec<u8>) {
    use crate::code_rule_dsl::logic::program_image::kind;
    let im = r.image();
    let nodes = r.nodes();
    for n in nodes.start + 1..nodes.end {
        let (kd, size, val) = im.node(n);
        out.push(kd);
        out.extend_from_slice(&size.to_le_bytes());
        match kd & kind::MASK {
            kind::ATOM if n == nodes.start + 1 => put_bytes(out, &[]),
            kind::ATOM => put_bytes(out, named(v.rel_name(r.rel_of(val))).as_bytes()),
            kind::NEAREST => put_bytes(out, named(v.text(r.atom_of(val))).as_bytes()),
            kind::INT if kd & kind::BIG != 0 => put_bytes(out, &im.big(val).to_le_bytes()),
            _ if kind::val_is_atom(kd) => put_bytes(out, v.text(r.atom_of(val)).as_bytes()),
            _ => put_bytes(out, &val.to_le_bytes()),
        }
    }
}

/// Rule `r`'s template (`template_into`), each relation by its own name.
pub fn template_bytes(v: &crate::code_rule_dsl::logic::program_image::Version, r: crate::code_rule_dsl::logic::program_image::RuleRef<'_>) -> Vec<u8> {
    let mut out = Vec::new();
    template_into(v, r, &|x: &str| x.to_owned(), &mut out);
    out
}

/// A template's nodes read back from its bytes (`template_into`): each node's kind, size and value; `None` where the
/// bytes are no template's.
pub fn template_nodes(mut b: &[u8]) -> Option<Vec<(u8, u32, Vec<u8>)>> {
    let mut out = Vec::new();
    while let Some((&kd, rest)) = b.split_first() {
        let size = u32::from_le_bytes(rest.get(..4)?.try_into().ok()?);
        let len = u32::from_le_bytes(rest.get(4..8)?.try_into().ok()?) as usize;
        out.push((kd, size, rest.get(8..8 + len)?.to_vec()));
        b = &rest[8 + len..];
    }
    Some(out)
}

/// The relations rule `r`'s body reads, as `template_into` reads them (atoms and `nearest` sets).
fn rule_reads(v: &crate::code_rule_dsl::logic::program_image::Version, r: crate::code_rule_dsl::logic::program_image::RuleRef<'_>) -> Vec<String> {
    use crate::code_rule_dsl::logic::program_image::kind;
    let im = r.image();
    let nodes = r.nodes();
    let mut out = Vec::new();
    for n in nodes.start + 2..nodes.end {
        let (kd, _, val) = im.node(n);
        match kd & kind::MASK {
            kind::ATOM => out.push(v.rel_name(r.rel_of(val)).to_owned()),
            kind::NEAREST => out.push(v.text(r.atom_of(val)).to_owned()),
            _ => {}
        }
    }
    out
}

/// A header row's bytes (`content_names`): its relation, then each cell tagged by its kind, each symbol named as
/// `named` says.
fn row_bytes(rel: &str, row: &[Value], named: &dyn Fn(&str) -> String) -> Vec<u8> {
    let mut b = Vec::new();
    put_bytes(&mut b, rel.as_bytes());
    for cell in row {
        match cell {
            Value::Str(s) => {
                b.push(b's');
                put_bytes(&mut b, named(s.as_str()).as_bytes());
            }
            Value::Int(i) => {
                b.push(b'i');
                b.extend_from_slice(&i.to_le_bytes());
            }
            other => {
                b.push(b'b');
                put_bytes(&mut b, format!("{other:?}").as_bytes());
            }
        }
    }
    b
}

/// The stem of the helper `name` starts with, as the walk's end names helpers (decision 0639 §4): `rr_h_{stem}_{32 hex}`
/// by its content, `rr_m_{stem}_{32 hex}` by its module; what follows the digest (a reader's ask, `_by_…`) is not the
/// helper's. `None` where `name` starts with no helper's name.
pub fn helper_stem(name: &str) -> Option<&str> {
    let rest = name.strip_prefix("rr_h_").or_else(|| name.strip_prefix("rr_m_"))?;
    let hex = |d: &str| d.len() == 32 && d.bytes().all(|b| b.is_ascii_hexdigit());
    rest.match_indices('_').map(|(j, _)| j).find(|&j| j > 0 && rest.get(j + 1..j + 33).is_some_and(hex) && rest[j + 33..].chars().next().is_none_or(|c| c == '_')).map(|j| &rest[..j])
}

/// Whether `name` holds a helper of one of `stems` (`helper_stem`) anywhere: a policy's copy (`p3_rr_h_ctx_…`) or a
/// relation made of it.
pub fn holds_helper(name: &str, stems: &[&str]) -> bool {
    name.match_indices("rr_").any(|(i, _)| helper_stem(&name[i..]).is_some_and(|s| stems.contains(&s)))
}

/// The first 128 bits of `bytes`' SHA-256, in hex: a helper's name's digest (decision 0639, Collisions 1).
fn name_digest(bytes: &[u8]) -> String {
    use sha2::Digest;
    rerail_prof::code_rule_dsl::prof::lower_hex(&sha2::Sha256::digest(bytes)[..16])
}

/// A module's own digest, as its walk wrote it: its rules (each head and template), its declarations, its header's
/// rows, its inputs, outputs and facts. What names the helpers no walk merges (`content_names`): two modules' walks
/// give them one name only where the modules are one.
fn module_digest(v: &crate::code_rule_dsl::logic::program_image::Version, about: &crate::code_rule_dsl::logic::program_facts::Facts) -> Vec<u8> {
    use crate::code_rule_dsl::logic::program_image::fields::ProgramFields as F;
    let mut b = Vec::new();
    for r in v.rules() {
        put_bytes(&mut b, v.rel_name(r.head().rel()).as_bytes());
        put_bytes(&mut b, &template_bytes(v, r));
    }
    for rel in F::declared_names(v) {
        put_bytes(&mut b, rel.as_bytes());
        for (c, t) in F::columns_of(v, &rel).unwrap_or_default() {
            put_bytes(&mut b, c.as_bytes());
            put_bytes(&mut b, t.as_bytes());
        }
    }
    let same = |x: &str| x.to_owned();
    for (rel, rows) in about {
        for row in rows {
            put_bytes(&mut b, &row_bytes(rel, row, &same));
        }
    }
    for rel in F::fact_names(v) {
        for row in F::fact_rows(v, &rel) {
            put_bytes(&mut b, &row_bytes(&rel, &row, &same));
        }
    }
    put_bytes(&mut b, F::input_names(v).join(",").as_bytes());
    put_bytes(&mut b, F::output_names(v).join(",").as_bytes());
    b
}

/// The names a module's walk gives its helpers at its end (decision 0639 §4), for each helper `made` lists that `v`
/// declares (`rr_{stem}{n}`):
/// - a helper the walk may merge (`once`) is named by its content, `rr_h_{stem}_{128 bits}`: a SHA-256 of its `once`
///   stem (an aggregate's names its readers' heads), its column types, its rules' templates (sorted), every header
///   row that names it (a qualifier, a tape column, a native, a layout, an answer, …), its facts, and whether it is an
///   input or an output; each helper it reads named by its own name, itself `@self`;
/// - any other helper, which no walk merges and a later pass may rewrite for its reader, is named by its module
///   (`module_digest`) and its name there, `rr_m_{stem}_{128 bits}`; so are helpers that read each other in a cycle
///   of more than one (returned in the second list).
///
/// Helpers of one content name are one. Their keys' bytes are compared, so a digest's collision is an error.
pub fn content_names(v: &crate::code_rule_dsl::logic::program_image::Version, made: &[(String, usize)], once: &[(String, String, usize)]) -> Result<(BTreeMap<String, String>, Vec<Vec<String>>), Error> {
    use crate::code_rule_dsl::logic::program_image::fields::ProgramFields as F;
    let stem_of: BTreeMap<String, String> = made.iter().map(|(s, n)| (format!("rr_{s}{n}"), s.clone())).filter(|(h, _)| v.declares(h)).collect();
    if stem_of.is_empty() {
        return Ok((BTreeMap::new(), Vec::new()));
    }
    let mut rules_of: BTreeMap<String, Vec<crate::code_rule_dsl::logic::program_image::RuleRef<'_>>> = stem_of.keys().map(|h| (h.clone(), Vec::new())).collect();
    for r in v.rules() {
        if let Some(rs) = rules_of.get_mut(v.rel_name(r.head().rel())) {
            rs.push(r);
        }
    }
    let reads: BTreeMap<String, BTreeSet<String>> = rules_of.iter().map(|(h, rs)| (h.clone(), rs.iter().flat_map(|&r| rule_reads(v, r)).filter(|x| stem_of.contains_key(x)).collect())).collect();
    // Tarjan: each cycle after every cycle it reads.
    struct T<'a> { reads: &'a BTreeMap<String, BTreeSet<String>>, index: BTreeMap<String, usize>, low: BTreeMap<String, usize>, stack: Vec<String>, on: BTreeSet<String>, out: Vec<Vec<String>> }
    fn visit(t: &mut T<'_>, h: &str) {
        let i = t.index.len();
        t.index.insert(h.to_owned(), i);
        t.low.insert(h.to_owned(), i);
        t.stack.push(h.to_owned());
        t.on.insert(h.to_owned());
        for x in t.reads[h].clone() {
            if !t.index.contains_key(&x) {
                visit(t, &x);
                let l = t.low[&x].min(t.low[h]);
                t.low.insert(h.to_owned(), l);
            } else if t.on.contains(&x) {
                let l = t.index[&x].min(t.low[h]);
                t.low.insert(h.to_owned(), l);
            }
        }
        if t.low[h] == t.index[h] {
            let mut c = Vec::new();
            loop {
                let x = t.stack.pop().expect("on the stack");
                t.on.remove(&x);
                let done = x == h;
                c.push(x);
                if done {
                    break;
                }
            }
            t.out.push(c);
        }
    }
    let mut t = T { reads: &reads, index: BTreeMap::new(), low: BTreeMap::new(), stack: Vec::new(), on: BTreeSet::new(), out: Vec::new() };
    for h in stem_of.keys() {
        if !t.index.contains_key(h) {
            visit(&mut t, h);
        }
    }
    // The header's rows, each under the helpers it names.
    let about = v.about_kept(&|r: &str| !r.starts_with("module_"));
    let mut rows_of: BTreeMap<&str, Vec<(&str, &[Value])>> = BTreeMap::new();
    for (rel, rows) in &about {
        for row in rows {
            let named: BTreeSet<&str> = row.iter().filter_map(|c| if let Value::Str(s) = c { stem_of.get_key_value(s.as_str()).map(|(h, _)| h.as_str()) } else { None }).collect();
            for h in named {
                rows_of.entry(h).or_default().push((rel.as_str(), &row[..]));
            }
        }
    }
    let (inputs, outputs): (BTreeSet<String>, BTreeSet<String>) = (F::input_names(v).into_iter().collect(), F::output_names(v).into_iter().collect());
    let salt = module_digest(v, &about);
    let once_stem: BTreeMap<&str, &str> = once.iter().map(|(n, s, _)| (n.as_str(), s.as_str())).collect();
    let mut names: BTreeMap<String, String> = BTreeMap::new();
    let mut keys: std::collections::HashMap<String, Vec<u8>> = std::collections::HashMap::new();
    let mut cycles = Vec::new();
    for c in t.out {
        let cyclic = c.len() > 1;
        if cyclic {
            cycles.push(c.clone());
        }
        for h in &c {
            let stem = &stem_of[h];
            // A helper that reads one named by its module is its module's too: its content is that module's.
            let of_module = reads[h].iter().any(|x| names.get(x).is_some_and(|n| n.starts_with("rr_m_")));
            let Some(once) = once_stem.get(h.as_str()).filter(|_| !cyclic && !of_module) else {
                let mut key = salt.clone();
                put_bytes(&mut key, h.as_bytes());
                names.insert(h.clone(), format!("rr_m_{stem}_{}", name_digest(&key)));
                continue;
            };
            // A helper named already by its name; one not yet (it reads this one, so it is named after it) by its stem,
            // as its walk's number is the lowering's counter, which another lowering of the same rules counts otherwise.
            let named = |r: &str| -> String {
                if r == h {
                    "@self".to_owned()
                } else if let Some(n) = names.get(r) {
                    n.clone()
                } else if let Some(stem) = stem_of.get(r) {
                    format!("@helper {stem}")
                } else {
                    r.to_owned()
                }
            };
            let mut key = Vec::new();
            put_bytes(&mut key, once.as_bytes());
            let cols = F::columns_of(v, h).unwrap_or_default();
            key.extend_from_slice(&(cols.len() as u32).to_le_bytes());
            for (_, ty) in &cols {
                put_bytes(&mut key, ty.as_bytes());
            }
            let mut parts: Vec<Vec<u8>> = rules_of[h].iter().map(|&r| {
                let mut t = Vec::new();
                template_into(v, r, &named, &mut t);
                t
            }).collect();
            parts.sort();
            key.extend_from_slice(&(parts.len() as u32).to_le_bytes());
            parts.iter().for_each(|t| put_bytes(&mut key, t));
            let mut rows: Vec<Vec<u8>> = rows_of.get(h.as_str()).map_or_else(Vec::new, |rs| rs.iter().map(|(rel, row)| row_bytes(rel, row, &named)).collect());
            rows.extend(F::fact_rows(v, h).iter().map(|row| row_bytes("@facts", row, &named)));
            rows.sort();
            key.extend_from_slice(&(rows.len() as u32).to_le_bytes());
            rows.iter().for_each(|r| put_bytes(&mut key, r));
            key.extend_from_slice(&[u8::from(inputs.contains(h)), u8::from(outputs.contains(h))]);
            let name = format!("rr_h_{stem}_{}", name_digest(&key));
            match keys.get(&name) {
                Some(k) if *k != key => return Err(Error::Syntax(format!("two helpers of other contents are both named {name}: a digest's collision (decision 0639, Collisions 1)"))),
                Some(_) => {}
                None => {
                    keys.insert(name.clone(), key);
                }
            }
            names.insert(h.clone(), name);
        }
    }
    Ok((names, cycles))
}

/// Spike of decision 0639: each rule of `v` by its head's name and its template's digest, every relation by its name.
pub fn rule_digests(v: &crate::code_rule_dsl::logic::program_image::Version) -> BTreeSet<(String, [u8; 32])> {
    use sha2::Digest;
    v.rules().map(|r| (v.rel_name(r.head().rel()).to_owned(), sha2::Sha256::digest(template_bytes(v, r)).into())).collect()
}

/// The relations of the tool calls a run is given (`docs/rule-syntax/tool-calls.md`), core.rerail's: `tool_call(call,
/// tool)` and `tool_input(call, key, value)`. A run's `toolCalls` option is their rows (`corpus::added`).
pub const TOOL_CALLS: [&str; 2] = ["tool_call", "tool_input"];

/// `.scope tool_calls`: the policy reads the tool calls a run is given ([`TOOL_CALLS`]) and no file, and its findings
/// are at a call.
pub fn reads_tool_calls(settings: &[(String, String)]) -> bool {
    settings.iter().any(|(k, t)| k == "scope" && t.trim() == "tool_calls")
}

/// Whether a `.violation`'s `at` is a node; a line, a match, a token and a tool call's id (a symbol, in a `.scope tool_calls`
/// policy: `findings::tool_call_findings`) are not, and anything else is no `at`.
fn at_is_node(name: &str, at: &str) -> Result<bool, Error> {
    match at {
        "node" => Ok(true),
        "line" | "match" | "token" | "place" | "span" | "loc" | "symbol" => Ok(false),
        _ => Err(Error::Syntax(format!(".violation {name}: `at` is a node, a line, a match, a token, a place or a tool call (symbol), not a {at}"))),
    }
}

/// The globs a program's `.scope` settings select documents by: (within, out), `dirs` and `include` within, `exclude`
/// and `tests false` out. `None` for no scope and for `.scope given` (the files are a caller's, a test's, not found
/// by walking a repository). `report dirs`, `text` and `embedded` say where findings land and how files are read, not
/// which; an `option("…")` entry's value is a policy option's, not known here.
pub fn scope_globs(settings: &[(String, String)]) -> Option<(Vec<String>, Vec<String>)> {
    if settings.iter().any(|(k, t)| k == "scope" && t.trim() == "given") {
        return None;
    }
    let (mut within, mut out) = (Vec::new(), Vec::new());
    for (_, text) in settings.iter().filter(|(k, _)| k == "scope") {
        // The setting's tokens: comments are not in them.
        let Ok(tokens) = rerail_rr_syntax::syntax::tokens(text) else { continue };
        let tokens: Vec<&rerail_rr_syntax::syntax::Tok> = tokens.iter().map(|t| &t.0).collect();
        let words: Vec<&str> = tokens.iter().filter_map(|t| if let rerail_rr_syntax::syntax::Tok::Id(w) = t { Some(*w) } else { None }).collect();
        // `report dirs` and `text` say where findings land and how files are read, not which.
        if words.first().is_some_and(|w| matches!(*w, "report" | "text" | "embedded")) {
            continue;
        }
        let mut word = "";
        for (k, t) in tokens.iter().enumerate() {
            match t {
                // `option("…")`: an entry from a policy option, kept by name until the run's options are known
                // (`front::OPTION_GLOB`); the form before it (`dirs`, `include`, `exclude`) stays the word.
                rerail_rr_syntax::syntax::Tok::Id(w) if *w == "option" && matches!(tokens.get(k + 1), Some(rerail_rr_syntax::syntax::Tok::P("("))) => {
                    if let Some(rerail_rr_syntax::syntax::Tok::Str(name)) = tokens.get(k + 2) {
                        let entry = format!("{}{word}:{name}", crate::code_rule_dsl::logic::front::OPTION_GLOB);
                        match word {
                            "dirs" | "include" => within.push(entry),
                            "exclude" => out.push(entry),
                            _ => {}
                        }
                    }
                }
                rerail_rr_syntax::syntax::Tok::Id(_) if matches!(tokens.get(k + 1), Some(rerail_rr_syntax::syntax::Tok::P("("))) => word = "",
                rerail_rr_syntax::syntax::Tok::Id(w) => {
                    if *w == "false" && word == "tests" {
                        out.extend(["test/**", "**/test/**", "tests/**", "**/tests/**"].map(str::to_owned));
                    }
                    word = w;
                }
                rerail_rr_syntax::syntax::Tok::Str(g) if !matches!(tokens.get(k.wrapping_sub(1)), Some(rerail_rr_syntax::syntax::Tok::P("("))) => match word {
                    "dirs" => within.push(format!("{}/**", g.trim_end_matches('/'))),
                    "include" => within.push(g.to_string()),
                    "exclude" => out.push(g.to_string()),
                    _ => {}
                },
                _ => {}
            }
        }
    }
    if within.is_empty() && out.is_empty() {
        return None;
    }
    Some((within, out))
}

/// The globs a `.scope <form> "…", …` setting lists, for a form that is not about which documents are read (`text`,
/// `report dirs`).
fn scope_list(settings: &[(String, String)], form: &[&str]) -> Vec<String> {
    let mut found = Vec::new();
    for (_, text) in settings.iter().filter(|(k, _)| k == "scope") {
        let Ok(tokens) = rerail_rr_syntax::syntax::tokens(text) else { continue };
        let words: Vec<&str> = tokens.iter().take(form.len()).filter_map(|t| if let rerail_rr_syntax::syntax::Tok::Id(w) = &t.0 { Some(*w) } else { None }).collect();
        if words != form {
            continue;
        }
        found.extend(tokens.iter().filter_map(|t| if let rerail_rr_syntax::syntax::Tok::Str(g) = &t.0 { Some(g.to_string()) } else { None }));
    }
    found
}

/// `.scope text "**/*.md", …`: documents read as text only (`Field::TextGlobs`).
pub fn scope_text_globs(settings: &[(String, String)]) -> Vec<String> {
    scope_list(settings, &["text"])
}

/// `.scope report dirs "api", …`: where findings may land, as globs; facts still come from the whole scope.
fn scope_report_globs(settings: &[(String, String)]) -> Vec<String> {
    scope_list(settings, &["report", "dirs"]).into_iter().map(|d| format!("{}/**", d.trim_end_matches('/'))).collect()
}

/// A library linked for the programs that include it (`rr::lower_library`, decision 0089) keeps each kind set its files
/// declare as a relation: `kind_sets` drops a set no rule of the library reads as an atom, which holds of a whole
/// program but not of a library, whose includers may read it (`kind(p, k), keyed_kind(k)` in
/// react-no-access-state-in-setstate, beside `tsx/react-class.rerail`'s `inside(c, m, keyed_kind)`: "no such table:
/// main.keyed_kind" in the react pack). A program lowered in the library's scope reads the library's relation, so the
/// set is the library's again: declared, its kinds its facts. On the library's version (PR #508's 363b91c0b, t47).
pub fn keep_declared_kind_sets(v: &std::sync::Arc<crate::code_rule_dsl::logic::program_image::Version>, modules: &[Module]) -> Result<std::sync::Arc<crate::code_rule_dsl::logic::program_image::Version>, Error> {
    let sets = ProgramFields::kindsets(&**v);
    let add: Vec<(&String, &Vec<String>)> = sets
        .iter()
        .filter(|(set, _)| !v.declares(set) && modules.iter().any(|m| m.written.get(*set).is_some_and(|cols| cols.len() == 1)))
        .collect();
    if add.is_empty() {
        return Ok(std::sync::Arc::clone(v));
    }
    let mut b = crate::code_rule_dsl::logic::program_image::Builder::on(v);
    for (set, kinds) in add {
        FieldsMut::declare(&mut b.fields(), set, &[("k", "sym")]);
        let rows: Vec<List<Value>> = kinds.iter().map(|k| [Value::Str(k.as_str().into())].into()).collect();
        FieldsMut::set_facts(&mut b.fields(), set, &rows);
    }
    b.finish().map(|(v, _)| v).map_err(Error::Syntax)
}

/// A rule file lowered alone (decision 0246 §1): each clause rewritten to the core rules it lowers to, its
/// declarations, facts and settings, and what lowering's whole-program half reads of them (its `.violation`s, its
/// `must, may` relations and heads, its kind sets). What needs the whole program is `link`'s.
#[derive(Clone)]
pub struct Module {
    l: Lowerer,
    /// Its relations' column types as written (`tape_type`), for the modules that include it.
    written: BTreeMap<String, Vec<String>>,
    /// Whether its `docof` is over `loc`s, when it declares `docof`.
    docof: Option<bool>,
    /// The `.violation`s of its includes that its rules give a `@place` (`Lowerer::clause`).
    places: BTreeSet<String>,
    /// Its program, rules and header, as its walk wrote it (decision 0377 step 3) or its image holds it.
    version: std::sync::Arc<crate::code_rule_dsl::logic::program_image::Version>,
    /// The bound families it declares (`.pragma "bound-family"`), read off its version once: each scope that reaches
    /// it reads them (`seeds`).
    families: Vec<String>,
    /// What it gives each scope that reaches it (`Lowerer::seed`), read off its version lazily on first scope inclusion.
    given: std::sync::Arc<std::sync::OnceLock<Given>>,
}

impl Module {
    fn given(&self) -> &Given {
        self.given.get_or_init(|| Given::of(&self.l, &self.version))
    }
}

/// A module's header less its helpers (`Lowerer::made`): what it gives the scopes that reach it (`Lowerer::seed`).
#[derive(Clone)]
struct Given {
    decls: Vec<(String, Vec<(String, String)>)>,
    inputs: Vec<String>,
    natives: BTreeMap<String, Native>,
    kindsets: BTreeMap<String, Vec<String>>,
    lattice: BTreeMap<String, LatticeDecl>,
    tapes: BTreeMap<String, BTreeSet<usize>>,
    column_types: BTreeMap<String, BTreeMap<usize, String>>,
    qualifiers: BTreeMap<String, BTreeSet<String>>,
}

impl Given {
    /// Read off version `p` of a module whose lowerer is `l`.
    fn of(l: &Lowerer, p: &crate::code_rule_dsl::logic::program_image::Version) -> Given {
        use crate::code_rule_dsl::logic::program_image::fields::ProgramFields as F;
        let helpers: BTreeSet<&String> = l.named.iter().collect();
        let decls = F::declared_names(p)
            .into_iter()
            .filter(|r| !helpers.contains(r))
            .map(|rel| {
                let cols = F::columns_of(p, &rel).unwrap_or_default();
                (rel, cols)
            })
            .collect();
        let inputs = F::input_names(p).into_iter().filter(|r| !helpers.contains(r)).collect();
        // A helper is the module's own, numbered by its walk: an includer's helper of the same name is another, whose
        // qualifiers `unseed` would take for the include's (`misc-seen`'s `rr_cover4` lost its `no_inline` to
        // `version`'s).
        let qualifiers = F::qualifiers(p).into_iter().filter(|(r, _)| !helpers.contains(r)).collect();
        Given { decls, inputs, natives: F::natives(p), kindsets: F::kindsets(p), lattice: F::lattice(p), tapes: F::tapes(p), column_types: F::column_types(p), qualifiers }
    }
}

/// `statements` lowered as a module whose includes are `scope` (each module it reaches, once): its clauses read their
/// declarations, inputs, lattices, kind sets and natives, and the result holds only its own (`Module`).
/// Read-only snapshot of a scope's seeded declarations and inputs, shared via `Arc` by every module lowered in that scope.
struct SeedProg {
    decls: BTreeMap<String, Vec<(String, String)>>,
    inputs: BTreeSet<String>,
}

/// A scope seeded once (decision 0246 §2): a lowerer holding what a scope's modules give the modules lowered in it,
/// with what it took and the scope's tape types. Every program of a run in the same scope starts from a copy.
pub struct Seeds {
    l: Lowerer,
    /// Read-only seeded declarations and inputs shared via `Arc` across per-module lowerings in this scope.
    seed_prog: std::sync::Arc<SeedProg>,
    seeded: Seeded,
    given: BTreeMap<String, Vec<String>>,
    /// Seeded scope dependency map shared via `Arc` instead of deep-cloning `l.deps` per module.
    deps: std::sync::Arc<BTreeMap<String, BTreeSet<String>>>,
    /// Seeded scope natives shared via `Arc` for O(log N) lookups without seeding natives into `lower_prog`.
    natives: std::sync::Arc<BTreeMap<String, Native>>,
    /// Seeded scope kindsets, copied into a module only for kindsets the module actually uses.
    kindsets: BTreeMap<String, Vec<String>>,
    /// Seeded scope qualifiers cached once for `document_rules::check_in`.
    qualifiers: BTreeMap<String, BTreeSet<String>>,
    /// The demands the scope's modules stated.
    printed: BTreeSet<String>,
    /// The bound families the scope's modules declared (`.pragma "bound-family"`), for the module's readers.
    families: Vec<String>,
}

/// `scope`, seeded (`Seeds`).
pub fn seeds(scope: &[&Module]) -> Seeds {
    let _seeding = crate::code_rule_dsl::logic::profile::span(|| "seed a scope".to_owned());
    let mut l = Lowerer::default();
    let (seeded, seed_prog, natives, kindsets, qualifiers) = l.seed(scope);
    let deps = std::sync::Arc::new(std::mem::take(&mut l.deps));
    let mut given: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for m in scope {
        given.extend(m.written.iter().map(|(k, v)| (k.clone(), v.clone())));
    }
    let printed = scope.iter().flat_map(|m| m.l.printed_demands.iter().cloned()).collect();
    let families = scope.iter().flat_map(|m| m.families.iter().cloned()).collect();
    Seeds { l, seed_prog: std::sync::Arc::new(seed_prog), seeded, given, deps, natives: std::sync::Arc::new(natives), kindsets, qualifiers, printed, families }
}

/// `statements` lowered as a module of a scope seeded already (`seeds`), its rules written as a version in the walk
/// (decision 0377 step 3), which `link_seeded_parts` links without editing its rules and `rr::link_seeded_version`
/// appends onto its scope.
pub fn lower_module_seeded_written(statements: Statements, seeds: &Seeds) -> Result<Module, Error> {
    lower_module_seeded_written_with_edits(statements, seeds, &edits::EditRules::new())
}

/// `lower_module_seeded_written`, with library `.edit` rules `extra_edits` in scope for expanding fix clauses (`=> edits`).
pub fn lower_module_seeded_written_with_edits(statements: Statements, seeds: &Seeds, extra_edits: &edits::EditRules) -> Result<Module, Error> {
    // A group's first by an order, written as a self-join (decision 0515), is a lattice relation: the module is read
    // so (`first::Firsts`).
    let firsts = first::Firsts::of(&first::recognize(&statements));
    let typing = crate::code_rule_dsl::logic::profile::span(|| "type the tapes' terms".to_owned());
    let written: BTreeMap<String, Vec<String>> = statements
        .iter()
        .filter(|s| matches!(s.what(), Some(S::Decl(_))))
        .filter_map(|s| {
            let (t, n) = s.tape();
            let (name, cols, _) = t.decl(n).ok()?;
            let cols = firsts.columns(&name, cols)?;
            Some((name, cols.into_iter().map(|(_, t)| t).collect()))
        })
        .collect();
    super::tape_type::check_in(&statements, &seeds.given)?;
    super::place_type::check_in(&statements, &seeds.given)?;
    super::document_rules::check_in(&statements, &seeds.given, &seeds.qualifiers)?;
    drop(typing);
    let reading = crate::code_rule_dsl::logic::profile::span(|| "read the statements".to_owned());
    let declares_docof = statements.iter().any(|s| s.what() == Some(S::Decl("docof")));
    let mut l = Lowerer {
        lattices: seeds.l.lattices.clone(),
        three: seeds.l.three.clone(),
        violations: seeds.l.violations.clone(),
        docof_of_locs: seeds.l.docof_of_locs,
        seed_deps: Some(std::sync::Arc::clone(&seeds.deps)),
        seed_natives: Some(std::sync::Arc::clone(&seeds.natives)),
        seed_prog: Some(std::sync::Arc::clone(&seeds.seed_prog)),
        without: firsts.without.clone(),
        ..Lowerer::default()
    };
    let seeded = &seeds.seeded;
    let mut clauses = Vec::new();
    // `.shape` binds to the rule just before it (O-join-shape-directives): its heads, then each directive and its line.
    let mut last_heads: Option<Vec<String>> = None;
    let mut shapes: Vec<(crate::code_rule_dsl::logic::front::Shape, usize)> = Vec::new();
    // `.layout r …` (decision 0361): read once every declaration is, as `r`'s columns name its facts.
    let mut layouts: Vec<(String, usize)> = Vec::new();
    // `.engine "<semver>"`: optional per-file engine version; at most one per file, refused if newer than this engine.
    let mut seen_engine: std::collections::HashMap<*const super::from_tape::RrFile, usize> = std::collections::HashMap::new();
    // The facts its clauses state, by relation, stated on the header once read.
    let mut own_facts: BTreeMap<String, Vec<crate::code_rule_dsl::logic::front::List<Value>>> = BTreeMap::new();
    // Each statement is read off its node as the walk reaches it, and what it states written at once.
    for st in &statements {
        let line = st.line();
        let at = |e: Error| match e {
            Error::Syntax(m) => Error::Syntax(format!("line {line}: {m}")),
            e => e,
        };
        let (t, node) = st.tape();
        match st.read().map_err(at)? {
            S::Include(path) => return Err(Error::Syntax(format!("line {line}: #include {path:?} not resolved"))),
            S::Decl(_) => {
                let (name, cols, tail) = t.decl(node).map_err(at)?;
                let Some(cols) = firsts.columns(&name, cols) else { continue };
                l.decl(name, cols, &tail).map_err(at)?
            }
            S::Edit(_) | S::Functor(_) | S::Type(_) => {}
            // `.input r(IO=json, filename="…")`: r is an input whose rows come from that file (or artifact), kept
            // as the setting `input r(IO=…)` for the runner; without them r is empty.
            S::Io { .. } => {
                let (output, names, params) = t.io(node).map_err(at)?;
                for (name, text) in params {
                    l.prog.push_setting(if output { "output" } else { "input" }.to_owned(), format!("{name}({text})"));
                }
                for n in &names {
                    if output { l.prog.fields().add_output(n) } else { l.prog.fields().add_input(n) }
                }
            }
            S::Lattice(_) => {
                let (name, base, ops) = t.lattice(node).map_err(at)?;
                let lub = ops.iter().find(|(op, _)| op == "Lub").and_then(|&(_, v)| if t.is(v, super::tape::Kind::FunctorCall) { t.name(v, super::tape::Field::Function).ok() } else { None });
                let Some(lub) = lub else {
                    return Err(at(Error::Syntax(format!(".lattice {name} has no `Lub -> @f`"))));
                };
                l.lattices.insert(name, (ty(&base), lub));
            }
            S::Pragma => match t.pragma(node).map_err(at)?.as_slice() {
                // `.pragma "bound-family" "request complete member…"`: a finite request domain, and the evidence a
                // member's negation needs (`bound_family`).
                [key, family] if key == "bound-family" => {
                    bound_family::check_names(family).map_err(at)?;
                    l.prog.push_setting("pragma".to_owned(), format!("\"bound-family\" {}", quote(family)));
                }
                [magic, relations] if magic == "magic-transform" => {
                    l.prog.edit(|b| b.demand(), |d| Field::Demand(d), |d| d.extend(relations.split(',').map(str::trim).filter(|r| !r.is_empty()).map(str::to_owned)));
                }
                // `.pragma "cross-rounds" "k"` (decision 0056), refused: bounded cross-file rounds are retired: a program's cross-file part is one fixpoint (decisions 0065, 0276 §9).
                [key, _] if key == crate::code_rule_dsl::logic::front::PRAGMA => {
                    return Err(at(Error::Syntax(format!(".pragma \"{key}\": bounded cross-file rounds are retired: a program's cross-file part is one fixpoint (decisions 0065, 0276 §9)"))));
                }
                // `.pragma "cross-memo" "r s"` (decision 0076), refused: the cross-file memo is removed (decision 0450 §3).
                [key, _] if key == "cross-memo" => {
                    return Err(at(Error::Syntax(".pragma \"cross-memo\": the cross-file memo is removed (decision 0450 §3)".to_owned())));
                }
                words => return not_yet(format!(".pragma {words:?}")).map_err(at),
            },
            S::Policy => {
                let document = t.policy(node)?;
                l.prog.edit(|b| b.policies(), |p| Field::Policies(p), |p| p.push(document))
            }
            // A test is never the program's (decision 0130): testing mode splices its statements into a program of
            // its own (`rr::testing`).
            S::Test | S::Fixtures => {}
            S::Setting { key: "shape", text } => {
                let Some(heads) = &last_heads else { return Err(Error::Syntax(format!("line {line}: `.shape {text}` follows no rule"))) };
                for h in heads {
                    shapes.push((crate::code_rule_dsl::logic::front::Shape::parse(h, text).map_err(|m| Error::Syntax(format!("line {line}: {m}")))?, line));
                }
            }
            S::Setting { key: "layout", text } => layouts.push((text.to_owned(), line)),
            S::Setting { key: "engine", text } => {
                let (raw, ver) = engine_version::parse_setting(text).map_err(|m| at(Error::Syntax(m)))?;
                if let Some(prev) = seen_engine.insert(std::sync::Arc::as_ptr(st.file()), line) {
                    return Err(at(Error::Syntax(format!("a file states at most one `.engine` version (already set on line {prev})"))));
                }
                if let Some(warning) = engine_version::check(&raw, &ver).map_err(|m| at(Error::Syntax(m)))? {
                    eprintln!("rerail: warning: line {line}: {warning}");
                }
                l.prog.set_engine_version(quote(&raw), &ver);
            }
            S::Setting { key, text } => l.prog.push_setting(key.to_owned(), text.to_owned()),
            S::Violation(_) => {
                l.violation(&t, node).map_err(at)?
            }
            S::Clause => {
                if let [h] = st.heads().as_slice()
                    && firsts.dropped.contains(*h)
                {
                    // Its join shapes (`.shape` after it) are dropped with it.
                    last_heads = Some(Vec::new());
                    continue;
                }
                l.start_clause(st.file().clone());
                l.check_clause(node).map_err(at)?;
                let edits = st.has_edits();
                if !st.has_body() && !edits && let Some(rows) = l.facts_at(&l.heads_at(node)) {
                    for (rel, row) in rows {
                        own_facts.entry(rel).or_default().push(row.into());
                    }
                    last_heads = None;
                    continue;
                }
                last_heads = (!edits).then(|| st.heads().into_iter().map(str::to_owned).collect());
                clauses.push((st.clone(), edits, line));
            }
        }
    }
    // What the declarations edited, stated once (`DeclFields`).
    l.state_decl_fields();
    for (rel, rows) in own_facts {
        l.prog.fields().add_facts(&rel, &rows);
    }
    for (text, line) in layouts {
        let (rel, facts) = layout(|r| l.columns_of(r), &text).map_err(|m| Error::Syntax(format!("line {line}: `.layout {}`: {m}", text.trim())))?;
        l.prog.edit(ProgramFields::layouts, |x| Field::Layouts(x), |x| crate::code_rule_dsl::logic::front::add_layout(x.entry(rel).or_default(), facts));
    }
    drop(reading);
    let stated: BTreeSet<String> = l.prog.input_names().into_iter().filter(|r| !seeded.inputs.contains(r)).collect();
    let rules = crate::code_rule_dsl::logic::profile::span(|| "lower the rules".to_owned());
    l.derived = clauses.iter().flat_map(|(st, ..)| st.heads().into_iter().map(str::to_owned)).chain(l.prog.fact_names()).collect();
    let mut own_deps: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (st, ..) in &clauses {
        l.start_clause(st.file().clone());
        let mut body = st.tape().0.get(st.node(), super::tape::Field::Body).map_or_else(Vec::new, |b| l.body_at(b, 0));
        l.read_without(&st.heads(), &mut body);
        let mut rels = BTreeSet::new();
        l.lit_rels(&body, &mut rels);
        for h in st.heads() {
            own_deps.entry(h.to_owned()).or_default().extend(rels.iter().cloned());
        }
    }
    l.deps = own_deps;
    // The demands the text states (a printed program's): its own declarations, as read, and those its includes
    // stated. A demand an include's lowering made is not one: this module makes its own.
    l.printed_demands = DEMANDS.iter().chain(WORLD.iter().map(|(_, d)| d)).filter(|d| l.prog.declares(d) && !seeded.decls.contains(**d)).map(|d| (*d).to_owned()).collect();
    l.printed_demands.extend(seeds.printed.iter().cloned());
    let mut fix_clauses: Vec<(Stmt, usize)> = Vec::new();
    for (st, edits, line) in clauses {
        // A rule ending in `=> edits` defines a fix: its edits become rows of the fix's own relations (`fixes`).
        if edits {
            fix_clauses.push((st, line));
            continue;
        }
        l.clause(&st).map_err(|e| match e {
            Error::Syntax(m) => Error::Syntax(format!("line {line}: {m}")),
            e => e,
        })?;
    }
    if !fix_clauses.is_empty() {
        let mut edit_rules = extra_edits.clone();
        for (name, rules) in edits::rules_of_statements(statements.iter()) {
            edit_rules.entry(name).or_default().extend(rules);
        }
        let expanded = edits::expand_fix_clauses(&fix_clauses, &edit_rules);
        let types: fixes::Written = seeds.given.iter().chain(&written).map(|(rel, types)| (rel.as_str(), types.as_slice())).collect();
        l.fix_outputs(&expanded, &types);
    }
    for (shape, _) in &shapes {
        l.prog.edit(|b| b.shapes(), |s| Field::Shapes(s), |s| s.push(shape.clone()));
    }
    drop(rules);
    let places = l.unseed(seeded, &seeds.kindsets);
    // Stated `.input` relations stay first in their written order, even when a lowering-added input (`uses`) was also
    // present in `seeded.inputs` ahead of them; lowering-added inputs follow sorted so a link of modules orders them
    // as one lowering of them all (`append_fields`).
    let (mut own_inputs, mut added_inputs): (Vec<String>, Vec<String>) = l.prog.input_names().into_iter().partition(|r| stated.contains(r));
    l.stated = own_inputs.len();
    added_inputs.sort();
    own_inputs.extend(added_inputs);
    if own_inputs != l.prog.input_names() {
        l.prog.fields().set_inputs(&own_inputs);
    }
    l.seed_deps = None;
    l.seed_natives = None;
    l.own_natives.clear();
    let docof = declares_docof.then_some(l.docof_of_locs);
    // The module's header goes into its version with its rules: what the link and the modules that include it read.
    let version = std::mem::take(&mut l.out).version(std::mem::take(&mut l.prog))?;
    // A bound family's members (`.pragma "bound-family"`, its own and its includes'): each reader's request, and the
    // completeness a negated member needs.
    let version = bound_family::lower(&version, &seeds.families, &seeds.l.prog, &l.deps)?.unwrap_or(version);
    // Each `.shape` names what its rules read, in the version: a relation of their body, and the variables it waits
    // for.
    shapes_hold(&version, &shapes)?;
    let version = l.name_helpers(version)?;
    let families = bound_family::specs(&*version);
    Ok(Module { l, written, docof, places, version, families, given: std::sync::Arc::new(std::sync::OnceLock::new()) })
}

/// Each `.shape`'s rules, read in `version`, read its relation (and what it waits after), and have each variable it
/// waits for: else the directive's line and why.
fn shapes_hold(version: &crate::code_rule_dsl::logic::program_image::Version, shapes: &[(crate::code_rule_dsl::logic::front::Shape, usize)]) -> Result<(), Error> {
    use crate::code_rule_dsl::logic::front::ShapeWait;
    use crate::code_rule_dsl::logic::program_image::{RuleRef, Slot, kind};
    // A variable of a rule's body: a variable leaf after its head, or an aggregate's result.
    let in_body = |r: &RuleRef<'_>, v: &str| {
        let im = r.image();
        let head = r.head().node();
        (head + im.node(head).1..r.nodes().end).any(|n| {
            let (k, _, val) = im.node(n);
            matches!(k & kind::MASK, kind::VAR | kind::AGG) && version.text(r.var(Slot(val))) == v
        })
    };
    for (shape, line) in shapes {
        let rules: Vec<RuleRef<'_>> = version.rules().filter(|r| version.rel_name(r.head().rel()) == shape.head).collect();
        // A `nearest(n, a, set)` literal reads the relation preparation makes of it (`rr_nearest_<set>`), the name the
        // planner joins and EXPLAIN prints.
        let reads = |rel: &str| rules.iter().any(|r| r.body().any(|l| match l.view() {
            crate::code_rule_dsl::logic::program_image::Lit::Nearest { kindset, .. } => rel.strip_prefix(crate::code_rule_dsl::logic::front::NEAREST) == Some(version.text(kindset)),
            _ => l.atom().is_some_and(|a| version.rel_name(a.rel()) == rel),
        }));
        let missing = match &shape.wait {
            _ if !reads(&shape.lit) => Some(format!("no rule of `{}` reads `{}`", shape.head, shape.lit)),
            ShapeWait::After(a) if !reads(a) => Some(format!("no rule of `{}` reads `{a}`", shape.head)),
            ShapeWait::Bound(vars) => vars.iter().find(|v| !rules.iter().any(|r| in_body(r, v))).map(|v| format!("no rule of `{}` has the variable `{v}`", shape.head)),
            _ => None,
        };
        if let Some(why) = missing {
            return Err(Error::Syntax(format!("line {line}: `.shape {}`: {why}", shape.text)));
        }
    }
    Ok(())
}

/// A `.layout` line's relation and facts (decision 0361): the relation must be declared, and each fact names its
/// columns.
fn layout(columns_of: impl Fn(&str) -> Option<Vec<(String, String)>>, text: &str) -> Result<(String, Vec<crate::code_rule_dsl::logic::front::LayoutFact>), String> {
    let text = text.trim();
    let (rel, rest) = text.split_once(|c: char| c.is_whitespace()).unwrap_or((text, ""));
    let cols = columns_of(rel).ok_or_else(|| format!("`{rel}` is not declared"))?;
    let col = |w: &str| cols.iter().position(|(c, _)| c.as_str() == w).ok_or_else(|| format!("`{rel}` has no column `{w}`"));
    Ok((rel.to_owned(), crate::code_rule_dsl::logic::front::layout_facts(rest, &col)?))
}

/// A module of the modules `scope` reaches (each once), its rules written as a version in the walk: a library's
/// module (`rr::lower_library`).
pub fn lower_module_in_written(statements: Statements, scope: &[&Module]) -> Result<Module, Error> {
    lower_module_seeded_written(statements, &seeds(scope))
}

/// A module's parts as its image keeps them (decision 0246 §6): its program, and what lowering's whole-program half
/// and the modules that include it read of it, each as rows of names and numbers.
#[derive(Clone, Debug, Default)]
pub struct ModuleParts {
    /// Each `.violation`: name, arity, code (`name`, `column` with its index, or `constant` with its text), whether
    /// its `at` is a node, whether it has a place relation, its columns, its message and its tag column.
    pub violations: Vec<ViolationParts>,
    pub three: BTreeSet<String>,
    /// The rules a `must` or `may` head wrote, by index.
    pub modal: Vec<(usize, String)>,
    pub sets: BTreeSet<String>,
    /// `.lattice` declarations: name, base type, `Lub` functor.
    pub lattices: Vec<(String, String, String)>,
    /// Its helpers, by name (`Lowerer::named`).
    pub helpers: Vec<String>,
    /// How many of `prog.inputs`, first, its `.input` statements state.
    pub stated: usize,
    /// What each derived relation's rules read.
    pub deps: Vec<(String, String)>,
    /// Its relations' column types as written.
    pub written: Vec<(String, Vec<String>)>,
    pub docof: Option<bool>,
    pub places: BTreeSet<String>,
    /// The demands its text, or an include's, states (`Lowerer::printed_demands`).
    pub printed: BTreeSet<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViolationParts {
    pub name: String,
    pub arity: usize,
    pub code: (String, usize, String),
    pub node: bool,
    pub places: bool,
    pub columns: Vec<(String, String)>,
    pub message: String,
    pub tag: Option<usize>,
}

impl Module {
    /// Its parts, as its image keeps them.
    pub fn parts(&self) -> ModuleParts {
        let l = &self.l;
        ModuleParts {
            violations: l
                .violations
                .iter()
                .map(|v| ViolationParts {
                    name: v.name.clone(),
                    arity: v.arity,
                    code: match &v.code {
                        FindingCode::Name => ("name".to_owned(), 0, String::new()),
                        FindingCode::Column(i) => ("column".to_owned(), *i, String::new()),
                        FindingCode::Constant(c) => ("constant".to_owned(), 0, c.clone()),
                    },
                    node: v.node,
                    places: v.places,
                    columns: v.columns.clone(),
                    message: v.message.clone(),
                    tag: v.tag,
                })
                .collect(),
            three: l.three.clone(),
            modal: l.modal.iter().map(|(i, m)| (*i, m.clone())).collect(),
            sets: l.sets.clone(),
            lattices: l.lattices.iter().map(|(n, (b, f))| (n.clone(), b.clone(), f.clone())).collect(),
            helpers: l.named.clone(),
            stated: l.stated,
            deps: l.deps.iter().flat_map(|(r, reads)| reads.iter().map(move |x| (r.clone(), x.clone()))).collect(),
            written: self.written.iter().map(|(r, t)| (r.clone(), t.clone())).collect(),
            docof: self.docof,
            places: self.places.clone(),
            printed: l.printed_demands.clone(),
        }
    }

    /// Its program, rules and header (its image's).
    pub fn version(&self) -> &std::sync::Arc<crate::code_rule_dsl::logic::program_image::Version> {
        &self.version
    }

    /// The module its image's parts are, its program `version`.
    pub fn of_parts(p: ModuleParts, version: std::sync::Arc<crate::code_rule_dsl::logic::program_image::Version>) -> Result<Module, Error> {
        let mut l = Lowerer { three: p.three, sets: p.sets, named: p.helpers, stated: p.stated, printed_demands: p.printed, docof_of_locs: p.docof.unwrap_or(false), ..Lowerer::default() };
        // A finding declared `cross_file` is so in its program's qualifiers, which the image keeps (`decl`).
        let qualifiers = version.qualifiers();
        for v in p.violations {
            let cross = qualifiers.get(&v.name).is_some_and(|q| q.contains("cross_file"));
            let code = match v.code.0.as_str() {
                "name" => FindingCode::Name,
                "column" => FindingCode::Column(v.code.1),
                "constant" => FindingCode::Constant(v.code.2),
                other => return Err(Error::Syntax(format!("a module image's violation code {other:?}"))),
            };
            l.violations.push(Violation { name: v.name, arity: v.arity, code, node: v.node, places: v.places, columns: v.columns, message: v.message, tag: v.tag, cross });
        }
        l.modal = p.modal.into_iter().collect();
        l.lattices = p.lattices.into_iter().map(|(n, b, f)| (n, (b, f))).collect();
        for (r, x) in p.deps {
            l.deps.entry(r).or_default().insert(x);
        }
        let families = bound_family::specs(&*version);
        Ok(Module { l, written: p.written.into_iter().collect(), docof: p.docof, places: p.places, version, families, given: std::sync::Arc::new(std::sync::OnceLock::new()) })
    }
}

/// What `Lowerer::seed` took from a module's includes, which `Lowerer::unseed` takes out again.
#[derive(Clone)]
struct Seeded {
    decls: BTreeSet<String>,
    inputs: BTreeSet<String>,
    natives: BTreeSet<String>,
    kindsets: BTreeSet<String>,
    lattice: BTreeSet<String>,
    tapes: BTreeSet<String>,
    column_types: BTreeSet<String>,
    qualifiers: BTreeSet<String>,
    lattices: BTreeSet<String>,
    three: BTreeSet<String>,
    /// The includes' `.violation`s, first in `violations`, and whether each had a place relation already.
    violations: Vec<bool>,
}

impl Lowerer {
    /// Starts the clause at `node` of `file`: no substitution yet.
    pub(super) fn start_clause(&mut self, file: std::sync::Arc<super::from_tape::RrFile>) {
        self.file = Some(file);
        self.subs.clear();
        self.subs.push(reads::Sub::default());
    }

    /// A substitution set over `parent`'s.
    pub(super) fn new_sub(&mut self, parent: u32) -> u32 {
        self.subs.push(reads::Sub { parent, map: Default::default() });
        (self.subs.len() - 1) as u32
    }

    /// Variable `v` stands in place of node `n` under set `s`.
    pub(super) fn set_sub(&mut self, s: u32, n: u32, v: String) {
        self.subs[s as usize].map.insert(n, v);
    }
}

/// The lowering reads its clause under the substitutions its hoistings made.
impl Reads for Lowerer {
    /// The tape of the clause being lowered.
    fn tape(&self) -> super::from_tape::Tape<'_> {
        self.file.as_ref().expect("a clause being lowered").tape()
    }

    /// The variable standing in place of node `n` under set `s`.
    fn sub_of(&self, mut s: u32, n: u32) -> Option<&String> {
        loop {
            let sub = &self.subs[s as usize];
            if let Some(v) = sub.map.get(&n) {
                return Some(v);
            }
            if s == 0 {
                return None;
            }
            s = sub.parent;
        }
    }
}

impl Lowerer {
    /// The names a module's clauses read from its includes (`scope`): their declarations, inputs, natives, kind sets,
    /// lattices, `must, may` relations, `.violation`s and what each derived relation reads. Their helpers (`made`)
    /// are their own: a module numbers its own from one.
    ///
    /// Each module's header was read once (`Given`); the scope's natives, kind sets, lattice, tapes and qualifiers are
    /// gathered over its modules, in order, and each field stated once.
    fn seed(&mut self, scope: &[&Module]) -> (Seeded, SeedProg, BTreeMap<String, Native>, BTreeMap<String, Vec<String>>, BTreeMap<String, BTreeSet<String>>) {
        let mut seeded = Seeded { decls: BTreeSet::new(), inputs: BTreeSet::new(), natives: BTreeSet::new(), kindsets: BTreeSet::new(), lattice: BTreeSet::new(), tapes: BTreeSet::new(), column_types: BTreeSet::new(), qualifiers: BTreeSet::new(), lattices: BTreeSet::new(), three: BTreeSet::new(), violations: Vec::new() };
        let mut seed_decls: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
        let mut natives = BTreeMap::new();
        let mut kindsets = BTreeMap::new();
        let mut lattice = BTreeMap::new();
        let mut tapes: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
        let mut column_types: BTreeMap<String, BTreeMap<usize, String>> = BTreeMap::new();
        let mut qualifiers: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for m in scope {
            let g = m.given();
            for (rel, cols) in &g.decls {
                seeded.decls.insert(rel.clone());
                seed_decls.insert(rel.clone(), cols.clone());
                self.prog.declare_cols(rel, cols.iter().map(|(c, t)| (c.as_str(), t.as_str())));
            }
            for rel in &g.inputs {
                if seeded.inputs.insert(rel.clone()) {
                    self.prog.fields().add_input(rel);
                }
            }
            seeded.natives.extend(g.natives.keys().cloned());
            natives.extend(g.natives.iter().map(|(r, n)| (r.clone(), n.clone())));
            seeded.kindsets.extend(g.kindsets.keys().cloned());
            kindsets.extend(g.kindsets.iter().map(|(r, k)| (r.clone(), k.clone())));
            seeded.lattice.extend(g.lattice.keys().cloned());
            lattice.extend(g.lattice.iter().map(|(r, d)| (r.clone(), d.clone())));
            seeded.tapes.extend(g.tapes.keys().cloned());
            for (rel, cols) in &g.tapes {
                tapes.entry(rel.clone()).or_default().extend(cols.iter().copied());
            }
            seeded.column_types.extend(g.column_types.keys().cloned());
            for (rel, cols) in &g.column_types {
                column_types.entry(rel.clone()).or_default().extend(cols.iter().map(|(i, t)| (*i, t.clone())));
            }
            seeded.qualifiers.extend(g.qualifiers.keys().cloned());
            for (rel, qs) in &g.qualifiers {
                qualifiers.entry(rel.clone()).or_default().extend(qs.iter().cloned());
            }
            for (name, l) in &m.l.lattices {
                seeded.lattices.insert(name.clone());
                self.lattices.insert(name.clone(), l.clone());
            }
            seeded.three.extend(m.l.three.iter().cloned());
            self.three.extend(m.l.three.iter().cloned());
            for v in &m.l.violations {
                seeded.violations.push(v.places || m.places.contains(&v.name));
                let mut v = v.clone();
                v.places = *seeded.violations.last().expect("pushed");
                self.violations.push(v);
            }
            for (rel, reads) in &m.l.deps {
                self.deps.entry(rel.clone()).or_default().extend(reads.iter().cloned());
            }
            if let Some(d) = m.docof {
                self.docof_of_locs = d;
            }
        }
        let seed_prog = SeedProg { decls: seed_decls, inputs: seeded.inputs.clone() };
        if !natives.is_empty() {
            self.prog.edit(|b| b.natives(), |n| Field::Natives(n), |n| n.extend(natives.iter().map(|(r, v)| (r.clone(), v.clone()))));
        }
        if !kindsets.is_empty() {
            self.prog.edit(|b| b.kindsets(), |k| Field::Kindsets(k), |k| k.extend(kindsets.iter().map(|(r, v)| (r.clone(), v.clone()))));
        }
        if !lattice.is_empty() {
            self.prog.edit(|b| b.lattice(), |d| Field::Lattice(d), |d| d.extend(lattice));
        }
        if !tapes.is_empty() {
            self.prog.edit(|b| b.tapes(), |t| Field::Tapes(t), |t| tapes.into_iter().for_each(|(rel, cols)| t.entry(rel).or_default().extend(cols)));
        }
        if !column_types.is_empty() {
            self.prog.edit(|b| b.column_types(), |t| Field::ColumnTypes(t), |t| column_types.into_iter().for_each(|(rel, cols)| t.entry(rel).or_default().extend(cols)));
        }
        if !qualifiers.is_empty() {
            self.prog.edit(|b| b.qualifiers(), |q| Field::Qualifiers(q), |q| qualifiers.iter().for_each(|(rel, qs)| q.entry(rel.clone()).or_default().extend(qs.iter().cloned())));
        }
        (seeded, seed_prog, natives, kindsets, qualifiers)
    }

    fn declares(&self, rel: &str) -> bool {
        self.prog.declares(rel) || self.seed_prog.as_ref().is_some_and(|s| s.decls.contains_key(rel))
    }

    fn columns_of(&self, rel: &str) -> Option<Vec<(String, String)>> {
        self.prog.columns_of(rel).or_else(|| self.seed_prog.as_ref().and_then(|s| s.decls.get(rel).cloned()))
    }

    fn has_input(&self, rel: &str) -> bool {
        self.prog.has_input(rel) || self.seed_prog.as_ref().is_some_and(|s| s.inputs.contains(rel))
    }

    /// The module's own part: what `seed` took from its includes taken out. The includes' `.violation`s its rules
    /// gave a place to are returned.
    fn unseed(&mut self, seeded: &Seeded, seed_kindsets: &BTreeMap<String, Vec<String>>) -> BTreeSet<String> {
        let uses = std::mem::take(&mut self.uses);
        let seed_prog = self.seed_prog.take();
        let p = &mut self.prog;
        if let Some(sp) = seed_prog {
            // `p` only holds this module's own declarations/inputs (never cloned the scope's ~350 decls):
            // strip any seeded name that was written to `p` without being in `uses`, and materialize only `uses`.
            let own_decls = p.declared_names();
            for r in own_decls {
                if seeded.decls.contains(&r) && !uses.contains(&r) {
                    p.fields().undeclare(&r);
                }
            }
            if !seeded.inputs.is_empty() && !p.input_names().is_empty() {
                p.fields().retain_inputs(|r| !seeded.inputs.contains(r) || uses.contains(r));
            }
            for r in &uses {
                if !p.declares(r)
                    && let Some(cols) = sp.decls.get(r)
                {
                    p.declare_cols(r, cols.iter().map(|(c, t)| (c.as_str(), t.as_str())));
                }
                if sp.inputs.contains(r) && !p.has_input(r) {
                    p.fields().add_input(r);
                }
            }
        } else {
            for r in &seeded.decls {
                if !uses.contains(r) {
                    p.fields().undeclare(r);
                }
            }
            if !seeded.inputs.is_empty() {
                p.fields().retain_inputs(|r| !seeded.inputs.contains(r) || uses.contains(r));
            }
        }
        if self.own_natives.keys().any(|r| seeded.natives.contains(r)) {
            p.edit(|b| b.natives(), |n| Field::Natives(n), |n| n.retain(|r, _| !seeded.natives.contains(r)));
        }
        let used_seeded_ks: Vec<(&String, &Vec<String>)> = uses.iter().filter_map(|r| seed_kindsets.get(r).map(|k| (r, k))).collect();
        if self.dirty_kindsets || !used_seeded_ks.is_empty() {
            p.edit(|b| b.kindsets(), |k| Field::Kindsets(k), |k| {
                k.retain(|r, _| !seeded.kindsets.contains(r) || uses.contains(r));
                for (r, ks) in &used_seeded_ks {
                    k.entry((*r).clone()).or_insert_with(|| (*ks).clone());
                }
            });
        }
        if self.dirty_lattice {
            p.edit(|b| b.lattice(), |d| Field::Lattice(d), |d| d.retain(|r, _| !seeded.lattice.contains(r)));
        }
        if self.dirty_tapes {
            p.edit(|b| b.tapes(), |t| Field::Tapes(t), |t| t.retain(|r, _| !seeded.tapes.contains(r)));
        }
        if self.dirty_column_types {
            p.edit(|b| b.column_types(), |t| Field::ColumnTypes(t), |t| t.retain(|r, _| !seeded.column_types.contains(r)));
        }
        if self.dirty_qualifiers {
            p.edit(|b| b.qualifiers(), |q| Field::Qualifiers(q), |q| q.retain(|r, _| !seeded.qualifiers.contains(r)));
        }
        self.lattices.retain(|r, _| !seeded.lattices.contains(r));
        self.three.retain(|r| !seeded.three.contains(r));
        let given: Vec<Violation> = self.violations.drain(..seeded.violations.len()).collect();
        given.into_iter().zip(&seeded.violations).filter(|(v, had)| v.places && !**had).map(|(v, _)| v.name).collect()
    }

    /// Module `m` after the modules linked so far, what the lowerer knows of it added to theirs. A helper's name is its
    /// content or its module's (decision 0639 §4), so the link decides no name: a helper of a name linked before is
    /// that one, and the module's rules and declaration of it are left out. The module as the union keeps it is
    /// returned (`LinkedPart`): its version, uncopied, with the rules it keeps.
    fn link(&mut self, m: Module) -> Result<LinkedPart, Error> {
        let Module { l: m, docof, places, version: v, .. } = m;
        let mut merged: Vec<(String, String, usize)> = Vec::new();
        for h in m.named {
            if self.prog.declares(&h) {
                let k = v.rules().filter(|r| v.rel_name(r.head().rel()) == h).count();
                merged.push((h.clone(), h, k));
            } else {
                self.named.push(h);
            }
        }
        let at = self.appended;
        self.modal.extend(moved_past(&v, &merged, m.modal).into_iter().map(|(i, s)| (i + at, s)));
        for v in self.violations.iter_mut().filter(|v| places.contains(&v.name)) {
            v.places = true;
        }
        self.violations.extend(m.violations);
        self.three.extend(m.three);
        self.sets.extend(m.sets);
        self.lattices.extend(m.lattices);
        if let Some(d) = docof {
            self.docof_of_locs = d;
        }
        let gone: BTreeSet<&str> = merged.iter().map(|(n, _, _)| n.as_str()).collect();
        let mut keep: Vec<(u32, u32)> = Vec::new();
        for r in v.rules().filter(|r| !gone.contains(v.rel_name(r.head().rel()))) {
            let k = r.id().0;
            match keep.last_mut() {
                Some((_, end)) if *end == k => *end = k + 1,
                _ => keep.push((k, k + 1)),
            }
        }
        self.appended += keep.iter().map(|(s, e)| (e - s) as usize).sum::<usize>();
        Ok(LinkedPart { version: v, keep, merged: merged.into_iter().map(|(n, _, _)| n).collect(), stated: m.stated })
    }
}

/// A module as a link keeps it (`Lowerer::link`): its version as its walk or image holds it, the ranges of its rule
/// ids the union keeps (a merged helper's left out), the helpers it merged into an earlier module's, and the count
/// of its inputs stated first (`append_fields`).
pub struct LinkedPart {
    pub version: std::sync::Arc<crate::code_rule_dsl::logic::program_image::Version>,
    pub keep: Vec<(u32, u32)>,
    pub merged: Vec<String>,
    pub stated: usize,
}

/// Each atom and relation of `v` in `b`'s ids, interned there: a union's part's map (decision 0639 §4).
pub fn intern_names(b: &mut crate::code_rule_dsl::logic::program_image::Builder<'_>, v: &crate::code_rule_dsl::logic::program_image::Version) -> crate::code_rule_dsl::logic::program_image::IdMap {
    use crate::code_rule_dsl::logic::program_image::{AtomId, RelId};
    let atoms = (0..v.atom_end()).map(|a| b.atom(v.text(AtomId(a))).0).collect();
    let rels = (0..v.rel_end()).map(|r| b.rel(v.rel_name(RelId(r))).0).collect();
    crate::code_rule_dsl::logic::program_image::IdMap { atoms, rels }
}

/// Part `part`'s fields added to `a`'s, the union's so far (`append_fields`), each helper it merged declared as the
/// earlier module declared it (a helper named by content is declared with its first reader's column names).
pub fn append_part_fields(a: &mut (impl crate::code_rule_dsl::logic::program_image::fields::FieldsMut + ?Sized), part: &LinkedPart, stated: &mut usize) {
    let kept: Vec<(String, Vec<(String, String)>)> = part.merged.iter().filter_map(|h| Some((h.clone(), a.columns_of(h)?))).collect();
    append_fields(a, &*part.version, stated, part.stated);
    for (h, cols) in kept {
        let pairs: Vec<(&str, &str)> = cols.iter().map(|(c, t)| (c.as_str(), t.as_str())).collect();
        a.declare(&h, &pairs);
    }
}

/// `part` added to the union `header` names (decision 0639 §4): its names interned in the header, its fields appended
/// (`append_part_fields`; the first part's copied whole, as its image holds them), and the part with its map.
pub fn union_part(header: &mut crate::code_rule_dsl::logic::program_image::Builder<'_>, part: LinkedPart, stated: &mut usize, first: bool) -> Result<std::sync::Arc<crate::code_rule_dsl::logic::program_image::UnionPart>, Error> {
    let map = intern_names(header, &part.version);
    if first {
        header.fields().copy_fields(&part.version, &|r: &str| !r.starts_with("module_"));
    } else {
        append_part_fields(&mut header.fields(), &part, stated);
    }
    crate::code_rule_dsl::logic::program_image::UnionPart::new(part.version, part.keep, map).map(std::sync::Arc::new).map_err(Error::Syntax)
}

/// The `must`/`may` rules' places (`modal`, by index in `v`) once the rules of the helpers `merged` names are left out
/// (`relinked`, each helper's every rule).
fn moved_past(v: &crate::code_rule_dsl::logic::program_image::Version, merged: &[(String, String, usize)], modal: BTreeMap<usize, String>) -> BTreeMap<usize, String> {
    if merged.is_empty() || modal.is_empty() {
        return modal;
    }
    let gone: BTreeSet<&str> = merged.iter().map(|(n, _, _)| n.as_str()).collect();
    let dropped: Vec<usize> = v.rules().enumerate().filter(|(_, r)| gone.contains(v.rel_name(r.head().rel()))).map(|(i, _)| i).collect();
    modal.into_iter().map(|(i, s)| (i - dropped.partition_point(|&d| d < i), s)).collect()
}

/// The names of the named groups (`(?<name>…)`) in `text`.
fn regex_groups(text: &str) -> BTreeSet<String> {
    text.match_indices("(?<").filter_map(|(at, _)| {
        let rest = &text[at + 3..];
        let end = rest.find('>')?;
        let name = &rest[..end];
        (!name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_')).then(|| name.to_owned())
    }).collect()
}

/// A module's program, from version `v`, as `Lowerer::link` leaves it: each relation renamed by `rename`, then the
/// first `k` rules of each helper `merged` into another (`(name, made, k)`, in order) and its declaration dropped and
/// the helper read as that one; its header renamed the same (`renamed_fields`). No rule is decoded.
pub fn relinked(v: &crate::code_rule_dsl::logic::program_image::Version, rename: &std::collections::HashMap<String, String>, merged: &[(String, String, usize)]) -> Result<std::sync::Arc<crate::code_rule_dsl::logic::program_image::Version>, Error> {
    use crate::code_rule_dsl::logic::program_image::{AtomId, AtomRef, Builder, Rewrite, Slot};
    let into: std::collections::HashMap<&str, &str> = merged.iter().map(|(n, m, _)| (n.as_str(), m.as_str())).collect();
    let to = |rel: &str| -> Option<String> {
        let renamed = rename.get(rel).map(String::as_str);
        let r = renamed.unwrap_or(rel);
        into.get(r).map(|m| (*m).to_owned()).or_else(|| renamed.map(str::to_owned))
    };
    struct Renamed<'a, F: Fn(&str) -> Option<String>> {
        v: &'a crate::code_rule_dsl::logic::program_image::Version,
        to: &'a F,
        vars: BTreeMap<Slot, AtomId>,
    }
    impl<F: Fn(&str) -> Option<String>> Rewrite for Renamed<'_, F> {
        fn atom_as(&mut self, a: AtomRef<'_>) -> Option<(String, bool, bool)> {
            (self.to)(self.v.rel_name(a.rel())).map(|r| (r, a.neg(), a.gated()))
        }
        fn head_as(&mut self, a: AtomRef<'_>) -> Option<String> {
            (self.to)(self.v.rel_name(a.rel()))
        }
        fn kindset(&mut self, set: AtomId) -> Option<String> {
            (self.to)(self.v.text(set))
        }
        fn var(&mut self, s: Slot) -> Option<AtomId> {
            self.vars.get(&s).copied()
        }
    }
    let mut left: std::collections::HashMap<&str, usize> = merged.iter().map(|(n, _, k)| (n.as_str(), *k)).collect();
    let mut b = Builder::base();
    let edits = !rename.is_empty() || !merged.is_empty();
    for r in v.rules() {
        let head = v.rel_name(r.head().rel());
        let renamed = rename.get(head).map(String::as_str).unwrap_or(head);
        if let Some(k) = left.get_mut(renamed)
            && *k > 0
        {
            *k -= 1;
            continue;
        }
        if !edits {
            b.copy(v, r);
            continue;
        }
        // A variable named as a renamed relation is renamed too, as `rename_relations` renames it. A helper named by
        // its content names its rules' other variables by their places: helpers of one content name are one, and so
        // one text, whichever module's spelling the link keeps (decision 0639 §4). A variable a regex's named group
        // binds (`(?<c>…)`) keeps its name, the group's, which its content holds: `match` binds it by that name.
        let content = to(head).is_some_and(|h| h.starts_with("rr_h_"));
        let groups: BTreeSet<String> = if content { regex_groups(&String::from_utf8_lossy(&template_bytes(v, r))) } else { BTreeSet::new() };
        let mut vars = BTreeMap::new();
        for (i, a) in r.vars().enumerate() {
            if let Some(new) = to(v.text(a)) {
                vars.insert(Slot(i as u32), b.atom(&new));
            } else if content && !groups.contains(v.text(a)) {
                vars.insert(Slot(i as u32), b.atom(&format!("rr_v{i}")));
            }
        }
        let mut rw = Renamed { v, to: &to, vars };
        b.rewrite(v, r, &mut rw).finish().map_err(Error::Syntax)?;
    }
    if edits {
        renamed_fields(&mut b, v, &to, rename, &into);
    } else {
        b.fields().copy_fields(v, &|r: &str| !r.starts_with("module_"));
    }
    b.base_version().map_err(Error::Syntax)
}

/// A version of no header and no rules (what `relinked` reads of no module).
fn empty_version() -> Result<std::sync::Arc<crate::code_rule_dsl::logic::program_image::Version>, Error> {
    let b = crate::code_rule_dsl::logic::program_image::Builder::base();
    b.base_version().map_err(Error::Syntax)
}

/// A library's modules linked (decision 0639 §4): their union, a version over their images that copies no rule
/// (`Version::Union`), and what the lowerer knows of them all (`whole_front`), for the lowering's tail on it
/// (`rr::lower_library`).
pub struct LinkedVersions {
    pub version: std::sync::Arc<crate::code_rule_dsl::logic::program_image::Version>,
    pub lowered: Lowered,
}

/// A library's modules linked (decision 0639 §4): the union's header (a base of no rules: every name of every part,
/// and the fields the link states), its parts, and what the lowerer knows of them, so a program's own module is
/// linked onto it (`with`) and nothing of the library is linked again. `rr` keeps one per set of module keys.
#[derive(Clone)]
pub struct LinkedLibrary {
    header: std::sync::Arc<crate::code_rule_dsl::logic::program_image::Version>,
    state: LinkState,
    /// The library's union alone, made at its first link: a program's link is a union on it (`Version::union_on`),
    /// so what is kept of the library (its analyses) is found from every program linked from it.
    union: std::sync::OnceLock<std::sync::Arc<crate::code_rule_dsl::logic::program_image::Version>>,
}

/// What a link knows as it adds modules: the lowerer (the first module's, the rest linked into it), the parts, the
/// count of the header's inputs stated first, each module's version, and each helper's module by its name (the union
/// keeps one, whose rules every module that names it must give).
#[derive(Clone, Default)]
struct LinkState {
    l: Lowerer,
    parts: Vec<std::sync::Arc<crate::code_rule_dsl::logic::program_image::UnionPart>>,
    header_stated: usize,
    linked: Vec<std::sync::Arc<crate::code_rule_dsl::logic::program_image::Version>>,
    home: std::collections::HashMap<String, usize>,
}

impl LinkState {
    /// Module `m` linked after the parts so far, its names and fields added to `header`.
    fn add(&mut self, header: &mut crate::code_rule_dsl::logic::program_image::Builder<'_>, m: Module) -> Result<(), Error> {
        if self.parts.is_empty() {
            // The first module: its lowerer is the link's, its fields the header's as its image holds them.
            let Module { mut l, version: v, .. } = m;
            self.parts.push(union_part(header, LinkedPart { version: std::sync::Arc::clone(&v), keep: vec![(0, v.rule_end())], merged: Vec::new(), stated: l.stated }, &mut 0, true)?);
            let mut stated = 0;
            append_fields(&mut l.prog.fields(), &*v, &mut stated, l.stated);
            l.stated = stated;
            l.appended = v.size();
            self.header_stated = stated;
            self.home = l.named.iter().map(|h| (h.clone(), 0)).collect();
            self.linked = vec![v];
            self.l = l;
            return Ok(());
        }
        for h in &m.l.named {
            match self.home.get(h) {
                Some(&k) if helper_rules(&self.linked[k], h) != helper_rules(&m.version, h) => {
                    return Err(Error::Syntax(format!("helper_conflict: {h} is two helpers, its rules differ between two modules (decision 0639 §4)")));
                }
                Some(_) => {}
                None => {
                    self.home.insert(h.clone(), self.linked.len());
                }
            }
        }
        link_conflict(&self.l.prog.fields(), &*m.version)?;
        self.linked.push(std::sync::Arc::clone(&m.version));
        let part = self.l.link(m)?;
        append_part_fields(&mut self.l.prog.fields(), &part, &mut self.l.stated);
        self.parts.push(union_part(header, part, &mut self.header_stated, false)?);
        Ok(())
    }
}

/// `modules` linked as a library (`LinkedLibrary`), in order.
pub fn link_library(modules: Vec<Module>) -> Result<LinkedLibrary, Error> {
    let mut header = crate::code_rule_dsl::logic::program_image::Builder::base();
    let mut state = LinkState::default();
    for m in modules {
        state.add(&mut header, m)?;
    }
    Ok(LinkedLibrary { header: header.base_version().map_err(Error::Syntax)?, state, union: std::sync::OnceLock::new() })
}

impl LinkedLibrary {
    /// The library's union, and `own` linked after its modules (a program's own module): its header an overlay of the
    /// library's with the module's names and fields, so only its own are interned and stated, and no rule is copied.
    /// With a module, the union is one on the library's own (`Version::union_on`).
    pub fn with(&self, own: Option<Module>) -> Result<LinkedVersions, Error> {
        use crate::code_rule_dsl::logic::program_image::Version;
        let mut state = self.state.clone();
        let Some(m) = own else {
            let lowered = whole_front(state.l)?;
            return Ok(LinkedVersions { version: self.union()?, lowered });
        };
        let header = {
            let mut b = crate::code_rule_dsl::logic::program_image::Builder::on(&self.header);
            state.add(&mut b, m)?;
            b.finish_overlay().map_err(Error::Syntax)?
        };
        let lowered = whole_front(state.l)?;
        let version = match self.state.parts.is_empty() {
            true => Version::union(header, state.parts),
            false => Version::union_on(&self.union()?, header, state.parts),
        }
        .map_err(Error::Syntax)?;
        Ok(LinkedVersions { version, lowered })
    }

    /// The library's union alone (an empty version for a library of no module), made once.
    fn union(&self) -> Result<std::sync::Arc<crate::code_rule_dsl::logic::program_image::Version>, Error> {
        if let Some(u) = self.union.get() {
            return Ok(std::sync::Arc::clone(u));
        }
        let made = match self.state.parts.is_empty() {
            true => empty_version()?,
            false => crate::code_rule_dsl::logic::program_image::Version::union(std::sync::Arc::clone(&self.header), self.state.parts.clone()).map_err(Error::Syntax)?,
        };
        Ok(std::sync::Arc::clone(self.union.get_or_init(|| made)))
    }
}

/// Module `m` with its helper `from` named `to`, its rules and its fields renamed (`relinked`): a test's way to build
/// two modules whose helpers of one name differ (decision 0639 T8).
#[cfg(any(test, feature = "test-hooks"))]
pub fn with_helper_renamed(mut m: Module, from: &str, to: &str) -> Result<Module, Error> {
    let rename = std::collections::HashMap::from([(from.to_owned(), to.to_owned())]);
    m.version = relinked(&m.version, &rename, &[])?;
    for h in m.l.named.iter_mut().filter(|h| *h == from) {
        *h = to.to_owned();
    }
    Ok(m)
}

/// The names module `m`'s walk gave its helpers (decision 0639 §4).
pub fn helper_names(m: &Module) -> &[String] {
    &m.l.named
}

/// Helper `h`'s rules in `v`, each as its template (`template_bytes`), sorted: what a helper of its name is.
fn helper_rules(v: &crate::code_rule_dsl::logic::program_image::Version, h: &str) -> Vec<Vec<u8>> {
    let mut rules: Vec<Vec<u8>> = v.rules().filter(|r| v.rel_name(r.head().rel()) == h).map(|r| template_bytes(v, r)).collect();
    rules.sort();
    rules
}

/// The union's conflicts (decision 0639 §4's `link_conflict`): a relation module `b` declares with other column types,
/// makes natively or gives a kind set, which the modules linked before it (`a`) give otherwise. No library has one (E7), and a link
/// has no order to decide one by, so it is an error.
pub fn link_conflict(a: &(impl crate::code_rule_dsl::logic::program_image::fields::ProgramFields + ?Sized), b: &(impl crate::code_rule_dsl::logic::program_image::fields::ProgramFields + ?Sized)) -> Result<(), Error> {
    let clash = |what: &str, rel: &str| Err(Error::Syntax(format!("link_conflict: two modules give {rel} two {what} (decision 0639 §4)")));
    for rel in b.declared_names() {
        // A declaration is its columns' types: a helper named by content is declared with its first reader's names.
        let types = |cols: Option<Vec<(String, String)>>| cols.map(|cols| cols.into_iter().map(|(_, t)| t).collect::<Vec<_>>());
        if a.declares(&rel) && types(a.columns_of(&rel)) != types(b.columns_of(&rel)) {
            return clash("declarations", &rel);
        }
    }
    let theirs = a.natives();
    for (rel, n) in b.natives() {
        if theirs.get(&rel).is_some_and(|m| *m != n) {
            return clash("natives", &rel);
        }
    }
    let theirs = a.kindsets();
    for (rel, k) in b.kindsets() {
        if theirs.get(&rel).is_some_and(|m| *m != k) {
            return clash("kind sets", &rel);
        }
    }
    Ok(())
}

/// A module's fields (`Lowerer::link`), `b`'s, added to `a`'s, the modules' linked so far: a version's edit's or a
/// tree's. A declaration, a lattice, a kind set, a native or an answer of `b` replaces `a`'s; facts, qualifiers and
/// tape columns add to `a`'s; the inputs `b` states first (`b_stated`) go after the `stated` `a` states first, the rest
/// (those a lowering added) last, by name; each list keeps its first.
pub fn append_fields(a: &mut (impl crate::code_rule_dsl::logic::program_image::fields::FieldsMut + ?Sized), b: &(impl crate::code_rule_dsl::logic::program_image::fields::ProgramFields + ?Sized), stated: &mut usize, b_stated: usize) {
    use crate::code_rule_dsl::logic::program_facts::Field;
    for rel in b.declared_names() {
        let cols = b.columns_of(&rel).unwrap_or_default();
        let pairs: Vec<(&str, &str)> = cols.iter().map(|(c, t)| (c.as_str(), t.as_str())).collect();
        a.declare(&rel, &pairs);
    }
    let more = b.nullary();
    if !more.is_empty() {
        let mut all = a.nullary();
        all.extend(more);
        a.set_field(Field::Nullary(&all));
    }
    let more = b.lattice();
    if !more.is_empty() {
        let mut all = a.lattice();
        all.extend(more);
        a.set_field(Field::Lattice(&all));
    }
    for rel in b.fact_names() {
        let rows = b.fact_rows(&rel);
        if rows.is_empty() {
            if !a.states_facts(&rel) {
                a.set_facts(&rel, &[]);
            }
        } else {
            a.add_facts(&rel, &rows);
        }
    }
    let mut inputs = a.input_names();
    let was = inputs.len();
    for (k, rel) in b.input_names().into_iter().enumerate() {
        if inputs.contains(&rel) {
            continue;
        }
        if k < b_stated {
            inputs.insert(*stated, rel);
            *stated += 1;
        } else {
            inputs.push(rel);
        }
    }
    let at = (*stated).min(inputs.len());
    if inputs.len() != was || inputs[at..].windows(2).any(|w| w[0] > w[1]) {
        inputs[at..].sort();
        a.set_inputs(&inputs);
    }
    for rel in b.output_names() {
        a.add_output(&rel);
    }
    let more = b.demand();
    if !more.is_empty() {
        let mut all = a.demand();
        let n = all.len();
        for rel in more {
            if !all.contains(&rel) {
                all.push(rel);
            }
        }
        if all.len() != n {
            a.set_field(Field::Demand(&all));
        }
    }
    let more = b.kindsets();
    if !more.is_empty() {
        let mut all = a.kindsets();
        all.extend(more);
        a.set_field(Field::Kindsets(&all));
    }
    let more = b.demand_dropped();
    if !more.is_empty() {
        let mut all = a.demand_dropped();
        all.extend(more);
        a.set_field(Field::DemandDropped(&all));
    }
    let more = b.gates();
    if !more.is_empty() {
        let mut all = a.gates();
        all.extend(more);
        a.set_field(Field::Gates(&all));
    }
    let more = b.policies();
    if !more.is_empty() {
        let mut all = a.policies();
        all.extend(more);
        a.set_field(Field::Policies(&all));
    }
    let more = b.settings();
    if !more.is_empty() {
        let mut all = a.settings();
        for entry in more {
            if entry.0 == "form" && all.contains(&entry) {
                continue;
            }
            if entry.0 == "engine"
                && let Some(slot) = all.iter_mut().find(|(k, _)| k == "engine")
            {
                if let (Ok((_, prev)), Ok((_, next))) = (
                    engine_version::parse_setting(&slot.1),
                    engine_version::parse_setting(&entry.1),
                ) && next > prev
                {
                    slot.1 = entry.1;
                }
                continue;
            }
            all.push(entry);
        }
        a.set_field(Field::Settings(&all));
    }
    let more = b.natives();
    if !more.is_empty() {
        let mut all = a.natives();
        all.extend(more);
        a.set_field(Field::Natives(&all));
    }
    let more = b.rx_spans();
    if !more.is_empty() {
        let mut all = a.rx_spans();
        all.extend(more);
        a.set_field(Field::RxSpans(&all));
    }
    let more = b.ast_patterns();
    if !more.is_empty() {
        let mut all = a.ast_patterns();
        all.extend(more);
        a.set_field(Field::AstPatterns(&all));
    }
    let more = b.answers();
    if !more.is_empty() {
        let mut all = a.answers();
        all.extend(more);
        a.set_field(Field::Answers(&all));
    }
    let more = b.qualifiers();
    if !more.is_empty() {
        let mut all = a.qualifiers();
        for (rel, q) in more {
            all.entry(rel).or_default().extend(q);
        }
        a.set_field(Field::Qualifiers(&all));
    }
    let more = b.tapes();
    if !more.is_empty() {
        let mut all = a.tapes();
        for (rel, cols) in more {
            all.entry(rel).or_default().extend(cols);
        }
        a.set_field(Field::Tapes(&all));
    }
    let more = b.column_types();
    if !more.is_empty() {
        let mut all = a.column_types();
        for (rel, cols) in more {
            all.entry(rel).or_default().extend(cols);
        }
        a.set_field(Field::ColumnTypes(&all));
    }
    let more = b.shapes();
    if !more.is_empty() {
        let mut all = a.shapes();
        all.extend(more);
        a.set_field(Field::Shapes(&all));
    }
    // Its relations' layouts (decision 0361).
    let more = b.layouts();
    if !more.is_empty() {
        let mut all = a.layouts();
        for (rel, facts) in more {
            crate::code_rule_dsl::logic::front::add_layout(all.entry(rel).or_default(), facts);
        }
        a.set_field(Field::Layouts(&all));
    }
}

/// A name's place in a helper's columns: its text, a helper's (`rr_<stem><n>`) as its stem and number.
fn helper_order(v: &str) -> (&str, u64) {
    if let Some(rest) = v.strip_prefix(RESERVED) {
        let digits = rest.len() - rest.trim_end_matches(|c: char| c.is_ascii_digit()).len();
        if digits > 0 && digits < rest.len() && let Ok(n) = rest[rest.len() - digits..].parse::<u64>() {
            return (&v[..v.len() - digits], n);
        }
    }
    (v, 0)
}

/// Version `v`'s header stated on `b`, each relation named as `to` says (`relinked`'s renames, then merges), the
/// helpers merged into another (`into`'s, by their names after `rename`) declared no more: its declarations and their columns, facts, inputs,
/// outputs, and the fields that name relations (lattices, kind sets, qualifiers, tape columns, natives and what they
/// read, nullary relations, demands, shapes); its other `.about` rows as they are.
fn renamed_fields(b: &mut crate::code_rule_dsl::logic::program_image::Builder<'_>, v: &crate::code_rule_dsl::logic::program_image::Version, to: &dyn Fn(&str) -> Option<String>, rename: &std::collections::HashMap<String, String>, into: &std::collections::HashMap<&str, &str>) {
    use crate::code_rule_dsl::logic::program_facts::Field;
    use crate::code_rule_dsl::logic::program_image::fields::{FieldsMut, ProgramFields as F};
    let to = |r: &str| to(r).unwrap_or_else(|| r.to_owned());
    b.fields().set_about(&v.about_kept(&|r: &str| !r.starts_with("module_")));
    for rel in F::declared_names(v) {
        if into.contains_key(rename.get(&rel).map_or(rel.as_str(), String::as_str)) {
            continue;
        }
        // A helper named by its content names its columns by their places, so it is declared alike wherever it was
        // lowered (decision 0639 §4: its key holds its columns' types alone, and two modules name them their ways).
        let content = to(&rel).starts_with("rr_h_");
        let cols: Vec<(String, String)> = F::columns_of(v, &rel).unwrap_or_default().into_iter().enumerate().map(|(i, (c, t))| (if content { format!("rr_c{i}") } else { to(&c) }, t)).collect();
        let pairs: Vec<(&str, &str)> = cols.iter().map(|(c, t)| (c.as_str(), t.as_str())).collect();
        FieldsMut::declare(&mut b.fields(), &to(&rel), &pairs);
    }
    for rel in F::fact_names(v) {
        b.fields().set_facts(&to(&rel), &F::fact_rows(v, &rel));
    }
    let names = |l: Vec<String>| -> Vec<String> { l.iter().map(|r| to(r)).collect() };
    b.fields().set_inputs(&names(F::input_names(v)));
    b.fields().set_outputs(&names(F::output_names(v)));
    fn keyed<X>(m: BTreeMap<String, X>, to: &dyn Fn(&str) -> String) -> BTreeMap<String, X> {
        m.into_iter().map(|(k, x)| (to(&k), x)).collect()
    }
    b.fields().set_field(Field::Lattice(&keyed(F::lattice(v), &to)));
    b.fields().set_field(Field::Kindsets(&keyed(F::kindsets(v), &to)));
    b.fields().set_field(Field::Qualifiers(&keyed(F::qualifiers(v), &to)));
    b.fields().set_field(Field::Tapes(&keyed(F::tapes(v), &to)));
    b.fields().set_field(Field::ColumnTypes(&keyed(F::column_types(v), &to)));
    let natives: BTreeMap<String, _> = F::natives(v).into_iter().map(|(k, mut n)| {
        n.rename_reads(to);
        (to(&k), n)
    }).collect();
    b.fields().set_field(Field::Natives(&natives));
    b.fields().set_field(Field::Nullary(&F::nullary(v).iter().map(|r| to(r)).collect()));
    b.fields().set_field(Field::Demand(&names(F::demand(v))));
    // Its layouts (decision 0361), each fact's columns' relation renamed too.
    let layouts: BTreeMap<String, _> = F::layouts(v)
        .into_iter()
        .map(|(rel, mut facts)| {
            facts.iter_mut().for_each(|f| f.rename(&to));
            (to(&rel), facts)
        })
        .collect();
    b.fields().set_field(Field::Layouts(&layouts));
    let mut shapes = F::shapes(v);
    for shape in &mut shapes {
        shape.head = to(&shape.head);
        shape.lit = to(&shape.lit);
        if let crate::code_rule_dsl::logic::front::ShapeWait::After(a) = &mut shape.wait {
            *a = to(a);
        }
    }
    b.fields().set_field(Field::Shapes(&shapes));
}

/// The scope's own declarations taken out of a module's program linked in it (`rr::link_seeded_version`), but for
/// `core`'s, and but for those the run's library part does not declare (`library`, its linked version): a seeded
/// relation is the library's only where that part holds it. `core.rerail`'s `within`, which the library's linking
/// keeps only where a library rule reads it, was read by the program and declared by no part of the run (`no
/// declaration of within`), so a policy reading it ran alone (main's #863). A relation no part holds stays with the
/// program, as `corpus::own_part` leaves a base relation it reads.
pub fn unseed(program: &mut (impl crate::code_rule_dsl::logic::program_image::fields::FieldsMut + ?Sized), seeds: &Seeds, core: &BTreeSet<String>, library: Option<&crate::code_rule_dsl::logic::program_image::Version>) {
    let seeded = &seeds.seeded;
    let gone = |r: &str| !core.contains(r) && library.is_none_or(|l| l.declares(r));
    for r in &seeded.decls {
        if gone(r) && program.declares(r) {
            program.undeclare(r);
        }
    }
    unseed_non_decls(program, seeds, core, library);
}


fn unseed_non_decls(program: &mut (impl crate::code_rule_dsl::logic::program_image::fields::FieldsMut + ?Sized), seeds: &Seeds, core: &BTreeSet<String>, library: Option<&crate::code_rule_dsl::logic::program_image::Version>) {
    use crate::code_rule_dsl::logic::program_facts::Field;
    let seeded = &seeds.seeded;
    let gone = |r: &str| !core.contains(r) && library.is_none_or(|l| l.declares(r));
    if !seeded.inputs.is_empty() && program.input_names().iter().any(|r| seeded.inputs.contains(r) && gone(r)) {
        program.retain_inputs(&|r: &str| !(seeded.inputs.contains(r) && gone(r)));
    }
    if !seeded.natives.is_empty() {
        let natives = program.natives();
        if natives.keys().any(|r| seeded.natives.contains(r) && gone(r)) {
            let kept: BTreeMap<_, _> = natives.into_iter().filter(|(r, _)| !(seeded.natives.contains(r) && gone(r))).collect();
            program.set_field(Field::Natives(&kept));
        }
    }
    if !seeded.lattice.is_empty() {
        let lattice = program.lattice();
        if lattice.keys().any(|r| seeded.lattice.contains(r) && gone(r)) {
            let kept: BTreeMap<_, _> = lattice.into_iter().filter(|(r, _)| !(seeded.lattice.contains(r) && gone(r))).collect();
            program.set_field(Field::Lattice(&kept));
        }
    }
    if !seeded.tapes.is_empty() {
        let tapes = program.tapes();
        if tapes.keys().any(|r| seeded.tapes.contains(r) && gone(r)) {
            let kept: BTreeMap<_, _> = tapes.into_iter().filter(|(r, _)| !(seeded.tapes.contains(r) && gone(r))).collect();
            program.set_field(Field::Tapes(&kept));
        }
    }
    if !seeded.qualifiers.is_empty() {
        let qualifiers = program.qualifiers();
        if qualifiers.keys().any(|r| seeded.qualifiers.contains(r) && gone(r)) {
            let kept: BTreeMap<_, _> = qualifiers.into_iter().filter(|(r, _)| !(seeded.qualifiers.contains(r) && gone(r))).collect();
            program.set_field(Field::Qualifiers(&kept));
        }
    }
}

/// Folds `v` directly into a base `Version` while stripping seeded scope declarations and fields in one pass,
/// avoiding the intermediate 550-tombstone overlay and double fold.
pub fn unseed_to_base(v: &std::sync::Arc<crate::code_rule_dsl::logic::program_image::Version>, seeds: &Seeds, core: &BTreeSet<String>, library: Option<&crate::code_rule_dsl::logic::program_image::Version>) -> Result<std::sync::Arc<crate::code_rule_dsl::logic::program_image::Version>, String> {
    let seeded = &seeds.seeded;
    let mut b = crate::code_rule_dsl::logic::program_image::Builder::folding_keeping_decls(v, |r| {
        !(seeded.decls.contains(r) && !core.contains(r) && library.is_none_or(|l| l.declares(r)))
    });
    unseed_non_decls(&mut b.fields(), seeds, core, library);
    b.base_version()
}

/// `link_seeded` up to the program's analyses, apart: the scope's program (its seeds' header: no rules), the
/// module's own program linked into it (`Lowerer::link`), and what the lowerer knows of them (`Lowered`, its program
/// the scope's). `rr::link_seeded_version` makes the scope's version once (`Scoped`), appends the module's onto it
/// (`lowering_tail::AppendModule`), checks it is `declared`, and runs the analyses on it.
pub fn link_seeded_parts(m: Module, seeds: &Seeds) -> Result<Linked, Error> {
    // Borrow `seeds.l` directly without cloning `seeds.l.prog` (the full library Builder) or unused lowering maps.
    let Module { l: m, docof, version: v, .. } = m;
    let base = &seeds.l;
    let mut merged: Vec<(String, String, usize)> = Vec::new();
    for h in m.named {
        if base.prog.declares(&h) {
            let k = v.rules().filter(|r| v.rel_name(r.head().rel()) == h).count();
            merged.push((h.clone(), h, k));
        }
    }
    let at = base.appended;
    let mut modal = base.modal.clone();
    modal.extend(moved_past(&v, &merged, m.modal).into_iter().map(|(i, s)| (i + at, s)));
    let mut three = base.three.clone();
    three.extend(m.three);
    let mut sets = base.sets.clone();
    sets.extend(m.sets);
    let docof_of_locs = docof.unwrap_or(base.docof_of_locs);
    let gone: BTreeSet<&str> = merged.iter().map(|(n, _, _)| n.as_str()).collect();
    let mut keep: Vec<(u32, u32)> = Vec::new();
    for r in v.rules().filter(|r| !gone.contains(v.rel_name(r.head().rel()))) {
        let k = r.id().0;
        match keep.last_mut() {
            Some((_, end)) if *end == k => *end = k + 1,
            _ => keep.push((k, k + 1)),
        }
    }
    let own = LinkedPart { version: v, keep, merged: merged.into_iter().map(|(n, _, _)| n).collect(), stated: m.stated };
    let analyses = crate::code_rule_dsl::logic::profile::span(|| "the program's analyses (findings, spans, kinds)".to_owned());
    let aliases = self::core::ALIASES.iter().map(|(r, _, _)| *r).filter(|r| !base.derived.contains(*r));
    let rewritten: Vec<String> = self::core::REWRITTEN.into_iter().filter(|r| base.rewritten(r)).chain(aliases).map(str::to_owned).collect();
    drop(analyses);
    let findings = PendingFindings { violations: m.violations, next: base.next };
    let lowered = Lowered { sets, rewritten, docof_of_locs, findings, three, modal };
    Ok(Linked { lowered, own, stated: base.stated })
}

/// `link_seeded_parts`'s parts.
pub struct Linked {
    pub lowered: Lowered,
    /// The module as `Lowerer::link` keeps it.
    pub own: LinkedPart,
    /// The scope's inputs stated first (`append_fields`).
    pub stated: usize,
}

impl Linked {
    /// The scope's program `scope` (its seeds' header) and the module's own, as one union (decision 0639 §4): the
    /// header an overlay of the scope's with the module's names and fields, the module's rules read where they are.
    pub fn union(self, scope: &std::sync::Arc<crate::code_rule_dsl::logic::program_image::Version>) -> Result<(std::sync::Arc<crate::code_rule_dsl::logic::program_image::Version>, Lowered), Error> {
        let mut header = crate::code_rule_dsl::logic::program_image::Builder::on(scope);
        let mut stated = self.stated;
        let part = union_part(&mut header, self.own, &mut stated, false)?;
        let header = header.finish_overlay().map_err(Error::Syntax)?;
        let version = crate::code_rule_dsl::logic::program_image::Version::union(header, vec![part]).map_err(Error::Syntax)?;
        Ok((version, self.lowered))
    }
}

impl Seeds {
    /// The scope's program as a version: its seeds' header, which every module linked in it starts from
    /// (`link_seeded_parts`).
    pub fn version(&self) -> Result<std::sync::Arc<crate::code_rule_dsl::logic::program_image::Version>, Error> {
        // Written from the lowerer's builder as it is, not a clone of it (decision 0464).
        self.l.prog.base_version().map_err(Error::Syntax)
    }
}

/// `whole` but the lowerer's analyses, with what the lowerer knows of the program
/// (`Lowered`): what `three_valued`, `findings`, `core_and_projections`, `span_patterns`, `grammar_names`, `builtins_out`, `kind_sets`,
/// `unit`, `whole_back`, `front::finish_checks_on` and the tail (aggregate demand, `unit`,
/// `sets`, `widen_cyclic_contexts`) make of it `rr::link_seeded_version` makes on the version.
fn whole_front(mut l: Lowerer) -> Result<Lowered, Error> {
    let analyses = crate::code_rule_dsl::logic::profile::span(|| "the program's analyses (findings, spans, kinds)".to_owned());
    let aliases = self::core::ALIASES.iter().map(|(r, _, _)| *r).filter(|r| !l.derived.contains(*r));
    let rewritten: Vec<String> = self::core::REWRITTEN.into_iter().filter(|r| l.rewritten(r)).chain(aliases).map(str::to_owned).collect();
    drop(analyses);
    let findings = PendingFindings { violations: std::mem::take(&mut l.violations), next: l.next };
    Ok(Lowered { sets: l.sets, rewritten, docof_of_locs: l.docof_of_locs, findings, three: l.three, modal: l.modal })
}

/// What the lowerer knows of the program `whole_front` leaves, which the passes after read: the sets its
/// clauses named (`kind_sets`), and the core relations it rewrote, which it does not derive (`builtins_out`).
pub struct Lowered {
    pub sets: BTreeSet<String>,
    pub rewritten: Vec<String>,
    /// Whether the program's `docof` is core.rerail's, over spans (`core_and_projections`).
    pub docof_of_locs: bool,
    /// The `.violation`s the clauses declared, for `findings`.
    pub findings: PendingFindings,
    /// The relations declared `must, may`, and the rules' `must`/`may` prefixes by index, for `three_valued`.
    pub three: BTreeSet<String>,
    pub modal: BTreeMap<usize, String>,
}

/// The `.violation`s a program's clauses declared, and the lowerer's count of fresh names, with which `findings` writes
/// their rules after the lowerer is gone.
#[derive(Clone, Default)]
pub struct PendingFindings {
    violations: Vec<Violation>,
    next: usize,
}

impl PendingFindings {
    /// Its bytes, for a pass's settings.
    pub fn key(&self) -> Vec<u8> {
        format!("{} {:?}", self.next, self.violations).into_bytes()
    }
}

/// What `findings` reads of a program's rules, which it does not see.
#[derive(Clone)]
pub struct RulesSeen {
    /// Whether a rule makes a `@place` value: only then can a span or loc `at` hold one.
    pub place_values: bool,
    /// The first tool call's relation a rule reads (`TOOL_CALLS`), refused outside `.scope tool_calls`.
    pub reads_tool_call: Option<&'static str>,
    /// The relations a rule heads: a violation none heads (its heads all `@place` or `@git_commit_location`) has no
    /// document's rows.
    pub heads: BTreeSet<String>,
    /// Whether a rule, the program's or its library's, reads a guest relation (`parsed`, `guest_of`, …), `guest_place`
    /// and `tape_of` declared: only then can a finding's node be a tape value's, placed through the string that holds
    /// it (`guest_place`, decision 0431 §3).
    pub reads_guests: bool,
}

/// Whether a term makes a `@place` value (`RulesSeen`).
pub fn is_place_call(name: &str) -> bool {
    name == PLACE
}

/// `Program::rx_spans`: each `rx_span(p, c, …)` a rule reads, its pattern p a constant and its span c bound in
/// the same body by `source`, `src_line`, `kind(c, K)` (a comment, or a node of kind K) or another `rx_span`'s
/// group (a capture; decision 0081). Read off the rules, so a printed program (`rr::print`) has them too.
/// A derived relation's column holds the spans its rules bind it to: each rule binds it so, directly or through
/// another such column (a fixpoint); rules that bind it differently give it each (string contents and comments).
pub fn span_patterns(p: &SpanProgram<'_>) -> Result<SpanPatterns, Error> {
    spans(p, true).map(|(found, _)| found)
}

/// Each relation's columns' span sets, by name (`span_columns`): `None` where a column is bound to no span.
pub type SpanColumns = BTreeMap<String, Vec<Option<BTreeSet<SpanIn>>>>;

/// The span sets of a linked program's columns (a library's, `rr::Library::spans`): what a module lowered in its
/// scope reads of the relations the library derives (PR #508's 4146acbd9, t47).
pub fn span_columns(p: &SpanProgram<'_>) -> Result<SpanColumns, Error> {
    spans(p, false).map(|(_, columns)| columns)
}

/// `span_patterns`, or where `patterns` is false the columns' span sets after the bottom-up fixpoint (`span_columns`).
/// A library relation a module lowered in its library's scope reads (`SpanProgram::library`), declared and not derived
/// here, holds the spans its library rules bind it to, not none: python's FAST003 matches `match_all` over
/// `route_path`'s `s`, a string by misc2-fastapi.rerail's `plain_str`, and found nothing in a pack.
fn spans(p: &SpanProgram<'_>, patterns: bool) -> Result<(SpanPatterns, SpanColumns), Error> {
    use SpanTerm as Term;
    // The relations by number, and each column's spans a vector per relation.
    let mut id: rustc_hash::FxHashMap<&str, u32> = Default::default();
    let mut names: Vec<&str> = Vec::new();
    {
        let mut number = |rel| {
            let n = id.len() as u32;
            if *id.entry(rel).or_insert(n) == n {
                names.push(rel);
            }
        };
        for r in &p.rules {
            number(r.head.rel);
            r.body.iter().for_each(|a| number(a.rel));
        }
        p.decls.iter().for_each(|(r, _)| number(r));
    }
    let rels = id.len();
    let of = |rel: &str| id.get(rel).copied();
    // A library relation's column, as the library's rules bind it: `Some(None)` where they bind it to no span.
    // `core.rerail`'s relations are each program's own.
    let given = |rel: u32, c: usize| -> Option<Option<BTreeSet<SpanIn>>> {
        let name = names[rel as usize];
        if self::core::is_core(name) {
            return None;
        }
        p.library?.get(name).map(|cols| cols.get(c).cloned().flatten())
    };
    /// Each relation's columns' span sets, by number.
    struct Cols(Vec<Vec<Option<BTreeSet<SpanIn>>>>);
    impl Cols {
        fn get(&self, rel: Option<u32>, c: usize) -> Option<&BTreeSet<SpanIn>> {
            self.0.get(rel? as usize)?.get(c)?.as_ref()
        }
        fn has(&self, rel: u32, c: usize) -> bool {
            self.get(Some(rel), c).is_some()
        }
        fn insert(&mut self, rel: u32, c: usize, set: BTreeSet<SpanIn>) {
            let cols = &mut self.0[rel as usize];
            if cols.len() <= c {
                cols.resize(c + 1, None);
            }
            cols[c] = Some(set);
        }
    }
    let mut columns = Cols(vec![Vec::new(); rels]);
    let mut rounds = 0;
    let binder = |body: &[SpanAtom<'_>], x: &str, columns: &Cols| -> Option<BTreeSet<SpanIn>> {
        body.iter().filter(|b| !b.neg).find_map(|b| match (b.rel, b.args.as_slice()) {
            ("source", [_, Term::Var(y)]) if *y == x => Some([SpanIn::Source].into()),
            ("src_line", [_, _, Term::Var(y)]) if *y == x => Some([SpanIn::Line].into()),
            // core.rerail's `document_line(d, l)` (decision 0724), lowered to `src_line` after the spans are read.
            ("document_line", [_, Term::Var(y)]) if *y == x => Some([SpanIn::Line].into()),
            ("kind", [Term::Var(y), Term::Str(k)]) if *y == x && *k == "comment" => Some([SpanIn::Comment].into()),
            ("kind", [Term::Var(y), Term::Str(k)]) if *y == x => Some([SpanIn::Kind(k.to_string())].into()),
            ("rx_span", [Term::Str(p), _, _, Term::Str(g), Term::Var(y)]) if *y == x => Some([SpanIn::Capture(p.to_string(), g.to_string())].into()),
            // A child of a node whose kinds the body gives (a `kind` atom, or a column of nodes of known kinds):
            // the children of nodes of those kinds. A field's node is such a child (`field(e, "value", v)`).
            ("child", [Term::Var(par), Term::Var(y), _]) | ("field", [Term::Var(par), _, Term::Var(y)]) if *y == x && *par != x => {
                let atoms: BTreeSet<SpanIn> = body.iter().filter(|a| !a.neg && a.rel == "kind").filter_map(|a| match a.args.as_slice() {
                    [Term::Var(z), Term::Str(k)] if z == par => Some(SpanIn::ChildOf(k.to_string())),
                    _ => None,
                }).collect();
                if !atoms.is_empty() {
                    return Some(atoms);
                }
                body.iter().filter(|a| !a.neg && a.rel != "child" && a.rel != "field").find_map(|a| {
                    a.args.iter().enumerate().find_map(|(i, t)| matches!(t, Term::Var(z) if z == par).then(|| columns.get(of(a.rel), i)).flatten())
                }).and_then(|set| set.iter().map(|s| match s { SpanIn::Kind(k) => Some(SpanIn::ChildOf(k.to_string())), _ => None }).collect::<Option<BTreeSet<_>>>())
            }
            _ => b.args.iter().enumerate().find_map(|(i, t)| matches!(t, Term::Var(y) if *y == x).then(|| columns.get(of(b.rel), i).cloned()).flatten()),
        })
    };
    // A declared relation no rule derives, and that is not read in, has no rows: its columns hold no nodes, and a
    // scan over them is empty. A library a pack's rules include (`…confusables.rerail`) is loaded on its own too. A
    // library relation of a module lowered in its library's scope holds what the library's rules bind it to.
    {
        let heads: rustc_hash::FxHashSet<&str> = p.rules.iter().map(|r| r.head.rel).collect();
        let inputs: rustc_hash::FxHashSet<&str> = p.inputs.iter().copied().collect();
        for &(rel, cols) in &p.decls {
            if !heads.contains(rel) && !inputs.contains(rel) && !p.natives.contains(rel) {
                let r = of(rel).expect("a declared relation's number");
                for i in 0..cols {
                    match given(r, i) {
                        Some(Some(set)) => columns.insert(r, i, set),
                        Some(None) => {}
                        None => columns.insert(r, i, BTreeSet::new()),
                    }
                }
            }
        }
    }
    // Each derived relation's rules, in order: one pass, not one over every rule per relation.
    let mut by_head: Vec<Vec<&SpanRule<'_>>> = vec![Vec::new(); rels];
    let mut heads: Vector<u32> = rerail_blocks::vector::Vector::new();
    for r in &p.rules {
        let h = of(r.head.rel).expect("a head's number");
        if by_head[h as usize].is_empty() {
            heads.push(h);
        }
        by_head[h as usize].push(r);
    }
    // The relations whose rules read each relation (positive atoms, what `binder` reads): a round derives again
    // only the readers of the columns the round before changed, the rest being what they were.
    let mut readers: Vec<Vector<u32>> = vec![rerail_blocks::vector::Vector::new(); rels];
    for r in &p.rules {
        let h = of(r.head.rel).expect("a head's number");
        for a in r.body.iter().filter(|a| !a.neg) {
            readers[of(a.rel).expect("a read's number") as usize].push(h);
        }
    }
    for rs in &mut readers {
        rs.sort_unstable();
        rs.dedup();
    }
    let mut dirty: Vector<u32> = heads.clone();
    loop {
        let mut found: Vec<(u32, usize, BTreeSet<SpanIn>)> = Vec::new();
        for &rel in &dirty {
            let rules = &by_head[rel as usize];
            for i in 0..rules[0].head.args.len() {
                let each: Option<Vec<BTreeSet<SpanIn>>> = rules.iter().map(|r| match r.head.args.get(i) {
                    Some(Term::Var(x)) => binder(&r.body, x, &columns),
                    _ => None,
                }).collect();
                // A library relation the module adds to holds the library's rules' spans too.
                let library_col = given(rel, i);
                if let Some(each) = each
                    && library_col != Some(None)
                {
                    let mut all: BTreeSet<SpanIn> = each.into_iter().flatten().collect();
                    all.extend(library_col.flatten().unwrap_or_default());
                    if columns.get(Some(rel), i) != Some(&all) {
                        found.push((rel, i, all));
                    }
                }
            }
        }
        rounds += 1;
        // Sets only grow, and are bounded by the program's patterns and kinds; the bound is a guard.
        if found.is_empty() || rounds > 64 {
            break;
        }
        let mut next: Vector<u32> = found.iter().flat_map(|(r, _, _)| readers[*r as usize].iter().copied()).collect();
        next.sort_unstable();
        next.dedup();
        dirty = next;
        for (r, i, set) in found {
            columns.insert(r, i, set);
        }
    }
    if !patterns {
        // Every relation, a column bound to no span `None`: one absent is no library relation.
        let mut cols = columns.0;
        return Ok((SpanPatterns::default(), names.iter().enumerate().map(|(i, rel)| ((*rel).to_owned(), std::mem::take(&mut cols[i]))).collect()));
    }
    // Top-down: a helper's column its own rules do not bind to spans, where every rule that reads the helper binds
    // that argument so (`binder`, or through its own head's such column), holds those spans. The helper derives
    // rows for other nodes too, but none of its readers joins them, so testing only the spans its readers bind
    // gives every reader the same rows. Not for a column the run outputs, which no reader bounds.
    let mut demand = Cols(vec![Vec::new(); rels]);
    let outputs: rustc_hash::FxHashSet<&str> = p.outputs.iter().copied().collect();
    let mut helpers: Vector<u32> = heads.iter().copied().filter(|&h| !outputs.contains(by_head[h as usize][0].head.rel)).collect();
    helpers.sort_unstable();
    // Each relation's reading atoms with their rules, in the rules' and bodies' order: a column's readers, not a
    // scan of every rule for each column and round.
    let mut sites_of: Vec<Vec<(&SpanRule<'_>, &SpanAtom<'_>)>> = vec![Vec::new(); rels];
    for r in &p.rules {
        for a in &r.body {
            sites_of[of(a.rel).expect("a read's number") as usize].push((r, a));
        }
    }
    let mut rounds = 0;
    loop {
        let mut found: Vec<(u32, usize, BTreeSet<SpanIn>)> = Vec::new();
        for &rel in &helpers {
            for i in 0..by_head[rel as usize][0].head.args.len() {
                if columns.has(rel, i) {
                    continue;
                }
                let mut all = BTreeSet::new();
                let mut sites = 0;
                let mut bound = true;
                for &(r, a) in &sites_of[rel as usize] {
                    sites += 1;
                    let got = match a.args.get(i) {
                        Some(Term::Var(y)) => binder(&r.body, y, &columns).or_else(|| {
                            r.head.args.iter().position(|t| matches!(t, Term::Var(h) if h == y)).and_then(|j| demand.get(of(r.head.rel), j).cloned())
                        }),
                        _ => None,
                    };
                    match got {
                        Some(s) => all.extend(s),
                        None => bound = false,
                    }
                }
                if bound && sites > 0 && demand.get(Some(rel), i) != Some(&all) {
                    found.push((rel, i, all));
                }
            }
        }
        rounds += 1;
        if found.is_empty() || rounds > 64 {
            break;
        }
        for (r, i, set) in found {
            demand.insert(r, i, set);
        }
    }
    let mut out = SpanPatterns::default();
    for rule in &p.rules {
        for a in rule.body.iter().filter(|a| a.rel == "rx_span") {
            let (Some(Term::Str(p)), Some(Term::Var(c))) = (a.args.first(), a.args.get(1)) else {
                return Err(Error::Syntax(format!("{}: rx_span reads a constant pattern over a span variable", rule.head.rel)));
            };
            let from_readers = || rule.head.args.iter().position(|t| matches!(t, Term::Var(h) if h == c)).and_then(|j| demand.get(of(rule.head.rel), j).cloned());
            let Some(within) = binder(&rule.body, c, &columns).or_else(from_readers) else {
                                    return not_yet(format!("{}: match_all over ${c}, a node or span not bound by `source`, `src_line`, `kind` or a capture", rule.head.rel));
            };
            for w in within {
                out.0.insert((w, p.to_string()));
            }
        }
        // The AST patterns, read off the rules too.
        for a in rule.body.iter().filter(|a| a.rel == "ast_match") {
            if let Some(Term::Str(p)) = a.args.first() {
                out.1.insert(p.to_string());
            }
        }
    }
    Ok((out, SpanColumns::new()))
}

/// `core.rerail`'s `kind(n, k)` is a projection of `node`, and so is `docof(n, d)` as T's programs declare it (over
/// nodes): rules, which the planner reads from `node` in place, not inputs, where a rule reads them (the prelude
/// declares both for every program). `core.rerail`'s `docof(x: loc, d)` stays an input, for spans have a document
/// too. (`precedes` is core.rerail's tree arithmetic, `core::rewrite`.)
/// Returns the projections to write (`write_projection`); `read` is what the rules read (`reads`), `derives_node`
/// whether a rule derives `node`. `prog` may be a header alone (a version's).
pub fn projections(prog: &mut (impl crate::code_rule_dsl::logic::program_image::fields::FieldsMut + ?Sized), read: &BTreeSet<(String, usize)>, docof_of_locs: bool, derives_node: bool) -> Vec<&'static str> {
    let mut made = Vec::new();
    for rel in ["kind", "docof"] {
        if !read.iter().any(|(r, _)| r == rel) || !prog.input_names().iter().any(|i| i == rel) || (rel == "docof" && (docof_of_locs || !prog.declares("node"))) {
            continue;
        }
        // `kind` is always `node`'s column: a program that reads it reads `node`.
        base_relation_derived(prog, "node", derives_node);
        prog.retain_inputs(&|i| i != rel);
        made.push(rel);
    }
    made
}

/// Writes the rule of projection `rel` (`projections`) on `b`: `kind(n, k) :- node(_, n, k, _, _)`, or
/// `docof(n, d) :- node(d, n, _, _, _)`.
pub fn write_projection(b: &mut crate::code_rule_dsl::logic::program_image::Builder<'_>, rel: &str) -> Result<crate::code_rule_dsl::logic::program_image::RuleId, String> {
    use crate::code_rule_dsl::logic::program_image::T;
    let (n, k, d) = (T::Var("n"), T::Var("k"), T::Var("d"));
    let (head, node) = match rel {
        "kind" => ([n.clone(), k.clone()], [T::Wild, n, k, T::Wild, T::Wild]),
        "docof" => ([n.clone(), d.clone()], [d, n, T::Wild, T::Wild, T::Wild]),
        other => unreachable!("no projection {other}"),
    };
    b.rule().head(rel, &head).atom("node", &node).finish()
}

/// The three-valued relations: those declared so, and every relation a rule of which reads one (`rules`: each rule's
/// head and the relations its body's atoms read), to a fixed point.
pub fn three_closure(declared: &BTreeSet<String>, rules: &[(&str, Vec<&str>)]) -> BTreeSet<String> {
    let mut three = declared.clone();
    loop {
        let before = three.len();
        for (head, reads) in rules {
            if reads.iter().any(|r| three.contains(*r)) {
                three.insert((*head).to_owned());
            }
        }
        if three.len() == before {
            return three;
        }
    }
}

/// A three-valued relation's must side.
pub fn must_name(rel: &str) -> String {
    format!("{RESERVED}must_{rel}")
}

/// Whether an atom of `rel` (negated: `neg`) in a rule of the must side (`must_side`) or the may side reads `rel`'s
/// must side: a positive atom on the must side, a negated one on the may side.
pub fn reads_must(three: &BTreeSet<String>, rel: &str, neg: bool, must_side: bool) -> bool {
    three.contains(rel) && neg != must_side
}

/// Each three-valued relation's must side declared, and given its facts, as the relation is.
pub fn three_valued_header(prog: &mut (impl crate::code_rule_dsl::logic::program_image::fields::FieldsMut + ?Sized), three: &BTreeSet<String>) {
    for rel in three {
        if let Some(cols) = prog.columns_of(rel) {
            let pairs: Vec<(&str, &str)> = cols.iter().map(|(c, t)| (c.as_str(), t.as_str())).collect();
            prog.declare(&must_name(rel), &pairs);
        }
        if prog.states_facts(rel) {
            let rows = prog.fact_rows(rel);
            prog.set_facts(&must_name(rel), &rows);
        }
    }
}

/// What `span_patterns` finds: the rx spans and the AST patterns.
#[derive(Default)]
pub struct SpanPatterns(pub BTreeSet<(SpanIn, String)>, pub BTreeSet<String>);

/// A term as `span_patterns` reads it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SpanTerm<'a> {
    Var(&'a str),
    Str(&'a str),
    Other,
}

/// An atom as `span_patterns` reads it.
pub struct SpanAtom<'a> {
    pub rel: &'a str,
    pub args: Vec<SpanTerm<'a>>,
    pub neg: bool,
}

/// A rule as `span_patterns` reads it: its head, and its body's atoms (an aggregate's among them).
pub struct SpanRule<'a> {
    pub head: SpanAtom<'a>,
    pub body: Vec<SpanAtom<'a>>,
}

/// A program as `span_patterns` reads it, from a version.
pub struct SpanProgram<'a> {
    pub rules: Vec<SpanRule<'a>>,
    /// Each declared relation's name and arity.
    pub decls: Vec<(&'a str, usize)>,
    pub inputs: Vec<&'a str>,
    pub natives: BTreeSet<&'a str>,
    pub outputs: Vec<&'a str>,
    /// The library's columns' spans, for a module lowered in its library's scope (`span_columns`).
    pub library: Option<&'a SpanColumns>,
}

/// The column of a relation that names a grammar (`grammar_names`).
pub fn grammar_column(rel: &str) -> Option<usize> {
    match rel {
        "parsed" | "sub_tape" => Some(1),
        _ => None,
    }
}

/// `grammar_names`'s error: rule `head` names grammar `g`, which the registry does not have.
pub fn no_grammar(head: &str, g: &str) -> Error {
    Error::Syntax(format!("{head}: no grammar {g:?}; a grammar is a language registry dialect's label or fragment (languages/*.json)"))
}

/// The relations `builtins_out` takes out, `within` among them.
pub fn builtins(rewritten: &[String]) -> impl Iterator<Item = &str> {
    RELATION_ARG.iter().map(|(r, _)| *r).chain(["within", "earlier", "split_dot", "unset"]).chain(rewritten.iter().map(String::as_str))
}





/// A new name of `stem`, none `declared` holds, its number after `next`, recorded in `made`.
fn fresh_name(next: &mut usize, made: &mut Vec<(String, usize)>, declared: impl Fn(&str) -> bool, stem: &str) -> String {
    loop {
        *next += 1;
        let name = format!("rr_{stem}{next}");
        if !declared(name.as_str()) {
            made.push((stem.to_owned(), *next));
            return name;
        }
    }
}

impl Lowerer {
    /// A new name, none the program declares: a printed program (`rr::print`) declares the helpers it was lowered
    /// with, and lowering it again makes more.
    fn fresh(&mut self, stem: &str) -> String {
        if let Some(at) = self.replay.as_mut() {
            let Some(Logged::Name(name)) = self.log.get(*at).cloned() else { panic!("a replayed walk makes the names its deciding walk made") };
            *at += 1;
            return name;
        }
        let prog = &self.prog;
        let seed_prog = self.seed_prog.as_deref();
        let name = fresh_name(&mut self.next, &mut self.made, |n| prog.declares(n) || seed_prog.is_some_and(|s| s.decls.contains_key(n)), stem);
        self.log.push(Logged::Name(name.clone()));
        name
    }

    /// How many rules the walk has written.
    fn written(&self) -> usize {
        self.out.n
    }

    /// Opens a rule of the walk: head `rel(args)`, its body's `unset(x)` binding `unset` empty (`unset_vars`); its
    /// literals are `emit`'s, then `end_rule`.
    fn begin_rule(&mut self, rel: &str, mut args: Vec<Tm>, unset: BTreeSet<String>) {
        args.iter_mut().for_each(|t| tm_unset(&self.prog, t, &unset));
        let mut o = self.prog.open_rule();
        self.prog.put_head(&mut o, rel, &args);
        self.open.0 = Some(Sink::Rule(o, Some(unset), None));
    }

    /// `fixed_rule` of head `rel(args)`, its body written by `body` (`emit_atom`, …). Nothing in a replay.
    fn fixed_rule_with(&mut self, rel: &str, args: &[Tm], once: bool, body: impl FnOnce(&mut Self) -> Result<(), Error>) {
        if self.replay.is_some() {
            return;
        }
        let mut o = self.prog.open_rule();
        self.prog.put_head(&mut o, rel, args);
        let sink = self.open.0.replace(Sink::Rule(o, None, None));
        let off = std::mem::replace(&mut self.off, false);
        let scan = self.scan.take();
        let r = body(self).and_then(|()| self.flush_held());
        let Some(Sink::Rule(o, ..)) = std::mem::replace(&mut self.open.0, sink) else { unreachable!("the rule open") };
        self.off = off;
        self.scan = scan;
        match r {
            Ok(()) => self.out.close(&mut self.prog, o, once),
            Err(e) => {
                self.prog.abandon_rule(o);
                self.out.error.get_or_insert(e.to_string());
            }
        }
    }

    /// What `f` writes says of its variables (`Scan`); it writes nothing.
    fn scan_with(&mut self, f: impl FnOnce(&mut Self) -> Result<(), Error>) -> Result<Scan, Error> {
        let sink = self.open.0.take();
        let off = std::mem::replace(&mut self.off, false);
        let outer = self.scan.replace(Scan::default());
        let r = f(self);
        let made = std::mem::replace(&mut self.scan, outer).expect("the scan");
        self.open.0 = sink;
        self.off = off;
        r.map(|()| made)
    }

    /// Variable `v`, a builder term.
    fn var_tm(&mut self, v: &str) -> Tm {
        Tm::VarAtom(self.prog.atom(v))
    }

    /// String `s`, a builder term.
    fn str_tm(&mut self, s: &str) -> Tm {
        Tm::StrAtom(self.prog.atom(s))
    }

    /// `@printf(format, args…)` of a constant format as the concatenation of its pieces: literal text, `%d` an
    /// integer's digits (`rr_to_string`), `%0Nd` its digits zero-padded to N columns, the sign first, never truncated
    /// (`zero_pad`), `%s` a text as it is, `%%` a percent sign. `None`: another conversion, or not one argument each.
    fn printf_pieces(&mut self, format: &str, args: &[Tm]) -> Option<Tm> {
        let mut pieces: Vec<Tm> = Vec::new();
        let mut literal = String::new();
        let mut args = args.iter();
        let mut chars = format.chars().peekable();
        while let Some(c) = chars.next() {
            if c != '%' {
                literal.push(c);
                continue;
            }
            let mut width = String::new();
            while let Some(d) = chars.peek().filter(|d| d.is_ascii_digit()) {
                width.push(*d);
                chars.next();
            }
            let piece = match (chars.next()?, width.as_str()) {
                ('%', "") => {
                    literal.push('%');
                    continue;
                }
                ('d', "") => Tm::CallAtom(self.prog.atom("rr_to_string"), vec![args.next()?.clone()]),
                ('d', w) if w.starts_with('0') && w.len() > 1 => Tm::CallAtom(self.prog.atom("zero_pad"), vec![args.next()?.clone(), Tm::Int(w[1..].parse().ok()?)]),
                ('s', "") => args.next()?.clone(),
                _ => return None,
            };
            if !literal.is_empty() {
                pieces.push(self.str_tm(&std::mem::take(&mut literal)));
            }
            pieces.push(piece);
        }
        if args.next().is_some() {
            return None;
        }
        if !literal.is_empty() || pieces.is_empty() {
            pieces.push(self.str_tm(&literal));
        }
        let mut pieces = pieces.into_iter();
        let first = pieces.next()?;
        let concat = self.prog.atom("concat");
        Some(pieces.fold(first, |acc, p| Tm::CallAtom(concat, vec![acc, p])))
    }

    /// The whole-string regex of a pattern computed in a rule, `p`: `^(?:p)$` made as the row's pattern is
    /// (`print::unanchored` reads it back).
    fn anchored_tm(&mut self, p: Tm) -> Tm {
        let concat = self.prog.atom("concat");
        let (open, close) = (self.str_tm("^(?:"), self.str_tm(")$"));
        Tm::CallAtom(concat, vec![open, Tm::CallAtom(concat, vec![p, close])])
    }

    /// Opens a helper's rule, head `rel(args)`: its `unset(x)` literals are written as they are (only a rule's own
    /// body binds the empty value).
    fn begin_helper_rule(&mut self, rel: &str, args: &[Tm]) {
        let mut o = self.prog.open_rule();
        self.prog.put_head(&mut o, rel, args);
        self.open.0 = Some(Sink::Rule(o, None, None));
    }

    /// What atom `rel(args)` (negated: `neg`) says of its variables, into the scan (`Scan`).
    fn scan_atom(&mut self, rel: &str, args: &[Tm], neg: bool) {
        let mut typed: Vec<(String, String)> = Vec::new();
        let mut vars = BTreeSet::new();
        args.iter().for_each(|t| tm_vars(&self.prog, t, &mut vars));
        if !neg {
            let cols = self.columns_of(rel);
            let axis = crate::code_rule_dsl::logic::front::is_axis(rel);
            let near = crate::code_rule_dsl::logic::front::near_child(rel).is_some();
            for (i, t) in args.iter().enumerate() {
                if let Some(v) = tm_var(&self.prog, t) {
                    if near {
                        typed.push((v.to_owned(), crate::code_rule_dsl::logic::front::NEAR_CHILD_TYPES[i].to_owned()));
                    } else if axis {
                        typed.push((v.to_owned(), "node".to_owned()));
                    } else if let Some((_, ty)) = cols.as_ref().and_then(|c| c.get(i)) {
                        typed.push((v.to_owned(), ty.clone()));
                    }
                }
            }
        }
        let unset_of = (rel == "unset" && !neg).then(|| match args {
            [t] if tm_var(&self.prog, t).is_some() => Ok(tm_var(&self.prog, t).map(str::to_owned)),
            [Tm::Wild] => Ok(None),
            _ => Err(()),
        });
        let scan = self.scan.as_mut().expect("a scan");
        if rel == "unset" {
            scan.unset = true;
        }
        match (unset_of, &mut scan.unset_vars) {
            (Some(Ok(Some(v))), Ok(set)) => {
                set.insert(v);
            }
            (Some(Err(())), Ok(_)) => scan.unset_vars = not_yet("`unset` of a value"),
            _ => {}
        }
        if !neg {
            scan.bound.extend(vars.iter().cloned());
        }
        scan.vars.extend(vars);
        self.scan_types(typed, None);
    }

    /// What comparison `l op r` says of its variables, into the scan.
    fn scan_cmp(&mut self, l: &Tm, op: &str, r: &Tm) {
        let mut typed: Vec<(String, String)> = Vec::new();
        let mut equal = None;
        let mut binds = Vec::new();
        if op == "=" {
            // Either side, a variable, from the other's.
            for (x, t) in [(l, r), (r, l)] {
                if let Some(x) = tm_var(&self.prog, x) {
                    let mut vs = BTreeSet::new();
                    tm_vars(&self.prog, t, &mut vs);
                    binds.push((x.to_owned(), vs));
                }
            }
            if let Some(x) = tm_var(&self.prog, l) {
                match r {
                    _ if tm_var(&self.prog, r).is_some() => equal = Some((x.to_owned(), tm_var(&self.prog, r).expect("a variable").to_owned())),
                    // A computed value: a number from arithmetic and the functions of numbers (those the catalogue
                    // says return one: `@text_len`, `@semver_valid`, …), else a symbol.
                    Tm::Int(_) => typed.push((x.to_owned(), "int".to_owned())),
                    _ if let Some((f, _)) = tm_call(&self.prog, r) => {
                        use crate::code_rule_dsl::logic::strings::functions::{Kind, native_call};
                        let number = matches!(f, "add" | "sub" | "mul" | "div" | "mod" | "max" | "min" | "strlen" | "to_number" | "to_float" | "count_matches")
                            || f.starts_with("float_") && f != "float_str"
                            || native_call(f).is_some_and(|(_, _, ret)| matches!(ret, Kind::Number));
                        typed.push((x.to_owned(), if number { "int" } else { "sym" }.to_owned()));
                    }
                    Tm::Str(_) | Tm::StrAtom(_) => typed.push((x.to_owned(), "sym".to_owned())),
                    _ => {}
                }
            }
        }
        let mut vars = BTreeSet::new();
        tm_vars(&self.prog, l, &mut vars);
        tm_vars(&self.prog, r, &mut vars);
        let scan = self.scan.as_mut().expect("a scan");
        scan.vars.extend(vars);
        scan.binds.extend(binds);
        self.scan_types(typed, equal);
    }

    /// What aggregate `var = op over : { rel(args) }` says of its variables, into the scan.
    fn scan_agg(&mut self, var: &str, op: &AggOp, over: Option<&str>, rel: &str, args: &[Tm]) {
        let ty = match op {
            AggOp::Count | AggOp::Sum | AggOp::Product => "int".to_owned(),
            AggOp::Join { .. } => "sym".to_owned(),
            AggOp::Min | AggOp::Max | AggOp::Bounded { .. } => {
                let col = args.iter().position(|t| over.is_some() && tm_var(&self.prog, t) == over);
                col.and_then(|c| self.columns_of(rel)?.get(c).map(|(_, ty)| ty.clone())).unwrap_or_else(|| "int".to_owned())
            }
        };
        let mut vars = BTreeSet::new();
        args.iter().for_each(|t| tm_vars(&self.prog, t, &mut vars));
        vars.insert(var.to_owned());
        vars.extend(over.map(str::to_owned));
        // A bounded aggregate reads its bound from outside its body (decision 0511).
        vars.extend(op.bound().cloned());
        self.scan.as_mut().expect("a scan").vars.extend(vars);
        self.scan_types(vec![(var.to_owned(), ty)], None);
    }

    /// What `nearest(n, a, …)` says of its variables (two nodes, a bound from n), into the scan.
    fn scan_nearest(&mut self, n: &str, a: &str) {
        let scan = self.scan.as_mut().expect("a scan");
        scan.vars.extend([n.to_owned(), a.to_owned()]);
        scan.binds.push((a.to_owned(), [n.to_owned()].into()));
        self.scan_types(vec![(n.to_owned(), "node".to_owned()), (a.to_owned(), "node".to_owned())], None);
    }

    /// What `ast(document, node, …)` says of its variables (a document, nodes), into the scan.
    fn scan_ast(&mut self, document: &str, node: &str, captures: &[(String, String)]) {
        let mut typed = vec![(document.to_owned(), "int".to_owned()), (node.to_owned(), "node".to_owned())];
        typed.extend(captures.iter().map(|(_, c)| (c.clone(), "node".to_owned())));
        self.scan.as_mut().expect("a scan").vars.extend(typed.iter().map(|(v, _)| v.clone()));
        self.scan_types(typed, None);
    }

    /// Variables' types and an equality, into the scan: a type from the first literal that gives one.
    fn scan_types(&mut self, typed: Vec<(String, String)>, equal: Option<(String, String)>) {
        let scan = self.scan.as_mut().expect("a scan");
        for (v, ty) in typed {
            let e = scan.types.entry(v).or_default();
            if e.0.is_none() {
                e.0 = Some(ty);
            }
        }
        if let Some((x, y)) = equal {
            for (a, b) in [(&x, &y), (&y, &x)] {
                let e = scan.types.entry(a.clone()).or_default();
                if !e.1.contains(b) {
                    e.1.push(b.clone());
                }
            }
        }
    }

    /// What alternative `f` writes says of its variables (`Scan`), replaying the log from `start`; it writes nothing.
    fn scan_alternative(&mut self, start: usize, f: impl FnOnce(&mut Self) -> Result<usize, Error>) -> Result<Scan, Error> {
        let replay = self.replay.replace(start);
        let sink = self.open.0.take();
        let off = std::mem::replace(&mut self.off, false);
        let outer = self.scan.replace(Scan::default());
        let r = f(self);
        let made = std::mem::replace(&mut self.scan, outer).expect("the scan");
        self.open.0 = sink;
        self.off = off;
        self.replay = replay;
        r.map(|_| made)
    }

    /// Decides conjunction `lits`, writing nothing: where its log begins and ends, and its count of combinations
    /// (`write_combinations` writes them).
    fn decide_conjunction(&mut self, lits: &[LitAt], context: &BTreeSet<String>) -> Result<(usize, usize, usize), Error> {
        self.decide(|me, k| me.conjunction_put(lits, context, k))
    }

    /// Decides a lowering that writes the alternative it is told to (`f(me, pick)`, its count), writing nothing:
    /// where its log begins and ends, and its count (`write_alternatives` writes them).
    fn decide(&mut self, f: impl FnOnce(&mut Self, usize) -> Result<usize, Error>) -> Result<(usize, usize, usize), Error> {
        let start = self.position();
        let sink = self.open.0.take();
        let off = std::mem::replace(&mut self.off, true);
        let n = f(self, usize::MAX);
        self.open.0 = sink;
        self.off = off;
        Ok((start, n?, self.position()))
    }

    /// A rule `rel(args) :- prefix, c` for each of the `n` combinations c of conjunction `lits`, decided from log
    /// position `start` to `end` (`decide_conjunction`): each replays the conjunction into the open rule. Nothing in
    /// a replay, whose deciding walk wrote them. What their literals say of their variables (`Scan`).
    #[allow(clippy::too_many_arguments)]
    fn write_combinations(&mut self, decided: (usize, usize, usize), rel: &str, args: &[Tm], prefix: &[(String, Vec<Tm>)], lits: &[LitAt], context: &BTreeSet<String>) -> Result<Scan, Error> {
        self.write_alternatives(decided, rel, args, prefix, false, |me, k| me.conjunction_put(lits, context, k))
    }

    /// A rule `rel(args) :- prefix, a` for each of the `n` alternatives a of a lowering that writes the one it is
    /// told to (`f`), decided from log position `start` to `end` (`decide`): each replays it into the open rule.
    /// With `unset`, each rule's `unset(x)` bind the empty value, as in a rule's own body (an aggregate's helper).
    /// Nothing in a replay, whose deciding walk wrote them. What their literals say of their variables (`Scan`).
    fn write_alternatives(&mut self, (start, n, end): (usize, usize, usize), rel: &str, args: &[Tm], prefix: &[(String, Vec<Tm>)], unset: bool, mut f: impl FnMut(&mut Self, usize) -> Result<usize, Error>) -> Result<Scan, Error> {
        if self.replay.is_some() {
            return Ok(Scan::default());
        }
        let sink = self.open.0.take();
        let off = std::mem::replace(&mut self.off, false);
        let scan = self.scan.replace(Scan::default());
        let mut r = Ok(());
        for k in 0..n {
            if unset {
                // The empty value's variables, of the combination's literals: a scan of them, then their rule.
                let vars = self.scan_alternative(start, |me| f(me, k)).and_then(|s| s.unset_vars);
                match vars {
                    Ok(vars) => self.begin_rule(rel, args.to_vec(), vars),
                    Err(e) => {
                        r = Err(e);
                        break;
                    }
                }
            } else {
                self.begin_helper_rule(rel, args);
            }
            self.replay = Some(start);
            r = prefix.iter().try_for_each(|(rel, args)| self.emit_atom(rel, args.clone(), false, false)).and_then(|()| f(self, k).map(|_| ()));
            debug_assert!(r.is_err() || self.replay == Some(end), "a combination replays its conjunction's names");
            if r.is_err() {
                self.drop_rule();
                break;
            }
            r = self.end_rule();
            if r.is_err() {
                break;
            }
        }
        self.replay = None;
        let made = std::mem::replace(&mut self.scan, scan).expect("the scan");
        self.open.0 = sink;
        self.off = off;
        r.map(|()| made)
    }

    /// Runs `f` with the open rule's variables `unset(x)` binds empty (`None`: a helper's rule, which writes
    /// `unset(x)` as it is).
    fn under_unset<R>(&mut self, f: impl FnOnce(&mut Self, Option<&BTreeSet<String>>) -> R) -> R {
        let unset = match self.open.0.as_mut() {
            Some(Sink::Rule(_, u, _)) => u.take(),
            None => None,
        };
        let r = f(self, unset.as_ref());
        if let Some(Sink::Rule(_, u, _)) = self.open.0.as_mut() {
            *u = unset;
        }
        r
    }

    /// Atom `rel(args)` (negated: `neg`; gated: `gated`) of the open rule (`begin_rule`), when one is: `unset(x)`
    /// taken out (`x` is the empty value in the rule), `!unset(x)` is `x != -1`, and `text` of the empty value is
    /// "" (decision O77).
    fn emit_atom(&mut self, rel: &str, mut args: Vec<Tm>, neg: bool, gated: bool) -> Result<(), Error> {
        if self.off {
            return Ok(());
        }
        if self.scan.is_some() {
            self.scan_atom(rel, &args, neg);
        }
        if self.open.0.is_none() {
            return Ok(());
        }
        self.under_unset(|me, unset| {
            if let Some(vars) = unset {
                if rel == "unset" && !neg {
                    // `unset(x)` goes; the tests either side of it are not adjacent.
                    return me.flush_held();
                }
                if rel == "unset" {
                    let [x] = args.as_slice() else { return not_yet("`!unset` of a value") };
                    if tm_var(&me.prog, x).is_none() {
                        return not_yet("`!unset` of a value");
                    }
                    let x = args.pop().expect("one");
                    return me.put_cmp_under(x, "!=", Tm::Int(UNSET), unset);
                }
                if !vars.is_empty() {
                    args.iter_mut().for_each(|t| tm_unset(&me.prog, t, vars));
                    // The empty value's text is "".
                    if rel == "text" && matches!(args.first(), Some(Tm::Int(UNSET))) {
                        let t = args.get(1).cloned().unwrap_or(Tm::Wild);
                        return match (t, neg) {
                            (Tm::Wild, false) => Ok(()),
                            (Tm::Wild, true) => me.put_cmp_under(Tm::Int(1), "=", Tm::Int(0), None),
                            (t, neg) => {
                                let empty = Tm::StrAtom(me.prog.atom(""));
                                me.put_cmp_under(t, if neg { "!=" } else { "=" }, empty, None)
                            }
                        };
                    }
                }
            }
            me.flush_held()?;
            let Some(Sink::Rule(o, ..)) = me.open.0.as_mut() else { unreachable!("a rule open") };
            me.prog.put_atom(o, rel, &args, neg, gated);
            Ok(())
        })
    }

    /// Comparison `l op r` of the open rule, when one is: its empty values (`unset`), and a negated test merged with
    /// the one before it (`!glob("a", s), !glob("b", s)` is one negated test of the set).
    fn emit_cmp(&mut self, l: Tm, op: &'static str, r: Tm) -> Result<(), Error> {
        if self.off {
            return Ok(());
        }
        if self.scan.is_some() {
            self.scan_cmp(&l, op, &r);
        }
        if self.open.0.is_none() {
            return Ok(());
        }
        self.under_unset(|me, unset| me.put_cmp_under(l, op, r, unset))
    }

    /// `emit_cmp` past its scan, under the open rule's empty values `unset`.
    fn put_cmp_under(&mut self, mut l: Tm, op: &'static str, mut r: Tm, unset: Option<&BTreeSet<String>>) -> Result<(), Error> {
        if let Some(vars) = unset.filter(|v| !v.is_empty()) {
            tm_unset(&self.prog, &mut l, vars);
            tm_unset(&self.prog, &mut r, vars);
        }
        let test = op == "=" && matches!(r, Tm::Int(0)) && self.negated_test(&l).is_some();
        let held = match self.open.0.as_mut() {
            Some(Sink::Rule(_, _, h)) => h.take(),
            None => unreachable!("a rule open"),
        };
        let held = match held {
            Some(h) if test => match self.merge_negated_test(h, l) {
                Ok(merged) => {
                    self.hold(merged);
                    return Ok(());
                }
                Err((h, back)) => {
                    l = back;
                    Some(h)
                }
            },
            h => h,
        };
        if let Some(h) = held {
            self.put_cmp_open(h, "=", Tm::Int(0))?;
        }
        if test {
            self.hold(l);
            return Ok(());
        }
        self.put_cmp_open(l, op, r)
    }

    /// Holds negated test `l = 0` back until the next literal shows whether it merges with it.
    fn hold(&mut self, l: Tm) {
        if let Some(Sink::Rule(_, _, h)) = self.open.0.as_mut() {
            *h = Some(l);
        }
    }

    /// Writes the negated test held back, if one is.
    fn flush_held(&mut self) -> Result<(), Error> {
        let held = match self.open.0.as_mut() {
            Some(Sink::Rule(_, _, h)) => h.take(),
            None => None,
        };
        match held {
            Some(h) => self.put_cmp_open(h, "=", Tm::Int(0)),
            None => Ok(()),
        }
    }

    /// `l op r` into the open rule.
    fn put_cmp_open(&mut self, l: Tm, op: &'static str, r: Tm) -> Result<(), Error> {
        let Some(op) = crate::code_rule_dsl::logic::program_image::CmpOp::of(op) else { return Err(Error::Syntax(format!("comparison {op:?}"))) };
        let Some(Sink::Rule(o, ..)) = self.open.0.as_mut() else { unreachable!("a rule open") };
        self.prog.put_cmp(o, l, op, r);
        Ok(())
    }

    /// A negated test of a string's left side, `glob("a", s)` of `glob("a", s) = 0`: its string and pattern.
    fn negated_test<'t>(&self, l: &'t Tm) -> Option<(&'t Tm, &'t Tm)> {
        let (op, args) = tm_call(&self.prog, l)?;
        let ok = args.len() == 2 && crate::code_rule_dsl::logic::strings::is_test(op) && op != "rx" && op != "irx";
        ok.then(|| (&args[0], &args[1]))
    }

    /// Negated test `l` merged into `last` where both test one string by one test, the second of a constant pattern
    /// (`!glob("a", s), !glob("b", s)` is one negated test of the set); else both back.
    fn merge_negated_test(&mut self, last: Tm, l: Tm) -> Result<Tm, (Tm, Tm)> {
        let mergeable = match (self.negated_test(&l), self.negated_test(&last)) {
            (Some((s, p)), Some((last_s, last_p))) => {
                let same_op = matches!((&l, &last), (Tm::CallAtom(a, _), Tm::CallAtom(b, _)) if a == b) || tm_call(&self.prog, &l).map(|c| c.0) == tm_call(&self.prog, &last).map(|c| c.0);
                same_op && s == last_s && matches!(p, Tm::Str(_) | Tm::StrAtom(_)) && (matches!(last_p, Tm::Str(_) | Tm::StrAtom(_)) || tm_call(&self.prog, last_p).is_some_and(|(f, _)| f == SET))
            }
            _ => false,
        };
        if !mergeable {
            return Err((last, l));
        }
        let (Tm::CallAtom(op, args), Tm::CallAtom(_, new)) = (last, l) else { unreachable!("negated tests are interned calls") };
        let [s, last_p]: [Tm; 2] = args.try_into().expect("a test of two");
        let p = new.into_iter().nth(1).expect("a test of two");
        let mut patterns = match last_p {
            Tm::CallAtom(f, items) if self.prog.text(f) == SET => items,
            last_p => vec![last_p],
        };
        patterns.push(p);
        let set = self.prog.atom(SET);
        Ok(Tm::CallAtom(op, vec![s, Tm::CallAtom(set, patterns)]))
    }

    /// Aggregate `var = op over : { rel(args) }` of the open rule, when one is: its body reads an empty variable from
    /// outside as the empty value too; its result and `over` are its own, never empty.
    fn emit_agg(&mut self, var: &str, op: &AggOp, over: Option<&str>, rel: &str, mut args: Vec<Tm>) -> Result<(), Error> {
        if self.off {
            return Ok(());
        }
        if self.scan.is_some() {
            self.scan_agg(var, op, over, rel, &args);
        }
        if self.open.0.is_none() {
            return Ok(());
        }
        self.under_unset(|me, unset| {
            if let Some(vars) = unset.filter(|v| !v.is_empty()) {
                if vars.contains(var) || over.is_some_and(|o| vars.contains(o)) {
                    return not_yet("`unset` in an aggregate, `nearest` or `ast`");
                }
                args.iter_mut().for_each(|t| tm_unset(&me.prog, t, vars));
            }
            me.flush_held()?;
            let Some(Sink::Rule(o, ..)) = me.open.0.as_mut() else { unreachable!("a rule open") };
            me.prog.put_agg(o, var, op, over, rel, &args);
            Ok(())
        })
    }

    /// `nearest(n, a, kindset)` of the open rule, when one is.
    fn emit_nearest(&mut self, n: &str, a: &str, kindset: &str) -> Result<(), Error> {
        if self.off {
            return Ok(());
        }
        if self.scan.is_some() {
            self.scan_nearest(n, a);
        }
        if self.open.0.is_none() {
            return Ok(());
        }
        self.under_unset(|me, unset| {
            if unset.is_some_and(|v| v.contains(n) || v.contains(a)) {
                return not_yet("`unset` in an aggregate, `nearest` or `ast`");
            }
            me.flush_held()?;
            let Some(Sink::Rule(o, ..)) = me.open.0.as_mut() else { unreachable!("a rule open") };
            me.prog.put_nearest(o, n, a, kindset);
            Ok(())
        })
    }

    /// `ast(document, node, matcher)` of the open rule, when one is, its captures (name, variable) in order.
    fn emit_ast(&mut self, document: &str, node: &str, matcher: &str, captures: &[(String, String)]) -> Result<(), Error> {
        if self.off {
            return Ok(());
        }
        if self.scan.is_some() {
            self.scan_ast(document, node, captures);
        }
        if self.open.0.is_none() {
            return Ok(());
        }
        self.under_unset(|me, unset| {
            if unset.is_some_and(|v| v.contains(document) || v.contains(node) || captures.iter().any(|(_, c)| v.contains(c))) {
                return not_yet("`unset` in an aggregate, `nearest` or `ast`");
            }
            me.flush_held()?;
            let caps: Vec<(&str, &str)> = captures.iter().map(|(n, v)| (n.as_str(), v.as_str())).collect();
            let Some(Sink::Rule(o, ..)) = me.open.0.as_mut() else { unreachable!("a rule open") };
            me.prog.put_ast(o, document, node, matcher, &caps);
            Ok(())
        })
    }

    /// Ends the open rule (`begin_rule`).
    fn end_rule(&mut self) -> Result<(), Error> {
        if let Err(e) = self.flush_held() {
            self.drop_rule();
            return Err(e);
        }
        let Some(Sink::Rule(o, ..)) = self.open.0.take() else { unreachable!("a rule open") };
        // The rule a writing walk writes: ended in a replay too (`close` leaves a replay's other writes out).
        self.out.close(&mut self.prog, o, false);
        Ok(())
    }

    /// Leaves the open rule out (an error while it was written).
    fn drop_rule(&mut self) {
        if let Some(Sink::Rule(o, ..)) = self.open.0.take() {
            self.prog.abandon_rule(o);
        }
    }

    /// Runs alternative `i` of a lowering told to write alternative `pick`: its literals are written (`emit`) only
    /// when it is the one; every alternative runs, so the names each makes replay in order.
    fn alt(&mut self, i: usize, pick: usize, f: impl FnOnce(&mut Self) -> Result<(), Error>) -> Result<(), Error> {
        let off = self.off;
        self.off = off || i != pick;
        let r = f(self);
        self.off = off;
        r
    }

    /// Where the walk is in its log: the next name a replay reads, or the next one the deciding walk makes.
    fn position(&self) -> usize {
        self.replay.unwrap_or(self.log.len())
    }

    /// Ends rule `o`, open on the header (`Builder::open_rule`), as one the walk wrote; left out in a replay.
    fn close(&mut self, o: crate::code_rule_dsl::logic::program_image::Open) {
        if self.replay.is_some() {
            self.prog.abandon_rule(o);
        } else {
            self.out.close(&mut self.prog, o, false);
        }
    }

    /// A helper relation is named at the walk's end by its content (`name_helpers`), so two of the same stem, columns,
    /// rules and fields are one. Each occurrence made its own: the two contexts of a rule's two aggregates over the
    /// same variables were two in most of dl1's 44 policies, and `congruence` merged them back after lowering
    /// (decision 0225 §6). An aggregate's helper, which demand narrows by its readers, has its readers' heads in its
    /// stem (`aggregate`).
    /// Helper `name(vars)` of stem `stem`: a rule per combination of conjunction `lits` (decided as `decided`,
    /// `decide_conjunction`), its columns typed by what its rules say (`Scan`); one with an equal one made before at
    /// the walk's end (`name_helpers`). Its head's arguments.
    fn helper_of(&mut self, name: &str, stem: &str, vars: &[String], decided: (usize, usize, usize), lits: &[LitAt], context: &BTreeSet<String>) -> Result<Vec<Tm>, Error> {
        let args: Vec<Tm> = vars.iter().map(|c| self.var_tm(c)).collect();
        let scan = self.write_combinations(decided, name, &args, &[], lits, context)?;
        if self.replay.is_none() {
            self.prog.declare_cols(name, vars.iter().map(|c| (c.clone(), scan.type_of(c))));
            self.once.push((name.to_owned(), stem.to_owned(), decided.1));
        }
        Ok(args)
    }

    /// `v`, the walk's version, its helpers named by their content or their module (`content_names`): helpers of one
    /// name are one, the later's rules and declaration left out (`relinked`), the `must`/`may` rules' places moved
    /// past them (`moved_past`). The walk's numbers are then spent: `named` holds the helpers, and the counter starts
    /// again, so a pass after the link numbers its own helpers whatever was linked (decision 0639 §4).
    fn name_helpers(&mut self, v: std::sync::Arc<crate::code_rule_dsl::logic::program_image::Version>) -> Result<std::sync::Arc<crate::code_rule_dsl::logic::program_image::Version>, Error> {
        let _naming = crate::code_rule_dsl::logic::profile::span(|| "name the helpers by content".to_owned());
        let (names, _) = content_names(&v, &self.made, &self.once)?;
        let mut rename: std::collections::HashMap<String, String> = std::collections::HashMap::new();
        let mut merged: Vec<(String, String, usize)> = Vec::new();
        let mut seen: BTreeSet<String> = BTreeSet::new();
        for (stem, n) in &self.made {
            let old = format!("rr_{stem}{n}");
            let Some(new) = names.get(&old) else { continue };
            if seen.insert(new.clone()) {
                rename.insert(old, new.clone());
                self.named.push(new.clone());
            } else {
                let k = v.rules().filter(|r| v.rel_name(r.head().rel()) == old).count();
                merged.push((old, new.clone(), k));
            }
        }
        self.modal = moved_past(&v, &merged, std::mem::take(&mut self.modal));
        self.made.clear();
        self.once.clear();
        self.next = 0;
        if rename.is_empty() && merged.is_empty() {
            return Ok(v);
        }
        relinked(&v, &rename, &merged)
    }

    /// States on the header the fields the walk's declarations edited (`DeclFields`).
    fn state_decl_fields(&mut self) {
        let DeclFields { qualifiers, tapes, column_types, lattice } = std::mem::take(&mut self.decl_fields);
        if qualifiers.is_some() {
            self.dirty_qualifiers = true;
        }
        if tapes.is_some() {
            self.dirty_tapes = true;
        }
        if column_types.is_some() {
            self.dirty_column_types = true;
        }
        if lattice.is_some() {
            self.dirty_lattice = true;
        }
        let mut f = self.prog.fields();
        if let Some(q) = qualifiers {
            f.set_field(Field::Qualifiers(&q));
        }
        if let Some(t) = tapes {
            f.set_field(Field::Tapes(&t));
        }
        if let Some(t) = column_types {
            f.set_field(Field::ColumnTypes(&t));
        }
        if let Some(d) = lattice {
            f.set_field(Field::Lattice(&d));
        }
    }

    fn has_native(&self, rel: &str) -> bool {
        self.own_natives.contains_key(rel) || self.seed_natives.as_deref().is_some_and(|m| m.contains_key(rel))
    }

    fn get_native(&self, rel: &str) -> Option<&Native> {
        self.own_natives.get(rel).or_else(|| self.seed_natives.as_deref().and_then(|m| m.get(rel)))
    }

    fn find_native(&self, native: &Native) -> Option<String> {
        self.own_natives
            .iter()
            .find(|(_, n)| *n == native)
            .or_else(|| self.seed_natives.as_deref().and_then(|m| m.iter().find(|(_, n)| *n == native)))
            .map(|(name, _)| name.clone())
    }

    fn add_native(&mut self, rel: &str, native: Native) {
        self.own_natives.insert(rel.to_owned(), native.clone());
        self.prog.set_native(rel, native);
    }

    fn decl(&mut self, name: String, cols: Vec<(String, String)>, tail: &[String]) -> Result<(), Error> {
        use crate::code_rule_dsl::logic::front::ast::{BY_PATH, KEYED, SETTING};
        let mut widen = None;
        let mut words = tail.iter().peekable();
        while let Some(w) = words.next() {
            match w.as_str() {
                // `must, may`: three-valued (`three_valued`).
                "must" | "may" | "," => {
                    self.three.insert(name.clone());
                }
                // Open to the rules and facts of the files that include its own (decision 0263): checked on reading.
                // A library's (not core's, whose `env`, `option` and `load` the engine gives) is kept as a word of the
                // relation's, as the qualifiers are, through module images and links: where the whole program is known
                // (`plan::corpus::link`), one that nothing states is stated empty (decision 0677).
                "extensible" if self::core::is_core(&name) => {}
                // Where the relation's rows are placed (decision 0710): the project's settings, by key or by a file's
                // path, the latter with the column naming the key its file reads (`by_path 1`).
                w @ ("extensible" | SETTING | KEYED) => {
                    self.decl_fields.qualifiers(&self.prog).entry(name.clone()).or_default().insert(w.to_owned());
                }
                BY_PATH => {
                    let word = by_path_word(&name, cols.len(), words.next_if(|k| k.parse::<usize>().ok().is_some()))?;
                    self.decl_fields.qualifiers(&self.prog).entry(name.clone()).or_default().insert(word);
                }
                "widen" => widen = Some(words.next().and_then(|k| k.parse::<u32>().ok()).ok_or_else(|| Error::Syntax(format!("{name}: `widen` needs a count")))?),
                // What the relation keeps (decision 0099): an override of the planner's choice.
                q if crate::code_rule_dsl::logic::front::QUALIFIERS.contains(&q) => {
                    let own = self.decl_fields.qualifiers(&self.prog).entry(name.clone()).or_default();
                    own.insert(q.to_owned());
                    for (a, b) in [("inline", "no_inline"), ("magic", "no_magic"), ("inline", "magic"), ("reach", "no_reach")] {
                        if own.contains(a) && own.contains(b) {
                            return Err(Error::Syntax(format!(".decl {name}: `{a}` and `{b}` together")));
                        }
                    }
                }
                other => return not_yet(format!("`{other}` on .decl {name}")),
            }
        }
        if name == "docof" {
            self.docof_of_locs = cols.first().is_some_and(|(_, t)| matches!(t.as_str(), "place" | "loc"));
        }
        let mut out = Vec::new();
        for (i, (c, t)) in cols.iter().enumerate() {
            if t == "tape" {
                self.decl_fields.tapes(&self.prog).entry(name.clone()).or_default().insert(i);
            }
            if kept_as_declared(t) {
                self.decl_fields.column_types(&self.prog).entry(name.clone()).or_default().insert(i, t.clone());
            }
            let Some(lattice) = t.strip_suffix("<>") else {
                out.push((c.clone(), ty(t)));
                continue;
            };
            if i + 1 != cols.len() {
                return Err(Error::Syntax(format!("{name}: the lattice column {c} must be the last")));
            }
            let (column, merge) = match self.lattices.get(lattice) {
                Some((base, lub)) => (base.clone(), Some(lub.clone())),
                None if matches!(lattice, "flat" | "min" | "max") => (lattice.to_owned(), None),
                // The first of a group in shortlex order (`first`, decision 0515): the engine's own join.
                None if lattice == "shortlex_min" => ("sym".to_owned(), Some("shortlex_min".to_owned())),
                None => return Err(Error::Syntax(format!("{name}: no .lattice {lattice}"))),
            };
            let decl = LatticeDecl { keys: i, ty: column.clone(), merge, widen };
            self.decl_fields.lattice(&self.prog).insert(name.clone(), decl);
            out.push((c.clone(), column));
        }
        if widen.is_some() && !self.decl_fields.lattice(&self.prog).contains_key(&name) {
            return Err(Error::Syntax(format!("{name}: `widen` on a relation with no lattice column")));
        }
        self.prog.declare_cols(&name, out);
        Ok(())
    }

    /// `.violation V(at, …)`: V is an output relation, and each of its rows is a finding (`findings`). Its
    /// `suppress` and `fix` lines and `code {c} in "re"` are settings of the findings layer, as `.mode` is:
    /// `suppress V tool "rule", … [over {c}]`, `fix V [safe] F "title"` and `code_in V "re"`.
    #[allow(clippy::too_many_arguments)]
    fn violation(&mut self, t: &super::from_tape::Tape<'_>, s: u32) -> Result<(), Error> {
        use super::tape::{Field as F, Kind as K};
        let (name, cols, message) = t.violation(s)?;
        let Some((_, at)) = cols.first() else { return Err(Error::Syntax(format!(".violation {name} has no `at` column"))) };
        let node = at_is_node(&name, at)?;
        let column = |c: &str| cols.iter().position(|(n, _)| n == c).ok_or_else(|| Error::Syntax(format!(".violation {name}: no column {c}")));
        let tag = match t.all(s, F::Tag).last() {
            Some(x) => Some(column(&t.brace_column(t.one(x, F::Column)?))?),
            None => None,
        };
        // `code {column} in "re"` or `code "C"`: the last one written.
        let (mut code, mut code_in) = (FindingCode::Name, None);
        for c in t.all(s, F::Code) {
            if t.is(c, K::CodeColumn) {
                code = FindingCode::Column(column(&t.brace_column(t.one(c, F::Column)?))?);
                code_in = t.get(c, F::Codes).map(|x| t.string(x)).transpose()?;
            } else {
                code = FindingCode::Constant(t.string(c)?);
            }
        }
        for l in t.all(s, F::Suppress) {
            let tool = t.name(l, F::Tool)?;
            let raw_rules = t.all(l, F::Rule).map(|r| t.string(r)).collect::<Result<Vec<_>, _>>()?;
            let over_col = t.get(l, F::Over).map(|o| t.brace_column(o));
            self.check_suppress(&name, &cols, &tool, &raw_rules, over_col.as_deref())?;
            let rules = raw_rules.iter().map(|r| quote(r)).collect::<Vec<_>>().join(", ");
            let over = over_col.map(|c| format!(" over {{{c}}}")).unwrap_or_default();
            self.prog.push_setting("suppress".to_owned(), format!("{name} {tool} {rules}{over}"));
        }
        for f in t.all(s, F::Fix) {
            let safe = if t.has_token(f, "safe") { "safe " } else { "" };
            self.prog.push_setting("fix".to_owned(), format!("{name} {safe}{} {}", t.name(f, F::Relation)?, quote(&t.string(t.one(f, F::Description)?)?)));
        }
        if let Some(re) = code_in {
            self.prog.push_setting("code_in".to_owned(), format!("{name} {}", quote(&re)));
        }
        // `cross_file` (decision 0729 rule 3): the finding is the run's, its rows the cross part's, as a `.decl`'s.
        let cross = t.all(s, F::Modifier).any(|m| t.text(m) == "cross_file");
        self.violations.push(Violation { name: name.clone(), arity: cols.len(), code, node, places: false, columns: cols.clone(), message, tag, cross });
        let qualifiers = if cross { vec!["cross_file".to_owned()] } else { Vec::new() };
        self.decl(name.clone(), cols, &qualifiers)?;
        self.prog.fields().add_output(&name);
        Ok(())
    }

    /// A `suppress` line names a linter of `SUPPRESS_TOOLS`, names it reads as the JSON rule's `suppress` does
    /// (`suppress_spec`), a linter the family of the policy's `.language` (stated before it) honours, as compiling a
    /// JSON rule checks, and its `over` a column of `cols`: lowering refuses another, which the run would refuse or
    /// drop nothing by.
    fn check_suppress(&self, name: &str, cols: &[(String, String)], tool: &str, rules: &[String], over: Option<&str>) -> Result<(), Error> {
        if !SUPPRESS_TOOLS.iter().any(|(t, _, _)| *t == tool) {
            let tools = SUPPRESS_TOOLS.iter().map(|(t, _, _)| *t).collect::<Vec<_>>().join(", ");
            return Err(Error::Syntax(format!(".violation {name}: suppress {tool}: no linter of that name (one of {tools})")));
        }
        if !crate::code_rule_dsl::suppress::Suppression::all().is_empty() {
            let names: Vec<&str> = rules.iter().map(String::as_str).collect();
            let spec = suppress_spec(tool, &names)
                .expect("checked tool")
                .map_err(|e| Error::Syntax(format!(".violation {name}: suppress {tool}: {e}")))?;
            if let Some((language, family)) = self.policy_family()
                && let Some(linter) = spec.requested().find(|&linter| !family.honours(linter))
            {
                return Err(Error::Syntax(format!(".violation {name}: suppress {tool}: {}; a {language} policy has none", linter.detail())));
            }
        }
        if let Some(c) = over
            && !cols.iter().any(|(n, _)| n == c)
        {
            return Err(Error::Syntax(format!(".violation {name}: no column {c}")));
        }
        Ok(())
    }

    /// The policy's `.language`, as the run reads it (the first `language` setting), and the family whose files it
    /// reads: a code-rule language's, else a dialect label's (`tsx`). `None` for no `.language` or a name that is
    /// neither.
    fn policy_family(&self) -> Option<(String, crate::code_rule_dsl::language::Family)> {
        use crate::code_rule_dsl::language::{CodeRuleLanguage, Family, dialect_by_label};
        let settings = self.prog.settings();
        let language = settings.iter().find(|(key, _)| key == "language").map(|(_, text)| text.trim().trim_matches('"').to_owned())?;
        let family = match CodeRuleLanguage::parse(&language) {
            Some(code_rule) => code_rule.family(),
            None => Family::of(dialect_by_label(&language)?),
        };
        Some((language, family))
    }

    /// A clause of constant heads: its facts.
    fn facts_at(&self, heads: &[HeadAt]) -> Option<Vec<(String, Vec<Value>)>> {
        heads
            .iter()
            .map(|h| {
                let row = h
                    .args
                    .iter()
                    .map(|a| match self.tv(a) {
                        T::Num(n) => Some(Value::Int(n)),
                        T::Str(s) => Some(Value::Str(s.into())),
                        _ => None,
                    })
                    .collect::<Option<Vec<_>>>()?;
                h.modal.is_none().then(|| (h.rel.clone(), row))
            })
            .collect()
    }

    /// `body` of a clause of `heads`, read without the negation of a first-of-a-group relation's later-relation
    /// (decision 0515, `first::Firsts::without`): the lattice keeps the group's first instead.
    fn read_without(&self, heads: &[&str], body: &mut Vec<LitAt>) {
        let [h] = heads else { return };
        let Some(later) = self.without.get(*h) else { return };
        body.retain(|l| !matches!(self.lit(l), L::Atom { rel, neg: true, .. } if rel == *later));
    }

    /// Clause `st` (no edits), its heads and body read off its tape: each rule written as it is made.
    fn clause(&mut self, st: &Stmt) -> Result<(), Error> {
        fn binds_top(me: &Lowerer, lits: &[LitAt]) -> bool {
            lits.iter().any(|l| match me.lit(l) {
                L::Atom { neg: false, args, .. } => args.iter().any(|a| matches!(me.tv(a), T::Var(v) if v == "top")),
                L::Group { alts, neg: false } => alts.iter().any(|a| binds_top(me, a)),
                _ => false,
            })
        }
        self.start_clause(st.file().clone());
        let c = st.node();
        let heads = self.heads_at(c);
        let mut body: Vec<LitAt> = self.tape().get(c, super::tape::Field::Body).map_or_else(Vec::new, |b| self.body_at(b, 0));
        self.read_without(&heads.iter().map(|h| h.rel.as_str()).collect::<Vec<_>>(), &mut body);
        if self.native_definition(&heads, &body) {
            return Ok(());
        }
        self.top_is_var = binds_top(self, &body);
        self.heads = heads.iter().map(|h| h.rel.clone()).collect();
        self.head_vars = {
            let mut v = Vec::new();
            heads.iter().flat_map(|h| &h.args).for_each(|a| self.term_vars(a, &mut v));
            v.into_iter().collect()
        };
        self.first_atom = match body.first().map(|l| self.lit(l)) {
            Some(L::Atom { rel, neg: false, .. }) => Some(rel),
            _ => None,
        };
        // The deciding walk (decision 0276 A3.3): each literal's count of alternatives. Each combination is written by
        // a walk that replays it and takes one alternative of each literal.
        self.log.clear();
        self.replay = None;
        let (heads, combinations) = self.clause_put(heads, body.clone(), usize::MAX)?;
        for head in &heads {
            if let Some(m) = &head.modal
                && !self.three.contains(&head.rel)
            {
                return Err(Error::Syntax(format!("`{m}` head {}: the relation is not declared `must, may`", head.rel)));
            }
            // `V(@place(path, line), …)` for a `.violation V`: a row of V's place relation.
            let mut rel = head.rel.clone();
            let mut written = head.args.clone();
            // `V(@git_commit_location(repo, commit[, field]), …)` for a `.violation V`: a row of V's commit location
            // relation, at a commit and no file's line.
            let mut made: Option<Vec<Tm>> = None;
            if let Some(T::Call { name, functor: true, args: at }) = head.args.first().map(|a| self.tv(a))
                && name == "git_commit_location"
            {
                if !self.violations.iter().any(|v| v.name == head.rel) {
                    return Err(Error::Syntax("@git_commit_location belongs in a violation head".to_owned()));
                }
                let (repo, commit, field) = match at.as_slice() {
                    [repo, commit] => (repo, commit, None),
                    [repo, commit, field] => (repo, commit, Some(field)),
                    _ => return Err(Error::Syntax("@git_commit_location takes a repository, a commit and an optional field".to_owned())),
                };
                rel = commit_location_relation(&head.rel);
                if self.columns_of(&rel).is_none() {
                    let mut cols: Vec<(String, String)> = [("repository", "sym"), ("commit", "sym"), ("has_field", "int"), ("field", "sym")].into_iter().map(|(c, t)| (c.to_owned(), t.to_owned())).collect();
                    cols.extend(self.columns_of(&head.rel).expect("a `.violation` is declared").into_iter().skip(1));
                    self.prog.declare_cols(&rel, cols);
                }
                let field = match field {
                    Some(f) => self.term_tm(f)?,
                    None => self.str_tm(""),
                };
                let mut args = vec![self.term_tm(repo)?, self.term_tm(commit)?, Tm::Int(i64::from(at.len() == 3)), field];
                for a in head.args.iter().skip(1) {
                    args.push(self.term_tm(a)?);
                }
                made = Some(args);
            } else if let Some(T::Call { name, functor: true, args: place }) = head.args.first().map(|a| self.tv(a))
                && name == "place"
                && let Some(k) = self.violations.iter().position(|v| v.name == head.rel)
            {
                let [path, line] = place.as_slice() else { return Err(Error::Syntax("@place takes a path and a line".to_owned())) };
                if !self.violations[k].places {
                    self.violations[k].places = true;
                    let mut cols = vec![("path".to_owned(), "sym".to_owned()), ("line".to_owned(), "int".to_owned())];
                    cols.extend(self.columns_of(&head.rel).expect("a `.violation` is declared").into_iter().skip(1));
                    self.prog.declare_cols(&place_relation(&head.rel), cols);
                    // A finding declared `cross_file`: its places are the run's too (decision 0729 rule 3).
                    if self.violations[k].cross {
                        self.prog.fields().add_qualifiers(&[(place_relation(&head.rel).as_str(), "cross_file")]);
                    }
                }
                rel = place_relation(&head.rel);
                written = [path.clone(), line.clone()].into_iter().chain(head.args.iter().skip(1).cloned()).collect();
            }
            let args = match made {
                Some(args) => args,
                None => written.iter().map(|a| self.term_tm(a)).collect::<Result<Vec<_>, _>>()?,
            };
            for k in 0..combinations {
                // The empty value's variables, of the combination's literals (a scan of them), then its rule.
                self.subs.truncate(1);
                let heads = self.heads_at(c);
                let unset = self.scan_alternative(0, |me| me.clause_put(heads, body.clone(), k).map(|(_, n)| n))?.unset_vars?;
                if let Some(m) = &head.modal {
                    self.modal.insert(self.written(), m.clone());
                }
                self.begin_rule(&rel, args.clone(), unset);
                self.subs.truncate(1);
                let heads = self.heads_at(c);
                self.replay = Some(0);
                let r = self.clause_put(heads, body.clone(), k);
                self.replay = None;
                if let Err(e) = r {
                    self.drop_rule();
                    return Err(e);
                }
                self.end_rule()?;
            }
        }
        Ok(())
    }

    /// A clause's heads, each argument read under the substitution its hoisting made, and its body's count of
    /// combinations, writing combination `k` (`conjunction_put`): the aggregates in the heads' arguments hoisted into
    /// the body (`cc(f, 1 + count : { … })` is a variable the body binds).
    fn clause_put(&mut self, heads: Vec<HeadAt>, mut body: Vec<LitAt>, k: usize) -> Result<(Vec<HeadAt>, usize), Error> {
        let mut sub = None;
        for a in heads.iter().flat_map(|h| h.args.iter()) {
            self.hoist(a, 0, &mut sub, &mut body, true);
        }
        let s = sub.unwrap_or(0);
        let heads: Vec<HeadAt> = heads.into_iter().map(|h| HeadAt { args: h.args.into_iter().map(|a| reads::with_sub_at(a, s)).collect(), ..h }).collect();
        let mut outer = Vec::new();
        heads.iter().flat_map(|h| &h.args).for_each(|a| self.term_vars(a, &mut outer));
        let n = self.conjunction_put(&body, &outer.into_iter().collect(), k)?;
        Ok((heads, n))
    }

    /// A conjunction (`context`: the variables used outside it), writing its combination `k` (one alternative of each literal, the first literal's the most
    /// significant; none past its count): its count of combinations. A literal of many is outlined past OUTLINE_PAST
    /// (decision 0276 A3.4: its literals' counts are logged for a replay to split `k` by).
    fn conjunction_put(&mut self, lits: &[LitAt], context: &BTreeSet<String>, k: usize) -> Result<usize, Error> {
        // An aggregate inside a term (`n = count : { … } + 1`) is a variable bound beside it.
        let mut hoisted = Vec::new();
        for lit in lits {
            let base = reads::sub_of_lit(lit);
            let mut sub = None;
            match self.lit(lit) {
                L::Atom { args, .. } => args.iter().for_each(|a| self.hoist(a, base, &mut sub, &mut hoisted, true)),
                L::Cmp { l, r, .. } => {
                    // `count : { … } = count : { … }`: the right one gets a variable.
                    let both = matches!((self.tv(&l), self.tv(&r)), (T::Agg { .. }, T::Agg { .. }));
                    self.hoist(&l, base, &mut sub, &mut hoisted, false);
                    self.hoist(&r, base, &mut sub, &mut hoisted, both);
                }
                L::Pattern { .. } | L::Group { .. } => {}
            }
            hoisted.push(sub.map_or_else(|| lit.clone(), |s| reads::with_sub(lit, s)));
        }
        let lits = hoisted.as_slice();
        // The literals' counts: logged by the deciding walk, read back by a replay.
        let slot = self.position();
        let logged = match self.replay.as_mut() {
            Some(at) => {
                let Some(Logged::Counts(c)) = self.log.get(*at).cloned() else { panic!("a replayed conjunction reads its literals' counts") };
                *at += 1;
                Some(c)
            }
            None => {
                self.log.push(Logged::Counts(Vec::new()));
                None
            }
        };
        let mut picks = vec![usize::MAX; lits.len()];
        if let Some(c) = &logged
            && k < c.iter().map(|(n, _)| n).product()
        {
            let mut rest = k;
            for (p, (n, _)) in picks.iter_mut().zip(c).rev() {
                *p = rest % n;
                rest /= n;
            }
        }
        let mut combinations = 1;
        let mut counts = Vec::with_capacity(lits.len());
        for (i, lit) in lits.iter().enumerate() {
            // The variables used outside this literal, which an aggregate inside it is correlated on.
            let mut outer: Vec<String> = context.iter().cloned().collect();
            lits.iter().enumerate().filter(|(j, _)| *j != i).for_each(|(_, l)| self.scope_vars(l, &mut outer));
            let outer: BTreeSet<String> = outer.into_iter().collect();
            let enclosing = self.siblings.clone();
            self.siblings = lits.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, l)| l.clone()).chain(enclosing.iter().cloned()).collect();
            let start = self.position();
            let outlined = match &logged {
                Some(c) => c[i].1,
                None => false,
            };
            let r = if outlined { Ok(usize::MAX) } else { self.literal_put(lit, &outer, picks[i]) };
            self.siblings = enclosing;
            let mut n = r?;
            // Alternatives multiply: `(a ; b), (c ; d)` is four rules, and `within_stop` is two. Past OUTLINE_PAST of
            // them, a literal's alternatives are a helper relation (`outline_put`), and `within_stop(n, a, S)` over a kind
            // set is one atom of `rr_wstop_<S>`, S's relation (`within_stop_relation`). A nest of them was otherwise
            // exponential: a Rust policy of 200 lines lowered to 101,423 rules. Below it, they stay in the rule, whose
            // own literals narrow each.
            let outline = outlined || (logged.is_none() && combinations * n > OUTLINE_PAST && n > 1);
            if outline {
                let enclosing = self.siblings.clone();
                self.siblings = lits.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, l)| l.clone()).chain(enclosing.iter().cloned()).collect();
                // A replay has not lowered it yet: it runs to the literal's end, writing nothing.
                let decided = if outlined { self.decide(|me, p| me.literal_put(lit, &outer, p)) } else { Ok((start, n, self.position())) };
                let r = decided.and_then(|decided| {
                    if let L::Atom { rel, args, neg: false } = self.lit(lit)
                        && rel == "within_stop"
                        && let [n, a, stop] = args.as_slice()
                        && self.node_set(stop).is_none()
                    {
                        let r = self.within_stop_relation(stop)?;
                        let args = vec![self.term_tm(n)?, self.term_tm(a)?];
                        self.alt(0, picks[i], |me| me.emit_atom(&r, args, false, false))?;
                        Ok(1)
                    } else {
                        let mut used: Vec<String> = context.iter().cloned().collect();
                        lits.iter().enumerate().filter(|(j, _)| *j != i).for_each(|(_, l)| self.scope_vars(l, &mut used));
                        let used: BTreeSet<String> = used.into_iter().collect();
                        self.outline_put(decided, &used, picks[i], |me, p| me.literal_put(lit, &outer, p))
                    }
                });
                self.siblings = enclosing;
                n = r?;
            }
            combinations *= n;
            counts.push((n, outline));
        }
        if logged.is_none() {
            self.log[slot] = Logged::Counts(counts);
        }
        Ok(combinations)
    }

    /// Each aggregate inside term `a` (and `a` itself when `whole`) as a fresh variable, bound by `v = aggregate` in
    /// `out`. The variable stands in the term's place under substitution set `sub`, made over `base` at the first
    /// term moved.
    fn hoist(&mut self, a: &At, base: u32, sub: &mut Option<u32>, out: &mut Vec<LitAt>, whole: bool) {
        let At::Node(n, _) = a else { return };
        let n = *n;
        let place = |me: &mut Self, sub: &mut Option<u32>, stem: &str| -> u32 {
            let v = me.fresh(stem);
            let s = *sub.get_or_insert_with(|| me.new_sub(base));
            me.set_sub(s, n, v);
            s
        };
        match self.tv(&At::Node(n, sub.unwrap_or(base))) {
            T::Agg { .. } if whole => {
                let s = place(self, sub, "agg");
                out.push(LitAt::Bound(n, s));
            }
            // A tape operation (decision 0058 §4) is a value the engine makes on demand: `t = @parse(g, x)` is
            // `parse_of(x, g, t)`, `x = @unparse(t)` is `unparse_of(t, x)`, `t3 = @splice(t, n, t2)` is
            // `splice_of(t, n, t2, t3)`.
            T::Call { name, functor: true, args } if TAPE_OPS.iter().any(|(f, k, _, _)| *f == name && *k == args.len()) => {
                for x in &args {
                    self.hoist(x, base, sub, out, true);
                }
                let &(_, _, rel, cols) = TAPE_OPS.iter().find(|(f, k, _, _)| *f == name && *k == args.len()).expect("matched");
                let s = place(self, sub, "tape");
                out.push(LitAt::Op(n, s));
                self.uses.insert(rel.to_owned());
                if !self.has_input(rel) {
                    self.prog.fields().add_input(rel);
                    self.prog.declare_cols(rel, cols.iter().copied());
                    self.dirty_tapes = true;
                    self.prog.edit(|b| b.tapes(), |t| Field::Tapes(t), |t| t.entry(rel.to_owned()).or_default().extend(super::tape_type::tape_columns(rel)));
                }
            }
            // `@tree_digest(n)` reads the tree: a variable bound by the engine's `tree_digest(n, h)`, the digest's 64-bit
            // value (a number; `@tree_digest_hex(n)`, a node read, spells all 64 digits).
            T::Call { name, functor: true, args } if name == "tree_digest" && args.len() == 1 => {
                self.hoist(&args[0], base, sub, out, true);
                let s = place(self, sub, "digest");
                out.push(LitAt::Op(n, s));
                self.uses.insert("tree_digest".to_owned());
                if !self.has_input("tree_digest") {
                    self.prog.fields().add_input("tree_digest");
                    self.prog.declare_cols("tree_digest", [("n", "node"), ("s", "int")]);
                }
            }
            T::Call { args, .. } => args.iter().for_each(|x| self.hoist(x, base, sub, out, true)),
            T::Bin { l, r, .. } => {
                self.hoist(&l, base, sub, out, true);
                self.hoist(&r, base, sub, out, true);
            }
            T::Neg(x) => self.hoist(&x, base, sub, out, true),
            _ => {}
        }
    }

    /// Literal `lit`, writing its alternative `pick` (`alt`; none past its count): its count of alternatives.
    fn literal_put(&mut self, lit: &LitAt, outer: &BTreeSet<String>, pick: usize) -> Result<usize, Error> {
        let str_of = |me: &Self, a: &At| match me.tv(a) {
            T::Str(s) => Some(s),
            _ => None,
        };
        let var_of = |me: &Self, a: &At| match me.tv(a) {
            T::Var(v) => Some(v),
            _ => None,
        };
        // A literal of one alternative: its lowering writes it when it is the one picked.
        let one = |me: &mut Self, f: &mut dyn FnMut(&mut Self) -> Result<(), Error>| -> Result<usize, Error> {
            me.alt(0, pick, |me| f(me))?;
            Ok(1)
        };
        match self.lit(lit) {
            L::Group { alts, neg: false } => {
                if let Some(n) = self.test_set(&alts, false, pick)? {
                    return Ok(n);
                }
                // `(a ; b)`: each alternative's combinations, in turn.
                let mut offset = 0;
                for alt in &alts {
                    let k = pick.checked_sub(offset).unwrap_or(usize::MAX);
                    offset += self.conjunction_put(alt, outer, k)?;
                }
                Ok(offset)
            }
            L::Group { alts, neg: true } => {
                if let Some(n) = self.test_set(&alts, true, pick)? {
                    return Ok(n);
                }
                // `!(a, b)`: no row of the conjunction, through a helper relation of the variables it shares with the
                // rule; `!(a ; b)` is `!a, !b`.
                let mut out = Vec::new();
                for alt in &alts {
                    out.push(self.negated_conjunction(alt, outer)?);
                }
                one(self, &mut |me| out.iter().try_for_each(|(rel, args)| me.emit_atom(rel, args.clone(), true, false)))
            }
            L::Pattern { subject, pattern, selector, neg } => one(self, &mut |me| me.pattern(&subject, &pattern, selector.as_deref(), neg)),
            L::Atom { rel, args, neg } if matches!(rel.as_str(), "nearest" | "inside" | "has" | "within_stop") && args.len() == 3 && self.node_set(&args[2]).is_some() => self.node_axis(&rel, &args, neg, outer, pick),
            L::Atom { rel, args, neg } if matches!(rel.as_str(), "within" | "within_stop") => self.within_put(&rel, &args, neg, pick),
            L::Atom { rel, args, neg } if rel == "split_dot" => self.split_dot(&args, neg, pick),
            // `match_all("re", sp, m)` (three arguments: each match in span sp, a span m, as the linter's regex finds
            // them) and `match_group` are relations the batches make (`facts::vtab::syntax`'s `Extra`); the symbol
            // forms of `match_all` (two or five arguments) and a `match` with captures are the text layer's (0054).
            L::Atom { rel, args, neg: false }
                if rel == "match_all" && args.len() != 3 || rel == "match" && args.len() == 2 && str_of(self, &args[0]).is_some_and(|re| !groups(&re).is_empty()) =>
            {
                one(self, &mut |me| me.text_matches(&rel, &args))
            }
            // `match_all("re", n, m)` over a node a sibling binds to a kind (`kind(n, "arguments")`): `rx_span`'s
            // matches in the node, m each match, its groups bound with it. A `source`, `src_line` or comment span, or a
            // column of a derived relation (which may hold such spans), is the batch's `matchall_` relations'.
            L::Atom { rel, args, neg: false }
                if rel == "match_all"
                    && args.len() == 3
                    && str_of(self, &args[0]).is_some()
                    && var_of(self, &args[1]).is_some_and(|n| {
                        matches!(self.written_rel(lit).as_deref(), Some("node_regex_match" | "match_regex_match"))
                            || (self.span_container(&n).is_none() && self.kind_bound(&n))
                    }) =>
            {
                one(self, &mut |me| me.node_matches(&args))
            }
            // A text test on a node or span tests its text (`core.rerail`).
            L::Atom { rel, args, neg } if test_of(&rel).is_some() && args.len() == 2 && var_of(self, &args[1]).is_some_and(|v| self.span_container(&v).is_some() || self.node_typed(&v)) => {
                one(self, &mut |me| me.text_test(&rel, &args, neg))
            }
            // `!match_all("re", s)`: no match anywhere in s, a search (captures bind nothing outside the `!`).
            L::Atom { rel, args, neg: true } if rel == "match_all" && args.len() != 3 => {
                let (Some(re), [_, s]) = (args.first().and_then(|a| str_of(self, a)), args.as_slice()) else {
                    return Err(Error::Syntax("match_all takes a regex and a text".to_owned()));
                };
                let test = Tm::CallAtom(self.prog.atom("rx"), vec![self.term_tm(s)?, self.str_tm(&re)]);
                one(self, &mut |me| me.emit_cmp(test.clone(), "=", Tm::Int(0)))
            }
            L::Atom { rel, args, neg } => one(self, &mut |me| me.atom_literal(&rel, &args, neg)),
            L::Cmp { l, op, r } => one(self, &mut |me| me.comparison(&l, op, &r, outer)),
        }
    }

    /// Atom `rel(args)` (negated: `neg`), and the demands it makes.
    fn atom_literal(&mut self, rel: &str, args: &[At], neg: bool) -> Result<(), Error> {
        // core.rerail's tree arithmetic (`earlier`, `precedes`, …) as the relations the engine has (`core`).
        if self.rewrite(rel, args, neg)? {
            return Ok(());
        }
        if !neg && matches!(rel, "parsed" | "sub_tape") {
            self.embed_demand(args)?;
        }
        if !neg && matches!(rel, "parse_of" | "splice_of") {
            self.value_demand(rel, args)?;
        }
        if let Some(demand) = world_demand(rel) {
            self.world_demand(demand, args)?;
        }
        self.atom(rel, args, neg)
    }

    /// `parsed(s, "g", r)` or `sub_tape(s, "g", t)` asks for the guest at s (decision 0055): `rr_embed_req(s, "g")`.
    /// A grammar that is not a constant asks for nothing: the atom reads the guests other rules or libraries asked for.
    fn embed_demand(&mut self, args: &[At]) -> Result<(), Error> {
        let [s, g, out] = args else { return Ok(()) };
        if !matches!(self.tv(s), T::Var(_)) || !matches!(self.tv(g), T::Str(_)) {
            return Ok(());
        }
        self.demand("rr_embed_req", &[(s.clone(), "node"), (g.clone(), "sym")], out, true)
    }

    /// A value a rule computes from a tape operation (decision 0058 §4) asks for it: `parse_of(x, g, t)` is
    /// `rr_parse_req(at, g, x)` (the text last, as it may hold a tab; `at` a location of the rule's context, so the
    /// demand is its document's), `splice_of(t, n, t2, t3)` is `rr_splice_req(n, t2)` (n names its tape).
    /// `unparse_of` asks for nothing: every guest and value has its text.
    fn value_demand(&mut self, rel: &str, args: &[At]) -> Result<(), Error> {
        match (rel, args) {
            ("parse_of", [x, g, t]) => self.demand("rr_parse_req", &[(At::Var(LOCATED.to_owned()), "int"), (g.clone(), "sym"), (x.clone(), "sym")], t, false),
            ("splice_of", [_, n, t2, t3]) => self.demand("rr_splice_req", &[(n.clone(), "node"), (t2.clone(), "sym")], t3, false),
            _ => Ok(()),
        }
    }

    /// A demand `req(given…)` over the rule's other literals that bind the given variables, those that do not read
    /// what is asked for (not `out`; with `guests`, no guest relation either: a guest is what they wait for). A value
    /// may be made from documents of earlier rounds (`@splice` of a node of a `@parse`), so its demand reads guests.
    /// The corpus runner runs these rules first, makes what is asked for and rebinds the batch with it. A given
    /// variable nothing else binds asks for nothing.
    fn demand(&mut self, req: &str, given: &[(At, &str)], out: &At, guests: bool) -> Result<(), Error> {
        if self.printed_demands.contains(req) {
            return Ok(());
        }
        let var_of = |me: &Self, t: &At| match me.tv(t) {
            T::Var(v) => Some(v),
            _ => None,
        };
        let vars: Vec<String> = given.iter().filter_map(|(t, _)| var_of(self, t)).collect();
        if given.iter().any(|(t, _)| !matches!(self.tv(t), T::Var(_) | T::Str(_))) {
            return Ok(());
        }
        // What reads the guest: the literals joined to `out` by variables other than the given ones, and the guest
        // relations.
        let mut reads = self.term_var_set(out);
        reads.retain(|x| !vars.contains(x));
        let guest_rel = |me: &Self, l: &LitAt| guests && matches!(me.lit(l), L::Atom { rel, .. } if GUEST_RELATIONS.contains(&rel.as_str()));
        let mut keep: Vec<bool> = self.siblings.iter().map(|l| !guest_rel(self, l)).collect();
        for l in self.siblings.iter().filter(|l| guest_rel(self, l)) {
            reads.extend(self.vars_of(l).into_iter().filter(|x| !vars.contains(x)));
        }
        loop {
            let mut grew = false;
            for (l, k) in self.siblings.iter().zip(keep.iter_mut()) {
                let vs = self.vars_of(l);
                if *k && vs.iter().any(|x| reads.contains(x)) {
                    *k = false;
                    reads.extend(vs.into_iter().filter(|x| !vars.contains(x)));
                    grew = true;
                }
            }
            if !grew {
                break;
            }
        }
        let saved = self.siblings.clone();
        let mut keep = keep.into_iter();
        self.siblings.retain(|_| keep.next().unwrap_or(false));
        // A wildcard in the context is a variable nothing else reads: named, it gives the file-local split the
        // context's location (`q(_, x)` reads q's rows of one document).
        let mut siblings = std::mem::take(&mut self.siblings);
        for l in &mut siblings {
            if let L::Atom { args, neg: false, .. } = self.lit(l) {
                let mut sub = None;
                let wild: Vector<u32> = args.iter().filter_map(|a| if let At::Node(w, _) = a && matches!(self.tv(a), T::Wild) { Some(*w) } else { None }).collect();
                for w in &wild {
                    let v = self.fresh("w");
                    let base = reads::sub_of_lit(l);
                    let s = *sub.get_or_insert_with(|| self.new_sub(base));
                    self.set_sub(s, *w, v);
                }
                if let Some(s) = sub {
                    *l = reads::with_sub(l, s);
                }
            }
        }
        self.siblings = siblings;
        // `LOCATED`: a location of the context, the document the demand is made in. A variable in a node column of a
        // kept atom, or a document of the chunk when the rule has no context.
        let located = given.iter().any(|(t, _)| matches!(self.tv(t), T::Var(v) if v == LOCATED));
        let mut given: Vec<(At, &str)> = given.to_vec();
        let mut every_chunk_doc = false;
        // The node whose document locates the request (`docof`), where its context locates it by a node.
        let mut node_doc: Option<String> = None;
        if located {
            // A value's demand reads only what its inputs are joined to: a demand may ask for more than the rule
            // reads, never less, and one connected context is one document's.
            let mut inputs: BTreeSet<String> = given.iter().filter_map(|(t, _)| var_of(self, t)).filter(|v| v != LOCATED).collect();
            let mut joined = vec![false; self.siblings.len()];
            loop {
                let mut grew = false;
                for (l, j) in self.siblings.iter().zip(joined.iter_mut()) {
                    let vs = self.vars_of(l);
                    if !*j && vs.iter().any(|v| inputs.contains(v)) {
                        *j = true;
                        inputs.extend(vs);
                        grew = true;
                    }
                }
                if !grew {
                    break;
                }
            }
            let mut joined = joined.into_iter();
            self.siblings.retain(|_| joined.next().unwrap_or(false));
            let loc = self.siblings.iter().find_map(|l| match self.lit(l) {
                L::Atom { rel, args, neg: false } => {
                    let decl = self.columns_of(rel.as_str());
                    let doc = crate::code_rule_dsl::logic::front::document_column(&rel);
                    // A document's key, or a node (`true`), whose document the request is keyed by (below).
                    args.iter().enumerate().find_map(|(c, a)| match self.tv(a) {
                        T::Var(v) if Some(c) == doc => Some((v, false)),
                        T::Var(v) if decl.as_ref().and_then(|d| d.get(c)).is_some_and(|(_, t)| t == "node") => Some((v, true)),
                        _ => None,
                    })
                }
                _ => None,
            });
            match loc {
                // A node's document, not the node: a node is numbered in its chunk and located only where a column
                // says `node` (decision 0724 §9), so the request's file was read off a chunk-local number, another
                // document's, and the chunk's rows went unattributed (`value_documents_are_memoised_…`).
                Some((v, true)) => {
                    given[0] = (At::Var(v.clone()), "int");
                    node_doc = Some(v);
                }
                Some((v, false)) => given[0] = (At::Var(v), "int"),
                None => {
                    given[0] = (At::Var("rr_demand_doc".into()), "int");
                    every_chunk_doc = true;
                }
            }
        }
        let vars: Vec<String> = given.iter().filter_map(|(t, _)| var_of(self, t)).filter(|v| v != "rr_demand_doc").collect();
        // Bound by a positive atom, or equal to a variable one binds (`t2 = rr_tape7`, a hoisted value).
        let binds = |v: &String| {
            let by_atom = |v: &String| self.siblings.iter().any(|l| matches!(self.lit(l), L::Atom { rel, neg: false, .. } if test_of(&rel).is_none() && rel != "earlier") && self.vars_of(l).contains(v));
            by_atom(v)
                || self.siblings.iter().any(|l| match self.lit(l) {
                    L::Cmp { l, op: "=", r } => match (self.tv(&l), self.tv(&r)) {
                        (T::Var(a), T::Var(b)) => (a == *v && by_atom(&b)) || (b == *v && by_atom(&a)),
                        _ => false,
                    },
                    _ => false,
                })
        };
        let all_bound = vars.iter().all(binds);
        // A demand of constants (`@parse("sql", "SELECT 1")`) is made where the rest of the rule holds (a nullary
        // context), or in every chunk when nothing else in the rule is independent of it.
        self.request_context = true;
        let ctx = if all_bound && !(vars.is_empty() && self.siblings.is_empty()) { Some(self.context(&vars)) } else { None };
        self.request_context = false;
        let every_chunk = every_chunk_doc || (all_bound && vars.is_empty() && ctx.is_none());
        self.siblings = saved;
        if !all_bound {
            return Ok(());
        }
        let ctx = ctx.transpose()?;
        self.uses.insert(req.to_owned());
        self.prog.declare_cols(req, given.iter().enumerate().map(|(i, (_, ty))| (format!("c{i}"), (*ty).to_owned())));
        let mut args: Vec<Tm> = given
            .iter()
            .map(|(t, _)| match self.tv(t) {
                T::Var(v) => self.var_tm(&v),
                T::Str(s) => self.str_tm(&s),
                _ => unreachable!("checked above"),
            })
            .collect();
        if node_doc.is_some() {
            args[0] = self.var_tm("rr_demand_at_doc");
        }
        self.fixed_rule_with(req, &args, true, |me| {
            if let Some((rel, args)) = ctx {
                me.emit_atom(&rel, args, false, false)?;
            }
            if let Some(n) = &node_doc {
                let of = vec![me.var_tm(n), me.var_tm("rr_demand_at_doc")];
                me.emit_atom("docof", of, false, false)?;
            }
            if every_chunk {
                let doc = vec![me.var_tm("rr_demand_doc"), Tm::Wild, Tm::Wild];
                me.emit_atom("doc", doc, false, false)?;
            }
            Ok(())
        });
        Ok(())
    }

    /// `dir_entry(d, …)` or `file_line(p, …)`, read or negated, asks for the listing of d or the lines of p (t21 E1):
    /// `rr_dir_req(d)` or `rr_file_req(p)` over the rule's other literals that bind it, those that read none of what
    /// the atom gives. The corpus runner answers the requests and runs the rules again (`corpus::world`). A key
    /// nothing else binds asks for nothing: the atom reads what other rules asked for.
    fn world_demand(&mut self, demand: &str, args: &[At]) -> Result<(), Error> {
        if self.printed_demands.contains(demand) {
            return Ok(());
        }
        let Some(key) = args.first() else { return Ok(()) };
        self.uses.insert(demand.to_owned());
        self.prog.declare_cols(demand, [("k", "sym")]);
        let s = match self.tv(key) {
            // A constant key is a rule binding it (`rr_dir_req(k) :- k = "sub"`), as a computed key's is: the request
            // is derived, so the cone of requests holds it and the load part asks it (decision 0065 §2a). Stated as a
            // fact, no rule derived it, and every part's check of what derives a request (the cone, a part's answers
            // and its asked record) left it out: the cross part read `dir_entry` unbound.
            T::Str(k) => {
                let head = [self.var_tm("k")];
                let (l, r) = (self.var_tm("k"), self.str_tm(&k));
                self.fixed_rule_with(demand, &head, true, |me| me.emit_cmp(l, "=", r));
                return Ok(());
            }
            T::Var(s) => s,
            _ => return Ok(()),
        };
        let s = &s;
        // What the atom gives: its other arguments' variables, and every literal joined to them.
        let mut reads: BTreeSet<String> = args[1..].iter().flat_map(|a| self.term_var_set(a)).collect();
        reads.remove(s);
        let mut keep: Vec<bool> = vec![true; self.siblings.len()];
        loop {
            let mut grew = false;
            for (l, k) in self.siblings.iter().zip(keep.iter_mut()) {
                let vars = self.vars_of(l);
                if *k && vars.iter().any(|x| reads.contains(x)) {
                    *k = false;
                    reads.extend(vars.into_iter().filter(|x| x != s));
                    grew = true;
                }
            }
            if !grew {
                break;
            }
        }
        let saved = self.siblings.clone();
        let mut keep = keep.into_iter();
        self.siblings.retain(|_| keep.next().unwrap_or(false));
        // Bound by an atom, or computed from what atoms bind (`d = cat(r, "/", p)`, or a `match`'s named group: `match("(?<d>.*)/[^/]*", p)`
        // is `d = @rx_group(p, …)` once lowered).
        let binds = self.siblings.iter().any(|l| match self.lit(l) {
            L::Atom { rel, neg: false, args, .. } if matches!(rel.as_str(), "match" | "match_all") => matches!(args.first().map(|a| self.tv(a)), Some(T::Str(re)) if groups(&re).contains(s)),
            L::Atom { rel, neg: false, .. } => test_of(&rel).is_none() && rel != "earlier" && self.vars_of(l).contains(s),
            L::Cmp { l, op: "=", r } => matches!(self.tv(&l), T::Var(v) if v == *s) || matches!(self.tv(&r), T::Var(v) if v == *s),
            _ => false,
        });
        let ctx = if binds { Some(self.context(std::slice::from_ref(s))) } else { None };
        self.siblings = saved;
        let Some((rel, args)) = ctx.transpose()? else { return Ok(()) };
        let head = [self.var_tm(s)];
        self.fixed_rule_with(demand, &head, true, |me| me.emit_atom(&rel, args, false, false));
        Ok(())
    }

    /// A literal's alternatives with those that ground the variables they share with `used` (the rest of the rule)
    /// as one helper relation `rr_or<k>(shared)`, a rule each, and one atom in their place (as `!(…)` is
    /// `rr_not<k>`). An alternative that leaves one unbound (it does not name it) stays as it is. The literal is
    /// decided from log position `start` to `end` with `n` alternatives (`decide`), and `f` writes the one it is told
    /// to; each kept one and each helper rule replays it. Its count of alternatives, writing the `pick`th.
    fn outline_put(&mut self, (start, n, end): (usize, usize, usize), used: &BTreeSet<String>, pick: usize, mut f: impl FnMut(&mut Self, usize) -> Result<usize, Error>) -> Result<usize, Error> {
        let (keep, out, shared) = match self.replay {
            Some(at) => {
                debug_assert_eq!(at, end);
                let Some(Logged::Kept(kept)) = self.log.get(at).cloned() else { panic!("a replayed outline reads its alternatives") };
                self.replay = Some(at + 1);
                *kept
            }
            None => {
                let scans = (0..n).map(|p| self.scan_alternative(start, |me| f(me, p))).collect::<Result<Vec<_>, _>>()?;
                let shared: BTreeSet<&String> = scans.iter().flat_map(|s| s.vars.iter()).filter(|v| used.contains(*v)).collect();
                let shared: Vec<String> = shared.into_iter().cloned().collect();
                // `unset(x)` is lowered in a rule's own body only (`emit_atom`).
                let (out, keep): (Vector<usize>, Vector<usize>) = (0..n).partition(|&p| !scans[p].unset && scans[p].grounds(&shared));
                let (keep, out) = if out.len() < 2 { (keep.into_iter().chain(out).collect(), Vector::new()) } else { (keep, out) };
                self.log.push(Logged::Kept(Box::new((keep.clone(), out.clone(), shared.clone()))));
                (keep, out, shared)
            }
        };
        let helper = if out.is_empty() {
            None
        } else {
            let name = self.fresh("or");
            let args: Vec<Tm> = shared.iter().map(|c| self.var_tm(c)).collect();
            if self.replay.is_none() {
                let at = self.log.len();
                let sink = self.open.0.take();
                let off = std::mem::replace(&mut self.off, false);
                let scan = self.scan.replace(Scan::default());
                let mut r = Ok(());
                for &p in &out {
                    self.begin_helper_rule(&name, &args);
                    self.replay = Some(start);
                    r = f(self, p).map(|_| ());
                    self.replay = None;
                    if r.is_err() {
                        self.drop_rule();
                        break;
                    }
                    r = self.end_rule();
                    if r.is_err() {
                        break;
                    }
                }
                let made = std::mem::replace(&mut self.scan, scan).expect("the scan");
                self.open.0 = sink;
                self.off = off;
                r?;
                debug_assert_eq!(at, self.log.len(), "a helper's rules replay their names");
                self.prog.declare_cols(&name, shared.iter().map(|c| (c.clone(), made.type_of(c))));
            }
            Some((name, args))
        };
        // The kept alternatives, each replayed from where the literal began, then the helper's atom.
        let after = self.replay;
        for (j, &p) in keep.iter().enumerate() {
            self.alt(j, pick, |me| {
                if me.off {
                    return Ok(());
                }
                me.replay = Some(start);
                let r = f(me, p);
                me.replay = after;
                r.map(|_| ())
            })?;
        }
        if let Some((name, args)) = helper {
            self.alt(keep.len(), pick, |me| me.emit_atom(&name, args, false, false))?;
            return Ok(keep.len() + 1);
        }
        Ok(keep.len())
    }

    /// `!(l, …)`: a helper relation of the conjunction, over the variables it shares with the rule (an aggregate's
    /// inside it too: `shared_vars`), bound inside it by a context relation where the conjunction only tests them,
    /// negated. A variable only the conjunction has is its own (Soufflé's scoping).
    /// A conjunction that binds the shared variables in parts nothing ties (`!(yoda_str(lo, _), yoda_str(hi, _))`)
    /// would hold every combination of the parts' rows: its helper is bound by the context over all of them, the rows
    /// the rule asks about (`cross_product`, PR #508's 3fe6f8227, t47).
    fn negated_conjunction(&mut self, lits: &[LitAt], outer: &BTreeSet<String>) -> Result<(String, Vec<Tm>), Error> {
        let shared: Vec<String> = self.shared_vars(lits).into_iter().filter(|v| outer.contains(v)).collect();
        let mut bound: BTreeSet<String> = self.body_vars(&lits.iter().filter(|l| self.binds_columns(l)).cloned().collect::<Vec<_>>());
        // `x = t` with t ground binds x too, as in a rule's own body: `!(doc_sphinx(s, c), k = 1)` needs no context
        // for k. A context of k alone would hold no location, a join of documents the split refuses once the atoms
        // beside it are per-file (decision 0695).
        loop {
            let more: Vec<String> = lits
                .iter()
                .filter_map(|l| match self.lit(l) {
                    L::Cmp { l: a, op: "=", r: b } => {
                        let ground = |t: &At| {
                            let mut vs = Vec::new();
                            self.term_vars(t, &mut vs);
                            vs.iter().all(|v| bound.contains(v))
                        };
                        let var = |t: &At| match self.tv(t) {
                            T::Var(v) if !bound.contains(&v) => Some(v),
                            _ => None,
                        };
                        var(&a).filter(|_| ground(&b)).or_else(|| var(&b).filter(|_| ground(&a)))
                    }
                    _ => None,
                })
                .collect();
            if more.is_empty() {
                break;
            }
            bound.extend(more);
        }
        let needed: Vec<String> =
            if cross_product(self, lits, &shared, &bound) { shared.clone() } else { shared.iter().filter(|v| !bound.contains(*v)).cloned().collect() };
        let siblings = self.siblings.clone();
        let context: BTreeSet<String> = shared.iter().cloned().collect();
        let decided = self.decide_conjunction(lits, &context)?;
        self.siblings = siblings.clone();
        let prefix = if needed.is_empty() { Vec::new() } else { vec![self.context(&needed)?] };
        self.siblings = siblings.clone();
        // `rr_not<k>(shared)` of the bodies, negated; `rr_not<k>(0)` when nothing is shared.
        let name = self.fresh("not");
        let head: Vec<Tm> = if shared.is_empty() { vec![Tm::Int(0)] } else { shared.iter().map(|c| self.var_tm(c)).collect() };
        let scan = self.write_combinations(decided, &name, &head, &prefix, lits, &context);
        self.siblings = siblings;
        let scan = scan?;
        if self.replay.is_none() {
            let cols: Vec<(String, String)> = if shared.is_empty() { vec![("unit".to_owned(), "int".to_owned())] } else { shared.iter().map(|c| (c.clone(), scan.type_of(c))).collect() };
            self.prog.declare_cols(&name, cols);
        }
        Ok((name, head))
    }

    /// A helper relation `rr_not<k>(shared)` of the bodies, negated; `rr_not<k>(0)` when nothing is shared.
    fn negate(&mut self, shared: &[String], body: impl Fn(&mut Self) -> Result<(), Error>) -> Result<(String, Vec<Tm>), Error> {
        let name = self.fresh("not");
        let (cols, args): (Vec<(String, String)>, Vec<Tm>) = if shared.is_empty() {
            (vec![("unit".to_owned(), "int".to_owned())], vec![Tm::Int(0)])
        } else {
            let scan = self.scan_with(&body)?;
            (shared.iter().map(|c| (c.clone(), scan.type_of(c))).collect(), shared.iter().map(|c| self.var_tm(c)).collect())
        };
        self.prog.declare_cols(&name, cols.iter().map(|(c, t)| (c.to_string(), t.to_string())));
        self.fixed_rule_with(&name, &args, false, &body);
        Ok((name, args))
    }

    /// `precedes_stop(a, b, S)` as a relation `rr_prec_<S>(a, b)`: a and b are children of one parent, a first,
    /// and no child between them is in S (a kind, a relation of kinds, or a relation of nodes).
    fn precedes_stop(&mut self, set: &At) -> String {
        let label = match self.tv(set) {
            T::Str(k) | T::Var(k) => k.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect::<String>(),
            _ => "set".to_owned(),
        };
        let name = format!("{RESERVED}prec_{label}");
        if self.declares(&name) {
            return name;
        }
        // `rel(args)`, each a variable or (`_`) a wildcard.
        let atom = |me: &mut Self, rel: &str, args: &[&str], neg: bool| {
            let args: Vec<Tm> = args.iter().map(|a| if *a == "_" { Tm::Wild } else { me.var_tm(a) }).collect();
            me.emit_atom(rel, args, neg, false)
        };
        let cmp = |me: &mut Self, l: &str, op: &'static str, r: &str| {
            let (l, r) = (me.var_tm(l), me.var_tm(r));
            me.emit_cmp(l, op, r)
        };
        let set_tv = self.tv(set);
        let nodes = self.node_set(set);
        // s is in S.
        let member = |me: &mut Self| match (&set_tv, &nodes) {
            (_, Some(nodes)) => atom(me, nodes, &["s"], false),
            (T::Str(k), _) => {
                let args = vec![me.var_tm("s"), me.str_tm(k)];
                me.emit_atom("kind", args, false, false)
            }
            (T::Var(kinds), _) => {
                atom(me, "kind", &["s", "sk"], false)?;
                atom(me, kinds, &["sk"], false)
            }
            _ => Ok(()),
        };
        // after(a, k): a later sibling of a at index k is in S; first(a, j): the first such.
        let after = format!("{RESERVED}prec_after_{label}");
        let first = format!("{RESERVED}prec_first_{label}");
        let node_int = [("a".to_owned(), "node".to_owned()), ("k".to_owned(), "int".to_owned())];
        self.prog.declare_cols(&after, node_int.iter().map(|(c, t)| (c.to_string(), t.to_string())));
        self.prog.declare_cols(&first, node_int.iter().map(|(c, t)| (c.to_string(), t.to_string())));
        self.prog.declare_cols(&name, [("a", "node"), ("b", "node")]);
        let vars = |me: &mut Self, vs: &[&str]| vs.iter().map(|v| me.var_tm(v)).collect::<Vec<_>>();
        let head = vars(self, &["a", "k"]);
        self.fixed_rule_with(&after, &head, false, |me| {
            atom(me, "child", &["p", "a", "i"], false)?;
            atom(me, "child", &["p", "s", "k"], false)?;
            cmp(me, "i", "<", "k")?;
            member(me)
        });
        let head = vars(self, &["a", "j"]);
        self.fixed_rule_with(&first, &head, false, |me| {
            atom(me, &after, &["a", "_"], false)?;
            let args = vars(me, &["a", "k"]);
            me.emit_agg("j", &AggOp::Min, Some("k"), &after, args)
        });
        // a and b children of one parent, a first.
        let pair = |me: &mut Self| {
            atom(me, "child", &["p", "a", "i"], false)?;
            atom(me, "child", &["p", "b", "l"], false)?;
            cmp(me, "i", "<", "l")
        };
        let head = vars(self, &["a", "b"]);
        self.fixed_rule_with(&name, &head, false, |me| {
            pair(me)?;
            atom(me, &after, &["a", "_"], true)
        });
        self.fixed_rule_with(&name, &head, false, |me| {
            pair(me)?;
            atom(me, &first, &["a", "j"], false)?;
            cmp(me, "l", "<=", "j")
        });
        name
    }

    /// A set argument that names a relation of nodes (`.decl block_node(n: node)`), not of kinds.
    fn node_set(&self, set: &At) -> Option<String> {
        let T::Var(name) = self.tv(set) else { return None };
        let cols = self.columns_of(&name)?;
        (cols.len() == 1 && cols[0].1 == "node").then_some(name)
    }

    /// `tape(n, par, size, depth)`, read by the tree's ranges and climbs.
    fn need_tape(&mut self) {
        self.uses.insert("tape".to_owned());
        if !self.declares("tape") {
            self.prog.declare_cols("tape", ["n", "par", "size", "depth"].map(|c| (c, "int")));
        }
        if !self.has_input("tape") {
            self.prog.fields().add_input("tape");
        }
    }

    /// A climb up the tree from the nodes `seed` gives (in its variable `x`): `rr_up<k>(n, a)` for each strict
    /// ancestor a of n, up to and including the first node of `stop` where one is given. Its work is each seed's
    /// path up (to the stop), from the tape's parent column.
    fn climb(&mut self, seed: (String, Vec<Tm>), x: &str, stop: Option<&str>) -> String {
        self.need_tape();
        let rel = self.fresh("up");
        self.prog.declare_cols(&rel, [("n", "node"), ("a", "node")]);
        // p's parent q, a node.
        let up = |me: &mut Self, p: &str, q: &str| {
            let args = vec![me.var_tm(p), me.var_tm(q), Tm::Wild, Tm::Wild];
            me.emit_atom("tape", args, false, false)?;
            let q = me.var_tm(q);
            me.emit_cmp(q, ">=", Tm::Int(0))
        };
        let head = [self.var_tm(x), self.var_tm("rr_p")];
        self.fixed_rule_with(&rel, &head, false, |me| {
            me.emit_atom(&seed.0, seed.1, false, false)?;
            up(me, x, "rr_p")
        });
        let head = [self.var_tm("rr_n"), self.var_tm("rr_q")];
        self.fixed_rule_with(&rel, &head, false, |me| {
            let args = vec![me.var_tm("rr_n"), me.var_tm("rr_p")];
            me.emit_atom(&rel, args, false, false)?;
            if let Some(stop) = stop {
                let args = vec![me.var_tm("rr_p")];
                me.emit_atom(stop, args, true, false)?;
            }
            up(me, "rr_p", "rr_q")
        });
        rel
    }

    /// The nodes a climb starts from: the values the rule gives `n` (`context`), or every node.
    fn climb_seed(&mut self, n: &str) -> Result<(String, Vec<Tm>), Error> {
        if self.bound_beside(n) {
            let siblings = self.siblings.clone();
            let ctx = self.context(&[n.to_owned()]);
            self.siblings = siblings;
            return ctx;
        }
        Ok(("node".to_owned(), vec![Tm::Wild, self.var_tm(n), Tm::Wild, Tm::Wild, Tm::Wild]))
    }

    /// The axes over a set of nodes S (`core.rerail`: a set may be a relation of nodes), as climbs up the tree:
    /// - `inside(n, a, S)`: a is an ancestor of n, and S(a);
    /// - `nearest(n, a, S)`: the climb from n stops at the first node of S, which is a;
    /// - `has(a, n, S)`: the climb from each node of S, n, passes a;
    /// - `within_stop(n, a, S)`: n is below a, and the climb from n meets no node of S before a.
    ///
    /// Negated, each is a helper relation (`negate`).
    fn node_axis(&mut self, rel: &str, args: &[At], neg: bool, outer: &BTreeSet<String>, pick: usize) -> Result<usize, Error> {
        if !neg {
            return self.node_axis_put(rel, args, pick);
        }
        // Negated: a helper relation of its alternatives, over the named ends the rule shares.
        let shared: Vec<String> = args[..2].iter().filter_map(|t| if let T::Var(v) = self.tv(t) { Some(v) } else { None }).filter(|x| outer.contains(x)).collect();
        let decided = self.decide(|me, p| me.node_axis_put(rel, args, p))?;
        let name = self.fresh("not");
        let head: Vec<Tm> = if shared.is_empty() { vec![Tm::Int(0)] } else { shared.iter().map(|c| self.var_tm(c)).collect() };
        let scan = self.write_alternatives(decided, &name, &head, &[], false, |me, p| me.node_axis_put(rel, args, p))?;
        if self.replay.is_none() {
            let cols: Vec<(String, String)> = if shared.is_empty() { vec![("unit".to_owned(), "int".to_owned())] } else { shared.iter().map(|c| (c.clone(), scan.type_of(c))).collect() };
            self.prog.declare_cols(&name, cols);
        }
        self.alt(0, pick, |me| me.emit_atom(&name, head, true, false))?;
        Ok(1)
    }

    /// A node axis over a set of nodes, positive, writing its alternative `pick` (`alt`): its count.
    fn node_axis_put(&mut self, rel: &str, args: &[At], pick: usize) -> Result<usize, Error> {
        let set = self.node_set(&args[2]).expect("a node set");
        // `rel(vars)`, written.
        let put = |me: &mut Self, r: &str, vars: &[&str]| {
            let args: Vec<Tm> = vars.iter().map(|v| me.var_tm(v)).collect();
            me.emit_atom(r, args, false, false)
        };
        let named = |me: &mut Self, t: &At| -> Result<String, Error> {
            match me.tv(t) {
                T::Var(v) => Ok(v),
                T::Wild => Ok(me.fresh("w")),
                other => Err(Error::Syntax(format!("{rel}: expected a variable, got {other:?}"))),
            }
        };
        let (first, second) = (named(self, &args[0])?, named(self, &args[1])?);
        match rel {
            "inside" | "nearest" => {
                let (n, a) = (first, second);
                let seed = self.climb_seed(&n)?;
                let up = self.climb(seed, &n, (rel == "nearest").then_some(set.as_str()));
                self.alt(0, pick, |me| {
                    put(me, &up, &[&n, &a])?;
                    put(me, &set, &[&a])
                })?;
                Ok(1)
            }
            "has" => {
                let (a, n) = (first, second);
                let seed = (set.clone(), vec![self.var_tm(&n)]);
                let up = self.climb(seed, &n, None);
                self.alt(0, pick, |me| put(me, &up, &[&n, &a]))?;
                Ok(1)
            }
            _ => {
                let (n, a) = (first, second);
                let below = [At::Var(n.clone()), At::Var(a.clone())];
                let seed = self.climb_seed(&n)?;
                let up = self.climb(seed, &n, Some(&set));
                let s = self.fresh("stop");
                let hit = |me: &mut Self| {
                    put(me, &up, &[&n, &s])?;
                    put(me, &set, &[&s])
                };
                let (not, none) = self.negate(std::slice::from_ref(&n), hit)?;
                // The nearest stop is a, or a is below it: by the tree, not by comparing ids (ids follow preorder only
                // inside a granule, decision 0094 §2). n is below a in each (`within`, one alternative).
                for i in 0..3 {
                    self.alt(i, pick, |me| {
                        me.within_put("within", &below, false, 0)?;
                        match i {
                            0 => me.emit_atom(&not, none.clone(), true, false),
                            1 => {
                                hit(me)?;
                                let (s, a) = (me.var_tm(&s), me.var_tm(&a));
                                me.emit_cmp(s, "=", a)
                            }
                            _ => {
                                hit(me)?;
                                put(me, crate::code_rule_dsl::facts::vtab::syntax::WITHIN, &[&a, &s])
                            }
                        }
                    })?;
                }
                Ok(3)
            }
        }
    }

    /// `within(n, a)`: n is strictly below a, the engine's relation read off the tree (decision 0050): a's
    /// subtree for a bound `a`, n's ancestors for a bound `n`, made per node looked up. No range over ids and no
    /// climb through `child` (`core.rerail`: tape arithmetic, never Datalog recursion). `within_stop(n, a, stop)`: also
    /// no node of `stop` strictly between them. The ancestors of n are ordered by id, so that is: n has no
    /// ancestor in `stop`, or its nearest one is a or above it. Negated (a named): n is not below a, or it is with
    /// its nearest ancestor in `stop` below a.
    /// Writing alternative `pick` (`alt`): its count of alternatives.
    fn within_put(&mut self, rel: &str, args: &[At], neg: bool, pick: usize) -> Result<usize, Error> {
        let (n, a, stop) = match args {
            [n, a] if rel == "within" => (n, a, None),
            [n, a, stop] if rel == "within_stop" => (n, a, Some(stop)),
            _ => return not_yet(format!("{}{rel}/{}", if neg { "!" } else { "" }, args.len())),
        };
        if neg && stop.is_some() && matches!(self.tv(a), T::Wild) {
            return not_yet(format!("`!{rel}` with its ancestor unnamed"));
        }
        let (n, a) = (self.term_tm(n)?, self.term_tm(a)?);
        let within = crate::code_rule_dsl::facts::vtab::syntax::WITHIN;
        self.uses.insert(within.to_owned());
        if !self.declares(within) {
            self.prog.declare_cols(within, [("n", "node"), ("a", "node")]);
        }
        if !self.has_input(within) {
            self.prog.fields().add_input(within);
        }
        let below = |me: &mut Self, neg: bool| me.emit_atom(within, vec![n.clone(), a.clone()], neg, false);
        // One alternative, written when it is the one picked: inside a group, `(n = a ; within(n, a))`, the first
        // alternative's rule holds no `within`.
        let Some(stop) = stop else {
            self.alt(0, pick, |me| below(me, neg))?;
            return Ok(1);
        };
        let set = self.set_name("within_stop", stop)?;
        let Some(nv) = tm_var(&self.prog, &n).map(str::to_owned) else { return Err(Error::Syntax("within_stop: the node is a variable".to_owned())) };
        let s = self.fresh("stop");
        let sv = self.var_tm(&s);
        let nearest = |me: &mut Self| me.emit_nearest(&nv, &s, &set);
        // The nearest stop against a is by the tree, not by comparing ids (ids need not follow preorder, decision
        // 0083 §3).
        if neg {
            // n is not below a, or its nearest stop is strictly below a.
            self.alt(0, pick, |me| below(me, true))?;
            self.alt(1, pick, |me| {
                below(me, false)?;
                nearest(me)?;
                me.emit_atom(within, vec![sv.clone(), a.clone()], false, false)
            })?;
            return Ok(2);
        }
        // The nearest stop is a, or a is below it: it is not strictly below a (both are above n, so one of the three
        // holds). One alternative, not two: a rule's alternatives multiply, and a policy of several `within_stop`s
        // was exponential in them.
        self.alt(0, pick, |me| {
            below(me, false)?;
            me.emit_atom(&format!("{AXIS}{set}"), vec![n.clone(), Tm::Wild], true, false)
        })?;
        self.alt(1, pick, |me| {
            below(me, false)?;
            nearest(me)?;
            me.emit_atom(within, vec![sv.clone(), a.clone()], true, false)
        })?;
        Ok(2)
    }

    /// `within_stop(n, a, S)` as a relation `rr_wstop_<S>(n, a)`: n is below a, and no node of S is between them.
    /// At most `within`'s rows, made once a set.
    fn within_stop_relation(&mut self, stop: &At) -> Result<String, Error> {
        let label = match self.tv(stop) {
            T::Str(k) | T::Var(k) => k.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect::<String>(),
            _ => "set".to_owned(),
        };
        let name = format!("{RESERVED}wstop_{label}");
        // Made once a program: a replay skips what making it logged.
        if let Some(at) = self.replay {
            let Some(Logged::Skip(len)) = self.log.get(at) else { panic!("a replay skips a relation made once") };
            self.replay = Some(at + 1 + len);
            return Ok(name);
        }
        let slot = self.log.len();
        self.log.push(Logged::Skip(0));
        if !self.declares(&name) {
            let args = [At::Var("n".to_owned()), At::Var("a".to_owned()), stop.clone()];
            let decided = self.decide(|me, p| me.within_put("within_stop", &args, false, p))?;
            self.prog.declare_cols(&name, [("n", "node"), ("a", "node")]);
            let head = [self.var_tm("n"), self.var_tm("a")];
            self.write_alternatives(decided, &name, &head, &[], false, |me, p| me.within_put("within_stop", &args, false, p))?;
        }
        self.log[slot] = Logged::Skip(self.log.len() - slot - 1);
        Ok(name)
    }

    /// `name(s, g_…)`: the matches of `re` over the texts of `input` (a unary relation), each named group a column
    /// (and the match's ordinal, start and end with `positions`), made natively (`front::Native::MatchAll`). Its one
    /// rule orders it after its input; the evaluator makes its rows.
    fn match_all_native(&mut self, name: &str, input: &str, re: &str, gs: &[String], positions: bool, places: usize) {
        let mut cols: Vec<_> = std::iter::once("s".to_owned()).chain(gs.iter().map(|g| format!("g_{g}"))).map(|c| (c, "sym".to_owned())).collect();
        if positions {
            cols.extend(["ordinal", "start", "end"].map(|c| (c.to_owned(), "int".to_owned())));
        }
        self.prog.declare_cols(name, cols.iter().map(|(c, t)| (c.to_string(), t.to_string())));
        let mut head_args: Vec<Tm> = std::iter::once("s".to_owned()).chain(gs.iter().map(|g| format!("g_{g}"))).map(|v| self.var_tm(&v)).collect();
        if positions {
            // The native producer replaces these seed values. They establish dependency and numeric types.
            head_args.extend([Tm::Int(0), Tm::Int(0), Tm::Int(0)]);
        }
        self.fixed_rule_with(name, &head_args, false, |me| {
            let s = me.var_tm("s");
            // The input's other columns place each text in its file (`text_matches`): read, not kept.
            me.emit_atom(input, std::iter::once(s.clone()).chain(std::iter::repeat_n(Tm::Wild, places)).collect(), false, false)?;
            for g in gs {
                let g = me.var_tm(&format!("g_{g}"));
                me.emit_cmp(g, "=", s.clone())?;
            }
            Ok(())
        });
        self.add_native(name, Native::MatchAll { input: input.to_owned(), pattern: re.to_owned(), groups: gs.to_vec(), positions });
    }

    /// A clause that is a natively made relation's definition as `print` writes it, whose relation lowering would
    /// otherwise name afresh: `h(s, g…[, o, b, e]) :- c(s), match_all(re, s[, o, b, e])` (the head the text, each
    /// group by its name, then the positions), or `python_candidates_definition`'s. The relation is made natively
    /// under its own name (`match_all_native`), as the clause says, not as another that h copies, so lowering a
    /// printed program gives the program again.
    fn native_definition(&mut self, heads: &[HeadAt], body: &[LitAt]) -> bool {
        if self.python_candidates_definition(heads, body) {
            return true;
        }
        let ([h], [b0, b1]) = (heads, body) else { return false };
        let (L::Atom { rel: input, args: of, neg: false }, L::Atom { rel: m, args, neg: false }) = (self.lit(b0), self.lit(b1)) else { return false };
        let ([s, places @ ..], Some(T::Str(re)), Some(T::Var(scanned))) = (of.as_slice(), args.first().map(|a| self.tv(a)), args.get(1).map(|a| self.tv(a))) else { return false };
        if !places.iter().all(|a| matches!(self.tv(a), T::Wild)) {
            return false;
        }
        let T::Var(s) = self.tv(s) else { return false };
        let (input, re) = (input.as_str(), re.as_str());
        if m != "match_all" || scanned != s || h.modal.is_some() || self.has_native(h.rel.as_str()) {
            return false;
        }
        let coordinates = &args[2..];
        if !(coordinates.is_empty() || coordinates.len() == 3 && coordinates.iter().all(|t| matches!(self.tv(t), T::Var(_)))) {
            return false;
        }
        let gs = groups(re);
        let want: Vec<At> = std::iter::once(At::Var(s.clone())).chain(gs.iter().map(|g| At::Var(g.clone()))).chain(coordinates.iter().cloned()).collect();
        if h.args.len() != want.len() || !h.args.iter().zip(&want).all(|(a, b)| self.same(a, b)) {
            return false;
        }
        // Over texts, as print writes it: a relation of a text column read (and the nodes that place each text, left
        // unread), and the head declared (if it is) with the native's columns. Over a node or span (`piece(t: loc)`)
        // the matches are spans placed in the file, which `text_matches` makes.
        let types = |rel: &str| self.columns_of(rel).map(|cols| cols.into_iter().map(|(_, t)| t).collect::<Vec<String>>());
        if !types(input).is_some_and(|t| t.len() == 1 + places.len() && t[0] == "sym" && t[1..].iter().all(|t| matches!(t.as_str(), "node" | "place"))) {
            return false;
        }
        let made: Vec<&str> = std::iter::repeat_n("sym", 1 + gs.len()).chain(std::iter::repeat_n("int", coordinates.len())).collect();
        if types(&h.rel).is_some_and(|t| t != made) {
            return false;
        }
        self.match_all_native(&h.rel, input, re, &gs, !coordinates.is_empty(), places.len());
        true
    }

    /// A clause that is a `python_candidates` relation's definition as `print` writes it, `h(c, f, r, o) :-
    /// python_candidates(c, f, r, o, input, targets, "context", "member")`: the relation made natively under its own
    /// name, not another that h copies (as `native_definition`'s `match_all`).
    fn python_candidates_definition(&mut self, heads: &[HeadAt], body: &[LitAt]) -> bool {
        let ([h], [b]) = (heads, body) else { return false };
        let L::Atom { rel, args, neg: false } = self.lit(b) else { return false };
        let [c, f, r, o, input, targets, context, member] = args.as_slice() else { return false };
        let (T::Var(input), T::Var(targets), T::Str(context), T::Str(member)) = (self.tv(input), self.tv(targets), self.tv(context), self.tv(member)) else { return false };
        let cols = [c, f, r, o];
        let distinct: BTreeSet<String> = cols.iter().filter_map(|t| if let T::Var(x) = self.tv(t) { Some(x) } else { None }).collect();
        if rel != "python_candidates" || h.modal.is_some() || distinct.len() != 4 || h.args.len() != 4 || !h.args.iter().zip(cols).all(|(a, b)| self.same(a, b)) || self.has_native(h.rel.as_str()) {
            return false;
        }
        if !crate::code_rule_dsl::facts::core::PYTHON_CONTEXTS.contains(&context.as_str()) {
            return false;
        }
        let native = Native::PythonCandidates { input, targets, context, member };
        if self.find_native(&native).is_some() {
            return false;
        }
        self.python_candidates_native(&h.rel, native);
        true
    }

    /// `match_all("re", s)`, and `match` with named groups (`core.rerail`).
    ///
    /// - Over a `source` or `src_line` span (a sibling binds s so), the captures are spans: the batch runs the regex
    ///   over each such span and makes `rx_span(p, c, j, g, m)`, group g of match j of pattern p in span c, as span m
    ///   (`facts::vtab::syntax`'s `Extra`). `match` is the pattern anchored at both ends, so at most one match.
    /// - Over a symbol, `match`'s groups are `@rx_group` (`captures`); `match_all`'s rows are made natively from the
    ///   texts the rule asks about, a context relation of its other literals (`front::Native::MatchAll`). Without
    ///   groups, `match_all` is a search.
    fn text_matches(&mut self, rel: &str, args: &[At]) -> Result<(), Error> {
        let first = args.first().map(|a| self.tv(a));
        let (re, s, positions) = match (first, args) {
            (Some(T::Str(re)), [_, s]) => (re, s, &[][..]),
            (Some(T::Str(re)), [_, s, _, _, _]) if rel == "match_all" => (re, s, &args[2..5]),
            _ => return Err(Error::Syntax(format!("{rel} takes a regex string and a text; symbol match_all also accepts ordinal, start, end"))),
        };
        let re = &re;
        let gs = groups(re);
        let all = rel == "match_all";
        // A span `match_all` (or `match` with groups) reads through a derived relation (`t(d, sp) :- source(d, sp),
        // …`, or `kind(c, "comment")`) is a node-typed column here; `span_patterns` finds which spans it holds.
        if let T::Var(v) = self.tv(s)
            && (self.span_container(&v).is_some() || (all || !gs.is_empty()) && self.node_typed(&v))
        {
            if !positions.is_empty() {
                return Err(Error::Syntax("match_all ordinal, start, end outputs require a symbol text".to_owned()));
            }
            let pattern = if all { re.clone() } else { format!("^(?:{re})$") };
            self.rx_span_input();
            let (p, c) = (self.str_tm(&pattern), self.var_tm(&v));
            if gs.is_empty() {
                let args = vec![p, c, Tm::Wild, self.str_tm(""), Tm::Wild];
                return self.emit_atom("rx_span", args, false, false);
            }
            let j = self.fresh("j");
            let j = self.var_tm(&j);
            for g in &gs {
                let args = vec![p.clone(), c.clone(), j.clone(), self.str_tm(g), self.var_tm(g)];
                self.emit_atom("rx_span", args, false, false)?;
            }
            return Ok(());
        }
        if !all {
            return self.captures(args);
        }
        if gs.is_empty() && positions.is_empty() {
            let test = Tm::CallAtom(self.prog.atom("rx"), vec![self.term_tm(s)?, self.str_tm(re)]);
            return self.emit_cmp(test, "=", Tm::Int(1));
        }
        let T::Var(v) = self.tv(s) else { return not_yet(format!("match_all over a computed text, {:?} (bind it to a variable first)", self.tv(s))) };
        let v = &v;
        // The texts asked about: the rule's other literals, those that read no capture (they are bound by the matches).
        let saved = self.siblings.clone();
        let mut produced = gs.clone();
        for term in positions {
            if let T::Var(v) = self.tv(term) {
                produced.push(v);
            }
        }
        let keep: Vec<bool> = self.siblings.iter().map(|l| !self.vars_of(l).iter().any(|x| produced.contains(x)) && !matches!(self.lit(l), L::Atom { rel, .. } if rel == "match_all")).collect();
        let mut keep = keep.into_iter();
        self.siblings.retain(|_| keep.next().unwrap_or(false));
        // The text a pattern scans keeps the derived atoms that say which nodes or spans it is (decision 0081).
        // The context also holds a node that places each text in its file: the nearest the text's literals reach
        // through shared variables (`strip_arg(c, v)`'s c; era_line(n, l)'s n, for a capture of l). Keyed by the
        // text alone, the context was a table of every file's texts, cross-file wherever its text came from
        // (decision 0677); placed, it and the matches (a function of its texts) are derived in each file. The native
        // reads the texts, column 0, once each. With no node reached, the context is the text's alone, as it was.
        let place = {
            let mut reach: BTreeSet<String> = BTreeSet::from([v.clone()]);
            loop {
                let mut new: Vec<String> = Vec::new();
                for l in &self.siblings {
                    let lv = self.vars_of(l);
                    if !lv.is_disjoint(&reach) {
                        for x in lv {
                            if !reach.contains(&x) && !new.contains(&x) {
                                new.push(x);
                            }
                        }
                    }
                }
                if new.is_empty() {
                    break None;
                }
                if let Some(x) = new.iter().find(|x| self.node_typed(x)) {
                    break Some(x.clone());
                }
                reach.extend(new);
            }
        };
        let asked: Vec<String> = std::iter::once(v.clone()).chain(place).collect();
        self.span_context = true;
        let ctx = self.context(&asked);
        self.span_context = false;
        self.siblings = saved;
        let ctx = ctx?;
        let name = self.fresh("mall");
        self.match_all_native(&name, &ctx.0, re, &gs, !positions.is_empty(), asked.len() - 1);
        let mut args: Vec<Tm> = std::iter::once(v).chain(&gs).map(|g| self.var_tm(g)).collect();
        for p in positions {
            args.push(self.term_tm(p)?);
        }
        self.emit_atom(&name, args, false, false)
    }

    /// `match_all("re", n, m)` over node n: each match j of re in n's source is `rx_span(re, n, j, "", m)`, and each
    /// named group g of that match `rx_span(re, n, j, g, g)`, as `match_all` over a span binds them.
    fn node_matches(&mut self, args: &[At]) -> Result<(), Error> {
        let ([re, n, m], ) = (args,) else { unreachable!("a node match_all") };
        let (T::Str(re), T::Var(n)) = (self.tv(re), self.tv(n)) else { unreachable!("a node match_all") };
        let (re, n) = (&re, &n);
        self.rx_span_input();
        let j = self.fresh("j");
        let (p, c, j) = (self.str_tm(re), self.var_tm(n), self.var_tm(&j));
        let m = self.term_tm(m)?;
        let args = vec![p.clone(), c.clone(), j.clone(), self.str_tm(""), m];
        self.emit_atom("rx_span", args, false, false)?;
        for g in groups(re) {
            let args = vec![p.clone(), c.clone(), j.clone(), self.str_tm(&g), self.var_tm(&g)];
            self.emit_atom("rx_span", args, false, false)?;
        }
        Ok(())
    }

    /// A text test (`match`, `glob`, `contains`, …) on node or span `v`: a test of its text. `match` over a `source`
    /// or `src_line` span is `rx_span`'s whole match of the anchored pattern, a scan of the file's bytes, so a line
    /// past `text`'s inline bound is tested too; any other is `text(v, t)` and the test on t, so a node with no
    /// `text` row (a long one, not token-like) passes neither the test nor its negation.
    fn text_test(&mut self, rel: &str, args: &[At], neg: bool) -> Result<(), Error> {
        let [p, v] = args else { unreachable!("a test of a variable") };
        let T::Var(v) = self.tv(v) else { unreachable!("a test of a variable") };
        let v = &v;
        if test_of(rel) == Some("rx")
            && let T::Str(re) = self.tv(p)
            && self.span_container(v).is_some()
        {
            self.rx_span_input();
            let args = vec![self.str_tm(&format!("^(?:{re})$")), self.var_tm(v), Tm::Wild, self.str_tm(""), Tm::Wild];
            return self.emit_atom("rx_span", args, neg, false);
        }
        let t = self.fresh("text");
        let text = vec![self.var_tm(v), self.var_tm(&t)];
        self.emit_atom("text", text, false, false)?;
        self.atom(rel, &[p.clone(), At::Var(t)], neg)
    }

    /// ``n ~ `pattern` ``: node n is a match of the AST pattern (ast-grep's syntax, in the program's language), and
    /// each metavariable `$X` binds variable X to the node it captured. The batch matches the pattern once over each
    /// document (`core_rr::CoreRows::patterns`) and makes `ast_match(p, n, g, c)`: capture g of the match at n is
    /// node c, and capture "" is n itself. A negated pattern binds nothing: no match at n. A `$$$X` (a run of
    /// nodes) and a `$_X` capture nothing.
    fn pattern(&mut self, subject: &At, pattern: &str, selector: Option<&str>, neg: bool) -> Result<(), Error> {
        let key = crate::code_rule_dsl::language::pattern_key(pattern, selector);
        let T::Var(n) = self.tv(subject) else {
            return Err(Error::Syntax(format!("`{pattern}`: a pattern's subject is a variable")));
        };
        self.uses.insert("ast_match".to_owned());
        if !self.has_input("ast_match") {
            self.prog.fields().add_input("ast_match");
            let cols = [("p", "sym"), ("n", "node"), ("g", "sym"), ("c", "node")];
            self.prog.declare_cols("ast_match", cols.iter().copied());
        }
        let atom = |me: &mut Self, g: &str, c: Tm, neg: bool| {
            let args = vec![me.str_tm(&key), me.var_tm(&n), me.str_tm(g), c];
            me.emit_atom("ast_match", args, neg, false)
        };
        if neg {
            return atom(self, "", Tm::Wild, true);
        }
        atom(self, "", Tm::Wild, false)?;
        for x in super::single_metavars(pattern) {
            let c = self.var_tm(&x);
            atom(self, &x, c, false)?;
        }
        Ok(())
    }

    /// `rx_span` as an input of the program (`facts::vtab::syntax`'s `Extra` makes it).
    fn rx_span_input(&mut self) {
        self.uses.insert("rx_span".to_owned());
        if !self.has_input("rx_span") {
            self.prog.fields().add_input("rx_span");
            let cols = [("p", "sym"), ("c", "node"), ("j", "int"), ("g", "sym"), ("m", "node")];
            self.prog.declare_cols("rx_span", cols.iter().copied());
        }
    }

    /// Whether a sibling binds `v` to a node of a named kind other than a comment: `kind(v, "K")`.
    fn kind_bound(&self, v: &str) -> bool {
        self.siblings.iter().any(|l| match self.lit(l) {
            L::Atom { rel, args, neg: false } if rel == "kind" && args.len() == 2 => {
                matches!((self.tv(&args[0]), self.tv(&args[1])), (T::Var(x), T::Str(k)) if x == v && k != "comment")
            }
            _ => false,
        })
    }

    /// Whether a sibling binds `v` to a `source`, `src_line` or `document_line` span or a comment, the spans `rx_span` runs over.
    fn span_container(&self, v: &str) -> Option<SpanIn> {
        self.siblings.iter().find_map(|l| match self.lit(l) {
            L::Atom { rel, args, neg: false } => {
                let is = |a: &At| matches!(self.tv(a), T::Var(x) if x == v);
                match (rel.as_str(), args.as_slice()) {
                    ("source", [_, x]) if is(x) => Some(SpanIn::Source),
                    ("src_line", [_, _, x]) if is(x) => Some(SpanIn::Line),
                    // core.rerail's `document_line(d, l)` (decision 0724), lowered to `src_line` after this.
                    ("document_line", [_, x]) if is(x) => Some(SpanIn::Line),
                    ("kind", [x, k]) if is(x) && matches!(self.tv(k), T::Str(k) if k == "comment") => Some(SpanIn::Comment),
                    _ => None,
                }
            }
            _ => None,
        })
    }


    /// Whether a sibling atom reads `v` at a column declared a node (a node or span), or `v` is a named group of a
    /// sibling `match_all` (or `match`) over a node or span: `rx_span`'s capture `m` is a span. Without the second, a
    /// test of the capture in the same body (`match_all("(?<w>…)", t), match("…", w)`, RUF001's words) was a test of
    /// the span's id as a text, and never held.
    fn node_typed(&self, v: &str) -> bool {
        self.node_typed_at(v, 0)
    }

    fn node_typed_at(&self, v: &str, depth: usize) -> bool {
        self.siblings.iter().any(|l| match self.lit(l) {
            L::Atom { rel, args, neg: false } if depth < 4 && matches!(rel.as_str(), "match_all" | "match") => match (args.first().map(|a| self.tv(a)), args.get(1).map(|a| self.tv(a))) {
                (Some(T::Str(re)), Some(T::Var(s))) if s != v && groups(&re).iter().any(|g| g == v) => self.span_container(&s).is_some() || self.node_typed_at(&s, depth + 1),
                _ => false,
            },
            L::Atom { .. } | L::Group { .. } => self.node_in(l, v),
            _ => false,
        })
    }

    /// Whether `l` binds `v` at a node column: a positive atom, or alternatives that each do
    /// (`(php_arg(c, 1, l) ; php_named_arg(c, "level", l)), match("…", l)` tests l's text, not its id).
    fn node_in(&self, l: &LitAt, v: &str) -> bool {
        match self.lit(l) {
            L::Atom { rel, args, neg: false } => self.columns_of(rel.as_str()).is_some_and(|cols| {
                args.iter().zip(cols).any(|(a, (_, t))| matches!(self.tv(a), T::Var(x) if x == v) && t == "node")
            }),
            L::Group { alts, neg: false } => !alts.is_empty() && alts.iter().all(|alt| alt.iter().any(|l| self.node_in(l, v))),
            _ => false,
        }
    }

    /// `match("(?<x>…)", s)`: s matches, and each named group binds the variable of its name to its text:
    /// `x = @rx_group(s, "^(?:…)$", "x")`, which has no value when s does not match (`strings::group`).
    fn captures(&mut self, args: &[At]) -> Result<(), Error> {
        let [re, s] = args else { unreachable!("match with a pattern") };
        let T::Str(re) = self.tv(re) else { unreachable!("match with a pattern") };
        let re = &re;
        let whole = self.str_tm(&format!("^(?:{re})$"));
        let s = self.term_tm(s)?;
        // The test as well as the groups: a group the head alone reads is a column, which SQL does not filter on, so
        // a text that does not match would make a row with no value (`pct_rest`'s `%%` step).
        let (rx, rx_group) = (self.prog.atom("rx"), self.prog.atom("rx_group"));
        self.emit_cmp(Tm::CallAtom(rx, vec![s.clone(), whole.clone()]), "=", Tm::Int(1))?;
        for g in groups(re) {
            let group = Tm::CallAtom(rx_group, vec![s.clone(), whole.clone(), self.str_tm(&g)]);
            let v = self.var_tm(&g);
            self.emit_cmp(v, "=", group)?;
        }
        Ok(())
    }

    /// `(glob("a", s) ; glob("b", s))` as one test of the set, and `(s = "a" ; s = "b")` as one membership. `neg`: the
    /// disjunction is negated.
    fn test_set(&mut self, alts: &[Vec<LitAt>], neg: bool, pick: usize) -> Result<Option<usize>, Error> {
        if alts.len() < 2 || alts.iter().any(|a| a.len() != 1) {
            return Ok(None);
        }
        let tests: Option<Vec<(&'static str, At, String)>> = alts
            .iter()
            .map(|a| match self.lit(&a[0]) {
                L::Atom { rel, args, neg: false } => match (test_of(&rel), args.as_slice()) {
                    (Some(op), [p, s]) if op != "rx" => match self.tv(p) {
                        T::Str(p) => Some((op, s.clone(), p)),
                        _ => None,
                    },
                    _ => None,
                },
                _ => None,
            })
            .collect();
        if let Some(tests) = tests
            && tests.iter().all(|(op, s, _)| *op == tests[0].0 && self.same(s, &tests[0].1))
        {
            // On a node or span, the tests are of its text, as one test's are (`text_test`).
            let mut text = None;
            let s = match self.tv(&tests[0].1) {
                T::Var(v) if self.span_container(&v).is_some() || self.node_typed(&v) => {
                    let t = self.fresh("text");
                    let t = self.var_tm(&t);
                    text = Some(vec![self.var_tm(&v), t.clone()]);
                    t
                }
                _ => self.term_tm(&tests[0].1)?,
            };
            let patterns: Vec<Tm> = tests.iter().map(|(_, _, p)| self.str_tm(p)).collect();
            let set = Tm::CallAtom(self.prog.atom(SET), patterns);
            let test = Tm::CallAtom(self.prog.atom(tests[0].0), vec![s, set]);
            self.alt(0, pick, |me| {
                if let Some(text) = text {
                    me.emit_atom("text", text, false, false)?;
                }
                me.emit_cmp(test, "=", Tm::Int(if neg { 0 } else { 1 }))
            })?;
            return Ok(Some(1));
        }
        let members: Option<Vec<(String, String)>> = alts
            .iter()
            .map(|a| match self.lit(&a[0]) {
                L::Cmp { l, op: "=", r } => match (self.tv(&l), self.tv(&r)) {
                    (T::Var(x), T::Str(c)) | (T::Str(c), T::Var(x)) => Some((x, c)),
                    _ => None,
                },
                _ => None,
            })
            .collect();
        // Only a test when something else binds x: `kind(c, k), (x = "a" ; x = "b")` gives x each value. Negated it
        // binds nothing, so it is a test (`key = cat(q, s), !(key = "a" ; key = "b")`).
        if let Some(members) = members
            && members.iter().all(|(x, _)| *x == members[0].0)
            && (neg || self.bound_beside(&members[0].0))
        {
            let items: Vec<Tm> = members.iter().map(|(_, c)| self.str_tm(c)).collect();
            let set = Tm::CallAtom(self.prog.atom(SET), items);
            let test = Tm::CallAtom(self.prog.atom("equals"), vec![self.var_tm(&members[0].0), set]);
            self.alt(0, pick, |me| me.emit_cmp(test, "=", Tm::Int(if neg { 0 } else { 1 })))?;
            return Ok(Some(1));
        }
        Ok(None)
    }

    /// A set argument's relation: a relation's name (of kinds, `kind_sets` tells, or of nodes, `node_set`), or one
    /// kind as its own set.
    fn set_name(&mut self, rel: &str, arg: &At) -> Result<String, Error> {
        match self.tv(arg) {
            T::Var(name) => {
                self.sets.insert(name.clone());
                Ok(name)
            }
            T::Str(kind) => {
                let name = kind_set_name(&kind);
                self.dirty_kindsets = true;
                self.prog.set_kindset(&name, vec![kind]);
                self.uses.insert(name.clone());
                Ok(name)
            }
            _ => Err(Error::Syntax(format!("{rel}: the set is a relation of kinds or one kind"))),
        }
    }

    fn atom(&mut self, rel: &str, args: &[At], neg: bool) -> Result<(), Error> {
        let var = |me: &Self, t: &At| match me.tv(t) {
            T::Var(v) => Ok(v),
            t => Err(Error::Syntax(format!("{rel}: expected a variable, got {t:?}"))),
        };
        if let Some(op) = test_of(rel) {
            let [p, s] = args else { return Err(Error::Syntax(format!("{rel} takes a pattern and a string"))) };
            // The pattern where it is a constant.
            let mut constant = match self.tv(p) {
                T::Str(re) => Some(re),
                _ => None,
            };
            if op == "rx" && let Some(re) = &constant && !groups(re).is_empty() {
                // Negated, a match binds nothing: its named groups are plain groups, `!match(re, s)` as written.
                if !neg {
                    return not_yet(format!("match with named groups, {re:?}, here (`Lowerer::captures` lowers it in a body)"));
                }
                constant = Some(ungrouped(re));
            }
            // The scalar fallback treats an uncompiled matcher as false. A literal in
            // a policy must therefore be validated before it reaches that fallback.
            if op == "rx" && let Some(re) = &constant {
                crate::code_rule_dsl::logic::strings::Matcher::new("rx", std::slice::from_ref(re))
                    .map_err(|e| Error::Syntax(format!("match regex: {e}")))?;
            }
            let s = self.term_tm(s)?;
            // `match` is whole-string, as in Soufflé; the engine's `rx` searches. A pattern the rule reads (an
            // option's) is anchored as it runs.
            let p = match constant {
                Some(re) if op == "rx" => self.str_tm(&format!("^(?:{re})$")),
                Some(re) => self.str_tm(&re),
                None if op == "rx" => {
                    let p = self.term_tm(p)?;
                    self.anchored_tm(p)
                }
                None => self.term_tm(p)?,
            };
            let test = Tm::CallAtom(self.prog.atom(op), vec![s, p]);
            return self.emit_cmp(test, "=", Tm::Int(if neg { 0 } else { 1 }));
        }
        match (rel, args) {
            ("nearest", [n, a, set]) if !neg && !matches!(self.tv(a), T::Wild) => {
                let kindset = self.set_name(rel, set)?;
                return self.emit_nearest(&var(self, n)?, &var(self, a)?, &kindset);
            }
            // `!nearest(n, s, set)` with s named: not that nearest, through a helper relation over (n, s).
            ("nearest", [n, a, set]) if !matches!(self.tv(a), T::Wild) => {
                let kindset = self.set_name(rel, set)?;
                let (n, a) = (var(self, n)?, var(self, a)?);
                let shared = [n.clone(), a.clone()];
                let (not, args) = self.negate(&shared, |me| me.emit_nearest(&n, &a, &kindset))?;
                return self.emit_atom(&not, args, true, false);
            }
            ("ast", _) if !neg => return self.ast(args),
            _ => {}
        }
        let (rel, mut args) = self.relation_atom(rel, args, neg)?;
        // A computed argument (`loads(@dot(m, x))`) is bound to a variable first: the engine joins on
        // variables (`front::finish_checks_on`'s computed-term check).
        for t in &mut args {
            if matches!(t, Tm::CallAtom(..)) {
                let v = self.fresh("t");
                let v = self.var_tm(&v);
                let value = std::mem::replace(t, v.clone());
                self.emit_cmp(v, "=", value)?;
            }
        }
        self.emit_atom(&rel, args, neg, false)
    }

    /// Atom `rel(args)` as the relation and arguments the engine reads: a built-in's relation (an axis, a helper of
    /// `precedes_stop`, `dfs_first`, `components`, the Python producers), else `rel`'s. Not a test, a named
    /// `nearest` or an `ast` (`atom`).
    fn relation_atom(&mut self, rel: &str, args: &[At], neg: bool) -> Result<(String, Vec<Tm>), Error> {
        // A relation an argument names (`dfs_first`'s edge, `components`' own), a string a constant gives.
        let name_of = |me: &Self, t: &At, what: &str| match me.tv(t) {
            T::Var(v) => Ok(v),
            _ => Err(Error::Syntax(what.to_owned())),
        };
        let terms = |me: &mut Self, args: &[&At]| args.iter().map(|a| me.term_tm(a)).collect::<Result<Vec<_>, _>>();
        let _ = neg;
        match (rel, args) {
            // `nearest(n, _, set)`: n has an ancestor in the set, which is `inside(n, _, set)`; and negated.
            ("nearest", [n, _, set]) => {
                let set = self.set_name(rel, set)?;
                return Ok((format!("{AXIS}{set}"), vec![self.term_tm(n)?, Tm::Wild]));
            }
            // `nearest(n, a, set, c)`: a is n's nearest ancestor in the set and c the child of a that holds n strictly
            // below it, `(n, a, c)` rows the transducer makes (one sweep of each tape, `nearest_child_all`).
            ("nearest", [n, a, set, c]) => {
                let set = self.set_name(rel, set)?;
                let mut tm = terms(self, &[n, a, c])?;
                tm.push(Tm::Wild);
                return Ok((format!("{}{set}", crate::code_rule_dsl::logic::front::NEAREST_CHILD), tm));
            }
            // `nearest_in_field(n, a, set, f)`: the same, with the field the child hangs by (`field(a, f, c)`).
            ("nearest_in_field", [n, a, set, f]) => {
                let set = self.set_name(rel, set)?;
                let mut tm = terms(self, &[n, a])?;
                tm.push(Tm::Wild);
                tm.extend(terms(self, &[f])?);
                return Ok((format!("{}{set}", crate::code_rule_dsl::logic::front::NEAREST_CHILD), tm));
            }
            // `inside(n, a, set)`: a is an ancestor of n in the set; `has(a, n, set)`: n is a descendant of a in the
            // set. Both are `(n, a)` rows the transducer makes.
            ("inside" | "has", [x, y, set]) => {
                let set = self.set_name(rel, set)?;
                let (x, y) = (self.term_tm(x)?, self.term_tm(y)?);
                let (axis, args) = if rel == "inside" { (AXIS, vec![x, y]) } else { (DESCENDANTS, vec![y, x]) };
                return Ok((format!("{axis}{set}"), args));
            }
            ("precedes_stop", [a, b, set]) => {
                let rel = self.precedes_stop(set);
                return Ok((rel, terms(self, &[a, b])?));
            }
            ("dfs_first", [r, hit, first, edge, target]) | ("dfs_first_memo", [r, hit, first, edge, target, _]) => {
                let what = format!("{rel}: the edge, target and roots are relations, by name");
                let (edge, target) = (name_of(self, edge, &what)?, name_of(self, target, &what)?);
                let roots = if rel == "dfs_first_memo" { Some(name_of(self, &args[5], &what)?) } else { None };
                let rel = self.dfs_first(&edge, &target, roots.as_deref());
                return Ok((rel, terms(self, &[r, hit, first])?));
            }
            ("python_candidates", [call,report,reference,receiver,input,targets,context,member]) => {
                let name=|t:&At|name_of(self, t, "Python candidate inputs are relation names");
                let literal=|t:&At|match self.tv(t){T::Str(v)=>Ok(v),_=>Err(Error::Syntax("Python candidate context and member must be string literals".into()))};
                let (input,targets,context,member)=(name(input)?,name(targets)?,literal(context)?,literal(member)?);
                if !crate::code_rule_dsl::logic::front::PYTHON_CONTEXTS.contains(&context.as_str()) {return Err(Error::Syntax(format!("unknown Python execution context {context}")));}
                for name in [&input,&targets] {
                    if !self.columns_of(name.as_str()).is_some_and(|cols| cols.len() == 1) {return Err(Error::Syntax(format!("python_candidates: {name} must be a declared unary relation")));}
                }
                let native=Native::PythonCandidates{input:input.clone(),targets:targets.clone(),context,member};
                // Named by its native's content (decision 0639 §4): one native, one relation, in every module.
                let rel=if let Some(name)=self.find_native(&native) {name}else {
                    let Native::PythonCandidates{input,targets,context,member}=&native else {unreachable!("built above")};
                    let mut key=Vec::new();
                    for part in [input,targets,context,member] {put_bytes(&mut key, part.as_bytes());}
                    let rel=format!("rr_h_python_candidates_{}", name_digest(&key));
                    self.python_candidates_native(&rel, native);
                    rel
                };
                return Ok((rel, terms(self, &[call, report, reference, receiver])?));
            }
            ("python_qualified" | "python_origins" | "python_assigned" | "python_arguments", _) => {
                let kind=rel.strip_prefix("python_").unwrap();
                let width=if kind=="arguments" {5}else{2};
                let expected=width+1+usize::from(kind=="qualified");
                if args.len()!=expected {return Err(Error::Syntax(format!("{rel}: expected {expected} arguments")));}
                let what = "Python producer inputs are relation names";
                let input=name_of(self, &args[width], what)?;
                let targets=if kind=="qualified" {Some(name_of(self, &args[width+1], what)?)}else{None};
                let producer=self.python_producer(kind,&input,targets.as_deref());
                let own: Vec<&At> = args[..width].iter().collect();
                return Ok((producer, terms(self, &own)?));
            }
            ("components", [d, c, k, edge, own]) => {
                let what = "components: the edge and own relations are named";
                let (edge, own) = (name_of(self, edge, what)?, name_of(self, own, what)?);
                let rel = self.components(&edge, &own);
                return Ok((rel, terms(self, &[d, c, k])?));
            }
            _ => {}
        }
        if let Some((_, _)) = RELATION_ARG.iter().find(|(r, _)| *r == rel) {
            return not_yet(format!("the built-in {rel}"));
        }
        let args: Vec<&At> = args.iter().collect();
        Ok((rel.to_owned(), terms(self, &args)?))
    }

    /// `name(c, f, r, o)`: `native`'s Python call candidates (`Native::PythonCandidates`), made natively. Its one rule
    /// reads the input and the targets, so every pass that follows rule bodies (shared library parts, strata, demand)
    /// makes them before the candidates; its node atoms are a locality proof only (the native contract emits nodes
    /// from these documents).
    fn python_candidates_native(&mut self, name: &str, native: Native) {
        use crate::code_rule_dsl::logic::program_image::T;
        let Native::PythonCandidates { input, targets, .. } = &native else { unreachable!("python candidates") };
        self.prog.declare_cols(name, ["c", "f", "r", "o"].map(|n| (n, "node")));
        let p = &mut self.prog;
        let mut o = p.open_rule();
        p.put_head(&mut o, name, &["c", "f", "r", "o"].map(T::Var));
        p.put_atom(&mut o, input.as_str(), &[T::Var("d")], false, false);
        p.put_atom(&mut o, targets.as_str(), &[T::Var("q")], false, false);
        for n in ["c", "f", "r", "o"] {
            p.put_atom(&mut o, "node", &[T::Var("d"), T::Var(n), T::Wild, T::Wild, T::Wild], false, false);
        }
        self.close(o);
        self.add_native(name, native);
    }

    fn python_producer(&mut self, kind:&str, input:&str, targets:Option<&str>)->String {
        let native = Native::Python {kind:kind.into(),input:input.into(),targets:targets.map(str::to_owned)};
        let base = format!("rr_python_{kind}_{input}_{}",targets.unwrap_or(""));
        let mut rel = base.clone();
        let mut collision = 0;
        while let Some(existing) = self.get_native(&rel) {
            if existing == &native { return rel; }
            collision += 1;
            rel = format!("{base}__{collision}");
        }
        let vars=if kind=="arguments" {vec![("n","node"),("i","int"),("keyword","sym"),("spread","sym"),("value","node")]}else if kind=="qualified"{vec![("n","node"),("q","sym")]}else{vec![("n","node"),("value","node")]};
        use crate::code_rule_dsl::logic::program_image::{CmpOp, T};
        self.prog.declare_cols(&rel, vars.iter().map(|(n, t)| (n.to_string(), t.to_string())));
        let p = &mut self.prog;
        let mut o = p.open_rule();
        p.put_head(&mut o, rel.as_str(), &vars.iter().map(|(n, _)| T::Var(n)).collect::<Vec<_>>());
        p.put_atom(&mut o, input, &[T::Var("n")], false, false);
        p.put_atom(&mut o, "node", &[T::Var("d"), T::Var("n"), T::Wild, T::Wild, T::Wild], false, false);
        if let Some(t) = targets {
            p.put_atom(&mut o, t, &[T::Var("q")], false, false);
        } else {
            p.put_atom(&mut o, "node", &[T::Var("d"), T::Var("value"), T::Wild, T::Wild, T::Wild], false, false);
            if kind == "arguments" {
                for (name, value) in [("i", T::Int(0)), ("keyword", T::Str("")), ("spread", T::Str(""))] {
                    p.put_cmp(&mut o, T::Var(name), CmpOp::Eq, value);
                }
            }
        }
        self.close(o);
        self.add_native(&rel, native);
        rel
    }

    /// `dfs_first(_, _, _, edge, target)`'s relation `rr_dfs_<edge>_<target>` (`_<roots>` for `dfs_first_memo`):
    /// `(r, hit, first)`, made natively (`front::Native`). Its one rule reads its inputs, so it is evaluated after
    /// them; the evaluator makes its rows (`logic::native::dfs_first`), not the rule.
    fn dfs_first(&mut self, edge: &str, target: &str, roots: Option<&str>) -> String {
        let rel = match roots {
            Some(roots) => format!("rr_dfsm_{edge}_{target}_{roots}"),
            None => format!("rr_dfs_{edge}_{target}"),
        };
        if self.has_native(rel.as_str()) {
            return rel;
        }
        use crate::code_rule_dsl::logic::program_image::T;
        let p = &mut self.prog;
        let mut o = p.open_rule();
        p.put_head(&mut o, rel.as_str(), &[T::Var("r"), T::Var("hit"), T::Var("first")]);
        p.put_atom(&mut o, edge, &[T::Var("r"), T::Var("hit"), T::Var("first")], false, false);
        p.put_atom(&mut o, target, &[T::Var("hit")], false, false);
        if let Some(roots) = roots {
            p.put_atom(&mut o, roots, &[T::Var("r"), T::Wild], false, false);
        }
        self.close(o);
        // The edge relation's column types (a node, a number, a symbol); nodes where it is declared later.
        let edge_cols = self.columns_of(edge);
        let ty = |c: usize, or: &str| edge_cols.as_ref().and_then(|cols| cols.get(c)).map_or_else(|| or.to_owned(), |(_, t)| t.clone());
        let cols = [("r".to_owned(), ty(0, "node")), ("hit".to_owned(), ty(1, "node")), ("first".to_owned(), ty(2, "int"))];
        self.prog.declare_cols(&rel, cols.iter().map(|(c, t)| (c.to_string(), t.to_string())));
        self.add_native(&rel, Native::DfsFirst { edge: edge.to_owned(), target: target.to_owned(), roots: roots.map(str::to_owned) });
        rel
    }

    /// `components(_, _, _, edge, own)`'s relation `rr_components_<edge>_<own>`: `(d, c, key)`, made natively
    /// (`front::Native::Components`). Its one rule reads both inputs and joins two documents, so it is evaluated
    /// after them and in the cross-file part; the evaluator makes its rows, not the rule.
    fn components(&mut self, edge: &str, own: &str) -> String {
        let rel = format!("rr_components_{edge}_{own}");
        if self.has_native(rel.as_str()) {
            return rel;
        }
        use crate::code_rule_dsl::logic::program_image::T;
        let p = &mut self.prog;
        let mut o = p.open_rule();
        p.put_head(&mut o, rel.as_str(), &[T::Var("d"), T::Var("e"), T::Var("k")]);
        p.put_atom(&mut o, own, &[T::Var("d"), T::Var("k")], false, false);
        p.put_atom(&mut o, edge, &[T::Var("d"), T::Var("e")], false, false);
        p.put_atom(&mut o, own, &[T::Var("e"), T::Wild], false, false);
        self.close(o);
        let cols = [("d".to_owned(), "int".to_owned()), ("c".to_owned(), "int".to_owned()), ("k".to_owned(), "sym".to_owned())];
        self.prog.declare_cols(&rel, cols.iter().map(|(c, t)| (c.to_string(), t.to_string())));
        self.add_native(&rel, Native::Components { edge: edge.to_owned(), own: own.to_owned() });
        rel
    }

    /// `ast(d, n, { … }, NAME: v, …)`, or `ast(n, { … }, …)` with its document left unnamed.
    fn ast(&mut self, args: &[At]) -> Result<(), Error> {
        let positional: Vec<T> = args.iter().map(|a| self.tv(a)).filter(|a| !matches!(a, T::Named(..))).collect();
        let (document, node, matcher) = match positional.as_slice() {
            [T::Var(d), T::Var(n), T::Json(m)] => (d.clone(), n.clone(), m.clone()),
            [T::Var(n), T::Json(m)] => (self.fresh("d"), n.clone(), m.clone()),
            _ => return Err(Error::Syntax("ast takes (document, node, { … }) or (node, { … })".to_owned())),
        };
        let captures = args
            .iter()
            .filter_map(|a| match self.tv(a) {
                T::Named(name, v) => Some(match self.tv(&v) {
                    T::Var(v) => Ok((name, v)),
                    other => Err(Error::Syntax(format!("ast capture {name}: expected a variable, got {other:?}"))),
                }),
                _ => None,
            })
            .collect::<Result<Vec<_>, _>>()?;
        self.emit_ast(&document, &node, &matcher, &captures)
    }

    /// Term `a` lowered; a whole number as a float where `float` (`comparison`: compared with a float).
    fn term_as(&mut self, a: &At, float: bool) -> Result<Tm, Error> {
        match self.tv(a) {
            T::Num(n) if float => Ok(Tm::Int(float_key(format!("{n}.0").parse::<f64>().map_err(|_| Error::Syntax(format!("bad decimal number {n}.0")))?))),
            _ => self.term_tm(a),
        }
    }

    fn comparison(&mut self, l: &At, op: &'static str, r: &At, outer: &BTreeSet<String>) -> Result<(), Error> {
        // A float compared with a whole number: the number as a float (`to_float(t) > 86400`).
        let (lf, rf) = (self.is_float(l), self.is_float(r));
        let (l_float, r_float) = (!lf && rf, lf);
        match (self.tv(l), self.tv(r)) {
            (T::Var(v), T::Agg { op: agg, over, by, sep, body }) | (T::Agg { op: agg, over, by, sep, body }, T::Var(v)) if op == "=" => {
                self.aggregate(&v, &agg, over.as_ref(), &by, &sep, &body, outer)
            }
            (T::Agg { op: agg, over, by, sep, body }, _) | (_, T::Agg { op: agg, over, by, sep, body }) => {
                let left = matches!(self.tv(l), T::Agg { .. });
                let (other, float) = if left { (r, r_float) } else { (l, l_float) };
                let v = self.fresh("agg");
                self.aggregate(&v, &agg, over.as_ref(), &by, &sep, &body, outer)?;
                let other = self.term_as(other, float)?;
                // `$v = 0` with `$v` unbound would assign it (`front::cmp_binds`), and the planner may place it
                // before the aggregate: an equality is written `0 = $v`, a test that waits for the aggregate.
                let v = self.var_tm(&v);
                let (l, r) = if left && op != "=" { (v, other) } else { (other, v) };
                self.emit_cmp(l, op, r)
            }
            _ => {
                let (l, r) = (self.term_as(l, l_float)?, self.term_as(r, r_float)?);
                self.emit_cmp(l, op, r)
            }
        }
    }



    /// A relation of `vars`' values in the rule: the literals beside the one being lowered (`siblings`; their
    /// atoms and comparisons), projected on `vars`. It binds, inside a helper rule, variables its body only tests.
    fn context(&mut self, vars: &[String]) -> Result<(String, Vec<Tm>), Error> {
        let siblings = std::mem::take(&mut self.siblings);
        let context = |aggregates: bool| -> Vec<LitAt> {
            siblings
                .iter()
                .filter(|l| match self.lit(l) {
                    // `unset(x)` is the empty value, lowered in a rule's own body only: a context leaves it out (and
                    // holds more rows).
                    L::Atom { neg, rel, .. } => !neg && rel != "unset",
                    L::Cmp { l, r, .. } => aggregates || !matches!(self.tv(&l), T::Agg { .. }) && !matches!(self.tv(&r), T::Agg { .. }),
                    // `(v = t ; within(v, t))`: it may be all that ties two asked variables (pyi047's unread_comp_var
                    // ties a comprehension c to its target v only so). `bound_context` keeps it once what it reads is bound.
                    L::Group { .. } => self.plain_group(l),
                    _ => false,
                })
                .cloned()
                .collect()
        };
        // Inputs alone when they bind the variables: a context of derived relations ties the helper to them, and
        // to their recursion (`type_app(t, h, i, a) :- ann_input(t), …, field(m, "subscript", a), i = count : {
        // field(m, "subscript", a0), a0 < a }` with ann_input recursive through type_app would aggregate in its
        // own component). The context may hold more rows than the rule; the rule joins it with its own literals.
        // A derived atom over the head's variables alone, not of the clause's own heads, is the clause's demand
        // (`read_elsewhere(n, S) :- demand_read_elsewhere(n, S), …`): it narrows the context to the rows the rule is
        // asked for. Without it, a context of inputs over `n` is every identifier of every scope (up028: 1.7 M rows
        // of 9,032 nodes, where the demand asks for a loop target's few).
        // So is the clause's first literal, where the translator puts a demand whose columns are not the head's.
        // Neither may depend on the clause's heads: through one, the context would sit in the heads' recursion.
        let (head_vars, heads_now, first_atom) = (self.head_vars.clone(), self.heads.clone(), self.first_atom.clone());
        let deps = &self.deps;
        let seed_deps = self.seed_deps.as_deref();
        let reaches_heads = |rel: &str| -> bool {
            let mut seen: BTreeSet<&str> = BTreeSet::new();
            let mut todo = vec![rel];
            while let Some(r) = todo.pop() {
                if heads_now.contains(r) {
                    return true;
                }
                if seen.insert(r) {
                    todo.extend(deps.get(r).into_iter().flatten().map(String::as_str));
                    if let Some(sd) = seed_deps {
                        todo.extend(sd.get(r).into_iter().flatten().map(String::as_str));
                    }
                }
            }
            false
        };
        let demand_of_head = |l: &LitAt| match self.lit(l) {
            L::Atom { rel, neg: false, args, .. } => {
                !reaches_heads(&rel)
                    && !args.is_empty()
                    && (first_atom.as_deref() == Some(rel.as_str()) || args.iter().all(|a| matches!(self.tv(a), T::Var(v) if head_vars.contains(&v))))
            }
            _ => false,
        };
        let input_only = |l: &LitAt| match self.lit(l) {
            L::Atom { rel, .. } if self.has_input(&rel) => true,
            L::Atom { .. } => demand_of_head(l),
            L::Group { alts, .. } => alts.iter().flatten().all(|l| !matches!(self.lit(l), L::Atom { rel, .. } if !self.has_input(&rel))),
            _ => true,
        };
        let base: Vec<LitAt> = context(false).into_iter().filter(|l| input_only(l)).collect();
        // Of the inputs, only those that reach the variables asked about through shared variables: an input that
        // meets them nowhere (`text(nm, x)` beside `text(a, t)` asked for `t`) filters nothing the rule does not,
        // and joined in the context it is a cross product (every text times every text).
        let base = if vars.is_empty() {
            base
        } else {
            let mut reach: BTreeSet<String> = vars.iter().cloned().collect();
            let mut kept = vec![false; base.len()];
            let mut grew = true;
            while grew {
                grew = false;
                for (i, l) in base.iter().enumerate() {
                    let lv = self.vars_of(l);
                    if !kept[i] && !lv.is_disjoint(&reach) {
                        kept[i] = true;
                        reach.extend(lv);
                        grew = true;
                    }
                }
            }
            base.into_iter().zip(kept).filter_map(|(l, k)| k.then_some(l)).collect()
        };
        let (base, base_bound) = self.bound_context(base);
        // Aggregates stay out unless a variable needs one: `m = cat(…, body, …)` over `body = join … : { … }`.
        // So do atoms of the clause's own heads, where the rest binds the variables: through one, the aggregate
        // would sit in the head's recursion (`la_cb(n, e) :- …, la_cb(s, v), count : { la_vis(n, x, s2, …) } = 0`).
        // The context then holds more rows than the rule, which joins it with its own literals.
        let heads = self.heads.clone();
        let own = |l: &LitAt| matches!(self.lit(l), L::Atom { rel, .. } if heads.contains(&rel));
        let (first, bound) = self.bound_context(context(false).into_iter().filter(|l| !own(l)).collect());
        let (first, bound) = if vars.iter().all(|v| bound.contains(v)) { (first, bound) } else { self.bound_context(context(false)) };
        // A context whose literals leave the variables asked about in separate groups is their cross product (every
        // function times every name, where the derived atom that joins them is left out): the next choice is taken.
        let joined = |lits: &[LitAt]| {
            let Some(v0) = vars.first() else { return true };
            let mut reach: BTreeSet<String> = BTreeSet::from([v0.clone()]);
            let mut grew = true;
            while grew {
                grew = false;
                for l in lits.iter().filter(|l| matches!(self.lit(l), L::Atom { neg: false, .. }) || self.plain_group(l)) {
                    let lv = self.vars_of(l);
                    if !lv.is_disjoint(&reach) && !lv.is_subset(&reach) {
                        reach.extend(lv);
                        grew = true;
                    }
                }
            }
            vars.iter().all(|v| reach.contains(v))
        };
        let whole = if self.request_context { Some(self.bound_context(context(false))) } else { None };
        let context = if let Some((whole, _)) = whole.filter(|(_, b)| vars.iter().all(|v| b.contains(v))) {
            whole
        } else if !self.span_context && !self.request_context && vars.iter().all(|v| base_bound.contains(v)) && joined(&base) {
            base
        } else if vars.iter().all(|v| bound.contains(v)) {
            first
        } else {
            self.bound_context(context(true)).0
        };
        // Only the literals tied to `vars` through shared variables: one tied to none tests that some row exists
        // anywhere (`ann_root(_)` once `(s = a ; within(s, a))` is left out), which makes every row of the context
        // depend on every document. Leaving it out widens the context, which the rule joins with its own literals.
        let context = self.connected(context, vars);
        let context = self.placed_texts(context, vars);
        let context = self.connected(context, vars);
        let context = self.covering(context, vars)?;
        let ctx = self.fresh("ctx");
        let asked: BTreeSet<String> = vars.iter().cloned().collect();
        let decided = self.decide_conjunction(&context, &asked)?;
        let args = self.helper_of(&ctx, "ctx", vars, decided, &context, &asked)?;
        Ok((ctx, args))
    }

    /// `context` without a `text(v, t)` whose node `v` nothing else in it binds: a text is read of a bound node
    /// (`t = @rr_node_text(v)` past the inline bound, decision 0109), and such a `v` is bound by the rule, not the
    /// context (`perf101_rebinding(n, NAME) :- demand(n, NAME), within_stop(c6, n, …), field(c6, "name", c7),
    /// text(c7, t), text(NAME, t)`, a context of `c6`). Left out, it widens the context, which the rule joins with
    /// its own literals. A node equal to one bound is bound (`K = c3, text(K, KT)`), and a text asked about is kept:
    /// it is what binds it (FAST003's `KT`, the text its helpers are asked with, decision 0677).
    fn placed_texts(&self, context: Vec<LitAt>, vars: &[String]) -> Vec<LitAt> {
        let text_of = |l: &LitAt| match self.lit(l) {
            L::Atom { rel, neg: false, args, .. } if rel == "text" => {
                let var = |k: usize| match args.get(k).map(|a| self.tv(a)) {
                    Some(T::Var(v)) => Some(v),
                    _ => None,
                };
                var(0).map(|v| (v, var(1)))
            }
            _ => None,
        };
        let binders: Vec<LitAt> = context
            .iter()
            .filter(|l| matches!(self.lit(l), L::Atom { rel, neg: false, .. } if rel != "text" && test_of(&rel).is_none()))
            .cloned()
            .collect();
        let mut bound = self.body_vars(&binders);
        let mut grew = true;
        while grew {
            grew = false;
            for l in &context {
                if let L::Cmp { l, op: "=", r } = self.lit(l)
                    && let (T::Var(a), T::Var(b)) = (self.tv(&l), self.tv(&r))
                    && bound.contains(&a) != bound.contains(&b)
                {
                    bound.insert(if bound.contains(&a) { b } else { a });
                    grew = true;
                }
            }
        }
        let kept = context
            .into_iter()
            .filter(|l| text_of(l).is_none_or(|(v, t)| bound.contains(&v) || vars.contains(&v) || t.is_some_and(|t| vars.contains(&t))))
            .collect();
        // A comparison that read a node only the text bound goes with it (`@doc(FN) = @doc(BOUND)`).
        self.bound_context(kept).0
    }

    /// The literals of `context` reachable from `vars` through shared variables, in their order. A literal that
    /// ranges over a file's nodes (`docof(a, d)`, `node(d, a, …)`, `a` not asked about) is not reached through its
    /// document: tied to `vars` only so, it tests that some node exists in the same file, and joined in the context it
    /// is every pair of the file's nodes (`latest_alias`'s `max` beside `docof(a, d), docof(e, d)`: `docof(a, d),
    /// visit_index(a, _)` in the context of `(e, x)`, 18 M rows on 100 files). Left out, it widens the context, which
    /// the rule joins with its own literals. A relation of the document itself (`first_import(d, …)`) still is.
    fn connected(&self, context: Vec<LitAt>, vars: &[String]) -> Vec<LitAt> {
        let file_nodes = |l: &LitAt| -> Option<String> {
            let L::Atom { rel, args, neg: false } = self.lit(l) else { return None };
            let var = |k: usize| match args.get(k).map(|a| self.tv(a)) {
                Some(T::Var(v)) => Some(v),
                _ => None,
            };
            let (n, d) = match rel.as_str() {
                "docof" => (var(0)?, var(1)?),
                "node" => (var(1)?, var(0)?),
                _ => return None,
            };
            (!vars.contains(&n) && !vars.contains(&d)).then_some(d)
        };
        let mut reach: BTreeSet<String> = vars.iter().cloned().collect();
        let of: Vec<BTreeSet<String>> = context
            .iter()
            .map(|l| {
                let mut vs = self.vars_of(l);
                if let Some(d) = file_nodes(l) {
                    vs.remove(&d);
                }
                vs
            })
            .collect();
        // A test (`a != b`, `a < b`) ties nothing: it filters rows the other literals join. Kept where they reach all
        // its variables; reached through it, a context was the cross product of two groups (SIM109's `SECOND != FIRST`
        // paired every comparison of the corpus with every node, decision 0652).
        let test = |l: &LitAt| matches!(self.lit(l), L::Cmp { op, .. } if op != "=");
        let mut keep = vec![false; context.len()];
        loop {
            let mut grew = false;
            for (k, vs) in of.iter().enumerate() {
                if !keep[k] && !test(&context[k]) && !vs.is_disjoint(&reach) {
                    keep[k] = true;
                    reach.extend(vs.iter().cloned());
                    grew = true;
                }
            }
            if !grew {
                break;
            }
        }
        for (k, vs) in of.iter().enumerate() {
            if test(&context[k]) && vs.is_subset(&reach) {
                keep[k] = true;
            }
        }
        context.into_iter().zip(keep).filter(|(_, k)| *k).map(|(l, _)| l).collect()
    }

    /// A context's groups of literals (joined through variables other than `vars`), each joined once: the first
    /// group to bind a variable of `vars` as it is, a later one only as the asked variables it binds. Joined in
    /// whole, a later group multiplies the context's rows by its own: `within(c1, n), within(c2, n)` asked for `n`
    /// is every pair of n's descendants (1.3 G rows on 20 files). Left out, it no longer narrows the context, which
    /// then holds every row the first group does (O125's cold run 346 -> 437 G instructions). So such a group is a
    /// relation of its own over the asked variables it binds, a row per distinct binding, joined in its place. A
    /// group that reads an asked variable it does not bind, or binds none, stays as it is.
    fn covering(&mut self, context: Vec<LitAt>, vars: &[String]) -> Result<Vec<LitAt>, Error> {
        let asked: BTreeSet<String> = vars.iter().cloned().collect();
        let of: Vec<BTreeSet<String>> = context.iter().map(|l| self.vars_of(l)).collect();
        // Each literal's group: literals sharing a variable not asked about are one group.
        let mut group: Vector<usize> = (0..context.len()).collect();
        fn root(g: &mut [usize], mut i: usize) -> usize {
            while g[i] != i {
                g[i] = g[g[i]];
                i = g[i];
            }
            i
        }
        for i in 0..context.len() {
            for j in 0..i {
                if of[i].iter().any(|v| !asked.contains(v) && of[j].contains(v)) {
                    let (a, b) = (root(&mut group, i), root(&mut group, j));
                    group[a] = b;
                }
            }
        }
        let groups: Vector<usize> = (0..context.len()).map(|k| root(&mut group, k)).collect();
        // The variables a binding atom binds: its plain arguments. One it computes from (`jb(@sub(p, 1), 92)`) it
        // reads: lowered, that is `t = @sub(p, 1), jb(t, 92)`, and a cover of it alone could not place `p`.
        let bound_by: Vec<BTreeSet<String>> = context
            .iter()
            .map(|l| match self.lit(l) {
                L::Atom { args, .. } if self.binding_atom(l) => args.iter().filter_map(|a| match self.tv(a) { T::Var(v) => Some(v), _ => None }).collect(),
                _ => BTreeSet::new(),
            })
            .collect();
        // Per group: the asked variables its binding atoms bind, and those any of its literals reads.
        let asked_in = |g: usize, only_binding: bool| -> BTreeSet<String> {
            (0..context.len())
                .filter(|&k| groups[k] == g)
                .flat_map(|k| {
                    let vars = if only_binding { bound_by[k].clone() } else { of[k].clone() };
                    vars.into_iter().filter(|v| asked.contains(v)).collect::<Vec<_>>()
                })
                .collect()
        };
        let mut covered: BTreeSet<String> = BTreeSet::new();
        // A group's place: kept whole, or joined as the asked variables it binds.
        let mut whole: BTreeSet<usize> = BTreeSet::new();
        let mut projected: Vec<(usize, Vec<String>)> = Vec::new();
        // Or left out: a group binding no asked variable (`root(a), (s = a ; within(s, a))` before `kind(s,
        // "string")` asked for s) only narrows what later groups bind, at the cost of its own rows.
        let mut left: BTreeSet<usize> = BTreeSet::new();
        for &g in groups.iter().take(context.len()) {
            if whole.contains(&g) || left.contains(&g) || projected.iter().any(|(p, _)| *p == g) {
                continue;
            }
            let bound = asked_in(g, true);
            // A group naming two asked variables ties them (`child(c, fc, _), field(fc, "left", t), (v = t ;
            // within(v, t))` ties c to v): left out, the groups binding each are a product, c's rows times v's
            // (pyi047's unread_comp_var: 122 M rows, tens of GB). It stays.
            // A single-atom group over a base relation keyed on an already-covered variable (e.g. `docof($n, _)`,
            // `kind($n, _)`, `text($n, _)`, `span($n, _, _)`, `node(_, $n, _, _, _)`) has at most one row per binding:
            // keeping it whole introduces no witness cross-product and avoids materializing a full-corpus `no_inline`
            // `rr_h_cover_*` relation (e.g. 46k rows / 13 ms for `docof` and 11 ms for `kind` on python-317).
            let single_keyed_base = || -> bool {
                let mut iter = (0..context.len()).filter(|&k| groups[k] == g);
                let (Some(k), None) = (iter.next(), iter.next()) else { return false };
                let L::Atom { rel, args, neg: false } = self.lit(&context[k]) else { return false };
                let key_col = match rel.as_str() {
                    "docof" | "kind" | "text" | "span" | "doc" | "tape" => 0,
                    "node" if args.len() == 5 => 1,
                    _ => return false,
                };
                args.get(key_col).is_some_and(|a| matches!(self.tv(a), T::Var(v) if bound.contains(&v)))
            };
            // A redundant 1-variable cover group whose positive atoms are only unconstrained `node` / `nearest`
            // predicates or 2-node helpers defined purely over them (e.g. `src_before(t, c)`, `rcx_before(m, n)`,
            // `hook_before(x, n)`, `same_scope(m, u)`): without narrowing, materializing a standalone `no_inline`
            // `rr_h_cover_*` relation joins O(N^2) node pairs per file (58M+ rows/chunk), while leaving it out of
            // a demand context is sound (the rule itself still enforces it).
            let unbounded_node_cover = || -> bool {
                if bound.len() > 1 {
                    return false;
                }
                let is_node_only_helper = |rel: &str| -> bool {
                    let mut any = false;
                    let mut all_ok = true;
                    for d in self.deps.get(rel).into_iter().flatten().chain(
                        self.seed_deps.as_deref().and_then(|sd| sd.get(rel)).into_iter().flatten(),
                    ) {
                        any = true;
                        if d != "node" && d != "nearest" && d != "doc" && !d.starts_with("rr_nearest_") && !self.sets.contains(d) {
                            all_ok = false;
                            break;
                        }
                    }
                    any && all_ok
                };
                let mut node_vars: Vec<String> = Vec::new();
                let mut has_helper = false;
                let mut has_other_pos = false;
                for k in (0..context.len()).filter(|&k| groups[k] == g) {
                    match self.lit(&context[k]) {
                        L::Atom { rel, args, neg: false } => {
                            if rel == "node" && args.len() == 5 && !matches!(self.tv(&args[2]), T::Str(_)) {
                                if let T::Var(v) = self.tv(&args[1]) {
                                    if !node_vars.contains(&v) {
                                        node_vars.push(v);
                                    }
                                } else {
                                    has_other_pos = true;
                                }
                            } else if (rel == "nearest" || rel.starts_with("rr_nearest_")) && args.len() >= 2 {
                                if let T::Var(v) = self.tv(&args[0]) {
                                    if !node_vars.contains(&v) {
                                        node_vars.push(v);
                                    }
                                } else {
                                    has_other_pos = true;
                                }
                            } else if args.len() == 2 && is_node_only_helper(&rel) {
                                has_helper = true;
                                for a in &args {
                                    if let T::Var(v) = self.tv(a)
                                        && !node_vars.contains(&v)
                                    {
                                        node_vars.push(v);
                                    }
                                }
                            } else if rel != "doc" {
                                has_other_pos = true;
                            }
                        }
                        L::Cmp { .. } | L::Atom { neg: true, .. } => {}
                        _ => has_other_pos = true,
                    }
                }
                !has_other_pos && (node_vars.len() >= 2 || has_helper)
            };
            if (bound.is_empty() && asked_in(g, false).len() <= 1) || (bound.is_subset(&covered) && unbounded_node_cover()) {
                left.insert(g);
            } else if bound.is_empty() || !bound.is_subset(&covered) {
                covered.extend(bound);
                whole.insert(g);
            } else if asked_in(g, false).is_subset(&bound) && !single_keyed_base() {
                projected.push((g, vars.iter().filter(|v| bound.contains(*v)).cloned().collect()));
            } else {
                whole.insert(g);
            }
        }
        // A variable no group binds is left to the context as it was.
        if !asked.is_subset(&covered) || (projected.is_empty() && left.is_empty()) {
            return Ok(context);
        }
        // A left-out group's tests of the requested keys alone stay: they introduce no witness cross product, and
        // without them annotation demand asks to parse every type expression. So does a disjunction of such tests
        // (`(kind(s, "string") ; kind(s, "concatenated_string"))`): left out, RUF013's `allows` asked to parse every
        // annotation, `parsed` held of `int`, and `shown`'s `!parsed` refused every finding (Q247).
        let membership: Vec<bool> = context.iter().map(|l| membership(self, l, &asked)).collect();
        let mut members: BTreeMap<usize, Vec<LitAt>> = BTreeMap::new();
        for (l, g) in context.iter().zip(&groups) {
            if !whole.contains(g) && !left.contains(g) {
                members.entry(*g).or_default().push(l.clone());
            }
        }
        // A cover of two or more asked variables ties them through variables not asked (c414's `call_nkwargs(c, n),
        // call_nkwargs(s, n)`): alone it is every pair with the same `n`, 38.8 M rows on 50 files where the context
        // reaches a handful. Its body leads with the whole groups that bind its variables, so it holds only the
        // bindings the context can reach, still a row per binding.
        let whole_binding: Vec<(BTreeSet<String>, Vec<LitAt>)> = whole
            .iter()
            .map(|&g| {
                let lits = context.iter().zip(&groups).filter(|(_, h)| **h == g).map(|(l, _)| l.clone()).collect();
                (asked_in(g, true), lits)
            })
            .collect();
        let mut out = Vec::new();
        for ((l, g), member) in context.into_iter().zip(groups).zip(membership) {
            if whole.contains(&g) || (left.contains(&g) && member) {
                out.push(l);
                continue;
            }
            if left.contains(&g) {
                continue;
            }
            // In the first literal's place: the group as the asked variables it binds.
            let Some(lits) = members.remove(&g) else { continue };
            let cols = projected.iter().find(|(p, _)| *p == g).map(|(_, c)| c.clone()).expect("a projected group");
            let rel = self.fresh("cover");
            // A request's cover of one variable leads with the whole groups' literals that bind it from a relation a
            // producer makes off a tape (`syntax::taped`: `string_annotation`): answered in the fixpoint (decision 0431
            // §8), such a relation grows as values are admitted (a string nested in one), and a cover read before the
            // request could hold none of a value's nodes. Led by it, the cover is the request's component's, its other
            // literals read by the bound variable, a value's rows among them.
            let taped = |me: &Self, l: &LitAt| matches!(me.lit(l), L::Atom { rel, neg: false, .. } if crate::code_rule_dsl::facts::vtab::syntax::taped(&rel)) && me.body_vars(std::slice::from_ref(l)).iter().any(|v| cols.contains(v));
            let lits = if cols.len() > 1 {
                let mut narrowed: Vec<LitAt> = whole_binding.iter().filter(|(b, _)| cols.iter().any(|c| b.contains(c))).flat_map(|(_, l)| l.iter().cloned()).collect();
                narrowed.extend(lits);
                narrowed
            } else if self.request_context {
                let mut narrowed: Vec<LitAt> = whole_binding.iter().flat_map(|(_, l)| l.iter().filter(|l| taped(self, l)).cloned()).collect();
                narrowed.extend(lits);
                narrowed
            } else {
                lits
            };
            let asked: BTreeSet<String> = cols.iter().cloned().collect();
            let decided = self.decide_conjunction(&lits, &asked)?;
            self.helper_of(&rel, "cover", &cols, decided, &lits, &asked)?;
            // Stored (decision 0099's `no_inline`): the cover is the groups the context reaches, made once. Unfolded
            // into its reader (an aggregate's witnesses), its join runs again for every witness: `p49_rr_cover5`'s
            // `need` and `reset` of each name in a document, 45 s of one stratum over 91 files of the data layer.
            self.dirty_qualifiers = true;
            self.prog.edit(|b| b.qualifiers(), |q| Field::Qualifiers(q), |all| {
                all.entry(rel.clone()).or_default().insert("no_inline".to_owned());
            });
            out.push(LitAt::Made(rel, cols));
        }
        Ok(out)
    }

    /// A context's atoms and the comparisons it can evaluate, in order, and the variables they bind. An atom that
    /// computes an argument (`named(i, a, lo + r1 + r2, _)`, lowered `t = lo + r1 + r2, named(i, a, t, _)`) reads
    /// its variables: it stays once the rest binds them, else it is left out, widening the context. Kept, it was a
    /// cover of `i` that could not place `t` (eslint-sort-imports' fix, beside the counts the context leaves out).
    fn bound_context(&self, mut context: Vec<LitAt>) -> (Vec<LitAt>, BTreeSet<String>) {
        loop {
            let (kept, bound) = self.bound_context_once(context.clone());
            let unready = |l: &LitAt| !self.computed_reads(l).is_subset(&bound);
            if !kept.iter().any(unready) {
                return (kept, bound);
            }
            context.retain(|l| !unready(l));
        }
    }

    /// `bound_context` with every atom kept: an atom binds its plain arguments, not what it computes from.
    fn bound_context_once(&self, context: Vec<LitAt>) -> (Vec<LitAt>, BTreeSet<String>) {
        // A comparison stays only if the context binds what it reads (`k > 1` needs the count that binds k, which
        // is left out): the context may hold more rows than the rule, and the rule joins it with its own literals.
        let mut bound = BTreeSet::new();
        for l in context.iter().filter(|l| self.binding_atom(l)) {
            if let L::Atom { args, .. } = self.lit(l) {
                for a in &args {
                    if let T::Var(v) = self.tv(a) {
                        bound.insert(v);
                    }
                }
            }
        }
        let (atoms, mut cmps): (Vec<LitAt>, Vec<LitAt>) = context.into_iter().partition(|l| matches!(self.lit(l), L::Atom { .. }));
        let mut context = atoms;
        loop {
            let ready = cmps.iter().position(|c| self.cmp_ready(c, &bound));
            let Some(k) = ready else { break };
            let c = cmps.remove(k);
            bound.extend(self.vars_of(&c));
            context.push(c);
        }
        // A plain disjunction (`plain_group`) stays once each alternative grounds what it reads given `bound`; it binds
        // the variables every alternative binds. Otherwise it is left out, widening the context.
        let mut grew = true;
        while grew {
            grew = false;
            if let Some(k) = cmps.iter().position(|g| self.group_binds(g, &bound).is_some()) {
                let g = cmps.remove(k);
                bound.extend(self.group_binds(&g, &bound).expect("ready"));
                context.push(g);
                grew = true;
            }
        }
        (context, bound)
    }

    /// The variables an atom's computed arguments read (`lo` and `r1` in `named(i, a, lo + r1, _)`); none for another
    /// literal or a plain argument.
    fn computed_reads(&self, l: &LitAt) -> BTreeSet<String> {
        let L::Atom { args, .. } = self.lit(l) else { return BTreeSet::new() };
        let mut vs = BTreeSet::new();
        for a in &args {
            if !matches!(self.tv(a), T::Var(_)) {
                vs.extend(self.term_var_set(a));
            }
        }
        vs
    }

    /// Whether term `a` can be evaluated given outer `bound`: every variable read outside an aggregate's own locally
    /// bound variables is in `bound`.
    fn term_ready(&self, a: &At, bound: &BTreeSet<String>) -> bool {
        match self.tv(a) {
            T::Var(v) => bound.contains(&v),
            T::Tick(_) => self.term_var_set(a).is_subset(bound),
            T::Call { args, .. } => args.iter().all(|a| self.term_ready(a, bound)),
            T::Bin { l, r, .. } => self.term_ready(&l, bound) && self.term_ready(&r, bound),
            T::Neg(x) | T::Named(_, x) => self.term_ready(&x, bound),
            T::Agg { over, by, body, .. } => {
                // Inside an aggregate body, variables bound by its own positive atoms (plus equalities/groups over
                // `bound` and those atoms) are local to the aggregate, not required from outer `bound`.
                let mut inner = bound.clone();
                let mut cmps = Vec::new();
                for l in &body {
                    if self.binding_atom(l) {
                        if let L::Atom { args, .. } = self.lit(l) {
                            for arg in &args {
                                if let T::Var(v) = self.tv(arg) {
                                    inner.insert(v);
                                }
                            }
                        }
                    } else if matches!(self.lit(l), L::Cmp { .. } | L::Group { .. }) {
                        cmps.push(l.clone());
                    }
                }
                loop {
                    if let Some(k) = cmps.iter().position(|c| self.cmp_ready(c, &inner)) {
                        let c = cmps.remove(k);
                        inner.extend(self.vars_of(&c));
                    } else if let Some(k) = cmps.iter().position(|g| self.group_binds(g, &inner).is_some()) {
                        let g = cmps.remove(k);
                        inner.extend(self.group_binds(&g, &inner).expect("ready"));
                    } else {
                        break;
                    }
                }
                let mut needed = Vec::new();
                over.iter().for_each(|o| self.term_vars(o, &mut needed));
                by.iter().for_each(|b| self.term_vars(b, &mut needed));
                body.iter().for_each(|l| self.lit_vars(l, &mut needed));
                needed.iter().all(|v| inner.contains(v))
            }
            T::Wild | T::Num(_) | T::Float(_) | T::Str(_) | T::Json(_) => true,
        }
    }

    /// Whether comparison `c` can be evaluated given `bound`: an equality may bind one side from the other, any other
    /// comparison reads only bound variables.
    fn cmp_ready(&self, c: &LitAt, bound: &BTreeSet<String>) -> bool {
        let L::Cmp { l, op, r } = self.lit(c) else { return false };
        let unbound = |t: &At| matches!(self.tv(t), T::Var(x) if op == "=" && !bound.contains(&x));
        if unbound(&l) {
            self.term_ready(&r, bound)
        } else if unbound(&r) {
            self.term_ready(&l, bound)
        } else {
            self.term_ready(&l, bound) && self.term_ready(&r, bound)
        }
    }

    /// `( a ; b )`, positive, each alternative only positive atoms (no text test, no `earlier`) and comparisons without
    /// aggregates: a disjunction a context can hold.
    fn plain_group(&self, l: &LitAt) -> bool {
        let L::Group { alts, neg: false } = self.lit(l) else { return false };
        !alts.is_empty()
            && alts.iter().all(|alt| {
                alt.iter().all(|l| match self.lit(l) {
                    // `unset(x)` is the empty value, lowered in a rule's own body only: no relation a context reads.
                    L::Atom { rel, neg: false, .. } => test_of(&rel).is_none() && rel != "earlier" && rel != "unset",
                    L::Cmp { l, r, .. } => !matches!(self.tv(&l), T::Agg { .. }) && !matches!(self.tv(&r), T::Agg { .. }),
                    _ => false,
                })
            })
    }

    /// The variables plain group `g` binds given `bound` (those every alternative binds), if each alternative grounds
    /// its comparisons: an equality may bind one side from the other, any other comparison reads only bound ones.
    fn group_binds(&self, g: &LitAt, bound: &BTreeSet<String>) -> Option<BTreeSet<String>> {
        let L::Group { alts, .. } = self.lit(g) else { return None };
        if !self.plain_group(g) {
            return None;
        }
        let mut all: Option<BTreeSet<String>> = None;
        for alt in &alts {
            let mut have = bound.clone();
            have.extend(self.body_vars(&alt.iter().filter(|l| matches!(self.lit(l), L::Atom { .. })).cloned().collect::<Vec<_>>()));
            let mut cmps: Vec<&LitAt> = alt.iter().filter(|l| matches!(self.lit(l), L::Cmp { .. })).collect();
            loop {
                let ready = cmps.iter().position(|c| self.cmp_ready(c, &have));
                let Some(k) = ready else { break };
                have.extend(self.vars_of(cmps.remove(k)));
            }
            if !cmps.is_empty() {
                return None;
            }
            all = Some(match all {
                None => have,
                Some(a) => a.intersection(&have).cloned().collect(),
            });
        }
        all
    }

    /// Whether a positive atom beside the literal being lowered (not a text test or `earlier`) binds `v`. `within`
    /// and `within_stop` bind both ends: they are the engine's relation (decision 0050).
    fn bound_beside(&self, v: &str) -> bool {
        let atoms: Vec<LitAt> = self.siblings.iter().filter(|l| self.binding_atom(l)).cloned().collect();
        let mut bound = self.body_vars(&atoms);
        // And what the rule's equalities bind from those, to a fixed point: `x = t` once t's variables are bound,
        // and a bound text split by `q = @dot(m, x)` (`cat`'s parts), as lowering writes `split_dot`: a printed
        // program binds by these what its source bound by an atom.
        loop {
            let before = bound.len();
            for l in &self.siblings {
                let L::Cmp { l, op: "=", r } = self.lit(l) else { continue };
                for (a, b) in [(&l, &r), (&r, &l)] {
                    let tb = self.term_var_set(b);
                    match (self.tv(a), self.tv(b)) {
                        (T::Var(x), _) if !bound.contains(&x) && !tb.contains(&x) && tb.iter().all(|y| bound.contains(y)) => {
                            bound.insert(x);
                        }
                        (T::Var(q), T::Call { name, functor: true, args }) if name == "dot" && bound.contains(&q) => {
                            for t in &args {
                                bound.extend(self.term_var_set(t));
                            }
                        }
                        _ => {}
                    }
                }
            }
            if bound.len() == before {
                break;
            }
        }
        bound.contains(v)
    }







    #[allow(clippy::too_many_arguments)]
    /// A `min` or `max` bounded by its probe (decision 0511): `u = max t : { B(k, t), t < r }` with `r` bound outside
    /// the body and read nowhere else in it. Its body less the bound is the group's values, the same for every probe:
    /// lowered as an aggregate of its own, it is one helper of the group's keys and values, not a row per probe and
    /// value under the bound. The bound goes on the aggregate's op, and each engine searches or filters the group by
    /// it. A number's bound only: nodes and symbols order by keys `front::order_nodes` writes, after this. The op, and
    /// the body's literal that is the bound. `RERAIL_ASOF=off` leaves the aggregate as written, for measuring.
    fn bounded(&self, op: &AggOp, over: Option<&str>, body: &[LitAt], outer: &BTreeSet<String>) -> Option<(AggOp, usize)> {
        let max = match op {
            AggOp::Max => true,
            AggOp::Min => false,
            _ => return None,
        };
        let t = over?;
        if crate::code_rule_dsl::logic::profile::var("RERAIL_ASOF").is_ok_and(|v| v == "off") {
            return None;
        }
        // `t < r` for a max (`r > t` the same), `t > r` for a min; `<=` and `>=` not strict.
        let side = |l: &LitAt| -> Option<(String, bool)> {
            let L::Cmp { l, op, r } = self.lit(l) else { return None };
            let (T::Var(a), T::Var(b)) = (self.tv(&l), self.tv(&r)) else { return None };
            let (r, op) = if a == t {
                (b, op)
            } else if b == t {
                (a, match op { "<" => ">", "<=" => ">=", ">" => "<", ">=" => "<=", o => o })
            } else {
                return None;
            };
            let strict = match (max, op) {
                (true, "<") | (false, ">") => true,
                (true, "<=") | (false, ">=") => false,
                _ => return None,
            };
            (r != t && outer.contains(r.as_str())).then_some((r, strict))
        };
        let found: Vec<(usize, String, bool)> = body.iter().enumerate().filter_map(|(i, l)| side(l).map(|(r, strict)| (i, r, strict))).collect();
        let [(at, ref bound, strict)] = found[..] else { return None };
        let rest: Vec<&LitAt> = body.iter().enumerate().filter(|&(i, _)| i != at).map(|(_, l)| l).collect();
        let mut read = Vec::new();
        rest.iter().for_each(|l| self.lit_vars(l, &mut read));
        if rest.is_empty() || read.iter().any(|v| v == bound) {
            return None;
        }
        // The value is a number where a declared relation of the body holds it (an `int` column, as the engine names
        // it), and nowhere a node or a symbol.
        let mut types = rest.iter().flat_map(|l| match self.lit(l) {
            L::Atom { rel, args, neg: false } => {
                let cols = self.columns_of(&rel).unwrap_or_default();
                args.iter().zip(cols).filter(|(a, _)| matches!(self.tv(a), T::Var(v) if v == t)).map(|(_, (_, ty))| ty).collect::<Vec<_>>()
            }
            _ => Vec::new(),
        });
        let number = |ty: &str| matches!(ty, "int" | "number");
        if !types.next().is_some_and(|ty| number(&ty)) || types.any(|ty| !number(&ty)) {
            return None;
        }
        Some((AggOp::Bounded { max, bound: bound.clone(), strict }, at))
    }

    fn aggregate(&mut self, var: &str, agg: &str, over: Option<&At>, by: &[At], sep: &Option<String>, body: &[LitAt], outer: &BTreeSet<String>) -> Result<(), Error> {
        // A value or key that is a term (`sum strlen(x) - strlen(a)`) is a variable the body binds.
        let mut body = body.to_vec();
        let mut variable = |t: &At, me: &mut Self| match me.tv(t) {
            T::Var(v) => v,
            _ => {
                let v = me.fresh("val");
                body.push(LitAt::Eq(v.clone(), t.clone()));
                v
            }
        };
        let over = over.map(|t| variable(t, self));
        let by: Vec<String> = by.iter().map(|t| variable(t, self)).collect();
        let body = body.as_slice();
        let op = match agg {
            "count" => AggOp::Count,
            "min" => AggOp::Min,
            "max" => AggOp::Max,
            "sum" => AggOp::Sum,
            "product" => AggOp::Product,
            // With no `sep`, the texts are joined as they are.
            "join" => AggOp::Join { by: by.clone(), sep: sep.clone().unwrap_or_default() },
            // Soufflé's mean is a decimal number, and the engine has none.
            "mean" => return not_yet("the aggregate mean (a decimal number)"),
            other => return not_yet(format!("the aggregate {other}")),
        };
        if (!by.is_empty() || sep.is_some()) && agg != "join" {
            return Err(Error::Syntax(format!("{agg} takes no `by` or `sep`")));
        }
        if op != AggOp::Count && over.is_none() {
            return Err(Error::Syntax(format!("{agg} needs the variable it aggregates")));
        }
        // A `min` or `max` bounded by its probe (decision 0511) is the aggregate of its body less the bound, the bound
        // on its op: one helper of the group's keys and values, not a row per probe and value under the bound.
        let unbounded: Vec<LitAt>;
        let (op, body) = match self.bounded(&op, over.as_deref(), body, outer) {
            Some((bounded, at)) => {
                unbounded = body.iter().enumerate().filter(|&(i, _)| i != at).map(|(_, l)| l.clone()).collect();
                (bounded, unbounded.as_slice())
            }
            None => (op, body),
        };
        // The body's own variables the aggregate reads: its value, and a join's keys.
        let own = |v: &str| over.as_deref() == Some(v) || by.iter().any(|b| b == v);
        let ours = |v: &str| !outer.contains(v);
        // One plain atom: the engine's aggregate reads it. The built-ins lowering writes out (axes, core.rerail's tree
        // arithmetic, …) are no relations of the program, so a body of one of them goes through the helper.
        if let [one] = body
            && let L::Atom { rel, args, neg: false } = self.lit(one)
            && test_of(&rel).is_none()
            && !matches!(rel.as_str(), "nearest" | "inside" | "has" | "split_dot" | "ast" | "within" | "within_stop" | "precedes_stop" | "match_all" | "match" | "unset")
            && !self.rewritten(&rel)
        {
            let (rel, mut args) = self.relation_atom(&rel, &args, false)?;
            let names: Vec<Option<String>> = args.iter().map(|t| tm_var(&self.prog, t).map(str::to_owned)).collect();
            let at = |v: &String| names.iter().position(|w| w.as_ref() == Some(v));
            // A variable of the body's own the atom repeats is an equality the engine's aggregate would not test, and
            // a key or value the atom lacks is the helper's error below.
            let repeated = names.iter().flatten().any(|v| ours(v) && names.iter().filter(|w| w.as_ref() == Some(v)).count() > 1);
            let placed = over.iter().chain(&by).all(|v| at(v).is_some());
            if !repeated && placed {
                // A variable only the body uses is counted over, not grouped by: a wildcard to the engine.
                for (t, name) in args.iter_mut().zip(&names) {
                    if name.as_ref().is_some_and(|v| ours(v) && !own(v)) {
                        *t = Tm::Wild;
                    }
                }
                return self.emit_agg(var, &op, over.as_deref(), &rel, args);
            }
        }
        // Otherwise a helper relation of the body. `count` and `sum` range over the body's rows, a multiset of the
        // aggregated value, so they keep every variable; `min`, `max` and `join` (of distinct rows) keep those they
        // read (the aggregated one and a join's keys) and those the rule shares.
        //
        // A `_` in one of the body's atoms ranges over the rows as a variable does (Soufflé counts the tuples): for
        // `count`, `sum` and `product` it is named, so `count : { match_all(",", n, _) }` counts each match rather than
        // the one row the helper had without it.
        let named: Vec<LitAt>;
        let body = if matches!(op, AggOp::Count | AggOp::Sum | AggOp::Product) {
            let mut out = Vec::new();
            for l in body {
                match self.lit(l) {
                    L::Atom { rel, args, neg: false } if !matches!(rel.as_str(), "nearest" | "inside" | "has" | "split_dot" | "ast" | "within" | "within_stop" | "precedes_stop" | "unset") => {
                        let mut sub = None;
                        for a in &args {
                            if let At::Node(w, _) = a
                                && matches!(self.tv(a), T::Wild)
                            {
                                let v = self.fresh("any");
                                let base = reads::sub_of_lit(l);
                                let s = *sub.get_or_insert_with(|| self.new_sub(base));
                                self.set_sub(s, *w, v);
                            }
                        }
                        out.push(sub.map_or_else(|| l.clone(), |s| reads::with_sub(l, s)));
                    }
                    _ => out.push(l.clone()),
                }
            }
            named = out;
            named.as_slice()
        } else {
            body
        };
        let mut inner = self.body_vars(body);
        // A nested aggregate's variables that the rule shares are the helper's too: in `count : { ident(x), count : {
        // ref(n, f, x) } = 0 }`, the inner count is per (f, x), so the helper is a relation of f and x, and f is bound
        // inside it by the context. Without f, the inner count read it free, and the outer could not group by it.
        let mut nested = Vec::new();
        body.iter().for_each(|l| self.lit_vars(l, &mut nested));
        inner.extend(nested.into_iter().filter(|v| outer.contains(v)));
        // `match_all`'s groups are variables of the body too, named in its regex: each match is a row to count.
        for l in body {
            if let L::Atom { rel, args, neg: false } = self.lit(l)
                && rel == "match_all"
                && let Some(T::Str(re)) = args.first().map(|a| self.tv(a))
            {
                inner.extend(groups(&re));
            }
        }
        // In order of name, a helper's (`rr_any12`) by its number: linking renumbers a module's helpers after the
        // modules before it (decision 0246 §2), which keeps the order of numbers, not of their digits.
        let mut ordered: Vec<String> = inner.iter().cloned().collect();
        ordered.sort_by(|a, b| helper_order(a).cmp(&helper_order(b)));
        let cols: Vec<String> = ordered.iter().filter(|v| matches!(op, AggOp::Count | AggOp::Sum | AggOp::Product) || own(v) || outer.contains(*v)).cloned().collect();
        if let Some(v) = over.iter().chain(&by).find(|v| !cols.contains(v)) {
            return Err(Error::Syntax(format!("{agg}: {v} is not bound in its body")));
        }
        let name = self.fresh("agg");
        let decided = self.decide_conjunction(body, outer)?;
        // A shared variable the body only tests (`count : { slash_at(ps, j), i < j }`) is bound inside the helper by
        // a context relation: the rule's other literals, projected on those variables.
        // `match_all` over a text the rule binds reads it, as a test does: its spans or texts come from the context.
        let binders = |me: &Self, attributes: bool| -> BTreeSet<String> {
            me.body_vars(
                &body
                    .iter()
                    .filter(|l| me.binds_columns(l))
                    .filter(|l| !matches!(me.lit(l), L::Atom { rel, .. } if matches!(rel.as_str(), "match_all" | "match") || (!attributes && matches!(rel.as_str(), "node" | "line" | "end_line"))))
                    .cloned()
                    .collect::<Vec<_>>(),
            )
        };
        // A node's attribute (`node`, `line`, `end_line`) holds of every node: a shared variable it alone binds ranges
        // over the corpus's nodes in the helper. One such variable is a row per node, as the body's other literals
        // allow; two or more are every pair of them (RUF018's `count : { node(_, c, …), node(_, R, …), s >= e, … }`, 53
        // M rows of 7,303 nodes), so they are bound by the context instead. Bound by the context, one alone is no
        // better and may be worse: a context tying it to another of the body's through a document (TRY004's
        // `node(d, n, …), seen_import(s, …), node(d, s, …)`) is a cover of every pair of a file's nodes, 386 k rows on
        // one file.
        let (with_attributes, without) = (binders(self, true), binders(self, false));
        let by_attributes = inner.iter().filter(|v| outer.contains(*v) && with_attributes.contains(*v) && !without.contains(*v)).count();
        let bound = if by_attributes >= 2 { without } else { with_attributes };
        let needed: Vec<String> = inner.iter().filter(|v| outer.contains(*v) && !bound.contains(*v)).cloned().collect();
        let mut prefix = Vec::new();
        if !needed.is_empty() {
            // The context holds every variable the body shares with the rule, those the body binds too: projected on
            // the tested ones alone (`ctx(j)`), it crossed every row of the body (`child(al, a, k)`, every argument of
            // every call) with every j of the rule, 20.6M rows for 4,133 counts on 50 files.
            let shared: Vec<String> = ordered.iter().filter(|v| outer.contains(*v)).cloned().collect();
            let span_subject = body.iter().any(|l| matches!(self.lit(l), L::Atom { rel, args, .. } if matches!(rel.as_str(), "match_all" | "match") && matches!(args.get(1).map(|a| self.tv(a)), Some(T::Var(v)) if needed.contains(&v))));
            self.span_context = span_subject;
            // A context takes the literals beside: the body's combinations are written beside them, as decided.
            let siblings = self.siblings.clone();
            let ctx = self.context(&shared);
            self.siblings = siblings;
            self.span_context = false;
            prefix.push(ctx?);
        }
        let args: Vec<Tm> = cols.iter().map(|c| self.var_tm(c)).collect();
        // The empty value inside the body is the constant, as in a rule's own body.
        let scan = self.write_alternatives(decided, &name, &args, &prefix, true, |me, k| me.conjunction_put(body, outer, k))?;
        // Shared only by the clauses of the same heads: aggregate demand narrows a helper by its readers' contexts
        // (`rr_demand_agg_…`), so one shared with a reader the program does not reach (`body_len`'s count beside
        // `catch_all_body`'s in b110) was computed for that reader's rows too. A relation's clauses are reached, and
        // kept (`rr::unreached_dropped`), together.
        if self.replay.is_none() {
            let stem = format!("agg {}", self.heads.iter().cloned().collect::<Vec<_>>().join(","));
            self.prog.declare_cols(&name, cols.iter().map(|c| (c.clone(), scan.type_of(c))));
            self.once.push((name.clone(), stem, decided.1));
        }
        // The helper keeps every column (`count` counts distinct rows), but only the rule's variables group it.
        let args: Vec<Tm> = cols.iter().map(|c| if outer.contains(c) || own(c) { self.var_tm(c) } else { Tm::Wild }).collect();
        self.emit_agg(var, &op, over.as_deref(), &name, args)
    }

    /// Term `t` of the clause, a builder term, its texts interned there (`Tm`).
    fn term_tm(&mut self, t: &At) -> Result<Tm, Error> {
        // `f(args)`, the engine's function `f`.
        let call = |me: &mut Self, f: &str, args: Vec<Tm>| Tm::CallAtom(me.prog.atom(f), args);
        // `a` joined to `b`, and so on, as `concat` of two.
        let concat = |me: &mut Self, args: Vec<Tm>| {
            let mut args = args.into_iter();
            let first = args.next().expect("two or more");
            args.fold(first, |acc, a| call(me, "concat", vec![acc, a]))
        };
        Ok(match self.tv(t) {
            T::Var(v) if v == "top" && !self.top_is_var => Tm::Top,
            T::Var(v) => self.var_tm(&v),
            T::Wild => Tm::Wild,
            T::Num(n) => Tm::Int(n),
            T::Str(s) => self.str_tm(&s),
            T::Call { name, functor: true, args } => {
                let mut terms = args.iter().map(|a| self.term_tm(a)).collect::<Result<Vec<_>, _>>()?;
                // The data-layer programs' SQL builtins (decision 0107): the engine's functions of SQLite's meaning.
                if let Some((f, swap)) = crate::code_rule_dsl::logic::strings::functions::catalogue(&name, terms.len()) {
                    if swap {
                        terms.swap(0, 1);
                    }
                    return Ok(call(self, f, terms));
                }
                // `@printf` of a constant format: its pieces concatenated (`printf_pieces`), each one a function every
                // executor has.
                if name == "printf"
                    && let Some(T::Str(format)) = args.first().map(|a| self.tv(a))
                    && let Some(t) = self.printf_pieces(&format, &terms[1..])
                {
                    return Ok(t);
                }
                // `@concat(a, b, c)` is `@concat(@concat(a, b), c)`, as Soufflé's `cat` is.
                if name == "concat" && terms.len() > 2 {
                    return Ok(concat(self, terms));
                }
                // t17's catalogue: `@sub(a, b, c)` is `a − b − c`, `@sub(@sub(a, b), c)`; `@join_nonempty(s, a, b, c)` is
                // `@join_nonempty(s, @join_nonempty(s, a, b), c)`, which drops empty parts as each join does.
                if name == "sub" && terms.len() > 2 {
                    let mut terms = terms.into_iter();
                    let first = terms.next().expect("three or more");
                    return Ok(terms.fold(first, |acc, t| call(self, "sub", vec![acc, t])));
                }
                if name == "join_nonempty" && terms.len() > 3 {
                    let mut terms = terms.into_iter();
                    let sep = terms.next().expect("four or more");
                    let first = terms.next().expect("four or more");
                    return Ok(terms.fold(first, |acc, t| call(self, "join_nonempty", vec![sep.clone(), acc, t])));
                }
                // Arithmetic takes two arguments (`@sub` more, above): a call of another count is refused, not read.
                if matches!(name.as_str(), "add" | "sub" | "mul" | "div" | "max" | "min") && terms.len() != 2 {
                    return Err(Error::Syntax(format!("@{name} takes two arguments, not {}", terms.len())));
                }
                // `.rerail`'s `@substr` is `(s, start, length)`, its start counted from 0: SQL's `substr(s, y)` is not it.
                if name == "substr" && terms.len() != 3 {
                    return Err(Error::Syntax(format!("@substr takes three arguments (a text, a start counted from 0, a length), not {}", terms.len())));
                }
                call(self, if name == "dot" { "cat" } else { &name }, terms)
            }
            T::Call { name, functor: false, args } => {
                // Soufflé's functions: `cat` joins strings (the engine's `cat` joins with a dot, so it is `concat`).
                // `to_string` of a float writes the float (`float_str`); `max` and `min` of two are SQL's.
                let f = match (name.as_str(), args.len()) {
                    ("cat", n) if n >= 2 => "concat",
                    ("to_string", 1) if self.is_float(&args[0]) => "float_str",
                    ("strlen" | "to_string" | "to_number" | "to_float", 1) => name.as_str(),
                    ("substr", 3) => "substr",
                    ("max" | "min", 2) => name.as_str(),
                    _ => return not_yet(format!("the built-in function {name}/{}", args.len())),
                };
                let f = f.to_owned();
                let terms = args.iter().map(|a| self.term_tm(a)).collect::<Result<Vec<_>, _>>()?;
                // `cat(a, b, c)` is `cat(cat(a, b), c)`.
                if f == "concat" {
                    return Ok(concat(self, terms));
                }
                call(self, &f, terms)
            }
            T::Bin { op, l, r } => {
                // Float arithmetic is on floats' keys (`strings::functions::float_key`), by functions of them.
                let float = self.is_float(&l) || self.is_float(&r);
                let f = match op {
                    "+" if float => "float_add",
                    "-" if float => "float_sub",
                    "*" if float => "float_mul",
                    "/" if float => "float_div",
                    "+" => "add",
                    "-" => "sub",
                    "*" => "mul",
                    "/" => "div",
                    "%" if !float => "mod",
                    other => return not_yet(format!("arithmetic ({other})")),
                };
                let terms = vec![self.term_tm(&l)?, self.term_tm(&r)?];
                call(self, f, terms)
            }
            // `-t` is `0 - t`.
            T::Neg(x) => {
                let f = if self.is_float(&x) { "float_sub" } else { "sub" };
                let terms = vec![Tm::Int(0), self.term_tm(&x)?];
                call(self, f, terms)
            }
            T::Agg { op, .. } => return not_yet(format!("the aggregate {op} as a term")),
            T::Tick(t) => return not_yet(format!("the template `{t}`")),
            // A decimal number is its float's key, which orders as the floats do.
            T::Float(f) => Tm::Int(float_key(f.parse::<f64>().map_err(|_| Error::Syntax(format!("bad decimal number {f}")))?)),
            T::Json(_) | T::Named(..) => return Err(Error::Syntax("a JSON term or an `ast` capture outside `ast(…)`".to_owned())),
        })
    }




    /// `split_dot(q, m, x)`: q is m.x split at its last dot, so x has no dot: `q = @cat(m, x), !contains(".", x)`
    /// (a bound q splits at every dot, `@cat` run backwards, which takes variables: a constant is bound to one
    /// first). Negated, every column named: q is not m.x, or x has a dot.
    fn split_dot(&mut self, args: &[At], neg: bool, pick: usize) -> Result<usize, Error> {
        if args.len() != 3 {
            return not_yet(format!("split_dot/{}", args.len()));
        }
        if neg && args.iter().any(|a| matches!(self.tv(a), T::Wild)) {
            return not_yet("`!split_dot` with a column unnamed");
        }
        let (mut bound, mut terms) = (Vec::new(), Vec::new());
        // The constants' parts, bound in the (one) positive alternative.
        for a in args {
            let t = self.term_tm(a)?;
            terms.push(match t {
                Tm::VarAtom(_) => t,
                _ if neg => t,
                Tm::Wild => {
                    let v = self.fresh("part");
                    self.var_tm(&v)
                }
                constant => {
                    let v = self.fresh("part");
                    let v = self.var_tm(&v);
                    bound.push((v.clone(), constant));
                    v
                }
            });
        }
        let [q, m, x] = <[Tm; 3]>::try_from(terms).expect("three columns");
        let (contains, dot) = (self.prog.atom("contains"), self.str_tm("."));
        let dotted = Tm::CallAtom(contains, vec![x.clone(), dot]);
        let cat = Tm::CallAtom(self.prog.atom("cat"), vec![m, x]);
        if neg {
            self.alt(0, pick, |me| me.emit_cmp(q, "!=", cat))?;
            self.alt(1, pick, |me| me.emit_cmp(dotted, "=", Tm::Int(1)))?;
            return Ok(2);
        }
        self.alt(0, pick, |me| {
            for (v, constant) in bound {
                me.emit_cmp(v, "=", constant)?;
            }
            me.emit_cmp(q, "=", cat)?;
            me.emit_cmp(dotted, "=", Tm::Int(0))
        })?;
        Ok(1)
    }

}



/// A float as an integer key that orders as the floats do (decision 0008: the engine's values are integers).
pub(super) fn float_key(f: f64) -> i64 {
    crate::code_rule_dsl::logic::strings::functions::float_key(f)
}

/// The empty value `unset(x)` binds (`core.rerail`): the id -1, which no node has, so no tree relation holds of it.
/// Each `unset(x)` is taken out and `x` replaced by it in the rule; `!unset(x)` is `x != -1`. Its text is "":
/// `text(x, t)` of it is `t = ""` (O77). (A `@place` with no valid line is `unset` too: `PLACE`.)
pub const UNSET: i64 = -1;

/// `re` with each named group made non-capturing (`(?P<x>…)`, `(?<x>…)` → `(?:…)`): what a test that binds nothing
/// reads. Escapes and character classes are passed over.
fn ungrouped(re: &str) -> String {
    let mut out: Vec<u8> = Vec::with_capacity(re.len());
    let (mut i, b) = (0, re.as_bytes());
    let mut class = false;
    while i < b.len() {
        let c = b[i];
        if c == b'\\' && i + 1 < b.len() {
            out.extend_from_slice(&b[i..i + 2]);
            i += 2;
            continue;
        }
        if class {
            class = c != b']';
        } else if c == b'[' {
            class = true;
        } else if c == b'(' {
            let open = if re[i..].starts_with("(?P<") { 4 } else if re[i..].starts_with("(?<") && !re[i..].starts_with("(?<=") && !re[i..].starts_with("(?<!") { 3 } else { 0 };
            if open > 0 && let Some(end) = re[i + open..].find('>') {
                out.extend_from_slice(b"(?:");
                i += open + end + 1;
                continue;
            }
        }
        out.push(c);
        i += 1;
    }
    String::from_utf8(out).expect("only ASCII bytes are replaced")
}

/// A regex's named groups, in order (`(?<x>…)` and `(?P<x>…)`).
pub(super) fn groups(re: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = re;
    while let Some(i) = rest.find("(?<").map(|i| (i, 3)).into_iter().chain(rest.find("(?P<").map(|i| (i, 4))).min() {
        let after = &rest[i.0 + i.1..];
        let Some(end) = after.find('>') else { break };
        let name = &after[..end];
        if !name.is_empty() && !name.starts_with(['=', '!']) && !out.iter().any(|g| g == name) {
            out.push(name.to_owned());
        }
        rest = &after[end..];
    }
    out
}

/// The kind set of one kind, `"call"`: `rr_kind_call`.
fn kind_set_name(kind: &str) -> String {
    format!("rr_kind_{}", kind.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect::<String>())
}

/// The variables of literals, the relations passed to built-ins (`nearest(n, a, scope)`'s `scope`) left out.
/// The relations of decision 0055's guests: a rule's request for a guest cannot wait on them.
/// The relations a guest or value read asks through (`demand`): `embed`'s, `@parse`'s and `@splice`'s (the corpus's
/// guests answer them, `corpus::guests`).
pub const DEMANDS: [&str; 3] = ["rr_embed_req", "rr_parse_req", "rr_splice_req"];

/// The placeholder for a demand's location (`value_demand`).
const LOCATED: &str = "rr_located";

const GUEST_RELATIONS: [&str; 11] = ["parsed", "sub_tape", "rr_program", "doc_grammar", "tape_of", "host_node", "guest_of", "guest_place", "parse_of", "unparse_of", "splice_of"];

/// The tape operations (decision 0058 §4): function, arity, the relation it reads, and that relation's columns.
pub(super) const TAPE_OPS: [(&str, usize, &str, &[(&str, &str)]); 3] = [
    ("parse", 2, "parse_of", &[("x", "sym"), ("g", "sym"), ("t", "sym")]),
    ("unparse", 1, "unparse_of", &[("t", "sym"), ("x", "sym")]),
    ("splice", 3, "splice_of", &[("t", "sym"), ("n", "node"), ("t2", "sym"), ("t3", "sym")]),
];

/// The relations of the file system a rule may read (t21 E1), each with the request its reads make: a directory's
/// entries, `dir_entry(dir, name, is_dir)`, a file's lines, `file_line(path, i, text)` (from 1), and a file's content
/// digest, `file_digest(path, c)` (a cache key's, decision 0103: a library's tape is kept by it).
/// A per-node source attribute answered on request (decision 0174): its relation, keyed by its first column; its
/// request relation; what answers a request; and the input holding the rows still made eagerly (`value`: the literals
/// of documents W reads no values of; `token`: the anonymous children, whose text is their kind).
#[derive(Clone, Copy)]
pub struct OnRequest {
    pub rel: &'static str,
    pub req: &'static str,
    pub answer: Answer,
    pub eager: Option<&'static str>,
}

/// Whether `rel` is one the rewrite adds (`on_request::SourcesOnRequest`): a request, an attribute's eager half or named
/// children, or a widened copy. `core.rerail`'s names hold them (it is read with the rewrite), and a program with a round
/// undone (`undo_round`) has none of that round's: a check that a program declares every core name passes over them.
pub fn made_on_request(rel: &str) -> bool {
    rel.starts_with("rr_wide_")
        || ON_REQUEST.iter().flat_map(|round| round.iter()).any(|a| {
            let named = match a.answer {
                Answer::Children { named } => Some(named),
                Answer::Function(_) => None,
            };
            a.req == rel || a.eager == Some(rel) || named == Some(rel)
        })
}

/// Whether rules of `head` are the on-request rewrite's own (decision 0174): an attribute's answer, its requests, a
/// widened copy, a request's readers' asks (decision 0291, `{req}_by_{reader}_{col}`, which `undo_on_request` removes). They are no reader of anything a program adds: a library's cone (`rr::with_cone`) is taken without
/// them, or it reached, from a relation a program adds to, the widened copies of its readers, their requests, the
/// attribute's answer and then every reader of the attribute (five of the Python pack's programs took 1,300 of the
/// library's rules each).
pub fn on_request_rule(head: &str) -> bool {
    head.starts_with("rr_wide_")
        || ON_REQUEST.iter().flat_map(|round| round.iter()).any(|a| a.rel == head || a.req == head || head.strip_prefix(a.req).is_some_and(|rest| rest.starts_with("_by_")))
}

/// What answers an attribute's request for a node.
#[derive(Clone, Copy)]
pub enum Answer {
    /// `a(n, x) :- req(n), x = @f(n)`.
    Function(&'static str),
    /// `token(p, i, s, a, b) :- req(p), named(p, i, c, a, b), node_text(c, s)`: the named children by node, their
    /// text `node_text`'s, itself answered on request in the next round.
    Children { named: &'static str },
}

/// The attributes, by round: an answer may read an attribute of a later round (`token` reads `node_text`).
pub const ON_REQUEST: [&[OnRequest]; 2] = [
    &[OnRequest { rel: "token", req: "rr_token_req", answer: Answer::Children { named: "rr_token_named" }, eager: Some("rr_token_anon") }],
    &[
        OnRequest { rel: "node_text", req: "rr_node_text_req", answer: Answer::Function("rr_node_text_any"), eager: None },
        OnRequest { rel: "value", req: "rr_value_req", answer: Answer::Function("rr_node_value"), eager: Some("rr_value_lit") },
        // A string literal's content: a derived value, computed where a rule asks for it (decision 0353 step 3).
        OnRequest { rel: "str", req: "rr_str_req", answer: Answer::Function("rr_node_str"), eager: None },
    ],
];

/// The rules `undone_on_request` reads and drops (decision 0281's path, step 7a-2).
pub trait RuleSet {
    /// Drops each rule whose head `gone` names.
    fn drop_heads(&mut self, gone: &dyn Fn(&str) -> bool);
    /// Whether a rule's body atom (not an aggregate's) reads `rel`.
    fn reads(&self, rel: &str) -> bool;
}

/// Version `v` as it was before its node attributes were answered on request (`on_request::SourcesOnRequest`;
/// `plan::corpus`'s `Versioned::undo_on_request`, at once): each attribute it answered on request an input again,
/// without its requests, answers, eager rows' rule and widened copies. For programs merged into one and lowered once
/// (`convert::overlay`): the requests are made over the merged program's readers.
pub fn undone_on_request(v: &std::sync::Arc<crate::code_rule_dsl::logic::program_image::Version>) -> Result<std::sync::Arc<crate::code_rule_dsl::logic::program_image::Version>, String> {
    undone_with(v, |head, rules| undo_on_request_in(head, rules))
}

/// Version `v` with `undo` (`undo_on_request_in`, `undo_round`) made of its fields and rules: the rules it drops by
/// head gone, its fields as it leaves them.
pub fn undone_with(
    v: &std::sync::Arc<crate::code_rule_dsl::logic::program_image::Version>,
    undo: impl FnOnce(&mut dyn crate::code_rule_dsl::logic::program_image::fields::FieldsMut, &mut dyn RuleSet),
) -> Result<std::sync::Arc<crate::code_rule_dsl::logic::program_image::Version>, String> {
    use crate::code_rule_dsl::logic::program_image::fields::FieldsMut as _;
    let mut dropped = BTreeSet::new();
    let mut b = crate::code_rule_dsl::logic::program_image::Builder::on(v);
    undo(&mut b.fields(), &mut KeptRules { v, dropped: &mut dropped });
    // A grammar-scoped copy of an attribute (`hide`'s `rr_in_annotation_0_value`) holds the attribute's rules as they
    // answered it on request, reading its request and eager rows (`rr_value_req`, `rr_value_lit`). Undone after the
    // hiding (the deferral's rounds made eager), those are gone: the copy reads the attribute, an input again.
    let attribute = |rel: &str| {
        ON_REQUEST.iter().flat_map(|round| round.iter()).find(|a| {
            let named = match a.answer {
                Answer::Children { named } => Some(named),
                Answer::Function(_) => None,
            };
            a.req == rel || a.eager == Some(rel) || named == Some(rel)
        })
    };
    let mut copies: BTreeMap<String, &'static str> = BTreeMap::new();
    for r in v.rules() {
        let head = v.rel_name(r.head().rel());
        if dropped.contains(head) {
            continue;
        }
        if let Some(a) = r.reads().find_map(|x| attribute(v.rel_name(x.rel())).filter(|_| !b.fields().declares(v.rel_name(x.rel())))) {
            copies.insert(head.to_owned(), a.rel);
        }
    }
    b.retain(|r| {
        let head = v.rel_name(r.head().rel());
        !dropped.contains(head) && !copies.contains_key(head)
    });
    for (copy, rel) in &copies {
        let n = v.rules().find(|r| v.rel_name(r.head().rel()) == copy.as_str()).map_or(0, |r| r.head().args().count());
        let vars: Vec<String> = (0..n).map(|i| format!("rr_c{i}")).collect();
        let ts: Vec<crate::code_rule_dsl::logic::program_image::T<'_>> = vars.iter().map(|x| crate::code_rule_dsl::logic::program_image::T::Var(x.as_str())).collect();
        b.rule().head(copy.as_str(), &ts).atom(*rel, &ts).finish()?;
    }
    Ok(b.finish()?.0)
}

/// A version's rules as `undone_on_request` reads and drops them: those of a head in `dropped` are gone.
pub struct KeptRules<'a> {
    pub v: &'a crate::code_rule_dsl::logic::program_image::Version,
    pub dropped: &'a mut BTreeSet<String>,
}

impl RuleSet for KeptRules<'_> {
    fn drop_heads(&mut self, gone: &dyn Fn(&str) -> bool) {
        for r in self.v.rules() {
            let head = self.v.rel_name(r.head().rel());
            if gone(head) {
                self.dropped.insert(head.to_owned());
            }
        }
    }
    fn reads(&self, rel: &str) -> bool {
        use crate::code_rule_dsl::logic::program_image::Lit;
        self.v
            .rules()
            .filter(|r| !self.dropped.contains(self.v.rel_name(r.head().rel())))
            .flat_map(|r| r.body())
            .any(|l| matches!(l.view(), Lit::Atom(a) if self.v.rel_name(a.rel()) == rel))
    }
}

/// `undone_on_request` of a program's fields `prog` and its rules `rules`.
pub fn undo_on_request_in(prog: &mut (impl crate::code_rule_dsl::logic::program_image::fields::FieldsMut + ?Sized), rules: &mut dyn RuleSet) {
    for round in ON_REQUEST.iter().rev() {
        undo_round(prog, rules, round);
    }
}

/// One round of `ON_REQUEST` undone (`undone_on_request`) of a program's fields `prog` and its rules `rules`: its
/// attributes inputs again, made for every node.
pub fn undo_round(prog: &mut (impl crate::code_rule_dsl::logic::program_image::fields::FieldsMut + ?Sized), rules: &mut dyn RuleSet, round: &[OnRequest]) {
    let answered: Vec<&OnRequest> = round.iter().filter(|a| prog.declares(a.req)).collect();
    if answered.is_empty() {
        return;
    }
    // A round's copies are named after its first attribute present (`Widen::new`): any of the round's.
    let wide: Vec<String> = round.iter().map(|a| format!("rr_wide_{}_", a.rel)).collect();
    // A request's narrowing relations (`<req>_by_<reader>_<col>`, decision 0291) go with it: made again with the
    // requests, over the readers then.
    let narrowing: Vec<String> = round.iter().map(|a| format!("{}_by_", a.req)).collect();
    let copy = |rel: &str| wide.iter().chain(&narrowing).any(|w| rel.starts_with(w.as_str()));
    let mut gone: BTreeSet<String> = BTreeSet::new();
    // A request's readers' asks (decision 0291, `{req}_by_{reader}_{col}`) go with it.
    let asks: Vec<String> = answered.iter().map(|a| format!("{}_by_", a.req)).collect();
    let demand = |rel: &str| asks.iter().any(|d| rel.starts_with(d.as_str()));
    for k in prog.declared_names().into_iter().filter(|k| demand(k)) {
        prog.undeclare(&k);
        gone.insert(k);
    }
    for a in answered {
        gone.insert(a.rel.to_owned());
        gone.insert(a.req.to_owned());
        if prog.declares(a.req) {
            prog.undeclare(a.req);
        }
        let named = match a.answer {
            Answer::Children { named } => Some(named),
            Answer::Function(_) => None,
        };
        for input in a.eager.into_iter().chain(named) {
            if prog.declares(input) {
                prog.undeclare(input);
            }
            if prog.input_names().iter().any(|i| i == input) {
                prog.retain_inputs(&|i: &str| i != input);
            }
        }
        prog.add_input(a.rel);
    }
    rules.drop_heads(&|head| gone.contains(head) || copy(head));
    for k in prog.declared_names().into_iter().filter(|k| copy(k)) {
        prog.undeclare(&k);
    }
    let asked = prog.asked();
    if asked.keys().any(|k| gone.contains(k) || copy(k)) {
        let kept: BTreeMap<String, Vec<BTreeSet<String>>> = asked.into_iter().filter(|(k, _)| !gone.contains(k) && !copy(k)).collect();
        prog.set_field(crate::code_rule_dsl::logic::program_facts::Field::Asked(&kept));
    }
    // A token's answer read `node_text`, declared for it where the program had none: unread now, it goes.
    if round.iter().any(|a| matches!(a.answer, Answer::Children { .. }) && gone.contains(a.rel))
        && !rules.reads("node_text")
    {
        prog.retain_inputs(&|i: &str| i != "node_text");
        if prog.declares("node_text") {
            prog.undeclare("node_text");
        }
    }
}

/// The linters a `.violation`'s `suppress TOOL "rule", …` line may name: each tool, the key of the JSON rule's
/// `suppress` that reads the same comments (`suppress::kinds`), and the key of the names it lists there. Ruff's and
/// flake8's `# noqa` are one kind, Ruff's.
pub const SUPPRESS_TOOLS: [(&str, &str, &str); 12] = [
    ("ruff", "noqa", "codes"),
    ("flake8", "noqa", "codes"),
    ("noqa", "noqa", "codes"),
    ("nosec", "nosec", "codes"),
    ("eslint", "eslint", "rules"),
    ("oxlint", "oxlint", "rules"),
    ("biome", "biome", "rules"),
    ("sqlfluff", "sqlfluff", "rules"),
    ("clippy", "clippy", "lints"),
    ("phpcs", "phpcs", "sniffs"),
    ("phpstan", "phpstan", "identifiers"),
    ("psalm", "psalm", "issues"),
];

/// The JSON rule's `suppress` a `suppress TOOL "rule", …` line stands for: the tool's kind of `SUPPRESS_TOOLS`,
/// listing `names`, as `suppress::parse` reads it (the reason it refuses them); `None` for a tool not there.
pub fn suppress_spec(tool: &str, names: &[&str]) -> Option<Result<crate::code_rule_dsl::suppress::Suppress, String>> {
    let (_, kind, list) = SUPPRESS_TOOLS.iter().find(|(name, _, _)| *name == tool)?;
    let spec = serde_json::json!({ *kind: { *list: names } });
    Some(crate::code_rule_dsl::suppress::parse(&spec, "suppress").map_err(|e| e.reason))
}

/// The file system's answers and their requests (t21 E1).
pub const FILE_SYSTEM: [(&str, &str); 5] = [
    ("dir_entry", "rr_dir_req"),
    ("file_line", "rr_file_req"),
    ("file_digest", "rr_digest_req"),
    ("file_interface", "rr_interface_req"),
    ("module_target", "rr_module_req"),
];

/// The engine's other answers and their requests: a module's lowering, a Git view's revisions, objects, payloads and
/// inventory, and the analysis history's scans. Each request is of several columns, made by rules (`git.rerail`, `analysis.rerail`).
pub const ENGINE_ANSWERS: [(&str, &str); 8] = [
    // A module's lowering (decision 0639 §3), asked by phase 0.
    ("p0_module_lowered", "p0_lower_req"),
    // A module's tail (decision 0639 §6a), asked by phase 0.
    ("p0_module_tailed", "p0_tail_req"),
    ("git_view_revision_of", "git_view_revision_request"),
    ("git_revision_of", "git_revision_request"),
    ("git_object_of", "git_object_request"),
    ("git_payload_of", "git_payload_request"),
    ("git_inventory_child_of", "git_inventory_child_request"),
    ("analysis_history_of", "analysis_history_lookup"),
];

/// Every answer of a file and its request: the file system's (`FILE_SYSTEM`), the engine's others (`ENGINE_ANSWERS`),
/// then each language's (`answerers`), one row an answer's relation. A request of several relations has a row for each.
pub static WORLD: World = World;

/// Whether `rel` is a request of `WORLD`'s (`load`'s, a lowering's `rr_file_req`, a language's), under a policy's prefix
/// too: asked in the cross part's fixpoint (decision 0065 §2a), as core declares `load` `cross_file`.
pub fn is_request(rel: &str) -> bool {
    WORLD.iter().any(|&(_, q)| rel == q || rel.strip_suffix(q).is_some_and(|p| p.ends_with('_')))
}

/// `WORLD`'s rows. Made once the languages are installed, and not before: a process whose languages install after
/// its first program is lowered (a test runner with no load hook, where the first store opened installs them) kept
/// the file system's alone, and answered no language's request.
pub struct World;

impl World {
    pub fn iter(&self) -> std::slice::Iter<'static, (&'static str, &'static str)> {
        static ENGINE: std::sync::OnceLock<Vec<(&'static str, &'static str)>> = std::sync::OnceLock::new();
        static ALL: std::sync::OnceLock<Vec<(&'static str, &'static str)>> = std::sync::OnceLock::new();
        let engine = || FILE_SYSTEM.into_iter().chain(ENGINE_ANSWERS);
        if !crate::code_rule_dsl::language::answerers_installed() {
            return ENGINE.get_or_init(|| engine().collect()).iter();
        }
        ALL.get_or_init(|| {
            let languages = crate::code_rule_dsl::language::answerers().iter().flat_map(|a| a.produces().iter().map(|r| (*r, a.request())));
            engine().chain(languages).collect()
        })
        .iter()
    }
}

/// The request an answer's relation asks by its first column: the file system's, and a language's of one column. A
/// request of several columns is made by rules (`c_pp_tu_req(tu, spec)`).
fn world_demand(rel: &str) -> Option<&'static str> {
    // The file system's requests ask by the first column; the engine's other answers' are made by rules.
    WORLD.iter().find(|(r, _)| *r == rel).map(|(_, d)| *d).filter(|d| match crate::code_rule_dsl::language::answerer(d) {
        Some(a) => a.key_width() == 1,
        None => FILE_SYSTEM.iter().any(|(_, f)| f == d),
    })
}



/// Whether context literal `l` tests the requested keys `asked` alone: an atom over them (negated, or of plain
/// arguments), or a positive disjunction of such tests (Q247).
fn membership<R: super::clause::Reads + ?Sized>(r: &R, l: &LitAt, asked: &BTreeSet<String>) -> bool {
    match r.lit(l) {
        L::Atom { args, neg, .. } => r.vars_of(l).is_subset(asked) && (neg || args.iter().all(|a| matches!(r.tv(a), T::Var(_) | T::Str(_) | T::Num(_) | T::Float(_)))),
        L::Group { alts, neg: false } => !alts.is_empty() && alts.iter().all(|alt| !alt.is_empty() && alt.iter().all(|l| membership(r, l, asked))),
        _ => false,
    }
}

/// Whether `lits` bind the variables of `shared` they bind (`bound`) in two or more parts that no literal ties: a
/// binding atom or an equality ties its variables, a group all of its alternatives' variables. A comparison other than
/// `=` ties nothing, since it only filters the combinations it is given.
fn cross_product<R: super::clause::Reads + ?Sized>(r: &R, lits: &[LitAt], shared: &[String], bound: &BTreeSet<String>) -> bool {
    let mut part: BTreeMap<String, usize> = BTreeMap::new();
    let mut parts: Vec<BTreeSet<String>> = Vec::new();
    for l in lits {
        let vars: BTreeSet<String> = match r.lit(l) {
            L::Atom { .. } if r.binds_columns(l) => r.vars_of(l),
            L::Group { .. } | L::Cmp { op: "=", .. } => r.shared_vars(std::slice::from_ref(l)),
            _ => continue,
        };
        // Join every part these variables are in, and the variables themselves, into one.
        let mut joined: BTreeSet<String> = vars.clone();
        let mut found: BTreeSet<usize> = vars.iter().filter_map(|v| part.get(v).copied()).collect();
        for k in &found {
            joined.extend(std::mem::take(&mut parts[*k]));
        }
        let k = found.pop_first().unwrap_or(parts.len());
        if k == parts.len() {
            parts.push(BTreeSet::new());
        }
        for v in &joined {
            part.insert(v.clone(), k);
        }
        parts[k] = joined;
    }
    let tied: BTreeSet<usize> = shared.iter().filter(|v| bound.contains(*v)).filter_map(|v| part.get(v).copied()).collect();
    tied.len() > 1
}

/// How many alternatives a conjunction multiplies into before a disjunction in it is outlined (`conjunction_put`).
const OUTLINE_PAST: usize = 16;




/// `@place(path, line)` (`core.rerail`) outside a `.violation`'s head: a place with no node, as a `loc` value:
/// `-2 - (path << 32 | line)`, `path` the path's symbol (its atom) and `0 <= line < 2^32`, so no node id
/// (`d << 32 | index`, never negative), no span and not `unset` (-1). `@place_path(x)` and `@place_line(x)` take it
/// apart; `plan`'s SQL computes all three, and the native set engine leaves rules that call them to SQL. A place with
/// no valid line is `unset`, which has no finding.
pub(super) const PLACE: &str = "place";
pub(super) const PLACE_PATH: &str = "place_path";
pub(super) const PLACE_LINE: &str = "place_line";

/// `prog` reading the base relation `rel` (`child`, `node`): declared as the engine declares it, and an input unless a
/// rule derives it (`derived`). `prog` may be a header alone.
pub fn base_relation_derived(prog: &mut (impl crate::code_rule_dsl::logic::program_image::fields::FieldsMut + ?Sized), rel: &str, derived: bool) {
    let cols: &[(&str, &str)] = match rel {
        "child" => &[("p", "node"), ("c", "node"), ("i", "int")],
        "node" => &[("d", "int"), ("n", "node"), ("kind", "sym"), ("start", "int"), ("end", "int")],
        other => unreachable!("no base relation {other}"),
    };
    if !prog.declares(rel) {
        prog.declare_absent(rel, cols);
        let mut column_types = prog.column_types();
        let entry = column_types.entry(rel.to_owned()).or_default();
        for (i, (_, t)) in cols.iter().enumerate() {
            if kept_as_declared(t) {
                entry.entry(i).or_insert_with(|| (*t).to_owned());
            }
        }
        prog.set_field(crate::code_rule_dsl::logic::program_facts::Field::ColumnTypes(&column_types));
    }
    if !derived {
        prog.add_input(rel);
    }
}
