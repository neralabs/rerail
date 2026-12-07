/// The UKL library's test kernels (`gpu/src/library_tests.uglykl`), the first gate (decision 0567, step 1).
const LIBRARY_TESTS: &str = include_str!("../../../../gpu/src/library_tests.uglykl");

/// The library's test kernels preprocess for the `Vec` backend, its intrinsics `__ukl_*`, and C's parser reads them whole.
#[test]
fn the_library_tests_are_one_c_tape() {
    let src = super::source("/<kernels>/library_tests.uglykl", LIBRARY_TESTS, &[]).unwrap();
    assert!(src.text().contains("__ukl_sg_ballot") && !src.text().contains("sub_group_"), "the SIMD group's intrinsics, not OpenCL's");
    let tape = super::c_tape(&src).unwrap();
    assert!(tape.tape.len() > 10_000, "a tape of the whole source");
}

/// Writes the preprocessed library tests to `RERAIL_UKL_VEC_DUMP`, when set: for reading what the parser sees.
#[test]
fn the_library_tests_source_is_dumped_when_asked() {
    if let Ok(path) = std::env::var("RERAIL_UKL_VEC_DUMP") {
        std::fs::write(path, super::source("/<kernels>/library_tests.uglykl", LIBRARY_TESTS, &[]).unwrap().text()).unwrap();
    }
}


/// The library's test kernels lower to one kernel tape, and each kernel vectorizes: inlined, its uniformity found,
/// the barrier rule proven (decision 0567, step 2).
#[test]
fn the_library_tests_lower_and_vectorize() {
    let src = super::source("/<kernels>/library_tests.uglykl", LIBRARY_TESTS, &[]).unwrap();
    let tape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &tape).unwrap_or_else(|e| panic!("{e}"));
    for name in ["t_simd", "t_group", "t_lz4", "t_stage_sort", "t_workqueue_sg", "ukl_radix_u64_scatter"] {
        let k = p.kernel(name).unwrap_or_else(|| panic!("no kernel {name}"));
        assert!(p.stacks[k as usize] > 0, "{name}'s stack");
    }
    let mut cut = 0;
    for (k, f) in p.funcs.iter().enumerate().filter(|(_, f)| f.kernel) {
        let vk = super::vector::vectorize(&p, k as u32).unwrap_or_else(|e| panic!("{}: {e}", f.name));
        let v = super::k::View::new(&vk.tape);
        cut += usize::from(v.gsync(0));
        ssa_of(&p, &vk);
    }
    assert!(cut > 0, "some kernels have threadgroup barriers: the cut");
}

/// A kernel's vectorizing: its error, if it is refused.
fn vectorized(body: &str) -> Result<(), String> {
    let text = format!(
        "#include <ukl/memory.h>\n#include <ukl/group.h>\n\nUKL_DEFINE_KERNEL(rule, t_rule,\n                  RWBUFFER, uint32_t, out, \"[64]\",\n                  LID0,     uint32_t, lid, ,\n                  LANE,     uint16_t, lane, )\n{{\n{body}\n}}\n"
    );
    let src = super::source("/<kernels>/rule.uglykl", &text, &[]).map_err(|e| e.to_string())?;
    let tape = super::c_tape(&src).map_err(|e| e.to_string())?;
    let p = super::lower::lower(&src, &tape).map_err(|e| e.to_string())?;
    let k = p.kernel("t_rule").expect("the kernel");
    super::vector::vectorize(&p, k).map(|_| ()).map_err(|e| e.0)
}

/// A barrier some of the group's threads skip, which the rest then meet again, breaks the barrier rule: the kernel
/// is refused, naming the barrier and the branch (decision 0567 §3).
#[test]
fn a_barrier_some_threads_skip_is_refused_with_its_place() {
    let e = vectorized("    if (lid < 16u)\n        ukl_tg_barrier();\n    ukl_tg_barrier();\n    out[lid] = 1u;").unwrap_err();
    assert!(e.contains("0567 §3"), "{e}");
    assert!(e.contains("rule.uglykl:9"), "the branch's place: {e}");
}

/// A SIMD-group operation under a branch that varies across its lanes, whose other lanes meet another one, is
/// refused too.
#[test]
fn a_simd_group_operation_some_lanes_skip_is_refused() {
    let e = vectorized("    uint32_t x = 0u;\n    if ((lid & 1u) != 0u)\n        x = ukl_sg_sum(lid __UKL_ARGS);\n    out[lid] = ukl_sg_sum(x __UKL_ARGS);").unwrap_err();
    assert!(e.contains("SIMD group"), "{e}");
}

/// Threads that leave and end without reaching another sync point are let off: an early return before the
/// barriers, a barrier in a branch whose other threads then end.
#[test]
fn threads_that_end_are_let_off() {
    vectorized("    if (lid >= 48u)\n        return;\n    ukl_tg_barrier();\n    out[lid] = 1u;\n    ukl_tg_barrier();").unwrap();
    vectorized("    if (lid < 16u) {\n        ukl_tg_barrier();\n        out[lid] = 2u;\n    }").unwrap();
}

/// The interpreter runs a kernel's code tape a whole register an instruction: 32-bit arithmetic, comparisons and a
/// branch that varies across the lanes are fused opcodes, never the generic ones that go lane by lane (decision 0567
/// §6), and the result is each thread's.
#[test]
fn the_interpreter_runs_fused_opcodes_and_each_thread_gets_its_value() {
    use super::code::{HEADER, I, WORDS};
    let body = "    uint32_t x = lid * 3u + (lid >> 1);\n    if ((lid & 1u) != 0u)\n        x = x ^ 0xffu;\n    else if (lid < 40u)\n        x = x - 7u;\n    out[lid] = x;";
    let text = format!(
        "#include <ukl/memory.h>\n#include <ukl/group.h>\n\nUKL_DEFINE_KERNEL(rule, t_rule,\n                  RWBUFFER, uint32_t, out, \"[64]\",\n                  LID0,     uint32_t, lid, ,\n                  LANE,     uint16_t, lane, )\n{{\n{body}\n}}\n"
    );
    let src = super::source("/<kernels>/rule.uglykl", &text, &[]).unwrap();
    let tape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &tape).unwrap();
    let k = super::vector::vectorize(&p, p.kernel("t_rule").unwrap()).unwrap();
    let v = super::k::View::new(&k.code);
    let w = v.p(0);
    let code = &w[HEADER + 2 * w[2] as usize..][..w[7] as usize];
    // SAFETY: the words are `compile`'s instructions.
    let ops: Vec<I> = code.chunks(WORDS).map(|i| unsafe { I::of(i[0]) }).collect();
    for want in [I::Mul32, I::Add32, I::ShrU32, I::Xor32, I::MAnd] {
        assert!(ops.contains(&want), "{want:?} in {ops:?}");
    }
    assert!(!ops.iter().any(|o| matches!(o, I::VBinGen | I::VUnGen | I::VCastGen)), "a generic opcode in {ops:?}");
    let out = run_on(&p, &k, super::run::Exec::Interpret);
    assert_eq!(run_on(&p, &k, super::run::Exec::Jit), out, "compiled against interpreted");
    ssa_runs_equal(&p, &k, &out);
    let want: Vec<u32> = (0..64u32)
        .map(|l| {
            let x = l * 3 + (l >> 1);
            if l & 1 != 0 { x ^ 0xff } else if l < 40 { x.wrapping_sub(7) } else { x }
        })
        .collect();
    assert_eq!(out, want);
}

/// A kernel kept as bytes (a store's, `Kernel::to_bytes`) is the same kernel read back: its tapes, name and flag; and
/// bytes that are not one's are refused.
#[test]
fn a_kernel_kept_as_bytes_reads_back_the_same() {
    let text = "#include <ukl/memory.h>\n#include <ukl/group.h>\n\nUKL_DEFINE_KERNEL(rule, t_rule,\n                  RWBUFFER, uint32_t, out, \"[64]\",\n                  LID0,     uint32_t, lid, ,\n                  LANE,     uint16_t, lane, )\n{\n    out[lid] = lid * 3u + ukl_sg_sum(lid __UKL_ARGS);\n}\n";
    let src = super::source("/<kernels>/rule.uglykl", text, &[]).unwrap();
    let tape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &tape).unwrap();
    let k = super::vector::vectorize(&p, p.kernel("t_rule").unwrap()).unwrap();
    let bytes = k.to_bytes();
    let back = super::vector::Kernel::from_bytes(&bytes).expect("the kernel's bytes");
    assert_eq!((back.name.as_str(), back.lid), (k.name.as_str(), k.lid));
    assert_eq!((&back.tape.nodes, &back.tape.words, &back.code.nodes, &back.code.words), (&k.tape.nodes, &k.tape.words, &k.code.nodes, &k.code.words));
    assert!(super::vector::Kernel::from_bytes(&bytes[..bytes.len() - 1]).is_none(), "a kernel cut short");
    let mut other = bytes.clone();
    other[7] ^= 1;
    assert!(super::vector::Kernel::from_bytes(&other).is_none(), "another version's");
}

/// Every kernel of each source in the directory `RERAIL_UKL_VEC_SOURCES` names (the device's libraries, written by
/// `rerail-gpu`'s `vec::library` with the same variable set) lowers and vectorizes: for the kernels beyond the
/// library's tests (decision 0567 step 3's gate: `join_stages`, `pp_grid`).
#[test]
fn the_written_sources_lower_and_vectorize() {
    let Ok(dir) = std::env::var("RERAIL_UKL_VEC_SOURCES") else { return };
    let mut failed = Vec::new();
    let mut paths: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|x| x == "uglykl")).collect();
    paths.sort();
    for path in paths {
        let text = std::fs::read_to_string(&path).unwrap();
        let name = format!("/<kernels>/{}", path.file_name().unwrap().to_string_lossy());
        let p = match super::program(&super::preprocess().file(&name, text.as_str()), &name) {
            Ok(p) => p,
            Err(e) => {
                failed.push(format!("{name}: {e}"));
                continue;
            }
        };
        let kernels: Vec<_> = p.funcs.iter().enumerate().filter(|(_, f)| f.kernel).map(|(k, f)| (k, f.name.clone())).collect();
        let only = std::env::var("RERAIL_UKL_VEC_ONLY").ok();
        for (k, f) in kernels {
            if only.as_ref().is_some_and(|o| *o != f) {
                continue;
            }
            if std::env::var("RERAIL_UKL_VEC_TRACE").is_ok() {
                eprintln!("{f}: {} (the kernel tape {} nodes)", super::vector::inlined_size(&p, k as u32), super::k::View::new(&p.tape).len());
            }
            let t = std::time::Instant::now();
            match super::vector::vectorize(&p, k as u32) {
                Err(e) => failed.push(format!("{name} {f}: {e}")),
                Ok(vk) => {
                    // The kernel's SSA, compiled at a width of 8 (32 if it is the group's).
                    let vt = t.elapsed().as_secs_f64();
                    let t = std::time::Instant::now();
                    let names = |id: u32| if id == u32::MAX { vk.name.clone() } else { p.funcs[id as usize].name.clone() };
                    let ssa = super::ssa::build(&vk.tape, p.data(), &names, &|id| p.funcs[id as usize].called);
                    if let (Ok(dir), Ok(s)) = (std::env::var("RERAIL_UKL_VEC_SSA"), &ssa) {
                        std::fs::write(format!("{dir}/{f}.ssa"), s.listing()).unwrap();
                    }
                    let st = t.elapsed().as_secs_f64();
                    let t = std::time::Instant::now();
                    let c = ssa.as_ref().map_err(|e| e.0.clone()).and_then(|s| super::cl::compile(s, &vk.name, std::env::var("RERAIL_UKL_WIDTH").ok().and_then(|w| w.parse().ok()).unwrap_or(8), &super::exec::places()).map(|_| ()).map_err(|e| e.0));
                    if std::env::var("RERAIL_UKL_VEC_TIMES").is_ok() {
                        let values = ssa.as_ref().map_or(0, |s| s.funcs.iter().map(|f| f.insts.len()).sum::<usize>());
                        eprintln!("TIME {f}: vectorized {vt:.2} s ({} nodes), SSA {st:.3} s ({values} values), compiled {:.3} s", super::k::View::new(&vk.tape).len(), t.elapsed().as_secs_f64());
                    }
                    if let Err(e) = c {
                        failed.push(format!("{name} {f}: {e}"));
                    }
                }
            }
        }
        eprintln!("{name}: {} kernels", p.funcs.iter().filter(|f| f.kernel).count());
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// Each thread's `out[0..64)` from a kernel of `body` (`out`, `lid`, `lane` its parameters) run over one group of 64.
pub(crate) fn ran(body: &str) -> Vec<u32> {
    ran_with("", body)
}

/// The same, with `prelude` (functions, types) before the kernel.
fn ran_with(prelude: &str, body: &str) -> Vec<u32> {
    let text = format!(
        "#include <ukl/memory.h>\n#include <ukl/group.h>\n{prelude}\nUKL_DEFINE_KERNEL(rule, t_rule,\n                  RWBUFFER, uint32_t, out, \"[64]\",\n                  LID0,     uint32_t, lid, ,\n                  LANE,     uint16_t, lane, )\n{{\n{body}\n}}\n"
    );
    let src = super::source("/<kernels>/rule.uglykl", &text, &[]).unwrap();
    let tape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &tape).unwrap_or_else(|e| panic!("{e}"));
    let k = super::vector::vectorize(&p, p.kernel("t_rule").unwrap()).unwrap_or_else(|e| panic!("{}", e.0));
    ssa_of(&p, &k);
    let interpreted = run_on(&p, &k, super::run::Exec::Interpret);
    assert_eq!(run_on(&p, &k, super::run::Exec::Jit), interpreted, "compiled against interpreted");
    ssa_runs_equal(&p, &k, &interpreted);
    interpreted
}

/// JSON tier 1's CARRY phase (`json_aot`'s tier1.uglykl, `UKL_LANE_BITS` 16, `UKL_T1_SHAPE` 2) on 192 bytes of
/// strings, escapes and braces, written by the group first: each lane's span's carries map (`ukl_lex_carry`, a block a
/// lane), then the group's maps composed up to each lane (`ukl_lex_scan_maps`) and the whole group's (the last lane's,
/// shuffled), each compiled form against the interpreter.
fn json_carry_ran(out_expr: &str) -> Vec<u32> {
    let body = format!(
        "    const uint8_t abc[12] = {{ 0x22u, 0x61u, 0x5cu, 0x22u, 0x62u, 0x5cu, 0x5cu, 0x22u, 0x7bu, 0x20u, 0x3au, 0x7du }};\n\
             uint32_t word = 0u;\n\
             for (uint32_t i = 0u; i < 4u; i++) {{ uint32_t j = 4u * lid + i; word |= (uint32_t)abc[(j * 7u + j / 3u) % 12u] << (8u * i); }}\n\
             out[lid] = word;\n\
             ukl_tg_barrier();\n\
             uint32_t from = lid < 3u ? lid : 3u;\n\
             uint32_t map = ukl_lex_carry(out, 0u, 192u, from, from + 1u);\n\
             uint32_t scan = ukl_lex_scan_maps(map, (uint32_t)lane __UKL_ARGS);\n\
             uint32_t all = ukl_sg_shuffle(scan, UKL_SIMD_WIDTH - 1u __UKL_ARGS);\n\
             ukl_tg_barrier();\n\
             out[lid] = {out_expr};"
    );
    let text = format!(
        "{}\nUKL_DEFINE_KERNEL(rule, t_rule,\n RWBUFFER, uint32_t, out, \"[64]\",\n LID0, uint32_t, lid, ,\n LANE, uint16_t, lane, )\n{{\n{body}\n}}\n",
        include_str!("../../json_aot/src/tier1.uglykl")
    );
    let pp = super::preprocess().file("/<kernels>/rule.uglykl", text.as_str()).define("UKL_LANE_BITS", Some("16")).define("UKL_T1_SHAPE", Some("2"));
    let src = super::source_of(&pp, "/<kernels>/rule.uglykl").unwrap_or_else(|e| panic!("{}", e.0));
    let tape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &tape).unwrap_or_else(|e| panic!("{e}"));
    let k = super::vector::vectorize(&p, p.kernel("t_rule").unwrap()).unwrap_or_else(|e| panic!("{}", e.0));
    let interpreted = run_on(&p, &k, super::run::Exec::Interpret);
    assert_eq!(run_on(&p, &k, super::run::Exec::Ssa), interpreted, "{out_expr}: the SSA compiled against interpreted");
    ssa_runs_equal(&p, &k, &interpreted);
    interpreted
}

const P16_PRELUDE: &str = "typedef struct P64 { uint64_t a; uint64_t b; } P64;\n\
UKL_INLINE void p16_fill(uint32_t lid, uint32_t n, UKL_PRIVATE P64* e) {\n\
    uint16_t c[4]; uint16_t d[4];\n\
    for (uint32_t l = 0u; l < 4u; l++) { c[l] = (uint16_t)((lid >> l) & 1u); d[l] = (uint16_t)((lid >> (l + 1u)) & 1u); }\n\
    for (uint32_t q = 0u; q < n; q++) { uint32_t l = (q + lid) & 3u; c[l] = (uint16_t)(c[l] ^ (uint16_t)(q & 1u)); d[l] = (uint16_t)(d[l] + c[l]); }\n\
    for (uint32_t l = 0u; l < 4u; l++) { e[l].a = (uint64_t)(c[l]); e[l].b = (uint64_t)(d[l]); }\n\
}";

/// A private array of 16-bit values (each lane's 8 bytes apart in the frame) read and widened to 64 bits: every
/// lane's, where its four lanes' bytes are 26 bytes apart, past `load_bytes`' 16-byte window (a gather's).
#[test]
fn a_strided_16_bit_array_widened_to_64_bits_is_each_lanes() {
    ran_with("", "    uint16_t c[4];\n    for (uint32_t l = 0u; l < 4u; l++) c[l] = (uint16_t)((lid >> l) & 1u);\n    uint64_t y[4];\n    for (uint32_t l = 0u; l < 4u; l++) y[l] = (uint64_t)c[l];\n    uint32_t m = 0u;\n    for (uint32_t l = 0u; l < 4u; l++) m |= (uint32_t)(y[l] & 1u) << l;\n    out[lid] = m;");
}

/// JSON tier 1's carries' shape (`json_t1_Carries`): 16-bit masks in private arrays, a loop over them, then each
/// widened into a 64-bit field of a structure array and read back, each lane's.
#[test]
fn sixteen_bit_carries_kept_as_64_bits_in_a_structure_array_are_each_lanes() {
    ran_with(P16_PRELUDE, "    P64 e[4];\n    p16_fill(lid, lid % 5u, e);\n    uint32_t m = 0u;\n    for (uint32_t l = 0u; l < 4u; l++) m |= (((uint32_t)(e[l].a & 1u)) | ((uint32_t)(e[l].b & 1u) << 1u)) << (4u * l);\n    out[lid] = m;");
}

#[test]
fn json_carry_maps_compile_as_interpreted() {
    let out = json_carry_ran("map");
    assert_ne!(out[..3], [0u32; 3], "the spans with text have maps");
}

#[test]
fn json_carry_scans_compile_as_interpreted() {
    json_carry_ran("scan");
    json_carry_ran("all");
}

/// The Rust at 8 lanes (`rs::kernel`) of a kernel of `body` (`out`, and `lid` the thread's global index).
fn rust_with(prelude: &str, body: &str) -> String {
    let text = format!("#include <ukl/backend.h>\n{prelude}\nUKL_DEFINE_KERNEL(t, t_rule, RWBUFFER, uint32_t, out, \"[64]\", GID0, uint32_t, lid, )\n{{\n{body}\n}}\n");
    let src = super::source("/<kernels>/rule.uglykl", &text, &[]).unwrap();
    let tape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &tape).unwrap_or_else(|e| panic!("{e}"));
    let k = super::vector::vectorize(&p, p.kernel("t_rule").unwrap()).unwrap_or_else(|e| panic!("{}", e.0));
    super::rs::kernel(&p, &k, 8).unwrap_or_else(|e| panic!("{}\n{}", e.0, super::k::View::new(&k.tape).listing()))
}

/// A scalar `const` variable of static storage (a specialization constant's, `UKL_CONSTANT_U32`) is its value in the
/// SSA, as the AOT's Rust takes it: no load of constant memory, and the kernel runs as interpreted.
#[test]
fn a_constant_of_static_storage_is_its_value() {
    let prelude = "static const uint32_t fmt = 16u;\nstatic const int32_t neg = -3;\nstatic const uint32_t table[2] = {5u, 7u};\n";
    let body = "    out[lid] = (fmt != 0u && lid == 12u ? fmt : lid) + (uint32_t)neg + table[lid & 1u];";
    let want: Vec<u32> = (0..64u32).map(|l| (if l == 12 { 16 } else { l }).wrapping_add((-3i32) as u32).wrapping_add([5, 7][l as usize & 1])).collect();
    assert_eq!(ran_with(prelude, body), want);
    let text = format!(
        "#include <ukl/memory.h>\n#include <ukl/group.h>\n{prelude}\nUKL_DEFINE_KERNEL(rule, t_rule,\n                  RWBUFFER, uint32_t, out, \"[64]\",\n                  LID0,     uint32_t, lid, ,\n                  LANE,     uint16_t, lane, )\n{{\n{body}\n}}\n"
    );
    let src = super::source("/<kernels>/rule.uglykl", &text, &[]).unwrap();
    let tape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &tape).unwrap_or_else(|e| panic!("{e}"));
    let k = super::vector::vectorize(&p, p.kernel("t_rule").unwrap()).unwrap_or_else(|e| panic!("{}", e.0));
    let s = ssa_of(&p, &k);
    let f = &s.funcs[0];
    let loads = f.insts.iter().filter(|i| i.op == super::ssa::O::Load && f.inst(i.a).op == super::ssa::O::Global).count();
    assert_eq!(loads, 0, "a load of a scalar constant's own address:\n{}", s.listing());
    // The table's element at a lane's index stays a load.
    assert!(f.insts.iter().any(|i| i.op == super::ssa::O::Load), "the table's load:\n{}", s.listing());
}

/// A kernel's phase passed down as a constant (tier 1's lexer: `ukl_lex_thread`'s `ph`): the SSA builds only the side
/// each test of it takes, an `&&`'s right side not where its left decided it, and the kernel runs as interpreted.
#[test]
fn a_known_condition_builds_its_side_alone() {
    let prelude = "typedef struct { UKL_GLOBAL uint32_t* out; } Ph;\n\
        UKL_INLINE void ph_item(UKL_PRIVATE Ph* r, uint32_t ph, uint32_t t) {\n\
            if (t >= 64u) return;\n\
            if (ph == 1u && r->out[t] != 5u) { r->out[t] = t * 7777u; return; }\n\
            if (ph == 0u) { r->out[t] = t + 3u; return; }\n\
            r->out[t] = (t * 9999u) ^ (t * 8888u);\n\
        }\n";
    let body = |ph: u32| format!("    Ph r;\n    r.out = out;\n    ph_item(&r, {ph}u, lid);");
    assert_eq!(ran_with(prelude, &body(0)), (0..64u32).map(|l| l + 3).collect::<Vec<_>>());
    assert_eq!(ran_with(prelude, &body(2)), (0..64u32).map(|l| l.wrapping_mul(9999) ^ l.wrapping_mul(8888)).collect::<Vec<_>>());
    let made = |ph: u32| {
        let text = format!(
            "#include <ukl/memory.h>\n#include <ukl/group.h>\n{prelude}\nUKL_DEFINE_KERNEL(rule, t_rule,\n                  RWBUFFER, uint32_t, out, \"[64]\",\n                  LID0,     uint32_t, lid, ,\n                  LANE,     uint16_t, lane, )\n{{\n{}\n}}\n",
            body(ph)
        );
        let src = super::source("/<kernels>/rule.uglykl", &text, &[]).unwrap();
        let tape = super::c_tape(&src).unwrap();
        let p = super::lower::lower(&src, &tape).unwrap_or_else(|e| panic!("{e}"));
        let k = super::vector::vectorize(&p, p.kernel("t_rule").unwrap()).unwrap_or_else(|e| panic!("{}", e.0));
        let s = ssa_of(&p, &k);
        let f = &s.funcs[0];
        // The other phases' factors (an index's scale is a product too).
        let others = f.insts.iter().filter(|i| i.op == super::ssa::O::Const && [7777, 8888, 9999].contains(&i.a)).count();
        (f.made, others, s.listing())
    };
    let ((zero, others, listing), (two, _, _)) = (made(0), made(2));
    assert_eq!(others, 0, "phase 0 builds no other phase's products:\n{listing}");
    // Phase 2 builds its own two products and their `^`, and their constants, where phase 0 builds one `+`.
    assert!(zero < two, "phase 0 made {zero} values, phase 2 {two}: the sides not taken were built");
}

/// A loop with no barrier inside one whose body has one (`label_parents`' pointer jumping, its rounds between
/// barriers) starts no region of a chunked kernel at its header: its chunks run it through, each in turn, rather than
/// take turns at each time round (`ssa::regions`, its labels from none for each set of starts). As many regions start
/// as with the inner loop unrolled, and each runs as interpreted at every width.
#[test]
fn a_loop_inside_one_with_a_barrier_starts_no_region() {
    let body = |inner: &str| {
        format!(
            "    uint32_t x = lid;\n    for (uint32_t r = 0u; r < 3u; r++) {{\n        uint32_t s = 0u;\n{inner}        ukl_tg_barrier();\n        out[lid] = s ^ x;\n        ukl_tg_barrier();\n        x = out[(lid + 5u) & 63u] + r;\n    }}\n    out[lid] = x;"
        )
    };
    let looped = body("        for (uint32_t k = 0u; k < 4u; k++)\n            if (((lid >> k) & 1u) != 0u) s += out[(lid * 4u + k) & 63u];\n");
    let unrolled = body(&(0..4).map(|k| format!("        if (((lid >> {k}u) & 1u) != 0u) s += out[(lid * 4u + {k}u) & 63u];\n")).collect::<String>());
    let starts = |b: &str| {
        let (p, k) = kernel_of(b);
        let s = ssa_of(&p, &k);
        let f = &s.funcs[0];
        let (_, resume) = super::ssa::regions(f, &super::ssa::group_decisions(&s, f));
        resume.iter().filter(|&&r| r).count()
    };
    assert_eq!(starts(&looped), starts(&unrolled), "the regions that start, with the inner loop and unrolled");
    let want = ran_with("", &unrolled);
    assert_eq!(ran_with("", &looped), want, "the loop against its unrolled form");
}

/// Kernel `t_rows` of body `body` over `rows` (64 rows of 12 words) and `out`, run by the interpreter and the
/// compiled SSA at each width, which must agree; each width's code for a chunk whose lanes all run, to `code`.
fn rows_kernel_runs(body: &str, code: &mut dyn FnMut(u32, &str)) -> super::ssa::Ssa {
    let text = format!(
        "#include <ukl/memory.h>\n#include <ukl/group.h>\n\
UKL_DEFINE_KERNEL(rule, t_rows,\n\
                  RWBUFFER, uint32_t, rows, \"[768]\",\n\
                  RWBUFFER, uint32_t, out, \"[64]\",\n\
                  LID0,     uint32_t, lid, ,\n\
                  LANE,     uint16_t, lane, )\n\
{{\n{body}\n}}\n"
    );
    let src = super::source("/<kernels>/rule.uglykl", &text, &[]).unwrap();
    let tape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &tape).unwrap_or_else(|e| panic!("{e}"));
    let k = super::vector::vectorize(&p, p.kernel("t_rows").unwrap()).unwrap_or_else(|e| panic!("{}", e.0));
    let run = |k: &super::vector::Kernel, exec| {
        let mut rows: Vec<u32> = (0..768u32).map(|x| x.wrapping_mul(0x9e37_79b9) >> 5).collect();
        let mut out = vec![0u32; 64];
        let ptr = |p: *const u8| super::run::Arg::Bytes((p as u64).to_le_bytes().to_vec());
        let args = [ptr(rows.as_mut_ptr().cast()), ptr(out.as_mut_ptr().cast()), super::run::Arg::Bytes(vec![0; 8]), super::run::Arg::Bytes(vec![0; 4])];
        super::run::run(&p, k, &args, super::run::Launch { grid: [1, 1, 1], block: [64, 1, 1], local: 0, resident: 1, exec }).unwrap_or_else(|e| panic!("{exec:?}: {}", e.0));
        (rows, out)
    };
    let want = run(&k, super::run::Exec::Interpret);
    let ssa = ssa_of(&p, &k);
    for w in [1u32, 2, 4, 8, 16, 32] {
        let (c, _) = super::cl::compile_listed(&ssa, &k.name, w, &super::exec::places()).unwrap_or_else(|e| panic!("{e}"));
        code(w, c.listing.last().expect("the kernel's code for a chunk whose lanes all run"));
        let at = super::vector::Kernel::from_bytes(&k.to_bytes()).unwrap();
        let _ = at.cl.set(Ok(c));
        assert_eq!(run(&at, super::run::Exec::Ssa), want, "{body}: the compiled SSA at width {w}");
    }
    ssa
}

/// The addresses of a lane's index scaled (AArch64's `LSL 2`, `UXTW 2`) in the code for a chunk whose lanes all run,
/// at 4 lanes and more.
fn scaled_addresses(w: u32, code: &str, counts: &mut Vec<usize>) {
    if w >= 4 && cfg!(target_arch = "aarch64") {
        counts.push(code.lines().filter(|l| l.contains("LSL 2") || l.contains("LSL #2") || l.contains("UXTW #2")).count());
    }
}

/// A loop's loads and stores whose lanes are evenly apart, at its counter past each lane's row (`rows[lid * 12 + b]`):
/// each lane's address one add of a constant to lane 0's, made once a pass (Cranelift's `((a + b) + c) + k` kept so,
/// not `(a + b) + (c + k)`, a sum of its own at each lane). The second loop's counter, declared and stepped where only
/// some lanes run (`lid < 40`), is one value for them (`ssa`'s `scoped`: no lane that has the counter keeps an old
/// value), so its stores are evenly apart too, not each lane's index scaled.
#[test]
fn a_loops_rows_evenly_apart_are_each_one_add_past_the_first() {
    let mut counts = Vec::new();
    let ssa = rows_kernel_runs(
        "    uint32_t s = 0u;\n    for (uint32_t b = 0u; b < 8u; b++)\n        s += rows[lid * 12u + b];\n    if (lid < 40u)\n        for (uint32_t b = 0u; b < 4u; b++)\n            rows[lid * 12u + 8u + b] = s + b;\n    out[lid] = s;",
        &mut |w, code| scaled_addresses(w, code, &mut counts),
    );
    // The kernel's own such addresses (8 at 4 lanes), none more at more lanes (a lane's index scaled is one a lane).
    assert!(counts.windows(2).all(|p| p[1] <= p[0]) && counts.iter().all(|&c| c <= 8), "addresses of a lane's index scaled at 4, 8, 16, 32 lanes: {counts:?}");
    let selects = ssa.funcs[0].insts.iter().filter(|i| i.op == super::ssa::O::Select).count();
    assert_eq!(selects, 0, "no loop counter kept in lanes:\n{}", ssa.listing());
}

/// The `any` tests of a kernel's SSA.
fn anys(ssa: &super::ssa::Ssa) -> usize {
    ssa.funcs[0].insts.iter().filter(|i| i.op == super::ssa::O::Any).count()
}

/// `if (c) continue;` whose lanes vary changes masks only: no branch around it on its own `any` of the lanes that
/// leave (`ssa::Fb::only_exit`), as many tests as the same loop written `if (!c) ...`; and a variable declared in the
/// loop's body, then set where some lanes run, is the lanes' new value or the declaration's, never the previous pass's
/// (`Kind::Store`'s `declares`): no select of it carried round the loop.
#[test]
fn a_continue_alone_is_a_mask_and_a_declaration_drops_the_last_pass() {
    let ssa = rows_kernel_runs(
        "    uint32_t s = 0u;\n    for (uint32_t b = 0u; b < 8u; b++) {\n        uint32_t e = rows[lid * 12u + b];\n        if ((e & 3u) == 0u) continue;\n        uint32_t j = e >> 2;\n        if ((e & 4u) != 0u) j = e >> 3;\n        s += j;\n    }\n    out[lid] = s;",
        &mut |_, _| {},
    );
    let plain = rows_kernel_runs(
        "    uint32_t s = 0u;\n    for (uint32_t b = 0u; b < 8u; b++) {\n        uint32_t e = rows[lid * 12u + b];\n        if ((e & 3u) != 0u) {\n            uint32_t j = e >> 2;\n            if ((e & 4u) != 0u) j = e >> 3;\n            s += j;\n        }\n    }\n    out[lid] = s;",
        &mut |_, _| {},
    );
    assert_eq!(anys(&ssa), anys(&plain), "as many tests of lanes as without the continue:\n{}", ssa.listing());
    let f = &ssa.funcs[0];
    let carried = f.insts.iter().filter(|i| i.op == super::ssa::O::Select && f.insts[i.c as usize].op == super::ssa::O::Param).count();
    assert_eq!(carried, 1, "one select of a value carried round the loop, the sum's (`j`'s is not):\n{}", ssa.listing());
}

/// A division of lanes by a constant not 0, and of a uniform value by one: no test of the divisor for 0 (a branch to
/// the kernel's failure, on a constant, that Cranelift's optimizer keeps). Each runs as interpreted.
#[test]
fn a_division_by_a_constant_tests_no_divisor() {
    let mut fails = Vec::new();
    rows_kernel_runs(
        "    uint32_t x = rows[lid * 12u];\n    uint32_t k = rows[0] / 7u;\n    out[lid] = x / 32u + x % 12u + x / 12u + k;",
        &mut |_, code| fails.push(code.lines().filter(|l| l.trim_start().starts_with("call") || l.trim_start().starts_with("blr")).map(str::to_string).collect::<Vec<_>>()),
    );
    assert!(fails.iter().all(Vec::is_empty), "calls of the failure at each width: {fails:?}");
}

/// Loads and stores whose lanes are evenly apart (each lane's row of 12 words), every lane's and a masked store:
/// each lane's place a constant past lane 0's (`cl::Cg::strided`), as the AOT's Rust reads and writes a stride. The
/// code for a chunk whose lanes all run scales no lane's index into an address for them: only the kernel's own such
/// addresses, as many at every width.
#[test]
fn loads_and_stores_evenly_apart_are_each_a_constant_past_the_first() {
    let mut counts = Vec::new();
    rows_kernel_runs(
        "    uint32_t s = rows[lid * 12u + 3u] * 3u + rows[lid * 12u + 7u];\n    rows[lid * 12u + 5u] = s;\n    if ((lid % 3u) != 0u)\n        rows[lid * 12u + 9u] = s;\n    out[lid] = s;",
        &mut |w, code| {
            scaled_addresses(w, code, &mut counts);
        },
    );
    // The chunk's and its group's places: 5 (4 at 32 lanes, one chunk); a lane's index scaled is 1 to 3 a lane.
    assert!(counts.iter().all(|&c| c <= 5), "addresses of a lane's index scaled at 4, 8, 16, 32 lanes: {counts:?}");
}

/// A lane's index made before a barrier (`lid * 12`), its region's value made again after it in a chunked kernel
/// (`ssa::remade`: integer arithmetic of the thread's ids and constants), not kept: its lanes known evenly apart
/// there, so its loads and stores are each a constant past lane 0's (no lane's index scaled into an address).
#[test]
fn an_index_made_before_a_barrier_is_evenly_apart_after_it() {
    let mut counts = Vec::new();
    rows_kernel_runs(
        "    uint32_t r = lid * 12u;\n    uint32_t s = rows[r + 3u];\n    ukl_tg_barrier();\n    s = s * 3u + rows[r + 7u];\n    rows[r + 5u] = s;\n    out[lid] = s;",
        &mut |w, code| {
            if w >= 4 && cfg!(target_arch = "aarch64") {
                counts.push(code.lines().filter(|l| l.contains("LSL 2") || l.contains("LSL #2") || l.contains("UXTW #2")).count());
            }
        },
    );
    // The chunk's and its group's places: at most 4; a lane's index scaled is 1 to 3 a lane (kept: 11, 20, 36).
    assert!(counts.iter().all(|&c| c <= 4), "addresses of a lane's index scaled at 4, 8, 16, 32 lanes: {counts:?}");
}

/// Masked loads whose lanes are evenly apart: where a chunk's lanes all run (`lid < 37`: some chunks, not others),
/// each lane's place a constant past lane 0's; else each running lane's own (a lane that does not run may have no
/// place: `lid % 3`, in no chunk all). Each runs as interpreted at every width.
#[test]
fn masked_loads_evenly_apart_read_a_stride_where_every_lane_runs() {
    rows_kernel_runs(
        "    uint32_t s = 0u, t = 0u;\n    if ((lid % 3u) != 0u)\n        s = rows[lid * 12u + 1u];\n    if (lid < 37u)\n        t = rows[lid * 12u + 2u];\n    out[lid] = s * 3u + t;",
        &mut |_, _| {},
    );
}

/// Kernel `t_rows`: each lane copies a row of `rows` (48 bytes) whole, `rows[pick]`, and reads it: directly, by
/// value in an inlined function, and through its address in a function that is not (`pick_word`, passed the row and
/// the tape-like base `rows`). With `write`, the kernel writes `rows` too (after its reads, lane 0, a row no lane
/// reads). Its result for each of 64 lanes: by the interpreter, then the compiled SSA at each width, which must agree.
fn rows_run(pick: &str, write: bool) -> (super::ssa::Ssa, Vec<u32>) {
    let (access, w) = if write { ("RWBUFFER", "    if (lid == 0u) rows[7].w[1] = s;\n") } else { ("ROBUFFER", "") };
    let text = format!(
        "#include <ukl/memory.h>\n#include <ukl/group.h>\n\
typedef struct Row {{ uint32_t w[12]; }} Row;\n\
static __attribute__((noinline)) uint32_t pick_word(UKL_GLOBAL const Row* base, UKL_PRIVATE const Row* r, uint32_t k) {{ return r->w[k % 12u] * (k + 1u) + base[k & 3u].w[2]; }}\n\
UKL_INLINE uint32_t row_sum(UKL_GLOBAL const Row* base, Row r, uint32_t k) {{ return pick_word(base, &r, k) + r.w[(k + 5u) % 12u]; }}\n\
UKL_DEFINE_KERNEL(rule, t_rows,\n\
                  {access}, Row, rows, \"[8]\",\n\
                  RWBUFFER, uint32_t, out, \"[64]\",\n\
                  LID0,     uint32_t, lid, ,\n\
                  LANE,     uint16_t, lane, )\n\
{{\n\
    Row r = rows[{pick}];\n\
    uint32_t s = r.w[lid % 12u] + row_sum(rows, r, lid) + pick_word(rows, &r, lid + 3u);\n\
{w}    out[lid] = s;\n\
}}\n"
    );
    let src = super::source("/<kernels>/rule.uglykl", &text, &[]).unwrap();
    let tape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &tape).unwrap_or_else(|e| panic!("{e}"));
    let k = super::vector::vectorize(&p, p.kernel("t_rows").unwrap()).unwrap_or_else(|e| panic!("{}", e.0));
    let run = |k: &super::vector::Kernel, exec| {
        let mut rows: Vec<u32> = (0..8 * 12u32).map(|x| x.wrapping_mul(0x9e37_79b9) >> 7).collect();
        let mut out = vec![0u32; 64];
        let ptr = |p: *const u8| super::run::Arg::Bytes((p as u64).to_le_bytes().to_vec());
        let args = [ptr(rows.as_mut_ptr().cast()), ptr(out.as_mut_ptr().cast()), super::run::Arg::Bytes(vec![0; 8]), super::run::Arg::Bytes(vec![0; 4])];
        super::run::run(&p, k, &args, super::run::Launch { grid: [1, 1, 1], block: [64, 1, 1], local: 0, resident: 1, exec }).unwrap_or_else(|e| panic!("{exec:?}: {}", e.0));
        out
    };
    let want = run(&k, super::run::Exec::Interpret);
    for w in [1u32, 2, 4, 8, 16, 32] {
        let (c, _) = super::cl::compile(&ssa_of(&p, &k), &k.name, w, &super::exec::places()).unwrap_or_else(|e| panic!("{e}"));
        let at = super::vector::Kernel::from_bytes(&k.to_bytes()).unwrap();
        let _ = at.cl.set(Ok(c));
        assert_eq!(run(&at, super::run::Exec::Ssa), want, "rows[{pick}], written {write}: the compiled SSA at width {w}");
    }
    (ssa_of(&p, &k), want)
}

/// A structure copied whole from a buffer the kernel does not write is read where it lies (`ssa::Fb::aliasable`):
/// no copy of its bytes, the inlined function's copy of it read there too. A function taking pointers in lanes has a
/// version taking them uniform, which a call whose running lanes pass one row each calls (`ssa::build`'s `uniform`):
/// with one row for every lane, one for each 16 and each lane's own of 8, each runs as interpreted at every width.
#[test]
fn a_structure_copied_from_a_buffer_is_read_where_it_lies() {
    for pick in ["3u", "lid / 16u", "lid & 7u"] {
        let (s, _) = rows_run(pick, false);
        let f = &s.funcs[0];
        let copies: Vec<&super::ssa::Inst> = f.insts.iter().filter(|i| i.op == super::ssa::O::Copy).collect();
        assert!(copies.is_empty(), "rows[{pick}]: no copy of the row:\n{}", s.listing());
        assert!(s.versions.iter().enumerate().any(|(f, &o)| o as usize != f), "rows[{pick}]: a uniform-pointer version of pick_word:\n{}", s.listing());
        // The version's call passes the first lanes its test took, not each taken again.
        let firsts: Vec<(u32, u32)> = f.insts.iter().filter(|i| i.op == super::ssa::O::First).map(|i| (i.a, i.b)).collect();
        let once: std::collections::HashSet<&(u32, u32)> = firsts.iter().collect();
        assert_eq!(once.len(), firsts.len(), "rows[{pick}]: each first lane taken once:\n{}", s.listing());
    }
}

/// The same where the kernel writes the buffer: the row is copied (`ssa::unwritten`), and the kernel runs as
/// interpreted.
#[test]
fn a_structure_copied_from_a_buffer_the_kernel_writes_is_copied() {
    let (s, _) = rows_run("lid & 7u", true);
    let f = &s.funcs[0];
    assert!(f.insts.iter().any(|i| i.op == super::ssa::O::Copy && i.m.0 == 48), "a copy of the row:\n{}", s.listing());
}

/// Each thread's `out[0..64)` from kernel `k` of `p` run over one group of 64 by `exec`.
fn run_on(p: &super::lower::Program, k: &super::vector::Kernel, exec: super::run::Exec) -> Vec<u32> {
    let mut out = vec![0u32; 64];
    let ptr = (out.as_mut_ptr() as u64).to_le_bytes().to_vec();
    let args = [super::run::Arg::Bytes(ptr), super::run::Arg::Bytes(vec![0; 8]), super::run::Arg::Bytes(vec![0; 4])];
    super::run::run(p, k, &args, super::run::Launch { grid: [1, 1, 1], block: [64, 1, 1], local: 0, resident: 1, exec }).unwrap_or_else(|e| panic!("{exec:?}: {}", e.0));
    out
}

/// A structure copied into a lane's frame (a parameter passed by value, as `phase_parents`' view) and read through its
/// address after a barrier, directly and by a function called with it, is each lane's at every width. Before it, a
/// smaller structure's copies (`tape_batch`'s), dead by then, whose bytes the frame gives the later one: each lane's
/// at its own stride, so chunked code that ran a region for one chunk after another on one frame wrote a later chunk's
/// temporaries over an earlier chunk's kept structure (`cl::Places::cframe`, a frame for each chunk).
#[test]
fn a_structure_in_the_frame_read_after_a_barrier_is_each_lanes() {
    let out = ran_with(
        "typedef struct Sm { uint32_t w[18]; } Sm;\n\
         typedef struct Dv { uint32_t w[35]; } Dv;\n\
         UKL_INLINE Sm sm_make(uint32_t lid) { Sm s; for (uint32_t k = 0u; k < 18u; k++) s.w[k] = lid * 0x9e3779b9u + k; return s; }\n\
         UKL_INLINE Sm sm_pass(Sm s) { Sm t = s; t.w[3] ^= 0x55u; return t; }\n\
         UKL_INLINE uint32_t sm_sum(Sm s) { uint32_t a = 0u; for (uint32_t k = 0u; k < 18u; k++) a += s.w[k] * (k + 1u); return a; }\n\
         uint32_t dv_pick(UKL_PRIVATE const Dv* d, uint32_t k) { return d->w[k % 34u] ^ k; }\n\
         UKL_INLINE uint32_t dv_use(Dv d, uint32_t lid) {\n\
             uint32_t pre = dv_pick(&d, lid);\n\
             ukl_tg_barrier();\n\
             uint32_t s = pre;\n\
             for (uint32_t b = 0u; b < 4u; b++) s += ((UKL_PRIVATE const uint32_t*)&d)[(lid + b * 7u) % 34u] * (b + 1u) + dv_pick(&d, lid + b);\n\
             return s;\n\
         }\n",
        concat!(
            "    out[lid] = lid * 2654435761u + 17u;\n",
            "    ukl_tg_barrier();\n",
            "    uint32_t a = sm_sum(sm_pass(sm_pass(sm_make(lid))));\n",
            "    Dv d = *(UKL_GLOBAL const Dv*)(out + (lid % 29u));\n",
            "    uint32_t s = dv_use(d, lid) + a;\n",
            "    ukl_tg_barrier();\n",
            "    out[lid] = s;",
        ),
    );
    assert!(out.iter().collect::<std::collections::HashSet<_>>().len() > 32, "{out:?}");
}

/// Uniform 32-bit values whose readers read only their low 32 bits are held with the bits past 32 not made
/// (`Cg::low_only`): products and sums of them, a left shift of one, a store of one, its narrowings, its bits as a
/// float; and the values made of them that other readers read (a right shift, a compare, a division, a widening to 64
/// bits, signed and unsigned) are each the 32-bit value.
#[test]
fn uniform_values_read_for_their_low_bits_are_each_32_bit_value() {
    let out = ran(concat!(
        "    uint32_t a = (out[63] + 0x9e3779b9u) * 0x85ebca6bu;\n",
        "    uint32_t b = a * 7u + a;\n",
        "    uint32_t c = (b << 5) ^ a;\n",
        "    uint32_t g = c * 3u;\n",
        "    out[40] = g;\n",
        "    uint8_t d = (uint8_t)g;\n",
        "    uint16_t h = (uint16_t)(g + 9u);\n",
        "    float f = __ukl_as_float(g | 1u);\n",
        "    int32_t s = (int32_t)(out[62] + 3u) * -0x7654321;\n",
        "    int32_t t = s - 1;\n",
        "    uint32_t r = lid == 0u ? b >> 3 : lid == 1u ? (uint32_t)d : lid == 2u ? __ukl_as_uint32_t(f) : lid == 3u ? (uint32_t)(t >> 2)\n",
        "        : lid == 4u ? (uint32_t)(t / 3) : lid == 5u ? (c < b ? 1u : 2u) : lid == 6u ? (uint32_t)((int64_t)t >> 40)\n",
        "        : lid == 7u ? (uint32_t)h : lid == 8u ? (uint32_t)((uint64_t)c >> 31) : lid;\n",
        "    if (lid < 40u)\n",
        "        out[lid] = r;\n",
    ));
    let a = 0x9e37_79b9u32.wrapping_mul(0x85eb_ca6b);
    let b = a.wrapping_mul(7).wrapping_add(a);
    let c = (b << 5) ^ a;
    let g = c.wrapping_mul(3);
    let t = 3i32.wrapping_mul(-0x765_4321).wrapping_sub(1);
    let mut want: Vec<u32> = (0..64).collect();
    want[..9].copy_from_slice(&[
        b >> 3,
        u32::from(g as u8),
        g | 1,
        (t >> 2) as u32,
        (t / 3) as u32,
        if c < b { 1 } else { 2 },
        (i64::from(t) >> 40) as u32,
        u32::from(g.wrapping_add(9) as u16),
        (u64::from(c) >> 31) as u32,
    ]);
    want[40] = g;
    want[62] = 0;
    want[63] = 0;
    want[41..62].fill(0);
    assert_eq!(out, want);
}

/// 64-bit unsigned division and comparison are unsigned, on a uniform value and on one that varies: the overflow
/// check of a decimal constant (`pp`'s `if_number`: `v > (0xffff_ffff_ffff_ffff - d) / 10`).
#[test]
fn sixty_four_bit_unsigned_division_is_unsigned() {
    let out = ran("    uint64_t d = (uint64_t)(lid % 10u);\n    uint64_t q = (0xfffffffffffffffful - d) / (uint64_t)(10u);\n    uint64_t u = (0xfffffffffffffffful - 5ul) / 10ul;\n    uint64_t v = 1844674407370955161ul;\n    out[lid] = (uint32_t)(q >> 32) ^ (uint32_t)(q) ^ (v > u ? 0x80000000u : 0u) ^ (v > q ? 0x40000000u : 0u);");
    let want: Vec<u32> = (0..64u64)
        .map(|l| {
            let q = (u64::MAX - l % 10) / 10;
            let (u, v) = ((u64::MAX - 5) / 10, 1844674407370955161u64);
            (q >> 32) as u32 ^ q as u32 ^ if v > u { 0x8000_0000 } else { 0 } ^ if v > q { 0x4000_0000 } else { 0 }
        })
        .collect();
    assert_eq!(out, want);
}

/// Lanes of a SIMD group exchange values through memory at a SIMD group barrier (`ukl_sg_barrier`, as `ukl/lz4.h`'s
/// copies do): compiled at a width of fewer lanes, the barrier ends a chunk, so each lane reads its neighbour's write.
#[test]
fn a_simd_group_barrier_shows_each_lanes_write_to_the_others() {
    let out = ran("    out[lid] = lid * 7u + 1u;\n    ukl_sg_barrier();\n    uint32_t v = out[lid ^ 5u];\n    ukl_sg_barrier();\n    out[lid] = v;");
    let want: Vec<u32> = (0..64u32).map(|l| (l ^ 5) * 7 + 1).collect();
    assert_eq!(out, want);
}

/// A division whose divisor is 0 only in lanes that do not run it divides in the lanes that do: the kernel does not
/// fail (a uniform divisor too).
#[test]
fn a_division_by_zero_in_lanes_that_do_not_run_it_is_none() {
    let out = ran("    uint32_t d = lid % 4u;\n    uint32_t q = 0u;\n    if (d != 0u) q = (1000u + lid) / d + (77u % d);\n    uint64_t e = (uint64_t)(lid & 3u);\n    if (e != 0ul) q += (uint32_t)(((uint64_t)(lid) << 33) / e);\n    uint32_t u = out[0] * 0u;\n    if (lid > 100u) q += 5u / u;\n    out[lid] = q;");
    let want: Vec<u32> = (0..64u32)
        .map(|l| {
            let d = l % 4;
            let mut q = (1000 + l).checked_div(d).map_or(0, |x| x + 77 % d);
            let e = u64::from(l & 3);
            if let Some(x) = (u64::from(l) << 33).checked_div(e) {
                q = q.wrapping_add(x as u32);
            }
            q
        })
        .collect();
    assert_eq!(out, want);
}

/// A `switch` on a 64-bit value that varies: each lane's case.
#[test]
fn a_switch_on_a_sixty_four_bit_value_runs_each_lanes_case() {
    let out = ran("    uint64_t v = ((uint64_t)(lid % 5u) << 40) | 3ul;\n    uint32_t x = 1u;\n    switch (v) {\n    case 3ul: x = 10u; break;\n    case (1ul << 40) | 3ul: x = 20u; break;\n    case (3ul << 40) | 3ul: x = 40u;\n    default: x += 2u;\n    }\n    out[lid] = x;");
    let want: Vec<u32> = (0..64u32).map(|l| [10, 20, 3, 42, 3][(l % 5) as usize]).collect();
    assert_eq!(out, want);
}

/// After some lanes return, a value the SIMD group shares (`lid / 32`) addresses a load: a chunk of fewer lanes than
/// the group's whose lanes have all returned reads nothing, and takes the value from no lane past its own.
#[test]
fn a_shared_address_after_lanes_return_reads_for_the_lanes_left() {
    // Each SIMD group reads the other's word 3 (the first group's, written before the second runs; the second's,
    // not yet written when the first runs): no lane reads what another of its own group writes.
    let out = ran("    out[lid] = lid + 100u;\n    if (lid % 8u >= 3u) return;\n    uint32_t g = lid / 32u;\n    uint32_t v = out[(1u - g) * 32u + 3u];\n    out[lid] = v + lid;");
    let want: Vec<u32> = (0..64u32).map(|l| if l % 8 >= 3 { l + 100 } else if l < 32 { l } else { 103 + l }).collect();
    assert_eq!(out, want);
}

/// `pp`'s decimal reader (`if_number`, `pb_if_text`'s) on a token each lane holds: the largest 64-bit value's 20
/// digits is one, a 20-digit value past it is not, a hex constant with a suffix is one.
#[test]
fn a_constant_reader_reads_each_lanes_token() {
    const IF_NUMBER: &str = "#define VF_U (1u)\n#define SFX1(a) ((uint32_t)(a))\n#define SFX2(a, b) ((uint32_t)(a) | ((uint32_t)(b) << 8))\n#define SFX3(a, b, c) ((uint32_t)(a) | ((uint32_t)(b) << 8) | ((uint32_t)(c) << 16))\nUKL_INLINE uint32_t if_digit(uint8_t c) {\n    if (c >= '0' && c <= '9') return (uint32_t)(c - '0');\n    if (c >= 'a' && c <= 'z') return (uint32_t)(c - 'a') + 10u;\n    if (c >= 'A' && c <= 'Z') return (uint32_t)(c - 'A') + 10u;\n    return 99u;\n}\ntypedef struct IfVal { uint64_t bits; uint32_t f; bool ok; } IfVal;\n\nUKL_INLINE IfVal if_val(bool ok, uint64_t bits, uint32_t f) {\n    IfVal r;\n    r.ok = ok; r.bits = bits; r.f = f;\n    return r;\n}\n\n// An integer constant's value (`expr::number`): none for a floating constant, a bad suffix, or a\n// value past 64 bits.\nUKL_INLINE IfVal if_number(UKL_PRIVATE const uint8_t* t, uint32_t n) {\n    // The first two characters, the radix's prefix.\n    uint8_t c0 = 0u, c1 = 0u;\n    uint32_t m = 0u;\n    for (uint32_t k = 0u; k < n && m < 2u; k++) {\n        if (t[k] == ((uint8_t)('\\''))) continue;\n        if (m == 0u) c0 = t[k]; else c1 = t[k];\n        m++;\n    }\n    uint32_t radix = 10u, skip = 0u;\n    if (m >= 2u && c0 == '0' && (c1 | 0x20u) == 'x') { radix = 16u; skip = 2u; }\n    else if (m >= 2u && c0 == '0' && (c1 | 0x20u) == 'b') { radix = 2u; skip = 2u; }\n    else if (m >= 1u && c0 == '0') { radix = 8u; skip = 1u; }\n    // The digits, then the suffix (at most three characters).\n    uint64_t v = 0ul;\n    uint32_t j = 0u, digits = 0u, k = 0u, sfx = 0u;\n    for (uint32_t p = 0u; p < n; p++) {\n        uint8_t c = t[p];\n        if (c == ((uint8_t)('\\''))) continue;\n        if (j++ < skip) continue;\n        if (k == 0u) {\n            uint32_t d = if_digit(c);\n            if (d < radix) {\n                if (v > (0xfffffffffffffffful - (uint64_t)(d)) / (uint64_t)(radix)) return if_val(false, 0ul, 0u);\n                v = v * (uint64_t)(radix) + (uint64_t)(d);\n                digits++;\n                continue;\n            }\n        }\n        if (k >= 3u) return if_val(false, 0ul, 0u);\n        if (c >= 'A' && c <= 'Z') c = (uint8_t)(c | 0x20u);\n        sfx |= ((uint32_t)(c)) << (8u * k);\n        k++;\n    }\n    if (radix != 10u && radix != 8u && digits == 0u) return if_val(false, 0ul, 0u);\n    bool u;\n    if (sfx == 0u || sfx == SFX1('l') || sfx == SFX2('l', 'l') || sfx == SFX1('z') || sfx == SFX2('w', 'b')) u = false;\n    else if (sfx == SFX1('u') || sfx == SFX2('u', 'l') || sfx == SFX2('l', 'u') || sfx == SFX3('u', 'l', 'l') || sfx == SFX3('l', 'l', 'u') || sfx == SFX2('u', 'z') || sfx == SFX2('z', 'u')\n             || sfx == SFX3('u', 'w', 'b') || sfx == SFX3('w', 'b', 'u')) u = true;\n    else return if_val(false, 0ul, 0u);\n    // A decimal past `intmax_t` is unsigned.\n    if (radix == 10u && v > 0x7ffffffffffffffful) u = true;\n    return if_val(true, v, u ? VF_U : 0u);\n}\n";
    let body = "    uint8_t t[24];\n    uint8_t r[24];\n    uint64_t x = lid == 0u ? 0xfffffffffffffffful : (lid == 1u ? 9999999999999999999ul : 1000ul + (uint64_t)(lid));\n    uint32_t n = 0u;\n    do { r[n] = (uint8_t)('0' + (uint32_t)(x % 10ul)); n++; x /= 10ul; } while (x != 0ul && n < 24u);\n    if (lid == 1u) { r[n] = '9'; n++; }\n    for (uint32_t k = 0u; k < n; k++) t[k] = r[n - 1u - k];\n    IfVal c = if_number(t, n);\n    out[lid] = (c.ok ? 1u : 0u) | ((uint32_t)(c.bits) & 0xfffffff0u);";
    let out = ran_with(IF_NUMBER, body);
    assert_eq!(out[0], 1 | 0xfffffff0, "the largest 64-bit value");
    assert_eq!(out[1], 0, "past it");
    for l in 2..64u32 {
        assert_eq!(out[l as usize], 1 | ((1000 + l) & 0xfffffff0), "lane {l}");
    }
    // Beside a lane that reads a hex constant with a suffix (`pb_if_text`'s texts 9 and 10, which failed together).
    let hex = "    uint8_t t[24];\n    uint32_t n = 0u;\n    if (lid == 0u) {\n        t[0] = '0'; t[1] = 'x';\n        for (uint32_t k = 2u; k < 18u; k++) t[k] = 'F';\n        t[18] = 'u'; t[19] = 'l'; t[20] = 'l'; n = 21u;\n    } else {\n        uint8_t r[24];\n        uint64_t x = 0xfffffffffffffffful;\n        do { r[n] = (uint8_t)('0' + (uint32_t)(x % 10ul)); n++; x /= 10ul; } while (x != 0ul);\n        for (uint32_t k = 0u; k < n; k++) t[k] = r[n - 1u - k];\n    }\n    IfVal c = if_number(t, n);\n    out[lid] = (c.ok ? 1u : 0u) | ((uint32_t)(c.bits) & 0xfffffff0u);";
    let out = ran_with(IF_NUMBER, hex);
    assert_eq!(out[0], 1 | 0xfffffff0, "the hex constant");
    assert_eq!(out[1], 1 | 0xfffffff0, "the decimal beside it");
}

/// A chain of `else if`s that varies across the lanes: each lane's assignments are its branch's, and a lane that
/// takes none keeps its value (`if_number`'s radix, which a lane that took the first branch gave to the lane
/// beside it).
#[test]
fn an_else_if_chain_assigns_each_lanes_branch() {
    let out = ran("    uint32_t c0 = lid == 0u ? 48u : (lid == 1u ? 49u : (lid % 3u == 0u ? 48u : 50u));\n    uint32_t c1 = lid == 0u ? 120u : (lid % 5u == 0u ? 98u : 51u);\n    uint32_t m = 2u;\n    uint32_t radix = 10u, skip = 0u;\n    if (m >= 2u && c0 == 48u && (c1 | 32u) == 120u) { radix = 16u; skip = 2u; }\n    else if (m >= 2u && c0 == 48u && (c1 | 32u) == 98u) { radix = 2u; skip = 2u; }\n    else if (m >= 1u && c0 == 48u) { radix = 8u; skip = 1u; }\n    out[lid] = radix | skip << 8;");
    let want: Vec<u32> = (0..64u32)
        .map(|l| {
            let c0 = if l == 0 { 48 } else if l == 1 { 49 } else if l % 3 == 0 { 48 } else { 50 };
            let c1 = if l == 0 { 120 } else if l % 5 == 0 { 98 } else { 51 };
            let (r, s) = if c0 == 48 && (c1 | 32) == 120 { (16, 2) } else if c0 == 48 && (c1 | 32) == 98 { (2, 2) } else if c0 == 48 { (8, 1) } else { (10, 0) };
            r | s << 8
        })
        .collect();
    assert_eq!(out, want);
}

/// `||` and `&&` that short-circuit in some lanes and go on in others: each lane's value (`if_number`'s suffix
/// chains, where the lanes whose suffix was none were refused beside one whose suffix was `ull`).
#[test]
fn short_circuits_that_vary_are_each_lanes() {
    let out = ran("    uint32_t s = lid == 0u ? 0x6c6c75u : (lid % 7u == 3u ? 0x6cu : (lid % 5u == 1u ? 0x75u : 0u));\n    bool u;\n    uint32_t r;\n    if (s == 0u || s == 0x6cu || s == 0x6c6cu || s == 0x7au) { u = false; r = 1u; }\n    else if (s == 0x75u || s == 0x6c75u || s == 0x6c6c75u) { u = true; r = 2u; }\n    else { u = false; r = 3u; }\n    bool a = s != 0u && (s & 1u) == 1u && s > 0x70u;\n    out[lid] = r | (u ? 16u : 0u) | (a ? 256u : 0u);");
    let want: Vec<u32> = (0..64u32)
        .map(|l| {
            let s = if l == 0 { 0x6c6c75 } else if l % 7 == 3 { 0x6c } else if l % 5 == 1 { 0x75 } else { 0 };
            let (u, r) = if [0, 0x6c, 0x6c6c, 0x7a].contains(&s) { (false, 1) } else if [0x75, 0x6c75, 0x6c6c75].contains(&s) { (true, 2) } else { (false, 3) };
            let a = s != 0 && s & 1 == 1 && s > 0x70;
            r | if u { 16 } else { 0 } | if a { 256 } else { 0 }
        })
        .collect();
    assert_eq!(out, want);
}

/// A `&&` and a `||` whose second side has no effect, made with no branch: its load is only the lanes' that read
/// it, so the lanes where the pointer is null (the first side false, or true for `||`) never read through it.
#[test]
fn a_short_circuit_with_no_effect_reads_only_in_the_lanes_it_runs() {
    let out = ran("    UKL_GLOBAL uint32_t* p = lid < 8u ? out : (UKL_GLOBAL uint32_t*)0;\n    uint32_t r = (lid < 8u && p[lid] == 0u) ? 1u : 2u;\n    uint32_t q = (lid >= 8u || p[lid] == 0u) ? 4u : 8u;\n    out[lid] = r | q;");
    let want: Vec<u32> = (0..64u32).map(|l| if l < 8 { 1 | 4 } else { 2 | 4 }).collect();
    assert_eq!(out, want);
}

/// `big_trim`'s loop, a function, and a kernel that runs it.
const TRIM: (&str, &str) = (
    "typedef struct { uint32_t d[6]; uint32_t n; } Bg;\nUKL_INLINE void trim(UKL_PRIVATE Bg* a) {\n    while (a->n > 0u && a->d[a->n - 1u] == 0u) a->n--;\n}\n",
    "    Bg b;\n    for (uint32_t k = 0u; k < 6u; k++) b.d[k] = (k + lid) % 3u == 0u ? 5u : 0u;\n    b.n = lid % 7u;\n    trim(&b);\n    out[lid] = b.n;",
);

/// A `&&` whose second side reads a thread's array at an index only the first side keeps in bounds, in a loop whose
/// lanes leave apart (`big_trim`'s `a->n > 0u && a->d[a->n - 1u] == 0u`): the read is only the lanes' where the first
/// side is true, so a lane at `n == 0` never reads element -1.
#[test]
fn a_short_circuit_guarding_an_index_reads_only_where_it_holds() {
    let out = ran_with(TRIM.0, TRIM.1);
    let want: Vec<u32> = (0..64u32)
        .map(|l| {
            let mut n = l % 7;
            while n > 0 && (n - 1 + l) % 3 != 0 {
                n -= 1;
            }
            n
        })
        .collect();
    assert_eq!(out, want);
    // Its Rust (SSA emitter): the read of `a->d[a->n - 1u]` is a masked per-lane load `lda_u32(..., mask)` whose mask
    // is the loop's running lanes intersected with `a->n > 0` (`and_r(..., cgt_r(...))`), so a lane at `n == 0` never
    // reads element -1.
    let rust = rust_with(TRIM.0, TRIM.1);
    let read = rust.find("lda_u32(").unwrap_or_else(|| panic!("no masked read of each lane's element:\n{rust}"));
    let line = rust[read..].lines().next().unwrap_or("");
    let mask = line.rsplit_once(", ").and_then(|(_, r)| r.strip_suffix(");")).unwrap_or_else(|| panic!("unexpected lda_u32 form: {line}"));
    let looped = &rust[rust[..read].rfind("loop {").unwrap()..read];
    assert!(looped.contains(&format!("{mask} = and_r(")), "the second side's read mask `{mask}` is not narrowed by the first side:\n{looped}");
}

/// A store to a thread's array at `i++` where the index is one value in the lanes that run but kept as each lane's
/// (`fl_shortest`'s `buf[i++] = '0' + d`, its loop's lanes leaving apart): `i` goes up once a store, and the element
/// written is the one at its old value.
#[test]
fn a_store_at_a_post_increment_in_lanes_steps_once() {
    const BODY: &str = "    uint32_t buf[8];\n    uint32_t i = 0u;\n    for (uint32_t d = 0u; d < 2u + lid % 5u; d++) buf[i++] = 48u + d + lid;\n    uint32_t r = i;\n    for (uint32_t k = 0u; k < i; k++) r = r * 31u + buf[k];\n    out[lid] = r;";
    let out = ran(BODY);
    let want: Vec<u32> = (0..64u32)
        .map(|l| {
            let n = 2 + l % 5;
            (0..n).fold(n, |r, d| r.wrapping_mul(31).wrapping_add(48 + d + l))
        })
        .collect();
    assert_eq!(out, want);
    // Its Rust (SSA emitter): in the first loop's body, `i` steps once (`bsl_r(..., add_r(i, splat(1u32 ...)), i)`)
    // before the store, and the store's address indexes `i`'s old value (not the stepped one).
    let rust = rust_with("", BODY);
    let f = rust.split("\nunsafe fn ").find(|f| f.starts_with("b0_")).and_then(|f| f.split("\n}\n").next()).unwrap_or_else(|| panic!("no function:\n{rust}"));
    let at = f.find("sta_u32(").unwrap_or_else(|| panic!("no store at the running lanes' index:\n{f}"));
    let looped = &f[f[..at].rfind("loop {").unwrap()..at];
    assert_eq!(looped.matches("splat(1u32 as u32)").count(), 1, "`i` stepped other than once before its store:\n{looped}");
}

/// Stores and updates of a thread's array at `n++`, `n` each lane's (`big_mul_add`'s `a->d[a->n++] = carry`): `n`
/// goes up once an access, and the element is the one at its old value, in the loads and the stores alike.
#[test]
fn a_lanes_store_and_update_at_a_post_increment_step_once() {
    const BODY: &str = "    uint32_t d[8];\n    for (uint32_t k = 0u; k < 8u; k++) d[k] = k;\n    uint32_t n = lid % 3u;\n    d[n++] = 40u + lid;\n    d[n++] += 100u;\n    uint32_t r = n;\n    for (uint32_t k = 0u; k < 8u; k++) r = r * 31u + d[k];\n    out[lid] = r;";
    let out = ran(BODY);
    let want: Vec<u32> = (0..64u32)
        .map(|l| {
            let mut d: Vec<u32> = (0..8).collect();
            let n = (l % 3) as usize;
            d[n] = 40 + l;
            d[n + 1] += 100;
            d.iter().fold(n as u32 + 2, |r, &x| r.wrapping_mul(31).wrapping_add(x))
        })
        .collect();
    assert_eq!(out, want);
    // Its Rust (SSA emitter): two `sta_u32` accesses, one `lda_u32` (sharing the second store's address), and `n`
    // stepped twice total (`add_r(..., splat(1u32 as u32))`, once per access).
    let rust = rust_with("", BODY);
    let f = rust.split("\nunsafe fn ").find(|f| f.starts_with("b0_")).and_then(|f| f.split("\n}\n").next()).unwrap_or_else(|| panic!("no function:\n{rust}"));
    assert_eq!(f.matches("sta_u32(").count(), 2, "two indexed stores expected:\n{f}");
    assert_eq!(f.matches("lda_u32(").count(), 1, "one indexed load for the update expected:\n{f}");
    let load_addr = f.lines().find(|l| l.contains("lda_u32(")).and_then(|l| l.split("lda_u32(").nth(1)).and_then(|s| s.split(',').next()).unwrap();
    assert!(f.contains(&format!("sta_u32({load_addr},")), "the update's store does not reuse its load's address `{load_addr}`:\n{f}");
    assert_eq!(f.matches("splat(1u32 as u32)").count(), 2, "`n` stepped other than once an access:\n{f}");
}

/// A `continue` under nested branches that vary, beside lanes that go on in the body: the lanes that continued
/// leave the rest of the body (`if_number`'s digits loop, whose decimal lanes took lane 0's suffix).
#[test]
fn a_continue_that_varies_leaves_the_rest_of_the_body() {
    let out = ran("    uint32_t n = lid == 0u ? 21u : 20u, skip = lid == 0u ? 2u : 0u;\n    uint32_t j = 0u, k = 0u, sfx = 0u, digits = 0u;\n    for (uint32_t p = 0u; p < n; p++) {\n        uint32_t c = lid == 0u ? (p < 18u ? 70u : 117u) : 49u;\n        if (c == 39u) continue;\n        if (j++ < skip) continue;\n        if (k == 0u) {\n            uint32_t d = c - 48u;\n            if (d < (lid == 0u ? 23u : 10u)) {\n                digits++;\n                continue;\n            }\n        }\n        if (k >= 3u) break;\n        sfx |= c << (8u * k);\n        k++;\n    }\n    out[lid] = sfx ^ digits << 24;");
    let want: Vec<u32> = (0..64u32).map(|l| if l == 0 { 0x757575 ^ 16 << 24 } else { 20 << 24 }).collect();
    assert_eq!(out, want);
}

/// A `switch` on a value that varies runs each lane's case, falling through, `break`, `continue` and `default` as C
/// does; one on a value the SIMD group shares goes straight to its case (decision 0567: a round for each value the
/// running lanes have, each through a jump to its case).
#[test]
fn a_switch_runs_each_lanes_case() {
    let out = ran(
        "    uint32_t x = 0u;\n    for (uint32_t k = 0u; k < 3u; k++) {\n        switch ((lid + k) % 7u) {\n        case 0u: x += 1u;\n        case 1u: x += 10u; break;\n        case 3u: x += 100u; continue;\n        case 5u: if ((lid & 1u) != 0u) break; x += 1000u;\n        default: x += 7u;\n        }\n        x += 3u;\n        switch (k) {\n        case 0u: x ^= 0x10u; break;\n        case 2u: x ^= 0x200u;\n        default: x += 1u;\n        }\n    }\n    out[lid] = x;",
    );
    let want: Vec<u32> = (0..64u32)
        .map(|lid| {
            let mut x = 0u32;
            for k in 0..3u32 {
                match (lid + k) % 7 {
                    0 => x += 11,
                    1 => x += 10,
                    3 => {
                        x += 100;
                        continue;
                    }
                    5 if lid & 1 != 0 => {}
                    5 => x += 1007,
                    _ => x += 7,
                }
                x += 3;
                match k {
                    0 => x ^= 0x10,
                    2 => x = (x ^ 0x200) + 1,
                    _ => x += 1,
                }
            }
            x
        })
        .collect();
    assert_eq!(out, want);
}

/// A kernel's compiled sections kept as bytes (a store's, `jit::compile`'s) load into code that runs as compiled: the
/// code needs no relocation, so the bytes are the code (decision 0567 step 3).
#[test]
fn compiled_code_kept_as_bytes_runs_the_same() {
    let text = "#include <ukl/memory.h>\n#include <ukl/group.h>\n\nstatic uint32_t twice(uint32_t x) { return x + x; }\n\nUKL_DEFINE_KERNEL(rule, t_rule,\n                  RWBUFFER, uint32_t, out, \"[64]\",\n                  LID0,     uint32_t, lid, ,\n                  LANE,     uint16_t, lane, )\n{\n    uint32_t x = twice(lid);\n    switch (lid % 3u) { case 0u: x += 5u; break; default: x ^= 1u; }\n    out[lid] = x + ukl_sg_sum(lid __UKL_ARGS);\n}\n";
    let src = super::source("/<kernels>/rule.uglykl", text, &[]).unwrap();
    let tape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &tape).unwrap();
    let k = super::vector::vectorize(&p, p.kernel("t_rule").unwrap()).unwrap();
    let mut kept = None;
    super::run::compiled_kept(&k, || None, |b| kept = Some(b.to_vec())).unwrap();
    let kept = kept.expect("the compiled code needs no relocation");
    let want = run_on(&p, &k, super::run::Exec::Interpret);
    assert_eq!(run_on(&p, &k, super::run::Exec::Jit), want);
    let again = super::vector::Kernel::from_bytes(&k.to_bytes()).unwrap();
    super::run::compiled_kept(&again, || Some(kept.clone()), |_| panic!("compiled again, not loaded")).unwrap();
    assert_eq!(run_on(&p, &again, super::run::Exec::Jit), want);
    let mut bad = kept.clone();
    bad.truncate(bad.len() - 1);
    let other = super::vector::Kernel::from_bytes(&k.to_bytes()).unwrap();
    let mut compiled = false;
    super::run::compiled_kept(&other, || Some(bad), |_| compiled = true).unwrap();
    assert!(compiled, "a kept form cut short is compiled again");
}

/// Kernel `k`'s SSA (`ssa`), built and checked, or the test fails with why; its listing to `RERAIL_UKL_VEC_SSA`'s
/// directory when set.
pub(crate) fn ssa_of(p: &super::lower::Program, k: &super::vector::Kernel) -> super::ssa::Ssa {
    let s = super::ssa::build(&k.tape, p.data(), &|id| if id == u32::MAX { k.name.clone() } else { p.funcs[id as usize].name.clone() }, &|id| p.funcs[id as usize].called).unwrap_or_else(|e| panic!("{}: {e}", k.name));
    if let Ok(dir) = std::env::var("RERAIL_UKL_VEC_SSA") {
        std::fs::write(format!("{dir}/{}.ssa", k.name), s.listing()).unwrap();
    }
    s
}


/// The chunked runs `ssa_runs_equal` made (a cross-lane kernel below 32 lanes).
static CHUNKED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Kernel `k`'s SSA compiled (`cl`) at each width runs as the interpreter did (`want`).
fn ssa_runs_equal(p: &super::lower::Program, k: &super::vector::Kernel, want: &[u32]) {
    for w in [1u32, 2, 4, 8, 16, 32] {
        let ssa = ssa_of(p, k);
        let (c, bytes) = super::cl::compile(&ssa, &k.name, w, &super::exec::places()).unwrap_or_else(|e| panic!("{}: {e}", k.name));
        assert_eq!(c.chunked, ssa.funcs[0].cross && w < 32, "{} at width {w}: its SIMD groups as chunks", k.name);
        if c.chunked {
            CHUNKED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        // Its kept form, loaded, runs the same.
        let loaded = super::cl::load(&bytes.expect("a kept form")).expect("the kept form loads");
        let back = super::vector::Kernel::from_bytes(&k.to_bytes()).unwrap();
        let _ = back.cl.set(Ok(loaded));
        assert_eq!(run_on(p, &back, super::run::Exec::Ssa), want, "{} at width {w}: the kept form against the interpreter", k.name);
        let again = super::vector::Kernel::from_bytes(&k.to_bytes()).unwrap();
        let _ = again.cl.set(Ok(c));
        assert_eq!(run_on(p, &again, super::run::Exec::Ssa), want, "{} at width {w}: the compiled SSA against the interpreter", k.name);
    }
}

/// The JIT's SSA of the kernel (`rsa::jit_ssa`: its large functions kept calls), compiled at each width, runs as
/// interpreted: a kernel too large to inline whole (`ssa_of`'s), as the delta library's.
fn jit_runs_equal(p: &super::lower::Program, k: &super::vector::Kernel, want: &[u32]) {
    for w in [1u32, 2, 4, 8, 16, 32] {
        let ssa = super::rsa::jit_ssa(p, k, super::exec::kept_inline()).unwrap_or_else(|e| panic!("{}: {e}", k.name));
        let (c, _) = super::cl::compile(&ssa, &k.name, w, &super::exec::places()).unwrap_or_else(|e| panic!("{}: {e}", k.name));
        let again = super::vector::Kernel::from_bytes(&k.to_bytes()).unwrap();
        let _ = again.cl.set(Ok(c));
        assert_eq!(run_on(p, &again, super::run::Exec::Ssa), want, "{} at width {w}: the JIT's SSA against the interpreter", k.name);
    }
}

/// Kernel `t_rule` of a source whose body is `body`, lowered and vectorized.
pub(crate) fn kernel_of(body: &str) -> (super::lower::Program, super::vector::Kernel) {
    kernel_of_with("", body)
}

/// The same, with `prelude` (functions, types) before the kernel.
fn kernel_of_with(prelude: &str, body: &str) -> (super::lower::Program, super::vector::Kernel) {
    let text = format!(
        "#include <ukl/memory.h>\n#include <ukl/group.h>\n{prelude}\nUKL_DEFINE_KERNEL(rule, t_rule,\n                  RWBUFFER, uint32_t, out, \"[64]\",\n                  LID0,     uint32_t, lid, ,\n                  LANE,     uint16_t, lane, )\n{{\n{body}\n}}\n"
    );
    let src = super::source("/<kernels>/rule.uglykl", &text, &[]).unwrap();
    let tape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &tape).unwrap_or_else(|e| panic!("{e}"));
    let k = super::vector::vectorize(&p, p.kernel("t_rule").unwrap()).unwrap_or_else(|e| panic!("{}", e.0));
    (p, k)
}

/// A kernel of many values live in a loop: 20 accumulators, each updated each time round and read at the end (at 32
/// lanes 160 vector registers, at 4 lanes 20).
fn many_values_body() -> String {
    let names: Vec<String> = (0..20).map(|j| format!("a{j}")).collect();
    let mut body = String::new();
    for (j, n) in names.iter().enumerate() {
        body += &format!("    uint32_t {n} = out[lid] + {j}u;\n");
    }
    body += "    for (uint32_t k = 0u; k < 16u; k++) {\n";
    for (j, n) in names.iter().enumerate() {
        body += &format!("        {n} = {n} * {}u + (k ^ lid);\n", 2 * j + 3);
    }
    body += "    }\n";
    body += &format!("    out[lid] = {};", names.join(" ^ "));
    body
}

/// The register pressure a width gives: a kernel of few values live runs wide, one of many live in a loop narrower,
/// where its values fit the registers; and the pressure model's counts are a lanes value's parts.
#[test]
fn the_width_is_the_one_whose_registers_hold_the_values_live() {
    let files = super::pressure::Files { vec: 28, int: 24, float: 0 };
    let (p, k) = kernel_of("    uint32_t a = out[(lid + 1u) % 64u] * 3u + lid;\n    out[lid] = a ^ (a >> 2);");
    let few = super::pressure::of(&ssa_of(&p, &k));
    let w_few = super::pressure::width(&few, files);
    let (p2, k2) = kernel_of(&many_values_body());
    let many = super::pressure::of(&ssa_of(&p2, &k2));
    let w_many = super::pressure::width(&many, files);
    // At width 8 each of the 20 lanes values is two 128-bit vector registers, or one 256-bit one (x86-64 with AVX2,
    // `pressure::register_lanes`): at least 40, or 20, live at the last.
    let at8 = many.iter().map(|f| f.at[3].vec).max().unwrap();
    let least = 20 * 8 / super::pressure::register_lanes(8);
    assert!(at8 >= least, "the 20 values at width 8: {at8} vector registers, under {least}");
    let ats = |ps: &[super::pressure::FuncPressure]| ps.iter().map(|f| (f.lanes, f.scalar, f.other, f.at[0], f.at[2], f.at[5])).collect::<Vec<_>>();
    assert!(w_few >= 8, "a kernel of few values runs wide: {w_few} ({:?})", ats(&few));
    // The widths their launches are fastest at (`width_times`, the profiling build, on the M3, 2026-12-02): the 20
    // accumulators at 4 lanes, where they fit the registers (238, 317, 302 and 282 us a launch at 4, 8, 16 and 32);
    // the split-float product at 32 (33.0, 18.6, 13.3 and 9.9 us).
    // In 256-bit registers (x86-64 with AVX2, the Zen 5, 2026-12-02): 547, 459, 370 and 393 us at 4, 8, 16 and 32
    // lanes; 4 the slowest.
    if super::pressure::register_lanes(8) == 4 {
        assert_eq!(w_many, 4, "one of many values runs at 4 lanes ({:?})", ats(&many));
    } else {
        assert!(w_many >= 8, "one of many values runs at 8 lanes or more in 256-bit registers: {w_many} ({:?})", ats(&many));
    }
    let (p3, k3) = split_floats();
    let split = super::pressure::of(&ssa_of(&p3, &k3));
    let w_split = super::pressure::width(&split, files);
    let costs: Vec<(u32, f64)> = super::pressure::WIDTHS.iter().enumerate().map(|(k, &w)| (w, super::pressure::lane_cost(&split, k, files))).collect();
    // Measured: 32 lanes 26% faster than 16 (above); the model's costs of them close (`pressure::WEIGHTS`): either.
    assert!(matches!(w_split, 16 | 32), "the split-float product runs at 16 or 32 lanes: a lane's cost at each width {costs:?} ({:?})", ats(&split));
    // Both run as the interpreter does at the width chosen.
    for (p, k) in [(&p, &k), (&p2, &k2)] {
        let want = run_on(p, k, super::run::Exec::Interpret);
        let ssa = ssa_of(p, k);
        let (c, _) = super::cl::compile(&ssa, &k.name, 0, &super::exec::places()).unwrap();
        let again = super::vector::Kernel::from_bytes(&k.to_bytes()).unwrap();
        let _ = again.cl.set(Ok(c));
        assert_eq!(run_on(p, &again, super::run::Exec::Ssa), want);
    }
}

/// A development measurement (`RERAIL_UKL_VEC_BENCH`): the many-values kernel's launch time at each width.
#[test]
fn width_times() {
    if std::env::var("RERAIL_UKL_VEC_BENCH").is_err() {
        return;
    }
    let body = many_values_body();
    for b in [&body, &"    uint32_t a = out[(lid + 1u) % 64u] * 3u + lid;\n    out[lid] = a ^ (a >> 2);".to_string()] {
        let (p, k) = kernel_of(b);
        let ssa = ssa_of(&p, &k);
        let mut out = vec![0u32; 64];
        let ptr = (out.as_mut_ptr() as u64).to_le_bytes().to_vec();
        let args = [super::run::Arg::Bytes(ptr), super::run::Arg::Bytes(vec![0; 8]), super::run::Arg::Bytes(vec![0; 4])];
        let ps = super::pressure::of(&ssa);
        let chosen = super::pressure::width(&ps, super::pressure::Files::host());
        for w in [1u32, 2, 4, 8, 16, 32] {
            let (c, _) = super::cl::compile(&ssa, &k.name, w, &super::exec::places()).unwrap();
            let kk = super::vector::Kernel::from_bytes(&k.to_bytes()).unwrap();
            let _ = kk.cl.set(Ok(c));
            let go = || super::run::run(&p, &kk, &args, super::run::Launch { grid: [256, 1, 1], block: [64, 1, 1], local: 0, resident: 1, exec: super::run::Exec::Ssa }).unwrap();
            go();
            // The least of 50: a loaded machine's other work only adds.
            let best = (0..50)
                .map(|_| {
                    let t = std::time::Instant::now();
                    go();
                    t.elapsed().as_secs_f64() * 1e6
                })
                .fold(f64::MAX, f64::min);
            eprintln!("BENCH w{w}: {best:.1} us a launch (chosen w{chosen})");
            eprintln!("PARTS {} {w} {best:.3} {}", if b == &body { "many" } else { "few" }, super::pressure::parts_json(&ps, w, super::pressure::Files::host()));

        }
    }
    // The split-float product (`split_floats`): one group of 32 by 32, its inputs' bytes zero.
    let (p, k) = split_floats();
    let ssa = ssa_of(&p, &k);
    let ps = super::pressure::of(&ssa);
    let chosen = super::pressure::width(&ps, super::pressure::Files::host());
    let (asg, aex, amt) = (vec![0u32; 32], vec![0u8; 1024], vec![0u8; 3072]);
    let (mut csg, mut cex, mut cmt) = (vec![0u32; 32], vec![0u8; 1024], vec![0u8; 3072]);
    let ptr = |p: *const u8| super::run::Arg::Bytes((p as u64).to_le_bytes().to_vec());
    let args = [
        ptr(asg.as_ptr().cast()), ptr(aex.as_ptr()), ptr(amt.as_ptr()),
        ptr(asg.as_ptr().cast()), ptr(aex.as_ptr()), ptr(amt.as_ptr()),
        ptr(csg.as_mut_ptr().cast()), ptr(cex.as_mut_ptr()), ptr(cmt.as_mut_ptr()),
        super::run::Arg::Bytes(vec![0; 8]), super::run::Arg::Bytes(vec![0; 4]),
    ];
    for w in [4u32, 8, 16, 32] {
        let (c, _) = super::cl::compile(&ssa, &k.name, w, &super::exec::places()).unwrap();
        let kk = super::vector::Kernel::from_bytes(&k.to_bytes()).unwrap();
        let _ = kk.cl.set(Ok(c));
        let go = || super::run::run(&p, &kk, &args, super::run::Launch { grid: [1, 1, 1], block: [32, 32, 1], local: 0, resident: 1, exec: super::run::Exec::Ssa }).unwrap();
        go();
        let best = (0..200)
            .map(|_| {
                let t = std::time::Instant::now();
                go();
                t.elapsed().as_secs_f64() * 1e6
            })
            .fold(f64::MAX, f64::min);
        eprintln!("BENCH split-float w{w}: {best:.1} us a launch (chosen w{chosen})");
        eprintln!("PARTS split {w} {best:.3} {}", super::pressure::parts_json(&ps, w, super::pressure::Files::host()));
    }
}

/// Division and remainder of 32-bit and narrower lanes, as vectors: unsigned and signed, by a constant (a power of
/// two among them), by a uniform divisor and by one that varies, negative operands and `i32::MIN / -1` (which
/// wraps) among them; each lane's as Rust's wrapping operations.
#[test]
fn thirty_two_bit_lanes_divide_as_each_lanes_integer() {
    let out = ran(concat!(
        "    uint32_t u = lid * 2654435761u;\n",
        "    int32_t s = (int32_t)u;\n",
        "    uint32_t d = (lid % 7u) + 1u;\n",
        "    int32_t sd = lid % 3u == 0u ? -(int32_t)d : (int32_t)d;\n",
        "    uint32_t k = out[63] + 10u;\n",
        "    int32_t mn = lid == 5u ? (int32_t)0x80000000u : s;\n",
        "    int32_t m1 = lid == 5u ? -1 : sd;\n",
        "    uint8_t b = (uint8_t)u;\n",
        "    uint32_t r = 0u;\n",
        "    switch (lid % 8u) {\n",
        "    case 0u: r = u / 10u + u % 64u; break;\n",
        "    case 1u: r = u % 10u ^ u / 64u; break;\n",
        "    case 2u: r = (uint32_t)(s / 7) ^ (uint32_t)(s % 7); break;\n",
        "    case 3u: r = (uint32_t)(s / sd) + (uint32_t)(s % sd); break;\n",
        "    case 4u: r = u / d ^ u % d; break;\n",
        "    case 5u: r = (uint32_t)(mn / m1) ^ (uint32_t)(s % 16); break;\n",
        "    case 6u: r = u / k + u % k; break;\n",
        "    default: r = (uint32_t)(b / (uint8_t)d) + (uint32_t)(b % (uint8_t)3u); break;\n",
        "    }\n",
        "    out[lid] = r;"
    ));
    let want: Vec<u32> = (0..64u32)
        .map(|l| {
            let u = l.wrapping_mul(2654435761);
            let s = u as i32;
            let d = l % 7 + 1;
            let sd = if l % 3 == 0 { -(d as i32) } else { d as i32 };
            let k = 10u32;
            let mn = if l == 5 { i32::MIN } else { s };
            let m1 = if l == 5 { -1 } else { sd };
            let b = u as u8;
            match l % 8 {
                0 => u / 10 + u % 64,
                1 => (u % 10) ^ (u / 64),
                2 => (s / 7) as u32 ^ (s % 7) as u32,
                3 => (s.wrapping_div(sd) as u32).wrapping_add(s.wrapping_rem(sd) as u32),
                4 => (u / d) ^ (u % d),
                5 => mn.wrapping_div(m1) as u32 ^ (s % 16) as u32,
                6 => u / k + u % k,
                _ => u32::from(b / d as u8) + u32::from(b % 3),
            }
        })
        .collect();
    // Lane 6's `k` read `out[63]` before any lane wrote it.
    assert_eq!(out, want);
}

/// `run_on`, for one group of `block` threads: `out` as the kernel left it.
fn run_block(p: &super::lower::Program, k: &super::vector::Kernel, exec: super::run::Exec, block: u32) -> Vec<u32> {
    let mut out = vec![0u32; 64];
    let ptr = (out.as_mut_ptr() as u64).to_le_bytes().to_vec();
    let args = [super::run::Arg::Bytes(ptr), super::run::Arg::Bytes(vec![0; 8]), super::run::Arg::Bytes(vec![0; 4])];
    super::run::run(p, k, &args, super::run::Launch { grid: [1, 1, 1], block: [block, 1, 1], local: 0, resident: 1, exec }).unwrap_or_else(|e| panic!("{exec:?}: {}", e.0));
    out
}

/// A kernel launched in groups of 8 threads compiles for the 8 lanes they fill (`exec::sg_lanes_for`,
/// `pressure::width_for`), at 8 lanes or fewer where filling all 32 it takes 32, and runs as interpreted: no lane's
/// work done for the 24 lanes no thread has.
#[test]
fn a_kernel_launched_in_groups_of_8_compiles_for_8_lanes() {
    let (p, k) = kernel_of(concat!(
        "    uint32_t a = lid * 0x9e3779b9u;\n",
        "    for (uint32_t j = 0u; j < 8u; j++) { a = (a ^ (a >> 7)) * 3u + j; if ((a & 4u) != 0u) a += lid; }\n",
        "    out[lid] = a;"
    ));
    let ssa = super::rsa::jit_ssa(&p, &k, super::exec::kept_inline()).unwrap();
    let ps = super::pressure::of(&ssa);
    let files = super::pressure::Files::host();
    let w32 = super::pressure::width(&ps, files);
    assert!(w32 > 8, "filling 32 lanes, the kernel takes > 8 lanes (got {w32})");
    assert!(super::pressure::width_for(&ps, files, 8) <= 8, "filling 8 lanes, at most 8");
    let want = run_block(&p, &k, super::run::Exec::Interpret, 8);
    assert_eq!(run_block(&p, &k, super::run::Exec::Ssa, 8), want, "the JIT's against the interpreter");
    let c = k.cl_slot(8).get().expect("compiled for a fill of 8").as_ref().unwrap();
    assert!(c.width <= 8 && !c.chunked, "compiled at {} lanes, chunked {}", c.width, c.chunked);
    assert!(k.cl.get().is_none(), "nothing compiled for 32 lanes");
}

/// A kernel whose callee shuffles, sums and ballots its SIMD group's lanes, launched in groups of 8 threads: compiled
/// at the SIMD group's 8 lanes (not the 32 a cross-lane callee took), one chunk, unchunked; each lane's as
/// interpreted, a shuffle from a lane past the 8 (none runs there) included.
#[test]
fn a_cross_lane_callee_in_groups_of_8_runs_at_8_lanes() {
    let (p, k) = kernel_of_with(
        "static __attribute__((noinline)) uint32_t mix(uint32_t x, uint32_t lane __UKL_PARAMS) {\n\
             uint32_t a = ukl_sg_shuffle(x, (lane + 3u) % 8u __UKL_ARGS);\n\
             uint32_t b = ukl_sg_shuffle(x, lane + 12u __UKL_ARGS);\n\
             return a * 7u + b + ukl_sg_sum(x __UKL_ARGS) + ukl_sg_ballot((x & 1u) != 0u __UKL_ARGS);\n\
         }\n",
        "    out[lid] = mix(lid * lid + 5u, lane __UKL_ARGS);",
    );
    let want = run_block(&p, &k, super::run::Exec::Interpret, 8);
    let x = |l: u32| l * l + 5;
    let sum = (0..8).fold(0u32, |a, l| a.wrapping_add(x(l)));
    let ballot = (0..8).filter(|&l| x(l) & 1 != 0).fold(0u32, |a, l| a | 1 << l);
    for l in 0..8u32 {
        assert_eq!(want[l as usize], x((l + 3) % 8) * 7 + sum + ballot, "lane {l}, interpreted");
    }
    assert_eq!(run_block(&p, &k, super::run::Exec::Ssa, 8), want, "the JIT's against the interpreter");
    let c = k.cl_slot(8).get().expect("compiled for a fill of 8").as_ref().unwrap();
    assert!(c.width == 8 && !c.chunked, "compiled at {} lanes, chunked {}", c.width, c.chunked);
}

/// A cross-lane kernel run as chunks of its SIMD groups' lanes (every width below 32, `ran`'s), as the interpreter
/// runs it: lanes that end before the group's operations, a branch that varies between them (each chunk its own
/// way), a loop whose count is a group's maximum (its test the group's decision), shuffles across chunks in it, a
/// ballot and a sum of the lanes left.
#[test]
fn a_cross_lane_kernel_runs_as_chunks_of_its_lanes() {
    let before = CHUNKED.load(std::sync::atomic::Ordering::Relaxed);
    let fibers = super::fiber::prepared();
    let out = ran(concat!(
        "    if (lid % 5u == 3u) { out[lid] = 1000u + lid; return; }\n",
        "    uint32_t r = 0u;\n",
        "    if ((lid & 1u) != 0u) { r = lid * lid; } else { r = r - 3u; }\n",
        "    uint32_t s = ukl_sg_sum(r __UKL_ARGS);\n",
        "    uint32_t n = ukl_sg_max(lid % 6u __UKL_ARGS);\n",
        "    uint32_t acc = 0u;\n",
        "    for (uint32_t k = 0u; k < n; k++) acc += ukl_sg_shuffle(lid + k, (lane + k * 9u) % 32u __UKL_ARGS);\n",
        "    uint32_t b = ukl_sg_ballot(lid % 3u == 0u __UKL_ARGS);\n",
        "    out[lid] = s ^ acc * 3u ^ b;"
    ));
    assert!(CHUNKED.load(std::sync::atomic::Ordering::Relaxed) > before, "the kernel ran as chunks");
    // A SIMD group's chunks are a loop of its code, between its exchanges: no fiber runs them, nor the SIMD groups of
    // a group with no barrier.
    assert_eq!(super::fiber::prepared(), fibers, "fibers prepared for a group with no barrier");
    for l in 0..64u32 {
        if l % 5 == 3 {
            assert_eq!(out[l as usize], 1000 + l, "lane {l} ended first");
        }
    }
    // The SIMD group's sum of the lanes left: lane 0's is in its value (b and acc beside it).
    let left: Vec<u32> = (0..32u32).filter(|l| l % 5 != 3).collect();
    let s = left.iter().fold(0u32, |a, &l| a.wrapping_add(if l & 1 != 0 { l * l } else { 0u32.wrapping_sub(3) }));
    let b = left.iter().filter(|&&l| l % 3 == 0).fold(0u32, |a, &l| a | 1 << l);
    let n = left.iter().map(|l| l % 6).max().unwrap();
    let acc = (0..n).fold(0u32, |a, k| {
        let src = (k * 9) % 32;
        a.wrapping_add(if src % 5 != 3 { src + k } else { 0 })
    });
    assert_eq!(out[0], s ^ acc.wrapping_mul(3) ^ b, "lane 0");
}

/// A threadgroup barrier in a cross-lane kernel run as chunks: its SIMD group's chunks all reach it, the group then
/// waits for the other SIMD group (a fiber each: the only waits that need one), and each lane reads what the other
/// SIMD group wrote before it; the ballot before and the sum after are their SIMD group's.
#[test]
fn a_threadgroup_barrier_in_a_chunked_kernel_waits_for_the_other_simd_group() {
    let fibers = super::fiber::prepared();
    let out = ran(concat!(
        "    uint32_t b = ukl_sg_ballot(lid % 3u == 0u __UKL_ARGS);\n",
        "    out[lid] = lid * 5u + b;\n",
        "    ukl_tg_barrier();\n",
        "    uint32_t v = out[lid ^ 32u];\n",
        "    ukl_tg_barrier();\n",
        "    out[lid] = v ^ ukl_sg_sum(lid __UKL_ARGS);"
    ));
    let ballot = |g: u32| (0..32u32).filter(|l| (g * 32 + l).is_multiple_of(3)).fold(0u32, |a, l| a | 1 << l);
    for l in 0..64u32 {
        let (g, o) = (l / 32, (l ^ 32) / 32);
        let sum: u32 = (g * 32..g * 32 + 32).sum();
        assert_eq!(out[l as usize], ((l ^ 32) * 5 + ballot(o)) ^ sum, "lane {l}");
    }
    assert!(super::fiber::prepared() > fibers, "the SIMD groups wait for each other as fibers");
}

/// A function kept a call that writes uniform values through its pointer argument writes it (`Func::arg_written`):
/// its caller reads the fields it wrote, not what they held before (`k0_item`'s `w->d`, read by `k0_pass_scan` as
/// the value before the call: the variable one, its writes uniform under the whole mask, taken as no write).
#[test]
fn a_call_writing_uniform_values_through_its_pointer_writes_them() {
    // Over 8 bytes: a structure its fields' values (`split`) where every use is a field's or a read of it whole.
    let prelude = "typedef struct S { uint32_t a, b, c, d; } S;\nstatic __attribute__((noinline)) void fill(UKL_PRIVATE S* s, uint32_t x) { s->a = x; s->b = x + 1u; s->c = x + 2u; s->d = x + 3u; }\n";
    let body = "    S s;\n    fill(&s, 7u);\n    out[lid] = s.a + s.b + s.c + s.d + lid;";
    let want: Vec<u32> = (0..64u32).map(|l| 34 + l).collect();
    assert_eq!(ran_with(prelude, body), want);
}

/// The delta library's `fn_semver_valid` (node-semver's range grammar) on each lane's text, as interpreted at every
/// width (`wave_map_write` on the JIT took a valid range for invalid where its lanes' answers differed: here from 2
/// lanes; `a_field_of_a_calls_structure_result_is_each_lanes`).
#[test]
fn each_lanes_semver_range_is_valid_as_interpreted() {
    // The delta library's `op.h` takes its arguments' types and the descriptor table's reads (`desc_row`, not read
    // here) from the delta executor's prelude.
    let prelude = "#include <ukl/clif.h>\ntypedef struct DescRow { uint32_t id; uint32_t kind; uint64_t version; uint64_t ref; uint64_t len; } DescRow;\n#define DESC_WORK_ROW 0xFFFFFFFFu\nUKL_INLINE CLIF_BLOCK_SPACE const DescRow* desc_row(CLIF_BLOCK_SPACE const uint8_t* t, uint32_t id) { return 0; }\ntypedef struct PhaseP { uint32_t k; uint32_t group; uint32_t w; uint32_t ns; uint32_t ps; uint32_t pad; } PhaseP;\ntypedef struct BatchP { uint32_t w; uint32_t ns; uint32_t launch; uint32_t map_at; } BatchP;\ntypedef struct GuardP { uint32_t ctl; uint32_t n; uint32_t negated; uint32_t w; uint32_t w0; uint32_t w1; uint32_t w2; uint32_t w3; uint32_t w4; uint32_t w5; uint32_t w6; uint32_t w7; } GuardP;\n#include <ukl/delta/fns.h>\nstatic const uint8_t sv_texts[171] = {100, 97, 115, 104, 120, 46, 49, 48, 49, 46, 50, 46, 51, 49, 46, 50, 32, 45, 32, 50, 46, 51, 46, 52, 45, 114, 99, 46, 49, 49, 46, 50, 46, 51, 42, 49, 46, 53, 60, 48, 46, 48, 46, 48, 45, 48, 32, 124, 124, 32, 42, 61, 118, 49, 46, 50, 46, 51, 194, 160, 227, 128, 128, 62, 49, 46, 48, 46, 48, 97, 46, 98, 46, 99, 32, 32, 97, 32, 98, 32, 32, 126, 49, 46, 50, 46, 51, 45, 98, 101, 116, 97, 46, 50, 32, 124, 124, 32, 49, 46, 120, 32, 124, 124, 32, 62, 61, 32, 50, 46, 48, 94, 48, 46, 48, 46, 51, 32, 60, 48, 46, 48, 46, 51, 45, 97, 108, 112, 104, 97, 46, 49, 48, 62, 61, 49, 46, 50, 46, 48, 32, 60, 50, 46, 48, 46, 48, 45, 48, 32, 124, 124, 32, 94, 48, 46, 51, 46, 49, 45, 114, 99, 46, 49, 45, 105, 110, 102, 37, 97, 95};\nstatic const uint32_t sv_at[16] = {0, 4, 7, 13, 29, 35, 38, 51, 69, 74, 74, 81, 111, 133, 164, 168};\nstatic const uint32_t sv_len[16] = {4, 3, 6, 16, 6, 3, 13, 18, 5, 0, 7, 30, 22, 31, 4, 3};\n";
    let body = "    if (lid >= 32u) return;\n    uint32_t k = lid & 15u;\n    out[lid] = fn_semver_valid(ft_of((CBlk)sv_texts, sv_at[k], sv_len[k])) ? 1u : 0u;";
    let (p, k) = kernel_of_with(prelude, body);
    let want = run_on(&p, &k, super::run::Exec::Interpret);
    assert_eq!(&want[..16], &[0, 0, 0, 1, 0, 1, 1, 1, 0, 1, 0, 1, 1, 1, 0, 0], "node-semver's answers");
    jit_runs_equal(&p, &k, &want);
}
/// A field of a call's structure result read straight off the call (`sv_range(t).ok != 0u ? 1u : 0u`) is each lane's:
/// the result is each lane's own variable, not memory the lanes share (whose level was the call's address's, uniform:
/// the SSA branched on the first lane's).
#[test]
fn a_field_of_a_calls_structure_result_is_each_lanes() {
    let prelude = "typedef struct G { uint32_t ok, n, a, b, c; } G;\nstatic G scan(uint32_t x) {\n    G g;\n    g.ok = x % 3u != 1u ? 1u : 0u;\n    g.n = x;\n    g.a = 1u;\n    g.b = 0u;\n    g.c = 2u;\n    return g;\n}\n";
    let body = "    if (lid >= 32u) return;\n    out[lid] = scan(lid).ok != 0u ? 7u : 3u;";
    let (p, k) = kernel_of_with(prelude, body);
    let want = run_on(&p, &k, super::run::Exec::Interpret);
    assert_eq!(want[..32], (0..32u32).map(|l| if l % 3 != 1 { 7 } else { 3 }).collect::<Vec<_>>()[..]);
    ssa_runs_equal(&p, &k, &want);
    jit_runs_equal(&p, &k, &want);
}

/// An inlined call's structure result is written in place: into the variable the caller assigns it to (`ssa`'s
/// `in_place`), and the variable every `return` of the callee returns is that variable (`renamed`), as the trace
/// library's `src_get` takes `src_item`'s `Layer`, built by `layer_of` in a loop some lanes leave early. No copy of the
/// structure is left, and each lane's is as interpreted at every width.
#[test]
fn an_inlined_calls_structure_result_is_written_in_place() {
    let prelude = "typedef struct L { uint32_t a, b, c, d, below, f; } L;\nstatic L layer(uint32_t x) { L l; l.a = x; l.b = x * 3u; l.c = x % 11u; l.d = 7u; l.below = x / 2u; l.f = x + 1u; return l; }\nstatic L item(uint32_t x) { L l = layer(x); while (l.below > 3u && l.a % 3u != 0u) { if (l.c == 9u) return l; l = layer(l.below); } return l; }\nstatic __attribute__((noinline)) uint32_t get(L l, uint32_t k) { return l.a ^ (l.b << 4) ^ (l.c << 8) ^ l.d ^ (l.below << 12) ^ (l.f << 20) ^ k; }\n";
    let body = "    if (lid >= 32u) return;\n    L l = item(lid * 37u + 5u);\n    out[lid] = get(l, lid);";
    let (p, k) = kernel_of_with(prelude, body);
    let want = run_on(&p, &k, super::run::Exec::Interpret);
    let ssa = ssa_of(&p, &k);
    let f = &ssa.funcs[0];
    let copies = f.blocks.iter().flat_map(|b| &b.insts).filter(|&&x| f.inst(x).op == super::ssa::O::Copy && f.inst(x).m == super::k::M(24)).count();
    assert_eq!(copies, 0, "no copy of `L` in the kernel:\n{}", ssa.listing());
    ssa_runs_equal(&p, &k, &want);
    jit_runs_equal(&p, &k, &want);
}

/// A kept call's structure result is written where its caller wants it (`ssa`'s `ret_dest`, its last argument): into
/// the variable the call is assigned to, not copied there from the callee's slot, its lanes leaving the callee's loop
/// at different times; and where the caller's variable is read by the call's arguments, at the call's temporary.
#[test]
fn a_kept_calls_structure_result_is_written_where_its_caller_wants_it() {
    let prelude = "typedef struct L { uint32_t a, b, c, d, below, f; } L;\nstatic L layer(uint32_t x) { L l; l.a = x; l.b = x * 3u; l.c = x % 11u; l.d = 7u; l.below = x / 2u; l.f = x + 1u; return l; }\nstatic __attribute__((noinline)) L item(uint32_t x) { L l = layer(x); while (l.below > 3u && l.a % 3u != 0u) { if (l.c == 9u) return l; l = layer(l.below); } return l; }\nstatic __attribute__((noinline)) L twist(L l, uint32_t k) { L t = l; t.a ^= k; t.f += l.b; return t; }\nstatic __attribute__((noinline)) uint32_t get(L l, uint32_t k) { return l.a ^ (l.b << 4) ^ (l.c << 8) ^ l.d ^ (l.below << 12) ^ (l.f << 20) ^ k; }\n";
    let body = "    if (lid >= 32u) return;\n    L l = item(lid * 37u + 5u);\n    if (lid % 3u != 0u) l = twist(l, lid);\n    out[lid] = get(l, lid);";
    let (p, k) = kernel_of_with(prelude, body);
    let want = run_on(&p, &k, super::run::Exec::Interpret);
    let ssa = ssa_of(&p, &k);
    let f = &ssa.funcs[0];
    let copies = f.blocks.iter().flat_map(|b| &b.insts).filter(|&&x| f.inst(x).op == super::ssa::O::Copy && f.inst(x).m == super::k::M(24)).count();
    // `twist(l, ...)` reads `l` in place: its result at its temporary, copied into `l` once.
    assert_eq!(copies, 1, "one copy of `L` in the kernel:\n{}", ssa.listing());
    ssa_runs_equal(&p, &k, &want);
    jit_runs_equal(&p, &k, &want);
}

/// The JIT's frame woven (`weave`, `rsa::jit_ssa`): a structure of 64-bit fields, written through its pointer by a
/// call (a woven argument), zeroed, copied whole where some lanes run and read by another call, each lane's as
/// interpreted at every width (its 64-bit fields two words' runs, `weave::split_wide`; its copies and clearing by
/// word, `cl`'s `woven_copy`).
#[test]
fn a_woven_frame_runs_on_the_jit_as_interpreted() {
    let prelude = "typedef struct P { uint64_t a; uint32_t b, c; int64_t e; uint32_t f, g; } P;\nstatic __attribute__((noinline)) void bump(UKL_PRIVATE P* p, uint32_t x) { p->a += (uint64_t)x << 31; p->c = x * 3u; p->e -= (int64_t)x * 5; p->g = x ^ 9u; }\nstatic __attribute__((noinline)) uint32_t mix(UKL_PRIVATE const P* q) { return (uint32_t)q->a ^ (uint32_t)(q->a >> 32) ^ q->b ^ (q->c << 8) ^ (uint32_t)q->e ^ (uint32_t)(q->e >> 32) ^ (q->f << 3) ^ (q->g << 16); }\n";
    let body = "    P p;\n    p.a = ((uint64_t)lid << 33) | lid;\n    p.b = lid;\n    p.c = 0u;\n    p.e = -(int64_t)lid;\n    p.f = lid * 7u;\n    p.g = 1u;\n    if (lid % 3u != 0u) bump(&p, lid);\n    P q = {0};\n    if (lid % 2u == 0u) q = p;\n    if (lid % 5u == 4u) q.b = 9u;\n    out[lid] = mix(&q) + mix(&p);";
    let (p, k) = kernel_of_with(prelude, body);
    let want = run_on(&p, &k, super::run::Exec::Interpret);
    let ssa = super::rsa::jit_ssa(&p, &k, super::exec::kept_inline()).unwrap();
    let woven = |op: super::ssa::O| ssa.funcs.iter().flat_map(|f| &f.insts).filter(|i| i.op == op && i.d == super::weave::WOVEN).count();
    assert!(woven(super::ssa::O::Load) > 0 && woven(super::ssa::O::Store) > 0 && woven(super::ssa::O::Copy) > 0, "woven loads, stores and copies:\n{}", ssa.listing());
    jit_runs_equal(&p, &k, &want);
}
/// A group scan's exclusive sum is each lane's own (its total the group's): a function kept a call, given it, takes it
/// in lanes, as `drop_parts_drop`'s writing call of `drop_part` gives `at + run + e.exclusive` (it took each lane's
/// place as the first's).
#[test]
fn a_scans_exclusive_sum_is_passed_in_lanes() {
    let prelude = "static __attribute__((noinline)) void put(UKL_GLOBAL uint32_t* out, uint32_t at, uint32_t x) { out[at] = x; }\n";
    let body = "    uint32_t v = out[lid] & 1u;\n    UklScan e = ukl_tg_exclusive_sum(v, lid, lsz, scratch __UKL_ARGS);\n    if (v != 0u) put(out, e.exclusive, lid + e.total);";
    let (p, k) = group_kernel(prelude, "SHARED,   uint32_t, scratch, UKL_TG_SCRATCH,\n               LID0,     uint32_t, lid, ,\n               LSZ0,     uint32_t, lsz, ", body, 32);
    let s = ssa_of(&p, &k);
    let put: Vec<_> = s.funcs.iter().filter(|f| f.name == "put").collect();
    assert!(!put.is_empty(), "`put` a call:\n{}", s.listing());
    assert!(put.iter().all(|f| f.args[1].1 != super::ssa::Shape::Uniform), "`put` takes the exclusive sum (`at`) in lanes: {:?}", put.iter().map(|f| &f.args).collect::<Vec<_>>());
}

/// A call keeps the caller's registers where the caller keeps vector registers live across it
/// (`pressure::keeps_callers`): a function called while twelve lanes values live in its caller keeps its callers'
/// registers (`CallConv::PreserveAll`), and the kernel runs as the interpreter does at every width.
#[test]
fn a_small_callee_keeps_its_callers_registers() {
    let prelude = "static __attribute__((noinline)) uint32_t mix(uint32_t x) { return (x ^ (x >> 3)) * 2654435761u; }\n";
    let names: Vec<String> = (0..12).map(|j| format!("a{j}")).collect();
    let mut body = String::new();
    for (j, n) in names.iter().enumerate() {
        body += &format!("    uint32_t {n} = out[(lid + {j}u) % 64u] * {}u + lid;\n", 2 * j + 3);
    }
    body += "    uint32_t m = mix(lid);\n";
    body += &format!("    out[lid] = m ^ {};", names.join(" ^ "));
    let text = format!(
        "#include <ukl/memory.h>\n#include <ukl/group.h>\n{prelude}\nUKL_DEFINE_KERNEL(rule, t_rule,\n                  RWBUFFER, uint32_t, out, \"[64]\",\n                  LID0,     uint32_t, lid, ,\n                  LANE,     uint16_t, lane, )\n{{\n{body}\n}}\n"
    );
    let src = super::source("/<kernels>/rule.uglykl", &text, &[]).unwrap();
    let tape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &tape).unwrap();
    let k = super::vector::vectorize(&p, p.kernel("t_rule").unwrap()).unwrap();
    let ssa = ssa_of(&p, &k);
    let ps = super::pressure::of(&ssa);
    let mix = ssa.funcs.iter().position(|f| f.name.contains("mix")).expect("mix, a function of its own");
    let keeps = super::pressure::keeps_callers(&ps, 3);
    assert!(keeps[mix], "mix at width 8 keeps its callers' registers: {:?}", ps.iter().map(|f| (&f.across, f.at[3])).collect::<Vec<_>>());
    ran_with(prelude, &body);
}

/// The element sum: each lane loads its value, the SIMD group sums them (a horizontal sum), and the group's first lane
/// adds the sum to the result atomically. One SIMD group of 32 lanes, `out[i] = 3i + 1` to start: `out[0]` ends
/// `1 + (1 + 4 + ... + 94)`, on the interpreter and on the compiled SSA at every width.
#[test]
fn an_element_sum_is_a_horizontal_sum_and_one_atomic() {
    let (p, k) = kernel_of("    uint32_t v = out[lid];\n    uint32_t s = ukl_sg_sum(v __UKL_ARGS);\n    if (lane == 0u) ukl_atomic_add(&out[0], s);");
    let run = |k: &super::vector::Kernel, exec| {
        let mut out: Vec<u32> = (0..64u32).map(|i| 3 * i + 1).collect();
        let ptr = (out.as_mut_ptr() as u64).to_le_bytes().to_vec();
        let args = [super::run::Arg::Bytes(ptr), super::run::Arg::Bytes(vec![0; 8]), super::run::Arg::Bytes(vec![0; 4])];
        super::run::run(&p, k, &args, super::run::Launch { grid: [1, 1, 1], block: [32, 1, 1], local: 0, resident: 1, exec }).unwrap_or_else(|e| panic!("{exec:?}: {}", e.0));
        out
    };
    let mut want: Vec<u32> = (0..64u32).map(|i| 3 * i + 1).collect();
    want[0] += (0..32u32).map(|i| 3 * i + 1).sum::<u32>();
    assert_eq!(run(&k, super::run::Exec::Interpret), want, "the interpreter");
    for w in [1u32, 2, 4, 8, 16, 32] {
        let (c, _) = super::cl::compile(&ssa_of(&p, &k), &k.name, w, &super::exec::places()).unwrap();
        let at = super::vector::Kernel::from_bytes(&k.to_bytes()).unwrap();
        let _ = at.cl.set(Ok(c));
        assert_eq!(run(&at, super::run::Exec::Ssa), want, "the compiled SSA at width {w}");
    }
}

/// A per-lane atomic (each lane its own address, under a branch that varies) of a SIMD group's sum: every lane that
/// runs adds the group's sum to its own word, as the interpreter does (the sum computed once, not again for each
/// lane's atomic: Cranelift's elaboration places a pure value no deeper than its uses' common dominator).
#[test]
fn a_per_lane_atomic_of_a_sum_adds_it_in_each_lane() {
    let out = ran("    uint32_t s = ukl_sg_sum(lid * 3u + 1u __UKL_ARGS);\n    if (lid % 3u == 0u) ukl_atomic_add(&out[lid], s);");
    for l in 0..64u32 {
        let g = l / 32 * 32;
        let s: u32 = (g..g + 32).map(|i| i * 3 + 1).sum();
        assert_eq!(out[l as usize], if l % 3 == 0 { s } else { 0 }, "lane {l}");
    }
}

/// A matrix product: `c = a b` of 32 by 32 matrices of `float`, one group of 32 by 32 threads, each thread its row's
/// (`i`, its id in the second dimension) and column's (`j`, the first) element: a SIMD group a row, its lanes the
/// row's columns. The values are small integers, so each sum is exact: the same on the interpreter and on the compiled
/// SSA at every width.
#[test]
fn a_matrix_product_is_each_rows_columns_in_lanes() {
    const N: usize = 32;
    let text = "#include <ukl/memory.h>\n#include <ukl/group.h>\nUKL_DEFINE_KERNEL(rule, t_mm,\n                  ROBUFFER, float, a, \"[1024]\",\n                  ROBUFFER, float, b, \"[1024]\",\n                  RWBUFFER, float, c, \"[1024]\",\n                  LID0,     uint32_t, j, ,\n                  LID1,     uint32_t, i, )\n{\n    float s = 0.0f;\n    for (uint32_t k = 0; k < 32u; ++k)\n        s += a[i * 32u + k] * b[k * 32u + j];\n    c[i * 32u + j] = s;\n}\n";
    let src = super::source("/<kernels>/rule.uglykl", text, &[]).unwrap();
    let tape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &tape).unwrap_or_else(|e| panic!("{e}"));
    let k = super::vector::vectorize(&p, p.kernel("t_mm").unwrap()).unwrap_or_else(|e| panic!("{}", e.0));
    let a: Vec<f32> = (0..N * N).map(|x| (x % 7) as f32 - 3.0).collect();
    let b: Vec<f32> = (0..N * N).map(|x| (x % 5) as f32 + 1.0).collect();
    let mut want = vec![0f32; N * N];
    for i in 0..N {
        for j in 0..N {
            want[i * N + j] = (0..N).map(|k| a[i * N + k] * b[k * N + j]).sum();
        }
    }
    let run = |k: &super::vector::Kernel, exec| {
        let mut c = vec![0f32; N * N];
        let ptr = |p: *const f32| super::run::Arg::Bytes((p as u64).to_le_bytes().to_vec());
        let args = [ptr(a.as_ptr()), ptr(b.as_ptr()), ptr(c.as_mut_ptr()), super::run::Arg::Bytes(vec![0; 8]), super::run::Arg::Bytes(vec![0; 4])];
        super::run::run(&p, k, &args, super::run::Launch { grid: [1, 1, 1], block: [32, 32, 1], local: 0, resident: 1, exec }).unwrap_or_else(|e| panic!("{exec:?}: {}", e.0));
        c
    };
    assert_eq!(run(&k, super::run::Exec::Interpret), want, "the interpreter");
    for w in [1u32, 2, 4, 8, 16, 32] {
        let (c, _) = super::cl::compile(&ssa_of(&p, &k), &k.name, w, &super::exec::places()).unwrap();
        let at = super::vector::Kernel::from_bytes(&k.to_bytes()).unwrap();
        let _ = at.cl.set(Ok(c));
        assert_eq!(run(&at, super::run::Exec::Ssa), want, "the compiled SSA at width {w}");
    }
}

/// A matrix product of 32 by 32 floats stored apart: each entry's sign a bit of a word, its exponent a byte, its
/// fraction 3 bytes; its result stored the same way, each row's signs one SIMD group's ballot.
fn split_floats() -> (super::lower::Program, super::vector::Kernel) {
    let text = "#include <ukl/memory.h>\n#include <ukl/group.h>\n\
#define UNPACK(sg, ex, mt, x) __ukl_as_float(((sg[(x) >> 5u] >> ((x) & 31u)) << 31) | ((uint32_t)ex[x] << 23) | (uint32_t)mt[3u * (x)] | ((uint32_t)mt[3u * (x) + 1u] << 8) | ((uint32_t)mt[3u * (x) + 2u] << 16))\n\
UKL_DEFINE_KERNEL(rule, t_mms,\n\
                  ROBUFFER, uint32_t, asg, \"[32]\",\n\
                  ROBUFFER, uint8_t, aex, \"[1024]\",\n\
                  ROBUFFER, uint8_t, amt, \"[3072]\",\n\
                  ROBUFFER, uint32_t, bsg, \"[32]\",\n\
                  ROBUFFER, uint8_t, bex, \"[1024]\",\n\
                  ROBUFFER, uint8_t, bmt, \"[3072]\",\n\
                  RWBUFFER, uint32_t, csg, \"[32]\",\n\
                  RWBUFFER, uint8_t, cex, \"[1024]\",\n\
                  RWBUFFER, uint8_t, cmt, \"[3072]\",\n\
                  LID0,     uint32_t, j, ,\n\
                  LID1,     uint32_t, i, )\n\
{\n\
    float s = 0.0f;\n\
    for (uint32_t k = 0; k < 32u; ++k) {\n\
        uint32_t x = i * 32u + k;\n\
        uint32_t y = k * 32u + j;\n\
        s += UNPACK(asg, aex, amt, x) * UNPACK(bsg, bex, bmt, y);\n\
    }\n\
    uint32_t r = __ukl_as_uint32_t(s);\n\
    uint32_t z = i * 32u + j;\n\
    cex[z] = (uint8_t)(r >> 23);\n\
    cmt[3u * z] = (uint8_t)r;\n\
    cmt[3u * z + 1u] = (uint8_t)(r >> 8);\n\
    cmt[3u * z + 2u] = (uint8_t)((r >> 16) & 0x7fu);\n\
    uint32_t sign = ukl_sg_ballot((r >> 31) != 0u __UKL_ARGS);\n\
    if (j == 0u)\n\
        csg[i] = sign;\n\
}\n";
    let src = super::source("/<kernels>/rule.uglykl", text, &[]).unwrap();
    let tape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &tape).unwrap_or_else(|e| panic!("{e}"));
    let k = super::vector::vectorize(&p, p.kernel("t_mms").unwrap()).unwrap_or_else(|e| panic!("{}", e.0));
    (p, k)
}

/// A matrix product of floats stored apart: each entry's sign a bit (32 to a word, entry `e` bit `e % 32` of word
/// `e / 32`), its exponent a byte, its fraction 3 bytes (low byte first, the top bit 0). Each lane unpacks its
/// operands to floats, sums their products as `fma` (each rounded once), and packs its result the same way, the
/// sign bits of a row a ballot of its 32 lanes. The result's bits are a 32-bit `fma` product's.
#[test]
fn a_matrix_product_of_split_floats_is_a_floating_one() {
    const N: usize = 32;
    let (p, k) = split_floats();
    // Fractions that use all 23 bits, both signs, exponents around 1.
    let float = |x: usize, salt: u32| {
        let h = (x as u32).wrapping_mul(0x9e37_79b9).wrapping_add(salt).rotate_left(13).wrapping_mul(0x85eb_ca6b);
        f32::from_bits((h & 0x807f_ffff) | ((124 + (h >> 23) % 6) << 23))
    };
    let a: Vec<f32> = (0..N * N).map(|x| float(x, 1)).collect();
    let b: Vec<f32> = (0..N * N).map(|x| float(x, 2)).collect();
    let mut want = vec![0u32; N * N];
    for i in 0..N {
        for j in 0..N {
            want[i * N + j] = (0..N).fold(0f32, |s, k| a[i * N + k].mul_add(b[k * N + j], s)).to_bits();
        }
    }
    let split = |v: &[f32]| {
        let mut sg = vec![0u32; v.len() / 32];
        let (mut ex, mut mt) = (Vec::new(), Vec::new());
        for (e, f) in v.iter().enumerate() {
            let r = f.to_bits();
            sg[e / 32] |= (r >> 31) << (e % 32);
            ex.push((r >> 23) as u8);
            mt.extend_from_slice(&(r & 0x7f_ffff).to_le_bytes()[..3]);
        }
        (sg, ex, mt)
    };
    let ((asg, aex, amt), (bsg, bex, bmt)) = (split(&a), split(&b));
    let run = |k: &super::vector::Kernel, exec| {
        let (mut csg, mut cex, mut cmt) = (vec![0u32; N], vec![0u8; N * N], vec![0u8; 3 * N * N]);
        let ptr = |p: *const u8| super::run::Arg::Bytes((p as u64).to_le_bytes().to_vec());
        let args = [
            ptr(asg.as_ptr().cast()), ptr(aex.as_ptr()), ptr(amt.as_ptr()),
            ptr(bsg.as_ptr().cast()), ptr(bex.as_ptr()), ptr(bmt.as_ptr()),
            ptr(csg.as_mut_ptr().cast()), ptr(cex.as_mut_ptr()), ptr(cmt.as_mut_ptr()),
            super::run::Arg::Bytes(vec![0; 8]), super::run::Arg::Bytes(vec![0; 4]),
        ];
        super::run::run(&p, k, &args, super::run::Launch { grid: [1, 1, 1], block: [32, 32, 1], local: 0, resident: 1, exec }).unwrap_or_else(|e| panic!("{exec:?}: {}", e.0));
        (0..N * N)
            .map(|e| ((csg[e / 32] >> (e % 32)) & 1) << 31 | u32::from(cex[e]) << 23 | u32::from_le_bytes([cmt[3 * e], cmt[3 * e + 1], cmt[3 * e + 2], 0]))
            .collect::<Vec<u32>>()
    };
    assert_eq!(run(&k, super::run::Exec::Interpret), want, "the interpreter");
    let fibers = super::fiber::prepared();
    // 0: the width its registers' pressure chooses.
    for w in [0u32, 1, 2, 4, 8, 16, 32] {
        let (c, _) = super::cl::compile(&ssa_of(&p, &k), &k.name, w, &super::exec::places()).unwrap();
        let at = super::vector::Kernel::from_bytes(&k.to_bytes()).unwrap();
        let _ = at.cl.set(Ok(c));
        assert_eq!(run(&at, super::run::Exec::Ssa), want, "the compiled SSA at width {w}");
        // A development measurement (`RERAIL_UKL_VEC_BENCH`): the least of 50 launches.
        if std::env::var("RERAIL_UKL_VEC_BENCH").is_ok() {
            let best = (0..50)
                .map(|_| {
                    let t = std::time::Instant::now();
                    run(&at, super::run::Exec::Ssa);
                    t.elapsed().as_secs_f64() * 1e6
                })
                .fold(f64::MAX, f64::min);
            eprintln!("BENCH t_mms w{w}: {best:.1} us a launch");
        }
    }
    // One SIMD group's code, its chunks a loop of it: no fiber.
    assert_eq!(super::fiber::prepared(), fibers, "fibers prepared for a group with no barrier");
}

/// A compiled function's counted loop (machine code as text, `compile_listed`): from the block of its first fused
/// multiply-add to its back edge, the jumps between blocks left out.
#[cfg(target_arch = "aarch64")]
fn fma_loop(code: &str) -> Vec<&str> {
    let lines: Vec<&str> = code.lines().collect();
    let fm = lines.iter().position(|l| l.trim_start().starts_with("fmadd ") || l.trim_start().starts_with("fmla ")).expect("a multiply-add");
    let start = (0..fm).rev().find(|&i| lines[i].starts_with("block")).expect("its block");
    let end = (fm..lines.len()).find(|&i| lines[i].trim_start().starts_with("cbnz ")).expect("its back edge");
    lines[start + 1..=end].iter().copied().filter(|l| l.starts_with("  ") && !l.trim_start().starts_with("b label")).collect()
}

/// The split-float matrix product's loop at each width is vector code as written by hand:
/// - nothing in the stack: its constants and accumulators are in registers (one sign multiplier for every 4 lanes,
///   one swizzle pattern for each window offset, no pattern for exponent bytes);
/// - B's sign word (one for the SIMD group: its lanes' index over 32) loaded once and shifted as a scalar;
/// - each 4 lanes' fraction one swizzle (`tbl`) of a window of B's bytes, its exponents a widening (`uxtl`) of a
///   window of 16 (under 16 lanes, where registers are left, a swizzle): B's bytes are never loaded one at a time;
/// - A's fraction bytes loads at offsets 1 apart from one register;
/// - at 1 lane, each sign bit's shift a shift of the count the source masks (`x & 31`), with no mask of its own;
/// - no zero-extension of a uniform value already zero-extended (`mov w, w`): A's bytes, as loaded, widened and
///   shifted to their places;
/// - the counter up to 0, tested at the loop's end with no compare;
/// - fewer instructions a lane at each wider width.
///
/// AArch64's code.
#[test]
#[cfg(target_arch = "aarch64")]
fn the_split_float_products_loop_is_vector_code() {
    let (p, k) = split_floats();
    let ssa = ssa_of(&p, &k);
    let mut last = f64::MAX;
    for w in [1u32, 2, 4, 8, 16, 32] {
        let (c, _) = super::cl::compile_listed(&ssa, &k.name, w, &super::exec::places()).unwrap();
        let code = c.listing.last().expect("the kernel's code for a chunk whose lanes all run");
        let body = fma_loop(code);
        let count = |op: &str| body.iter().filter(|l| l.trim_start().starts_with(op)).count();
        let text = body.join("\n");
        assert!(!text.contains("[sp"), "w{w}: the loop reads or writes the stack:\n{text}");
        let movs: Vec<&&str> = body.iter().filter(|l| l.trim_start().starts_with("mov w")).collect();
        assert!(movs.is_empty(), "w{w}: zero-extensions {movs:?}:\n{text}");
        let per = body.len() as f64 / f64::from(w);
        assert!(per < last, "w{w}: {per:.2} instructions a lane, against {last:.2} at half the width:\n{text}");
        last = per;
        // A's bytes: its exponent and its 3 fraction bytes, the fraction's from one register at offsets k, k+1, k+2.
        let at: Vec<(String, i64)> = body
            .iter()
            .filter_map(|l| {
                let r = l.trim_start().strip_prefix("ldrb ")?;
                let (base, off) = r.split_once("[")?.1.trim_end_matches(']').split_once(", #")?;
                Some((base.to_string(), off.parse().ok()?))
            })
            .collect();
        assert!(
            at.iter().any(|(b, o)| at.contains(&(b.clone(), o + 1)) && at.contains(&(b.clone(), o + 2))),
            "w{w}: A's fraction bytes are not loaded at offsets from one register:\n{text}"
        );
        if w == 1 {
            let masks = body.iter().filter(|l| l.trim_start().starts_with("and ") && l.ends_with(", #31")).count();
            assert_eq!(masks, 2, "w1: the shifts' counts masked again:\n{text}");
        }
        if w >= 2 {
            assert_eq!(count("ldrb "), 4, "w{w}: B's bytes loaded one at a time:\n{text}");
        }
        if w >= 4 {
            let tbl = if w >= 16 { w / 4 } else { 2 * w / 4 };
            assert_eq!(count("tbl "), tbl as usize, "w{w}: a swizzle for each 4 lanes' fraction (and exponents, under 16 lanes):\n{text}");
            assert_eq!(count("uxtl") > 0, w >= 16, "w{w}: the exponent bytes a widening at 16 lanes and more:\n{text}");
            assert_eq!(count("mul "), w as usize / 4, "w{w}: the sign bits' products:\n{text}");
            assert_eq!(count("ushl "), 0, "w{w}: the sign word (one for the SIMD group) shifted as a vector:\n{text}");
        }
        // The back edge: a test against 0 of the counter, which the loop adds 1 to (no compare).
        let br = body[body.len() - 1].trim_start();
        let reg = br.strip_prefix("cbnz ").and_then(|r| r.split(',').next()).unwrap_or_else(|| panic!("w{w}: the loop's end:\n{br}\nthe loop:\n{text}"));
        assert!(body.iter().any(|l| l.trim_start().starts_with(&format!("add {reg}, {reg}, #1"))), "w{w}: the counter {reg}'s increment:\n{text}");
        assert_eq!(count("cmp "), 0, "w{w}: no compare for the back edge:\n{text}");
    }
}

/// Bytes and 16-bit lanes next to each other (each lane's the next), unsigned and signed, and `or`s of a record's
/// bytes each shifted to its place by a multiple of 8 (a 32-bit word of 4 bytes, 24 bits of 3 in another order, a
/// word of two 16-bit halves), and an `or` whose bytes overlap (one byte twice, at 0 and 8; two at 0; one shifted
/// by 4): at every width, as the interpreter's.
#[test]
fn next_bytes_and_records_bytes_ored_are_each_lanes() {
    let text = "#include <ukl/memory.h>\n#include <ukl/group.h>\n\
UKL_DEFINE_KERNEL(rule, t_rec,\n\
                  ROBUFFER, uint8_t, ub, \"[256]\",\n\
                  ROBUFFER, int8_t, sb, \"[256]\",\n\
                  ROBUFFER, uint16_t, uh, \"[128]\",\n\
                  ROBUFFER, int16_t, sh, \"[128]\",\n\
                  ROBUFFER, uint8_t, rec, \"[256]\",\n\
                  RWBUFFER, uint32_t, out, \"[512]\",\n\
                  LID0,     uint32_t, lid, )\n\
{\n\
    out[lid] = (uint32_t)ub[lid] * 3u;\n\
    out[64u + lid] = (uint32_t)((int32_t)sb[lid] * 5);\n\
    out[128u + lid] = (uint32_t)uh[lid] + 1u;\n\
    out[192u + lid] = (uint32_t)((int32_t)sh[lid] - 7);\n\
    out[256u + lid] = (uint32_t)rec[4u * lid] | ((uint32_t)rec[4u * lid + 1u] << 8) | ((uint32_t)rec[4u * lid + 2u] << 16) | ((uint32_t)rec[4u * lid + 3u] << 24);\n\
    out[320u + lid] = ((uint32_t)rec[3u * lid + 2u] << 16) | (uint32_t)rec[3u * lid] | ((uint32_t)rec[3u * lid + 1u] << 8);\n\
    out[384u + lid] = (uint32_t)rec[2u * lid] | ((uint32_t)rec[2u * lid] << 8) | ((uint32_t)rec[2u * lid + 1u] << 4) | (uint32_t)rec[2u * lid + 1u];\n\
    out[448u + lid] = (uint32_t)uh[2u * lid] | ((uint32_t)uh[2u * lid + 1u] << 16);\n\
}\n";
    let src = super::source("/<kernels>/rule.uglykl", text, &[]).unwrap();
    let tape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &tape).unwrap_or_else(|e| panic!("{e}"));
    let k = super::vector::vectorize(&p, p.kernel("t_rec").unwrap()).unwrap_or_else(|e| panic!("{}", e.0));
    let h = |x: u32, salt: u32| x.wrapping_mul(0x9e37_79b9).wrapping_add(salt).rotate_left(11).wrapping_mul(0x85eb_ca6b);
    let ub: Vec<u8> = (0..256).map(|x| (h(x, 1) >> 24) as u8).collect();
    let sb: Vec<i8> = (0..256).map(|x| (h(x, 2) >> 24) as i8).collect();
    let uh: Vec<u16> = (0..128).map(|x| (h(x, 3) >> 16) as u16).collect();
    let sh: Vec<i16> = (0..128).map(|x| (h(x, 4) >> 16) as i16).collect();
    let rec: Vec<u8> = (0..256).map(|x| (h(x, 5) >> 24) as u8).collect();
    let mut want = vec![0u32; 512];
    for l in 0..64usize {
        let r = |i: usize| u32::from(rec[i]);
        want[l] = u32::from(ub[l]) * 3;
        want[64 + l] = (i32::from(sb[l]) * 5) as u32;
        want[128 + l] = u32::from(uh[l]) + 1;
        want[192 + l] = (i32::from(sh[l]) - 7) as u32;
        want[256 + l] = u32::from_le_bytes([rec[4 * l], rec[4 * l + 1], rec[4 * l + 2], rec[4 * l + 3]]);
        want[320 + l] = r(3 * l + 2) << 16 | r(3 * l) | r(3 * l + 1) << 8;
        want[384 + l] = r(2 * l) | r(2 * l) << 8 | r(2 * l + 1) << 4 | r(2 * l + 1);
        want[448 + l] = u32::from(uh[2 * l]) | u32::from(uh[2 * l + 1]) << 16;
    }
    let run = |k: &super::vector::Kernel, exec| {
        let mut out = vec![0u32; 512];
        let ptr = |p: *const u8| super::run::Arg::Bytes((p as u64).to_le_bytes().to_vec());
        let args = [
            ptr(ub.as_ptr()), ptr(sb.as_ptr().cast()), ptr(uh.as_ptr().cast()), ptr(sh.as_ptr().cast()), ptr(rec.as_ptr()),
            ptr(out.as_mut_ptr().cast()), super::run::Arg::Bytes(vec![0; 8]), super::run::Arg::Bytes(vec![0; 4]),
        ];
        super::run::run(&p, k, &args, super::run::Launch { grid: [1, 1, 1], block: [64, 1, 1], local: 0, resident: 1, exec }).unwrap_or_else(|e| panic!("{exec:?}: {}", e.0));
        out
    };
    assert_eq!(run(&k, super::run::Exec::Interpret), want, "the interpreter");
    let ssa = ssa_of(&p, &k);
    for w in [1u32, 2, 4, 8, 16, 32] {
        let (c, _) = super::cl::compile_listed(&ssa, &k.name, w, &super::exec::places()).unwrap();
        // At 16 lanes and more, each 4 lanes' swizzles: one for each record's word (the 4 bytes', the 3 bytes', the
        // two halves'), and the overlapping bytes' three (the byte at 0 and 8 one; the other byte's two loads, the one
        // shifted by 4 and the one at 0, each its own). The lanes next to each other are widenings, no swizzle.
        if w >= 16 && cfg!(target_arch = "aarch64") {
            let code = c.listing.last().unwrap();
            let tbl = code.lines().filter(|l| l.trim_start().starts_with("tbl ")).count();
            assert_eq!(tbl, 6 * w as usize / 4, "w{w}: the swizzles:\n{code}");
        }
        let at = super::vector::Kernel::from_bytes(&k.to_bytes()).unwrap();
        let _ = at.cl.set(Ok(c));
        assert_eq!(run(&at, super::run::Exec::Ssa), want, "the compiled SSA at width {w}");
    }
}

/// Lanes of 1 and 2 bytes some bytes apart, as windows of their bytes and shuffles: signed bytes 3 apart, 2-byte
/// lanes 4 apart; and stores of two of each 3 bytes, which are never whole elements, so each lane's go as they are
/// (the third byte of each kept). At every width, as a lane at a time would.
#[test]
fn byte_lanes_some_bytes_apart_are_read_and_written_as_each_lanes() {
    let text = "#include <ukl/memory.h>\n#include <ukl/group.h>\n\
UKL_DEFINE_KERNEL(rule, t_bytes,\n\
                  ROBUFFER, int8_t, src, \"[256]\",\n\
                  ROBUFFER, int16_t, hs, \"[128]\",\n\
                  RWBUFFER, uint8_t, dst, \"[256]\",\n\
                  RWBUFFER, uint32_t, out, \"[64]\",\n\
                  LID0,     uint32_t, lid, )\n\
{\n\
    int32_t a = src[3u * lid + 1u];\n\
    int32_t h = hs[2u * lid];\n\
    dst[3u * lid] = (uint8_t)(a + h);\n\
    dst[3u * lid + 2u] = (uint8_t)(h >> 8);\n\
    out[lid] = (uint32_t)(a * 65536 + h);\n\
}\n";
    let src = super::source("/<kernels>/rule.uglykl", text, &[]).unwrap();
    let tape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &tape).unwrap_or_else(|e| panic!("{e}"));
    let k = super::vector::vectorize(&p, p.kernel("t_bytes").unwrap()).unwrap_or_else(|e| panic!("{}", e.0));
    let bytes: Vec<i8> = (0..256u32).map(|x| (x.wrapping_mul(0x9e37_79b9) >> 24) as i8).collect();
    let halves: Vec<i16> = (0..128u32).map(|x| (x.wrapping_mul(0x85eb_ca6b) >> 16) as i16).collect();
    let mut want_dst = vec![0xa5u8; 256];
    let mut want_out = vec![0u32; 64];
    for l in 0..64usize {
        let (a, h) = (i32::from(bytes[3 * l + 1]), i32::from(halves[2 * l]));
        want_dst[3 * l] = (a + h) as u8;
        want_dst[3 * l + 2] = (h >> 8) as u8;
        want_out[l] = (a * 65536 + h) as u32;
    }
    let run = |k: &super::vector::Kernel, exec| {
        let (mut dst, mut out) = (vec![0xa5u8; 256], vec![0u32; 64]);
        let ptr = |p: *const u8| super::run::Arg::Bytes((p as u64).to_le_bytes().to_vec());
        let args = [ptr(bytes.as_ptr().cast()), ptr(halves.as_ptr().cast()), ptr(dst.as_mut_ptr()), ptr(out.as_mut_ptr().cast()), super::run::Arg::Bytes(vec![0; 8]), super::run::Arg::Bytes(vec![0; 4])];
        super::run::run(&p, k, &args, super::run::Launch { grid: [1, 1, 1], block: [64, 1, 1], local: 0, resident: 1, exec }).unwrap_or_else(|e| panic!("{exec:?}: {}", e.0));
        (dst, out)
    };
    assert_eq!(run(&k, super::run::Exec::Interpret), (want_dst.clone(), want_out.clone()), "the interpreter");
    for w in [1u32, 2, 4, 8, 16, 32] {
        let (c, _) = super::cl::compile(&ssa_of(&p, &k), &k.name, w, &super::exec::places()).unwrap();
        let at = super::vector::Kernel::from_bytes(&k.to_bytes()).unwrap();
        let _ = at.cl.set(Ok(c));
        assert_eq!(run(&at, super::run::Exec::Ssa), (want_dst.clone(), want_out.clone()), "the compiled SSA at width {w}");
    }
}

/// A floating `a * a - b` is contracted to one multiply-add, rounded once (OpenCL C's `FP_CONTRACT`), on the
/// interpreter and the compiled SSA alike: with `a = 1 + 2^-12` and `b = 1 + 2^-11` it is `2^-24`, where rounding the
/// product first (to `b`) would give 0. Also `+=` of a product, and `fma` called by name.
#[test]
fn a_floating_multiply_add_is_rounded_once() {
    let text = "#include <ukl/memory.h>\n#include <ukl/group.h>\nUKL_DEFINE_KERNEL(rule, t_fma,\n                  ROBUFFER, float, a, \"[32]\",\n                  ROBUFFER, float, b, \"[32]\",\n                  RWBUFFER, float, c, \"[96]\",\n                  LID0,     uint32_t, j, )\n{\n    c[j] = a[j] * a[j] - b[j];\n    float s = -b[j];\n    s += a[j] * a[j];\n    c[32u + j] = s;\n    c[64u + j] = __ukl_fma(a[j], a[j], -b[j]);\n}\n";
    let src = super::source("/<kernels>/rule.uglykl", text, &[]).unwrap();
    let tape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &tape).unwrap_or_else(|e| panic!("{e}"));
    let k = super::vector::vectorize(&p, p.kernel("t_fma").unwrap()).unwrap_or_else(|e| panic!("{}", e.0));
    let a = [1.0f32 + 2f32.powi(-12); 32];
    let b = [1.0f32 + 2f32.powi(-11); 32];
    assert_eq!(a[0] * a[0] - b[0], 0.0, "rounded twice");
    let want = vec![2f32.powi(-24); 96];
    let run = |k: &super::vector::Kernel, exec| {
        let mut c = vec![0f32; 96];
        let ptr = |p: *const f32| super::run::Arg::Bytes((p as u64).to_le_bytes().to_vec());
        let args = [ptr(a.as_ptr()), ptr(b.as_ptr()), ptr(c.as_mut_ptr()), super::run::Arg::Bytes(vec![0; 8]), super::run::Arg::Bytes(vec![0; 4])];
        super::run::run(&p, k, &args, super::run::Launch { grid: [1, 1, 1], block: [32, 1, 1], local: 0, resident: 1, exec }).unwrap_or_else(|e| panic!("{exec:?}: {}", e.0));
        c
    };
    assert_eq!(run(&k, super::run::Exec::Interpret), want, "the interpreter");
    assert_eq!(run(&k, super::run::Exec::Jit), want, "the JIT");
    for w in [1u32, 2, 4, 8, 16, 32] {
        let (c, _) = super::cl::compile(&ssa_of(&p, &k), &k.name, w, &super::exec::places()).unwrap();
        let at = super::vector::Kernel::from_bytes(&k.to_bytes()).unwrap();
        let _ = at.cl.set(Ok(c));
        assert_eq!(run(&at, super::run::Exec::Ssa), want, "the compiled SSA at width {w}");
    }
}

/// A compiled function's reads and writes back of one address (machine code as text): in a block, an `ldr` from a
/// register's address and a `str` to it with no write of the register between.
#[cfg(target_arch = "aarch64")]
fn read_modify_writes(code: &str) -> usize {
    let reg = |r: &str| r.trim().trim_start_matches(['x', 'w']).to_string();
    let mut n = 0;
    for block in code.split("\nblock") {
        let mut loaded = std::collections::HashSet::new();
        for l in block.lines().map(str::trim_start) {
            let Some((op, rest)) = l.split_once(' ') else { continue };
            let addr = rest.split_once(", [").and_then(|(_, a)| a.strip_suffix(']')).filter(|a| !a.starts_with("sp") && !a.contains(',')).map(reg);
            match (op, addr) {
                ("str", Some(a)) if loaded.contains(&a) => n += 1,
                ("str", _) => {}
                (_, a) => {
                    // A load's address, then its destination written (its own address too, if the same register).
                    if let (Some(a), true) = (a, op == "ldr") {
                        loaded.insert(a);
                    }
                    if let Some(d) = rest.split(',').next() {
                        loaded.remove(&reg(d));
                    }
                }
            }
        }
    }
    n
}

/// The nearest ancestors' kernel (`nearest_jump`, the packed transducer's, decisions 0038 and 0040), the simplest of
/// the engine's kernels, compiled as written by hand: its `ukl_atomic_load` (OpenCL 1.2's `atomic_or(p, 0)`) is each
/// lane's load, its `ukl_atomic_store` (an `atomic_xchg` whose old value no one reads) each lane's store, and its
/// `ukl_atomic_max` of the lanes' steps at one address the lanes' maximum and one atomic: the code reads and writes
/// back one address once, the maximum's. Each cell's answer, on the interpreter and the compiled SSA at every width,
/// is its nearest strict ancestor in its set.
#[test]
fn the_nearest_kernels_atomics_are_loads_stores_and_one_maximum() {
    let text = include_str!("../../device_metal/src/code_rule_dsl/transducer/packed/nearest.uglykl");
    let src = super::source("/<kernels>/nearest.uglykl", text, &[]).unwrap();
    let tape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &tape).unwrap_or_else(|e| panic!("{e}"));
    let k = super::vector::vectorize(&p, p.kernel("nearest_jump").unwrap()).unwrap_or_else(|e| panic!("{}", e.0));
    // 4 sets of a binary tree of 16 nodes (node i's parent (i - 1) / 2); set s holds the nodes i with i % (s + 2) == 0.
    const NODES: u32 = 16;
    const FINAL: u32 = 0x8000_0000;
    let parent = |i: u32| (i > 0).then(|| (i - 1) / 2);
    let member = |s: u32, i: u32| i.is_multiple_of(s + 2);
    let (mut start, mut want) = (Vec::new(), Vec::new());
    for s in 0..4u32 {
        for i in 0..NODES {
            start.push(match parent(i) {
                None => u32::MAX,
                Some(q) if member(s, q) => FINAL | q,
                Some(q) => q,
            });
            let mut a = parent(i);
            while let Some(q) = a.filter(|&q| !member(s, q)) {
                a = parent(q);
            }
            want.push(a.map_or(u32::MAX, |q| FINAL | q));
        }
    }
    let run = |k: &super::vector::Kernel, exec| {
        let mut state = start.clone();
        let mut stats = [0u32; 1];
        let ptr = |p: *mut u32| super::run::Arg::Bytes((p as u64).to_le_bytes().to_vec());
        let args_of: Vec<u8> = [NODES, 4 * NODES, 0, 0].iter().flat_map(|x| x.to_le_bytes()).collect();
        let args = [ptr(state.as_mut_ptr()), ptr(stats.as_mut_ptr()), super::run::Arg::Bytes(args_of), super::run::Arg::Bytes(vec![0; 8]), super::run::Arg::Bytes(vec![0; 4])];
        super::run::run(&p, k, &args, super::run::Launch { grid: [2, 1, 1], block: [32, 1, 1], local: 0, resident: 1, exec }).unwrap_or_else(|e| panic!("{exec:?}: {}", e.0));
        assert!((1..=4).contains(&stats[0]), "{exec:?}: the most steps a cell took, {}", stats[0]);
        state
    };
    assert_eq!(run(&k, super::run::Exec::Interpret), want, "the interpreter");
    let ssa = ssa_of(&p, &k);
    // Its arguments' struct (read only, as its inner function's `const` parameter) read where the launch put it.
    let frame: Vec<_> = ssa.funcs[0].insts.iter().filter(|i| matches!(i.op, super::ssa::O::FrameAddr | super::ssa::O::Copy)).map(|i| i.op).collect();
    assert!(frame.is_empty(), "the kernel reads its lanes' frames: {frame:?}\n{}", ssa.listing());
    // Its fields read once, at the entry, as values: the struct is the third argument.
    let f = &ssa.funcs[0];
    let mut of_args: Vec<super::ssa::V> = (0..f.insts.len() as super::ssa::V).filter(|&x| f.inst(x).op == super::ssa::O::Arg && f.inst(x).a == 2).collect();
    for x in 0..f.insts.len() as super::ssa::V {
        if f.inst(x).op == super::ssa::O::Bin && of_args.contains(&f.inst(x).a) {
            of_args.push(x);
        }
    }
    let fields: Vec<super::ssa::V> = (0..f.insts.len() as super::ssa::V).filter(|&x| f.inst(x).op == super::ssa::O::Load && of_args.contains(&f.inst(x).a)).collect();
    assert!(!fields.is_empty() && fields.iter().all(|x| f.blocks[0].insts.contains(x)), "the struct's fields {fields:?} read past the entry:\n{}", ssa.listing());
    // An inlined function's parameter is its call's argument in every lane: no address is chosen by lanes (the
    // source chooses none), so `stats`' address is uniform.
    let chosen: Vec<_> = (0..f.insts.len() as super::ssa::V).filter(|&x| f.inst(x).op == super::ssa::O::Select && f.inst(x).m == super::k::M::PTR).collect();
    assert!(chosen.is_empty(), "addresses chosen by lanes {chosen:?}:\n{}", ssa.listing());
    // The loop's `steps < args.nodes`, which every running lane agrees on, an operand of `&&` with a lane's own
    // `(v & FINAL) == 0`: a compare in lanes, not the first running lane's `steps` taken (a horizontal operation each
    // round) and the compare's bool made a mask again.
    let firsts: Vec<_> = (0..f.insts.len() as super::ssa::V).filter(|&x| f.inst(x).op == super::ssa::O::First).collect();
    assert!(firsts.is_empty(), "values taken from the first running lane {firsts:?}:\n{}", ssa.listing());
    // `w`'s load set in the running lanes, then `v` to it: one select each, neither reading through the other.
    let sel = |x: super::ssa::V| f.inst(x).op == super::ssa::O::Select;
    let chained: Vec<_> = (0..f.insts.len() as super::ssa::V).filter(|&x| sel(x) && [f.inst(x).b, f.inst(x).c].iter().any(|&y| sel(y) && f.inst(y).a == f.inst(x).a)).collect();
    assert!(chained.is_empty(), "selects of selects under one mask {chained:?}:\n{}", ssa.listing());
    for w in [1u32, 2, 4, 8, 16, 32] {
        let (c, _) = super::cl::compile(&ssa, &k.name, w, &super::exec::places()).unwrap();
        let at = super::vector::Kernel::from_bytes(&k.to_bytes()).unwrap();
        let _ = at.cl.set(Ok(c));
        assert_eq!(run(&at, super::run::Exec::Ssa), want, "the compiled SSA at width {w}");
        #[cfg(target_arch = "aarch64")]
        {
            let (c, _) = super::cl::compile_listed(&ssa, &k.name, w, &super::exec::places()).unwrap();
            let code = c.listing.last().expect("the kernel's code for a chunk whose lanes all run");
            assert!(read_modify_writes(code) <= 1, "w{w}: {} addresses read and written back:\n{code}", read_modify_writes(code));
            // A branch on whether a lane is on: a test of the mask's lanes, not of a bool made of them.
            let lines: Vec<&str> = code.lines().map(str::trim_start).collect();
            let remade = lines.windows(3).filter(|l| l[0].starts_with("cset ") && l[1].starts_with("uxtb ") && l[2].starts_with("cbnz ")).count();
            assert!(w < 4 || remade == 0, "w{w}: {remade} branches on a bool made of the mask's lanes:\n{code}");
            // A compare's lanes as a mask: the compare's own, not one made again of its bool.
            let again = lines.windows(2).filter(|l| l[0].starts_with("ushr v") && l[0].ends_with("#31") && l[1].starts_with("cmeq v") && l[1].ends_with("#0")).count();
            assert!(w < 4 || again == 0, "w{w}: {again} masks made again of a compare's bools:\n{code}");
            // A gather of `state[base + v]` as written by hand: each lane's 32-bit index out of its vector, scaled and
            // extended into its address (`ldr w, [x, w, uxtw #2]`, or for a load into its lane, `ld1 { v.s[k] }, [x]`,
            // `add x, x, w, uxtw #2`, `lsl 2` of an index `umov` zero-extended), and a store's lanes the same: no lane's
            // 64-bit address made in vectors.
            let scaled = lines
                .iter()
                .map(|l| l.to_lowercase())
                .filter(|l| (l.starts_with("ldr w") && l.ends_with(", uxtw #2]")) || (l.starts_with("add x") && (l.ends_with(", uxtw #2") || l.ends_with(", lsl 2"))))
                .count();
            let widened = lines.iter().filter(|l| l.starts_with("shl v") && l.contains(".2d")).count();
            assert!(w < 4 || (scaled >= w as usize && widened == 0), "w{w}: {scaled} scaled lane loads, {widened} indexes scaled to addresses in vectors:\n{code}");
            // The thread's `cell` (its global id, a `uint32_t`) made as 32-bit lanes: no 64-bit lanes narrowed to it.
            let wide = lines.iter().filter(|l| l.starts_with("add v") && l.contains(".2d")).count();
            assert!(w < 4 || wide == 0, "w{w}: {wide} sums in 64-bit lanes:\n{code}");
        }
    }
}

/// A kernel's struct of arguments passed by value to inlined functions: one that only reads its copy reads the
/// launch's bytes where they are, one that writes its copy gets a copy (in each lane's frame), so the struct the
/// others read is as launched. On the interpreter and the compiled SSA at every width.
#[test]
fn a_struct_argument_is_read_in_place_unless_its_copy_is_written() {
    let text = "#include <ukl/backend.h>\n#include <ukl/memory.h>\n\
        typedef struct P { uint32_t a, b; } P;\nUKL_REFLECT_STRUCT(P, a, b)\n\
        UKL_INLINE uint32_t bumped(P p, uint32_t x) { p.a += x; return p.a * p.b; }\n\
        UKL_INLINE uint32_t total(P p) { return p.a + p.b; }\n\
        UKL_DEFINE_KERNEL(rule, t_args,\n               RWBUFFER, uint32_t, out, \"[64]\",\n               ARGS,     P,        args, ,\n               GID0,     uint32_t, lid, )\n\
        {\n    out[lid] = bumped(args, lid) + total(args) + args.a;\n}\n";
    let src = super::source("/<kernels>/rule.uglykl", text, &[]).unwrap();
    let tape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &tape).unwrap_or_else(|e| panic!("{e}"));
    let k = super::vector::vectorize(&p, p.kernel("t_args").unwrap()).unwrap_or_else(|e| panic!("{}", e.0));
    let want: Vec<u32> = (0..64u32).map(|l| (5 + l) * 7 + 12 + 5).collect();
    let run = |k: &super::vector::Kernel, exec| {
        let mut out = vec![0u32; 64];
        let args = [
            super::run::Arg::Bytes((out.as_mut_ptr() as u64).to_le_bytes().to_vec()),
            super::run::Arg::Bytes([5u32, 7].iter().flat_map(|x| x.to_le_bytes()).collect()),
            super::run::Arg::Bytes(vec![0; 8]),
            super::run::Arg::Bytes(vec![0; 4]),
        ];
        super::run::run(&p, k, &args, super::run::Launch { grid: [2, 1, 1], block: [32, 1, 1], local: 0, resident: 1, exec }).unwrap_or_else(|e| panic!("{exec:?}: {}", e.0));
        out
    };
    assert_eq!(run(&k, super::run::Exec::Interpret), want, "the interpreter");
    let ssa = ssa_of(&p, &k);
    let copies = ssa.funcs[0].insts.iter().filter(|i| i.op == super::ssa::O::Copy).count();
    assert_eq!(copies, 1, "one copy, the one `bumped` writes:\n{}", ssa.listing());
    for w in [1u32, 2, 4, 8, 16, 32] {
        let (c, _) = super::cl::compile(&ssa, &k.name, w, &super::exec::places()).unwrap();
        let at = super::vector::Kernel::from_bytes(&k.to_bytes()).unwrap();
        let _ = at.cl.set(Ok(c));
        assert_eq!(run(&at, super::run::Exec::Ssa), want, "the compiled SSA at width {w}");
    }
}

/// The nearest ancestors' kernel as Rust (`rs.rs`), at 8 lanes: written from its vector tape, it is the checked-in
/// module of `rerail-ukl-aot` (whose tests run it against a scalar and a hand-vectorized version). `UKL_RS_WRITE=1`
/// writes it again.
#[test]
fn the_nearest_kernels_rust_is_the_checked_in_one() {
    let text = include_str!("../../device_metal/src/code_rule_dsl/transducer/packed/nearest.uglykl");
    let src = super::source("/<kernels>/nearest.uglykl", text, &[]).unwrap();
    let tape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &tape).unwrap_or_else(|e| panic!("{e}"));
    let k = super::vector::vectorize(&p, p.kernel("nearest_jump").unwrap()).unwrap_or_else(|e| panic!("{}", e.0));
    let rust = super::rs::kernel(&p, &k, 8).unwrap_or_else(|e| panic!("{}\n{}", e.0, super::k::View::new(&k.tape).listing()));
    let at = concat!(env!("CARGO_MANIFEST_DIR"), "/../ukl_aot/src/nearest_jump_w8.rs");
    if std::env::var_os("UKL_RS_WRITE").is_some() {
        std::fs::write(at, &rust).unwrap();
    }
    let kept = std::fs::read_to_string(at).unwrap_or_default();
    assert!(kept == rust, "{at} is not the kernel's Rust (UKL_RS_WRITE=1 writes it):\n{rust}");
}

/// The nearest kernel's Rust masks only where its lanes part (decision 0567 step 3, as the SSA's printer keeps it):
/// - a group's chunks of 8 threads all run: a chunk past the group's last thread is the one of some lanes (1);
/// - a test of a mask's lanes is a test of its bits, no reduction (2);
/// - its accesses of `state` each running lane's atomic, its maximum at one address one atomic of the running lanes'
///   largest (3);
/// - a chunk whose lanes all return runs nothing after (4).
#[test]
fn the_nearest_kernels_rust_masks_only_where_its_lanes_part() {
    let text = include_str!("../../device_metal/src/code_rule_dsl/transducer/packed/nearest.uglykl");
    let src = super::source("/<kernels>/nearest.uglykl", text, &[]).unwrap();
    let tape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &tape).unwrap_or_else(|e| panic!("{e}"));
    let k = super::vector::vectorize(&p, p.kernel("nearest_jump").unwrap()).unwrap_or_else(|e| panic!("{}", e.0));
    let rust = super::rs::kernel(&p, &k, 8).unwrap_or_else(|e| panic!("{}", e.0));
    let lines: Vec<&str> = rust.lines().collect();
    // (1) Full chunks, then the group's last threads.
    assert!(rust.contains("if lid0 + 8 <= n {") && rust.contains("b0_nearest_jump_f(cx);") && rust.contains("b0_nearest_jump_p(cx, clt_r(iota(lid0), splat(n)));"), "no chunks of all lanes:\n{rust}");
    assert!(rust.matches("unsafe fn b0_nearest_jump_f(").count() == 1, "one function of all lanes:\n{rust}");
    // (2) Mask tests of the mask's bits.
    assert!(rust.contains("use rerail_ukl_lanes::neon::w8::*;") && !own_code(&rust).contains("minv(&") && !own_code(&rust).contains("vmaxvq_u32(vorrq_u32"), "mask tests by reductions:\n{rust}");
    // (3) The thread's own cell's loads and store, each lane's atomic; the maximum, one atomic.
    assert!(rust.contains(".load(Relaxed)") && rust.contains(".swap("), "the cells' accesses not atomics:\n{rust}");
    assert!(rust.matches(".fetch_max(t, Relaxed)").count() == 2, "the maximum not one atomic of the lanes' largest in each function:\n{rust}");
    // (4) A chunk whose lanes all return runs nothing after.
    let after: Vec<&[&str]> = lines.windows(2).filter(|w| w[0].trim() == "return;" && !w[1].trim().starts_with('}')).collect();
    assert!(after.is_empty(), "statements after a return: {after:?}\n{rust}");
}

/// `mix.uglykl` (rerail-ukl-aot's test kernel) as Rust at 8 lanes, checked in as `nearest` is.
fn mix_rust() -> String {
    let text = include_str!("../../ukl_aot/kernels/mix.uglykl");
    let src = super::source("/<kernels>/mix.uglykl", text, &[]).unwrap();
    let tape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &tape).unwrap_or_else(|e| panic!("{e}"));
    let k = super::vector::vectorize(&p, p.kernel("mix_lanes").unwrap()).unwrap_or_else(|e| panic!("{}", e.0));
    super::rs::kernel(&p, &k, 8).unwrap_or_else(|e| panic!("{}\n{}", e.0, super::k::View::new(&k.tape).listing()))
}

fn exits_rust() -> String {
    let text = include_str!("../../ukl_aot/kernels/exits.uglykl");
    let src = super::source("/<kernels>/exits.uglykl", text, &[]).unwrap();
    let tape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &tape).unwrap_or_else(|e| panic!("{e}"));
    let k = super::vector::vectorize(&p, p.kernel("exits_lanes").unwrap()).unwrap_or_else(|e| panic!("{}", e.0));
    super::rs::kernel(&p, &k, 8).unwrap_or_else(|e| panic!("{}\n{}", e.0, super::k::View::new(&k.tape).listing()))
}

/// `exits.uglykl` (rerail-ukl-aot's test kernel of the exits and stores the delta programs' Rust once had wrong) as
/// Rust at 8 lanes, checked in as `mix` is: its answers are the scalar ones there.
#[test]
fn the_exits_kernels_rust_is_the_checked_in_one() {
    let rust = exits_rust();
    let at = concat!(env!("CARGO_MANIFEST_DIR"), "/../ukl_aot/src/exits_lanes_w8.rs");
    if std::env::var_os("UKL_RS_WRITE").is_some() {
        std::fs::write(at, &rust).unwrap();
    }
    let kept = std::fs::read_to_string(at).unwrap_or_default();
    assert!(kept == rust, "{at} is not the kernel's Rust (UKL_RS_WRITE=1 writes it):\n{rust}");
}

/// `wide.uglykl` (rerail-ukl-aot's test kernel of 64-bit lanes) as Rust at 8 lanes, checked in as `mix` is: its
/// answers are the scalar ones there.
#[test]
fn the_wide_kernels_rust_is_the_checked_in_one() {
    let text = include_str!("../../ukl_aot/kernels/wide.uglykl");
    let src = super::source("/<kernels>/wide.uglykl", text, &[]).unwrap();
    let tape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &tape).unwrap_or_else(|e| panic!("{e}"));
    let k = super::vector::vectorize(&p, p.kernel("wide_lanes").unwrap()).unwrap_or_else(|e| panic!("{}", e.0));
    let rust = super::rs::kernel(&p, &k, 8).unwrap_or_else(|e| panic!("{}\n{}", e.0, super::k::View::new(&k.tape).listing()));
    let at = concat!(env!("CARGO_MANIFEST_DIR"), "/../ukl_aot/src/wide_lanes_w8.rs");
    if std::env::var_os("UKL_RS_WRITE").is_some() {
        std::fs::write(at, &rust).unwrap();
    }
    let kept = std::fs::read_to_string(at).unwrap_or_default();
    assert!(kept == rust, "{at} is not the kernel's Rust (UKL_RS_WRITE=1 writes it):\n{rust}");
}

#[test]
fn the_mix_kernels_rust_is_the_checked_in_one() {
    let rust = mix_rust();
    let at = concat!(env!("CARGO_MANIFEST_DIR"), "/../ukl_aot/src/mix_lanes_w8.rs");
    if std::env::var_os("UKL_RS_WRITE").is_some() {
        std::fs::write(at, &rust).unwrap();
    }
    let kept = std::fs::read_to_string(at).unwrap_or_default();
    assert!(kept == rust, "{at} is not the kernel's Rust (UKL_RS_WRITE=1 writes it):\n{rust}");
}

/// Where the lanes of `mix` part (decision 0567 step 3, as the SSA's side rule keeps it, `ssa::branch`):
/// - an `if` whose sides cost less than a test of whether a lane takes them runs both, each masked, with no test; a
///   side said to be unlikely (`UKL_UNLIKELY`) behind its test;
/// - a loop of one bound, after the lanes that returned, runs its rounds of every lane that goes on: its counter one
///   value, its test the loop's own condition, no select in its body.
#[test]
fn the_mix_kernels_rust_runs_both_sides_and_full_rounds() {
    let rust = mix_rust();
    let f = rust.split("\nunsafe fn ").find(|f| f.starts_with("b0_mix_lanes_f(")).unwrap_or_else(|| panic!("no kernel function of all lanes:\n{rust}"));
    let lines: Vec<&str> = f.lines().collect();
    // Before the loops (the `if`s): no test of whether a lane takes a side, but the return's and the unlikely side's
    // (a side few lanes take, skipped where none does).
    let first_loop = lines.iter().position(|l| l.trim_start().starts_with('\'') && l.ends_with(": loop {")).unwrap_or_else(|| panic!("no loop:\n{f}"));
    let tests = lines[..first_loop].iter().filter(|l| l.contains("any(&")).count();
    assert!(tests == 2, "{tests} tests of whether any lane takes a side, not the return's and the unlikely side's:\n{f}");
    // Each loop's text, to its end.
    let indent = |l: &str| l.len() - l.trim_start().len();
    let loops: Vec<String> = (0..lines.len())
        .filter(|&i| lines[i].trim_start().starts_with('\'') && lines[i].ends_with(": loop {"))
        .map(|i| {
            let d = indent(lines[i]);
            let end = (i + 1..lines.len()).find(|&j| indent(lines[j]) == d && lines[j].trim() == "}").unwrap();
            lines[i..=end].join("\n")
        })
        .collect();
    assert!(loops.len() == 2, "{} loops, not 2:\n{f}", loops.len());
    assert!(loops[0].contains("any(&") && loops[0].contains("bsl_r("), "the loop of each lane's bound not masked:\n{}", loops[0]);
    assert!(!loops[1].contains("bsl_r(") && !loops[1].contains("any(&") && !loops[1].contains("first(&"), "the loop of one bound tests or selects its lanes:\n{}", loops[1]);
}

/// `f16_parent.uglykl`'s kernel `kernel` (rerail-ukl-aot's test kernels: every node's parent of a format 16 tape) as Rust at 8 lanes.
fn f16_parent_rust(kernel: &str) -> Result<String, super::Error> {
    let text = include_str!("../../ukl_aot/kernels/f16_parent.uglykl");
    let src = super::source("/<kernels>/f16_parent.uglykl", text, &[]).unwrap();
    let tape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &tape).unwrap_or_else(|e| panic!("{e}"));
    let k = super::vector::vectorize(&p, p.kernel(kernel).unwrap()).unwrap_or_else(|e| panic!("{}", e.0));
    super::rs::kernel(&p, &k, 8).map_err(|e| super::Error(format!("{}\n{}", e.0, super::k::View::new(&k.tape).listing())))
}

/// `f16_parent`'s kernel of one launch as Rust at 8 lanes, as checked in: its barrier parts it in two regions, each
/// chunk's first region (its steps, in the group's threadgroup memory) before any chunk's second (the chase of their
/// links there), each chunk's lanes that go on and its values kept between them.
#[test]
fn the_f16_parent_kernels_rust_is_the_checked_in_one() {
    let rust = f16_parent_rust("parent_group").unwrap_or_else(|e| panic!("{}", e.0));
    assert!(rust.contains("MaybeUninit::<[u64; 128]>::uninit()"), "no group's memory:\n{rust}");
    // Each region a function of its own, in each chunk's kind.
    for s in ["f", "p"] {
        assert!(rust.contains(&format!("unsafe fn b0_parent_group_{s}0(")) && rust.contains(&format!("unsafe fn b0_parent_group_{s}1(")) && !rust.contains(&format!("unsafe fn b0_parent_group_{s}2(")), "not two regions:\n{rust}");
    }
    let at = format!("{}/../ukl_aot/src/parent_group_w8.rs", env!("CARGO_MANIFEST_DIR"));
    if std::env::var_os("UKL_RS_WRITE").is_some() {
        std::fs::write(&at, &rust).unwrap();
    }
    let kept = std::fs::read_to_string(&at).unwrap_or_default();
    assert!(kept == rust, "{at} is not the kernel's Rust (UKL_RS_WRITE=1 writes it):\n{rust}");
}

/// `f16_parent`'s parent kernel of two launches as Rust at 8 lanes, as checked in: each node's step, then the chase of
/// the links, a chain past 7 reported in `out`'s word past the nodes' (no atomic, no second buffer), never walked.
#[test]
fn the_f16_parent_two_launches_rust_is_the_checked_in_one() {
    for kernel in ["parent_step", "parent_link"] {
        let rust = f16_parent_rust(kernel).unwrap_or_else(|e| panic!("{}", e.0));
        let at = format!("{}/../ukl_aot/src/{kernel}_w8.rs", env!("CARGO_MANIFEST_DIR"));
        if std::env::var_os("UKL_RS_WRITE").is_some() {
            std::fs::write(&at, &rust).unwrap();
        }
        let kept = std::fs::read_to_string(&at).unwrap_or_default();
        assert!(kept == rust, "{at} is not the kernel's Rust (UKL_RS_WRITE=1 writes it):\n{rust}");
    }
}

/// A barrier only parts a kernel's function at its top: one in a branch (or in a function it calls) is refused.
#[test]
fn a_barrier_not_at_the_top_of_the_kernels_function_is_refused() {
    let text = "#include <ukl/backend.h>\n\
        UKL_DEFINE_KERNEL(t, branch, RWBUFFER, uint32_t, out, \"[64]\", SHARED, uint32_t, s, 64, GID0, uint32_t, i, , LID0, uint32_t, lid, )\n\
        { s[lid] = i; if (i > 3u) { ukl_tg_barrier(); } out[i] = s[63u - lid]; }\n";
    let src = super::source("/<kernels>/branch.uglykl", text, &[]).unwrap();
    let tape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &tape).unwrap_or_else(|e| panic!("{e}"));
    let k = super::vector::vectorize(&p, p.kernel("branch").unwrap()).unwrap_or_else(|e| panic!("{}", e.0));
    let e = super::rs::kernel(&p, &k, 8).expect_err("a barrier in a branch");
    assert!(e.0.contains("Barrier"), "{}", e.0);
}

/// The label passes' `label_parents` as Rust on the other targets, as checked in beside NEON's
/// (`the_label_parents_kernels_rust_is_the_checked_in_one`): AVX2 at 8 lanes and AVX-512 at 16 (a register each), and
/// wasm's SIMD at 8, the same text over each target's operations (`rs::kernel_for`). rerail-ukl-label's gate runs the
/// one of the processor it is on.
#[test]
fn the_label_parents_kernels_rust_on_other_targets_is_the_checked_in_one() {
    use super::rs::Target;
    let src = label_passes_source();
    let tape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &tape).unwrap_or_else(|e| panic!("{e}"));
    let k = super::vector::vectorize(&p, p.kernel("label_parents").unwrap()).unwrap_or_else(|e| panic!("{}", e.0));
    for (t, w, file) in [
        (Target::Sve2, 8, "label_parents_sve2_w8"),
        (Target::Avx2, 8, "label_parents_avx2_w8"),
        (Target::Avx512, 16, "label_parents_avx512_w16"),
        (Target::Wasm, 8, "label_parents_wasm_w8"),
    ] {
        let rust = super::rs::kernel_for(&p, &k, w, t).unwrap_or_else(|e| panic!("{file}: {}", e.0));
        assert!(rust.contains(&format!("use {}::*;", t.prelude_module(w).unwrap())), "{file}: not the library's prelude");
        let at = format!("{}/../ukl_rust/src/{file}.rs", env!("CARGO_MANIFEST_DIR"));
        if std::env::var_os("UKL_RS_WRITE").is_some() {
            std::fs::write(&at, &rust).unwrap();
        }
        let kept = std::fs::read_to_string(&at).unwrap_or_default();
        assert!(kept == rust, "{at} is not the kernel's Rust (UKL_RS_WRITE=1 writes it)");
    }
    let kl = super::vector::vectorize(&p, p.kernel("label_leaves").unwrap()).unwrap_or_else(|e| panic!("{}", e.0));
    for (t, w, file) in [
        (Target::Sve2, 8, "label_leaves_sve2_w8"),
        (Target::Avx2, 8, "label_leaves_avx2_w8"),
        (Target::Avx512, 16, "label_leaves_avx512_w16"),
        (Target::Wasm, 8, "label_leaves_wasm_w8"),
    ] {
        let rust = super::rs::kernel_for(&p, &kl, w, t).unwrap_or_else(|e| panic!("{file}: {}", e.0));
        assert!(rust.contains(&format!("use {}::*;", t.prelude_module(w).unwrap())), "{file}: not the library's prelude");
        let at = format!("{}/../ukl_rust/src/{file}.rs", env!("CARGO_MANIFEST_DIR"));
        if std::env::var_os("UKL_RS_WRITE").is_some() {
            std::fs::write(&at, &rust).unwrap();
        }
        let kept = std::fs::read_to_string(&at).unwrap_or_default();
        assert!(kept == rust, "{at} is not the kernel's Rust (UKL_RS_WRITE=1 writes it)");
    }
}

/// Spike: `f16_parent`'s look-back kernel (no barrier) as Rust at 8 lanes, as checked in.
#[test]
fn the_f16_parent_back_kernels_rust_is_the_checked_in_one() {
    let rust = f16_parent_rust("parent_back").unwrap_or_else(|e| panic!("{}", e.0));
    let at = format!("{}/../ukl_aot/src/parent_back_w8.rs", env!("CARGO_MANIFEST_DIR"));
    if std::env::var_os("UKL_RS_WRITE").is_some() {
        std::fs::write(&at, &rust).unwrap();
    }
    let kept = std::fs::read_to_string(&at).unwrap_or_default();
    assert!(kept == rust, "{at} is not the kernel's Rust (UKL_RS_WRITE=1 writes it):\n{rust}");
}

/// A store of each lane's value at one address is C's race of the threads: the last running lane's value, one of
/// those C allows, stored once where a lane runs (rerail-ukl-aot's `a_chain_past_seven_links_is_a_corrupt_tape`
/// runs one).
#[test]
fn a_store_of_lanes_values_at_one_address_is_the_last_running_lanes() {
    let text = "#include <ukl/backend.h>\n\
        UKL_DEFINE_KERNEL(t, race, RWBUFFER, uint32_t, c, \"[1]\", GID0, uint32_t, i, )\n\
        { if (i < 64u && (i & 1u) != 0u) c[0] = i; }\n";
    let src = super::source("/<kernels>/race.uglykl", text, &[]).unwrap();
    let tape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &tape).unwrap_or_else(|e| panic!("{e}"));
    let k = super::vector::vectorize(&p, p.kernel("race").unwrap()).unwrap_or_else(|e| panic!("{}", e.0));
    let rust = super::rs::kernel(&p, &k, 8).unwrap_or_else(|e| panic!("{}", e.0));
    let own = own_code(&rust);
    let stores: Vec<&str> = own.lines().filter(|l| l.contains(".write_unaligned(")).collect();
    assert!(!stores.is_empty() && stores.iter().all(|l| l.contains(")[last(&")) && !own.contains("stj_"), "not one store of the last running lane's:\n{rust}");
}

/// An atomic add of one value at one address is each running thread's, as in C, in lane order: one atomic add of the
/// value times the running lanes, each lane's old value the first's and the adds of the lanes before it.
#[test]
fn a_uniform_atomic_add_is_each_lanes() {
    let text = "#include <ukl/backend.h>\n\
        UKL_DEFINE_KERNEL(t, take, RWBUFFER, uint32_t, c, \"[1]\", RWBUFFER, uint32_t, out, \"[64]\", GID0, uint32_t, i, )\n\
        { if (i < 64u) out[i] = ukl_atomic_add(&c[0], 3u); }\n";
    let src = super::source("/<kernels>/take.uglykl", text, &[]).unwrap();
    let tape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &tape).unwrap_or_else(|e| panic!("{e}"));
    let k = super::vector::vectorize(&p, p.kernel("take").unwrap()).unwrap_or_else(|e| panic!("{}", e.0));
    let rust = super::rs::kernel(&p, &k, 8).unwrap_or_else(|e| panic!("{}", e.0));
    let own = own_code(&rust);
    let adds = own.lines().filter(|l| l.contains(".fetch_add(x.wrapping_mul(b.count_ones()), Relaxed)") && l.contains("x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())")).count();
    assert!(adds >= 2 && !own.contains("for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32"), "not one add of the running lanes' in each function:\n{rust}");
}

/// The label passes' source (`label_passes.uglykl`) as the engine assembles it for a batch of format 16
/// (`metal_program_backend::VIEW_PIECES`, `metal_label_passes::pipelines`): the format's read, then the passes, which
/// include the tape view (`<ukl/tape_view.h>`: the view's struct, the format as its specialization constant, the
/// tape's reads, the device's tape helpers).
fn label_passes_text() -> String {
    format!(
        "#define UKL_CONSTANT_0 16\n#define clif_view(v,a) ((tape_format!=0u&&(a)=={}u)?tape_format:(v)[(a)/4u])\n{}",
        std::mem::offset_of!(rerail_clif::view::TapeView, format),
        include_str!("../../device_metal/src/code_rule_dsl/transducer/packed/label_passes.uglykl"),
    )
}

/// [`label_passes_text`], preprocessed.
fn label_passes_source() -> super::Source {
    let text = label_passes_text();
    super::source("/<kernels>/label_passes.uglykl", &text, &[]).unwrap()
}

/// The label passes' `label_parents` (the engine's batch parents, decision 0475) as Rust at 8 lanes, as checked in
/// (rerail-ukl-aot's tests run it against the host's parents): its phases, one of a call of a function with phases
/// and of each round of a loop a barrier parts, and a struct copied from bytes no lane writes read in place.
#[test]
fn the_label_parents_kernels_rust_is_the_checked_in_one() {
    let src = label_passes_source();
    let tape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &tape).unwrap_or_else(|e| panic!("{e}"));
    let k = super::vector::vectorize(&p, p.kernel("label_parents").unwrap()).unwrap_or_else(|e| panic!("{}", e.0));
    let rust = super::rs::kernel(&p, &k, 8).unwrap_or_else(|e| panic!("{}\n{}", e.0, super::k::View::new(&k.tape).listing()));
    let at = concat!(env!("CARGO_MANIFEST_DIR"), "/../ukl_rust/src/label_parents_w8.rs");
    if std::env::var_os("UKL_RS_WRITE").is_some() {
        std::fs::write(at, &rust).unwrap();
    }
    let kept = std::fs::read_to_string(at).unwrap_or_default();
    assert!(kept == rust, "{at} is not the kernel's Rust (UKL_RS_WRITE=1 writes it)");
    // The digest of the source it was written from: the CPU device runs it for a program of that text and those
    // defines alone (`rerail_ukl_rust::kernels`), and the engine's test checks its label source has it. Its line
    // alone: the file holds the join program's digests too, which the engine's test keeps.
    let line = format!("pub const LABEL_PASSES_16: u64 = {:#018x};", crate::delta_digest(&label_passes_text()));
    let at = concat!(env!("CARGO_MANIFEST_DIR"), "/../ukl_rust/src/sources.rs");
    let kept = std::fs::read_to_string(at).unwrap();
    let old = kept.lines().find(|l| l.starts_with("pub const LABEL_PASSES_16: u64 = ")).unwrap_or_else(|| panic!("{at}: no LABEL_PASSES_16"));
    if std::env::var_os("UKL_RS_WRITE").is_some() {
        std::fs::write(at, kept.replace(old, &line)).unwrap();
    }
    assert!(old == line, "{at} is not the digest of the kernels' source (UKL_RS_WRITE=1 writes it): {old}, not {line}");
}

/// The label passes' `label_leaves` (each node's leaf tests, a word of 32 nodes a thread) as Rust at 8 lanes, as
/// checked in (rerail-ukl-aot's tests run it against the CPU device's c++ of the same UKL): its `bits[LEAF_BLOCK]`,
/// a thread's array, is registers of the chunk's lanes, each element one, at an index of one value for all lanes.
#[test]
fn the_label_leaves_kernels_rust_is_the_checked_in_one() {
    let src = label_passes_source();
    let tape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &tape).unwrap_or_else(|e| panic!("{e}"));
    let k = super::vector::vectorize(&p, p.kernel("label_leaves").unwrap()).unwrap_or_else(|e| panic!("{}", e.0));
    let rust = super::rs::kernel(&p, &k, 8).unwrap_or_else(|e| panic!("{}\n{}", e.0, super::k::View::new(&k.tape).listing()));
    let at = concat!(env!("CARGO_MANIFEST_DIR"), "/../ukl_rust/src/label_leaves_w8.rs");
    if std::env::var_os("UKL_RS_WRITE").is_some() {
        std::fs::write(at, &rust).unwrap();
    }
    let kept = std::fs::read_to_string(at).unwrap_or_default();
    assert!(kept == rust, "{at} is not the kernel's Rust (UKL_RS_WRITE=1 writes it)");
}

/// A kernel's Rust past its prelude (`rs.rs`' functions every kernel has): its functions' and its own code.
fn own_code(rust: &str) -> &str {
    let at = rust.lines().scan(0, |at, l| {
        let here = *at;
        *at += l.len() + 1;
        Some((here, l))
    });
    let first = at.filter(|(_, l)| l.strip_prefix("unsafe fn b").is_some_and(|r| r.starts_with(|c: char| c.is_ascii_digit())) || l.starts_with("pub unsafe fn")).map(|(k, _)| k).next();
    &rust[first.unwrap_or(0)..]
}

/// The kernels checked in at 8 lanes, at 32 too (`rerail-ukl-aot`'s `*_w32`, whose tests run them as they run those):
/// the Rust of more than two registers, its operations written once over them (`roll`, the prelude's functions) and
/// its lanes' loads and stores loops (`ldj_u32`, `stj_u32`). `UKL_RS_WRITE=1` writes them again.
#[test]
fn the_kernels_rust_at_32_lanes_is_the_checked_in_one() {
    let mut sources = vec![
        ("nearest_jump", super::source("/<kernels>/nearest.uglykl", include_str!("../../device_metal/src/code_rule_dsl/transducer/packed/nearest.uglykl"), &[]).unwrap()),
        ("mix_lanes", super::source("/<kernels>/mix.uglykl", include_str!("../../ukl_aot/kernels/mix.uglykl"), &[]).unwrap()),
        ("wide_lanes", super::source("/<kernels>/wide.uglykl", include_str!("../../ukl_aot/kernels/wide.uglykl"), &[]).unwrap()),
        ("exits_lanes", super::source("/<kernels>/exits.uglykl", include_str!("../../ukl_aot/kernels/exits.uglykl"), &[]).unwrap()),
    ];
    for kernel in ["parent_group", "parent_back", "parent_step", "parent_link"] {
        sources.push((kernel, super::source("/<kernels>/f16_parent.uglykl", include_str!("../../ukl_aot/kernels/f16_parent.uglykl"), &[]).unwrap()));
    }
    sources.push(("label_parents", label_passes_source()));
    sources.push(("label_leaves", label_passes_source()));
    for (kernel, src) in sources {
        let tape = super::c_tape(&src).unwrap();
        let p = super::lower::lower(&src, &tape).unwrap_or_else(|e| panic!("{e}"));
        let k = super::vector::vectorize(&p, p.kernel(kernel).unwrap()).unwrap_or_else(|e| panic!("{}", e.0));
        let rust = super::rs::kernel(&p, &k, 32).unwrap_or_else(|e| panic!("{kernel}: {}\n{}", e.0, super::k::View::new(&k.tape).listing()));
        let at = format!("{}/../ukl_aot/src/{kernel}_w32.rs", env!("CARGO_MANIFEST_DIR"));
        if std::env::var_os("UKL_RS_WRITE").is_some() {
            std::fs::write(&at, &rust).unwrap();
        }
        let kept = std::fs::read_to_string(&at).unwrap_or_default();
        assert!(kept == rust, "{at} is not the kernel's Rust (UKL_RS_WRITE=1 writes it)");
    }
}

/// Arrays of one name declared in sibling blocks of one function (a macro's `do { const int64_t row_[] = {…}; … }`,
/// each its own size), each read through a pointer by an inlined function: each block's array is its own.
#[test]
fn arrays_of_one_name_in_sibling_blocks_are_each_their_own() {
    let prelude = "UKL_INLINE uint32_t sum(UKL_PRIVATE const int64_t* row, uint32_t n) { uint32_t s = 0u; for (uint32_t c = 0u; c < n; c++) s = s * 10u + (uint32_t)row[c]; return s; }\n#define PUT(n, ...) do { const int64_t row_[] = {__VA_ARGS__}; acc = acc * 7u + sum(row_, n); } while (0)\n";
    let out = ran_with(prelude, "    uint32_t acc = 0u;\n    PUT(3u, 1, 2, lid % 3u);\n    PUT(6u, 4, 5, 6, 7, 8, lid % 5u);\n    PUT(2u, 9, lid % 2u);\n    out[lid] = acc;");
    let want: Vec<u32> = (0..64u32)
        .map(|l| {
            let mut acc = 0u32;
            for row in [vec![1, 2, l % 3], vec![4, 5, 6, 7, 8, l % 5], vec![9, l % 2]] {
                acc = acc.wrapping_mul(7).wrapping_add(row.iter().fold(0u32, |s, &v| s.wrapping_mul(10).wrapping_add(v)));
            }
            acc
        })
        .collect();
    assert_eq!(out, want);
}

/// Every kernel of each source in the directory `RERAIL_UKL_VEC_RS` names (the device's libraries, written by
/// `rerail-gpu`'s `vec::library` with `RERAIL_UKL_VEC_SOURCES`) is Rust of a group of one SIMD group (`rs::kernel_group`):
/// the kernels the CPU device runs as that Rust (the delta operations' among them).
#[test]
fn the_written_sources_are_rust() {
    let Ok(dir) = std::env::var("RERAIL_UKL_VEC_RS") else { return };
    let mut failed = Vec::new();
    let mut paths: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|x| x == "uglykl")).collect();
    paths.sort();
    let (mut kernels, mut ok, mut bytes) = (0, 0, 0);
    for path in paths {
        let text = std::fs::read_to_string(&path).unwrap();
        let name = format!("/<kernels>/{}", path.file_name().unwrap().to_string_lossy());
        let p = match super::program(&super::preprocess().file(&name, text.as_str()), &name) {
            Ok(p) => p,
            Err(e) => {
                failed.push(format!("{name}: {e}"));
                continue;
            }
        };
        for (k, f) in p.funcs.iter().enumerate().filter(|(_, f)| f.kernel) {
            kernels += 1;
            let only = std::env::var("RERAIL_UKL_VEC_ONLY").ok();
            if only.as_ref().is_some_and(|o| *o != f.name) {
                kernels -= 1;
                continue;
            }
            let r = super::vector::vectorize(&p, k as u32).map_err(|e| e.0).and_then(|vk| {
                super::rs::kernel_group(&p, &vk, 32).map_err(|e| {
                    // The kernel named alone: its vector tape's listing beside the sources, to read the refused node.
                    if only.is_some() {
                        std::fs::write(format!("{dir}/{}.listing", f.name), super::k::View::new(&vk.tape).listing()).unwrap();
                    }
                    e.0
                })
            });
            match r {
                Ok(rust) => {
                    ok += 1;
                    bytes += rust.len();
                    // `RERAIL_UKL_VEC_RS_OUT`: each kernel's Rust there, as a module of its own, to compile.
                    if let Ok(out) = std::env::var("RERAIL_UKL_VEC_RS_OUT") {
                        let stem = path.file_name().unwrap().to_string_lossy().split('.').next().unwrap().to_string();
                        std::fs::write(format!("{out}/{stem}__{}.rs", f.name), rust).unwrap();
                    }
                }
                Err(e) => failed.push(format!("{} {}: {e}", path.file_name().unwrap().to_string_lossy(), f.name)),
            }
        }
    }
    eprintln!("{ok} of {kernels} kernels are Rust, {bytes} bytes of it");
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// Kernel `body`'s Rust (`out` and `lid` its parameters) for groups of one SIMD group.
fn group_rust(prelude: &str, body: &str) -> Result<String, String> {
    group_rust_at(prelude, "LID0,     uint32_t, lid, ", body, 32)
}

/// Kernel `body` (`out` and `params` its parameters) of SIMD groups of `w` lanes, lowered and vectorized.
fn group_kernel(prelude: &str, params: &str, body: &str, w: u32) -> (super::lower::Program, super::vector::Kernel) {
    let text = format!(
        "#include <ukl/memory.h>\n#include <ukl/group.h>\n{prelude}\nUKL_DEFINE_KERNEL(rule, t_rule,\n               RWBUFFER, uint32_t, out, \"[64]\",\n               {params})\n{{\n{body}\n}}\n"
    );
    let path = "/<kernels>/rule.uglykl";
    let src = super::source_of(&super::preprocess_at(w).file(path, text.as_str()), path).unwrap();
    let tape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &tape).unwrap_or_else(|e| panic!("{e}"));
    let k = super::vector::vectorize(&p, p.kernel("t_rule").unwrap()).unwrap_or_else(|e| panic!("{}", e.0));
    (p, k)
}

/// Kernel `body`'s Rust (`out` and `params` its parameters) for groups of one SIMD group of `w` lanes.
fn group_rust_at(prelude: &str, params: &str, body: &str, w: u32) -> Result<String, String> {
    let (p, k) = group_kernel(prelude, params, body, w);
    super::rs::kernel_group(&p, &k, w).map_err(|e| format!("{}\n{}", e.0, super::k::View::new(&k.tape).listing()))
}

/// The headers of function `f`'s instances in Rust `rust`: each the first `unsafe fn` line below a doc line
/// `/// \`f\``.
fn instances_of<'a>(rust: &'a str, f: &str) -> Vec<&'a str> {
    let doc = format!("/// `{f}`");
    let lines: Vec<&str> = rust.lines().collect();
    (0..lines.len()).filter(|&i| lines[i].starts_with(&doc)).filter_map(|i| lines[i + 1..].iter().take(3).find(|l| l.contains("unsafe fn ") || l.contains("unsafe extern \"C\" fn ")).copied()).collect()
}

/// A call of a function declared a call (`UKL_COLD`, C's `noinline`) is a call of its one function, of the chunk's
/// lanes, `#[inline(never)]`'s: never inlined in its caller. A call of an inline function on a side few lanes take
/// (`UKL_UNLIKELY`) is inlined there, the side behind a test of whether a lane takes it (`ssa::branch`).
#[test]
fn a_cold_call_is_its_scalar_version_once_a_lane() {
    let at = |w: u32, pre: &str, body: &str| group_rust_at(pre, "LID0,     uint32_t, lid, ", body, w).unwrap_or_else(|e| panic!("{w} lanes: {e}"));
    let rare = "UKL_INLINE uint32_t rare(UKL_GLOBAL uint32_t* out, uint32_t i) { uint32_t s = 0u; for (uint32_t k = 0u; k < i; k++) s += out[k & 63u]; return s; }\n";
    let cold = "UKL_COLD uint32_t slow(UKL_GLOBAL uint32_t* out, uint32_t i) { uint32_t s = 0u; for (uint32_t k = 0u; k < i; k++) s += out[(k * 7u) & 63u]; return s; }\n";
    for w in [8, 32] {
        let hinted = at(w, rare, "    uint32_t v = out[lid];\n    if (UKL_UNLIKELY(v == 7u)) { v = rare(out, v & 15u); }\n    out[lid] = v;");
        assert!(instances_of(&hinted, "rare").is_empty() && own_code(&hinted).contains("any(&"), "{w} lanes: `rare` not inlined behind its side's test:\n{hinted}");
        let called = at(w, cold, "    uint32_t v = out[lid];\n    out[lid] = slow(out, v & 15u);");
        let f = instances_of(&called, "slow");
        assert!(f.len() == 1, "{w} lanes: `slow` not one function: {f:?}\n{called}");
        let name = f[0].split(" fn ").nth(1).unwrap().split('(').next().unwrap();
        let doc = called.lines().position(|l| l.contains(&format!(" fn {name}("))).unwrap();
        assert!(called.lines().nth(doc - 1) == Some("#[inline(never)]") && called.contains(&format!("{name}(cx")), "{w} lanes: `slow` inlinable, or not called:\n{called}");
    }
}

/// The compiler warns of each operation of each lane's 64 bits (`rs::wide_ops`), at its statement's place in the
/// source: a 64-bit product and a sign extension of each lane, not their 32-bit forms, a value of one lane's, or an
/// address (a buffer's base and a lane's 32-bit index).
#[test]
fn the_compiler_warns_of_each_lanes_64_bit_operations() {
    let ops = |body: &str| {
        let (p, k) = group_kernel("", "LID0,     uint32_t, lid, ", body, 8);
        super::rs::wide_ops(&p, &k, 8).unwrap_or_else(|e| panic!("{}", e.0))
    };
    let narrow = ops("    uint32_t v = out[lid] * 3u;\n    uint64_t one = (uint64_t)out[0] * 5u;\n    out[lid + 1u] = v + (uint32_t)(one >> 3);");
    assert!(narrow.is_empty(), "32-bit lanes, one lane's 64 bits and addresses: no warning: {narrow:?}");
    let wide = ops("    uint64_t x = (uint64_t)out[lid] * (uint64_t)out[lid + 1u];\n    int64_t s = (int64_t)(int32_t)out[lid];\n    out[lid] = (uint32_t)(x >> 7) + (uint32_t)(s >> 3);");
    assert!(wide.iter().any(|w| w.contains("64-bit Mul") && w.contains("rule.uglykl:")), "the product warned of, at its line: {wide:?}");
    assert!(wide.iter().any(|w| w.contains("sign-extended")), "the sign extension warned of: {wide:?}");
}

/// A whole kernel of SIMD-group operations and barriers (a group's scan and sum, a shuffle, a ballot) is Rust of a
/// group of one SIMD group at the CPU's natural widths (4, 8 and 16 lanes) as at 32: each operation across the
/// chunk's lanes, its shuffles' lanes the group's, its barriers met in step.
#[test]
fn a_kernel_of_group_operations_is_rust_at_every_width() {
    let body = "    uint32_t v = out[lid];\n    UklScan e = ukl_tg_exclusive_sum(v, lid, lsz, scratch __UKL_ARGS);\n    ukl_tg_barrier();\n    uint32_t s = ukl_tg_sum(v & 1u, lid, lsz, scratch __UKL_ARGS);\n    uint32_t x = ukl_sg_shuffle_xor(v, 1u __UKL_ARGS) + ukl_sg_shuffle_down(v, 1u __UKL_ARGS);\n    uint32_t b = (uint32_t)ukl_sg_ballot(v > 3u __UKL_ARGS);\n    out[lid] = e.exclusive + s + x + b;";
    for w in [4, 8, 16, 32] {
        let rust = group_rust_at("", "SHARED,   uint32_t, scratch, UKL_TG_SCRATCH,\n               LID0,     uint32_t, lid, ,\n               LSZ0,     uint32_t, lsz, ", body, w).unwrap_or_else(|e| panic!("{w} lanes: {e}"));
        assert!(rust.contains(&format!("pub unsafe fn t_rule_w{w}(")) && rust.contains(&format!("assert!(n == {w}, \"t_rule: a group of one SIMD group ({w} threads)\");")), "{w} lanes:\n{rust}");
        if w < 32 {
            assert!(rust.contains(&format!("&& s < {w} &&")), "{w} lanes: the shuffles' lanes the group's:\n{rust}");
        }
    }
}

/// Kernels' Rust shared (`rs::share`): an instance of one text in two kernels is one in the shared module, one of
/// another text (the same function's name, another body) is its own, each kernel's module is its entry alone, and
/// what it calls is the shared module's; a module of its program's constant memory is kept whole.
#[test]
fn kernels_share_an_instance_of_one_text_once() {
    let f = |k: u32| format!("UKL_COLD uint32_t f(UKL_GLOBAL uint32_t* out, uint32_t i) {{ if (i & 1u) {{ out[i ^ 1u] = i * {k}u; }} return i * {k}u + 1u; }}\n");
    let kernels = [("a", f(3), "    out[lid] = f(out, lid);"), ("b", f(3), "    out[lid] = f(out, lid) + 2u;"), ("c", f(5), "    out[lid] = f(out, lid);")];
    let modules: Vec<(String, String)> = kernels.iter().map(|(n, pre, body)| (n.to_string(), group_rust(pre, body).unwrap_or_else(|e| panic!("{n}: {e}")))).collect();
    let instances = |t: &str| t.lines().filter(|l| l.contains(" fn b") || l.contains(" fn i")).count();
    assert!(modules.iter().all(|(_, t)| instances(t) >= 1), "each kernel an instance of `f`");
    let (shared, out) = super::rs::share(&modules, "shared", "//! The tests' kernels' shared Rust.\n").unwrap_or_else(|e| panic!("{}", e.0));
    // The shared instances, each its name and its text, by the function they are of (their doc line).
    let mut of: std::collections::HashMap<String, Vec<(String, String)>> = Default::default();
    let lines: Vec<&str> = shared.lines().collect();
    for (k, l) in lines.iter().enumerate() {
        if let Some(r) = l.strip_prefix("pub(super) unsafe fn i").or_else(|| l.strip_prefix("pub(super) unsafe extern \"C\" fn i")).filter(|r| r.len() > 16 && r.as_bytes()[..16].iter().all(u8::is_ascii_hexdigit) && r[16..].starts_with('(')) {
            let func = lines[..k].iter().rev().find_map(|l| l.strip_prefix("/// `")).map(|l| l[..l.find('`').unwrap()].to_string()).unwrap();
            let end = k + lines[k..].iter().position(|l| *l == "}").unwrap();
            of.entry(func).or_default().push((format!("i{}", &r[..16]), lines[k..=end].join("\n")));
        }
    }
    assert_eq!(of["f"].len(), 2, "a's and b's `f` one, c's its own:\n{shared}");
    assert_eq!(of["t_rule"].len(), 6, "each kernel's two chunk functions its own:\n{shared}");
    // The instance of `f` each kernel's entry reaches, through its body's.
    let reaches = |t: &str, func: &str| of[func].iter().find(|(n, _)| t.contains(&format!("{n}("))).cloned();
    let mut fs = Vec::new();
    for (n, t) in &out {
        assert_eq!(instances(t), 0, "{n}: its entry alone:\n{t}");
        assert!(t.contains("use super::shared::*;") && t.contains("pub unsafe fn t_rule_w32("), "{n}:\n{t}");
        let (_, body) = reaches(t, "t_rule").unwrap_or_else(|| panic!("{n} calls a shared body:\n{t}"));
        fs.push(reaches(&body, "f").unwrap_or_else(|| panic!("{n}'s body calls a shared `f`:\n{body}")).0);
    }
    assert!(fs[0] == fs[1] && fs[0] != fs[2], "a and b call one `f`, c another: {fs:?}");
    let data = group_rust("UKL_TABLE uint32_t tbl[8] = {3u, 1u, 4u, 1u, 5u, 9u, 2u, 6u};\n", "    out[lid] = tbl[lid & 7u];").unwrap_or_else(|e| panic!("{e}"));
    assert!(data.contains("\nstatic DATA"), "no constant memory:\n{data}");
    let (_, kept) = super::rs::share(&[("table".into(), data.clone())], "shared", "").unwrap_or_else(|e| panic!("{}", e.0));
    assert!(kept[0].1 == data, "a module of constant memory kept whole");
}

/// A function's results through its pointer parameters (a structure, one value, a structure's field), written where
/// the caller's variables are: each is Rust of one SIMD group.
#[test]
fn results_through_pointer_parameters_are_rust_of_a_group() {
    let probes = [
        ("struct through a pointer", "typedef struct R2 { UKL_GLOBAL uint32_t* p; uint32_t n; } R2;\ntypedef struct W2 { R2 r; int64_t d; } W2;\nUKL_INLINE R2 mk(UKL_GLOBAL uint32_t* p, uint32_t n) { R2 r = {p, n}; return r; }\nUKL_INLINE uint32_t item(UKL_GLOBAL uint32_t* out, uint32_t i, UKL_PRIVATE W2* w, UKL_PRIVATE uint32_t* k) { *k = i * 2u; w->r = mk(out, i); w->d = i; return i + 1u; }\n", "    W2 w;\n    uint32_t k;\n    uint32_t c = item(out, lid, &w, &k);\n    out[lid] = c + k + w.r.n + (uint32_t)w.d;"),
        ("scalar through a pointer", "UKL_INLINE uint32_t item(uint32_t i, UKL_PRIVATE uint32_t* k) { *k = i * 2u; return i + 1u; }\n", "    uint32_t k;\n    uint32_t c = item(lid, &k);\n    out[lid] = c + k;"),
        ("struct field through a pointer", "typedef struct W3 { uint32_t a; int64_t d; } W3;\nUKL_INLINE void item(uint32_t i, UKL_PRIVATE W3* w) { w->a = i; w->d = i * 3u; }\n", "    W3 w;\n    item(lid, &w);\n    out[lid] = w.a + (uint32_t)w.d;"),
    ];
    for (name, pre, body) in probes {
        if let Err(e) = group_rust(pre, body) {
            panic!("{name}: {e}");
        }
    }
}

/// The libraries' functions as generic Rust, checked in: the UglyKL library's in rerail-ukl-lanes (`lib_ukl`), the
/// engine's reads in rerail-reads (`lanes`), each written once over its elements, its arguments' shapes and the lanes,
/// for every kernel's Rust to call.
#[test]
fn the_librarys_generic_rust_is_the_checked_in_one() {
    let libs = super::lib_rs::libraries();
    let (ukl, reads) = (&libs.ukl, &libs.reads);
    for (lib, at) in [(ukl, concat!(env!("CARGO_MANIFEST_DIR"), "/../ukl_lanes/src/lib_ukl.rs")), (reads, concat!(env!("CARGO_MANIFEST_DIR"), "/../reads/src/lanes.rs"))] {
        if std::env::var_os("UKL_RS_WRITE").is_some() {
            std::fs::write(at, &lib.text).unwrap();
        }
        eprintln!("{at}: {} written, {} refused", lib.written.len(), lib.refused.len());
        let kept = std::fs::read_to_string(at).unwrap_or_default();
        assert!(kept == lib.text, "{at} is not the library's Rust (UKL_RS_WRITE=1 writes it)");
    }
}

/// The libraries take and return structures by value, and read their constant memory (the design "Structs and a Lean
/// SSA", part 1): the tape's reads of a document's view, a document of a batch, and the UglyKL blocks are written
/// generic, and the f16 view reads its constant memory.
#[test]
fn the_libraries_write_structures_by_value_and_constant_memory() {
    let libs = super::lib_rs::libraries();
    let written = |lib: &super::lib_rs::Library, name: &str| lib.text.contains(&format!("pub unsafe fn {name}<"));
    for name in ["tape_parent", "tape_next_in", "tape_doc", "doc_of", "tape_batch"] {
        assert!(written(&libs.reads, name), "{name} written: {:?}", libs.reads.refused.iter().find(|(n, _)| n == name));
    }
    assert!(written(&libs.ukl, "ukl_blocks8"), "ukl_blocks8 written: {:?}", libs.ukl.refused.iter().find(|(n, _)| n == "ukl_blocks8"));
    assert!(written(&libs.reads, "clif_f16_view"), "clif_f16_view written: {:?}", libs.reads.refused.iter().find(|(n, _)| n == "clif_f16_view"));
    // Constant memory read at a fixed place is its value; any other read, the library's own `static`.
    for lib in [&libs.ukl, &libs.reads] {
        assert!(lib.refused.iter().all(|(_, why)| !why.contains("constant memory") && !why.contains("zeroed or copied")), "{:?}", lib.refused);
    }
    // A rare call (a `?:`'s arm), as the kernels' Rust makes it: each running lane's call of one value where few run.
    let get = libs.reads.text.split("pub unsafe fn clif_f16_get<").nth(1).unwrap_or_default();
    assert!(get.split("\n}\n").next().unwrap_or_default().contains("few("), "clif_f16_get's side call, once a lane where few run:\n{get}");
    // A structure's result is copied to the place its caller passes (`r`), last.
    let doc = libs.reads.text.split("pub unsafe fn doc_of<").nth(1).unwrap_or_default();
    assert!(doc.split('{').next().unwrap_or_default().contains("r: V<usize, R, N>"), "doc_of's result through `r`:\n{doc}");
}

/// The prelude of kernels' Rust at each target and width, checked in as rerail-ukl-lanes' `neon::w{w}` and
/// `x86::avx2_w{w}`/`avx512_w{w}`, which each kernel's module reads; each is the text a kernel's module wrote before it read
/// the library's.
#[test]
fn the_preludes_are_the_checked_in_ones() {
    use super::rs::Target;
    for (t, w) in [Target::Neon, Target::Avx2, Target::Avx512, Target::Wasm, Target::Sve2, Target::Scalar].into_iter().flat_map(|t| t.widths().iter().map(move |&w| (t, w))) {
        let text = super::rs::prelude(t, w);
        let at = format!("{}/../ukl_lanes/src/{}", env!("CARGO_MANIFEST_DIR"), t.prelude_file(w));
        if std::env::var_os("UKL_RS_WRITE").is_some() {
            std::fs::write(&at, &text).unwrap();
        }
        let kept = std::fs::read_to_string(&at).unwrap_or_default();
        assert!(kept == text, "{at} is not the prelude's Rust (UKL_RS_WRITE=1 writes it)");
    }
}

/// A kernel whose atomics are the builtins themselves, which rs lowers (no library function between): its own load,
/// a gather of others' cells, and a store of its own where some lanes run.
const ATOMIC_CELLS: &str = r#"
#include <ukl/backend.h>

typedef struct CellArgs { uint32_t n, pad0, pad1, pad2; } CellArgs;
UKL_REFLECT_STRUCT(CellArgs, n, pad0, pad1, pad2)

UKL_DEFINE_KERNEL(cells, atomic_cells,
                  RWBUFFER, uint32_t, cells, "[args.n]",
                  RWBUFFER, uint32_t, out,   "[args.n]",
                  ARGS,     CellArgs, args,  ,
                  GID0,     uint32_t, i,     )
{
  if(i>=args.n)return;
  uint32_t v=__ukl_atomic_load(&cells[i]);
  uint32_t w=__ukl_atomic_load(&cells[v%args.n]);
  if(v&1u){ __ukl_atomic_store(&cells[i], w); }
  out[i]=v+w;
}
"#;

fn atomic_cells_rust() -> String {
    let src = super::source("/<kernels>/atomic_cells.uglykl", ATOMIC_CELLS, &[]).unwrap();
    let tape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &tape).unwrap_or_else(|e| panic!("{e}"));
    let k = super::vector::vectorize(&p, p.kernel("atomic_cells").unwrap()).unwrap_or_else(|e| panic!("{}", e.0));
    super::rs::kernel(&p, &k, 8).unwrap_or_else(|e| panic!("{}", e.0))
}

/// rs's lowering of the atomic builtins: each access of `cells` is each running lane's atomic, never a plain load or
/// store of the lanes (a data race the compiler may hoist, sink, merge, tear or reorder) and never a store of lanes
/// that do not run (a load, a choice and a store of all of them, which races another thread's read): its own cell, a
/// load of another's, and its own cell's store where some run.
#[test]
fn rs_lowers_the_atomic_builtins_to_each_lanes_atomic() {
    let rust = atomic_cells_rust();
    let own = own_code(&rust);
    // `cells` the kernel's one buffer read in lanes: no plain load of lanes at all.
    let plain: Vec<&str> = own.lines().filter(|l| l.contains("ld_u32(") || l.contains("vld1q_u32(") || l.contains("ldj_u32(")).collect();
    assert!(plain.is_empty(), "a plain access of an atomic's buffer: {plain:?}\n{rust}");
    for (op, at_least) in [(".load(Relaxed)", 2), (".swap(", 1)] {
        let n = own.lines().filter(|l| l.contains("AtomicU32::from_ptr(") && l.contains(op)).count();
        assert!(n >= at_least, "{n} atomics `{op}` where the kernel makes {at_least} in each function:\n{rust}");
    }
    // The store where some lanes run: of those lanes alone.
    assert!(
        own.lines().any(|l| l.contains(".swap(") && (l.contains("if b >> j & 1 != 0") || l.contains("while b != 0"))),
        "no store of some lanes:\n{rust}"
    );
    let blend: Vec<&str> = own.lines().filter(|l| l.contains("bsl_r(") && l.contains("vst1q_u32(")).collect();
    assert!(blend.is_empty(), "a store of lanes that do not run: {blend:?}\n{rust}");
}

// ---- a ladder: an item's word handed to the slot whose words it falls in (the delta clear phase's chained forms) ----
//
// 64 lanes, each an item `w`; slot 0 holds the first 20 words (out[0..20)), slot 1 the next 30 (out[32..62)): an
// item writes its own number plus one in its slot's word, and the items past both write nothing.

/// The words each item writes, by slot (slot 0's at `w`, slot 1's at `32 + w - 20`).
fn two_slots_want() -> Vec<u32> {
    (0..64u32).map(|i| if i < 20 { i + 1 } else if (32..62).contains(&i) { i - 12 + 1 } else { 0 }).collect()
}

const TWO_SLOTS: &str = "UKL_INLINE uint32_t slot_words(uint32_t s) { return s == 0u ? 20u : 30u; }\n";

/// Rung 1: an `else if` over two constant bounds.
#[test]
fn ladder_1_an_item_falls_in_one_of_two_constant_ranges() {
    let out = ran("    uint32_t w = lid;\n    if (w < 20u) out[w] = w + 1u;\n    else if (w < 50u) out[32u + w - 20u] = w + 1u;");
    assert_eq!(out, two_slots_want());
}

/// Rung 2: the bounds running sums of words a function gives (the committed chain's `from` offsets).
#[test]
fn ladder_2_an_item_falls_in_one_of_two_summed_ranges() {
    let out = ran_with(TWO_SLOTS, "    uint32_t w = lid;\n    uint32_t from0 = 0u;\n    uint32_t from1 = from0 + slot_words(0u);\n    uint32_t from2 = from1 + slot_words(1u);\n    if (w < from1) out[w - from0] = w + 1u;\n    else if (w < from2) out[32u + w - from1] = w + 1u;");
    assert_eq!(out, two_slots_want());
}

/// Rung 3: the first chained form: each slot's block returns the lanes it wrote for, and the rest take its words
/// off their item.
#[test]
fn ladder_3_an_item_less_each_slots_words_after_the_lanes_that_return() {
    let out = ran_with(TWO_SLOTS, "    uint32_t w = lid;\n    {\n        uint32_t n = slot_words(0u);\n        if (w < n) {\n            out[w] = lid + 1u;\n            return;\n        }\n        w -= n;\n    }\n    {\n        uint32_t n = slot_words(1u);\n        if (w < n) {\n            out[32u + w] = lid + 1u;\n            return;\n        }\n        w -= n;\n    }");
    assert_eq!(out, two_slots_want());
}

/// `slots.uglykl` (rerail-ukl-aot's test kernel of the delta clear phase's forms: an item's word handed to the slot
/// it falls in) as Rust at 8 lanes, each form's kernel checked in as `exits` is: its answers are the scalar ones
/// there.
#[test]
fn the_slots_kernels_rust_is_the_checked_in_one() {
    let text = include_str!("../../ukl_aot/kernels/slots.uglykl");
    let src = super::source("/<kernels>/slots.uglykl", text, &[]).unwrap();
    let tape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &tape).unwrap_or_else(|e| panic!("{e}"));
    for name in ["slots_ret", "slots_chain", "slots_each"] {
        let k = super::vector::vectorize(&p, p.kernel(name).unwrap()).unwrap_or_else(|e| panic!("{}", e.0));
        let rust = super::rs::kernel(&p, &k, 8).unwrap_or_else(|e| panic!("{}\n{}", e.0, super::k::View::new(&k.tape).listing()));
        let at = format!("{}/../ukl_aot/src/{name}_w8.rs", env!("CARGO_MANIFEST_DIR"));
        if std::env::var_os("UKL_RS_WRITE").is_some() {
            std::fs::write(&at, &rust).unwrap();
        }
        let kept = std::fs::read_to_string(&at).unwrap_or_default();
        assert!(kept == rust, "{at} is not the kernel's Rust (UKL_RS_WRITE=1 writes it):\n{rust}");
    }
}

/// Shifts of each lane by its own lane's count (`ishl_lanes`, `ushr_lanes`, `sshr_lanes`, decision 0757) at 128 bits,
/// each against the lane's own shift: of 32-bit lanes all three, of 64-bit lanes the left and the unsigned right (and
/// the signed right where the target has it: NEON, not AVX2).
#[test]
fn lane_shifts_shift_each_lane_by_its_own_count() {
    use cranelift_codegen::ir::types::{I32X4, I64X2};
    use cranelift_codegen::ir::{AbiParam, InstBuilder, MemFlags, Signature, UserFuncName};
    use cranelift_codegen::settings::Configurable;
    use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
    use cranelift_module::{Linkage, Module};
    #[cfg(target_arch = "x86_64")]
    if !std::arch::is_x86_feature_detected!("avx2") {
        return;
    }
    let signed64 = cfg!(target_arch = "aarch64");
    let mut flags = cranelift_codegen::settings::builder();
    for (k, v) in [("opt_level", "speed"), ("enable_verifier", "true")] {
        flags.set(k, v).unwrap();
    }
    let isa = cranelift_native::builder().unwrap().finish(cranelift_codegen::settings::Flags::new(flags)).unwrap();
    let mut m = cranelift_jit::JITModule::new(cranelift_jit::JITBuilder::with_isa(isa, cranelift_module::default_libcall_names()));
    let ptr = m.target_config().pointer_type();
    let mut sig = Signature::new(m.isa().default_call_conv());
    for _ in 0..3 {
        sig.params.push(AbiParam::new(ptr));
    }
    let id = m.declare_function("f", Linkage::Local, &sig).unwrap();
    let mut ctx = m.make_context();
    ctx.func.signature = sig;
    ctx.func.name = UserFuncName::user(0, 0);
    let mut fc = FunctionBuilderContext::new();
    {
        let mut b = FunctionBuilder::new(&mut ctx.func, &mut fc);
        let e = b.create_block();
        b.append_block_params_for_function_params(e);
        b.switch_to_block(e);
        let (pa, pb, po) = (b.block_params(e)[0], b.block_params(e)[1], b.block_params(e)[2]);
        let fl = MemFlags::trusted();
        let (x, n) = (b.ins().load(I32X4, fl, pa, 0), b.ins().load(I32X4, fl, pb, 0));
        let r = [b.ins().ishl_lanes(x, n), b.ins().ushr_lanes(x, n), b.ins().sshr_lanes(x, n)];
        for (k, v) in r.into_iter().enumerate() {
            b.ins().store(fl, v, po, 16 * k as i32);
        }
        let (x, n) = (b.ins().load(I64X2, fl, pa, 16), b.ins().load(I64X2, fl, pb, 16));
        let mut r = vec![b.ins().ishl_lanes(x, n), b.ins().ushr_lanes(x, n)];
        if signed64 {
            r.push(b.ins().sshr_lanes(x, n));
        }
        for (k, v) in r.into_iter().enumerate() {
            b.ins().store(fl, v, po, 48 + 16 * k as i32);
        }
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
    }
    m.define_function(id, &mut ctx).unwrap_or_else(|e| panic!("{e:?}"));
    m.finalize_definitions().unwrap();
    let f = m.get_finalized_function(id);
    // SAFETY: the function's signature: three pointers, to 32, 32 and 96 bytes.
    let f = unsafe { std::mem::transmute::<*const u8, extern "C" fn(*const u32, *const u32, *mut u32)>(f) };
    let a: [u32; 8] = [0x8000_0001, 0x1234_5678, 0xffff_fff0, 7, 0x8765_4321, 0x8000_0000, 0x0000_00f0, 0x1234_5678];
    let n: [u32; 8] = [0, 1, 17, 31, 5, 0, 63, 0];
    let mut out = [0u32; 24];
    f(a.as_ptr(), n.as_ptr(), out.as_mut_ptr());
    let want32: Vec<u32> = [|x: u32, k: u32| x << k, |x: u32, k: u32| x >> k, |x: u32, k: u32| ((x as i32) >> k) as u32]
        .iter()
        .flat_map(|op| (0..4).map(move |i| op(a[i], n[i])))
        .collect();
    assert_eq!(out[..12], want32[..], "32-bit lanes: shl, ushr, sshr");
    let x = [u64::from(a[4]) | u64::from(a[5]) << 32, u64::from(a[6]) | u64::from(a[7]) << 32];
    let k = [u64::from(n[4]), u64::from(n[6])];
    let got = |o: usize| [0, 1].map(|i| u64::from(out[o + 2 * i]) | u64::from(out[o + 2 * i + 1]) << 32);
    assert_eq!(got(12), [x[0] << k[0], x[1] << k[1]], "64-bit lanes: shl");
    assert_eq!(got(16), [x[0] >> k[0], x[1] >> k[1]], "64-bit lanes: ushr");
    if signed64 {
        assert_eq!(got(20), [((x[0] as i64) >> k[0]) as u64, ((x[1] as i64) >> k[1]) as u64], "64-bit lanes: sshr");
    }
}

/// A varying side cheaper than its guard (an `Any` and a branch) runs unguarded, its write a select: a cheap `if`, and a
/// function's chain of early returns (as `ukl_block8_in`'s slots), build with no `Any`, and give the interpreter's
/// answers at every width.
#[test]
fn cheap_varying_sides_are_selects_not_branches() {
    const PICK: &str = "UKL_INLINE uint32_t pick(uint32_t x) {\n    if (x == 3u) return 7u;\n    if (x == 5u) return x + 4u;\n    return 1u;\n}\n";
    let cases = [("", "    uint32_t r = lid;\n    if (lid & 1u) r = lid + 3u;\n    out[lid] = r;"), (PICK, "    out[lid] = pick(lid & 7u);")];
    for (prelude, body) in cases {
        let (p, k) = kernel_of_with(prelude, body);
        let s = ssa_of(&p, &k);
        let anys = s.funcs[0].insts.iter().filter(|i| i.op == super::ssa::O::Any).count();
        assert_eq!(anys, 0, "no guard:\n{}", s.listing());
    }
    let want: Vec<u32> = (0..64u32).map(|l| if l & 1 == 1 { l + 3 } else { l }).collect();
    assert_eq!(ran(cases[0].1), want);
    let want: Vec<u32> = (0..64u32).map(|l| match l & 7 { 3 => 7, 5 => 9, _ => 1 }).collect();
    assert_eq!(ran_with(PICK, cases[1].1), want);
}

/// A side that stores to memory keeps its guard: under some lanes a store is a lane at a time, and behind the guard
/// the all-lanes version stores every lane's at once.
#[test]
fn a_side_that_stores_keeps_its_guard() {
    let (p, k) = kernel_of("    if (lid & 1u) out[lid] = lid;");
    let s = ssa_of(&p, &k);
    assert!(s.funcs[0].insts.iter().any(|i| i.op == super::ssa::O::Any), "a guard:\n{}", s.listing());
}

/// A call's structure result assigned to a variable is written there by the callee (`ssa`'s `ret_dest`): not copied
/// from its slot, nor into a temporary first and from it again (`copies`). Its result one for the lanes, as the
/// variable is: at most the first running lane's copied to the first lane's place (one lane's bytes), and none where
/// every lane runs.
#[test]
fn a_structure_result_is_written_into_its_variable() {
    let pre = "typedef struct S { uint32_t w[8]; } S;\n\
               UKL_SHARED S mk(UKL_GLOBAL uint32_t* out, uint32_t i) { S s; for (uint32_t k = 0u; k < 8u; k++) s.w[k] = out[k] + i; return s; }\n";
    let body = "    S t = mk(out, 3u);\n    out[lid] = t.w[lid & 7u];";
    let rust = group_rust_at(pre, "LID0,     uint32_t, lid, ", body, 8).unwrap();
    for f in rust.split("\nunsafe fn b0_t_rule_").skip(1) {
        let f = &f[..f.find("\n}\n").unwrap_or(f.len())];
        let copies = f.lines().filter(|l| l.contains("core::ptr::copy((v") && l.ends_with(", 32);")).count();
        assert!(f.contains("_mk(cx") && copies <= 1, "{copies} copies of the result, not at most one lane's:\n{f}");
    }
}

/// A call of a cold function (`UKL_COLD`: each running lane's in turn) of a structure result: its value the variable
/// each lane's call copied it into, read after the lanes' loop (its address once made in the loop's block, which does
/// not dominate the read: the SSA refused).
#[test]
fn a_cold_call_returns_a_structure() {
    let pre = "typedef struct S { uint32_t w[8]; } S;\n\
               UKL_COLD S mk(UKL_GLOBAL uint32_t* out, uint32_t i) { S s; for (uint32_t k = 0u; k < 8u; k++) s.w[k] = out[k] + i; return s; }\n";
    for body in ["    S t = mk(out, 3u);\n    out[lid] = t.w[lid & 7u];", "    S t = mk(out, lid);\n    out[lid] = t.w[lid & 7u];"] {
        group_rust_at(pre, "LID0,     uint32_t, lid, ", body, 8).unwrap_or_else(|e| panic!("{}", e.lines().next().unwrap_or("")));
    }
}

/// A 64-bit variable only its address passed (a function fills it, nothing here reads it), beside one of the same name
/// in a sibling scope that is read: each its own place of 64 bits, and the kernel Rust of a group (the pricing's
/// `po_group_walk` was refused, "a double word of a thread's array at byte 0": the first, never loaded or stored here,
/// was typed 32 bits).
#[test]
fn a_variable_only_its_address_passed_takes_its_size() {
    let pre = "UKL_INLINE uint32_t term(UKL_GLOBAL uint32_t* out, uint32_t i, UKL_PRIVATE int64_t* v) { *v = (int64_t)out[i & 63u]; return out[i & 63u] & 7u; }\n\
               UKL_INLINE uint32_t cols(UKL_GLOBAL uint32_t* out, uint32_t i, UKL_PRIVATE uint32_t* all) { *all = out[i & 63u] & 1u; return out[(i + 1u) & 63u]; }\n\
               UKL_INLINE uint64_t walk(UKL_GLOBAL uint32_t* out, uint32_t n) {\n\
                   uint32_t free = 0u;\n\
                   for (uint32_t i = 0u; i < n; i++) { int64_t v; if (term(out, i, &v) == 6u) free = 1u; }\n\
                   if (free != 0u) return 0xFFFFFFFFFFFFFFFFull;\n\
                   uint64_t s = 0u;\n\
                   for (uint32_t y = 0u; y < n; y++) {\n\
                       uint32_t all;\n\
                       cols(out, y, &all);\n\
                       if (all == 0u) continue;\n\
                       for (uint32_t i = 0u; i < n; i++) { int64_t v; if (term(out, i, &v) == 1u && v != 3) s += 1u; }\n\
                   }\n\
                   return s;\n\
               }\n";
    for w in [8, 32] {
        group_rust_at(pre, "LID0,     uint32_t, lid, ", "    out[lid] = (uint32_t)walk(out, out[lid] & 7u);", w).unwrap_or_else(|e| panic!("{w} lanes: {e}"));
    }
}

/// A non-waiting kernel fanned out across multiple OS threads via `exec::run_with_pool` updates shared counters via
/// hardware atomics without losing updates.
#[test]
fn parallel_non_waiting_launch_atomics_do_not_lose_updates() {
    let text = r#"
#include <ukl/backend.h>
UKL_DEFINE_KERNEL(t, par_add, RWBUFFER, uint32_t, out, "[2]", GID0, uint32_t, i, )
{
    ukl_atomic_add(&out[0], 1u);
    ukl_atomic_max(&out[1], i + 1u);
}
"#;
    let src = super::source("/<test>/par_add.uglykl", text, &[]).unwrap();
    let tape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &tape).unwrap();
    let k = super::vector::vectorize(&p, p.kernel("par_add").unwrap()).unwrap();
    let mut out = [0u32; 2];
    let args = [
        super::run::Arg::Bytes((out.as_mut_ptr() as u64).to_le_bytes().to_vec()),
        super::run::Arg::Bytes(vec![0; 8]),
        super::run::Arg::Bytes(vec![0; 4]),
    ];
    let par = |n: usize, grain: usize, f: &(dyn Fn(std::ops::Range<usize>) + Sync)| {
        let next = std::sync::atomic::AtomicUsize::new(0);
        std::thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| loop {
                    let start = next.fetch_add(grain, std::sync::atomic::Ordering::Relaxed);
                    if start >= n {
                        break;
                    }
                    f(start..(start + grain).min(n));
                });
            }
        });
    };
    super::run::run_with_pool(
        &p,
        &k,
        &args,
        super::run::Launch { grid: [512, 1, 1], block: [64, 1, 1], local: 0, resident: 1, exec: super::run::Exec::Ssa },
        Some(&par),
    )
    .unwrap();
    assert_eq!(out[0], 512 * 64);
    assert_eq!(out[1], 512 * 64);
}

/// A uniform scaled address (`base + idx * 4`) computed before a barrier (so live across the split while `idx` is
/// dead after it) reloads cleanly in chunked mode (`w < 32`) without `cl::Cg::lin_at` walking past the reloaded
/// value into the prior region's non-dominating operands.
#[test]
fn a_uniform_address_live_across_a_barrier_compiles_at_every_chunk_width() {
    let text = r#"
#include <ukl/memory.h>
#include <ukl/group.h>
UKL_DEFINE_KERNEL(t, chunk_lin,
                  ROBUFFER, uint32_t, src, "[64]",
                  RWBUFFER, uint32_t, out, "[64]",
                  LID0,     uint32_t, lid, ,
                  LANE,     uint16_t, lane, )
{
    uint32_t idx = src[0];
    UKL_GLOBAL const uint32_t* p = src + idx;
    uint32_t s = ukl_sg_sum(lid + 1u __UKL_ARGS);
    out[lid] = p[0] + p[1] + s;
}
"#;
    let src = super::source("/<test>/chunk_lin.uglykl", text, &[]).unwrap();
    let tape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &tape).unwrap();
    let k = super::vector::vectorize(&p, p.kernel("chunk_lin").unwrap()).unwrap();
    let ssa = ssa_of(&p, &k);
    let mut input = [0u32; 64];
    input[0] = 5;
    input[5] = 100;
    input[6] = 200;
    for w in [1u32, 4, 8, 16, 32] {
        let (code, _) = super::cl::compile(&ssa, &k.name, w, &super::exec::places()).unwrap_or_else(|e| panic!("w={w}: {}", e.0));
        let k2 = super::vector::Kernel::from_bytes(&k.to_bytes()).unwrap();
        let _ = k2.cl.set(Ok(code));
        let mut out = [0u32; 64];
        let args = [
            super::run::Arg::Bytes((input.as_ptr() as u64).to_le_bytes().to_vec()),
            super::run::Arg::Bytes((out.as_mut_ptr() as u64).to_le_bytes().to_vec()),
            super::run::Arg::Bytes(vec![0; 8]),
            super::run::Arg::Bytes(vec![0; 4]),
        ];
        super::exec::run(&p, &k2, &args, super::run::Launch { grid: [1, 1, 1], block: [64, 1, 1], local: 0, resident: 1, exec: super::run::Exec::Ssa }).unwrap();
        for l in 0..64u32 {
            let base = l - (l % 32);
            let sum: u32 = (0..32).map(|j| base + j + 1).sum();
            assert_eq!(out[l as usize], 300 + sum, "w={w}, lid={l}");
        }
    }
}

/// A uniform division inside a `group_dec` branch (e.g. `if (lane == 0u)` containing a poll/exchange): in chunked
/// mode (`w < 32`), inactive chunks enter the branch with an empty mask and read `0` from guarded uniform loads;
/// the uniform division must gate its zero-divisor check and hardware divide on `any(&mask)`.
#[test]
fn a_uniform_division_in_an_inactive_chunk_does_not_fault() {
    let text = r#"
#include <ukl/memory.h>
#include <ukl/group.h>
UKL_DEFINE_KERNEL(t, chunk_udiv,
                  RWBUFFER, uint32_t, state, "[4]",
                  RWBUFFER, uint32_t, out, "[64]",
                  LID0,     uint32_t, lid, ,
                  LANE,     uint16_t, lane, )
{
    uint32_t q = 0u;
    if (lane == 0u) {
        uint32_t d = state[0];
        uint32_t a = ukl_atomic_poll(&state[1]);
        q = a / d;
    }
    q = ukl_sg_shuffle(q, 0u __UKL_ARGS);
    out[lid] = q + lid;
}
"#;
    let src = super::source("/<test>/chunk_udiv.uglykl", text, &[]).unwrap();
    let tape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &tape).unwrap();
    let k = super::vector::vectorize(&p, p.kernel("chunk_udiv").unwrap()).unwrap();
    let ssa = ssa_of(&p, &k);
    let mut state = [7u32, 84u32, 0, 0];
    for w in [1u32, 4, 8, 16, 32] {
        let (code, _) = super::cl::compile(&ssa, &k.name, w, &super::exec::places()).unwrap_or_else(|e| panic!("w={w}: {}", e.0));
        let k2 = super::vector::Kernel::from_bytes(&k.to_bytes()).unwrap();
        let _ = k2.cl.set(Ok(code));
        let mut out = [0u32; 64];
        let args = [
            super::run::Arg::Bytes((state.as_mut_ptr() as u64).to_le_bytes().to_vec()),
            super::run::Arg::Bytes((out.as_mut_ptr() as u64).to_le_bytes().to_vec()),
            super::run::Arg::Bytes(vec![0; 8]),
            super::run::Arg::Bytes(vec![0; 4]),
        ];
        super::exec::run(&p, &k2, &args, super::run::Launch { grid: [1, 1, 1], block: [64, 1, 1], local: 0, resident: 1, exec: super::run::Exec::Ssa }).unwrap_or_else(|e| panic!("w={w}: {}", e.0));
        for l in 0..64u32 {
            assert_eq!(out[l as usize], 12 + l, "w={w}, lid={l}");
        }
    }
}

/// A choice of two thread structures (`c ? x : y`, each whole), by each lane's condition or by one: each field's
/// choice where the structure is read by its fields, and each lane's bytes from its arm's where it is passed whole
/// (it cannot be read where it lies: its bytes a row a lane). R13 T6's `semver` met the second as "a thread
/// variable's address at one lane": the structure had been taken for a scalar.
#[test]
fn a_choice_of_two_structures_is_each_fields() {
    let pre = "typedef struct P { uint64_t v; uint32_t len; } P;\n\
               UKL_INLINE P mk(uint64_t v, uint32_t len) { P x; x.v = v; x.len = len; return x; }\n\
               UKL_INLINE void put(UKL_GLOBAL uint32_t* out, uint32_t i, P a) { out[i] = (uint32_t)a.v + a.len; }\n";
    let arms = "    P a, b;\n    a.v = lid;\n    a.len = 1u;\n    b.v = 7u;\n    b.len = lid;\n";
    for w in [8, 32] {
        let rust = |body: String| group_rust_at(pre, "LID0,     uint32_t, lid, ", &body, w);
        let lanes = rust(format!("{arms}    P c = (lid & 1u) != 0u ? a : b;\n    out[lid] = (uint32_t)c.v + c.len;")).unwrap_or_else(|e| panic!("{w} lanes: {e}"));
        assert!(own_code(&lanes).contains("bsl"), "{w} lanes: no blend of the arms' fields:\n{lanes}");
        rust(format!("{arms}    P c = out[0] != 0u ? a : b;\n    out[lid] = (uint32_t)c.v + c.len;")).unwrap_or_else(|e| panic!("{w} lanes, one condition: {e}"));
        let passed = "    P z = mk(0u, 1u), y = mk(lid, 3u);\n    P c = (lid & 1u) != 0u ? y : z;\n    put(out, lid, c);";
        let whole = rust(passed.to_string()).unwrap_or_else(|e| panic!("{w} lanes, passed whole: {e}"));
        // Each lane's bytes copied from its arm's: in the woven frame (`weave`, f17d9eb815) a field of every lane is
        // one vector, so each lane's words are gathered from its arm's place (`cpywg`, lanes 4 bytes apart).
        assert!(own_code(&whole).contains("cpywg(at(") && own_code(&whole).contains("iota(0), 4)"), "{w} lanes: the choice passed whole not each lane's from its arm's:\n{whole}");
    }
}

/// Verifies P2 (SVE2 hardware gather/scatter, masked load/store, popcnt), P3 (AVX2/AVX-512 hardware
/// gather/scatter, masked load/store, popcnt), P9 (native SIMD f32/FMA & vector XOR shuffles), and
/// P12 (target-aware register pressure model `narrow_calls_for`).
#[test]
fn p2_p3_p9_p12_aot_rust_codegen_and_pressure() {
    use super::rs::Target;

    // 1. P2 & P3: Masked contiguous load/store, masked gather/scatter, and 32-bit popcnt.
    let mem_src = r#"
#include <ukl/memory.h>
#include <ukl/group.h>
#include <ukl/lane.h>

typedef struct MemArgs { uint32_t n; } MemArgs;

UKL_DEFINE_KERNEL(hw_mem, t_hw_mem,
                  ROBUFFER, uint32_t, src, "[64]",
                  ROBUFFER, uint32_t, idx, "[64]",
                  RWBUFFER, uint32_t, dst, "[64]",
                  ARGS,     MemArgs,  args, ,
                  GID0,     uint32_t, gid, )
{
    if (gid < args.n) {
        uint32_t ix = idx[gid];
        uint32_t v = src[ix];
        dst[ix] = ukl_popcount(v);
        dst[gid] = v;
    }
}
"#;
    let s = super::source("/<kernels>/hw_mem.uglykl", mem_src, &[]).unwrap();
    let t = super::c_tape(&s).unwrap();
    let p = super::lower::lower(&s, &t).unwrap();
    let k = super::vector::vectorize(&p, p.kernel("t_hw_mem").unwrap()).unwrap();

    for (tgt, want_scatter) in [(Target::Sve2, true), (Target::Avx2, false), (Target::Avx512, true)] {
        let rust = super::rs::kernel_for(&p, &k, 32, tgt).unwrap();
        assert!(rust.contains("load_masked_u32"), "{tgt:?}: missing load_masked_u32:\n{rust}");
        assert!(rust.contains("store_masked_u32"), "{tgt:?}: missing store_masked_u32:\n{rust}");
        assert!(rust.contains("gather_u32"), "{tgt:?}: missing gather_u32:\n{rust}");
        assert!(rust.contains("vpopcntq_u32"), "{tgt:?}: missing vpopcntq_u32:\n{rust}");
        if want_scatter {
            assert!(rust.contains("scatter_u32"), "{tgt:?}: missing scatter_u32:\n{rust}");
        }
    }

    // 2. P9: Native SIMD f32 arithmetic/FMA in `tile_mma` (zero scalar `mul_add` transmute loop)
    //        and vector butterfly XOR shuffles in `simd_scan` (vshuf_xor1/2 + register swap).
    let mma_text = include_str!("../examples/explorer/tile_mma.uglykl");
    let ms = super::source("/<kernels>/tile_mma.uglykl", mma_text, &[]).unwrap();
    let mt = super::c_tape(&ms).unwrap();
    let mp = super::lower::lower(&ms, &mt).unwrap();
    let mk = super::vector::vectorize(&mp, mp.kernel("tile_mma").unwrap()).unwrap();
    for tgt in [Target::Neon, Target::Sve2, Target::Avx2, Target::Avx512, Target::Wasm] {
        let rust = super::rs::kernel_for(&mp, &mk, 32, tgt).unwrap();
        assert!(rust.contains("vfmaq_f32_bits"), "{tgt:?}: tile_mma should use native vfmaq_f32_bits");
        assert!(!rust.contains(".mul_add("), "{tgt:?}: tile_mma should not fall back to scalar mul_add loop");
    }

    let xor_src = r#"
#include <ukl/memory.h>
#include <ukl/group.h>
#include <ukl/simd.h>

UKL_DEFINE_KERNEL(xor_red, t_xor_red,
                  ROBUFFER, uint32_t, src, "[32]",
                  RWBUFFER, uint32_t, dst, "[32]",
                  LID0,     uint32_t, lid, )
{
    uint32_t v = src[lid];
    v += ukl_sg_shuffle_xor(v, 1u);
    v += ukl_sg_shuffle_xor(v, 2u);
    v += ukl_sg_shuffle_xor(v, 4u);
    v += ukl_sg_shuffle_xor(v, 8u);
    v += ukl_sg_shuffle_xor(v, 16u);
    dst[lid] = v;
}
"#;
    let xs = super::source("/<kernels>/xor_red.uglykl", xor_src, &[]).unwrap();
    let xt = super::c_tape(&xs).unwrap();
    let xp = super::lower::lower(&xs, &xt).unwrap();
    let xk = super::vector::vectorize(&xp, xp.kernel("t_xor_red").unwrap()).unwrap();
    let x_neon = super::rs::kernel_for(&xp, &xk, 32, Target::Neon).unwrap();
    assert!(x_neon.contains("vshuf_xor1_u32"), "NEON xor shuffle delta=1 should use vshuf_xor1_u32:\n{x_neon}");
    assert!(x_neon.contains("vshuf_xor2_u32"), "NEON xor shuffle delta=2 should use vshuf_xor2_u32:\n{x_neon}");
    assert!(x_neon.contains("[r ^ 1]") && x_neon.contains("[r ^ 2]") && x_neon.contains("[r ^ 4]"), "NEON delta=4,8,16 should be zero-cost reg swaps:\n{x_neon}");
    let x_avx512 = super::rs::kernel_for(&xp, &xk, 32, Target::Avx512).unwrap();
    assert!(x_avx512.contains("vshuf_xor4_u32") && x_avx512.contains("vshuf_xor8_u32") && x_avx512.contains("[r ^ 1]"), "AVX-512 should use intra-ZMM shuffles + reg swap:\n{x_avx512}");

    // 3. P12: Target-aware register pressure model (`reg_files`, `narrow_width`, `narrow_calls_for`).
    assert_eq!(Target::Avx2.reg_files().vec, 14);
    assert_eq!(Target::Avx512.reg_files().vec, 28);
    assert_eq!(Target::Neon.reg_files().vec, 28);
    assert_eq!(Target::Avx2.narrow_width(), 16);
    assert_eq!(Target::Avx512.narrow_width(), 16);
    assert_eq!(Target::Neon.narrow_width(), 8);

    // Run `narrow_calls_for` on a multi-function kernel across all targets; AVX-512 (32 ZMM x 16 lanes)
    // must narrow <= NEON/SVE2 (32 V x 4 lanes) and <= AVX2 (16 YMM x 8 lanes).
    let lib_text = include_str!("../../../../gpu/src/library_tests.uglykl");
    let ls = super::source("/<kernels>/library_tests.uglykl", lib_text, &[]).unwrap();
    let lt = super::c_tape(&ls).unwrap();
    let lp = super::lower::lower(&ls, &lt).unwrap();
    let lk = super::vector::vectorize(&lp, lp.kernel("t_stage_sort").unwrap()).unwrap();
    let n_neon = super::rs::narrow_calls_for(&lp, &lk.tape, Target::Neon);
    let n_sve2 = super::rs::narrow_calls_for(&lp, &lk.tape, Target::Sve2);
    let n_avx2 = super::rs::narrow_calls_for(&lp, &lk.tape, Target::Avx2);
    let n_avx512 = super::rs::narrow_calls_for(&lp, &lk.tape, Target::Avx512);
    assert_eq!(n_neon, n_sve2);
    assert!(
        n_avx512.len() <= n_neon.len() && n_avx512.len() <= n_avx2.len(),
        "AVX-512 (32 ZMM x 16) should narrow <= NEON/AVX2: avx512={} avx2={} neon={}",
        n_avx512.len(), n_avx2.len(), n_neon.len()
    );
    eprintln!(
        "P12 narrow_calls_for(t_stage_sort): NEON={} SVE2={} AVX2={} AVX-512={}",
        n_neon.len(), n_sve2.len(), n_avx2.len(), n_avx512.len()
    );
}

/// Phase 2 (A5 & A6): Verify native SIMD SubGroup ops in AOT Rust (`simd_scan`, `group_sum`) and
/// bit-exact parity + real-world throughput of the automatic CPU UKL library fast paths
/// (`ukl_scan_u32_tile_sums`, `ukl_scan_u32_tiles`, `ukl_compact_u32`, `ukl_histogram_u32`) in `exec::run`
/// against the UKL interpreter (`run::run`).
#[test]
fn a5_a6_ukl_library_fast_paths_and_sg_ops_parity_and_bench() {
    use super::rs::Target;
    use super::run::{Arg, Launch};
    use std::time::Instant;

    // 1. A5: Verify `simd_scan` and `group_sum` AOT Rust emit native `vshuf_up*`, register shifts,
    //    and `vaddvq_u32` (ZERO scalar `words8` / `for j in 0..32` loops in `simd_scan`!).
    let scan_src = include_str!("../examples/explorer/simd_scan.uglykl");
    let ss = super::source("/<kernels>/simd_scan.uglykl", scan_src, &[]).unwrap();
    let st = super::c_tape(&ss).unwrap();
    let sp = super::lower::lower(&ss, &st).unwrap();
    let sk = super::vector::vectorize(&sp, sp.kernel("simd_scan").unwrap()).unwrap();
    for t in [Target::Neon, Target::Sve2, Target::Avx2, Target::Avx512, Target::Wasm] {
        let code = super::rs::kernel_for(&sp, &sk, 32, t).unwrap_or_else(|e| panic!("simd_scan {t:?}: {}", e.0));
        assert!(code.contains("vshuf_up1_u32"), "{t:?} simd_scan should use native vshuf_up1_u32");
        assert!(code.contains("vshuf_up2_u32"), "{t:?} simd_scan should use native vshuf_up2_u32");
    }
    let gsum_src = include_str!("../examples/explorer/group_sum.uglykl");
    let gs = super::source("/<kernels>/group_sum.uglykl", gsum_src, &[]).unwrap();
    let gt = super::c_tape(&gs).unwrap();
    let gp = super::lower::lower(&gs, &gt).unwrap();
    let gk = super::vector::vectorize(&gp, gp.kernel("group_sum").unwrap()).unwrap();
    for t in [Target::Neon, Target::Sve2, Target::Avx2, Target::Avx512, Target::Wasm] {
        let code = super::rs::kernel_for(&gp, &gk, 32, t).unwrap_or_else(|e| panic!("group_sum {t:?}: {}", e.0));
        assert!(code.contains("vaddvq_u32"), "{t:?} group_sum should use native vector vaddvq_u32");
    }

    // 2. A6: Compile the real UKL library headers (`ukl/scan.h`, `ukl/compact.h`, `ukl/histogram.h`)
    //    and check 100% bit-exact parity of `exec::run` (fast path) vs `run::run` (interpreter)!
    let lib_src = "#include <ukl/scan.h>\n#include <ukl/compact.h>\n#include <ukl/histogram.h>\n";
    let ls = super::source("/<kernels>/ukl_lib_a6.uglykl", lib_src, &[]).unwrap();
    let lt = super::c_tape(&ls).unwrap();
    let lp = super::lower::lower(&ls, &lt).unwrap();
    let k_sums = super::vector::vectorize(&lp, lp.kernel("ukl_scan_u32_tile_sums").unwrap()).unwrap();
    let k_tiles = super::vector::vectorize(&lp, lp.kernel("ukl_scan_u32_tiles").unwrap()).unwrap();
    let k_compact = super::vector::vectorize(&lp, lp.kernel("ukl_compact_u32").unwrap()).unwrap();
    let k_hist = super::vector::vectorize(&lp, lp.kernel("ukl_histogram_u32").unwrap()).unwrap();

    let ptr_arg = |p: usize| Arg::Bytes((p as u64).to_le_bytes().to_vec());
    let u32_struct = |ws: &[u32]| Arg::Bytes(ws.iter().flat_map(|w| w.to_le_bytes()).collect());
    let null = || ptr_arg(0);

    // 2a. Scan (normal + popcount, odd size 2500 across 3 tiles, plus in-place out == in):
    let n = 2500usize;
    let tiles = n.div_ceil(1024);
    let input: Vec<u32> = (0..n).map(|i| ((i as u32).wrapping_mul(2654435761)) ^ (i as u32)).collect();
    let sizes = [0u32; 36];
    for popcount in [0u32, 1u32] {
        let mut sums_exec = vec![0u32; tiles];
        let mut sums_interp = vec![0u32; tiles];
        let scan_args = u32_struct(&[n as u32, 0, popcount, 0]);
        let launch_t = Launch { grid: [tiles as u32, 1, 1], block: [256, 1, 1], local: 0, resident: 1, exec: super::run::Exec::Interpret };
        super::exec::run(&lp, &k_sums, &[scan_args.clone(), ptr_arg(input.as_ptr() as usize), ptr_arg(sums_exec.as_mut_ptr() as usize), ptr_arg(sizes.as_ptr() as usize), null(), null()], launch_t).unwrap();
        super::run::run(&lp, &k_sums, &[scan_args.clone(), ptr_arg(input.as_ptr() as usize), ptr_arg(sums_interp.as_mut_ptr() as usize), ptr_arg(sizes.as_ptr() as usize), null(), null()], launch_t).unwrap();
        assert_eq!(sums_exec, sums_interp, "ukl_scan_u32_tile_sums popcount={popcount}");

        let mut offsets = vec![0u32; tiles + 1];
        for t in 0..tiles {
            offsets[t + 1] = offsets[t].wrapping_add(sums_exec[t]);
        }
        let mut out_exec = vec![0u32; n + 1];
        let mut out_interp = vec![0u32; n + 1];
        let tile_args = u32_struct(&[n as u32, 1, popcount, 0]);
        super::exec::run(&lp, &k_tiles, &[tile_args.clone(), ptr_arg(input.as_ptr() as usize), ptr_arg(out_exec.as_mut_ptr() as usize), ptr_arg(offsets.as_ptr() as usize), ptr_arg(sizes.as_ptr() as usize), null(), null()], launch_t).unwrap();
        super::run::run(&lp, &k_tiles, &[tile_args.clone(), ptr_arg(input.as_ptr() as usize), ptr_arg(out_interp.as_mut_ptr() as usize), ptr_arg(offsets.as_ptr() as usize), ptr_arg(sizes.as_ptr() as usize), null(), null()], launch_t).unwrap();
        assert_eq!(out_exec, out_interp, "ukl_scan_u32_tiles popcount={popcount}");

        // Verify in-place scan (`out == in`) matches too!
        let mut inplace = input.clone();
        inplace.push(0);
        super::exec::run(&lp, &k_tiles, &[tile_args, ptr_arg(inplace.as_ptr() as usize), ptr_arg(inplace.as_mut_ptr() as usize), ptr_arg(offsets.as_ptr() as usize), ptr_arg(sizes.as_ptr() as usize), null(), null()], launch_t).unwrap();
        assert_eq!(inplace, out_interp, "ukl_scan_u32_tiles in-place popcount={popcount}");
    }

    // 2b. Compact:
    let mut comp_offsets = vec![0u32; n + 1];
    for i in 0..n {
        let keep = (i % 7 == 0) || (i / 32) % 5 == 0;
        comp_offsets[i + 1] = comp_offsets[i] + u32::from(keep);
    }
    let kept = comp_offsets[n] as usize;
    let mut comp_exec = vec![0u32; kept];
    let mut comp_interp = vec![0u32; kept];
    let comp_args = u32_struct(&[n as u32]);
    let launch_c = Launch { grid: [n.div_ceil(256) as u32, 1, 1], block: [256, 1, 1], local: 0, resident: 1, exec: super::run::Exec::Interpret };
    super::exec::run(&lp, &k_compact, &[comp_args.clone(), ptr_arg(input.as_ptr() as usize), ptr_arg(comp_offsets.as_ptr() as usize), ptr_arg(comp_exec.as_mut_ptr() as usize), null(), null()], launch_c).unwrap();
    super::run::run(&lp, &k_compact, &[comp_args, ptr_arg(input.as_ptr() as usize), ptr_arg(comp_offsets.as_ptr() as usize), ptr_arg(comp_interp.as_mut_ptr() as usize), null(), null()], launch_c).unwrap();
    assert_eq!(comp_exec, comp_interp, "ukl_compact_u32 parity");

    // 2c. Histogram (in-range + out-of-range bad flag):
    let width = 128usize;
    let parts = 3usize;
    let h_offsets = [0u32, 400, 1200, 2000];
    let mut codes: Vec<u32> = (0..2000).map(|i| ((i * 37 + 11) % width) as u32).collect();
    for with_bad in [false, true] {
        if with_bad {
            codes[777] = (width + 5) as u32;
        }
        let mut h_exec = vec![99u32; parts * width];
        let mut h_interp = vec![99u32; parts * width];
        let mut bad_exec = [0u32; 1];
        let mut bad_interp = [0u32; 1];
        let hist_args = u32_struct(&[width as u32]);
        let launch_h = Launch { grid: [parts as u32, 1, 1], block: [128, 1, 1], local: 0, resident: 1, exec: super::run::Exec::Interpret };
        super::exec::run(&lp, &k_hist, &[hist_args.clone(), ptr_arg(codes.as_ptr() as usize), ptr_arg(h_offsets.as_ptr() as usize), ptr_arg(h_exec.as_mut_ptr() as usize), ptr_arg(bad_exec.as_mut_ptr() as usize), null(), null()], launch_h).unwrap();
        super::run::run(&lp, &k_hist, &[hist_args, ptr_arg(codes.as_ptr() as usize), ptr_arg(h_offsets.as_ptr() as usize), ptr_arg(h_interp.as_mut_ptr() as usize), ptr_arg(bad_interp.as_mut_ptr() as usize), null(), null()], launch_h).unwrap();
        assert_eq!(h_exec, h_interp, "ukl_histogram_u32 with_bad={with_bad}");
        assert_eq!(bad_exec, bad_interp, "ukl_histogram_u32 bad flag with_bad={with_bad}");
    }

    // 3. Real-world throughput benchmark on 256 KiB (65,536 u32s = 64 tiles): `exec::run` (SME2/AVX-512/SVE2 fast path)
    //    vs `run::run` (UKL interpreter) for `ukl_scan_u32_tiles` (normal + popcount), `ukl_compact_u32`, `ukl_histogram_u32`.
    let bn = 65_536usize;
    let b_tiles = bn / 1024;
    let b_in: Vec<u32> = (0..bn).map(|i| ((i as u32).wrapping_mul(2654435761)) ^ 0xA5A5_5A5A).collect();
    let mut b_out = vec![0u32; bn + 1];
    let b_off = vec![0u32; b_tiles + 1];
    let launch_b = Launch { grid: [b_tiles as u32, 1, 1], block: [256, 1, 1], local: 0, resident: 1, exec: super::run::Exec::Interpret };
    let args_scan_pop = [u32_struct(&[bn as u32, 1, 1, 0]), ptr_arg(b_in.as_ptr() as usize), ptr_arg(b_out.as_mut_ptr() as usize), ptr_arg(b_off.as_ptr() as usize), ptr_arg(sizes.as_ptr() as usize), null(), null()];
    let args_scan_u32 = [u32_struct(&[bn as u32, 1, 0, 0]), ptr_arg(b_in.as_ptr() as usize), ptr_arg(b_out.as_mut_ptr() as usize), ptr_arg(b_off.as_ptr() as usize), ptr_arg(sizes.as_ptr() as usize), null(), null()];

    let reps_fast = 100usize;
    let reps_interp = 3usize;
    for (label, a) in [("scan_popcnt_u32", &args_scan_pop), ("scan_excl_u32", &args_scan_u32)] {
        let t0 = Instant::now();
        for _ in 0..reps_interp {
            super::run::run(&lp, &k_tiles, a, launch_b).unwrap();
        }
        let dt_i = t0.elapsed().as_secs_f64() / reps_interp as f64;
        let t1 = Instant::now();
        for _ in 0..reps_fast {
            super::exec::run(&lp, &k_tiles, a, launch_b).unwrap();
        }
        let dt_f = t1.elapsed().as_secs_f64() / reps_fast as f64;
        let bytes = (bn * 4) as f64;
        eprintln!(
            "BENCH [ukl_vec::exec A6] {label:16} (256KB, {:?}): interp={:.2} GB/s  fast_path={:.2} GB/s  speedup={:.1}x",
            rerail_ukl_lanes::wide_ops::wide_backend(),
            bytes / dt_i / 1e9,
            bytes / dt_f / 1e9,
            dt_i / dt_f,
        );
    }

    let b_codes: Vec<u32> = (0..bn).map(|i| ((i * 73 + 19) & 255) as u32).collect();
    let bh_off = [0u32, bn as u32];
    let mut bh_out = vec![0u32; 256];
    let mut bh_bad = [0u32; 1];
    let launch_bh = Launch { grid: [1, 1, 1], block: [256, 1, 1], local: 0, resident: 1, exec: super::run::Exec::Interpret };
    let args_hist = [u32_struct(&[256]), ptr_arg(b_codes.as_ptr() as usize), ptr_arg(bh_off.as_ptr() as usize), ptr_arg(bh_out.as_mut_ptr() as usize), ptr_arg(bh_bad.as_mut_ptr() as usize), null(), null()];
    let t0 = Instant::now();
    for _ in 0..reps_interp {
        super::run::run(&lp, &k_hist, &args_hist, launch_bh).unwrap();
    }
    let dt_i = t0.elapsed().as_secs_f64() / reps_interp as f64;
    let t1 = Instant::now();
    for _ in 0..reps_fast {
        super::exec::run(&lp, &k_hist, &args_hist, launch_bh).unwrap();
    }
    let dt_f = t1.elapsed().as_secs_f64() / reps_fast as f64;
    let bytes = (bn * 4) as f64;
    eprintln!(
        "BENCH [ukl_vec::exec A6] {:16} (256KB, {:?}): interp={:.2} GB/s  fast_path={:.2} GB/s  speedup={:.1}x",
        "histogram_u32",
        rerail_ukl_lanes::wide_ops::wide_backend(),
        bytes / dt_i / 1e9,
        bytes / dt_f / 1e9,
        dt_i / dt_f,
    );
}

/// A row of a thread's array chosen by each lane (`r.cols[k]`, `k` in lanes) passed to a called function: each lane's
/// address its own row's, no lanes' base of a woven frame (`weave`), so the version it calls takes the pointer in lanes.
/// The delta library's `own_print(r.o, row, r.keys.cols[k], ...)`, `ow_hash` and `ow_same` were passed it by a version
/// taking it as one pointer (its uniform version's place woven): their Rust did not compile.
#[test]
fn a_row_each_lane_chooses_is_passed_in_lanes() {
    let pre = "typedef struct K { uint32_t cols[4][8]; uint32_t len[4]; uint32_t n; } K;\n\
               UKL_SHARED uint32_t pr(uint32_t i, UKL_PRIVATE const uint32_t* key, uint32_t nk) { uint32_t h = i; for (uint32_t j = 0u; j < nk; j++) h = h * 31u + key[j]; return h; }\n\
               UKL_INLINE void fill(UKL_PRIVATE K* r, uint32_t lid) { r->n = 4u; for (uint32_t a = 0u; a < 4u; a++) { r->len[a] = a + 1u; for (uint32_t b = 0u; b < 8u; b++) r->cols[a][b] = lid + a + b; } }\n";
    for body in [
        "    K r;\n    fill(&r, lid);\n    uint32_t k = out[lid] & 3u;\n    out[lid] = pr(lid, r.cols[k], r.len[k]);",
        "    K r;\n    fill(&r, lid);\n    for (uint32_t k = out[lid] & 3u; k < r.n; k++) out[lid] += pr(lid, r.cols[k], r.len[k]);",
    ] {
        let rust = group_rust_at(pre, "LID0,     uint32_t, lid, ", body, 8).unwrap_or_else(|e| panic!("{e}"));
        let versions: Vec<&str> = rust.lines().filter(|l| l.contains(" fn b") && l.contains("_pr(")).collect();
        assert!(versions.iter().any(|l| l.contains("a1_0: uint32x4_t")), "no version of `pr` takes the row in lanes:\n{rust}");
    }
}

/// Compiler hints for scatter/gather-bound kernels: `ukl_prefetch`, `ukl_lanes_all_equal` + `ukl_lanes_first`
/// (chunk-local uniformity specialization without cross-chunk sync), and `UKL_UNROLL_2` / `UKL_UNROLL_4`
/// (SSA loop unrolling for memory-level parallelism).
#[test]
fn compiler_hints_prefetch_uniform_and_unroll_lower_and_match_scalar() {
    let src = r#"
#include <ukl/memory.h>
#include <ukl/group.h>
UKL_DEFINE_KERNEL(test, hinted_gather,
                  ROBUFFER, uint32_t, keys, "[64]",
                  ROBUFFER, uint32_t, vals, "[64]",
                  RWBUFFER, uint32_t, out,  "[64]",
                  ARGS,     uint32_t, n,    ,
                  LID0,     uint32_t, lid,  )
{
    uint32_t base = keys[lid];
    uint32_t acc = 0u;
    if (UKL_LIKELY(ukl_lanes_all_equal(base))) {
        uint32_t ub = ukl_lanes_first(base);
        for (uint32_t k = 0u; UKL_UNROLL_4(k < n); k++) {
            ukl_prefetch(&vals[(ub + k) & 63u]);
            acc += vals[(ub + k) & 63u] + k;
        }
    } else {
        for (uint32_t k = 0u; UKL_UNROLL_2(k < n); k++) {
            uint32_t idx = (base + k) & 63u;
            ukl_prefetch(&vals[idx]);
            acc += vals[idx] + k;
        }
    }
    out[lid] = acc;
}
"#;
    let s = super::source("/<test>/hinted_gather.uglykl", src, &[]).unwrap();
    let t = super::c_tape(&s).unwrap();
    let p = super::lower::lower(&s, &t).unwrap();
    let k = super::vector::vectorize(&p, p.kernel("hinted_gather").unwrap()).unwrap();
    let ssa = super::rsa::jit_ssa(&p, &k, super::exec::kept_inline()).unwrap();
    assert!(!ssa.funcs[0].cross, "chunk-local hints must not force cross-lane chunking");

    // Verify AOT Rust codegen emits `all_eq_r`, `prefetch_u`, `prefetch_w`, and unrolled loop bodies (AVX-512 w=16).
    let rust = super::rsa::kernel_for(&p, &k, 16, super::rs::Target::Avx512).unwrap();
    assert!(rust.contains("all_eq_r("), "missing chunk-local `all_eq_r`:\n{rust}");
    assert!(rust.contains("prefetch_u("), "missing uniform `prefetch_u`:\n{rust}");
    assert!(rust.contains("prefetch_w("), "missing varying `prefetch_w`:\n{rust}");
    assert!(rust.matches("prefetch_u(").count() >= 4, "UKL_UNROLL_4 should unroll uniform loop 4x:\n{rust}");
    assert!(rust.matches("prefetch_w(").count() >= 2, "UKL_UNROLL_2 should unroll varying loop 2x:\n{rust}");

    // Verify live Cranelift JIT + interpreter parity on both uniform (`all_equal == true`) and divergent keys.
    let vals: Vec<u32> = (0..64u32).map(|i| i.wrapping_mul(17) ^ 0x55aa).collect();
    for (label, keys) in [
        ("uniform_keys", vec![7u32; 64]),
        ("divergent_keys", (0..64u32).map(|i| i & 15).collect::<Vec<_>>()),
    ] {
        for n in [0u32, 1, 3, 4, 7, 10] {
            let mut out_jit = vec![0u32; 64];
            let mut out_interp = vec![0u32; 64];
            let mk_args = |out: &mut Vec<u32>| {
                vec![
                    super::run::Arg::Bytes((keys.as_ptr() as u64).to_le_bytes().to_vec()),
                    super::run::Arg::Bytes((vals.as_ptr() as u64).to_le_bytes().to_vec()),
                    super::run::Arg::Bytes((out.as_mut_ptr() as u64).to_le_bytes().to_vec()),
                    super::run::Arg::Bytes(n.to_le_bytes().to_vec()),
                    super::run::Arg::Bytes(vec![0; 8]),
                    super::run::Arg::Bytes(vec![0; 4]),
                ]
            };
            let launch = super::run::Launch { grid: [1, 1, 1], block: [50, 1, 1], local: 0, resident: 1, exec: super::run::Exec::Ssa };
            super::exec::run(&p, &k, &mk_args(&mut out_jit), launch).unwrap();
            super::run::run(&p, &k, &mk_args(&mut out_interp), launch).unwrap();
            assert_eq!(out_jit, out_interp, "{label} n={n}: JIT vs interpreter mismatch");
            for i in 0..50usize {
                let mut want = 0u32;
                for kk in 0..n {
                    want = want.wrapping_add(vals[((keys[i] + kk) & 63) as usize]).wrapping_add(kk);
                }
                assert_eq!(out_jit[i], want, "{label} n={n} lane {i}");
            }
        }
    }
}
