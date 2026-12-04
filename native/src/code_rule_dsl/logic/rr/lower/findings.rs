//! Lossless public findings, lowered through the same relational planner as the rule. The existing
//! five-column `violation` output is an index, not the full diagnostic. Each `.violation` (and each error
//! directive) has its own relation of typed columns (decision 0249 §6, `diagnostic_name`): a row describes itself
//! (policy, clause, code, path, line, at, message, the at's column, its tag and each parameter's name beside its
//! value), so tabs, newlines, numeric parameters, tags and distinct witnesses are kept as values, and no reader parses
//! a text.
use super::*;

/// The relations' name's start: `rr_diagnostic_<digest>`, one relation for each finding and form (a node's or a
/// place's).
pub const PREFIX: &str = "rr_diagnostic_";

/// The columns before a finding's parameters: its policy, clause, code, path, line, place (`at`), message, the `at`'s
/// 0-based byte column in its line (`col`, as the `violation` index gives it; 0 for a place or a tool call), and
/// whether it has a tag (`tagged`, then `tag`).
pub const HEAD: [&str; 9] = ["policy", "clause", "code", "path", "line", "at", "message", "col", "tagged"];

/// The start of a hole column's name (`hole0`, …): a message placeholder's value, last in a finding's relation. The
/// writer composes `message` from them and the template and writes the row without them (decision 0225 §3).
pub const HOLE: &str = "hole";

/// The start of the name of a hole that holds a node's text (`hole_text0`, …: `{n}` of a node, span or loc column, and
/// `{n.name}`), which the writer shows as a capture (`lines::message_capture`); it starts as every hole's does.
pub const TEXT_HOLE: &str = "hole_text";

/// The index of `message` in a finding's row (`HEAD`).
pub const MESSAGE_COLUMN: usize = 6;

/// The index of `path` in a finding's row (`HEAD`).
pub const PATH_COLUMN: usize = 3;

/// Whether `rel` is a finding's relation.
pub fn is_diagnostic(rel: &str) -> bool {
    rel.starts_with(PREFIX)
}

/// A finding's relation, by its policy, clause and form: the same in every program of a run, and another for each
/// policy, so a pack's programs share them as they share `violation` (`corpus::own_names`).
fn diagnostic_name(policy: &str, clause: &str, place: bool) -> String {
    use sha2::Digest as _;
    let mut h = sha2::Sha256::new();
    h.update(policy.as_bytes());
    h.update([0]);
    h.update(clause.as_bytes());
    h.update([0, u8::from(place)]);
    let d: [u8; 32] = h.finalize().into();
    format!("{PREFIX}{}", d[..8].iter().map(|b| format!("{b:02x}")).collect::<String>())
}

/// The setting that keeps a finding's message template beside the program (`.message B101 "…"`): what `rr::print`
/// prints and the writer reads where the program's own texts do not hold the `.violation` (decision 0225 §3).
pub const MESSAGE: &str = "message";

/// A message template's texts and placeholders: the texts between the placeholders (one more than the placeholders),
/// and each placeholder's key (`a`, `a.line`, `rel(a)`). `{{` and `}}` are a brace of the text (O111), as the converter
/// writes a literal one (`convert::policy`), and a lone `}` is text.
pub fn message_parts(template: &str) -> Result<(Vec<String>, Vec<String>), String> {
    let (mut texts, mut keys) = (Vec::new(), Vec::new());
    let mut rest = template;
    let mut text = String::new();
    while let Some(start) = rest.find(['{', '}']) {
        text.push_str(&rest[..start]);
        let brace = &rest[start..start + 1];
        if rest[start + 1..].starts_with(brace) {
            text.push_str(brace);
            rest = &rest[start + 2..];
            continue;
        }
        if brace == "}" {
            text.push('}');
            rest = &rest[start + 1..];
            continue;
        }
        texts.push(std::mem::take(&mut text));
        let Some(end) = rest[start + 1..].find('}').map(|end| end + start + 1) else {
            return Err("unclosed placeholder".to_owned());
        };
        keys.push(rest[start + 1..end].to_owned());
        rest = &rest[end + 1..];
    }
    text.push_str(rest);
    texts.push(text);
    Ok((texts, keys))
}

/// A template's placeholders alone, as a template (`{a}{a.line}`): what lowering reads of it, so what a program's key
/// holds of it (`rr::message_masked`).
pub fn message_skeleton(template: &str) -> String {
    match message_parts(template) {
        Ok((_, keys)) => keys.iter().map(|k| format!("{{{k}}}")).collect(),
        Err(_) => template.to_owned(),
    }
}

/// A message from its template and its placeholders' values as the message shows them (`diagnostic_rule`; the writer
/// cuts each, `corpus::shown_value`).
pub fn message_of(template: &str, values: &[String]) -> String {
    let Ok((texts, _)) = message_parts(template) else { return values.concat() };
    let mut out = String::new();
    for (i, text) in texts.iter().enumerate() {
        out.push_str(text);
        if let Some(v) = values.get(i) {
            out.push_str(v);
        }
    }
    out
}

fn v(name: &str) -> Term { Term::Var(name.to_owned().into()) }
fn s(text: &str) -> Term { Term::Str(text.to_owned().into()) }
fn call(name: &str, args: Vec<Term>) -> Term { Term::Call(name.to_owned().into(), args.into()) }
fn atom(rel: &str, args: Vec<Term>) -> Literal {
    Literal::Atom(Atom { rel: rel.to_owned().into(), args: args.into(), neg: false, gated: false })
}
fn concat(terms: Vec<Term>) -> Term {
    terms.into_iter().reduce(|a, b| call("concat", vec![a, b])).unwrap_or_else(|| s(""))
}
fn number(value: Term) -> Term { call("to_string", vec![value]) }
/// A finding column's type as its relation's column holds it: a text, a node, or the column's own.
fn column_type(ty: &str) -> &str {
    match ty {
        "symbol" | "sym" => "sym",
        "node" | "span" | "loc" => "node",
        "number" | "int" => "int",
        other => other,
    }
}

impl Lowerer {
    /// Error directives use the same public diagnostic transport as ordinary violations.
    pub(super) fn error_diagnostic(&mut self, policy: &str, clause: &str, code: &str, body: Vec<Literal>) -> Result<(), Error> {
        let finding = Violation {
            name: clause.to_owned(), arity: 1, code: FindingCode::Constant(code.to_owned()), node: false,
            places: true, columns: vec![("at".to_owned(), "span".to_owned())], message: String::new(), tag: None,
        };
        self.diagnostic_rule(policy, &finding, &[Term::Int(0)], (Term::Int(0), Term::Int(0)), body, true)
    }

    pub(super) fn diagnostics(&mut self, policy: &str, finding: &Violation) -> Result<(), Error> {
        let cols: Vec<Term> = (0..finding.arity).map(|i| v(&format!("rr_v{i}"))).collect();
        let mut body = vec![atom(&finding.name, cols.clone())];
        if finding.node {
            body.push(atom("node", vec![v("rr_d"), cols[0].clone(), Term::Wild, Term::Wild, Term::Wild]));
        } else {
            body.push(atom("docof", vec![cols[0].clone(), v("rr_d")]));
        }
        body.push(atom("doc", vec![v("rr_d"), v("rr_p"), Term::Wild]));
        body.push(atom("line", vec![cols[0].clone(), v("rr_l")]));
        body.push(atom("col", vec![cols[0].clone(), v("rr_c")]));
        self.diagnostic_rule(policy, finding, &cols, (cols[0].clone(), v("rr_c")), body, false)?;
        if finding.places {
            let mut args = vec![v("rr_p"), v("rr_l")];
            args.extend(cols.iter().skip(1).cloned());
            let body = vec![atom(&place_relation(&finding.name), args)];
            self.diagnostic_rule(policy, finding, &cols, (Term::Int(0), Term::Int(0)), body, true)?;
        }
        Ok(())
    }

    /// The rule of `finding`'s relation (`HEAD`): its row of the `.violation`'s columns `cols`, at `at` in column `col`
    /// of its line (its own row's, so a reader pairs each message with its own column), `place` where `at` is a place's.
    fn diagnostic_rule(&mut self, policy: &str, finding: &Violation, cols: &[Term], (at, col): (Term, Term), mut body: Vec<Literal>, place: bool) -> Result<(), Error> {
        let row = DiagnosticRow { finding, cols, at: &at, place };
        let holes = self.message_holes(&row, &mut body)?;
        // The row: the head (`HEAD`), the tag when there is one, each parameter's name beside its value, then the
        // message's placeholders' values (`HOLE`), a text each. The rule leaves `message` empty: the writer makes it
        // from the template and the holes, and writes the row without them (`compose_message`, decision 0225 §3).
        let at_type = if place { "int" } else { column_type(&finding.columns[0].1) };
        let mut decl: Vec<(String, String)> = HEAD.iter().zip(["sym", "sym", "sym", "sym", "int", at_type, "sym", "int", "int"]).map(|(c, t)| ((*c).to_owned(), t.to_owned())).collect();
        let mut args = vec![s(policy), s(&finding.name), row.code(), v("rr_p"), v("rr_l"), at, s(""), col, Term::Int(i64::from(finding.tag.is_some()))];
        if let Some(i) = finding.tag {
            decl.push(("tag".to_owned(), column_type(&finding.columns[i].1).to_owned()));
            args.push(cols[i].clone());
        }
        for (i, (name, ty)) in finding.columns.iter().enumerate().skip(1) {
            decl.push((format!("name{i}"), "sym".to_owned()));
            decl.push((format!("value{i}"), column_type(ty).to_owned()));
            args.push(s(name));
            args.push(cols[i].clone());
        }
        for (j, (hole, node_text)) in holes.into_iter().enumerate() {
            decl.push((format!("{}{j}", if node_text { TEXT_HOLE } else { HOLE }), "sym".to_owned()));
            args.push(hole);
        }
        let rel = diagnostic_name(policy, &finding.name, place);
        self.prog.decls.insert(rel.clone().into(), decl.into_iter().map(|(c, t)| (c.into(), t.into())).collect::<Vec<_>>().into());
        if !self.prog.outputs.contains(&rel) {
            self.prog.outputs.push(rel.clone());
        }
        self.prog.rules.push(Rule { head: Atom { rel: rel.into(), args: args.into(), neg: false, gated: false }, body: body.into() });
        Ok(())
    }

    /// The values of the placeholders of `row`'s finding's message, in order, each read in `body` and marked where it is
    /// a node's text; its texts are not the program's (decision 0225 §3): the writer puts them in from the template
    /// (`message_of`), kept beside the program (`MESSAGE`) for `rr::print` and the writer, so a message's edit is no
    /// edit of the rules.
    fn message_holes(&mut self, row: &DiagnosticRow<'_>, body: &mut Vec<Literal>) -> Result<Vec<(Term, bool)>, Error> {
        let finding = row.finding;
        let (_, keys) = message_parts(&finding.message).map_err(|e| Error::Syntax(format!(".violation {} message: {e}", finding.name)))?;
        let holes = keys.iter().map(|key| self.message_hole(row, key, body)).collect::<Result<Vec<_>, _>>()?;
        let setting = (MESSAGE.to_owned(), format!("{} {}", finding.name, rerail_rr_syntax::syntax::quote(&finding.message)));
        if !finding.message.is_empty() && !self.prog.settings.contains(&setting) {
            self.prog.settings.push(setting);
        }
        Ok(holes)
    }

    /// The value of the message placeholder `key` of `row`'s finding, as a text, read in `body`: a column's, a node's
    /// text, its line or name, or a relation's value of it; and whether it is a node's text (a node column's, or a
    /// name's).
    fn message_hole(&mut self, row: &DiagnosticRow<'_>, key: &str, body: &mut Vec<Literal>) -> Result<(Term, bool), Error> {
        let value = self.fresh("message");
        if let Some((node, property)) = key.split_once('.') {
            return Ok((self.property_hole(row, (row.column(node)?, property), key, &value, body)?, property == "name"));
        }
        if let Some((relation, argument)) = key.strip_suffix(')').and_then(|key| key.split_once('(')) {
            let i = row.column(argument)?;
            if !self.prog.decls.contains_key(relation) {
                return Err(Error::Syntax(format!(".violation {} message: no relation {relation}", row.finding.name)));
            }
            body.push(atom(relation, vec![row.cols[i].clone(), v(&value)]));
            return Ok((v(&value), false));
        }
        let i = row.column(key)?;
        let node_text = matches!(row.finding.columns[i].1.as_str(), "node" | "span" | "loc") && !(i == 0 && row.place);
        Ok((row.column_hole(i, &value, body), node_text))
    }

    /// The value of the message placeholder `key`, property `property` of `row`'s column `i` (`{a.line}`, `{a.name}`),
    /// read in `body` into `value`.
    fn property_hole(&mut self, row: &DiagnosticRow<'_>, (i, property): (usize, &str), key: &str, value: &str, body: &mut Vec<Literal>) -> Result<Term, Error> {
        match property {
            "line" if i == 0 => Ok(number(v("rr_l"))),
            "line" => {
                body.push(atom("line", vec![row.cols[i].clone(), v(value)]));
                Ok(number(v(value)))
            }
            "name" if i == 0 && row.place => Err(Error::Syntax(format!(".violation {} message: a place has no name", row.finding.name))),
            "name" => {
                let child = self.fresh("message_name");
                body.push(atom("field", vec![row.cols[i].clone(), s("name"), v(&child)]));
                body.push(atom("text", vec![v(&child), v(value)]));
                Ok(v(value))
            }
            _ => Err(Error::Syntax(format!(".violation {} message: unsupported property {key}", row.finding.name))),
        }
    }
}

/// What a finding's row is made of (`diagnostic_rule`): its `.violation`, the terms of its columns, the term of its
/// `at`, and whether that is a place's (an integer, no node).
struct DiagnosticRow<'f> {
    finding: &'f Violation,
    cols: &'f [Term],
    at: &'f Term,
    place: bool,
}

impl DiagnosticRow<'_> {
    /// The index of the finding's column named `key`.
    fn column(&self, key: &str) -> Result<usize, Error> {
        self.finding.columns.iter().position(|(name, _)| name == key).ok_or_else(|| Error::Syntax(format!(".violation {} message: no column {key}", self.finding.name)))
    }

    /// Column `i`'s value as a text: a symbol's own, else its number's (the place's, where `at` is one).
    fn text(&self, i: usize) -> Term {
        if matches!(self.finding.columns[i].1.as_str(), "symbol" | "sym") {
            return self.cols[i].clone();
        }
        number(if i == 0 && self.place { self.at.clone() } else { self.cols[i].clone() })
    }

    /// The value of the message placeholder naming column `i`, as a text: a node's text, read in `body` into `value`
    /// (none for a place's `at`), or the column's own value.
    fn column_hole(&self, i: usize, value: &str, body: &mut Vec<Literal>) -> Term {
        if !matches!(self.finding.columns[i].1.as_str(), "node" | "span" | "loc") {
            return self.text(i);
        }
        if i == 0 && self.place {
            return s("");
        }
        body.push(atom("text", vec![self.cols[i].clone(), v(value)]));
        v(value)
    }

    /// The finding's code: the violation's name, a constant, or a column's value as a text (a code is a text).
    fn code(&self) -> Term {
        match &self.finding.code {
            FindingCode::Name => s(&self.finding.name),
            FindingCode::Constant(code) => s(code),
            FindingCode::Column(i) if matches!(self.finding.columns[*i].1.as_str(), "symbol" | "sym") => self.cols[*i].clone(),
            FindingCode::Column(i) => number(self.cols[*i].clone()),
        }
    }
}

/// A `.scope tool_calls` policy's findings (`docs/rule-syntax/tool-calls.md`): each at a tool call, its `at` the call's
/// id (`at: symbol`), with no path and line 0. `findings` lowers the rest, those in files.
impl Lowerer {
    /// Refuses a policy that reads tool calls without `.scope tool_calls` (as `rules.rs` refuses a JSON rule that reads
    /// `input` and samples no tool call), and lowers a tool-call policy's findings, taking them out of `violations`.
    pub(super) fn tool_call_findings(&mut self) -> Result<(), Error> {
        self.refuse_misread_tool_calls()?;
        if !reads_tool_calls(&self.prog.settings) {
            return Ok(());
        }
        let policy = self.policy_name();
        let calls = std::mem::take(&mut self.violations);
        for f in &calls {
            self.call_finding(&policy, f)?;
        }
        Ok(())
    }

    /// A tool call's relations read without `.scope tool_calls`, another `.scope` beside it (it reads no file), or a
    /// finding at a tool call (`at: symbol`) in one policy and not the other.
    fn refuse_misread_tool_calls(&self) -> Result<(), Error> {
        let scoped = reads_tool_calls(&self.prog.settings);
        let read = self.prog.rules.iter().flat_map(|r| r.body.iter().filter_map(Literal::atom)).map(|a| a.rel.as_str()).find(|r| TOOL_CALLS.contains(r));
        let other_scope = self.prog.settings.iter().find(|(k, t)| k == "scope" && t.trim() != "tool_calls");
        match (read, other_scope, self.violations.iter().find(|v| v.call() != scoped)) {
            (Some(rel), _, _) if !scoped => Err(Error::Syntax(format!("{rel} is a tool call's relation: a policy that reads tool calls says `.scope tool_calls`"))),
            (_, Some((_, other)), _) if scoped => Err(Error::Syntax(format!("`.scope tool_calls` reads no file: no `.scope {}` beside it", other.trim()))),
            (_, _, Some(v)) => Err(Error::Syntax(format!(".violation {}: {}", v.name, call_at(scoped)))),
            _ => Ok(()),
        }
    }

    /// The finding of a `.violation` at a tool call: its row (`diagnostic_rule`) at no path and line 0, its `at` the
    /// call's id, and its `violation` row. The message names the call's id as `{at}`: a call has no line or name.
    fn call_finding(&mut self, policy: &str, f: &Violation) -> Result<(), Error> {
        let (_, keys) = message_parts(&f.message).map_err(|e| Error::Syntax(format!(".violation {} message: {e}", f.name)))?;
        if let Some(key) = keys.iter().find(|k| k.strip_prefix(f.columns[0].0.as_str()).is_some_and(|p| p.starts_with('.'))) {
            return Err(Error::Syntax(format!(".violation {} message: {{{key}}}: a tool call has only its id", f.name)));
        }
        let cols: Vec<Term> = (0..f.arity).map(|i| v(&format!("rr_v{i}"))).collect();
        let at_call = atom(TOOL_CALLS[0], vec![cols[0].clone(), Term::Wild]);
        let place = [Literal::Cmp { l: v("rr_p"), op: "=", r: s("") }, Literal::Cmp { l: v("rr_l"), op: "=", r: Term::Int(0) }];
        let body = [atom(&f.name, cols.clone()), at_call.clone()].into_iter().chain(place).collect();
        self.diagnostic_rule(policy, f, &cols, (cols[0].clone(), Term::Int(0)), body, false)?;
        self.declare_violation_index();
        let args = [s(policy), s(&f.name), finding_code(f), s(""), Term::Int(0), Term::Int(0)];
        self.prog.rules.push(Rule { head: Atom { rel: "violation".into(), args: args.into(), neg: false, gated: false }, body: [atom(&f.name, cols), at_call].into() });
        Ok(())
    }

    /// The `violation(rule, clause, code, path, line, col)` index of the findings, an output (`findings` declares it
    /// the same way for those in files).
    fn declare_violation_index(&mut self) {
        let cols = [("rule", "sym"), ("clause", "sym"), ("code", "sym"), ("path", "sym"), ("line", "int"), ("col", "int")];
        self.prog.decls.insert("violation".to_owned().into(), cols.iter().map(|(c, t)| ((*c).to_owned().into(), (*t).to_owned().into())).collect());
        if !self.prog.outputs.iter().any(|o| o == "violation") {
            self.prog.outputs.push("violation".to_owned());
        }
    }

    /// The policy's id, its `.policy` setting's string.
    fn policy_name(&self) -> String {
        self.prog.settings.iter().find(|(k, _)| k == "policy").and_then(|(_, text)| text.split('"').nth(1)).unwrap_or_default().to_owned()
    }
}

/// Why a `.violation`'s `at` does not fit its policy: a tool call's in a `.scope tool_calls` policy, a node, span or loc
/// in any other.
fn call_at(scoped: bool) -> &'static str {
    if scoped {
        "a `.scope tool_calls` policy's findings are at a tool call, `at: symbol`"
    } else {
        "`at` is a tool call (a symbol) only in a `.scope tool_calls` policy"
    }
}

/// A finding's code as its row holds it: the violation's name, a constant, or the column's value (`rr_v<i>`).
fn finding_code(f: &Violation) -> Term {
    match &f.code {
        FindingCode::Name => s(&f.name),
        FindingCode::Column(i) => v(&format!("rr_v{i}")),
        FindingCode::Constant(c) => s(c),
    }
}
