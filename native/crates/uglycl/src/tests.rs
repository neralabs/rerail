use super::*;
use rerail_ukl_rows::{Declared, DeclaredRow, DeclaredStruct};

const fn row(access: &'static str, ty: &'static str, name: &'static str, bounds: &'static str) -> DeclaredRow {
    DeclaredRow { access, ty, name, bounds }
}

static SPLIT_ROWS: [DeclaredRow; 6] = [
    row("ROBUFFER", "W32", "buckets", "[n]"),
    row("RWBUFFER", "TreeDepthInfo", "depthInfo", "[1]"),
    row("DOMAIN", "uint32_t", "f", "[naf]"),
    row("TUNE", "uint32_t", "localBucketMem", "5500"),
    row("TUNE", "uint32_t", "wLocalSize", "localBucketMem / 16"),
    row("GRID", "uint32_t", "groups", "[naf]"),
];
static CLEAR_ROWS: [DeclaredRow; 5] = [
    row("RWBUFFER", "W32", "bucketsOut", "[n]"),
    row("ARGS", "ClearArgs", "args", ""),
    row("SOLVE", "uint32_t", "nab_plus_1", "nab + 1"),
    row("SOLVE", "uint32_t", "nab", "nab_plus_1 - 1"),
    row("GRID", "uint32_t", "groups", "[nab_plus_1]"),
];
static KERNELS: [Declared; 2] = [Declared { library: "lib", name: "splitKernel", rows: &SPLIT_ROWS }, Declared { library: "lib", name: "clearKernel", rows: &CLEAR_ROWS }];
static CLEAR_FIELDS: [&str; 1] = ["nab"];
static STRUCTS: [DeclaredStruct; 1] = [DeclaredStruct { name: "ClearArgs", fields: &CLEAR_FIELDS }];

const LEVELS: &str = "
;; A tree's levels.
(define (levels n-levels naf nab buckets depth)
  (do ((d 0 (+ d 1)))
      ((= d n-levels))
    (splitKernel #:buckets buckets #:depthInfo depth #:naf naf)
    (when (< d (- n-levels 1))
      (clearKernel #:bucketsOut buckets #:nab nab))))
";

/// The launches a run made: each kernel, its buffers' parameters and its scalars.
struct Record(Vec<String>);

impl Launcher for Record {
    fn launch(&mut self, _site: usize, kernel: &'static Declared, buffers: &[(&'static str, usize)], scalars: &[(&'static str, i64)]) -> Result<(), String> {
        self.0.push(format!("{} {buffers:?} {scalars:?}", kernel.name));
        Ok(())
    }
}

fn checked(text: &str) -> Result<Checked, Vec<String>> {
    check(parse(text).map_err(|e| vec![e])?, &KERNELS, &STRUCTS)
}

#[test]
fn a_program_checks_and_runs_its_launches_with_their_arguments() {
    let c = checked(LEVELS).unwrap();
    assert_eq!(c.kinds, [Kind::Scalar, Kind::Scalar, Kind::Scalar, Kind::Buffer { ty: "W32".into(), written: true }, Kind::Buffer { ty: "TreeDepthInfo".into(), written: true }]);
    assert_eq!(c.launches.to_string(), "(* n-levels 2)");
    let mut rec = Record(Vec::new());
    let report = run(&c, &[("n-levels", 3), ("naf", 4), ("nab", 9)], &mut rec).unwrap();
    assert_eq!(report, Report { launches: 5, bound: 6 });
    let split = r#"splitKernel [("buckets", 3), ("depthInfo", 4)] [("naf", 4)]"#;
    let clear = r#"clearKernel [("bucketsOut", 3)] [("nab", 9)]"#;
    assert_eq!(rec.0, [split, clear, split, clear, split]);
}

#[test]
fn the_checker_names_each_difference_from_the_rows() {
    let text = LEVELS
        .replace("#:depthInfo depth #:naf naf", "#:depthInfo 3 #:naf naf #:threads 64")
        .replace("(clearKernel #:bucketsOut buckets #:nab nab)", "(clearKernel #:bucketsOut naf) (sortKernel #:keys buckets)");
    let errs = checked(&text).unwrap_err();
    let want = [
        "levels: line 6: splitKernel: #:depthInfo is a buffer: pass it a parameter",
        "levels: line 6: splitKernel: #:threads is none of its buffers or the scalars its rows use",
        "levels: line 8: no kernel sortKernel is declared",
        "levels: line 8: clearKernel: no argument for #:nab, which its rows use",
        "levels: line 6: splitKernel's #:naf names naf, a buffer: the host reads scalars only",
    ];
    for w in want {
        assert!(errs.iter().any(|e| e == w), "missing {w:?} in {errs:#?}");
    }
    assert_eq!(errs.len(), want.len(), "{errs:#?}");
}

#[test]
fn a_parameter_is_one_element_type() {
    static OTHER: [DeclaredRow; 1] = [row("ROBUFFER", "uint32_t", "keys", "[n]")];
    static KS: [Declared; 2] = [Declared { library: "lib", name: "splitKernel", rows: &SPLIT_ROWS }, Declared { library: "lib", name: "keysKernel", rows: &OTHER }];
    let p = parse("(define (p naf b d) (splitKernel #:buckets b #:depthInfo d #:naf naf) (keysKernel #:keys b))").unwrap();
    assert_eq!(check(p, &KS, &STRUCTS).unwrap_err(), ["p: line 1: b is passed as uint32_t to keysKernel's #:keys, and as W32 before"]);
}

#[test]
fn a_condition_reads_no_device_data() {
    let errs = checked(&LEVELS.replace("(when (< d (- n-levels 1))", "(when (= depth 0)")).unwrap_err();
    assert_eq!(errs, ["levels: line 7: a condition names depth, a buffer: the host reads scalars only"]);
}

#[test]
fn a_solved_scalar_need_not_be_passed_and_a_tuneable_may_be() {
    let c = checked(&LEVELS.replace("#:naf naf)", "#:naf naf #:wLocalSize 100)")).unwrap();
    let mut rec = Record(Vec::new());
    run(&c, &[("n-levels", 1), ("naf", 4), ("nab", 9)], &mut rec).unwrap();
    assert_eq!(rec.0, [r#"splitKernel [("buckets", 3), ("depthInfo", 4)] [("naf", 4), ("wLocalSize", 100)]"#]);
}

#[test]
fn parse_errors_name_their_line() {
    assert_eq!(parse("(define (p n)\n  (do ((d 0 (+ d 2))) ((= d n))))").unwrap_err(), "line 2: a loop is `(do ((v lo (+ v 1))) ((= v hi)) body ...)`");
    assert_eq!(parse("(define (p b)\n  (k b))").unwrap_err(), "line 2: k: each argument is by keyword (`#:row value`)");
    // The grammar's parser refuses a list left open where it stopped, and tier 1 a byte no class has.
    assert_eq!(parse("(define (p b)\n  (k #:x b)").unwrap_err(), "line 2: not an s-expression from here (byte 25)");
    assert_eq!(parse("(define (p b)\n  [k #:x b])").unwrap_err(), "line 1: not a program: a byte no program has");
}

/// The reader reads the grammar's tape: a comment is an extra, inside a list or between its items, and a keyword,
/// a number and a symbol are kinds of their own.
#[test]
fn comments_are_extras_and_atoms_are_kinds() {
    let text = "; a program\n(define (p ; its parameters\n  n b)\n  ; a launch\n  (do ((d 0 (+ d 1))) ((= d n)) (k #:x b #:n 12)))";
    let p = parse(text).unwrap();
    assert_eq!(p.params, ["n", "b"]);
    assert_eq!(p.sites, [Call { kernel: "k".into(), args: vec![("x".into(), Expr::Name("b".into())), ("n".into(), Expr::Int(12))], line: 5 }]);
}
