//! The checker: a program held to its kernels' declared rows and to the library's, its names each resolved to a
//! parameter, a loop variable, a word, a room or a queue, and what the host reads kept to host values (decision 1).

use crate::program::{Cond, Decl, Expr, Program, Stmt};
use rerail_ukl_rows::{Declared, DeclaredRow, DeclaredStruct};

/// Whether a row of this kind binds a buffer, and if it does, whether the kernel may write it.
pub fn binds(access: &str) -> Option<bool> {
    match access {
        "ROBUFFER" | "CONSTBUFFER" => Some(false),
        "RWBUFFER" | "WOBUFFER" | "OUTBUF" | "ROOM" | "WORD" | "SCRATCH" => Some(true),
        _ => None,
    }
}

const fn row(access: &'static str, ty: &'static str, name: &'static str, bounds: &'static str) -> DeclaredRow {
    DeclaredRow { access, ty, name, bounds }
}

/// The library's operators (`rerail-gpu`'s `library`), as rows: each buffer it reads or writes and each scalar
/// (`SCALAR`) it takes, all passed.
pub static LIBRARY: [Declared; 5] = [
    Declared {
        library: "ukl",
        name: "scan",
        rows: &[row("ROBUFFER", "uint32_t", "in", "[n]"), row("RWBUFFER", "uint32_t", "out", "[n + 1]"), row("SCALAR", "uint32_t", "n", "")],
    },
    Declared {
        library: "ukl",
        name: "segmented-scan",
        rows: &[
            row("ROBUFFER", "uint32_t", "in", "[n]"),
            row("ROBUFFER", "uint32_t", "offsets", "[segments + 1]"),
            row("RWBUFFER", "uint32_t", "out", "[n]"),
            row("SCALAR", "uint32_t", "n", ""),
            row("SCALAR", "uint32_t", "segments", ""),
        ],
    },
    Declared {
        library: "ukl",
        name: "compact",
        rows: &[
            row("ROBUFFER", "uint32_t", "values", "[n]"),
            row("ROBUFFER", "uint32_t", "flags", "[n]"),
            row("RWBUFFER", "uint32_t", "out", "[n]"),
            row("RWBUFFER", "uint32_t", "offsets", "[n + 1]"),
            row("SCALAR", "uint32_t", "n", ""),
        ],
    },
    Declared {
        library: "ukl",
        name: "histogram",
        rows: &[
            row("ROBUFFER", "uint32_t", "codes", "[offsets[parts]]"),
            row("ROBUFFER", "uint32_t", "offsets", "[parts + 1]"),
            row("RWBUFFER", "uint32_t", "h", "[parts * width]"),
            row("RWBUFFER", "uint32_t", "bad", "[1]"),
            row("SCALAR", "uint32_t", "parts", ""),
            row("SCALAR", "uint32_t", "width", ""),
        ],
    },
    Declared {
        library: "ukl",
        name: "radix-sort",
        rows: &[
            row("RWBUFFER", "uint32_t", "keys", "[n]"),
            row("RWBUFFER", "uint32_t", "values", "[n]"),
            row("RWBUFFER", "uint32_t", "tmpKeys", "[n]"),
            row("RWBUFFER", "uint32_t", "tmpValues", "[n]"),
            row("SCALAR", "uint32_t", "n", ""),
            row("SCALAR", "uint32_t", "bits", ""),
        ],
    },
];

/// The names in a row's expression text (a bound, a grid, a default): identifiers not followed by `(` (a call, such
/// as `ceilDiv`) or `.`, nor after a `.`.
fn expr_names(text: &str) -> Vec<&str> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if (b[i].is_ascii_alphabetic() || b[i] == b'_') && (i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_' || b[i - 1] == b'.')) {
            let end = i + b[i..].iter().position(|c| !(c.is_ascii_alphanumeric() || *c == b'_')).unwrap_or(b.len() - i);
            let next = text[end..].trim_start();
            if !next.starts_with('(') && !next.starts_with('.') {
                out.push(&text[i..end]);
            }
            i = end;
        } else {
            i += 1;
        }
    }
    out
}

/// The scalars kernel `k`'s launch is passed: those it must be (the names its launch facts, threadgroup rows and
/// `ARGS` fields use, less its tuneables and what its solver learns from the rest), and those it may be (any it
/// uses: a tuneable passed overrides its default). A library operator's are its `SCALAR` rows, all passed.
fn scalar_inputs(k: &'static Declared, structs: &'static [DeclaredStruct]) -> Result<(Vec<&'static str>, Vec<&'static str>), String> {
    let mut used: Vec<&'static str> = Vec::new();
    for r in k.rows {
        let names: Vec<&'static str> = match r.access {
            "DOMAIN" | "GRID" | "TUNE" | "RWLOCAL" | "LOCAL" => expr_names(r.bounds),
            "LITERAL" | "TUNEABLE" | "SCALAR" => vec![r.name],
            "ARGS" => structs.iter().find(|s| s.name == r.ty).ok_or_else(|| format!("{}: its structure {} is not declared", k.name, r.ty))?.fields.to_vec(),
            _ => continue,
        };
        for n in names {
            if !used.contains(&n) {
                used.push(n);
            }
        }
    }
    let tune: Vec<&'static str> = k.rows.iter().filter(|r| r.access == "TUNE").map(|r| r.name).collect();
    let mut need: Vec<&'static str> = used.iter().copied().filter(|n| !tune.contains(n)).collect();
    // A solved name is not passed when its row's other names all are (in the rows' order: of `a == b + 1` and
    // `b == a - 1`, the first is used, and `b` is passed).
    for r in k.rows.iter().filter(|r| r.access == "SOLVE") {
        let rhs = expr_names(r.bounds);
        if need.contains(&r.name) && !rhs.contains(&r.name) && rhs.iter().all(|n| need.contains(n) || tune.contains(n)) {
            need.retain(|n| *n != r.name);
        }
    }
    for t in tune {
        if !used.contains(&t) {
            used.push(t);
        }
    }
    Ok((need, used))
}

/// A parameter's kind, as the program's uses make it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A host scalar.
    Scalar,
    /// A buffer of elements of `ty`, written by some launch, or only read.
    Buffer { ty: String, written: bool },
    /// Not used.
    Unused,
}

/// What a launch's buffer row is bound to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ref {
    /// The program's parameter of this index.
    Param(usize),
    /// The program's word, room, or queue's slots or control words, of this index.
    Word(usize),
    Room(usize),
    QueueSlots(usize),
    QueueControl(usize),
    /// A room's control words (`room.control`): its capacity and its need, in its elements (decision 0731 §3).
    RoomControl(usize),
    /// A `SCRATCH` row: the run's arena's, sized from its row (decision 0731 §3), never passed.
    Scratch,
    /// A launch by kind's arm's items (`kindSel`) and its range (`kindInfo`), which the lowering binds.
    KindSel,
    KindInfo,
}

/// A site checked: its kernel (or library operator), each buffer row's binding, each scalar's expression, and the
/// extent its grid is made over on the device (`#:over`: the extent's name in its rows, and the device's value).
#[derive(Clone, Debug)]
pub struct Site {
    pub kernel: &'static Declared,
    pub library: bool,
    pub buffers: Vec<(&'static str, Ref)>,
    pub scalars: Vec<(&'static str, Expr)>,
    pub over: Option<(&'static str, Expr)>,
    /// An arm of a launch by kind: the extent of its first dimension (its `DOMAIN` row's single name), which the
    /// compacted form makes the arm's count on the device.
    pub kind_extent: Option<&'static str>,
    /// The rooms it writes, each with its control words (`room.control`): a launch that may come up short, which
    /// the run parks after and runs again in a grown room (decision 0731 §3).
    pub rooms: Vec<usize>,
}

/// A word: its type, its `u32`s, its fields a condition may read (each `uint32_t`, at its `u32`), and its first value.
#[derive(Clone, Debug, PartialEq)]
pub struct Word {
    pub name: String,
    pub ty: String,
    pub words: u32,
    pub fields: Vec<(String, u32)>,
    pub init: Vec<(u32, u32)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Room {
    pub name: String,
    pub ty: String,
    pub capacity: Expr,
    pub element_bytes: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Queue {
    pub name: String,
    pub capacity: Expr,
}

/// A queue's control words (`ukl/workqueue.h`): its head, tail, active (pushed, not yet done) and overflow, at these
/// of its 8.
pub const QUEUE_FIELDS: [(&str, u32); 4] = [("head", 0), ("tail", 1), ("active", 2), ("overflow", 3)];

/// A program checked: each parameter's kind, each site's kernel and its arguments bound to its rows, its words, rooms
/// and queues, and the launch bound derived from its loops (over its scalar parameters).
#[derive(Clone, Debug)]
pub struct Checked {
    pub program: Program,
    pub kinds: Vec<Kind>,
    pub sites: Vec<Site>,
    pub words: Vec<Word>,
    pub rooms: Vec<Room>,
    pub queues: Vec<Queue>,
    pub launches: Expr,
}

impl Checked {
    /// The parameter named `name`'s index.
    pub fn param(&self, name: &str) -> Option<usize> {
        self.program.params.iter().position(|p| p == name)
    }

    /// Whether a run needs the device's runtime: a word, room or queue, a condition or grid of the device's, a launch
    /// by kind or a library operator.
    pub fn device(&self) -> bool {
        !self.words.is_empty() || !self.rooms.is_empty() || !self.queues.is_empty() || self.sites.iter().any(|s| s.library || s.over.is_some() || s.kind_extent.is_some()) || device_body(&self.program.body, self)
    }
}

fn device_body(body: &[Stmt], c: &Checked) -> bool {
    body.iter().any(|s| match s {
        Stmt::Do { body, .. } => device_body(body, c),
        Stmt::Loop { until, body, .. } => until.as_ref().is_some_and(|u| c.reads_device(u)) || device_body(body, c),
        Stmt::If { cond, then, otherwise, .. } => c.reads_device(cond) || device_body(then, c) || device_body(otherwise, c),
        Stmt::Seed { .. } | Stmt::ByKind { .. } => true,
        _ => false,
    })
}

/// What a name of an expression is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Named {
    /// A host value: a scalar parameter, a loop variable, a queue's capacity.
    Host,
    /// A control word of the device's: a word's (`w`, `w.field`), at its `u32`, or a queue's.
    Word(usize, u32),
    QueueField(usize, u32),
}

impl Checked {
    /// What `name` is in this program, where it is a word's or a queue's (`None`: a host name, or none).
    pub fn device_name(&self, name: &str) -> Option<Named> {
        let (base, field) = name.split_once('.').map_or((name, None), |(b, f)| (b, Some(f)));
        if let Some(w) = self.words.iter().position(|w| w.name == base) {
            let word = &self.words[w];
            return match field {
                None if word.fields.len() == 1 && word.fields[0].0.is_empty() => Some(Named::Word(w, 0)),
                Some(f) => word.fields.iter().find(|(n, _)| n == f).map(|(_, at)| Named::Word(w, *at)),
                None => None,
            };
        }
        if let (Some(q), Some(f)) = (self.queues.iter().position(|q| q.name == base), field) {
            return QUEUE_FIELDS.iter().find(|(n, _)| *n == f).map(|(_, at)| Named::QueueField(q, *at));
        }
        None
    }

    /// Whether `c` reads a word's or a queue's control words: the device decides it.
    pub fn reads_device(&self, c: &Cond) -> bool {
        let mut names = Vec::new();
        c.names(&mut names);
        names.iter().any(|n| self.device_name(n).is_some())
    }
}

/// `program` held to the kernels' declarations: the checked program, or every difference.
pub fn check(program: Program, kernels: &'static [Declared], structs: &'static [DeclaredStruct]) -> Result<Checked, Vec<String>> {
    let mut c = Checker { program: &program, kernels, structs, errs: Vec::new(), kinds: vec![Kind::Unused; program.params.len()], sites: vec![None; program.sites.len()], words: Vec::new(), rooms: Vec::new(), queues: Vec::new(), arms: vec![false; program.sites.len()] };
    for (i, p) in program.params.iter().enumerate() {
        if program.params[..i].contains(p) {
            c.errs.push(format!("{}: {p} is a parameter twice", program.name));
        }
    }
    c.decls();
    mark_arms(&program.body, &mut c.arms);
    // Every site's buffers first (they give the parameters their kinds), then the scalars each statement reads.
    for s in 0..program.sites.len() {
        c.site(s);
    }
    let launches = c.body(&program.body, &mut Vec::new(), 0, 0);
    let Checker { errs, kinds, sites, words, rooms, queues, .. } = c;
    if !errs.is_empty() {
        return Err(errs);
    }
    let sites = sites.into_iter().map(Option::unwrap).collect();
    Ok(Checked { program, kinds, sites, words, rooms, queues, launches })
}

fn mark_arms(body: &[Stmt], arms: &mut [bool]) {
    for s in body {
        match s {
            Stmt::ByKind { arms: a, .. } => a.iter().for_each(|(_, site)| arms[*site] = true),
            Stmt::Do { body, .. } | Stmt::Loop { body, .. } => mark_arms(body, arms),
            Stmt::If { then, otherwise, .. } => {
                mark_arms(then, arms);
                mark_arms(otherwise, arms);
            }
            _ => {}
        }
    }
}

struct Checker<'p> {
    program: &'p Program,
    kernels: &'static [Declared],
    structs: &'static [DeclaredStruct],
    errs: Vec<String>,
    kinds: Vec<Kind>,
    sites: Vec<Option<Site>>,
    words: Vec<Word>,
    rooms: Vec<Room>,
    queues: Vec<Queue>,
    /// Each site that is an arm of a launch by kind.
    arms: Vec<bool>,
}

impl Checker<'_> {
    fn at(&self, line: usize, what: String) -> String {
        format!("{}: line {line}: {what}", self.program.name)
    }

    /// The program's words, rooms and queues, each a name of its own.
    fn decls(&mut self) {
        let prog = self.program;
        for (i, d) in prog.decls.iter().enumerate() {
            let name = d.name();
            if prog.params.iter().any(|p| p == name) || prog.decls[..i].iter().any(|e| e.name() == name) {
                self.errs.push(self.at(d.line(), format!("{name} is declared twice (or is a parameter)")));
            }
            match d {
                Decl::Word { ty, init, line, .. } => {
                    let (words, fields): (u32, Vec<(String, u32)>) = if let Some(size) = rerail_ukl_rows::size_of(ty) {
                        (size.div_ceil(4), if ty == "uint32_t" { vec![(String::new(), 0)] } else { Vec::new() })
                    } else if let Some(s) = self.structs.iter().find(|s| s.name == ty) {
                        let Some(size) = s.size() else {
                            self.errs.push(self.at(*line, format!("word {name}: structure {ty}'s fields are not all of known types")));
                            continue;
                        };
                        let fields = s.fields.iter().filter_map(|f| s.field(f).filter(|(at, t)| *t == "uint32_t" && at % 4 == 0).map(|(at, _)| ((*f).to_owned(), at / 4))).collect();
                        (size.div_ceil(4), fields)
                    } else {
                        self.errs.push(self.at(*line, format!("word {name}: {ty} is no type of a word's (`uint32_t`, or a structure the kernels reflect)")));
                        continue;
                    };
                    let mut first = Vec::new();
                    for (f, v) in init {
                        match (fields.iter().find(|(n, _)| n == f), u32::try_from(*v)) {
                            (Some((_, at)), Ok(v)) => first.push((*at, v)),
                            (None, _) => self.errs.push(self.at(*line, format!("word {name}: #:init of {f:?}, which is no uint32_t field of {ty}"))),
                            (_, Err(_)) => self.errs.push(self.at(*line, format!("word {name}: #:init {v}, not a word's value"))),
                        }
                    }
                    self.words.push(Word { name: name.to_owned(), ty: ty.clone(), words, fields, init: first });
                }
                Decl::Room { ty, capacity, element_bytes, line, .. } => {
                    let bytes = match element_bytes {
                        Some(b) if *b > 0 && *b <= u32::MAX as i64 => *b as u32,
                        Some(b) => {
                            self.errs.push(self.at(*line, format!("room {name}: #:element-bytes {b}")));
                            continue;
                        }
                        None => match rerail_ukl_rows::size_of(ty).or_else(|| self.structs.iter().find(|s| s.name == ty).and_then(|s| s.size())) {
                            Some(b) => b,
                            None => {
                                self.errs.push(self.at(*line, format!("room {name}: the size of a {ty} is not known: give #:element-bytes")));
                                continue;
                            }
                        },
                    };
                    self.host(capacity, &[], *line, &format!("room {name}'s capacity"));
                    self.rooms.push(Room { name: name.to_owned(), ty: ty.clone(), capacity: capacity.clone(), element_bytes: bytes });
                }
                Decl::Queue { capacity, line, .. } => {
                    self.host(capacity, &[], *line, &format!("queue {name}'s capacity"));
                    self.queues.push(Queue { name: name.to_owned(), capacity: capacity.clone() });
                }
            }
        }
    }

    /// What buffer `e` names, of element type `ty` (a row's), and whether a kernel's row of this kind may bind it.
    fn buffer(&mut self, e: &Expr, ty: &str, writes: bool, access: &str, what: &str, line: usize) -> Option<Ref> {
        let prog = self.program;
        let Expr::Name(n) = e else {
            self.errs.push(self.at(line, format!("{what} is a buffer: pass it a parameter")));
            return None;
        };
        let mismatch = |me: &Self, of: &str, has: &str| me.at(line, format!("{what} is a {ty}, and {of} is a {has}"));
        if let Some(i) = prog.params.iter().position(|q| q == n) {
            if access == "WORD" {
                self.errs.push(self.at(line, format!("{what} is a WORD row: pass it a word (`(word name type)`), not the parameter {n}")));
                return None;
            }
            match &mut self.kinds[i] {
                kind @ Kind::Unused => *kind = Kind::Buffer { ty: ty.to_owned(), written: writes },
                Kind::Buffer { ty: had, written } => {
                    if had != ty {
                        let e = format!("{}: line {line}: {n} is passed as {ty} to {what}, and as {had} before", prog.name);
                        self.errs.push(e);
                    }
                    *written |= writes;
                }
                // A launch's sites are found first; a seed's or a launch by kind's buffer after the scalars before it.
                Kind::Scalar => self.errs.push(format!("{}: line {line}: {n} is passed as a buffer to {what}, and read as a scalar", prog.name)),
            }
            return Some(Ref::Param(i));
        }
        if let Some(w) = self.words.iter().position(|w| &w.name == n) {
            if self.words[w].ty != ty {
                self.errs.push(mismatch(self, n, &self.words[w].ty.clone()));
            }
            return Some(Ref::Word(w));
        }
        if access == "WORD" {
            self.errs.push(self.at(line, format!("{what} is a WORD row: {n} is no word of the program's")));
            return None;
        }
        if let Some(r) = self.rooms.iter().position(|r| &r.name == n) {
            if self.rooms[r].ty != ty {
                self.errs.push(mismatch(self, n, &self.rooms[r].ty.clone()));
            }
            return Some(Ref::Room(r));
        }
        if let Some((rm, "control")) = n.split_once('.')
            && let Some(r) = self.rooms.iter().position(|x| x.name == rm)
        {
            if ty != "uint32_t" {
                self.errs.push(mismatch(self, n, "uint32_t"));
            }
            return Some(Ref::RoomControl(r));
        }
        if let Some((q, f)) = n.split_once('.')
            && let Some(qi) = self.queues.iter().position(|x| x.name == q)
            && matches!(f, "slots" | "control")
        {
            if ty != "uint32_t" {
                self.errs.push(mismatch(self, n, "uint32_t"));
            }
            return Some(if f == "slots" { Ref::QueueSlots(qi) } else { Ref::QueueControl(qi) });
        }
        self.errs.push(self.at(line, format!("{what}: {n} is no parameter, word, room or queue (`q.slots`, `q.control`, `room.control`)")));
        None
    }

    fn site(&mut self, s: usize) {
        let prog = self.program;
        let call = &prog.sites[s];
        let library = crate::program::LIBRARY_OPS.contains(&call.kernel.as_str());
        let k = if library { LIBRARY.iter().find(|k| k.name == call.kernel) } else { self.kernels.iter().find(|k| k.name == call.kernel) };
        let Some(k) = k else {
            self.errs.push(self.at(call.line, format!("no kernel {} is declared", call.kernel)));
            return;
        };
        let (need, may) = match scalar_inputs(k, self.structs) {
            Ok(x) => x,
            Err(e) => return self.errs.push(self.at(call.line, e)),
        };
        let arm = self.arms[s];
        let mut bound = Vec::new();
        for r in k.rows.iter().filter(|r| binds(r.access).is_some()) {
            if arm && matches!(r.name, "kindSel" | "kindInfo") {
                if call.args.iter().any(|(a, _)| a == r.name) {
                    self.errs.push(self.at(call.line, format!("{}: #:{} is a launch by kind's: it binds it", k.name, r.name)));
                }
                bound.push((r.name, if r.name == "kindSel" { Ref::KindSel } else { Ref::KindInfo }));
                continue;
            }
            if r.access == "SCRATCH" {
                if call.args.iter().any(|(a, _)| a == r.name) {
                    self.errs.push(self.at(call.line, format!("{}: #:{} is scratch: the run's arena gives it", k.name, r.name)));
                }
                bound.push((r.name, Ref::Scratch));
                continue;
            }
            let Some((_, e)) = call.args.iter().find(|(a, _)| a == r.name) else {
                self.errs.push(self.at(call.line, format!("{}: no argument for its buffer #:{}", k.name, r.name)));
                continue;
            };
            let what = format!("{}'s #:{}", k.name, r.name);
            if let Some(b) = self.buffer(e, r.ty, binds(r.access) == Some(true), r.access, &what, call.line) {
                bound.push((r.name, b));
            }
        }
        if arm {
            for n in ["kindSel", "kindInfo"] {
                if k.row(n).is_none_or(|r| binds(r.access).is_none() || r.ty != "uint32_t") {
                    self.errs.push(self.at(call.line, format!("{}: an arm of a launch by kind reads its items by a uint32_t buffer row #:{n}", k.name)));
                }
            }
        }
        for n in &need {
            if !call.args.iter().any(|(a, _)| a == n) {
                self.errs.push(self.at(call.line, format!("{}: no argument for #:{n}, which its rows use", k.name)));
            }
        }
        let mut scalars = Vec::new();
        for (a, e) in &call.args {
            if k.rows.iter().any(|r| r.name == a && binds(r.access).is_some()) {
                continue;
            }
            match may.iter().find(|m| *m == a) {
                Some(&name) => scalars.push((name, e.clone())),
                None => self.errs.push(self.at(call.line, format!("{}: #:{a} is none of its buffers or the scalars its rows use", k.name))),
            }
        }
        // `#:over (dimension e)`: its dimension's extent, a single name its launch is passed (the host's most).
        let extent_of = |me: &mut Self, dim: &str| -> Option<&'static str> {
            let Some(r) = k.rows.iter().find(|r| r.access == "DOMAIN" && r.name == dim) else {
                me.errs.push(me.at(call.line, format!("{}: #:over {dim}, which is none of its dimensions (`DOMAIN` rows)", k.name)));
                return None;
            };
            let names = expr_names(r.bounds);
            match &names[..] {
                [n] if r.bounds.trim().trim_start_matches('[').trim_end_matches(']').trim() == *n => Some(*n),
                _ => {
                    me.errs.push(me.at(call.line, format!("{}: its dimension {dim}'s extent ({}) is not a name the device's grid can take", k.name, r.bounds)));
                    None
                }
            }
        };
        let over = match &call.over {
            Some((dim, e)) => extent_of(self, dim).map(|n| (n, e.clone())),
            None => None,
        };
        let kind_extent = match (arm, k.rows.iter().find(|r| r.access == "DOMAIN")) {
            (true, Some(r)) => extent_of(self, r.name),
            (true, None) => {
                self.errs.push(self.at(call.line, format!("{}: an arm of a launch by kind has a dimension (`DOMAIN` row) over its items", k.name)));
                None
            }
            _ => None,
        };
        for n in over.iter().map(|o| o.0).chain(kind_extent) {
            if !call.args.iter().any(|(a, _)| a == n) {
                self.errs.push(self.at(call.line, format!("{}: no argument for #:{n}, the most its grid over the device's extent takes", k.name)));
            }
        }
        if library && call.over.is_some() {
            self.errs.push(self.at(call.line, format!("{}: a library operator's grid is its own (no #:over)", k.name)));
        }
        let rooms = self.restartable(k, call, &bound, library);
        self.sites[s] = Some(Site { kernel: k, library, buffers: bound, scalars, over, kind_extent, rooms });
    }

    /// Decision 0731 §3: the rooms a launch writes, each passed its control words (its capacity is the runtime's),
    /// and the launch, which may come up short, safe to run again from its inputs: it writes no buffer it reads
    /// (`RWBUFFER`, `WORD`, a queue's control words) but those `#:accumulates` names, which it resets itself.
    fn restartable(&mut self, k: &'static Declared, call: &crate::program::Call, bound: &[(&'static str, Ref)], library: bool) -> Vec<usize> {
        let prog = self.program;
        let access = |row: &str| k.row(row).map_or("", |r| r.access);
        let mut rooms = Vec::new();
        for &(row, r) in bound {
            if let Ref::RoomControl(rm) = r
                && !rooms.contains(&rm)
            {
                rooms.push(rm);
            }
            if let Ref::Room(rm) = r
                && binds(access(row)) == Some(true)
                && !library
                && !bound.iter().any(|&(_, c)| c == Ref::RoomControl(rm))
            {
                let n = &self.rooms[rm].name;
                self.errs.push(self.at(call.line, format!("{}: it writes room {n} (#:{row}), and is not passed {n}.control: a room's capacity is the runtime's", k.name)));
            }
        }
        let name = |r: Ref| -> Option<String> {
            match r {
                Ref::Param(i) => Some(prog.params[i].clone()),
                Ref::Word(w) => Some(self.words[w].name.clone()),
                Ref::QueueControl(q) => Some(format!("{}.control", self.queues[q].name)),
                _ => None,
            }
        };
        if rooms.is_empty() {
            if !call.accumulates.is_empty() {
                self.errs.push(self.at(call.line, format!("{}: #:accumulates on a launch that writes no room: it never runs again", k.name)));
            }
            return rooms;
        }
        let mut errs = Vec::new();
        let mut written = Vec::new();
        for &(row, r) in bound {
            let reads_and_writes = matches!(access(row), "RWBUFFER" | "WORD");
            let Some(n) = name(r).filter(|_| reads_and_writes) else { continue };
            if !call.accumulates.contains(&n) {
                errs.push(format!("{}: it may come up short and run again, and it writes #:{row} ({n}), which it reads: declare it `#:accumulates ({n})`, reset by the launch itself, or write it only", k.name));
            }
            written.push(n);
        }
        for a in &call.accumulates {
            if !written.contains(a) {
                errs.push(format!("{}: #:accumulates {a}, which it is not passed to read and write", k.name));
            }
        }
        for e in errs {
            self.errs.push(self.at(call.line, e));
        }
        rooms
    }

    /// The names a host expression reads: each a scalar parameter (made one if unused), a loop variable, or a queue's
    /// capacity.
    fn host(&mut self, e: &Expr, vars: &[&str], line: usize, what: &str) {
        let mut names = Vec::new();
        e.names(&mut names);
        self.names(names, vars, line, what, false);
    }

    /// The names an expression reads; where `device`, a word's or a queue's control words too.
    fn names(&mut self, names: Vec<&str>, vars: &[&str], line: usize, what: &str, device: bool) {
        let prog = self.program;
        for n in names {
            if vars.contains(&n) {
                continue;
            }
            if let Some((q, "capacity")) = n.split_once('.')
                && self.queues.iter().any(|x| x.name == q)
            {
                continue;
            }
            if let Some(i) = prog.params.iter().position(|p| p == n) {
                match &self.kinds[i] {
                    Kind::Buffer { .. } => self.errs.push(self.at(line, format!("{what} names {n}, a buffer: the host reads scalars only"))),
                    _ => self.kinds[i] = Kind::Scalar,
                }
                continue;
            }
            let (base, field) = n.split_once('.').map_or((n, None), |(b, f)| (b, Some(f)));
            if let Some(w) = self.words.iter().find(|w| w.name == base) {
                let ok = match field {
                    None => w.fields.len() == 1 && w.fields[0].0.is_empty(),
                    Some(f) => w.fields.iter().any(|(x, _)| x == f),
                };
                if !ok {
                    self.errs.push(self.at(line, format!("{what} names {n}: {} is a {}, read by its uint32_t fields (`{base}.field`)", base, w.ty)));
                } else if !device {
                    self.errs.push(self.at(line, format!("{what} names {n}, a word: the host reads no device data (decision 1)")));
                }
                continue;
            }
            if let (Some(_), Some(f)) = (self.queues.iter().find(|q| q.name == base), field) {
                if !QUEUE_FIELDS.iter().any(|(x, _)| *x == f) {
                    self.errs.push(self.at(line, format!("{what} names {n}: a queue's are capacity, head, tail, active and overflow")));
                } else if !device {
                    self.errs.push(self.at(line, format!("{what} names {n}, a queue's control word: the host reads no device data (decision 1)")));
                }
                continue;
            }
            self.errs.push(self.at(line, format!("{what} names {n}, which is no parameter, loop variable, word or queue")));
        }
    }

    fn cond(&mut self, c: &Cond, vars: &[&str], line: usize) {
        let mut names = Vec::new();
        c.names(&mut names);
        self.names(names, vars, line, "a condition", true);
    }

    /// Whether `c` reads a word's or a queue's control words.
    fn device_cond(&self, c: &Cond) -> bool {
        let mut names = Vec::new();
        c.names(&mut names);
        names.iter().any(|n| {
            let base = n.split_once('.').map_or(*n, |(b, _)| b);
            self.words.iter().any(|w| w.name == base) || (self.queues.iter().any(|q| q.name == base) && !n.ends_with(".capacity"))
        })
    }

    /// Checks the names `body` reads, and gives its launch bound. `loops` counts the loops around it; `device` how
    /// many conditions of the device's are around it.
    fn body<'a>(&mut self, body: &'a [Stmt], vars: &mut Vec<&'a str>, loops: usize, device: usize) -> Expr {
        let prog = self.program;
        let mut total = Expr::Int(0);
        for s in body {
            let n = match s {
                Stmt::Launch(site) | Stmt::Library(site) => {
                    self.site_scalars(*site, vars);
                    if matches!(s, Stmt::Library(_)) && device > 0 {
                        let call = &prog.sites[*site];
                        self.errs.push(self.at(call.line, format!("{}: a library operator under a condition of the device's: its launches are its own, not gated", call.kernel)));
                    }
                    Expr::Int(1)
                }
                Stmt::Do { var, lo, hi, body, line } => {
                    self.host(lo, vars, *line, &format!("loop {var}'s range"));
                    self.host(hi, vars, *line, &format!("loop {var}'s range"));
                    vars.push(var);
                    let inner = self.body(body, vars, loops + 1, device);
                    vars.pop();
                    Expr::bin('*', Expr::bin('-', hi.clone(), lo.clone()), inner)
                }
                Stmt::Loop { most, until, body, line } => {
                    self.host(most, vars, *line, "a loop's most turns");
                    let d = until.as_ref().is_some_and(|u| self.device_cond(u));
                    if let Some(u) = until {
                        self.cond(u, vars, *line);
                    }
                    let inner = self.body(body, vars, loops + 1, device + usize::from(d));
                    Expr::bin('*', most.clone(), inner)
                }
                Stmt::If { cond, then, otherwise, line } => {
                    self.cond(cond, vars, *line);
                    let d = usize::from(self.device_cond(cond));
                    // A bound over the scalars, not their values: both arms.
                    let (a, b) = (self.body(then, vars, loops, device + d), self.body(otherwise, vars, loops, device + d));
                    Expr::bin('+', a, b)
                }
                Stmt::Break { line } => {
                    if loops == 0 {
                        self.errs.push(self.at(*line, "`(break)` outside a loop".into()));
                    }
                    Expr::Int(0)
                }
                Stmt::Seed { queue, from, count, line } => {
                    if !self.queues.iter().any(|q| &q.name == queue) {
                        self.errs.push(self.at(*line, format!("seed: {queue} is no queue of the program's")));
                    }
                    let _ = self.buffer(&Expr::Name(from.clone()), "uint32_t", false, "ROBUFFER", "seed's #:from", *line);
                    self.host(count, vars, *line, "seed's #:count");
                    Expr::Int(0)
                }
                Stmt::ByKind { kinds, n, arms, line, .. } => {
                    let _ = self.buffer(&Expr::Name(kinds.clone()), "uint32_t", false, "ROBUFFER", "by-kind's #:kinds", *line);
                    self.host(n, vars, *line, "by-kind's #:n");
                    let mut codes: Vec<&Expr> = Vec::new();
                    for (code, site) in arms {
                        self.host(code, vars, *line, "a kind's code");
                        if codes.contains(&code) {
                            self.errs.push(self.at(*line, format!("by-kind: the kind {code} has two arms")));
                        }
                        codes.push(code);
                        self.site_scalars(*site, vars);
                    }
                    Expr::Int(arms.len() as i64)
                }
                Stmt::Call { program, line, .. } => {
                    self.errs.push(self.at(*line, format!("a call of {program} not linked (`link`)")));
                    Expr::Int(0)
                }
            };
            total = Expr::bin('+', total, n);
        }
        total
    }

    fn site_scalars(&mut self, site: usize, vars: &[&str]) {
        let prog = self.program;
        let call = &prog.sites[site];
        let Some(s) = &self.sites[site] else { return };
        let scalars: Vec<(&'static str, Expr)> = s.scalars.clone();
        let over = s.over.clone();
        for (a, e) in scalars {
            self.host(&e, vars, call.line, &format!("{}'s #:{a}", call.kernel));
        }
        if let Some((_, e)) = over {
            let mut names = Vec::new();
            e.names(&mut names);
            self.names(names, vars, call.line, &format!("{}'s #:over", call.kernel), true);
        }
    }
}
