//! Bitlex source to statements.
//!
//! Lines are statements. A statement continues on the next line when a bracket is open, when the
//! line ends with an operator, a comma or `=`, or when the next line starts with `|`, `&`, `^` or
//! a literal.

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Ident(String),
    Str(Vec<u8>),
    Int(u64),
    UPlus(u32),
    P(&'static str),
    Nl,
}

/// A token mark's choice (`Stmt::TokenMark`): a token of a kind, or a token whose text is a word.
/// After the first element, three more: `~C` (`Not`), a token none of `C`'s choices, never the
/// file's end, the only choice of its element; `end` (`End`), no token left, in the last element;
/// `(C)*` (`Many`, decision 0416), any number of tokens of `C`'s choices (or of none of them, for
/// a `C` that is one `~`), then the elements after
/// it from any of them on (as a forward scan for the first place they hold), the only choice of
/// its element, never the first or last element nor right after another run. A run's `nest` counts depths (`Nest`); its `ending
/// (C)` (the third field) tries the elements after it only where its last token, or the token
/// before it where it took none, is one of `C` (Q342).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TokenElem {
    Kind(String),
    Word(Vec<u8>),
    Not(Vec<TokenElem>),
    End,
    Many(Vec<TokenElem>, Vec<Nest>, Vec<TokenElem>),
    /// `E without M`, among an element's choices: the element holds only at a token without
    /// mark `M`'s bit (a mark of a mask, its bits lifted to the next grammar token, its `unless
    /// after` applied: the bit a token's record holds), as the lean parser asks
    /// `!peek_at(j).nl`.
    Without(String),
    /// `E with M`: the element holds only at a token with mark `M`'s bit, as the lean parser
    /// asks `peek_at(j).nl`.
    With(String),
    /// `E reads R`, last among an element's choices: the element's first token is one of `E`'s, and from it the
    /// grammar's rule `R` reads, as a trial whose tree is dropped (the lean parser's `split_operand_reads`, a trial
    /// read rewound): the element holds where `R`'s read returns, refusing nothing, and its tokens are the ones `R`
    /// took; the elements after it are tried from the token `R` stopped at. Tier 2's alone: a lexer's evaluator
    /// reads no rule.
    Reads(String),
    /// `E keeps M`: where the mark is taken, mark `M` (declared `mark M = empty`) holds at the token this element took
    /// and at no other, until a mark keeps it again: the lean parser's `kw_at`, the place `split_type` decided at `as`,
    /// which its operator loop asks at the comparison's operand. Tier 2's alone.
    Keeps(String),
    /// `E starting "B"`, or `starting "B"` alone (any token): the element holds only at a
    /// token whose first byte is one of `B`'s, as the lean lexer's `asi` reads the byte after a
    /// comment. A gap pattern's only (`GapPattern`).
    Starting(Vec<u8>),
}

/// A mark's `drops`, `loses` or `refuses` question (decision 0451): `, drops [unless] [after A
/// …] before B …` (`before` may go where `after` has an element), over the records as the lexer wrote them, extras included. `after`'s elements are the
/// records before the token, the last the extra pending last (its `with M`: the marks of its
/// own gap, `Records::extra`); `before`'s run from the token on. The question holds where none
/// of its `unless` entries does and one of the others does, as the lean lexer's `asi` decides
/// from the bytes after a line break.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GapPattern {
    pub unless: bool,
    /// `since A …` in place of `after`: `A` is the grammar token before the token (none before
    /// the file's first), and the elements after it the records from it on, each before the
    /// token: the first comment after a line break where the lean lexer's `asi` decides, however
    /// many follow it.
    pub since: bool,
    pub after: Vec<Vec<TokenElem>>,
    pub before: Vec<Vec<TokenElem>>,
}

/// A depth a run counts (`(C)* nest (O to C) …`, Q339), as the lean parsers' forward scans count
/// one (`type_args_end`, `lambda_params_end`): a token of the run among `open`'s choices goes one
/// deeper, one among `close`'s one out. The elements after the run are tried only where every
/// depth is 0, and a closer where its depth is 0 ends the run: it fails there unless they hold.
/// Kinds and words only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Nest {
    pub open: Vec<TokenElem>,
    pub close: Vec<TokenElem>,
    /// `(O to C whole)` (decision 0633): inside it, any token is the run's (its choices and marks
    /// asked only where this depth is 0), as the lean parsers read a bracket's contents in full.
    pub whole: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Arg {
    E(Expr),
    N(u64),
    S(Vec<u8>),
}

/// A test of a token over its own bytes (`Stmt::TokenEscape`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TokenTest {
    /// The mask's bits in the token.
    Count,
    /// The mask at each of the token's first bytes, from its first.
    Run,
    /// The mask at every byte of the token, the token that long at least: `all(digit) at
    /// least 19`, an integer's token of 19 digits or more, as a lexer knows the number it read
    /// had no `.`.
    All,
}

/// A mark's token test (`Stmt::Mark`'s `at` and `after`): at tokens of `kind`, `test` over
/// `expr` at least `least`; one that passes is a bit of the mark at its first byte, or (`after`)
/// at the byte after its last.
#[derive(Clone, Debug)]
pub struct MarkCheck {
    pub after: bool,
    pub kind: String,
    pub test: TokenTest,
    pub expr: Expr,
    pub least: u32,
}

/// How a token ends, told at its start (`Stmt::Token`'s `run` and `pair`).
#[derive(Clone, Debug)]
pub enum TokenRule {
    /// Its first byte, then the bytes of the mask after it, in a row.
    Run(Expr),
    /// `run R once D`: a run of `R` with one bit of `D` in it at most; the second ends the token
    /// before it, as a lexer reads a number's one `.` and stops at the next (`1.2.3` is `1.2`,
    /// `.`, `3`). Every loop cuts the run there (`TokenCheck`'s cut); the mask form below.
    RunOnce(Expr, Expr),
    /// One byte, or two where the mask holds at its first.
    Pair(Expr),
    /// `pair P`, `P` a `pairs P = "AB" … "ABC" …`: one byte, or two where its first and the
    /// next are one of the pairs, or three where those and the byte after are one of the
    /// triples, as a lexer reads its next bytes; `P` its mask, `three` its triples' starts
    /// (`P_three`), where it has triples.
    Pairs { pairs: Vec<Vec<u8>>, mask: Expr, three: Option<Expr> },
    /// `read K | …`: a region's token, read from its opener to its closer (decision 0177): the
    /// region whose opener holds at its first byte, then its closer's first byte after it; its
    /// last byte the closer's last (`outside`: the byte before it). A lexer's reader of a
    /// string or a comment: on the CPU, a search of the closer's bits from the start.
    Read(Vec<Region>),
    /// `read K parts { P = E bytes N, … } else C`: a region read in parts, as a lexer reads a
    /// string with escapes. Its tokens are the opener's byte and the closer's bytes (this kind),
    /// each part `P` (`N` bytes from a bit of `E` in the region), and each run of the region's
    /// other bytes (`C`). The parts' kinds are tokens of their own (`Inside`, after this one).
    /// `read K | L parts …`: regions of one `regions` that one reader reads alike, as Kotlin's
    /// strings and raw strings are, at one byte; each closer its own region's length.
    ReadParts(Vec<Region>, Parts),
    /// A token of a region read in parts (`ReadParts`): `last` its last-byte mask. The reader
    /// starts it, not the token loop: no first byte ends it by a rule. With the reader's kind
    /// (its opener's), and whether it closes the region: its tokens come only between the two.
    /// Last, its scope: a mask its starts are all in, its region's fill or its closer's first
    /// byte. Two rows whose scopes are apart are apart, one question for every such pair.
    Inside(Expr, String, bool, Expr),
}

/// A region's parts (`TokenRule::ReadParts`): each part's kind, start mask and bytes, and the
/// kind of the bytes between them.
#[derive(Clone, Debug)]
pub struct Parts {
    pub parts: Vec<(String, Expr, PartLen)>,
    pub content: String,
    /// `closes { K = E bytes N }`: a closer where `E` holds is a token of kind `K`, `N` bytes
    /// from the closer's first; the others are the reader's kind (Kotlin's string, closed by
    /// a `"` or by a template's `${`).
    pub closes: Vec<(String, Expr, u8)>,
    /// `P = E check else K`: the parts read by their `check P = G`, as a lexer reads an escape by its grammar from the
    /// byte `E` holds at. Each is two of `parts`: `P` where `G` matches from there, through its match's last byte
    /// (`last`), and `K` one byte where it does not. Its kind, `E`, its grammar and `K`, for the writers that read
    /// the part as the lexer does (at `E`, the check's match or `K`); the masks path reads the two parts.
    pub checked: Vec<(String, Expr, Gram, String)>,
    /// `prefix P max M` before `read`: the token starts at a run of at most `M` bytes of `P` before its region's
    /// opener, as the lean lexer reads a string's prefix letters with the string. Its own record runs from its start
    /// through the opener; each region's row starts where that region's opener is reached (`Parts::reach`).
    pub prefix: Option<(Expr, u8)>,
}

/// How far a part of a region read in parts runs (`Parts`): `bytes N`, or `last L`, through the
/// first byte of `L` at or after its start (an identifier after Kotlin's `$`).
#[derive(Clone, Debug)]
pub enum PartLen {
    Bytes(u8),
    Last(Expr),
}

impl Parts {
    /// The token rows of a region `r` read in parts from its opener `s` (one byte, the reader's
    /// own row), as masks: the closer, of the reader's kind (`kind`), then each part's and the
    /// content's. With `f` the region's fill and `body = f & ~s`,
    ///
    /// ```text
    /// closer:  c = prev(f) & ~f                    # its first byte; its last N - 1 after
    /// part P:  ps = E & body;   last prev(ps, N - 1)
    ///          (`last L`: its bytes fill(ps, prev(L)), its last L & those bytes)
    /// content: x = body & ~(each part's bytes);   start x & ~prev(x), last x & ~next(x)
    /// ```
    /// With `closes`: the closers' last bytes, as one mask (`ReadArm::last`); `None`, every
    /// closer the region's length.
    pub fn closer_last(&self, rs: &[Region]) -> Option<Expr> {
        if self.closes.is_empty() && rs.iter().all(|r| r.bytes == rs[0].bytes && r.or.is_none()) {
            return None;
        }
        let and = |a: Expr, b: Expr| Expr::And(Box::new(a), Box::new(b));
        let closer = Self::closer(rs);
        let mut last: Option<Expr> = None;
        for (_, e, n) in &self.closes {
            let c = prev(and(closer.clone(), e.clone()), n - 1);
            last = Some(or_of(last, c));
        }
        for r in rs {
            let own = self.own(r);
            last = Some(or_of(last, r.closer_last(own)));
        }
        last
    }

    /// Where an opener `o` is reached from a token's start (`prefix P max M`): `o` itself, or the first of a run of
    /// `k` bytes of `P` before it, `k` up to `M`: `o | next(o) & P | next(o, 2) & P & next(P) | …`. No prefix: `o`.
    pub fn reach(&self, o: Expr) -> Expr {
        let Some((p, m)) = &self.prefix else { return o };
        let and = |a: Expr, b: Expr| Expr::And(Box::new(a), Box::new(b));
        let next = |e: Expr, k: u8| if k == 1 { Expr::Call("next".into(), vec![Arg::E(e)]) } else { Expr::Call("next".into(), vec![Arg::E(e), Arg::N(u64::from(k))]) };
        let mut out = o.clone();
        for k in 1..=*m {
            let mut at = and(next(o.clone(), k), p.clone());
            for j in 1..k {
                at = and(at, next(p.clone(), j));
            }
            out = Expr::Or(Box::new(out), Box::new(at));
        }
        out
    }

    /// The regions' fill: `f_K`, or each's, `|`ed.
    fn fill(rs: &[Region]) -> Expr {
        rs.iter().fold(None, |a, r| Some(or_of(a, Expr::Name(format!("f_{}", r.kind))))).expect("a region")
    }

    /// The closers' first bytes: the byte after each fill.
    fn closer(rs: &[Region]) -> Expr {
        let f = Self::fill(rs);
        Expr::And(Box::new(prev(f.clone(), 1)), Box::new(Expr::Not(Box::new(f))))
    }

    /// Region `r`'s closers that are the reader's own kind (no `closes` mask holds).
    fn own(&self, r: &Region) -> Expr {
        let and = |a: Expr, b: Expr| Expr::And(Box::new(a), Box::new(b));
        let not = |a: Expr| Expr::Not(Box::new(a));
        let mut own = Self::closer(std::slice::from_ref(r));
        for (_, e, _) in &self.closes {
            own = and(own, not(e.clone()));
        }
        own
    }

    /// The rows of each region (`rs`), in turn: each region's tokens are rows of their own, so
    /// each row is in its region's mode (`row_modes`), as a reader of one region's are.
    pub fn rows(&self, kind: &str, rs: &[Region], s: &Expr) -> Vec<Stmt> {
        rs.iter().flat_map(|r| self.region_rows(kind, r, s)).collect()
    }

    fn region_rows(&self, kind: &str, r: &Region, s: &Expr) -> Vec<Stmt> {
        let and = |a: Expr, b: Expr| Expr::And(Box::new(a), Box::new(b));
        let or = |a: Expr, b: Expr| Expr::Or(Box::new(a), Box::new(b));
        let not = |a: Expr| Expr::Not(Box::new(a));
        let next = |e: Expr| Expr::Call("next".into(), vec![Arg::E(e)]);
        let f = Expr::Name(format!("f_{}", r.kind));
        // After its opener (with a `prefix`, the token's start is before it).
        let body = if self.prefix.is_some() { and(f.clone(), not(Expr::Name(format!("o_{}", r.kind)))) } else { and(f.clone(), not(s.clone())) };
        let closer = Self::closer(std::slice::from_ref(r));
        let reader = kind;
        let row = |kind: &str, start: Expr, last: Expr, closes: bool, scope: &Expr| Stmt::Token { kind: kind.to_owned(), start, through: None, last: Some(last.clone()), rule: Some(TokenRule::Inside(last, reader.to_owned(), closes, scope.clone())) };
        // A closing row starts at the closer's first byte; the others, in the fill.
        let closing = |kind: &str, start: Expr, last: Expr, closes: bool| row(kind, start, last, closes, &closer);
        let token = |kind: &str, start: Expr, last: Expr| row(kind, start, last, false, &f);
        // The reader's own row is its token's, the opener; the closer is its kind's too, but
        // where a `closes` mask holds: that one's kind's, its bytes.
        let mut out = vec![];
        for (k, e, n) in &self.closes {
            let c = and(closer.clone(), e.clone());
            out.push(closing(k, c.clone(), prev(c, n - 1), true));
        }
        let own = self.own(r);
        out.insert(0, closing(kind, own.clone(), r.closer_last(own), true));
        let mut covered: Option<Expr> = None;
        let mut cover = |c: Expr| {
            covered = Some(match covered.take() {
                Some(x) => or(x, c),
                None => c,
            });
        };
        for (p, e, len) in &self.parts {
            let ps = and(e.clone(), body.clone());
            match len {
                PartLen::Bytes(n) => {
                    out.push(token(p, ps.clone(), prev(ps.clone(), n - 1)));
                    for k in 0..*n {
                        cover(prev(ps.clone(), k));
                    }
                }
                PartLen::Last(l) => {
                    let bytes = Expr::Call("fill".into(), vec![Arg::E(ps.clone()), Arg::E(prev(l.clone(), 1))]);
                    out.push(token(p, ps.clone(), and(l.clone(), bytes.clone())));
                    cover(bytes);
                }
            }
        }
        let x = match covered {
            Some(c) => and(body, not(c)),
            None => body,
        };
        out.push(token(&self.content, and(x.clone(), not(prev(x.clone(), 1))), and(x.clone(), not(next(x)))));
        out
    }
}

/// `prev(e, k)`, `e` itself at 0.
fn prev(e: Expr, k: u8) -> Expr {
    match k {
        0 => e,
        1 => Expr::Call("prev".into(), vec![Arg::E(e)]),
        k => Expr::Call("prev".into(), vec![Arg::E(e), Arg::N(u64::from(k))]),
    }
}

/// `a | e`, or `e` with no `a`.
fn or_of(a: Option<Expr>, e: Expr) -> Expr {
    match a {
        Some(a) => Expr::Or(Box::new(a), Box::new(e)),
        None => e,
    }
}

impl TokenRule {
    /// The token's last byte as a mask, from its start `s`:
    ///
    /// ```text
    /// run R:  t = s | fill(prev(s) & R, ~R);   last = t & ~next(t & ~s)
    /// run R once D: the run's bytes from the second `D` after a start on cut, each token's:
    ///         d = t & D & ~s;  one = fill(prev(d) & ~s, ~t | s);
    ///         t' = t & ~fill(d & one, ~t | s);   last = t' & ~next(t' & ~s)
    /// pair P: last = (s & ~P) | prev(s & P)
    /// ```
    pub fn last(&self, s: &Expr) -> Expr {
        let and = |a: Expr, b: Expr| Expr::And(Box::new(a), Box::new(b));
        let or = |a: Expr, b: Expr| Expr::Or(Box::new(a), Box::new(b));
        let not = |a: Expr| Expr::Not(Box::new(a));
        let call = |f: &str, args: Vec<Expr>| Expr::Call(f.to_string(), args.into_iter().map(Arg::E).collect());
        match self {
            TokenRule::Run(r) => {
                let after = call("fill", vec![and(call("prev", vec![s.clone()]), r.clone()), not(r.clone())]);
                let t = or(s.clone(), after);
                and(t.clone(), not(call("next", vec![and(t, not(s.clone()))])))
            }
            TokenRule::RunOnce(r, d) => {
                let after = call("fill", vec![and(call("prev", vec![s.clone()]), r.clone()), not(r.clone())]);
                let t = or(s.clone(), after);
                // A start, or a byte past the run, ends what the fills carry: each token's own.
                let stop = or(not(t.clone()), s.clone());
                let ds = and(and(t.clone(), d.clone()), not(s.clone()));
                let one = call("fill", vec![and(call("prev", vec![ds.clone()]), not(s.clone())), stop.clone()]);
                let cut = call("fill", vec![and(ds, one), stop]);
                let t = and(t, not(cut));
                and(t.clone(), not(call("next", vec![and(t, not(s.clone()))])))
            }
            TokenRule::Pair(p) | TokenRule::Pairs { mask: p, three: None, .. } => or(and(s.clone(), not(p.clone())), call("prev", vec![and(s.clone(), p.clone())])),
            // A triple's last: two after its start; a pair's, one.
            TokenRule::Pairs { mask: p, three: Some(t), .. } => {
                let two = call("prev", vec![and(and(s.clone(), p.clone()), not(t.clone()))]);
                let three = Expr::Call("prev".into(), vec![Arg::E(and(s.clone(), t.clone())), Arg::N(2)]);
                or(and(s.clone(), not(p.clone())), or(two, three))
            }
            // Each region's last byte, from its fill (`Regions::body`): the closer's last, or
            // the byte before an `outside` closer; with `else E bytes M`, `E`'s `M`th byte.
            TokenRule::Read(regions) => read_last(regions, true),
            // The opener, one byte; the closer and the parts are rows of their own (`Parts::rows`).
            TokenRule::ReadParts(..) => s.clone(),
            TokenRule::Inside(last, ..) => last.clone(),
        }
    }

    /// A `read`'s regions with `open K` (`Region::open`): each `K`, and the byte where a token of the rule ends open
    /// at the file's end: its region's fill at the file's last byte, which no region's closer ends at. There the
    /// token is a `K`, as the lean lexer's `Bad`.
    pub fn open_ends(&self) -> Vec<(String, Expr)> {
        let TokenRule::Read(regions) = self else { return Vec::new() };
        let and = |a: Expr, b: Expr| Expr::And(Box::new(a), Box::new(b));
        let not = |a: Expr| Expr::Not(Box::new(a));
        let last_byte = not(Expr::Call("next".into(), vec![Arg::E(not(Expr::Empty))]));
        let closed = read_last(regions, false);
        regions.iter().filter_map(|r| r.open.as_ref().map(|k| (k.clone(), and(and(Expr::Name(format!("f_{}", r.kind)), last_byte.clone()), not(closed.clone()))))).collect()
    }
}

/// A `read`'s last byte (`TokenRule::last`): each region's, from its fill (`Regions::body`); `open`: with a region's
/// open at the file's end (`open K`).
fn read_last(regions: &[Region], open: bool) -> Expr {
    let and = |a: Expr, b: Expr| Expr::And(Box::new(a), Box::new(b));
    let or = |a: Expr, b: Expr| Expr::Or(Box::new(a), Box::new(b));
    let not = |a: Expr| Expr::Not(Box::new(a));
    let call = |f: &str, args: Vec<Expr>| Expr::Call(f.to_string(), args.into_iter().map(Arg::E).collect());
    let name = |x: String| Expr::Name(x);
    let f_open = |r: &Region| name(format!("f_{}", r.kind));
    let prev = |e: Expr, k: u8| match k {
        0 => e,
        1 => call("prev", vec![e]),
        k => Expr::Call("prev".into(), vec![Arg::E(e), Arg::N(u64::from(k))]),
    };
    let mut out: Option<Expr> = None;
    for r in regions {
        let f = name(format!("f_{}", r.kind));
        let mut last = if r.outside {
            and(f.clone(), not(call("next", vec![f])))
        } else if r.or.is_some() {
            r.closer_last(and(prev(f.clone(), 1), not(f)))
        } else {
            and(prev(f.clone(), r.bytes), not(prev(f, r.bytes - 1)))
        };
        if let Some((e, m)) = &r.empty {
            last = or(last, prev(name(e.clone()), m - 1));
        }
        // `open K`: a region open at the file's end ends at its last byte.
        if open && r.open.is_some() {
            last = or(last, and(f_open(r), not(call("next", vec![not(Expr::Empty)]))));
        }
        out = Some(match out {
            Some(o) => or(o, last),
            None => last,
        });
    }
    out.unwrap_or(Expr::Empty)
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Expr {
    Name(String),
    Empty,
    Not(Box<Expr>),
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
    Xor(Box<Expr>, Box<Expr>),
    Call(String, Vec<Arg>),
    /// `T.in(A)`, `T.on(A -> B)`, `T.final(A)`, `T.reached(A)`, `T.eq(k|C)`, `T.ge(k)`.
    /// `C.frame(M)`, `C.since(M)` for a count `C`.
    Test { target: String, method: String, from: Vec<String>, to: Vec<String>, k: Option<u64>, other: Option<String>, arg: Option<Box<Expr>> },
}

/// A number's definition (`number N = …`): each byte's value, an unsigned 32-bit number kept
/// mod 2^32 (docs/parser-generators/03-bitlex.md §2.8).
#[derive(Clone, Debug)]
pub enum NExpr {
    /// The byte's place in the file, from 0.
    Position,
    /// Another number.
    Name(String),
    /// `fill(s, e, v)` (`back: false`) or `back_fill(s, e, v)`: on the bytes of the mask's fill,
    /// `v` at the byte of `s` the fill came from (the nearest, as each byte of `s` starts a fill
    /// of its own); 0 elsewhere.
    Fill { s: Expr, e: Expr, v: Box<NExpr>, back: bool },
    /// `a - b`, mod 2^32.
    Sub(Box<NExpr>, Box<NExpr>),
}

/// `regions H { K = O .. C … }`: kinds of region that hide each other, as strings, comments
/// and quoted literals do. A region opens at a byte of its opener `O` not hidden, and its fill
/// (`f_K`) runs from there up to, not including, the next byte of its closer `C`. The bytes it
/// hides (`H`) run from the byte after its opener through its closer's last byte. Taken left
/// to right: the regions' fixed point, `rounds until settled` (`body`).
#[derive(Clone, Debug)]
pub struct Regions {
    /// The hidden bytes' name: the carry.
    pub hidden: String,
    pub kinds: Vec<Region>,
    /// `nests O .. C depth D else E`: the templates' code nests (`RegionNest`).
    pub nest: Option<RegionNest>,
    /// `level O to C max N else D` (after `H`): the bracket level in a template's code (Python's,
    /// decision 0698). A grammar has a nest or a level, not both: two designs of a template's code, to
    /// be made one (0621 against 0698).
    pub level: Option<RegionLevel>,
    /// `read R { … }`: the strings read as the lean lexer reads them, which make the kinds above (`StringReader`).
    pub readers: Vec<StringReader>,
}

/// `read R { … }` in `regions`: a string as the lean lexer's `string` reads one, each clause one of its decisions
/// (decision 0698):
///
/// - `prefix P max M after W`: its prefix's letters, `P`, at most `M`, starting a word (no `W` before);
/// - `flags F = L, …`: how it reads where a letter of class `L` is in its prefix (`F_q`, at its quote);
/// - `quotes Q | … triple`: its quote, one or three;
/// - `start K`: a triple's two more quotes after its first, a piece of their own;
/// - `text K`: its text's pieces;
/// - `escape K = E check else L unless F`: an escape at an `E` no `E` escapes, read by `check K`, else a `L` of
///   one byte; none where `F` holds (a raw string), and an `E` keeps a quote from closing it all the same;
/// - `braces K`: where an interpolation may be, its opener or closer twice, one piece;
/// - `close K`: its closing quotes' piece;
/// - `interpolation F K = O .. J = C level …`: where `F` holds, an interpolation from an `O` (its piece `K`) to its
///   `C` (its piece `J`, which goes on as the string's text), and the bracket level and nest of its code;
/// - `conversion K = B L`: a `B` and an `L` before the interpolation's end, at its level zero;
/// - `spec K = S`: a format spec from an `S` at its level zero to the interpolation's end;
/// - `refuse "W" at A [if F | unless F] [X]`: what the grammar does not read, to the lean parser: where `A` is (its
///   opener, its fill, its text, an escape, an interpolation's code, its end, its spec…), each byte where `X` holds,
///   `X` a mask of the bytes alone (`Refusal`).
///
/// The walk reads the kinds it makes (`string_reader`), the masks and the escapes after the regions, and the tokens
/// a `token K = start E read R` makes; the writers that read strings as the lean lexer does read this.
#[derive(Clone, Debug)]
pub struct StringReader {
    pub name: String,
    /// `P`, `M`, `W`.
    pub prefix: Option<(String, u8, String)>,
    pub flags: Vec<(String, String)>,
    pub quotes: Vec<String>,
    pub triple: bool,
    /// `start K`.
    pub more: Option<String>,
    /// `text K`.
    pub text: String,
    /// `escape K = E check else L unless F`: `E`, `K`, `L`, `F`.
    pub escape: String,
    pub escape_kind: String,
    pub escape_else: String,
    pub raw: Option<String>,
    /// `braces K`.
    pub braces: Option<String>,
    /// `close K`.
    pub close: String,
    pub interpolation: Option<Interpolation>,
    pub refusals: Vec<Refusal>,
    /// `sigil D max M` (Kotlin's, decision 0699): a template opens at `D`s and its `{`, as many as the `D`s before the
    /// string's quote (one where there are none), at most `M`; a template's name after the `D`s too (`names`). With
    /// it, every string interpolates (no flag), a triple reads no escape, and its closer is the last three quotes of
    /// a run (`lead`, the quotes before them).
    pub sigil: Option<(String, u8)>,
    /// `name K = F .. J = W`: a template's name, its `D`s a piece `K`, the name `J`, from a byte of `F` over `W`s
    /// (each a mask's name).
    pub names: Option<(String, String, String, String)>,
    /// `lead K`: each quote of a triple's closing run before its last three, a piece `K` of one byte.
    pub lead: Option<String>,
    /// `quote escape K else L`: a `\`, a `D` and a quote, where the lean parser ends the string at that quote: its two
    /// bytes a piece `K`, or `L` after text of the string.
    pub quote_escape: Option<(String, String)>,
    /// The masks and the escapes it makes after the regions, by name and why: the walk's, which a writer that reads
    /// strings as the lean lexer does makes none of.
    pub made: Vec<String>,
    pub escapes: Vec<String>,
    /// The kinds it makes (`s1`, …, `spec`).
    pub kinds: Vec<String>,
}

/// `interpolation F K = O .. J = C`, and its `conversion` and `spec` (`StringReader`).
#[derive(Clone, Debug)]
pub struct Interpolation {
    pub flag: String,
    pub open: String,
    pub open_kind: String,
    pub close: String,
    pub close_kind: String,
    /// `conversion K = B L`: `K`, `B`, `L`.
    pub conversion: Option<(String, String, String)>,
    /// `spec K = S`.
    pub spec: Option<(String, String)>,
}

/// `refuse "W" at A [if F | unless F] [X]` (`StringReader`): where the string reader refuses, as the escape `W` of the
/// walk's mask of `A` (`F_q`'s strings, or of three quotes or one: `if triple`), `&`ed with `X`. A name `Q…` in `X` is
/// each quote's (`Q`, `Q3_c`), at its strings' bytes.
#[derive(Clone, Debug)]
pub struct Refusal {
    pub why: String,
    pub at: RefuseAt,
    /// `if F` (true) or `unless F` (false); `F` a flag or `triple`.
    pub when: Option<(bool, String)>,
    pub expr: Option<Expr>,
}

/// Where a `refuse` holds (`Refusal`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefuseAt {
    /// Its opening quote (`o_str`).
    Open,
    /// Its bytes from its opener to its closer, an interpolation's code apart (`f_str`).
    Fill,
    /// Its text: its fill but its opener's bytes (`s_body`).
    Text,
    /// An escape's `E` (`esc`).
    Escape,
    /// A raw string's text whose bytes are all `E`s and the bytes they step over (`X`): the lean lexer then ends the
    /// string at its first `E`.
    RawBackslashes,
    /// An interpolation's opener or closer in the text not twice.
    BraceAlone,
    /// An interpolation's code, from its opener to the first end or spec of any interpolation (`icode`).
    Code,
    /// An interpolation's end: its closer, its spec's start, its conversion's first byte.
    End,
    /// An end straight after the interpolation's opener.
    EndEmpty,
    /// A spec's bytes (`f_spec`).
    Spec,
    /// A spec's first byte.
    SpecStart,
    /// Past the level's bound, or the nest's (its `else`).
    Deep,
}

/// `regions H nests O .. C depth D else E { … }`: a template's code holds brackets and templates of
/// its own, as the lean lexer's `interpolation_end` counts a template's braces and reads its
/// strings' templates (decision 0621). A stack of `D` levels, each a template or a bracket:
/// - a template's level opens at the byte after a close at a second closer (`or`, its `$`: the
///   template's `{`), of a plain kind or of a kind that `resumes` one (its kind's template);
/// - a bracket's opens at an `O` neither hidden nor a template's, where a level is open;
/// - the innermost level closes at a `C` not hidden. A kind with `after` opens only at such a
///   `C` that closes a template of a kind it names, as the lean lexer's string reader goes back
///   to its string at the template's `}`.
///
/// Past `D` levels, `E` holds (a refusal). With a nest, `after` reads the stack, not the last
/// template, and a kind that `resumes` names one kind.
#[derive(Clone, Debug)]
pub struct RegionNest {
    pub opener: Expr,
    pub closer: Expr,
    pub depth: u8,
    pub deep: String,
}

/// `regions H level O to C max N else D { … }`: from where a plain kind's region closes at its
/// `or` (a template opens) to where a kind that `resumes` closes at its own closer (its string
/// ends), each byte of `O` outside the regions adds one to the level and each of `C` takes one
/// away (none at zero). A kind with `after` opens only at level zero, as the lean lexer's
/// string reader takes back only the `}` its template's own `{` opened (`{a[1:2]}` has no
/// format spec, `{ {k: v} }` one template). An `O` past `N` (1 to 15) is `D`: the level stays
/// `N`. Not a fixed point of masks: the evaluator and the backends walk such regions (the
/// rounds' body makes `D` empty and counts no level).
///
/// `nest M depth A B` (after `max N`): templates nest, `M` (2 to 4) deep, as the lean lexer's
/// string stack does (`f"{f'{a}'}"`). A plain kind's region in a template's code closed at its
/// `or` opens a template inside it; the outer one's kind and level wait until the inner string
/// ends. One past `M` is `D` at its closer. `A` and `B` are the bits, low first, of each
/// region's depth at its opener: the templates around it (a kind that resumes: around its
/// string), which the token loop's records of strings open over a template's code are kept by.
#[derive(Clone, Debug)]
pub struct RegionLevel {
    pub opens: Expr,
    pub closes: Expr,
    pub max: u8,
    pub deep: String,
    /// `nest M depth A B`: `M`, and the depth bits' names.
    pub nest: Option<(u8, String, String)>,
}

/// A kind of region (`Regions`).
#[derive(Clone, Debug)]
pub struct Region {
    /// Its name `K`: the openers taken are `o_K`, the fill `f_K`.
    pub kind: String,
    pub opener: Expr,
    /// `O bytes N`: the opener's bytes (1 to 3), past which its closer is found: a raw string's
    /// `"""`, as the lean lexer looks for its closer from the opener's end (`string_end`).
    pub opens: u8,
    pub closer: Expr,
    /// `bytes N`: the closer's bytes, from its first (1 to 3).
    pub bytes: u8,
    /// `outside`: the closer is not the region's (a line comment's newline). One byte.
    pub outside: bool,
    /// `else E bytes M`: an opener with no byte of the closer after it anywhere in the file
    /// opens no region; it is `E`, `M` bytes from the opener's first, hidden after it.
    pub empty: Option<(String, u8)>,
    /// `or C2 [bytes M]`: a second closer, of `M` bytes (1 to 3). The region runs to the first
    /// byte of either; one of `C2` is `M` bytes, the others `bytes N` (a raw string's `"""`, or
    /// its template's `$`).
    pub or: Option<(Expr, u8)>,
    /// `after K …`: the region opens only where the last region closed at its second closer
    /// (`or`, a template's `$`) before its opener, of the kinds with no `after`, is one of `K …`:
    /// a template's tail goes back to the kind of string the template is in, as the lean lexer's
    /// string reader returns to its loop after the template's code. A region in the template's
    /// code, closed at its own closer, leaves it so. Such a kind has no `else` and no `outside`;
    /// the kinds it names have an `or`.
    pub after: Vec<String>,
    /// `resumes K …` in place of `after K …`: the same openers, and the region is the rest of
    /// the token whose region its template closed, as the lean lexer reads a string with its
    /// templates as one token (decision 0600). Its reader's read makes no record of its own: it
    /// ends that token's record, or, closed at its own second closer, leaves it open over the
    /// next template's code. Tier 2 reads the template's code's records inside the string's.
    pub resumes: bool,
    /// `nests D else E`: the region nests itself, as the lean lexer's `block_comment_end` counts
    /// a block comment's: in it, an opener (not at a closer) opens a level and a closer closes
    /// the innermost; the region closes at a closer with none open. A level opens at the byte
    /// after its opener's first, which is no closer (a `/*`'s `*`). `E`: the byte after an
    /// opener past `D` levels (1 to 15). No `or`, `outside`, `else` or `after`.
    pub nests: Option<(u8, String)>,
    /// `open K`: an opener with no closer after it anywhere in the file is a token of kind `K` to
    /// the file's end, as a lexer that finds no closer makes one bad token of the rest (`Bad`).
    /// Without it such a file is refused. Not with `else`, `outside` or an `or`. `K` is the
    /// lexer's error token: no rule takes it, `any` and `balanced` neither.
    pub open: Option<String>,
}

impl Regions {
    /// The `rounds until settled` body the regions mean:
    ///
    /// ```text
    /// mask K_later = next(back_fill(C, empty))       # a kind with `else`
    /// carry H      = empty
    /// mask o_K     = O & ~H [& K_later]
    /// mask E       = O & ~H & ~K_later                # with `else E`
    /// mask f_K     = fill(o_K, C)                     # `O bytes N`: C & ~prev(o_K) … & ~prev(o_K, N - 1)
    /// next H       = prev(f_K) | … | prev(f_K, N)     # `outside`: prev(f_K) & ~C
    ///              | prev(E) | … | prev(E, M - 1)
    /// ```
    ///
    /// With `or C2 bytes M`, the closer is `C | C2`, and the bytes past its first are counted
    /// from it: `c = prev(f_K) & ~f_K`, and `prev(f_K) | prev(c & ~C2) | … | prev(c & ~C2, N
    /// - 1) | prev(c & C2) | … | prev(c & C2, M - 1)`. A kind with `after A …`
    /// comes after the kinds with none, which it reads: its openers are where the last of
    /// their closers at a `C2` before (`c & C2`, `t_K`) is an `A`'s, `o_K = O & ~H &
    /// prev(fill(t_A | …, t_B | …))`, the `B`s the other kinds with an `or`. With a kind that
    /// `resumes`, a second carry `H_ended`: the places after its closes at its own closer
    /// (`prev(c & ~C2)`, the string ended), from the round before, among the `B`s and no opener.
    pub fn body(&self) -> Vec<Stmt> {
        let name = |s: &str| Expr::Name(s.to_string());
        let deep = self.level.iter().flat_map(|l| std::iter::once(l.deep.clone()).chain(l.nest.iter().flat_map(|n| [n.1.clone(), n.2.clone()]))).map(|d| Stmt::Mask(d, Expr::Empty));
        let and = |a: Expr, b: Expr| Expr::And(Box::new(a), Box::new(b));
        let not = |a: Expr| Expr::Not(Box::new(a));
        let call = |f: &str, args: Vec<Arg>| Expr::Call(f.to_string(), args);
        let prev = |e: &str, k: u8| if k == 1 { call("prev", vec![Arg::E(name(e))]) } else { call("prev", vec![Arg::E(name(e)), Arg::N(u64::from(k))]) };
        let mut out = Vec::new();
        for r in self.kinds.iter().filter(|r| r.empty.is_some()) {
            let later = call("next", vec![Arg::E(call("back_fill", vec![Arg::E(r.closer.clone()), Arg::E(Expr::Empty)]))]);
            out.push(Stmt::Mask(r.later(), later));
        }
        out.push(Stmt::Carry(self.hidden.clone(), Expr::Empty));
        let ended = format!("{}_ended", self.hidden);
        // With a nest the stack says where a template is open: no `ended`.
        let resumes = self.nest.is_none() && self.kinds.iter().any(|r| r.resumes);
        if resumes {
            out.push(Stmt::Carry(ended.clone(), Expr::Empty));
        }
        // The nest's levels from the round before (`RegionNest`): each level open, and open as a
        // template of each kind a kind with `after` names; at each byte, the innermost level open
        // before it (`in_j`), and the closer there that closes it (`pop_j`).
        let strings: Vec<String> = self.kinds.iter().filter(|r| r.after.is_empty() && r.or.is_some() && self.kinds.iter().any(|q| q.after.contains(&r.kind))).map(|r| r.kind.clone()).collect();
        let lv = |j: u8| format!("{}_lv{j}", self.hidden);
        let lvk = |j: u8, k: &str| format!("{}_lv{j}_{k}", self.hidden);
        let inner = |j: u8| format!("{}_in{j}", self.hidden);
        let pop = |j: u8| format!("{}_pop{j}", self.hidden);
        if let Some(n) = &self.nest {
            for j in 1..=n.depth {
                out.push(Stmt::Carry(lv(j), Expr::Empty));
                for k in &strings {
                    out.push(Stmt::Carry(lvk(j, k), Expr::Empty));
                }
            }
            out.push(Stmt::Mask(inner(0), not(prev(&lv(1), 1))));
            for j in 1..=n.depth {
                let open = prev(&lv(j), 1);
                let e = if j < n.depth { and(open, not(prev(&lv(j + 1), 1))) } else { open };
                out.push(Stmt::Mask(inner(j), e));
                out.push(Stmt::Mask(pop(j), and(and(n.closer.clone(), not(name(&self.hidden))), name(&inner(j)))));
            }
        }
        // The closes at a template's `$` of each kind that resumes one (with a nest): its kind's
        // template opens there.
        let mut resumed: Vec<(String, Expr)> = Vec::new();
        let mut ends: Option<Expr> = None;
        let mut hide: Option<Expr> = None;
        let mut or = |e: Expr| hide = Some(match hide.take() {
            Some(h) => Expr::Or(Box::new(h), Box::new(e)),
            None => e,
        });
        let plain: Vec<&Region> = self.kinds.iter().filter(|r| r.after.is_empty() && r.or.is_some()).collect();
        // Each plain kind's closers at its second closer: where a template opens.
        let mut templates: Vec<(String, Expr)> = Vec::new();
        let mut template_lasts: Vec<(String, Expr)> = Vec::new();
        // Where two kinds open a byte the walk opens the first listed that may: each kind's
        // opener excludes the earlier kinds' taken.
        let mut earlier: Option<Expr> = None;
        let any = |rs: Vec<&Region>, templates: &[(String, Expr)]| rs.iter().fold(None, |a: Option<Expr>, r| {
            let o = templates.iter().find(|t| t.0 == r.kind).map(|t| t.1.clone()).expect("verified: a kind before");
            Some(match a {
                Some(a) => Expr::Or(Box::new(a), Box::new(o)),
                None => o,
            })
        });
        for r in &self.kinds {
            let mut open = and(r.opener.clone(), not(name(&self.hidden)));
            if let (false, Some(n)) = (r.after.is_empty(), &self.nest) {
                // At a closer that closes a template of a kind it names.
                let mut at: Option<Expr> = None;
                for j in 1..=n.depth {
                    let named = r.after.iter().map(|k| prev(&lvk(j, k), 1)).reduce(|a, b| Expr::Or(Box::new(a), Box::new(b))).expect("verified: a kind named");
                    let x = and(name(&pop(j)), named);
                    at = Some(match at {
                        Some(a) => Expr::Or(Box::new(a), Box::new(x)),
                        None => x,
                    });
                }
                open = and(open, at.expect("a level"));
            } else if !r.after.is_empty() {
                let named = any(plain.iter().copied().filter(|k| r.after.contains(&k.kind)).collect(), &templates).expect("verified: a kind named");
                let others = any(plain.iter().copied().filter(|k| !r.after.contains(&k.kind)).collect(), &templates).unwrap_or(Expr::Empty);
                let others = if resumes { Expr::Or(Box::new(others), Box::new(name(&ended))) } else { others };
                open = and(open, call("prev", vec![Arg::E(call("fill", vec![Arg::E(named), Arg::E(others)]))]));
                if resumes {
                    open = and(open, not(name(&ended)));
                }
            }
            if let Some(e) = &earlier {
                open = and(open, not(e.clone()));
            }
            let taken = format!("taken_{}", r.kind);
            out.push(Stmt::Mask(taken.clone(), open));
            let open = name(&taken);
            earlier = Some(match earlier.take() {
                Some(e) => Expr::Or(Box::new(e), Box::new(open.clone())),
                None => open.clone(),
            });
            let o = format!("o_{}", r.kind);
            let f = format!("f_{}", r.kind);
            match &r.empty {
                Some((e, m)) => {
                    out.push(Stmt::Mask(o.clone(), and(open.clone(), name(&r.later()))));
                    out.push(Stmt::Mask(e.clone(), and(open, not(name(&r.later())))));
                    for k in 1..*m {
                        or(prev(e, k));
                    }
                }
                None => out.push(Stmt::Mask(o.clone(), open)),
            }
            match &r.nests {
                // A kind that nests itself: its levels from the round before (`K_lv{j}`), the
                // innermost open before each byte (`K_in{j}`); it closes at a closer with none open.
                Some((d, e)) => {
                    let klv = |j: u8| format!("{}_lv{j}", r.kind);
                    let kin = |j: u8| format!("{}_in{j}", r.kind);
                    for j in 1..=*d {
                        out.push(Stmt::Carry(klv(j), Expr::Empty));
                    }
                    out.push(Stmt::Mask(kin(0), not(prev(&klv(1), 1))));
                    for j in 1..=*d {
                        let open = prev(&klv(j), 1);
                        let e = if j < *d { and(open, not(prev(&klv(j + 1), 1))) } else { open };
                        out.push(Stmt::Mask(kin(j), e));
                    }
                    let past = r.closers_past(&o);
                    out.push(Stmt::Mask(f.clone(), call("fill", vec![Arg::E(name(&o)), Arg::E(and(past.clone(), name(&kin(0))))])));
                    // An opener in it, not at a closer (the lean lexer's closer comes first): its
                    // level opens at the byte after its first, never a closer. So a `prev` of the
                    // fill is on the way from every carry, though the opener reads ahead.
                    let inner = format!("{}_io", r.kind);
                    let io = and(r.opener.clone(), not(r.closers()));
                    out.push(Stmt::Mask(inner.clone(), and(call("prev", vec![Arg::E(io)]), prev(&f, 2))));
                    for j in 1..=*d {
                        let push = and(name(&inner), name(&kin(j - 1)));
                        let pop = and(past.clone(), name(&kin(j)));
                        out.push(Stmt::Next(klv(j), call("fill", vec![Arg::E(push), Arg::E(pop)])));
                    }
                    out.push(Stmt::Mask(e.clone(), and(name(&inner), name(&kin(*d)))));
                }
                None => out.push(Stmt::Mask(f.clone(), call("fill", vec![Arg::E(name(&o)), Arg::E(r.closers_past(&o))]))),
            }
            if r.outside {
                or(and(prev(&f, 1), not(r.closer.clone())));
            } else if let Some((c2, m)) = &r.or {
                let pk = |e: Expr, k: u8| call("prev", vec![Arg::E(e), Arg::N(u64::from(k))]);
                let c = and(prev(&f, 1), not(name(&f)));
                let (l, l2) = (and(c.clone(), not(c2.clone())), and(c, c2.clone()));
                // The template's closer's last byte (`or C2 bytes M`): its code opens after it.
                let last2 = if *m > 1 { pk(l2.clone(), *m - 1) } else { l2.clone() };
                if r.after.is_empty() {
                    templates.push((r.kind.clone(), l2.clone()));
                    template_lasts.push((r.kind.clone(), last2.clone()));
                }
                if r.resumes && self.nest.is_some() {
                    resumed.push((r.after[0].clone(), last2));
                }
                if r.resumes {
                    ends = Some(match ends.take() {
                        Some(e) => Expr::Or(Box::new(e), Box::new(l.clone())),
                        None => l.clone(),
                    });
                }
                or(prev(&f, 1));
                for k in 1..r.bytes {
                    or(pk(l.clone(), k));
                }
                for k in 1..*m {
                    or(pk(l2.clone(), k));
                }
            } else {
                for k in 1..=r.bytes {
                    or(prev(&f, k));
                }
            }
        }
        let hide = hide.unwrap_or(Expr::Empty);
        // With a nest, the levels read this round's hidden places (a `prev` on their way): the
        // carry's, at the fixed point.
        let now = format!("{}_now", self.hidden);
        if self.nest.is_some() {
            out.push(Stmt::Mask(now.clone(), hide.clone()));
        }
        out.push(Stmt::Next(self.hidden.clone(), hide));
        if resumes {
            out.push(Stmt::Next(ended, call("prev", vec![Arg::E(ends.unwrap_or(Expr::Empty))])));
        }
        if let Some(n) = &self.nest {
            let or2 = |a: Option<Expr>, b: Expr| Some(match a {
                Some(a) => Expr::Or(Box::new(a), Box::new(b)),
                None => b,
            });
            // Each string kind's template's `{`: the byte after a close at its `$`, past its last (`or C2 bytes M`).
            let mut all: Option<Expr> = None;
            for k in &strings {
                let mut c: Option<Expr> = template_lasts.iter().find(|t| t.0 == *k).map(|t| t.1.clone());
                for (q, e) in &resumed {
                    if q == k {
                        c = or2(c, e.clone());
                    }
                }
                let t = call("prev", vec![Arg::E(c.expect("a plain kind's template"))]);
                out.push(Stmt::Mask(format!("{}_t_{k}", self.hidden), t));
                all = or2(all, name(&format!("{}_t_{k}", self.hidden)));
            }
            let all = all.unwrap_or(Expr::Empty);
            out.push(Stmt::Mask(format!("{}_t", self.hidden), all));
            let t = name(&format!("{}_t", self.hidden));
            let bracket = and(and(n.opener.clone(), not(name(&now))), not(t.clone()));
            out.push(Stmt::Mask(format!("{}_b", self.hidden), bracket));
            let pushes = Expr::Or(Box::new(t.clone()), Box::new(name(&format!("{}_b", self.hidden))));
            for j in 1..=n.depth {
                let close = format!("{}_close{j}", self.hidden);
                out.push(Stmt::Mask(close.clone(), and(and(n.closer.clone(), not(name(&now))), name(&inner(j)))));
            }
            let pop = |j: u8| format!("{}_close{j}", self.hidden);
            for j in 1..=n.depth {
                // A template opens a level anywhere; a bracket only inside one.
                let at = if j == 1 { and(t.clone(), name(&inner(0))) } else { and(pushes.clone(), name(&inner(j - 1))) };
                let push = format!("{}_push{j}", self.hidden);
                out.push(Stmt::Mask(push.clone(), at));
                out.push(Stmt::Next(lv(j), call("fill", vec![Arg::E(name(&push)), Arg::E(name(&pop(j)))])));
                for k in &strings {
                    let tk = and(name(&push), name(&format!("{}_t_{k}", self.hidden)));
                    out.push(Stmt::Next(lvk(j, k), call("fill", vec![Arg::E(tk), Arg::E(name(&pop(j)))])));
                }
            }
            out.push(Stmt::Mask(n.deep.clone(), and(pushes, name(&inner(n.depth)))));
        }
        out.extend(deep);
        out
    }
}

impl Region {
    /// The name of its `else`'s mask: whether a byte of the closer comes after a byte.
    pub fn later(&self) -> String {
        format!("{}_later", self.kind)
    }

    /// Its closers past an opener's bytes (`opens`), from its openers `o`: `C & ~prev(o) & …
    /// & ~prev(o, N - 1)`, its `closers` with an opener of one byte.
    pub fn closers_past(&self, o: &str) -> Expr {
        (1..self.opens).fold(self.closers(), |c, k| {
            let p = if k == 1 { Expr::Call("prev".into(), vec![Arg::E(Expr::Name(o.to_string()))]) } else { Expr::Call("prev".into(), vec![Arg::E(Expr::Name(o.to_string())), Arg::N(u64::from(k))]) };
            Expr::And(Box::new(c), Box::new(Expr::Not(Box::new(p))))
        })
    }

    /// Its closers: `C`, or `C | C2` with `or C2`.
    pub fn closers(&self) -> Expr {
        match &self.or {
            Some((c2, _)) => Expr::Or(Box::new(self.closer.clone()), Box::new(c2.clone())),
            None => self.closer.clone(),
        }
    }

    /// The last bytes of its closers from their first bytes `c` (a mask at their first
    /// bytes): `N - 1` bytes on, or `M - 1` where `C2` holds (`or C2 bytes M`).
    pub fn closer_last(&self, c: Expr) -> Expr {
        let and = |a: Expr, b: Expr| Expr::And(Box::new(a), Box::new(b));
        let not = |a: Expr| Expr::Not(Box::new(a));
        match &self.or {
            Some((c2, m)) => Expr::Or(Box::new(prev(and(c.clone(), not(c2.clone())), self.bytes - 1)), Box::new(prev(and(c, c2.clone()), m - 1))),
            None => prev(c, self.bytes - 1),
        }
    }
}

#[derive(Clone, Debug)]
pub enum UClass {
    Table(String, String),
    Points(Vec<(u32, u32)>),
}

#[derive(Clone, Debug, Default)]
pub struct MachineDef {
    pub events: Vec<(String, Expr)>,
    pub states: Vec<String>,
    pub groups: Vec<(String, Vec<String>)>,
    pub start: String,
    pub finals: Vec<String>,
    /// (state, symbols, target); a symbol `any` matches every symbol not listed for the state.
    pub rules: Vec<(String, Vec<String>, String)>,
}

/// A tree rule's content (docs/parser-generators/18-tree-as-grammar.md §1): what a node spans,
/// as tree-sitter's `grammar.js` states it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Gram {
    /// A quoted token: a keyword's kind, `'{'`.
    Lit(String),
    /// A token kind, a node or a choice, by name.
    Sym(String),
    Seq(Vec<Gram>),
    Alt(Vec<Gram>),
    /// `[A]`.
    Opt(Box<Gram>),
    /// `A*`.
    Star(Box<Gram>),
    /// `A+`.
    Plus(Box<Gram>),
    /// `f: A`: the node `A` gives has field `f`.
    Field(String, Box<Gram>),
    /// `retag K A`: on entering `A`, the innermost open node becomes a `K` (its kind decided by
    /// the token `A` starts with).
    Retag(String, Box<Gram>),
    /// `retag K inner G A`: on entering `A`, the node the innermost open node, a wrap, holds
    /// first (the node it moved) takes field `G` (`a: int` a `typed_parameter`, its name of no
    /// field; `a: int = 1` a `typed_default_parameter`, its name `name`).
    Inner { field: String, body: Box<Gram> },
    /// `merge 'K' A`, `A` a token: its leaf and the leaf just before it become one leaf of kind
    /// `K`, from the first's start to its end (`.` and `decl`, `.decl`).
    Merge(String, Box<Gram>),
    /// `wrap K F [as M] REST…` (`K` a name or quoted): a node `K` around the node just made at this level (the last
    /// child of the innermost open node) and what `REST` matches. `K` takes the moved node's
    /// field and its slot; the moved node takes field `F` (`_`: none), with `as M` kind `M`, and
    /// with `in S`: the moved node's slot, supertype `S` (none without it; decision 0698).
    Wrap { kind: String, field: Option<String>, moved: Option<String>, slot: Option<String>, body: Box<Gram> },
    /// `balanced K OPEN CLOSE`: one leaf of kind `K` from an `OPEN` token through its matching
    /// `CLOSE` (pairs inside counted), every token between part of its text.
    Balanced { kind: String, open: String, close: String },
    /// `any [except 'A' …]`: a token of any kind the grammar may see but those listed (marks
    /// and extras aside); with `merge K` or `as K`, a raw text's.
    Any(Vec<String>),
    /// `relabel F [as M] [inner G] REST`: the node just made at this level takes field `F`
    /// (`_`: keeps its own) and kind `M`, and the node its wrap holds first takes field `G`;
    /// `REST` follows; no node around it.
    Relabel { field: Option<String>, moved: Option<String>, inner: Option<String>, body: Box<Gram> },
    /// `fold K REST`: at the token `REST` starts with, the node open at this level holds two
    /// leaves and nothing else; they become one leaf of kind `K`, with the first one's field.
    Fold { kind: String, body: Box<Gram> },
    /// `A as K`, `A` a token: its leaf has kind `K` (`identifier as variable`).
    As(String, Box<Gram>),
    /// `reread R REST`: at the token `REST` starts with, the node just made at this level and
    /// every node inside it are read by reading `R` (a `reading` statement), as the tree of
    /// another rule: a cover grammar's node, once the token after it says which it is.
    Reread { reading: String, body: Box<Gram> },
    /// `with F A`, `without F A`, `A` a nested rule: its level, and the levels it calls, run
    /// with flag `F` set (`with`) or clear; the caller's flags are its own again after it.
    Flag { flag: String, set: bool, body: Box<Gram> },
    /// `unless F A`: `A` where flag `F` is clear; where it is set, as if `A` were not there.
    Unless { flag: String, body: Box<Gram> },
    /// `leaf K R`: one leaf of kind `K` over the tokens rule `R` reads, as the lean parser reads a JSON object's braces
    /// and checks its text. `R` and the rules it reaches are choices of tokens and rules, and make no node
    /// (`desugar_leaves`).
    Leaf { kind: String, rule: String },
}

/// What a `reading` does with a node of a kind it names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadKind {
    /// `K` or `K as M`: the node stays, of kind `M` (its own, for `K`); the nodes inside it are
    /// read too.
    As(String),
    /// `K gone`: the node goes, and the nodes inside it take its place; they are read too.
    Gone,
    /// `keep K`: the node stays as it is, with every node inside it, unread.
    Keep,
}

/// `reading NAME = ITEM, …`: how `reread` reads a node and the nodes inside it. A node of a
/// kind no item names refuses the file (an extra's leaf aside, which stays as it is). A node
/// read, not the first, with a field that `field F as G` names takes field `G`.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Reading {
    pub kinds: Vec<(String, ReadKind)>,
    pub fields: Vec<(String, String)>,
    /// `root gone`, `root as M`: what becomes of the node read itself, whatever its kind; the
    /// kinds then name only the nodes inside it.
    pub root: Option<ReadKind>,
}

/// What a `speculate` statement states (decision 0654).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Speculation {
    /// `gap ends`: every token ends at the next token's start less the blanks (`skip`) before it, or
    /// at the file's end less them (decision 0411's claims).
    GapEnds,
}

#[derive(Clone, Debug)]
pub enum Stmt {
    Lexer(String),
    Class(String, Vec<(u32, u32)>),
    Mask(String, Expr),
    Reflect { name: String, a: Expr, an: String, b: Expr, bn: String, reset: Option<Expr>, start_lane: bool },
    /// A count with a floor at 0 and a declared bound: above `max`, an error (a rejection
    /// inside `hypotheses`), and the count stays at `max + 1`.
    Count { name: String, up: Expr, down: Expr, reset: Option<Expr>, max: u32 },
    /// `number N = …`: a value per byte (`NExpr`).
    Number(String, NExpr),
    Machine(String, MachineDef),
    Block { name: String, params: Vec<String>, body: Vec<Stmt> },
    Inst { name: String, template: String, args: Vec<Expr> },
    Hyp { name: String, split: Expr, lanes: Vec<String>, body: Vec<Stmt> },
    Reject(String, Expr),
    Exit(String),
    /// At most `n` rounds. `until settled`: a backend may stop once a round changes no carry;
    /// without it, every round runs. Either way the values are the same. With no `n`
    /// (`rounds until settled`), the fixed point itself: the body must be strictly causal
    /// (`strictly_causal`), so it always settles, a byte more each round at least.
    ///
    /// `regions H { … }` is one too: its body is made from its regions (`Regions::body`), and
    /// `regions` keeps them, for a backend that walks them (a CPU's micro-lexers) instead.
    Rounds { n: Option<usize>, settle: bool, body: Vec<Stmt>, regions: Option<Regions> },
    Carry(String, Expr),
    Next(String, Expr),
    Ucode { over: Expr, classes: Vec<(String, UClass)> },
    /// `token K = start S [through T | last L | run R | pair P]`: a token at each bit of `S`,
    /// running through `T`'s bytes, or ending at the first bit of `L` at or after its start (a
    /// tier-1 mask: no fill, docs/final-shape/decisions/0071). `run R`: its first byte, then the
    /// bytes of `R` after it in a row; `pair P`: one byte, two where `P` holds at its start. Both
    /// are their `last` mask too (`TokenRule::last`), and a CPU ends the token at its start by
    /// the rule (decision 0177), with no last mask.
    Token { kind: String, start: Expr, through: Option<Expr>, last: Option<Expr>, rule: Option<TokenRule> },
    Keywords { kind: String, words: Vec<(Vec<u8>, Option<String>)>, soft: Vec<Vec<u8>>, required: bool },
    Skip(Expr),
    /// `prefix B …`: a file that starts with these bytes (one to eight) is read from after them,
    /// as a lexer strips a byte order mark before its loop (decision 0335). Its bytes are outside
    /// the stream: no class, `~` or token has them, the stream's first byte is the one after
    /// them, and positions stay the file's.
    Prefix(Vec<u8>),
    /// `long N`: a record whose next record starts more than `N` bytes after it (or the file's end, where none
    /// follows) has its token walked apart from the others, in pieces that a GPU's threads walk together. A size
    /// from which a token's walk is shared out: no meaning for the language, and none of the code's shape.
    Long(u32),
    Error(String, Expr),
    /// `error "WHY" by tokens when E`: an error whose bytes are the ones the token loop refuses
    /// at (decision 0177): a first byte no token begins with, a reader's region open at the
    /// file's end or with no opener there. On the CPU the loop refuses them; elsewhere `E` is a
    /// mask, as an error's. `escape "WHY" by tokens when E` too, its reason `escape: WHY`.
    TokenError(String, Expr),
    /// `escape "WHY" when E`: a construct the lexer does not handle; a file with a bit of `E` goes
    /// to tree-sitter. Unlike an error, it does not say the file is malformed.
    Escape(String, Expr),
    /// `assume "WHY" at starts NAME = E` (decision 0607): a fact the grammar's writer knows of the
    /// token loop, that mask `NAME` is `E` at every byte a token starts at. It changes no mask: a
    /// lexer that reads tokens one at a time reads `NAME` there as `E`. The compiler proves it
    /// where it can (the prover, its answers cached by content, 0414); else a test build checks it
    /// at every token.
    ///
    /// `assume "WHY" in KIND NAME = E`: in every token of the kind, after its start through the byte
    /// its run ends at, mask `NAME` reads as `E`: the token's rule is read with `E` for it.
    Assume { why: String, scope: Option<String>, name: String, expr: Expr },
    /// `assume "WHY" at ends NAME`: mask `NAME` holds only at the last byte of a token that
    /// reads a region, so the token loop knows it there, from the region it read (a template's
    /// `{`, after its string's `${`), and a fill from the byte after it (`fill(prev(NAME), E)`) is
    /// the loop's to keep, from that token to the next byte of `E`.
    AssumeEnds { why: String, name: String },
    /// `speculate "WHY" FACT` (decision 0654): a fact the compiler uses with no proof, which every
    /// build checks while it runs: a file where it fails is refused, as an `escape` refuses it, and
    /// goes to the fallback. Sound in every build (an `assume` is checked by test builds only); a
    /// fact false on many files costs their fallbacks. It changes no mask.
    Speculate { why: String, fact: Speculation },
    /// `escape "WHY" at KIND when count(E) at least N` (or `run(E)`): a test of each token of
    /// the kind over its own bytes, as a lexer checks a token it reads (decision 0177): `count`,
    /// `E`'s bits in the token at least `N`; `run`, `E` at each of its first `N` bytes (the token
    /// that long at least). A token that passes it sends the file to the fallback.
    TokenEscape { why: String, kind: String, test: TokenTest, expr: Expr, least: u32 },
    /// `tree NAME { … }`: the statements that say where each node starts and ends
    /// (docs/parser-generators/13-tape-on-the-gpu.md).
    Tree { name: String, body: Vec<Stmt> },
    /// `node KIND [nested] = G`: a node of the kind spans what `G` matches; the first is the
    /// root. `nested`: it may contain itself, and runs on a stack frame (doc 18 §1).
    /// `whole`: the root spans the whole file, from byte 0, and may hold no token. `whole
    /// padded`: from its first token or comment (none: the file's end), as tree-sitter's root
    /// starts past the file's leading blanks, its padding. `attached`: it starts where the record
    /// before its first token ends (a comment's included), not at that token, as tree-sitter's
    /// match body starts at its `:`'s end.
    Node { kind: String, nested: bool, attached: bool, whole: bool, padded: bool, body: Gram },
    /// `choice NAME [supertype S] = A | B …`: no node of its own; each alternative's node has
    /// supertype `S`.
    /// `choice N [supertype S] [nested] = …`: `nested`, a level of its own, called where it is
    /// used (it may use itself), with no node of its own.
    Choice { name: String, supertype: Option<String>, nested: bool, body: Gram },
    /// `check KIND = G`: each token of the kind (after `keywords`) must match `G` over its bytes,
    /// a grammar whose names are byte classes and whose literals are bytes; one that does not
    /// sends the file to tree-sitter. Tier 2 checks it in the token's arm, as simdjson's stage 2
    /// parses a number (doc 18 §4).
    Check { kind: String, body: Gram },
    /// `extra KIND …`: nodes of these kinds carry the extra flag.
    Extra(Vec<String>),
    /// `mark KIND = E`: a token of no width before the first grammar token that starts at or
    /// after each bit of `E`; several bits before one token are one mark, and marks of several
    /// kinds before one token come in the order they are declared. `, end`: the end of the file
    /// has it too, after the last token. `unless after W …`: a mark whose grammar token before
    /// (the extras passed over) is one of these words is none, as lean's parser asks whether a
    /// `,` ends the line before (decision 0177). `, else escape "WHY"`: a bit with no grammar
    /// token at or after it (past the last one's start) sends the file to the fallback.
    ///
    /// `, at KIND when TEST` and `, after KIND when TEST` (`MarkCheck`): a token of the kind
    /// that passes the test (a token escape's, `TokenEscape`) is a bit of the mark at its first
    /// byte (`at`) or at the byte after its last (`after`), as a lexer marks what it reads.
    ///
    /// `, settles`: where the grammar takes it, the extras before its bit (since the grammar token
    /// before) stay in the nodes its arm closes, and those after it go after them, as
    /// tree-sitter-kotlin's scanner makes a line break the statement's semicolon: a comment on a
    /// statement's line is the statement's.
    ///
    /// `, ends`: a hidden mark that a level which may end where it holds, and does not take it,
    /// ends at, for its caller to take: tree-sitter's scanner gives its semicolon wherever one is
    /// valid, before the token after it, which the level might read on (`a` then `b` on the next
    /// line is two statements, not an infix call).
    ///
    /// `, before A B …` and `, unless before A B …` (decision 0416): the tokens from the one the
    /// mark is before, as a token mark's run (`tokens`), as a parser asks of the tokens it peeks
    /// at. `next` holds them, each with whether it is an `unless`: the mark holds where no
    /// `unless before` does and, if it has a `before`, one of them does.
    ///
    /// `, drops [unless] after A … before B …` (with `settles`; `GapPattern`): where its arm runs
    /// at a token where the question holds, the extra pending last is dropped, as the lean
    /// lexer's `asi` loses the comment it swallows into the semicolon (decision 0416).
    ///
    /// `, loses [unless] after A … before B …`: where a level asks for the mark at a token where
    /// the question holds, the extra pending last is of no width, at the token's start: the lean
    /// lexer's `asi` reads a block comment that starts the line through, finds that the line goes
    /// on, and tree-sitter loses the comment's bytes (its `lost`; decision 0451). It holds only
    /// where the mark does not. Each clause is one entry; a mark's entries together decide.
    ///
    /// `, refuses [unless] after A … [before B …]`: where a level asks for the mark at a token
    /// where the question holds, the file is refused, as where the lean lexer's `asi` reads what
    /// the grammar does not say yet (decision 0451). `, refuses taken …`: only where a level takes
    /// the mark (it holds there), as the lean lexer's `asi` reads on in a constructor's context.
    ///
    /// `, passes M`: taken, it passes mark `M` too, though `M` comes after it: a mark tested
    /// before `M` where both hold (an annotation's line break before `semi`), which leaves no
    /// `M` at the token, as a line break that is no semicolon leaves none.
    ///
    /// `, deeper` and `, shallower` (decision 0698): the column of the token the mark is before
    /// past the asking level's indent, or less than it (`Column`). Each level that asks for the
    /// mark asks with its own indent (`indented`).
    Mark { kind: String, at: Expr, end: bool, unless: Vec<Vec<u8>>, unplaced: Option<String>, checks: Vec<MarkCheck>, settles: bool, ends: bool, next: Vec<(bool, Vec<Vec<TokenElem>>)>, drops: Vec<GapPattern>, loses: Vec<GapPattern>, refuses: Vec<GapPattern>, refuses_taken: Vec<GapPattern>, passes: Vec<String>, column: Option<Column> },
    /// `mark KIND = tokens [after E] E …` (decision 0129): a mark before a token that begins a
    /// run of tokens, each one of an element's choices (`|`): a token kind (a name) or a word
    /// (a string), the extras between them skipped. `after`: the token before is one of
    /// `before`'s, or (`after ~E`) none of them, or no token at all. The mark is at the first
    /// element's token. `, before E …`: another run that holds it, any one of them (decision
    /// 0633); `, unless before E …`: none where one of these runs is the tokens from the mark's
    /// on, as a mark's (`Mark::next`).
    TokenMark { kind: String, before: Vec<TokenElem>, seq: Vec<Vec<TokenElem>>, next: Vec<(bool, Vec<Vec<TokenElem>>)> },
    /// `hidden KIND …` (in a tree): marks taken where the grammar can take them and skipped
    /// elsewhere. A mark not hidden, where the grammar can not take it, refuses the file.
    Hidden(Vec<String>),
    /// `untaken KIND …` (in a tree): tokens no rule takes, the lexer's errors, as a region's `open K`
    /// is: `any` and `balanced` take them no more than a rule does, as the lean parser fails at a
    /// `Bad` where it reads any token.
    Untaken(Vec<String>),
    /// `refuse MARK in LEVEL …` (in a tree): a hidden mark that refuses the file between a
    /// nested level's first token and its last (`json_bad` in a JSON document's levels).
    Refuse { mark: String, levels: Vec<String> },
    /// `reading NAME = ITEM, …` (in a tree): a way to read a made node (`reread`).
    Reading { name: String, reading: Reading },
    /// `remember CHOICE …` (in a tree): choices of tokens whose token is remembered at its
    /// level; `as CHOICE` (and a reading's `K as CHOICE`) then names that token's kind. A nested
    /// level starts with its caller's and gives it back when it ends.
    Remember(Vec<String>),
    /// `indented RULE …` (in a tree, decision 0698): nested levels that hold an indent of their
    /// own, the column of their first token. Every other level holds its caller's (the root's
    /// is 0), as a remembered word is held: a mark's `deeper` and `shallower` compare with it.
    Indented(Vec<String>),
    /// `flag F …` (in a tree): flags a level runs with (`with F A`, `unless F A`), clear in the
    /// root's.
    Flags(Vec<String>),
    /// `implied RULE 'A' …` (in a tree): the tokens written `'A'` in rule `RULE`'s own body (not
    /// in the rules it uses) make no leaf: the grammar implies them, so a named-only tape leaves
    /// them out (`docs/parser-generators/32-named-only-rr-tapes.md`). The parser marks each one
    /// `A as IMPLIED`; the statement stays, for the record.
    Implied { rule: String, tokens: Vec<String> },
    /// `recover NODE at P, past P, …` (in a tree): `NODE`'s repetition is a file's statement loop, as a
    /// hand-written parser's. A statement that fails is cut back to its first token and made one ERROR
    /// leaf, from that token to the resume point: the first token after it where an `at` pattern holds,
    /// or past the first where a `past` pattern holds (decision 0650).
    Recover { node: String, clauses: Vec<RecoverClause> },
    /// `ending RULE K as M [inner G]`, `ending RULE K refused` (in a tree): where nested level `RULE` ends, the node
    /// made last at it, where it is a `K`, becomes an `M`, with no field of its own (its call's, where it returns, as
    /// `decide`'s), the node its wrap holds first taking field `G`; or the file is refused (`refused`). The lean
    /// parser's question after a call: `literal`'s `retag_atom` where its `term` was a call alone, a negation's
    /// failure where its operand was a comparison (decision 0668).
    Ending { rule: String, kind: String, ending: Ending },
}

/// A mark's question of the column of the token it is before, against the asking level's indent
/// (`Stmt::Indented`, decision 0698).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Column {
    /// `, deeper`: past the indent.
    Deeper,
    /// `, shallower`: less than the indent.
    Shallower,
}

/// What `ending` does with the node made last where its level ends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ending {
    /// `as M [inner G]`: the node becomes an `M`, its field its call's, and the node its wrap holds first takes `G`.
    Relabel { moved: String, inner: Option<String> },
    /// `refused`: the file is refused (a statement, where the grammar recovers).
    Refused,
}

/// One of `recover`'s patterns: `at` (the resume point at its first token) or `past` (past it), its
/// tokens (each a choice, as a token mark's), and `first`: its first token first on its line (only
/// blanks before it since a line terminator of the language).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecoverClause {
    pub past: bool,
    pub first: bool,
    pub seq: Vec<Vec<TokenElem>>,
}

/// The kind `implied` gives a token (`A as IMPLIED`): it makes no leaf.
pub const IMPLIED: &str = "\u{0}implied";
/// An `implied` token written as its kind (`implied R K`), not its text: this before the kind.
const IMPLIED_KIND: &str = "\u{1}";
/// The kind `drop` gives the node just made at this level (`relabel _ as GONE`): it goes.
pub const GONE: &str = "\u{0}gone";
/// The field `decide` gives the node just made at this level: none of its own, the one its call sets where it
/// returns.
pub const DECIDED: &str = "\u{0}decided";

/// Each `implied RULE 'A' … K …` of a tree's body, applied: its tokens in `RULE`'s own body
/// marked `A as IMPLIED`, each written `'A'` or a token kind `K` (a character's content, whose
/// bytes the character's node spans). A token not written there is an error.
fn apply_implied(body: &mut [Stmt]) -> Result<(), String> {
    fn mark(g: &mut Gram, tokens: &[String], found: &mut Vec<bool>) {
        match g {
            Gram::Lit(t) => {
                if let Some(i) = tokens.iter().position(|x| x == t) {
                    found[i] = true;
                    *g = Gram::As(IMPLIED.into(), Box::new(Gram::Lit(t.clone())));
                }
            }
            Gram::Sym(k) => {
                if let Some(i) = tokens.iter().position(|x| x.strip_prefix(IMPLIED_KIND) == Some(k.as_str())) {
                    found[i] = true;
                    *g = Gram::As(IMPLIED.into(), Box::new(Gram::Sym(k.clone())));
                }
            }
            // A token given a kind of its own, or merged, is a node's: not implied.
            Gram::As(..) | Gram::Merge(..) | Gram::Balanced { .. } | Gram::Any(_) | Gram::Leaf { .. } => {}
            Gram::Seq(gs) | Gram::Alt(gs) => gs.iter_mut().for_each(|g| mark(g, tokens, found)),
            Gram::Opt(a) | Gram::Star(a) | Gram::Plus(a) | Gram::Field(_, a) | Gram::Retag(_, a) | Gram::Inner { body: a, .. } => mark(a, tokens, found),
            Gram::Wrap { body, .. } | Gram::Relabel { body, .. } | Gram::Fold { body, .. } | Gram::Reread { body, .. } | Gram::Flag { body, .. } | Gram::Unless { body, .. } => mark(body, tokens, found),
        }
    }
    let implied: Vec<(String, Vec<String>)> = body.iter().filter_map(|s| if let Stmt::Implied { rule, tokens } = s { Some((rule.clone(), tokens.clone())) } else { None }).collect();
    for (rule, tokens) in implied {
        let mut found = vec![false; tokens.len()];
        let mut any = false;
        for s in body.iter_mut() {
            match s {
                Stmt::Node { kind: name, body, .. } | Stmt::Choice { name, body, .. } if *name == rule => {
                    any = true;
                    mark(body, &tokens, &mut found);
                }
                _ => {}
            }
        }
        if !any {
            return Err(format!("implied {rule}: no such rule"));
        }
        if let Some(i) = found.iter().position(|f| !f) {
            return Err(format!("implied {rule}: {:?} is not written in it", tokens[i].trim_start_matches(IMPLIED_KIND)));
        }
    }
    Ok(())
}

impl Stmt {
    /// Names this statement defines, recursively through `rounds` and `hypotheses` (which do not
    /// open a scope). Blocks and instances define their own namespaces.
    pub fn defines(&self, out: &mut Vec<String>) {
        match self {
            Stmt::Class(n, _) | Stmt::Mask(n, _) | Stmt::Machine(n, _) | Stmt::Carry(n, _) => out.push(n.clone()),
            Stmt::Reflect { name, .. } | Stmt::Count { name, .. } | Stmt::Number(name, _) => out.push(name.clone()),
            Stmt::Rounds { body, .. } | Stmt::Hyp { body, .. } => body.iter().for_each(|s| s.defines(out)),
            Stmt::Ucode { classes, .. } => classes.iter().for_each(|c| out.push(c.0.clone())),
            _ => {}
        }
    }
}

const PUNCT: [&str; 19] = ["->", "-", "..", "(", ")", "[", "]", "{", "}", ",", "=", "|", "&", "^", "~", ".", "*", ":", "+"];

fn lex(src: &str) -> Result<Vec<Tok>, String> {
    let b = src.as_bytes();
    let mut out = vec![];
    let mut i = 0;
    let mut line = 1;
    while i < b.len() {
        let c = b[i];
        if c == b'\n' {
            out.push(Tok::Nl);
            line += 1;
            i += 1;
        } else if c == b' ' || c == b'\t' || c == b'\r' {
            i += 1;
        } else if c == b'#' {
            while i < b.len() && b[i] != b'\n' {
                i += 1
            }
        } else if c == b'\'' || c == b'"' {
            let q = c;
            i += 1;
            let mut s = vec![];
            while i < b.len() && b[i] != q {
                if b[i] == b'\\' && i + 1 < b.len() {
                    i += 1;
                    s.push(match b[i] {
                        b'n' => b'\n',
                        b't' => b'\t',
                        b'r' => b'\r',
                        b'f' => 0x0c,
                        b'0' => 0,
                        x => x,
                    });
                } else {
                    s.push(b[i])
                }
                i += 1;
            }
            if i >= b.len() {
                return Err(format!("line {line}: unterminated string"));
            }
            i += 1;
            out.push(Tok::Str(s));
        } else if c == b'U' && b.get(i + 1) == Some(&b'+') {
            let mut j = i + 2;
            while j < b.len() && b[j].is_ascii_hexdigit() {
                j += 1
            }
            out.push(Tok::UPlus(u32::from_str_radix(&src[i + 2..j], 16).map_err(|e| format!("line {line}: {e}"))?));
            i = j;
        } else if c.is_ascii_digit() {
            let mut j = i;
            let v = if src[i..].starts_with("0x") {
                j += 2;
                while j < b.len() && b[j].is_ascii_hexdigit() {
                    j += 1
                }
                u64::from_str_radix(&src[i + 2..j], 16)
            } else {
                while j < b.len() && b[j].is_ascii_digit() {
                    j += 1
                }
                src[i..j].parse()
            };
            out.push(Tok::Int(v.map_err(|e| format!("line {line}: {e}"))?));
            i = j;
        } else if c.is_ascii_alphabetic() || c == b'_' {
            let mut j = i;
            while j < b.len() && (b[j].is_ascii_alphanumeric() || b[j] == b'_') {
                j += 1
            }
            out.push(Tok::Ident(src[i..j].to_string()));
            i = j;
        } else if let Some(p) = PUNCT.iter().find(|p| src[i..].starts_with(**p)) {
            out.push(Tok::P(p));
            i += p.len();
        } else {
            return Err(format!("line {line}: unexpected {:?}", c as char));
        }
    }
    // Join continued lines.
    let mut joined: Vec<Tok> = vec![];
    let mut depth = 0i32;
    for (k, t) in out.iter().enumerate() {
        match t {
            Tok::P("(") | Tok::P("[") => depth += 1,
            Tok::P(")") | Tok::P("]") => depth -= 1,
            _ => {}
        }
        if *t == Tok::Nl {
            let prev_cont = matches!(joined.last(), Some(Tok::P("|" | "&" | "^" | "~" | "," | "=" | "->" | "(")));
            let next = out[k + 1..].iter().find(|t| **t != Tok::Nl);
            // A node's `also` and `end` may start lines of their own: no statement starts so.
            let next_cont = matches!(next, Some(Tok::P("|" | "&" | "^")) | Some(Tok::Str(_)) | Some(Tok::Int(_)) | Some(Tok::UPlus(_)))
;
            if depth > 0 || prev_cont || next_cont || joined.last() == Some(&Tok::Nl) || joined.is_empty() {
                continue;
            }
        }
        joined.push(t.clone());
    }
    Ok(joined)
}

struct P {
    t: Vec<Tok>,
    i: usize,
    /// The regions read so far (`regions`), for a token's `read` (`TokenRule::Read`).
    regions: Vec<Region>,
    /// Statements the one just read needs before it: a `pairs`' classes, one a byte, each made
    /// once (`classed`).
    before: Vec<Stmt>,
    /// Statements the one just read makes after it: a region's parts' tokens (`Parts::rows`).
    after: Vec<Stmt>,
    classed: Vec<u8>,
    /// The `pairs` read so far, by name, for a token's `pair` (`TokenRule::Pairs`).
    pair_sets: Vec<(String, Vec<Vec<u8>>, bool)>,
    /// The classes read so far, by name, and the `check`s: a part read by its check (`Parts::checked`) reads its
    /// grammar's bytes.
    classes: Vec<(String, Vec<(u32, u32)>)>,
    checks: Vec<(String, Gram)>,
    /// The kinds of the parts read by their checks: their `check` statements are the parts', not a token's.
    part_checks: Vec<String>,
    /// The string readers read so far (`StringReader`), for a token's `read R`.
    readers: Vec<StringReader>,
}

type R<T> = Result<T, String>;

/// A kind as a grammar writes it: a name, else a quoted literal (`'\\'`).
fn kind_lit(k: &str) -> String {
    if !k.is_empty() && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        k.to_owned()
    } else {
        format!("'{}'", k.replace('\\', "\\\\").replace('\'', "\\'"))
    }
}

/// For the IR's tests of its backward pass (decision 0416): the masks and numbers named in
/// `names`, each written `fill(…)`, made `back_fill(…)`, as a region's `else` makes one
/// (`Regions::body`). A grammar can not write `back_fill`; the IR keeps the operation.
pub fn backward(mut stmts: Vec<Stmt>, names: &[&str]) -> Result<Vec<Stmt>, String> {
    fn made(stmts: &mut [Stmt], name: &str) -> bool {
        stmts.iter_mut().any(|s| match s {
            Stmt::Mask(n, Expr::Call(f, _)) if n == name && f == "fill" => {
                *f = "back_fill".into();
                true
            }
            Stmt::Number(n, NExpr::Fill { back, .. }) if n == name => {
                *back = true;
                true
            }
            Stmt::Rounds { body, .. } => made(body, name),
            _ => false,
        })
    }
    for name in names {
        if !made(&mut stmts, name) {
            return Err(format!("no `fill` named `{name}`"));
        }
    }
    Ok(stmts)
}

/// Why `back_fill` is refused, and what to write instead (decision 0416).
pub const BACK_FILL_REMOVED: &str = "`back_fill` is removed from Bitlex (decision 0416). A value at a byte that is made from the \
bytes after it needs a pass backward over the whole file, and the lean parsers never make one: they look ahead from \
where they stand, and only where they need to. Write what the back fill asks, at the token:
  - the next token, or a run of tokens from here: a token mark, `mark K = tokens [after E] A B ...`, \
which tier 2 tests at the token, as a parser peeks; a run of choices is `(A | B)*`;
  - a gap mark that the token after the gap decides: `mark K = E, before A | B ...` or \
`mark K = E, unless before A | B ...`, which tier 2 tests at that token, as a scanner asks of the next token;
  - the token's own later bytes: a test of the token, `escape \"WHY\" at KIND when count(E) at least N`, \
or a mark's `at KIND when ...`;
  - what the text is inside (a class's header, a declaration's run up to its `(`): the tree's rules, \
which carry it as a parser carries its state.
The IR keeps its backward pass: a region's `else` makes one, and the IR's tests reach it through \
`syntax::backward`.";

impl P {
    fn peek(&self) -> Option<&Tok> {
        self.t.get(self.i)
    }
    fn peek_at(&self, k: usize) -> Option<&Tok> {
        self.t.get(self.i + k)
    }
    fn err<T>(&self, what: &str) -> R<T> {
        let ctx: Vec<String> = self.t[self.i.saturating_sub(3)..(self.i + 4).min(self.t.len())].iter().map(|t| format!("{t:?}")).collect();
        Err(format!("expected {what} at token {} near {}", self.i, ctx.join(" ")))
    }
    fn is_p(&self, p: &str) -> bool {
        matches!(self.peek(), Some(Tok::P(q)) if *q == p)
    }
    fn is_kw(&self, k: &str) -> bool {
        matches!(self.peek(), Some(Tok::Ident(q)) if q == k)
    }
    fn eat_p(&mut self, p: &str) -> bool {
        if self.is_p(p) {
            self.i += 1;
            true
        } else {
            false
        }
    }
    fn eat_kw(&mut self, k: &str) -> bool {
        if self.is_kw(k) {
            self.i += 1;
            true
        } else {
            false
        }
    }
    fn want_p(&mut self, p: &str) -> R<()> {
        if self.eat_p(p) {
            Ok(())
        } else {
            self.err(p)
        }
    }
    fn want_kw(&mut self, k: &str) -> R<()> {
        if self.eat_kw(k) {
            Ok(())
        } else {
            self.err(k)
        }
    }
    fn ident(&mut self) -> R<String> {
        match self.peek() {
            Some(Tok::Ident(s)) => {
                let s = s.clone();
                self.i += 1;
                Ok(s)
            }
            _ => self.err("a name"),
        }
    }
    fn string(&mut self) -> R<Vec<u8>> {
        match self.peek() {
            Some(Tok::Str(s)) => {
                let s = s.clone();
                self.i += 1;
                Ok(s)
            }
            _ => self.err("a string"),
        }
    }
    fn int(&mut self) -> R<u64> {
        match self.peek() {
            Some(Tok::Int(v)) => {
                let v = *v;
                self.i += 1;
                Ok(v)
            }
            _ => self.err("a number"),
        }
    }
    fn nls(&mut self) {
        while self.peek() == Some(&Tok::Nl) {
            self.i += 1
        }
    }
    fn end_stmt(&mut self) -> R<()> {
        match self.peek() {
            None | Some(Tok::Nl) => {
                self.nls();
                Ok(())
            }
            Some(Tok::P("}")) => Ok(()),
            _ => self.err("end of line"),
        }
    }
    /// A token mark's element: choices joined by `|`, each a kind (a name) or a word (a string).
    fn token_choices(&mut self) -> R<Vec<TokenElem>> {
        let mut out = vec![];
        // `(C | …)*`: a run of them (`Many`), alone in its element.
        if self.eat_p("(") {
            let inner = self.token_choices()?;
            // `with M`, `without M`: each token of the run with or without mark `M`, as the lean parser's
            // `on_line` asks of each word it reads.
            let inner = self.marked(inner, true)?;
            if inner.iter().any(|x| matches!(x, TokenElem::Reads(_) | TokenElem::Keeps(_))) {
                return self.err("a run's tokens, not a trial read (`reads`) or a kept mark (`keeps`)");
            }
            self.want_p(")")?;
            self.want_p("*")?;
            // Kinds and words, or one `~` of them: a run of any other tokens; then its marks.
            let not = matches!(inner.first(), Some(TokenElem::Not(_)));
            if !not && inner.iter().any(|c| !matches!(c, TokenElem::Kind(_) | TokenElem::Word(_) | TokenElem::With(_) | TokenElem::Without(_))) {
                return self.err("a run of kinds and words (`with`, `without` a mark), or of a `~` of them");
            }
            // `nest (O to C) …`: the depths it counts (`Nest`).
            let mut nests = vec![];
            if self.eat_kw("nest") {
                while self.eat_p("(") {
                    let open = self.token_choices()?;
                    if !self.eat_kw("to") {
                        return self.err("`to` between a depth's openers and its closers");
                    }
                    let close = self.token_choices()?;
                    let whole = self.eat_kw("whole");
                    self.want_p(")")?;
                    let plain = |c: &[TokenElem]| c.iter().all(|x| matches!(x, TokenElem::Kind(_) | TokenElem::Word(_)));
                    if !plain(&open) || !plain(&close) || open.iter().any(|o| close.contains(o)) {
                        return self.err("a depth's openers and closers: kinds and words, none both");
                    }
                    nests.push(Nest { open, close, whole });
                }
                if nests.is_empty() || nests.len() > 4 {
                    return self.err("`nest` and one to four `(O to C)`");
                }
            }
            // `ending (C)`: the run's last token one of `C` where the rest is tried.
            let mut ending = vec![];
            if self.eat_kw("ending") {
                self.want_p("(")?;
                ending = self.token_choices()?;
                self.want_p(")")?;
                if !ending.iter().all(|x| matches!(x, TokenElem::Kind(_) | TokenElem::Word(_))) {
                    return self.err("a run's `ending` of kinds and words");
                }
            }
            return Ok(vec![TokenElem::Many(inner, nests, ending)]);
        }
        loop {
            if self.eat_p("~") {
                // `~C` or `~(C | …)`: none of the choices.
                let inner = if self.eat_p("(") {
                    let c = self.token_choices()?;
                    self.want_p(")")?;
                    c
                } else {
                    let mut c = self.token_choices_one()?;
                    std::mem::take(&mut c)
                };
                if inner.iter().any(|c| matches!(c, TokenElem::Not(_) | TokenElem::End)) || !out.is_empty() || self.is_p("|") {
                    return self.err("a `~` of kinds and words, alone in its element");
                }
                out.push(TokenElem::Not(inner));
                return Ok(out);
            }
            if self.eat_kw("end") {
                out.push(TokenElem::End);
                if !self.eat_p("|") {
                    return Ok(out);
                }
                continue;
            }
            match self.peek().cloned() {
                // `kind "N"`: the token kind of a quoted name (`token '"'`), not a word.
                Some(Tok::Ident(k)) if k == "kind" && matches!(self.peek_at(1), Some(Tok::Str(_))) => {
                    self.i += 1;
                    let n = self.string()?;
                    match String::from_utf8(n) {
                        Ok(n) => out.push(TokenElem::Kind(n)),
                        Err(_) => return self.err("a kind's name in UTF-8"),
                    }
                }
                Some(Tok::Str(s)) => {
                    self.i += 1;
                    out.push(TokenElem::Word(s));
                }
                Some(Tok::Ident(n)) => {
                    self.i += 1;
                    out.push(TokenElem::Kind(n));
                }
                _ => return self.err("a token kind or a word"),
            }
            if !self.eat_p("|") {
                return Ok(out);
            }
        }
    }
    /// An element's `with M` and `without M`, after its choices of kinds and words, or after a `~` of them (a token
    /// none of them, with or without the mark: `~";" with nl`, the lean parser's `t.nl`); its `reads R`.
    fn with_marks(&mut self, c: Vec<TokenElem>) -> R<Vec<TokenElem>> {
        self.marked(c, true)
    }

    /// `with_marks`, where `on_not` also after a `~` (a run's: `(~(A | B) without M)*`, each other token without `M`).
    fn marked(&mut self, mut c: Vec<TokenElem>, on_not: bool) -> R<Vec<TokenElem>> {
        let plain = |x: &TokenElem| matches!(x, TokenElem::Kind(_) | TokenElem::Word(_) | TokenElem::Without(_) | TokenElem::With(_) | TokenElem::Keeps(_));
        loop {
            // `E keeps M`: after kinds and words and their marks, before a `reads`.
            if self.eat_kw("keeps") {
                if !c.iter().all(plain) || !c.iter().any(|x| matches!(x, TokenElem::Kind(_) | TokenElem::Word(_))) {
                    return self.err("`keeps` after an element of kinds and words");
                }
                let m = self.ident()?;
                c.push(TokenElem::Keeps(m));
                continue;
            }
            // `E reads R`: last, after kinds and words and their marks.
            if self.eat_kw("reads") {
                if !c.iter().all(plain) || !c.iter().any(|x| matches!(x, TokenElem::Kind(_) | TokenElem::Word(_))) {
                    return self.err("`reads` after an element of kinds and words");
                }
                let r = self.ident()?;
                c.push(TokenElem::Reads(r));
                return Ok(c);
            }
            let with = if self.eat_kw("without") {
                false
            } else if self.eat_kw("with") {
                true
            } else {
                return Ok(c);
            };
            let after_not = on_not && matches!(c.first(), Some(TokenElem::Not(_))) && c[1..].iter().all(|x| matches!(x, TokenElem::Without(_) | TokenElem::With(_)));
            if !after_not && !c.iter().all(plain) {
                return self.err("`with` or `without` after an element of kinds and words");
            }
            let m = self.ident()?;
            c.push(if with { TokenElem::With(m) } else { TokenElem::Without(m) });
        }
    }
    /// A `drops` or `loses` question (`GapPattern`): `[unless] [after A …] before B …`, each
    /// element of kinds and words (or a `~` of them), its `with M`, `without M` and `starting
    /// "B"`, or `starting "B"` alone.
    fn gap_pattern(&mut self) -> R<GapPattern> {
        let unless = self.eat_kw("unless");
        let mut after = vec![];
        let since = self.eat_kw("since");
        if since || self.eat_kw("after") {
            while !self.is_kw("before") && !matches!(self.peek(), None | Some(Tok::Nl | Tok::P(","))) {
                after.push(self.gap_elem()?);
            }
            // `after` alone: a question of the records before the token only.
            if !after.is_empty() && !self.is_kw("before") {
                return Ok(GapPattern { unless, since, after, before: vec![] });
            }
        }
        self.want_kw("before")?;
        let mut before = vec![self.gap_elem()?];
        while matches!(self.peek(), Some(Tok::Str(_) | Tok::P("~"))) || matches!(self.peek(), Some(Tok::Ident(_))) && !self.is_kw("end") {
            before.push(self.gap_elem()?);
        }
        if since && after.is_empty() {
            return self.err("`since` and an element or more");
        }
        Ok(GapPattern { unless, since, after, before })
    }
    /// One element of a gap pattern (`gap_pattern`): of kinds and words, or of marks and first
    /// bytes alone (`starting "B"`, `with M`: any record).
    fn gap_elem(&mut self) -> R<Vec<TokenElem>> {
        let mut c = if self.is_kw("starting") || self.is_kw("with") || self.is_kw("without") { vec![] } else { self.token_choices()? };
        if matches!(c.as_slice(), [TokenElem::Many(..)]) || c.contains(&TokenElem::End) {
            return self.err("a gap pattern's element of kinds and words, or a `~` of them");
        }
        loop {
            if self.eat_kw("starting") {
                let b = self.string()?;
                if b.is_empty() || c.iter().any(|x| matches!(x, TokenElem::Not(_))) {
                    return self.err("`starting` and a byte or more, not on a `~`");
                }
                c.push(TokenElem::Starting(b));
                continue;
            }
            let with = if self.eat_kw("without") {
                false
            } else if self.eat_kw("with") {
                true
            } else {
                return Ok(c);
            };
            let m = self.ident()?;
            c.push(if with { TokenElem::With(m) } else { TokenElem::Without(m) });
        }
    }
    /// A run of elements, as a token mark's (`tokens`) or a mark's `before`: each an element of
    /// choices, a `~` or a run; a run never first or last, nor right after another; an `end`
    /// only last.
    fn token_seq(&mut self) -> R<Vec<Vec<TokenElem>>> {
        let mut seq = vec![];
        while matches!(self.peek(), Some(Tok::Ident(_) | Tok::Str(_) | Tok::P("~") | Tok::P("("))) {
            let c = self.token_choices()?;
            let c = self.with_marks(c)?;
            seq.push(c);
        }
        let run = |c: &[TokenElem]| matches!(c, [TokenElem::Many(..)]);
        let runs: Vec<usize> = (0..seq.len()).filter(|&i| run(&seq[i])).collect();
        if seq.is_empty() {
            return self.err("a token");
        }
        if runs.windows(2).any(|w| w[1] == w[0] + 1) || runs.iter().any(|&i| i == 0 || i + 1 == seq.len()) {
            return self.err("runs of tokens after the first token, before the last, none right after another");
        }
        if seq[..seq.len() - 1].iter().any(|c| c.contains(&TokenElem::End)) {
            return self.err("an `end` only last");
        }
        Ok(seq)
    }
    /// One kind or word, for a `~` of one.
    fn token_choices_one(&mut self) -> R<Vec<TokenElem>> {
        match self.peek().cloned() {
            Some(Tok::Str(s)) => {
                self.i += 1;
                Ok(vec![TokenElem::Word(s)])
            }
            Some(Tok::Ident(n)) if n != "end" => {
                self.i += 1;
                Ok(vec![TokenElem::Kind(n)])
            }
            _ => self.err("a token kind or a word"),
        }
    }
    fn kind(&mut self) -> R<String> {
        match self.peek() {
            Some(Tok::Str(s)) => {
                let s = String::from_utf8_lossy(s).into_owned();
                self.i += 1;
                Ok(s)
            }
            _ => self.ident(),
        }
    }

    /// `A | B …` of sequences.
    fn gram(&mut self) -> R<Gram> {
        let mut alts = vec![self.gram_seq()?];
        while self.eat_p("|") {
            alts.push(self.gram_seq()?);
        }
        Ok(if alts.len() == 1 { alts.pop().expect("one") } else { Gram::Alt(alts) })
    }

    /// Items up to a `|`, a closing bracket or the end of the line.
    fn gram_seq(&mut self) -> R<Gram> {
        let mut items = vec![];
        while matches!(self.peek(), Some(Tok::Str(_) | Tok::Ident(_) | Tok::P("(") | Tok::P("["))) {
            // `wrap K F [as M] [in S]`: the rest of the sequence is its body.
            if matches!(self.peek(), Some(Tok::Ident(w)) if w == "wrap") {
                self.i += 1;
                // A quoted kind: one no name spells (`'not in'`).
                let kind = self.kind()?;
                let field = Some(self.ident()?).filter(|f| f != "_");
                let moved = if self.eat_kw("as") { Some(self.kind()?) } else { None };
                let slot = if self.eat_kw("in") { Some(self.ident()?) } else { None };
                let body = Box::new(self.gram_seq()?);
                items.push(Gram::Wrap { kind, field, moved, slot, body });
                break;
            }
            // `relabel F [as M]`: the rest of the sequence is its body.
            if matches!(self.peek(), Some(Tok::Ident(w)) if w == "relabel") {
                self.i += 1;
                let field = Some(self.ident()?).filter(|f| f != "_");
                let moved = if self.eat_kw("as") { Some(self.kind()?) } else { None };
                let inner = if self.eat_kw("inner") { Some(self.ident()?) } else { None };
                let body = Box::new(self.gram_seq()?);
                items.push(Gram::Relabel { field, moved, inner, body });
                break;
            }
            // `reread R`: the rest of the sequence is its body.
            if matches!(self.peek(), Some(Tok::Ident(w)) if w == "reread") {
                self.i += 1;
                let reading = self.ident()?;
                let body = Box::new(self.gram_seq()?);
                items.push(Gram::Reread { reading, body });
                break;
            }
            // `decide`: the node just made at this level has no field of its own now, its call's where it returns
            // (`relabel DECIDED`), as the lean parser's caller sets the field of the node a call made; the rest of the
            // sequence is its body.
            if matches!(self.peek(), Some(Tok::Ident(w)) if w == "decide") {
                self.i += 1;
                let body = Box::new(self.gram_seq()?);
                items.push(Gram::Relabel { field: Some(DECIDED.into()), moved: None, inner: None, body });
                break;
            }
            // `drop`: the node just made at this level goes (a token the grammar implies, made
            // before the token that says so); the rest of the sequence is its body.
            if matches!(self.peek(), Some(Tok::Ident(w)) if w == "drop") {
                self.i += 1;
                let body = Box::new(self.gram_seq()?);
                items.push(Gram::Relabel { field: None, moved: Some(GONE.into()), inner: None, body });
                break;
            }
            // `fold K`: the rest of the sequence is its body.
            if matches!(self.peek(), Some(Tok::Ident(w)) if w == "fold") {
                self.i += 1;
                let kind = self.kind()?;
                let body = Box::new(self.gram_seq()?);
                items.push(Gram::Fold { kind, body });
                break;
            }
            let mut item = self.gram_atom()?;
            loop {
                if self.eat_p("*") {
                    item = Gram::Star(Box::new(item));
                } else if self.eat_p("+") {
                    item = Gram::Plus(Box::new(item));
                } else if self.eat_kw("as") {
                    item = Gram::As(self.kind()?, Box::new(item));
                } else {
                    break;
                }
            }
            items.push(item);
        }
        match items.len() {
            0 => self.err("a token, a name, ( or ["),
            1 => Ok(items.pop().expect("one")),
            _ => Ok(Gram::Seq(items)),
        }
    }

    fn gram_atom(&mut self) -> R<Gram> {
        if self.eat_p("(") {
            let g = self.gram()?;
            self.want_p(")")?;
            return Ok(g);
        }
        if self.eat_p("[") {
            let g = self.gram()?;
            self.want_p("]")?;
            return Ok(Gram::Opt(Box::new(g)));
        }
        if let Some(Tok::Str(_)) = self.peek() {
            return Ok(Gram::Lit(self.kind()?));
        }
        let name = self.ident()?;
        if self.eat_p(":") {
            return Ok(Gram::Field(name, Box::new(self.gram_atom()?)));
        }
        // `implied 'A'`: this one token makes no leaf, as the lean parser's `implied()` where another place of the same
        // rule writes it (`anon()`); `implied RULE 'A'` marks every one of a rule's.
        if name == "implied" && matches!(self.peek(), Some(Tok::Str(_))) {
            return Ok(Gram::As(IMPLIED.into(), Box::new(Gram::Lit(self.kind()?))));
        }
        match name.as_str() {
            "with" | "without" => {
                let flag = self.ident()?;
                Ok(Gram::Flag { flag, set: name == "with", body: Box::new(self.gram_atom()?) })
            }
            "unless" => {
                let flag = self.ident()?;
                Ok(Gram::Unless { flag, body: Box::new(self.gram_atom()?) })
            }
            "retag" => {
                let kind = self.ident()?;
                if self.eat_kw("inner") {
                    let field = self.ident()?;
                    return Ok(Gram::Retag(kind, Box::new(Gram::Inner { field, body: Box::new(self.gram_atom()?) })));
                }
                Ok(Gram::Retag(kind, Box::new(self.gram_atom()?)))
            }
            "merge" => {
                let kind = self.kind()?;
                Ok(Gram::Merge(kind, Box::new(self.gram_atom()?)))
            }
            "any" => {
                let mut except = vec![];
                if self.eat_kw("except") {
                    while matches!(self.peek(), Some(Tok::Str(_))) {
                        except.push(self.kind()?);
                    }
                    if except.is_empty() {
                        return self.err("any except 'A' …");
                    }
                }
                Ok(Gram::Any(except))
            }
            // `refused`: no way on, as the lean parser's `Err(())`: a choice with no alternative.
            "refused" => Ok(Gram::Alt(vec![])),
            "balanced" => {
                let kind = self.kind()?;
                let open = self.kind()?;
                let close = self.kind()?;
                Ok(Gram::Balanced { kind, open, close })
            }
            "leaf" => {
                let kind = self.kind()?;
                let rule = self.ident()?;
                Ok(Gram::Leaf { kind, rule })
            }
            _ => Ok(Gram::Sym(name)),
        }
    }

    // --- expressions ---
    fn expr(&mut self) -> R<Expr> {
        let mut l = self.xor()?;
        while self.eat_p("|") {
            l = Expr::Or(Box::new(l), Box::new(self.xor()?));
        }
        Ok(l)
    }
    fn xor(&mut self) -> R<Expr> {
        let mut l = self.and()?;
        while self.eat_p("^") {
            l = Expr::Xor(Box::new(l), Box::new(self.and()?));
        }
        Ok(l)
    }
    fn and(&mut self) -> R<Expr> {
        let mut l = self.unary()?;
        while self.eat_p("&") {
            l = Expr::And(Box::new(l), Box::new(self.unary()?));
        }
        Ok(l)
    }
    fn unary(&mut self) -> R<Expr> {
        if self.eat_p("~") {
            return Ok(Expr::Not(Box::new(self.unary()?)));
        }
        if self.eat_p("(") {
            let e = self.expr()?;
            self.want_p(")")?;
            return Ok(e);
        }
        if self.eat_kw("empty") {
            return Ok(Expr::Empty);
        }
        let mut parts = vec![self.ident()?];
        if self.is_p("*") && matches!(self.peek_at(1), Some(Tok::P("."))) {
            self.i += 1;
            let l = parts.pop().unwrap();
            parts.push(l + "*");
        }
        while self.is_p(".") {
            self.i += 1;
            parts.push(self.ident()?);
        }
        if !self.is_p("(") {
            return Ok(Expr::Name(parts.join(".")));
        }
        let last = parts.last().unwrap().clone();
        if parts.len() > 1 && ["in", "on", "final", "reached", "eq", "ge", "frame", "since"].contains(&last.as_str()) {
            parts.pop();
            let target = parts.join(".");
            self.want_p("(")?;
            let (mut from, mut to, mut k, mut other, mut arg) = (vec![], vec![], None, None, None);
            if last == "frame" || last == "since" {
                arg = Some(Box::new(self.expr()?));
            } else if last == "eq" || last == "ge" {
                match self.peek() {
                    Some(Tok::Int(_)) => k = Some(self.int()?),
                    _ => other = Some(self.ident()?),
                }
            } else {
                from = self.states()?;
                if self.eat_p("->") {
                    to = self.states()?;
                }
            }
            self.want_p(")")?;
            return Ok(Expr::Test { target, method: last, from, to, k, other, arg });
        }
        if parts.len() > 1 {
            return self.err("a test (in, on, final, reached, eq, ge)");
        }
        self.want_p("(")?;
        let mut args = vec![];
        loop {
            match self.peek() {
                Some(Tok::Int(_)) => args.push(Arg::N(self.int()?)),
                Some(Tok::Str(_)) => args.push(Arg::S(self.string()?)),
                _ => args.push(Arg::E(self.expr()?)),
            }
            if !self.eat_p(",") {
                break;
            }
        }
        self.want_p(")")?;
        if last == "back_fill" {
            return Err(BACK_FILL_REMOVED.into());
        }
        Ok(Expr::Call(last, args))
    }
    /// A number: terms joined by `-`, left to right.
    fn nexpr(&mut self) -> R<NExpr> {
        let mut l = self.nterm()?;
        while self.eat_p("-") {
            l = NExpr::Sub(Box::new(l), Box::new(self.nterm()?));
        }
        Ok(l)
    }
    fn nterm(&mut self) -> R<NExpr> {
        if self.eat_p("(") {
            let e = self.nexpr()?;
            self.want_p(")")?;
            return Ok(e);
        }
        if self.eat_kw("position") {
            return Ok(NExpr::Position);
        }
        let name = self.ident()?;
        if name == "back_fill" {
            return Err(BACK_FILL_REMOVED.into());
        }
        if name == "fill" && self.eat_p("(") {
            let s = self.expr()?;
            self.want_p(",")?;
            let e = self.expr()?;
            self.want_p(",")?;
            let v = self.nexpr()?;
            self.want_p(")")?;
            return Ok(NExpr::Fill { s, e, v: Box::new(v), back: name == "back_fill" });
        }
        Ok(NExpr::Name(name))
    }
    fn states(&mut self) -> R<Vec<String>> {
        let mut v = vec![self.ident()?];
        while self.eat_p("|") {
            v.push(self.ident()?);
        }
        Ok(v)
    }

    // --- statements ---
    /// `regions H [nests O .. C depth D else E | level O to C max N else D [nest M depth A B]] { K = O [bytes N] ..
    /// C [bytes N] [outside] [else E bytes M] [nests D else E] [open K] … }` (`Regions`): a nest (Kotlin's, 0621) or a
    /// level (Python's, 0698), not both.
    fn regions(&mut self) -> R<Regions> {
        let hidden = self.ident()?;
        let nest = if self.eat_kw("nests") {
            let opener = self.expr()?;
            self.want_p("..")?;
            let closer = self.expr()?;
            self.want_kw("depth")?;
            let depth = self.int()?;
            self.want_kw("else")?;
            let deep = self.ident()?;
            if !(1..=15).contains(&depth) {
                return self.err("a nest of 1 to 15 levels");
            }
            Some(RegionNest { opener, closer, depth: depth as u8, deep })
        } else {
            None
        };
        let mut level = if nest.is_none() { self.level_clause()? } else { None };
        self.want_p("{")?;
        self.nls();
        let mut kinds = Vec::new();
        let mut readers = Vec::new();
        // The statements its readers write after it, read next as the grammar's (`string_reader`).
        let mut written: Vec<Tok> = Vec::new();
        while !self.eat_p("}") {
            if self.eat_kw("read") {
                let (ks, lv, rd, made) = self.string_reader(&hidden)?;
                if lv.is_some() && (level.is_some() || nest.is_some()) {
                    return self.err("one `level`: the regions' or a reader's, and no nest beside it");
                }
                level = level.or(lv);
                kinds.extend(ks);
                readers.push(rd);
                written.extend(made);
                self.nls();
                continue;
            }
            let kind = self.ident()?;
            self.want_p("=")?;
            let opener = self.expr()?;
            let opens = if self.eat_kw("bytes") { self.int()? } else { 1 };
            self.want_p("..")?;
            let closer = self.expr()?;
            kinds.push(self.region_rest(kind, opener, opens, closer)?);
            self.nls();
        }
        if kinds.is_empty() {
            return self.err("a region");
        }
        if !written.is_empty() {
            written.insert(0, Tok::Nl);
            let at = self.i;
            self.t.splice(at..at, written);
        }
        if readers.iter().any(|r| r.sigil.is_some()) && level.is_none() && nest.is_none() {
            return self.err("a sigil's reader in regions with a nest, or with an interpolation's `level`");
        }
        self.readers.extend(readers.iter().cloned());
        self.regions_checked(hidden, kinds, nest, level, readers)
    }

    /// `level O to C max N [nest M depth A B] else D`, if any.
    fn level_clause(&mut self) -> R<Option<RegionLevel>> {
        Ok(if self.eat_kw("level") {
            let opens = self.expr()?;
            self.want_kw("to")?;
            let closes = self.expr()?;
            self.want_kw("max")?;
            let max = self.int()?;
            if !(1..=15).contains(&max) {
                return self.err("a level's max from 1 to 15");
            }
            let nest = if self.eat_kw("nest") {
                let m = self.int()?;
                if !(2..=4).contains(&m) {
                    return self.err("a nest from 2 to 4");
                }
                self.want_kw("depth")?;
                Some((m as u8, self.ident()?, self.ident()?))
            } else {
                None
            };
            self.want_kw("else")?;
            Some(RegionLevel { opens, closes, max: max as u8, deep: self.ident()?, nest })
        } else {
            None
        })
    }

    /// A region's clauses after `K = O [bytes N] .. C`.
    fn region_rest(&mut self, kind: String, opener: Expr, opens: u64, closer: Expr) -> R<Region> {
        let bytes = if self.eat_kw("bytes") { self.int()? } else { 1 };
        let or = if self.eat_kw("or") {
            let c = self.expr()?;
            let m = if self.eat_kw("bytes") { self.int()? } else { 1 };
            if !(1..=3).contains(&m) {
                return self.err("a second closer of 1 to 3 bytes");
            }
            Some((c, m as u8))
        } else {
            None
        };
        let outside = self.eat_kw("outside");
        let empty = if self.eat_kw("else") {
            let e = self.ident()?;
            self.want_kw("bytes")?;
            Some((e, self.int()?))
        } else {
            None
        };
        let nests = if self.eat_kw("nests") {
            let d = self.int()?;
            self.want_kw("else")?;
            let e = self.ident()?;
            if !(1..=15).contains(&d) || or.is_some() || outside || empty.is_some() {
                return self.err("`nests` of 1 to 15 levels, on a kind with no `or`, `outside` or `else`");
            }
            Some((d as u8, e))
        } else {
            None
        };
        let open = if self.eat_kw("open") { Some(self.ident()?) } else { None };
        if open.is_some() && (outside || empty.is_some() || or.is_some() || nests.is_some()) {
            return self.err("`open` on a kind with no `outside`, `else`, `or` or `nests`");
        }
        let mut after = Vec::new();
        let resumes = self.eat_kw("resumes");
        if resumes || self.eat_kw("after") {
            while matches!(self.peek(), Some(Tok::Ident(_))) {
                after.push(self.ident()?);
            }
            if after.is_empty() || outside || empty.is_some() || nests.is_some() || open.is_some() {
                return self.err("`after` or `resumes` and the kinds it names, on a kind with no `outside` or `else`");
            }
        }
        if !(1..=3).contains(&opens) || opens > 1 && (outside || empty.is_some()) {
            return self.err("an opener of 1 to 3 bytes (more than 1: no `outside` or `else`)");
        }
        if !(1..=3).contains(&bytes) || (outside && bytes != 1) || (outside && or.is_some()) || empty.as_ref().is_some_and(|e| !(1..=3).contains(&e.1)) {
            return self.err("a closer of 1 to 3 bytes (`outside`: 1, and no `or`), an `else` of 1 to 3");
        }
        Ok(Region { kind, opener, opens: opens as u8, closer, bytes: bytes as u8, outside, empty: empty.map(|(e, m)| (e, m as u8)), or, after, resumes, nests, open })
    }

    /// The regions' checks, once their kinds are read.
    fn regions_checked(&mut self, hidden: String, kinds: Vec<Region>, nest: Option<RegionNest>, level: Option<RegionLevel>, readers: Vec<StringReader>) -> R<Regions> {
        // `after` names kinds of these regions with no `after` of their own and with an `or` (a
        // template's closer).
        for r in &kinds {
            for a in &r.after {
                if !kinds.iter().any(|k| k.kind == *a && k.after.is_empty() && k.or.is_some()) {
                    return Err(format!("region {}: `after {a}`, not a kind of these regions with an `or` and no `after`", r.kind));
                }
            }
        }
        // The kinds with `after` come last: they read the openers the plain kinds took.
        if let Some(w) = kinds.windows(2).find(|w| !w[0].after.is_empty() && w[1].after.is_empty()) {
            return Err(format!("region {}: a kind with no `after` after {}, which has one; the kinds with `after` come last", w[1].kind, w[0].kind));
        }
        // A walk's kinds are a mask of 32 bits; its state's bits, the compiler's to fit (`block::WalkLayout`).
        if kinds.len() > 32 {
            return Err("regions: at most 32 kinds".into());
        }
        if nest.is_some() && kinds.iter().any(|r| r.resumes && r.after.len() != 1) {
            return Err("regions with a nest: a kind that resumes names one kind, its template's".into());
        }
        if level.is_some() && !kinds.iter().any(|r| !r.after.is_empty()) {
            return self.err("a `level` on regions with a kind with `after`");
        }
        Ok(Regions { hidden, kinds, nest, level, readers })
    }

    /// `read R { … }` in `regions` (`StringReader`): its kinds, its level, and the reader. The masks its kinds read
    /// are made before the regions, the unions of its kinds after them:
    ///
    /// ```text
    /// mask pw    = P & ~prev(W)                       # a prefix's first letter
    /// mask p1    = pw & next(Q)                       # one letter, then a quote (Q: any of the quotes)
    /// mask p2    = pw & next(P) & next(Q, 2)          # two (`max 2`)
    /// mask F_q   = Q & (prev(p1 & L) | prev(p2 & L, 2) | prev(L & prev(p2)))   # a quote after a prefix with an `L`
    /// mask q3    = q & next(q) & next(q, 2)           # `triple`, each quote `q`
    /// mask q_c   = q & ~escaped(E)                    # a closer: a quote no escape escapes
    /// mask q3_c  = q3 & ~next(q, 3) & ~escaped(E)     # a triple's: the last three of its run
    /// mask i_open = O & ~next(O) & ~escaped(O)        # an interpolation's `O` (`OO` is text)
    /// x1  = q & ~q3 & ~F_q .. q_c                     # each quote's kinds (`x`: its name's first letter)
    /// x3  = q3 & ~F_q .. q3_c bytes 3
    /// fx1 = q & ~q3 & F_q .. q_c or i_open            # an interpolating one closes at its `O` too
    /// fx3 = q3 & F_q .. q3_c bytes 3 or i_open
    /// tx1 = C .. q_c or i_open resumes fx1            # its tail after the code, from the `C`
    /// tx3 = C .. q3_c bytes 3 or i_open resumes fx3
    /// spec = S .. next(C) after fx1 … fx3             # a spec, at the code's level zero
    /// mask o_f = o_fx1 | …   o_t = o_tx1 | …   f_f   f_t
    /// mask o_str = o_x1 | … | o_f   f_str = f_x1 | … | f_f | f_t
    /// ```
    fn string_reader(&mut self, hidden: &str) -> R<(Vec<Region>, Option<RegionLevel>, StringReader, Vec<Tok>)> {
        let name = self.ident()?;
        self.want_p("{")?;
        let (mut prefix, mut flags, mut quotes, mut triple, mut level) = (None, Vec::new(), Vec::new(), false, None);
        let (mut more, mut text, mut escape, mut braces, mut close, mut interpolation) = (None, None, None, None, None, None::<Interpolation>);
        let (mut conversion, mut spec, mut refusals) = (None, None, Vec::new());
        let (mut sigil, mut names, mut lead, mut quote_escape, mut bare_escape) = (None, None, None, None, None::<String>);
        // Each refusal's mask's tokens, for the statements it writes.
        let mut refusal_toks: Vec<Vec<Tok>> = Vec::new();
        loop {
            self.nls();
            if self.eat_p("}") {
                break;
            }
            if self.eat_kw("prefix") {
                let p = self.ident()?;
                self.want_kw("max")?;
                let m = self.int()?;
                if !(1..=2).contains(&m) {
                    return self.err("a prefix of at most 1 or 2 letters");
                }
                self.want_kw("after")?;
                prefix = Some((p, m as u8, self.ident()?));
            } else if self.eat_kw("flags") {
                loop {
                    let f = self.ident()?;
                    self.want_p("=")?;
                    flags.push((f, self.ident()?));
                    if !self.eat_p(",") {
                        break;
                    }
                }
            } else if self.eat_kw("quotes") {
                quotes.push(self.ident()?);
                while self.eat_p("|") {
                    quotes.push(self.ident()?);
                }
                triple = self.eat_kw("triple");
            } else if self.eat_kw("start") {
                more = Some(self.kind()?);
            } else if self.eat_kw("text") {
                text = Some(self.kind()?);
            } else if self.eat_kw("quote") {
                self.want_kw("escape")?;
                let k = self.kind()?;
                self.want_kw("else")?;
                quote_escape = Some((k, self.kind()?));
            } else if self.eat_kw("sigil") {
                let d = self.ident()?;
                self.want_kw("max")?;
                let m = self.int()?;
                if !(1..=2).contains(&m) {
                    return self.err("a sigil of at most 1 or 2 before the quote");
                }
                sigil = Some((d, m as u8));
            } else if self.eat_kw("name") {
                let k = self.kind()?;
                self.want_p("=")?;
                let f = self.ident()?;
                self.want_p("..")?;
                let j = self.kind()?;
                self.want_p("=")?;
                names = Some((k, f, j, self.ident()?));
            } else if self.eat_kw("lead") {
                lead = Some(self.kind()?);
            } else if self.eat_kw("escape") {
                let k = self.kind()?;
                // `escape E`: a byte `E` steps over the byte after it, which is text (a sigil's reader).
                if !matches!(self.peek(), Some(Tok::P("="))) {
                    bare_escape = Some(k);
                    continue;
                }
                self.want_p("=")?;
                let e = self.ident()?;
                self.want_kw("check")?;
                self.want_kw("else")?;
                let other = self.kind()?;
                let unless = if self.eat_kw("unless") { Some(self.ident()?) } else { None };
                escape = Some((k, e, other, unless));
            } else if self.eat_kw("braces") {
                braces = Some(self.kind()?);
            } else if self.eat_kw("close") {
                close = Some(self.kind()?);
            } else if self.eat_kw("interpolation") {
                // With a sigil every string interpolates: no flag.
                let flag = if sigil.is_some() { String::new() } else { self.ident()? };
                let open_kind = self.kind()?;
                self.want_p("=")?;
                let open = self.ident()?;
                self.want_p("..")?;
                let close_kind = self.kind()?;
                self.want_p("=")?;
                let close = self.ident()?;
                level = self.level_clause()?;
                // A sigil's templates nest by the regions' nest (decision 0621), or by a level of their own.
                if level.is_none() && sigil.is_none() {
                    return self.err("an interpolation's `level`");
                }
                interpolation = Some(Interpolation { flag, open, open_kind, close, close_kind, conversion: None, spec: None });
            } else if self.eat_kw("conversion") {
                let k = self.kind()?;
                self.want_p("=")?;
                let b = self.ident()?;
                conversion = Some((k, b, self.ident()?));
            } else if self.eat_kw("spec") {
                let k = self.kind()?;
                self.want_p("=")?;
                spec = Some((k, self.ident()?));
            } else if self.eat_kw("refuse") {
                let why = match self.peek() {
                    Some(Tok::Str(w)) => String::from_utf8(w.clone()).map_err(|_| "a refusal's why in UTF-8".to_owned())?,
                    _ => return self.err("a refusal's why, a string"),
                };
                self.i += 1;
                self.want_kw("at")?;
                let at = match self.ident()?.as_str() {
                    "open" => RefuseAt::Open,
                    "fill" => RefuseAt::Fill,
                    "text" => RefuseAt::Text,
                    "escape" => RefuseAt::Escape,
                    "raw" => {
                        self.want_kw("backslashes")?;
                        RefuseAt::RawBackslashes
                    }
                    "brace" => {
                        self.want_kw("alone")?;
                        RefuseAt::BraceAlone
                    }
                    "code" => RefuseAt::Code,
                    "end" if self.eat_kw("empty") => RefuseAt::EndEmpty,
                    "end" => RefuseAt::End,
                    "spec" if self.eat_kw("start") => RefuseAt::SpecStart,
                    "spec" => RefuseAt::Spec,
                    "deep" => RefuseAt::Deep,
                    _ => return self.err("a refusal's place: open, fill, text, escape, raw backslashes, brace alone, code, end, end empty, spec, spec start or deep"),
                };
                let when = if self.eat_kw("if") {
                    Some((true, self.ident()?))
                } else if self.eat_kw("unless") {
                    Some((false, self.ident()?))
                } else {
                    None
                };
                let (expr, toks) = if matches!(self.peek(), None | Some(Tok::Nl) | Some(Tok::P("}"))) {
                    (None, Vec::new())
                } else {
                    let a = self.i;
                    let e = self.expr()?;
                    (Some(e), self.t[a..self.i].to_vec())
                };
                let needs = matches!(at, RefuseAt::Open | RefuseAt::Fill | RefuseAt::Text | RefuseAt::Escape | RefuseAt::RawBackslashes | RefuseAt::Code | RefuseAt::End | RefuseAt::Spec | RefuseAt::SpecStart);
                if needs != expr.is_some() && !(matches!(at, RefuseAt::Open) && when.is_some()) {
                    return Err(format!("reader {name}: refusal {why:?}: a mask where its place has one, none where it has not"));
                }
                refusals.push(Refusal { why, at, when, expr });
                refusal_toks.push(toks);
            } else {
                return self.err("a reader's `prefix`, `flags`, `quotes`, `start`, `text`, `escape`, `braces`, `close`, `interpolation`, `conversion`, `spec`, `refuse`, `sigil`, `name`, `lead` or `quote escape`");
            }
        }
        if let Some(sg) = sigil {
            let (Some(e), Some(text), Some(close), Some(i)) = (bare_escape, text, close, interpolation) else {
                return Err(format!("reader {name}: with a sigil, an `escape E`, a `text`, a `close` and an `interpolation`"));
            };
            if quotes.len() != 1 || !triple || prefix.is_some() || !flags.is_empty() || braces.is_some() || conversion.is_some() || spec.is_some() || !refusals.is_empty() || escape.is_some() {
                return Err(format!("reader {name}: with a sigil, one quote and `triple`, and no prefix, flags, braces, conversion, spec, refusals or escape's check"));
            }
            return self.sigil_reader(name, hidden, quotes.remove(0), e, sg, more, text, close, i, names, lead, quote_escape, level);
        }
        let Some((escape_kind, escape, escape_else, raw)) = escape else { return self.err("a reader's `escape K = E check else L`") };
        let (Some(text), Some(close)) = (text, close) else { return self.err("a reader's `text` and `close`") };
        if quotes.is_empty() || !triple {
            return self.err("a reader's `quotes … triple`");
        }
        if let Some(i) = &mut interpolation {
            if !flags.iter().any(|(g, _)| *g == i.flag) {
                return Err(format!("reader {name}: `interpolation {}`, not one of its flags", i.flag));
            }
            i.conversion = conversion.take();
            i.spec = spec.take();
        } else if conversion.is_some() || spec.is_some() || braces.is_some() {
            return Err(format!("reader {name}: a `conversion`, `spec` or `braces` with no `interpolation`"));
        }
        if !flags.is_empty() && prefix.is_none() {
            return Err(format!("reader {name}: flags with no prefix"));
        }
        if let Some(f) = &raw {
            if !flags.iter().any(|(g, _)| g == f) {
                return Err(format!("reader {name}: `unless {f}`, not one of its flags"));
            }
        }
        for r in &refusals {
            if let Some((_, f)) = &r.when {
                if f != "triple" && !flags.iter().any(|(g, _)| g == f) {
                    return Err(format!("reader {name}: refusal {:?}: `{f}`, not one of its flags", r.why));
                }
            }
            if matches!(r.at, RefuseAt::RawBackslashes) && raw.is_none() {
                return Err(format!("reader {name}: refusal {:?}: a raw string's, with no `unless` on its escape", r.why));
            }
            if matches!(r.at, RefuseAt::BraceAlone | RefuseAt::Code | RefuseAt::End | RefuseAt::EndEmpty | RefuseAt::Spec | RefuseAt::SpecStart | RefuseAt::Deep) && interpolation.is_none() {
                return Err(format!("reader {name}: refusal {:?}: an interpolation's, with none", r.why));
            }
            if matches!(r.at, RefuseAt::Spec | RefuseAt::SpecStart) && interpolation.as_ref().is_none_or(|i| i.spec.is_none()) {
                return Err(format!("reader {name}: refusal {:?}: a spec's, with none", r.why));
            }
        }
        let n = |x: &str| Expr::Name(x.to_owned());
        let and = |a: Expr, b: Expr| Expr::And(Box::new(a), Box::new(b));
        let not = |a: Expr| Expr::Not(Box::new(a));
        let next = |e: Expr, k: u64| Expr::Call("next".into(), if k == 1 { vec![Arg::E(e)] } else { vec![Arg::E(e), Arg::N(k)] });
        let escaped = |e: Expr| Expr::Call("escaped".into(), vec![Arg::E(e)]);
        let any_of = |names: &[String]| names.iter().map(|q| n(q)).reduce(|a, b| Expr::Or(Box::new(a), Box::new(b))).expect("a name");
        let q_any = any_of(&quotes);
        if let Some((p, m, w)) = &prefix {
            self.before.push(Stmt::Mask("pw".into(), and(n(p), not(prev(n(w), 1)))));
            self.before.push(Stmt::Mask("p1".into(), and(n("pw"), next(q_any.clone(), 1))));
            if *m == 2 {
                self.before.push(Stmt::Mask("p2".into(), and(and(n("pw"), next(n(p), 1)), next(q_any.clone(), 2))));
            }
            for (f, l) in &flags {
                let mut at = prev(and(n("p1"), n(l)), 1);
                if *m == 2 {
                    at = Expr::Or(Box::new(at), Box::new(prev(and(n("p2"), n(l)), 2)));
                    at = Expr::Or(Box::new(at), Box::new(prev(and(n(l), prev(n("p2"), 1)), 1)));
                }
                self.before.push(Stmt::Mask(format!("{f}_q"), and(q_any.clone(), at)));
            }
        }
        for q in &quotes {
            self.before.push(Stmt::Mask(format!("{q}3"), and(and(n(q), next(n(q), 1)), next(n(q), 2))));
        }
        for q in &quotes {
            self.before.push(Stmt::Mask(format!("{q}_c"), and(n(q), not(escaped(n(&escape))))));
        }
        for q in &quotes {
            self.before.push(Stmt::Mask(format!("{q}3_c"), and(and(n(&format!("{q}3")), not(next(n(q), 3))), not(escaped(n(&escape))))));
        }
        let x = |q: &str| q.chars().next().unwrap_or('q').to_string();
        let mut kinds = Vec::new();
        let region = |kind: String, opener: Expr, closer: Expr, bytes: u8, or: Option<(Expr, u8)>, after: Vec<String>, resumes: bool| Region { kind, opener, opens: 1, closer, bytes, outside: false, empty: None, or, after, resumes, nests: None, open: None };
        let fq = interpolation.as_ref().map(|i| format!("{}_q", i.flag));
        let plain = |q: &str| match &fq {
            Some(f) => and(and(n(q), not(n(&format!("{q}3")))), not(n(f))),
            None => and(n(q), not(n(&format!("{q}3")))),
        };
        let plain3 = |q: &str| match &fq {
            Some(f) => and(n(&format!("{q}3")), not(n(f))),
            None => n(&format!("{q}3")),
        };
        for q in &quotes {
            kinds.push(region(format!("{}1", x(q)), plain(q), n(&format!("{q}_c")), 1, None, vec![], false));
        }
        for q in &quotes {
            kinds.push(region(format!("{}3", x(q)), plain3(q), n(&format!("{q}3_c")), 3, None, vec![], false));
        }
        let mut after = Vec::new();
        if let (Some(i), Some(f)) = (&interpolation, &fq) {
            let (o, c) = (&i.open, &i.close);
            self.before.push(Stmt::Mask("i_open".into(), and(and(n(o), not(next(n(o), 1))), not(escaped(n(o))))));
            let or = Some((n("i_open"), 1));
            for q in &quotes {
                kinds.push(region(format!("f{}1", x(q)), and(and(n(q), not(n(&format!("{q}3")))), n(f)), n(&format!("{q}_c")), 1, or.clone(), vec![], false));
            }
            for q in &quotes {
                kinds.push(region(format!("f{}3", x(q)), and(n(&format!("{q}3")), n(f)), n(&format!("{q}3_c")), 3, or.clone(), vec![], false));
            }
            for q in &quotes {
                kinds.push(region(format!("t{}1", x(q)), n(c), n(&format!("{q}_c")), 1, or.clone(), vec![format!("f{}1", x(q))], true));
            }
            for q in &quotes {
                kinds.push(region(format!("t{}3", x(q)), n(c), n(&format!("{q}3_c")), 3, or.clone(), vec![format!("f{}3", x(q))], true));
            }
            if let Some((_, sp)) = &i.spec {
                let fs: Vec<String> = kinds.iter().filter(|k| k.or.is_some() && !k.resumes).map(|k| k.kind.clone()).collect();
                kinds.push(region("spec".into(), n(sp), next(n(c), 1), 1, None, fs, false));
            }
            let of = |pre: &str, group: char| -> Vec<String> { kinds.iter().filter(|k| k.kind.starts_with(group) && k.kind != "spec").map(|k| format!("{pre}_{}", k.kind)).collect() };
            after.push(Stmt::Mask("o_f".into(), any_of(&of("o", 'f'))));
            after.push(Stmt::Mask("o_t".into(), any_of(&of("o", 't'))));
            after.push(Stmt::Mask("f_f".into(), any_of(&of("f", 'f'))));
            after.push(Stmt::Mask("f_t".into(), any_of(&of("f", 't'))));
        }
        let plain_kinds: Vec<String> = kinds.iter().filter(|k| k.or.is_none() && k.after.is_empty()).map(|k| k.kind.clone()).collect();
        let with = |pre: &str, more: &[&str]| -> Expr {
            let mut v: Vec<String> = plain_kinds.iter().map(|k| format!("{pre}_{k}")).collect();
            if interpolation.is_some() {
                v.extend(more.iter().map(|m| m.to_string()));
            }
            any_of(&v)
        };
        after.push(Stmt::Mask("o_str".into(), with("o", &["o_f"])));
        after.push(Stmt::Mask("f_str".into(), with("f", &["f_f", "f_t"])));
        self.after.extend(after);
        // The walk's masks of its pieces and its refusals, after the regions: the statements a grammar writes of them,
        // as text read next.
        let ks = |pre: &str, pick: &dyn Fn(&Region) -> bool| -> String { kinds.iter().filter(|k| k.kind != "spec" && pick(k)).map(|k| format!("{pre}_{}", k.kind)).collect::<Vec<_>>().join(" | ") };
        let interp = interpolation.is_some();
        let mut text_out = String::new();
        let mut made: Vec<String> = Vec::new();
        let mut mask = |name: &str, e: String, made: &mut Vec<String>| {
            text_out.push_str(&format!("mask {name} = {e}\n"));
            made.push(name.to_owned());
        };
        if let Some(r) = &raw {
            let e = if interp { format!("fill({r}_q & o_str, ~f_str) | f_t & fill({r}_q & o_f, o_f & ~{r}_q)") } else { format!("fill({r}_q & o_str, ~f_str)") };
            mask("in_raw", e, &mut made);
        }
        mask("t_open", ks("o", &|k: &Region| k.bytes == 3 && !k.resumes), &mut made);
        mask("t_more", "prev(t_open) | prev(t_open, 2)".into(), &mut made);
        mask("s_body", if interp { "f_str & ~o_str & ~o_t & ~t_more".into() } else { "f_str & ~o_str & ~t_more".into() }, &mut made);
        match &raw {
            Some(_) => {
                mask("body", "s_body & ~in_raw".into(), &mut made);
                mask("r_body", "s_body & in_raw".into(), &mut made);
            }
            None => mask("body", "s_body".into(), &mut made),
        }
        mask("esc", format!("body & {escape} & ~escaped({escape})"), &mut made);
        if let Some(i) = &interpolation {
            let (o, c) = (&i.open, &i.close);
            mask("fb", "f_f & ~o_f & ~t_more | f_t & ~o_t".into(), &mut made);
            mask("i_at", "i_open & prev(f_f | f_t)".into(), &mut made);
            mask("icode", if i.spec.is_some() { "fill(prev(i_at), o_t | o_spec)".into() } else { "fill(prev(i_at), o_t)".into() }, &mut made);
            if braces.is_some() {
                mask("lb_t", format!("fb & {o}"), &mut made);
                mask("rb_t", format!("fb & {c}"), &mut made);
                mask("esc_ib", "lb_t & next(lb_t) & ~escaped(lb_t) | rb_t & next(rb_t) & ~escaped(rb_t)".into(), &mut made);
            }
            if let Some((_, b, l)) = &i.conversion {
                let ends = if i.spec.is_some() { "o_t | o_spec" } else { "o_t" };
                mask("conv_at", format!("~{hidden} & {b} & next({l}) & next({ends}, 2)"), &mut made);
            }
        }
        let mut written = lex(&text_out)?;
        let mut escapes = Vec::new();
        let qname = |t: &Tok, q: &str| match t {
            Tok::Ident(m) if m.starts_with('Q') => Tok::Ident(format!("{q}{}", &m[1..])),
            other => other.clone(),
        };
        for (r, toks) in refusals.iter().zip(&refusal_toks) {
            let (fs, ts) = (|k: &Region| k.bytes == 1, |k: &Region| k.bytes == 3);
            let fills = |q: Option<&str>| -> String {
                let pick = |k: &Region| {
                    let quote = q.is_none_or(|q| matches!(&k.closer, Expr::Name(c) if *c == format!("{q}_c") || *c == format!("{q}3_c")));
                    let len = match &r.when {
                        Some((true, f)) if f == "triple" => ts(k),
                        Some((false, f)) if f == "triple" => fs(k),
                        _ => true,
                    };
                    quote && len
                };
                format!("({})", ks("f", &pick))
            };
            let flag = |base: &str| match &r.when {
                Some((true, f)) if f != "triple" => format!("{base} & {f}_q"),
                _ => base.to_owned(),
            };
            let place: String = match r.at {
                RefuseAt::Open => match &r.when {
                    Some((true, f)) if f == "triple" => "t_open".into(),
                    _ => flag("o_str"),
                },
                RefuseAt::Fill => if r.when.is_some() { fills(None) } else { "f_str".into() },
                RefuseAt::Text => if r.when.is_some() { format!("s_body & {}", fills(None)) } else { "s_body".into() },
                RefuseAt::Escape => match &r.when {
                    Some((true, f)) => format!("esc & fill({f}_q, ~f_str)"),
                    _ => "esc".into(),
                },
                RefuseAt::RawBackslashes => {
                    let t = lex(&format!("mask r_plain = r_body & ~{escape} & ~(escaped({escape}) & ("))?;
                    written.extend(t);
                    written.extend(toks.iter().cloned());
                    written.extend(lex("))\nmask r_none = fill(r_body & ~prev(r_body) & ~r_plain, r_plain | ~r_body)\n")?);
                    made.extend(["r_plain".to_owned(), "r_none".to_owned()]);
                    "r_none & r_body & ~next(r_body) & ~r_plain".into()
                }
                RefuseAt::BraceAlone => {
                    let c = &interpolation.as_ref().expect("checked: an interpolation").close;
                    if braces.is_some() { format!("fb & {c} & ~esc_ib & ~prev(esc_ib)") } else { format!("fb & {c}") }
                }
                RefuseAt::Code => "icode".into(),
                RefuseAt::End => {
                    let i = interpolation.as_ref().expect("checked: an interpolation");
                    let mut v = vec!["o_t"];
                    if i.spec.is_some() {
                        v.push("o_spec");
                    }
                    if i.conversion.is_some() {
                        v.push("conv_at");
                    }
                    format!("({})", v.join(" | "))
                }
                RefuseAt::EndEmpty => {
                    let i = interpolation.as_ref().expect("checked: an interpolation");
                    if i.spec.is_some() { "(o_t | o_spec) & prev(i_at)".into() } else { "o_t & prev(i_at)".into() }
                }
                RefuseAt::Spec => "f_spec".into(),
                RefuseAt::SpecStart => "o_spec".into(),
                RefuseAt::Deep => level.as_ref().expect("checked: an interpolation's level").deep.clone(),
            };
            written.push(Tok::Ident("escape".into()));
            written.push(Tok::Str(r.why.as_bytes().to_vec()));
            written.push(Tok::Ident("when".into()));
            written.extend(lex(&place)?);
            if r.expr.is_some() && !matches!(r.at, RefuseAt::RawBackslashes) {
                let quoted = toks.iter().any(|t| matches!(t, Tok::Ident(m) if m.starts_with('Q')));
                if quoted {
                    if !matches!(r.at, RefuseAt::Fill | RefuseAt::Text) {
                        return Err(format!("reader {name}: refusal {:?}: a quote's names (`Q…`) at a string's fill or text only", r.why));
                    }
                    // Each quote's strings, its names in `X`.
                    written.extend(lex(" & (")?);
                    for (j, q) in quotes.iter().enumerate() {
                        if j > 0 {
                            written.push(Tok::P("|"));
                        }
                        written.extend(lex(&format!("{} & (", fills(Some(q))))?);
                        written.extend(toks.iter().map(|t| qname(t, q)));
                        written.push(Tok::P(")"));
                    }
                    written.push(Tok::P(")"));
                } else {
                    written.extend(lex(" & (")?);
                    written.extend(toks.iter().cloned());
                    written.push(Tok::P(")"));
                }
            }
            written.push(Tok::Nl);
            escapes.push(r.why.clone());
        }
        let own = kinds.iter().map(|k| k.kind.clone()).collect();
        Ok((kinds, level, StringReader { name, prefix, flags, quotes, triple, more, text, escape, escape_kind, escape_else, raw, braces, close, interpolation, refusals, sigil: None, names: None, lead: None, quote_escape: None, made, escapes, kinds: own }, written))
    }

    /// `read R { … sigil D max M … }` (`StringReader::sigil`): a string whose templates open at `D`s and a `{`, as many
    /// `D`s as before its quote (Kotlin's `$`, `$$"…"`, decision 0699), read as the lean parser's `string_literal`
    /// reads one. `M` is 2. Its masks before the regions, `Q` its quote, `E` its escape, `O` and `C` the
    /// interpolation's:
    ///
    /// ```text
    /// mask esc0       = D & escaped(E)                   # a `D` an escape passes, and the escapes after it
    /// mask bs         = E & ~prev(esc0)
    /// mask esc_dollar = D & escaped(bs)
    /// mask Q_c        = Q & ~escaped(bs)                 # a closer
    /// mask i_open     = D & next(O) & ~escaped(bs) & ~prev(esc_dollar)                 # a template
    /// mask i_open2    = D & next(D) & next(O, 2) & ~escaped(bs) & ~prev(esc_dollar)    # one of two `D`s
    /// mask q2         = prev(D) & prev(D, 2)             # a quote after two `D`s
    /// mask Q3         = Q & next(Q) & next(Q, 2)         # a triple: no escapes
    /// mask Q3_c       = Q3 & ~next(Q, 3)                 # its closer: the last three of a run
    /// x3   = Q3 & ~q2 bytes 3 .. Q3_c bytes 3 or i_open bytes 2      # each closes over its template's `{`
    /// x1   = Q & ~Q3 & ~q2 .. Q_c or i_open bytes 2
    /// x3_2 = Q3 & q2 bytes 3 .. Q3_c bytes 3 or i_open2 bytes 3
    /// x1_2 = Q & ~Q3 & q2 .. Q_c or i_open2 bytes 3
    /// tx1 = C .. Q_c or i_open bytes 2 resumes x1        # each's tail, at its template's `}`
    /// …
    /// ```
    ///
    /// After the regions, the walk's masks of its pieces (`body`, its `D`s, its names, a triple's quotes) and its tokens
    /// (`sigil_tokens`). Its refusals are the grammar's escapes, of these masks. Its templates nest by the regions' nest
    /// (`nests O .. C`), else by its interpolation's level. Its kinds are regions as any other: a string one record
    /// from its opener to its last closer, each tail its string's (decisions 0600, 0621), as the lean lexer reads a
    /// string one token; its pieces tier 2's.
    #[allow(clippy::too_many_arguments)]
    fn sigil_reader(&mut self, name: String, hidden: &str, q: String, e: String, (d, m): (String, u8), more: Option<String>, text: String, close: String, i: Interpolation, names: Option<(String, String, String, String)>, lead: Option<String>, quote_escape: Option<(String, String)>, lv: Option<RegionLevel>) -> R<(Vec<Region>, Option<RegionLevel>, StringReader, Vec<Tok>)> {
        let _ = hidden;
        if m != 2 {
            return Err(format!("reader {name}: a sigil of at most 2 before the quote is read, not of {m}"));
        }
        let Some((_, f, _, w)) = &names else { return Err(format!("reader {name}: with a sigil, a template's `name`")) };
        let (o, c) = (i.open.clone(), i.close.clone());
        let x: String = q.chars().next().unwrap_or('q').to_string();
        let fill = |t: &str| t.replace("{Q}", &q).replace("{E}", &e).replace("{D}", &d).replace("{O}", &o).replace("{C}", &c).replace("{F}", f).replace("{W}", w).replace("{x}", &x);
        let before = fill(
            "mask esc0 = {D} & escaped({E})\nmask bs = {E} & ~prev(esc0)\nmask esc_dollar = {D} & escaped(bs)\nmask {Q}_c = {Q} & ~escaped(bs)\nmask i_open = {D} & next({O}) & ~escaped(bs) & ~prev(esc_dollar)\nmask i_open2 = {D} & next({D}) & next({O}, 2) & ~escaped(bs) & ~prev(esc_dollar)\nmask q2 = prev({D}) & prev({D}, 2)\nmask {Q}3 = {Q} & next({Q}) & next({Q}, 2)\nmask {Q}3_c = {Q}3 & ~next({Q}, 3)\n",
        );
        self.before.extend(parse(&before)?);
        let region_of = |t: &str| -> R<Region> {
            let mut p = P { t: lex(t)?, i: 0, regions: vec![], before: vec![], after: vec![], classed: vec![], pair_sets: vec![], classes: vec![], checks: vec![], part_checks: vec![], readers: vec![] };
            let kind = p.ident()?;
            p.want_p("=")?;
            let opener = p.expr()?;
            let opens = if p.eat_kw("bytes") { p.int()? } else { 1 };
            p.want_p("..")?;
            let closer = p.expr()?;
            p.region_rest(kind, opener, opens, closer)
        };
        let mut kinds = Vec::new();
        for t in [
            "{x}3 = {Q}3 & ~q2 bytes 3 .. {Q}3_c bytes 3 or i_open bytes 2",
            "{x}1 = {Q} & ~{Q}3 & ~q2 .. {Q}_c or i_open bytes 2",
            "{x}3_2 = {Q}3 & q2 bytes 3 .. {Q}3_c bytes 3 or i_open2 bytes 3",
            "{x}1_2 = {Q} & ~{Q}3 & q2 .. {Q}_c or i_open2 bytes 3",
            "t{x}1 = {C} .. {Q}_c or i_open bytes 2 resumes {x}1",
            "t{x}3 = {C} .. {Q}3_c bytes 3 or i_open bytes 2 resumes {x}3",
            "t{x}1_2 = {C} .. {Q}_c or i_open2 bytes 3 resumes {x}1_2",
            "t{x}3_2 = {C} .. {Q}3_c bytes 3 or i_open2 bytes 3 resumes {x}3_2",
        ] {
            kinds.push(region_of(&fill(t))?);
        }
        let after = fill(concat!(
            "mask o_t = o_t{x}1 | o_t{x}3 | o_t{x}1_2 | o_t{x}3_2\n",
            "mask f_t = f_t{x}1 | f_t{x}3 | f_t{x}1_2 | f_t{x}3_2\n",
            "mask o_str = o_{x}1 | o_{x}3 | o_{x}1_2 | o_{x}3_2\n",
            "mask f_str = f_{x}1 | f_{x}3 | f_{x}1_2 | f_{x}3_2 | f_t\n",
            // A triple's bytes after its opener, and a triple's tail's after its `}`: no escape in them.
            "mask rbody2 = f_{x}3_2 & ~o_{x}3_2 & ~prev(o_{x}3_2) & ~prev(o_{x}3_2, 2) | f_t{x}3_2 & ~o_t{x}3_2\n",
            "mask rbody = f_{x}3 & ~o_{x}3 & ~prev(o_{x}3) & ~prev(o_{x}3, 2) | f_t{x}3 & ~o_t{x}3 | rbody2\n",
            "mask body2 = f_{x}1_2 & ~o_{x}1_2 | f_t{x}1_2 & ~o_t{x}1_2 | rbody2\n",
            "mask body = f_{x}1 & ~o_{x}1 | f_t{x}1 & ~o_t{x}1 | rbody | body2\n",
            "mask s_word = body & {W}\n",
            "mask s_dollar = body & {D} & ~escaped(bs) & ~prev(esc_dollar)\n",
            // One sigil's strings: `D` and a name; a `D` before none; a run of `D`s before a template, each `D` a
            // piece of its own, else the run one piece (runs of up to four told apart).
            "mask s1 = s_dollar & ~body2\n",
            "mask id_dollar = s1 & next({F})\n",
            "mask id_last = s_word & ~next(s_word)\n",
            "mask lone = s1 & ~next({F})\n",
            "mask d_start = {F} | {O}\n",
            "mask t_run = s1 & (next(d_start) | next({D}) & next(d_start, 2) | next({D}) & next({D}, 2) & next(d_start, 3) | next({D}) & next({D}, 2) & next({D}, 3) & next(d_start, 4))\n",
            "mask d_run = lone & ~next({O}) & ~t_run\n",
            "mask lone1 = lone & ~d_run\n",
            "mask d_first = d_run & ~prev(d_run)\n",
            "mask d_last = d_run & ~next(d_run)\n",
            // Two sigils' strings: a run of two or more before a template is its extra `D`s, each a piece, and the
            // template's two; any other run one piece.
            "mask s2 = s_dollar & body2\n",
            "mask id2 = s2 & next({D}) & next({F}, 2)\n",
            "mask id2l = s2 & prev(s2) & next({F})\n",
            "mask extra2 = s2 & next({D}) & next({D}, 2) & (next(d_start, 3) | next({D}, 3) & next(d_start, 4))\n",
            "mask d_run2 = s2 & ~extra2 & ~id2 & ~id2l & ~i_open2 & ~prev(i_open2)\n",
            "mask d2_first = d_run2 & ~prev(d_run2)\n",
            "mask d2_last = d_run2 & ~next(d_run2)\n",
            "mask id_any = id_dollar | id2l\n",
            "mask id_name = fill(prev(id_any), prev(id_last))\n",
            // `\\`, `D` and the quote in a one-line string: the lean parser ends the string at that quote.
            "mask esc_q_at = body & ~rbody & next(esc_dollar & next({Q}))\n",
            "mask gap_byte = body & ~id_name & ~id_dollar & ~lone & ~s2\n",
            // A triple's text runs through a run of quotes or to a template: each run a piece, to the run's last quote.
            "mask r_q = rbody & {Q} & ~next({Q})\n",
            "mask r_dol = id_dollar | lone | s2\n",
            "mask r_lead = rbody & {Q}3 & next({Q}, 3)\n",
            "mask r_x = rbody & ~r_dol & ~id_name & ~r_lead\n",
            "mask r_start = r_x & (~prev(r_x) | prev(r_q))\n",
            "mask r_end = r_x & ~next(r_x)\n",
        ));
        let made: Vec<String> = after.lines().filter_map(|l| l.strip_prefix("mask ")).filter_map(|l| l.split_whitespace().next()).map(str::to_owned).collect();
        let written = lex(&after)?;
        let own = kinds.iter().map(|k| k.kind.clone()).collect();
        let rd = StringReader { name, prefix: None, flags: Vec::new(), quotes: vec![q], triple: true, more, text, escape: e, escape_kind: String::new(), escape_else: String::new(), raw: None, braces: None, close, interpolation: Some(i), refusals: Vec::new(), sigil: Some((d, m)), names, lead, quote_escape, made, escapes: Vec::new(), kinds: own };
        Ok((kinds, lv, rd, written))
    }

    /// The tokens of a `token K = start E read R` of a sigil's reader (`sigil_reader`): the string's, in parts, its
    /// closer its own (`K`); the tail's (`interpolation`'s `J`), its closers the string's quote's.
    fn sigil_tokens(rd: &StringReader) -> String {
        let lit = kind_lit;
        let x: String = rd.quotes[0].chars().next().unwrap_or('q').to_string();
        let q = &rd.quotes[0];
        let Some(i) = &rd.interpolation else { return String::new() };
        let parts = |head: bool| -> String {
            let mut v = String::new();
            if let (true, Some(m)) = (head, &rd.more) {
                v.push_str(&format!("  {} = prev(o_{x}3 | o_{x}3_2) bytes 2\n", lit(m)));
            }
            v.push_str(&format!("  {} = r_start last r_q | r_end\n", lit(&rd.text)));
            if let Some(l) = &rd.lead {
                v.push_str(&format!("  {} = r_lead bytes 1\n", lit(l)));
            }
            if let Some((k, _, j, _)) = &rd.names {
                v.push_str(&format!("  {} = id_dollar bytes 1\n  {} = prev(id_any) last id_last\n", lit(k), lit(j)));
            }
            v.push_str(&format!("  {t} = lone1 bytes 1\n  {t} = d_first last d_last\n", t = lit(&rd.text)));
            if let Some((k, l)) = &rd.quote_escape {
                v.push_str(&format!("  {} = esc_q_at & ~prev(gap_byte) bytes 2\n  {} = esc_q_at & prev(gap_byte) bytes 2\n", lit(k), lit(l)));
            }
            if let Some((k, ..)) = &rd.names {
                v.push_str(&format!("  {} = id2 bytes 2\n", lit(k)));
            }
            v.push_str(&format!("  {t} = extra2 bytes 1\n  {t} = d2_first last d2_last\n", t = lit(&rd.text)));
            v
        };
        let opens = format!("  {o} = i_open bytes 2\n  {o} = i_open2 bytes 3\n", o = lit(&i.open_kind));
        let mut out = format!(" read {x}1 | {x}3 | {x}1_2 | {x}3_2 parts {{\n{}}} else {} closes {{\n{opens}}}\n", parts(true), lit(&rd.text));
        out.push_str(&format!(
            "token {} = start o_t read t{x}1 | t{x}3 | t{x}1_2 | t{x}3_2 parts {{\n{}}} else {} closes {{\n  {c} = {q}_c & prev(f_t{x}1 | f_t{x}1_2) bytes 1\n  {c} = {q}3_c & prev(f_t{x}3 | f_t{x}3_2) bytes 3\n{opens}}}\n",
            lit(&i.close_kind),
            parts(false),
            lit(&rd.text),
            c = lit(&rd.close),
        ));
        out
    }

    /// The tokens of a `token K = start E read R` of string reader `rd` (`StringReader`), as text: its string's token
    /// in parts, from its prefix, of each kind its reader makes but the tails; the tails' token (`interpolation`'s
    /// `J`), which goes on as the string's text after an interpolation's code; the spec's; the conversion's.
    fn reader_tokens(rd: &StringReader, kinds: &[Region]) -> String {
        if rd.sigil.is_some() {
            return Self::sigil_tokens(rd);
        }
        let lit = kind_lit;
        let quotes = rd.quotes.join(" | ");
        let of = |pick: &dyn Fn(&Region) -> bool, pre: &str, sep: &str| -> String { kinds.iter().filter(|k| k.kind != "spec" && rd.kinds.contains(&k.kind) && pick(k)).map(|k| format!("{pre}{}", k.kind)).collect::<Vec<_>>().join(sep) };
        let strings = |k: &Region| !k.resumes;
        let tails = |k: &Region| k.resumes;
        let parts = |head: bool| -> String {
            let mut v = Vec::new();
            if head {
                if let Some(m) = &rd.more {
                    v.push(format!("  {} = prev(t_open) bytes 2\n", lit(m)));
                }
            }
            v.push(format!("  {} = esc check else {}\n", lit(&rd.escape_kind), lit(&rd.escape_else)));
            if let Some(b) = &rd.braces {
                v.push(format!("  {} = esc_ib bytes 2\n", lit(b)));
            }
            v.concat()
        };
        let closes = |pick: &dyn Fn(&Region) -> bool| -> String {
            let mut v = String::new();
            let three = of(&|k: &Region| pick(k) && k.bytes == 3, "f_", " | ");
            let one = of(&|k: &Region| pick(k) && k.bytes == 1, "f_", " | ");
            v.push_str(&format!("  {} = prev({three}) & ({quotes}) bytes 3\n", lit(&rd.close)));
            v.push_str(&format!("  {} = prev({one}) & ({quotes}) bytes 1\n", lit(&rd.close)));
            if let Some(i) = &rd.interpolation {
                v.push_str(&format!("  {} = i_at bytes 1\n", lit(&i.open_kind)));
            }
            v
        };
        let prefix = rd.prefix.as_ref().map_or(String::new(), |(p, m, _)| format!(" prefix {p} max {m}"));
        let mut out = format!("{prefix} read {} parts {{\n{}}} else {} closes {{\n{}}}\n", of(&strings, "", " | "), parts(true), lit(&rd.text), closes(&strings));
        if let Some(i) = &rd.interpolation {
            out.push_str(&format!("token {} = start {} read {} parts {{\n{}}} else {} closes {{\n{}}}\n", lit(&i.close_kind), of(&tails, "o_", " | "), of(&tails, "", " | "), parts(false), lit(&rd.text), closes(&tails)));
            if let Some((k, _)) = &i.spec {
                out.push_str(&format!("token {} = start o_spec read spec\n", lit(k)));
            }
            if let Some((k, ..)) = &i.conversion {
                out.push_str(&format!("token {} = start conv_at run prev(conv_at)\n", lit(k)));
            }
        }
        out
    }

    fn block(&mut self) -> R<Vec<Stmt>> {
        self.want_p("{")?;
        self.nls();
        let mut out = vec![];
        while !self.eat_p("}") {
            if self.peek().is_none() {
                return self.err("}");
            }
            let st = self.stmt()?;
            out.append(&mut self.before);
            out.push(st);
            out.append(&mut self.after);
            self.nls();
        }
        Ok(out)
    }
    /// A part read by its check (`Parts::checked`), `P = E check else K` with `check P = G`: the masks of `G`'s match,
    /// as a lexer reads it from the byte `E` holds at, one byte at a time, each choice at the next byte (LL(1)), with no
    /// loop, so of a few paths (`check_paths`). Each path is its classes at their offsets, and where it passes a `[A]`
    /// by, `A`'s first bytes not at the offset, as a lexer takes `A` where it can. Its mask `ok_p` is those, `next`ed to
    /// the path's first byte; its last byte `prev(E & ok_p, n - 1)`, `n` its bytes. `P_ok`: the paths' `ok_p`, `|`ed;
    /// `P_last`: their last bytes. Both named, made before the reader's token. A match never holds a byte of `E` after
    /// its first, so the matches from two of them are apart.
    fn part_check(&mut self, kind: &str, start: &Expr, g: &Gram) -> R<(Expr, Expr)> {
        let and = |a: Expr, b: Expr| Expr::And(Box::new(a), Box::new(b));
        let at = |e: Expr, k: u32| match k {
            0 => e,
            1 => Expr::Call("next".into(), vec![Arg::E(e)]),
            k => Expr::Call("next".into(), vec![Arg::E(e), Arg::N(u64::from(k))]),
        };
        let ident: String = kind.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
        let paths = self.check_paths(g)?;
        let (mut ok, mut last): (Option<Expr>, Option<Expr>) = (None, None);
        for (items, n) in paths {
            let mut p: Option<Expr> = None;
            for (e, k, is) in items {
                let x = at(e, k);
                let x = if is { x } else { Expr::Not(Box::new(x)) };
                p = Some(match p {
                    Some(p) => and(p, x),
                    None => x,
                });
            }
            let p = p.ok_or("a part's check that matches no byte")?;
            let n = u8::try_from(n).map_err(|_| "a part's check of at most 255 bytes".to_owned())?;
            last = Some(or_of(last, prev(and(start.clone(), p.clone()), n - 1)));
            ok = Some(or_of(ok, p));
        }
        let (ok_name, last_name) = (format!("{ident}_ok"), format!("{ident}_last"));
        self.before.push(Stmt::Mask(ok_name.clone(), ok.ok_or("a part's check of no path")?));
        self.before.push(Stmt::Mask(last_name.clone(), last.ok_or("a part's check of no path")?));
        Ok((Expr::Name(ok_name), Expr::Name(last_name)))
    }

    /// A check's grammar's paths (`part_check`): each its tests, a class or a first bytes' mask at an offset, holding
    /// or not, and its bytes. At most 64.
    fn check_paths(&mut self, g: &Gram) -> R<Vec<(Vec<(Expr, u32, bool)>, u32)>> {
        type Path = (Vec<(Expr, u32, bool)>, u32);
        let shift = |p: &Path, by: u32| -> Path { (p.0.iter().map(|(e, k, is)| (e.clone(), k + by, *is)).collect(), p.1 + by) };
        let out: Vec<Path> = match g {
            Gram::Lit(t) if !t.is_empty() => {
                let items = t.as_bytes().iter().enumerate().map(|(k, &b)| (self.byte_class(b), k as u32, true)).collect();
                vec![(items, t.len() as u32)]
            }
            Gram::Sym(_) => {
                let (c, _) = self.check_first(g)?;
                vec![(vec![(c, 0, true)], 1)]
            }
            Gram::Seq(v) => {
                let mut acc: Vec<Path> = vec![(vec![], 0)];
                for x in v {
                    let tails = self.check_paths(x)?;
                    let mut next = Vec::new();
                    for a in &acc {
                        for t in &tails {
                            let t = shift(t, a.1);
                            next.push((a.0.iter().cloned().chain(t.0).collect(), t.1));
                        }
                    }
                    acc = next;
                    if acc.len() > 64 {
                        return self.err("a part's check of more than 64 paths");
                    }
                }
                acc
            }
            Gram::Alt(v) => {
                self.check_first(g)?;
                let mut out = Vec::new();
                for x in v {
                    out.extend(self.check_paths(x)?);
                }
                out
            }
            Gram::Opt(x) => {
                let (f, _) = self.check_first(x)?;
                let mut out = self.check_paths(x)?;
                out.push((vec![(f, 0, false)], 0));
                out
            }
            _ => return self.err("a part's check of bytes, classes, sequences, choices and `[…]`, no loop"),
        };
        if out.len() > 64 {
            return self.err("a part's check of more than 64 paths");
        }
        Ok(out)
    }

    /// A byte's class, one a byte, made once (`classed`), as a `pairs`' are.
    fn byte_class(&mut self, b: u8) -> Expr {
        let name = format!("pair_byte_{b:02x}");
        if !self.classed.contains(&b) {
            self.classed.push(b);
            self.before.push(Stmt::Class(name.clone(), vec![(u32::from(b), u32::from(b))]));
            self.classes.push((name.clone(), vec![(u32::from(b), u32::from(b))]));
        }
        Expr::Name(name)
    }

    /// A check's grammar's first bytes (`part_check`): their mask and their set. A choice's arms' first bytes are
    /// apart; no element may match no byte but a `[…]` after another.
    fn check_first(&mut self, g: &Gram) -> R<(Expr, [bool; 256])> {
        let or = |a: Expr, b: Expr| Expr::Or(Box::new(a), Box::new(b));
        Ok(match g {
            Gram::Lit(t) if !t.is_empty() => {
                let b = t.as_bytes()[0];
                let mut set = [false; 256];
                set[usize::from(b)] = true;
                (self.byte_class(b), set)
            }
            Gram::Sym(n) => {
                let items = self.classes.iter().rev().find(|(k, _)| k == n).map(|(_, v)| v.clone()).ok_or_else(|| format!("a part's check: `{n}` is no class"))?;
                let mut set = [false; 256];
                for (lo, hi) in items {
                    for b in lo..=hi.min(255) {
                        set[b as usize] = true;
                    }
                }
                (Expr::Name(n.clone()), set)
            }
            Gram::Seq(v) if !v.is_empty() => self.check_first(&v[0])?,
            Gram::Alt(v) if !v.is_empty() => {
                let (mut e, mut set) = self.check_first(&v[0])?;
                for a in &v[1..] {
                    let (f, s) = self.check_first(a)?;
                    if (0..256).any(|b| set[b] && s[b]) {
                        return self.err("a part's check whose choices share a first byte (it reads each choice at the next byte)");
                    }
                    (0..256).for_each(|b| set[b] |= s[b]);
                    e = or(e, f);
                }
                (e, set)
            }
            Gram::Opt(_) => return self.err("a part's check with an optional first element: its first bytes are its own"),
            _ => return self.err("a part's check of bytes, classes, sequences, choices and `[…]`, no loop"),
        })
    }

    /// `pairs P = "AB" … "ABC" …`: the mask of the pairs' first bytes, a run's every other from
    /// the left (`two & ~escaped(two)`, `two` each pair's first byte where its second is next), of
    /// hidden classes one a byte; with triples, `P_three` too: where `P` holds and a triple's
    /// three bytes are, its token three bytes. Each triple's first two bytes are a pair, as a
    /// lexer reads its next byte, then the one after. The list kept for a token's `pair P`
    /// (`TokenRule::Pairs`).
    fn pairs(&mut self, name_of: String) -> R<Stmt> {
        let mut pairs: Vec<Vec<u8>> = vec![];
        while let Some(Tok::Str(_)) = self.peek() {
            let w = self.string()?;
            if w.len() != 2 && w.len() != 3 {
                return self.err("a pair of two bytes, or a triple of three");
            }
            pairs.push(w);
        }
        if pairs.iter().any(|t| t.len() == 3 && !pairs.iter().any(|p| p[..] == t[..2])) {
            return self.err("a triple whose first two bytes are no pair");
        }
        let name = |b: u8| format!("pair_byte_{b:02x}");
        for &b in pairs.iter().flatten() {
            if !self.classed.contains(&b) {
                self.classed.push(b);
                self.before.push(Stmt::Class(name(b), vec![(u32::from(b), u32::from(b))]));
            }
        }
        let and = |a: Expr, b: Expr| Expr::And(Box::new(a), Box::new(b));
        let next = |e: Expr| Expr::Call("next".into(), vec![Arg::E(e)]);
        let or = |x: Expr, y: Expr| Expr::Or(Box::new(x), Box::new(y));
        let two = pairs.iter().filter(|p| p.len() == 2).map(|p| and(Expr::Name(name(p[0])), next(Expr::Name(name(p[1]))))).reduce(or).ok_or("a pair")?;
        let two_of = two.clone();
        let mask = and(two.clone(), Expr::Not(Box::new(Expr::Call("escaped".into(), vec![Arg::E(two)]))));
        let next2 = |e: Expr| Expr::Call("next".into(), vec![Arg::E(e), Arg::N(2)]);
        let three = pairs.iter().filter(|p| p.len() == 3).map(|p| and(and(Expr::Name(name(p[0])), next(Expr::Name(name(p[1])))), next2(Expr::Name(name(p[2]))))).reduce(or);
        let has_three = three.is_some();
        if let Some(t) = three {
            self.after.push(Stmt::Mask(format!("{name_of}_three"), and(t, Expr::Name(name_of.clone()))));
            self.after.push(Stmt::Mask(format!("{name_of}_two"), two_of));
        }
        self.pair_sets.push((name_of.clone(), pairs, has_three));
        Ok(Stmt::Mask(name_of, mask))
    }
    /// `munch K over O { "L" [-> KIND] … }`: operator tokens by longest match over each run of
    /// `O` (03-bitlex.md §3.3), as masks and tokens. At each byte the longest literal that
    /// starts there (1 to 3 bytes, all of them in `O`); a byte starts a token unless the token
    /// one or two bytes before covers it, a fixed point taken four times from "every byte". A
    /// run that has not settled by then (a chain of candidates such as `=====`) is an error, as
    /// is a byte of `O` no literal starts. A token's kind is its alias, else its literal.
    fn munch(&mut self, kind: &str, over: Expr, lits: &[(Vec<u8>, Option<String>)]) -> R<Stmt> {
        let and = |a: Expr, b: Expr| Expr::And(Box::new(a), Box::new(b));
        let or = |a: Expr, b: Expr| Expr::Or(Box::new(a), Box::new(b));
        let not = |a: Expr| Expr::Not(Box::new(a));
        let shift = |f: &str, e: Expr, k: usize| match k {
            0 => e,
            1 => Expr::Call(f.into(), vec![Arg::E(e)]),
            k => Expr::Call(f.into(), vec![Arg::E(e), Arg::N(k as u64)]),
        };
        let any = |v: Vec<Expr>| v.into_iter().reduce(|a, b| or(a, b));
        let n = |x: &str| Expr::Name(format!("munch_{kind}_{x}"));
        if lits.iter().any(|(l, _)| l.is_empty() || l.len() > 3) {
            return self.err("munch: literals of 1 to 3 bytes");
        }
        let class = |b: u8| format!("pair_byte_{b:02x}");
        for &b in lits.iter().flat_map(|(l, _)| l) {
            if !self.classed.contains(&b) {
                self.classed.push(b);
                self.before.push(Stmt::Class(class(b), vec![(u32::from(b), u32::from(b))]));
            }
        }
        let mut out = vec![Stmt::Mask(format!("munch_{kind}_over"), over)];
        // Each literal where it starts, and the bytes the longest of each length starts at.
        let mut by_len: [Vec<Expr>; 3] = Default::default();
        for (j, (l, _)) in lits.iter().enumerate() {
            let at = l.iter().enumerate().map(|(k, &b)| and(shift("next", Expr::Name(class(b)), k), shift("next", n("over"), k))).reduce(|a, b| and(a, b)).expect("a byte");
            out.push(Stmt::Mask(format!("munch_{kind}_at{j}"), at));
            by_len[l.len() - 1].push(n(&format!("at{j}")));
        }
        let zero = || Expr::Name("empty".into());
        let [one, two, three] = by_len.map(|v| any(v).unwrap_or_else(zero));
        out.push(Stmt::Mask(format!("munch_{kind}_l3"), three));
        out.push(Stmt::Mask(format!("munch_{kind}_l2"), and(two, not(n("l3")))));
        out.push(Stmt::Mask(format!("munch_{kind}_l1"), and(one, not(or(n("l2"), n("l3"))))));
        // The fixed point: a byte starts a token unless one started a byte or two before covers it.
        out.push(Stmt::Mask(format!("munch_{kind}_win0"), n("over")));
        for k in 1..=4 {
            let w = n(&format!("win{}", k - 1));
            let covered = or(shift("prev", and(w.clone(), or(n("l2"), n("l3"))), 1), shift("prev", and(w, n("l3")), 2));
            out.push(Stmt::Mask(format!("munch_{kind}_win{k}"), and(n("over"), not(covered))));
        }
        out.push(Stmt::Error(format!("munch {kind}: a chain of operators longer than its bound"), Expr::Xor(Box::new(n("win3")), Box::new(n("win4")))));
        out.push(Stmt::Error(format!("munch {kind}: a byte no operator starts"), and(n("win3"), not(or(n("l1"), or(n("l2"), n("l3")))))));
        let last = or(or(and(n("win3"), n("l1")), shift("prev", and(n("win3"), n("l2")), 1)), shift("prev", and(n("win3"), n("l3")), 2));
        out.push(Stmt::Mask(format!("munch_{kind}_last"), last));
        // A token a kind: the bytes where the longest literal is one of the kind's.
        let mut kinds: Vec<(String, Vec<Expr>)> = Vec::new();
        for (j, (l, alias)) in lits.iter().enumerate() {
            let k = alias.clone().unwrap_or_else(|| String::from_utf8_lossy(l).into_owned());
            let longest = and(n(&format!("at{j}")), n(&format!("l{}", l.len())));
            match kinds.iter_mut().find(|(x, _)| *x == k) {
                Some((_, v)) => v.push(longest),
                None => kinds.push((k, vec![longest])),
            }
        }
        for (k, v) in kinds {
            let start = and(n("win3"), any(v).expect("a literal"));
            out.push(Stmt::Token { kind: k, start, through: None, last: Some(n("last")), rule: None });
        }
        let last = out.pop().expect("a token");
        self.before.extend(out);
        Ok(last)
    }

    /// A token test: `count(E)`, `run(E)` or `all(E)`, `at least N` (`TokenTest`).
    fn token_test(&mut self) -> R<(TokenTest, Expr, u32)> {
        let test = if self.eat_kw("count") {
            TokenTest::Count
        } else if self.eat_kw("run") {
            TokenTest::Run
        } else if self.eat_kw("all") {
            TokenTest::All
        } else {
            return self.err("`count`, `run` or `all`");
        };
        self.want_p("(")?;
        let expr = self.expr()?;
        self.want_p(")")?;
        self.want_kw("at")?;
        self.want_kw("least")?;
        let least = u32::try_from(self.int()?).map_err(|_| "a token test's count past u32".to_string())?;
        if least == 0 || (test == TokenTest::Run && least > 64) {
            return self.err("a count from 1 (a run's at most 64)");
        }
        Ok((test, expr, least))
    }
    fn class_items(&mut self) -> R<Vec<(u32, u32)>> {
        let mut v = vec![];
        loop {
            let lo = match self.peek() {
                Some(Tok::Str(s)) if s.len() == 1 => s[0] as u32,
                Some(Tok::Int(x)) => *x as u32,
                Some(Tok::UPlus(x)) => *x,
                _ => break,
            };
            self.i += 1;
            let hi = if self.eat_p("..") {
                match self.peek() {
                    Some(Tok::Str(s)) if s.len() == 1 => s[0] as u32,
                    Some(Tok::Int(x)) => *x as u32,
                    Some(Tok::UPlus(x)) => *x,
                    _ => return self.err("a range end"),
                }
            } else {
                self.i -= 1;
                lo
            };
            self.i += 1;
            v.push((lo, hi));
        }
        if v.is_empty() {
            return self.err("class items");
        }
        Ok(v)
    }
    fn words(&mut self) -> R<Vec<(Vec<u8>, Option<String>)>> {
        self.want_p("{")?;
        let mut v = vec![];
        loop {
            self.nls();
            if self.eat_p("}") {
                break;
            }
            let w = self.string()?;
            let alias = if self.eat_p("->") { Some(self.kind()?) } else { None };
            v.push((w, alias));
        }
        Ok(v)
    }
    fn stmt(&mut self) -> R<Stmt> {
        let kw = self.ident()?;
        let s = match kw.as_str() {
            // The deprecation period of `back_fill` is over (decision 0416).
            "deprecated" => return Err(BACK_FILL_REMOVED.into()),
            "lexer" => Stmt::Lexer(self.ident()?),
            "class" => {
                let n = self.ident()?;
                self.want_p("=")?;
                let items = self.class_items()?;
                self.classes.push((n.clone(), items.clone()));
                Stmt::Class(n, items)
            }
            "pairs" => {
                let n = self.ident()?;
                self.want_p("=")?;
                self.pairs(n)?
            }
            "speculate" => {
                let why = String::from_utf8_lossy(&self.string()?).into_owned();
                self.want_kw("gap")?;
                self.want_kw("ends")?;
                Stmt::Speculate { why, fact: Speculation::GapEnds }
            }
            "assume" => {
                let why = String::from_utf8_lossy(&self.string()?).into_owned();
                let scope = if self.eat_kw("in") {
                    Some(self.ident()?)
                } else {
                    self.want_kw("at")?;
                    if self.eat_kw("ends") {
                        return Ok(Stmt::AssumeEnds { why, name: self.ident()? });
                    }
                    self.want_kw("starts")?;
                    None
                };
                let name = self.ident()?;
                self.want_p("=")?;
                Stmt::Assume { why, scope, name, expr: self.expr()? }
            }
            "mask" => {
                let n = self.ident()?;
                self.want_p("=")?;
                Stmt::Mask(n, self.expr()?)
            }
            "number" => {
                let n = self.ident()?;
                self.want_p("=")?;
                Stmt::Number(n, self.nexpr()?)
            }
            "carry" | "next" => {
                let n = self.ident()?;
                self.want_p("=")?;
                let e = self.expr()?;
                if kw == "carry" {
                    Stmt::Carry(n, e)
                } else {
                    Stmt::Next(n, e)
                }
            }
            "scan" => {
                let name = self.ident()?;
                self.want_p("=")?;
                let f = self.ident()?;
                self.want_p("(")?;
                let s = if f == "reflect" {
                    let a = self.expr()?;
                    self.want_p("->")?;
                    let an = self.ident()?;
                    self.want_p(",")?;
                    let b = self.expr()?;
                    self.want_p("->")?;
                    let bn = self.ident()?;
                    self.want_p(")")?;
                    let reset = if self.eat_kw("reset") { Some(self.expr()?) } else { None };
                    let start_lane = if self.eat_kw("start") {
                        self.want_kw("lane")?;
                        true
                    } else {
                        false
                    };
                    Stmt::Reflect { name, a, an, b, bn, reset, start_lane }
                } else if f == "count" {
                    let up = self.expr()?;
                    self.want_p(",")?;
                    let down = self.expr()?;
                    self.want_p(")")?;
                    let (mut reset, mut max) = (None, None);
                    loop {
                        if self.eat_kw("reset") {
                            reset = Some(self.expr()?)
                        } else if self.eat_kw("max") {
                            max = Some(self.int()? as u32)
                        } else {
                            break;
                        }
                    }
                    let Some(max) = max else { return self.err("`max N`: a count's bound") };
                    Stmt::Count { name, up, down, reset, max }
                } else {
                    return self.err("reflect or count");
                };
                s
            }
            "block" => {
                let name = self.ident()?;
                if self.eat_p("=") {
                    let template = self.ident()?;
                    self.want_p("(")?;
                    let mut args = vec![self.expr()?];
                    while self.eat_p(",") {
                        args.push(self.expr()?)
                    }
                    self.want_p(")")?;
                    Stmt::Inst { name, template, args }
                } else {
                    self.want_p("(")?;
                    let mut params = vec![self.ident()?];
                    while self.eat_p(",") {
                        params.push(self.ident()?)
                    }
                    self.want_p(")")?;
                    Stmt::Block { name, params, body: self.block()? }
                }
            }
            "hypotheses" => {
                let name = self.ident()?;
                self.want_kw("split")?;
                let split = self.expr()?;
                self.want_kw("lanes")?;
                let mut lanes = vec![];
                while !self.is_p("{") {
                    lanes.push(self.ident()?)
                }
                Stmt::Hyp { name, split, lanes, body: self.block()? }
            }
            "rounds" => {
                let n = if self.eat_kw("until") {
                    self.want_kw("settled")?;
                    return Ok(Stmt::Rounds { n: None, settle: true, body: self.block()?, regions: None });
                } else {
                    self.int()? as usize
                };
                let settle = self.eat_kw("until");
                if settle {
                    self.want_kw("settled")?;
                }
                Stmt::Rounds { n: Some(n), settle, body: self.block()?, regions: None }
            }
            "regions" => {
                let regions = self.regions()?;
                self.regions.extend(regions.kinds.iter().cloned());
                Stmt::Rounds { n: None, settle: true, body: regions.body(), regions: Some(regions) }
            }
            "reject" => {
                let m = String::from_utf8_lossy(&self.string()?).into_owned();
                self.want_kw("when")?;
                Stmt::Reject(m, self.expr()?)
            }
            "exit" => Stmt::Exit(self.ident()?),
            "error" => {
                let m = String::from_utf8_lossy(&self.string()?).into_owned();
                let by_tokens = self.eat_kw("by");
                if by_tokens {
                    self.want_kw("tokens")?;
                }
                self.want_kw("when")?;
                if by_tokens { Stmt::TokenError(m, self.expr()?) } else { Stmt::Error(m, self.expr()?) }
            }
            "skip" => Stmt::Skip(self.expr()?),
            "long" => {
                let n = self.int()?;
                if !(16..=1 << 24).contains(&n) {
                    return self.err("`long` from 16 bytes to 16 MB");
                }
                Stmt::Long(n as u32)
            }
            "prefix" => {
                let items = self.class_items()?;
                if items.len() > 8 || items.iter().any(|&(lo, hi)| lo != hi || hi > 0xff) {
                    return self.err("a prefix of one to eight single bytes");
                }
                Stmt::Prefix(items.iter().map(|&(b, _)| b as u8).collect())
            }
            "escape" => {
                let m = String::from_utf8_lossy(&self.string()?).into_owned();
                // `escape "WHY" by tokens when E`: the token loop's, as an error's
                // (`Stmt::TokenError`), its reason an escape's.
                if self.eat_kw("by") {
                    self.want_kw("tokens")?;
                    self.want_kw("when")?;
                    Stmt::TokenError(format!("escape: {m}"), self.expr()?)
                } else if self.eat_kw("at") {
                    let kind = self.ident()?;
                    self.want_kw("when")?;
                    let (test, expr, least) = self.token_test()?;
                    Stmt::TokenEscape { why: m, kind, test, expr, least }
                } else {
                    self.want_kw("when")?;
                    Stmt::Escape(m, self.expr()?)
                }
            }
            "tree" => {
                let name = self.ident()?;
                let mut body = self.block()?;
                apply_implied(&mut body)?;
                Stmt::Tree { name, body }
            }
            "implied" => {
                let rule = self.ident()?;
                let mut tokens = vec![];
                loop {
                    match self.peek() {
                        Some(Tok::Str(s)) => tokens.push(String::from_utf8_lossy(s).into_owned()),
                        Some(Tok::Ident(k)) => tokens.push(format!("{IMPLIED_KIND}{k}")),
                        _ => break,
                    }
                    self.i += 1;
                }
                if tokens.is_empty() {
                    return self.err("implied RULE 'A' … K …");
                }
                Stmt::Implied { rule, tokens }
            }
            "node" => {
                let kind = self.kind()?;
                let nested = self.eat_kw("nested");
                let attached = self.eat_kw("attached");
                let whole = self.eat_kw("whole");
                let padded = whole && self.eat_kw("padded");
                self.want_p("=")?;
                Stmt::Node { kind, nested, attached, whole, padded, body: self.gram()? }
            }
            "choice" => {
                let name = self.ident()?;
                let supertype = if self.eat_kw("supertype") { Some(self.ident()?) } else { None };
                let nested = self.eat_kw("nested");
                self.want_p("=")?;
                Stmt::Choice { name, supertype, nested, body: self.gram()? }
            }
            "check" => {
                let kind = self.kind()?;
                self.want_p("=")?;
                let body = self.gram()?;
                self.checks.push((kind.clone(), body.clone()));
                Stmt::Check { kind, body }
            }
            "ending" => {
                let rule = self.ident()?;
                let kind = self.kind()?;
                let ending = if self.eat_kw("refused") {
                    Ending::Refused
                } else if self.eat_kw("as") {
                    let moved = self.kind()?;
                    let inner = if self.eat_kw("inner") { Some(self.ident()?) } else { None };
                    Ending::Relabel { moved, inner }
                } else {
                    return self.err("ending RULE K as M [inner G] | ending RULE K refused");
                };
                Stmt::Ending { rule, kind, ending }
            }
            "refuse" => {
                let mark = self.kind()?;
                if !self.eat_kw("in") {
                    return self.err("refuse MARK in LEVEL …");
                }
                let mut levels = vec![];
                while matches!(self.peek(), Some(Tok::Ident(_))) {
                    levels.push(self.ident()?);
                }
                if levels.is_empty() {
                    return self.err("refuse MARK in LEVEL …");
                }
                Stmt::Refuse { mark, levels }
            }
            "reading" => {
                let name = self.ident()?;
                self.want_p("=")?;
                let mut reading = Reading::default();
                loop {
                    if self.eat_kw("field") {
                        let f = self.ident()?;
                        self.want_kw("as")?;
                        reading.fields.push((f, self.ident()?));
                    } else if self.eat_kw("root") {
                        if reading.root.is_some() {
                            return self.err("a reading's root twice");
                        }
                        reading.root = Some(if self.eat_kw("gone") {
                            ReadKind::Gone
                        } else {
                            self.want_kw("as")?;
                            ReadKind::As(self.kind()?)
                        });
                    } else if self.eat_kw("keep") {
                        let mut any = false;
                        while matches!(self.peek(), Some(Tok::Ident(_) | Tok::Str(_))) {
                            reading.kinds.push((self.kind()?, ReadKind::Keep));
                            any = true;
                        }
                        if !any {
                            return self.err("keep K …");
                        }
                    } else {
                        let k = self.kind()?;
                        let what = if self.eat_kw("gone") {
                            ReadKind::Gone
                        } else if self.eat_kw("as") {
                            ReadKind::As(self.kind()?)
                        } else {
                            ReadKind::As(k.clone())
                        };
                        reading.kinds.push((k, what));
                    }
                    if !self.eat_p(",") {
                        break;
                    }
                }
                Stmt::Reading { name, reading }
            }
            "flag" => {
                let mut names = vec![];
                while matches!(self.peek(), Some(Tok::Ident(_))) {
                    names.push(self.ident()?);
                }
                if names.is_empty() {
                    return self.err("flag F …");
                }
                Stmt::Flags(names)
            }
            "indented" => {
                let mut names = vec![];
                while matches!(self.peek(), Some(Tok::Ident(_))) {
                    names.push(self.ident()?);
                }
                if names.is_empty() {
                    return self.err("indented RULE …");
                }
                Stmt::Indented(names)
            }
            "remember" => {
                let mut names = vec![];
                while matches!(self.peek(), Some(Tok::Ident(_))) {
                    names.push(self.ident()?);
                }
                if names.is_empty() {
                    return self.err("remember CHOICE …");
                }
                Stmt::Remember(names)
            }
            "recover" => {
                let node = self.ident()?;
                let mut clauses = vec![];
                loop {
                    let past = match self.peek() {
                        Some(Tok::Ident(w)) if w == "at" => false,
                        Some(Tok::Ident(w)) if w == "past" => true,
                        _ => return self.err("recover NODE at P | past P, …"),
                    };
                    self.ident()?;
                    let first = self.eat_kw("first");
                    clauses.push(RecoverClause { past, first, seq: self.token_seq()? });
                    if !self.is_p(",") {
                        break;
                    }
                    self.want_p(",")?;
                }
                Stmt::Recover { node, clauses }
            }
            "extra" | "hidden" | "untaken" => {
                let mut kinds = vec![];
                while matches!(self.peek(), Some(Tok::Ident(_) | Tok::Str(_))) {
                    kinds.push(self.kind()?);
                }
                match kw.as_str() {
                    "extra" => Stmt::Extra(kinds),
                    "hidden" => Stmt::Hidden(kinds),
                    _ => Stmt::Untaken(kinds),
                }
            }
            "mark" => {
                let kind = self.kind()?;
                self.want_p("=")?;
                if self.eat_kw("tokens") {
                    let before = if self.eat_kw("after") {
                        let c = self.token_choices()?;
                        self.with_marks(c)?
                    } else {
                        vec![]
                    };
                    let seq = self.token_seq()?;
                    // The mark's token is a token of the choices: no `~`, no `end`; an `end` only in
                    // the last element. The one before (`after`) has no `end`; a `~` there holds
                    // where no token comes before too (the file's first).
                    let special = |c: &[TokenElem]| c.iter().any(|x| matches!(x, TokenElem::Not(_) | TokenElem::End | TokenElem::Many(..) | TokenElem::Reads(_) | TokenElem::Keeps(_)));
                    let ends = |c: &[TokenElem]| c.contains(&TokenElem::End);
                    let special_reads = |c: &[TokenElem]| c.iter().any(|x| matches!(x, TokenElem::Reads(_) | TokenElem::Keeps(_)));
                    if special(&seq[0]) || ends(&before) || special_reads(&before) || seq[..seq.len() - 1].iter().any(|c| ends(c)) {
                        return self.err("a mark's token of kinds and words, and `end` only last");
                    }
                    let mut next = Vec::new();
                    // `, before S`: another run the mark holds at (any one of them, decision 0633);
                    // `, unless before S`: none where it holds.
                    while self.eat_p(",") {
                        self.nls();
                        let unless = self.eat_kw("unless");
                        self.want_kw("before")?;
                        let seq = self.token_seq()?;
                        // Its first token as the mark's own: kinds, words, `with` and `without`
                        // (decision 0635).
                        if special(&seq[0]) {
                            return self.err("a `before`'s first token of kinds and words");
                        }
                        next.push((unless, seq));
                    }
                    let s = Stmt::TokenMark { kind, before, seq, next };
                    self.end_stmt()?;
                    return Ok(s);
                }
                let at = self.expr()?;
                let mut unless = vec![];
                if self.eat_kw("unless") {
                    self.want_kw("after")?;
                    for c in self.token_choices()? {
                        match c {
                            TokenElem::Word(w) => unless.push(w),
                            _ => return self.err("`unless after` words only"),
                        }
                    }
                }
                let (mut end, mut unplaced, mut checks, mut settles, mut ends, mut drops, mut loses, mut refuses, mut refuses_taken) = (false, None, vec![], false, false, vec![], vec![], vec![], vec![]);
                let mut next: Vec<(bool, Vec<Vec<TokenElem>>)> = Vec::new();
                let mut passes = Vec::new();
                let mut column = None;
                while self.eat_p(",") {
                    self.nls();
                    if self.eat_kw("deeper") {
                        column = Some(Column::Deeper);
                        continue;
                    }
                    if self.eat_kw("shallower") {
                        column = Some(Column::Shallower);
                        continue;
                    }
                    let not = self.eat_kw("unless");
                    if not || self.is_kw("before") {
                        self.want_kw("before")?;
                        // The token the mark is before: kinds and words, as a token mark's.
                        let seq = self.token_seq()?;
                        if seq[0].iter().any(|c| !matches!(c, TokenElem::Kind(_) | TokenElem::Word(_))) {
                            return self.err("a `before`'s first token of kinds and words");
                        }
                        next.push((not, seq));
                    } else if self.eat_kw("settles") {
                        settles = true;
                    } else if self.eat_kw("drops") {
                        drops.push(self.gap_pattern()?);
                    } else if self.eat_kw("loses") {
                        loses.push(self.gap_pattern()?);
                    } else if self.eat_kw("refuses") {
                        if self.eat_kw("taken") {
                            refuses_taken.push(self.gap_pattern()?);
                        } else {
                            refuses.push(self.gap_pattern()?);
                        }
                    } else if self.eat_kw("ends") {
                        ends = true;
                    } else if self.eat_kw("passes") {
                        passes.push(self.ident()?);
                    } else if self.eat_kw("else") {
                        self.want_kw("escape")?;
                        unplaced = Some(String::from_utf8_lossy(&self.string()?).into_owned());
                    } else if self.is_kw("at") || self.is_kw("after") {
                        let after = self.eat_kw("after");
                        if !after {
                            self.want_kw("at")?;
                        }
                        let kind = self.ident()?;
                        self.want_kw("when")?;
                        let (test, expr, least) = self.token_test()?;
                        checks.push(MarkCheck { after, kind, test, expr, least });
                    } else {
                        self.want_kw("end")?;
                        end = true;
                    }
                }
                if !drops.is_empty() && !settles {
                    return self.err("`drops` on a mark that settles");
                }
                Stmt::Mark { kind, at, end, unless, unplaced, checks, settles, ends, next, drops, loses, refuses, refuses_taken, passes, column }
            }
            "token" => {
                let stmt_at = self.i - 1;
                let kind = self.kind()?;
                self.want_p("=")?;
                self.want_kw("start")?;
                let start_at = self.i;
                let start = self.expr()?;
                let start_end = self.i;
                let prefix = if self.eat_kw("prefix") {
                    let p = self.expr()?;
                    self.want_kw("max")?;
                    let m = self.int()?;
                    if !(1..=3).contains(&m) || !self.is_kw("read") {
                        return self.err("`prefix P max M` (1 to 3) before a `read … parts`");
                    }
                    Some((p, m as u8))
                } else {
                    None
                };
                let through = if self.eat_kw("through") { Some(self.expr()?) } else { None };
                let mut last = if through.is_none() && self.eat_kw("last") { Some(self.expr()?) } else { None };
                let rule = if through.is_some() || last.is_some() {
                    None
                } else if self.eat_kw("run") {
                    let r = self.expr()?;
                    if self.eat_kw("once") { Some(TokenRule::RunOnce(r, self.expr()?)) } else { Some(TokenRule::Run(r)) }
                } else if self.eat_kw("pair") {
                    let e = self.expr()?;
                    match &e {
                        Expr::Name(n) => match self.pair_sets.iter().find(|(m, _, _)| m == n) {
                            Some((_, pairs, three)) => Some(TokenRule::Pairs { pairs: pairs.clone(), mask: e.clone(), three: three.then(|| Expr::Name(format!("{n}_three"))) }),
                            None => Some(TokenRule::Pair(e)),
                        },
                        _ => Some(TokenRule::Pair(e)),
                    }
                } else if self.eat_kw("read") {
                    // `read R` of a string reader: its tokens, as text read in its place (`reader_tokens`).
                    if let Some(rd) = match self.peek() {
                        Some(Tok::Ident(r)) => self.readers.iter().find(|x| x.name == *r).cloned(),
                        _ => None,
                    } {
                        if prefix.is_some() {
                            return self.err("a string reader's token, its prefix its reader's");
                        }
                        self.i += 1;
                        let mut toks = lex(&format!("token {} = start ", kind_lit(&kind)))?;
                        toks.extend(self.t[start_at..start_end].iter().cloned());
                        toks.extend(lex(&Self::reader_tokens(&rd, &self.regions))?);
                        self.t.splice(stmt_at..self.i, toks);
                        self.i = stmt_at;
                        return self.stmt();
                    }
                    let mut regions = vec![];
                    loop {
                        let k = self.ident()?;
                        let Some(r) = self.regions.iter().find(|r| r.kind == k) else {
                            return self.err("a region read before (`regions`)");
                        };
                        regions.push(r.clone());
                        if !self.eat_p("|") {
                            break;
                        }
                    }
                    if self.eat_kw("parts") {
                        if regions.iter().any(|r| r.outside || r.empty.is_some()) {
                            return self.err("a region read in parts with its closer its own, no `else`");
                        }
                        self.want_p("{")?;
                        let mut parts = vec![];
                        let mut checked = vec![];
                        loop {
                            self.nls();
                            if self.eat_p("}") {
                                break;
                            }
                            let p = self.kind()?;
                            self.want_p("=")?;
                            let e = self.expr()?;
                            if self.eat_kw("check") {
                                self.want_kw("else")?;
                                let other = self.kind()?;
                                let g = self.checks.iter().rev().find(|(k, _)| *k == p).map(|(_, g)| g.clone()).ok_or_else(|| format!("part `{p}` read by its check: `check {p} = …` before its reader"))?;
                                let (ok, last) = self.part_check(&p, &e, &g)?;
                                parts.push((p.clone(), Expr::And(Box::new(e.clone()), Box::new(ok.clone())), PartLen::Last(last)));
                                parts.push((other.clone(), Expr::And(Box::new(e.clone()), Box::new(Expr::Not(Box::new(ok)))), PartLen::Bytes(1)));
                                checked.push((p.clone(), e, g, other));
                                if !self.part_checks.contains(&p) {
                                    self.part_checks.push(p);
                                }
                                self.nls();
                                let _ = self.eat_p(",");
                                continue;
                            }
                            let len = if self.eat_kw("last") {
                                PartLen::Last(self.expr()?)
                            } else {
                                self.want_kw("bytes")?;
                                let n = u8::try_from(self.int()?).map_err(|_| "a part of at most 255 bytes".to_owned())?;
                                if n == 0 {
                                    return self.err("a part of one byte or more");
                                }
                                PartLen::Bytes(n)
                            };
                            parts.push((p, e, len));
                            self.nls();
                            let _ = self.eat_p(",");
                        }
                        self.want_kw("else")?;
                        let content = self.kind()?;
                        let mut closes = vec![];
                        if self.eat_kw("closes") {
                            self.want_p("{")?;
                            loop {
                                self.nls();
                                if self.eat_p("}") {
                                    break;
                                }
                                let k = self.kind()?;
                                self.want_p("=")?;
                                let e = self.expr()?;
                                self.want_kw("bytes")?;
                                let n = u8::try_from(self.int()?).map_err(|_| "a closer of at most 255 bytes".to_owned())?;
                                if n == 0 {
                                    return self.err("a closer of one byte or more");
                                }
                                closes.push((k, e, n));
                                self.nls();
                                let _ = self.eat_p(",");
                            }
                        }
                        Some(TokenRule::ReadParts(regions, Parts { parts, content, closes, checked, prefix: prefix.clone() }))
                    } else {
                        if prefix.is_some() {
                            return self.err("a `prefix` on a region read in parts");
                        }
                        Some(TokenRule::Read(regions))
                    }
                } else {
                    None
                };
                if let Some(r) = &rule {
                    last = Some(r.last(&start));
                }
                // A triple whose last byte starts a pair with the byte after (`!===`, `====`):
                // the mask's every other byte of a run (`P`) is then not the left-to-right
                // reading the token loop makes, a pair after the triple. No such text is a
                // language's, so it is an error, the same on every target.
                if let Some(TokenRule::Pairs { mask: Expr::Name(n), three: Some(t), .. }) = &rule {
                    let after = Expr::Call("next".into(), vec![Arg::E(Expr::Name(format!("{n}_two"))), Arg::N(2)]);
                    let at = Expr::And(Box::new(Expr::And(Box::new(start.clone()), Box::new(t.clone()))), Box::new(after));
                    self.after.push(Stmt::Error(format!("{kind}: a triple's last byte starts a pair"), at));
                }
                // A region read in parts: its other rows after it (`Parts::rows`).
                if let Some(TokenRule::ReadParts(rs, parts)) = &rule {
                    // Several regions: the opener a row in each's mode too, at its own openers
                    // (`start & o_K`), all of the one reader (`ReadParts`).
                    // With a `prefix`, each from where its opener is reached, through the opener.
                    if rs.len() > 1 || parts.prefix.is_some() {
                        let at = |r: &Region| Expr::And(Box::new(start.clone()), Box::new(parts.reach(Expr::Name(format!("o_{}", r.kind)))));
                        let to = |r: &Region| if parts.prefix.is_some() { Expr::Name(format!("o_{}", r.kind)) } else { at(r) };
                        for r in &rs[1..] {
                            self.after.push(Stmt::Token { kind: kind.clone(), start: at(r), through: None, last: Some(to(r)), rule: rule.clone() });
                        }
                        self.after.extend(parts.rows(&kind, rs, &start));
                        return Ok(Stmt::Token { kind, start: at(&rs[0]), through: None, last: Some(to(&rs[0])), rule });
                    }
                    self.after.extend(parts.rows(&kind, rs, &start));
                }
                Stmt::Token { kind, start, through, last, rule }
            }
            "munch" => {
                let kind = self.ident()?;
                self.want_kw("over")?;
                let over = self.expr()?;
                let lits = self.words()?;
                self.munch(&kind, over, &lits)?
            }
            "keywords" => {
                let kind = self.ident()?;
                let words = self.words()?;
                let soft = if self.eat_kw("soft") { self.words()?.into_iter().map(|w| w.0).collect() } else { vec![] };
                let required = self.eat_kw("required");
                Stmt::Keywords { kind, words, soft, required }
            }
            "ucode" => {
                self.want_kw("over")?;
                let over = self.expr()?;
                self.want_p("{")?;
                let mut classes = vec![];
                loop {
                    self.nls();
                    if self.eat_p("}") {
                        break;
                    }
                    self.want_kw("class")?;
                    let n = self.ident()?;
                    self.want_p("=")?;
                    if self.eat_kw("table") {
                        let f = String::from_utf8_lossy(&self.string()?).into_owned();
                        classes.push((n, UClass::Table(f, self.ident()?)));
                    } else {
                        classes.push((n, UClass::Points(self.class_items()?)));
                    }
                }
                Stmt::Ucode { over, classes }
            }
            "machine" => {
                let name = self.ident()?;
                Stmt::Machine(name, self.machine()?)
            }
            _ => return self.err("a statement"),
        };
        self.end_stmt()?;
        Ok(s)
    }
    fn machine(&mut self) -> R<MachineDef> {
        let mut m = MachineDef::default();
        self.want_p("{")?;
        loop {
            self.nls();
            if self.eat_p("}") {
                break;
            }
            let w = self.ident()?;
            match w.as_str() {
                "events" => {
                    self.want_p("{")?;
                    loop {
                        self.nls();
                        if self.eat_p("}") {
                            break;
                        }
                        let s = self.ident()?;
                        self.want_p("=")?;
                        m.events.push((s, self.expr()?));
                    }
                }
                "states" => {
                    while let Some(Tok::Ident(_)) = self.peek() {
                        m.states.push(self.ident()?)
                    }
                }
                "group" => {
                    let g = self.ident()?;
                    self.want_p("=")?;
                    let mut v = vec![];
                    while let Some(Tok::Ident(_)) = self.peek() {
                        v.push(self.ident()?)
                    }
                    m.groups.push((g, v));
                }
                "start" => m.start = self.ident()?,
                "final" => {
                    while let Some(Tok::Ident(_)) = self.peek() {
                        m.finals.push(self.ident()?)
                    }
                }
                st => loop {
                    self.want_kw("on")?;
                    let mut syms = vec![self.ident()?];
                    while self.eat_p("|") {
                        syms.push(self.ident()?)
                    }
                    self.want_p("->")?;
                    m.rules.push((st.to_string(), syms, self.ident()?));
                    if !self.eat_p(",") {
                        break;
                    }
                },
            }
            self.end_stmt()?;
        }
        if m.finals.is_empty() {
            m.finals.push(m.start.clone())
        }
        Ok(m)
    }
}

/// The size from which a token is long (`Stmt::Long`): the program's, else `DEFAULT_LONG`.
pub fn long_of(stmts: &[Stmt]) -> u32 {
    stmts.iter().rev().find_map(|s| if let Stmt::Long(n) = s { Some(*n) } else { None }).unwrap_or(DEFAULT_LONG)
}
/// The size from which a token is long where a program says none (`long_of`). The token pass walks a token a thread,
/// the long pass in pieces of a chunk, its records a thread each where they are short: 20 MB of 512-byte strings left
/// to the token pass took it 0.49 ms on the GB10, 0.81 on the M3, 1.09 on the M1 Max, against 0.16-0.21 in the long
/// pass; 128-byte strings took both alike (0.27-0.32 ms), ordinary JSON neither more.
pub const DEFAULT_LONG: u32 = 256;

/// The prefix a program declares (`Stmt::Prefix`), if any; and an error where it has two, or a
/// construct whose meaning reads bytes or positions past the stream's cleaning: a machine,
/// `ucode`, hypotheses or a number (decision 0335). Every evaluator of the language asks this.
pub fn prefix_of(stmts: &[Stmt]) -> Result<Option<Vec<u8>>, String> {
    fn walk(stmts: &[Stmt], found: &mut Vec<Vec<u8>>, bad: &mut Option<&'static str>) {
        for s in stmts {
            match s {
                Stmt::Prefix(b) => found.push(b.clone()),
                Stmt::Machine(..) => *bad = Some("a machine"),
                Stmt::Ucode { .. } => *bad = Some("`ucode`"),
                Stmt::Hyp { .. } => *bad = Some("hypotheses"),
                Stmt::Number(..) => *bad = Some("a number"),
                Stmt::Block { body, .. } | Stmt::Rounds { body, .. } | Stmt::Tree { body, .. } => walk(body, found, bad),
                _ => {}
            }
        }
    }
    let (mut found, mut bad) = (Vec::new(), None);
    walk(stmts, &mut found, &mut bad);
    match (found.len(), bad) {
        (0, _) => Ok(None),
        (1, None) => Ok(found.pop()),
        (1, Some(what)) => Err(format!("a prefix with {what}: its meaning reads the bytes before the stream")),
        _ => Err("more than one prefix".into()),
    }
}

pub fn parse(src: &str) -> Result<Vec<Stmt>, String> {
    let mut p = P { t: lex(src)?, i: 0, regions: vec![], before: vec![], after: vec![], classed: vec![], pair_sets: vec![], classes: vec![], checks: vec![], part_checks: vec![], readers: vec![] };
    p.nls();
    let mut out = vec![];
    while p.peek().is_some() {
        let st = p.stmt()?;
        out.append(&mut p.before);
        out.push(st);
        out.append(&mut p.after);
        p.nls();
    }
    out.retain(|s| !matches!(s, Stmt::Check { kind, .. } if p.part_checks.contains(kind)));
    Ok(out)
}

/// A tree's statements with each `leaf K R` as the grammar's other elements say it, for the machine and the reference
/// (decision 0673 step 6): `R` read again with its first token a leaf of `K` and every token after it merged into that
/// leaf, a copy of each rule it reaches with its tokens merged, fields dropped. A `refuse M in L` holds in `L`'s copies
/// too. The Rust writer keeps `leaf`: the rules then read the tokens and make nothing, and the leaf is made after them.
pub fn desugar_leaves(stmts: &[Stmt]) -> Result<Vec<Stmt>, String> {
    fn walk(g: &Gram, f: &mut dyn FnMut(&Gram)) {
        f(g);
        match g {
            Gram::Seq(v) | Gram::Alt(v) => v.iter().for_each(|x| walk(x, f)),
            Gram::Opt(a) | Gram::Star(a) | Gram::Plus(a) | Gram::Field(_, a) | Gram::Retag(_, a) | Gram::Inner { body: a, .. } | Gram::Merge(_, a) | Gram::As(_, a) => walk(a, f),
            Gram::Wrap { body, .. } | Gram::Relabel { body, .. } | Gram::Fold { body, .. } | Gram::Reread { body, .. } | Gram::Flag { body, .. } | Gram::Unless { body, .. } => walk(body, f),
            Gram::Lit(_) | Gram::Sym(_) | Gram::Balanced { .. } | Gram::Any(_) | Gram::Leaf { .. } => {}
        }
    }
    let mut any = false;
    for s in stmts {
        if let Stmt::Node { body, .. } | Stmt::Choice { body, .. } = s {
            walk(body, &mut |g| any |= matches!(g, Gram::Leaf { .. }));
        }
    }
    if !any {
        return Ok(stmts.to_vec());
    }
    let rule = |n: &str| -> Option<(&Gram, bool, bool)> {
        stmts.iter().find_map(|s| match s {
            Stmt::Node { kind, nested, body, .. } if kind == n => Some((body, *nested, true)),
            Stmt::Choice { name, nested, body, .. } if name == n => Some((body, *nested, false)),
            _ => None,
        })
    };
    let name = |r: &str, k: &str, first: bool| format!("{r}\u{0}{} {k}", if first { "first" } else { "leaf" });
    // Each copy to write: the rule, the leaf's kind, whether the copy's first token opens the leaf.
    let mut todo: Vec<(String, String, bool)> = Vec::new();
    struct Cx<'b> {
        kind: &'b str,
        todo: &'b mut Vec<(String, String, bool)>,
    }
    fn copy<'s>(g: &Gram, first: bool, cx: &mut Cx<'_>, rule: &dyn Fn(&str) -> Option<(&'s Gram, bool, bool)>, name: &dyn Fn(&str, &str, bool) -> String) -> Result<Gram, String> {
        let k = cx.kind.to_owned();
        let token = |t: Gram| if first { Gram::As(k.clone(), Box::new(t)) } else { Gram::Merge(k.clone(), Box::new(t)) };
        Ok(match g {
            // A token, or any token but some (`any except '(' ')'`).
            Gram::Lit(_) | Gram::Any(_) => token(g.clone()),
            Gram::Sym(n) => match rule(n) {
                Some((_, _, true)) => return Err(format!("leaf {k}: rule `{n}` makes a node")),
                Some(_) => {
                    if !cx.todo.iter().any(|t| t.0 == *n && t.2 == first) {
                        cx.todo.push((n.clone(), k.clone(), first));
                    }
                    Gram::Sym(name(n, &k, first))
                }
                None => token(g.clone()),
            },
            Gram::Seq(v) => {
                let mut out = Vec::new();
                for (i, x) in v.iter().enumerate() {
                    out.push(copy(x, first && i == 0, cx, rule, name)?);
                }
                Gram::Seq(out)
            }
            Gram::Alt(v) => Gram::Alt(v.iter().map(|x| copy(x, first, cx, rule, name)).collect::<Result<_, _>>()?),
            Gram::Opt(_) | Gram::Star(_) if first => return Err(format!("leaf {k}: its first token may be none")),
            Gram::Opt(a) => Gram::Opt(Box::new(copy(a, false, cx, rule, name)?)),
            Gram::Star(a) => Gram::Star(Box::new(copy(a, false, cx, rule, name)?)),
            Gram::Plus(a) if first => Gram::Seq(vec![copy(a, true, cx, rule, name)?, Gram::Star(Box::new(copy(a, false, cx, rule, name)?))]),
            Gram::Plus(a) => Gram::Plus(Box::new(copy(a, false, cx, rule, name)?)),
            // The leaf's kind is every token's; a field is the leaf's caller's.
            Gram::Field(_, a) | Gram::As(_, a) | Gram::Merge(_, a) => copy(a, first, cx, rule, name)?,
            Gram::Flag { flag, set, body } => Gram::Flag { flag: flag.clone(), set: *set, body: Box::new(copy(body, first, cx, rule, name)?) },
            Gram::Unless { flag, body } => Gram::Unless { flag: flag.clone(), body: Box::new(copy(body, first, cx, rule, name)?) },
            _ => return Err(format!("leaf {k}: its rules make nodes")),
        })
    }
    let mut out = Vec::new();
    for s in stmts {
        out.push(match s {
            Stmt::Node { kind, nested, attached, whole, padded, body } => Stmt::Node { kind: kind.clone(), nested: *nested, attached: *attached, whole: *whole, padded: *padded, body: leaves_in(body, &mut todo, &name)? },
            Stmt::Choice { name: n, supertype, nested, body } => Stmt::Choice { name: n.clone(), supertype: supertype.clone(), nested: *nested, body: leaves_in(body, &mut todo, &name)? },
            s => s.clone(),
        });
    }
    // `leaf K R` in `g`: the first copy of `R`.
    fn leaves_in(g: &Gram, todo: &mut Vec<(String, String, bool)>, name: &dyn Fn(&str, &str, bool) -> String) -> Result<Gram, String> {
        let mut d = |x: &Gram| leaves_in(x, todo, name);
        Ok(match g {
            Gram::Leaf { kind, rule } => {
                if !todo.iter().any(|t| t.0 == *rule && t.1 == *kind && t.2) {
                    todo.push((rule.clone(), kind.clone(), true));
                }
                Gram::Sym(name(rule, kind, true))
            }
            Gram::Seq(v) => Gram::Seq(v.iter().map(&mut d).collect::<Result<_, _>>()?),
            Gram::Alt(v) => Gram::Alt(v.iter().map(&mut d).collect::<Result<_, _>>()?),
            Gram::Opt(a) => Gram::Opt(Box::new(d(a)?)),
            Gram::Star(a) => Gram::Star(Box::new(d(a)?)),
            Gram::Plus(a) => Gram::Plus(Box::new(d(a)?)),
            Gram::Field(f, a) => Gram::Field(f.clone(), Box::new(d(a)?)),
            Gram::Retag(k, a) => Gram::Retag(k.clone(), Box::new(d(a)?)),
            Gram::Inner { field, body } => Gram::Inner { field: field.clone(), body: Box::new(d(body)?) },
            Gram::Merge(k, a) => Gram::Merge(k.clone(), Box::new(d(a)?)),
            Gram::As(k, a) => Gram::As(k.clone(), Box::new(d(a)?)),
            Gram::Wrap { kind, field, moved, slot, body } => Gram::Wrap { kind: kind.clone(), field: field.clone(), moved: moved.clone(), slot: slot.clone(), body: Box::new(d(body)?) },
            Gram::Relabel { field, moved, inner, body } => Gram::Relabel { field: field.clone(), moved: moved.clone(), inner: inner.clone(), body: Box::new(d(body)?) },
            Gram::Fold { kind, body } => Gram::Fold { kind: kind.clone(), body: Box::new(d(body)?) },
            Gram::Reread { reading, body } => Gram::Reread { reading: reading.clone(), body: Box::new(d(body)?) },
            Gram::Flag { flag, set, body } => Gram::Flag { flag: flag.clone(), set: *set, body: Box::new(d(body)?) },
            Gram::Unless { flag, body } => Gram::Unless { flag: flag.clone(), body: Box::new(d(body)?) },
            Gram::Lit(_) | Gram::Sym(_) | Gram::Balanced { .. } | Gram::Any(_) => g.clone(),
        })
    }
    let mut done = 0;
    let mut copies: Vec<(String, String)> = Vec::new();
    while done < todo.len() {
        let (r, k, first) = todo[done].clone();
        done += 1;
        let Some((body, nested, node)) = rule(&r) else { return Err(format!("leaf {k}: no rule `{r}`")) };
        if node {
            return Err(format!("leaf {k}: rule `{r}` makes a node"));
        }
        let mut cx = Cx { kind: &k, todo: &mut todo };
        let body = copy(body, first, &mut cx, &rule, &name)?;
        copies.push((r.clone(), name(&r, &k, first)));
        out.push(Stmt::Choice { name: name(&r, &k, first), supertype: None, nested, body });
    }
    // A mark refused in a rule is refused in its copies.
    for s in &mut out {
        if let Stmt::Refuse { levels, .. } = s {
            let more: Vec<String> = copies.iter().filter(|(r, _)| levels.contains(r)).map(|(_, c)| c.clone()).collect();
            levels.extend(more);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tier2_tests {
    use super::*;

    /// `back_fill` is refused, as a mask's and as a number's, with what to write instead
    /// (decision 0416), with or without the old `deprecated back_fill`; `backward` makes one for
    /// the IR's tests.
    /// A string reader (`read R { … }`) makes the walk's kinds of each quote, its tails and its spec, and their
    /// masks, as the regions written out would be.
    #[test]
    fn a_string_reader_makes_its_kinds() {
        let src = "lexer t\nclass word = 'a'..'z'\nclass pfx = 'f' 'r'\nclass f_l = 'f'\nclass raw_l = 'r'\nclass sq = '\\''\nclass dq = '\"'\nclass bslash = '\\\\'\nclass lb = '{'\nclass rb = '}'\nclass colon = ':'\nclass opens = '('\nclass closes = ')'\nregions hidden {\n  read string {\n    prefix pfx max 2 after word\n    flags raw = raw_l, format = f_l\n    quotes sq | dq triple\n    start quote2\n    text str_text\n    escape esc_seq = bslash check else '\\\\' unless raw\n    braces esc_ib\n    close string_end\n    interpolation format i_open_k = lb .. i_end_k = rb level opens to closes max 7 nest 4 depth a b else deep\n    conversion conv = bang word\n    spec spec_text = colon\n    refuse \"a carriage return\" at fill rb\n    refuse \"deep\" at deep\n  }\n}\ncheck esc_seq = '\\\\' word\nmask str_at = pw | o_str\ntoken string_start = start str_at read string\n";
        let stmts = parse(src).expect("parses");
        let masks: Vec<&str> = stmts.iter().filter_map(|s| if let Stmt::Mask(n, _) = s { Some(n.as_str()) } else { None }).collect();
        assert_eq!(masks[..18], ["pw", "p1", "p2", "raw_q", "format_q", "sq3", "dq3", "sq_c", "dq_c", "sq3_c", "dq3_c", "i_open", "o_f", "o_t", "f_f", "f_t", "o_str", "f_str"]);
        // Its pieces' masks, after the regions, as a grammar writes them; its check's, with each of its tokens.
        assert_eq!(masks[18..], ["in_raw", "t_open", "t_more", "s_body", "body", "r_body", "esc", "fb", "i_at", "icode", "lb_t", "rb_t", "esc_ib", "conv_at", "str_at", "esc_seq_ok", "esc_seq_last", "esc_seq_ok", "esc_seq_last"]);
        let escapes: Vec<String> = stmts.iter().filter_map(|s| if let Stmt::Escape(w, e) = s { Some(format!("{w}: {e:?}")) } else { None }).collect();
        assert_eq!(escapes.len(), 2);
        assert!(escapes[0].starts_with("a carriage return: And(Name(\"f_str\"), Name(\"rb\"))"), "{}", escapes[0]);
        // Its tokens: the string's, the tail's, the spec's, the conversion's.
        let tokens: Vec<&str> = stmts.iter().filter_map(|s| if let Stmt::Token { kind, .. } = s { Some(kind.as_str()) } else { None }).collect();
        assert!(tokens.contains(&"string_start") && tokens.contains(&"i_end_k") && tokens.contains(&"spec_text") && tokens.contains(&"conv"), "{tokens:?}");
        let Some(Stmt::Rounds { regions: Some(r), .. }) = stmts.iter().find(|s| matches!(s, Stmt::Rounds { regions: Some(_), .. })) else { panic!("no regions") };
        let kinds: Vec<&str> = r.kinds.iter().map(|k| k.kind.as_str()).collect();
        assert_eq!(kinds, ["s1", "d1", "s3", "d3", "fs1", "fd1", "fs3", "fd3", "ts1", "td1", "ts3", "td3", "spec"]);
        assert!(r.kinds[8].resumes && r.kinds[8].after == ["fs1"] && r.kinds[4].or.is_some());
        assert_eq!(r.kinds[12].after, ["fs1", "fd1", "fs3", "fd3"]);
        assert_eq!(r.level.as_ref().and_then(|l| l.nest.as_ref()).map(|n| n.0), Some(4));
        assert_eq!(r.readers.len(), 1);
        // An interpolation on a flag the reader has not: refused.
        assert!(parse(&src.replace("flags raw = raw_l, format = f_l", "flags raw = raw_l")).is_err());
    }

    #[test]
    fn back_fill_is_refused() {
        for body in ["mask m = back_fill(q, sp)\n", "number n = back_fill(q, sp, position)\n"] {
            let src = format!("lexer t\nclass q = '\"'\nclass sp = ' '\n{body}");
            assert_eq!(parse(&src).err().as_deref(), Some(BACK_FILL_REMOVED), "{body}");
            let deprecated = format!("lexer t\ndeprecated back_fill\nclass q = '\"'\nclass sp = ' '\n{body}");
            assert_eq!(parse(&deprecated).err().as_deref(), Some(BACK_FILL_REMOVED), "{body}");
        }
        // The IR's tests: a `fill` made a `back_fill` in the parsed statements.
        let src = "lexer t\nclass q = '\"'\nclass sp = ' '\nmask ahead = fill(q, sp)\nnumber n = fill(q, sp, position)\n";
        let stmts = backward(parse(src).expect("parses"), &["ahead", "n"]).expect("both are fills");
        assert!(matches!(&stmts[3], Stmt::Mask(_, Expr::Call(f, _)) if f == "back_fill"));
        assert!(matches!(&stmts[4], Stmt::Number(_, NExpr::Fill { back: true, .. })));
        assert!(backward(parse(src).expect("parses"), &["q"]).is_err());
    }

    /// A gap mark's `before` and `unless before` (decision 0416): the tokens from the one after
    /// it, several of each, a run among them; and a token mark's run.
    #[test]
    fn a_mark_is_before_a_token() {
        let mark = |m: &str| {
            let src = format!("lexer t\nclass lf = '\\n'\n{m}\n");
            parse(&src).map(|s| match s.into_iter().last() {
                Some(Stmt::Mark { next, end, .. }) => (next, end),
                other => panic!("{other:?}"),
            })
        };
        let word = |w: &str| TokenElem::Word(w.as_bytes().to_vec());
        let name = TokenElem::Kind("name".into());
        assert_eq!(mark("mark k = lf, before \".\" | name, end"), Ok((vec![(false, vec![vec![word("."), name.clone()]])], true)));
        assert_eq!(mark("mark k = lf, unless before \"}\""), Ok((vec![(true, vec![vec![word("}")]])], false)));
        // A run of tokens, then the ones after it; several `before`s, each its own.
        assert_eq!(
            mark("mark k = lf, unless before \"else\" ~\"->\", before \"{\" (name | \",\")* \"->\""),
            Ok((vec![(true, vec![vec![word("else")], vec![TokenElem::Not(vec![word("->")])]]), (false, vec![vec![word("{")], vec![TokenElem::Many(vec![name.clone(), word(",")], vec![], vec![])], vec![word("->")]])], false))
        );
        assert!(mark("mark k = lf, before ~\"}\"").is_err());
        assert!(mark("mark k = lf, before end").is_err());
        // A run first or last, two runs side by side, a run of a `~` and more: refused. Two runs
        // with a token between them, and a run's `without`, are read (decision 0632).
        assert!(mark("mark k = lf, before (name)* \"->\"").is_err());
        assert!(mark("mark k = lf, before \"{\" (name)*").is_err());
        assert!(mark("mark k = lf, before \"{\" (name)* (\",\")* \"->\"").is_err());
        let many = |e: Vec<TokenElem>| TokenElem::Many(e, vec![], vec![]);
        assert_eq!(
            mark("mark k = lf, before \"{\" (name)* \",\" (name)* \"->\""),
            Ok((vec![(false, vec![vec![word("{")], vec![many(vec![name.clone()])], vec![word(",")], vec![many(vec![name.clone()])], vec![word("->")]])], false))
        );
        assert!(mark("mark k = lf, before \"{\" (~name without k)* \"->\"").is_ok());
        // `kind "N"`: a kind with a quoted name, not a word (decision 0634).
        assert_eq!(mark("mark k = lf, before kind '\"' | \"a\""), Ok((vec![(false, vec![vec![TokenElem::Kind("\"".into()), word("a")]])], false)));
        let whole = Nest { open: vec![word("(")], close: vec![word(")")], whole: true };
        assert_eq!(
            mark("mark k = lf, before \"{\" (name)* nest (\"(\" to \")\" whole) \"->\""),
            Ok((vec![(false, vec![vec![word("{")], vec![TokenElem::Many(vec![name.clone()], vec![whole], vec![])], vec![word("->")]])], false))
        );
        assert!(mark("mark k = lf, before \"{\" (~name | \",\")* \"->\"").is_err());
        assert_eq!(
            mark("mark k = lf, before \"{\" (~(name | \",\"))* \"->\""),
            Ok((vec![(false, vec![vec![word("{")], vec![TokenElem::Many(vec![TokenElem::Not(vec![name.clone(), word(",")])], vec![], vec![])], vec![word("->")]])], false))
        );
        assert!(parse("lexer t\nmark k = tokens \"{\" (name | \",\")* \"->\"\n").is_ok());
        // A run that counts depths (Q339): each `(O to C)` one; none, a token both, a `~`: refused.
        let angle = Nest { open: vec![word("<")], close: vec![word(">")], whole: false };
        let paren = Nest { open: vec![word("(")], close: vec![word(")")], whole: false };
        assert_eq!(
            mark("mark k = lf, before \"<\" (name | \"<\" | \">\" | \"(\" | \")\")* nest (\"<\" to \">\") (\"(\" to \")\") \">\" \"(\""),
            Ok((vec![(false, vec![vec![word("<")], vec![TokenElem::Many(vec![name.clone(), word("<"), word(">"), word("("), word(")")], vec![angle, paren.clone()], vec![])], vec![word(">")], vec![word("(")]])], false))
        );
        assert!(mark("mark k = lf, before \"<\" (name)* nest \">\"").is_err());
        assert!(mark("mark k = lf, before \"<\" (name)* nest (\"<\" to \"<\") \">\"").is_err());
        assert!(mark("mark k = lf, before \"<\" (name)* nest (~\"<\" to \">\") \">\"").is_err());
        // `ending (C)`: the run's last token (Q342).
        assert_eq!(
            mark("mark k = lf, before \"@\" (~\"{\")* nest (\"(\" to \")\") ending (name | \")\") ~\".\""),
            Ok((vec![(false, vec![vec![word("@")], vec![TokenElem::Many(vec![TokenElem::Not(vec![word("{")])], vec![paren.clone()], vec![name.clone(), word(")")])], vec![TokenElem::Not(vec![word(".")])]])], false))
        );
        assert!(mark("mark k = lf, before \"@\" (name)* ending (~name) \".\"").is_err());
        // Each token of a run without a mark (decision 0673 step 4); after a `~` too, each other token without it
        // (decision 0632: Kotlin's `(~(…) without nl_end)*`; 0698: Python's `(~("def") without newline)*`).
        assert_eq!(
            mark("mark k = lf, before \"{\" (name | \",\" without k)* \"}\""),
            Ok((vec![(false, vec![vec![word("{")], vec![TokenElem::Many(vec![name.clone(), word(","), TokenElem::Without("k".into())], vec![], vec![])], vec![word("}")]])], false))
        );
        assert_eq!(
            mark("mark k = lf, before \"{\" (~name without k)* \"}\""),
            Ok((vec![(false, vec![vec![word("{")], vec![TokenElem::Many(vec![TokenElem::Not(vec![name.clone()]), TokenElem::Without("k".into())], vec![], vec![])], vec![word("}")]])], false))
        );
        assert!(mark("mark k = lf, before \"{\" (name with k without k ~name)* \"}\"").is_err());
    }

    /// A settling mark's `drops` (decision 0416, its questions 0451): parsed with `settles`,
    /// refused without; the records before the token, and those from it.
    #[test]
    fn a_settling_mark_drops_an_extra() {
        let mark = |m: &str| parse(&format!("lexer t\nclass lf = '\\n'\n{m}\n")).map(|s| match s.last() {
            Some(Stmt::Mark { drops, .. }) => drops.clone(),
            _ => vec![],
        });
        let kind = |k: &str| TokenElem::Kind(k.into());
        assert_eq!(
            mark("mark k = lf, settles, drops after ~\";\" c with k before starting \"ae\", drops unless after c before \"as\" x"),
            Ok(vec![
                GapPattern { unless: false, since: false, after: vec![vec![TokenElem::Not(vec![TokenElem::Word(b";".to_vec())])], vec![kind("c"), TokenElem::With("k".into())]], before: vec![vec![TokenElem::Starting(b"ae".to_vec())]] },
                GapPattern { unless: true, since: false, after: vec![vec![kind("c")]], before: vec![vec![TokenElem::Word(b"as".to_vec())], vec![kind("x")]] },
            ])
        );
        assert!(mark("mark k = lf, drops before \"a\"").is_err());
    }

    /// The tier-2 forms of decision 0071, as JSON's tree section writes them.
    #[test]
    fn tree_grammar_parses() {
        let src = r#"
lexer t
tree json {
  node document               = value
  node object nested          = '{' [pair (',' pair)*] '}'
  node pair                   = key: string ':' value: value
  node array nested           = '[' [value (',' value)*] ']'
  node string                 = '"' (string_content | escape_sequence)* '"'
  choice value supertype _value = object | array | string | number | true | false | null
  node list = item+ | '(' ')'
}
"#;
        let stmts = parse(src).expect("parses");
        let Some(Stmt::Tree { body, .. }) = stmts.iter().find(|s| matches!(s, Stmt::Tree { .. })) else { panic!("a tree") };
        let lit = |s: &str| Gram::Lit(s.to_owned());
        let sym = |s: &str| Gram::Sym(s.to_owned());
        assert!(matches!(&body[0], Stmt::Node { kind, nested: false, body: Gram::Sym(v), .. } if kind == "document" && v == "value"));
        let Stmt::Node { nested: true, body: object, .. } = &body[1] else { panic!("object: {:?}", body[1]) };
        let pairs = Gram::Seq(vec![sym("pair"), Gram::Star(Box::new(Gram::Seq(vec![lit(","), sym("pair")])))]);
        assert_eq!(object, &Gram::Seq(vec![lit("{"), Gram::Opt(Box::new(pairs)), lit("}")]));
        let Stmt::Node { body: pair, .. } = &body[2] else { panic!("pair") };
        assert_eq!(pair, &Gram::Seq(vec![Gram::Field("key".into(), Box::new(sym("string"))), lit(":"), Gram::Field("value".into(), Box::new(sym("value")))]));
        let Stmt::Node { body: string, .. } = &body[4] else { panic!("string") };
        assert_eq!(string, &Gram::Seq(vec![lit("\""), Gram::Star(Box::new(Gram::Alt(vec![sym("string_content"), sym("escape_sequence")]))), lit("\"")]));
        let Stmt::Choice { name, supertype: Some(s), body: Gram::Alt(alts), .. } = &body[5] else { panic!("value: {:?}", body[5]) };
        assert_eq!((name.as_str(), s.as_str(), alts.len()), ("value", "_value", 7));
        let Stmt::Node { body: Gram::Alt(alts), .. } = &body[6] else { panic!("list") };
        assert_eq!(alts, &vec![Gram::Plus(Box::new(sym("item"))), Gram::Seq(vec![lit("("), lit(")")])]);
    }

    /// `check KIND = G`, a grammar over a token's bytes; the evaluator refuses a token it does
    /// not match (doc 18 §4).
    /// Numbers: a byte's place, carried back from a run's last byte, a difference, a fill
    /// that restarts at each of its starts, and the compares, with a constant too.
    #[test]
    fn numbers_evaluate_per_byte() {
        let src = "lexer t\nclass tick = '`'\nmask last = tick & ~next(tick)\nnumber end = fill(last, ~tick, position)\nnumber rem = end - position\nmask long = tick & at_least(rem, 3)\nnumber n = fill(long, long, rem)\nmask close = tick & at_least(rem, n) & ~long\nmask over = above(n, rem)\n";
        let stmts = backward(parse(src).expect("parses"), &["end"]).expect("a fill");
        let tables = std::collections::HashMap::new();
        let text = b"a````b``c`````d";
        let out = crate::eval::Ev::run(&stmts, text, &tables).expect("runs");
        let num = |k: &str| match &out.vars[k] {
            crate::eval::Val::N(v) => v.clone(),
            _ => panic!("{k}: not a number"),
        };
        let ones = |k: &str| match &out.vars[k] {
            crate::eval::Val::M(m) => m.ones_iter().collect::<Vec<usize>>(),
            _ => panic!("{k}: not a mask"),
        };
        assert_eq!(num("end"), [0, 4, 4, 4, 4, 0, 7, 7, 0, 13, 13, 13, 13, 13, 0]);
        // Off the runs, `end` is 0: the difference wraps, mod 2^32.
        let w = |k: u32| 0u32.wrapping_sub(k);
        assert_eq!(num("rem"), [0, 3, 2, 1, 0, w(5), 1, 0, w(8), 4, 3, 2, 1, 0, w(14)]);
        assert_eq!(ones("long"), [1, 9, 10]);
        assert_eq!(num("n"), [0, 3, 3, 3, 3, 3, 3, 3, 3, 4, 3, 3, 3, 3, 3]);
        assert_eq!(ones("close"), Vec::<usize>::new(), "no run after a long one as long as it");
        assert!(stmts.iter().any(|s| matches!(s, Stmt::Number(n, NExpr::Sub(..)) if n == "rem")));
        assert_eq!(ones("over"), [2, 3, 4, 6, 7, 11, 12, 13]);
        let bad = "lexer t\nclass q = '\"'\nrounds until settled {\n  carry h = empty\n  number x = fill(q, h, position)\n  next h = prev(at_least(x, 1))\n}\n";
        let stmts = backward(parse(bad).expect("parses"), &["x"]).expect("a fill");
        assert!(strictly_causal(match &stmts[2] {
            Stmt::Rounds { body, .. } => body,
            _ => panic!("rounds"),
        })
        .is_err());
    }

    #[test]
    fn check_matches_a_tokens_bytes() {
        let src = "lexer t\nclass digit = '0'..'9'\nclass nonzero = '1'..'9'\nclass ws = ' '\nmask word = ~ws\ntoken number = start starts(word) last lasts(word)\nskip ws\ncheck number = ['-'] ('0' | nonzero digit*) ['.' digit*]\n";
        let stmts = parse(src).expect("parses");
        let tables = std::collections::HashMap::new();
        let errors = |text: &str| crate::eval::Ev::run(&stmts, text.as_bytes(), &tables).expect("runs").errors.len();
        assert_eq!([errors("0 -12 3. 4.50"), errors("01"), errors("-"), errors("1x"), errors("1..2")], [0, 1, 1, 1, 1]);
    }
}

/// Whether a `rounds` body is strictly causal: each `next X = E` reaches the carries only
/// through a `prev` (its byte `p` reads them at bytes before `p`), and no `next(…)` reads a
/// value that a carry reaches. Then a round is right on every byte the round before was, and on
/// one more: the rounds settle, at most one per byte, and the fixed point is the one value
/// every byte's left context gives (docs/parser-generators/03-bitlex.md §2.7).
pub fn strictly_causal(body: &[Stmt]) -> Result<(), String> {
    use std::collections::{HashMap, HashSet};
    let carries: HashSet<String> = body.iter().filter_map(|s| if let Stmt::Carry(n, _) = s { Some(n.clone()) } else { None }).collect();
    // Per name the body defines: the carries it reaches at its own byte or after (`loose`),
    // and those it reaches at all.
    let mut loose: HashMap<String, HashSet<String>> = HashMap::new();
    let mut any: HashMap<String, HashSet<String>> = HashMap::new();
    fn walk(e: &Expr, carries: &HashSet<String>, loose: &HashMap<String, HashSet<String>>, any: &HashMap<String, HashSet<String>>) -> Result<(HashSet<String>, HashSet<String>), String> {
        let union = |xs: Vec<(HashSet<String>, HashSet<String>)>| {
            xs.into_iter().fold((HashSet::new(), HashSet::new()), |(mut l, mut a), (x, y)| {
                l.extend(x);
                a.extend(y);
                (l, a)
            })
        };
        let arg = |a: &Arg| match a {
            Arg::E(e) => walk(e, carries, loose, any),
            _ => Ok((HashSet::new(), HashSet::new())),
        };
        Ok(match e {
            Expr::Name(n) if carries.contains(n) => (HashSet::from([n.clone()]), HashSet::from([n.clone()])),
            Expr::Name(n) => (loose.get(n).cloned().unwrap_or_default(), any.get(n).cloned().unwrap_or_default()),
            Expr::Empty => (HashSet::new(), HashSet::new()),
            Expr::Not(a) => walk(a, carries, loose, any)?,
            Expr::And(a, b) | Expr::Or(a, b) | Expr::Xor(a, b) => union(vec![walk(a, carries, loose, any)?, walk(b, carries, loose, any)?]),
            Expr::Call(f, args) => {
                let parts = union(args.iter().map(arg).collect::<Result<_, _>>()?);
                match f.as_str() {
                    // `prev(a, k)`, k at least 1: byte `p` reads `a` before `p`.
                    "prev" => (HashSet::new(), parts.1),
                    "next" if !parts.1.is_empty() => return Err(format!("`next` of a value a carry reaches ({})", sorted(&parts.1))),
                    _ => parts,
                }
            }
            Expr::Test { target, arg: a, .. } => {
                let t = (loose.get(target).cloned().unwrap_or_default(), any.get(target).cloned().unwrap_or_default());
                let x = match a {
                    Some(a) => walk(a, carries, loose, any)?,
                    None => (HashSet::new(), HashSet::new()),
                };
                union(vec![t, x])
            }
        })
    }
    fn sorted(s: &HashSet<String>) -> String {
        let mut v: Vec<&String> = s.iter().collect();
        v.sort();
        v.iter().map(|x| x.as_str()).collect::<Vec<_>>().join(", ")
    }
    for s in body {
        match s {
            Stmt::Mask(n, e) => {
                let (l, a) = walk(e, &carries, &loose, &any)?;
                loose.insert(n.clone(), l);
                any.insert(n.clone(), a);
            }
            Stmt::Number(name, e) => {
                type Reach = (HashSet<String>, HashSet<String>);
                fn nwalk(e: &NExpr, w: &dyn Fn(&Expr) -> Result<Reach, String>, loose: &HashMap<String, HashSet<String>>, any: &HashMap<String, HashSet<String>>) -> Result<Reach, String> {
                    Ok(match e {
                        NExpr::Position => (HashSet::new(), HashSet::new()),
                        NExpr::Name(n) => (loose.get(n).cloned().unwrap_or_default(), any.get(n).cloned().unwrap_or_default()),
                        NExpr::Fill { back: true, .. } => return Err("a `back_fill` in `rounds until settled`: it reads the bytes after".into()),
                        NExpr::Fill { s, e, v, .. } => {
                            let mut out = nwalk(v, w, loose, any)?;
                            for x in [s, e] {
                                let (l, a) = w(x)?;
                                out.0.extend(l);
                                out.1.extend(a);
                            }
                            out
                        }
                        NExpr::Sub(a, b) => {
                            let (mut l, mut x) = nwalk(a, w, loose, any)?;
                            let (l2, x2) = nwalk(b, w, loose, any)?;
                            l.extend(l2);
                            x.extend(x2);
                            (l, x)
                        }
                    })
                }
                let (l, a) = nwalk(e, &|x| walk(x, &carries, &loose, &any), &loose, &any)?;
                loose.insert(name.clone(), l);
                any.insert(name.clone(), a);
            }
            Stmt::Reflect { name, a, b, reset, .. } => {
                let mut l = HashSet::new();
                let mut all = HashSet::new();
                for e in [Some(a), Some(b), reset.as_ref()].into_iter().flatten() {
                    let (x, y) = walk(e, &carries, &loose, &any)?;
                    l.extend(x);
                    all.extend(y);
                }
                loose.insert(name.clone(), l);
                any.insert(name.clone(), all);
            }
            Stmt::Next(n, e) => {
                if !carries.contains(n) {
                    return Err(format!("next {n}: no carry of that name"));
                }
                let (l, _) = walk(e, &carries, &loose, &any)?;
                if !l.is_empty() {
                    return Err(format!("next {n} reaches {} with no `prev` on the way: the rounds may not settle", sorted(&l)));
                }
            }
            Stmt::Carry(..) => {}
            other => return Err(format!("in `rounds until settled`, only masks, scans, carries and nexts: {other:?}")),
        }
    }
    Ok(())
}
