//! An UglyKL kernel (`languages/uglykl.json`): its own tape is the C preprocessor's (`rerail_c_pp::tape`: its
//! directives, conditional groups, code lines and tokens), and the program it embeds (`Via::Preprocessed`, dialect
//! `uglykl-expanded`) is its expansion as the CPU's vector path reads it (`rerail_ukl::Preprocess::vector`, the UKL
//! library's carried headers), parsed as C by the lean parser from the preprocessor's own tokens
//! (`rerail_c_lean::tape_of_tokens_into`), as the UglyKL branches read a kernel before they lower it.
//!
//! The expansion's every stretch stands for the kernel's bytes it came from (`Expanded::origins`): the kernel's own,
//! copied; a macro call's, for its expansion (the outermost call written in the kernel); an `#include`'s, for a
//! header's text. A rule over the expansion reports at the kernel's lines. A kernel includes the library headers it
//! uses (`<ukl/...>`); nothing else is read, so a header the library does not carry is missing and the kernel embeds
//! no program.
//!
//! A kernel's builds (`UKL_BUILD(name, "DEFINES")`, `rerail_ukl::declared`) are programs too: one expansion with each
//! build's defines, standing at its `UKL_BUILD` line (that line's `code` node), beside the expansion without any, which
//! stands at the kernel's root. A rule reads a build's kernels from the program at its line: the build is the line's
//! name.

use crate::code_rule_dsl::embed::host::HostNode;
use crate::code_rule_dsl::embed::segments::SegmentMap;
use crate::code_rule_dsl::embed::{Embedder, Parse, Program};
use crate::code_rule_dsl::language::GrammarDialect;
use crate::code_rule_dsl::tape::{FileImage, Grammar, OwnTable, Source, TapeImage, TemplateError, TreeParser, Visit, checked};

/// How a kernel's bytes are read: as C++20 with GNU's extensions, as the vector path's preprocessing reads them
/// (`rerail_ukl`'s pass, every backend but OpenCL's).
fn options() -> rerail_c_lean::pp::Options {
    rerail_c_lean::pp::Options::cpp(20, true)
}

/// The kernel's tree parser: its preprocessor tape.
pub struct Kernel;

impl TreeParser for Kernel {
    fn parse(&self, grammar: &Grammar, source: &Source<'_>, budget: &dyn Fn() -> bool) -> Option<Result<FileImage, TemplateError>> {
        if grammar.lang != GrammarDialect::Uglykl {
            return None;
        }
        let encode = || -> Result<TapeImage, String> {
            checked(&budget)?;
            if source.len() >= u32::MAX as usize / 2 {
                return Err("source exceeds tape range".into());
            }
            TapeImage::walked(grammar, source, source.len() / 4 + 16, &budget, |out| {
                let mut open: Vec<u32> = Vec::new();
                rerail_c_pp::tape::walk(source.as_bytes(), options(), &mut |step| {
                    match step {
                        // Kinds are numbered from 1 here (`kinds`: 0 is no kind), fields as the tape's; a field above the
                        // kind's 10 bits (`Visit::kf`).
                        Some((kind, field, start, end)) => {
                            let visit = Visit { kf: (kind + 1) | (field << 10), start, end, extra: false, error: false, missing: false, kind_alias: None };
                            let at = out.open(visit, open.last().copied(), &[])?;
                            open.push(at);
                        }
                        None => {
                            open.pop();
                            out.close();
                        }
                    }
                    Ok(())
                })
            })
        };
        Some(encode().map(|image| FileImage::single(image, source)).map_err(TemplateError::Encode))
    }

    /// The preprocessor tape's kinds and fields (`rerail_c_pp::tape::{KINDS, FIELDS}`), every kind named.
    fn kinds(&self) -> Option<OwnTable> {
        static TABLE: std::sync::OnceLock<OwnTable> = std::sync::OnceLock::new();
        Some(*TABLE.get_or_init(|| {
            let leak = |names: &[&'static str]| -> &'static [&'static str] { Box::leak(std::iter::once("").chain(names.iter().copied()).collect::<Vec<_>>().into_boxed_slice()) };
            let kinds = leak(rerail_c_pp::tape::KINDS);
            (kinds, kinds.len() as u16, leak(rerail_c_pp::tape::FIELDS))
        }))
    }
}

/// The embedder of `Via::Preprocessed`: the kernel's expansion.
pub struct Preprocessed;

/// The kernel's path as the preprocessor reads it: its own includes (`"..."`) are none of the library's.
const MAIN: &str = "/<kernel>/kernel.uglykl";

/// The kernel's name as its builds are declared (`declared::declarations_of`).
const NAME: &str = "kernel.uglykl";

impl Embedder for Preprocessed {
    fn build(&self, _root: HostNode<'_>, source: &str, budget: &dyn Fn() -> bool) -> Option<Program> {
        expansion(source, &[], None, budget)
    }

    /// The expansion without a build's defines, then each build's the kernel declares (one written in it: a build is
    /// declared by `UKL_BUILD`, so a kernel without the word declares none and is not preprocessed again).
    fn build_all(&self, root: HostNode<'_>, source: &str, budget: &dyn Fn() -> bool) -> Vec<Program> {
        let mut out: Vec<Program> = self.build(root, source, budget).into_iter().collect();
        if !source.contains("UKL_BUILD") {
            return out;
        }
        let Ok(declared) = rerail_ukl::declared::declarations_of(NAME, source) else { return out };
        let here = format!("{}{NAME}", rerail_ukl::declared::SOURCES);
        for b in declared.builds.iter().filter(|b| b.file == here) {
            let Some(line) = line_bytes(source, b.line) else { continue };
            out.extend(expansion(source, &b.defines, Some(line), budget));
        }
        out
    }
}

/// The bytes of line `line` (from 1) of `source`, without its end.
fn line_bytes(source: &str, line: u32) -> Option<std::ops::Range<usize>> {
    let start = if line <= 1 { 0 } else { source.match_indices('\n').nth(line as usize - 2)?.0 + 1 };
    let end = source[start..].find('\n').map_or(source.len(), |k| start + k);
    (start < end).then_some(start..end)
}

/// The kernel's expansion with `defines` (a build's; none: the kernel's own), standing at `at` (a build's line; `None`:
/// the kernel's root).
fn expansion(source: &str, defines: &[(String, Option<String>)], at: Option<std::ops::Range<usize>>, budget: &dyn Fn() -> bool) -> Option<Program> {
    let mut p = rerail_ukl::Preprocess::vector().file(MAIN, source);
    for (n, v) in defines {
        p = p.define(n, v.as_deref());
    }
    let (x, paths) = p.expanded(MAIN).ok()?;
    let main = paths.iter().position(|p| p == MAIN)? as u32;
    let text = String::from_utf8(x.text.clone()).ok()?;
    let mut segments = segments(&x, main, &text, source);
    segments.index();
    let dialect = GrammarDialect::UglyklExpanded;
    let grammar = Grammar::embedded(dialect).ok()?;
    let read = rerail_c_lean::tape_of_tokens_into(text.as_bytes(), &x.toks, rerail_c_lean::Dialect::C, &mut super::formats::lean_named(&grammar, &Source::from(text.as_str()), budget, rerail_c_lean::names));
    let parse = match read {
        Ok(Ok(tape)) => Parse::Tape(tape),
        // A unit the lean parser refuses is tree-sitter's, as any C file's is.
        _ => Parse::read_program(dialect, &text, &segments, budget)?,
    };
    Some(Program { dialect, parse, text, segments, host_errors: Vec::new(), at })
}

/// Where each stretch of the expansion `x` stands in the kernel `source` (file `main`).
fn segments(x: &rerail_c_pp::tokens::Expanded, main: u32, text: &str, source: &str) -> SegmentMap {
    let mut map = SegmentMap::new();
    let len = x.text.len();
    // An `#include`'s line in the kernel, for a header file `file`'s text: the includes followed to the kernel's.
    let include = |mut file: u32| -> Option<std::ops::Range<usize>> {
        loop {
            let (from, at) = (*x.included.get(file as usize)?)?;
            if from == main {
                let at = source.floor_char_boundary((at as usize).min(source.len()));
                let end = source[at..].find('\n').map_or(source.len(), |k| at + k);
                return Some(at..end);
            }
            file = from;
        }
    };
    let mut last = 0..0;
    for (k, o) in x.origins.iter().enumerate() {
        let (at, end) = (o.at as usize, x.origins.get(k + 1).map_or(len, |n| n.at as usize));
        if at >= end || !text.is_char_boundary(at) || !text.is_char_boundary(end) {
            continue;
        }
        let (anchor, copied) = if o.exp == 0 && o.file == main {
            let from = source.floor_char_boundary((o.off as usize).min(source.len()));
            let to = source.ceil_char_boundary((from + (end - at)).min(source.len()));
            let copied = to - from == end - at && x.text[at..end] == source.as_bytes()[from..to];
            (from..to, copied)
        } else if o.exp == 0 {
            (include(o.file).unwrap_or(last.clone()), false)
        } else if o.exp == rerail_c_pp::tokens::MADE {
            (last.clone(), false)
        } else {
            // The outermost call: written in the kernel, or in a header the kernel includes.
            let call = |e: u32| e.checked_sub(1).and_then(|i| x.calls.get(i as usize)).copied();
            let mut c = call(o.exp);
            while let Some(p) = c.filter(|c| c.parent != 0) {
                c = call(p.parent);
            }
            match c {
                Some(c) if c.file == main => {
                    let from = source.floor_char_boundary((c.start as usize).min(source.len()));
                    let to = source.ceil_char_boundary((c.end as usize).min(source.len())).max(from);
                    (from..to, false)
                }
                Some(c) => (include(c.file).unwrap_or(last.clone()), false),
                None => (last.clone(), false),
            }
        };
        map.push(at, end, anchor.clone(), copied, false);
        last = anchor;
    }
    map
}

#[cfg(test)]
mod tests {
    /// Every UglyKL kernel in the tree, expanded as its program is (`Preprocessed`), reads with the lean parser: none
    /// falls back to tree-sitter's. A refusal names the kernel and the expansion's text where it stopped.
    #[test]
    fn every_kernel_in_the_tree_reads_with_the_lean_parser() {
        let root = &format!("{}/../../..", std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
        let mut kernels = Vec::new();
        let mut dirs = vec![std::path::PathBuf::from(root)];
        while let Some(d) = dirs.pop() {
            let Ok(entries) = std::fs::read_dir(&d) else { continue };
            for e in entries.flatten() {
                let (p, name) = (e.path(), e.file_name().to_string_lossy().into_owned());
                if name.starts_with('.') || ["target", "node_modules", "tmp", "vendor"].contains(&name.as_str()) {
                    continue;
                }
                if e.file_type().is_ok_and(|t| t.is_dir()) {
                    dirs.push(p);
                } else if name.ends_with(".uglykl") {
                    kernels.push(p);
                }
            }
        }
        kernels.sort();
        assert!(kernels.len() > 20, "the tree's kernels: {}", kernels.len());
        let mut refused = Vec::new();
        let mut builds = 0;
        for k in &kernels {
            let source = std::fs::read_to_string(k).unwrap();
            // The kernel's expansion, and each of its builds' (`UKL_BUILD`): every program it embeds.
            let mut defines: Vec<Vec<(String, Option<String>)>> = vec![Vec::new()];
            if source.contains("UKL_BUILD") {
                let declared = rerail_ukl::declared::declarations_of(super::NAME, &source).unwrap_or_else(|e| panic!("{}: {e}", k.display()));
                builds += declared.builds.len();
                defines.extend(declared.builds.into_iter().map(|b| b.defines));
            }
            for d in &defines {
                let mut p = rerail_ukl::Preprocess::vector().file(super::MAIN, source.as_str());
                for (n, v) in d {
                    p = p.define(n, v.as_deref());
                }
                let Ok((x, _)) = p.expanded(super::MAIN) else { continue };
                if let Err(r) = rerail_c_lean::tape_of_tokens(&x.text, &x.toks, rerail_c_lean::Dialect::C) {
                    let at = match r {
                        rerail_c_lean::Refusal::Parse(p) | rerail_c_lean::Refusal::Lex(p) => p as usize,
                        rerail_c_lean::Refusal::TooLarge | rerail_c_lean::Refusal::Stopped(_) => 0,
                    };
                    let text = String::from_utf8_lossy(&x.text[at.saturating_sub(160)..(at + 80).min(x.text.len())]).into_owned();
                    refused.push(format!("{} {d:?}: {r:?}\n  ...{}", k.display(), text.replace('\n', "\n  ")));
                }
            }
        }
        assert!(builds > 0, "no kernel in the tree declares a build: the runtime's sweep does (`UKL_BUILD(sweep, ...)`)");
        assert!(refused.is_empty(), "{} of {} kernels the lean parser refuses:\n{}", refused.len(), kernels.len(), refused.join("\n"));
    }
}
