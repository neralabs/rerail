//! `annotation`: a string type definition parsed as a Python expression, as Ruff 0.16.9's
//! `parse_type_annotation` reads it. A simple string (one part whose source is its value) is read
//! in place: a triple-quoted one as a parenthesized expression, others as an expression; its nodes
//! map to the exact source bytes. Any other string's value is read as an expression and every node
//! maps to the whole string. A string Ruff refuses is an `ERROR` root.
//!
//! The scope table parses each string it classifies as a type definition (see `scope::python`) and
//! reads the names inside; `parse` reads the table's trees.

use super::offsets::Decode;
use super::{HostMap, PNode, SubTree, semantic};
use crate::code_rule_dsl::language::GrammarDialect;
use crate::code_rule_dsl::value::Value;
use ast_grep_language::LanguageExt;
use std::ops::Range;
use std::sync::OnceLock;

/// tree-sitter's ERROR symbol, which `kind: "ERROR"` names.
pub(crate) const ERROR_KIND: u16 = u16::MAX;

/// Python's hard keywords that tree-sitter-python may read as identifiers.
const KEYWORDS: &[&str] = &["async", "await"];

pub(crate) fn python() -> &'static tree_sitter::Language {
    static PYTHON: OnceLock<tree_sitter::Language> = OnceLock::new();
    PYTHON.get_or_init(|| GrammarDialect::Python.get_ts_language())
}

/// The kind name of a Python symbol id, `ERROR` included.
pub fn kind_name(id: u16) -> &'static str {
    if id == ERROR_KIND {
        return "ERROR";
    }
    python().node_kind_for_id(id).unwrap_or("")
}

/// Parses a plain string literal (no `f`, `b` or `t` prefix) as Ruff parses a string annotation.
/// `offset` shifts the tree's node ranges (the table's synthetic ranges). `None` for a literal
/// whose value is not known.
///
/// A string Ruff's parser refuses is one `ERROR` root. Otherwise the semantic syntax errors Ruff's
/// checker reports in the expression where `host` places the string (`semantic`) are `ERROR` nodes
/// after the expression, children of the root, each over the offending node (the whole string
/// for a complex one) and valued by Ruff's message.
pub(crate) fn parse<'r, S: rerail_lang::code_rule_dsl::tape::direct::Syntax<'r>>(
    node: &S,
    offset: usize,
    host: &semantic::Host<'_>,
) -> Option<SubTree> {
    let decoded = match super::python_string::decode_python(node) {
        Decode::Known(decoded) => decoded,
        Decode::Unknown | Decode::NotString => return None,
    };
    let whole = decoded.host.clone();
    let text = decoded.text.clone();
    let (root, map) = match decoded.simple {
        Some(simple) => (
            expression(&text, simple.triple),
            HostMap::Exact(simple.content as isize),
        ),
        None => (expression(&text, false), HostMap::Whole(whole.clone())),
    };
    let root = match root {
        Some(mut root) => {
            let source_start = |at: usize| match &map {
                HostMap::Exact(delta) => (at as isize + delta).max(0) as usize,
                _ => whole.start,
            };
            for found in semantic::check(&root, &text, host, &source_start) {
                let mut marker = error(found.start, found.end);
                marker.extra = true;
                marker.value = Some(Value::Str(found.message));
                root.children.push(marker);
            }
            root
        }
        None => error(0, text.len()),
    };
    Some(SubTree::new(GRAMMAR, text, offset, root, map))
}

fn error(start: usize, end: usize) -> PNode {
    PNode {
        kind: ERROR_KIND,
        start,
        end,
        named: true,
        error: true,
        extra: false,
        field: 0,
        value: None,
        children: Vec::new(),
    }
}

/// The expression `text` holds, as Ruff's expression mode (or, `parenthesized`, its parenthesized
/// expression mode) reads it; `None` where Ruff reports a syntax error.
pub fn expression(text: &str, parenthesized: bool) -> Option<PNode> {
    // Nothing to read, or (outside parentheses) a first line that is indented.
    if text.trim().is_empty() {
        return None;
    }
    if !parenthesized {
        let first = text
            .split('\n')
            .find(|line| !line.trim().is_empty())
            .unwrap_or_default();
        if first.starts_with([' ', '\t', '\x0c']) {
            return None;
        }
    }
    // The closing parenthesis on a line of its own, so a trailing comment does not hide it.
    let source = if parenthesized {
        format!("({text}\n)")
    } else {
        text.to_owned()
    };
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(python()).ok()?;
    let tree = parser.parse(&source, None)?;
    let module = tree.root_node();
    if module.has_error() {
        return None;
    }
    let mut cursor = module.walk();
    let children: Vec<tree_sitter::Node<'_>> = module
        .children(&mut cursor)
        .filter(|child| child.kind() != "comment")
        .collect();
    // One statement, no `;`.
    let [statement] = children.as_slice() else {
        return None;
    };
    if statement.kind() != "expression_statement" {
        return None;
    }
    let mut cursor = statement.walk();
    let expressions: Vec<tree_sitter::Node<'_>> = statement
        .named_children(&mut cursor)
        .filter(|child| child.kind() != "comment")
        .collect();
    let mut root = match expressions.as_slice() {
        [single] => *single,
        // `a, b` is a tuple.
        [_, _, ..] => *statement,
        [] => return None,
    };
    let shift = usize::from(parenthesized);
    if parenthesized {
        // The parentheses are the mode's, not the text's: what they hold is the expression.
        if root.kind() != "parenthesized_expression" {
            // `(a, b)` reads as a tuple over the added parentheses: Ruff's tuple. Without a comma
            // it holds nothing (only a comment) or a starred expression, which Ruff refuses.
            let mut cursor = root.walk();
            let comma = root.children(&mut cursor).any(|child| child.kind() == ",");
            if root.kind() != "tuple" || !comma {
                return None;
            }
        } else {
            let mut cursor = root.walk();
            let inner: Vec<tree_sitter::Node<'_>> = root
                .named_children(&mut cursor)
                .filter(|child| child.kind() != "comment")
                .collect();
            match inner.as_slice() {
                [single] => root = *single,
                _ => return None,
            }
        }
    }
    if !valid(&root, &source) || (!parenthesized && breaks_line(&root, &source)) {
        return None;
    }
    let clamp = |range: Range<usize>| {
        let start = range.start.saturating_sub(shift).min(text.len());
        let end = range.end.saturating_sub(shift).clamp(start, text.len());
        start..end
    };
    // The root is an `expression_statement` over the whole text holding the expression (Ruff's
    // `ModExpression`), so a rule on the root can reach every node of the expression with `has`.
    if root.kind() == "expression_statement" {
        let mut tuple = convert(root, &clamp);
        tuple.start = 0;
        tuple.end = text.len();
        return Some(tuple);
    }
    Some(PNode {
        kind: python().id_for_node_kind("expression_statement", true),
        start: 0,
        end: text.len(),
        named: true,
        error: false,
        extra: false,
        field: 0,
        value: None,
        children: vec![convert(root, &clamp)],
    })
}

/// Ruff's parser refuses what tree-sitter-python accepts here: a hard keyword as a name, a
/// starred expression, an unparenthesized walrus or assignment expression at the top, a `yield`
/// anywhere but alone in parentheses, `yield from` a starred expression, and `await` of an
/// `await`. (`await` and a parenthesized `yield` parse; Ruff's semantic checks report them.)
fn valid(root: &tree_sitter::Node<'_>, source: &str) -> bool {
    if matches!(
        root.kind(),
        "named_expression" | "list_splat" | "yield" | "assignment" | "augmented_assignment"
    ) {
        return false;
    }
    let mut stack = vec![(*root, 0)];
    while let Some((node, depth)) = stack.pop() {
        // Deeper than a decoded value may nest (`value::MAX_DEPTH`): not read.
        if depth > crate::code_rule_dsl::value::MAX_DEPTH {
            return false;
        }
        let mut cursor = node.walk();
        let named: Vec<tree_sitter::Node<'_>> = node
            .named_children(&mut cursor)
            .filter(|child| child.kind() != "comment")
            .collect();
        match node.kind() {
            "yield" if node.is_named() => {
                let alone = node.parent().is_some_and(|parent| {
                    parent.kind() == "parenthesized_expression" && parent.named_child_count() == 1
                });
                let mut cursor = node.walk();
                let from = node
                    .children(&mut cursor)
                    .any(|token| token.kind() == "from");
                if !alone || (from && named.iter().any(|value| value.kind() == "list_splat")) {
                    return false;
                }
            }
            "await" if named.iter().any(|operand| operand.kind() == "await") => return false,
            "identifier" if KEYWORDS.contains(&&source[node.byte_range()]) => return false,
            _ => {}
        }
        let mut cursor = node.walk();
        stack.extend(node.children(&mut cursor).map(|child| (child, depth + 1)));
    }
    true
}

/// Whether a line ends inside the expression outside any bracket: Ruff's expression mode ends the
/// expression there, where tree-sitter-python may read on. A backslash continues the line.
fn breaks_line(root: &tree_sitter::Node<'_>, source: &str) -> bool {
    let mut leaves = Vec::new();
    let mut stack = vec![*root];
    while let Some(node) = stack.pop() {
        if node.child_count() == 0 || node.kind() == "string" {
            leaves.push(node);
            continue;
        }
        let mut cursor = node.walk();
        let children: Vec<_> = node.children(&mut cursor).collect();
        stack.extend(children.into_iter().rev());
    }
    let mut depth = 0usize;
    for pair in leaves.windows(2) {
        let (left, right) = (pair[0], pair[1]);
        match left.kind() {
            "(" | "[" | "{" => depth += 1,
            ")" | "]" | "}" => depth = depth.saturating_sub(1),
            _ => {}
        }
        let gap = &source[left.end_byte()..right.start_byte()];
        if depth == 0 && gap.contains('\n') && !gap.contains("\\\n") && !gap.contains("\\\r") {
            return true;
        }
    }
    false
}

/// A tree-sitter subtree as a sub-tree node, its ranges passed through `clamp`. As a tape is
/// written, no token the grammar implies is kept (decision 0161): the gaps between the stored children
/// say where it was.
fn convert(root: tree_sitter::Node<'_>, clamp: &dyn Fn(Range<usize>) -> Range<usize>) -> PNode {
    let grammar = crate::code_rule_dsl::tape::tokens::TokenGrammar::of_dialect(
        crate::code_rule_dsl::language::GrammarDialect::Python,
    );
    fn node(
        cursor: &mut tree_sitter::TreeCursor<'_>,
        clamp: &dyn Fn(Range<usize>) -> Range<usize>,
        grammar: Option<&crate::code_rule_dsl::tape::tokens::TokenGrammar>,
    ) -> PNode {
        let current = cursor.node();
        let range = clamp(current.byte_range());
        let mut built = PNode {
            kind: current.kind_id(),
            start: range.start,
            end: range.end,
            named: current.is_named(),
            error: false,
            extra: current.is_extra(),
            field: cursor.field_id().map_or(0, |id| id.get()),
            value: None,
            children: Vec::new(),
        };
        let stored = grammar.and_then(|grammar| grammar.stored_children(current));
        if cursor.goto_first_child() {
            let mut at = 0;
            loop {
                if stored
                    .as_ref()
                    .is_none_or(|stored| stored.get(at).copied().unwrap_or(true))
                {
                    built.children.push(node(cursor, clamp, grammar));
                }
                at += 1;
                if !cursor.goto_next_sibling() {
                    break;
                }
            }
            cursor.goto_parent();
        }
        built
    }
    let mut cursor = root.walk();
    node(&mut cursor, clamp, grammar.as_deref())
}

// tests: a test the engine hosts (it reads above this crate; tools/cratify/test-hosts.tsv)

/// The `annotation` grammar (`literal::LiteralGrammar`).
pub(crate) struct AnnotationGrammar;

/// Its handle, which the engine registers (`literal::install`).
pub const GRAMMAR: super::Grammar = super::Grammar::new(&AnnotationGrammar);

impl super::LiteralGrammar for AnnotationGrammar {
    fn name(&self) -> &'static str {
        "annotation"
    }
    fn kinds(&self) -> &'static [&'static str] {
        // Python's own kinds, which the grammar checks when it compiles the rule.
        &[]
    }
    fn host_language(&self) -> crate::code_rule_dsl::language::GrammarDialect {
        crate::code_rule_dsl::language::GrammarDialect::Python
    }
    fn host(&self) -> &'static str {
        "Python literals"
    }
    fn host_kinds(&self) -> &'static [&'static str] {
        &["string", "concatenated_string"]
    }
    fn of_host_syntax(&self) -> bool {
        true
    }
    fn reads_only_the_node(&self) -> bool {
        false
    }
    fn own_kind_id(&self, kind: &str) -> Option<u16> {
        Some(ast_grep_core::language::Language::kind_to_id(
            &crate::code_rule_dsl::language::GrammarDialect::Python,
            kind,
        ))
    }
    fn own_kind_name(&self, id: u16) -> Option<&'static str> {
        Some(kind_name(id))
    }
    fn parse(&self, grammar: super::Grammar, text: &str) -> super::PNode {
        // The scope table parses annotations (`annotation::parse`).
        let _ = grammar;
        super::PNode {
            kind: ERROR_KIND,
            start: 0,
            end: text.len(),
            named: true,
            error: true,
            extra: false,
            field: 0,
            value: None,
            children: Vec::new(),
        }
    }
}
