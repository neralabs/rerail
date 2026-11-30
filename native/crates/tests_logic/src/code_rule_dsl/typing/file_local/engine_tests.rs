//! Tests of this module that read what the engine registers as it loads (the languages): the engine's facade of
//! the module mounts them.
use super::*;

/// T's programs split into file-local relations and the rest: what the cross-file rest reads.
#[test]
fn t_programs_split_into_file_local_and_cross_file() {
    for name in ["calls_p3.rerail", "calls_rust.rerail", "workload.rerail"] {
        let path = crate::source_tree::native().join("src/code_rule_dsl/typing/programs").join(name);
        let v = crate::code_rule_dsl::logic::rr::parse_version(&crate::code_rule_dsl::logic::settings::program_text(&path).unwrap()).unwrap();
        let local = crate::code_rule_dsl::logic::program_image::manager::analysis::<FileLocal>(&v).unwrap().local.clone();
        let inputs = v.input_names();
        let derived: std::collections::BTreeSet<&str> = v.rules().map(|r| v.rel_name(r.head().rel())).collect();
        let global: Vec<&&str> = derived.iter().filter(|r| !local.contains(**r)).collect();
        let mut reads_base = std::collections::BTreeSet::new();
        let mut reads_local = std::collections::BTreeSet::new();
        for rule in v.rules().filter(|r| !local.contains(v.rel_name(r.head().rel()))) {
            for a in rule.body().filter_map(|l| l.atom()) {
                let rel = v.rel_name(a.rel());
                if inputs.iter().any(|x| x == rel) { reads_base.insert(rel.to_owned()); }
                if local.contains(rel) { reads_local.insert(rel.to_owned()); }
            }
        }
        // Projections of the tree are file-local; what an import binds is not.
        assert!(local.contains("kind"), "{name}");
        assert!(!local.contains("calls") && !local.contains("res") || name == "workload.rerail", "{name}");
        eprintln!("SPLIT {name}: {} local, {} cross-file {global:?}\n  cross-file reads base {reads_base:?}\n  and local {reads_local:?}", local.len(), global.len());
    }
}

/// An edit of a rule low in the program whose relation keeps its place is carried by splitting that relation alone:
/// its readers' places read only its place, which did not change (an early cutoff). The cone of its readers, every
/// relation here, was split again whole, as it was past half the relations: on every round of `points_to`'s push
/// (456 of 669 relations, 132 changed). The split carried equals a fresh split of the edited program.
#[test]
fn an_edit_that_moves_no_place_splits_only_the_relation_it_changed() {
    use crate::code_rule_dsl::logic::program_image::build::T;
    let mut src = String::from(".decl node(d: number, n: node, kind: symbol, start: number, end: number)\n.decl text(n: node, s: symbol)\n.input node, text\n");
    src.push_str(".decl r0(d: number, n: node, s: symbol)\nr0(d, n, s) :- node(d, n, \"identifier\", _, _), text(n, s).\n");
    for i in 1..10 {
        src.push_str(&format!(".decl r{i}(d: number, n: node, s: symbol)\nr{i}(d, n, s) :- r{}(d, n, s).\n", i - 1));
    }
    src.push_str(".output r9\n");
    let v = crate::code_rule_dsl::logic::rr::parse_version(&src).unwrap();
    let before = crate::code_rule_dsl::logic::program_image::manager::analysis::<FileLocal>(&v).unwrap();
    assert!((0..10).all(|i| before.local.contains(&format!("r{i}"))), "{:?}", before.local);
    // r0's rule, any identifier's kind read: r0 is placed by `n` and `d` as it was.
    let edited = {
        let mut b = v.builder();
        let r0 = v.rules().find(|r| v.rel_name(r.head().rel()) == "r0").unwrap().id();
        b.remove(r0);
        b.rule().head("r0", &[T::Var("d"), T::Var("n"), T::Var("s")]).atom("node", &[T::Var("d"), T::Var("n"), T::Wild, T::Wild, T::Wild]).atom("text", &[T::Var("n"), T::Var("s")]).finish().unwrap();
        b.finish_overlay().unwrap()
    };
    let _own = crate::code_rule_dsl::logic::profile::within(crate::code_rule_dsl::logic::run::Shared::new());
    crate::code_rule_dsl::logic::profile::set(true);
    let carried = crate::code_rule_dsl::logic::program_image::manager::carried::<FileLocal>(&v, &edited).unwrap();
    let decided: Vec<String> = crate::code_rule_dsl::logic::profile::decisions().into_keys().filter(|(topic, _)| topic.starts_with("the file-local split")).map(|(t, d)| format!("{t}: {d}")).collect();
    crate::code_rule_dsl::logic::profile::set(false);
    let fresh = crate::code_rule_dsl::logic::rr::parse_version(&src.replace("node(d, n, \"identifier\", _, _)", "node(d, n, _, _, _)")).unwrap();
    let fresh = crate::code_rule_dsl::logic::program_image::manager::analysis::<FileLocal>(&fresh).unwrap();
    assert_eq!((&carried.local, &carried.locations, &carried.constants, &carried.filters), (&fresh.local, &fresh.locations, &fresh.constants, &fresh.filters));
    assert!(decided.iter().any(|d| d.contains("carried across an edit: 1 of 10 relations split again, in 1 waves")), "{decided:?}");
}
