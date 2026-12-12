    use std::path::PathBuf;

    /// Each library module's text, included by a program: the files phase 0's graph gives, in its order, are the
    /// builtin reader's (the library first, then beside the includer; `core.rerail` first; includes first).
    #[test]
    fn bootstrap_resolves_as_the_builtin_reader_does() {
        let lib = crate::code_rule_dsl::logic::rr::library();
        let mut names: Vec<String> = Vec::new();
        for dir in ["python", "rust", "data-layer", "complexity", "php"] {
            for e in std::fs::read_dir(lib.join(dir)).unwrap().flatten() {
                let name = e.file_name().to_string_lossy().into_owned();
                if name.ends_with(".rerail") {
                    names.push(format!("{dir}/{name}"));
                }
            }
        }
        names.sort();
        names.truncate(40);
        let order = |text: &str| -> Vec<PathBuf> { crate::code_rule_dsl::logic::rr::included_files(text).unwrap() };
        let texts: Vec<String> = names.iter().map(|name| format!("#include \"{name}\"\n.decl x(s: symbol)\n")).collect();
        let pairs = ["#include \"python/env.rerail\"\n#include \"python/imports.rerail\"\n", "#include \"python/env.rerail\"\n.decl doc(d: number, p: symbol, m: symbol)\n"];
        // Every text's graph derived in one run of `bootstrap.rerail`, as a run's program files' are, not one run each
        // (42 at the tests' opt-level were most of the test): a seed's graph is its own whatever run derived it
        // (`a_seeds_graph_is_its_own_whatever_run_derived_it`).
        let seeds: Vec<super::Seed> = texts.iter().map(String::as_str).chain(pairs).filter_map(|t| crate::code_rule_dsl::logic::rr::text_seed(t).unwrap()).collect();
        super::graphs(&seeds).unwrap();
        for text in &texts {
            let graph = order(text);
            let phase_0 = super::in_phase_0();
            let builtin = order(text);
            drop(phase_0);
            assert_eq!(graph, builtin, "{text}");
        }
        // Two names, and a text in T's shape (no `core.rerail`).
        for text in pairs {
            let graph = order(text);
            let phase_0 = super::in_phase_0();
            let builtin = order(text);
            drop(phase_0);
            assert_eq!(graph, builtin, "{text}");
        }
        // A text made from a program file keeps the graph a run of `bootstrap.rerail` would give it (`keep_text`).
        let programs = crate::source_tree::native().join("src/code_rule_dsl/typing/programs");
        for file in [programs.join("calls_p3.rerail"), lib.join("python/conditions.rerail")] {
            let text = crate::code_rule_dsl::logic::settings::program_text(&file).unwrap();
            let seed = crate::code_rule_dsl::logic::rr::text_seed(&text).unwrap().expect("includes");
            let kept = super::graph(&seed).unwrap();
            let derived = super::derive(std::slice::from_ref(&seed)).unwrap().of(&seed, 0);
            assert_eq!(kept.digest(), derived.digest(), "{}:\nkept {}\nderived {}", file.display(), kept.describe(), derived.describe());
        }
        // A name with no file is refused as before.
        let err = crate::code_rule_dsl::logic::rr::parse_version("#include \"no/such.rerail\"\n").expect_err("refused").to_string();
        assert!(err.contains("no such file in the library"), "{err}");
    }

    /// A seed's graph is the same whatever seeds shared its run of `bootstrap.rerail` (`Graph::of`). A module names
    /// `core.rerail` only as a file seed, and `p0_absent` names no includer: taken whole from a run that also had the
    /// library's modules as seeds (the test stores' template's), a text's graph held their implicit includes and
    /// every seed's absent files, and differed from its own run's.
    #[test]
    fn a_seeds_graph_is_its_own_whatever_run_derived_it() {
        let lib = dunce::canonicalize(crate::code_rule_dsl::logic::rr::library()).unwrap();
        let text = super::Seed::Text { t_shape: false, includes: vec![(0, "python/env.rerail".to_owned())], phases: Vec::new() };
        let alone = super::derive(std::slice::from_ref(&text)).unwrap().of(&text, 0);
        let seeds = vec![super::Seed::File(lib.join("python/env.rerail")), super::Seed::File(lib.join("python/imports.rerail")), text.clone()];
        let shared = super::derive(&seeds).unwrap();
        let of = shared.of(&text, 2);
        assert_eq!(of.digest(), alone.digest(), "shared:\n{}\nalone:\n{}", of.describe(), alone.describe());
        // Each file seed's graph too.
        for (k, seed) in seeds.iter().enumerate().take(2) {
            let alone = super::derive(std::slice::from_ref(seed)).unwrap().of(seed, 0);
            assert_eq!(shared.of(seed, k).digest(), alone.digest(), "{seed:?}");
        }
    }

    /// A text's or a program file's graph made of its modules' and phase programs' own (`composed`) is the one a run
    /// of `bootstrap.rerail` over it alone derives: its edges, its absent candidates (not those beside a module that a module names
    /// only as a file seed: its own `core.rerail`), and what its phases and its modules' phases reach. A phase that is no
    /// file is an absent candidate.
    #[test]
    fn a_texts_graph_made_of_its_modules_is_the_one_its_run_derives() {
        let seed = |includes: &[&str], phases: &[&str]| super::Seed::Text {
            t_shape: false,
            includes: includes.iter().enumerate().map(|(k, n)| (k as i64, (*n).to_owned())).collect(),
            phases: phases.iter().map(|p| (*p).to_owned()).collect(),
        };
        let seeds = [
            seed(&["core.rerail", "python/conditions.rerail"], &["sources"]),
            seed(&["core.rerail"], &["struct"]),
            seed(&["core.rerail"], &["values"]),
            seed(&["data-layer/boot-lazy-sql.rerail"], &[]),
            seed(&["python/env.rerail"], &["no_such_phase"]),
        ];
        for s in &seeds {
            let composed = super::composed_here(s).unwrap().expect("its names are the library's modules");
            let derived = super::derive(std::slice::from_ref(s)).unwrap().of(s, 0);
            assert!(super::same_graph(&composed, &derived), "{s:?}: {}", composed.differences(&derived));
        }
        // A name that is no module of the library: its run derives it (and reports it).
        assert!(super::composed_here(&seed(&["no/such.rerail"], &[])).unwrap().is_none());
        // A program file of the run's own (a test's, a policy): its includes placed by their first byte, its own
        // `core.rerail` (none in T's shape), each name's candidate beside it absent, and the phases it names.
        let dir = tempfile::tempdir().unwrap();
        let files = [
            ("two.rerail", "\n#include \"python/env.rerail\"\n// between\n#include \"core.rerail\"\n.decl x(s: symbol)\n"),
            ("phase.rerail", "#include \"core.rerail\"\n.decl values__x(s: symbol)\n.decl y(s: symbol)\ny(s) :- values__x(s).\n"),
            ("none.rerail", ".decl z(s: symbol)\n"),
        ];
        for (name, text) in files {
            let path = dir.path().join(name);
            std::fs::write(&path, text).unwrap();
            let s = super::Seed::File(dunce::canonicalize(&path).unwrap());
            let composed = super::composed_here(&s).unwrap().expect("its names are the library's modules");
            let derived = super::derive(std::slice::from_ref(&s)).unwrap().of(&s, 0);
            assert!(super::same_graph(&composed, &derived), "{name}: {}", composed.differences(&derived));
        }
        // A program in T's shape reads its files without `core.rerail`: its modules are the plan's `bare` variant, which
        // the library's graphs do not hold (decision 0639 §1), so its run derives its graph.
        let t = dir.path().join("t.rerail");
        std::fs::write(&t, "#include \"python/env.rerail\"\n.decl doc(d: number, p: symbol, m: symbol)\n").unwrap();
        assert!(super::composed_here(&super::Seed::File(dunce::canonicalize(&t).unwrap())).unwrap().is_none());
        // A name whose file stands beside the program file: its run resolves it.
        std::fs::write(dir.path().join("core.rerail"), ".decl w(s: symbol)\n").unwrap();
        let beside = super::Seed::File(dunce::canonicalize(dir.path().join("none.rerail")).unwrap());
        assert!(super::composed_here(&beside).unwrap().is_none());
        // A module of the library is the library's run's to derive (the template's, with every module).
        let lib = dunce::canonicalize(crate::code_rule_dsl::logic::rr::library()).unwrap();
        assert!(super::composed_here(&super::Seed::File(lib.join("python/env.rerail"))).unwrap().is_none());
    }

    /// Seeds composed of the library's modules take the modules none holds from one run for them all, not a run a seed:
    /// a build's first run composed its 300 rule files' graphs one after another, each its modules' run (36 runs).
    #[test]
    fn composed_seeds_take_their_modules_from_one_run() {
        let dir = tempfile::tempdir().unwrap();
        let seeds: Vec<super::Seed> = [("a.rerail", "python/env.rerail"), ("b.rerail", "python/conditions.rerail")]
            .iter()
            .map(|(name, module)| {
                let path = dir.path().join(name);
                std::fs::write(&path, format!("#include \"core.rerail\"\n#include \"{module}\"\n.decl {}(s: symbol)\n", &name[..1])).unwrap();
                super::Seed::File(dunce::canonicalize(&path).unwrap())
            })
            .collect();
        // No images, as a build's first run finds none.
        super::without_images(|| {
            let before = super::derive_runs();
            let graphs = super::graphs(&seeds).unwrap();
            assert_eq!(graphs.len(), 2);
            assert_eq!(super::derive_runs() - before, 1, "the seeds' modules in one run");
            for s in &seeds {
                assert!(super::composed_here(s).unwrap().is_some(), "{s:?} is composed of the library's modules");
            }
            for (s, g) in seeds.iter().zip(&graphs) {
                let derived = super::derive(std::slice::from_ref(s)).unwrap().of(s, 0);
                assert!(super::same_graph(g, &derived), "{s:?}: {}", g.differences(&derived));
            }
        });
    }

    /// A phase program's graph from a run shared with other file seeds is its own (`Graph::of`): its walk through the
    /// phase programs' includes names no other seed's `core.rerail` (a module that was a seed of the run names it as a
    /// file seed), which held `<the module's dir>/core.rerail` absent in every graph that reached it.
    #[test]
    fn a_phase_programs_graph_is_its_own_whatever_run_derived_it() {
        let lib = dunce::canonicalize(crate::code_rule_dsl::logic::rr::library()).unwrap();
        let phase = super::Seed::File(dunce::canonicalize(crate::source_tree::native().join("src/code_rule_dsl/typing/programs/struct.rerail")).unwrap());
        let alone = super::derive(std::slice::from_ref(&phase)).unwrap().of(&phase, 0);
        let mut seeds: Vec<super::Seed> = ["c/env.rerail", "c/preprocess.rerail", "python/env.rerail"].iter().map(|m| super::Seed::File(lib.join(m))).collect();
        seeds.push(phase.clone());
        let shared = super::derive(&seeds).unwrap().of(&phase, seeds.len() - 1);
        assert!(super::same_graph(&shared, &alone), "{}", shared.differences(&alone));
    }

    /// A call's graphs share their look at each file (`Looks`): two kept graphs of one module, the module edited, and
    /// the next call finds both stale and derives both again, each holding the module's new digest; the look one graph
    /// took answers the other.
    #[test]
    fn graphs_sharing_a_module_all_see_its_edit() {
        let dir = std::env::temp_dir().join(format!("rerail-p0-shared-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("shared.rerail"), "t(1).\n").unwrap();
        for name in ["a", "b"] {
            std::fs::write(dir.join(format!("{name}.rerail")), format!("#include \"shared.rerail\"\n.decl {name}(x: number)\n{name}(1).\n.output {name}\n")).unwrap();
        }
        let seeds: Vec<super::Seed> = ["a", "b"].iter().map(|n| super::Seed::File(dunce::canonicalize(dir.join(format!("{n}.rerail"))).unwrap())).collect();
        let before: Vec<[u8; 32]> = super::graphs(&seeds).unwrap().iter().map(|g| g.digest()).collect();
        // A new size and content: the observer's stat sees it, whatever the clock's grain.
        std::fs::write(dir.join("shared.rerail"), "t(1).\nt(2).\n").unwrap();
        let after = super::graphs(&seeds).unwrap();
        for (k, g) in after.iter().enumerate() {
            assert_ne!(g.digest(), before[k], "{:?}'s graph still holds the old module:\n{}", seeds[k], g.describe());
            assert!(g.holds_now(), "{}", g.describe());
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A rule's include beside it whose directory lies outside phase 0's roots (`rules/../packs/…`, a benchmark's
    /// copy of a pack's tables): the loader refused it, so the graph does not hold it absent, and the graph holds while
    /// the file is there. Held absent, the graph never held, and phase 0 ran again on every run.
    #[test]
    fn a_candidate_outside_the_roots_is_not_held_absent() {
        let dir = std::env::temp_dir().join(format!("rerail-p0-absent-{}", std::process::id()));
        let (rules, packs) = (dir.join("rules"), dir.join("packs"));
        std::fs::create_dir_all(&rules).unwrap();
        std::fs::create_dir_all(&packs).unwrap();
        std::fs::write(packs.join("rerail-p0-absent-table.rerail"), "t(1).\n").unwrap();
        std::fs::write(rules.join("r.rerail"), "#include \"../packs/rerail-p0-absent-table.rerail\"\n.decl x(a: number)\nx(1).\n.output x\n").unwrap();
        let rule = dunce::canonicalize(rules.join("r.rerail")).unwrap();
        let graph = super::graphs(&[super::Seed::File(rule.clone())]).unwrap().remove(0);
        let described = graph.describe();
        assert!(!described.contains("rules/../packs/rerail-p0-absent-table.rerail"), "{described}");
        assert!(graph.holds_now(), "{described}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The module plan of library files `paths` (canonical, includes first), derived apart from phase 0, as the
    /// library's lowering derived it before phase 0 planned it (decision 0639 step 4): files that reach each other are
    /// one module; a module's scope is the modules its files reach; `core.rerail`, where it is one of `paths`, is in
    /// every other file's scope. Each file's digest, what each reaches, the modules' files, and their scopes.
    #[allow(clippy::type_complexity)]
    fn reference_plan(paths: &[PathBuf]) -> (Vec<[u8; 32]>, Vec<std::collections::BTreeSet<usize>>, Vec<Vec<usize>>, Vec<std::collections::BTreeSet<usize>>) {
        use crate::code_rule_dsl::logic::rr::{from_tape::S, library, read};
        use std::collections::BTreeSet;
        let canon = |p: &std::path::Path| dunce::canonicalize(p).ok();
        let core = canon(&library().join("core.rerail"));
        let canonical: Vec<PathBuf> = paths.iter().map(|p| canon(p).unwrap_or_else(|| p.clone())).collect();
        let at = |p: &std::path::Path| canonical.iter().position(|q| q == p);
        let n = paths.len();
        let mut direct: Vec<BTreeSet<usize>> = Vec::with_capacity(n);
        let mut digests: Vec<[u8; 32]> = Vec::with_capacity(n);
        for (i, path) in paths.iter().enumerate() {
            let (statements, file) = read(path).unwrap();
            digests.push(file.sha256.unwrap_or_default());
            let mut mine: BTreeSet<usize> = BTreeSet::new();
            if let Some(c) = core.as_deref().and_then(at).filter(|&c| c != i) {
                mine.insert(c);
            }
            for s in statements {
                let Some(S::Include(name)) = s.what() else { continue };
                let found = [library().join(name.as_str()), path.parent().unwrap().join(name.as_str())].into_iter().find_map(|p| canon(&p));
                mine.insert(found.as_deref().and_then(at).unwrap_or_else(|| panic!("{}: {name} is not among the files", path.display())));
            }
            mine.remove(&i);
            direct.push(mine);
        }
        let mut reach = direct;
        loop {
            let mut grew = false;
            for i in 0..n {
                let more: BTreeSet<usize> = reach[i].iter().flat_map(|&j| reach[j].iter().copied()).collect();
                let before = reach[i].len();
                reach[i].extend(more);
                grew |= reach[i].len() != before;
            }
            if !grew {
                break;
            }
        }
        let mut unit_of = vec![usize::MAX; n];
        let mut units: Vec<Vec<usize>> = Vec::new();
        for i in 0..n {
            if unit_of[i] != usize::MAX {
                continue;
            }
            let members: Vec<usize> = (i..n).filter(|&j| j == i || (reach[i].contains(&j) && reach[j].contains(&i))).collect();
            for &j in &members {
                unit_of[j] = units.len();
            }
            units.push(members);
        }
        let scopes = units.iter().enumerate().map(|(u, members)| members.iter().flat_map(|&i| reach[i].iter().map(|&j| unit_of[j])).filter(|&v| v != u).collect()).collect();
        (digests, reach, units, scopes)
    }

    /// T3 (decision 0639 §1): phase 0 plans a program's modules as a plan derived apart from it does (`reference_plan`):
    /// the same modules (each named by its variant and its files' digests), scopes and ranks, for programs of a pack,
    /// a program in T's shape (its modules without `core.rerail`) and a phase program. Every module has a key, one key
    /// whichever seed's graph holds it and whatever order the seeds are stated in.
    #[test]
    fn phase_0_plans_the_modules_as_the_library_lowering_does() {
        use std::collections::{BTreeMap, BTreeSet};
        let lib = dunce::canonicalize(crate::code_rule_dsl::logic::rr::library()).unwrap();
        let native = crate::source_tree::native();
        let mut files: Vec<PathBuf> = std::fs::read_dir(lib.join("../packs/python")).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "rerail")).collect();
        files.sort();
        files.truncate(6);
        files.push(native.join("src/code_rule_dsl/typing/programs/calls_p3.rerail"));
        files.push(native.join("src/code_rule_dsl/typing/programs/struct.rerail"));
        // A program in T's shape: T's inputs declared by the program, and library modules without `core.rerail` (as
        // the typing program `calls.rerail` was, before decision 0677 retired it).
        let t_shape = crate::code_rule_dsl::fixtures::temp().with_extension("t-shape.rerail");
        std::fs::write(
            &t_shape,
            ".decl doc(d: number, path: symbol, module: symbol)\n.decl node(d: number, n: node, kind: symbol, start: number, end: number)\n\
             .decl child(p: node, c: node, i: number)\n.decl field(p: node, f: symbol, c: node)\n.decl text(n: node, s: symbol)\n\
             .decl kind(n: node, k: symbol)\n.decl docof(n: node, d: number)\n.input doc, node, child, field, text, kind, docof\n\
             .decl env(key: symbol, value: symbol)\n.decl dir_entry(dir: symbol, name: symbol, is_dir: number)\n\
             .decl file_line(path: symbol, i: number, text: symbol)\n.decl load(path: symbol, module: symbol, grammar: symbol)\n\
             .decl loaded(path: symbol, module: symbol, grammar: symbol)\n#include \"python/modules.rerail\"\n#include \"python/conditions.rerail\"\n",
        )
        .unwrap();
        files.push(t_shape.clone());
        let texts: Vec<String> = files.iter().map(|f| crate::code_rule_dsl::logic::settings::program_text(f).unwrap()).collect();
        let seeds: Vec<super::Seed> = texts.iter().map(|t| crate::code_rule_dsl::logic::rr::text_seed(t).unwrap().expect("includes")).collect();
        let hex = |d: &[u8; 32]| d.iter().map(|b| format!("{b:02x}")).collect::<String>();
        let forward = super::derive(&seeds).unwrap();
        let reversed: Vec<super::Seed> = seeds.iter().rev().cloned().collect();
        let backward = super::derive(&reversed).unwrap();
        let mut keys: BTreeMap<String, String> = BTreeMap::new();
        let mut bare = 0;
        for (k, (seed, (file, text))) in seeds.iter().zip(files.iter().zip(&texts)).enumerate() {
            let graph = forward.of(seed, k);
            assert_eq!(graph.plan, backward.of(seed, seeds.len() - 1 - k).plan, "{}: the plan with the seeds stated in reverse", file.display());
            // The plan derived apart, over the program's library files.
            let paths: Vec<PathBuf> = crate::code_rule_dsl::logic::rr::modules(text).unwrap().expect("modular").files.into_iter().map(|(p, _, _)| p).collect();
            let (digests, reach, units, scopes) = reference_plan(&paths);
            let variant = if paths.iter().any(|p| p.ends_with("core.rerail") && p.starts_with(&lib)) { "core" } else { "bare" };
            bare += usize::from(variant == "bare");
            let name = |u: usize| {
                let mut ds: Vec<String> = units[u].iter().map(|&i| hex(&digests[i])).collect();
                ds.sort();
                format!("{variant}:{}", ds.join("+"))
            };
            let rust: BTreeMap<String, (i64, BTreeSet<String>)> = (0..units.len())
                .map(|u| {
                    let closure: BTreeSet<usize> = units[u].iter().flat_map(|&i| reach[i].iter().copied().chain([i])).collect();
                    (name(u), (closure.len() as i64, scopes[u].iter().map(|&v| name(v)).collect()))
                })
                .collect();
            let rules: BTreeMap<String, (i64, BTreeSet<String>)> = graph.plan.iter().map(|(m, r)| (m.clone(), (r.rank, r.scope.clone()))).collect();
            assert_eq!(rules, rust, "{}: phase 0's plan against the reference plan", file.display());
            for (m, r) in &graph.plan {
                assert_eq!(r.key.len(), 64, "{}: {m} has a key", file.display());
                assert_eq!(keys.entry(m.clone()).or_insert_with(|| r.key.clone()), &r.key, "{m}: one key in every graph");
            }
        }
        assert!(bare > 0, "a program in T's shape among them");
        assert_eq!(keys.values().collect::<BTreeSet<_>>().len(), keys.len(), "a key a module");
        let _ = std::fs::remove_file(&t_shape);
    }

    /// Phase 0 over every `.rerail` file of `RERAIL_P0_RULES` (a pack's directory), as a pack's run reads them
    /// (`tools::program_texts`): one run of `bootstrap.rerail` for all. Run it twice for the warm figure.
    #[test]
    #[ignore = "a benchmark: RERAIL_P0_RULES=<a pack's directory>"]
    fn benchmark_phase_0_rules() {
        let dir = std::path::PathBuf::from(std::env::var("RERAIL_P0_RULES").expect("RERAIL_P0_RULES"));
        let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "rerail")).collect();
        files.sort();
        let before = crate::code_rule_dsl::logic::plan::corpus::observe(|o| {
            o.begin();
            o.counts
        });
        let start = crate::code_rule_dsl::logic::plan::corpus::thread_usage();
        let refs: Vec<&std::path::Path> = files.iter().map(|p| p.as_path()).collect();
        let texts = crate::code_rule_dsl::logic::settings::program_texts(&refs).unwrap();
        let resolved = crate::code_rule_dsl::logic::plan::corpus::thread_usage();
        let seeds: Vec<super::Seed> = texts.iter().filter_map(|t| crate::code_rule_dsl::logic::rr::text_seed(t).unwrap()).collect();
        let graphs = super::graphs(&seeds).unwrap();
        let keyed = crate::code_rule_dsl::logic::plan::corpus::thread_usage();
        let did = crate::code_rule_dsl::logic::plan::corpus::observe(|o| {
            o.flush();
            o.counts.since(&before)
        });
        let modules: std::collections::BTreeSet<&std::path::PathBuf> = graphs.iter().flat_map(|g| g.digests.keys()).collect();
        let cpu = |a: (f64, f64), b: (f64, f64)| (b.0 - a.0) + (b.1 - a.1);
        println!(
            "phase 0 over {} files of {}: {} texts with includes, {} modules; files {:.2} s, texts' graphs {:.2} s CPU (thread); peak RSS {:.0} MB\n  {did}",
            files.len(),
            dir.display(),
            seeds.len(),
            modules.len(),
            cpu(start, resolved),
            cpu(resolved, keyed),
            crate::code_rule_dsl::logic::plan::corpus::usage().2
        );
        // A run of `bootstrap.rerail` over the texts and over the library's files (a store's template), each timed
        // three times: the rules' cost, the files' tapes kept from the first.
        let lib = dunce::canonicalize(crate::code_rule_dsl::logic::rr::library()).unwrap();
        let library: Vec<super::Seed> = modules.iter().filter(|p| p.starts_with(&lib)).map(|p| super::Seed::File((*p).clone())).collect();
        for (what, seeds) in [("the texts", &seeds), ("the library's files", &library)] {
            let times: Vec<String> = (0..3).map(|_| {
                let at = crate::code_rule_dsl::logic::plan::corpus::thread_usage();
                let g = super::derive(seeds).unwrap();
                format!("{:.3} s ({} modules planned)", cpu(at, crate::code_rule_dsl::logic::plan::corpus::thread_usage()), g.plan.len())
            }).collect();
            println!("  a run of bootstrap.rerail over {what} ({}): {}", seeds.len(), times.join(", "));
        }
    }

    /// T4 (decision 0639 §3): a module is lowered once in a process. The answer inside the waves reads no store
    /// (decision 0104, aec6f2539e): it takes a module the process holds, else lowers it (deterministic, and cheap), and
    /// keeps its image behind the run. So a program's graph derived again asks for no module's lowering, and a program
    /// with a module the process does not hold asks for that module alone, once. (A store copied from the template
    /// lowered nothing only where the template was made in the same process: under Relax, not under a process a test.)
    #[test]
    fn phase_0_lowers_each_module_its_store_does_not_hold() {
        let lib = dunce::canonicalize(crate::code_rule_dsl::logic::rr::library()).unwrap();
        let text = crate::code_rule_dsl::logic::settings::program_text(&lib.join("python/conditions.rerail")).unwrap();
        let seed = crate::code_rule_dsl::logic::rr::text_seed(&text).unwrap().expect("includes");
        // The plan's modules this process lowered since `before`, by key: tests beside this one lower their own, and
        // the template, made in this process when the build is new, lowers every module (made first, here).
        let _ = crate::code_rule_dsl::logic::plan::corpus::test_store::template();
        let before = crate::code_rule_dsl::logic::rr::planned_modules_made();
        macro_rules! made {
            ($graph:expr) => {
                $graph
                    .plan
                    .values()
                    .map(|m| m.key.clone())
                    .filter(|k| crate::code_rule_dsl::logic::rr::planned_module_made(k) && crate::code_rule_dsl::logic::rr::planned_key(k).is_some_and(|h| !before.contains(&h)))
                    .collect::<Vec<String>>()
            };
        }
        let graph = super::derive(std::slice::from_ref(&seed)).unwrap().of(&seed, 0);
        assert!(!graph.plan.is_empty(), "{}", graph.describe());
        assert_eq!(graph.lowered.len(), graph.plan.len(), "every planned module lowered: {:?}", graph.lowered);
        assert_eq!(made!(graph), Vec::<String>::new(), "the template's modules, lowered again");
        let again = super::derive(std::slice::from_ref(&seed)).unwrap().of(&seed, 0);
        assert_eq!(again.lowered, graph.lowered, "the same images");
        assert_eq!(made!(again), Vec::<String>::new(), "the process's modules, lowered again");
        // A module of the program's own directory, beside it: lowered once.
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("extra.rerail"), ".decl extra(x: number)\nextra(1).\n").unwrap();
        std::fs::write(dir.path().join("p.rerail"), "#include \"python/env.rerail\"\n#include \"extra.rerail\"\n.decl y(x: number)\ny(x) :- extra(x).\n.output y\n").unwrap();
        let p = super::Seed::File(dunce::canonicalize(dir.path().join("p.rerail")).unwrap());
        let graph = super::derive(std::slice::from_ref(&p)).unwrap().of(&p, 0);
        let new = made!(graph);
        assert_eq!(new.len(), 1, "the new module alone: {}", graph.describe());
        assert_eq!(graph.lowered.len(), graph.plan.len());
        let again = super::derive(std::slice::from_ref(&p)).unwrap().of(&p, 0);
        assert_eq!(made!(again), new, "lowered once");
    }

    /// T9 (decision 0639 §4): a module's key names its scope's files by their interfaces (`p0_interface`), so an
    /// edit of a rule's body in its scope keeps its key, and its image, while an edit of a declaration there does not.
    #[test]
    fn a_modules_key_names_its_scopes_interfaces() {
        let dir = tempfile::tempdir().unwrap();
        // The keys of the modules of base.rerail (1) and of top.rerail (2), each found by its file's digest in its name.
        let keys = |base: &str| -> std::collections::BTreeMap<i64, String> {
            std::fs::write(dir.path().join("base.rerail"), base).unwrap();
            std::fs::write(dir.path().join("top.rerail"), "#include \"base.rerail\"\n.decl top(x: number)\ntop(x) :- base(x).\n").unwrap();
            std::fs::write(dir.path().join("p.rerail"), "#include \"top.rerail\"\n.decl y(x: number)\ny(x) :- top(x).\n.output y\n").unwrap();
            let p = super::Seed::File(dunce::canonicalize(dir.path().join("p.rerail")).unwrap());
            let graph = super::derive(std::slice::from_ref(&p)).unwrap().of(&p, 0);
            assert_eq!(graph.lowered.len(), graph.plan.len(), "every planned module lowered: {}", graph.describe());
            let of = |file: &str| -> String {
                let d = graph.digests.iter().find(|(p, _)| p.ends_with(file)).map(|(_, d)| d.iter().map(|b| format!("{b:02x}")).collect::<String>()).unwrap_or_else(|| panic!("{file}: {}", graph.describe()));
                graph.plan.iter().find(|(name, _)| name.ends_with(&d)).map(|(_, m)| m.key.clone()).unwrap_or_else(|| panic!("{file}'s module: {}", graph.describe()))
            };
            [(1, of("base.rerail")), (2, of("top.rerail"))].into()
        };
        let before = keys(".decl c(x: number)\nc(1).\n.decl base(x: number)\nbase(x) :- c(x).\n");
        let body = keys(".decl c(x: number)\nc(1).\n.decl base(x: number)\nbase(x) :- c(x), x > 0.\n");
        assert_ne!(before[&1], body[&1], "base's own file changed: its key");
        assert_eq!(before[&2], body[&2], "a rule's body in its scope: top's key as it was");
        let decl = keys(".decl c(x: number)\nc(1).\n.decl d(x: number)\n.decl base(x: number)\nbase(x) :- c(x), x > 0.\n");
        assert_ne!(body[&2], decl[&2], "a declaration in its scope: top's key");
        let fact = keys(".decl c(x: number)\nc(1).\nc(2).\n.decl d(x: number)\n.decl base(x: number)\nbase(x) :- c(x), x > 0.\n");
        assert_ne!(decl[&2], fact[&2], "a fact in its scope: top's key");
    }

    /// T14 (decision 0639 §6a): a module's tail key (`p0_tail_key`) names its scope's files by their bytes, so an edit
    /// of a rule's body in its scope tails it again and lowers nothing again: its key, by its scope's interfaces, stays.
    /// Phase 0 keeps every planned module's tail (`p0_module_tailed`).
    #[test]
    fn a_body_edit_in_a_scope_tails_its_readers_again_and_lowers_none_again() {
        let dir = tempfile::tempdir().unwrap();
        // Each module's (key, tail key): base.rerail's (1) and top.rerail's (2).
        let keys = |base: &str| -> std::collections::BTreeMap<i64, (String, String)> {
            std::fs::write(dir.path().join("base.rerail"), base).unwrap();
            std::fs::write(dir.path().join("top.rerail"), "#include \"base.rerail\"\n.decl top(x: number)\ntop(x) :- base(x).\n").unwrap();
            std::fs::write(dir.path().join("p.rerail"), "#include \"top.rerail\"\n.decl y(x: number)\ny(x) :- top(x).\n.output y\n").unwrap();
            let p = super::Seed::File(dunce::canonicalize(dir.path().join("p.rerail")).unwrap());
            let graph = super::derive(std::slice::from_ref(&p)).unwrap().of(&p, 0);
            assert_eq!(graph.tailed.len(), graph.plan.len(), "every planned module tailed: {}", graph.describe());
            assert!(graph.plan.values().all(|m| graph.tailed.contains_key(&m.tail)), "{}", graph.describe());
            let of = |file: &str| -> (String, String) {
                let d = graph.digests.iter().find(|(p, _)| p.ends_with(file)).map(|(_, d)| d.iter().map(|b| format!("{b:02x}")).collect::<String>()).unwrap_or_else(|| panic!("{file}: {}", graph.describe()));
                graph.plan.iter().find(|(name, _)| name.ends_with(&d)).map(|(_, m)| (m.key.clone(), m.tail.clone())).unwrap_or_else(|| panic!("{file}'s module: {}", graph.describe()))
            };
            [(1, of("base.rerail")), (2, of("top.rerail"))].into()
        };
        let before = keys(".decl c(x: number)\nc(1).\n.decl base(x: number)\nbase(x) :- c(x).\n");
        let body = keys(".decl c(x: number)\nc(1).\n.decl base(x: number)\nbase(x) :- c(x), x > 0.\n");
        assert_ne!(before[&1], body[&1], "base's own file changed: its keys");
        // Top's image is the one kept under its key, which the edit leaves: it is not lowered again.
        assert_eq!(before[&2].0, body[&2].0, "a rule's body in its scope: top's key as it was");
        assert_ne!(before[&2].1, body[&2].1, "a rule's body in its scope: top's tail key");
        // By key, as tests beside this one lower and tail their own modules.
        use crate::code_rule_dsl::logic::rr::{planned_module_made, planned_tail_made};
        assert!(planned_module_made(&body[&1].0), "base lowered again");
        assert!(planned_tail_made(&body[&1].1) && planned_tail_made(&body[&2].1), "base and top tailed again");
    }

    /// A graph read back from the store's kept facts or the shipped image is the graph kept: its module plan and
    /// its modules' images too (decision 0639 §1, §3). The kept facts (t33 step 2) held no plan, and every text whose
    /// graph was composed of a module read back from them failed ("core.rerail: in no module of phase 0's plan").
    #[test]
    fn a_graph_kept_and_read_back_keeps_its_plan() {
        let lib = dunce::canonicalize(crate::code_rule_dsl::logic::rr::library()).unwrap();
        let seed = super::Seed::File(lib.join("core.rerail"));
        let graph = super::graph(&seed).unwrap();
        assert!(!graph.plan.is_empty(), "core.rerail's graph plans its own module");
        let (facts, image) = super::through_kept_forms(&graph).expect("the forms read back");
        for (form, g) in [("kept facts", &facts), ("image", &image)] {
            assert!(super::same_graph(g, &graph), "{form}: {}", g.differences(&graph));
            assert_eq!(g.plans, graph.plans, "{form}: the plans");
        }
    }

    /// A graph read back from the facts a store keeps it as (t33 step 2) holds its module plan and its modules' images
    /// (decision 0639): kept without them, a later process's run found every library file in no module of its plan,
    /// and refused to link.
    #[test]
    fn a_kept_graph_reads_back_with_its_module_plan() {
        let lib = dunce::canonicalize(crate::code_rule_dsl::logic::rr::library()).unwrap();
        let text = crate::code_rule_dsl::logic::settings::program_text(&lib.join("python/conditions.rerail")).unwrap();
        let seed = crate::code_rule_dsl::logic::rr::text_seed(&text).unwrap().expect("includes");
        let graph = super::graph(&seed).unwrap();
        assert!(!graph.plan.is_empty(), "{}", graph.describe());
        let read = graph.kept_and_read().expect("the kept graph reads");
        assert_eq!(read.plan, graph.plan, "the module plan, as made");
        assert_eq!(read.lowered, graph.lowered, "the modules' images, as made");
        assert!(super::same_graph(&read, &graph), "{}", graph.differences(&read));
    }

    /// T5 (decision 0639 §3): a graph whose module's image the store does not hold does not hold (`Graph::holds`), so
    /// `graphs` derives it again in that store, which asks for the lowering; a reused run of phase 0 checks its answer
    /// by the same look (`rr::planned_module_held`, the record's `p0_lower_req` entry).
    #[test]
    fn a_graph_holds_only_while_its_modules_images_are_held() {
        let lib = dunce::canonicalize(crate::code_rule_dsl::logic::rr::library()).unwrap();
        let text = crate::code_rule_dsl::logic::settings::program_text(&lib.join("python/conditions.rerail")).unwrap();
        let seed = crate::code_rule_dsl::logic::rr::text_seed(&text).unwrap().expect("includes");
        let graph = super::graph(&seed).unwrap();
        assert!(graph.holds_now(), "{}", graph.describe());
        assert!(graph.lowered.keys().all(|k| crate::code_rule_dsl::logic::rr::planned_module_held(k)));
        let gone = "ab".repeat(32);
        assert!(!crate::code_rule_dsl::logic::rr::planned_module_held(&gone));
        let mut without = (*graph).clone();
        without.lowered.insert(gone, "cd".repeat(32));
        assert!(!without.holds_now(), "a graph naming an image no store holds");
    }

    /// A graph a store keeps as facts (t33 step 2) reads back as the graph it was: its module plan (decision 0639 §1)
    /// and its modules' images too. Kept without them, a graph read back planned no module, and a text that took it
    /// found `core.rerail` in none ("in no module of phase 0's plan"): the test stores' template held no library.
    #[test]
    fn a_graph_kept_as_facts_keeps_its_plan() {
        let lib = dunce::canonicalize(crate::code_rule_dsl::logic::rr::library()).unwrap();
        let text = crate::code_rule_dsl::logic::settings::program_text(&lib.join("python/conditions.rerail")).unwrap();
        let seed = crate::code_rule_dsl::logic::rr::text_seed(&text).unwrap().expect("includes");
        let graph = super::graph(&seed).unwrap();
        assert!(!graph.plan.is_empty(), "{}", graph.describe());
        let back = graph.kept_and_read().expect("the graph read back from its facts");
        assert_eq!(back.plan, graph.plan, "the module plan");
        assert_eq!(back.lowered, graph.lowered, "the modules' images");
        assert_eq!(back.digests, graph.digests, "the modules' digests");
        // A rule file outside the library, including a pack's table beside it (`../../../packs/…`), as the rules do.
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("r.rerail"), "#include \"python/ruff-classes.rerail\"\n#include \"../../../packs/python/rules/lib/ruff-ruf013-implicit-optional.stdlib.rerail\"\n.decl k(m: symbol)\nk(m) :- stdlib_module(m).\n.output k\n").unwrap();
        let seed = super::Seed::File(dunce::canonicalize(dir.path().join("r.rerail")).unwrap());
        let graph = super::derive(std::slice::from_ref(&seed)).unwrap().of(&seed, 0);
        let back = graph.kept_and_read().expect("the graph read back from its facts");
        assert!(!graph.plan.is_empty(), "{}", graph.describe());
        // The pack's table keeps its include's spelling here (`lib/../../../packs/…`, a module of the library, decision 0639
        // §2), and is the program's canonical `packs/…` spelled once (`Library::scope`).
        let table = lib.join("../../../packs/python/rules/lib/ruff-ruf013-implicit-optional.stdlib.rerail");
        assert_eq!(crate::code_rule_dsl::logic::rr::one_spelling(&table), dunce::canonicalize(&table).unwrap(), "one spelling");
        assert_eq!(format!("{back:#?}"), format!("{graph:#?}"), "the graph, as its facts keep it");
    }
