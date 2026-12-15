use super::check::{forest, opencl_c_1_2, same_as_clang, tokens, BACKENDS};
use super::*;

/// The library's headers that stand alone: all but a body (included by its header, with its parameters), the
/// delta operations' (`ukl/delta/`), which a delta program includes after its descriptor reads and kernel arguments
/// (`rerail_delta_exec::ukl::program_text`), and which `rerail-delta-device`'s tests check in that context, and a
/// grammar's tier 2 templates (`TIER2_TEMPLATES`).
fn standing_alone() -> impl Iterator<Item = &'static str> {
    LIBRARY.iter().map(|(n, _)| *n).filter(|n| !n.starts_with("ukl/body/") && !n.starts_with("ukl/delta/") && !TIER2_TEMPLATES.contains(n))
}

/// Each library header alone, for each backend: it takes what it needs by `#include`, and preprocesses as clang does.
#[test]
fn every_library_header_stands_alone_on_every_backend() {
    let dir = format!("{}/lib", std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    for backend in BACKENDS {
        for name in standing_alone() {
            // The shim's tokens, at least, and the header's own.
            same_as_clang(backend, &format!("{dir}/{name}"), 300);
        }
    }
}

/// The parameters a header takes from the grammar that includes it, as JSON's printed tier defines them.
const PARAMETERS: &[(&str, &str, &str)] = &[("ukl/lex_run.h", "UKL_LEX_LANES", "4u"), ("ukl/lex_run.h", "UKL_LEX_TYPES", "3u"), ("ukl/lex_run.h", "UKL_LEX_CARRIES", "uint32_t")];

/// A header whose includer defines what it reads is included as its includers do: after a small grammar of its
/// parameters (`<ukl/long.h>`'s, the tier 2 template's: a region of one piece walker and a check of three states; B's
/// two kinds of bracket), after the views' reads (`<ukl/view_walks.h>`, as the join stages include it).
const INCLUDERS: &[(&str, &str)] = &[
    (
        "ukl/long.h",
    r"#include <ukl/backend.h>
typedef struct gate_R { bool ok; uint32_t v; } gate_R;
UKL_TABLE uint8_t gate_NEXT[6] = {1, 2, 2, 255, 255, 2};
UKL_INLINE gate_R gate_piece(UKL_GLOBAL const uint8_t* src, uint32_t s, uint32_t lo, uint32_t hi, bool esc, uint32_t a, UKL_PRIVATE uint32_t* out)
{
    gate_R r;
    r.ok = !esc && a <= lo && src[lo] != 0u;
    r.v = lo;
    out[0] = 1u;
    out[1] = s;
    out[2] = hi;
    out[3] = 0u;
    return r;
}
UKL_INLINE uint32_t gate_step(uint32_t q, uint32_t b) { return b == 0x30u ? q : 0xffu; }
UKL_INLINE bool gate_ends(uint32_t b) { return b == 0x20u; }
UKL_INLINE void gate_short(UKL_GLOBAL const uint8_t* src, uint32_t s, uint32_t b, UKL_PRIVATE uint32_t* t) { t[0] = s + (src[s] == b ? 1u : 0u); }
#define UKL_LONG_R gate_R
#define UKL_LONG_ARM(b) ((b) == 0x22u ? 1u : (b) == 0x30u ? 2u : 0u)
#define UKL_LONG_REGION_KIND 0u
#define UKL_LONG_CHECK_KIND 4u
#define UKL_LONG_PIECE(src, s, lo, hi, esc, a, out) gate_piece(src, s, lo, hi, esc, a, out)
#define UKL_LONG_STEP(q, b) gate_step(q, b)
#define UKL_LONG_CLASS(b) ((b) == 0x30u ? 1u : 0u)
#define UKL_LONG_NEXT(q, k) ((uint32_t)gate_NEXT[(q) * 2u + (k)])
#define UKL_LONG_STATES 3u
#define UKL_LONG_CLASSES 2u
#define UKL_LONG_FINAL 0x4u
#define UKL_LONG_ENDS(b) gate_ends(b)
#define UKL_LONG_SUM_WORDS 6u
#define UKL_LONG_ESC 0x5cu
#define UKL_LONG_SHORT(src, s, b, t) gate_short(src, s, b, t)
#include <ukl/long.h>
",
    ),
    (
        "ukl/brackets.h",
        r"#include <ukl/backend.h>
#define UKL_B_BRACKET(b) ((b) == 0x5bu ? 2u : (b) == 0x5du ? 1u : (b) == 0x7bu ? 4u : (b) == 0x7du ? 3u : 0u)
#define UKL_B_KIND_BITS 1u
#define UKL_B_DEPTH 64u
#include <ukl/brackets.h>
",
    ),
    (
        "ukl/view_walks.h",
        r"#include <ukl/backend.h>
#define CLIF_VIEW_SPACE UKL_GLOBAL
#include <ukl/reads/relation.h>
#include <ukl/reads/view.h>
#include <ukl/view_walks.h>
",
    ),
];

/// The headers a grammar's printed tier 2 includes after its tables and parameters (JSON's, `rerail-json-aot`'s
/// `tier2.uglykl`: its step table, its walk's functions, its writer's widths), each refusing to be included without
/// them. Their gate is the tier's, in `rerail-gpu`: `json_tier2_is_opencl_c_1_2`, and each device's compile of the tier.
const TIER2_TEMPLATES: &[&str] = &["ukl/part1.h", "ukl/part1_run.h", "ukl/part2.h", "ukl/part2_run.h", "ukl/part2_walk.h", "ukl/part2_struct.h", "ukl/part2_chunk.h", "ukl/finish_run.h", "ukl/writer_mid.h"];

/// The OpenCL gate (decision 0440 §3.5): each library header that stands alone, preprocessed for OpenCL, is OpenCL C
/// 1.2 that clang's front end accepts: with the SIMD group emulated (width 32), and at widths 8 and 1.
#[test]
fn every_library_header_is_opencl_c_1_2() {
    let dir = format!("{}/lib", std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    for width in ["32u", "8u", "1u"] {
        for name in standing_alone() {
            let main = format!("{dir}/{name}");
            // A header with a grammar's parameters (the printer defines them before it is included) takes a grammar's.
            let mut p = Preprocess::new(Backend::OpenCl).define("UKL_SIMD_WIDTH", Some(width));
            for &(header, n, v) in PARAMETERS {
                if header == name {
                    p = p.define(n, Some(v));
                }
            }
            let src = match INCLUDERS.iter().find(|(header, _)| *header == name) {
                Some((_, includer)) => p.file("/mem/includer.cl", *includer).run("/mem/includer.cl"),
                None => p.run(&main),
            }
            .unwrap_or_else(|e| panic!("{e}"));
            let Some(checked) = opencl_c_1_2(&format!("{name} at width {width}"), &src) else {
                eprintln!("no clang here: {name} preprocessed for OpenCL, not compiled");
                return;
            };
            checked.unwrap_or_else(|e| panic!("not OpenCL C 1.2: {e}"));
        }
    }
}

/// The library's functions, preprocessed for each C++ GPU backend, are each defined once: a name and its parameters'
/// tokens at file scope before a body. Two merged branches each gave CUDA the coherent word's atomics, in its section
/// and after the sections; NVRTC refused every kernel, and preprocessing alone passed.
#[test]
fn each_library_function_is_defined_once_on_every_backend() {
    let k = "#include <ukl/backend.h>\n#include <ukl/memory.h>\n#include <ukl/simd.h>\n#include <ukl/group.h>\n";
    for backend in [Backend::Metal { version: 310 }, Backend::Cuda { sm: 121 }, Backend::Cuda { sm: 70 }, Backend::Hip { wave: 32 }, Backend::Hip { wave: 64 }] {
        let t = tokens(&Preprocess::new(backend).file("/mem/k", k).run("/mem/k").unwrap_or_else(|e| panic!("{backend:?}: {e}")));
        let mut seen = std::collections::HashSet::new();
        let (mut depth, mut i) = (0usize, 0);
        while i < t.len() {
            match t[i].as_str() {
                "{" => depth += 1,
                "}" => depth = depth.saturating_sub(1),
                "(" if depth == 0 && i > 0 && t[i - 1].starts_with("ukl_") => {
                    let (from, mut paren, mut j) = (i - 1, 0usize, i);
                    while j < t.len() {
                        paren = match t[j].as_str() {
                            "(" => paren + 1,
                            ")" => paren - 1,
                            _ => paren,
                        };
                        j += 1;
                        if paren == 0 {
                            break;
                        }
                    }
                    if t.get(j).is_some_and(|b| b == "{") {
                        let sig = t[from..j].join(" ");
                        assert!(seen.insert(sig.clone()), "{backend:?}: {sig} is defined twice");
                    }
                    i = j;
                    continue;
                }
                _ => {}
            }
            i += 1;
        }
        assert!(seen.iter().any(|s| s.starts_with("ukl_atomic_add (")), "{backend:?}: the atomics were found");
    }
}

/// A kernel reaches the library by `<ukl/...>`, from memory as from disk: the carried copy.
#[test]
fn a_kernel_includes_the_library() {
    let k = "#include <ukl/scan.h>\n";
    let cuda = Preprocess::new(Backend::Cuda { sm: 121 }).file("/mem/k.cu", k).run("/mem/k.cu").unwrap();
    assert!(cuda.contains("ukl_scan_u32_tiles__ukl_params"), "the scan's kernels, with their rows");
    assert!(cuda.contains("__reduce_add_sync"), "sm 8.0 and up: the native warp sum");
    let old = Preprocess::new(Backend::Cuda { sm: 70 }).file("/mem/k.cu", k).run("/mem/k.cu").unwrap();
    assert!(!old.contains("__reduce_add_sync"), "sm 7.0: the reference sum, by shuffles");
    let metal = Preprocess::new(Backend::Metal { version: 310 }).file("/mem/k", k).run("/mem/k").unwrap();
    assert!(metal.contains("simd_prefix_inclusive_sum"), "Metal's native scan");
    // HIP: CUDA's kernels and rows, AMD's maskless shuffles, none of CUDA's `*_sync` nor its PTX.
    let hip = Preprocess::new(Backend::Hip { wave: 32 }).file("/mem/k.hip", k).run("/mem/k.hip").unwrap();
    assert!(hip.contains("ukl_scan_u32_tiles__ukl_params"), "HIP: the scan's kernels, with their rows");
    assert!(hip.contains("__shfl_xor(") && hip.contains("__ballot("), "HIP's shuffles and ballot");
    assert!(!hip.contains("_sync(") && !hip.contains("__CUDA_ARCH__") && !hip.contains("asm("), "nothing of CUDA's own");
}

/// The random forest's kernels for Metal, as `forest/build.rs` preprocesses them.
#[test]
fn metal_random_forest_kernels_preprocess_as_clang_does() {
    same_as_clang(Backend::Metal { version: 310 }, &format!("{}/mldb/plugins/jml/randomforest_kernels_ukl.h", forest()), 1000);
}

/// The same source for CUDA: one `extern "C" __global__` entry per kernel, its threadgroup storage declared.
#[test]
fn cuda_random_forest_kernels_preprocess_as_clang_does() {
    let main = format!("{}/mldb/plugins/jml/randomforest_kernels_ukl.h", forest());
    same_as_clang(Backend::Cuda { sm: 121 }, &main, 1000);
    let out = Preprocess::new(Backend::Cuda { sm: 121 }).dir(forest()).run(&main).unwrap();
    // An entry and its rows' descriptor per kernel; a layout kernel per reflected `args` structure.
    assert_eq!(out.matches("__ukl_params[] =").count(), 37, "one descriptor per kernel");
    let layouts = out.matches("__ukl_layout(unsigned long long").count();
    assert_eq!(layouts, 31, "one layout kernel per args structure");
    assert_eq!(out.matches("extern \"C\" __global__ void").count(), 37 + layouts);
    assert!(out.contains("__shared__ WIndexed wStartBest[2];"), "a SHARED row declares its storage");
}

/// A header the search does not find fails the kernel, naming it.
#[test]
fn a_missing_header_is_an_error() {
    let e = Preprocess::new(Backend::Metal { version: 310 })
        .file("/mem/k.metal", "#include <no_such_header.h>\nint x;\n")
        .run("/mem/k.metal")
        .unwrap_err();
    assert!(e.to_string().contains("NotFound"), "{e}");
}

/// A kernel held in memory reaches the carried shim: `ukl_shim.h` picks the backend from the predefines.
#[test]
fn an_in_memory_kernel_gets_its_backends_shim() {
    let k = "#include <ukl>\nKERNEL_RETURN();\nukl_threadgroup_barrier();\n";
    let metal = Preprocess::new(Backend::Metal { version: 310 }).file("/mem/k", k).run("/mem/k").unwrap();
    assert!(metal.contains("threadgroup_barrier(mem_flags::mem_threadgroup)"), "{metal}");
}

/// A hand-written MSL kernel that takes the tape's reads (decision 0440 §3.3): the Metal front end's own headers left
/// to it, the reads' hooks as the kernel defines them, and the tape's two sets of reads refused together.
#[test]
fn a_metal_kernel_takes_the_tapes_reads() {
    let k = "#include <metal_stdlib>\nusing namespace metal;\n#define CLIF_VIEW_SPACE device\n#define clif_view(v, a) the_kernels_view(v, a)\n#include <ukl/reads/tape.h>\nkernel void k() {}\n";
    let out = crate::metal_source(&crate::Target::named("apple7").unwrap(), "k.metal", k).unwrap_or_else(|e| panic!("{e}"));
    let squeezed: String = out.chars().filter(|c| !c.is_whitespace()).collect();
    assert!(squeezed.contains("clif_tape_number(deviceconstuint8_t*t,deviceconstuint32_t*v"), "the view where the kernel reads it");
    assert!(out.contains("the_kernels_view(v,") || out.contains("the_kernels_view(v ,"), "the kernel's load of the view");
    assert!(!out.contains("metal_stdlib"), "the front end's own header, left to it");
    assert!(crate::takes_library(k) && !crate::takes_library("#include <metal_stdlib>\n"));
    let both = "#include <ukl/reads/tape.h>\n#include <ukl/reads/tape_z.h>\n";
    assert!(crate::metal_source(&crate::Target::named("apple7").unwrap(), "both.metal", both).is_err(), "one set of the tape's reads");
}

/// Windows' LLP64: an integer literal's `long` suffix is written `long long`, so `(1ul << 39) - 1` and `~0ul` are the
/// 64-bit values UKL means; other literals are as written.
#[test]
fn a_long_literal_is_long_long_where_long_is_32_bits() {
    let w = |t: &str| super::long_long(t.as_bytes()).map(|v| String::from_utf8(v).unwrap());
    assert_eq!(w("1ul").as_deref(), Some("1ull"));
    assert_eq!(w("0x8000000000000000UL").as_deref(), Some("0x8000000000000000ull"));
    assert_eq!(w("7lu").as_deref(), Some("7ull"));
    assert_eq!(w("3L").as_deref(), Some("3ll"));
    for same in ["1ull", "2ll", "5u", "9", "1.0", "1e5", "0x1p3", "x1ul", "2.5l"] {
        assert_eq!(w(same), None, "{same}");
    }
}

/// The fingerprint computed when the crate is compiled is the hash it was computed as at each call: FNV-1a over each
/// carried file's name and text, each followed by a 0. A changed value would key every stored kernel anew.
#[test]
fn the_fingerprint_is_fnv_over_the_carried_files() {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for (name, text) in HEADERS.iter().chain(LIBRARY) {
        for b in name.bytes().chain([0]).chain(text.bytes()).chain([0]) {
            h = (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    assert_eq!(fingerprint(), h);
}

/// Decision 0645: each backend's names give their targets, the same every time; other names give none.
#[test]
fn targets_are_their_names() {
    use crate::Target;
    let m5 = Target::named("apple10").unwrap();
    assert_eq!(m5.backend, Backend::Metal { version: 400 });
    assert_eq!(m5.defines, [("UKL_HAS_MATMUL2D".to_string(), "1".to_string())]);
    assert_eq!(Target::named("apple7").unwrap().defines, []);
    // The M1s' tier (decision 0672): apple7's version, its large bodies called.
    let g13 = Target::named("apple7-g13").unwrap();
    assert_eq!((g13.backend, g13.defines), (Backend::Metal { version: 310 }, vec![("UKL_METAL_G13".to_string(), "1".to_string())]));
    assert_eq!(Target::named("sm_121").unwrap().backend, Backend::Cuda { sm: 121 });
    assert_eq!(Target::named("gfx90a").unwrap().backend, Backend::Hip { wave: 64 });
    let rdna2 = Target::named("gfx1035").unwrap();
    assert_eq!((rdna2.backend, rdna2.defines.len()), (Backend::Hip { wave: 32 }, 1));
    assert_eq!(Target::named("gfx11-generic").unwrap().defines, []);
    assert!(Target::named("gfx1035").unwrap().shippable() && !Target::local(Backend::Cpu, Vec::new()).shippable());
    for bad in ["apple8", "sm_", "sm_x", "sm_30", "gfx", "gfx-generic", "cpu"] {
        assert!(Target::named(bad).is_none(), "{bad}");
    }
    assert_eq!(Target::named("sm_80"), Target::named("sm_80"));
}

/// Decision 0645 step 2: the targets whose code a device runs, best first; the forms they ship as.
#[test]
fn a_target_runs_its_own_and_its_compatible_targets_code() {
    let runs = |n: &str| Target::named(n).unwrap().runs();
    assert_eq!(runs("apple10"), ["apple10", "apple7"]);
    assert_eq!(runs("apple7"), ["apple7"]);
    // A G13's text is its own: it runs no other tier's code, and no other tier runs its.
    assert_eq!(runs("apple7-g13"), ["apple7-g13"]);
    assert_eq!(runs("sm_86"), ["sm_86", "sm_80", "compute_80", "compute_70"]);
    assert_eq!(runs("sm_121"), ["sm_121", "sm_120", "compute_80", "compute_70"]);
    assert_eq!(runs("sm_70"), ["sm_70", "compute_70"]);
    assert_eq!(runs("gfx1035"), ["gfx1035", "gfx10-3-generic"]);
    assert_eq!(runs("gfx942"), ["gfx942", "gfx9-4-generic"]);
    assert_eq!(Target::named("compute_80").unwrap().backend, Backend::Cuda { sm: 80 });
    let form = |n: &str| Target::named(n).unwrap().form();
    assert_eq!((form("apple7"), form("sm_70"), form("compute_80"), form("gfx11-generic")), (Some("metallib"), Some("cubin"), Some("ptx"), Some("hsaco")));
    assert_eq!(Target::local(Backend::OpenCl, Vec::new()).form(), None);
    assert!(Target::named("gfx10-3-generic").unwrap().defines.is_empty(), "the generic RDNA2 target takes no dot products");
    assert_eq!(Target::named("gfx9-4-generic").unwrap().backend, Backend::Hip { wave: 64 });
    for n in crate::target::shipped() {
        assert!(Target::named(n).is_some_and(|t| t.form().is_some()), "{n} ships");
    }
}

/// Decision 0651 §3: the targets a release ships are the kernels packages' (`PACKAGES`); each is in one package of a
/// system at most, and a device of each finds the package that holds it.
#[test]
fn every_shipped_target_is_in_one_package_of_its_system() {
    use crate::target::{package_for, shipped, PACKAGES};
    let mut all = shipped();
    all.sort_unstable();
    let mut was = vec![
        "apple7", "apple7-g13", "apple10", "sm_70", "sm_75", "sm_80", "sm_86", "sm_89", "sm_90", "sm_100", "sm_120", "sm_121", "compute_70", "compute_80", "gfx1030", "gfx1031", "gfx1032",
        "gfx1033", "gfx1034", "gfx1035", "gfx1036", "gfx1100", "gfx1101", "gfx1102", "gfx1103", "gfx1150", "gfx1151", "gfx1200", "gfx1201", "gfx90a", "gfx942", "gfx950",
    ];
    was.sort_unstable();
    assert_eq!(all, was, "the targets decision 0645 shipped in one package");
    for (i, p) in PACKAGES.iter().enumerate() {
        assert!(p.name.starts_with("@neralabs/rerail-kernels-"), "{}", p.name);
        assert!(PACKAGES[..i].iter().all(|q| q.name != p.name), "{} twice", p.name);
        for cpu in p.cpu {
            for t in p.targets {
                let others: Vec<&str> = PACKAGES.iter().filter(|q| q.os == p.os && q.cpu.contains(cpu) && q.targets.contains(t)).map(|q| q.name).collect();
                assert_eq!(others, [p.name], "{t} on {} {cpu}", p.os);
                assert_eq!(package_for(&Target::named(t).unwrap(), p.os, cpu), Some(p), "{t} on {} {cpu}", p.os);
            }
        }
    }
}

/// Decision 0651 §5: the release's kernels job ships every package of the table, each on a runner of its system, and no
/// other: its matrix lists `{ runner: <runner>, package: <name without @neralabs/rerail-kernels-> }` entry for entry.
#[test]
fn the_release_ships_every_kernels_package() {
    let root = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR")).join("../../..");
    let workflow = std::fs::read_to_string(root.join(".github/workflows/package.yml")).unwrap();
    let mut shipped: Vec<(String, String)> = workflow
        .lines()
        .filter_map(|l| {
            let entry = l.trim().strip_prefix("- { runner: ")?.strip_suffix(" }")?;
            let (runner, package) = entry.split_once(", package: ")?;
            Some((format!("@neralabs/rerail-kernels-{package}"), runner.to_owned()))
        })
        .collect();
    shipped.sort();
    let runner = |os: &str| match os {
        "darwin" => "macos-15",
        "win32" => "windows-2025",
        _ => "ubuntu-24.04",
    };
    let mut table: Vec<(String, String)> = crate::target::PACKAGES.iter().map(|p| (p.name.to_owned(), runner(p.os).to_owned())).collect();
    table.sort();
    assert_eq!(shipped, table, "package.yml's kernels matrix and rerail_ukl::target::PACKAGES");
}

/// Decision 0651 §2: a device takes the first package of its system that holds a target it runs, a GPU newer than the
/// table its PTX; none where no package of its system holds its code.
#[test]
fn a_device_needs_the_package_of_the_first_target_it_runs() {
    use crate::target::package_for;
    let needs = |t: &str, os: &str, cpu: &str| package_for(&Target::named(t).unwrap(), os, cpu).map(|p| p.name);
    assert_eq!(needs("apple10", "darwin", "arm64"), Some("@neralabs/rerail-kernels-metal"));
    assert_eq!(needs("apple7", "darwin", "x64"), None, "no package for an Intel Mac");
    // A GPU newer than the table, and one between its rows (the Jetson Orin), take the newest PTX they run.
    assert_eq!(needs("sm_130", "linux", "x64"), Some("@neralabs/rerail-kernels-cuda-sm8-linux"));
    assert_eq!(needs("sm_87", "linux", "arm64"), Some("@neralabs/rerail-kernels-cuda-sm8-linux"));
    assert_eq!(needs("sm_121", "linux", "arm64"), Some("@neralabs/rerail-kernels-cuda-sm9-12-linux"));
    // Windows has no package of the data-centre parts.
    assert_eq!(needs("sm_90", "win32", "x64"), Some("@neralabs/rerail-kernels-cuda-sm8-windows"));
    assert_eq!(needs("sm_120", "win32", "x64"), Some("@neralabs/rerail-kernels-cuda-sm12-windows"));
    assert_eq!(needs("sm_86", "win32", "arm64"), None);
    assert_eq!(needs("gfx1035", "linux", "x64"), Some("@neralabs/rerail-kernels-amd-rdna2-linux"));
    assert_eq!(needs("gfx1035", "win32", "x64"), None, "AMD's Windows kernels compile where they run");
    assert_eq!(needs("gfx1152", "linux", "x64"), None, "its generic target ships in no package");
    assert_eq!(package_for(&Target::local(Backend::Cpu, Vec::new()), "linux", "x64"), None);
}

/// Hand-offs between groups go through `<ukl/msg.h>` only (the WebGPU design page, "Hand-offs"): its messages, or its
/// share of plain data where the backend orders it. No other UKL source in the tree names the device fence, which is
/// `ukl/backend.h`'s for msg.h alone: a fence elsewhere would order nothing on WebGPU, so none compiles anywhere.
#[test]
fn only_msg_h_names_the_device_fence() {
    let root = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR")).join("../../..");
    let mut found = Vec::new();
    let mut dirs = vec![root.clone()];
    while let Some(d) = dirs.pop() {
        let Ok(entries) = std::fs::read_dir(&d) else { continue };
        for e in entries.flatten() {
            let p = e.path();
            let name = e.file_name().to_string_lossy().into_owned();
            if p.is_dir() {
                if !name.starts_with('.') && !["target", "node_modules", "tmp", "vendor"].contains(&name.as_str()) {
                    dirs.push(p);
                }
                continue;
            }
            if !(name.ends_with(".uglykl") || name.ends_with(".h") || name.ends_with(".metal")) || name == "msg.h" {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&p) else { continue };
            for (k, line) in text.lines().enumerate() {
                let defines = name == "backend.h" && line.starts_with("UKL_INLINE void ukl_msg_fence_device()");
                if (line.contains("ukl_msg_fence_device") && !defines) || line.contains("ukl_fence_device") {
                    found.push(format!("{}:{}: {}", p.strip_prefix(&root).unwrap_or(&p).display(), k + 1, line.trim()));
                }
            }
        }
    }
    assert!(found.is_empty(), "the device fence named outside ukl/msg.h (a hand-off is a message, or msg.h's share):\n{}", found.join("\n"));
}
