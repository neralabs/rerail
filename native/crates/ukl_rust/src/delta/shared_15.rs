//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `rr_string`.
pub(super) unsafe fn ie1e7617f18503bde(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2b: *const u8, x2i: u32) -> R<2> {
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let [mut x3_8, mut x4_8, mut x3_12, mut x4_12] = [Z2; 4];
	let [mut x3_0, mut x4_0] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i17cc26a1d5881cc1(l, lid0, live, x0, x1);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x3_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t2, 24);
	let t3 = addrs_w(x3_0, live);
	let t4 = ix_on(live, t1);
	x3_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 24);
	let t5 = ix_on(live, t1);
	x3_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 24);
	let t6 = ib6564e4a9565916e(l, lid0, live, x0, x1);
	let t7 = splat(46u32);
	let t8 = cne_r(t6, t7);
	let t9 = x3_12 - x3_8;
	let t10 = splat(2u32);
	let t11 = clt_r(t9, t10);
	let t12 = t8 | t11;
	let t13: R<2> = lo(x3_8);
	let t14 = x3_0 + cat_w(t13, Z2);
	let t15 = lda_u8(t14, live);
	let t16 = splat(34i32 as u32);
	let t17 = cne_r(t15, t16);
	let t18 = t12 | t17;
	let t19 = splat(1u32);
	let t20 = x3_12 - t19;
	let t21: R<2> = lo(t20);
	let t22 = x3_0 + cat_w(t21, Z2);
	let t23 = lda_u8(t22, live);
	let t24 = cne_r(t23, t16);
	let t25 = t18 | t24;
	let t26 = live & t25;
	{
		let t27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t26, t27, res);
		live = live & !t26;
	}
	if any(&live) {
		x4_0 = splat64((0usize as *const u8) as usize as u64);
		let t28 = addrs_w(x4_0, live);
		let t29 = Z2;
		x4_8 = t29;
		x4_12 = t29;
		x4_16 = false;
		x4_17 = 0u8;
		x4_18 = 0u16;
		x4_20 = 0u32;
		x4_0 = x3_0;
		let t30 = addrs_w(x4_0, live);
		x4_8 = x3_8 + t19;
		x4_12 = x3_12 - t19;
		x4_16 = 1i32 != 0;
		let t31 = iota(x2i);
		let t32 = words2(t31);
		stj_u64(live, x4_0, |j| (x2b as *mut u8).add(t32[j] as usize * 56));
		let t33 = words2(t31);
		stj_u32(live, x4_8, |j| (x2b.wrapping_add(8) as *mut u8).add(t33[j] as usize * 56));
		let t34 = words2(t31);
		stj_u32(live, x4_12, |j| (x2b.wrapping_add(12) as *mut u8).add(t34[j] as usize * 56));
		let t35 = splat(if x4_16 { 1 } else { 0 });
		let t36 = words2(t31);
		stj_u8(live, t35, |j| (x2b.wrapping_add(16) as *mut u8).add(t36[j] as usize * 56));
		let t37 = splat(x4_17 as u32);
		let t38 = words2(t31);
		stj_u8(live, t37, |j| (x2b.wrapping_add(17) as *mut u8).add(t38[j] as usize * 56));
		let t39 = splat(x4_18 as u32);
		let t40 = words2(t31);
		stj_u16(live, t39, |j| (x2b.wrapping_add(18) as *mut u8).add(t40[j] as usize * 56));
		let t41 = splat(x4_20);
		let t42 = words2(t31);
		stj_u32(live, t41, |j| (x2b.wrapping_add(20) as *mut u8).add(t42[j] as usize * 56));
		let mut t43 = [[0u8; 24]; 8];
		let t44 = words4(x4_0);
		let t45 = words2(x4_8);
		let t46 = words2(x4_12);
		for j in 0..8 { (t43[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8); (t43[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t45[j]); (t43[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t46[j]); (t43[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x4_16); (t43[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x4_17); (t43[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x4_18); (t43[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20); }
		let t47: R<2>;
		let t48 = bits(&live);
		if t48.count_ones() <= 2 {
			let mut t49 = [0u32; 8];
			let mut t50 = t48;
			while t50 != 0 {
				let j = t50.trailing_zeros() as usize;
				t50 &= t50 - 1;
				let t51: *const u8 = ((t43.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t52 = i338a975a2a01dc52(l, lid0, splat(u32::MAX), t51);
				t49[j] = vgetq_lane_u32::<0>(t52[0]);
			}
			t47 = regs2(t49);
		} else {
			t47 = i814e38c02d515a4e(l, lid0, live, t43.as_ptr() as *const u8, 0u32);
		}
		res = bsl_r(live, t47, res);
		live = live & !live;
	}
	res
}

/// `refused`.
pub(super) unsafe fn ie237a1a96c1a4737(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(8u64);
	let t4 = lda_u32(t3, live);
	let t5 = Z2;
	res = cne_r(t4, t5);
	return res;
}

/// `order_seal_items_inner`.
pub(super) unsafe fn ie2403d0e9ad6b397(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = if1f8c23ed6c1407d(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(7);
					let t13 = words2(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `k0_args`.
pub(super) unsafe fn ie25df74a6f076b6d(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<4>, x4: R<2>, x5: &mut R<2>) -> R<2> {
	let mut x8 = [[0u8; 48]; 8];
	let [mut x7, mut x9] = [Z2; 2];
	let mut x6 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = splat64(0i64 as u64);
	let t0 = iota(x0i);
	let t1: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
	let t2: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	x7 = i2df5d215e65dad85(l, lid0, live, t5, x4);
	let mut t6 = live;
	loop {
		let t7 = splat(4294967295u32);
		let t8 = cne_r(x7, t7);
		t6 = t6 & t8;
		if !any(&t6) { break; }
		let mut t9 = Z2;
		let t10: R<2>;
		let t11 = bits(&t6);
		if t11.count_ones() <= 2 {
			let t12 = words2(x7);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = splat64((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as usize as u64);
				let t16 = splat(t12[j]);
				let t17 = id3b4731f758f7b3f(l, lid0, splat(u32::MAX), t15, t16);
				t13[j] = vgetq_lane_u32::<0>(t17[0]);
			}
			t10 = regs2(t13);
		} else {
			let t18: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
			let t19: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
			let t20 = cat_w(lo(t18), lo(t19));
			let t21 = splat64(x0b as usize as u64) + t20;
			let t22 = cat_w(lo(t21), hi(t21));
			t10 = id3b4731f758f7b3f(l, lid0, t6, t22, x7);
		}
		let t23 = !t10;
		let t24 = t6 & t23;
		if any(&t24) {
			t9 = t9 | t24;
		}
		let t25: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t6[r], live[r]), t9[r])));
		if any(&t25) {
			loop {
				let t26 = words2(t25);
				for j in 0..8 { if t26[j] != 0 { core::ptr::write_bytes(((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
				let t27 = ix_on(t25, t0);
				let t28 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t27, 200);
				let t29 = iota(0u32);
				let t30 = words2(t29);
				stj_u64(t25, t28, |j| ((x8.as_mut_ptr() as *const u8) as *mut u8).add(t30[j] as usize * 48));
				let t31 = cat_w(lo(x2), Z2);
				let t32 = words2(t29);
				stj_u64(t25, t31, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t32[j] as usize * 48));
				let t33 = words2(t29);
				stj_u64(t25, x3, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t33[j] as usize * 48));
				let t34 = splat64(((-1i32) as i64) as u64);
				let t35 = words2(t29);
				stj_u64(t25, t34, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t35[j] as usize * 48));
				let t36 = x6 + splat64(1i64 as u64);
				let t37 = x6;
				x6 = bsl_w(t25, t36, x6);
				let t38 = words2(t29);
				stj_u64(t25, t37, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t38[j] as usize * 48));
				let t39 = cat_w(lo(x7), Z2);
				let t40 = words2(t29);
				stj_u64(t25, t39, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t40[j] as usize * 48));
				let t41 = bits(&t25);
				if t41.count_ones() <= 2 {
					let mut t42 = t41;
					while t42 != 0 {
						let j = t42.trailing_zeros() as usize;
						t42 &= t42 - 1;
						let t43: *const u8 = ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
						let t44 = splat64((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)) as usize as u64);
						let t45 = splat64(t43 as usize as u64);
						i6876e7e4e970b30c(l, lid0, splat(u32::MAX), t44, 2u32, t45);
					}
				} else {
					let t46 = iota(x1i);
					let t47: R<2> = R(core::array::from_fn(|r| vmulq_u32(t46[r], vdupq_n_u32(136))));
					let t48: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t46[r], vdupq_n_u32(136))));
					let t49 = cat_w(lo(t47), lo(t48));
					let t50 = splat64(x1b as usize as u64) + t49;
					let t51 = cat_w(lo(t50), hi(t50));
					let t52: R<2> = R(core::array::from_fn(|r| vmulq_u32(t29[r], vdupq_n_u32(48))));
					let t53: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t29[r], vdupq_n_u32(48))));
					let t54 = cat_w(lo(t52), lo(t53));
					let t55 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t54;
					let t56 = cat_w(lo(t55), hi(t55));
					i6876e7e4e970b30c(l, lid0, t25, t51, 2u32, t56);
				}
				if !(0i32 != 0) { break; }
			}
			let mut t57 = t25;
			loop {
				x9 = if80d0b6d3efa052f(l, lid0, t57, x0b, x0i, x1b, x1i, x7, &mut (*x5));
				let t58 = cne_r(x9, t7);
				let t59 = t57 & t58;
				{
					res = bsl_r(t59, x9, res);
					live = live & !t59;
				}
				t57 = t57 & live;
				if any(&t57) {
					let t60 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t57 = t57 & t60;
				}
				if !any(&t57) { break; }
			}
		}
		let t61 = t6 & live;
		let t62: R<2>;
		let t63 = bits(&t61);
		if t63.count_ones() <= 2 {
			let t64 = words2(x4);
			let t65 = words2(x7);
			let mut t66 = [0u32; 8];
			let mut t67 = t63;
			while t67 != 0 {
				let j = t67.trailing_zeros() as usize;
				t67 &= t67 - 1;
				let t68 = splat64((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as usize as u64);
				let t69 = splat(t64[j]);
				let t70 = splat(t65[j]);
				let t71 = i75e8617cf8be7b7f(l, lid0, splat(u32::MAX), t68, t69, t70);
				t66[j] = vgetq_lane_u32::<0>(t71[0]);
			}
			t62 = regs2(t66);
		} else {
			let t72: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
			let t73: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
			let t74 = cat_w(lo(t72), lo(t73));
			let t75 = splat64(x0b as usize as u64) + t74;
			let t76 = cat_w(lo(t75), hi(t75));
			t62 = i75e8617cf8be7b7f(l, lid0, t61, t76, x4, x7);
		}
		x7 = bsl_r(t61, t62, x7);
		t6 = t6 & live;
	}
	if any(&live) {
		let t77 = splat(4294967295u32);
		res = bsl_r(live, t77, res);
		live = live & !live;
	}
	res
}

/// `k0_pass_stmts_items_n`.
pub(super) unsafe fn ie4fb86333cd7a6d1(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x11: u32 = 0;
	let [mut x9, mut x10] = [Z2; 2];
	let [mut x6, mut x7, mut x8] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x6 = i85bc70d2d1fc67db(l, lid0, live, t0, t1);
	let t2 = addrs_w(x6, live);
	x7 = i70be7940f727e75f(l, lid0, live, arg0, x2);
	let t3 = addrs_w(x7, live);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat((x1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t4, t5);
	let t6 = addrs_w(x8, live);
	x9 = i42e747b7a081e899(l, lid0, live, x7);
	x10 = Z2;
	x11 = 0u32;
	loop {
		let t7 = splat(x11);
		let t8 = clt_r(t7, x9);
		let t9 = t8 & live;
		if !any(&t9) { break; }
		let t10 = x6 + splat64(400u32.wrapping_add(4u32.wrapping_mul(x11)) as u64);
		let t11: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x11)) as u64) as u64 as usize));
		let t12 = ldj_u32(|j| (t11[j] as *const u8) as *const u8);
		x10 = x10 + t12;
		let t13 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	let t14 = splat(4u32);
	let t15 = t14 * x9;
	let t16 = splat(400u32);
	let t17 = t16 + t15;
	let t18: R<2> = lo(t17);
	let t19 = x6 + cat_w(t18, Z2);
	sta_u32(t19, live, x10);
	res = x9;
	return res;
}

/// `consolidate_place_items_n`.
pub(super) unsafe fn ie54d930e748092a1(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6_36 = Z2;
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i85bc70d2d1fc67db(l, lid0, live, t3, t4);
	let t6 = ie013b1464237841f(l, lid0, live, t5, x6_36);
	let t7 = splat64(arg0 as usize as u64);
	let t8 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t7, t8);
	let t9 = addrs_w(x8, live);
	let t10 = ie237a1a96c1a4737(l, lid0, live, t6.as_ptr() as *const u8, 0u32);
	let mut t11 = Z2;
	let t12 = live & t10;
	let t13 = live & !t10;
	{
		let t14 = Z2;
		t11 = bsl_r(t12, t14, t11);
	}
	if any(&t13) {
		let t15 = ix_on(t13, t1);
		let t16 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(12u64 as usize) as *const u8, t15, 64);
		t11 = bsl_r(t13, t16, t11);
	}
	res = t11;
	return res;
}

/// `merge_places_items_n`.
pub(super) unsafe fn ie60ead38163c4ae4(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i85bc70d2d1fc67db(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = ie013b1464237841f(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = ie237a1a96c1a4737(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = Z2;
	let t13 = live & t11;
	let t14 = live & !t11;
	{
		let t15 = Z2;
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16: R<2>;
		let t17 = bits(&t14);
		if t17.count_ones() <= 2 {
			let mut t18 = [0u32; 8];
			let mut t19 = t17;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20: *const u8 = ((t7.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
				let t21 = i09079509f58307b1(l, lid0, splat(u32::MAX), t20);
				t18[j] = t21;
			}
			t16 = regs2(t18);
		} else {
			t16 = i64061235876550ca(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		}
		let t22 = i57cae44a7d4446b8(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t23 = ix_on(t14, t4);
		let t24 = ld_u32((t22.as_ptr() as *const u8) as *const u8, t23, 184);
		let t25: R<2>;
		let t26 = bits(&t14);
		if t26.count_ones() <= 2 {
			let mut t27 = [0u32; 8];
			let mut t28 = t26;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29: *const u8 = ((t7.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
				let t30 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t29);
				t27[j] = t30;
			}
			t25 = regs2(t27);
		} else {
			t25 = i85c279888c4e1613(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		}
		let t31 = t24 * t25;
		let t32: R<2>;
		let t33 = bits(&t14);
		if t33.count_ones() <= 2 {
			let t34 = words2(t16);
			let t35 = words2(t31);
			let mut t36 = [0u32; 8];
			let mut t37 = t33;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = splat(t34[j]);
				let t39 = splat(t35[j]);
				let t40 = i82ac3939e193989a(l, lid0, splat(u32::MAX), t38, t39);
				t36[j] = vgetq_lane_u32::<0>(t40[0]);
			}
			t32 = regs2(t36);
		} else {
			t32 = i82ac3939e193989a(l, lid0, t14, t16, t31);
		}
		let t41 = i57cae44a7d4446b8(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t42 = ix_on(t14, t4);
		let t43 = ld_u32((t41.as_ptr() as *const u8) as *const u8, t42, 184);
		let t44 = i64bbb9076a6f9d24(l, lid0, t14, t0.as_ptr() as *const u8, 0u32, x8);
		let t45 = ix_on(t14, t4);
		let t46 = ld_u32((t44.as_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t45, 200);
		let t47 = splat(1u32);
		let t48 = t46 + t47;
		let t49 = t43 * t48;
		let t50: R<2>;
		let t51 = bits(&t14);
		if t51.count_ones() <= 2 {
			let t52 = words2(t32);
			let t53 = words2(t49);
			let mut t54 = [0u32; 8];
			let mut t55 = t51;
			while t55 != 0 {
				let j = t55.trailing_zeros() as usize;
				t55 &= t55 - 1;
				let t56 = splat(t52[j]);
				let t57 = splat(t53[j]);
				let t58 = i82ac3939e193989a(l, lid0, splat(u32::MAX), t56, t57);
				t54[j] = vgetq_lane_u32::<0>(t58[0]);
			}
			t50 = regs2(t54);
		} else {
			t50 = i82ac3939e193989a(l, lid0, t14, t32, t49);
		}
		t12 = bsl_r(t14, t50, t12);
	}
	res = t12;
	return res;
}

/// `phase_place`.
pub(super) unsafe fn ie62ee9a1abe67071(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<4>, x3: R<2>, x4: u32, x5: u32, arg8: *const u8) {
	let mut x9: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x7, mut x8, mut x10, mut x11, mut x14, mut x15, mut x16, mut x18, mut x12_0, mut x13_0, mut x12_4, mut x13_4] = [Z2; 12];
	let mut live = splat(u32::MAX);
	let t0 = iota(x1i);
	let t1 = ld_u64(x1b as *const u8, t0, 64);
	let t2 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t0, 64);
	let t3 = splat(4u32);
	let t4 = t3 * x3;
	let t5 = t2 + t4;
	let t6: R<2> = lo(t5);
	let t7 = t1 + cat_w(t6, Z2);
	x7 = lda_u32(t7, splat(u32::MAX));
	let t8 = ld_u64(x1b as *const u8, t0, 64);
	let t9 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t0, 64);
	let t10 = t3 * x3;
	let t11 = t9 + t10;
	let t12: R<2> = lo(t11);
	let t13 = t8 + cat_w(t12, Z2);
	x8 = lda_u32(t13, splat(u32::MAX));
	x9 = 0u32;
	loop {
		if !(x9 < 64u32) { break; }
		let t14 = splat(64u32);
		let t15 = x3 * t14;
		let t16 = splat(x9);
		let t17 = t15 + t16;
		let t18 = iota(x4);
		x10 = t17 + t18;
		let t19 = iota(x0i);
		let t20 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t19, 40);
		let t21 = clt_r(x10, t20);
		let t22 = iota(x4.wrapping_add(x9));
		let t23 = clt_r(t22, t14);
		let t24 = t23 & t21;
		let mut t25 = Z2;
		let t26 = !t24;
		if any(&t24) {
			let t27 = ix_on(t24, t0);
			let t28 = ld_u64(x1b as *const u8, t27, 64);
			let t29 = ix_on(t24, t0);
			let t30 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t29, 64);
			let t31 = t3 * x10;
			let t32 = t30 + t31;
			let t33: R<2> = lo(t32);
			let t34 = t28 + cat_w(t33, Z2);
			let t35 = lda_u32(t34, t24);
			t25 = bsl_r(t24, t35, t25);
		}
		{
			let t36 = splat(0i32 as u32);
			t25 = bsl_r(t26, t36, t25);
		}
		x11 = t25;
		let t37 = splat(0i32 as u32);
		let t38 = cne_r(x11, t37);
		let mut t39 = Z2;
		let t40 = !t38;
		{
			let t41 = splat(1u32);
			t39 = bsl_r(t38, t41, t39);
		}
		{
			let t42 = Z2;
			t39 = bsl_r(t40, t42, t39);
		}
		let t43 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t39, x4, x5, arg8);
		let t44 = iota(0u32);
		x12_0 = ld_u32((t43.as_ptr() as *const u8) as *const u8, t44, 8);
		x12_4 = ld_u32((t43.as_ptr() as *const u8).wrapping_add(4) as *const u8, t44, 8);
		let t45: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x11[r]), vreinterpretq_s32_u32(t37[r]))));
		let mut t46 = Z2;
		let t47 = !t45;
		{
			let t48 = splat(1u32);
			t46 = bsl_r(t45, t48, t46);
		}
		{
			let t49 = Z2;
			t46 = bsl_r(t47, t49, t46);
		}
		let t50 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t46, x4, x5, arg8);
		x13_0 = ld_u32((t50.as_ptr() as *const u8) as *const u8, t44, 8);
		x13_4 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(4) as *const u8, t44, 8);
		let t51 = cne_r(x11, t37);
		if any(&t51) {
			x14 = x7 + x12_0;
			x15 = x8 + x13_0;
			let t52 = ix_on(t51, t0);
			let t53 = ld_u64(x1b as *const u8, t52, 64);
			let t54 = ix_on(t51, t0);
			let t55 = ld_u64(x1b as *const u8, t54, 64);
			let t56 = ix_on(t51, t0);
			let t57 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t56, 64);
			let t58 = ix_on(t51, t0);
			let t59 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t58, 64);
			let t60: R<2>;
			let t61 = bits(&t51);
			if t61.count_ones() <= 2 {
				let t62 = words4(t55);
				let t63 = words2(t57);
				let t64 = words2(t59);
				let mut t65 = [0u32; 8];
				let mut t66 = t61;
				while t66 != 0 {
					let j = t66.trailing_zeros() as usize;
					t66 &= t66 - 1;
					let t67 = splat64((((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8) as usize as u64);
					let t68 = splat(12u32);
					let t69 = splat(t63[j]);
					let t70 = splat(t64[j]);
					let t71 = i7b686d80dd133358(l, lid0, splat(u32::MAX), t67, t68, t69, t70);
					t65[j] = vgetq_lane_u32::<0>(t71[0]);
				}
				t60 = regs2(t65);
			} else {
				let t72 = splat(12u32);
				t60 = i7b686d80dd133358(l, lid0, t51, t55, t72, t57, t59);
			}
			let t73 = t3 * x10;
			let t74 = t60 + t73;
			let t75: R<2> = lo(t74);
			let t76 = t53 + cat_w(t75, Z2);
			x16 = lda_u32(t76, t51);
			let t77 = ix_on(t51, t0);
			let t78 = ld_u64(x1b as *const u8, t77, 64);
			let t79 = ix_on(t51, t0);
			let t80 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t79, 64);
			let t81 = t3 * x14;
			let t82 = t80 + t81;
			let t83: R<2> = lo(t82);
			let t84 = t78 + cat_w(t83, Z2);
			sta_u32(t84, t51, x16);
			let t85: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x11[r]), vreinterpretq_s32_u32(t37[r]))));
			let mut t86 = Z2;
			let t87 = t51 & t85;
			let t88 = t51 & !t85;
			{
				let t89 = splat(1u32);
				t86 = bsl_r(t87, t89, t86);
			}
			{
				let t90 = splat(4294967295u32);
				t86 = bsl_r(t88, t90, t86);
			}
			let t91 = ix_on(t51, t0);
			let t92 = ld_u64(x1b as *const u8, t91, 64);
			let t93 = ix_on(t51, t0);
			let t94 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t93, 64);
			let t95 = t3 * x14;
			let t96 = t94 + t95;
			let t97: R<2> = lo(t96);
			let t98 = t92 + cat_w(t97, Z2);
			sta_u32(t98, t51, t86);
			let t99 = ix_on(t51, t0);
			let t100 = ld_u64(x1b as *const u8, t99, 64);
			let t101 = ix_on(t51, t0);
			let t102 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t101, 64);
			let t103 = t3 * x14;
			let t104 = t102 + t103;
			let t105: R<2> = lo(t104);
			let t106 = t100 + cat_w(t105, Z2);
			sta_u32(t106, t51, x15);
			let t107: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x11[r]), vreinterpretq_s32_u32(t37[r]))));
			let t108 = t51 & t107;
			if any(&t108) {
				x17 = 0u32;
				let t109: R<2>;
				let t110 = bits(&t108);
				if t110.count_ones() <= 2 {
					let mut t111 = [0u32; 8];
					let mut t112 = t110;
					while t112 != 0 {
						let j = t112.trailing_zeros() as usize;
						t112 &= t112 - 1;
						let t113 = i20fd5c7dce12d036(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
						t111[j] = t113;
					}
					t109 = regs2(t111);
				} else {
					t109 = i44320737b8ba6a8a(l, lid0, t108, x0b, x0i);
				}
				x18 = t109;
				let mut t114 = t108;
				loop {
					let t115 = splat(x17);
					let t116 = clt_r(t115, x18);
					t114 = t114 & t116;
					if !any(&t114) { break; }
					let t117: R<2>;
					let t118 = bits(&t114);
					if t118.count_ones() <= 2 {
						let t119 = words4(x2);
						let mut t120 = [0u32; 8];
						let mut t121 = t118;
						while t121 != 0 {
							let j = t121.trailing_zeros() as usize;
							t121 &= t121 - 1;
							let t122 = splat64((((t119[8 + j] as u64) << 32 | t119[j] as u64) as usize as *const u8) as usize as u64);
							let t123 = i7e9ddf756fd72bc6(l, lid0, splat(u32::MAX), t122);
							t120[j] = vgetq_lane_u32::<0>(t123[0]);
						}
						t117 = regs2(t120);
					} else {
						t117 = i7e9ddf756fd72bc6(l, lid0, t114, x2);
					}
					let t124 = splat(x17);
					let t125 = i426bb44b974f3d47(l, lid0, t114, x0b, x0i, x16, t124);
					i567485f0766ed501(l, lid0, t114, x2, t117, x15, x17, t125);
					let t126 = t114 & live;
					let t127 = x17;
					x17 = x17.wrapping_add(1u32);
				}
			}
		}
		x7 = x7 + x12_4;
		x8 = x8 + x13_4;
		x9 = x9.wrapping_add(x5);
	}
}

/// `layer_kills`.
pub(super) unsafe fn ie6bdfd49698c683c(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = ic9f4db246971c517(l, lid0, live, x0b, x0i, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = iota(x0i);
		let t5 = ix_on(live, t4);
		let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 64);
		let t7: R<2>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let t9 = words4(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = splat64((((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8) as usize as u64);
				let t13 = ied1a1717c6a5b3c8(l, lid0, splat(u32::MAX), t12);
				t10[j] = vgetq_lane_u32::<0>(t13[0]);
			}
			t7 = regs2(t10);
		} else {
			t7 = ied1a1717c6a5b3c8(l, lid0, live, t6);
		}
		let t14 = ix_on(live, t4);
		let t15 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t14, 64);
		let t16: R<4>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let t18 = words4(t15);
			let t19 = words2(x3);
			let mut t20 = [0u32; 16];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = splat64((((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8) as usize as u64);
				let t23 = splat(t19[j]);
				let t24 = splat(5u32);
				let t25 = ifae7371b4c1011fc(l, lid0, splat(u32::MAX), t22, t23, t24);
				t20[j] = vgetq_lane_u32::<0>(t25[0]);
				t20[8 + j] = vgetq_lane_u32::<0>(t25[2]);
			}
			t16 = regs4(t20);
		} else {
			let t26 = splat(5u32);
			t16 = ifae7371b4c1011fc(l, lid0, live, t15, x3, t26);
		}
		let t27: R<2> = lo(t16);
		x4 = t7 + t27;
		let t28 = ix_on(live, t4);
		let t29 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t28, 64);
		let t30: R<4>;
		let t31 = bits(&live);
		if t31.count_ones() <= 2 {
			let t32 = words4(t29);
			let t33 = words2(x3);
			let mut t34 = [0u32; 16];
			let mut t35 = t31;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				let t36 = splat64((((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8) as usize as u64);
				let t37 = splat(t33[j]);
				let t38 = splat(3u32);
				let t39 = ifae7371b4c1011fc(l, lid0, splat(u32::MAX), t36, t37, t38);
				t34[j] = vgetq_lane_u32::<0>(t39[0]);
				t34[8 + j] = vgetq_lane_u32::<0>(t39[2]);
			}
			t30 = regs4(t34);
		} else {
			let t40 = splat(3u32);
			t30 = ifae7371b4c1011fc(l, lid0, live, t29, x3, t40);
		}
		x5 = lo(t30);
		x6 = x4;
		x7 = x4 + x5;
		let mut t41 = live;
		loop {
			let t42 = clt_r(x6, x7);
			t41 = t41 & t42;
			if !any(&t41) { break; }
			let t43 = x6 + x7;
			x8 = R(core::array::from_fn(|r| vshlq_u32(t43[r], vdupq_n_s32(-1))));
			let t44 = ix_on(t41, t4);
			let t45 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t44, 64);
			ieed7a9f8320a919b(l, lid0, t41, t45, 1u32);
			let t46 = ix_on(t41, t4);
			let t47 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t46, 64);
			let t48: R<4>;
			let t49 = bits(&t41);
			if t49.count_ones() <= 2 {
				let t50 = words4(t47);
				let t51 = words2(x8);
				let mut t52 = [0u32; 16];
				let mut t53 = t49;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = splat64((((t50[8 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8) as usize as u64);
					let t55 = splat(t51[j]);
					let t56 = splat(1u32);
					let t57 = ifae7371b4c1011fc(l, lid0, splat(u32::MAX), t54, t55, t56);
					t52[j] = vgetq_lane_u32::<0>(t57[0]);
					t52[8 + j] = vgetq_lane_u32::<0>(t57[2]);
				}
				t48 = regs4(t52);
			} else {
				let t58 = splat(1u32);
				t48 = ifae7371b4c1011fc(l, lid0, t41, t47, x8, t58);
			}
			let t59: R<2> = lo(t48);
			let t60 = clt_r(t59, x2);
			let t61 = t41 & t60;
			{
				let t62 = splat(1u32);
				let t63 = x8 + t62;
				x6 = bsl_r(t61, t63, x6);
			}
			let t64 = t41 & !t60;
			{
				x7 = bsl_r(t64, x8, x7);
			}
		}
		let t65 = x4 + x5;
		let t66 = clt_r(x6, t65);
		let t67 = live & t66;
		let mut t68: R<2> = t66;
		if any(&t67) {
			let t69 = ix_on(t67, t4);
			let t70 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t69, 64);
			let t71: R<4>;
			let t72 = bits(&t67);
			if t72.count_ones() <= 2 {
				let t73 = words4(t70);
				let t74 = words2(x6);
				let mut t75 = [0u32; 16];
				let mut t76 = t72;
				while t76 != 0 {
					let j = t76.trailing_zeros() as usize;
					t76 &= t76 - 1;
					let t77 = splat64((((t73[8 + j] as u64) << 32 | t73[j] as u64) as usize as *const u8) as usize as u64);
					let t78 = splat(t74[j]);
					let t79 = splat(1u32);
					let t80 = ifae7371b4c1011fc(l, lid0, splat(u32::MAX), t77, t78, t79);
					t75[j] = vgetq_lane_u32::<0>(t80[0]);
					t75[8 + j] = vgetq_lane_u32::<0>(t80[2]);
				}
				t71 = regs4(t75);
			} else {
				let t81 = splat(1u32);
				t71 = ifae7371b4c1011fc(l, lid0, t67, t70, x6, t81);
			}
			let t82: R<2> = lo(t71);
			let t83 = ceq_r(t82, x2);
			t68 = bsl_r(t67, t83, t68);
		}
		res = bsl_r(live, t68, res);
		live = live & !live;
	}
	res
}

/// `sk_few_remove`.
pub(super) unsafe fn ie6c97e72967b7c24(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>) -> R<4> {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = x0 + splat64(16u64);
		let t2 = lda_u64(t1, t0);
		let t3 = lt64(splat64(x3 as u64), t2);
		t0 = t0 & t3;
		if !any(&t0) { break; }
		let mut t4 = Z2;
		let t5 = x0 + splat64(1360u64);
		let t6 = t5 + splat64((x3 as u64).wrapping_mul(16u64));
		let t7 = t6 + splat64(0u64.wrapping_mul(8u64));
		let t8 = lda_u64(t7, t0);
		let t9 = ne64(t8, x1);
		let t10 = t9 & t0;
		if any(&t10) {
			t4 = t4 | t0;
		}
		let t11: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t4[r])));
		if any(&t11) {
			let t12 = x0 + splat64(1360u64);
			let t13 = t12 + splat64((x3 as u64).wrapping_mul(16u64));
			let t14 = t13 + splat64(1u64.wrapping_mul(8u64));
			let t15 = lda_u64(t14, t0);
			let t16 = ge64s(splat64(0i64 as u64), t15);
			let t17 = t16 & t0;
			if any(&t17) {
				let t18 = splat64(((-1i32) as i64) as u64);
				res = bsl_w(t0, t18, res);
				live = live & !t0;
			}
			let t19: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t4[r])));
			if any(&t19) {
				let t20 = x0 + splat64(1360u64);
				let t21 = t20 + splat64((x3 as u64).wrapping_mul(16u64));
				let t22 = t21 + splat64(1u64.wrapping_mul(8u64));
				let t23 = lda_u64(t22, t0);
				let t24 = t23 - x2;
				let t25 = lt64s(splat64(0i64 as u64), t24);
				let mut t26 = Z4;
				let t27 = t0 & t25;
				let t28 = t0 & !t25;
				{
					let t29 = x0 + splat64(1360u64);
					let t30 = t29 + splat64((x3 as u64).wrapping_mul(16u64));
					let t31 = t30 + splat64(1u64.wrapping_mul(8u64));
					let t32 = lda_u64(t31, t27);
					let t33 = t32 - x2;
					t26 = bsl_w(t27, t33, t26);
				}
				{
					let t34 = splat64(0i64 as u64);
					t26 = bsl_w(t28, t34, t26);
				}
				let t35 = x0 + splat64(1360u64);
				let t36 = t35 + splat64((x3 as u64).wrapping_mul(16u64));
				let t37 = t36 + splat64(1u64.wrapping_mul(8u64));
				sta_u64(t37, t0, t26);
				let t38 = x0 + splat64(1360u64);
				let t39 = t38 + splat64((x3 as u64).wrapping_mul(16u64));
				let t40 = t39 + splat64(1u64.wrapping_mul(8u64));
				let t41 = lda_u64(t40, t0);
				res = bsl_w(t0, t41, res);
				live = live & !t0;
			}
		}
		let t42 = t0 & live;
		let t43 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t44 = splat64(((-1i32) as i64) as u64);
		res = bsl_w(live, t44, res);
		return res;
	}
	res
}

/// `consolidate_pscan_inner`.
pub(super) unsafe fn ie70c32c9d94e8ce9(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x11, mut x13] = [Z2; 2];
	let mut x17 = Z4;
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x11 = t0;
	x12 = i7b4ee6ed0a185912(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<2> = t6;
			if any(&t7) {
				let t9: R<2>;
				let t10 = bits(&t7);
				if t10.count_ones() <= 2 {
					let mut t11 = [0u32; 8];
					let mut t12 = t10;
					while t12 != 0 {
						let j = t12.trailing_zeros() as usize;
						t12 &= t12 - 1;
						let t13 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
						t11[j] = if t13 { u32::MAX } else { 0 };
					}
					t9 = regs2(t11);
				} else {
					let t14 = ia64281cdbdba3f28(l, lid0, t7, arg5);
					t9 = splat(if t14 { u32::MAX } else { 0 });
				}
				t8 = bsl_r(t7, t9, t8);
			}
			let mut t15 = Z2;
			let t16 = t4 & t8;
			let t17 = t4 & !t8;
			{
				let t18 = splat(1u32);
				t15 = bsl_r(t16, t18, t15);
			}
			{
				t15 = bsl_r(t17, t0, t15);
			}
			let t19 = bits(&t4);
			if t19 != 0 {
			    let j = 31 - t19.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t15)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t20 = i8054ef426f3d5374(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t21 = splat64(arg0 as usize as u64);
	let t22 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t23 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t21, t22);
	let t24 = iota(0u32);
	let t25 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
	let t26 = ie013b1464237841f(l, lid0, splat(u32::MAX), t23, t25);
	let t27 = splat64(arg0 as usize as u64);
	let t28 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t27, t28);
	let t29 = addrs_w(x17, splat(u32::MAX));
	let t30 = splat64(arg0 as usize as u64);
	let t31 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t32 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t30, t31);
	let t33 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
	let t34 = i57cae44a7d4446b8(l, lid0, splat(u32::MAX), t20.as_ptr() as *const u8, 0u32);
	let t35 = ld_u32((t34.as_ptr() as *const u8) as *const u8, t24, 184);
	let t36 = i85c279888c4e1613(l, lid0, splat(u32::MAX), t26.as_ptr() as *const u8, 0u32);
	let t37 = t35 * t36;
	let t38 = iabc79fb61febd41e(l, lid0, splat(u32::MAX), t32, t33, t37);
	i550b4578c8b86582(l, lid0, t26.as_ptr() as *const u8, 0u32, x17, x9, x10, arg8, arg5);
	ia83b9cd9bce2899a(l, lid0, t26.as_ptr() as *const u8, 0u32, t38.as_ptr() as *const u8, 0u32, x9, x10, arg8_x7);
}

/// `room_of_room_of_inner`.
pub(super) unsafe fn ie73294b5ccea00b6(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x19: [R<4>; 8] = [Z4; 8];
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x21: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let [mut x11, mut x13, mut x22, mut x23] = [Z2; 4];
	let [mut x15, mut x16, mut x17, mut x18, mut x20, mut x27] = [Z4; 6];
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x11 = t0;
	x12 = i7b4ee6ed0a185912(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<2> = t6;
			if any(&t7) {
				let t9: R<2>;
				let t10 = bits(&t7);
				if t10.count_ones() <= 2 {
					let mut t11 = [0u32; 8];
					let mut t12 = t10;
					while t12 != 0 {
						let j = t12.trailing_zeros() as usize;
						t12 &= t12 - 1;
						let t13 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
						t11[j] = if t13 { u32::MAX } else { 0 };
					}
					t9 = regs2(t11);
				} else {
					let t14 = ia64281cdbdba3f28(l, lid0, t7, arg5);
					t9 = splat(if t14 { u32::MAX } else { 0 });
				}
				t8 = bsl_r(t7, t9, t8);
			}
			let mut t15 = Z2;
			let t16 = t4 & t8;
			let t17 = t4 & !t8;
			{
				let t18 = splat(1u32);
				t15 = bsl_r(t16, t18, t15);
			}
			{
				t15 = bsl_r(t17, t0, t15);
			}
			let t19 = bits(&t4);
			if t19 != 0 {
			    let j = 31 - t19.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t15)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t20 = splat64(arg0 as usize as u64);
	let t21 = splat((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x15 = ia3e80698c8502d14(l, lid0, splat(u32::MAX), t20, t21);
	let t22 = addrs_w(x15, splat(u32::MAX));
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = ia3e80698c8502d14(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x16, splat(u32::MAX));
	let t26 = splat64(arg0 as usize as u64);
	let t27 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = ia3e80698c8502d14(l, lid0, splat(u32::MAX), t26, t27);
	let t28 = addrs_w(x17, splat(u32::MAX));
	let t29 = splat64(arg0 as usize as u64);
	let t30 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = ia3e80698c8502d14(l, lid0, splat(u32::MAX), t29, t30);
	let t31 = addrs_w(x18, splat(u32::MAX));
	let t32 = splat64(0u64);
	x20 = t32;
	x21 = 0u32;
	loop {
		if !(x21 < 8u32) { break; }
		let t33 = (x21 as u64).wrapping_mul(8u64) as usize / 8;
		x19[t33] = t32;
		let t34 = x21;
		x21 = x21.wrapping_add(1u32);
	}
	x22 = i38bc0e7bb907f6f2(l, lid0, splat(u32::MAX), x16);
	x23 = i42e747b7a081e899(l, lid0, splat(u32::MAX), x17);
	x24 = x9;
	let mut t35 = live;
	loop {
		let t36 = iota(x24);
		let t37 = clt_r(t36, x22);
		t35 = t35 & t37;
		if !any(&t35) { break; }
		let t38: R<4>;
		let t39 = bits(&t35);
		if t39.count_ones() <= 2 {
			let t40 = words4(x16);
			let mut t41 = [0u32; 16];
			let mut t42 = t39;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				let t43 = splat64((((t40[8 + j] as u64) << 32 | t40[j] as u64) as usize as *const u8) as usize as u64);
				let t44 = splat(x24.wrapping_add(j as u32));
				let t45 = i5746d1522e15dae0(l, lid0, splat(u32::MAX), t43, t44);
				t41[j] = vgetq_lane_u32::<0>(t45[0]);
				t41[8 + j] = vgetq_lane_u32::<0>(t45[2]);
			}
			t38 = regs4(t41);
		} else {
			t38 = i5746d1522e15dae0(l, lid0, t35, x16, t36);
		}
		let t46: R<2> = lo(t38);
		ife7e226d490039c4(l, lid0, t35, x15, t46, &mut x19);
		let t47 = t35 & live;
		x24 = x24.wrapping_add(x10);
	}
	x25 = x9;
	let mut t48 = live;
	loop {
		let t49 = iota(x25);
		let t50 = clt_r(t49, x23);
		t48 = t48 & t50;
		if !any(&t48) { break; }
		let t51: R<2>;
		let t52 = bits(&t48);
		if t52.count_ones() <= 2 {
			let t53 = words4(x17);
			let mut t54 = [0u32; 8];
			let mut t55 = t52;
			while t55 != 0 {
				let j = t55.trailing_zeros() as usize;
				t55 &= t55 - 1;
				let t56 = splat64((((t53[8 + j] as u64) << 32 | t53[j] as u64) as usize as *const u8) as usize as u64);
				let t57 = splat(x25.wrapping_add(j as u32));
				let t58 = i9523f051a5e320bb(l, lid0, splat(u32::MAX), arg0, t56, t57);
				t54[j] = vgetq_lane_u32::<0>(t58[0]);
			}
			t51 = regs2(t54);
		} else {
			t51 = i9523f051a5e320bb(l, lid0, t48, arg0, x17, t49);
		}
		let t59: R<2> = lo(t51);
		let t60 = x20 + cat_w(t59, Z2);
		x20 = bsl_w(t48, t60, x20);
		let t61 = t48 & live;
		x25 = x25.wrapping_add(x10);
	}
	x20 = i0dea0a9cf780e39b(l, lid0, 0u32, x20, x9, x10, arg8);
	x26 = 0u32;
	loop {
		if !(x26 < 8u32) { break; }
		let t62 = (x26 as u64).wrapping_mul(8u64) as usize / 8;
		x27 = i0dea0a9cf780e39b(l, lid0, 0u32, x19[t62], x9, x10, arg8);
		if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
		} else {
			let t63 = iota(x9);
			let t64 = ceq_r(t63, t0);
			let t65 = live & t64;
			{
				let t66 = x27 + x20;
				let t67 = x18 + splat64(320u32.wrapping_add(8u32.wrapping_mul(x26)) as u64);
				let t68: [usize; 8] = core::array::from_fn(|j| t31[j].wrapping_add((320u32.wrapping_add(8u32.wrapping_mul(x26)) as u64) as u64 as usize));
				sta_u64(t67, t65, t66);
			}
		}
		let t69 = x26;
		x26 = x26.wrapping_add(1u32);
	}
}

/// `merge_ranks_items_inner`.
pub(super) unsafe fn ie744052b7c4d991d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = idfebbdc45f830aac(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(7);
					let t13 = words2(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `probe_open`.
pub(super) unsafe fn ie7bfbd792eea0d6e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) {
	let mut x2: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut x7 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = addrs_w(x0, live);
	let t1 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t2 = i4f33b62979af996e(l, lid0, live, t1, x1);
	let t3 = x0 + splat64(8u64);
	let t4: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	let t5 = words4(t3);
	let t6 = words2(live);
	for j in 0..8 { if t6[j] != 0 { core::ptr::copy(((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)), (((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8) as *mut u8, 64); } }
	let t7 = x0 + splat64(84u64);
	let t8: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(84u64 as u64 as usize));
	sta_u32(t7, live, x1);
	let t9 = iota(0u32);
	let t10 = ix_on(live, t9);
	let t11 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t10, 64);
	let t12 = x0 + splat64(88u64);
	let t13: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(88u64 as u64 as usize));
	sta_u32(t12, live, t11);
	let t14 = ix_on(live, t9);
	let t15 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t14, 64);
	let t16 = x0 + splat64(104u64);
	let t17: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(104u64 as u64 as usize));
	sta_u32(t16, live, t15);
	let t18 = ix_on(live, t9);
	let t19 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t18, 64);
	let t20 = x0 + splat64(108u64);
	let t21: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(108u64 as u64 as usize));
	sta_u32(t20, live, t19);
	let t22 = x0 + splat64(96u64);
	let t23: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(96u64 as u64 as usize));
	let t24 = splat(2u32);
	sta_u32(t22, live, t24);
	let t25 = ix_on(live, t9);
	let t26 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t25, 64);
	let t27 = ix_on(live, t9);
	let t28 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t27, 64);
	let t29 = ceq_r(t26, t28);
	let t30 = live & t29;
	{
		live = live & !t30;
	}
	if any(&live) {
		let t31 = ix_on(live, t9);
		let t32 = ld_u64((t2.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t31, 64);
		let t33 = t32 + splat64(0u64);
		let t34 = lda_u8(t33, live);
		let t35 = x0 + splat64(92u64);
		let t36: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(92u64 as u64 as usize));
		let t37 = ldj_u32(|j| (t36[j] as *const u8) as *const u8);
		let t38 = ceq_r(t34, t37);
		let t39 = live & t38;
		if any(&t39) {
			let t40 = ix_on(t39, t9);
			x3 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t40, 64);
			let t41 = ix_on(t39, t9);
			x4 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t41, 64);
			let mut t42 = t39;
			loop {
				let t43 = clt_r(x3, x4);
				t42 = t42 & t43;
				if !any(&t42) { break; }
				let t44 = x3 + x4;
				x5 = R(core::array::from_fn(|r| vshlq_u32(t44[r], vdupq_n_s32(-1))));
				let t45 = x0 + splat64(92u64);
				let t46: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(92u64 as u64 as usize));
				let t47 = ldj_u32(|j| (t46[j] as *const u8) as *const u8);
				let t48 = i71591a01e8273231(l, lid0, t42, t2.as_ptr() as *const u8, 0u32, x5, t47);
				let t49 = x0 + splat64(72u64);
				let t50: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(72u64 as u64 as usize));
				let t51 = ldj_u64(|j| (t50[j] as *const u8) as *const u8);
				let t52 = lt64s(t48, t51);
				let t53 = t42 & t52;
				{
					let t54 = splat(1u32);
					let t55 = x5 + t54;
					x3 = bsl_r(t53, t55, x3);
				}
				let t56 = t42 & !t52;
				{
					x4 = bsl_r(t56, x5, x4);
				}
			}
			let t57 = x0 + splat64(96u64);
			let t58: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(96u64 as u64 as usize));
			let t59 = Z2;
			sta_u32(t57, t39, t59);
			let t60 = x0 + splat64(104u64);
			let t61: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(104u64 as u64 as usize));
			sta_u32(t60, t39, x3);
			live = live & !t39;
		}
		if any(&live) {
			let t62 = x0 + splat64(92u64);
			let t63: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(92u64 as u64 as usize));
			let t64 = ldj_u32(|j| (t63[j] as *const u8) as *const u8);
			x6 = i44bfea0578488668(l, lid0, live, t2.as_ptr() as *const u8, 0u32, t64);
			let t65 = splat(4294967295u32);
			let t66 = ceq_r(x6, t65);
			let t67 = live & t66;
			{
				live = live & !t67;
			}
			if any(&live) {
				let t68 = ix_on(live, t9);
				let t69 = ld_u64((t2.as_ptr() as *const u8) as *const u8, t68, 64);
				let t70 = ix_on(live, t9);
				let t71 = ld_u64((t2.as_ptr() as *const u8) as *const u8, t70, 64);
				let t72 = x0 + splat64(72u64);
				let t73: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(72u64 as u64 as usize));
				let t74 = ldj_u64(|j| (t73[j] as *const u8) as *const u8);
				let t75 = splat64(2611923443488327891u64);
				let t76 = i06d6c318889a1118(l, lid0, live, t71, 0u64, t75, t74);
				x7 = i37c083f6b0f441a1(l, lid0, live, t69, 0u64, x6, t76);
				let t77 = x0 + splat64(96u64);
				let t78: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(96u64 as u64 as usize));
				let t79 = splat(1u32);
				sta_u32(t77, live, t79);
				let t80 = x0 + splat64(100u64);
				let t81: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(100u64 as u64 as usize));
				sta_u32(t80, live, x6);
				let t82 = shr64(x7, 32u64 as u32);
				let t83: R<2> = lo(t82);
				let t84 = x0 + splat64(104u64);
				let t85: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(104u64 as u64 as usize));
				sta_u32(t84, live, t83);
				let t86 = x0 + splat64(104u64);
				let t87: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(104u64 as u64 as usize));
				let t88 = ldj_u32(|j| (t87[j] as *const u8) as *const u8);
				let t89: R<2> = lo(x7);
				let t90 = t88 + t89;
				let t91 = x0 + splat64(108u64);
				let t92: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(108u64 as u64 as usize));
				sta_u32(t91, live, t90);
			}
		}
	}
}

/// `consolidate_xpasses_more`.
pub(super) unsafe fn ie8e0a1c6127c5a04(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x9, mut x10] = [Z2; 2];
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i85bc70d2d1fc67db(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = ie013b1464237841f(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = ie237a1a96c1a4737(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let t12 = t11 & live;
	if any(&t12) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t13 = ix_on(live, t4);
	let t14 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t13, 64);
	let t15 = i64061235876550ca(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let t16 = splat(24u32);
	x9 = iec7ee5e1367fbc14(l, lid0, live, t14, t16, t15);
	let t17 = ix_on(live, t4);
	let t18 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t17, 64);
	let t19 = i57cae44a7d4446b8(l, lid0, live, t0.as_ptr() as *const u8, 0u32);
	let t20 = ix_on(live, t4);
	let t21 = ld_u32((t19.as_ptr() as *const u8) as *const u8, t20, 184);
	let t22 = i85c279888c4e1613(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let t23 = t21 * t22;
	let t24 = splat(32u32);
	x10 = iec7ee5e1367fbc14(l, lid0, live, t18, t24, t23);
	res = x9 | x10;
	return res;
}

/// `shape_ix_kind`.
#[inline]
pub(super) unsafe fn ie9863a6d6cb49d5e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(64u32.wrapping_add(x1.wrapping_mul(16u32)) as u64);
	res = lda_u32(t0, live);
	return res;
}

/// `drop_part`.
pub(super) unsafe fn ie9a40efacb8c668a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32, x2: R<4>, x3: R<4>, x4: R<2>, x5: i32) -> R<2> {
	let mut x6: [R<2>; 65] = [Z2; 65];
	let mut x7: [R<2>; 65] = [Z2; 65];
	let mut x9: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x8, mut x11, mut x13, mut x10_0, mut x10_4] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x8 = Z2;
	x9 = 0u32;
	loop {
		if !(x9 < x1) { break; }
		let t0 = i6e4a4cd497ad848f(l, lid0, live, x0b.wrapping_add((x9 as u64).wrapping_mul(64u64) as usize), x0i, x2);
		let t1 = iota(0u32);
		let t2 = ix_on(live, t1);
		x10_0 = ld_u32((t0.as_ptr() as *const u8) as *const u8, t2, 8);
		let t3 = ix_on(live, t1);
		x10_4 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(4) as *const u8, t3, 8);
		let t4 = (x9 as u64).wrapping_mul(4u64) as usize / 4;
		x6[t4] = bsl_r(live, x10_0, x6[t4]);
		let t5 = (x9 as u64).wrapping_mul(4u64) as usize / 4;
		x7[t5] = bsl_r(live, x10_4, x7[t5]);
		let t6 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let mut t7 = live;
	loop {
		let t8 = splat(if true { u32::MAX } else { 0 });
		t7 = t7 & t8;
		if !any(&t7) { break; }
		let mut t9 = Z2;
		let t10 = splat(4294967295u32);
		x11 = t10;
		x12 = 0u32;
		loop {
			if !(x12 < x1) { break; }
			let t11 = (x12 as u64).wrapping_mul(4u64) as usize / 4;
			let t12 = (x12 as u64).wrapping_mul(4u64) as usize / 4;
			let t13 = clt_r(x6[t11], x7[t12]);
			let t14 = t7 & t13;
			let mut t15: R<2> = t13;
			if any(&t14) {
				let t16 = ceq_r(x11, t10);
				let t17 = t14 & !t16;
				let mut t18: R<2> = t16;
				if any(&t17) {
					let t19 = (x12 as u64).wrapping_mul(4u64) as usize / 4;
					let t20 = iota(x0i);
					let t21: R<2> = R(core::array::from_fn(|r| vmulq_u32(t20[r], vdupq_n_u32(4160))));
					let t22: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t20[r], vdupq_n_u32(4160))));
					let t23 = cat_w(lo(t21), lo(t22));
					let t24 = splat64(x0b as usize as u64) + t23;
					let t25 = cat_w(lo(t24), hi(t24));
					let t26: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<6>(x11[r])));
					let t27: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<26>(x11[r])));
					let t28 = cat_w(t26, t27);
					let t29 = t25 + t28;
					let t30: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r])));
					let t31: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r])));
					let t32 = cat_w(t30, t31);
					let t33: [u32; 8] = words2(t17);
					let t34: [u32; 8] = core::array::from_fn(|j| if t33[j] != 0 { let e = words2(lo(t32))[j] / 4; assert!(e < 65); e } else { 0 });
					let t35 = regs2(core::array::from_fn(|j| *(x6.as_ptr() as *const u32).add(t34[j] as usize * 8 + j)));
					let t36 = i576caa96093a4a3e(l, lid0, t17, x0b.wrapping_add((x12 as u64).wrapping_mul(64u64) as usize), x0i, x6[t19], t29, t35);
					t18 = bsl_r(t17, t36, t18);
				}
				t15 = bsl_r(t14, t18, t15);
			}
			let t37 = t7 & t15;
			{
				let t38 = splat(x12);
				x11 = bsl_r(t37, t38, x11);
			}
			let t39 = x12;
			x12 = x12.wrapping_add(1u32);
		}
		let t40 = ceq_r(x11, t10);
		let t41 = t7 & t40;
		{
			res = bsl_r(t41, x8, res);
			live = live & !t41;
		}
		let t42: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t7[r], live[r]), t9[r])));
		if any(&t42) {
			let t43: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r])));
			let t44: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r])));
			let t45 = cat_w(t43, t44);
			let t46: [u32; 8] = words2(t42);
			let t47: [u32; 8] = core::array::from_fn(|j| if t46[j] != 0 { let e = words2(lo(t45))[j] / 4; assert!(e < 65); e } else { 0 });
			let t48 = regs2(core::array::from_fn(|j| *(x6.as_ptr() as *const u32).add(t47[j] as usize * 8 + j)));
			let t49 = t48;
			let t50 = splat(1u32);
			let t51 = t48 + t50;
			let t52: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r])));
			let t53: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r])));
			let t54 = cat_w(t52, t53);
			let t55: [u32; 8] = words2(t42);
			let t56: [u32; 8] = core::array::from_fn(|j| if t55[j] != 0 { let e = words2(lo(t54))[j] / 4; assert!(e < 65); e } else { 0 });
			let t57: [u32; 8] = words2(t42);
			let t58 = words2(t51);
			for j in 0..8 { if t57[j] != 0 { for h in 0..1 { *(x6.as_mut_ptr() as *mut u32).add(t56[j] as usize * 8 + h * 8 + j) = t58[h * 8 + j]; } } }
			x13 = t49;
			let t59 = i7dc8bdaa2fb52037(l, lid0, t42, x0b, x0i, x11, x2, x13);
			let t60 = t42 & t59;
			if any(&t60) {
				t9 = t9 | t60;
			}
			let t61: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t42[r], live[r]), t9[r])));
			if any(&t61) {
				let t62 = ne64(x3, splat64(0u64));
				let t63 = t62 & t61;
				if any(&t63) {
					x14 = 0u32;
					let mut t64 = t61;
					loop {
						let t65 = iota(x0i);
						let t66: R<2> = R(core::array::from_fn(|r| vmulq_u32(t65[r], vdupq_n_u32(4160))));
						let t67: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t65[r], vdupq_n_u32(4160))));
						let t68 = cat_w(lo(t66), lo(t67));
						let t69 = splat64(x0b as usize as u64) + t68;
						let t70 = cat_w(lo(t69), hi(t69));
						let t71: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<6>(x11[r])));
						let t72: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<26>(x11[r])));
						let t73 = cat_w(t71, t72);
						let t74 = t70 + t73;
						let t75 = t74 + splat64(44u64);
						let t76 = lda_u32(t75, t64);
						let t77 = splat(x14);
						let t78 = clt_r(t77, t76);
						t64 = t64 & t78;
						if !any(&t64) { break; }
						let t79 = x4 + x8;
						let t80: R<2> = R(core::array::from_fn(|r| vmulq_u32(t65[r], vdupq_n_u32(4160))));
						let t81: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t65[r], vdupq_n_u32(4160))));
						let t82 = cat_w(lo(t80), lo(t81));
						let t83 = splat64(x0b as usize as u64) + t82;
						let t84 = cat_w(lo(t83), hi(t83));
						let t85: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<6>(x11[r])));
						let t86: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<26>(x11[r])));
						let t87 = cat_w(t85, t86);
						let t88 = t84 + t87;
						let t89 = splat(x14);
						let t90 = icaf2e28603a1602e(l, lid0, t64, t88, x13, t89);
						let t91 = bits(&t64);
						if t91.count_ones() <= 2 {
							let t92 = words4(x3);
							let t93 = words2(t79);
							let t94 = words4(t90);
							let mut t95 = t91;
							while t95 != 0 {
								let j = t95.trailing_zeros() as usize;
								t95 &= t95 - 1;
								let t96 = splat64((((t92[8 + j] as u64) << 32 | t92[j] as u64) as usize as *const u8) as usize as u64);
								let t97 = splat(t93[j]);
								let t98 = splat64((((t94[8 + j] as u64) << 32 | t94[j] as u64) as i64) as u64);
								i38db9bbbc7b2a317(l, lid0, splat(u32::MAX), t96, t97, x14, t98);
							}
						} else {
							i38db9bbbc7b2a317(l, lid0, t64, x3, t79, x14, t90);
						}
						let t99 = t64 & live;
						let t100 = x14;
						x14 = x14.wrapping_add(1u32);
					}
					let t101 = x4 + x8;
					let t102 = bits(&t61);
					if t102.count_ones() <= 2 {
						let t103 = words4(x3);
						let t104 = words2(t101);
						let mut t105 = t102;
						while t105 != 0 {
							let j = t105.trailing_zeros() as usize;
							t105 &= t105 - 1;
							let t106 = splat64((((t103[8 + j] as u64) << 32 | t103[j] as u64) as usize as *const u8) as usize as u64);
							let t107 = splat(t104[j]);
							let t108 = splat(x5 as u32);
							ieb155301f9059575(l, lid0, splat(u32::MAX), t106, t107, t108);
						}
					} else {
						let t109 = splat(x5 as u32);
						ieb155301f9059575(l, lid0, t61, x3, t101, t109);
					}
				}
				let t110 = x8;
				x8 = x8 - t61;
			}
		}
		let t111 = t7 & live;
		t7 = t7 & live;
	}
	res
}

/// `span_len`.
pub(super) unsafe fn ie9d32d32f2cbad6b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	res = lda_u32(t3, live);
	return res;
}

/// `square_map_inner`.
pub(super) unsafe fn ie9e1c3fddb6b5fec(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let [mut x7, mut x9] = [Z2; 2];
	let [mut x10, mut x11, mut x12, mut x13] = [Z4; 4];
	let mut live = splat(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 3;
	x8 = i7b4ee6ed0a185912(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(8u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8: R<2>;
		let t9 = bits(&t6);
		if t9.count_ones() <= 2 {
			let mut t10 = [0u32; 8];
			let mut t11 = t9;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t10[j] = if t12 { u32::MAX } else { 0 };
			}
			t8 = regs2(t10);
		} else {
			let t13 = ia64281cdbdba3f28(l, lid0, t6, arg5);
			t8 = splat(if t13 { u32::MAX } else { 0 });
		}
		t7 = bsl_r(t6, t8, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t14 = splat64(arg0 as usize as u64);
		let t15 = splat((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x10 = ia3e80698c8502d14(l, lid0, live, t14, t15);
		let t16 = addrs_w(x10, live);
		let t17 = splat64(arg0 as usize as u64);
		let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = ia3e80698c8502d14(l, lid0, live, t17, t18);
		let t19 = addrs_w(x11, live);
		let t20 = x10 + splat64(328u64);
		let t21: [usize; 8] = core::array::from_fn(|j| t16[j].wrapping_add(328u64 as u64 as usize));
		x12 = ldj_u64(|j| (t21[j] as *const u8) as *const u8);
		let t22 = splat64(8u64) * x12;
		let t23 = splat64(16u64) + t22;
		let t24 = x11 + splat64(320u64);
		let t25: [usize; 8] = core::array::from_fn(|j| t19[j].wrapping_add(320u64 as u64 as usize));
		sta_u64(t24, live, t23);
		let t26 = x11 + splat64(328u64);
		let t27: [usize; 8] = core::array::from_fn(|j| t19[j].wrapping_add(328u64 as u64 as usize));
		sta_u64(t26, live, x12);
		let t28 = x10 + splat64(336u64);
		let t29: [usize; 8] = core::array::from_fn(|j| t16[j].wrapping_add(336u64 as u64 as usize));
		let t30: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<3>(x9[r])));
		let t31: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<29>(x9[r])));
		let t32 = cat_w(t30, t31);
		let t33 = t28 + t32;
		x13 = lda_u64(t33, live);
		let t34 = x13 * x13;
		let t35 = t34 * x13;
		let t36 = x11 + splat64(336u64);
		let t37: [usize; 8] = core::array::from_fn(|j| t19[j].wrapping_add(336u64 as u64 as usize));
		let t38: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<3>(x9[r])));
		let t39: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<29>(x9[r])));
		let t40 = cat_w(t38, t39);
		let t41 = t36 + t40;
		sta_u64(t41, live, t35);
	}
}

/// `named_blocks_named_blocks_items_n`.
#[inline]
pub(super) unsafe fn iea504be7be73463c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `stat_max`.
#[inline]
pub(super) unsafe fn iea78971b3326b1b8(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vdupq_n_s32(-10))));
	let t1 = splat(1u32);
	let t2 = t0 + t1;
	let t3 = splat(24u32);
	res = t3 * t2;
	return res;
}

/// `runs_diff`.
pub(super) unsafe fn ieb155301f9059575(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) {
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
}

/// `shape_ix_key`.
pub(super) unsafe fn ieb7c7d5648b11926(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<4>) -> R<2> {
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = 64u32.wrapping_add(x1.wrapping_mul(16u32));
	let t0 = x0 + splat64(x3.wrapping_add(4u32) as u64);
	x4 = lda_u32(t0, live);
	x5 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x5);
		let t3 = clt_r(t2, x4);
		t1 = t1 & t3;
		if !any(&t1) { break; }
		let t4 = x0 + splat64(x3.wrapping_add(8u32).wrapping_add(x5) as u64);
		let t5 = lda_u8(t4, t1);
		let t6 = x2 + splat64((x5 as u64).wrapping_mul(4u64));
		sta_u32(t6, t1, t5);
		let t7 = t1 & live;
		let t8 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `sk_ranks_begin`.
pub(super) unsafe fn iebaad2b65e66b48b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x1 = 0u32;
	loop {
		if !(x1 < 8192u32) { break; }
		let t0 = x0 + splat64(51536u64);
		let t1 = t0 + splat64((x1 as u64).wrapping_mul(4u64));
		let t2 = Z2;
		sta_u32(t1, live, t2);
		let t3 = x1;
		x1 = x1.wrapping_add(1u32);
	}
}

/// `consolidate_digests_items_n`.
pub(super) unsafe fn iebbc6b3d5dcc47c5(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6_36 = Z2;
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i85bc70d2d1fc67db(l, lid0, live, t3, t4);
	let t6 = ie013b1464237841f(l, lid0, live, t5, x6_36);
	let t7 = splat64(arg0 as usize as u64);
	let t8 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t7, t8);
	let t9 = addrs_w(x8, live);
	let t10 = ie237a1a96c1a4737(l, lid0, live, t6.as_ptr() as *const u8, 0u32);
	let mut t11 = Z2;
	let t12 = live & t10;
	let t13 = live & !t10;
	{
		let t14 = Z2;
		t11 = bsl_r(t12, t14, t11);
	}
	if any(&t13) {
		let t15: R<2>;
		let t16 = bits(&t13);
		if t16.count_ones() <= 2 {
			let mut t17 = [0u32; 8];
			let mut t18 = t16;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19: *const u8 = ((t6.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
				let t20 = i09079509f58307b1(l, lid0, splat(u32::MAX), t19);
				t17[j] = t20;
			}
			t15 = regs2(t17);
		} else {
			t15 = i64061235876550ca(l, lid0, t13, t6.as_ptr() as *const u8, 0u32);
		}
		let t21 = splat(64u32);
		let t22 = t15 + t21;
		let t23 = splat(1u32);
		let t24 = t22 - t23;
		let t25: R<2> = R(core::array::from_fn(|r| vshlq_u32(t24[r], vdupq_n_s32(-6))));
		t11 = bsl_r(t13, t25, t11);
	}
	res = t11;
	return res;
}

/// `delta_sort_again`.
pub(super) unsafe fn iec7ee5e1367fbc14(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2> = lo(x1);
	let t1 = x0 + cat_w(t0, Z2);
	x3 = lda_u32(t1, live);
	let t2 = cge_r(x3, x2);
	let t3 = t2 & live;
	if any(&t3) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t4 = splat(16u32);
	let t5 = t4 * x3;
	let t6: R<2> = lo(x1);
	let t7 = x0 + cat_w(t6, Z2);
	sta_u32(t7, live, t5);
	let t8 = splat(4u32);
	let t9 = x1 + t8;
	let t10: R<2> = lo(t9);
	let t11 = x0 + cat_w(t10, Z2);
	let t12 = lda_u32(t11, live);
	let t13 = splat(1u32);
	let t14 = t12 ^ t13;
	sta_u32(t11, live, t14);
	let t15 = t4 * x3;
	res = clt_r(t15, x2);
	return res;
}

/// `ord_place`.
pub(super) unsafe fn ieceb231d0c2fe3b9(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>) -> R<2> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z2; 10];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	x6 = x4 * t0;
	let mut t1x = [0u32; 8];
	let mut t1y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t1x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t1y.as_mut_ptr().add(4 * r), x6[r]); }
	for j in 0..8 { t1x[j] = (t1x[j] as u32).checked_div(t1y[j] as u32).unwrap_or(0) as u32; }
	let t2: R<2> = R([vld1q_u32(t1x.as_ptr().add(0)), vld1q_u32(t1x.as_ptr().add(4))]);
	x7 = t2 * x6;
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), x4[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	let t4: R<2> = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4))]);
	x8 = t4 * x4;
	let t5 = splat(4u32);
	let t6 = t5 * x5;
	let t7 = x2 + t6;
	let t8: R<2> = lo(t7);
	let t9 = x1 + cat_w(t8, Z2);
	x9 = lda_u32(t9, live);
	let t10 = x5 - x8;
	x10 = x7 + t10;
	let t11 = x3 - x7;
	let t12 = clt_r(t11, x6);
	let mut t13 = Z2;
	let t14 = live & t12;
	let t15 = live & !t12;
	{
		t13 = bsl_r(t14, x3, t13);
	}
	{
		let t16 = x7 + x6;
		t13 = bsl_r(t15, t16, t13);
	}
	x11 = t13;
	x12 = x7;
	let mut t17 = live;
	loop {
		let t18 = clt_r(x12, x11);
		t17 = t17 & t18;
		if !any(&t17) { break; }
		let mut t19 = Z2;
		let t20 = ceq_r(x12, x8);
		let t21 = t17 & t20;
		if any(&t21) {
			t19 = t19 | t21;
		}
		let t22: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t17[r], live[r]), t19[r])));
		if any(&t22) {
			x13 = x12;
			let t23 = x11 - x12;
			let t24 = clt_r(t23, x4);
			let mut t25 = Z2;
			let t26 = t22 & t24;
			let t27 = t22 & !t24;
			{
				t25 = bsl_r(t26, x11, t25);
			}
			{
				let t28 = x12 + x4;
				t25 = bsl_r(t27, t28, t25);
			}
			x14 = t25;
			let mut t29 = t22;
			loop {
				let t30 = clt_r(x13, x14);
				t29 = t29 & t30;
				if !any(&t29) { break; }
				let t31 = x13 + x14;
				x15 = R(core::array::from_fn(|r| vshlq_u32(t31[r], vdupq_n_s32(-1))));
				let t32 = t5 * x15;
				let t33 = x2 + t32;
				let t34: R<2> = lo(t33);
				let t35 = x1 + cat_w(t34, Z2);
				let t36 = lda_u32(t35, t29);
				let t37 = i14b6ba6f5f7e44b6(l, lid0, t29, x0b, x0i, t36, x9);
				let t38 = t29 & t37;
				{
					let t39 = splat(1u32);
					let t40 = x15 + t39;
					x13 = bsl_r(t38, t40, x13);
				}
				let t41 = t29 & !t37;
				{
					x14 = bsl_r(t41, x15, x14);
				}
			}
			let t42 = x13 - x12;
			let t43 = x10 + t42;
			x10 = bsl_r(t22, t43, x10);
		}
		let t44 = t17 & live;
		let t45 = x12 + x4;
		x12 = bsl_r(t44, t45, x12);
	}
	res = x10;
	return res;
}

/// `rel_start`.
#[inline]
pub(super) unsafe fn ied1a1717c6a5b3c8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	res = lda_u32(t0, live);
	return res;
}

/// `ix_ordered`.
pub(super) unsafe fn ied74c4a31b290486(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i2b170609c6dafd00(l, lid0, live, x0, x1, x2);
	let t1 = splat(4u32);
	let t2 = t0 + t1;
	let t3: R<2> = lo(t2);
	let t4 = x0 + cat_w(t3, Z2);
	let t5 = lda_u32(t4, live);
	let t6 = Z2;
	res = cne_r(t5, t6);
	return res;
}

/// `src_of`.
pub(super) unsafe fn iedefa7f9f3d1457f(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: bool) -> [[u8; 40]; 8] {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x4_0: *const u8 = core::ptr::null();
	let mut x5_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x5_8: u32 = 0;
	let mut x4_24: u32 = 0;
	let mut x4_28: u32 = 0;
	let mut x4_32: u32 = 0;
	let [mut x6, mut x4_36] = [Z2; 2];
	let [mut x4_8, mut x4_16] = [Z4; 2];
	let mut live = k;
	let mut res: [[u8; 40]; 8] = [[0u8; 40]; 8];
	if !any(&live) { return res; }
	x4_0 = arg0;
	if x3 {
		let t0 = splat64(arg0 as usize as u64);
		let t1 = splat((x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x4_8 = ia3e80698c8502d14(l, lid0, live, t0, t1);
		let t2 = addrs_w(x4_8, live);
		let t3 = x4_8 + splat64(344u64);
		let t4: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(344u64 as u64 as usize));
		x4_16 = t3;
		let t5 = addrs_w(x4_16, live);
		x4_32 = (x2 as *const u32).read_unaligned();
		x4_36 = ibac6f3f262721009(l, lid0, live, x4_8);
		x4_24 = 4294967295u32;
		x4_28 = 0u32;
		let mut t6 = [[0u8; 40]; 8];
		let t7 = words4(x4_8);
		let t8 = words4(x4_16);
		let t9 = words2(x4_36);
		for j in 0..8 { (t6[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t6[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8); (t6[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8); (t6[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24); (t6[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); (t6[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t6[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t9[j]); }
		for j in 0..8 { { res[j] = (((t6.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
		return res;
	}
	x5_0 = (x2 as *const u32).read_unaligned();
	x5_4 = (x2.wrapping_add(4) as *const u32).read_unaligned();
	x5_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x4_8 = splat64(0u64);
	let t10 = addrs_w(x4_8, live);
	x4_24 = x5_0;
	x4_28 = x5_4;
	x4_32 = x5_8;
	let t11 = splat64(arg0 as usize as u64);
	let t12 = splat(x5_0);
	let t13 = ia3e80698c8502d14(l, lid0, live, t11, t12);
	x4_16 = t13 + splat64(424u64);
	let t14 = addrs_w(x4_16, live);
	x4_36 = Z2;
	x6 = splat(x5_0);
	x7 = 0u32;
	loop {
		if !(x7 < x5_4) { break; }
		let t15 = splat64(arg0 as usize as u64);
		let t16 = i4f33b62979af996e(l, lid0, live, t15, x6);
		let t17 = iota(0u32);
		let t18 = ix_on(live, t17);
		let t19 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t18, 64);
		let t20 = ix_on(live, t17);
		let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t20, 64);
		let t22 = t19 - t21;
		let t23 = icead6929ba76b776(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t24 = t22 + t23;
		x4_36 = x4_36 + t24;
		let t25 = ix_on(live, t17);
		x6 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t25, 64);
		let t26 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let mut t27 = [[0u8; 40]; 8];
	let t28 = words4(x4_8);
	let t29 = words4(x4_16);
	let t30 = words2(x4_36);
	for j in 0..8 { (t27[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t27[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8); (t27[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8); (t27[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24); (t27[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); (t27[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t27[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t30[j]); }
	for j in 0..8 { { res[j] = (((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `runs_set`.
pub(super) unsafe fn iedffcc8985d70d1a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: u32, x3: R<4>) {
	let mut x4 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(472u32.wrapping_add(8u32.wrapping_mul(x2)) as u64);
	x4 = lda_u64(t0, live);
	let t1 = x0 + splat64(376u32.wrapping_add(x2) as u64);
	let t2 = lda_u8(t1, live);
	let t3 = Z2;
	let t4 = cne_r(t2, t3);
	let t5 = live & t4;
	{
		let t6 = splat(8u32);
		let t7 = t6 * x1;
		let t8: R<2> = lo(t7);
		let t9 = x4 + cat_w(t8, Z2);
		let t10 = x0 + t9;
		sta_u64(t10, t5, x3);
	}
	let t11 = live & !t4;
	{
		let t12: R<2> = lo(x3);
		let t13 = splat(4u32);
		let t14 = t13 * x1;
		let t15: R<2> = lo(t14);
		let t16 = x4 + cat_w(t15, Z2);
		let t17 = x0 + t16;
		sta_u32(t17, t11, t12);
	}
}

/// `k0_pass_keep_inner`.
pub(super) unsafe fn iee86329cf4e07c08(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x13: u32 = 0;
	let mut x15: u32 = 0;
	let mut x20: u32 = 0;
	let mut x23: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let [mut x7, mut x9, mut x14, mut x17, mut x18, mut x19, mut x21, mut x22, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29] = [Z2; 14];
	let [mut x10, mut x11, mut x12, mut x16] = [Z4; 4];
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x7 = t0;
	let t1 = gid0 >> 3;
	x8 = i7b4ee6ed0a185912(l, lid0, arg5, x3, t1, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t2 = splat(8u32);
	let t3 = x7 * t2;
	let t4 = iota(gid0);
	x9 = t4 - t3;
	let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t6 = cge_r(x9, t5);
	let t7 = !t6;
	let mut t8: R<2> = t6;
	if any(&t7) {
		let t9: R<2>;
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 8];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t11[j] = if t13 { u32::MAX } else { 0 };
			}
			t9 = regs2(t11);
		} else {
			let t14 = ia64281cdbdba3f28(l, lid0, t7, arg5);
			t9 = splat(if t14 { u32::MAX } else { 0 });
		}
		t8 = bsl_r(t7, t9, t8);
	}
	{
		live = live & !t8;
	}
	if any(&live) {
		let t15 = splat64(arg0 as usize as u64);
		let t16 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x10 = ia3e80698c8502d14(l, lid0, live, t15, t16);
		let t17 = addrs_w(x10, live);
		let t18 = x10 + splat64(320u64);
		let t19: [usize; 8] = core::array::from_fn(|j| t17[j].wrapping_add(320u64 as u64 as usize));
		let t20 = ldj_u64(|j| (t19[j] as *const u8) as *const u8);
		let t21 = ne64(t20, splat64(18446744073709551615u64));
		let t22 = live & t21;
		{
			live = live & !t22;
		}
		if any(&live) {
			let t23 = splat64(arg0 as usize as u64);
			let t24 = splat((arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x11 = ia3e80698c8502d14(l, lid0, live, t23, t24);
			let t25 = addrs_w(x11, live);
			let t26 = splat64(arg0 as usize as u64);
			let t27 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x12 = ia3e80698c8502d14(l, lid0, live, t26, t27);
			let t28 = addrs_w(x12, live);
			x13 = 0u32;
			let mut t29 = live;
			loop {
				let t30: R<2>;
				let t31 = bits(&t29);
				if t31.count_ones() <= 2 {
					let t32 = words4(x12);
					let mut t33 = [0u32; 8];
					let mut t34 = t31;
					while t34 != 0 {
						let j = t34.trailing_zeros() as usize;
						t34 &= t34 - 1;
						let t35 = splat64((((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8) as usize as u64);
						let t36 = i38bc0e7bb907f6f2(l, lid0, splat(u32::MAX), t35);
						t33[j] = vgetq_lane_u32::<0>(t36[0]);
					}
					t30 = regs2(t33);
				} else {
					t30 = i38bc0e7bb907f6f2(l, lid0, t29, x12);
				}
				let t37 = splat(x13);
				let t38 = clt_r(t37, t30);
				t29 = t29 & t38;
				if !any(&t29) { break; }
				let mut t39 = Z2;
				let t40: R<4>;
				let t41 = bits(&t29);
				if t41.count_ones() <= 2 {
					let t42 = words4(x12);
					let mut t43 = [0u32; 16];
					let mut t44 = t41;
					while t44 != 0 {
						let j = t44.trailing_zeros() as usize;
						t44 &= t44 - 1;
						let t45 = splat64((((t42[8 + j] as u64) << 32 | t42[j] as u64) as usize as *const u8) as usize as u64);
						let t46 = splat(x13);
						let t47 = i5746d1522e15dae0(l, lid0, splat(u32::MAX), t45, t46);
						t43[j] = vgetq_lane_u32::<0>(t47[0]);
						t43[8 + j] = vgetq_lane_u32::<0>(t47[2]);
					}
					t40 = regs4(t43);
				} else {
					let t48 = splat(x13);
					t40 = i5746d1522e15dae0(l, lid0, t29, x12, t48);
				}
				let t49: R<2> = lo(t40);
				let t50: R<2>;
				let t51 = bits(&t29);
				if t51.count_ones() <= 2 {
					let t52 = words4(x11);
					let t53 = words2(t49);
					let mut t54 = [0u32; 8];
					let mut t55 = t51;
					while t55 != 0 {
						let j = t55.trailing_zeros() as usize;
						t55 &= t55 - 1;
						let t56 = splat64((((t52[8 + j] as u64) << 32 | t52[j] as u64) as usize as *const u8) as usize as u64);
						let t57 = splat(t53[j]);
						let t58 = i891a297b8d76e2d3(l, lid0, splat(u32::MAX), t56, t57);
						t54[j] = vgetq_lane_u32::<0>(t58[0]);
					}
					t50 = regs2(t54);
				} else {
					t50 = i891a297b8d76e2d3(l, lid0, t29, x11, t49);
				}
				x14 = t50;
				let t59 = splat(4294967295u32);
				let t60 = ceq_r(x14, t59);
				let t61 = t29 & t60;
				if any(&t61) {
					t39 = t39 | t61;
				}
				let t62: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t29[r], live[r]), t39[r])));
				if any(&t62) {
					let t63: R<2> = lo(x14);
					let t64 = x11 + cat_w(t63, Z2);
					sta_u32(t64, t62, t59);
					let t65 = x11 + splat64(376u64);
					let t66: [usize; 8] = core::array::from_fn(|j| t25[j].wrapping_add(376u64 as u64 as usize));
					let t67 = ldj_u64(|j| (t66[j] as *const u8) as *const u8);
					let t68: R<2> = lo(t67);
					let t69 = x14 + t2;
					let t70: R<2> = lo(t69);
					let t71 = x11 + cat_w(t70, Z2);
					sta_u32(t71, t62, t68);
					let t72 = x11 + splat64(376u64);
					let t73: [usize; 8] = core::array::from_fn(|j| t25[j].wrapping_add(376u64 as u64 as usize));
					let t74 = cat_w(lo(x14), Z2);
					sta_u64(t72, t62, t74);
				}
				let t75 = t29 & live;
				let t76 = x13;
				x13 = x13.wrapping_add(1u32);
			}
			x15 = 0u32;
			let mut t77 = live;
			loop {
				let t78 = splat(if x15 < 8u32 { u32::MAX } else { 0 });
				t77 = t77 & t78;
				if !any(&t77) { break; }
				let t79 = x10 + splat64(352u32.wrapping_add(4u32.wrapping_mul(x15)) as u64);
				let t80: [usize; 8] = core::array::from_fn(|j| t17[j].wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x15)) as u64) as u64 as usize));
				let t81 = ldj_u32(|j| (t80[j] as *const u8) as *const u8);
				let t82 = splat(4294967295u32);
				let t83 = ceq_r(t81, t82);
				let t84 = t77 & t83;
				{
					live = live & !t84;
				}
				let t85 = t77 & live;
				let t86 = x15;
				x15 = x15.wrapping_add(1u32);
				t77 = t77 & live;
			}
			if any(&live) {
				x16 = id9bfec23755621fc(l, lid0, live, arg0, arg2);
				let t87 = addrs_w(x16, live);
				x17 = i42e747b7a081e899(l, lid0, live, x16);
				x18 = i3f99d7c884144aec(l, lid0, live, x10, x17);
				x19 = t0;
				x20 = 0u32;
				let mut t88 = live;
				loop {
					let t89 = splat(x20);
					let t90 = clt_r(t89, x17);
					t88 = t88 & t90;
					if !any(&t88) { break; }
					let t91 = x10 + splat64(400u32.wrapping_add(4u32.wrapping_mul(x20)) as u64);
					let t92: [usize; 8] = core::array::from_fn(|j| t17[j].wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as u64 as usize));
					x21 = ldj_u32(|j| (t92[j] as *const u8) as *const u8);
					let t93: R<4>;
					let t94 = bits(&t88);
					if t94.count_ones() <= 2 {
						let t95 = words4(x16);
						let mut t96 = [0u32; 16];
						let mut t97 = t94;
						while t97 != 0 {
							let j = t97.trailing_zeros() as usize;
							t97 &= t97 - 1;
							let t98 = splat64((((t95[8 + j] as u64) << 32 | t95[j] as u64) as usize as *const u8) as usize as u64);
							let t99 = splat(x20);
							let t100 = ic5c2c3e00dec9560(l, lid0, splat(u32::MAX), t98, t99);
							t96[j] = vgetq_lane_u32::<0>(t100[0]);
							t96[8 + j] = vgetq_lane_u32::<0>(t100[2]);
						}
						t93 = regs4(t96);
					} else {
						let t101 = splat(x20);
						t93 = ic5c2c3e00dec9560(l, lid0, t88, x16, t101);
					}
					x22 = lo(t93);
					x23 = 64u32;
					let t102: R<2>;
					let t103 = bits(&t88);
					if t103.count_ones() <= 2 {
						let t104 = words4(x11);
						let t105 = words2(x22);
						let mut t106 = [0u32; 8];
						let mut t107 = t103;
						while t107 != 0 {
							let j = t107.trailing_zeros() as usize;
							t107 &= t107 - 1;
							let t108 = splat64((((t104[8 + j] as u64) << 32 | t104[j] as u64) as usize as *const u8) as usize as u64);
							let t109 = splat(t105[j]);
							let t110 = i891a297b8d76e2d3(l, lid0, splat(u32::MAX), t108, t109);
							t106[j] = vgetq_lane_u32::<0>(t110[0]);
						}
						t102 = regs2(t106);
					} else {
						t102 = i891a297b8d76e2d3(l, lid0, t88, x11, x22);
					}
					x24 = t102;
					let t111 = x11 + splat64(376u64);
					let t112: [usize; 8] = core::array::from_fn(|j| t25[j].wrapping_add(376u64 as u64 as usize));
					let t113 = ldj_u64(|j| (t112[j] as *const u8) as *const u8);
					x25 = lo(t113);
					let t114 = splat(4294967295u32);
					let t115 = cne_r(x24, t114);
					let t116 = splat(24u32);
					let t117 = x24 + t116;
					let t118: R<2> = lo(t117);
					let t119 = x11 + cat_w(t118, Z2);
					let t120 = lda_u32(t119, t88);
					let t121 = cne_r(t120, t2);
					let t122 = t115 & t121;
					let t123 = t88 & t122;
					{
						x24 = bsl_r(t123, t114, x24);
					}
					let t124 = ceq_r(x24, t114);
					let t125 = cne_r(x25, t0);
					let t126 = t124 & t125;
					let t127 = x25 + t116;
					let t128: R<2> = lo(t127);
					let t129 = x11 + cat_w(t128, Z2);
					let t130 = lda_u32(t129, t88);
					let t131 = ceq_r(t130, t2);
					let t132 = t126 & t131;
					let mut t133 = Z2;
					let t134 = t88 & t132;
					let t135 = t88 & !t132;
					{
						t133 = bsl_r(t134, x25, t133);
					}
					{
						t133 = bsl_r(t135, t114, t133);
					}
					x26 = t133;
					let t136 = cne_r(x24, t114);
					let mut t137 = Z2;
					let t138 = t88 & t136;
					let t139 = t88 & !t136;
					{
						t137 = bsl_r(t138, t0, t137);
					}
					if any(&t139) {
						let t140: R<2>;
						let t141 = bits(&t139);
						if t141.count_ones() <= 2 {
							let t142 = words4(x11);
							let mut t143 = [0u32; 8];
							let mut t144 = t141;
							while t144 != 0 {
								let j = t144.trailing_zeros() as usize;
								t144 &= t144 - 1;
								let t145 = splat64((((t142[8 + j] as u64) << 32 | t142[j] as u64) as usize as *const u8) as usize as u64);
								let t146 = i4c80674e5f009fa1(l, lid0, splat(u32::MAX), t145);
								t143[j] = vgetq_lane_u32::<0>(t146[0]);
							}
							t140 = regs2(t143);
						} else {
							t140 = i4c80674e5f009fa1(l, lid0, t139, x11);
						}
						let t147 = cne_r(x26, t114);
						let mut t148 = Z2;
						let t149 = t139 & t147;
						let t150 = t139 & !t147;
						{
							t148 = bsl_r(t149, t0, t148);
						}
						{
							let t151 = splat(x23);
							t148 = bsl_r(t150, t151, t148);
						}
						let t152 = t140 + t148;
						t137 = bsl_r(t139, t152, t137);
					}
					x27 = t137;
					let t153 = cgt_r(x27, t0);
					let t154 = t88 & t153;
					let mut t155: R<2> = t153;
					if any(&t154) {
						let t156 = x11 + splat64(352u64);
						let t157: [usize; 8] = core::array::from_fn(|j| t25[j].wrapping_add(352u64 as u64 as usize));
						let t158 = ldj_u64(|j| (t157[j] as *const u8) as *const u8);
						let t159: R<2> = lo(t158);
						let t160 = splat(384u32);
						let t161 = t160 + t159;
						let t162 = t161 + x27;
						let t163 = cat_w(lo(t162), Z2);
						let t164 = i232d6db3e563b71e(l, lid0, t154, arg5, 12u32, t163);
						let t165 = !t164;
						t155 = bsl_r(t154, t165, t155);
					}
					let t166 = t88 & t155;
					{
						live = live & !t166;
					}
					let t167 = t88 & live;
					if any(&t167) {
						let t168 = ceq_r(x24, t114);
						let t169 = t167 & t168;
						{
							let t170 = bits(&t169);
							if t170.count_ones() <= 2 {
								let t171 = words4(x11);
								let mut t172 = t170;
								while t172 != 0 {
									let j = t172.trailing_zeros() as usize;
									t172 &= t172 - 1;
									let t173 = splat64((((t171[8 + j] as u64) << 32 | t171[j] as u64) as usize as *const u8) as usize as u64);
									i1b6ea54d1eaf3834(l, lid0, splat(u32::MAX), t173);
								}
							} else {
								i1b6ea54d1eaf3834(l, lid0, t169, x11);
							}
						}
						let t174 = cne_r(x26, t114);
						let t175 = t167 & t174;
						{
							let t176 = x26 + t2;
							let t177: R<2> = lo(t176);
							let t178 = x11 + cat_w(t177, Z2);
							let t179 = lda_u32(t178, t175);
							let t180 = x11 + splat64(376u64);
							let t181: [usize; 8] = core::array::from_fn(|j| t25[j].wrapping_add(376u64 as u64 as usize));
							let t182 = cat_w(lo(t179), Z2);
							sta_u64(t180, t175, t182);
						}
						let t183 = ceq_r(x24, t114);
						let t184 = ceq_r(x26, t114);
						x28 = t183 & t184;
						let t185 = cne_r(x24, t114);
						let mut t186 = Z2;
						let t187 = t167 & t185;
						let t188 = t167 & !t185;
						{
							t186 = bsl_r(t187, x24, t186);
						}
						{
							let t189 = cne_r(x26, t114);
							let mut t190 = Z2;
							let t191 = t188 & t189;
							let t192 = t188 & !t189;
							{
								t190 = bsl_r(t191, x26, t190);
							}
							{
								let t193 = x11 + splat64(352u64);
								let t194: [usize; 8] = core::array::from_fn(|j| t25[j].wrapping_add(352u64 as u64 as usize));
								let t195 = ldj_u64(|j| (t194[j] as *const u8) as *const u8);
								let t196: R<2> = lo(t195);
								let t197 = splat(384u32);
								let t198 = t197 + t196;
								t190 = bsl_r(t192, t198, t190);
							}
							t186 = bsl_r(t188, t190, t186);
						}
						x29 = t186;
						let t199 = splat(4u32);
						let t200 = x29 + t199;
						let t201: R<2> = lo(t200);
						let t202 = x11 + cat_w(t201, Z2);
						sta_u32(t202, t167, t0);
						x30 = 0u32;
						loop {
							if !(x30 < 4u32) { break; }
							let t203: R<2> = lo(x29);
							let t204 = x11 + cat_w(t203, Z2);
							let t205 = t204 + splat64(8u64);
							let t206 = t205 + splat64(2u32.wrapping_mul(x30) as u64);
							let t207 = splat(0u16 as u32);
							sta_u16(t206, t167, t207);
							let t208 = x30;
							x30 = x30.wrapping_add(1u32);
						}
						let t209 = x29 + t116;
						let t210: R<2> = lo(t209);
						let t211 = x11 + cat_w(t210, Z2);
						sta_u32(t211, t167, t2);
						let t212 = splat(28u32);
						let t213 = x29 + t212;
						let t214: R<2> = lo(t213);
						let t215 = x11 + cat_w(t214, Z2);
						sta_u32(t215, t167, t0);
						x31 = 0u32;
						loop {
							if !(x31 < 8u32) { break; }
							let t216 = x19 + x21;
							let t217: R<2>;
							let t218 = bits(&t167);
							if t218.count_ones() <= 2 {
								let t219 = words4(x10);
								let t220 = words2(x17);
								let t221 = words2(x18);
								let t222 = words2(t216);
								let mut t223 = [0u32; 8];
								let mut t224 = t218;
								while t224 != 0 {
									let j = t224.trailing_zeros() as usize;
									t224 &= t224 - 1;
									let t225 = splat64((((t219[8 + j] as u64) << 32 | t219[j] as u64) as usize as *const u8) as usize as u64);
									let t226 = splat(t220[j]);
									let t227 = splat(t221[j]);
									let t228 = splat(t222[j]);
									let t229 = ice68dbbcb0e0df53(l, lid0, splat(u32::MAX), t225, t226, t227, t228, x31);
									t223[j] = vgetq_lane_u32::<0>(t229[0]);
								}
								t217 = regs2(t223);
							} else {
								t217 = ice68dbbcb0e0df53(l, lid0, t167, x10, x17, x18, t216, x31);
							}
							let t230: R<2>;
							let t231 = bits(&t167);
							if t231.count_ones() <= 2 {
								let t232 = words4(x10);
								let t233 = words2(x17);
								let t234 = words2(x18);
								let t235 = words2(x19);
								let mut t236 = [0u32; 8];
								let mut t237 = t231;
								while t237 != 0 {
									let j = t237.trailing_zeros() as usize;
									t237 &= t237 - 1;
									let t238 = splat64((((t232[8 + j] as u64) << 32 | t232[j] as u64) as usize as *const u8) as usize as u64);
									let t239 = splat(t233[j]);
									let t240 = splat(t234[j]);
									let t241 = splat(t235[j]);
									let t242 = ice68dbbcb0e0df53(l, lid0, splat(u32::MAX), t238, t239, t240, t241, x31);
									t236[j] = vgetq_lane_u32::<0>(t242[0]);
								}
								t230 = regs2(t236);
							} else {
								t230 = ice68dbbcb0e0df53(l, lid0, t167, x10, x17, x18, x19, x31);
							}
							let t243 = t217 - t230;
							let t244 = splat(32u32);
							let t245 = x29 + t244;
							let t246 = splat(4u32.wrapping_mul(x31));
							let t247 = t245 + t246;
							let t248: R<2> = lo(t247);
							let t249 = x11 + cat_w(t248, Z2);
							sta_u32(t249, t167, t243);
							let t250 = x31;
							x31 = x31.wrapping_add(1u32);
						}
						let t251: R<2> = lo(x29);
						let t252 = x11 + cat_w(t251, Z2);
						sta_u32(t252, t167, x22);
						let t253 = t167 & x28;
						{
							let t254 = splat(x23);
							let t255 = x29 + t254;
							let t256 = splat(384u32);
							let t257 = t255 - t256;
							let t258 = x11 + splat64(352u64);
							let t259: [usize; 8] = core::array::from_fn(|j| t25[j].wrapping_add(352u64 as u64 as usize));
							let t260 = cat_w(lo(t257), Z2);
							sta_u64(t258, t253, t260);
						}
						let t261 = ceq_r(x24, t114);
						let t262 = t167 & t261;
						{
							let t263 = bits(&t262);
							if t263.count_ones() <= 2 {
								let t264 = words4(x11);
								let t265 = words2(x29);
								let mut t266 = t263;
								while t266 != 0 {
									let j = t266.trailing_zeros() as usize;
									t266 &= t266 - 1;
									let t267 = splat64((((t264[8 + j] as u64) << 32 | t264[j] as u64) as usize as *const u8) as usize as u64);
									let t268 = splat(t265[j]);
									if9361c2061f3f1df(l, lid0, splat(u32::MAX), t267, t268);
								}
							} else {
								if9361c2061f3f1df(l, lid0, t262, x11, x29);
							}
						}
						x19 = x19 + x21;
					}
					let t269 = t88 & live;
					let t270 = x20;
					x20 = x20.wrapping_add(1u32);
					t88 = t88 & live;
				}
			}
		}
	}
}

/// `delta_touch`.
#[inline]
pub(super) unsafe fn ieed7a9f8320a919b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = live & t0;
	{
		let t2 = splat(x1);
		let t3 = i1e5b5188ef48fa5e(l, lid0, t1, x0, t2);
	}
}

/// `consolidate_places_items_inner`.
pub(super) unsafe fn ief1c6df917fa12a6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = icd58846a38ad1174(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(7);
					let t13 = words2(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `consolidate_count_items_inner`.
pub(super) unsafe fn ief363944285ad31e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = i43cc84ada4f688c5(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(7);
					let t13 = words2(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `merge_seal_items_n`.
#[inline]
pub(super) unsafe fn iefa17ee6a8d06f1b(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `order_rank_inner`.
pub(super) unsafe fn iefb5c51f70d7b89a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x9] = [Z2; 2];
	let mut x11 = Z4;
	let mut live = splat(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 3;
	x8 = i7b4ee6ed0a185912(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(8u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8: R<2>;
		let t9 = bits(&t6);
		if t9.count_ones() <= 2 {
			let mut t10 = [0u32; 8];
			let mut t11 = t9;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t10[j] = if t12 { u32::MAX } else { 0 };
			}
			t8 = regs2(t10);
		} else {
			let t13 = ia64281cdbdba3f28(l, lid0, t6, arg5);
			t8 = splat(if t13 { u32::MAX } else { 0 });
		}
		t7 = bsl_r(t6, t8, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t14 = ic7c3c4386fa88b48(l, lid0, live, arg0, arg1, arg2);
		let t15 = splat64(arg0 as usize as u64);
		let t16 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = ia3e80698c8502d14(l, lid0, live, t15, t16);
		let t17 = addrs_w(x11, live);
		let t18 = iota(0u32);
		let t19 = ix_on(live, t18);
		let t20 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t19, 128);
		let t21 = t20 + x9;
		let t22 = id76e30b9d388995e(l, lid0, live, t14.as_ptr() as *const u8, 0u32);
		let t23 = ix_on(live, t18);
		let t24 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t23, 128);
		let t25 = i549c86c0c47fe7be(l, lid0, live, t14.as_ptr() as *const u8, 0u32, t24, x9);
		let t26 = splat(4u32);
		let t27 = t26 * t25;
		let t28 = t22 + t27;
		let t29: R<2> = lo(t28);
		let t30 = x11 + cat_w(t29, Z2);
		sta_u32(t30, live, t21);
	}
}

/// `k0_is_statement`.
pub(super) unsafe fn if02aea07cc0a42ab(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	let t1 = cne_r(x1, t0);
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4 = x0 + splat64(8u64);
		let t5 = lda_u64(t4, t2);
		let t6 = x0 + splat64(32u64);
		let t7: R<2>;
		let t8 = bits(&t2);
		if t8.count_ones() <= 2 {
			let t9 = words4(t5);
			let t10 = words4(t6);
			let t11 = words2(x1);
			let mut t12 = [0u32; 8];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = splat64((((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8) as usize as u64);
				let t15 = splat64((t10[8 + j] as u64) << 32 | t10[j] as u64);
				let t16 = splat(t11[j]);
				let t17 = i690dcd1147105eaf(l, lid0, splat(u32::MAX), t14, t15, t16);
				t12[j] = vgetq_lane_u32::<0>(t17[0]);
			}
			t7 = regs2(t12);
		} else {
			t7 = i690dcd1147105eaf(l, lid0, t2, t5, t6, x1);
		}
		let t18 = ceq_r(t7, t0);
		t3 = bsl_r(t2, t18, t3);
	}
	let t19 = live & t3;
	let mut t20: R<2> = t3;
	if any(&t19) {
		let t21: R<2>;
		let t22 = bits(&t19);
		if t22.count_ones() <= 2 {
			let t23 = words4(x0);
			let t24 = words2(x1);
			let mut t25 = [0u32; 8];
			let mut t26 = t22;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = splat64((((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8) as usize as u64);
				let t28 = splat(t24[j]);
				let t29 = id3b4731f758f7b3f(l, lid0, splat(u32::MAX), t27, t28);
				t25[j] = vgetq_lane_u32::<0>(t29[0]);
			}
			t21 = regs2(t25);
		} else {
			t21 = id3b4731f758f7b3f(l, lid0, t19, x0, x1);
		}
		t20 = bsl_r(t19, t21, t20);
	}
	res = t20;
	return res;
}

/// `k0_pass_place_items_inner`.
pub(super) unsafe fn if03a8ad5ae104990(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = i21435ef6c41af668(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(7);
					let t13 = words2(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `clif_rows_col`.
pub(super) unsafe fn if0453ac4a31baddb(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<4> {
	let [mut x4, mut x5] = [Z2; 2];
	let [mut x3, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13] = [Z4; 9];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = Z2;
	x3 = x1;
	x4 = x2;
	let t0 = x3 + splat64(24u64);
	let t1 = x0 + t0;
	x5 = lda_u32(t1, live);
	x6 = sx64(x5);
	x7 = x3 + splat64(24u64);
	x8 = x7 & splat64(18446744073709551608u64);
	x9 = x6 * splat64(8u64);
	x10 = x8 + x9;
	x11 = cat_w(lo(x4), Z2);
	x12 = x11 * splat64(776u64);
	x13 = x10 + x12;
	res = x13;
	return res;
}

/// `state_live`.
pub(super) unsafe fn if04e8aa8cb479311(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x3, mut x5] = [Z2; 2];
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i8cf3167f87344fbf(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = i4f33b62979af996e(l, lid0, live, x0, x3);
		x4 = i2cfe18fb6c8f90c3(l, lid0, live, t4.as_ptr() as *const u8, 0u32, x2);
		x5 = x1;
		let mut t5 = live;
		loop {
			let t6 = cne_r(x5, x3);
			t5 = t5 & t6;
			if !any(&t5) { break; }
			let t7 = i863d58e2cddbc513(l, lid0, t5, x0, x5);
			let t8 = i4d41d030835182e7(l, lid0, t5, t7.as_ptr() as *const u8, 0u32, x4, x2);
			let t9 = t5 & t8;
			{
				let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t9, t10, res);
				live = live & !t9;
			}
			let t11 = t5 & live;
			if any(&t11) {
				let t12 = iota(0u32);
				let t13 = ix_on(t11, t12);
				x5 = ld_u32((t7.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t13, 64);
			}
			let t14 = t5 & live;
			t5 = t5 & live;
		}
		if any(&live) {
			let t15 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t15, res);
			live = live & !live;
		}
	}
	res
}

/// `clif_rows_width`.
pub(super) unsafe fn if0858e134b995513(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32) -> R<2> {
	let mut x4: u32 = 0;
	let mut x6 = Z2;
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = 0u32;
	x3 = x1;
	x4 = x2;
	let t0 = splat(x4);
	x5 = if0453ac4a31baddb(l, lid0, live, x0, x3, t0);
	let t1 = x0 + x5;
	x6 = lda_u32(t1, live);
	res = x6;
	return res;
}

/// `ukl_min`.
pub(super) unsafe fn if09668606600aa7b(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = clt_r(x0, x1);
	let mut t1 = Z2;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		t1 = bsl_r(t2, x0, t1);
	}
	{
		t1 = bsl_r(t3, x1, t1);
	}
	res = t1;
	return res;
}

/// `atoms_span`.
pub(super) unsafe fn if0f44f51c8598e87(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32, x2: u32) -> R<4> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 16);
	x3 = t2 + splat64(x1 as u64);
	let t3 = x3 & splat64(!(x2.wrapping_sub(1u32) as u64));
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 16);
	let t6 = t5 + x3;
	let t7 = lda_u32(t6, live);
	let t8 = sx64(t7);
	let t9 = t8 * splat64((x2 as i64) as u64);
	res = t3 + t9;
	return res;
}

