//! The functions a rule calls (R13; the *Incremental Primitives* page, §9): one table, each function's name, argument
//! kinds and result kind, its meaning, and the patterns it can be read in.
//!
//! A function is a relation read with its arguments bound. It binds its result, or tests it where the result is bound
//! already. For some arguments it has no value (`x / 0`, `to_number("a")`), and then it gives no row. It never
//! changes, so its Δ is always empty.
//!
//! The meanings are the main engine's (`strings::functions`), ported, with its tests' cases copied into this module's
//! tests. A text is an argument's bytes (an atom's text, UTF-8). A text result is written by `Out`, which first counts
//! it (a map step's `count` phase: its length) and then writes it into the room it was given (its `write` phase): the
//! same code both times.
//!
//! Not here: functions that read the tape (`rr_node_*`, R15's), the world (`git_*`, R19's) or the machine's planning
//! (`rr_admit_pairs`). `by_name` names none of them, and the lowering refuses a call to one, naming why.

use core::fmt::Write as _;

/// An argument or a result: a text (an atom's) or a number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Text,
    Number,
}

/// A function's signature: the name the table knows it by, its arguments and its result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Function {
    pub name: &'static str,
    pub args: &'static [Kind],
    pub ret: Kind,
}

macro_rules! functions {
    ($( $(#[$m:meta])* $id:ident = $name:literal ( $($k:ident),* ) -> $r:ident ;)*) => {
        /// A function, by its place in `FUNCTIONS`.
        #[repr(u32)]
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum F { $( $(#[$m])* $id ),* }

        /// Every function, in `F`'s order.
        pub const FUNCTIONS: &[Function] = &[ $( Function { name: $name, args: &[$(Kind::$k),*], ret: Kind::$r } ),* ];

        impl F {
            /// Every function, in its order.
            pub const ALL: &[F] = &[ $( F::$id ),* ];
        }
    };
}

functions! {
    // Integer arithmetic (`.rerail`'s `+`, `-`, `*`, `/`, `%`, `@add`, …): no value on overflow or for a zero divisor;
    // division truncates.
    Add = "rr_add"(Number, Number) -> Number;
    Sub = "rr_sub"(Number, Number) -> Number;
    Mul = "rr_mul"(Number, Number) -> Number;
    Div = "rr_div"(Number, Number) -> Number;
    Mod = "mod"(Number, Number) -> Number;
    Max = "max"(Number, Number) -> Number;
    Min = "min"(Number, Number) -> Number;
    /// A flat lattice's `@flat_bin(op, a, b)`: `top` (1 << 62) when either side is, the op is not `+`, `-` or `*`,
    /// a product's sides are 2^40 or more, or it overflows.
    FlatBin = "flat_bin"(Text, Number, Number) -> Number;
    /// `@place(path, line)` (`located::place`): the path a symbol's atom; `unset` (-1) for a line outside `0 .. 2^32`.
    Place = "rr_place"(Number, Number) -> Number;
    PlacePath = "rr_place_path"(Number) -> Number;
    PlaceLine = "rr_place_line"(Number) -> Number;
    /// Characters, as SQLite's `length` counts them.
    Strlen = "rr_strlen"(Text) -> Number;
    /// -1, 0 or 1 as `a` sorts before, with or after `b`, by bytes.
    StrCmp = "str_cmp"(Text, Text) -> Number;
    /// Soufflé's `to_number`: C's `strtoll` (`0x…`, `0b…`), none without digits or out of range.
    ToNumber = "to_number"(Text) -> Number;
    SqlInstr = "sql_instr"(Text, Text) -> Number;
    SqlCastInt = "sql_cast_int"(Text) -> Number;
    SqlChar = "sql_char"(Number) -> Text;
    /// `x LIKE pattern`, `x` first (`@like(pattern, x)`, SQL's call order, swaps them: `by_name`).
    SqlLike = "sql_like"(Text, Text) -> Number;
    ToString = "rr_to_string"(Number) -> Text;
    /// C's `%0Nd`, the width clamped to 0..=64.
    ZeroPad = "zero_pad"(Number, Number) -> Text;
    Qname = "qname"(Text, Text) -> Text;
    PkgUp = "pkg_up"(Text, Number) -> Text;
    Head = "head"(Text) -> Text;
    Dir = "dir"(Text) -> Text;
    Join = "join"(Text, Text) -> Text;
    GlobSub = "glob_sub"(Text, Text, Text) -> Text;
    PackageOf = "package_of"(Text) -> Text;
    Slice = "slice"(Text, Number, Number) -> Text;
    JsonStr = "json_str"(Text) -> Text;
    ShellUnquote = "shell_unquote"(Text) -> Text;
    AsciiLower = "ascii_lower"(Text) -> Text;
    SqlUpper = "sql_upper"(Text) -> Text;
    StrConcat = "str_concat"(Text, Text) -> Text;
    /// `str_concat` read backwards: the text between a prefix and a suffix, none when the text has not both.
    StrBetween = "str_between"(Text, Text, Text) -> Text;
    SqlSubstr = "sql_substr"(Text, Number, Number) -> Text;
    SqlSubstr2 = "sql_substr2"(Text, Number) -> Text;
    /// SQLite's `substr` over bytes, read back as text (a cut inside a character reads as U+FFFD); none for "".
    SqlSubstrBytes = "sql_substr_bytes"(Text, Number, Number) -> Text;
    SqlTrim = "sql_trim"(Text) -> Text;
    SqlTrim2 = "sql_trim2"(Text, Text) -> Text;
    SqlLtrim = "sql_ltrim"(Text) -> Text;
    SqlLtrim2 = "sql_ltrim2"(Text, Text) -> Text;
    SqlRtrim2 = "sql_rtrim2"(Text, Text) -> Text;
    SqlReplace = "sql_replace"(Text, Text, Text) -> Text;
    /// `.rerail`'s `substr(s, i, n)`: SQLite's `substr(s, i + 1, n)`.
    Substr = "rr_substr"(Text, Number, Number) -> Text;
    /// Soufflé's floats, as keys that order as the floats do (`float_key`).
    ToFloat = "to_float"(Text) -> Number;
    FloatAdd = "float_add"(Number, Number) -> Number;
    FloatSub = "float_sub"(Number, Number) -> Number;
    FloatMul = "float_mul"(Number, Number) -> Number;
    FloatDiv = "float_div"(Number, Number) -> Number;
    FloatStr = "float_str"(Number) -> Text;
    /// The text's SHA-256, in lower-case hex.
    Sha256 = "sha256"(Text) -> Text;
    /// Rust's `str::to_lowercase`: each character's full lower case (`unicode`), a capital sigma `ς` at a word's end.
    Lower = "lower"(Text) -> Text;
    /// `@convert(s, to, seps)`: `s` in case `to` (`lowerCase`, `upperCase`, `capitalize`, `camelCase`, `pascalCase`,
    /// `snakeCase`, `kebabCase`; any other: `s`), its words split at the separators `seps` names (`dash`,
    /// `underscore`, `dot`, `space`, `slash`, `caseChange`, comma-separated; `""`: all of them).
    Convert = "convert"(Text, Text, Text) -> Text;
    /// The text's Unicode NFKC (`unicode-normalization`'s `nfkc`, the main engine's): each character's compatibility
    /// decomposition, its combining marks in canonical order, then composed (`nfkc`'s tables).
    Nfkc = "nfkc"(Text) -> Text;
    /// CPython 3.13's `repr` of the text as a `str` (`rerail-cpython`'s `str_repr`, the main engine's): `'` quotes
    /// unless it holds `'` and no `"`; the quote and `\\` escaped, `\t \n \r`, other controls and DEL as `\xhh`, a
    /// character `str.isprintable` rejects (`printable`) as `\xhh`, `\uhhhh` or `\Uhhhhhhhh`.
    PyRepr = "py_repr"(Text) -> Text;
    /// ECMAScript's `Number.prototype.toPrecision(p)` of the text's float (`lang_ecma`'s `to_precision`, the main
    /// engine's): `Infinity` or `-Infinity` for an infinite one; none for NaN, a text no float, or `p` past 1..=100.
    ToPrecision = "to_precision"(Text, Number) -> Text;
    /// Whether the third text, a standard padded base64 signature, is Ed25519's of the second's bytes under the first, a
    /// public key in 64 hex digits: `ed25519_dalek`'s `verify_strict` (`facts_base`'s `crypto::ed25519_ok`). 0 for
    /// anything malformed.
    Ed25519Ok = "ed25519_ok"(Text, Text, Text) -> Number;
    /// node-semver's `validRange`: 1 when the text parses as a range, else 0 (`semver`; the main engine's port,
    /// `rerail_lang`'s `semver`, is its oracle).
    SemverValid = "semver_valid"(Text) -> Number;
    /// node-semver's `subset(a, b)`: 1 when every version range `a` admits, `b` admits too, else 0; none unless both
    /// parse.
    SemverSubset = "semver_subset"(Text, Text) -> Number;
    /// The regex functions (R13 T10): regex 1.13.1's meanings, run on the pattern's program (`rx_compile`) by the Pike
    /// VM (`rx`), called with it (`call_rx`; `F::pattern` names the pattern's argument). A pattern regex refuses has
    /// no program: the call has no value, but a test's (`rx`, `irx`), which does not hold (0).
    /// `@rx(s, re)`: 1 when `re` matches somewhere in `s` (`Regex::is_match`), else 0.
    Rx = "rx"(Text, Text) -> Number;
    /// `rx`, its case folded (regex-syntax's `case_insensitive`).
    Irx = "irx"(Text, Text) -> Number;
    /// `@rx_group(s, re, name)`: the text named group `name` took in `re`'s first match of `s`; none when it does not
    /// match, the group took no part, or `re` has no group so named.
    RxGroup = "rx_group"(Text, Text, Text) -> Text;
    /// `@rx_extract(s, re, n)`: the text group `n` (0: the whole match) took in `re`'s first match of `s`; none as
    /// `rx_group`.
    RxExtract = "rx_extract"(Text, Text, Number) -> Text;
    /// `@rx_replace(s, re, rep)`: `s` with each of `re`'s matches replaced by `rep`, its `$` references read
    /// (`Regex::replace_all`).
    RxReplace = "rx_replace"(Text, Text, Text) -> Text;
    /// `@replace_all(s, re, rep)`: `rx_replace`.
    ReplaceAll = "replace_all"(Text, Text, Text) -> Text;
    /// `@count_matches(re, s)`, the pattern first: how many matches `re` has in `s` (`Regex::find_iter`).
    CountMatches = "count_matches"(Text, Text) -> Number;
}

impl F {
    /// The function at `i` in `FUNCTIONS`.
    pub fn of(i: u32) -> Option<F> {
        F::ALL.get(i as usize).copied()
    }

    /// Its signature.
    pub fn sig(self) -> &'static Function {
        &FUNCTIONS[self as usize]
    }

    /// A regex function's pattern: its argument's place (`None`: no regex function).
    pub fn pattern(self) -> Option<usize> {
        match self {
            F::Rx | F::Irx | F::RxGroup | F::RxExtract | F::RxReplace | F::ReplaceAll => Some(1),
            F::CountMatches => Some(0),
            _ => None,
        }
    }

    /// How a regex function's pattern is compiled (`rx_compile::compile`'s `how`).
    pub fn how(self) -> u32 {
        if self == F::Irx { rx_compile::C_FOLD } else { 0 }
    }
}

/// The names a rule calls a function by beside the table's own (`FUNCTIONS`' names): an operator (`+`, `-`, `*`, `/`,
/// `%`), `.rerail`'s names (`@add`, `@strlen`, `@substr`, …) and the data layer's SQL names (`@instr`, `@like`, …).
/// Each with its arity, its function, and whether its first two arguments swap (`@like(pattern, x)` is SQL's order).
pub const ALIASES: &[(&str, u8, F, bool)] = &[
    ("+", 2, F::Add, false),
    ("-", 2, F::Sub, false),
    ("*", 2, F::Mul, false),
    ("/", 2, F::Div, false),
    ("%", 2, F::Mod, false),
    ("add", 2, F::Add, false),
    ("sub", 2, F::Sub, false),
    ("mul", 2, F::Mul, false),
    ("div", 2, F::Div, false),
    ("rr_max", 2, F::Max, false),
    ("rr_min", 2, F::Min, false),
    ("strlen", 1, F::Strlen, false),
    ("length", 1, F::Strlen, false),
    ("sql_length", 1, F::Strlen, false),
    ("to_string", 1, F::ToString, false),
    ("substr", 3, F::Substr, false),
    ("place", 2, F::Place, false),
    ("place_path", 1, F::PlacePath, false),
    ("place_line", 1, F::PlaceLine, false),
    ("instr", 2, F::SqlInstr, false),
    ("trim", 1, F::SqlTrim, false),
    ("trim", 2, F::SqlTrim2, false),
    ("ltrim", 1, F::SqlLtrim, false),
    ("ltrim", 2, F::SqlLtrim2, false),
    ("rtrim", 2, F::SqlRtrim2, false),
    ("upper", 1, F::SqlUpper, false),
    ("replace", 3, F::SqlReplace, false),
    ("like", 2, F::SqlLike, true),
    ("cast_int", 1, F::SqlCastInt, false),
    ("char", 1, F::SqlChar, false),
    ("substr_bytes", 3, F::SqlSubstrBytes, false),
    ("sql_lower", 1, F::AsciiLower, false),
    ("rx_matches", 2, F::Rx, false),
];

/// Every name a call may use: the aliases, then each function's own. The language's names carry them, in this order
/// (`intern::language_names`), and its table each one's `name_word`.
pub fn names() -> impl DoubleEndedIterator<Item = (&'static str, u8, F, bool)> + Clone {
    ALIASES.iter().copied().chain(F::ALL.iter().map(|&f| (f.sig().name, f.sig().args.len() as u8, f, false)))
}

/// How many names `names` gives.
pub const NAMES: usize = ALIASES.len() + FUNCTIONS.len();

/// A name's word: its function, its arity a byte up, and its swap two bytes up.
pub const fn name_word(arity: u8, f: F, swap: bool) -> u32 {
    f as u32 | (arity as u32) << 8 | (swap as u32) << 16
}

/// The most inverse readings a function has (`inverses`).
pub const INVERSES: usize = 2;
/// A name's words (the language block's and the chain block's, `name_words`): its word, then each inverse reading's of
/// its function (0: none).
pub const NAME_WORDS: usize = 1 + INVERSES;

/// A name's words: `name_word`, then `inverse_word` of each of its function's inverse readings (0 past them).
pub fn name_words(arity: u8, f: F, swap: bool) -> [u32; NAME_WORDS] {
    let mut out = [0; NAME_WORDS];
    out[0] = name_word(arity, f, swap);
    for (x, i) in inverses(f).iter().enumerate() {
        out[1 + x] = inverse_word(i);
    }
    out
}

/// An inverse reading's word: the arguments it needs bound (bits 0-3), the one it binds (4-7), the function it reads
/// by (8-15) and that one's arguments' count (16-19), then each of those arguments' source, four bits each from bit 20
/// (`src_code`). Never 0: `via` reads one argument at least.
pub fn inverse_word(i: &Inverse) -> u32 {
    let mut w = u32::from(i.bound) | u32::from(i.binds) << 4 | (i.via as u32) << 8 | (i.via.sig().args.len() as u32) << 16;
    for (x, a) in i.args.iter().enumerate() {
        w |= src_code(*a) << (20 + 4 * x);
    }
    w
}

/// A source's code in an inverse's word: an argument its number, the result 14, the empty text 15.
pub const fn src_code(a: Src) -> u32 {
    match a {
        Src::Arg(i) => i as u32,
        Src::Result => 14,
        Src::Empty => 15,
    }
}

/// A name's word's parts (`name_word`'s).
pub fn of_word(w: u32) -> Option<(u8, F, bool)> {
    Some(((w >> 8) as u8, F::of(w & 0xFF)?, w >> 16 & 1 != 0))
}

/// The function a rule's call `name` with `arity` arguments is, and whether its first two arguments swap (`names`'
/// first that matches).
pub fn by_name(name: &[u8], arity: usize) -> Option<(F, bool)> {
    names().find(|&(n, a, _, _)| n.as_bytes() == name && a as usize == arity).map(|(_, _, f, swap)| (f, swap))
}

/// A step's entries for function `f`: the most arguments it or one of its inverses reads, and its result.
pub fn entries(f: F) -> usize {
    1 + inverses(f).iter().map(|i| i.via.sig().args.len()).fold(f.sig().args.len(), usize::max)
}

/// How a call of `f` runs once some of its places are bound: forward, every argument bound (its result then bound by
/// it, or tested); or by an inverse, its result and the inverse's arguments bound, binding the one argument left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pattern {
    Forward,
    Inverse(Inverse),
}

/// `f`'s pattern once the arguments in `bound` (a bit an argument, in `f`'s order) and, with `result`, its result are
/// bound; `None`: not yet (or never, where an argument is `_`: `wild`).
pub fn pattern(f: F, bound: u8, wild: bool, result: bool) -> Option<Pattern> {
    let full = ((1u16 << f.sig().args.len()) - 1) as u8;
    if wild {
        return None;
    }
    if bound & full == full {
        return Some(Pattern::Forward);
    }
    if !result || (full & !bound).count_ones() != 1 {
        return None;
    }
    inverses(f).iter().find(|i| i.bound == bound & full && full & !bound == 1 << i.binds).map(|&i| Pattern::Inverse(i))
}

/// Where an inverse reading takes an argument from: the call's result, one of its arguments, or the empty text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Src {
    Result,
    Arg(u8),
    Empty,
}

/// A function read backwards: with its result and the arguments `bound` (a mask of argument places) bound, argument
/// `binds` is `via` of `args`. Reading it so gives the rows the forward reading gives where it has a value, and no
/// others: `via`'s value put back through the function gives the result again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Inverse {
    pub bound: u8,
    pub binds: u8,
    pub via: F,
    pub args: [Src; 3],
}

/// The inverse readings of `f`: `@add` with its result and one operand bound gives the other; `@sub` alike;
/// `@str_concat` with its result and one part bound gives the other (`str_between`).
pub fn inverses(f: F) -> &'static [Inverse] {
    use Src::{Arg, Empty, Result};
    const fn inv(bound: u8, binds: u8, via: F, args: [Src; 3]) -> Inverse {
        Inverse { bound, binds, via, args }
    }
    const ADD: &[Inverse] = &[inv(0b01, 1, F::Sub, [Result, Arg(0), Empty]), inv(0b10, 0, F::Sub, [Result, Arg(1), Empty])];
    const SUB: &[Inverse] = &[inv(0b01, 1, F::Sub, [Arg(0), Result, Empty]), inv(0b10, 0, F::Add, [Result, Arg(1), Empty])];
    const CONCAT: &[Inverse] = &[inv(0b01, 1, F::StrBetween, [Result, Arg(0), Empty]), inv(0b10, 0, F::StrBetween, [Result, Empty, Arg(1)])];
    match f {
        F::Add => ADD,
        F::Sub => SUB,
        F::StrConcat => CONCAT,
        _ => &[],
    }
}

/// An argument's value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arg<'a> {
    Number(i64),
    Text(&'a [u8]),
}

/// A call's value: a number, or a text, which its `Out` holds (counted, or written).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Value {
    Number(i64),
    Text,
}

/// A text result: counted (`Out::count`: its length, the map step's `count` phase), or written into the room the
/// count gave it (`Out::into`). The same code makes it both times, so the count is the length written.
pub struct Out<'a> {
    buf: Option<&'a mut [u8]>,
    /// A comparison's text: each byte put is compared with it where it would be written (`compare`).
    want: Option<&'a [u8]>,
    differs: bool,
    n: usize,
}

impl Out<'_> {
    /// A count: nothing written, the length kept.
    pub fn count() -> Out<'static> {
        Out { buf: None, want: None, differs: false, n: 0 }
    }

    /// Whether the text put is `want`'s (a `compare`'s): every byte where it would be written, and its length.
    pub fn matches(&self) -> bool {
        !self.differs && self.want.is_some_and(|w| w.len() == self.n)
    }

    /// The length counted or written.
    pub fn len(&self) -> usize {
        self.n
    }

    /// Whether nothing was put.
    pub fn is_empty(&self) -> bool {
        self.n == 0
    }

    fn push(&mut self, b: &[u8]) {
        if let Some(d) = self.buf.as_deref_mut().and_then(|buf| buf.get_mut(self.n..self.n + b.len())) {
            d.copy_from_slice(b);
        }
        if let Some(w) = self.want {
            self.differs |= w.get(self.n..self.n + b.len()) != Some(b);
        }
        self.n += b.len();
    }

    fn push_str(&mut self, s: &str) {
        self.push(s.as_bytes());
    }

    fn push_char(&mut self, c: char) {
        self.push_str(c.encode_utf8(&mut [0; 4]));
    }

    /// `s` written at `at`, a place this text's count gave (a text made back to front: `join`).
    fn put_at(&mut self, at: usize, s: &str) {
        if let Some(d) = self.buf.as_deref_mut().and_then(|buf| buf.get_mut(at..at + s.len())) {
            d.copy_from_slice(s.as_bytes());
        }
        if let Some(w) = self.want {
            self.differs |= w.get(at..at + s.len()) != Some(s.as_bytes());
        }
    }
}

impl<'a> Out<'a> {
    /// A text written into `buf`, the room its count gave.
    pub fn into(buf: &'a mut [u8]) -> Out<'a> {
        Out { buf: Some(buf), want: None, differs: false, n: 0 }
    }

    /// A text compared with `want` as it is made, nothing written (a test of a bound result: `matches`).
    pub fn compare(want: &'a [u8]) -> Out<'a> {
        Out { buf: None, want: Some(want), differs: false, n: 0 }
    }
}

impl core::fmt::Write for Out<'_> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        self.push_str(s);
        Ok(())
    }
}

/// `args` read as `f`'s kinds: its texts (UTF-8) and its numbers, by place; `None` for a wrong kind or count, or a text
/// that is not UTF-8.
fn read_args<'a>(f: F, args: &[Arg<'a>]) -> Option<([&'a str; 3], [i64; 3])> {
    let sig = f.sig();
    if args.len() != sig.args.len() {
        return None;
    }
    let mut t: [&str; 3] = [""; 3];
    let mut n: [i64; 3] = [0; 3];
    for (i, (a, k)) in args.iter().zip(sig.args).enumerate() {
        match (a, k) {
            (Arg::Text(b), Kind::Text) => t[i] = core::str::from_utf8(b).ok()?,
            (Arg::Number(v), Kind::Number) => n[i] = *v,
            _ => return None,
        }
    }
    Some((t, n))
}

/// A regex function's program and the Pike VM's scratch: the pattern's program (`None`: regex refuses the pattern),
/// compiled as the function asks (`F::how`), `rx::scratch_words` of it in `sc` at least, and the states visited.
pub struct Rx<'a> {
    pub prog: Option<&'a [u8]>,
    pub sc: &'a mut [u32],
    pub work: &'a core::cell::Cell<u64>,
}

/// Regex function `f` (`F::pattern`) of `args`, its pattern's program in `rx`: its value, a text's put into `out`;
/// `None` as `call`'s.
pub fn call_rx(f: F, args: &[Arg<'_>], rx: &mut Rx<'_>, out: &mut Out<'_>) -> Option<Value> {
    use rx::{expand, group_of, group_span, named, next_match, search, Walk};
    let (t, n) = read_args(f, args)?;
    let pat = t[f.pattern()?].as_bytes();
    let Some(p) = rx.prog else {
        return matches!(f, F::Rx | F::Irx).then_some(Value::Number(0));
    };
    let (sc, work) = (&mut *rx.sc, rx.work);
    match f {
        F::Rx | F::Irx => Some(Value::Number(i64::from(search(p, t[0].as_bytes(), 0, false, sc, work)))),
        F::CountMatches => {
            let (x, mut w, mut k) = (t[1].as_bytes(), Walk::NEW, 0i64);
            while next_match(p, x, &mut w, sc, work) {
                k += 1;
            }
            Some(Value::Number(k))
        }
        F::RxGroup | F::RxExtract => {
            let x = t[0].as_bytes();
            if !search(p, x, 0, false, sc, work) {
                return None;
            }
            let g = if f == F::RxGroup { named(p, group_of(pat, t[2].as_bytes())?)? } else { u32::try_from(n[2]).ok()? };
            let (a, b) = group_span(p, sc, g)?;
            out.push(&x[a..b]);
            Some(Value::Text)
        }
        F::RxReplace | F::ReplaceAll => {
            let (x, rep, mut w, mut last) = (t[0].as_bytes(), t[2].as_bytes(), Walk::NEW, 0usize);
            while next_match(p, x, &mut w, sc, work) {
                let (a, b) = group_span(p, sc, 0).expect("a match's span");
                out.push(&x[last..a]);
                expand(p, pat, x, sc, rep, &mut |piece| out.push(piece));
                last = b;
            }
            out.push(&x[last..]);
            Some(Value::Text)
        }
        _ => None,
    }
}

/// Function `f` of `args` (its signature's kinds, in order): its value, a text's put into `out`; `None` where it has
/// none (a wrong kind, a text that is not UTF-8, or a value the function has none for).
/// A regex function (`F::pattern`) is called by `call_rx`, with its program: here it has no value.
pub fn call(f: F, args: &[Arg<'_>], out: &mut Out<'_>) -> Option<Value> {
    let (t, n) = read_args(f, args)?;
    if f.pattern().is_some() {
        return None;
    }
    let num = |v: i64| Some(Value::Number(v));
    let text = Some(Value::Text);
    match f {
        F::Add => n[0].checked_add(n[1]).map(Value::Number),
        F::Sub => n[0].checked_sub(n[1]).map(Value::Number),
        F::Mul => n[0].checked_mul(n[1]).map(Value::Number),
        F::Div => n[0].checked_div(n[1]).map(Value::Number),
        F::Mod => n[0].checked_rem(n[1]).map(Value::Number),
        F::Max => num(n[0].max(n[1])),
        F::Min => num(n[0].min(n[1])),
        F::FlatBin => num(flat_bin(t[0], n[1], n[2])),
        F::Place => num(rerail_blocks::located::place(n[0], n[1]).unwrap_or(-1)),
        F::PlacePath => rerail_blocks::located::place_parts(n[0]).map(|(p, _)| Value::Number(p)),
        F::PlaceLine => rerail_blocks::located::place_parts(n[0]).map(|(_, l)| Value::Number(l)),
        F::Strlen => num(t[0].chars().count() as i64),
        F::StrCmp => num(t[0].cmp(t[1]) as i64),
        F::ToNumber => to_number(t[0]).map(Value::Number),
        F::SqlInstr => num(t[0].find(t[1]).map_or(0, |at| t[0][..at].chars().count() as i64 + 1)),
        F::SqlCastInt => num(sql_cast_int(t[0])),
        F::SqlChar => {
            out.push_char(u32::try_from(n[0]).ok().and_then(char::from_u32).unwrap_or('\u{FFFD}'));
            text
        }
        F::SqlLike => num(i64::from(sql_like(t[1], t[0]))),
        F::ToString => {
            let _ = write!(out, "{}", n[0]);
            text
        }
        F::ZeroPad => {
            let _ = write!(out, "{:0w$}", n[0], w = n[1].clamp(0, 64) as usize);
            text
        }
        F::Qname => {
            out.push_str(t[0]);
            out.push_str("#");
            out.push_str(t[1]);
            text
        }
        F::PkgUp => {
            out.push_str(pkg_up(t[0], n[1]));
            text
        }
        F::Head => {
            out.push_str(t[0].split('.').next().unwrap_or(""));
            text
        }
        F::Dir => {
            out.push_str(t[0].rsplit_once('/').map_or("", |(d, _)| d));
            text
        }
        F::Join => {
            join(t[0], t[1], out);
            text
        }
        F::GlobSub => {
            glob_sub(t[0], t[1], t[2], out);
            text
        }
        F::PackageOf => {
            out.push_str(t[0]);
            text
        }
        F::Slice => {
            out.push_str(slice(t[0], n[1], n[2]));
            text
        }
        F::JsonStr => {
            json_str(t[0], out);
            text
        }
        F::ShellUnquote => {
            shell_unquote(t[0], out);
            text
        }
        F::AsciiLower => {
            for b in t[0].bytes() {
                out.push(&[b.to_ascii_lowercase()]);
            }
            text
        }
        F::SqlUpper => {
            for b in t[0].bytes() {
                out.push(&[b.to_ascii_uppercase()]);
            }
            text
        }
        F::StrConcat => {
            out.push_str(t[0]);
            out.push_str(t[1]);
            text
        }
        F::StrBetween => {
            out.push_str(t[0].strip_prefix(t[1]).and_then(|rest| rest.strip_suffix(t[2]))?);
            text
        }
        F::SqlSubstr => {
            out.push_str(chars_range(t[0], substr_range(t[0].chars().count(), n[1], Some(n[2]))));
            text
        }
        F::SqlSubstr2 => {
            out.push_str(chars_range(t[0], substr_range(t[0].chars().count(), n[1], None)));
            text
        }
        F::SqlSubstrBytes => {
            if t[0].is_empty() {
                return None;
            }
            let (a, b) = substr_range(t[0].len(), n[1], Some(n[2]));
            for chunk in t[0].as_bytes()[a..b].utf8_chunks() {
                out.push_str(chunk.valid());
                if !chunk.invalid().is_empty() {
                    out.push_char('\u{FFFD}');
                }
            }
            text
        }
        F::SqlTrim => {
            out.push_str(t[0].trim_matches(' '));
            text
        }
        F::SqlTrim2 => {
            out.push_str(t[0].trim_matches(|c| t[1].contains(c)));
            text
        }
        F::SqlLtrim => {
            out.push_str(t[0].trim_start_matches(' '));
            text
        }
        F::SqlLtrim2 => {
            out.push_str(t[0].trim_start_matches(|c| t[1].contains(c)));
            text
        }
        F::SqlRtrim2 => {
            out.push_str(t[0].trim_end_matches(|c| t[1].contains(c)));
            text
        }
        F::SqlReplace => {
            if t[1].is_empty() {
                out.push_str(t[0]);
            } else {
                let mut last = 0;
                for (at, _) in t[0].match_indices(t[1]) {
                    out.push_str(&t[0][last..at]);
                    out.push_str(t[2]);
                    last = at + t[1].len();
                }
                out.push_str(&t[0][last..]);
            }
            text
        }
        F::Substr => {
            out.push_str(chars_range(t[0], substr_range(t[0].chars().count(), n[1].saturating_add(1), Some(n[2]))));
            text
        }
        F::ToFloat => t[0].trim().parse::<f64>().ok().filter(|f| !f.is_nan()).map(|f| Value::Number(float_key(f))),
        F::FloatAdd | F::FloatSub | F::FloatMul | F::FloatDiv => {
            let (a, b) = (float_of(n[0]), float_of(n[1]));
            let v = match f {
                F::FloatAdd => a + b,
                F::FloatSub => a - b,
                F::FloatMul => a * b,
                _ => a / b,
            };
            (!v.is_nan()).then(|| Value::Number(float_key(v)))
        }
        F::FloatStr => {
            let _ = write!(out, "{}", float_of(n[0]));
            text
        }
        F::Lower => {
            lower_str(t[0], out);
            text
        }
        F::Convert => {
            convert(t[0], t[1], t[2], out);
            text
        }
        F::Nfkc => {
            nfkc(t[0], out);
            text
        }
        F::PyRepr => {
            py_repr(t[0], out);
            text
        }
        F::ToPrecision => {
            let f = t[0].trim().parse::<f64>().ok().filter(|f| !f.is_nan() && (1..=100).contains(&n[1]))?;
            if f.is_infinite() {
                out.push_str(if f > 0.0 { "Infinity" } else { "-Infinity" });
            } else {
                to_precision(f, n[1] as usize, out);
            }
            text
        }
        F::Ed25519Ok => Some(Value::Number(i64::from(ed25519_ok(t[0].as_bytes(), t[1].as_bytes(), t[2].as_bytes())))),
        F::SemverValid => num(i64::from(semver::valid(t[0].as_bytes()))),
        F::SemverSubset => semver::subset(t[0].as_bytes(), t[1].as_bytes()).map(|b| Value::Number(i64::from(b))),
        // `call_rx`'s, refused above.
        F::Rx | F::Irx | F::RxGroup | F::RxExtract | F::RxReplace | F::ReplaceAll | F::CountMatches => None,
        F::Sha256 => {
            for b in sha256(t[0].as_bytes()) {
                let _ = write!(out, "{b:02x}");
            }
            text
        }
    }
}

fn flat_bin(op: &str, x: i64, y: i64) -> i64 {
    const TOP: i64 = 1 << 62;
    let small = |v: i64| v.unsigned_abs() < 1 << 40;
    let v = match op {
        _ if x == TOP || y == TOP => None,
        "+" => x.checked_add(y),
        "-" => x.checked_sub(y),
        "*" if small(x) && small(y) => x.checked_mul(y),
        _ => None,
    };
    v.unwrap_or(TOP)
}

/// A float as an integer key that orders as the floats do: its bits, with every bit but the sign flipped for a
/// negative float; -0.0 is 0.0.
pub fn float_key(f: f64) -> i64 {
    let bits = (if f == 0.0 { 0.0 } else { f }).to_bits() as i64;
    if bits < 0 { bits ^ i64::MAX } else { bits }
}

/// The float of a key (`float_key`).
pub fn float_of(key: i64) -> f64 {
    f64::from_bits((if key < 0 { key ^ i64::MAX } else { key }) as u64)
}

/// Soufflé's `to_number(s)`: `0x…` hexadecimal and `0b…` binary (either after a `-`), else decimal, as C's `strtoll`.
fn to_number(s: &str) -> Option<i64> {
    if let Some(rest) = s.strip_prefix("-0b") {
        return strtoll(rest, 2, true);
    }
    if let Some(rest) = s.strip_prefix("0b") {
        return strtoll(rest, 2, false);
    }
    strtoll(s, if s.starts_with("0x") || s.starts_with("-0x") { 16 } else { 10 }, false)
}

/// C's `strtoll(s, base)` as C++'s `stoll` uses it: none where `stoll` throws (no digits, out of range). `signed` is a
/// `-` already read (`-0b…` is `strtoll("-…", 2)`: its sign read, the digits next).
fn strtoll(s: &str, base: u32, signed: bool) -> Option<i64> {
    let (neg, s) = if signed {
        (true, s)
    } else {
        let s = s.trim_start_matches([' ', '\t', '\n', '\u{b}', '\u{c}', '\r']);
        match s.as_bytes().first() {
            Some(b'-') => (true, &s[1..]),
            Some(b'+') => (false, &s[1..]),
            _ => (false, s),
        }
    };
    let s = match s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        Some(rest) if base == 16 && rest.starts_with(|c: char| c.is_ascii_hexdigit()) => rest,
        _ => s,
    };
    let digits = s.find(|c: char| !c.is_digit(base)).unwrap_or(s.len());
    if digits == 0 {
        return None;
    }
    let magnitude = i128::from_str_radix(&s[..digits], base).ok()?;
    i64::try_from(if neg { -magnitude } else { magnitude }).ok()
}

/// SQLite's `CAST(x AS INTEGER)` of text: its leading integer (after spaces, with a sign), 0 where it has none.
fn sql_cast_int(x: &str) -> i64 {
    let t = x.trim_start();
    let (sign, digits) = match t.as_bytes().first() {
        Some(b'-') => (-1, &t[1..]),
        Some(b'+') => (1, &t[1..]),
        _ => (1, t),
    };
    let end = digits.bytes().position(|b| !b.is_ascii_digit()).unwrap_or(digits.len());
    digits[..end].parse::<i64>().map_or(0, |v| sign * v)
}

/// SQLite's `x LIKE pattern` (`like(pattern, x)`): `%` any run, `_` one character, ASCII letters in either case.
fn sql_like(p: &str, s: &str) -> bool {
    let mut pc = p.chars();
    match pc.next() {
        None => s.is_empty(),
        Some('%') => {
            let rest = pc.as_str();
            let mut t = s;
            loop {
                if sql_like(rest, t) {
                    return true;
                }
                let mut tc = t.chars();
                if tc.next().is_none() {
                    return false;
                }
                t = tc.as_str();
            }
        }
        Some(c) => {
            let mut sc = s.chars();
            match sc.next() {
                Some(d) if c == '_' || c.eq_ignore_ascii_case(&d) => sql_like(pc.as_str(), sc.as_str()),
                _ => false,
            }
        }
    }
}

/// `@pkg_up("a.b.c", 1)` = `"a.b"`: `q` without its last `k` dotted parts; `""` past the root.
fn pkg_up(q: &str, k: i64) -> &str {
    if q.is_empty() {
        return "";
    }
    let parts = q.split('.').count();
    let keep = parts.saturating_sub(usize::try_from(k.max(0)).unwrap_or(usize::MAX));
    if keep == 0 {
        return "";
    }
    q.match_indices('.').nth(keep - 1).map_or(q, |(at, _)| &q[..at])
}

/// `@join("src/a", "../c")` = `"src/c"`: the path `rel` names from `dir`, with `.` and `..` resolved. Made back to
/// front: a part is kept unless a `..` after it takes it, so the parts are walked from the end, counted, then written
/// from the end of the room the count gave.
fn join(dir: &str, rel: &str, out: &mut Out<'_>) {
    let base = if rel.starts_with('/') { "" } else { dir };
    // Every part, from the last: `rel`'s, whose `.` and `..` are resolved, then `dir`'s, taken as they stand.
    let parts = || rel.rsplit('/').map(|p| (p, true)).chain(base.rsplit('/').map(|p| (p, false)));
    let kept = || {
        let mut skip = 0usize;
        parts()
            .filter(move |&(p, resolved)| match p {
                "" => false,
                "." if resolved => false,
                ".." if resolved => {
                    skip += 1;
                    false
                }
                _ if skip > 0 => {
                    skip -= 1;
                    false
                }
                _ => true,
            })
            .map(|(p, _)| p)
    };
    let (len, count) = kept().fold((0, 0), |(l, c), p| (l + p.len(), c + 1));
    let total = len + count.max(1) - 1;
    let start = out.n;
    let mut end = start + total;
    for (i, p) in kept().enumerate() {
        if i > 0 {
            end -= 1;
            out.put_at(end, "/");
        }
        end -= p.len();
        out.put_at(end, p);
    }
    out.n = start + total;
}

/// `@glob_sub("@/*", "src/*", "@/lib/x")` = `"src/lib/x"`: `s` matched against `pat` (one `*`, or none), and what
/// the `*` matched put in `to`'s first `*`; `""` if it does not match.
fn glob_sub(pat: &str, to: &str, s: &str, out: &mut Out<'_>) {
    match pat.split_once('*') {
        None if s == pat => out.push_str(to),
        None => {}
        Some((before, after)) if s.len() >= before.len() + after.len() && s.starts_with(before) && s.ends_with(after) => {
            let mid = &s[before.len()..s.len() - after.len()];
            match to.split_once('*') {
                Some((a, b)) => {
                    out.push_str(a);
                    out.push_str(mid);
                    out.push_str(b);
                }
                None => out.push_str(to),
            }
        }
        Some(_) => {}
    }
}

/// `@slice("_name", 1, 5)` = `"name"`: characters `start` to `end - 1`, a negative position counting from the end.
fn slice(s: &str, start: i64, end: i64) -> &str {
    let n = s.chars().count() as i64;
    let at = |i: i64| (if i < 0 { n + i } else { i }).clamp(0, n) as usize;
    let (a, b) = (at(start), at(end));
    if a >= b { "" } else { chars_range(s, (a, b)) }
}

/// Characters `a..b` of `s`.
fn chars_range(s: &str, (a, b): (usize, usize)) -> &str {
    let byte = |k: usize| s.char_indices().nth(k).map_or(s.len(), |(i, _)| i);
    let from = byte(a);
    &s[from..from + s[from..].char_indices().nth(b - a).map_or(s.len() - from, |(i, _)| i)]
}

/// `substr`'s range of `len` items, as SQLite's `substrFunc` computes it (`y` from 1, or from the end where negative;
/// `z` none for `substr(x, y)`, a negative `z` the items before `y`).
fn substr_range(len: usize, y: i64, z: Option<i64>) -> (usize, usize) {
    let len = len as i64;
    let (mut p1, mut p2) = (y, z.unwrap_or(i64::MAX / 2));
    let negative = p2 < 0;
    if negative {
        p2 = p2.saturating_neg();
    }
    if p1 < 0 {
        p1 += len;
        if p1 < 0 {
            p2 = p2.saturating_add(p1).max(0);
            p1 = 0;
        }
    } else if p1 > 0 {
        p1 -= 1;
    } else if p2 > 0 {
        p2 -= 1;
    }
    if negative {
        p1 -= p2;
        if p1 < 0 {
            p2 += p1;
            p1 = 0;
        }
    }
    let start = p1.clamp(0, len) as usize;
    let end = p1.saturating_add(p2).clamp(0, len) as usize;
    (start, end.max(start))
}

/// `s` as a JSON string literal, quotes included: `"`, `\` and controls escaped, non-ASCII kept.
fn json_str(s: &str, out: &mut Out<'_>) {
    out.push_str("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push_char(c),
        }
    }
    out.push_str("\"");
}

/// A POSIX shell word's value: `'…'` as it stands, `"…"` with `\` escaping only `$`, `` ` ``, `"`, `\` and a newline,
/// and a `\` outside quotes escaping the next character.
fn shell_unquote(w: &str, out: &mut Out<'_>) {
    let mut chars = w.chars();
    while let Some(c) = chars.next() {
        match c {
            '\'' => {
                for c in chars.by_ref().take_while(|&c| c != '\'') {
                    out.push_char(c);
                }
            }
            '"' => {
                while let Some(c) = chars.next() {
                    match c {
                        '"' => break,
                        '\\' => match chars.next() {
                            Some(e @ ('$' | '`' | '"' | '\\')) => out.push_char(e),
                            Some('\n') => {}
                            Some(e) => {
                                out.push_char('\\');
                                out.push_char(e);
                            }
                            None => out.push_char('\\'),
                        },
                        c => out.push_char(c),
                    }
                }
            }
            '\\' => match chars.next() {
                Some('\n') => {}
                Some(e) => out.push_char(e),
                None => out.push_char('\\'),
            },
            c => out.push_char(c),
        }
    }
}

/// SHA-256 (FIPS 180-4) of `m`.
fn sha256(m: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3,
        0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
        0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208,
        0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    // The message's blocks, the last one or two padded: `0x80`, zeros, then its length in bits.
    let blocks = (m.len() + 9).div_ceil(64);
    for b in 0..blocks {
        let mut block = [0u8; 64];
        for (i, x) in block.iter_mut().enumerate() {
            let at = b * 64 + i;
            *x = match at {
                _ if at < m.len() => m[at],
                _ if at == m.len() => 0x80,
                _ if at >= blocks * 64 - 8 => ((m.len() as u64 * 8) >> (8 * (blocks * 64 - 1 - at))) as u8,
                _ => 0,
            };
        }
        let mut w = [0u32; 64];
        for i in 0..64 {
            w[i] = if i < 16 {
                u32::from_be_bytes([block[4 * i], block[4 * i + 1], block[4 * i + 2], block[4 * i + 3]])
            } else {
                let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
                let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
                w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1)
            };
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v = [t1.wrapping_add(t2), v[0], v[1], v[2], v[3].wrapping_add(t1), v[4], v[5], v[6]];
        }
        for (x, y) in h.iter_mut().zip(v) {
            *x = x.wrapping_add(y);
        }
    }
    let mut d = [0u8; 32];
    for (i, x) in h.iter().enumerate() {
        d[4 * i..4 * i + 4].copy_from_slice(&x.to_be_bytes());
    }
    d
}

pub mod unicode;
// The twins hold no `static` (the crate's rules): its tables are constants, read where used.
#[allow(clippy::large_const_arrays)]
pub mod nfkc;
pub mod printable;
pub mod semver;
pub mod rx;
pub mod rx_compile;
pub mod rx_tables;
pub mod rx_word;

/// Whether `c` lies in one of the inclusive ranges `r` (sorted, apart).
fn in_ranges(r: &[(u32, u32)], c: char) -> bool {
    let c = c as u32;
    r.get(r.partition_point(|&(_, hi)| hi < c)).is_some_and(|&(lo, _)| lo <= c)
}

/// `c`'s case by a map's `runs` and `multi` (`unicode`'s): its one to three characters, put into `out`.
fn case_of(runs: &[(u32, u32, i32, u32)], multi: &[(u32, [u32; 3])], c: char, out: &mut Out<'_>) {
    let x = c as u32;
    if let Ok(i) = multi.binary_search_by_key(&x, |m| m.0) {
        for &m in multi[i].1.iter().filter(|&&m| m != 0) {
            out.push_char(char::from_u32(m).unwrap_or(char::REPLACEMENT_CHARACTER));
        }
        return;
    }
    let to = match runs.get(runs.partition_point(|r| r.1 < x)) {
        Some(&(lo, _, delta, stride)) if lo <= x && (x - lo).is_multiple_of(stride) => char::from_u32(x.wrapping_add_signed(delta)).unwrap_or(char::REPLACEMENT_CHARACTER),
        _ => c,
    };
    out.push_char(to);
}

/// `c`'s lower case (`char::to_lowercase`), and its upper (`char::to_uppercase`).
fn lower_char(c: char, out: &mut Out<'_>) {
    case_of(&unicode::LOWER_RUNS, &unicode::LOWER_MULTI, c, out);
}
fn upper_char(c: char, out: &mut Out<'_>) {
    case_of(&unicode::UPPER_RUNS, &unicode::UPPER_MULTI, c, out);
}

/// Whether the first of `chars` that is not case-ignorable is cased (Unicode's Final_Sigma context, as Rust reads it).
fn sigma_then_cased(mut chars: impl Iterator<Item = char>) -> bool {
    chars.find(|&c| !in_ranges(&unicode::SIGMA_SKIP, c)).is_some_and(|c| in_ranges(&unicode::SIGMA_CASED, c))
}

/// `s.to_lowercase()`: each character's lower case, and a capital sigma a final `ς` where a cased letter comes before
/// it and none after it (case-ignorable characters between skipped), else `σ`.
fn lower_str(s: &str, out: &mut Out<'_>) {
    for (i, c) in s.char_indices() {
        if c == 'Σ' {
            let last = sigma_then_cased(s[..i].chars().rev()) && !sigma_then_cased(s[i + 'Σ'.len_utf8()..].chars());
            out.push_char(if last { 'ς' } else { 'σ' });
        } else {
            lower_char(c, out);
        }
    }
}

/// `@convert(s, to, seps)` (the main engine's `convert`): see `F::Convert`. A word's lower case is the word's
/// (`lower_str`), a capitalized one's rest each character's.
fn convert(s: &str, to: &str, seps: &str, out: &mut Out<'_>) {
    let all = seps.trim().is_empty();
    let on = |name: &str| all || seps.split(',').any(|x| x.trim() == name);
    let sep = |c: char| match c {
        '-' => on("dash"),
        '_' => on("underscore"),
        '.' => on("dot"),
        ' ' => on("space"),
        '/' => on("slash"),
        _ => false,
    };
    let cap = |w: &str, out: &mut Out<'_>| {
        let mut c = w.chars();
        if let Some(f) = c.next() {
            upper_char(f, out);
            c.for_each(|c| lower_char(c, out));
        }
    };
    match to {
        "lowerCase" => lower_str(s, out),
        "upperCase" => s.chars().for_each(|c| upper_char(c, out)),
        "capitalize" => {
            let mut c = s.chars();
            if let Some(f) = c.next() {
                upper_char(f, out);
                out.push_str(c.as_str());
            }
        }
        "camelCase" | "pascalCase" | "snakeCase" | "kebabCase" => {
            // The words: split at each separator, and before a capital after a lower-case letter or a digit
            // (`caseChange`); the empty ones dropped.
            let case_change = on("caseChange");
            let (mut start, mut prev_lower, mut first) = (0, false, true);
            let mut word = |w: &str, out: &mut Out<'_>| {
                if w.is_empty() {
                    return;
                }
                match to {
                    "camelCase" if first => lower_str(w, out),
                    "camelCase" | "pascalCase" => cap(w, out),
                    _ => {
                        if !first {
                            out.push_str(if to == "snakeCase" { "_" } else { "-" });
                        }
                        lower_str(w, out);
                    }
                }
                first = false;
            };
            for (i, c) in s.char_indices() {
                if sep(c) {
                    word(&s[start..i], out);
                    start = i + c.len_utf8();
                    prev_lower = false;
                    continue;
                }
                if case_change && in_ranges(&unicode::UPPERCASE, c) && prev_lower {
                    word(&s[start..i], out);
                    start = i;
                }
                prev_lower = in_ranges(&unicode::LOWERCASE, c) || c.is_ascii_digit();
            }
            word(&s[start..], out);
        }
        _ => out.push_str(s),
    }
}

// ---- NFKC ----------------------------------------------------------------------------------------------------------

/// Hangul's syllables, made of their jamo by arithmetic (Unicode §3.12): the first syllable, leading, vowel and trailing
/// jamo (the trailing one before the first), and their counts.
const HANGUL: (u32, u32, u32, u32) = (0xAC00, 0x1100, 0x1161, 0x11A7);
const HANGUL_L: u32 = 19;
const HANGUL_V: u32 = 21;
const HANGUL_T: u32 = 28;

/// The length of `c`'s full compatibility decomposition (1: itself), and where its characters lie in `nfkc::CHARS`
/// (none: a Hangul syllable's, or itself).
fn nk_entry(c: char) -> (usize, Option<usize>) {
    let s = (c as u32).wrapping_sub(HANGUL.0);
    if s < HANGUL_L * HANGUL_V * HANGUL_T {
        return (if s.is_multiple_of(HANGUL_T) { 2 } else { 3 }, None);
    }
    match nfkc::DECOMP.binary_search_by_key(&(c as u32), |e| e.0) {
        Ok(i) => (nfkc::DECOMP[i].2 as usize, Some(nfkc::DECOMP[i].1 as usize)),
        Err(_) => (1, None),
    }
}

/// The `j`th character of `c`'s full compatibility decomposition.
fn nk_part(c: char, j: usize) -> char {
    let s = (c as u32).wrapping_sub(HANGUL.0);
    let y = match nk_entry(c) {
        (_, Some(at)) => nfkc::CHARS[at + j],
        _ if s < HANGUL_L * HANGUL_V * HANGUL_T => match j {
            0 => HANGUL.1 + s / (HANGUL_V * HANGUL_T),
            1 => HANGUL.2 + s % (HANGUL_V * HANGUL_T) / HANGUL_T,
            _ => HANGUL.3 + s % HANGUL_T,
        },
        _ => c as u32,
    };
    char::from_u32(y).unwrap_or(c)
}

/// A place in `s`'s decomposition (`(k, j)`: the `j`th character of the one at byte `k`'s): its character.
fn nk_at(s: &str, (k, j): (usize, usize)) -> char {
    s[k..].chars().next().map_or('\0', |c| nk_part(c, j))
}

/// The place after `(k, j)` in `s`'s decomposition.
fn nk_step(s: &str, (k, j): (usize, usize)) -> (usize, usize) {
    let c = s[k..].chars().next().unwrap_or('\0');
    if j + 1 < nk_entry(c).0 { (k, j + 1) } else { (k + c.len_utf8(), 0) }
}

/// `c`'s canonical combining class (0: a starter).
fn nk_class(c: char) -> u32 {
    let x = c as u32;
    let i = nfkc::CLASS.partition_point(|r| r.1 < x);
    nfkc::CLASS.get(i).filter(|r| r.0 <= x).map_or(0, |r| r.2)
}

/// The primary composite of `a` and `b`, if they have one.
fn nk_compose(a: char, b: char) -> Option<char> {
    let (x, y) = (a as u32, b as u32);
    let (l, v, t) = (x.wrapping_sub(HANGUL.1), y.wrapping_sub(HANGUL.2), y.wrapping_sub(HANGUL.3));
    if l < HANGUL_L && v < HANGUL_V {
        return char::from_u32(HANGUL.0 + (l * HANGUL_V + v) * HANGUL_T);
    }
    let s = x.wrapping_sub(HANGUL.0);
    if s < HANGUL_L * HANGUL_V * HANGUL_T && s % HANGUL_T == 0 && t > 0 && t < HANGUL_T {
        return char::from_u32(x + t);
    }
    nfkc::COMPOSE.binary_search_by_key(&(x, y), |e| (e.0, e.1)).ok().and_then(|i| char::from_u32(nfkc::COMPOSE[i].2))
}

/// The non-starters of `s`'s decomposition from place `a` to `b`, in canonical order (by class, then place: each class
/// present a walk, lowest first), each composed with starter `st` where nothing between blocks it (a mark left between
/// of its class or more; those left are in order, so the last of them) and the two have a primary composite: the
/// starter they make, and whether any is left (each written to `out`, where given).
fn nk_marks(s: &str, a: (usize, usize), b: (usize, usize), mut st: Option<char>, mut out: Option<&mut Out<'_>>) -> (Option<char>, bool) {
    let (mut class, mut last, mut left) = (0u32, 0u32, false);
    loop {
        let (mut next, mut at) = (u32::MAX, a);
        while at != b {
            let q = nk_class(nk_at(s, at));
            if q > class && q < next {
                next = q;
            }
            at = nk_step(s, at);
        }
        if next == u32::MAX {
            return (st, left);
        }
        let mut at = a;
        while at != b {
            let c = nk_at(s, at);
            at = nk_step(s, at);
            if nk_class(c) != next {
                continue;
            }
            if let Some(k) = st.filter(|_| last < next).and_then(|x| nk_compose(x, c)) {
                st = Some(k);
                continue;
            }
            (last, left) = (next, true);
            if let Some(o) = out.as_deref_mut() {
                o.push_char(c);
            }
        }
        class = next;
    }
}

/// `s`'s NFKC (Unicode §3.11, UAX 15), read in place: its characters' decompositions, each run of non-starters in
/// canonical order (`nk_marks`), each character composed with the last starter where nothing between blocks it and
/// the two have a primary composite. The starter is held until what follows can no longer change it: a starter it
/// does not compose with, or marks left after it.
fn nfkc(s: &str, out: &mut Out<'_>) {
    let (mut at, end) = ((0, 0), (s.len(), 0));
    let mut st: Option<char> = None;
    while at != end {
        let c = nk_at(s, at);
        if nk_class(c) == 0 {
            match st.and_then(|x| nk_compose(x, c)) {
                Some(k) => st = Some(k),
                None => {
                    if let Some(x) = st {
                        out.push_char(x);
                    }
                    st = Some(c);
                }
            }
            at = nk_step(s, at);
            continue;
        }
        let mut b = at;
        while b != end && nk_class(nk_at(s, b)) != 0 {
            b = nk_step(s, b);
        }
        match nk_marks(s, at, b, st, None) {
            (made, false) => st = made,
            (made, true) => {
                if let Some(x) = made {
                    out.push_char(x);
                }
                nk_marks(s, at, b, st, Some(out));
                st = None;
            }
        }
        at = b;
    }
    if let Some(x) = st {
        out.push_char(x);
    }
}

// ---- Python's `repr` -------------------------------------------------------------------------------------------------

/// Whether CPython 3.13's `str.isprintable` holds of `p` (`printable::NOT_PRINTABLE`'s ranges hold the others).
fn py_printable(p: u32) -> bool {
    let i = printable::NOT_PRINTABLE.partition_point(|r| r.1 < p);
    printable::NOT_PRINTABLE.get(i).is_none_or(|r| r.0 > p)
}

/// `repr(s)` of a `str` (`F::PyRepr`; `rerail-cpython`'s `str_repr`).
fn py_repr(s: &str, out: &mut Out<'_>) {
    let (single, double) = s.chars().fold((false, false), |(a, b), c| (a || c == '\'', b || c == '"'));
    let quote = if single && !double { '"' } else { '\'' };
    out.push_char(quote);
    for c in s.chars() {
        let p = c as u32;
        match p {
            _ if c == quote || c == '\\' => {
                out.push_char('\\');
                out.push_char(c);
            }
            0x09 => out.push_str("\\t"),
            0x0a => out.push_str("\\n"),
            0x0d => out.push_str("\\r"),
            0..0x20 | 0x7f => {
                let _ = write!(out, "\\x{p:02x}");
            }
            0x20..0x7f => out.push_char(c),
            _ if py_printable(p) => out.push_char(c),
            0x80..=0xff => {
                let _ = write!(out, "\\x{p:02x}");
            }
            0x100..=0xffff => {
                let _ = write!(out, "\\u{p:04x}");
            }
            _ => {
                let _ = write!(out, "\\U{p:08x}");
            }
        }
    }
    out.push_char(quote);
}

// ---- ECMAScript's `toPrecision` ---------------------------------------------------------------------------------------

/// A natural number of up to 2,048 bits on the stack: `d[..n]`, the lowest word first, the highest not 0. A float's
/// value scaled by a power of ten (`to_precision`) takes 1,210 bits at the most.
#[derive(Clone, Copy)]
struct Nat {
    d: [u32; 64],
    n: usize,
}

impl Nat {
    fn of(v: u64) -> Nat {
        let mut a = Nat { d: [0; 64], n: 2 };
        (a.d[0], a.d[1]) = (v as u32, (v >> 32) as u32);
        a.trim();
        a
    }
    fn trim(&mut self) {
        while self.n > 0 && self.d[self.n - 1] == 0 {
            self.n -= 1;
        }
    }
    /// `self × m`.
    fn mul(&mut self, m: u32) {
        let mut carry = 0u64;
        for w in &mut self.d[..self.n] {
            carry += u64::from(*w) * u64::from(m);
            *w = carry as u32;
            carry >>= 32;
        }
        if carry != 0 {
            self.d[self.n] = carry as u32;
            self.n += 1;
        }
    }
    /// `self × 10^k`: by 10^9 at a time.
    fn mul_pow10(&mut self, k: u32) {
        for _ in 0..k / 9 {
            self.mul(1_000_000_000);
        }
        self.mul(10u32.pow(k % 9));
    }
    /// `self × 2^bits`.
    fn shl(&mut self, bits: u32) {
        let (w, b) = ((bits / 32) as usize, bits % 32);
        if self.n == 0 {
            return;
        }
        let n = self.n;
        self.d[n + w] = 0;
        for i in (0..n).rev() {
            let x = self.d[i];
            if b != 0 {
                self.d[i + w + 1] |= x >> (32 - b);
            }
            self.d[i + w] = x << b;
        }
        self.d[..w].fill(0);
        self.n = n + w + 1;
        self.trim();
    }
    /// `self - o` (`o` not more).
    fn sub(&mut self, o: &Nat) {
        let mut borrow = 0i64;
        for i in 0..self.n {
            let v = i64::from(self.d[i]) - i64::from(if i < o.n { o.d[i] } else { 0 }) - borrow;
            borrow = i64::from(v < 0);
            self.d[i] = (v + (borrow << 32)) as u32;
        }
        self.trim();
    }
    fn less(&self, o: &Nat) -> bool {
        if self.n != o.n {
            return self.n < o.n;
        }
        (0..self.n).rev().find(|&i| self.d[i] != o.d[i]).is_some_and(|i| self.d[i] < o.d[i])
    }
}

/// `Number.prototype.toPrecision(p)` of the finite `x`, exactly (ECMA-262 §21.1.3.5; `lang_ecma`'s `to_precision`):
/// the `p` digits `n` and exponent `e` for which `n × 10^(e - p + 1)` is nearest `x`, the larger on a tie, in fixed
/// notation where `-6 <= e < p`, else exponential. `x = m × 2^q` as `num / den`, scaled by `10^-e` into [1, 10) (`e`
/// estimated from its bits, at most one low), then each digit by subtraction; the rest at least half rounds up.
fn to_precision(x: f64, p: usize, out: &mut Out<'_>) {
    let mut digits = [b'0'; 100];
    let mut e = 0i64;
    if x != 0.0 {
        let bits = x.abs().to_bits();
        let (ex, fr) = ((bits >> 52) as i64, bits & ((1 << 52) - 1));
        let (m, q) = if ex == 0 { (fr, -1074) } else { (fr | 1 << 52, ex - 1075) };
        let (mut num, mut den) = (Nat::of(m), Nat::of(1));
        if q >= 0 {
            num.shl(q as u32);
        } else {
            den.shl((-q) as u32);
        }
        // `x` in [2^(b - 1), 2^b): `⌊(b - 1) × log₁₀ 2⌋` (2^32 × log₁₀ 2 = 1292913986.…, rounded down) is `e` or one less.
        let b = 64 - i64::from(m.leading_zeros()) + q;
        e = ((b - 1) * 1_292_913_986) >> 32;
        if e >= 0 {
            den.mul_pow10(e as u32);
        } else {
            num.mul_pow10((-e) as u32);
        }
        let mut ten = den;
        ten.mul(10);
        if !num.less(&ten) {
            e += 1;
            den = ten;
        }
        for (i, d) in digits[..p].iter_mut().enumerate() {
            while !num.less(&den) {
                num.sub(&den);
                *d += 1;
            }
            if i + 1 < p {
                num.mul(10);
            }
        }
        num.shl(1);
        if !num.less(&den) {
            let mut i = p;
            while i > 0 && digits[i - 1] == b'9' {
                digits[i - 1] = b'0';
                i -= 1;
            }
            if i > 0 {
                digits[i - 1] += 1;
            } else {
                digits[0] = b'1';
                e += 1;
            }
        }
    }
    let ds = core::str::from_utf8(&digits[..p]).unwrap_or("");
    if x < 0.0 {
        out.push_str("-");
    }
    let pe = p as i64;
    if e < -6 || e >= pe {
        out.push_str(&ds[..1]);
        if p > 1 {
            out.push_str(".");
            out.push_str(&ds[1..]);
        }
        let _ = write!(out, "e{}{}", if e >= 0 { '+' } else { '-' }, e.abs());
    } else if e == pe - 1 {
        out.push_str(ds);
    } else if e >= 0 {
        out.push_str(&ds[..e as usize + 1]);
        out.push_str(".");
        out.push_str(&ds[e as usize + 1..]);
    } else {
        out.push_str("0.");
        for _ in 0..-(e + 1) {
            out.push_str("0");
        }
        out.push_str(ds);
    }
}

// ---- Ed25519 (`ed25519_ok`) ------------------------------------------------------------------------------------------

/// SHA-512's round constants (FIPS 180-4 §4.2.3).
pub const SHA512_K: [u64; 80] = [
    0x428a2f98d728ae22, 0x7137449123ef65cd, 0xb5c0fbcfec4d3b2f, 0xe9b5dba58189dbbc,
    0x3956c25bf348b538, 0x59f111f1b605d019, 0x923f82a4af194f9b, 0xab1c5ed5da6d8118,
    0xd807aa98a3030242, 0x12835b0145706fbe, 0x243185be4ee4b28c, 0x550c7dc3d5ffb4e2,
    0x72be5d74f27b896f, 0x80deb1fe3b1696b1, 0x9bdc06a725c71235, 0xc19bf174cf692694,
    0xe49b69c19ef14ad2, 0xefbe4786384f25e3, 0x0fc19dc68b8cd5b5, 0x240ca1cc77ac9c65,
    0x2de92c6f592b0275, 0x4a7484aa6ea6e483, 0x5cb0a9dcbd41fbd4, 0x76f988da831153b5,
    0x983e5152ee66dfab, 0xa831c66d2db43210, 0xb00327c898fb213f, 0xbf597fc7beef0ee4,
    0xc6e00bf33da88fc2, 0xd5a79147930aa725, 0x06ca6351e003826f, 0x142929670a0e6e70,
    0x27b70a8546d22ffc, 0x2e1b21385c26c926, 0x4d2c6dfc5ac42aed, 0x53380d139d95b3df,
    0x650a73548baf63de, 0x766a0abb3c77b2a8, 0x81c2c92e47edaee6, 0x92722c851482353b,
    0xa2bfe8a14cf10364, 0xa81a664bbc423001, 0xc24b8b70d0f89791, 0xc76c51a30654be30,
    0xd192e819d6ef5218, 0xd69906245565a910, 0xf40e35855771202a, 0x106aa07032bbd1b8,
    0x19a4c116b8d2d0c8, 0x1e376c085141ab53, 0x2748774cdf8eeb99, 0x34b0bcb5e19b48a8,
    0x391c0cb3c5c95a63, 0x4ed8aa4ae3418acb, 0x5b9cca4f7763e373, 0x682e6ff3d6b2b8a3,
    0x748f82ee5defb2fc, 0x78a5636f43172f60, 0x84c87814a1f0ab72, 0x8cc702081a6439ec,
    0x90befffa23631e28, 0xa4506cebde82bde9, 0xbef9a3f7b2c67915, 0xc67178f2e372532b,
    0xca273eceea26619c, 0xd186b8c721c0c207, 0xeada7dd6cde0eb1e, 0xf57d4f7fee6ed178,
    0x06f067aa72176fba, 0x0a637dc5a2c898a6, 0x113f9804bef90dae, 0x1b710b35131c471b,
    0x28db77f523047d84, 0x32caab7b40c72493, 0x3c9ebe0a15c9bebc, 0x431d67c49c100d4c,
    0x4cc5d4becb3e42b6, 0x597f299cfc657e2a, 0x5fcb6fab3ad6faec, 0x6c44198c4a475817,
];
/// SHA-512's first hash value (FIPS 180-4 §5.3.5).
pub const SHA512_H: [u64; 8] = [0x6a09e667f3bcc908, 0xbb67ae8584caa73b, 0x3c6ef372fe94f82b, 0xa54ff53a5f1d36f1, 0x510e527fade682d1, 0x9b05688c2b3e6c1f, 0x1f83d9abfb41bd6b, 0x5be0cd19137e2179];

/// SHA-512 of the three parts one after another (`R ‖ A ‖ M`), each byte of the padded message read where it lies.
fn sha512(parts: [&[u8]; 3]) -> [u8; 64] {
    let len: usize = parts.iter().map(|p| p.len()).sum();
    let blocks = (len + 17).div_ceil(128);
    let byte = |at: usize| -> u8 {
        if at < len {
            let mut k = at;
            for p in parts {
                if k < p.len() {
                    return p[k];
                }
                k -= p.len();
            }
            0
        } else if at == len {
            0x80
        } else if at >= blocks * 128 - 8 {
            ((len as u64 * 8) >> (8 * (blocks * 128 - 1 - at))) as u8
        } else {
            0
        }
    };
    let mut h = SHA512_H;
    for b in 0..blocks {
        let mut w = [0u64; 80];
        for i in 0..80 {
            w[i] = if i < 16 {
                (0..8).fold(0u64, |v, j| v << 8 | u64::from(byte(b * 128 + 8 * i + j)))
            } else {
                let s0 = w[i - 15].rotate_right(1) ^ w[i - 15].rotate_right(8) ^ (w[i - 15] >> 7);
                let s1 = w[i - 2].rotate_right(19) ^ w[i - 2].rotate_right(61) ^ (w[i - 2] >> 6);
                w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1)
            };
        }
        let mut v = h;
        for i in 0..80 {
            let s1 = v[4].rotate_right(14) ^ v[4].rotate_right(18) ^ v[4].rotate_right(41);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(SHA512_K[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(28) ^ v[0].rotate_right(34) ^ v[0].rotate_right(39);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            v = [t1.wrapping_add(s0.wrapping_add(maj)), v[0], v[1], v[2], v[3].wrapping_add(t1), v[4], v[5], v[6]];
        }
        for (x, y) in h.iter_mut().zip(v) {
            *x = x.wrapping_add(y);
        }
    }
    let mut d = [0u8; 64];
    for (i, x) in h.iter().enumerate() {
        d[8 * i..8 * i + 8].copy_from_slice(&x.to_be_bytes());
    }
    d
}

/// An element of the field mod p = 2^255 - 19: sixteen signed limbs of 16 bits, carried lazily (TweetNaCl's `gf`).
type Gf = [i64; 16];
/// A point of the curve in extended coordinates (X, Y, Z, T), x = X/Z, y = Y/Z, xy = T/Z.
type Pt = [Gf; 4];

const GF0: Gf = [0; 16];
const GF1: Gf = [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
/// The curve's d = -121665/121666, 2d, sqrt(-1), and the base point's x and y = 4/5 (`ed_constants` checks each).
pub const ED_D: Gf = [0x78a3, 0x1359, 0x4dca, 0x75eb, 0xd8ab, 0x4141, 0x0a4d, 0x0070, 0xe898, 0x7779, 0x4079, 0x8cc7, 0xfe73, 0x2b6f, 0x6cee, 0x5203];
pub const ED_D2: Gf = [0xf159, 0x26b2, 0x9b94, 0xebd6, 0xb156, 0x8283, 0x149a, 0x00e0, 0xd130, 0xeef3, 0x80f2, 0x198e, 0xfce7, 0x56df, 0xd9dc, 0x2406];
pub const ED_I: Gf = [0xa0b0, 0x4a0e, 0x1b27, 0xc4ee, 0xe478, 0xad2f, 0x1806, 0x2f43, 0xd7a7, 0x3dfb, 0x0099, 0x2b4d, 0xdf0b, 0x4fc1, 0x2480, 0x2b83];
pub const ED_BX: Gf = [0xd51a, 0x8f25, 0x2d60, 0xc956, 0xa7b2, 0x9525, 0xc760, 0x692c, 0xdc5c, 0xfdd6, 0xe231, 0xc0a4, 0x53fe, 0xcd6e, 0x36d3, 0x2169];
pub const ED_BY: Gf = [0x6658, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666];
/// The group's order ℓ = 2^252 + 27742317777372353535851937790883648493, its bytes lowest first.
pub const ED_L: [i64; 32] = [0xed, 0xd3, 0xf5, 0x5c, 0x1a, 0x63, 0x12, 0x58, 0xd6, 0x9c, 0xf7, 0xa2, 0xde, 0xf9, 0xde, 0x14, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x10];

/// Each limb back under 2^16, its carry into the next, the top's times 38 (2^256 = 38) into the lowest.
fn gf_carry(o: &mut Gf) {
    for i in 0..16 {
        o[i] += 1 << 16;
        let c = o[i] >> 16;
        if i < 15 {
            o[i + 1] += c - 1;
        } else {
            o[0] += 38 * (c - 1);
        }
        o[i] -= c << 16;
    }
}
fn gf_add(a: &Gf, b: &Gf) -> Gf {
    core::array::from_fn(|i| a[i] + b[i])
}
fn gf_sub(a: &Gf, b: &Gf) -> Gf {
    core::array::from_fn(|i| a[i] - b[i])
}
fn gf_mul(a: &Gf, b: &Gf) -> Gf {
    let mut t = [0i64; 31];
    for i in 0..16 {
        for j in 0..16 {
            t[i + j] += a[i] * b[j];
        }
    }
    for i in 0..15 {
        t[i] += 38 * t[i + 16];
    }
    let mut o: Gf = core::array::from_fn(|i| t[i]);
    gf_carry(&mut o);
    gf_carry(&mut o);
    o
}
/// `a^(p - 2)` = 1/a: 2^255 - 21's bits, every one set but those of 2 and 8.
fn gf_inv(a: &Gf) -> Gf {
    let mut c = *a;
    for k in (0..254).rev() {
        c = gf_mul(&c, &c);
        if k != 2 && k != 4 {
            c = gf_mul(&c, a);
        }
    }
    c
}
/// `a^((p - 5)/8)` = a^(2^252 - 3).
fn gf_pow2523(a: &Gf) -> Gf {
    let mut c = *a;
    for k in (0..251).rev() {
        c = gf_mul(&c, &c);
        if k != 1 {
            c = gf_mul(&c, a);
        }
    }
    c
}
/// The element's canonical 32 bytes (its value mod p, the lowest byte first).
fn gf_pack(n: &Gf) -> [u8; 32] {
    let mut t = *n;
    gf_carry(&mut t);
    gf_carry(&mut t);
    gf_carry(&mut t);
    for _ in 0..2 {
        let mut m = [0i64; 16];
        m[0] = t[0] - 0xffed;
        for i in 1..15 {
            m[i] = t[i] - 0xffff - ((m[i - 1] >> 16) & 1);
            m[i - 1] &= 0xffff;
        }
        m[15] = t[15] - 0x7fff - ((m[14] >> 16) & 1);
        m[14] &= 0xffff;
        if (m[15] >> 16) & 1 == 0 {
            t = m;
        }
    }
    core::array::from_fn(|i| (t[i / 2] >> (8 * (i % 2))) as u8)
}
/// The low 255 bits of 32 bytes, not reduced (as `curve25519_dalek`'s `FieldElement::from_bytes`).
fn gf_unpack(n: &[u8; 32]) -> Gf {
    let mut o: Gf = core::array::from_fn(|i| i64::from(n[2 * i]) | i64::from(n[2 * i + 1]) << 8);
    o[15] &= 0x7fff;
    o
}

/// `p + q`, by the complete formula of the twisted Edwards curve (it doubles too).
fn ed_add(p: &Pt, q: &Pt) -> Pt {
    let a = gf_mul(&gf_sub(&p[1], &p[0]), &gf_sub(&q[1], &q[0]));
    let b = gf_mul(&gf_add(&p[0], &p[1]), &gf_add(&q[0], &q[1]));
    let c = gf_mul(&gf_mul(&p[3], &q[3]), &ED_D2);
    let d0 = gf_mul(&p[2], &q[2]);
    let d = gf_add(&d0, &d0);
    let (e, f, g, h) = (gf_sub(&b, &a), gf_sub(&d, &c), gf_add(&d, &c), gf_add(&b, &a));
    [gf_mul(&e, &f), gf_mul(&h, &g), gf_mul(&g, &f), gf_mul(&e, &h)]
}
/// `[s]q`, `s`'s 256 bits from the highest.
fn ed_mul(q: &Pt, s: &[u8; 32]) -> Pt {
    let mut p: Pt = [GF0, GF1, GF1, GF0];
    for i in (0..256).rev() {
        p = ed_add(&p, &p);
        if (s[i / 8] >> (i % 8)) & 1 == 1 {
            p = ed_add(&p, q);
        }
    }
    p
}
/// The point's compressed bytes: y's, x's parity in the top bit.
fn ed_pack(p: &Pt) -> [u8; 32] {
    let zi = gf_inv(&p[2]);
    let mut r = gf_pack(&gf_mul(&p[1], &zi));
    r[31] ^= (gf_pack(&gf_mul(&p[0], &zi))[0] & 1) << 7;
    r
}
/// The negation of the point the bytes name (`curve25519_dalek`'s `decompress`, then `-`): y the low 255 bits, x the
/// root of (y² - 1)/(dy² + 1) of the top bit's parity; none when that is no square.
fn ed_unpack_neg(b: &[u8; 32]) -> Option<Pt> {
    let y = gf_unpack(b);
    let yy = gf_mul(&y, &y);
    let num = gf_sub(&yy, &GF1);
    let den = gf_add(&GF1, &gf_mul(&yy, &ED_D));
    let den2 = gf_mul(&den, &den);
    let den6 = gf_mul(&gf_mul(&den2, &den2), &den2);
    let t = gf_pow2523(&gf_mul(&gf_mul(&den6, &num), &den));
    let mut x = gf_mul(&gf_mul(&gf_mul(&gf_mul(&t, &num), &den), &den), &den);
    let chk = |x: &Gf| gf_pack(&gf_mul(&gf_mul(x, x), &den)) == gf_pack(&num);
    if !chk(&x) {
        x = gf_mul(&x, &ED_I);
    }
    if !chk(&x) {
        return None;
    }
    if gf_pack(&x)[0] & 1 == b[31] >> 7 {
        x = gf_sub(&GF0, &x);
    }
    Some([x, y, GF1, gf_mul(&x, &y)])
}
/// Whether `[8]p` is the identity.
fn ed_small(p: &Pt) -> bool {
    let mut q = *p;
    for _ in 0..3 {
        q = ed_add(&q, &q);
    }
    ed_pack(&q) == gf_pack(&GF1)
}
/// The 64 bytes' value mod ℓ (TweetNaCl's `modL`).
fn sc_reduce(h: &[u8; 64]) -> [u8; 32] {
    let mut x: [i64; 64] = core::array::from_fn(|i| i64::from(h[i]));
    for i in (32..64).rev() {
        let mut carry = 0;
        let mut j = i - 32;
        while j < i - 12 {
            x[j] += carry - 16 * x[i] * ED_L[j - (i - 32)];
            carry = (x[j] + 128) >> 8;
            x[j] -= carry << 8;
            j += 1;
        }
        x[j] += carry;
        x[i] = 0;
    }
    let mut carry = 0;
    for j in 0..32 {
        x[j] += carry - (x[31] >> 4) * ED_L[j];
        carry = x[j] >> 8;
        x[j] &= 255;
    }
    for j in 0..32 {
        x[j] -= carry * ED_L[j];
    }
    let mut r = [0u8; 32];
    for i in 0..32 {
        x[i + 1] += x[i] >> 8;
        r[i] = (x[i] & 255) as u8;
    }
    r
}
/// The 64 bytes a standard base64 text of 88 characters with its `==` names, its last 4 bits unset (`base64`'s
/// `STANDARD`, which pads canonically and allows no trailing bits); none for any other text.
fn base64_64(s: &[u8]) -> Option<[u8; 64]> {
    if s.len() != 88 || s[86] != b'=' || s[87] != b'=' {
        return None;
    }
    let mut out = [0u8; 64];
    let (mut acc, mut bits, mut n) = (0u32, 0u32, 0usize);
    for &c in &s[..86] {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        acc = acc << 6 | u32::from(v);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out[n] = (acc >> bits) as u8;
            n += 1;
            acc &= (1 << bits) - 1;
        }
    }
    (acc == 0).then_some(out)
}
/// `ed25519_dalek`'s `VerifyingKey::from_bytes(key).verify_strict(message, signature)`, the key 64 hex digits, the
/// signature `STANDARD` base64 of at most 128 characters: `s` below ℓ; `R` and `A` points of the curve, neither of
/// small order; `R`'s own bytes those of `[s]B - [k]A`, `k` = SHA-512(R ‖ A ‖ M) mod ℓ.
fn ed25519_ok(key: &[u8], message: &[u8], signature: &[u8]) -> bool {
    if key.len() != 64 || signature.len() > 128 {
        return false;
    }
    let mut a = [0u8; 32];
    for (i, x) in a.iter_mut().enumerate() {
        let hex = |c: u8| match c {
            b'0'..=b'9' => Some(c - b'0'),
            b'a'..=b'f' => Some(c - b'a' + 10),
            b'A'..=b'F' => Some(c - b'A' + 10),
            _ => None,
        };
        let (Some(high), Some(low)) = (hex(key[2 * i]), hex(key[2 * i + 1])) else {
            return false;
        };
        *x = high * 16 + low;
    }
    let Some(sig) = base64_64(signature) else {
        return false;
    };
    let r: [u8; 32] = core::array::from_fn(|i| sig[i]);
    let s: [u8; 32] = core::array::from_fn(|i| sig[32 + i]);
    // `s` below ℓ, compared from the highest byte.
    if (0..32).rev().find(|&i| i64::from(s[i]) != ED_L[i]).is_none_or(|i| i64::from(s[i]) > ED_L[i]) {
        return false;
    }
    let (Some(neg_a), Some(neg_r)) = (ed_unpack_neg(&a), ed_unpack_neg(&r)) else {
        return false;
    };
    if ed_small(&neg_r) || ed_small(&neg_a) {
        return false;
    }
    let k = sc_reduce(&sha512([&r, &a, message]));
    let base: Pt = [ED_BX, ED_BY, GF1, gf_mul(&ED_BX, &ED_BY)];
    ed_pack(&ed_add(&ed_mul(&neg_a, &k), &ed_mul(&base, &s))) == r
}

#[cfg(test)]
mod tests;
