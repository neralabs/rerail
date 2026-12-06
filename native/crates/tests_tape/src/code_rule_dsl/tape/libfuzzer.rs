//! In-process libFuzzer driver for source and the persisted tapes produced from it.

use super::{tape_model, *};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::ffi::{CString, c_char, c_int};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};

unsafe extern "C" {
    fn LLVMFuzzerRunDriver(
        argc: *mut c_int,
        argv: *mut *mut *mut c_char,
        callback: extern "C" fn(*const u8, usize) -> c_int,
    ) -> c_int;
    fn atexit(callback: extern "C" fn()) -> c_int;
}

#[derive(Clone)]
enum Target {
    File(Arc<Grammar>),
    Tree(Arc<Grammar>, u32),
    Fragment(Arc<Grammar>, &'static str),
    Literal(crate::code_rule_dsl::literal::Grammar),
    Aot(aot_fuzz::AotTarget),
    Mapped(mapped_fuzz::MappedTarget),
    Tape,
}

struct Campaign {
    target: Target,
    out: PathBuf,
    calls: usize,
    texts: usize,
    valid_texts: usize,
    fallbacks: usize,
    valid_fallbacks: usize,
    refused_fragments: usize,
    differences: usize,
    saved: BTreeSet<String>,
    saved_signatures: BTreeSet<String>,
    heartbeat: Option<Instant>,
    max_depth: usize,
    max_fanout: usize,
}

/// Collapse per-input byte offsets, source text snippets, and node indices from a diagnostic so
/// one recurring defect does not fill all finding slots in a fuzzing turn.
fn diagnostic_signature(detail: &str) -> String {
    let first = detail.split(" | ").next().unwrap_or(detail).trim();
    // Missing table entry: keep exact kind/field/flags/alias/classes.
    if let Some(pos) = first.find("code Entry {") {
        return first[pos..].to_owned();
    }
    // Node record mismatch: keep layout prefix + expected/actual node kind names.
    if first.contains("node record mismatch") {
        let prefix = first.split(':').next().unwrap_or("");
        let mut kinds = Vec::new();
        for part in first.split("kind: \"").skip(1).take(2) {
            if let Some(end) = part.find('"') {
                kinds.push(&part[..end]);
            }
        }
        return format!("{prefix}:mismatch:{}", kinds.join("!="));
    }
    // Generic fallback: first line capped to 120 chars with digits collapsed.
    let mut out = String::with_capacity(120);
    let mut prev_digit = false;
    for ch in first.chars().take(120) {
        if ch.is_ascii_digit() {
            if !prev_digit {
                out.push('#');
                prev_digit = true;
            }
        } else {
            out.push(ch);
            prev_digit = false;
        }
    }
    out
}

static CAMPAIGN: OnceLock<Mutex<Campaign>> = OnceLock::new();

extern "C" fn save_summary() {
    // Use `try_lock` so signal-driven `exit()` (SIGTERM/SIGINT) can never deadlock
    // if the signal interrupted `compare()` while holding the mutex.
    if let Some(state) = CAMPAIGN.get().and_then(|state| state.try_lock().ok()) {
        state.write_summary();
    }
}

impl Campaign {
    fn write_summary(&self) {
        let summary = serde_json::json!({
            "callbacks": self.calls, "texts_checked": self.texts,
            "valid_texts": self.valid_texts,
            "tree_sitter_fallbacks": self.fallbacks, "valid_fallbacks": self.valid_fallbacks,
            "differences": self.differences,
            "saved_inputs": self.saved.len(), "refused_fragments": self.refused_fragments,
            "max_depth": self.max_depth, "max_fanout": self.max_fanout
        });
        let temp = self.out.join(format!(".summary.{}.tmp", std::process::id()));
        if std::fs::write(&temp, summary.to_string()).is_ok() {
            let _ = std::fs::rename(&temp, self.out.join("summary.json"));
        }
    }
}

extern "C" fn compare(data: *const u8, len: usize) -> c_int {
    // libFuzzer owns the input for the duration of this call.
    let bytes = if len == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(data, len) }
    };
    let mut state = CAMPAIGN.get().unwrap().lock().unwrap();
    if state
        .heartbeat
        .is_some_and(|at| at.elapsed().as_secs() >= 2)
    {
        state.write_summary();
        state.heartbeat = Some(Instant::now());
    }
    state.calls += 1;
    let binary = matches!(state.target, Target::Tree(_, _) | Target::Mapped(_));
    let text = if binary {
        ""
    } else if let Ok(text) = std::str::from_utf8(bytes) {
        text
    } else {
        return -1;
    };
    // Allow control bytes (`\0`, `\x0b`, `\x0c`, `\x1b`, ...) on file targets so lexer sentinel
    // assumptions and control-char parity bugs are fuzzed; keep printable/whitespace filter for
    // fragment/literal targets where grammars expect source slices.
    if !binary
        && !matches!(state.target, Target::File(_) | Target::Aot(_))
        && bytes
            .iter()
            .any(|&b| b < 32 && !matches!(b, b'\t' | b'\r' | b'\n'))
    {
        return -1;
    }
    state.texts += 1;
    let result = match state.target.clone() {
        Target::Tree(grammar, tier) => {
            large_trees::check_recipe(&grammar, bytes, tier).map(|(depth, fanout)| {
                state.max_depth = state.max_depth.max(depth);
                state.max_fanout = state.max_fanout.max(fanout);
            })
        }
        Target::File(grammar) => {
            let dialect = grammar.dialect();
            // Replay the same interrupted-write location from the input alone.
            let case = bytes
                .iter()
                .fold(0u64, |v, &b| v.wrapping_mul(31).wrapping_add(u64::from(b)));
            // Linear-work oracle: count parser budget checks (each call = 4096 parser ticks).
            // Trips immediately on quadratic/exponential backtracking long before -timeout=5.
            let mut work_err = None;
            let mut fell_back = false;
            if dialect.kinds().grammar().is_some()
                && let Some(parser) = tree_parser(dialect)
            {
                let calls = AtomicU32::new(0);
                let max_calls = ((bytes.len() / 64).max(16) * 4) as u32;
                let budget = || calls.fetch_add(1, Ordering::Relaxed) >= max_calls;
                let parsed = parser.parse(&grammar, &text.into(), &budget);
                let used = calls.load(Ordering::Relaxed);
                if used > max_calls {
                    work_err = Some(format!(
                        "superlinear work: {} budget calls (~{} ticks) for {} bytes (limit {})",
                        used,
                        u64::from(used) * 4096,
                        bytes.len(),
                        max_calls
                    ));
                } else if parsed.is_none() {
                    fell_back = true;
                    state.fallbacks += 1;
                }
                // Exercise early budget cancellation on 1 in 64 inputs to verify clean refusal.
                if case & 63 == 0 {
                    let cancel_at = ((case >> 6) as u32 % 4) + 1;
                    let cancel_calls = AtomicU32::new(0);
                    let cancel = || cancel_calls.fetch_add(1, Ordering::Relaxed) >= cancel_at;
                    let _ = parser.parse(&grammar, &text.into(), &cancel);
                }
            }
            if let Some(err) = work_err {
                Err(err)
            } else {
                // For `.rerail`, also exercise the full rule lowering pipeline (NE-3/NE-4 class).
                if dialect == GrammarDialect::Rr
                    && let Ok(file) = crate::code_rule_dsl::logic::rr::from_tape::RrFile::read(text)
                {
                    let _ = crate::code_rule_dsl::logic::rr::lower::lower_module_in_written(
                        file.statements(),
                        &[],
                    );
                }
                check_case_detail(&grammar, text, case).map(|(_, valid_syntax)| {
                    if valid_syntax {
                        state.valid_texts += 1;
                        if fell_back {
                            state.valid_fallbacks += 1;
                        }
                    }
                })
            }
        }
        Target::Tape => tape_model::check(bytes),
        Target::Mapped(mapped) => mapped_fuzz::check(mapped, bytes),
        Target::Aot(aot) => aot_fuzz::check_aot(aot, text).map(|(valid, fell_back)| {
            if fell_back {
                state.fallbacks += 1;
            }
            if valid {
                state.valid_texts += 1;
                if fell_back {
                    state.valid_fallbacks += 1;
                }
            }
        }),
        Target::Literal(grammar) => check_literal(grammar, text),
        Target::Fragment(grammar, start) => check_fragment(&grammar, text, start).map(|refused| {
            state.refused_fragments += usize::from(refused);
        }),
    };
    if let Err(detail) = result {
        state.differences += 1;
        if state.saved.len() < 16 {
            let sig = diagnostic_signature(&detail);
            if state.saved_signatures.insert(sig) {
                let id = crate::lower_hex(&Sha256::digest(bytes));
                if state.saved.insert(id.clone()) {
                    let pid = std::process::id();
                    let temp = state.out.join(format!(".finding.{pid}.tmp"));
                    std::fs::write(&temp, detail).unwrap();
                    std::fs::rename(&temp, state.out.join(format!("{id}.diagnostic"))).unwrap();
                    std::fs::write(&temp, bytes).unwrap();
                    std::fs::rename(temp, state.out.join(format!("{id}.input"))).unwrap();
                }
            }
        }
    }
    0
}

#[test]
#[ignore = "run with scripts/dev/fuzz-parsers"]
fn source_and_tape() {
    let label = std::env::var("RERAIL_FUZZ_DIALECT").unwrap();
    if label == "json" {
        for (route, _) in parser_routes()
            .into_iter()
            .filter(|(r, _)| r.dialect == GrammarDialect::Json)
        {
            eprintln!(
                "JSON_ROUTE {} {}",
                if route.runs { "active" } else { "unavailable" },
                route.name
            );
        }
    }
    if label == "list" {
        let mut names: Vec<String> = GrammarDialect::all()
            .iter()
            .filter(|d| d.built())
            .filter_map(|d| language::label(*d))
            .map(str::to_owned)
            .collect();
        names.extend(
            language::fragments()
                .iter()
                .filter(|(_, d, _, _)| d.built())
                .map(|(name, ..)| format!("fragment-{name}")),
        );
        names.extend(
            crate::code_rule_dsl::literal::Grammar::all()
                .iter()
                .map(|g| g.name())
                .filter(|name| *name != "testChars")
                .map(|name| format!("literal-{name}")),
        );
        names.extend(
            aot_fuzz::AotTarget::ALL
                .iter()
                .map(|t| t.label().to_owned()),
        );
        names.extend(
            mapped_fuzz::MappedTarget::ALL
                .iter()
                .map(|t| t.label().to_owned()),
        );
        names.push("tape".into());
        names.sort();
        println!("FUZZ_TARGETS {}", serde_json::to_string(&names).unwrap());
        return;
    }
    let target = if label == "tape" {
        Target::Tape
    } else if let Some(mapped) = mapped_fuzz::MappedTarget::from_label(&label) {
        Target::Mapped(mapped)
    } else if let Some(aot) = aot_fuzz::AotTarget::from_label(&label) {
        Target::Aot(aot)
    } else if let Some(name) = label.strip_prefix("tree-") {
        let dialect = *GrammarDialect::all()
            .iter()
            .find(|&&d| language::label(d) == Some(name))
            .unwrap();
        let tier = std::env::var("RERAIL_FUZZ_TREE_TIER")
            .unwrap()
            .parse()
            .unwrap();
        Target::Tree(Grammar::embedded(dialect).unwrap(), tier)
    } else if let Some(name) = label.strip_prefix("fragment-") {
        let (dialect, start) = language::fragment(name).expect("registered fragment");
        Target::Fragment(Grammar::embedded(dialect).unwrap(), start)
    } else if let Some(name) = label.strip_prefix("literal-") {
        Target::Literal(crate::code_rule_dsl::literal::Grammar::expect(name))
    } else {
        let dialect = *GrammarDialect::all()
            .iter()
            .find(|d| d.built() && language::label(**d) == Some(label.as_str()))
            .expect("a built dialect");
        Target::File(Grammar::embedded(dialect).unwrap())
    };
    let out = PathBuf::from(std::env::var_os("RERAIL_FUZZ_FINDINGS").unwrap());
    std::fs::create_dir_all(&out).unwrap();
    let state = Campaign {
        target,
        out,
        calls: 0,
        texts: 0,
        valid_texts: 0,
        fallbacks: 0,
        valid_fallbacks: 0,
        refused_fragments: 0,
        differences: 0,
        saved: BTreeSet::new(),
        saved_signatures: BTreeSet::new(),
        heartbeat: std::env::var_os("RERAIL_FUZZ_HEARTBEAT").map(|_| Instant::now()),
        max_depth: 0,
        max_fanout: 0,
    };
    assert!(CAMPAIGN.set(Mutex::new(state)).is_ok());
    let args: Vec<String> =
        serde_json::from_str(&std::env::var("RERAIL_LIBFUZZER_ARGS").unwrap()).unwrap();
    let args = args
        .into_iter()
        .map(|a| CString::new(a).unwrap())
        .collect::<Vec<_>>();
    let mut count = c_int::try_from(args.len()).unwrap();
    let mut pointers = args.into_iter().map(CString::into_raw).collect::<Vec<_>>();
    pointers.push(std::ptr::null_mut());
    let mut argv = pointers.as_mut_ptr();
    // Both the argument strings and pointers live until the driver finishes or exits the process.
    unsafe {
        assert_eq!(atexit(save_summary), 0);
        assert_eq!(LLVMFuzzerRunDriver(&mut count, &mut argv, compare), 0);
    }
    save_summary();
}
