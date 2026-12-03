use super::*;
use rerail_c_lean::pp::{P, PpLexer};
use std::process::Command;

/// `forest/src`, where MLDB's tree is.
fn forest() -> String {
    format!("{}/../../../forest/src", std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"))
}

/// The tokens of preprocessed text, its `#` lines (line markers, pragmas) left out.
fn tokens(text: &str) -> Vec<String> {
    let b = text.as_bytes();
    let mut lx = PpLexer::new(b, Options::cpp(20, true));
    let mut v = Vec::new();
    loop {
        let t = lx.next_token();
        if t.kind == P::Eof {
            break;
        }
        if t.kind == P::Hash && t.flags & rerail_c_lean::pp::BOL != 0 {
            lx.skip_line();
            continue;
        }
        v.push(String::from_utf8_lossy(&b[t.start as usize..t.end as usize]).into_owned());
    }
    v
}

/// clang's `-E` of `main` under the same backend: no predefines but the language's (`-undef`), no system
/// headers, the same search order (the forest, then this crate's carried headers' directories on disk).
fn clang(backend: Backend, main: &str) -> Option<String> {
    let f = forest();
    let mut c = Command::new("clang");
    if backend.is_c() {
        c.args(["-x", "c", "-std=gnu99", "-undef", "-nostdinc", "-E", "-P", "-w"]);
    } else {
        c.args(["-x", "c++", "-std=gnu++20", "-undef", "-nostdinc", "-E", "-P", "-w"]);
    }
    // The carried headers' directories on disk: this crate's (`carried.rs`).
    let here = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    c.arg(format!("-I{f}")).arg(format!("-I{here}/mldb/builtin/{}/ukl", backend.dir())).arg(format!("-I{here}/mldb/block/ukl"));
    c.arg(format!("-I{here}/lib")).arg(format!("-I{here}"));
    for (n, v) in backend.predefines() {
        c.arg(format!("-D{n}={}", v.unwrap_or_default()));
    }
    let o = c.arg(main).output().ok()?;
    assert!(o.status.success(), "clang -E failed: {}", String::from_utf8_lossy(&o.stderr));
    Some(String::from_utf8_lossy(&o.stdout).into_owned())
}

/// Ours and clang's tokens are the same; on a difference, the first one with its context.
fn same_as_clang(backend: Backend, main: &str, min_tokens: usize) {
    let ours = Preprocess::new(backend).dir(forest()).run(main).unwrap_or_else(|e| panic!("{e}"));
    let Some(theirs) = clang(backend, main) else {
        eprintln!("no clang++ here: ours preprocessed {main} without error, unchecked against clang");
        return;
    };
    let (a, b) = (tokens(&ours), tokens(&theirs));
    if a != b {
        let k = a.iter().zip(&b).position(|(x, y)| x != y).unwrap_or(a.len().min(b.len()));
        let show = |v: &[String]| v[k.saturating_sub(8)..(k + 8).min(v.len())].join(" ");
        panic!("token {k} differs (ours {}, clang {}):\n  ours:  {}\n  clang: {}", a.len(), b.len(), show(&a), show(&b));
    }
    assert!(a.len() > min_tokens, "too few tokens ({}) for {main}", a.len());
}

/// Each library header alone, for each backend: it takes what it needs by `#include`, and preprocesses as clang does.
#[test]
fn every_library_header_stands_alone_on_every_backend() {
    let dir = format!("{}/lib", std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let backends = [Backend::Metal { version: 310 }, Backend::Cuda { sm: 121 }, Backend::Cuda { sm: 70 }, Backend::Hip { wave: 32 }, Backend::Hip { wave: 64 }, Backend::Cpu, Backend::OpenCl, Backend::Vec];
    for backend in backends {
        // A body is included by its header, with its parameters, and refuses to stand alone.
        for (name, _) in LIBRARY.iter().filter(|(n, _)| !n.starts_with("ukl/body/")) {
            // The shim's tokens, at least, and the header's own.
            same_as_clang(backend, &format!("{dir}/{name}"), 300);
        }
    }
}

/// The parameters a header takes from the grammar that includes it, as JSON's printed tier defines them.
const PARAMETERS: &[(&str, &str, &str)] = &[("ukl/lex_run.h", "UKL_LEX_LANES", "4u"), ("ukl/lex_run.h", "UKL_LEX_TYPES", "3u"), ("ukl/lex_run.h", "UKL_LEX_CARRIES", "uint32_t")];

/// The grammar a header takes from the file that includes it, where its parameters are functions and types too: the
/// least grammar of each, defined before its include, as the printed tiers define theirs.
const GRAMMARS: &[(&str, &str)] = &[(
    // `<ukl/long.h>`: a region of `"`…`"` with `\\` its escape, and a check of digits (two states, 0 then 1).
    "ukl/long.h",
    "#include <ukl/backend.h>\n\
     typedef struct TestLongR { bool ok; uint32_t v; } TestLongR;\n\
     UKL_INLINE TestLongR test_long_piece(UKL_GLOBAL const uint8_t* src, uint32_t s, uint32_t lo, uint32_t hi, uint32_t esc, uint32_t a, UKL_PRIVATE uint32_t* out)\n\
     { TestLongR r; r.ok = true; r.v = 0u; for (uint32_t j = lo; j < hi; j++) { if (src[j] == 0x22u && a == 0u) { r.ok = false; r.v = j; break; } } out[0] = s + esc; return r; }\n\
     UKL_INLINE uint32_t test_long_step(uint32_t q, uint32_t b) { return (b >= 0x30u && b <= 0x39u) ? 1u : q; }\n\
     UKL_INLINE bool test_long_ends(uint32_t b) { return !(b >= 0x30u && b <= 0x39u); }\n\
     UKL_INLINE void test_long_short(UKL_GLOBAL const uint8_t* src, uint32_t s, uint32_t b, UKL_PRIVATE uint32_t* t) { t[0] = s; t[1] = b + src[s]; }\n\
     #define UKL_LONG_R TestLongR\n\
     #define UKL_LONG_ARM(b) ((b) == 0x22u ? 1u : ((b) >= 0x30u && (b) <= 0x39u) ? 2u : 0u)\n\
     #define UKL_LONG_REGION_KIND 0u\n\
     #define UKL_LONG_CHECK_KIND 1u\n\
     #define UKL_LONG_PIECE(src, s, lo, hi, esc, a, out) test_long_piece(src, s, lo, hi, esc, a, out)\n\
     #define UKL_LONG_STEP(q, b) test_long_step(q, b)\n\
     #define UKL_LONG_CLASS(b) (((b) >= 0x30u && (b) <= 0x39u) ? 1u : 0u)\n\
     #define UKL_LONG_NEXT(q, k) ((k) == 1u ? 1u : (q))\n\
     #define UKL_LONG_STATES 2u\n\
     #define UKL_LONG_CLASSES 2u\n\
     #define UKL_LONG_FINAL 0x2u\n\
     #define UKL_LONG_ENDS(b) test_long_ends(b)\n\
     #define UKL_LONG_SUM_WORDS 8u\n\
     #define UKL_LONG_ESC 0x5cu\n\
     #define UKL_LONG_SHORT(src, s, b, t) test_long_short(src, s, b, t)\n",
)];

/// The OpenCL gate (decision 0440 §3.5): each library header, preprocessed for OpenCL, is OpenCL C 1.2 that clang's
/// front end accepts: with the SIMD group emulated (width 32), and at width 1.
#[test]
fn every_library_header_is_opencl_c_1_2() {
    let dir = format!("{}/lib", std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let tmp = std::env::temp_dir().join(format!("rerail-ukl-cl-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    for width in ["32u", "8u", "1u"] {
        for (name, _) in LIBRARY.iter().filter(|(n, _)| !n.starts_with("ukl/body/")) {
            let main = format!("{dir}/{name}");
            // A header with a grammar's parameters (the printer defines them before it is included) takes a grammar's.
            let mut p = Preprocess::new(Backend::OpenCl).define("UKL_SIMD_WIDTH", Some(width));
            for &(header, n, v) in PARAMETERS {
                if header == *name {
                    p = p.define(n, Some(v));
                }
            }
            // A header with a grammar of functions and types: after the least grammar (`GRAMMARS`).
            let src = match GRAMMARS.iter().find(|(header, _)| header == name) {
                Some((_, grammar)) => {
                    let at = format!("{dir}/<grammar of {name}>");
                    p.file(at.as_str(), format!("{grammar}#include <{name}>\n")).run(&at)
                }
                None => p.run(&main),
            }
            .unwrap_or_else(|e| panic!("{e}"));
            let file = tmp.join(format!("{}.cl", name.replace('/', "_")));
            std::fs::write(&file, &src).unwrap();
            let Ok(o) = Command::new("clang").args(["-x", "cl", "-cl-std=CL1.2", "-fsyntax-only", "-Werror=implicit-function-declaration"]).arg(&file).output() else {
                eprintln!("no clang here: {name} preprocessed for OpenCL, not compiled");
                return;
            };
            assert!(o.status.success(), "{name} at width {width} is not OpenCL C 1.2 ({}):\n{}", file.display(), String::from_utf8_lossy(&o.stderr).lines().take(30).collect::<Vec<_>>().join("\n"));
        }
    }
    std::fs::remove_dir_all(&tmp).ok();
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
    assert_eq!(out.matches("__ukl_params[] =").count(), 17, "one descriptor per kernel");
    let layouts = out.matches("__ukl_layout(unsigned long long").count();
    assert_eq!(layouts, 10, "one layout kernel per args structure");
    assert_eq!(out.matches("extern \"C\" __global__ void").count(), 17 + layouts);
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
    for n in crate::target::SHIPPED {
        assert!(Target::named(n).is_some_and(|t| t.form().is_some()), "{n} ships");
    }
}

/// Hand-offs between groups go through `<ukl/msg.h>` only (the WebGPU design page, "Hand-offs"): its messages, or its
/// share of plain data where the backend orders it. No other UKL source in the tree names the device fence, which is
/// `ukl/backend.h`'s for msg.h alone: a fence elsewhere would order nothing on WebGPU, so none compiles anywhere.
#[test]
fn only_msg_h_names_the_device_fence() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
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
