//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ix_less`.
pub(super) unsafe fn i11bbe39578065538(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(20usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(28usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a4: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a5: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a6: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
    let a7: u32 = (x0.wrapping_add(24usize) as *const u32).read_unaligned();
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6, mut x8, mut x11, mut x12] = [Z2; 7];
	let [mut x9, mut x10] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let mut t1x = [0u32; 8];
	let mut t1y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t1x.as_mut_ptr().add(4 * r), x1[r]); vst1q_u32(t1y.as_mut_ptr().add(4 * r), t0[r]); }
	for j in 0..8 { t1x[j] = (t1x[j] as u32).checked_div(t1y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t1x.as_ptr().add(0)), vld1q_u32(t1x.as_ptr().add(4))]);
	let mut t2x = [0u32; 8];
	let mut t2y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t2x.as_mut_ptr().add(4 * r), x2[r]); vst1q_u32(t2y.as_mut_ptr().add(4 * r), t0[r]); }
	for j in 0..8 { t2x[j] = (t2x[j] as u32).checked_div(t2y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t2x.as_ptr().add(0)), vld1q_u32(t2x.as_ptr().add(4))]);
	let t3 = cne_r(x3, x4);
	let t4 = live & t3;
	{
		let t5 = clt_r(x3, x4);
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = splat(a1);
		let t7 = cge_r(x3, t6);
		let t8 = live & t7;
		if any(&t8) {
			let t9 = splat(120u32);
			let t10 = x3 * t9;
			let t11 = splat(a2);
			x5 = t11 + t10;
			let t12 = Z2;
			let t13 = x5 + t12;
			let t14 = ix_on(t8, t13);
			x6 = ld_u32(a3 as *const u8, t14, 1);
			x7 = 0u32;
			let mut t15 = t8;
			loop {
				let t16 = splat(x7);
				let t17 = clt_r(t16, x6);
				t15 = t15 & t17;
				if !any(&t15) { break; }
				let t18 = ix_on(t15, x5);
				x8 = ld_u16(a3.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x7) as u64) as usize) as *const u8, t18, 1);
				let mut t19x = [0u32; 8];
				let mut t19y = [0u32; 8];
				for r in 0..2 { vst1q_u32(t19x.as_mut_ptr().add(4 * r), x1[r]); vst1q_u32(t19y.as_mut_ptr().add(4 * r), t0[r]); }
				for j in 0..8 { t19x[j] = (t19x[j] as u32).checked_rem(t19y[j] as u32).unwrap_or(0) as u32; }
				let t20: R<2> = R([vld1q_u32(t19x.as_ptr().add(0)), vld1q_u32(t19x.as_ptr().add(4))]);
				let t21: R<4>;
				let t22 = bits(&t15);
				if t22.count_ones() <= 2 {
					let t23 = words2(t20);
					let t24 = words2(x8);
					let mut t25 = [0u32; 16];
					let mut t26 = t22;
					while t26 != 0 {
						let j = t26.trailing_zeros() as usize;
						t26 &= t26 - 1;
						let t27 = i2a7d88ba22bba310(l, lid0, splat(u32::MAX), a3, a4, t23[j], t24[j]);
						t25[j] = vgetq_lane_u32::<0>(t27[0]);
						t25[8 + j] = vgetq_lane_u32::<0>(t27[2]);
					}
					t21 = regs4(t25);
				} else {
					let t28 = splat64(a3 as usize as u64);
					let t29 = splat(a4);
					t21 = i947fcedc5fa78b41(l, lid0, t15, t28, t29, t20, x8);
				}
				x9 = t21;
				let mut t30x = [0u32; 8];
				let mut t30y = [0u32; 8];
				for r in 0..2 { vst1q_u32(t30x.as_mut_ptr().add(4 * r), x2[r]); vst1q_u32(t30y.as_mut_ptr().add(4 * r), t0[r]); }
				for j in 0..8 { t30x[j] = (t30x[j] as u32).checked_rem(t30y[j] as u32).unwrap_or(0) as u32; }
				let t31: R<2> = R([vld1q_u32(t30x.as_ptr().add(0)), vld1q_u32(t30x.as_ptr().add(4))]);
				let t32: R<4>;
				let t33 = bits(&t15);
				if t33.count_ones() <= 2 {
					let t34 = words2(t31);
					let t35 = words2(x8);
					let mut t36 = [0u32; 16];
					let mut t37 = t33;
					while t37 != 0 {
						let j = t37.trailing_zeros() as usize;
						t37 &= t37 - 1;
						let t38 = i2a7d88ba22bba310(l, lid0, splat(u32::MAX), a3, a4, t34[j], t35[j]);
						t36[j] = vgetq_lane_u32::<0>(t38[0]);
						t36[8 + j] = vgetq_lane_u32::<0>(t38[2]);
					}
					t32 = regs4(t36);
				} else {
					let t39 = splat64(a3 as usize as u64);
					let t40 = splat(a4);
					t32 = i947fcedc5fa78b41(l, lid0, t15, t39, t40, t31, x8);
				}
				x10 = t32;
				let t41 = ne64(x9, x10);
				let t42 = t15 & t41;
				{
					let t43 = lt64s(x9, x10);
					res = bsl_r(t42, t43, res);
					live = live & !t42;
				}
				let t44 = t15 & live;
				let t45 = x7;
				x7 = x7.wrapping_add(1u32);
				t15 = t15 & live;
			}
			let t46 = t8 & live;
			if any(&t46) {
				let t47 = clt_r(x1, x2);
				res = bsl_r(t46, t47, res);
				live = live & !t46;
			}
		}
		if any(&live) {
			let t48 = splat(8u32);
			let t49 = t48 * x1;
			let t50 = splat(a6);
			let t51 = t50 + t49;
			let t52 = ix_on(live, t51);
			let t53 = ld_u64(a5 as *const u8, t52, 1);
			let t54: R<2> = lo(t53);
			let t55 = splat(a7);
			x11 = t54 & t55;
			let t56 = t48 * x2;
			let t57 = t50 + t56;
			let t58 = ix_on(live, t57);
			let t59 = ld_u64(a5 as *const u8, t58, 1);
			let t60: R<2> = lo(t59);
			x12 = t60 & t55;
			let t61 = cne_r(x11, x12);
			let t62 = live & t61;
			{
				let t63 = clt_r(x11, x12);
				res = bsl_r(t62, t63, res);
				live = live & !t62;
			}
			if any(&live) {
				let t64 = clt_r(x1, x2);
				res = bsl_r(live, t64, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `clif_rel_group`.
pub(super) unsafe fn i121ee0d20bc50bf1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: u32, x3: R<4>) -> R<4> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
	let [mut x6, mut x7, mut x9, mut x10, mut x13, mut x14, mut x17, mut x19, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34] = [Z2; 21];
	let [mut x8, mut x18, mut x35, mut x36, mut x37, mut x38, mut x39] = [Z4; 7];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	let t0 = Z2;
	x6 = t0;
	x7 = t0;
	x8 = splat64(0u64);
	x4 = x1;
	x5 = x2;
	x6 = lo(x3);
	let t1 = x0 + splat64(x4.wrapping_add(112u32) as u64);
	x9 = lda_u32(t1, live);
	x10 = x9;
	x11 = x4.wrapping_add(112u32);
	x12 = x11 & (18446744073709551608u64 as u32);
	let t2 = splat(8u32);
	x13 = x10 * t2;
	let t3 = splat(x12);
	x14 = t3 + x13;
	x15 = x5;
	x16 = x15.wrapping_mul(120u32);
	let t4 = splat(x16);
	x7 = x14 + t4;
	let t5 = splat(36u32);
	let t6 = x7 + t5;
	let t7: R<2> = lo(t6);
	let t8 = x0 + cat_w(t7, Z2);
	x17 = lda_u32(t8, live);
	x18 = cat_w(lo(x17), Z2);
	let t9 = eq64(x18, splat64(0u64));
	x19 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t9[r])));
	let t10 = splat(0i32 as u32);
	let t11 = cne_r(x19, t10);
	let t12 = live & t11;
	{
		x20 = 0u64;
		x21 = x20;
		let t13 = splat64(x21);
		x8 = bsl_w(t12, t13, x8);
	}
	let t14 = live & !t11;
	{
		let t15 = splat(24u32);
		let t16 = x7 + t15;
		let t17: R<2> = lo(t16);
		let t18 = x0 + cat_w(t17, Z2);
		x22 = lda_u32(t18, t14);
		x23 = x6 & x22;
		let t19 = splat(32u32);
		let t20 = x7 + t19;
		let t21: R<2> = lo(t20);
		let t22 = x0 + cat_w(t21, Z2);
		x24 = lda_u32(t22, t14);
		x25 = x24;
		x26 = x7 + t19;
		let t23 = splat(18446744073709551612u64 as u32);
		x27 = x26 & t23;
		let t24 = splat(4u32);
		x28 = x25 * t24;
		x29 = x27 + x28;
		let t25: R<2>;
		if ((2u32) < (32u32)) {
			t25 = R(core::array::from_fn(|r| vshlq_u32(x23[r], vdupq_n_s32((2u32 & 31) as i32))));
		} else {
			t25 = t0;
		}
		x30 = t25;
		x31 = x29 + x30;
		let t26: R<2> = lo(x31);
		let t27 = x0 + cat_w(t26, Z2);
		x32 = lda_u32(t27, t14);
		let t28 = x31 + t24;
		let t29: R<2> = lo(t28);
		let t30 = x0 + cat_w(t29, Z2);
		x33 = lda_u32(t30, t14);
		x34 = x33 - x32;
		x35 = cat_w(lo(x32), Z2);
		x36 = shl64(x35, 32u64 as u32);
		x37 = cat_w(lo(x34), Z2);
		x38 = x36 | x37;
		x39 = x38;
		x8 = bsl_w(t14, x39, x8);
	}
	res = x8;
	return res;
}

/// `house_hash_items_inner`.
pub(super) unsafe fn i12fdeff152473ef0(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i2dbcbc73de655b8f(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
					let t17 = bits(&t14);
					if t17.count_ones() <= 2 {
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = i89e4729458b60a54(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i89e4729458b60a54(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t31[j]);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t34 = bits(&live);
			let mut t35 = t34;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `cache_order`.
#[inline]
pub(super) unsafe fn i131a5e37e2071bfb(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: *const u8) -> u32 {
    let a0: u32 = (x2.wrapping_add(96usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = i4cdfbbebd37ec974(l, lid0, live, x0, x1, a0, x2.wrapping_add(80usize));
	return res;
}

/// `k0_pass_scan_items_n`.
#[inline]
pub(super) unsafe fn i131cb315b1b13886(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `consolidate_ranks_inner`.
pub(super) unsafe fn i133c9f80ee2ad899(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let mut live = splat(u32::MAX);
	x8 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i3582eea3a10c77e6(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		let t11 = i2d77f76d95ae4c9c(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = if7a3e79a2d9d955d(l, lid0, live, t12, t15);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = ix_on(live, t13);
		let t19 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t18, 40);
		let t20 = i47b8dec055706346(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t21 = ix_on(live, t13);
		let t22 = ld_u32((t20.as_ptr() as *const u8) as *const u8, t21, 208);
		let t23 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t24 = t22 * t23;
		let t25 = i2e024f5d6ef61a6d(l, lid0, live, t17, t19, t24);
		let t26 = ix_on(live, t13);
		let t27 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t26, 64);
		let t28 = t27 + splat64(20u64);
		let t29 = lda_u32(t28, live);
		let t30 = clt_r(t0, t29);
		let t31 = live & t30;
		if any(&t31) {
			i46938fc367b327c3(l, lid0, t31, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, t25.as_ptr() as *const u8, 0u32, x13, x10);
		}
		let t32 = i64061235876550ca(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t33 = clt_r(t0, t32);
		let t34 = live & t33;
		if any(&t34) {
			let t35 = ix_on(t34, t13);
			let t36 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t35, 64);
			let t37 = ix_on(t34, t13);
			let t38 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t37, 64);
			let t39 = i4b04de308366e025(l, lid0, t34, t16.as_ptr() as *const u8, 0u32);
			let t40: R<2>;
			let t41 = bits(&t34);
			if t41.count_ones() <= 2 {
				let mut t42 = [0u32; 8];
				let mut t43 = t41;
				while t43 != 0 {
					let j = t43.trailing_zeros() as usize;
					t43 &= t43 - 1;
					let t44: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t45 = i09079509f58307b1(l, lid0, splat(u32::MAX), t44);
					t42[j] = t45;
				}
				t40 = regs2(t42);
			} else {
				t40 = i64061235876550ca(l, lid0, t34, t16.as_ptr() as *const u8, 0u32);
			}
			let t46: R<2>;
			let t47 = bits(&t34);
			if t47.count_ones() <= 2 {
				let t48 = words2(t40);
				let mut t49 = [0u32; 8];
				let mut t50 = t47;
				while t50 != 0 {
					let j = t50.trailing_zeros() as usize;
					t50 &= t50 - 1;
					let t51: *const u8 = ((t39.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					let t52 = i60602e4611bc1d82(l, lid0, t51, t48[j], x10.wrapping_add(j as u32));
					t49[j] = t52;
				}
				t46 = regs2(t49);
			} else {
				t46 = i8e4fe1c72b7f27c6(l, lid0, t34, t39.as_ptr() as *const u8, 0u32, t40, x10);
			}
			let t53 = splat(4u32);
			let t54 = t53 * t46;
			let t55 = t38 + t54;
			let t56: R<2> = lo(t55);
			let t57 = t36 + cat_w(t56, Z2);
			sta_u32(t57, t34, t0);
		}
		let t58 = i47b8dec055706346(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t59 = ix_on(live, t13);
		let t60 = ld_u32((t58.as_ptr() as *const u8) as *const u8, t59, 208);
		let t61 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t62 = t60 * t61;
		let t63 = clt_r(t0, t62);
		let t64 = live & t63;
		if any(&t64) {
			let t65 = ix_on(t64, t13);
			let t66 = ld_u64((t25.as_ptr() as *const u8) as *const u8, t65, 40);
			let t67 = ix_on(t64, t13);
			let t68 = ld_u32((t25.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t67, 40);
			let t69 = i6111554c931ebeae(l, lid0, t64, t11.as_ptr() as *const u8, 0u32, x13);
			let t70 = ie163fb6465bba791(l, lid0, t64, t25.as_ptr() as *const u8, 0u32, t69.as_ptr() as *const u8, 0u32, x13);
			let t71 = i47b8dec055706346(l, lid0, t64, t11.as_ptr() as *const u8, 0u32);
			let t72 = ix_on(t64, t13);
			let t73 = ld_u32((t71.as_ptr() as *const u8) as *const u8, t72, 208);
			let t74: R<2>;
			let t75 = bits(&t64);
			if t75.count_ones() <= 2 {
				let mut t76 = [0u32; 8];
				let mut t77 = t75;
				while t77 != 0 {
					let j = t77.trailing_zeros() as usize;
					t77 &= t77 - 1;
					let t78: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t79 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t78);
					t76[j] = t79;
				}
				t74 = regs2(t76);
			} else {
				t74 = i85c279888c4e1613(l, lid0, t64, t16.as_ptr() as *const u8, 0u32);
			}
			let t80 = t73 * t74;
			let t81: R<2>;
			let t82 = bits(&t64);
			if t82.count_ones() <= 2 {
				let t83 = words2(t80);
				let mut t84 = [0u32; 8];
				let mut t85 = t82;
				while t85 != 0 {
					let j = t85.trailing_zeros() as usize;
					t85 &= t85 - 1;
					let t86: *const u8 = ((t70.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t87 = i78b956caade10d74(l, lid0, t86, t83[j], x10.wrapping_add(j as u32));
					t84[j] = vgetq_lane_u32::<0>(t87[0]);
				}
				t81 = regs2(t84);
			} else {
				t81 = i96e03ca2a4bc1b1e(l, lid0, t64, t70.as_ptr() as *const u8, 0u32, t80, x10);
			}
			let t88 = splat(4u32);
			let t89 = t88 * t81;
			let t90 = t68 + t89;
			let t91: R<2> = lo(t90);
			let t92 = t66 + cat_w(t91, Z2);
			sta_u32(t92, t64, t0);
		}
	}
}

/// `phase_ranges`.
pub(super) unsafe fn i135d85f188c0fbce(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: i64 = 0;
	let mut x8: i64 = 0;
	let mut x9: u32 = 0;
	let mut x10: i64 = 0;
	let mut x11: i64 = 0;
	let mut x12: u32 = 0;
	let mut live = splat(u32::MAX);
	x4 = 0u32;
	x5 = x3;
	x6 = 0u32;
	loop {
		if !(x5 >= (x2.wrapping_add(12usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) { break; }
		x6 = x6.wrapping_add((x2.wrapping_add(12usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_mul((x2.wrapping_add(24usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		x5 = x5.wrapping_sub((x2.wrapping_add(12usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	x6 = x6.wrapping_add(x5.wrapping_mul((x2.wrapping_add(24usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
	x7 = 9223372036854775807i64;
	x8 = (-9223372036854775807i64).wrapping_sub(1i64);
	x9 = 0u32;
	loop {
		if !(x9 < (x2.wrapping_add(24usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) { break; }
		x10 = (a0.wrapping_add((a1.wrapping_add(16u32.wrapping_mul(x6.wrapping_add(x9))) as u64) as usize) as *const i64).read_unaligned();
		x11 = (a0.wrapping_add((a1.wrapping_add(16u32.wrapping_mul(x6.wrapping_add(x9))).wrapping_add(8u32) as u64) as usize) as *const i64).read_unaligned();
		let t1: i64;
		if ((x10) < (x7)) {
			t1 = x10;
		} else {
			t1 = x7;
		}
		x7 = t1;
		let t2: i64;
		if ((x11) > (x8)) {
			t2 = x11;
		} else {
			t2 = x8;
		}
		x8 = t2;
		let t3 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t4: u32 = (x2.wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(120u32);
	x12 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x0, t4, 8u32);
	(x0.wrapping_add((x12.wrapping_add(16u32.wrapping_mul(x5)) as u64) as usize) as *mut i64).write_unaligned(x7);
	(x0.wrapping_add((x12.wrapping_add(16u32.wrapping_mul(x5)).wrapping_add(8u32) as u64) as usize) as *mut i64).write_unaligned(x8);
}

/// `merge_digests_items_n`.
pub(super) unsafe fn i13676330881ef17f(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i967e50dd4d3dab34(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i9aad7ab56b3e501b(l, lid0, live, t1, x6_36);
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i09079509f58307b1(l, lid0, live, t2.as_ptr());
		t4 = t5.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	}
	res = t4;
	return res;
}

/// `rr_field`.
#[inline]
pub(super) unsafe fn i13b170812632ec14(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i0d21aa6378918d48(l, lid0, live, x0, x1);
	let t1 = splat(!2147483648u32);
	let t2 = t0 & t1;
	res = R(core::array::from_fn(|r| vshlq_u32(t2[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	return res;
}

/// `k0_is_statement`.
pub(super) unsafe fn i13e1e18efaed6f01(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1);
	let t1 = Z2;
	let t2 = cne_r(t0, t1);
	let t3 = live & t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i59cace9e381a416e(l, lid0, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1.wrapping_add(j as u32));
				t7[j] = vgetq_lane_u32::<0>(t9[0]);
			}
			t5 = regs2(t7);
		} else {
			t5 = i403edef34396ad28(l, lid0, t3, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
		}
		let t10 = ceq_r(t5, t1);
		t4 = bsl_r(t3, t10, t4);
	}
	let t11 = live & t4;
	let mut t12: R<2> = t4;
	if any(&t11) {
		let t13: R<2>;
		let t14 = bits(&t11);
		if t14.count_ones() <= 2 {
			let mut t15 = [0u32; 8];
			let mut t16 = t14;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = i634a554b1170625f(l, lid0, splat(u32::MAX), x0, x1.wrapping_add(j as u32));
				t15[j] = vgetq_lane_u32::<0>(t17[0]);
			}
			t13 = regs2(t15);
		} else {
			let t18 = splat64(x0 as usize as u64);
			t13 = i221d7c11e4a5eef4(l, lid0, t11, t18, t0);
		}
		t12 = bsl_r(t11, t13, t12);
	}
	res = t12;
	return res;
}

/// `merge_rowsout_items_inner`.
pub(super) unsafe fn i13e943cde43dbf71(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i2dbcbc73de655b8f(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
					let t17 = bits(&t14);
					if t17.count_ones() <= 2 {
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = i31f092d0a42d9ef8(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i31f092d0a42d9ef8(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t31[j]);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t34 = bits(&live);
			let mut t35 = t34;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `consolidate_passes_inner`.
pub(super) unsafe fn i13fba108e9708a1f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let [mut x12_16, mut x12_20] = [Z2; 2];
	let mut x12_0 = Z4;
	let mut live = splat(u32::MAX);
	x8 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i3582eea3a10c77e6(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		let t11 = i2d77f76d95ae4c9c(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = if7a3e79a2d9d955d(l, lid0, live, t12, t15);
		let t17 = ix_on(live, t13);
		x12_0 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t17, 64);
		let t18 = addrs_w(x12_0, live);
		let t19 = ix_on(live, t13);
		x12_16 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16) as *const u8, t19, 64);
		let t20 = ix_on(live, t13);
		x12_20 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(20) as *const u8, t20, 64);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t21 = ix_on(live, t13);
		let t22 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t21, 40);
		ib2ec2927703d1034(l, lid0, live, t11.as_ptr() as *const u8, 0u32, x12_0, 12u32, x12_0, x12_16, x12_20, t22, x10);
	}
}

/// `ukl_atomic_cas`.
#[inline]
pub(super) unsafe fn i141511a9b46e88c6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = words4(x0);
	let t1 = words2(x1);
	let t2 = words2(x2);
	let mut t3 = [0u32; 8];
	let t4 = words2(live);
	for j in 0..8 { if t4[j] != 0 { t3[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).compare_exchange(t1[j] as u32, t2[j] as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	return res;
}

/// `refuse`.
#[inline]
pub(super) unsafe fn i146bee5e3689b34e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut live = k;
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(8u64);
	let t4 = Z2;
	let t5 = splat(x1);
	let t6 = i141511a9b46e88c6(l, lid0, live, t3, t4, t5);
}

/// `kill_place_pass`.
pub(super) unsafe fn i147b1cfd5e92e517(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: R<2>, x7: u32) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x8 = ice860f928a9372d0(l, lid0, live, x1, x2, x4, x5);
	x9 = ic69443f126937187(l, lid0, live, x1, x2, x4, x5);
	let t0: R<2>;
	if (4u32) == 4u32 && ((x7.wrapping_mul(4u32).wrapping_add(x8)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x3 as *const u8).add((x7.wrapping_mul(4u32).wrapping_add(x8) as usize) * 1);
		t0 = R(core::array::from_fn(|r| vld1q_u32((t1 as *const u32).add(4 * r))));
	} else {
		let mut t2 = Z2;
		if ((x7.wrapping_mul(4u32).wrapping_add(x8)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t3 = (x3 as *const u8).add((x7.wrapping_mul(4u32).wrapping_add(x8) as usize) * 1);
			let t4 = (4u32 as usize) * 1;
			t2 = ldj_u32(|j| t3.add(j * t4) as *const u8);
		} else {
			let t5: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x7.wrapping_mul(4u32).wrapping_add(x8)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t6 = ix_on(live, t5);
			t2 = ld_u32(x3 as *const u8, t6, 1);
		}
		t0 = t2;
	}
	let t7 = i07cfd53633e74169(l, lid0, live, x0, x3, x8, x6, (x1.wrapping_add((x2 as u64) as usize) as *const u32).read_unaligned(), x7);
	let t8 = splat(4u32);
	let t9 = t8 * t7;
	let t10 = splat(x9);
	let t11 = t10 + t9;
	let t12 = words2(t11);
	stj_u32(live, t0, |j| (x3 as *mut u8).add(t12[j] as usize * 1));
}

/// `merge_count_items_n`.
pub(super) unsafe fn i1480b0723c931e8a(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_12: u32 = 0;
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i967e50dd4d3dab34(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i9aad7ab56b3e501b(l, lid0, live, t1, x6_36);
	x7_12 = (t2.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = x7_12;
	return res;
}

/// `semi_change_header_inner`.
pub(super) unsafe fn i148d731f91f8796d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut live = splat(u32::MAX);
	x8 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i3582eea3a10c77e6(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		if ((((((arg2.wrapping_add(56usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg2.wrapping_add(8usize) as *const u64).read_unaligned() as u32);
			i73421e08a0bddd8a(l, lid0, live, t11, t12);
			let t13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t14 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t13, (t14.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(56usize) as *const u32).read_unaligned()).wrapping_shr((1u32) as u32)) & (1u32))) != 0) {
			let t15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t15.wrapping_add(344usize) as *mut u32).write_unaligned(1u32);
			let t16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t16.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t17.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t18 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t18.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t19 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t19.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t20 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t20.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t21 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t21.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t22 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t22.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t23 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t23.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t24 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t24.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t25 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t25.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t26 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t26.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t27 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t27.wrapping_add(392usize) as *mut u32).write_unaligned(0u32);
			let t28 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t28.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t29 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t29.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t30 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t30.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t31 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t31.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t32 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t32.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t33 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t33.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t34 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t34.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t35 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t35.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t36 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t36.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t37 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t37.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t38 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t38.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t39 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t39.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t40 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t40.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t41 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t41.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t42 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t42.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t43 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t43.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t44 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t44.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t45 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t45.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t46 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t46.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t47 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t48 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t47, (t48.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `ukl_sg_shuffle_up_u64`.
pub(super) unsafe fn i149db4536e109112(l: &Launch, lid0: u32, x0: R<4>, x1: u32) -> R<4> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z4;
	let t0: R<2> = lo(x0);
	x2 = if6a0d53e184e9146(l, lid0, splat(u32::MAX), t0, x1);
	let t1 = shr64(x0, 32u64 as u32);
	let t2: R<2> = lo(t1);
	x3 = if6a0d53e184e9146(l, lid0, splat(u32::MAX), t2, x1);
	let t3: R<2> = lo(x3);
	let t4 = shl64(cat_w(t3, Z2), 32u64 as u32);
	let t5: R<2> = lo(x2);
	res = t4 | cat_w(t5, Z2);
	return res;
}

/// `rel_start`.
#[inline]
pub(super) unsafe fn i155e2e3d3c310fd2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	return res;
}

/// `merge_xpasses_more`.
pub(super) unsafe fn i161cfb8900a7fd68(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: bool = false;
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = i967e50dd4d3dab34(l, lid0, splat(u32::MAX), arg0, x1, x2, 0i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i9aad7ab56b3e501b(l, lid0, splat(u32::MAX), t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, splat(u32::MAX), t2.as_ptr());
	if t3 {
		res = 0i32 != 0;
		return res;
	}
	let t4 = i09079509f58307b1(l, lid0, splat(u32::MAX), t2.as_ptr());
	x9 = i0ae9de9c8bf4cb17(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t4);
	let t5 = i7175223e6453d0d0(l, lid0, splat(u32::MAX), t0.as_ptr());
	let t6 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t2.as_ptr());
	x10 = i0ae9de9c8bf4cb17(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t5.as_ptr() as *const u32).read_unaligned().wrapping_mul(t6));
	let mut t7: bool = x9;
	if !t7 {
		t7 = x10;
	}
	res = t7;
	return res;
}

/// `member_kills`.
pub(super) unsafe fn i171bd046daf53cb3(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = i68b006ce929d78cb(l, lid0, t5, x0b, x0i, x1b, x1i, x3);
		let t8 = splat(0i32 as u32);
		let t9: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t7[r]), vreinterpretq_s32_u32(t8[r]))));
		let t10: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t9[r])));
		t4 = bsl_r(t5, t10, t4);
	}
	if any(&t6) {
		let t11 = i2479ca07a84346ca(l, lid0, t6, x0b, x0i, x2, x3);
		let t12: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t11[r])));
		t4 = bsl_r(t6, t12, t4);
	}
	res = tst_r(t4, t4);
	return res;
}

/// `delta_wide`.
#[inline]
pub(super) unsafe fn i17446045e25d06db(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8) -> *const u8 {
    let a0: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: *const u8 = core::ptr::null();
	res = arg5.wrapping_add((a0.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize).wrapping_add((a1.wrapping_mul(36u32) as u64).wrapping_mul(4u64) as usize);
	return res;
}

/// `rr_extra`.
#[inline]
pub(super) unsafe fn i176c03e5c862d92c(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ie6b064f2456bffec(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(2147483648u32);
	let t2 = t0 & t1;
	let t3 = Z2;
	res = cne_r(t2, t3);
	return res;
}

/// `delta_net_of`.
pub(super) unsafe fn i177519f1a7b98730(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: R<2>, x2: R<2>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: *const u8 = core::ptr::null();
	let mut x6: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x8, mut x9] = [Z2; 3];
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = ix_on(t0, x1i);
		let t2 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t1, 80);
		let t3 = splat(x4);
		let t4 = clt_r(t3, t2);
		t0 = t0 & t4;
		if !any(&t0) { break; }
		let t5 = splat(x4);
		let t6 = i353369b2df070abb(l, lid0, t0, x1b, x1i, x2, t5);
		let t7: R<4>;
		let t8 = bits(&t0);
		if t8.count_ones() <= 2 {
			let t9 = words4(x3);
			let t10 = words4(t6);
			let mut t11 = [0u32; 16];
			let mut t12 = t8;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i643aab572f1ef094(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t9[8 + j] as u64) << 32 | t9[j] as u64, (t10[8 + j] as u64) << 32 | t10[j] as u64);
				let t14: u64 = t13;
				t11[j] = t14 as u32;
				t11[8 + j] = (t14 >> 32) as u32;
			}
			t7 = regs4(t11);
		} else {
			let t15 = splat64(0u64);
			t7 = icc0936314fd6ce59(l, lid0, t0, t15, 0u32, x3, t6);
		}
		x3 = bsl_w(t0, t7, x3);
		let t16 = t0 & live;
		let t17 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t18 = splat64(0u64);
	let t19 = splat64(24301u64);
	x3 = icc0936314fd6ce59(l, lid0, live, t18, 0u32, x3, t19);
	x5 = i72350347cc867eff(l, lid0, live, a0);
	x6 = (a0.wrapping_add(632usize) as *const u32).read_unaligned();
	let t20: R<2> = lo(x3);
	let t21 = splat(x6);
	x7 = t20 & t21;
	let mut t22 = live;
	loop {
		let t23 = splat(if true { u32::MAX } else { 0 });
		t22 = t22 & t23;
		if !any(&t22) { break; }
		let t24: R<2>;
		let t25 = bits(&t22);
		if t25.count_ones() <= 2 {
			let t26 = words2(x7);
			let mut t27 = [0u32; 8];
			let mut t28 = t25;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = icb00ca30815f117c(l, lid0, splat(u32::MAX), (x5 as *const u8).wrapping_add((t26[j] as usize).wrapping_mul(4)));
				t27[j] = t29;
			}
			t24 = regs2(t27);
		} else {
			let t30: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
			let t31: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
			let t32 = cat_w(t30, t31);
			let t33 = splat64(x5 as usize as u64) + t32;
			let t34 = cat_w(lo(t33), hi(t33));
			t24 = ib6e985dd9d3ad122(l, lid0, t22, t34);
		}
		x8 = t24;
		let t35 = Z2;
		let t36 = ceq_r(x8, t35);
		let t37 = t22 & t36;
		{
			let t38 = splat(0i32 as u32);
			res = bsl_r(t37, t38, res);
			live = live & !t37;
		}
		let t39 = t22 & live;
		if any(&t39) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t40 = t39;
			loop {
				let t41 = ix_on(t40, x1i);
				let t42 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t41, 80);
				let t43 = splat(x10);
				let t44 = clt_r(t43, t42);
				let t45 = t44 & x9;
				t40 = t40 & t45;
				if !any(&t40) { break; }
				let t46 = splat(1u32);
				let t47 = x8 - t46;
				let t48: R<4>;
				let t49 = bits(&t40);
				if t49.count_ones() <= 2 {
					let t50 = words2(t47);
					let mut t51 = [0u32; 16];
					let mut t52 = t49;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), a0, t50[j], x10);
						let t54: u64 = t53 as u64;
						t51[j] = t54 as u32;
						t51[8 + j] = (t54 >> 32) as u32;
					}
					t48 = regs4(t51);
				} else {
					let t55 = splat64(a0 as usize as u64);
					let t56 = splat(x10);
					t48 = i1c5ec8f209decd30(l, lid0, t40, t55, t47, t56);
				}
				let t57 = splat(x10);
				let t58 = i353369b2df070abb(l, lid0, t40, x1b, x1i, x2, t57);
				let t59 = eq64(t48, t58);
				x9 = bsl_r(t40, t59, x9);
				let t60 = t40 & live;
				let t61 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t62 = t39 & x9;
			if any(&t62) {
				let t63: R<2>;
				let t64 = bits(&t62);
				if t64.count_ones() <= 2 {
					let t65 = words2(x7);
					let mut t66 = [0u32; 8];
					let mut t67 = t64;
					while t67 != 0 {
						let j = t67.trailing_zeros() as usize;
						t67 &= t67 - 1;
						let t68 = i324276ec227befc0(l, lid0, splat(u32::MAX), a0, t65[j]);
						t66[j] = t68 as u32;
					}
					t63 = regs2(t66);
				} else {
					let t69 = splat64(a0 as usize as u64);
					t63 = i52b2d9e8950f5c65(l, lid0, t62, t69, x7);
				}
				res = bsl_r(t62, t63, res);
				live = live & !t62;
			}
		}
		let t70 = t22 & live;
		let t71 = splat(1u32);
		let t72 = x7 + t71;
		let t73 = splat(x6);
		x7 = t72 & t73;
		t22 = t22 & live;
	}
	res
}

/// `refs_header_items_n`.
#[inline]
pub(super) unsafe fn i17c745d6183412e9(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `layer_part_of`.
pub(super) unsafe fn i180bb33911aeb261(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t1, 176);
	let t3 = splat(4294967295u32);
	let t4 = ceq_r(t2, t3);
	let mut t5 = Z4;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		let t8 = splat64(0i64 as u64);
		t5 = bsl_w(t6, t8, t5);
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t9, 176);
		let t11 = i5b422f509d3d32eb(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = bsl_w(t7, t11, t5);
	}
	res = t5;
	return res;
}

/// `k0_pass_place_items_inner`.
pub(super) unsafe fn i185e3af88af0d0ca(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i2dbcbc73de655b8f(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
					let t17 = bits(&t14);
					if t17.count_ones() <= 2 {
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = i7d6847bffe6158c0(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i7d6847bffe6158c0(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t31[j]);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t34 = bits(&live);
			let mut t35 = t34;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `bloom_x`.
pub(super) unsafe fn i189b1b28db1003b4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, mut x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = 0u32;
	't0: loop {
		if !(x2 < (x0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let t1 = ic8b6703c8ebe9a0a(l, lid0, live, x0, x2);
		let mut t2: bool = t1 == 16u32;
		if t2 {
			let t3 = x1;
			x1 = x1.wrapping_sub(1u32);
			t2 = t3 == 0u32;
		}
		if t2 {
			res = x2;
			return res;
		}
		let t4 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = 4294967295u32;
	return res;
}

/// `intern_scan_inner`.
pub(super) unsafe fn i18c422980ab94966(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: *const u8 = core::ptr::null();
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: *const u8 = core::ptr::null();
	let mut x29: *const u8 = core::ptr::null();
	let mut x30: u32 = 0;
	let mut x31: u64 = 0;
	let mut x38: u32 = 0;
	let mut x52: u32 = 0;
	let mut x53: u32 = 0;
	let mut x54: u32 = 0;
	let [mut x22, mut x23, mut x32, mut x35, mut x36, mut x37, mut x39, mut x40, mut x43, mut x44, mut x45, mut x46, mut x47, mut x48, mut x49, mut x50, mut x51, mut x55, mut x56, mut x33_0, mut x41_0, mut x42_0, mut x33_4, mut x33_8, mut x33_12, mut x33_16, mut x33_20, mut x33_24, mut x33_25, mut x33_26, mut x33_28] = [Z2; 31];
	let mut x34 = Z4;
	let mut live = splat(u32::MAX);
	x11 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i3582eea3a10c77e6(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x13 = x8.wrapping_sub(x12);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z2;
		let t2 = ceq_r(t0, t1);
		let t3 = live & t2;
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<2>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = regs2(t7);
				t4 = t5;
			}
			let mut t10 = Z2;
			let t11 = t3 & t4;
			let t12 = t3 & !t4;
			{
				let t13 = splat(1u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				t10 = bsl_r(t12, t1, t10);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t10)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = id12e0f33fa70c5af(l, lid0, splat(u32::MAX), arg0, arg1, arg2);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = ifcad5b58eb78c146(l, lid0, splat(u32::MAX), t16);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x19 = i45693f05a5128d5e(l, lid0, (t15.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned());
	x20 = ic6c76029baab2bd9(l, lid0, t15.as_ptr());
	let t18 = ib316ba7b47acd3cf(l, lid0, splat(u32::MAX), (t15.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned(), x19.wrapping_sub(1u32));
	let t19 = i4dba60c571212b6a(l, lid0, splat(u32::MAX), t18.as_ptr());
	let t20 = i321969ec677cac39(l, lid0, splat(u32::MAX), t17.as_ptr(), t18.as_ptr(), t19);
	let t21 = splat(4294967295u32);
	let t22 = ceq_r(t20, t21);
	let mut t23 = Z2;
	let t24 = !t22;
	{
		let t25 = splat(x19);
		t23 = bsl_r(t22, t25, t23);
	}
	{
		let t26 = Z2;
		t23 = bsl_r(t24, t26, t23);
	}
	x22 = t23;
	let t27 = splat(2u32);
	let t28 = x22 + t27;
	let t29 = splat(2u32.wrapping_mul(x20));
	x23 = t28 + t29;
	x24 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 0u32);
	x25 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 16u32);
	x26 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 24u32);
	let t30 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 48u32);
	x27 = t30.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32);
	x28 = arg8_x7.wrapping_add((2u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize);
	x29 = arg8_x7.wrapping_add((3u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize);
	x30 = 0u32;
	let mut t31 = live;
	loop {
		let t32 = splat(x30);
		let t33 = clt_r(t32, x23);
		t31 = t31 & t33;
		if !any(&t31) { break; }
		x31 = i81449de98578a493(l, lid0, t31, t15.as_ptr(), x17, x22, x23, x30, x29, x9, x10, arg8);
		x30 = x31.wrapping_shr(32u64 as u32) as u32;
		let t34 = iota(x9);
		let t35 = splat(x31 as u32);
		let t36 = clt_r(t34, t35);
		let mut t37 = Z2;
		let t38 = t31 & t36;
		let t39 = t31 & !t36;
		if any(&t38) {
			let mut t40: R<2>;
			if all(&t38) {
				let t41 = (x29 as *const u32).add(x9 as usize);
				t40 = R([vld1q_u32(t41.add(0)), vld1q_u32(t41.add(4))]);
			} else {
				let t42 = ix_on(t38, t34);
				let t43 = x29 as *const u32;
				let mut t44 = Z2;
				let t45 = words2(t42);
				t44 = ldj_u32(|j| t43.add(t45[j] as usize) as *const u8);
				t40 = t44;
			}
			t37 = bsl_r(t38, t40, t37);
		}
		{
			t37 = bsl_r(t39, t21, t37);
		}
		x32 = t37;
		x33_24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x33_25 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x33_28 = t21;
		let t46 = cne_r(x32, t21);
		let t47 = t31 & t46;
		if any(&t47) {
			let t48 = i65bced28b5d20a5e(l, lid0, t47, t15.as_ptr(), x17, x18, x22, x32);
			let t49 = iota(0u32);
			let t50 = ix_on(t47, t49);
			let t51 = ld_u32((t48.as_ptr() as *const u8) as *const u8, t50, 32);
			x33_0 = bsl_r(t47, t51, x33_0);
			let t52 = ix_on(t47, t49);
			let t53 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(4) as *const u8, t52, 32);
			x33_4 = bsl_r(t47, t53, x33_4);
			let t54 = ix_on(t47, t49);
			let t55 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(8) as *const u8, t54, 32);
			x33_8 = bsl_r(t47, t55, x33_8);
			let t56 = ix_on(t47, t49);
			let t57 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(12) as *const u8, t56, 32);
			x33_12 = bsl_r(t47, t57, x33_12);
			let t58 = ix_on(t47, t49);
			let t59 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(16) as *const u8, t58, 32);
			x33_16 = bsl_r(t47, t59, x33_16);
			let t60 = ix_on(t47, t49);
			let t61 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(20) as *const u8, t60, 32);
			x33_20 = bsl_r(t47, t61, x33_20);
			let t62 = ix_on(t47, t49);
			let t63 = ld_u8((t48.as_ptr() as *const u8).wrapping_add(24) as *const u8, t62, 32);
			let t64 = tst_r(t63, t63);
			x33_24 = bsl_r(t47, t64, x33_24);
			let t65 = ix_on(t47, t49);
			let t66 = ld_u8((t48.as_ptr() as *const u8).wrapping_add(25) as *const u8, t65, 32);
			let t67 = tst_r(t66, t66);
			x33_25 = bsl_r(t47, t67, x33_25);
			let t68 = ix_on(t47, t49);
			let t69 = ld_u16((t48.as_ptr() as *const u8).wrapping_add(26) as *const u8, t68, 32);
			x33_26 = bsl_r(t47, t69, x33_26);
			let t70 = ix_on(t47, t49);
			let t71 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(28) as *const u8, t70, 32);
			x33_28 = bsl_r(t47, t71, x33_28);
		}
		let mut t72 = Z4;
		let t73 = t31 & x33_24;
		let t74 = t31 & !x33_24;
		if any(&t73) {
			let mut t75 = [[0u8; 32]; 8];
			let t76 = words2(x33_0);
			let t77 = words2(x33_4);
			let t78 = words2(x33_8);
			let t79 = words2(x33_12);
			let t80 = words2(x33_16);
			let t81 = words2(x33_20);
			let t82 = words2(x33_24);
			let t83 = words2(x33_25);
			let t84 = words2(x33_26);
			let t85 = words2(x33_28);
			for j in 0..8 { (t75[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t76[j]); (t75[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t77[j]); (t75[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t78[j]); (t75[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t79[j]); (t75[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t80[j]); (t75[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t81[j]); (t75[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t82[j] != 0); (t75[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t83[j] != 0); (t75[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t84[j] as u16); (t75[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t85[j]); }
			let t86: R<4>;
			let t87 = bits(&t73);
			if t87.count_ones() <= 2 {
				let mut t88 = [0u32; 16];
				let mut t89 = t87;
				while t89 != 0 {
					let j = t89.trailing_zeros() as usize;
					t89 &= t89 - 1;
					let t90: *const u8 = ((t75.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t91 = i4dba60c571212b6a(l, lid0, splat(u32::MAX), t90);
					t88[j] = vgetq_lane_u32::<0>(t91[0]);
					t88[8 + j] = vgetq_lane_u32::<0>(t91[2]);
				}
				t86 = regs4(t88);
			} else {
				t86 = i92e04dbaf0be5e16(l, lid0, t73, t75.as_ptr() as *const u8, 0u32);
			}
			t72 = bsl_w(t73, t86, t72);
		}
		{
			let t92 = splat64(0u64);
			t72 = bsl_w(t74, t92, t72);
		}
		x34 = t72;
		let mut t93 = Z2;
		let t94 = t31 & x33_24;
		let t95 = t31 & !x33_24;
		if any(&t94) {
			let mut t96 = [[0u8; 32]; 8];
			let t97 = words2(x33_0);
			let t98 = words2(x33_4);
			let t99 = words2(x33_8);
			let t100 = words2(x33_12);
			let t101 = words2(x33_16);
			let t102 = words2(x33_20);
			let t103 = words2(x33_24);
			let t104 = words2(x33_25);
			let t105 = words2(x33_26);
			let t106 = words2(x33_28);
			for j in 0..8 { (t96[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t97[j]); (t96[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t98[j]); (t96[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t99[j]); (t96[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t100[j]); (t96[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t101[j]); (t96[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t102[j]); (t96[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t103[j] != 0); (t96[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t104[j] != 0); (t96[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t105[j] as u16); (t96[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t106[j]); }
			let t107: R<2>;
			let t108 = bits(&t94);
			if t108.count_ones() <= 2 {
				let t109 = words4(x34);
				let mut t110 = [0u32; 8];
				let mut t111 = t108;
				while t111 != 0 {
					let j = t111.trailing_zeros() as usize;
					t111 &= t111 - 1;
					let t112: *const u8 = ((t96.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t113 = i4b62cc365a9eee01(l, lid0, splat(u32::MAX), t17.as_ptr(), t112, (t109[8 + j] as u64) << 32 | t109[j] as u64);
					t110[j] = vgetq_lane_u32::<0>(t113[0]);
				}
				t107 = regs2(t110);
			} else {
				t107 = i0fe92a222daf68b8(l, lid0, t94, t17.as_ptr(), t96.as_ptr() as *const u8, 0u32, x34);
			}
			t93 = bsl_r(t94, t107, t93);
		}
		{
			t93 = bsl_r(t95, t21, t93);
		}
		x35 = t93;
		let t114 = x33_24 & x33_25;
		let t115 = ceq_r(x35, t21);
		x36 = t114 & t115;
		let mut t116 = Z2;
		let t117 = t31 & x36;
		let t118 = t31 & !x36;
		{
			t116 = bsl_r(t117, x32, t116);
		}
		{
			t116 = bsl_r(t118, t21, t116);
		}
		if ((x9.wrapping_mul(2u32)) as u64) + 7 * ((2u32) as u64) <= u32::MAX as u64 {
			let t119 = (arg8_x7 as *mut u32).add(x9.wrapping_mul(2u32) as usize);
			let t120 = 2u32 as usize;
			stj_u32(t31, t116, |j| t119.add(j * t120) as *mut u8);
		} else {
			let t121: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(2u32))));
			let t122 = words2(t121);
			stj_u32(t31, t116, |j| (arg8_x7 as *mut u32).add(t122[j] as usize) as *mut u8);
		}
		let t123: R<2> = lo(x34);
		if ((x9.wrapping_mul(2u32).wrapping_add(1u32)) as u64) + 7 * ((2u32) as u64) <= u32::MAX as u64 {
			let t124 = (arg8_x7 as *mut u32).add(x9.wrapping_mul(2u32).wrapping_add(1u32) as usize);
			let t125 = 2u32 as usize;
			stj_u32(t31, t123, |j| t124.add(j * t125) as *mut u8);
		} else {
			let t126: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32).wrapping_add(1u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(2u32))));
			let t127 = words2(t126);
			stj_u32(t31, t123, |j| (arg8_x7 as *mut u32).add(t127[j] as usize) as *mut u8);
		}
		i07563fa947a53de0(l, lid0, t31);
		x37 = t21;
		x38 = 0u32;
		let mut t128 = t31;
		loop {
			let t129 = splat(x38);
			let t130 = cgt_r(t34, t129);
			let t131 = x36 & t130;
			let t132 = ceq_r(x37, t21);
			let t133 = t131 & t132;
			t128 = t128 & t133;
			if !any(&t128) { break; }
			let mut t134 = splat(if (arg8_x7.wrapping_add((2u32.wrapping_mul(x38) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 4294967295u32 { u32::MAX } else { 0 });
			if ((((arg8_x7.wrapping_add(((((2u32).wrapping_mul(x38)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (4294967295u32))) {
				let t135: R<2> = lo(x34);
				let t136 = splat((arg8_x7.wrapping_add((2u32.wrapping_mul(x38).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t134 = ceq_r(t136, t135);
			}
			let t137 = t128 & t134;
			let mut t138: R<2> = t134;
			if any(&t137) {
				let t139: u32 = (arg8_x7.wrapping_add((2u32.wrapping_mul(x38) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				let t140 = splat(t139);
				let t141 = i65bced28b5d20a5e(l, lid0, t137, t15.as_ptr(), x17, x18, x22, t140);
				let mut t142 = [[0u8; 32]; 8];
				let t143 = words2(x33_0);
				let t144 = words2(x33_4);
				let t145 = words2(x33_8);
				let t146 = words2(x33_12);
				let t147 = words2(x33_16);
				let t148 = words2(x33_20);
				let t149 = words2(x33_24);
				let t150 = words2(x33_25);
				let t151 = words2(x33_26);
				let t152 = words2(x33_28);
				for j in 0..8 { (t142[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t143[j]); (t142[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t144[j]); (t142[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t145[j]); (t142[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t146[j]); (t142[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t147[j]); (t142[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t148[j]); (t142[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t149[j] != 0); (t142[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t150[j] != 0); (t142[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t151[j] as u16); (t142[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t152[j]); }
				let t153: R<2>;
				let t154 = bits(&t137);
				if t154.count_ones() <= 2 {
					let mut t155 = [0u32; 8];
					let mut t156 = t154;
					while t156 != 0 {
						let j = t156.trailing_zeros() as usize;
						t156 &= t156 - 1;
						let t157: *const u8 = ((t141.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t158: *const u8 = ((t142.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t159 = ic8393712a0f7cce7(l, lid0, splat(u32::MAX), t157, t158);
						t155[j] = if t159 { u32::MAX } else { 0 };
					}
					t153 = regs2(t155);
				} else {
					t153 = i0ade756fd28cff23(l, lid0, t137, t141.as_ptr() as *const u8, 0u32, t142.as_ptr() as *const u8, 0u32);
				}
				t138 = bsl_r(t137, t153, t138);
			}
			let t160 = t128 & t138;
			{
				let t161 = splat(x38);
				x37 = bsl_r(t160, t161, x37);
			}
			let t162 = t128 & live;
			let t163 = x38;
			x38 = x38.wrapping_add(1u32);
		}
		let t164 = ceq_r(x37, t21);
		x39 = x36 & t164;
		let mut t165 = Z2;
		let t166 = t31 & x39;
		let t167 = t31 & !x39;
		if any(&t166) {
			let mut t168 = [[0u8; 32]; 8];
			let t169 = words2(x33_0);
			let t170 = words2(x33_4);
			let t171 = words2(x33_8);
			let t172 = words2(x33_12);
			let t173 = words2(x33_16);
			let t174 = words2(x33_20);
			let t175 = words2(x33_24);
			let t176 = words2(x33_25);
			let t177 = words2(x33_26);
			let t178 = words2(x33_28);
			for j in 0..8 { (t168[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t169[j]); (t168[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t170[j]); (t168[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t171[j]); (t168[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t172[j]); (t168[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t173[j]); (t168[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t174[j]); (t168[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t175[j] != 0); (t168[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t176[j] != 0); (t168[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t177[j] as u16); (t168[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t178[j]); }
			let t179: R<2>;
			let t180 = bits(&t166);
			if t180.count_ones() <= 2 {
				let mut t181 = [0u32; 8];
				let mut t182 = t180;
				while t182 != 0 {
					let j = t182.trailing_zeros() as usize;
					t182 &= t182 - 1;
					let t183: *const u8 = ((t168.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t184 = if07a14d06792504b(l, lid0, t183);
					t181[j] = vgetq_lane_u32::<0>(t184[0]);
				}
				t179 = regs2(t181);
			} else {
				t179 = i7290521960c4fbd7(l, lid0, t166, t168.as_ptr() as *const u8, 0u32);
			}
			t165 = bsl_r(t166, t179, t165);
		}
		{
			let t185 = Z2;
			t165 = bsl_r(t167, t185, t165);
		}
		x40 = t165;
		let mut t186 = Z2;
		let t187 = t31 & x39;
		let t188 = t31 & !x39;
		{
			let t189 = splat(1u32);
			t186 = bsl_r(t187, t189, t186);
		}
		{
			let t190 = Z2;
			t186 = bsl_r(t188, t190, t186);
		}
		let t191 = i0f499d605d2cc203(l, lid0, t31, t186, x9, x10, arg8);
		let t192 = iota(0u32);
		let t193 = ix_on(t31, t192);
		x41_0 = ld_u32((t191.as_ptr() as *const u8) as *const u8, t193, 8);
		let t194 = i0f499d605d2cc203(l, lid0, t31, x40, x9, x10, arg8);
		let t195 = ix_on(t31, t192);
		x42_0 = ld_u32((t194.as_ptr() as *const u8) as *const u8, t195, 8);
		let t196: R<2>;
		let t197 = bits(&t31);
		if t197.count_ones() <= 2 {
			let mut t198 = [0u32; 8];
			let mut t199 = t197;
			while t199 != 0 {
				let j = t199.trailing_zeros() as usize;
				t199 &= t199 - 1;
				let t200 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 32u32);
				t198[j] = t200;
			}
			t196 = regs2(t198);
		} else {
			let t201 = i0770a6795668aa05(l, lid0, t31, t17.as_ptr(), 32u32);
			t196 = splat(t201);
		}
		x43 = t196;
		let t202: R<2>;
		let t203 = bits(&t31);
		if t203.count_ones() <= 2 {
			let mut t204 = [0u32; 8];
			let mut t205 = t203;
			while t205 != 0 {
				let j = t205.trailing_zeros() as usize;
				t205 &= t205 - 1;
				let t206 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 40u32);
				t204[j] = t206;
			}
			t202 = regs2(t204);
		} else {
			let t207 = i0770a6795668aa05(l, lid0, t31, t17.as_ptr(), 40u32);
			t202 = splat(t207);
		}
		x44 = t202;
		let t208: R<2>;
		let t209 = bits(&t31);
		if t209.count_ones() <= 2 {
			let mut t210 = [0u32; 8];
			let mut t211 = t209;
			while t211 != 0 {
				let j = t211.trailing_zeros() as usize;
				t211 &= t211 - 1;
				let t212 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 56u32);
				t210[j] = t212;
			}
			t208 = regs2(t210);
		} else {
			let t213 = i0770a6795668aa05(l, lid0, t31, t17.as_ptr(), 56u32);
			t208 = splat(t213);
		}
		x45 = t208;
		let t214 = x43 + x41_0;
		let t215 = splat(x25);
		let t216 = clt_r(t214, t215);
		let t217 = x39 & t216;
		let t218 = x44 + x42_0;
		let t219 = t218 + x40;
		let t220 = splat(x26);
		let t221 = cle_r(t219, t220);
		let t222 = t217 & t221;
		let t223 = x45 + x41_0;
		let t224 = splat(x27);
		let t225 = clt_r(t223, t224);
		x46 = t222 & t225;
		x47 = t21;
		let t226 = t31 & x46;
		if any(&t226) {
			let t227: R<2>;
			let t228 = bits(&t226);
			if t228.count_ones() <= 2 {
				let mut t229 = [0u32; 8];
				let mut t230 = t228;
				while t230 != 0 {
					let j = t230.trailing_zeros() as usize;
					t230 &= t230 - 1;
					let t231 = ib161abb0e61ee47a(l, lid0, splat(u32::MAX), t17.as_ptr(), 88u32, 1u32);
					t229[j] = t231;
				}
				t227 = regs2(t229);
			} else {
				let t232 = ib161abb0e61ee47a(l, lid0, t226, t17.as_ptr(), 88u32, 1u32);
				t227 = splat(t232);
			}
			let t233 = t227 + x44;
			x48 = t233 + x42_0;
			x49 = x33_8;
			let mut t234 = t226;
			loop {
				let mut t235 = [[0u8; 32]; 8];
				let t236 = words2(x33_0);
				let t237 = words2(x33_4);
				let t238 = words2(x33_8);
				let t239 = words2(x33_12);
				let t240 = words2(x33_16);
				let t241 = words2(x33_20);
				let t242 = words2(x33_24);
				let t243 = words2(x33_25);
				let t244 = words2(x33_26);
				let t245 = words2(x33_28);
				for j in 0..8 { (t235[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t236[j]); (t235[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t237[j]); (t235[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t238[j]); (t235[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t239[j]); (t235[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t240[j]); (t235[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t241[j]); (t235[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t242[j] != 0); (t235[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t243[j] != 0); (t235[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t244[j] as u16); (t235[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t245[j]); }
				let t246 = t235.as_ptr() as *const u8;
				let t247 = i65d3f2a85b7d1d24(l, lid0, t234, t246, 0u32, &mut x49, &mut x50);
				x51 = bsl_r(t234, t247, x51);
				let t248 = Z2;
				let t249 = cne_r(t247, t248);
				let t250 = cne_r(x51, t21);
				let t251 = t249 & t250;
				t234 = t234 & t251;
				if !any(&t234) { break; }
				x52 = 0u32;
				let mut t252 = t234;
				loop {
					let t253 = splat(x52);
					let t254 = clt_r(t253, x51);
					t252 = t252 & t254;
					if !any(&t252) { break; }
					let t255: R<2> = R(core::array::from_fn(|r| vshlq_u32(x50[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x52) & 31) as i32)))));
					let t256: R<2> = R(core::array::from_fn(|r| vandq_u32(t255[r], vdupq_n_u32(255))));
					let t257 = x48;
					x48 = x48 - t252;
					let t258 = words2(t257);
					stj_u8(t252, t256, |j| ((t17.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t258[j] as usize * 1));
					let t259 = t252 & live;
					let t260 = x52;
					x52 = x52.wrapping_add(1u32);
				}
			}
			let t261 = x44 + x42_0;
			let t262 = t261 + x40;
			let t263: R<2>;
			let t264 = bits(&t226);
			if t264.count_ones() <= 2 {
				let mut t265 = [0u32; 8];
				let mut t266 = t264;
				while t266 != 0 {
					let j = t266.trailing_zeros() as usize;
					t266 &= t266 - 1;
					let t267 = ib161abb0e61ee47a(l, lid0, splat(u32::MAX), t17.as_ptr(), 64u32, 8u32);
					t265[j] = t267;
				}
				t263 = regs2(t265);
			} else {
				let t268 = ib161abb0e61ee47a(l, lid0, t226, t17.as_ptr(), 64u32, 8u32);
				t263 = splat(t268);
			}
			let t269 = x43 + x41_0;
			let t270 = splat(8u32);
			let t271 = t270 * t269;
			let t272 = t263 + t271;
			let t273 = cat_w(lo(t262), Z2);
			let t274 = words2(t272);
			stj_u64(t226, t273, |j| ((t17.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t274[j] as usize * 1));
			let t275: R<2>;
			let t276 = bits(&t226);
			if t276.count_ones() <= 2 {
				let mut t277 = [0u32; 8];
				let mut t278 = t276;
				while t278 != 0 {
					let j = t278.trailing_zeros() as usize;
					t278 &= t278 - 1;
					let t279 = ib161abb0e61ee47a(l, lid0, splat(u32::MAX), t17.as_ptr(), 72u32, 8u32);
					t277[j] = t279;
				}
				t275 = regs2(t277);
			} else {
				let t280 = ib161abb0e61ee47a(l, lid0, t226, t17.as_ptr(), 72u32, 8u32);
				t275 = splat(t280);
			}
			let t281 = x43 + x41_0;
			let t282 = t270 * t281;
			let t283 = t275 + t282;
			let t284 = words2(t283);
			stj_u64(t226, x34, |j| ((t17.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t284[j] as usize * 1));
			let t285 = splat(x24);
			let t286 = t285 + x43;
			let t287 = t286 + x41_0;
			x47 = bsl_r(t226, t287, x47);
		}
		let t288 = (x28 as *mut u32).add(x9 as usize);
		if all(&t31) {
			vst1q_u32(t288.add(0), x47[0]);
			vst1q_u32(t288.add(4), x47[1]);
		} else {
			stj_u32(t31, x47, |j| t288.add(j) as *mut u8);
		}
		let mut t289 = Z2;
		let t290 = t31 & x46;
		let t291 = t31 & !x46;
		{
			let t292 = splat(1u32);
			t289 = bsl_r(t290, t292, t289);
		}
		{
			let t293 = Z2;
			t289 = bsl_r(t291, t293, t289);
		}
		x53 = i095ce40603a4dd25(l, lid0, t31, t289, x9, x10, arg8);
		let mut t294 = Z2;
		let t295 = t31 & x46;
		let t296 = t31 & !x46;
		{
			t294 = bsl_r(t295, x40, t294);
		}
		{
			let t297 = Z2;
			t294 = bsl_r(t296, t297, t294);
		}
		x54 = i095ce40603a4dd25(l, lid0, t31, t294, x9, x10, arg8);
		i33c4e8cd5e2c45f5(l, lid0, t31);
		let t298 = Z2;
		let t299 = ceq_r(t34, t298);
		let t300 = t31 & t299;
		{
			let t301 = bits(&t300);
			let t302 = words2(x43);
			let t303 = words2(x45);
			let t304 = words2(x44);
			let mut t305 = t301;
			while t305 != 0 {
				let j = t305.trailing_zeros() as usize;
				t305 &= t305 - 1;
				i6539dc1390e92472(l, lid0, t17.as_ptr(), x24, t302[j], x53, t303[j], t304[j], x54);
			}
		}
		i33c4e8cd5e2c45f5(l, lid0, t31);
		let t306 = cne_r(x33_28, t21);
		let t307 = x33_24 & t306;
		let t308 = t31 & t307;
		if any(&t308) {
			x55 = x35;
			let t309 = !x33_25;
			let t310 = ceq_r(x35, t21);
			let t311 = t309 & t310;
			let t312 = t308 & t311;
			if any(&t312) {
				let mut t313 = [[0u8; 32]; 8];
				let t314 = words2(x33_0);
				let t315 = words2(x33_4);
				let t316 = words2(x33_8);
				let t317 = words2(x33_12);
				let t318 = words2(x33_16);
				let t319 = words2(x33_20);
				let t320 = words2(x33_24);
				let t321 = words2(x33_25);
				let t322 = words2(x33_26);
				let t323 = words2(x33_28);
				for j in 0..8 { (t313[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t314[j]); (t313[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t315[j]); (t313[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t316[j]); (t313[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t317[j]); (t313[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t318[j]); (t313[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t319[j]); (t313[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t320[j] != 0); (t313[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t321[j] != 0); (t313[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t322[j] as u16); (t313[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t323[j]); }
				let t324: R<2>;
				let t325 = bits(&t312);
				if t325.count_ones() <= 2 {
					let t326 = words4(x34);
					let mut t327 = [0u32; 8];
					let mut t328 = t325;
					while t328 != 0 {
						let j = t328.trailing_zeros() as usize;
						t328 &= t328 - 1;
						let t329: *const u8 = ((t313.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t330 = i4b62cc365a9eee01(l, lid0, splat(u32::MAX), t17.as_ptr(), t329, (t326[8 + j] as u64) << 32 | t326[j] as u64);
						t327[j] = vgetq_lane_u32::<0>(t330[0]);
					}
					t324 = regs2(t327);
				} else {
					t324 = i0fe92a222daf68b8(l, lid0, t312, t17.as_ptr(), t313.as_ptr() as *const u8, 0u32, x34);
				}
				x56 = t324;
				let t331 = cne_r(x56, t21);
				let t332 = splat(x24);
				let t333 = t332 + x43;
				let t334 = t333 + x41_0;
				let t335 = clt_r(x56, t334);
				let t336 = t331 & t335;
				let mut t337 = Z2;
				let t338 = t312 & t336;
				let t339 = t312 & !t336;
				{
					t337 = bsl_r(t338, x56, t337);
				}
				{
					t337 = bsl_r(t339, t298, t337);
				}
				x55 = bsl_r(t312, t337, x55);
			}
			let t340 = t308 & !t311;
			if any(&t340) {
				let t341 = t340 & x39;
				{
					x55 = bsl_r(t341, x47, x55);
				}
				let t342 = t340 & !x39;
				if any(&t342) {
					let t343 = t342 & x36;
					if any(&t343) {
						let t344 = ix_on(t343, x37);
						let t345 = x28 as *const u32;
						let mut t346 = Z2;
						let t347 = words2(t344);
						t346 = ldj_u32(|j| t345.add(t347[j] as usize) as *const u8);
						x55 = bsl_r(t343, t346, x55);
					}
				}
			}
			let t348 = words2(x33_28);
			stj_u32(t308, x55, |j| (x17 as *mut u8).add(t348[j] as usize * 1));
		}
		i07563fa947a53de0(l, lid0, t31);
		let t349 = t31 & live;
	}
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t350 = iota(x9);
		let t351 = Z2;
		let t352 = ceq_r(t350, t351);
		let t353 = live & t352;
		{
			if any(&t353) { (arg5.wrapping_add(95u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(8u32.wrapping_add(8u32.wrapping_mul(x20))); }
		}
	}
}

