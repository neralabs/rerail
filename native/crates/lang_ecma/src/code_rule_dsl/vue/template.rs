//! Vue template expressions and regions, matching compiler-dom 3.5.43.

use crate::code_rule_dsl::embed::{
    self,
    host::{Host, HostNode},
};
use crate::code_rule_dsl::language::GrammarDialect;
use crate::code_rule_dsl::tape::{Grammar, TapeImage};
use std::ops::Range;

#[derive(Clone)]
pub enum Arg {
    None,
    Static(Range<usize>),
    Dynamic(Range<usize>),
}
/// A normalized Vue directive.
pub struct Directive<'t> {
    pub node: HostNode<'t>,
    pub name: &'t str,
    pub(crate) arg: Arg,
    pub value: Option<Range<usize>>,
}
fn text<'t>(n: HostNode<'t>, s: &'t str) -> &'t str {
    &s[n.byte_range()]
}
/// `r` without its matching ASCII quotes, compared as bytes: an unquoted value may start or end
/// with a multibyte character (`:title=名前`).
fn unquote(r: Range<usize>, s: &str) -> Range<usize> {
    let bytes = s.as_bytes();
    if r.end - r.start >= 2
        && matches!(
            (bytes[r.start], bytes[r.end - 1]),
            (b'"', b'"') | (b'\'', b'\'')
        )
    {
        r.start + 1..r.end - 1
    } else {
        r
    }
}

/// Whether the start tag child `node` follows its tag name with no byte between, and so belongs
/// to it: HTML's tokenizer, and vue-eslint-parser's, read a tag name up to whitespace, `/` or
/// `>`, but tree-sitter-vue ends `tag_name` at a `.` and reads the rest as `.` shorthand
/// attributes (`<ElTable.TableColumn>` as `ElTable` and `.TableColumn`).
fn in_tag_name(node: HostNode<'_>) -> bool {
    let mut current = node;
    while let Some(previous) = current.prev_named_sibling() {
        if previous.end_byte() != current.start_byte() {
            return false;
        }
        if previous.kind() == "tag_name" {
            return true;
        }
        current = previous;
    }
    false
}

/// The bytes of the tag name `tag_name` starts, as vue-eslint-parser reads it: with the start
/// tag children that belong to it (`in_tag_name`), `ElTable.TableColumn`.
pub(crate) fn tag_name(tag_name: HostNode<'_>) -> Range<usize> {
    let mut end = tag_name;
    while let Some(next) = end.next_named_sibling()
        && next.start_byte() == end.end_byte()
    {
        end = next;
    }
    tag_name.start_byte()..end.end_byte()
}

impl<'t> Directive<'t> {
    /// Reads a grammar directive attribute, including Vue 2 scope aliases: `slot-scope` on any
    /// element, `scope` on a `<template>` only (vue-eslint-parser's reading; `<th scope="col">`
    /// is HTML's attribute). An attribute that belongs to the tag name (`in_tag_name`) is none.
    pub fn read(node: HostNode<'t>, source: &'t str) -> Option<Self> {
        if in_tag_name(node) {
            return None;
        }
        let kind = node.kind();
        if kind == "attribute" {
            let n = node.named_child(0)?;
            let name = text(n, source);
            let on_template = || {
                let start = node.parent()?;
                let tag = start
                    .named_children()
                    .find(|child| child.kind() == "tag_name")?;
                Some(text(tag, source) == "template")
            };
            if name != "slot-scope" && !(name == "scope" && on_template() == Some(true)) {
                return None;
            }
            let value = node.named_child(1).map(|v| unquote(v.byte_range(), source));
            return Some(Self {
                node,
                name,
                arg: Arg::None,
                value,
            });
        }
        if kind != "directive_attribute" {
            return None;
        }
        let children: Vec<_> = node.named_children().collect();
        let dn = children
            .iter()
            .find(|n| n.kind() == "directive_name")
            .copied();
        let prefix = dn.map(|n| text(n, source));
        let name = match prefix {
            Some("v-bind") => "bind",
            Some("v-on") => "on",
            Some("v-slot") => "slot",
            Some(v) if v.starts_with("v-") => &v[2..],
            Some(_) => "",
            None => match source.as_bytes().get(node.start_byte()) {
                Some(b':') | Some(b'.') => "bind",
                Some(b'@') => "on",
                Some(b'#') => "slot",
                _ => "",
            },
        };
        if name.is_empty() {
            return None;
        }
        let dyn_node = children
            .iter()
            .find(|n| n.kind() == "dynamic_directive_value")
            .copied();
        let normal = children
            .iter()
            .find(|n| n.kind() == "directive_value")
            .copied();
        let arg = if let Some(d) = dyn_node {
            // Inside the brackets; error recovery can leave a lone `[` (its `]` missing), whose
            // inside is empty.
            let r = d.byte_range();
            let inner = d.named_child(0).map(|x| x.byte_range()).unwrap_or_else(|| {
                let start = (r.start + 1).min(r.end);
                start..r.end.saturating_sub(1).max(start)
            });
            Arg::Dynamic(inner)
        } else if let Some(v) = normal {
            Arg::Static(v.byte_range())
        } else {
            Arg::None
        };
        let value = children
            .iter()
            .find(|n| n.kind() == "quoted_attribute_value" || n.kind() == "attribute_value")
            .map(|v| unquote(v.byte_range(), source));
        Some(Self {
            node,
            name,
            arg,
            value,
        })
    }
}

/// Result of compiler-core's `parseFor`.
pub(crate) struct ForParse {
    pub(crate) alias: Range<usize>,
    pub(crate) parenthesized: bool,
    /// The value, key and index, as `parseFor` finds them (the oracle's `for-alias` regions).
    #[cfg_attr(not(any(test, feature = "test-hooks")), allow(dead_code))]
    pub(crate) items: Vec<Range<usize>>,
    pub(crate) source: Range<usize>,
}
/// Parses Vue's `in`/`of` syntax with compiler-core's whitespace and iterator rules.
pub(crate) fn parse_for(source: &str, value: Range<usize>) -> Option<ForParse> {
    let v = &source[value.clone()];
    let bytes = v.as_bytes();
    let mut split = None;
    for i in 1..bytes.len().saturating_sub(1) {
        if !bytes[i].is_ascii_alphabetic() {
            continue;
        }
        let mut j = i;
        while j < bytes.len() && bytes[j].is_ascii_alphabetic() {
            j += 1;
        }
        let word = &v[i..j];
        if word != "in" && word != "of" {
            continue;
        }
        if v[..i].chars().last().is_some_and(char::is_whitespace)
            && v[j..].chars().next().is_some_and(char::is_whitespace)
        {
            split = Some((i, j));
            break;
        }
    }
    let (a, b) = split?;
    let alias = value.start..value.start + a;
    let src = value.start + b..value.end;
    if source[src.clone()].trim().is_empty() {
        return None;
    }
    let raw = &source[alias.clone()];
    let t = raw.trim();
    let parenthesized = t.starts_with('(') && t.ends_with(')');
    let inner = if parenthesized { &t[1..t.len() - 1] } else { t };
    let base = alias.start + raw.find(t).unwrap_or(0) + usize::from(parenthesized);
    let mut items = Vec::new();
    let mut last = 0;
    let mut depth = 0;
    for (i, ch) in inner.char_indices() {
        match ch {
            '(' | '{' | '[' => depth += 1,
            ')' | '}' | ']' => depth -= 1,
            ',' if depth == 0 => {
                let q = inner[last..i].trim();
                if !q.is_empty() {
                    let st = base + last + inner[last..i].find(q).unwrap_or(0);
                    items.push(st..st + q.len());
                }
                last = i + 1;
            }
            _ => {}
        }
    }
    let q = inner[last..].trim();
    if !q.is_empty() {
        let st = base + last + inner[last..].find(q).unwrap_or(0);
        items.push(st..st + q.len());
    }
    Some(ForParse {
        alias,
        parenthesized,
        items,
        source: src,
    })
}
/// How compiler-dom treats a directive expression.
pub enum Parse {
    /// An expression (the oracle's regions; the view writes expressions without asking).
    #[cfg_attr(not(any(test, feature = "test-hooks")), allow(dead_code))]
    Expression,
    /// Parameters (the oracle's regions).
    #[cfg_attr(not(any(test, feature = "test-hooks")), allow(dead_code))]
    Params,
    HandlerMember,
    HandlerFunction,
    Statements,
}
/// Classifies a `v-on` value with an argument as compiler-core 3.5.43's `transformOn` does: a
/// member expression or identifier other than `undefined` (`isMemberExpression`) is a handler Vue
/// calls with the event, a function or arrow expression (`isFnExpression`) is the handler itself,
/// anything else (a call, an assignment, several statements, text that is no expression) runs as
/// inline statements. Both checks look through parentheses and TypeScript's `as`, `satisfies`,
/// `!`, `<T>x` and `x<T>` (`unwrapTSNode`).
pub(crate) fn handler(text: &str, dialect: GrammarDialect, budget: &dyn Fn() -> bool) -> Parse {
    // The newline keeps a trailing `//` comment from swallowing the `)`.
    let wrapped = format!("({text}\n)");
    let Ok(grammar) = Grammar::embedded(dialect) else {
        return Parse::Statements;
    };
    let tape = match embed::Parse::read(dialect, &wrapped, budget) {
        // The lean parser refuses every syntax error.
        Some(embed::Parse::Tape(tape)) => tape,
        Some(embed::Parse::Tree(tree)) if !tree.root_node().has_error() => {
            match TapeImage::encode_tree_image(tree.root_node(), &grammar, &wrapped, None, &budget)
            {
                Ok(tape) => tape,
                Err(_) => return Parse::Statements,
            }
        }
        _ => return Parse::Statements,
    };
    let cache = tape.own_cache();
    Host::new(&tape, &grammar, cache.as_ref())
        .root()
        .map_or(Parse::Statements, |root| classified(root, &wrapped))
}

/// `handler`'s classes, read off the tape of `({text}\n)` whose root is `root`.
fn classified(root: HostNode<'_>, wrapped: &str) -> Parse {
    let mut statements = root.named_children();
    let (Some(statement), None) = (statements.next(), statements.next()) else {
        return Parse::Statements;
    };
    let Some(mut expression) = Some(statement)
        .filter(|statement| statement.kind() == "expression_statement")
        .and_then(|statement| statement.named_child(0))
    else {
        return Parse::Statements;
    };
    while let Some(inner) = unwrapped(expression) {
        expression = inner;
    }
    match expression.kind() {
        "identifier" if &wrapped[expression.byte_range()] != "undefined" => Parse::HandlerMember,
        "member_expression" | "subscript_expression" => Parse::HandlerMember,
        "arrow_function" | "function_expression" | "function" => Parse::HandlerFunction,
        _ => Parse::Statements,
    }
}

/// The expression a parenthesized expression or a TypeScript wrapper (`unwrapTSNode`) holds.
fn unwrapped(node: HostNode<'_>) -> Option<HostNode<'_>> {
    let mut operands = node
        .named_children()
        .filter(|child| child.kind() != "comment");
    match node.kind() {
        "parenthesized_expression"
        | "as_expression"
        | "satisfies_expression"
        | "non_null_expression"
        | "instantiation_expression" => operands.next(),
        // `<T>x`: the type comes first.
        "type_assertion" => operands.last(),
        _ => None,
    }
}

/// A template expression as the view oracle lists it.
#[cfg(any(test, feature = "test-hooks"))]
pub struct Region {
    pub kind: String,
    pub range: Range<usize>,
    pub parse: Parse,
}
/// The template's expressions as the view oracle lists them, sorted.
#[cfg(any(test, feature = "test-hooks"))]
pub fn regions(root: HostNode<'_>, source: &str, dialect: GrammarDialect) -> Vec<Region> {
    let mut out = Vec::new();
    fn trim(r: Range<usize>, s: &str) -> Option<Range<usize>> {
        let t = s[r.clone()].trim();
        if t.is_empty() {
            None
        } else {
            let a = s[r.clone()].find(t)?;
            Some(r.start + a..r.start + a + t.len())
        }
    }
    fn walk(n: HostNode<'_>, s: &str, d: GrammarDialect, o: &mut Vec<Region>) {
        if n.kind() == "interpolation"
            && let Some(x) = n.named_child(0)
            && let Some(r) = trim(x.byte_range(), s)
        {
            o.push(Region {
                kind: "interpolation".into(),
                range: r,
                parse: Parse::Expression,
            });
        }
        if (n.kind() == "directive_attribute" || n.kind() == "attribute")
            && let Some(di) = Directive::read(n, s)
        {
            if let Arg::Dynamic(r) = &di.arg {
                o.push(Region {
                    kind: "dynamic-arg".into(),
                    range: r.clone(),
                    parse: Parse::Expression,
                });
            }
            if let Some(v) = di.value.and_then(|r| trim(r, s)) {
                if di.name == "for" {
                    if let Some(f) = parse_for(s, v.clone()) {
                        for r in f.items {
                            o.push(Region {
                                kind: "for-alias".into(),
                                range: r,
                                parse: Parse::Params,
                            });
                        }
                        if let Some(sr) = trim(f.source, s) {
                            o.push(Region {
                                kind: "for-source".into(),
                                range: sr,
                                parse: Parse::Expression,
                            });
                        }
                    }
                } else {
                    let (kind, parse) =
                        if di.name == "slot" || di.name == "slot-scope" || di.name == "scope" {
                            ("slot-params".to_string(), Parse::Params)
                        } else if di.name == "on" && matches!(di.arg, Arg::None) {
                            ("on".to_string(), Parse::Expression)
                        } else if di.name == "on" {
                            ("on".to_string(), handler(&s[v.clone()], d, &|| false))
                        } else {
                            (di.name.to_string(), Parse::Expression)
                        };
                    o.push(Region {
                        kind,
                        range: v,
                        parse,
                    });
                }
            }
        }
        for x in n.named_children() {
            walk(x, s, d, o);
        }
    }
    walk(root, source, dialect, &mut out);
    out.sort_by_key(|r| (r.range.start, r.range.end));
    out
}
#[cfg(test)]
pub mod tests {
    use super::*;
    #[test]
    fn for_cases() {
        assert!(parse_for("item in items", 0..13).is_some());
        assert!(parse_for("n in 10", 0..7).is_some());
    }

    /// Each handler is classified as compiler-core does, from the lean parser's tape, and the same
    /// from tree-sitter's.
    #[test]
    fn handlers() {
        use GrammarDialect::{JavaScript, TypeScript};
        for (text, dialect, member, function) in [
            ("foo", JavaScript, true, false),
            ("a.b?.c", JavaScript, true, false),
            ("a[b == c]", JavaScript, true, false),
            ("(foo)", JavaScript, true, false),
            ("foo as any", TypeScript, true, false),
            ("foo satisfies Handler", TypeScript, true, false),
            ("foo!", TypeScript, true, false),
            ("<Handler>foo", TypeScript, true, false),
            ("go<Event>", TypeScript, true, false),
            ("undefined", JavaScript, false, false),
            ("() => x", JavaScript, false, true),
            ("async (e) => go(e)", JavaScript, false, true),
            ("function (e) { go(e) }", JavaScript, false, true),
            ("(e: Event) => go(e)", TypeScript, false, true),
            ("foo()", JavaScript, false, false),
            ("list.map(x => x)", JavaScript, false, false),
            ("a = b", JavaScript, false, false),
            ("a++; b()", JavaScript, false, false),
            ("foo // comment", JavaScript, true, false),
            ("/* c */ foo", JavaScript, true, false),
            ("a b", JavaScript, false, false),
        ] {
            let parse = handler(text, dialect, &|| false);
            assert_eq!(
                (
                    matches!(parse, Parse::HandlerMember),
                    matches!(parse, Parse::HandlerFunction)
                ),
                (member, function),
                "{text}"
            );
            let wrapped = format!("({text}\n)");
            let grammar = Grammar::embedded(dialect).expect("grammar");
            let tree = embed::Parse::tree_sitter(dialect, &wrapped).expect("a tree");
            let read = embed::Parse::read(dialect, &wrapped, &|| false).expect("read");
            assert_eq!(
                read.is_lean(),
                !tree.root_node().has_error(),
                "the lean parser reads {text:?}"
            );
            if tree.root_node().has_error() {
                continue;
            }
            let tape =
                TapeImage::encode_tree_image(tree.root_node(), &grammar, &wrapped, None, &|| false)
                    .expect("a tape");
            // Read in a batch of its own: a 16z tape's blocks decoded into a cache made for it.
            let cache = tape.own_cache();
            let from_tree = classified(
                Host::new(&tape, &grammar, cache.as_ref())
                    .root()
                    .expect("a root"),
                &wrapped,
            );
            assert_eq!(
                std::mem::discriminant(&from_tree),
                std::mem::discriminant(&parse),
                "{text}"
            );
        }
    }
}
