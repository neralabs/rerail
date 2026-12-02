//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `delta_start`.
pub(super) unsafe fn ic22eaedf5ac4dfc6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	x2 = Z2;
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<4>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = words4(x0);
			let t6 = words2(x3);
			let mut t7 = [0u32; 16];
			let mut t8 = t4;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = if760e5411abc21d8(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j]);
				let t10: u64 = t9 as usize as u64;
				t7[j] = t10 as u32;
				t7[8 + j] = (t10 >> 32) as u32;
			}
			t3 = regs4(t7);
		} else {
			t3 = i09ae6b003498f218(l, lid0, t0, x0, x3);
		}
		x4 = t3;
		let t11 = addrs_w(x4, t0);
		let t12: R<2>;
		let t13 = bits(&t0);
		if t13.count_ones() <= 2 {
			let t14 = words4(x4);
			let mut t15 = [0u32; 8];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = idd17666eae9f8eed(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8);
				t15[j] = if t17 { u32::MAX } else { 0 };
			}
			t12 = regs2(t15);
		} else {
			t12 = idf1bf0d3e4699a50(l, lid0, t0, x4);
		}
		let t18 = !t12;
		let t19 = t0 & t18;
		if any(&t19) {
			let t20: R<2>;
			let t21 = bits(&t19);
			if t21.count_ones() <= 2 {
				let t22 = words4(x4);
				let mut t23 = [0u32; 8];
				let mut t24 = t21;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i6660b36bab760404(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8);
					t23[j] = t25;
				}
				t20 = regs2(t23);
			} else {
				t20 = i46ef57e543a83427(l, lid0, t19, x4);
			}
			let t26 = x2 + t20;
			res = bsl_r(t19, t26, res);
			live = live & !t19;
		}
		let t27 = t0 & live;
		if any(&t27) {
			let t28: R<2>;
			let t29 = bits(&t27);
			if t29.count_ones() <= 2 {
				let t30 = words4(x4);
				let mut t31 = [0u32; 8];
				let mut t32 = t29;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33 = ib982d6185cf64269(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8);
					t31[j] = t33;
				}
				t28 = regs2(t31);
			} else {
				t28 = ibac6f3f262721009(l, lid0, t27, x4);
			}
			let t34 = x2 + t28;
			x2 = bsl_r(t27, t34, x2);
			let t35: R<2>;
			let t36 = bits(&t27);
			if t36.count_ones() <= 2 {
				let t37 = words4(x4);
				let mut t38 = [0u32; 8];
				let mut t39 = t36;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = ia1d39e564367d042(l, lid0, splat(u32::MAX), ((t37[8 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8);
					t38[j] = t40;
				}
				t35 = regs2(t38);
			} else {
				t35 = i6f108149736d4ed5(l, lid0, t27, x4);
			}
			x3 = t35;
		}
		t0 = t0 & live;
	}
	if any(&live) {
		res = bsl_r(live, x2, res);
		live = live & !live;
	}
	res
}

/// `digest_before`.
pub(super) unsafe fn ic282875e4227366c(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<4> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x3 = i64061235876550ca(l, lid0, live, x0b, x0i);
	let t0 = ceq_r(x2, x3);
	let t1 = live & t0;
	if any(&t1) {
		let t2 = iota(x1i);
		let t3 = ix_on(t1, t2);
		let t4 = ld_u64(x1b as *const u8, t3, 40);
		let t5 = ix_on(t1, t2);
		let t6 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t5, 40);
		let t7 = splat(64u32);
		let t8 = x3 + t7;
		let t9 = splat(1u32);
		let t10 = t8 - t9;
		let t11: R<2> = R(core::array::from_fn(|r| vshlq_u32(t10[r], vdupq_n_s32(-6))));
		let t12 = splat(8u32);
		let t13 = t12 * t11;
		let t14 = t6 + t13;
		let t15: R<2> = lo(t14);
		let t16 = t4 + cat_w(t15, Z2);
		let t17 = lda_u64(t16, t1);
		res = bsl_w(t1, t17, res);
		live = live & !t1;
	}
	if any(&live) {
		let t18 = iota(x1i);
		let t19 = ix_on(live, t18);
		let t20 = ld_u64(x1b as *const u8, t19, 40);
		let t21 = ix_on(live, t18);
		let t22 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t21, 40);
		let t23: R<2> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vdupq_n_s32(-6))));
		let t24 = splat(8u32);
		let t25 = t24 * t23;
		let t26 = t22 + t25;
		let t27: R<2> = lo(t26);
		let t28 = t20 + cat_w(t27, Z2);
		let t29 = lda_u64(t28, live);
		let t30 = ix_on(live, t18);
		let t31 = ld_u64(x1b as *const u8, t30, 40);
		let t32 = ix_on(live, t18);
		let t33 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t32, 40);
		let t34 = t24 * x2;
		let t35 = t33 + t34;
		let t36: R<2> = lo(t35);
		let t37 = t31 + cat_w(t36, Z2);
		let t38 = lda_u64(t37, live);
		let t39 = t29 + t38;
		res = bsl_w(live, t39, res);
		live = live & !live;
	}
	res
}

/// `runs_first`.
pub(super) unsafe fn ic2cfa652d24348c0(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i225409e879c226f2(l, lid0, live, x0);
	let t1 = i7cb0a6d71b7d99ed(l, lid0, live, x0, x1);
	let t2: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t1[r])));
	let t3: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t1[r])));
	let t4 = cat_w(t2, t3);
	let t5 = t0 + t4;
	let t6 = ib6e985dd9d3ad122(l, lid0, live, t5);
	let t7 = splat(1u32);
	let t8 = x1 + t7;
	res = ceq_r(t6, t8);
	return res;
}

/// `part_of`.
pub(super) unsafe fn ic3041bc824e26aef(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<4> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 40);
	let t3 = t2 + splat64(4u64);
	x3 = lda_u32(t3, live);
	let t4 = splat(4294967295u32);
	let t5 = ceq_r(x3, t4);
	let mut t6 = Z4;
	let t7 = live & t5;
	let t8 = live & !t5;
	{
		let t9 = splat64(0i64 as u64);
		t6 = bsl_w(t7, t9, t6);
	}
	if any(&t8) {
		let t10 = iota(x1i);
		let t11 = ix_on(t8, t10);
		let t12 = ld_u64(x1b as *const u8, t11, 64);
		let t13 = ix_on(t8, t10);
		let t14 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t13, 64);
		let t15 = splat(4u32);
		let t16 = t15 * x2;
		let t17 = t14 + t16;
		let t18: R<2> = lo(t17);
		let t19 = t12 + cat_w(t18, Z2);
		let t20 = lda_u32(t19, t8);
		let t21 = i3326f5b52c54b429(l, lid0, t8, x0b, x0i, t20, x3);
		t6 = bsl_w(t8, t21, t6);
	}
	res = t6;
	return res;
}

/// `rr_child`.
pub(super) unsafe fn ic314471a03fce3c3(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>, x2: u32) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = i3dfff2813db6595d(l, lid0, live, &mut (*x0), x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = i9171fdd4555ea32a(l, lid0, t0, &mut (*x0), x3);
		let t4 = splat(x2);
		let t5 = ceq_r(t3, t4);
		let t6 = t0 & t5;
		{
			res = bsl_r(t6, x3, res);
			live = live & !t6;
		}
		let t7 = t0 & live;
		x3 = i6626f76e0bd068db(l, lid0, t7, &mut (*x0), x1, x3);
		t0 = t0 & live;
	}
	if any(&live) {
		let t8 = splat(4294967295u32);
		res = bsl_r(live, t8, res);
		live = live & !live;
	}
	res
}

/// `state_get`.
#[inline]
pub(super) unsafe fn ic31f41345bca9bca(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = ib18d3d1961d02e55(l, lid0, live, x0, x1, x2);
	let t1 = ief9a5e5d927dcf60(l, lid0, live, x0, t0);
	res = ic59baf870502368d(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `chunks_hold`.
pub(super) unsafe fn ic32376666e416898(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<4> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z4;
	x2 = R(core::array::from_fn(|r| vshlq_u32(x0[r], vdupq_n_s32(-2))));
	let t0: R<2> = lo(x2);
	let t1 = shlv64(splat64(1u64), t0);
	let t2 = t1 - splat64(1u64);
	let t3: R<2> = lo(x1);
	let t4 = shlv64(t2, t3);
	let t5: R<2> = R(core::array::from_fn(|r| vandq_u32(x0[r], vdupq_n_u32(3u32))));
	let t6 = i7854d5b16008f027(l, lid0, live, x0, x1);
	let t7: R<2> = lo(t5);
	let t8 = cat_w(t7, Z2) * t6;
	res = t4 + t8;
	return res;
}

/// `runs_diff`.
pub(super) unsafe fn ic32ca02fe5bc3792(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(600u64);
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3 = t2 * x1;
	let t4: R<2> = lo(t3);
	let t5 = t1 + cat_w(t4, Z2);
	let t6 = x0 + t5;
	sta_u32(t6, live, x2);
	iae650d0a29f9a758(l, lid0, live, x0, x1, x2);
}

/// `k0_pass_stmts_items_inner`.
pub(super) unsafe fn ic344c96c43184736(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i3f48f4da672f8c3e(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i3f48f4da672f8c3e(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `consolidate_place_inner`.
pub(super) unsafe fn ic37970a260aa20de(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = i2d77f76d95ae4c9c(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = iota(0u32);
	let t18 = ld_u32((t15.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t17, 40);
	let t19 = if7a3e79a2d9d955d(l, lid0, splat(u32::MAX), t16, t18);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if6037d28a7b5ddb8(l, lid0, t15.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, x17, x13, x9, x10, arg8);
}

/// `merge_stats_items_inner`.
pub(super) unsafe fn ic3ce49c2f410a7cb(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = icf7a8ce4d678920f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = icf7a8ce4d678920f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `consolidate_rowsout_inner`.
pub(super) unsafe fn ic4c8e805aa05b5f7(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t26 = i64061235876550ca(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t27 = clt_r(t0, t26);
		let t28 = live & t27;
		if any(&t28) {
			i8efa5b8e40936362(l, lid0, t28, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
			i05cd9760c306b69e(l, lid0, t28, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
		}
		let t29 = i47b8dec055706346(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t30 = ix_on(live, t13);
		let t31 = ld_u32((t29.as_ptr() as *const u8) as *const u8, t30, 208);
		let t32 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t33 = t31 * t32;
		let t34 = clt_r(t0, t33);
		let t35 = live & t34;
		if any(&t35) {
			let t36 = i6111554c931ebeae(l, lid0, t35, t11.as_ptr() as *const u8, 0u32, x13);
			let t37 = bits(&t35);
			if t37.count_ones() <= 2 {
				let mut t38 = t37;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39: *const u8 = ((t25.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t40: *const u8 = ((t36.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(224));
					i41837772ac6e694c(l, lid0, x13, t39, t40, x10.wrapping_add(j as u32));
				}
			} else {
				i76f6e38d91dde4b6(l, lid0, t35, x13, t25.as_ptr() as *const u8, 0u32, t36.as_ptr() as *const u8, 0u32, x10);
			}
		}
		let t41 = ix_on(live, t13);
		let t42 = ld_u64((t11.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t41, 40);
		let t43 = ie97465fd132fcc5e(l, lid0, live, t42);
		let t44 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t45 = id6a5a87afdb46d2f(l, lid0, live, t44);
		let t46 = t43 * t45;
		let t47 = clt_r(t0, t46);
		let t48 = live & t47;
		if any(&t48) {
			let t49 = i6111554c931ebeae(l, lid0, t48, t11.as_ptr() as *const u8, 0u32, x13);
			let t50 = bits(&t48);
			if t50.count_ones() <= 2 {
				let mut t51 = t50;
				while t51 != 0 {
					let j = t51.trailing_zeros() as usize;
					t51 &= t51 - 1;
					let t52: *const u8 = ((t11.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t53: *const u8 = ((t49.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(224));
					i04d92cb77c2a71f5(l, lid0, t52, x13, t53, x10.wrapping_add(j as u32));
				}
			} else {
				id23bcf1002ff60cc(l, lid0, t48, t11.as_ptr() as *const u8, 0u32, x13, t49.as_ptr() as *const u8, 0u32, x10);
			}
		}
	}
}

/// `ord_a1`.
pub(super) unsafe fn ic4e8741f44147df2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(108usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(132usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(120usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i81a1ec6efbb41758(l, lid0, live, a0);
	let t1: u32;
	if (((t0).checked_rem(2u32).unwrap_or(0)) == (0u32)) {
		t1 = a1;
	} else {
		t1 = a2;
	}
	res = t1;
	return res;
}

/// `ic_words`.
#[inline]
pub(super) unsafe fn ic5274842bcb4f6c2(l: &Launch, lid0: u32, k: R<2>, x0: u64, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = x0.wrapping_mul(x1 as u64).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
	return res;
}

/// `layer_get`.
pub(super) unsafe fn ic59baf870502368d(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t1, 80);
	i44c231b308580042(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t3, 80);
	let t5 = tst_r(t4, t4);
	let t6 = live & t5;
	if any(&t6) {
		let t7 = ix_on(t6, t0);
		let t8 = ld_u64(x0b as *const u8, t7, 80);
		let t9 = ix_on(t6, t0);
		let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 80);
		let t11 = x1 - t10;
		let t12: R<4>;
		let t13 = bits(&t6);
		if t13.count_ones() <= 2 {
			let t14 = words4(t8);
			let t15 = words2(t11);
			let t16 = words2(x2);
			let mut t17 = [0u32; 16];
			let mut t18 = t13;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], t16[j]);
				let t20: u64 = t19 as u64;
				t17[j] = t20 as u32;
				t17[8 + j] = (t20 >> 32) as u32;
			}
			t12 = regs4(t17);
		} else {
			t12 = i1c5ec8f209decd30(l, lid0, t6, t8, t11, x2);
		}
		res = bsl_w(t6, t12, res);
		live = live & !t6;
	}
	if any(&live) {
		let t21 = ix_on(live, t0);
		let t22 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t21, 80);
		let t23 = eq64(t22, splat64(0u64));
		let t24 = live & t23;
		if any(&t24) {
			let t25 = ix_on(t24, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 80);
			let t27: R<4>;
			let t28 = bits(&t24);
			if t28.count_ones() <= 2 {
				let t29 = words4(t26);
				let t30 = words2(x1);
				let t31 = words2(x2);
				let mut t32 = [0u32; 16];
				let mut t33 = t28;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j], t31[j]);
					t32[j] = vgetq_lane_u32::<0>(t34[0]);
					t32[8 + j] = vgetq_lane_u32::<0>(t34[2]);
				}
				t27 = regs4(t32);
			} else {
				t27 = iafb2cfadabd7f763(l, lid0, t24, t26, x1, x2);
			}
			res = bsl_w(t24, t27, res);
			live = live & !t24;
		}
		if any(&live) {
			let t35 = ix_on(live, t0);
			let t36 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t35, 80);
			let t37 = splat(2u32);
			let t38 = ceq_r(t36, t37);
			let mut t39 = Z4;
			let t40 = live & t38;
			let t41 = live & !t38;
			if any(&t40) {
				let t42 = ix_on(t40, t0);
				let t43 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t42, 80);
				let t44 = ix_on(t40, t0);
				let t45 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t44, 80);
				let t46 = x1 - t45;
				let t47: R<4>;
				let t48 = bits(&t40);
				if t48.count_ones() <= 2 {
					let t49 = words4(t43);
					let t50 = words2(t46);
					let t51 = words2(x2);
					let mut t52 = [0u32; 16];
					let mut t53 = t48;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = ifd4caa56b51b686f(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j]);
						let t55: u64 = t54 as u64;
						t52[j] = t55 as u32;
						t52[8 + j] = (t55 >> 32) as u32;
					}
					t47 = regs4(t52);
				} else {
					t47 = i4f31b190a959fbb2(l, lid0, t40, t43, t46, x2);
				}
				t39 = bsl_w(t40, t47, t39);
			}
			if any(&t41) {
				let t56 = ix_on(t41, t0);
				let t57 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t56, 80);
				let t58 = ix_on(t41, t0);
				let t59 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t58, 80);
				let t60 = x1 - t59;
				let t61: R<4>;
				let t62 = bits(&t41);
				if t62.count_ones() <= 2 {
					let t63 = words4(t57);
					let t64 = words2(t60);
					let t65 = words2(x2);
					let mut t66 = [0u32; 16];
					let mut t67 = t62;
					while t67 != 0 {
						let j = t67.trailing_zeros() as usize;
						t67 &= t67 - 1;
						let t68 = i725d74c5282a2592(l, lid0, splat(u32::MAX), ((t63[8 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], t65[j]);
						let t69: u64 = t68 as u64;
						t66[j] = t69 as u32;
						t66[8 + j] = (t69 >> 32) as u32;
					}
					t61 = regs4(t66);
				} else {
					t61 = i9950b5e15d73cffb(l, lid0, t41, t57, t60, x2);
				}
				t39 = bsl_w(t41, t61, t39);
			}
			res = bsl_w(live, t39, res);
			live = live & !live;
		}
	}
	res
}

/// `probe_of`.
pub(super) unsafe fn ic5b65a76b9557705(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: u32, x3: R<4>) -> [[u8; 176]; 8] {
	let mut x4 = [[0u8; 176]; 8];
	let mut live = k;
	let mut res: [[u8; 176]; 8] = [[0u8; 176]; 8];
	if !any(&live) { return res; }
	let t0 = i23f5c01ec6319e9a(l, lid0, live, arg0, x1);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(t0.as_ptr(), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176)) as *mut u8, 176); } }
	let t2 = splat(1u32);
	let t3 = iota(0u32);
	let t4 = words2(t3);
	stj_u32(live, t2, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(124u64 as usize) as *mut u8).add(t4[j] as usize * 176));
	let t5 = splat64(x2 as u64);
	let t6 = words2(t3);
	stj_u64(live, t5, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t6[j] as usize * 176));
	let t7 = words2(t3);
	stj_u64(live, x3, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t7[j] as usize * 176));
	for j in 0..8 { { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176)) as *const [u8; 176]).read_unaligned(); } }
	return res;
}

/// `rr_extra`.
#[inline]
pub(super) unsafe fn ic5c78929f8acc955(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ied776bcf0e71166d(l, lid0, live, x0, x1);
	let t1 = splat(2147483648u32);
	let t2 = t0 & t1;
	let t3 = Z2;
	res = cne_r(t2, t3);
	return res;
}

/// `cache_index_one`.
pub(super) unsafe fn ic5d8ae5b97cc6aea(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut x5: [R<2>; 4] = [Z2; 4];
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x2 = if6cfa2182ee8fe25(l, lid0, live, x0);
	x3 = ia472937c579aa773(l, lid0, live, x0);
	x4 = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t0 = i94d9672ba2518313(l, lid0, live, x0, x1, x6);
		let t1 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t2 = splat(t0);
		x5[t1] = bsl_r(live, t2, x5[t1]);
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t4 = splat((x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned());
	let t5 = i7c18cd262a36a9ac(l, lid0, live, t4, x4, &mut x5);
	let t6 = splat(x2.wrapping_sub(1u32));
	x7 = t5 & t6;
	let mut t7 = live;
	loop {
		let t8 = bits(&t7);
		if t8.count_ones() <= 2 {
			let mut t9 = t8;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = words2(x7);
				let mut x7_j: u32 = t10[j];
				loop {
					if !((x0.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x7_j)) as u64) as usize) as *const u32).read_unaligned() != 0u32) { break; }
					x7_j = x7_j.wrapping_add(1u32) & x2.wrapping_sub(1u32);
				}
				let mut t11 = words2(x7);
				t11[j] = x7_j as u32;
				x7 = regs2(t11);
			}
			break;
		}
		let t12 = splat(4u32);
		let t13 = t12 * x7;
		let t14 = splat(x3);
		let t15 = t14 + t13;
		let t16 = ix_on(t7, t15);
		let t17 = ld_u32(x0 as *const u8, t16, 1);
		let t18 = Z2;
		let t19 = cne_r(t17, t18);
		t7 = t7 & t19;
		if !any(&t7) { break; }
		let t20 = splat(1u32);
		let t21 = x7 + t20;
		let t22 = splat(x2.wrapping_sub(1u32));
		let t23 = t21 & t22;
		x7 = bsl_r(t7, t23, x7);
	}
	let t24 = splat(4u32);
	let t25 = t24 * x7;
	let t26 = splat(x3);
	let t27 = t26 + t25;
	let t28 = splat(x1);
	let t29 = words2(t27);
	stj_u32(live, t28, |j| (x0 as *mut u8).add(t29[j] as usize * 1));
	(x0.wrapping_add(368usize) as *mut u64).write_unaligned((x0.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(1u64));
}

/// `sk_vput`.
pub(super) unsafe fn ic5de1b2bef998174(l: &Launch, lid0: u32, x0: *const u8, mut x1: u32, mut x2: u64) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	loop {
		if !(x2 >= 128u64) { break; }
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
		(x0.wrapping_add((t0 as u64) as usize) as *mut u8).write_unaligned((x2 | 128u64) as u8);
		x2 = x2.wrapping_shr(7u64 as u32);
	}
	let t1 = x1;
	x1 = x1.wrapping_add(1u32);
	(x0.wrapping_add((t1 as u64) as usize) as *mut u8).write_unaligned(x2 as u8);
	res = x1;
	return res;
}

/// `clif_f16_ld`.
#[inline]
pub(super) unsafe fn ic65a01c882b55ec6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>, x4: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = ic854225e04112459(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `delta_sort_to`.
pub(super) unsafe fn ic69443f126937187(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if (((x0.wrapping_add((((x1).wrapping_add(4u32)) as u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
		t0 = x2;
	} else {
		t0 = x3;
	}
	res = t0;
	return res;
}

/// `rr_nodes`.
#[inline]
pub(super) unsafe fn ic6c76029baab2bd9(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (x0.wrapping_add(32usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `ix_place`.
pub(super) unsafe fn ic70191cbe3147f15(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: R<2>, x4: u32, x5: u32) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z2; 9];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = x4.wrapping_mul(16u32);
	let t0 = iota(x5);
	let t1 = splat(x6);
	let mut t2x = [0u32; 8];
	let mut t2y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t2x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t2y.as_mut_ptr().add(4 * r), t1[r]); }
	for j in 0..8 { t2x[j] = (t2x[j] as u32).checked_div(t2y[j] as u32).unwrap_or(0) as u32; }
	let t3: R<2> = R([vld1q_u32(t2x.as_ptr().add(0)), vld1q_u32(t2x.as_ptr().add(4))]);
	let t4 = splat(x6);
	x7 = t3 * t4;
	let t5 = splat(x4);
	let mut t6x = [0u32; 8];
	let mut t6y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t6x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t6y.as_mut_ptr().add(4 * r), t5[r]); }
	for j in 0..8 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	let t7: R<2> = R([vld1q_u32(t6x.as_ptr().add(0)), vld1q_u32(t6x.as_ptr().add(4))]);
	let t8 = splat(x4);
	x8 = t7 * t8;
	let t9: R<2>;
	if (4u32) == 4u32 && ((x5.wrapping_mul(4u32).wrapping_add(x2)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t10 = (x1 as *const u8).add((x5.wrapping_mul(4u32).wrapping_add(x2) as usize) * 1);
		t9 = R(core::array::from_fn(|r| vld1q_u32((t10 as *const u32).add(4 * r))));
	} else {
		let mut t11 = Z2;
		if ((x5.wrapping_mul(4u32).wrapping_add(x2)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t12 = (x1 as *const u8).add((x5.wrapping_mul(4u32).wrapping_add(x2) as usize) * 1);
			let t13 = (4u32 as usize) * 1;
			t11 = ldj_u32(|j| t12.add(j * t13) as *const u8);
		} else {
			let t14: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32).wrapping_add(x2)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t15 = ix_on(live, t14);
			t11 = ld_u32(x1 as *const u8, t15, 1);
		}
		t9 = t11;
	}
	x9 = t9;
	let t16 = t0 - x8;
	x10 = x7 + t16;
	let t17 = x3 - x7;
	let t18 = splat(x6);
	let t19 = clt_r(t17, t18);
	let mut t20 = Z2;
	let t21 = live & t19;
	let t22 = live & !t19;
	{
		t20 = bsl_r(t21, x3, t20);
	}
	{
		let t23 = splat(x6);
		let t24 = x7 + t23;
		t20 = bsl_r(t22, t24, t20);
	}
	x11 = t20;
	x12 = x7;
	let mut t25 = live;
	loop {
		let t26 = clt_r(x12, x11);
		t25 = t25 & t26;
		if !any(&t25) { break; }
		let mut t27 = Z2;
		let t28 = ceq_r(x12, x8);
		let t29 = t25 & t28;
		if any(&t29) {
			t27 = t27 | t29;
		}
		let t30: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t25[r], live[r]), t27[r])));
		if any(&t30) {
			x13 = x12;
			let t31 = x11 - x12;
			let t32 = splat(x4);
			let t33 = clt_r(t31, t32);
			let mut t34 = Z2;
			let t35 = t30 & t33;
			let t36 = t30 & !t33;
			{
				t34 = bsl_r(t35, x11, t34);
			}
			{
				let t37 = splat(x4);
				let t38 = x12 + t37;
				t34 = bsl_r(t36, t38, t34);
			}
			x14 = t34;
			let mut t39 = t30;
			loop {
				let t40 = clt_r(x13, x14);
				t39 = t39 & t40;
				if !any(&t39) { break; }
				let t41 = x13 + x14;
				x15 = R(core::array::from_fn(|r| vshlq_u32(t41[r], vdupq_n_s32(-1))));
				let t42 = splat(4u32);
				let t43 = t42 * x15;
				let t44 = splat(x2);
				let t45 = t44 + t43;
				let t46 = ix_on(t39, t45);
				let t47 = ld_u32(x1 as *const u8, t46, 1);
				let t48: R<2>;
				let t49 = bits(&t39);
				if t49.count_ones() <= 2 {
					let t50 = words2(t47);
					let t51 = words2(x9);
					let mut t52 = [0u32; 8];
					let mut t53 = t49;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = i7019710e9b28a3eb(l, lid0, splat(u32::MAX), x0, t50[j], t51[j]);
						t52[j] = vgetq_lane_u32::<0>(t54[0]);
					}
					t48 = regs2(t52);
				} else {
					t48 = i11bbe39578065538(l, lid0, t39, x0, t47, x9);
				}
				let t55 = t39 & t48;
				{
					let t56 = splat(1u32);
					let t57 = x15 + t56;
					x13 = bsl_r(t55, t57, x13);
				}
				let t58 = t39 & !t48;
				{
					x14 = bsl_r(t58, x15, x14);
				}
			}
			let t59 = x13 - x12;
			let t60 = x10 + t59;
			x10 = bsl_r(t30, t60, x10);
		}
		let t61 = t25 & live;
		let t62 = splat(x4);
		let t63 = x12 + t62;
		x12 = bsl_r(t61, t63, x12);
	}
	res = x10;
	return res;
}

/// `parts_get`.
#[inline]
pub(super) unsafe fn ic7474d6b40a5db1b(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> i64 {
	let mut live = splat(u32::MAX);
	let mut res: i64 = 0;
	res = (x0.wrapping_add((336u32.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *const i64).read_unaligned();
	return res;
}

/// `layer_entry`.
#[inline]
pub(super) unsafe fn ic74a0ba20f882411(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> *const u8 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	let t0 = ie0ed307f4b175115(l, lid0, live, a0, 112u32, 8u32);
	res = a0.wrapping_add((t0 as u64) as usize).wrapping_add((x1.wrapping_mul(120u32) as u64) as usize);
	return res;
}

/// `merge_count_items_inner`.
pub(super) unsafe fn ic7667dcf21a72d53(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i1480b0723c931e8a(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i1480b0723c931e8a(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `delta_sort_from`.
pub(super) unsafe fn ic7aab19cdb1ec431(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(x1.wrapping_add(4u32) as u64);
	let t1 = lda_u32(t0, live);
	let t2 = Z2;
	let t3 = cne_r(t1, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		t4 = bsl_r(t5, x3, t4);
	}
	{
		t4 = bsl_r(t6, x2, t4);
	}
	res = t4;
	return res;
}

/// `text_same`.
pub(super) unsafe fn ic8393712a0f7cce7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> bool {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: i32 = 0;
	let mut x5: i32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = i1f71eeb1ac36348e(l, lid0, live, x0);
	let t1 = i1f71eeb1ac36348e(l, lid0, live, x1);
	't2: loop {
		if !true { break; }
		x4 = i230608452341d22c(l, lid0, live, t0.as_ptr());
		x5 = i230608452341d22c(l, lid0, live, t1.as_ptr());
		if ((x4) != (x5)) {
			res = 0i32 != 0;
			return res;
		}
		if ((x4) < (0i32)) {
			res = x4 == (-1i32);
			return res;
		}
	}
	res
}

/// `consolidate_xpasses_items_inner`.
pub(super) unsafe fn ic83be33ec62f07be(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ie1b5945845b9c283(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie1b5945845b9c283(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `rr_number`.
pub(super) unsafe fn ic84b9b29cf2d7e19(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>, x2: &mut R<4>) -> R<2> {
	let [mut x4, mut x5, mut x8, mut x3_8, mut x3_12] = [Z2; 5];
	let [mut x6, mut x7, mut x3_0] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i26389103b56b3f6b(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(44u32);
	let t2 = cne_r(t0, t1);
	let t3 = live & t2;
	{
		let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = i5d43f91b8a0c5eca(l, lid0, live, &mut (*x0), x1);
		let t6 = iota(0u32);
		let t7 = ix_on(live, t6);
		x3_0 = ld_u64((t5.as_ptr() as *const u8) as *const u8, t7, 24);
		let t8 = addrs_w(x3_0, live);
		let t9 = ix_on(live, t6);
		x3_8 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 24);
		let t10 = ix_on(live, t6);
		x3_12 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(12) as *const u8, t10, 24);
		x4 = x3_8;
		let t11 = clt_r(x4, x3_12);
		let t12: R<2> = lo(x4);
		let t13 = x3_0 + cat_w(t12, Z2);
		let t14 = lda_u8(t13, live);
		let t15 = splat(45i32 as u32);
		let t16 = ceq_r(t14, t15);
		x5 = t11 & t16;
		let t17 = clt_r(x4, x3_12);
		let t18: R<2> = lo(x4);
		let t19 = x3_0 + cat_w(t18, Z2);
		let t20 = lda_u8(t19, live);
		let t21 = ceq_r(t20, t15);
		let t22: R<2> = lo(x4);
		let t23 = x3_0 + cat_w(t22, Z2);
		let t24 = lda_u8(t23, live);
		let t25 = splat(43i32 as u32);
		let t26 = ceq_r(t24, t25);
		let t27 = t21 | t26;
		let t28 = t17 & t27;
		let t29 = live & t28;
		{
			let t30 = x4;
			x4 = x4 - t29;
		}
		let t31 = ceq_r(x4, x3_12);
		let t32 = live & t31;
		{
			let t33 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t32, t33, res);
			live = live & !t32;
		}
		if any(&live) {
			x6 = splat64(0u64);
			let mut t34 = Z4;
			let t35 = live & x5;
			let t36 = live & !x5;
			{
				let t37 = splat64(9223372036854775808u64);
				t34 = bsl_w(t35, t37, t34);
			}
			{
				let t38 = splat64(9223372036854775807u64);
				t34 = bsl_w(t36, t38, t34);
			}
			x7 = t34;
			let mut t39 = live;
			loop {
				let t40 = clt_r(x4, x3_12);
				t39 = t39 & t40;
				if !any(&t39) { break; }
				let t41: R<2> = lo(x4);
				let t42 = x3_0 + cat_w(t41, Z2);
				let t43 = lda_u8(t42, t39);
				let t44 = splat(48u32);
				x8 = t43 - t44;
				let t45 = splat(9u32);
				let t46 = cgt_r(x8, t45);
				let t47: R<2> = lo(x8);
				let t48 = x7 - cat_w(t47, Z2);
				let t49 = splat(10u32);
				let (mut t50xl, mut t50xh, mut t50yl, mut t50yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
				vst1q_u32(t50xl.as_mut_ptr().add(0), t48[0]); vst1q_u32(t50xh.as_mut_ptr().add(0), t48[2]); vst1q_u32(t50yl.as_mut_ptr().add(0), t49[0]); vst1q_u32(t50yh.as_mut_ptr().add(0), Z);
				vst1q_u32(t50xl.as_mut_ptr().add(4), t48[1]); vst1q_u32(t50xh.as_mut_ptr().add(4), t48[3]); vst1q_u32(t50yl.as_mut_ptr().add(4), t49[1]); vst1q_u32(t50yh.as_mut_ptr().add(4), Z);
				for j in 0..8 { let q = (((t50xh[j] as u64) << 32 | t50xl[j] as u64) as u64).checked_div(((t50yh[j] as u64) << 32 | t50yl[j] as u64) as u64).unwrap_or(0) as u64; t50xl[j] = q as u32; t50xh[j] = (q >> 32) as u32; }
				let t51: R<2> = R([vld1q_u32(t50xl.as_ptr().add(0)), vld1q_u32(t50xl.as_ptr().add(4))]);
				let t52: R<2> = R([vld1q_u32(t50xh.as_ptr().add(0)), vld1q_u32(t50xh.as_ptr().add(4))]);
				let t53 = cat_w(t51, t52);
				let t54 = lt64(t53, x6);
				let t55 = t46 | t54;
				let t56 = t39 & t55;
				{
					let t57 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t56, t57, res);
					live = live & !t56;
				}
				let t58 = t39 & live;
				if any(&t58) {
					let t59 = x6 * splat64(10u64);
					let t60: R<2> = lo(x8);
					let t61 = t59 + cat_w(t60, Z2);
					x6 = bsl_w(t58, t61, x6);
				}
				let t62 = t39 & live;
				let t63 = splat(1u32);
				let t64 = x4 + t63;
				let t65 = x4;
				x4 = t64;
				t39 = t39 & live;
			}
			if any(&live) {
				let mut t66 = Z4;
				let t67 = live & x5;
				let t68 = live & !x5;
				{
					let t69 = splat64(0u64) - x6;
					t66 = bsl_w(t67, t69, t66);
				}
				{
					t66 = bsl_w(t68, x6, t66);
				}
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0] = bsl_w(live, t66, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0]);
				let t70 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t70, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `clif_t_ld`.
pub(super) unsafe fn ic854225e04112459(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: u32) -> R<4> {
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z4;
	let t0: R<2> = lo(x1);
	let t1: R<2> = lo(x2);
	let t2 = cat_w(t0, Z2) + cat_w(t1, Z2);
	x4 = i392b7a25dfa273b1(l, lid0, live, x0, t2, x3);
	let t3: R<4>;
	if ((x3) >= (8u32)) {
		t3 = x4;
	} else {
		let t4 = i344bf3fe82f86c8c(l, lid0, live, 8u32.wrapping_mul(x3));
		t3 = x4 & splat64(t4);
	}
	res = t3;
	return res;
}

/// `src_get`.
pub(super) unsafe fn ic855b66f2442ba49(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 40);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = live & t3;
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 40);
		let t7: R<4>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = words4(t6);
			let t10 = words2(x1);
			let t11 = words2(x2);
			let mut t12 = [0u32; 16];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t7 = regs4(t12);
		} else {
			t7 = i1c5ec8f209decd30(l, lid0, t4, t6, x1, x2);
		}
		res = bsl_w(t4, t7, res);
		live = live & !t4;
	}
	if any(&live) {
		let t16 = i936d551614ac20db(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z4;
		let t18 = live & x4;
		let t19 = live & !x4;
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 40);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t22, 40);
			let t24 = i45243cba92d5a8ce(l, lid0, t18, t21, t23, x3, x2);
			t17 = bsl_w(t18, t24, t17);
		}
		if any(&t19) {
			let t25 = ic59baf870502368d(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = bsl_w(t19, t25, t17);
		}
		res = bsl_w(live, t17, res);
		live = live & !live;
	}
	res
}

/// `merge_places_items_n`.
pub(super) unsafe fn ic880803c1ebe343b(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i967e50dd4d3dab34(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i9aad7ab56b3e501b(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i09079509f58307b1(l, lid0, live, t2.as_ptr());
		let t6 = i7175223e6453d0d0(l, lid0, live, t0.as_ptr());
		let t7 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t8 = i77d0fa05e70b412e(l, lid0, live, t5, (t6.as_ptr() as *const u32).read_unaligned().wrapping_mul(t7));
		let t9 = i7175223e6453d0d0(l, lid0, live, t0.as_ptr());
		let t10 = i3acdd0c90f19215f(l, lid0, live, t0.as_ptr(), x8);
		let t11: u32 = (t9.as_ptr() as *const u32).read_unaligned().wrapping_mul((t10.as_ptr().wrapping_add(220usize) as *const u32).read_unaligned().wrapping_add(1u32));
		let t12 = i77d0fa05e70b412e(l, lid0, live, t8, t11);
		let t13 = ie887d30dd9d84611(l, lid0, live, (t0.as_ptr().wrapping_add(16usize) as *const *const u8).read_unaligned());
		let t14 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		t4 = i77d0fa05e70b412e(l, lid0, live, t12, t13.wrapping_mul(t14));
	}
	res = t4;
	return res;
}

/// `clif_bloom_mask`.
pub(super) unsafe fn ic8a967ae038bc584(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<4>) -> R<4> {
	let mut x5: u64 = 0;
	let mut x8: u64 = 0;
	let mut x13: u64 = 0;
	let mut x18: u64 = 0;
	let mut x23: u64 = 0;
	let mut x28: u64 = 0;
	let [mut x3, mut x6, mut x7, mut x11, mut x12, mut x16, mut x17, mut x21, mut x22, mut x26, mut x27] = [Z2; 11];
	let [mut x4, mut x9, mut x10, mut x14, mut x15, mut x19, mut x20, mut x24, mut x25, mut x29, mut x30] = [Z4; 11];
	let mut live = k;
	let mut res = Z4;
	x3 = Z2;
	x4 = splat64(0u64);
	x3 = x1;
	x4 = x2;
	x5 = 0u64;
	let t0 = shr64(x4, 0u64 as u32);
	x6 = lo(t0);
	let t1 = splat(63u32);
	x7 = x6 & t1;
	x8 = 1u64;
	let t2 = x7 & t1;
	let t3: R<2> = lo(t2);
	x9 = shlv64(splat64(x8), t3);
	x10 = splat64(x5) | x9;
	let t4 = shr64(x4, 6u64 as u32);
	x11 = lo(t4);
	x12 = x11 & t1;
	x13 = 1u64;
	let t5 = x12 & t1;
	let t6: R<2> = lo(t5);
	x14 = shlv64(splat64(x13), t6);
	x15 = x10 | x14;
	let t7 = shr64(x4, 12u64 as u32);
	x16 = lo(t7);
	x17 = x16 & t1;
	x18 = 1u64;
	let t8 = x17 & t1;
	let t9: R<2> = lo(t8);
	x19 = shlv64(splat64(x18), t9);
	x20 = x15 | x19;
	let t10 = shr64(x4, 18u64 as u32);
	x21 = lo(t10);
	x22 = x21 & t1;
	x23 = 1u64;
	let t11 = x22 & t1;
	let t12: R<2> = lo(t11);
	x24 = shlv64(splat64(x23), t12);
	x25 = x20 | x24;
	let t13 = shr64(x4, 24u64 as u32);
	x26 = lo(t13);
	x27 = x26 & t1;
	x28 = 1u64;
	let t14 = x27 & t1;
	let t15: R<2> = lo(t14);
	x29 = shlv64(splat64(x28), t15);
	x30 = x25 | x29;
	res = x30;
	return res;
}

/// `shape_ix_kind`.
#[inline]
pub(super) unsafe fn ic8b6703c8ebe9a0a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((64u32.wrapping_add(x1.wrapping_mul(16u32)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `clif_col_get`.
#[inline(never)]
pub(super) unsafe fn ic8eea3aa1b823a87(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<4> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x10: u32 = 0;
	let mut x11: u64 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14: u32 = 0;
	let mut x15: u64 = 0;
	let mut x16: u64 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut x24: u64 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u64 = 0;
	let mut x28: u64 = 0;
	let mut x29: u64 = 0;
	let mut x30: u64 = 0;
	let mut x31: u64 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u64 = 0;
	let mut x42: u8 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x48: u32 = 0;
	let mut x49: u8 = 0;
	let mut x50: u8 = 0;
	let mut x51: u64 = 0;
	let mut x52: u8 = 0;
	let mut x53: u64 = 0;
	let mut x54: u64 = 0;
	let mut x55: u32 = 0;
	let mut x56: u32 = 0;
	let mut x57: u32 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let mut x60: u32 = 0;
	let mut x61: u8 = 0;
	let mut x62: u32 = 0;
	let mut x63: u32 = 0;
	let mut x64: u32 = 0;
	let mut x65: u32 = 0;
	let mut x66: u32 = 0;
	let mut x67: u32 = 0;
	let mut x68: u32 = 0;
	let mut x69: u8 = 0;
	let mut x70: u32 = 0;
	let mut x71: u32 = 0;
	let mut x72: u32 = 0;
	let mut x73: u32 = 0;
	let mut x74: u32 = 0;
	let mut x75: u32 = 0;
	let mut x76: u32 = 0;
	let mut x77: u32 = 0;
	let mut x78: u32 = 0;
	let mut x79: u32 = 0;
	let mut x80: u64 = 0;
	let mut x81: u64 = 0;
	let mut x82: u64 = 0;
	let mut x83: u64 = 0;
	let mut x84: u64 = 0;
	let mut x85: u64 = 0;
	let mut x86: u64 = 0;
	let mut x87: u64 = 0;
	let mut x88: u64 = 0;
	let [mut x9, mut x46, mut x47] = [Z4; 3];
	let mut live = splat(u32::MAX);
	let mut res = Z4;
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x7 = 0u32;
	x8 = 0u64;
	x9 = splat64(0u64);
	x10 = 0u32;
	x11 = 0u64;
	x12 = 0u32;
	x13 = 0u64;
	x14 = 0u32;
	x15 = 0u64;
	x16 = 0u64;
	x17 = 0u32;
	x18 = 0u32;
	x19 = 0u32;
	x20 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x21 = x5;
	x22 = x6 as u64;
	x23 = x22.wrapping_shr(((x21 & 63u32) as u64) as u32);
	x24 = x23.wrapping_add(1u64);
	x25 = i99da79998611ed9f(l, lid0, splat(u32::MAX), x24);
	x26 = 63u32.wrapping_sub(x25);
	x27 = 1u64;
	x28 = x27.wrapping_shl(((x26 & 63u32) as u64) as u32);
	x29 = x28.wrapping_add(18446744073709551615u64);
	x30 = x29.wrapping_shl(((x21 & 63u32) as u64) as u32);
	x31 = x22.wrapping_sub(x30);
	x32 = x21.wrapping_add(x26);
	x33 = x32.wrapping_add(18446744073709551614u64 as u32);
	x34 = x31.wrapping_shr(((x33 & 63u32) as u64) as u32) as u32;
	let t0: u32;
	if ((2u32) < (32u32)) {
		t0 = x26.wrapping_shl(2u32 as u32);
	} else {
		t0 = 0u32;
	}
	x35 = t0;
	x36 = x35.wrapping_add(x34);
	let t1: u32;
	if ((((x33) & (63u32))) < (32u32)) {
		t1 = (x27 as u32).wrapping_shl((x33 & 31u32) as u32);
	} else {
		t1 = 0u32;
	}
	x37 = t1;
	x38 = x37.wrapping_add(18446744073709551615u64 as u32);
	x7 = (x31 as u32) & x38;
	let t2: u32;
	if ((3u32) < (32u32)) {
		t2 = x36.wrapping_shl(3u32 as u32);
	} else {
		t2 = 0u32;
	}
	x39 = t2;
	x40 = x4.wrapping_add(x39);
	x8 = (x0.wrapping_add((x40.wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
	x41 = x8 & 1u64;
	x42 = (x41 != 0u64) as u8;
	if ((((x42) as i32)) != (0i32)) {
		x43 = (x8 as u32) & (18446744073709551614u64 as u32);
		x44 = x4.wrapping_add(x43);
		x45 = x7;
		let t3: R<4>;
		let t4 = bits(&live);
		let mut t5 = [0u32; 16];
		let mut t6 = t4;
		while t6 != 0 {
			let j = t6.trailing_zeros() as usize;
			t6 &= t6 - 1;
			let t7 = i3743a8111a6dfa94(l, lid0, x0, x44, x45);
			let t8: u64 = t7;
			t5[j] = t8 as u32;
			t5[8 + j] = (t8 >> 32) as u32;
		}
		t3 = regs4(t5);
		x46 = t3;
		x47 = x46;
		x9 = x47;
	} else {
		x48 = (x0.wrapping_add((x4 as u64) as usize) as *const u32).read_unaligned();
		x10 = ief37e0268e2e6fe0(l, lid0, splat(u32::MAX), x0, x4, x5, x6);
		x49 = (x48 == 4u32) as u8;
		if ((((x49) as i32)) != (0i32)) {
			x12 = (x0.wrapping_add((x10 as u64) as usize) as *const u32).read_unaligned();
			x13 = x12 as u64;
			x14 = (x0.wrapping_add((x4.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			x50 = (x14 == 0u32) as u8;
			if ((((x50) as i32)) != (0i32)) {
				x51 = x13;
				x15 = x51;
			} else {
				x52 = (x14 == (18446744071562067968u64 as u32)) as u8;
				if ((((x52) as i32)) != (0i32)) {
					x53 = ((x12 as i32) as i64) as u64;
					x54 = x53;
					x16 = x54;
				} else {
					x55 = (x14 as i32) as u32;
					let t9: u32;
					if ((3u32) < (32u32)) {
						t9 = x55.wrapping_shl(3u32 as u32);
					} else {
						t9 = 0u32;
					}
					x56 = t9;
					x17 = x4.wrapping_add(x56);
					x57 = (x0.wrapping_add((x17 as u64) as usize) as *const u32).read_unaligned();
					x58 = 0u32;
					x59 = x58;
					x60 = x57;
					x18 = x59;
					x19 = x60;
					't10: loop {
						if !(1i32 != 0) { break; }
						't11: {
							x61 = (x18 < x19) as u8;
							if ((((x61) as i32)) != (0i32)) {
								x62 = x19.wrapping_sub(x18);
								x63 = x62.wrapping_shr(1u32 as u32);
								x64 = x18.wrapping_add(x63);
								x65 = x64;
								let t12: u32;
								if ((3u32) < (32u32)) {
									t12 = x65.wrapping_shl(3u32 as u32);
								} else {
									t12 = 0u32;
								}
								x66 = t12;
								x67 = x17.wrapping_add(x66);
								x68 = (x0.wrapping_add((x67.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
								x69 = (x68 <= x6) as u8;
								x70 = x64.wrapping_add(1u32);
								let t13: u32;
								if ((((x69) as i32)) != (0i32)) {
									t13 = x70;
								} else {
									t13 = x18;
								}
								x71 = t13;
								let t14: u32;
								if ((((x69) as i32)) != (0i32)) {
									t14 = x19;
								} else {
									t14 = x64;
								}
								x72 = t14;
								x73 = x71;
								x74 = x72;
								x18 = x73;
								x19 = x74;
								break 't11;
							} else {
								x75 = x18;
								x20 = x75;
								break 't10;
							}
						}
					}
					x76 = x20;
					let t15: u32;
					if ((3u32) < (32u32)) {
						t15 = x76.wrapping_shl(3u32 as u32);
					} else {
						t15 = 0u32;
					}
					x77 = t15;
					x78 = x17.wrapping_add(x77);
					x79 = (x0.wrapping_add((x78.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
					x80 = x79 as u64;
					x81 = x80.wrapping_shl(32u64 as u32);
					x82 = x81 | x13;
					x83 = x82;
					x16 = x83;
				}
				x84 = x16;
				x15 = x84;
			}
			x85 = x15;
			x11 = x85;
		} else {
			x86 = (x0.wrapping_add((x10 as u64) as usize) as *const u64).read_unaligned();
			x87 = x86;
			x11 = x87;
		}
		x88 = x11;
		x9 = splat64(x88);
	}
	res = x9;
	return res;
}

/// `rr_tape_u32`.
#[inline]
pub(super) unsafe fn ic9055e7edbf5b0da(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u64) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(x1);
	res = lda_u32(t0, live);
	return res;
}

/// `one_level`.
pub(super) unsafe fn ic92eaf27f5ee78d0(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32) -> R<2> {
	let mut x9: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6, mut x8, mut x10, mut x12, mut x13] = [Z2; 8];
	let [mut x7, mut x11] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i44320737b8ba6a8a(l, lid0, live, x0b, x0i);
	let t1 = splat(1u32);
	x3 = t0 - t1;
	let t2 = iota(x1i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u64(x1b as *const u8, t3, 64);
	let t5 = ix_on(live, t2);
	let t6 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t5, 64);
	let t7: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
	let t8 = t6 + t7;
	let t9: R<2> = lo(t8);
	let t10 = t4 + cat_w(t9, Z2);
	x4 = lda_u32(t10, live);
	let t11 = iota(x2);
	x5 = t11;
	x6 = iota(x2.wrapping_add(1u32));
	let t12 = iota(x0i);
	let t13 = ix_on(live, t12);
	let t14 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 40);
	x7 = i7e57535812a06708(l, lid0, live, t14, x3);
	let mut t15 = live;
	loop {
		let t16 = Z2;
		let t17 = cgt_r(x5, t16);
		let t18 = t15 & t17;
		let mut t19: R<2> = t17;
		if any(&t18) {
			let t20 = ix_on(t18, t2);
			let t21 = ld_u64(x1b as *const u8, t20, 64);
			let t22 = ix_on(t18, t2);
			let t23 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t22, 64);
			let t24 = x5 - t1;
			let t25 = splat(4u32);
			let t26 = t25 * t24;
			let t27 = t23 + t26;
			let t28: R<2> = lo(t27);
			let t29 = t21 + cat_w(t28, Z2);
			let t30 = lda_u32(t29, t18);
			let t31 = i9bda6b1437f5c37b(l, lid0, t18, x0b, x0i, x7, x3, t30, x4);
			t19 = bsl_r(t18, t31, t19);
		}
		t15 = t15 & t19;
		if !any(&t15) { break; }
		let t32 = x5;
		x5 = x5 + t15;
	}
	let mut t33 = live;
	loop {
		let t34: R<2>;
		let t35 = bits(&t33);
		if t35.count_ones() <= 2 {
			let mut t36 = [0u32; 8];
			let mut t37 = t35;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = i09079509f58307b1(l, lid0, splat(u32::MAX), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(64)));
				t36[j] = t38;
			}
			t34 = regs2(t36);
		} else {
			t34 = i64061235876550ca(l, lid0, t33, x1b, x1i);
		}
		let t39 = clt_r(x6, t34);
		let t40 = t33 & t39;
		let mut t41: R<2> = t39;
		if any(&t40) {
			let t42 = ix_on(t40, t2);
			let t43 = ld_u64(x1b as *const u8, t42, 64);
			let t44 = ix_on(t40, t2);
			let t45 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t44, 64);
			let t46 = splat(4u32);
			let t47 = t46 * x6;
			let t48 = t45 + t47;
			let t49: R<2> = lo(t48);
			let t50 = t43 + cat_w(t49, Z2);
			let t51 = lda_u32(t50, t40);
			let t52 = i9bda6b1437f5c37b(l, lid0, t40, x0b, x0i, x7, x3, t51, x4);
			t41 = bsl_r(t40, t52, t41);
		}
		t33 = t33 & t41;
		if !any(&t33) { break; }
		let t53 = x6;
		x6 = x6 - t33;
	}
	x8 = x5;
	let mut t54 = live;
	loop {
		let t55 = clt_r(x8, x6);
		t54 = t54 & t55;
		if !any(&t54) { break; }
		let t56 = cne_r(x8, t11);
		let t57 = ix_on(t54, t2);
		let t58 = ld_u64(x1b as *const u8, t57, 64);
		let t59 = ix_on(t54, t2);
		let t60 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t59, 64);
		let t61 = splat(4u32);
		let t62 = t61 * x8;
		let t63 = t60 + t62;
		let t64: R<2> = lo(t63);
		let t65 = t58 + cat_w(t64, Z2);
		let t66 = lda_u32(t65, t54);
		let t67 = ceq_r(t66, t1);
		let t68 = t56 & t67;
		let t69 = t54 & t68;
		{
			let t70 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t69, t70, res);
			live = live & !t69;
		}
		let t71 = t54 & live;
		let t72 = x8 + t1;
		let t73 = x8;
		x8 = t72;
		t54 = t54 & live;
	}
	if any(&live) {
		let t74 = ix_on(live, t12);
		let t75 = ld_u64(x0b as *const u8, t74, 40);
		let t76 = ix_on(live, t12);
		let t77 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t76, 40);
		let t78 = ix_on(live, t12);
		let t79 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t78, 40);
		let t80 = i345c7b74c9c95677(l, lid0, live, t75, t77, t79, x4, x7, x3);
		x10 = i6f330c2111b60337(l, lid0, live, t80.as_ptr() as *const u8, 0u32);
		let mut t81 = live;
		loop {
			let t82 = splat(4294967295u32);
			let t83 = cne_r(x10, t82);
			t81 = t81 & t83;
			if !any(&t81) { break; }
			let t84 = ix_on(t81, t12);
			let t85 = ld_u64(x0b as *const u8, t84, 40);
			let t86 = ix_on(t81, t12);
			let t87 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t86, 40);
			x11 = i45243cba92d5a8ce(l, lid0, t81, t85, t87, x10, x3);
			x12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			x13 = x5;
			let mut t88 = t81;
			loop {
				let t89 = clt_r(x13, x6);
				let t90 = !x12;
				let t91 = t89 & t90;
				t88 = t88 & t91;
				if !any(&t88) { break; }
				let t92 = ix_on(t88, t2);
				let t93 = ld_u64(x1b as *const u8, t92, 64);
				let t94 = ix_on(t88, t2);
				let t95 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t94, 64);
				let t96 = splat(4u32);
				let t97 = t96 * x13;
				let t98 = t95 + t97;
				let t99: R<2> = lo(t98);
				let t100 = t93 + cat_w(t99, Z2);
				let t101 = lda_u32(t100, t88);
				let t102 = cne_r(t101, t1);
				let t103 = t88 & t102;
				let mut t104: R<2> = t102;
				if any(&t103) {
					let t105 = ix_on(t103, t2);
					let t106 = ld_u64(x1b as *const u8, t105, 64);
					let t107 = ix_on(t103, t2);
					let t108 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t107, 64);
					let t109 = t96 * x13;
					let t110 = t108 + t109;
					let t111: R<2> = lo(t110);
					let t112 = t106 + cat_w(t111, Z2);
					let t113 = lda_u32(t112, t103);
					let t114 = ic855b66f2442ba49(l, lid0, t103, x0b, x0i, t113, x3);
					let t115 = eq64(t114, x11);
					t104 = bsl_r(t103, t115, t104);
				}
				x12 = bsl_r(t88, t104, x12);
				let t116 = t88 & live;
				let t117 = x13;
				x13 = x13 - t116;
			}
			let t118 = !x12;
			let t119 = t81 & t118;
			{
				let t120 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t119, t120, res);
				live = live & !t119;
			}
			let t121 = t81 & live;
			x10 = i6f330c2111b60337(l, lid0, t121, t80.as_ptr() as *const u8, 0u32);
			t81 = t81 & live;
		}
		if any(&live) {
			let t122 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t122, res);
			live = live & !live;
		}
	}
	res
}

/// `phase_pscan`.
pub(super) unsafe fn ic988f166beb94338(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, arg8: *const u8, arg5: *const u8) {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x7, mut x10, mut x11_0, mut x11_4] = [Z2; 4];
	let mut live = splat(u32::MAX);
	x6 = i09079509f58307b1(l, lid0, splat(u32::MAX), x0);
	let t0 = Z2;
	x7 = t0;
	x8 = 0u32;
	loop {
		if !(x8 < x6) { break; }
		x9 = x2.wrapping_add(x8);
		let t1 = iota(x9);
		let t2 = splat(x6);
		let t3 = clt_r(t1, t2);
		let mut t4 = Z2;
		let t5 = !t3;
		if any(&t3) {
			let t6: R<2>;
			if (4u32) == 4u32 && ((x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t3) {
				let t7 = ((x0 as *const *const u8).read_unaligned() as *const u8).add((x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned()) as usize) * 1);
				t6 = R(core::array::from_fn(|r| vld1q_u32((t7 as *const u32).add(4 * r))));
			} else {
				let mut t8 = Z2;
				if ((x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t3) {
					let t9 = ((x0 as *const *const u8).read_unaligned() as *const u8).add((x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned()) as usize) * 1);
					let t10 = (4u32 as usize) * 1;
					t8 = ldj_u32(|j| t9.add(j * t10) as *const u8);
				} else {
					let t11: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
					let t12 = ix_on(t3, t11);
					t8 = ld_u32((x0 as *const *const u8).read_unaligned() as *const u8, t12, 1);
				}
				t6 = t8;
			}
			t4 = bsl_r(t3, t6, t4);
		}
		{
			t4 = bsl_r(t5, t0, t4);
		}
		x10 = t4;
		let t13 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), x10, x2, x3, arg8);
		let t14 = iota(0u32);
		x11_0 = ld_u32((t13.as_ptr() as *const u8) as *const u8, t14, 8);
		x11_4 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(4) as *const u8, t14, 8);
		if (((x9) as u64 + 7) <= u32::MAX as u64 && ((x9) as u64) >= ((x6) as u64)) {
		} else if ((x9) as u64 + 7) < ((x6) as u64) {
			let t15 = cne_r(x10, t0);
			{
				let t16 = x7 + x11_0;
				let t17 = splat(4u32);
				let t18 = t17 * t16;
				let t19 = splat((x0.wrapping_add(56usize) as *const u32).read_unaligned());
				let t20 = t19 + t18;
				let t21 = words2(t20);
				stj_u32(t15, t1, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t21[j] as usize * 1));
			}
			let t22 = x7 + x11_0;
			let t23 = t22 + x10;
			let t24 = splat(1u32);
			let t25 = t23 - t24;
			let t26: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(24usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t27 = words2(t26);
			stjf_u32(t25, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t27[j] as usize * 1));
		} else {
			let t28 = splat(x6);
			let t29 = clt_r(t1, t28);
			let t30 = live & t29;
			{
				let t31 = cne_r(x10, t0);
				let t32 = t30 & t31;
				{
					let t33 = x7 + x11_0;
					let t34 = splat(4u32);
					let t35 = t34 * t33;
					let t36 = splat((x0.wrapping_add(56usize) as *const u32).read_unaligned());
					let t37 = t36 + t35;
					let t38 = words2(t37);
					stj_u32(t32, t1, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t38[j] as usize * 1));
				}
				let t39 = x7 + x11_0;
				let t40 = t39 + x10;
				let t41 = splat(1u32);
				let t42 = t40 - t41;
				let t43: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(24usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
				let t44 = words2(t43);
				stj_u32(t30, t42, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t44[j] as usize * 1));
			}
		}
		x7 = x7 + x11_4;
		x8 = x8.wrapping_add(x3);
	}
	if (((x2) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 7))) {
		return;
	} else {
		let t45 = iota(x2);
		let t46 = cne_r(t45, t0);
		let t47 = live & t46;
		{
			live = live & !t47;
		}
		if any(&live) {
			let t48 = splat(4u32);
			let t49 = t48 * x7;
			let t50 = splat((x0.wrapping_add(56usize) as *const u32).read_unaligned());
			let t51 = t50 + t49;
			let t52 = splat(x6);
			let t53 = words2(t51);
			stj_u32(live, t52, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t53[j] as usize * 1));
			let t54 = bits(&live);
			if t54 != 0 {
			    let j = 31 - t54.leading_zeros() as usize;
			    ((x0 as *const *const u8).read_unaligned().wrapping_add(20usize) as *mut u32).write_unaligned(words2(x7)[j]);
			}
			let t55: R<2>;
			let t56 = bits(&live);
			let mut t57 = [0u32; 8];
			let mut t58 = t56;
			while t58 != 0 {
				let j = t58.trailing_zeros() as usize;
				t58 &= t58 - 1;
				let t59 = i9d514009506246fc(l, lid0, splat(u32::MAX), x1);
				t57[j] = t59;
			}
			t55 = regs2(t57);
			let t60 = ia6eaced31a0ae74d(l, lid0, live, x1, arg5, 1u32, t55, x7);
		}
	}
}

/// `consolidate_pscan_inner`.
pub(super) unsafe fn ic9a5df4fb7eefd0a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = i967e50dd4d3dab34(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i9aad7ab56b3e501b(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i7175223e6453d0d0(l, lid0, splat(u32::MAX), t15.as_ptr());
	let t20 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t17.as_ptr());
	let t21 = i53667d1c4fe1f209(l, lid0, splat(u32::MAX), t18, (t15.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned(), (t19.as_ptr() as *const u32).read_unaligned().wrapping_mul(t20));
	ic988f166beb94338(l, lid0, t17.as_ptr(), x17, x9, x10, arg8, arg5);
	ie6dc338a1aad12d7(l, lid0, t17.as_ptr(), t21.as_ptr(), x9, x10, arg8_x7);
}

/// `own_print`.
pub(super) unsafe fn ica1efd2ee519402d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32) -> R<2> {
	let mut x6: u32 = 0;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x5 = splat64(2685821657736338717u64);
	x6 = 0u32;
	loop {
		if !(x6 < x4) { break; }
		let t0 = i2a7d88ba22bba310(l, lid0, live, x0, x1, x2, (x3.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t1 = x5 ^ t0;
		x5 = t1 * splat64(15485907386658061715u64);
		let t2 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t3 = shr64(x5, 56u64 as u32);
	res = lo(t3);
	return res;
}

/// `clif_f16_parent_step`.
pub(super) unsafe fn ica222af4a3011d51(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<4> {
	let mut x3: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z4;
	if ((x2) == (0u32)) {
		res = splat64(4294967295u64);
		return res;
	}
	x3 = x2.wrapping_sub(1u32);
	x4 = i6ece1af9d7a50d59(l, lid0, live, x0, x1, x3);
	let t0 = splat(1u32);
	let t1 = lo(x4) & t0;
	let t2 = eq64(cat_w(t1, Z2), splat64(0u64));
	let t3 = live & t2;
	{
		let t4 = splat64(x3 as u64);
		res = bsl_w(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = shr64(x4, 2u64 as u32);
		x5 = lo(t5);
		let t6 = x5 - t0;
		let t7 = splat(x2);
		let t8 = cge_r(t6, t7);
		let t9 = live & t8;
		{
			let t10 = splat64(4294967295u64);
			res = bsl_w(t9, t10, res);
			live = live & !t9;
		}
		if any(&live) {
			let t11 = splat(x2);
			x6 = t11 - x5;
			let t12 = splat(2u32);
			let t13 = lo(x4) & t12;
			let t14 = ne64(cat_w(t13, Z2), splat64(0u64));
			let t15 = live & t14;
			{
				let t16 = cat_w(lo(x6), Z2);
				res = bsl_w(t15, t16, res);
				live = live & !t15;
			}
			if any(&live) {
				let t17 = Z2;
				let t18 = ceq_r(x6, t17);
				let t19 = live & t18;
				{
					let t20 = splat64(4294967295u64);
					res = bsl_w(t19, t20, res);
					live = live & !t19;
				}
				if any(&live) {
					let t21: u64 = 1u64.wrapping_shl(32u64 as u32);
					let t22 = splat(t21 as u32);
					let t23 = splat((t21 >> 32) as u32);
					let t24 = t22 | x6;
					let t25 = cat_w(t24, lo(t23));
					res = bsl_w(live, t25, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `order_passes_inner`.
pub(super) unsafe fn ica253f83379e28f3(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i8ad9f81663debd9f(l, lid0, live, arg0, arg1, arg2);
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = i8bdebdaeceff3e6f(l, lid0, live, t11.as_ptr());
		let t13 = ic4e8741f44147df2(l, lid0, live, t11.as_ptr());
		i96789aa49a3ac55a(l, lid0, live, t11.as_ptr(), x12, (t11.as_ptr().wrapping_add(128usize) as *const u32).read_unaligned(), x12, t12, t13, (t11.as_ptr().wrapping_add(108usize) as *const u32).read_unaligned(), x10);
	}
}

/// `sk_labelled`.
#[inline]
pub(super) unsafe fn ica40f2af5d38ade3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ge64s(x0, splat64(0i64 as u64));
	let t1 = lt64(x0, splat64(4294967296u64));
	res = t0 & t1;
	return res;
}

/// `clif_t_mask`.
pub(super) unsafe fn icaf6156530ff21ea(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = splat(8u32);
	let t1 = cge_r(x0, t0);
	let mut t2 = Z4;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = splat64(!0u64);
		t2 = bsl_w(t3, t5, t2);
	}
	{
		let t6 = x0 * t0;
		let t7: R<2> = lo(t6);
		let t8 = shlv64(splat64(1u64), t7);
		let t9 = t8 - splat64(1u64);
		t2 = bsl_w(t4, t9, t2);
	}
	res = t2;
	return res;
}

/// `ukl_atomic_load`.
#[inline]
pub(super) unsafe fn icb00ca30815f117c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0 as *const u32).read_unaligned();
	return res;
}

