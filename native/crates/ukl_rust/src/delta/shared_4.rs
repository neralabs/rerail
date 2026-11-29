//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `k0_pass_keep_items_inner`.
#[inline(never)]
pub(super) unsafe fn i29a4de37f0c5dc86(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
	let mut live = splat(u32::MAX);
	if false {
		x7 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
			x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			let mut t0 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
			if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
				let t1 = splat64(((x9) as usize as u64));
				let t2 = i1a84ecdfbff114bd(l, lid0, splat(u32::MAX), t1);
				t0 = mvn_r(t2);
			}
			x10 = t0;
			if any(&x10) {
				(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
			}
			let mut t3 = [Z; 8];
			let t4 = mvn_r(x10);
			if any(&x10) {
				let t5: [uint32x4_t; 8];
				let t6 = bits(&x10);
				if t6.count_ones() <= 2 {
					let mut t7 = [0u32; 32];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t10: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t11: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t12: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t13 = ic69c9fefbe79b9ed(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = t13;
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t18 = ic69c9fefbe79b9ed(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
					t5 = splat(t18);
				}
				t3 = bsl_r(x10, t5, t3);
			}
			{
				let t19 = [Z; 8];
				t3 = bsl_r(t4, t19, t3);
			}
			ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t3);
			let t20 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		icbae370a857e0639(l, lid0, splat(u32::MAX), arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t21 = iota(gid0);
		let t22 = [Z; 8];
		let t23 = cne_r(t21, t22);
		let t24 = and_r(live, t23);
		{
			live = bic_r(live, t24);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t25 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t26 = splat64(((x9) as usize as u64));
					let t27 = i1a84ecdfbff114bd(l, lid0, live, t26);
					t25 = mvn_r(t27);
				}
				x10 = t25;
				let t28 = and_r(x10, live);
				if any(&t28) {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let mut t29 = [Z; 8];
				let t30 = and_r(live, x10);
				let t31 = bic_r(live, x10);
				if any(&t30) {
					let t32: [uint32x4_t; 8];
					let t33 = bits(&t30);
					if t33.count_ones() <= 2 {
						let mut t34 = [0u32; 32];
						let mut t35 = t33;
						while t35 != 0 {
							let j = t35.trailing_zeros() as usize;
							t35 &= t35 - 1;
							let t36: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t37: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t38: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t39: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t40 = ic69c9fefbe79b9ed(l, lid0, splat(u32::MAX), arg0, t36, t37, x3, t38, t39);
							t34[j] = t40;
						}
						t32 = regs8(t34);
					} else {
						let t41: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t42: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t43: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t44: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t45 = ic69c9fefbe79b9ed(l, lid0, t30, arg0, t41, t42, x3, t43, t44);
						t32 = splat(t45);
					}
					t29 = bsl_r(t30, t32, t29);
				}
				{
					t29 = bsl_r(t31, t22, t29);
				}
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t29);
				let t46 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			icbae370a857e0639(l, lid0, live, arg5, x3);
		}
	}
}

/// `layer_part_of`.
#[inline(never)]
pub(super) unsafe fn i29ccc38ffc3baeff(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(48u64));
	let t1 = lda_u32(t0, live);
	let t2 = splat(4294967295u32);
	let t3 = ceq_r(t1, t2);
	let mut t4 = [Z; 16];
	let t5 = and_r(live, t3);
	let t6 = bic_r(live, t3);
	{
		let t7 = splat64(((0i64) as u64));
		t4 = bsl_w(t5, t7, t4);
	}
	if any(&t6) {
		let t8 = add64(x0, splat64(48u64));
		let t9 = lda_u32(t8, t6);
		let t10 = i0dcb86beb88d3dd7(l, lid0, t6, x0, x1, t9);
		t4 = bsl_w(t6, t10, t4);
	}
	res = t4;
	return res;
}

/// `runs_len`.
#[inline(never)]
pub(super) unsafe fn i2a3b7ca4d8c93477(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let [mut x1, mut x2] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(336u64));
	x1 = lda_u32(t0, live);
	let t1 = add64(x0, splat64(332u64));
	x2 = lda_u32(t1, live);
	let t2 = clt_r(x1, x2);
	let mut t3 = [Z; 8];
	let t4 = and_r(live, t2);
	let t5 = bic_r(live, t2);
	{
		t3 = bsl_r(t4, x1, t3);
	}
	{
		t3 = bsl_r(t5, x2, t3);
	}
	res = t3;
	return res;
}

/// `probe_open`.
#[inline(never)]
pub(super) unsafe fn i2a45affb7661fc52(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) {
	let mut x2: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [[Z; 8]; 4];
	let mut x7 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = addrs_w(x0, live);
	let t1 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t2 = i6521578ba54439a8(l, lid0, live, t1, x1);
	let t3 = add64(x0, splat64(8u64));
	let t4: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((8u64) as u64 as usize));
	let t5 = words16(t3);
	let t6 = words8(live);
	for j in 0..32 { if t6[j] != 0 { core::ptr::copy(((t2.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(64)), (((t5[32 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8) as *mut u8, 64); } }
	let t7 = add64(x0, splat64(84u64));
	let t8: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((84u64) as u64 as usize));
	sta_u32(t7, live, x1);
	let t9 = iota(0u32);
	let t10 = ix_on(live, t9);
	let t11 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((40u64) as usize) as *const u8, t10, 64);
	let t12 = add64(x0, splat64(88u64));
	let t13: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((88u64) as u64 as usize));
	sta_u32(t12, live, t11);
	let t14 = ix_on(live, t9);
	let t15 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((32u64) as usize) as *const u8, t14, 64);
	let t16 = add64(x0, splat64(104u64));
	let t17: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((104u64) as u64 as usize));
	sta_u32(t16, live, t15);
	let t18 = ix_on(live, t9);
	let t19 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t18, 64);
	let t20 = add64(x0, splat64(108u64));
	let t21: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((108u64) as u64 as usize));
	sta_u32(t20, live, t19);
	let t22 = add64(x0, splat64(96u64));
	let t23: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((96u64) as u64 as usize));
	let t24 = splat(2u32);
	sta_u32(t22, live, t24);
	let t25 = ix_on(live, t9);
	let t26 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t25, 64);
	let t27 = ix_on(live, t9);
	let t28 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((32u64) as usize) as *const u8, t27, 64);
	let t29 = ceq_r(t26, t28);
	let t30 = and_r(live, t29);
	{
		live = bic_r(live, t30);
	}
	if any(&live) {
		let t31 = ix_on(live, t9);
		let t32 = ld_u64(((t2.as_ptr() as *const u8)).wrapping_add((24u64) as usize) as *const u8, t31, 64);
		let t33 = add64(t32, splat64(0u64));
		let t34 = lda_u8(t33, live);
		let t35 = add64(x0, splat64(92u64));
		let t36: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((92u64) as u64 as usize));
		let t37 = ldj_u32(|j| (t36[j] as *const u8) as *const u8);
		let t38 = ceq_r(t34, t37);
		let t39 = and_r(live, t38);
		if any(&t39) {
			let t40 = ix_on(t39, t9);
			x3 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((32u64) as usize) as *const u8, t40, 64);
			let t41 = ix_on(t39, t9);
			x4 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t41, 64);
			let mut t42 = t39;
			loop {
				// Lanes part: each its own rounds.
				let t43 = clt_r(x3, x4);
				t42 = and_r(t42, t43);
				if !(any(&t42)) { break; }
				let t44 = add_r(x3, x4);
				x5 = core::array::from_fn(|r| vshlq_u32(t44[r], vdupq_n_s32(-1)));
				let t45 = add64(x0, splat64(92u64));
				let t46: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((92u64) as u64 as usize));
				let t47 = ldj_u32(|j| (t46[j] as *const u8) as *const u8);
				let t48 = iba06be11c7350d67(l, lid0, t42, (t2.as_ptr() as *const u8), 0u32, x5, t47);
				let t49 = add64(x0, splat64(72u64));
				let t50: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((72u64) as u64 as usize));
				let t51 = ldj_u64(|j| (t50[j] as *const u8) as *const u8);
				let t52 = lt64s(t48, t51);
				let t53 = and_r(t42, t52);
				{
					let t54 = splat(1u32);
					let t55 = add_r(x5, t54);
					x3 = bsl_r(t53, t55, x3);
				}
				let t56 = bic_r(t42, t52);
				{
					x4 = bsl_r(t56, x5, x4);
				}
			}
			let t57 = add64(x0, splat64(96u64));
			let t58: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((96u64) as u64 as usize));
			let t59 = [Z; 8];
			sta_u32(t57, t39, t59);
			let t60 = add64(x0, splat64(104u64));
			let t61: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((104u64) as u64 as usize));
			sta_u32(t60, t39, x3);
			live = bic_r(live, t39);
		}
		if any(&live) {
			let t62 = add64(x0, splat64(92u64));
			let t63: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((92u64) as u64 as usize));
			let t64 = ldj_u32(|j| (t63[j] as *const u8) as *const u8);
			x6 = ib7bbebdcc82f8fe6(l, lid0, live, (t2.as_ptr() as *const u8), 0u32, t64);
			let t65 = splat(4294967295u32);
			let t66 = ceq_r(x6, t65);
			let t67 = and_r(live, t66);
			{
				live = bic_r(live, t67);
			}
			if any(&live) {
				let t68 = ix_on(live, t9);
				let t69 = ld_u64((t2.as_ptr() as *const u8) as *const u8, t68, 64);
				let t70 = ix_on(live, t9);
				let t71 = ld_u64((t2.as_ptr() as *const u8) as *const u8, t70, 64);
				let t72 = add64(x0, splat64(72u64));
				let t73: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((72u64) as u64 as usize));
				let t74 = ldj_u64(|j| (t73[j] as *const u8) as *const u8);
				let t75 = splat64(2611923443488327891u64);
				let t76 = i3a185f5d84a3618b(l, lid0, live, t71, 0u64, t75, t74);
				x7 = ic15f29c3462690ea(l, lid0, live, t69, 0u64, x6, t76);
				let t77 = add64(x0, splat64(96u64));
				let t78: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((96u64) as u64 as usize));
				let t79 = splat(1u32);
				sta_u32(t77, live, t79);
				let t80 = add64(x0, splat64(100u64));
				let t81: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((100u64) as u64 as usize));
				sta_u32(t80, live, x6);
				let t82 = shr64(x7, ((32u64) as u32));
				let t83: [uint32x4_t; 8] = lo(t82);
				let t84 = add64(x0, splat64(104u64));
				let t85: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((104u64) as u64 as usize));
				sta_u32(t84, live, t83);
				let t86 = add64(x0, splat64(104u64));
				let t87: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((104u64) as u64 as usize));
				let t88 = ldj_u32(|j| (t87[j] as *const u8) as *const u8);
				let t89: [uint32x4_t; 8] = lo(x7);
				let t90 = add_r(t88, t89);
				let t91 = add64(x0, splat64(108u64));
				let t92: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((108u64) as u64 as usize));
				sta_u32(t91, live, t90);
			}
		}
	}
}

/// `consolidate_place_inner`.
#[inline(never)]
pub(super) unsafe fn i2af0a19d6866d7a4(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x11, mut x13] = [[Z; 8]; 2];
	let mut x17 = [Z; 16];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	let t1 = splat64(((arg5) as usize as u64));
	let t2 = splat(x8);
	x12 = icf065a5c001492ad(l, lid0, t1, x3, t2, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x12).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x12).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t3 = splat(x8);
	x13 = sub_r(t3, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else if false {
		let t4 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t5 = cge_r(x13, t4);
		let t6 = mvn_r(t5);
		let mut t7: [uint32x4_t; 8] = t5;
		if any(&t6) {
			let t8 = splat64(((arg5) as usize as u64));
			let t9 = i1a84ecdfbff114bd(l, lid0, t6, t8);
			t7 = bsl_r(t6, t9, t7);
		}
		let mut t10 = [Z; 8];
		let t11 = mvn_r(t7);
		{
			let t12 = splat(1u32);
			t10 = bsl_r(t7, t12, t10);
		}
		{
			t10 = bsl_r(t11, t0, t10);
		}
		(arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t10[7]));
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t13 = iota(x9);
		let t14 = ceq_r(t13, t0);
		let t15 = and_r(live, t14);
		{
			let t16 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = cge_r(x13, t16);
			let t18 = bic_r(t15, t17);
			let mut t19: [uint32x4_t; 8] = t17;
			if any(&t18) {
				let t20 = splat64(((arg5) as usize as u64));
				let t21 = i1a84ecdfbff114bd(l, lid0, t18, t20);
				t19 = bsl_r(t18, t21, t19);
			}
			let mut t22 = [Z; 8];
			let t23 = and_r(t15, t19);
			let t24 = bic_r(t15, t19);
			{
				let t25 = splat(1u32);
				t22 = bsl_r(t23, t25, t22);
			}
			{
				t22 = bsl_r(t24, t0, t22);
			}
			let t26 = bits(&t15);
			if t26 != 0 {
			    let j = 31 - t26.leading_zeros() as usize;
			    (arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t22)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (((arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t27 = splat64(((arg1) as usize as u64));
	let t28 = splat64(((arg2) as usize as u64));
	let t29 = ib41b5a78b74d4aef(l, lid0, splat(u32::MAX), arg0, t27, t28, ((1i32) != 0));
	let t30 = splat64(((arg0) as usize as u64));
	let t31 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t32 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t30, t31);
	let t33 = iota(0u32);
	let t34 = ld_u32(((t29.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t33, 40);
	let t35 = i07cae3d296f5f096(l, lid0, splat(u32::MAX), t32, t34);
	let t36 = splat64(((arg0) as usize as u64));
	let t37 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t36, t37);
	let t38 = addrs_w(x17, splat(u32::MAX));
	i660c04d3797f4d77(l, lid0, (t29.as_ptr() as *const u8), 0u32, (t35.as_ptr() as *const u8), 0u32, x17, x13, x9, x10, arg8);
}

/// `docs_of_docs_of_items_n`.
#[inline(always)]
pub(super) unsafe fn i2b9d5f1deefa73b9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `blob_find`.
#[inline(never)]
pub(super) unsafe fn i2b9e0f6a18c3df75(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32, x2: &mut [[uint32x4_t; 16]; 4], x3: &mut [[uint32x4_t; 8]; 6]) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = ((0u64).wrapping_mul(8u64)) as usize / 8;
	let t1 = i934bee8f0ae348a1(l, lid0, live, arg0, x1, 0u32, (*x2)[t0]);
	let t2 = iota(0u32);
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(112)));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(112)));
	let t5 = cat_w(lo(t3), lo(t4));
	let t6 = add64(splat64((((t1.as_ptr() as *const u8)) as usize as u64)), t5);
	let t7 = cat_w(lo(t6), hi(t6));
	x5 = i92188b4c0cf2cf9b(l, lid0, live, t7);
	let mut t8 = live;
	loop {
		// Lanes part: each its own rounds.
		let t9 = splat(4294967295u32);
		let t10 = cne_r(x5, t9);
		t8 = and_r(t8, t10);
		if !(any(&t8)) { break; }
		let mut t11 = [Z; 8];
		x6 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t12 = t8;
		loop {
			// Lanes part: each its own rounds.
			let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((x7) < (4u32)) { u32::MAX } else { 0 }), x6[r]));
			t12 = and_r(t12, t13);
			if !(any(&t12)) { break; }
			let t14 = splat64(((arg0) as usize as u64));
			let t15 = splat(x1);
			let t16 = splat(x7);
			let t17 = i011cb8bff17e8537(l, lid0, t12, t14, t15, x5, t16);
			let t18 = ((((x7) as u64)).wrapping_mul(8u64)) as usize / 8;
			let t19 = eq64(t17, (*x2)[t18]);
			x6 = bsl_r(t12, t19, x6);
			let t20 = and_r(t12, live);
			let t21 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		let t22 = mvn_r(x6);
		let t23 = and_r(t8, t22);
		if any(&t23) {
			t11 = orr_r(t11, t23);
		}
		let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t8[r], live[r]), t11[r]));
		if any(&t24) {
			let t25 = splat64(((arg0) as usize as u64));
			let t26 = splat(x1);
			let t27 = splat(4u32);
			let t28 = i011cb8bff17e8537(l, lid0, t24, t25, t26, x5, t27);
			let t29: [uint32x4_t; 8] = lo(t28);
			(*x3)[0] = bsl_r(t24, t29, (*x3)[0]);
			let t30 = splat64(((arg0) as usize as u64));
			let t31 = splat(x1);
			let t32 = splat(5u32);
			let t33 = i011cb8bff17e8537(l, lid0, t24, t30, t31, x5, t32);
			(*((*x3).as_mut_ptr().add(2) as *mut [uint32x4_t; 16])) = bsl_w(t24, t33, (*((*x3).as_mut_ptr().add(2) as *mut [uint32x4_t; 16])));
			let t34 = splat64(((arg0) as usize as u64));
			let t35 = splat(x1);
			let t36 = splat(6u32);
			let t37 = i011cb8bff17e8537(l, lid0, t24, t34, t35, x5, t36);
			(*((*x3).as_mut_ptr().add(4) as *mut [uint32x4_t; 16])) = bsl_w(t24, t37, (*((*x3).as_mut_ptr().add(4) as *mut [uint32x4_t; 16])));
			let t38 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(t24, t38, res);
			live = bic_r(live, t24);
		}
		let t39 = and_r(t8, live);
		let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(112)));
		let t41: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(112)));
		let t42 = cat_w(lo(t40), lo(t41));
		let t43 = add64(splat64((((t1.as_ptr() as *const u8)) as usize as u64)), t42);
		let t44 = cat_w(lo(t43), hi(t43));
		let t45 = i92188b4c0cf2cf9b(l, lid0, t39, t44);
		x5 = bsl_r(t39, t45, x5);
		t8 = and_r(t8, live);
	}
	if any(&live) {
		let t46 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t46, res);
		live = bic_r(live, live);
	}
	res
}

/// `clif_f16_slot`.
#[inline(always)]
pub(super) unsafe fn i2bdece6ee0a799c1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = i1e66e9afe86b634c(l, lid0, live, x0, x1, 0u32, x2);
	return res;
}

/// `by_cols`.
#[inline(never)]
pub(super) unsafe fn i2bfaf31ddb08cde8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = iota(x0i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32((x0b).wrapping_add((80u64) as usize) as *const u8, t2, 128);
		let t4 = splat(x3);
		let t5 = clt_r(t4, t3);
		t0 = and_r(t0, t5);
		if !(any(&t0)) { break; }
		let t6 = ix_on(t0, t1);
		let t7 = ld_u32(((x0b).wrapping_add((64u64) as usize)).wrapping_add(((((x3) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t6, 128);
		x4 = i58cb83c53a42fa8b(l, lid0, t0, x0b, x0i, x1, t7);
		let t8 = ix_on(t0, t1);
		let t9 = ld_u32(((x0b).wrapping_add((64u64) as usize)).wrapping_add(((((x3) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t8, 128);
		x5 = i58cb83c53a42fa8b(l, lid0, t0, x0b, x0i, x2, t9);
		let t10 = ne64(x4, x5);
		let t11 = and_r(t0, t10);
		{
			let t12 = lt64s(x4, x5);
			res = bsl_r(t11, t12, res);
			live = bic_r(live, t11);
		}
		let t13 = and_r(t0, live);
		let t14 = x3;
		x3 = (x3).wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t15 = clt_r(x1, x2);
		res = bsl_r(live, t15, res);
		live = bic_r(live, live);
	}
	res
}

/// `clif_rel_len`.
#[inline(never)]
pub(super) unsafe fn i2bfe064b467540b6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64) -> [uint32x4_t; 8] {
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut x4 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	x2 = 0u64;
	x2 = x1;
	x3 = (x2).wrapping_add(40u64);
	x4 = i1fcb4fc3c4652dbc(l, lid0, live, x0, x3);
	res = x4;
	return res;
}

/// `text_next`.
#[inline(never)]
pub(super) unsafe fn i2c1faffbd69db481(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: &mut [uint32x4_t; 8], x2: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t1, 32);
	let t3 = cge_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t2);
	let t4 = and_r(live, t3);
	{
		let t5 = [Z; 8];
		res = bsl_r(t4, t5, res);
		live = bic_r(live, t4);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 32);
		let t8 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
		let t9 = splat(1u32);
		let t10 = add_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
		(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let t11: [uint32x4_t; 8] = lo(t8);
		let t12 = add64(t7, cat_w(t11, [Z; 8]));
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8((x0b).wrapping_add((16u64) as usize) as *const u8, t13, 32);
		let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vceqzq_u32(t14[r]));
		let t16 = splat(92u32);
		let t17 = cne_r(x3, t16);
		let t18 = orr_r(t15, t17);
		let t19 = and_r(live, t18);
		if any(&t19) {
			let t20 = splat(128u32);
			let t21 = clt_r(x3, t20);
			let mut t22 = [Z; 8];
			let t23 = and_r(t19, t21);
			let t24 = bic_r(t19, t21);
			{
				t22 = bsl_r(t23, t9, t22);
			}
			{
				let t25 = splat(224u32);
				let t26 = clt_r(x3, t25);
				let mut t27 = [Z; 8];
				let t28 = and_r(t24, t26);
				let t29 = bic_r(t24, t26);
				{
					let t30 = splat(2u32);
					t27 = bsl_r(t28, t30, t27);
				}
				{
					let t31 = splat(240u32);
					let t32 = clt_r(x3, t31);
					let mut t33 = [Z; 8];
					let t34 = and_r(t29, t32);
					let t35 = bic_r(t29, t32);
					{
						let t36 = splat(3u32);
						t33 = bsl_r(t34, t36, t33);
					}
					{
						let t37 = splat(4u32);
						t33 = bsl_r(t35, t37, t33);
					}
					t27 = bsl_r(t29, t33, t27);
				}
				t22 = bsl_r(t24, t27, t22);
			}
			x4 = t22;
			(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t19, x3, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				// Lanes part: each its own rounds.
				let t39 = splat(x5);
				let t40 = clt_r(t39, x4);
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t41, 32);
				let t43 = clt_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t42);
				let t44 = and_r(t40, t43);
				t38 = and_r(t38, t44);
				if !(any(&t38)) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 32);
				let t47 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
				let t48 = add_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
				(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t38, t48, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t49: [uint32x4_t; 8] = lo(t47);
				let t50 = add64(t46, cat_w(t49, [Z; 8]));
				let t51 = lda_u8(t50, t38);
				let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t51[r], vdupq_n_s32((((8u32).wrapping_mul(x5)) & 31) as i32)));
				let t53 = orr_r((*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0], t52);
				(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t38, t53, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t54 = and_r(t38, live);
				let t55 = x5;
				x5 = (x5).wrapping_add(1u32);
			}
			res = bsl_r(t19, x4, res);
			live = bic_r(live, t19);
		}
		if any(&live) {
			let t56 = ix_on(live, t0);
			let t57 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t56, 32);
			let t58 = cge_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t57);
			let t59 = and_r(live, t58);
			if any(&t59) {
				let t60 = i6f2a6b6b49b16ad8(l, lid0, t59, t16, &mut (*x2));
				res = bsl_r(t59, t60, res);
				live = bic_r(live, t59);
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 32);
				let t63 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
				let t64 = add_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
				(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t64, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t65: [uint32x4_t; 8] = lo(t63);
				let t66 = add64(t62, cat_w(t65, [Z; 8]));
				x6 = lda_u8(t66, live);
				let t67 = [vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6)];
				let t68: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t67[r]));
				let t69: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t68[r]));
				let t70: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t69[r]));
				let t71: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t70[r]));
				let t72: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t71[r]));
				let t73: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t72[r]));
				let t74 = t73;
				't75: {
					let t76: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], Z)));
					if any(&t76) {
						let t77 = splat(34u32);
						let t78 = i6f2a6b6b49b16ad8(l, lid0, t76, t77, &mut (*x2));
						res = bsl_r(t76, t78, res);
						live = bic_r(live, t76);
					}
					let t79: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(1))));
					if any(&t79) {
						let t80 = i6f2a6b6b49b16ad8(l, lid0, t79, t16, &mut (*x2));
						res = bsl_r(t79, t80, res);
						live = bic_r(live, t79);
					}
					let t81: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(2))));
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = i6f2a6b6b49b16ad8(l, lid0, t81, t82, &mut (*x2));
						res = bsl_r(t81, t83, res);
						live = bic_r(live, t81);
					}
					let t84: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(3))));
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = i6f2a6b6b49b16ad8(l, lid0, t84, t85, &mut (*x2));
						res = bsl_r(t84, t86, res);
						live = bic_r(live, t84);
					}
					let t87: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(4))));
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = i6f2a6b6b49b16ad8(l, lid0, t87, t88, &mut (*x2));
						res = bsl_r(t87, t89, res);
						live = bic_r(live, t87);
					}
					let t90: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(5))));
					if any(&t90) {
						let t91 = i8496cafe75f9d9c3(l, lid0, t90, x0b, x0i, &mut (*x1));
						x7 = bsl_r(t90, t91, x7);
						let t92 = splat(4294967295u32);
						let t93 = ceq_r(x7, t92);
						let mut t94 = [Z; 8];
						let t95 = and_r(t90, t93);
						let t96 = bic_r(t90, t93);
						{
							t94 = bsl_r(t95, t92, t94);
						}
						if any(&t96) {
							let t97 = i6f2a6b6b49b16ad8(l, lid0, t96, x7, &mut (*x2));
							t94 = bsl_r(t96, t97, t94);
						}
						res = bsl_r(t90, t94, res);
						live = bic_r(live, t90);
					}
					let t98: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(6))));
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
						let t100 = sub_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
						(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t98, t100, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t101 = i6f2a6b6b49b16ad8(l, lid0, t98, t16, &mut (*x2));
						res = bsl_r(t98, t101, res);
						live = bic_r(live, t98);
					}
				}
			}
		}
	}
	res
}

/// `umax`.
#[inline(never)]
pub(super) unsafe fn i2c2ad28c3ac66fa3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = cgt_r(x0, x1);
	let mut t1 = [Z; 8];
	let t2 = and_r(live, t0);
	let t3 = bic_r(live, t0);
	{
		t1 = bsl_r(t2, x0, t1);
	}
	{
		t1 = bsl_r(t3, x1, t1);
	}
	res = t1;
	return res;
}

/// `change_rows_change_items_n`.
#[inline(always)]
pub(super) unsafe fn i2c3a5325d44b9233(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `ix_ordered`.
#[inline(never)]
pub(super) unsafe fn i2d7a9816beac3e5e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i722b67144445c4a8(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = splat(4u32);
	let t2 = add_r(t0, t1);
	let t3: [uint32x4_t; 8] = lo(t2);
	let t4 = add64(x0, cat_w(t3, [Z; 8]));
	let t5 = lda_u32(t4, live);
	let t6 = [Z; 8];
	res = cne_r(t5, t6);
	return res;
}

/// `sk_cell`.
#[inline(never)]
pub(super) unsafe fn i2de9ff3b0177a601(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = splat(32u32);
	let t1 = mul_r(x0, t0);
	let t2: u32;
	if ((x1) < (32u32)) {
		t2 = x1;
	} else {
		t2 = 32u32;
	}
	let t3 = splat(t2);
	let t4 = add_r(t1, t3);
	let t5 = splat(1u32);
	res = sub_r(t4, t5);
	return res;
}

/// `ukl_ld_window`.
#[inline(never)]
pub(super) unsafe fn i2e0e4e6c9f86c73e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 8];
	let [mut x3, mut x5] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		let t0 = add64(x0, x1);
		res = lda_u64(t0, live);
		return res;
	}
	if ((x2) == (4u32)) {
		let t1 = add64(x0, x1);
		let t2 = lda_u32(t1, live);
		res = cat_w(lo(t2), [Z; 8]);
		return res;
	}
	if ((x2) == (2u32)) {
		let t3 = add64(x0, x1);
		let t4 = lda_u16(t3, live);
		res = cat_w(lo(t4), [Z; 8]);
		return res;
	}
	if ((x2) == (1u32)) {
		let t5 = add64(x0, x1);
		let t6 = lda_u8(t5, live);
		res = cat_w(lo(t6), [Z; 8]);
		return res;
	}
	let t7 = add64(x0, x1);
	let t8 = add64(x0, x1);
	let t9 = splat(7u32);
	let t10 = and_r(lo(t8), t9);
	let t11: [uint32x4_t; 8] = lo(t10);
	x3 = sub64(t7, cat_w(t11, [Z; 8]));
	let t12 = addrs_w(x3, live);
	let t13 = add64(x0, x1);
	let t14 = and_r(lo(t13), t9);
	let t15 = splat(8u32);
	x4 = mul_r(t14, t15);
	let t16 = ldj_u64(|j| (t12[j] as *const u8) as *const u8);
	let t17: [uint32x4_t; 8] = lo(x4);
	x5 = shrv64(t16, t17);
	let t18 = [Z; 8];
	let t19 = cne_r(x4, t18);
	let t20 = splat((x2).wrapping_mul(8u32));
	let t21 = add_r(x4, t20);
	let t22 = splat(64u32);
	let t23 = cgt_r(t21, t22);
	let t24 = and_r(t19, t23);
	let mut t25 = [Z; 16];
	let t26 = and_r(live, t24);
	let t27 = bic_r(live, t24);
	{
		let t28 = add64(x3, splat64((1u64).wrapping_mul(8u64)));
		let t29: [usize; 32] = core::array::from_fn(|j| t12[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
		let t30 = ldj_u64(|j| (t29[j] as *const u8) as *const u8);
		let t31 = sub_r(t22, x4);
		let t32: [uint32x4_t; 8] = lo(t31);
		let t33 = shlv64(t30, t32);
		let t34 = orr_r(x5, t33);
		t25 = bsl_w(t26, t34, t25);
	}
	{
		t25 = bsl_w(t27, x5, t25);
	}
	res = t25;
	return res;
}

/// `cache_sizes`.
#[inline(never)]
pub(super) unsafe fn i2ea74c3d9427f759(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2 = [[0u8; 16]; 32];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = words8(live);
	for j in 0..32 { if t0[j] != 0 { core::ptr::write_bytes(((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(16)) as *mut u8, 0, 16); } }
	let t1 = [Z; 8];
	let t2 = iota(0u32);
	let t3 = words8(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8) as *mut u8).add(t3[j] as usize * 16));
	let t4 = words8(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t4[j] as usize * 16));
	let t5 = words8(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t5[j] as usize * 16));
	let t6 = words8(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t6[j] as usize * 16));
	let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t2[r]));
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t2[r]));
	let t9 = cat_w(t7, t8);
	let t10 = add64(splat64((((x2.as_mut_ptr() as *const u8)) as usize as u64)), t9);
	let t11 = cat_w(lo(t10), hi(t10));
	res = i3e558069f4f5f7f3(l, lid0, live, x0, x1, t1, t11);
	return res;
}

/// `state_owner`.
#[inline(never)]
pub(super) unsafe fn i2f10dfb0c9cfc788(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4_32, mut x4_36, mut x4_40] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3 = if8422deec4cd9356(l, lid0, t0, x0, x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t0, t4);
		x4_32 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(32) as *const u8, t5, 64);
		let t6 = ix_on(t0, t4);
		x4_36 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(36) as *const u8, t6, 64);
		let t7 = ix_on(t0, t4);
		x4_40 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40) as *const u8, t7, 64);
		let t8 = cge_r(x2, x4_32);
		let t9 = and_r(t8, t0);
		if any(&t9) {
			let t10 = clt_r(x2, x4_36);
			let mut t11 = [Z; 8];
			let t12 = and_r(t0, t10);
			let t13 = bic_r(t0, t10);
			{
				t11 = bsl_r(t12, x3, t11);
			}
			{
				t11 = bsl_r(t13, t1, t11);
			}
			res = bsl_r(t0, t11, res);
			live = bic_r(live, t0);
		}
		let t14 = and_r(t0, live);
		if any(&t14) {
			x3 = x4_40;
		}
		let t15 = and_r(t0, live);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t16 = splat(4294967295u32);
		res = bsl_r(live, t16, res);
		return res;
	}
	res
}

/// `delta_sort_from`.
#[inline(never)]
pub(super) unsafe fn i2f55bcabb67d7702(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = add_r(x1, t0);
	let t2: [uint32x4_t; 8] = lo(t1);
	let t3 = add64(x0, cat_w(t2, [Z; 8]));
	let t4 = lda_u32(t3, live);
	let t5 = [Z; 8];
	let t6 = cne_r(t4, t5);
	let mut t7 = [Z; 8];
	let t8 = and_r(live, t6);
	let t9 = bic_r(live, t6);
	{
		t7 = bsl_r(t8, x3, t7);
	}
	{
		t7 = bsl_r(t9, x2, t7);
	}
	res = t7;
	return res;
}

/// `consolidate_passes_inner`.
#[inline(never)]
pub(super) unsafe fn i2f928f591e9ef908(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let t0 = splat64(((arg1) as usize as u64));
	let mut arg1_w: [uint32x4_t; 16] = t0;
	let t1 = splat64(((arg2) as usize as u64));
	let mut arg2_w: [uint32x4_t; 16] = t1;
	let t2 = splat64(((arg4) as usize as u64));
	let mut arg4_w: [uint32x4_t; 16] = t2;
	let t3 = splat64(((arg5) as usize as u64));
	let mut arg5_w: [uint32x4_t; 16] = t3;
	let mut x10: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x11_16, mut x11_20] = [[Z; 8]; 5];
	let [mut x12, mut x11_0] = [[Z; 16]; 2];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t4 = iota(gid0);
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t4[r], vdupq_n_s32(-5)));
	x8 = ib21ad43f25f07742(l, lid0, arg5_w, x3, t5, &mut x7);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x8, t6);
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t8 = splat(a0);
		let t9 = mul_r(x8, t8);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t9[r]));
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t9[r]));
		let t12 = cat_w(t10, t11);
		arg1_w = add64(arg1_w, t12);
		let t13 = addrs_w(arg1_w, live);
		let t14 = splat(a1);
		let t15 = mul_r(x8, t14);
		let t16: [uint32x4_t; 8] = lo(t15);
		arg2_w = add64(arg2_w, cat_w(t16, [Z; 8]));
		let t17 = addrs_w(arg2_w, live);
		let t18 = splat((((107u32) & (!(15u32)))).wrapping_add(192u32));
		let t19 = mul_r(x8, t18);
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t19[r]));
		let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t19[r]));
		let t22 = cat_w(t20, t21);
		arg4_w = add64(arg4_w, t22);
		let t23 = addrs_w(arg4_w, live);
		let t24 = splat((((107u32) & (!(15u32)))).wrapping_add(192u32));
		let t25 = mul_r(x8, t24);
		let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t25[r]));
		let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t25[r]));
		let t28 = cat_w(t26, t27);
		arg5_w = add64(arg5_w, t28);
		let t29 = addrs_w(arg5_w, live);
		let t30 = splat(32u32);
		let t31 = mul_r(x7, t30);
		x9 = sub_r(t4, t31);
		let t32 = add64(arg4_w, splat64(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64)));
		let t33: [usize; 32] = core::array::from_fn(|j| t23[j].wrapping_add((((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64)) as u64 as usize));
		let t34 = ldj_u32(|j| (t33[j] as *const u8) as *const u8);
		let t35 = cge_r(x9, t34);
		let t36 = bic_r(live, t35);
		let mut t37: [uint32x4_t; 8] = t35;
		if any(&t36) {
			let t38 = i1a84ecdfbff114bd(l, lid0, t36, arg5_w);
			t37 = bsl_r(t36, t38, t37);
		}
		let t39 = and_r(live, t37);
		{
			live = bic_r(live, t39);
		}
		if any(&live) {
			let t40 = ie7cf7afd1c6d7b43(l, lid0, live, arg0, arg1_w, arg2_w, ((1i32) != 0));
			let t41 = add64(arg1_w, splat64((1u64).wrapping_mul(4u64)));
			let t42: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((1u64).wrapping_mul(4u64)) as u64 as usize));
			let t43 = ldj_u32(|j| (t42[j] as *const u8) as *const u8);
			let t44 = splat64(((arg0) as usize as u64));
			let t45 = if7427150a26a82ee(l, lid0, live, t44, t43);
			let t46 = iota(0u32);
			let t47 = ix_on(live, t46);
			let t48 = ld_u32(((t40.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t47, 40);
			let t49 = i07cae3d296f5f096(l, lid0, live, t45, t48);
			let t50 = ix_on(live, t46);
			x11_0 = ld_u64((t49.as_ptr() as *const u8) as *const u8, t50, 64);
			let t51 = addrs_w(x11_0, live);
			let t52 = ix_on(live, t46);
			x11_16 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(16) as *const u8, t52, 64);
			let t53 = ix_on(live, t46);
			x11_20 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(20) as *const u8, t53, 64);
			let t54 = add64(arg1_w, splat64((1u64).wrapping_mul(4u64)));
			let t55: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((1u64).wrapping_mul(4u64)) as u64 as usize));
			let t56 = ldj_u32(|j| (t55[j] as *const u8) as *const u8);
			let t57 = splat64(((arg0) as usize as u64));
			x12 = if7427150a26a82ee(l, lid0, live, t57, t56);
			let t58 = addrs_w(x12, live);
			let t59 = ix_on(live, t46);
			let t60 = ld_u32(((t40.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t59, 40);
			iaf8a29b6eb9016c9(l, lid0, live, (t40.as_ptr() as *const u8), 0u32, x11_0, 12u32, x11_0, x11_16, x11_20, t60, x9);
		}
	}
}

/// `rr_extra`.
#[inline(always)]
pub(super) unsafe fn i2fbcb23ccdec153b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i4e95620788e18839(l, lid0, live, x0, x1);
	let t1 = splat(2147483648u32);
	let t2 = and_r(t0, t1);
	let t3 = [Z; 8];
	res = cne_r(t2, t3);
	return res;
}

/// `consolidate_count_inner`.
#[inline(never)]
pub(super) unsafe fn i305f9fbd97ce46c0(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let [mut x11, mut x13, mut x21, mut x22, mut x16_24, mut x16_28, mut x16_32, mut x15_36] = [[Z; 8]; 8];
	let [mut x17, mut x16_0] = [[Z; 16]; 2];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	let t1 = splat64(((arg5) as usize as u64));
	let t2 = splat(x8);
	x12 = icf065a5c001492ad(l, lid0, t1, x3, t2, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x12).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x12).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t3 = splat(x8);
	x13 = sub_r(t3, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else if false {
		let t4 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t5 = cge_r(x13, t4);
		let t6 = mvn_r(t5);
		let mut t7: [uint32x4_t; 8] = t5;
		if any(&t6) {
			let t8 = splat64(((arg5) as usize as u64));
			let t9 = i1a84ecdfbff114bd(l, lid0, t6, t8);
			t7 = bsl_r(t6, t9, t7);
		}
		let mut t10 = [Z; 8];
		let t11 = mvn_r(t7);
		{
			let t12 = splat(1u32);
			t10 = bsl_r(t7, t12, t10);
		}
		{
			t10 = bsl_r(t11, t0, t10);
		}
		(arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t10[7]));
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t13 = iota(x9);
		let t14 = ceq_r(t13, t0);
		let t15 = and_r(live, t14);
		{
			let t16 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = cge_r(x13, t16);
			let t18 = bic_r(t15, t17);
			let mut t19: [uint32x4_t; 8] = t17;
			if any(&t18) {
				let t20 = splat64(((arg5) as usize as u64));
				let t21 = i1a84ecdfbff114bd(l, lid0, t18, t20);
				t19 = bsl_r(t18, t21, t19);
			}
			let mut t22 = [Z; 8];
			let t23 = and_r(t15, t19);
			let t24 = bic_r(t15, t19);
			{
				let t25 = splat(1u32);
				t22 = bsl_r(t23, t25, t22);
			}
			{
				t22 = bsl_r(t24, t0, t22);
			}
			let t26 = bits(&t15);
			if t26 != 0 {
			    let j = 31 - t26.leading_zeros() as usize;
			    (arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t22)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (((arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t27 = splat64(((arg1) as usize as u64));
	let t28 = splat64(((arg2) as usize as u64));
	let t29 = ib8fc55fb9ed5af71(l, lid0, splat(u32::MAX), arg0, t27, t28, ((1i32) != 0));
	let t30 = iota(0u32);
	x15_36 = ld_u32((t29.as_ptr() as *const u8).wrapping_add(36) as *const u8, t30, 40);
	let t31 = splat64(((arg0) as usize as u64));
	let t32 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t33 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t31, t32);
	let t34 = i07cae3d296f5f096(l, lid0, splat(u32::MAX), t33, x15_36);
	x16_0 = ld_u64((t34.as_ptr() as *const u8) as *const u8, t30, 64);
	let t35 = addrs_w(x16_0, splat(u32::MAX));
	x16_24 = ld_u32((t34.as_ptr() as *const u8).wrapping_add(24) as *const u8, t30, 64);
	x16_28 = ld_u32((t34.as_ptr() as *const u8).wrapping_add(28) as *const u8, t30, 64);
	x16_32 = ld_u32((t34.as_ptr() as *const u8).wrapping_add(32) as *const u8, t30, 64);
	let t36 = splat64(((arg0) as usize as u64));
	let t37 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t36, t37);
	let t38 = addrs_w(x17, splat(u32::MAX));
	x18 = 0u32;
	x19 = 0u32;
	x20 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x20) < (64u32))) { break; }
		let t39 = splat(64u32);
		let t40 = mul_r(x13, t39);
		let t41 = splat(x20);
		let t42 = add_r(t40, t41);
		let t43 = iota(x9);
		x21 = add_r(t42, t43);
		let t44 = clt_r(x21, x15_36);
		let t45 = iota(x9.wrapping_add(x20));
		let t46 = clt_r(t45, t39);
		let t47 = and_r(t46, t44);
		let mut t48 = [Z; 8];
		let t49 = mvn_r(t47);
		{
			let t50 = splat(4u32);
			let t51 = mul_r(t50, x21);
			let t52 = add_r(x16_24, t51);
			let t53: [uint32x4_t; 8] = lo(t52);
			let t54 = add64(x16_0, cat_w(t53, [Z; 8]));
			let t55 = lda_u32(t54, t47);
			t48 = bsl_r(t47, t55, t48);
		}
		{
			let t56 = splat(((0i32) as u32));
			t48 = bsl_r(t49, t56, t48);
		}
		x22 = t48;
		let t57 = splat(((0i32) as u32));
		let t58 = cne_r(x22, t57);
		let mut t59 = [Z; 8];
		let t60 = mvn_r(t58);
		{
			let t61 = splat(1u32);
			t59 = bsl_r(t58, t61, t59);
		}
		{
			t59 = bsl_r(t60, t0, t59);
		}
		let t62 = if51a790d983f2876(l, lid0, splat(u32::MAX), t59, x9, x10, arg8);
		x18 = (x18).wrapping_add(t62);
		let t63: [uint32x4_t; 8] = core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x22[r]), vreinterpretq_s32_u32(t57[r])));
		let mut t64 = [Z; 8];
		let t65 = mvn_r(t63);
		{
			let t66 = splat(1u32);
			t64 = bsl_r(t63, t66, t64);
		}
		{
			t64 = bsl_r(t65, t0, t64);
		}
		let t67 = if51a790d983f2876(l, lid0, splat(u32::MAX), t64, x9, x10, arg8);
		x19 = (x19).wrapping_add(t67);
		x20 = (x20).wrapping_add(x10);
	}
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else if false {
		let t68 = splat(4u32);
		let t69 = mul_r(t68, x13);
		let t70 = add_r(x16_28, t69);
		let t71: [uint32x4_t; 8] = lo(t70);
		let t72 = add64(x16_0, cat_w(t71, [Z; 8]));
		let t73 = splat(x18);
		staf_u32(t72, t73);
		let t74 = mul_r(t68, x13);
		let t75 = add_r(x16_32, t74);
		let t76: [uint32x4_t; 8] = lo(t75);
		let t77 = add64(x16_0, cat_w(t76, [Z; 8]));
		let t78 = splat(x19);
		staf_u32(t77, t78);
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t79 = iota(x9);
		let t80 = ceq_r(t79, t0);
		let t81 = and_r(live, t80);
		{
			let t82 = splat(4u32);
			let t83 = mul_r(t82, x13);
			let t84 = add_r(x16_28, t83);
			let t85: [uint32x4_t; 8] = lo(t84);
			let t86 = add64(x16_0, cat_w(t85, [Z; 8]));
			let t87 = splat(x18);
			sta_u32(t86, t81, t87);
			let t88 = mul_r(t82, x13);
			let t89 = add_r(x16_32, t88);
			let t90: [uint32x4_t; 8] = lo(t89);
			let t91 = add64(x16_0, cat_w(t90, [Z; 8]));
			let t92 = splat(x19);
			sta_u32(t91, t81, t92);
		}
	}
}

/// `merge_passes_more`.
#[inline(never)]
pub(super) unsafe fn i314d9cdbd1974319(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6_36 = [Z; 8];
	let [mut x8, mut x7_0] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((x1) as usize as u64));
	let t1 = splat64(((x2) as usize as u64));
	let t2 = ib8fc55fb9ed5af71(l, lid0, live, arg0, t0, t1, ((0i32) != 0));
	let t3 = iota(0u32);
	let t4 = ix_on(live, t3);
	x6_36 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(36) as *const u8, t4, 40);
	let t5 = splat64(((arg0) as usize as u64));
	let t6 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t7 = i335cdf2d5e145d93(l, lid0, live, t5, t6);
	let t8 = i07cae3d296f5f096(l, lid0, live, t7, x6_36);
	let t9 = ix_on(live, t3);
	x7_0 = ld_u64((t8.as_ptr() as *const u8) as *const u8, t9, 64);
	let t10 = addrs_w(x7_0, live);
	let t11 = splat64(((arg0) as usize as u64));
	let t12 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t11, t12);
	let t13 = addrs_w(x8, live);
	let t14 = splat(12u32);
	res = i1841cd4003c69111(l, lid0, live, x7_0, t14, x6_36);
	return res;
}

/// `clif_f16_end_stated`.
#[inline(always)]
pub(super) unsafe fn i315d5ceef27a5508(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = ie0b151389bea2a32(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = i6e3fb49af8f703a8(l, lid0, live, x0, &mut (*x1), x2);
	res = add_r(t0, t1);
	return res;
}

/// `k_arity`.
#[inline(never)]
pub(super) unsafe fn i31b1213b5ff1af03(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32) -> [uint32x4_t; 8] {
	let mut x1 = [[0u8; 32]; 32];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = words8(live);
	for j in 0..32 { if t0[j] != 0 { core::ptr::write_bytes(((x1.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(32)) as *mut u8, 0, 32); } }
	let t1 = splat(3u32);
	let t2 = iota(0u32);
	let t3 = words8(t2);
	stj_u32(live, t1, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t3[j] as usize * 32));
	let t4 = splat(6u32);
	let t5 = words8(t2);
	stj_u32(live, t4, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t5[j] as usize * 32));
	let t6 = words8(t2);
	stj_u32(live, t4, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t6[j] as usize * 32));
	let t7 = words8(t2);
	stj_u32(live, t1, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t7[j] as usize * 32));
	let t8 = words8(t2);
	stj_u32(live, t1, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t8[j] as usize * 32));
	let t9 = words8(t2);
	stj_u32(live, t1, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u8).add(t9[j] as usize * 32));
	let t10 = splat(2u32);
	let t11 = words8(t2);
	stj_u32(live, t10, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t11[j] as usize * 32));
	let t12 = words8(t2);
	stj_u32(live, t10, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u8).add(t12[j] as usize * 32));
	let t13 = ix_on(live, t2);
	res = ld_u32(((x1.as_mut_ptr() as *const u8)).wrapping_add(((((x0) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t13, 32);
	return res;
}

/// `clif_f16_width`.
#[inline(always)]
pub(super) unsafe fn i32125ed8fef2fe2f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i6c6c446851864115(l, lid0, live, x0, &mut (*x1), 16u32);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((((4u32).wrapping_mul(x2)) & 31) as i32))));
	let t2 = splat(15u32);
	res = and_r(t1, t2);
	return res;
}

/// `clif_f16_end_of`.
#[inline(always)]
pub(super) unsafe fn i332228072c1af934(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i96013961d338e66c(l, lid0, live, x0, x1, x2);
	res = i4739ec65ac1b3af8(l, lid0, live, x0, x1, x2, t0);
	return res;
}

/// `blk`.
#[inline(always)]
pub(super) unsafe fn i335cdf2d5e145d93(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = i347afbd61010218f(l, lid0, live, x0, x1);
	let t1 = add64(t0, splat64(16u64));
	res = lda_u64(t1, live);
	return res;
}

/// `parts_rel`.
#[inline(always)]
pub(super) unsafe fn i336ea059f4954a88(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(344u64));
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `ord_a0`.
#[inline(never)]
pub(super) unsafe fn i3473e545efdb0029(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((92u64) as usize) as *const u8, t1, 128);
	let t3 = i9955f07181bb42fb(l, lid0, live, t2);
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(1u32)));
	let t5 = [Z; 8];
	let t6 = ceq_r(t4, t5);
	let mut t7 = [Z; 8];
	let t8 = and_r(live, t6);
	let t9 = bic_r(live, t6);
	if any(&t8) {
		let t10 = ix_on(t8, t0);
		let t11 = ld_u32((x0b).wrapping_add((104u64) as usize) as *const u8, t10, 128);
		t7 = bsl_r(t8, t11, t7);
	}
	if any(&t9) {
		let t12 = ix_on(t9, t0);
		let t13 = ld_u32((x0b).wrapping_add((116u64) as usize) as *const u8, t12, 128);
		t7 = bsl_r(t9, t13, t7);
	}
	res = t7;
	return res;
}

/// `desc_row`.
#[inline(never)]
pub(super) unsafe fn i347afbd61010218f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x2, mut x3, mut x4, mut x5, mut x6] = [[Z; 16]; 5];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x2 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t1 = add64(x0, splat64(8u64));
	let t2: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((8u64) as u64 as usize));
	x3 = t1;
	let t3 = addrs_w(x3, live);
	let t4 = splat64(0u64);
	x4 = t4;
	x5 = x2;
	loop {
		// Rounds of one condition: every lane goes on.
		let t5 = lt64(x4, x5);
		let t6 = and_r(t5, live);
		if !(any(&t6)) { break; }
		let t7 = add64(x4, x5);
		let t8 = splat(2u32);
		let (mut t9xl, mut t9xh, mut t9yl, mut t9yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
		vst1q_u32(t9xl.as_mut_ptr().add(0), t7[0]); vst1q_u32(t9xh.as_mut_ptr().add(0), t7[8]); vst1q_u32(t9yl.as_mut_ptr().add(0), t8[0]); vst1q_u32(t9yh.as_mut_ptr().add(0), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(4), t7[1]); vst1q_u32(t9xh.as_mut_ptr().add(4), t7[9]); vst1q_u32(t9yl.as_mut_ptr().add(4), t8[1]); vst1q_u32(t9yh.as_mut_ptr().add(4), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(8), t7[2]); vst1q_u32(t9xh.as_mut_ptr().add(8), t7[10]); vst1q_u32(t9yl.as_mut_ptr().add(8), t8[2]); vst1q_u32(t9yh.as_mut_ptr().add(8), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(12), t7[3]); vst1q_u32(t9xh.as_mut_ptr().add(12), t7[11]); vst1q_u32(t9yl.as_mut_ptr().add(12), t8[3]); vst1q_u32(t9yh.as_mut_ptr().add(12), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(16), t7[4]); vst1q_u32(t9xh.as_mut_ptr().add(16), t7[12]); vst1q_u32(t9yl.as_mut_ptr().add(16), t8[4]); vst1q_u32(t9yh.as_mut_ptr().add(16), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(20), t7[5]); vst1q_u32(t9xh.as_mut_ptr().add(20), t7[13]); vst1q_u32(t9yl.as_mut_ptr().add(20), t8[5]); vst1q_u32(t9yh.as_mut_ptr().add(20), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(24), t7[6]); vst1q_u32(t9xh.as_mut_ptr().add(24), t7[14]); vst1q_u32(t9yl.as_mut_ptr().add(24), t8[6]); vst1q_u32(t9yh.as_mut_ptr().add(24), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(28), t7[7]); vst1q_u32(t9xh.as_mut_ptr().add(28), t7[15]); vst1q_u32(t9yl.as_mut_ptr().add(28), t8[7]); vst1q_u32(t9yh.as_mut_ptr().add(28), Z);
		for j in 0..32 { let q = (((t9xh[j] as u64) << 32 | t9xl[j] as u64) as u64).checked_div(((t9yh[j] as u64) << 32 | t9yl[j] as u64) as u64).unwrap_or(0) as u64; t9xl[j] = q as u32; t9xh[j] = (q >> 32) as u32; }
		let t10: [uint32x4_t; 8] = [vld1q_u32(t9xl.as_ptr().add(0)), vld1q_u32(t9xl.as_ptr().add(4)), vld1q_u32(t9xl.as_ptr().add(8)), vld1q_u32(t9xl.as_ptr().add(12)), vld1q_u32(t9xl.as_ptr().add(16)), vld1q_u32(t9xl.as_ptr().add(20)), vld1q_u32(t9xl.as_ptr().add(24)), vld1q_u32(t9xl.as_ptr().add(28))];
		let t11: [uint32x4_t; 8] = [vld1q_u32(t9xh.as_ptr().add(0)), vld1q_u32(t9xh.as_ptr().add(4)), vld1q_u32(t9xh.as_ptr().add(8)), vld1q_u32(t9xh.as_ptr().add(12)), vld1q_u32(t9xh.as_ptr().add(16)), vld1q_u32(t9xh.as_ptr().add(20)), vld1q_u32(t9xh.as_ptr().add(24)), vld1q_u32(t9xh.as_ptr().add(28))];
		x6 = cat_w(t10, t11);
		let t12 = mul64(x6, splat64(32u64));
		let t13 = add64(x3, t12);
		let t14 = lda_u32(t13, live);
		let t15 = clt_r(t14, x1);
		let t16 = and_r(t15, live);
		if any(&t16) {
			x4 = add64(x6, splat64(1u64));
		} else {
			x5 = x6;
		}
	}
	let t17 = lt64(x4, x2);
	let t18 = mul64(x4, splat64(32u64));
	let t19 = add64(x3, t18);
	let t20 = lda_u32(t19, live);
	let t21 = ceq_r(t20, x1);
	let t22 = and_r(t17, t21);
	let mut t23 = [Z; 16];
	let t24 = and_r(live, t22);
	let t25 = bic_r(live, t22);
	{
		let t26 = mul64(x4, splat64(32u64));
		let t27 = add64(x3, t26);
		t23 = bsl_w(t24, t27, t23);
	}
	{
		t23 = bsl_w(t25, t4, t23);
	}
	res = t23;
	return res;
}

/// `cache_hash`.
#[inline(never)]
pub(super) unsafe fn i35994010f9e71581(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8], x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t0 = splat(x4);
		let t1 = clt_r(t0, x1);
		let t2 = and_r(t1, live);
		if !(any(&t2)) { break; }
		let t3 = add64(x2, splat64((((x4) as u64)).wrapping_mul(4u64)));
		let t4 = lda_u32(t3, live);
		let t5: [uint32x4_t; 8] = lo(t4);
		let t6 = shl64(cat_w(t5, [Z; 8]), (((((16u32).wrapping_mul(x4)) as u64)) as u32));
		x3 = orr_r(x3, t6);
		let t7 = x4;
		x4 = (x4).wrapping_add(1u32);
	}
	let t8: [uint32x4_t; 8] = lo(x1);
	let t9 = shl64(cat_w(t8, [Z; 8]), ((40u64) as u32));
	let t10: [uint32x4_t; 8] = lo(x0);
	let t11 = eor_r(cat_w(t10, [Z; 8]), t9);
	x5 = mul64(t11, splat64(11400714819323198485u64));
	let t12 = mul64(x3, splat64(14029467366897019727u64));
	x5 = eor_r(x5, t12);
	let t13 = shr64(x5, ((29u64) as u32));
	x5 = eor_r(x5, t13);
	let t14 = shr64(x5, ((32u64) as u32));
	res = lo(t14);
	return res;
}

/// `phase_segments`.
#[inline(never)]
pub(super) unsafe fn i35e9333c92df70f2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) {
	let [mut x3, mut x4, mut x5] = [[Z; 8]; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32((x1b).wrapping_add((16u64) as usize) as *const u8, t3, 64);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32((x1b).wrapping_add((20u64) as usize) as *const u8, t5, 64);
	let t7 = splat(12u32);
	x3 = i2f55bcabb67d7702(l, lid0, live, t2, t7, t4, t6);
	let t8 = [Z; 8];
	let t9 = cgt_r(x2, t8);
	let t10 = and_r(live, t9);
	let mut t11: [uint32x4_t; 8] = t9;
	if any(&t10) {
		let t12 = ix_on(t10, t0);
		let t13 = ld_u64(x1b as *const u8, t12, 64);
		let t14 = splat(1u32);
		let t15 = sub_r(x2, t14);
		let t16 = splat(4u32);
		let t17 = mul_r(t16, t15);
		let t18 = add_r(x3, t17);
		let t19: [uint32x4_t; 8] = lo(t18);
		let t20 = add64(t13, cat_w(t19, [Z; 8]));
		let t21 = lda_u32(t20, t10);
		let t22 = ix_on(t10, t0);
		let t23 = ld_u64(x1b as *const u8, t22, 64);
		let t24 = mul_r(t16, x2);
		let t25 = add_r(x3, t24);
		let t26: [uint32x4_t; 8] = lo(t25);
		let t27 = add64(t23, cat_w(t26, [Z; 8]));
		let t28 = lda_u32(t27, t10);
		let t29 = ie0e0b3fcceee0517(l, lid0, t10, x0b, x0i, t21, t28);
		let t30 = splat(((0i32) as u32));
		let t31 = ceq_r(t29, t30);
		t11 = bsl_r(t10, t31, t11);
	}
	let t32 = and_r(live, t11);
	if any(&t32) {
		let t33 = ix_on(t32, t0);
		let t34 = ld_u64(x1b as *const u8, t33, 64);
		let t35 = ix_on(t32, t0);
		let t36 = ld_u32((x1b).wrapping_add((24u64) as usize) as *const u8, t35, 64);
		let t37 = splat(4u32);
		let t38 = mul_r(t37, x2);
		let t39 = add_r(t36, t38);
		let t40: [uint32x4_t; 8] = lo(t39);
		let t41 = add64(t34, cat_w(t40, [Z; 8]));
		let t42 = splat(((0i32) as u32));
		sta_u32(t41, t32, t42);
		live = bic_r(live, t32);
	}
	if any(&live) {
		let t43 = splat(((0i32) as u32));
		x4 = t43;
		x5 = x2;
		let mut t44 = live;
		loop {
			// Lanes part: each its own rounds.
			let t45 = iota(x0i);
			let t46 = ix_on(t44, t45);
			let t47 = ld_u32((x0b).wrapping_add((36u64) as usize) as *const u8, t46, 40);
			let t48 = clt_r(x5, t47);
			let t49 = and_r(t44, t48);
			let mut t50: [uint32x4_t; 8] = t48;
			if any(&t49) {
				let t51 = ceq_r(x5, x2);
				let t52 = bic_r(t49, t51);
				let mut t53: [uint32x4_t; 8] = t51;
				if any(&t52) {
					let t54 = ix_on(t52, t0);
					let t55 = ld_u64(x1b as *const u8, t54, 64);
					let t56 = splat(4u32);
					let t57 = mul_r(t56, x5);
					let t58 = add_r(x3, t57);
					let t59: [uint32x4_t; 8] = lo(t58);
					let t60 = add64(t55, cat_w(t59, [Z; 8]));
					let t61 = lda_u32(t60, t52);
					let t62 = ix_on(t52, t0);
					let t63 = ld_u64(x1b as *const u8, t62, 64);
					let t64 = mul_r(t56, x2);
					let t65 = add_r(x3, t64);
					let t66: [uint32x4_t; 8] = lo(t65);
					let t67 = add64(t63, cat_w(t66, [Z; 8]));
					let t68 = lda_u32(t67, t52);
					let t69 = ie0e0b3fcceee0517(l, lid0, t52, x0b, x0i, t61, t68);
					let t70 = ceq_r(t69, t43);
					t53 = bsl_r(t52, t70, t53);
				}
				t50 = bsl_r(t49, t53, t50);
			}
			t44 = and_r(t44, t50);
			if !(any(&t44)) { break; }
			let t71 = ix_on(t44, t0);
			let t72 = ld_u64(x1b as *const u8, t71, 64);
			let t73 = splat(4u32);
			let t74 = mul_r(t73, x5);
			let t75 = add_r(x3, t74);
			let t76: [uint32x4_t; 8] = lo(t75);
			let t77 = add64(t72, cat_w(t76, [Z; 8]));
			let t78 = lda_u32(t77, t44);
			let t79 = i9568fa24454a48a7(l, lid0, t44, x0b, x0i, t78);
			let t80 = add_r(x4, t79);
			x4 = bsl_r(t44, t80, x4);
			let t81 = and_r(t44, live);
			let t82 = splat(1u32);
			let t83 = add_r(x5, t82);
			let t84 = x5;
			x5 = t83;
		}
		let t85 = splat(((-1i32) as u32));
		let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t85[r])));
		let t87 = splat(((1i32) as u32));
		let t88: [uint32x4_t; 8] = core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t87[r])));
		let t89 = orr_r(t86, t88);
		let t90 = and_r(live, t89);
		if any(&t90) {
			i271033618fbe2cdf(l, lid0, t90, x1b, x1i, 1u32);
		}
		let t91 = splat(((-1i32) as u32));
		let t92: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t91[r])));
		let mut t93 = [Z; 8];
		let t94 = and_r(live, t92);
		let t95 = bic_r(live, t92);
		{
			let t96 = splat(((-1i32) as u32));
			t93 = bsl_r(t94, t96, t93);
		}
		{
			let t97: [uint32x4_t; 8] = core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t87[r])));
			let mut t98 = [Z; 8];
			let t99 = and_r(t95, t97);
			let t100 = bic_r(t95, t97);
			{
				t98 = bsl_r(t99, t87, t98);
			}
			{
				t98 = bsl_r(t100, x4, t98);
			}
			t93 = bsl_r(t95, t98, t93);
		}
		let t101 = ix_on(live, t0);
		let t102 = ld_u64(x1b as *const u8, t101, 64);
		let t103 = ix_on(live, t0);
		let t104 = ld_u32((x1b).wrapping_add((24u64) as usize) as *const u8, t103, 64);
		let t105 = splat(4u32);
		let t106 = mul_r(t105, x2);
		let t107 = add_r(t104, t106);
		let t108: [uint32x4_t; 8] = lo(t107);
		let t109 = add64(t102, cat_w(t108, [Z; 8]));
		sta_u32(t109, live, t93);
	}
}

/// `clif_f16_parent_step`.
#[inline(never)]
pub(super) unsafe fn i36353e2330ddaa7d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x3, mut x5, mut x6] = [[Z; 8]; 3];
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = [Z; 8];
	let t1 = ceq_r(x2, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat64(4294967295u64);
		res = bsl_w(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = splat(1u32);
		x3 = sub_r(x2, t4);
		x4 = i2bdece6ee0a799c1(l, lid0, live, x0, x1, x3);
		let t5 = and_r(lo(x4), t4);
		let t6 = eq64(cat_w(t5, [Z; 8]), splat64(0u64));
		let t7 = and_r(live, t6);
		{
			let t8 = cat_w(lo(x3), [Z; 8]);
			res = bsl_w(t7, t8, res);
			live = bic_r(live, t7);
		}
		if any(&live) {
			let t9 = shr64(x4, ((2u64) as u32));
			x5 = lo(t9);
			let t10 = sub_r(x5, t4);
			let t11 = cge_r(t10, x2);
			let t12 = and_r(live, t11);
			{
				let t13 = splat64(4294967295u64);
				res = bsl_w(t12, t13, res);
				live = bic_r(live, t12);
			}
			if any(&live) {
				x6 = sub_r(x2, x5);
				let t14 = splat(2u32);
				let t15 = and_r(lo(x4), t14);
				let t16 = ne64(cat_w(t15, [Z; 8]), splat64(0u64));
				let t17 = and_r(live, t16);
				{
					let t18 = cat_w(lo(x6), [Z; 8]);
					res = bsl_w(t17, t18, res);
					live = bic_r(live, t17);
				}
				if any(&live) {
					let t19 = ceq_r(x6, t0);
					let t20 = and_r(live, t19);
					{
						let t21 = splat64(4294967295u64);
						res = bsl_w(t20, t21, res);
						live = bic_r(live, t20);
					}
					if any(&live) {
						let t22: u64 = (1u64).wrapping_shl((32u64) as u32);
						let t23 = splat((t22) as u32);
						let t24 = splat(((t22) >> 32) as u32);
						let t25 = orr_r(t23, x6);
						let t26 = cat_w(t25, lo(t24));
						res = bsl_w(live, t26, res);
						live = bic_r(live, live);
					}
				}
			}
		}
	}
	res
}

/// `consolidate_count_items_n`.
#[inline(never)]
pub(super) unsafe fn i363862d90d8d9b1e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let [mut x7_12, mut x6_36] = [[Z; 8]; 2];
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((x1) as usize as u64));
	let t1 = splat64(((x2) as usize as u64));
	let t2 = ib8fc55fb9ed5af71(l, lid0, live, arg0, t0, t1, ((1i32) != 0));
	let t3 = iota(0u32);
	let t4 = ix_on(live, t3);
	x6_36 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(36) as *const u8, t4, 40);
	let t5 = splat64(((arg0) as usize as u64));
	let t6 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t7 = i335cdf2d5e145d93(l, lid0, live, t5, t6);
	let t8 = i07cae3d296f5f096(l, lid0, live, t7, x6_36);
	let t9 = ix_on(live, t3);
	x7_12 = ld_u32((t8.as_ptr() as *const u8).wrapping_add(12) as *const u8, t9, 64);
	let t10 = splat64(((arg0) as usize as u64));
	let t11 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t10, t11);
	let t12 = addrs_w(x8, live);
	res = x7_12;
	return res;
}

/// `semi_group`.
#[inline(never)]
pub(super) unsafe fn i370ca0b5ea7edfff(l: &Launch, lid0: u32, arg0: *const u8, arg2: *const u8, x2: bool, x3: [uint32x4_t; 16], x4: [uint32x4_t; 16], x5: [uint32x4_t; 16], x6: u32, x7: u32, arg8: *const u8, arg8_x9: *const u8) {
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: bool = false;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x19: u32 = 0;
	let mut x22: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x13, mut x17, mut x18, mut x20, mut x21, mut x23, mut x24, mut x25, mut x27, mut x30, mut x31, mut x32, mut x35, mut x36, mut x37, mut x43, mut x44, mut x45, mut x38_0, mut x39_0, mut x46_0, mut x47_0, mut x48_0, mut x38_4, mut x39_4, mut x46_4, mut x47_4, mut x48_4] = [[Z; 8]; 28];
	let [mut x26, mut x42] = [[Z; 16]; 2];
	let mut live = splat(u32::MAX);
	let t0 = ib9306cf2fa62a21e(l, lid0, splat(u32::MAX), arg2);
	let t1 = i0572970afe3f5df6(l, lid0, splat(u32::MAX), arg2);
	let mut t2: bool = (((t0.as_ptr().wrapping_add(4u64 as usize) as *const u32).read_unaligned()) != (4294967295u32));
	if t2 {
		let mut t3: bool = !(x2);
		if !t3 {
			t3 = (((t1.as_ptr().wrapping_add(4u64 as usize) as *const u32).read_unaligned()) != (4294967295u32));
		}
		t2 = t3;
	}
	x12 = t2;
	let t4 = ne64(x5, splat64(0u64));
	let t5 = splat(if (((t1.as_ptr().wrapping_add(4u64 as usize) as *const u32).read_unaligned()) != (4294967295u32)) { u32::MAX } else { 0 });
	x13 = and_r(t4, t5);
	let t6 = i3a27f8f2f7e794a1(l, lid0, arg0, t0.as_ptr());
	let t7 = i3a27f8f2f7e794a1(l, lid0, arg0, t1.as_ptr());
	let t8: u32;
	if x12 {
		let t9 = iota(0u32);
		let t10 = ld_u32(((t6.as_ptr() as *const u8)).wrapping_add((16u64) as usize) as *const u8, t9, 24);
		let t11 = words8(t10);
		t8 = { let j = 0usize; t11[j] };
	} else {
		t8 = 0u32;
	}
	x16 = t8;
	let mut t12 = splat(if x2 { u32::MAX } else { 0 });
	if (x2) {
		let mut t13 = splat(if x12 { u32::MAX } else { 0 });
		if (x12) {
			let t14 = iota(0u32);
			let t15 = ld_u8(((t6.as_ptr() as *const u8)).wrapping_add((20u64) as usize) as *const u8, t14, 24);
			t13 = core::array::from_fn(|r| vceqzq_u32(t15[r]));
		}
		t12 = orr_r(x13, t13);
	}
	let mut t16 = [Z; 8];
	let t17 = mvn_r(t12);
	if any(&t12) {
		let t18 = iota(0u32);
		let t19 = ix_on(t12, t18);
		let t20 = ld_u32(((t7.as_ptr() as *const u8)).wrapping_add((16u64) as usize) as *const u8, t19, 24);
		t16 = bsl_r(t12, t20, t16);
	}
	{
		let t21 = [Z; 8];
		t16 = bsl_r(t17, t21, t16);
	}
	x17 = t16;
	let mut t22: bool = x12;
	if t22 {
		t22 = x2;
	}
	let mut t23 = splat(if t22 { u32::MAX } else { 0 });
	if (t22) {
		let t24 = iota(0u32);
		let t25 = ld_u8(((t6.as_ptr() as *const u8)).wrapping_add((20u64) as usize) as *const u8, t24, 24);
		t23 = core::array::from_fn(|r| vceqzq_u32(t25[r]));
	}
	x18 = t23;
	x19 = (((arg2.wrapping_add(52u64 as usize) as *const i32).read_unaligned()) as u32);
	let t26 = [Z; 8];
	x20 = t26;
	x21 = t26;
	x22 = x6;
	loop {
		// Full rounds: every lane goes on.
		let t27 = iota(x22);
		let t28 = splat(x16);
		let t29 = clt_r(t27, t28);
		if !all(&t29) { break; }
		x24 = i50e1df2c3c3b523b(l, lid0, splat(u32::MAX), arg0, (t6.as_ptr() as *const u8), 0u32, t27);
		let t30 = splat(4294967295u32);
		let t31 = cne_r(x24, t30);
		let mut t32: [uint32x4_t; 8] = t31;
		if any(&t31) {
			let t33 = i1691fc4576bb4136(l, lid0, t31, arg0, arg2, x2, x24, &mut x23);
			let t34 = splat(((0i32) as u32));
			let t35 = cne_r(t33, t34);
			t32 = bsl_r(t31, t35, t32);
		}
		let mut t36 = [Z; 8];
		let t37 = mvn_r(t32);
		{
			let t38 = splat(1u32);
			t36 = bsl_r(t32, t38, t36);
		}
		{
			t36 = bsl_r(t37, t26, t36);
		}
		x20 = add_r(x20, t36);
		x22 = x22.wrapping_add(x7);
	}
	let mut t39 = live;
	loop {
		// Lanes part: each its own rounds.
		let t40 = iota(x22);
		let t41 = splat(x16);
		let t42 = clt_r(t40, t41);
		t39 = and_r(t39, t42);
		if !(any(&t39)) { break; }
		x24 = i50e1df2c3c3b523b(l, lid0, t39, arg0, (t6.as_ptr() as *const u8), 0u32, t40);
		let t43 = splat(4294967295u32);
		let t44 = cne_r(x24, t43);
		let t45 = and_r(t39, t44);
		let mut t46: [uint32x4_t; 8] = t44;
		if any(&t45) {
			let t47 = i1691fc4576bb4136(l, lid0, t45, arg0, arg2, x2, x24, &mut x23);
			let t48 = splat(((0i32) as u32));
			let t49 = cne_r(t47, t48);
			t46 = bsl_r(t45, t49, t46);
		}
		let mut t50 = [Z; 8];
		let t51 = and_r(t39, t46);
		let t52 = bic_r(t39, t46);
		{
			let t53 = splat(1u32);
			t50 = bsl_r(t51, t53, t50);
		}
		{
			t50 = bsl_r(t52, t26, t50);
		}
		let t54 = add_r(x20, t50);
		x20 = bsl_r(t39, t54, x20);
		let t55 = and_r(t39, live);
		x22 = x22.wrapping_add(x7);
	}
	let t56 = iota(x6);
	x25 = t56;
	let mut t57 = live;
	loop {
		// Lanes part: each its own rounds.
		let t58 = clt_r(x25, x17);
		t57 = and_r(t57, t58);
		if !(any(&t57)) { break; }
		let mut t59 = [Z; 8];
		let t60 = (t7.as_ptr() as *const u8);
		let t61 = t1.as_ptr();
		let t62 = (arg2.wrapping_add(44u64 as usize) as *const u32).read_unaligned();
		x27 = i5eb7a63ec04b7690(l, lid0, t57, arg0, t60, 0u32, t61, t62, x25, &mut x26);
		let t63 = splat(((0i32) as u32));
		let t64 = ceq_r(x27, t63);
		let t65 = and_r(t57, t64);
		if any(&t65) {
			t59 = orr_r(t59, t65);
		}
		let t66: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t57[r], live[r]), t59[r]));
		if any(&t66) {
			let mut t67 = [Z; 8];
			let t68 = and_r(t66, x13);
			let t69 = bic_r(t66, x13);
			{
				let t70 = splat(1u32);
				t67 = bsl_r(t68, t70, t67);
			}
			{
				t67 = bsl_r(t69, t26, t67);
			}
			let t71 = add_r(x21, t67);
			x21 = bsl_r(t66, t71, x21);
			let t72 = and_r(x18, t66);
			if any(&t72) {
				let t73 = splat64(0u64);
				let t74 = i48a42912f31eb31c(l, lid0, t66, arg0, t0.as_ptr(), (arg2.wrapping_add(40u64 as usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32u64 as usize) as *const u32).read_unaligned(), x26, t63, ((0u64) as u64 as usize as *const u8), t26, t73, t26, x19);
				let t75 = add_r(x20, t74);
				x20 = bsl_r(t66, t75, x20);
			}
		}
		let t76 = and_r(t57, live);
		let t77 = splat(x7);
		let t78 = add_r(x25, t77);
		x25 = bsl_r(t76, t78, x25);
	}
	if any(&live) {
		let t79 = if51a790d983f2876(l, lid0, live, x20, x6, x7, arg8);
		x20 = splat(t79);
		let t80 = if51a790d983f2876(l, lid0, live, x21, x6, x7, arg8);
		x21 = splat(t80);
		let t81 = ceq_r(t56, t26);
		let t82 = and_r(live, t81);
		{
			let t83: [uint32x4_t; 8];
			if x12 {
				t83 = i453bbed9668886f2(l, lid0, t82, x3, x20);
			} else {
				t83 = splat(4294967295u32);
			}
			let t84 = bits(&t82);
			if t84 != 0 {
			    let j = 31 - t84.leading_zeros() as usize;
			    (arg8_x9.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t83)[j]);
			}
			let mut t85 = [Z; 8];
			let t86 = and_r(t82, x13);
			let t87 = bic_r(t82, x13);
			if any(&t86) {
				let t88 = i453bbed9668886f2(l, lid0, t86, x5, x21);
				t85 = bsl_r(t86, t88, t85);
			}
			{
				let t89 = splat(4294967295u32);
				t85 = bsl_r(t87, t89, t85);
			}
			let t90 = bits(&t82);
			if t90 != 0 {
			    let j = 31 - t90.leading_zeros() as usize;
			    (arg8_x9.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t85)[j]);
			}
		}
		i5fd0095a33e0e8fd(l, lid0, live);
		x28 = (arg8_x9.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		x29 = (arg8_x9.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		x30 = t26;
		x31 = t26;
		x32 = t26;
		x33 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x33) < (x16))) { break; }
			x34 = x6.wrapping_add(x33);
			let t91 = splat(4294967295u32);
			x35 = t91;
			let t92 = iota(x34);
			let t93 = splat(x16);
			let t94 = clt_r(t92, t93);
			let mut t95 = [Z; 8];
			let t96 = and_r(live, t94);
			let t97 = bic_r(live, t94);
			if any(&t96) {
				let t98: [uint32x4_t; 8];
				let t99 = bits(&t96);
				if t99.count_ones() <= 2 {
					let mut t100 = [0u32; 32];
					let mut t101 = t99;
					while t101 != 0 {
						let j = t101.trailing_zeros() as usize;
						t101 &= t101 - 1;
						let t102: *const u8 = ((t6.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24));
						let t103 = splat((x34).wrapping_add(j as u32));
						let t104 = iac27543c6cb74c3c(l, lid0, splat(u32::MAX), arg0, t102, t103);
						t100[j] = vgetq_lane_u32::<0>(t104[0]);
					}
					t98 = regs8(t100);
				} else {
					t98 = i50e1df2c3c3b523b(l, lid0, t96, arg0, (t6.as_ptr() as *const u8), 0u32, t92);
				}
				t95 = bsl_r(t96, t98, t95);
			}
			{
				t95 = bsl_r(t97, t91, t95);
			}
			x36 = t95;
			let t105 = cne_r(x36, t91);
			let mut t106 = [Z; 8];
			let t107 = and_r(live, t105);
			let t108 = bic_r(live, t105);
			if any(&t107) {
				let t109 = i1691fc4576bb4136(l, lid0, t107, arg0, arg2, x2, x36, &mut x35);
				t106 = bsl_r(t107, t109, t106);
			}
			{
				let t110 = splat(((0i32) as u32));
				t106 = bsl_r(t108, t110, t106);
			}
			x37 = t106;
			let t111 = splat(((0i32) as u32));
			let t112 = cne_r(x37, t111);
			let mut t113 = [Z; 8];
			let t114 = and_r(live, t112);
			let t115 = bic_r(live, t112);
			{
				let t116 = splat(1u32);
				t113 = bsl_r(t114, t116, t113);
			}
			{
				t113 = bsl_r(t115, t26, t113);
			}
			let t117 = i151243135d8fd7aa(l, lid0, live, t113, x6, x7, arg8);
			let t118 = iota(0u32);
			let t119 = ix_on(live, t118);
			x38_0 = ld_u32((t117.as_ptr() as *const u8) as *const u8, t119, 8);
			let t120 = ix_on(live, t118);
			x38_4 = ld_u32((t117.as_ptr() as *const u8).wrapping_add(4) as *const u8, t120, 8);
			let t121 = cne_r(x37, t111);
			let t122 = splat(x19);
			let t123 = ceq_r(x37, t122);
			let t124 = and_r(t121, t123);
			let mut t125 = [Z; 8];
			let t126 = and_r(live, t124);
			let t127 = bic_r(live, t124);
			{
				let t128 = splat(1u32);
				t125 = bsl_r(t126, t128, t125);
			}
			{
				t125 = bsl_r(t127, t26, t125);
			}
			let t129 = i151243135d8fd7aa(l, lid0, live, t125, x6, x7, arg8);
			let t130 = ix_on(live, t118);
			x39_0 = ld_u32((t129.as_ptr() as *const u8) as *const u8, t130, 8);
			let t131 = ix_on(live, t118);
			x39_4 = ld_u32((t129.as_ptr() as *const u8).wrapping_add(4) as *const u8, t131, 8);
			let t132 = cne_r(x37, t111);
			let t133 = splat(if ((x28) != (4294967295u32)) { u32::MAX } else { 0 });
			let t134 = and_r(t132, t133);
			let t135 = and_r(live, t134);
			if any(&t135) {
				x40 = 0u32;
				loop {
					// Rounds of one condition: every lane goes on.
					if !(((x40) < ((arg2.wrapping_add(32u64 as usize) as *const u32).read_unaligned()))) { break; }
					let t136 = splat(x28);
					let t137 = add_r(t136, x30);
					let t138 = add_r(t137, x38_0);
					let t139 = splat64(((arg0) as usize as u64));
					let t140 = splat(x40);
					let t141 = iadfe0aefcc66f2ec(l, lid0, t135, t139, x35, x36, t140);
					i7849c5cca2f2af3c(l, lid0, t135, x3, t138, x40, t141);
					let t142 = x40;
					x40 = (x40).wrapping_add(1u32);
				}
				let t143 = splat(x28);
				let t144 = add_r(t143, x30);
				let t145 = add_r(t144, x38_0);
				i8354c0011105e940(l, lid0, t135, x3, t145, x37);
			}
			let t146 = cne_r(x37, t111);
			let t147 = splat(x19);
			let t148 = ceq_r(x37, t147);
			let t149 = and_r(t146, t148);
			let t150 = and_r(live, t149);
			if any(&t150) {
				let t151 = add_r(x31, x39_0);
				let t152 = splat64(((arg0) as usize as u64));
				let t153 = splat((arg2.wrapping_add(40u64 as usize) as *const u32).read_unaligned());
				let t154 = iadfe0aefcc66f2ec(l, lid0, t150, t152, x35, x36, t153);
				i570362f56da570fd(l, lid0, t150, x4, t151, t154);
			}
			x30 = add_r(x30, x38_4);
			x31 = add_r(x31, x39_4);
			x33 = (x33).wrapping_add(x7);
		}
		x41 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t155 = splat(x41);
			let t156 = clt_r(t155, x17);
			let t157 = and_r(t156, live);
			if !(any(&t157)) { break; }
			x42 = splat64(((0i64) as u64));
			let t158 = iota(x6.wrapping_add(x41));
			let t159 = (t7.as_ptr() as *const u8);
			let t160 = t1.as_ptr();
			let t161 = (arg2.wrapping_add(44u64 as usize) as *const u32).read_unaligned();
			x43 = i5eb7a63ec04b7690(l, lid0, live, arg0, t159, 0u32, t160, t161, t158, &mut x42);
			let t162 = splat(((1i32) as u32));
			let t163 = ceq_r(x43, t162);
			let t164: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t163[r]));
			let t165 = splat(if (((arg2.wrapping_add(48u64 as usize) as *const u32).read_unaligned()) != (0u32)) { 1 } else { 0 });
			let t166 = cne_r(t164, t165);
			let mut t167 = [Z; 8];
			let t168 = and_r(live, t166);
			let t169 = bic_r(live, t166);
			{
				t167 = bsl_r(t168, t162, t167);
			}
			{
				let t170 = splat(((-1i32) as u32));
				t167 = bsl_r(t169, t170, t167);
			}
			x44 = t167;
			let t171 = splat(((0i32) as u32));
			let t172 = cne_r(x43, t171);
			let t173 = and_r(x18, t172);
			let mut t174 = [Z; 8];
			let t175 = and_r(live, t173);
			let t176 = bic_r(live, t173);
			if any(&t175) {
				let t177 = splat64(0u64);
				let t178 = i06763ff1aa8f8033(l, lid0, t175, arg0, t0.as_ptr(), (arg2.wrapping_add(40u64 as usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32u64 as usize) as *const u32).read_unaligned(), x42, x44, ((0u64) as u64 as usize as *const u8), t26, t177, t26, x19);
				t174 = bsl_r(t175, t178, t174);
			}
			{
				t174 = bsl_r(t176, t26, t174);
			}
			x45 = t174;
			let t179 = cne_r(x43, t171);
			let t180 = and_r(x13, t179);
			let mut t181 = [Z; 8];
			let t182 = and_r(live, t180);
			let t183 = bic_r(live, t180);
			{
				let t184 = splat(1u32);
				t181 = bsl_r(t182, t184, t181);
			}
			{
				t181 = bsl_r(t183, t26, t181);
			}
			let t185 = i151243135d8fd7aa(l, lid0, live, t181, x6, x7, arg8);
			let t186 = iota(0u32);
			let t187 = ix_on(live, t186);
			x46_0 = ld_u32((t185.as_ptr() as *const u8) as *const u8, t187, 8);
			let t188 = ix_on(live, t186);
			x46_4 = ld_u32((t185.as_ptr() as *const u8).wrapping_add(4) as *const u8, t188, 8);
			let t189 = i151243135d8fd7aa(l, lid0, live, x45, x6, x7, arg8);
			let t190 = ix_on(live, t186);
			x47_0 = ld_u32((t189.as_ptr() as *const u8) as *const u8, t190, 8);
			let t191 = ix_on(live, t186);
			x47_4 = ld_u32((t189.as_ptr() as *const u8).wrapping_add(4) as *const u8, t191, 8);
			let t192 = splat(x19);
			let t193 = ceq_r(x44, t192);
			let mut t194 = [Z; 8];
			let t195 = and_r(live, t193);
			let t196 = bic_r(live, t193);
			{
				t194 = bsl_r(t195, x45, t194);
			}
			{
				t194 = bsl_r(t196, t26, t194);
			}
			let t197 = i151243135d8fd7aa(l, lid0, live, t194, x6, x7, arg8);
			let t198 = ix_on(live, t186);
			x48_0 = ld_u32((t197.as_ptr() as *const u8) as *const u8, t198, 8);
			let t199 = ix_on(live, t186);
			x48_4 = ld_u32((t197.as_ptr() as *const u8).wrapping_add(4) as *const u8, t199, 8);
			let t200 = cne_r(x43, t171);
			let t201 = and_r(x13, t200);
			let t202 = splat(if ((x29) != (4294967295u32)) { u32::MAX } else { 0 });
			let t203 = and_r(t201, t202);
			let t204 = and_r(live, t203);
			{
				let t205 = splat(x29);
				let t206 = add_r(t205, x32);
				let t207 = add_r(t206, x46_0);
				i7849c5cca2f2af3c(l, lid0, t204, x5, t207, 0u32, x42);
				let t208 = splat(x29);
				let t209 = add_r(t208, x32);
				let t210 = add_r(t209, x46_0);
				i8354c0011105e940(l, lid0, t204, x5, t210, x43);
			}
			let t211 = cne_r(x45, t26);
			let t212 = and_r(live, t211);
			if any(&t212) {
				let t213: *const u8;
				if ((x28) != (4294967295u32)) {
					let t214 = (bits(&t212).trailing_zeros() as usize).min(31);
					let t215 = words16(x3);
					t213 = { let j = t214; (((t215[32 + j] as u64) << 32 | t215[j] as u64) as usize as *const u8) };
				} else {
					t213 = ((0u64) as u64 as usize as *const u8);
				}
				let t216 = splat(x28);
				let t217 = add_r(t216, x30);
				let t218 = add_r(t217, x47_0);
				let t219 = add_r(x31, x48_0);
				let t220 = i06763ff1aa8f8033(l, lid0, t212, arg0, t0.as_ptr(), (arg2.wrapping_add(40u64 as usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32u64 as usize) as *const u32).read_unaligned(), x42, x44, t213, t218, x4, t219, x19);
			}
			x32 = add_r(x32, x46_4);
			x30 = add_r(x30, x47_4);
			x31 = add_r(x31, x48_4);
			x41 = (x41).wrapping_add(x7);
		}
		ib94e29d335e87dd6(l, lid0, live);
		let t221 = ceq_r(t56, t26);
		let t222 = and_r(live, t221);
		{
			let t223 = icfad14f70f956f27(l, lid0, t222, x4, x31);
		}
	}
}

/// `intern_scan_items_n`.
#[inline(always)]
pub(super) unsafe fn i372386069404e716(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `merge_open_items_inner`.
#[inline(never)]
pub(super) unsafe fn i37f59b2c9e31e064(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
	let mut live = splat(u32::MAX);
	if false {
		x7 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
			x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			let mut t0 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
			if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
				let t1 = splat64(((x9) as usize as u64));
				let t2 = i1a84ecdfbff114bd(l, lid0, splat(u32::MAX), t1);
				t0 = mvn_r(t2);
			}
			x10 = t0;
			if any(&x10) {
				(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
			}
			let mut t3 = [Z; 8];
			let t4 = mvn_r(x10);
			if any(&x10) {
				let t5: [uint32x4_t; 8];
				let t6 = bits(&x10);
				if t6.count_ones() <= 2 {
					let mut t7 = [0u32; 32];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t10: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t11: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t12: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t13 = id73eaf83dc76e5ab(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = t13;
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t18 = id73eaf83dc76e5ab(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
					t5 = splat(t18);
				}
				t3 = bsl_r(x10, t5, t3);
			}
			{
				let t19 = [Z; 8];
				t3 = bsl_r(t4, t19, t3);
			}
			ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t3);
			let t20 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		icbae370a857e0639(l, lid0, splat(u32::MAX), arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t21 = iota(gid0);
		let t22 = [Z; 8];
		let t23 = cne_r(t21, t22);
		let t24 = and_r(live, t23);
		{
			live = bic_r(live, t24);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t25 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t26 = splat64(((x9) as usize as u64));
					let t27 = i1a84ecdfbff114bd(l, lid0, live, t26);
					t25 = mvn_r(t27);
				}
				x10 = t25;
				let t28 = and_r(x10, live);
				if any(&t28) {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let mut t29 = [Z; 8];
				let t30 = and_r(live, x10);
				let t31 = bic_r(live, x10);
				if any(&t30) {
					let t32: [uint32x4_t; 8];
					let t33 = bits(&t30);
					if t33.count_ones() <= 2 {
						let mut t34 = [0u32; 32];
						let mut t35 = t33;
						while t35 != 0 {
							let j = t35.trailing_zeros() as usize;
							t35 &= t35 - 1;
							let t36: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t37: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t38: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t39: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t40 = id73eaf83dc76e5ab(l, lid0, splat(u32::MAX), arg0, t36, t37, x3, t38, t39);
							t34[j] = t40;
						}
						t32 = regs8(t34);
					} else {
						let t41: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t42: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t43: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t44: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t45 = id73eaf83dc76e5ab(l, lid0, t30, arg0, t41, t42, x3, t43, t44);
						t32 = splat(t45);
					}
					t29 = bsl_r(t30, t32, t29);
				}
				{
					t29 = bsl_r(t31, t22, t29);
				}
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t29);
				let t46 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			icbae370a857e0639(l, lid0, live, arg5, x3);
		}
	}
}

/// `rel_start`.
#[inline(always)]
pub(super) unsafe fn i37fe9192d745a96a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(8u64));
	res = lda_u32(t0, live);
	return res;
}

/// `digest_before`.
#[inline(never)]
pub(super) unsafe fn i386a19db01338b27(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x3 = i8f5c2dc3a8947b95(l, lid0, live, x0b, x0i);
	let t0 = ceq_r(x2, x3);
	let t1 = and_r(live, t0);
	if any(&t1) {
		let t2 = iota(x1i);
		let t3 = ix_on(t1, t2);
		let t4 = ld_u64(x1b as *const u8, t3, 40);
		let t5 = ix_on(t1, t2);
		let t6 = ld_u32((x1b).wrapping_add((12u64) as usize) as *const u8, t5, 40);
		let t7 = splat(64u32);
		let t8 = add_r(x3, t7);
		let t9 = splat(1u32);
		let t10 = sub_r(t8, t9);
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t10[r], vdupq_n_s32(-6)));
		let t12 = splat(8u32);
		let t13 = mul_r(t12, t11);
		let t14 = add_r(t6, t13);
		let t15: [uint32x4_t; 8] = lo(t14);
		let t16 = add64(t4, cat_w(t15, [Z; 8]));
		let t17 = lda_u64(t16, t1);
		res = bsl_w(t1, t17, res);
		live = bic_r(live, t1);
	}
	if any(&live) {
		let t18 = iota(x1i);
		let t19 = ix_on(live, t18);
		let t20 = ld_u64(x1b as *const u8, t19, 40);
		let t21 = ix_on(live, t18);
		let t22 = ld_u32((x1b).wrapping_add((12u64) as usize) as *const u8, t21, 40);
		let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x2[r], vdupq_n_s32(-6)));
		let t24 = splat(8u32);
		let t25 = mul_r(t24, t23);
		let t26 = add_r(t22, t25);
		let t27: [uint32x4_t; 8] = lo(t26);
		let t28 = add64(t20, cat_w(t27, [Z; 8]));
		let t29 = lda_u64(t28, live);
		let t30 = ix_on(live, t18);
		let t31 = ld_u64(x1b as *const u8, t30, 40);
		let t32 = ix_on(live, t18);
		let t33 = ld_u32((x1b).wrapping_add((8u64) as usize) as *const u8, t32, 40);
		let t34 = mul_r(t24, x2);
		let t35 = add_r(t33, t34);
		let t36: [uint32x4_t; 8] = lo(t35);
		let t37 = add64(t31, cat_w(t36, [Z; 8]));
		let t38 = lda_u64(t37, live);
		let t39 = add64(t29, t38);
		res = bsl_w(live, t39, res);
		live = bic_r(live, live);
	}
	res
}

/// `sk_bucket`.
#[inline(always)]
pub(super) unsafe fn i38d9e425a9a89bac(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = shr64(x0, ((8u64) as u32));
	let t1 = splat(255u32);
	res = and_r(lo(t0), t1);
	return res;
}

/// `k0_total`.
#[inline(never)]
pub(super) unsafe fn i394eac75ede6698c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = mul_r(t0, x1);
	let t2 = splat(400u32);
	let t3 = add_r(t2, t1);
	let t4: [uint32x4_t; 8] = lo(t3);
	let t5 = add64(x0, cat_w(t4, [Z; 8]));
	res = lda_u32(t5, live);
	return res;
}

/// `clif_rel_key_mix`.
#[inline(never)]
pub(super) unsafe fn i3a185f5d84a3618b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64, x2: [uint32x4_t; 16], x3: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut x4: u64 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10] = [[Z; 16]; 6];
	let mut live = k;
	let mut res = [Z; 16];
	x4 = 0u64;
	let t0 = splat64(0u64);
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = eor_r(x5, x6);
	x8 = mul64(x7, splat64(11400714819323198485u64));
	x9 = shr64(x8, ((29u64) as u32));
	x10 = eor_r(x8, x9);
	res = x10;
	return res;
}

/// `cands_of`.
#[inline(never)]
pub(super) unsafe fn i3a27f8f2f7e794a1(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8) -> [[u8; 24]; 32] {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4u64 as usize) as *const u32).read_unaligned();
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_21: u8 = 0;
	let mut x2_22: u16 = 0;
	let [mut x3, mut x4, mut x2_16, mut x2_20, mut x5_40] = [[Z; 8]; 5];
	let mut x5_16 = [Z; 16];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	x2_0 = a0;
	x2_4 = a1;
	x2_8 = i5a9509c751126ca6(l, lid0, splat(u32::MAX), arg0, a0);
	x2_12 = i5a9509c751126ca6(l, lid0, splat(u32::MAX), arg0, a1);
	x3 = splat(a1);
	x4 = [Z; 8];
	loop {
		// Rounds of one condition: every lane goes on.
		let t0 = splat(4294967295u32);
		let t1 = cne_r(x3, t0);
		let t2 = splat(a0);
		let t3 = cne_r(x3, t2);
		let t4 = and_r(t1, t3);
		if !(any(&t4)) { break; }
		let t5 = splat64(((arg0) as usize as u64));
		let t6 = if8422deec4cd9356(l, lid0, splat(u32::MAX), t5, x3);
		let t7 = iota(0u32);
		x5_16 = ld_u64((t6.as_ptr() as *const u8).wrapping_add(16) as *const u8, t7, 64);
		let t8 = addrs_w(x5_16, splat(u32::MAX));
		x5_40 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(40) as *const u8, t7, 64);
		let t9 = ic9090804ad4f297b(l, lid0, splat(u32::MAX), x5_16);
		let t10 = i37fe9192d745a96a(l, lid0, splat(u32::MAX), x5_16);
		let t11 = sub_r(t9, t10);
		x4 = add_r(x4, t11);
		x3 = x5_40;
	}
	let t12 = splat(a0);
	let t13 = cne_r(x3, t12);
	x2_20 = core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if ((a0) == (4294967295u32)) { u32::MAX } else { 0 }), t13[r]));
	let mut t14 = [Z; 8];
	let t15 = mvn_r(x2_20);
	{
		let t16: u32;
		if ((x2_8) > (x2_12)) {
			t16 = x2_8;
		} else {
			t16 = x2_12;
		}
		let t17 = splat(t16);
		t14 = bsl_r(x2_20, t17, t14);
	}
	{
		let t18 = splat((x2_12).wrapping_sub(x2_8));
		let t19 = add_r(t18, x4);
		t14 = bsl_r(t15, t19, t14);
	}
	x2_16 = t14;
	let mut t20 = [[0u8; 24]; 32];
	let t21 = words8(x2_16);
	let t22 = words8(x2_20);
	for j in 0..32 { (t20[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0); (t20[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4); (t20[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8); (t20[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12); (t20[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t21[j]); (t20[j].as_mut_ptr().add(20) as *mut bool).write_unaligned((t22[j] != 0)); (t20[j].as_mut_ptr().add(21) as *mut u8).write_unaligned(x2_21); (t20[j].as_mut_ptr().add(22) as *mut u16).write_unaligned(x2_22); }
	for j in 0..32 { { res[j] = (((t20.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `merge_sort_inner`.
#[inline(never)]
pub(super) unsafe fn i3b0056af18e472d0(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let t0 = splat64(((arg1) as usize as u64));
	let mut arg1_w: [uint32x4_t; 16] = t0;
	let t1 = splat64(((arg2) as usize as u64));
	let mut arg2_w: [uint32x4_t; 16] = t1;
	let t2 = splat64(((arg4) as usize as u64));
	let mut arg4_w: [uint32x4_t; 16] = t2;
	let t3 = splat64(((arg5) as usize as u64));
	let mut arg5_w: [uint32x4_t; 16] = t3;
	let mut x10: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x11_16] = [[Z; 8]; 4];
	let [mut x12, mut x11_0] = [[Z; 16]; 2];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t4 = iota(gid0);
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t4[r], vdupq_n_s32(-5)));
	x8 = ib21ad43f25f07742(l, lid0, arg5_w, x3, t5, &mut x7);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x8, t6);
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t8 = splat(a0);
		let t9 = mul_r(x8, t8);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t9[r]));
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t9[r]));
		let t12 = cat_w(t10, t11);
		arg1_w = add64(arg1_w, t12);
		let t13 = addrs_w(arg1_w, live);
		let t14 = splat(a1);
		let t15 = mul_r(x8, t14);
		let t16: [uint32x4_t; 8] = lo(t15);
		arg2_w = add64(arg2_w, cat_w(t16, [Z; 8]));
		let t17 = addrs_w(arg2_w, live);
		let t18 = splat((((107u32) & (!(15u32)))).wrapping_add(192u32));
		let t19 = mul_r(x8, t18);
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t19[r]));
		let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t19[r]));
		let t22 = cat_w(t20, t21);
		arg4_w = add64(arg4_w, t22);
		let t23 = addrs_w(arg4_w, live);
		let t24 = splat((((107u32) & (!(15u32)))).wrapping_add(192u32));
		let t25 = mul_r(x8, t24);
		let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t25[r]));
		let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t25[r]));
		let t28 = cat_w(t26, t27);
		arg5_w = add64(arg5_w, t28);
		let t29 = addrs_w(arg5_w, live);
		let t30 = splat(32u32);
		let t31 = mul_r(x7, t30);
		x9 = sub_r(t4, t31);
		let t32 = add64(arg4_w, splat64(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64)));
		let t33: [usize; 32] = core::array::from_fn(|j| t23[j].wrapping_add((((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64)) as u64 as usize));
		let t34 = ldj_u32(|j| (t33[j] as *const u8) as *const u8);
		let t35 = cge_r(x9, t34);
		let t36 = bic_r(live, t35);
		let mut t37: [uint32x4_t; 8] = t35;
		if any(&t36) {
			let t38 = i1a84ecdfbff114bd(l, lid0, t36, arg5_w);
			t37 = bsl_r(t36, t38, t37);
		}
		let t39 = and_r(live, t37);
		{
			live = bic_r(live, t39);
		}
		if any(&live) {
			let t40 = ie7cf7afd1c6d7b43(l, lid0, live, arg0, arg1_w, arg2_w, ((0i32) != 0));
			let t41 = add64(arg1_w, splat64((1u64).wrapping_mul(4u64)));
			let t42: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((1u64).wrapping_mul(4u64)) as u64 as usize));
			let t43 = ldj_u32(|j| (t42[j] as *const u8) as *const u8);
			let t44 = splat64(((arg0) as usize as u64));
			let t45 = if7427150a26a82ee(l, lid0, live, t44, t43);
			let t46 = iota(0u32);
			let t47 = ix_on(live, t46);
			let t48 = ld_u32(((t40.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t47, 40);
			let t49 = i07cae3d296f5f096(l, lid0, live, t45, t48);
			let t50 = ix_on(live, t46);
			x11_0 = ld_u64((t49.as_ptr() as *const u8) as *const u8, t50, 64);
			let t51 = addrs_w(x11_0, live);
			let t52 = ix_on(live, t46);
			x11_16 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(16) as *const u8, t52, 64);
			let t53 = add64(arg1_w, splat64((1u64).wrapping_mul(4u64)));
			let t54: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((1u64).wrapping_mul(4u64)) as u64 as usize));
			let t55 = ldj_u32(|j| (t54[j] as *const u8) as *const u8);
			let t56 = splat64(((arg0) as usize as u64));
			x12 = if7427150a26a82ee(l, lid0, live, t56, t55);
			let t57 = addrs_w(x12, live);
			let t58 = ix_on(live, t46);
			let t59 = ld_u32(((t40.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t58, 40);
			let t60 = iae34e549879ab026(l, lid0, live, (t40.as_ptr() as *const u8), 0u32, t59, x9);
			let t61 = splat(4u32);
			let t62 = mul_r(t61, t60);
			let t63 = add_r(x11_16, t62);
			let t64: [uint32x4_t; 8] = lo(t63);
			let t65 = add64(x11_0, cat_w(t64, [Z; 8]));
			sta_u32(t65, live, x9);
		}
	}
}

/// `clif_f16_side`.
#[inline(never)]
pub(super) unsafe fn i3b03f44e20957b99(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x16: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x24, mut x25, mut x26] = [[Z; 8]; 18];
	let [mut x17, mut x20, mut x21, mut x22] = [[Z; 16]; 4];
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = (44u32).wrapping_add((4u32).wrapping_mul(x2));
	x4 = i6c6c446851864115(l, lid0, live, x0, &mut (*x1), t0);
	let t1 = (60u32).wrapping_add((4u32).wrapping_mul(x2));
	x5 = i6c6c446851864115(l, lid0, live, x0, &mut (*x1), t1);
	x6 = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	let t2 = splat(4u32);
	let t3 = mul_r(x6, t2);
	let t4 = id8bec8fd8f07f0b1(l, lid0, live, x0, &mut (*x1), x5, t3, 4u32);
	x7 = lo(t4);
	let t5 = mul_r(x6, t2);
	let t6 = add_r(t5, t2);
	let t7 = id8bec8fd8f07f0b1(l, lid0, live, x0, &mut (*x1), x5, t6, 4u32);
	x8 = lo(t7);
	let t8 = i6c6c446851864115(l, lid0, live, x0, &mut (*x1), 4u32);
	let t9 = splat(255u32);
	let t10 = add_r(t8, t9);
	x9 = core::array::from_fn(|r| vshlq_u32(t10[r], vnegq_s32(vdupq_n_s32(((8u32) & 31) as i32))));
	let t11 = mul_r(x6, t2);
	let t12 = sub_r(x9, t11);
	x10 = ic66877c3eb8a5d9c(l, lid0, live, t2, t12);
	let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((8u32) & 31) as i32))));
	let t14 = splat(3u32);
	x11 = and_r(t13, t14);
	let t15 = [Z; 8];
	let t16 = ceq_r(x11, t15);
	let mut t17 = [Z; 8];
	let t18 = and_r(live, t16);
	let t19 = bic_r(live, t16);
	{
		t17 = bsl_r(t18, t15, t17);
	}
	if any(&t19) {
		let t20 = splat(1u32);
		let t21 = sub_r(x11, t20);
		let t22 = splat(2u32);
		let t23 = mul_r(t22, t21);
		let t24 = add_r(x7, t23);
		let t25 = ic66877c3eb8a5d9c(l, lid0, t19, t24, x8);
		let t26 = id8bec8fd8f07f0b1(l, lid0, t19, x0, &mut (*x1), x4, t25, 2u32);
		let t27: [uint32x4_t; 8] = lo(t26);
		t17 = bsl_r(t19, t27, t17);
	}
	x12 = t17;
	let t28 = splat(2u32);
	let t29 = mul_r(t28, x11);
	let t30 = add_r(x7, t29);
	let t31 = ic66877c3eb8a5d9c(l, lid0, live, t30, x8);
	let t32 = id8bec8fd8f07f0b1(l, lid0, live, x0, &mut (*x1), x4, t31, 2u32);
	x13 = lo(t32);
	let t33 = mul_r(t28, x10);
	x14 = add_r(x7, t33);
	x15 = and_r(x3, t9);
	x16 = 9259542123273814144u64;
	let t34: [uint32x4_t; 8] = lo(x15);
	x17 = mul64(cat_w(t34, [Z; 8]), splat64(72340172838076673u64));
	x18 = x12;
	x19 = x12;
	let mut t35 = live;
	loop {
		// Lanes part: each its own rounds.
		let t36 = clt_r(x19, x13);
		t35 = and_r(t35, t36);
		if !(any(&t35)) { break; }
		let t37 = add_r(x14, x19);
		let t38 = ic66877c3eb8a5d9c(l, lid0, t35, t37, x8);
		x20 = id8bec8fd8f07f0b1(l, lid0, t35, x0, &mut (*x1), x4, t38, 8u32);
		let t39 = orr_r(x20, splat64(x16));
		let t40 = and_r(x17, splat64(!(x16)));
		x21 = sub64(t39, t40);
		let t41: [uint32x4_t; 16] = core::array::from_fn(|r| vmvnq_u32(x20[r]));
		let t42 = and_r(t41, x17);
		let t43 = eor_r(x20, x17);
		let t44 = mvn_r(t43);
		let t45 = mvn_r(x21);
		let t46 = and_r(t44, t45);
		let t47 = orr_r(t42, t46);
		x22 = and_r(splat64(x16), t47);
		x23 = sub_r(x13, x19);
		let t48 = splat(8u32);
		let t49 = cge_r(x23, t48);
		let mut t50 = [Z; 16];
		let t51 = and_r(t35, t49);
		let t52 = bic_r(t35, t49);
		{
			t50 = bsl_w(t51, x22, t50);
		}
		{
			let t53 = mul_r(t48, x23);
			let t54: [uint32x4_t; 8] = lo(t53);
			let t55 = shlv64(splat64(1u64), t54);
			let t56 = sub64(t55, splat64(1u64));
			let t57 = and_r(x22, t56);
			t50 = bsl_w(t52, t57, t50);
		}
		let t58 = i83e4c1146d101f9d(l, lid0, t35, t50);
		let t59 = add_r(x18, t58);
		x18 = bsl_r(t35, t59, x18);
		let t60 = and_r(t35, live);
		x19 = add_r(x19, t48);
	}
	x12 = x18;
	let t61 = i6c6c446851864115(l, lid0, live, x0, &mut (*x1), 16u32);
	let t62: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t61[r], vnegq_s32(vdupq_n_s32(((((((4u32).wrapping_mul(x2)).wrapping_add(16u32)) & (31u32))) & 31) as i32))));
	let t63 = splat(15u32);
	x24 = and_r(t62, t63);
	let t64 = splat(1u32);
	let t65 = sub_r(x10, t64);
	let t66 = mul_r(t28, t65);
	let t67 = add_r(x7, t66);
	let t68 = ic66877c3eb8a5d9c(l, lid0, live, t67, x8);
	let t69 = id8bec8fd8f07f0b1(l, lid0, live, x0, &mut (*x1), x4, t68, 2u32);
	x25 = lo(t69);
	let t70 = add_r(x14, x25);
	let t71 = mul_r(x12, x24);
	let t72 = add_r(t70, t71);
	x26 = ic66877c3eb8a5d9c(l, lid0, live, t72, x8);
	let t73 = id8bec8fd8f07f0b1(l, lid0, live, x0, &mut (*x1), x4, x26, 8u32);
	let t74 = i782cd39214e5e9d5(l, lid0, live, x24);
	res = and_r(t73, t74);
	return res;
}

/// `parts_len`.
#[inline(always)]
pub(super) unsafe fn i3c6dc8bcdedbe1e6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(328u64));
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `k0_places`.
#[inline(always)]
pub(super) unsafe fn i3ca098e3b64bf091(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = splat(1u32);
	let t1 = add_r(x0, t0);
	let t2 = splat(4u32);
	let t3 = mul_r(t2, t1);
	let t4 = splat(400u32);
	res = add_r(t4, t3);
	return res;
}

