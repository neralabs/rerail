use super::*;
use rerail_ukl_rows::{Declared, DeclaredRow, DeclaredStruct};

const fn row(access: &'static str, ty: &'static str, name: &'static str, bounds: &'static str) -> DeclaredRow {
    DeclaredRow { access, ty, name, bounds }
}

static SPLIT_ROWS: [DeclaredRow; 5] = [
    row("ROBUFFER", "W32", "buckets", "[n]"),
    row("RWBUFFER", "TreeDepthInfo", "depthInfo", "[1]"),
    row("DOMAIN", "uint32_t", "f", "[naf]"),
    row("TUNE", "uint32_t", "wLocalSize", "localBucketMem / 16"),
    row("GRID", "uint32_t", "groups", "[naf]"),
];
static CLEAR_ROWS: [DeclaredRow; 3] = [
    row("RWBUFFER", "W32", "buckets", "[n]"),
    row("ARGS", "ClearArgs", "args", ""),
    row("GRID", "uint32_t", "groups", "[nab]"),
];

fn kernels() -> Vec<Declared> {
    vec![Declared { library: "lib", name: "split", rows: &SPLIT_ROWS }, Declared { library: "lib", name: "clear", rows: &CLEAR_ROWS }]
}

static CLEAR_FIELDS: [&str; 1] = ["nab"];
fn structs() -> Vec<DeclaredStruct> {
    vec![DeclaredStruct { name: "ClearArgs", fields: &CLEAR_FIELDS }]
}

const LEVELS: &str = "
// A tree's levels.
program levels(levels: u32, naf: u32, nab: u32, n: u32, localBucketMem: u32,
               buckets: inout W32, depthInfo: word TreeDepthInfo)
  launches <= 2 * levels
{
  for d in 0 .. levels {
    split
    if d == levels - 1 { break }
    clear
  }
}
";

struct Record(Vec<(String, i64)>);

impl Launcher for Record {
    fn launch(&mut self, _site: usize, kernel: &str, scalars: &HashMap<String, i64>) -> Result<(), String> {
        self.0.push((kernel.to_owned(), scalars["d"]));
        Ok(())
    }
}

#[test]
fn a_program_parses_checks_and_runs_its_launches_in_order() {
    let p = parse(LEVELS).unwrap();
    assert_eq!(p.sites, ["split", "clear"]);
    check(&p, &kernels(), &structs()).unwrap();
    let mut rec = Record(Vec::new());
    let report = run(&p, &[("levels", 3), ("naf", 4), ("nab", 9), ("n", 36), ("localBucketMem", 5500)], &mut rec).unwrap();
    let order: Vec<(&str, i64)> = rec.0.iter().map(|(k, d)| (k.as_str(), *d)).collect();
    assert_eq!(order, [("split", 0), ("clear", 0), ("split", 1), ("clear", 1), ("split", 2)]);
    assert_eq!(report.launches, 5);
}

#[test]
fn the_checker_names_each_difference_from_the_declarations() {
    let text = LEVELS.replace("buckets: inout W32", "buckets: in W16").replace(", nab: u32", "").replace("    clear\n", "    clear\n    sort\n");
    let errs = check(&parse(&text).unwrap(), &kernels(), &structs()).unwrap_err();
    let want = [
        "levels: split: buckets is W16 in the program, W32 in the kernel",
        "levels: clear: buckets is W16 in the program, W32 in the kernel",
        "levels: clear: it writes buckets (RWBUFFER), which the program has as `in`",
        "levels: clear: its GRID row groups needs nab, which the launch does not know",
        "levels: clear: its ARGS row args needs nab, which the launch does not know",
        "levels: no kernel sort is declared",
    ];
    for w in want {
        assert!(errs.iter().any(|e| e == w), "missing {w:?} in {errs:#?}");
    }
    assert_eq!(errs.len(), want.len(), "{errs:#?}");
}

#[test]
fn a_condition_reads_no_device_data() {
    let text = LEVELS.replace("if d == levels - 1", "if depthInfo == 0");
    let errs = check(&parse(&text).unwrap(), &kernels(), &structs()).unwrap_err();
    assert_eq!(errs, ["levels: a condition names depthInfo: a condition reads host scalars only"]);
}

#[test]
fn a_run_past_its_launch_bound_stops() {
    let text = LEVELS.replace("2 * levels", "levels");
    let p = parse(&text).unwrap();
    let mut rec = Record(Vec::new());
    let e = run(&p, &[("levels", 3), ("naf", 4), ("nab", 9), ("n", 36), ("localBucketMem", 5500)], &mut rec).unwrap_err();
    assert_eq!(e, "levels: launch 4 past the program's bound of 3");
    assert_eq!(rec.0.len(), 3);
}

#[test]
fn parse_errors_name_their_line() {
    assert_eq!(parse("program p() launches <= 1 {\n  for d in 0 .. {\n }\n}").unwrap_err(), "line 2: expected an expression");
    assert_eq!(parse("program p(x: f32) launches <= 1 {}").unwrap_err(), "line 1: x: `f32` is not a scalar type or in, out, inout, word");
}
