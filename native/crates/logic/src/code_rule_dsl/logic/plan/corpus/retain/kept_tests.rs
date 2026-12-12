use rerail_blocks::vector::Vector;
use super::*;
use crate::code_rule_dsl::logic::{native::component, profile, rr};

const SPACE: [u8; 32] = [51; 32];
const KEY: [u8; 32] = [17; 32];

type V = Arc<crate::code_rule_dsl::logic::program_image::Version>;

/// A program's version, as a run reads it (t36 item 7).
fn pl(p: &V) -> crate::code_rule_dsl::logic::plan::body::Placed { crate::code_rule_dsl::logic::plan::body::Placed::whole(p.clone()) }
/// A program's strata, each by its relations' names, as a run computes them once and passes them on.
fn st(p: &V) -> crate::code_rule_dsl::logic::front::Components {
    let s = crate::code_rule_dsl::logic::program_image::manager::analysis::<crate::code_rule_dsl::logic::program_image::Strata>(p).unwrap();
    crate::code_rule_dsl::logic::front::Components::of_names(s.sccs.iter().map(|scc| scc.iter().map(|&r| p.rel_name(r))))
}

/// The text of `count` inputs, each filtered into its result: a relation of rows, not a view of its input (a bare copy
/// is one, Q37, and is never kept, Q421).
fn fixture_text(count: usize) -> String {
    let mut text = String::new();
    for i in 0..count {
        text += &format!(".decl input{i}(x:number)\n.input input{i}\n.decl result{i}(x:number)\nresult{i}(x) :- input{i}(x), x >= 0.\n");
    }
    text
}

/// An entry of `rows`, flat, of `types`' columns, at partition `part`: a relation's (part 0) in canonical order, a
/// granule's or statistics' words as given (`retain::kept_flat`).
fn put(rel: &KeptRel, part: i64, digest: u64, reads: Vec<(String, u64)>, types: Vec<u8>, rows: rerail_blocks::vector::Vector<i64>) -> KeptPut {
    let rows = crate::content_store::kept_facts::BlockFlat::of_rows(&rows, types.len(), part != DOCS_PART);
    KeptPut { rel: rel.name.clone(), ident: rel.ident, part, digest, reads, what: crate::content_store::kept_facts::KeptWhat::Picked(Box::new(rows)), types }
}
/// An input's documents' table (`DOCS_PART`: `[document, sum, rows]` a row), searched on column 0 as the run's own
/// are written (`DocRows`, `Order::Declared`).
fn put_docs(rel: &KeptRel, digest: u64, rows: rerail_blocks::vector::Vector<i64>) -> KeptPut {
    let rows = crate::content_store::kept_facts::BlockFlat::of_rows(&rows, 3, false).on_column_0();
    KeptPut { rel: rel.name.clone(), ident: rel.ident, part: DOCS_PART, digest, reads: vec![], what: crate::content_store::kept_facts::KeptWhat::Picked(Box::new(rows)), types: vec![b'i'; 3] }
}
fn gone(rel: &KeptRel, part: i64) -> KeptPut {
    KeptPut { rel: rel.name.clone(), ident: rel.ident, part, digest: 0, reads: vec![], types: vec![], what: crate::content_store::kept_facts::KeptWhat::Gone }
}

fn fixture(store: &ContentStore, count: usize) -> (V, HashMap<String, u64>, InKept) {
    let prog = rr::parse_version(&fixture_text(count)).unwrap();
    let empty = Retained::bind_kept(store,SPACE,KEY,KEY,&pl(&prog),&st(&prog), &HashMap::new()).unwrap();
    let frames = empty.frames.unwrap();
    let mut puts = Vec::new();
    let mut now = HashMap::new();
    for i in 0..count {
        let input = format!("input{i}");
        let result = format!("result{i}");
        let rows: Vector<i64> = (1..=3).map(|d| (d << 32) | i as i64).collect();
        let source = component::columns_source(vec!["c0".into()], vec![Some(rows.clone())], rerail_blocks::order::Order::on(0, &[]));
        let docs = docs_of(source.as_ref(), 0, &crate::code_rule_dsl::logic::plan::Cells::plain(1));
        let d = digest(source.as_ref(), &crate::code_rule_dsl::logic::plan::Cells::plain(1));
        assert_eq!(digest_of_docs(&docs), d);
        now.insert(input.clone(), d);
        puts.push(put_docs(&frames.names[&input], d, docs.iter().flat_map(|(doc,(sum,n))| [*doc,*sum as i64,*n as i64]).collect()));
        for &row in &rows {
            puts.push(put(&frames.names[&input], granule(row >> 32, None), 0, vec![], vec![b'i'], rerail_blocks::vector![row]));
        }
        let rd = crate::code_rule_dsl::logic::plan::rows_digest(&crate::code_rule_dsl::logic::plan::Cells::plain(1), &rows, 3);
        puts.push(put(&frames.names[&result], DOCS_PART, rd, vec![(input,d)], vec![b'i'], rows));
    }
    store.queue_kept(SPACE, puts);
    (prog, now, frames)
}

#[test]
fn k4_admission_batches_input_digests_derived_rows_and_mixed_granules() {
    let _run = crate::code_rule_dsl::logic::run::scope(crate::code_rule_dsl::logic::native::width::Settings::from_env);
    profile::set(true);
    let dir = tempfile::tempdir().unwrap();
    let store = ContentStore::open(&dir.path().join("facts.sqlite")).unwrap();
    let (prog, now, frames) = fixture(&store, 131);
    store.queue_kept(SPACE, vec![put(&frames.names["result130"], DOCS_PART, 99, vec![("input130".into(),now["input130"].wrapping_add(1))], vec![b'i'], rerail_blocks::vector![999])]);
    let changed: HashMap<_,_> = now.iter().map(|(r,d)|(r.clone(),d.wrapping_add(1))).collect();
    profile::reset(); profile::set(true);
    let wave = profile::waves();
    let span = profile::span(|| "bulk K4 admission".into());
    let mut kept = Retained::bind_kept(&store,SPACE,KEY,KEY,&pl(&prog),&st(&prog), &HashMap::new()).unwrap();
    let cut = cut(Some(&kept),KEY,&pl(&prog),&st(&prog), &changed).unwrap();
    kept.load(&store,&cut,&pl(&prog),&Locations::new(),false,None).unwrap();
    assert_eq!(kept.input_srcs.len(), 131);
    assert_eq!(kept.rels.len(), 130);
    for i in 0..131 {
        let source = &kept.input_srcs[&format!("input{i}")];
        assert_eq!(source.len(),3);
        assert_eq!((0..3).map(|r|source.value(r,0)).collect::<Vec<_>>(),(1..=3).map(|d|(d<<32)|i as i64).collect::<Vec<_>>());
    }
    drop(span); drop(wave);
    let statements:u64=profile::sql_waits().iter().filter(|(p,s,_,_)|p.starts_with("bulk K4 admission")&&s.starts_with("store:")).map(|x|x.2).sum();
    profile::set(false);
    eprintln!("K4: 131 input headers, 393 granules, 130 derived entries: {statements} storage executions");
    assert!(statements<=16,"the space's blocks are bound once, not read a query per entry: {statements}");
}

#[test]
fn k4_clean_outputs_are_admitted_together_without_rerunning_their_producers() {
    let _run=crate::code_rule_dsl::logic::run::scope(crate::code_rule_dsl::logic::native::width::Settings::from_env);
    profile::set(true);
    let dir=tempfile::tempdir().unwrap();
    let store=ContentStore::open(&dir.path().join("facts.sqlite")).unwrap();
    let (_,_,_)=fixture(&store,130);
    let outputs=(0..130).map(|i|format!("result{i}")).collect::<Vec<_>>().join(", ");
    let prog=rr::parse_version(&format!("{}.output {outputs}\n",fixture_text(130))).unwrap();
    profile::reset(); profile::set(true);
    let wave=profile::waves();
    let span=profile::span(||"bulk output admission".into());
    let mut kept=Retained::bind_kept(&store,SPACE,KEY,KEY,&pl(&prog),&st(&prog),&HashMap::new()).unwrap();
    assert!(prog.output_names().iter().all(|r|kept.holds(r,&pl(&prog))),"raw output facts are sufficient to keep a derivation");
    let cut=Cut{clean:prog.output_names().into_iter().collect(),strata:(0,130),changed:vec![],views:Default::default(),idle:Default::default()};
    assert_eq!(kept.load(&store,&cut,&pl(&prog),&Locations::new(),false,None).unwrap(),Some((130,390)));
    for i in 0..130 {
        let rel=&kept.rels[&format!("result{i}")];
        let source=rel.source(&format!("result{i}"));
        assert_eq!((0..source.len()).map(|r|source.value(r,0)).collect::<Vec<_>>(),(1..=3).map(|d|(d<<32)|i as i64).collect::<Vec<_>>());
        assert!(rel.output.is_none(),"decoding belongs at the output boundary");
    }
    drop(span); drop(wave);
    let statements:u64=profile::sql_waits().iter().filter(|(p,s,_,_)|p.starts_with("bulk output admission")&&s.starts_with("store:")).map(|x|x.2).sum();
    profile::set(false);
    assert!(statements<=16,"130 outputs are bound from one mapping of the space, not a query each: {statements}");
}

#[test]
fn k4_retains_consumers_of_literal_facts_and_invalidates_them_when_the_literal_changes() {
    let dir=tempfile::tempdir().unwrap();
    let store=ContentStore::open(&dir.path().join("facts.sqlite")).unwrap();
    let text=".decl literal(x:number)\nliteral(1).\n.decl result(x:number)\nresult(x) :- literal(x), x > 0.\n.output result\n";
    let prog=rr::parse_version(text).unwrap();
    let empty=Retained::bind_kept(&store,SPACE,KEY,KEY,&pl(&prog),&st(&prog),&HashMap::new()).unwrap();
    let initial=cut(Some(&empty),KEY,&pl(&prog),&st(&prog),&HashMap::new()).unwrap();
    let computed=Retained{key:KEY,rels:HashMap::from([("result".into(),Kept{
        rel:InRel::flat(&[rerail_blocks::vector![1]],vec![b'i']),width:1,output:None,
    })]),..Default::default()};
    assert_eq!(computed.write_kept(&store,empty.in_kept().unwrap(),&pl(&prog),&Default::default(),&Locations::new(),&st(&prog),&initial,&[],&HashMap::new(),&BTreeSet::new(),&HashMap::new(),HashMap::new(),None, &std::collections::BTreeMap::new()).unwrap(),1);
    let restored=Retained::bind_kept(&store,SPACE,KEY,KEY,&pl(&prog),&st(&prog),&HashMap::new()).unwrap();
    assert_eq!(cut(Some(&restored),KEY,&pl(&prog),&st(&prog),&HashMap::new()).unwrap().strata,(0,1));
    let changed=rr::parse_version(&text.replace("literal(1).","literal(2).")).unwrap();
    let restored=Retained::bind_kept(&store,SPACE,KEY,KEY,&pl(&changed),&st(&changed),&HashMap::new()).unwrap();
    assert_eq!(cut(Some(&restored),KEY,&pl(&changed),&st(&changed),&HashMap::new()).unwrap().strata,(1,1),"literal rows participate in the relation's identity");
    let external=rr::parse_version(&format!("{text}\n.input literal\n")).unwrap();
    let empty=Retained::bind_kept(&store,[52;32],KEY,KEY,&pl(&external),&st(&external),&HashMap::new()).unwrap();
    let initial=cut(Some(&empty),KEY,&pl(&external),&st(&external),&HashMap::new()).unwrap();
    assert_eq!(computed.write_kept(&store,empty.in_kept().unwrap(),&pl(&external),&Default::default(),&Locations::new(),&st(&external),&initial,&[],&HashMap::new(),&BTreeSet::new(),&HashMap::new(),HashMap::new(),None, &std::collections::BTreeMap::new()).unwrap(),0,
        "a relation with literal rows AND external inputs still needs a runtime dependency digest");
}

/// A run reads one commit of the space's blocks (decision 0401 F3): a derived entry replaced after the run bound the
/// space is not seen by it. Its old rows are the commit's, as its digests are: old metadata never certifies new rows.
#[test]
fn a_derived_entry_replaced_after_the_run_bound_its_space_is_not_seen() {
    let dir=tempfile::tempdir().unwrap();
    let store=ContentStore::open(&dir.path().join("facts.sqlite")).unwrap();
    let (prog,now,frames)=fixture(&store,1);
    let mut kept=Retained::bind_kept(&store,SPACE,KEY,KEY,&pl(&prog),&st(&prog), &HashMap::new()).unwrap();
    let changed=now.iter().map(|(r,d)|(r.clone(),d.wrapping_add(1))).collect();
    let cut=cut(Some(&kept),KEY,&pl(&prog),&st(&prog),&changed).unwrap();
    store.queue_kept(SPACE, vec![put(&frames.names["result0"], DOCS_PART, 99, vec![], vec![b'i'], rerail_blocks::vector![999])]);
    assert!(kept.load(&store,&cut,&pl(&prog),&Locations::new(),false,None).unwrap().is_some());
    assert_eq!(kept.rels["result0"].rel.live_rows().unwrap(), (1..=3).map(|d| d << 32).collect::<Vector<i64>>(), "the bound commit's rows");
    // The next run reads the new commit.
    let next=Retained::bind_kept(&store,SPACE,KEY,KEY,&pl(&prog),&st(&prog), &HashMap::new()).unwrap();
    assert_eq!(next.in_kept().unwrap().derived["result0"].digest, 99);
}

/// An input granule replaced after the run bound the space is not seen by it: the old side of maintenance is the
/// commit's rows.
#[test]
fn an_input_granule_replaced_after_the_run_bound_its_space_is_not_seen() {
    let dir=tempfile::tempdir().unwrap();
    let store=ContentStore::open(&dir.path().join("facts.sqlite")).unwrap();
    let (prog,now,frames)=fixture(&store,1);
    let mut kept=Retained::bind_kept(&store,SPACE,KEY,KEY,&pl(&prog),&st(&prog), &HashMap::new()).unwrap();
    let changed=now.iter().map(|(r,d)|(r.clone(),d.wrapping_add(1))).collect();
    let cut=cut(Some(&kept),KEY,&pl(&prog),&st(&prog),&changed).unwrap();
    store.queue_kept(SPACE, vec![put(&frames.names["input0"], granule(1, None), 0, vec![], vec![b'i'], rerail_blocks::vector![(1<<32)|999])]);
    assert!(kept.load(&store,&cut,&pl(&prog),&Locations::new(),false,None).unwrap().is_some());
    let src=&kept.input_srcs["input0"];
    assert_eq!((0..src.len()).map(|r| src.value(r,0)).collect::<Vec<_>>(), (1..=3).map(|d| d << 32).collect::<Vector<i64>>(), "the bound commit's rows");
}

/// An input whose documents' entry is gone is not kept: its readers derive again, cold. A run that bound the space
/// before still reads the entry, of its commit.
#[test]
fn an_input_whose_documents_entry_is_gone_runs_its_readers_again() {
    let dir = tempfile::tempdir().unwrap();
    let store = ContentStore::open(&dir.path().join("facts.sqlite")).unwrap();
    let (prog, now, frames) = fixture(&store, 1);
    let before = Retained::bind_kept(&store,SPACE,KEY,KEY,&pl(&prog),&st(&prog), &HashMap::new()).unwrap();
    store.queue_kept(SPACE, vec![gone(&frames.names["input0"], DOCS_PART)]);
    assert!(!before.in_kept().unwrap().inputs.is_empty(), "bound before: its commit's entry");
    let kept = Retained::bind_kept(&store,SPACE,KEY,KEY,&pl(&prog),&st(&prog), &HashMap::new()).unwrap();
    assert!(kept.inputs.is_empty());
    assert!(kept.in_kept().unwrap().derived.is_empty());
    let cold = cut(Some(&kept),KEY,&pl(&prog),&st(&prog), &now).unwrap();
    assert_eq!(cold.strata, (1, 1));
    assert!(cold.clean.is_empty());
}

/// A changed input with a granule its documents' entry names but the space does not keep fails the load: the cut
/// is recomputed and its readers derive again, and nothing kept of the old frames is republished as current.
#[test]
fn failed_k4_admission_makes_a_clean_consumer_run_again() {
    let dir = tempfile::tempdir().unwrap();
    let store = ContentStore::open(&dir.path().join("facts.sqlite")).unwrap();
    let (prog, now, frames) = fixture(&store, 1);
    store.queue_kept(SPACE, vec![gone(&frames.names["input0"], granule(2, None))]);
    let mut kept = Retained::bind_kept(&store,SPACE,KEY,KEY,&pl(&prog),&st(&prog), &HashMap::new()).unwrap();
    let changed = now.iter().map(|(r,d)|(r.clone(),d.wrapping_add(1))).collect();
    let cut = cut(Some(&kept),KEY,&pl(&prog),&st(&prog),&changed).unwrap();
    assert!(kept.load(&store, &cut, &pl(&prog), &Locations::new(), false, None).unwrap().is_none());
    assert!(kept.input_srcs.is_empty() && kept.rels.is_empty());
    let rerun = cut_again(&kept, &prog, &now);
    assert!(rerun.clean.is_empty());
    assert_eq!(rerun.strata.0, rerun.strata.1);
    assert!(kept.in_kept().unwrap().derived.is_empty(), "new results must be republished");
}

fn cut_again(kept: &Retained, prog: &V, now: &HashMap<String, u64>) -> Cut {
    cut(Some(kept),KEY,&pl(prog),&st(prog), now).unwrap()
}

/// Smoking gun 3 (t34, 2026-11-13): an export's kept rows are grouped by the column the memo attributes them by (the
/// split's locations), not by the first node column. `p197_arg_at(d, i, a: node)` was kept by column 2 and the memo
/// attributed it by column 0, so every edit refused the kept inputs ("memo entry is gone").
#[test]
fn kept_rows_are_grouped_by_the_column_the_memo_attributes_them_by() {
    let prog = rr::parse_version(".decl arg_at(d:number, i:number, a:node)\n.input arg_at\n").unwrap();
    assert_eq!(group_col(&pl(&prog), &Locations::new(), "arg_at"), 2, "with no location: the node column");
    let located: Locations = [("arg_at".to_owned(), rerail_blocks::vector![0])].into_iter().collect();
    assert_eq!(group_col(&pl(&prog), &located, "arg_at"), 0, "the memo's location column");
}

/// Smoking gun 4 (t34, 2026-11-13): whether an edit takes the kept inputs is known before the first wave, with the
/// reason when it does not (decision 0104: the waves read no entry of the store). The fallback found out inside the
/// waves and read the store there.
#[test]
fn the_kept_inputs_are_known_before_the_waves_with_why_not() {
    let dir = tempfile::tempdir().unwrap();
    let store = ContentStore::open(&dir.path().join("facts.sqlite")).unwrap();
    let prog = rr::parse_version(".decl input0(x:number)\n.input input0\n.decl result0(x:number)\nresult0(x) :- input0(x).\n").unwrap();
    let why = kept_inputs_stored(&store, SPACE, KEY, &pl(&prog), &["input0".to_owned()]).unwrap().expect_err("an empty store holds no kept inputs");
    assert!(why.contains("input0"), "the reason names the input: {why}");
    let (prog, _, _) = fixture(&store, 1);
    kept_inputs_stored(&store, SPACE, KEY, &pl(&prog), &["input0".to_owned()]).unwrap().expect("the frames of its documents are stored");
}

/// Q151 (2026-11-16): the check runs before the run's own space is bound, in a process an earlier run of which bound
/// the space before it kept anything. Through that earlier binding no input had an entry, and every edit of a phased
/// run decoded its memo hits whole. The check reads the space's last commit (`Bound::of`).
#[test]
fn the_kept_inputs_are_found_past_an_earlier_runs_snapshot() {
    let dir = tempfile::tempdir().unwrap();
    let store = ContentStore::open(&dir.path().join("facts.sqlite")).unwrap();
    let early = rr::parse_version(".decl input0(x:number)\n.input input0\n").unwrap();
    store.queue_kept(SPACE, vec![put(&KeptRel { name: "other".into(), ident: [9; 32] }, 0, 1, vec![], vec![b'i'], rerail_blocks::vector![1])]);
    let earlier = kept_read::Bound::of(&store, &SPACE).unwrap().unwrap();
    assert!(earlier.entry("input0", &input_ident("input0", &pl(&early), &KEY), DOCS_PART).is_none(), "the earlier binding holds no entry of the input");
    let (prog, _, _) = fixture(&store, 1);
    kept_inputs_stored(&store, SPACE, KEY, &pl(&prog), &["input0".to_owned()]).unwrap().expect("found in the space's last commit");
}

/// Q20: a kept input is bound where its granules lie, not decoded before the cross part runs: its rows' count and
/// each owner's range come from its documents' entry, and no row is read to bind it. A granule whose rows are not as
/// many as its owners' is refused.
#[test]
fn a_kept_input_is_bound_where_its_granules_lie() {
    let dir = tempfile::tempdir().unwrap();
    let store = ContentStore::open(&dir.path().join("facts.sqlite")).unwrap();
    let (prog, _, frames) = fixture(&store, 2);
    let rels = ["input0".to_owned(), "input1".to_owned()];
    let kept = kept_inputs(&store, SPACE, KEY, &pl(&prog), &rels).unwrap().expect("the inputs' entries are as kept");
    let (good, other) = (&kept["input0"].source, &kept["input1"].source);
    assert_eq!((good.len(), other.len()), (3, 3), "each input's rows counted from its granules' entries");
    let one = kept["input1"].ranges().unwrap()[&3];
    assert_eq!(other.value(one.0 as usize, 0), (3 << 32) | 1, "input1's row of document 3, from its range");
    let mut rows: Vector<i64> = (0..3).map(|r| good.value(r, 0)).collect();
    rows.sort_unstable();
    assert_eq!(rows, (1..=3).map(|d| d << 32).collect::<Vector<i64>>(), "input0 read as kept");
    // input1's granule of document 2 holds two rows: more than its owner's.
    store.queue_kept(SPACE, vec![put(&frames.names["input1"], granule(2, None), 0, vec![], vec![b'i'], rerail_blocks::vector![(2 << 32) | 1, (7 << 32) | 1])]);
    let Err(why) = kept_inputs(&store, SPACE, KEY, &pl(&prog), &rels).unwrap() else { panic!("a granule not of its owners' rows is refused") };
    assert!(why.contains("input1") && why.contains("owners"), "{why}");
}

/// Smoking gun 5 (t34, 2026-11-13): the retain budget is of memory, not of the store. A relation past it was neither
/// held nor written to the frames, so every next process derived it again (an edit ran 3,758 of 4,087 strata, 1,546
/// derived again). It is written, then let go.
#[test]
fn a_relation_past_the_retain_budget_is_written_to_the_frames_and_let_go() {
    let dir = tempfile::tempdir().unwrap();
    let store = ContentStore::open(&dir.path().join("facts.sqlite")).unwrap();
    let (prog, now, _) = fixture(&store, 2);
    let was = Retained::bind_kept(&store, SPACE, KEY,KEY, &pl(&prog), &st(&prog), &HashMap::new()).unwrap().frames.unwrap();
    let cut = cut(None, KEY, &pl(&prog), &st(&prog), &now).unwrap();
    let rows = |base: i64| component::InRel::flat(&(0..4).map(|i| rerail_blocks::vector![base + i]).collect::<Vec<_>>(), vec![b'i']);
    let derived = vec![("result0".to_owned(), 1, rows(100)), ("result1".to_owned(), 1, rows(200))];
    let mut next = after(None, KEY, now.clone(), &cut, derived, &BTreeMap::new(), &[], HashMap::new(), HashMap::new(), Default::default(), 0, false);
    assert_eq!(next.bytes(), 0, "nothing past the budget is held for the next run");
    assert_eq!(next.parts().1.len(), 2, "both are this run's to write");
    let written = next.write_kept(&store, &was, &pl(&prog),&Default::default(), &Locations::new(), &st(&prog), &cut, &[], &now, &BTreeSet::new(), &HashMap::new(),HashMap::new(),None, &std::collections::BTreeMap::new()).unwrap();
    assert_eq!(written, 8, "the rows past the budget are written to the frames");
    next.let_go_past();
    assert!(next.parts().1.is_empty(), "and then let go");
}

/// A relation a session keeps lies apart from the run's blocks (decision 0786), its statistics with it. Kept in them,
/// one row of it kept a whole block and every relation the run made in it: a session over the four TypeScript-tree
/// packs held a block of each of its 163 programs, 2.7 GB where the largest pack's own run peaks at 1.6 GB.
#[test]
fn a_kept_relation_lies_apart_from_the_runs_blocks_with_its_statistics() {
    let dir = tempfile::tempdir().unwrap();
    let store = ContentStore::open(&dir.path().join("facts.sqlite")).unwrap();
    let (prog, now, _) = fixture(&store, 1);
    let cut = cut(None, KEY, &pl(&prog), &st(&prog), &now).unwrap();
    let derived = component::InRel::flat(&(0..4).map(|i| rerail_blocks::vector![100 + i]).collect::<Vec<_>>(), vec![b'i']);
    assert!(!derived.lies_apart(), "a run's relation lies in a block it shares");
    let at = Arc::as_ptr(&derived) as *const u8 as usize;
    let measured = HashMap::from([(("result0".to_owned(), at), (vec![("c0".to_owned(), 4, 4, 100, 103)], Vec::new(), BTreeSet::new()))]);
    let next = after(None, KEY, now, &cut, vec![("result0".to_owned(), 1, Arc::clone(&derived))], &BTreeMap::new(), &[], measured, HashMap::new(), Default::default(), usize::MAX, false);
    let kept = &next.rels["result0"].rel;
    assert!(kept.lies_apart(), "kept in a block of its own");
    let rows = kept.source(vec!["c0".into()]);
    assert_eq!((0..rows.len()).map(|r| rows.value(r, 0)).collect::<Vec<_>>(), [100, 101, 102, 103]);
    assert!(next.measured("result0", kept).is_some(), "its statistics follow it");
}

/// Smoking gun 9 (t34, 2026-11-13), red until fixed. A kept relation's statistics are a part of its frame under its
/// rows' digest (decision 0120 §3), admitted with its rows by `load`. Rows read where the walk reaches them (`admit`,
/// decision 0117 step 4) took the rows and their levels, not the statistics, so every `__old` the edit planned with
/// was counted from its rows ("count run_scope from its rows", dozens an edit).
#[test]
fn rows_read_where_reached_come_with_their_kept_statistics() {
    let dir = tempfile::tempdir().unwrap();
    let store = ContentStore::open(&dir.path().join("facts.sqlite")).unwrap();
    let (prog, _, frames) = fixture(&store, 1);
    let stored = Retained::bind_kept(&store, SPACE, KEY,KEY, &pl(&prog), &st(&prog), &HashMap::new()).unwrap();
    let digest = stored.frames.as_ref().unwrap().derived["result0"].digest;
    let mut all = kept_stats::ByDigest::new();
    all.insert(("result0".to_owned(), digest), (vec![("result0_c0".to_owned(), 3, 3, 3, 3)], vec![], BTreeSet::new()));
    let words = kept_stats::to_words(&kept_stats::encode(&all));
    store.queue_kept(SPACE, vec![put(&frames.names["result0"], kept_stats::PART, digest, vec![], vec![b'i'], words)]);
    let kept = Retained::bind_kept(&store, SPACE, KEY,KEY, &pl(&prog), &st(&prog), &HashMap::new()).unwrap();
    assert!(kept.admit(&store, &pl(&prog), &["result0".to_owned()]).unwrap(), "its rows are read where reached");
    let at = Arc::as_ptr(&kept.late.borrow()["result0"].rel) as *const u8 as usize;
    let held = Arc::clone(&kept.late.borrow()["result0"].rel);
    assert_eq!(Arc::as_ptr(&held) as *const u8 as usize, at);
    assert!(kept.measured("result0", &held).is_some(), "its statistics come with its rows: not counted from them");
    assert!(kept.measured_all().contains_key(&("result0".to_owned(), at)), "and are carried to the next run");
}

/// A granule the space no longer keeps (forgotten, or never written) is a miss its reader is told of, so the part is
/// derived again: it was a failed run (`granule 9 of its stored rows is missing`, phase 0's rounds).
#[test]
fn an_inputs_missing_granule_is_a_miss_not_a_failure() {
    let dir = tempfile::tempdir().unwrap();
    let store = ContentStore::open(&dir.path().join("facts.sqlite")).unwrap();
    let (prog, _, frames) = fixture(&store, 1);
    let kept = Retained::bind_kept(&store, SPACE, KEY,KEY, &pl(&prog), &st(&prog), &HashMap::new()).unwrap();
    let all = kept.read_input(&store, &pl(&prog), &Locations::new(), "input0", None).unwrap();
    assert_eq!(all.unwrap().unwrap().len(), 3);
    store.queue_kept(SPACE, vec![gone(&frames.names["input0"], granule(2, None))]);
    let kept = Retained::bind_kept(&store, SPACE, KEY,KEY, &pl(&prog), &st(&prog), &HashMap::new()).unwrap();
    let why = kept.read_input(&store, &pl(&prog), &Locations::new(), "input0", None).unwrap().unwrap_err();
    assert!(why.contains(&format!("granule {} of its rows is not kept", granule(2, None))), "{why}");
}

/// Decision 0212: a kept frame's digests and granules are of its rows' content, not of a process's numbering of their
/// atoms. Two stores that numbered the same strings otherwise (as a forked process and the store do) digest the same
/// rows alike, part a text-owned input's owners alike, and still tell other rows apart; a kind column (no atom) is
/// read as it is.
#[test]
fn a_frames_digests_are_of_content_whichever_ids_its_atoms_have() {
    let dirs = [tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap()];
    let stores: Vec<ContentStore> = dirs.iter().map(|d| ContentStore::open(&d.path().join("facts.sqlite")).unwrap()).collect();
    let a = stores[0].intern_atoms(&["os.path", "join", "len"]).unwrap();
    let b = stores[1].intern_atoms(&["pad", "len", "join", "os.path"]).unwrap()[1..].to_vec();
    assert_ne!(a[0], b[2], "the two number `os.path` otherwise");
    // Rows (module, name, kind): two atom columns and a number.
    let types = *b"ssi";
    let rows = |ids: &[crate::content_store::Sym]| -> Vector<i64> { rerail_blocks::vector![i64::from(ids[0]), i64::from(ids[1]), 7, i64::from(ids[2]), i64::from(ids[1]), 7] };
    let (atoms_a, atoms_b) = (stores[0].atoms_handle(), stores[1].atoms_handle());
    let (ca, cb) = (crate::code_rule_dsl::logic::plan::Cells::new(&atoms_a, &types), crate::code_rule_dsl::logic::plan::Cells::new(&atoms_b, &types));
    let (ra, rb) = (rows(&a), rows(&[b[2], b[1], b[0]]));
    assert_ne!(ra, rb, "the same rows, held under other ids");
    let digest = crate::code_rule_dsl::logic::plan::rows_digest;
    assert_eq!(digest(&ca, &ra, 2), digest(&cb, &rb, 2), "the same rows' digest in either");
    let source = |r: &[i64]| component::columns_source(vec!["m".into(), "x".into(), "k".into()], (0..3).map(|c| Some(r.chunks(3).map(|row| row[c]).collect())).collect(), rerail_blocks::order::Order::on(0, &[]));
    assert_eq!(super::digest(source(&ra).as_ref(), &ca), super::digest(source(&rb).as_ref(), &cb), "a source's too");
    assert_eq!(super::digest(source(&ra).as_ref(), &ca), digest(&ca, &ra, 2), "a source's digest is its rows'");
    // Other rows, other digests: `len` and `os.path` swapped in one row.
    let other = vec![ra[3], ra[1], 7, ra[0], ra[1], 7];
    assert_eq!(digest(&ca, &other, 2), digest(&ca, &ra, 2), "a set: its rows' order does not count");
    let swapped = vec![ra[3], ra[1], 7, ra[3], ra[1], 8];
    assert_ne!(digest(&ca, &swapped, 2), digest(&ca, &ra, 2));
    // A text-owned input's owners part alike; a document (a node's owner) by its number.
    assert_eq!(granule(i64::from(a[0]), Some(&atoms_a)), granule(i64::from(b[2]), Some(&atoms_b)));
    assert_eq!(granule(5 << 32, None), granule(5 << 32, None));
    // By id, as before, the two differed.
    let plain = crate::code_rule_dsl::logic::plan::Cells::plain(3);
    assert_ne!(digest(&plain, &ra, 2), digest(&plain, &rb, 2), "ids are no content");
}

/// A source that reads its rows a value at a time and by ranges, never gathered by id (`Source::gather_in` false):
/// a view whose rows are made as they are read.
struct NoGather(Arc<dyn crate::code_rule_dsl::facts::vtab::Source>);

impl crate::code_rule_dsl::facts::vtab::Source for NoGather {
    fn columns(&self) -> Vec<String> {
        self.0.columns()
    }
    fn len(&self) -> usize {
        self.0.len()
    }
    fn estimated_matches(&self, column: usize, batch: bool) -> usize {
        self.0.estimated_matches(column, batch)
    }
    fn indexed(&self, column: usize) -> bool {
        self.0.indexed(column)
    }
    fn lookup(&self, column: usize, values: &[i64]) -> Option<rerail_blocks::vector::Vector<usize>> {
        self.0.lookup(column, values)
    }
    fn value(&self, row: usize, column: usize) -> i64 {
        self.0.value(row, column)
    }
    fn laid(&self) -> rerail_blocks::order::Laid {
        self.0.laid()
    }
}

/// A changed granule's rows (`picked_ids`: an owner's rows in short runs, owners interleaved over the source) read by
/// the store's writer as columns (`PickedRows::columns_into`) are its rows, whether read by ranges and gathers, by id
/// where they lie (a source that gathers, where the granules pick most of its rows: nothing decoded whole), or copied
/// from the source's columns decoded once for all its granules (`PickedRows::whole`, a source that cannot gather), and
/// the decode is shared: every granule of either read alike.
#[test]
fn a_picked_granules_columns_are_its_rows_by_ranges_or_the_whole_decode() {
    use rerail_blocks::packed::RowsIn as _;
    // Owners' rows in runs of 1 to 13, 40 owners taking turns; column 0 the owner's node ids (document << 32).
    let mut rows: Vec<[i64; 3]> = Vec::new();
    let mut i = 0i64;
    while rows.len() < 5_000 {
        let doc = (i * 7) % 40 + 1;
        for j in 0..(i % 13 + 1) {
            rows.push([doc << 32 | j, i * 31 - j, (i ^ j) % 5 - 2]);
        }
        i += 1;
    }
    let gathers = component::columns_source(vec!["n".into(), "a".into(), "b".into()], (0..3).map(|c| Some(rows.iter().map(|r| r[c]).collect())).collect(), rerail_blocks::order::Order::on(0, &[]));
    let made: Arc<dyn crate::code_rule_dsl::facts::vtab::Source> = Arc::new(NoGather(Arc::clone(&gathers)));
    let gr = |d: i64| granule(d, None);
    for (source, every) in [(&gathers, true), (&gathers, false), (&made, true), (&made, false)] {
        let gather = Arc::ptr_eq(source, &gathers);
        // Granules by the rows' owners, as `picked_ids` finds them (`document_of`).
        let changed: BTreeSet<i64> = rows.iter().map(|r| gr(super::super::memo::document_of(r[0]))).filter(|g| every || g % 2 == 0).collect();
        let (ids, ranges) = picked_ids(source.as_ref(), 0, &changed, &gr);
        assert!(!ranges.is_empty(), "some granule changed");
        let whole = Arc::new(std::sync::OnceLock::new());
        for (_, (lo, hi)) in &ranges {
            let picked = |whole: Option<Arc<std::sync::OnceLock<Vec<i64>>>>| PickedRows { source: Arc::clone(source), ids: Arc::clone(&ids), lo: *lo, hi: *hi, width: 3, memo: std::sync::atomic::AtomicU32::new(crate::code_rule_dsl::facts::vtab::NO_MEMO), whole };
            let n = (hi - lo) as usize;
            let want: Vec<i64> = (0..3).flat_map(|c| (0..n).map(move |r| (r, c))).map(|(r, c)| rows[ids.get(lo + r as u32, 0) as usize][c]).collect();
            for (how, p) in [("by ranges", picked(None)), ("whole", picked(Some(Arc::clone(&whole))))] {
                let mut got = vec![0i64; n * 3];
                p.columns_into(&mut got);
                assert_eq!(got, want, "granule rows {lo}..{hi} read {how} (every granule changed: {every}, gathers: {gather})");
            }
        }
        let decoded = whole.get().map(Vec::len);
        if gather {
            assert_eq!(decoded, None, "a source that gathers read by id, nothing decoded whole");
        } else {
            assert_eq!(decoded, Some(rows.len() * 3), "the source decoded once, whole");
        }
    }
}
