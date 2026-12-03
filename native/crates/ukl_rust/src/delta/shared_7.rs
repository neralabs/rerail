//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `delta_net_of`.
pub(super) unsafe fn i2742f359704bf3d7(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9] = [Z2; 4];
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x1i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t2, 80);
		let t4 = splat(x4);
		let t5 = clt_r(t4, t3);
		t0 = t0 & t5;
		if !any(&t0) { break; }
		let t6 = splat(x4);
		let t7 = id32b86ce211559fa(l, lid0, t0, x1b, x1i, x2, t6);
		let t8: R<4>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = words4(x3);
			let t11 = words4(t7);
			let mut t12 = [0u32; 16];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i643aab572f1ef094(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t10[8 + j] as u64) << 32 | t10[j] as u64, (t11[8 + j] as u64) << 32 | t11[j] as u64);
				let t15: u64 = t14;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t8 = regs4(t12);
		} else {
			let t16 = splat64(0u64);
			t8 = icc0936314fd6ce59(l, lid0, t0, t16, 0u32, x3, t7);
		}
		x3 = bsl_w(t0, t8, x3);
		let t17 = t0 & live;
		let t18 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t19 = splat64(0u64);
	let t20 = splat64(24301u64);
	x3 = icc0936314fd6ce59(l, lid0, live, t19, 0u32, x3, t20);
	let t21 = iota(x0i);
	let t22 = ix_on(live, t21);
	let t23 = ld_u64(x0b as *const u8, t22, 80);
	x5 = i225409e879c226f2(l, lid0, live, t23);
	let t24 = addrs_w(x5, live);
	let t25 = ix_on(live, t21);
	let t26 = ld_u64(x0b as *const u8, t25, 80);
	let t27 = t26 + splat64(632u64);
	x6 = lda_u32(t27, live);
	let t28: R<2> = lo(x3);
	x7 = t28 & x6;
	let mut t29 = live;
	loop {
		let t30 = splat(if true { u32::MAX } else { 0 });
		t29 = t29 & t30;
		if !any(&t29) { break; }
		let t31: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
		let t32: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
		let t33 = cat_w(t31, t32);
		let t34 = x5 + t33;
		let t35: R<2>;
		let t36 = bits(&t29);
		if t36.count_ones() <= 2 {
			let t37 = words4(t34);
			let mut t38 = [0u32; 8];
			let mut t39 = t36;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t37[8 + j] as u64) << 32 | t37[j] as u64) as u64 as usize as *const u8);
				t38[j] = t40;
			}
			t35 = regs2(t38);
		} else {
			t35 = ib6e985dd9d3ad122(l, lid0, t29, t34);
		}
		x8 = t35;
		let t41 = Z2;
		let t42 = ceq_r(x8, t41);
		let t43 = t29 & t42;
		{
			let t44 = splat(0i32 as u32);
			res = bsl_r(t43, t44, res);
			live = live & !t43;
		}
		let t45 = t29 & live;
		if any(&t45) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t46 = t45;
			loop {
				let t47 = iota(x1i);
				let t48 = ix_on(t46, t47);
				let t49 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t48, 80);
				let t50 = splat(x10);
				let t51 = clt_r(t50, t49);
				let t52 = t51 & x9;
				t46 = t46 & t52;
				if !any(&t46) { break; }
				let t53 = ix_on(t46, t21);
				let t54 = ld_u64(x0b as *const u8, t53, 80);
				let t55 = splat(1u32);
				let t56 = x8 - t55;
				let t57: R<4>;
				let t58 = bits(&t46);
				if t58.count_ones() <= 2 {
					let t59 = words4(t54);
					let t60 = words2(t56);
					let mut t61 = [0u32; 16];
					let mut t62 = t58;
					while t62 != 0 {
						let j = t62.trailing_zeros() as usize;
						t62 &= t62 - 1;
						let t63 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t60[j], x10);
						let t64: u64 = t63 as u64;
						t61[j] = t64 as u32;
						t61[8 + j] = (t64 >> 32) as u32;
					}
					t57 = regs4(t61);
				} else {
					let t65 = splat(x10);
					t57 = i1c5ec8f209decd30(l, lid0, t46, t54, t56, t65);
				}
				let t66 = splat(x10);
				let t67 = id32b86ce211559fa(l, lid0, t46, x1b, x1i, x2, t66);
				let t68 = eq64(t57, t67);
				x9 = bsl_r(t46, t68, x9);
				let t69 = t46 & live;
				let t70 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t71 = t45 & x9;
			if any(&t71) {
				let t72 = ix_on(t71, t21);
				let t73 = ld_u64(x0b as *const u8, t72, 80);
				let t74: R<2>;
				let t75 = bits(&t71);
				if t75.count_ones() <= 2 {
					let t76 = words4(t73);
					let t77 = words2(x7);
					let mut t78 = [0u32; 8];
					let mut t79 = t75;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i324276ec227befc0(l, lid0, splat(u32::MAX), ((t76[8 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8, t77[j]);
						t78[j] = t80 as u32;
					}
					t74 = regs2(t78);
				} else {
					t74 = i52b2d9e8950f5c65(l, lid0, t71, t73, x7);
				}
				res = bsl_r(t71, t74, res);
				live = live & !t71;
			}
		}
		let t81 = t29 & live;
		let t82 = splat(1u32);
		let t83 = x7 + t82;
		x7 = t83 & x6;
		t29 = t29 & live;
	}
	res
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

/// `house_probe_items_inner`.
pub(super) unsafe fn i2777ff0f99d3c662(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i0cff7413b5063a74(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i0cff7413b5063a74(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `k0_args`.
pub(super) unsafe fn i27fe98e5e9352763(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>, x4: R<2>, x5: &mut R<2>) -> R<2> {
	let [mut x6, mut x7, mut x8] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = splat(0i32 as u32);
	x7 = i3dfff2813db6595d(l, lid0, live, &mut (*x0), x4);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x7, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let mut t3 = Z2;
		let t4 = i8e84bd9ea86c3364(l, lid0, t0, &mut (*x0), x7);
		let t5 = !t4;
		let t6 = t0 & t5;
		if any(&t6) {
			t3 = t3 | t6;
		}
		let t7: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t3[r])));
		if any(&t7) {
			let t8 = sx64(x3);
			let t9 = x6;
			x6 = x6 - t7;
			let t10 = sx64(t9);
			let t11 = cat_w(lo(x2), Z2);
			let t12 = cat_w(lo(x7), Z2);
			i571f21e067fb231a(l, lid0, t7, x1b, x1i, 2u32, (*x0)[21], t11, t8, (-1i32) as i64, t10, t12);
			let mut t13 = t7;
			loop {
				x8 = ie518b4dd7f5e11ce(l, lid0, t13, &mut (*x0), x1b, x1i, x7, &mut (*x5));
				let t14 = cne_r(x8, t1);
				let t15 = t13 & t14;
				{
					res = bsl_r(t15, x8, res);
					live = live & !t15;
				}
				t13 = t13 & live;
				if any(&t13) {
					let t16 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t13 = t13 & t16;
				}
				if !any(&t13) { break; }
			}
		}
		let t17 = t0 & live;
		let t18 = i6626f76e0bd068db(l, lid0, t17, &mut (*x0), x4, x7);
		x7 = bsl_r(t17, t18, x7);
		t0 = t0 & live;
	}
	if any(&live) {
		let t19 = splat(4294967295u32);
		res = bsl_r(live, t19, res);
		live = live & !live;
	}
	res
}

/// `phase_ixmarks`.
pub(super) unsafe fn i284bc9a262f28649(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<2>, x4: u32) {
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x11, mut x12, mut x13] = [Z2; 8];
	let mut x9 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t1, 304);
	let t3 = iota(x4);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t4x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t4x.as_ptr().add(0)), vld1q_u32(t4x.as_ptr().add(4))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t5, 304);
	let mut t7x = [0u32; 8];
	let mut t7y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t7x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(4 * r), t6[r]); }
	for j in 0..8 { t7x[j] = (t7x[j] as u32).checked_rem(t7y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t7x.as_ptr().add(0)), vld1q_u32(t7x.as_ptr().add(4))]);
	let t8 = ix_on(live, t0);
	let t9 = ld_u32(x2b as *const u8, t8, 304);
	let t10 = cge_r(x5, t9);
	let t11 = live & t10;
	{
		live = live & !t11;
	}
	if any(&live) {
		x7 = id4a696b29b2932fe(l, lid0, live, x0, x2b, x2i, x5);
		let t12 = ia47522eff0b360e3(l, lid0, live, x0, x2b, x2i, x5);
		let t13 = live & t12;
		{
			live = live & !t13;
		}
		if any(&live) {
			let t14 = iota(x1i);
			let t15 = ix_on(live, t14);
			let t16 = ld_u64(x1b as *const u8, t15, 104);
			let t17: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t18 = x3 + t17;
			let t19: R<2> = lo(t18);
			let t20 = t16 + cat_w(t19, Z2);
			x8 = lda_u32(t20, live);
			let t21 = ix_on(live, t14);
			let t22 = ld_u64(x1b as *const u8, t21, 104);
			let t23 = ix_on(live, t14);
			let t24 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t23, 104);
			let t25 = splat(8u32);
			let t26 = t25 * x8;
			let t27 = t24 + t26;
			let t28: R<2> = lo(t27);
			let t29 = t22 + cat_w(t28, Z2);
			x9 = lda_u64(t29, live);
			let t30 = splat(32u32);
			let t31 = x7 + t30;
			let t32 = splat64(x0 as usize as u64);
			let t33 = i1c43e472eaa43ec5(l, lid0, live, t32, t31, 4u32);
			let t34: R<2> = lo(x9);
			let t35 = ix_on(live, t0);
			let t36 = ld_u32(x2b.wrapping_add(228u64 as usize) as *const u8, t35, 304);
			let t37 = splat(1u32);
			let t38 = t36 - t37;
			let t39 = t34 & t38;
			let t40 = splat(4u32);
			let t41 = t40 * t39;
			let t42 = t33 + t41;
			let t43 = ix_on(live, t42);
			x10 = ld_u32(x0 as *const u8, t43, 1);
			let t44 = shr64(x9, 32u64 as u32);
			let t45: R<2> = lo(t44);
			let t46 = splat(!1u32);
			x11 = t45 & t46;
			x12 = x6;
			let mut t47 = live;
			let mut t48 = Z2;
			loop {
				let t49 = cgt_r(x12, x10);
				let t50 = x12 + t25;
				let t51 = cgt_r(t50, x6);
				let t52 = t49 & t51;
				t47 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t47[r], t48[r]), t52[r])));
				if !any(&t47) { break; }
				let mut t53 = Z2;
				let t54 = ix_on(t47, t14);
				let t55 = ld_u64(x1b as *const u8, t54, 104);
				let t56 = ix_on(t47, t0);
				let t57 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t56, 304);
				let t58 = x5 * t57;
				let t59 = t58 + x12;
				let t60 = t59 - t37;
				let t61 = t40 * t60;
				let t62 = x3 + t61;
				let t63: R<2> = lo(t62);
				let t64 = t55 + cat_w(t63, Z2);
				x13 = lda_u32(t64, t47);
				let t65 = ix_on(t47, t14);
				let t66 = ld_u64(x1b as *const u8, t65, 104);
				let t67 = ix_on(t47, t14);
				let t68 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t67, 104);
				let t69 = t25 * x13;
				let t70 = t68 + t69;
				let t71: R<2> = lo(t70);
				let t72 = t66 + cat_w(t71, Z2);
				let t73 = lda_u64(t72, t47);
				let t74 = shr64(t73, 32u64 as u32);
				let t75: R<2> = lo(t74);
				let t76 = splat(!1u32);
				let t77 = t75 & t76;
				let t78 = cne_r(t77, x11);
				let t79 = t47 & t78;
				if any(&t79) {
					t53 = t53 | t79;
				}
				let t80: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t47[r], live[r]), t48[r]), t53[r])));
				if any(&t80) {
					let t81 = ix_on(t80, t0);
					let t82 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t81, 304);
					let mut t83x = [0u32; 8];
					let mut t83y = [0u32; 8];
					for r in 0..2 { vst1q_u32(t83x.as_mut_ptr().add(4 * r), x13[r]); vst1q_u32(t83y.as_mut_ptr().add(4 * r), t82[r]); }
					for j in 0..8 { t83x[j] = (t83x[j] as u32).checked_rem(t83y[j] as u32).unwrap_or(0) as u32; }
					let t84: R<2> = R([vld1q_u32(t83x.as_ptr().add(0)), vld1q_u32(t83x.as_ptr().add(4))]);
					let t85 = ix_on(t80, t0);
					let t86 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t85, 304);
					let mut t87x = [0u32; 8];
					let mut t87y = [0u32; 8];
					for r in 0..2 { vst1q_u32(t87x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t87y.as_mut_ptr().add(4 * r), t86[r]); }
					for j in 0..8 { t87x[j] = (t87x[j] as u32).checked_rem(t87y[j] as u32).unwrap_or(0) as u32; }
					let t88: R<2> = R([vld1q_u32(t87x.as_ptr().add(0)), vld1q_u32(t87x.as_ptr().add(4))]);
					let t89: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(304))));
					let t90: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(304))));
					let t91 = cat_w(lo(t89), lo(t90));
					let t92 = splat64(x2b.wrapping_add(56u64 as usize) as usize as u64) + t91;
					let t93 = cat_w(lo(t92), hi(t92));
					let t94: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x5[r])));
					let t95: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x5[r])));
					let t96 = cat_w(t94, t95);
					let t97 = t93 + t96;
					let t98: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(304))));
					let t99: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(304))));
					let t100 = cat_w(lo(t98), lo(t99));
					let t101 = splat64(x2b.wrapping_add(16u64 as usize) as usize as u64) + t100;
					let t102 = cat_w(lo(t101), hi(t101));
					let t103: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x5[r])));
					let t104: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x5[r])));
					let t105 = cat_w(t103, t104);
					let t106 = t102 + t105;
					let t107 = lda_u32(t106, t80);
					let t108 = if66303f59a74f9d1(l, lid0, t80, x2b.wrapping_add(232u64 as usize), x2i, t84, t88, t97, t107);
					let t109 = t80 & t108;
					if any(&t109) {
						let t110 = splat(48u32);
						let t111 = x7 + t110;
						let t112: R<2>;
						let t113 = bits(&t109);
						if t113.count_ones() <= 2 {
							let t114 = words2(t111);
							let mut t115 = [0u32; 8];
							let mut t116 = t113;
							while t116 != 0 {
								let j = t116.trailing_zeros() as usize;
								t116 &= t116 - 1;
								let t117 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x0, t114[j], 4u32);
								t115[j] = t117;
							}
							t112 = regs2(t115);
						} else {
							let t118 = splat64(x0 as usize as u64);
							t112 = i1c43e472eaa43ec5(l, lid0, t109, t118, t111, 4u32);
						}
						let t119 = t40 * x6;
						let t120 = t112 + t119;
						let t121 = ix_on(t109, t120);
						let t122 = ld_u32(x0 as *const u8, t121, 1);
						let t123 = t122 | t37;
						let t124 = words2(t120);
						stj_u32(t109, t123, |j| (x0 as *mut u8).add(t124[j] as usize * 1));
					}
					t48 = t48 | t80;
				}
				let t125: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t47[r], live[r]), t48[r])));
				let t126 = x12;
				x12 = x12 + t125;
			}
		}
	}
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

/// `px_insert`.
pub(super) unsafe fn i2889758599c467db(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<4>, x4: R<2>) {
	let mut x5: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9, mut x10] = [Z2; 5];
	let mut live = k;
	if !any(&live) { return; }
	x5 = 0u32;
	let t0 = i74cc5bcae0ac2465(l, lid0, live, x1);
	let t1: R<2> = lo(t0);
	let t2 = x0 + cat_w(t1, Z2);
	x6 = lda_u32(t2, live);
	let mut t3 = live;
	loop {
		let t4 = splat(x5);
		let t5 = clt_r(t4, x6);
		t3 = t3 & t5;
		if !any(&t3) { break; }
		let mut t6 = Z2;
		let t7: R<2>;
		let t8 = bits(&t3);
		if t8.count_ones() <= 2 {
			let t9 = words4(x0);
			let t10 = words2(x1);
			let mut t11 = [0u32; 8];
			let mut t12 = t8;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], x5, 0u32);
				t11[j] = t13;
			}
			t7 = regs2(t11);
		} else {
			let t14 = splat(x5);
			t7 = i67c4fd54a45ab1bb(l, lid0, t3, x0, x1, t14, 0u32);
		}
		let t15 = cne_r(t7, x2);
		let t16 = t3 & t15;
		if any(&t16) {
			t6 = t6 | t16;
		}
		let t17: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t6[r])));
		if any(&t17) {
			let t18: R<2>;
			let t19 = bits(&t17);
			if t19.count_ones() <= 2 {
				let t20 = words4(x0);
				let t21 = words2(x1);
				let mut t22 = [0u32; 8];
				let mut t23 = t19;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, t21[j], x5, 1u32);
					t22[j] = t24;
				}
				t18 = regs2(t22);
			} else {
				let t25 = splat(x5);
				t18 = i67c4fd54a45ab1bb(l, lid0, t17, x0, x1, t25, 1u32);
			}
			x7 = t18;
			let t26: R<2>;
			let t27 = bits(&t17);
			if t27.count_ones() <= 2 {
				let t28 = words4(x0);
				let t29 = words2(x1);
				let mut t30 = [0u32; 8];
				let mut t31 = t27;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], x5, 2u32);
					t30[j] = t32;
				}
				t26 = regs2(t30);
			} else {
				let t33 = splat(x5);
				t26 = i67c4fd54a45ab1bb(l, lid0, t17, x0, x1, t33, 2u32);
			}
			x8 = t26;
			let t34: R<2>;
			let t35 = bits(&t17);
			if t35.count_ones() <= 2 {
				let t36 = words4(x0);
				let t37 = words2(x1);
				let mut t38 = [0u32; 8];
				let mut t39 = t35;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t36[8 + j] as u64) << 32 | t36[j] as u64) as usize as *const u8, t37[j], x5, 3u32);
					t38[j] = t40;
				}
				t34 = regs2(t38);
			} else {
				let t41 = splat(x5);
				t34 = i67c4fd54a45ab1bb(l, lid0, t17, x0, x1, t41, 3u32);
			}
			let t42: R<2>;
			let t43 = bits(&t17);
			if t43.count_ones() <= 2 {
				let t44 = words4(x3);
				let t45 = words2(x4);
				let t46 = words2(x2);
				let t47 = words2(x7);
				let mut t48 = [0u32; 8];
				let mut t49 = t43;
				while t49 != 0 {
					let j = t49.trailing_zeros() as usize;
					t49 &= t49 - 1;
					let t50 = ib3a03386339d061d(l, lid0, splat(u32::MAX), ((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j], t46[j], t47[j]);
					t48[j] = t50;
				}
				t42 = regs2(t48);
			} else {
				t42 = i6a4358f724cee2bc(l, lid0, t17, x3, x4, x2, x7);
			}
			let t51 = splat(1u32);
			let t52 = x8 - t51;
			let t53 = t42 & t52;
			let t54 = splat(536870911u32);
			let t55 = t53 & t54;
			let t56 = splat(4u32);
			let t57 = t56 * t55;
			x9 = t34 + t57;
			let t58: R<2> = lo(x9);
			let t59 = x0 + cat_w(t58, Z2);
			let t60 = x4 + t51;
			x10 = ie4fc8ca953bb18c1(l, lid0, t17, t59, t60);
			let t61: R<2>;
			let t62 = bits(&t17);
			if t62.count_ones() <= 2 {
				let t63 = words4(x0);
				let t64 = words2(x1);
				let mut t65 = [0u32; 8];
				let mut t66 = t62;
				while t66 != 0 {
					let j = t66.trailing_zeros() as usize;
					t66 &= t66 - 1;
					let t67 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t63[8 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], x5, 4u32);
					t65[j] = t67;
				}
				t61 = regs2(t65);
			} else {
				let t68 = splat(x5);
				t61 = i67c4fd54a45ab1bb(l, lid0, t17, x0, x1, t68, 4u32);
			}
			let t69 = t56 * x4;
			let t70 = t61 + t69;
			let t71: R<2> = lo(t70);
			let t72 = x0 + cat_w(t71, Z2);
			sta_u32(t72, t17, x10);
		}
		let t73 = t3 & live;
		let t74 = x5;
		x5 = x5.wrapping_add(1u32);
	}
}

/// `ix_rank`.
pub(super) unsafe fn i2899defb0f5a352a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	let t0 = iota(x2);
	let t1 = splat(!63u32);
	x3 = t0 & t1;
	let t2 = splat(64u32);
	let t3 = x3 + t2;
	let t4 = clt_r(t3, x1);
	let mut t5 = Z2;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		let t8 = x3 + t2;
		t5 = bsl_r(t6, t8, t5);
	}
	{
		t5 = bsl_r(t7, x1, t5);
	}
	x4 = t5;
	x5 = x3;
	x6 = x3;
	let mut t9 = live;
	loop {
		let t10 = clt_r(x6, x4);
		t9 = t9 & t10;
		if !any(&t9) { break; }
		let t11 = cne_r(x6, t0);
		let t12 = t9 & t11;
		let mut t13: R<2> = t11;
		if any(&t12) {
			let t14 = i552f5e98072c429a(l, lid0, t12, x0b, x0i, x6, t0);
			t13 = bsl_r(t12, t14, t13);
		}
		let mut t15 = Z2;
		let t16 = t9 & t13;
		let t17 = t9 & !t13;
		{
			let t18 = splat(1u32);
			t15 = bsl_r(t16, t18, t15);
		}
		{
			let t19 = Z2;
			t15 = bsl_r(t17, t19, t15);
		}
		let t20 = x5 + t15;
		x5 = bsl_r(t9, t20, x5);
		let t21 = t9 & live;
		let t22 = splat(1u32);
		let t23 = x6 + t22;
		let t24 = x6;
		x6 = t23;
	}
	res = x5;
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

/// `layer_get`.
pub(super) unsafe fn i28cd41d04e698da9(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t1, 80);
	ieed7a9f8320a919b(l, lid0, live, t2, 1u32);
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
					t47 = i80d994ca27dbd6c7(l, lid0, t40, t43, t46, x2);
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
					t61 = i65892bd76409583f(l, lid0, t41, t57, t60, x2);
				}
				t39 = bsl_w(t41, t61, t39);
			}
			res = bsl_w(live, t39, res);
			live = live & !live;
		}
	}
	res
}

/// `delta_net_of`.
pub(super) unsafe fn i28fec99b5698d5c6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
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
		let t1 = iota(x1i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t2, 80);
		let t4 = splat(x4);
		let t5 = clt_r(t4, t3);
		t0 = t0 & t5;
		if !any(&t0) { break; }
		let t6 = splat(x4);
		let t7 = id32b86ce211559fa(l, lid0, t0, x1b, x1i, x2, t6);
		let t8: R<4>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = words4(x3);
			let t11 = words4(t7);
			let mut t12 = [0u32; 16];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i643aab572f1ef094(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t10[8 + j] as u64) << 32 | t10[j] as u64, (t11[8 + j] as u64) << 32 | t11[j] as u64);
				let t15: u64 = t14;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t8 = regs4(t12);
		} else {
			let t16 = splat64(0u64);
			t8 = icc0936314fd6ce59(l, lid0, t0, t16, 0u32, x3, t7);
		}
		x3 = bsl_w(t0, t8, x3);
		let t17 = t0 & live;
		let t18 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t19 = splat64(0u64);
	let t20 = splat64(24301u64);
	x3 = icc0936314fd6ce59(l, lid0, live, t19, 0u32, x3, t20);
	x5 = i72350347cc867eff(l, lid0, live, a0);
	x6 = (a0.wrapping_add(632usize) as *const u32).read_unaligned();
	let t21: R<2> = lo(x3);
	let t22 = splat(x6);
	x7 = t21 & t22;
	let mut t23 = live;
	loop {
		let t24 = splat(if true { u32::MAX } else { 0 });
		t23 = t23 & t24;
		if !any(&t23) { break; }
		let t25: R<2>;
		let t26 = bits(&t23);
		if t26.count_ones() <= 2 {
			let t27 = words2(x7);
			let mut t28 = [0u32; 8];
			let mut t29 = t26;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = icb00ca30815f117c(l, lid0, splat(u32::MAX), (x5 as *const u8).wrapping_add((t27[j] as usize).wrapping_mul(4)));
				t28[j] = t30;
			}
			t25 = regs2(t28);
		} else {
			let t31: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
			let t32: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
			let t33 = cat_w(t31, t32);
			let t34 = splat64(x5 as usize as u64) + t33;
			let t35 = cat_w(lo(t34), hi(t34));
			t25 = ib6e985dd9d3ad122(l, lid0, t23, t35);
		}
		x8 = t25;
		let t36 = Z2;
		let t37 = ceq_r(x8, t36);
		let t38 = t23 & t37;
		{
			let t39 = splat(0i32 as u32);
			res = bsl_r(t38, t39, res);
			live = live & !t38;
		}
		let t40 = t23 & live;
		if any(&t40) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t41 = t40;
			loop {
				let t42 = iota(x1i);
				let t43 = ix_on(t41, t42);
				let t44 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t43, 80);
				let t45 = splat(x10);
				let t46 = clt_r(t45, t44);
				let t47 = t46 & x9;
				t41 = t41 & t47;
				if !any(&t41) { break; }
				let t48 = splat(1u32);
				let t49 = x8 - t48;
				let t50: R<4>;
				let t51 = bits(&t41);
				if t51.count_ones() <= 2 {
					let t52 = words2(t49);
					let mut t53 = [0u32; 16];
					let mut t54 = t51;
					while t54 != 0 {
						let j = t54.trailing_zeros() as usize;
						t54 &= t54 - 1;
						let t55 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), a0, t52[j], x10);
						let t56: u64 = t55 as u64;
						t53[j] = t56 as u32;
						t53[8 + j] = (t56 >> 32) as u32;
					}
					t50 = regs4(t53);
				} else {
					let t57 = splat64(a0 as usize as u64);
					let t58 = splat(x10);
					t50 = i1c5ec8f209decd30(l, lid0, t41, t57, t49, t58);
				}
				let t59 = splat(x10);
				let t60 = id32b86ce211559fa(l, lid0, t41, x1b, x1i, x2, t59);
				let t61 = eq64(t50, t60);
				x9 = bsl_r(t41, t61, x9);
				let t62 = t41 & live;
				let t63 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t64 = t40 & x9;
			if any(&t64) {
				let t65: R<2>;
				let t66 = bits(&t64);
				if t66.count_ones() <= 2 {
					let t67 = words2(x7);
					let mut t68 = [0u32; 8];
					let mut t69 = t66;
					while t69 != 0 {
						let j = t69.trailing_zeros() as usize;
						t69 &= t69 - 1;
						let t70 = i324276ec227befc0(l, lid0, splat(u32::MAX), a0, t67[j]);
						t68[j] = t70 as u32;
					}
					t65 = regs2(t68);
				} else {
					let t71 = splat64(a0 as usize as u64);
					t65 = i52b2d9e8950f5c65(l, lid0, t64, t71, x7);
				}
				res = bsl_r(t64, t65, res);
				live = live & !t64;
			}
		}
		let t72 = t23 & live;
		let t73 = splat(1u32);
		let t74 = x7 + t73;
		let t75 = splat(x6);
		x7 = t74 & t75;
		t23 = t23 & live;
	}
	res
}

/// `consolidate_xpasses_items_n`.
pub(super) unsafe fn i292f2867ba5a8d32(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i967e50dd4d3dab34(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i09079509f58307b1(l, lid0, live, t2.as_ptr());
		let t6 = i87c56e5e4d20cdae(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t5);
		let t7 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t8 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t9 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t10: u32 = (t7.as_ptr() as *const u32).read_unaligned().wrapping_add((t8.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t9);
		let t11 = i87c56e5e4d20cdae(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, t10);
		t4 = t6.wrapping_add(t11);
	}
	res = t4;
	return res;
}

/// `ic_runs`.
#[inline]
pub(super) unsafe fn i29b115a976c7bf8e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	let t0 = ie0ed307f4b175115(l, lid0, live, x0, 56u32, 8u32);
	res = x0.wrapping_add((t0 as u64) as usize);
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

/// `src_get`.
pub(super) unsafe fn i29f65ca31f6a7bd9(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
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
			let t24 = ia4c7ba2e38eb0621(l, lid0, t18, t21, t23, x3, x2);
			t17 = bsl_w(t18, t24, t17);
		}
		if any(&t19) {
			let t25 = i28cd41d04e698da9(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = bsl_w(t19, t25, t17);
		}
		res = bsl_w(live, t17, res);
		live = live & !live;
	}
	res
}

/// `merge_sort_inner`.
pub(super) unsafe fn i2a07025ecc6dc603(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let mut x12_16 = Z2;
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
		let t11 = i2d77f76d95ae4c9c(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		let t17 = ix_on(live, t13);
		x12_0 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t17, 64);
		let t18 = addrs_w(x12_0, live);
		let t19 = ix_on(live, t13);
		x12_16 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16) as *const u8, t19, 64);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t20 = ix_on(live, t13);
		let t21 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
		let t22 = i26df34839426d350(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t21, x10);
		let t23 = splat(4u32);
		let t24 = t23 * t22;
		let t25 = x12_16 + t24;
		let t26: R<2> = lo(t25);
		let t27 = x12_0 + cat_w(t26, Z2);
		sta_u32(t27, live, t0);
	}
}

/// `wv_ends_here`.
pub(super) unsafe fn i2a08ea803d496044(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = iota(x2);
	let t2 = Z2;
	let t3 = i3440cf059c1b5924(l, lid0, live, t0, t1, t2);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x1 as *const u8, t4, 1);
	let t6 = splat64(x0 as usize as u64);
	let t7 = splat(x3);
	let t8 = i72803df6c5acb82f(l, lid0, live, t6, t5, t7);
	let t9 = splat64(x0 as usize as u64);
	let t10 = i57573a10148c7564(l, lid0, live, t9, t8);
	res = i9bf1d2051ef4eca5(l, lid0, live, t10);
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

/// `fx_rounds_own`.
pub(super) unsafe fn i2a5caffcd67de917(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
    let a0: u32 = (x1.wrapping_add(32usize) as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = i7c39b2c8a27be3d3(l, lid0, live, x0, x1, x2);
	let mut t0: bool = x3 != 4294967295u32;
	if t0 {
		t0 = a0 != 0u32;
	}
	let mut t1: bool = t0;
	if t1 {
		t1 = icc4d9245d95b658a(l, lid0, live, x0, a1.wrapping_mul(8u32).wrapping_add(x3));
	}
	let t2: u32;
	if t1 {
		t2 = x3;
	} else {
		t2 = 4294967295u32;
	}
	res = t2;
	return res;
}

/// `probe_of_key`.
pub(super) unsafe fn i2a6c0b66dd61ee36(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<4>, x3: R<2>, x4: R<2>) -> [[u8; 200]; 8] {
	let mut x5: u64 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 200]; 8] = [[0u8; 200]; 8];
	x5 = 0u64;
	x6 = 0u32;
	loop {
		let t0 = splat(x6);
		let t1 = clt_r(t0, x4);
		let t2 = t1 & live;
		if !any(&t2) { break; }
		x5 = x5 | (x6 as u64).wrapping_shl((4u32.wrapping_mul(x6) as u64) as u32);
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t4 = splat64(x5);
	let t5 = icb6a1a6b7f22f2eb(l, lid0, live, x0, x1, x2, x3, t4, x4);
	for j in 0..8 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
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

/// `wave_seed_seed_inner`.
pub(super) unsafe fn i2aada7e122b7822f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let [mut x16, mut x17, mut x18, mut x19] = [Z2; 4];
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
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		x15 = if736152a29a6eb13(l, lid0, live, x13);
		let t11 = splat64(x13 as usize as u64);
		let t12 = Z2;
		x16 = i3440cf059c1b5924(l, lid0, live, t11, t0, t12);
		x18 = t12;
		x19 = t12;
		if ((x14) == (0u32)) {
			x20 = (x11.wrapping_add(500usize) as *const u32).read_unaligned();
			let t13 = splat(x20);
			let mut t14x = [0u32; 8];
			let mut t14y = [0u32; 8];
			for r in 0..2 { vst1q_u32(t14x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t14y.as_mut_ptr().add(4 * r), t13[r]); }
			for j in 0..8 { t14x[j] = (t14x[j] as u32).checked_rem(t14y[j] as u32).unwrap_or(0) as u32; }
			let t15: R<2> = R([vld1q_u32(t14x.as_ptr().add(0)), vld1q_u32(t14x.as_ptr().add(4))]);
			x17 = i44c9d32aa4862b75(l, lid0, live, x11, 500u32, t15);
			let t16 = splat(x20);
			let mut t17x = [0u32; 8];
			let mut t17y = [0u32; 8];
			for r in 0..2 { vst1q_u32(t17x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t17y.as_mut_ptr().add(4 * r), t16[r]); }
			for j in 0..8 { t17x[j] = (t17x[j] as u32).checked_div(t17y[j] as u32).unwrap_or(0) as u32; }
			x18 = R([vld1q_u32(t17x.as_ptr().add(0)), vld1q_u32(t17x.as_ptr().add(4))]);
		} else {
			if ((x14) == (1u32)) {
				x17 = i44c9d32aa4862b75(l, lid0, live, x11, 512u32, t0);
			} else {
				if ((x14) == (2u32)) {
					let t18 = i519535595313cd10(l, lid0, live, x11, x12);
					let t19 = iota(x10.wrapping_add(t18));
					x17 = i44c9d32aa4862b75(l, lid0, live, x11, 520u32, t19);
				} else {
					x21 = (x11.wrapping_add(528usize) as *const u32).read_unaligned();
					let t20 = splat(x21);
					let mut t21x = [0u32; 8];
					let mut t21y = [0u32; 8];
					for r in 0..2 { vst1q_u32(t21x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t21y.as_mut_ptr().add(4 * r), t20[r]); }
					for j in 0..8 { t21x[j] = (t21x[j] as u32).checked_rem(t21y[j] as u32).unwrap_or(0) as u32; }
					let t22: R<2> = R([vld1q_u32(t21x.as_ptr().add(0)), vld1q_u32(t21x.as_ptr().add(4))]);
					x17 = i44c9d32aa4862b75(l, lid0, live, x11, 528u32, t22);
					let t23: R<2>;
					if (((x12.wrapping_add(352usize) as *const u32).read_unaligned()) != (0u32)) {
						let t24 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t25 = splat(x21);
						let mut t26x = [0u32; 8];
						let mut t26y = [0u32; 8];
						for r in 0..2 { vst1q_u32(t26x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t26y.as_mut_ptr().add(4 * r), t25[r]); }
						for j in 0..8 { t26x[j] = (t26x[j] as u32).checked_div(t26y[j] as u32).unwrap_or(0) as u32; }
						let t27: R<2> = R([vld1q_u32(t26x.as_ptr().add(0)), vld1q_u32(t26x.as_ptr().add(4))]);
						let t28 = splat(4u32);
						let t29 = t28 * t27;
						let t30 = splat(384u32);
						let t31 = t30 + t29;
						let t32 = ix_on(live, t31);
						t23 = ld_u32(t24 as *const u8, t32, 1);
					} else {
						let t33 = splat(x21);
						let mut t34x = [0u32; 8];
						let mut t34y = [0u32; 8];
						for r in 0..2 { vst1q_u32(t34x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t34y.as_mut_ptr().add(4 * r), t33[r]); }
						for j in 0..8 { t34x[j] = (t34x[j] as u32).checked_div(t34y[j] as u32).unwrap_or(0) as u32; }
						t23 = R([vld1q_u32(t34x.as_ptr().add(0)), vld1q_u32(t34x.as_ptr().add(4))]);
					}
					x18 = t23;
					let t35 = splat(8u32);
					let t36 = t35 * x18;
					let t37 = splat(1u32);
					let t38 = t36 + t37;
					let t39 = splat(4u32);
					let t40 = t39 * t38;
					let t41 = splat(480u32);
					let t42 = t41 + t40;
					let t43 = ix_on(live, t42);
					x19 = ld_u32(x12 as *const u8, t43, 1);
				}
			}
		}
		x22 = 0u32;
		loop {
			if !(x22 < x15) { break; }
			let t44 = splat(4u32.wrapping_mul(x22));
			let t45 = x16 + t44;
			let t46 = words2(t45);
			stj_u32(live, t12, |j| (x13 as *mut u8).add(t46[j] as usize * 1));
			let t47 = x22;
			x22 = x22.wrapping_add(1u32);
		}
		let t48 = x16 + t12;
		let t49 = words2(t48);
		stj_u32(live, x17, |j| (x13 as *mut u8).add(t49[j] as usize * 1));
		let t50 = splat(4u32);
		let t51 = x16 + t50;
		let t52 = words2(t51);
		stj_u32(live, x18, |j| (x13 as *mut u8).add(t52[j] as usize * 1));
		let t53 = splat(8u32);
		let t54 = x16 + t53;
		let t55 = splat(1u32);
		let t56 = words2(t54);
		stj_u32(live, t55, |j| (x13 as *mut u8).add(t56[j] as usize * 1));
		if ((x15) > (4u32)) {
			let t57 = splat(16u32);
			let t58 = x16 + t57;
			let t59 = words2(t58);
			stj_u32(live, x19, |j| (x13 as *mut u8).add(t59[j] as usize * 1));
		}
	}
}

/// `own_live`.
pub(super) unsafe fn i2b1181821b38cf49(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: *const u8, x4: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ib3c55599156bb434(l, lid0, live, x3, x4);
	let t1 = !t0;
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x5 = ib7298bf03358176c(l, lid0, live, x3, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5 = cne_r(x6, x2);
			t4 = t4 & t5;
			if !any(&t4) { break; }
			let t6 = i65a42414a609f36e(l, lid0, t4, x0, x6);
			let t7 = ia0c79a085aa7fe20(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3, x5, x4);
			let t8 = t4 & t7;
			{
				let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t8, t9, res);
				live = live & !t8;
			}
			let t10 = t4 & live;
			if any(&t10) {
				let t11 = iota(0u32);
				let t12 = ix_on(t10, t11);
				x6 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t12, 80);
			}
			let t13 = t4 & live;
			t4 = t4 & live;
		}
		if any(&live) {
			let t14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t14, res);
			live = live & !live;
		}
	}
	res
}

/// `sk_add`.
pub(super) unsafe fn i2b1f6a2982f4e197(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: u64) {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let [mut x4, mut x5, mut x7] = [Z2; 3];
	let mut x3 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	if ((x2) == (0u64)) {
		return;
	}
	x3 = ia759442367c80db3(l, lid0, live, x1);
	x4 = id3920262b53e903a(l, lid0, live, x3);
	x5 = i43d0fbee369d1fce(l, lid0, live, x3);
	let t0 = ix_on(live, x4);
	let t1 = ld_u8(x0.wrapping_add(80usize) as *const u8, t0, 1);
	let t2 = cgt_r(x5, t1);
	let t3 = live & t2;
	{
		let t4: R<2> = R(core::array::from_fn(|r| vandq_u32(x5[r], vdupq_n_u32(255))));
		let t5 = words2(x4);
		stj_u8(t3, t4, |j| (x0.wrapping_add(80usize) as *mut u8).add(t5[j] as usize * 1));
	}
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (3u64)) {
		let t6 = ib0878767ac240d2f(l, lid0, live, x4, x5);
		let t7 = ix_on(live, t6);
		let t8 = x0.wrapping_add(51536usize) as *const u32;
		let mut t9 = Z2;
		let t10 = words2(t7);
		t9 = ldj_u32(|j| t8.add(t10[j] as usize) as *const u8);
		let t11 = splat(x2 as u32);
		let t12 = t9 + t11;
		let t13 = words2(t6);
		stj_u32(live, t12, |j| (x0.wrapping_add(51536usize) as *mut u32).add(t13[j] as usize) as *mut u8);
	}
	iee4d143567b94949(l, lid0, live, x0, x3, x2 as i64);
	(x0 as *mut u64).write_unaligned((x0 as *const u64).read_unaligned().wrapping_add(x2));
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (2u64)) {
		let t14 = i7d46a77c76a00f34(l, lid0, live, x0, x1, x2);
		let t15 = live & t14;
		{
			live = live & !t15;
		}
		if any(&live) {
			i7d8b1704d682291d(l, lid0, live, x0);
			x6 = 0u32;
			loop {
				if !((x6 as u64) < (x0.wrapping_add(48usize) as *const u64).read_unaligned()) { break; }
				let mut t16: bool = (x0.wrapping_add(18768usize).wrapping_add((x6 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
				if t16 {
					t16 = (x0.wrapping_add(18768usize).wrapping_add((x6 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() > 0i64;
				}
				if t16 {
					let t17: i64 = (x0.wrapping_add(18768usize).wrapping_add((x6 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t18: u64 = (x0.wrapping_add(18768usize).wrapping_add((x6 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					ibbc77d3b7a0c1334(l, lid0, live, x0, t17, t18);
				}
				let t19 = x6;
				x6 = x6.wrapping_add(1u32);
			}
			ia05117e733b86a7c(l, lid0, live, x0, x1, x2);
			i994006b7f41d1245(l, lid0, live, x0);
		}
	} else {
		if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (1u64)) {
			let t20 = i2aa2da3c20e2ba1b(l, lid0, live, x0, x1, x2);
			let t21 = live & t20;
			{
				live = live & !t21;
			}
			if any(&live) {
				let t22 = ica40f2af5d38ade3(l, lid0, live, x1);
				let t23 = splat(if (x0.wrapping_add(32usize) as *const u64).read_unaligned() < 1024u64 { u32::MAX } else { 0 });
				x7 = t22 & t23;
				let t24 = live & x7;
				{
					let t25 = bits(&t24);
					if t25.count_ones() <= 2 {
						let mut t26 = t25;
						while t26 != 0 {
							let j = t26.trailing_zeros() as usize;
							t26 &= t26 - 1;
							id84be3b65dfadb76(l, lid0, splat(u32::MAX), x0);
						}
					} else {
						id84be3b65dfadb76(l, lid0, t24, x0);
					}
				}
				let t27 = live & !x7;
				{
					let t28 = bits(&t27);
					if t28.count_ones() <= 2 {
						let mut t29 = t28;
						while t29 != 0 {
							let j = t29.trailing_zeros() as usize;
							t29 &= t29 - 1;
							i7d8b1704d682291d(l, lid0, splat(u32::MAX), x0);
						}
					} else {
						i7d8b1704d682291d(l, lid0, t27, x0);
					}
				}
				x8 = 0u32;
				't30: loop {
					if !(x8 < 4096u32) { break; }
					't31: {
						x9 = (x0.wrapping_add(2384usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64;
						if ((x9) == (0u64)) {
							break 't31;
						}
						let t32 = live & x7;
						{
							let t33 = bits(&t32);
							if t33.count_ones() <= 2 {
								let mut t34 = t33;
								while t34 != 0 {
									let j = t34.trailing_zeros() as usize;
									t34 &= t34 - 1;
									i86f4914f715e4109(l, lid0, splat(u32::MAX), x0, (x0.wrapping_add(24usize) as *const i64).read_unaligned().wrapping_add(x8 as i64), x9);
								}
							} else {
								i86f4914f715e4109(l, lid0, t32, x0, (x0.wrapping_add(24usize) as *const i64).read_unaligned().wrapping_add(x8 as i64), x9);
							}
						}
						let t35 = live & !x7;
						{
							let t36 = bits(&t35);
							if t36.count_ones() <= 2 {
								let mut t37 = t36;
								while t37 != 0 {
									let j = t37.trailing_zeros() as usize;
									t37 &= t37 - 1;
									ibbc77d3b7a0c1334(l, lid0, splat(u32::MAX), x0, (x0.wrapping_add(24usize) as *const i64).read_unaligned().wrapping_add(x8 as i64), x9);
								}
							} else {
								ibbc77d3b7a0c1334(l, lid0, t35, x0, (x0.wrapping_add(24usize) as *const i64).read_unaligned().wrapping_add(x8 as i64), x9);
							}
						}
					}
					let t38 = x8;
					x8 = x8.wrapping_add(1u32);
				}
				let t39 = live & x7;
				if any(&t39) {
					let t40: R<2>;
					let t41 = bits(&t39);
					if t41.count_ones() <= 2 {
						let t42 = words4(x1);
						let mut t43 = [0u32; 8];
						let mut t44 = t41;
						while t44 != 0 {
							let j = t44.trailing_zeros() as usize;
							t44 &= t44 - 1;
							let t45 = ifa49ba47416eaa35(l, lid0, splat(u32::MAX), x0, ((t42[8 + j] as u64) << 32 | t42[j] as u64) as i64, x2);
							t43[j] = if t45 { u32::MAX } else { 0 };
						}
						t40 = regs2(t43);
					} else {
						t40 = i7d46a77c76a00f34(l, lid0, t39, x0, x1, x2);
					}
				}
				let t46 = live & !x7;
				if any(&t46) {
					let t47 = bits(&t46);
					if t47.count_ones() <= 2 {
						let t48 = words4(x1);
						let mut t49 = t47;
						while t49 != 0 {
							let j = t49.trailing_zeros() as usize;
							t49 &= t49 - 1;
							ibbc77d3b7a0c1334(l, lid0, splat(u32::MAX), x0, ((t48[8 + j] as u64) << 32 | t48[j] as u64) as i64, x2);
						}
					} else {
						ia05117e733b86a7c(l, lid0, t46, x0, x1, x2);
					}
					let t50 = bits(&t46);
					if t50.count_ones() <= 2 {
						let mut t51 = t50;
						while t51 != 0 {
							let j = t51.trailing_zeros() as usize;
							t51 &= t51 - 1;
							i994006b7f41d1245(l, lid0, splat(u32::MAX), x0);
						}
					} else {
						i994006b7f41d1245(l, lid0, t46, x0);
					}
				}
			}
		} else {
			if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (0u64)) {
				let t52 = i13bfcce8758bdb49(l, lid0, live, x0, x1, x2 as i64);
				let t53 = !t52;
				let t54 = live & t53;
				if any(&t54) {
					let t55 = bits(&t54);
					if t55.count_ones() <= 2 {
						let t56 = words4(x1);
						let mut t57 = t55;
						while t57 != 0 {
							let j = t57.trailing_zeros() as usize;
							t57 &= t57 - 1;
							i63cfae6f33428ebd(l, lid0, splat(u32::MAX), x0, ((t56[8 + j] as u64) << 32 | t56[j] as u64) as i64, x2);
						}
					} else {
						i4cae126d0d30f3f4(l, lid0, t54, x0, x1, x2);
					}
				}
			}
		}
	}
}

/// `shape_ix_n`.
pub(super) unsafe fn i2b3d2f33c87cdced(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	let t1 = x1 * t0;
	let t2 = splat(64u32);
	let t3 = t2 + t1;
	let t4 = splat(4u32);
	let t5 = t3 + t4;
	let t6: R<2> = lo(t5);
	let t7 = x0 + cat_w(t6, Z2);
	res = lda_u32(t7, live);
	return res;
}

/// `wave_semi_scan_items_inner`.
pub(super) unsafe fn i2b4432602ca52f2b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i96726926152eab0b(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i96726926152eab0b(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_map_set`.
pub(super) unsafe fn i2b5f3b5287e04a47(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<4>, x4: R<2>, x5b: *const u8, x5i: u32, x6: R<2>, x7: R<2>, x8: R<2>) {
    let a0: *const u8 = (x2.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x10, mut x13, mut x14] = [Z2; 3];
	let mut x12 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	x9 = (a0.wrapping_add(360usize) as *const u32).read_unaligned().wrapping_sub(1u32);
	let t0 = i61f6438d28732ad7(l, lid0, live, x4, x5b, x5i, x6);
	let t1 = splat(x9);
	x10 = t0 & t1;
	x11 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if x11 <= x9 { u32::MAX } else { 0 });
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let mut t4 = Z2;
		let t5 = x3 + splat64(328u64);
		let t6 = splat(4u32);
		let t7 = t6 * x10;
		let t8: R<2> = lo(t7);
		x12 = t5 + cat_w(t8, Z2);
		let t9 = addrs_w(x12, t2);
		let t10 = t2 & x7;
		if any(&t10) {
			let t11: R<2>;
			let t12 = bits(&t10);
			if t12.count_ones() <= 2 {
				let t13 = words4(x12);
				let mut t14 = [0u32; 8];
				let mut t15 = t12;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8);
					t14[j] = t16;
				}
				t11 = regs2(t14);
			} else {
				t11 = ib6e985dd9d3ad122(l, lid0, t10, x12);
			}
			x13 = t11;
			let t17: R<2> = R(core::array::from_fn(|r| vshlq_u32(x13[r], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))));
			let t18 = splat(7u32);
			let t19 = t17 & t18;
			let t20 = ceq_r(t19, x4);
			let t21 = t10 & t20;
			let mut t22: R<2> = t20;
			if any(&t21) {
				let t23 = splat64(arg0 as usize as u64);
				let t24 = splat64(x1 as usize as u64);
				let t25 = i55b8491c229ad871(l, lid0, t21, t23, t24, x2, x4, x13, x5b, x5i, x6);
				t22 = bsl_r(t21, t25, t22);
			}
			let t26 = t10 & t22;
			if any(&t26) {
				let t27 = bits(&t26);
				if t27.count_ones() <= 2 {
					let t28 = words4(x12);
					let t29 = words2(x8);
					let mut t30 = t27;
					while t30 != 0 {
						let j = t30.trailing_zeros() as usize;
						t30 &= t30 - 1;
						id2b74a05461dc3bb(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j]);
					}
				} else {
					i6af184a55b33fc5a(l, lid0, t26, x12, x8);
				}
				live = live & !t26;
			}
		}
		let t31 = t2 & !x7;
		if any(&t31) {
			let t32 = Z2;
			x14 = ife9d57c6dc79fc4e(l, lid0, t31, x12, t32, x8);
			let t33 = splat(4294967295u32);
			let t34 = ceq_r(x14, t33);
			let t35 = t31 & t34;
			if any(&t35) {
				t4 = t4 | t35;
			}
			let t36: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t31[r], live[r]), t4[r])));
			if any(&t36) {
				let t37 = ceq_r(x14, t32);
				let t38 = t36 & t37;
				{
					live = live & !t38;
				}
			}
		}
		let t39: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t2[r], live[r]), t4[r])));
		if any(&t39) {
			let t40 = splat(1u32);
			let t41 = x10 + t40;
			let t42 = splat(x9);
			let t43 = t41 & t42;
			x10 = bsl_r(t39, t43, x10);
		}
		let t44 = t2 & live;
		let t45 = x11;
		x11 = x11.wrapping_add(1u32);
		t2 = t2 & live;
	}
}

/// `rl_find`.
pub(super) unsafe fn i2b9699e1792e407b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if ((x1) == (0u32)) {
		res = splat(4294967295u32);
		return res;
	}
	x2 = 0u32;
	let mut t0 = live;
	loop {
		let t1: R<2>;
		let t2 = bits(&t0);
		if t2.count_ones() <= 2 {
			let mut t3 = [0u32; 8];
			let mut t4 = t2;
			while t4 != 0 {
				let j = t4.trailing_zeros() as usize;
				t4 &= t4 - 1;
				let t5 = i5970ec8cf571d498(l, lid0, splat(u32::MAX), x0);
				t3[j] = t5;
			}
			t1 = regs2(t3);
		} else {
			let t6 = i5970ec8cf571d498(l, lid0, t0, x0);
			t1 = splat(t6);
		}
		let t7 = splat(x2);
		let t8 = clt_r(t7, t1);
		t0 = t0 & t8;
		if !any(&t0) { break; }
		let t9: R<2>;
		let t10 = bits(&t0);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 8];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x0, x2, 0u32);
				t11[j] = t13;
			}
			t9 = regs2(t11);
		} else {
			let t14 = i4e5e03d51a50f3d7(l, lid0, t0, x0, x2, 0u32);
			t9 = splat(t14);
		}
		let t15 = splat(x1);
		let t16 = ceq_r(t9, t15);
		let t17 = t0 & t16;
		{
			let t18 = splat(x2);
			res = bsl_r(t17, t18, res);
			live = live & !t17;
		}
		let t19 = t0 & live;
		let t20 = x2;
		x2 = x2.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t21 = splat(4294967295u32);
		res = bsl_r(live, t21, res);
		live = live & !live;
	}
	res
}

/// `wave_retract_header_inner`.
pub(super) unsafe fn i2bceb49692244436(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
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
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x11 = (t11.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(0u32)));
			x12 = 0u32;
			loop {
				if !(x12 < 32u32) { break; }
				let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t13.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x12)) as u64) as usize) as *mut u32).write_unaligned((t12.wrapping_add((x11.wrapping_add(4u32.wrapping_mul(x12)) as u64) as usize) as *const u32).read_unaligned());
				let t14 = x12;
				x12 = x12.wrapping_add(1u32);
			}
			let t15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t16 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t15, (t16.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((1u32) as u32)) & (1u32))) != 0) {
			let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x13 = (t17.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(1u32)));
			x14 = 0u32;
			loop {
				if !(x14 < 32u32) { break; }
				let t18 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t19 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t19.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x14)) as u64) as usize) as *mut u32).write_unaligned((t18.wrapping_add((x13.wrapping_add(4u32.wrapping_mul(x14)) as u64) as usize) as *const u32).read_unaligned());
				let t20 = x14;
				x14 = x14.wrapping_add(1u32);
			}
			let t21 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t22 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t21, (t22.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((2u32) as u32)) & (1u32))) != 0) {
			let t23 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = (t23.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(2u32)));
			x16 = 0u32;
			loop {
				if !(x16 < 32u32) { break; }
				let t24 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t25 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t25.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x16)) as u64) as usize) as *mut u32).write_unaligned((t24.wrapping_add((x15.wrapping_add(4u32.wrapping_mul(x16)) as u64) as usize) as *const u32).read_unaligned());
				let t26 = x16;
				x16 = x16.wrapping_add(1u32);
			}
			let t27 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t28 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t27, (t28.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((3u32) as u32)) & (1u32))) != 0) {
			let t29 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x17 = (t29.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(3u32)));
			x18 = 0u32;
			loop {
				if !(x18 < 32u32) { break; }
				let t30 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t31 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t31.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x18)) as u64) as usize) as *mut u32).write_unaligned((t30.wrapping_add((x17.wrapping_add(4u32.wrapping_mul(x18)) as u64) as usize) as *const u32).read_unaligned());
				let t32 = x18;
				x18 = x18.wrapping_add(1u32);
			}
			let t33 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t34 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t33, (t34.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((4u32) as u32)) & (1u32))) != 0) {
			let t35 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x19 = (t35.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(4u32)));
			x20 = 0u32;
			loop {
				if !(x20 < 32u32) { break; }
				let t36 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t37 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t37.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as usize) as *mut u32).write_unaligned((t36.wrapping_add((x19.wrapping_add(4u32.wrapping_mul(x20)) as u64) as usize) as *const u32).read_unaligned());
				let t38 = x20;
				x20 = x20.wrapping_add(1u32);
			}
			let t39 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t40 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t39, (t40.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((5u32) as u32)) & (1u32))) != 0) {
			let t41 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x21 = (t41.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(5u32)));
			x22 = 0u32;
			loop {
				if !(x22 < 32u32) { break; }
				let t42 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t43 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t43.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x22)) as u64) as usize) as *mut u32).write_unaligned((t42.wrapping_add((x21.wrapping_add(4u32.wrapping_mul(x22)) as u64) as usize) as *const u32).read_unaligned());
				let t44 = x22;
				x22 = x22.wrapping_add(1u32);
			}
			let t45 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t46 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t45, (t46.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((6u32) as u32)) & (1u32))) != 0) {
			let t47 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x23 = (t47.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(6u32)));
			x24 = 0u32;
			loop {
				if !(x24 < 32u32) { break; }
				let t48 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t49 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t49.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x24)) as u64) as usize) as *mut u32).write_unaligned((t48.wrapping_add((x23.wrapping_add(4u32.wrapping_mul(x24)) as u64) as usize) as *const u32).read_unaligned());
				let t50 = x24;
				x24 = x24.wrapping_add(1u32);
			}
			let t51 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t52 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t51, (t52.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((7u32) as u32)) & (1u32))) != 0) {
			let t53 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x25 = (t53.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(7u32)));
			x26 = 0u32;
			loop {
				if !(x26 < 32u32) { break; }
				let t54 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t55 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t55.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x26)) as u64) as usize) as *mut u32).write_unaligned((t54.wrapping_add((x25.wrapping_add(4u32.wrapping_mul(x26)) as u64) as usize) as *const u32).read_unaligned());
				let t56 = x26;
				x26 = x26.wrapping_add(1u32);
			}
			let t57 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t58 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t57, (t58.wrapping_add(24usize) as *const u64).read_unaligned());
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

/// `enc_end_field`.
pub(super) unsafe fn i2bdf7f99cbf00074(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32, x2: u32) -> u32 {
	let mut x3: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x3 = (x0 as u64).wrapping_mul(64u64).wrapping_add(63u64).checked_div(x1 as u64).unwrap_or(0).wrapping_add(1u64);
	let t0: u32;
	if ((x3) < (((x2) as u64))) {
		t0 = x3 as u32;
	} else {
		t0 = x2;
	}
	res = t0;
	return res;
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

/// `phase_ixhash`.
pub(super) unsafe fn i2c853073d605a91a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: u32) {
	let mut x4 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t1, 304);
	let t3 = iota(x3);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t4x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t4x.as_ptr().add(0)), vld1q_u32(t4x.as_ptr().add(4))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x2b as *const u8, t5, 304);
	let t7 = cge_r(x4, t6);
	let t8 = live & !t7;
	let mut t9: R<2> = t7;
	if any(&t8) {
		let t10: R<2>;
		let t11 = bits(&t8);
		if t11.count_ones() <= 2 {
			let t12 = words2(x4);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i484e05a42db164fa(l, lid0, splat(u32::MAX), x0, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(304)), t12[j]);
				t13[j] = if t15 { u32::MAX } else { 0 };
			}
			t10 = regs2(t13);
		} else {
			t10 = ia47522eff0b360e3(l, lid0, t8, x0, x2b, x2i, x4);
		}
		t9 = bsl_r(t8, t10, t9);
	}
	let mut t16 = Z4;
	let t17 = live & t9;
	let t18 = live & !t9;
	{
		let t19 = splat64(0u64);
		t16 = bsl_w(t17, t19, t16);
	}
	if any(&t18) {
		let t20 = ix_on(t18, t0);
		let t21 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t20, 304);
		let mut t22x = [0u32; 8];
		let mut t22y = [0u32; 8];
		for r in 0..2 { vst1q_u32(t22x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t22y.as_mut_ptr().add(4 * r), t21[r]); }
		for j in 0..8 { t22x[j] = (t22x[j] as u32).checked_rem(t22y[j] as u32).unwrap_or(0) as u32; }
		let t23: R<2> = R([vld1q_u32(t22x.as_ptr().add(0)), vld1q_u32(t22x.as_ptr().add(4))]);
		let t24: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(304))));
		let t25: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(304))));
		let t26 = cat_w(lo(t24), lo(t25));
		let t27 = splat64(x2b.wrapping_add(56u64 as usize) as usize as u64) + t26;
		let t28 = cat_w(lo(t27), hi(t27));
		let t29: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x4[r])));
		let t30: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x4[r])));
		let t31 = cat_w(t29, t30);
		let t32 = t28 + t31;
		let t33: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(304))));
		let t34: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(304))));
		let t35 = cat_w(lo(t33), lo(t34));
		let t36 = splat64(x2b.wrapping_add(16u64 as usize) as usize as u64) + t35;
		let t37 = cat_w(lo(t36), hi(t36));
		let t38: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
		let t39: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
		let t40 = cat_w(t38, t39);
		let t41 = t37 + t40;
		let t42 = lda_u32(t41, t18);
		let t43 = i1c2bf9ba30cbd3c6(l, lid0, t18, x2b.wrapping_add(232u64 as usize), x2i, t23, t32, t42);
		t16 = bsl_w(t18, t43, t16);
	}
	let t44 = iota(x1i);
	let t45 = ix_on(live, t44);
	let t46 = ld_u64(x1b as *const u8, t45, 104);
	let t47 = ix_on(live, t44);
	let t48 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t47, 104);
	let t49: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x3.wrapping_mul(8u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
	let t50 = t48 + t49;
	let t51: R<2> = lo(t50);
	let t52 = t46 + cat_w(t51, Z2);
	sta_u64(t52, live, t16);
}

/// `i128_top`.
pub(super) unsafe fn i2cd832293d347ab1(l: &Launch, lid0: u32, k: R<2>) -> [u8; 16] {
	let mut x0_0: u64 = 0;
	let mut x0_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x0_0 = !0u64;
	x0_8 = 9223372036854775807i64;
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut u64).write_unaligned(x0_0);
	(t0.as_mut_ptr().add(8) as *mut i64).write_unaligned(x0_8);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `delta_walk`.
#[inline]
pub(super) unsafe fn i2d4adda9c378ce6a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = live & t0;
	{
		let t2 = x0 + splat64(1u64.wrapping_mul(4u64));
		let t3 = splat(x1);
		let t4 = i1e5b5188ef48fa5e(l, lid0, t1, t2, t3);
	}
}

/// `src_of`.
pub(super) unsafe fn i2d77f76d95ae4c9c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: bool) -> [[u8; 40]; 8] {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x4_0: *const u8 = core::ptr::null();
	let mut x5_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x4_8: *const u8 = core::ptr::null();
	let mut x5_8: u32 = 0;
	let mut x4_16: *const u8 = core::ptr::null();
	let mut x4_24: u32 = 0;
	let mut x4_28: u32 = 0;
	let mut x4_32: u32 = 0;
	let [mut x6, mut x4_36] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 40]; 8] = [[0u8; 40]; 8];
	if !any(&live) { return res; }
	x4_0 = arg0;
	if x3 {
		x4_8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x4_16 = x4_8.wrapping_add(344usize);
		x4_32 = (x2 as *const u32).read_unaligned();
		let t0 = ib982d6185cf64269(l, lid0, live, x4_8);
		x4_36 = splat(t0);
		x4_24 = 4294967295u32;
		x4_28 = 0u32;
		let mut t1 = [[0u8; 40]; 8];
		let t2 = words2(x4_36);
		for j in 0..8 { (t1[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t1[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x4_8); (t1[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16); (t1[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24); (t1[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); (t1[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t1[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t2[j]); }
		for j in 0..8 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
		return res;
	}
	x5_0 = (x2 as *const u32).read_unaligned();
	x5_4 = (x2.wrapping_add(4) as *const u32).read_unaligned();
	x5_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x4_8 = 0u64 as u64 as usize as *const u8;
	x4_24 = x5_0;
	x4_28 = x5_4;
	x4_32 = x5_8;
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, x5_0);
	let t4 = if760e5411abc21d8(l, lid0, live, arg0, x5_0);
	let t5 = idd17666eae9f8eed(l, lid0, live, t4);
	let t6: u32;
	if t5 {
		t6 = 344u32;
	} else {
		t6 = 432u32;
	}
	x4_16 = t3.wrapping_add((t6 as u64) as usize);
	x4_36 = Z2;
	x6 = splat(x5_0);
	x7 = 0u32;
	loop {
		if !(x7 < x5_4) { break; }
		let t7 = splat64(arg0 as usize as u64);
		let t8 = ief9a5e5d927dcf60(l, lid0, live, t7, x6);
		let t9 = iota(0u32);
		let t10 = ix_on(live, t9);
		let t11 = ld_u32((t8.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t10, 80);
		let t12 = ix_on(live, t9);
		let t13 = ld_u32((t8.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t12, 80);
		let t14 = t11 - t13;
		let t15 = i20da1b892bfed53a(l, lid0, live, t8.as_ptr() as *const u8, 0u32);
		let t16 = t14 + t15;
		x4_36 = x4_36 + t16;
		let t17 = ix_on(live, t9);
		x6 = ld_u32((t8.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t17, 80);
		let t18 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let mut t19 = [[0u8; 40]; 8];
	let t20 = words2(x4_36);
	for j in 0..8 { (t19[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t19[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x4_8); (t19[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16); (t19[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24); (t19[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); (t19[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t19[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t20[j]); }
	for j in 0..8 { { res[j] = (((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `ch_name`.
#[inline]
pub(super) unsafe fn i2d811dd0d40d6ed8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((320u32.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned() as i64;
	return res;
}

/// `delta_touch`.
#[inline]
pub(super) unsafe fn i2dbb1acd05ccc691(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut live = k;
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = ib3a2423e48301918(l, lid0, live, x0, x1);
	}
}

