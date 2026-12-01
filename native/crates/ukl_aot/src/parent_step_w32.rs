//! `parent_step` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust `rs.rs` from its vector tape: do
//! not edit; `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _kernels_rust_is` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w32::*;

/// `parent_step_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2sg_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3 as *const u32).read_unaligned();
	let mut x5 = Z16;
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
		x5 = b1_r0r1sg_p(l, lid0, live, arg0, arg1, arg0);
		let t4 = x5 & splat64(1u64.wrapping_shl(32u64 as u32));
		let t5 = ne64(t4, splat64(0u64));
		let mut t6 = Z8;
		let t7 = live & t5;
		let t8 = live & !t5;
		{
			let t9: R<8> = lo(x5);
			let t10 = splat(2147483648u32);
			let t11 = t10 | t9;
			t6 = bsl_r(t7, t11, t6);
		}
		{
			let t12: R<8> = lo(x5);
			t6 = bsl_r(t8, t12, t6);
		}
		let t13 = (arg2 as *mut u32).add(gid0 as usize);
		if all(&live) {
			vst1q_u32(t13.add(0), t6[0]);
			vst1q_u32(t13.add(4), t6[1]);
			vst1q_u32(t13.add(8), t6[2]);
			vst1q_u32(t13.add(12), t6[3]);
			vst1q_u32(t13.add(16), t6[4]);
			vst1q_u32(t13.add(20), t6[5]);
			vst1q_u32(t13.add(24), t6[6]);
			vst1q_u32(t13.add(28), t6[7]);
		} else {
			stj_u32(live, t6, |j| t13.add(j) as *mut u8);
		}
	}
}

/// `parent_step_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2sg_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3 as *const u32).read_unaligned();
	let mut x5 = Z16;
	let mut live = splat(u32::MAX);
	if ((gid0) as u64 + 31) < ((a0) as u64) {
		x5 = b1_r0r1sg_f(l, lid0, arg0, arg1, arg0);
		let t0 = x5 & splat64(1u64.wrapping_shl(32u64 as u32));
		let t1 = ne64(t0, splat64(0u64));
		let mut t2 = Z8;
		let t3 = !t1;
		{
			let t4: R<8> = lo(x5);
			let t5 = splat(2147483648u32);
			let t6 = t5 | t4;
			t2 = bsl_r(t1, t6, t2);
		}
		{
			let t7: R<8> = lo(x5);
			t2 = bsl_r(t3, t7, t2);
		}
		let t8 = (arg2 as *mut u32).add(gid0 as usize);
		vst1q_u32(t8.add(0), t2[0]);
		vst1q_u32(t8.add(4), t2[1]);
		vst1q_u32(t8.add(8), t2[2]);
		vst1q_u32(t8.add(12), t2[3]);
		vst1q_u32(t8.add(16), t2[4]);
		vst1q_u32(t8.add(20), t2[5]);
		vst1q_u32(t8.add(24), t2[6]);
		vst1q_u32(t8.add(28), t2[7]);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && ((gid0) as u64) >= ((a0) as u64)) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t9 = iota(gid0);
		let t10 = splat(a0);
		let t11 = cge_r(t9, t10);
		let t12 = live & t11;
		{
			live = live & !t12;
		}
		if any(&live) {
			x5 = b1_r0r1sg_p(l, lid0, live, arg0, arg1, arg0);
			let t13 = x5 & splat64(1u64.wrapping_shl(32u64 as u32));
			let t14 = ne64(t13, splat64(0u64));
			let mut t15 = Z8;
			let t16 = live & t14;
			let t17 = live & !t14;
			{
				let t18: R<8> = lo(x5);
				let t19 = splat(2147483648u32);
				let t20 = t19 | t18;
				t15 = bsl_r(t16, t20, t15);
			}
			{
				let t21: R<8> = lo(x5);
				t15 = bsl_r(t17, t21, t15);
			}
			let t22 = (arg2 as *mut u32).add(gid0 as usize);
			if all(&live) {
				vst1q_u32(t22.add(0), t15[0]);
				vst1q_u32(t22.add(4), t15[1]);
				vst1q_u32(t22.add(8), t15[2]);
				vst1q_u32(t22.add(12), t15[3]);
				vst1q_u32(t22.add(16), t15[4]);
				vst1q_u32(t22.add(20), t15[5]);
				vst1q_u32(t22.add(24), t15[6]);
				vst1q_u32(t22.add(28), t15[7]);
			} else {
				stj_u32(live, t15, |j| t22.add(j) as *mut u8);
			}
		}
	}
}

/// `clif_f16_parent_step`.
#[inline(always)]
unsafe fn b1_r0r1sg_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8) -> R<16> {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x4: u32 = 0;
	let [mut x6, mut x7] = [Z8; 2];
	let mut x5 = Z16;
	let mut live = k;
	let mut res = Z16;
	let t0 = iota(gid0);
	let t1 = Z8;
	let t2 = ceq_r(t0, t1);
	let t3 = live & t2;
	{
		let t4 = splat64(4294967295u64);
		res = bsl_w(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		x4 = gid0.wrapping_sub(1u32);
		x5 = if (x4 & 255u32) <= 224u32 { b2_r0r1su8_p(l, lid0, live, arg0, arg1, x2, x4) } else { b2_r0r1si_p(l, lid0, live, arg0, arg1, x2, x4) };
		let t5 = splat(1u32);
		let t6 = lo(x5) & t5;
		let t7 = eq64(cat_w(t6, Z8), splat64(0u64));
		let t8 = live & t7;
		{
			let t9 = iota(x4);
			let t10 = cat_w(lo(t9), Z8);
			res = bsl_w(t8, t10, res);
			live = live & !t8;
		}
		if any(&live) {
			let t11 = shr64(x5, 2u64 as u32);
			x6 = lo(t11);
			let t12 = x6 - t5;
			let t13 = cge_r(t12, t0);
			let t14 = live & t13;
			{
				let t15 = splat64(4294967295u64);
				res = bsl_w(t14, t15, res);
				live = live & !t14;
			}
			if any(&live) {
				x7 = t0 - x6;
				let t16 = splat(2u32);
				let t17 = lo(x5) & t16;
				let t18 = ne64(cat_w(t17, Z8), splat64(0u64));
				let t19 = live & t18;
				{
					let t20 = cat_w(lo(x7), Z8);
					res = bsl_w(t19, t20, res);
					live = live & !t19;
				}
				if any(&live) {
					let t21 = ceq_r(x7, t1);
					let t22 = live & t21;
					{
						let t23 = splat64(4294967295u64);
						res = bsl_w(t22, t23, res);
						live = live & !t22;
					}
					if any(&live) {
						let t24: u64 = 1u64.wrapping_shl(32u64 as u32);
						let t25 = splat(t24 as u32);
						let t26 = splat((t24 >> 32) as u32);
						let t27 = t25 | x7;
						let t28 = cat_w(t27, lo(t26));
						res = bsl_w(live, t28, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `clif_f16_parent_step`.
#[inline(always)]
unsafe fn b1_r0r1sg_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, x2: *const u8) -> R<16> {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x4: u32 = 0;
	let [mut x6, mut x7] = [Z8; 2];
	let mut x5 = Z16;
	let mut live = splat(u32::MAX);
	let mut res = Z16;
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		x4 = gid0.wrapping_sub(1u32);
		x5 = if (x4 & 255u32) <= 224u32 { b2_r0r1su8_f(l, lid0, arg0, arg1, x2, x4) } else { b2_r0r1si_f(l, lid0, arg0, arg1, x2, x4) };
		let t0 = splat(1u32);
		let t1 = lo(x5) & t0;
		let t2 = eq64(cat_w(t1, Z8), splat64(0u64));
		{
			let t3 = iota(x4);
			let t4 = cat_w(lo(t3), Z8);
			res = bsl_w(t2, t4, res);
			live = live & !t2;
		}
		if any(&live) {
			let t5 = shr64(x5, 2u64 as u32);
			x6 = lo(t5);
			let t6 = x6 - t0;
			let t7 = iota(gid0);
			let t8 = cge_r(t6, t7);
			let t9 = live & t8;
			{
				let t10 = splat64(4294967295u64);
				res = bsl_w(t9, t10, res);
				live = live & !t9;
			}
			if any(&live) {
				x7 = t7 - x6;
				let t11 = splat(2u32);
				let t12 = lo(x5) & t11;
				let t13 = ne64(cat_w(t12, Z8), splat64(0u64));
				let t14 = live & t13;
				{
					let t15 = cat_w(lo(x7), Z8);
					res = bsl_w(t14, t15, res);
					live = live & !t14;
				}
				if any(&live) {
					let t16 = Z8;
					let t17 = ceq_r(x7, t16);
					let t18 = live & t17;
					{
						let t19 = splat64(4294967295u64);
						res = bsl_w(t18, t19, res);
						live = live & !t18;
					}
					if any(&live) {
						let t20: u64 = 1u64.wrapping_shl(32u64 as u32);
						let t21 = splat(t20 as u32);
						let t22 = splat((t20 >> 32) as u32);
						let t23 = t21 | x7;
						let t24 = cat_w(t23, lo(t22));
						res = bsl_w(live, t24, res);
						live = live & !live;
					}
				}
			}
		}
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t25 = iota(gid0);
		let t26 = Z8;
		let t27 = ceq_r(t25, t26);
		let t28 = live & t27;
		{
			let t29 = splat64(4294967295u64);
			res = bsl_w(t28, t29, res);
			live = live & !t28;
		}
		if any(&live) {
			x4 = gid0.wrapping_sub(1u32);
			x5 = if (x4 & 255u32) <= 224u32 { b2_r0r1su8_p(l, lid0, live, arg0, arg1, x2, x4) } else { b2_r0r1si_p(l, lid0, live, arg0, arg1, x2, x4) };
			let t30 = splat(1u32);
			let t31 = lo(x5) & t30;
			let t32 = eq64(cat_w(t31, Z8), splat64(0u64));
			let t33 = live & t32;
			{
				let t34 = iota(x4);
				let t35 = cat_w(lo(t34), Z8);
				res = bsl_w(t33, t35, res);
				live = live & !t33;
			}
			if any(&live) {
				let t36 = shr64(x5, 2u64 as u32);
				x6 = lo(t36);
				let t37 = x6 - t30;
				let t38 = cge_r(t37, t25);
				let t39 = live & t38;
				{
					let t40 = splat64(4294967295u64);
					res = bsl_w(t39, t40, res);
					live = live & !t39;
				}
				if any(&live) {
					x7 = t25 - x6;
					let t41 = splat(2u32);
					let t42 = lo(x5) & t41;
					let t43 = ne64(cat_w(t42, Z8), splat64(0u64));
					let t44 = live & t43;
					{
						let t45 = cat_w(lo(x7), Z8);
						res = bsl_w(t44, t45, res);
						live = live & !t44;
					}
					if any(&live) {
						let t46 = ceq_r(x7, t26);
						let t47 = live & t46;
						{
							let t48 = splat64(4294967295u64);
							res = bsl_w(t47, t48, res);
							live = live & !t47;
						}
						if any(&live) {
							let t49: u64 = 1u64.wrapping_shl(32u64 as u32);
							let t50 = splat(t49 as u32);
							let t51 = splat((t49 >> 32) as u32);
							let t52 = t50 | x7;
							let t53 = cat_w(t52, lo(t51));
							res = bsl_w(live, t53, res);
							live = live & !live;
						}
					}
				}
			}
		}
	}
	res
}

/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b2_r0r1si_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	res = b3_r0r1ssi_p(l, lid0, live, arg0, arg1, x2, 0u32, x3);
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b2_r0r1si_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32) -> R<16> {
	let mut live = splat(u32::MAX);
	let mut res = Z16;
	res = b3_r0r1ssi_p(l, lid0, splat(u32::MAX), arg0, arg1, x2, 0u32, x3);
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b2_r0r1su8_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	res = b3_r0r1ssu8_p(l, lid0, live, arg0, arg1, x2, 0u32, x3);
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b2_r0r1su8_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32) -> R<16> {
	let mut live = splat(u32::MAX);
	let mut res = Z16;
	res = b3_r0r1ssu8_p(l, lid0, splat(u32::MAX), arg0, arg1, x2, 0u32, x3);
	return res;
}

/// `clif_f16_get`.
#[inline(always)]
unsafe fn b3_r0r1ssi_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32, x4: u32) -> R<16> {
	let mut x5: u32 = 0;
	let mut x7: u64 = 0;
	let mut x6 = Z8;
	let mut x8 = Z16;
	let mut live = k;
	let mut res = Z16;
	x5 = b4_r0r1ss_p(l, lid0, live, arg0, arg1, x2, x3);
	let t0 = iota(x4);
	let t1: R<8> = R(core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	x6 = b5_r0r1ssl_p(l, lid0, live, arg0, arg1, x2, 1u32.wrapping_add(x3), t1);
	x7 = ::rerail_reads::lanes::clif_t_mask(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5)).0;
	let t2 = splat(1023u32);
	let t3 = t0 & t2;
	let t4 = splat(x5);
	let t5 = t3 * t4;
	let t6 = core::mem::transmute::<[[u32; 32]; 2], R<16>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::of32::<u32, 32>(words8(x6)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t5)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(8u32))));
	x8 = t6 & splat64(x7);
	let t7 = eq64(x8, splat64(x7));
	let mut t8 = Z16;
	let t9 = live & t7;
	let t10 = live & !t7;
	if any(&t9) {
		let t11: R<16>;
		let t12 = bits(&t9);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 64];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = b8_r0r1sss_p(l, lid0, splat(u32::MAX), arg0, arg1, x2, x3.wrapping_add(1u32), x4.wrapping_add(j as u32));
				let t16: u64 = t15;
				t13[j] = t16 as u32;
				t13[32 + j] = (t16 >> 32) as u32;
			}
			t11 = regs16(t13);
		} else {
			t11 = b8_r0r1ssi_p(l, lid0, t9, arg0, arg1, x2, x3.wrapping_add(1u32), x4);
		}
		t8 = bsl_w(t9, t11, t8);
	}
	{
		t8 = bsl_w(t10, x8, t8);
	}
	res = t8;
	return res;
}

/// `clif_f16_get`.
#[inline(always)]
unsafe fn b3_r0r1ssu8_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32, x4: u32) -> R<16> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u64 = 0;
	let mut x8 = Z16;
	let mut live = k;
	let mut res = Z16;
	x5 = b4_r0r1ss_p(l, lid0, live, arg0, arg1, x2, x3);
	x6 = b5_r0r1sss_p(l, lid0, live, arg0, arg1, x2, 1u32.wrapping_add(x3), x4 >> 10);
	x7 = ::rerail_reads::lanes::clif_t_mask(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5)).0;
	let t0 = b7_r0r1ssns_p(l, lid0, live, arg0, arg1, x2, x6, (x4 & 1023u32).wrapping_mul(x5), x5, 8u32);
	x8 = t0 & splat64(x7);
	let t1 = eq64(x8, splat64(x7));
	let mut t2 = Z16;
	let t3 = live & t1;
	let t4 = live & !t1;
	if any(&t3) {
		let t5: R<16>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 64];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = b8_r0r1sss_p(l, lid0, splat(u32::MAX), arg0, arg1, x2, x3.wrapping_add(1u32), x4.wrapping_add(j as u32));
				let t10: u64 = t9;
				t7[j] = t10 as u32;
				t7[32 + j] = (t10 >> 32) as u32;
			}
			t5 = regs16(t7);
		} else {
			t5 = b8_r0r1ssu8_p(l, lid0, t3, arg0, arg1, x2, x3.wrapping_add(1u32), x4);
		}
		t2 = bsl_w(t3, t5, t2);
	}
	{
		t2 = bsl_w(t4, x8, t2);
	}
	res = t2;
	return res;
}

/// `clif_f16_width`.
#[inline(always)]
unsafe fn b4_r0r1ss_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = b9_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 16u32);
	res = t0.wrapping_shr(4u32.wrapping_mul(x3) as u32) & 15u32;
	return res;
}

/// `clif_f16_column`.
#[inline(always)]
unsafe fn b5_r0r1sss_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32, x4: u32) -> u32 {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = b9_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 40u32);
	let t1 = b10_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 0u32);
	x5 = x4.wrapping_mul(t0).wrapping_add(t1);
	if ((x3) == (0u32)) {
		res = x5;
		return res;
	}
	let t2 = b9_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 4u32);
	x6 = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(t2.wrapping_sub(x4.wrapping_shl(10u32 as u32))), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(1024u32)).0;
	let t3 = b10_r0r1ss_p(l, lid0, live, arg0, arg1, x2, x3);
	res = x5.wrapping_add(x6.wrapping_mul(t3));
	return res;
}

/// `clif_f16_column`.
#[inline(always)]
unsafe fn b5_r0r1ssl_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32, x4: R<8>) -> R<8> {
	let [mut x5, mut x6] = [Z8; 2];
	let mut live = k;
	let mut res = Z8;
	let t0 = b9_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 40u32);
	let t1 = splat(t0);
	let t2 = x4 * t1;
	let t3 = b10_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 0u32);
	let t4 = splat(t3);
	x5 = t2 + t4;
	if ((x3) == (0u32)) {
		res = x5;
		return res;
	}
	let t5 = b9_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 4u32);
	let t6: R<8> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vdupq_n_s32((10u32 & 31) as i32))));
	let t7 = splat(t5);
	let t8 = t7 - t6;
	x6 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t8)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(1024u32))));
	let t9 = b10_r0r1ss_p(l, lid0, live, arg0, arg1, x2, x3);
	let t10 = splat(t9);
	let t11 = x6 * t10;
	res = x5 + t11;
	return res;
}

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b7_r0r1ssns_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32, x4f: u32, x4s: u32, x5: u32) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	res = b12_r0sns_p(l, lid0, live, arg0, x3, x4f, x4s, x5);
	return res;
}

/// `clif_f16_side`.
#[inline(always)]
unsafe fn b8_r0r1sss_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32, x4: u32) -> u64 {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u64 = 0;
	let mut x18: u64 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u64 = 0;
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x5 = b9_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 44u32.wrapping_add(4u32.wrapping_mul(x3)));
	x6 = b9_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 60u32.wrapping_add(4u32.wrapping_mul(x3)));
	x7 = x4.wrapping_shr(10u32 as u32);
	let t0 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x6), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x7.wrapping_mul(4u32)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(4u32)).0;
	x8 = t0 as u32;
	let t1 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x6), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x7.wrapping_mul(4u32).wrapping_add(4u32)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(4u32)).0;
	x9 = t1 as u32;
	let t2 = b9_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 4u32);
	x10 = t2.wrapping_add(255u32).wrapping_shr(8u32 as u32);
	x11 = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(4u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x10.wrapping_sub(x7.wrapping_mul(4u32)))).0;
	x12 = x4.wrapping_shr(8u32 as u32) & 3u32;
	let t3: u32;
	if ((x12) == (0u32)) {
		t3 = 0u32;
	} else {
		let t4 = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x8.wrapping_add(2u32.wrapping_mul(x12.wrapping_sub(1u32)))), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x9)).0;
		let t5 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(t4), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(2u32)).0;
		t3 = t5 as u32;
	}
	x13 = t3;
	let t6 = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x8.wrapping_add(2u32.wrapping_mul(x12))), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x9)).0;
	let t7 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(t6), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(2u32)).0;
	x14 = t7 as u32;
	x15 = x8.wrapping_add(2u32.wrapping_mul(x11));
	x16 = x4 & 255u32;
	x17 = 9259542123273814144u64;
	x18 = (x16 as u64).wrapping_mul(72340172838076673u64);
	x19 = x13;
	x20 = x13;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(x20 < x14) { break; }
		let t8 = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x15.wrapping_add(x20)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x9)).0;
		x21 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(t8), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(8u32)).0;
		x22 = (x21 | x17).wrapping_sub(x18 & (!x17));
		x23 = x17 & (((!x21) & x18) | ((!(x21 ^ x18)) & (!x22)));
		x24 = x14.wrapping_sub(x20);
		let t9: u64;
		if ((x24) >= (8u32)) {
			t9 = x23;
		} else {
			t9 = x23 & 1u64.wrapping_shl((8u32.wrapping_mul(x24) as u64) as u32).wrapping_sub(1u64);
		}
		let t10 = ::rerail_ukl_lanes::lib_ukl::ukl_popcount64(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 32>(t9)).0;
		x19 = x19.wrapping_add(t10);
		x20 = x20.wrapping_add(8u32);
	}
	x13 = x19;
	let t11 = b9_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 16u32);
	x25 = t11.wrapping_shr((4u32.wrapping_mul(x3).wrapping_add(16u32) & 31u32) as u32) & 15u32;
	let t12 = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x8.wrapping_add(2u32.wrapping_mul(x11.wrapping_sub(1u32)))), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x9)).0;
	let t13 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(t12), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(2u32)).0;
	x26 = t13 as u32;
	x27 = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x15.wrapping_add(x26).wrapping_add(x13.wrapping_mul(x25))), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x9)).0;
	let t14 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x27), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(8u32)).0;
	let t15 = ::rerail_reads::lanes::clif_t_mask(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x25)).0;
	res = t14 & t15;
	return res;
}

/// `clif_f16_side`.
#[inline(always)]
unsafe fn b8_r0r1ssi_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32, x4: u32) -> R<16> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x10: u32 = 0;
	let mut x17: u64 = 0;
	let mut x25: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x19, mut x20, mut x24, mut x26, mut x27] = [Z8; 14];
	let [mut x18, mut x21, mut x22, mut x23] = [Z16; 4];
	let mut live = k;
	let mut res = Z16;
	x5 = b9_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 44u32.wrapping_add(4u32.wrapping_mul(x3)));
	x6 = b9_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 60u32.wrapping_add(4u32.wrapping_mul(x3)));
	let t0 = iota(x4);
	x7 = R(core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t1 = splat(4u32);
	let t2 = x7 * t1;
	let t3 = core::mem::transmute::<[[u32; 32]; 2], R<16>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x6), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t2)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(4u32))));
	x8 = lo(t3);
	let t4 = x7 * t1;
	let t5 = t4 + t1;
	let t6 = core::mem::transmute::<[[u32; 32]; 2], R<16>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x6), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t5)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(4u32))));
	x9 = lo(t6);
	let t7 = b9_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 4u32);
	x10 = t7.wrapping_add(255u32).wrapping_shr(8u32 as u32);
	let t8 = x7 * t1;
	let t9 = splat(x10);
	let t10 = t9 - t8;
	x11 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(4u32), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t10)))));
	let t11: R<8> = R(core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t12 = splat(3u32);
	x12 = t11 & t12;
	let t13 = Z8;
	let t14 = ceq_r(x12, t13);
	let mut t15 = Z8;
	let t16 = live & t14;
	let t17 = live & !t14;
	{
		t15 = bsl_r(t16, t13, t15);
	}
	if any(&t17) {
		let t18 = splat(1u32);
		let t19 = x12 - t18;
		let t20 = splat(2u32);
		let t21 = t20 * t19;
		let t22 = x8 + t21;
		let t23 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(t17)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t22)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(x9)))));
		let t24 = core::mem::transmute::<[[u32; 32]; 2], R<16>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(t17)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t23)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(2u32))));
		let t25: R<8> = lo(t24);
		t15 = bsl_r(t17, t25, t15);
	}
	x13 = t15;
	let t26 = splat(2u32);
	let t27 = t26 * x12;
	let t28 = x8 + t27;
	let t29 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t28)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(x9)))));
	let t30 = core::mem::transmute::<[[u32; 32]; 2], R<16>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t29)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(2u32))));
	x14 = lo(t30);
	let t31 = t26 * x11;
	x15 = x8 + t31;
	let t32 = splat(255u32);
	x16 = t0 & t32;
	x17 = 9259542123273814144u64;
	let t33: R<8> = lo(x16);
	x18 = cat_w(t33, Z8) * splat64(72340172838076673u64);
	x19 = x13;
	x20 = x13;
	let mut t34 = live;
	loop {
		// Lanes part: each its own rounds.
		let t35 = clt_r(x20, x14);
		t34 = t34 & t35;
		if !any(&t34) { break; }
		let t36 = x15 + x20;
		let t37 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(t34)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t36)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(x9)))));
		x21 = core::mem::transmute::<[[u32; 32]; 2], R<16>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(t34)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t37)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(8u32))));
		let t38 = x21 | splat64(x17);
		let t39 = x18 & splat64(!x17);
		x22 = t38 - t39;
		let t40: R<16> = R(core::array::from_fn(|r| vmvnq_u32(x21[r])));
		let t41 = t40 & x18;
		let t42 = x21 ^ x18;
		let t43 = !t42;
		let t44 = !x22;
		let t45 = t43 & t44;
		let t46 = t41 | t45;
		x23 = splat64(x17) & t46;
		x24 = x14 - x20;
		let t47 = splat(8u32);
		let t48 = cge_r(x24, t47);
		let mut t49 = Z16;
		let t50 = t34 & t48;
		let t51 = t34 & !t48;
		{
			t49 = bsl_w(t50, x23, t49);
		}
		{
			let t52 = t47 * x24;
			let t53: R<8> = lo(t52);
			let t54 = shlv64(splat64(1u64), t53);
			let t55 = t54 - splat64(1u64);
			let t56 = x23 & t55;
			t49 = bsl_w(t51, t56, t49);
		}
		let t57 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_popcount64(::rerail_ukl_lanes::of_mask::<32>(words8(t34)), ::rerail_ukl_lanes::of64::<u64, 32>(core::mem::transmute::<R<16>, [[u32; 32]; 2]>(t49)))));
		let t58 = x19 + t57;
		x19 = bsl_r(t34, t58, x19);
		let t59 = t34 & live;
		x20 = x20 + t47;
	}
	x13 = x19;
	let t60 = b9_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 16u32);
	x25 = t60.wrapping_shr((4u32.wrapping_mul(x3).wrapping_add(16u32) & 31u32) as u32) & 15u32;
	let t61 = splat(1u32);
	let t62 = x11 - t61;
	let t63 = t26 * t62;
	let t64 = x8 + t63;
	let t65 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t64)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(x9)))));
	let t66 = core::mem::transmute::<[[u32; 32]; 2], R<16>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t65)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(2u32))));
	x26 = lo(t66);
	let t67 = x15 + x26;
	let t68 = splat(x25);
	let t69 = x13 * t68;
	let t70 = t67 + t69;
	x27 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t70)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(x9)))));
	let t71 = core::mem::transmute::<[[u32; 32]; 2], R<16>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5), ::rerail_ukl_lanes::of32::<u32, 32>(words8(x27)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(8u32))));
	let t72 = ::rerail_reads::lanes::clif_t_mask(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x25)).0;
	res = t71 & splat64(t72);
	return res;
}

/// `clif_f16_side`.
#[inline(always)]
unsafe fn b8_r0r1ssu8_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32, x4: u32) -> R<16> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u64 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let [mut x13, mut x19, mut x20, mut x24, mut x27] = [Z8; 5];
	let [mut x18, mut x21, mut x22, mut x23] = [Z16; 4];
	let mut live = k;
	let mut res = Z16;
	x5 = b9_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 44u32.wrapping_add(4u32.wrapping_mul(x3)));
	x6 = b9_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 60u32.wrapping_add(4u32.wrapping_mul(x3)));
	x7 = x4 >> 10;
	let t0 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x6), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x7.wrapping_mul(4u32)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(4u32)).0;
	x8 = t0 as u32;
	let t1 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x6), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x7.wrapping_mul(4u32).wrapping_add(4u32)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(4u32)).0;
	x9 = t1 as u32;
	let t2 = b9_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 4u32);
	x10 = t2.wrapping_add(255u32).wrapping_shr(8u32 as u32);
	x11 = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(4u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x10.wrapping_sub(x7.wrapping_mul(4u32)))).0;
	x12 = (x4 >> 8) & 3u32;
	let t3: u32;
	if ((x12) == (0u32)) {
		t3 = 0u32;
	} else {
		let t4 = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x8.wrapping_add(2u32.wrapping_mul(x12.wrapping_sub(1u32)))), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x9)).0;
		let t5 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(t4), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(2u32)).0;
		t3 = t5 as u32;
	}
	x13 = splat(t3);
	let t6 = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x8.wrapping_add(2u32.wrapping_mul(x12))), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x9)).0;
	let t7 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(t6), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(2u32)).0;
	x14 = t7 as u32;
	x15 = x8.wrapping_add(2u32.wrapping_mul(x11));
	x16 = x4 & 255u32;
	x17 = 9259542123273814144u64;
	let t8 = iota(x16);
	let t9: R<8> = lo(t8);
	x18 = cat_w(t9, Z8) * splat64(72340172838076673u64);
	x19 = x13;
	x20 = x13;
	let mut t10 = live;
	loop {
		// Lanes part: each its own rounds.
		let t11 = splat(x14);
		let t12 = clt_r(x20, t11);
		t10 = t10 & t12;
		if !any(&t10) { break; }
		let t13 = splat(x15);
		let t14 = t13 + x20;
		let t15 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(t10)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t14)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x9))));
		x21 = core::mem::transmute::<[[u32; 32]; 2], R<16>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(t10)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t15)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(8u32))));
		let t16 = x21 | splat64(x17);
		let t17 = x18 & splat64(!x17);
		x22 = t16 - t17;
		let t18: R<16> = R(core::array::from_fn(|r| vmvnq_u32(x21[r])));
		let t19 = t18 & x18;
		let t20 = x21 ^ x18;
		let t21 = !t20;
		let t22 = !x22;
		let t23 = t21 & t22;
		let t24 = t19 | t23;
		x23 = splat64(x17) & t24;
		let t25 = splat(x14);
		x24 = t25 - x20;
		let t26 = splat(8u32);
		let t27 = cge_r(x24, t26);
		let mut t28 = Z16;
		let t29 = t10 & t27;
		let t30 = t10 & !t27;
		{
			t28 = bsl_w(t29, x23, t28);
		}
		{
			let t31 = t26 * x24;
			let t32: R<8> = lo(t31);
			let t33 = shlv64(splat64(1u64), t32);
			let t34 = t33 - splat64(1u64);
			let t35 = x23 & t34;
			t28 = bsl_w(t30, t35, t28);
		}
		let t36 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_popcount64(::rerail_ukl_lanes::of_mask::<32>(words8(t10)), ::rerail_ukl_lanes::of64::<u64, 32>(core::mem::transmute::<R<16>, [[u32; 32]; 2]>(t28)))));
		let t37 = x19 + t36;
		x19 = bsl_r(t10, t37, x19);
		let t38 = t10 & live;
		x20 = x20 + t26;
	}
	x13 = x19;
	let t39 = b9_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 16u32);
	x25 = t39.wrapping_shr((4u32.wrapping_mul(x3).wrapping_add(16u32) & 31u32) as u32) & 15u32;
	let t40 = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x8.wrapping_add(2u32.wrapping_mul(x11.wrapping_sub(1u32)))), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x9)).0;
	let t41 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(t40), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(2u32)).0;
	x26 = t41 as u32;
	let t42 = splat(x25);
	let t43 = x13 * t42;
	let t44 = splat(x15.wrapping_add(x26));
	let t45 = t44 + t43;
	x27 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t45)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x9))));
	let t46 = core::mem::transmute::<[[u32; 32]; 2], R<16>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5), ::rerail_ukl_lanes::of32::<u32, 32>(words8(x27)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(8u32))));
	let t47 = ::rerail_reads::lanes::clif_t_mask(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x25)).0;
	res = t46 & splat64(t47);
	return res;
}

/// `clif_f16_view`.
#[inline(always)]
unsafe fn b9_r0r1ss_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (arg1.wrapping_add((x3.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `clif_f16_columns`.
#[inline(always)]
unsafe fn b10_r0r1ss_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = b9_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 20u32.wrapping_add(4u32.wrapping_mul(x3)));
	return res;
}

/// `clif_t_ld`.
#[inline(always)]
unsafe fn b12_r0sns_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: u32, x2f: u32, x2s: u32, x3: u32) -> R<16> {
	let mut x4 = Z16;
	let mut live = k;
	let mut res = Z16;
	x4 = b17_r0an1s_p(l, lid0, live, arg0, (x1 as u64) as usize as *const u8, x2f, x2s, x3);
	let t0: R<16>;
	if ((x3) >= (8u32)) {
		t0 = x4;
	} else {
		let t1 = ::rerail_ukl_lanes::lib_ukl::ukl_mask64(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(8u32.wrapping_mul(x3))).0;
		t0 = x4 & splat64(t1);
	}
	res = t0;
	return res;
}

/// `ukl_ld_window`.
#[inline(always)]
unsafe fn b17_r0an1s_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1b: *const u8, x1if: u32, x1is: u32, x2: u32) -> R<16> {
	let mut x4 = Z8;
	let [mut x3, mut x5] = [Z16; 2];
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		let t0: R<16>;
		if (x1is) == 8u32 && ((x1if) as u64) + 31 * ((x1is) as u64) <= u32::MAX as u64 && all(&live) {
			let t1 = (arg0.wrapping_add(x1b as usize) as *const u8).add((x1if as usize) * 1);
			let t2 = vld2q_u32((t1 as *const u32).add(0));
			let t3 = vld2q_u32((t1 as *const u32).add(8));
			let t4 = vld2q_u32((t1 as *const u32).add(16));
			let t5 = vld2q_u32((t1 as *const u32).add(24));
			let t6 = vld2q_u32((t1 as *const u32).add(32));
			let t7 = vld2q_u32((t1 as *const u32).add(40));
			let t8 = vld2q_u32((t1 as *const u32).add(48));
			let t9 = vld2q_u32((t1 as *const u32).add(56));
			t0 = R([t2.0, t3.0, t4.0, t5.0, t6.0, t7.0, t8.0, t9.0, t2.1, t3.1, t4.1, t5.1, t6.1, t7.1, t8.1, t9.1]);
		} else {
			let mut t10 = Z16;
			if ((x1if) as u64) + 31 * ((x1is) as u64) <= u32::MAX as u64 && all(&live) {
				let t11 = (arg0.wrapping_add(x1b as usize) as *const u8).add((x1if as usize) * 1);
				let t12 = (x1is as usize) * 1;
				t10 = ldj_u64(|j| t11.add(j * t12) as *const u8);
			} else {
				let t13: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1if), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(x1is))));
				let t14 = ix_on(live, t13);
				t10 = ld_u64(arg0.wrapping_add(x1b as usize) as *const u8, t14, 1);
			}
			t0 = t10;
		}
		res = t0;
		return res;
	}
	if ((x2) == (4u32)) {
		let t15: R<8>;
		if (x1is) == 4u32 && ((x1if) as u64) + 31 * ((x1is) as u64) <= u32::MAX as u64 && all(&live) {
			let t16 = (arg0.wrapping_add(x1b as usize) as *const u8).add((x1if as usize) * 1);
			t15 = R(core::array::from_fn(|r| vld1q_u32((t16 as *const u32).add(4 * r))));
		} else {
			let mut t17 = Z8;
			if ((x1if) as u64) + 31 * ((x1is) as u64) <= u32::MAX as u64 && all(&live) {
				let t18 = (arg0.wrapping_add(x1b as usize) as *const u8).add((x1if as usize) * 1);
				let t19 = (x1is as usize) * 1;
				t17 = ldj_u32(|j| t18.add(j * t19) as *const u8);
			} else {
				let t20: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1if), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(x1is))));
				let t21 = ix_on(live, t20);
				t17 = ld_u32(arg0.wrapping_add(x1b as usize) as *const u8, t21, 1);
			}
			t15 = t17;
		}
		res = cat_w(lo(t15), Z8);
		return res;
	}
	if ((x2) == (2u32)) {
		let t22: R<8>;
		if (x1is) == 2u32 && ((x1if) as u64) + 31 * ((x1is) as u64) <= u32::MAX as u64 && all(&live) {
			let t23 = (arg0.wrapping_add(x1b as usize) as *const u8).add((x1if as usize) * 1);
			t22 = R(core::array::from_fn(|r| vmovl_u16(vld1_u16((t23 as *const u16).add(4 * r)))));
		} else {
			let mut t24 = Z8;
			if ((x1if) as u64) + 31 * ((x1is) as u64) <= u32::MAX as u64 && all(&live) {
				let t25 = (arg0.wrapping_add(x1b as usize) as *const u8).add((x1if as usize) * 1);
				let t26 = (x1is as usize) * 1;
				t24 = ldj_u16(|j| t25.add(j * t26) as *const u8);
			} else {
				let t27: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1if), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(x1is))));
				let t28 = ix_on(live, t27);
				t24 = ld_u16(arg0.wrapping_add(x1b as usize) as *const u8, t28, 1);
			}
			t22 = t24;
		}
		res = cat_w(lo(t22), Z8);
		return res;
	}
	if ((x2) == (1u32)) {
		let t29: R<8>;
		if (x1is) == 1u32 && ((x1if) as u64) + 31 * ((x1is) as u64) <= u32::MAX as u64 && all(&live) {
			let t30 = (arg0.wrapping_add(x1b as usize) as *const u8).add((x1if as usize) * 1);
			let t31 = vmovl_u8(vld1_u8(t30.add(0)));
			let t32 = vmovl_u8(vld1_u8(t30.add(8)));
			let t33 = vmovl_u8(vld1_u8(t30.add(16)));
			let t34 = vmovl_u8(vld1_u8(t30.add(24)));
			t29 = R([vmovl_u16(vget_low_u16(t31)), vmovl_u16(vget_high_u16(t31)), vmovl_u16(vget_low_u16(t32)), vmovl_u16(vget_high_u16(t32)), vmovl_u16(vget_low_u16(t33)), vmovl_u16(vget_high_u16(t33)), vmovl_u16(vget_low_u16(t34)), vmovl_u16(vget_high_u16(t34))]);
		} else {
			let mut t35 = Z8;
			if ((x1if) as u64) + 31 * ((x1is) as u64) <= u32::MAX as u64 && all(&live) {
				let t36 = (arg0.wrapping_add(x1b as usize) as *const u8).add((x1if as usize) * 1);
				let t37 = (x1is as usize) * 1;
				t35 = ldj_u8(|j| t36.add(j * t37) as *const u8);
			} else {
				let t38: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1if), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(x1is))));
				let t39 = ix_on(live, t38);
				t35 = ld_u8(arg0.wrapping_add(x1b as usize) as *const u8, t39, 1);
			}
			t29 = t35;
		}
		res = cat_w(lo(t29), Z8);
		return res;
	}
	let t40: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1if), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(x1is))));
	let t41: R<8> = lo(t40);
	let t42 = splat64(x1b.wrapping_add((arg0 as usize as u64) as usize) as usize as u64) + cat_w(t41, Z8);
	let t43 = splat(7u32);
	let t44 = lo(t42) & t43;
	let t45: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1if), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(x1is))));
	let t46: R<8> = lo(t45);
	let t47 = splat64(arg0.wrapping_add(x1b as usize) as usize as u64) + cat_w(t46, Z8);
	let t48 = cat_w(lo(t47), hi(t47));
	let t49: R<8> = lo(t44);
	x3 = t48 - cat_w(t49, Z8);
	let t50 = addrs_w(x3, live);
	let t51: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1if), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(x1is))));
	let t52: R<8> = lo(t51);
	let t53 = splat64(x1b.wrapping_add((arg0 as usize as u64) as usize) as usize as u64) + cat_w(t52, Z8);
	let t54 = lo(t53) & t43;
	let t55 = splat(8u32);
	x4 = t54 * t55;
	let t56 = ldj_u64(|j| (t50[j] as *const u8) as *const u8);
	let t57: R<8> = lo(x4);
	x5 = shrv64(t56, t57);
	let t58 = Z8;
	let t59 = cne_r(x4, t58);
	let t60 = splat(x2.wrapping_mul(8u32));
	let t61 = x4 + t60;
	let t62 = splat(64u32);
	let t63 = cgt_r(t61, t62);
	let t64 = t59 & t63;
	let mut t65 = Z16;
	let t66 = live & t64;
	let t67 = live & !t64;
	{
		let t68 = x3 + splat64(1u64.wrapping_mul(8u64));
		let t69: [usize; 32] = core::array::from_fn(|j| t50[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		let t70 = ldj_u64(|j| (t69[j] as *const u8) as *const u8);
		let t71 = t62 - x4;
		let t72: R<8> = lo(t71);
		let t73 = shlv64(t70, t72);
		let t74 = x5 | t73;
		t65 = bsl_w(t66, t74, t65);
	}
	{
		t65 = bsl_w(t67, x5, t65);
	}
	res = t65;
	return res;
}

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn parent_step_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	let arg0: *const u8 = (*argv.add(0) as *const *const u8).read_unaligned();
	let arg1: *const u8 = (*argv.add(1) as *const *const u8).read_unaligned();
	let arg2: *const u8 = (*argv.add(2) as *const *const u8).read_unaligned();
	let x3: *const u8 = *argv.add(3);
	let arg4: *const u8 = (*argv.add(4) as *const *const u8).read_unaligned();
	let x5: u32 = (*argv.add(5) as *const u32).read_unaligned();
	let mut t463: bool = !arg4.is_null();
	if t463 {
		let mut t464: bool = l.group[0] >= (arg4.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		if !t464 {
			t464 = l.group[1] >= (arg4.wrapping_add((x5.wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		let mut t465: bool = t464;
		if !t465 {
			t465 = l.group[2] >= (arg4.wrapping_add((x5.wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		t463 = t465;
	}
	if t463 {
		return;
	}
	let mut lid0 = 0u32;
	while lid0 + 32 <= n {
		let mut live = splat(u32::MAX);
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1r2sg_f(l, lid0, arg0, arg1, arg2, x3);
		}
		lid0 += 32;
	}
	if lid0 < n {
		// Lanes part: the group's last threads, those under `n`.
		let t466: R<8> = R(core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n))));
		let mut live = t466;
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1r2sg_p(l, lid0, live, arg0, arg1, arg2, x3);
		}
	}
}
