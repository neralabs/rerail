//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `clif_f16_slot`.
#[inline]
pub(super) unsafe fn i6ece1af9d7a50d59(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = i7403ab9df5a606ff(l, lid0, live, x0, x1, 0u32, x2);
	return res;
}

/// `clif_f16_number`.
pub(super) unsafe fn i6ee6f88f6e6b6aa5(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t1 = i8c4b0bf47ab15e17(l, lid0, live, x0, x1, 0u32, t0);
	let t2 = splat(1023u32);
	let t3 = x2 & t2;
	let t4 = ic65a01c882b55ec6(l, lid0, live, x0, x1, t1, t3, 1u32);
	x3 = lo(t4);
	x4 = iac9fa283c5a82b22(l, lid0, live, x0, x1, 76u32);
	let t5 = clt_r(x3, x4);
	let t6 = live & t5;
	{
		res = bsl_r(t6, x3, res);
		live = live & !t6;
	}
	if any(&live) {
		let t7: R<4>;
		let t8 = bits(&live);
		let t9 = words4(x0);
		let t10 = words4(x1);
		let t11 = words2(x2);
		let mut t12 = [0u32; 16];
		let mut t13 = t8;
		while t13 != 0 {
			let j = t13.trailing_zeros() as usize;
			t13 &= t13 - 1;
			let t14 = i9ffe2023ea0d1fe7(l, lid0, ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, ((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, 0u32, t11[j]);
			let t15: u64 = t14;
			t12[j] = t15 as u32;
			t12[8 + j] = (t15 >> 32) as u32;
		}
		t7 = regs4(t12);
		x5 = lo(t7);
		let t16 = x3 - x4;
		let t17: R<2>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let t19 = words4(x0);
			let t20 = words4(x1);
			let mut t21 = [0u32; 8];
			let mut t22 = t18;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = ie952ef4b7529861b(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, 80u32);
				t21[j] = t23;
			}
			t17 = regs2(t21);
		} else {
			t17 = iac9fa283c5a82b22(l, lid0, live, x0, x1, 80u32);
		}
		let t24 = t16 * t17;
		let t25 = x4 + t24;
		let t26 = t25 + x5;
		res = bsl_r(live, t26, res);
		live = live & !live;
	}
	res
}

/// `delta_below`.
pub(super) unsafe fn i6f108149736d4ed5(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(64u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(809911634u32);
	let t3 = ceq_r(t1, t2);
	let t4 = x0 + splat64(68u64);
	let t5 = lda_u32(t4, live);
	let t6 = Z2;
	let t7 = cgt_r(t5, t6);
	let t8 = t3 & t7;
	let mut t9 = Z2;
	let t10 = live & t8;
	let t11 = live & !t8;
	{
		let t12 = x0 + splat64(72u64);
		let t13 = lda_u32(t12, t10);
		t9 = bsl_r(t10, t13, t9);
	}
	{
		let t14 = splat(4294967295u32);
		t9 = bsl_r(t11, t14, t9);
	}
	res = t9;
	return res;
}

/// `wave_head_count_items_inner`.
pub(super) unsafe fn i6f1dc9395aee50b9(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					ie526d3dee86cc62b(l, lid0, arg0);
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
							let t24 = id00edba513386468(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = id00edba513386468(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `runs_get`.
pub(super) unsafe fn i6f40dc79b0e1cf37(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut x3: u64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x3 = (x0.wrapping_add((472u32.wrapping_add(8u32.wrapping_mul(x2)) as u64) as usize) as *const u64).read_unaligned();
	let t0: i64;
	if (((((x0.wrapping_add((((376u32).wrapping_add(x2)) as u64) as usize) as *const u8).read_unaligned()) as u32)) != (0u32)) {
		t0 = (x0.wrapping_add(x3.wrapping_add(8u32.wrapping_mul(x1) as u64) as usize) as *const i64).read_unaligned();
	} else {
		t0 = (x0.wrapping_add(x3.wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *const i32).read_unaligned() as i64;
	}
	res = t0;
	return res;
}

/// `row_before`.
pub(super) unsafe fn i6f412e9793d8b4e4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2b: *const u8, x2i: R<2>, x3: R<2>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(56usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x4 < a0 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		x5 = (a1.wrapping_add((x4 as u64) as usize) as *const u8).read_unaligned() as u32;
		let t2 = splat(x5);
		x6 = iafd14c18336caf38(l, lid0, t0, x0, x1, t2);
		let t3 = splat(x5);
		x7 = i86d79f21cbc1c474(l, lid0, t0, x2b, x2i, x3, t3);
		let t4 = ne64(x6, x7);
		let t5 = t0 & t4;
		{
			let t6 = lt64s(x6, x7);
			res = bsl_r(t5, t6, res);
			live = live & !t5;
		}
		let t7 = t0 & live;
		let t8 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t9, res);
		live = live & !live;
	}
	res
}

/// `src_get`.
pub(super) unsafe fn i6f540e9ca254dc0e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<4> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	if ((a0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = i6f40dc79b0e1cf37(l, lid0, live, a0, x1, x2);
		res = splat64(t0 as u64);
		return res;
	}
	let t1 = splat(x1);
	let t2 = iea6fa43b7b742426(l, lid0, live, x0, t1, &mut x3, &mut x4);
	let mut t3 = Z4;
	let t4 = live & x4;
	let t5 = live & !x4;
	if any(&t4) {
		let t6 = splat64(a1 as usize as u64);
		let t7 = splat(a2);
		let t8 = splat(x2);
		let t9 = ibc47929f9d0a8856(l, lid0, t4, t6, t7, x3, t8);
		t3 = bsl_w(t4, t9, t3);
	}
	if any(&t5) {
		let t10 = splat(x2);
		let t11 = i5cc1bed2d3229447(l, lid0, t5, t2.as_ptr(), x3, t10);
		t3 = bsl_w(t5, t11, t3);
	}
	res = t3;
	return res;
}

/// `wv_map_holds`.
pub(super) unsafe fn i6f5aa1e1975fdd11(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>, x4: R<2>, x5: &mut [R<4>; 16], x6: R<2>) -> R<2> {
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z2; 4];
	let mut x12 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(268435455u32);
	let t1 = x4 & t0;
	let t2 = splat(1u32);
	x7 = t1 - t2;
	let t3 = splat(2147483648u32);
	let t4 = x4 & t3;
	let t5 = Z2;
	let t6 = cne_r(t4, t5);
	let t7 = live & t6;
	if any(&t7) {
		let t8 = iota(x2i);
		let t9 = ix_on(t7, t8);
		let t10 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t9, 112);
		let t11 = splat(8u32);
		let t12 = t11 * x7;
		let t13 = t12 + t5;
		let t14 = splat(4u32);
		let t15 = t14 * t13;
		let t16 = splat(480u32);
		let t17 = t16 + t15;
		let t18: R<2> = lo(t17);
		let t19 = t10 + cat_w(t18, Z2);
		x8 = lda_u32(t19, t7);
		let t20: R<2>;
		let t21 = bits(&t7);
		if t21.count_ones() <= 2 {
			let t22 = words4(x1);
			let t23 = words2(x8);
			let mut t24 = [0u32; 8];
			let mut t25 = t21;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j], 2u32);
				t24[j] = t26;
			}
			t20 = regs2(t24);
		} else {
			t20 = iac98e9ce7091c25a(l, lid0, t7, x1, x8, 2u32);
		}
		x9 = t20;
		let t27 = ix_on(t7, t8);
		let t28 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t27, 112);
		let t29 = t11 * x7;
		let t30 = t29 + t2;
		let t31 = t14 * t30;
		let t32 = t16 + t31;
		let t33: R<2> = lo(t32);
		let t34 = t28 + cat_w(t33, Z2);
		x10 = lda_u32(t34, t7);
		x11 = 0u32;
		let mut t35 = t7;
		loop {
			let t36 = splat(x11);
			let t37 = clt_r(t36, x6);
			t35 = t35 & t37;
			if !any(&t35) { break; }
			let t38 = splat(x11);
			let t39 = i4b8eb34cae9926bb(l, lid0, t35, x0, x1, x8, x9, x10, t38);
			let t40 = (x11 as u64).wrapping_mul(8u64) as usize / 8;
			let t41 = ne64(t39, (*x5)[t40]);
			let t42 = t35 & t41;
			{
				let t43 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t42, t43, res);
				live = live & !t42;
			}
			let t44 = t35 & live;
			let t45 = x11;
			x11 = x11.wrapping_add(1u32);
			t35 = t35 & live;
		}
		let t46 = t7 & live;
		if any(&t46) {
			let t47 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t46, t47, res);
			live = live & !t46;
		}
	}
	if any(&live) {
		let t48: R<4>;
		let t49 = bits(&live);
		if t49.count_ones() <= 2 {
			let t50 = words4(x0);
			let t51 = words2(x3);
			let mut t52 = [0u32; 16];
			let mut t53 = t49;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				let t54 = i1ad727a5708afe63(l, lid0, splat(u32::MAX), ((t50[8 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(112)), t51[j]);
				let t55: u64 = t54 as usize as u64;
				t52[j] = t55 as u32;
				t52[8 + j] = (t55 >> 32) as u32;
			}
			t48 = regs4(t52);
		} else {
			t48 = i334a7548cb65a4e4(l, lid0, live, x0, x2b, x2i, x3);
		}
		x12 = t48;
		let t56 = addrs_w(x12, live);
		x13 = 0u32;
		let mut t57 = live;
		loop {
			let t58 = splat(x13);
			let t59 = clt_r(t58, x6);
			t57 = t57 & t59;
			if !any(&t57) { break; }
			let t60: R<4>;
			let t61 = bits(&t57);
			if t61.count_ones() <= 2 {
				let t62 = words4(x12);
				let t63 = words2(x7);
				let mut t64 = [0u32; 16];
				let mut t65 = t61;
				while t65 != 0 {
					let j = t65.trailing_zeros() as usize;
					t65 &= t65 - 1;
					let t66 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], x13);
					let t67: u64 = t66 as u64;
					t64[j] = t67 as u32;
					t64[8 + j] = (t67 >> 32) as u32;
				}
				t60 = regs4(t64);
			} else {
				let t68 = splat(x13);
				t60 = i1c5ec8f209decd30(l, lid0, t57, x12, x7, t68);
			}
			let t69 = (x13 as u64).wrapping_mul(8u64) as usize / 8;
			let t70 = ne64(t60, (*x5)[t69]);
			let t71 = t57 & t70;
			{
				let t72 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t71, t72, res);
				live = live & !t71;
			}
			let t73 = t57 & live;
			let t74 = x13;
			x13 = x13.wrapping_add(1u32);
			t57 = t57 & live;
		}
		if any(&live) {
			let t75 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t75, res);
			live = live & !live;
		}
	}
	res
}

/// `seq_b`.
pub(super) unsafe fn i6fba4a318daf0acb(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> [[u8; 32]; 8] {
	let mut x3_16: u32 = 0;
	let mut x3_28: u32 = 0;
	let [mut x3_0, mut x3_4, mut x3_8, mut x3_12, mut x3_20, mut x3_24] = [Z2; 6];
	let mut live = k;
	let mut res: [[u8; 32]; 8] = [[0u8; 32]; 8];
	if !any(&live) { return res; }
	let t0 = Z2;
	let t1 = ceq_r(x2, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = splat(3u32);
		t2 = bsl_r(t3, t5, t2);
	}
	{
		let t6 = splat(4u32);
		t2 = bsl_r(t4, t6, t2);
	}
	x3_0 = t2;
	x3_4 = x1;
	x3_8 = x2;
	x3_12 = x1;
	x3_16 = 0u32;
	let t7 = iota(x0i);
	let t8 = ix_on(live, t7);
	let t9 = ld_u64(x0b as *const u8, t8, 192);
	let t10 = ix_on(live, t7);
	let t11 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t10, 192);
	let t12 = t11 + x1;
	let t13 = i7ec964a92e5c1526(l, lid0, live, x0b, x0i, t12, t0, t0);
	let t14 = splat(56u32);
	let t15 = t13 + t14;
	let t16: R<2> = lo(t15);
	let t17 = t9 + cat_w(t16, Z2);
	let t18 = lda_u32(t17, live);
	x3_20 = t18 + x2;
	x3_24 = ibea17162546cb275(l, lid0, live, x0b, x0i, x1, x2, t0);
	x3_28 = 64u32;
	let mut t19 = [[0u8; 32]; 8];
	let t20 = words2(x3_0);
	let t21 = words2(x3_4);
	let t22 = words2(x3_8);
	let t23 = words2(x3_12);
	let t24 = words2(x3_20);
	let t25 = words2(x3_24);
	for j in 0..8 { (t19[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t20[j]); (t19[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t21[j]); (t19[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t22[j]); (t19[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t23[j]); (t19[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(x3_16); (t19[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t24[j]); (t19[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t25[j]); (t19[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x3_28); }
	for j in 0..8 { { res[j] = (((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
	return res;
}

/// `wv_known`.
pub(super) unsafe fn i6fc59f1b4ef46230(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2> = lo(x1);
	let t1 = x0 + cat_w(t0, Z2);
	x2 = lda_u32(t1, live);
	let t2 = splat(2u32);
	let t3 = ceq_r(x2, t2);
	let t4 = splat(4u32);
	let t5 = ceq_r(x2, t4);
	let t6 = t3 | t5;
	let t7 = splat(5u32);
	let t8 = ceq_r(x2, t7);
	res = t6 | t8;
	return res;
}

/// `probe_bound`.
pub(super) unsafe fn i6fdd70734ccc6380(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut x3: u32 = 0;
	let mut x17: u32 = 0;
	let mut x21: u32 = 0;
	let mut x24: u32 = 0;
	let mut x28: u32 = 0;
	let mut x30: u32 = 0;
	let [mut x1, mut x2, mut x4, mut x5, mut x7, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x18, mut x20, mut x25, mut x27, mut x23_0, mut x23_4] = [Z2; 19];
	let [mut x6, mut x8, mut x19, mut x22, mut x26, mut x29] = [Z4; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	x1 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x2 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t2, 200);
	let mut t3 = live;
	loop {
		let t4 = splat(4294967295u32);
		let t5 = cne_r(x2, t4);
		t3 = t3 & t5;
		if !any(&t3) { break; }
		let mut t6 = Z2;
		let t7 = ix_on(t3, t1);
		let t8 = ld_u64(x0b as *const u8, t7, 200);
		let t9 = ief9a5e5d927dcf60(l, lid0, t3, t8, x2);
		x4 = x2;
		let t10 = iota(0u32);
		let t11 = ix_on(t3, t10);
		let t12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t11, 80);
		let t13 = ix_on(t3, t10);
		let t14 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t13, 80);
		x5 = t12 - t14;
		let t15 = ix_on(t3, t10);
		let t16 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t15, 80);
		x2 = bsl_r(t3, t16, x2);
		let t17 = words2(t3);
		for j in 0..8 { if t17[j] != 0 { core::ptr::copy(((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), (x0b.wrapping_add(16u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 80); } }
		let t18 = ceq_r(x5, t0);
		let t19 = t3 & t18;
		if any(&t19) {
			t6 = t6 | t19;
		}
		let t20: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t6[r])));
		if any(&t20) {
			let t21 = ix_on(t20, t10);
			let t22 = ld_u8((t9.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t21, 80);
			let t23 = tst_r(t22, t22);
			let t24 = t20 & t23;
			if any(&t24) {
				let t25 = ix_on(t24, t1);
				let t26 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t25, 200);
				let t27 = cne_r(t26, t0);
				let mut t28 = Z4;
				let t29 = t24 & t27;
				let t30 = t24 & !t27;
				if any(&t29) {
					let t31 = ix_on(t29, t10);
					let t32 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t31, 80);
					let t33: R<2>;
					let t34 = bits(&t29);
					if t34.count_ones() <= 2 {
						let mut t35 = [0u32; 8];
						let mut t36 = t34;
						while t36 != 0 {
							let j = t36.trailing_zeros() as usize;
							t36 &= t36 - 1;
							let t37 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							t35[j] = t37;
						}
						t33 = regs2(t35);
					} else {
						let t38: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
						let t39: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
						let t40 = cat_w(lo(t38), lo(t39));
						let t41 = splat64(x0b as usize as u64) + t40;
						let t42 = cat_w(lo(t41), hi(t41));
						t33 = icf0024cbfeca44f8(l, lid0, t29, t42, t0);
					}
					let t43 = splat(8u32);
					let t44 = t43 * t33;
					let t45 = splat(648u32);
					let t46 = t45 + t44;
					let t47: R<2> = lo(t46);
					let t48 = t32 + cat_w(t47, Z2);
					let t49 = lda_u64(t48, t29);
					t28 = bsl_w(t29, t49, t28);
				}
				{
					let t50 = splat64(0u64);
					t28 = bsl_w(t30, t50, t28);
				}
				x6 = t28;
				let t51 = eq64(x6, splat64(0u64));
				let t52 = t24 & t51;
				if any(&t52) {
					let t53 = x1 + x5;
					x1 = bsl_r(t52, t53, x1);
					t6 = t6 | t52;
				}
				let t54: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t24[r], live[r]), t6[r])));
				if any(&t54) {
					let t55 = ix_on(t54, t10);
					let t56 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t55, 80);
					let t57 = t56 + splat64(632u64);
					x7 = lda_u32(t57, t54);
					let t58: R<4>;
					let t59 = bits(&t54);
					if t59.count_ones() <= 2 {
						let t60 = words4(x6);
						let t61 = words2(x7);
						let mut t62 = [0u32; 16];
						let mut t63 = t59;
						while t63 != 0 {
							let j = t63.trailing_zeros() as usize;
							t63 &= t63 - 1;
							let t64 = ie86df168e04c778f(l, lid0, splat(u32::MAX), (t60[8 + j] as u64) << 32 | t60[j] as u64, t61[j]);
							let t65: u64 = t64;
							t62[j] = t65 as u32;
							t62[8 + j] = (t65 >> 32) as u32;
						}
						t58 = regs4(t62);
					} else {
						t58 = ib9319917d47ffa77(l, lid0, t54, x6, x7);
					}
					x8 = t58;
					let t66 = ix_on(t54, t10);
					let t67 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t66, 80);
					let t68: R<4>;
					let t69 = bits(&t54);
					if t69.count_ones() <= 2 {
						let mut t70 = [0u32; 16];
						let mut t71 = t69;
						while t71 != 0 {
							let j = t71.trailing_zeros() as usize;
							t71 &= t71 - 1;
							let t72 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							let t73: u64 = t72 as u64;
							t70[j] = t73 as u32;
							t70[8 + j] = (t73 >> 32) as u32;
						}
						t68 = regs4(t70);
					} else {
						let t74: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
						let t75: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
						let t76 = cat_w(lo(t74), lo(t75));
						let t77 = splat64(x0b as usize as u64) + t76;
						let t78 = cat_w(lo(t77), hi(t77));
						t68 = i67f0783701390ef3(l, lid0, t54, t78, 0u32);
					}
					let t79: R<2>;
					let t80 = bits(&t54);
					if t80.count_ones() <= 2 {
						let t81 = words4(t68);
						let t82 = words2(x7);
						let mut t83 = [0u32; 8];
						let mut t84 = t80;
						while t84 != 0 {
							let j = t84.trailing_zeros() as usize;
							t84 &= t84 - 1;
							let t85 = i0564154e4e0dd4d3(l, lid0, splat(u32::MAX), ((t81[8 + j] as u64) << 32 | t81[j] as u64) as i64, t82[j]);
							t83[j] = t85;
						}
						t79 = regs2(t83);
					} else {
						t79 = i6d69a71eb8b38c81(l, lid0, t54, t68, x7);
					}
					let t86 = splat(4u32);
					let t87 = t86 * t79;
					let t88: R<2> = lo(t87);
					let t89 = x6 + cat_w(t88, Z2);
					let t90 = t67 + t89;
					x9 = lda_u32(t90, t54);
					let mut t91 = t54;
					loop {
						let t92 = cne_r(x9, t0);
						t91 = t91 & t92;
						if !any(&t91) { break; }
						let t93 = ix_on(t91, t10);
						let t94 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t93, 80);
						let t95 = t94 + x9;
						let t96 = splat(1u32);
						let t97 = t95 - t96;
						let t98 = ix_on(t91, t1);
						let t99 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t98, 200);
						let t100: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
						let t101: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
						let t102 = cat_w(lo(t100), lo(t101));
						let t103 = splat64(x0b as usize as u64) + t102;
						let t104 = cat_w(lo(t103), hi(t103));
						let t105 = ic7cfba02c40bfdae(l, lid0, t91, t104, t9.as_ptr() as *const u8, 0u32, t97, t99);
						let t106 = splat(0i32 as u32);
						let t107 = ceq_r(t105, t106);
						let t108 = t91 & t107;
						let mut t109: R<2> = t107;
						if any(&t108) {
							let t110 = ix_on(t108, t10);
							let t111 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t110, 80);
							let t112 = t111 + x9;
							let t113 = t112 - t96;
							let t114: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
							let t115: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
							let t116 = cat_w(lo(t114), lo(t115));
							let t117 = splat64(x0b as usize as u64) + t116;
							let t118 = cat_w(lo(t117), hi(t117));
							let t119 = ib8865a29cc6e953e(l, lid0, t108, t118, t9.as_ptr() as *const u8, 0u32, t113);
							let t120 = !t119;
							t109 = bsl_r(t108, t120, t109);
						}
						let t121 = t91 & t109;
						{
							let t122 = x1;
							x1 = x1 - t121;
						}
						let t123 = t91 & live;
						if any(&t123) {
							let t124 = ix_on(t123, t10);
							let t125 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t124, 80);
							let t126 = x9 - t96;
							let t127 = t86 * t126;
							let t128: R<2> = lo(t127);
							let t129 = x8 + cat_w(t128, Z2);
							let t130 = t125 + t129;
							let t131 = lda_u32(t130, t123);
							x9 = bsl_r(t123, t131, x9);
						}
					}
					t6 = t6 | t54;
				}
			}
			let t132: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t20[r], live[r]), t6[r])));
			if any(&t132) {
				let t133 = ix_on(t132, t1);
				let t134 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t133, 200);
				let t135 = cne_r(t134, t0);
				let t136 = t132 & t135;
				let mut t137: R<2> = t135;
				if any(&t136) {
					let t138: R<2>;
					let t139 = bits(&t136);
					if t139.count_ones() <= 2 {
						let t140 = words2(x4);
						let mut t141 = [0u32; 8];
						let mut t142 = t139;
						while t142 != 0 {
							let j = t142.trailing_zeros() as usize;
							t142 &= t142 - 1;
							let t143 = ica391756c013cc73(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t140[j]);
							t141[j] = if t143 { u32::MAX } else { 0 };
						}
						t138 = regs2(t141);
					} else {
						let t144: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
						let t145: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
						let t146 = cat_w(lo(t144), lo(t145));
						let t147 = splat64(x0b as usize as u64) + t146;
						let t148 = cat_w(lo(t147), hi(t147));
						t138 = i6889341d54229121(l, lid0, t136, t148, x4);
					}
					let t149 = !t138;
					t137 = bsl_r(t136, t149, t137);
				}
				let t150 = t132 & t137;
				if any(&t150) {
					t6 = t6 | t150;
				}
				let t151: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t132[r], live[r]), t6[r])));
				if any(&t151) {
					let t152: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
					let t153: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
					let t154 = cat_w(lo(t152), lo(t153));
					let t155 = splat64(x0b as usize as u64) + t154;
					let t156 = cat_w(lo(t155), hi(t155));
					let t157 = ib5fb2dcd880d4d0b(l, lid0, t151, t156, t9.as_ptr() as *const u8, 0u32);
					let t158 = t151 & t157;
					if any(&t158) {
						let t159 = ix_on(t158, t1);
						let t160 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t159, 200);
						let t161 = ix_on(t158, t1);
						let t162 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t161, 200);
						let t163 = t160 - t162;
						let t164 = x1 + t163;
						x1 = bsl_r(t158, t164, x1);
						t6 = t6 | t158;
					}
					let t165: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t151[r], live[r]), t6[r])));
					if any(&t165) {
						let t166 = ix_on(t165, t1);
						let t167 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t166, 200);
						let t168 = ceq_r(t167, t0);
						let t169 = t165 & t168;
						if any(&t169) {
							let t170 = x1 + x5;
							x1 = bsl_r(t169, t170, x1);
							t6 = t6 | t169;
						}
						let t171: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t165[r], live[r]), t6[r])));
						if any(&t171) {
							x10 = t0;
							let mut t172 = t171;
							loop {
								let t173 = ix_on(t172, t1);
								let t174 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t173, 200);
								let t175 = clt_r(x10, t174);
								let t176 = ix_on(t172, t10);
								let t177 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t176, 80);
								let t178 = clt_r(x10, t177);
								let t179 = t175 & t178;
								let t180 = t172 & t179;
								let mut t181: R<2> = t179;
								if any(&t180) {
									let t182 = ix_on(t180, t10);
									let t183 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t182, 80);
									let t184: R<2> = lo(x10);
									let t185 = t183 + cat_w(t184, Z2);
									let t186 = lda_u8(t185, t180);
									let t187: R<2>;
									let t188 = bits(&t180);
									if t188.count_ones() <= 2 {
										let t189 = words2(x10);
										let mut t190 = [0u32; 8];
										let mut t191 = t188;
										while t191 != 0 {
											let j = t191.trailing_zeros() as usize;
											t191 &= t191 - 1;
											let t192 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t189[j]);
											t190[j] = t192;
										}
										t187 = regs2(t190);
									} else {
										let t193: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
										let t194: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
										let t195 = cat_w(lo(t193), lo(t194));
										let t196 = splat64(x0b as usize as u64) + t195;
										let t197 = cat_w(lo(t196), hi(t196));
										t187 = icf0024cbfeca44f8(l, lid0, t180, t197, x10);
									}
									let t198 = ceq_r(t186, t187);
									t181 = bsl_r(t180, t198, t181);
								}
								t172 = t172 & t181;
								if !any(&t172) { break; }
								let t199 = x10;
								x10 = x10 - t172;
							}
							let t200 = ix_on(t171, t1);
							let t201 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t200, 200);
							let t202 = ceq_r(x10, t201);
							let t203 = t171 & t202;
							if any(&t203) {
								let t204 = ix_on(t203, t10);
								x11 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t204, 80);
								let t205 = ix_on(t203, t10);
								x12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t205, 80);
								let mut t206 = t203;
								loop {
									let t207 = clt_r(x11, x12);
									t206 = t206 & t207;
									if !any(&t206) { break; }
									let t208 = x11 + x12;
									x13 = R(core::array::from_fn(|r| vshlq_u32(t208[r], vdupq_n_s32(-1))));
									let t209: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
									let t210: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
									let t211 = cat_w(lo(t209), lo(t210));
									let t212 = splat64(x0b as usize as u64) + t211;
									let t213 = cat_w(lo(t212), hi(t212));
									let t214 = ic7cfba02c40bfdae(l, lid0, t206, t213, t9.as_ptr() as *const u8, 0u32, x13, x10);
									let t215 = splat(0i32 as u32);
									let t216: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t214[r]), vreinterpretq_s32_u32(t215[r]))));
									let t217 = t206 & t216;
									{
										let t218 = splat(1u32);
										let t219 = x13 + t218;
										x11 = bsl_r(t217, t219, x11);
									}
									let t220 = t206 & !t216;
									{
										x12 = bsl_r(t220, x13, x12);
									}
								}
								x14 = x11;
								let t221 = ix_on(t203, t10);
								x12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t221, 80);
								let mut t222 = t203;
								loop {
									let t223 = clt_r(x11, x12);
									t222 = t222 & t223;
									if !any(&t222) { break; }
									let t224 = x11 + x12;
									x15 = R(core::array::from_fn(|r| vshlq_u32(t224[r], vdupq_n_s32(-1))));
									let t225: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
									let t226: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
									let t227 = cat_w(lo(t225), lo(t226));
									let t228 = splat64(x0b as usize as u64) + t227;
									let t229 = cat_w(lo(t228), hi(t228));
									let t230 = ic7cfba02c40bfdae(l, lid0, t222, t229, t9.as_ptr() as *const u8, 0u32, x15, x10);
									let t231 = splat(0i32 as u32);
									let t232: R<2> = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(t230[r]), vreinterpretq_s32_u32(t231[r]))));
									let t233 = t222 & t232;
									{
										let t234 = splat(1u32);
										let t235 = x15 + t234;
										x11 = bsl_r(t233, t235, x11);
									}
									let t236 = t222 & !t232;
									{
										x12 = bsl_r(t236, x15, x12);
									}
								}
								let t237 = x11 - x14;
								let t238 = x1 + t237;
								x1 = bsl_r(t203, t238, x1);
								t6 = t6 | t203;
							}
							let t239: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t171[r], live[r]), t6[r])));
							if any(&t239) {
								x16 = t4;
								x17 = 0u32;
								let t240: R<2>;
								let t241 = bits(&t239);
								if t241.count_ones() <= 2 {
									let mut t242 = [0u32; 8];
									let mut t243 = t241;
									while t243 != 0 {
										let j = t243.trailing_zeros() as usize;
										t243 &= t243 - 1;
										let t244: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t245 = i8eb4362199b4fe16(l, lid0, splat(u32::MAX), t244);
										t242[j] = t245;
									}
									t240 = regs2(t242);
								} else {
									t240 = if0d8b5b59f0be40f(l, lid0, t239, t9.as_ptr() as *const u8, 0u32);
								}
								x18 = t240;
								let mut t246 = t239;
								loop {
									let t247 = splat(x17);
									let t248 = clt_r(t247, x18);
									let t249 = ceq_r(x16, t4);
									let t250 = t248 & t249;
									t246 = t246 & t250;
									if !any(&t246) { break; }
									let mut t251 = Z2;
									let t252: R<4>;
									let t253 = bits(&t246);
									if t253.count_ones() <= 2 {
										let mut t254 = [0u32; 16];
										let mut t255 = t253;
										while t255 != 0 {
											let j = t255.trailing_zeros() as usize;
											t255 &= t255 - 1;
											let t256: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t257 = ic74a0ba20f882411(l, lid0, splat(u32::MAX), t256, x17);
											let t258: u64 = t257 as usize as u64;
											t254[j] = t258 as u32;
											t254[8 + j] = (t258 >> 32) as u32;
										}
										t252 = regs4(t254);
									} else {
										t252 = ia40b53429d39a233(l, lid0, t246, t9.as_ptr() as *const u8, 0u32, x17);
									}
									x19 = t252;
									let t259 = addrs_w(x19, t246);
									let t260 = x19 + splat64(4u64);
									let t261: [usize; 8] = core::array::from_fn(|j| t259[j].wrapping_add(4u64 as u64 as usize));
									let t262 = ldj_u32(|j| (t261[j] as *const u8) as *const u8);
									let t263 = splat(2u32);
									let t264 = ceq_r(t262, t263);
									let t265 = x19 + splat64(0u64);
									let t266: [usize; 8] = core::array::from_fn(|j| t259[j].wrapping_add(0u64 as u64 as usize));
									let t267 = ldj_u32(|j| (t266[j] as *const u8) as *const u8);
									let t268 = ix_on(t246, t1);
									let t269 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t268, 200);
									let t270 = cge_r(t267, t269);
									x20 = t264 & t270;
									x21 = 0u32;
									let mut t271 = t246;
									loop {
										let t272 = ix_on(t271, t1);
										let t273 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t272, 200);
										let t274 = splat(x21);
										let t275 = clt_r(t274, t273);
										let t276 = t275 & x20;
										t271 = t271 & t276;
										if !any(&t271) { break; }
										let t277: R<2>;
										let t278 = bits(&t271);
										if t278.count_ones() <= 2 {
											let t279 = words4(x19);
											let mut t280 = [0u32; 8];
											let mut t281 = t278;
											while t281 != 0 {
												let j = t281.trailing_zeros() as usize;
												t281 &= t281 - 1;
												let t282 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t279[8 + j] as u64) << 32 | t279[j] as u64) as usize as *const u8, x21);
												t280[j] = t282;
											}
											t277 = regs2(t280);
										} else {
											let t283 = splat(x21);
											t277 = ifb0d6a70d95b3f3a(l, lid0, t271, x19, t283);
										}
										let t284: R<2>;
										let t285 = bits(&t271);
										if t285.count_ones() <= 2 {
											let mut t286 = [0u32; 8];
											let mut t287 = t285;
											while t287 != 0 {
												let j = t287.trailing_zeros() as usize;
												t287 &= t287 - 1;
												let t288 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x21);
												t286[j] = t288;
											}
											t284 = regs2(t286);
										} else {
											let t289: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
											let t290: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
											let t291 = cat_w(lo(t289), lo(t290));
											let t292 = splat64(x0b as usize as u64) + t291;
											let t293 = cat_w(lo(t292), hi(t292));
											let t294 = splat(x21);
											t284 = icf0024cbfeca44f8(l, lid0, t271, t293, t294);
										}
										let t295 = ceq_r(t277, t284);
										x20 = bsl_r(t271, t295, x20);
										let t296 = t271 & live;
										let t297 = x21;
										x21 = x21.wrapping_add(1u32);
									}
									let t298 = !x20;
									let t299 = t246 & t298;
									if any(&t299) {
										t251 = t251 | t299;
									}
									let t300: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t246[r], live[r]), t251[r])));
									if any(&t300) {
										let t301: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
										let t302: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
										let t303 = cat_w(lo(t301), lo(t302));
										let t304 = splat64(x0b as usize as u64) + t303;
										let t305 = cat_w(lo(t304), hi(t304));
										i99c1e613c9cca619(l, lid0, t300, t305, x19);
										let t306 = ix_on(t300, t1);
										let t307 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t306, 200);
										let t308 = ix_on(t300, t1);
										let t309 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t308, 200);
										let t310 = t307 - t309;
										x16 = bsl_r(t300, t310, x16);
									}
									let t311 = t246 & live;
									let t312 = x17;
									x17 = x17.wrapping_add(1u32);
								}
								let t313 = ceq_r(x16, t4);
								let t314 = ix_on(t239, t1);
								let t315 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t314, 200);
								let t316 = splat(1u32);
								let t317 = ceq_r(t315, t316);
								let t318 = t313 & t317;
								let t319 = ix_on(t239, t10);
								let t320 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t319, 80);
								let t321 = ne64(t320, splat64(0u64));
								let t322 = t318 & t321;
								let t323 = ix_on(t239, t10);
								let t324 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t323, 80);
								let t325 = splat(2u32);
								let t326 = cne_r(t324, t325);
								let t327 = t322 & t326;
								let t328 = t239 & t327;
								if any(&t328) {
									let t329 = ix_on(t328, t10);
									let t330 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t329, 80);
									let t331: R<2>;
									let t332 = bits(&t328);
									if t332.count_ones() <= 2 {
										let mut t333 = [0u32; 8];
										let mut t334 = t332;
										while t334 != 0 {
											let j = t334.trailing_zeros() as usize;
											t334 &= t334 - 1;
											let t335 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
											t333[j] = t335;
										}
										t331 = regs2(t333);
									} else {
										let t336: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
										let t337: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
										let t338 = cat_w(lo(t336), lo(t337));
										let t339 = splat64(x0b as usize as u64) + t338;
										let t340 = cat_w(lo(t339), hi(t339));
										t331 = icf0024cbfeca44f8(l, lid0, t328, t340, t0);
									}
									let t341: R<4>;
									let t342 = bits(&t328);
									if t342.count_ones() <= 2 {
										let t343 = words4(t330);
										let t344 = words2(t331);
										let mut t345 = [0u32; 16];
										let mut t346 = t342;
										while t346 != 0 {
											let j = t346.trailing_zeros() as usize;
											t346 &= t346 - 1;
											let t347 = i628b15295eef7236(l, lid0, splat(u32::MAX), ((t343[8 + j] as u64) << 32 | t343[j] as u64) as usize as *const u8, t344[j]);
											let t348: u64 = t347 as usize as u64;
											t345[j] = t348 as u32;
											t345[8 + j] = (t348 >> 32) as u32;
										}
										t341 = regs4(t345);
									} else {
										t341 = i36d67f34075042e9(l, lid0, t328, t330, t331);
									}
									x22 = t341;
									let t349 = addrs_w(x22, t328);
									let t350 = ne64(x22, splat64(0u64));
									let t351 = t328 & t350;
									if any(&t351) {
										let t352: R<4>;
										let t353 = bits(&t351);
										if t353.count_ones() <= 2 {
											let mut t354 = [0u32; 16];
											let mut t355 = t353;
											while t355 != 0 {
												let j = t355.trailing_zeros() as usize;
												t355 &= t355 - 1;
												let t356 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
												let t357: u64 = t356 as u64;
												t354[j] = t357 as u32;
												t354[8 + j] = (t357 >> 32) as u32;
											}
											t352 = regs4(t354);
										} else {
											let t358: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
											let t359: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
											let t360 = cat_w(lo(t358), lo(t359));
											let t361 = splat64(x0b as usize as u64) + t360;
											let t362 = cat_w(lo(t361), hi(t361));
											t352 = i67f0783701390ef3(l, lid0, t351, t362, 0u32);
										}
										let t363 = i581794477f5ef7a3(l, lid0, t351, x22, t352);
										let t364 = ix_on(t351, t10);
										let t365 = ld_u32((t363.as_ptr() as *const u8) as *const u8, t364, 8);
										x23_0 = bsl_r(t351, t365, x23_0);
										let t366 = ix_on(t351, t10);
										let t367 = ld_u32((t363.as_ptr() as *const u8).wrapping_add(4) as *const u8, t366, 8);
										x23_4 = bsl_r(t351, t367, x23_4);
										let t368 = x23_4 - x23_0;
										x16 = bsl_r(t351, t368, x16);
									}
								}
								x24 = 0u32;
								let t369: R<2>;
								let t370 = bits(&t239);
								if t370.count_ones() <= 2 {
									let mut t371 = [0u32; 8];
									let mut t372 = t370;
									while t372 != 0 {
										let j = t372.trailing_zeros() as usize;
										t372 &= t372 - 1;
										let t373: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t374 = i8eb4362199b4fe16(l, lid0, splat(u32::MAX), t373);
										t371[j] = t374;
									}
									t369 = regs2(t371);
								} else {
									t369 = if0d8b5b59f0be40f(l, lid0, t239, t9.as_ptr() as *const u8, 0u32);
								}
								x25 = t369;
								let mut t375 = t239;
								loop {
									let t376 = splat(x24);
									let t377 = clt_r(t376, x25);
									let t378 = ceq_r(x16, t4);
									let t379 = t377 & t378;
									t375 = t375 & t379;
									if !any(&t375) { break; }
									let mut t380 = Z2;
									let t381: R<4>;
									let t382 = bits(&t375);
									if t382.count_ones() <= 2 {
										let mut t383 = [0u32; 16];
										let mut t384 = t382;
										while t384 != 0 {
											let j = t384.trailing_zeros() as usize;
											t384 &= t384 - 1;
											let t385: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t386 = ic74a0ba20f882411(l, lid0, splat(u32::MAX), t385, x24);
											let t387: u64 = t386 as usize as u64;
											t383[j] = t387 as u32;
											t383[8 + j] = (t387 >> 32) as u32;
										}
										t381 = regs4(t383);
									} else {
										t381 = ia40b53429d39a233(l, lid0, t375, t9.as_ptr() as *const u8, 0u32, x24);
									}
									x26 = t381;
									let t388 = addrs_w(x26, t375);
									let t389 = x26 + splat64(4u64);
									let t390: [usize; 8] = core::array::from_fn(|j| t388[j].wrapping_add(4u64 as u64 as usize));
									let t391 = ldj_u32(|j| (t390[j] as *const u8) as *const u8);
									let t392 = ceq_r(t391, t0);
									let t393 = x26 + splat64(0u64);
									let t394: [usize; 8] = core::array::from_fn(|j| t388[j].wrapping_add(0u64 as u64 as usize));
									let t395 = ldj_u32(|j| (t394[j] as *const u8) as *const u8);
									let t396 = ix_on(t375, t1);
									let t397 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t396, 200);
									let t398 = ceq_r(t395, t397);
									x27 = t392 & t398;
									x28 = 0u32;
									let mut t399 = t375;
									loop {
										let t400 = ix_on(t399, t1);
										let t401 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t400, 200);
										let t402 = splat(x28);
										let t403 = clt_r(t402, t401);
										let t404 = t403 & x27;
										t399 = t399 & t404;
										if !any(&t399) { break; }
										let t405: R<2>;
										let t406 = bits(&t399);
										if t406.count_ones() <= 2 {
											let t407 = words4(x26);
											let mut t408 = [0u32; 8];
											let mut t409 = t406;
											while t409 != 0 {
												let j = t409.trailing_zeros() as usize;
												t409 &= t409 - 1;
												let t410 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t407[8 + j] as u64) << 32 | t407[j] as u64) as usize as *const u8, x28);
												t408[j] = t410;
											}
											t405 = regs2(t408);
										} else {
											let t411 = splat(x28);
											t405 = ifb0d6a70d95b3f3a(l, lid0, t399, x26, t411);
										}
										let t412: R<2>;
										let t413 = bits(&t399);
										if t413.count_ones() <= 2 {
											let mut t414 = [0u32; 8];
											let mut t415 = t413;
											while t415 != 0 {
												let j = t415.trailing_zeros() as usize;
												t415 &= t415 - 1;
												let t416 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x28);
												t414[j] = t416;
											}
											t412 = regs2(t414);
										} else {
											let t417: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
											let t418: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
											let t419 = cat_w(lo(t417), lo(t418));
											let t420 = splat64(x0b as usize as u64) + t419;
											let t421 = cat_w(lo(t420), hi(t420));
											let t422 = splat(x28);
											t412 = icf0024cbfeca44f8(l, lid0, t399, t421, t422);
										}
										let t423 = ceq_r(t405, t412);
										x27 = bsl_r(t399, t423, x27);
										let t424 = t399 & live;
										let t425 = x28;
										x28 = x28.wrapping_add(1u32);
									}
									let t426 = !x27;
									let t427 = t375 & t426;
									if any(&t427) {
										t380 = t380 | t427;
									}
									let t428: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t375[r], live[r]), t380[r])));
									if any(&t428) {
										x29 = splat64(2611923443488327891u64);
										x30 = 0u32;
										let mut t429 = t428;
										loop {
											let t430 = ix_on(t429, t1);
											let t431 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t430, 200);
											let t432 = splat(x30);
											let t433 = clt_r(t432, t431);
											t429 = t429 & t433;
											if !any(&t429) { break; }
											let t434 = ix_on(t429, t10);
											let t435 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t434, 80);
											let t436: R<4>;
											let t437 = bits(&t429);
											if t437.count_ones() <= 2 {
												let mut t438 = [0u32; 16];
												let mut t439 = t437;
												while t439 != 0 {
													let j = t439.trailing_zeros() as usize;
													t439 &= t439 - 1;
													let t440 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x30);
													let t441: u64 = t440 as u64;
													t438[j] = t441 as u32;
													t438[8 + j] = (t441 >> 32) as u32;
												}
												t436 = regs4(t438);
											} else {
												let t442: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
												let t443: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
												let t444 = cat_w(lo(t442), lo(t443));
												let t445 = splat64(x0b as usize as u64) + t444;
												let t446 = cat_w(lo(t445), hi(t445));
												t436 = i67f0783701390ef3(l, lid0, t429, t446, x30);
											}
											let t447: R<4>;
											let t448 = bits(&t429);
											if t448.count_ones() <= 2 {
												let t449 = words4(t435);
												let t450 = words4(x29);
												let t451 = words4(t436);
												let mut t452 = [0u32; 16];
												let mut t453 = t448;
												while t453 != 0 {
													let j = t453.trailing_zeros() as usize;
													t453 &= t453 - 1;
													let t454 = i643aab572f1ef094(l, lid0, splat(u32::MAX), ((t449[8 + j] as u64) << 32 | t449[j] as u64) as usize as *const u8, 0u32, (t450[8 + j] as u64) << 32 | t450[j] as u64, (t451[8 + j] as u64) << 32 | t451[j] as u64);
													let t455: u64 = t454;
													t452[j] = t455 as u32;
													t452[8 + j] = (t455 >> 32) as u32;
												}
												t447 = regs4(t452);
											} else {
												t447 = icc0936314fd6ce59(l, lid0, t429, t435, 0u32, x29, t436);
											}
											x29 = bsl_w(t429, t447, x29);
											let t456 = t429 & live;
											let t457 = x30;
											x30 = x30.wrapping_add(1u32);
										}
										let t458 = ix_on(t428, t10);
										let t459 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t458, 80);
										let t460: R<4>;
										let t461 = bits(&t428);
										if t461.count_ones() <= 2 {
											let t462 = words4(t459);
											let t463 = words4(x29);
											let mut t464 = [0u32; 16];
											let mut t465 = t461;
											while t465 != 0 {
												let j = t465.trailing_zeros() as usize;
												t465 &= t465 - 1;
												let t466 = i3e811829acc2f529(l, lid0, splat(u32::MAX), ((t462[8 + j] as u64) << 32 | t462[j] as u64) as usize as *const u8, 0u32, x24, (t463[8 + j] as u64) << 32 | t463[j] as u64);
												let t467: u64 = t466;
												t464[j] = t467 as u32;
												t464[8 + j] = (t467 >> 32) as u32;
											}
											t460 = regs4(t464);
										} else {
											t460 = i121ee0d20bc50bf1(l, lid0, t428, t459, 0u32, x24, x29);
										}
										let t468: R<2> = lo(t460);
										x16 = bsl_r(t428, t468, x16);
									}
									let t469 = t375 & live;
									let t470 = x24;
									x24 = x24.wrapping_add(1u32);
								}
								let t471 = ceq_r(x16, t4);
								let mut t472 = Z2;
								let t473 = t239 & t471;
								let t474 = t239 & !t471;
								{
									t472 = bsl_r(t473, x5, t472);
								}
								{
									t472 = bsl_r(t474, x16, t472);
								}
								let t475 = x1 + t472;
								x1 = bsl_r(t239, t475, x1);
							}
						}
					}
				}
			}
		}
		let t476 = t3 & live;
	}
	res = x1;
	return res;
}

/// `ukl_sg_inclusive_sum`.
#[inline]
pub(super) unsafe fn i6febb20068fdc779(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i55f9ebaafbad9858(l, lid0, live, x0, x1);
	return res;
}

/// `sk_add_shared`.
pub(super) unsafe fn i6fecfff11814710f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>) -> R<4> {
	let [mut x3, mut x4] = [Z2; 2];
	let [mut x2, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x2 = ia759442367c80db3(l, lid0, live, x1);
	x3 = id3920262b53e903a(l, lid0, live, x2);
	x4 = i43d0fbee369d1fce(l, lid0, live, x2);
	ib2ebf4934e4a0fa4(l, lid0, live, x0, x3, x4);
	let t0 = ice2ec0769c6f4f4a(l, lid0, live, x2);
	let t1 = i9d70ab63abee4082(l, lid0, live, x2);
	i5913919535e29cd7(l, lid0, live, x0.wrapping_add(336usize), t0, t1);
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (3u64)) {
		let t2 = ib0878767ac240d2f(l, lid0, live, x3, x4);
		let t3 = splat(1u32);
		i8a7bcc05fe540ca0(l, lid0, live, x0.wrapping_add(51536usize), t2, t3);
		res = splat64(0u64);
		return res;
	}
	let t4 = i68763132ef77cfc5(l, lid0, live, x0, x1);
	let t5: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t4[r])));
	let t6: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t4[r])));
	let t7 = cat_w(t5, t6);
	let t8 = splat64(x0.wrapping_add(2384usize) as usize as u64) + t7;
	let t9 = cat_w(lo(t8), hi(t8));
	let t10 = splat(1u32);
	let t11 = i1e5b5188ef48fa5e(l, lid0, live, t9, t10);
	x5 = cat_w(lo(t11), Z2);
	let t12 = splat64(2u64) * x5;
	res = t12 + splat64(1u64);
	return res;
}

/// `clif_rows_at`.
pub(super) unsafe fn i700e2779ad82688c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = (x0.wrapping_add((x4.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	x8 = i71ceda5bf5278232(l, lid0, live, x0, x4, x6);
	x9 = ief37e0268e2e6fe0(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `k0_places`.
#[inline]
pub(super) unsafe fn i70452d9e111f4238(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 420u32.wrapping_add(4u32.wrapping_mul(x0.wrapping_add(1u32)));
	return res;
}

/// `enc_for_reads`.
pub(super) unsafe fn i708b60f102502794(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> [[u8; 64]; 8] {
	let mut x2: u32 = 0;
	let mut x3: u64 = 0;
	let [mut x4_0, mut x4_4, mut x4_8, mut x4_12, mut x4_16, mut x4_20, mut x4_24, mut x4_28, mut x4_32, mut x4_36, mut x4_40, mut x4_44, mut x4_48, mut x4_52, mut x4_56, mut x4_60] = [Z2; 16];
	let mut live = k;
	let mut res: [[u8; 64]; 8] = [[0u8; 64]; 8];
	if !any(&live) { return res; }
	let t0 = ib4940f469f105292(l, lid0, live, x0, 32u32);
	x3 = i15a3dc5b36c3c512(l, lid0, live, t0.as_ptr());
	let t1: R<2> = lo(x1);
	let t2 = ge64(splat64(x3), cat_w(t1, Z2));
	let t3: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x3 >= 2u64 { u32::MAX } else { 0 }), t2[r])));
	let t4 = t3 & live;
	if any(&t4) {
		let t5 = i3fc7d3a6ccc7683d(l, lid0, live, t0.as_ptr(), x1);
		let t6 = iota(0u32);
		let t7 = ix_on(live, t6);
		x4_0 = ld_u32((t5.as_ptr() as *const u8) as *const u8, t7, 64);
		let t8 = ix_on(live, t6);
		x4_4 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(4) as *const u8, t8, 64);
		let t9 = ix_on(live, t6);
		x4_8 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 64);
		let t10 = ix_on(live, t6);
		x4_12 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(12) as *const u8, t10, 64);
		let t11 = ix_on(live, t6);
		x4_16 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(16) as *const u8, t11, 64);
		let t12 = ix_on(live, t6);
		x4_20 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(20) as *const u8, t12, 64);
		let t13 = ix_on(live, t6);
		x4_24 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(24) as *const u8, t13, 64);
		let t14 = ix_on(live, t6);
		x4_28 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(28) as *const u8, t14, 64);
		let t15 = ix_on(live, t6);
		x4_32 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(32) as *const u8, t15, 64);
		let t16 = ix_on(live, t6);
		x4_36 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(36) as *const u8, t16, 64);
		let t17 = ix_on(live, t6);
		x4_40 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(40) as *const u8, t17, 64);
		let t18 = ix_on(live, t6);
		x4_44 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(44) as *const u8, t18, 64);
		let t19 = ix_on(live, t6);
		x4_48 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(48) as *const u8, t19, 64);
		let t20 = ix_on(live, t6);
		x4_52 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(52) as *const u8, t20, 64);
		let t21 = ix_on(live, t6);
		x4_56 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(56) as *const u8, t21, 64);
		let t22 = ix_on(live, t6);
		x4_60 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(60) as *const u8, t22, 64);
		let t23 = splat(5u32);
		let t24 = ceq_r(x4_0, t23);
		let t25 = t24 & live;
		if any(&t25) {
			let mut t26 = [[0u8; 64]; 8];
			let t27 = words2(x4_0);
			let t28 = words2(x4_4);
			let t29 = words2(x4_8);
			let t30 = words2(x4_12);
			let t31 = words2(x4_16);
			let t32 = words2(x4_20);
			let t33 = words2(x4_24);
			let t34 = words2(x4_28);
			let t35 = words2(x4_32);
			let t36 = words2(x4_36);
			let t37 = words2(x4_40);
			let t38 = words2(x4_44);
			let t39 = words2(x4_48);
			let t40 = words2(x4_52);
			let t41 = words2(x4_56);
			let t42 = words2(x4_60);
			for j in 0..8 { (t26[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t27[j]); (t26[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t28[j]); (t26[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t29[j]); (t26[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t30[j]); (t26[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t31[j]); (t26[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t32[j]); (t26[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t33[j]); (t26[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t34[j]); (t26[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t35[j]); (t26[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t36[j]); (t26[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t37[j]); (t26[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t38[j]); (t26[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t39[j]); (t26[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t40[j]); (t26[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t41[j]); (t26[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t42[j]); }
			for j in 0..8 { { res[j] = (((t26.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
			return res;
		}
	}
	let t43 = i3e465b6921b1ab87(l, lid0, live, t0.as_ptr());
	for j in 0..8 { { res[j] = (t43.as_ptr() as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `packed_col`.
#[inline]
pub(super) unsafe fn i709023ec907c37f3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	let t0 = ie0ed307f4b175115(l, lid0, live, x0, 32u32, 8u32);
	res = x0.wrapping_add((t0 as u64) as usize).wrapping_add((x1.wrapping_mul(136u32) as u64) as usize);
	return res;
}

/// `merge_open_inner`.
pub(super) unsafe fn i70a782e695bb2dae(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let mut x18: u32 = 0;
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
	let t15 = idd32b09375fe1f49(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i8011cc25480912c7(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	ia8da2ca4a706dc2d(l, lid0, t17.as_ptr(), x9, x10, arg8);
	let t18 = iota(x9);
	let t19 = Z2;
	let t20 = cne_r(t18, t19);
	let t21 = !t20;
	let mut t22: R<2> = t20;
	if any(&t21) {
		let t23: R<2>;
		let t24 = bits(&t21);
		if t24.count_ones() <= 2 {
			let mut t25 = [0u32; 8];
			let mut t26 = t24;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = i736016fbe3cc6873(l, lid0, splat(u32::MAX), t17.as_ptr());
				t25[j] = if t27 { u32::MAX } else { 0 };
			}
			t23 = regs2(t25);
		} else {
			let t28 = i736016fbe3cc6873(l, lid0, t21, t17.as_ptr());
			t23 = splat(if t28 { u32::MAX } else { 0 });
		}
		t22 = bsl_r(t21, t23, t22);
	}
	{
		live = live & !t22;
	}
	if any(&live) {
		let t29 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t30 = i328d74c65302bc47(l, lid0, live, (t15.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned(), t29, (arg2.wrapping_add(16usize) as *const u32).read_unaligned(), x17.wrapping_add(432usize));
		if !(t30) {
			iac92274433ecaf80(l, lid0, live, t17.as_ptr(), 6u32);
			return;
		}
		let t31 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t32 = i5530df9743aa1ba0(l, lid0, live, t17.as_ptr());
		let t33 = i7f6576c8cc8f6078(l, lid0, live, t31, t15.as_ptr(), t32);
		i17ae5b67f67d7b6e(l, lid0, live, t15.as_ptr(), t17.as_ptr(), x17, t33.as_ptr(), 2u32, arg5);
		let t34 = ia64281cdbdba3f28(l, lid0, live, arg5);
		if !(t34) {
			let t35 = ib06c396f4e9470e4(l, lid0, live, t15.as_ptr(), x17);
			iedc95c3f66dd6381(l, lid0, live, x17, t35.as_ptr(), arg5);
		}
		let t36 = ia64281cdbdba3f28(l, lid0, live, arg5);
		if !(t36) {
			let t37 = ib06c396f4e9470e4(l, lid0, live, t15.as_ptr(), x17);
			i68316b089353d6af(l, lid0, live, t15.as_ptr(), x17, t37.as_ptr(), arg5);
		}
	}
}

/// `merge_places_inner`.
pub(super) unsafe fn i70c2aa5f7bc518e8(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x15 = Z2;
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
		let t11 = i7761051ecbad1227(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i31dbde9244ca8182(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ix_on(live, t13);
		let t21 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t20, 64);
		let t22 = ix_on(live, t13);
		let t23 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t22, 104);
		let t24 = ix_on(live, t13);
		let t25 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t24, 104);
		x15 = ic7aab19cdb1ec431(l, lid0, live, t21, 32u32, t23, t25);
		let t26 = ix_on(live, t13);
		let t27 = ld_u64((t11.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t26, 48);
		let t28 = ie97465fd132fcc5e(l, lid0, live, t27);
		let t29 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t30 = t28 * t29;
		let t31 = clt_r(t0, t30);
		let t32 = live & t31;
		if any(&t32) {
			let t33 = i4367f4c19bc20b8b(l, lid0, t32, t11.as_ptr() as *const u8, 0u32, x13);
			i1dfe8a14702a896f(l, lid0, t32, t11.as_ptr() as *const u8, 0u32, x13, t33.as_ptr() as *const u8, 0u32, x10);
		}
		let t34 = i64061235876550ca(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t35 = clt_r(t0, t34);
		let t36 = live & t35;
		if any(&t36) {
			i5252260cdb397e23(l, lid0, t36, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, x10);
		}
		let t37 = if71359aadf1d9fd1(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t38 = ix_on(live, t13);
		let t39 = ld_u32((t37.as_ptr() as *const u8) as *const u8, t38, 216);
		let t40 = if71359aadf1d9fd1(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t41 = ix_on(live, t13);
		let t42 = ld_u32((t40.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t41, 216);
		let t43 = t39 + t42;
		let t44 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t45 = t43 * t44;
		let t46 = clt_r(t0, t45);
		let t47 = live & t46;
		if any(&t47) {
			let t48 = i4367f4c19bc20b8b(l, lid0, t47, t11.as_ptr() as *const u8, 0u32, x13);
			id4fdcd67feb3052b(l, lid0, t47, x13, t19.as_ptr() as *const u8, 0u32, t48.as_ptr() as *const u8, 0u32, x15, x10);
		}
		let t49 = if71359aadf1d9fd1(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t50 = ix_on(live, t13);
		let t51 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t50, 216);
		let t52 = i4367f4c19bc20b8b(l, lid0, live, t11.as_ptr() as *const u8, 0u32, x13);
		let t53 = ix_on(live, t13);
		let t54 = ld_u32((t52.as_ptr() as *const u8).wrapping_add(228u64 as usize) as *const u8, t53, 312);
		let t55 = splat(1u32);
		let t56 = t54 + t55;
		let t57 = t51 * t56;
		let t58 = clt_r(t0, t57);
		let t59 = live & t58;
		if any(&t59) {
			let t60 = i4367f4c19bc20b8b(l, lid0, t59, t11.as_ptr() as *const u8, 0u32, x13);
			let t61 = bits(&t59);
			if t61.count_ones() <= 2 {
				let t62 = words2(x15);
				let mut t63 = t61;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64: *const u8 = ((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(104));
					let t65: *const u8 = ((t60.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(312));
					i8ed4fdab4c5b9d61(l, lid0, x13, t64, t65, t62[j], x10.wrapping_add(j as u32));
				}
			} else {
				i12d9a258c735a3ef(l, lid0, t59, x13, t19.as_ptr() as *const u8, 0u32, t60.as_ptr() as *const u8, 0u32, x15, x10);
			}
		}
	}
}

/// `rr_sym_text`.
#[inline]
pub(super) unsafe fn i70eaec09a0f80a70(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i615bbdcd81715c06(l, lid0, live, x0, x1);
	res = ((x0.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(t0 as usize) as *const u32).read_unaligned();
	return res;
}

/// `wv_count_before`.
pub(super) unsafe fn i715abe5b6aa54eb5(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<2>, x4: R<2>, x5: R<2>) -> R<4> {
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	let t0 = splat64(x1 as usize as u64);
	x6 = iac98e9ce7091c25a(l, lid0, live, t0, x5, 2u32);
	x7 = ic930150d6ba5c3a4(l, lid0, live, arg0, x2, x3, x4, x6);
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(x7, t1);
	let mut t3 = Z4;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = splat64(0i64 as u64);
		t3 = bsl_w(t4, t6, t3);
	}
	if any(&t5) {
		let t7 = splat64(arg0 as usize as u64);
		let t8 = ib22974c45b223b2c(l, lid0, t5, t7, x6, x7, x4);
		t3 = bsl_w(t5, t8, t3);
	}
	res = t3;
	return res;
}

/// `layer_serves`.
pub(super) unsafe fn i716590d17d40a01a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x3, mut x6, mut x8, mut x9, mut x10] = [Z2; 5];
	let mut x7 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	let t1 = ceq_r(x2, t0);
	let t2 = t1 & live;
	if any(&t2) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t3 = iota(x0i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t4, 80);
	x3 = cle_r(x2, t5);
	x4 = 0u32;
	let mut t6 = live;
	loop {
		let t7 = bits(&t6);
		if t7.count_ones() <= 2 {
			let mut t8 = t7;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = words4(x1);
				let mut x1_j: u64 = (t9[8 + j] as u64) << 32 | t9[j] as u64;
				let t10 = words2(x2);
				let mut x2_j: u32 = t10[j];
				let t11 = words2(x3);
				let mut x3_j: bool = t11[j] != 0;
				let mut x4_j: u32 = x4;
				loop {
					let mut t12: bool = x4_j < x2_j;
					if t12 {
						t12 = x3_j;
					}
					if !t12 { break; }
					x3_j = ((((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(80)) as usize as u64) as u64).wrapping_add(24u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as u32) == ((x1_j.wrapping_shr((4u32.wrapping_mul(x4_j) as u64) as u32) as u32) & 15u32);
					let t13 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t14 = words2(x3);
				t14[j] = if x3_j { u32::MAX } else { 0 };
				x3 = regs2(t14);
			}
			break;
		}
		let t15 = splat(x4);
		let t16 = clt_r(t15, x2);
		let t17 = t16 & x3;
		t6 = t6 & t17;
		if !any(&t6) { break; }
		let t18 = ix_on(t6, t3);
		let t19 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t18, 80);
		let t20 = t19 + splat64(x4 as u64);
		let t21 = lda_u8(t20, t6);
		let t22 = shr64(x1, (4u32.wrapping_mul(x4) as u64) as u32);
		let t23: R<2> = lo(t22);
		let t24 = splat(15u32);
		let t25 = t23 & t24;
		let t26 = ceq_r(t21, t25);
		x3 = bsl_r(t6, t26, x3);
		let t27 = t6 & live;
		let t28 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t29 = live & x3;
	{
		let t30 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t29, t30, res);
		live = live & !t29;
	}
	if any(&live) {
		let t31 = splat(1u32);
		let t32 = ceq_r(x2, t31);
		let t33 = ix_on(live, t3);
		let t34 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t33, 80);
		let t35 = ne64(t34, splat64(0u64));
		let t36 = t32 & t35;
		let t37 = ix_on(live, t3);
		let t38 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t37, 80);
		let t39 = splat(2u32);
		let t40 = cne_r(t38, t39);
		let t41 = t36 & t40;
		let t42 = live & t41;
		let mut t43: R<2> = t41;
		if any(&t42) {
			let t44 = ix_on(t42, t3);
			let t45 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t44, 80);
			let t46: R<2> = lo(x1);
			let t47 = splat(15u32);
			let t48 = t46 & t47;
			let t49: R<4>;
			let t50 = bits(&t42);
			if t50.count_ones() <= 2 {
				let t51 = words4(t45);
				let t52 = words2(t48);
				let mut t53 = [0u32; 16];
				let mut t54 = t50;
				while t54 != 0 {
					let j = t54.trailing_zeros() as usize;
					t54 &= t54 - 1;
					let t55 = i628b15295eef7236(l, lid0, splat(u32::MAX), ((t51[8 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, t52[j]);
					let t56: u64 = t55 as usize as u64;
					t53[j] = t56 as u32;
					t53[8 + j] = (t56 >> 32) as u32;
				}
				t49 = regs4(t53);
			} else {
				t49 = i36d67f34075042e9(l, lid0, t42, t45, t48);
			}
			let t57 = ne64(t49, splat64(0u64));
			t43 = bsl_r(t42, t57, t43);
		}
		let t58 = live & t43;
		{
			let t59 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t58, t59, res);
			live = live & !t58;
		}
		if any(&live) {
			x5 = 0u32;
			let t60: R<2>;
			let t61 = bits(&live);
			if t61.count_ones() <= 2 {
				let mut t62 = [0u32; 8];
				let mut t63 = t61;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64 = i8eb4362199b4fe16(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(80)));
					t62[j] = t64;
				}
				t60 = regs2(t62);
			} else {
				t60 = if0d8b5b59f0be40f(l, lid0, live, x0b, x0i);
			}
			x6 = t60;
			let mut t65 = live;
			loop {
				let t66 = splat(x5);
				let t67 = clt_r(t66, x6);
				t65 = t65 & t67;
				if !any(&t65) { break; }
				let t68: R<4>;
				let t69 = bits(&t65);
				if t69.count_ones() <= 2 {
					let mut t70 = [0u32; 16];
					let mut t71 = t69;
					while t71 != 0 {
						let j = t71.trailing_zeros() as usize;
						t71 &= t71 - 1;
						let t72 = ic74a0ba20f882411(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(80)), x5);
						let t73: u64 = t72 as usize as u64;
						t70[j] = t73 as u32;
						t70[8 + j] = (t73 >> 32) as u32;
					}
					t68 = regs4(t70);
				} else {
					t68 = ia40b53429d39a233(l, lid0, t65, x0b, x0i, x5);
				}
				x7 = t68;
				let t74 = addrs_w(x7, t65);
				let t75 = x7 + splat64(0u64);
				let t76: [usize; 8] = core::array::from_fn(|j| t74[j].wrapping_add(0u64 as u64 as usize));
				x8 = ldj_u32(|j| (t76[j] as *const u8) as *const u8);
				let t77 = x7 + splat64(4u64);
				let t78: [usize; 8] = core::array::from_fn(|j| t74[j].wrapping_add(4u64 as u64 as usize));
				x9 = ldj_u32(|j| (t78[j] as *const u8) as *const u8);
				let t79 = ceq_r(x9, t39);
				let t80 = splat(3u32);
				let t81 = ceq_r(x9, t80);
				let t82 = t79 | t81;
				let mut t83 = Z2;
				let t84 = t65 & t82;
				let t85 = t65 & !t82;
				{
					let t86 = cge_r(x8, x2);
					let t87: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t86[r])));
					t83 = bsl_r(t84, t87, t83);
				}
				{
					let t88 = ceq_r(x9, t0);
					let t89 = ceq_r(x8, x2);
					let t90 = t88 & t89;
					let t91: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t90[r])));
					t83 = bsl_r(t85, t91, t83);
				}
				x10 = tst_r(t83, t83);
				x11 = 0u32;
				let mut t92 = t65;
				loop {
					let t93 = splat(x11);
					let t94 = clt_r(t93, x2);
					let t95 = t94 & x10;
					t92 = t92 & t95;
					if !any(&t92) { break; }
					let t96: R<2>;
					let t97 = bits(&t92);
					if t97.count_ones() <= 2 {
						let t98 = words4(x7);
						let mut t99 = [0u32; 8];
						let mut t100 = t97;
						while t100 != 0 {
							let j = t100.trailing_zeros() as usize;
							t100 &= t100 - 1;
							let t101 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t98[8 + j] as u64) << 32 | t98[j] as u64) as usize as *const u8, x11);
							t99[j] = t101;
						}
						t96 = regs2(t99);
					} else {
						let t102 = splat(x11);
						t96 = ifb0d6a70d95b3f3a(l, lid0, t92, x7, t102);
					}
					let t103 = shr64(x1, (4u32.wrapping_mul(x11) as u64) as u32);
					let t104: R<2> = lo(t103);
					let t105 = splat(15u32);
					let t106 = t104 & t105;
					let t107 = ceq_r(t96, t106);
					x10 = bsl_r(t92, t107, x10);
					let t108 = t92 & live;
					let t109 = x11;
					x11 = x11.wrapping_add(1u32);
				}
				let t110 = t65 & x10;
				{
					let t111 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t110, t111, res);
					live = live & !t110;
				}
				let t112 = t65 & live;
				let t113 = x5;
				x5 = x5.wrapping_add(1u32);
				t65 = t65 & live;
			}
			if any(&live) {
				let t114 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t114, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `ch_derived`.
pub(super) unsafe fn i716b424fdf467c2e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	x2 = 0u32;
	x3 = ic456bd3858f50895(l, lid0, live, a1, a0);
	let mut t0 = live;
	loop {
		let t1 = splat(if x2 < x3 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = iccacc8b505a3d838(l, lid0, t0, a1, a0, x2);
		let t3 = t0 & t2;
		let mut t4: R<2> = t2;
		if any(&t3) {
			let t5 = i19d93625fe46e577(l, lid0, t3, a1, a0, x2, 2u32);
			let t6 = eq64(t5, x1);
			t4 = bsl_r(t3, t6, t4);
		}
		let t7 = t0 & t4;
		{
			let t8 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t7, t8, res);
			live = live & !t7;
		}
		let t9 = t0 & live;
		let t10 = x2;
		x2 = x2.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t11, res);
		live = live & !live;
	}
	res
}

/// `clif_rows_col`.
pub(super) unsafe fn i71ceda5bf5278232(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = 0u32;
	x4 = 0u32;
	x3 = x1;
	x4 = x2;
	x5 = (x0.wrapping_add((x3.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x6 = (x5 as i32) as u32;
	x7 = x3.wrapping_add(24u32);
	x8 = x7 & (18446744073709551608u64 as u32);
	x9 = x6.wrapping_mul(8u32);
	x10 = x8.wrapping_add(x9);
	x11 = x4;
	x12 = x11.wrapping_mul(776u32);
	x13 = x10.wrapping_add(x12);
	res = x13;
	return res;
}

/// `enc_form`.
pub(super) unsafe fn i71d15240d8745ba2(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: i64, x2: i64) -> i64 {
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	x3 = 1i64.wrapping_shl(18i64 as u32).wrapping_sub(1i64);
	if ((x0) == (0u32)) {
		res = x1;
		return res;
	}
	if ((x0) == (1u32)) {
		res = x1.wrapping_shr(18i64 as u32);
		return res;
	}
	if ((x0) == (2u32)) {
		res = x1 & x3;
		return res;
	}
	if ((x0) == (3u32)) {
		res = (x1 as u64).wrapping_sub(x2 as u64) as i64;
		return res;
	}
	if ((x0) == (4u32)) {
		res = (x1.wrapping_shr(18i64 as u32) as u64).wrapping_sub(x2.wrapping_shr(18i64 as u32) as u64) as i64;
		return res;
	}
	res = (x1 & x3).wrapping_sub(x2 & x3);
	return res;
}

/// `ch_before`.
pub(super) unsafe fn i71fc5231e12c376c(l: &Launch, lid0: u32, k: R<2>, x0: i64, x1: i64, x2: i64, x3: i64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 < x2;
	if !t0 {
		let mut t1: bool = x0 == x2;
		if t1 {
			t1 = x1 < x3;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `k0_index_one`.
pub(super) unsafe fn i721977ba6ac56a3d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) {
	let mut x4 = [0u8; 16];
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x2 = if6cfa2182ee8fe25(l, lid0, live, x0);
	x3 = ia472937c579aa773(l, lid0, live, x0);
	if any(&live) { core::ptr::write_bytes((x4.as_mut_ptr() as *const u8) as *mut u8, 0, 16); }
	((x4.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(0u32);
	((x4.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(0u32);
	((x4.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(0u32);
	((x4.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(0u32);
	let t0 = ix_on(live, x1);
	let t1 = ld_u32(x0 as *const u8, t0, 1);
	let t2 = id5f3bfe3600ac355(l, lid0, live, t1, 0u32, x4.as_mut_ptr() as *const u8);
	let t3 = splat(x2.wrapping_sub(1u32));
	x5 = t2 & t3;
	let mut t4 = live;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t4 = t4 & t5;
		if !any(&t4) { break; }
		let t6 = splat(4u32);
		let t7 = t6 * x5;
		let t8: R<2> = lo(t7);
		let t9 = splat64(x0.wrapping_add((x3 as u64) as usize) as usize as u64) + cat_w(t8, Z2);
		let t10 = cat_w(lo(t9), hi(t9));
		let t11 = Z2;
		let t12 = ife9d57c6dc79fc4e(l, lid0, t4, t10, t11, x1);
		let t13 = ceq_r(t12, t11);
		let t14 = t4 & t13;
		{
			live = live & !t14;
		}
		let t15 = t4 & live;
		let t16 = splat(1u32);
		let t17 = x5 + t16;
		let t18 = splat(x2.wrapping_sub(1u32));
		x5 = t17 & t18;
		t4 = t4 & live;
	}
}

/// `runs_keys`.
#[inline]
pub(super) unsafe fn i72350347cc867eff(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	res = x0.wrapping_add((x0.wrapping_add(616usize) as *const u64).read_unaligned() as usize);
	return res;
}

/// `wv_match_bound`.
pub(super) unsafe fn i723c65d529f6f8a4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<4>, x3: *const u8, x4: u32, x5: R<2>) -> R<2> {
	let [mut x7, mut x8, mut x9, mut x10] = [Z2; 4];
	let mut x6 = Z4;
	let mut live = k;
	let mut res = Z2;
	x6 = i16609a38401722cc(l, lid0, live, x0, x1, x2, x3, x4, x5);
	x7 = lo(x6);
	let t0 = shr64(x6, 32u64 as u32);
	x8 = lo(t0);
	x9 = Z2;
	let t1 = splat(1u32);
	let t2 = ceq_r(x8, t1);
	let t3 = live & t2;
	{
		res = bsl_r(t3, t1, res);
		live = live & !t3;
	}
	if any(&live) {
		let t4 = splat(3u32);
		let t5 = ceq_r(x8, t4);
		let t6 = live & t5;
		if any(&t6) {
			let t7: R<2>;
			let t8 = bits(&t6);
			if t8.count_ones() <= 2 {
				let t9 = words4(x1);
				let mut t10 = [0u32; 8];
				let mut t11 = t8;
				while t11 != 0 {
					let j = t11.trailing_zeros() as usize;
					t11 &= t11 - 1;
					let t12 = i920e942b95977ca7(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8);
					t10[j] = t12;
				}
				t7 = regs2(t10);
			} else {
				t7 = i8f20f1e01d651a90(l, lid0, t6, x1);
			}
			res = bsl_r(t6, t7, res);
			live = live & !t6;
		}
		if any(&live) {
			let t13 = splat(2u32);
			let t14 = ceq_r(x8, t13);
			let t15 = live & t14;
			{
				let t16: R<2>;
				let t17 = bits(&t15);
				if t17.count_ones() <= 2 {
					let t18 = words4(x1);
					let t19 = words2(x7);
					let mut t20 = [0u32; 8];
					let mut t21 = t17;
					while t21 != 0 {
						let j = t21.trailing_zeros() as usize;
						t21 &= t21 - 1;
						let t22 = i9eb8b08daae6946a(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j]);
						t20[j] = vgetq_lane_u32::<0>(t22[0]);
					}
					t16 = regs2(t20);
				} else {
					t16 = i72547d548afc46df(l, lid0, t15, x1, x7);
				}
				x10 = t16;
				let mut t23 = t15;
				loop {
					let t24 = splat(4294967295u32);
					let t25 = cne_r(x10, t24);
					t23 = t23 & t25;
					if !any(&t23) { break; }
					let t26 = x9;
					x9 = x9 - t23;
					let t27 = t23 & live;
					let t28: R<2>;
					let t29 = bits(&t27);
					if t29.count_ones() <= 2 {
						let t30 = words4(x1);
						let t31 = words2(x7);
						let t32 = words2(x10);
						let mut t33 = [0u32; 8];
						let mut t34 = t29;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35 = i7bd3ed22fae52435(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j], t32[j]);
							t33[j] = vgetq_lane_u32::<0>(t35[0]);
						}
						t28 = regs2(t33);
					} else {
						t28 = ib76dbaa90689c1a3(l, lid0, t27, x1, x7, x10);
					}
					x10 = t28;
				}
			}
			res = bsl_r(live, x9, res);
			live = live & !live;
		}
	}
	res
}

/// `rr_first`.
pub(super) unsafe fn i72547d548afc46df(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(32u64);
	res = ib28a0df4955f9cdd(l, lid0, live, t1, t2, x1);
	return res;
}

/// `packed_get`.
pub(super) unsafe fn i725d74c5282a2592(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: i64 = 0;
	let mut x5: i64 = 0;
	let mut x6: u32 = 0;
	let mut x7: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x3 = i709023ec907c37f3(l, lid0, live, x0, x2);
	if (((x3.wrapping_add(4usize) as *const u32).read_unaligned()) == (0u32)) {
		res = i60f50eb3de826f5d(l, lid0, live, x3, x1);
		return res;
	}
	let t0 = i709023ec907c37f3(l, lid0, live, x0, 0u32);
	x4 = i60f50eb3de826f5d(l, lid0, live, t0, x1);
	x5 = i858d8ff0e83197a8(l, lid0, live, x3.wrapping_add(8usize), x1);
	x6 = (x3.wrapping_add(0usize) as *const u32).read_unaligned();
	if ((x6) == (0u32)) {
		res = x5.wrapping_add(x4);
		return res;
	}
	let t1 = i858d8ff0e83197a8(l, lid0, live, x3.wrapping_add(72usize), x1);
	x7 = t1.wrapping_add(x4 & 1i64.wrapping_shl((x6 as i64) as u32).wrapping_sub(1i64));
	res = ((x5.wrapping_add(x4.wrapping_shr((x6 as i64) as u32)) as u64).wrapping_shl((x6 as u64) as u32) | (x7 as u64)) as i64;
	return res;
}

/// `wv_step`.
pub(super) unsafe fn i72803df6c5acb82f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x3, mut x4, mut x5] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i3235ebf0dfd9f4aa(l, lid0, live, x0, x1);
	let t0 = splat(24u32);
	let t1 = x3 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	x4 = lda_u32(t3, live);
	let t4 = splat(48u32);
	x5 = x3 + t4;
	x6 = 0u32;
	let mut t5 = live;
	loop {
		let t6 = bits(&t5);
		if t6.count_ones() <= 2 {
			let mut t7 = t6;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = words4(x0);
				let mut x0_j: *const u8 = ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8;
				let t9 = words2(x2);
				let mut x2_j: u32 = t9[j];
				let t10 = words2(x4);
				let mut x4_j: u32 = t10[j];
				let t11 = words2(x5);
				let mut x5_j: u32 = t11[j];
				let mut x6_j: u32 = x6;
				loop {
					let mut t12: bool = x6_j < x2_j;
					if t12 {
						t12 = x6_j < x4_j;
					}
					if !t12 { break; }
					x5_j = x5_j.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0_j.wrapping_add((x5_j.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
					let t13 = x6_j;
					x6_j = x6_j.wrapping_add(1u32);
				}
				let mut t14 = words2(x5);
				t14[j] = x5_j as u32;
				x5 = regs2(t14);
			}
			break;
		}
		let t15 = splat(x6);
		let t16 = clt_r(t15, x2);
		let t17 = splat(x6);
		let t18 = clt_r(t17, x4);
		let t19 = t16 & t18;
		t5 = t5 & t19;
		if !any(&t5) { break; }
		let t20 = splat(8u32);
		let t21 = x5 + t20;
		let t22: R<2> = lo(t21);
		let t23 = x0 + cat_w(t22, Z2);
		let t24 = lda_u32(t23, t5);
		let t25 = splat(4u32);
		let t26 = t25 * t24;
		let t27 = t20 + t26;
		let t28 = t25 * t27;
		let t29 = x5 + t28;
		x5 = bsl_r(t5, t29, x5);
		let t30 = t5 & live;
		let t31 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `text_len`.
pub(super) unsafe fn i7290521960c4fbd7(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let [mut x1, mut x2, mut x3, mut x4] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 32);
	let t2 = Z2;
	x4 = t2;
	let mut t3 = live;
	loop {
		let t4 = i65d3f2a85b7d1d24(l, lid0, t3, x0b, x0i, &mut x1, &mut x2);
		x3 = t4;
		let t5 = cne_r(t4, t2);
		let t6 = splat(4294967295u32);
		let t7 = cne_r(x3, t6);
		let t8 = t5 & t7;
		t3 = t3 & t8;
		if !any(&t3) { break; }
		let t9 = x4 + x3;
		x4 = bsl_r(t3, t9, x4);
	}
	res = x4;
	return res;
}

/// `fx_own`.
pub(super) unsafe fn i733c711fdad5643c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: R<2>) -> R<2> {
    let a0: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = iac98e9ce7091c25a(l, lid0, live, x0, x2, 4u32);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x3, t0);
	let t2: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32(-3))));
	let t3 = splat(a0);
	let t4 = ceq_r(t2, t3);
	let t5 = t1 & t4;
	let mut t6 = Z2;
	let t7 = live & t5;
	let t8 = live & !t5;
	{
		let t9: R<2> = R(core::array::from_fn(|r| vandq_u32(x3[r], vdupq_n_u32(7u32))));
		t6 = bsl_r(t7, t9, t6);
	}
	{
		t6 = bsl_r(t8, t0, t6);
	}
	res = t6;
	return res;
}

/// `delta_runs_shape_of`.
pub(super) unsafe fn i73421e08a0bddd8a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0: u32;
	if (((x1.wrapping_add(328usize) as *const u32).read_unaligned()) == (810440018u32)) {
		t0 = 344u32;
	} else {
		t0 = 432u32;
	}
	x2 = t0;
	x3 = 0u32;
	loop {
		if !(x3 < 128u32.checked_div(4u32).unwrap_or(0)) { break; }
		(x0.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x3)) as u64) as usize) as *mut u32).write_unaligned((x1.wrapping_add((x2.wrapping_add(4u32.wrapping_mul(x3)) as u64) as usize) as *const u32).read_unaligned());
		let t1 = x3;
		x3 = x3.wrapping_add(1u32);
	}
}

/// `wave_retract_scan_inner`.
pub(super) unsafe fn i7356ff83ff3135dd(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: bool = false;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: bool = false;
	let mut x34: bool = false;
	let [mut x28, mut x29] = [Z2; 2];
	let mut x22 = Z4;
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
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x14 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		x15 = id97af64fc56f8a79(l, lid0, live, x12);
		if ((x14) == (4u32)) {
			let mut t11: bool = (x12.wrapping_add(352usize) as *const u32).read_unaligned() == 0u32;
			if !t11 {
				t11 = (x12.wrapping_add(356usize) as *const u32).read_unaligned() != 0u32;
			}
			if t11 {
				return;
			}
			x16 = (x12.wrapping_add(364usize) as *const u32).read_unaligned();
			x17 = (x12.wrapping_add(368usize) as *const u32).read_unaligned();
			x18 = 0u32;
			loop {
				if !(x18 < x15) { break; }
				x19 = (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x18).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
				x20 = (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x18).wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned();
				x21 = x20 != 0u32;
				let mut t12: bool = x16 == 1u32;
				if t12 {
					t12 = x19 == 1u32;
				}
				let mut t13: bool = t12;
				if t13 {
					t13 = (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x18).wrapping_add(4u32))) as u64) as usize) as *const u32).read_unaligned() == x17;
				}
				if t13 {
					let t14: u32;
					if !(x21) {
						t14 = 5u32;
					} else {
						let t15: u32;
						if (((4294967295u32).wrapping_sub(x20)) <= (x17)) {
							t15 = 2u32;
						} else {
							t15 = 7u32;
						}
						t14 = t15;
					}
					(x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x18).wrapping_add(5u32))) as u64) as usize) as *mut u32).write_unaligned(t14);
				} else {
					let mut t16: bool = x16 == 2u32;
					if t16 {
						t16 = x19 == 3u32;
					}
					let mut t17: bool = t16;
					if t17 {
						t17 = x21;
					}
					if t17 {
						(x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x18).wrapping_add(5u32))) as u64) as usize) as *mut u32).write_unaligned(6u32);
					}
				}
				let t18 = x18;
				x18 = x18.wrapping_add(1u32);
			}
		}
		x22 = splat64(0u64);
		x23 = 0u32;
		't19: loop {
			if !(x23 < 8u32) { break; }
			't20: {
				x24 = 0u32;
				x25 = 0u32;
				x26 = 0u32;
				't21: loop {
					if !(x26 < x15) { break; }
					't22: {
						let t23 = i8cede7595aeba7d7(l, lid0, live, x11, x12, x26, x13, x14);
						if ((t23) != (x23)) {
							break 't22;
						}
						x27 = (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x26).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
						let t24 = i4de9470dc72e4c0a(l, lid0, live, x27);
						let t25: u32;
						if t24 {
							t25 = 1u32;
						} else {
							t25 = 0u32;
						}
						let t26 = i0592d0bdf8f5b70c(l, lid0, live, x27);
						let t27: u32;
						if t26 {
							t27 = 1u32;
						} else {
							t27 = 0u32;
						}
						x24 = x24.wrapping_add(t25.wrapping_add(t27));
						let t28 = i0592d0bdf8f5b70c(l, lid0, live, x27);
						if t28 {
							let t29 = x25;
							x25 = x25.wrapping_add(1u32);
						}
					}
					let t30 = x26;
					x26 = x26.wrapping_add(1u32);
				}
				if ((x14) == (4u32)) {
					(x12.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(x23)) as u64) as usize) as *mut u32).write_unaligned(x25);
				}
				if ((x24) == (0u32)) {
					break 't20;
				}
				let t31: u32 = (arg1.wrapping_add((2u32.wrapping_add(x23) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				let t32 = if760e5411abc21d8(l, lid0, live, arg0, t31);
				x28 = i365322609480ee58(l, lid0, live, t32, x24);
				let t33 = splat(4294967295u32);
				let t34 = ceq_r(x28, t33);
				let mut t35 = Z2;
				let t36 = live & t34;
				let t37 = live & !t34;
				{
					let t38 = splat(268435455u32);
					t35 = bsl_r(t36, t38, t35);
				}
				{
					t35 = bsl_r(t37, x28, t35);
				}
				x29 = t35;
				x30 = 0u32;
				't39: loop {
					if !(x30 < 2u32) { break; }
					x31 = 0u32;
					't40: loop {
						if !(x31 < x15) { break; }
						't41: {
							let t42 = i8cede7595aeba7d7(l, lid0, live, x11, x12, x31, x13, x14);
							if ((t42) != (x23)) {
								break 't41;
							}
							x32 = (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x31).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
							x33 = i4de9470dc72e4c0a(l, lid0, live, x32);
							x34 = i0592d0bdf8f5b70c(l, lid0, live, x32);
							let t43: i32;
							if ((x30) != (0u32)) {
								t43 = (!x34) as i32;
							} else {
								t43 = (!x33) as i32;
							}
							if ((t43) != 0) {
								break 't41;
							}
							let mut t44: bool = x30 != 0u32;
							if t44 {
								t44 = x33;
							}
							if t44 {
								let t45 = bits(&live);
								if t45 != 0 {
								    let j = 31 - t45.leading_zeros() as usize;
								    (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x31).wrapping_add(6u32))) as u64) as usize) as *mut u32).write_unaligned(words2(x29)[j]);
								}
							} else {
								let t46 = bits(&live);
								if t46 != 0 {
								    let j = 31 - t46.leading_zeros() as usize;
								    (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x31).wrapping_add(3u32))) as u64) as usize) as *mut u32).write_unaligned(words2(x29)[j]);
								}
							}
							let t47 = splat(268435455u32);
							let t48 = cne_r(x29, t47);
							let t49 = live & t48;
							{
								let t50 = x29;
								x29 = x29 - t49;
								let t51 = x22 + splat64(1u64);
								let t52 = x22;
								x22 = bsl_w(t49, t51, x22);
							}
						}
						let t53 = x31;
						x31 = x31.wrapping_add(1u32);
					}
					let t54 = x30;
					x30 = x30.wrapping_add(1u32);
				}
			}
			let t55 = x23;
			x23 = x23.wrapping_add(1u32);
		}
		let t56 = splat64((x12.wrapping_add(344usize) as *const u64).read_unaligned()) + x22;
		let t57 = words4(t56);
		let t58 = bits(&live);
		if t58 != 0 { let j = 31 - t58.leading_zeros() as usize; (x12.wrapping_add(344usize) as *mut u64).write_unaligned((t57[8 + j] as u64) << 32 | t57[j] as u64); }
	}
}

/// `refused`.
#[inline]
pub(super) unsafe fn i736016fbe3cc6873(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> bool {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(8usize) as *const u32).read_unaligned() != 0u32;
	return res;
}

/// `blob_find`.
pub(super) unsafe fn i73a60a5a8a73ab81(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: &mut [R<4>; 4], x3: &mut [R<2>; 3]) -> R<2> {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = i851e628b688fdd07(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	x5 = ifa0fd9df13f4070d(l, lid0, live, t1.as_ptr() as *const u8, 0u32);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4 = cne_r(x5, t3);
		t2 = t2 & t4;
		if !any(&t2) { break; }
		let mut t5 = Z2;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t6 = t2;
		loop {
			let t7: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[r])));
			t6 = t6 & t7;
			if !any(&t6) { break; }
			let t8 = splat(x7);
			let t9 = if08e35f1cfba5c48(l, lid0, t6, x0, x1, x5, t8);
			let t10 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t11 = eq64(t9, (*x2)[t10]);
			x6 = bsl_r(t6, t11, x6);
			let t12 = t6 & live;
			let t13 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t14 = !x6;
		let t15 = t2 & t14;
		if any(&t15) {
			t5 = t5 | t15;
		}
		let t16: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t2[r], live[r]), t5[r])));
		if any(&t16) {
			let t17 = splat(4u32);
			let t18 = if08e35f1cfba5c48(l, lid0, t16, x0, x1, x5, t17);
			let t19: R<2> = lo(t18);
			(*x3)[0] = bsl_r(t16, t19, (*x3)[0]);
			let t20 = splat(5u32);
			let t21 = if08e35f1cfba5c48(l, lid0, t16, x0, x1, x5, t20);
			let t22: R<2> = lo(t21);
			(*x3)[1] = bsl_r(t16, t22, (*x3)[1]);
			let t23 = splat(6u32);
			let t24 = if08e35f1cfba5c48(l, lid0, t16, x0, x1, x5, t23);
			let t25: R<2> = lo(t24);
			(*x3)[2] = bsl_r(t16, t25, (*x3)[2]);
			let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t16, t26, res);
			live = live & !t16;
		}
		let t27 = t2 & live;
		let t28 = ifa0fd9df13f4070d(l, lid0, t27, t1.as_ptr() as *const u8, 0u32);
		x5 = bsl_r(t27, t28, x5);
		t2 = t2 & live;
	}
	if any(&live) {
		let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t29, res);
		live = live & !live;
	}
	res
}

/// `span_len`.
#[inline]
pub(super) unsafe fn i73dce52077d13813(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `layer_of`.
pub(super) unsafe fn i73e42819266dde6d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [u8; 80] {
	let mut x3 = [0u8; 80];
	let mut x2: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: [u8; 80] = [0u8; 80];
	if !any(&live) { return res; }
	x2 = if760e5411abc21d8(l, lid0, live, x0, x1);
	let t0 = id5db5c6602de181a(l, lid0, live, x0);
	((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut *const u8).write_unaligned(t0);
	let t1 = idd17666eae9f8eed(l, lid0, live, x2);
	if t1 {
		((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(1i32 != 0);
		((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x2);
		((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x2);
		((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(x2);
		let t2 = ia1d39e564367d042(l, lid0, live, x2);
		((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(t2);
		let t3 = i66b3d4aeaecfe11a(l, lid0, live, x0, ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
		((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(t3);
		let t4 = ib982d6185cf64269(l, lid0, live, x2);
		((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned().wrapping_add(t4));
		((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned((x2.wrapping_add(344usize) as *const u32).read_unaligned());
		((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned((x2.wrapping_add(348usize) as *const u32).read_unaligned());
		((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(x2.wrapping_add(344usize).wrapping_add(48usize));
		((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
		((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(0u32);
		res = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
		return res;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(0i32 != 0);
	((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x2.wrapping_add((x2.wrapping_add(336usize) as *const u64).read_unaligned() as usize));
	((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x2.wrapping_add((x2.wrapping_add(344usize) as *const u64).read_unaligned() as usize));
	((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(x2.wrapping_add((x2.wrapping_add(352usize) as *const u64).read_unaligned() as usize));
	let t5 = i155e2e3d3c310fd2(l, lid0, live, ((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(t5);
	((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned((x2.wrapping_add(444usize) as *const u32).read_unaligned());
	let mut t6: bool = ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u32).read_unaligned() != 0u32;
	if t6 {
		t6 = (x2.wrapping_add(392usize) as *const u64).read_unaligned() != 0u64;
	}
	let t7: *const u8;
	if t6 {
		t7 = x2.wrapping_add((x2.wrapping_add(392usize) as *const u64).read_unaligned() as usize);
	} else {
		t7 = 0u64 as u64 as usize as *const u8;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(t7);
	let t8 = i6660b36bab760404(l, lid0, live, x2);
	((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(t8);
	let t9: u32;
	if (((((((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(4usize) as *const u32).read_unaligned()) & (64u32))) != (0u32)) {
		t9 = (((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(208usize) as *const u32).read_unaligned();
	} else {
		t9 = 4294967295u32;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(t9);
	((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned((x2.wrapping_add(432usize) as *const u32).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned((x2.wrapping_add(436usize) as *const u32).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(x2.wrapping_add(432usize).wrapping_add(48usize));
	res = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
	return res;
}

/// `clif_f16_get`.
#[inline(never)]
pub(super) unsafe fn i7403ab9df5a606ff(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> R<4> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u64 = 0;
	let mut x7: u64 = 0;
	let mut live = k;
	let mut res = Z4;
	x4 = i05d8562f3c727123(l, lid0, live, x0, x1, x2);
	x5 = iaeda6d3dce6dac8f(l, lid0, live, x0, x1, 1u32.wrapping_add(x2), x3.wrapping_shr(10u32 as u32));
	x6 = i994290b359c24673(l, lid0, live, x4);
	let t0 = id24ad362ddeee67f(l, lid0, live, x0, x1, x5, (x3 & 1023u32).wrapping_mul(x4), 8u32);
	x7 = t0 & x6;
	let t1: R<4>;
	if ((x7) == (x6)) {
		let t2: R<4>;
		let t3 = bits(&live);
		let mut t4 = [0u32; 16];
		let mut t5 = t3;
		while t5 != 0 {
			let j = t5.trailing_zeros() as usize;
			t5 &= t5 - 1;
			let t6 = i9ffe2023ea0d1fe7(l, lid0, x0, x1, x2.wrapping_add(1u32), x3);
			let t7: u64 = t6;
			t4[j] = t7 as u32;
			t4[8 + j] = (t7 >> 32) as u32;
		}
		t2 = regs4(t4);
		t1 = t2;
	} else {
		t1 = splat64(x7);
	}
	res = t1;
	return res;
}

/// `docs_of_docs_of_items_inner`.
pub(super) unsafe fn i740c5120214a7304(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					ie526d3dee86cc62b(l, lid0, arg0);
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
							let t24 = if71d5b67cf53d272(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = if71d5b67cf53d272(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `px_at`.
#[inline]
pub(super) unsafe fn i74cc5bcae0ac2465(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(4u32);
	let t1 = t0 * x0;
	let t2 = splat(328u32);
	res = t2 + t1;
	return res;
}

/// `merge_encwords_items_n`.
pub(super) unsafe fn i74dca5b7c086c34c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_0: *const u8 = core::ptr::null();
	let mut x9_60: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
	let t5 = i7f6576c8cc8f6078(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_0 = (t5.as_ptr() as *const *const u8).read_unaligned();
	x9_60 = (t5.as_ptr().wrapping_add(60) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		let t8: u32;
		if ((x9_100) != (0u32)) {
			t8 = (x9_0.wrapping_add((x9_60.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
		} else {
			t8 = 0u32;
		}
		t7 = t8;
	}
	res = t7;
	return res;
}

