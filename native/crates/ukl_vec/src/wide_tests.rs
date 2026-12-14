//! Cranelift's 256-bit vectors on x64 (decision 0755): functions of them compiled and run, each against the same
//! work done a lane at a time. Only where the host has AVX2.

use cranelift_codegen::ir::types::{I32, I32X8, I64, I64X4};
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

/// A `preserve_all` callee keeps its caller's whole vectors: it saves each vector register it clobbers and restores
/// it from where it saved it, with a frame (a 16-byte slot) whose clobber area does not start 32-byte aligned. The
/// caller's 14 vectors, live across the call, each kept in a register the callee saves.
#[test]
fn a_preserve_all_callee_restores_whole_vectors_from_where_it_saved_them() {
    use cranelift_codegen::ir::{StackSlotData, StackSlotKind};
    if !avx2() {
        return;
    }
    let mut m = module();
    let ptr = m.target_config().pointer_type();
    let mut csig = Signature::new(m.isa().default_call_conv());
    csig.params.push(AbiParam::new(I64));
    csig.returns.push(AbiParam::new(I64));
    let clobber_id = m.declare_function("clobber", Linkage::Import, &csig).unwrap();
    let mut gsig = Signature::new(cranelift_codegen::isa::CallConv::PreserveAll);
    gsig.params.push(AbiParam::new(I64));
    let g = m.declare_function("g", Linkage::Local, &gsig).unwrap();
    let mut sig = Signature::new(m.isa().default_call_conv());
    for _ in 0..2 {
        sig.params.push(AbiParam::new(ptr));
    }
    let f = m.declare_function("f", Linkage::Local, &sig).unwrap();
    let mut fc = FunctionBuilderContext::new();
    // g: a 16-byte slot written, then a call that clobbers every vector register.
    let mut ctx = m.make_context();
    ctx.func.signature = gsig;
    ctx.func.name = UserFuncName::user(0, 1);
    {
        let mut b = FunctionBuilder::new(&mut ctx.func, &mut fc);
        let e = b.create_block();
        b.append_block_params_for_function_params(e);
        b.switch_to_block(e);
        let x = b.block_params(e)[0];
        let ss = b.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, 16, 4));
        b.ins().stack_store(x, ss, 0);
        let y = b.ins().stack_load(I64, ss, 0);
        let fref = m.declare_func_in_func(clobber_id, b.func);
        let _ = b.ins().call(fref, &[y]);
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
    }
    m.define_function(g, &mut ctx).unwrap_or_else(|e| panic!("{e:?}"));
    m.clear_context(&mut ctx);
    // f: 14 vectors made of `a`, g called, then each vector stored.
    ctx.func.signature = sig;
    ctx.func.name = UserFuncName::user(0, 0);
    {
        let mut b = FunctionBuilder::new(&mut ctx.func, &mut fc);
        let e = b.create_block();
        b.append_block_params_for_function_params(e);
        b.switch_to_block(e);
        let (pa, po) = (b.block_params(e)[0], b.block_params(e)[1]);
        let fl = MemFlags::trusted();
        let a = b.ins().load(I32X8, fl, pa, 0);
        let vs: Vec<_> = (1..=14i64)
            .map(|k| {
                let c = b.ins().iconst(I32, k * 0x0101_0101);
                let c = b.ins().splat(I32X8, c);
                b.ins().bxor(a, c)
            })
            .collect();
        let gref = m.declare_func_in_func(g, b.func);
        let one = b.ins().iconst(I64, 1);
        let _ = b.ins().call(gref, &[one]);
        for (k, &v) in vs.iter().enumerate() {
            b.ins().store(fl, v, po, 32 * k as i32);
        }
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
    }
    m.define_function(f, &mut ctx).unwrap_or_else(|e| panic!("{e:?}"));
    m.finalize_definitions().unwrap();
    let f = m.get_finalized_function(f);
    // SAFETY: the function's signature: two pointers, to 32 and 448 bytes.
    let f = unsafe { std::mem::transmute::<*const u8, extern "C" fn(*const u32, *mut u32)>(f) };
    let a: [u32; 8] = std::array::from_fn(|i| 0x8000_0000u32.wrapping_add(i as u32 * 0x1357_9bdf));
    let mut out = [0u32; 8 * 14];
    f(a.as_ptr(), out.as_mut_ptr());
    let want: Vec<u32> = (1..=14u32).flat_map(|k| a.map(|x| x ^ (k * 0x0101_0101))).collect();
    assert_eq!(out[..], want[..]);
}

/// Function `f(a, b, out)` built by `body` (its block's three pointer parameters), compiled with 256-bit vector
/// registers and run: `out`, 4 vectors of 8 lanes.
fn run(a: &[u32; 8], bb: &[u32; 8], body: &dyn Fn(&mut FunctionBuilder, [cranelift_codegen::ir::Value; 3])) -> [u32; 32] {
    let mut m = module();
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
        let p = [b.block_params(e)[0], b.block_params(e)[1], b.block_params(e)[2]];
        body(&mut b, p);
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
    }
    m.define_function(id, &mut ctx).unwrap_or_else(|e| panic!("{e:?}"));
    m.finalize_definitions().unwrap();
    let f = m.get_finalized_function(id);
    // SAFETY: the function's signature: three pointers, to 32, 32 and 128 bytes.
    let f = unsafe { std::mem::transmute::<*const u8, extern "C" fn(*const u32, *const u32, *mut u32)>(f) };
    let mut out = [0u32; 32];
    f(a.as_ptr(), bb.as_ptr(), out.as_mut_ptr());
    out
}

fn inputs() -> ([u32; 8], [u32; 8]) {
    (std::array::from_fn(|i| 0x8000_0000u32.wrapping_add(i as u32 * 0x1357_9bdf)), std::array::from_fn(|i| 0x9000_0000u32 ^ (i as u32 * 0x0f0f_0f0f)))
}

/// Lanes of each half read and written one at a time: `extractlane`, `insertlane`, at 2 and 6.
#[test]
fn single_lanes_of_either_half_are_read_and_written() {
    if !avx2() {
        return;
    }
    let (a, bb) = inputs();
    let out = run(&a, &bb, &|b, [pa, _, po]| {
        let fl = MemFlags::trusted();
        let v = b.ins().load(I32X8, fl, pa, 0);
        let x6 = b.ins().extractlane(v, 6);
        let x2 = b.ins().extractlane(v, 2);
        let v = b.ins().insertlane(v, x2, 6);
        let v = b.ins().insertlane(v, x6, 2);
        b.ins().store(fl, v, po, 0);
    });
    let mut want = a;
    want.swap(2, 6);
    assert_eq!(out[..8], want);
}

/// A gather of lanes from memory into either half (`load_lane`, decision 0756), as the JIT's: its first lane a
/// splat of its load, then each lane loaded into it; of 32-bit lanes, `a` reversed, and of 64-bit lanes, its pairs
/// reversed.
#[test]
fn lanes_loaded_into_either_half_are_each_its_own() {
    if !avx2() {
        return;
    }
    let (a, bb) = inputs();
    let out = run(&a, &bb, &|b, [pa, _, po]| {
        let fl = MemFlags::trusted();
        let x = b.ins().load(I32, fl, pa, 28);
        let mut v = b.ins().splat(I32X8, x);
        for l in 1..8u8 {
            let at = b.ins().iadd_imm(pa, 28 - 4 * i64::from(l));
            v = b.ins().load_lane(v, at, l);
        }
        b.ins().store(fl, v, po, 0);
        let x = b.ins().load(I64, fl, pa, 24);
        let mut v = b.ins().splat(I64X4, x);
        for l in 1..4u8 {
            let at = b.ins().iadd_imm(pa, 24 - 8 * i64::from(l));
            v = b.ins().load_lane(v, at, l);
        }
        b.ins().store(fl, v, po, 32);
    });
    let mut want = a;
    want.reverse();
    assert_eq!(out[..8], want, "32-bit lanes");
    let pairs: Vec<u32> = (0..4).rev().flat_map(|k| [a[2 * k], a[2 * k + 1]]).collect();
    assert_eq!(out[8..16], pairs[..], "64-bit lanes");
    // As the JIT gathers: each lane's address its base plus its index out of a vector, extended and scaled.
    let idx: [u32; 8] = [5, 0, 7, 2, 2, 6, 1, 3];
    let out = run(&a, &idx, &|b, [pa, pi, po]| {
        let fl = MemFlags::trusted();
        let iv = b.ins().load(I32X8, fl, pi, 0);
        let at = |b: &mut FunctionBuilder, l: u8| {
            let i = b.ins().extractlane(iv, l);
            let i = b.ins().uextend(I64, i);
            let i = b.ins().ishl_imm(i, 2);
            b.ins().iadd(pa, i)
        };
        let a0 = at(b, 0);
        let x = b.ins().load(I32, fl, a0, 0);
        let mut v = b.ins().splat(I32X8, x);
        for l in 1..8u8 {
            let p = at(b, l);
            v = b.ins().load_lane(v, p, l);
        }
        b.ins().store(fl, v, po, 0);
    });
    assert_eq!(out[..8], idx.map(|i| a[i as usize]), "32-bit lanes at indexes");
}

/// Shifts of each lane by its own lane's count at 256 bits (AVX2's `vpsllv*`, `vpsrlv*`, `vpsravd`, decision 0757),
/// each lane against its own shift.
#[test]
fn lane_shifts_of_256_bits_shift_each_lane_by_its_own_count() {
    if !avx2() {
        return;
    }
    let (a, _) = inputs();
    let n: [u32; 8] = [5, 0, 63, 0, 17, 0, 1, 0];
    let out = run(&a, &n, &|b, [pa, pb, po]| {
        let fl = MemFlags::trusted();
        let (x, k) = (b.ins().load(I32X8, fl, pa, 0), b.ins().load(I32X8, fl, pb, 0));
        let c = b.ins().iconst(I32, 31);
        let c = b.ins().splat(I32X8, c);
        let k = b.ins().band(k, c);
        let r = [b.ins().ishl_lanes(x, k), b.ins().ushr_lanes(x, k), b.ins().sshr_lanes(x, k)];
        for (i, v) in r.into_iter().enumerate() {
            b.ins().store(fl, v, po, 32 * i as i32);
        }
        let (x, k) = (b.ins().load(I64X4, fl, pa, 0), b.ins().load(I64X4, fl, pb, 0));
        let v = b.ins().ushr_lanes(x, k);
        b.ins().store(fl, v, po, 96);
    });
    let k32 = n.map(|k| k & 31);
    let want: Vec<u32> = (0..8)
        .map(|i| a[i] << k32[i])
        .chain((0..8).map(|i| a[i] >> k32[i]))
        .chain((0..8).map(|i| ((a[i] as i32) >> k32[i]) as u32))
        .collect();
    assert_eq!(out[..24], want[..], "32-bit lanes: shl, ushr, sshr");
    let x: Vec<u64> = (0..4).map(|i| u64::from(a[2 * i]) | u64::from(a[2 * i + 1]) << 32).collect();
    let k: Vec<u64> = (0..4).map(|i| u64::from(n[2 * i]) | u64::from(n[2 * i + 1]) << 32).collect();
    let got: Vec<u64> = (0..4).map(|i| u64::from(out[24 + 2 * i]) | u64::from(out[25 + 2 * i]) << 32).collect();
    let want64: Vec<u64> = (0..4).map(|i| x[i] >> k[i]).collect();
    assert_eq!(got, want64, "64-bit lanes: ushr");
}

/// Unsigned comparisons and a select by their mask; each lane's high bit (`vhigh_bits`); a widening of the high
/// half (`swiden_high`, `uwiden_high`).
#[test]
fn compares_selects_and_widenings_are_each_lanes() {
    if !avx2() {
        return;
    }
    let (a, bb) = inputs();
    let out = run(&a, &bb, &|b, [pa, pb, po]| {
        let fl = MemFlags::trusted();
        let x = b.ins().load(I32X8, fl, pa, 0);
        let y = b.ins().load(I32X8, fl, pb, 0);
        let gt = b.ins().icmp(cranelift_codegen::ir::condcodes::IntCC::UnsignedGreaterThan, x, y);
        let s = b.ins().bitselect(gt, x, y);
        b.ins().store(fl, s, po, 0);
        let bits = b.ins().vhigh_bits(I32, gt);
        let bv = b.ins().splat(I32X8, bits);
        b.ins().store(fl, bv, po, 32);
        let hi = b.ins().swiden_high(x);
        b.ins().store(fl, hi, po, 64);
        let hu = b.ins().uwiden_high(y);
        b.ins().store(fl, hu, po, 96);
    });
    let gt: [bool; 8] = std::array::from_fn(|i| a[i] > bb[i]);
    let sel: [u32; 8] = std::array::from_fn(|i| if gt[i] { a[i] } else { bb[i] });
    assert_eq!(out[..8], sel, "select by the unsigned compare");
    let bits = (0..8).filter(|&i| gt[i]).fold(0u32, |k, i| k | 1 << i);
    assert_eq!(out[8..16], [bits; 8], "the compare's high bits");
    let hi: Vec<u32> = (4..8).flat_map(|i| { let v = i64::from(a[i] as i32) as u64; [v as u32, (v >> 32) as u32] }).collect();
    assert_eq!(out[16..24], hi[..], "the high half widened, signed");
    let hu: Vec<u32> = (4..8).flat_map(|i| [bb[i], 0]).collect();
    assert_eq!(out[24..32], hu[..], "the high half widened, unsigned");
}

/// A branch on whether any lane is on (`vany_true`, extended, fused into the branch), the lane on in the high half
/// alone: taken.
#[test]
fn a_branch_on_a_lane_of_the_high_half_is_taken() {
    if !avx2() {
        return;
    }
    let (a, bb) = inputs();
    let out = run(&a, &bb, &|b, [pa, _, po]| {
        let fl = MemFlags::trusted();
        let x = b.ins().load(I32X8, fl, pa, 0);
        let six = b.ins().extractlane(x, 6);
        let s = b.ins().splat(I32X8, six);
        let on = b.ins().icmp(cranelift_codegen::ir::condcodes::IntCC::Equal, x, s);
        let any = b.ins().vany_true(on);
        let any = b.ins().uextend(I64, any);
        let (yes, no, end) = (b.create_block(), b.create_block(), b.create_block());
        b.append_block_param(end, I32);
        b.ins().brif(any, yes, &[], no, &[]);
        b.switch_to_block(yes);
        let one = b.ins().iconst(I32, 1);
        b.ins().jump(end, &[one.into()]);
        b.switch_to_block(no);
        let zero = b.ins().iconst(I32, 0);
        b.ins().jump(end, &[zero.into()]);
        b.switch_to_block(end);
        let r = b.block_params(end)[0];
        b.ins().store(fl, r, po, 0);
    });
    assert_eq!(out[0], 1, "the branch on lane 6's test");
}

/// Each comparison of 32-bit lanes, and of 64-bit ones, under each condition; the logic of two comparisons' masks;
/// minima and maxima: each lane as the lane alone gives, over values with and without the high bit.
#[test]
fn comparisons_and_their_logic_are_each_lanes() {
    use cranelift_codegen::ir::condcodes::IntCC;
    use cranelift_codegen::ir::types::I64X4;
    if !avx2() {
        return;
    }
    let conds = [
        IntCC::Equal,
        IntCC::NotEqual,
        IntCC::SignedLessThan,
        IntCC::SignedGreaterThanOrEqual,
        IntCC::SignedGreaterThan,
        IntCC::SignedLessThanOrEqual,
        IntCC::UnsignedLessThan,
        IntCC::UnsignedGreaterThanOrEqual,
        IntCC::UnsignedGreaterThan,
        IntCC::UnsignedLessThanOrEqual,
    ];
    let vals = [0u32, 1, 2, 0x7fff_ffff, 0x8000_0000, 0x8000_0ffe, 0xffff_fffe, 0xffff_ffff];
    let a: [u32; 8] = vals;
    let bb: [u32; 8] = [1, 1, 0x8000_0000, 0x7fff_ffff, 0x7fff_ffff, 0x8000_0ffe, 0xffff_ffff, 0];
    let f32 = |c: IntCC, x: u32, y: u32| -> bool {
        let (sx, sy) = (x as i32, y as i32);
        match c {
            IntCC::Equal => x == y,
            IntCC::NotEqual => x != y,
            IntCC::SignedLessThan => sx < sy,
            IntCC::SignedGreaterThanOrEqual => sx >= sy,
            IntCC::SignedGreaterThan => sx > sy,
            IntCC::SignedLessThanOrEqual => sx <= sy,
            IntCC::UnsignedLessThan => x < y,
            IntCC::UnsignedGreaterThanOrEqual => x >= y,
            IntCC::UnsignedGreaterThan => x > y,
            _ => x <= y,
        }
    };
    for &c in &conds {
        for &c2 in &[IntCC::UnsignedLessThan, IntCC::Equal] {
            let out = run(&a, &bb, &|b, [pa, pb, po]| {
                let fl = MemFlags::trusted();
                let x = b.ins().load(I32X8, fl, pa, 0);
                let y = b.ins().load(I32X8, fl, pb, 0);
                let k = b.ins().icmp(c, x, y);
                b.ins().store(fl, k, po, 0);
                let k2 = b.ins().icmp(c2, y, x);
                let and = b.ins().band(k, k2);
                b.ins().store(fl, and, po, 32);
                let or = b.ins().bor(k, k2);
                b.ins().store(fl, or, po, 64);
                let x64 = b.ins().load(I64X4, fl, pa, 0);
                let y64 = b.ins().load(I64X4, fl, pb, 0);
                let k64 = b.ins().icmp(c, x64, y64);
                b.ins().store(fl, k64, po, 96);
            });
            let m = |t: bool| if t { u32::MAX } else { 0 };
            let want: [u32; 8] = std::array::from_fn(|i| m(f32(c, a[i], bb[i])));
            assert_eq!(out[..8], want, "{c:?} of 32-bit lanes");
            let want2: [u32; 8] = std::array::from_fn(|i| m(f32(c, a[i], bb[i]) && f32(c2, bb[i], a[i])));
            assert_eq!(out[8..16], want2, "{c:?} and {c2:?}");
            let want3: [u32; 8] = std::array::from_fn(|i| m(f32(c, a[i], bb[i]) || f32(c2, bb[i], a[i])));
            assert_eq!(out[16..24], want3, "{c:?} or {c2:?}");
            let q = |v: &[u32; 8], i: usize| u64::from(v[2 * i]) | u64::from(v[2 * i + 1]) << 32;
            let f64c = |x: u64, y: u64| -> bool {
                let (sx, sy) = (x as i64, y as i64);
                match c {
                    IntCC::Equal => x == y,
                    IntCC::NotEqual => x != y,
                    IntCC::SignedLessThan => sx < sy,
                    IntCC::SignedGreaterThanOrEqual => sx >= sy,
                    IntCC::SignedGreaterThan => sx > sy,
                    IntCC::SignedLessThanOrEqual => sx <= sy,
                    IntCC::UnsignedLessThan => x < y,
                    IntCC::UnsignedGreaterThanOrEqual => x >= y,
                    IntCC::UnsignedGreaterThan => x > y,
                    _ => x <= y,
                }
            };
            let want4: Vec<u32> = (0..4).flat_map(|i| { let t = m(f64c(q(&a, i), q(&bb, i))); [t, t] }).collect();
            assert_eq!(out[24..32], want4[..], "{c:?} of 64-bit lanes");
        }
    }
}

fn avx512() -> bool {
    std::arch::is_x86_feature_detected!("avx512f") && std::arch::is_x86_feature_detected!("avx512bw")
}

/// A module whose vector registers hold 512 bits (AVX-512F + AVX-512BW).
fn module512() -> cranelift_jit::JITModule {
    let mut flags = cranelift_codegen::settings::builder();
    for (k, v) in [("opt_level", "speed"), ("enable_verifier", "true"), ("wide_vectors_512", "true")] {
        flags.set(k, v).unwrap();
    }
    let isa = cranelift_native::builder().unwrap().finish(cranelift_codegen::settings::Flags::new(flags)).unwrap();
    let mut b = cranelift_jit::JITBuilder::with_isa(isa, cranelift_module::default_libcall_names());
    b.symbol("clobber512", clobber512 as *const u8);
    cranelift_jit::JITModule::new(b)
}

/// Clobbers all 16 low ZMM registers (512 bits each) to verify 64-byte spills/reloads and callee-saves.
extern "C" fn clobber512(x: i64) -> i64 {
    #[target_feature(enable = "avx512f")]
    unsafe fn zap() {
        unsafe {
            std::arch::asm!(
                "vpternlogd zmm0, zmm0, zmm0, 0xff",
                "vmovdqu64 zmm1, zmm0", "vmovdqu64 zmm2, zmm0", "vmovdqu64 zmm3, zmm0",
                "vmovdqu64 zmm4, zmm0", "vmovdqu64 zmm5, zmm0", "vmovdqu64 zmm6, zmm0",
                "vmovdqu64 zmm7, zmm0", "vmovdqu64 zmm8, zmm0", "vmovdqu64 zmm9, zmm0",
                "vmovdqu64 zmm10, zmm0", "vmovdqu64 zmm11, zmm0", "vmovdqu64 zmm12, zmm0",
                "vmovdqu64 zmm13, zmm0", "vmovdqu64 zmm14, zmm0", "vmovdqu64 zmm15, zmm0",
                out("zmm0") _, out("zmm1") _, out("zmm2") _, out("zmm3") _,
                out("zmm4") _, out("zmm5") _, out("zmm6") _, out("zmm7") _,
                out("zmm8") _, out("zmm9") _, out("zmm10") _, out("zmm11") _,
                out("zmm12") _, out("zmm13") _, out("zmm14") _, out("zmm15") _,
            );
        }
    }
    // SAFETY: guarded by `avx512()` before any call.
    unsafe { zap() };
    x + 1
}

/// Exercises 512-bit AVX-512 EVEX vectors end-to-end: `I32X16` load/store/iadd/band/bxor/bnot/
/// bitselect(`vpternlogd`)/splat/vconst/ishl_lanes/smin/umax, `F32X16` `fma`, `icmp` + `vhigh_bits`
/// (via `split_wide_512`), AND 64-byte spills across a ZMM-clobbering call.
#[test]
fn a_function_of_512_bit_vectors_runs_as_its_lanes_do() {
    use cranelift_codegen::ir::condcodes::IntCC;
    use cranelift_codegen::ir::types::{F32X16, I32X16};
    if !avx512() {
        return;
    }
    let mut m = module512();
    let ptr = m.target_config().pointer_type();
    let mut csig = Signature::new(m.isa().default_call_conv());
    csig.params.push(AbiParam::new(I64));
    csig.returns.push(AbiParam::new(I64));
    let callee = m.declare_function("clobber512", Linkage::Import, &csig).unwrap();
    let mut sig = Signature::new(m.isa().default_call_conv());
    for _ in 0..4 {
        sig.params.push(AbiParam::new(ptr));
    }
    sig.returns.push(AbiParam::new(I32));
    let id = m.declare_function("f512", Linkage::Local, &sig).unwrap();
    let mut ctx = m.make_context();
    ctx.func.signature = sig;
    ctx.func.name = UserFuncName::user(0, 10);
    let mut fc = FunctionBuilderContext::new();
    {
        let mut b = FunctionBuilder::new(&mut ctx.func, &mut fc);
        let e = b.create_block();
        b.append_block_params_for_function_params(e);
        b.switch_to_block(e);
        let (pa, pb, po, pf) = (
            b.block_params(e)[0],
            b.block_params(e)[1],
            b.block_params(e)[2],
            b.block_params(e)[3],
        );
        let fl = MemFlags::trusted();
        let a = b.ins().load(I32X16, fl, pa, 0);
        let bv = b.ins().load(I32X16, fl, pb, 0);
        let s = b.ins().iadd(a, bv);
        // Clobber all ZMM registers while `a`, `bv`, `s` are live across the call.
        let fref = m.declare_func_in_func(callee, b.func);
        let one = b.ins().iconst(I64, 1);
        let _ = b.ins().call(fref, &[one]);
        // `vconst` (64 bytes), `splat`, `bnot`, `bitselect` (`vpternlogd`), `umax`, `icmp` + `vhigh_bits`.
        let k: Vec<u8> = (0..16u32).flat_map(|i| (i * 0x1111 + 3).to_le_bytes()).collect();
        let kc = b.func.dfg.constants.insert(k.into());
        let kv = b.ins().vconst(I32X16, kc);
        let gt = b.ins().icmp(IntCC::UnsignedGreaterThan, a, bv);
        let mask_bits = b.ins().vhigh_bits(I32, gt);
        let sel = b.ins().bitselect(gt, s, kv);
        let ns = b.ins().bnot(sel);
        let seven = b.ins().iconst(I32, 7);
        let seven = b.ins().splat(I32X16, seven);
        let xored = b.ins().bxor(ns, a);
        let out_v = b.ins().iadd(xored, seven);
        b.ins().store(fl, out_v, po, 0);
        // 512-bit FMA: `fa * fb + fa`
        let fa = b.ins().load(F32X16, fl, pf, 0);
        let fb = b.ins().load(F32X16, fl, pf, 64);
        let fma_v = b.ins().fma(fa, fb, fa);
        b.ins().store(fl, fma_v, pf, 128);
        b.ins().return_(&[mask_bits]);
        b.seal_all_blocks();
        b.finalize();
    }
    m.define_function(id, &mut ctx).unwrap_or_else(|e| panic!("{e:?}"));
    m.finalize_definitions().unwrap();
    let f = m.get_finalized_function(id);
    // SAFETY: matches signature `(pa, pb, po, pf) -> i32`.
    let f = unsafe {
        std::mem::transmute::<*const u8, extern "C" fn(*const u32, *const u32, *mut u32, *mut f32) -> u32>(f)
    };
    let a: [u32; 16] = std::array::from_fn(|i| 0x0102_0304u32.wrapping_mul(i as u32 + 1));
    let bb: [u32; 16] = std::array::from_fn(|i| 0x1111_1111u32 ^ (i as u32 * 0x0303_0303));
    let mut out = [0u32; 16];
    let mut fbuf = [0.0f32; 48];
    for i in 0..16 {
        fbuf[i] = (i as f32) + 1.5;
        fbuf[16 + i] = (i as f32) * 0.25 - 1.0;
    }
    let got_bits = f(a.as_ptr(), bb.as_ptr(), out.as_mut_ptr(), fbuf.as_mut_ptr());
    let mut want_bits = 0u32;
    let want: [u32; 16] = std::array::from_fn(|i| {
        let g = a[i] > bb[i];
        if g {
            want_bits |= 1 << i;
        }
        let sel = if g { a[i].wrapping_add(bb[i]) } else { (i as u32) * 0x1111 + 3 };
        ((!sel) ^ a[i]).wrapping_add(7)
    });
    assert_eq!(out, want, "512-bit integer vector mismatch");
    assert_eq!(got_bits, want_bits, "512-bit icmp + vhigh_bits mismatch");
    for i in 0..16 {
        let want_f = fbuf[i] * fbuf[16 + i] + fbuf[i];
        assert!((fbuf[32 + i] - want_f).abs() < 1e-5, "512-bit FMA mismatch at lane {i}");
    }
}

/// Compiles a 512-bit AVX-512 function (loads, stores, iadd, vpternlogd bitselect/bnot, splat,
/// vconst, ishl_lanes, smin, umax, FMA, vpopcntd, icmp + vhigh_bits via `split_wide_512`, and a
/// clobbering call forcing 64-byte ZMM spills/reloads) through Cranelift's x64 backend with
/// `wide_vectors_512 = true`, and verifies real EVEX `L512` (`0x62`, `ll = 10b`) machine code is
/// emitted cleanly. Runs on any x86-64 CPU (no AVX-512 host required to verify codegen).
#[test]
fn a_function_of_512_bit_vectors_compiles_to_evex_zmm() {
    use cranelift_codegen::ir::condcodes::IntCC;
    use cranelift_codegen::ir::types::{F32X16, I32X16};
    let mut flags = cranelift_codegen::settings::builder();
    for (k, v) in [("opt_level", "speed"), ("enable_verifier", "true"), ("wide_vectors_512", "true")] {
        flags.set(k, v).unwrap();
    }
    let mut isa_b = cranelift_native::builder().unwrap();
    for f in [
        "has_avx",
        "has_avx2",
        "has_fma",
        "has_avx512f",
        "has_avx512bw",
        "has_avx512dq",
        "has_avx512vl",
        "has_avx512vpopcntdq",
    ] {
        isa_b.enable(f).unwrap();
    }
    let isa = isa_b.finish(cranelift_codegen::settings::Flags::new(flags)).unwrap();
    let ptr = isa.pointer_type();
    let mut ctx = cranelift_codegen::Context::new();
    let mut sig = Signature::new(isa.default_call_conv());
    for _ in 0..4 {
        sig.params.push(AbiParam::new(ptr));
    }
    sig.returns.push(AbiParam::new(I32));
    ctx.func.signature = sig;
    ctx.func.name = UserFuncName::user(0, 11);
    let mut fc = FunctionBuilderContext::new();
    {
        let mut b = FunctionBuilder::new(&mut ctx.func, &mut fc);
        let e = b.create_block();
        b.append_block_params_for_function_params(e);
        b.switch_to_block(e);
        let (pa, pb, po, pf) = (
            b.block_params(e)[0],
            b.block_params(e)[1],
            b.block_params(e)[2],
            b.block_params(e)[3],
        );
        let fl = MemFlags::trusted();
        let a = b.ins().load(I32X16, fl, pa, 0);
        let bv = b.ins().load(I32X16, fl, pb, 0);
        let s = b.ins().iadd(a, bv);
        let sh = b.ins().ishl_lanes(s, bv);
        let mn = b.ins().smin(sh, a);
        let mx = b.ins().umax(mn, bv);
        let pc = b.ins().popcnt(mx);
        let gt = b.ins().icmp(IntCC::UnsignedGreaterThan, a, bv);
        let mask_bits = b.ins().vhigh_bits(I32, gt);
        let sel = b.ins().bitselect(gt, pc, a);
        let ns = b.ins().bnot(sel);
        b.ins().store(fl, ns, po, 0);
        let fa = b.ins().load(F32X16, fl, pf, 0);
        let fb = b.ins().load(F32X16, fl, pf, 64);
        let fma_v = b.ins().fma(fa, fb, fa);
        b.ins().store(fl, fma_v, pf, 128);
        b.ins().return_(&[mask_bits]);
        b.seal_all_blocks();
        b.finalize();
    }
    ctx.set_disasm(true);
    let compiled = ctx.compile(&*isa, &mut Default::default()).unwrap_or_else(|e| panic!("{e:?}"));
    let code = compiled.code_buffer();
    assert!(!code.is_empty(), "expected non-empty AVX-512 machine code");
    // Verify EVEX prefix byte `0x62` with `L'L = 10b` (512-bit ZMM: `(byte3 >> 5) & 3 == 2`) appears.
    let evex_512_count = code
        .windows(4)
        .filter(|w| w[0] == 0x62 && (w[2] & 0x04) == 0x04 && ((w[3] >> 5) & 0x3) == 0b10)
        .count();
    assert!(
        evex_512_count >= 10,
        "expected >= 10 EVEX L512 instructions, found {evex_512_count} in {} bytes",
        code.len()
    );
}

#[test]
fn avx512_512bit_compare_mask_and_prefetch_emit_whole_evex() {
    use cranelift_codegen::ir::condcodes::{FloatCC, IntCC};
    use cranelift_codegen::ir::types::*;
    use cranelift_codegen::ir::{AbiParam, InstBuilder, MemFlags, Signature, UserFuncName};
    use cranelift_codegen::settings::Configurable;
    use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};

    let mut flags = cranelift_codegen::settings::builder();
    flags.set("opt_level", "speed").unwrap();
    flags.set("wide_vectors", "true").unwrap();
    flags.set("wide_vectors_512", "true").unwrap();
    let mut isa_b = cranelift_native::builder().unwrap();
    for f in [
        "has_avx",
        "has_avx2",
        "has_fma",
        "has_avx512f",
        "has_avx512bw",
        "has_avx512dq",
        "has_avx512vl",
    ] {
        isa_b.enable(f).unwrap();
    }
    let isa = isa_b.finish(cranelift_codegen::settings::Flags::new(flags)).unwrap();
    let ptr = isa.pointer_type();
    let mut ctx = cranelift_codegen::Context::new();
    let mut sig = Signature::new(isa.default_call_conv());
    for _ in 0..4 {
        sig.params.push(AbiParam::new(ptr));
    }
    sig.returns.push(AbiParam::new(I32));
    ctx.func.signature = sig;
    ctx.func.name = UserFuncName::user(0, 12);
    let mut fc = FunctionBuilderContext::new();
    {
        let mut b = FunctionBuilder::new(&mut ctx.func, &mut fc);
        let e = b.create_block();
        b.append_block_params_for_function_params(e);
        b.switch_to_block(e);
        let (pa, pb, po, pf) = (
            b.block_params(e)[0],
            b.block_params(e)[1],
            b.block_params(e)[2],
            b.block_params(e)[3],
        );
        b.ins().prefetch(pa);
        let fl = MemFlags::trusted();
        let a = b.ins().load(I32X16, fl, pa, 0);
        let bv = b.ins().load(I32X16, fl, pb, 0);
        let eq = b.ins().icmp(IntCC::Equal, a, bv);
        let ult = b.ins().icmp(IntCC::UnsignedLessThan, a, bv);
        let m = b.ins().bor(eq, ult);
        let any = b.ins().vany_true(m);
        let all = b.ins().vall_true(m);
        let hb = b.ins().vhigh_bits(I32, m);
        b.ins().store(fl, m, po, 0);
        let fa = b.ins().load(F32X16, fl, pf, 0);
        let fb = b.ins().load(F32X16, fl, pf, 64);
        let flt = b.ins().fcmp(FloatCC::LessThan, fa, fb);
        let fhb = b.ins().vhigh_bits(I32, flt);
        let any32 = b.ins().uextend(I32, any);
        let all32 = b.ins().uextend(I32, all);
        let s1 = b.ins().iadd(hb, fhb);
        let s2 = b.ins().iadd(any32, all32);
        let res = b.ins().iadd(s1, s2);
        b.ins().return_(&[res]);
        b.seal_all_blocks();
        b.finalize();
    }
    ctx.set_disasm(true);
    let compiled = ctx.compile(&*isa, &mut Default::default()).unwrap_or_else(|e| panic!("{e:?}"));
    let dis = compiled.vcode.as_deref().unwrap_or("");
    assert!(!dis.contains("vextracti64x4"), "512-bit compare/mask should not split to 256-bit:\n{dis}");
    for needle in ["prefetcht0", "vpcmpd", "vpcmpud", "vcmpps", "vptestmd", "kortestw", "vpmovd2m", "kmovw"] {
        assert!(dis.contains(needle), "missing expected 512-bit instruction `{needle}` in:\n{dis}");
    }
}

#[cfg(target_arch = "x86_64")]
#[test]
fn avx512_512bit_compare_mask_runs_live() {
    use cranelift_codegen::ir::condcodes::{FloatCC, IntCC};
    use cranelift_codegen::ir::types::*;
    use cranelift_codegen::ir::{AbiParam, InstBuilder, MemFlags, UserFuncName};
    use cranelift_codegen::settings::Configurable;
    use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
    use cranelift_jit::{JITBuilder, JITModule};
    use cranelift_module::Module;

    if !(std::arch::is_x86_feature_detected!("avx512f")
        && std::arch::is_x86_feature_detected!("avx512bw")
        && std::arch::is_x86_feature_detected!("avx512dq"))
    {
        return;
    }
    let mut flags = cranelift_codegen::settings::builder();
    flags.set("opt_level", "speed").unwrap();
    flags.set("wide_vectors", "true").unwrap();
    flags.set("wide_vectors_512", "true").unwrap();
    let isa = cranelift_native::builder()
        .unwrap()
        .finish(cranelift_codegen::settings::Flags::new(flags))
        .unwrap();
    let ptr = isa.pointer_type();
    let mut module = JITModule::new(JITBuilder::with_isa(isa, cranelift_module::default_libcall_names()));

    // Compile one function testing icmp(u32x16, all 10 IntCC -> 10 bitmasks), fcmp(f32x16, Lt/Gt/Eq/Unord),
    // vany_true, vall_true, vhigh_bits, and non-faulting prefetch(0).
    let mut sig = module.make_signature();
    for _ in 0..5 {
        sig.params.push(AbiParam::new(ptr));
    }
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
        let (pa, pb, pfa, pfb, pout) = (
            b.block_params(e)[0],
            b.block_params(e)[1],
            b.block_params(e)[2],
            b.block_params(e)[3],
            b.block_params(e)[4],
        );
        // Prefetch both valid pointer and NULL (must never fault).
        b.ins().prefetch(pa);
        let nullp = b.ins().iconst(I64, 0);
        b.ins().prefetch(nullp);

        let fl = MemFlags::trusted();
        let a = b.ins().load(I32X16, fl, pa, 0);
        let bv = b.ins().load(I32X16, fl, pb, 0);
        let ccs = [
            IntCC::Equal,
            IntCC::NotEqual,
            IntCC::SignedLessThan,
            IntCC::SignedLessThanOrEqual,
            IntCC::SignedGreaterThan,
            IntCC::SignedGreaterThanOrEqual,
            IntCC::UnsignedLessThan,
            IntCC::UnsignedLessThanOrEqual,
            IntCC::UnsignedGreaterThan,
            IntCC::UnsignedGreaterThanOrEqual,
        ];
        for (idx, cc) in ccs.iter().enumerate() {
            let cmp = b.ins().icmp(*cc, a, bv);
            let hb = b.ins().vhigh_bits(I32, cmp);
            b.ins().store(fl, hb, pout, (idx * 4) as i32);
        }
        let eq_all = b.ins().icmp(IntCC::Equal, a, a);
        let ne_none = b.ins().icmp(IntCC::NotEqual, a, a);
        let eq_some = b.ins().icmp(IntCC::Equal, a, bv);
        let flags_vec = [
            b.ins().vany_true(eq_all),
            b.ins().vall_true(eq_all),
            b.ins().vany_true(ne_none),
            b.ins().vall_true(ne_none),
            b.ins().vany_true(eq_some),
            b.ins().vall_true(eq_some),
        ];
        for (idx, v) in flags_vec.iter().enumerate() {
            let v32 = b.ins().uextend(I32, *v);
            b.ins().store(fl, v32, pout, ((10 + idx) * 4) as i32);
        }
        let fa = b.ins().load(F32X16, fl, pfa, 0);
        let fb = b.ins().load(F32X16, fl, pfb, 0);
        let fccs = [FloatCC::Equal, FloatCC::LessThan, FloatCC::GreaterThan, FloatCC::Unordered, FloatCC::Ordered];
        for (idx, fcc) in fccs.iter().enumerate() {
            let fcmp = b.ins().fcmp(*fcc, fa, fb);
            let hb = b.ins().vhigh_bits(I32, fcmp);
            b.ins().store(fl, hb, pout, ((16 + idx) * 4) as i32);
        }
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
    }
    module.define_function(id, &mut ctx).unwrap();
    module.clear_context(&mut ctx);
    module.finalize_definitions().unwrap();
    let f: extern "C" fn(*const i32, *const i32, *const f32, *const f32, *mut u32) =
        unsafe { std::mem::transmute(module.get_finalized_function(id)) };

    let a: [i32; 16] = [-10, -1, 0, 1, 10, i32::MIN, i32::MAX, 5, 7, -7, 42, 42, 0, -1, 100, -100];
    let b_arr: [i32; 16] = [-10, 1, 0, -1, 20, i32::MAX, i32::MIN, 5, 8, -8, 42, 41, 1, 0, 100, 100];
    let fa: [f32; 16] = [0.0, -1.0, 2.0, f32::NAN, 3.0, 4.0, -5.0, 6.0, 7.0, 8.0, f32::NAN, 10.0, -0.0, 1.5, 2.5, -2.5];
    let fb: [f32; 16] = [0.0, 1.0, -2.0, 1.0, 3.0, 5.0, -5.0, 2.0, 7.0, f32::NAN, f32::NAN, 9.0, 0.0, 1.5, 3.5, -3.5];
    let mut out = [0u32; 21];
    f(a.as_ptr(), b_arr.as_ptr(), fa.as_ptr(), fb.as_ptr(), out.as_mut_ptr());

    let bit = |pred: &dyn Fn(usize) -> bool| -> u32 {
        (0..16).fold(0u32, |m, i| m | (u32::from(pred(i)) << i))
    };
    assert_eq!(out[0], bit(&|i| a[i] == b_arr[i]), "eq");
    assert_eq!(out[1], bit(&|i| a[i] != b_arr[i]), "ne");
    assert_eq!(out[2], bit(&|i| a[i] < b_arr[i]), "slt");
    assert_eq!(out[3], bit(&|i| a[i] <= b_arr[i]), "sle");
    assert_eq!(out[4], bit(&|i| a[i] > b_arr[i]), "sgt");
    assert_eq!(out[5], bit(&|i| a[i] >= b_arr[i]), "sge");
    assert_eq!(out[6], bit(&|i| (a[i] as u32) < (b_arr[i] as u32)), "ult");
    assert_eq!(out[7], bit(&|i| (a[i] as u32) <= (b_arr[i] as u32)), "ule");
    assert_eq!(out[8], bit(&|i| (a[i] as u32) > (b_arr[i] as u32)), "ugt");
    assert_eq!(out[9], bit(&|i| (a[i] as u32) >= (b_arr[i] as u32)), "uge");
    assert_eq!(&out[10..16], &[1, 1, 0, 0, 1, 0], "vany_true/vall_true");
    assert_eq!(out[16], bit(&|i| fa[i] == fb[i]), "feq");
    assert_eq!(out[17], bit(&|i| fa[i] < fb[i]), "flt");
    assert_eq!(out[18], bit(&|i| fa[i] > fb[i]), "fgt");
    assert_eq!(out[19], bit(&|i| fa[i].is_nan() || fb[i].is_nan()), "funord");
    assert_eq!(out[20], bit(&|i| !fa[i].is_nan() && !fb[i].is_nan()), "ford");
}
