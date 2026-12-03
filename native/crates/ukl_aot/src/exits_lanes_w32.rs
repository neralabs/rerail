//! `exits_lanes` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust `rs.rs` from its vector tape: do
//! not edit; `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _kernels_rust_is` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w32::*;

/// `ExitsArgs`, as C lays it out.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExitsArgs {
	pub n: u32,
	pub m: u32,
	pub pad1: u32,
	pub pad2: u32,
}
const _: () = assert!(size_of::<ExitsArgs>() == 16 && core::mem::offset_of!(ExitsArgs, n) == 0 && core::mem::offset_of!(ExitsArgs, m) == 4 && core::mem::offset_of!(ExitsArgs, pad1) == 8 && core::mem::offset_of!(ExitsArgs, pad2) == 12);

/// `exits_lanes_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2r3r4r5gis_p(l: &Launch, lid0: u32, k: R<8>, in_: *mut u32, tab: *mut u32, pairs: *mut u32, bytes_: *mut u8, out: *mut u32, args: &ExitsArgs, x7: u32, x8: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = args.n;
    let a1: u32 = args.m;
	let mut x15: u32 = 0;
	let [mut x9, mut x11, mut x12, mut x14, mut x16, mut x13_0, mut x13_4, mut x13_8, mut x13_12, mut x13_16] = [Z8; 10];
	let mut x10 = Z16;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(gid0);
	let t1 = splat(a0);
	let t2 = cge_r(t0, t1);
	let t3 = live & t2;
	{
		live = live & !t3;
	}
	if any(&live) {
		let mut t4: R<8>;
		if all(&live) {
			let t5 = in_.add(gid0 as usize);
			t4 = R([vld1q_u32(t5.add(0)), vld1q_u32(t5.add(4)), vld1q_u32(t5.add(8)), vld1q_u32(t5.add(12)), vld1q_u32(t5.add(16)), vld1q_u32(t5.add(20)), vld1q_u32(t5.add(24)), vld1q_u32(t5.add(28))]);
		} else {
			let t6 = ix_on(live, t0);
			let t7 = in_ as *const u32;
			let mut t8 = Z8;
			let t9 = words8(t6);
			t8 = ldj_u32(|j| t7.add(t9[j] as usize) as *const u8);
			t4 = t8;
		}
		x9 = t4;
		let t10 = b1_r1sl_p(l, lid0, live, tab, a1, x9);
		if ((gid0.wrapping_mul(4u32)) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 {
			let t11 = out.add(gid0.wrapping_mul(4u32) as usize);
			let t12 = 4u32 as usize;
			stj_u32(live, t10, |j| t11.add(j * t12) as *mut u8);
		} else {
			let t13: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t14 = words8(t13);
			stj_u32(live, t10, |j| out.add(t14[j] as usize) as *mut u8);
		}
		let t15: R<8> = R(core::array::from_fn(|r| vmulq_u32(x9[r], vdupq_n_u32(977))));
		let t16: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(x9[r], vdupq_n_u32(977))));
		x10 = cat_w(lo(t15), lo(t16));
		x11 = b2_ssl_p(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u32, x10);
		x12 = b3_r3nl_p(l, lid0, live, bytes_, gid0.wrapping_mul(16u32), 16u32, x10);
		let t17 = splat(100u32);
		let t18 = x11 * t17;
		let t19: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(16u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(16u32))));
		let t20 = x12 - t19;
		let t21 = t18 + t20;
		if ((gid0.wrapping_mul(4u32).wrapping_add(1u32)) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 {
			let t22 = out.add(gid0.wrapping_mul(4u32).wrapping_add(1u32) as usize);
			let t23 = 4u32 as usize;
			stj_u32(live, t21, |j| t22.add(j * t23) as *mut u8);
		} else {
			let t24: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(1u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t25 = words8(t24);
			stj_u32(live, t21, |j| out.add(t25[j] as usize) as *mut u8);
		}
		let t26 = b4_l_p(l, lid0, live, x9);
		let t27 = iota(0u32);
		let t28 = ix_on(live, t27);
		x13_0 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t28, 20);
		let t29 = ix_on(live, t27);
		x13_4 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(4) as *const u8, t29, 20);
		let t30 = ix_on(live, t27);
		x13_8 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(8) as *const u8, t30, 20);
		let t31 = ix_on(live, t27);
		x13_12 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(12) as *const u8, t31, 20);
		let t32 = ix_on(live, t27);
		x13_16 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(16) as *const u8, t32, 20);
		let t33 = x13_4 - x13_0;
		let t34 = splat(2u32);
		let t35 = t34 * t33;
		let t36 = x13_12 + t35;
		let t37 = splat(16u32);
		let t38 = t37 * x13_8;
		let t39 = t36 + t38;
		let t40 = splat(64u32);
		let t41 = t40 * x13_16;
		let t42 = t39 + t41;
		if ((gid0.wrapping_mul(4u32).wrapping_add(2u32)) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 {
			let t43 = out.add(gid0.wrapping_mul(4u32).wrapping_add(2u32) as usize);
			let t44 = 4u32 as usize;
			stj_u32(live, t42, |j| t43.add(j * t44) as *mut u8);
		} else {
			let t45: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(2u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t46 = words8(t45);
			stj_u32(live, t42, |j| out.add(t46[j] as usize) as *mut u8);
		}
		let t47 = iota(x7);
		x14 = t0 - t47;
		x15 = b5_ssil_p(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u32, x7, x9);
		let t48 = t37 * x14;
		let t49 = splat(10u32);
		let t50 = t48 + t49;
		let t51 = b6_r3lil_p(l, lid0, live, bytes_, t50, x7, x9);
		x15 = x15.wrapping_add(t51);
		x16 = splat((-2i32) as u32);
		let t52 = Z8;
		let t53 = ceq_r(t47, t52);
		let t54 = live & t53;
		{
			let t55: R<8>;
			let t56 = bits(&t54);
			let mut t57 = [0u32; 32];
			let mut t58 = t56;
			while t58 != 0 {
				let j = t58.trailing_zeros() as usize;
				t58 &= t58 - 1;
				let t59: *const u8 = (pairs as *const u8).wrapping_add((2u32.wrapping_mul(a1).wrapping_mul(x8) as u64).wrapping_mul(4u64) as usize);
				let t60 = b7_sss_f(l, lid0, t59, a1, 5u32.wrapping_mul(x8).wrapping_add(3u32).checked_rem(a1).unwrap_or(0));
				t57[j] = t60 as u32;
			}
			t55 = regs8(t57);
			x16 = bsl_r(t54, t55, x16);
		}
		let t61 = splat(x15);
		let t62 = x16 + t61;
		if ((gid0.wrapping_mul(4u32).wrapping_add(3u32)) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 {
			let t63 = out.add(gid0.wrapping_mul(4u32).wrapping_add(3u32) as usize);
			let t64 = 4u32 as usize;
			stj_u32(live, t62, |j| t63.add(j * t64) as *mut u8);
		} else {
			let t65: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(3u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t66 = words8(t65);
			stj_u32(live, t62, |j| out.add(t66[j] as usize) as *mut u8);
		}
	}
}

/// `exits_lanes_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2r3r4r5gis_f(l: &Launch, lid0: u32, in_: *mut u32, tab: *mut u32, pairs: *mut u32, bytes_: *mut u8, out: *mut u32, args: &ExitsArgs, x7: u32, x8: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = args.n;
    let a1: u32 = args.m;
	let mut x15: u32 = 0;
	let [mut x9, mut x11, mut x12, mut x14, mut x16, mut x13_0, mut x13_4, mut x13_8, mut x13_12, mut x13_16] = [Z8; 10];
	let mut x10 = Z16;
	let mut live = splat(u32::MAX);
	if ((gid0) as u64 + 31) < ((a0) as u64) {
		let t0 = in_.add(gid0 as usize);
		x9 = R([vld1q_u32(t0.add(0)), vld1q_u32(t0.add(4)), vld1q_u32(t0.add(8)), vld1q_u32(t0.add(12)), vld1q_u32(t0.add(16)), vld1q_u32(t0.add(20)), vld1q_u32(t0.add(24)), vld1q_u32(t0.add(28))]);
		let t1 = b1_r1sl_f(l, lid0, tab, a1, x9);
		if ((gid0.wrapping_mul(4u32)) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 {
			let t2 = out.add(gid0.wrapping_mul(4u32) as usize);
			let t3 = 4u32 as usize;
			stjf_u32(t1, |j| t2.add(j * t3) as *mut u8);
		} else {
			let t4: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t5 = words8(t4);
			stjf_u32(t1, |j| out.add(t5[j] as usize) as *mut u8);
		}
		let t6: R<8> = R(core::array::from_fn(|r| vmulq_u32(x9[r], vdupq_n_u32(977))));
		let t7: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(x9[r], vdupq_n_u32(977))));
		x10 = cat_w(lo(t6), lo(t7));
		x11 = b2_ssl_f(l, lid0, 0u64 as u64 as usize as *const u8, 0u32, x10);
		x12 = b3_r3nl_f(l, lid0, bytes_, gid0.wrapping_mul(16u32), 16u32, x10);
		let t8 = splat(100u32);
		let t9 = x11 * t8;
		let t10: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(16u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(16u32))));
		let t11 = x12 - t10;
		let t12 = t9 + t11;
		if ((gid0.wrapping_mul(4u32).wrapping_add(1u32)) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 {
			let t13 = out.add(gid0.wrapping_mul(4u32).wrapping_add(1u32) as usize);
			let t14 = 4u32 as usize;
			stjf_u32(t12, |j| t13.add(j * t14) as *mut u8);
		} else {
			let t15: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(1u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t16 = words8(t15);
			stjf_u32(t12, |j| out.add(t16[j] as usize) as *mut u8);
		}
		let t17 = b4_l_f(l, lid0, x9);
		let t18 = iota(0u32);
		x13_0 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t18, 20);
		x13_4 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(4) as *const u8, t18, 20);
		x13_8 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(8) as *const u8, t18, 20);
		x13_12 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(12) as *const u8, t18, 20);
		x13_16 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(16) as *const u8, t18, 20);
		let t19 = x13_4 - x13_0;
		let t20 = splat(2u32);
		let t21 = t20 * t19;
		let t22 = x13_12 + t21;
		let t23 = splat(16u32);
		let t24 = t23 * x13_8;
		let t25 = t22 + t24;
		let t26 = splat(64u32);
		let t27 = t26 * x13_16;
		let t28 = t25 + t27;
		if ((gid0.wrapping_mul(4u32).wrapping_add(2u32)) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 {
			let t29 = out.add(gid0.wrapping_mul(4u32).wrapping_add(2u32) as usize);
			let t30 = 4u32 as usize;
			stjf_u32(t28, |j| t29.add(j * t30) as *mut u8);
		} else {
			let t31: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(2u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t32 = words8(t31);
			stjf_u32(t28, |j| out.add(t32[j] as usize) as *mut u8);
		}
		let t33 = iota(gid0);
		let t34 = iota(x7);
		x14 = t33 - t34;
		x15 = b5_ssil_f(l, lid0, 0u64 as u64 as usize as *const u8, 0u32, x7, x9);
		let t35 = t23 * x14;
		let t36 = splat(10u32);
		let t37 = t35 + t36;
		let t38 = b6_r3lil_f(l, lid0, bytes_, t37, x7, x9);
		x15 = x15.wrapping_add(t38);
		x16 = splat((-2i32) as u32);
		if (((x7) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x7) as u64) || ((0u32) as u64) > ((x7) as u64 + 31))) {
		} else {
			// Lanes part: the chunk's lanes on both sides of the bound.
			let t39 = Z8;
			let t40 = ceq_r(t34, t39);
			let t41 = live & t40;
			{
				let t42: R<8>;
				let t43 = bits(&t41);
				let mut t44 = [0u32; 32];
				let mut t45 = t43;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46: *const u8 = (pairs as *const u8).wrapping_add((2u32.wrapping_mul(a1).wrapping_mul(x8) as u64).wrapping_mul(4u64) as usize);
					let t47 = b7_sss_f(l, lid0, t46, a1, 5u32.wrapping_mul(x8).wrapping_add(3u32).checked_rem(a1).unwrap_or(0));
					t44[j] = t47 as u32;
				}
				t42 = regs8(t44);
				x16 = bsl_r(t41, t42, x16);
			}
		}
		let t48 = splat(x15);
		let t49 = x16 + t48;
		if ((gid0.wrapping_mul(4u32).wrapping_add(3u32)) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 {
			let t50 = out.add(gid0.wrapping_mul(4u32).wrapping_add(3u32) as usize);
			let t51 = 4u32 as usize;
			stjf_u32(t49, |j| t50.add(j * t51) as *mut u8);
		} else {
			let t52: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(3u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t53 = words8(t52);
			stjf_u32(t49, |j| out.add(t53[j] as usize) as *mut u8);
		}
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && ((gid0) as u64) >= ((a0) as u64)) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t54 = iota(gid0);
		let t55 = splat(a0);
		let t56 = cge_r(t54, t55);
		let t57 = live & t56;
		{
			live = live & !t57;
		}
		if any(&live) {
			let mut t58: R<8>;
			if all(&live) {
				let t59 = in_.add(gid0 as usize);
				t58 = R([vld1q_u32(t59.add(0)), vld1q_u32(t59.add(4)), vld1q_u32(t59.add(8)), vld1q_u32(t59.add(12)), vld1q_u32(t59.add(16)), vld1q_u32(t59.add(20)), vld1q_u32(t59.add(24)), vld1q_u32(t59.add(28))]);
			} else {
				let t60 = ix_on(live, t54);
				let t61 = in_ as *const u32;
				let mut t62 = Z8;
				let t63 = words8(t60);
				t62 = ldj_u32(|j| t61.add(t63[j] as usize) as *const u8);
				t58 = t62;
			}
			x9 = t58;
			let t64 = b1_r1sl_p(l, lid0, live, tab, a1, x9);
			if ((gid0.wrapping_mul(4u32)) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 {
				let t65 = out.add(gid0.wrapping_mul(4u32) as usize);
				let t66 = 4u32 as usize;
				stj_u32(live, t64, |j| t65.add(j * t66) as *mut u8);
			} else {
				let t67: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
				let t68 = words8(t67);
				stj_u32(live, t64, |j| out.add(t68[j] as usize) as *mut u8);
			}
			let t69: R<8> = R(core::array::from_fn(|r| vmulq_u32(x9[r], vdupq_n_u32(977))));
			let t70: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(x9[r], vdupq_n_u32(977))));
			x10 = cat_w(lo(t69), lo(t70));
			x11 = b2_ssl_p(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u32, x10);
			x12 = b3_r3nl_p(l, lid0, live, bytes_, gid0.wrapping_mul(16u32), 16u32, x10);
			let t71 = splat(100u32);
			let t72 = x11 * t71;
			let t73: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(16u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(16u32))));
			let t74 = x12 - t73;
			let t75 = t72 + t74;
			if ((gid0.wrapping_mul(4u32).wrapping_add(1u32)) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 {
				let t76 = out.add(gid0.wrapping_mul(4u32).wrapping_add(1u32) as usize);
				let t77 = 4u32 as usize;
				stj_u32(live, t75, |j| t76.add(j * t77) as *mut u8);
			} else {
				let t78: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(1u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
				let t79 = words8(t78);
				stj_u32(live, t75, |j| out.add(t79[j] as usize) as *mut u8);
			}
			let t80 = b4_l_p(l, lid0, live, x9);
			let t81 = iota(0u32);
			let t82 = ix_on(live, t81);
			x13_0 = ld_u32((t80.as_ptr() as *const u8) as *const u8, t82, 20);
			let t83 = ix_on(live, t81);
			x13_4 = ld_u32((t80.as_ptr() as *const u8).wrapping_add(4) as *const u8, t83, 20);
			let t84 = ix_on(live, t81);
			x13_8 = ld_u32((t80.as_ptr() as *const u8).wrapping_add(8) as *const u8, t84, 20);
			let t85 = ix_on(live, t81);
			x13_12 = ld_u32((t80.as_ptr() as *const u8).wrapping_add(12) as *const u8, t85, 20);
			let t86 = ix_on(live, t81);
			x13_16 = ld_u32((t80.as_ptr() as *const u8).wrapping_add(16) as *const u8, t86, 20);
			let t87 = x13_4 - x13_0;
			let t88 = splat(2u32);
			let t89 = t88 * t87;
			let t90 = x13_12 + t89;
			let t91 = splat(16u32);
			let t92 = t91 * x13_8;
			let t93 = t90 + t92;
			let t94 = splat(64u32);
			let t95 = t94 * x13_16;
			let t96 = t93 + t95;
			if ((gid0.wrapping_mul(4u32).wrapping_add(2u32)) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 {
				let t97 = out.add(gid0.wrapping_mul(4u32).wrapping_add(2u32) as usize);
				let t98 = 4u32 as usize;
				stj_u32(live, t96, |j| t97.add(j * t98) as *mut u8);
			} else {
				let t99: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(2u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
				let t100 = words8(t99);
				stj_u32(live, t96, |j| out.add(t100[j] as usize) as *mut u8);
			}
			let t101 = iota(x7);
			x14 = t54 - t101;
			x15 = b5_ssil_p(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u32, x7, x9);
			let t102 = t91 * x14;
			let t103 = splat(10u32);
			let t104 = t102 + t103;
			let t105 = b6_r3lil_p(l, lid0, live, bytes_, t104, x7, x9);
			x15 = x15.wrapping_add(t105);
			x16 = splat((-2i32) as u32);
			let t106 = Z8;
			let t107 = ceq_r(t101, t106);
			let t108 = live & t107;
			{
				let t109: R<8>;
				let t110 = bits(&t108);
				let mut t111 = [0u32; 32];
				let mut t112 = t110;
				while t112 != 0 {
					let j = t112.trailing_zeros() as usize;
					t112 &= t112 - 1;
					let t113: *const u8 = (pairs as *const u8).wrapping_add((2u32.wrapping_mul(a1).wrapping_mul(x8) as u64).wrapping_mul(4u64) as usize);
					let t114 = b7_sss_f(l, lid0, t113, a1, 5u32.wrapping_mul(x8).wrapping_add(3u32).checked_rem(a1).unwrap_or(0));
					t111[j] = t114 as u32;
				}
				t109 = regs8(t111);
				x16 = bsl_r(t108, t109, x16);
			}
			let t115 = splat(x15);
			let t116 = x16 + t115;
			if ((gid0.wrapping_mul(4u32).wrapping_add(3u32)) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 {
				let t117 = out.add(gid0.wrapping_mul(4u32).wrapping_add(3u32) as usize);
				let t118 = 4u32 as usize;
				stj_u32(live, t116, |j| t117.add(j * t118) as *mut u8);
			} else {
				let t119: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(3u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
				let t120 = words8(t119);
				stj_u32(live, t116, |j| out.add(t120[j] as usize) as *mut u8);
			}
		}
	}
}

/// `find`.
#[inline(always)]
unsafe fn b1_r1sl_p(l: &Launch, lid0: u32, k: R<8>, tab: *mut u32, x1: u32, x2: R<8>) -> R<8> {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(if x3 < x1 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = splat(((tab as *const u8).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t3 = ceq_r(t2, x2);
		let t4 = t0 & t3;
		{
			let t5 = splat(x3);
			res = bsl_r(t4, t5, res);
			live = live & !t4;
		}
		let t6 = t0 & live;
		let t7 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t8 = splat(4294967295u32);
		res = bsl_r(live, t8, res);
		live = live & !live;
	}
	res
}

/// `find`.
#[inline(always)]
unsafe fn b1_r1sl_f(l: &Launch, lid0: u32, tab: *mut u32, x1: u32, x2: R<8>) -> R<8> {
	let mut x3: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res = Z8;
	x3 = 0u32;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(if x3 < x1 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = splat(((tab as *const u8).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t3 = ceq_r(t2, x2);
		let t4 = t0 & t3;
		{
			let t5 = splat(x3);
			res = bsl_r(t4, t5, res);
			live = live & !t4;
		}
		let t6 = t0 & live;
		let t7 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t8 = splat(4294967295u32);
		res = bsl_r(live, t8, res);
		live = live & !live;
	}
	res
}

/// `vput`.
#[inline(always)]
unsafe fn b2_ssl_p(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, mut x1: u32, mut x2: R<16>) -> R<8> {
	let t0 = splat(x1);
	let mut x1_w: R<8> = t0;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2 = ge64(x2, splat64(128u64));
		t1 = t1 & t2;
		if !any(&t1) { break; }
		if ((x0) != (((0u64) as u64 as usize as *const u8))) {
			let t3 = x2 | splat64(128u64);
			let t4: R<8> = lo(t3);
			let t5: R<8> = R(core::array::from_fn(|r| vandq_u32(t4[r], vdupq_n_u32(255))));
			let t6 = words8(x1_w);
			stj_u8(t1, t5, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
		}
		let t7 = x1_w;
		x1_w = x1_w - t1;
		let t8 = t1 & live;
		let t9 = shr64(x2, 7u64 as u32);
		x2 = bsl_w(t8, t9, x2);
	}
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t10: R<8> = lo(x2);
		let t11: R<8> = R(core::array::from_fn(|r| vandq_u32(t10[r], vdupq_n_u32(255))));
		let t12 = words8(x1_w);
		stj_u8(live, t11, |j| (x0 as *mut u8).add(t12[j] as usize * 1));
	}
	let t13 = splat(1u32);
	res = x1_w + t13;
	return res;
}

/// `vput`.
#[inline(always)]
unsafe fn b2_ssl_f(l: &Launch, lid0: u32, x0: *const u8, mut x1: u32, mut x2: R<16>) -> R<8> {
	let t0 = splat(x1);
	let mut x1_w: R<8> = t0;
	let mut live = splat(u32::MAX);
	let mut res = Z8;
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2 = ge64(x2, splat64(128u64));
		t1 = t1 & t2;
		if !any(&t1) { break; }
		if ((x0) != (((0u64) as u64 as usize as *const u8))) {
			let t3 = x2 | splat64(128u64);
			let t4: R<8> = lo(t3);
			let t5: R<8> = R(core::array::from_fn(|r| vandq_u32(t4[r], vdupq_n_u32(255))));
			let t6 = words8(x1_w);
			stj_u8(t1, t5, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
		}
		let t7 = x1_w;
		x1_w = x1_w - t1;
		let t8 = t1 & live;
		let t9 = shr64(x2, 7u64 as u32);
		x2 = bsl_w(t8, t9, x2);
	}
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t10: R<8> = lo(x2);
		let t11: R<8> = R(core::array::from_fn(|r| vandq_u32(t10[r], vdupq_n_u32(255))));
		let t12 = words8(x1_w);
		stjf_u8(t11, |j| (x0 as *mut u8).add(t12[j] as usize * 1));
	}
	let t13 = splat(1u32);
	res = x1_w + t13;
	return res;
}

/// `vput`.
#[inline(always)]
unsafe fn b3_r3nl_p(l: &Launch, lid0: u32, k: R<8>, bytes_: *mut u8, x1f: u32, x1s: u32, mut x2: R<16>) -> R<8> {
	let t0: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1f), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(x1s))));
	let mut x1_w: R<8> = t0;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2 = ge64(x2, splat64(128u64));
		t1 = t1 & t2;
		if !any(&t1) { break; }
		if (((bytes_ as *const u8)) != (((0u64) as u64 as usize as *const u8))) {
			let t3 = x2 | splat64(128u64);
			let t4: R<8> = lo(t3);
			let t5: R<8> = R(core::array::from_fn(|r| vandq_u32(t4[r], vdupq_n_u32(255))));
			let t6 = words8(x1_w);
			stj_u8(t1, t5, |j| bytes_.add(t6[j] as usize * 1));
		}
		let t7 = x1_w;
		x1_w = x1_w - t1;
		let t8 = t1 & live;
		let t9 = shr64(x2, 7u64 as u32);
		x2 = bsl_w(t8, t9, x2);
	}
	if (((bytes_ as *const u8)) != (((0u64) as u64 as usize as *const u8))) {
		let t10: R<8> = lo(x2);
		let t11: R<8> = R(core::array::from_fn(|r| vandq_u32(t10[r], vdupq_n_u32(255))));
		let t12 = words8(x1_w);
		stj_u8(live, t11, |j| bytes_.add(t12[j] as usize * 1));
	}
	let t13 = splat(1u32);
	res = x1_w + t13;
	return res;
}

/// `vput`.
#[inline(always)]
unsafe fn b3_r3nl_f(l: &Launch, lid0: u32, bytes_: *mut u8, x1f: u32, x1s: u32, mut x2: R<16>) -> R<8> {
	let t0: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1f), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(x1s))));
	let mut x1_w: R<8> = t0;
	let mut live = splat(u32::MAX);
	let mut res = Z8;
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2 = ge64(x2, splat64(128u64));
		t1 = t1 & t2;
		if !any(&t1) { break; }
		if (((bytes_ as *const u8)) != (((0u64) as u64 as usize as *const u8))) {
			let t3 = x2 | splat64(128u64);
			let t4: R<8> = lo(t3);
			let t5: R<8> = R(core::array::from_fn(|r| vandq_u32(t4[r], vdupq_n_u32(255))));
			let t6 = words8(x1_w);
			stj_u8(t1, t5, |j| bytes_.add(t6[j] as usize * 1));
		}
		let t7 = x1_w;
		x1_w = x1_w - t1;
		let t8 = t1 & live;
		let t9 = shr64(x2, 7u64 as u32);
		x2 = bsl_w(t8, t9, x2);
	}
	if (((bytes_ as *const u8)) != (((0u64) as u64 as usize as *const u8))) {
		let t10: R<8> = lo(x2);
		let t11: R<8> = R(core::array::from_fn(|r| vandq_u32(t10[r], vdupq_n_u32(255))));
		let t12 = words8(x1_w);
		stjf_u8(t11, |j| bytes_.add(t12[j] as usize * 1));
	}
	let t13 = splat(1u32);
	res = x1_w + t13;
	return res;
}

/// `item`.
#[inline(always)]
unsafe fn b4_l_p(l: &Launch, lid0: u32, k: R<8>, x0: R<8>) -> [[u8; 20]; 32] {
	let [mut x1_0, mut x1_4, mut x1_8, mut x1_12, mut x1_16] = [Z8; 5];
	let mut live = k;
	let mut res: [[u8; 20]; 32] = [[0u8; 20]; 32];
	if !any(&live) { return res; }
	x1_12 = splat(1u32);
	x1_16 = x0;
	let t0 = splat(3u32);
	let mut t1x = [0u32; 32];
	let mut t1y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t1x.as_mut_ptr().add(4 * r), x0[r]); vst1q_u32(t1y.as_mut_ptr().add(4 * r), t0[r]); }
	for j in 0..32 { t1x[j] = (t1x[j] as u32).checked_rem(t1y[j] as u32).unwrap_or(0) as u32; }
	let t2: R<8> = R([vld1q_u32(t1x.as_ptr().add(0)), vld1q_u32(t1x.as_ptr().add(4)), vld1q_u32(t1x.as_ptr().add(8)), vld1q_u32(t1x.as_ptr().add(12)), vld1q_u32(t1x.as_ptr().add(16)), vld1q_u32(t1x.as_ptr().add(20)), vld1q_u32(t1x.as_ptr().add(24)), vld1q_u32(t1x.as_ptr().add(28))]);
	let t3 = Z8;
	let t4 = ceq_r(t2, t3);
	let t5 = live & t4;
	if any(&t5) {
		x1_12 = bsl_r(t5, t3, x1_12);
		let t6 = b8_ss_p(l, lid0, t5, 0u32, 0u32);
		let t7 = splat((t6.as_ptr() as *const u32).read_unaligned());
		x1_0 = bsl_r(t5, t7, x1_0);
		let t8 = splat((t6.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
		x1_4 = bsl_r(t5, t8, x1_4);
		let t9 = splat((t6.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
		x1_8 = bsl_r(t5, t9, x1_8);
		let mut t10 = [[0u8; 20]; 32];
		let t11 = words8(x1_0);
		let t12 = words8(x1_4);
		let t13 = words8(x1_8);
		let t14 = words8(x1_12);
		let t15 = words8(x1_16);
		for j in 0..32 { (t10[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t11[j]); (t10[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t12[j]); (t10[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t13[j]); (t10[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t14[j]); (t10[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t15[j]); }
		let t16 = words8(t5);
		for j in 0..32 { if t16[j] != 0 { res[j] = (((t10.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(20)) as *const [u8; 20]).read_unaligned(); } }
		live = live & !t5;
	}
	if any(&live) {
		let t17 = splat(5u32);
		let t18 = x0 + t17;
		let t19 = b9_ll_p(l, lid0, live, x0, t18);
		let t20 = iota(0u32);
		let t21 = ix_on(live, t20);
		x1_0 = ld_u32((t19.as_ptr() as *const u8) as *const u8, t21, 12);
		let t22 = ix_on(live, t20);
		x1_4 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(4) as *const u8, t22, 12);
		let t23 = ix_on(live, t20);
		x1_8 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(8) as *const u8, t23, 12);
		let mut t24 = [[0u8; 20]; 32];
		let t25 = words8(x1_0);
		let t26 = words8(x1_4);
		let t27 = words8(x1_8);
		let t28 = words8(x1_12);
		let t29 = words8(x1_16);
		for j in 0..32 { (t24[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t25[j]); (t24[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t26[j]); (t24[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t27[j]); (t24[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t28[j]); (t24[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t29[j]); }
		let t30 = words8(live);
		for j in 0..32 { if t30[j] != 0 { res[j] = (((t24.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(20)) as *const [u8; 20]).read_unaligned(); } }
		live = live & !live;
	}
	res
}

/// `item`.
#[inline(always)]
unsafe fn b4_l_f(l: &Launch, lid0: u32, x0: R<8>) -> [[u8; 20]; 32] {
	let [mut x1_0, mut x1_4, mut x1_8, mut x1_12, mut x1_16] = [Z8; 5];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 20]; 32] = [[0u8; 20]; 32];
	x1_12 = splat(1u32);
	x1_16 = x0;
	let t0 = splat(3u32);
	let mut t1x = [0u32; 32];
	let mut t1y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t1x.as_mut_ptr().add(4 * r), x0[r]); vst1q_u32(t1y.as_mut_ptr().add(4 * r), t0[r]); }
	for j in 0..32 { t1x[j] = (t1x[j] as u32).checked_rem(t1y[j] as u32).unwrap_or(0) as u32; }
	let t2: R<8> = R([vld1q_u32(t1x.as_ptr().add(0)), vld1q_u32(t1x.as_ptr().add(4)), vld1q_u32(t1x.as_ptr().add(8)), vld1q_u32(t1x.as_ptr().add(12)), vld1q_u32(t1x.as_ptr().add(16)), vld1q_u32(t1x.as_ptr().add(20)), vld1q_u32(t1x.as_ptr().add(24)), vld1q_u32(t1x.as_ptr().add(28))]);
	let t3 = Z8;
	let t4 = ceq_r(t2, t3);
	if any(&t4) {
		x1_12 = bsl_r(t4, t3, x1_12);
		let t5 = b8_ss_p(l, lid0, t4, 0u32, 0u32);
		let t6 = splat((t5.as_ptr() as *const u32).read_unaligned());
		x1_0 = bsl_r(t4, t6, x1_0);
		let t7 = splat((t5.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
		x1_4 = bsl_r(t4, t7, x1_4);
		let t8 = splat((t5.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
		x1_8 = bsl_r(t4, t8, x1_8);
		let mut t9 = [[0u8; 20]; 32];
		let t10 = words8(x1_0);
		let t11 = words8(x1_4);
		let t12 = words8(x1_8);
		let t13 = words8(x1_12);
		let t14 = words8(x1_16);
		for j in 0..32 { (t9[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t10[j]); (t9[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t11[j]); (t9[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t12[j]); (t9[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t13[j]); (t9[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t14[j]); }
		let t15 = words8(t4);
		for j in 0..32 { if t15[j] != 0 { res[j] = (((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(20)) as *const [u8; 20]).read_unaligned(); } }
		live = live & !t4;
	}
	if any(&live) {
		let t16 = splat(5u32);
		let t17 = x0 + t16;
		let t18 = b9_ll_p(l, lid0, live, x0, t17);
		let t19 = iota(0u32);
		let t20 = ix_on(live, t19);
		x1_0 = ld_u32((t18.as_ptr() as *const u8) as *const u8, t20, 12);
		let t21 = ix_on(live, t19);
		x1_4 = ld_u32((t18.as_ptr() as *const u8).wrapping_add(4) as *const u8, t21, 12);
		let t22 = ix_on(live, t19);
		x1_8 = ld_u32((t18.as_ptr() as *const u8).wrapping_add(8) as *const u8, t22, 12);
		let mut t23 = [[0u8; 20]; 32];
		let t24 = words8(x1_0);
		let t25 = words8(x1_4);
		let t26 = words8(x1_8);
		let t27 = words8(x1_12);
		let t28 = words8(x1_16);
		for j in 0..32 { (t23[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t24[j]); (t23[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t25[j]); (t23[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t26[j]); (t23[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t27[j]); (t23[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t28[j]); }
		let t29 = words8(live);
		for j in 0..32 { if t29[j] != 0 { res[j] = (((t23.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(20)) as *const [u8; 20]).read_unaligned(); } }
		live = live & !live;
	}
	res
}

/// `emit`.
#[inline(always)]
unsafe fn b5_ssil_p(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: u32, x2: u32, x3: R<8>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = iota(x2);
	let t1 = Z8;
	let t2 = ceq_r(t0, t1);
	let t3: R<8> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x0 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t2[r])));
	let t4 = live & t3;
	{
		if any(&t4) { (x0.wrapping_add((x1 as u64) as usize) as *mut u8).write_unaligned(7u8); }
		let t5: R<8> = R(core::array::from_fn(|r| vandq_u32(x3[r], vdupq_n_u32(255))));
		let t6 = words8(t5);
		let t7 = bits(&t4);
		if t7 != 0 { let j = 31 - t7.leading_zeros() as usize; (x0.wrapping_add((x1.wrapping_add(1u32) as u64) as usize) as *mut u8).write_unaligned(t6[j] as u8); }
	}
	res = 2u32;
	return res;
}

/// `emit`.
#[inline(always)]
unsafe fn b5_ssil_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: R<8>) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = iota(x2);
	let t1 = Z8;
	let t2 = ceq_r(t0, t1);
	let t3: R<8> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x0 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t2[r])));
	{
		if any(&t3) { (x0.wrapping_add((x1 as u64) as usize) as *mut u8).write_unaligned(7u8); }
		let t4: R<8> = R(core::array::from_fn(|r| vandq_u32(x3[r], vdupq_n_u32(255))));
		let t5 = words8(t4);
		let t6 = bits(&t3);
		if t6 != 0 { let j = 31 - t6.leading_zeros() as usize; (x0.wrapping_add((x1.wrapping_add(1u32) as u64) as usize) as *mut u8).write_unaligned(t5[j] as u8); }
	}
	res = 2u32;
	return res;
}

/// `emit`.
#[inline(always)]
unsafe fn b6_r3lil_p(l: &Launch, lid0: u32, k: R<8>, bytes_: *mut u8, x1: R<8>, x2: u32, x3: R<8>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = iota(x2);
	let t1 = Z8;
	let t2 = ceq_r(t0, t1);
	let t3: R<8> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if (bytes_ as *const u8) != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t2[r])));
	let t4 = live & t3;
	{
		let t5 = splat(7u8 as u32);
		let t6 = words8(x1);
		stj_u8(t4, t5, |j| bytes_.add(t6[j] as usize * 1));
		let t7: R<8> = R(core::array::from_fn(|r| vandq_u32(x3[r], vdupq_n_u32(255))));
		let t8 = splat(1u32);
		let t9 = x1 + t8;
		let t10 = words8(t9);
		stj_u8(t4, t7, |j| bytes_.add(t10[j] as usize * 1));
	}
	res = 2u32;
	return res;
}

/// `emit`.
#[inline(always)]
unsafe fn b6_r3lil_f(l: &Launch, lid0: u32, bytes_: *mut u8, x1: R<8>, x2: u32, x3: R<8>) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = iota(x2);
	let t1 = Z8;
	let t2 = ceq_r(t0, t1);
	let t3: R<8> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if (bytes_ as *const u8) != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t2[r])));
	{
		let t4 = splat(7u8 as u32);
		let t5 = words8(x1);
		stj_u8(t3, t4, |j| bytes_.add(t5[j] as usize * 1));
		let t6: R<8> = R(core::array::from_fn(|r| vandq_u32(x3[r], vdupq_n_u32(255))));
		let t7 = splat(1u32);
		let t8 = x1 + t7;
		let t9 = words8(t8);
		stj_u8(t3, t6, |j| bytes_.add(t9[j] as usize * 1));
	}
	res = 2u32;
	return res;
}

/// `take`.
#[inline(always)]
unsafe fn b7_sss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> i32 {
	let mut x3: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: i32 = 0;
	x3 = 0u32;
	't0: loop {
		if !(x3 < x1) { break; }
		't1: {
			if (((x0.wrapping_add(((((2u32).wrapping_mul(x3)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (x2)) {
				break 't1;
			}
			if (((x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
				res = -1i32;
				return res;
			}
			(x0.wrapping_add((2u32.wrapping_mul(x3).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add((2u32.wrapping_mul(x3).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_sub(1u32));
			res = (x0.wrapping_add((2u32.wrapping_mul(x3).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as i32;
			return res;
		}
		let t2 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = -1i32;
	return res;
}

/// `span`.
#[inline(always)]
unsafe fn b8_ss_p(l: &Launch, lid0: u32, k: R<8>, x0: u32, x1: u32) -> [u8; 12] {
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
	let mut x2_8: u32 = 0;
	let mut live = k;
	let mut res: [u8; 12] = [0u8; 12];
	if !any(&live) { return res; }
	x2_0 = x0;
	x2_4 = x1;
	x2_8 = 0u32;
	let mut t0 = [0u8; 12];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	res = (t0.as_ptr() as *const [u8; 12]).read_unaligned();
	return res;
}

/// `span`.
#[inline(always)]
unsafe fn b9_ll_p(l: &Launch, lid0: u32, k: R<8>, x0: R<8>, x1: R<8>) -> [[u8; 12]; 32] {
	let mut x2_8: u32 = 0;
	let [mut x2_0, mut x2_4] = [Z8; 2];
	let mut live = k;
	let mut res: [[u8; 12]; 32] = [[0u8; 12]; 32];
	if !any(&live) { return res; }
	x2_0 = x0;
	x2_4 = x1;
	x2_8 = 0u32;
	let mut t0 = [[0u8; 12]; 32];
	let t1 = words8(x2_0);
	let t2 = words8(x2_4);
	for j in 0..32 { (t0[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t1[j]); (t0[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t2[j]); (t0[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8); }
	for j in 0..32 { { res[j] = (((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(12)) as *const [u8; 12]).read_unaligned(); } }
	return res;
}

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn exits_lanes_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	let in_: *mut u32 = (*argv.add(0) as *const *mut u32).read_unaligned();
	let tab: *mut u32 = (*argv.add(1) as *const *mut u32).read_unaligned();
	let pairs: *mut u32 = (*argv.add(2) as *const *mut u32).read_unaligned();
	let bytes_: *mut u8 = (*argv.add(3) as *const *mut u8).read_unaligned();
	let out: *mut u32 = (*argv.add(4) as *const *mut u32).read_unaligned();
	let args: &ExitsArgs = &(*argv.add(5) as *const ExitsArgs).read_unaligned();
	let __ukl_groups: *const u32 = (*argv.add(6) as *const *const u32).read_unaligned();
	let __ukl_groups_at: u32 = (*argv.add(7) as *const u32).read_unaligned();
	let mut t454: bool = !__ukl_groups.is_null();
	if t454 {
		let mut t455: bool = l.group[0] >= ((__ukl_groups as *const u8).wrapping_add((__ukl_groups_at as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		if !t455 {
			t455 = l.group[1] >= ((__ukl_groups as *const u8).wrapping_add((__ukl_groups_at.wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		let mut t456: bool = t455;
		if !t456 {
			t456 = l.group[2] >= ((__ukl_groups as *const u8).wrapping_add((__ukl_groups_at.wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		t454 = t456;
	}
	if t454 {
		return;
	}
	let mut lid0 = 0u32;
	while lid0 + 32 <= n {
		let mut live = splat(u32::MAX);
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1r2r3r4r5gis_f(l, lid0, in_, tab, pairs, bytes_, out, args, lid0, l.group[0]);
		}
		lid0 += 32;
	}
	if lid0 < n {
		// Lanes part: the group's last threads, those under `n`.
		let t457: R<8> = R(core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n))));
		let mut live = t457;
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1r2r3r4r5gis_p(l, lid0, live, in_, tab, pairs, bytes_, out, args, lid0, l.group[0]);
		}
	}
}
