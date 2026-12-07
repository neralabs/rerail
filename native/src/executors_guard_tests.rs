//! The source guard for decision 0100's one executor: the process has one Metal device and one command queue (and a
//! second, `waiting`, for work committed ahead that waits on an event, which would hold the first one back), a machine
//! has one pool of CPU threads (decision 0442: `rerail_context::Cores`), and every other thread is a named service. So
//! the only places that may make any of them are their owners:
//!
//! - the device and the queues: `forest/src/lib.rs` (`gpu::shared`, the lowest crate that uses Metal), which
//!   `rerail_accel::gpu::shared` and `rerail_metal::{device, queue}` hand out;
//! - the pool, the device lanes' workers and every service thread: `accel/src/exec.rs` (`configure`, `service`,
//!   `scoped`).
//!
//! Anything else that makes a device, a queue, a thread or a pool fails here, by file and line, unless it is one of
//! `EXCEPTIONS`, each with its reason. Test code (a `#[cfg(test)]` module, a `*tests.rs` file) is not read.

use std::path::PathBuf;

/// What may not be made outside its owner, and the owner.
const MADE: [(&str, &str); 7] = [
    ("new_command_queue(", "forest/src/lib.rs"),
    ("Device::system_default(", "forest/src/lib.rs"),
    ("thread::spawn(", "accel/src/exec.rs"),
    ("thread::Builder::new(", "accel/src/exec.rs"),
    ("thread::scope(", "accel/src/exec.rs"),
    ("ThreadPoolBuilder::new(", "accel/src/exec.rs"),
    ("dispatch_queue_create(", "accel/src/exec.rs"),
];

/// The sites allowed besides the owners, each with why: a file, the pattern, and how many times it may appear.
const EXCEPTIONS: [(&str, &str, usize, &str); 20] = [
    ("native/crates/context/src/lib.rs", "ThreadPoolBuilder::new(", 1, "a machine's pool (decision 0442: `Cores`): every job of the machine's callers runs on it; two machines in a process have two"),
    ("native/crates/costs/src/code_rule_dsl/logic/costs.rs", "ThreadPoolBuilder::new(", 1, "the cost model trains at background QoS on two threads, beside the run; the machine's pool runs at the user's"),
    ("accel/src/price_bench.rs", "ThreadPoolBuilder::new(", 1, "the price benchmark measures one core alone"),
    ("native/src/build_grammars.rs", "thread::scope(", 1, "the build script's grammars build a thread each; it runs in cargo, not in the engine's process, and links no rerail crate"),
    ("native/crates/store_base/src/content_store/journal.rs", "dispatch_queue_create(", 2, "the journal's file events come on a GCD queue (FSEvents delivers to one): its declaration and its one call"),
    ("native/crates/tree_watch/src/tree_watch/fsevents.rs", "dispatch_queue_create(", 2, "the tree watch's FSEvents stream delivers on a GCD queue, as the journal's does: its declaration and its one call"),
    ("native/crates/tree_watch/src/tree_watch/inotify.rs", "thread::Builder::new(", 1, "the tree watch's one thread blocks in the OS (poll on the inotify descriptor) for the life of the watch, no pool work"),
    ("native/crates/tree_watch/src/tree_watch/windows.rs", "thread::Builder::new(", 1, "the tree watch's one thread waits on its completion port for the life of the watch, no pool work"),
    ("native/crates/context/src/mldb.rs", "thread::Builder::new(", 1, "MLDB's pool, ported whole to be measured against rayon's (`cores_map`): its root pool's own threads, the machine's (decision 0442); context sits below accel, so `exec::service` is out of its reach"),
    ("native/crates/join_lab/src/sample.rs", "thread::Builder::new(", 1, "the join lab's sampler of its own thread (a lab's binary, not the engine's process; the lab links no accel)"),
    ("native/crates/join_lab/src/sample.rs", "thread::spawn(", 1, "the join lab's writer of `atos`'s input while its output is read, so neither pipe fills (a lab's binary)"),
    ("native/crates/join_lab/src/main.rs", "thread::scope(", 1, "the join lab's `--jobs N` benchmark worker threads (a lab's binary, not the engine's process; the lab links no accel)"),
    ("native/crates/observe/src/git_access/pool.rs", "thread::Builder::new(", 1, "a Git repository opens on a thread of its own under a time limit, so a disk that stops answering strands that thread and no pool's; opens are rare, no pool work"),
    ("native/crates/prof/src/code_rule_dsl/prof.rs", "thread::Builder::new(", 1, "background allocator page purge (`rerail-release`): prof sits below accel, so `exec::service` is out of its reach"),
    ("native/crates/class_exec/src/gpu.rs", "thread::scope(", 2, "hybrid CPU+GPU cone execution (batched wave and split-window) runs one GPU-submission thread alongside the CPU worker over the same frozen facts"),
    ("native/crates/corpus_memo/src/code_rule_dsl/logic/plan/corpus/memo_layer.rs", "thread::Builder::new(", 1, "asynchronous `CorpusMemoLayer` snapshot persist (`rerail-memo-layer`), joined by `wait_pending` before draining the store"),
    ("native/crates/rr_root/src/code_rule_dsl/logic/plan/corpus/frame.rs", "thread::Builder::new(", 1, "asynchronous nested-phase frame write (`rerail-frame-put`), joined by `wait_pending` before draining the store"),
    ("native/crates/rr_root/src/code_rule_dsl/logic/plan/corpus/phases.rs", "thread::Builder::new(", 1, "background round-1 in-memory `CorpusMemoLayer` builder (`rerail-memo-r1`), joined by `RoundsMemoLayer::take`/`flush_if_unconsumed`"),
    ("native/crates/ukl_rust/src/lib.rs", "thread::scope(", 1, "parallel UKL CPU kernel group dispatch (`ukl_rust` sits below accel, so `exec::scoped` is out of its reach)"),
    ("native/crates/ukl_vec/src/lib.rs", "thread::scope(", 1, "offline/CLI Rust kernel codegen across CPU cores (`ukl_vec` links no accel)"),
];

/// Files that are test code as a whole (their parent declares them under `cfg(test)`).
const TEST_FILES: [&str; 3] = ["parity.rs", "tests_arena.rs", "tests_work.rs"];

pub(crate) fn repo() -> PathBuf {
    crate::source_tree::native().join("..")
}

pub(crate) fn sources() -> Vec<PathBuf> {
    let root = repo();
    let mut walk: Vec<PathBuf> = vec![root.join("native/src"), root.join("accel/src"), root.join("accel/gpu/src"), root.join("forest/src")];
    if let Ok(crates) = std::fs::read_dir(root.join("native/crates")) {
        walk.extend(crates.flatten().map(|c| c.path().join("src")));
    }
    let mut out = Vec::new();
    while let Some(d) = walk.pop() {
        let Ok(entries) = std::fs::read_dir(&d) else { continue };
        for e in entries.flatten() {
            let p = e.path();
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if p.is_dir() {
                if name != "tests" {
                    walk.push(p);
                }
            } else if name.ends_with(".rs") && !name.ends_with("tests.rs") && !name.ends_with("_test.rs") && !name.starts_with("test_") && !TEST_FILES.contains(&name) {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

/// Whether a raw string (`r#"`, closed by `"#`) is still open after `line`, given whether it was open before it.
fn raw_after(line: &str, mut raw: bool) -> bool {
    let mut rest = line;
    loop {
        let next = if raw { "\"#" } else { "r#\"" };
        match rest.find(next) {
            Some(at) => {
                rest = &rest[at + next.len()..];
                raw = !raw;
            }
            None => return raw,
        }
    }
}

/// A file's lines outside its `#[cfg(test)]` modules (a module's lines end at its closing brace at its own indent,
/// outside a raw string).
pub(crate) fn product_lines(text: &str) -> Vec<(usize, &str)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let l = lines[i];
        if l.trim_start().starts_with("#[cfg(test)]") || l.trim_start().starts_with("#[cfg(all(test") || l.trim_start().starts_with("#[cfg(any(test") {
            // The item it guards: a module (skipped to its end), else the next line alone.
            let mut j = i + 1;
            while j < lines.len() && lines[j].trim_start().starts_with("#[") {
                j += 1;
            }
            if j < lines.len() {
                let item = lines[j];
                let indent = item.len() - item.trim_start().len();
                if item.trim_end().ends_with('{') {
                    // A raw string's lines are not the module's: a kernel's source closes its own braces at column 0.
                    let mut raw = false;
                    let mut k = j + 1;
                    while k < lines.len() && (raw || !(lines[k].len() - lines[k].trim_start().len() == indent && lines[k].trim_start().starts_with('}'))) {
                        raw = raw_after(lines[k], raw);
                        k += 1;
                    }
                    i = k + 1;
                    continue;
                }
            }
            i = j + 1;
            continue;
        }
        out.push((i + 1, l));
        i += 1;
    }
    out
}

#[test]
fn executors_are_shared() {
    let root = repo();
    let mut found: Vec<(String, &str, usize)> = Vec::new();
    let mut bad = Vec::new();
    for f in sources() {
        // With `/` on every OS, as the allowances name files.
        let rel = f.strip_prefix(&root).unwrap_or(&f).to_string_lossy().replace(std::path::MAIN_SEPARATOR, "/");
        let Ok(text) = std::fs::read_to_string(&f) else { continue };
        for (pat, owner) in MADE {
            let at: Vec<usize> = product_lines(&text).into_iter().filter(|(_, l)| l.contains(pat) && !l.trim_start().starts_with("//")).map(|(n, _)| n).collect();
            if at.is_empty() || rel == owner {
                continue;
            }
            match EXCEPTIONS.iter().find(|(file, p, _, _)| *file == rel && *p == pat) {
                Some((_, _, n, _)) if *n == at.len() => found.push((rel.clone(), pat, at.len())),
                Some((_, _, n, _)) => bad.push(format!("{rel}: `{pat}` {} times, where its exception allows {n} (lines {at:?})", at.len())),
                None => bad.push(format!("{rel}:{}: `{pat}` outside its owner {owner}", at.iter().map(usize::to_string).collect::<Vec<_>>().join(","))),
            }
        }
    }
    for (file, pat, _, why) in EXCEPTIONS {
        if !found.iter().any(|(f, p, _)| f == file && *p == pat) && !bad.iter().any(|b| b.starts_with(file)) {
            bad.push(format!("{file}: the exception for `{pat}` ({why}) is no longer needed: remove it"));
        }
    }
    assert!(bad.is_empty(), "made outside the one executor (decision 0100 §2, §12): use `rerail_metal::queue()`/`device()`, `rerail_accel::exec::service`/`scoped`/`drop_beside`, or the pool:\n{}", bad.join("\n"));
}

/// A test module's raw string that closes a brace at column 0 (a kernel's source) does not end the module: the lines
/// after it, up to the module's own brace, are still test code, and the product's lines after the module are read.
#[test]
fn a_test_modules_raw_string_does_not_end_it() {
    let text = "fn product() {}\n#[cfg(test)]\nmod tests {\n    const K: &str = r#\"\nkernel void k() {\n}\n\"#;\n    fn t() { make_queue(); }\n}\nfn after() {}\n";
    let lines: Vec<&str> = product_lines(text).into_iter().map(|(_, l)| l).collect();
    assert_eq!(lines, ["fn product() {}", "fn after() {}"]);
}
