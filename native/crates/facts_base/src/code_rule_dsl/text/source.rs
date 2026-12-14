//! How a rule spells a text test, and its parse to one syntax tree (`regex_syntax`'s HIR) whatever
//! the spelling. A new spelling is a variant here and its case in `Source::parse`.

use super::Error;
use regex_syntax::hir::Hir;

/// A test's spelling.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[allow(dead_code, reason = "the framework's spellings: `Glob` and `OneOf` have no rule front end yet")]
pub enum Spelling {
    /// Rust `regex` syntax, as the `regex` crate reads it (W's matcher reads the same), with
    /// backreferences beyond it (`value.regex`, `value::text_regex`).
    Regex(String),
    /// A glob over a name or a string: `*` and `?` match any characters, `/` included.
    Glob(String),
    /// A glob over a path: `*`, `?` and `[…]` stay in one segment, `**` crosses segments
    /// (`logic::strings`'s `@glob`).
    PathGlob(String),
    Prefix(String),
    Suffix(String),
    Contains(String),
    Equal(String),
    /// Any of these strings, exactly.
    OneOf(Vec<String>),
}

/// A test: its spelling, and whether it ignores case.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Source {
    pub(in crate::code_rule_dsl) spelling: Spelling,
    pub(in crate::code_rule_dsl) fold_case: bool,
}

/// A parsed test: a regular language, or a pattern only a backtracking engine runs.
pub(super) enum Parsed {
    Regular(Hir),
    Backtracking(String),
}

impl Source {
    pub fn regex(pattern: impl Into<String>) -> Self {
        Self { spelling: Spelling::Regex(pattern.into()), fold_case: false }
    }

    pub fn of(spelling: Spelling) -> Self {
        Self { spelling, fold_case: false }
    }

    pub(in crate::code_rule_dsl) fn folded(mut self) -> Self {
        self.fold_case = true;
        self
    }

    pub(super) fn parse(&self) -> Result<Parsed, Error> {
        let literal = |s: &str| regex_syntax::escape(s);
        let regex = match &self.spelling {
            Spelling::Regex(pattern) => {
                return match parse(pattern, self.fold_case) {
                    Ok(hir) => Ok(Parsed::Regular(hir)),
                    Err(error) => match crate::code_rule_dsl::value::text_regex::TextRegex::new(pattern) {
                        Some(crate::code_rule_dsl::value::text_regex::TextRegex::Backreferences(_)) => {
                            Ok(Parsed::Backtracking(if self.fold_case { format!("(?i){pattern}") } else { pattern.clone() }))
                        }
                        _ => Err(error),
                    },
                };
            }
            Spelling::Glob(glob) | Spelling::PathGlob(glob) => {
                let path = matches!(self.spelling, Spelling::PathGlob(_));
                // globset refuses nested alternatives (`{{versioned,}x,y}`): they are expanded to one level first.
                let flat = flatten_braces(glob);
                let glob = flat.as_deref().unwrap_or(glob);
                let built = globset::GlobBuilder::new(glob)
                    .literal_separator(path)
                    .case_insensitive(self.fold_case)
                    .build()
                    .map_err(|e| Error(format!("glob {glob:?}: {e}")))?;
                // globset's regex reads bytes (`(?-u)`); the case is folded in it already.
                return parse_bytes(built.regex()).map(Parsed::Regular);
            }
            Spelling::Prefix(s) => format!("^{}", literal(s)),
            Spelling::Suffix(s) => format!("{}$", literal(s)),
            Spelling::Contains(s) => literal(s),
            Spelling::Equal(s) => format!("^{}$", literal(s)),
            Spelling::OneOf(strings) if strings.is_empty() => "[^\\s\\S]".to_owned(),
            Spelling::OneOf(strings) => format!("^(?:{})$", strings.iter().map(|s| literal(s)).collect::<Vec<_>>().join("|")),
        };
        parse(&regex, self.fold_case).map(Parsed::Regular)
    }
}

/// A compiled path glob matcher (`Spelling::PathGlob`: nested braces flattened, `*` within one path segment).
#[derive(Clone)]
pub struct CompiledPathGlob(std::sync::Arc<globset::GlobMatcher>);

impl CompiledPathGlob {
    #[inline]
    pub fn is_match(&self, text: &str) -> bool {
        self.0.is_match(text)
    }
}

/// Run-local cache of compiled path globs (decision 0442: no process-global state). Avoids rebuilding a
/// `globset::GlobMatcher` (and determinizing its dense DFA) on every file / row check.
#[derive(Default)]
struct SharedPathGlobs(std::sync::RwLock<std::collections::HashMap<String, Option<CompiledPathGlob>>>);

/// Compiles `glob` once per run and returns its cached matcher (`None` if `glob` is invalid).
pub fn compile_path_glob(glob: &str) -> Option<CompiledPathGlob> {
    let shared = crate::code_rule_dsl::logic::profile::shared::<SharedPathGlobs>();
    if let Some(hit) = shared.0.read().unwrap_or_else(|p| p.into_inner()).get(glob) {
        return hit.clone();
    }
    let flat = flatten_braces(glob);
    let pat = flat.as_deref().unwrap_or(glob);
    let built = globset::GlobBuilder::new(pat)
        .literal_separator(true)
        .build()
        .ok()
        .map(|g| CompiledPathGlob(std::sync::Arc::new(g.compile_matcher())));
    let mut guard = shared.0.write().unwrap_or_else(|p| p.into_inner());
    guard.entry(glob.to_owned()).or_insert_with(|| built.clone()).clone()
}

/// Whether `text` matches path glob `glob` as a rule's `glob(glob, p)` tests it (`Spelling::PathGlob`: nested braces
/// flattened, `*` within one part of the path).
pub fn path_glob_matches(glob: &str, text: &str) -> bool {
    compile_path_glob(glob).is_some_and(|m| m.is_match(text))
}

/// A glob with nested `{…}` as one level of alternatives: `{{a,}b,c}d` is `{abd,bd,cd}`. `None` when no braces
/// nest (or they do not balance), so the glob is used as written. `[…]` and `\x` are copied as they are.
fn flatten_braces(glob: &str) -> Option<String> {
    let (mut depth, mut deepest, mut class) = (0usize, 0usize, false);
    let mut chars = glob.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                chars.next();
            }
            '[' if !class => class = true,
            ']' if class => class = false,
            '{' if !class => {
                depth += 1;
                deepest = deepest.max(depth);
            }
            '}' if !class => depth = depth.checked_sub(1)?,
            _ => {}
        }
    }
    if deepest < 2 || depth != 0 {
        return None;
    }
    // Each alternative of `s` (`{…}` expanded), read up to the end or an unmatched `,`/`}` when `inner`.
    fn expand(s: &[char], i: &mut usize, inner: bool) -> Vec<String> {
        let mut alts = vec![String::new()];
        let mut out: Vec<String> = Vec::new();
        let mut class = false;
        while *i < s.len() {
            let c = s[*i];
            match c {
                '\\' => {
                    let esc: String = s[*i..(*i + 2).min(s.len())].iter().collect();
                    alts.iter_mut().for_each(|a| a.push_str(&esc));
                    *i += 2;
                    continue;
                }
                '[' if !class => class = true,
                ']' if class => class = false,
                '{' if !class => {
                    *i += 1;
                    let mut choices = Vec::new();
                    loop {
                        choices.extend(expand(s, i, true));
                        let end = s.get(*i).copied();
                        *i += 1;
                        if end != Some(',') {
                            break;
                        }
                    }
                    alts = alts.iter().flat_map(|a| choices.iter().map(move |ch| format!("{a}{ch}"))).collect();
                    continue;
                }
                ',' | '}' if inner && !class => {
                    out.extend(alts);
                    return out;
                }
                // A bare `,` outside every `{…}` is a literal one, escaped once the alternatives are joined.
                ',' if !class => {
                    alts.iter_mut().for_each(|a| a.push_str("\\,"));
                    *i += 1;
                    continue;
                }
                _ => {}
            }
            alts.iter_mut().for_each(|a| a.push(c));
            *i += 1;
        }
        out.extend(alts);
        out
    }
    let chars: Vec<char> = glob.chars().collect();
    let alts = expand(&chars, &mut 0, false);
    Some(format!("{{{}}}", alts.join(",")))
}

fn parse(pattern: &str, fold_case: bool) -> Result<Hir, Error> {
    regex_syntax::ParserBuilder::new()
        .case_insensitive(fold_case)
        .build()
        .parse(pattern)
        .map_err(|e| Error(format!("regex {pattern:?}: {e}")))
}

/// A globset regex, read as globset itself reads it: `.` matches a line break too, so `**` (and `*`, `?` of a
/// non-path glob) spans the lines of a multi-line text. globset's string carries no `(?s)`; its own matcher sets
/// the flag (`new_regex`). Without it, `glob("**", n)` failed on any node whose text has a newline.
fn parse_bytes(pattern: &str) -> Result<Hir, Error> {
    regex_syntax::ParserBuilder::new()
        .utf8(false)
        .dot_matches_new_line(true)
        .build()
        .parse(pattern)
        .map_err(|e| Error(format!("glob regex {pattern:?}: {e}")))
}
