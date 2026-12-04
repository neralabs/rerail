//! In-process libFuzzer driver for source and the persisted tapes produced from it.
#![allow(unexpected_cfgs)]
#![cfg(rerail_libfuzzer)]

#[path = "libfuzzer_tape.rs"]
mod tape_model;

use super::*;
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::ffi::{CString, c_char, c_int};
use std::path::PathBuf;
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
    Fragment(Arc<Grammar>, &'static str),
    Literal(crate::code_rule_dsl::literal::Grammar),
    Tape,
}

struct Campaign {
    target: Target,
    out: PathBuf,
    calls: usize,
    texts: usize,
    fallbacks: usize,
    refused_fragments: usize,
    differences: usize,
    saved: BTreeSet<String>,
}

static CAMPAIGN: OnceLock<Mutex<Campaign>> = OnceLock::new();

extern "C" fn save_summary() {
    if let Some(state) = CAMPAIGN.get().and_then(|state| state.lock().ok()) {
        let summary = serde_json::json!({
            "callbacks": state.calls, "texts_checked": state.texts,
            "tree_sitter_fallbacks": state.fallbacks, "differences": state.differences,
            "saved_inputs": state.saved.len(), "refused_fragments": state.refused_fragments
        });
        std::fs::write(state.out.join("summary.json"), summary.to_string()).unwrap();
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
    state.calls += 1;
    let Ok(text) = std::str::from_utf8(bytes) else {
        return -1;
    };
    if bytes
        .iter()
        .any(|&b| b < 32 && !matches!(b, b'\t' | b'\r' | b'\n'))
    {
        return -1;
    }
    state.texts += 1;
    let result = match state.target.clone() {
        Target::File(grammar) => {
            let dialect = grammar.dialect();
            if dialect.kinds().grammar().is_some()
                && tree_parser(dialect)
                    .is_some_and(|p| p.parse(&grammar, &text.into(), &|| false).is_none())
            {
                state.fallbacks += 1;
            }
            // Replay the same interrupted-write location from the input alone.
            let case = bytes
                .iter()
                .fold(0u64, |v, &b| v.wrapping_mul(31).wrapping_add(u64::from(b)));
            check_case(&grammar, text, case).map(|_| ())
        }
        Target::Tape => tape_model::check(bytes),
        Target::Literal(grammar) => check_literal(grammar, text),
        Target::Fragment(grammar, start) => check_fragment(&grammar, text, start).map(|refused| {
            state.refused_fragments += usize::from(refused);
        }),
    };
    if let Err(detail) = result {
        state.differences += 1;
        if state.saved.len() < 8 {
            let id = crate::lower_hex(&Sha256::digest(bytes));
            if state.saved.insert(id.clone()) {
                std::fs::write(state.out.join(format!("{id}.input")), bytes).unwrap();
                std::fs::write(state.out.join(format!("{id}.diagnostic")), detail).unwrap();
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
        names.push("tape".into());
        names.sort();
        println!("FUZZ_TARGETS {}", serde_json::to_string(&names).unwrap());
        return;
    }
    let target = if label == "tape" {
        Target::Tape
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
        fallbacks: 0,
        refused_fragments: 0,
        differences: 0,
        saved: BTreeSet::new(),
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
