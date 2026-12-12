//! The cone baseline lab (the page "Where order pays", its lab): a cone of a program the engine ran, run again by
//! SQLite and by Postgres over the rows the run read, to set the joins their planners make for the whole cone beside
//! the engine's. A capture (`RERAIL_CONE_CAPTURE=DIR`) holds, per program the run planned, its cones (`cones.tsv`), its
//! rules (`rules.tsv`) and its facts (`facts.tsv`); and the rows the run read and made (`rows/NAME.tsv`, the node reads
//! as `rows/fn.NAME.tsv`) with the symbols' texts (`symbols.tsv`).
//!
//! A cone is one SQL statement where SQL can say it: its relations as CTEs, a relation that reads itself once a rule
//! as a recursive CTE, its exits the statement's rows (several exits as one `UNION ALL`, each row tagged by its exit).
//! What one statement cannot say (relations that read each other, or a rule reading its own relation twice) is made
//! first, by statements over temporary tables (semi-naive, a round at a time until no row is new), as is what those
//! read; that time is the cone's too. The rows each engine makes are checked against the run's.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

type Res<T> = Result<T, String>;

// ---------------------------------------------------------------------------------------------------------------------
// Rules, as the capture writes them (`cones::canonical`).

#[derive(Clone, Debug, PartialEq)]
pub enum Term {
    Var(String),
    Any,
    Str(String),
    Int(i64),
    Ident(String),
    Call(String, Vec<Term>),
}

#[derive(Clone, Debug)]
pub enum Lit {
    Atom { neg: bool, rel: String, args: Vec<Term> },
    Cmp { op: String, a: Term, b: Term },
    /// `$out = count { body }`, `$out = max $x : { body }` (and `min`, `sum`), `$out = join $x by ($k, …) sep "s" :
    /// { body }` (`by` and `sep` a join's): the body's variables bound outside it correlate it with the rule's.
    Agg { out: String, func: String, arg: Option<Term>, by: Vec<Term>, sep: String, body: Vec<Lit> },
}

#[derive(Clone, Debug)]
pub struct Rule {
    pub rel: String,
    pub head: Vec<Term>,
    pub body: Vec<Lit>,
    pub text: String,
}

struct P<'a> {
    s: &'a [u8],
    i: usize,
}

impl P<'_> {
    fn ws(&mut self) {
        while self.i < self.s.len() && self.s[self.i].is_ascii_whitespace() {
            self.i += 1;
        }
    }
    fn peek(&mut self) -> Option<u8> {
        self.ws();
        self.s.get(self.i).copied()
    }
    fn eat(&mut self, t: &str) -> bool {
        self.ws();
        if self.s[self.i..].starts_with(t.as_bytes()) {
            self.i += t.len();
            true
        } else {
            false
        }
    }
    fn ident(&mut self) -> String {
        self.ws();
        let st = self.i;
        while self.i < self.s.len() && (self.s[self.i].is_ascii_alphanumeric() || self.s[self.i] == b'_' || self.s[self.i] == b'.') {
            self.i += 1;
        }
        String::from_utf8_lossy(&self.s[st..self.i]).into_owned()
    }
    fn string(&mut self) -> Res<String> {
        // At the opening quote: Rust's escapes (`{:?}`).
        self.i += 1;
        let mut out = Vec::new();
        while self.i < self.s.len() {
            let c = self.s[self.i];
            self.i += 1;
            match c {
                b'"' => return String::from_utf8(out).map_err(|e| e.to_string()),
                b'\\' => {
                    let e = self.s.get(self.i).copied().ok_or("a string's escape at the end")?;
                    self.i += 1;
                    match e {
                        b'n' => out.push(b'\n'),
                        b't' => out.push(b'\t'),
                        b'r' => out.push(b'\r'),
                        b'0' => out.push(0),
                        b'u' => {
                            let close = self.s[self.i..].iter().position(|&b| b == b'}').ok_or("a \\u escape")?;
                            let hex = std::str::from_utf8(&self.s[self.i + 1..self.i + close]).map_err(|e| e.to_string())?;
                            let ch = char::from_u32(u32::from_str_radix(hex, 16).map_err(|e| e.to_string())?).ok_or("a \\u escape")?;
                            out.extend_from_slice(ch.to_string().as_bytes());
                            self.i += close + 1;
                        }
                        other => out.push(other),
                    }
                }
                c => out.push(c),
            }
        }
        Err("an unclosed string".into())
    }
    fn term(&mut self) -> Res<Term> {
        match self.peek().ok_or("a term at the end")? {
            b'$' => {
                self.i += 1;
                Ok(Term::Var(self.ident()))
            }
            b'"' => Ok(Term::Str(self.string()?)),
            b'@' => {
                self.i += 1;
                let name = self.ident();
                if !self.eat("(") {
                    return Err(format!("@{name} without arguments"));
                }
                Ok(Term::Call(name, self.terms(b')')?))
            }
            b'-' | b'0'..=b'9' => {
                let st = self.i;
                self.i += 1;
                while self.i < self.s.len() && self.s[self.i].is_ascii_digit() {
                    self.i += 1;
                }
                std::str::from_utf8(&self.s[st..self.i]).unwrap().parse().map(Term::Int).map_err(|e| e.to_string())
            }
            _ => {
                let id = self.ident();
                if id.is_empty() {
                    return Err(format!("a term at {}", String::from_utf8_lossy(&self.s[self.i..])));
                }
                Ok(if id == "_" { Term::Any } else { Term::Ident(id) })
            }
        }
    }
    fn terms(&mut self, close: u8) -> Res<Vec<Term>> {
        let mut out = Vec::new();
        if self.peek() == Some(close) {
            self.i += 1;
            return Ok(out);
        }
        loop {
            out.push(self.term()?);
            match self.peek() {
                Some(b',') => self.i += 1,
                Some(c) if c == close => {
                    self.i += 1;
                    return Ok(out);
                }
                _ => return Err("a list's separator".into()),
            }
        }
    }
    fn lit(&mut self) -> Res<Lit> {
        let neg = self.eat("!");
        let a = self.term()?;
        if let Term::Ident(rel) = &a
            && self.eat("(")
        {
            return Ok(Lit::Atom { neg, rel: rel.clone(), args: self.terms(b')')? });
        }
        if neg {
            return Err("a negated comparison".into());
        }
        let op = ["!=", "<=", ">=", "=", "<", ">"].into_iter().find(|o| self.eat(o)).ok_or_else(|| format!("a comparison's operator at {}", String::from_utf8_lossy(&self.s[self.i..])))?;
        if op == "="
            && let Term::Var(out) = &a
        {
            let at = self.i;
            let func = self.ident();
            if matches!(func.as_str(), "count" | "sum" | "min" | "max" | "mean" | "join") {
                if func == "mean" {
                    return Err(format!("a {func} aggregate"));
                }
                let arg = if self.peek() == Some(b'{') { None } else { Some(self.term()?) };
                // A join's `by ($k, …) sep "s"` (`rr::parse`): the rows' order, then the separator.
                let (mut by, mut sep) = (Vec::new(), String::new());
                if func == "join" {
                    let at = self.i;
                    if self.ident() == "by" && self.eat("(") {
                        by = self.terms(b')')?;
                    } else {
                        self.i = at;
                    }
                    let at = self.i;
                    if self.ident() == "sep" {
                        let Term::Str(s) = self.term()? else { return Err("a join's separator".into()) };
                        sep = s;
                    } else {
                        self.i = at;
                    }
                }
                if arg.is_some() && !self.eat(":") {
                    return Err("an aggregate's `:`".into());
                }
                if !self.eat("{") {
                    return Err("an aggregate's body".into());
                }
                let mut body = Vec::new();
                loop {
                    body.push(self.lit()?);
                    if self.eat("}") {
                        break;
                    }
                    if !self.eat(",") {
                        return Err("an aggregate body's separator".into());
                    }
                }
                return Ok(Lit::Agg { out: out.clone(), func, arg, by, sep, body });
            }
            self.i = at;
        }
        Ok(Lit::Cmp { op: op.to_owned(), a, b: self.term()? })
    }
}

pub fn parse_rule(text: &str) -> Res<Rule> {
    let mut p = P { s: text.as_bytes(), i: 0 };
    let rel = p.ident();
    if !p.eat("(") {
        return Err(format!("a head: {text}"));
    }
    let head = p.terms(b')')?;
    let mut body = Vec::new();
    if p.eat(":-") {
        loop {
            body.push(p.lit().map_err(|e| format!("{e}: {text}"))?);
            if !p.eat(",") {
                break;
            }
        }
    }
    p.ws();
    if p.i != text.len() {
        return Err(format!("text after the rule: {text}"));
    }
    // A native's argument naming a set of kinds (`nearest($n, $s, lscope)`) is its relation's (`rr_nearest_lscope`).
    fn natives(body: &mut [Lit]) {
        for l in body {
            match l {
                Lit::Atom { rel, args, .. } if rel == "nearest" => {
                    if let [_, _, Term::Ident(set)] = args.as_slice() {
                        *rel = format!("rr_nearest_{set}");
                        args.truncate(2);
                    }
                }
                Lit::Agg { body, .. } => natives(body),
                _ => {}
            }
        }
    }
    natives(&mut body);
    Ok(Rule { rel, head, body, text: text.to_owned() })
}

// ---------------------------------------------------------------------------------------------------------------------
// A capture.

/// What a column's values are (`plan::lower`'s domains, as far as the lab needs them): a text constant is a name's
/// symbol, a kind's atom or a field's atom by its column's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Dom {
    Name,
    Kind,
    Field,
}

pub struct Program {
    pub outputs: String,
    /// Each text constant's kind and field atoms, by dialect tag (`names.tsv`).
    pub names: HashMap<String, Vec<NameBounds>>,
    pub rules: BTreeMap<String, Vec<Rule>>,
    pub facts: BTreeMap<String, Vec<Vec<Term>>>,
    /// The rules the lab does not read (an aggregate's), by relation: a cone holding one is not run.
    pub unread: BTreeMap<String, String>,
    /// Its cones' table: each cone's exits and relations, by number.
    pub cones: Vec<(usize, String, Vec<String>, Vec<String>)>,
}

pub struct Capture {
    pub dir: PathBuf,
    /// `dir`, then the runs beside it of the same program (its phases': the stage cut runs a layer as a run of its
    /// own), whose rows `file` reads where `dir` holds none.
    pub dirs: Vec<PathBuf>,
    /// The capture's other runs, the most rules shared with this one's first: where its facts are read from when its
    /// own runs hold none (`file`).
    pub kin: Vec<PathBuf>,
    pub programs: Vec<Program>,
    pub sym_ids: HashMap<String, i64>,
    pub sym_texts: BTreeMap<i64, String>,
    /// Node reads made from the corpus (`with_corpus`), by file (`fn.rr_node_text_any`, `fn.text_len`): the run's
    /// reads and, where it read none, the node's span of its document's source.
    pub filled: HashMap<String, Vec<Vec<i64>>>,
}

/// Each `# program: ...` section of a file, by its order.
fn sections(text: &str) -> Vec<(String, Vec<&str>)> {
    let mut out: Vec<(String, Vec<&str>)> = Vec::new();
    for l in text.lines() {
        if let Some(o) = l.strip_prefix("# program: ") {
            out.push((o.to_owned(), Vec::new()));
        } else if let Some(s) = out.last_mut() {
            s.1.push(l);
        }
    }
    out
}

impl Capture {
    pub fn read(dir: &Path) -> Res<Capture> {
        let rd = |n: &str| std::fs::read_to_string(dir.join(n)).map_err(|e| format!("{}: {e}", dir.join(n).display()));
        let (rules, cones, facts, names) = (rd("rules.tsv")?, rd("cones.tsv")?, rd("facts.tsv").unwrap_or_default(), rd("names.tsv").unwrap_or_default());
        let (rules, cones, facts, names) = (sections(&rules), sections(&cones), sections(&facts), sections(&names));
        if rules.len() != cones.len() {
            return Err(format!("{} programs' rules and {} programs' cones", rules.len(), cones.len()));
        }
        let mut programs = Vec::new();
        for (i, ((outputs, rl), (_, cl))) in rules.iter().zip(&cones).enumerate() {
            let mut p = Program { outputs: outputs.clone(), names: HashMap::new(), rules: BTreeMap::new(), facts: BTreeMap::new(), unread: BTreeMap::new(), cones: Vec::new() };
            for l in rl {
                let Some((rel, text)) = l.split_once('\t') else { continue };
                match parse_rule(text) {
                    Ok(r) => p.rules.entry(rel.to_owned()).or_default().push(r),
                    Err(e) => {
                        p.unread.entry(rel.to_owned()).or_insert(e);
                    }
                }
            }
            for l in cl {
                let f: Vec<&str> = l.split('\t').collect();
                if f.len() >= 10
                    && let Ok(n) = f[0].parse::<usize>()
                {
                    let words = |s: &str| s.split_whitespace().map(str::to_owned).collect::<Vec<_>>();
                    p.cones.push((n, f[1].to_owned(), words(f[8]), words(f[9])));
                }
            }
            for l in names.get(i).map(|n| n.1.as_slice()).unwrap_or_default() {
                let f: Vec<&str> = l.split('\t').collect();
                if let [text, tag, kind, field] = f.as_slice()
                    && let Ok(tag) = tag.parse::<u32>()
                {
                    p.names.entry((*text).to_owned()).or_default().push((tag, kind.parse().ok(), field.parse().ok()));
                }
            }
            if let Some((_, fl)) = facts.get(i) {
                for l in fl {
                    let mut cells = l.split('\t');
                    let Some(rel) = cells.next() else { continue };
                    let row: Res<Vec<Term>> = cells.map(|c| P { s: c.as_bytes(), i: 0 }.term()).collect();
                    match row {
                        Ok(row) => p.facts.entry(rel.to_owned()).or_default().push(row),
                        Err(e) => eprintln!("program {i}'s facts: {e}"),
                    }
                }
            }
            programs.push(p);
        }
        // The runs of the same program over the same inputs beside it (its rules the same, and its facts where both
        // state a relation's: phase 0 runs one program over each rule library, each its own data), its own first.
        let own_rules = std::fs::read(dir.join("rules.tsv")).unwrap_or_default();
        let fact_rows = |d: &Path| -> BTreeMap<String, BTreeSet<String>> {
            let mut m: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
            for l in std::fs::read_to_string(d.join("facts.tsv")).unwrap_or_default().lines().filter(|l| !l.starts_with('#')) {
                if let Some((rel, row)) = l.split_once('\t') {
                    m.entry(rel.to_owned()).or_default().insert(row.to_owned());
                }
            }
            m
        };
        let own_facts = fact_rows(dir);
        let mut same_program = Vec::new();
        let mut dirs = vec![dir.to_owned()];
        if let Some(parent) = dir.parent()
            && let Ok(entries) = std::fs::read_dir(parent)
        {
            let mut others: Vec<PathBuf> = entries.flatten().map(|e| e.path()).filter(|d| d != dir && std::fs::read(d.join("rules.tsv")).is_ok_and(|r| r == own_rules)).collect();
            others.sort();
            for d in others {
                let theirs = fact_rows(&d);
                if own_facts.iter().all(|(rel, rows)| theirs.get(rel).is_none_or(|t| t == rows)) {
                    dirs.push(d);
                } else {
                    same_program.push(d);
                }
            }
        }
        // Their facts of relations it states none of (a setting's, stated where the run states it).
        for d in &dirs[1..] {
            let facts = std::fs::read_to_string(d.join("facts.tsv")).unwrap_or_default();
            for (i, (_, fl)) in sections(&facts).iter().enumerate() {
                let Some(p) = programs.get_mut(i) else { continue };
                let mut more: BTreeMap<String, Vec<Vec<Term>>> = BTreeMap::new();
                for l in fl {
                    let mut cells = l.split('\t');
                    let Some(rel) = cells.next() else { continue };
                    if p.facts.contains_key(rel) {
                        continue;
                    }
                    if let Ok(row) = cells.map(|c| P { s: c.as_bytes(), i: 0 }.term()).collect::<Res<Vec<Term>>>() {
                        more.entry(rel.to_owned()).or_default().push(row);
                    }
                }
                p.facts.extend(more);
            }
        }
        let kin = {
            let own: HashSet<&[u8]> = own_rules.split(|&b| b == b'\n').collect();
            let mut k: Vec<(usize, PathBuf)> = dir
                .parent()
                .and_then(|p| std::fs::read_dir(p).ok())
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.path())
                // Not the same program's runs over other inputs: their relations are of other data.
                .filter(|d| !dirs.contains(d) && !same_program.contains(d))
                .map(|d| {
                    let r = std::fs::read(d.join("rules.tsv")).unwrap_or_default();
                    (r.split(|&b| b == b'\n').filter(|l| !l.is_empty() && own.contains(l)).count(), d)
                })
                .filter(|(n, _)| *n > 0)
                .collect();
            k.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
            k.into_iter().map(|(_, d)| d).collect()
        };
        // The runs' symbols: one arena, the process's; its kin's too, which name the facts read from them.
        let (mut sym_ids, mut sym_texts) = (HashMap::new(), BTreeMap::new());
        let mut clash = 0usize;
        for d in dirs.iter().chain(&kin) {
            for l in std::fs::read_to_string(d.join("symbols.tsv")).unwrap_or_default().lines() {
                if let Some((id, text)) = l.split_once('\t')
                    && let Ok(id) = id.parse::<i64>()
                {
                    if sym_texts.get(&id).is_some_and(|t: &String| t != text) {
                        clash += 1;
                        continue;
                    }
                    sym_ids.entry(text.to_owned()).or_insert(id);
                    sym_texts.insert(id, text.to_owned());
                }
            }
        }
        if clash > 0 {
            return Err(format!("{clash} symbols of the runs beside {} name other texts", dir.display()));
        }
        Ok(Capture { dir: dir.to_owned(), dirs, kin, programs, sym_ids, sym_texts, filled: HashMap::new() })
    }

    /// Every node's text, from the corpus the run read (`corpus`, the folder its documents' paths are under): a
    /// node's span of its document (`main.node`'s start and end, bytes) where the run's reads hold none. The run reads
    /// a node's text by more paths than its join steps' calls (`cone_capture::read`): a relation the walk makes from
    /// node texts read elsewhere had rows the capture's reads could not make. Returns the texts added.
    pub fn with_corpus(&mut self, corpus: &Path) -> Res<usize> {
        let (_, docs) = self.file("main.doc").ok_or("the capture holds no documents (main.doc)")?;
        let (_, nodes) = self.file("main.node").ok_or("the capture holds no nodes (main.node)")?;
        let mut texts = self.file("fn.rr_node_text_any").map(|(_, r)| r).unwrap_or_default();
        let have: HashSet<i64> = texts.iter().map(|r| r[0]).collect();
        // `@text_len`: the text's characters (`syntax::text_len`).
        let mut lens = self.file("fn.text_len").map(|(_, r)| r).unwrap_or_default();
        let have_len: HashSet<i64> = lens.iter().map(|r| r[0]).collect();
        let mut sources: HashMap<i64, Vec<u8>> = HashMap::new();
        for d in &docs {
            let path = self.sym_texts.get(&d[1]).ok_or_else(|| format!("document {}'s path, symbol {}, is not named", d[0], d[1]))?;
            // A path the run named absolute (where its corpus was then): its longest tail under `corpus`.
            let p = Path::new(path);
            let at = (0..p.components().count()).map(|k| corpus.join(p.components().skip(k).collect::<PathBuf>())).find(|f| f.is_file()).unwrap_or_else(|| corpus.join(p));
            let bytes = std::fs::read(&at).map_err(|e| format!("{}: {e}", at.display()))?;
            sources.insert(d[0], bytes);
        }
        let mut next = self.sym_texts.keys().next_back().copied().unwrap_or(0).max(1 << 42) + 1;
        let mut added = 0;
        for n in &nodes {
            let [d, id, _, start, end] = n[..] else { continue };
            if have.contains(&id) && have_len.contains(&id) {
                continue;
            }
            let Some(text) = sources.get(&d).and_then(|s| s.get(usize::try_from(start).ok()?..usize::try_from(end).ok()?)).and_then(|b| std::str::from_utf8(b).ok()) else { continue };
            if !have_len.contains(&id) {
                lens.push(vec![id, text.chars().count() as i64]);
            }
            if have.contains(&id) {
                continue;
            }
            let sym = match self.sym_ids.get(text) {
                Some(&s) => s,
                None => {
                    next += 1;
                    self.sym_ids.insert(text.to_owned(), next);
                    self.sym_texts.insert(next, text.to_owned());
                    next
                }
            };
            texts.push(vec![id, sym]);
            added += 1;
        }
        self.filled.insert("fn.rr_node_text_any".into(), texts);
        self.filled.insert("fn.text_len".into(), lens);
        Ok(added)
    }

    /// The columns' names of relation file `name`.
    pub fn header(&self, name: &str) -> Vec<String> {
        let file: String = name.chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '.' { c } else { '_' }).collect();
        std::fs::read_to_string(self.dir.join("rows").join(format!("{file}.tsv"))).ok().and_then(|t| t.lines().next().map(|l| l.split('\t').map(str::to_owned).collect())).unwrap_or_default()
    }

    /// The rows of relation `rel`'s file `name` (`rows/NAME.tsv`), a line of columns first.
    pub fn file(&self, name: &str) -> Option<(usize, Vec<Vec<i64>>)> {
        if let Some(rows) = self.filled.get(name) {
            return Some((2, rows.clone()));
        }
        // What the program's runs hold none of: its inputs an earlier stage made (a staged program reads the stage
        // before's relations, the corpus's facts and node reads), the run most like it's (`kin`, by rules shared).
        self.dirs.iter().chain(&self.kin).find_map(|d| Self::file_at(name, d))
    }

    /// File `name` of one run's rows.
    fn file_at(name: &str, d: &Path) -> Option<(usize, Vec<Vec<i64>>)> {
        let file: String = name.chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '.' { c } else { '_' }).collect();
        let text = std::fs::read_to_string(d.join("rows").join(format!("{file}.tsv"))).ok()?;
        let mut lines = text.lines();
        let k = lines.next()?.split('\t').filter(|c| !c.is_empty()).count();
        let rows = lines.map(|l| l.split('\t').map(|v| v.parse().unwrap_or(i64::MIN)).collect()).collect();
        Some((k, rows))
    }

    /// The rows the run read or made of `rel`, as `k` columns: its own, a doc-keyed relation's without the doc, a
    /// table's, a node read's.
    /// Whether the program's own runs made `rel` (its rows under its own name, not as an input read, `main.…`): a
    /// staged program's cone over relations an earlier stage made is that stage's.
    pub fn made(&self, rel: &str) -> bool {
        let clean: String = rel.chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '.' { c } else { '_' }).collect();
        self.dirs.iter().any(|d| [format!("{clean}.tsv"), format!("{clean}_rr_dk.tsv")].iter().any(|f| d.join("rows").join(f).is_file()))
    }

    /// The store's rows of a relation the program makes (`main.rel`, not empty): what runs before this one made of
    /// it (phase 0 runs once a rule library, each reading the libraries before's), and with its own rows the
    /// relation's. Their width.
    pub fn stored(&self, rel: &str) -> Option<usize> {
        let (k, store) = if let Some((k, rows)) = self.file(&format!("main.{rel}")).filter(|(_, rows)| !rows.is_empty()) {
            (rows.first().map_or(k, Vec::len), rows)
        } else {
            let (_, rows) = self.file(&format!("main.{rel}_rr_dk")).filter(|(_, rows)| !rows.is_empty())?;
            (rows[0].len() - 1, rows.into_iter().map(|r| r[1..].to_vec()).collect())
        };
        // Only where it holds rows the run did not make: a store of the run's own output (a later wave's read of it)
        // adds nothing, and read whole it would stand in for the cone's work.
        let made: HashSet<Vec<i64>> = [rel.to_owned(), format!("{rel}_rr_dk")]
            .iter()
            .find_map(|f| self.dirs.iter().find_map(|d| Self::file_at(f, d).map(|(_, rows)| if f.ends_with("_rr_dk") { rows.into_iter().map(|r| r[1..].to_vec()).collect::<Vec<_>>() } else { rows })))
            .unwrap_or_default()
            .into_iter()
            .collect();
        store.iter().any(|r| !made.contains(r)).then_some(k)
    }

    /// Whether the program's own runs hold `rel` in any form (its rows, its store's, a node read's, an earlier phase's
    /// export): an input the stage read itself.
    pub fn held(&self, rel: &str) -> bool {
        let func = match rel {
            "text" | "node_text" => "rr_node_text_any",
            "str" => "rr_node_str",
            "value" => "rr_node_value",
            other => other,
        };
        let names = [rel.to_owned(), format!("main.{rel}"), format!("{rel}_rr_dk"), format!("main.{rel}_rr_dk"), format!("fn.{func}")];
        if self.dirs.iter().any(|d| names.iter().any(|n| d.join("rows").join(format!("{n}.tsv")).is_file())) || self.filled.contains_key(&format!("fn.{func}")) {
            return true;
        }
        rel.strip_prefix(STAGE).and_then(|r| r.split_once("__")).is_some_and(|(_, name)| self.held(name))
    }

    pub fn rows(&self, rel: &str, k: usize) -> Option<(String, Vec<Vec<i64>>)> {
        let drop = |rows: Vec<Vec<i64>>| rows.into_iter().map(|r| r[1..].to_vec()).collect();
        // Run by run, the program's own first: a run's own rows of it, in any form, before a sibling's (one run held
        // it as read, `main.`, and its sibling held an empty one of its own).
        for d in self.dirs.iter().chain(&self.kin) {
            for name in [rel.to_owned(), format!("main.{rel}")] {
                // An empty relation's file is its width's whatever its header says (one held empty is written as
                // wide as its relation was made, not as its demand-keyed form): no row to read wrong.
                if let Some((_, rows)) = Self::file_at(&name, d).filter(|(n, rows)| *n == k || rows.is_empty()) {
                    return Some((name, rows));
                }
                let dk = format!("{name}_rr_dk");
                if let Some((_, rows)) = Self::file_at(&dk, d).filter(|(n, rows)| *n == k + 1 || rows.is_empty()) {
                    return Some((dk, drop(rows)));
                }
            }
        }
        // A node read is a join's function step, under the function the lowering calls for it (`rr::lower`'s
        // `ON_REQUEST`: `text` is `node_text`'s, `str` the string literal's content).
        let func = match rel {
            "text" | "node_text" => "rr_node_text_any",
            "str" => "rr_node_str",
            "value" => "rr_node_value",
            other => other,
        };
        let f = format!("fn.{func}");
        if let Some((_, rows)) = self.file(&f).filter(|(n, _)| *n == k) {
            return Some((f, rows));
        }
        // An earlier phase's export (`staged_HASH__NAME`): the run's rows of NAME, which its phase made.
        let (_, name) = rel.strip_prefix(STAGE).and_then(|r| r.split_once("__"))?;
        self.rows(name, k)
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// A cone's SQL.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialect {
    Sqlite,
    Postgres,
}

/// A made text's symbol id, as `expr` gives it: `{ID_OF}TEXT)`.
const ID_OF: &str = "(SELECT id FROM sym WHERE text = ";

/// The text of a made text's id expression (`ID_OF`), where `e` is one whole.
fn made_text(e: &str) -> Option<&str> {
    let inner = e.strip_prefix(ID_OF)?.strip_suffix(')')?;
    // Whole: the parenthesis the prefix opens closes at the end, not before (`(… = a) || (b)`).
    let mut depth = 1i32;
    let mut quoted = false;
    for c in inner.chars() {
        match c {
            '\'' => quoted = !quoted,
            '(' if !quoted => depth += 1,
            ')' if !quoted => {
                depth -= 1;
                if depth == 0 {
                    return None;
                }
            }
            _ => {}
        }
    }
    (depth == 1).then_some(inner)
}

/// The prefix of an earlier phase's export's name (`plan::phased::STAGE`).
const STAGE: &str = "staged_";

/// Where each relation a cone's rules read comes from.
#[derive(Clone, Debug)]
pub enum Source {
    /// One of the cone's (its CTE, or its table where made before the statement).
    Cone,
    /// Rows the run read or made, loaded as table `b_NAME` (the file it came from).
    Rows(String),
    /// The program's facts.
    Facts,
    /// Made by rules of the program outside the cone that the run did not keep: its rules joined in.
    Pulled,
    /// Declared, with no rows, facts or rules: the run read it empty (a setting the test gives none of).
    Empty,
}

pub struct Plan {
    pub exits: Vec<String>,
    pub relations: Vec<String>,
    /// Each relation's arity.
    pub arity: BTreeMap<String, usize>,
    pub sources: BTreeMap<String, Source>,
    /// The rules of the cone's and the pulled relations.
    pub rules: BTreeMap<String, Vec<Rule>>,
    /// The components, dependencies first; each made before the statement or in it.
    pub comps: Vec<Comp>,
    /// String constants' symbol ids (a text no row holds: an id of its own, below 0).
    pub consts: BTreeMap<String, i64>,
    /// Each relation's columns' domains, where not a name's (`Dom::Name`).
    pub doms: HashMap<(String, usize), Dom>,
    /// Each kind or field constant's atom in the run's dialect.
    pub kinds: HashMap<(String, Dom), i64>,
}

/// The domains of program `p`'s columns: a kind's and a field's where `kind`, `node` and `field` read them, carried
/// by each rule's variables to the columns they stand in, until none is new.
fn domains(p: &Program, seeds: HashMap<(String, usize), Dom>) -> HashMap<(String, usize), Dom> {
    let mut doms = seeds;
    doms.insert(("kind".into(), 1), Dom::Kind);
    doms.insert(("node".into(), 2), Dom::Kind);
    doms.insert(("field".into(), 1), Dom::Field);
    loop {
        let mut grew = false;
        for rule in p.rules.values().flatten() {
            let vars = rule_doms(rule, &doms);
            let mut set = |key: (String, usize), d: Dom| {
                if d != Dom::Name && !doms.contains_key(&key) {
                    doms.insert(key, d);
                    grew = true;
                }
            };
            for (c, t) in rule.head.iter().enumerate() {
                if let Term::Var(v) = t
                    && let Some(&d) = vars.get(v)
                {
                    set((rule.rel.clone(), c), d);
                }
            }
            for (_, _, rel, args) in reads(rule) {
                for (c, t) in args.iter().enumerate() {
                    if let Term::Var(v) = t
                        && let Some(&d) = vars.get(v)
                    {
                        set((rel.to_owned(), c), d);
                    }
                }
            }
        }
        if !grew {
            return doms;
        }
    }
}

/// Each variable of `rule`'s domain, by the columns it stands in and the equalities between variables.
pub(crate) fn rule_doms(rule: &Rule, doms: &HashMap<(String, usize), Dom>) -> HashMap<String, Dom> {
    let mut vars: HashMap<String, Dom> = HashMap::new();
    let at = |rel: &str, args: &[Term], vars: &mut HashMap<String, Dom>| {
        for (c, t) in args.iter().enumerate() {
            if let Term::Var(v) = t
                && let Some(&d) = doms.get(&(rel.to_owned(), c))
            {
                vars.entry(v.clone()).or_insert(d);
            }
        }
    };
    at(&rule.rel, &rule.head, &mut vars);
    for (_, _, rel, args) in reads(rule) {
        at(rel, args, &mut vars);
    }
    for _ in 0..2 {
        for l in &rule.body {
            if let Lit::Cmp { op, a: Term::Var(a), b: Term::Var(b) } = l
                && op == "="
            {
                if let Some(&d) = vars.get(a) {
                    vars.entry(b.clone()).or_insert(d);
                }
                if let Some(&d) = vars.get(b) {
                    vars.entry(a.clone()).or_insert(d);
                }
            }
        }
    }
    vars
}

#[derive(Clone, Debug)]
pub struct Comp {
    pub rels: Vec<String>,
    pub kind: CompKind,
    /// Made before the statement, into a table.
    pub before: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompKind {
    /// No relation of it reads one of it.
    Plain,
    /// One relation, each rule reading it once at most: a recursive CTE.
    Linear,
    /// Relations reading each other, or a rule reading its own twice: rounds over tables.
    Rounds,
}

fn atoms(r: &Rule) -> impl Iterator<Item = (usize, bool, &str, &[Term])> {
    r.body.iter().enumerate().filter_map(|(i, l)| match l {
        Lit::Atom { neg, rel, args } => Some((i, *neg, rel.as_str(), args.as_slice())),
        Lit::Cmp { .. } | Lit::Agg { .. } => None,
    })
}

/// Every atom a rule reads, an aggregate's body's too: (`usize::MAX` for those), negated or aggregated, relation,
/// arguments.
fn reads(r: &Rule) -> Vec<(usize, bool, &str, &[Term])> {
    fn go<'r>(body: &'r [Lit], top: bool, out: &mut Vec<(usize, bool, &'r str, &'r [Term])>) {
        for (i, l) in body.iter().enumerate() {
            match l {
                Lit::Atom { neg, rel, args } => out.push((if top { i } else { usize::MAX }, *neg || !top, rel.as_str(), args.as_slice())),
                Lit::Agg { body, .. } => go(body, false, out),
                Lit::Cmp { .. } => {}
            }
        }
    }
    let mut out = Vec::new();
    go(&r.body, true, &mut out);
    out
}

fn tarjan(nodes: &[String], edges: &BTreeMap<String, BTreeSet<String>>) -> Vec<Vec<String>> {
    // Components in reverse topological order of `edges` (a node's reads first, as `edges` point from reader to read).
    struct T<'a> {
        edges: &'a BTreeMap<String, BTreeSet<String>>,
        index: HashMap<String, usize>,
        low: HashMap<String, usize>,
        on: HashSet<String>,
        stack: Vec<String>,
        out: Vec<Vec<String>>,
        n: usize,
    }
    fn go(t: &mut T<'_>, v: &str) {
        t.index.insert(v.to_owned(), t.n);
        t.low.insert(v.to_owned(), t.n);
        t.n += 1;
        t.stack.push(v.to_owned());
        t.on.insert(v.to_owned());
        let next: Vec<String> = t.edges.get(v).map(|s| s.iter().cloned().collect()).unwrap_or_default();
        for w in next {
            if !t.index.contains_key(&w) {
                go(t, &w);
                let l = t.low[&w].min(t.low[v]);
                t.low.insert(v.to_owned(), l);
            } else if t.on.contains(&w) {
                let l = t.index[&w].min(t.low[v]);
                t.low.insert(v.to_owned(), l);
            }
        }
        if t.low[v] == t.index[v] {
            let mut c = Vec::new();
            loop {
                let w = t.stack.pop().unwrap();
                t.on.remove(&w);
                let done = w == v;
                c.push(w);
                if done {
                    break;
                }
            }
            c.sort();
            t.out.push(c);
        }
    }
    let mut t = T { edges, index: HashMap::new(), low: HashMap::new(), on: HashSet::new(), stack: Vec::new(), out: Vec::new(), n: 0 };
    for v in nodes {
        if !t.index.contains_key(v) {
            go(&mut t, v);
        }
    }
    t.out
}

impl Capture {
    /// The cone of program `p` whose exits are `exits` (or numbered `exits`), planned.
    pub fn plan(&self, p: usize, cone: &str) -> Res<Plan> {
        let prog = self.programs.get(p).ok_or_else(|| format!("no program {p}"))?;
        let found = match cone.parse::<usize>() {
            Ok(n) => prog.cones.iter().find(|c| c.0 == n),
            Err(_) => {
                let want: BTreeSet<&str> = cone.split(',').collect();
                prog.cones.iter().find(|c| c.2.iter().map(String::as_str).collect::<BTreeSet<_>>() == want)
            }
        };
        let (_, _, exits, relations) = found.ok_or_else(|| format!("program {p} has no cone {cone}"))?.clone();
        let relations_set: HashSet<String> = relations.iter().cloned().collect();
        let mut rules: BTreeMap<String, Vec<Rule>> = BTreeMap::new();
        let mut sources: BTreeMap<String, Source> = BTreeMap::new();
        let mut arity: BTreeMap<String, usize> = BTreeMap::new();
        // A relation the stage made whose rules read what the stage holds none of (its node table, read but not
        // captured): its own rows, read; made again from another stage's inputs it is that stage's data.
        let held = |rel: &str| self.held(rel);
        let (own, relations): (Vec<String>, Vec<String>) = relations.into_iter().partition(|r| {
            !exits.contains(r)
                && self.made(r)
                && prog.rules.get(r).is_some_and(|rs| rs.iter().any(|rule| reads(rule).iter().any(|(_, _, rel, _)| !relations_set.contains(*rel) && !held(rel) && !prog.facts.contains_key(*rel))))
        });
        for r in &own {
            arity.insert(r.clone(), prog.rules[r][0].head.len());
            if let Some((file, _)) = self.rows(r, prog.rules[r][0].head.len()) {
                sources.insert(r.clone(), Source::Rows(file));
            }
        }
        let mut todo: Vec<String> = relations.clone();
        for r in &relations {
            sources.insert(r.clone(), Source::Cone);
        }
        while let Some(r) = todo.pop() {
            if let Some(e) = prog.unread.get(&r) {
                return Err(format!("{r}'s rules: {e}"));
            }
            let mut rs = prog.rules.get(&r).cloned().unwrap_or_default();
            // Its store's rows (`stored`), a rule reading them.
            if !rs.is_empty()
                && let Some(k) = self.stored(&r)
            {
                let vars: Vec<Term> = (0..k).map(|c| Term::Var(format!("s{c}"))).collect();
                rs.push(Rule { rel: r.clone(), head: vars.clone(), body: vec![Lit::Atom { neg: false, rel: format!("main.{r}"), args: vars }], text: format!("{r}(..) :- main.{r}(..) (its store's rows)") });
            }
            // A relation's facts beside its rules (`py_want("builtins")`): rules of no body, one a row.
            if !rs.is_empty() {
                for row in prog.facts.get(&r).into_iter().flatten() {
                    rs.push(Rule { rel: r.clone(), head: row.clone(), body: Vec::new(), text: format!("{r}({row:?}) (a fact)") });
                }
            }
            for rule in &rs {
                arity.insert(rule.rel.clone(), rule.head.len());
                for (_, _, rel, args) in reads(rule) {
                    arity.insert(rel.to_owned(), args.len());
                    if sources.contains_key(rel) {
                        continue;
                    }
                    let src = if let Some((file, _)) = self.rows(rel, args.len()) {
                        Source::Rows(file)
                    } else if prog.facts.contains_key(rel) {
                        Source::Facts
                    } else if prog.rules.contains_key(rel) {
                        todo.push(rel.to_owned());
                        Source::Pulled
                    } else {
                        Source::Empty
                    };
                    sources.insert(rel.to_owned(), src);
                }
            }
            rules.insert(r, rs);
        }
        // The components of the cone's and pulled relations, dependencies first.
        let made: Vec<String> = rules.keys().cloned().collect();
        let mut edges: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for (r, rs) in &rules {
            for rule in rs {
                for (_, _, rel, _) in reads(rule) {
                    if rules.contains_key(rel) {
                        edges.entry(r.clone()).or_default().insert(rel.to_owned());
                    }
                }
            }
        }
        let mut comps: Vec<Comp> = Vec::new();
        for c in tarjan(&made, &edges) {
            let inside: HashSet<&str> = c.iter().map(String::as_str).collect();
            let own_reads = |rule: &Rule| atoms(rule).filter(|(_, neg, rel, _)| !neg && inside.contains(rel)).count();
            let recursive = c.len() > 1 || edges.get(&c[0]).is_some_and(|e| e.contains(&c[0]));
            let kind = if !recursive {
                CompKind::Plain
            } else if c.len() == 1 && rules[&c[0]].iter().all(|r| own_reads(r) <= 1) {
                CompKind::Linear
            } else {
                CompKind::Rounds
            };
            for r in &c {
                for rule in &rules[r] {
                    if reads(rule).iter().any(|(_, neg, rel, _)| *neg && inside.contains(rel)) {
                        return Err(format!("{r} negates or aggregates its own component: not stratified"));
                    }
                }
            }
            comps.push(Comp { rels: c, kind, before: false });
        }
        // What a component of rounds reads, and it, is made before the statement.
        let mut before: HashSet<String> = HashSet::new();
        for c in comps.iter().filter(|c| c.kind == CompKind::Rounds) {
            let mut st: Vec<String> = c.rels.clone();
            while let Some(r) = st.pop() {
                if before.insert(r.clone()) {
                    st.extend(edges.get(&r).into_iter().flatten().cloned());
                }
            }
        }
        for c in &mut comps {
            c.before = c.rels.iter().any(|r| before.contains(r));
        }
        // Constants.
        let mut consts: BTreeMap<String, i64> = BTreeMap::new();
        let mut next = -1i64;
        let mut note = |s: &str, consts: &mut BTreeMap<String, i64>| {
            if !consts.contains_key(s) {
                let id = self.sym_ids.get(s).copied().unwrap_or_else(|| {
                    next -= 1;
                    next
                });
                consts.insert(s.to_owned(), id);
            }
        };
        fn strs<'t>(t: &'t Term, out: &mut Vec<&'t str>) {
            match t {
                Term::Str(s) => out.push(s),
                Term::Call(_, a) => a.iter().for_each(|t| strs(t, out)),
                _ => {}
            }
        }
        let mut all: Vec<&str> = Vec::new();
        for rs in rules.values() {
            for r in rs {
                r.head.iter().for_each(|t| strs(t, &mut all));
                fn lits<'t>(body: &'t [Lit], all: &mut Vec<&'t str>) {
                    for l in body {
                        match l {
                            Lit::Atom { args, .. } => args.iter().for_each(|t| strs(t, all)),
                            Lit::Cmp { a, b, .. } => {
                                strs(a, all);
                                strs(b, all);
                            }
                            Lit::Agg { arg, by, body, .. } => {
                                arg.iter().chain(by).for_each(|t| strs(t, all));
                                lits(body, all);
                            }
                        }
                    }
                }
                lits(&r.body, &mut all);
            }
        }
        for (rel, rows) in &prog.facts {
            if sources.get(rel).is_some_and(|s| matches!(s, Source::Facts)) {
                rows.iter().flatten().for_each(|t| strs(t, &mut all));
            }
        }
        for s in all {
            note(s, &mut consts);
        }
        // A table's columns named as the engine's tables name kinds and fields (`main.node`'s `kind`, `main.field`'s
        // and a native's `f`) are of those domains.
        let mut seeds: HashMap<(String, usize), Dom> = HashMap::new();
        for (rel, s) in &sources {
            if let Source::Rows(file) = s {
                let drop = usize::from(file.ends_with("_rr_dk"));
                for (c, name) in self.header(file).iter().enumerate().skip(drop) {
                    let d = match name.as_str() {
                        "kind" => Dom::Kind,
                        "f" | "field" => Dom::Field,
                        _ => continue,
                    };
                    seeds.insert((rel.clone(), c - drop), d);
                }
            }
        }
        let doms = domains(prog, seeds);
        // The run's dialect: the tag most of the kinds its nodes hold are of.
        let mut tags: HashMap<i64, usize> = HashMap::new();
        if let Some((_, rows)) = self.rows("kind", 2).or_else(|| self.rows("node", 5).map(|(f, rows)| (f, rows.into_iter().map(|r| vec![r[1], r[2]]).collect()))) {
            for r in rows {
                *tags.entry(r[1] / 1024).or_default() += 1;
            }
        }
        let tag = tags.into_iter().max_by_key(|&(t, n)| (n, -t)).map_or(-1, |(t, _)| t);
        let mut kinds: HashMap<(String, Dom), i64> = HashMap::new();
        for (text, by_tag) in &prog.names {
            for &(t, k, f) in by_tag {
                if i64::from(t) == tag {
                    kinds.insert((text.clone(), Dom::Kind), k.unwrap_or(-1));
                    kinds.insert((text.clone(), Dom::Field), f.unwrap_or(-1));
                }
            }
        }
        Ok(Plan { exits, relations, arity, sources, rules, comps, consts, doms, kinds })
    }
}

fn q(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

/// A relation's table: a cone's `r_NAME`, rows' or facts' `b_NAME`.
pub fn table(plan: &Plan, rel: &str) -> String {
    let clean: String = rel.chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' }).collect();
    match plan.sources.get(rel) {
        Some(Source::Cone | Source::Pulled) | None => format!("r_{clean}"),
        Some(Source::Rows(_) | Source::Facts | Source::Empty) => format!("b_{clean}"),
    }
}

fn cols(k: usize, prefix: &str) -> String {
    (0..k).map(|c| format!("{prefix}c{c}")).collect::<Vec<_>>().join(", ")
}

struct Gen<'a> {
    plan: &'a Plan,
    d: Dialect,
}

impl Gen<'_> {
    fn dom(&self, rel: &str, c: usize) -> Dom {
        self.plan.doms.get(&(rel.to_owned(), c)).copied().unwrap_or(Dom::Name)
    }

    fn konst(&self, t: &Term, d: Dom) -> Res<String> {
        match t {
            Term::Str(s) if d == Dom::Name => Ok(self.plan.consts[s].to_string()),
            // A kind or field the dialect does not have matches nothing (the run's -1).
            Term::Str(s) => Ok(self.plan.kinds.get(&(s.clone(), d)).copied().unwrap_or(-1).to_string()),
            Term::Int(i) => Ok(i.to_string()),
            _ => Err(format!("{t:?} is not a constant")),
        }
    }

    /// `t` as a value: a symbol's id, an integer; a text a function makes, the symbol of that text (`sym`'s index).
    fn expr(&self, t: &Term, bound: &HashMap<String, String>, d: Dom, vars: &HashMap<String, Dom>) -> Res<String> {
        match t {
            Term::Var(v) => bound.get(v).cloned().ok_or_else(|| format!("${v} unbound")),
            Term::Str(_) | Term::Int(_) => self.konst(t, d),
            Term::Call(f, args) => {
                let (s, text) = self.call(f, args, bound, vars)?;
                Ok(if text { format!("{ID_OF}{s})") } else { s })
            }
            Term::Any | Term::Ident(_) => Err(format!("{t:?} in an expression")),
        }
    }

    /// `t` as a text: a constant's own, a symbol's by its id, a function's.
    fn text(&self, t: &Term, bound: &HashMap<String, String>, vars: &HashMap<String, Dom>) -> Res<String> {
        match t {
            Term::Str(s) => Ok(q(s)),
            Term::Int(i) => Ok(q(&i.to_string())),
            Term::Call(f, args) => {
                let (s, text) = self.call(f, args, bound, vars)?;
                Ok(if text { s } else { format!("CAST({s} AS TEXT)") })
            }
            _ => {
                let e = self.expr(t, bound, Dom::Name, vars)?;
                // A variable bound to a made text is that text (`$s = @rx_replace(..)`, then read by another call): as
                // a symbol's id it was none where no row holds the text, and read back NULL.
                Ok(match made_text(&e) {
                    Some(s) => s.to_owned(),
                    None => format!("(SELECT text FROM sym WHERE id = {e})"),
                })
            }
        }
    }

    /// Function `@f(args)` (the rules' surface functions, as `strings::functions` evaluates them), and whether it
    /// gives a text.
    fn call(&self, f: &str, args: &[Term], bound: &HashMap<String, String>, vars: &HashMap<String, Dom>) -> Res<(String, bool)> {
        let dom_of = |t: &Term| match t {
            Term::Var(v) => vars.get(v).copied().unwrap_or(Dom::Name),
            _ => Dom::Name,
        };
        let tx = |i: usize| self.text(&args[i], bound, vars);
        // A regex for Postgres: its groups' names dropped (Postgres's regexes name none), where it is a constant.
        let rx = |i: usize| -> Res<String> {
            match (&args[i], self.d == Dialect::Postgres) {
                (Term::Str(p), true) => Ok(q(&pg_rx(p))),
                _ => self.text(&args[i], bound, vars),
            }
        };
        let nu = |i: usize| self.expr(&args[i], bound, Dom::Name, vars);
        let pg = self.d == Dialect::Postgres;
        let bit = |c: String| format!("(CASE WHEN {c} THEN 1 ELSE 0 END)");
        let len = |s: String| if pg { format!("char_length({s})") } else { format!("length({s})") };
        Ok(match (f, args.len()) {
            ("equals", 2) => {
                let Term::Call(set, items) = &args[1] else { return Err("@equals of no @set".into()) };
                if set != "set" {
                    return Err("@equals of no @set".into());
                }
                let e = self.expr(&args[0], bound, dom_of(&args[0]), vars)?;
                let items: Res<Vec<String>> = items.iter().map(|t| self.konst(t, dom_of(&args[0]))).collect();
                (bit(format!("{e} IN ({})", items?.join(", "))), false)
            }
            ("concat", 2) => (format!("({} || {})", tx(0)?, tx(1)?), true),
            // `cat` qualifies: `a.b`, or `b` where `a` is empty (`Atoms::cat_held`).
            ("cat", 2) => {
                let (a, b) = (tx(0)?, tx(1)?);
                (format!("(CASE WHEN {a} = '' THEN {b} ELSE {a} || '.' || {b} END)"), true)
            }
            ("strlen", 1) => (len(tx(0)?), false),
            ("contains", 2) => (bit(if pg { format!("strpos({}, {}) > 0", tx(0)?, tx(1)?) } else { format!("instr({}, {}) > 0", tx(0)?, tx(1)?) }), false),
            // `@prefix(x, @set(a, b, …))`, `@suffix`: any of them (`strings::functions`' sets).
            ("prefix" | "suffix", 2) if let Term::Call(set, items) = &args[1]
                && set == "set" =>
            {
                let a = tx(0)?;
                let mut any = Vec::new();
                for t in items {
                    let b = self.text(t, bound, vars)?;
                    any.push(match (f, pg) {
                        ("prefix", true) => format!("left({a}, char_length({b})) = {b}"),
                        ("prefix", false) => format!("substr({a}, 1, length({b})) = {b}"),
                        (_, true) => format!("right({a}, char_length({b})) = {b}"),
                        (_, false) => format!("(substr({a}, -length({b})) = {b} AND length({a}) >= length({b}))"),
                    });
                }
                (bit(format!("({})", any.join(" OR "))), false)
            }
            ("suffix", 2) => {
                let (a, b) = (tx(0)?, tx(1)?);
                (bit(if pg { format!("right({a}, char_length({b})) = {b}") } else { format!("substr({a}, -length({b})) = {b} AND length({a}) >= length({b})") }), false)
            }
            ("prefix", 2) => {
                let (a, b) = (tx(0)?, tx(1)?);
                (bit(if pg { format!("left({a}, char_length({b})) = {b}") } else { format!("substr({a}, 1, length({b})) = {b}") }), false)
            }
            ("sql_instr", 2) => (if pg { format!("strpos({}, {})", tx(0)?, tx(1)?) } else { format!("instr({}, {})", tx(0)?, tx(1)?) }, false),
            ("sql_trim", 1) => (if pg { format!("btrim({}, ' ')", tx(0)?) } else { format!("trim({}, ' ')", tx(0)?) }, true),
            ("ascii_lower" | "lower", 1) => (format!("lower({})", tx(0)?), true),
            ("ascii_upper" | "upper", 1) => (format!("upper({})", tx(0)?), true),
            ("doc", 1) => (format!("(({}) >> 32)", nu(0)?), false),
            ("div", 2) => (format!("({} / {})", nu(0)?, nu(1)?), false),
            ("mod", 2) => (format!("({} % {})", nu(0)?, nu(1)?), false),
            ("slice", 3) => {
                let (s, a, b) = (tx(0)?, nu(1)?, nu(2)?);
                if pg {
                    (format!("substr({s}, CAST(({a}) + 1 AS INT), CAST(greatest(({b}) - ({a}), 0) AS INT))"), true)
                } else {
                    (format!("substr({s}, ({a}) + 1, max(({b}) - ({a}), 0))"), true)
                }
            }
            ("icontains", 2) => (bit(if pg { format!("strpos(lower({}), lower({})) > 0", tx(0)?, tx(1)?) } else { format!("instr(lower({}), lower({})) > 0", tx(0)?, tx(1)?) }), false),
            ("iprefix" | "isuffix", 2) if let Term::Call(set, items) = &args[1]
                && set == "set" =>
            {
                let a = format!("lower({})", tx(0)?);
                let mut any = Vec::new();
                for t in items {
                    let b = format!("lower({})", self.text(t, bound, vars)?);
                    any.push(match (f, pg) {
                        ("iprefix", true) => format!("left({a}, char_length({b})) = {b}"),
                        ("iprefix", false) => format!("substr({a}, 1, length({b})) = {b}"),
                        (_, true) => format!("right({a}, char_length({b})) = {b}"),
                        (_, false) => format!("(substr({a}, -length({b})) = {b} AND length({a}) >= length({b}))"),
                    });
                }
                (bit(format!("({})", any.join(" OR "))), false)
            }
            ("isuffix", 2) => {
                let (a, b) = (format!("lower({})", tx(0)?), format!("lower({})", tx(1)?));
                (bit(if pg { format!("right({a}, char_length({b})) = {b}") } else { format!("substr({a}, -length({b})) = {b} AND length({a}) >= length({b})") }), false)
            }
            ("iprefix", 2) => {
                let (a, b) = (format!("lower({})", tx(0)?), format!("lower({})", tx(1)?));
                (bit(if pg { format!("left({a}, char_length({b})) = {b}") } else { format!("substr({a}, 1, length({b})) = {b}") }), false)
            }
            ("count_matches", 2) => {
                let (a, p) = (tx(0)?, rx(1)?);
                (if pg { format!("regexp_count({a}, {p})") } else { format!("rx_count({a}, {p})") }, false)
            }
            ("head", 1) => {
                let a = tx(0)?;
                (if pg { format!("split_part({a}, '.', 1)") } else { format!("(CASE WHEN instr({a}, '.') > 0 THEN substr({a}, 1, instr({a}, '.') - 1) ELSE {a} END)") }, true)
            }
            ("to_string", 1) => (format!("CAST({} AS TEXT)", nu(0)?), true),
            ("to_number", 1) => {
                let a = tx(0)?;
                (if pg { format!("(CASE WHEN {a} ~ '^\\s*-?[0-9]+\\s*$' THEN CAST(btrim({a}) AS BIGINT) END)") } else { format!("(CASE WHEN rx_find(trim({a}), '^-?[0-9]+$') THEN CAST(trim({a}) AS INTEGER) END)") }, false)
            }
            ("add", 2) => (format!("({} + {})", nu(0)?, nu(1)?), false),
            ("sub", 2) => (format!("({} - {})", nu(0)?, nu(1)?), false),
            ("mul", 2) => (format!("({} * {})", nu(0)?, nu(1)?), false),
            // Regexes: Rust's, as the engine's; Postgres's own where it reads them alike.
            ("rx", 2) => {
                let (a, p) = (tx(0)?, rx(1)?);
                // The engine's `rx` searches (`rr::lower`: a rule's `match` is anchored as it lowers).
                (if pg { bit(format!("{a} ~ {p}")) } else { format!("rx_find({a}, {p})") }, false)
            }
            ("rx_replace" | "replace_all", 3) => {
                let (a, p, r) = (tx(0)?, rx(1)?, tx(2)?);
                (if pg { format!("regexp_replace({a}, {p}, {r}, 'g')") } else { format!("rx_replace({a}, {p}, {r})") }, true)
            }
            ("rx_extract", 3) => {
                let (a, p, g) = (tx(0)?, rx(1)?, nu(2)?);
                (if pg { format!("(regexp_match({a}, {p}))[{g}]") } else { format!("rx_extract({a}, {p}, {g})") }, true)
            }
            // C's `%0Nd`, the sign first, never truncated (`functions::eval`'s `zero_pad`).
            ("zero_pad", 2) => {
                let (i, w) = (nu(0)?, nu(1)?);
                (if pg {
                    format!("(CASE WHEN {i} < 0 THEN '-' || lpad(CAST(-({i}) AS TEXT), greatest({w} - 1, char_length(CAST(-({i}) AS TEXT))), '0') ELSE lpad(CAST({i} AS TEXT), greatest({w}, char_length(CAST({i} AS TEXT))), '0') END)")
                } else {
                    format!("printf('%0*d', {w}, {i})")
                }, true)
            }
            // `substr(s, i, n)`: from 0-based `i`, `n` characters, SQLite's otherwise (`functions::substr`).
            // Postgres's takes `int` positions.
            // SQLite's negative length (the characters before the position) as Postgres has none.
            ("substr", 3) if pg => {
                let (s, i, n) = (tx(0)?, nu(1)?, nu(2)?);
                (format!("(CASE WHEN {n} < 0 THEN substr({s}, CAST(greatest({i} + 1 + {n}, 1) AS INT), CAST({i} + 1 - greatest({i} + 1 + {n}, 1) AS INT)) ELSE substr({s}, CAST({i} + 1 AS INT), CAST({n} AS INT)) END)"), true)
            }
            ("substr", 3) => (format!("substr({}, {} + 1, {})", tx(0)?, nu(1)?, nu(2)?), true),
            ("pkg_up", 2) => {
                let (a, k) = (tx(0)?, nu(1)?);
                (if pg { format!("coalesce(array_to_string((string_to_array(nullif({a}, ''), '.'))[1:greatest(coalesce(array_length(string_to_array(nullif({a}, ''), '.'), 1), 0) - ({k}), 0)], '.'), '')") } else { format!("pkg_up({a}, {k})") }, true)
            }
            // A path glob (`strings::path_glob`: globset, `*` within one part of the path): SQLite's is the engine's
            // own; Postgres has none.
            ("glob", 2) if !pg => (format!("path_glob({}, {})", tx(1)?, tx(0)?), false),
            // On Postgres, the glob's regex as globset makes it (`glob_regexes`), Postgres's regexes reading it alike.
            ("glob", 2) => (bit(format!("{} ~ (SELECT s.text FROM glob_rx AS r, sym AS s WHERE r.c0 = {} AND s.id = r.c1)", tx(0)?, nu(1)?)), false),
            // A node read: the run's reads of it (`fn.NAME`, `cone_capture::read`), a text's as its symbol.
            ("text_len" | "indent" | "line_text_len" | "line_indent" | "node_path" | "path_node" | "path_unit" | "path_spelling" | "path_file" | "tree_digest_hex" | "rr_node_str" | "rr_node_value" | "rr_node_text_any" | "rr_node_text", 1) => {
                let v = format!("(SELECT c1 FROM b_fn_{f} WHERE c0 = {})", nu(0)?);
                if matches!(f, "path_spelling" | "path_file" | "tree_digest_hex" | "rr_node_str" | "rr_node_value" | "rr_node_text_any" | "rr_node_text") {
                    (format!("(SELECT text FROM sym WHERE id = {v})"), true)
                } else {
                    (v, false)
                }
            }
            ("rx_group", 3) if !pg => (format!("rx_group({}, {}, {})", tx(0)?, tx(1)?, tx(2)?), true),
            // Postgres's regexes name no groups: the group by its number, the pattern's names dropped.
            ("rx_group", 3) => {
                let (Term::Str(p), Term::Str(g)) = (&args[1], &args[2]) else { return Err("@rx_group of no constant pattern and group".into()) };
                let (p, k) = pg_group(p, g).ok_or_else(|| format!("@rx_group: no group {g} in {p}"))?;
                (format!("(regexp_match({}, {}))[{k}]", tx(0)?, q(&p)), true)
            }
            ("sha256", 1) => (if pg { format!("encode(sha256(convert_to({}, 'UTF8')), 'hex')", tx(0)?) } else { format!("sha256({})", tx(0)?) }, true),
            // A JSON string literal (`strings::json_str`): both escape as it does.
            ("json_str", 1) => (if pg { format!("CAST(to_json(CAST({} AS TEXT)) AS TEXT)", tx(0)?) } else { format!("json_quote(CAST({} AS TEXT))", tx(0)?) }, true),
            _ => return Err(format!("the function @{f}/{} ({})", args.len(), if pg { "postgres" } else { "sqlite" })),
        })
    }

    /// A conjunction `body` as FROM items and conditions, its variables bound to columns in `bound` (those bound
    /// already are the enclosing query's: a negation's or an aggregate's correlation). Atom `i` of it is read from
    /// `tab(i, rel)`, or, where `outer` names it, from that alias; its aliases start with `pre`.
    #[allow(clippy::too_many_arguments)]
    fn conj(&self, body: &[Lit], vars: &HashMap<String, Dom>, tab: &dyn Fn(usize, &str) -> String, outer: Option<(usize, &str)>, pre: &str, bound: &mut HashMap<String, String>) -> Res<(Vec<String>, Vec<String>)> {
        let (mut from, mut wh) = (Vec::new(), Vec::new());
        let dom_of = |t: &Term| match t {
            Term::Var(v) => vars.get(v).copied().unwrap_or(Dom::Name),
            _ => Dom::Name,
        };
        for (i, l) in body.iter().enumerate() {
            let Lit::Atom { neg: false, rel, args } = l else { continue };
            let alias = match outer {
                Some((o, a)) if o == i => a.to_owned(),
                _ => {
                    from.push(format!("{} AS {pre}t{i}", tab(i, rel)));
                    format!("{pre}t{i}")
                }
            };
            for (j, a) in args.iter().enumerate() {
                let col = format!("{alias}.c{j}");
                match a {
                    Term::Var(v) => match bound.get(v) {
                        Some(e) => wh.push(format!("{col} = {e}")),
                        None => {
                            bound.insert(v.clone(), col);
                        }
                    },
                    Term::Any => {}
                    Term::Str(_) | Term::Int(_) => wh.push(format!("{col} = {}", self.konst(a, self.dom(rel, j))?)),
                    _ => return Err(format!("{a:?} as an argument of {rel}")),
                }
            }
        }
        // Equalities that bind and aggregates, until none binds.
        let mut used: HashSet<usize> = HashSet::new();
        loop {
            let mut grew = false;
            for (i, l) in body.iter().enumerate() {
                if used.contains(&i) {
                    continue;
                }
                match l {
                    // `w = @cat(x, y)`, `w` bound and a part not: `w` split at each place `cat` could have joined it
                    // (`Step::Split`), from table `cat_split` (`cat_splits`).
                    Lit::Cmp { op, a, b } if op == "=" && let Some((w, parts)) = [(a, b), (b, a)].into_iter().find_map(|(x, y)| match (x, y) {
                        (Term::Var(w), Term::Call(f, parts)) if f == "cat" && parts.len() == 2 && bound.contains_key(w) && parts.iter().all(|p| matches!(p, Term::Var(_))) && parts.iter().any(|p| matches!(p, Term::Var(v) if !bound.contains_key(v))) => Some((w, parts)),
                        _ => None,
                    }) => {
                        let s = format!("{pre}s{i}");
                        from.push(format!("cat_split AS {s}"));
                        wh.push(format!("{s}.c0 = {}", bound[w]));
                        for (p, col) in parts.iter().zip(["c1", "c2"]) {
                            let Term::Var(v) = p else { unreachable!() };
                            match bound.get(v) {
                                Some(e) => wh.push(format!("{s}.{col} = {e}")),
                                None => {
                                    bound.insert(v.clone(), format!("{s}.{col}"));
                                }
                            }
                        }
                        used.insert(i);
                        grew = true;
                    }
                    Lit::Cmp { op, a, b } if op == "=" => {
                        for (x, y) in [(a, b), (b, a)] {
                            if let Term::Var(v) = x
                                && !bound.contains_key(v)
                                && let Ok(e) = self.expr(y, bound, dom_of(x), vars)
                            {
                                bound.insert(v.clone(), e);
                                used.insert(i);
                                grew = true;
                                break;
                            }
                        }
                    }
                    Lit::Agg { out, func, arg, by, sep, body: inner } if func == "join" => {
                        // `rr_join`: the distinct rows' (`by`…, `x`), ordered by them (numbers by value, texts by
                        // code point: byte order), `x`'s texts joined by `sep`; "" over no rows.
                        let mut ib = bound.clone();
                        let (f, w) = self.conj(inner, vars, &|_, rel: &str| tab(usize::MAX, rel), None, &format!("{pre}a{i}_"), &mut ib)?;
                        let x = arg.as_ref().ok_or("a join of nothing")?;
                        let pg = self.d == Dialect::Postgres;
                        // The lab's values are symbols: keys by their texts.
                        let key = |t: &Term| -> Res<String> {
                            let s = self.text(t, &ib, vars)?;
                            Ok(if pg { format!("{s} COLLATE \"C\"") } else { s })
                        };
                        let mut cols = Vec::new();
                        for t in by.iter().chain([x]) {
                            cols.push(key(t)?);
                        }
                        let xt = self.text(x, &ib, vars)?;
                        let names: Vec<String> = (0..cols.len()).map(|k| format!("k{k}")).collect();
                        let mut inner_q = format!("SELECT DISTINCT {}, {xt} AS xt", cols.iter().zip(&names).map(|(c, n)| format!("{c} AS {n}")).collect::<Vec<_>>().join(", "));
                        if !f.is_empty() {
                            let _ = write!(inner_q, " FROM {}", f.join(", "));
                        }
                        if !w.is_empty() {
                            let _ = write!(inner_q, " WHERE {}", w.join(" AND "));
                        }
                        let agg = if pg { "string_agg" } else { "group_concat" };
                        let sub = format!("coalesce((SELECT {agg}(xt, {} ORDER BY {}) FROM ({inner_q}) AS {pre}j{i}), '')", q(sep), names.join(", "));
                        let e = format!("{ID_OF}{sub})");
                        match bound.get(out) {
                            Some(b) => wh.push(format!("{b} = {e}")),
                            None => {
                                bound.insert(out.clone(), e);
                            }
                        }
                        used.insert(i);
                        grew = true;
                    }
                    Lit::Agg { out, func, arg, body: inner, .. } => {
                        let mut ib = bound.clone();
                        let (f, w) = self.conj(inner, vars, &|_, rel: &str| tab(usize::MAX, rel), None, &format!("{pre}a{i}_"), &mut ib)?;
                        let what = match (func.as_str(), arg) {
                            ("count", _) => "count(*)".to_owned(),
                            (f, Some(x)) => format!("{f}({})", self.expr(x, &ib, dom_of(x), vars)?),
                            (f, None) => return Err(format!("{f} of nothing")),
                        };
                        let mut sub = format!("(SELECT {what}");
                        if !f.is_empty() {
                            let _ = write!(sub, " FROM {}", f.join(", "));
                        }
                        if !w.is_empty() {
                            let _ = write!(sub, " WHERE {}", w.join(" AND "));
                        }
                        sub.push(')');
                        // An aggregate of no rows binds nothing (but a count, which is 0).
                        if func != "count" {
                            wh.push(format!("{sub} IS NOT NULL"));
                        }
                        match bound.get(out) {
                            Some(e) => wh.push(format!("{e} = {sub}")),
                            None => {
                                bound.insert(out.clone(), sub);
                            }
                        }
                        used.insert(i);
                        grew = true;
                    }
                    _ => {}
                }
            }
            if !grew {
                break;
            }
        }
        for (i, l) in body.iter().enumerate() {
            match l {
                Lit::Cmp { op, a, b } if !used.contains(&i) => {
                    let op = if op == "!=" { "<>" } else { op.as_str() };
                    // A text a function makes is compared as a text: it need be no symbol (`"pkg.a."`).
                    let made = |t: &Term| matches!(t, Term::Call(f, args) if self.call(f, args, bound, vars).is_ok_and(|(_, text)| text));
                    if made(a) || made(b) {
                        wh.push(format!("{} {op} {}", self.text(a, bound, vars)?, self.text(b, bound, vars)?));
                    } else {
                        wh.push(format!("{} {op} {}", self.expr(a, bound, dom_of(b), vars)?, self.expr(b, bound, dom_of(a), vars)?));
                    }
                }
                Lit::Atom { neg: true, rel, args } => {
                    let mut local: HashMap<String, String> = HashMap::new();
                    let mut conds = Vec::new();
                    for (j, a) in args.iter().enumerate() {
                        let col = format!("{pre}n{i}.c{j}");
                        match a {
                            Term::Var(v) => match bound.get(v).or(local.get(v)) {
                                Some(e) => conds.push(format!("{col} = {e}")),
                                None => {
                                    local.insert(v.clone(), col);
                                }
                            },
                            Term::Any => {}
                            _ => conds.push(format!("{col} = {}", self.konst(a, self.dom(rel, j))?)),
                        }
                    }
                    let w = if conds.is_empty() { String::new() } else { format!(" WHERE {}", conds.join(" AND ")) };
                    wh.push(format!("NOT EXISTS (SELECT 1 FROM {} AS {pre}n{i}{w})", tab(i, rel)));
                }
                _ => {}
            }
        }
        Ok((from, wh))
    }

    /// Rule `r` as a SELECT of its head's columns: each atom `i` read from `tab(i, rel)`, or, where `outer` names it,
    /// from that alias, which the caller's FROM holds (a recursive term's `LATERAL`).
    fn select(&self, r: &Rule, tab: &dyn Fn(usize, &str) -> String, outer: Option<(usize, &str)>) -> Res<String> {
        let vars = rule_doms(r, &self.plan.doms);
        let mut bound = HashMap::new();
        let (from, wh) = self.conj(&r.body, &vars, tab, outer, "", &mut bound).map_err(|e| format!("{e}: {}", r.text))?;
        // Postgres types a literal `integer`: a recursive CTE's columns must be one type in both its terms.
        let cast = |e: String| if self.d == Dialect::Postgres { format!("CAST({e} AS BIGINT)") } else { e };
        let head: Res<Vec<String>> = r.head.iter().enumerate().map(|(c, t)| Ok(format!("{} AS c{c}", cast(self.expr(t, &bound, self.dom(&r.rel, c), &vars)?)))).collect();
        let mut s = format!("SELECT DISTINCT {}", head.map_err(|e| format!("{e}: {}", r.text))?.join(", "));
        if !from.is_empty() {
            let _ = write!(s, " FROM {}", from.join(", "));
        }
        if !wh.is_empty() {
            let _ = write!(s, " WHERE {}", wh.join(" AND "));
        }
        Ok(s)
    }

    /// The rows of facts relation `rel`, as a SELECT.
    #[allow(dead_code)]
    fn facts(&self, rows: &[Vec<Term>]) -> Res<String> {
        let rows: Res<Vec<String>> = rows.iter().map(|r| Ok(format!("({})", r.iter().map(|t| self.konst(t, Dom::Name)).collect::<Res<Vec<_>>>()?.join(", ")))).collect();
        Ok(format!("VALUES {}", rows?.join(", ")))
    }
}

/// A cone's SQL for one engine: the statements made before it (each run as given, `Step`), the statement giving the
/// exits' rows (`SELECT x, c0, c1, ...`: `x` the exit's number), and the tables to drop after.
pub struct Sql {
    pub before: Vec<Step>,
    pub statement: String,
    pub width: usize,
}

#[derive(Debug)]
pub enum Step {
    Exec(String),
    /// Statements run again until each table named holds no row.
    Rounds { body: Vec<String>, until_empty: Vec<String> },
}

impl Plan {
    /// `materialize`: every component made before the statement, into its table (`--counts` reads them).
    pub fn sql(&self, d: Dialect, materialize: bool) -> Res<Sql> {
        let g = Gen { plan: self, d };
        let by_rel = |rel: &str| table(self, rel);
        let plain = |_: usize, rel: &str| by_rel(rel);
        let k = |rel: &str| self.arity[rel];
        let union = |sels: Vec<String>, rel: &str| if sels.is_empty() { format!("SELECT {} WHERE 1 = 0", (0..k(rel)).map(|c| format!("CAST(NULL AS BIGINT) AS c{c}")).collect::<Vec<_>>().join(", ")) } else { sels.join(" UNION ") };
        let mut before: Vec<Step> = Vec::new();
        let mut ctes: Vec<String> = Vec::new();
        let mut recursive = false;
        for c in &self.comps {
            let mut c = c.clone();
            c.before |= materialize;
            match c.kind {
                CompKind::Plain => {
                    let rel = &c.rels[0];
                    let sels: Res<Vec<String>> = self.rules[rel].iter().map(|r| g.select(r, &plain, None)).collect();
                    let body = union(sels?, rel);
                    if c.before {
                        before.push(Step::Exec(format!("CREATE TEMP TABLE {} AS {body}", by_rel(rel))));
                    } else {
                        ctes.push(format!("{}({}) AS ({body})", by_rel(rel), cols(k(rel), "")));
                    }
                }
                CompKind::Linear => {
                    let rel = &c.rels[0];
                    let me = by_rel(rel);
                    let selfs = |r: &Rule| atoms(r).find(|(_, neg, a, _)| !neg && a == rel).map(|(i, ..)| i);
                    let (rec, base): (Vec<&Rule>, Vec<&Rule>) = self.rules[rel].iter().partition(|r| selfs(r).is_some());
                    let base: Res<Vec<String>> = base.iter().map(|r| g.select(r, &plain, None)).collect();
                    let base = union(base?, rel);
                    let rec_sql = match d {
                        Dialect::Sqlite => {
                            let s: Res<Vec<String>> = rec.iter().map(|r| g.select(r, &plain, None)).collect();
                            s?.join(" UNION ")
                        }
                        Dialect::Postgres => {
                            // One reference to the relation, a lateral join of every recursive rule's (Postgres takes
                            // one).
                            let s: Res<Vec<String>> = rec.iter().map(|r| g.select(r, &plain, Some((selfs(r).unwrap(), "w")))).collect();
                            format!("SELECT l.* FROM {me} AS w CROSS JOIN LATERAL ({}) AS l", s?.join(" UNION "))
                        }
                    };
                    recursive = true;
                    let body = format!("{base} UNION {rec_sql}");
                    if c.before {
                        let w = if d == Dialect::Postgres { "WITH RECURSIVE" } else { "WITH" };
                        before.push(Step::Exec(format!("CREATE TEMP TABLE {me} AS {w} {me}({}) AS ({body}) SELECT * FROM {me}", cols(k(rel), ""))));
                    } else {
                        ctes.push(format!("{me}({}) AS ({body})", cols(k(rel), "")));
                    }
                }
                CompKind::Rounds => {
                    // Tables `r_` (all), `d_` (the last round's new), `n_` (this round's new), each indexed by its
                    // first column; the first round the rules reading none of the component, each later one each
                    // rule once per atom of the component, that atom read from `d_`.
                    let inside: HashSet<&str> = c.rels.iter().map(String::as_str).collect();
                    let named = |p: &str, rel: &str| format!("{p}{}", &by_rel(rel)[2..]);
                    let mut body = Vec::new();
                    for rel in &c.rels {
                        let cs = cols(k(rel), "");
                        let typed = (0..k(rel)).map(|i| format!("c{i} BIGINT")).collect::<Vec<_>>().join(", ");
                        for p in ["r_", "d_", "n_"] {
                            before.push(Step::Exec(format!("CREATE TEMP TABLE {} ({typed})", named(p, rel))));
                        }
                        before.push(Step::Exec(format!("CREATE INDEX {}_0 ON {} (c0)", named("i_", rel), named("r_", rel))));
                        let base: Res<Vec<String>> = self.rules[rel].iter().filter(|r| !atoms(r).any(|(_, _, a, _)| inside.contains(a))).map(|r| g.select(r, &plain, None)).collect();
                        let base = base?;
                        if !base.is_empty() {
                            before.push(Step::Exec(format!("INSERT INTO {} ({cs}) {}", named("r_", rel), base.join(" UNION "))));
                        }
                        before.push(Step::Exec(format!("INSERT INTO {} SELECT * FROM {}", named("d_", rel), named("r_", rel))));
                        for r in self.rules[rel].iter().filter(|r| atoms(r).any(|(_, neg, a, _)| !neg && inside.contains(a))) {
                            for (p, ..) in atoms(r).filter(|(_, neg, a, _)| !neg && inside.contains(a)) {
                                let tab = |i: usize, a: &str| if i == p { named("d_", a) } else { by_rel(a) };
                                let sel = g.select(r, &tab, None)?;
                                let fresh = (0..k(rel)).map(|i| format!("z.c{i} = q.c{i}")).collect::<Vec<_>>().join(" AND ");
                                body.push(format!("INSERT INTO {} ({cs}) SELECT {} FROM ({sel}) AS q WHERE NOT EXISTS (SELECT 1 FROM {} AS z WHERE {fresh})", named("n_", rel), cols(k(rel), "q."), named("r_", rel)));
                            }
                        }
                    }
                    for rel in &c.rels {
                        body.push(format!("DELETE FROM {}", named("d_", rel)));
                        body.push(format!("INSERT INTO {} SELECT DISTINCT * FROM {}", named("d_", rel), named("n_", rel)));
                        body.push(format!("DELETE FROM {}", named("n_", rel)));
                        body.push(format!("INSERT INTO {} SELECT * FROM {}", named("r_", rel), named("d_", rel)));
                    }
                    before.push(Step::Rounds { body, until_empty: c.rels.iter().map(|r| named("d_", r)).collect() });
                }
            }
        }
        let width = self.exits.iter().map(|e| k(e)).max().unwrap_or(0);
        let outs: Vec<String> = self
            .exits
            .iter()
            .enumerate()
            .map(|(x, e)| {
                // Postgres types a bare NULL as text, which no other exit's column matches.
                let null = if d == Dialect::Postgres { "CAST(NULL AS BIGINT)" } else { "NULL" };
                let pad = (k(e)..width).map(|c| format!(", {null} AS c{c}")).collect::<String>();
                format!("SELECT {x} AS x, {}{pad} FROM {}", cols(k(e), ""), by_rel(e))
            })
            .collect();
        let with = if ctes.is_empty() {
            String::new()
        } else {
            format!("{} {} ", if recursive { "WITH RECURSIVE" } else { "WITH" }, ctes.join(", "))
        };
        Ok(Sql { before, statement: format!("{with}{}", outs.join(" UNION ALL ")), width })
    }

    /// The facts' rows, as each base table's: loaded as the captured rows are.
    pub fn fact_rows(&self, cap: &Capture, p: usize) -> BTreeMap<String, Vec<Vec<i64>>> {
        let mut out = BTreeMap::new();
        for (rel, s) in &self.sources {
            if matches!(s, Source::Facts) {
                let rows = cap.programs[p].facts[rel].iter().map(|r| r.iter().enumerate().map(|(c, t)| match t {
                    Term::Str(s) => match self.doms.get(&(rel.clone(), c)).copied().unwrap_or(Dom::Name) {
                        Dom::Name => self.consts[s],
                        d => self.kinds.get(&(s.clone(), d)).copied().unwrap_or(-1),
                    },
                    Term::Int(i) => *i,
                    _ => i64::MIN,
                }).collect()).collect();
                out.insert(rel.clone(), rows);
            }
        }
        out
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Running.

/// The base tables a cone reads: each relation's rows, by its table, and `sym` (id, text).
pub type Bases = BTreeMap<String, (usize, Vec<Vec<i64>>)>;

/// Each symbol's splits as `cat` would have joined it (`Step::Split`): (`""`, w), and at each "." past its first
/// character; a part no symbol holds gets an id of its own, added to the symbols. A SQL engine has no such split: the
/// lab gives it the table made, its making not timed.
pub fn cat_splits(syms: &BTreeMap<i64, String>) -> (BTreeMap<i64, String>, Vec<Vec<i64>>) {
    let mut out = syms.clone();
    let mut ids: HashMap<String, i64> = syms.iter().map(|(i, s)| (s.clone(), *i)).collect();
    let mut next = syms.keys().next_back().copied().unwrap_or(0).max(1 << 40) + 1;
    let mut id = |s: &str, out: &mut BTreeMap<i64, String>| -> i64 {
        if let Some(&i) = ids.get(s) {
            return i;
        }
        next += 1;
        ids.insert(s.to_owned(), next);
        out.insert(next, s.to_owned());
        next
    };
    let mut rows = Vec::new();
    for (&w, s) in syms {
        rows.push(vec![w, id("", &mut out), w]);
        for (p, _) in s.match_indices('.').filter(|(p, _)| *p > 0) {
            rows.push(vec![w, id(&s[..p], &mut out), id(&s[p + 1..], &mut out)]);
        }
    }
    (out, rows)
}

/// Each text of the program's facts read as a path glob (`strings::path_glob`: globset, `*` within one part of a
/// path), its regex: (glob, regex) rows, each regex a symbol added. Postgres has no glob of the engine's; its regexes
/// read globset's (its `(?-u)` flag dropped: the texts are matched as text).
pub fn glob_regexes(cap: &Capture, p: usize, syms: &mut BTreeMap<i64, String>) -> Vec<Vec<i64>> {
    let mut ids: HashMap<String, i64> = syms.iter().map(|(i, s)| (s.clone(), *i)).collect();
    let mut next = syms.keys().next_back().copied().unwrap_or(0).max(1 << 41) + 1;
    let mut rows = Vec::new();
    let texts: BTreeSet<&String> = cap.programs[p].facts.values().flatten().flatten().filter_map(|t| if let Term::Str(s) = t { Some(s) } else { None }).collect();
    for g in texts {
        let (Some(&gid), Ok(glob)) = (cap.sym_ids.get(g), globset::GlobBuilder::new(g).literal_separator(true).build()) else { continue };
        let rx = glob.regex().trim_start_matches("(?-u)").to_owned();
        let id = *ids.entry(rx.clone()).or_insert_with(|| {
            next += 1;
            syms.insert(next, rx.clone());
            next
        });
        rows.push(vec![gid, id]);
    }
    rows
}

pub fn base_tables(cap: &Capture, p: usize, plan: &Plan) -> Bases {
    let mut out: Bases = plan.fact_rows(cap, p).into_iter().map(|(r, rows)| (table(plan, &r), (plan.arity[&r], rows))).collect();
    for (rel, s) in &plan.sources {
        if let Source::Rows(file) = s {
            // The file the plan named (a kept relation's is its store's, `kept`), a demand-keyed one's key dropped.
            let rows = match cap.file(file) {
                Some((_, rows)) if file.ends_with("_rr_dk") => Some(rows.into_iter().map(|r| r[1..].to_vec()).collect()),
                Some((_, rows)) if !file.starts_with("fn.") || cap.rows(rel, plan.arity[rel]).is_none() => Some(rows),
                _ => cap.rows(rel, plan.arity[rel]).map(|(_, rows)| rows),
            };
            if let Some(rows) = rows {
                out.insert(table(plan, rel), (plan.arity[rel], rows));
            }
        }
        if let Source::Empty = s {
            out.insert(table(plan, rel), (plan.arity[rel], Vec::new()));
        }
    }
    out
}

/// The rows the run made of each exit, as the statement gives them (`x`, then the columns, padded).
/// The rows to check: the run's, of the exits it kept; an exit it never held (the planner inlined it) is run, not
/// checked.
pub struct Want {
    pub rows: BTreeSet<Vec<Option<i64>>>,
    pub unchecked: Vec<String>,
    unchecked_x: BTreeSet<i64>,
}

pub fn expected(cap: &Capture, plan: &Plan, width: usize) -> Res<Want> {
    let mut out = Want { rows: BTreeSet::new(), unchecked: Vec::new(), unchecked_x: BTreeSet::new() };
    // The exits' rows are the program's own runs' (`made`), never a kin run's: those it read are an earlier stage's.
    if !plan.exits.iter().any(|e| cap.made(e)) {
        return Err(format!("the run kept no rows of its exits ({}): an earlier stage made them, or the run held none", plan.exits.join(" ")));
    }
    for (x, e) in plan.exits.iter().enumerate() {
        if !cap.made(e) {
            out.unchecked.push(e.clone());
            out.unchecked_x.insert(x as i64);
            continue;
        }
        let Some((file, mut rows)) = cap.rows(e, plan.arity[e]) else {
            out.unchecked.push(e.clone());
            out.unchecked_x.insert(x as i64);
            continue;
        };
        // The relation is its run's rows and its store's (`stored`), as the cone makes it.
        if !file.starts_with("main.")
            && cap.stored(e).is_some()
            && let Some((_, more)) = cap.rows(&format!("main.{e}"), plan.arity[e])
        {
            rows.extend(more);
        }
        for r in rows {
            let mut v = vec![Some(x as i64)];
            v.extend(r.into_iter().map(Some));
            v.resize(width + 1, None);
            out.rows.insert(v);
        }
    }
    if out.unchecked.len() == plan.exits.len() {
        return Err(format!("the run kept no rows of its exits ({})", out.unchecked.join(" ")));
    }
    Ok(out)
}

pub fn thread_cpu() -> f64 {
    let mut ts = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: a valid timespec to fill.
    unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut ts) };
    ts.tv_sec as f64 + ts.tv_nsec as f64 * 1e-9
}

pub struct Ran {
    pub engine: String,
    /// The first run's (a fresh connection's, its plans and catalog cold), best of the sessions: CPU, wall, in seconds.
    pub first: f64,
    pub first_wall: f64,
    /// The second run's (warm): CPU, wall, in seconds; the first's where one run was made.
    pub cpu: f64,
    pub wall: f64,
    /// Whether Postgres compiled any of the statement's expressions (its plan's `JIT`).
    pub jit: bool,
    pub rows: usize,
    pub wrong: Option<String>,
    pub plan: String,
    /// Each table `count` named, its rows after the first run.
    pub counts: Vec<(String, i64)>,
}

pub(crate) fn compare(got: &BTreeSet<Vec<Option<i64>>>, want: &Want) -> Option<String> {
    let checked: BTreeSet<Vec<Option<i64>>>;
    let got = if want.unchecked_x.is_empty() {
        got
    } else {
        checked = got.iter().filter(|r| !r[0].is_some_and(|x| want.unchecked_x.contains(&x))).cloned().collect();
        &checked
    };
    let want = &want.rows;
    if got == want {
        return None;
    }
    let missing = want.difference(got).count();
    let extra = got.difference(want).count();
    let eg = want.difference(got).next().or_else(|| got.difference(want).next());
    Some(format!("{missing} rows missing, {extra} extra (e.g. {eg:?})"))
}

/// The regex functions the engine's SQL has (`strings::register`'s): Rust's regexes, each compiled once.
fn regexes(db: &rusqlite::Connection) -> rusqlite::Result<()> {
    use rusqlite::functions::FunctionFlags;
    use std::sync::{Arc, Mutex};
    let cache: Arc<Mutex<HashMap<String, Option<regex::Regex>>>> = Arc::default();
    let flags = FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC;
    let re = move |p: &str| -> Option<regex::Regex> { cache.lock().unwrap().entry(p.to_owned()).or_insert_with(|| regex::Regex::new(p).ok()).clone() };
    let (r1, r2, r3, r4, r5) = (re.clone(), re.clone(), re.clone(), re.clone(), re);
    db.create_scalar_function(c"rx_find", 2, flags, move |ctx| {
        let (Some(s), Some(p)) = (ctx.get::<Option<String>>(0)?, ctx.get::<Option<String>>(1)?) else { return Ok(None) };
        Ok(r1(&p).map(|r| i64::from(r.is_match(&s))))
    })?;
    db.create_scalar_function(c"rx_count", 2, flags, move |ctx| {
        let (Some(s), Some(p)) = (ctx.get::<Option<String>>(0)?, ctx.get::<Option<String>>(1)?) else { return Ok(None) };
        Ok(r5(&p).map(|r| r.find_iter(&s).count() as i64))
    })?;
    db.create_scalar_function(c"rx_replace", 3, flags, move |ctx| {
        let (Some(s), Some(p), Some(w)) = (ctx.get::<Option<String>>(0)?, ctx.get::<Option<String>>(1)?, ctx.get::<Option<String>>(2)?) else { return Ok(None) };
        Ok(r2(&p).map(|r| r.replace_all(&s, w.as_str()).into_owned()))
    })?;
    db.create_scalar_function(c"rx_extract", 3, flags, move |ctx| {
        let (Some(s), Some(p), Some(g)) = (ctx.get::<Option<String>>(0)?, ctx.get::<Option<String>>(1)?, ctx.get::<Option<i64>>(2)?) else { return Ok(None) };
        Ok(r3(&p).and_then(|r| r.captures(&s)?.get(usize::try_from(g).ok()?).map(|m| m.as_str().to_owned())))
    })?;
    db.create_scalar_function(c"pkg_up", 2, flags, |ctx| {
        let (Some(q), Some(k)) = (ctx.get::<Option<String>>(0)?, ctx.get::<Option<i64>>(1)?) else { return Ok(None) };
        let parts: Vec<&str> = if q.is_empty() { Vec::new() } else { q.split('.').collect() };
        let keep = parts.len().saturating_sub(usize::try_from(k.max(0)).unwrap_or(usize::MAX));
        Ok(Some(parts[..keep].join(".")))
    })?;
    db.create_scalar_function(c"path_glob", 2, flags, |ctx| {
        let (Some(g), Some(p)) = (ctx.get::<Option<String>>(0)?, ctx.get::<Option<String>>(1)?) else { return Ok(None) };
        Ok(Some(i64::from(globset::GlobBuilder::new(&g).literal_separator(true).build().is_ok_and(|g| g.compile_matcher().is_match(&p)))))
    })?;
    db.create_scalar_function(c"rx_group", 3, flags, move |ctx| {
        let (Some(s), Some(p), Some(n)) = (ctx.get::<Option<String>>(0)?, ctx.get::<Option<String>>(1)?, ctx.get::<Option<String>>(2)?) else { return Ok(None) };
        Ok(r4(&p).and_then(|r| r.captures(&s)?.name(&n).map(|m| m.as_str().to_owned())))
    })?;
    // `@sha256`: the text's digest, lower hex (`strings::functions`).
    db.create_scalar_function(c"sha256", 1, flags, |ctx| {
        use sha2::Digest;
        let Some(s) = ctx.get::<Option<String>>(0)? else { return Ok(None) };
        Ok(Some(sha2::Sha256::digest(s.as_bytes()).iter().map(|b| format!("{b:02x}")).collect::<String>()))
    })
}

/// A Rust regex as Postgres reads it: its groups' names dropped.
pub(crate) fn pg_rx(pattern: &str) -> String {
    pg_group(pattern, "\u{0}").map_or_else(|| pg_group_text(pattern), |(p, _)| p)
}

fn pg_group_text(pattern: &str) -> String {
    let mut s = pattern.to_owned();
    for open in ["(?P<", "(?<"] {
        while let Some(at) = s.find(open) {
            let Some(end) = s[at..].find('>') else { break };
            if matches!(s.as_bytes().get(at + open.len()), Some(b'=' | b'!')) {
                break;
            }
            s.replace_range(at + 1..at + end + 1, "");
        }
    }
    s
}

/// A Rust regex's group `name` as Postgres reads it: the pattern with its groups' names dropped, and the group's
/// number (capturing groups counted by their open parentheses, as both number them).
pub(crate) fn pg_group(pattern: &str, name: &str) -> Option<(String, usize)> {
    let b = pattern.as_bytes();
    let (mut out, mut i, mut n, mut class, mut found) = (String::new(), 0, 0, false, None);
    while i < b.len() {
        let c = b[i];
        if c == b'\\' {
            out.push_str(&pattern[i..(i + 2).min(b.len())]);
            i += 2;
            continue;
        }
        if class {
            class = c != b']';
        } else if c == b'[' {
            class = true;
        } else if c == b'(' {
            let rest = &pattern[i + 1..];
            let named = rest.strip_prefix("?P<").or_else(|| rest.strip_prefix("?<")).filter(|r| !r.starts_with('=') && !r.starts_with('!'));
            if let Some(r) = named {
                n += 1;
                let end = r.find('>')?;
                if &r[..end] == name {
                    found = Some(n);
                }
                out.push('(');
                i += 1 + (rest.len() - r.len()) + end + 1;
                continue;
            }
            if !rest.starts_with('?') {
                n += 1;
            }
        }
        out.push(c as char);
        i += 1;
    }
    Some((out, found?))
}

pub fn run_sqlite(sql: &Sql, bases: &Bases, syms: &BTreeMap<i64, String>, want: &Want, repeat: usize, count: &[String], keep: Option<&Path>) -> Res<Ran> {
    let mut counts = Vec::new();
    let e = |x: rusqlite::Error| x.to_string();
    let db = rusqlite::Connection::open_in_memory().map_err(e)?;
    db.execute_batch("PRAGMA temp_store = MEMORY; PRAGMA cache_size = -1000000;").map_err(e)?;
    // A cone's many CTEs nest deeper than SQLite's default allows (1000).
    db.set_limit(rusqlite::limits::Limit::SQLITE_LIMIT_EXPR_DEPTH, 100_000).map_err(e)?;
    regexes(&db).map_err(e)?;
    db.execute_batch("CREATE TABLE sym (id INTEGER PRIMARY KEY, text TEXT); CREATE INDEX sym_text ON sym (text)").map_err(e)?;
    {
        let tx = db.unchecked_transaction().map_err(e)?;
        {
            let mut st = tx.prepare("INSERT INTO sym VALUES (?1, ?2)").map_err(e)?;
            for (id, t) in syms {
                st.execute(rusqlite::params![id, t]).map_err(e)?;
            }
        }
        for (t, (k, rows)) in bases {
            let k = *k;
            tx.execute_batch(&format!("CREATE TABLE {t} ({})", (0..k).map(|c| format!("c{c} INTEGER")).collect::<Vec<_>>().join(", "))).map_err(e)?;
            let mut st = tx.prepare(&format!("INSERT INTO {t} VALUES ({})", (1..=k).map(|c| format!("?{c}")).collect::<Vec<_>>().join(", "))).map_err(e)?;
            for r in rows {
                st.execute(rusqlite::params_from_iter(r.iter())).map_err(e)?;
            }
            for c in 0..k {
                tx.execute_batch(&format!("CREATE INDEX {t}_{c} ON {t} (c{c})")).map_err(e)?;
            }
        }
        tx.commit().map_err(e)?;
    }
    db.execute_batch("ANALYZE").map_err(e)?;
    let (mut first, mut best_cpu, mut best_wall, mut rows, mut wrong) = ((f64::MAX, f64::MAX), f64::MAX, f64::MAX, 0, None);
    // Kept, a run's tables are written as they stand: one run, no savepoint to roll them back.
    let repeat = if keep.is_some() { 1 } else { repeat.max(2) };
    for i in 0..repeat {
        if keep.is_none() {
            db.execute_batch("SAVEPOINT lab").map_err(e)?;
        }
        let (c0, w0) = (thread_cpu(), std::time::Instant::now());
        let mut got = BTreeSet::new();
        sqlite_steps(&db, sql, None)?;
        {
            let mut st = db.prepare(&sql.statement).map_err(|er| format!("{er}: {}", sql.statement))?;
            let mut q = st.query([]).map_err(e)?;
            while let Some(r) = q.next().map_err(e)? {
                got.insert((0..=sql.width).map(|c| r.get::<_, Option<i64>>(c).unwrap_or(None)).collect::<Vec<_>>());
            }
        }
        let (cpu, wall) = (thread_cpu() - c0, w0.elapsed().as_secs_f64());
        if i == 0 {
            if let Some(k) = keep {
                // Every table, the run's temporary ones too, copied into a database of its own.
                let _ = std::fs::remove_file(k);
                db.execute_batch(&format!("ATTACH {} AS kept", q(&k.display().to_string()))).map_err(e)?;
                let mut names: Vec<(String, String)> = Vec::new();
                for (schema, master) in [("main", "sqlite_master"), ("temp", "sqlite_temp_master")] {
                    let mut st = db.prepare(&format!("SELECT name FROM {master} WHERE type = 'table' AND name NOT LIKE 'sqlite_%'")).map_err(e)?;
                    let got: Vec<String> = st.query_map([], |r| r.get(0)).map_err(e)?.collect::<Result<_, _>>().map_err(e)?;
                    names.extend(got.into_iter().map(|n| (schema.to_owned(), n)));
                }
                for (schema, n) in names {
                    db.execute_batch(&format!("CREATE TABLE kept.{n} AS SELECT * FROM {schema}.{n}")).map_err(e)?;
                }
                db.execute_batch("DETACH kept").map_err(e)?;
            }
            for t in count {
                let n: i64 = db.query_row(&format!("SELECT count(*) FROM {t}"), [], |r| r.get(0)).unwrap_or(-1);
                counts.push((t.clone(), n));
            }
            first = (cpu, wall);
        } else {
            best_cpu = best_cpu.min(cpu);
            best_wall = best_wall.min(wall);
        }
        if keep.is_none() {
            db.execute_batch("ROLLBACK TO lab; RELEASE lab").map_err(e)?;
        }
        rows = got.len();
        wrong = compare(&got, want);
    }
    if best_cpu == f64::MAX {
        (best_cpu, best_wall) = first;
    }
    // The plans, in a pass of their own (untimed): each step's that makes a table, then the statement's.
    let mut plans = Vec::new();
    if keep.is_none() {
        db.execute_batch("SAVEPOINT lab").map_err(e)?;
        sqlite_steps(&db, sql, Some(&mut plans))?;
        plans.push(("out".to_owned(), sqlite_plan(&db, &sql.statement)?));
        db.execute_batch("ROLLBACK TO lab; RELEASE lab").map_err(e)?;
    }
    let plan = format!(
        "[{}]",
        plans
            .iter()
            .map(|(s, nodes)| format!("{{\"step\": {}, \"nodes\": [{}]}}", json_str(s), nodes.iter().map(|(id, parent, d)| format!("[{id}, {parent}, {}]", json_str(d))).collect::<Vec<_>>().join(", ")))
            .collect::<Vec<_>>()
            .join(",\n")
    );
    Ok(Ran { engine: "sqlite".into(), first: first.0, first_wall: first.1, cpu: best_cpu, wall: best_wall, jit: false, rows, wrong, plan, counts })
}

/// A string as JSON.
pub fn json_str(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(o, "\\u{:04x}", c as u32);
            }
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

/// SQLite's plan of `select` (`EXPLAIN QUERY PLAN`): its nodes, each (id, parent, detail).
fn sqlite_plan(db: &rusqlite::Connection, select: &str) -> Res<Vec<(i64, i64, String)>> {
    let e = |x: rusqlite::Error| x.to_string();
    let mut st = db.prepare(&format!("EXPLAIN QUERY PLAN {select}")).map_err(e)?;
    let mut q = st.query([]).map_err(e)?;
    let mut nodes = Vec::new();
    while let Some(r) = q.next().map_err(e)? {
        nodes.push((r.get::<_, i64>(0).unwrap_or(0), r.get::<_, i64>(1).unwrap_or(0), r.get::<_, String>(3).unwrap_or_default()));
    }
    Ok(nodes)
}

/// The steps of `sql` before its statement, run in order; with `plans`, each step's plan that makes a table, before it
/// runs.
pub type NameBounds = (u32, Option<i64>, Option<i64>);
type SqlitePlan = (String, Vec<(i64, i64, String)>);

fn sqlite_steps(db: &rusqlite::Connection, sql: &Sql, mut plans: Option<&mut Vec<SqlitePlan>>) -> Res<()> {
    let e = |x: rusqlite::Error| x.to_string();
    for s in &sql.before {
        match s {
            Step::Exec(x) => {
                let made = x.strip_prefix("CREATE TEMP TABLE ").and_then(|r| r.split_whitespace().next()).filter(|t| x.starts_with(&format!("CREATE TEMP TABLE {t} AS ")));
                if let (Some(t), Some(p)) = (made, plans.as_deref_mut()) {
                    p.push((t.to_owned(), sqlite_plan(db, &x[format!("CREATE TEMP TABLE {t} AS ").len()..])?));
                }
                db.execute_batch(x).map_err(|er| format!("{er}: {x}"))?;
                // A table a step makes, indexed and analyzed as made, as the base tables are (its time counted):
                // SQLite plans the steps after it by its indexes' statistics, and a temporary table has none.
                // Unanalyzed, `del_unbinds` read every identifier for each `child` row (72 s of golden cone 87's 77
                // s; 16 ms planned on statistics); analyzed but unindexed, its row count alone, `import_alias` took
                // every dotted name for each `module_text` row (422 s of the data_layer chunk's).
                if let Some(made) = made {
                    let k: i64 = db.query_row(&format!("SELECT count(*) FROM pragma_table_info('{made}')"), [], |r| r.get(0)).map_err(e)?;
                    for c in 0..k {
                        db.execute_batch(&format!("CREATE INDEX {made}_{c} ON {made} (c{c})")).map_err(e)?;
                    }
                    db.execute_batch(&format!("ANALYZE {made}")).map_err(e)?;
                }
            }
            Step::Rounds { body, until_empty } => loop {
                for x in body {
                    db.execute_batch(x).map_err(|er| format!("{er}: {x}"))?;
                }
                let mut empty = true;
                for t in until_empty {
                    let n: i64 = db.query_row(&format!("SELECT EXISTS (SELECT 1 FROM {t})"), [], |r| r.get(0)).map_err(e)?;
                    empty &= n == 0;
                }
                if empty {
                    break;
                }
            },
        }
    }
    Ok(())
}

/// Postgres, through `psql` on the server at `pg` (`SOCKETDIR:PORT`), database `db`: the bases loaded once
/// (`load_pg`), each run in a transaction rolled back, its statements timed by the server (`\timing`), the backend's
/// CPU read off `ps`.
pub struct Pg {
    pub host: String,
    pub port: String,
    pub db: String,
    pub work: PathBuf,
}

impl Pg {
    fn psql(&self, script: &str) -> Res<String> {
        let path = self.work.join("script.sql");
        std::fs::write(&path, script).map_err(|e| e.to_string())?;
        let out = std::process::Command::new("psql")
            .args(["-X", "-q", "-v", "ON_ERROR_STOP=1", "-h", &self.host, "-p", &self.port, "-d", &self.db, "-f"])
            .arg(&path)
            .output()
            .map_err(|e| format!("psql: {e}"))?;
        if !out.status.success() {
            // Its error, not the run marks and statistics logged before it.
            let err = String::from_utf8_lossy(&out.stderr);
            let at = err.find("ERROR:").unwrap_or(0);
            return Err(format!("psql: {}", err[at..].lines().take(3).collect::<Vec<_>>().join(" | ")));
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr))
    }

    pub fn load(&self, bases: &Bases, syms: &BTreeMap<i64, String>) -> Res<()> {
        std::fs::create_dir_all(&self.work).map_err(|e| e.to_string())?;
        let mut s = String::from("DROP SCHEMA IF EXISTS lab CASCADE; CREATE SCHEMA lab; SET search_path = lab;\n");
        let esc = |t: &str| t.replace('\0', "").replace('\\', "\\\\").replace('\t', "\\t").replace('\n', "\\n").replace('\r', "\\r");
        let symf = self.work.join("sym.tsv");
        std::fs::write(&symf, syms.iter().map(|(i, t)| format!("{i}\t{}\n", esc(t))).collect::<String>()).map_err(|e| e.to_string())?;
        let _ = writeln!(s, "CREATE TABLE sym (id BIGINT PRIMARY KEY, text TEXT);\n\\copy sym FROM '{}'\nCREATE INDEX sym_text ON sym USING hash (text);", symf.display());
        for (t, (k, rows)) in bases {
            let k = *k;
            let f = self.work.join(format!("{t}.tsv"));
            std::fs::write(&f, rows.iter().map(|r| r.iter().map(i64::to_string).collect::<Vec<_>>().join("\t") + "\n").collect::<String>()).map_err(|e| e.to_string())?;
            let _ = writeln!(s, "CREATE TABLE {t} ({});\n\\copy {t} FROM '{}'", (0..k).map(|c| format!("c{c} BIGINT")).collect::<Vec<_>>().join(", "), f.display());
            for c in 0..k {
                let _ = writeln!(s, "CREATE INDEX {t}_{c} ON {t} (c{c});");
            }
        }
        // Statistics as fine as the tables allow: a sample of up to 300,000 rows a table (target 1000), and each
        // table's columns' joint statistics (distinct counts, dependencies, common values), up to 8 columns.
        for (t, (k, _)) in bases {
            if (2..=8).contains(k) {
                let _ = writeln!(s, "CREATE STATISTICS {t}_st (ndistinct, dependencies, mcv) ON {} FROM {t};", (0..*k).map(|c| format!("c{c}")).collect::<Vec<_>>().join(", "));
            }
        }
        s.push_str("SET default_statistics_target = 1000;\nANALYZE;\n");
        self.psql(&s).map(|_| ())
    }

    /// The steps of `sql` before its statement, as a script; after each step that makes a table, an index on each of
    /// its columns and its statistics (`ANALYZE`), as the base tables have them. With `plans`, each such step run under
    /// `EXPLAIN (ANALYZE …, FORMAT JSON)` into a file of its own, named in `plans`.
    fn steps(&self, sql: &Sql, mut plans: Option<&mut Vec<(String, PathBuf)>>) -> String {
        let mut s = String::new();
        for st in &sql.before {
            match st {
                Step::Exec(x) => {
                    let made = x.strip_prefix("CREATE TEMP TABLE ").and_then(|r| r.split_whitespace().next()).filter(|t| x.starts_with(&format!("CREATE TEMP TABLE {t} AS ")));
                    match (made, plans.as_deref_mut()) {
                        (Some(t), Some(p)) => {
                            let f = self.work.join(format!("plan-{}.json", p.len()));
                            let _ = writeln!(s, "\\o {}\nEXPLAIN (ANALYZE, BUFFERS, SETTINGS, FORMAT JSON) {x};\n\\o", f.display());
                            p.push((t.to_owned(), f));
                        }
                        _ => {
                            let _ = writeln!(s, "{x};");
                        }
                    }
                    if let Some(t) = made {
                        let _ = writeln!(
                            s,
                            "DO $lab$ DECLARE c text; BEGIN FOR c IN SELECT attname FROM pg_attribute WHERE attrelid = '{t}'::regclass AND attnum > 0 AND NOT attisdropped LOOP EXECUTE format('CREATE INDEX ON {t} (%I)', c); END LOOP; END $lab$;\nANALYZE {t};"
                        );
                    }
                }
                Step::Rounds { body, until_empty } => {
                    let exec: String = body.iter().map(|x| format!("EXECUTE {};", q(x))).collect::<Vec<_>>().join(" ");
                    let cond = until_empty.iter().map(|t| format!("NOT EXISTS (SELECT 1 FROM {t})")).collect::<Vec<_>>().join(" AND ");
                    let _ = writeln!(s, "DO $lab$ BEGIN LOOP {exec} EXIT WHEN {cond}; END LOOP; END $lab$;");
                }
            }
        }
        s
    }

    /// Cone `sql` under `settings`, in `repeat` sessions of two runs each: a fresh backend's first (its catalog
    /// caches, plans and JIT code cold) and the same backend's second, each the best of the sessions. CPU (user +
    /// system) and wall as the server counts them, statement by statement (`log_statement_stats`, sent to the client):
    /// the backend may be in a container no `ps` here sees. The plans: each step's that makes a table and the
    /// statement's, `EXPLAIN (ANALYZE, BUFFERS, SETTINGS, FORMAT JSON)`, as `[{"step": …, "plan": …}]`.
    pub fn run(&self, engine: &str, settings: &str, sql: &Sql, want: &Want, repeat: usize) -> Res<Ran> {
        let out = self.work.join("out.tsv");
        // A statement past 300 s is cancelled: the cone reads as failed, "statement timeout", not as a time.
        let head = format!("SET search_path = lab; SET client_min_messages = log; SET statement_timeout = '300s';\n{settings}\n");
        let body = self.steps(sql, None);
        let timed = |k: usize| {
            format!(
                "BEGIN;\nDO $lab$ BEGIN RAISE LOG 'lab run {k}'; END $lab$;\nSET log_statement_stats = on;\n{body}CREATE TEMP TABLE lab_out AS {};\nSET log_statement_stats = off;\n\\copy lab_out TO '{}'\nROLLBACK;\n",
                sql.statement,
                out.display()
            )
        };
        let (mut first, mut second) = ((f64::MAX, f64::MAX), (f64::MAX, f64::MAX));
        let (mut rows, mut wrong) = (0, None);
        for _ in 0..repeat.max(1) {
            let text = self.psql(&format!("{head}{}{}", timed(1), timed(2)))?;
            let runs = statement_stats(&text);
            let [one, two] = runs.as_slice() else {
                return Err(format!("psql: {} runs' statistics, not 2: {}", runs.len(), text.chars().take(400).collect::<String>()));
            };
            first = (first.0.min(one.0), first.1.min(one.1));
            second = (second.0.min(two.0), second.1.min(two.1));
            let got: BTreeSet<Vec<Option<i64>>> = std::fs::read_to_string(&out)
                .map_err(|e| e.to_string())?
                .lines()
                .map(|l| l.split('\t').map(|v| if v == "\\N" { None } else { v.parse().ok() }).collect())
                .collect();
            rows = got.len();
            wrong = compare(&got, want);
        }
        let mut files = Vec::new();
        let mut s = format!("{head}\\pset format unaligned\n\\pset tuples_only on\nBEGIN;\n");
        s.push_str(&self.steps(sql, Some(&mut files)));
        let f = self.work.join("plan-out.json");
        let _ = writeln!(s, "\\o {}\nEXPLAIN (ANALYZE, BUFFERS, SETTINGS, FORMAT JSON) {};\n\\o\nROLLBACK;", f.display(), sql.statement);
        files.push(("out".to_owned(), f));
        self.psql(&s)?;
        let mut parts = Vec::new();
        let mut jit = false;
        for (step, f) in &files {
            let text = std::fs::read_to_string(f).map_err(|e| format!("{}: {e}", f.display()))?;
            jit |= text.contains("\"JIT\":");
            parts.push(format!("{{\"step\": {}, \"plan\": {}}}", json_str(step), text.trim()));
        }
        let plan = format!("[{}]", parts.join(",\n"));
        Ok(Ran { engine: engine.into(), first: first.0, first_wall: first.1, cpu: second.0, wall: second.1, jit, rows, wrong, plan, counts: Vec::new() })
    }
}

/// Each timed run's CPU (user + system) and wall, in seconds, from a session's messages: the statements' statistics
/// (`log_statement_stats`) after each `lab run K` mark, summed.
fn statement_stats(text: &str) -> Vec<(f64, f64)> {
    let mut runs: Vec<(f64, f64)> = Vec::new();
    for l in text.lines() {
        if l.contains("LOG:  lab run ") {
            runs.push((0.0, 0.0));
        } else if let Some(r) = runs.last_mut()
            && l.contains(" s user, ")
            && l.contains(" s elapsed")
            && !l.contains("total]")
        {
            // "!\t0.000040 s user, 0.000010 s system, 0.000049 s elapsed"
            let n: Vec<f64> = l.trim_start_matches(['!', '\t', ' ']).split(',').filter_map(|p| p.split_whitespace().next()?.parse().ok()).collect();
            if let [u, s, w] = n.as_slice() {
                r.0 += u + s;
                r.1 += w;
            }
        }
    }
    runs
}
