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
use rerail_tape_format::f16::{self, Tape16, Tape16Z, ZCache, g17::Tape17};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// One file's inputs: its source and its home in each format.
struct File {
    src: Vec<u8>,
    homes: Vec<(&'static str, Vec<u8>)>,
}

/// Format 17 (AD-004: 12 nodes to a 64-byte group) is made here from each file's format 16 home (`g17_of`), before the
/// clock starts, and read in place.
/// The formats a row reads, the first the one its ratios are to: `TAPE_LAB_FORMATS` (comma-separated), else 16, 16z
/// and 17. Format 17's variants (AD-008): `17` holds places and lines, `17p` places, `17l` lines, `17b` neither.
fn formats() -> &'static [&'static str] {
    static F: std::sync::OnceLock<Vec<&'static str>> = std::sync::OnceLock::new();
    F.get_or_init(|| match std::env::var("TAPE_LAB_FORMATS") {
        Ok(v) => v.split(',').map(|f| &*Box::leak(f.to_owned().into_boxed_str())).collect(),
        Err(_) => vec!["16", "16z", "17"],
    })
}

/// A format 17 variant's holds.
fn holds(format: &str) -> Option<f16::g17::Holds> {
    let (places, lines) = match format {
        "17" => (true, true),
        "17p" => (true, false),
        "17l" => (false, true),
        "17b" => (false, false),
        _ => return None,
    };
    Some(f16::g17::Holds { places, lines })
}

fn load(dir: &Path, lang: &str) -> Vec<File> {
    let mut names: Vec<PathBuf> = std::fs::read_dir(dir.join(lang)).map(|rd| rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "src")).collect()).unwrap_or_default();
    names.sort();
    names
        .iter()
        .map(|p| {
            let stem = p.file_stem().unwrap().to_string_lossy().to_string();
            let mut homes: Vec<(&'static str, Vec<u8>)> = ["16", "16z"].iter().filter_map(|f| std::fs::read(dir.join(lang).join(f).join(format!("{stem}.home"))).ok().map(|h| (*f, h))).collect();
            if let Some(h16) = homes.iter().find(|h| h.0 == "16").map(|h| h.1.clone()) {
                let l = f16::lang(h16[f16::head::LANGUAGE]).expect("a language's table");
                for f in formats().iter().filter(|f| holds(f).is_some()) {
                    homes.push((*f, f16::g17::g17_with(&h16, l, holds(f).unwrap()).expect("format 17 of a format 16 home")));
                }
            }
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
            f if holds(f).is_some() => {
                let t = Tape17::from_bytes(home).unwrap();
                let r = t.reader(lang).unwrap();
                let ctx = Ctx::new(&r, t.aux_bytes().expect("an index"), &home[t.lines_at()..], &file.src);
                let t0 = Instant::now();
                let out = (accessor.r17)(&ctx);
                add(out, t0.elapsed());
            }
            "16z" => {
                let t = Tape16Z::from_bytes(rerail_tape_format::Vector::from(&home[..])).unwrap();
                let cache = cache_for(&t);
                let r = t.reader(lang, Some(&cache)).unwrap();
                let ctx = Ctx::new(&r, t.aux_bytes().expect("an index"), &home[t.lines_at()..], &file.src);
                if cold() {
                    cache.empty();
                }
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
            f if holds(f).is_some() => {
                let t = Tape17::from_bytes(home).unwrap();
                let v = t.view(lang).unwrap();
                let tb: &[u8] = t.bytes();
                let n = t.len() as u32;
                let random: Vec<u32> = (0..n).map(|_| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x % u64::from(n.max(1))) as u32 }).collect();
                let c = VCtx { t: rerail_reads::view_reads::Tape::standalone(tb, &v), n, random: &random };
                let t0 = Instant::now();
                let out = (accessor.run)(&c);
                (out, t0.elapsed())
            }
            "16z" => {
                let t = Tape16Z::from_bytes(bytes).unwrap();
                let cache = cache_for(&t);
                let tb: &[u8] = t.home();
                let v = cache.view_for(&t.view(lang).unwrap());
                let n = t.len() as u32;
                let random: Vec<u32> = (0..n).map(|_| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x % u64::from(n.max(1))) as u32 }).collect();
                let c = VCtx { t: rerail_reads::view_reads::Tape::new(tb, &v, cache.at()), n, random: &random };
                // Each block decoded before the clock starts, as the tape's own reads' are (`Ctx::new` reads every
                // node): a row is reads of decoded blocks; `block_decode` is the decode.
                for b in (0..n).step_by(f16::Z).filter(|_| !cold()) {
                    std::hint::black_box(c.t.number(b));
                }
                let t0 = Instant::now();
                let out = (accessor.run)(&c);
                let took = t0.elapsed();
                if std::env::var_os("TAPE_LAB_COUNTS").is_some() {
                    // SAFETY: the cache's header, which no read uses now.
                    let k = unsafe { rerail_reads::view::cache::Counts::read(cache.at()) };
                    eprintln!("{format} {}: {} blocks, misses {}, failed {}, rotated {}", accessor.name, t.block_count(), k.misses, k.failed, k.rotated);
                }
                (out, took)
            }
            _ => unreachable!(),
        };
        sum = sum.wrapping_mul(31).wrapping_add(out.0.0);
        units += out.0.1;
        took += out.1;
    }
    (sum, units, took)
}

/// `TAPE_LAB_COLD=1`: each timed pass starts from an empty cache, so it decodes each block it reads at least once
/// (again after an eviction, where `RERAIL_ZCACHE_MB` makes the cache smaller than the file), as a join over a fresh
/// batch does: its rows are the formats' cost against format 16's with the decodes in. Else every block is decoded
/// before the clock starts, and a row is reads alone.
fn cold() -> bool {
    std::env::var_os("TAPE_LAB_COLD").is_some_and(|v| v == "1")
}

/// The batch cache a 16z or 17 tape is read through: room for all its blocks, or for `TAPE_LAB_CACHE_BLOCKS` (a batch
/// whose blocks outnumber its cache: reads miss and decode).
fn cache_for(t: &Tape16Z) -> ZCache {
    match std::env::var("TAPE_LAB_CACHE_BLOCKS").ok().and_then(|b| b.parse::<usize>().ok()) {
        Some(blocks) => ZCache::host(blocks, t.entry_size()),
        None => ZCache::of(std::iter::once(t)),
    }
}

/// Each block decoded once into a fresh cache (a read of its first node): ns a block, by format (16 reads in place).
fn decode_row(files: &[File]) {
    let mut row = Vec::new();
    // `TAPE_LAB_LAYOUTS=1`: the in-place layouts' sizes (raw, LZ4) against the homes', no rows.
    if std::env::var("TAPE_LAB_LAYOUTS").is_ok() {
        let mut sums: Vec<(&str, usize, usize)> = Vec::new();
        let mut homes = vec![0usize; formats().len()];
        for file in files {
            for (k, f) in formats().iter().enumerate() {
                homes[k] += file.homes.iter().find(|h| h.0 == *f).map_or(0, |h| h.1.len());
            }
            let Some((_, h16)) = file.homes.iter().find(|h| h.0 == "16") else { continue };
            let lang = f16::lang(h16[f16::head::LANGUAGE]).expect("a language's table");
            for (k, (name, r, z)) in f16::layout_sizes(h16, lang, &f16::lz4_hc).unwrap().into_iter().enumerate() {
                if sums.len() <= k {
                    sums.push((name, 0, 0));
                }
                sums[k].1 += r;
                sums[k].2 += z;
            }
        }
        println!("homes:{}", formats().iter().zip(&homes).map(|(f, h)| format!(" {f} {h}")).collect::<String>());
        for (name, r, z) in sums {
            println!("blocks {name:6} raw {r:>10} lz4 {z:>10}");
        }
        return;
    }
    // `TAPE_LAB_GROUPS=1`: the values a grouped node layout stores, by how many bytes each takes (the design survey
    // after AD-003), no rows.
    if std::env::var("TAPE_LAB_GROUPS").is_ok() {
        use rerail_reads::tape::f16 as r;
        // Per field (code, slot, gap, length, parent step, depth, newlines in the gap): values under 255, under 65535.
        const F: [&str; 8] = ["code", "slot", "gap", "length", "pstep", "depth", "gap_nl", "place"];
        // Newlines between consecutive starts: 0, 1, 2, 3 or more; a named node's place: under 16, 64, 255; the named
        // siblings a walk from the first passes (its place), summed.
        let (mut nl, mut place, mut hops, mut named_n) = ([0usize; 4], [0usize; 4], 0usize, 0usize);
        let (mut n, mut tape, mut home) = (0usize, 0usize, 0usize);
        let mut fit = [[0usize; 3]; F.len()];
        let mut widths = String::new();
        for file in files {
            let Some((_, h)) = file.homes.iter().find(|h| h.0 == "16") else { continue };
            let lang = f16::lang(h[f16::head::LANGUAGE]).expect("a language's table");
            let t = Tape16::from_bytes(rerail_tape_format::Vector::from(&h[..])).unwrap();
            let p = t.placement();
            widths = format!("widths {:?} cw {} vw {:?}", p.widths, p.cw, p.vw);
            let v = p.view(lang, 0).unwrap();
            let b: &[u8] = t.home();
            let rd = t.reader(lang).unwrap();
            use rerail_tape_format::tape::Tape;
            let m = t.len();
            n += m;
            tape += p.lines;
            home += h.len();
            let mut prev = 0u32;
            let mut depth = vec![0u32; m];
            let ix = rerail_tape_format::doc_index::DocIndex::read(t.aux_bytes().expect("an index")).expect("an index");
            // Each node's count of named children so far.
            let mut kids = vec![0u32; m];
            for i in 0..m {
                let x = i as u32;
                let s = r::start_next(b, &v, x, prev);
                let gap = s.wrapping_sub(prev) as u64;
                let nl_k = if i == 0 { 0 } else { file.src[prev as usize..s as usize].iter().filter(|&&c| c == b'\n').count() as u64 };
                prev = s;
                let par = rd.parent(i);
                if let Some(q) = par {
                    depth[i] = depth[q] + 1;
                }
                let code = r::number(b, &v, x);
                let mut pl = 0u64;
                if let Some(q) = par.filter(|_| ix.named(code)) {
                    pl = u64::from(kids[q]);
                    kids[q] += 1;
                    place[if pl < 16 { 0 } else if pl < 64 { 1 } else if pl < 255 { 2 } else { 3 }] += 1;
                    hops += pl as usize;
                    named_n += 1;
                }
                nl[(nl_k as usize).min(3)] += 1;
                let vals = [u64::from(code), r::slot(b, &v, x), gap, u64::from(r::length(b, &v, x)), par.map_or(0, |q| (i - q) as u64), u64::from(depth[i]), nl_k, pl];
                for (k, &val) in vals.iter().enumerate() {
                    fit[k][if val < 255 { 0 } else if val < 65535 { 1 } else { 2 }] += 1;
                }
            }
        }
        println!("{widths}; {n} nodes; format 16 tape {:.2} B/node (to its lines), home {:.2} B/node", tape as f64 / n as f64, home as f64 / n as f64);
        for (k, name) in F.iter().enumerate() {
            let f = fit[k];
            println!("  {name:7} 1B {:7.3}%  2B {:7.3}%  wider {:7.4}%", 100.0 * f[0] as f64 / n as f64, 100.0 * f[1] as f64 / n as f64, 100.0 * f[2] as f64 / n as f64);
        }
        let pc = |a: usize, of: usize| 100.0 * a as f64 / of.max(1) as f64;
        println!("  newlines before a start: 0 {:.2}%  1 {:.2}%  2 {:.2}%  3+ {:.3}%", pc(nl[0], n), pc(nl[1], n), pc(nl[2], n), pc(nl[3], n));
        println!("  named nodes {:.1}%; place <16 {:.2}%  <64 {:.2}%  <255 {:.3}%  more {:.3}%; mean place {:.1}", pc(named_n, n), pc(place[0], named_n), pc(place[1], named_n), pc(place[2], named_n), pc(place[3], named_n), hops as f64 / named_n.max(1) as f64);
        return;
    }
    // `TAPE_LAB_DECODE=FORMAT:N`: that format's decodes N times over (a profile's run), no row.
    if let Some((f, times)) = std::env::var("TAPE_LAB_DECODE").ok().and_then(|v| v.split_once(':').map(|(f, n)| (f.to_owned(), n.parse::<usize>().unwrap()))) {
        // Each file's cache made once and emptied in place before each round (its pages already touched): the
        // decodes alone timed.
        let (mut took, mut blocks) = (Duration::ZERO, 0u64);
        for file in files {
            let Some((_, home)) = file.homes.iter().find(|h| h.0 == f) else { continue };
            let lang = f16::lang(home[f16::head::LANGUAGE]).expect("a language's table");
            let t = Tape16Z::from_bytes(rerail_tape_format::Vector::from(&home[..])).unwrap();
            let cache = ZCache::of(std::iter::once(&t));
            let r = t.reader(lang, Some(&cache)).unwrap();
            use rerail_tape_format::tape::Tape;
            for _ in 0..times {
                cache.empty();
                let t0 = Instant::now();
                for b in 0..t.block_count() {
                    std::hint::black_box(r.code_and_end(b * f16::Z));
                }
                took += t0.elapsed();
                blocks += t.block_count() as u64;
            }
        }
        println!("decode {f}: {:.0} ns a block ({blocks} decodes)", took.as_nanos() as f64 / blocks.max(1) as f64);
        return;
    }
    for &format in formats() {
        let (mut sum, mut units, mut took) = (0u64, 0u64, Duration::ZERO);
        for file in files {
            let Some((_, home)) = file.homes.iter().find(|h| h.0 == format) else { continue };
            let lang = f16::lang(home[f16::head::LANGUAGE]).expect("a language's table");
            let bytes = rerail_tape_format::Vector::from(&home[..]);
            use rerail_tape_format::tape::Tape;
            if format == "16" {
                let t = Tape16::from_bytes(bytes).unwrap();
                let r = t.reader(lang).unwrap();
                let t0 = Instant::now();
                for b in 0..t.len().div_ceil(f16::Z) {
                    sum = sum.wrapping_mul(31).wrapping_add(r.code_and_end(b * f16::Z).1 as u64);
                    units += 1;
                }
                took += t0.elapsed();
            } else if holds(format).is_some() {
                // Read in place: a block's first read, no decode.
                let t = Tape17::from_bytes(home).unwrap();
                let r = t.reader(lang).unwrap();
                let t0 = Instant::now();
                for b in 0..t.len().div_ceil(f16::Z) {
                    sum = sum.wrapping_mul(31).wrapping_add(r.code_and_end(b * f16::Z).1 as u64);
                    units += 1;
                }
                took += t0.elapsed();
            } else {
                let t = Tape16Z::from_bytes(bytes).unwrap();
                let cache = ZCache::of(std::iter::once(&t));
                let r = t.reader(lang, Some(&cache)).unwrap();
                let t0 = Instant::now();
                for b in 0..t.block_count() {
                    sum = sum.wrapping_mul(31).wrapping_add(r.code_and_end(b * f16::Z).1 as u64);
                    units += 1;
                }
                took += t0.elapsed();
            }
        }
        row.push((sum, units, took));
    }
    print_row("block_decode", &row);
}

/// An accessor's row: ns a unit in each format (ns, not an answer, where a format's files are missing), and whether every
/// format's answers agree.
fn print_row(name: &str, row: &[(u64, u64, Duration)]) {
    let same = row.iter().all(|r| r.0 == row[0].0);
    if std::env::var_os("TAPE_LAB_SUMS").is_some() {
        println!("{name} sum {:016x}", row[0].0);
    }
    let ns: Vec<f64> = row.iter().map(|r| r.2.as_nanos() as f64 / r.1.max(1) as f64).collect();
    let times: String = ns.iter().map(|t| format!(" {t:>9.2}")).collect();
    let ratios: String = ns[1..].iter().map(|t| format!(" {:>6.2}x", t / ns[0])).collect();
    println!("{name:<22}{times} {ratios}  {}{}", row[0].1, if same { "" } else { "  ANSWERS DIFFER" });
}

/// `TAPE_LAB_SPIN=FORMAT:N`: the passes to make of `format` before its timed one.
fn spin(format: &str) -> Option<usize> {
    let v = std::env::var("TAPE_LAB_SPIN").ok()?;
    let (f, n) = v.split_once(':')?;
    (f == format).then(|| n.parse().ok()).flatten()
}

/// `g17_with` over every file's format 16 home in each format 17 variant the run reads: the faster of two passes, ns a
/// node (the conversion `TapeImage::written_16` makes at each write of format 17).
fn convert_row(files: &[File], nodes: usize) {
    let mut row = format!("{:<22}", "g17_with");
    for &format in formats() {
        let Some(holds) = holds(format) else {
            row += &format!(" {:>9}", "-");
            continue;
        };
        let pass = || {
            let t0 = Instant::now();
            for file in files {
                let Some((_, h16)) = file.homes.iter().find(|h| h.0 == "16") else { continue };
                let lang = f16::lang(h16[f16::head::LANGUAGE]).expect("a language's table");
                std::hint::black_box(f16::g17::g17_with(h16, lang, holds).expect("format 17 of a format 16 home"));
            }
            t0.elapsed()
        };
        let took = pass().min(pass());
        row += &format!(" {:>9.2}", took.as_nanos() as f64 / nodes.max(1) as f64);
    }
    println!("{row}  ns a node");
}

/// AD-011: each file's nodes (read off its format 16 home before the clock) written by the writer's ops, a commit a
/// node, with an auxiliary index laid from its record: in format 16 and made 17 by `g17_with` (the run's write of 17
/// before the direct writer), and by the writer in each column's format (16's column the format 16 writer's). The
/// faster of two passes, ns a node.
fn write_rows(files: &[File], nodes: usize) {
    use rerail_tape_format::tape::Tape;
    // Each file, its language's tag, and its nodes in preorder: code, start, end, subtree size.
    type Replay<'a> = (&'a File, u8, Vec<(u32, u64, u64, usize)>);
    let replays: Vec<Replay<'_>> = files
        .iter()
        .filter_map(|file| {
            let h16 = &file.homes.iter().find(|h| h.0 == "16")?.1;
            let tag = h16[f16::head::LANGUAGE];
            let t = Tape16::from_bytes(rerail_tape_format::Vector::from(&h16[..])).ok()?;
            let rd = t.reader(f16::lang(tag)?).ok()?;
            Some((file, tag, (0..rd.len()).map(|i| (rd.code(i), rd.start(i), rd.end(i), rd.subtree_end(i) - i)).collect()))
        })
        .collect();
    let named = rerail_tape_format::aux_index::CodeSets { named: rerail_tape_format::aux_index::named_codes(1 << 16, |c| c % 2 == 0), comments: rerail_tape_format::aux_index::named_codes(1 << 16, |c| c % 11 == 3) };
    let write = |w: &mut f16::Writer, nodes: &[(u32, u64, u64, usize)], src: &[u8]| -> f16::Finished {
        let mut ends: Vec<(usize, u64)> = Vec::new();
        for (i, &(code, start, end, size)) in nodes.iter().enumerate() {
            while ends.last().is_some_and(|e| e.0 <= i) {
                w.close(ends.pop().unwrap().1);
            }
            if size == 1 {
                w.leaf(code, start, end);
            } else {
                w.open(code, start);
                ends.push((i + size, end));
            }
            w.commit();
        }
        while let Some((_, end)) = ends.pop() {
            w.close(end);
        }
        let lay = |_: u8, record: &rerail_tape_format::aux_index::Nodes, _: Option<&f16::SourceDigest>| rerail_tape_format::aux_index::build_from(record, src, 7, &named, rerail_tape_format::aux_index::Sections::ALL);
        w.finish_laid(Some(&lay)).expect("the tape")
    };
    let lf = rerail_tape_format::newlines::Terminators::Lf;
    let (mut by16, mut direct) = (format!("{:<22}", "write 16 + g17_with"), format!("{:<22}", "write"));
    let per = |d: Duration| d.as_nanos() as f64 / nodes.max(1) as f64;
    for &format in formats() {
        let pass = |g17: Option<f16::g17::Holds>| {
            let t0 = Instant::now();
            for (file, tag, nodes) in &replays {
                let lang = f16::lang(*tag).expect("a language's table");
                let mut w = f16::Writer::empty();
                w.begin(&f16::Document { g17, ..f16::Document::new(lang, &file.src, *tag, false, true, nodes.len()) }, lf);
                std::hint::black_box(write(&mut w, nodes, &file.src));
            }
            t0.elapsed()
        };
        let Some(holds) = holds(format) else {
            by16 += &format!(" {:>9}", "-");
            direct += &if format == "16" { format!(" {:>9.2}", per(pass(None).min(pass(None)))) } else { format!(" {:>9}", "-") };
            continue;
        };
        let pass16 = || {
            let t0 = Instant::now();
            for (file, tag, nodes) in &replays {
                let lang = f16::lang(*tag).expect("a language's table");
                let mut w = f16::Writer::new(lang, &file.src, lf, *tag, false, true, nodes.len());
                let f = write(&mut w, nodes, &file.src);
                std::hint::black_box(f16::g17::g17_with(f.tape.extent(), lang, holds).expect("format 17"));
            }
            t0.elapsed()
        };
        by16 += &format!(" {:>9.2}", per(pass16().min(pass16())));
        direct += &format!(" {:>9.2}", per(pass(Some(holds)).min(pass(Some(holds)))));
    }
    println!("{by16}  ns a node");
    println!("{direct}  ns a node");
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
        let size = |f: &str| files.iter().filter_map(|x| x.homes.iter().find(|h| h.0 == f)).map(|h| h.1.len()).sum::<usize>();
        println!("home bytes:{}", formats().iter().map(|f| format!(" {f} {}", size(f))).collect::<String>());
        let names: String = formats().iter().map(|f| format!(" {f:>9}")).collect();
        let ratios: String = formats()[1..].iter().map(|f| format!(" {:>7}", format!("{f}/{}", formats()[0]))).collect();
        println!("{:<22}{names} {ratios}  units", "accessor");
        // Making format 17's home from format 16's (`g17_with`, the run's write of 17): ns a node, each variant.
        if only.as_deref().is_none_or(|o| "g17_with".contains(o)) {
            convert_row(&files, nodes);
        }
        if only.as_deref().is_none_or(|o| "write".contains(o)) {
            write_rows(&files, nodes);
        }
        // A 16z block's decode: formats 16 and 17 decode nothing (a block's first read is a point read).
        if formats().contains(&"16z") && only.as_deref().is_none_or(|o| "block_decode".contains(o)) {
            decode_row(&files);
        }
        for a in ACCESSORS.iter().filter(|a| only.as_deref().is_none_or(|o| a.name.contains(o))) {
            let mut row = Vec::new();
            for &format in formats() {
                over(&files, format, a);
                // `TAPE_LAB_SPIN=FORMAT:N`: N more passes of that format first, for a sampler to see.
                if let Some(n) = spin(format) {
                    (0..n).for_each(|_| _ = over(&files, format, a));
                }
                row.push(over(&files, format, a));
            }
            print_row(a.name, &row);
        }
        for a in VIEW_ACCESSORS.iter().filter(|a| only.as_deref().is_none_or(|o| a.name.contains(o))) {
            let mut row = Vec::new();
            for &format in formats() {
                over_view(&files, format, a);
                row.push(over_view(&files, format, a));
            }
            print_row(a.name, &row);
        }
    }
}
