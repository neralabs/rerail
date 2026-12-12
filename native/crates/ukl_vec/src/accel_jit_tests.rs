//! End-to-end Cranelift JIT hardware tests for ARM64 SME2, Apple AMX, and x86-64 AVX-512/AVX2
//! accelerators.
//!
//! Raw `sme_*` / `amx_*` opcode tests run on AArch64 silicon (SME2 on Apple M4/M5, AMX on Apple
//! M1–M3); the unified `ukl_vec::cl` streaming-vector and `cl::tile` 16×16×K GEMM tests run across
//! both AArch64 and x86-64 hosts.

#[cfg(target_arch = "aarch64")]
use cranelift_codegen::ir::types::{I32, I64};
#[cfg(target_arch = "aarch64")]
use cranelift_codegen::ir::{AbiParam, InstBuilder, Signature, UserFuncName};
#[cfg(target_arch = "aarch64")]
use cranelift_codegen::settings::Configurable;
#[cfg(target_arch = "aarch64")]
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
#[cfg(target_arch = "aarch64")]
use cranelift_module::{Linkage, Module};

#[repr(align(64))]
struct Aligned64<T>(T);

#[cfg(target_arch = "aarch64")]
fn has_sme2() -> bool {
    rerail_ukl_lanes::matrix::sme2_available()
}

#[cfg(target_arch = "aarch64")]
fn host_svl_bytes() -> usize {
    let mut m = jit_module();
    let mut sig = Signature::new(m.isa().default_call_conv());
    sig.returns.push(AbiParam::new(I64));
    let id = m.declare_function("sme_svl_helper", Linkage::Local, &sig).unwrap();
    let mut ctx = m.make_context();
    ctx.func.signature = sig;
    ctx.func.name = UserFuncName::user(0, 99);
    let mut fc = FunctionBuilderContext::new();
    {
        let mut b = FunctionBuilder::new(&mut ctx.func, &mut fc);
        let e = b.create_block();
        b.switch_to_block(e);
        let svl = b.ins().sme_rdsvl();
        b.ins().return_(&[svl]);
        b.seal_all_blocks();
        b.finalize();
    }
    m.define_function(id, &mut ctx).unwrap_or_else(|e| panic!("{e:?}"));
    m.finalize_definitions().unwrap();
    let f = m.get_finalized_function(id);
    // SAFETY: signature is `extern "C" fn() -> i64`.
    let f = unsafe { std::mem::transmute::<*const u8, extern "C" fn() -> i64>(f) };
    f() as usize
}

#[cfg(target_arch = "aarch64")]
fn has_amx() -> bool {
    #[cfg(target_os = "macos")]
    {
        rerail_ukl_lanes::matrix::amx::available()
    }
    #[cfg(not(target_os = "macos"))]
    {
        false
    }
}

#[cfg(target_arch = "aarch64")]
fn jit_module() -> cranelift_jit::JITModule {
    let mut flags = cranelift_codegen::settings::builder();
    for (k, v) in [("opt_level", "speed"), ("enable_verifier", "true")] {
        flags.set(k, v).unwrap();
    }
    let isa = cranelift_native::builder()
        .unwrap()
        .finish(cranelift_codegen::settings::Flags::new(flags))
        .unwrap();
    let b = cranelift_jit::JITBuilder::with_isa(isa, cranelift_module::default_libcall_names());
    cranelift_jit::JITModule::new(b)
}

/// Compiles and executes `sme_rdsvl` via Cranelift JIT: verifies streaming vector length is a
/// positive multiple of 16 bytes (64 bytes = 512 bits on Apple M4/M5).
#[cfg(target_arch = "aarch64")]
#[test]
fn sme2_jit_rdsvl_returns_streaming_vector_length() {
    if !has_sme2() {
        return;
    }
    let mut m = jit_module();
    let mut sig = Signature::new(m.isa().default_call_conv());
    sig.returns.push(AbiParam::new(I64));
    let id = m.declare_function("sme_svl", Linkage::Local, &sig).unwrap();
    let mut ctx = m.make_context();
    ctx.func.signature = sig;
    ctx.func.name = UserFuncName::user(0, 0);
    let mut fc = FunctionBuilderContext::new();
    {
        let mut b = FunctionBuilder::new(&mut ctx.func, &mut fc);
        let e = b.create_block();
        b.switch_to_block(e);
        let svl = b.ins().sme_rdsvl();
        b.ins().return_(&[svl]);
        b.seal_all_blocks();
        b.finalize();
    }
    m.define_function(id, &mut ctx).unwrap_or_else(|e| panic!("{e:?}"));
    m.finalize_definitions().unwrap();
    let f = m.get_finalized_function(id);
    // SAFETY: signature is `extern "C" fn() -> i64`.
    let f = unsafe { std::mem::transmute::<*const u8, extern "C" fn() -> i64>(f) };
    let svl = f();
    assert!(svl >= 16 && svl % 16 == 0, "unexpected SVL: {svl}");
}

/// Compiles and executes a 512-bit streaming SVE2 ALU kernel (`smstart` -> `ptrue` -> `ld1w` ->
/// `add`/`eor`/`cnt` -> `st1w` -> `smstop`) via Cranelift JIT and checks every lane against scalar.
#[cfg(target_arch = "aarch64")]
#[test]
fn sme2_jit_streaming_vector_alu_matches_scalar() {
    if !has_sme2() {
        return;
    }
    let svl_lanes = host_svl_bytes() / 4;
    let mut m = jit_module();
    let ptr = m.target_config().pointer_type();
    let mut sig = Signature::new(m.isa().default_call_conv());
    for _ in 0..4 {
        sig.params.push(AbiParam::new(ptr));
    }
    let id = m.declare_function("sme_alu", Linkage::Local, &sig).unwrap();
    let mut ctx = m.make_context();
    ctx.func.signature = sig;
    ctx.func.name = UserFuncName::user(0, 1);
    let mut fc = FunctionBuilderContext::new();
    {
        let mut b = FunctionBuilder::new(&mut ctx.func, &mut fc);
        let e = b.create_block();
        b.append_block_params_for_function_params(e);
        b.switch_to_block(e);
        let (pa, pb, psum, pcnt) = (
            b.block_params(e)[0],
            b.block_params(e)[1],
            b.block_params(e)[2],
            b.block_params(e)[3],
        );
        b.ins().sme_smstart(1); // smstart sm
        b.ins().sme_ptrue_s();
        let va = b.ins().sme_ld1w(pa);
        let vb = b.ins().sme_ld1w(pb);
        let vsum = b.ins().sme_add_z32(va, vb);
        let vxor = b.ins().sme_eor_z(va, vb);
        let vcnt = b.ins().sme_cnt_z32(vxor);
        b.ins().sme_st1w(psum, vsum);
        b.ins().sme_st1w(pcnt, vcnt);
        b.ins().sme_smstop(1); // smstop sm
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
    }
    m.define_function(id, &mut ctx).unwrap_or_else(|e| panic!("{e:?}"));
    m.finalize_definitions().unwrap();
    let f = m.get_finalized_function(id);
    // SAFETY: signature is `extern "C" fn(*const u32, *const u32, *mut u32, *mut u32)`.
    let f = unsafe {
        std::mem::transmute::<*const u8, extern "C" fn(*const u32, *const u32, *mut u32, *mut u32)>(f)
    };
    let a: Vec<u32> = (0..svl_lanes).map(|i| 0x0102_0304u32.wrapping_mul(i as u32 + 1)).collect();
    let b: Vec<u32> = (0..svl_lanes).map(|i| 0x1020_3040u32 ^ ((i as u32) << 12)).collect();
    let mut out_sum = vec![0u32; svl_lanes];
    let mut out_cnt = vec![0u32; svl_lanes];
    f(a.as_ptr(), b.as_ptr(), out_sum.as_mut_ptr(), out_cnt.as_mut_ptr());
    let want_sum: Vec<u32> = (0..svl_lanes).map(|i| a[i].wrapping_add(b[i])).collect();
    let want_cnt: Vec<u32> = (0..svl_lanes).map(|i| (a[i] ^ b[i]).count_ones()).collect();
    assert_eq!(out_sum, want_sum, "SME2 JIT add.s mismatch");
    assert_eq!(out_cnt, want_cnt, "SME2 JIT eor + cnt.s mismatch");
}

/// Compiles and executes an SME2 ZA 16×16 `f32` outer-product matrix multiply (`fmopa za0.s` +
/// `mova za0h.s[w12, #0]`) via Cranelift JIT directly on hardware.
#[cfg(target_arch = "aarch64")]
#[test]
fn sme2_jit_fmopa_16x16_matmul_matches_scalar() {
    if !has_sme2() {
        return;
    }
    let n = host_svl_bytes() / 4; // 16 on Apple M4/M5
    let mut m = jit_module();
    let ptr = m.target_config().pointer_type();
    let mut sig = Signature::new(m.isa().default_call_conv());
    for _ in 0..3 {
        sig.params.push(AbiParam::new(ptr));
    }
    sig.params.push(AbiParam::new(I64)); // k_dim
    let id = m.declare_function("sme_fmopa_mm", Linkage::Local, &sig).unwrap();
    let mut ctx = m.make_context();
    ctx.func.signature = sig;
    ctx.func.name = UserFuncName::user(0, 2);
    let mut fc = FunctionBuilderContext::new();
    {
        let mut b = FunctionBuilder::new(&mut ctx.func, &mut fc);
        let entry = b.create_block();
        let k_loop = b.create_block();
        let drain = b.create_block();
        let exit = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.append_block_param(k_loop, I64);
        b.append_block_param(drain, I64);

        b.switch_to_block(entry);
        let (pa_col, pb_row, pc_out, k_dim) = (
            b.block_params(entry)[0],
            b.block_params(entry)[1],
            b.block_params(entry)[2],
            b.block_params(entry)[3],
        );
        let svl = b.ins().sme_rdsvl();
        b.ins().sme_smstart(0); // smstart (sm + za)
        b.ins().sme_zero_za(0xff);
        b.ins().sme_ptrue_s();
        let zero64 = b.ins().iconst(I64, 0);
        b.ins().jump(k_loop, &[zero64.into()]);

        // Outer-product loop: for k in 0..k_dim { fmopa za0.s, p0/m, p0/m, A_col[k], B_row[k] }
        b.switch_to_block(k_loop);
        let k = b.block_params(k_loop)[0];
        let off = b.ins().imul(k, svl);
        let a_ptr = b.ins().iadd(pa_col, off);
        let b_ptr = b.ins().iadd(pb_row, off);
        let va = b.ins().sme_ld1w(a_ptr);
        let vb = b.ins().sme_ld1w(b_ptr);
        b.ins().sme_fmopa_za32(va, vb, 0);
        let k_next = b.ins().iadd_imm(k, 1);
        let more_k = b.ins().icmp(
            cranelift_codegen::ir::condcodes::IntCC::UnsignedLessThan,
            k_next,
            k_dim,
        );
        b.ins().brif(more_k, k_loop, &[k_next.into()], drain, &[zero64.into()]);

        // Drain horizontal slices of za0.s into C[row * n .. (row + 1) * n]
        b.switch_to_block(drain);
        let row = b.block_params(drain)[0];
        let row32 = b.ins().ireduce(I32, row);
        let vr = b.ins().sme_read_za32_h(row32, 0);
        let row_off = b.ins().imul(row, svl);
        let c_ptr = b.ins().iadd(pc_out, row_off);
        b.ins().sme_st1w(c_ptr, vr);
        let row_next = b.ins().iadd_imm(row, 1);
        let n_lanes = b.ins().ushr_imm(svl, 2);
        let more_r = b.ins().icmp(
            cranelift_codegen::ir::condcodes::IntCC::UnsignedLessThan,
            row_next,
            n_lanes,
        );
        b.ins().brif(more_r, drain, &[row_next.into()], exit, &[]);

        b.switch_to_block(exit);
        b.ins().sme_smstop(0); // smstop (sm + za)
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
    }
    m.define_function(id, &mut ctx).unwrap_or_else(|e| panic!("{e:?}"));
    m.finalize_definitions().unwrap();
    let f = m.get_finalized_function(id);
    // SAFETY: signature is `extern "C" fn(*const f32, *const f32, *mut f32, i64)`.
    let f = unsafe {
        std::mem::transmute::<*const u8, extern "C" fn(*const f32, *const f32, *mut f32, i64)>(f)
    };

    let k_dim = 4usize;
    // A stored column-major (k_dim columns of length n), B stored row-major (k_dim rows of length n)
    let a_cols: Vec<f32> = (0..k_dim * n).map(|i| ((i % 7) as f32) - 3.0).collect();
    let b_rows: Vec<f32> = (0..k_dim * n).map(|i| ((i % 5) as f32) * 0.5 + 1.0).collect();
    let mut c_out = vec![0.0f32; n * n];
    f(a_cols.as_ptr(), b_rows.as_ptr(), c_out.as_mut_ptr(), k_dim as i64);

    for r in 0..n {
        for c in 0..n {
            let mut want = 0.0f32;
            for k in 0..k_dim {
                want += a_cols[k * n + r] * b_rows[k * n + c];
            }
            assert!(
                (c_out[r * n + c] - want).abs() < 1e-4,
                "SME2 JIT fmopa mismatch at ({r},{c}): got {}, want {want}",
                c_out[r * n + c]
            );
        }
    }
}

/// Compiles and executes an Apple Silicon AMX 16×16 `f32` outer-product (`amx_set` -> `LDX`/`LDY`/
/// `FMA32`/`STZ` -> `amx_clr`) via Cranelift JIT on M1–M3 Apple Silicon.
#[cfg(target_arch = "aarch64")]
#[test]
fn amx_jit_fma32_16x16_outer_product_matches_scalar() {
    if !has_amx() {
        return;
    }
    let mut m = jit_module();
    let ptr = m.target_config().pointer_type();
    let mut sig = Signature::new(m.isa().default_call_conv());
    for _ in 0..3 {
        sig.params.push(AbiParam::new(ptr));
    }
    let id = m.declare_function("amx_outer_f32", Linkage::Local, &sig).unwrap();
    let mut ctx = m.make_context();
    ctx.func.signature = sig;
    ctx.func.name = UserFuncName::user(0, 3);
    let mut fc = FunctionBuilderContext::new();
    {
        let mut b = FunctionBuilder::new(&mut ctx.func, &mut fc);
        let e = b.create_block();
        b.append_block_params_for_function_params(e);
        b.switch_to_block(e);
        let (px, py, pz) = (b.block_params(e)[0], b.block_params(e)[1], b.block_params(e)[2]);

        b.ins().amx_set();
        // op 0 = LDX (reg 0 -> descriptor = px), op 1 = LDY (reg 0 -> descriptor = py)
        b.ins().amx_op(px, 0);
        b.ins().amx_op(py, 1);
        // op 12 = FMA32: y_off=0, x_off=0, z_row=0, skip_z=1 (bit 27) -> Z[i*4][j] = Y[i] * X[j]
        let fma_desc = b.ins().iconst(I64, 1i64 << 27);
        b.ins().amx_op(fma_desc, 12);
        // op 5 = STZ: store Z rows 0, 4, 8, ..., 60 (row index in bits 61:56)
        for i in 0..16u64 {
            let dst = b.ins().iadd_imm(pz, (i * 64) as i64);
            let row_bits = b.ins().iconst(I64, ((i * 4) << 56) as i64);
            let stz_desc = b.ins().bor(dst, row_bits);
            b.ins().amx_op(stz_desc, 5);
        }
        b.ins().amx_clr();
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
    }
    m.define_function(id, &mut ctx).unwrap_or_else(|e| panic!("{e:?}"));
    m.finalize_definitions().unwrap();
    let f = m.get_finalized_function(id);
    // SAFETY: signature is `extern "C" fn(*const f32, *const f32, *mut f32)`.
    let f = unsafe { std::mem::transmute::<*const u8, extern "C" fn(*const f32, *const f32, *mut f32)>(f) };

    let x = Aligned64(std::array::from_fn::<f32, 16, _>(|i| (i as f32) + 1.0));
    let y = Aligned64(std::array::from_fn::<f32, 16, _>(|i| (i as f32) * 0.5 - 2.0));
    let mut z = Aligned64([0.0f32; 256]);
    f(x.0.as_ptr(), y.0.as_ptr(), z.0.as_mut_ptr());

    for r in 0..16 {
        for c in 0..16 {
            let want = y.0[r] * x.0[c];
            assert!(
                (z.0[r * 16 + c] - want).abs() < 1e-5,
                "AMX JIT fma32 mismatch at ({r},{c}): got {}, want {want}",
                z.0[r * 16 + c]
            );
        }
    }
}

/// End-to-end test of `ukl_vec::cl`'s automatic 512-bit SME2 streaming-SVE2 lowering: compiles real
/// UKL C kernels (32-bit integer ALU + popcount + `lid`, and 32-bit float loop) through
/// `lower -> vector -> rsa::jit_ssa -> cl::compile_listed -> exec::run`, verifies bit-exact parity
/// against scalar across both full 16-lane chunks and partial tail lanes (`n = 50`), and checks that
/// Apple M4/M5 emits live `smstart` / `ld1w` / `mul` / `cnt` / `fadd` / `fmul` / `st1w` / `smstop`.
#[test]
fn ukl_cl_end_to_end_sme2_streaming_u32_and_f32_kernels() {
    use crate::run::{Arg, Exec, Launch};

    let ptr_arg = |p: *const u8| Arg::Bytes((p as u64).to_le_bytes().to_vec());

    let src_u32 = r#"
#include <ukl/memory.h>
#include <ukl/group.h>
UKL_DEFINE_KERNEL(test, sme_u32,
                  ROBUFFER, uint32_t, a,   "[64]",
                  ROBUFFER, uint32_t, b,   "[64]",
                  RWBUFFER, uint32_t, out, "[64]",
                  LID0,     uint32_t, lid, )
{
    uint32_t x = a[lid];
    uint32_t y = b[lid];
    uint32_t s = x + y;
    uint32_t d = x - y;
    uint32_t p = ukl_popcount32(x | y);
    out[lid] = ((s * d) ^ p) + (lid & 7u) + 13u;
}
"#;
    let s_u32 = crate::source("/<test>/sme_u32.uglykl", src_u32, &[]).unwrap();
    let t_u32 = crate::c_tape(&s_u32).unwrap();
    let prog_u32 = crate::lower::lower(&s_u32, &t_u32).unwrap();
    let k_u32 = crate::vector::vectorize(&prog_u32, prog_u32.kernel("sme_u32").unwrap()).unwrap();
    let ssa_u32 = crate::rsa::jit_ssa(&prog_u32, &k_u32, crate::exec::kept_inline()).unwrap();
    let (compiled_u32, _) = crate::cl::compile_listed(&ssa_u32, "sme_u32", 0, &crate::exec::places()).unwrap();
    let dis_u32 = compiled_u32.listing.join("\n");
    #[cfg(target_arch = "aarch64")]
    if has_sme2() && host_svl_bytes() == 64 {
        assert_eq!(compiled_u32.width, 16, "SME2 streaming kernel should pick w=16");
        for tok in ["smstart sm", "ld1w", "add", "sub", "mul", "cnt", "st1w", "smstop sm"] {
            assert!(dis_u32.contains(tok), "missing `{tok}` in SME2 u32 listing:\n{dis_u32}");
        }
    }
    #[cfg(target_arch = "x86_64")]
    if rerail_ukl_lanes::x86::avx512() {
        assert!(compiled_u32.width >= 16, "AVX-512 kernel should pick w>=16, got {}", compiled_u32.width);
        assert!(
            dis_u32.contains("vmovdqu64") || dis_u32.contains("zmm"),
            "missing 512-bit EVEX op in AVX-512 u32 listing:\n{dis_u32}"
        );
    }
    let _ = k_u32.cl_slot(32).set(Ok(compiled_u32));

    // Launch with n = 50 threads: 3 full 16-lane chunks (48 lanes) + 2 partial-tail lanes.
    let n = 50usize;
    let a: Vec<u32> = (0..64u32).map(|i| 0x1020_0001u32.wrapping_mul(i + 1)).collect();
    let b: Vec<u32> = (0..64u32).map(|i| 0x0003_0007u32 ^ (i.wrapping_mul(17))).collect();
    let mut out = vec![0u32; 64];
    let args = [
        ptr_arg(a.as_ptr().cast()),
        ptr_arg(b.as_ptr().cast()),
        ptr_arg(out.as_mut_ptr().cast()),
        Arg::Bytes(vec![0; 8]),
        Arg::Bytes(vec![0; 4]),
    ];
    let launch = Launch { grid: [1, 1, 1], block: [n as u32, 1, 1], local: 0, resident: 1, exec: Exec::Ssa };
    crate::exec::run(&prog_u32, &k_u32, &args, launch).unwrap();
    for i in 0..n {
        let (x, y) = (a[i], b[i]);
        let want = (x.wrapping_add(y).wrapping_mul(x.wrapping_sub(y)) ^ (x | y).count_ones())
            .wrapping_add((i as u32) & 7)
            .wrapping_add(13);
        assert_eq!(out[i], want, "sme_u32 mismatch at lane {i}");
    }
    for (i, &val) in out.iter().enumerate().take(64).skip(n) {
        assert_eq!(val, 0, "sme_u32 wrote past active lane {i}");
    }

    // Kernel 2: 32-bit float arithmetic inside a uniform loop (`fadd`/`fsub`/`fmul` + `dup` + `ld1w`/`st1w`).
    let src_f32 = r#"
#include <ukl/memory.h>
#include <ukl/group.h>
UKL_DEFINE_KERNEL(test, sme_f32,
                  ROBUFFER, float,    a,   "[256]",
                  ROBUFFER, float,    b,   "[256]",
                  RWBUFFER, float,    out, "[64]",
                  LID0,     uint32_t, lid, )
{
    for (uint32_t k = 0u; k < 4u; k++) {
        float prev = out[lid];
        float prod = a[k * 64u + lid] * b[k * 64u + lid];
        out[lid] = (prev + prod) - 0.5f;
    }
}
"#;
    let s_f32 = crate::source("/<test>/sme_f32.uglykl", src_f32, &[]).unwrap();
    let t_f32 = crate::c_tape(&s_f32).unwrap();
    let prog_f32 = crate::lower::lower(&s_f32, &t_f32).unwrap();
    let k_f32 = crate::vector::vectorize(&prog_f32, prog_f32.kernel("sme_f32").unwrap()).unwrap();
    let ssa_f32 = crate::rsa::jit_ssa(&prog_f32, &k_f32, crate::exec::kept_inline()).unwrap();
    let (compiled_f32, _) = crate::cl::compile_listed(&ssa_f32, "sme_f32", 0, &crate::exec::places()).unwrap();
    let dis_f32 = compiled_f32.listing.join("\n");
    #[cfg(target_arch = "aarch64")]
    if has_sme2() && host_svl_bytes() == 64 {
        assert_eq!(compiled_f32.width, 16, "SME2 f32 kernel should pick w=16");
        for tok in ["smstart sm", "ld1w", "fmul", "fadd", "fsub", "st1w", "smstop sm"] {
            assert!(dis_f32.contains(tok), "missing `{tok}` in SME2 f32 listing:\n{dis_f32}");
        }
    }
    #[cfg(target_arch = "x86_64")]
    if rerail_ukl_lanes::x86::avx512() {
        assert!(compiled_f32.width >= 16, "AVX-512 f32 kernel should pick w>=16, got {}", compiled_f32.width);
        assert!(
            dis_f32.contains("vmovdqu64") || dis_f32.contains("zmm"),
            "missing 512-bit EVEX op in AVX-512 f32 listing:\n{dis_f32}"
        );
    }
    let _ = k_f32.cl_slot(32).set(Ok(compiled_f32));

    let af: Vec<f32> = (0..256).map(|i| ((i % 11) as f32) * 0.25 - 1.0).collect();
    let bf: Vec<f32> = (0..256).map(|i| ((i % 7) as f32) * 0.5 + 0.5).collect();
    let mut outf = vec![0.0f32; 64];
    let fargs = [
        ptr_arg(af.as_ptr().cast()),
        ptr_arg(bf.as_ptr().cast()),
        ptr_arg(outf.as_mut_ptr().cast()),
        Arg::Bytes(vec![0; 8]),
        Arg::Bytes(vec![0; 4]),
    ];
    crate::exec::run(&prog_f32, &k_f32, &fargs, launch).unwrap();
    for i in 0..n {
        let mut want = 0.0f32;
        for k in 0..4 {
            want = (want + af[k * 64 + i] * bf[k * 64 + i]) - 0.5;
        }
        assert!((outf[i] - want).abs() < 1e-5, "sme_f32 mismatch at lane {i}: got {}, want {want}", outf[i]);
    }
}

/// End-to-end test of `ukl_vec::cl::tile::compile_tile_gemm_f32_listed`: verifies 16×16×K `f32`
/// GEMM on every architecture's native accelerator (SME2 ZA on M4/M5, Apple AMX on M1–M3, AVX-512
/// ZMM on EPYC/Zen4+, AVX2 YMM on x86-64, NEON/SSE2 fallback) for K = 1, 4, and 64.
#[test]
fn ukl_cl_tile_gemm_f32_runs_on_host_accelerator() {
    use crate::cl::tile::{TileBackend, compile_tile_gemm_f32_listed};

    let tile = compile_tile_gemm_f32_listed().expect("compile_tile_gemm_f32_listed");
    let dis = tile.disasm().unwrap_or("");
    match tile.backend() {
        TileBackend::Sme2Za => {
            assert!(dis.contains("fmopa") && dis.contains("smstart"), "expected SME2 fmopa in:\n{dis}");
        }
        TileBackend::AppleAmx => {
            assert!(dis.contains("amx") || dis.contains("0x00201"), "expected AMX ops in:\n{dis}");
        }
        TileBackend::Avx512Zmm => {
            assert!(
                dis.contains("vmovdqu64") || dis.contains("zmm"),
                "expected EVEX 512-bit ops in:\n{dis}"
            );
        }
        TileBackend::Avx2Ymm => {
            assert!(
                dis.contains("ymm")
                    || dis.contains("vextracti128")
                    || dis.contains("vinserti128")
                    || dis.contains("vfmadd213ps"),
                "expected AVX2 ops in:\n{dis}"
            );
        }
        TileBackend::Simd128 => {}
    }

    for k_dim in [1usize, 4, 64] {
        let mut a = vec![0.0f32; k_dim * 16 + 16];
        let mut b = vec![0.0f32; k_dim * 16 + 16];
        // Align slices to 64 bytes for AMX/SME2/AVX-512.
        let a_off = ((64 - (a.as_ptr() as usize % 64)) % 64) / 4;
        let b_off = ((64 - (b.as_ptr() as usize % 64)) % 64) / 4;
        let a_slice = &mut a[a_off..a_off + k_dim * 16];
        let b_slice = &mut b[b_off..b_off + k_dim * 16];
        for i in 0..k_dim * 16 {
            a_slice[i] = ((i % 7) as f32) * 0.25 - 0.75;
            b_slice[i] = ((i % 5) as f32) * 0.5 + 0.25;
        }
        let mut c = Aligned64([0.0f32; 256]);
        // SAFETY: aligned buffers hold k_dim * 16 and 256 f32 elements respectively.
        unsafe { tile.run(a_slice.as_ptr(), b_slice.as_ptr(), c.0.as_mut_ptr(), k_dim) };

        for r in 0..16 {
            for col in 0..16 {
                let mut want = 0.0f32;
                for k in 0..k_dim {
                    want += a_slice[k * 16 + r] * b_slice[k * 16 + col];
                }
                assert!(
                    (c.0[r * 16 + col] - want).abs() < 1e-3,
                    "{:?} K={k_dim} mismatch at ({r},{col}): got {}, want {want}",
                    tile.backend(),
                    c.0[r * 16 + col]
                );
            }
        }
    }
}

#[cfg(target_arch = "aarch64")]
#[test]
fn aarch64_prefetch_emits_and_runs_prfm() {
    use cranelift_codegen::ir::types::I64;
    use cranelift_codegen::ir::{AbiParam, InstBuilder, UserFuncName};
    use cranelift_codegen::settings::Configurable;
    use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
    use cranelift_jit::{JITBuilder, JITModule};
    use cranelift_module::Module;

    let mut flags = cranelift_codegen::settings::builder();
    flags.set("opt_level", "speed").unwrap();
    let isa = cranelift_native::builder()
        .unwrap()
        .finish(cranelift_codegen::settings::Flags::new(flags))
        .unwrap();
    let mut module = JITModule::new(JITBuilder::with_isa(isa, cranelift_module::default_libcall_names()));
    let mut sig = module.make_signature();
    sig.params.push(AbiParam::new(I64));
    let id = module.declare_anonymous_function(&sig).unwrap();
    let mut ctx = module.make_context();
    ctx.func.signature = sig;
    ctx.func.name = UserFuncName::user(0, id.as_u32());
    let mut fc = FunctionBuilderContext::new();
    {
        let mut b = FunctionBuilder::new(&mut ctx.func, &mut fc);
        let e = b.create_block();
        b.append_block_params_for_function_params(e);
        b.switch_to_block(e);
        let p = b.block_params(e)[0];
        b.ins().prefetch(p);
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
    }
    ctx.set_disasm(true);
    module.define_function(id, &mut ctx).unwrap();
    let dis = ctx.compiled_code().unwrap().vcode.as_deref().unwrap_or("").to_owned();
    assert!(dis.contains("prfm pldl1keep"), "expected `prfm pldl1keep` in:\n{dis}");
    module.clear_context(&mut ctx);
    module.finalize_definitions().unwrap();
    let f: extern "C" fn(*const u8) = unsafe { std::mem::transmute(module.get_finalized_function(id)) };
    let buf = [0u8; 64];
    f(buf.as_ptr());
    f(std::ptr::null()); // hardware prefetch must never fault on null
}

/// End-to-end test of broadened SME2 512-bit streaming-SVE2 JIT eligibility (Batch 4):
/// 1. Bounds-guarded (`if (gid < n)`) loop-carried FMA + ReLU (`Shape::Lanes` block param,
///    predicated `ld1w`/`st1w`, `fmla`, `fmaxnm`, `sme_cmp_z32`, `sme_any_z32`, and streaming-legal
///    `mov zd.d, zn.d` for `FpuMove128`).
/// 2. Branchless compare + select (`sme_sel_z32`), signed/unsigned `min`/`max`, lane-varying shifts
///    (including shift counts >= 32 verifying `& 31` C/UKL semantics), unary `~`/`-`/`-f`, and `&&`.
#[test]
fn ukl_cl_sme2_broadened_predicated_loops_select_fma_and_bitwise() {
    use crate::run::{Arg, Exec, Launch};
    let ptr_arg = |p: *const u8| Arg::Bytes((p as usize as u64).to_le_bytes().to_vec());

    // Kernel A: bounds-guarded (`if (gid < n)`) loop-carried FMA + ReLU.
    let src_fma = r#"
#include <ukl/memory.h>
#include <ukl/group.h>
UKL_DEFINE_KERNEL(test, sme_bounds_fma,
                  ROBUFFER, float,    a,   "[512]",
                  ROBUFFER, float,    w,   "[8]",
                  RWBUFFER, float,    out, "[64]",
                  LITERAL,  uint32_t, n,   ,
                  GID0,     uint32_t, gid, )
{
    if (gid < n) {
        float acc = 0.0f;
        for (uint32_t k = 0u; k < 8u; k++) {
            float x = a[(uint64_t)(k * 64u) + (uint64_t)gid];
            acc = __ukl_fma(x, w[k], acc);
        }
        out[gid] = __ukl_max(acc, 0.0f);
    }
}
"#;
    let s_fma = crate::source("/<test>/sme_bounds_fma.uglykl", src_fma, &[]).unwrap();
    let t_fma = crate::c_tape(&s_fma).unwrap();
    let prog_fma = crate::lower::lower(&s_fma, &t_fma).unwrap();
    let k_fma = crate::vector::vectorize(&prog_fma, prog_fma.kernel("sme_bounds_fma").unwrap()).unwrap();
    let ssa_fma = crate::rsa::jit_ssa(&prog_fma, &k_fma, crate::exec::kept_inline()).unwrap();
    let (compiled_fma, _) = crate::cl::compile_listed(&ssa_fma, "sme_bounds_fma", 0, &crate::exec::places()).unwrap();
    let _dis_fma = compiled_fma.listing.join("\n");
    #[cfg(target_arch = "aarch64")]
    if has_sme2() && host_svl_bytes() == 64 && std::env::var_os("RERAIL_UKL_VEC_NO_SME2").is_none() {
        assert_eq!(compiled_fma.width, 16, "SME2 bounds+FMA kernel should pick w=16");
        for tok in ["smstart sm", "ld1w", "fmla", "fmaxnm", "st1w", "smstop sm"] {
            assert!(_dis_fma.contains(tok), "missing `{tok}` in SME2 bounds+FMA listing:\n{_dis_fma}");
        }
        // Inside the full streaming function (last entry in listing), no NEON arithmetic/select/movi may appear
        // (`Inst::FpuMove128` prints `mov v.16b` in vcode but emits streaming-legal `mov z.d, z.d`).
        let full_dis = compiled_fma.listing.last().map(String::as_str).unwrap_or("");
        for bad in ["movi ", "bit ", "bsl ", "addp "] {
            assert!(
                !full_dis.contains(bad),
                "NEON `{bad}` leaked into SME2 streaming full function:\n{full_dis}"
            );
        }
    }
    let _ = k_fma.cl_slot(32).set(Ok(compiled_fma));

    let a: Vec<f32> = (0..512).map(|i| ((i % 13) as f32) * 0.25 - 1.25).collect();
    let w: [f32; 8] = [0.5, -0.25, 1.0, 0.75, -0.5, 0.125, 0.625, -0.375];
    let n: u32 = 53; // non-multiple of 16 to test partial-predicate tail mask!
    let sentinel = -999.0f32;
    let mut out = vec![sentinel; 64];
    let args = [
        ptr_arg(a.as_ptr().cast()),
        ptr_arg(w.as_ptr().cast()),
        ptr_arg(out.as_mut_ptr().cast()),
        Arg::Bytes(n.to_le_bytes().to_vec()),
        Arg::Bytes(vec![0; 8]),
        Arg::Bytes(vec![0; 4]),
    ];
    let launch = Launch { grid: [1, 1, 1], block: [64, 1, 1], local: 0, resident: 1, exec: Exec::Ssa };
    crate::exec::run(&prog_fma, &k_fma, &args, launch).unwrap();
    for gid in 0..64 {
        if (gid as u32) < n {
            let mut acc = 0.0f32;
            for k in 0..8 {
                acc = a[k * 64 + gid].mul_add(w[k], acc);
            }
            let want = acc.max(0.0f32);
            assert!(
                (out[gid] - want).abs() < 1e-5,
                "sme_bounds_fma mismatch at lane {gid}: got {}, want {want}",
                out[gid]
            );
        } else {
            assert_eq!(
                out[gid], sentinel,
                "sme_bounds_fma overwrote masked-out lane {gid}: got {}",
                out[gid]
            );
        }
    }

    // Kernel B: branchless select, min/max, shifts (incl. count >= 32), unary ~/-/fneg, &&.
    let src_mix = r#"
#include <ukl/memory.h>
#include <ukl/group.h>
UKL_DEFINE_KERNEL(test, sme_ops_mix,
                  ROBUFFER, int32_t,  src,  "[64]",
                  ROBUFFER, uint32_t, sh,   "[64]",
                  ROBUFFER, float,    fx,   "[64]",
                  RWBUFFER, int32_t,  out,  "[64]",
                  RWBUFFER, float,    fout, "[64]",
                  LID0,     uint32_t, lid,  )
{
    int32_t v = src[lid];
    uint32_t s = sh[lid];
    int32_t neg_v = -v;
    int32_t clamped = __ukl_min(__ukl_max(v, -10), 10);
    int32_t shifted = ((v << s) ^ (v >> s)) + (~clamped);
    int32_t chosen = (v > 0 && (s & 1u) != 0u) ? shifted : neg_v;
    out[lid] = chosen;

    float f = fx[lid];
    float fn = -f;
    fout[lid] = (f < 0.0f) ? fn : __ukl_min(f, 2.5f);
}
"#;
    let s_mix = crate::source("/<test>/sme_ops_mix.uglykl", src_mix, &[]).unwrap();
    let t_mix = crate::c_tape(&s_mix).unwrap();
    let prog_mix = crate::lower::lower(&s_mix, &t_mix).unwrap();
    let k_mix = crate::vector::vectorize(&prog_mix, prog_mix.kernel("sme_ops_mix").unwrap()).unwrap();
    let ssa_mix = crate::rsa::jit_ssa(&prog_mix, &k_mix, crate::exec::kept_inline()).unwrap();
    let (compiled_mix, _) = crate::cl::compile_listed(&ssa_mix, "sme_ops_mix", 0, &crate::exec::places()).unwrap();
    let _dis_mix = compiled_mix.listing.join("\n");
    #[cfg(target_arch = "aarch64")]
    if has_sme2() && host_svl_bytes() == 64 && std::env::var_os("RERAIL_UKL_VEC_NO_SME2").is_none() {
        assert_eq!(compiled_mix.width, 16, "SME2 ops_mix kernel should pick w=16");
        for tok in ["smstart sm", "smin", "smax", "fminnm", "lsl", "asr", "not", "neg", "fneg", "sel", "smstop sm"] {
            assert!(_dis_mix.contains(tok), "missing `{tok}` in SME2 ops_mix listing:\n{_dis_mix}");
        }
        let full_dis = compiled_mix.listing.last().map(String::as_str).unwrap_or("");
        for bad in ["movi ", "bit ", "bsl ", "addp "] {
            assert!(
                !full_dis.contains(bad),
                "NEON `{bad}` leaked into SME2 ops_mix full function:\n{full_dis}"
            );
        }
    }
    let _ = k_mix.cl_slot(32).set(Ok(compiled_mix));

    let src: Vec<i32> = (0..64).map(|i| i * 3 - 45).collect();
    // Include shift counts >= 32 (33, 35, 64) to verify `& 31` masking matches C/UKL semantics.
    let sh: Vec<u32> = (0..64).map(|i| [0, 1, 2, 3, 5, 31, 32, 33, 35, 64][i % 10]).collect();
    let fx: Vec<f32> = (0..64).map(|i| ((i as f32) - 20.0) * 0.25).collect();
    let mut out_i = vec![0i32; 64];
    let mut out_f = vec![0.0f32; 64];
    let args_mix = [
        ptr_arg(src.as_ptr().cast()),
        ptr_arg(sh.as_ptr().cast()),
        ptr_arg(fx.as_ptr().cast()),
        ptr_arg(out_i.as_mut_ptr().cast()),
        ptr_arg(out_f.as_mut_ptr().cast()),
        Arg::Bytes(vec![0; 8]),
        Arg::Bytes(vec![0; 4]),
    ];
    crate::exec::run(&prog_mix, &k_mix, &args_mix, launch).unwrap();
    for i in 0..64 {
        let v = src[i];
        let s = sh[i] & 31;
        let neg_v = v.wrapping_neg();
        let clamped = v.clamp(-10, 10);
        let shifted = (v.wrapping_shl(s) ^ v.wrapping_shr(s)).wrapping_add(!clamped);
        let want_i = if v > 0 && (sh[i] & 1) != 0 { shifted } else { neg_v };
        assert_eq!(out_i[i], want_i, "sme_ops_mix int mismatch at lane {i}: v={v} sh={}", sh[i]);

        let f = fx[i];
        let want_f = if f < 0.0 { -f } else { f.min(2.5) };
        assert!((out_f[i] - want_f).abs() < 1e-6, "sme_ops_mix float mismatch at lane {i}: got {}, want {want_f}", out_f[i]);
    }
}

/// Throughput microbenchmark of a K-step FMA+ReLU kernel on SME2 (`w=16`, default on M4/M5)
/// vs NEON (`RERAIL_UKL_VEC_NO_SME2=1`). Runs fast (~20 ms) so it also verifies correctness under
/// regular `cargo test`. Set `SME_BENCH_K` (default 32) and `SME_BENCH_ITERS` (default 20) to sweep
/// compute intensity and measure `smstart`/`smstop` amortization vs steady-state 512-bit throughput.
#[test]
fn ukl_cl_sme2_fma_loop_throughput() {
    use crate::run::{Arg, Exec, Launch};
    let ptr_arg = |p: *const u8| Arg::Bytes((p as usize as u64).to_le_bytes().to_vec());

    const N: usize = 4096;
    const TABLE_K: usize = 32;
    let k_iters: u32 = std::env::var("SME_BENCH_K").ok().and_then(|v| v.parse().ok()).unwrap_or(32);
    let src = r#"
#include <ukl/memory.h>
#include <ukl/group.h>
UKL_DEFINE_KERNEL(test, sme_fma_bench,
                  ROBUFFER, float,    a,       "[131072]",
                  ROBUFFER, float,    w,       "[32]",
                  RWBUFFER, float,    out,     "[4096]",
                  LITERAL,  uint32_t, n,       ,
                  LITERAL,  uint32_t, k_iters, ,
                  GID0,     uint32_t, gid,     )
{
    if (gid < n) {
        float acc = 0.0f;
        for (uint32_t k = 0u; k < k_iters; k++) {
            uint32_t r = k & 31u;
            float x = a[(uint64_t)(r * 4096u) + (uint64_t)gid];
            acc = __ukl_fma(x, w[r], acc);
        }
        out[gid] = __ukl_max(acc, 0.0f);
    }
}
"#;
    let s = crate::source("/<test>/sme_fma_bench.uglykl", src, &[]).unwrap();
    let t = crate::c_tape(&s).unwrap();
    let prog = crate::lower::lower(&s, &t).unwrap();
    let k = crate::vector::vectorize(&prog, prog.kernel("sme_fma_bench").unwrap()).unwrap();
    let ssa = crate::rsa::jit_ssa(&prog, &k, crate::exec::kept_inline()).unwrap();
    let (compiled, _) = crate::cl::compile_listed(&ssa, "sme_fma_bench", 0, &crate::exec::places()).unwrap();
    let width = compiled.width;
    let is_sme = compiled.listing.last().is_some_and(|d| d.contains("smstart sm"));
    let _ = k.cl_slot(32).set(Ok(compiled));

    let a: Vec<f32> = (0..TABLE_K * N).map(|i| ((i % 17) as f32) * 0.125 - 0.5).collect();
    let w: Vec<f32> = (0..TABLE_K).map(|i| if i % 2 == 0 { 0.25 } else { -0.125 }).collect();
    let mut out = vec![0.0f32; N];
    let n_u32 = N as u32;
    let args = [
        ptr_arg(a.as_ptr().cast()),
        ptr_arg(w.as_ptr().cast()),
        ptr_arg(out.as_mut_ptr().cast()),
        Arg::Bytes(n_u32.to_le_bytes().to_vec()),
        Arg::Bytes(k_iters.to_le_bytes().to_vec()),
        Arg::Bytes(vec![0; 8]),
        Arg::Bytes(vec![0; 4]),
    ];
    let launch = Launch { grid: [(N / 64) as u32, 1, 1], block: [64, 1, 1], local: 0, resident: 1, exec: Exec::Ssa };
    // Warmup + correctness check.
    crate::exec::run(&prog, &k, &args, launch).unwrap();
    for gid in [0usize, 1, 15, 16, 1023, N - 1] {
        let mut acc = 0.0f32;
        for step in 0..k_iters as usize {
            let r = step & 31;
            acc = a[r * N + gid].mul_add(w[r], acc);
        }
        let want = acc.max(0.0f32);
        assert!((out[gid] - want).abs() < 1e-3, "bench mismatch at {gid}: got {}, want {want}", out[gid]);
    }

    let iters = std::env::var("SME_BENCH_ITERS").ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(20);
    let t0 = std::time::Instant::now();
    for _ in 0..iters {
        crate::exec::run(&prog, &k, &args, launch).unwrap();
    }
    let dt = t0.elapsed().as_secs_f64();
    let total_fmas = (iters * N * k_iters as usize) as f64;
    eprintln!(
        "SME_FMA_BENCH mode={} w={} K={} iters={} time_ms={:.2} Gfma/s={:.2}",
        if is_sme { "sme2" } else { "neon_or_simd" },
        width,
        k_iters,
        iters,
        dt * 1e3,
        total_fmas / dt / 1e9
    );
}
