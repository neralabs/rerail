//! A lean Python parser for the tape alone: tree-sitter-python's tape, as the engine encodes its
//! tree (named-only, decision 0140's writer), written as the parse goes. It stands in for
//! tree-sitter-python where a file parses; a file it cannot read is left to tree-sitter
//! (`Refusal`), which recovers from errors.
//!
//! - **The lexer** (`lex`) is tree-sitter-python's lexer and external scanner in one pass: the
//!   tokens, the layout tokens (NEWLINE, INDENT, DEDENT) where the scanner gives them, the string
//!   pieces, and the extras (comments, line continuations) in a list of their own. Runs of bytes
//!   (a name, blanks, a comment, a string's text) are found 64 bytes a step (`block`).
//! - **The parser** (`parse`) is recursive descent over the tokens. Each node is written in
//!   preorder as it opens, with its code (kind, field, supertypes); a node found after its first
//!   child (an operator after its left operand) is put before it (`Writer::insert`). Only the
//!   tokens tree-sitter's tape stores are written (the ones its grammar does not imply).
//! - **Extras** are placed as tree-sitter places them: in the lowest node holding the tokens on
//!   either side, the layout tokens counted. A comment is written when the parse next opens a
//!   node or reads a token, at the node then open.
//!
//! A node's key is the parser's own (`key`): a kind from `KINDS`, a field from `FIELDS`, a set of
//! supertypes from `CLASSES`, and the extra flag. The engine maps each to its grammar's ids by name.

mod block;
mod lex;
mod parse;

pub use lex::Refusal;

/// Node kinds, as the tape names them: tree-sitter-python's, named and anonymous.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum K {
    Module,
    Comment,
    LineContinuation,
    Identifier,
    Integer,
    Float,
    True,
    False,
    None,
    Ellipsis,
    String,
    StringStart,
    StringContent,
    StringEnd,
    EscapeSequence,
    EscapeInterpolation,
    Interpolation,
    FormatSpecifier,
    FormatExpression,
    TypeConversion,
    ConcatenatedString,
    ExpressionStatement,
    Assignment,
    AugmentedAssignment,
    PatternList,
    ExpressionList,
    ImportStatement,
    ImportFromStatement,
    FutureImportStatement,
    AliasedImport,
    DottedName,
    RelativeImport,
    ImportPrefix,
    WildcardImport,
    PrintStatement,
    Chevron,
    AssertStatement,
    ReturnStatement,
    DeleteStatement,
    RaiseStatement,
    PassStatement,
    BreakStatement,
    ContinueStatement,
    GlobalStatement,
    NonlocalStatement,
    ExecStatement,
    TypeAliasStatement,
    IfStatement,
    ElifClause,
    ElseClause,
    ForStatement,
    WhileStatement,
    TryStatement,
    ExceptClause,
    FinallyClause,
    WithStatement,
    WithClause,
    WithItem,
    FunctionDefinition,
    Parameters,
    LambdaParameters,
    ClassDefinition,
    DecoratedDefinition,
    Decorator,
    Block,
    MatchStatement,
    CaseClause,
    CasePattern,
    ArgumentList,
    KeywordArgument,
    ListSplat,
    DictionarySplat,
    ParenthesizedListSplat,
    TypedParameter,
    DefaultParameter,
    TypedDefaultParameter,
    ListSplatPattern,
    DictionarySplatPattern,
    KeywordSeparator,
    PositionalSeparator,
    TuplePattern,
    ListPattern,
    Type,
    SplatType,
    GenericType,
    UnionType,
    ConstrainedType,
    MemberType,
    TypeParameter,
    TypeDefault,
    NotOperator,
    BooleanOperator,
    BinaryOperator,
    UnaryOperator,
    ComparisonOperator,
    Lambda,
    ConditionalExpression,
    NamedExpression,
    AsPattern,
    AsPatternTarget,
    Await,
    Yield,
    Attribute,
    Subscript,
    Slice,
    Call,
    List,
    Set,
    Tuple,
    Dictionary,
    Pair,
    ListComprehension,
    DictionaryComprehension,
    SetComprehension,
    GeneratorExpression,
    ForInClause,
    IfClause,
    ParenthesizedExpression,
    UnionPattern,
    DictPattern,
    KeywordPattern,
    SplatPattern,
    ClassPattern,
    ComplexPattern,
    // Anonymous: the tokens a tape stores, and the two-word operators.
    NotIn,
    IsNot,
    TComma,
    TRParen,
    TRBracket,
    TRBrace,
    TLParen,
    TDot,
    TSemi,
    TColon,
    TEq,
    TStar,
    TPow,
    TSlash,
    TMinus,
    TPlus,
    TTilde,
    TPercent,
    TAmp,
    TPipe,
    TCaret,
    TLShift,
    TRShift,
    TDSlash,
    TAt,
    TLt,
    TGt,
    TLe,
    TGe,
    TEqEq,
    TNe,
    TLtGt,
    TIn,
    TIs,
    TNot,
    TAnd,
    TOr,
    TPlusEq,
    TMinusEq,
    TStarEq,
    TSlashEq,
    TAtEq,
    TDSlashEq,
    TPercentEq,
    TPowEq,
    TRShiftEq,
    TLShiftEq,
    TAmpEq,
    TCaretEq,
    TPipeEq,
    TDef,
    TFor,
    TAsync,
    TWith,
    TExcept,
    TImport,
    TFrom,
    TFuture,
    TYield,
    TBackslash,
    TUnderscore,
}

/// Each kind's name in tree-sitter-python and whether it is named, in `K`'s order.
pub const KINDS: &[(&str, bool)] = &[
    ("module", true),
    ("comment", true),
    ("line_continuation", true),
    ("identifier", true),
    ("integer", true),
    ("float", true),
    ("true", true),
    ("false", true),
    ("none", true),
    ("ellipsis", true),
    ("string", true),
    ("string_start", true),
    ("string_content", true),
    ("string_end", true),
    ("escape_sequence", true),
    ("escape_interpolation", true),
    ("interpolation", true),
    ("format_specifier", true),
    ("format_expression", true),
    ("type_conversion", true),
    ("concatenated_string", true),
    ("expression_statement", true),
    ("assignment", true),
    ("augmented_assignment", true),
    ("pattern_list", true),
    ("expression_list", true),
    ("import_statement", true),
    ("import_from_statement", true),
    ("future_import_statement", true),
    ("aliased_import", true),
    ("dotted_name", true),
    ("relative_import", true),
    ("import_prefix", true),
    ("wildcard_import", true),
    ("print_statement", true),
    ("chevron", true),
    ("assert_statement", true),
    ("return_statement", true),
    ("delete_statement", true),
    ("raise_statement", true),
    ("pass_statement", true),
    ("break_statement", true),
    ("continue_statement", true),
    ("global_statement", true),
    ("nonlocal_statement", true),
    ("exec_statement", true),
    ("type_alias_statement", true),
    ("if_statement", true),
    ("elif_clause", true),
    ("else_clause", true),
    ("for_statement", true),
    ("while_statement", true),
    ("try_statement", true),
    ("except_clause", true),
    ("finally_clause", true),
    ("with_statement", true),
    ("with_clause", true),
    ("with_item", true),
    ("function_definition", true),
    ("parameters", true),
    ("lambda_parameters", true),
    ("class_definition", true),
    ("decorated_definition", true),
    ("decorator", true),
    ("block", true),
    ("match_statement", true),
    ("case_clause", true),
    ("case_pattern", true),
    ("argument_list", true),
    ("keyword_argument", true),
    ("list_splat", true),
    ("dictionary_splat", true),
    ("parenthesized_list_splat", true),
    ("typed_parameter", true),
    ("default_parameter", true),
    ("typed_default_parameter", true),
    ("list_splat_pattern", true),
    ("dictionary_splat_pattern", true),
    ("keyword_separator", true),
    ("positional_separator", true),
    ("tuple_pattern", true),
    ("list_pattern", true),
    ("type", true),
    ("splat_type", true),
    ("generic_type", true),
    ("union_type", true),
    ("constrained_type", true),
    ("member_type", true),
    ("type_parameter", true),
    ("type_default", true),
    ("not_operator", true),
    ("boolean_operator", true),
    ("binary_operator", true),
    ("unary_operator", true),
    ("comparison_operator", true),
    ("lambda", true),
    ("conditional_expression", true),
    ("named_expression", true),
    ("as_pattern", true),
    ("as_pattern_target", true),
    ("await", true),
    ("yield", true),
    ("attribute", true),
    ("subscript", true),
    ("slice", true),
    ("call", true),
    ("list", true),
    ("set", true),
    ("tuple", true),
    ("dictionary", true),
    ("pair", true),
    ("list_comprehension", true),
    ("dictionary_comprehension", true),
    ("set_comprehension", true),
    ("generator_expression", true),
    ("for_in_clause", true),
    ("if_clause", true),
    ("parenthesized_expression", true),
    ("union_pattern", true),
    ("dict_pattern", true),
    ("keyword_pattern", true),
    ("splat_pattern", true),
    ("class_pattern", true),
    ("complex_pattern", true),
    ("not in", false),
    ("is not", false),
    (",", false),
    (")", false),
    ("]", false),
    ("}", false),
    ("(", false),
    (".", false),
    (";", false),
    (":", false),
    ("=", false),
    ("*", false),
    ("**", false),
    ("/", false),
    ("-", false),
    ("+", false),
    ("~", false),
    ("%", false),
    ("&", false),
    ("|", false),
    ("^", false),
    ("<<", false),
    (">>", false),
    ("//", false),
    ("@", false),
    ("<", false),
    (">", false),
    ("<=", false),
    (">=", false),
    ("==", false),
    ("!=", false),
    ("<>", false),
    ("in", false),
    ("is", false),
    ("not", false),
    ("and", false),
    ("or", false),
    ("+=", false),
    ("-=", false),
    ("*=", false),
    ("/=", false),
    ("@=", false),
    ("//=", false),
    ("%=", false),
    ("**=", false),
    (">>=", false),
    ("<<=", false),
    ("&=", false),
    ("^=", false),
    ("|=", false),
    ("def", false),
    ("for", false),
    ("async", false),
    ("with", false),
    ("except", false),
    ("import", false),
    ("from", false),
    ("__future__", false),
    ("yield", false),
    ("\\", false),
    ("_", false),
];

/// Fields, as the tape names them; 0 is no field.
pub const FIELDS: &[&str] = &[
    "",
    "alias",
    "alternative",
    "argument",
    "arguments",
    "attribute",
    "body",
    "cause",
    "code",
    "condition",
    "consequence",
    "definition",
    "expression",
    "format_specifier",
    "function",
    "guard",
    "key",
    "left",
    "module_name",
    "name",
    "object",
    "operator",
    "operators",
    "parameters",
    "return_type",
    "right",
    "subject",
    "subscript",
    "superclasses",
    "type",
    "type_conversion",
    "type_parameters",
    "value",
];

/// Field ids, in `FIELDS`' order.
#[allow(non_upper_case_globals)]
pub mod f {
    pub const NONE: u8 = 0;
    pub const ALIAS: u8 = 1;
    pub const ALTERNATIVE: u8 = 2;
    pub const ARGUMENT: u8 = 3;
    pub const ARGUMENTS: u8 = 4;
    pub const ATTRIBUTE: u8 = 5;
    pub const BODY: u8 = 6;
    pub const CAUSE: u8 = 7;
    pub const CODE: u8 = 8;
    pub const CONDITION: u8 = 9;
    pub const CONSEQUENCE: u8 = 10;
    pub const DEFINITION: u8 = 11;
    pub const EXPRESSION: u8 = 12;
    pub const FORMAT_SPECIFIER: u8 = 13;
    pub const FUNCTION: u8 = 14;
    pub const GUARD: u8 = 15;
    pub const KEY: u8 = 16;
    pub const LEFT: u8 = 17;
    pub const MODULE_NAME: u8 = 18;
    pub const NAME: u8 = 19;
    pub const OBJECT: u8 = 20;
    pub const OPERATOR: u8 = 21;
    pub const OPERATORS: u8 = 22;
    pub const PARAMETERS: u8 = 23;
    pub const RETURN_TYPE: u8 = 24;
    pub const RIGHT: u8 = 25;
    pub const SUBJECT: u8 = 26;
    pub const SUBSCRIPT: u8 = 27;
    pub const SUPERCLASSES: u8 = 28;
    pub const TYPE: u8 = 29;
    pub const TYPE_CONVERSION: u8 = 30;
    pub const TYPE_PARAMETERS: u8 = 31;
    pub const VALUE: u8 = 32;
}

/// The supertype sets a node may be in, by where it stands: the hidden supertype rules between it
/// and its parent, as tree-sitter's cursor reports them.
pub const CLASSES: &[&[&str]] = &[&[], &["expression", "primary_expression"], &["expression"], &["primary_expression"], &["pattern"], &["parameter"]];

/// A node's key in the writer: its kind, field, supertype set (`CLASSES`) and the extra flag.
#[inline(always)]
pub const fn key(kind: K, field: u8, class: u8, extra: bool) -> u32 {
    kind as u32 | (field as u32) << 8 | (class as u32) << 14 | (extra as u32) << 17
}

/// A key's kind, field, supertype set and extra flag (`key`'s inverse).
pub const fn unkey(key: u32) -> (u8, u8, u8, bool) {
    ((key & 0xff) as u8, ((key >> 8) & 0x3f) as u8, ((key >> 14) & 0x7) as u8, key >> 17 & 1 != 0)
}

/// A file's tape as the parser writes it: the columns at their widths (`rerail_tape_format::Columns`),
/// each code id's key.
/// A tape this crate writes (`tape`): format 16 in its language's table, numbered by names (`sink`; decision 0631).
pub type Tape = rerail_tape_format::f16::Finished;

/// The language's tape tag.
pub const TAPE_TAG: u8 = 1;

/// The line terminators of the language's ecosystem (decision 0612).
pub const TERMINATORS: rerail_tape_format::newlines::Terminators = rerail_tape_format::newlines::Terminators::Newlines;

/// Key `key`'s names, as the grammar names them: what its number in its language's table is found by (decision
/// 0631; `sink`, and the engine's `formats::lean_named`). `None` for a key the parser does not write.
pub fn names(key: u32) -> Option<rerail_tape_format::KeyNames> {
    let (kind, field, class, extra) = unkey(key);
    let (kind, named) = *KINDS.get(usize::from(kind))?;
    Some(rerail_tape_format::KeyNames {
        kind,
        named,
        field: FIELDS.get(usize::from(field)).copied()?,
        flags: if extra { rerail_tape_format::CODE_EXTRA } else { 0 },
        classes: if extra { &[] } else { CLASSES.get(usize::from(class)).copied()? },
    })
}

/// The crate's own sink (decision 0631): format 16, each key numbered in the language's table by its names (`names`),
/// as the engine numbers the parser's keys (its `formats::lean_named`): one numbering, so the tapes are the same.
pub fn sink() -> rerail_tape_format::Named {
    rerail_tape_format::Named::new(TAPE_TAG, TERMINATORS, names)
}

/// `sink`'s tape: its tree is the language's (a code its table lacks is the parser's bug).
pub(crate) fn written(t: Result<Tape, String>) -> Tape {
    t.unwrap_or_else(|e| panic!("the parser's tree is no format 16 tape of its language's table: {e}"))
}

/// The tape of `src`, a Python file: tree-sitter-python's, as the engine encodes it. `Err` where the
/// parser leaves the file to tree-sitter (a syntax error, a construct it does not read).
pub fn tape(src: &[u8]) -> Result<Tape, Refusal> {
    tape_into(src, &mut sink()).map(written)
}

/// [`tape`], the parser's writer writing to `finish`'s target and finished by it: format 16 or 16z, written by its ops
/// as the parse goes (`Writer::finish_16`, decision 0434).
pub fn tape_into<T>(src: &[u8], finish: &mut dyn rerail_tape_format::Sink<T>) -> Result<T, Refusal> {
    module_into(src, finish, lex::lex_joined)
}

type LexFn = fn(&[u8], &[u32], rerail_tape_format::guard::Guard<'_>) -> Result<lex::Lexed, Refusal>;

/// A module's tape, its text lexed by `lex` (a file's, or a pattern's with metavariables as names).
fn module_into<T>(src: &[u8], finish: &mut dyn rerail_tape_format::Sink<T>, lex: LexFn) -> Result<T, Refusal> {
    if src.len() >= u32::MAX as usize / 2 {
        return Err(Refusal::TooLarge);
    }
    // Each line end a statement did not take, joined (as tree-sitter's scanner gives no NEWLINE
    // there), and the text read again.
    let mut joins: Vec<u32> = Vec::new();
    loop {
        let lexed = {
            let budget = || finish.exhausted();
            lex(src, &joins, lex::token_guard(src.len(), &budget))?
        };
        match parse::parse(src, &lexed, &joins, finish) {
            Ok(t) => return Ok(t),
            Err(Ok(parse::Relex::Join(at))) => joins.insert(joins.partition_point(|&j| j < at), at),
            Err(Err(r)) => return Err(r),
        }
    }
}

/// The node kinds a parse may start at (decision 0466), by name: a file's `module`, a `type`, and a rule's pattern
/// (decision 0495 §3): `pattern_module`, a `module` whose metavariables (`$X`, `$$$X`, `$_`) are names.
pub const STARTS: &[&str] = &["module", "type", "pattern_module"];

/// The tape of `src` parsed from the node kind `start` (one of [`STARTS`]): its root a node of that kind, with no
/// node above it. A `type` is read as if in parentheses: its line ends are blanks.
pub fn tape_from(src: &[u8], start: &str) -> Result<Tape, Refusal> {
    tape_from_into(src, start, &mut sink()).map(written)
}

/// [`tape_from`], written to `finish`'s target.
pub fn tape_from_into<T>(src: &[u8], start: &str, finish: &mut dyn rerail_tape_format::Sink<T>) -> Result<T, Refusal> {
    let mut kept = rerail_tape_format::Kept::new(finish);
    tape_from_into_kept(src, start, &mut kept).map(|()| kept.take())
}

/// `tape_from_into` writing through `Sink<()>` (`rerail_tape_format::Kept`): the parse is one instance, compiled in this
/// crate (optimized in dev builds), whatever the caller's output.
#[inline(never)]
fn tape_from_into_kept(src: &[u8], start: &str, finish: &mut dyn rerail_tape_format::Sink<()>) -> Result<(), Refusal> {
    match start {
        "module" => tape_into(src, finish),
        "pattern_module" => module_into(src, finish, lex::lex_pattern),
        "type" => {
            if src.len() >= u32::MAX as usize / 2 {
                return Err(Refusal::TooLarge);
            }
            let lexed = {
                let budget = || finish.exhausted();
                lex::lex_inside(src, &[], 1, lex::token_guard(src.len(), &budget))?
            };
            parse::parse_from(src, &lexed, &[], parse::Start::Type, finish).map_err(|e| match e {
                Ok(_) => Refusal::Parse(0),
                Err(r) => r,
            })
        }
        _ => Err(Refusal::Parse(0)),
    }
}

/// How many tokens and extras `src` lexes to (the lexer alone, for a measurement).
pub fn token_count(src: &[u8]) -> Result<usize, Refusal> {
    let lexed = lex::lex(src)?;
    Ok(lexed.toks.len() + lexed.extras.len())
}

/// The tokens `src` lexes to, as text (for the tests): each token's kind and span, and the extras.
pub fn tokens_text(src: &[u8]) -> Result<String, Refusal> {
    let lexed = lex::lex(src)?;
    Ok(lexed.text(src))
}

/// The layout `src` lexes to (for the tests, decision 0732): before each grammar token, its start and the INDENT
/// and DEDENT tokens between it and the grammar token before; then, at the file's end, the DEDENTs before EOF.
pub fn layout(src: &[u8]) -> Result<Vec<(u32, u32, u32)>, Refusal> {
    let lexed = lex::lex(src)?;
    let (mut out, mut opened, mut closed) = (Vec::new(), 0, 0);
    for t in &lexed.toks {
        match t.kind {
            lex::T::Indent => opened += 1,
            lex::T::Dedent => closed += 1,
            lex::T::Newline => {}
            _ => {
                out.push((t.start, opened, closed));
                (opened, closed) = (0, 0);
            }
        }
    }
    Ok(out)
}

/// A tape as text, as the engine's `python_tape_plain` writes tree-sitter's: a node a line,
/// indented by depth, its kind, field, flags, supertypes and span.
pub fn tape_text(tape: &Tape) -> String {
    tape.tape.text().unwrap_or_else(|e| panic!("a tape this crate wrote: {e}"))
}

#[cfg(test)]
mod oracle;

#[cfg(test)]
mod tests {
    use super::*;

    /// A fragment's tape, as text.
    fn fragment(text: &str) -> String {
        tape_text(&tape_from(text.as_bytes(), "type").unwrap_or_else(|e| panic!("{text:?}: {e:?}")))
    }

    /// The `type` node of `x: <text>` in a file and what it holds, as a fragment's tape reads: at depth 0, its field
    /// gone, its spans less the prefix's bytes.
    fn written(text: &str) -> String {
        let file = tape_text(&tape(format!("x: {text}\n").as_bytes()).unwrap());
        let lines: Vec<&str> = file.lines().collect();
        let at = lines.iter().position(|l| l.trim_start().starts_with("type type:")).expect("the annotation's type");
        let depth = lines[at].len() - lines[at].trim_start().len();
        let shift = |l: &str| -> String {
            let (head, span) = l.rsplit_once(" [").unwrap();
            let (a, b) = span.trim_end_matches(']').split_once("..").unwrap();
            let (a, b): (u32, u32) = (a.parse().unwrap(), b.parse().unwrap());
            format!("{} [{}..{}]", &head[depth..], a - 3, b - 3)
        };
        let mut out = vec![shift(lines[at]).replacen("type type:", "type", 1)];
        out.extend(lines[at + 1..].iter().take_while(|l| l.len() - l.trim_start().len() > depth).map(|l| shift(l)));
        out.join("\n") + "\n"
    }

    /// Decision 0466 R1: a `type` fragment's tape has one root, a `type` spanning the text less its blanks, and no
    /// node above it.
    #[test]
    fn a_type_fragment_is_rooted_at_its_type() {
        let t = fragment(" List[int] ");
        let first = t.lines().next().unwrap();
        assert_eq!(first, "type [1..10]", "{t}");
        assert!(t.lines().skip(1).all(|l| l.starts_with("  ")), "one root: {t}");
        assert!(!t.contains("module") && !t.contains("parenthesized_expression") && !t.contains("expression_statement"), "{t}");
    }

    /// R2: a `type` fragment's tree is the parser's tree of the same text written after `x:`.
    #[test]
    fn a_type_fragment_is_a_written_annotations_type() {
        for text in ["int", "List[int]", "Dict[str, List[int]]", "a.b.C", "Optional['A']", "Callable[[int], str]", "int | None", "*Ts", "Literal[1, 'a']", "x: y"] {
            assert_eq!(fragment(text), written(text), "{text:?}");
        }
    }

    /// R3: a `type` fragment is read as if in parentheses: its line ends are blanks, leading or trailing comments
    /// sit outside its one root (skipped so one `type` root remains), and a stray closer is refused.
    #[test]
    fn a_type_fragment_joins_its_lines() {
        let shape = |t: String| t.lines().map(|l| l.rsplit_once(" [").unwrap().0.to_owned()).collect::<Vec<_>>();
        let joined = fragment("Dict[\n    str,\n    int]");
        assert_eq!(shape(joined.clone()), shape(fragment("Dict[str, int]")));
        assert!(joined.starts_with("type [0..23]\n"), "{joined}");
        assert!(tape_from(b"int\n| None", "type").is_ok());
        assert_eq!(shape(fragment("int  # c")), shape(fragment("int")));
        assert_eq!(shape(fragment("\n    list[int] # Comment")), shape(fragment("list[int]")));
        assert!(tape_from(b"int)", "type").is_err());
        assert!(tape_from(b"", "type").is_err());
    }

    #[test]
    fn the_tables_agree() {
        assert_eq!(KINDS.len(), K::TUnderscore as usize + 1);
        assert_eq!(FIELDS.len(), f::VALUE as usize + 1);
        assert!(KINDS.len() < 256 && FIELDS.len() <= 64 && CLASSES.len() <= 8);
    }

    fn guarded(src: &[u8], budget: &dyn Fn() -> bool) -> Option<Refusal> {
        struct BudgetSink<'a, S> {
            inner: S,
            budget: &'a dyn Fn() -> bool,
        }
        impl<T, S: rerail_tape_format::Sink<T>> rerail_tape_format::Sink<T> for BudgetSink<'_, S> {
            fn target(&self) -> rerail_tape_format::Target {
                self.inner.target()
            }
            fn omissions(&self) -> rerail_tape_format::Vector<[u32; 2]> {
                self.inner.omissions()
            }
            fn again(&mut self) -> bool {
                self.inner.again()
            }
            fn exhausted(&self) -> bool {
                (self.budget)()
            }
            fn finish(&mut self, w: rerail_tape_format::Writer) -> Result<T, rerail_tape_format::Redo> {
                self.inner.finish(w)
            }
        }
        tape_into(src, &mut BudgetSink { inner: sink(), budget }).err()
    }

    /// A file the parser reads is refused where its budget is spent (before the lex, as the lex
    /// goes, or as the parse goes) or its token buffer holds the guard's cap.
    #[test]
    fn the_guard_stops_the_parse() {
        use rerail_tape_format::guard::{Guard, Stop};
        let never = || false;
        let one = b"a = 1\n";
        assert_eq!(guarded(one, &never), None);
        assert_eq!(guarded(one, &|| true), Some(Refusal::Stopped(Stop::Deadline)));
        assert_eq!(lex::lex_joined(one, &[], Guard::with_cap(3, &never)).err(), Some(Refusal::Stopped(Stop::Runaway)));
        let lexed = lex::lex(one).expect("lexed");
        let parsed = parse::parse_guarded(one, &lexed, &[], Guard::new(one.len(), &|| true), &mut sink());
        assert!(matches!(parsed, Err(Err(Refusal::Stopped(Stop::Deadline)))));
        let many = one.repeat(4000);
        let reads = std::cell::Cell::new(0);
        let spent_later = || {
            reads.set(reads.get() + 1);
            reads.get() > 1
        };
        assert_eq!(guarded(&many, &never), None);
        assert_eq!(guarded(&many, &spent_later), Some(Refusal::Stopped(Stop::Deadline)));
    }
}
