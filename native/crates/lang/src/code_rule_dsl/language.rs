//! The languages Rerail reads. Every question about a language asks here: which grammar dialects
//! a code-rule language spans, which dialect a file label selects, a dialect's tape tag, its node
//! kinds and fields (`KindCatalog`, which rules and tapes share), which semantic family serves a
//! grammar, and which capabilities a language supports. The language registry
//! (`languages/*.json`, `docs/language-packs.md`) is their one source: `build.rs` validates it
//! and generates `GrammarDialect`'s production variants, `DIALECTS`, `CodeRuleLanguage`,
//! `PLANNED_LANGUAGES`, `Family`, `Family::of` and `Family::honours` from it (`language_registry.rs`
//! in `OUT_DIR`), and `with_adapter!` (`with_adapter.rs`, for the crates that dispatch by family). The host routes files by the same registry's suffixes
//! (`SOURCE_LANGUAGES` in code-rule-languages.ts); the repository index receives them.
//!
//! Three layers:
//! - A **dialect** is one tree-sitter grammar (`GrammarDialect`): one variant per supported
//!   registry dialect (its `variant`), plus the test-only grammars listed here. Files are parsed
//!   by exactly one dialect.
//! - A **code-rule language** is what a rule's `language` names. It spans the dialects its rules run
//!   on; a sub-rule one dialect cannot express is `Never` there (`compile::dialect`). A
//!   `typescript` rule also runs on JavaScript files; a `javascript` rule runs on them alone.
//! - A **family** is the semantic implementation a dialect is read with: its scope table, value
//!   decoder, call arguments, suppression comments and line terminators. TypeScript, TSX and
//!   JavaScript share the ECMAScript family.
//!
//! Adding a language: add its registry entry (`planned` first), and, for a new family, its adapter
//! (`adapter`): one type implementing `Adapter`, whose associated types name the family's
//! implementation of each concern, or `Refused`. `with_adapter!`, generated from the registry's
//! families, dispatches every family question to it (the build fails until it exists). A rule that
//! names a planned language, or a capability its language has `not-supported-yet`, is refused as
//! `language-not-supported`; a `refused` capability is refused as invalid, never answered by
//! another family's code.

// cratify: `adapter` is rerail-adapters' (it mounts it)

use crate::code_rule_dsl::module_path::ModulePath;
use crate::code_rule_dsl::semver::Range;
#[cfg(any(test, feature = "test-hooks"))]
use crate::code_rule_dsl::tree::Tree;
use ast_grep_core::{
    AstGrep,
    language::Language,
    matcher::{Pattern, PatternBuilder, PatternError},
    tree_sitter::{StrDoc, TSLanguage},
};
use ast_grep_language::{LanguageExt, SupportLang};
use rerail_rr_syntax::tape as rr_tree;
use std::borrow::Cow;
use std::sync::LazyLock;

impl std::fmt::Display for GrammarDialect {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{self:?}")
    }
}

/// How a dialect's patterns write a metavariable (`GrammarDialect::pattern_syntax`, generated).
#[derive(Clone, Copy)]
enum PatternSyntax {
    /// The syntax of the ast-grep language whose grammar parses the dialect.
    AstGrep(SupportLang),
    /// `$` as it stands: an identifier character in the language, as in ast-grep's own JavaScript
    /// and TypeScript (the vendored ECMAScript grammars).
    Dollar,
    /// `$X`, `$_`, `$$X` and `$$$` written with `µ` for `$` (`own_metavariables`), as ast-grep writes
    /// them for its Python: the vendored grammars but ECMAScript's, the dialects Rerail parses itself
    /// (Blade's Forte, `.rr`, the format strings, ESLint's directives), and a language left out of the build.
    Micro,
}

impl Language for GrammarDialect {
    fn kind_to_id(&self, kind: &str) -> u16 {
        self.kind_id(kind)
    }

    fn field_to_id(&self, field: &str) -> Option<u16> {
        self.field_id(field)
    }

    fn expando_char(&self) -> char {
        match self.pattern_syntax() {
            PatternSyntax::AstGrep(language) => language.expando_char(),
            PatternSyntax::Dollar => '$',
            PatternSyntax::Micro => OWN_EXPANDO,
        }
    }

    fn pre_process_pattern<'q>(&self, query: &'q str) -> Cow<'q, str> {
        match self.pattern_syntax() {
            PatternSyntax::AstGrep(language) => language.pre_process_pattern(query),
            PatternSyntax::Dollar => Cow::Borrowed(query),
            PatternSyntax::Micro => own_metavariables(query),
        }
    }

    /// A dialect whose patterns are its parser's own trees (Blade's, Forte's) builds them so
    /// (`tape::TreeParser::build_pattern`); every other dialect's are tapes of tree-sitter trees, written as
    /// documents are: no token the grammar implies (`tape::pattern_doc`, decision 0161).
    fn build_pattern(&self, builder: &PatternBuilder) -> Result<Pattern, PatternError> {
        match crate::code_rule_dsl::tape::tree_parser(*self)
            .and_then(|parser| parser.build_pattern(builder))
        {
            Some(pattern) => pattern,
            None => {
                let (doc, shape) = crate::code_rule_dsl::tape::pattern_doc(*self, builder.source())
                    .map_err(PatternError::Parse)?;
                let ends = |node: usize| shape.ends.get(node).cloned().flatten();
                let single = |node: usize| shape.single.get(node).copied().unwrap_or(false);
                builder.build_doc(
                    doc,
                    &ast_grep_core::matcher::PatternShape {
                        ends: Some(&ends),
                        single: Some(&single),
                    },
                )
            }
        }
    }
}

impl LanguageExt for GrammarDialect {
    /// The grammar the registry names: one `build.rs` generates from a vendored grammar (Python,
    /// TypeScript, TSX and JavaScript, which carry patches: `grammars/tree-sitter-{python,
    /// typescript,javascript}/PATCHES.md`), else ast-grep's. ast-grep is built without its Python,
    /// TypeScript and JavaScript parsers, so `SupportLang` only lends these dialects its pattern
    /// syntax. Test-only dialects are ast-grep's. Blade has none: Rerail's port of Forte parses it
    /// (`blade::forte`).
    fn get_ts_language(&self) -> TSLanguage {
        self.ts_language()
            .unwrap_or_else(|| panic!("{self} is not parsed with tree-sitter"))
    }
}

impl GrammarDialect {
    /// The dialect's tree-sitter grammar; `None` for one Rerail parses itself (Blade), or one left out of this
    /// build (its `lang-*` feature off: `corpus` refuses to run it, so its kinds are never read).
    fn ts_language(self) -> Option<TSLanguage> {
        if !self.built() {
            return None;
        }
        registry_grammar(self).or_else(|| match self.pattern_syntax() {
            PatternSyntax::AstGrep(language) => Some(language.get_ts_language()),
            PatternSyntax::Dollar | PatternSyntax::Micro => None,
        })
    }
}

/// The metavariable character of a dialect with no ast-grep language (one Rerail parses itself).
const OWN_EXPANDO: char = 'µ';

/// A pattern of a dialect Rerail parses itself, its metavariables `OWN_EXPANDO`'s: `$X`, `$_`, `$$X` and `$$$X`
/// become `µX`, `µ_`, `µµX` and `µµµX`; a `$` before anything else (`$x`, `$$x`, PHP's in a Blade template) stays.
pub fn own_metavariables(query: &str) -> Cow<'_, str> {
    let mut processed = String::with_capacity(query.len());
    let mut dollars = 0;
    for character in query.chars() {
        if character == '$' {
            dollars += 1;
            continue;
        }
        let expando = matches!(character, 'A'..='Z' | '_') || dollars == 3;
        processed.extend(std::iter::repeat_n(
            if expando { OWN_EXPANDO } else { '$' },
            dollars,
        ));
        dollars = 0;
        processed.push(character);
    }
    processed.extend(std::iter::repeat_n(
        if dollars == 3 { OWN_EXPANDO } else { '$' },
        dollars,
    ));
    Cow::Owned(processed)
}

/// Where a dialect's kinds come from: a tree-sitter grammar's symbol table, or the kinds of a tree Rerail
/// builds itself: `.rerail` files' (`rerail_rr_syntax::tape`, decision 0061), or a registered parser's
/// (`tape::TreeParser`, Blade's Forte).
#[derive(Clone, Copy)]
enum OwnKinds {
    Grammar(&'static TSLanguage),
    /// Its kind names by id, its first anonymous id and its field names by id; the parser, where one
    /// names more kinds by one (`TreeParser::kind_names`).
    Own(
        crate::code_rule_dsl::tape::OwnTable,
        Option<&'static dyn crate::code_rule_dsl::tape::TreeParser>,
    ),
}

impl OwnKinds {
    /// A dialect Rerail parses itself: its kind names by id, its first anonymous id, and its field names by id.
    fn table(self) -> Option<(&'static [&'static str], u16, &'static [&'static str])> {
        match self {
            OwnKinds::Grammar(_) => None,
            OwnKinds::Own(table, _) => Some(table),
        }
    }
}

/// The kind id every grammar gives ERROR (tree-sitter's `ts_builtin_sym_error`); Blade's tree
/// shares it (`tape` records a template's lexer errors as ERROR leaves).
const ERROR_ID: u16 = u16::MAX;

/// The node kinds and fields of one grammar: a dialect's tree-sitter grammar, or for Blade its
/// tree's (`blade::forte::tree::KIND_NAMES` and `FIELD_NAMES`, ids from 1, ERROR aside). A tape
/// holds one grammar: a file's embedded program is a document of its own (`embed`), its kinds its
/// own grammar's. Rules and tapes read kinds and fields only here.
#[derive(Clone, Copy)]
pub struct KindCatalog {
    own: OwnKinds,
}

impl KindCatalog {
    /// The tree-sitter grammar the dialect's files are parsed with; `None` for Blade's.
    pub fn grammar(self) -> Option<&'static TSLanguage> {
        match self.own {
            OwnKinds::Grammar(grammar) => Some(grammar),
            OwnKinds::Own(..) => None,
        }
    }

    pub fn kind_count(self) -> usize {
        match self.own {
            OwnKinds::Grammar(grammar) => grammar.node_kind_count(),
            own => own.table().expect("own kinds").0.len(),
        }
    }

    /// The id of the named kind called `kind` (0 where there is none).
    pub fn kind_id(self, kind: &str) -> u16 {
        match self.own {
            OwnKinds::Grammar(grammar) => grammar.id_for_node_kind(kind, true),
            _ if kind == "ERROR" => ERROR_ID,
            own => {
                let (names, first_anonymous, _) = own.table().expect("own kinds");
                names[..usize::from(first_anonymous)]
                    .iter()
                    .skip(1)
                    .position(|name| *name == kind)
                    .map_or(0, |index| index as u16 + 1)
            }
        }
    }

    /// The ids a rule's `kind` names: its own, or those its parser names by it (`comment` in a Blade template
    /// names its comments of every kind: `TreeParser::kind_names`).
    pub fn kind_ids(self, kind: &str) -> Vec<u16> {
        match self.own {
            OwnKinds::Own(_, Some(parser)) if let Some(names) = parser.kind_names(kind) => {
                names.iter().map(|kind| self.kind_id(kind)).collect()
            }
            _ => vec![self.kind_id(kind)],
        }
    }

    pub fn kind_name(self, id: u16) -> Option<&'static str> {
        match self.own {
            OwnKinds::Grammar(grammar) => grammar.node_kind_for_id(id),
            _ if id == ERROR_ID => Some("ERROR"),
            own => own
                .table()
                .expect("own kinds")
                .0
                .get(usize::from(id))
                .copied()
                .filter(|name| !name.is_empty()),
        }
    }

    pub fn kind_is_named(self, id: u16) -> bool {
        match self.own {
            OwnKinds::Grammar(grammar) => grammar.node_kind_is_named(id),
            own => id == ERROR_ID || (id != 0 && id < own.table().expect("own kinds").1),
        }
    }

    pub(crate) fn kind_is_visible(self, id: u16) -> bool {
        match self.own {
            OwnKinds::Grammar(grammar) => grammar.node_kind_is_visible(id),
            own => id != 0 && usize::from(id) < own.table().expect("own kinds").0.len(),
        }
    }

    pub fn kind_is_supertype(self, id: u16) -> bool {
        match self.own {
            OwnKinds::Grammar(grammar) => grammar.node_kind_is_supertype(id),
            OwnKinds::Own(..) => false,
        }
    }

    /// The concrete kinds under supertype `id`, through nested supertypes: every kind a member of
    /// it can have (a node's own memberships are a subset; decision 0025).
    pub(crate) fn supertype_kinds(self, id: u16) -> std::collections::BTreeSet<u16> {
        let mut kinds = std::collections::BTreeSet::new();
        let OwnKinds::Grammar(grammar) = self.own else {
            return kinds;
        };
        let (mut pending, mut seen) = (vec![id], std::collections::BTreeSet::from([id]));
        while let Some(supertype) = pending.pop() {
            for &kind in grammar.subtypes_for_supertype(supertype) {
                if grammar.node_kind_is_supertype(kind) {
                    if seen.insert(kind) {
                        pending.push(kind);
                    }
                } else {
                    kinds.insert(kind);
                }
            }
        }
        kinds
    }

    pub fn field_count(self) -> usize {
        match self.own {
            OwnKinds::Grammar(grammar) => grammar.field_count(),
            own => own.table().expect("own kinds").2.len() - 1,
        }
    }

    /// The id of the field called `name`.
    pub fn field_id(self, name: &str) -> Option<u16> {
        match self.own {
            OwnKinds::Grammar(grammar) => grammar.field_id_for_name(name).map(|id| id.get()),
            own => own
                .table()
                .expect("own kinds")
                .2
                .iter()
                .skip(1)
                .position(|field| *field == name)
                .map(|index| index as u16 + 1),
        }
    }

    pub fn field_name(self, id: u16) -> Option<&'static str> {
        match self.own {
            OwnKinds::Grammar(grammar) => grammar.field_name_for_id(id),
            own => (id != 0)
                .then(|| {
                    own.table()
                        .expect("own kinds")
                        .2
                        .get(usize::from(id))
                        .copied()
                })
                .flatten(),
        }
    }
}

impl GrammarDialect {
    /// The dialect's tree-sitter grammar, loaded once; `None` for Blade's.
    fn grammar(self) -> Option<&'static TSLanguage> {
        static GRAMMARS: std::sync::LazyLock<
            std::collections::HashMap<GrammarDialect, TSLanguage>,
        > = std::sync::LazyLock::new(|| {
            GrammarDialect::ALL
                .iter()
                .filter_map(|&dialect| Some((dialect, dialect.ts_language()?)))
                .collect()
        });
        GRAMMARS.get(&self)
    }

    /// The dialect's kinds and fields: Blade's tree's (Forte, the registry's `parser` `forte`),
    /// else its tree-sitter grammar's.
    pub fn kinds(self) -> KindCatalog {
        KindCatalog {
            own: match self.grammar() {
                Some(grammar) => OwnKinds::Grammar(grammar),
                None if self == GrammarDialect::Rr => OwnKinds::Own(
                    (
                        rr_tree::KIND_NAMES,
                        rr_tree::FIRST_ANONYMOUS,
                        rr_tree::FIELD_NAMES,
                    ),
                    None,
                ),
                // A dialect its language parses itself, else one this build leaves out (no kinds).
                None => match crate::code_rule_dsl::tape::tree_parser(self) {
                    Some(parser) => {
                        OwnKinds::Own(parser.kinds().unwrap_or((&[""], 1, &[""])), Some(parser))
                    }
                    None => OwnKinds::Own((&[""], 1, &[""]), None),
                },
            },
        }
    }

    pub fn kind_count(self) -> usize {
        self.kinds().kind_count()
    }

    pub fn kind_id(self, kind: &str) -> u16 {
        self.kinds().kind_id(kind)
    }

    pub fn kind_name(self, id: u16) -> Option<&'static str> {
        self.kinds().kind_name(id)
    }

    pub(crate) fn kind_is_named(self, id: u16) -> bool {
        self.kinds().kind_is_named(id)
    }

    pub fn kind_is_supertype(self, id: u16) -> bool {
        self.kinds().kind_is_supertype(id)
    }

    pub fn supertype_kinds(self, id: u16) -> std::collections::BTreeSet<u16> {
        self.kinds().supertype_kinds(id)
    }

    /// Every dialect, test-only grammars included.
    pub fn all() -> &'static [Self] {
        Self::ALL
    }

    pub(crate) fn field_id(self, name: &str) -> Option<u16> {
        self.kinds().field_id(name)
    }
}

/// A rule's `pattern`: its source, or a context and the kind of the node it selects there.
pub enum PatternSource<'a> {
    Plain(&'a str),
    Contextual { context: &'a str, selector: &'a str },
}

/// The key a program's pattern goes by (`ast_match`'s first column, `Program::ast_patterns`): a plain pattern's text,
/// or for `n ~ `context` at "kind"` the selector, a unit separator and the context.
pub fn pattern_key(pattern: &str, selector: Option<&str>) -> String {
    selector.map_or_else(|| pattern.to_owned(), |s| format!("{s}\u{1f}{pattern}"))
}

/// The pattern a key names ([`pattern_key`]).
pub fn pattern_source(key: &str) -> PatternSource<'_> {
    match key.split_once('\u{1f}') {
        Some((selector, context)) => PatternSource::Contextual { context, selector },
        None => PatternSource::Plain(key),
    }
}

/// A rule's pattern compiled for `language`, the grammar of the document its clause reads (an
/// embedded clause's is its program's: `ast.embedded`).
pub fn rule_pattern(
    source: PatternSource<'_>,
    language: GrammarDialect,
) -> Result<Pattern, PatternError> {
    match source {
        PatternSource::Plain(text) => Pattern::try_new(text, language),
        PatternSource::Contextual { context, selector } => {
            Pattern::contextual(context, selector, language)
        }
    }
}

/// The patterns one compilation of a query has compiled, by language and text (`pattern_key`). A pattern's tree is
/// tree-sitter's parse of its text written as a tape (`tape::pattern_doc`, decision 0161): a parse, an encode and a
/// restore. A query asks for the same pattern several times (the comparisons' captures for each of its dialects,
/// its declared captures, the matcher), so its compilation compiles each once and hands out copies. The table is
/// the compilation's and goes with it: nothing outlives the query (no process-wide memo, decision 0104). One that
/// does not compile is compiled again when asked, for its error.
#[derive(Default)]
pub struct Patterns(
    std::cell::RefCell<std::collections::HashMap<(GrammarDialect, String), Pattern>>,
);

impl Patterns {
    /// `rule_pattern`, compiled once for this compilation.
    pub fn get(
        &self,
        source: PatternSource<'_>,
        language: GrammarDialect,
    ) -> Result<Pattern, PatternError> {
        let key = (
            language,
            match source {
                PatternSource::Plain(text) => pattern_key(text, None),
                PatternSource::Contextual { context, selector } => {
                    pattern_key(context, Some(selector))
                }
            },
        );
        if let Some(pattern) = self.0.borrow().get(&key) {
            return Ok(pattern.clone());
        }
        let pattern = rule_pattern(source, language)?;
        self.0.borrow_mut().insert(key, pattern.clone());
        Ok(pattern)
    }
}

/// One grammar dialect: the file label hosts and the store use, its file suffixes (the host's
/// routing, `label_of_path`) and its persisted tape tag (never reused). The rows are the
/// registry's supported dialects (`DIALECTS`, generated).
struct Dialect {
    lang: GrammarDialect,
    label: &'static str,
    suffixes: &'static [&'static str],
    tape_tag: u8,
}

// `grammar_dialect!`, `DIALECTS`, `registry_grammar`, `CodeRuleLanguage` (`ALL`, `name`,
// `dialects`, `family`, `capability`), `PLANNED_LANGUAGES` and `Family` (`ALL`, `of`, `honours`).
include!(concat!(env!("OUT_DIR"), "/language_registry.rs"));

// `GrammarDialect`: the registry's supported dialects, then grammars only tests parse (tape round
// trips over other shapes, the transducer's grammar census), each with the ast-grep language that
// lends it pattern syntax. No file or code rule selects a test-only grammar.
grammar_dialect! {
    Bash => SupportLang::Bash,
    Ruby => SupportLang::Ruby,
    TestRust => SupportLang::Rust,
    TestHtml => SupportLang::Html,
    Lua => SupportLang::Lua,
}

impl Via {
    /// The family of the files that embed a program through this embedding.
    pub fn host_family(self) -> Family {
        GrammarDialect::ALL
            .iter()
            .find(|dialect| {
                dialect
                    .embeds()
                    .iter()
                    .chain(dialect.demand_embeds())
                    .any(|&(via, _)| via == self)
            })
            .map(|&dialect| Family::of(dialect))
            .expect("an embedding has a host dialect")
    }
}

/// The family `Family::of` reads a test-only grammar with.
#[cfg(any(test, feature = "test-hooks"))]
const TEST_DIALECT_FAMILY: Family = Family::Ecma;

/// Grammars only tests parse (tape round trips over other shapes); no file or code rule selects them.
#[cfg(any(test, feature = "test-hooks"))]
const TEST_TAPE_TAGS: &[(GrammarDialect, u8)] =
    &[(GrammarDialect::Go, 5), (GrammarDialect::TestHtml, 250)];

/// The embeddings of the test-only grammars (`GrammarDialect::embeds`): an HTML file's scripts and
/// event handlers, one TypeScript, TSX or JavaScript program (`embed::TestScript`), so tests
/// encode, restore and read an embedded ECMAScript program as an embedding language's would be.
#[cfg(any(test, feature = "test-hooks"))]
const fn test_embeds(dialect: GrammarDialect) -> &'static [(Via, GrammarDialect)] {
    match dialect {
        GrammarDialect::TestHtml => &[
            (Via::TestScript, GrammarDialect::TypeScript),
            (Via::TestScript, GrammarDialect::Tsx),
            (Via::TestScript, GrammarDialect::JavaScript),
        ],
        _ => &[],
    }
}

fn dialect(lang: GrammarDialect) -> Option<&'static Dialect> {
    DIALECTS.iter().find(|dialect| dialect.lang == lang)
}

/// The dialect a file label names (`FileInput.language`, the store's file language).
/// A fragment grammar the registry declares (decisions 0082, 0466): its dialect, and the node kind its parse starts
/// at (Python's `annotation`: a `type`).
pub fn fragment(name: &str) -> Option<(GrammarDialect, &'static str)> {
    FRAGMENTS
        .iter()
        .find(|(n, ..)| *n == name)
        .map(|(_, dialect, start, _)| (*dialect, *start))
}

/// A fragment's tape tag (decision 0466): its tapes are stored under it, never under its dialect's.
pub fn fragment_tag(name: &str) -> Option<u8> {
    FRAGMENTS
        .iter()
        .find(|(n, ..)| *n == name)
        .map(|(.., tag)| *tag)
}

/// Every fragment the registry declares: name, dialect, start kind, tape tag.
pub fn fragments() -> &'static [(&'static str, GrammarDialect, &'static str, u8)] {
    FRAGMENTS
}

/// The grammar a guest's kinds are named in: a fragment's dialect's label, an embedding's one dialect's, built on
/// demand (`vue-expression`: TypeScript, decision 0597) or at the file's load (`compiled-view`: a Blade template's
/// PHP), else the grammar itself (a dialect's label).
pub fn kinds_label(grammar: &str) -> &str {
    fragment(grammar)
        .and_then(|(dialect, _)| label(dialect))
        .or_else(|| embedding_dialect(grammar).and_then(label))
        .unwrap_or(grammar)
}

/// The one dialect an embedding of id `via` gives, built on demand or at its host's load; `None` for another name,
/// or an embedding of several.
pub fn embedding_dialect(via: &str) -> Option<GrammarDialect> {
    let mut of = GrammarDialect::ALL
        .iter()
        .flat_map(|d| d.embeds().iter().chain(d.demand_embeds()))
        .filter(|(v, _)| v.id() == via)
        .map(|&(_, d)| d);
    let first = of.next()?;
    of.all(|d| d == first).then_some(first)
}

/// The one dialect an on-demand embedding of id `via` gives (`GrammarDialect::demand_embeds`); `None` for another
/// name, or an embedding of several (`vue-script`: a script's `lang` says).
pub fn demand_dialect(via: &str) -> Option<GrammarDialect> {
    let mut of = GrammarDialect::ALL
        .iter()
        .flat_map(|d| d.demand_embeds().iter())
        .filter(|(v, _)| v.id() == via)
        .map(|&(_, d)| d);
    let first = of.next()?;
    of.all(|d| d == first).then_some(first)
}

/// Whether `name` is a grammar a rule may name in `embed`, `sub_tape` or `parsed`: a supported dialect's label, a
/// fragment (decision 0082), or an embedding's id (`script-block`: the program its embedder writes, decision 0222).
/// A dialect this build leaves out is still a name.
pub fn is_grammar(name: &str) -> bool {
    fragment(name).is_some()
        || dialect_by_label(name).is_some()
        || GrammarDialect::ALL.iter().any(|d| {
            d.embeds()
                .iter()
                .chain(d.demand_embeds())
                .any(|(via, _)| via.id() == name)
        })
}

/// A dialect by its label. A grammar named as main's rules name theirs, in camel case (`percentFormat`), is the
/// dialect whose label is its dashed form (`percent-format`, decision 0176): a label is lowercase and dashes.
pub fn dialect_by_label(label: &str) -> Option<GrammarDialect> {
    let dashed: Cow<'_, str> = if label.chars().any(|c| c.is_ascii_uppercase()) {
        Cow::Owned(
            label
                .chars()
                .flat_map(|c| {
                    if c.is_ascii_uppercase() {
                        vec!['-', c.to_ascii_lowercase()]
                    } else {
                        vec![c]
                    }
                })
                .collect(),
        )
    } else {
        Cow::Borrowed(label)
    };
    DIALECTS
        .iter()
        .find(|dialect| dialect.label == dashed)
        .map(|dialect| dialect.lang)
}

/// A dialect's file label.
pub fn label(lang: GrammarDialect) -> Option<&'static str> {
    dialect(lang).map(|dialect| dialect.label)
}

/// The suffix registry as input to source selection rules.
pub fn source_grammar_suffixes() -> impl Iterator<Item = (&'static str, &'static str, i64, bool)> {
    DIALECTS
        .iter()
        .flat_map(|d| {
            d.suffixes
                .iter()
                .map(move |suffix| (d.label, *suffix, d.lang))
        })
        .enumerate()
        .map(|(order, (label, suffix, lang))| (label, suffix, order as i64, lang.built()))
}

/// The file label a path's suffix selects, as the host's table does for dialect files: the
/// longest matching suffix. A dialect this build leaves out (`GrammarDialect::built`) selects none: its files are
/// not read, as a planned language's are not.
pub fn label_of_path(path: &str) -> Option<&'static str> {
    let path = path.to_ascii_lowercase();
    DIALECTS
        .iter()
        .flat_map(|dialect| dialect.suffixes.iter().map(move |suffix| (suffix, dialect)))
        .filter(|(suffix, _)| path.ends_with(**suffix))
        .max_by_key(|(suffix, _)| suffix.len())
        .filter(|(_, dialect)| dialect.lang.built())
        .map(|(_, dialect)| dialect.label)
}

/// The label of the dialect `name` names, when this build parses it (`GrammarDialect::built`): a program's
/// `.language`.
pub fn label_named(name: &str) -> Option<&'static str> {
    DIALECTS
        .iter()
        .find(|dialect| dialect.label == name && dialect.lang.built())
        .map(|dialect| dialect.label)
}

include!(concat!(env!("OUT_DIR"), "/repeated_fields.rs"));

/// Whether a node of `lang`'s grammar may hold field `name` more than once (`node-types.json`'s `multiple`, any
/// node's: `if_statement`'s `alternative`), from its grammar (`tape::field_multiplicity`); `None` where the dialect has
/// no such list (a token grammar's, or one not understood). A field that repeats nowhere names one child of a parent.
pub fn field_repeats(lang: GrammarDialect, name: &str) -> Option<bool> {
    repeated_fields(lang).map(|fields| fields.binary_search_by(|f| (*f).cmp(name)).is_ok())
}

/// A dialect's persisted tape tag.
pub fn tape_tag(lang: GrammarDialect) -> Option<u8> {
    let tag = dialect(lang).map(|dialect| dialect.tape_tag);
    #[cfg(any(test, feature = "test-hooks"))]
    let tag = tag.or_else(|| {
        TEST_TAPE_TAGS
            .iter()
            .find(|(test, _)| *test == lang)
            .map(|(_, tag)| *tag)
    });
    tag
}

/// The dialect a persisted tape tag names: a dialect's, or a fragment's (whose tapes are its dialect's kinds,
/// decision 0466).
pub fn from_tape_tag(tag: u8) -> Option<GrammarDialect> {
    let lang = DIALECTS
        .iter()
        .find(|dialect| dialect.tape_tag == tag)
        .map(|dialect| dialect.lang)
        .or_else(|| {
            FRAGMENTS
                .iter()
                .find(|(.., t)| *t == tag)
                .map(|(_, dialect, ..)| *dialect)
        });
    #[cfg(any(test, feature = "test-hooks"))]
    let lang = lang.or_else(|| {
        TEST_TAPE_TAGS
            .iter()
            .find(|(_, test)| *test == tag)
            .map(|(lang, _)| *lang)
    });
    lang
}

/// The stable code of a compile error for a rule whose language, or a capability it reads, the
/// registry marks not supported yet. Hosts keep such a rule stored but inactive.
pub(crate) const LANGUAGE_NOT_SUPPORTED: &str = "language-not-supported";

/// A `language-not-supported` compile error: its message starts with the code.
pub fn language_not_supported(message: impl std::fmt::Display) -> napi::Error {
    napi::Error::new(
        napi::Status::InvalidArg,
        format!("{LANGUAGE_NOT_SUPPORTED}: {message}"),
    )
}

impl CodeRuleLanguage {
    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|language| language.name() == name)
    }

    /// The language a rule's `language` at `path` names. A language the registry plans is
    /// `language-not-supported`; any other unknown name is `unknown`'s error.
    pub fn read(
        name: &str,
        path: &str,
        unknown: impl FnOnce() -> napi::Error,
    ) -> napi::Result<Self> {
        Self::parse(name).ok_or_else(|| {
            if PLANNED_LANGUAGES.contains(&name) {
                language_not_supported(format!("{path}: `{name}` is not supported yet"))
            } else {
                unknown()
            }
        })
    }
}

/// Whether a language reads a capability, as its registry entry declares.
/// The generated `CodeRuleLanguage::capability` constructs the variants the registry uses; one no
/// supported language declares today is still handled wherever a rule is compiled.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Support {
    Supported,
    /// The language has no such thing, or no plan for it: a rule using it is invalid.
    Refused,
    /// Planned: a rule using it is `language-not-supported`, kept but inactive.
    NotSupportedYet,
}

/// A semantic capability a language may support (the registry's `capabilities` keys).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Semantic {
    /// Scope table, bindings and usage: `resolves`, `binds`.
    Scope,
    /// Value decoding and comparison: `value`, `compare`.
    Value,
    /// A call's arguments: `arguments`.
    Arguments,
    /// The workspace call graph: `calls`.
    Calls,
    /// Format strings' arguments: `formatArgs`.
    FormatArgs,
}

/// The suppressions a family honours (the registry's `suppressions`), one kind per linter
/// (`suppress`'s table). PHP honours three linters' (a PHP project may run any of them); Blade
/// templates none: no linter reads a template's `{{-- --}}` comments for directives.
pub use crate::code_rule_dsl::suppress::kinds::Suppression;

/// The ECMAScript source form that structural `when` gates and scope construction read.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum SourceType {
    /// Top-level declarations join the global scope, and top-level `this` is the global object.
    Script,
    /// A module scope; top-level `this` is `undefined`.
    Module,
    /// A function-like module scope with CommonJS globals.
    CommonJs,
}

impl SourceType {
    /// The module system of the file at `path` in the dialect labelled `label`, whose nearest
    /// `package.json` has `package` as its type (`None`: no manifest), for a query that leaves
    /// `sourceType` to the file: its family's `Adapter::source_type`. `None` where Node reads the
    /// syntax instead (`has_module_syntax`).
    pub fn of_file(label: &str, path: &str, package: Option<PackageType>) -> Option<Self> {
        match dialect_by_label(label) {
            Some(dialect) => base(Family::of(dialect)).source_type(path, package),
            None => Some(SourceType::Module),
        }
    }

    /// The module system a file has by its extension and its nearest `package.json`'s `type`
    /// alone (`languageOptions.moduleSystem: "package-type"`), as eslint-plugin-n's configs give
    /// each file one: `.mjs` and `.mts` modules, `.cjs` and `.cts` CommonJS, any other file a
    /// module only where `type` is `module`, CommonJS where it is anything else and where there
    /// is no manifest. No syntax is read.
    pub fn by_package_type(path: &str, package: Option<PackageType>) -> Self {
        let name = path.rsplit('/').next().unwrap_or(path);
        match name.rsplit_once('.').map(|(_, extension)| extension) {
            Some("mjs" | "mts") => SourceType::Module,
            Some("cjs" | "cts") => SourceType::CommonJs,
            _ if package == Some(PackageType::Module) => SourceType::Module,
            _ => SourceType::CommonJs,
        }
    }
}

/// What the tape, the line tables and the file conditions ask of a family (below the semantic packs,
/// `adapter::pack::LanguagePack`): every family's pack registers as it (`register_base`) as the engine loads.
pub trait LanguageBase: Send + Sync {
    /// The text its tree-sitter grammar parses for `source` (a PHP file's view, `php_view`): the same length and
    /// character boundaries.
    fn parse_input<'s>(&self, source: &'s str) -> Cow<'s, str>;
    /// Where its lines end, as its linters count them.
    fn terminators(&self) -> crate::code_rule_dsl::lines::Terminators;
    /// The module system of its file at `path` whose nearest manifest has `package` as its type; `None` where
    /// the syntax decides.
    fn source_type(&self, path: &str, package: Option<PackageType>) -> Option<SourceType>;
    /// The kinds of its comment nodes, as a tree walk meets them.
    fn comment_kinds(&self) -> &'static [&'static str];
    /// Whether W reads values of its nodes (`ValueRules::SUPPORTED`).
    fn reads_values(&self) -> bool;
    /// The module name its file's path gives it (`Adapter::path_module`).
    fn path_module(&self, path: &str) -> Option<String>;
    /// A template literal chunk's cooked text, where the family has template literals (`Adapter::cooked_template`).
    fn cooked_template(&self, chunk: &str) -> Option<String>;
    /// The module a host sends for its file at `file` (`Adapter::module_path`).
    fn module_path(&self, file: &std::path::Path) -> Option<serde_json::Value>;
    /// Whether its files take their module from package markers (`Adapter::PACKAGES`).
    fn packages(&self) -> bool;
    /// Whether its files read their nearest `package.json` (`Adapter::PACKAGE_MANIFESTS`).
    fn package_manifests(&self) -> bool;
    /// Whether its files are read past a leading byte order mark (`Adapter::STRIPS_BOM`).
    fn strips_bom(&self) -> bool;
    /// Whether its ast queries may use `importTarget` (`Adapter::IMPORT_TARGETS`).
    fn import_targets(&self) -> bool;
    /// Whether Forte parses its files (`Adapter::PARSED_BY_FORTE`).
    fn parsed_by_forte(&self) -> bool;
    /// Whether `#` starts a line comment in its files (`Adapter::HASH_COMMENTS`).
    fn hash_comments(&self) -> bool;
    /// The kinds of its parenthesized expressions (`ScopeRules::PAREN_KINDS`).
    fn paren_kinds(&self) -> &'static [&'static str];
    /// Its node path tables (`Adapter::NODE_PATH`, decision 0722).
    fn path_tables(&self) -> &'static crate::code_rule_dsl::path_tables::PathTables;
}

/// `family`'s base, where its pack is registered (a family left out of the build has none).
pub fn registered_base(family: Family) -> Option<&'static dyn LanguageBase> {
    BASES[family as usize].get().copied()
}

/// Whether files of `dialect` (or at `path`, resolved through the language registry's suffixes) treat `#` as a line
/// comment (`Adapter::HASH_COMMENTS`).
pub fn hash_comments(dialect: Option<GrammarDialect>, path: &str) -> bool {
    let dialect = dialect.or_else(|| label_of_path(path).and_then(dialect_by_label));
    dialect.is_some_and(|d| registered_base(Family::of(d)).is_some_and(|base| base.hash_comments()))
}

/// What tree-sitter parses for a file of `dialect`: its family's `Adapter::parse_input`.
pub fn parse_input(dialect: GrammarDialect, source: &str) -> Cow<'_, str> {
    base(Family::of(dialect)).parse_input(source)
}

/// `dialect`'s ast-grep tree of `parse_input`, reading `source`'s text.
pub fn ast_grep(dialect: GrammarDialect, source: &str) -> AstGrep<StrDoc<GrammarDialect>> {
    crate::code_rule_dsl::prof::count("source_ast.parses", 1);
    match parse_input(dialect, source) {
        Cow::Borrowed(_) => dialect.ast_grep(source),
        Cow::Owned(input) => {
            let mut doc = StrDoc::new(&input, dialect);
            // The input has `source`'s length and character boundaries, so every node's range
            // reads `source`.
            doc.src = source.to_owned();
            AstGrep::doc(doc)
        }
    }
}

/// Whether `kind` is a comment kind of any registered family (`LanguageBase::comment_kinds`).
pub fn is_comment_kind(kind: &str) -> bool {
    Family::ALL
        .iter()
        .filter_map(|&family| BASES[family as usize].get())
        .any(|base| base.comment_kinds().contains(&kind))
}

static BASES: [std::sync::OnceLock<&'static dyn LanguageBase>; Family::ALL.len()] =
    [const { std::sync::OnceLock::new() }; Family::ALL.len()];

/// Registers `family`'s base; the first registration holds.
pub fn register_base(family: Family, base: &'static dyn LanguageBase) {
    let _ = BASES[family as usize].set(base);
}

/// `family`'s base (`LanguageBase`).
pub fn base(family: Family) -> &'static dyn LanguageBase {
    BASES[family as usize]
        .get()
        .copied()
        .unwrap_or_else(|| panic!("no language registered for {family:?}"))
}

// A language's answers to a request, made inside the fixpoint (decisions 0065 §2a, 0104, 0327).
//
// The engine answers some requests natively: `dir_entry`, `file_line` and `file_digest` from the file system
// (`rr::WORLD`), and `load` by loading a document. A language adds answers of the same shape here. C's preprocessor
// gives a file's directives this way (`c_pp_file_req(path)`, 0327 mode (a)), and a translation unit preprocessed
// under a configuration (`c_pp_tu_req(tu, spec)`, mode (b)).
//
// Such an answer is a file system answer in every other respect: it reads files only under the run's roots, through
// the runner (`Reader`), so what it read is the run's consulted record. The journal keeps it while what it read is
// unchanged, and an edit asks for it again. A one-column request is keyed by the file it reads, and a rule that
// reads one of the answer's relations with the path bound asks for it (`rr::lower`'s `world_demand`). A request of
// several columns is made by rules, and its answer names every file it read (`read_set`). It is a native step keyed
// by a fact (0104), with no store of its own.
//
// The core knows no language: a language registers its answerers as the languages are installed
// (`install_languages`).
/// A column of an answer's row, after the request's key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cell {
    Int(i64),
    Text(String),
}

/// The files an answer reads: the runner's, under the run's roots.
pub trait Reader {
    /// The bytes of the file `path` (none when it is missing or refused).
    fn bytes(&mut self, path: &str) -> Option<Vec<u8>>;
}

/// What answers one request.
pub trait Answerer: Sync {
    /// The request relation. Its columns are texts; the first is a path.
    fn request(&self) -> &'static str;
    /// The request's width: 1, a file's path, or more, a key rules make.
    fn key_width(&self) -> usize {
        1
    }
    /// The relations an answer gives rows of; each row starts with the request's key.
    fn produces(&self) -> &'static [&'static str];
    /// For a key of several columns, the relation of `produces` whose rows name the files an answer read (its last
    /// column), so that the journal keeps the answer while they are unchanged. It is given whatever the program
    /// reads. Without it (or undeclared), a carried request is asked again every run.
    fn read_set(&self) -> Option<&'static str> {
        None
    }
    /// The rows of the relations `wanted` says the program reads, for the request `key`: `out(relation, columns after
    /// the key)`.
    fn answer(
        &self,
        key: &[&str],
        files: &mut dyn Reader,
        wanted: &dyn Fn(&str) -> bool,
        out: &mut dyn FnMut(&'static str, &[Cell]),
    );
}

static ANSWERERS: std::sync::OnceLock<Vec<&'static dyn Answerer>> = std::sync::OnceLock::new();

/// Registers the languages' answerers (`Answerer`), once a process (`install_languages`); the first registration holds.
pub fn install_answerers(answerers: Vec<&'static dyn Answerer>) {
    let _ = ANSWERERS.set(answerers);
}

/// Whether the languages' answerers are registered yet.
pub fn answerers_installed() -> bool {
    ANSWERERS.get().is_some()
}

/// The registered answerers. The languages are installed as the library loads (`install_languages`), before any
/// program is lowered.
pub fn answerers() -> &'static [&'static dyn Answerer] {
    ANSWERERS.get().map_or(&[], Vec::as_slice)
}

/// The answerer of request `req`.
pub fn answerer(req: &str) -> Option<&'static dyn Answerer> {
    answerers().iter().copied().find(|a| a.request() == req)
}

/// The `type` of an ECMA file's nearest `package.json` (its `package`'s `type`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum PackageType {
    /// `"type": "module"`.
    Module,
    /// `"type": "commonjs"`.
    CommonJs,
    /// No valid `type`: none, another value, or a manifest that cannot be read.
    Unset,
}

impl PackageType {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "module" => Some(Self::Module),
            "commonjs" => Some(Self::CommonJs),
            "unset" => Some(Self::Unset),
            _ => None,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Module => "module",
            Self::CommonJs => "commonjs",
            Self::Unset => "unset",
        }
    }
}

/// The CommonJS module wrapper's parameters, which a module may not redeclare lexically.
const COMMONJS_WRAPPER_NAMES: [&str; 5] =
    ["require", "module", "exports", "__dirname", "__filename"];

/// Node's module syntax detection (22.7 and later) for a file no `type` decides: a top-level
/// static `import` or `export` declaration that type stripping keeps, `import.meta` anywhere, a
/// top-level `await` (outside functions and class bodies, `for await` included), or a top-level
/// `const`, `let` or `class` declaring one of the CommonJS wrapper's names, each of which only
/// parses as a module.
pub fn has_module_syntax<D: ast_grep_core::Doc>(root: &ast_grep_core::Node<'_, D>) -> bool {
    root.children()
        .any(|child| is_module_declaration(&child) || redeclares_commonjs_wrapper(&child))
        || (root.text().contains("meta")
            && root
                .dfs()
                .any(|node| node.kind() == "meta_property" && node.text().starts_with("import")))
        || (root.text().contains("await") && has_top_level_await(root))
}

/// Whether a top-level statement is an `import` or `export` declaration that Node's type
/// stripping leaves in place. It erases `import type`, `export type`, and exported interfaces,
/// type aliases and `declare` declarations. `import x = require(…)` and `export =` are
/// TypeScript's CommonJS forms, which Node refuses to strip.
fn is_module_declaration<D: ast_grep_core::Doc>(statement: &ast_grep_core::Node<'_, D>) -> bool {
    match statement.kind().as_ref() {
        "import_statement" => !statement
            .children()
            .any(|child| matches!(child.kind().as_ref(), "type" | "import_require_clause")),
        "export_statement" => {
            !statement
                .children()
                .any(|child| matches!(child.kind().as_ref(), "type" | "="))
                && !statement.field("declaration").is_some_and(|declaration| {
                    matches!(
                        declaration.kind().as_ref(),
                        "interface_declaration" | "type_alias_declaration" | "ambient_declaration"
                    )
                })
        }
        _ => false,
    }
}

/// Whether `node` holds an `await` that is not inside a function or a class body. A class
/// member's computed name and decorators run where the class is defined, so they are read; its
/// body, parameters and field initializer are not. Walks an explicit stack, so a deeply nested
/// expression cannot exhaust the native stack.
fn has_top_level_await<D: ast_grep_core::Doc>(node: &ast_grep_core::Node<'_, D>) -> bool {
    let mut pending = node.children().collect::<Vec<_>>();
    while let Some(child) = pending.pop() {
        match child.kind().as_ref() {
            "await_expression" => return true,
            "for_in_statement" if child.children().any(|token| token.kind() == "await") => {
                return true;
            }
            "function_declaration"
            | "generator_function_declaration"
            | "function_expression"
            | "function"
            | "generator_function"
            | "arrow_function" => {}
            "method_definition" => pending.extend(evaluated_where_defined(&child)),
            "class_body" => {
                for member in child.children() {
                    if matches!(
                        member.kind().as_ref(),
                        "method_definition" | "field_definition" | "public_field_definition"
                    ) {
                        pending.extend(evaluated_where_defined(&member));
                    } else if member.kind() == "decorator" {
                        pending.push(member);
                    }
                }
            }
            _ => pending.extend(child.children()),
        }
    }
    false
}

/// The parts of a method or class field that run where it is defined: its name (a computed one's
/// expression) and its decorators.
fn evaluated_where_defined<'r, D: ast_grep_core::Doc>(
    member: &ast_grep_core::Node<'r, D>,
) -> Vec<ast_grep_core::Node<'r, D>> {
    member
        .field("name")
        .or_else(|| member.field("property"))
        .into_iter()
        .chain(
            member
                .children()
                .filter(|child| child.kind() == "decorator"),
        )
        .collect()
}

/// Whether a top-level statement is a `const`, `let` or `class` declaration binding a CommonJS
/// wrapper name (destructured names included). A TypeScript `abstract class` is a class once
/// types are stripped; a `declare` one is erased (`ambient_declaration`), so it binds nothing.
fn redeclares_commonjs_wrapper<D: ast_grep_core::Doc>(
    statement: &ast_grep_core::Node<'_, D>,
) -> bool {
    match statement.kind().as_ref() {
        "lexical_declaration" => statement
            .children()
            .filter(|declarator| declarator.kind() == "variable_declarator")
            .filter_map(|declarator| declarator.field("name"))
            .any(|name| binds_commonjs_wrapper(&name)),
        "class_declaration" | "abstract_class_declaration" => statement
            .field("name")
            .is_some_and(|name| COMMONJS_WRAPPER_NAMES.contains(&name.text().as_ref())),
        _ => false,
    }
}

/// Whether a binding pattern binds a CommonJS wrapper name: its identifiers in binding position,
/// not a default value's or a renamed property's key. Walks an explicit stack.
fn binds_commonjs_wrapper<D: ast_grep_core::Doc>(pattern: &ast_grep_core::Node<'_, D>) -> bool {
    let mut pending = vec![pattern.clone()];
    while let Some(pattern) = pending.pop() {
        match pattern.kind().as_ref() {
            "identifier" | "shorthand_property_identifier_pattern"
                if COMMONJS_WRAPPER_NAMES.contains(&pattern.text().as_ref()) =>
            {
                return true;
            }
            "assignment_pattern" | "object_assignment_pattern" => {
                pending.extend(pattern.field("left"));
            }
            "pair_pattern" => pending.extend(pattern.field("value")),
            "object_pattern" | "array_pattern" | "rest_pattern" => {
                pending.extend(pattern.children());
            }
            _ => {}
        }
    }
    false
}

/// The JSX runtime of an ECMA file (`file.jsxRuntime`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum JsxRuntime {
    React,
    /// Another JSX library's.
    Other,
    Unknown,
}

impl JsxRuntime {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "react" => Some(Self::React),
            "other" => Some(Self::Other),
            "unknown" => Some(Self::Unknown),
            _ => None,
        }
    }
}

/// The JSX libraries whose `h` or `createElement` a file that imports one renders its JSX with.
const JSX_FACTORY_SOURCES: [&str; 7] = [
    "@stencil/core",
    "preact",
    "vue",
    "solid-js",
    "solid-js/h",
    "hyperapp",
    "mithril",
];

/// `@jsxImportSource` packages that are React's JSX runtime or wrap it (Emotion's and Theme UI's
/// `css`/`sx` props); a subpath (`react/jsx-runtime`) counts as its package.
const REACT_JSX_IMPORT_SOURCES: [&str; 4] =
    ["react", "@emotion/react", "theme-ui", "@theme-ui/core"];
/// `@jsxImportSource` packages of JSX libraries other than React; a subpath counts as its package.
const OTHER_JSX_IMPORT_SOURCES: [&str; 9] = [
    "preact",
    "solid-js",
    "vue",
    "@stencil/core",
    "hono",
    "@builder.io/qwik",
    "inferno",
    "mithril",
    "hyperapp",
];

static JSX_IMPORT_SOURCE_PRAGMA: LazyLock<regex::Regex> = LazyLock::new(|| {
    regex::Regex::new(r"@jsxImportSource\s+(\S+)").expect("the pragma pattern compiles")
});
static JSX_PRAGMA: LazyLock<regex::Regex> =
    LazyLock::new(|| regex::Regex::new(r"@jsx\s+(\S+)").expect("the pragma pattern compiles"));

/// Whether `source` is one of `packages` or a subpath of one.
fn names_package(packages: &[&str], source: &str) -> bool {
    packages.iter().any(|package| {
        source
            .strip_prefix(package)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    })
}

/// The JSX runtime a JSX import source (a `@jsxImportSource` pragma, a `jsxImportSource`
/// compiler option) names: React or a React wrapper, another JSX library, or neither (`None`).
pub fn jsx_import_source_runtime(source: &str) -> Option<JsxRuntime> {
    if names_package(&REACT_JSX_IMPORT_SOURCES, source) {
        Some(JsxRuntime::React)
    } else if names_package(&OTHER_JSX_IMPORT_SOURCES, source) {
        Some(JsxRuntime::Other)
    } else {
        None
    }
}

/// The JSX runtime an ECMA file's own text names: a `@jsxImportSource` pragma naming React or a
/// React wrapper (React's) or another JSX library (`Other`), else a `@jsx` pragma naming `React` or
/// `React.…` (React's), each from the first comment that has one, read in the comment's text
/// without its `//`, `/*` and `*/` (Babel's `comment.value`), as eslint-plugin-react reads its
/// pragma; else a top-level static import of `h` or `createElement` from another JSX library.
/// A pragma naming anything else is no evidence either way (Emotion's `@jsx jsx` renders React), so
/// `None` where the text names no runtime, and the file's manifest decides
/// (`Manifest::jsx_runtime`).
pub fn jsx_runtime_in_source<D: ast_grep_core::Doc>(
    root: &ast_grep_core::Node<'_, D>,
) -> Option<JsxRuntime> {
    if root.text().contains("@jsx") {
        let comments = root
            .dfs()
            .filter(|node| node.kind() == "comment")
            .map(|node| {
                let text = node.text();
                let value = match text.strip_prefix("//") {
                    Some(line) => line,
                    None => text
                        .strip_prefix("/*")
                        .map_or(&*text, |block| block.strip_suffix("*/").unwrap_or(block)),
                };
                value.to_owned()
            })
            .collect::<Vec<_>>();
        let pragma = |pattern: &regex::Regex| {
            comments
                .iter()
                .find_map(|comment| Some(pattern.captures(comment)?.get(1)?.as_str().to_owned()))
        };
        if let Some(source) = pragma(&JSX_IMPORT_SOURCE_PRAGMA) {
            if let Some(runtime) = jsx_import_source_runtime(&source) {
                return Some(runtime);
            }
        } else if pragma(&JSX_PRAGMA)
            .is_some_and(|factory| factory == "React" || factory.starts_with("React."))
        {
            return Some(JsxRuntime::React);
        }
    }
    let unquoted = |text: &str| text.trim_matches(['"', '\'']).to_owned();
    root.children()
        .filter(|child| child.kind() == "import_statement")
        .any(|statement| {
            statement.field("source").is_some_and(|source| {
                JSX_FACTORY_SOURCES.contains(&unquoted(&source.text()).as_str())
            }) && statement.dfs().any(|node| {
                node.kind() == "import_specifier"
                    && node.field("name").is_some_and(|name| {
                        matches!(unquoted(&name.text()).as_str(), "h" | "createElement")
                    })
            })
        })
        .then_some(JsxRuntime::Other)
}

/// An ECMA query's `file.package`: conditions on the file's nearest `package.json`. `bin`,
/// `dependsOn`, `path`, `private` and `published` need one, so a file without one fails them,
/// `bin: false`, `private: false` and `published: false` included; `nodeVersion` reads
/// eslint-plugin-n's default range there.
#[derive(Debug)]
pub struct PackageCondition {
    /// Whether the file is one of the manifest's `bin` targets (`Manifest::is_bin`).
    pub bin: Option<bool>,
    /// The range the file's configured Node range must, or must not, be a subset of.
    pub node_version: Option<NodeVersionCondition>,
    /// Names one of which the manifest must list as a dependency of any kind.
    pub depends_on: Option<Vec<String>>,
    /// Over the file's path relative to the manifest's folder.
    pub path: Option<TextCondition>,
    /// Whether the file is in its Next app's server module graph (`Manifest::in_server_graph`).
    pub server_graph: Option<bool>,
    /// Whether the manifest's `private` is `true` (`Manifest::is_private`).
    pub private: Option<bool>,
    /// Whether npm publishes the file (`Manifest::publishes`).
    pub published: Option<bool>,
}

/// A file's project manifest, as a `package` file condition reads it: the nearest one its language's project
/// model found for the file (ECMA's `package.json`, `package_manifest::Manifest`), which that language's crate
/// implements this for. A file without one is read through the registered `no_manifest` where a condition
/// still holds of it (`nodeVersion`: the configured default).
pub trait ProjectManifest: std::fmt::Debug + Send + Sync + 'static {
    /// The manifest as its own type, for its language's crate.
    fn as_any(&self) -> &dyn std::any::Any;
    /// Whether `other` is the same manifest (a resident file follows a derived one while its own equals it).
    fn same(&self, other: &dyn ProjectManifest) -> bool;
    /// Its content's digest: what a stored result of its file is keyed by.
    fn digest(&self) -> &[u8; 32];
    /// Its `type` (an ECMA file's module system, `SourceType::by_package_type`).
    fn package_type(&self) -> PackageType {
        PackageType::Unset
    }
    /// The JSX runtime its dependencies imply.
    fn jsx_runtime(&self) -> JsxRuntime {
        JsxRuntime::Unknown
    }
    /// Whether the manifest lists `path` as a bin.
    fn is_bin(&self, path: &str) -> bool;
    /// Whether the manifest's configured Node range is a subset of `range`.
    fn node_range_is_subset_of(&self, range: &Range) -> bool;
    /// Whether the manifest lists one of `names` as a dependency of any kind.
    fn depends_on(&self, names: &[String]) -> bool {
        let _ = names;
        false
    }
    /// `path` relative to the manifest's folder.
    fn relative_path<'p>(&self, path: &'p str) -> Option<&'p str> {
        let _ = path;
        None
    }
    /// Whether `path` is in its app's server module graph, where that is known.
    fn in_server_graph(&self, path: &str) -> Option<bool> {
        let _ = path;
        None
    }
    /// Whether the manifest is private.
    fn is_private(&self) -> bool {
        false
    }
    /// Whether the package publishes `path`, where that is known.
    fn publishes(&self, path: &str) -> Option<bool> {
        let _ = path;
        None
    }
}

/// A file's manifest, as the workspace holds it.
pub type FileManifest = std::sync::Arc<dyn ProjectManifest>;

/// Reads a request file's `package` (at `at`), as the language whose project model has manifests registers it.
pub(crate) type ManifestReader = fn(&serde_json::Value, &str) -> napi::Result<FileManifest>;

static MANIFEST_READER: std::sync::OnceLock<ManifestReader> = std::sync::OnceLock::new();

/// The engine's manifest reader; the first call holds.
pub fn set_manifest_reader(reader: ManifestReader) {
    let _ = MANIFEST_READER.set(reader);
}

/// A request file's `package` at `at`, read by the registered reader; refused where none is registered.
pub fn read_manifest(value: &serde_json::Value, at: &str) -> napi::Result<FileManifest> {
    match MANIFEST_READER.get() {
        Some(read) => read(value, at),
        None => Err(super::json::invalid(format!(
            "{at}/package is read by no language this build has"
        ))),
    }
}

/// Serde's reading of a request file's `package` (`read_manifest`).
pub fn deserialize_manifest<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<Option<FileManifest>, D::Error> {
    let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
    read_manifest(&value, "files")
        .map(Some)
        .map_err(|error| serde::de::Error::custom(error.reason))
}

/// Two manifests are equal where they are the same (`ProjectManifest::same`).
impl PartialEq for dyn ProjectManifest {
    fn eq(&self, other: &Self) -> bool {
        self.same(other)
    }
}

static NO_MANIFEST: std::sync::OnceLock<&'static dyn ProjectManifest> = std::sync::OnceLock::new();

/// What a file without a manifest answers (registered by the language whose project model has manifests; the
/// first call holds).
pub fn set_no_manifest(manifest: &'static dyn ProjectManifest) {
    let _ = NO_MANIFEST.set(manifest);
}

/// `nodeVersion`: the file's configured Node range is (`subsetOf`) or is not (`notSubsetOf`) a
/// subset of `range`, node-semver's `subset`.
#[derive(Debug)]
pub struct NodeVersionCondition {
    pub range: Range,
    pub subset: bool,
}

impl PackageCondition {
    fn holds(&self, path: &str, manifest: Option<&dyn ProjectManifest>) -> bool {
        self.bin
            .is_none_or(|bin| manifest.is_some_and(|manifest| manifest.is_bin(path) == bin))
            && self.node_version.as_ref().is_none_or(|condition| {
                manifest
                    .or_else(|| NO_MANIFEST.get().copied())
                    .is_some_and(|manifest| manifest.node_range_is_subset_of(&condition.range))
                    == condition.subset
            })
            && self
                .depends_on
                .as_ref()
                .is_none_or(|names| manifest.is_some_and(|manifest| manifest.depends_on(names)))
            && self.path.as_ref().is_none_or(|condition| {
                manifest
                    .and_then(|manifest| manifest.relative_path(path))
                    .is_some_and(|relative| condition.holds(relative))
            })
            && self.server_graph.is_none_or(|member| {
                manifest.and_then(|manifest| manifest.in_server_graph(path)) == Some(member)
            })
            && self.private.is_none_or(|private| {
                manifest.is_some_and(|manifest| manifest.is_private() == private)
            })
            && self.published.is_none_or(|published| {
                manifest.and_then(|manifest| manifest.publishes(path)) == Some(published)
            })
    }
}

/// An ast query's `file` condition: every key set must hold, or the query does not apply to the
/// file.
#[derive(Debug)]
pub struct FileCondition {
    /// Over the path the host sends.
    pub path: Option<TextCondition>,
    /// TypeScript: whether the path names a declaration file.
    pub declaration: Option<bool>,
    /// Python: over the dotted module path.
    pub module: Option<TextCondition>,
    /// Python: over the module path's last segment.
    pub module_name: Option<TextCondition>,
    /// Python: over the first segment, only in a package.
    pub package: Option<TextCondition>,
    /// Python: whether the host supplied a module path.
    pub in_package: Option<bool>,
    /// TypeScript: the file's nearest `package.json` (`file.package`).
    pub manifest: Option<PackageCondition>,
    /// TypeScript: the JSX runtimes the file's may be one of. Its text can decide it, so it is
    /// checked once the file is read (`run_clause`), not by `holds`.
    pub jsx_runtime: Option<Vec<JsxRuntime>>,
    /// Whether the file's text opens with a byte order mark (U+FEFF), which every grammar reads as
    /// whitespace before the program, so no node's text holds it.
    pub byte_order_mark: Option<bool>,
}

/// A text condition: `regex` (unanchored, as ast-grep's) must match, `notRegex` must not.
#[derive(Debug)]
pub struct TextCondition {
    pub regex: Option<regex::Regex>,
    pub not_regex: Option<regex::Regex>,
}

impl TextCondition {
    pub fn holds(&self, text: &str) -> bool {
        self.regex.as_ref().is_none_or(|regex| regex.is_match(text))
            && self
                .not_regex
                .as_ref()
                .is_none_or(|regex| !regex.is_match(text))
    }
}

impl FileCondition {
    /// Whether a file at `path` with this module path, nearest `package.json` and text (`source`)
    /// satisfies the condition, `jsx_runtime` aside. A module path's text condition needs a module
    /// path (`package` one in a package), `notRegex` too.
    pub fn holds(
        &self,
        path: &str,
        module: Option<&ModulePath>,
        manifest: Option<&dyn ProjectManifest>,
        source: &str,
    ) -> bool {
        self.path
            .as_ref()
            .is_none_or(|condition| condition.holds(path))
            && self
                .declaration
                .is_none_or(|declaration| is_declaration_file(path) == declaration)
            && self.module.as_ref().is_none_or(|condition| {
                module.is_some_and(|module| condition.holds(&module.text()))
            })
            && self
                .module_name
                .as_ref()
                .is_none_or(|condition| module.is_some_and(|module| condition.holds(module.last())))
            && self.package.as_ref().is_none_or(|condition| {
                module.is_some_and(|module| module.in_package() && condition.holds(module.first()))
            })
            && self
                .in_package
                .is_none_or(|in_package| module.is_some_and(ModulePath::in_package) == in_package)
            && self
                .manifest
                .as_ref()
                .is_none_or(|condition| condition.holds(path, manifest))
            && self
                .byte_order_mark
                .is_none_or(|mark| source.starts_with('\u{feff}') == mark)
    }
}

/// typescript-eslint 8.70.1's declaration-file predicate.
pub fn is_declaration_file(path: &str) -> bool {
    let path = path.to_lowercase();
    [".d.ts", ".d.mts", ".d.cts"]
        .iter()
        .any(|extension| path.ends_with(extension))
        || (path.ends_with(".ts") && path.find(".d.").is_some_and(|at| at + 6 <= path.len()))
}

/// Ruff's source-type predicate for Python stub files.
pub fn is_stub_file(path: &str) -> bool {
    std::path::Path::new(path)
        .extension()
        .is_some_and(|extension| extension == "pyi")
}

/// Native symbol ids of every named kind called one of `names`: the dialect's catalog looked up once, not once a
/// kind (`GrammarDialect::kinds` finds the grammar in a map).
pub fn kind_ids(language: GrammarDialect, names: &[&str]) -> std::collections::BTreeSet<u16> {
    let kinds = language.kinds();
    (0..kinds.kind_count() as u16)
        .filter(|&id| {
            kinds.kind_is_named(id)
                && kinds
                    .kind_name(id)
                    .is_some_and(|name| names.contains(&name))
        })
        .collect()
}

#[cfg(test)]
pub mod tests {
    use super::*;

    #[test]
    fn every_dialect_round_trips_its_label_suffixes_and_tape_tag() {
        for dialect in DIALECTS {
            assert_eq!(dialect_by_label(dialect.label), Some(dialect.lang));
            assert_eq!(from_tape_tag(dialect.tape_tag), Some(dialect.lang));
            for suffix in dialect.suffixes {
                assert_eq!(label_of_path(&format!("a/b{suffix}")), Some(dialect.label));
            }
        }
        let mut tags = DIALECTS
            .iter()
            .map(|dialect| dialect.tape_tag)
            .chain(TEST_TAPE_TAGS.iter().map(|(_, tag)| *tag))
            .collect::<Vec<_>>();
        tags.sort_unstable();
        tags.dedup();
        assert_eq!(tags.len(), DIALECTS.len() + TEST_TAPE_TAGS.len());
    }

    #[test]
    fn every_code_rule_dialect_is_a_file_dialect_of_its_family() {
        for language in CodeRuleLanguage::ALL {
            assert_eq!(CodeRuleLanguage::parse(language.name()), Some(language));
            for &lang in language.dialects() {
                assert!(label(lang).is_some(), "{lang:?}");
                assert_eq!(Family::of(lang), language.family());
            }
        }
    }

    #[test]
    fn a_planned_language_is_not_supported_yet_and_an_unknown_one_is_invalid() {
        let unknown = || napi::Error::new(napi::Status::InvalidArg, "unknown".to_owned());
        for planned in PLANNED_LANGUAGES {
            assert!(CodeRuleLanguage::parse(planned).is_none(), "{planned}");
            let error = CodeRuleLanguage::read(planned, "/language", unknown).unwrap_err();
            assert_eq!(
                error.reason,
                format!("language-not-supported: /language: `{planned}` is not supported yet")
            );
        }
        assert_eq!(TEST_PLANNED_LANGUAGES, ["exemplar"]);
        assert!(PLANNED_LANGUAGES.contains(&"exemplar"));
        assert_eq!(
            CodeRuleLanguage::read("exemplar", "/language", unknown)
                .unwrap_err()
                .reason,
            "language-not-supported: /language: `exemplar` is not supported yet"
        );
        assert_eq!(
            CodeRuleLanguage::read("ruby", "/language", unknown)
                .unwrap_err()
                .reason,
            "unknown"
        );
        assert_eq!(
            CodeRuleLanguage::read("php", "/language", unknown).unwrap(),
            CodeRuleLanguage::Php
        );
    }

    #[test]
    fn the_source_registry_version_hashes_the_suffix_facts_this_build_supplies() {
        use sha2::{Digest, Sha256};
        let rows: Vec<_> = source_grammar_suffixes().collect();
        let version = Sha256::digest(serde_json::to_vec(&rows).unwrap());
        assert_eq!(
            SOURCE_GRAMMAR_REGISTRY,
            rerail_observe::content_store::observe::hex(&version.into())
        );
    }

    /// The host reads the registry through `src/engine/code-rule/code-rule-language-registry.generated.ts`, which a script
    /// generates; the engine reads it through `build.rs`. Both must read the same registry.
    #[test]
    fn the_host_registry_module_matches_the_engine_tables() {
        let module = include_str!(
            "../../../../../src/engine/code-rule/code-rule-language-registry.generated.ts"
        );
        let start = module.find("/* registry */").expect("registry start") + 14;
        let end = module.find("/* end registry */").expect("registry end");
        let entries: Vec<serde_json::Value> =
            serde_json::from_str(&module[start..end]).expect("registry JSON");
        let text = |value: &serde_json::Value| value.as_str().expect("string").to_owned();
        let supported = entries
            .iter()
            .filter(|entry| entry["status"] == "supported")
            .collect::<Vec<_>>();
        let planned = entries
            .iter()
            .filter(|entry| entry["status"] == "planned")
            .map(|entry| text(&entry["id"]))
            .collect::<Vec<_>>();
        // Tests also plan the languages only tests see; the host module lists the registry's own.
        assert_eq!(
            PLANNED_LANGUAGES
                .iter()
                .filter(|id| !TEST_PLANNED_LANGUAGES.contains(id))
                .copied()
                .collect::<Vec<_>>(),
            planned
        );
        assert_eq!(
            supported
                .iter()
                .map(|entry| text(&entry["id"]))
                .collect::<Vec<_>>(),
            CodeRuleLanguage::ALL.map(CodeRuleLanguage::name)
        );
        let rows = supported
            .iter()
            .flat_map(|entry| entry["dialects"].as_array().expect("dialects"))
            .map(|dialect| {
                let suffixes = dialect["suffixes"]
                    .as_array()
                    .expect("suffixes")
                    .iter()
                    .map(text)
                    .collect::<Vec<_>>();
                (
                    text(&dialect["label"]),
                    suffixes,
                    dialect["tapeTag"].as_u64(),
                )
            })
            .collect::<Vec<_>>();
        let native = DIALECTS
            .iter()
            .map(|dialect| {
                let suffixes = dialect.suffixes.iter().map(|s| (*s).to_owned()).collect();
                (
                    dialect.label.to_owned(),
                    suffixes,
                    Some(u64::from(dialect.tape_tag)),
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(rows, native);
        let semantics = [
            ("scope", Semantic::Scope),
            ("value", Semantic::Value),
            ("arguments", Semantic::Arguments),
            ("calls", Semantic::Calls),
            ("formatArgs", Semantic::FormatArgs),
        ];
        // Every kind's `suppress` key is its registry name.
        let suppressions = Suppression::all().iter().map(|&kind| (kind.key(), kind));
        for (entry, language) in supported.iter().zip(CodeRuleLanguage::ALL) {
            let runs_on = entry["runsOn"].as_array().map_or_else(
                || {
                    entry["dialects"]
                        .as_array()
                        .expect("dialects")
                        .iter()
                        .map(|dialect| text(&dialect["label"]))
                        .collect::<Vec<_>>()
                },
                |labels| labels.iter().map(text).collect(),
            );
            let dialects = language
                .dialects()
                .iter()
                .map(|&lang| label(lang).expect("label").to_owned())
                .collect::<Vec<_>>();
            assert_eq!(runs_on, dialects, "{language:?}");
            let capabilities = entry["capabilities"].as_object().expect("capabilities");
            assert_eq!(capabilities.len(), semantics.len(), "{language:?}");
            for (name, semantic) in semantics {
                let support = match language.capability(semantic) {
                    Support::Supported => "supported",
                    Support::Refused => "refused",
                    Support::NotSupportedYet => "not-supported-yet",
                };
                assert_eq!(capabilities[name], support, "{language:?} {name}");
            }
            let listed = entry["suppressions"]
                .as_array()
                .expect("suppressions")
                .iter()
                .map(text)
                .collect::<Vec<_>>();
            for (name, suppression) in suppressions.clone() {
                assert_eq!(
                    language.family().honours(suppression),
                    listed.iter().any(|listed| listed == name),
                    "{language:?} {name}"
                );
            }
        }
    }

    #[test]
    fn every_dialect_grammar_fits_the_tape() {
        for dialect in DIALECTS {
            assert!(
                crate::code_rule_dsl::tape::Grammar::new(dialect.lang).is_ok(),
                "{:?}",
                dialect.lang
            );
        }
    }

    /// TypeScript parses a postfix `!` inside the member access chain, so it asserts its operand,
    /// never a binary, unary or argumentless `new` expression before it (the vendored grammar's
    /// patch, `grammars/tree-sitter-typescript/PATCHES.md`; tree-sitter-typescript#299).
    #[test]
    fn non_null_assertion_binds_to_its_operand() {
        let source = "a - b!;\nif (n < x!.y) {}\nc && n < q!.end;\n-u!;\nnew A!();\n\
                      new B()!.c;\nd!!.e;\n";
        let expected = [
            ("b!", "binary_expression"),
            ("x!", "member_expression"),
            ("q!", "member_expression"),
            ("u!", "unary_expression"),
            ("A!", "new_expression"),
            ("new B()!", "member_expression"),
            ("d!!", "member_expression"),
            ("d!", "non_null_expression"),
        ];
        for dialect in [GrammarDialect::TypeScript, GrammarDialect::Tsx] {
            let root = dialect.ast_grep(source);
            assert!(!root.root().get_inner_node().has_error(), "{dialect:?}");
            let assertions = root
                .root()
                .dfs()
                .filter(|node| node.kind() == "non_null_expression")
                .map(|node| {
                    let parent = node.parent().expect("an assertion has a parent");
                    (node.text().into_owned(), parent.kind().into_owned())
                })
                .collect::<Vec<_>>();
            let expected = expected
                .iter()
                .map(|&(text, parent)| (text.to_owned(), parent.to_owned()))
                .collect::<Vec<_>>();
            assert_eq!(assertions, expected, "{dialect:?}");
        }
    }

    /// TypeScript parses type arguments after a member expression only, so a prefix or binary
    /// operator before a generic call or an instantiation applies to it, never becomes part of its
    /// callee; where comparisons could also read the input, a generic call is read before `(`
    /// (Patch 2 in `grammars/tree-sitter-typescript/PATCHES.md`).
    #[test]
    fn type_arguments_follow_a_primary_expression() {
        let source = "!q<H>('x');\nawait f<T>();\n-b<T>(c);\ntypeof d<T>(c);\nvoid e<T>(c);\n\
                      a + g<T>(c);\nx = a < b > (c);\ny = a < b || c > (d);\n!h.i<T>(c)!.j;\n\
                      k + l<T>;\n";
        let expected = [
            ("q<H>('x')", "unary_expression"),
            ("f<T>()", "await_expression"),
            ("b<T>(c)", "unary_expression"),
            ("d<T>(c)", "unary_expression"),
            ("e<T>(c)", "unary_expression"),
            ("g<T>(c)", "binary_expression"),
            ("a < b > (c)", "assignment_expression"),
            ("h.i<T>(c)", "non_null_expression"),
            ("l<T>", "binary_expression"),
        ];
        for dialect in [GrammarDialect::TypeScript, GrammarDialect::Tsx] {
            let root = dialect.ast_grep(source);
            assert!(!root.root().get_inner_node().has_error(), "{dialect:?}");
            let generic = root
                .root()
                .dfs()
                .filter(|node| {
                    node.kind() == "instantiation_expression"
                        || (node.kind() == "call_expression"
                            && node.field("type_arguments").is_some())
                })
                .map(|node| {
                    let parent = node.parent().expect("an expression has a parent");
                    (node.text().into_owned(), parent.kind().into_owned())
                })
                .collect::<Vec<_>>();
            let expected = expected
                .iter()
                .map(|&(text, parent)| (text.to_owned(), parent.to_owned()))
                .collect::<Vec<_>>();
            assert_eq!(generic, expected, "{dialect:?}");
        }
    }

    /// A bare `&` in a JSX attribute string is text, as TypeScript reads it; only a complete
    /// character reference such as `&amp;` is an `html_character_reference` (Patch 3 in
    /// `grammars/tree-sitter-typescript/PATCHES.md`). JSX parses only in the TSX dialect.
    #[test]
    fn a_bare_ampersand_in_a_jsx_string_is_text() {
        let source = "<img src=\"/a?w=8&h=8\" />;\n\
                      <script src=\"https://example.com/a.js?a=1&b=2\" />;\n\
                      <a href=\"https://fonts.googleapis.com/css2?family=Inter&display=swap\" />;\n\
                      <a title='Q&' alt=\"x&#;y\" />;\n\
                      <img src=\"a&amp;b&#38;c&#x26;\" />;\n";
        let root = GrammarDialect::Tsx.ast_grep(source);
        assert!(!root.root().get_inner_node().has_error());
        let strings = root
            .root()
            .dfs()
            .filter(|node| node.kind() == "string")
            .map(|node| {
                node.named()
                    .map(|child| format!("{}:{}", child.kind(), child.text()))
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect::<Vec<_>>();
        assert_eq!(
            strings,
            [
                "string_fragment:/a?w=8 string_fragment:& string_fragment:h=8",
                "string_fragment:https://example.com/a.js?a=1 string_fragment:& string_fragment:b=2",
                "string_fragment:https://fonts.googleapis.com/css2?family=Inter \
                 string_fragment:& string_fragment:display=swap",
                "string_fragment:Q string_fragment:&",
                "string_fragment:x string_fragment:& string_fragment:#;y",
                "string_fragment:a html_character_reference:&amp; string_fragment:b \
                 html_character_reference:&#38; string_fragment:c html_character_reference:&#x26;",
            ]
        );
    }

    /// A type parameter may carry the variance annotations `in`, `out` or `in out`, after `const`,
    /// and `out` alone still names a parameter (Patch 4 in `grammars/tree-sitter-typescript/PATCHES.md`).
    #[test]
    fn variance_annotations_parse() {
        let source = "interface A<in T> {}\ntype B<out T> = T;\nclass C<in out T> {}\n\
                      class D<const in T> {}\ntype F<out T> = () => T;\ntype G<out> = out;\n\
                      function f<out>(x: out) {}\ntype H<in out> = out;\n";
        for dialect in [GrammarDialect::TypeScript, GrammarDialect::Tsx] {
            let root = dialect.ast_grep(source);
            assert!(!root.root().get_inner_node().has_error(), "{dialect:?}");
            let names = root
                .root()
                .dfs()
                .filter(|node| node.kind() == "type_parameter")
                .map(|node| {
                    let name = node.field("name").expect("a type parameter has a name");
                    format!("{}:{}", name.kind(), name.text())
                })
                .collect::<Vec<_>>();
            assert_eq!(
                names,
                [
                    "type_identifier:T",
                    "type_identifier:T",
                    "type_identifier:T",
                    "type_identifier:T",
                    "type_identifier:T",
                    "type_identifier:out",
                    "type_identifier:out",
                    "type_identifier:out",
                ],
                "{dialect:?}"
            );
            // TS1029: `in` must precede `out`.
            let reversed = dialect.ast_grep("interface X<out in T> {}");
            assert!(reversed.root().get_inner_node().has_error(), "{dialect:?}");
        }
    }

    /// A function type's parameter may be named by a type keyword, as TypeScript reads
    /// `(any) => void`; `(string)` alone stays a parenthesized type, and `void` and `null`, which
    /// cannot name a parameter, stay errors (Patch 5 in `grammars/tree-sitter-typescript/PATCHES.md`).
    #[test]
    fn keyword_named_function_type_parameters_parse() {
        // The first parameter's function and parameter kinds, with its pattern's kind and text.
        let first_parameter = |dialect: GrammarDialect, source: &str| {
            let root = dialect.ast_grep(source);
            assert!(
                !root.root().get_inner_node().has_error(),
                "{dialect:?}: {source}"
            );
            let parameters = root
                .root()
                .dfs()
                .find(|node| node.kind() == "formal_parameters")
                .unwrap_or_else(|| panic!("{dialect:?}: {source} has parameters"));
            let function = parameters.parent().expect("parameters have a parent");
            let parameter = parameters
                .first_named()
                .unwrap_or_else(|| panic!("{dialect:?}: {source} has a parameter"));
            let pattern = parameter
                .field("pattern")
                .expect("a parameter has a pattern");
            format!(
                "{} {} {}:{}",
                function.kind(),
                parameter.kind(),
                pattern.kind(),
                pattern.text()
            )
        };
        let keywords = [
            "any", "unknown", "number", "string", "boolean", "never", "object", "symbol", "bigint",
        ];
        for dialect in [GrammarDialect::TypeScript, GrammarDialect::Tsx] {
            for keyword in keywords {
                assert_eq!(
                    first_parameter(dialect, &format!("type T = ({keyword}) => void;")),
                    format!("function_type required_parameter identifier:{keyword}"),
                    "{dialect:?}"
                );
            }
            // As the value side's `(undefined) => 1` reads it.
            assert_eq!(
                first_parameter(dialect, "type T = (undefined) => void;"),
                "function_type required_parameter undefined:undefined",
                "{dialect:?}"
            );
            for (source, expected) in [
                (
                    "let r: Record<number, (any) => void>;",
                    "function_type required_parameter identifier:any",
                ),
                (
                    "type T = (unknown, x) => void;",
                    "function_type required_parameter identifier:unknown",
                ),
                (
                    "type T = (never, x) => void;",
                    "function_type required_parameter identifier:never",
                ),
                (
                    "interface I { n: (string) => void }",
                    "function_type required_parameter identifier:string",
                ),
                (
                    "type T = (foo) => void;",
                    "function_type required_parameter identifier:foo",
                ),
                (
                    "type T = (any, x) => void;",
                    "function_type required_parameter identifier:any",
                ),
                (
                    "type T = (any?) => void;",
                    "function_type optional_parameter identifier:any",
                ),
                (
                    "type T = (a: any) => void;",
                    "function_type required_parameter identifier:a",
                ),
                (
                    "const f = (any) => 1;",
                    "arrow_function required_parameter identifier:any",
                ),
                (
                    "type T = new (any) => X;",
                    "constructor_type required_parameter identifier:any",
                ),
            ] {
                assert_eq!(first_parameter(dialect, source), expected, "{dialect:?}");
            }
            let parenthesized = dialect.ast_grep("type T = (string);");
            let value = parenthesized
                .root()
                .dfs()
                .find(|node| node.kind() == "type_alias_declaration")
                .and_then(|node| node.field("value"))
                .expect("an alias has a value");
            assert_eq!(value.kind(), "parenthesized_type", "{dialect:?}");
            assert_eq!(
                value
                    .child(1)
                    .map(|child| child.kind().into_owned())
                    .as_deref(),
                Some("predefined_type"),
                "{dialect:?}"
            );
            for source in ["type T = (void) => void;", "type T = (null) => void;"] {
                let root = dialect.ast_grep(source);
                assert!(
                    root.root().get_inner_node().has_error(),
                    "{dialect:?}: {source}"
                );
            }
        }
    }

    /// After a type, a member named `in` or `instanceof` on the next line ends the member before it,
    /// as one named by an identifier that starts with `in` (`in_point`, `in2`) now does everywhere,
    /// while `a⏎instanceof B` stays one binary expression (Patch 6 in
    /// `grammars/tree-sitter-typescript/PATCHES.md`).
    #[test]
    fn members_named_in_or_instanceof_after_a_newline_parse() {
        let source = "type O = {\n  a: typeof b\n  instanceof: typeof c\n  in?: string\n};\n\
                      interface I {\n  a: number\n  in: string\n  in_point: number\n  in2: number\n  \
                      in$x: number\n  instanceof_x: number\n  instanceof?(): void\n}\n\
                      class C {\n  a: number\n  in: string\n}\n";
        for dialect in [GrammarDialect::TypeScript, GrammarDialect::Tsx] {
            let root = dialect.ast_grep(source);
            assert!(!root.root().get_inner_node().has_error(), "{dialect:?}");
            let members = root
                .root()
                .dfs()
                .filter(|node| {
                    matches!(
                        node.kind().as_ref(),
                        "property_signature" | "method_signature" | "public_field_definition"
                    )
                })
                .map(|node| {
                    node.field("name")
                        .expect("a member has a name")
                        .text()
                        .into_owned()
                })
                .collect::<Vec<_>>();
            assert_eq!(
                members,
                [
                    "a",
                    "instanceof",
                    "in",
                    "a",
                    "in",
                    "in_point",
                    "in2",
                    "in$x",
                    "instanceof_x",
                    "instanceof",
                    "a",
                    "in",
                ],
                "{dialect:?}"
            );
            for expression in ["a\ninstanceof B", "a\ninstanceof (B)", "a\nin b"] {
                let root = dialect.ast_grep(format!("{expression};\n"));
                assert!(!root.root().get_inner_node().has_error(), "{dialect:?}");
                let binaries = root
                    .root()
                    .dfs()
                    .filter(|node| node.kind() == "binary_expression")
                    .map(|node| node.text().into_owned())
                    .collect::<Vec<_>>();
                assert_eq!(binaries, [expression], "{dialect:?}");
            }
            // TypeScript reads `b in` as the start of a binary expression here.
            let initialized = dialect.ast_grep("class C {\n  a = b\n  in: number\n}\n");
            assert!(
                initialized.root().get_inner_node().has_error(),
                "{dialect:?}"
            );
        }
    }

    /// A bare `&` in JSX text is text, as TypeScript reads it; only a complete character
    /// reference such as `&amp;` is an `html_character_reference` (Patch 7 in
    /// `grammars/tree-sitter-typescript/PATCHES.md`). JSX parses only in the TSX dialect.
    #[test]
    fn a_bare_ampersand_in_jsx_text_is_text() {
        let source = "<span>Help & Support</span>;\n<h2>{a} & {b}</h2>;\n\
                      <p>a &amp; b &#38; c &#x26;</p>;\n<p>&</p>;\n<p>a&b</p>;\n<p>&nbsp</p>;\n\
                      <p>a &b; c &#; d &#x; e</p>;\n";
        let root = GrammarDialect::Tsx.ast_grep(source);
        assert!(!root.root().get_inner_node().has_error());
        let children = root
            .root()
            .dfs()
            .filter(|node| node.kind() == "jsx_element")
            .map(|node| {
                node.children()
                    .filter(|child| {
                        !matches!(
                            child.kind().as_ref(),
                            "jsx_opening_element" | "jsx_closing_element"
                        )
                    })
                    .map(|child| format!("{}:{}", child.kind(), child.text()))
                    .collect::<Vec<_>>()
                    .join(" | ")
            })
            .collect::<Vec<_>>();
        assert_eq!(
            children,
            [
                "jsx_text:Help & Support",
                "jsx_expression:{a} | jsx_text: &  | jsx_expression:{b}",
                "jsx_text:a  | html_character_reference:&amp; | jsx_text: b  | \
                 html_character_reference:&#38; | jsx_text: c  | html_character_reference:&#x26;",
                "jsx_text:&",
                "jsx_text:a&b",
                "jsx_text:&nbsp",
                "jsx_text:a  | html_character_reference:&b; | jsx_text: c &#; d &#x; e",
            ]
        );
    }

    /// The JavaScript dialect's tree of `source`, which must parse without an error or a missing
    /// token (`grammars/tree-sitter-javascript/PATCHES.md`).
    fn javascript(source: &str) -> ast_grep_core::AstGrep<StrDoc<GrammarDialect>> {
        let root = GrammarDialect::JavaScript.ast_grep(source);
        let tree = root.root().get_inner_node();
        assert!(!tree.has_error(), "{source}\n{}", tree.to_sexp());
        root
    }

    /// The text of each named child of every node of kind `kind`.
    fn named_children_text(
        root: &ast_grep_core::AstGrep<StrDoc<GrammarDialect>>,
        kind: &str,
    ) -> Vec<String> {
        root.root()
            .dfs()
            .filter(|node| node.kind() == kind)
            .flat_map(|node| node.children().collect::<Vec<_>>())
            .filter(|child| child.is_named())
            .map(|child| child.text().into_owned())
            .collect()
    }

    /// A bare `&` in a JSX attribute string of a `.js` file is text; only a complete character
    /// reference is an `html_character_reference` (Patch 1 in
    /// `grammars/tree-sitter-javascript/PATCHES.md`, as TSX's Patch 3).
    #[test]
    fn a_bare_ampersand_in_a_javascript_jsx_string_is_text() {
        let root = javascript(
            "<a href=\"https://fonts.googleapis.com/css2?family=Krona+One&display=swap\" />;\n\
             <img src='/a?w=8&h=8' title=\"Q&\" alt=\"a&amp;b\" />;\n",
        );
        let strings = root
            .root()
            .dfs()
            .filter(|node| node.kind() == "string")
            .map(|node| {
                node.named()
                    .map(|child| format!("{}:{}", child.kind(), child.text()))
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect::<Vec<_>>();
        assert_eq!(
            strings,
            [
                "string_fragment:https://fonts.googleapis.com/css2?family=Krona+One \
                 string_fragment:& string_fragment:display=swap",
                "string_fragment:/a?w=8 string_fragment:& string_fragment:h=8",
                "string_fragment:Q string_fragment:&",
                "string_fragment:a html_character_reference:&amp; string_fragment:b",
            ]
        );
    }

    /// A bare `&` in the JSX text of a `.js` file is text; `&amp;` stays a reference (Patch 2 in
    /// `grammars/tree-sitter-javascript/PATCHES.md`).
    #[test]
    fn a_bare_ampersand_in_javascript_jsx_text_is_text() {
        let root = javascript(
            "<span>Help & Support</span>;\n<h2>{a} & {b}</h2>;\n<p>a &amp; b &#; c</p>;\n",
        );
        let children = root
            .root()
            .dfs()
            .filter(|node| node.kind() == "jsx_element")
            .map(|node| {
                node.children()
                    .filter(|child| {
                        !matches!(
                            child.kind().as_ref(),
                            "jsx_opening_element" | "jsx_closing_element"
                        )
                    })
                    .map(|child| format!("{}:{}", child.kind(), child.text()))
                    .collect::<Vec<_>>()
                    .join(" | ")
            })
            .collect::<Vec<_>>();
        assert_eq!(
            children,
            [
                "jsx_text:Help & Support",
                "jsx_expression:{a} | jsx_text: &  | jsx_expression:{b}",
                "jsx_text:a  | html_character_reference:&amp; | jsx_text: b &#; c",
            ]
        );
    }

    /// A re-export takes import attributes, as an import does (Patch 3 in
    /// `grammars/tree-sitter-javascript/PATCHES.md`).
    #[test]
    fn javascript_re_exports_take_import_attributes() {
        let root = javascript(
            "export { default as x } from './x.json' with { type: 'json' };\n\
             export * from 'y' with { type: 'json' }\n\
             export * as z from 'z' with { type: 'json' };\n",
        );
        assert_eq!(
            named_children_text(&root, "export_statement")
                .into_iter()
                .filter(|text| text.starts_with("with"))
                .collect::<Vec<_>>(),
            ["with { type: 'json' }"; 3]
        );
    }

    /// A `{` that starts a statement or an arrow function's body opens a block holding a labeled
    /// statement, never an object, as ECMAScript reads it; elsewhere it is an object (Patch 4 in
    /// `grammars/tree-sitter-javascript/PATCHES.md`).
    #[test]
    fn a_brace_at_javascript_statement_start_opens_a_block() {
        let root = javascript(
            "if (foo) { bar: 'baz' }\nf = () => { bar: 1 };\n{ bar: 1 }\n\
             g = () => ({ bar: 1 });\nx = { bar: 1 };\n",
        );
        let braces = root
            .root()
            .dfs()
            .filter(|node| matches!(node.kind().as_ref(), "statement_block" | "object"))
            .map(|node| format!("{}:{}", node.kind(), node.text()))
            .collect::<Vec<_>>();
        assert_eq!(
            braces,
            [
                "statement_block:{ bar: 'baz' }",
                "statement_block:{ bar: 1 }",
                "statement_block:{ bar: 1 }",
                "object:{ bar: 1 }",
                "object:{ bar: 1 }",
            ]
        );
    }

    /// `using` and `await using` declarations head a `for` statement, as `const` does (Patch 5 in
    /// `grammars/tree-sitter-javascript/PATCHES.md`).
    #[test]
    fn using_declarations_head_a_javascript_for_statement() {
        let root = javascript(
            "for (await using r = getResource(); ;) {}\nfor (using s = f(); i < 1; i++) {}\n",
        );
        let initializers = root
            .root()
            .dfs()
            .filter_map(|node| node.field("initializer"))
            .map(|node| format!("{}:{}", node.kind(), node.text()))
            .collect::<Vec<_>>();
        assert_eq!(
            initializers,
            [
                "using_declaration:await using r = getResource();",
                "using_declaration:using s = f();",
            ]
        );
    }

    /// `static`, `get` and `set` before a name on the next line are the method's own tokens, as
    /// ECMAScript and TypeScript read a class member: `static get⏎a(){}` is a static getter `a`
    /// (Patch 16 in `grammars/tree-sitter-javascript/PATCHES.md`, Patch 28 in
    /// `grammars/tree-sitter-typescript/PATCHES.md`).
    #[test]
    fn a_name_after_a_line_break_follows_static_get_and_set() {
        let source = "class A { static set a(foo){} b(){} static get \n a(){}\n}\n\
                      class B { static\nget\nb(){} get\nc(){} static get = 1; static get\n= 2; static async\n d(){} }\n";
        for dialect in [
            GrammarDialect::JavaScript,
            GrammarDialect::TypeScript,
            GrammarDialect::Tsx,
        ] {
            let root = dialect.ast_grep(source);
            assert!(!root.root().get_inner_node().has_error(), "{dialect:?}");
            let members = root
                .root()
                .dfs()
                .filter(|node| node.kind().ends_with("_definition"))
                .map(|node| {
                    let tokens = node
                        .children()
                        .filter(|child| !child.is_named())
                        .map(|child| child.kind().into_owned())
                        .filter(|kind| matches!(kind.as_str(), "static" | "get" | "set" | "async"))
                        .collect::<Vec<_>>()
                        .join(" ");
                    let name = node
                        .field("name")
                        .or_else(|| node.field("property"))
                        .expect("a member has a name");
                    format!("{}:{tokens}:{}", node.kind(), name.text())
                })
                .map(|member| member.replace("public_field_definition", "field_definition"))
                .collect::<Vec<_>>();
            assert_eq!(
                members,
                [
                    "method_definition:static set:a",
                    "method_definition::b",
                    "method_definition:static get:a",
                    "method_definition:static get:b",
                    "method_definition:get:c",
                    "field_definition:static:get",
                    "field_definition:static:get",
                    "field_definition:static:async",
                    "method_definition::d",
                ],
                "{dialect:?}"
            );
        }
    }

    /// A template takes a `\x` or `\u` that no hex digits follow, as a tagged template does since
    /// ES2018: ``String.raw`C:\x\users` `` is a Windows path. A longer escape stays whole, and a
    /// string literal still refuses one (Patch 17 in `grammars/tree-sitter-javascript/PATCHES.md`,
    /// Patch 29 in `grammars/tree-sitter-typescript/PATCHES.md`).
    #[test]
    fn a_template_takes_an_escape_without_hex_digits() {
        let source =
            "String.raw`C:\\x\\users\\u`;\nf`\\x4g\\u{` + `\\x41\\u0041\\u{41}\\n${a}\\x`;\n";
        for dialect in [
            GrammarDialect::JavaScript,
            GrammarDialect::TypeScript,
            GrammarDialect::Tsx,
        ] {
            let root = dialect.ast_grep(source);
            assert!(!root.root().get_inner_node().has_error(), "{dialect:?}");
            let escapes = root
                .root()
                .dfs()
                .filter(|node| node.kind() == "escape_sequence")
                .map(|node| node.text().into_owned())
                .collect::<Vec<_>>();
            assert_eq!(
                escapes,
                [
                    "\\x", "\\u", "\\u", "\\x", "\\u", "\\x41", "\\u0041", "\\u{41}", "\\n", "\\x"
                ],
                "{dialect:?}"
            );
            let string = dialect.ast_grep("x = 'C:\\x';\n");
            assert!(string.root().get_inner_node().has_error(), "{dialect:?}");
        }
    }

    /// A destructuring assignment's target may be parenthesized, comments and all (Patch 6 in
    /// `grammars/tree-sitter-javascript/PATCHES.md`).
    #[test]
    fn parenthesized_javascript_destructuring_targets_parse() {
        let root = javascript(
            "({foo: (/**/foo)} = {});\n({foo: (foo) = 1} = {});\n[(a), (b.c), ...(e)] = d;\n",
        );
        let targets = root
            .root()
            .dfs()
            .filter(|node| node.kind() == "assignment_expression")
            .map(|node| node.field("left").expect("an assignment has a left side"))
            .map(|left| {
                let parenthesized = left
                    .dfs()
                    .filter(|node| node.kind() == "parenthesized_expression")
                    .map(|node| node.text().into_owned())
                    .collect::<Vec<_>>()
                    .join(" ");
                format!("{}:{parenthesized}", left.kind())
            })
            .collect::<Vec<_>>();
        assert_eq!(
            targets,
            [
                "object_pattern:(/**/foo)",
                "object_pattern:(foo)",
                "array_pattern:(a) (b.c) (e)",
            ]
        );
    }

    /// Outside generators `yield` may label a statement (Patch 7 in
    /// `grammars/tree-sitter-javascript/PATCHES.md`).
    #[test]
    fn yield_labels_a_javascript_statement() {
        let root = javascript("var yield = 5;\nyield: while (foo) {\n  break yield;\n}\n");
        let labels = root
            .root()
            .dfs()
            .filter(|node| node.kind() == "statement_identifier")
            .map(|node| node.text().into_owned())
            .collect::<Vec<_>>();
        assert_eq!(labels, ["yield", "yield"]);
    }

    /// `yield` is an identifier where no yield expression parses or where one would be an
    /// operand; where both read, the generator's yield expression stays (Patch 10 in
    /// `grammars/tree-sitter-javascript/PATCHES.md`).
    #[test]
    fn yield_is_a_javascript_name_where_no_yield_expression_parses() {
        let root = javascript(
            "yield = 2;\nyield += 1;\nyield++;\n[yield] = a;\nfor (yield of xs);\nyield.x;\n\
             f(yield);\nyield + 1;\nfunction* g() { yield; yield x; yield* h(); yield (a); }\n",
        );
        let yields = root
            .root()
            .dfs()
            .filter(|node| node.text().starts_with("yield"))
            .filter(|node| matches!(node.kind().as_ref(), "identifier" | "yield_expression"))
            .map(|node| format!("{}:{}", node.kind(), node.text()))
            .collect::<Vec<_>>();
        assert_eq!(
            yields,
            [
                "identifier:yield",
                "identifier:yield",
                "identifier:yield",
                "identifier:yield",
                "identifier:yield",
                "identifier:yield",
                "yield_expression:yield",
                "yield_expression:yield + 1",
                "yield_expression:yield",
                "yield_expression:yield x",
                "yield_expression:yield* h()",
                "yield_expression:yield (a)",
            ]
        );
    }

    /// A line break before `[`, `(`, `*`, `+` or `-` ends the statement where that token cannot
    /// continue it, as after a `var` declarator or a class field's name, and so does one before a
    /// member named `instanceof`; after an expression the line goes on (Patch 8 in
    /// `grammars/tree-sitter-javascript/PATCHES.md`).
    #[test]
    fn javascript_inserts_a_semicolon_before_a_token_that_cannot_continue() {
        let root = javascript(
            "var a\n+b > 0 ? c : d\nvar e\n[f] = g\nvar h\n(function () {})()\n\
             class C {\n  i\n  [j]\n  k\n  *l() {}\n  #m\n  instanceof() {}\n}\nn\n[o]\np\n+q\n",
        );
        assert_eq!(
            named_children_text(&root, "program"),
            [
                "var a",
                "+b > 0 ? c : d",
                "var e",
                "[f] = g",
                "var h",
                "(function () {})()",
                "class C {\n  i\n  [j]\n  k\n  *l() {}\n  #m\n  instanceof() {}\n}",
                "n\n[o]",
                "p\n+q",
            ]
        );
        assert_eq!(
            named_children_text(&root, "class_body"),
            ["i", "[j]", "k", "*l() {}", "#m", "instanceof() {}"]
        );
    }

    /// An arrow function is no operand: a line break after its block body ends the statement
    /// unless the next line goes on with `,` or a ternary's `:`, while a function expression's
    /// body does not (Patch 9 in `grammars/tree-sitter-javascript/PATCHES.md`).
    #[test]
    fn a_javascript_arrow_block_body_ends_the_statement_at_a_line_break() {
        let root = javascript(
            "var foo = () => { return bar }\n[1, 2, 3].map(foo)\nx = () => {}\n(1)\n\
             class C {\n  a = () => {}\n  *b() {}\n}\nf(() => {}\n, 1)\nc ? () => {}\n: d\n\
             e = function () {}\n[1]\n",
        );
        assert_eq!(
            named_children_text(&root, "program"),
            [
                "var foo = () => { return bar }",
                "[1, 2, 3].map(foo)",
                "x = () => {}",
                "(1)",
                "class C {\n  a = () => {}\n  *b() {}\n}",
                "f(() => {}\n, 1)",
                "c ? () => {}\n: d",
                "e = function () {}\n[1]",
            ]
        );
        assert_eq!(
            named_children_text(&root, "class_body"),
            ["a = () => {}", "*b() {}"]
        );
    }

    /// The TypeScript and TSX dialects' trees of `source`, each of which must parse without an
    /// error or a missing token (`grammars/tree-sitter-typescript/PATCHES.md`).
    fn typescript_and_tsx(source: &str) -> [ast_grep_core::AstGrep<StrDoc<GrammarDialect>>; 2] {
        [GrammarDialect::TypeScript, GrammarDialect::Tsx].map(|dialect| {
            let root = dialect.ast_grep(source);
            let tree = root.root().get_inner_node();
            assert!(
                !tree.has_error(),
                "{dialect:?}: {source}\n{}",
                tree.to_sexp()
            );
            root
        })
    }

    /// A re-export takes import attributes, as an import does, also a type-only one and with the
    /// deprecated `assert` (Patch 8 in `grammars/tree-sitter-typescript/PATCHES.md`).
    #[test]
    fn typescript_re_exports_take_import_attributes() {
        for root in typescript_and_tsx(
            "export { default as x } from './x.json' with { type: 'json' };\n\
             export * from 'y' with { type: 'json' }\n\
             export * as z from 'z' with { type: 'json' };\n\
             export type { A } from './a.json' with { type: 'json' };\n\
             export { b } from './b.json' assert { type: 'json' };\n",
        ) {
            assert_eq!(
                named_children_text(&root, "export_statement")
                    .into_iter()
                    .filter(|text| text.starts_with("with") || text.starts_with("assert"))
                    .collect::<Vec<_>>(),
                [
                    "with { type: 'json' }",
                    "with { type: 'json' }",
                    "with { type: 'json' }",
                    "with { type: 'json' }",
                    "assert { type: 'json' }",
                ]
            );
        }
    }

    /// A `{` that starts a statement or an arrow function's body opens a block holding a labeled
    /// statement, never an object; in an expression it is an object and in a type an object type
    /// (Patch 9 in `grammars/tree-sitter-typescript/PATCHES.md`).
    #[test]
    fn a_brace_at_typescript_statement_start_opens_a_block() {
        for root in typescript_and_tsx(
            "if (foo) { bar: 'baz' }\nf = (): void => { bar: 1 };\n{ bar: 1 }\n\
             g = (): { bar: number } => ({ bar: 1 });\nx = { bar: 1 } satisfies T;\n",
        ) {
            let braces = root
                .root()
                .dfs()
                .filter(|node| {
                    matches!(
                        node.kind().as_ref(),
                        "statement_block" | "object" | "object_type"
                    )
                })
                .map(|node| format!("{}:{}", node.kind(), node.text()))
                .collect::<Vec<_>>();
            assert_eq!(
                braces,
                [
                    "statement_block:{ bar: 'baz' }",
                    "statement_block:{ bar: 1 }",
                    "statement_block:{ bar: 1 }",
                    "object_type:{ bar: number }",
                    "object:{ bar: 1 }",
                    "object:{ bar: 1 }",
                ]
            );
        }
    }

    /// Outside generators `yield` may label a statement (Patch 10 in
    /// `grammars/tree-sitter-typescript/PATCHES.md`).
    #[test]
    fn yield_labels_a_typescript_statement() {
        for root in typescript_and_tsx("var yield = 5;\nyield: while (foo) {\n  break yield;\n}\n")
        {
            let labels = root
                .root()
                .dfs()
                .filter(|node| node.kind() == "statement_identifier")
                .map(|node| node.text().into_owned())
                .collect::<Vec<_>>();
            assert_eq!(labels, ["yield", "yield"]);
        }
    }

    /// A destructuring assignment's target may be parenthesized, comments, assertions and all
    /// (Patch 11 in `grammars/tree-sitter-typescript/PATCHES.md`).
    #[test]
    fn parenthesized_typescript_destructuring_targets_parse() {
        for root in typescript_and_tsx(
            "({foo: (/**/foo)} = {});\n({foo: (foo as any) = 1} = {});\n\
             [(a), (b.c!), ...(e)] = d;\n",
        ) {
            let targets = root
                .root()
                .dfs()
                .filter(|node| node.kind() == "assignment_expression")
                .map(|node| node.field("left").expect("an assignment has a left side"))
                .map(|left| {
                    let parenthesized = left
                        .dfs()
                        .filter(|node| node.kind() == "parenthesized_expression")
                        .map(|node| node.text().into_owned())
                        .collect::<Vec<_>>()
                        .join(" ");
                    format!("{}:{parenthesized}", left.kind())
                })
                .collect::<Vec<_>>();
            assert_eq!(
                targets,
                [
                    "object_pattern:(/**/foo)",
                    "object_pattern:(foo as any)",
                    "array_pattern:(a) (b.c!) (e)",
                ]
            );
        }
    }

    /// A line break before `*`, `+` or `-` ends the statement where no binary operator can come
    /// next, as after a `var` declarator, a type or a class field's name, and so does one before
    /// a member named `instanceof`; after an expression the line goes on (Patch 12 in
    /// `grammars/tree-sitter-typescript/PATCHES.md`).
    #[test]
    fn typescript_inserts_a_semicolon_before_a_token_that_cannot_continue() {
        for root in typescript_and_tsx(
            "var a\n+b > 0 ? c : d\nlet t: T\n-1\n\
             class C {\n  i\n  *l() {}\n  j: string\n  *k() {}\n  #m\n  instanceof() {}\n}\n\
             interface I {\n  a: number\n  instanceof(): void\n}\n\
             n\n*o\np\n+q\nr\ninstanceof (S)\n",
        ) {
            assert_eq!(
                named_children_text(&root, "program"),
                [
                    "var a",
                    "+b > 0 ? c : d",
                    "let t: T",
                    "-1",
                    "class C {\n  i\n  *l() {}\n  j: string\n  *k() {}\n  #m\n  instanceof() {}\n}",
                    "interface I {\n  a: number\n  instanceof(): void\n}",
                    "n\n*o",
                    "p\n+q",
                    "r\ninstanceof (S)",
                ]
            );
            assert_eq!(
                named_children_text(&root, "class_body"),
                [
                    "i",
                    "*l() {}",
                    "j: string",
                    "*k() {}",
                    "#m",
                    "instanceof() {}"
                ]
            );
            assert_eq!(
                named_children_text(&root, "interface_body"),
                ["a: number", "instanceof(): void"]
            );
        }
    }

    /// An arrow function is no operand: a line break after its block body ends the statement
    /// unless the next line goes on with `,` or a ternary's `:`, while a function expression's
    /// body does not (Patch 13 in `grammars/tree-sitter-typescript/PATCHES.md`).
    #[test]
    fn a_typescript_arrow_block_body_ends_the_statement_at_a_line_break() {
        for root in typescript_and_tsx(
            "const foo = (): number[] => { return bar }\n[1, 2, 3].map(foo)\nx = () => {}\n(1)\n\
             class C {\n  a = () => {}\n  *b() {}\n}\nf(() => {}\n, 1)\nc ? () => {}\n: d\n\
             e = function () {}\n[1]\n",
        ) {
            assert_eq!(
                named_children_text(&root, "program"),
                [
                    "const foo = (): number[] => { return bar }",
                    "[1, 2, 3].map(foo)",
                    "x = () => {}",
                    "(1)",
                    "class C {\n  a = () => {}\n  *b() {}\n}",
                    "f(() => {}\n, 1)",
                    "c ? () => {}\n: d",
                    "e = function () {}\n[1]",
                ]
            );
            assert_eq!(
                named_children_text(&root, "class_body"),
                ["a = () => {}", "*b() {}"]
            );
        }
    }

    /// `yield` is an identifier where no yield expression parses or where one would be an
    /// operand; where both read, the generator's yield expression stays (Patch 14 in
    /// `grammars/tree-sitter-typescript/PATCHES.md`).
    #[test]
    fn yield_is_a_typescript_name_where_no_yield_expression_parses() {
        for root in typescript_and_tsx(
            "yield = 2;\nyield += 1;\nyield++;\n[yield] = a;\nfor (yield of xs);\nyield.x;\n\
             f(yield);\nyield + 1;\nfunction* g() { yield; yield x; yield* h(); yield (a); }\n",
        ) {
            let yields = root
                .root()
                .dfs()
                .filter(|node| node.text().starts_with("yield"))
                .filter(|node| matches!(node.kind().as_ref(), "identifier" | "yield_expression"))
                .map(|node| format!("{}:{}", node.kind(), node.text()))
                .collect::<Vec<_>>();
            assert_eq!(
                yields,
                [
                    "identifier:yield",
                    "identifier:yield",
                    "identifier:yield",
                    "identifier:yield",
                    "identifier:yield",
                    "identifier:yield",
                    "yield_expression:yield",
                    "yield_expression:yield + 1",
                    "yield_expression:yield",
                    "yield_expression:yield x",
                    "yield_expression:yield* h()",
                    "yield_expression:yield (a)",
                ]
            );
        }
    }

    /// In a generator, `yield++⏎x` is `yield (++x)`, as ECMAScript reads it: a `yield` with an
    /// operand outweighs the `yield` name that `yield++;` alone still is (Patch 10 in
    /// `grammars/tree-sitter-javascript/PATCHES.md`).
    #[test]
    fn a_javascript_generator_yields_a_prefix_update_after_yield() {
        let root = javascript("function* g(x) { yield++\nx; yield--\nx; }\nyield++;\nyield--;\n");
        let updates = root
            .root()
            .dfs()
            .filter(|node| node.kind() == "update_expression")
            .map(|node| {
                let parent = node.parent().expect("an update has a parent");
                format!("{}>{}", parent.kind(), node.text())
            })
            .collect::<Vec<_>>();
        assert_eq!(
            updates,
            [
                "yield_expression>++\nx",
                "yield_expression>--\nx",
                "expression_statement>yield++",
                "expression_statement>yield--",
            ]
        );
    }

    /// The scanner reads every ECMAScript whitespace the grammar's extras skip, such as U+3000,
    /// U+00A0 and U+2028, so an automatic semicolon goes in after it (Patch 11 in
    /// `grammars/tree-sitter-javascript/PATCHES.md`).
    #[test]
    fn javascript_reads_unicode_whitespace_before_an_automatic_semicolon() {
        let root = javascript(
            "`\u{3000}template`\u{3000}\na\u{a0}= 1\u{3000}\nb = 2\u{2028}c = 3\u{feff}\n",
        );
        assert_eq!(
            named_children_text(&root, "program"),
            ["`\u{3000}template`", "a\u{a0}= 1", "b = 2", "c = 3"]
        );
    }

    /// A JSX name may be a reserved word or start with `this`, as Babel and TypeScript read it
    /// (Patch 12 in `grammars/tree-sitter-javascript/PATCHES.md`).
    #[test]
    fn javascript_jsx_names_may_be_reserved_words_or_this() {
        let root = javascript(
            "<a default=\"x\" class=\"y\" for=\"z\" if />;\n<a.class />;\n\
             <this.props.tag></this.props.tag>;\n",
        );
        let names = root
            .root()
            .dfs()
            .filter(|node| {
                matches!(
                    node.kind().as_ref(),
                    "property_identifier" | "identifier" | "this"
                )
            })
            .map(|node| format!("{}:{}", node.kind(), node.text()))
            .collect::<Vec<_>>();
        assert_eq!(
            names,
            [
                "identifier:a",
                "property_identifier:default",
                "property_identifier:class",
                "property_identifier:for",
                "property_identifier:if",
                "identifier:a",
                "property_identifier:class",
                "this:this",
                "property_identifier:props",
                "property_identifier:tag",
                "this:this",
                "property_identifier:props",
                "property_identifier:tag",
            ]
        );
    }

    /// A comment may stand between a JSX closing tag's `<` and `/`, as Babel and espree read it
    /// (Patch 13 in `grammars/tree-sitter-javascript/PATCHES.md`).
    #[test]
    fn a_comment_may_follow_a_javascript_jsx_closing_tag_lt() {
        let root = javascript("<></* c *//>;\n<a>\n  </* d *//a>;\n<a>x</a>;\n");
        let closings = root
            .root()
            .dfs()
            .filter(|node| node.kind() == "jsx_closing_element")
            .map(|node| {
                node.children()
                    .map(|child| child.kind().into_owned())
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect::<Vec<_>>();
        assert_eq!(
            closings,
            [
                "< comment / >",
                "< comment / identifier >",
                "</ identifier >"
            ]
        );
    }

    /// In a generator, `yield++⏎x` is `yield (++x)`, as ECMAScript reads it, while `yield++;`
    /// alone is the `yield` name's update (Patch 14 in `grammars/tree-sitter-typescript/PATCHES.md`).
    #[test]
    fn a_typescript_generator_yields_a_prefix_update_after_yield() {
        for root in typescript_and_tsx(
            "function* g(x: number) { yield++\nx; yield--\nx; }\nyield++;\nyield--;\n",
        ) {
            let updates = root
                .root()
                .dfs()
                .filter(|node| node.kind() == "update_expression")
                .map(|node| {
                    let parent = node.parent().expect("an update has a parent");
                    format!("{}>{}", parent.kind(), node.text())
                })
                .collect::<Vec<_>>();
            assert_eq!(
                updates,
                [
                    "yield_expression>++\nx",
                    "yield_expression>--\nx",
                    "expression_statement>yield++",
                    "expression_statement>yield--",
                ]
            );
        }
    }

    /// An import type is a primary type: an array type, an indexed access or type arguments may
    /// follow it (Patch 15 in `grammars/tree-sitter-typescript/PATCHES.md`).
    #[test]
    fn typescript_import_types_are_primary_types() {
        for root in typescript_and_tsx(
            "let a: import('x').T[];\nlet b: readonly import('x').T[];\n\
             let c: import('x').T['a']['b'][number];\nlet d: import('x').I<T>;\n\
             let e: typeof import('x');\n",
        ) {
            let types = root
                .root()
                .dfs()
                .filter(|node| node.kind() == "type_annotation")
                .map(|node| {
                    let ty = node.child(1).expect("an annotation has a type");
                    format!("{}:{}", ty.kind(), ty.text())
                })
                .collect::<Vec<_>>();
            assert_eq!(
                types,
                [
                    "array_type:import('x').T[]",
                    "readonly_type:readonly import('x').T[]",
                    "lookup_type:import('x').T['a']['b'][number]",
                    "generic_type:import('x').I<T>",
                    "type_query:typeof import('x')",
                ]
            );
        }
    }

    /// A tuple member may be named by a type keyword (Patch 16 in
    /// `grammars/tree-sitter-typescript/PATCHES.md`).
    #[test]
    fn typescript_tuple_members_may_be_named_by_type_keywords() {
        for root in typescript_and_tsx(
            "const s: [spoken: string, symbol: string][] = [];\n\
             type T = [string: number, any?: boolean, ...unknown: number[]];\ntype U = [any?, string];\n",
        ) {
            let members = root
                .root()
                .dfs()
                .filter(|node| {
                    node.parent()
                        .is_some_and(|parent| parent.kind() == "tuple_type")
                })
                .filter(|node| node.is_named())
                .map(|node| format!("{}:{}", node.kind(), node.text()))
                .collect::<Vec<_>>();
            assert_eq!(
                members,
                [
                    "required_parameter:spoken: string",
                    "required_parameter:symbol: string",
                    "required_parameter:string: number",
                    "optional_parameter:any?: boolean",
                    "required_parameter:...unknown: number[]",
                    "optional_type:any?",
                    "predefined_type:string",
                ]
            );
        }
    }

    /// A default export's overloads and ambient declaration may be anonymous function signatures
    /// (Patch 17 in `grammars/tree-sitter-typescript/PATCHES.md`).
    #[test]
    fn typescript_default_exports_may_be_anonymous_function_signatures() {
        for root in typescript_and_tsx(
            "export default function (): void;\nexport default function (x: string): string;\n\
             export default function (x?: string): string | void { return x; }\n\
             declare module 'm' {\n  export default function (\n    port?: number,\n  ): Promise<void>;\n}\n",
        ) {
            let exported = root
                .root()
                .dfs()
                .filter(|node| node.kind() == "export_statement")
                .map(|node| {
                    let value = node
                        .field("declaration")
                        .or_else(|| node.field("value"))
                        .expect("a default export has a declaration or a value");
                    format!("{}:{}", value.kind(), value.field("name").is_some())
                })
                .collect::<Vec<_>>();
            assert_eq!(
                exported,
                [
                    "function_signature:false",
                    "function_signature:false",
                    "function_expression:false",
                    "function_signature:false",
                ]
            );
        }
    }

    /// `accessor` follows `static`, `abstract` and `override`, and still names a member or a
    /// variable (Patch 18 in `grammars/tree-sitter-typescript/PATCHES.md`).
    #[test]
    fn typescript_accessor_follows_other_modifiers() {
        for root in typescript_and_tsx(
            "abstract class A {\n  static accessor a = 1;\n  private abstract accessor b: number;\n  \
             override accessor c = () => {};\n  public static override accessor d = 2;\n  \
             accessor e = 3;\n  accessor = 4;\n  static accessor;\n  accessor() {}\n}\n\
             const o = { accessor, r: 1 };\naccessor.dispose();\n",
        ) {
            let members = root
                .root()
                .dfs()
                .filter(|node| {
                    matches!(
                        node.kind().as_ref(),
                        "public_field_definition" | "method_definition"
                    )
                })
                .map(|node| {
                    // The modifiers: the member's text before its name.
                    let name = node.field("name").expect("a member has a name");
                    let text = node.text();
                    let modifiers = text[..name.range().start - node.range().start].trim_end();
                    format!("{modifiers}|{}", name.text())
                })
                .collect::<Vec<_>>();
            assert_eq!(
                members,
                [
                    "static accessor|a",
                    "private abstract accessor|b",
                    "override accessor|c",
                    "public static override accessor|d",
                    "accessor|e",
                    "|accessor",
                    "static|accessor",
                    "|accessor",
                ]
            );
            assert_eq!(
                root.root()
                    .dfs()
                    .filter(|node| node.text() == "accessor")
                    .filter(|node| {
                        matches!(
                            node.kind().as_ref(),
                            "identifier" | "shorthand_property_identifier"
                        )
                    })
                    .count(),
                2
            );
        }
    }

    /// A type-only re-export of a whole module (Patch 19 in
    /// `grammars/tree-sitter-typescript/PATCHES.md`).
    #[test]
    fn typescript_type_only_star_re_exports_parse() {
        for root in typescript_and_tsx(
            "export type * from 'hello';\nexport type * as Bar from 'module';\n\
             export type * from './x.json' with { type: 'json' };\n",
        ) {
            let exports = root
                .root()
                .dfs()
                .filter(|node| node.kind() == "export_statement")
                .map(|node| {
                    node.children()
                        .map(|child| child.kind().into_owned())
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .collect::<Vec<_>>();
            assert_eq!(
                exports,
                [
                    "export type * from string ;",
                    "export type namespace_export from string ;",
                    "export type * from string import_attribute ;",
                ]
            );
        }
    }

    /// The scanner reads every ECMAScript whitespace and line terminator the grammar's extras
    /// skip, such as U+3000, U+00A0 and U+2028, so an automatic semicolon goes in after it
    /// (Patch 20 in `grammars/tree-sitter-typescript/PATCHES.md`).
    #[test]
    fn typescript_reads_unicode_whitespace_before_an_automatic_semicolon() {
        for root in typescript_and_tsx(
            "`\u{3000}template`\u{3000}\na\u{a0}= 1\u{3000}\nb = 2\u{2028}c = 3 // d\u{2028}e = 4\u{feff}\n\
             f = g\u{3000}? h : i\n",
        ) {
            assert_eq!(
                named_children_text(&root, "program"),
                [
                    "`\u{3000}template`",
                    "a\u{a0}= 1",
                    "b = 2",
                    "c = 3 // d",
                    "e = 4",
                    "f = g\u{3000}? h : i",
                ]
            );
        }
    }

    /// A comment may stand between a TSX closing tag's `<` and `/` (Patch 21 in
    /// `grammars/tree-sitter-typescript/PATCHES.md`).
    #[test]
    fn a_comment_may_follow_a_tsx_closing_tag_lt() {
        let root = GrammarDialect::Tsx.ast_grep("<></* c *//>;\n<a>\n  </* d *//a>;\n<a>x</a>;\n");
        assert!(!root.root().get_inner_node().has_error());
        let closings = root
            .root()
            .dfs()
            .filter(|node| node.kind() == "jsx_closing_element")
            .map(|node| {
                node.children()
                    .map(|child| child.kind().into_owned())
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect::<Vec<_>>();
        assert_eq!(
            closings,
            [
                "< comment / >",
                "< comment / identifier >",
                "</ identifier >"
            ]
        );
    }

    /// `abstract` may name a member or a variable, and still starts an abstract class or member
    /// (Patch 22 in `grammars/tree-sitter-typescript/PATCHES.md`).
    #[test]
    fn abstract_may_name_a_typescript_member() {
        for root in typescript_and_tsx(
            "function f(): { abstract: Set<string>; concrete: number } { return x; }\n\
             interface I { abstract?(): void }\nclass C { abstract = 1; abstract() {} }\n\
             let abstract = 2;\nabstract class A { abstract m(): void; abstract x: number }\n",
        ) {
            let names = root
                .root()
                .dfs()
                .filter(|node| node.text() == "abstract" && node.is_named())
                .map(|node| node.kind().into_owned())
                .collect::<Vec<_>>();
            assert_eq!(
                names,
                [
                    "property_identifier",
                    "property_identifier",
                    "property_identifier",
                    "property_identifier",
                    "identifier",
                ]
            );
            assert_eq!(
                root.root()
                    .dfs()
                    .filter(|node| {
                        matches!(
                            node.kind().as_ref(),
                            "abstract_class_declaration" | "abstract_method_signature"
                        )
                    })
                    .count(),
                2
            );
        }
    }

    /// A lone CR ends a line, for an automatic semicolon and a `//` comment, as every ECMAScript
    /// line terminator does; a U+00A0 on a JSX line of its own stays text, whatever the locale
    /// (Patch 11 in `grammars/tree-sitter-javascript/PATCHES.md`).
    #[test]
    fn javascript_reads_a_lone_cr_and_jsx_text_by_ecmascript_line_terminators() {
        let root = javascript("a = 1\rb = 2 // c\rd = 3;\n<a>\n\u{a0}</a>;\n");
        assert_eq!(
            named_children_text(&root, "program"),
            ["a = 1", "b = 2 // c", "d = 3;", "<a>\n\u{a0}</a>;"]
        );
        assert_eq!(
            named_children_text(&root, "jsx_element"),
            ["<a>", "\n\u{a0}", "</a>"]
        );
    }

    /// `<this />` is an element named `this`, as Babel reads it (Patch 12 in
    /// `grammars/tree-sitter-javascript/PATCHES.md`).
    #[test]
    fn this_names_a_javascript_jsx_element() {
        let root = javascript("<this />;\nx = <this a=\"1\">t</this>;\n");
        let names = root
            .root()
            .dfs()
            .filter_map(|node| node.field("name"))
            .map(|name| format!("{}:{}", name.kind(), name.text()))
            .collect::<Vec<_>>();
        assert_eq!(names, ["this:this", "this:this", "this:this"]);
    }

    /// An import type with no qualifier takes type arguments too (Patch 15 in
    /// `grammars/tree-sitter-typescript/PATCHES.md`).
    #[test]
    fn a_bare_typescript_import_type_takes_type_arguments() {
        for root in typescript_and_tsx("type A<T> = import('x')<T>;\ntype B = import('x')<T>[];\n")
        {
            let types = root
                .root()
                .dfs()
                .filter_map(|node| node.field("value"))
                .map(|value| format!("{}:{}", value.kind(), value.text()))
                .collect::<Vec<_>>();
            assert_eq!(
                types,
                ["generic_type:import('x')<T>", "array_type:import('x')<T>[]"]
            );
        }
    }

    /// A tuple member may be named by a keyword a type starts with, such as `void` or `null`,
    /// while `[void?]` stays an optional type (Patch 16 in
    /// `grammars/tree-sitter-typescript/PATCHES.md`).
    #[test]
    fn typescript_tuple_members_may_be_named_by_keywords_that_start_a_type() {
        for root in typescript_and_tsx(
            "type A = [void: number, null?: string, this: T, typeof?: U, infer: V, import: W];\n\
             type B = [void?, null?, typeof x, keyof T, unique symbol, import('x').T];\n",
        ) {
            let members = root
                .root()
                .dfs()
                .filter(|node| {
                    node.parent()
                        .is_some_and(|parent| parent.kind() == "tuple_type")
                })
                .filter(|node| node.is_named())
                .map(|node| {
                    let name = node.field("name").map(|name| format!("{}:", name.text()));
                    format!("{}:{}", node.kind(), name.unwrap_or_default())
                })
                .collect::<Vec<_>>();
            assert_eq!(
                members,
                [
                    "required_parameter:void:",
                    "optional_parameter:null:",
                    "required_parameter:this:",
                    "optional_parameter:typeof:",
                    "required_parameter:infer:",
                    "required_parameter:import:",
                    "optional_type:",
                    "optional_type:",
                    "type_query:",
                    "index_type_query:",
                    "predefined_type:",
                    "member_expression:",
                ]
            );
        }
    }

    /// A lone CR ends a line, for an automatic semicolon and a `//` comment, and a U+00A0 on a
    /// TSX line of its own stays text, whatever the locale (Patch 20 in
    /// `grammars/tree-sitter-typescript/PATCHES.md`).
    #[test]
    fn typescript_reads_a_lone_cr_and_tsx_text_by_ecmascript_line_terminators() {
        for root in typescript_and_tsx("a = 1\rb = 2 // c\rd = 3;\r\ne = 4\n") {
            assert_eq!(
                named_children_text(&root, "program"),
                ["a = 1", "b = 2 // c", "d = 3;", "e = 4"]
            );
        }
        let root = GrammarDialect::Tsx.ast_grep("<a>\n\u{a0}</a>;\n<b>\n  \n</b>;\n");
        assert!(!root.root().get_inner_node().has_error());
        assert_eq!(
            named_children_text(&root, "jsx_element"),
            ["<a>", "\n\u{a0}", "</a>", "<b>", "</b>"]
        );
    }

    /// The patches keep TypeScript's syntax errors: a function type's parameter cannot be named
    /// `void`, a comment's `/` closes no TSX tag, and `accessor` before a line break is a field
    /// name, not a modifier (Patches 5, 18 and 21 in `grammars/tree-sitter-typescript/PATCHES.md`).
    #[test]
    fn typescript_patches_keep_typescript_syntax_errors() {
        for dialect in [GrammarDialect::TypeScript, GrammarDialect::Tsx] {
            let root = dialect.ast_grep("type Bad = (void) => void;\n");
            assert!(root.root().get_inner_node().has_error(), "{dialect:?}");
            let root = dialect.ast_grep("class C { accessor\nx = 1 }\n");
            assert!(!root.root().get_inner_node().has_error(), "{dialect:?}");
            assert_eq!(
                named_children_text(&root, "class_body"),
                ["accessor", "x = 1"],
                "{dialect:?}"
            );
        }
        for source in ["<a></* x */a>;\n", "<a></* x\n"] {
            let root = GrammarDialect::Tsx.ast_grep(source);
            assert!(root.root().get_inner_node().has_error(), "{source}");
        }
    }

    /// A block comment holding a line break ends the line, as ECMAScript reads it, while one on
    /// a single line does not (Patch 14 in `grammars/tree-sitter-javascript/PATCHES.md`).
    #[test]
    fn a_multi_line_javascript_comment_ends_the_line() {
        let root =
            javascript("a = 1 /*\n*/ b = 2\nx /*\n*/ ++y\nc /* one line */ [d]\ne /*\n*/ (f)\n");
        assert_eq!(
            named_children_text(&root, "program"),
            [
                "a = 1",
                "/*\n*/",
                "b = 2",
                "x",
                "/*\n*/",
                "++y",
                "c /* one line */ [d]",
                "e /*\n*/ (f)",
            ]
        );
    }

    /// A line break right after `return` or `yield` ends the statement before any operand, as
    /// ECMAScript's restricted productions read it; a token that cannot start an operand goes on
    /// (Patch 15 in `grammars/tree-sitter-javascript/PATCHES.md`).
    #[test]
    fn javascript_return_and_yield_end_at_a_line_break() {
        let root = javascript(
            "function f() {\n  return\n  [a]\n  return\n  (b)\n  return /*\n  */ -1\n  return (\n    c\n  )\n}\n\
             function* g() {\n  yield\n  (d)\n  x = yield\n  , e\n}\n",
        );
        assert_eq!(
            named_children_text(&root, "statement_block"),
            [
                "return",
                "[a]",
                "return",
                "(b)",
                "return",
                "/*\n  */",
                "-1",
                "return (\n    c\n  )",
                "yield",
                "(d)",
                "x = yield\n  , e",
            ]
        );
    }

    /// A `<` after a line break starts the next type member, as TypeScript reads it: a call or
    /// construct signature with type parameters follows another member with no separator, while a
    /// comparison or a generic call after an expression goes on (Patch 23 in
    /// `grammars/tree-sitter-typescript/PATCHES.md`).
    #[test]
    fn a_typescript_call_signature_with_type_parameters_follows_a_member_at_a_line_break() {
        let source = "interface ParseBody {\n  (request: Request): Promise<T>\n  \
                      <T extends BodyData>(request: Request): Promise<T>\n  a: Foo\n  \
                      <U>(x: U): void\n  m(): void\n  <V>(): V\n  b: string\n  new <W>(): W\n}\n\
                      type O = { (): void\n<T>(): T; c: Foo<\nT> }\n";
        for root in typescript_and_tsx(source) {
            assert_eq!(
                named_children_text(&root, "interface_body"),
                [
                    "(request: Request): Promise<T>",
                    "<T extends BodyData>(request: Request): Promise<T>",
                    "a: Foo",
                    "<U>(x: U): void",
                    "m(): void",
                    "<V>(): V",
                    "b: string",
                    "new <W>(): W",
                ]
            );
            assert_eq!(
                named_children_text(&root, "object_type"),
                ["(): void", "<T>(): T", "c: Foo<\nT>"]
            );
            let root = typescript_and_tsx("a\n< b;\nfoo\n<T>(x);\n")
                .into_iter()
                .next()
                .expect("the TypeScript tree");
            assert_eq!(
                named_children_text(&root, "program"),
                ["a\n< b;", "foo\n<T>(x);"]
            );
        }
        // In TSX `<T>y` would be a JSX element, as in `tsc`.
        let root = GrammarDialect::TypeScript.ast_grep("let x: Foo\n<T>y;\n");
        assert!(!root.root().get_inner_node().has_error());
        assert_eq!(
            named_children_text(&root, "program"),
            ["let x: Foo", "<T>y;"]
        );
    }

    /// A line break right after `return` or `yield` ends the statement before an operand, and a
    /// block comment holding a line break counts as one, as TypeScript reads them (Patch 24 in
    /// `grammars/tree-sitter-typescript/PATCHES.md`).
    #[test]
    fn typescript_return_and_yield_end_at_a_line_break() {
        let source = "function* g(): Generator<number> {\n  yield\n  (d)\n  yield\n  [e]\n  \
                      yield /*\n  */ f\n  x = yield\n  , h\n}\nfunction k(): void {\n  return /*\n  */ -1\n  \
                      return\n  /a/g\n}\na = 1 /*\n*/ b = 2\nc = d /*\n*/ (e)\nlabel: for (;;) { break /*\n*/ label }\n";
        for root in typescript_and_tsx(source) {
            assert_eq!(
                named_children_text(&root, "statement_block"),
                [
                    "yield",
                    "(d)",
                    "yield",
                    "[e]",
                    "yield",
                    "/*\n  */",
                    "f",
                    "x = yield\n  , h",
                    "return",
                    "/*\n  */",
                    "-1",
                    "return",
                    "/a/g",
                    "break",
                    "/*\n*/",
                    "label",
                ]
            );
            assert_eq!(
                named_children_text(&root, "program")[2..5],
                ["a = 1", "/*\n*/", "b = 2"]
            );
            assert_eq!(named_children_text(&root, "program")[5], "c = d /*\n*/ (e)");
        }
    }

    /// A class may declare a static index signature, as TypeScript 4.3 allows; an interface may
    /// not (Patch 25 in `grammars/tree-sitter-typescript/PATCHES.md`).
    #[test]
    fn a_typescript_class_declares_a_static_index_signature() {
        for root in typescript_and_tsx(
            "class C { static [k: string]: number; static readonly [n: number]: string; [s: string]: T; }\n",
        ) {
            let signatures = root
                .root()
                .dfs()
                .filter(|node| node.kind() == "index_signature")
                .map(|node| {
                    let name = node.field("name").map(|name| name.text().into_owned());
                    format!("{}:{}", name.unwrap_or_default(), node.text())
                })
                .collect::<Vec<_>>();
            assert_eq!(
                signatures,
                [
                    "k:static [k: string]: number",
                    "n:static readonly [n: number]: string",
                    "s:[s: string]: T",
                ]
            );
        }
        for dialect in [GrammarDialect::TypeScript, GrammarDialect::Tsx] {
            let root = dialect.ast_grep("interface I { static [k: string]: number; }\n");
            assert!(root.root().get_inner_node().has_error(), "{dialect:?}");
        }
    }

    /// `global { … }` without `declare` is a global augmentation, an `internal_module` named
    /// `global`; `declare global { … }` stays an `ambient_declaration`, and `global` stays a name
    /// elsewhere, member names included (Patch 26 in `grammars/tree-sitter-typescript/PATCHES.md`).
    #[test]
    fn a_typescript_global_augmentation_needs_no_declare() {
        for root in typescript_and_tsx(
            "declare module 'x' { global { interface String {} } }\nglobal { interface Array<T> {} }\n\
             declare global { interface Window {} }\nglobal.process = 1;\nconst g = global;\n\
             function f(global: number) {}\nglobal: for (;;) { break global; }\n\
             o.global;\nx = { global: 1 };\nclass K { global() {} }\n",
        ) {
            let modules = root
                .root()
                .dfs()
                .filter(|node| node.kind() == "internal_module")
                .map(|node| {
                    let name = node.field("name").expect("a module has a name");
                    format!("{}:{}", name.kind(), name.text())
                })
                .collect::<Vec<_>>();
            assert_eq!(modules, ["identifier:global", "identifier:global"]);
            let ambient = root
                .root()
                .dfs()
                .filter(|node| node.kind() == "ambient_declaration")
                .count();
            assert_eq!(ambient, 2);
            let names = root
                .root()
                .dfs()
                .filter(|node| node.text() == "global" && node.is_named())
                .map(|node| {
                    let parent = node.parent().expect("a name has a parent");
                    format!("{}<{}", node.kind(), parent.kind())
                })
                .collect::<Vec<_>>();
            assert_eq!(
                names,
                [
                    "identifier<internal_module",
                    "identifier<internal_module",
                    "identifier<member_expression",
                    "identifier<variable_declarator",
                    "identifier<required_parameter",
                    "statement_identifier<labeled_statement",
                    "statement_identifier<break_statement",
                    "property_identifier<member_expression",
                    "property_identifier<pair",
                    "property_identifier<method_definition",
                ]
            );
        }
        // `global` followed by `{` on the next line is an expression statement and a block, not an
        // augmentation: TypeScript reads one there, but the grammar would need an external scanner.
        for root in typescript_and_tsx("declare module 'x' { global\n{ } }\n") {
            assert!(!root.root().get_inner_node().has_error());
            assert!(
                !root
                    .root()
                    .dfs()
                    .any(|node| node.kind() == "internal_module")
            );
            let body = root
                .root()
                .dfs()
                .find(|node| node.kind() == "module")
                .and_then(|module| module.field("body"))
                .expect("the module has a body");
            let statements = body
                .named()
                .map(|node| node.kind().into_owned())
                .collect::<Vec<_>>();
            assert_eq!(statements, ["expression_statement", "statement_block"]);
        }
    }

    /// A tagged template may take type arguments, as TypeScript reads it: a `call_expression` with
    /// `type_arguments` and a `template_string` as its `arguments`, whether the type is a name or an
    /// object type with optional or `;`-separated members, and `a < b > \`c\`` is one too (Patch 27 in
    /// `grammars/tree-sitter-typescript/PATCHES.md`). A tagged template without type arguments and
    /// `new A<T>` keep their readings.
    #[test]
    fn a_typescript_tagged_template_takes_type_arguments() {
        for root in typescript_and_tsx(
            "const A = styled.div<{ open?: boolean; size: number }>`\n  top: ${({ open }) => (open ? 0 : 1)}px;\n`;\n\
             const B = styled(C)<{ x: boolean }>`top: 0;`;\nconst D = f<T>`x`;\nx = a < b > `c`;\n\
             const E = css`top: 0;`;\nconst F = new G<T>;\n",
        ) {
            assert!(!root.root().get_inner_node().has_error());
            let tagged = root
                .root()
                .dfs()
                .filter(|node| {
                    node.kind() == "call_expression"
                        && node
                            .field("arguments")
                            .is_some_and(|arguments| arguments.kind() == "template_string")
                })
                .map(|node| {
                    let function = node.field("function").expect("a call has a function");
                    let type_arguments = node
                        .field("type_arguments")
                        .map(|types| types.text().into_owned());
                    format!("{}{}", function.text(), type_arguments.unwrap_or_default())
                })
                .collect::<Vec<_>>();
            assert_eq!(
                tagged,
                [
                    "styled.div<{ open?: boolean; size: number }>",
                    "styled(C)<{ x: boolean }>",
                    "f<T>",
                    "a< b >",
                    "css"
                ]
            );
            assert!(
                root.root()
                    .dfs()
                    .any(|node| node.kind() == "new_expression")
            );
            assert!(
                !root
                    .root()
                    .dfs()
                    .any(|node| node.kind() == "binary_expression")
            );
        }
    }

    /// `using` is a name wherever no `using` declaration parses, as ECMAScript and TypeScript read
    /// it: `f(using)`, `using.push(2)`, `using = [2]`, `using[0] = 1`, a parameter named `using`,
    /// and `using` before a line break. `using x = f()`, `await using x = f()` and the `for` heads
    /// stay `using` declarations, and in TypeScript a declaration takes a type (Patch 18 in
    /// `grammars/tree-sitter-javascript/PATCHES.md`, Patch 30 in
    /// `grammars/tree-sitter-typescript/PATCHES.md`).
    #[test]
    fn using_is_a_name_where_no_using_declaration_parses() {
        let names = "let using = [1];\nfunction f(x) { return x; }\nf(using);\nconst n = using.length;\n\
                     using.push(2);\nfunction g() { return using; }\nconst y = using;\nusing = [2];\n\
                     const z = 1 + using;\n(using);\nfunction h(using) { return 1; }\nusing[0] = 1;\n\
                     async function q() { await using; }\nfor (using of xs) {}\nusing\nx = 1;\n";
        let declarations = "using a = f();\nawait using b = f();\nfor (using c = f(); ;) {}\n\
                            for (using d of ds) {}\nfor (await using e of es) {}\n";
        for dialect in [
            GrammarDialect::JavaScript,
            GrammarDialect::TypeScript,
            GrammarDialect::Tsx,
        ] {
            let root = dialect.ast_grep(names);
            assert!(!root.root().get_inner_node().has_error(), "{dialect:?}");
            // Every `using` leaf is a name: a `using` declaration's keyword would be a `using` token.
            let kinds = root
                .root()
                .dfs()
                .filter(|node| node.text() == "using" && node.is_leaf())
                .map(|node| node.kind().into_owned())
                .collect::<Vec<_>>();
            assert_eq!(kinds, ["identifier"; 14], "{dialect:?}");

            let root = dialect.ast_grep(declarations);
            assert!(!root.root().get_inner_node().has_error(), "{dialect:?}");
            let declared = root
                .root()
                .dfs()
                .filter_map(|node| match node.kind().as_ref() {
                    "using_declaration" => Some(node.text().into_owned()),
                    "for_in_statement" => {
                        let left = node.field("left").expect("a for-of head has a left side");
                        let kind = node
                            .field_children("kind")
                            .map(|token| token.text().into_owned())
                            .collect::<Vec<_>>()
                            .join(" ");
                        Some(format!("{kind} {}", left.text()))
                    }
                    _ => None,
                })
                .collect::<Vec<_>>();
            assert_eq!(
                declared,
                [
                    "using a = f();",
                    "await using b = f();",
                    "using c = f();",
                    "using d",
                    "await using e",
                ],
                "{dialect:?}"
            );
        }

        for root in typescript_and_tsx("using t: T = f();\nawait using u: U = f();\n") {
            let declared = root
                .root()
                .dfs()
                .filter(|node| node.kind() == "using_declaration")
                .map(|node| node.text().into_owned())
                .collect::<Vec<_>>();
            assert_eq!(declared, ["using t: T = f();", "await using u: U = f();"]);
        }
    }
}
