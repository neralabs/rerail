//! Cranelift's 256-bit vectors on x64 (decision 0755): functions of them compiled and run, each against the same
//! work done a lane at a time. Only where the host has AVX2.

use cranelift_codegen::ir::types::{I32, I32X8, I64};
use cranelift_codegen::ir::{AbiParam, InstBuilder, MemFlags, Signature, UserFuncName};
use cranelift_codegen::settings::Configurable;
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{Linkage, Module};

fn avx2() -> bool {
    std::arch::is_x86_feature_detected!("avx2")
}

/// A module whose vector registers hold 256 bits.
fn module() -> cranelift_jit::JITModule {
    let mut flags = cranelift_codegen::settings::builder();
    for (k, v) in [("opt_level", "speed"), ("enable_verifier", "true"), ("wide_vectors", "true")] {
        flags.set(k, v).unwrap();
    }
    let isa = cranelift_native::builder().unwrap().finish(cranelift_codegen::settings::Flags::new(flags)).unwrap();
    let mut b = cranelift_jit::JITBuilder::with_isa(isa, cranelift_module::default_libcall_names());
    b.symbol("clobber", clobber as *const u8);
    cranelift_jit::JITModule::new(b)
}

/// The callee the kernel calls while its vectors are live: it clobbers every vector register.
extern "C" fn clobber(x: i64) -> i64 {
    // SAFETY: AVX2 is checked before any call; the asm writes only the registers it names as clobbered.
    unsafe {
        std::arch::asm!(
            "vpcmpeqd ymm0, ymm0, ymm0", "vmovdqa ymm1, ymm0", "vmovdqa ymm2, ymm0", "vmovdqa ymm3, ymm0",
            "vmovdqa ymm4, ymm0", "vmovdqa ymm5, ymm0", "vmovdqa ymm6, ymm0", "vmovdqa ymm7, ymm0",
            "vmovdqa ymm8, ymm0", "vmovdqa ymm9, ymm0", "vmovdqa ymm10, ymm0", "vmovdqa ymm11, ymm0",
            "vmovdqa ymm12, ymm0", "vmovdqa ymm13, ymm0", "vmovdqa ymm14, ymm0", "vmovdqa ymm15, ymm0",
            out("ymm0") _, out("ymm1") _, out("ymm2") _, out("ymm3") _, out("ymm4") _, out("ymm5") _, out("ymm6") _,
            out("ymm7") _, out("ymm8") _, out("ymm9") _, out("ymm10") _, out("ymm11") _, out("ymm12") _,
            out("ymm13") _, out("ymm14") _, out("ymm15") _,
        );
    }
    x + 1
}

/// `out[i] = ((a[i] + b[i]) & 0x0f0f_0f0f) ^ k[i] + 7`, `k` a constant vector, with a call between the add and
/// the rest: its values live across the call, kept whole.
#[test]
fn a_function_of_256_bit_vectors_runs_as_its_lanes_do() {
    if !avx2() {
        return;
    }
    let mut m = module();
    let ptr = m.target_config().pointer_type();
    let mut csig = Signature::new(m.isa().default_call_conv());
    csig.params.push(AbiParam::new(I64));
    csig.returns.push(AbiParam::new(I64));
    let callee = m.declare_function("clobber", Linkage::Import, &csig).unwrap();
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
        let a = b.ins().load(I32X8, fl, pa, 0);
        let bv = b.ins().load(I32X8, fl, pb, 0);
        let s = b.ins().iadd(a, bv);
        let fref = m.declare_func_in_func(callee, b.func);
        let one = b.ins().iconst(I64, 1);
        let _ = b.ins().call(fref, &[one]);
        let mask = b.ins().iconst(I32, 0x0f0f_0f0f);
        let mask = b.ins().splat(I32X8, mask);
        let x = b.ins().band(s, mask);
        let k: Vec<u8> = (0..8u32).flat_map(|i| (i * 0x1111).to_le_bytes()).collect();
        let kc = b.func.dfg.constants.insert(k.into());
        let kv = b.ins().vconst(I32X8, kc);
        let x = b.ins().bxor(x, kv);
        let seven = b.ins().iconst(I32, 7);
        let seven = b.ins().splat(I32X8, seven);
        let x = b.ins().iadd(x, seven);
        b.ins().store(fl, x, po, 0);
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
    }
    m.define_function(id, &mut ctx).unwrap_or_else(|e| panic!("{e:?}"));
    m.finalize_definitions().unwrap();
    let f = m.get_finalized_function(id);
    // SAFETY: the function's signature: three pointers to 32 bytes each.
    let f = unsafe { std::mem::transmute::<*const u8, extern "C" fn(*const u32, *const u32, *mut u32)>(f) };
    let a: [u32; 8] = std::array::from_fn(|i| 0x0102_0304u32.wrapping_mul(i as u32 + 1));
    let bb: [u32; 8] = std::array::from_fn(|i| 0x1111_1111u32 ^ (i as u32 * 0x0101_0101));
    let mut out = [0u32; 8];
    f(a.as_ptr(), bb.as_ptr(), out.as_mut_ptr());
    let want: [u32; 8] = std::array::from_fn(|i| ((a[i].wrapping_add(bb[i]) & 0x0f0f_0f0f) ^ (i as u32 * 0x1111)).wrapping_add(7));
    assert_eq!(out, want);
}
