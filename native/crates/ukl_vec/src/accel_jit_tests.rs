//! End-to-end Cranelift JIT hardware tests for ARM64 SME2 and Apple AMX opcodes.
//!
//! Each test compiles CLIF IR containing the vendored Cranelift `sme_*` / `amx_*` opcodes to
//! native AArch64 machine code and executes it directly on host silicon (SME2 on Apple M4/M5,
//! AMX on Apple M1–M3).

use cranelift_codegen::ir::types::{I32, I64};
use cranelift_codegen::ir::{AbiParam, InstBuilder, Signature, UserFuncName};
use cranelift_codegen::settings::Configurable;
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{Linkage, Module};

#[repr(align(64))]
struct Aligned64<T>(T);

fn has_sme2() -> bool {
    rerail_ukl_lanes::matrix::sme2_available()
}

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

fn has_amx() -> bool {
    rerail_ukl_lanes::matrix::amx::available()
}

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
