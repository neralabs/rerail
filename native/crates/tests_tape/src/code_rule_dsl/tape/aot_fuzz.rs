//! Differential fuzzing and parity oracles for all `.bitlex`-generated AOT parsers:
//! - `aot-json` (`rerail-json-aot`, from `json-simdjson.bitlex`)
//! - `aot-kotlin` (`rerail-kotlin-aot`, from `kotlin.bitlex`)
//! - `aot-python` (`rerail-python-aot`, from `python.bitlex`)
//! - `aot-rr` (`rerail-rr-aot`, from `rr.bitlex`)
//! - `aot-uglycl` (`rerail-uglycl`, from `uglycl.bitlex`)
//!
//! Each target checks:
//! 1. Tier 1 serial (`lex`) vs. parallel chunked (`lex_chunked`) parity across 1-, 2-, and 3-block
//!    chunk boundaries (and `strata` SIMD lexer parity for Python).
//! 2. Tier 2 CPU vs. device single-loop parity (`rr_aot::parse` vs. `rr_aot::parse_loop`).
//! 3. Full AST/tape parity against tree-sitter (or the `.rerail` lean oracle / UglyCL structural
//!    invariants) whenever the AOT parser accepts the input.
//! 4. Valid-vs-malformed fallback telemetry (`(valid_syntax, fell_back)`).

use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AotTarget {
    Json,
    Kotlin,
    Python,
    Rr,
    Uglycl,
}

impl AotTarget {
    pub(super) const ALL: &'static [Self] = &[
        Self::Json,
        Self::Kotlin,
        Self::Python,
        Self::Rr,
        Self::Uglycl,
    ];

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Json => "aot-json",
            Self::Kotlin => "aot-kotlin",
            Self::Python => "aot-python",
            Self::Rr => "aot-rr",
            Self::Uglycl => "aot-uglycl",
        }
    }

    pub(super) fn from_label(label: &str) -> Option<Self> {
        match label {
            "aot-json" => Some(Self::Json),
            "aot-kotlin" => Some(Self::Kotlin),
            "aot-python" => Some(Self::Python),
            "aot-rr" => Some(Self::Rr),
            "aot-uglycl" => Some(Self::Uglycl),
            _ => None,
        }
    }
}

/// Run all differential, chunked-lexing, and parity checks for `target` on `text`.
/// Returns `Ok((valid_syntax, fell_back))` on success, or `Err(diagnostic)` on any mismatch.
pub(super) fn check_aot(target: AotTarget, text: &str) -> Result<(bool, bool), String> {
    match target {
        AotTarget::Json => check_aot_json(text),
        AotTarget::Kotlin => check_aot_kotlin(text),
        AotTarget::Python => check_aot_python(text),
        AotTarget::Rr => check_aot_rr(text),
        AotTarget::Uglycl => check_aot_uglycl(text),
    }
}

fn check_aot_json(text: &str) -> Result<(bool, bool), String> {
    let bytes = text.as_bytes();
    let n = bytes.len();
    let buf = rerail_json_aot::padded(bytes);

    // 1. Tier 1 serial vs. chunked parity across 64-byte SIMD block edges.
    let want = rerail_json_aot::lex(&buf, n);
    for blocks in [1, 2, 3] {
        let got = rerail_json_aot::lex_chunked(&buf, n, blocks);
        if got.refused != want.refused {
            return Err(format!(
                "aot-json lex_chunked({blocks}): refused={}, serial={}",
                got.refused, want.refused
            ));
        }
        if !want.refused && (got.count != want.count || got.starts != want.starts) {
            return Err(format!(
                "aot-json lex_chunked({blocks}): records differ from serial lex (count {} vs {})",
                got.count, want.count
            ));
        }
    }

    // 2. Tier 2 parse + format-16 round-trip + tree-sitter JSON parity.
    let valid = serde_json::from_str::<serde_json::Value>(text).is_ok();
    let grammar = Grammar::embedded(GrammarDialect::Json).map_err(|e| format!("grammar: {e:?}"))?;
    let fell_back = formats::as_run(Format::F16, || -> Result<bool, String> {
        let Some(finished) = crate::code_rule_dsl::transducer::packed::json_parser::image(text, None)
        else {
            return Ok(true);
        };
        let image = TapeImage::written_16(finished, GrammarDialect::Json, text, None, &|| false)?;
        let restored = TapeImage::from_bytes(&image.to_bytes()?, &grammar)?;
        let doc = TapeDoc::restore(
            Arc::new(text.to_owned().into()),
            grammar.clone(),
            &restored,
            &|| false,
        )?;
        let view = language::parse_input(GrammarDialect::Json, text);
        let tree = StrDoc::new(&view, GrammarDialect::Json);
        // `json_aot` intentionally accepts valid RFC-8259 numbers with `+` exponents (`5e+1`,
        // `1e+309`), which `tree-sitter-json` rejects with ERROR (see `json_parser/fallback.rs`).
        // When tree-sitter reports an error, verify that stripping `+` after `e`/`E` outside
        // strings produces an error-free tree-sitter parse; otherwise fail parity normally.
        let rfc8259_plus_exp = tree.tree.root_node().has_error() && {
            let stripped = strip_json_plus_exponents(text);
            stripped != text && {
                let v2 = language::parse_input(GrammarDialect::Json, &stripped);
                let t2 = StrDoc::new(&v2, GrammarDialect::Json);
                !t2.tree.root_node().has_error()
            }
        };
        if !rfc8259_plus_exp {
            tree_parity(&tree, text, &doc)?;
        }
        Ok(false)
    })?;
    Ok((valid, fell_back))
}

/// Removes `+` immediately following `e`/`E` outside JSON strings so tree-sitter-json can parse
/// valid RFC-8259 `+` exponents (including magnitudes past `f64::MAX`).
fn strip_json_plus_exponents(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut in_str = false;
    let mut esc = false;
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if in_str {
            if esc {
                esc = false;
            } else if b == b'\\' {
                esc = true;
            } else if b == b'"' {
                in_str = false;
            }
        } else if b == b'"' {
            in_str = true;
        } else if (b == b'e' || b == b'E') && bytes.get(i + 1) == Some(&b'+') {
            out.push(b as char);
            i += 2;
            continue;
        }
        let ch = text[i..].chars().next().expect("valid utf8");
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn check_aot_kotlin(text: &str) -> Result<(bool, bool), String> {
    let bytes = text.as_bytes();

    // 1. Tier 1 serial vs. chunked parity across 64-byte block boundaries.
    let want = rerail_kotlin_aot::lex(bytes);
    for blocks in [1, 2, 3] {
        let (got, _) = rerail_kotlin_aot::lex_chunked(bytes, blocks);
        if got.refused != want.refused {
            return Err(format!(
                "aot-kotlin lex_chunked({blocks}): refused={}, serial={}",
                got.refused, want.refused
            ));
        }
        if !want.refused {
            let same = |a: &[rerail_kotlin_aot::Rec], b: &[rerail_kotlin_aot::Rec]| {
                a.len() == b.len()
                    && a.iter()
                        .zip(b)
                        .all(|(x, y)| (x.start, x.last, x.code) == (y.start, y.last, y.code))
            };
            if !same(&got.recs, &want.recs) || !same(&got.extras, &want.extras) {
                return Err(format!(
                    "aot-kotlin lex_chunked({blocks}): records/extras differ from serial lex"
                ));
            }
        }
    }

    // 2. Tier 2 parse + format-16 round-trip + tree-sitter Kotlin parity.
    let view = language::parse_input(GrammarDialect::Kotlin, text);
    let tree = StrDoc::new(&view, GrammarDialect::Kotlin);
    let valid = !tree.tree.root_node().has_error();
    let grammar =
        Grammar::embedded(GrammarDialect::Kotlin).map_err(|e| format!("grammar: {e:?}"))?;
    let fell_back = formats::as_run(Format::F16, || -> Result<bool, String> {
        let Ok(res) = rerail_kotlin_aot::parse(bytes, &mut rerail_kotlin_lean::sink()) else {
            return Ok(true);
        };
        let finished = res.map_err(|e| format!("aot-kotlin format 16 encode failed: {e}"))?;
        let image = TapeImage::written_16(finished, GrammarDialect::Kotlin, text, None, &|| false)?;
        let restored = TapeImage::from_bytes(&image.to_bytes()?, &grammar)?;
        let doc = TapeDoc::restore(
            Arc::new(text.to_owned().into()),
            grammar.clone(),
            &restored,
            &|| false,
        )?;
        tree_parity(&tree, text, &doc)?;
        Ok(false)
    })?;
    Ok((valid, fell_back))
}

const PYTHON_SUPERTYPES: &[&str] = &["expression", "primary_expression", "pattern", "parameter"];
const PYTHON_SUPERTYPE_IDS: u16 = 0x3000;

fn python_aot_sink() -> rerail_tape_format::Named {
    rerail_tape_format::Named::new(
        rerail_python_lean::TAPE_TAG,
        rerail_python_lean::TERMINATORS,
        |key| {
            let (kind, field, flags, classes) = rerail_python_aot::unkey(key);
            let &(kind, named) = rerail_python_lean::KINDS.get(usize::from(kind))?;
            let field = rerail_python_lean::FIELDS.get(usize::from(field)).copied()?;
            let extra = flags & rerail_tape_format::CODE_EXTRA != 0;
            let names: Vec<&str> = classes
                .map(|c| {
                    c.checked_sub(PYTHON_SUPERTYPE_IDS)
                        .and_then(|j| PYTHON_SUPERTYPES.get(usize::from(j)))
                        .copied()
                })
                .collect::<Option<_>>()?;
            let classes = match extra {
                true if names.is_empty() => &[][..],
                true => return None,
                false => rerail_python_lean::CLASSES
                    .iter()
                    .copied()
                    .find(|set| set.len() == names.len() && names.iter().all(|n| set.contains(n)))?,
            };
            Some(rerail_tape_format::KeyNames {
                kind,
                named,
                field,
                flags: if extra {
                    rerail_tape_format::CODE_EXTRA
                } else {
                    0
                },
                classes,
            })
        },
    )
}

fn check_aot_python(text: &str) -> Result<(bool, bool), String> {
    let bytes = text.as_bytes();
    let n = bytes.len();
    let buf = rerail_python_aot::padded(bytes);

    let same_recs = |a: &[rerail_python_aot::Rec], b: &[rerail_python_aot::Rec]| {
        a.len() == b.len()
            && a.iter()
                .zip(b)
                .all(|(x, y)| (x.start, x.last, x.code) == (y.start, y.last, y.code))
    };

    // 1. Tier 1 serial vs. chunked parity.
    let want = rerail_python_aot::lex(&buf, n);
    for blocks in [1, 2, 3] {
        let (got, _) = rerail_python_aot::lex_chunked(&buf, n, blocks);
        if got.refused != want.refused {
            return Err(format!(
                "aot-python lex_chunked({blocks}): refused={}, serial={}",
                got.refused, want.refused
            ));
        }
        if !want.refused
            && (!same_recs(&got.recs, &want.recs)
                || !same_recs(&got.extras, &want.extras)
                || got.levels != want.levels
                || got.xlevels != want.xlevels)
        {
            return Err(format!(
                "aot-python lex_chunked({blocks}): records/extras/levels differ from serial lex"
            ));
        }
    }

    // 2. Tier 1 strata SIMD lexer vs. serial token loop parity.
    {
        use rerail_python_aot::strata;
        let b = strata::classes(&buf, n);
        let r = strata::regions(n, &b);
        let (c, over) = strata::counts(n, &b, &r);
        let f = strata::carried(n, &b, &r, &c);
        let (ts, both) = strata::tokens(n, &b, &r, &c, &f);
        let got = strata::records(&buf, &strata::M::new(n, &b, &r, &c, &f, &[]), &ts, over || both);
        if got.refused != want.refused {
            return Err(format!(
                "aot-python strata: refused={}, serial={}",
                got.refused, want.refused
            ));
        }
        if !want.refused
            && (!same_recs(&got.recs, &want.recs)
                || !same_recs(&got.extras, &want.extras)
                || got.levels != want.levels
                || got.xlevels != want.xlevels)
        {
            return Err("aot-python strata: records/extras/levels differ from serial lex".into());
        }
    }

    // 3. Tier 2 parse + format-16 round-trip + tree-sitter Python parity.
    let view = language::parse_input(GrammarDialect::Python, text);
    let tree = StrDoc::new(&view, GrammarDialect::Python);
    let valid = !tree.tree.root_node().has_error();
    let grammar =
        Grammar::embedded(GrammarDialect::Python).map_err(|e| format!("grammar: {e:?}"))?;
    let fell_back = formats::as_run(Format::F16, || -> Result<bool, String> {
        let Ok(res) = rerail_python_aot::parse(&buf, n, &mut python_aot_sink()) else {
            return Ok(true);
        };
        let finished = res.map_err(|e| format!("aot-python format 16 encode failed: {e}"))?;
        let image = TapeImage::written_16(finished, GrammarDialect::Python, text, None, &|| false)?;
        let restored = TapeImage::from_bytes(&image.to_bytes()?, &grammar)?;
        let doc = TapeDoc::restore(
            Arc::new(text.to_owned().into()),
            grammar.clone(),
            &restored,
            &|| false,
        )?;
        tree_parity(&tree, text, &doc)?;
        Ok(false)
    })?;
    Ok((valid, fell_back))
}

fn rr_tape_nodes(tape: &rerail_tape_format::f16::Written) -> Result<Vec<(u32, u64, u64, usize)>, String> {
    use rerail_tape_format::tape::Tape as _;
    let r = tape.reader(rerail_rr_syntax::tape::lang())?;
    Ok((0..r.len())
        .map(|i| (r.code(i), r.start(i), r.end(i), r.subtree_end(i) - i))
        .collect())
}

fn check_aot_rr(text: &str) -> Result<(bool, bool), String> {
    let bytes = text.as_bytes();
    let n = bytes.len();
    let buf = rerail_rr_aot::padded(bytes);

    // 1. Tier 1 serial vs. chunked parity.
    let want = rerail_rr_aot::lex(&buf, n);
    let recs = |l: &rerail_rr_aot::Lexed| {
        (
            l.recs.iter().map(|r| (r.start, r.last, r.code)).collect::<Vec<_>>(),
            l.extras.iter().map(|r| (r.start, r.last, r.code)).collect::<Vec<_>>(),
        )
    };
    for blocks in [1, 2, 3] {
        let (got, _) = rerail_rr_aot::lex_chunked(&buf, n, blocks);
        if got.refused != want.refused {
            return Err(format!(
                "aot-rr lex_chunked({blocks}): refused={}, serial={}",
                got.refused, want.refused
            ));
        }
        if !want.refused && recs(&got) != recs(&want) {
            return Err(format!(
                "aot-rr lex_chunked({blocks}): records/extras differ from serial lex"
            ));
        }
    }

    // 2. Tier 2 CPU (`parse`) vs. device single-loop (`parse_loop`) parity.
    let cpu = rerail_rr_aot::parse(
        &buf,
        n,
        &mut rerail_rr_syntax::lean::Sink16::new(rerail_tape_format::Format::F16, true),
    );
    let dev = rerail_rr_aot::parse_loop(
        &buf,
        n,
        &mut rerail_rr_syntax::lean::Sink16::new(rerail_tape_format::Format::F16, true),
    );
    let cpu_nodes = match cpu {
        Ok(res) => Some(rr_tape_nodes(&res.map_err(|e| format!("aot-rr cpu encode: {e}"))?.tape)?),
        Err(_) => None,
    };
    let dev_nodes = match dev {
        Ok(res) => Some(rr_tape_nodes(&res.map_err(|e| format!("aot-rr loop encode: {e}"))?.tape)?),
        Err(_) => None,
    };
    if cpu_nodes != dev_nodes {
        return Err(format!(
            "aot-rr parse_loop disagrees with parse: cpu={} nodes, loop={} nodes",
            cpu_nodes.as_ref().map_or(0, Vec::len),
            dev_nodes.as_ref().map_or(0, Vec::len),
        ));
    }

    // 3. Oracle parity against `.rerail` lean parser (`rerail_rr_syntax::lean::tape`).
    let lean_tape = rerail_rr_syntax::lean::tape(text)
        .map_err(|e| format!("rr lean oracle failed: {e}"))?;
    let lean_nodes = rr_tape_nodes(&lean_tape)?;
    let lang = rerail_rr_syntax::tape::lang();
    let valid = {
        use rerail_tape_format::tape::Tape as _;
        let r = lean_tape.reader(lang)?;
        (0..r.len()).all(|i| {
            let e = r.table().entry(r.code(i));
            e.kind != u16::MAX && (e.flags & rerail_tape_format::CODE_MISSING) == 0
        })
    };
    let fell_back = if let Some(ours) = cpu_nodes {
        if ours != lean_nodes {
            // Decision 0655 step 13: `rr_aot` intentionally treats non-JSON `\u` strings and
            // 19+ digit integers as valid syntax tokens (matching tree-sitter), whereas
            // `rr_syntax::lean` rejects invalid `\u` escapes (`unescape`) and `i64`-overflowing
            // integers as `BAD` tokens. Only excuse oracle diffs when one of those tokens exists;
            // Tier 1 serial/chunked and Tier 2 CPU/loop parity were already strictly checked above.
            let decision_0655_token = !want.refused
                && want.recs.iter().any(|r| {
                    let s = r.start as usize;
                    let e = (r.last as usize + 1).min(text.len());
                    let Some(tok) = text.get(s..e) else {
                        return false;
                    };
                    let bad_unicode_str = tok.len() >= 2
                        && tok.starts_with('"')
                        && tok.ends_with('"')
                        && tok.contains("\\u")
                        && rerail_rr_syntax::syntax::unescape(&tok[1..tok.len() - 1]).is_err();
                    let big_int = tok.len() >= 19
                        && tok.bytes().all(|b| b.is_ascii_digit())
                        && tok.parse::<i64>().is_err();
                    bad_unicode_str || big_int
                });
            if !decision_0655_token {
                let k = (0..ours.len().max(lean_nodes.len()))
                    .find(|&i| ours.get(i) != lean_nodes.get(i))
                    .unwrap_or(0);
                return Err(format!(
                    "aot-rr node mismatch at {k} (aot={}, lean={}): aot={:?} lean={:?}",
                    ours.len(),
                    lean_nodes.len(),
                    ours.get(k),
                    lean_nodes.get(k),
                ));
            }
        }
        false
    } else {
        true
    };
    Ok((valid, fell_back))
}

fn check_aot_uglycl(text: &str) -> Result<(bool, bool), String> {
    use rerail_tape_format::tape::Tape as _;

    // Exercise the generated Bitlex parser (`uglycl.bitlex` -> `tier1.rs` + `tier2.rs`).
    let tape_res = rerail_uglycl::tape(text);
    // Exercise the downstream S-expression/AST reader (`parse_programs`); must never panic.
    let _ = rerail_uglycl::parse_programs(text);

    match tape_res {
        Ok(written) => {
            let r = written
                .reader(rerail_uglycl::lang())
                .map_err(|e| format!("aot-uglycl tape reader failed: {e}"))?;
            let len = r.len();
            if len == 0 {
                return Err("aot-uglycl produced empty tape".into());
            }
            for i in 0..len {
                let (s, e) = r.span(i);
                let (s, e) = (s as usize, e as usize);
                if s > e || e > text.len() {
                    return Err(format!(
                        "aot-uglycl node {i} span {s}..{e} out of bounds for {} bytes",
                        text.len()
                    ));
                }
                if !text.is_char_boundary(s) || !text.is_char_boundary(e) {
                    return Err(format!(
                        "aot-uglycl node {i} span {s}..{e} splits a UTF-8 codepoint"
                    ));
                }
                let sub = r.subtree_end(i);
                if sub <= i || sub > len {
                    return Err(format!(
                        "aot-uglycl node {i} invalid subtree_end {sub} (len={len})"
                    ));
                }
                for child in rerail_tape_format::tape::children(&r, i) {
                    let (cs, ce) = r.span(child);
                    if (cs as usize) < s || (ce as usize) > e {
                        return Err(format!(
                            "aot-uglycl child {child} span {cs}..{ce} outside parent {i} span {s}..{e}"
                        ));
                    }
                }
            }
            Ok((true, false))
        }
        Err(_) => Ok((false, false)),
    }
}
