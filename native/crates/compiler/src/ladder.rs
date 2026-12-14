//! The checks of a Bitlex grammar against the reference (the engine's tests and this crate's use them): JSON's
//! grammars (`json_parser/`: `json-rfc`, `jsonc`, the token loop's `json` and `json-simdjson`), and any other grammar
//! given (`.rr`'s, Kotlin's, the C directives'). Each is parsed by its Bitlex file alone, with no Rust between the
//! bytes and the nodes.
//!
//! No grammar's test code knows its language: the documents are drawn from the grammar's own tree grammar, its
//! tokens' keywords and checks, and then mutated a byte at a time.
//!
//! For each grammar and document, the same nodes (or the same refusal, where the file goes to
//! tree-sitter) from:
//!
//! 1. the reference: the evaluator and tree parser of `tools/bitlex`, which run Bitlex without
//!    the compiler;
//! 2. the interpreters: tier 1's block program, then tier 2's words;
//! 3. the compiled path, `native_cpu_stream::Parser`: one Cranelift function per tier, tier 2
//!    reading tier 1's buffers as written.
//!
//! Tier 1 on Cranelift and on Metal (generated MSL) equals its interpreter bit for bit. And each
//! grammar has the shape the compiler promises: tier 1's body has no branch but the loop's and the
//! extracts' flattening (it is branchless per block), and tier 2 has one loop, over the tokens
//! (and one over 64-byte blocks inside each `check`); neither calls anything.


use crate::native_cpu_shape::Step;
use crate::native_ir::Structure;
use crate::program::Words;
use ::bitlex::syntax::{Gram, Stmt, parse};
use std::collections::HashMap;

/// The cost of a sentence that cannot be derived: a refusal, or a rule with none.
const FAR: usize = 1 << 20;

/// A seeded xorshift: the corpus is the same on every run.
pub struct Rng(pub u64);

impl Rng {
    pub fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }

    pub fn pick<'a, T>(&mut self, xs: &'a [T]) -> &'a T {
        &xs[self.below(xs.len() as u64) as usize]
    }
}

/// Ids by name, for a corpus grammar: each kind or field is numbered at its first use, from 1,
/// kinds and fields apart.
#[derive(Default)]
pub struct Ids(pub std::cell::RefCell<HashMap<String, u16>>);

impl Ids {
    /// A kind's id, or a field's (`field NAME`). Fields are numbered apart from kinds, from 1, as
    /// a grammar's are: a tape keeps a field in 6 bits (`rerail_tape_format::FIELD_LIMIT`), and
    /// one count over both would pass it in a step with many kinds.
    pub fn of(&self, name: &str) -> u16 {
        let mut m = self.0.borrow_mut();
        if let Some(&n) = m.get(name) {
            return n;
        }
        let field = name.starts_with("field ");
        let n = m.keys().filter(|k| k.starts_with("field ") == field).count() as u16 + 1;
        assert!(!field || usize::from(n) < rerail_tape_format::FIELD_LIMIT, "a field past the tape's field bits: {name}");
        m.insert(name.to_owned(), n);
        n
    }

    /// The names by id: the kinds', then the fields' (without `field `).
    pub fn names(&self) -> (HashMap<u16, String>, HashMap<u16, String>) {
        let (mut kinds, mut fields) = (HashMap::new(), HashMap::new());
        for (n, &i) in self.0.borrow().iter() {
            match n.strip_prefix("field ") {
                Some(f) => fields.insert(i, f.to_owned()),
                None => kinds.insert(i, n.clone()),
            };
        }
        (kinds, fields)
    }
}

/// JSON's grammars' directory (`json_parser/`, beside this crate), found as the program runs: above the program,
/// `CARGO_MANIFEST_DIR` or the working directory. Not written into the build (decision 0224): with its checkout's path
/// in, this crate and every crate above it were a different crate in every checkout, for every profile.
pub fn dir() -> String {
    let crates = std::path::Path::new(file!()).ancestors().nth(3).expect("crates/compiler/src/ladder.rs");
    let json = crates.join("json_parser");
    let starts = [std::env::current_exe().ok(), std::env::var_os("CARGO_MANIFEST_DIR").map(Into::into), std::env::current_dir().ok()];
    starts
        .into_iter()
        .flatten()
        .find_map(|start| start.ancestors().map(|a| a.join(&json)).find(|d| d.is_dir()))
        .unwrap_or_else(|| panic!("no directory above the program, CARGO_MANIFEST_DIR or the working directory holds {}", json.display()))
        .to_string_lossy()
        .into_owned()
}

/// A grammar whose gap mark (`semi`) is read from the blank run before each token, with two
/// comment kinds as extras (`ladder_tests::a_gap_mark_read_from_the_blanks`): each extra keeps
/// the blank marks of its own gap (`Records::extra`). The Metal tests run it too.
pub const BLANKS_STEP: &str = r#"lexer t
class ws        = ' ' '\n'
class lf        = '\n'
class slash     = '/'
class star      = '*'
class dq        = '"'
class word      = 'a'..'z'
class punct     = '(' ')' ';'
mask line_open  = slash & next(slash)
mask block_open = slash & next(star)
mask block_end  = slash & prev(star)
regions hidden {
  line  = line_open .. lf outside
  block = block_open .. block_end
  str   = dq .. dq
}
mask code       = ~hidden & ~o_line & ~o_block & ~o_str
mask last_byte  = ~next(~empty)
error "a comment or a string open at the end of the file" by tokens when (f_block | f_str) & last_byte
mask w          = code & word
mask name       = fill(w, ~w)
error "a byte no token takes" by tokens when code & ~ws & ~name & ~punct
token line_comment = start slash & o_line read line
token multiline_comment = start slash & o_block read block
token string    = start o_str read str
token simple_identifier = start name & ~prev(name) run word
token punct     = start code & punct
keywords simple_identifier { "k" }
keywords punct { "(" ")" ";" } required
skip ws
mark semi       = lf & code unless after ";", end, ends
tree t {
  node source_file whole = (statement (semi | ';'))*
  choice statement nested = call | simple_identifier | string
  node call             = 'k' '(' [simple_identifier | string] ')'
  hidden semi
  extra line_comment multiline_comment
}
"#;

/// A text of `BLANKS_STEP` whose comments lie after a line break, one after another too, and
/// on their token's line: semi's bits of its records are 0, 0, 1, 1, 0, 1.
pub const BLANKS_TEXT: &[u8] = b"a // x\n// y\n/* z */ /* w */\nb\n";

/// JSON's two reference forms, by name: `json-rfc` (RFC 8259, as simdjson accepts it) and `jsonc` (with comments, as
/// tree-sitter-json parses it). The token loop's forms in `dir()` (`json`, `json-simdjson`) have their own shape and are
/// checked by `rerail_parser_tests::json`.
pub fn grammars() -> Vec<(String, String)> {
    grammars_in(&dir()).into_iter().filter(|(n, _)| n == "json-rfc" || n == "jsonc").collect()
}

/// The grammars in `dir`, by name: its `.bitlex` files.
pub fn grammars_in(dir: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = std::fs::read_dir(dir)
        .expect("the grammars' directory")
        .map(|e| e.expect("an entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "bitlex"))
        .map(|p| (p.file_stem().unwrap().to_string_lossy().into_owned(), std::fs::read_to_string(&p).expect("reads")))
        .collect();
    out.sort();
    // `RERAIL_LADDER`: only the grammars whose names hold it.
    let only = std::env::var("RERAIL_LADDER").ok();
    out.retain(|(n, _)| only.as_deref().is_none_or(|o| n.contains(o)));
    out
}

/// A step's seed, from its name: the same documents whichever steps run.
pub fn seed(name: &str) -> u64 {
    name.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3))
}

/// What a step's documents are drawn from: its tree rules, and its tokens' keywords and checks.
pub struct Lang {
    pub rules: HashMap<String, Gram>,
    pub root: String,
    /// A keyword's kind to its bytes (a keyword without `->` is its own kind).
    pub keywords: HashMap<String, Vec<Vec<u8>>>,
    pub checks: HashMap<String, Gram>,
    pub classes: HashMap<String, Vec<(u32, u32)>>,
    /// The fewest tokens each rule can match, for a document's last level.
    pub least: HashMap<String, usize>,
    /// Kinds that may come between any two tokens (`extra`).
    pub extras: Vec<String>,
    /// Sample texts of token kinds, from the ladder (`check_ladder`): drawn before any other.
    pub samples: HashMap<String, Vec<Vec<u8>>>,
    /// The marks' kinds (`mark K = E`): line breaks, here; a sentence writes one as a `\n`.
    pub marks: Vec<String>,
}

impl Lang {
    pub fn of(stmts: &[Stmt]) -> Lang {
        let (mut rules, mut order, mut keywords, mut checks, mut classes) = (HashMap::new(), Vec::new(), HashMap::new(), HashMap::new(), HashMap::new());
        let mut extras = Vec::new();
        let mut marks = Vec::new();
        for s in stmts {
            match s {
                Stmt::Mark { kind, .. } | Stmt::TokenMark { kind, .. } => marks.push(kind.clone()),
                Stmt::Class(n, r) => {
                    classes.insert(n.clone(), r.clone());
                }
                Stmt::Keywords { kind, words, .. } => {
                    for (w, to) in words {
                        let _ = kind;
                        let k = to.clone().unwrap_or_else(|| String::from_utf8_lossy(w).into_owned());
                        keywords.entry(k).or_insert_with(Vec::new).push(w.clone());
                    }
                }
                Stmt::Tree { body, .. } => {
                    for b in body {
                        match b {
                            Stmt::Node { kind, body, .. } | Stmt::Choice { name: kind, body, .. } => {
                                order.push(kind.clone());
                                rules.insert(kind.clone(), body.clone());
                            }
                            Stmt::Check { kind, body } => {
                                checks.insert(kind.clone(), body.clone());
                            }
                            Stmt::Extra(kinds) => extras.extend(kinds.iter().cloned()),
                            _ => {}
                        }
                    }
                }
                Stmt::Check { kind, body } => {
                    checks.insert(kind.clone(), body.clone());
                }
                _ => {}
            }
        }
        let mut lang = Lang { rules, root: order[0].clone(), keywords, checks, classes, least: HashMap::new(), extras, samples: HashMap::new(), marks };
        // The fewest tokens of each rule: a fixpoint from "unreachable".
        for _ in 0..32 {
            for name in &order {
                let n = lang.cost(&lang.rules[name]);
                lang.least.insert(name.clone(), n);
            }
        }
        lang
    }

    fn cost(&self, g: &Gram) -> usize {
        match g {
            Gram::Lit(_) => 1,
            Gram::Sym(s) => match self.rules.get(s) {
                Some(_) => self.least.get(s).copied().unwrap_or(FAR),
                None => 1,
            },
            Gram::Seq(gs) => gs.iter().map(|g| self.cost(g)).fold(0, |a, b| (a + b).min(FAR)),
            Gram::Alt(gs) => gs.iter().map(|g| self.cost(g)).min().unwrap_or(FAR),
            Gram::Opt(_) | Gram::Star(_) => 0,
            Gram::Plus(g) | Gram::Field(_, g) | Gram::Retag(_, g) | Gram::Inner { body: g, .. } | Gram::Merge(_, g) | Gram::As(_, g) | Gram::Flag { body: g, .. } | Gram::Unless { body: g, .. } => self.cost(g),
            Gram::Wrap { body, .. } | Gram::Relabel { body, .. } | Gram::Fold { body, .. } | Gram::Reread { body, .. } => self.cost(body),
            Gram::Balanced { .. } => 2,
            Gram::Any(_) => 1,
            Gram::Leaf { rule, .. } => self.cost(&Gram::Sym(rule.clone())),
        }
    }

    /// A random sentence of `g`: its tokens' bytes, in order.
    fn derive(&self, rng: &mut Rng, rep: &Gram, depth: u32, out: &mut Vec<Vec<u8>>) {
        let deep = depth == 0;
        match rep {
            Gram::Lit(k) => out.push(self.keyword(rng, k)),
            Gram::Sym(s) => match self.rules.get(s) {
                Some(r) => self.derive(rng, r, depth.saturating_sub(1), out),
                None => out.push(self.token(rng, s)),
            },
            Gram::Seq(gs) => gs.iter().for_each(|g| self.derive(rng, g, depth, out)),
            // An arm that refuses (`refused`, no arms) derives no sentence: the others are picked from.
            Gram::Alt(gs) => {
                let arms: Vec<&Gram> = gs.iter().filter(|g| self.cost(g) < FAR).collect();
                let Some(&least) = arms.iter().min_by_key(|g| self.cost(g)) else { return };
                let g = if deep { least } else { *rng.pick(&arms) };
                self.derive(rng, g, depth, out)
            }
            Gram::Opt(g) => {
                if !deep && rng.below(2) == 0 {
                    self.derive(rng, g, depth, out)
                }
            }
            Gram::Star(g) | Gram::Plus(g) => {
                let plus = u64::from(matches!(rep, Gram::Plus(_)));
                let n = if deep { plus } else { plus + rng.below(4) };
                for _ in 0..n {
                    self.derive(rng, g, depth, out)
                }
            }
            Gram::Field(_, g) | Gram::Retag(_, g) | Gram::Inner { body: g, .. } | Gram::Merge(_, g) | Gram::As(_, g) | Gram::Flag { body: g, .. } | Gram::Unless { body: g, .. } => self.derive(rng, g, depth, out),
            Gram::Wrap { body, .. } | Gram::Relabel { body, .. } | Gram::Fold { body, .. } | Gram::Reread { body, .. } => self.derive(rng, body, depth, out),
            // A word: a token of most kinds.
            Gram::Any(_) => out.push(self.token(rng, "identifier")),
            // The tokens of a sentence of its rule.
            Gram::Leaf { rule, .. } => self.derive(rng, &Gram::Sym(rule.clone()), depth, out),
            // The opener, maybe a few tokens and a nested pair, the closer.
            Gram::Balanced { open, close, .. } => {
                out.push(self.keyword(rng, open));
                if !deep {
                    for _ in 0..rng.below(3) {
                        out.push(self.token(rng, "identifier"));
                    }
                    if rng.below(3) == 0 {
                        self.derive(rng, rep, depth.saturating_sub(1), out);
                    }
                }
                out.push(self.keyword(rng, close));
            }
        }
    }

    /// A literal's bytes: its keyword's, or the literal itself (`'['`, `'"'`).
    fn keyword(&self, rng: &mut Rng, k: &str) -> Vec<u8> {
        match self.keywords.get(k) {
            Some(ws) => rng.pick(ws).clone(),
            None => k.as_bytes().to_vec(),
        }
    }

    /// A token of kind `k`: one its check accepts, one of its keywords, or text.
    fn token(&self, rng: &mut Rng, k: &str) -> Vec<u8> {
        let long = rng.below(12) == 0;
        if self.marks.iter().any(|m| m == k) {
            return b"\n".to_vec();
        }
        if let Some(s) = self.samples.get(k) {
            return rng.pick(s).clone();
        }
        if let Some(c) = self.checks.get(k) {
            let mut out = Vec::new();
            self.bytes(rng, c, long, &mut out);
            return out;
        }
        if let Some(ws) = self.keywords.get(k) {
            return rng.pick(ws).clone();
        }
        // An extra (a comment): line and block comments, with bytes that look like other tokens.
        if self.extras.iter().any(|e| e == k) {
            let samples = comments(k);
            let (clean, odd) = samples.split_at(samples.len() - 4);
            let text = if rng.below(8) == 0 { rng.pick(odd).0 } else { rng.pick(clean).0 };
            return text.as_bytes().to_vec();
        }
        let n = if long { 60 + rng.below(100) } else { 1 + rng.below(6) };
        (0..n).flat_map(|_| rng.pick(&["a", "Z", "0", " ", "_", ".", "-", "é", "<", ";", "(", "{"]).as_bytes().to_vec()).collect()
    }

    /// Bytes a check's grammar matches: each class name a byte of the class.
    fn bytes(&self, rng: &mut Rng, g: &Gram, long: bool, out: &mut Vec<u8>) {
        match g {
            Gram::Lit(s) => out.extend(s.as_bytes()),
            Gram::Sym(c) => {
                let ranges = &self.classes[c];
                let (a, b) = *rng.pick(ranges);
                out.push((a + rng.below(u64::from(b - a + 1)) as u32) as u8);
            }
            Gram::Seq(gs) => gs.iter().for_each(|g| self.bytes(rng, g, long, out)),
            Gram::Alt(gs) => {
                let g = rng.pick(gs);
                self.bytes(rng, g, long, out)
            }
            Gram::Opt(g) => {
                if rng.below(2) == 0 {
                    self.bytes(rng, g, long, out)
                }
            }
            Gram::Star(r) | Gram::Plus(r) => {
                let plus = u64::from(matches!(g, Gram::Plus(_)));
                let n = plus + if long { 60 + rng.below(100) } else { rng.below(4) };
                let g = r;
                for _ in 0..n {
                    self.bytes(rng, g, long, out)
                }
            }
            Gram::Field(_, g) | Gram::Retag(_, g) | Gram::Inner { body: g, .. } | Gram::Merge(_, g) | Gram::As(_, g) | Gram::Flag { body: g, .. } | Gram::Unless { body: g, .. } => self.bytes(rng, g, long, out),
            Gram::Wrap { body, .. } | Gram::Relabel { body, .. } | Gram::Fold { body, .. } | Gram::Reread { body, .. } => self.bytes(rng, body, long, out),
            Gram::Balanced { .. } | Gram::Any(_) | Gram::Leaf { .. } => {}
        }
    }
}

/// Comment samples by the extra's kind, and whether each runs to the end of its line. The last
/// four of each hold what the lexers send to tree-sitter: the text quote, or one kind's opener
/// in the other.
const COMMENTS: [(&str, [(&str, bool); 13]); 2] = [
    (
        "commentaire",
        [
            ("-- c", true),
            ("--", true),
            ("-- a; (1) x", true),
            ("{- c -}", false),
            ("{--}", false),
            ("{---}", false),
            ("{- a - b } c -}", false),
            ("{- ( -}", false),
            ("{-\n\n-}", false),
            ("-- #x", true),
            ("{- # -}", false),
            ("{- -- -}", false),
            ("-- {- x", true),
        ],
    ),
    (
        "comment",
        [
            ("// c", true),
            ("//", true),
            ("// a, [1] é\r", true),
            ("/* c */", false),
            ("/**/", false),
            ("/***/", false),
            ("/* a * b / c */", false),
            ("/* [ */", false),
            ("/*\n\n*/", false),
            ("// \"x", true),
            ("/* \" */", false),
            ("/* // */", false),
            ("// /* x", true),
        ],
    ),
];

pub fn comments(kind: &str) -> &'static [(&'static str, bool); 13] {
    &COMMENTS.iter().find(|c| c.0 == kind).unwrap_or_else(|| panic!("no comment samples for `{kind}`")).1
}

/// A step's documents: sentences of its grammar with random white space between tokens (and a
/// space where two would run together), then each with one byte changed, dropped or doubled, and
/// the empty file and one space. With how many come before the mutations.
pub fn documents(lang: &Lang, seed: u64, accepts: &dyn Fn(&[u8]) -> bool) -> (Vec<Vec<u8>>, usize) {
    documents_with(lang, seed, accepts, b"<>();=#^ \nav9~,eE-{}")
}

/// `documents`, with the bytes a mutation writes drawn from `alphabet`.
pub fn documents_with(lang: &Lang, seed: u64, accepts: &dyn Fn(&[u8]) -> bool, alphabet: &[u8]) -> (Vec<Vec<u8>>, usize) {
    let mut rng = Rng(0x1add_e700 ^ seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    let mut out: Vec<Vec<u8>> = vec![Vec::new(), b" ".to_vec()];
    let root = Gram::Sym(lang.root.clone());
    let (mut accepted, mut rejected) = (0, 0);
    for _ in 0..600 {
        if accepted >= 80 {
            break;
        }
        let mut tokens = Vec::new();
        let depth = 1 + rng.below(5) as u32;
        lang.derive(&mut rng, &root, depth, &mut tokens);
        let mut doc: Vec<u8> = Vec::new();
        let mut tokens: Vec<Vec<u8>> = tokens;
        // The extras, between tokens and at either end.
        if !lang.extras.is_empty() {
            let mut with = Vec::new();
            for t in tokens.drain(..).chain([Vec::new()]) {
                while rng.below(3) == 0 {
                    let e = lang.token(&mut rng, &lang.extras[0]);
                    with.push(e);
                }
                if !t.is_empty() {
                    with.push(t);
                }
            }
            tokens = with;
        }
        let mut line = false;
        for t in tokens {
            // A line comment ends at the line's end.
            // With marks, a line break is the grammar's: only a mark's sentence writes one.
            let spaces: &[&str] = if lang.marks.is_empty() { &["", "", " ", "\n", " \t "] } else { &["", "", " ", " \t "] };
            let space = if line { "\n" } else { *rng.pick(spaces) };
            // A line comment: a sample of the extras' table that runs to its line's end, or a
            // ladder's sample (`check_ladder`) that begins as one.
            line = lang.extras.iter().any(|k| {
                let opens = [&b"//"[..], b"--", b"#"].iter().any(|o| t.starts_with(o)) && !t.contains(&b'\n');
                (lang.samples.contains_key(k) && lang.samples[k].contains(&t) && opens) || COMMENTS.iter().any(|(n, s)| n == k && s.iter().any(|(c, l)| *l && c.as_bytes() == &t[..]))
            });
            let joins = doc.last().is_some_and(u8::is_ascii_alphanumeric) && t.first().is_some_and(u8::is_ascii_alphanumeric);
            doc.extend(if joins && space.is_empty() { " " } else { space }.as_bytes());
            doc.extend(t);
        }
        doc.extend(if line { "\n" } else { *rng.pick(&["", "\n", " "]) }.as_bytes());
        let _ = &lang.marks;
        // Sentences the reference accepts, and some it does not (a sample token its lexer
        // refuses, say): the mutations below make many more of those.
        if accepts(&doc) {
            accepted += 1;
        } else if rejected < 20 {
            rejected += 1;
        } else {
            continue;
        }
        out.push(doc);
    }
    let valid = out.len();
    for i in 2..valid {
        let mut d = out[i].clone();
        if d.is_empty() {
            continue;
        }
        let at = rng.below(d.len() as u64) as usize;
        match rng.below(3) {
            0 => d[at] = *rng.pick(alphabet),
            1 => {
                d.remove(at);
            }
            _ => d.insert(at, d[at]),
        }
        out.push(d);
    }
    (out, valid)
}

/// Nodes as ids: kind, field, supertypes (sorted), start, end, size.
pub type IdNode = (u16, u16, Vec<u16>, usize, usize, usize);

pub fn as_ids(nodes: Vec<crate::stream::Node>) -> Vec<IdNode> {
    nodes
        .into_iter()
        .map(|n| {
            let mut supers = n.supers;
            supers.sort_unstable();
            (n.kind, n.field, supers, n.start as usize, n.end as usize, n.size as usize)
        })
        .collect()
}

/// A step compiled: its program, tier 1 and tier 2 on Cranelift, and its kinds' names by id.
pub struct Compiled {
    pub stmts: Vec<Stmt>,
    pub ids: Ids,
    pub program: Words,
    pub native: Structure,
    pub parser: crate::native_cpu_stream::Parser,
    /// The program's text, as the assembler read it.
    pub text: String,
    /// Tier 2's state machine as text (`grammar::text`).
    pub machine: String,
}

/// The compiled parser's nodes of `bytes`: the interpreter's, where the compiled tape is the one they make
/// (`Parser::against`); else why not (a refusal, at its word, or a tape that differs).
pub fn compiled_nodes(c: &Compiled, bytes: &[u8]) -> Result<Vec<crate::stream::Node>, String> {
    let interp = crate::stream::run(&c.program, bytes, &c.program.block_programs[0].run(bytes));
    match c.parser.against(bytes, interp.clone()) {
        (Ok(got), Ok(want)) if got == want => Ok(interp.expect("the interpreter's nodes")),
        (Err(a), Err(b)) if a == b => Err(format!("refused at word {a}")),
        (got, want) => Err(format!("the compiled tape is not the interpreter's: {:?} against {:?}", got.map(|t| t.len()), want.map(|t| t.len()))),
    }
}

/// A language of the codes of the nodes `program`'s interpreter makes of `files` (`stream::lang_of`): what a test
/// numbers a grammar's tapes in where the grammar has no table of its own.
pub fn lang_over(program: &Words, files: &[&[u8]]) -> rerail_tape_format::f16::Lang {
    let nodes: Vec<crate::stream::Node> = files.iter().flat_map(|f| crate::stream::run(program, f, &program.block_programs[0].run(f)).unwrap_or_default()).collect();
    crate::stream::lang_of(&nodes, &program.readings.extras)
}

/// What a measurement of tier 2 writes with (a test's): a writer kept from one document to the next, and a language
/// with its numbers by a parser's tier 2's keys, and the lines' terminators.
pub struct Writing<'a> {
    pub w: rerail_tape_format::f16::Writer,
    pub lang: &'a rerail_tape_format::f16::Lang,
    pub numbers: crate::native_cpu_stream::Numbers,
    pub terminators: rerail_tape_format::newlines::Terminators,
}

impl<'a> Writing<'a> {
    pub fn new(parser: &crate::native_cpu_stream::Parser, lang: &'a rerail_tape_format::f16::Lang, terminators: rerail_tape_format::newlines::Terminators) -> Self {
        Writing { w: rerail_tape_format::f16::Writer::empty(), lang, numbers: parser.tier2.numbers(lang), terminators }
    }

    /// Tier 2 and the writer over `batch`, tier 1's run of `bytes` (`Parser::words16`): the tape's nodes, or `None`
    /// where it refuses. The tape goes back to the writer, the next one's room.
    pub fn words(&mut self, parser: &crate::native_cpu_stream::Parser, batch: &crate::native_cpu_block::Batch, bytes: &[u8]) -> Option<usize> {
        let t = parser.words16(&mut self.w, batch, bytes, crate::native_cpu_stream::Out16 { lang: self.lang, numbers: &self.numbers, terminators: self.terminators, format: rerail_tape_format::Format::F16 }).ok()?;
        let n = t.len();
        self.w.recycle(t);
        Some(n)
    }
}

pub fn compile_step(name: &str, source: &str) -> Compiled {
    compile_step_shaped(name, source, crate::bitlex_masks::Shape::Auto)
}

/// `compile_step` with tier 2's shape: `Shape::Rules` makes the rules calls.
pub fn compile_step_shaped(name: &str, source: &str, shape: crate::bitlex_masks::Shape) -> Compiled {
    // `RERAIL_STEP_TIMES`: each phase's time.
    let times = std::env::var_os("RERAIL_STEP_TIMES").is_some();
    let (mut t0, mut c0) = (std::time::Instant::now(), crate::native_cpu_block::thread_cpu());
    let mut phase = |what: &str| {
        let c = crate::native_cpu_block::thread_cpu();
        if times {
            eprintln!("{name}: {what} {:.2?} wall, {:.2}s CPU", t0.elapsed(), c - c0);
        }
        (t0, c0) = (std::time::Instant::now(), c);
    };
    let stmts = parse(source).unwrap_or_else(|e| panic!("{name}: parses: {e}"));
    let ids = Ids::default();
    let compiled = {
        let kind = |n: &str| Some(ids.of(n));
        let field = |n: &str| Some(ids.of(&format!("field {n}")));
        let symbols = crate::bitlex_masks::Symbols { kind: &kind, field: &field, terminators: rerail_tape_format::newlines::Terminators::Newlines };
        crate::bitlex_masks::compile_shaped(&stmts, &[crate::bitlex_masks::FALLBACK], Some(&symbols), shape).unwrap_or_else(|e| panic!("{name}: compiles: {e}"))
    };
    phase("bitlex compile");
    let text = compiled.text();
    // `RERAIL_LADDER_DUMP`: the program as text, for a step whose name holds it.
    if std::env::var("RERAIL_LADDER_DUMP").is_ok_and(|d| name.contains(&d)) {
        eprintln!("{name}:\n{}\n{text}", compiled.machine);
    }
    let program = crate::rir_asm::assemble(&text).unwrap_or_else(|e| panic!("{name}: assembles: {e}\n{text}"));
    let native = crate::native_ir::lower(&program, 0, 0).unwrap_or_else(|e| panic!("{name}: lowers: {e:?}"));
    phase("assemble and lower");
    let parser = crate::native_cpu_stream::Parser::new(&native).unwrap_or_else(|e| panic!("{name}: Cranelift refuses: {e:?}"));
    phase("Cranelift (tier 1 and tier 2)");
    let machine = compiled.machine.clone();
    Compiled { stmts, ids, program, native, parser, text, machine }
}

/// Why the compiler refuses `source` in tier 2's `shape`; `None` where it compiles.
pub fn compile_error_shaped(source: &str, shape: crate::bitlex_masks::Shape) -> Option<String> {
    let stmts = parse(source).unwrap_or_else(|e| panic!("parses: {e}"));
    let ids = Ids::default();
    let kind = |n: &str| Some(ids.of(n));
    let field = |n: &str| Some(ids.of(&format!("field {n}")));
    let symbols = crate::bitlex_masks::Symbols { kind: &kind, field: &field, terminators: rerail_tape_format::newlines::Terminators::Newlines };
    crate::bitlex_masks::compile_shaped(&stmts, &[crate::bitlex_masks::FALLBACK], Some(&symbols), shape).err()
}

/// Why the compiler refuses `source`; `None` where it compiles.
pub fn compile_error(source: &str) -> Option<String> {
    let stmts = parse(source).unwrap_or_else(|e| panic!("parses: {e}"));
    let ids = Ids::default();
    let kind = |n: &str| Some(ids.of(n));
    let field = |n: &str| Some(ids.of(&format!("field {n}")));
    let symbols = crate::bitlex_masks::Symbols { kind: &kind, field: &field, terminators: rerail_tape_format::newlines::Terminators::Newlines };
    crate::bitlex_masks::compile(&stmts, &[crate::bitlex_masks::FALLBACK], Some(&symbols)).err()
}

/// Why the reference sends `bytes` to tree-sitter: its first error, or why the tree does not
/// parse.
pub fn refusal(c: &Compiled, bytes: &[u8]) -> String {
    match ::bitlex::eval::Ev::run(&c.stmts, bytes, &HashMap::new()) {
        Err(e) => e,
        Ok(out) if !out.errors.is_empty() => out.errors[0].split(" at ").next().unwrap_or("").to_owned(),
        Ok(out) => match out.tree.as_ref().map(|t| ::bitlex::tree::nodes(t, &out.tokens, bytes.len())) {
            Some(Err(e)) => e.split(" at byte").next().unwrap_or("").to_owned(),
            _ => "no tree".to_owned(),
        },
    }
}

/// The reference's nodes for `bytes` as ids, or `None` where the file goes to tree-sitter.
pub fn reference(c: &Compiled, bytes: &[u8]) -> Option<Vec<IdNode>> {
    let out = ::bitlex::eval::Ev::run(&c.stmts, bytes, &HashMap::new()).ok()?;
    if !out.errors.is_empty() {
        return None;
    }
    let nodes = ::bitlex::tree::nodes(out.tree.as_ref()?, &out.tokens, bytes.len()).ok()?;
    Some(
        nodes
            .iter()
            .map(|n| {
                let field = n.field.as_deref().map_or(0, |f| c.ids.of(&format!("field {f}")));
                let mut supers: Vec<u16> = n.supertypes.iter().map(|s| c.ids.of(s)).collect();
                supers.sort_unstable();
                (c.ids.of(&n.kind), field, supers, n.start, n.end, n.size)
            })
            .collect(),
    )
}

/// The step's shape: tier 1's body (a pass with a block loop) branches only for its loop, its
/// extracts' flattening and, when it has values known on ASCII bytes, one all-ASCII test, and one
/// branch per gated region; tier 2 loops only over tokens, over a mask's words, 64 bytes a turn (a
/// `check` is tier 1's masks), over the calls it pops, and (a grammar with wraps) over the node
/// table once, at the end; nothing calls.
pub fn check_shape(name: &str, c: &Compiled) {
    // Each pass of tier 1 (one, without `back_fill`): a forward pass's body as above; a
    // backward pass's function branches only for its files, its blocks and their ends.
    for (k, pass) in c.parser.tier1.passes.iter().enumerate() {
        let branches = |lines: &[String]| lines.iter().filter(|l| crate::clif_text::opcode(l) == "brif").count();
        if pass.back {
            let lines: Vec<String> = pass.clif.lines().map(|l| l.trim().to_owned()).collect();
            assert_eq!(branches(&lines), 4, "{name}: tier 1's backward pass {k} branches beyond its loops");
            continue;
        }
        // A pass whose body makes nothing has no block loop (`PassShape::block_loop`): its hot
        // loop is the token loop's, which only the last pass has.
        if !pass.block_loop {
            assert_eq!(k + 1, c.parser.tier1.passes.len(), "{name}: tier 1's pass {k} has no block loop and is not the last");
            continue;
        }
        if !pass.block_loop {
            // No block loop (`native_cpu_block::bodiless_body`): the token loop is the pass's.
            continue;
        }
        let body: Vec<String> = crate::clif_text::hot_loop_until(&pass.clif, &pass.exits).into_iter().flat_map(|(_, l)| l).collect();
        // Its back edge's branch, where it loops to itself; a body that goes on to the token
        // loop over the final blocks jumps there instead (`PassShape::exits`).
        let back_edge = usize::from(pass.exits.len() == 1);
        let want = back_edge + 2 * pass.extracts + usize::from(pass.ascii_branch) + pass.gate_branches + pass.round_branches + pass.rare_branches;
        assert_eq!(branches(&body), want, "{name}: tier 1's pass {k} branches beyond its loop, its flattening, its ASCII test, its gates and its rare paths");
    }
    let heads = &c.parser.tier2.heads;
    assert!(heads.iter().any(|h| h.1 == Step::Token), "{name}: tier 2 has no token loop");
    for (b, step) in heads {
        let ok = match step {
            Step::Token | Step::Block | Step::Return => true,
            // The table's final pass (parents, extras), and the wraps' placing.
            Step::Node => true,
            // No loop over bits: a local check (`CHECK`) is word-parallel, a loop over words.
            Step::Bits | Step::File | Step::Round | Step::Region | Step::Word | Step::Bytes | Step::Pop | Step::Probe | Step::Item | Step::Halve => false,
        };
        assert!(ok, "{name}: tier 2 loops at {b} over {step:?}");
    }
    // Each tier calls only its own outlined functions (`native_cpu_block::general`,
    // `native_cpu_stream::outline`).
    // No indirect jump: tier 2's shared arms (`native_cpu_stream::shared_runs`) end in a jump
    // table of their own in the IR, which Cranelift's code has as a tree of compares
    // (`native_cpu_codegen::switch_trees`: its Arm jump tables carry a speculation
    // barrier), so neither tier's machine code has a jump table or a `br`.
    for (tier, asm, own) in [("tier 1", &c.parser.tier1.disassembly, c.parser.tier1.own_calls()), ("tier 2", &c.parser.tier2.disassembly, c.parser.tier2.own_calls)] {
        let (tables_asm, rest): (Vec<&str>, Vec<&str>) = asm.lines().partition(|l| MachineCode::table(l));
        let out: Vec<&&str> = rest.iter().filter(|l| MachineCode::out(l)).take(4).collect();
        assert!(out.is_empty(), "{name}: {tier} jumps out: {out:?}");
        assert!(tables_asm.is_empty(), "{name}: {tier} has a jump table in Cranelift's code: {tables_asm:?}");
        let calls: Vec<&str> = asm.lines().filter(|l| MachineCode::own_call(l)).collect();
        assert_eq!(calls.len(), own, "{name}: {tier} calls out: {calls:?}");
    }
}

/// The forms of Cranelift's machine code (its VCode text) the ladder's checks read, the target's: a jump table, a
/// jump or call out of the function, and a call of one of its own outlined functions (through a register, as the
/// JIT calls them).
struct MachineCode;

#[cfg(target_arch = "aarch64")]
impl MachineCode {
    /// A jump table's sequence is one line, its `br` inside, its entries the function's labels.
    fn table(l: &str) -> bool {
        l.contains("jt_entries")
    }
    fn out(l: &str) -> bool {
        l.contains(" bl ") || l.contains(" br ") || l.trim_start().starts_with("br ")
    }
    fn own_call(l: &str) -> bool {
        l.contains("blr")
    }
}

#[cfg(target_arch = "x86_64")]
impl MachineCode {
    /// A jump table's sequence is one line (`br_table`).
    fn table(l: &str) -> bool {
        l.trim_start().starts_with("br_table")
    }
    /// A direct call, an indirect jump, or a tail call.
    fn out(l: &str) -> bool {
        let l = l.trim_start();
        (l.starts_with("call ") && !l.starts_with("call    *")) || l.starts_with("jmpq") || l.starts_with("return_call")
    }
    fn own_call(l: &str) -> bool {
        l.trim_start().starts_with("call    *")
    }
}

/// A target with no JIT (wasm32) compiles no step, so it has no machine code to read.
#[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
impl MachineCode {
    fn table(_: &str) -> bool {
        false
    }
    fn out(_: &str) -> bool {
        false
    }
    fn own_call(_: &str) -> bool {
        false
    }
}

/// Tier 1 compiled agrees with its interpreter on a document, on what the CPU makes: every output
/// but those in `made` (`tier1_made`), the positions and totals, and the codes but for the bits in
/// `lazy` (the gap marks tier 2 on the CPU tests itself, `native_cpu_block::lazy_code_bits`). A
/// file both send to the fallback (a total set) is the same up to its refusal (decision 0177, "A
/// refusal leaves the loop"): the compiled loop leaves there, so its positions are a prefix of the
/// interpreter's, which goes on, and its codes the interpreter's up to the refusal and none or 0s
/// past it.
pub(crate) fn tier1_agrees(cpu: &crate::block::BlockRun, interpreted: &crate::block::BlockRun, made: &[usize], lazy: u32) -> bool {
    let outputs = cpu.outputs.len() == interpreted.outputs.len() && (0..cpu.outputs.len()).all(|o| made.contains(&o) || cpu.outputs[o] == interpreted.outputs[o]);
    let codes = cpu.codes.len() == interpreted.codes.len() && cpu.codes.iter().zip(&interpreted.codes).all(|(a, b)| a & !lazy == b & !lazy);
    let fell = interpreted.totals.iter().any(|&t| t != 0);
    if fell {
        let prefix = |a: &[u32], b: &[u32]| a.len() <= b.len() && a == &b[..a.len()];
        // Past the refusal the compiled loop writes no code: none (a shorter run), or 0s.
        let left = cpu.codes.iter().zip(&interpreted.codes).position(|(a, b)| a & !lazy != b & !lazy).unwrap_or(cpu.codes.len());
        let codes = cpu.codes.len() <= interpreted.codes.len() && cpu.codes[left..].iter().all(|&c| c & !lazy == 0);
        let positions = cpu.positions.len() == interpreted.positions.len() && cpu.positions.iter().zip(&interpreted.positions).all(|(a, b)| prefix(a, b));
        return cpu.totals == interpreted.totals && positions && codes;
    }
    cpu.positions == interpreted.positions && cpu.totals == interpreted.totals && outputs && codes
}

/// The outputs tier 1 on the CPU does not make as the interpreter does: those its record pass
/// makes and the totals no one reads by their rows (`BlockNative::cpu_unstored`), and all of them
/// where a pass has no block loop (`PassShape::block_loop`).
fn tier1_made(c: &Compiled) -> rerail_blocks::vector::Vector<usize> {
    let block = &c.native.block_programs[0];
    let looped = c.parser.tier1.passes.iter().all(|p| p.back || p.block_loop);
    if !looped {
        return (0..block.outputs.len()).collect();
    }
    let mut made = block.cpu_unstored();
    made.extend(block.records_made());
    made
}

/// A ladder's checks (`every_grammar_parses_as_the_reference`) over `steps`, mutations drawn from
/// `alphabet`, and `fixed` documents besides; and `also`, for each document, given the
/// reference's nodes: a difference with another parser, if any. The differences, one per step at
/// most.
pub fn check_ladder(
    steps: &[(String, String)],
    alphabet: &[u8],
    samples: &[(&str, &[&str])],
    fixed: &[&str],
    also: &dyn Fn(&str, &Compiled, &[u8], &Option<Vec<IdNode>>) -> Option<String>,
) -> Vec<String> {
    let mut differ: Vec<String> = Vec::new();
    for (name, source) in steps {
        let c = compile_step(name, source);
        check_shape(name, &c);
        differ.extend(check_documents(name, &c, alphabet, samples, fixed, also));
    }
    differ
}

/// One step's documents (`check_ladder`'s, without the shape): the grammar's sentences, their
/// mutations from `alphabet`, and `fixed`. The first difference, if any.
pub fn check_documents(
    name: &str,
    c: &Compiled,
    alphabet: &[u8],
    samples: &[(&str, &[&str])],
    fixed: &[&str],
    also: &dyn Fn(&str, &Compiled, &[u8], &Option<Vec<IdNode>>) -> Option<String>,
) -> Option<String> {
    let mut lang = Lang::of(&c.stmts);
    for (kind, texts) in samples {
        lang.samples.insert((*kind).to_owned(), texts.iter().map(|t| t.as_bytes().to_vec()).collect());
    }
    let (mut parsed, mut fell, mut with_extras) = (0usize, 0usize, 0usize);
    let (mut sentences, mut mutations) = ([0usize; 2], [0usize; 2]);
    let mut reasons: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    let extra_ids: Vec<u16> = lang.extras.iter().map(|e| c.ids.of(e)).collect();
    let (made, lazy) = (tier1_made(c), crate::native_cpu_block::lazy_code_bits(&c.native.block_programs[0]));
    let (mut docs, before) = documents_with(&lang, seed(name), &|b| reference(c, b).is_some(), alphabet);
    docs.extend(fixed.iter().map(|d| d.as_bytes().to_vec()));
    for (i, bytes) in docs.into_iter().enumerate() {
        let show = || format!("{name}: {:?}", String::from_utf8_lossy(&bytes));
        let want = reference(c, &bytes);
        let run = c.program.block_programs[0].run_files(&[&bytes]).remove(0);
        let interp = crate::stream::run(&c.program, &bytes, &run).ok().map(as_ids);
        let tier1 = c.parser.tier1.extract(&bytes);
        if !tier1_agrees(&tier1, &run, &made, lazy) {
            if std::env::var_os("RERAIL_LADDER_CODES").is_some() {
                eprintln!("codes interp {:x?}\n      cpu    {:x?}\nstarts {:?}", run.codes, tier1.codes, run.positions.first());
            }
            return Some(format!("{}: tier 1 compiled differs from its interpreter", show()));
        }
        // A statement recovered (`recover`, decision 0650): an ERROR leaf where the reference, which does not
        // recover, refuses. There the interpreter's tree is not the reference's; the compiled code's is checked against
        // the interpreter's by its tape below, as everywhere. The lean parser's tape is the grammar's own tests'.
        let recovered = want.is_none() && interp.as_ref().is_some_and(|n| n.iter().any(|x| x.0 == crate::stream_ir::ERROR_LEAF));
        if !recovered && interp != want {
            let why = crate::stream::run(&c.program, &bytes, &run).err().map(|r| format!("word {}: {}", r.pc, r.why));
            let fell = run.totals.iter().any(|&t| t != 0);
            return Some(format!("{}:\n  reference {want:?}\n  interpreters {interp:?} ({why:?}, tier 1 falls back: {fell})", show()));
        }
        // The tape: the compiled code's, and the interpreter's nodes through the writer (`stream::image16`), each
        // extra's code flagged; or both refuse.
        match c.parser.against(&bytes, crate::stream::run(&c.program, &bytes, &run)) {
            (Ok(got), Ok(tape)) if got != tape => {
                let at = got.iter().zip(&tape).position(|(a, b)| a != b).unwrap_or(got.len().min(tape.len()));
                return Some(format!("{}: the tape differs from the interpreter's at byte {at} (lengths {} and {})", show(), got.len(), tape.len()));
            }
            (Ok(_), Ok(_)) | (Err(_), Err(_)) => {}
            (got, tape) => return Some(format!("{}:\n  reference {want:?}\n  compiled refuses at {:?}, the interpreter at {:?}", show(), got.err(), tape.err())),
        }
        if let Some(d) = also(name, c, &bytes, &want) {
            return Some(format!("{}:\n  {d}", show()));
        }
        let bucket = if i < before { &mut sentences } else { &mut mutations };
        bucket[usize::from(want.is_none())] += 1;
        match &want {
            Some(nodes) => {
                parsed += 1;
                with_extras += usize::from(nodes.iter().any(|n| extra_ids.contains(&n.0)));
            }
            None => {
                fell += 1;
                if i < before {
                    *reasons.entry(refusal(c, &bytes)).or_default() += 1;
                }
            }
        }
    }
    eprintln!(
        "{name}: {} words. sentences: {} parsed, {} refused {reasons:?}. mutated: {} parsed, {} refused. {with_extras} parsed with extras",
        c.native.structural.len(),
        sentences[0],
        sentences[1],
        mutations[0],
        mutations[1]
    );
    if parsed < 20 || fell < 10 || (!extra_ids.is_empty() && with_extras < 20) {
        return Some(format!("{name}: {parsed} parsed, {fell} to tree-sitter: too few to test"));
    }
    None
}

