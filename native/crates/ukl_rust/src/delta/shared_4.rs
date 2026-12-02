//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `delta_net_of`.
pub(super) unsafe fn i231594aa6c944e3e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: R<2>, x2: R<2>) -> R<2> {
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
		let t2 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t1, 64);
		let t3 = splat(x4);
		let t4 = clt_r(t3, t2);
		t0 = t0 & t4;
		if !any(&t0) { break; }
		let t5 = splat(x4);
		let t6 = ie9ea2e814245c0e6(l, lid0, t0, x1b, x1i, x2, t5);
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
				let t42 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t41, 64);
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
				let t58 = ie9ea2e814245c0e6(l, lid0, t40, x1b, x1i, x2, t57);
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

/// `reach`.
pub(super) unsafe fn i232d6db3e563b71e(l: &Launch, lid0: u32, k: R<2>, arg5: *const u8, x1: u32, x2: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ge64(splat64((arg5.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64), x2);
	let t1 = live & t0;
	{
		let t2 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t1, t2, res);
		live = live & !t1;
	}
	if any(&live) {
		let t3 = lt64(splat64(4294967295u64), x2);
		let mut t4 = Z2;
		let t5 = live & t3;
		let t6 = live & !t3;
		{
			let t7 = splat(4294967295u32);
			t4 = bsl_r(t5, t7, t4);
		}
		{
			let t8: R<2> = lo(x2);
			t4 = bsl_r(t6, t8, t4);
		}
		let t9 = id4dc394187a5c3ac(l, lid0, live, arg5.wrapping_add((30u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize), t4);
		if any(&live) { (arg5.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32); }
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t10, res);
		live = live & !live;
	}
	res
}

/// `merge_open_items_inner`.
pub(super) unsafe fn i23eb4d87cbae7042(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i4c4ae921d2e5a9dc(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i4c4ae921d2e5a9dc(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `rows_init`.
pub(super) unsafe fn i24194648bf26ce5b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: &mut [R<2>; 16], x4: u32, x5: R<2>) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		if !(x6 < x4) { break; }
		let t0 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t1 = splat(255u32);
		let t2 = (*x3)[t0] & t1;
		let t3 = splat(x6.wrapping_mul(776u32));
		let t4 = x2 + t3;
		let t5 = Z2;
		let t6 = t4 + t5;
		let t7 = words2(t6);
		stj_u32(live, t2, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
		let t8 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t9 = splat(65540u32);
		let t10 = ceq_r((*x3)[t8], t9);
		let mut t11 = Z2;
		let t12 = live & t10;
		let t13 = live & !t10;
		{
			let t14 = splat((-2147483648i32) as u32);
			t11 = bsl_r(t12, t14, t11);
		}
		{
			let t15 = splat(0i32 as u32);
			t11 = bsl_r(t13, t15, t11);
		}
		let t16 = splat(x6.wrapping_mul(776u32));
		let t17 = x2 + t16;
		let t18 = splat(4u32);
		let t19 = t17 + t18;
		let t20 = words2(t19);
		stj_u32(live, t11, |j| (x0 as *mut u8).add(t20[j] as usize * 1));
		let t21 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t22 = splat(8u32);
	let t23 = x1 + t22;
	let t24 = words2(t23);
	stj_u32(live, x5, |j| (x0 as *mut u8).add(t24[j] as usize * 1));
	let t25 = splat(20u32);
	let t26 = x1 + t25;
	let t27 = splat(x4);
	let t28 = words2(t26);
	stj_u32(live, t27, |j| (x0 as *mut u8).add(t28[j] as usize * 1));
	let t29 = splat(24u32);
	let t30 = x1 + t29;
	let t31 = splat(x4);
	i56bee6919b727b41(l, lid0, live, x0, t30, x2, t31, 8u32);
}

/// `change_rows_header_items_n`.
#[inline]
pub(super) unsafe fn i2466e90fdbd8e40f(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `ukl_tg_reduce64`.
pub(super) unsafe fn i24871e9c6b1eb006(l: &Launch, lid0: u32, x0: u32, mut x1: R<4>, x2: u32, x3: u32, arg8_x4: *const u8) -> R<4> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res = Z4;
	x5 = x2 & 7u32;
	x6 = x2 >> 3;
	x7 = x3.checked_div(8u32).unwrap_or(0);
	x8 = 1u32;
	loop {
		if !(x8 < 8u32) { break; }
		let t0 = i019acc75ad7e3ec8(l, lid0, x1, x8);
		x1 = i0e61047c43d6bf21(l, lid0, x0, x1, t0);
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	if ((x7) <= (1u32)) {
		res = x1;
		return res;
	}
	if (((x5) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x5) as u64) || ((0u32) as u64) > ((x5) as u64 + 7))) {
	} else {
		let t1 = iota(x5);
		let t2 = Z2;
		let t3 = ceq_r(t1, t2);
		let t4 = live & t3;
		{
			let t5: R<2> = lo(x1);
			let t6 = bits(&t4);
			if t6 != 0 {
			    let j = 31 - t6.leading_zeros() as usize;
			    (arg8_x4.wrapping_add((2u32.wrapping_mul(x6) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t5)[j]);
			}
			let t7 = shr64(x1, 32u64 as u32);
			let t8: R<2> = lo(t7);
			let t9 = bits(&t4);
			if t9 != 0 {
			    let j = 31 - t9.leading_zeros() as usize;
			    (arg8_x4.wrapping_add((2u32.wrapping_mul(x6).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t8)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x9 = ((arg8_x4.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8_x4.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
	x10 = 1u32;
	loop {
		if !(x10 < x7) { break; }
		let t10: u64 = ((arg8_x4.wrapping_add((2u32.wrapping_mul(x10).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8_x4.wrapping_add((2u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
		x9 = if46d1f2ab5c86547(l, lid0, x0, x9, t10);
		let t11 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	res = splat64(x9);
	return res;
}

/// `consolidate_xpasses_inner`.
pub(super) unsafe fn i24acb2c2b344d670(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x15: u32 = 0;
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
		let t11 = i07b2affc66bceb04(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i9aad7ab56b3e501b(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = i7175223e6453d0d0(l, lid0, live, t11.as_ptr());
		let t16 = i5530df9743aa1ba0(l, lid0, live, t13.as_ptr());
		let t17 = i53667d1c4fe1f209(l, lid0, live, t14, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned(), (t15.as_ptr() as *const u32).read_unaligned().wrapping_mul(t16));
		let t18 = i09079509f58307b1(l, lid0, live, t13.as_ptr());
		x15 = i87c56e5e4d20cdae(l, lid0, live, (t13.as_ptr() as *const *const u8).read_unaligned(), 24u32, t18);
		let t19 = splat(x15);
		let t20 = clt_r(t0, t19);
		let t21 = live & t20;
		if any(&t21) {
			let t22 = id589ca3b593926d4(l, lid0, t21, t13.as_ptr());
			let t23: R<2>;
			let t24 = bits(&t21);
			if t24.count_ones() <= 2 {
				let mut t25 = [0u32; 8];
				let mut t26 = t24;
				while t26 != 0 {
					let j = t26.trailing_zeros() as usize;
					t26 &= t26 - 1;
					let t27 = i09079509f58307b1(l, lid0, splat(u32::MAX), t13.as_ptr());
					t25[j] = t27;
				}
				t23 = regs2(t25);
			} else {
				let t28 = i09079509f58307b1(l, lid0, t21, t13.as_ptr());
				t23 = splat(t28);
			}
			let t29 = bits(&t21);
			if t29.count_ones() <= 2 {
				let t30 = words2(t23);
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					i61293251d7a0c423(l, lid0, t22.as_ptr(), (t13.as_ptr() as *const *const u8).read_unaligned(), 24u32, (t13.as_ptr() as *const *const u8).read_unaligned(), (t13.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned(), (t13.as_ptr().wrapping_add(20usize) as *const u32).read_unaligned(), t30[j], x10.wrapping_add(j as u32));
				}
			} else {
				i147b1cfd5e92e517(l, lid0, t21, t22.as_ptr(), (t13.as_ptr() as *const *const u8).read_unaligned(), 24u32, (t13.as_ptr() as *const *const u8).read_unaligned(), (t13.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned(), (t13.as_ptr().wrapping_add(20usize) as *const u32).read_unaligned(), t23, x10);
			}
		}
		let t32 = live & !t20;
		if any(&t32) {
			let t33 = i3acdd0c90f19215f(l, lid0, t32, t11.as_ptr(), x13);
			let t34 = ie0c31fd47f4ae77a(l, lid0, t32, t17.as_ptr(), t33.as_ptr(), x13);
			let t35 = i7175223e6453d0d0(l, lid0, t32, t11.as_ptr());
			let t36: R<2>;
			let t37 = bits(&t32);
			if t37.count_ones() <= 2 {
				let mut t38 = [0u32; 8];
				let mut t39 = t37;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t13.as_ptr());
					t38[j] = t40;
				}
				t36 = regs2(t38);
			} else {
				let t41 = i5530df9743aa1ba0(l, lid0, t32, t13.as_ptr());
				t36 = splat(t41);
			}
			let t42 = splat((t35.as_ptr() as *const u32).read_unaligned());
			let t43 = t42 * t36;
			let t44 = bits(&t32);
			if t44.count_ones() <= 2 {
				let t45 = words2(t43);
				let mut t46 = t44;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					i356329dce1f7b20d(l, lid0, t34.as_ptr(), (t13.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t17.as_ptr() as *const *const u8).read_unaligned(), (t17.as_ptr().wrapping_add(24usize) as *const u32).read_unaligned(), (t17.as_ptr().wrapping_add(28usize) as *const u32).read_unaligned(), t45[j], x10.wrapping_sub(x15).wrapping_add(j as u32));
				}
			} else {
				i60202f55ef180494(l, lid0, t32, t34.as_ptr(), (t13.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t17.as_ptr() as *const *const u8).read_unaligned(), (t17.as_ptr().wrapping_add(24usize) as *const u32).read_unaligned(), (t17.as_ptr().wrapping_add(28usize) as *const u32).read_unaligned(), t43, x10.wrapping_sub(x15));
			}
		}
	}
}

/// `k0_relation`.
pub(super) unsafe fn i24d851fed0fb3c4f(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>, x2: &mut R<4>, x3: &mut R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = ic314471a03fce3c3(l, lid0, live, &mut (*x0), x1, 7u32);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x4, t0);
	let t2 = live & t1;
	if any(&t2) {
		let mut t3 = t2;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t3, x1, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
			let t4 = splat(3u32);
			res = bsl_r(t3, t4, res);
			live = live & !t3;
			t3 = t3 & live;
			if any(&t3) {
				let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t3 = t3 & t5;
			}
			if !any(&t3) { break; }
		}
	}
	if any(&live) {
		let t6 = i22cef3328d9f3b3f(l, lid0, live, &mut (*x0), x4);
		(*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0] = bsl_w(live, t6, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0]);
		res = bsl_r(live, t0, res);
		live = live & !live;
	}
	res
}

/// `merge_open_inner`.
pub(super) unsafe fn i24e73dd285c4cf4b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = i07b2affc66bceb04(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i9aad7ab56b3e501b(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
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
		let t29 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t30 = i7175223e6453d0d0(l, lid0, live, t15.as_ptr());
		let t31 = i5530df9743aa1ba0(l, lid0, live, t17.as_ptr());
		let t32 = i53667d1c4fe1f209(l, lid0, live, t29, (t15.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned(), (t30.as_ptr() as *const u32).read_unaligned().wrapping_mul(t31));
		i6330b399ccd1a8f8(l, lid0, live, t15.as_ptr(), t17.as_ptr(), x17, t32.as_ptr(), 2u32, arg5);
		let t33 = ia64281cdbdba3f28(l, lid0, live, arg5);
		if !(t33) {
			let t34 = i3acdd0c90f19215f(l, lid0, live, t15.as_ptr(), x17);
			i04dedf3ad74f68e7(l, lid0, live, x17, t34.as_ptr(), arg5);
		}
		let t35 = ia64281cdbdba3f28(l, lid0, live, arg5);
		if !(t35) {
			let t36 = i3acdd0c90f19215f(l, lid0, live, t15.as_ptr(), x17);
			i7514dbd7e2869b92(l, lid0, live, t15.as_ptr(), x17, t36.as_ptr(), arg5);
		}
	}
}

/// `ukl_sg_inclusive_sum_total`.
pub(super) unsafe fn i24f139d26e4ebc99(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>, x2: &mut R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i6febb20068fdc779(l, lid0, live, x0, x1);
	let t0 = splat(7u32);
	let t1 = id32fa7f0a36c2bff(l, lid0, live, x3, t0);
	(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(live, t1, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
	res = x3;
	return res;
}

/// `ukl_tg_exclusive_sum_u64`.
pub(super) unsafe fn i24f7515e5b43807d(l: &Launch, lid0: u32, x0: R<4>, x1: u32, x2: u32, arg8_x3: *const u8) -> [[u8; 16]; 8] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14_8: u64 = 0;
	let [mut x7, mut x9, mut x14_0] = [Z4; 3];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	x4 = x1 & 7u32;
	x5 = x1 >> 3;
	x6 = x2.checked_div(8u32).unwrap_or(0);
	x7 = x0;
	x8 = 1u32;
	loop {
		if !(x8 < 8u32) { break; }
		x9 = i149db4536e109112(l, lid0, x7, x8);
		if ((x4) as u64 + 7) < ((x8) as u64) {
		} else if (((x4) as u64 + 7) <= u32::MAX as u64 && ((x4) as u64) >= ((x8) as u64)) {
			x7 = x7 + x9;
		} else {
			let t0 = iota(x4);
			let t1 = splat(x8);
			let t2 = cge_r(t0, t1);
			let t3 = live & t2;
			{
				let t4 = x7 + x9;
				x7 = bsl_w(t3, t4, x7);
			}
		}
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((7u32) as u64) < ((x4) as u64) || ((7u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t5 = iota(x4);
		let t6 = splat(7u32);
		let t7 = ceq_r(t5, t6);
		let t8 = live & t7;
		{
			let t9: R<2> = lo(x7);
			let t10 = bits(&t8);
			if t10 != 0 {
			    let j = 31 - t10.leading_zeros() as usize;
			    (arg8_x3.wrapping_add((2u32.wrapping_mul(x5) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t9)[j]);
			}
			let t11 = shr64(x7, 32u64 as u32);
			let t12: R<2> = lo(t11);
			let t13 = bits(&t8);
			if t13 != 0 {
			    let j = 31 - t13.leading_zeros() as usize;
			    (arg8_x3.wrapping_add((2u32.wrapping_mul(x5).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t12)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x10 = 0u64;
	x11 = 0u64;
	x12 = 0u32;
	loop {
		if !(x12 < x6) { break; }
		x13 = ((arg8_x3.wrapping_add((2u32.wrapping_mul(x12).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8_x3.wrapping_add((2u32.wrapping_mul(x12) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
		let t14: u64;
		if ((x12) < (x5)) {
			t14 = x13;
		} else {
			t14 = 0u64;
		}
		x10 = x10.wrapping_add(t14);
		x11 = x11.wrapping_add(x13);
		let t15 = x12;
		x12 = x12.wrapping_add(1u32);
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	let t16 = splat64(x10) + x7;
	x14_0 = t16 - x0;
	x14_8 = x11;
	let mut t17 = [[0u8; 16]; 8];
	let t18 = words4(x14_0);
	for j in 0..8 { (t17[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t18[8 + j] as u64) << 32 | t18[j] as u64); (t17[j].as_mut_ptr().add(8) as *mut u64).write_unaligned(x14_8); }
	for j in 0..8 { { res[j] = (((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `merge_place_inner`.
pub(super) unsafe fn i25629eb0a7879b57(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = i07b2affc66bceb04(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i9aad7ab56b3e501b(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	ib989225b1fafce3a(l, lid0, t15.as_ptr(), t17.as_ptr(), x17, x13, x9, x10, arg8);
}

/// `k0_own`.
pub(super) unsafe fn i25a178ab43344164(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = i9555d3234c65c3ee(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x2, t0);
	let t2 = splat(24u32);
	let t3 = x2 + t2;
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x0 as *const u8, t4, 1);
	let t6 = splat(8u32);
	let t7 = ceq_r(t5, t6);
	let t8 = t1 & t7;
	let mut t9 = Z2;
	let t10 = live & t8;
	let t11 = live & !t8;
	{
		t9 = bsl_r(t10, x2, t9);
	}
	{
		t9 = bsl_r(t11, t0, t9);
	}
	res = t9;
	return res;
}

/// `clif_bloom_hash`.
pub(super) unsafe fn i25de595641eb1ce0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: R<4>) -> R<4> {
	let mut x3: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20] = [Z2; 16];
	let [mut x4, mut x21, mut x22, mut x23, mut x24] = [Z4; 5];
	let mut live = k;
	let mut res = Z4;
	x3 = 0u32;
	x4 = splat64(0u64);
	x3 = x1;
	x4 = x2;
	x5 = lo(x4);
	let t0 = shr64(x4, 32u64 as u32);
	x6 = lo(t0);
	x7 = x6;
	let t1 = splat(18446744072069020081u64 as u32);
	x8 = x7 * t1;
	x9 = x5 ^ x8;
	x10 = R(core::array::from_fn(|r| vshlq_u32(x9[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	x11 = x9 ^ x10;
	let t2 = splat(18446744071661406827u64 as u32);
	x12 = x11 * t2;
	x13 = R(core::array::from_fn(|r| vshlq_u32(x12[r], vnegq_s32(vdupq_n_s32((13u32 & 31) as i32)))));
	x14 = x12 ^ x13;
	let t3 = splat(18446744072681074229u64 as u32);
	x15 = x14 * t3;
	x16 = R(core::array::from_fn(|r| vshlq_u32(x15[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	x17 = x15 ^ x16;
	let t4 = splat(668265263u32);
	x18 = x17 * t4;
	x19 = R(core::array::from_fn(|r| vshlq_u32(x18[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
	x20 = x18 ^ x19;
	x21 = cat_w(lo(x17), Z2);
	x22 = cat_w(lo(x20), Z2);
	x23 = shl64(x22, 32u64 as u32);
	x24 = x23 | x21;
	res = x24;
	return res;
}

/// `k0_pass_docs_items_n`.
#[inline]
pub(super) unsafe fn i260430ce61f49ef4(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = ib13af61765e5a2b3(l, lid0, live, arg0, x2);
	res = i6416d751ff0676a5(l, lid0, live, t0);
	return res;
}

/// `rr_kind`.
#[inline]
pub(super) unsafe fn i26389103b56b3f6b(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ie6b064f2456bffec(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(65535u32);
	res = t0 & t1;
	return res;
}

/// `sk_zigzag`.
#[inline]
pub(super) unsafe fn i26baeda43a1752b9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = shl64(x0, 1i64 as u32);
	let t1 = sar64(x0, 63i64 as u32);
	res = t0 ^ t1;
	return res;
}

/// `clif_f16_column`.
pub(super) unsafe fn i27659de0b5698625(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: u32, x3: R<2>) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), 40u32);
	let t1 = x3 * t0;
	let t2 = i04a02a0bfd8b94c1(l, lid0, live, x0, &mut (*x1), 0u32);
	x4 = t1 + t2;
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t3 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), 4u32);
	let t4: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32((10u32 & 31) as i32))));
	let t5 = t3 - t4;
	let t6 = splat(1024u32);
	x5 = if09668606600aa7b(l, lid0, live, t5, t6);
	let t7 = i04a02a0bfd8b94c1(l, lid0, live, x0, &mut (*x1), x2);
	let t8 = x5 * t7;
	res = x4 + t8;
	return res;
}

/// `ukl_min`.
#[inline]
pub(super) unsafe fn i27dadecff22edf84(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) < (x1)) {
		t0 = x0;
	} else {
		t0 = x1;
	}
	res = t0;
	return res;
}

/// `cache_grows`.
#[inline]
pub(super) unsafe fn i27e58c64bb71e7c3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = if6cfa2182ee8fe25(l, lid0, live, x0);
	res = 2u32.wrapping_mul(((x0.wrapping_add(368usize) as *const u64).read_unaligned() as u32).wrapping_add(1u32)) > t0;
	return res;
}

/// `cache_col`.
#[inline]
pub(super) unsafe fn i28613eb775501e71(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	res = ld_u16(x0.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x2) as u64) as usize) as *const u8, t0, 1);
	return res;
}

/// `sk_label_slot`.
pub(super) unsafe fn i286f656df1121ce3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>) -> R<2> {
	let mut x2: u32 = 0;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = ((x0.wrapping_add(48usize) as *const u64).read_unaligned() as u32).wrapping_sub(1u32);
	let t0 = ia759442367c80db3(l, lid0, live, x1);
	let t1: R<2> = lo(t0);
	let t2 = splat(x2);
	x3 = t1 & t2;
	let mut t3 = live;
	loop {
		let t4 = bits(&t3);
		if t4.count_ones() <= 2 {
			let mut t5 = t4;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = words4(x1);
				let mut x1_j: i64 = ((t6[8 + j] as u64) << 32 | t6[j] as u64) as i64;
				let t7 = words2(x3);
				let mut x3_j: u32 = t7[j];
				loop {
					let mut t8: bool = (x0.wrapping_add(18768usize).wrapping_add((x3_j as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
					if t8 {
						t8 = (x0.wrapping_add(18768usize).wrapping_add((x3_j as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != x1_j;
					}
					if !t8 { break; }
					x3_j = x3_j.wrapping_add(1u32) & x2;
				}
				let mut t9 = words2(x3);
				t9[j] = x3_j as u32;
				x3 = regs2(t9);
			}
			break;
		}
		let t10 = ix_on(t3, x3);
		let t11 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t10, 16);
		let t12 = ne64(t11, splat64((-1i64) as u64));
		let t13 = ix_on(t3, x3);
		let t14 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t13, 16);
		let t15 = ne64(t14, x1);
		let t16 = t12 & t15;
		t3 = t3 & t16;
		if !any(&t3) { break; }
		let t17 = splat(1u32);
		let t18 = x3 + t17;
		let t19 = splat(x2);
		let t20 = t18 & t19;
		x3 = bsl_r(t3, t20, x3);
	}
	res = x3;
	return res;
}

/// `ukl_atomic_add_at`.
#[inline]
pub(super) unsafe fn i28a8f4943cdca8db(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: R<2>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i19f6ee631142a583(l, lid0, live, x0, x1b, x1i);
	let t1 = splat(x2);
	res = i1e5b5188ef48fa5e(l, lid0, live, t0, t1);
	return res;
}

/// `rel_own_len`.
pub(super) unsafe fn i299ded9202e9e976(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	let t1 = x1 + t0;
	let t2 = Z2;
	let t3 = t1 + t2;
	let t4 = ix_on(live, t3);
	res = ld_u32(x0 as *const u8, t4, 1);
	return res;
}

/// `k0_doc`.
pub(super) unsafe fn i29b600bfa9ac520f(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> [u8; 168] {
	let mut live = splat(u32::MAX);
	let mut res: [u8; 168] = [0u8; 168];
	let t0: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(1u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t1 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t0);
	let t2: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(2u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t3 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t2);
	let t4: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(3u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t5 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t4);
	let t6: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(4u32))) as u64) as usize) as *const u64).read_unaligned();
	let t7: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(6u32))) as u64) as usize) as *const u64).read_unaligned();
	let t8: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(7u32))) as u64) as usize) as *const u64).read_unaligned();
	let t9 = idbdb701b7e3bab3e(l, lid0, splat(u32::MAX), t1, t6, t3, t7, t8, t5, x2);
	res = (t9.as_ptr() as *const [u8; 168]).read_unaligned();
	return res;
}

/// `own_print`.
pub(super) unsafe fn i2a0a4a095751fd28(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<4>, x4: R<2>) -> R<2> {
	let mut x6: u32 = 0;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x5 = splat64(2685821657736338717u64);
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x6);
		let t2 = clt_r(t1, x4);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = x3 + splat64((x6 as u64).wrapping_mul(4u64));
		let t4 = lda_u32(t3, t0);
		let t5: R<4>;
		let t6 = bits(&t0);
		if t6.count_ones() <= 2 {
			let t7 = words2(x1);
			let t8 = words2(x2);
			let t9 = words2(t4);
			let mut t10 = [0u32; 16];
			let mut t11 = t6;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i2a7d88ba22bba310(l, lid0, splat(u32::MAX), x0, t7[j], t8[j], t9[j]);
				t10[j] = vgetq_lane_u32::<0>(t12[0]);
				t10[8 + j] = vgetq_lane_u32::<0>(t12[2]);
			}
			t5 = regs4(t10);
		} else {
			let t13 = splat64(x0 as usize as u64);
			t5 = i947fcedc5fa78b41(l, lid0, t0, t13, x1, x2, t4);
		}
		let t14 = x5 ^ t5;
		let t15 = t14 * splat64(15485907386658061715u64);
		x5 = bsl_w(t0, t15, x5);
		let t16 = t0 & live;
		let t17 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t18 = shr64(x5, 56u64 as u32);
	res = lo(t18);
	return res;
}

/// `cache_open_open_inner`.
pub(super) unsafe fn i2a3ade7091a7036d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: u64 = 0;
	let mut x13: bool = false;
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
		x12 = (arg2 as *const u64).read_unaligned();
		let mut t11: bool = (x11.wrapping_add(336usize) as *const u64).read_unaligned() == 0u64;
		if t11 {
			t11 = (x11.wrapping_add(328usize) as *const u64).read_unaligned() == x12;
		}
		x13 = t11;
		(x11.wrapping_add(320usize) as *mut u64).write_unaligned(64u64);
		let t12: u32;
		if x13 {
			t12 = 1u32;
		} else {
			t12 = 0u32;
		}
		(x11.wrapping_add(344usize) as *mut u64).write_unaligned(t12 as u64);
		if !(x13) {
			(x11.wrapping_add(352usize) as *mut u64).write_unaligned(0u64);
			(x11.wrapping_add(360usize) as *mut u64).write_unaligned(0u64);
			(x11.wrapping_add(368usize) as *mut u64).write_unaligned(0u64);
			(x11.wrapping_add(376usize) as *mut u64).write_unaligned(0u64);
			(x11.wrapping_add(328usize) as *mut u64).write_unaligned(0u64);
		}
		(x11.wrapping_add(336usize) as *mut u64).write_unaligned(1u64);
	}
}

/// `order_fences_inner`.
pub(super) unsafe fn i2a5c5861d7818a93(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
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
		let t11 = i9ac02f40b0d5af9c(l, lid0, live, arg0, arg1, arg2);
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12: R<2>;
		if (4u32.wrapping_mul(64u32)) == 4u32 && ((x10.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t11.as_ptr().wrapping_add(104usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32.wrapping_mul(64u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t13 = (x12 as *const u8).add((x10.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t11.as_ptr().wrapping_add(104usize) as *const u32).read_unaligned()) as usize) * 1);
			t12 = R(core::array::from_fn(|r| vld1q_u32((t13 as *const u32).add(4 * r))));
		} else {
			let mut t14 = Z2;
			if ((x10.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t11.as_ptr().wrapping_add(104usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32.wrapping_mul(64u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t15 = (x12 as *const u8).add((x10.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t11.as_ptr().wrapping_add(104usize) as *const u32).read_unaligned()) as usize) * 1);
				let t16 = (4u32.wrapping_mul(64u32) as usize) * 1;
				t14 = ldj_u32(|j| t15.add(j * t16) as *const u8);
			} else {
				let t17: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t11.as_ptr().wrapping_add(104usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32.wrapping_mul(64u32)))));
				let t18 = ix_on(live, t17);
				t14 = ld_u32(x12 as *const u8, t18, 1);
			}
			t12 = t14;
		}
		let t19: u32 = (t11.as_ptr().wrapping_add(64usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t20 = splat(t19);
		let t21 = if76c7838275c193a(l, lid0, live, t11.as_ptr(), t12, t20);
		let t22: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add((t11.as_ptr().wrapping_add(108usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
		let t23 = words2(t22);
		stj_u64(live, t21, |j| (x12 as *mut u8).add(t23[j] as usize * 1));
	}
}

/// `rel_own`.
#[inline]
pub(super) unsafe fn i2a7d88ba22bba310(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = i6480e056465cad7e(l, lid0, live, x0, x1.wrapping_add(40u32), x2, x3);
	return res;
}

/// `sk_page_add`.
pub(super) unsafe fn i2aa2da3c20e2ba1b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: u64) -> R<2> {
	let mut x3 = Z2;
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i68763132ef77cfc5(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = ix_on(live, x3);
		let t5 = x0.wrapping_add(2384usize) as *const u32;
		let mut t6 = Z2;
		let t7 = words2(t4);
		t6 = ldj_u32(|j| t5.add(t7[j] as usize) as *const u8);
		x4 = cat_w(lo(t6), Z2);
		let t8 = eq64(x4, splat64(0u64));
		let t9 = live & t8;
		{
			let t10 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
			if any(&t9) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(1u64)); }
		}
		let t11 = splat64(2u64) * x4;
		let t12 = t11 * splat64(x2);
		let t13 = t12 + splat64(x2.wrapping_mul(x2));
		let t14 = splat64((x0.wrapping_add(40usize) as *const u64).read_unaligned()) + t13;
		let t15 = words4(t14);
		let t16 = bits(&live);
		if t16 != 0 { let j = 31 - t16.leading_zeros() as usize; (x0.wrapping_add(40usize) as *mut u64).write_unaligned((t15[8 + j] as u64) << 32 | t15[j] as u64); }
		let t17 = ix_on(live, x3);
		let t18 = x0.wrapping_add(2384usize) as *const u32;
		let mut t19 = Z2;
		let t20 = words2(t17);
		t19 = ldj_u32(|j| t18.add(t20[j] as usize) as *const u8);
		let t21 = splat(x2 as u32);
		let t22 = t19 + t21;
		let t23 = words2(x3);
		stj_u32(live, t22, |j| (x0.wrapping_add(2384usize) as *mut u32).add(t23[j] as usize) as *mut u8);
		let t24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t24, res);
		live = live & !live;
	}
	res
}

/// `k0_reindex`.
pub(super) unsafe fn i2aab61c1047d938d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x4 = 384u32.wrapping_add((x0.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
	x5 = x2;
	let mut t0 = live;
	loop {
		let t1 = iota(x5);
		let t2 = splat(x1);
		let t3 = clt_r(t1, t2);
		t0 = t0 & t3;
		if !any(&t0) { break; }
		let t4 = Z2;
		let t5: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32).wrapping_add(x4.wrapping_add(32u32))), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
		let t6 = words2(t5);
		stj_u32(t0, t4, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
		let t7 = t0 & live;
		x5 = x5.wrapping_add(x3);
	}
	i33c4e8cd5e2c45f5(l, lid0, live);
	let t8 = iota(x2);
	let t9 = Z2;
	let t10 = ceq_r(t8, t9);
	let t11 = live & t10;
	if any(&t11) {
		if any(&t11) { (x0.wrapping_add((x4 as u64) as usize) as *mut u32).write_unaligned(0u32); }
		if any(&t11) { (x0.wrapping_add((x4.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(5u32); }
		x6 = 0u32;
		loop {
			if !(x6 < 4u32) { break; }
			if any(&t11) { (x0.wrapping_add((x4 as u64) as usize).wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x6) as u64) as usize) as *mut u16).write_unaligned(0u16); }
			let t12 = x6;
			x6 = x6.wrapping_add(1u32);
		}
		if any(&t11) { (x0.wrapping_add((x4.wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(x1); }
		if any(&t11) { (x0.wrapping_add((x4.wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(0u32); }
		if any(&t11) { (x0.wrapping_add(352usize) as *mut u64).write_unaligned(x4.wrapping_add(32u32).wrapping_add(4u32.wrapping_mul(x1)).wrapping_sub(384u32) as u64); }
		if any(&t11) { (x0.wrapping_add(360usize) as *mut u64).write_unaligned(x4 as u64); }
		if any(&t11) { (x0.wrapping_add(368usize) as *mut u64).write_unaligned(0u64); }
		x7 = splat(384u32);
		loop {
			let t13 = splat(x4);
			let t14 = clt_r(x7, t13);
			let t15 = t14 & t11;
			if !any(&t15) { break; }
			let t16 = splat(4u32);
			let t17 = x7 + t16;
			let t18 = ix_on(t11, t17);
			let t19 = ld_u32(x0 as *const u8, t18, 1);
			let t20 = cle_r(t19, t16);
			let t21 = ix_on(t11, x7);
			let t22 = ld_u32(x0 as *const u8, t21, 1);
			let t23 = splat(4294967295u32);
			let t24 = cne_r(t22, t23);
			let t25 = t20 & t24;
			let t26 = t25 & t11;
			if any(&t26) {
				let t27 = bits(&t11);
				let t28 = words2(x7);
				let mut t29 = t27;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					ic5d8ae5b97cc6aea(l, lid0, splat(u32::MAX), x0, t28[j]);
				}
			}
			let t30: R<2>;
			let t31 = bits(&t11);
			let t32 = words2(x7);
			let mut t33 = [0u32; 8];
			let mut t34 = t31;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = i691bc2074e04df60(l, lid0, splat(u32::MAX), x0, t32[j]);
				t33[j] = t35;
			}
			t30 = regs2(t33);
			x7 = t30;
		}
	}
	i33c4e8cd5e2c45f5(l, lid0, live);
}

/// `member_kills`.
pub(super) unsafe fn i2ab63441ecaa16ff(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(52u64 as usize) as *const u8, t1, 64);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = iac0b07085c522e7f(l, lid0, t5, x0b, x0i, x1b, x1i, x3);
		let t8 = splat(0i32 as u32);
		let t9: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t7[r]), vreinterpretq_s32_u32(t8[r]))));
		let t10: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t9[r])));
		t4 = bsl_r(t5, t10, t4);
	}
	if any(&t6) {
		let t11 = ide852d724afa2979(l, lid0, t6, x0b, x0i, x2, x3);
		let t12: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t11[r])));
		t4 = bsl_r(t6, t12, t4);
	}
	res = tst_r(t4, t4);
	return res;
}

/// `consolidate_digests_items_inner`.
pub(super) unsafe fn i2b7ec01388b0d2ce(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i5acbf882491abe31(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i5acbf882491abe31(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `atom_is`.
pub(super) unsafe fn i2bde88909a74ba64(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: *const u8) -> R<2> {
    let a0: u32 = (x2.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x6, mut x7, mut x8] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = ib161abb0e61ee47a(l, lid0, live, x0, 88u32, 1u32);
	let t0: u32;
	if ((x1) == (0u32)) {
		t0 = 0u32;
	} else {
		t0 = i8789064763663711(l, lid0, live, x0, x1.wrapping_sub(1u32));
	}
	x4 = splat(t0);
	x5 = i8789064763663711(l, lid0, live, x0, x1);
	x6 = splat(a0);
	let mut t1 = live;
	loop {
		let t2 = idfd99ab8a85b85a5(l, lid0, t1, x2, &mut x6, &mut x7);
		x8 = bsl_r(t1, t2, x8);
		let t3 = Z2;
		let t4 = cne_r(t2, t3);
		let t5 = splat(4294967295u32);
		let t6 = cne_r(x8, t5);
		let t7 = t4 & t6;
		t1 = t1 & t7;
		if !any(&t1) { break; }
		x9 = 0u32;
		let mut t8 = t1;
		loop {
			let t9 = splat(x9);
			let t10 = clt_r(t9, x8);
			t8 = t8 & t10;
			if !any(&t8) { break; }
			let t11 = splat(x5);
			let t12 = cge_r(x4, t11);
			let t13 = splat(x3);
			let t14 = t13 + x4;
			let t15 = ix_on(t8, t14);
			let t16 = ld_u8(a1 as *const u8, t15, 1);
			let t17: R<2> = R(core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))));
			let t18 = splat(255u32);
			let t19 = t17 & t18;
			let t20 = cne_r(t16, t19);
			let t21 = t12 | t20;
			let t22 = t8 & t21;
			{
				let t23 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t22, t23, res);
				live = live & !t22;
			}
			let t24 = t8 & live;
			let t25 = x9;
			x9 = x9.wrapping_add(1u32);
			let t26 = x4;
			x4 = x4 - t24;
			t8 = t8 & live;
		}
		t1 = t1 & live;
	}
	if any(&live) {
		let t27 = Z2;
		let t28 = ceq_r(x8, t27);
		let t29 = splat(x5);
		let t30 = ceq_r(x4, t29);
		let t31 = t28 & t30;
		res = bsl_r(live, t31, res);
		live = live & !live;
	}
	res
}

/// `text_unicode`.
pub(super) unsafe fn i2c3802fc8bd18872(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	x2 = ld_u32(x1b as *const u8, t1, 40);
	let t2 = iota(x0i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t3, 40);
	let t5 = clt_r(x2, t4);
	let t6 = ix_on(live, t2);
	let t7 = ld_u64(x0b as *const u8, t6, 40);
	let t8: R<2> = lo(x2);
	let t9 = t7 + cat_w(t8, Z2);
	let t10 = lda_u8(t9, live);
	let t11 = splat(123i32 as u32);
	let t12 = ceq_r(t10, t11);
	let t13 = t5 & t12;
	let t14 = live & t13;
	if any(&t14) {
		let t15 = splat(1u32);
		let t16 = x2 + t15;
		x3 = bsl_r(t14, t16, x3);
		x4 = bsl_r(t14, x3, x4);
		let mut t17 = t14;
		loop {
			let t18 = bits(&t17);
			if t18.count_ones() <= 2 {
				let mut t19 = t18;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = words2(x4);
					let mut x4_j: u32 = t20[j];
					loop {
						let mut t21: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t21 {
							t21 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t21 { break; }
						let t22 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t23 = words2(x4);
					t23[j] = x4_j as u32;
					x4 = regs2(t23);
				}
				break;
			}
			let t24 = ix_on(t17, t2);
			let t25 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t24, 40);
			let t26 = clt_r(x4, t25);
			let t27 = ix_on(t17, t2);
			let t28 = ld_u64(x0b as *const u8, t27, 40);
			let t29: R<2> = lo(x4);
			let t30 = t28 + cat_w(t29, Z2);
			let t31 = lda_u8(t30, t17);
			let t32 = splat(125i32 as u32);
			let t33 = cne_r(t31, t32);
			let t34 = t26 & t33;
			t17 = t17 & t34;
			if !any(&t17) { break; }
			let t35 = t17 & live;
			let t36 = x4;
			x4 = x4 - t35;
		}
		let t37 = ix_on(t14, t2);
		let t38 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t37, 40);
		let t39 = clt_r(x4, t38);
		let mut t40 = Z2;
		let t41 = t14 & t39;
		let t42 = t14 & !t39;
		{
			let t43 = x4 + t15;
			t40 = bsl_r(t41, t43, t40);
		}
		{
			t40 = bsl_r(t42, x4, t40);
		}
		x5 = bsl_r(t14, t40, x5);
	}
	let t44 = live & !t13;
	if any(&t44) {
		x3 = bsl_r(t44, x2, x3);
		let t45 = ix_on(t44, t2);
		let t46 = ld_u64(x0b as *const u8, t45, 40);
		let t47 = ix_on(t44, t2);
		let t48 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t47, 40);
		let t49: R<2>;
		let t50 = bits(&t44);
		if t50.count_ones() <= 2 {
			let t51 = words4(t46);
			let t52 = words2(x2);
			let t53 = words2(t48);
			let mut t54 = [0u32; 8];
			let mut t55 = t50;
			while t55 != 0 {
				let j = t55.trailing_zeros() as usize;
				t55 &= t55 - 1;
				let t56 = i4d6d972c4caa7c28(l, lid0, splat(u32::MAX), ((t51[8 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, t52[j], t53[j], 4u32);
				t54[j] = t56;
			}
			t49 = regs2(t54);
		} else {
			t49 = ia06205cb649db67e(l, lid0, t44, t46, x2, t48, 4u32);
		}
		x5 = bsl_r(t44, t49, x5);
		x4 = bsl_r(t44, t49, x4);
		let t57 = splat(4294967295u32);
		let t58 = ceq_r(x4, t57);
		let t59 = t44 & t58;
		{
			res = bsl_r(t59, t57, res);
			live = live & !t59;
		}
	}
	if any(&live) {
		let t60 = ix_on(live, t2);
		let t61 = ld_u64(x0b as *const u8, t60, 40);
		let t62: R<2>;
		let t63 = bits(&live);
		if t63.count_ones() <= 2 {
			let t64 = words4(t61);
			let t65 = words2(x3);
			let t66 = words2(x4);
			let mut t67 = [0u32; 8];
			let mut t68 = t63;
			while t68 != 0 {
				let j = t68.trailing_zeros() as usize;
				t68 &= t68 - 1;
				let t69 = i9a2495a57453add1(l, lid0, splat(u32::MAX), ((t64[8 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t65[j], t66[j]);
				t67[j] = t69;
			}
			t62 = regs2(t67);
		} else {
			t62 = i3e28a35b8784092f(l, lid0, live, t61, x3, x4);
		}
		x6 = t62;
		let t70 = words2(t0);
		stj_u32(live, x5, |j| (x1b as *mut u8).add(t70[j] as usize * 40));
		let t71 = splat(4294967295u32);
		let t72 = ceq_r(x6, t71);
		let t73 = live & t72;
		{
			res = bsl_r(t73, t71, res);
			live = live & !t73;
		}
		if any(&live) {
			let t74 = splat(55296u32);
			let t75 = cge_r(x6, t74);
			let t76 = splat(56320u32);
			let t77 = clt_r(x6, t76);
			let t78 = t75 & t77;
			let t79 = splat(1u32);
			let t80 = x5 + t79;
			let t81 = ix_on(live, t2);
			let t82 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t81, 40);
			let t83 = clt_r(t80, t82);
			let t84 = t78 & t83;
			let t85 = ix_on(live, t2);
			let t86 = ld_u64(x0b as *const u8, t85, 40);
			let t87: R<2> = lo(x5);
			let t88 = t86 + cat_w(t87, Z2);
			let t89 = lda_u8(t88, live);
			let t90 = splat(92i32 as u32);
			let t91 = ceq_r(t89, t90);
			let t92 = t84 & t91;
			let t93 = ix_on(live, t2);
			let t94 = ld_u64(x0b as *const u8, t93, 40);
			let t95 = x5 + t79;
			let t96: R<2> = lo(t95);
			let t97 = t94 + cat_w(t96, Z2);
			let t98 = lda_u8(t97, live);
			let t99 = splat(117i32 as u32);
			let t100 = ceq_r(t98, t99);
			let t101 = t92 & t100;
			let t102 = live & t101;
			if any(&t102) {
				let t103 = ix_on(t102, t2);
				let t104 = ld_u64(x0b as *const u8, t103, 40);
				let t105 = splat(2u32);
				let t106 = x5 + t105;
				let t107 = ix_on(t102, t2);
				let t108 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t107, 40);
				let t109: R<2>;
				let t110 = bits(&t102);
				if t110.count_ones() <= 2 {
					let t111 = words4(t104);
					let t112 = words2(t106);
					let t113 = words2(t108);
					let mut t114 = [0u32; 8];
					let mut t115 = t110;
					while t115 != 0 {
						let j = t115.trailing_zeros() as usize;
						t115 &= t115 - 1;
						let t116 = i4d6d972c4caa7c28(l, lid0, splat(u32::MAX), ((t111[8 + j] as u64) << 32 | t111[j] as u64) as usize as *const u8, t112[j], t113[j], 4u32);
						t114[j] = t116;
					}
					t109 = regs2(t114);
				} else {
					t109 = ia06205cb649db67e(l, lid0, t102, t104, t106, t108, 4u32);
				}
				x7 = t109;
				let t117 = ceq_r(x7, t71);
				let mut t118 = Z2;
				let t119 = t102 & t117;
				let t120 = t102 & !t117;
				{
					t118 = bsl_r(t119, t71, t118);
				}
				if any(&t120) {
					let t121 = ix_on(t120, t2);
					let t122 = ld_u64(x0b as *const u8, t121, 40);
					let t123 = x5 + t105;
					let t124: R<2>;
					let t125 = bits(&t120);
					if t125.count_ones() <= 2 {
						let t126 = words4(t122);
						let t127 = words2(t123);
						let t128 = words2(x7);
						let mut t129 = [0u32; 8];
						let mut t130 = t125;
						while t130 != 0 {
							let j = t130.trailing_zeros() as usize;
							t130 &= t130 - 1;
							let t131 = i9a2495a57453add1(l, lid0, splat(u32::MAX), ((t126[8 + j] as u64) << 32 | t126[j] as u64) as usize as *const u8, t127[j], t128[j]);
							t129[j] = t131;
						}
						t124 = regs2(t129);
					} else {
						t124 = i3e28a35b8784092f(l, lid0, t120, t122, t123, x7);
					}
					t118 = bsl_r(t120, t124, t118);
				}
				x8 = t118;
				let t132 = cge_r(x8, t76);
				let t133 = splat(57344u32);
				let t134 = clt_r(x8, t133);
				let t135 = t132 & t134;
				let t136 = t102 & t135;
				if any(&t136) {
					let t137 = words2(t0);
					stj_u32(t136, x7, |j| (x1b as *mut u8).add(t137[j] as usize * 40));
					let t138 = x6 - t74;
					let t139: R<2> = R(core::array::from_fn(|r| vshlq_u32(t138[r], vdupq_n_s32((10u32 & 31) as i32))));
					let t140 = splat(65536u32);
					let t141 = t140 + t139;
					let t142 = x8 - t76;
					let t143 = t141 + t142;
					res = bsl_r(t136, t143, res);
					live = live & !t136;
				}
			}
			if any(&live) {
				let t144: R<2>;
				let t145 = bits(&live);
				if t145.count_ones() <= 2 {
					let t146 = words2(x6);
					let mut t147 = [0u32; 8];
					let mut t148 = t145;
					while t148 != 0 {
						let j = t148.trailing_zeros() as usize;
						t148 &= t148 - 1;
						let t149 = i7a843731b7f7d17b(l, lid0, splat(u32::MAX), t146[j]);
						t147[j] = if t149 { u32::MAX } else { 0 };
					}
					t144 = regs2(t147);
				} else {
					t144 = i39de85c81bc55f60(l, lid0, live, x6);
				}
				let mut t150 = Z2;
				let t151 = live & t144;
				let t152 = live & !t144;
				{
					t150 = bsl_r(t151, x6, t150);
				}
				{
					t150 = bsl_r(t152, t71, t150);
				}
				res = bsl_r(live, t150, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `probe_cmp`.
pub(super) unsafe fn i2c898176bc647a20(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2 = clt_r(t1, x3);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = words4(x0);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ia7c2c411527f33aa(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = regs2(t6);
		} else {
			let t9 = splat(x4);
			t3 = ia16ce65db50e864c(l, lid0, t0, x0, t9);
		}
		x5 = if1bdfd6cea156a2d(l, lid0, t0, x1, x2, t3);
		let t10: R<4>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = words4(x0);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i8a74d6c5c95e22b0(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t10 = regs4(t13);
		} else {
			t10 = i88627f2342276859(l, lid0, t0, x0, x4);
		}
		x6 = t10;
		let t17 = ne64(x5, x6);
		let t18 = t0 & t17;
		{
			let t19 = lt64s(x5, x6);
			let mut t20 = Z2;
			let t21 = t18 & t19;
			let t22 = t18 & !t19;
			{
				let t23 = splat((-1i32) as u32);
				t20 = bsl_r(t21, t23, t20);
			}
			{
				let t24 = splat(1i32 as u32);
				t20 = bsl_r(t22, t24, t20);
			}
			res = bsl_r(t18, t20, res);
			live = live & !t18;
		}
		let t25 = t0 & live;
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t27 = splat(0i32 as u32);
		res = bsl_r(live, t27, res);
		live = live & !live;
	}
	res
}

/// `merge_segments_items_inner`.
pub(super) unsafe fn i2d06e441b64cc05a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = icb861f7f51b463ad(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = icb861f7f51b463ad(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `order_open_inner`.
pub(super) unsafe fn i2d60bd76862a4533(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11 = [0u8; 128];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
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
		let t11 = i9ac02f40b0d5af9c(l, lid0, live, arg0, arg1, arg2);
		if any(&live) { core::ptr::copy(t11.as_ptr(), (x11.as_mut_ptr() as *const u8) as *mut u8, 128); }
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = ie2d6c786589e560b(l, lid0, live, x12);
		let t13: u64 = ((x11.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(((x11.as_mut_ptr() as *const u8).wrapping_add(92usize) as *const u32).read_unaligned())).wrapping_add(t12) as u64;
		let t14 = i8e0c80718530827d(l, lid0, live, arg5, 1u32, t13);
		if !(t14) {
			return;
		}
		if26a2df008cf06ca(l, lid0, live, x12);
		let t15 = i9ac02f40b0d5af9c(l, lid0, live, arg0, arg1, arg2);
		if any(&live) { core::ptr::copy(t15.as_ptr(), (x11.as_mut_ptr() as *const u8) as *mut u8, 128); }
		(x12.wrapping_add((((x11.as_mut_ptr() as *const u8).wrapping_add(100usize) as *const u32).read_unaligned() as u64) as usize) as *mut u32).write_unaligned(((x11.as_mut_ptr() as *const u8).wrapping_add(88usize) as *const u32).read_unaligned());
		(x12.wrapping_add((((x11.as_mut_ptr() as *const u8).wrapping_add(100usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(((x11.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned());
		x13 = 0u32;
		loop {
			if !(x13 < 4u32) { break; }
			(x12.wrapping_add((((x11.as_mut_ptr() as *const u8).wrapping_add(100usize) as *const u32).read_unaligned() as u64) as usize).wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x13) as u64) as usize) as *mut u16).write_unaligned(((x11.as_mut_ptr() as *const u8).wrapping_add(64usize).wrapping_add((x13 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u16);
			let t16 = x13;
			x13 = x13.wrapping_add(1u32);
		}
		(x12.wrapping_add((((x11.as_mut_ptr() as *const u8).wrapping_add(100usize) as *const u32).read_unaligned().wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(((x11.as_mut_ptr() as *const u8).wrapping_add(92usize) as *const u32).read_unaligned());
		(x12.wrapping_add((((x11.as_mut_ptr() as *const u8).wrapping_add(100usize) as *const u32).read_unaligned().wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(((x11.as_mut_ptr() as *const u8).wrapping_add(96usize) as *const u32).read_unaligned());
		i3493ef7f7b80f384(l, lid0, live, x12, ((x11.as_mut_ptr() as *const u8).wrapping_add(112usize) as *const u32).read_unaligned());
	}
}

/// `delta_touch`.
#[inline]
pub(super) unsafe fn i2dbb1acd05ccc691(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut live = k;
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = ib3a2423e48301918(l, lid0, live, x0, x1);
	}
}

/// `delta_work_reset`.
#[inline]
pub(super) unsafe fn i2dbcbc73de655b8f(l: &Launch, lid0: u32, arg0: *const u8) {
	let mut x1: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	x1 = id5db5c6602de181a(l, lid0, splat(u32::MAX), arg0);
	if ((x1) != (((0u64) as u64 as usize as *const u8))) {
		(x1 as *mut u32).write_unaligned(0u32);
	}
}

/// `ukl_tg_min`.
pub(super) unsafe fn i2e0b654f51d69200(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32, x2: u32, arg8: *const u8) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x8 = Z2;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = x1 & 7u32;
	x5 = x1 >> 3;
	x6 = x2.checked_div(8u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		res = i4a382eaf33a9c0b3(l, lid0, live, x0);
		return res;
	}
	x7 = i4a382eaf33a9c0b3(l, lid0, live, x0);
	let t0 = iota(x4);
	let t1 = Z2;
	let t2 = ceq_r(t0, t1);
	let t3 = live & t2;
	{
		if any(&t3) { (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x7); }
	}
	i07563fa947a53de0(l, lid0, live);
	x8 = splat(4294967295u32);
	x9 = x4;
	let mut t4 = live;
	loop {
		let t5 = bits(&t4);
		if t5.count_ones() <= 2 {
			let mut t6 = t5;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = words2(x8);
				let mut x8_j: u32 = t7[j];
				let mut x9_j: u32 = x9.wrapping_add(j as u32);
				loop {
					if !(x9_j < x6) { break; }
					let t8: u32;
					if (((arg8.wrapping_add((((x9_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) < (x8_j)) {
						t8 = (arg8.wrapping_add((x9_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
					} else {
						t8 = x8_j;
					}
					x8_j = t8;
					x9_j = x9_j.wrapping_add(8u32);
				}
				let mut t9 = words2(x8);
				t9[j] = x8_j as u32;
				x8 = regs2(t9);
			}
			break;
		}
		let t10 = iota(x9);
		let t11 = splat(x6);
		let t12 = clt_r(t10, t11);
		t4 = t4 & t12;
		if !any(&t4) { break; }
		let mut t13: R<2>;
		if all(&t4) {
			let t14 = (arg8 as *const u32).add(x9 as usize);
			t13 = R([vld1q_u32(t14.add(0)), vld1q_u32(t14.add(4))]);
		} else {
			let t15 = ix_on(t4, t10);
			let t16 = arg8 as *const u32;
			let mut t17 = Z2;
			let t18 = words2(t15);
			t17 = ldj_u32(|j| t16.add(t18[j] as usize) as *const u8);
			t13 = t17;
		}
		let t19 = clt_r(t13, x8);
		let mut t20 = Z2;
		let t21 = t4 & t19;
		let t22 = t4 & !t19;
		if any(&t21) {
			let mut t23: R<2>;
			if all(&t21) {
				let t24 = (arg8 as *const u32).add(x9 as usize);
				t23 = R([vld1q_u32(t24.add(0)), vld1q_u32(t24.add(4))]);
			} else {
				let t25 = ix_on(t21, t10);
				let t26 = arg8 as *const u32;
				let mut t27 = Z2;
				let t28 = words2(t25);
				t27 = ldj_u32(|j| t26.add(t28[j] as usize) as *const u8);
				t23 = t27;
			}
			t20 = bsl_r(t21, t23, t20);
		}
		{
			t20 = bsl_r(t22, x8, t20);
		}
		x8 = bsl_r(t4, t20, x8);
		let t29 = t4 & live;
		x9 = x9.wrapping_add(8u32);
	}
	x10 = i4a382eaf33a9c0b3(l, lid0, live, x8);
	i07563fa947a53de0(l, lid0, live);
	res = x10;
	return res;
}

/// `rr_lang_name`.
pub(super) unsafe fn i2e3e7e94b9cf091a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> [[u8; 24]; 8] {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6_0: *const u8 = core::ptr::null();
	let mut x6_16: bool = false;
	let mut x6_17: u8 = 0;
	let mut x6_18: u16 = 0;
	let mut x6_20: u32 = 0;
	let [mut x6_8, mut x6_12] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(328usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	x4 = 336u32.wrapping_add(4u32.wrapping_mul(x2));
	x5 = x4.wrapping_add(4u32.wrapping_mul(x3));
	x6_0 = 0usize as *const u8;
	let t0 = Z2;
	x6_8 = t0;
	x6_12 = t0;
	x6_16 = false;
	x6_17 = 0u8;
	x6_18 = 0u16;
	x6_20 = 0u32;
	x6_0 = x0;
	let t1 = cgt_r(x1, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	if any(&t3) {
		let t5 = splat(1u32);
		let t6 = x1 - t5;
		let t7 = splat(4u32);
		let t8 = t7 * t6;
		let t9 = splat(x4);
		let t10 = t9 + t8;
		let t11 = ix_on(t3, t10);
		let t12 = ld_u32(x0 as *const u8, t11, 1);
		t2 = bsl_r(t3, t12, t2);
	}
	{
		t2 = bsl_r(t4, t0, t2);
	}
	let t13 = splat(x5);
	x6_8 = t13 + t2;
	let t14 = splat(4u32);
	let t15 = t14 * x1;
	let t16 = splat(x4);
	let t17 = t16 + t15;
	let t18 = ix_on(live, t17);
	let t19 = ld_u32(x0 as *const u8, t18, 1);
	let t20 = splat(x5);
	x6_12 = t20 + t19;
	x6_16 = 0i32 != 0;
	let mut t21 = [[0u8; 24]; 8];
	let t22 = words2(x6_8);
	let t23 = words2(x6_12);
	for j in 0..8 { (t21[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x6_0); (t21[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t22[j]); (t21[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t23[j]); (t21[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x6_16); (t21[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x6_17); (t21[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x6_18); (t21[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x6_20); }
	for j in 0..8 { { res[j] = (((t21.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `clif_f16_end_stated`.
#[inline]
pub(super) unsafe fn i2ef7c4dd2d25830d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i8761ef5d4acfda15(l, lid0, live, x0, x1, x2);
	let t1 = i3450803694a4acbb(l, lid0, live, x0, x1, x2);
	res = t0 + t1;
	return res;
}

/// `rr_sym_text`.
#[inline]
pub(super) unsafe fn i2f4392dda65280d4(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ie527b10443531526(l, lid0, live, &mut (*x0), x1);
	let t1 = (*x0)[2] + t0;
	res = lda_u32(t1, live);
	return res;
}

/// `delta_work`.
pub(super) unsafe fn i2f5f39f1efc582e8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<4> {
	let [mut x1, mut x2] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x1 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64(8u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	let t3 = x1 - splat64(1u64);
	let t4 = t3 * splat64(32u64);
	x2 = t1 + t4;
	let t5 = addrs_w(x2, live);
	let t6 = ne64(x1, splat64(0u64));
	let t7 = ldj_u32(|j| (t5[j] as *const u8) as *const u8);
	let t8 = splat(4294967295u32);
	let t9 = ceq_r(t7, t8);
	let t10 = t6 & t9;
	let mut t11 = Z4;
	let t12 = live & t10;
	let t13 = live & !t10;
	{
		let t14 = x2 + splat64(16u64);
		let t15: [usize; 8] = core::array::from_fn(|j| t5[j].wrapping_add(16u64 as u64 as usize));
		let t16 = ldj_u64(|j| (t15[j] as *const u8) as *const u8);
		let t17 = t16 + splat64(320u64);
		t11 = bsl_w(t12, t17, t11);
	}
	{
		let t18 = splat64(0u64);
		t11 = bsl_w(t13, t18, t11);
	}
	res = t11;
	return res;
}

/// `part_of`.
pub(super) unsafe fn i2f748925af503097(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>) -> R<4> {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a2: u32 = (x1.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x3 = (a0.wrapping_add(4usize) as *const u32).read_unaligned();
	let t0: R<4>;
	if ((x3) == (4294967295u32)) {
		t0 = splat64(0i64 as u64);
	} else {
		let t1 = splat(4u32);
		let t2 = t1 * x2;
		let t3 = splat(a2);
		let t4 = t3 + t2;
		let t5 = ix_on(live, t4);
		let t6 = ld_u32(a1 as *const u8, t5, 1);
		let t7 = splat(x3);
		t0 = iffcc4acc9643f229(l, lid0, live, x0, t6, t7);
	}
	res = t0;
	return res;
}

/// `parts_len`.
#[inline]
pub(super) unsafe fn i2f8ba3661375c634(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (x0.wrapping_add(328usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `k0_text`.
#[inline]
pub(super) unsafe fn i2fc75f65b27bd378(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i303fecaea6ec383e(l, lid0, live, x0b, x0i, x1);
	res = cat_w(lo(t0), Z2);
	return res;
}

/// `phase_ixmarks`.
pub(super) unsafe fn i30150d817d4392b0(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) {
    let a0: u32 = (x2.wrapping_add(212usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a2: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
    let a3: u32 = (x2.wrapping_add(220usize) as *const u32).read_unaligned();
    let a4: u32 = (x2.wrapping_add(208usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut live = splat(u32::MAX);
	x5 = x4.checked_div(a0).unwrap_or(0);
	x6 = x4.checked_rem(a0).unwrap_or(0);
	x7 = i1e511a505b033471(l, lid0, splat(u32::MAX), x0, x2, x5);
	let t0 = i698d0ae398f8759e(l, lid0, splat(u32::MAX), x0, x2, x5);
	if t0 {
		return;
	}
	x8 = (a1.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *const u32).read_unaligned();
	x9 = (a1.wrapping_add((a2.wrapping_add(8u32.wrapping_mul(x8)) as u64) as usize) as *const u64).read_unaligned();
	let t1 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x0, x7.wrapping_add(32u32), 4u32);
	x10 = (x0.wrapping_add((t1.wrapping_add(4u32.wrapping_mul((x9 as u32) & a3.wrapping_sub(1u32))) as u64) as usize) as *const u32).read_unaligned();
	x11 = (x9.wrapping_shr(32u64 as u32) as u32) & (!1u32);
	x12 = x6;
	't2: loop {
		let mut t3: bool = x12 > x10;
		if t3 {
			t3 = x12.wrapping_add(8u32) > x6;
		}
		if !t3 { break; }
		't4: {
			x13 = (a1.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x5.wrapping_mul(a0).wrapping_add(x12).wrapping_sub(1u32))) as u64) as usize) as *const u32).read_unaligned();
			if ((((((((a1.wrapping_add((((a2).wrapping_add((8u32).wrapping_mul(x13))) as u64) as usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32)) & (!(1u32)))) != (x11)) {
				break 't4;
			}
			let t5: u32 = (x2.wrapping_add(8usize).wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			let t6 = i6f2401c244e2f28d(l, lid0, splat(u32::MAX), x0, a4, x13.checked_rem(a0).unwrap_or(0), x8.checked_rem(a0).unwrap_or(0), x2.wrapping_add(48usize).wrapping_add((x5 as u64).wrapping_mul(32u64) as usize), t5);
			if any(&t6) {
				let t7: R<2>;
				let t8 = bits(&t6);
				if t8.count_ones() <= 2 {
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x0, x7.wrapping_add(48u32), 4u32);
						t9[j] = t11;
					}
					t7 = regs2(t9);
				} else {
					let t12 = ie0ed307f4b175115(l, lid0, t6, x0, x7.wrapping_add(48u32), 4u32);
					t7 = splat(t12);
				}
				let t13 = splat(4u32.wrapping_mul(x6));
				let t14 = t7 + t13;
				let t15 = ix_on(t6, t14);
				let t16 = ld_u32(x0 as *const u8, t15, 1);
				let t17 = splat(1u32);
				let t18 = t16 | t17;
				let t19 = words2(t14);
				stj_u32(t6, t18, |j| (x0 as *mut u8).add(t19[j] as usize * 1));
			}
			break 't2;
		}
		let t20 = x12;
		x12 = x12.wrapping_sub(1u32);
	}
}

/// `digest_before`.
pub(super) unsafe fn i301ac5d2f95c53ef(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>) -> R<4> {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x3 = i09079509f58307b1(l, lid0, live, x0);
	let t0 = splat(x3);
	let t1 = ceq_r(x2, t0);
	let t2 = live & t1;
	if any(&t2) {
		let t3 = iota(x1i);
		let t4 = ix_on(t2, t3);
		let t5 = ld_u64(x1b as *const u8, t4, 40);
		let t6 = ix_on(t2, t3);
		let t7 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t6, 40);
		let t8 = splat(8u32.wrapping_mul(x3.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0)));
		let t9 = t7 + t8;
		let t10: R<2> = lo(t9);
		let t11 = t5 + cat_w(t10, Z2);
		let t12 = lda_u64(t11, t2);
		res = bsl_w(t2, t12, res);
		live = live & !t2;
	}
	if any(&live) {
		let t13 = iota(x1i);
		let t14 = ix_on(live, t13);
		let t15 = ld_u64(x1b as *const u8, t14, 40);
		let t16 = ix_on(live, t13);
		let t17 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t16, 40);
		let t18: R<2> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vdupq_n_s32(-6))));
		let t19 = splat(8u32);
		let t20 = t19 * t18;
		let t21 = t17 + t20;
		let t22: R<2> = lo(t21);
		let t23 = t15 + cat_w(t22, Z2);
		let t24 = lda_u64(t23, live);
		let t25 = ix_on(live, t13);
		let t26 = ld_u64(x1b as *const u8, t25, 40);
		let t27 = ix_on(live, t13);
		let t28 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t27, 40);
		let t29 = t19 * x2;
		let t30 = t28 + t29;
		let t31: R<2> = lo(t30);
		let t32 = t26 + cat_w(t31, Z2);
		let t33 = lda_u64(t32, live);
		let t34 = t24 + t33;
		res = bsl_w(live, t34, res);
		live = live & !live;
	}
	res
}

/// `k0_pass_count_items_n`.
pub(super) unsafe fn i302237a936e4d3b5(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = ib13af61765e5a2b3(l, lid0, live, arg0, x2);
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = i6416d751ff0676a5(l, lid0, live, x7);
	res = i1bb0b02f9dad0f9f(l, lid0, live, x6, x9);
	return res;
}

/// `square_map_items_inner`.
pub(super) unsafe fn i3033b5a2321d2b37(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i9914edf5b12eebbf(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i9914edf5b12eebbf(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `rr_sym_text`.
pub(super) unsafe fn i303fecaea6ec383e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 200);
	let t3: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
	let t4: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
	let t5 = cat_w(lo(t3), lo(t4));
	let t6 = splat64(x0b as usize as u64) + t5;
	let t7 = cat_w(lo(t6), hi(t6));
	let t8 = icfb064eb423a1332(l, lid0, live, t7, x1);
	let t9 = t2 + t8;
	res = lda_u32(t9, live);
	return res;
}

/// `ukl_atomic_min`.
#[inline]
pub(super) unsafe fn i30f3bc89144e4eaa(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = words4(x0);
	let t1 = words2(x1);
	let mut t2 = [0u32; 8];
	let t3 = words2(live);
	for j in 0..8 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_min(t1[j] as u32, Relaxed) as u32; } }
	return res;
}

/// `clif_rel_len`.
pub(super) unsafe fn i30fbe18febf78706(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x2 = 0u32;
	x2 = x1;
	x3 = x2.wrapping_add(40u32);
	x4 = i5cd2345e57cc6f38(l, lid0, live, x0, x3);
	res = x4;
	return res;
}

/// `k0_atom`.
pub(super) unsafe fn i31f78938b60dd49d(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>, x4: R<4>, x5: R<2>, x6: &mut R<2>) -> R<2> {
	let [mut x8, mut x9] = [Z2; 2];
	let mut x7 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		x8 = i3a47792fd5fc8962(l, lid0, t0, x0b, x0i, x5, &mut x7, &mut (*x6));
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x8, t1);
		let t3 = t0 & t2;
		{
			res = bsl_r(t3, x8, res);
			live = live & !t3;
		}
		t0 = t0 & live;
		if any(&t0) {
			let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			t0 = t0 & t4;
		}
		if !any(&t0) { break; }
	}
	if any(&live) {
		let t5 = iota(x0i);
		let t6 = ix_on(live, t5);
		let t7 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t6, 200);
		let t8 = sx64(x3);
		let t9 = cat_w(lo(x2), Z2);
		i84242feded63909a(l, lid0, live, x1b, x1i, 1u32, t7, t9, t8, (-1i32) as i64, x4, x7);
		let t10: R<2>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = words2(x5);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i93b78ff77f687597(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t12[j], 30u32);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
			}
			t10 = regs2(t13);
		} else {
			let t16: R<2> = R(core::array::from_fn(|r| vmulq_u32(t5[r], vdupq_n_u32(200))));
			let t17: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t5[r], vdupq_n_u32(200))));
			let t18 = cat_w(lo(t16), lo(t17));
			let t19 = splat64(x0b as usize as u64) + t18;
			let t20 = cat_w(lo(t19), hi(t19));
			t10 = i7f7e7f8eb739d3e6(l, lid0, live, t20, x5, 30u32);
		}
		x9 = t10;
		let t21 = splat(4294967295u32);
		let t22 = ceq_r(x9, t21);
		let mut t23 = Z2;
		let t24 = live & t22;
		let t25 = live & !t22;
		{
			t23 = bsl_r(t24, t21, t23);
		}
		if any(&t25) {
			let t26 = i230c0147e6ea95e8(l, lid0, t25, x0b, x0i, x1b, x1i, x2, x3, x9, &mut (*x6));
			t23 = bsl_r(t25, t26, t23);
		}
		res = bsl_r(live, t23, res);
		live = live & !live;
	}
	res
}

/// `atoms_find`.
pub(super) unsafe fn i321969ec677cac39(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<4>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i0770a6795668aa05(l, lid0, live, x0, 0u32);
	let t0 = i0770a6795668aa05(l, lid0, live, x0, 32u32);
	x4 = x3.wrapping_add(t0);
	x5 = i0770a6795668aa05(l, lid0, live, x0, 48u32);
	x6 = ib161abb0e61ee47a(l, lid0, live, x0, 80u32, 8u32);
	let t1 = shr64(x2, 32u64 as u32);
	x7 = lo(t1);
	let t2: R<2> = lo(x2);
	let t3 = splat(x5);
	x8 = t2 & t3;
	let mut t4 = live;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t4 = t4 & t5;
		if !any(&t4) { break; }
		let t6 = splat(8u32);
		let t7 = t6 * x8;
		let t8 = splat(x6);
		let t9 = t8 + t7;
		let t10 = ix_on(t4, t9);
		x9 = ld_u32(a0 as *const u8, t10, 1);
		let t11 = Z2;
		let t12 = ceq_r(x9, t11);
		let t13 = t4 & t12;
		{
			let t14 = splat(4294967295u32);
			res = bsl_r(t13, t14, res);
			live = live & !t13;
		}
		let t15 = t4 & live;
		if any(&t15) {
			let t16 = splat(1u32);
			x10 = x9 - t16;
			let t17 = t6 * x8;
			let t18 = splat(x6);
			let t19 = t18 + t17;
			let t20 = splat(4u32);
			let t21 = t19 + t20;
			let t22 = ix_on(t15, t21);
			let t23 = ld_u32(a0 as *const u8, t22, 1);
			let t24 = ceq_r(t23, x7);
			let t25 = splat(x3);
			let t26 = cge_r(x10, t25);
			let t27 = t24 & t26;
			let t28 = splat(x4);
			let t29 = clt_r(x10, t28);
			let t30 = t27 & t29;
			let t31 = t15 & t30;
			let mut t32: R<2> = t30;
			if any(&t31) {
				let t33 = splat(x3);
				let t34 = x10 - t33;
				let t35: R<2>;
				let t36 = bits(&t31);
				if t36.count_ones() <= 2 {
					let t37 = words2(t34);
					let mut t38 = [0u32; 8];
					let mut t39 = t36;
					while t39 != 0 {
						let j = t39.trailing_zeros() as usize;
						t39 &= t39 - 1;
						let t40 = i2bde88909a74ba64(l, lid0, splat(u32::MAX), x0, t37[j], x1);
						t38[j] = vgetq_lane_u32::<0>(t40[0]);
					}
					t35 = regs2(t38);
				} else {
					t35 = id2a5b9a33af8c319(l, lid0, t31, x0, t34, x1);
				}
				t32 = bsl_r(t31, t35, t32);
			}
			let t41 = t15 & t32;
			{
				res = bsl_r(t41, x10, res);
				live = live & !t41;
			}
		}
		let t42 = t4 & live;
		let t43 = splat(1u32);
		let t44 = x8 + t43;
		let t45 = splat(x5);
		x8 = t44 & t45;
		t4 = t4 & live;
	}
	res
}

/// `runs_net_at`.
#[inline]
pub(super) unsafe fn i324276ec227befc0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	let t0 = ie4787f40faf932a0(l, lid0, live, x0);
	let t1 = icb00ca30815f117c(l, lid0, live, t0.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize));
	res = t1 as i32;
	return res;
}

/// `order_seal_inner`.
pub(super) unsafe fn i32d4bc5cb1eb2105(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let mut x11_100: u32 = 0;
	let mut x11_112: u32 = 0;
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
		let t11 = i9ac02f40b0d5af9c(l, lid0, live, arg0, arg1, arg2);
		x11_100 = (t11.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
		x11_112 = (t11.as_ptr().wrapping_add(112) as *const u32).read_unaligned();
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		(x12.wrapping_add(352usize) as *mut u64).write_unaligned(x11_112.wrapping_sub(384u32) as u64);
		ie883873d3317f3e4(l, lid0, live, x12, x11_100);
	}
}

/// `merge_pscan_items_inner`.
pub(super) unsafe fn i3306a5f22db96ab7(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ice45c99ecd0d5881(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ice45c99ecd0d5881(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ukl_tg_barrier_device`.
#[inline]
pub(super) unsafe fn i33c4e8cd5e2c45f5(l: &Launch, lid0: u32, k: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
}

