//! The lean parsers' fuzz targets, one function each (fuzz_targets/ calls them): the fuzzer's bytes
//! through the parser's `tape`, the outcome checked by [`check`]. A tape is read whole
//! (`tape_text`), so every node's span and key must be in range. A refusal because the token
//! buffer outgrew the file (`Stop::Runaway`: a token that did not advance) is a finding, as a crash
//! is. Every other refusal is a file left to tree-sitter. No target passes a budget, so
//! `Stop::Deadline` never happens.

use rerail_tape_format::guard::Stop;
use std::fmt::Debug;

/// `parsed` checked: a tape read whole by `read`; a refusal equal to `runaway` panics.
pub fn check<T, R: PartialEq + Debug>(
    parsed: Result<T, R>,
    runaway: R,
    read: impl FnOnce(&T) -> String,
) {
    match parsed {
        Ok(tape) => {
            read(&tape);
        }
        Err(refusal) => assert!(
            refusal != runaway,
            "a token did not advance: the parse stopped as a runaway ({refusal:?})"
        ),
    }
}

macro_rules! targets {
    ($($name:ident: $krate:ident $(($dialect:ident))?;)*) => {
        $(
            #[doc = concat!("The `", stringify!($name), "` target: `", stringify!($krate), "::tape`, checked.")]
            pub fn $name(src: &[u8]) {
                check($krate::tape(src $(, $krate::Dialect::$dialect)?), $krate::Refusal::Stopped(Stop::Runaway), $krate::tape_text);
            }
        )*

        /// Every target, by the name its file in fuzz_targets/ has.
        pub const TARGETS: &[(&str, fn(&[u8]))] = &[$((stringify!($name), $name)),*];
    };
}

targets! {
    c: rerail_c_lean(C);
    cpp: rerail_c_lean(Cpp);
    csharp: rerail_csharp_lean;
    css: rerail_css_lean;
    go: rerail_go_lean;
    html: rerail_html_lean;
    java: rerail_java_lean;
    javascript: rerail_ecma_lean(JavaScript);
    kotlin: rerail_kotlin_lean;
    markdown: rerail_markdown_lean;
    markdown_inline: rerail_markdown_inline_lean;
    php: rerail_php_lean;
    python: rerail_python_lean;
    rust: rerail_rust_lean;
    scala: rerail_scala_lean;
    sql: rerail_sql_lean;
    swift: rerail_swift_lean;
    tsx: rerail_ecma_lean(Tsx);
    typescript: rerail_ecma_lean(TypeScript);
    vue: rerail_vue_lean;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    const GO_RUNAWAY: rerail_go_lean::Refusal = rerail_go_lean::Refusal::Stopped(Stop::Runaway);

    #[test]
    #[should_panic(expected = "the parse stopped as a runaway")]
    fn a_runaway_refusal_is_a_finding() {
        check::<(), _>(Err(GO_RUNAWAY), GO_RUNAWAY, |_| String::new());
    }

    #[test]
    fn other_refusals_and_tapes_pass() {
        check::<(), _>(
            Err(rerail_go_lean::Refusal::Stopped(Stop::Deadline)),
            GO_RUNAWAY,
            |_| String::new(),
        );
        let mut read = false;
        check::<(), rerail_go_lean::Refusal>(Ok(()), GO_RUNAWAY, |_| {
            read = true;
            String::new()
        });
        assert!(read);
        go(b"package a\n");
    }

    /// The names of the entries in `dir`, sorted, each with `suffix` taken off.
    fn names(dir: &Path, suffix: &str) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .filter_map(|name| name.strip_suffix(suffix).map(str::to_owned))
            .collect();
        names.sort();
        names
    }

    #[test]
    fn every_target_has_its_fuzz_target_and_every_seed_passes_its_check() {
        let root = std::path::PathBuf::from(
            std::env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"),
        );
        let mut targets: Vec<&str> = TARGETS.iter().map(|&(name, _)| name).collect();
        targets.sort_unstable();
        assert_eq!(names(&root.join("fuzz_targets"), ".rs"), targets);
        let seeded = names(&root.join("seeds"), "");
        assert!(!seeded.is_empty());
        for name in seeded {
            let &(_, run) = TARGETS
                .iter()
                .find(|&&(target, _)| target == name)
                .expect("seeds/ names a target");
            for seed in names(&root.join("seeds").join(&name), "") {
                run(&std::fs::read(root.join("seeds").join(&name).join(seed)).unwrap());
            }
        }
    }

    /// run.sh starts every cargo command at nice 19, so a fuzz run never starves the machine's other
    /// work (AGENTS.md).
    #[test]
    fn run_sh_runs_cargo_at_nice_19() {
        let script = std::fs::read_to_string(
            std::path::PathBuf::from(
                std::env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"),
            )
            .join("run.sh"),
        )
        .unwrap();
        let commands: Vec<&str> = script
            .lines()
            .map(str::trim_start)
            .filter(|line| !line.starts_with('#') && line.contains("cargo "))
            .collect();
        assert!(!commands.is_empty());
        for command in commands {
            assert!(command.contains("nice -n 19 cargo "), "{command}");
        }
    }
}
