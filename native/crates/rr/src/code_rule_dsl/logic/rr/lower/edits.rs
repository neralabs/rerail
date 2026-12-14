//! A library's `.edit` relations, expanded into the built-in edits they are made of (core.rerail, "edits"; decision
//! 0720 §3). A rule `E(params) :- body => edits` of a relation declared `.edit E(…)` says how an edit `E(args)` is
//! made: a fix's rule ending in `E(args)` becomes one rule for each rule of E, the edit's arguments in place of E's
//! head, E's body added to the fix rule's and E's edits in place of `E(args)`, each expanded again (to `DEPTH`
//! relations deep). E's own variables are renamed apart (`rr_e<k>_<name>`, k counting the rules written into the one
//! rule expanded, so its names do not depend on the rules expanded before it): in its terms, its texts' placeholders
//! and the named groups of its `match` regexes, each group renamed once. A text argument (`add_top(d, `import $m`)`)
//! stands for its parameter in E's edits; a rule of E that reads it in its body, writes a pattern or an `ast`
//! capture, or whose head does not take the arguments, gives no rule. A fix's rule that would come out in more than
//! `WAYS` rules (a relation whose rules call it twice, say) gives none, and is not offered, as a rule whose edits do
//! not lower is not. The fix's rules then hold only built-in edits, which lowering runs (`fixes`).

use super::fixes::{Kind, Part, template_parts};
use super::groups;
use rerail_rr_syntax::syntax::{Item, Lit, Statement, Term};
use std::collections::{BTreeMap, BTreeSet};

/// How many `.edit` relations deep one edit's expansion may go.
const DEPTH: usize = 8;

/// How many rules one fix's rule may come out in: every choice of one rule of each `.edit` relation it reaches is
/// one, so a relation that calls itself twice doubles the count at each level.
const WAYS: usize = 64;

/// One rule of a `.edit` relation: its head's arguments, its body and its edits.
type EditRule = (Vec<Term>, Vec<Lit>, Vec<Term>);

/// The rules of each `.edit` relation, by its name, in the order written.
pub type EditRules = BTreeMap<String, Vec<EditRule>>;

/// The `.edit` rules declared in tape-backed `statements`, parsed only for `.edit` declarations and `=> edits` clauses.
pub fn rules_of_statements(statements: impl IntoIterator<Item = super::super::from_tape::Stmt>) -> EditRules {
    let mut parsed = Vec::new();
    for st in statements {
        let is_edit = matches!(st.what(), Some(super::super::from_tape::S::Edit(_)))
            || (matches!(st.what(), Some(super::super::from_tape::S::Clause)) && st.has_edits());
        if is_edit && let Ok(stmts) = rerail_rr_syntax::syntax::Parser::new(st.text()).and_then(|mut p| p.statements()) {
            parsed.extend(stmts);
        }
    }
    rules(&parsed)
}

/// Parses and expands tape-backed fix clauses (`=> edits`) against `rules`, returning `(heads, body, edits, line)`.
pub fn expand_fix_clauses(fixes: &[(super::super::from_tape::Stmt, usize)], rules: &EditRules) -> Vec<super::fixes::ReadClause> {
    let mut stmts = Vec::new();
    for (st, line) in fixes {
        if let Ok(parsed) = rerail_rr_syntax::syntax::Parser::new(st.text()).and_then(|mut p| p.statements()) {
            for (item, _) in parsed {
                stmts.push((item, *line));
            }
        }
    }
    expand(stmts, rules)
        .into_iter()
        .filter_map(|(item, line)| match item {
            Item::Clause { heads, body, edits } if !edits.is_empty() => Some((heads, body, edits, line)),
            _ => None,
        })
        .collect()
}

/// One way a rule's edits come out: the literals their expansion adds to its body, and its built-in edits.
type Way = (Vec<Lit>, Vec<Term>);

/// The rules of the `.edit` relations `statements` declare (none of core.rerail's built-in edits).
pub fn rules<'s>(statements: impl IntoIterator<Item = &'s Statement>) -> EditRules {
    let mut names = BTreeSet::new();
    let mut found: Vec<(&str, EditRule)> = Vec::new();
    for (item, _) in statements {
        match item {
            Item::Edit { name } if Kind::named(name).is_none() => {
                names.insert(name.as_str());
            }
            Item::Clause { heads, body, edits } if heads.len() == 1 && !edits.is_empty() => found.push((&heads[0].rel, (heads[0].args.clone(), body.clone(), edits.clone()))),
            _ => {}
        }
    }
    let mut rules = EditRules::new();
    for (name, rule) in found.into_iter().filter(|(name, _)| names.contains(name)) {
        rules.entry(name.to_owned()).or_default().push(rule);
    }
    rules
}

/// `statements`, each rule whose edits name a relation of `rules` replaced by its expansions (the module doc), in
/// place and in order.
pub fn expand(statements: Vec<Statement>, rules: &EditRules) -> Vec<Statement> {
    if rules.is_empty() {
        return statements;
    }
    let mut expander = Expander { rules, fresh: 0 };
    let mut out = Vec::with_capacity(statements.len());
    for (item, line) in statements {
        match item {
            Item::Clause { heads, body, edits } if edits.iter().any(|edit| expander.expands(edit)) => {
                expander.fresh = 0;
                for (more, edits) in expander.ways(&edits, 0).unwrap_or_default() {
                    out.push((Item::Clause { heads: heads.clone(), body: [body.clone(), more].concat(), edits }, line));
                }
            }
            item => out.push((item, line)),
        }
    }
    out
}

/// Expands edits by `rules`, numbering each rule it writes in within the rule being expanded (`fresh`).
struct Expander<'r> {
    rules: &'r EditRules,
    fresh: usize,
}

impl Expander<'_> {
    /// Whether `edit` names a relation of the rules.
    fn expands(&self, edit: &Term) -> bool {
        matches!(edit, Term::Call { name, functor: false, .. } if self.rules.contains_key(name))
    }

    /// The ways `edits` come out, `depth` relations deep: every choice of one way for each edit; `None` past `WAYS`.
    fn ways(&mut self, edits: &[Term], depth: usize) -> Option<Vec<Way>> {
        let mut ways: Vec<Way> = vec![(Vec::new(), Vec::new())];
        for edit in edits {
            let each = self.edit_ways(edit, depth)?;
            if ways.len() * each.len() > WAYS {
                return None;
            }
            let mut next = Vec::with_capacity(ways.len() * each.len());
            for (lits, done) in &ways {
                for (more, built) in &each {
                    next.push(([lits.as_slice(), more].concat(), [done.as_slice(), built].concat()));
                }
            }
            ways = next;
        }
        Some(ways)
    }

    /// The ways one edit comes out: a built-in edit (or any edit no rule names) as it is, a `.edit` relation's by
    /// each of its rules; none past `DEPTH`, and `None` past `WAYS`.
    fn edit_ways(&mut self, edit: &Term, depth: usize) -> Option<Vec<Way>> {
        let rules = self.rules;
        let (Term::Call { name, functor: false, args }, true) = (edit, self.expands(edit)) else { return Some(vec![(Vec::new(), vec![edit.clone()])]) };
        if depth >= DEPTH {
            return Some(Vec::new());
        }
        let mut out = Vec::new();
        for rule in &rules[name] {
            let Some((lits, edits)) = self.inlined(rule, args) else { continue };
            let ways = self.ways(&edits, depth + 1)?;
            if out.len() + ways.len() > WAYS {
                return None;
            }
            out.extend(ways.into_iter().map(|(more, built)| ([lits.as_slice(), &more].concat(), built)));
        }
        Some(out)
    }

    /// Rule `rule` of a `.edit` relation, called with `args`: the literals it adds (its head bound to `args`, then its
    /// body) and its edits, its variables renamed apart; `None` where it cannot be written so (the module doc).
    fn inlined(&mut self, (head, body, edits): &EditRule, args: &[Term]) -> Option<Way> {
        if head.len() != args.len() {
            return None;
        }
        self.fresh += 1;
        let mut names = BTreeSet::new();
        for term in head.iter().chain(edits) {
            term_vars(term, &mut names)?;
        }
        for lit in body {
            lit_vars(lit, &mut names)?;
        }
        let fresh = self.fresh;
        let mut s = Subst(names.into_iter().map(|v| (v.clone(), Term::Var(format!("rr_e{fresh}_{v}")))).collect());
        let mut lits = s.bind(head, args)?;
        for lit in body {
            lits.push(s.lit(lit)?);
        }
        let edits = edits.iter().map(|edit| s.term(edit, false)).collect::<Option<Vec<_>>>()?;
        Some((lits, edits))
    }
}

/// The variables `term` names, its texts' placeholders among them, into `out`; `None` for a term not renamed (an
/// `ast` capture, a JSON object, a list placeholder).
fn term_vars(term: &Term, out: &mut BTreeSet<String>) -> Option<()> {
    match term {
        Term::Var(v) => {
            out.insert(v.clone());
        }
        Term::Tick(text) => out.extend(template_parts(text)?.into_iter().filter_map(|part| if let Part::Hole(name) = part { Some(name) } else { None })),
        Term::Call { args, .. } => args.iter().try_for_each(|arg| term_vars(arg, out))?,
        Term::Bin { l, r, .. } => [l, r].into_iter().try_for_each(|t| term_vars(t, out))?,
        Term::Agg { over, by, body, .. } => {
            over.iter().map(Box::as_ref).chain(by).try_for_each(|t| term_vars(t, out))?;
            body.iter().try_for_each(|lit| lit_vars(lit, out))?;
        }
        Term::Json(_) | Term::Named(..) => return None,
        Term::Wild | Term::Num(_) | Term::Float(_) | Term::Str(_) => {}
    }
    Some(())
}

/// The variables `lit` names, the named groups of a `match` or `match_all` regex among them, into `out`; `None` for a
/// pattern.
fn lit_vars(lit: &Lit, out: &mut BTreeSet<String>) -> Option<()> {
    match lit {
        Lit::Atom { rel, args, .. } => {
            if let (true, Some(Term::Str(re))) = (is_regex(rel), args.first()) {
                out.extend(groups(re));
            }
            args.iter().try_for_each(|arg| term_vars(arg, out))
        }
        Lit::Cmp { l, r, .. } => [l, r].into_iter().try_for_each(|t| term_vars(t, out)),
        Lit::Group { alts, .. } => alts.iter().flatten().try_for_each(|lit| lit_vars(lit, out)),
        Lit::Pattern { .. } => None,
    }
}

/// Whether `rel`'s first argument is a regex whose named groups bind variables.
fn is_regex(rel: &str) -> bool {
    matches!(rel, "match" | "match_all")
}

/// What each variable of a `.edit` relation's rule becomes: a fresh variable, or the argument its head takes there.
struct Subst(BTreeMap<String, Term>);

impl Subst {
    /// The head `head` bound to `args`: each variable to its argument (a fresh one for `_`), and an equality for a
    /// constant or a variable met before; `None` where a constant cannot be the argument.
    fn bind(&mut self, head: &[Term], args: &[Term]) -> Option<Vec<Lit>> {
        let mut seen = BTreeSet::new();
        let mut lits = Vec::new();
        for (param, arg) in head.iter().zip(args) {
            match param {
                Term::Wild => {}
                Term::Var(v) if seen.insert(v.clone()) => {
                    if *arg != Term::Wild {
                        self.0.insert(v.clone(), arg.clone());
                    }
                }
                Term::Var(v) => lits.push(equal(self.0.get(v)?, arg)?),
                _ => lits.extend(constant(param, arg)?),
            }
        }
        Some(lits)
    }

    /// `term` renamed; `None` where a text argument would be read in a body (`in_body`) or the term is not renamed.
    fn term(&self, term: &Term, in_body: bool) -> Option<Term> {
        Some(match term {
            Term::Var(v) => self.var(v, in_body)?,
            Term::Tick(text) => Term::Tick(self.text(text)?),
            Term::Call { name, functor, args } => Term::Call { name: name.clone(), functor: *functor, args: self.terms(args, in_body)? },
            Term::Bin { op, l, r } => Term::Bin { op, l: Box::new(self.term(l, in_body)?), r: Box::new(self.term(r, in_body)?) },
            Term::Agg { op, over, by, sep, body } => Term::Agg {
                op: op.clone(),
                over: over.as_deref().map(|t| self.term(t, in_body).map(Box::new)).map_or(Some(None), |over| over.map(Some))?,
                by: self.terms(by, in_body)?,
                sep: sep.clone(),
                body: self.lits(body)?,
            },
            Term::Json(_) | Term::Named(..) => return None,
            Term::Wild | Term::Num(_) | Term::Float(_) | Term::Str(_) => term.clone(),
        })
    }

    /// Variable `v` renamed, or its argument; `None` for a text argument read in a body (`in_body`).
    fn var(&self, v: &str, in_body: bool) -> Option<Term> {
        match self.0.get(v) {
            Some(Term::Tick(_)) if in_body => None,
            Some(t) => Some(t.clone()),
            None => Some(Term::Var(v.to_owned())),
        }
    }

    fn terms(&self, terms: &[Term], in_body: bool) -> Option<Vec<Term>> {
        terms.iter().map(|t| self.term(t, in_body)).collect()
    }

    fn lits(&self, lits: &[Lit]) -> Option<Vec<Lit>> {
        lits.iter().map(|lit| self.lit(lit)).collect()
    }

    /// An edit's text with each placeholder renamed, or written in where its parameter took a text, a symbol or a
    /// number.
    fn text(&self, text: &str) -> Option<String> {
        let mut out = String::new();
        for part in template_parts(text)? {
            match part {
                Part::Text(t) => out.push_str(&t),
                Part::Hole(name) => match self.0.get(&name) {
                    Some(Term::Var(v)) => out.push_str(&format!("${v}")),
                    Some(Term::Tick(t) | Term::Str(t)) => out.push_str(t),
                    Some(Term::Num(n)) => out.push_str(&n.to_string()),
                    None => out.push_str(&format!("${name}")),
                    Some(_) => return None,
                },
            }
        }
        Some(out)
    }

    /// `lit` renamed, a regex's named groups with its variables.
    fn lit(&self, lit: &Lit) -> Option<Lit> {
        Some(match lit {
            Lit::Atom { rel, args, neg } => {
                let mut args = self.terms(args, true)?;
                if let (true, Some(Term::Str(re))) = (is_regex(rel), args.first_mut()) {
                    *re = self.regex(re)?;
                }
                Lit::Atom { rel: rel.clone(), args, neg: *neg }
            }
            Lit::Cmp { l, op, r } => Lit::Cmp { l: self.term(l, true)?, op, r: self.term(r, true)? },
            Lit::Group { alts, neg } => Lit::Group { alts: alts.iter().map(|alt| self.lits(alt)).collect::<Option<_>>()?, neg: *neg },
            Lit::Pattern { .. } => return None,
        })
    }

    /// Regex `re` with each named group renamed as its variable, in one pass over `re`, so a group's new name is
    /// never renamed again; `None` where a group's variable took a value. Groups are found as `groups` finds them.
    fn regex(&self, re: &str) -> Option<String> {
        let mut out = String::with_capacity(re.len());
        let mut rest = re;
        while let Some((at, open)) = ["(?<", "(?P<"].iter().filter_map(|open| rest.find(open).map(|at| (at, open.len()))).min() {
            out.push_str(&rest[..at + open]);
            rest = &rest[at + open..];
            let Some(end) = rest.find('>') else { break };
            let name = &rest[..end];
            match self.0.get(name) {
                _ if name.is_empty() || name.starts_with(['=', '!']) => out.push_str(name),
                Some(Term::Var(v)) => out.push_str(v),
                _ => return None,
            }
            rest = &rest[end..];
        }
        out.push_str(rest);
        Some(out)
    }
}

/// A constant `param` of a head given `arg`: nothing to add where they are the same or `arg` is `_`, an equality where
/// `arg` is a variable; `None` where `param` is no constant or `arg` another value.
fn constant(param: &Term, arg: &Term) -> Option<Option<Lit>> {
    match (param, arg) {
        (Term::Str(_) | Term::Num(_), Term::Wild) => Some(None),
        (Term::Str(_) | Term::Num(_), Term::Var(_)) => equal(arg, param).map(Some),
        (Term::Str(_) | Term::Num(_), _) if arg == param => Some(None),
        _ => None,
    }
}

/// `a = b`, of two terms a body may read (no text).
fn equal(a: &Term, b: &Term) -> Option<Lit> {
    let readable = |t: &Term| !matches!(t, Term::Tick(_) | Term::Wild);
    (readable(a) && readable(b)).then(|| Lit::Cmp { l: a.clone(), op: "=", r: b.clone() })
}
