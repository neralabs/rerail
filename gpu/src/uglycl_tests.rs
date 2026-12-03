//! UglyCL's programs on the device (decision 0731 §2): each construct (a condition and a grid over a word, a loop
//! until one, a break the device decides, a queue seeded and drained, a launch by kind in both forms, the library's
//! operators, a call, a room that grows, a phase run again from its resets) run by `uglycl::DeviceRun`, its results
//! the Rust references'; and the gate kernel equal to the gate's reference (`gate::run`) on random programs.

use crate::device::{Buffer, ComputeFunction, ComputeQueue};
use crate::kernels::{buffer_of, program, read, Program};
use crate::uglycl::DeviceRun;
use rerail_uglycl::gate;
use rerail_ukl::declared::{Declared, DeclaredStruct};

const TESTS: &str = include_str!("uglycl_tests.uglykl");

/// The tests' kernels as declarations (read once), and their program on the device; None without a device.
fn setup() -> Option<(&'static [Declared], &'static [DeclaredStruct], &'static Program)> {
    let shared = crate::shared::get();
    if shared.is_none() {
        eprintln!("no device: UglyCL's device tests did not run");
        return None;
    }
    static DECLARED: std::sync::OnceLock<(&'static [Declared], &'static [DeclaredStruct])> = std::sync::OnceLock::new();
    let (k, s) = *DECLARED.get_or_init(|| rerail_ukl::declared::declarations_of("uglycl_tests.uglykl", TESTS).unwrap_or_else(|e| panic!("{e}")).leak());
    let p = program("uglycl_tests.uglykl", TESTS).unwrap_or_else(|e| panic!("{}: {e}", crate::device::backend()));
    static SAID: std::sync::Once = std::sync::Once::new();
    SAID.call_once(|| eprintln!("UglyCL's device tests on {}", crate::device::backend()));
    Some((k, s, p))
}

/// `text` checked against the tests' kernels and run on the device, its buffer parameters holding `params` (a
/// scalar's empty): the program checked, its report, and each buffer parameter's values at the end.
fn on_device(text: &str, params: Vec<Vec<u32>>, scalars: &[(&str, i64)]) -> Option<(rerail_uglycl::Checked, rerail_uglycl::Report, Vec<Vec<u32>>)> {
    let (kernels, structs, p) = setup()?;
    let c = rerail_uglycl::check(rerail_uglycl::parse(text).unwrap_or_else(|e| panic!("{e}")), kernels, structs).unwrap_or_else(|e| panic!("{e:#?}"));
    let buffers: Vec<Option<Buffer>> = params.iter().map(|v| (!v.is_empty()).then(|| buffer_of(v).unwrap())).collect();
    let find = |name: &str| -> Result<&'static ComputeFunction, String> { p.function(name) };
    let mut q = ComputeQueue::new(&crate::shared::get().expect("a device").queue);
    let report = {
        let mut run = DeviceRun::new(&mut q, &find, structs, buffers.iter().map(Option::as_ref).collect());
        rerail_uglycl::run(&c, scalars, &mut run).unwrap_or_else(|e| panic!("{e}"))
    };
    let out = params.iter().zip(&buffers).map(|(v, b)| b.as_ref().map_or_else(Vec::new, |b| read::<u32>(b, v.len()))).collect();
    Some((c, report, out))
}

/// The gate kernel runs each operation as `gate::run` does: random programs of every operation over random words,
/// the device's words after each the reference's.
#[test]
fn the_gate_kernel_is_the_gates_reference() {
    let Some(_) = setup() else { return };
    let mut rng = crate::library_tests::Rng(0x0731);
    let words = 24usize;
    let mut control: Vec<u32> = (0..words).map(|i| if i % 3 == 0 { rng.below(4) as u32 } else { rng.next() as u32 }).collect();
    let layout = rerail_uglycl::Layout { control: control.clone(), device: true, ..Default::default() };
    let mut programs = Vec::new();
    for _ in 0..200 {
        // A stack kept between 2 and 6 deep, each binary operation and NOT drawn, ending in a store of what is left.
        let mut code = Vec::new();
        let mut depth = 0;
        for _ in 0..rng.below(12) + 2 {
            if depth < 2 || (depth < 6 && rng.below(2) == 0) {
                if rng.below(2) == 0 {
                    code.extend([gate::CONST, [0, 1, 7, u32::MAX, rng.next() as u32][rng.below(5) as usize]]);
                } else {
                    code.extend([gate::LOAD, rng.below(words as u64) as u32]);
                }
                depth += 1;
            } else if rng.below(8) == 0 {
                code.push(gate::NOT);
            } else {
                code.push(gate::ADD + rng.below(u64::from(gate::OR - gate::ADD + 1)) as u32);
                depth -= 1;
            }
        }
        for _ in 0..depth {
            code.extend([gate::STORE, rng.below(words as u64) as u32]);
        }
        programs.push(code);
    }
    let (_, _, p) = setup().unwrap();
    let find = |name: &str| p.function(name);
    let mut q = ComputeQueue::new(&crate::shared::get().unwrap().queue);
    let got = {
        let mut run = DeviceRun::new(&mut q, &find, &[], Vec::new());
        rerail_uglycl::Launcher::begin(&mut run, &layout).unwrap();
        for code in &programs {
            rerail_uglycl::Launcher::gate(&mut run, code).unwrap();
        }
        rerail_uglycl::Launcher::end(&mut run).unwrap()
    };
    for code in &programs {
        gate::run(code, &mut control).unwrap();
    }
    assert_eq!(got, control);
}

/// A condition on a word decides its arms on the device, and a grid over a word is the word's, at most the host's.
#[test]
fn a_condition_and_a_grid_on_a_word() {
    let text = "
(define (words n out flags)
  (word c uint32_t #:init 3)
  (word depth Depth)
  (setDepth #:depth depth #:active 2 #:buckets BUCKETS)
  (when (> depth.active 1)
    (fill #:out out #:n n #:v 7 #:over (item depth.buckets)))
  (if (= c 0)
      (fill #:out flags #:n 1 #:v 1)
      (fill #:out flags #:n 1 #:v 2)))";
    let Some((c, r, out)) = on_device(&text.replace("BUCKETS", "6"), vec![vec![], vec![0; 16], vec![0]], &[("n", 16)]) else { return };
    assert_eq!(out[1], [[7; 8], [0; 8]].concat(), "ceilDiv(6, 4) groups of 4");
    assert_eq!(out[2], [2]);
    assert_eq!(r.word(&c, "depth"), Some(&[2, 6][..]));
    let (_, _, out) = on_device(&text.replace("BUCKETS", "600"), vec![vec![], vec![0; 16], vec![0]], &[("n", 16)]).unwrap();
    assert_eq!(out[1], [7; 16], "the host's most");
}

/// A loop until a word holds runs on the device until it does, launched in batches that double, and a break the device
/// decides ends its loop there.
#[test]
fn a_loop_until_a_word_and_a_break() {
    let text = "
(define (countdown most b)
  (word c uint32_t #:init 3)
  (loop #:most most #:until (= c 0)
    (countDown #:c c)
    (bump #:b b)))";
    // Its 3 turns launched in batches of 1, 1 and 2, a park after each: never its most.
    for most in [10, 100_000] {
        let Some((c, r, out)) = on_device(text, vec![vec![], vec![0]], &[("most", most)]) else { return };
        assert_eq!((out[1][0], r.word(&c, "c"), r.launches, r.polls), (3, Some(&[0][..]), 8, 3));
    }
    let (c, _, out) = on_device(text, vec![vec![], vec![0]], &[("most", 2)]).unwrap();
    let _ = c;
    assert_eq!(out[1], [2]);
    let breaks = "
(define (breaks n b hb)
  (word c uint32_t #:init 2)
  (do ((d 0 (+ d 1))) ((= d n))
    (bump #:b b)
    (when (= c d) (break))
    (bump #:b hb)))";
    let (_, _, out) = on_device(breaks, vec![vec![], vec![0], vec![0]], &[("n", 5)]).unwrap();
    assert_eq!((out[1][0], out[2][0]), (3, 2));
}

/// A queue seeded from a buffer and drained: a binary tree's nodes each visited once, by workers that push their
/// children, until no item is active.
#[test]
fn a_queue_seeded_and_drained() {
    let text = "
(define (tree nodes workers visits start)
  (queue work #:capacity (* 2 nodes))
  (seed work #:from start #:count 1)
  (drain work #:most nodes
    (visit #:slots work.slots #:control work.control #:visits visits
           #:nodes nodes #:capacity work.capacity #:workers workers)))";
    for (nodes, workers) in [(10, 2), (63, 4), (100, 1)] {
        let Some((_, r, out)) = on_device(text, vec![vec![], vec![], vec![0; nodes], vec![0]], &[("nodes", nodes as i64), ("workers", workers)]) else { return };
        assert_eq!(out[2], vec![1; nodes], "{nodes} nodes, {workers} workers");
        let at = r.layout.queues[0].0 as usize;
        let ctl = &r.control[at..at + 4];
        assert_eq!((ctl[0], ctl[2], ctl[3]), (ctl[1], 0, 0), "every item taken, none active, no overflow");
    }
}

/// A launch by kind writes each arm's items alone, in both forms alike.
#[test]
fn a_launch_by_kind_in_both_forms() {
    let mut rng = crate::library_tests::Rng(31);
    for n in [1usize, 9, 1000] {
        let list: Vec<u32> = (0..n).map(|_| rng.below(3) as u32).collect();
        let want: Vec<u32> = list.iter().enumerate().map(|(i, &k)| if k < 2 { k * 100 + i as u32 } else { u32::MAX }).collect();
        for form in ["compacted", "strided"] {
            let text = format!(
                "(define (kinds n kinds out)
                   (by-kind #:kinds kinds #:n n #:form {form}
                     (0 (kindA #:out out #:n n))
                     (1 (kindB #:out out #:n n))))"
            );
            let Some((_, _, out)) = on_device(&text, vec![vec![], list.clone(), vec![u32::MAX; n]], &[("n", n as i64)]) else { return };
            assert_eq!(out[2], want, "{n} items, {form}");
        }
    }
}

/// The library's operators, each against its Rust reference.
#[test]
fn the_librarys_operators() {
    let mut rng = crate::library_tests::Rng(5);
    let n = 3000usize;
    let values: Vec<u32> = (0..n).map(|_| rng.below(100) as u32).collect();
    let Some((_, _, out)) = on_device("(define (p n a b) (scan #:in a #:out b #:n n))", vec![vec![], values.clone(), vec![0; n + 1]], &[("n", n as i64)]) else { return };
    let want: Vec<u32> = (0..=n).map(|i| values[..i].iter().sum()).collect();
    assert_eq!(out[2], want);
    // A segmented scan: the sums within each segment.
    let offsets: Vec<u32> = vec![0, 1, 1, 700, 2999, 3000];
    let (_, _, out) = on_device("(define (p n segments a offsets b) (segmented-scan #:in a #:offsets offsets #:out b #:n n #:segments segments))", vec![vec![], vec![], values.clone(), offsets.clone(), vec![0; n]], &[("n", n as i64), ("segments", 5)]).unwrap();
    let mut want = vec![0; n];
    for s in 0..5 {
        let mut sum = 0;
        for i in offsets[s] as usize..offsets[s + 1] as usize {
            want[i] = sum;
            sum += values[i];
        }
    }
    assert_eq!(out[4], want);
    // Compaction of the even values.
    let flags: Vec<u32> = values.iter().map(|v| u32::from(v % 2 == 0)).collect();
    let (_, _, out) = on_device("(define (p n v f out offsets) (compact #:values v #:flags f #:out out #:offsets offsets #:n n))", vec![vec![], values.clone(), flags, vec![0; n], vec![0; n + 1]], &[("n", n as i64)]).unwrap();
    let kept: Vec<u32> = values.iter().copied().filter(|v| v % 2 == 0).collect();
    assert_eq!((&out[3][..kept.len()], out[4][n] as usize), (&kept[..], kept.len()));
    // A sort of pairs by 16-bit keys, stable.
    let keys: Vec<u32> = (0..n).map(|_| rng.below(1 << 16) as u32).collect();
    let ids: Vec<u32> = (0..n as u32).collect();
    let (_, _, out) = on_device(
        "(define (p n k v tk tv) (radix-sort #:keys k #:values v #:tmpKeys tk #:tmpValues tv #:n n #:bits 16))",
        vec![vec![], keys.clone(), ids.clone(), vec![0; n], vec![0; n]],
        &[("n", n as i64)],
    )
    .unwrap();
    let mut want: Vec<(u32, u32)> = keys.iter().copied().zip(ids).collect();
    want.sort_by_key(|p| p.0);
    assert_eq!(out[1].iter().copied().zip(out[2].iter().copied()).collect::<Vec<_>>(), want);
    // A histogram of two parts' codes.
    let codes: Vec<u32> = (0..n).map(|_| rng.below(8) as u32).collect();
    let (_, _, out) = on_device(
        "(define (p parts width codes offsets h bad) (histogram #:codes codes #:offsets offsets #:h h #:bad bad #:parts parts #:width width))",
        vec![vec![], vec![], codes.clone(), vec![0, 1000, n as u32], vec![0; 16], vec![0]],
        &[("parts", 2), ("width", 8)],
    )
    .unwrap();
    let mut want = vec![0u32; 16];
    for (i, c) in codes.iter().enumerate() {
        want[usize::from(i >= 1000) * 8 + *c as usize] += 1;
    }
    assert_eq!((out[4].clone(), out[5][0]), (want, 0));
}

/// A call of another program runs its body with the call's arguments and words of its own.
#[test]
fn a_call() {
    let text = "
(define (main n out)
  (call fillOnce #:o out #:m n)
  (call fillOnce #:o out #:m 2))
(define (fillOnce o m)
  (word c uint32_t #:init 1)
  (when (= c 1) (fill #:out o #:n m #:v m)))";
    let Some((_, r, out)) = on_device(text, vec![vec![], vec![0; 4]], &[("n", 4)]) else { return };
    assert_eq!((out[1].clone(), r.launches), (vec![2, 2, 4, 4], 2));
}

/// Decision 0731 §3 on the device: a launch past its room parks the run (its need read through the driver), the
/// room grows (what the launch before wrote kept) and the launch runs again; the next run's room, kept and sized
/// from the first's need, is short no more. Each launch's scratch is the arena's, the arena the larger launch's.
#[test]
fn a_short_room_grows_and_runs_again_on_the_device() {
    let Some((kernels, structs, p)) = setup() else { return };
    let text = "
(define (emits n m counts)
  (room out #:capacity 4)
  (emit ...)
  (emit #:n m ...))";
    let c = rerail_uglycl::check(rerail_uglycl::parse(text).unwrap(), kernels, structs).unwrap_or_else(|e| panic!("{e:#?}"));
    let mut rng = crate::library_tests::Rng(0x0733);
    let (n, m) = (300u32, 200u32);
    let counts: Vec<u32> = (0..n).map(|_| rng.below(5) as u32).collect();
    let counts_buf = buffer_of(&counts).unwrap();
    let find = |name: &str| -> Result<&'static ComputeFunction, String> { p.function(name) };
    let mut q = ComputeQueue::new(&crate::shared::get().expect("a device").queue);
    let mut kept = crate::uglycl::KeptRooms::default();
    let mut rooms = rerail_uglycl::Rooms::default();
    let mut want: Vec<u32> = (0..n).flat_map(|i| (0..counts[i as usize]).map(move |j| i * 1000 + j)).chain((0..m).flat_map(|i| (0..counts[i as usize]).map(move |j| i * 1000 + j))).collect();
    want.sort_unstable();
    for turn in 0..2 {
        let (report, scratch) = {
            let mut run = DeviceRun::new(&mut q, &find, structs, vec![None, None, Some(&counts_buf)]).keeping(&mut kept);
            let r = rerail_uglycl::run_kept(&c, &[("n", i64::from(n)), ("m", i64::from(m))], &mut run, &mut rooms).unwrap_or_else(|e| panic!("{e}"));
            (r, run.scratch_bytes())
        };
        let need = report.needs[0] as usize;
        assert_eq!(need, want.len());
        let mut got = read::<u32>(kept.room(0).expect("the room, kept"), need);
        got.sort_unstable();
        assert_eq!(got, want, "turn {turn}: every value of both launches, once");
        assert_eq!(scratch, (4 * u64::from(n)).div_ceil(256) * 256, "the larger launch's scratch");
        if turn == 0 {
            // The first launch is short; the second may be (the room grown for the first's need alone).
            assert!(report.reruns >= 1 && report.parks == 2 + report.reruns, "{report:?}");
        } else {
            assert_eq!((report.parks, report.reruns), (2, 0), "sized from the first run's need");
        }
    }
}

/// Decision 0731 §3 on the device: a phase parks once, at its end; short, its room grows and the phase runs again,
/// what it reads and writes first written its default: a buffer's by the runtime (`uglycl_fill`), a word's by the
/// gate (its `#:init`). Each is then as one run of the phase leaves it, not two.
#[test]
fn a_phase_runs_again_from_its_resets_on_the_device() {
    let text = "
(define (p n counts b)
  (room out #:capacity 4)
  (word c uint32_t #:init 9)
  (phase #:accumulates ((b 7) c)
    (bump #:b b)
    (countDown #:c c)
    (emit ...)))";
    let n = 64u32;
    let counts: Vec<u32> = (0..n).map(|i| i % 3).collect();
    let Some((c, r, out)) = on_device(text, vec![vec![], counts.clone(), vec![100]], &[("n", i64::from(n))]) else { return };
    assert_eq!((r.parks, r.reruns, r.launches), (2, 1, 3), "{r:?}");
    assert_eq!(r.needs[0] as u32, counts.iter().sum::<u32>());
    assert_eq!(out[2], vec![8], "b from its default, bumped once");
    assert_eq!(r.word(&c, "c"), Some(&[8][..]), "c from its #:init, counted down once");
}
