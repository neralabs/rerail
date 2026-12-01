//! The tape access library (AD-001; the page "Tape access library"): each way the engine reads a document's tape and
//! the index stored beside it, as one accessor written once over the `Tape` trait, the document's index (`DocIndex`)
//! and its lines, run over the homes `capture_homes_for_the_access_library` captured, in each format, and timed.
//!
//! `tape-lab DIR [LANG...]`: DIR holds `<lang>/<name>.src` and `<lang>/<format>/<name>.home`. Each accessor runs over
//! every file of a language in each format: a pass to warm, then a timed pass. Its answer, folded to a checksum, must be
//! the same in every format. Prints ns a unit (a node for a scan, a call for a point read) by accessor and format.
//! Timings only from `--profile profiling`, at `nice -n 19`.

mod access;

use access::{Ctx, VCtx, ACCESSORS, VIEW_ACCESSORS};
use rerail_tape_format::f16::{self, Tape16, Tape16Z, ZCache};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// One file's inputs: its source and its home in each format.
struct File {
    src: Vec<u8>,
    homes: Vec<(&'static str, Vec<u8>)>,
}

const FORMATS: [&str; 2] = ["16", "16z"];

fn load(dir: &Path, lang: &str) -> Vec<File> {
    let mut names: Vec<PathBuf> = std::fs::read_dir(dir.join(lang)).map(|rd| rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "src")).collect()).unwrap_or_default();
    names.sort();
    names
        .iter()
        .map(|p| {
            let stem = p.file_stem().unwrap().to_string_lossy().to_string();
            let homes = FORMATS.iter().filter_map(|f| std::fs::read(dir.join(lang).join(f).join(format!("{stem}.home"))).ok().map(|h| (*f, h))).collect();
            File { src: std::fs::read(p).unwrap(), homes }
        })
        .collect()
}

/// `accessor` over each file's tape in `format`: the fold of its answers, its units, and the time taken.
fn over(files: &[File], format: &str, accessor: &access::Accessor) -> (u64, u64, Duration) {
    let (mut sum, mut units, mut took) = (0u64, 0u64, Duration::ZERO);
    let mut add = |(s, u): (u64, u64), d: Duration| {
        sum = sum.wrapping_mul(31).wrapping_add(s);
        units += u;
        took += d;
    };
    for file in files {
        let Some((_, home)) = file.homes.iter().find(|h| h.0 == format) else { continue };
        let lang = f16::lang(home[f16::head::LANGUAGE]).expect("a language's table");
        match format {
            "16" => {
                let t = Tape16::from_bytes(rerail_tape_format::Vector::from(&home[..])).unwrap();
                let r = t.reader(lang).unwrap();
                let ctx = Ctx::new(&r, t.aux_bytes().expect("an index"), &home[t.lines_at()..], &file.src);
                let t0 = Instant::now();
                let out = (accessor.r16)(&ctx);
                add(out, t0.elapsed());
            }
            "16z" => {
                let t = Tape16Z::from_bytes(rerail_tape_format::Vector::from(&home[..])).unwrap();
                let cache = ZCache::of(std::iter::once(&t));
                let r = t.reader(lang, Some(&cache)).unwrap();
                let ctx = Ctx::new(&r, t.aux_bytes().expect("an index"), &home[t.lines_at()..], &file.src);
                let t0 = Instant::now();
                let out = (accessor.r16z)(&ctx);
                add(out, t0.elapsed());
            }
            _ => unreachable!(),
        }
    }
    (sum, units, took)
}

/// A view accessor over each file's tape in `format`, through the views' reads.
fn over_view(files: &[File], format: &str, accessor: &access::ViewAccessor) -> (u64, u64, Duration) {
    let (mut sum, mut units, mut took) = (0u64, 0u64, Duration::ZERO);
    for file in files {
        let Some((_, home)) = file.homes.iter().find(|h| h.0 == format) else { continue };
        let lang = f16::lang(home[f16::head::LANGUAGE]).expect("a language's table");
        let bytes = rerail_tape_format::Vector::from(&home[..]);
        let mut x = 0x9e37_79b9_7f4a_7c15u64;
        let out = match format {
            "16" => {
                let t = Tape16::from_bytes(bytes).unwrap();
                let v = t.placement().view(lang, 0).unwrap();
                let n = t.len() as u32;
                let random: Vec<u32> = (0..n).map(|_| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x % u64::from(n.max(1))) as u32 }).collect();
                let tb: &[u8] = t.home();
                let c = VCtx { t: rerail_reads::view_reads::Tape::new(tb, &v, std::ptr::null()), n, random: &random };
                let t0 = Instant::now();
                let out = (accessor.run)(&c);
                (out, t0.elapsed())
            }
            "16z" => {
                let t = Tape16Z::from_bytes(bytes).unwrap();
                let cache = ZCache::of(std::iter::once(&t));
                let tb: &[u8] = t.home();
                let v = cache.view_for(&t.view(lang).unwrap(), tb.as_ptr());
                let n = t.len() as u32;
                let random: Vec<u32> = (0..n).map(|_| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x % u64::from(n.max(1))) as u32 }).collect();
                let c = VCtx { t: rerail_reads::view_reads::Tape::new(tb, &v, cache.at()), n, random: &random };
                let t0 = Instant::now();
                let out = (accessor.run)(&c);
                (out, t0.elapsed())
            }
            _ => unreachable!(),
        };
        sum = sum.wrapping_mul(31).wrapping_add(out.0.0);
        units += out.0.1;
        took += out.1;
    }
    (sum, units, took)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let dir = PathBuf::from(args.first().expect("tape-lab DIR [LANG...]"));
    let only = std::env::var("TAPE_LAB_ONLY").ok();
    let langs: Vec<String> = if args.len() > 1 { args[1..].to_vec() } else { ["python", "json", "c", "cpp", "go", "kotlin", "scala", "swift"].map(String::from).to_vec() };
    for lang in &langs {
        let files = load(&dir, lang);
        if files.is_empty() {
            continue;
        }
        let nodes: usize = files.iter().filter_map(|f| f.homes.iter().find(|h| h.0 == "16")).map(|h| Tape16::from_bytes(rerail_tape_format::Vector::from(&h.1[..])).unwrap().len()).sum();
        println!("== {lang}: {} files, {nodes} nodes", files.len());
        println!("{:<22} {:>12} {:>12} {:>9}  {}", "accessor", "16 ns/unit", "16z ns/unit", "16z/16", "units");
        for a in ACCESSORS.iter().filter(|a| only.as_deref().is_none_or(|o| a.name.contains(o))) {
            let mut row = Vec::new();
            for format in FORMATS {
                over(&files, format, a);
                row.push(over(&files, format, a));
            }
            let same = row.iter().all(|r| r.0 == row[0].0);
            let ns: Vec<f64> = row.iter().map(|r| r.2.as_nanos() as f64 / r.1.max(1) as f64).collect();
            println!("{:<22} {:>12.2} {:>12.2} {:>8.2}x  {}{}", a.name, ns[0], ns[1], ns[1] / ns[0], row[0].1, if same { "" } else { "  ANSWERS DIFFER" });
        }
        for a in VIEW_ACCESSORS.iter().filter(|a| only.as_deref().is_none_or(|o| a.name.contains(o))) {
            let mut row = Vec::new();
            for format in FORMATS {
                over_view(&files, format, a);
                row.push(over_view(&files, format, a));
            }
            let same = row.iter().all(|r| r.0 == row[0].0);
            let ns: Vec<f64> = row.iter().map(|r| r.2.as_nanos() as f64 / r.1.max(1) as f64).collect();
            println!("{:<22} {:>12.2} {:>12.2} {:>8.2}x  {}{}", a.name, ns[0], ns[1], ns[1] / ns[0], row[0].1, if same { "" } else { "  ANSWERS DIFFER" });
        }
    }
}
