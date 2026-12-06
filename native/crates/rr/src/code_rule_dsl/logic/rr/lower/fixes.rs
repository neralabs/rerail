//! A `.violation`'s fixes, run (decision 0720). Each `fix [safe] F "title"` line names F, whose rules
//! `F(cols…) :- body => edits` say how a finding of V is fixed. Each edit of each rule becomes an output relation of
//! its own, `rr_fixedit_<digest>`, joined with V's rows: per finding the rule fixes, the finding's columns, the edit's
//! target and the values of its text's placeholders, after constant columns that say which fix, rule and edit it is,
//! the edit's text as written and what the edit does (`HEAD`). The host (`rr_host::fixes`) reads the rows back, fills
//! each edit's text from the file and composes a finding's fix as one replacement.
//!
//! Core.rerail's four edits are run: `replace(target, `text`)`, `delete(target)`, `insert_before(target, `text`)` and
//! `insert_after(target, `text`)`, the text's placeholders `$x` each a variable of the rule. A library's `.edit`
//! relation is expanded into these before lowering (`edits`). A target that is a span (its column is written `span`
//! or `loc`, or it is a regex group of a `match` over a node) has its line, column and text in the row too, and a
//! span placeholder its text: the host finds a span by them, as it cannot number one the run made. Anything else is
//! not run, and the rule then fixes nothing: a list placeholder (`$$$X`), and a placeholder or target that no
//! positive atom of the rule types. A fix whose rule does not lower is left out with it; the violation's own rules are
//! lowered as before.

use super::*;
use rerail_rr_syntax::syntax::{Head, Lit, Term as STerm};

/// A fix clause as read: its heads, its body, its edits (`=> edits`) and its line.
pub type ReadClause = (Vec<Head>, Vec<Lit>, Vec<STerm>, usize);

/// The start of a fix edit's relation's name.
pub const PREFIX: &str = "rr_fixedit_";

/// The constant columns before a fix edit's values: the policy, the violation, the fix (its `fix` line's index among
/// the violation's), the rule (the index of F's rule), the edit (its index in the rule) and how many edits the rule
/// has, the edit's text as written, the names of the violation's columns and of the text's placeholders, each
/// comma-joined, and the edit's kind (`Kind::name`). Then come the violation's columns, the target, the target's
/// line, column and text where it is a span (-1, -1 and "" where it is a node), and the placeholders' values.
pub const HEAD: [&str; 10] = ["policy", "violation", "fix", "rule", "edit", "edits", "template", "columns", "placeholders", "kind"];

/// The columns after the target that say where a span target is: its line, its column and its text.
pub const TARGET_AT: usize = 3;

/// Whether `rel` is a fix edit's relation, as written or as a pack's programs prefix their own (`p<i>_`).
pub fn is_fix_edit(rel: &str) -> bool {
    rel.starts_with(PREFIX) || rel.split_once('_').is_some_and(|(p, rest)| p.starts_with('p') && rest.starts_with(PREFIX))
}

/// What an edit does to its target: core.rerail's built-in edits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Replace,
    Delete,
    InsertBefore,
    InsertAfter,
}

impl Kind {
    /// Every kind, by its name in core.rerail.
    pub const ALL: [(Kind, &'static str); 4] = [(Kind::Replace, "replace"), (Kind::Delete, "delete"), (Kind::InsertBefore, "insert_before"), (Kind::InsertAfter, "insert_after")];

    /// Its name in core.rerail.
    pub fn name(self) -> &'static str {
        Kind::ALL.iter().find(|(kind, _)| *kind == self).map_or("", |(_, name)| name)
    }

    /// The kind core.rerail names `name`.
    pub fn named(name: &str) -> Option<Kind> {
        Kind::ALL.iter().find(|(_, n)| *n == name).map(|(kind, _)| *kind)
    }
}

/// A piece of an edit's text: text as written, or a placeholder's value.
#[derive(Clone, Debug, PartialEq)]
pub enum Part {
    Text(String),
    Hole(String),
}

/// An edit's text as pieces: `$name` is a placeholder (letters, digits and `_`), any other `$` is text. `None` for a
/// list placeholder, `$$$X`, which is not run.
pub fn template_parts(template: &str) -> Option<Vec<Part>> {
    let mut parts = Vec::new();
    let mut text = String::new();
    let mut rest = template;
    while let Some(at) = rest.find('$') {
        text.push_str(&rest[..at]);
        let after = &rest[at + 1..];
        if after.starts_with('$') {
            return None;
        }
        let name: String = after.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
        if name.is_empty() {
            text.push('$');
        } else {
            parts.push(Part::Text(std::mem::take(&mut text)));
            parts.push(Part::Hole(name.clone()));
        }
        rest = &after[name.len()..];
    }
    text.push_str(rest);
    parts.push(Part::Text(text));
    Some(parts.into_iter().filter(|part| *part != Part::Text(String::new())).collect())
}

/// The column types of the relations in scope as written (`span`, `loc`, `node`, …), by relation.
pub(super) type Written<'a> = BTreeMap<&'a str, &'a [String]>;

/// Which edit of which fix a relation holds.
#[derive(Clone, Copy)]
struct EditAt {
    fix: usize,
    rule: usize,
    edit: usize,
    edits: usize,
}

/// A built-in edit as written: its kind, its target variable, its text as written and its pieces.
struct BuiltIn {
    kind: Kind,
    target: String,
    template: String,
    parts: Vec<Part>,
}

/// What every edit of one violation's fixes is lowered with: the policy, the violation and the written types.
struct Fixing<'a> {
    policy: &'a str,
    violation: &'a Violation,
    written: &'a Written<'a>,
}

/// The columns a target or the placeholders add to an edit's relation: their declarations, the head's arguments and
/// the literals that bind them.
#[derive(Default)]
struct Columns {
    decl: Vec<(String, String)>,
    args: Vec<STerm>,
    lits: Vec<Lit>,
}

/// A fix edit's relation, by its policy, violation, fix, rule and edit: another for each.
fn edit_relation(policy: &str, violation: &str, at: EditAt) -> String {
    use sha2::Digest as _;
    let mut h = sha2::Sha256::new();
    h.update(format!("{policy}\0{violation}\0{}\0{}\0{}", at.fix, at.rule, at.edit).as_bytes());
    let d: [u8; 32] = h.finalize().into();
    format!("{PREFIX}{}", d[..8].iter().map(|b| format!("{b:02x}")).collect::<String>())
}

/// A built-in edit's target variable, kind and text as written (`delete`'s is ""); `None` for any other edit.
fn built_in(term: &STerm) -> Option<BuiltIn> {
    let STerm::Call { name, functor: false, args } = term else { return None };
    let kind = Kind::named(name)?;
    let (target, template) = match (kind, args.as_slice()) {
        (Kind::Delete, [STerm::Var(target)]) => (target.clone(), String::new()),
        (Kind::Replace | Kind::InsertBefore | Kind::InsertAfter, [STerm::Var(target), text]) => (target.clone(), edit_text(text)?),
        _ => return None,
    };
    let parts = template_parts(&template)?;
    Some(BuiltIn { kind, target, template, parts })
}

/// An edit's text as written: a backtick text, a quoted one with no `$`, or a variable's value.
fn edit_text(text: &STerm) -> Option<String> {
    match text {
        STerm::Tick(text) => Some(text.clone()),
        STerm::Str(text) if !text.contains('$') => Some(text.clone()),
        STerm::Var(v) => Some(format!("${v}")),
        _ => None,
    }
}

/// The `.policy` id the module's settings state.
fn policy_id(settings: &[(String, String)]) -> Option<String> {
    settings.iter().find(|(key, _)| key == "policy").and_then(|(_, text)| text.split('"').nth(1)).map(str::to_owned)
}

/// The `fix V [safe] F "title"` settings, as (V, F) in order (`Lowerer::finding_settings`).
fn fix_lines(settings: &[(String, String)]) -> Vec<(String, String)> {
    let words = |text: &str| text.split_whitespace().take_while(|word| !word.starts_with('"')).map(str::to_owned).collect::<Vec<_>>();
    settings.iter().filter(|(key, _)| key == "fix").filter_map(|(_, text)| {
        let words = words(text);
        Some((words.first()?.clone(), words.last()?.clone()))
    }).collect()
}

/// Whether `v` is a named group of the regex of `match(re, s)`, `rel(args)`.
fn is_capture(rel: &str, args: &[STerm], v: &str) -> bool {
    rel == "match" && matches!(args, [STerm::Str(re), _] if groups(re).iter().any(|g| g == v))
}

/// A positive atom over `rel` binding `x` to `v`: `rel(x, v)`.
fn atom(rel: &str, x: &str, v: &str) -> Lit {
    Lit::Atom { rel: rel.to_owned(), args: vec![STerm::Var(x.to_owned()), STerm::Var(v.to_owned())], neg: false }
}

impl Lowerer {
    /// Each edit of each rule of each fix the module's `.violation`s offer, as its relation (the module doc). `fixes`
    /// are the module's rules that end in edits, as read; `written` the column types of the relations in scope, to
    /// which the violations' own are added.
    pub(super) fn fix_outputs(&mut self, fixes: &[ReadClause], written: &Written) {
        let settings = self.prog.settings();
        let Some(policy) = policy_id(&settings) else { return };
        let lines = fix_lines(&settings);
        let violations = self.violations.clone();
        let types: Vec<(&str, Vec<String>)> = violations.iter().map(|v| (v.name.as_str(), v.columns.iter().map(|(_, t)| t.clone()).collect())).collect();
        let mut written = written.clone();
        written.extend(types.iter().map(|(name, types)| (*name, types.as_slice())));
        for violation in &violations {
            let cx = Fixing { policy: &policy, violation, written: &written };
            let offered = lines.iter().filter(|(v, _)| *v == violation.name).map(|(_, f)| f);
            for (fix, f) in offered.enumerate() {
                let rules = fixes.iter().filter(|(heads, ..)| matches!(heads.as_slice(), [head] if head.rel == *f));
                for (rule, (heads, body, edits, _)) in rules.enumerate() {
                    self.fix_rule(&cx, (fix, rule), &heads[0], body, edits);
                }
            }
        }
        self.state_decl_fields();
    }

    /// One rule's edits, each as its relation; none of them where one is not run or does not lower (the module doc),
    /// so a rule's edits are offered whole or not at all.
    fn fix_rule(&mut self, cx: &Fixing, (fix, rule): (usize, usize), head: &Head, body: &[Lit], edits: &[STerm]) {
        if head.args.len() != cx.violation.arity {
            return;
        }
        let saved = self.clone();
        for (edit, term) in edits.iter().enumerate() {
            let at = EditAt { fix, rule, edit, edits: edits.len() };
            if built_in(term).and_then(|built| self.edit_rule(cx, at, head, body, &built)).is_none() {
                *self = saved;
                return;
            }
        }
    }

    /// `edit_relation(…)(constants…, V's columns…, target, where…, placeholders…) :- V(F's head…), F's body, …`,
    /// declared and an output; `None` where a column is not typed by the rule or the rule does not lower.
    fn edit_rule(&mut self, cx: &Fixing, at: EditAt, head: &Head, body: &[Lit], edit: &BuiltIn) -> Option<()> {
        let violation = cx.violation;
        // V's columns are F's head: each `_` a variable of its own.
        let columns: Vec<STerm> = head.args.iter().enumerate().map(|(k, a)| if *a == STerm::Wild { STerm::Var(format!("rr_fix_{k}")) } else { a.clone() }).collect();
        let mut lits = vec![Lit::Atom { rel: violation.name.clone(), args: columns.clone(), neg: false }];
        lits.extend(body.iter().cloned());
        let mut holes: Vec<String> = Vec::new();
        for part in &edit.parts {
            if let Part::Hole(name) = part && !holes.contains(name) {
                holes.push(name.clone());
            }
        }
        let target = self.target_columns(&edit.target, &lits, cx.written)?;
        let placed = self.hole_columns(&holes, &lits, cx.written)?;
        let name = edit_relation(cx.policy, &violation.name, at);
        let names = |names: &mut dyn Iterator<Item = &String>| names.map(String::as_str).collect::<Vec<_>>().join(",");
        let constants = [
            STerm::Str(cx.policy.to_owned()), STerm::Str(violation.name.clone()), STerm::Num(at.fix as i64), STerm::Num(at.rule as i64),
            STerm::Num(at.edit as i64), STerm::Num(at.edits as i64), STerm::Str(edit.template.clone()),
            STerm::Str(names(&mut violation.columns.iter().map(|(c, _)| c))), STerm::Str(names(&mut holes.iter())), STerm::Str(edit.kind.name().to_owned()),
        ];
        let types = ["symbol", "symbol", "number", "number", "number", "number", "symbol", "symbol", "symbol", "symbol"];
        let mut decl: Vec<(String, String)> = HEAD.iter().zip(types).map(|(c, t)| ((*c).to_owned(), t.to_owned())).collect();
        decl.extend(violation.columns.iter().map(|(c, t)| (format!("v_{c}"), t.clone())));
        let mut args: Vec<STerm> = constants.into_iter().chain(columns).collect();
        for part in [target, placed] {
            decl.extend(part.decl);
            args.extend(part.args);
            lits.extend(part.lits);
        }
        self.decl(name.clone(), decl, &[]).ok()?;
        self.state_decl_fields();
        let src = format_clause(&Head { modal: None, rel: name.clone(), args }, &lits);
        let file = super::super::from_tape::RrFile::read(src).ok()?;
        let st = file.statements().get(0)?;
        self.clause(&st).ok()?;
        self.prog.fields().add_output(&name);
        Some(())
    }

    /// The target's columns: the target, and its line, column and text where it is a span (constants where it is a
    /// node); `None` where no positive atom of `lits` binds it to a node or span.
    fn target_columns(&self, target: &str, lits: &[Lit], written: &Written) -> Option<Columns> {
        let (ty, span) = self.typed(target, lits, written).filter(|(ty, _)| ty == "node")?;
        let decl_ty = if span { "place".to_owned() } else { ty };
        let decl = vec![("target".to_owned(), decl_ty), ("target_line".to_owned(), "number".to_owned()), ("target_col".to_owned(), "number".to_owned()), ("target_text".to_owned(), "symbol".to_owned())];
        let (line, col, text) = ("rr_fix_line", "rr_fix_col", "rr_fix_text");
        let (at, lits) = if span {
            ([line, col, text].map(|v| STerm::Var(v.to_owned())), vec![atom("line", target, line), atom("col", target, col), atom("text", target, text)])
        } else {
            ([STerm::Num(-1), STerm::Num(-1), STerm::Str(String::new())], Vec::new())
        };
        let args = std::iter::once(STerm::Var(target.to_owned())).chain(at).collect();
        Some(Columns { decl, args, lits })
    }

    /// The placeholders' columns: each one's value, a span's its text; `None` where one is not typed by `lits`.
    fn hole_columns(&self, holes: &[String], lits: &[Lit], written: &Written) -> Option<Columns> {
        let mut columns = Columns::default();
        for (k, hole) in holes.iter().enumerate() {
            let (ty, span) = self.typed(hole, lits, written)?;
            if span {
                let text = format!("rr_fix_hole_{k}");
                columns.lits.push(atom("text", hole, &text));
                columns.decl.push((format!("p_{hole}"), "symbol".to_owned()));
                columns.args.push(STerm::Var(text));
            } else {
                columns.decl.push((format!("p_{hole}"), ty));
                columns.args.push(STerm::Var(hole.clone()));
            }
        }
        Some(columns)
    }

    /// The type of variable `v` as the declared column of a positive atom of `lits` binding it holds it (in
    /// alternatives, as the first does), or the value of the term an equality binds it to, and whether it is a span:
    /// its column is written `span` or `loc` in `written`, or it is a regex group of a `match` over a node. `None`
    /// where nothing types it.
    fn typed(&self, v: &str, lits: &[Lit], written: &Written) -> Option<(String, bool)> {
        self.typed_at(v, lits, written, 0)
    }

    /// `typed`, `depth` variables deep: a group of a match over another's group, a variable equal to another.
    fn typed_at(&self, v: &str, lits: &[Lit], written: &Written, depth: usize) -> Option<(String, bool)> {
        lits.iter().find_map(|l| match l {
            Lit::Atom { rel, args, neg: false } if is_capture(rel, args, v) => Some(self.capture_type(v, &args[1], lits, written, depth)),
            Lit::Atom { rel, args, neg: false } => {
                let cols = self.prog.columns_of(rel.as_str())?;
                let c = args.iter().position(|a| matches!(a, STerm::Var(x) if x == v)).filter(|&c| c < cols.len())?;
                let span = written.get(rel.as_str()).and_then(|types| types.get(c)).is_some_and(|ty| matches!(ty.as_str(), "span" | "loc" | "line" | "match" | "token" | "place"));
                Some((cols[c].1.clone(), span))
            }
            Lit::Cmp { l: STerm::Var(x), op: "=", r: term } | Lit::Cmp { l: term, op: "=", r: STerm::Var(x) } if x == v => self.term_type(v, term, lits, written, depth),
            Lit::Group { alts, neg: false } => alts.first().and_then(|alt| self.typed_at(v, alt, written, depth)),
            _ => None,
        })
    }

    /// The type of regex group `v` of a `match` over `subject`: a span where the subject is a node or span (the
    /// group is a span the run makes), else a symbol.
    fn capture_type(&self, v: &str, subject: &STerm, lits: &[Lit], written: &Written, depth: usize) -> (String, bool) {
        let over_node = |s: &String| s != v && depth < 4 && self.typed_at(s, lits, written, depth + 1).is_some_and(|(ty, _)| ty == "node");
        match subject {
            STerm::Var(s) if over_node(s) => ("node".to_owned(), true),
            _ => ("sym".to_owned(), false),
        }
    }

    /// The type of the value of `term`, which variable `v` equals: a text's or a number's, a function's result (`cat`,
    /// and the engine's text functions by their signatures), arithmetic's, a count's or a sum's, a join's, or another
    /// variable's; `None` for any other.
    fn term_type(&self, v: &str, term: &STerm, lits: &[Lit], written: &Written, depth: usize) -> Option<(String, bool)> {
        use crate::code_rule_dsl::logic::strings::functions::{Kind as Value, signature};
        let ty = match term {
            STerm::Var(w) if w != v && depth < 4 => return self.typed_at(w, lits, written, depth + 1),
            STerm::Str(_) | STerm::Tick(_) => "sym",
            STerm::Num(_) | STerm::Bin { .. } => "int",
            STerm::Call { name, .. } if name == "cat" => "sym",
            STerm::Call { name, .. } => match signature(name.trim_start_matches('@'))?.2 {
                Value::Text => "sym",
                Value::Number => "int",
            },
            STerm::Agg { op, .. } if matches!(op.as_str(), "count" | "sum") => "int",
            STerm::Agg { op, .. } if op == "join" => "sym",
            _ => return None,
        };
        Some((ty.to_owned(), false))
    }
}

/// Formats a generated fix edit clause as `.rerail` text so the tape-based `Lowerer::clause` lowers it.
fn format_clause(head: &Head, body: &[Lit]) -> String {
    let args = head.args.iter().map(format_term).collect::<Vec<_>>().join(", ");
    let lits = body.iter().map(format_lit).collect::<Vec<_>>().join(", ");
    format!("{}({args}) :- {lits}.", head.rel)
}

fn format_lit(lit: &Lit) -> String {
    match lit {
        Lit::Atom { rel, args, neg } => {
            let bang = if *neg { "!" } else { "" };
            let args = args.iter().map(format_term).collect::<Vec<_>>().join(", ");
            format!("{bang}{rel}({args})")
        }
        Lit::Cmp { l, op, r } => format!("{} {op} {}", format_term(l), format_term(r)),
        Lit::Pattern { subject, pattern, selector, neg } => {
            let bang = if *neg { "!" } else { "" };
            let at = selector.as_ref().map(|s| format!(" at {}", quote(s))).unwrap_or_default();
            format!("{bang}{} ~ `{pattern}`{at}", format_term(subject))
        }
        Lit::Group { alts, neg } => {
            let bang = if *neg { "!" } else { "" };
            let alts = alts.iter().map(|alt| alt.iter().map(format_lit).collect::<Vec<_>>().join(", ")).collect::<Vec<_>>().join(" ; ");
            format!("{bang}({alts})")
        }
    }
}

fn format_term(term: &STerm) -> String {
    match term {
        STerm::Var(v) => v.clone(),
        STerm::Wild => "_".to_owned(),
        STerm::Num(n) => n.to_string(),
        STerm::Float(f) => f.clone(),
        STerm::Str(s) => quote(s),
        STerm::Tick(s) => format!("`{s}`"),
        STerm::Call { name, functor, args } => {
            let at = if *functor { "@" } else { "" };
            let args = args.iter().map(format_term).collect::<Vec<_>>().join(", ");
            format!("{at}{name}({args})")
        }
        STerm::Bin { op, l, r } => format!("({} {op} {})", format_term(l), format_term(r)),
        STerm::Agg { op, over, by, sep, body } => {
            let mut s = op.clone();
            if let Some(t) = over {
                s.push(' ');
                s.push_str(&format_term(t));
            }
            if !by.is_empty() {
                s.push_str(" by ");
                s.push_str(&by.iter().map(format_term).collect::<Vec<_>>().join(", "));
            }
            if let Some(sep) = sep {
                s.push_str(" sep ");
                s.push_str(&quote(sep));
            }
            let body = body.iter().map(format_lit).collect::<Vec<_>>().join(", ");
            format!("{s} : {{ {body} }}")
        }
        STerm::Json(j) => j.clone(),
        STerm::Named(n, t) => format!("{n}: {}", format_term(t)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
use rerail_rr_syntax::syntax::{Head, Lit, Term as STerm};

/// A fix clause as read: its heads, its body, its edits (`=> edits`) and its line.
pub type ReadClause = (Vec<Head>, Vec<Lit>, Vec<STerm>, usize);

    #[test]
    fn a_template_is_text_and_placeholders() {
        let parts = template_parts("!($a $o $r)").unwrap();
        let text = |t: &str| Part::Text(t.to_owned());
        let hole = |h: &str| Part::Hole(h.to_owned());
        assert_eq!(parts, [text("!("), hole("a"), text(" "), hole("o"), text(" "), hole("r"), text(")")]);
        assert_eq!(template_parts("{$b}").unwrap(), [text("{"), hole("b"), text("}")]);
        assert_eq!(template_parts("`${x}` costs $"), Some(vec![text("`${x}` costs $")]));
        assert_eq!(template_parts("f($$$ARGS)"), None);
    }

    #[test]
    fn a_fix_edit_relation_is_known_in_a_pack_too() {
        let name = edit_relation("p", "V", EditAt { fix: 0, rule: 0, edit: 0, edits: 1 });
        assert!(is_fix_edit(&name) && is_fix_edit(&format!("p3_{name}")) && !is_fix_edit("rr_diagnostic_00"));
    }

    #[test]
    fn each_built_in_edit_is_read_with_its_target_and_text() {
        let var = |v: &str| STerm::Var(v.to_owned());
        let call = |name: &str, args: Vec<STerm>| STerm::Call { name: name.to_owned(), functor: false, args };
        let read = |term: STerm| built_in(&term).map(|edit| (edit.kind, edit.target, edit.template));
        assert_eq!(read(call("delete", vec![var("n")])), Some((Kind::Delete, "n".to_owned(), String::new())));
        assert_eq!(read(call("insert_after", vec![var("n"), STerm::Tick("x = $v".to_owned())])), Some((Kind::InsertAfter, "n".to_owned(), "x = $v".to_owned())));
        assert_eq!(read(call("insert_before", vec![var("n"), var("t")])), Some((Kind::InsertBefore, "n".to_owned(), "$t".to_owned())));
        assert_eq!(read(call("delete", vec![var("n"), var("t")])), None);
        assert_eq!(read(call("unbrace", vec![var("b")])), None);
        assert!(Kind::ALL.iter().all(|(kind, name)| Kind::named(name) == Some(*kind) && kind.name() == *name));
    }
}
