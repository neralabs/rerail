//! A process that opens no device (`RERAIL_GPU=none`) is process-wide, so the run is a test process of its own.

/// A matcher with a `pattern` (as the data layer's dead-code program's): its wave's pattern kernels are generated, and
/// the wave asks whether they are at hand on the device (`LoweredWave::metal_ready`). A wave of kinds and regexes alone
/// reads the shipped label kernels and asks nothing.
const PROGRAM: &str = r#".decl dynamic_import_call(c: node)
dynamic_import_call(c) :- ast(d, c, {"language": "python", "syntax": "valid", "rule": {"pattern": "importlib.import_module($M)"}}).
.output dynamic_import_call
"#;

/// `logic --metal` in a process that opens no device (`RERAIL_GPU=none`) runs the CPU's forms and gives the CPU run's
/// rows. Its matcher wave asked whether its kernels were at hand (`kernels::ready_function`), which compiled them for
/// no device: each of the pool's threads panicked ("the kernel clause_patterns: no device"), and the run failed ("the
/// chunk builder panicked"). The child's stores are its own: a matcher's roots kept by an earlier run are not asked
/// of the wave again (`matcher_roots`).
#[test]
fn a_metal_run_with_no_device_gives_the_cpus_rows() {
    let stores = tempfile::tempdir().unwrap();
    let mut child = std::process::Command::new(std::env::current_exe().unwrap());
    child
        .args(["--exact", "code_rule_dsl::sql_executor::tests::no_device::no_device_child", "--ignored", "--nocapture"])
        .env("RERAIL_GPU", "none")
        .env("RERAIL_TAPE_CACHE", stores.path().join("tapes.sqlite"))
        .env("RERAIL_COSTS", stores.path().join("costs.sqlite"))
        .env("RERAIL_IMAGE_STORE", stores.path().join("images"));
    let status = crate::code_rule_dsl::logic::plan::corpus::switches::started(|| child.status()).unwrap();
    assert!(status.success(), "the run with no device: {status}");
}

/// The child of `a_metal_run_with_no_device_gives_the_cpus_rows`, in a process with no device: the Metal run first,
/// so its wave is the one that meets the files.
#[test]
#[ignore = "run by a_metal_run_with_no_device_gives_the_cpus_rows, under RERAIL_GPU=none"]
fn no_device_child() {
    assert_eq!(std::env::var("RERAIL_GPU").as_deref(), Ok("none"), "the child runs under RERAIL_GPU=none");
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("corpus");
    std::fs::create_dir(&root).unwrap();
    std::fs::write(root.join("a.py"), "import importlib\n\n\ndef load():\n    return importlib.import_module('x').run, import_module('y')\n").unwrap();
    let run = |name: &str, metal: bool| {
        crate::code_rule_dsl::tools::logic(
            &[PROGRAM.to_owned()],
            &root,
            None,
            &dir.path().join(name),
            &crate::code_rule_dsl::tools::LogicRun { modes: "program", metal, chunk_nodes: 1024, settings: &[] },
        )
        .unwrap_or_else(|e| panic!("the {name} run: {e:?}"));
        crate::code_rule_dsl::logic::plan::output::shown(&dir.path().join(name), "dynamic_import_call").unwrap()
    };
    let metal = run("metal", true);
    let cpu = run("cpu", false);
    assert_eq!(cpu.len(), 1, "the one call through importlib: {cpu:?}");
    assert_eq!(metal, cpu);
}
