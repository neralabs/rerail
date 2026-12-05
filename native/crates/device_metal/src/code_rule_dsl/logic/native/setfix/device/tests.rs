use rerail_blocks::vector::Vector;
    use rusqlite::Connection;
    use crate::code_rule_dsl::facts::vtab::syntax::PythonBatch as _;

    fn hex(s: &str) -> String {
        s.bytes().map(|b| format!("{b:02x}")).collect()
    }

    /// One stratum's seed joins run on the CPU and on the device: the same rows, and the same observed counts per
    /// step. The joins: a scan, a keyed join with a fused comparison and `docof`, a negation, a semi-join, a filter
    /// after a step that binds nothing, a `let`, constants in keys and heads; one rule whose second join's rows
    /// overflow the first guess of its table. The rules' rows, one head's, are written in place on the device
    /// (decision 0325 step 4): made distinct across the rules, and, with the head holding rows before the run (some
    /// of them derived again, some not), less those, read where they lie. Again with the head's room one row past its
    /// rows (`RERAIL_ROOMS_MAPPED=1`, decision 0603): mapped as its rows reach it, grown in its one program.
    #[test]
    fn a_strata_seeds_on_the_device_are_the_cpus_rows_and_counts() {
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        let mut x = 7u64;
        let mut next = |m: i64| {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((x >> 33) as i64).rem_euclid(m)
        };
        db.execute_batch("CREATE TEMP TABLE a (c0, c1); CREATE TEMP TABLE b (c0, c1); CREATE TEMP TABLE c (c0); CREATE TEMP TABLE u (c0, c1);").unwrap();
        for _ in 0..3000 {
            db.execute("INSERT INTO a VALUES (?1, ?2)", [((next(4) << 32) | next(500)), next(200)]).unwrap();
        }
        for _ in 0..4000 {
            db.execute("INSERT INTO b VALUES (?1, ?2)", [next(200), ((next(4) << 32) | next(500))]).unwrap();
        }
        for _ in 0..300 {
            db.execute("INSERT INTO c VALUES (?1)", [((next(4) << 32) | next(500))]).unwrap();
        }
        // One row a key (`u.c0`), most keys of `a.c1`: a lookup.
        for k in 0..180 {
            db.execute("INSERT INTO u VALUES (?1, ?2)", [k, 1000 + next(50)]).unwrap();
        }
        let src = |t: &str, cols: &str, types: &str| format!("t:x:{}:{}:{types}", hex(&format!("temp.{t}")), hex(cols));
        let (a, b, c, u) = (src("a", "c0, c1", "ii"), src("b", "c0, c1", "ii"), src("c", "c0", "i"), src("u", "c0, c1", "ii"));
        let rules = [
            // h0(x, z) :- a(x, y), b(y, z), z < x, @doc(z) = @doc(x), !c(z).
            format!("pos {a} v0 v1\npos {b} v1 v2\nlt v2 v0\ndeq v2 v0\nneg {c} v2\nhead v0 v2"),
            // h0(x, 7) :- a(x, 3), c(x).
            format!("pos {a} v0 i:3\npos {c} v0\nhead v0 i:7"),
            // h0(y, w) :- a(x, y), c(x), w = y, y != 5, d = @doc(x).
            format!("pos {a} v0 v1\npos {c} v0\nne v1 i:5\neq v2 v1\ndocof v3 v0\nhead v1 v2"),
            // h0(x, z) :- a(x, y), b(y, z): many rows (past the first guess of its table).
            format!("pos {a} v0 v1\npos {b} v1 v2\nhead v0 v2"),
            // h0(x, w) :- a(x, y), s = x + y, w = s / (y - 3), w < x: integer arithmetic, a zero divisor dropped.
            format!("pos {a} v0 v1\nfunc rr_add v2 v0 v1\nfunc rr_sub v3 v1 i:3\nfunc rr_div v4 v2 v3\nlt v4 v0\nhead v0 v4"),
            // h0(x, w) :- a(x, y), w = x * x % 7, max and min: the product overflows past the first document.
            format!("pos {a} v0 v1\nfunc rr_mul v2 v0 v0\nfunc mod v3 v2 i:7\nfunc rr_max v4 v3 v1\nfunc rr_min v5 v4 i:100\nhead v0 v5"),
            // Aggregates. h0(x, n) :- c(x), n = count : { a(x, _) }.
            format!("pos {c} v0\ncount {a} v0 _ v1\nhead v0 v1"),
            // h0(x, s) :- c(x), s = sum y : { a(x, y) }.
            format!("pos {c} v0\nsum {a} v0 _ 1 v1\nhead v0 v1"),
            // h0(z, m) :- b(y, z), m = min x : { a(x, y) }: by another key; a key with no rows has no minimum.
            format!("pos {b} v0 v1\nmin {a} _ v0 0 v2\nhead v1 v2"),
            // h0(x, y) :- a(x, y), y = max y2 : { a(x, y2) }: the value tested, not bound.
            format!("pos {a} v0 v1\nmax {a} v0 _ 1 v1\nhead v0 v1"),
            // h0(x, n) :- c(x), n = count : { b(_, _) }: no keys, the whole relation.
            format!("pos {c} v0\ncount {b} _ _ v1\nhead v0 v1"),
            // h0(x, z) :- a(x, y), c(x), !c(z), b(y, z)... as lookups: a test and a negated one found in the join's
            // stage (`mj::Stage::nlooks`), the negated one keyed by a slot the join binds, then a keyed join.
            format!("pos {a} v0 v1\npos {c} v0\npos {b} v1 v2\nneg {c} v2\nhead v0 v2"),
            // h0(x, w) :- a(x, y), u(y, w), w > 1020: a lookup that binds (`u` one row a key), its value tested.
            format!("pos {a} v0 v1\npos {u} v1 v2\nlt i:1020 v2\nhead v0 v2"),
            // h0(x, w) :- c(x), a(x, y), u(y, w): the lookup in a join's stage of many bindings, not a scan's.
            format!("pos {c} v0\npos {a} v0 v1\npos {u} v1 v2\nhead v0 v2"),
        ];
        for (held, rooms) in [(false, None), (true, None), (false, Some("1")), (true, Some("1"))] {
        let mut got = Vec::new();
        for device in [false, true] {
            let _rooms = rooms.filter(|_| device).map(|n| crate::code_rule_dsl::logic::plan::corpus::switches::set(&[("RERAIL_ROOMS_MAPPED", n)]));
            // The program's runs by their stages, whose heads it places in place (a class job's are held to them by
            // its own tests).
            let _classes = device.then(|| {
                use crate::code_rule_dsl::logic::profile;
                let mut now = (*profile::bound::<profile::Switches>().0).clone();
                now.push(("RERAIL_JOIN_CLASSES".to_owned(), "off".to_owned()));
                profile::bind(profile::Switches(std::sync::Arc::new(now)))
            });
            db.execute_batch("DROP TABLE IF EXISTS temp.h0; CREATE TEMP TABLE h0 (c0, c1);").unwrap();
            if held {
                // Rows the fourth rule derives again, and rows no rule derives.
                db.execute_batch("INSERT INTO temp.h0 SELECT a.c0, b.c1 FROM temp.a JOIN temp.b ON a.c1 = b.c0 LIMIT 700;").unwrap();
                for v in 0..300 {
                    db.execute("INSERT INTO temp.h0 VALUES (?1, ?2)", [-1 - v, v]).unwrap();
                }
            }
            let mut spec = vec!["name dev_test".to_owned()];
            if device {
                spec.push("device".into());
            }
            spec.push(if held { "rel h0 ii".into() } else { "rel h0 ii empty".into() });
            spec.extend(rules.iter().map(|r| format!("seed 0 {}", hex(r))));
            super::super::open(&db, &spec.join("\n")).unwrap();
            super::super::run(&db, "dev_test", 0).unwrap();
            let report = super::take_report();
            assert_eq!(report.as_ref().is_some_and(|r| r.refused.is_none()), device, "{report:?}");
            if let Some(r) = &report {
                // Its tables are sized on the device (decision 0603 step 5c): the large join, past the host's first
                // guess of it, runs once, in its stratum's one program.
                assert!(r.reruns == 0 && r.programs == 1, "the large join in one program, run once: {r:?}");
                assert!(r.placed > 1000 && r.placed == r.distinct, "the head's rows written in place: {r:?}");
                assert!(!held || r.in_place >= 1, "the rows held read in place: {r:?}");
                assert!(rooms.is_none() || r.room_remaps > 0, "the head's room grown as its rows reach it: {r:?}");
            }
            let counts = super::super::step_counts(&db, "dev_test").unwrap();
            let ranged = super::super::step_ranged(&db, "dev_test").unwrap();
            let unwalked = super::super::unwalked_steps(&db, "dev_test").unwrap();
            super::super::close(&db, "dev_test").unwrap();
            let mut rows: Vec<(i64, i64)> = db.prepare("SELECT c0, c1 FROM temp.h0").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
            rows.sort_unstable();
            got.push((rows, counts, ranged, unwalked));
        }
        assert!(got[0].0.len() > 1000, "{} rows", got[0].0.len());
        assert_eq!(got[0].0, got[1].0, "the device's rows are the CPU's (held: {held})");
        // The device's counts per step are the CPU's, but where the CPU's probe read a range of its index that a later
        // comparison bounds (`ranges`, Q245 item 5): there the probe yields only the rows in it (fewer, from the same
        // bindings), and the comparison's step, a filter now of rows that all pass, ends where the device's does.
        let (cpu, dev) = (&got[0].1, &got[1].1);
        if let Err(e) = counts_agree(cpu, dev, &got[0].2, &got[0].3) {
            panic!("{e} (held: {held})");
        }
        for (rule, (c, d)) in cpu.iter().zip(dev).enumerate() {
            assert_eq!(c.last(), d.last(), "rule {rule}: the head's bindings (held: {held})");
        }
        }
    }

    /// The join lab's catalogue (`shape_of`, `shapes.yaml`): two joins of the same steps over relations of other names
    /// are one shape, a join with a negation after them another, and each shape's rows per stage are the program's.
    #[test]
    fn joins_of_the_same_steps_over_other_relations_are_one_shape() {
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        db.execute_batch("CREATE TEMP TABLE sa (c0, c1); CREATE TEMP TABLE sb (c0, c1); CREATE TEMP TABLE sc (c0, c1); CREATE TEMP TABLE sd (c0, c1); CREATE TEMP TABLE sn (c0);").unwrap();
        for v in 0..400i64 {
            db.execute("INSERT INTO sa VALUES (?1, ?2)", [v, v % 37]).unwrap();
            db.execute("INSERT INTO sb VALUES (?1, ?2)", [v % 41, v + 1000]).unwrap();
            db.execute("INSERT INTO sc VALUES (?1, ?2)", [v * 3, v % 29]).unwrap();
            db.execute("INSERT INTO sd VALUES (?1, ?2)", [v % 31, v + 5000]).unwrap();
        }
        for v in 0..100i64 {
            db.execute("INSERT INTO sn VALUES (?1)", [v + 1000]).unwrap();
        }
        let src = |t: &str, cols: &str, types: &str| format!("t:x:{}:{}:{types}", hex(&format!("temp.{t}")), hex(cols));
        let (sa, sb, sc, sd, sn) = (src("sa", "c0, c1", "ii"), src("sb", "c0, c1", "ii"), src("sc", "c0, c1", "ii"), src("sd", "c0, c1", "ii"), src("sn", "c0", "i"));
        let rules = [
            format!("pos {sa} v0 v1\npos {sb} v1 v2\nhead v0 v2"),
            format!("pos {sc} v0 v1\npos {sd} v1 v2\nhead v0 v2"),
            format!("pos {sa} v0 v1\npos {sb} v1 v2\nneg {sn} v2\nhead v0 v2"),
        ];
        let joined = |l: &str, r: &str| -> u64 { db.query_row(&format!("SELECT count(*) FROM temp.{l} JOIN temp.{r} ON {l}.c1 = {r}.c0"), [], |r| r.get::<_, i64>(0)).unwrap() as u64 };
        let (ab, cd) = (joined("sa", "sb"), joined("sc", "sd"));
        // The run's records (`profile::merged`) this test's, so it reads them after the stratum's run.
        let _run = crate::code_rule_dsl::logic::profile::test_run();
        crate::code_rule_dsl::logic::profile::set(true);
        db.execute_batch("CREATE TEMP TABLE sh (c0, c1);").unwrap();
        let mut spec = vec!["name dev_shapes".to_owned(), "device".into(), "rel sh ii empty".into()];
        spec.extend(rules.iter().map(|r| format!("seed 0 {}", hex(r))));
        super::super::open(&db, &spec.join("\n")).unwrap();
        super::super::run(&db, "dev_shapes", 0).unwrap();
        let report = super::take_report();
        super::super::close(&db, "dev_shapes").unwrap();
        let shapes = crate::code_rule_dsl::logic::profile::take_join_shapes();
        crate::code_rule_dsl::logic::profile::set(false);
        assert!(report.as_ref().is_some_and(|r| r.refused.is_none()), "{report:?}");
        // Other tests' shapes may be counted beside these: ours are those whose last stage made `ab` and `cd` rows.
        let last = |t: &crate::code_rule_dsl::logic::profile::ShapeTotal| t.stages.last().map_or(0, |r| r[1]);
        let two = shapes.iter().find(|(_, t)| t.runs == 2 && last(t) == ab + cd);
        let (name, t) = two.unwrap_or_else(|| panic!("no shape run twice making {} rows: {:?}", ab + cd, shapes.iter().map(|(n, t)| (n, t.runs, last(t))).collect::<Vec<_>>()));
        assert_eq!(t.instances.len(), 2, "two joins, one shape: {name}");
        assert!(t.form.contains("kind: derived, arity: 2"), "its inputs are derived relations: {}", t.form);
        // Its negation an anti stage, or a negated lookup in the join's stage (`sn` one row a key): a column of whether
        // its lookup found a row (`mj::LOOKED`, kind 5).
        let looked = |form: &str| form.lines().any(|l| l.trim_start().starts_with("cols:") && l.contains("[5, "));
        let negated = shapes.iter().filter(|(n, t)| *n != name && t.runs == 1 && (t.form.contains("mode: anti") || looked(&t.form))).count();
        assert_eq!(negated, 1, "the negated join is another shape: {:?}", shapes.iter().map(|(n, t)| (n, t.runs, &t.form)).collect::<Vec<_>>());
    }

    /// Heads whose sorted dedups' keys are each a full 64 bits (a 16-bit tag and two columns of 24 bits each), four in
    /// one stratum: each sorts its keys in a level of its own, for no rank fits above them (t58 increment A's wide
    /// sort), and the stratum runs on the device, in one program, its rows the CPU's.
    #[test]
    fn heads_whose_sort_keys_are_64_bits_sort_apart_in_one_program() {
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        let mut x = 5u64;
        let mut next = |m: i64| {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((x >> 33) as i64).rem_euclid(m)
        };
        db.execute_batch("CREATE TEMP TABLE a (c0, c1);").unwrap();
        // Each column's least 0 and greatest 2^24 - 1: 24 bits each.
        db.execute("INSERT INTO a VALUES (0, 0), (16777215, 16777215)", []).unwrap();
        for _ in 0..2000 {
            db.execute("INSERT INTO a VALUES (?1, ?2)", [next(1 << 24), next(1 << 24)]).unwrap();
        }
        let a = format!("t:x:{}:{}:ii", hex("temp.a"), hex("c0, c1"));
        // hN(x, y) :- a(x, y), and the next ones of fewer rows: each head's key its source's bounds'.
        let rules = [
            format!("pos {a} v0 v1\nhead v0 v1"),
            format!("pos {a} v0 v1\nlt v1 v0\nhead v0 v1"),
            format!("pos {a} v0 v1\nlt v0 v1\nhead v0 v1"),
            format!("pos {a} v0 v1\nne v0 i:7\nhead v0 v1"),
        ];
        let mut got = Vec::new();
        for device in [false, true] {
            // The program's sort is what is tested: its runs' classes off (each class is held to the program by its
            // own tests).
            let _classes = device.then(|| {
                use crate::code_rule_dsl::logic::profile;
                let mut now = (*profile::bound::<profile::Switches>().0).clone();
                now.push(("RERAIL_JOIN_CLASSES".to_owned(), "off".to_owned()));
                profile::bind(profile::Switches(std::sync::Arc::new(now)))
            });
            let mut spec = vec!["name dev_wide".to_owned()];
            if device {
                spec.push("device".into());
            }
            for (h, r) in rules.iter().enumerate() {
                db.execute_batch(&format!("DROP TABLE IF EXISTS temp.h{h}; CREATE TEMP TABLE h{h} (c0, c1);")).unwrap();
                spec.push(format!("rel h{h} ii empty"));
                spec.push(format!("seed {h} {}", hex(r)));
            }
            super::super::open(&db, &spec.join("\n")).unwrap();
            super::super::run(&db, "dev_wide", 0).unwrap();
            let report = super::take_report();
            if device {
                let r = report.expect("a device report");
                assert!(r.refused.is_none(), "four 64-bit keys, sorted apart: {r:?}");
                assert_eq!(r.programs, 1, "one program: {r:?}");
            }
            super::super::close(&db, "dev_wide").unwrap();
            let rows: Vec<Vec<(i64, i64)>> = (0..rules.len())
                .map(|h| {
                    let mut rows: Vec<(i64, i64)> = db.prepare(&format!("SELECT c0, c1 FROM temp.h{h}")).unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
                    rows.sort_unstable();
                    rows
                })
                .collect();
            got.push(rows);
        }
        assert!(got[0][0].len() > 1000, "{} rows", got[0][0].len());
        assert_eq!(got[0], got[1], "the device's rows are the CPU's");
    }

    /// Whether the CPU's counts per step (`step_counts`) are the device's, by rule: the same at each step, but where
    /// the CPU's probe read a range of its index that a later comparison bounds (`ranged`, `step_ranged`; Q245 item
    /// 5). There the probe yields only the rows in it (fewer, from the same bindings), and each step after it reads
    /// and yields no more than the device's, until the comparison, a filter now of rows that all pass, ends where the
    /// device's does: from there they are the same again. The first difference past that, else none.
    ///
    /// A run of plan steps the CPU walks as one (`unwalked`, `unwalked_steps`: an atom and the tests its row program
    /// asks of its rows, `rowcode`'s fusion) is one step here, the run's first rows in and its last rows out: the
    /// device asks an input's tests a step each (`device::fused_at`), so its counts inside the run are its own.
    pub(super) fn counts_agree(cpu: &[Vec<(i64, i64)>], dev: &[Vec<(i64, i64)>], ranged: &[Vec<bool>], unwalked: &[Vec<bool>]) -> Result<(), String> {
        if cpu.len() != dev.len() {
            return Err(format!("{} rules on the CPU, {} on the device", cpu.len(), dev.len()));
        }
        for (rule, (c, d)) in cpu.iter().zip(dev).enumerate() {
            if c.len() != d.len() {
                return Err(format!("rule {rule}: {c:?} against {d:?}: its steps"));
            }
            let inside = |s: usize| unwalked.get(rule).and_then(|u| u.get(s)).copied().unwrap_or(false);
            // Each run's first step, and its counts: its first in, its last out.
            let runs = |x: &[(i64, i64)]| -> Vec<(usize, (i64, i64))> {
                let mut out: Vec<(usize, (i64, i64))> = Vec::new();
                for (s, &(a, b)) in x.iter().enumerate() {
                    match out.last_mut() {
                        Some((_, last)) if s > 0 && inside(s) => last.1 = b,
                        _ => out.push((s, (a, b))),
                    }
                }
                out
            };
            let (rc, rd) = (runs(c), runs(d));
            let (c, d): (Vec<(i64, i64)>, Vec<(i64, i64)>) = (rc.iter().map(|r| r.1).collect(), rd.iter().map(|r| r.1).collect());
            let firsts: Vec<usize> = rc.iter().map(|r| r.0).collect();
            // The counts end at the head's step (`step_tails`): where the run goes on past it, the CPU's last count holds
            // the tests after the end, the device's not, and the run is compared by its rows in.
            let cut = inside(c.len()) && !c.is_empty();
            let (c, d) = (&c, &d);
            let mut narrowed = false;
            for (s, (cs, ds)) in c.iter().zip(d).enumerate() {
                let at_range = ranged.get(rule).and_then(|r| r.get(firsts[s])).copied().unwrap_or(false);
                let probe = at_range && cs.0 == ds.0 && cs.1 < ds.1;
                let filter = narrowed && cs.0 <= ds.0 && cs.1 <= ds.1;
                let at_cut = cut && s + 1 == c.len() && cs.0 == ds.0;
                if !(cs == ds || probe || filter || at_cut) {
                    return Err(format!("rule {rule}, step {s}: the CPU's {cs:?}, the device's {ds:?}: {c:?} against {d:?} (ranged {:?})", ranged.get(rule)));
                }
                narrowed = (narrowed || probe) && cs != ds;
            }
        }
        Ok(())
    }

    /// A recursive stratum, a sparse graph's closure through a rule of two recursive atoms, run on the CPU and then on
    /// the device (`sizes`: its program's switches, `metal_join::ProgramSizes`): the device's report, its rows the
    /// CPU's.
    fn closure(sizes: &[(&str, &str)]) -> super::Report {
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        let mut x = 11u64;
        let mut next = |m: i64| {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((x >> 33) as i64).rem_euclid(m)
        };
        db.execute_batch("CREATE TEMP TABLE e (c0, c1);").unwrap();
        // A sparse graph of chains: its closure takes many rounds.
        for v in 0..100 {
            db.execute("INSERT INTO e VALUES (?1, ?2)", [v, v + 1]).unwrap();
            if next(5) == 0 {
                db.execute("INSERT INTO e VALUES (?1, ?2)", [v, next(100)]).unwrap();
            }
        }
        let e = format!("t:x:{}:{}:ii", hex("temp.e"), hex("c0, c1"));
        // h0(x, y) :- e(x, y).   h0(x, z) :- h0(x, y), h0(y, z), z != x (both atoms recursive: not a closure's walk).
        let seed = format!("pos {e} v0 v1\nhead v0 v1");
        let left = "pos d0 v0 v1\npos c0 v1 v2\nne v2 v0\nhead v0 v2".to_owned();
        let right = "pos c0 v0 v1\npos d0 v1 v2\nne v2 v0\nhead v0 v2".to_owned();
        let mut got = Vec::new();
        let mut report = None;
        for device in [false, true] {
            db.execute_batch("DROP TABLE IF EXISTS temp.h0; CREATE TEMP TABLE h0 (c0, c1);").unwrap();
            let mut spec = vec!["name dev_rec".to_owned()];
            if device {
                spec.push("device".into());
            }
            spec.push("rel h0 ii empty".into());
            spec.push(format!("seed 0 {}", hex(&seed)));
            spec.push(format!("join 0 0 {}", hex(&left)));
            spec.push(format!("join 0 0 {}", hex(&right)));
            super::super::open(&db, &spec.join("\n")).unwrap();
            let _sizes = device.then(|| crate::code_rule_dsl::logic::plan::corpus::switches::set(sizes));
            super::super::run(&db, "dev_rec", 0).unwrap();
            if device {
                report = super::take_report();
            }
            super::super::close(&db, "dev_rec").unwrap();
            let mut rows: Vec<(i64, i64)> = db.prepare("SELECT c0, c1 FROM temp.h0").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
            rows.sort_unstable();
            got.push(rows);
        }
        assert!(got[0].len() > 1000, "{} rows", got[0].len());
        assert_eq!(got[0], got[1], "the device's fixpoint is the CPU's");
        let r = report.expect("a device report");
        assert!(r.refused.is_none(), "{r:?}");
        r
    }

    /// A recursive stratum on the device: its rounds to the fixpoint there, the same rows as the CPU's waves.
    #[test]
    fn a_recursive_stratum_on_the_device_is_the_cpus_fixpoint() {
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        let gpu_jobs = || crate::code_rule_dsl::logic::lanes::executor_for(true).score().units[rerail_accel::Lane::Gpu.index()].jobs;
        let jobs0 = gpu_jobs();
        let r = closure(&[]);
        assert!(r.rounds > 5, "the closure takes rounds: {r:?}");
        // Its head's bound the rows it can reach (both its columns copied from e's: e's rows squared, within
        // `REACH_BYTES`), and its arena mapped as its claims reach it: no round stops and goes back to the host.
        assert_eq!(r.reruns, 0, "no round of the closure runs again: {r:?}");
        // Written in place into the head's block (decision 0325 step 4): none read back.
        assert!(r.placed > 1000 && r.placed == r.distinct, "the fixpoint's rows written in place: {r:?}");
        // Its total is probed by `v1` (the left rule) and made distinct of by both columns, each round: its block has
        // room for both indexes, so neither is refused (decision 0353 step 6).
        assert!(r.sorts > 0, "every round's indexes in their relations' blocks: {r:?}");
        assert!(gpu_jobs() > jobs0, "the device's rounds are a job on the GPU lane's scoreboard");
    }

    /// A program of rounds' rules run by their shapes' classes inside the program (`class_item`): a closure whose
    /// rules scan their head's delta, then probe a base relation (and keep the rows an anti-join passes), counted
    /// then copied, and grown into their tables' room; the rows and each rule's counts those of its stages (items
    /// off) and the CPU's.
    #[test]
    fn a_rounds_rules_run_by_their_class_items_are_the_cpus_fixpoint() {
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        // The classes run where the join program is the host's Rust: the CPU device, bound here on any machine.
        let _host = rerail_accel::gpu::shared::on_host();
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        let mut x = 5u64;
        let mut next = |m: i64| {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((x >> 33) as i64).rem_euclid(m)
        };
        db.execute_batch("CREATE TEMP TABLE e (c0, c1); CREATE TEMP TABLE c (c0);").unwrap();
        // Chains with jumps: the closure takes many rounds, each a delta's rows probing `e`.
        for v in 0..300 {
            db.execute("INSERT INTO e VALUES (?1, ?2)", [v, v + 1]).unwrap();
            if next(4) == 0 {
                db.execute("INSERT INTO e VALUES (?1, ?2)", [v, next(300)]).unwrap();
            }
        }
        for k in 0..30i64 {
            db.execute("INSERT INTO c VALUES (?1)", [k * 11]).unwrap();
        }
        let e = format!("t:x:{}:{}:ii", hex("temp.e"), hex("c0, c1"));
        let c = format!("t:x:{}:{}:i", hex("temp.c"), hex("c0"));
        // h0(x, y) :- e(x, y).   h0(x, z) :- h0Δ(x, y), e(y, z), !c(z).   h0(x, z) :- h0Δ(x, y), e(y, z), z < x.
        let seed = format!("pos {e} v0 v1\nhead v0 v1");
        let anti = format!("pos d0 v0 v1\npos {e} v1 v2\nneg {c} v2\nhead v0 v2");
        let back = format!("pos d0 v0 v1\npos {e} v1 v2\nlt v2 v0\nhead v0 v2");
        let mut got = Vec::new();
        for (device, items) in [(false, None), (true, Some("off")), (true, Some("count")), (true, Some("grow"))] {
            let _switch = items.map(|m| {
                use crate::code_rule_dsl::logic::profile;
                let mut now = (*profile::bound::<profile::Switches>().0).clone();
                now.push(("RERAIL_CLASS_ITEM".to_owned(), m.to_owned()));
                // Grown into its rows guessed, a round past them stops its program and its component runs again at
                // its exact size: more than one launch, by design.
                if m == "grow" {
                    now.push(("RERAIL_ONE_LAUNCH_CHECK".to_owned(), "log".to_owned()));
                }
                profile::bind(profile::Switches(std::sync::Arc::new(now)))
            });
            db.execute_batch("DROP TABLE IF EXISTS temp.h0; CREATE TEMP TABLE h0 (c0, c1);").unwrap();
            let mut spec = vec!["name dev_items".to_owned()];
            if device {
                spec.push("device".into());
            }
            spec.push("rel h0 ii empty".into());
            spec.push(format!("seed 0 {}", hex(&seed)));
            spec.push(format!("join 0 0 {}", hex(&anti)));
            spec.push(format!("join 0 0 {}", hex(&back)));
            super::super::open(&db, &spec.join("\n")).unwrap();
            super::super::run(&db, "dev_items", 0).unwrap();
            let report = super::take_report();
            if device {
                let r = report.as_ref().expect("a device report");
                assert!(r.refused.is_none(), "items {items:?}: {r:?}");
                assert!(r.rounds > 5, "items {items:?}: the closure takes rounds: {r:?}");
                assert_eq!(r.class_items > 0, items != Some("off"), "items {items:?}: the rounds' rules by their class items: {r:?}");
                // Counted then copied, its tables are placed by its counts: no round stops for room.
                if items == Some("count") {
                    assert_eq!(r.reruns, 0, "items {items:?}: {r:?}");
                }
            }
            let counts = super::super::step_counts(&db, "dev_items").unwrap();
            super::super::close(&db, "dev_items").unwrap();
            let mut rows: Vec<(i64, i64)> = db.prepare("SELECT c0, c1 FROM temp.h0").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
            rows.sort_unstable();
            got.push((rows, device.then_some(counts)));
        }
        assert!(got[0].0.len() > 1000, "{} rows", got[0].0.len());
        for (k, (rows, counts)) in got.iter().enumerate().skip(1) {
            assert_eq!(rows, &got[0].0, "mode {k}: the device's fixpoint is the CPU's");
            assert_eq!(counts, &got[1].1, "mode {k}: each rule's counts its stages'");
        }
    }

    /// Decision 0647's test: a sized scan whose first level's tiles are past those that add the sums before them
    /// themselves scans its sums as levels of their own. With every scan of two tiles past them (its levels' counts
    /// and its sorts' histograms), the closure's rows are the CPU's.
    #[test]
    fn a_sized_scan_past_its_own_tiles_scans_its_sums_as_levels() {
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        let r = closure(&[("RERAIL_SCAN_OWN_TILES", "1")]);
        assert!(r.rounds > 4, "the closure takes rounds: {r:?}");
    }

    /// Decision 0657's test: a round that does less work than the component's `narrow` hands it back to the CPU, its
    /// rows so far placed where the device wrote them, and the CPU's waves go on from them to the same fixpoint
    /// (`closure` compares the rows). The closure's seed round does about a hundred rows of work, and each round after
    /// it more: past that, its seed round hands it back; under it, every round runs on the device.
    #[test]
    fn a_narrow_round_hands_its_component_back_to_the_cpu() {
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        let whole = closure(&[]);
        assert!(!whole.handed && whole.rounds > 4, "no hand-back by default in a test: {whole:?}");
        let narrow = closure(&[("RERAIL_DEVICE_NARROW", "4000000000")]);
        assert!(narrow.handed && narrow.rounds == 1, "the seed round handed back: {narrow:?}");
        let wide = closure(&[("RERAIL_DEVICE_NARROW", "30")]);
        assert!(!wide.handed && wide.rounds == whole.rounds, "every round past 30 rows of work: {wide:?}");
    }

    /// Decision 0657: a relation a component handed back to the CPU is read by a later stratum on the device as the
    /// CPU reads it. The closure's seed round hands it back (the CPU's waves add its rounds' rows to the rows the device
    /// placed), and a later stratum looks it up by its first column on the device: the CPU's rows.
    #[test]
    fn a_handed_back_relation_is_read_on_the_device_as_on_the_cpu() {
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        // Many seed rows and few rounds' rows (`unparen`'s shape: 18,214 seeds, 18 more): pairs (2i, 2i + 1), and a
        // few chains of them, so the CPU's waves add their rows to the device's part where it lies.
        db.execute_batch("CREATE TEMP TABLE e (c0, c1);").unwrap();
        // Node ids' size (a document's key in their high bits).
        let n = |v: i64| (1i64 << 60) + v;
        for v in 0..3000i64 {
            db.execute("INSERT INTO e VALUES (?1, ?2)", [n(2 * v), n(2 * v + 1)]).unwrap();
        }
        for v in 0..6i64 {
            db.execute("INSERT INTO e VALUES (?1, ?2)", [n(2 * v + 1), n(2 * v + 2)]).unwrap();
        }
        let e = format!("t:x:{}:{}:ii", hex("temp.e"), hex("c0, c1"));
        let seed = format!("pos {e} v0 v1\nhead v0 v1");
        let left = "pos d0 v0 v1\npos c0 v1 v2\nne v2 v0\nhead v0 v2".to_owned();
        let right = "pos c0 v0 v1\npos d0 v1 v2\nne v2 v0\nhead v0 v2".to_owned();
        let h0 = format!("r:{}", hex("h0"));
        // h1(x, z) :- e(x, y), h0(x, z): h0 looked up by its first column.
        let read = format!("pos {e} v0 v1\npos {h0} v0 v2\nhead v0 v2");
        // Its reach (e's rows squared) past `REACH_BYTES`: its head's room is what a round adds, so its seed round
        // stops at its gate and runs again (`RERAIL_ONE_LAUNCH_CHECK=log`: not this test's subject).
        let _narrow = crate::code_rule_dsl::logic::plan::corpus::switches::set(&[("RERAIL_DEVICE_NARROW", "4000000000"), ("RERAIL_ONE_LAUNCH_CHECK", "log")]);
        let mut got = Vec::new();
        for device in [false, true] {
            db.execute_batch("DROP TABLE IF EXISTS temp.h0; CREATE TEMP TABLE h0 (c0, c1); DROP TABLE IF EXISTS temp.h1; CREATE TEMP TABLE h1 (c0, c1);").unwrap();
            let mut spec = vec!["name dev_hand".to_owned()];
            if device {
                spec.push("device".into());
            }
            spec.extend(["rel h0 ii empty".to_owned(), format!("seed 0 {}", hex(&seed)), format!("join 0 0 {}", hex(&left)), format!("join 0 0 {}", hex(&right))]);
            super::super::open(&db, &spec.join("\n")).unwrap();
            super::super::run(&db, "dev_hand", 0).unwrap();
            if device {
                let r = super::take_report().expect("a device report");
                assert!(r.handed, "the closure handed back: {r:?}");
            }
            super::super::close(&db, "dev_hand").unwrap();
            let mut spec = vec!["name dev_read".to_owned()];
            if device {
                spec.push("device".into());
            }
            spec.extend(["rel h1 ii empty".to_owned(), format!("seed 0 {}", hex(&read))]);
            super::super::open(&db, &spec.join("\n")).unwrap();
            super::super::run(&db, "dev_read", 0).unwrap();
            if device {
                let r = super::take_report().expect("a device report");
                assert!(r.refused.is_none(), "the reader ran on the device: {r:?}");
            }
            super::super::close(&db, "dev_read").unwrap();
            let mut rows: Vec<(i64, i64)> = db.prepare("SELECT c0, c1 FROM temp.h1").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
            rows.sort_unstable();
            got.push(rows);
            // Then the CPU's reader, by the index the device's reader left on h0's first column.
            db.execute_batch("DROP TABLE IF EXISTS temp.h1; CREATE TEMP TABLE h1 (c0, c1);").unwrap();
            let spec = ["name dev_read_cpu".to_owned(), "rel h1 ii empty".to_owned(), format!("seed 0 {}", hex(&read))];
            super::super::open(&db, &spec.join("\n")).unwrap();
            super::super::run(&db, "dev_read_cpu", 0).unwrap();
            super::super::close(&db, "dev_read_cpu").unwrap();
            let mut rows: Vec<(i64, i64)> = db.prepare("SELECT c0, c1 FROM temp.h1").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
            rows.sort_unstable();
            got.push(rows);
        }
        assert!(got[0].len() > 2000, "{} rows", got[0].len());
        assert_eq!(got[0], got[1], "the CPU's reader after the CPU's closure");
        assert_eq!(got[0].len(), got[2].len(), "the device's reader finds the CPU's rows");
        assert_eq!(got[0], got[2], "the device's reader's rows are the CPU's");
        assert_eq!(got[0], got[3], "the CPU's reader after the device's, by the index it left");
    }

    /// Decision 0657: an index a stratum's delta rules probe an input by is built in its rounds' phases. Handed back
    /// to the CPU at its seed round's end, those phases never ran: the index is not built, and is not marked built in
    /// the input's block, where a later stratum's CPU reader by the same key found it and no rows (the django run's
    /// `unparen`, read by `exc_arg` and `call_kw`).
    #[test]
    fn an_index_behind_a_round_end_not_reached_is_not_marked_built() {
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        db.execute_batch("CREATE TEMP TABLE e (c0, c1); CREATE TEMP TABLE s (c0, c1);").unwrap();
        let n = |v: i64| (1i64 << 60) + v;
        for v in 0..3000i64 {
            db.execute("INSERT INTO e VALUES (?1, ?2)", [n(2 * v), n(2 * v + 1)]).unwrap();
        }
        for v in 0..6i64 {
            db.execute("INSERT INTO e VALUES (?1, ?2)", [n(2 * v + 1), n(2 * v + 2)]).unwrap();
            db.execute("INSERT INTO s VALUES (?1, ?2)", [n(2 * v + 1), n(2 * v + 2)]).unwrap();
        }
        let e = format!("t:x:{}:{}:ii", hex("temp.e"), hex("c0, c1"));
        let few = format!("t:x:{}:{}:ii", hex("temp.s"), hex("c0, c1"));
        let h0 = format!("r:{}", hex("h0"));
        // h0(x, y) :- e(x, y), on the device where the closure is: a derived relation in its block.
        let base = format!("pos {e} v0 v1\nhead v0 v1");
        // h2(x, y) :- e(x, y). h2(x, z) :- h2(x, y), h0(y, z): h0 probed by its first column in the rounds alone.
        let seed = format!("pos {e} v0 v1\nhead v0 v1");
        let delta = format!("pos d0 v0 v1\npos {h0} v1 v2\nne v2 v0\nhead v0 v2");
        // h1(x, z) :- s(x, y), h0(y, z), on the CPU, s's 6 rows: h0 probed by its first column again.
        let read = format!("pos {few} v0 v1\npos {h0} v1 v2\nhead v0 v2");
        let _narrow = crate::code_rule_dsl::logic::plan::corpus::switches::set(&[("RERAIL_DEVICE_NARROW", "4000000000"), ("RERAIL_ONE_LAUNCH_CHECK", "log")]);
        let mut got = Vec::new();
        for device in [false, true] {
            // Each run's strata named apart: none is the other run's, held with its probes' tables.
            let name = |n: &str| format!("{n}_{}", if device { "dev" } else { "cpu" });
            db.execute_batch("DROP TABLE IF EXISTS temp.h0; CREATE TEMP TABLE h0 (c0, c1); DROP TABLE IF EXISTS temp.h1; CREATE TEMP TABLE h1 (c0, c1); DROP TABLE IF EXISTS temp.h2; CREATE TEMP TABLE h2 (c0, c1);").unwrap();
            let mut spec = vec![format!("name {}", name("ix_base"))];
            if device {
                spec.push("device".into());
            }
            spec.extend(["rel h0 ii empty".to_owned(), format!("seed 0 {}", hex(&base))]);
            super::super::open(&db, &spec.join("\n")).unwrap();
            super::super::run(&db, &name("ix_base"), 0).unwrap();
            super::super::close(&db, &name("ix_base")).unwrap();
            let mut spec = vec![format!("name {}", name("ix_hand"))];
            if device {
                spec.push("device".into());
            }
            spec.extend(["rel h2 ii empty".to_owned(), format!("seed 0 {}", hex(&seed)), format!("join 0 0 {}", hex(&delta))]);
            super::super::open(&db, &spec.join("\n")).unwrap();
            super::super::run(&db, &name("ix_hand"), 0).unwrap();
            if device {
                let r = super::take_report().expect("a device report");
                assert!(r.handed, "the closure handed back: {r:?}");
            }
            super::super::close(&db, &name("ix_hand")).unwrap();
            let spec = [format!("name {}", name("ix_read")), "rel h1 ii empty".to_owned(), format!("seed 0 {}", hex(&read))];
            super::super::open(&db, &spec.join("\n")).unwrap();
            super::super::run(&db, &name("ix_read"), 0).unwrap();
            super::super::close(&db, &name("ix_read")).unwrap();
            let mut rows = Vec::new();
            for t in ["h1", "h2"] {
                let mut r: Vec<(i64, i64)> = db.prepare(&format!("SELECT c0, c1 FROM temp.{t}")).unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
                r.sort_unstable();
                rows.push(r);
            }
            got.push(rows);
        }
        // Each of s's y found in h0: (2i + 2, 2i + 3), and (2i + 2, 2i + 3) for i below 5 as well.
        assert!(!got[0][0].is_empty(), "the CPU's reader's rows");
        assert_eq!(got[0][1], got[1][1], "the closure's rows, handed back, are the CPU's");
        assert_eq!(got[0][0], got[1][0], "the CPU's reader after the handed-back closure finds h0's rows by its first column");
    }

    /// Decision 0661's test: a recursive set head whose rules make texts runs on the device, its texts in one arena,
    /// each one value a content. A tree's dotted names climbed down from its root (a name copied in, then a made text
    /// cat a name a round), and copied along alias edges that reach a node in two rounds: the same text made twice is
    /// one row, as on the CPU. Past half its canonical table's first places, the table grows and its texts are placed
    /// again. A constant into the column is a text of the arena as well.
    #[test]
    fn a_recursive_set_heads_made_texts_are_one_value_a_text() {
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        db.execute_batch("CREATE TEMP TABLE n (c0, c1); CREATE TEMP TABLE e (c0, c1); CREATE TEMP TABLE r (c0); CREATE TEMP TABLE a (c0, c1);").unwrap();
        let nodes = 6000i64;
        let parts = ["ab", "c", "def", "g", "hi"];
        for v in 0..nodes {
            db.execute("INSERT INTO n VALUES (?1, ?2)", rusqlite::params![v, format!("{}{}", parts[(v % 5) as usize], v % 7)]).unwrap();
            if v > 0 {
                db.execute("INSERT INTO e VALUES (?1, ?2)", [(v - 1) / 3, v]).unwrap();
            }
        }
        db.execute("INSERT INTO r VALUES (0)", []).unwrap();
        // x -> y -> z and x -> z: z reached with x's text in two rounds.
        for x in (1..nodes - 2).step_by(97) {
            for (p, q) in [(x, x + 1), (x + 1, x + 2), (x, x + 2)] {
                db.execute("INSERT INTO a VALUES (?1, ?2)", [p, q]).unwrap();
            }
        }
        let n = format!("t:x:{}:{}:is", hex("temp.n"), hex("c0, c1"));
        let e = format!("t:x:{}:{}:ii", hex("temp.e"), hex("c0, c1"));
        let root = format!("t:x:{}:{}:i", hex("temp.r"), hex("c0"));
        let a = format!("t:x:{}:{}:ii", hex("temp.a"), hex("c0, c1"));
        // q(x, t) :- r(x), n(x, t).  q(x, "lone") :- r(x).
        let seed = format!("pos {root} v0\npos {n} v0 v1\nhead v0 v1");
        let lone = format!("pos {root} v0\nhead v0 x:{}", hex("lone"));
        // q(y, @dot(t, m)) :- q(x, t), e(x, y), n(y, m).  q(y, t) :- q(x, t), a(x, y).
        let down = format!("pos d0 v0 v1\npos {e} v0 v2\npos {n} v2 v3\nhead v2 cat:v1:v3");
        let alias = format!("pos d0 v0 v1\npos {a} v0 v2\nhead v2 v1");
        let mut got = Vec::new();
        for device in [false, true] {
            let name = format!("made_{}", if device { "dev" } else { "cpu" });
            db.execute_batch("DROP TABLE IF EXISTS temp.q; CREATE TEMP TABLE q (c0, c1);").unwrap();
            let mut spec = vec![format!("name {name}")];
            if device {
                spec.push("device".into());
            }
            spec.extend(["rel q is empty".to_owned(), format!("seed 0 {}", hex(&seed)), format!("seed 0 {}", hex(&lone)), format!("join 0 0 {}", hex(&down)), format!("join 0 0 {}", hex(&alias))]);
            super::super::open(&db, &spec.join("\n")).unwrap();
            super::super::run(&db, &name, 0).unwrap();
            if device {
                let r = super::take_report().expect("a device report");
                assert!(r.refused.is_none() && !r.handed, "the component on the device: {r:?}");
                assert!(r.rounds > 5, "its rounds on the device: {r:?}");
                assert!(r.remaps >= 1, "its canonical table grown: {r:?}");
            }
            super::super::close(&db, &name).unwrap();
            let rows: Vec<(i64, String)> = db.prepare("SELECT c0, sym_text(c1) FROM temp.q").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
            let mut sorted = rows.clone();
            sorted.sort_unstable();
            sorted.dedup();
            assert_eq!(sorted.len(), rows.len(), "device {device}: each row once");
            got.push(sorted);
        }
        assert!(got[0].len() > nodes as usize, "the CPU's rows: {}", got[0].len());
        assert!(got[0].contains(&(0, "lone".to_owned())), "the constant's row");
        assert_eq!(got[1], got[0], "the device's made texts are the CPU's rows");
    }

    /// A set head's map (`SetHead::map`, its keys too wide for a held bitmap) made for its program's rows, not its
    /// bound: a round whose rows pass half its places parks the program at its gate, its map grows and its rows are
    /// placed again in it (the program's tail), and the program goes on, none run again. Its rows are the CPU's, each
    /// once.
    #[test]
    fn a_set_heads_map_past_half_full_grows_at_a_park() {
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        db.execute_batch("CREATE TEMP TABLE e (c0, c1);").unwrap();
        // Two chains of 150 nodes, ids 2^33 apart, each node to the next and the one after: their closure is
        // 2 * 150 * 149 / 2 rows, past a first map's half, most of them reached in two rounds (a map that lost a row
        // would make it twice).
        let spread = 1i64 << 33;
        for c in 0..2i64 {
            let at = |v: i64| (c * 1000 + v) * spread + 7;
            for v in 0..149i64 {
                db.execute("INSERT INTO e VALUES (?1, ?2)", [at(v), at(v + 1)]).unwrap();
                if v + 2 < 150 {
                    db.execute("INSERT INTO e VALUES (?1, ?2)", [at(v), at(v + 2)]).unwrap();
                }
            }
        }
        let e = format!("t:x:{}:{}:ii", hex("temp.e"), hex("c0, c1"));
        // q(x, y) :- e(x, y).  q(x, z) :- q(x, y), e(y, z).
        let seed = format!("pos {e} v0 v1\nhead v0 v1");
        let step = format!("pos d0 v0 v1\npos {e} v1 v2\nhead v0 v2");
        let mut got = Vec::new();
        for device in [false, true] {
            let name = format!("map_half_{}", if device { "dev" } else { "cpu" });
            db.execute_batch("DROP TABLE IF EXISTS temp.q; CREATE TEMP TABLE q (c0, c1);").unwrap();
            let mut spec = vec![format!("name {name}")];
            if device {
                spec.push("device".into());
            }
            spec.extend(["rel q is empty".to_owned(), format!("seed 0 {}", hex(&seed)), format!("join 0 0 {}", hex(&step))]);
            super::super::open(&db, &spec.join("\n")).unwrap();
            super::super::run(&db, &name, 0).unwrap();
            if device {
                let r = super::take_report().expect("a device report");
                assert!(r.refused.is_none() && !r.handed, "the component on the device: {r:?}");
                assert!(r.maps_grown >= 1 && r.reruns == 0, "its map grown at a park, no rerun: {r:?}");
            }
            super::super::close(&db, &name).unwrap();
            let rows: Vec<(i64, i64)> = db.prepare("SELECT c0, c1 FROM temp.q").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
            let mut sorted = rows.clone();
            sorted.sort_unstable();
            sorted.dedup();
            assert_eq!(sorted.len(), rows.len(), "device {device}: each row once");
            got.push(sorted);
        }
        assert_eq!(got[0].len(), 2 * 150 * 149 / 2, "the CPU's closure");
        assert_eq!(got[1], got[0], "the device's rows are the CPU's");
    }

    /// An own column of made texts (decision 0307) keyed by a constant and by a symbol, beside a node: probed by the
    /// node, the column compared with each as texts. Its rows are the CPU's.
    #[test]
    fn an_own_made_text_keyed_beside_a_node_is_compared_as_texts() {
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        db.execute_batch("CREATE TEMP TABLE n (c0, c1); CREATE TEMP TABLE e (c0, c1); CREATE TEMP TABLE r (c0); CREATE TEMP TABLE u (c0, c1);").unwrap();
        let parts = ["ab", "c", "def", "g", "hi"];
        let name = |v: i64| format!("{}{}", parts[(v % 5) as usize], v % 7);
        for v in 0..40i64 {
            db.execute("INSERT INTO n VALUES (?1, ?2)", rusqlite::params![v, name(v)]).unwrap();
            if v > 0 {
                db.execute("INSERT INTO e VALUES (?1, ?2)", [(v - 1) / 3, v]).unwrap();
            }
            // u(y, t): some of the texts a node's parent holds, as symbols.
            if v > 3 && v % 2 == 0 {
                db.execute("INSERT INTO u VALUES (?1, ?2)", rusqlite::params![v, format!("{}.s", name((v - 1) / 3))]).unwrap();
            }
        }
        db.execute("INSERT INTO r VALUES (0)", []).unwrap();
        let n = format!("t:x:{}:{}:is", hex("temp.n"), hex("c0, c1"));
        let e = format!("t:x:{}:{}:ii", hex("temp.e"), hex("c0, c1"));
        let root = format!("t:x:{}:{}:i", hex("temp.r"), hex("c0"));
        let u = format!("t:x:{}:{}:is", hex("temp.u"), hex("c0, c1"));
        // q(x, t) :- r(x), n(x, t).    q(y, t) :- e(_, y), n(y, t).
        // q(y, @dot(t, "s")) :- q(x, t), e(x, y).            (q's column 1: made texts)
        // h(y, t) :- q(x, t), e(x, y), q(x, "ab0.s").        (keyed by the node and a constant)
        // h(y, w) :- q(x, t), e(x, y), u(y, w), q(y, w).     (keyed by the node and a symbol)
        // h(y, w) :- q(x, t), e(x, y), q(y, w), w != "c1.s".  (a made text bound, then tested: a fused atom)
        // h(y, t) :- q(x, t), e(x, y), !u(y, t).             (a made text as a negated atom's key, beside a node;
        //                                                      most of q's texts are no atom)
        let seed = format!("pos {root} v0\npos {n} v0 v1\nhead v0 v1");
        let each = format!("pos {e} v0 v1\npos {n} v1 v2\nhead v1 v2");
        let down = format!("pos d0 v0 v1\npos {e} v0 v2\neq v3 x:{}\nhead v2 cat:v1:v3", hex("s"));
        let by_const = format!("pos d0 v0 v1\npos {e} v0 v2\npos c0 v0 x:{}\nhead v2 v1", hex("ab0.s"));
        let by_sym = format!("pos d0 v0 v1\npos {e} v0 v2\npos {u} v2 v3\npos c0 v2 v3\nhead v2 v3");
        let bound = format!("pos d0 v0 v1\npos {e} v0 v2\npos c0 v2 v3\nne v3 x:{}\nhead v2 v3", hex("c1.s"));
        let negated = format!("pos d0 v0 v1\npos {e} v0 v2\nneg {u} v2 v1\nhead v2 v1");
        let mut got = Vec::new();
        for device in [false, true] {
            let tag = format!("own_text_key_{}", if device { "dev" } else { "cpu" });
            db.execute_batch("DROP TABLE IF EXISTS temp.q; CREATE TEMP TABLE q (c0, c1); DROP TABLE IF EXISTS temp.h; CREATE TEMP TABLE h (c0, c1);").unwrap();
            let mut spec = vec![format!("name {tag}")];
            if device {
                spec.push("device".into());
            }
            spec.extend(["rel q is empty".to_owned(), "rel h is empty".to_owned(), format!("seed 0 {}", hex(&seed)), format!("seed 0 {}", hex(&each)), format!("join 0 0 {}", hex(&down)), format!("join 1 0 {}", hex(&by_const)), format!("join 1 0 {}", hex(&by_sym)), format!("join 1 0 {}", hex(&bound)), format!("join 1 0 {}", hex(&negated))]);
            super::super::open(&db, &spec.join("\n")).unwrap();
            super::super::run(&db, &tag, 0).unwrap();
            if device {
                let r = super::take_report().expect("a device report");
                assert!(r.refused.is_none() && !r.handed && r.reruns == 0, "the component on the device: {r:?}");
            }
            super::super::close(&db, &tag).unwrap();
            let mut rows: Vec<(i64, String)> = db.prepare("SELECT c0, sym_text(c1) FROM temp.h").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
            rows.sort_unstable();
            got.push(rows);
        }
        assert!(got[0].len() > 20, "the CPU's rows of h: {:?}", got[0]);
        assert_eq!(got[1], got[0], "the device's rows are the CPU's");
    }

    /// An atom over the component's own relation by two keys (`Src::FullMulti`), beside one over it by one key: two
    /// live indexes of one recursive relation in a round. Its rows are the CPU's.
    #[test]
    fn an_own_relation_probed_by_two_keys_and_by_one_is_the_cpus() {
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        db.execute_batch("CREATE TEMP TABLE e (c0, c1, c2);").unwrap();
        // Labeled edges of a graph of 60 nodes, 3 labels: e(x, y, l). Its closure (10,800 rows) is past the head's
        // first rows and twice a round's: its program's bound is `REACH_BYTES` of rows at least, so it is one program.
        for x in 0..60i64 {
            for (d, l) in [(1, 0), (7, 1), (13, 2)] {
                db.execute("INSERT INTO e VALUES (?1, ?2, ?3)", [x, (x + d) % 60, l]).unwrap();
            }
        }
        let e = format!("t:x:{}:{}:iii", hex("temp.e"), hex("c0, c1, c2"));
        // p(x, y, l) :- e(x, y, l).
        // p(x, z, l) :- p(x, y, l), e(y, z, l), p(y, z, l).   (probed by two keys: y, z bound; l tested)
        // p(x, z, l) :- e(x, y, 0), p(y, z, l), l > 0.        (an own atom by one key)
        let seed = format!("pos {e} v0 v1 v2\nhead v0 v1 v2");
        let two = format!("pos d0 v0 v1 v2\npos {e} v1 v3 v2\npos c0 v1 v3 v2\nhead v0 v3 v2");
        let one = format!("pos {e} v0 v1 i:0\npos d0 v1 v2 v3\nhead v0 v2 v3");
        let mut got = Vec::new();
        for device in [false, true] {
            let name = format!("multi_{}", if device { "dev" } else { "cpu" });
            db.execute_batch("DROP TABLE IF EXISTS temp.p; CREATE TEMP TABLE p (c0, c1, c2);").unwrap();
            let mut spec = vec![format!("name {name}")];
            if device {
                spec.push("device".into());
            }
            spec.extend(["rel p iii empty".to_owned(), format!("seed 0 {}", hex(&seed)), format!("join 0 0 {}", hex(&two)), format!("join 0 0 {}", hex(&one))]);
            super::super::open(&db, &spec.join("\n")).unwrap();
            super::super::run(&db, &name, 0).unwrap();
            if device {
                let r = super::take_report().expect("a device report");
                assert!(r.refused.is_none() && !r.handed && r.reruns == 0 && r.programs == 1, "the component on the device, one program: {r:?}");
            }
            super::super::close(&db, &name).unwrap();
            let mut rows: Vec<(i64, i64, i64)> = db.prepare("SELECT c0, c1, c2 FROM temp.p").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap().map(Result::unwrap).collect();
            rows.sort_unstable();
            got.push(rows);
        }
        assert!(got[0].len() > 10000, "the CPU's rows: {}", got[0].len());
        assert_eq!(got[1], got[0], "the device's rows are the CPU's");
    }

    /// A recursive component's own column of symbols read as a text (`OWN_SYMS`): a cat of it with a constant is the
    /// only key of an input atom, its atom found in the atoms directory (`find_stage`) and probed by value, no row
    /// where the text is no atom. On the device, the CPU's rows.
    #[test]
    fn an_own_symbol_in_a_cat_keys_an_atom_as_the_cpu_does() {
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        db.execute_batch("CREATE TEMP TABLE n (c0, c1); CREATE TEMP TABLE e (c0, c1); CREATE TEMP TABLE r (c0); CREATE TEMP TABLE k (c0, c1);").unwrap();
        let nodes = 2000i64;
        let parts = ["ab", "c", "def", "g", "hi"];
        let name = |v: i64| format!("{}{}", parts[(v % 5) as usize], v % 7);
        for v in 0..nodes {
            db.execute("INSERT INTO n VALUES (?1, ?2)", rusqlite::params![v, name(v)]).unwrap();
            if v > 0 {
                db.execute("INSERT INTO e VALUES (?1, ?2)", [(v - 1) / 3, v]).unwrap();
            }
        }
        for v in [0i64, 1, 3, 4, 6, 7, 12] {
            db.execute("INSERT INTO r VALUES (?1)", [v]).unwrap();
        }
        // Some names' "<name>.s" map to another name; the others are no atom of k's (nor of any relation).
        for v in 0..35i64 {
            if v % 3 != 0 {
                db.execute("INSERT INTO k VALUES (?1, ?2)", rusqlite::params![format!("{}.s", name(v)), name(v + 11)]).unwrap();
            }
        }
        let n = format!("t:x:{}:{}:is", hex("temp.n"), hex("c0, c1"));
        let e = format!("t:x:{}:{}:ii", hex("temp.e"), hex("c0, c1"));
        let root = format!("t:x:{}:{}:i", hex("temp.r"), hex("c0"));
        let k = format!("t:x:{}:{}:ss", hex("temp.k"), hex("c0, c1"));
        // q(x, t) :- r(x), n(x, t).  q(y, t) :- q(x, t), e(x, y).  q(y, u) :- q(x, t), e(x, y), k(@dot(t, "s"), u).
        let seed = format!("pos {root} v0\npos {n} v0 v1\nhead v0 v1");
        let down = format!("pos d0 v0 v1\npos {e} v0 v2\nhead v2 v1");
        let mapped = format!("pos d0 v0 v1\npos {e} v0 v2\ncat v3 v1 x:{}\npos {k} v3 v4\nhead v2 v4", hex("s"));
        // w(y, @dot(t, "w")) :- q(x, t), e(x, y): a head's cat of the own symbol, into another relation's column of
        // made texts (as points-to's pt_tqv(m, @dot(q, x), ..) :- pt_tbv(m, x, ..)).
        let into = format!("pos d0 v0 v1\npos {e} v0 v2\neq v3 x:{}\nhead v2 cat:v1:v3", hex("w"));
        let mut got = Vec::new();
        for device in [false, true] {
            let name = format!("own_sym_{}", if device { "dev" } else { "cpu" });
            db.execute_batch("DROP TABLE IF EXISTS temp.q; CREATE TEMP TABLE q (c0, c1); DROP TABLE IF EXISTS temp.w; CREATE TEMP TABLE w (c0, c1);").unwrap();
            let mut spec = vec![format!("name {name}")];
            if device {
                spec.push("device".into());
            }
            spec.extend(["rel q is empty".to_owned(), "rel w is empty".to_owned(), format!("seed 0 {}", hex(&seed)), format!("join 0 0 {}", hex(&down)), format!("join 0 0 {}", hex(&mapped)), format!("join 1 0 {}", hex(&into))]);
            super::super::open(&db, &spec.join("\n")).unwrap();
            super::super::run(&db, &name, 0).unwrap();
            if device {
                let r = super::take_report().expect("a device report");
                assert!(r.refused.is_none() && !r.handed, "the component on the device: {r:?}");
            }
            super::super::close(&db, &name).unwrap();
            let mut rows: Vec<(i64, String)> = db.prepare("SELECT c0, sym_text(c1) FROM temp.q").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
            rows.sort_unstable();
            let mut ws: Vec<(i64, String)> = db.prepare("SELECT c0, sym_text(c1) FROM temp.w").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
            ws.sort_unstable();
            assert!(ws.len() > 100 && ws.iter().all(|(_, t)| t.ends_with(".w")), "device {device}: w's made texts: {}", ws.len());
            rows.extend(ws.into_iter().map(|(x, t)| (-1 - x, t)));
            rows.sort_unstable();
            got.push(rows);
        }
        let mapped_rows = got[0].iter().filter(|(x, t)| *x >= 0 && *t != name(*x) && !got[0].iter().any(|(y, u)| u == t && *y < *x && (*x - 1) / 3 == *y)).count();
        assert!(got[0].len() > nodes as usize && mapped_rows > 0, "the CPU's rows: {} ({mapped_rows} mapped)", got[0].len());
        assert_eq!(got[1], got[0], "the device's rows are the CPU's");
    }

    /// Decision 0661: a string join on the device. Each group's parts are joined in their order by a number, with a
    /// separator, into the canonical arena; a group of no parts has "". The joins are copied along alias edges, a
    /// recursive set head's text column. Clean, the component runs on the device; with a group of more parts than a
    /// SIMD group's lanes, those are the host's; two names at one place are ordered by their bytes, a part twice kept
    /// once. Ordered by one number, by none (the names alone), by a symbol, and by a number then a symbol (each a
    /// number by value, a symbol by its name's bytes). Either way its rows are the CPU's, each once.
    #[test]
    fn a_string_join_on_the_device_is_the_cpus() {
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        let parts = ["ab", "c", "déf", "g", "hi", "j_k", ""];
        let groups = 600i64;
        for dirty in [false, true] {
            db.execute_batch("DROP TABLE IF EXISTS temp.g; DROP TABLE IF EXISTS temp.p; DROP TABLE IF EXISTS temp.a; CREATE TEMP TABLE g (c0); CREATE TEMP TABLE p (c0, c1, c2); CREATE TEMP TABLE a (c0, c1);").unwrap();
            for e in 0..groups {
                db.execute("INSERT INTO g VALUES (?1)", [e]).unwrap();
                // 0 to 6 parts, at places out of order.
                for i in 0..e % 7 {
                    db.execute("INSERT INTO p VALUES (?1, ?2, ?3)", rusqlite::params![e, (i * 5 + e) % 11 + 11 * i, parts[((e + i) % 7) as usize]]).unwrap();
                }
                // Each join copied to a node of its own, and on again: a node reached in two rounds.
                db.execute("INSERT INTO a VALUES (?1, ?2)", [e, groups + e]).unwrap();
                if e % 3 == 0 {
                    db.execute("INSERT INTO a VALUES (?1, ?2)", [groups + e, 2 * groups + e]).unwrap();
                }
            }
            if dirty {
                let e = groups;
                db.execute("INSERT INTO g VALUES (?1), (?2), (?3)", [e, e + 1, e + 2]).unwrap();
                for i in 0..40 {
                    db.execute("INSERT INTO p VALUES (?1, ?2, ?3)", rusqlite::params![e, 40 - i, parts[(i % 6) as usize]]).unwrap();
                }
                db.execute("INSERT INTO p VALUES (?1, 1, 'zz'), (?1, 1, 'aa'), (?2, 2, 'q'), (?2, 2, 'q'), (?2, 0, 'r')", [e + 1, e + 2]).unwrap();
            }
            let g = format!("t:x:{}:{}:i", hex("temp.g"), hex("c0"));
            let pv = format!("t:x:{}:{}:iis", hex("temp.p"), hex("c0, c1, c2"));
            let a = format!("t:x:{}:{}:ii", hex("temp.a"), hex("c0, c1"));
            for by in ["1:0", "-", "2:1", "1:0,2:1"] {
            // q(e, v) :- g(e), v = join s by i sep ", " : { p(e, i, s) }.  q(y, v) :- q(x, v), a(x, y).
            let join = format!("pos {g} v0\nstrjoin {pv} v0 _ _ 2:1 {by} x:{} v1\nhead v0 v1", hex(", "));
            let alias = format!("pos d0 v0 v1\npos {a} v0 v2\nhead v2 v1");
            let mut got = Vec::new();
            for device in [false, true] {
                let name = format!("strjoin_{}", if device { "dev" } else { "cpu" });
                db.execute_batch("DROP TABLE IF EXISTS temp.q; CREATE TEMP TABLE q (c0, c1);").unwrap();
                let mut spec = vec![format!("name {name}")];
                if device {
                    spec.push("device".into());
                }
                spec.extend(["rel q is empty".to_owned(), format!("seed 0 {}", hex(&join)), format!("join 0 0 {}", hex(&alias))]);
                super::super::open(&db, &spec.join("\n")).unwrap();
                super::super::run(&db, &name, 0).unwrap();
                if device {
                    let r = super::take_report().expect("a device report");
                    assert!(r.refused.is_none(), "dirty {dirty}, by {by}: a string join has a device form: {r:?}");
                    if !dirty {
                        assert!(!r.handed && r.rounds >= 2, "the component on the device: {r:?}");
                    }
                }
                super::super::close(&db, &name).unwrap();
                let rows: Vec<(i64, String)> = db.prepare("SELECT c0, sym_text(c1) FROM temp.q").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
                let mut sorted = rows.clone();
                sorted.sort_unstable();
                sorted.dedup();
                assert_eq!(sorted.len(), rows.len(), "dirty {dirty}, device {device}: each row once");
                got.push(sorted);
            }
            assert!(got[0].len() > 2 * groups as usize, "the CPU's rows: {}", got[0].len());
            assert!(got[0].contains(&(0, String::new())), "a group of no parts has \"\"");
            assert_eq!(got[1], got[0], "dirty {dirty}, by {by}: the device's joins are the CPU's");
            }
        }
    }

    /// One capturing test at a time: the machine has one place its captures go (`join_capture::capture_to`).
    static CAPTURING: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn capturing() -> std::sync::MutexGuard<'static, ()> {
        CAPTURING.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The join lab's captures (`join_capture`): a stratum's launch on the device written as what it reads, each
    /// block it reaches once, its own buffers before and after it, its labels the shapes it runs and their stratum;
    /// finished ("done"). The run is recorded (`run.txt`), and what the stratum made (`strata.txt`, `setfix::replay`):
    /// its relation's rows, by the identity its labels name.
    #[test]
    fn a_launch_captured_names_its_shapes_and_regions() {
        let _one = capturing();
        // A machine of its own: its captures hold its launches alone, none of another test's on the tests' machine.
        let _run = crate::code_rule_dsl::logic::profile::within(crate::code_rule_dsl::logic::profile::Shared::on(&crate::code_rule_dsl::logic::profile::Machine::new()));
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        db.execute_batch("CREATE TEMP TABLE g (c0); CREATE TEMP TABLE a (c0, c1); CREATE TEMP TABLE q (c0, c1);").unwrap();
        for e in 0..300i64 {
            db.execute("INSERT INTO g VALUES (?1)", [e]).unwrap();
            db.execute("INSERT INTO a VALUES (?1, ?2)", [e, 300 + e]).unwrap();
        }
        let dir = std::env::temp_dir().join(format!("rerail-join-capture-{}", std::process::id()));
        let capture = crate::code_rule_dsl::transducer::packed::join_capture::capture_to(dir.clone());
        let g = format!("t:x:{}:{}:i", hex("temp.g"), hex("c0"));
        let a = format!("t:x:{}:{}:ii", hex("temp.a"), hex("c0, c1"));
        // q(x, y) :- g(x), a(x, y).  q(y, z) :- q(x, z), a(x, y).
        let seed = format!("pos {g} v0\npos {a} v0 v1\nhead v0 v1");
        let step = format!("pos d0 v0 v1\npos {a} v0 v2\nhead v2 v1");
        let spec = ["name captured".to_owned(), "device".into(), "rel q is empty".into(), format!("seed 0 {}", hex(&seed)), format!("join 0 0 {}", hex(&step))].join("\n");
        super::super::open(&db, &spec).unwrap();
        super::super::run(&db, "captured", 0).unwrap();
        let r = super::take_report().expect("a device report");
        assert!(r.refused.is_none(), "on the device: {r:?}");
        super::super::close(&db, "captured").unwrap();
        // The capture ends with its run: no launch after it is taken.
        drop(capture);
        let waves: Vec<_> = std::fs::read_dir(dir.join("w")).expect("a capture's launches").map(|e| e.unwrap().path()).collect();
        assert!(!waves.is_empty(), "a launch captured");
        for w in &waves {
            let wave = std::fs::read_to_string(w.join("wave.txt")).unwrap();
            assert!(wave.lines().any(|l| l.starts_with("label ")), "its shapes named: {wave}");
            assert!(wave.lines().last() == Some("done"), "its outputs written: {wave}");
            for role in ["descs", "items", "phases", "ctl", "counts"] {
                assert!(wave.lines().any(|l| l.starts_with(&format!("region {role} {role} "))), "its {role}: {wave}");
                assert!(w.join(format!("{role}.zst")).exists() && w.join(format!("{role}.after.zst")).exists(), "{role} before and after");
            }
            // Its blocks by slot (decision 0749), and no relocations: no word holds an address.
            assert!(wave.lines().any(|l| l.starts_with("block ")), "the blocks it binds: {wave}");
            assert!(wave.lines().any(|l| l.starts_with("region blkd blkd ")), "its blocks' row: {wave}");
            assert!(!w.join("relocs.zst").exists(), "nothing to bind again");
            for l in wave.lines().filter(|l| l.starts_with("region ")) {
                let source = l.rsplit(' ').next().unwrap();
                if let Some(b) = source.strip_prefix("blocks/") {
                    assert!(dir.join("blocks").join(b).exists(), "a block it reaches written: {l}");
                }
            }
        }
        // The join lab's replay of each: its chain run through the join program's Rust apart from the engine, what it
        // leaves what the engine's launch left.
        for w in rerail_join_lab::Wave::all(&dir).unwrap() {
            let wave = std::fs::read_to_string(w.dir.join("wave.txt")).unwrap_or_default();
            let regions: Vec<&str> = wave.lines().filter(|l| l.starts_with("unresolved_in ") || l.starts_with("region ")).collect();
            assert_eq!(w.unresolved, 0, "every block it binds is a region it names: {}\n{}", w.dir.display(), regions.join("\n"));
            let unbound_in: Vec<&str> = wave.lines().filter(|l| l.starts_with("unbound_in ") || l.starts_with("region ")).collect();
            assert_eq!(w.unbound, 0, "every address its encoding wrote is named: {}\n{}", w.dir.display(), unbound_in.join("\n"));
            let mut l = w.load().unwrap();
            assert!(!l.references().is_empty(), "its records' references, to the blocks it binds");
            let ran = l.run();
            assert!(ran.dispatches > 0 && ran.groups > 0, "it ran: {ran:?}");
            // Each region it may write, as the launch left it; one it never touched (a lease no row reached: no page
            // of it written) has nothing to compare, but the wave's outputs do.
            let diffs = l.compare(!w.exact_on(rerail_join_lab::Engine::Program)).unwrap();
            for d in &diffs {
                assert!(d.differ == 0, "{}: the replay leaves what the launch left: {d:?}", w.dir.display());
            }
            assert!(diffs.iter().any(|d| d.compared > 0), "{}: its outputs compared: {diffs:?}", w.dir.display());
            // Its runs' stratum, and what that stratum made: q's 300 seed rows and the 300 its step adds.
            let strata = crate::code_rule_dsl::logic::native::setfix::replay::records(&std::fs::read_to_string(dir.join("strata.txt")).expect("the strata's records"));
            for label in &w.labels {
                assert_ne!(label.stratum, 0, "a run's stratum named: {label:?}");
                let r = strata.get(&label.stratum).unwrap_or_else(|| panic!("a record of the stratum {label:?} names: {strata:?}"));
                assert_eq!(r.name, "captured");
                assert!(r.rels.iter().any(|(t, n, _)| t == "q" && *n == 600), "q's rows: {r:?}");
            }
        }
        let run = std::fs::read_to_string(dir.join("run.txt")).expect("the run recorded");
        assert!(run.lines().next().is_some_and(|l| l.starts_with("cwd ")) && run.lines().any(|l| l.starts_with("arg ")), "its directory and arguments: {run}");
        // The join lab's scalar engine (`join_lab::scalar`): the stratum run again on the scalar joins under a replay
        // of the capture is known there by the same identity, and makes the same rows: its record is the capture's.
        use crate::code_rule_dsl::logic::native::setfix::replay;
        let captured = replay::records(&std::fs::read_to_string(dir.join("strata.txt")).unwrap());
        let want = captured.values().find(|r| r.name == "captured").expect("the stratum recorded").clone();
        replay::replay_to(&dir, dir.join("replay.txt"));
        let scalar = spec.lines().filter(|l| *l != "device").collect::<Vec<_>>().join("\n");
        super::super::open(&db, &scalar).unwrap();
        super::super::run(&db, "captured", 0).unwrap();
        super::super::close(&db, "captured").unwrap();
        let got = replay::records(&std::fs::read_to_string(dir.join("replay.txt")).expect("the replay's records"));
        let got = got.get(&want.stratum).unwrap_or_else(|| panic!("the stratum known again by its identity {:016x}: {got:?}", want.stratum));
        assert_eq!(want.differs(got), None, "the scalar joins make the program's rows");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The parts' stratum (the join lab's design, step 6): rules whose stages are a scan, keyed joins, a semi-join, an
    /// anti-join, filters, arithmetic, aggregates (by keys, by none, a value tested), run on the device with its
    /// launches captured, each launch run again by the program and held to what it left.
    #[test]
    fn the_parts_stratum_replays_on_the_program_as_it_ran() {
        let _one = capturing();
        // A machine of its own: its captures hold its launches alone, none of another test's on the tests' machine.
        let _run = crate::code_rule_dsl::logic::profile::within(crate::code_rule_dsl::logic::profile::Shared::on(&crate::code_rule_dsl::logic::profile::Machine::new()));
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        let mut x = 11u64;
        let mut next = |m: i64| {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((x >> 33) as i64).rem_euclid(m)
        };
        db.execute_batch("CREATE TEMP TABLE a (c0, c1); CREATE TEMP TABLE b (c0, c1); CREATE TEMP TABLE c (c0); CREATE TEMP TABLE h0 (c0, c1);").unwrap();
        for _ in 0..1500 {
            db.execute("INSERT INTO a VALUES (?1, ?2)", [((next(4) << 32) | next(500)), next(200)]).unwrap();
        }
        for _ in 0..2000 {
            db.execute("INSERT INTO b VALUES (?1, ?2)", [next(200), ((next(4) << 32) | next(500))]).unwrap();
        }
        for _ in 0..300 {
            db.execute("INSERT INTO c VALUES (?1)", [((next(4) << 32) | next(500))]).unwrap();
        }
        let src = |t: &str, cols: &str, types: &str| format!("t:x:{}:{}:{types}", hex(&format!("temp.{t}")), hex(cols));
        let (a, b, c) = (src("a", "c0, c1", "ii"), src("b", "c0, c1", "ii"), src("c", "c0", "i"));
        let rules = [
            format!("pos {a} v0 v1\npos {b} v1 v2\nlt v2 v0\ndeq v2 v0\nneg {c} v2\nhead v0 v2"),
            format!("pos {a} v0 i:3\npos {c} v0\nhead v0 i:7"),
            format!("pos {a} v0 v1\npos {c} v0\nne v1 i:5\neq v2 v1\ndocof v3 v0\nhead v1 v2"),
            format!("pos {a} v0 v1\npos {b} v1 v2\nhead v0 v2"),
            format!("pos {a} v0 v1\nfunc rr_add v2 v0 v1\nfunc rr_sub v3 v1 i:3\nfunc rr_div v4 v2 v3\nlt v4 v0\nhead v0 v4"),
            format!("pos {c} v0\ncount {a} v0 _ v1\nhead v0 v1"),
            format!("pos {c} v0\nsum {a} v0 _ 1 v1\nhead v0 v1"),
            format!("pos {b} v0 v1\nmin {a} _ v0 0 v2\nhead v1 v2"),
            format!("pos {a} v0 v1\nmax {a} v0 _ 1 v1\nhead v0 v1"),
            format!("pos {c} v0\ncount {b} _ _ v1\nhead v0 v1"),
            format!("pos {c} v0\nneg {a} v0 _\nhead v0 v0"),
        ];
        let dir = std::env::temp_dir().join(format!("rerail-join-parts-{}", std::process::id()));
        let capture = crate::code_rule_dsl::transducer::packed::join_capture::capture_to(dir.clone());
        let mut spec = vec!["name parts".to_owned(), "device".into(), "rel h0 ii empty".into()];
        spec.extend(rules.iter().map(|r| format!("seed 0 {}", hex(r))));
        super::super::open(&db, &spec.join("\n")).unwrap();
        super::super::run(&db, "parts", 0).unwrap();
        let r = super::take_report().expect("a device report");
        assert!(r.refused.is_none(), "on the device: {r:?}");
        super::super::close(&db, "parts").unwrap();
        drop(capture);
        let waves = rerail_join_lab::Wave::all(&dir).unwrap();
        assert!(!waves.is_empty(), "a launch captured");
        for w in &waves {
            let mut l = w.load().unwrap();
            l.run();
            for d in l.compare(true).unwrap() {
                assert!(d.differ == 0, "{}: the program leaves what the launch left: {d:?}", w.dir.display());
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Decision 0603's test: a stratum is one launch and its budget's relaunches, whatever its rules and rounds. The
    /// closure's seed round and its rounds are one program, a chain of dispatches (decision 0674); with a chain of 8
    /// dispatches and a first arena of 16 bytes, its launches go again (each where its chain's dispatches ended with
    /// phases left, or where a size script parked past the arena's pages, mapped then), and nothing else launches; its
    /// rows are the CPU's. On every backend alike.
    #[test]
    fn a_stratum_is_one_launch_and_its_budgets_relaunches() {
        use crate::code_rule_dsl::transducer::packed::metal_join::PROGRAM_BUDGET;
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        for (budget, arena) in [(None, None), (Some(8), Some(16))] {
            let (bs, as_) = (budget.map(|b: u32| b.to_string()), arena.map(|a: usize| a.to_string()));
            let mut sizes = Vec::new();
            sizes.extend(bs.as_deref().map(|b| ("RERAIL_PROGRAM_BUDGET", b)));
            sizes.extend(as_.as_deref().map(|a| ("RERAIL_PROGRAM_ARENA", a)));
            let r = closure(&sizes);
            let b = u64::from(budget.unwrap_or(PROGRAM_BUDGET));
            assert_eq!(r.dispatches, 1 + r.relaunches + r.remaps, "budget {b}: one launch, and its relaunches: {r:?}");
            assert_eq!(r.reruns, 0, "budget {b}: no round runs again: {r:?}");
            assert!(r.rounds > 4, "the closure takes rounds: {r:?}");
            // A launch that leaves phases ran its chain's dispatches, so its relaunches are its phases run over a chain's
            // dispatches: none of them a phase's or a round's.
            assert!(r.launch_items >= b, "budget {b}: a launch's budget is its chain's dispatches: {r:?}");
            assert!(u64::from(r.relaunches) <= r.taken / r.launch_items + 1, "budget {b}: its relaunches its budget's: {r:?}");
            if arena.is_none() {
                // Its first arena is what a round's tables can reach where mapping commits nothing (the CPU backend):
                // its claims map no more pages. On Metal a mapped page is real memory: its first arena is its claims'
                // guess, the rest mapped as they reach it, a remap each, a doubling each, none a rerun.
                let commits = crate::code_rule_dsl::transducer::packed::metal_join::map_commits();
                let arena = r.remaps - r.room_remaps;
                assert!(if commits { arena <= 8 } else { arena == 0 }, "the closure's first arena (mapping commits: {commits}): {r:?}");
            } else {
                assert!(r.remaps > 0, "a first arena of 16 bytes: its pages mapped as its claims reach them: {r:?}");
            }
        }
    }

    /// Decision 0603's fewer reruns where a mapped page is real memory: a recursive component's rooms (its heads' rows,
    /// their deltas' and their live indexes') mapped as its rounds reach them, not its reach. Each head's first room
    /// one row past its rows (`RERAIL_ROOMS_MAPPED=1`, on any device): its gate parks past it, the host maps the room
    /// further and re-points the program, and the program goes on from the gate, one launch and its remaps, none a
    /// rerun, its rows the CPU's.
    #[test]
    fn a_recursive_components_rooms_are_mapped_as_its_rounds_reach_them() {
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        let r = closure(&[("RERAIL_ROOMS_MAPPED", "1")]);
        assert_eq!(r.programs, 1, "one program: {r:?}");
        assert_eq!(r.reruns, 0, "no round runs again: {r:?}");
        assert!(r.room_remaps >= 2, "its rooms grown as its rounds reach them: {r:?}");
        assert_eq!(r.dispatches, 1 + r.relaunches + r.remaps, "one launch, its relaunches and its remaps: {r:?}");
    }

    /// A view's rows are its documents' as they are made (decision 0494), so the rows it holds when a stratum is placed
    /// bound nothing the stratum reaches through it: `reach` takes no bound from it, and a flat input's its rows. (The
    /// data layer's SBC beside cpl, 2026-11-28: a head bound at its view's 10,482 rows placed 10,485, two programs.)
    #[test]
    fn a_views_rows_bound_no_reach() {
        use super::super::InRel;
        let flat = InRel::from_flat(Vector::from(&[1i64, 2, 3, 4, 5, 6][..]), 3, vec![b'i'; 2]);
        assert_eq!(super::input_rows(&flat), Some(3), "a flat input's rows");
        let view = InRel::viewed(flat.source(vec!["a".into(), "b".into()]), Vector::from(&[0usize, 1][..]), vec![b'i'; 2]);
        assert_eq!(view.len(), 3, "the view holds its source's rows now");
        assert_eq!(super::input_rows(&view), None, "a view's rows now are no bound");
    }

    /// Decision 0603 where a stage's guess is far under its rows: `h(x, y) :- a(x), b(x, y)`, 101 rows of `a`, one of
    /// them the key of all 70,000 of `b`, no estimate and no growth filed (the device's run alone). Its reach (7 M
    /// rows) is past the head's most, and the stage guesses twice its input: the head's bound is its most, its first
    /// room the guess, and the room grows as its rows reach it, in the one program; the head is not placed again by a
    /// batch of its own (the data layer's `ast_walk(f, n) :- kind(f, ..), within(n, f)` of 2026-11-27: a bound of the
    /// guess stopped the program, 2 programs). Its rows every `b` row's.
    #[test]
    fn a_heads_rows_past_its_guessed_room_stay_one_program() {
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        const N: i64 = 70_000;
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        // A series of `n` values from 1 (this SQLite has no `generate_series`).
        let series = |n: i64| format!("WITH RECURSIVE s(v) AS (SELECT 1 UNION ALL SELECT v + 1 FROM s WHERE v < {n})");
        db.execute_batch(&format!(
            "CREATE TEMP TABLE a (c0); CREATE TEMP TABLE b (c0, c1); CREATE TEMP TABLE h0 (c0, c1);
             {} INSERT INTO a SELECT 1000 + v FROM s; INSERT INTO a VALUES (7);
             {} INSERT INTO b SELECT 7, v FROM s;",
            series(100),
            series(N)
        ))
        .unwrap();
        let a = format!("t:x:{}:{}:i", hex("temp.a"), hex("c0"));
        let b = format!("t:x:{}:{}:ii", hex("temp.b"), hex("c0, c1"));
        let rule = format!("pos {a} v0\npos {b} v0 v1\nhead v0 v1");
        let spec = ["name dev_room".to_owned(), "device".into(), "rel h0 ii empty".into(), format!("seed 0 {}", hex(&rule))];
        super::super::open(&db, &spec.join("\n")).unwrap();
        super::super::run(&db, "dev_room", 0).unwrap();
        let r = super::take_report().expect("a device report");
        super::super::close(&db, "dev_room").unwrap();
        let rows: i64 = db.query_row("SELECT count(DISTINCT c1) FROM temp.h0", [], |r| r.get(0)).unwrap();
        assert!(r.refused.is_none(), "{r:?}");
        assert_eq!(rows, N, "every b row's: {r:?}");
        assert_eq!(r.programs, 1, "one program, its head placed in it: {r:?}");
        assert_eq!(r.dispatches, 1 + r.relaunches + r.remaps, "one launch, its relaunches and its remaps: {r:?}");
    }

    /// Decision 0603 where a stratum's rules are priced past one submission's guessed space: three rules, each a stage
    /// the planner expects far more rows of than one table's share holds (`Plan::expected`, 100 M rows). Its tables
    /// lie in its program's arena, mapped as its claims reach them, so the guess splits nothing: the three rules are
    /// one program (the whole tree's run of `engine-device-addresses` on Metal, 2026-11-30: a guess past 64 MB sent a
    /// stratum's second rule to a second program). Each head's rows are its join's.
    #[test]
    fn a_stratums_rules_priced_past_a_submission_stay_one_program() {
        use super::super::spec::{ComponentSpec, Est, Line};
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        db.execute_batch(
            "CREATE TEMP TABLE a (c0); CREATE TEMP TABLE b (c0, c1);
             CREATE TEMP TABLE h0 (c0, c1); CREATE TEMP TABLE h1 (c0, c1); CREATE TEMP TABLE h2 (c0, c1);
             WITH RECURSIVE s(v) AS (SELECT 1 UNION ALL SELECT v + 1 FROM s WHERE v < 100) INSERT INTO a SELECT v FROM s;
             WITH RECURSIVE s(v) AS (SELECT 1 UNION ALL SELECT v + 1 FROM s WHERE v < 100) INSERT INTO b SELECT v, 2 * v FROM s;",
        )
        .unwrap();
        let a = format!("t:x:{}:{}:i", hex("temp.a"), hex("c0"));
        let b = format!("t:x:{}:{}:ii", hex("temp.b"), hex("c0, c1"));
        let rules = [format!("pos {a} v0\npos {b} v0 v1\nhead v0 v1"), format!("pos {b} v0 v1\npos {a} v0\nhead v1 v0"), format!("pos {b} v0 v1\npos {a} v1\nhead v0 v1")];
        let mut spec = vec!["name dev_priced".to_owned(), "device".into(), "rel h0 ii empty".into(), "rel h1 ii empty".into(), "rel h2 ii empty".into()];
        spec.extend(rules.iter().enumerate().map(|(h, r)| format!("seed {h} {}", hex(r))));
        let mut parsed = ComponentSpec::parse(&spec.join("\n")).unwrap();
        for line in &mut parsed.lines {
            if let Line::Seed { est, .. } = line {
                *est = Est(Vector::from(&[1e8; 8][..]));
            }
        }
        super::super::open_spec(&db, &parsed.encode()).unwrap();
        super::super::run(&db, "dev_priced", 0).unwrap();
        let r = super::take_report().expect("a device report");
        super::super::close(&db, "dev_priced").unwrap();
        let rows = |h: &str| -> i64 { db.query_row(&format!("SELECT count(*) FROM temp.{h}"), [], |r| r.get(0)).unwrap() };
        assert!(r.refused.is_none(), "{r:?}");
        assert_eq!(r.rules, 3, "the three rules in one stratum: {r:?}");
        assert_eq!((rows("h0"), rows("h1"), rows("h2")), (100, 100, 50), "each head's join's rows: {r:?}");
        assert_eq!(r.programs, 1, "one program, whatever its rules' guessed bytes: {r:?}");
        assert_eq!(r.dispatches, 1 + r.relaunches + r.remaps, "one launch, its relaunches and its remaps: {r:?}");
    }

    /// A recursive component that keeps levels (decision 0311): the device's rows and each row's level are the CPU's,
    /// for a set head (its rows appended a round at a time) and a `min` lattice head (its values improved in place,
    /// the level column `lat_merge` writes). Again with each head's room one row past its rows (decision 0603's fewer
    /// reruns, `RERAIL_ROOMS_MAPPED=1`): its rooms, and the lattice head's key map, grown as its rounds reach them in
    /// one program, none of its rounds run again.
    #[test]
    fn a_leveled_recursion_on_the_device_has_the_cpus_levels() {
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        let mut x = 5u64;
        let mut next = |m: i64| {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((x >> 33) as i64).rem_euclid(m)
        };
        db.execute_batch("CREATE TEMP TABLE e (c0, c1);").unwrap();
        // Chains with shortcuts: a node is reached first by a long route, then by a shorter one in a later round.
        for v in 0..80 {
            db.execute("INSERT INTO e VALUES (?1, ?2)", [v, v + 1]).unwrap();
            if next(4) == 0 {
                db.execute("INSERT INTO e VALUES (?1, ?2)", [v, v + 2 + next(6)]).unwrap();
            }
        }
        let e = format!("t:x:{}:{}:ii", hex("temp.e"), hex("c0, c1"));
        // reach(x, y) :- e(x, y).  reach(x, z) :- reach(x, y), e(y, z).
        let reach = (None, format!("pos {e} v0 v1\nhead v0 v1"), format!("pos d0 v0 v1\npos {e} v1 v2\nhead v0 v2"));
        // dist(y, 1) :- e(0, y).  dist(z, d + 1) :- dist(y, d), e(y, z).  (`min` by y)
        let dist = (Some(format!("lattice 0 1 {} -", hex("min"))), format!("pos {e} i:0 v0\nhead v0 i:1"), format!("pos d0 v0 v1\npos {e} v0 v2\nfunc rr_add v3 v1 i:1\nhead v2 v3"));
        for (rooms, (lattice, seed, join)) in [None, Some("1")].into_iter().flat_map(|r| [(r, reach.clone()), (r, dist.clone())]) {
            let mut got: Vec<Vec<(i64, i64, u32)>> = Vec::new();
            for device in [false, true] {
                let _rooms = rooms.filter(|_| device).map(|n| crate::code_rule_dsl::logic::plan::corpus::switches::set(&[("RERAIL_ROOMS_MAPPED", n)]));
                db.execute_batch("DROP TABLE IF EXISTS temp.h0; CREATE TEMP TABLE h0 (c0, c1);").unwrap();
                let mut spec = vec!["name dev_lev".to_owned()];
                if device {
                    spec.push("device".into());
                }
                spec.push("rel h0 ii empty".into());
                spec.extend(lattice.clone());
                spec.push("leveled 0".into());
                spec.push(format!("seed 0 {}", hex(&seed)));
                spec.push(format!("join 0 0 {}", hex(&join)));
                super::super::open(&db, &spec.join("\n")).unwrap();
                super::super::run(&db, "dev_lev", 0).unwrap();
                let report = super::take_report();
                if device {
                    let r = report.as_ref().expect("a device report");
                    assert!(r.refused.is_none(), "{r:?}");
                    assert!(r.rounds > 3, "the recursion takes rounds: {r:?}");
                    // A set head's rows written in place with their rounds (decision 0325 step 4); a lattice's folded
                    // in place in its one relation (decision 0384 step 5, R3). Every row placed: none read back (R4).
                    assert!(r.placed > 0, "{r:?}");
                    assert_eq!(r.placed, r.distinct, "no head row read back: {r:?}");
                    if rooms.is_some() {
                        assert!(r.programs == 1 && r.reruns == 0 && r.room_remaps > 0, "its rooms grown in one program: {r:?}");
                        assert!(lattice.is_none() || r.maps_grown > 0, "its key map grown with its rooms: {r:?}");
                    }
                }
                super::super::close(&db, "dev_lev").unwrap();
                let held = super::super::held(&db, "h0").expect("the relation held");
                let rows = held.live_rows().expect("its rows");
                let levels = held.live_levels().expect("a level per row");
                let mut rows: Vec<(i64, i64, u32)> = rows.chunks(2).zip(levels).map(|(r, l)| (r[0], r[1], l)).collect();
                rows.sort_unstable();
                got.push(rows);
            }
            assert!(got[0].len() > 50, "{} rows", got[0].len());
            assert!(got[0].iter().any(|r| r.2 > 3), "rows of later rounds");
            assert_eq!(got[0], got[1], "the device's rows and levels are the CPU's ({lattice:?})");
        }
    }

    /// A scan from one binding (`PK_SCAN_PREP`) of a relation whose index its own level builds: the round's delta
    /// probed by a constant (`h0(3, z) :- d0(3, y), e(y, z)`), its index of the delta made each round in the level
    /// that scans it. Its candidates are found after that index (the prep's late phase, `Batch::queue`), not before
    /// it: found before it, they were the last round's index's (on `all`, the rule library's front end lost its
    /// declarations). The device's rows are the CPU's.
    #[test]
    fn a_scan_of_an_index_its_level_builds_finds_its_candidates_after_it() {
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        db.execute_batch("CREATE TEMP TABLE e (c0, c1);").unwrap();
        for v in 0..60 {
            db.execute("INSERT INTO e VALUES (?1, ?2)", [v, v + 1]).unwrap();
            db.execute("INSERT INTO e VALUES (?1, ?2)", [v, (v * 7 + 3) % 61]).unwrap();
        }
        let e = format!("t:x:{}:{}:ii", hex("temp.e"), hex("c0, c1"));
        // h0(x, y) :- e(x, y).  h0(3, z) :- h0(3, y), e(y, z).
        let seed = format!("pos {e} v0 v1\nhead v0 v1");
        let join = format!("pos d0 i:3 v0\npos {e} v0 v1\nhead i:3 v1");
        let mut got: Vec<Vec<(i64, i64)>> = Vec::new();
        for device in [false, true] {
            db.execute_batch("DROP TABLE IF EXISTS temp.h0; CREATE TEMP TABLE h0 (c0, c1);").unwrap();
            let mut spec = vec!["name dev_scan_ix".to_owned()];
            if device {
                spec.push("device".into());
            }
            spec.push("rel h0 ii empty".into());
            spec.push(format!("seed 0 {}", hex(&seed)));
            spec.push(format!("join 0 0 {}", hex(&join)));
            super::super::open(&db, &spec.join("\n")).unwrap();
            super::super::run(&db, "dev_scan_ix", 0).unwrap();
            let report = super::take_report();
            if device {
                let r = report.as_ref().expect("a device report");
                assert!(r.refused.is_none() && r.rounds > 3, "on the device, in rounds: {r:?}");
            }
            super::super::close(&db, "dev_scan_ix").unwrap();
            let mut rows: Vec<(i64, i64)> = db.prepare("SELECT c0, c1 FROM temp.h0").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
            rows.sort_unstable();
            rows.dedup();
            got.push(rows);
        }
        assert!(got[0].iter().filter(|r| r.0 == 3).count() > 30, "3 reaches most nodes: {:?}", got[0].len());
        assert_eq!(got[0], got[1], "the device's rows are the CPU's");
    }

    /// Decision 0384 step 5 (R5): the device folds a `min` lattice's rounds into its one relation through its key map
    /// in its block; the relation takes the rows as they lie and the map as its own, and a CPU fold goes on in that
    /// map (the device's slots are the host's: one hash, one layout). Its rows and each key's changes are those of a
    /// fold made on the CPU alone.
    #[test]
    fn a_cpu_fold_goes_on_in_the_devices_key_map() {
        use crate::code_rule_dsl::facts::rows::{Part};
        use crate::code_rule_dsl::transducer::packed::metal_join as mj;
        use super::super::keys::{KeyMap, SLOT};
        if !mj::available() {
            return;
        }
        let lattice = super::super::TestLattice::min;
        // Round r: keys 0..400 + 300r (new keys each round), each value lower for some keys each round; a key's rows
        // more than once in a round (the fold groups them).
        let round = |r: i64| -> Vector<i64> {
            (0..400 + 300 * r).flat_map(|key| [[key, 1000 - r * (key % 3)], [key, 1001]]).flatten().collect()
        };
        let mut cpu = lattice();
        for r in 0..4 {
            cpu.fold(&round(r));
        }
        let mut rel = lattice();
        let (code, top, after) = rel.device_lattice();
        let lat = mj::LatCode { code, top, after };
        let part = Part::for_writes_with_room(2, 1, 64 << 20).unwrap();
        let mut map: Option<KeyMap> = None;
        let mut had = 0usize;
        for r in 0..3 {
            let rows = round(r);
            let n = rows.len() / 2;
            assert!(part.reserve((had + n) as u64));
            let need = (2 * (had + n)).next_power_of_two().max(16);
            let old = match map.take() {
                Some(m) if m.places() >= need => {
                    map = Some(m);
                    None
                }
                old => {
                    // SAFETY: the fold's first pass writes every slot before any read.
                    map = Some(KeyMap::of(unsafe { crate::code_rule_dsl::facts::rows::unwritten_in(Some(&part.home()), need * SLOT) }, had));
                    Some(old)
                }
            };
            let m = map.as_ref().unwrap();
            let first = match &old {
                None => mj::MapFirst::Ready,
                Some(None) => mj::MapFirst::Clear,
                Some(Some(o)) => mj::MapFirst::Grow(super::map_at(o)),
            };
            assert!(r == 0 || matches!(first, mj::MapFirst::Grow(_)), "the map grows on the device");
            let r_rel = mj::DevRel::in_block(&part.in_block(had as u32), 2).unwrap();
            let u = mj::Table::of_rows(2, &rows).unwrap();
            let changed = mj::Table::new(2, n).unwrap();
            let counters = mj::Words::zeroed(2).unwrap();
            // A round is a stratum's evaluation (`in_device`): its launches its budget's.
            let _evaluation_round = rerail_accel::gpu::launch::LaunchScope::enter();
            let mut batch = super::direct_batch(None).unwrap();
            batch.lattice_fold(&u, n, &r_rel, had, 1, lat, super::map_at(m), first, &counters, &changed, None, None, None).unwrap();
            batch.finish().unwrap();
            drop(old);
            let added = counters.get(1) as usize;
            // SAFETY: the batch finished; `lat_merge` wrote every new key's row.
            unsafe { part.written_more(added as u32) };
            had += added;
            map.as_mut().unwrap().held(had);
        }
        assert_eq!(had, 400 + 300 * 2, "a row a key");
        let map = map.unwrap();
        assert!(map.facts().is_some_and(|f| std::sync::Arc::ptr_eq(f, part.home().facts())), "the map in its relation's block");
        assert!(rel.take_folded(part, map));
        assert_eq!(rel.len(), had, "the rows taken as they lie");
        // The CPU's fold goes on in the device's map: held keys found, new keys put, the map grown.
        rel.fold(&round(3));
        let (got, want) = (rel.live(), cpu.live());
        assert_eq!(got.len(), 400 + 300 * 3);
        assert_eq!(got, want, "the device's fold, then the CPU's, is the CPU's alone");
    }

    /// Text tests on the device: each test's verdicts per distinct symbol made by its automaton, the same rows as
    /// the CPU's matcher gives (names past one chunk of 32 bytes among them).
    #[test]
    fn text_tests_on_the_device_are_the_cpus() {
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        // The classes run where the join program is the host's Rust: the CPU device, bound here on any machine.
        let _host = rerail_accel::gpu::shared::on_host();
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        let mut x = 5u64;
        let mut next = |m: u64| {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (x >> 33) % m
        };
        let parts = ["foo", "bar", "Src", "src/lib", "test", "_", ".ts", "αβ", "x9", "TODO", "a_b", "/"];
        db.execute_batch("CREATE TEMP TABLE n (c0, c1);").unwrap();
        for k in 0..2000 {
            let len = 1 + next(if k % 50 == 0 { 30 } else { 5 });
            let name: String = (0..len).map(|_| parts[next(parts.len() as u64) as usize]).collect();
            db.execute("INSERT INTO n VALUES (?1, ?2)", rusqlite::params![name, k]).unwrap();
        }
        db.execute_batch("CREATE TEMP TABLE m (c0);").unwrap();
        for k in 0..60 {
            let len = 1 + next(4);
            let name: String = (0..len).map(|_| parts[next(parts.len() as u64) as usize]).collect();
            db.execute("INSERT INTO m VALUES (?1)", rusqlite::params![if k == 0 { String::new() } else { name }]).unwrap();
        }
        let n = format!("t:x:{}:{}:si", hex("temp.n"), hex("c0, c1"));
        let m = format!("t:x:{}:{}:s", hex("temp.m"), hex("c0"));
        let sym = |t: &str| format!("x:{}", hex(t));
        let pairs: Vec<String> = parts.iter().flat_map(|a| parts.iter().map(move |b| format!("{a}{b}"))).map(|p| sym(&p)).collect();
        let rules = [
            format!("pos {n} v0 v1\ntest prefix v0 {} 1\nhead v0 v1", sym("foo")),
            format!("pos {n} v0 v1\ntest contains v0 {} 0\nhead v0 v1", sym("_b")),
            format!("pos {n} v0 v1\ntest rx v0 {} 1\nhead v0 v1", sym("^[a-z]+_[a-z]+[0-9]*$")),
            format!("pos {n} v0 v1\ntestset suffix v0 1 {} {}\nhead v0 v1", sym(".ts"), sym("bar")),
            format!("pos {n} v0 v1\neq v2 v0\ntest iprefix v2 {} 1\nhead v0 v1", sym("SRC")),
            format!("pos {n} v0 v1\ntest glob v0 {} 1\nhead v0 v1", sym("src/lib*.ts")),
            format!("pos {n} v0 v1\ntest contains v0 {} 1\ntest suffix v0 {} 0\nhead v0 v1", sym("αβ"), sym("x9")),
            // Ordering by names: against a constant, and between two relations' symbols (an empty name among them).
            format!("pos {n} v0 v1\nfunc str_cmp v2 v0 {}\nlt v2 i:0\nhead v0 v1", sym("foo_bar")),
            format!("pos {m} v0\npos {n} v1 v2\nfunc str_cmp v3 v1 v0\neq v3 i:0\nhead v1 v2"),
            format!("pos {m} v0\npos {n} v1 v2\nlt v2 i:40\nfunc str_cmp v3 v0 v1\nlt i:0 v3\nhead v0 v2"),
            // A cat's text compared: with a constant, with another relation's symbol, and not equal.
            format!("pos {n} v0 v1\ncat v2 v0 {}\neq v2 {}\nhead v0 v1", sym("ts"), sym("foo.ts")),
            format!("pos {m} v0\npos {n} v1 v2\ncat v3 v0 {}\neq v3 v1\nhead v1 v2", sym("ts")),
            format!("pos {n} v0 v1\nlt v1 i:100\ncat v2 v0 {}\nne v2 {}\nlt v1 i:90\nhead v0 v1", sym("x9"), sym("foo.x9")),
            // A concatenation compared (`str_concat`: no "." between, none dropped).
            format!("pos {n} v0 v1\nfunc str_concat v2 v0 {}\neq v2 {}\nhead v0 v1", sym("ts"), sym("foots")),
            format!("pos {m} v0\npos {n} v1 v2\nfunc str_concat v3 v0 {}\neq v3 v1\nhead v1 v2", sym("x9")),
            format!("pos {n} v0 v1\nfunc str_concat v2 {} v0\nne v2 {}\nhead v0 v1", sym("a"), sym("afoo")),
            // Texts made into the head, new symbols: a cat bound, a cat in the head (an empty part among them), a
            // concatenation.
            format!("pos {n} v0 v1\nlt v1 i:700\ncat v2 v0 {}\nhead v2 v1", sym("made")),
            format!("pos {m} v0\npos {n} v1 v2\nlt v2 i:25\nhead cat:v0:v1 v2"),
            format!("pos {n} v0 v1\nlt v1 i:300\nfunc str_concat v2 v0 {}\nhead v2 v1", sym("!")),
            // Bound patterns, pairwise: a relation's names as prefixes, suffixes, equals of another's (an empty one
            // among them), and a cat's text as the pattern.
            format!("pos {m} v0\npos {n} v1 v2\ntest prefix v1 v0 1\nhead v1 v2"),
            format!("pos {m} v0\npos {n} v1 v2\nlt v2 i:400\ntest suffix v1 v0 1\nhead v0 v2"),
            format!("pos {m} v0\npos {n} v1 v2\nlt v2 i:300\ntest suffix v1 v0 0\nhead v0 v2"),
            format!("pos {m} v0\npos {n} v1 v2\ntest equals v1 v0 1\nhead v1 v2"),
            format!("pos {m} v0\npos {n} v1 v2\ncat v3 {} v0\ntest suffix v1 v3 1\nhead v1 v2", sym("")),
            format!("pos {m} v0\npos {n} v1 v2\nfunc str_concat v3 v0 {}\ntest prefix v1 v3 1\nhead v0 v2", sym("_")),
            // A part a let filled with a constant (`q = @dot("builtins", x)`).
            format!("pos {n} v0 v1\nlt v1 i:200\neq v2 {}\ncat v3 v2 v0\nhead v3 v1", sym("builtins")),
            // A cat's text ordered against a name, and its characters.
            format!("pos {m} v0\npos {n} v1 v2\nlt v2 i:200\ncat v3 v0 {}\nfunc str_cmp v4 v3 v1\nlt v4 i:0\nhead v1 v2", sym("x9")),
            format!("pos {m} v0\nfunc str_concat v1 v0 {}\nfunc rr_strlen v2 v1\nhead v0 v2", sym("αβ")),
            // Characters of names (multibyte ones among them, names past a word): strlen bound and compared.
            format!("pos {n} v0 v1\nlt v1 i:300\nfunc rr_strlen v2 v0\nhead v0 v2"),
            format!("pos {m} v0\nfunc rr_strlen v1 v0\nlt i:9 v1\nhead v0 v1"),
            // A cat's text both compared and in the head.
            format!("pos {m} v0\npos {n} v1 v2\nlt v2 i:500\ncat v3 v0 {}\nne v3 v1\ntest prefix v1 v0 1\nhead v3 v2", sym("ts")),
            // Sets past one automaton's 255 states (every two parts' name, 144 of them): a table in parts, a symbol's
            // and a made text's, and case-insensitive.
            format!("pos {n} v0 v1\ntestset contains v0 1 {}\nhead v0 v1", pairs.join(" ")),
            format!("pos {n} v0 v1\ntestset icontains v0 1 {}\nhead v0 v1", pairs.join(" ")),
            format!("pos {n} v0 v1\nlt v1 i:800\ncat v2 v0 {}\ntestset contains v2 0 {}\nhead v0 v1", sym("ts"), pairs.join(" ")),
        ];
        for set in ["contains", "icontains"] {
            let patterns: Vec<String> = parts.iter().flat_map(|a| parts.iter().map(move |b| format!("{a}{b}"))).collect();
            let m = crate::code_rule_dsl::logic::strings::Matcher::new(set, &patterns).unwrap();
            let t = crate::code_rule_dsl::text::table::table(m.plans()).unwrap();
            assert!(t.parts > 1, "@{set} of {} names: one automaton of {} states", patterns.len(), t.states);
        }
        let mut got = Vec::new();
        // The device first (the texts it makes are new symbols): by its runs' classes where they fit (`on`), beside
        // the program (`check`), by the program alone (`off`); then the CPU.
        let mut tested_by_classes = 0;
        for (device, classes) in [(true, Some("on")), (true, Some("check")), (true, Some("off")), (false, None)] {
            let _switch = classes.filter(|&c| c != "on").map(|c| {
                use crate::code_rule_dsl::logic::profile;
                let mut now = (*profile::bound::<profile::Switches>().0).clone();
                now.push(("RERAIL_JOIN_CLASSES".to_owned(), c.to_owned()));
                profile::bind(profile::Switches(std::sync::Arc::new(now)))
            });
            db.execute_batch("DROP TABLE IF EXISTS temp.h0; CREATE TEMP TABLE h0 (c0, c1);").unwrap();
            let mut spec = vec!["name dev_text".to_owned()];
            if device {
                spec.push("device".into());
            }
            spec.push("rel h0 si empty".into());
            spec.extend(rules.iter().map(|r| format!("seed 0 {}", hex(r))));
            super::super::open(&db, &spec.join("\n")).unwrap();
            super::super::run(&db, "dev_text", 0).unwrap();
            let report = super::take_report();
            assert_eq!(report.as_ref().is_some_and(|r| r.refused.is_none()), device, "{report:?}");
            // The first device run makes the texts; the later ones find them among the atoms on the device (decision
            // 0735), and name only those no atom was.
            if classes == Some("on") {
                assert!(report.as_ref().is_some_and(|r| r.made > 1000), "texts made on the device: {report:?}");
            }
            if classes == Some("on") {
                let r = report.as_ref().expect("a device report");
                tested_by_classes += r.class_text_tests;
            }
            let counts = super::super::step_counts(&db, "dev_text").unwrap();
            let masks = (super::super::step_ranged(&db, "dev_text").unwrap(), super::super::unwalked_steps(&db, "dev_text").unwrap());
            super::super::close(&db, "dev_text").unwrap();
            let mut rows: Vec<(i64, i64)> = db.prepare("SELECT c0, c1 FROM temp.h0").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
            rows.sort_unstable();
            got.push((rows, counts, masks));
        }
        let cpu = &got[3];
        assert!(cpu.0.len() > 500, "{} rows", cpu.0.len());
        let longest: i64 = db.query_row("SELECT max(length(CAST(c0 AS BLOB))) FROM temp.n", [], |r| r.get(0)).unwrap();
        assert!(longest > 64, "a name past two chunks: {longest} bytes");
        for (who, g) in [("classes", &got[0]), ("checked", &got[1]), ("the program", &got[2])] {
            assert_eq!(g.0, cpu.0, "{who}: the device's text tests are the CPU's");
            // The device's counts per step are the CPU's, but where the CPU read an atom as a range (`counts_agree`).
            if let Err(e) = counts_agree(&cpu.1, &g.1, &cpu.2.0, &cpu.2.1) {
                panic!("{who}: the device's counts per step are the CPU's: {e}");
            }
        }
        assert_eq!(got[0].1, got[2].1, "the classes' counts per step are the program's");
        assert!(tested_by_classes > 0, "texts tested by the classes' parts");
    }

    /// Decision 0478 R3: a text test on the device reads and keeps its verdicts in the store's one rolling cache, the
    /// CPU's too. A verdict the CPU put there before the run (that `zzz` passes `@prefix(_, "foo")`) is the one the
    /// device takes; each other symbol's verdict the device made is there for the CPU after, a long name's (past a
    /// chunk of 32 bytes) among them.
    #[test]
    fn a_text_test_on_the_device_shares_its_verdicts_with_the_cpu() {
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        let long = format!("foo{}", "x".repeat(70));
        db.execute_batch(&format!("CREATE TEMP TABLE n (c0, c1); INSERT INTO n VALUES ('foo1', 1), ('{long}', 2), ('bar', 3), ('zzz', 4);")).unwrap();
        let syms = super::super::symbols(&db).unwrap();
        let sym = |s: &str| u32::try_from(syms.write().unwrap().id(s)).unwrap();
        let (foo1, longs, bar, zzz) = (sym("foo1"), sym(&long), sym("bar"), sym("zzz"));
        let m = crate::code_rule_dsl::logic::strings::Matcher::new("prefix", &["foo".to_owned()]).unwrap();
        let test = crate::code_rule_dsl::text::table::test_id(m.plans()).unwrap();
        let atoms = std::sync::Arc::clone(syms.read().unwrap().atoms());
        let verdicts = atoms.kept();
        assert!(verdicts.put(test, zzz, true));
        let n = format!("t:x:{}:{}:si", hex("temp.n"), hex("c0, c1"));
        let rule = format!("pos {n} v0 v1\ntest prefix v0 x:{} 1\nhead v0 v1", hex("foo"));
        db.execute_batch("CREATE TEMP TABLE h0 (c0, c1);").unwrap();
        let spec = ["name dev_verdict".to_owned(), "device".into(), "rel h0 si empty".into(), format!("seed 0 {}", hex(&rule))].join("\n");
        super::super::open(&db, &spec).unwrap();
        super::super::run(&db, "dev_verdict", 0).unwrap();
        let report = super::take_report();
        assert!(report.as_ref().is_some_and(|r| r.refused.is_none()), "the stratum ran on the device: {report:?}");
        super::super::close(&db, "dev_verdict").unwrap();
        let mut got: Vec<(i64, i64)> = db.prepare("SELECT c0, c1 FROM temp.h0").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
        got.sort_unstable_by_key(|g| g.1);
        assert_eq!(got, [(i64::from(foo1), 1), (i64::from(longs), 2), (i64::from(zzz), 4)], "foo1, the long name, and zzz by the verdict the CPU kept, their symbols kept");
        use crate::content_store::atoms::{FAILS, PASSES};
        assert_eq!((verdicts.get(test, foo1), verdicts.get(test, longs), verdicts.get(test, bar)), (PASSES, PASSES, FAILS), "the device's verdicts, kept for the CPU");
    }

    /// A text function of a symbol keeps its text in the one rolling cache by (functions, symbol), a chain of them by
    /// its source symbol (decision 0478 step 2e): after a run every name's text is there, the CPU's own, and a run
    /// again reads them back with the same rows.
    #[test]
    fn text_functions_keep_their_texts_in_the_one_cache() {
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        db.execute_batch("CREATE TEMP TABLE n (c0, c1);").unwrap();
        let names: Vec<String> = (0..600).map(|k| format!("pkg{}/mod_{k}/file{}.py", k % 7, k % 13)).collect();
        for (k, name) in names.iter().enumerate() {
            db.execute("INSERT INTO n VALUES (?1, ?2)", rusqlite::params![name, k as i64]).unwrap();
        }
        let n = format!("t:x:{}:{}:si", hex("temp.n"), hex("c0, c1"));
        let rules = [
            format!("pos {n} v0 v1\nfunc dir v2 v0\nhead v2 v1"),
            format!("pos {n} v0 v1\nfunc rr_substr v2 v0 i:0 i:9\nfunc sql_upper v3 v2\nhead v3 v1"),
        ];
        let run = |device: bool| {
            db.execute_batch("DROP TABLE IF EXISTS temp.h0; CREATE TEMP TABLE h0 (c0, c1);").unwrap();
            let mut spec = vec!["name dev_keep".to_owned()];
            if device {
                spec.push("device".into());
            }
            spec.push("rel h0 si empty".into());
            spec.extend(rules.iter().map(|r| format!("seed 0 {}", hex(r))));
            super::super::open(&db, &spec.join("\n")).unwrap();
            super::super::run(&db, "dev_keep", 0).unwrap();
            let report = super::take_report();
            if device {
                assert!(report.as_ref().is_some_and(|r| r.refused.is_none()), "on the device: {report:?}");
            }
            super::super::close(&db, "dev_keep").unwrap();
            let mut rows: Vec<(String, i64)> = db.prepare("SELECT sym_text(c0), c1 FROM temp.h0").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
            rows.sort_unstable();
            rows
        };
        let cpu = run(false);
        let first = run(true);
        assert_eq!(first, cpu, "the device's texts are the CPU's");
        // Every name's texts are kept, by its symbol: `dir`'s, and the chain's by its source.
        let syms = super::super::symbols(&db).unwrap();
        let atoms = std::sync::Arc::clone(syms.read().unwrap().atoms());
        let kept = atoms.kept();
        let dir = super::text_fns_id("/dir[]").unwrap();
        let chain = super::text_fns_id("/rr_substr[0, 9]/sql_upper[]").unwrap();
        let read = |fns: u32, sym: u32| -> Option<String> {
            // SAFETY: the store's cache, in its live block; an entry found is complete.
            unsafe {
                let r = rerail_clif::view::cache::text_find(kept.cache(), fns, sym);
                (r & 3 == 0).then(|| {
                    let e = (r & !3) as *const u8;
                    let len = e.add(12).cast::<u32>().read() as usize - 16;
                    String::from_utf8(std::slice::from_raw_parts(e.add(16), len).to_vec()).unwrap()
                })
            }
        };
        for name in &names {
            let sym = u32::try_from(syms.write().unwrap().id(name)).unwrap();
            let d = name.rsplit_once('/').map_or("", |(d, _)| d);
            assert_eq!(read(dir, sym).as_deref(), Some(d), "{name}: dir kept");
            assert_eq!(read(chain, sym), Some(name.chars().take(9).collect::<String>().to_ascii_uppercase()), "{name}: the chain kept by its source");
        }
        // Run again: the texts read back from the cache, the same rows.
        assert_eq!(run(true), cpu, "the kept texts read back are the CPU's");
    }

    /// A literal test of a bound pattern, its symbols read in place (decision 0478 step 2e): a pattern holding the set
    /// separator is no set, so the stratum runs on the host, named, and its rows are the CPU's.
    #[test]
    fn a_bound_pattern_holding_the_set_separator_runs_on_the_host() {
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        db.execute_batch("CREATE TEMP TABLE m (c0); INSERT INTO m VALUES ('fo'), ('ba' || char(31) || 'zz'); \
                          CREATE TEMP TABLE n (c0, c1); INSERT INTO n VALUES ('foo', 1), ('bar', 2), ('zzz', 3), ('qq', 4);").unwrap();
        let m = format!("t:x:{}:{}:s", hex("temp.m"), hex("c0"));
        let n = format!("t:x:{}:{}:si", hex("temp.n"), hex("c0, c1"));
        let rule = format!("pos {m} v0\npos {n} v1 v2\ntest prefix v1 v0 1\nhead v1 v2");
        let mut got = Vec::new();
        for device in [true, false] {
            db.execute_batch("DROP TABLE IF EXISTS temp.h0; CREATE TEMP TABLE h0 (c0, c1);").unwrap();
            let mut spec = vec!["name dev_sep".to_owned()];
            if device {
                spec.push("device".into());
            }
            spec.extend(["rel h0 si empty".to_owned(), format!("seed 0 {}", hex(&rule))]);
            super::super::open(&db, &spec.join("\n")).unwrap();
            super::super::run(&db, "dev_sep", 0).unwrap();
            let report = super::take_report();
            if device {
                let why = report.as_ref().and_then(|r| r.refused.clone()).unwrap_or_default();
                assert!(why.contains("separator"), "the stratum ran on the host, named: {report:?}");
            }
            super::super::close(&db, "dev_sep").unwrap();
            got.push(stratum_rows(&db, "h0"));
        }
        assert_eq!(got[0], got[1], "the host's rows");
        assert_eq!(got[1].iter().map(|r| r.1).collect::<Vec<_>>(), [1, 2, 3], "foo by fo; bar by ba, zzz by zz (a set)");
    }

    /// Every symbol's verdict the device keeps is the CPU's matcher's, for 2,000 names read through SQL (the atoms
    /// in more than one block): a symbol it got wrong is named with the run and the block that hold it.
    #[test]
    fn every_verdict_the_device_keeps_is_the_cpus() {
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        let parts = ["foo", "bar", "Src", "_", ".ts", "x9", "a_b", "/"];
        let mut x = 7u64;
        let mut next = |m: u64| {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (x >> 33) % m
        };
        db.execute_batch("CREATE TEMP TABLE n (c0, c1);").unwrap();
        let mut names = Vec::new();
        for k in 0..2000 {
            let len = 1 + next(if k % 50 == 0 { 30 } else { 5 });
            let name: String = (0..len).map(|_| parts[next(parts.len() as u64) as usize]).collect();
            db.execute("INSERT INTO n VALUES (?1, ?2)", rusqlite::params![name, k]).unwrap();
            names.push(name);
        }
        let n = format!("t:x:{}:{}:si", hex("temp.n"), hex("c0, c1"));
        let rule = format!("pos {n} v0 v1\ntest prefix v0 x:{} 1\nhead v0 v1", hex("foo"));
        db.execute_batch("CREATE TEMP TABLE h0 (c0, c1);").unwrap();
        let spec = ["name dev_verdicts".to_owned(), "device".into(), "rel h0 si empty".into(), format!("seed 0 {}", hex(&rule))].join("\n");
        // The cache's counts, so a failure says how it lost a verdict (`view::cache`'s, always kept).
        let counted = std::sync::Arc::clone(super::super::symbols(&db).unwrap().read().unwrap().atoms());
        let kept_counts = move || counted.kept().counts();
        super::super::open(&db, &spec).unwrap();
        super::super::run(&db, "dev_verdicts", 0).unwrap();
        let report = super::take_report();
        assert!(report.as_ref().is_some_and(|r| r.refused.is_none()), "the stratum ran on the device: {report:?}");
        super::super::close(&db, "dev_verdicts").unwrap();
        let m = crate::code_rule_dsl::logic::strings::Matcher::new("prefix", &["foo".to_owned()]).unwrap();
        let test = crate::code_rule_dsl::text::table::test_id(m.plans()).unwrap();
        let syms = super::super::symbols(&db).unwrap();
        let atoms = std::sync::Arc::clone(syms.read().unwrap().atoms());
        let runs = atoms.runs();
        let verdicts = atoms.kept();
        use crate::content_store::atoms::{FAILS, PASSES, UNKNOWN};
        let (mut wrong, mut wrong_ids) = (Vec::new(), Vec::new());
        let mut seen = std::collections::HashSet::new();
        for name in &names {
            let id = u32::try_from(syms.write().unwrap().id(name)).unwrap();
            if !seen.insert(id) {
                continue;
            }
            let want = if m.is_match(name) { PASSES } else { FAILS };
            let got = verdicts.get(test, id);
            if got != want {
                let run = runs.iter().position(|(r, _)| r.first <= id && id < r.end);
                let block = run.map(|k| (runs[k].0.first, runs[k].0.end, runs[k].0.from, runs[k].1.reserved(), runs[k].1.in_slab(), runs[k].1.mapped_file().is_some()));
                wrong_ids.push(id);
                wrong.push(format!("{name:?} id {id} got {got} (UNKNOWN {UNKNOWN}) want {want}, run {run:?} {block:?}"));
            }
        }
        // The rows that pass keep their symbol (a test binds nothing): the head's symbols are the matching rows'.
        let mut heads: Vec<(i64, i64)> = db.prepare("SELECT c0, c1 FROM temp.h0").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
        heads.sort_unstable_by_key(|h| h.1);
        let want: Vec<(i64, i64)> = names.iter().enumerate().filter(|(_, s)| m.is_match(s)).map(|(k, s)| (syms.write().unwrap().id(s), k as i64)).collect();
        assert_eq!(heads, want, "the rows that pass, their names kept");
        let all: Vec<_> = runs.iter().map(|(r, b)| (r.first, r.end, r.from, b.reserved(), b.in_slab(), b.mapped_file().is_some())).collect();
        assert!(wrong.is_empty(), "{} of {} symbols wrong; the cache: {}; ids {wrong_ids:?}; runs {all:?}; first: {:#?}", wrong.len(), seen.len(), kept_counts(), &wrong[..wrong.len().min(12)]);
    }

    /// Strata placed on the device, when their driver can wait, go out in one wave: each encodes its joins into the
    /// level's one command buffer and returns `3`; one flush commits it; each then finishes, with the rows it makes
    /// on its own.
    #[test]
    fn strata_on_the_device_wait_for_their_wave() {
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        use crate::code_rule_dsl::logic::lanes::wave;
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        db.execute_batch("CREATE TEMP TABLE n (c0, c1);").unwrap();
        for k in 0..400 {
            db.execute("INSERT INTO n VALUES (?1, ?2)", rusqlite::params![format!("s{}", k % 37), k]).unwrap();
        }
        let n = format!("t:x:{}:{}:si", hex("temp.n"), hex("c0, c1"));
        let strata = [
            ("wave_a", "h0", format!("pos {n} v0 v1\nlt v1 i:100\nhead v0 v1")),
            ("wave_b", "h1", format!("pos {n} v0 v1\npos {n} v0 v2\nlt v1 v2\nlt v2 i:60\nhead v1 v2")),
            ("wave_c", "h2", format!("pos {n} v0 v1\ncat v2 v0 x:{}\nhead v2 v1", hex("w"))),
        ];
        let mut got = Vec::new();
        let mut in_place = 0;
        for waves in [false, true] {
            for (name, h, rule) in &strata {
                db.execute_batch(&format!("DROP TABLE IF EXISTS temp.{h}; CREATE TEMP TABLE {h} (c0, c1);")).unwrap();
                super::super::open(&db, &format!("name {name}\ndevice\nrel {h} si empty\nseed 0 {}", hex(rule))).unwrap();
            }
            if waves {
                let (w0, _) = wave::flushed();
                {
                    let _w = wave::suspendable();
                    for (name, _, _) in &strata {
                        let status = super::super::run(&db, name, 0).unwrap();
                        assert!(status.ends_with(" 3"), "{name} waits for its wave: {status}; {}", wave_room());
                    }
                }
                assert_eq!(wave::flush(strata.len()).unwrap(), 1, "one commit for the level's strata");
                assert_eq!(wave::flushed().0, w0 + 1);
                for (name, _, _) in &strata {
                    let status = super::super::run(&db, name, 0).unwrap();
                    assert!(!status.ends_with(" 3"), "{name} finished: {status}");
                    let report = super::take_report().expect("a device report");
                    assert!(report.refused.is_none() && report.waved == 1, "{report:?}");
                    in_place += report.in_place;
                }
                assert_eq!(super::waves_kept(), 0, "the wave's completion goes with its last stratum (Q314: kept for ever, before)");
            } else {
                for (name, _, _) in &strata {
                    super::super::run(&db, name, 0).unwrap();
                    assert!(super::take_report().is_some_and(|r| r.refused.is_none() && r.waved == 0));
                }
            }
            let mut rows = Vec::new();
            for (name, h, _) in &strata {
                super::super::close(&db, name).unwrap();
                let mut r: Vec<(i64, i64)> = db.prepare(&format!("SELECT c0, c1 FROM temp.{h}")).unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
                r.sort_unstable();
                assert!(!r.is_empty(), "{name} made rows");
                rows.push(r);
            }
            got.push(rows);
        }
        assert_eq!(got[1], got[0], "the strata's rows after the wave are their own runs'");
        assert!(in_place > 0, "the strata read their input in place");
    }

    /// A wave's strata run by their class jobs, each in its first stage's level of the wave's one program, its index
    /// built there before it (each stratum probes an index of its own relation the batch builds): their rows those of
    /// their runs alone. A class run after the batch once read an index a stopped program never built, and every
    /// stratum's heads came up short (the whole corpus with classes on, 2026-11-29: mn_dec_class 85,729 rows, 34,806
    /// to 35,668); a class job reads what its level's index phase built.
    #[test]
    fn a_waves_strata_by_their_class_jobs_make_their_runs_rows() {
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        let _host = rerail_accel::gpu::shared::on_host();
        use crate::code_rule_dsl::logic::lanes::wave;
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        let mut got = Vec::new();
        for (pass, waves) in [false, true].into_iter().enumerate() {
            // A relation of its own each pass, the same rows: an index of it the pass's batch builds (one an earlier
            // pass built is found built, and none is lost).
            db.execute_batch(&format!("CREATE TEMP TABLE n{pass} (c0, c1);")).unwrap();
            for k in 0..400 {
                db.execute(&format!("INSERT INTO n{pass} VALUES (?1, ?2)"), rusqlite::params![format!("s{}", k % 37), k]).unwrap();
            }
            let n = format!("t:x:{}:{}:si", hex(&format!("temp.n{pass}")), hex("c0, c1"));
            // Each a probe of `n` by its first column: an index its batch builds, which its class job reads after it. A
            // semi-join's (it binds nothing: a test, never measured): a probe that binds is measured as a lookup or
            // not on the host, which builds its index in the relation's block (`Csr::at_most_one`), the one the
            // device's stage then finds, so no batch builds it and none loses it.
            let strata = [
                ("lost_a", "h0", "ii", format!("pos {n} v0 v1\npos {n} v0 _\nhead v1 v1")),
                ("lost_b", "h1", "ii", format!("pos {n} v0 v1\npos {n} v0 _\nlt v1 i:200\nhead v1 v1")),
                ("lost_c", "h2", "si", format!("pos {n} v0 v1\npos {n} v0 _\nhead v0 v1")),
            ];
            for (name, h, ty, rule) in &strata {
                db.execute_batch(&format!("DROP TABLE IF EXISTS temp.{h}; CREATE TEMP TABLE {h} (c0, c1);")).unwrap();
                super::super::open(&db, &format!("name {name}\ndevice\nrel {h} {ty} empty\nseed 0 {}", hex(rule))).unwrap();
            }
            let mut classed = Vec::new();
            if waves {
                {
                    let _w = wave::suspendable();
                    for (name, _, _, _) in &strata {
                        let status = super::super::run(&db, name, 0).unwrap();
                        assert!(status.ends_with(" 3"), "{name} waits for its wave: {status}; {}", wave_room());
                    }
                }
                assert_eq!(wave::flush(strata.len()).unwrap(), 1, "one commit for the level's strata");
                for (name, _, _, _) in &strata {
                    let status = super::super::run(&db, name, 0).unwrap();
                    assert!(!status.ends_with(" 3"), "{name} finished: {status}");
                    let report = super::take_report().expect("a device report");
                    assert!(report.refused.is_none() && report.waved == 1, "{report:?}");
                    classed.push(report.class_rows);
                }
            } else {
                for (name, _, _, _) in &strata {
                    super::super::run(&db, name, 0).unwrap();
                    assert!(super::take_report().is_some_and(|r| r.refused.is_none() && r.waved == 0));
                }
            }
            if waves {
                assert!(classed.iter().all(|&c| c > 0), "each stratum run by its class job in the wave: {classed:?}");
            }
            let mut rows = Vec::new();
            for (name, h, _, _) in &strata {
                super::super::close(&db, name).unwrap();
                let mut r: Vec<(i64, i64)> = db.prepare(&format!("SELECT c0, c1 FROM temp.{h}")).unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
                r.sort_unstable();
                assert!(!r.is_empty(), "{name} made rows");
                rows.push(r);
            }
            got.push(rows);
        }
        assert_eq!(got[1], got[0], "the strata's rows by their class jobs in a wave are their runs' alone");
    }

    /// Decision 0386, the queue's bound: a stratum that waits for its wave leaves no command buffer open on its
    /// thread. The wave keeps its strata's committed work and waits once when flushed; an open one held by a thread
    /// that then waits (or goes idle, as a pool's thread after its job) holds one of the queue's 64 until a thread
    /// asking for one more waits for ever (every thread of a 300-file Metal run did, 2026-11-17).
    #[test]
    fn a_stratum_waiting_for_its_wave_leaves_no_command_buffer_open() {
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        use crate::code_rule_dsl::logic::lanes::wave;
        let db = wave_db(400);
        let n = format!("t:x:{}:{}:si", hex("temp.n"), hex("c0, c1"));
        let strata = [("open_a", "h0", format!("pos {n} v0 v1\nlt v1 i:100\nhead v0 v1")), ("open_b", "h1", format!("pos {n} v0 v1\npos {n} v0 v2\nlt v1 v2\nlt v2 i:60\nhead v1 v2"))];
        for (name, h, rule) in &strata {
            open_stratum(&db, name, h, rule);
        }
        {
            let _w = wave::suspendable();
            for (name, _, _) in &strata {
                let status = super::super::run(&db, name, 0).unwrap();
                assert!(status.ends_with(" 3"), "{name} waits for its wave: {status}; {}", wave_room());
                assert_eq!(rerail_accel::exec::uncommitted_here(), 0, "{name}'s joins are committed: the wave holds no open command buffer");
            }
        }
        wave::flush(strata.len()).unwrap();
        for (name, h, _) in &strata {
            let status = super::super::run(&db, name, 0).unwrap();
            assert!(!status.ends_with(" 3"), "{name} finished: {status}");
            super::super::close(&db, name).unwrap();
            assert!(!stratum_rows(&db, h).is_empty(), "{name} made rows");
        }
    }

    /// Decision 0386, a job's wave: a job that starts on a thread with a wave open (a wait running the pool's jobs)
    /// opens one of its own, and the wave it leaves unflushed is finished when it ends, on its thread: its stratum
    /// resumes with nothing else flushed, and the outer wave holds the outer stratum alone. Before, the job's stratum
    /// joined the outer wave and was left for a flush on the thread that owned it: a job resumed elsewhere found its
    /// joins "not submitted" and ran on the CPU (20 strata of the 300-file Metal run).
    #[test]
    fn a_jobs_wave_is_its_own_and_ends_with_it() {
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        use crate::code_rule_dsl::logic::lanes::wave;
        wave::install_job_scope();
        let db = wave_db(400);
        let n = format!("t:x:{}:{}:si", hex("temp.n"), hex("c0, c1"));
        let outer = format!("pos {n} v0 v1\nlt v1 i:100\nhead v0 v1");
        let inner = format!("pos {n} v0 v1\npos {n} v0 v2\nlt v1 v2\nlt v2 i:60\nhead v1 v2");
        // The inner stratum's rows run alone, for the comparison.
        open_stratum(&db, "inner_alone", "h2", &inner);
        super::super::run(&db, "inner_alone", 0).unwrap();
        super::super::close(&db, "inner_alone").unwrap();
        let want = stratum_rows(&db, "h2");
        assert!(!want.is_empty());
        open_stratum(&db, "outer", "h0", &outer);
        open_stratum(&db, "inner", "h1", &inner);
        let _w = wave::suspendable();
        let status = super::super::run(&db, "outer", 0).unwrap();
        assert!(status.ends_with(" 3"), "the outer stratum waits for its wave: {status}; {}", wave_room());
        // A job on this thread, the outer wave open: it waits for a wave and ends without flushing it.
        let status = rerail_accel::exec::as_job("a test's job", || super::super::run(&db, "inner", 0).unwrap());
        assert!(status.ends_with(" 3"), "the job's stratum waited for its wave: {status}; {}", wave_room());
        assert_eq!(rerail_accel::exec::uncommitted_here(), 0);
        // Its wave was finished as the job ended: it resumes now, nothing flushed.
        let status = super::super::run(&db, "inner", 0).unwrap();
        assert!(!status.ends_with(" 3"), "the job's stratum finished: {status}");
        super::super::close(&db, "inner").unwrap();
        assert_eq!(stratum_rows(&db, "h1"), want, "the job's stratum's rows are its own run's");
        // The outer wave holds the outer stratum's work alone: one deferred submission, its own.
        assert_eq!(wave::flush(1).unwrap(), 1, "the outer wave: one submission");
        let status = super::super::run(&db, "outer", 0).unwrap();
        assert!(!status.ends_with(" 3"), "the outer stratum finished: {status}");
        super::super::close(&db, "outer").unwrap();
        assert!(!stratum_rows(&db, "h0").is_empty());
    }

    /// A store with `temp.n` of `rows` rows (`s<k % 37>`, k), the native module registered: the wave tests' input.
    /// The device's budget a wave has left against the headroom it needs to take a stratum (`submit`): with less, a
    /// stratum runs apart and does not wait for its wave.
    fn wave_room() -> String {
        let (live, idle) = rerail_accel::gpu::shared::held_bytes();
        format!(
            "{} MB left of the budget, {} MB of headroom needed ({} MB leased, {} MB idle in the pool)",
            crate::code_rule_dsl::transducer::packed::metal_join::device_bytes_left() >> 20,
            super::headroom() >> 20,
            live >> 20,
            idle >> 20
        )
    }

    fn wave_db(rows: i64) -> Connection {
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        db.execute_batch("CREATE TEMP TABLE n (c0, c1);").unwrap();
        for k in 0..rows {
            db.execute("INSERT INTO n VALUES (?1, ?2)", rusqlite::params![format!("s{}", k % 37), k]).unwrap();
        }
        db
    }

    fn open_stratum(db: &Connection, name: &str, h: &str, rule: &str) {
        db.execute_batch(&format!("DROP TABLE IF EXISTS temp.{h}; CREATE TEMP TABLE {h} (c0, c1);")).unwrap();
        super::super::open(db, &format!("name {name}\ndevice\nrel {h} si empty\nseed 0 {}", hex(rule))).unwrap();
    }

    fn stratum_rows(db: &Connection, h: &str) -> Vec<(i64, i64)> {
        let mut r: Vec<(i64, i64)> = db.prepare(&format!("SELECT c0, c1 FROM temp.{h}")).unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
        r.sort_unstable();
        r
    }

    /// Q48: a stratum run on its own (its driver cannot wait) beside an open wave on its thread. The wave's stratum
    /// made the relation's verdicts and its sort in the wave's batch, and the resident cache hands them to the next
    /// stratum at once. The stratum run apart commits its own batch before the wave is flushed: unless the wave's
    /// work goes first, it reads them unwritten (the verdicts all false: no rows).
    #[test]
    fn a_stratum_run_apart_beside_an_open_wave_reads_what_the_wave_made() {
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        use crate::code_rule_dsl::logic::lanes::wave;
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        db.execute_batch("CREATE TEMP TABLE n (c0, c1);").unwrap();
        for k in 0..3000_i64 {
            db.execute("INSERT INTO n VALUES (?1, ?2)", rusqlite::params![format!("{}{}", ["foo", "bar", "baz"][(k % 3) as usize], k % 7), k]).unwrap();
        }
        let n = format!("t:x:{}:{}:si", hex("temp.n"), hex("c0, c1"));
        let foo = format!("x:{}", hex("foo"));
        // Both read `n`'s verdicts for one text test and its sort by `v0`.
        let waved = format!("pos {n} v0 v1\ntest prefix v0 {foo} 1\npos {n} v0 v2\nlt v1 v2\nlt v2 i:200\nhead v1 v2");
        let apart = format!("pos {n} v0 v1\ntest prefix v0 {foo} 1\npos {n} v0 v2\nlt v2 v1\nlt v1 i:300\nhead v1 v2");
        fn rows(db: &Connection, h: &str) -> Vec<(i64, i64)> {
            let mut r: Vec<(i64, i64)> = db.prepare(&format!("SELECT c0, c1 FROM temp.{h}")).unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
            r.sort_unstable();
            r
        }
        fn open(db: &Connection, name: &str, h: &str, rule: &str) {
            db.execute_batch(&format!("DROP TABLE IF EXISTS temp.{h}; CREATE TEMP TABLE {h} (c0, c1);")).unwrap();
            super::super::open(db, &format!("name {name}\ndevice\nrel {h} si empty\nseed 0 {}", hex(rule))).unwrap();
        }
        // The stratum run apart, alone, on a thread of its own (the device's resident copies are a thread's): its
        // rows.
        let apart2 = apart.clone();
        let (db, want) = std::thread::spawn(move || {
            open(&db, "alone", "h1", &apart2);
            super::super::run(&db, "alone", 0).unwrap();
            assert!(super::take_report().is_some_and(|r| r.refused.is_none()));
            super::super::close(&db, "alone").unwrap();
            let want = rows(&db, "h1");
            (db, want)
        })
        .join()
        .unwrap();
        assert!(want.len() > 100, "{} rows", want.len());
        // Here no relation is resident yet: the wave's stratum makes the verdicts and the sort.
        open(&db, "in_wave", "h0", &waved);
        open(&db, "beside", "h2", &apart);
        {
            let _w = wave::suspendable();
            let status = super::super::run(&db, "in_wave", 0).unwrap();
            assert!(status.ends_with(" 3"), "it waits for its wave: {status}; {}", wave_room());
        }
        // Its driver cannot wait: it runs in a batch of its own, the wave still open.
        let status = super::super::run(&db, "beside", 0).unwrap();
        assert!(!status.ends_with(" 3"), "it ran apart: {status}");
        let report = super::take_report().expect("a device report");
        assert!(report.refused.is_none() && report.waved == 0 && report.sort_hits > 0, "it read the index the wave built: {report:?}");
        super::super::close(&db, "beside").unwrap();
        wave::flush(1).unwrap();
        super::super::run(&db, "in_wave", 0).unwrap();
        super::super::close(&db, "in_wave").unwrap();
        let got = rows(&db, "h2");
        let waved_rows = rows(&db, "h0");
        assert_eq!(got, want, "the stratum run apart reads the verdicts and the sort the wave made");
        assert!(!waved_rows.is_empty());
    }

    /// Text functions on the device: their texts made into the batch's arena (an arena too small run again in one
    /// as big as its texts asked), read by tests, `str_cmp`, `strlen` and other functions, stored as symbols in the
    /// head: the CPU's rows. `lower` of a name past ASCII is the host's: the stratum runs on the CPU.
    #[test]
    fn text_functions_on_the_device_are_the_cpus() {
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        // The classes run where the join program is the host's Rust: the CPU device, bound here on any machine.
        let _host = rerail_accel::gpu::shared::on_host();
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        let mut x = 7u64;
        let mut next = |m: u64| {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (x >> 33) % m
        };
        let parts = ["foo", "Bar", "SRC", "src/lib", "a.b", "_", ".ts", "αβ", "x9", "TODO", "a_b", "/", "é", " ", " _ "];
        db.execute_batch("CREATE TEMP TABLE n (c0, c1); CREATE TEMP TABLE m (c0); CREATE TEMP TABLE a (c0, c1);").unwrap();
        for k in 0..2000 {
            let len = 1 + next(if k % 50 == 0 { 30 } else { 6 });
            let name: String = (0..len).map(|_| parts[next(parts.len() as u64) as usize]).collect();
            db.execute("INSERT INTO n VALUES (?1, ?2)", rusqlite::params![if k == 7 { String::new() } else { name }, k]).unwrap();
        }
        // Long names, for each of the store hash's paths on the device (past 16, 128 and 256 bytes: decision 0666).
        for (k, parts_n) in [(2000, 40), (2001, 60), (2002, 90), (2003, 140), (2004, 200)] {
            let name: String = (0..parts_n).map(|_| parts[next(parts.len() as u64) as usize]).collect();
            db.execute("INSERT INTO n VALUES (?1, ?2)", rusqlite::params![name, k]).unwrap();
        }
        for k in 0..80 {
            let len = 1 + next(3);
            let name: String = (0..len).map(|_| parts[next(5) as usize]).collect();
            db.execute("INSERT INTO m VALUES (?1)", rusqlite::params![name]).unwrap();
            db.execute("INSERT INTO a VALUES (?1, ?2)", rusqlite::params![name.to_ascii_uppercase(), k]).unwrap();
        }
        let n = format!("t:x:{}:{}:si", hex("temp.n"), hex("c0, c1"));
        let m = format!("t:x:{}:{}:s", hex("temp.m"), hex("c0"));
        let a = format!("t:x:{}:{}:si", hex("temp.a"), hex("c0, c1"));
        let sym = |t: &str| format!("x:{}", hex(t));
        let rules = [
            format!("pos {n} v0 v1\nlt v1 i:800\nfunc sql_lower v2 v0\nhead v2 v1"),
            format!("pos {n} v0 v1\nfunc sql_upper v2 v0\ntest prefix v2 {} 1\nhead v0 v1", sym("SRC")),
            format!("pos {n} v0 v1\nfunc head v2 v0\nhead v2 v1"),
            format!("pos {n} v0 v1\nfunc dir v2 v0\nhead v2 v1"),
            format!("pos {n} v0 v1\nfunc rr_substr v2 v0 i:1 i:4\nhead v2 v1"),
            format!("pos {n} v0 v1\nlt v1 i:40\nfunc slice v2 v0 i:-3 v1\nhead v2 v1"),
            format!("pos {n} v0 v1\nfunc sql_substr v2 v0 i:-2 i:5\nhead v2 v1"),
            format!("pos {n} v0 v1\nlt v1 i:500\nfunc rr_sub v3 i:250 v1\nfunc rr_to_string v2 v3\nhead v2 v1"),
            format!("pos {n} v0 v1\nfunc sql_replace v2 v0 {} {}\nhead v2 v1", sym("_"), sym("--")),
            // Chained: a range of a name, made upper, its characters counted.
            format!("pos {n} v0 v1\nfunc rr_substr v2 v0 i:0 i:6\nfunc sql_upper v3 v2\nfunc rr_strlen v4 v3\nlt v4 i:5\nhead v3 v1"),
            // Compared with another relation's symbols, and ordered against a constant.
            format!("pos {m} v0\npos {n} v1 v2\nfunc head v3 v1\neq v3 v0\nhead v1 v2"),
            format!("pos {n} v0 v1\nfunc dir v2 v0\nfunc str_cmp v3 v2 {}\nlt i:0 v3\nhead v0 v1", sym("src")),
            // Regex replacements: leftmost first, anchored, multibyte classes.
            format!("pos {n} v0 v1\nfunc replace_all v2 v0 {} {}\nhead v2 v1", sym("_+|\\.ts$"), sym("-")),
            format!("pos {n} v0 v1\nfunc replace_all v2 v0 {} {}\nhead v2 v1", sym("^[A-Za-z]+|[0-9]"), sym("#")),
            // Matches past a chunk of 32 bytes (long names, long runs), their ends and starts found across chunks.
            format!("pos {n} v0 v1\nfunc replace_all v2 v0 {} {}\nhead v2 v1", sym("[A-Za-z_./αβ]{3,}"), sym("~")),
            format!("pos {n} v0 v1\nlt v1 i:900\nfunc rx_replace v2 v0 {} {}\nfunc rr_strlen v3 v2\nhead v2 v3", sym("[αβé]+"), sym("<u>")),
            // Unicode's lower of ASCII names.
            format!("pos {a} v0 v1\nfunc lower v2 v0\nhead v2 v1"),
            // NFKC of ASCII names: each its own; and as an atom's key, as `@nfkc(t) = "x"` compares.
            format!("pos {a} v0 v1\nfunc nfkc v2 v0\nhead v2 v1"),
            // A name less a prefix and a suffix, no row where it has not both; a dotted name less its last parts.
            format!("pos {n} v0 v1\nfunc str_between v2 v0 {} {}\nhead v2 v1", sym("a"), sym("b")),
            format!("pos {n} v0 v1\nfunc str_between v2 v0 {} {}\nhead v2 v1", sym("foo"), sym("x9")),
            format!("pos {n} v0 v1\nfunc pkg_up v2 v0 i:1\nhead v2 v1"),
            format!("pos {n} v0 v1\nlt v1 i:6\nfunc pkg_up v2 v0 v1\nhead v2 v1"),
            // A cat of a made text compared with a bound name; a head's cat of a made text.
            format!("pos {n} v0 v1\nfunc dir v2 v0\nfunc str_concat v0 v2 {}\nhead v0 v1", sym("/lib")),
            format!("pos {n} v0 v1\nlt v1 i:300\nfunc head v2 v0\nhead cat:v2:v0 v1"),
            // A text function's value compared with a bound slot, not bound: another relation's symbol, and (as
            // `literal_key` does) a made text, the function's text made of it.
            format!("pos {m} v0\npos {n} v1 v2\nfunc str_concat v3 {} v1\nfunc str_between v0 v3 {} {}\nhead v1 v2", sym("<"), sym("<"), sym("")),
            format!("pos {n} v0 v1\nfunc dir v2 v0\nfunc str_concat v3 {} v2\nfunc str_concat v4 v3 {}\nfunc str_between v2 v4 {} {}\nhead v4 v1", sym("("), sym(",)"), sym("("), sym(",)")),
            // A regex's capture groups (decision 0688), as `match("(?<d>…)", s)` lowers them: a path's directory and
            // its first part's rest (the C includes' splits), a lazy repeat before a greedy one, a group in a repeat
            // (its last part), a group of a multi-byte class; no row where the regex does not match or the group
            // took no part. One made into a cat after it.
            format!("pos {n} v0 v1\nfunc rx_group v2 v0 {} {}\nhead v2 v1", sym("^(?:(?<d>.*)/[^/]*)$"), sym("d")),
            format!("pos {n} v0 v1\nfunc rx_group v2 v0 {} {}\nhead v2 v1", sym("^(?:(?<fw>[^/]+)/(?<rest>.+))$"), sym("rest")),
            format!("pos {n} v0 v1\nfunc rx_group v2 v0 {} {}\nhead v2 v1", sym("^(?:(?<a>[a-z]*?)(?<b>[a-z_]*)\\..*)$"), sym("b")),
            format!("pos {n} v0 v1\nfunc rx_group v2 v0 {} {}\nhead v2 v1", sym("^(?:(?:(?<p>[A-Za-z]+)_)+.*)$"), sym("p")),
            format!("pos {n} v0 v1\nfunc rx_group v2 v0 {} {}\nhead v2 v1", sym("^(?:(?<u>x9)|(?<g>[αβé]+).*)$"), sym("g")),
            format!("pos {n} v0 v1\nfunc rx_group v2 v0 {} {}\nfunc str_concat v3 v2 {}\nhead v3 v1", sym("^(?:(?<d>.*)/[^/]*)$"), sym("d"), sym("/x.h")),
            // `str_between` of made texts, as a cat compared with a bound text inverts to (`n = str_between(c,
            // cat(l, "/"), "")`): a prefix that is a cat of a name, of a constant, a text function's value; a suffix
            // that is a cat.
            format!("pos {m} v0\npos {n} v1 v2\nfunc str_concat v3 v0 {}\nfunc str_between v4 v1 v3 {}\nhead v4 v2", sym("/"), sym("")),
            // A cat as `str_between`'s suffix, its value compared with a bound name (not bound): made into a slot of
            // its own, then compared as texts (`inventory`'s rules on `all`).
            format!("pos {m} v0\npos {n} v1 v2\nfunc str_concat v3 v1 {}\nfunc str_between v0 v1 {} v3\nhead v1 v2", sym("x9"), sym("")),
            format!("pos {m} v0\npos {n} v1 v2\nfunc head v4 v1\nfunc str_concat v3 v4 {}\nfunc str_between v0 v1 {} v3\nhead v1 v2", sym("/"), sym("")),
            format!("pos {m} v0\npos {n} v1 v2\ncat v3 v0 {}\nfunc str_between v4 v1 v3 {}\nhead v4 v2", sym("b"), sym("")),
            format!("pos {n} v0 v1\nfunc head v2 v0\nfunc str_between v3 v0 v2 {}\nhead v3 v1", sym("")),
            format!("pos {m} v0\npos {n} v1 v2\nfunc str_concat v3 {} v0\nfunc str_between v4 v1 {} v3\nhead v4 v2", sym("_"), sym("")),
            // SQL's `instr` (in characters from 1, 0 where it is not; of a made text too), `length`, an ASCII lower,
            // and its trims: of spaces, and of a set of characters at both ends, the start, the end.
            format!("pos {n} v0 v1\nfunc sql_instr v2 v0 {}\nhead v0 v2", sym("b")),
            format!("pos {n} v0 v1\nfunc sql_instr v2 v0 {}\nlt i:0 v2\nhead v0 v1", sym("x9")),
            format!("pos {n} v0 v1\nfunc sql_lower v3 v0\nfunc sql_instr v2 v3 {}\nhead v0 v2", sym("src")),
            format!("pos {n} v0 v1\nfunc sql_length v2 v0\nhead v0 v2"),
            format!("pos {n} v0 v1\nfunc ascii_lower v2 v0\nhead v2 v1"),
            format!("pos {n} v0 v1\nfunc sql_trim v2 v0\nhead v2 v1"),
            format!("pos {n} v0 v1\nfunc sql_ltrim v2 v0\nhead v2 v1"),
            format!("pos {n} v0 v1\nfunc sql_trim2 v2 v0 {}\nhead v2 v1", sym("_. ")),
            format!("pos {n} v0 v1\nfunc sql_ltrim2 v2 v0 {}\nhead v2 v1", sym("fo")),
            format!("pos {n} v0 v1\nfunc sql_rtrim2 v2 v0 {}\nhead v2 v1", sym("9x/")),
            // `rx_extract`: a group by its number, 0 the whole match; no row where the regex does not match.
            format!("pos {n} v0 v1\nfunc rx_extract v2 v0 {} i:0\nhead v2 v1", sym("^[^.]+")),
            format!("pos {n} v0 v1\nfunc rx_extract v2 v0 {} i:1\nhead v2 v1", sym("^_?\\s*([^\\s(]+)")),
            // Two texts joined by a separator, an empty one left out (the empty name, a made empty `head`): names and
            // constants, a made part (a dotted name less its last part, a name's head), and a join of a join, as
            // `@join_nonempty(".", prefix, rest, item)` folds.
            format!("pos {n} v0 v1\nfunc join_nonempty v2 {} v0 {}\nhead v2 v1", sym("."), sym("x")),
            format!("pos {n} v0 v1\nfunc join_nonempty v2 {} {} v0\nhead v2 v1", sym("::"), sym("")),
            format!("pos {n} v0 v1\nfunc pkg_up v2 v0 i:1\nfunc join_nonempty v3 {} v2 v0\nhead v3 v1", sym(".")),
            format!("pos {n} v0 v1\nfunc head v2 v0\nfunc pkg_up v3 v0 i:1\nfunc join_nonempty v4 {} v3 v2\nfunc join_nonempty v5 {} v4 {}\nhead v5 v1", sym("."), sym("."), sym("y")),
            // A first atom keyed by a constant (read by the program's reader, as a view's is), its number made a text;
            // a name ordered against a constant (`str_cmp`), and found in one (`instr` of a name).
            format!("pos {n} {} v1\nfunc rr_to_string v2 v1\nhead v2 v1", sym("foo")),
            format!("pos {n} v0 v1\nfunc str_cmp v2 v0 {}\nlt i:0 v2\nhead v0 v1", sym("foo")),
        ];
        // A trim of characters past ASCII is the host's (its characters, not its bytes).
        let lowered = [format!("pos {n} v0 v1\nfunc lower v2 v0\nhead v2 v1"), format!("pos {n} v0 v1\nfunc nfkc v2 v0\nhead v2 v1"), format!("pos {n} v0 v1\nfunc sql_trim2 v2 v0 {}\nhead v2 v1", sym("é"))];
        // A made text as one of an atom's keys (as `ann_private` looks a name up): the names already lower case, and
        // a range of a name that is a name. Its value is the atom the text is, found by the store's hash in the atoms
        // directory (`ROW_FIND`, decision 0666), and the row is dropped at the function where none is, as the CPU drops
        // it (`PROBE_OUT`): every step's count agrees.
        let keyed = [
            format!("pos {n} v0 v1\nfunc sql_lower v2 v0\npos {n} v2 v1\nhead v0 v1"),
            format!("pos {a} v0 v1\nfunc nfkc v2 v0\npos {a} v2 v1\nhead v0 v1"),
            // Every name found (the empty one too), of every length.
            format!("pos {n} v0 v1\nfunc str_concat v2 v0 {}\npos {n} v2 v1\nhead v0 v1", sym("")),
            format!("pos {n} v0 v1\nlt v1 i:900\nfunc rr_substr v2 v0 i:0 i:4\nfunc str_concat v3 v2 {}\npos {n} v3 v1\nhead v2 v1", sym("")),
            // A capture group as an atom's key (`c_inc_found`'s `dir_entry(dd, bb, 0)`): the whole name, and a first
            // part that may be a name.
            format!("pos {n} v0 v1\nfunc rx_group v2 v0 {} {}\npos {n} v2 v1\nhead v0 v1", sym("^(?:(?<h>.*))$"), sym("h")),
            format!("pos {n} v0 v1\nfunc rx_group v2 v0 {} {}\npos {n} v2 v3\nhead v0 v3", sym("^(?:(?<h>foo|Bar|SRC|x9).*)$"), sym("h")),
            // A made text the head reads too (an arena text) as an atom's only key: the atom it is found by its own
            // stage (`find_stage`), then probed by value; no row where the text is no atom.
            format!("pos {n} v0 v1\nfunc sql_lower v2 v0\npos {m} v2\nhead v2 v1"),
            format!("pos {n} v0 v1\nlt v1 i:900\nfunc rr_substr v2 v0 i:0 i:3\npos {m} v2\nhead v2 v1"),
        ];
        // Each case on the device by its runs' classes where they fit (`on`), beside the program (`check`: the classes'
        // texts held to the arena's by their bytes), by the program alone (`off`), then on the CPU. The device first: a
        // text the host makes (a lower past ASCII) is kept for the runs after it (the rolling cache), so only the
        // first run is refused.
        let (mut made_by_classes, mut views_by_classes, mut cmps_by_classes) = (0, 0, 0);
        for (case, rules, on_device) in [("arena", &rules[..], true), ("past ASCII", &lowered[..], false), ("made keys", &keyed[..], true)] {
            let mut got = Vec::new();
            for (device, classes) in [(true, Some("on")), (true, Some("check")), (true, Some("off")), (false, None)] {
                let _switch = classes.filter(|&c| c != "on").map(|c| {
                    use crate::code_rule_dsl::logic::profile;
                    let mut now = (*profile::bound::<profile::Switches>().0).clone();
                    now.push(("RERAIL_JOIN_CLASSES".to_owned(), c.to_owned()));
                    profile::bind(profile::Switches(std::sync::Arc::new(now)))
                });
                db.execute_batch("DROP TABLE IF EXISTS temp.h0; CREATE TEMP TABLE h0 (c0, c1);").unwrap();
                let mut spec = vec!["name dev_fn".to_owned()];
                if device {
                    spec.push("device".into());
                }
                spec.push("rel h0 si empty".into());
                spec.extend(rules.iter().map(|r| format!("seed 0 {}", hex(r))));
                super::super::open(&db, &spec.join("\n")).unwrap();
                super::super::run(&db, "dev_fn", 0).unwrap();
                let report = super::take_report();
                if device {
                    let r = report.as_ref().expect("a device report");
                    if on_device || classes == Some("on") {
                        assert_eq!(r.refused.is_none(), on_device, "{case} classes {classes:?}: {r:?}");
                    }
                    if classes == Some("on") {
                        made_by_classes += r.class_made_texts;
                        views_by_classes += r.class_views;
                        cmps_by_classes += r.class_text_cmps;
                    }
                    // The first device run makes the case's texts (`made`); the later ones find them among the atoms
                    // on the device (decision 0735). The program's arena grows in place where it makes them (`off`).
                    if case == "arena" && classes == Some("on") {
                        assert!(r.made > 2000, "{case}: texts made: {r:?}");
                    }
                    if case == "arena" && classes == Some("off") {
                        assert!(r.arena_reruns == 0 && r.remaps >= 1, "{case}: texts made in an arena that grew in place: {r:?}");
                        // Symbols' texts read in place through the atoms directory (decision 0478 step 2e): no names
                        // uploaded, no per-symbol table made.
                        assert_eq!(r.per_symbol, 0, "{case}: symbols read in place: {r:?}");
                    }
                }
                let counts = super::super::step_counts(&db, "dev_fn").unwrap();
                let masks = (super::super::step_ranged(&db, "dev_fn").unwrap(), super::super::unwalked_steps(&db, "dev_fn").unwrap());
                super::super::close(&db, "dev_fn").unwrap();
                let mut rows: Vec<(String, i64)> = db
                    .prepare("SELECT sym_text(c0), c1 FROM temp.h0")
                    .unwrap()
                    .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
                    .unwrap()
                    .map(Result::unwrap)
                    .collect();
                rows.sort_unstable();
                got.push((rows, counts, masks));
            }
            let cpu = &got[3];
            assert!(cpu.0.len() > 100, "{case}: {} rows", cpu.0.len());
            for (who, g) in [("classes", &got[0]), ("checked", &got[1]), ("the program", &got[2])] {
                assert_eq!(g.0, cpu.0, "{case}, {who}: the device's text functions are the CPU's");
                // The device's counts per step are the CPU's, but where the CPU read an atom as a range (`counts_agree`).
                if let Err(e) = counts_agree(&cpu.1, &g.1, &cpu.2.0, &cpu.2.1) {
                    panic!("{case}, {who}: the device's counts per step are the CPU's: {e}");
                }
            }
            if on_device {
                assert_eq!(got[0].1, got[2].1, "{case}: the classes' counts per step are the program's");
            }
        }
        assert!(made_by_classes > 0, "texts made by the classes' parts");
        assert!(views_by_classes > 0, "a first atom keyed by a constant read by the program's reader");
        assert!(cmps_by_classes > 0, "names ordered and found by the classes' parts");
    }

    /// The join lab's design, §4: on the CPU device a run whose stages are a built class's parts runs by its class job,
    /// not the program's stages (`Run::by_class`, `Batch::class_item`): its rows and its steps' counts are the CPU's, and the
    /// program's (the classes off). The shape is `public_candidate`'s (s-3b1dfa1126dc106e): a scan, a name's length,
    /// two joins, an anti-join, a join by a constant, an anti-join, and a name's first character tested.
    #[test]
    fn a_run_by_its_shapes_class_is_the_cpus_and_the_programs() {
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        // The classes run where the join program is the host's Rust: the CPU device, bound here on any machine.
        let _host = rerail_accel::gpu::shared::on_host();
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        let mut x = 11u64;
        let mut next = |m: u64| {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (x >> 33) % m
        };
        let names = ["_init", "get", "set", "_x", "Foo", "bar", "αβ", "__eq", "run", "é", "a_b", "Bar"];
        db.execute_batch("CREATE TEMP TABLE h (c0, c1, c2); CREATE TEMP TABLE d (c0, c1, c2, c3, c4); CREATE TEMP TABLE k (c0, c1); CREATE TEMP TABLE p (c0); CREATE TEMP TABLE e (c0);").unwrap();
        let name = |i: u64| -> String { if i % 17 == 0 { format!("{}{}", names[(i % 12) as usize], names[((i / 12) % 12) as usize]) } else { names[(i % 12) as usize].to_owned() } };
        for k in 0..600u64 {
            db.execute("INSERT INTO h VALUES (?1, ?2, ?3)", rusqlite::params![k as i64, next(40) as i64, name(next(200))]).unwrap();
        }
        for k in 0..400u64 {
            let kind = if next(3) == 0 { "field" } else { "method" };
            db.execute("INSERT INTO d VALUES (?1, ?2, ?3, ?4, ?5)", rusqlite::params![(k % 120) as i64, next(13) as i64, name(next(200)), kind, next(4) as i64]).unwrap();
        }
        for k in 0..300u64 {
            db.execute("INSERT INTO k VALUES (?1, ?2)", rusqlite::params![next(120) as i64, name(k)]).unwrap();
        }
        for k in 0..20i64 {
            db.execute("INSERT INTO p VALUES (?1)", rusqlite::params![k * 5]).unwrap();
        }
        for n in ["run", "Foo"] {
            db.execute("INSERT INTO e VALUES (?1)", rusqlite::params![n]).unwrap();
        }
        let h = format!("t:x:{}:{}:iis", hex("temp.h"), hex("c0, c1, c2"));
        let d = format!("t:x:{}:{}:iissi", hex("temp.d"), hex("c0, c1, c2, c3, c4"));
        let k = format!("t:x:{}:{}:is", hex("temp.k"), hex("c0, c1"));
        let p = format!("t:x:{}:{}:i", hex("temp.p"), hex("c0"));
        let e = format!("t:x:{}:{}:s", hex("temp.e"), hex("c0"));
        let sym = |t: &str| format!("x:{}", hex(t));
        let rule = format!(
            "pos {h} v0 v1 v2\nfunc rr_strlen v3 v2\npos {d} v1 _ v4 _ v5\npos {k} v6 v4\nneg {p} v6\npos {d} v6 _ v7 {} v5\nneg {e} v7\nfunc rr_substr v8 v7 i:0 i:1\nne v8 {}\nhead v0 v7 v6 v3",
            sym("method"),
            sym("_")
        );
        let mut got = Vec::new();
        // The walk; the device's class; the program; setfix's class held to the walk at each call (`None, None`).
        for (device, classes) in [(false, None), (true, Some(true)), (true, Some(false)), (false, Some(false))] {
            super::super::set_class_mode(if !device && classes.is_some() { 3 } else { 0 });
            super::super::take_class_checks();
            // The classes off in this test's runs alone (its context's switch, `RERAIL_JOIN_CLASSES`).
            let _off = (classes == Some(false)).then(|| {
                use crate::code_rule_dsl::logic::profile;
                let mut now = (*profile::bound::<profile::Switches>().0).clone();
                now.push(("RERAIL_JOIN_CLASSES".to_owned(), "off".to_owned()));
                profile::bind(profile::Switches(std::sync::Arc::new(now)))
            });
            db.execute_batch("DROP TABLE IF EXISTS temp.h0; CREATE TEMP TABLE h0 (c0, c1, c2, c3);").unwrap();
            let mut spec = vec!["name dev_class".to_owned()];
            if device {
                spec.push("device".into());
            }
            spec.push("rel h0 isii empty".into());
            spec.push(format!("seed 0 {}", hex(&rule)));
            super::super::open(&db, &spec.join("\n")).unwrap();
            super::super::run(&db, "dev_class", 0).unwrap();
            let report = super::take_report();
            if device {
                let r = report.as_ref().expect("a device report");
                assert!(r.refused.is_none(), "classes {classes:?}: {r:?}");
                assert_eq!(r.classed > 0, classes == Some(true), "classes {classes:?}: the run by its class: {r:?}");
            }
            if !device && classes.is_some() {
                let checked = super::super::take_class_checks();
                assert!(checked.iter().any(|c| c.split(',').any(|p| p == "SubText")), "setfix's class of a substring, held to the walk: {checked:?}");
                super::super::set_class_mode(0);
            }
            let counts = super::super::step_counts(&db, "dev_class").unwrap();
            let ranged = super::super::step_ranged(&db, "dev_class").unwrap();
            super::super::close(&db, "dev_class").unwrap();
            let mut rows: Vec<(i64, String, i64, i64)> = db
                .prepare("SELECT c0, sym_text(c1), c2, c3 FROM temp.h0")
                .unwrap()
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
                .unwrap()
                .map(Result::unwrap)
                .collect();
            rows.sort_unstable();
            got.push((rows, counts, ranged));
        }
        assert!(got[0].0.len() > 100, "{} rows", got[0].0.len());
        assert!(got[0].0.iter().all(|r| !r.1.starts_with('_')), "a name's first character tested");
        assert_eq!(got[1].0, got[0].0, "the class's rows are the CPU's");
        assert_eq!(got[2].0, got[0].0, "the program's rows are the CPU's");
        assert_eq!(got[3].0, got[0].0, "setfix's class's rows are the walk's");
        assert_eq!(got[3].1, got[0].1, "setfix's class's counts are the walk's");
        for (who, g) in [("the class's", &got[1]), ("the program's", &got[2])] {
            if let Err(e) = counts_agree(&g.1, &got[0].1, &g.2, &[]) {
                panic!("{who} counts per step are the CPU's: {e}");
            }
        }
    }

    /// The text parts at both sites (the "Drop-in Join Classes" design, step 4): a cat held where it is only compared
    /// (`Pass`, `TextOp`), made (`MadeText`: a cat, `str_concat`, a function's text), tested after it is made
    /// (`TextIs`; a `SubText`'s: `a_run_by_its_shapes_class_is_the_cpus_and_the_programs`), a symbol's length (`TextLen`), two names' order (`TextCmp`), a symbol's test
    /// (`TextTest`). Each rule's rows are SQL's (where SQL has the function) and the walk's: by the device's class
    /// (its shape setfix's too), by setfix's class, and by setfix's class held to the walk at each call.
    #[test]
    fn a_text_rules_classes_are_the_cpus_sqls_and_the_programs() {
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        let _host = rerail_accel::gpu::shared::on_host();
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        let mut x = 0x7e47_u64;
        let mut next = |m: u64| {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (x >> 33) % m
        };
        let names = ["_init", "get", "set", "_x", "Foo", "bar", "αβ", "__eq", "run", "é", "a_b", "Bar", "gets", "ab"];
        db.execute_batch("CREATE TEMP TABLE w (c0, c1, c2);").unwrap();
        for k in 0..500u64 {
            let (a, b) = (names[next(names.len() as u64) as usize], names[next(names.len() as u64) as usize]);
            db.execute("INSERT INTO w VALUES (?1, ?2, ?3)", rusqlite::params![k as i64, a, b]).unwrap();
        }
        let w = format!("t:x:{}:{}:iss", hex("temp.w"), hex("c0, c1, c2"));
        let sym = |t: &str| format!("x:{}", hex(t));
        // Each rule, its head's types, the parts its class has (named as the device's), and its rows as SQL makes them
        // (`c0, c1`, the second a text where the head's is), none where SQL has no such function.
        let rules: Vec<(String, &str, &str, Option<&str>)> = vec![
            (format!("pos {w} v0 v1 v2\nfunc str_concat v3 v1 v2\nne v3 {}\nhead v0 v1", sym("getset")), "is", "Pass", Some("SELECT c0, c1 FROM w WHERE c1 || c2 != 'getset'")),
            (format!("pos {w} v0 v1 v2\nfunc str_concat v3 v1 {}\nhead v0 v3", sym("_x")), "is", "MadeText", Some("SELECT c0, c1 || '_x' FROM w")),
            (format!("pos {w} v0 v1 v2\ncat v3 v1 v2\nhead v0 v3"), "is", "MadeText", Some("SELECT c0, c1 || '.' || c2 FROM w")),
            (format!("pos {w} v0 v1 v2\nfunc rr_strlen v3 v1\nhead v0 v3"), "ii", "TextLen", Some("SELECT c0, length(c1) FROM w")),
            (format!("pos {w} v0 v1 v2\nfunc str_cmp v3 v1 v2\nhead v0 v3"), "ii", "TextCmp", None),
            (format!("pos {w} v0 v1 v2\nfunc sql_replace v3 v1 {} {}\nhead v0 v3", sym("a"), sym("b")), "is", "MadeText", Some("SELECT c0, replace(c1, 'a', 'b') FROM w")),
            (
                format!("pos {w} v0 v1 v2\nfunc sql_replace v3 v1 {} {}\nfunc sql_replace v2 v3 {} {}\nhead v0 v1", sym("_"), sym(""), sym("a"), sym("b")),
                "is",
                "TextIs",
                Some("SELECT c0, c1 FROM w WHERE replace(replace(c1, '_', ''), 'a', 'b') = c2"),
            ),
            (format!("pos {w} v0 v1 v2\nfunc replace_all v3 v1 {} {}\nhead v0 v3", sym("[ae]"), sym("-")), "is", "MadeText", None),
            (format!("pos {w} v0 v1 v2\ntest prefix v1 {} 1\nhead v0 v1", sym("_")), "is", "TextTest", Some("SELECT c0, c1 FROM w WHERE substr(c1, 1, 1) = '_'")),
            (format!("pos {w} v0 v1 v2\nfunc str_concat v3 v1 v2\ntest prefix v3 {} 1\nhead v0 v1", sym("ge")), "is", "TextOp", Some("SELECT c0, c1 FROM w WHERE substr(c1 || c2, 1, 2) = 'ge'")),
            (format!("pos {w} v0 v1 v2\nfunc zero_pad v3 v0 i:4\nhead v0 v3"), "is", "MadeText", Some("SELECT c0, printf('%04d', c0) FROM w")),
        ];
        for (k, (rule, types, part, sql)) in rules.iter().enumerate() {
            let mut got = Vec::new();
            // The walk; the device by its class (its shape setfix's); setfix's class; setfix's class held to the walk.
            for (device, mode) in [(false, 1u8), (true, 1), (false, 2), (false, 3)] {
                super::super::set_class_mode(mode);
                super::super::take_class_checks();
                let _ = super::take_shapes();
                db.execute_batch("DROP TABLE IF EXISTS temp.h0; CREATE TEMP TABLE h0 (c0, c1);").unwrap();
                let mut spec = vec!["name text_class".to_owned()];
                if device {
                    spec.push("device".into());
                }
                spec.push(format!("rel h0 {types} empty"));
                spec.push(format!("seed 0 {}", hex(rule)));
                super::super::open(&db, &spec.join("\n")).unwrap();
                super::super::run(&db, "text_class", 0).unwrap();
                let report = super::take_report();
                if device {
                    let r = report.as_ref().expect("a device report");
                    assert!(r.refused.is_none(), "rule {k}: {r:?}");
                    assert!(r.classed > 0, "rule {k}: the run by its class: {r:?}");
                    let shapes = super::take_shapes();
                    assert!(!shapes.is_empty(), "rule {k}: its shape named");
                    for (dev, sf) in shapes {
                        assert_eq!(dev, sf, "rule {k}: the device's shape and setfix's");
                        assert!(dev.as_deref().is_some_and(|d| d.split(',').any(|p| p == *part)), "rule {k}: a {part} part: {dev:?}");
                    }
                }
                if mode == 3 {
                    let checked = super::super::take_class_checks();
                    assert!(checked.iter().any(|c| c.split(',').any(|p| p == *part)), "rule {k}: setfix's class of a {part} part, held to the walk: {checked:?}");
                }
                super::super::close(&db, "text_class").unwrap();
                let text = if types.ends_with('s') { "sym_text(c1)" } else { "CAST(c1 AS TEXT)" };
                let mut rows: Vec<(i64, String)> = db.prepare(&format!("SELECT c0, {text} FROM temp.h0")).unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
                rows.sort_unstable();
                rows.dedup();
                got.push(rows);
            }
            super::super::set_class_mode(0);
            assert!(got[0].len() > 5, "rule {k}: {} rows", got[0].len());
            if let Some(sql) = sql {
                let text = |v: rusqlite::types::Value| match v {
                    rusqlite::types::Value::Integer(n) => n.to_string(),
                    rusqlite::types::Value::Text(t) => t,
                    v => format!("{v:?}"),
                };
                let mut want: Vec<(i64, String)> = db.prepare(sql).unwrap().query_map([], |r| Ok((r.get(0)?, text(r.get(1)?)))).unwrap().map(Result::unwrap).collect();
                want.sort_unstable();
                want.dedup();
                assert_eq!(got[0], want, "rule {k}: the walk's rows are SQL's");
            }
            for (who, g) in [("the device's class", &got[1]), ("setfix's class", &got[2]), ("setfix's class, checked", &got[3])] {
                assert_eq!(*g, got[0], "rule {k}: {who}'s rows are the walk's");
            }
        }
    }

    /// The derived relations' parts (the join lab's design, §4): scans, probes and filters through their stages' row
    /// programs (tests, compares with constants and slots, checked arithmetic bound, passed counts), semi- and
    /// anti-joins. Each rule's rows and its steps' counts are the CPU's by its class, by the program, and with the two
    /// run side by side and held to each other (`RERAIL_JOIN_CLASSES=check`).
    #[test]
    fn the_derived_parts_classes_are_the_cpus_and_the_programs() {
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        // The classes run where the join program is the host's Rust: the CPU device, bound here on any machine.
        let _host = rerail_accel::gpu::shared::on_host();
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        let mut x = 0x0686_u64;
        let mut next = |m: u64| {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((x >> 33) % m) as i64
        };
        db.execute_batch("CREATE TEMP TABLE a (c0, c1); CREATE TEMP TABLE b (c0, c1); CREATE TEMP TABLE c (c0);").unwrap();
        for k in 0..3000i64 {
            db.execute("INSERT INTO a VALUES (?1, ?2)", rusqlite::params![k, next(60)]).unwrap();
        }
        for _ in 0..500 {
            db.execute("INSERT INTO b VALUES (?1, ?2)", rusqlite::params![next(60), next(400)]).unwrap();
        }
        for k in 0..40i64 {
            db.execute("INSERT INTO c VALUES (?1)", rusqlite::params![k * 7]).unwrap();
        }
        let a = format!("t:x:{}:{}:ii", hex("temp.a"), hex("c0, c1"));
        let b = format!("t:x:{}:{}:ii", hex("temp.b"), hex("c0, c1"));
        let c = format!("t:x:{}:{}:i", hex("temp.c"), hex("c0"));
        let rules = [
            // A join, a compare of two slots after it, an anti-join.
            format!("pos {a} v0 v1\npos {b} v1 v2\nlt v2 v0\nneg {c} v2\nhead v0 v2"),
            // Arithmetic bound, compared, then a join.
            format!("pos {a} v0 v1\nfunc rr_add v2 v0 v1\nfunc rr_sub v3 v1 i:3\nlt v3 v0\npos {b} v1 v4\nhead v0 v2 v4"),
            // A semi-join (the probed row's column unread), a compare of two slots after it.
            format!("pos {a} v0 v1\npos {b} v1 _\nlt v1 v0\nhead v0 v1"),
            // Aggregates by a key: a count bound, the least of a column bound (a key of no rows has none).
            format!("pos {b} v0 v1\ncount {a} _ v0 v2\nhead v1 v2"),
            format!("pos {b} v0 v1\nmin {a} _ v0 0 v2\nhead v1 v2"),
        ];
        for (q, rule) in rules.iter().enumerate() {
            let mut got = Vec::new();
            for (device, classes) in [(false, None), (true, Some("on")), (true, Some("check")), (true, Some("off"))] {
                let _switch = classes.filter(|&c| c != "on").map(|c| {
                    use crate::code_rule_dsl::logic::profile;
                    let mut now = (*profile::bound::<profile::Switches>().0).clone();
                    now.push(("RERAIL_JOIN_CLASSES".to_owned(), c.to_owned()));
                    profile::bind(profile::Switches(std::sync::Arc::new(now)))
                });
                db.execute_batch(if q == 1 { "DROP TABLE IF EXISTS temp.h0; CREATE TEMP TABLE h0 (c0, c1, c2);" } else { "DROP TABLE IF EXISTS temp.h0; CREATE TEMP TABLE h0 (c0, c1);" }).unwrap();
                let mut spec = vec!["name dev_derived".to_owned()];
                if device {
                    spec.push("device".into());
                }
                spec.push(format!("rel h0 {} empty", if q == 1 { "iii" } else { "ii" }));
                spec.push(format!("seed 0 {}", hex(rule)));
                super::super::open(&db, &spec.join("\n")).unwrap();
                super::super::run(&db, "dev_derived", 0).unwrap();
                let report = super::take_report();
                if device {
                    let r = report.as_ref().expect("a device report");
                    assert!(r.refused.is_none(), "rule {q} classes {classes:?}: {r:?}");
                    assert_eq!(r.classed > 0, classes == Some("on"), "rule {q} classes {classes:?}: the run by its class: {r:?}");
                    assert_eq!(r.class_checked > 0, classes == Some("check"), "rule {q} classes {classes:?}: the class held to the program: {r:?}");
                }
                let counts = super::super::step_counts(&db, "dev_derived").unwrap();
                let ranged = super::super::step_ranged(&db, "dev_derived").unwrap();
                super::super::close(&db, "dev_derived").unwrap();
                let mut rows: Vec<Vec<i64>> = db
                    .prepare(if q == 1 { "SELECT c0, c1, c2 FROM temp.h0" } else { "SELECT c0, c1, 0 FROM temp.h0" })
                    .unwrap()
                    .query_map([], |r| Ok(vec![r.get(0)?, r.get(1)?, r.get(2)?]))
                    .unwrap()
                    .map(Result::unwrap)
                    .collect();
                rows.sort_unstable();
                got.push((rows, counts, ranged));
            }
            assert!(got[0].0.len() > 20, "rule {q}: {} rows", got[0].0.len());
            let mut wrong = Vec::new();
            // The class's counts per step are the program's, exactly.
            for (who, g) in [("the class's", &got[1]), ("the check's", &got[2])] {
                if g.1 != got[3].1 {
                    wrong.push(format!("{who} counts per step {:?}, the program's {:?}", g.1, got[3].1));
                }
            }
            for (who, g) in [("the class's", &got[1]), ("the check's", &got[2]), ("the program's", &got[3])] {
                if g.0 != got[0].0 {
                    wrong.push(format!("{who} {} rows, the CPU's {}", g.0.len(), got[0].0.len()));
                }
                if let Err(e) = counts_agree(&g.1, &got[0].1, &g.2, &[]) {
                    wrong.push(format!("{who} counts per step: {e}"));
                }
            }
            assert!(wrong.is_empty(), "rule {q}: not the CPU's: {wrong:#?}");
        }
    }

    /// Decision 0325 step 3: a whole view of a source whose rows are in a block (the vtab's `Relation`) is bound
    /// where they lie, nothing uploaded, every source column at its own place; the device's reads of it (its column
    /// statistics, through the generated `clif_rel_get`) are the host's values.
    #[test]
    fn a_sources_rows_in_their_block_are_read_in_place() {
        use crate::code_rule_dsl::facts::vtab::{Relation, Source};
        use crate::code_rule_dsl::logic::device::StatColumn;
        use crate::code_rule_dsl::logic::native::setfix::InRel;
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        let mut x = 0x0325_u64;
        let mut next = |m: u64| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x % m) as i64 };
        // Three columns, past several chunks of the block's relation; the view reads its first two.
        let n = 5_000;
        let mut r = Relation::new(&["a", "b", "c"]);
        for i in 0..n {
            r.push(&[i as i64, next(97) - 40, (next(1 << 20) << 20) | i as i64]);
        }
        let src: std::sync::Arc<dyn Source> = std::sync::Arc::new(r);
        assert!(src.in_block().is_some_and(|b| b.rows as usize == n), "the source's rows are one relation in a block");
        let rel = InRel::over_source(std::sync::Arc::clone(&src), vec![b'i'; 3]);
        let _evaluation_batch = rerail_accel::gpu::launch::LaunchScope::enter();
        let mut batch = crate::code_rule_dsl::transducer::packed::metal_join::Batch::new().expect("the device");
        let mut rep = super::Report::default();
        let (dev, _, place, _) = super::resident(&rel, &[1, 2], &[], crate::code_rule_dsl::transducer::packed::metal_join::JOIN, &mut batch, &mut rep).expect("resident");
        assert_eq!(rep.in_place, 1, "read in place: {rep:?}");
        assert_eq!((dev.rows, dev.cols), (n, 3));
        assert_eq!(place, [0, 1, 2], "each column at its own place");
        // The statistics are evaluations of their own (`column_stats_of`), not the batch's.
        drop(_evaluation_batch);
        let cols = [StatColumn::Rel(&rel, 1), StatColumn::Rel(&rel, 2)];
        let (read, in_place) = super::column_stats(&cols, 8).expect("the device");
        assert_eq!(in_place, 2);
        for (c, got) in [1, 2].into_iter().zip(&read) {
            let values: Vector<i64> = (0..n).map(|i| src.value(i, c)).collect();
            let (host, _) = super::column_stats(&[StatColumn::Values(&values)], 8).expect("the device");
            assert_eq!(*got, host[0], "column {c}");
        }
    }

    /// Decision 0261, with 0478 step 1: the device's column statistics read a relation in its block where it lies,
    /// keeping nothing of it, and are the same as over the values gathered on the host.
    #[test]
    fn column_statistics_read_a_relation_in_its_block_in_place() {
        use crate::code_rule_dsl::logic::device::StatColumn;
        use crate::code_rule_dsl::logic::native::setfix::InRel;
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        let mut x = 0x0223_u64;
        let mut next = |m: u64| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; x % m };
        let n = 6_000;
        let mut rows = rerail_blocks::vector::Vector::with_capacity(2 * n);
        for _ in 0..n {
            let r = next(1000);
            rows.push(3_288_784_809_065_000_000 + (if r < 600 { next(20) } else { next(2_000) }) as i64);
            rows.push(if next(2) == 0 { -(1i64 << 40) } else { 1i64 << 40 } + next(9) as i64);
        }
        let rel = InRel::from_flat(rows.clone(), n, vec![b'i'; 2]);
        assert!(rel.in_block().is_some(), "a flat relation's rows lie in a block");
        let cols = [StatColumn::Rel(&rel, 0), StatColumn::Rel(&rel, 1)];
        // Decision 0478 step 1: a relation in its block is read where it lies, with nothing made resident first.
        let (read, in_place) = super::column_stats(&cols, 16).expect("the device");
        assert_eq!(in_place, 2);
        assert_eq!(std::sync::Arc::strong_count(&rel), 1, "the read keeps no handle to the relation (decision 0478 R1)");
        // The same statistics as the columns' values gathered on the host.
        let (c0, c1): (Vector<i64>, Vector<i64>) = (rows.iter().step_by(2).copied().collect(), rows.iter().skip(1).step_by(2).copied().collect());
        let (of_values, in_place) = super::column_stats(&[StatColumn::Values(&c0), StatColumn::Values(&c1)], 16).expect("the device");
        assert_eq!(in_place, 0);
        assert_eq!(read, of_values);
        assert_eq!(read[1].ndv, 18);
    }

    /// Decision 0221 §4, through the device interface: the device's batch makes the CPU's heavy values.
    #[test]
    fn the_gpu_batch_makes_the_cpu_batch_heavy_values() {
        use crate::code_rule_dsl::logic::plan::table;
        // A skewed key of node-like ids, and a narrow one.
        let mut x = 0x0209_u64;
        let mut next = || { x ^= x << 13; x ^= x >> 7; x ^= x << 17; x };
        let wide: Vector<i64> = (0..20_000).map(|_| { let r = next() % 1000; 3_288_784_809_065_000_000 + (if r < 500 { next() % 30 } else { next() % 3_000 }) as i64 }).collect();
        let narrow: Vector<i64> = (0..3_000).map(|_| (next() % 5) as i64).collect();
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        let gpu = table::heavy_of_values_gpu(&[&wide, &narrow]).expect("the registered device");
        for (col, g) in [&wide, &narrow].into_iter().zip(gpu) {
            let mut counts: rustc_hash::FxHashMap<i64, u64> = rustc_hash::FxHashMap::default();
            for &v in col { *counts.entry(v).or_default() += 1; }
            let cpu = table::HeavyCol::of_counts(counts);
            assert_eq!((g.rows, g.ndv, g.sq, g.cube, g.tail_rows, g.tail_ndv), (cpu.rows, cpu.ndv, cpu.sq, cpu.cube, cpu.tail_rows, cpu.tail_ndv));
            // The same top counts (ties may take other values of the same count).
            let counts_of = |h: &table::HeavyCol| { let mut c: Vector<u64> = h.top.iter().map(|t| t.1 as u64).collect(); c.sort_unstable(); c };
            assert_eq!(counts_of(&g), counts_of(&cpu));
            let fan = |h: &table::HeavyCol| table::heavy_fan(table::PricedCol::new(h, None), &[table::PricedCol::new(h, None); 2]).unwrap();
            assert!((fan(&g) / fan(&cpu) - 1.0).abs() < 1e-6);
        }
    }
    /// The CPU's and the GPU's batch on columns of 1 M and 8 M rows, warm (a measure: `--ignored`).
    #[test]
    #[ignore]
    fn heavy_batches_timed() {
        use crate::code_rule_dsl::logic::plan::table;
        let mut x = 0x0209_u64;
        let mut next = || { x ^= x << 13; x ^= x >> 7; x ^= x << 17; x };
        for n in [1usize << 20, 8 << 20] {
            let col: Vector<i64> = (0..n).map(|_| { let r = next() % 1000; 3_288_784_809_065_000_000 + (if r < 500 { next() % 600 } else { next() % 200_000 }) as i64 }).collect();
            let _ = table::heavy_of_values_gpu(&[&col]);
            let t = std::time::Instant::now();
            let gpu = table::heavy_of_values_gpu(&[&col]).expect("a device");
            let g = t.elapsed().as_secs_f64();
            let t = std::time::Instant::now();
            let mut counts: rustc_hash::FxHashMap<i64, u64> = rustc_hash::FxHashMap::default();
            for &v in &col { *counts.entry(v).or_default() += 1; }
            let cpu = table::HeavyCol::of_counts(counts);
            let c = t.elapsed().as_secs_f64();
            assert_eq!((gpu[0].ndv, gpu[0].sq), (cpu.ndv, cpu.sq));
            eprintln!("heavy batch, {n} rows: GPU {:.1} ms, CPU {:.1} ms", g * 1e3, c * 1e3);
        }
    }

    /// Past the step that binds the head, the device keeps one witness per binding (decision 0277), as the CPU's walk
    /// does (decision 0229): the same rows, and no binding table of every row the rest of the body would make. The
    /// rest: an atom that binds, then semi-joins keyed by its columns, a constant and a slot bound before, and a
    /// negated atom.
    #[test]
    fn past_the_bound_head_the_device_keeps_one_witness() {
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        // The classes run where the join program is the host's Rust: the CPU device, bound here on any machine.
        let _host = rerail_accel::gpu::shared::on_host();
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        let mut x = 23u64;
        let mut next = |m: i64| {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((x >> 33) as i64).rem_euclid(m)
        };
        // Documents `d` with many nodes `n` each (`a(d, n)`), a line per most nodes (`b(n, l)`), a column for some
        // (`c(n, k)`).
        db.execute_batch("CREATE TEMP TABLE dm (c0); CREATE TEMP TABLE a (c0, c1); CREATE TEMP TABLE b (c0, c1); CREATE TEMP TABLE c (c0, c1);").unwrap();
        for d in 0..200 {
            db.execute("INSERT INTO dm VALUES (?1)", [d]).unwrap();
            for k in 0..40 {
                let n = d * 1000 + k;
                db.execute("INSERT INTO a VALUES (?1, ?2)", [d, n]).unwrap();
                if next(4) != 0 {
                    db.execute("INSERT INTO b VALUES (?1, ?2)", [n, next(50)]).unwrap();
                }
                if next(3) == 0 {
                    db.execute("INSERT INTO c VALUES (?1, ?2)", [n, next(3)]).unwrap();
                }
            }
        }
        let src = |t: &str, cols: &str, types: &str| format!("t:x:{}:{}:{types}", hex(&format!("temp.{t}")), hex(cols));
        let (dm, a, b, c) = (src("dm", "c0", "i"), src("a", "c0, c1", "ii"), src("b", "c0, c1", "ii"), src("c", "c0, c1", "ii"));
        let rules = [
            // h0(d) :- dm(d), a(d, n), b(n, _), c(n, _).
            format!("pos {dm} v0\npos {a} v0 v1\npos {b} v1 v2\npos {c} v1 v3\nhead v0"),
            // h0(d) :- dm(d), a(d, n), c(n, 2): a constant key.
            format!("pos {dm} v0\npos {a} v0 v1\npos {c} v1 i:2\nhead v0"),
            // h0(d) :- dm(d), a(d, n), !b(n, _): a negated atom.
            format!("pos {dm} v0\npos {a} v0 v1\nneg {b} v1 _\nhead v0"),
            // h0(d) :- dm(d), a(d, n), b(n, _): one probe.
            format!("pos {dm} v0\npos {a} v0 v1\npos {b} v1 v2\nhead v0"),
            // h0(d) :- dm(d), a(d, n), c(n, _), b(n, _): two probes, the other order.
            format!("pos {dm} v0\npos {a} v0 v1\npos {c} v1 v3\npos {b} v1 v2\nhead v0"),
            // h0(d) :- dm(d), a(d, n), b(n, _), c(n, _), c(n, 2): three probes.
            format!("pos {dm} v0\npos {a} v0 v1\npos {b} v1 v2\npos {c} v1 v3\npos {c} v1 i:2\nhead v0"),
        ];
        // Each on the CPU, then on the device by its class (`on`, its witness the class's `Witness` part, on the CPU
        // device), beside the program (`check`) and by the program alone (`off`).
        let cpu_device = rerail_accel_gpu::gpu::join::device().is_ok_and(|d| d.is_cpu());
        let mut wrong = Vec::new();
        for (case, rule) in rules.iter().enumerate() {
            let mut got = Vec::new();
            for (device, classes) in [(false, None), (true, Some("on")), (true, Some("check")), (true, Some("off"))] {
                let _switch = classes.filter(|&c| c != "on").map(|c| {
                    use crate::code_rule_dsl::logic::profile;
                    let mut now = (*profile::bound::<profile::Switches>().0).clone();
                    now.push(("RERAIL_JOIN_CLASSES".to_owned(), c.to_owned()));
                    profile::bind(profile::Switches(std::sync::Arc::new(now)))
                });
                db.execute_batch("DROP TABLE IF EXISTS temp.h0; CREATE TEMP TABLE h0 (c0);").unwrap();
                let mut spec = vec!["name dev_wit".to_owned()];
                if device {
                    spec.push("device".into());
                }
                spec.push("rel h0 i empty".into());
                spec.push(format!("seed 0 {}", hex(rule)));
                super::super::open(&db, &spec.join("\n")).unwrap();
                super::super::run(&db, "dev_wit", 0).unwrap();
                let report = super::take_report();
                if device {
                    let r = report.as_ref().expect("a device report");
                    assert!(r.refused.is_none(), "{case}: {r:?}");
                    // The documents scanned and those with a witness: never a binding per node (8,000 nodes).
                    assert!(r.bindings <= 400, "{case}: {} bindings, a witness per document", r.bindings);
                    if cpu_device {
                        assert_eq!(r.classed > 0, classes == Some("on"), "{case} classes {classes:?}: the run by its class: {r:?}");
                        assert_eq!(r.class_checked > 0, classes == Some("check"), "{case} classes {classes:?}: the class held to the program: {r:?}");
                    }
                }
                let counts = super::super::step_counts(&db, "dev_wit").unwrap();
                super::super::close(&db, "dev_wit").unwrap();
                let mut rows: Vector<i64> = db.prepare("SELECT c0 FROM temp.h0").unwrap().query_map([], |r| r.get::<_, i64>(0)).unwrap().map(Result::unwrap).collect();
                rows.sort_unstable();
                got.push((rows, counts));
            }
            assert!(!got[0].0.is_empty(), "{case}: rows");
            // Every case's rows, each run's wrong ones listed together (one probe right where two were wrong, 6cfaf9d121).
            for (who, g) in [("by its class", &got[1]), ("beside the program", &got[2]), ("by the program", &got[3])] {
                if got[0].0 != g.0 {
                    wrong.push(format!("{case}: the device's rows {who} are not the CPU's ({} of {}: {:?})", g.0.len(), got[0].0.len(), &g.0[..g.0.len().min(8)]));
                }
            }
            assert_eq!(got[1].1, got[3].1, "{case}: the class's counts per step are the program's");
            assert_eq!(got[2].1, got[3].1, "{case}: the check's counts per step are the program's");
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Decision 0353 steps 4 and 6: a view whose tapes the device does not read is neither made on the device (no view
    /// is made from the tape's answers) nor uploaded: its stratum is refused, named, and runs on the CPU, which reads
    /// its rows where they lie. Nothing of it is encoded into the batch.
    #[test]
    fn a_view_not_read_in_place_refuses_its_stratum() {
        use crate::code_rule_dsl::facts::core;
        use crate::code_rule_dsl::facts::vtab::syntax::{Document, sources};
        use crate::code_rule_dsl::logic::native::setfix::InRel;
        use crate::code_rule_dsl::transducer::packed::metal_join as mj;
        use std::sync::Arc;
        if !mj::available() {
            return;
        }
        // Tapes held in vectors of their own, not where the device reads them: the batch's views are not read in place
        // (decision 0353 step 4d). A parser writes its tape in a slab's room wherever a device reads tapes (0353 row 17,
        // aecc907b1c), so each is a stored tape read from bytes in hand (`from_bytes`), which no room holds.
        let lang = crate::code_rule_dsl::language::dialect_by_label("python").unwrap();
        let grammar = Arc::new(crate::code_rule_dsl::tape::Grammar::new(lang).unwrap());
        let docs: Vec<Document> = ["import os\nx = f(1, y=2)\n", "class C(B):\n    def m(self, a):\n        return a\n"].iter().enumerate().map(|(at, source)| {
            let path = format!("r{at}.py");
            let source = Arc::new(crate::code_rule_dsl::tape::Text::from(*source));
            let parsed = crate::code_rule_dsl::tape::TapeImage::parse(&grammar, &source, &|| false).unwrap().unwrap().primary;
            let image = crate::code_rule_dsl::tape::TapeImage::from_bytes(&parsed.to_bytes().unwrap(), &grammar).unwrap();
            assert!(!image.placed(), "a stored tape in no room");
            let lines = Arc::new(crate::code_rule_dsl::lines::LineTable::new(&source, crate::code_rule_dsl::lines::terminators(lang)));
            let facts = Arc::new(core::from_image(source, &grammar, image, lines).unwrap());
            Document { key: (5 + 2 * at) as u32, core: format!("/w#core:{path}"), digest: core::digest(&facts), path, facts, tape: None, guest: None, module: None, unpackaged: false }
        }).collect();
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let store_path = std::env::temp_dir().join(format!("rerail-refused-view-{}-{nonce}.sqlite", std::process::id()));
        let store = crate::content_store::ContentStore::open(&store_path).unwrap();
        let all = sources(&store, docs).unwrap();
        let src = Arc::clone(&all.iter().find(|(n, s)| *n == "node" && s.python_batch().is_some()).expect("node").1);
        assert!(src.device_view().is_none(), "not read in place, and not made");
        let rel = InRel::over_source(Arc::clone(&src), vec![b'i'; src.columns().len()]);
        let _evaluation = rerail_accel::gpu::launch::LaunchScope::enter();
        let mut batch = mj::Batch::new().expect("the device");
        let mut rep = super::Report::default();
        let Err(why) = super::resident(&rel, &[0, 1], &[], mj::JOIN, &mut batch, &mut rep) else { panic!("a view not read in place has no device form") };
        assert!(why.contains("not read in place") && why.contains("has no device form"), "{why}");
        assert_eq!(rep.in_place, 0, "nothing bound: {rep:?}");
        let _ = std::fs::remove_file(&store_path);
    }

    /// Decision 0353 step 4: a view filtered by constants (`WHERE idx = 0`, `View::eqs`) is read in place whole, its
    /// constants keys its stage adds: probed by a column, its index is over that column and the filtered one, and
    /// nothing of it is uploaded. A stage that checks no keys (a filter's) refuses it: nothing is uploaded (step 6). A
    /// `SELECT 1` view (a gate's: whether rows are there) has no source column for its one column, so it is not read
    /// in place by its columns (it panicked there, the data layer's 50 files on the CPU's join program).
    #[test]
    fn a_filtered_view_is_read_in_place_its_constants_keys() {
        use crate::code_rule_dsl::facts::core::{self, Built};
        use crate::code_rule_dsl::facts::vtab::syntax::{Document, sources};
        use crate::code_rule_dsl::logic::native::setfix::InRel;
        use crate::code_rule_dsl::model::FileInput;
        use crate::code_rule_dsl::transducer::packed::metal_join as mj;
        use std::sync::Arc;
        if !mj::available() || rerail_accel_gpu::gpu::join::device().is_err() {
            return;
        }
        crate::test_languages();
        let texts = ["import os\nx = f(1, y=2)\n", "class C(B):\n    def m(self, a, b):\n        return g(a, b)\n"];
        let docs: Vec<Document> = texts.iter().enumerate().map(|(at, source)| {
            let path = format!("q{at}.py");
            let file = FileInput::new(path.clone(), "python".to_owned(), Arc::new((*source).to_owned().into()), None, None, "core").unwrap();
            let facts = match core::build(&file).unwrap() { Built::Facts(f) => Arc::new(f), Built::Unparsed => panic!("{path}") };
            Document { key: (3 + 2 * at) as u32, core: format!("/w#core:{path}"), digest: core::digest(&facts), path, facts, tape: None, guest: None, module: None, unpackaged: false }
        }).collect();
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let store_path = std::env::temp_dir().join(format!("rerail-filtered-view-{}-{nonce}.sqlite", std::process::id()));
        let store = crate::content_store::ContentStore::open(&store_path).unwrap();
        let all = sources(&store, docs).unwrap();
        // `child(p, c, idx)` of first children (`idx = 0`), its columns read as `(c, p)`: each at its source's place.
        let src = Arc::clone(&all.iter().find(|(n, s)| *n == "child" && s.python_batch().is_some()).expect("child").1);
        let rel = InRel::over_filtered(Arc::clone(&src), rerail_blocks::vector![1, 0], vec![(2, 0)], vec![b'i'; 2]);
        for mode in [mj::JOIN, mj::SEMI, mj::ANTI] {
            let _evaluation = rerail_accel::gpu::launch::LaunchScope::enter();
            let mut batch = mj::Batch::new().expect("the device");
            let mut rep = super::Report::default();
            // Probed by its parent (the view's column 1).
            let (dev, ix, place, consts) = super::resident(&rel, &[0, 1], &[1], mode, &mut batch, &mut rep).expect("resident");
            batch.finish().unwrap();
            assert_eq!(rep.in_place, 1, "{mode}: read in place: {rep:?}");
            assert!(dev.view.is_some() && ix.is_some(), "{mode}: the view, by an index");
            assert_eq!(dev.rows, src.len(), "{mode}: the whole view's rows");
            assert_eq!(place, [1, 0], "{mode}: each column at its source's place");
            assert_eq!(consts, [(2, 0)], "{mode}: its filter, a key the stage adds");
            let d = super::with_consts(mj::Stage::default(), &consts);
            assert_eq!((d.nkeys, d.key_kind[0], d.key_const[0], d.key_rcol[0]), (1, mj::CONST, 0, 2), "{mode}: a constant key");
        }
        // A filter's stage checks no keys: refused, nothing uploaded.
        let _evaluation = rerail_accel::gpu::launch::LaunchScope::enter();
        let mut batch = mj::Batch::new().expect("the device");
        let mut rep = super::Report::default();
        let Err(why) = super::resident(&rel, &[0, 1], &[], mj::FILTER, &mut batch, &mut rep) else { panic!("a filter's filtered view has no device form") };
        assert!(why.contains("filtered by constants"), "{why}");
        // `SELECT 1 FROM child WHERE idx = 0`: its one column reads no source column.
        let gate = InRel::over_filtered(Arc::clone(&src), rerail_blocks::vector![], vec![(2, 0)], vec![b'i']);
        for cols in [&[][..], &[0][..]] {
            let _evaluation = rerail_accel::gpu::launch::LaunchScope::enter();
            let mut batch = mj::Batch::new().expect("the device");
            let mut rep = super::Report::default();
            if let Ok((_, _, place, consts)) = super::resident(&gate, &[0], cols, mj::JOIN, &mut batch, &mut rep) {
                assert!(place.len() == 1 && consts.is_empty(), "{cols:?}: not read by its columns in place: {place:?} {consts:?}");
                batch.finish().unwrap();
            }
        }
        let _ = std::fs::remove_file(&store_path);
    }

    /// Decision 0478 step 3 (R4): a view read in place keeps its indexes in a block of its own, which the view's
    /// source holds (its chunk's life), not in a thread's cache: a stratum on another thread, in another batch, finds
    /// the index the first built, and builds none.
    #[test]
    fn a_views_index_is_in_its_block_for_every_thread() {
        use crate::code_rule_dsl::facts::core::{self, Built};
        use crate::code_rule_dsl::facts::vtab::syntax::{Document, sources};
        use crate::code_rule_dsl::logic::native::setfix::InRel;
        use crate::code_rule_dsl::model::FileInput;
        use crate::code_rule_dsl::transducer::packed::metal_join as mj;
        use std::sync::Arc;
        if !mj::available() {
            return;
        }
        crate::test_languages();
        let texts = ["import os\nx = f(1, y=2)\n", "class C(B):\n    def m(self, a):\n        return a\n"];
        let docs: Vec<Document> = texts.iter().enumerate().map(|(at, source)| {
            let path = format!("v{at}.py");
            let file = FileInput::new(path.clone(), "python".to_owned(), Arc::new((*source).to_owned().into()), None, None, "core").unwrap();
            let facts = match core::build(&file).unwrap() { Built::Facts(f) => Arc::new(f), Built::Unparsed => panic!("{path}") };
            Document { key: (3 + 2 * at) as u32, core: format!("/w#core:{path}"), digest: core::digest(&facts), path, facts, tape: None, guest: None, module: None, unpackaged: false }
        }).collect();
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let store_path = std::env::temp_dir().join(format!("rerail-view-index-{}-{nonce}.sqlite", std::process::id()));
        let store = crate::content_store::ContentStore::open(&store_path).unwrap();
        let all = sources(&store, docs).unwrap();
        let src = Arc::clone(&all.iter().find(|(n, s)| *n == "node" && s.python_batch().is_some()).expect("node").1);
        assert!(src.device_view().is_some(), "read in place");
        let rel = InRel::over_source(Arc::clone(&src), vec![b'i'; src.columns().len()]);
        let probe = |rel: &Arc<InRel>| {
            let _evaluation_batch = rerail_accel::gpu::launch::LaunchScope::enter();
            let mut batch = mj::Batch::new().expect("the device");
            let mut rep = super::Report::default();
            // By its start (column 3): a probe by kind reads the kind lists and builds no index (decision 0706 step 0).
            let (dev, ix, _, _) = super::resident(rel, &[], &[3], mj::JOIN, &mut batch, &mut rep).expect("resident");
            batch.finish().unwrap();
            assert!(dev.view.is_some() && ix.is_some(), "a view read in place, by its index");
            (rep.sorts, rep.sort_hits, rep.in_place)
        };
        assert_eq!(probe(&rel), (1, 0, 1), "the first stratum builds the index");
        let again = Arc::clone(&rel);
        let other = std::thread::spawn(move || probe(&again)).join().unwrap();
        assert_eq!(other, (0, 1, 1), "another thread's stratum finds it in the view's block");
        let _ = std::fs::remove_file(&store_path);
    }

    /// Decision 0353 step 4: a view the device reads in place is the host's rows (`Source::value`), for each view,
    /// over documents with fields, nesting and a broken one; nothing makes its rows. A device whose buffers have no
    /// addresses (OpenCL 1.2's, decision 0440 step C) reads none in place, and is given none.
    #[test]
    fn views_read_on_the_device_are_the_hosts_rows() {
        use crate::code_rule_dsl::facts::core::{self, Built};
        use crate::code_rule_dsl::facts::vtab::syntax::{Document, sources};
        use crate::code_rule_dsl::model::FileInput;
        use crate::code_rule_dsl::transducer::packed::metal_join as mj;
        use std::sync::Arc;
        if !mj::available() {
            return;
        }
        let texts = ["import os\nx = f(1, y=2)\n", "class C(B):\n    def m(self, a, *b):\n        return [a for a in b if a]\n", "def f(a, b:\n    return [a for\n", "", "@d\ndef g():\n    try:\n        pass\n    except E as e:\n        raise\n"];
        let make = || -> Vec<Document> { texts.iter().enumerate().map(|(at, source)| {
            let path = format!("d{at}.py");
            let file = FileInput::new(path.clone(), "python".to_owned(), Arc::new((*source).to_owned().into()), None, None, "core").unwrap();
            let facts = match core::build(&file).unwrap() { Built::Facts(f) => Arc::new(f), Built::Unparsed => panic!("{path}") };
            Document { key: (7 + 3 * at) as u32, core: format!("/w#core:{path}"), digest: core::digest(&facts), path, facts, tape: None, guest: None, module: None, unpackaged: false }
        }).collect() };
        let docs = make();
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let store_path = std::env::temp_dir().join(format!("rerail-chunk-views-{}-{nonce}.sqlite", std::process::id()));
        let store = crate::content_store::ContentStore::open(&store_path).unwrap();
        let all = sources(&store, docs).unwrap();
        rerail_accel_gpu::gpu::join::device().expect("the device");
        let (mut seen, mut in_place) = (0, 0);
        // `line` (`View::Line`, decision 0325 step 3): the view, not a relation of that name. `tape`, `ast_depth` and
        // `node_order` are read in place only (decision 0353 step 6: uploaded from the host before). `doc`'s rows, one a
        // file, read in place too: its key and its path's and module's atoms, in its entry (`view_doc`); and
        // `visit_index`'s, a row a node, its place in the visit order in its entry's `visits` (`view_visit`); and `def_unit`'s,
        // a row a numbered node, its unit climbed to on the tape by its codes' flags in the batch's block (`view_unit`).
        for name in ["node", "child", "field", "core_node", "line", "tape", "ast_depth", "node_order", "doc", "visit_index", "def_unit"] {
            let src = &all.iter().find(|(n, s)| *n == name && s.python_batch().is_some()).unwrap_or_else(|| panic!("{name}")).1;
            let d = src.device_view().unwrap_or_else(|| panic!("{name}: read in place on every device"));
            let (n, k) = (src.len(), src.columns().len());
            assert_eq!(d.rows, n, "{name}");
            assert!(n > 0, "{name}: rows");
            // Every column, and a subset out of order, as a stratum asks for.
            for cols in [(0..k).collect::<Vec<_>>(), vec![k - 1, 0]] {
                seen += 1;
                // The views' reads over the batch's directory, copied out of the view by `rows_copy`, are the same
                // rows; nothing made them.
                let v = d.in_place.clone();
                let view = mj::DevRel::view(k, n, v.clone()).unwrap();
                let out = mj::DevRel::empty(cols.len(), n).unwrap();
                let _evaluation = rerail_accel::gpu::launch::LaunchScope::enter();
                let mut batch = mj::Batch::new().expect("the device");
                let from: Vec<mj::Col> = cols.iter().map(|&c| mj::Col::From(c)).collect();
                batch.copy_rows(mj::Rows::Rel(&view), n, &from, mj::Rows::Rel(&out), 0).unwrap();
                batch.finish().unwrap();
                // A 16z batch's blocks through its cache (0353 step 4b): every read found room.
                assert_eq!(v.cache_failed(), 0, "{name}: the 16z cache had room: {:?}", v.cache_counts());
                for (j, &c) in cols.iter().enumerate() {
                    let host: Vector<i64> = (0..n).map(|r| src.value(r, c)).collect();
                    assert_eq!(out.column(j), &host[..], "{name}: column {c} read in place");
                }
                in_place += 1;
            }
        }
        // Read in place on every device: the views' directory and the blocks it names are references, resolved
        // against the buffers a launch binds (decision 0749).
        assert_eq!((seen, in_place), (22, 22), "node, child, field, core_node, line, tape, ast_depth, node_order, doc, visit_index and def_unit read in place");
        // core.rerail's places (`View::Loc`), over nodes and the spans past them (tokens, the text, lines, end points).
        {
            use crate::code_rule_dsl::facts::vtab::syntax::{Guest, Made, Placement, Projection, shaped};
            // With a guest (decision 0055): its places are its host's lines, through its placement.
            let mut docs = make();
            let text = "y = [2,\n  3]\n";
            let file = FileInput::new("d0.py".to_owned(), "python".to_owned(), Arc::new(text.to_owned().into()), None, None, "core").unwrap();
            let facts = match core::build(&file).unwrap() { Built::Facts(f) => Arc::new(f), Built::Unparsed => panic!("the guest") };
            // At the host's second line (byte 10 of "import os\nx = f(1, y=2)\n"): the guest's two lines are the
            // host's line 2.
            let place = Placement::Copied { delta: 10, within: [10, 24] };
            let guest = Guest { host: 7, file: 7, at: 7 << 32, grammar: "python".to_owned(), role: "program".to_owned(), root: 0, place: place.clone(), in_file: place, made: Made::Host };
            docs.push(Document { key: 100, core: "/w#core:d0.py#guest:python:0".to_owned(), digest: core::digest(&facts), path: "d0.py".to_owned(), facts, tape: None, guest: Some(Arc::new(guest)), module: None, unpackaged: false });
            let core_views = shaped(&store, docs, &Projection::core()).unwrap();
            {
                let view = |name: &str| core_views.iter().find(|(n, _)| *n == name).unwrap().1.clone();
                let (docof, line) = (view("docof"), view("line"));
                // `docof` is a place's file (decision 0431 §4): the guest's is its host's, 7. Its rows are the last
                // document's, past the rows of the batch without it (a view's rows are in its documents' order; its
                // nodes' cells are each batch's own, decision 0724 §9, so not compared across batches).
                let without = shaped(&store, make(), &Projection::core()).unwrap();
                let host = without.iter().find(|(n, _)| *n == "docof").unwrap().1.len();
                let guest: Vector<usize> = (host..docof.len()).collect();
                assert!(!guest.is_empty(), "the guest's places are rows");
                assert!(guest.iter().all(|&r| docof.value(r, 1) == 7), "the guest's places are its host's file's");
                assert!(guest.iter().all(|&r| line.value(r, 1) == 2), "the guest's places are its host's lines");
            }
            // Each document's places read in place (decision 0353 step 4d): the views' reads over the batch's
            // directory, its tapes and core.rerail's lines in the batch's block; a guest's (a copied stretch) through its
            // host's lines and its placement. With the guest and without. On every device (decision 0749).
            let own_views = shaped(&store, make(), &Projection::core()).unwrap();
            // `op` (decision 0353 row 7: its rows were core_rr's): each numbered node's anonymous children, their names
            // in each document's entry (`ViewDoc::names`), read in place as the host reads them, every column and one.
            {
                let src = &own_views.iter().find(|(n, _)| *n == "op").expect("op").1;
                let d = src.device_view();
                assert!(d.is_some(), "op: read in place on every device");
                if let Some(d) = d {
                    let n = src.len();
                    assert!(n > 0, "op: rows");
                    for cols in [vec![0, 1], vec![1]] {
                        let out = mj::DevRel::empty(cols.len(), n).unwrap();
                        let _evaluation_batch = rerail_accel::gpu::launch::LaunchScope::enter();
                        let mut batch = mj::Batch::new().expect("the device");
                        let view = mj::DevRel::view(2, n, d.in_place.clone()).unwrap();
                        let from: Vec<mj::Col> = cols.iter().map(|&c| mj::Col::From(c)).collect();
                        batch.copy_rows(mj::Rows::Rel(&view), n, &from, mj::Rows::Rel(&out), 0).unwrap();
                        batch.finish().unwrap();
                        for (j, &c) in cols.iter().enumerate() {
                            let host: Vector<i64> = (0..n).map(|r| src.value(r, c)).collect();
                            assert_eq!(out.column(j), &host[..], "op: column {c} read in place");
                        }
                    }
                }
            }
            // `text` (decision 0656 step 4) and its line's read (`line_text`, decision 0724 step 3): each node's and
            // position's text's atom, in its entry (`ViewDoc::texts`), as the host interns it.
            for views in [&core_views, &own_views] {
                for name in ["line", "end_line", "col", "docof", "text", "line_text"] {
                    let src = &views.iter().find(|(n, _)| *n == name).unwrap_or_else(|| panic!("{name}")).1;
                    let d = src.device_view().unwrap_or_else(|| panic!("{name}: read in place on every device"));
                    let n = src.len();
                    assert!(n > 0, "{name}: rows");
                    for cols in [vec![0, 1], vec![1]] {
                        let out = mj::DevRel::empty(cols.len(), n).unwrap();
                        let _evaluation_batch = rerail_accel::gpu::launch::LaunchScope::enter();
                        let mut batch = mj::Batch::new().expect("the device");
                        let view = mj::DevRel::view(2, n, d.in_place.clone()).unwrap();
                        let from: Vec<mj::Col> = cols.iter().map(|&c| mj::Col::From(c)).collect();
                        batch.copy_rows(mj::Rows::Rel(&view), n, &from, mj::Rows::Rel(&out), 0).unwrap();
                        batch.finish().unwrap();
                        for (j, &c) in cols.iter().enumerate() {
                            let host: Vector<i64> = (0..n).map(|r| src.value(r, c)).collect();
                            assert_eq!(out.column(j), &host[..], "{name}: column {c} read in place");
                        }
                    }
                }
            }
            // Where the program reads spans (`source`, `src_line`): a line is a type of its own, its reads its own
            // (decision 0724 §3), so each place relation is the view's rows alone, read in place through the views'
            // reads. Copied out and indexed by id on the device, as a stage reads it.
            let projection = |reads: &[&str]| Projection { shape: crate::code_rule_dsl::facts::vtab::syntax::Shape::Core, reads: Some(reads.iter().map(|r| (*r).to_owned()).collect()), ..Projection::core() };
            let span_views = shaped(&store, make(), &projection(&["node", "line", "end_line", "col", "docof", "source", "src_line"])).unwrap();
            let loc_views = shaped(&store, make(), &projection(&["node", "line", "end_line", "col", "docof"])).unwrap();
            for name in ["line", "end_line", "col", "docof"] {
                let src = &span_views.iter().find(|(n, _)| *n == name).unwrap_or_else(|| panic!("{name}")).1;
                let views = loc_views.iter().find(|(n, _)| *n == name).unwrap().1.len();
                let n = src.len();
                assert_eq!(n, views, "{name}: the view's rows alone, no line's");
                let d = src.device_view().unwrap_or_else(|| panic!("{name}: read in place on every device"));
                assert_eq!(d.rows, n, "{name}: the view's rows");
                let (v, home) = (d.in_place.clone(), d.home.clone());
                let placed = mj::DevRel::view_in(home, 2, n, v).unwrap();
                let out = mj::DevRel::empty(2, n).unwrap();
                let _evaluation_batch = rerail_accel::gpu::launch::LaunchScope::enter();
                let mut batch = mj::Batch::new().expect("the device");
                batch.copy_rows(mj::Rows::Rel(&placed), n, &[mj::Col::From(0), mj::Col::From(1)], mj::Rows::Rel(&out), 0).unwrap();
                let index = batch.index(&placed, &[0]).unwrap();
                batch.finish().unwrap();
                assert!(index.built, "{name}: an index by id, built over the view's rows");
                for c in 0..2 {
                    let host: Vec<i64> = (0..n).map(|r| src.value(r, c)).collect();
                    assert_eq!(out.column(c), &host[..], "{name}: column {c}, the view's rows, read in place");
                }
            }
        }
        // The kind-set axes and containment, read whole: the batch's solve, a relation of ids written once where it is
        // computed (decision 0353 step 5), which the device reads where it lies; no view makes it.
        use crate::code_rule_dsl::facts::vtab::syntax::within::{Axis, Mode, Within};
        use crate::code_rule_dsl::facts::nearest::Binding;
        use crate::code_rule_dsl::facts::vtab::Source as _;
        // The engine registers the batch's nearest solve as it loads.
        crate::code_rule_dsl::facts::nearest::install_nearest(crate::code_rule_dsl::typing::file_local::nearest);
        let node = &all.iter().find(|(n, _)| *n == "node").unwrap().1;
        let batch = node.python_batch().expect("the batch");
        let mut kinds: Vector<i64> = (0..node.len()).map(|r| node.value(r, 2)).collect();
        kinds.sort_unstable();
        kinds.dedup();
        let kinds: Vector<i64> = kinds.into_iter().step_by(3).collect();
        // A relation's columns read by a stage where it lies, against the host's values.
        let read_in_place = |name: &str, src: &Within, cols: &[usize]| {
            let n = src.len();
            let ib = src.in_block().unwrap_or_else(|| panic!("{name}: its answer in a block"));
            assert_eq!(ib.rows as usize, n, "{name}");
            let rel = mj::DevRel::in_block(&ib, 2).unwrap();
            let out = mj::DevRel::empty(cols.len(), n).unwrap();
            let _evaluation_batch = rerail_accel::gpu::launch::LaunchScope::enter();
            let mut batch = mj::Batch::new().expect("the device");
            let from: Vec<mj::Col> = cols.iter().map(|&c| mj::Col::From(c)).collect();
            batch.copy_rows(mj::Rows::Rel(&rel), n, &from, mj::Rows::Rel(&out), 0).unwrap();
            batch.finish().unwrap();
            for (j, &c) in cols.iter().enumerate() {
                let host: Vec<i64> = (0..n).map(|r| src.value(r, c)).collect();
                assert_eq!(out.column(j), &host[..], "{name}: column {c} read in place");
            }
        };
        let axes = [
            ("nearest", Within::axis(Arc::clone(&batch), Axis::Nearest, &kinds, Binding::Cpu)),
            ("inside", Within::axis(Arc::clone(&batch), Axis::Inside, &kinds, Binding::Cpu)),
            ("within", Within::new(Arc::clone(&batch), Mode::Tree)),
        ];
        for (name, src) in &axes {
            let n = src.len();
            assert!(n > 0, "{name}: rows");
            assert!(src.device_view().is_none(), "{name}: no view makes it");
            let held = src.in_block().unwrap_or_else(|| panic!("{name}: a relation in its block"));
            assert_eq!(held.rows as usize, n, "{name}");
            let dev = mj::DevRel::in_block(&held, 2).unwrap();
            assert_eq!(dev.rows, n, "{name}: bound where it lies");
            // Each row's ids are its nodes': `n` a member's descendant (an ancestor `a` of it), as the tree says.
            for r in (0..n).step_by(11) {
                let (inner, outer) = (src.value(r, 0), src.value(r, 1));
                let (Some((d0, l0)), Some((d1, l1))) = (batch.node(inner, &mut { crate::code_rule_dsl::facts::vtab::NO_MEMO }), batch.node(outer, &mut { crate::code_rule_dsl::facts::vtab::NO_MEMO })) else { panic!("{name}: row {r}'s ids are nodes") };
                assert_eq!(d0, d1, "{name}: row {r} within one document");
                assert_ne!(l0, l1, "{name}: row {r} strictly below");
            }
            // Its columns read by a stage where the relation lies: the host's values.
            for cols in [vec![0, 1], vec![1]] {
                read_in_place(name, src, &cols);
            }
        }
        // On the device's binding the solve itself is made on the device: the host's rows, in its order, and its runs
        // per looked-up node.
        // Read off the tape (decision 0353 step 4): the profile records no solve sent to the host.
        crate::code_rule_dsl::logic::profile::set(true);
        crate::code_rule_dsl::logic::profile::take_decisions();
        for axis in [Axis::Nearest, Axis::Inside] {
            let host = Within::axis(Arc::clone(&batch), axis, &kinds, Binding::Cpu);
            let dev = Within::axis(Arc::clone(&batch), axis, &kinds, Binding::Metal);
            let n = host.len();
            assert_eq!(dev.len(), n);
            for c in 0..2 {
                let (h, d): (Vector<i64>, Vector<i64>) = ((0..n).map(|r| host.value(r, c)).collect(), (0..n).map(|r| dev.value(r, c)).collect());
                assert_eq!(d, h, "column {c}");
            }
            for r in (0..node.len()).step_by(7) {
                let id = node.value(r, 1);
                assert_eq!(dev.lookup(0, &[id]), host.lookup(0, &[id]), "the rows of {id}");
            }
            assert_eq!(dev.in_block().expect("its relation").rows as usize, n);
            // The device's solve, its answer as ids too: read where it lies.
            read_in_place("the device's solve", &dev, &[0, 1]);
        }
        // `nearest(n, a, S, c)` (Plan A step 2): the device's climb carries its last hop, the member's child that holds
        // `n` and the field that child hangs by (`view_label`): the sweep's words, row for row, and its rows by `n`.
        {
            use crate::code_rule_dsl::facts::vtab::syntax::within::NearestChild;
            let host = NearestChild::new(Arc::clone(&batch), &kinds, Binding::Cpu);
            let dev = NearestChild::new(Arc::clone(&batch), &kinds, Binding::Metal);
            let n = host.len();
            assert!(n > 20, "nearest with the child: {n} rows");
            assert_eq!(dev.len(), n, "nearest with the child: the device's rows");
            assert!(dev.solved_on_device() && !host.solved_on_device(), "nearest with the child: solved on the device's binding there alone");
            for c in 0..4 {
                let (h, d): (Vector<i64>, Vector<i64>) = ((0..n).map(|r| host.value(r, c)).collect(), (0..n).map(|r| dev.value(r, c)).collect());
                assert_eq!(d, h, "nearest with the child: column {c}");
            }
            let fields: std::collections::BTreeSet<i64> = (0..n).map(|r| host.value(r, 3) & 0xffff).collect();
            assert!(fields.len() > 2, "children under several fields and none: {fields:?}");
            for r in 0..node.len() {
                let id = node.value(r, 1);
                assert_eq!(dev.lookup(0, &[id]), host.lookup(0, &[id]), "nearest with the child: the row of {id}");
            }
        }
        let sent: Vec<String> = crate::code_rule_dsl::logic::profile::take_decisions().into_keys().filter(|(t, x)| t == "kind-set axes (decision 0289)" && x.starts_with("solved on the host")).map(|(_, x)| x).collect();
        crate::code_rule_dsl::logic::profile::set(false);
        assert!(sent.is_empty(), "the device's binding solved on the device: {sent:?}");
        // The axes over one set share its solves (decision 0494 step 7): a set that nests nowhere (each document's root
        // kind, which no node of it is below) gives `inside` its `nearest`'s relation, read in place; a set that nests
        // gives each its own, the rows an axis alone makes. Either solved first, on either binding.
        let roots: Vector<i64> = rerail_blocks::vector![node.value(0, 2)];
        for (set, binding, inside_first) in [(&roots, Binding::Cpu, true), (&roots, Binding::Metal, false), (&kinds, Binding::Cpu, true), (&kinds, Binding::Cpu, false)] {
            let shared = std::sync::Arc::new(crate::code_rule_dsl::facts::vtab::syntax::within::Solves::default());
            let near = Within::axis(Arc::clone(&batch), Axis::Nearest, set, binding).sharing(Arc::clone(&shared));
            let ins = Within::axis(Arc::clone(&batch), Axis::Inside, set, binding).sharing(Arc::clone(&shared));
            let (a, b) = if inside_first { (ins.in_block().unwrap(), near.in_block().unwrap()) } else { (near.in_block().unwrap(), ins.in_block().unwrap()) };
            let alone = Within::axis(Arc::clone(&batch), Axis::Inside, set, Binding::Cpu);
            let n = alone.len();
            assert_eq!(ins.len(), n, "{binding:?}: inside's rows, shared or not");
            for c in 0..2 {
                assert_eq!((0..n).map(|r| ins.value(r, c)).collect::<Vec<_>>(), (0..n).map(|r| alone.value(r, c)).collect::<Vec<_>>(), "{binding:?}: inside's column {c}");
            }
            let one = Arc::ptr_eq(&a.facts, &b.facts) && a.at == b.at;
            assert_eq!(one, n == near.len(), "{binding:?}, {} kinds: one relation exactly where inside's rows are nearest's", set.len());
            if set.len() == 1 {
                assert!(one, "{binding:?}: the roots' set nests nowhere");
            }
        }
        // Containment over every kind: a relation of exactly the total's rows, as many as the host's containment, and
        // the same rows on a second solve.
        // Off the tape, through the batch's views' directory (decision 0353 step 4): no node column made for it.
        let views = crate::code_rule_dsl::facts::vtab::syntax::device_chunk::views_in_place(&batch).expect("a directory");
        let (node_view, nodes) = views.node_view(batch.block(), Arc::clone(&batch) as Arc<dyn std::any::Any + Send + Sync>).expect("the device reads the batch's tapes");
        assert_eq!(nodes, node.len(), "the directory's node rows are the batch's");
        let read = |c: &crate::code_rule_dsl::facts::nearest::SolvedOnDevice| -> Vec<(i64, i64)> { (0..c.rows.len()).map(|r| (c.rows.get(r, 0), c.rows.get(r, 1))).collect() };
        let once = mj::axis_in_place(&node_view, nodes, batch.block(), None, crate::code_rule_dsl::facts::nearest::AxisRows::Inside).unwrap();
        let again = mj::axis_in_place(&node_view, nodes, batch.block(), None, crate::code_rule_dsl::facts::nearest::AxisRows::Inside).unwrap();
        assert!(once.rows.len() > 0);
        assert_eq!(once.rows.len() as usize, Within::new(Arc::clone(&batch), Mode::Tree).len());
        // Room for its rows, rounded up to whole chunks: not a bound sized before the count.
        assert!(once.rows.rel().rows.reserved() < once.rows.len().next_multiple_of(64) + 64, "room for its rows, not more");
        assert_eq!(read(&again), read(&once));
        // `has` is made per looked-up node, not by the batch's solve: no relation of it, uploaded as before.
        assert!(Within::axis(Arc::clone(&batch), Axis::Has, &kinds, Binding::Cpu).in_block().is_none());
        let _ = std::fs::remove_file(&store_path);
    }

    /// A node's text read where its source lies (`mj::OPND_NODE`: the long-text nodes' node view in place, its
    /// document by key, its numbered node, its span of the source; `join_program::reads::node_span`) is the host's
    /// (`@rr_node_text_any`, `LongTexts::text_any_ref`) for every node of the batch, nothing made; and a node of no
    /// document of the batch's has none.
    #[test]
    fn a_nodes_text_read_in_place_is_the_hosts() {
        use crate::code_rule_dsl::facts::core::{self, Built};
        use crate::code_rule_dsl::facts::vtab::NodeRead;
        use crate::code_rule_dsl::facts::vtab::syntax::{Document, LONG_TEXT_NODES, device_chunk::ViewsInPlace, sources};
        use crate::code_rule_dsl::model::FileInput;
        use rerail_clif::view_reads::{NO_DOC, ViewDir};
        use rerail_ukl_rust::join_program::reads;
        use std::sync::Arc;
        // Bound to the CPU, as a run is: the directory at the host's addresses, the join program's there
        // (`ViewsInPlace::read_on_host`), whatever the process's device.
        let _host = rerail_accel::gpu::shared::on_host();
        assert!(ViewsInPlace::read_on_host());
        let texts = ["import os\nx = f(1, y=2)  # one\n", "class C(B):\n    def m(self, a, *b):\n        return [a for a in b if a]\n", "s = 'αβ' + \"é\"\n", "", "def f(a, b:\n    return [a for\n"];
        let docs: Vec<Document> = texts.iter().enumerate().map(|(at, source)| {
            let path = format!("d{at}.py");
            let file = FileInput::new(path.clone(), "python".to_owned(), Arc::new((*source).to_owned().into()), None, None, "core").unwrap();
            let facts = match core::build(&file).unwrap() { Built::Facts(f) => Arc::new(f), Built::Unparsed => panic!("{path}") };
            Document { key: (5 + 4 * at) as u32, core: format!("/w#core:{path}"), digest: core::digest(&facts), path, facts, tape: None, guest: None, module: None, unpackaged: false }
        }).collect();
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let store_path = std::env::temp_dir().join(format!("rerail-node-texts-{}-{nonce}.sqlite", std::process::id()));
        let store = crate::content_store::ContentStore::open(&store_path).unwrap();
        let all = sources(&store, docs).unwrap();
        let source = |name: &str| Arc::clone(&all.iter().find(|(n, _)| *n == name).unwrap_or_else(|| panic!("{name}")).1);
        let (long, node) = (source(LONG_TEXT_NODES), source("node"));
        let view = long.node_texts_in_place().expect("the node view in place, at the host's addresses");
        // The directory by its reference (decision 0740), through the host's table of descriptors.
        let d = rerail_blocks::descriptor::split(view.dir);
        let d = (rerail_blocks::descriptor::host_base(d.0) + u64::from(d.1)) as *const ViewDir;
        // The homes through the host's table of descriptors (decision 0740), as a host executor reads them.
        let host = rerail_ukl_rust::join_program::Blocks::host(|d| rerail_blocks::descriptor::host_base(d) as *mut u8);
        rerail_ukl_rust::join_program::set_blocks(&raw const host);
        let read = |id: i64| -> Option<String> {
            // SAFETY: the directory is the batch's, at the host's addresses, held by `view`.
            unsafe {
                let m = ViewDir::doc_of_cell(d, id, NO_DOC);
                if m == NO_DOC {
                    return None;
                }
                let (p, n, _) = reads::node_span(d, m, ViewDir::pos_of_cell(d, id))?;
                Some(std::str::from_utf8(std::slice::from_raw_parts(p, n as usize)).unwrap().to_owned())
            }
        };
        let mut seen = 0;
        for r in 0..node.len() {
            let id = node.value(r, 1);
            let host = match long.node_read_ref("rr_node_text_any", id, &[]) {
                Some(NodeRead::Text(t)) => t.to_owned(),
                other => panic!("node {id:#x}: the host's text {:?}", other.is_some()),
            };
            assert_eq!(read(id).as_deref(), Some(host.as_str()), "node {id:#x}: its text read in place");
            seen += 1;
        }
        assert!(seen > 40, "every node of the batch read: {seen}");
        assert!(read(1000 << 32).is_none(), "a node of no document of the batch's has no text");
        drop(view);
        let _ = std::fs::remove_file(&store_path);
    }

    /// A chunk's layered binding of the long-text nodes (decision 0431 §8: the chunk's batch, then a tape value's
    /// admitted after it) reads every node's text in place through the directory over both (`views_over`): the
    /// value's nodes too, its document's source where it lies, as `node_read` finds them through the value's batch.
    /// Read through the chunk's batch alone, 175 strata of the data layer were refused at run time.
    #[test]
    fn a_layered_nodes_text_read_in_place_is_the_hosts() {
        use crate::code_rule_dsl::facts::core::{self, Built};
        use crate::code_rule_dsl::facts::nearest::Binding;
        use crate::code_rule_dsl::facts::vtab::Source;
        use crate::code_rule_dsl::facts::vtab::syntax::values::{Layered, Values};
        use crate::code_rule_dsl::facts::vtab::syntax::{Document, Grower, LONG_TEXT_NODES, Matchers, Projection, device_chunk::ViewsInPlace};
        use crate::code_rule_dsl::model::FileInput;
        use rerail_clif::view_reads::{NO_DOC, ViewDir};
        use rerail_ukl_rust::join_program::reads;
        use std::collections::HashMap;
        use std::sync::Arc;
        let _host = rerail_accel::gpu::shared::on_host();
        assert!(ViewsInPlace::read_on_host());
        crate::test_languages();
        let doc = |key: u32, source: &str| {
            let path = format!("d{key}.py");
            let file = FileInput::new(path.clone(), "python".to_owned(), Arc::new(source.to_owned().into()), None, None, "core").unwrap();
            let facts = match core::build(&file).unwrap() { Built::Facts(f) => Arc::new(f), Built::Unparsed => panic!("{path}") };
            Document { key, core: format!("/w#core:{path}"), digest: core::digest(&facts), path, facts, tape: None, guest: None, module: None, unpackaged: false }
        };
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let store_path = std::env::temp_dir().join(format!("rerail-layered-texts-{}-{nonce}.sqlite", std::process::id()));
        let content = crate::content_store::ContentStore::open(&store_path).unwrap();
        let tests = Arc::new(crate::code_rule_dsl::logic::strings::Vocabulary::default());
        let projection = Projection::core();
        let chunk = vec![doc(20, "import os\nx = f(1, y=[2, g(3)])\n"), doc(23, "class C(B):\n    def m(self, a, *b):\n        return [a for a in b]\n")];
        let (sources, mut grower) = Grower::start(&content, chunk, &[], &Matchers::default(), &tests, Binding::Cpu, &projection, &HashMap::new()).unwrap();
        let values = Arc::new(Values::default());
        let admitted = grower.admit(&content, vec![doc(5, "def v(p, q='αβ'):\n    return h(p, *q)\n")], &[], &tests, Binding::Cpu, &projection).unwrap();
        let value_node = Arc::clone(&admitted.iter().find(|(n, _)| n == "node").expect("the value's node view").1);
        values.add(&[5], &[], admitted);
        let find = |name: &str| Arc::clone(&sources.iter().find(|(n, _)| n == name).unwrap_or_else(|| panic!("{name}")).1);
        let long: Arc<dyn Source> = Arc::new(Layered::new(LONG_TEXT_NODES, find(LONG_TEXT_NODES), Arc::clone(&values)));
        let view = long.node_texts_in_place().expect("the node view over the chunk and its value, in place");
        // The directory by its reference (decision 0740), through the host's table of descriptors.
        let d = rerail_blocks::descriptor::split(view.dir);
        let d = (rerail_blocks::descriptor::host_base(d.0) + u64::from(d.1)) as *const ViewDir;
        // The homes through the host's table of descriptors (decision 0740), as a host executor reads them.
        let host = rerail_ukl_rust::join_program::Blocks::host(|d| rerail_blocks::descriptor::host_base(d) as *mut u8);
        rerail_ukl_rust::join_program::set_blocks(&raw const host);
        let read = |id: i64| -> Option<String> {
            // SAFETY: the layered directory, at the host's addresses, held by `view`.
            unsafe {
                let m = ViewDir::doc_of_cell(d, id, NO_DOC);
                if m == NO_DOC {
                    return None;
                }
                let (p, n, _) = reads::node_span(d, m, ViewDir::pos_of_cell(d, id))?;
                Some(std::str::from_utf8(std::slice::from_raw_parts(p, n as usize)).unwrap().to_owned())
            }
        };
        let (chunk_node, mut seen) = (find("node"), [0usize; 2]);
        for (k, node) in [&chunk_node, &value_node].into_iter().enumerate() {
            for r in 0..node.len() {
                let id = node.value(r, 1);
                let host = long.node_read("rr_node_text_any", id, &[]).unwrap_or_else(|| panic!("node {id:#x}: the host's text"));
                let rusqlite::types::Value::Text(host) = host else { panic!("node {id:#x}: a text") };
                assert_eq!(read(id).as_deref(), Some(host.as_str()), "node {id:#x}: its text read in place");
                // Its preorder key (`@rr_node_order`, `ARITH_NODE_ORDER`) read through the same directory: the host's.
                let host = match long.node_read("rr_node_order", id, &[]) {
                    Some(rusqlite::types::Value::Integer(k)) => k,
                    other => panic!("node {id:#x}: the host's order {other:?}"),
                };
                // SAFETY: as `read`.
                let order = unsafe { reads::node_order(d, ViewDir::doc_of_cell(d, id, NO_DOC), ViewDir::pos_of_cell(d, id)) };
                assert_eq!(order, Some(host as u64), "node {id:#x}: its order read in place");
                seen[k] += 1;
            }
        }
        assert!(seen[0] > 20 && seen[1] > 10, "the chunk's and the value's nodes read: {seen:?}");
        drop(view);
        // `doc`, `text` and `def_unit` through the same layered binding: read in place where every batch's entries
        // hold what their reads read (`doc`'s atoms, `text`'s atoms, `def_unit`'s codes' flags), the value's rows
        // too, every column the host's. The layered directory's homes are by every view's code: `text`'s (16) and
        // `def_unit`'s (17) were past them, and refused uncounted.
        for (name, least) in [("doc", 3), ("text", 20), ("def_unit", 20)] {
            use crate::code_rule_dsl::transducer::packed::metal_join as mj;
            let layered: Arc<dyn Source> = Arc::new(Layered::new(name, find(name), Arc::clone(&values)));
            let (n, k) = (layered.len(), layered.columns().len());
            assert!(n >= least, "{name}: the chunk's rows and the value's: {n} rows");
            assert!(n > find(name).len(), "{name}: the value's rows are layered over the chunk's");
            let d = layered.device_view().unwrap_or_else(|| panic!("{name} over the chunk and its value, read in place"));
            assert_eq!(d.rows, n, "{name}");
            let placed = mj::DevRel::view_in(d.home.clone(), k, n, d.in_place.clone()).unwrap();
            let out = mj::DevRel::empty(k, n).unwrap();
            let _evaluation = rerail_accel::gpu::launch::LaunchScope::enter();
            let mut batch = mj::Batch::new().expect("the device");
            let from: Vec<mj::Col> = (0..k).map(mj::Col::From).collect();
            batch.copy_rows(mj::Rows::Rel(&placed), n, &from, mj::Rows::Rel(&out), 0).unwrap();
            batch.finish().unwrap();
            for c in 0..k {
                let host: Vec<i64> = (0..n).map(|r| layered.value(r, c)).collect();
                assert_eq!(out.column(c), &host[..], "{name}, layered: column {c} read in place");
            }
        }
        let _ = std::fs::remove_file(&store_path);
    }

    /// Q203: a stage's table before it runs is the planner's estimate of its rows with a margin, not its input
    /// doubled: rr_token_req's tables were 730,304 rows for 7,453 made, and refused past the device's budget. The
    /// growth a stage was seen to have still sizes it first, a scan holds its relation's rows at most, and a rule the
    /// planner did not price keeps doubling.
    /// Decision 0353 step 5: a `has` axis is read off the tape by the device, not uploaded. Probed by its node, a
    /// stage climbs the node's numbered ancestors where the node is in the set; by its ancestor, it reads the
    /// ancestor's subtree, the nodes in the set. The rows are the CPU's, and nothing of the axis is uploaded; read by
    /// neither column alone (whole), its rows are uploaded as before. `inside` and `nearest` are walked the same way
    /// (their set tested at the ancestor, `nearest`'s climb its first member and its subtree less what lies below a
    /// nearer one), and each by both columns: the node's climb, each ancestor checked against the bound one. On the
    /// process's device where it has one, and the join program's Rust on the host (`on_host`) wherever it runs.
    #[test]
    fn a_has_axis_on_the_device_is_walked_on_the_tape() {
        if crate::code_rule_dsl::transducer::packed::metal_join::available() {
            walked_on_the_tape(false);
        }
        let _host = rerail_accel::gpu::shared::on_host();
        walked_on_the_tape(false);
    }

    /// Containment (`within`, every node's ancestors) is `has` of every node: probed by its node, its ancestor or
    /// both, read off the tape as a `has` axis is, with no solve of the batch and no index of its rows; its rows
    /// the host's lookups. Read whole, it is the batch's solve, read in its block.
    #[test]
    fn containment_by_its_columns_is_walked_as_a_has_axis() {
        if crate::code_rule_dsl::transducer::packed::metal_join::available() {
            walked_on_the_tape(true);
        }
        let _host = rerail_accel::gpu::shared::on_host();
        walked_on_the_tape(true);
    }

    /// A `has` axis's (or with `within`, containment's) rows by its node, its ancestor, both and none, on the CPU and
    /// the device, against the host's lookups.
    fn walked_on_the_tape(within: bool) {
        use crate::code_rule_dsl::facts::core::{self, Built};
        use crate::code_rule_dsl::facts::nearest::Binding;
        use crate::code_rule_dsl::facts::vtab::Source as _;
        use crate::code_rule_dsl::facts::vtab::syntax::within::{Axis, Mode, Within};
        use crate::code_rule_dsl::facts::vtab::syntax::{Document, sources};
        use crate::code_rule_dsl::model::FileInput;
        use std::sync::Arc;
        crate::test_languages();
        let texts = ["import os\nx = f(1, y=[2, g(3)])\n", "class C(B):\n    def m(self, a, *b):\n        return [a for a in b if a]\n", "", "@d\ndef g():\n    try:\n        h(1)\n    except E as e:\n        raise\n"];
        let docs: Vec<Document> = texts.iter().enumerate().map(|(at, source)| {
            let path = format!("d{at}.py");
            let file = FileInput::new(path.clone(), "python".to_owned(), Arc::new((*source).to_owned().into()), None, None, "core").unwrap();
            let facts = match core::build(&file).unwrap() { Built::Facts(f) => Arc::new(f), Built::Unparsed => panic!("{path}") };
            Document { key: (7 + 3 * at) as u32, core: format!("/w#core:{path}"), digest: core::digest(&facts), path, facts, tape: None, guest: None, module: None, unpackaged: false }
        }).collect();
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let content = crate::content_store::ContentStore::open(&std::env::temp_dir().join(format!("rerail-has-walk-{}-{nonce}.sqlite", std::process::id()))).unwrap();
        let all = sources(&content, docs).unwrap();
        let node = &all.iter().find(|(n, s)| *n == "node" && s.python_batch().is_some()).unwrap().1;
        let batch = node.python_batch().expect("the batch");
        let mut kinds: Vec<i64> = (0..node.len()).map(|r| node.value(r, 2)).collect();
        kinds.sort_unstable();
        kinds.dedup();
        let kinds: Vec<i64> = kinds.into_iter().step_by(2).collect();
        let modes = if within { vec![Mode::Tree] } else { vec![Mode::Axis(Axis::Has), Mode::Axis(Axis::Inside), Mode::Axis(Axis::Nearest)] };
        for mode in modes {
        let axis = Arc::new(match mode { Mode::Axis(a) => Within::axis(Arc::clone(&batch), a, &kinds, Binding::Cpu), m => Within::new(Arc::clone(&batch), m) });
        let has: Arc<dyn crate::code_rule_dsl::facts::vtab::Source> = Arc::clone(&axis) as _;
        assert!(has.has_walk().is_some(), "{mode:?}: the batch's views are read in place");
        let ids: Vec<i64> = (0..node.len()).map(|r| node.value(r, 1)).collect();
        // The host's rows, from its lookups: by the node (column 0) and by the ancestor (column 1).
        let expect = |col: usize| -> Vec<(i64, i64)> {
            let mut rows: Vec<(i64, i64)> = ids.iter().flat_map(|&id| has.lookup(col, &[id]).unwrap_or_default()).map(|r| (has.value(r, 0), has.value(r, 1))).collect();
            rows.sort_unstable();
            rows.dedup();
            rows
        };
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        db.execute_batch("CREATE TEMP TABLE q (c0); CREATE TEMP TABLE q2 (c0, c1);").unwrap();
        for &id in &ids {
            db.execute("INSERT INTO q VALUES (?1)", [id]).unwrap();
        }
        // Each pair and its reverse, which no axis holds (an ancestor is strict).
        for &(n, a) in &expect(0) {
            db.execute("INSERT INTO q2 VALUES (?1, ?2)", [n, a]).unwrap();
            db.execute("INSERT INTO q2 VALUES (?1, ?2)", [a, n]).unwrap();
        }
        super::super::hold_source(&db, "has_t", Arc::clone(&has), b"ii".to_vec());
        let q = format!("t:x:{}:{}:i", hex("temp.q"), hex("c0"));
        let q2 = format!("t:x:{}:{}:ii", hex("temp.q2"), hex("c0, c1"));
        let h = format!("r:{}", hex("has_t"));
        // h0(n, a) :- q(n), has(n, a): by the node. h0(n, a) :- q(a), has(n, a): by the ancestor.
        // h0(n, a) :- has(n, a): whole, not read in place: a has axis refused, on the CPU (`None`; nothing is
        // uploaded); containment, `inside` and `nearest` the batch's solve, read in its block.
        // h0(n, a) :- q2(n, a), has(n, a): by both.
        for (col, rule) in [(Some(0), format!("pos {q} v0\npos {h} v0 v1\nhead v0 v1")), (Some(1), format!("pos {q} v1\npos {h} v0 v1\nhead v0 v1")), (Some(2), format!("pos {q2} v0 v1\npos {h} v0 v1\nhead v0 v1")), (None, format!("pos {h} v0 v1\nhead v0 v1"))] {
            let want = expect(col.unwrap_or(0).min(1));
            assert_eq!(want, expect(1 - col.unwrap_or(0).min(1)), "{mode:?}: the host's lookups by either column give the same pairs");
            assert!(want.len() > 20, "{mode:?} by column {col:?}: {} rows", want.len());
            let mut got = Vec::new();
            for device in [false, true] {
                db.execute_batch("DROP TABLE IF EXISTS temp.h0; CREATE TEMP TABLE h0 (c0, c1);").unwrap();
                let mut spec = vec!["name has_test".to_owned()];
                if device {
                    spec.push("device".into());
                }
                spec.push("rel h0 ii empty".into());
                spec.push(format!("seed 0 {}", hex(&rule)));
                super::super::open(&db, &spec.join("\n")).unwrap();
                super::super::run(&db, "has_test", 0).unwrap();
                let report = super::take_report();
                super::super::close(&db, "has_test").unwrap();
                if device {
                    let r = report.as_ref().expect("a device run");
                    // Read whole, `has` is refused (no solve makes it whole); containment, `inside` and `nearest`
                    // are read as the batch's solve made them (decision 0277).
                    assert_eq!(r.refused.is_none(), col.is_some() || mode != Mode::Axis(Axis::Has), "{mode:?} by column {col:?}: refused only has, whole: {r:?}");
                    if col.is_some() {
                        assert_eq!(r.sorts, 0, "{mode:?} by column {col:?}: no index of the axis: {r:?}");
                    }
                }
                // Walked, containment needs no solve of the batch (`resident`, before its rows in a block).
                if within && col.is_some() {
                    assert!(!axis.is_solved(), "by column {col:?}: containment walked on the tape, not solved");
                }
                let mut rows: Vec<(i64, i64)> = db.prepare("SELECT c0, c1 FROM temp.h0").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
                rows.sort_unstable();
                got.push(rows);
            }
            assert_eq!(got[0], want, "{mode:?} by column {col:?}: the CPU's rows are the host's lookups");
            assert_eq!(got[1], want, "{mode:?} by column {col:?}: the device's rows are the CPU's (on the host: {})", rerail_accel::gpu::shared::is_on_host());
        }
        }
    }

    /// Decision 0706 step 0: `docof(n, d)` probed by `n`, or by `n` and `d`, reads `n`'s one row (its position,
    /// `view_loc_number`, its id read back: `d` is its document's file), no index of the view: the device's rows are
    /// the CPU's, the CPU's the view's own. Every position's id is probed (nodes, tokens, spans), and ids of none: low
    /// bits of no position, a key of no document; by both, each pair and the pair with another `d`.
    #[test]
    fn docof_probed_by_its_id_reads_its_one_row() {
        use crate::code_rule_dsl::facts::core::{self, Built};
        use crate::code_rule_dsl::facts::vtab::syntax::{Document, Guest, Made, Placement, Projection, shaped};
        use crate::code_rule_dsl::model::FileInput;
        use std::sync::Arc;
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        crate::test_languages();
        let texts = ["import os\nx = f(1, y=[2, g(3)])\n", "class C(B):\n    def m(self, a, *b):\n        return [a for a in b if a]\n", "", "@d\ndef g():\n    try:\n        h(1)\n    except E as e:\n        raise\n"];
        let mut docs: Vec<Document> = texts.iter().enumerate().map(|(at, source)| {
            let path = format!("d{at}.py");
            let file = FileInput::new(path.clone(), "python".to_owned(), Arc::new((*source).to_owned().into()), None, None, "core").unwrap();
            let facts = match core::build(&file).unwrap() { Built::Facts(f) => Arc::new(f), Built::Unparsed => panic!("{path}") };
            Document { key: (7 + 3 * at) as u32, core: format!("/w#core:{path}"), digest: core::digest(&facts), path, facts, tape: None, guest: None, module: None, unpackaged: false }
        }).collect();
        // A guest (decision 0055), whose `docof` is its host's file (7), not its own key.
        let text = "y = [2,\n  3]\n";
        let file = FileInput::new("d0.py".to_owned(), "python".to_owned(), Arc::new(text.to_owned().into()), None, None, "core").unwrap();
        let facts = match core::build(&file).unwrap() { Built::Facts(f) => Arc::new(f), Built::Unparsed => panic!("the guest") };
        let place = Placement::Copied { delta: 10, within: [10, 24] };
        let guest = Guest { host: 7, file: 7, at: 7 << 32, grammar: "python".to_owned(), role: "program".to_owned(), root: 0, place: place.clone(), in_file: place, made: Made::Host };
        docs.push(Document { key: 100, core: "/w#core:d0.py#guest:python:0".to_owned(), digest: core::digest(&facts), path: "d0.py".to_owned(), facts, tape: None, guest: Some(Arc::new(guest)), module: None, unpackaged: false });
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let content = crate::content_store::ContentStore::open(&std::env::temp_dir().join(format!("rerail-docof-own-{}-{nonce}.sqlite", std::process::id()))).unwrap();
        let all = shaped(&content, docs, &Projection::core()).unwrap();
        let docof = Arc::clone(&all.iter().find(|(n, _)| *n == "docof").expect("docof").1);
        assert!(docof.device_view().is_some(), "docof, read in place");
        let rows: Vec<(i64, i64)> = (0..docof.len()).map(|r| (docof.value(r, 0), docof.value(r, 1))).collect();
        assert!(rows.len() > 100, "{} positions", rows.len());
        assert!(rows.iter().any(|&(n, d)| n >> 32 == 100 && d == 7), "the guest's positions are its host's file's");
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        db.execute_batch("CREATE TEMP TABLE q (c0); CREATE TEMP TABLE q2 (c0, c1);").unwrap();
        // Ids of none: another low bit pattern of a document's key, and a key no document has.
        let none = [(7i64 << 32) | 0x3fff_0000, (7i64 << 32) | 0x0fff_ffff, (99i64 << 32) | 1];
        for &(n, d) in &rows {
            db.execute("INSERT INTO q VALUES (?1)", [n]).unwrap();
            db.execute("INSERT INTO q2 VALUES (?1, ?2)", [n, d]).unwrap();
            db.execute("INSERT INTO q2 VALUES (?1, ?2)", [n, d + 1]).unwrap();
        }
        for n in none {
            db.execute("INSERT INTO q VALUES (?1)", [n]).unwrap();
        }
        super::super::hold_source(&db, "docof_t", Arc::clone(&docof), b"ii".to_vec());
        let q = format!("t:x:{}:{}:i", hex("temp.q"), hex("c0"));
        let q2 = format!("t:x:{}:{}:ii", hex("temp.q2"), hex("c0, c1"));
        let v = format!("r:{}", hex("docof_t"));
        let mut want = rows.clone();
        want.sort_unstable();
        want.dedup();
        for (by, rule) in [("n", format!("pos {q} v0\npos {v} v0 v1\nhead v0 v1")), ("n, d", format!("pos {q2} v0 v1\npos {v} v0 v1\nhead v0 v1"))] {
            let mut got = Vec::new();
            for device in [false, true] {
                db.execute_batch("DROP TABLE IF EXISTS temp.h0; CREATE TEMP TABLE h0 (c0, c1);").unwrap();
                let mut spec = vec!["name docof_test".to_owned()];
                if device {
                    spec.push("device".into());
                }
                spec.push("rel h0 ii empty".into());
                spec.push(format!("seed 0 {}", hex(&rule)));
                super::super::open(&db, &spec.join("\n")).unwrap();
                super::super::run(&db, "docof_test", 0).unwrap();
                let report = super::take_report();
                super::super::close(&db, "docof_test").unwrap();
                if device {
                    let r = report.as_ref().expect("a device run");
                    assert!(r.refused.is_none(), "by {by}: on the device: {r:?}");
                    assert_eq!(r.sorts, 0, "by {by}: no index of docof: {r:?}");
                }
                let mut rows: Vec<(i64, i64)> = db.prepare("SELECT c0, c1 FROM temp.h0").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
                rows.sort_unstable();
                got.push(rows);
            }
            assert_eq!(got[0], want, "by {by}: the CPU's rows are the view's");
            assert_eq!(got[1], want, "by {by}: the device's rows are the CPU's");
        }
    }

    /// Decision 0706 step 0: the `node` view probed by its kind reads its batches' lists (`KindRows`, a batch's, made
    /// once) through the directory's table (`KindTable`), no index of the view built: over a chunk's batch alone, and
    /// layered with a value admitted after it (`views_over`: the chunk's lists, then the value's). The rows are the
    /// CPU's, on the device and on the host's join program, for kinds the batches have and one none has.
    #[test]
    fn node_probed_by_kind_reads_its_batches_lists() {
        use crate::code_rule_dsl::facts::core::{self, Built};
        use crate::code_rule_dsl::facts::nearest::Binding;
        use crate::code_rule_dsl::facts::vtab::Source;
        use crate::code_rule_dsl::facts::vtab::syntax::values::{Layered, Values};
        use crate::code_rule_dsl::facts::vtab::syntax::{Document, Grower, Matchers, Projection};
        use crate::code_rule_dsl::model::FileInput;
        use std::collections::HashMap;
        use std::sync::Arc;
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        crate::test_languages();
        let doc = |key: u32, source: &str| {
            let path = format!("d{key}.py");
            let file = FileInput::new(path.clone(), "python".to_owned(), Arc::new(source.to_owned().into()), None, None, "core").unwrap();
            let facts = match core::build(&file).unwrap() { Built::Facts(f) => Arc::new(f), Built::Unparsed => panic!("{path}") };
            Document { key, core: format!("/w#core:{path}"), digest: core::digest(&facts), path, facts, tape: None, guest: None, module: None, unpackaged: false }
        };
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let store_path = std::env::temp_dir().join(format!("rerail-node-by-kind-{}-{nonce}.sqlite", std::process::id()));
        let content = crate::content_store::ContentStore::open(&store_path).unwrap();
        let tests = Arc::new(crate::code_rule_dsl::logic::strings::Vocabulary::default());
        let projection = Projection::core();
        let chunk = vec![doc(20, "import os\nx = f(1, y=[2, g(3)])\n"), doc(23, "class C(B):\n    def m(self, a, *b):\n        return [a for a in b]\n")];
        let (sources, mut grower) = Grower::start(&content, chunk, &[], &Matchers::default(), &tests, Binding::Cpu, &projection, &HashMap::new()).unwrap();
        let values = Arc::new(Values::default());
        let admitted = grower.admit(&content, vec![doc(5, "def v(p, q=[1]):\n    return h(p, *q)\n")], &[], &tests, Binding::Cpu, &projection).unwrap();
        values.add(&[5], &[], admitted);
        let plain = Arc::clone(&sources.iter().find(|(n, _)| n == "node").expect("node").1);
        let layered: Arc<dyn Source> = Arc::new(Layered::new("node", Arc::clone(&plain), Arc::clone(&values)));
        assert!(layered.len() > plain.len(), "the value's nodes layered over the chunk's");
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        for (what, node) in [("plain", &plain), ("layered", &layered)] {
            assert!(node.device_view().is_some(), "{what}: node, read in place");
            assert!(node.kind_table().is_some(), "{what}: its table by kind");
            let rows: Vec<(i64, i64)> = (0..node.len()).map(|r| (node.value(r, 1), node.value(r, 2))).collect();
            let mut kinds: Vec<i64> = rows.iter().map(|&(_, k)| k).collect();
            kinds.sort_unstable();
            kinds.dedup();
            assert!(kinds.len() > 5, "{what}: {} kinds", kinds.len());
            // Each pass's kinds a table of its own: a table of the same name made again is read as the run kept it.
            let table = format!("q_{what}");
            db.execute_batch(&format!("CREATE TEMP TABLE {table} (c0);")).unwrap();
            for &k in kinds.iter().chain(&[kinds[kinds.len() - 1] + 1, -3]) {
                db.execute(&format!("INSERT INTO {table} VALUES (?1)"), [k]).unwrap();
            }
            let name = format!("node_kind_{what}");
            super::super::hold_source(&db, &name, Arc::clone(node), b"iiiii".to_vec());
            let q = format!("t:x:{}:{}:i", hex(&format!("temp.{table}")), hex("c0"));
            let v = format!("r:{}", hex(&name));
            let rule = format!("pos {q} v0\npos {v} v1 v2 v0 v3 v4\nhead v2 v0");
            let mut want = rows.clone();
            want.sort_unstable();
            let mut got = Vec::new();
            for (device, host) in [(false, false), (true, false), (true, true)] {
                let _host = host.then(rerail_accel::gpu::shared::on_host);
                db.execute_batch("DROP TABLE IF EXISTS temp.h0; CREATE TEMP TABLE h0 (c0, c1);").unwrap();
                let mut spec = vec!["name node_kind_test".to_owned()];
                if device {
                    spec.push("device".into());
                }
                spec.push("rel h0 ii empty".into());
                spec.push(format!("seed 0 {}", hex(&rule)));
                super::super::open(&db, &spec.join("\n")).unwrap();
                super::super::run(&db, "node_kind_test", 0).unwrap();
                let report = super::take_report();
                super::super::close(&db, "node_kind_test").unwrap();
                if device {
                    let r = report.as_ref().expect("a device run");
                    assert!(r.refused.is_none(), "{what} (host {host}): on the device: {r:?}");
                    assert_eq!(r.sorts, 0, "{what} (host {host}): no index of node: {r:?}");
                    assert_eq!(r.kind_walks, 1, "{what} (host {host}): node read by its kind's lists: {r:?}");
                }
                let mut rows: Vec<(i64, i64)> = db.prepare("SELECT c0, c1 FROM temp.h0").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
                rows.sort_unstable();
                got.push(rows);
            }
            assert_eq!(got[0], want, "{what}: the CPU's rows are the view's");
            assert_eq!(got[1], want, "{what}: the device's rows are the CPU's");
            assert_eq!(got[2], want, "{what}: the host's join program's rows are the CPU's");
        }
        let _ = std::fs::remove_file(&store_path);
    }

    /// Containment (`within(n, a)`, `Mode::Tree`: `n` strictly below `a`) is `has` of every kind, read off the tape by
    /// the device with no pair made or indexed: by its node, the node's numbered ancestors; by its ancestor, its
    /// subtree; by both, the node's climb, each ancestor checked against the bound one. The rows are the CPU's, and
    /// the CPU's the host's lookups; the pairs probed by both are the true ones and as many false ones (each reversed).
    #[test]
    fn containment_on_the_device_is_walked_on_the_tape() {
        use crate::code_rule_dsl::facts::core::{self, Built};
        use crate::code_rule_dsl::facts::vtab::Source as _;
        use crate::code_rule_dsl::facts::vtab::syntax::within::{Mode, Within};
        use crate::code_rule_dsl::facts::vtab::syntax::{Document, sources};
        use crate::code_rule_dsl::model::FileInput;
        use std::sync::Arc;
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        crate::test_languages();
        let texts = ["import os\nx = f(1, y=[2, g(3)])\n", "class C(B):\n    def m(self, a, *b):\n        return [a for a in b if a]\n", "", "@d\ndef g():\n    try:\n        h(1)\n    except E as e:\n        raise\n"];
        let docs: Vec<Document> = texts.iter().enumerate().map(|(at, source)| {
            let path = format!("d{at}.py");
            let file = FileInput::new(path.clone(), "python".to_owned(), Arc::new((*source).to_owned().into()), None, None, "core").unwrap();
            let facts = match core::build(&file).unwrap() { Built::Facts(f) => Arc::new(f), Built::Unparsed => panic!("{path}") };
            Document { key: (7 + 3 * at) as u32, core: format!("/w#core:{path}"), digest: core::digest(&facts), path, facts, tape: None, guest: None, module: None, unpackaged: false }
        }).collect();
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let content = crate::content_store::ContentStore::open(&std::env::temp_dir().join(format!("rerail-within-walk-{}-{nonce}.sqlite", std::process::id()))).unwrap();
        let all = sources(&content, docs).unwrap();
        let node = &all.iter().find(|(n, s)| *n == "node" && s.python_batch().is_some()).unwrap().1;
        let batch = node.python_batch().expect("the batch");
        let within: Arc<dyn crate::code_rule_dsl::facts::vtab::Source> = Arc::new(Within::new(Arc::clone(&batch), Mode::Tree));
        assert!(within.has_walk().is_some_and(|w| w.axis == crate::code_rule_dsl::facts::vtab::HasWalk::EVERY), "containment is walked as has of every kind");
        let ids: Vec<i64> = (0..node.len()).map(|r| node.value(r, 1)).collect();
        // The host's pairs, from its lookups by the node (column 0) and by the ancestor (column 1): the same pairs.
        let expect = |col: usize| -> Vec<(i64, i64)> {
            let mut rows: Vec<(i64, i64)> = ids.iter().flat_map(|&id| within.lookup(col, &[id]).unwrap_or_default()).map(|r| (within.value(r, 0), within.value(r, 1))).collect();
            rows.sort_unstable();
            rows.dedup();
            rows
        };
        let pairs = expect(0);
        assert_eq!(pairs, expect(1), "the host's lookups by either column give the same pairs");
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        db.execute_batch("CREATE TEMP TABLE q (c0); CREATE TEMP TABLE q2 (c0, c1);").unwrap();
        for &id in &ids {
            db.execute("INSERT INTO q VALUES (?1)", [id]).unwrap();
        }
        // Each true pair and its reverse, which no strict containment holds.
        for &(n, a) in &pairs {
            db.execute("INSERT INTO q2 VALUES (?1, ?2)", [n, a]).unwrap();
            db.execute("INSERT INTO q2 VALUES (?1, ?2)", [a, n]).unwrap();
        }
        super::super::hold_source(&db, "within_t", Arc::clone(&within), b"ii".to_vec());
        let q = format!("t:x:{}:{}:i", hex("temp.q"), hex("c0"));
        let q2 = format!("t:x:{}:{}:ii", hex("temp.q2"), hex("c0, c1"));
        let w = format!("r:{}", hex("within_t"));
        // By the node, by the ancestor, by both.
        for (by, rule) in [("n", format!("pos {q} v0\npos {w} v0 v1\nhead v0 v1")), ("a", format!("pos {q} v1\npos {w} v0 v1\nhead v0 v1")), ("n, a", format!("pos {q2} v0 v1\npos {w} v0 v1\nhead v0 v1"))] {
            assert!(pairs.len() > 20, "{} pairs", pairs.len());
            let mut got = Vec::new();
            for device in [false, true] {
                db.execute_batch("DROP TABLE IF EXISTS temp.h0; CREATE TEMP TABLE h0 (c0, c1);").unwrap();
                let mut spec = vec!["name within_test".to_owned()];
                if device {
                    spec.push("device".into());
                }
                spec.push("rel h0 ii empty".into());
                spec.push(format!("seed 0 {}", hex(&rule)));
                super::super::open(&db, &spec.join("\n")).unwrap();
                super::super::run(&db, "within_test", 0).unwrap();
                let report = super::take_report();
                super::super::close(&db, "within_test").unwrap();
                if device {
                    let r = report.as_ref().expect("a device run");
                    assert!(r.refused.is_none(), "by {by}: on the device: {r:?}");
                    // None, though the host's lookups solved its pairs into a block (`placed`): they are not indexed.
                    assert_eq!(r.sorts, 0, "by {by}: no index built of containment: {r:?}");
                }
                let mut rows: Vec<(i64, i64)> = db.prepare("SELECT c0, c1 FROM temp.h0").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
                rows.sort_unstable();
                got.push(rows);
            }
            assert_eq!(got[0], pairs, "by {by}: the CPU's rows are the host's lookups");
            assert_eq!(got[1], pairs, "by {by}: the device's rows are the CPU's");
        }
        // The level's build ahead (decision 0707) over the same joins, of a containment not yet solved: walked, it has
        // no index to build, and asking where its rows lie would solve the whole axis on the host before the level.
        let fresh = Arc::new(Within::new(Arc::clone(&batch), Mode::Tree));
        super::super::hold_source(&db, "within_u", Arc::clone(&fresh) as Arc<dyn crate::code_rule_dsl::facts::vtab::Source>, b"ii".to_vec());
        let u = format!("r:{}", hex("within_u"));
        let joins: Vec<_> = [format!("pos {q} v0\npos {u} v0 v1\nhead v0 v1"), format!("pos {q} v1\npos {u} v0 v1\nhead v0 v1"), format!("pos {q2} v0 v1\npos {u} v0 v1\nhead v0 v1")]
            .iter().map(|r| crate::code_rule_dsl::logic::native::setfix::spec::JoinSpec::parse(r).unwrap().encode()).collect();
        let items = crate::code_rule_dsl::logic::native::setfix::ahead_items(&db, &Default::default(), &Default::default(), &joins.iter().collect::<Vec<_>>(), Some(false)).unwrap();
        let keys: Vec<String> = items.iter().map(|i| i.key.clone()).collect();
        let built: usize = items.into_iter().map(|i| (i.build)().unwrap()).sum();
        assert!(!fresh.is_solved(), "the build ahead solved a walked containment ({built} indexes built: {keys:?})");
    }

    /// Decision 0287 §2: a node's text (`@rr_node_text_any`, at any length, and the long-text twin's `@rr_node_text`,
    /// past `text`'s inline bound alone) is read by the device where its document's source lies, through the batch's
    /// `node` view, and made a text of the arena: the CPU's rows are the host's reads (`node_read`), and the device's
    /// rows and counts per step are the CPU's. A comment span, no node, is read on the host. A document's `source` span
    /// and its `src_line` spans are read there too (decision 0353 row 7: `view_line_span`), by `@rr_node_text_any`:
    /// lines a CRLF, a CR and none end, a final empty one, and an empty document's one.
    #[test]
    fn a_nodes_text_on_the_device_is_read_where_its_source_lies() {
        use crate::code_rule_dsl::facts::core::{self, Built};
        use crate::code_rule_dsl::facts::vtab::Source as _;
        use crate::code_rule_dsl::facts::vtab::syntax::{Document, Projection, shaped};
        use crate::code_rule_dsl::facts::vtab::LONG_TEXT_NODES;
        use crate::code_rule_dsl::model::FileInput;
        use std::sync::Arc;
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        crate::test_languages();
        // A function body past 256 bytes, so `@rr_node_text` has rows; names past ASCII; an empty document.
        let long = format!("def big(a):\n{}    return a\n", (0..12).map(|i| format!("    a = a + {i} * len('ü{i}')\n")).collect::<String>());
        let texts = ["import os\nx = f(1, y=[2, g(3)])  # note\n".to_owned(), long, String::new(), "class Ç(B):\r\n    def m(self, é):\r    return [é for é in self]".to_owned()];
        let docs: Vec<Document> = texts.iter().enumerate().map(|(at, source)| {
            let path = format!("d{at}.py");
            // Its source in a room the device reads, as a loader reads a file's (`placed::read_text`).
            let text = crate::code_rule_dsl::tape::placed::housed(Arc::new(source.clone().into()));
            let file = FileInput::new(path.clone(), "python".to_owned(), text, None, None, "core").unwrap();
            let facts = match core::build(&file).unwrap() { Built::Facts(f) => Arc::new(f), Built::Unparsed => panic!("{path}") };
            Document { key: (7 + 3 * at) as u32, core: format!("/w#core:{path}"), digest: core::digest(&facts), path, facts, tape: None, guest: None, module: None, unpackaged: false }
        }).collect();
        // Each document's line spans' ids: line 0 the whole source (`ExtraSpan::Line`'s, `rerail_clif::ids::LINE_SLOT`).
        let line_ids: Vec<i64> = docs.iter().flat_map(|d| {
            let (key, count) = (i64::from(d.key), d.facts.lines.count() as u32);
            (0..=count).map(move |l| key << 32 | i64::from(rerail_clif::ids::LINE_SLOT << rerail_clif::ids::INDEX_BITS | l))
        }).collect();
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let content = crate::content_store::ContentStore::open(&std::env::temp_dir().join(format!("rerail-node-text-{}-{nonce}.sqlite", std::process::id()))).unwrap();
        // core.rerail's shape, whose documents have their line spans (`Locs`).
        let all = shaped(&content, docs, &Projection::core()).unwrap();
        let node = &all.iter().find(|(n, s)| *n == "node" && s.python_batch().is_some()).unwrap().1;
        let nodes = Arc::clone(&all.iter().find(|(n, _)| *n == LONG_TEXT_NODES).expect("the long-text nodes").1);
        assert!(nodes.node_view().is_some(), "the batch's sources are read in place");
        let ids: Vec<i64> = (0..node.len()).map(|r| node.value(r, 1)).chain(line_ids.iter().copied()).collect();
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        db.execute_batch("CREATE TEMP TABLE q (c0); CREATE TEMP TABLE u (c0);").unwrap();
        for &id in &ids {
            db.execute("INSERT INTO q VALUES (?1)", [id]).unwrap();
        }
        // u(t): some nodes' texts, as symbols, for a negated atom keyed by the text (`la_base_name`'s shape).
        for t in ["os", "x", "a", "self", "1"] {
            db.execute("INSERT INTO u VALUES (?1)", [t]).unwrap();
        }
        let u = format!("t:x:{}:{}:s", hex("temp.u"), hex("c0"));
        // The run's binding of the long-text nodes, which a node read finds on the connection (`bound_source`).
        let modules = crate::code_rule_dsl::facts::vtab::Modules::default();
        modules.bind(&db, LONG_TEXT_NODES, Arc::clone(&nodes)).unwrap();
        let q = format!("t:x:{}:{}:i", hex("temp.q"), hex("c0"));
        // Both of decision 0735's ways: a head's made texts found on the device (the default) or named by the host.
        for heads in ["found", "named"] {
            let _heads = crate::code_rule_dsl::logic::plan::corpus::switches::set(&[("RERAIL_TEXT_HEADS", heads)]);
            for f in ["rr_node_text_any", "rr_node_text"] {
                let mut want: Vec<(String, i64)> = ids.iter().filter_map(|&id| nodes.node_read(f, id, &[]).and_then(|v| match v { rusqlite::types::Value::Text(t) => Some((t, id)), _ => None })).collect();
                want.sort_unstable();
                assert!(want.len() > if f == "rr_node_text" { 0 } else { 50 }, "{f}: {} texts", want.len());
                // The lines' texts among the any-length read's, none among the long-text twin's.
                let lines = want.iter().filter(|(_, id)| line_ids.contains(id)).count();
                assert_eq!(lines, if f == "rr_node_text" { 0 } else { line_ids.len() }, "{f}: the lines' texts");
                // h0(t, n) :- q(n), t = f(n).    h0(t, n) :- q(n), t = f(n), !u(t).   (read by a negated atom too)
                for (negated, rule) in [(false, format!("pos {q} v0\nfunc {f} v1 v0\nhead v1 v0")), (true, format!("pos {q} v0\nfunc {f} v1 v0\nneg {u} v1\nhead v1 v0"))] {
                let mut got = Vec::new();
                for device in [false, true] {
                    db.execute_batch("DROP TABLE IF EXISTS temp.h0; CREATE TEMP TABLE h0 (c0, c1);").unwrap();
                    let mut spec = vec!["name node_text".to_owned()];
                    if device {
                        spec.push("device".into());
                    }
                    spec.push("rel h0 si empty".into());
                    spec.push(format!("seed 0 {}", hex(&rule)));
                    super::super::open(&db, &spec.join("\n")).unwrap();
                    super::super::run(&db, "node_text", 0).unwrap();
                    let report = super::take_report();
                    if device {
                        let r = report.as_ref().expect("a device run");
                        assert!(r.refused.is_none(), "{f}: read on the device: {r:?}");
                        // The head's text of any length made by the join's stage itself (`mj::ARITH_NODE_TEXT`) where the
                        // host names heads' texts; the long-text twin's, and one an atom's key reads (its atom found), by a
                        // stage of its own. Where heads' texts are found (decision 0735's default) the batch's arena is one
                        // value a content, which a stage making texts never writes, and where a class may run the stage
                        // (the CPU device, `classes_on`) its parts make it: a copy stage of its own (`device_call`).
                        if !negated {
                            let joins = f == "rr_node_text_any" && !super::classes_on() && heads == "named";
                            assert_eq!(r.stages, if joins { 1 } else { 2 }, "{f}, heads {heads}: its text made in the join's stage or its own: {r:?}");
                        }
                    }
                    let counts = super::super::step_counts(&db, "node_text").unwrap();
                    super::super::close(&db, "node_text").unwrap();
                    let mut rows: Vec<(String, i64)> = db.prepare("SELECT sym_text(c0), c1 FROM temp.h0").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
                    rows.sort_unstable();
                    got.push((rows, counts));
                }
                if negated {
                    let kept: Vec<(String, i64)> = want.iter().filter(|(t, _)| !["os", "x", "a", "self", "1"].contains(&t.as_str())).cloned().collect();
                    assert!(f == "rr_node_text" || kept.len() < want.len(), "{f}: some texts are u's atoms");
                    assert_eq!(got[0].0, kept, "{f}: the CPU's rows are the host's reads, u's texts left out");
                } else {
                    assert_eq!(got[0].0, want, "{f}: the CPU's rows are the host's reads");
                }
                assert_eq!(got[1].0, got[0].0, "{f} (negated: {negated}): the device's rows are the CPU's");
                assert_eq!(got[1].1, got[0].1, "{f} (negated: {negated}): the device's counts per step are the CPU's");
                }
            }
        }
        // A stage that reads a view makes its head's node text too, reading the nodes through the node view (`n_dir`):
        // h1(t, n) :- q(p), child(p, n, i), t = rr_node_text_any(n). And a node of no document of the batch's (another
        // batch's): its rows the CPU's, never one dropped (a bind finding its text unheld refuses the stratum).
        let child = Arc::clone(&all.iter().find(|(n, s)| *n == "child" && s.python_batch().is_some()).expect("the batch's child view").1);
        super::super::hold_source(&db, "child_t", Arc::clone(&child), b"iii".to_vec());
        let c = format!("r:{}", hex("child_t"));
        let by_view = format!("pos {q} v0\npos {c} v0 v1 v2\nfunc rr_node_text_any v3 v1\nhead v3 v1");
        let by_q = format!("pos {q} v0\nfunc rr_node_text_any v1 v0\nhead v1 v0");
        let stranger = 999i64 << 32 | 1;
        // Both of decision 0735's ways (the stranger inserted once).
        for heads in ["found", "named"] {
            let _heads = crate::code_rule_dsl::logic::plan::corpus::switches::set(&[("RERAIL_TEXT_HEADS", heads)]);
            for (what, rule, extra) in [("over a view", &by_view, None), ("a node of no document of the batch's", &by_q, Some(stranger))] {
                if let Some(id) = extra.filter(|_| heads == "found") {
                    db.execute("INSERT INTO q VALUES (?1)", [id]).unwrap();
                }
                let mut got = Vec::new();
                for device in [false, true] {
                    db.execute_batch("DROP TABLE IF EXISTS temp.h0; CREATE TEMP TABLE h0 (c0, c1);").unwrap();
                    let mut spec = vec!["name node_text".to_owned()];
                    if device {
                        spec.push("device".into());
                    }
                    spec.push("rel h0 si empty".into());
                    spec.push(format!("seed 0 {}", hex(rule)));
                    super::super::open(&db, &spec.join("\n")).unwrap();
                    super::super::run(&db, "node_text", 0).unwrap();
                    let report = super::take_report();
                    super::super::close(&db, "node_text").unwrap();
                    if device {
                        let r = report.as_ref().expect("a device run");
                        // A stranger's run is read on the device or refused, never a row dropped (the rows below).
                        if extra.is_none() {
                            assert!(r.refused.is_none(), "{what}: read on the device: {r:?}");
                            // A class's parts make it in a copy stage of their own (`classes_on`, `device_call`), as a found
                            // head's is (decision 0735: the arena one value a content).
                            let copied = super::classes_on() || heads == "found";
                            assert_eq!(r.stages, if copied { 3 } else { 2 }, "{what}, heads {heads}: the text made in the view's stage: {r:?}");
                        }
                    }
                    let mut rows: Vec<(String, i64)> = db.prepare("SELECT sym_text(c0), c1 FROM temp.h0").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
                    rows.sort_unstable();
                    got.push(rows);
                }
                assert!(got[0].len() > 20, "{what}: {} rows", got[0].len());
                assert_eq!(got[1], got[0], "{what}, heads {heads}: the device's rows are the CPU's");
            }
        }
    }

    /// A node's text in the head (`rr_node_text_any`, made by `TEXTFN_COPY` of the node) runs by its class's node-text
    /// part: its texts read where the sources lie, one value a content, stored as the CPU stores them; with the node
    /// in the head and without it. By its class (`on`), beside the program (`check`: its texts held to the arena's by
    /// their bytes) and by the program alone (`off`), the rows the CPU's and each step's counts the program's.
    #[test]
    fn a_node_texts_class_is_the_cpus_and_the_programs() {
        use crate::code_rule_dsl::facts::core::{self, Built};
        use crate::code_rule_dsl::facts::vtab::Source as _;
        use crate::code_rule_dsl::facts::vtab::syntax::{Document, Projection, shaped};
        use crate::code_rule_dsl::facts::vtab::LONG_TEXT_NODES;
        use crate::code_rule_dsl::model::FileInput;
        use std::sync::Arc;
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        // The classes run where the join program is the host's Rust: the CPU device, bound here on any machine.
        let _host = rerail_accel::gpu::shared::on_host();
        crate::test_languages();
        // Names past ASCII, texts repeated across nodes (one value a content), an empty document.
        let texts = ["import os\nx = f(1, y=[2, g(3)])  # note\nx = f(1, y=[2, g(3)])\n".to_owned(), String::new(), "class Ç(B):\r\n    def m(self, é):\r    return [é for é in self]".to_owned()];
        let docs: Vec<Document> = texts.iter().enumerate().map(|(at, source)| {
            let path = format!("d{at}.py");
            let text = crate::code_rule_dsl::tape::placed::housed(Arc::new(source.clone().into()));
            let file = FileInput::new(path.clone(), "python".to_owned(), text, None, None, "core").unwrap();
            let facts = match core::build(&file).unwrap() { Built::Facts(f) => Arc::new(f), Built::Unparsed => panic!("{path}") };
            Document { key: (7 + 3 * at) as u32, core: format!("/w#core:{path}"), digest: core::digest(&facts), path, facts, tape: None, guest: None, module: None, unpackaged: false }
        }).collect();
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let content = crate::content_store::ContentStore::open(&std::env::temp_dir().join(format!("rerail-node-text-class-{}-{nonce}.sqlite", std::process::id()))).unwrap();
        let all = shaped(&content, docs, &Projection::core()).unwrap();
        let node = &all.iter().find(|(n, s)| *n == "node" && s.python_batch().is_some()).unwrap().1;
        let nodes = Arc::clone(&all.iter().find(|(n, _)| *n == LONG_TEXT_NODES).expect("the long-text nodes").1);
        assert!(nodes.node_view().is_some(), "the batch's sources are read in place");
        let ids: Vec<i64> = (0..node.len()).map(|r| node.value(r, 1)).collect();
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        db.execute_batch("CREATE TEMP TABLE q (c0);").unwrap();
        for &id in &ids {
            db.execute("INSERT INTO q VALUES (?1)", [id]).unwrap();
        }
        let modules = crate::code_rule_dsl::facts::vtab::Modules::default();
        modules.bind(&db, LONG_TEXT_NODES, Arc::clone(&nodes)).unwrap();
        let q = format!("t:x:{}:{}:i", hex("temp.q"), hex("c0"));
        // The text with its node; the text alone (its rows one a content); the text of every node's parent's child.
        let rules = [(format!("pos {q} v0\nfunc rr_node_text_any v1 v0\nhead v1 v0"), "si"), (format!("pos {q} v0\nfunc rr_node_text_any v1 v0\nhead v1 i:1"), "si")];
        for (k, (rule, types)) in rules.iter().enumerate() {
            let mut got = Vec::new();
            for (device, classes) in [(false, None), (true, Some("on")), (true, Some("check")), (true, Some("off"))] {
                let _switch = classes.filter(|&c| c != "on").map(|c| {
                    use crate::code_rule_dsl::logic::profile;
                    let mut now = (*profile::bound::<profile::Switches>().0).clone();
                    now.push(("RERAIL_JOIN_CLASSES".to_owned(), c.to_owned()));
                    profile::bind(profile::Switches(std::sync::Arc::new(now)))
                });
                db.execute_batch("DROP TABLE IF EXISTS temp.h0; CREATE TEMP TABLE h0 (c0, c1);").unwrap();
                let mut spec = vec!["name node_text_class".to_owned()];
                if device {
                    spec.push("device".into());
                }
                spec.push(format!("rel h0 {types} empty"));
                spec.push(format!("seed 0 {}", hex(rule)));
                super::super::open(&db, &spec.join("\n")).unwrap();
                super::super::run(&db, "node_text_class", 0).unwrap();
                let report = super::take_report();
                if device {
                    let r = report.as_ref().expect("a device report");
                    assert!(r.refused.is_none(), "rule {k} classes {classes:?}: {r:?}");
                    assert_eq!(r.classed > 0, classes == Some("on"), "rule {k} classes {classes:?}: the run by its class: {r:?}");
                    // Its twin's a class job too where checked.
                    assert_eq!(r.class_node_texts > 0, classes != Some("off"), "rule {k} classes {classes:?}: its texts the class's: {r:?}");
                    assert_eq!(r.class_checked > 0, classes == Some("check"), "rule {k} classes {classes:?}: the class held to the program: {r:?}");
                }
                let counts = super::super::step_counts(&db, "node_text_class").unwrap();
                let ranged = super::super::step_ranged(&db, "node_text_class").unwrap();
                let unwalked = super::super::unwalked_steps(&db, "node_text_class").unwrap();
                super::super::close(&db, "node_text_class").unwrap();
                let mut rows: Vec<(String, i64)> = db.prepare("SELECT sym_text(c0), c1 FROM temp.h0").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
                rows.sort_unstable();
                got.push((rows, counts, (ranged, unwalked)));
            }
            assert!(got[0].0.len() > 10, "rule {k}: {} rows", got[0].0.len());
            if k == 1 {
                let mut texts: Vec<&String> = got[0].0.iter().map(|r| &r.0).collect();
                texts.dedup();
                assert_eq!(texts.len(), got[0].0.len(), "rule {k}: one row a text");
            }
            let mut wrong = Vec::new();
            for (who, g) in [("the class's", &got[1]), ("the check's", &got[2])] {
                if g.1 != got[3].1 {
                    wrong.push(format!("{who} counts per step {:?}, the program's {:?}", g.1, got[3].1));
                }
            }
            for (who, g) in [("the class's", &got[1]), ("the check's", &got[2]), ("the program's", &got[3])] {
                if g.0 != got[0].0 {
                    wrong.push(format!("{who} {} rows, the CPU's {}", g.0.len(), got[0].0.len()));
                }
                if let Err(e) = counts_agree(&got[0].1, &g.1, &got[0].2.0, &got[0].2.1) {
                    wrong.push(format!("{who} counts per step: {e}"));
                }
            }
            assert!(wrong.is_empty(), "rule {k}: not the CPU's: {wrong:#?}");
        }
    }

    /// A node's name (`@rr_node_name`, `core_rr::node_name`) is read by the device where its document's source lies: its
    /// kind's flags in its language's table (`view_kind_flags`: `KIND_NAME`, `KIND_VARIABLE`), its text less its spaces
    /// where it holds only a name's bytes. Every node's and line's id is asked: the CPU's rows are the host's reads, and
    /// the device's rows and counts per step are the CPU's (dotted names, an attribute written with spaces, a comment,
    /// a class, a decorator's and a call's chains; lines and comments have none). A batch with names past ASCII is the host's
    /// (Unicode's letters), its rows the same.
    #[test]
    fn a_nodes_name_on_the_device_is_the_hosts() {
        use crate::code_rule_dsl::facts::core::{self, Built};
        use crate::code_rule_dsl::facts::vtab::Source as _;
        use crate::code_rule_dsl::facts::vtab::syntax::{Document, Projection, shaped};
        use crate::code_rule_dsl::facts::vtab::LONG_TEXT_NODES;
        use crate::code_rule_dsl::model::FileInput;
        use std::sync::Arc;
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        crate::test_languages();
        let ascii: &[(&str, &str)] = &[
            ("python", "import os.path\nx = a.b.c  # note\ny = (a\n     . b)\nclass K(B):\n    def m(self, z):\n        return self.z\n"),
            ("python", "@dec.wrap(k)\ndef g(v):\n    return v.u.w(q.r)\n"),
        ];
        let past: &[(&str, &str)] = &[("python", "é = 1\nÇ.x = é\n")];
        for (case, sources, on_device) in [("ASCII", ascii, true), ("past ASCII", past, false)] {
            let docs: Vec<Document> = sources.iter().enumerate().map(|(at, &(lang, source))| {
                let path = format!("d{at}.py");
                let text = crate::code_rule_dsl::tape::placed::housed(Arc::new(source.to_owned().into()));
                let file = FileInput::new(path.clone(), lang.to_owned(), text, None, None, "core").unwrap();
                let facts = match core::build(&file).unwrap() { Built::Facts(f) => Arc::new(f), Built::Unparsed => panic!("{path}") };
                Document { key: (5 + 4 * at) as u32, core: format!("/w#core:{path}"), digest: core::digest(&facts), path, facts, tape: None, guest: None, module: None, unpackaged: false }
            }).collect();
            let line_ids: Vec<i64> = docs.iter().flat_map(|d| {
                let (key, count) = (i64::from(d.key), d.facts.lines.count() as u32);
                (0..=count).map(move |l| key << 32 | i64::from(rerail_clif::ids::LINE_SLOT << rerail_clif::ids::INDEX_BITS | l))
            }).collect();
            let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
            let content = crate::content_store::ContentStore::open(&std::env::temp_dir().join(format!("rerail-node-name-{}-{nonce}.sqlite", std::process::id()))).unwrap();
            let all = shaped(&content, docs, &Projection::core()).unwrap();
            let nodes = Arc::clone(&all.iter().find(|(n, _)| *n == LONG_TEXT_NODES).expect("the long-text nodes").1);
            let ids: Vec<i64> = all.iter().filter(|(n, _)| *n == "node").flat_map(|(_, s)| (0..s.len()).map(|r| s.value(r, 1)).collect::<Vec<_>>()).chain(line_ids.iter().copied()).collect();
            let store = crate::code_rule_dsl::fixtures::temp();
            drop(crate::content_store::ContentStore::open(&store).unwrap());
            let db = Connection::open(&store).unwrap();
            crate::code_rule_dsl::logic::native::register(&db).unwrap();
            crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
            db.execute_batch("CREATE TEMP TABLE q (c0);").unwrap();
            for &id in &ids {
                db.execute("INSERT INTO q VALUES (?1)", [id]).unwrap();
            }
            let modules = crate::code_rule_dsl::facts::vtab::Modules::default();
            modules.bind(&db, LONG_TEXT_NODES, Arc::clone(&nodes)).unwrap();
            let q = format!("t:x:{}:{}:i", hex("temp.q"), hex("c0"));
            let mut want: Vec<(String, i64)> = ids.iter().filter_map(|&id| nodes.node_read("rr_node_name", id, &[]).and_then(|v| match v { rusqlite::types::Value::Text(t) => Some((t, id)), _ => None })).collect();
            want.sort_unstable();
            if on_device {
                for name in ["os.path", "a.b.c", "a.b", "K", "self.z", "dec.wrap", "v.u.w", "q.r"] {
                    assert!(want.iter().any(|(t, _)| t == name), "{case}: the host's names hold {name}: {want:?}");
                }
            }
            let rule = format!("pos {q} v0\nfunc rr_node_name v1 v0\nhead v1 v0");
            let mut got = Vec::new();
            for device in [false, true] {
                db.execute_batch("DROP TABLE IF EXISTS temp.h0; CREATE TEMP TABLE h0 (c0, c1);").unwrap();
                let mut spec = vec!["name node_name".to_owned()];
                if device {
                    spec.push("device".into());
                }
                spec.push("rel h0 si empty".into());
                spec.push(format!("seed 0 {}", hex(&rule)));
                super::super::open(&db, &spec.join("\n")).unwrap();
                super::super::run(&db, "node_name", 0).unwrap();
                let report = super::take_report();
                if device {
                    let r = report.as_ref().expect("a device run");
                    assert_eq!(r.refused.is_none(), on_device, "{case}: on the device: {r:?}");
                }
                let counts = super::super::step_counts(&db, "node_name").unwrap();
                super::super::close(&db, "node_name").unwrap();
                let mut rows: Vec<(String, i64)> = db.prepare("SELECT sym_text(c0), c1 FROM temp.h0").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
                rows.sort_unstable();
                got.push((rows, counts));
            }
            assert_eq!(got[0].0, want, "{case}: the CPU's rows are the host's reads");
            assert_eq!(got[1].0, got[0].0, "{case}: the device's rows are the CPU's");
            if on_device {
                assert_eq!(got[1].1, got[0].1, "{case}: the device's counts per step are the CPU's");
            }
        }
    }

    /// A node's operator at a place (`@rr_node_op_at`, `tree::node_operators`) is read by the device on its tape: its
    /// children by their codes' `KIND_OPERATOR` (its language's `operator` and `operators` fields), each its kind's
    /// name, `""` past its last. Every node's and line's id at places 0 to 2: the CPU's rows are the host's reads, and
    /// the device's rows and counts per step are the CPU's (binary, unary, boolean, comparison chains, `not in`, `is
    /// not`, augmented assignment).
    #[test]
    fn a_nodes_operators_on_the_device_are_the_hosts() {
        use crate::code_rule_dsl::facts::core::{self, Built};
        use crate::code_rule_dsl::facts::vtab::Source as _;
        use crate::code_rule_dsl::facts::vtab::syntax::{Document, Projection, shaped};
        use crate::code_rule_dsl::facts::vtab::LONG_TEXT_NODES;
        use crate::code_rule_dsl::model::FileInput;
        use std::sync::Arc;
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        crate::test_languages();
        let sources = ["x = -a + b * c\nif a < b <= c and not d:\n    pass\n", "y = p not in q or r is not s\nz += 1\nw = a if b else c\n"];
        let docs: Vec<Document> = sources.iter().enumerate().map(|(at, source)| {
            let path = format!("d{at}.py");
            let text = crate::code_rule_dsl::tape::placed::housed(Arc::new(source.to_string().into()));
            let file = FileInput::new(path.clone(), "python".to_owned(), text, None, None, "core").unwrap();
            let facts = match core::build(&file).unwrap() { Built::Facts(f) => Arc::new(f), Built::Unparsed => panic!("{path}") };
            Document { key: (3 + 4 * at) as u32, core: format!("/w#core:{path}"), digest: core::digest(&facts), path, facts, tape: None, guest: None, module: None, unpackaged: false }
        }).collect();
        let line_ids: Vec<i64> = docs.iter().flat_map(|d| {
            let (key, count) = (i64::from(d.key), d.facts.lines.count() as u32);
            (0..=count).map(move |l| key << 32 | i64::from(rerail_clif::ids::LINE_SLOT << rerail_clif::ids::INDEX_BITS | l))
        }).collect();
        // One store, as a run's: the batch's codes' names are interned in the atoms its run's directory holds.
        let store = crate::code_rule_dsl::fixtures::temp();
        let content = crate::content_store::ContentStore::open(&store).unwrap();
        let all = shaped(&content, docs, &Projection::core()).unwrap();
        let nodes = Arc::clone(&all.iter().find(|(n, _)| *n == LONG_TEXT_NODES).expect("the long-text nodes").1);
        let ids: Vec<i64> = all.iter().filter(|(n, _)| *n == "node").flat_map(|(_, s)| (0..s.len()).map(|r| s.value(r, 1)).collect::<Vec<_>>()).chain(line_ids.iter().copied()).collect();
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        db.execute_batch("CREATE TEMP TABLE q (c0);").unwrap();
        for &id in &ids {
            db.execute("INSERT INTO q VALUES (?1)", [id]).unwrap();
        }
        let modules = crate::code_rule_dsl::facts::vtab::Modules::default();
        modules.bind(&db, LONG_TEXT_NODES, Arc::clone(&nodes)).unwrap();
        let q = format!("t:x:{}:{}:i", hex("temp.q"), hex("c0"));
        for i in 0..3i64 {
            let mut want: Vec<(String, i64)> = ids.iter().filter_map(|&id| nodes.node_read("rr_node_op_at", id, &[i]).and_then(|v| match v { rusqlite::types::Value::Text(t) => Some((t, id)), _ => None })).collect();
            want.sort_unstable();
            if i == 0 {
                // (`not d`'s `not` is in no operator field in Python's grammar: no operator of it.)
                for op in ["-", "+", "*", "<", "and", "not in", "or", "is not", "+="] {
                    assert!(want.iter().any(|(t, _)| t == op), "the host's operators hold {op}: {want:?}");
                }
            }
            if i == 1 {
                assert!(want.iter().any(|(t, _)| t == "<="), "a comparison chain's second operator: {want:?}");
            }
            let rule = format!("pos {q} v0\nfunc rr_node_op_at v1 v0 i:{i}\nhead v1 v0");
            let mut got = Vec::new();
            for device in [false, true] {
                db.execute_batch("DROP TABLE IF EXISTS temp.h0; CREATE TEMP TABLE h0 (c0, c1);").unwrap();
                let mut spec = vec!["name node_op".to_owned()];
                if device {
                    spec.push("device".into());
                }
                spec.push("rel h0 si empty".into());
                spec.push(format!("seed 0 {}", hex(&rule)));
                super::super::open(&db, &spec.join("\n")).unwrap();
                super::super::run(&db, "node_op", 0).unwrap();
                let report = super::take_report();
                if device {
                    let r = report.as_ref().expect("a device run");
                    assert!(r.refused.is_none(), "place {i}: on the device: {r:?}");
                }
                let counts = super::super::step_counts(&db, "node_op").unwrap();
                super::super::close(&db, "node_op").unwrap();
                let mut rows: Vec<(String, i64)> = db.prepare("SELECT sym_text(c0), c1 FROM temp.h0").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
                rows.sort_unstable();
                got.push((rows, counts));
            }
            assert_eq!(got[0].0, want, "place {i}: the CPU's rows are the host's reads");
            assert_eq!(got[1].0, got[0].0, "place {i}: the device's rows are the CPU's");
            assert_eq!(got[1].1, got[0].1, "place {i}: the device's counts per step are the CPU's");
        }
    }

    /// This binary's reader of values (the engine's is W's, which the boot installs above this crate): a value of
    /// each tape position's own but every fourth's (none), every fifth's past ASCII, every seventh's read twice (its
    /// last), and a followed reading left out.
    struct TestValues;

    impl crate::code_rule_dsl::facts::core::ValueReader for TestValues {
        fn values(&self, _: &crate::code_rule_dsl::tape::TapeDoc, _: &dyn crate::code_rule_dsl::facts::core::SourceFile, _: bool, _: bool, each: &mut dyn FnMut(bool, u32, Option<String>, &[&'static str])) {
            for x in 0..400u32 {
                if x % 4 == 1 {
                    each(false, x, None, &[]);
                    continue;
                }
                each(false, x, Some(if x % 5 == 0 { format!("é{x}") } else { format!("v{x}") }), &[]);
                each(true, x, Some(format!("followed{x}")), &[]);
                if x % 7 == 0 {
                    each(false, x, Some(format!("again{x}")), &[]);
                }
            }
        }
    }

    /// A node's value (`@rr_node_value`, `value`'s answer) is read by the device in its document's values
    /// (`ViewDoc::values`, `view_value`), the run the host's read reads too: every node's and line's id, the CPU's rows
    /// are the host's reads, and the device's rows and counts per step are the CPU's; none for a node with no value.
    #[test]
    fn a_nodes_value_on_the_device_is_the_hosts() {
        use crate::code_rule_dsl::facts::core::{self, Built};
        use crate::code_rule_dsl::facts::vtab::Source as _;
        use crate::code_rule_dsl::facts::vtab::syntax::{Document, Projection, VALUE_REQ, shaped};
        use crate::code_rule_dsl::facts::vtab::LONG_TEXT_NODES;
        use crate::code_rule_dsl::model::FileInput;
        use std::sync::Arc;
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        crate::test_languages();
        core::install_value_reader(&TestValues);
        let sources = ["x = -a + b * c\nif a < b <= c and not d:\n    pass\n", "y = p not in q or r is not s\nz += 1\nw = a if b else c\n"];
        let docs: Vec<Document> = sources.iter().enumerate().map(|(at, source)| {
            let path = format!("d{at}.py");
            let text = crate::code_rule_dsl::tape::placed::housed(Arc::new(source.to_string().into()));
            let file = FileInput::new(path.clone(), "python".to_owned(), text, None, None, "core").unwrap();
            let (Built::Facts(facts), Some(tape)) = core::build_with_tape(&file, true).unwrap() else { panic!("{path}") };
            let facts = Arc::new(facts);
            Document { key: (3 + 4 * at) as u32, core: format!("/w#core:{path}"), digest: core::digest(&facts), path, facts, tape: Some((tape, Arc::new(file))), guest: None, module: None, unpackaged: false }
        }).collect();
        let line_ids: Vec<i64> = docs.iter().flat_map(|d| {
            let (key, count) = (i64::from(d.key), d.facts.lines.count() as u32);
            (0..=count).map(move |l| key << 32 | i64::from(rerail_clif::ids::LINE_SLOT << rerail_clif::ids::INDEX_BITS | l))
        }).collect();
        // One store, as a run's: the batch's values are interned in the atoms its run's directory holds.
        let store = crate::code_rule_dsl::fixtures::temp();
        let content = crate::content_store::ContentStore::open(&store).unwrap();
        let projection = Projection { derived: [VALUE_REQ.to_owned()].into_iter().collect(), ..Projection::core() };
        let all = shaped(&content, docs, &projection).unwrap();
        let nodes = Arc::clone(&all.iter().find(|(n, _)| *n == LONG_TEXT_NODES).expect("the long-text nodes").1);
        let ids: Vec<i64> = all.iter().filter(|(n, _)| *n == "node").flat_map(|(_, s)| (0..s.len()).map(|r| s.value(r, 1)).collect::<Vec<_>>()).chain(line_ids.iter().copied()).collect();
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        db.execute_batch("CREATE TEMP TABLE q (c0);").unwrap();
        for &id in &ids {
            db.execute("INSERT INTO q VALUES (?1)", [id]).unwrap();
        }
        let modules = crate::code_rule_dsl::facts::vtab::Modules::default();
        modules.bind(&db, LONG_TEXT_NODES, Arc::clone(&nodes)).unwrap();
        let q = format!("t:x:{}:{}:i", hex("temp.q"), hex("c0"));
        let mut want: Vec<(String, i64)> = ids.iter().filter_map(|&id| nodes.node_read("rr_node_value", id, &[]).and_then(|v| match v { rusqlite::types::Value::Text(t) => Some((t, id)), _ => None })).collect();
        want.sort_unstable();
        assert!(want.iter().any(|(t, _)| t.starts_with('é')) && want.iter().any(|(t, _)| t.starts_with("again")) && want.iter().any(|(t, _)| t.starts_with('v')), "the host's values: {want:?}");
        assert!(!want.iter().any(|(t, _)| t.starts_with("followed")) && want.len() < ids.len(), "a followed reading is none, and a node with none has no row: {want:?}");
        let rule = format!("pos {q} v0\nfunc rr_node_value v1 v0\nhead v1 v0");
        let mut got = Vec::new();
        for device in [false, true] {
            db.execute_batch("DROP TABLE IF EXISTS temp.h0; CREATE TEMP TABLE h0 (c0, c1);").unwrap();
            let mut spec = vec!["name node_value".to_owned()];
            if device {
                spec.push("device".into());
            }
            spec.push("rel h0 si empty".into());
            spec.push(format!("seed 0 {}", hex(&rule)));
            super::super::open(&db, &spec.join("\n")).unwrap();
            super::super::run(&db, "node_value", 0).unwrap();
            let report = super::take_report();
            if device {
                let r = report.as_ref().expect("a device run");
                assert!(r.refused.is_none(), "on the device: {r:?}");
            }
            let counts = super::super::step_counts(&db, "node_value").unwrap();
            super::super::close(&db, "node_value").unwrap();
            let mut rows: Vec<(String, i64)> = db.prepare("SELECT sym_text(c0), c1 FROM temp.h0").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
            rows.sort_unstable();
            got.push((rows, counts));
        }
        assert_eq!(got[0].0, want, "the CPU's rows are the host's reads");
        assert_eq!(got[1].0, got[0].0, "the device's rows are the CPU's");
        assert_eq!(got[1].1, got[0].1, "the device's counts per step are the CPU's");
    }

    /// A join's stage that makes its head's node texts (`mj::ARITH_NODE_TEXT`) past the text arena's first room
    /// (`mj::ARENA_START`): its phase parks, the host maps the arena further, and its scatter runs again, each of its
    /// groups (`phase_texts`), in the same program. Its texts were not among those run again (only a row text's
    /// were): the program went on with no groups and was left undone, its stratum on the CPU (2026-11-30, the
    /// device-addresses rule over `kotlin_aot`'s tier2.rs).
    #[test]
    fn a_stages_node_texts_past_the_arena_run_again_in_one_program() {
        use crate::code_rule_dsl::facts::core::{self, Built};
        use crate::code_rule_dsl::facts::vtab::Source as _;
        use crate::code_rule_dsl::facts::vtab::syntax::{Document, Projection, shaped};
        use crate::code_rule_dsl::facts::vtab::LONG_TEXT_NODES;
        use crate::code_rule_dsl::model::FileInput;
        use std::sync::Arc;
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        crate::test_languages();
        // Its nodes' texts past the arena's 64 KB: the module's (the whole source), each statement's, each call's.
        let source: String = (0..1500).map(|i| format!("x{i} = f({i}, 'a text of row {i}')\n")).collect();
        let text = crate::code_rule_dsl::tape::placed::housed(Arc::new(source.into()));
        let file = FileInput::new("big.py".to_owned(), "python".to_owned(), text, None, None, "core").unwrap();
        let facts = match core::build(&file).unwrap() { Built::Facts(f) => Arc::new(f), Built::Unparsed => panic!("big.py") };
        let doc = Document { key: 7, core: "/w#core:big.py".to_owned(), digest: core::digest(&facts), path: "big.py".to_owned(), facts, tape: None, guest: None, module: None, unpackaged: false };
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let content = crate::content_store::ContentStore::open(&std::env::temp_dir().join(format!("rerail-node-text-arena-{}-{nonce}.sqlite", std::process::id()))).unwrap();
        let all = shaped(&content, vec![doc], &Projection::core()).unwrap();
        let node = &all.iter().find(|(n, s)| *n == "node" && s.python_batch().is_some()).unwrap().1;
        let nodes = Arc::clone(&all.iter().find(|(n, _)| *n == LONG_TEXT_NODES).expect("the long-text nodes").1);
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        db.execute_batch("CREATE TEMP TABLE q (c0);").unwrap();
        let mut bytes = 0usize;
        for r in 0..node.len() {
            let id = node.value(r, 1);
            db.execute("INSERT INTO q VALUES (?1)", [id]).unwrap();
            if let Some(rusqlite::types::Value::Text(t)) = nodes.node_read("rr_node_text_any", id, &[]) {
                bytes += t.len();
            }
        }
        assert!(bytes > 2 * crate::code_rule_dsl::transducer::packed::metal_join::ARENA_START, "{bytes} bytes of node texts");
        let modules = crate::code_rule_dsl::facts::vtab::Modules::default();
        modules.bind(&db, LONG_TEXT_NODES, Arc::clone(&nodes)).unwrap();
        let q = format!("t:x:{}:{}:i", hex("temp.q"), hex("c0"));
        // h0(t, n) :- q(n), t = rr_node_text_any(n).
        let rule = format!("pos {q} v0\nfunc rr_node_text_any v1 v0\nhead v1 v0");
        // Both of decision 0735's ways: a head's made texts found on the device (the default) or named by the host.
        for heads in ["found", "named"] {
            let _heads = crate::code_rule_dsl::logic::plan::corpus::switches::set(&[("RERAIL_TEXT_HEADS", heads)]);
            let mut got = Vec::new();
            for device in [false, true] {
                db.execute_batch("DROP TABLE IF EXISTS temp.h0; CREATE TEMP TABLE h0 (c0, c1);").unwrap();
                let mut spec = vec!["name node_text_arena".to_owned()];
                if device {
                    spec.push("device".into());
                }
                spec.push("rel h0 si empty".into());
                spec.push(format!("seed 0 {}", hex(&rule)));
                super::super::open(&db, &spec.join("\n")).unwrap();
                super::super::run(&db, "node_text_arena", 0).unwrap();
                let report = super::take_report();
                super::super::close(&db, "node_text_arena").unwrap();
                if device {
                    let r = report.as_ref().expect("a device run");
                    assert!(r.refused.is_none(), "read on the device: {r:?}");
                    // The texts made in the join: its stage's where the host names heads' texts, a copy stage's where
                    // they are found (decision 0735: the arena one value a content, `device_call`), or its class's
                    // NodeText part where the run is a class job (decision 0724's class rounds).
                    let stages = if heads == "named" { 1 } else { 2 };
                    assert!(r.stages == stages || (r.classed == 1 && r.class_node_texts == 1), "heads {heads}: the texts made in the join's stage: {r:?}");
                    // One program, and its naming program's (`Report::named`).
                    assert!(r.remaps >= 1 && r.reruns == 0 && r.arena_reruns == 0 && r.programs == 1 + r.named, "the arena grown in the one program: {r:?}");
                }
                let mut rows: Vec<(String, i64)> = db.prepare("SELECT sym_text(c0), c1 FROM temp.h0").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
                rows.sort_unstable();
                got.push(rows);
            }
            assert!(got[0].len() > 4000, "{} rows", got[0].len());
            assert_eq!(got[1], got[0], "heads {heads}: the device's rows are the CPU's");
        }
    }

    /// `child` probed by its parent is walked on the tape (`by_parent`) over a chunk's documents and the tape values
    /// admitted after them (decision 0431 §8), whose directory is in row order: the chunk's documents, then the
    /// values', so not in key order where a value's key is below the chunk's. A parent's document is found by its key
    /// through the directory's key order (`ViewDir::by_key`); bisected in row order, a value's parents found no
    /// document and had no children (t50 step 9, Metal at 512 MB: `tp_ident` and `tp_list`, 9 rows each).
    #[test]
    fn a_childs_parent_walk_finds_the_values_admitted_below_the_chunks_keys() {
        use crate::code_rule_dsl::facts::core::{self, Built};
        use crate::code_rule_dsl::facts::nearest::Binding;
        use crate::code_rule_dsl::facts::vtab::Source as _;
        use crate::code_rule_dsl::facts::vtab::syntax::values::{Layered, Values};
        use crate::code_rule_dsl::facts::vtab::syntax::{Document, Grower, Matchers, Projection};
        use crate::code_rule_dsl::model::FileInput;
        use std::collections::HashMap;
        use std::sync::Arc;
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        crate::test_languages();
        let doc = |key: u32, source: &str| {
            let path = format!("d{key}.py");
            let file = FileInput::new(path.clone(), "python".to_owned(), Arc::new(source.to_owned().into()), None, None, "core").unwrap();
            let facts = match core::build(&file).unwrap() { Built::Facts(f) => Arc::new(f), Built::Unparsed => panic!("{path}") };
            Document { key, core: format!("/w#core:{path}"), digest: core::digest(&facts), path, facts, tape: None, guest: None, module: None, unpackaged: false }
        };
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let content = crate::content_store::ContentStore::open(&std::env::temp_dir().join(format!("rerail-child-walk-{}-{nonce}.sqlite", std::process::id()))).unwrap();
        let tests = Arc::new(crate::code_rule_dsl::logic::strings::Vocabulary::default());
        let projection = Projection::core();
        let chunk = vec![doc(20, "import os\nx = f(1, y=[2, g(3)])\n"), doc(23, "class C(B):\n    def m(self, a, *b):\n        return [a for a in b]\n")];
        let (sources, mut grower) = Grower::start(&content, chunk, &[], &Matchers::default(), &tests, Binding::Cpu, &projection, &HashMap::new()).unwrap();
        let values = Arc::new(Values::default());
        // A tape value whose key is below the chunk's: its rows past theirs, its document before theirs by key.
        let admitted = grower.admit(&content, vec![doc(5, "def v(p, q=[1, 2]):\n    return h(p, *q)\n")], &[], &tests, Binding::Cpu, &projection).unwrap();
        values.add(&[5], &[], admitted);
        let base = sources.iter().find(|(n, _)| n == "child").expect("the chunk's child view").1.clone();
        let chunk_rows = base.len();
        let child: Arc<dyn crate::code_rule_dsl::facts::vtab::Source> = Arc::new(Layered::new("child", base, Arc::clone(&values)));
        assert!(child.device_view().is_some(), "the chunk's and the value's views read in place");
        let rows: Vec<(i64, i64, i64)> = (0..child.len()).map(|r| (child.value(r, 0), child.value(r, 1), child.value(r, 2))).collect();
        let mut parents: Vec<i64> = rows.iter().map(|r| r.0).collect();
        parents.sort_unstable();
        parents.dedup();
        let mut want = rows.clone();
        want.sort_unstable();
        // The value's rows are past the chunk's (a node's cell names its document by its page, not its high word:
        // decision 0724 §9).
        assert!(rows.len() > chunk_rows + 5, "the value's children: {want:x?}");
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        db.execute_batch("CREATE TEMP TABLE q (c0);").unwrap();
        for &p in &parents {
            db.execute("INSERT INTO q VALUES (?1)", [p]).unwrap();
        }
        super::super::hold_source(&db, "child_t", Arc::clone(&child), b"iii".to_vec());
        let q = format!("t:x:{}:{}:i", hex("temp.q"), hex("c0"));
        let c = format!("r:{}", hex("child_t"));
        // h0(p, n, i) :- q(p), child(p, n, i): by the parent.
        let rule = format!("pos {q} v0\npos {c} v0 v1 v2\nhead v0 v1 v2");
        for device in [false, true] {
            db.execute_batch("DROP TABLE IF EXISTS temp.h0; CREATE TEMP TABLE h0 (c0, c1, c2);").unwrap();
            let mut spec = vec!["name child_walk".to_owned()];
            if device {
                spec.push("device".into());
            }
            spec.push("rel h0 iii empty".into());
            spec.push(format!("seed 0 {}", hex(&rule)));
            super::super::open(&db, &spec.join("\n")).unwrap();
            super::super::run(&db, "child_walk", 0).unwrap();
            let report = super::take_report();
            super::super::close(&db, "child_walk").unwrap();
            if device {
                let r = report.as_ref().expect("a device run");
                assert!(r.refused.is_none(), "walked on the tape: {r:?}");
            }
            let mut got: Vec<(i64, i64, i64)> = db.prepare("SELECT c0, c1, c2 FROM temp.h0").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap().map(Result::unwrap).collect();
            got.sort_unstable();
            assert_eq!(got, want, "device {device}: every parent's children, the value's too");
        }
        // By the parent and the place too (`child(p, n, i)` with `p` and `i` bound): the parent's children walked, the
        // place checked on each, no index of the view built; every second row's pair asked.
        db.execute_batch("CREATE TEMP TABLE q2 (c0, c1);").unwrap();
        let asked: Vec<(i64, i64, i64)> = rows.iter().step_by(2).copied().collect();
        for r in &asked {
            db.execute("INSERT INTO q2 VALUES (?1, ?2)", [r.0, r.2]).unwrap();
        }
        let mut want2 = asked;
        want2.sort_unstable();
        want2.dedup();
        let q2 = format!("t:x:{}:{}:ii", hex("temp.q2"), hex("c0, c1"));
        let rule = format!("pos {q2} v0 v2\npos {c} v0 v1 v2\nhead v0 v1 v2");
        for device in [false, true] {
            db.execute_batch("DROP TABLE IF EXISTS temp.h1; CREATE TEMP TABLE h1 (c0, c1, c2);").unwrap();
            let mut spec = vec!["name child_place".to_owned()];
            if device {
                spec.push("device".into());
            }
            spec.push("rel h1 iii empty".into());
            spec.push(format!("seed 0 {}", hex(&rule)));
            super::super::open(&db, &spec.join("\n")).unwrap();
            super::super::run(&db, "child_place", 0).unwrap();
            let report = super::take_report();
            super::super::close(&db, "child_place").unwrap();
            if device {
                let r = report.as_ref().expect("a device run");
                assert!(r.refused.is_none(), "walked on the tape: {r:?}");
                assert_eq!(r.sorts, 0, "no index of the view built: {r:?}");
            }
            let mut got: Vec<(i64, i64, i64)> = db.prepare("SELECT c0, c1, c2 FROM temp.h1").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap().map(Result::unwrap).collect();
            got.sort_unstable();
            got.dedup();
            assert_eq!(got, want2, "device {device}: each asked parent's child at its place");
        }
    }

    /// `field` probed by its parent and its field (`field(p, f, c)` by `p` and `f`) walks the parent's fielded tape
    /// children (walk 6, `view_field_first`, `view_field_next`), the field checked on each; by its child and its field,
    /// the child's one field row (`view_field_row`). Neither builds an index of the view (7.6 M rows each on `all`);
    /// the device's rows are the CPU's, every asked pair's and none else.
    #[test]
    fn a_field_probed_by_its_parent_or_child_is_walked_not_indexed() {
        use crate::code_rule_dsl::facts::core::{self, Built};
        use crate::code_rule_dsl::facts::nearest::Binding;
        use crate::code_rule_dsl::facts::vtab::syntax::{Document, Grower, Matchers, Projection};
        use crate::code_rule_dsl::model::FileInput;
        use std::collections::HashMap;
        use std::sync::Arc;
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        crate::test_languages();
        let doc = |key: u32, source: &str| {
            let path = format!("d{key}.py");
            let file = FileInput::new(path.clone(), "python".to_owned(), Arc::new(source.to_owned().into()), None, None, "core").unwrap();
            let facts = match core::build(&file).unwrap() { Built::Facts(f) => Arc::new(f), Built::Unparsed => panic!("{path}") };
            Document { key, core: format!("/w#core:{path}"), digest: core::digest(&facts), path, facts, tape: None, guest: None, module: None, unpackaged: false }
        };
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let content = crate::content_store::ContentStore::open(&std::env::temp_dir().join(format!("rerail-field-walk-{}-{nonce}.sqlite", std::process::id()))).unwrap();
        let tests = Arc::new(crate::code_rule_dsl::logic::strings::Vocabulary::default());
        let chunk = vec![doc(20, "import os\nx = f(1, y=[2, g(3)])\nz = a.b(c=d)\n"), doc(23, "class C(B):\n    def m(self, a, *b):\n        return [a for a in b if a.k]\n")];
        let (sources, _) = Grower::start(&content, chunk, &[], &Matchers::default(), &tests, Binding::Cpu, &Projection::core(), &HashMap::new()).unwrap();
        let field = sources.iter().find(|(n, _)| n == "field").expect("the chunk's field view").1.clone();
        assert!(field.device_view().is_some(), "the field view read in place");
        let rows: Vec<(i64, i64, i64)> = (0..field.len()).map(|r| (field.value(r, 0), field.value(r, 1), field.value(r, 2))).collect();
        assert!(rows.len() > 10, "{rows:x?}");
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        super::super::hold_source(&db, "field_t", Arc::clone(&field), b"iii".to_vec());
        let f = format!("r:{}", hex("field_t"));
        // Every row's pair asked, and pairs of no row: a parent with another field, a child with another field.
        db.execute_batch("CREATE TEMP TABLE q (c0, c1);").unwrap();
        for (i, r) in rows.iter().enumerate() {
            let other = rows[(i + 1) % rows.len()].1;
            for (by, f) in [(r.0, r.1), (r.2, r.1), (r.0, other), (r.2, other)] {
                db.execute("INSERT INTO q VALUES (?1, ?2)", [by, f]).unwrap();
            }
        }
        // Each document's root as the parent, with every field: its rows are its own fielded tape children, walked
        // as any parent's where every numbered node's tape parent is numbered (`ViewDoc::parented`), not its
        // document's every row (`rf_param_site`'s module-level scopes).
        let node = sources.iter().find(|(n, _)| n == "node").expect("the chunk's node view").1.clone();
        let mut roots: HashMap<i64, (i64, i64)> = HashMap::new();
        for r in 0..node.len() {
            let (d, n, span) = (node.value(r, 0), node.value(r, 1), node.value(r, 4) - node.value(r, 3));
            if roots.get(&d).is_none_or(|&(_, s)| span > s) {
                roots.insert(d, (n, span));
            }
        }
        assert_eq!(roots.len(), 2, "both documents' roots");
        let fields: std::collections::BTreeSet<i64> = rows.iter().map(|r| r.1).collect();
        for &(root, _) in roots.values() {
            for &f in &fields {
                db.execute("INSERT INTO q VALUES (?1, ?2)", [root, f]).unwrap();
            }
        }
        let q = format!("t:x:{}:{}:ii", hex("temp.q"), hex("c0, c1"));
        for (name, rule, want) in [
            // h0(p, f, c) :- q(p, f), field(p, f, c): by the parent and the field.
            ("by_parent", format!("pos {q} v0 v1\npos {f} v0 v1 v2\nhead v0 v1 v2"), rows.clone()),
            // h0(p, f, c) :- q(c, f), field(p, f, c): by the child and the field.
            ("by_child", format!("pos {q} v2 v1\npos {f} v0 v1 v2\nhead v0 v1 v2"), rows.clone()),
        ] {
            let mut want = want;
            want.sort_unstable();
            want.dedup();
            for device in [false, true] {
                db.execute_batch("DROP TABLE IF EXISTS temp.h0; CREATE TEMP TABLE h0 (c0, c1, c2);").unwrap();
                let mut spec = vec![format!("name field_{name}")];
                if device {
                    spec.push("device".into());
                }
                spec.push("rel h0 iii empty".into());
                spec.push(format!("seed 0 {}", hex(&rule)));
                super::super::open(&db, &spec.join("\n")).unwrap();
                super::super::run(&db, &format!("field_{name}"), 0).unwrap();
                let report = super::take_report();
                super::super::close(&db, &format!("field_{name}")).unwrap();
                if device {
                    let r = report.as_ref().expect("a device run");
                    assert!(r.refused.is_none(), "{name}: on the device: {r:?}");
                    assert_eq!(r.sorts, 0, "{name}: no index of the view built: {r:?}");
                }
                let mut got: Vec<(i64, i64, i64)> = db.prepare("SELECT c0, c1, c2 FROM temp.h0").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap().map(Result::unwrap).collect();
                got.sort_unstable();
                got.dedup();
                assert_eq!(got, want, "{name}, device {device}: each asked pair's rows");
            }
        }
    }

    /// A view chosen by a constant (`child … WHERE idx = 0`) is its source read in place, the constant a key of the
    /// stage's (decision 0353 step 6, `reads_source`): nothing uploaded, scanned (an index of the constant's column)
    /// or probed by its parent (its children walked on the tape, each checked against it), the CPU's rows.
    #[test]
    fn a_view_chosen_by_constants_is_read_in_place() {
        use crate::code_rule_dsl::facts::core::{self, Built};
        use crate::code_rule_dsl::facts::vtab::syntax::{Document, sources};
        use crate::code_rule_dsl::model::FileInput;
        use std::sync::Arc;
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        crate::test_languages();
        let texts = ["import os\nx = f(1, y=[2, g(3)])\n", "class C(B):\n    def m(self, a, *b):\n        return [a for a in b if a]\n", "", "@d\ndef g():\n    try:\n        h(1, 2)\n    except E as e:\n        raise\n"];
        let docs: Vec<Document> = texts.iter().enumerate().map(|(at, source)| {
            let path = format!("d{at}.py");
            let file = FileInput::new(path.clone(), "python".to_owned(), Arc::new((*source).to_owned().into()), None, None, "core").unwrap();
            let facts = match core::build(&file).unwrap() { Built::Facts(f) => Arc::new(f), Built::Unparsed => panic!("{path}") };
            Document { key: (7 + 3 * at) as u32, core: format!("/w#core:{path}"), digest: core::digest(&facts), path, facts, tape: None, guest: None, module: None, unpackaged: false }
        }).collect();
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let content = crate::content_store::ContentStore::open(&std::env::temp_dir().join(format!("rerail-filtered-view-{}-{nonce}.sqlite", std::process::id()))).unwrap();
        let all = sources(&content, docs).unwrap();
        let child = Arc::clone(&all.iter().find(|(n, s)| *n == "child" && s.python_batch().is_some()).unwrap().1);
        assert!(child.device_view().is_some(), "the batch's views are read in place");
        let names = child.columns();
        assert_eq!(names, ["p", "c", "idx"]);
        // The host's rows: each first child, with its parent.
        let mut want: Vec<(i64, i64)> = (0..child.len()).filter(|&r| child.value(r, 2) == 0).map(|r| (child.value(r, 0), child.value(r, 1))).collect();
        want.sort_unstable();
        assert!(want.len() > 20 && want.len() < child.len(), "{} of {} rows", want.len(), child.len());
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        let modules = crate::code_rule_dsl::facts::vtab::Modules::default();
        modules.bind(&db, "child_t", Arc::clone(&child)).unwrap();
        db.execute_batch("CREATE TEMP TABLE q (c0);").unwrap();
        let mut parents: Vec<i64> = want.iter().map(|r| r.0).collect();
        parents.dedup();
        for &p in &parents {
            db.execute("INSERT INTO q VALUES (?1)", [p]).unwrap();
        }
        let q = format!("t:d:{}:{}:i", hex("temp.q"), hex("c0"));
        let firsts = format!("t:d:{}:{}:ii", hex("main.child_t WHERE idx = 0"), hex("p, c"));
        // Scanned: h0(p, c) :- child(p, c, 0). Probed by the parent: h0(p, c) :- q(p), child(p, c, 0).
        for (how, rule) in [("scanned", format!("pos {firsts} v0 v1\nhead v0 v1")), ("by its parent", format!("pos {q} v0\npos {firsts} v0 v1\nhead v0 v1"))] {
            let mut got = Vec::new();
            for device in [false, true] {
                db.execute_batch("DROP TABLE IF EXISTS temp.h0; CREATE TEMP TABLE h0 (c0, c1);").unwrap();
                let mut spec = vec!["name filtered_test".to_owned()];
                if device {
                    spec.push("device".into());
                }
                spec.push("rel h0 ii empty".into());
                spec.push(format!("seed 0 {}", hex(&rule)));
                super::super::open(&db, &spec.join("\n")).unwrap();
                super::super::run(&db, "filtered_test", 0).unwrap();
                let report = super::take_report();
                super::super::close(&db, "filtered_test").unwrap();
                if device {
                    let r = report.as_ref().expect("a device run");
                    assert!(r.refused.is_none(), "{how}: {r:?}");
                    // Nothing is uploaded: the device has no upload of a relation (decision 0353 step 6, row 5).
                }
                let mut rows: Vec<(i64, i64)> = db.prepare("SELECT c0, c1 FROM temp.h0").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
                rows.sort_unstable();
                got.push(rows);
            }
            assert_eq!(got[0], want, "{how}: the CPU's rows are the host's");
            assert_eq!(got[1], want, "{how}: the device's rows are the CPU's");
        }
        // Every child probed by its parent alone, each document's root among the parents: the parent is the walk's
        // only key, known by its making (`parent_known`), and a root's children are walked as any parent's where every
        // numbered node's parent is numbered (`ViewDoc::parented`), else its document's rows, each tested.
        let mut all: Vec<(i64, i64)> = (0..child.len()).map(|r| (child.value(r, 0), child.value(r, 1))).collect();
        all.sort_unstable();
        let mut parents: Vec<i64> = all.iter().map(|r| r.0).collect();
        parents.dedup();
        let roots = parents.iter().filter(|&&p| !all.iter().any(|r| r.1 == p)).count();
        assert!(roots >= 3, "the documents' roots are parents: {roots}");
        db.execute_batch("DELETE FROM temp.q;").unwrap();
        for &p in &parents {
            db.execute("INSERT INTO q VALUES (?1)", [p]).unwrap();
        }
        let every = format!("t:d:{}:{}:ii", hex("main.child_t"), hex("p, c"));
        let rule = format!("pos {q} v0\npos {every} v0 v1\nhead v0 v1");
        for device in [false, true] {
            db.execute_batch("DROP TABLE IF EXISTS temp.h0; CREATE TEMP TABLE h0 (c0, c1);").unwrap();
            let mut spec = vec!["name every_child_test".to_owned()];
            if device {
                spec.push("device".into());
            }
            spec.push("rel h0 ii empty".into());
            spec.push(format!("seed 0 {}", hex(&rule)));
            super::super::open(&db, &spec.join("\n")).unwrap();
            super::super::run(&db, "every_child_test", 0).unwrap();
            let report = super::take_report();
            super::super::close(&db, "every_child_test").unwrap();
            if device {
                let r = report.as_ref().expect("a device run");
                assert!(r.refused.is_none(), "every child by its parent: {r:?}");
            }
            let mut rows: Vec<(i64, i64)> = db.prepare("SELECT c0, c1 FROM temp.h0").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
            rows.sort_unstable();
            assert_eq!(rows, all, "every child by its parent (device {device}): the host's rows");
        }
    }

    /// A view read in place runs by its class's view parts (`rerail_join_classes::view`): the `has` axis walked on the
    /// tape by the node and by the ancestor, semi- and anti-joined, and a layered `child` (a tape value's rows past the
    /// chunk's) walked by its parent; the rows the CPU's and each step's counts the program's, by its class (`on`),
    /// beside the program (`check`) and by the program alone (`off`).
    #[test]
    fn a_views_class_is_the_cpus_and_the_programs() {
        // The walk's run (no device) by setfix's class too: its views read in place through the walk's reads.
        use crate::code_rule_dsl::facts::core::{self, Built};
        use crate::code_rule_dsl::facts::nearest::Binding;
        use crate::code_rule_dsl::facts::vtab::Source as _;
        use crate::code_rule_dsl::facts::vtab::syntax::values::{Layered, Values};
        use crate::code_rule_dsl::facts::vtab::syntax::within::{Axis, Within};
        use crate::code_rule_dsl::facts::vtab::syntax::{Document, Grower, Matchers, Projection, sources};
        use crate::code_rule_dsl::model::FileInput;
        use std::collections::HashMap;
        use std::sync::Arc;
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        // The classes run where the join program is the host's Rust: the CPU device, bound here on any machine.
        let _host = rerail_accel::gpu::shared::on_host();
        crate::test_languages();
        let doc = |key: u32, source: &str| {
            let path = format!("d{key}.py");
            let file = FileInput::new(path.clone(), "python".to_owned(), Arc::new(source.to_owned().into()), None, None, "core").unwrap();
            let facts = match core::build(&file).unwrap() { Built::Facts(f) => Arc::new(f), Built::Unparsed => panic!("{path}") };
            Document { key, core: format!("/w#core:{path}"), digest: core::digest(&facts), path, facts, tape: None, guest: None, module: None, unpackaged: false }
        };
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let content = crate::content_store::ContentStore::open(&std::env::temp_dir().join(format!("rerail-view-class-{}-{nonce}.sqlite", std::process::id()))).unwrap();
        // The `has` axis of a batch, every other kind.
        let texts = ["import os\nx = f(1, y=[2, g(3)])\n", "class C(B):\n    def m(self, a, *b):\n        return [a for a in b if a]\n", "", "@d\ndef g():\n    try:\n        h(1)\n    except E as e:\n        raise\n"];
        let all = sources(&content, texts.iter().enumerate().map(|(at, t)| doc((7 + 3 * at) as u32, t)).collect()).unwrap();
        let node = &all.iter().find(|(n, s)| *n == "node" && s.python_batch().is_some()).unwrap().1;
        let batch = node.python_batch().expect("the batch");
        let mut kinds: Vec<i64> = (0..node.len()).map(|r| node.value(r, 2)).collect();
        kinds.sort_unstable();
        kinds.dedup();
        let kinds: Vec<i64> = kinds.into_iter().step_by(2).collect();
        let has: Arc<dyn crate::code_rule_dsl::facts::vtab::Source> = Arc::new(Within::axis(Arc::clone(&batch), Axis::Has, &kinds, Binding::Cpu));
        assert!(has.has_walk().is_some(), "the batch's axis is read in place");
        let ids: Vec<i64> = (0..node.len()).map(|r| node.value(r, 1)).collect();
        // A layered `child`: a chunk's, and a tape value's whose key is below the chunk's.
        let tests = Arc::new(crate::code_rule_dsl::logic::strings::Vocabulary::default());
        let projection = Projection::core();
        let chunk = vec![doc(20, "import os\nx = f(1, y=[2, g(3)])\n"), doc(23, "class C(B):\n    def m(self, a, *b):\n        return [a for a in b]\n")];
        let (chunked, mut grower) = Grower::start(&content, chunk, &[], &Matchers::default(), &tests, Binding::Cpu, &projection, &HashMap::new()).unwrap();
        let values = Arc::new(Values::default());
        let admitted = grower.admit(&content, vec![doc(5, "def v(p, q=[1, 2]):\n    return h(p, *q)\n")], &[], &tests, Binding::Cpu, &projection).unwrap();
        values.add(&[5], &[], admitted);
        let base = chunked.iter().find(|(n, _)| n == "child").expect("the chunk's child view").1.clone();
        let child: Arc<dyn crate::code_rule_dsl::facts::vtab::Source> = Arc::new(Layered::new("child", base, Arc::clone(&values)));
        assert!(child.device_view().is_some(), "the layered child is read in place");
        let mut cids: Vec<i64> = (0..child.len()).flat_map(|r| [child.value(r, 0), child.value(r, 1)]).collect();
        cids.sort_unstable();
        cids.dedup();
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        db.execute_batch("CREATE TEMP TABLE q (c0); CREATE TEMP TABLE p (c0);").unwrap();
        for &id in &ids {
            db.execute("INSERT INTO q VALUES (?1)", [id]).unwrap();
        }
        for &id in &cids {
            db.execute("INSERT INTO p VALUES (?1)", [id]).unwrap();
        }
        super::super::hold_source(&db, "has_t", Arc::clone(&has), b"ii".to_vec());
        super::super::hold_source(&db, "child_t", Arc::clone(&child), b"iii".to_vec());
        let q = format!("t:x:{}:{}:i", hex("temp.q"), hex("c0"));
        let p = format!("t:x:{}:{}:i", hex("temp.p"), hex("c0"));
        let (h, c) = (format!("r:{}", hex("has_t")), format!("r:{}", hex("child_t")));
        let rules = [
            // The axis by the node, and by the ancestor.
            format!("pos {q} v0\npos {h} v0 v1\nhead v0 v1"),
            format!("pos {q} v1\npos {h} v0 v1\nhead v0 v1"),
            // A semi-join and an anti-join by the node: the nodes within one of the kinds, and those within none.
            format!("pos {q} v0\npos {h} v0 _\nhead v0 v0"),
            format!("pos {q} v0\nneg {h} v0 _\nhead v0 v0"),
            // The layered child by its parent, and the ids with no children.
            format!("pos {p} v0\npos {c} v0 v1 _\nhead v0 v1"),
            format!("pos {p} v0\nneg {c} v0 _ _\nhead v0 v0"),
            // A witness past the head's slots: a node within a kind, itself within one (decision 0277).
            format!("pos {q} v0\npos {h} v0 v1\npos {h} v1 _\nhead v0 v0"),
        ];
        let witness = rules.len() - 1;
        for (k, rule) in rules.iter().enumerate() {
            let mut got = Vec::new();
            for (device, classes) in [(false, None), (true, Some("on")), (true, Some("check")), (true, Some("off")), (false, Some("setfix"))] {
                // The walk's site, its class held to the walk at each call (it panics where they differ).
                super::super::set_class_mode(if classes == Some("setfix") { 3 } else { 0 });
                super::super::take_class_checks();
                let _ = super::take_shapes();
                let _switch = classes.filter(|&c| c != "on").map(|c| {
                    use crate::code_rule_dsl::logic::profile;
                    let mut now = (*profile::bound::<profile::Switches>().0).clone();
                    now.push(("RERAIL_JOIN_CLASSES".to_owned(), c.to_owned()));
                    profile::bind(profile::Switches(std::sync::Arc::new(now)))
                });
                db.execute_batch("DROP TABLE IF EXISTS temp.h0; CREATE TEMP TABLE h0 (c0, c1);").unwrap();
                let mut spec = vec!["name view_class".to_owned()];
                if device {
                    spec.push("device".into());
                }
                spec.push("rel h0 ii empty".into());
                spec.push(format!("seed 0 {}", hex(rule)));
                super::super::open(&db, &spec.join("\n")).unwrap();
                super::super::run(&db, "view_class", 0).unwrap();
                let report = super::take_report();
                if classes == Some("setfix") {
                    let checked = super::super::take_class_checks();
                    assert!(checked.iter().any(|c| c.split(',').any(|p| p.starts_with("View") || p == "Witness")), "rule {k}: setfix's class of its views, held to the walk: {checked:?}");
                }
                if classes == Some("on") {
                    for (dev, sf) in super::take_shapes() {
                        assert_eq!(dev, sf, "rule {k}: the device's shape and setfix's");
                    }
                }
                if device {
                    let r = report.as_ref().expect("a device report");
                    assert!(r.refused.is_none(), "rule {k} classes {classes:?}: {r:?}");
                    assert_eq!(r.classed > 0, classes == Some("on"), "rule {k} classes {classes:?}: the run by its class: {r:?}");
                    assert_eq!(r.class_checked > 0, classes == Some("check"), "rule {k} classes {classes:?}: the class held to the program: {r:?}");
                }
                let counts = super::super::step_counts(&db, "view_class").unwrap();
                let ranged = super::super::step_ranged(&db, "view_class").unwrap();
                super::super::close(&db, "view_class").unwrap();
                let mut rows: Vec<(i64, i64)> = db.prepare("SELECT c0, c1 FROM temp.h0").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
                rows.sort_unstable();
                got.push((rows, counts, ranged, report.map_or(0, |r| r.class_views)));
            }
            assert!(got[0].0.len() > 5, "rule {k}: {} rows", got[0].0.len());
            super::super::set_class_mode(0);
            // Its view read in place by a view part (rule 0's is a relation in its block, scanned); the witness's
            // through its witness part.
            assert!(k == witness || got[1].3 > 0, "rule {k}: its view read by a view part");
            let mut wrong = Vec::new();
            for (who, g) in [("the class's", &got[1]), ("the check's", &got[2])] {
                if g.1 != got[3].1 {
                    wrong.push(format!("{who} counts per step {:?}, the program's {:?}", g.1, got[3].1));
                }
            }
            if got[4].0 != got[0].0 || got[4].1 != got[0].1 {
                wrong.push(format!("setfix's class {} rows, counts {:?}; the walk's {}, {:?}", got[4].0.len(), got[4].1, got[0].0.len(), got[0].1));
            }
            for (who, g) in [("the class's", &got[1]), ("the check's", &got[2]), ("the program's", &got[3])] {
                if g.0 != got[0].0 {
                    wrong.push(format!("{who} {} rows, the CPU's {}", g.0.len(), got[0].0.len()));
                }
                // Past the tail the CPU counts one witness (decision 0229), the device's witness stage each candidate
                // (decision 0277): its counts the program's alone.
                if k != witness && let Err(e) = counts_agree(&g.1, &got[0].1, &g.2, &[]) {
                    wrong.push(format!("{who} counts per step: {e}"));
                }
            }
            assert!(wrong.is_empty(), "rule {k}: not the CPU's: {wrong:#?}");
        }
    }

    #[test]
    fn a_stages_table_is_sized_by_the_plans_estimate_before_it_runs() {
        use super::{EST_MARGIN, table_rows};
        // A keyed join, cold: the estimate with its margin, not twice the input.
        assert_eq!(table_rows(7_453, 2_800, false, None, Some(1_515.0)), (1_515.0 * EST_MARGIN) as usize);
        assert_eq!(table_rows(7_453, 2_800, false, None, None), 2 * 7_453, "unpriced: twice the input, as before");
        // Seen: the growth measured wins over the estimate.
        assert_eq!(table_rows(1_000, 2_800, false, Some(0.5), Some(90_000.0)), 625);
        // A scan by a constant over a 730,304-row relation the plan expects 2,848 of: the estimate's room.
        assert_eq!(table_rows(1, 730_304, true, None, Some(2_848.0)), (2_848.0 * EST_MARGIN) as usize);
        assert_eq!(table_rows(1, 730_304, true, None, None), 730_304, "unpriced: the whole relation, as before");
        assert_eq!(table_rows(1, 100, true, None, Some(2_848.0)), 100, "never more than the relation holds");
        // Never past every pairing, never empty.
        assert_eq!(table_rows(10, 3, false, None, Some(1e9)), 30);
        assert_eq!(table_rows(10, 3, false, None, Some(0.0)), 16);
    }

    /// A spec's estimates are not the rule: they lie on the line that runs the join, not in the join's section, so
    /// two lines that differ in them alone are equal and run one join (the same digest, under which the stages'
    /// growth is kept).
    #[test]
    fn a_specs_estimates_leave_its_identity() {
        use super::super::spec::{Est, JoinSpec, Line};
        let text = format!("pos t:x:{}:{}:ii v0 v1\nhead v0 v1", hex("temp.a"), hex("c0, c1"));
        let join = JoinSpec::parse(&text).unwrap().encode();
        let plain = Line::Seed { head: 0, join: join.clone(), est: Est::default() };
        let priced = Line::Seed { head: 0, join: join.clone(), est: Est(rerail_blocks::vector![12.0, 3.0]) };
        assert_eq!(plain, priced);
        assert_eq!(super::super::level::digest(&join), super::super::level::digest(&JoinSpec::parse(&text).unwrap().encode()));
    }

    /// Decision 0603's measure: each stratum's device time, one program against a launch a level (run at the commit
    /// before 0603, `a7e1fc4f1b`, its launch limit raised for the recursive strata). Each stratum warm (two runs
    /// first), then seven runs: the medians of the run's wall, the device's seconds, the encoding's CPU and the wait's
    /// wall, and its launches and submissions. `RERAIL_MEASURE_RUNS=N`: N runs.
    #[test]
    #[ignore = "a measure, not a check: decision 0603's one program against a launch a level"]
    fn measure_one_program_against_a_launch_a_level() {
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        let runs: usize = std::env::var("RERAIL_MEASURE_RUNS").ok().and_then(|v| v.parse().ok()).unwrap_or(7);
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        let mut x = 7u64;
        let mut next = |m: i64| {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((x >> 33) as i64).rem_euclid(m)
        };
        let src = |t: &str, cols: &str, types: &str| format!("t:x:{}:{}:{types}", hex(&format!("temp.{t}")), hex(cols));
        // The seeds stratum (`a_strata_seeds_on_the_device_are_the_cpus_rows_and_counts`'s), at its size and ten times it.
        for scale in [1i64, 10] {
            let (a, b, c) = (format!("a{scale}"), format!("b{scale}"), format!("c{scale}"));
            db.execute_batch(&format!("CREATE TEMP TABLE {a} (c0, c1); CREATE TEMP TABLE {b} (c0, c1); CREATE TEMP TABLE {c} (c0);")).unwrap();
            for _ in 0..3000 * scale {
                db.execute(&format!("INSERT INTO {a} VALUES (?1, ?2)"), [((next(4) << 32) | next(500 * scale)), next(200 * scale)]).unwrap();
            }
            for _ in 0..4000 * scale {
                db.execute(&format!("INSERT INTO {b} VALUES (?1, ?2)"), [next(200 * scale), ((next(4) << 32) | next(500 * scale))]).unwrap();
            }
            for _ in 0..300 * scale {
                db.execute(&format!("INSERT INTO {c} VALUES (?1)"), [((next(4) << 32) | next(500 * scale))]).unwrap();
            }
        }
        db.execute_batch("CREATE TEMP TABLE e (c0, c1); CREATE TEMP TABLE f (c0, c1);").unwrap();
        for v in 0..100 {
            db.execute("INSERT INTO e VALUES (?1, ?2)", [v, v + 1]).unwrap();
            if next(5) == 0 {
                db.execute("INSERT INTO e VALUES (?1, ?2)", [v, next(100)]).unwrap();
            }
        }
        for v in 0..80 {
            db.execute("INSERT INTO f VALUES (?1, ?2)", [v, v + 1]).unwrap();
            if next(4) == 0 {
                db.execute("INSERT INTO f VALUES (?1, ?2)", [v, v + 2 + next(6)]).unwrap();
            }
        }
        let seeds = |s: i64| {
            let (a, b, c) = (src(&format!("a{s}"), "c0, c1", "ii"), src(&format!("b{s}"), "c0, c1", "ii"), src(&format!("c{s}"), "c0", "i"));
            [
                format!("pos {a} v0 v1\npos {b} v1 v2\nlt v2 v0\ndeq v2 v0\nneg {c} v2\nhead v0 v2"),
                format!("pos {a} v0 i:3\npos {c} v0\nhead v0 i:7"),
                format!("pos {a} v0 v1\npos {c} v0\nne v1 i:5\neq v2 v1\ndocof v3 v0\nhead v1 v2"),
                format!("pos {a} v0 v1\npos {b} v1 v2\nhead v0 v2"),
                format!("pos {a} v0 v1\nfunc rr_add v2 v0 v1\nfunc rr_sub v3 v1 i:3\nfunc rr_div v4 v2 v3\nlt v4 v0\nhead v0 v4"),
                format!("pos {a} v0 v1\nfunc rr_mul v2 v0 v0\nfunc mod v3 v2 i:7\nfunc rr_max v4 v3 v1\nfunc rr_min v5 v4 i:100\nhead v0 v5"),
                format!("pos {c} v0\ncount {a} v0 _ v1\nhead v0 v1"),
                format!("pos {c} v0\nsum {a} v0 _ 1 v1\nhead v0 v1"),
                format!("pos {b} v0 v1\nmin {a} _ v0 0 v2\nhead v1 v2"),
                format!("pos {a} v0 v1\nmax {a} v0 _ 1 v1\nhead v0 v1"),
                format!("pos {c} v0\ncount {b} _ _ v1\nhead v0 v1"),
            ]
            .iter()
            .map(|r| format!("seed 0 {}", hex(r)))
            .collect::<Vec<_>>()
        };
        let (e, f) = (src("e", "c0, c1", "ii"), src("f", "c0, c1", "ii"));
        let strata: Vec<(&str, Vec<String>)> = vec![
            ("seeds", seeds(1)),
            ("seeds x10", seeds(10)),
            ("closure", vec![
                format!("seed 0 {}", hex(&format!("pos {e} v0 v1\nhead v0 v1"))),
                format!("join 0 0 {}", hex("pos d0 v0 v1\npos c0 v1 v2\nne v2 v0\nhead v0 v2")),
                format!("join 0 0 {}", hex("pos c0 v0 v1\npos d0 v1 v2\nne v2 v0\nhead v0 v2")),
            ]),
            ("leveled reach", vec![
                "leveled 0".into(),
                format!("seed 0 {}", hex(&format!("pos {f} v0 v1\nhead v0 v1"))),
                format!("join 0 0 {}", hex(&format!("pos d0 v0 v1\npos {f} v1 v2\nhead v0 v2"))),
            ]),
            ("leveled dist (min)", vec![
                format!("lattice 0 1 {} -", hex("min")),
                "leveled 0".into(),
                format!("seed 0 {}", hex(&format!("pos {f} i:0 v0\nhead v0 i:1"))),
                format!("join 0 0 {}", hex(&format!("pos d0 v0 v1\npos {f} v0 v2\nfunc rr_add v3 v1 i:1\nhead v2 v3"))),
            ]),
        ];
        let median = |mut v: Vec<f64>| {
            v.sort_by(f64::total_cmp);
            v[v.len() / 2]
        };
        let only = std::env::var("RERAIL_MEASURE_ONLY").ok();
        for (name, lines) in strata.iter().filter(|(n, _)| only.as_deref().is_none_or(|o| n.starts_with(o))) {
            let mut m: [Vec<f64>; 4] = Default::default();
            let mut counts = (0, 0, 0);
            let mut rounds = (0, 0, 0);
            let mut taken = 0;
            let mut chained = (0, 0, 0);
            // Every run's rows: one count, or the device's answer differs run to run.
            let mut each = std::collections::BTreeSet::new();
            for run in 0..runs + 2 {
                db.execute_batch("DROP TABLE IF EXISTS temp.h0; CREATE TEMP TABLE h0 (c0, c1);").unwrap();
                let mut spec = vec!["name dev_measure".to_owned(), "device".to_owned(), "rel h0 ii empty".to_owned()];
                spec.extend(lines.iter().cloned());
                super::super::open(&db, &spec.join("\n")).unwrap();
                let started = std::time::Instant::now();
                super::super::run(&db, "dev_measure", 0).unwrap();
                let wall = started.elapsed().as_secs_f64();

                let r = super::take_report().expect("a device report");
                assert!(r.refused.is_none(), "{name}: {r:?}");
                super::super::close(&db, "dev_measure").unwrap();
                if run >= 2 {
                    for (v, x) in m.iter_mut().zip([wall, r.gpu_seconds, r.encode_cpu, r.wait_wall]) {
                        v.push(1e3 * x);
                    }
                    let rows: i64 = db.query_row("SELECT count(*) FROM temp.h0", [], |r| r.get(0)).unwrap();
                    each.insert(rows);
                    // `RERAIL_MEASURE_DUMP=FILE`: its rows, sorted, one a line (a diagnosis: two devices' diffed).
                    if let Ok(path) = std::env::var("RERAIL_MEASURE_DUMP") {
                        let mut q = db.prepare("SELECT c0, c1 FROM temp.h0 ORDER BY c0, c1").unwrap();
                        let all: Vec<String> = q.query_map([], |r| Ok(format!("{} {}", r.get::<_, i64>(0)?, r.get::<_, i64>(1)?))).unwrap().map(Result::unwrap).collect();
                        std::fs::write(path, all.join("\n")).unwrap();
                    }
                    counts = (r.dispatches, r.submissions, rows);
                    rounds = (r.rounds, r.relaunches, r.remaps);
                    taken = r.taken;
                    chained = (r.chained, r.chained_groups, r.chained_one);
                }
            }
            let [wall, gpu, encode, wait] = m.map(median);
            eprintln!("MEASURE {name:<20} wall {wall:8.2} ms  gpu {gpu:8.2} ms  encode {encode:7.2} ms  wait {wait:8.2} ms  launches {:4}  submissions {:3}  rows {}", counts.0, counts.1, counts.2);
            eprintln!("MEASURE {name:<20} rounds {}, relaunches {}, remaps {}, dispatches {taken}", rounds.0, rounds.1, rounds.2);
            eprintln!("MEASURE {name:<20} chained {} dispatches, {} groups, {} of one group", chained.0, chained.1, chained.2);
            assert_eq!(each.len(), 1, "{name}: the runs' rows differ: {each:?}");
        }
    }

    /// The same strata on the engine's CPU joins (scalar Rust) and on the device's join program, warm: wall and the
    /// process's CPU time of each, the best of three (a measure: `--ignored`). On the CPU device (`RERAIL_GPU=cpu`) the
    /// program is `rerail_ukl_rust::join_program::join_run`, its SIMD Rust: the only code the CPU device runs.
    // Its CPU time and faults are `getrusage`'s.
    #[cfg(unix)]
    #[test]
    #[ignore]
    fn joins_timed_on_the_cpu_and_the_device() {
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        let cpu_seconds = || {
            let mut u: libc::rusage = unsafe { std::mem::zeroed() };
            unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut u) };
            let s = |t: libc::timeval| t.tv_sec as f64 + t.tv_usec as f64 * 1e-6;
            s(u.ru_utime) + s(u.ru_stime)
        };
        let faults = || {
            let mut u: libc::rusage = unsafe { std::mem::zeroed() };
            unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut u) };
            u.ru_minflt as i64
        };
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        let mut x = 5u64;
        let mut next = |m: i64| {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((x >> 33) as i64).rem_euclid(m)
        };
        db.execute_batch("CREATE TEMP TABLE a (c0, c1); CREATE TEMP TABLE b (c0, c1); CREATE TEMP TABLE e (c0, c1);").unwrap();
        {
            let tx = db.unchecked_transaction().unwrap();
            for _ in 0..100_000 {
                tx.execute("INSERT INTO a VALUES (?1, ?2)", [next(1_000_000), next(20_000)]).unwrap();
                tx.execute("INSERT INTO b VALUES (?1, ?2)", [next(20_000), next(1_000_000)]).unwrap();
            }
            // Chains with shortcuts: a closure of many rounds.
            for v in 0..400 {
                tx.execute("INSERT INTO e VALUES (?1, ?2)", [v, v + 1]).unwrap();
                if next(4) == 0 {
                    tx.execute("INSERT INTO e VALUES (?1, ?2)", [v, next(400)]).unwrap();
                }
            }
            tx.commit().unwrap();
        }
        let src = |t: &str| format!("t:x:{}:{}:ii", hex(&format!("temp.{t}")), hex("c0, c1"));
        let (a, b, e) = (src("a"), src("b"), src("e"));
        let strata: [(&str, Vec<String>); 2] = [
            // h0(x, z) :- a(x, y), b(y, z), z < x.
            ("keyed join, 100 K x 100 K", vec![format!("seed 0 {}", hex(&format!("pos {a} v0 v1\npos {b} v1 v2\nlt v2 v0\nhead v0 v2")))]),
            // h0(x, y) :- e(x, y).   h0(x, z) :- h0(x, y), e(y, z).
            (
                "closure, 400 nodes",
                vec![format!("seed 0 {}", hex(&format!("pos {e} v0 v1\nhead v0 v1"))), format!("join 0 0 {}", hex(&format!("pos d0 v0 v1\npos {e} v1 v2\nhead v0 v2")))],
            ),
        ];
        // `RERAIL_TIMED_REPEAT=n`: each run n times (a profile's samples), `RERAIL_TIMED_ONLY=device|cpu` one side,
        // `RERAIL_TIMED_STRATUM=text` the strata whose name has it.
        let repeat = std::env::var("RERAIL_TIMED_REPEAT").ok().and_then(|v| v.parse().ok()).unwrap_or(4usize).max(2);
        let only = std::env::var("RERAIL_TIMED_ONLY").ok();
        let stratum = std::env::var("RERAIL_TIMED_STRATUM").ok();
        for (what, rules) in &strata {
            if stratum.as_deref().is_some_and(|w| !what.contains(w)) {
                continue;
            }
            let mut rows = Vec::new();
            for device in [false, true] {
                if only.as_deref().is_some_and(|o| o != if device { "device" } else { "cpu" }) {
                    rows.push(-1);
                    continue;
                }
                let mut best = (f64::MAX, f64::MAX);
                // The device's: the program's time (its wait on it) and its encoding's, the best of the others.
                let mut prog = (f64::MAX, f64::MAX);
                let mut held = 0i64;
                let mut faulted = i64::MAX;
                for k in 0..repeat {
                    db.execute_batch("DROP TABLE IF EXISTS temp.h0; CREATE TEMP TABLE h0 (c0, c1);").unwrap();
                    let mut spec = vec!["name timed".to_owned()];
                    if device {
                        spec.push("device".into());
                    }
                    spec.push("rel h0 ii empty".into());
                    // As the planner opens a stratum (`nowrite`): its rows stay the engine's, held (`derived`) once
                    // it closes, not inserted into a table, so the time is the run's, not a table's.
                    spec.push("nowrite".into());
                    spec.extend(rules.iter().cloned());
                    super::super::open(&db, &spec.join("\n")).unwrap();
                    let (t, c, f) = (std::time::Instant::now(), cpu_seconds(), faults());
                    super::super::run(&db, "timed", 0).unwrap();
                    let (wall, cpu) = (t.elapsed().as_secs_f64(), cpu_seconds() - c);
                    if k > 0 {
                        faulted = faulted.min(faults() - f);
                    }
                    if device {
                        let r = super::take_report().filter(|r| r.refused.is_none());
                        assert!(r.is_some(), "{what}: run on the device");
                        if let Some(r) = r.filter(|_| k > 0) {
                            prog = (prog.0.min(r.wait_wall), prog.1.min(r.encode_cpu));
                        }
                    }
                    super::super::close(&db, "timed").unwrap();
                    // Its rows where the engine holds them: those not dead.
                    let src = super::super::derived(&db, "h0").expect("h0 held");
                    let (_, n, dead, _) = super::super::held_rows(&*src).expect("its rows");
                    held = (n - (0..n).filter(|&i| dead.get(i / 64).is_some_and(|w| w >> (i % 64) & 1 != 0)).count()) as i64;
                    // The first run warms (compiles, sizes); the best of the others.
                    if k > 0 {
                        best = (best.0.min(wall), best.1.min(cpu));
                    }
                }
                let n = held;
                rows.push(n);
                eprintln!("{what}: {}: {n} rows, {:.1} ms wall, {:.1} ms CPU, {faulted} page faults", if device { "device" } else { "CPU joins" }, best.0 * 1e3, best.1 * 1e3);
                if device {
                    eprintln!("{what}: device: its program {:.1} ms (waited on), its encoding {:.1} ms CPU", prog.0 * 1e3, prog.1 * 1e3);
                }
            }
            if !rows.contains(&-1) {
                assert_eq!(rows[0], rows[1], "{what}: the same rows");
            }
        }
    }

    /// Lookups in a recursive component's stage (`mj::Stage::nlooks`): `n` one row a node, a symbol, and `e2` one row
    /// for some nodes, a number; each found in the join of the round's rows with `e`. The value bound, written to the
    /// set head as it is, made a text of the arena (`cat`), tested, or only asked for; a lookup that finds no row drops
    /// the binding. The device's rows are the CPU's, in the stage (none of them a stage of its own). On Metal the
    /// scatter once read every lookup's row as none here (`look_probe`).
    #[test]
    fn a_recursive_components_lookups_are_the_cpus() {
        if !crate::code_rule_dsl::transducer::packed::metal_join::available() {
            return;
        }
        let store = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&store).unwrap());
        let db = Connection::open(&store).unwrap();
        crate::code_rule_dsl::logic::native::register(&db).unwrap();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        db.execute_batch("CREATE TEMP TABLE n (c0, c1); CREATE TEMP TABLE e (c0, c1); CREATE TEMP TABLE e2 (c0, c1); CREATE TEMP TABLE r (c0);").unwrap();
        for v in 0..200i64 {
            db.execute("INSERT INTO n VALUES (?1, ?2)", rusqlite::params![v, format!("t{v}")]).unwrap();
            if v > 0 {
                db.execute("INSERT INTO e VALUES (?1, ?2)", [(v - 1) / 3, v]).unwrap();
            }
        }
        db.execute_batch("INSERT INTO e2 SELECT c1, c1 * 7 FROM temp.e WHERE c1 % 2 = 0 OR c1 < 40; INSERT INTO r VALUES (0);").unwrap();
        let n = format!("t:x:{}:{}:is", hex("temp.n"), hex("c0, c1"));
        let e = format!("t:x:{}:{}:ii", hex("temp.e"), hex("c0, c1"));
        let e2 = format!("t:x:{}:{}:ii", hex("temp.e2"), hex("c0, c1"));
        let root = format!("t:x:{}:{}:i", hex("temp.r"), hex("c0"));
        // q(x, "t0") :- r(x).
        let seed = format!("seed 0 {}", hex(&format!("pos {root} v0\nhead v0 x:{}", hex("t0"))));
        let join = |body: &str| format!("join 0 0 {}", hex(&format!("pos d0 v0 v1\npos {e} v0 v2\n{body}")));
        let cases = [
            // q(y, m) :- q(x, _), e(x, y), n(y, m).
            ("bound", join(&format!("pos {n} v2 v3\nhead v2 v3")), 200),
            // q(y, t) :- q(x, t), e(x, y), n(y, _).
            ("asked", join(&format!("pos {n} v2 v3\nhead v2 v1")), 200),
            // q(y, t) :- q(x, t), e(x, y), e2(y, _): most odd nodes past 40 have no row.
            ("missed", join(&format!("pos {e2} v2 v3\nhead v2 v1")), 94),
            // q(y, t) :- q(x, t), e(x, y), e2(y, w), w > 5.
            ("tested", join(&format!("pos {e2} v2 v3\nlt i:5 v3\nhead v2 v1")), 94),
            // q(y, @dot(t, m)) :- q(x, t), e(x, y), n(y, m).
            ("made", join(&format!("pos {n} v2 v3\nhead v2 cat:v1:v3")), 200),
        ];
        for (what, rule, rows) in cases {
            let mut got = Vec::new();
            for device in [false, true] {
                let name = format!("looks_{what}_{device}");
                db.execute_batch("DROP TABLE IF EXISTS temp.q; CREATE TEMP TABLE q (c0, c1);").unwrap();
                let mut spec = vec![format!("name {name}")];
                if device {
                    spec.push("device".into());
                }
                spec.extend(["rel q is empty".to_owned(), seed.clone(), rule.clone()]);
                super::super::open(&db, &spec.join("\n")).unwrap();
                super::super::run(&db, &name, 0).unwrap();
                if device {
                    let r = super::take_report().expect("a device report");
                    assert!(r.refused.is_none() && !r.handed && r.rounds > 3, "{what}: the component on the device: {r:?}");
                }
                super::super::close(&db, &name).unwrap();
                let mut q: Vec<(i64, String)> = db.prepare("SELECT c0, sym_text(c1) FROM temp.q").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
                q.sort_unstable();
                got.push(q);
            }
            assert_eq!(got[0].len(), rows, "{what}: the CPU's rows");
            assert_eq!(got[1], got[0], "{what}: the device's rows are the CPU's");
        }
    }
