use super::*;
use crate::code_rule_dsl::language::{GrammarDialect, dialect_by_label};

/// A file as facts read it, with no request around it.
struct Text(String, Arc<crate::code_rule_dsl::tape::Text>);

impl SourceFile for Text {
    fn language(&self) -> &str {
        &self.0
    }
    fn source(&self) -> &Arc<crate::code_rule_dsl::tape::Text> {
        &self.1
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

fn facts(path: &str, language: &str, source: &str) -> Facts {
    let file = Text(language.to_owned(), Arc::new(crate::code_rule_dsl::tape::Text::from(source)));
    match build(&file).unwrap() {
        Built::Facts(facts) => facts,
        Built::Unparsed => panic!("{path} did not parse"),
    }
}

fn atom(language: &str, kind: &str) -> u32 {
    let lang: GrammarDialect = dialect_by_label(language).unwrap();
    kind_atom(tape_tag(lang).unwrap(), lang.kinds().kind_id(kind))
}

#[test]
fn columns_are_a_preorder_tree_with_children_and_kind_postings() {
    let f = facts("a.py", "python", "value = left + right\nprint(value)\n");
    let f_cache = f.own_cache();
    let f = f.read_in(f_cache.as_ref());
    assert_eq!(f.parent_or_none(0_u32), NONE);
    for id in 1..f.len() as u32 {
        let parent = f.parent(id).unwrap();
        assert!(parent < id, "a parent precedes its children in preorder");
        assert!(f.children(parent).contains(&id));
        assert!(id < f.subtree_end(parent));
        assert!(f.start(parent) <= f.start(id) && f.end(id) <= f.end(parent));
    }
    let identifiers = f.of_kind(atom("python", "identifier"));
    assert_eq!(
        identifiers.iter().map(|&id| f.text(id)).collect::<Vec<_>>(),
        ["value", "left", "right", "print", "value"]
    );
    assert_eq!(f.start_line(*identifiers.last().unwrap()), 2);
    assert!(f.of_kind(atom("python", "binary_operator")).iter().all(|&id| f.named(id)));
    assert!(!f.syntax_errors());
    assert!(f.depth() >= 4);
}

#[test]
fn abstract_classes_post_the_nodes_the_tape_records() {
    let f = facts("a.py", "python", "value = left + right\n");
    let f_cache = f.own_cache();
    let f = f.read_in(f_cache.as_ref());
    let expressions = f.of_class(atom("python", "expression"));
    let binary = f.of_kind(atom("python", "binary_operator"));
    assert_eq!(binary.len(), 1);
    assert!(expressions.contains(&binary[0]));
    // A class is not a concrete kind: no node has it as its own kind.
    assert!(f.of_kind(atom("python", "expression")).is_empty());
}

#[test]
fn every_dialect_reads_its_own_grammar_and_kinds_never_collide() {
    let python = facts("a.py", "python", "f(x)\n");
    let typescript = facts("a.ts", "typescript", "f(x);\n");
    let (python_cache, typescript_cache) = (python.own_cache(), typescript.own_cache());
    let (python, typescript) = (python.read_in(python_cache.as_ref()), typescript.read_in(typescript_cache.as_ref()));
    assert_eq!(typescript.of_kind(atom("typescript", "call_expression")).len(), 1);
    assert_eq!(python.of_kind(atom("python", "call")).len(), 1);
    let (p, t) = (python.kind(0) / KIND_STRIDE, typescript.kind(0) / KIND_STRIDE);
    assert_ne!(p, t);
    assert!((0..python.len() as u32).all(|id| python.kind(id) / KIND_STRIDE == p));
}

#[test]
fn the_digest_is_of_the_content_not_the_path() {
    let a = digest(&facts("a.py", "python", "x = 1\n"));
    assert_eq!(a, digest(&facts("b.py", "python", "x = 1\n")));
    assert_ne!(a, digest(&facts("a.py", "python", "x  = 1\n")));
    // Same kinds and spans, other text: a reader of `text` sees the difference, so the digest does.
    assert_ne!(a, digest(&facts("a.py", "python", "y = 2\n")));
}

/// The facts read the same tree in every format (decision 0293, step 4), whether held by a restored document or by
/// an image alone: every node's answers, the kind and class scans, and the lines.
#[test]
fn every_format_reads_the_same_facts_off_the_tape() {
    use crate::code_rule_dsl::{lines::LineTable, tape::{Grammar, TapeDoc, TapeImage, formats::Format}};
    for (label, source) in [
        ("python", "é = f(1)\r\nclass A:\r def f(self):\n  return 'x'\n"),
        ("python", "def broken(:\n    pass\n"),
        ("python", ""),
        ("javascript", "const x = (a) => a?.b ?? `x${a}`; // c\n"),
        ("typescript", "interface A { x?: number }; const x: A = {};\n"),
        ("rust", "fn main() { let x = Some(1); if let Some(y) = x { println!(\"{y}\"); } }"),
        ("php", "<?php function f($x) { return $x + 1; }\n"),
        ("sql", "SELECT a, count(*) FROM t GROUP BY a;"),
        ("vue", "<template><div>{{ value }}</div></template><script>let value = 1;</script>"),
        ("blade", "@if($ok)<div>{{ $value }}</div>@endif"),
        ("tsx", "const A = () => <div title=\"x\">text</div>;"),
        ("rr", ".decl item(n:number)\nitem(1).\n.output item\n"),
    ] {
        let lang = dialect_by_label(label).unwrap();
        let grammar = Grammar::new(lang).unwrap();
        let image = TapeImage::parse(&grammar, source, &|| false).unwrap().unwrap();
        let source = Arc::new(crate::code_rule_dsl::tape::Text::from(source));
        let lines = Arc::new(LineTable::new(&source, crate::code_rule_dsl::lines::terminators(lang)));
        let doc = TapeDoc::restore(Arc::clone(&source), Arc::clone(&grammar), &image.primary, &|| false).unwrap();
        let old = from_tape(&doc, Arc::clone(&lines)).unwrap();
        let old_cache = old.own_cache();
        let old_in = old.read_in(old_cache.as_ref());
        let same = from_image(Arc::clone(&source), &grammar, image.primary.clone(), Arc::clone(&lines)).unwrap();
        assert_eq!(digest(&old), digest(&same), "{label}");
        let (kinds, classes) = old_in.histogram();
        for format in Format::ALL {
            let new = from_image(Arc::clone(&source), &grammar, crate::code_rule_dsl::tape::formats::as_run(format, || TapeImage::parse(&grammar, &source, &|| false).unwrap().unwrap().primary), Arc::clone(&lines)).unwrap();
            let at = format!("{label} in {}: {source}", format.name());
            // A 16z tape read in a batch of its own: its blocks decoded into its cache.
            let new_cache = new.own_cache();
            let new = new.read_in(new_cache.as_ref());
            assert_eq!(old.len(), new.len(), "{at}");
            for id in 0..new.len() as u32 {
                assert_eq!((old_in.kind(id), old_in.parent(id), old_in.span(id), old_in.subtree_end(id), old_in.flags(id), old_in.field(id)),
                    (new.kind(id), new.parent(id), new.span(id), new.subtree_end(id), new.flags(id), new.field(id)), "{at}: node {id}");
                assert_eq!((old_in.start(id), old_in.end(id)), new.span(id), "{at}: node {id}");
                assert_eq!(old_in.children(id), new.children(id), "{at}: node {id}");
                assert_eq!(new.start_line(id), lines.line(new.start(id) as usize) as u32 + 1);
            }
            assert_eq!((kinds.clone(), classes.clone()), new.histogram(), "{at}");
            for &(kind, n) in &kinds {
                let nodes = new.of_kind(kind);
                assert_eq!(nodes.len() as u32, n, "{at}");
                assert_eq!(nodes, old_in.of_kind(kind), "{at}");
                assert!(nodes.iter().all(|&id| new.kind(id) == kind));
            }
            for &(class, _) in &classes {
                assert_eq!(new.of_class(class), old_in.of_class(class), "{at}");
            }
            assert_eq!(old_in.syntax_errors(), new.syntax_errors(), "{at}");
            assert_eq!(old_in.depth(), new.depth(), "{at}");
        }
    }
}

/// AD-001: the store keys a tape by its document, language and layout, not by the run's format, and a tape names its
/// own format (its magic). A tape a run of format 16 stored is read warm by a run of 16z, and the other way round,
/// each in the format it was written in.
#[test]
fn a_run_reads_the_tapes_another_formats_run_stored() {
    use crate::code_rule_dsl::build_ids::grammar_version;
    use crate::code_rule_dsl::tape;
    use crate::code_rule_dsl::tape::formats::{Format, this_thread_stores};
    use crate::code_rule_dsl::facts::core::build_cached_with_tape;
    for (wrote, reads) in [(Format::F16, Format::F16Z), (Format::F16Z, Format::F16), (Format::F16, Format::F17P), (Format::F17P, Format::F16), (Format::F17_ALL, Format::F16Z)] {
        let at = format!("written by {}, read by {}", wrote.name(), reads.name());
        let dir = tempfile::tempdir().unwrap();
        let cache = crate::content_store::ContentStore::open(&dir.path().join("p.sqlite")).unwrap();
        let file = Text("python".into(), Arc::new(format!("class A:\n    def f(self):\n        return g(1)\n{}", "x = 1\n".repeat(500)).into()));
        this_thread_stores(wrote);
        let (_, _, parsed) = build_cached_with_tape(&file, &cache, None, true).unwrap();
        let parsed = parsed.expect("the tape");
        assert_eq!(parsed.image.format(), wrote, "{at}: the writer's format");
        cache.written().unwrap();
        this_thread_stores(reads);
        let tag = i64::from(tape_tag(dialect_by_label("python").unwrap()).unwrap());
        let source = cache.source_by_hash(crate::content_store::HashKey::sha256(file.source().as_bytes())).unwrap().expect("the source, stored");
        let frame = cache.tape_frames_for(&[source], tag, grammar_version(), i64::from(tape::formats::stored_version())).unwrap().remove(0).unwrap_or_else(|| panic!("{at}: the stored tape, found under the reading run's key"));
        let (_, doc) = build_in_wave_with_tape(&file, &cache, None, Some(&frame), false, true).unwrap();
        let doc = doc.unwrap_or_else(|| panic!("{at}: the tape, read from the store"));
        assert_eq!(doc.image.format(), wrote, "{at}: read in the format it was written in");
        assert_eq!(doc.transducer_len(), parsed.transducer_len(), "{at}: its nodes");
        assert_eq!(doc.tape_digest().unwrap(), parsed.tape_digest().unwrap(), "{at}: its digest");
    }
}

/// Decision 0434 §4, step 6: a parsed tape's home holds its presence after it; the store keeps the two as one, and a
/// tape read back from the store answers each block's kinds as the parse's did, by the same read where it lies
/// (`tape_has_kind`). Format 16 and 16z alike: the stored frame is the tape's bytes as they are, and its presence is
/// read there unloaded.
#[test]
fn a_stored_tape_holds_the_presence_its_writer_made() {
    use crate::code_rule_dsl::build_ids::grammar_version;
    use crate::code_rule_dsl::tape::{self, PRESENCE_BLOCK};
    use crate::code_rule_dsl::tape::formats::{Format, this_thread_stores};
    use crate::code_rule_dsl::facts::core::build_cached_with_tape;
    for format in [Format::F16, Format::F16Z, Format::F17P] {
        this_thread_stores(format);
        let at = format.name();
        let dir = tempfile::tempdir().unwrap();
        let cache = crate::content_store::ContentStore::open(&dir.path().join("p.sqlite")).unwrap();
        // Past two blocks of nodes: the class is in the first alone.
        let file = Text("python".into(), Arc::new(format!("class A:\n    def f(self):\n        return g(1)\n{}", "x = 1\n".repeat(500)).into()));
        let (_, _, parsed) = build_cached_with_tape(&file, &cache, None, true).unwrap();
        let parsed = parsed.expect("the tape");
        assert!(parsed.has_presence(), "{at}: a parse lays its presence in the tape's home");
        cache.written().unwrap();
        let tag = i64::from(tape_tag(dialect_by_label("python").unwrap()).unwrap());
        let (gv, fv) = (grammar_version(), i64::from(tape::formats::stored_version()));
        let source = cache.source_by_hash(crate::content_store::HashKey::sha256(file.source().as_bytes())).unwrap().expect("the source, stored");
        let frame = cache.tape_frames_for(&[source], tag, gv, fv).unwrap().remove(0).expect("the tape, stored");
        let bytes = frame.in_place();
        let stored = tape::stored_presence(bytes, tag as u8).unwrap_or_else(|| panic!("{at}: the presence, stored"));
        let (_, doc) = build_in_wave_with_tape(&file, &cache, None, Some(&frame), false, true).unwrap();
        let doc = doc.expect("the tape, read from the store");
        assert!(doc.has_presence(), "{at}: a stored tape's home holds its presence");
        // Decision 0656 step 3: and its auxiliary index after it, the parse's bytes, read where they lie.
        let aux = parsed.image.aux_bytes().unwrap_or_else(|| panic!("{at}: a parse lays its auxiliary index in the tape's home"));
        assert_eq!(doc.image.aux_bytes(), Some(aux), "{at}: a stored tape's home holds its auxiliary index");
        let read = rerail_tape_format::aux_index::AuxIndex::read(aux).unwrap();
        assert_eq!(read.nodes() as usize, parsed.transducer_len(), "{at}: the index of the tape's nodes");
        let blocks = parsed.transducer_len().div_ceil(PRESENCE_BLOCK);
        assert!(blocks >= 2, "{blocks} blocks");
        let mut lacking = false;
        for kind in 0..400u16 {
            assert_eq!(doc.may_have_kind(kind), parsed.may_have_kind(kind), "{at}: kind {kind}");
            assert_eq!(stored.has_kind(u32::MAX, kind), parsed.may_have_kind(kind), "{at}: kind {kind}, unloaded");
            for b in 0..blocks {
                assert_eq!(doc.block_may_have_kind(b, kind), parsed.block_may_have_kind(b, kind), "{at}: block {b}, kind {kind}");
            }
            lacking |= parsed.may_have_kind(kind) && !parsed.block_may_have_kind(blocks - 1, kind);
        }
        assert!(lacking, "{at}: a kind of the document the last block lacks");
    }
}

/// AD-001's inventory: what a product tape's home holds past format 16's tape (its presence, its auxiliary index by
/// section), over the files under `RERAIL_HOME_PY` (Python) and `RERAIL_HOME_JSON` (JSON), each part's bytes and its
/// bytes under zstd 3. Run by name, `--ignored`.
#[test]
#[ignore]
fn a_homes_parts_measured() {
    use crate::code_rule_dsl::facts::core::build_cached_with_tape;
    use rerail_tape_format::aux_index::{ENTRY, HEADER};
    let names = ["", "LEAVES", "NAMES", "VOCAB", "SIBLINGS", "COUNTS", "RARE", "NAMED", "COMMENTS"];
    for (lang, var, ext) in [("python", "RERAIL_HOME_PY", "py"), ("json", "RERAIL_HOME_JSON", "json")] {
        let Some(dir) = std::env::var_os(var) else { continue };
        let (mut files, mut dirs) = (Vec::new(), vec![std::path::PathBuf::from(&dir)]);
        while let Some(d) = dirs.pop() {
            for p in std::fs::read_dir(&d).unwrap().flatten().map(|e| e.path()) {
                if p.is_dir() {
                    dirs.push(p);
                } else if p.extension().is_some_and(|e| e == ext) {
                    files.push(p);
                }
            }
        }
        files.sort();
        let store_dir = tempfile::tempdir().unwrap();
        let cache = crate::content_store::ContentStore::open(&store_dir.path().join("p.sqlite")).unwrap();
        let (mut nodes, mut tape, mut presence, mut aux, mut count) = (0usize, [0usize; 2], [0usize; 2], [0usize; 2], 0);
        let mut sections = [[0usize; 2]; 9];
        let z = |b: &[u8]| if b.is_empty() { 0 } else { zstd::bulk::compress(b, 3).unwrap().len() };
        for f in &files {
            let src = std::fs::read_to_string(f).unwrap();
            let file = Text(lang.into(), Arc::new(src.into()));
            let Ok((_, _, Some(doc))) = build_cached_with_tape(&file, &cache, None, true) else { continue };
            count += 1;
            nodes += doc.transducer_len();
            let home = doc.image.stored_extent();
            let p = rerail_tape_format::f16::placement(home).unwrap();
            let a = doc.image.aux_bytes().unwrap_or(&[]);
            let aux_at = home.len() - a.len();
            tape[0] += p.end;
            tape[1] += z(&home[..p.end]);
            presence[0] += aux_at - p.end;
            presence[1] += z(&home[p.end..aux_at]);
            aux[0] += a.len();
            aux[1] += z(a);
            if a.len() >= HEADER {
                let n = u16::from_le_bytes([a[6], a[7]]) as usize;
                for e in 0..n {
                    let d = HEADER + ENTRY * e;
                    let kind = u16::from_le_bytes([a[d], a[d + 1]]) as usize;
                    let off = u32::from_le_bytes(a[d + 8..d + 12].try_into().unwrap()) as usize;
                    let len = u32::from_le_bytes(a[d + 12..d + 16].try_into().unwrap()) as usize;
                    if kind < 9 {
                        sections[kind][0] += len;
                        sections[kind][1] += z(&a[off..off + len]);
                    }
                }
            }
        }
        eprintln!("== {lang}: {count} files, {nodes} nodes; bytes (zstd 3)");
        eprintln!("format 16's tape {} ({}); presence {} ({}); auxiliary index {} ({})", tape[0], tape[1], presence[0], presence[1], aux[0], aux[1]);
        for k in 1..9 {
            eprintln!("  {}: {} ({})", names[k], sections[k][0], sections[k][1]);
        }
    }
}

/// The tape access library's inputs (the page "Tape access library"): each file of `RERAIL_CAPTURE` parsed by the
/// product, in format 16 and in 16z, its stored home (tape, presence, auxiliary index) and its source written under
/// `RERAIL_CAPTURE_OUT`: `<label>/<name>.src`, `<label>/16/<name>.home`, `<label>/16z/<name>.home`.
/// `RERAIL_CAPTURE` is `label:dir:ext:max` items, comma-separated. Run by name, `--ignored`.
#[test]
#[ignore]
fn capture_homes_for_the_access_library() {
    use crate::code_rule_dsl::facts::core::build_cached_with_tape;
    use crate::code_rule_dsl::tape::formats::{Format, this_thread_stores};
    let (Some(sets), Some(out)) = (std::env::var("RERAIL_CAPTURE").ok(), std::env::var_os("RERAIL_CAPTURE_OUT")) else { return };
    let out = std::path::PathBuf::from(out);
    for item in sets.split(',') {
        let [label, dir, ext, max] = item.split(':').collect::<Vec<_>>()[..] else { panic!("{item}: label:dir:ext:max") };
        let max: usize = max.parse().unwrap();
        let (mut files, mut dirs) = (Vec::new(), vec![std::path::PathBuf::from(dir)]);
        while let Some(d) = dirs.pop() {
            for p in std::fs::read_dir(&d).unwrap().flatten().map(|e| e.path()) {
                if p.is_dir() {
                    dirs.push(p);
                } else if p.extension().is_some_and(|e| e == ext) {
                    files.push(p);
                }
            }
        }
        files.sort();
        files.truncate(max);
        let (mut kept, mut refused) = (0, 0);
        for format in [Format::F16, Format::F16Z] {
            std::fs::create_dir_all(out.join(label).join(format.name())).unwrap();
        }
        for (i, f) in files.iter().enumerate() {
            let Ok(src) = std::fs::read_to_string(f) else { continue };
            let name = format!("{i:05}");
            let mut homes = Vec::new();
            for format in [Format::F16, Format::F16Z] {
                this_thread_stores(format);
                let store = tempfile::tempdir().unwrap();
                let cache = crate::content_store::ContentStore::open(&store.path().join("p.sqlite")).unwrap();
                let file = Text(label.into(), Arc::new(src.clone().into()));
                match build_cached_with_tape(&file, &cache, None, true) {
                    Ok((_, _, Some(doc))) if doc.image.aux_bytes().is_some() => homes.push((format, doc.image.stored_extent().to_vec())),
                    _ => break,
                }
            }
            if homes.len() != 2 {
                refused += 1;
                continue;
            }
            std::fs::write(out.join(label).join(format!("{name}.src")), &src).unwrap();
            for (format, home) in homes {
                std::fs::write(out.join(label).join(format.name()).join(format!("{name}.home")), home).unwrap();
            }
            kept += 1;
        }
        eprintln!("{label}: {kept} files captured, {refused} refused, of {}", files.len());
    }
}
