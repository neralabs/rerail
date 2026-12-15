//! Unified Cranelift JIT 16×16×K `f32` matrix-tile GEMM compiler (`C[16×16] = A_col[K×16] · B_row[K×16]`).
//!
//! Compiles one portable tile-GEMM entry point directly through vendored Cranelift to the host's
//! widest matrix / vector accelerator:
//! - **Apple M4/M5 (ARM64 SME2)**: 512-bit streaming mode + ZA outer-product (`sme_fmopa_za32`,
//!   `sme_read_za32_h`, `sme_ld1w`, `sme_st1w`).
//! - **Apple M1–M3 (Apple AMX)**: coprocessor 16×16 `FMA32` (`amx_set`, `amx_op(LDX/LDY/FMA32/STZ)`,
//!   `amx_clr`).
//! - **x86-64 AVX-512 (512-bit EVEX ZMM)**: 16-lane `F32X16` `fma` outer-product loop (`wide_vectors_512`).
//! - **x86-64 AVX2 (256-bit YMM)**: 2× 8-lane `F32X8` `fma` outer-product loop (`wide_vectors`).
//! - **Fallback (NEON / SSE2 128-bit)**: 4× 4-lane `F32X4` `fma` outer-product loop.

use cranelift_codegen::ir::condcodes::IntCC;
use cranelift_codegen::ir::types::{F32, F32X4, F32X8, F32X16, I32, I64};
use cranelift_codegen::ir::{AbiParam, BlockArg, ConstantData, InstBuilder, MemFlags, Signature, UserFuncName, Value};
use cranelift_codegen::settings::Configurable;
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{Linkage, Module, default_libcall_names};

use crate::Error;

type R<T> = Result<T, Error>;

/// The hardware backend selected by [`compile_tile_gemm_f32`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileBackend {
    /// ARM64 SME2 512-bit streaming ZA outer product (`fmopa za0.s`).
    Sme2Za,
    /// Apple Silicon AMX coprocessor 16×16 `FMA32` outer product.
    AppleAmx,
    /// x86-64 AVX-512 512-bit ZMM (`F32X16`) FMA outer product.
    Avx512Zmm,
    /// x86-64 AVX2 256-bit YMM (`F32X8`) FMA outer product.
    Avx2Ymm,
    /// 128-bit NEON / SSE2 (`F32X4`) FMA outer product.
    Simd128,
}

/// Entry signature: `(a_cols: *const f32, b_rows: *const f32, c_out: *mut f32, k_dim: i64)`.
///
/// - `a_cols`: `k_dim` consecutive 16-element columns of `A` (`a_cols[k * 16 + r] == A[r, k]`).
/// - `b_rows`: `k_dim` consecutive 16-element rows of `B` (`b_rows[k * 16 + c] == B[k, c]`).
/// - `c_out`: 16×16 row-major output `C` (`c_out[r * 16 + c] = sum_{k=0}^{k_dim-1} A[r, k] * B[k, c]`).
/// - All buffers should be 64-byte aligned for optimal AMX/SME2/AVX-512 loads and stores.
pub type TileGemmFn = unsafe extern "C" fn(*const f32, *const f32, *mut f32, i64);

/// A JIT-compiled 16×16×K `f32` matrix-tile GEMM kernel.
pub struct TileGemmF32 {
    _module: JITModule,
    func: TileGemmFn,
    backend: TileBackend,
    disasm: Option<String>,
}

impl TileGemmF32 {
    /// Which hardware accelerator backend this kernel was compiled for.
    pub fn backend(&self) -> TileBackend {
        self.backend
    }

    /// Optional disassembly text (populated when `compile_tile_gemm_f32_listed` is used).
    pub fn disasm(&self) -> Option<&str> {
        self.disasm.as_deref()
    }

    /// Executes `C[16×16] = A_col[k_dim×16] · B_row[k_dim×16]`.
    ///
    /// # Safety
    /// `a_cols` and `b_rows` must have at least `k_dim * 16` readable `f32` elements,
    /// `c_out` must have at least `256` writable `f32` elements, and `k_dim >= 1`.
    #[inline]
    pub unsafe fn run(&self, a_cols: *const f32, b_rows: *const f32, c_out: *mut f32, k_dim: usize) {
        // SAFETY: caller upholds pointer lengths and k_dim >= 1.
        unsafe { (self.func)(a_cols, b_rows, c_out, k_dim as i64) }
    }
}

/// Returns the best [`TileBackend`] supported by the current host CPU.
pub fn host_tile_backend() -> TileBackend {
    #[cfg(target_arch = "aarch64")]
    {
        if rerail_ukl_lanes::matrix::sme2_available() && crate::cl::sme2_svl_bytes() == 64 {
            return TileBackend::Sme2Za;
        }
        #[cfg(target_os = "macos")]
        if rerail_ukl_lanes::matrix::amx::available() {
            return TileBackend::AppleAmx;
        }
        TileBackend::Simd128
    }
    #[cfg(target_arch = "x86_64")]
    {
        match crate::cl::wide_bits(16) {
            512 => TileBackend::Avx512Zmm,
            256 => TileBackend::Avx2Ymm,
            _ => TileBackend::Simd128,
        }
    }
    #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
    {
        TileBackend::Simd128
    }
}

/// Compiles a 16×16×K `f32` tile GEMM kernel for the host's best accelerator backend.
pub fn compile_tile_gemm_f32() -> R<TileGemmF32> {
    compile_tile_gemm_f32_for(host_tile_backend(), false)
}

/// Same as [`compile_tile_gemm_f32`], capturing VCode disassembly text.
pub fn compile_tile_gemm_f32_listed() -> R<TileGemmF32> {
    compile_tile_gemm_f32_for(host_tile_backend(), true)
}

/// Compiles a 16×16×K `f32` tile GEMM kernel for an explicit [`TileBackend`].
pub fn compile_tile_gemm_f32_for(backend: TileBackend, listed: bool) -> R<TileGemmF32> {
    let mut flags = cranelift_codegen::settings::builder();
    let verify = if cfg!(debug_assertions) { "true" } else { "false" };
    let wide256 = if matches!(backend, TileBackend::Avx2Ymm | TileBackend::Avx512Zmm) { "true" } else { "false" };
    let wide512 = if backend == TileBackend::Avx512Zmm { "true" } else { "false" };
    for (k, v) in [
        ("opt_level", "speed"),
        ("enable_verifier", verify),
        ("enable_probestack", "false"),
        ("wide_vectors", wide256),
        ("wide_vectors_512", wide512),
    ] {
        flags.set(k, v).map_err(|e| Error(format!("tile_gemm flags: {e}")))?;
    }
    let isa = cranelift_native::builder()
        .map_err(|e| Error(format!("tile_gemm target: {e}")))?
        .finish(cranelift_codegen::settings::Flags::new(flags))
        .map_err(|e| Error(format!("tile_gemm isa: {e}")))?;
    let mut module = JITModule::new(JITBuilder::with_isa(isa, default_libcall_names()));
    let ptr = module.target_config().pointer_type();
    let mut sig = Signature::new(module.isa().default_call_conv());
    for _ in 0..3 {
        sig.params.push(AbiParam::new(ptr));
    }
    sig.params.push(AbiParam::new(I64));
    let id = module
        .declare_function("ukl_tile_gemm_f32", Linkage::Local, &sig)
        .map_err(|e| Error(format!("tile_gemm declare: {e}")))?;
    let mut ctx = module.make_context();
    ctx.func.signature = sig;
    ctx.func.name = UserFuncName::user(0, 0);
    let mut fbc = FunctionBuilderContext::new();
    {
        let mut b = FunctionBuilder::new(&mut ctx.func, &mut fbc);
        match backend {
            TileBackend::Sme2Za => emit_sme2_za(&mut b),
            TileBackend::AppleAmx => emit_apple_amx(&mut b),
            TileBackend::Avx512Zmm => emit_vector_outer(&mut b, 16),
            TileBackend::Avx2Ymm => emit_vector_outer(&mut b, 8),
            TileBackend::Simd128 => emit_vector_outer(&mut b, 4),
        }
        b.seal_all_blocks();
        b.finalize();
    }
    ctx.set_disasm(listed);
    module
        .define_function(id, &mut ctx)
        .map_err(|e| Error(format!("tile_gemm compile ({backend:?}): {e:?}")))?;
    let disasm = if listed { ctx.compiled_code().and_then(|c| c.vcode.clone()) } else { None };
    module
        .finalize_definitions()
        .map_err(|e| Error(format!("tile_gemm finalize: {e}")))?;
    let ptr_fn = module.get_finalized_function(id);
    // SAFETY: finalized Cranelift function matches `TileGemmFn`.
    let func = unsafe { std::mem::transmute::<*const u8, TileGemmFn>(ptr_fn) };
    Ok(TileGemmF32 { _module: module, func, backend, disasm })
}

fn emit_sme2_za(b: &mut FunctionBuilder) {
    let entry = b.create_block();
    let k_loop = b.create_block();
    let drain = b.create_block();
    let exit = b.create_block();
    b.append_block_params_for_function_params(entry);
    b.append_block_param(k_loop, I64);
    b.append_block_param(drain, I64);

    b.switch_to_block(entry);
    let (pa, pb, pc, k_dim) = (
        b.block_params(entry)[0],
        b.block_params(entry)[1],
        b.block_params(entry)[2],
        b.block_params(entry)[3],
    );
    b.ins().sme_smstart(0); // smstart (sm + za)
    b.ins().sme_zero_za(0xff);
    b.ins().sme_ptrue_s();
    let zero = b.ins().iconst(I64, 0);
    b.ins().jump(k_loop, &[BlockArg::Value(zero)]);

    b.switch_to_block(k_loop);
    let k = b.block_params(k_loop)[0];
    let off = b.ins().ishl_imm(k, 6); // k * 64 bytes (16 f32s)
    let a_ptr = b.ins().iadd(pa, off);
    let b_ptr = b.ins().iadd(pb, off);
    let va = b.ins().sme_ld1w(a_ptr);
    let vb = b.ins().sme_ld1w(b_ptr);
    b.ins().sme_fmopa_za32(va, vb, 0);
    let k_next = b.ins().iadd_imm(k, 1);
    let more_k = b.ins().icmp(IntCC::UnsignedLessThan, k_next, k_dim);
    b.ins().brif(more_k, k_loop, &[BlockArg::Value(k_next)], drain, &[BlockArg::Value(zero)]);

    b.switch_to_block(drain);
    let row = b.block_params(drain)[0];
    let row32 = b.ins().ireduce(I32, row);
    let vr = b.ins().sme_read_za32_h(row32, 0);
    let row_off = b.ins().ishl_imm(row, 6);
    let c_ptr = b.ins().iadd(pc, row_off);
    b.ins().sme_st1w(c_ptr, vr);
    let row_next = b.ins().iadd_imm(row, 1);
    let more_r = b.ins().icmp_imm(IntCC::UnsignedLessThan, row_next, 16);
    b.ins().brif(more_r, drain, &[BlockArg::Value(row_next)], exit, &[]);

    b.switch_to_block(exit);
    b.ins().sme_smstop(0); // smstop (sm + za)
    b.ins().return_(&[]);
}

fn emit_apple_amx(b: &mut FunctionBuilder) {
    let entry = b.create_block();
    let k_loop = b.create_block();
    let drain = b.create_block();
    let exit = b.create_block();
    b.append_block_params_for_function_params(entry);
    b.append_block_param(k_loop, I64);
    b.append_block_param(drain, I64);

    b.switch_to_block(entry);
    let (pa, pb, pc, k_dim) = (
        b.block_params(entry)[0],
        b.block_params(entry)[1],
        b.block_params(entry)[2],
        b.block_params(entry)[3],
    );
    b.ins().amx_set();
    // k = 0: load Y = a_cols[0], X = b_rows[0], FMA32 with skip_z (bit 27) so Z[r*4][c] = A[r,0] * B[0,c].
    // (In AMX FMA32: Z[i*4][j] += Y[i] * X[j], so Y holds column of A and X holds row of B.)
    b.ins().amx_op(pb, 0); // LDX reg 0 <- b_rows[0]
    b.ins().amx_op(pa, 1); // LDY reg 0 <- a_cols[0]
    let fma_first = b.ins().iconst(I64, 1i64 << 27);
    b.ins().amx_op(fma_first, 12);
    let one = b.ins().iconst(I64, 1);
    let zero = b.ins().iconst(I64, 0);
    let has_more = b.ins().icmp(IntCC::UnsignedLessThan, one, k_dim);
    b.ins().brif(has_more, k_loop, &[BlockArg::Value(one)], drain, &[BlockArg::Value(zero)]);

    // k = 1..k_dim: accumulate into Z (skip_z = 0).
    b.switch_to_block(k_loop);
    let k = b.block_params(k_loop)[0];
    let off = b.ins().ishl_imm(k, 6);
    let a_ptr = b.ins().iadd(pa, off);
    let b_ptr = b.ins().iadd(pb, off);
    b.ins().amx_op(b_ptr, 0); // LDX <- b_rows[k]
    b.ins().amx_op(a_ptr, 1); // LDY <- a_cols[k]
    let fma_acc = b.ins().iconst(I64, 0);
    b.ins().amx_op(fma_acc, 12);
    let k_next = b.ins().iadd_imm(k, 1);
    let more_k = b.ins().icmp(IntCC::UnsignedLessThan, k_next, k_dim);
    b.ins().brif(more_k, k_loop, &[BlockArg::Value(k_next)], drain, &[BlockArg::Value(zero)]);

    // Drain Z rows 0, 4, ..., 60 into pc[row * 16 .. (row + 1) * 16].
    b.switch_to_block(drain);
    let row = b.block_params(drain)[0];
    let row_off = b.ins().ishl_imm(row, 6);
    let dst = b.ins().iadd(pc, row_off);
    let z_idx = b.ins().ishl_imm(row, 58); // (row * 4) << 56
    let stz_desc = b.ins().bor(dst, z_idx);
    b.ins().amx_op(stz_desc, 5); // STZ
    let row_next = b.ins().iadd_imm(row, 1);
    let more_r = b.ins().icmp_imm(IntCC::UnsignedLessThan, row_next, 16);
    b.ins().brif(more_r, drain, &[BlockArg::Value(row_next)], exit, &[]);

    b.switch_to_block(exit);
    b.ins().amx_clr();
    b.ins().return_(&[]);
}

fn emit_vector_outer(b: &mut FunctionBuilder, lanes: usize) {
    let vty = match lanes {
        16 => F32X16,
        8 => F32X8,
        _ => F32X4,
    };
    let chunks = 16 / lanes;
    let total_regs = 16 * chunks;
    let mf = MemFlags::new().with_notrap();

    let entry = b.create_block();
    let k_loop = b.create_block();
    let exit = b.create_block();
    b.append_block_params_for_function_params(entry);
    b.append_block_param(k_loop, I64);
    for _ in 0..total_regs {
        b.append_block_param(k_loop, vty);
    }

    b.switch_to_block(entry);
    let (pa, pb, pc, k_dim) = (
        b.block_params(entry)[0],
        b.block_params(entry)[1],
        b.block_params(entry)[2],
        b.block_params(entry)[3],
    );
    let zc = b.func.dfg.constants.insert(ConstantData::from(vec![0u8; lanes * 4]));
    let zvec = b.ins().vconst(vty, zc);
    let zero = b.ins().iconst(I64, 0);
    let mut init_args = Vec::with_capacity(1 + total_regs);
    init_args.push(BlockArg::Value(zero));
    for _ in 0..total_regs {
        init_args.push(BlockArg::Value(zvec));
    }
    b.ins().jump(k_loop, &init_args);

    b.switch_to_block(k_loop);
    let params: Vec<Value> = b.block_params(k_loop).to_vec();
    let k = params[0];
    let accs = &params[1..];
    let off = b.ins().ishl_imm(k, 6);
    let a_ptr = b.ins().iadd(pa, off);
    let b_ptr = b.ins().iadd(pb, off);
    let b_vecs: Vec<Value> = (0..chunks)
        .map(|c| b.ins().load(vty, mf, b_ptr, (c * lanes * 4) as i32))
        .collect();

    let mut next_accs = Vec::with_capacity(total_regs);
    for r in 0..16 {
        let a_val = b.ins().load(F32, mf, a_ptr, (r * 4) as i32);
        let a_splat = b.ins().splat(vty, a_val);
        for c in 0..chunks {
            let acc = accs[r * chunks + c];
            let updated = b.ins().fma(a_splat, b_vecs[c], acc);
            next_accs.push(updated);
        }
    }
    let k_next = b.ins().iadd_imm(k, 1);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, k_next, k_dim);
    let mut loop_args = Vec::with_capacity(1 + total_regs);
    loop_args.push(BlockArg::Value(k_next));
    for &v in &next_accs {
        loop_args.push(BlockArg::Value(v));
    }
    b.ins().brif(more, k_loop, &loop_args, exit, &[]);

    b.switch_to_block(exit);
    for r in 0..16 {
        for c in 0..chunks {
            let off_c = (r * 64 + c * lanes * 4) as i32;
            b.ins().store(mf, next_accs[r * chunks + c], pc, off_c);
        }
    }
    b.ins().return_(&[]);
}
