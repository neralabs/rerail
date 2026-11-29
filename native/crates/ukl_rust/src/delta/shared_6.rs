//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `consolidate_ranges_inner`.
pub(super) unsafe fn i4923abdecba78817(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9] = [Z2; 2];
	let mut x12 = Z4;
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
		let t14 = iedefa7f9f3d1457f(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t15 = splat64(arg0 as usize as u64);
		let t16 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = ia3e80698c8502d14(l, lid0, live, t15, t16);
		let t18 = iota(0u32);
		let t19 = ix_on(live, t18);
		let t20 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t19, 40);
		let t21 = ie013b1464237841f(l, lid0, live, t17, t20);
		let t22 = splat64(arg0 as usize as u64);
		let t23 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ia3e80698c8502d14(l, lid0, live, t22, t23);
		let t24 = addrs_w(x12, live);
		let t25 = splat64(arg0 as usize as u64);
		let t26 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t27 = ia3e80698c8502d14(l, lid0, live, t25, t26);
		let t28 = ix_on(live, t18);
		let t29 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t28, 40);
		let t30 = i803995b7480c73df(l, lid0, live, t14.as_ptr() as *const u8, 0u32);
		let t31 = ix_on(live, t18);
		let t32 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t31, 184);
		let t33 = i85c279888c4e1613(l, lid0, live, t21.as_ptr() as *const u8, 0u32);
		let t34 = t32 * t33;
		let t35 = iabc79fb61febd41e(l, lid0, live, t27, t29, t34);
		let t36 = i44320737b8ba6a8a(l, lid0, live, t14.as_ptr() as *const u8, 0u32);
		let t37 = t36 + t1;
		let t38 = clt_r(x9, t37);
		let t39 = live & t38;
		if any(&t39) {
			let t40: R<2>;
			let t41 = bits(&t39);
			if t41.count_ones() <= 2 {
				let mut t42 = [0u32; 8];
				let mut t43 = t41;
				while t43 != 0 {
					let j = t43.trailing_zeros() as usize;
					t43 &= t43 - 1;
					let t44: *const u8 = ((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t45 = i20fd5c7dce12d036(l, lid0, splat(u32::MAX), t44);
					t42[j] = t45;
				}
				t40 = regs2(t42);
			} else {
				t40 = i44320737b8ba6a8a(l, lid0, t39, t14.as_ptr() as *const u8, 0u32);
			}
			let t46 = ic98630a5463dc2aa(l, lid0, t39, x12, t40);
			let t47 = bits(&t39);
			if t47.count_ones() <= 2 {
				let t48 = words4(x12);
				let t49 = words2(x9);
				let mut t50 = t47;
				while t50 != 0 {
					let j = t50.trailing_zeros() as usize;
					t50 &= t50 - 1;
					let t51: *const u8 = ((t35.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t52: *const u8 = ((t46.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(36));
					let t53 = splat64((((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8) as usize as u64);
					let t54 = splat(t49[j]);
					ida58307ab92ba0eb(l, lid0, splat(u32::MAX), t53, t51, t52, t54);
				}
			} else {
				i25d0fbc36e59ad03(l, lid0, t39, x12, t35.as_ptr() as *const u8, 0u32, t46.as_ptr() as *const u8, 0u32, x9);
			}
		}
		let t55 = i803995b7480c73df(l, lid0, live, t14.as_ptr() as *const u8, 0u32);
		let t56 = ix_on(live, t18);
		let t57 = ld_u32((t55.as_ptr() as *const u8) as *const u8, t56, 184);
		let t58 = i85c279888c4e1613(l, lid0, live, t21.as_ptr() as *const u8, 0u32);
		let t59 = t57 * t58;
		let t60 = clt_r(x9, t59);
		let t61 = live & t60;
		if any(&t61) {
			let t62 = i0281f153c182b400(l, lid0, t61, t14.as_ptr() as *const u8, 0u32, x12);
			let t63 = ix_on(t61, t18);
			let t64 = ld_u64((t21.as_ptr() as *const u8) as *const u8, t63, 64);
			let t65 = ix_on(t61, t18);
			let t66 = ld_u32((t35.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t65, 40);
			let t67 = ix_on(t61, t18);
			let t68 = ld_u32((t35.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t67, 40);
			let t69: R<2>;
			let t70 = bits(&t61);
			if t70.count_ones() <= 2 {
				let t71 = words4(t64);
				let t72 = words2(t66);
				let t73 = words2(t68);
				let mut t74 = [0u32; 8];
				let mut t75 = t70;
				while t75 != 0 {
					let j = t75.trailing_zeros() as usize;
					t75 &= t75 - 1;
					let t76 = splat64((((t71[8 + j] as u64) << 32 | t71[j] as u64) as usize as *const u8) as usize as u64);
					let t77 = splat(32u32);
					let t78 = splat(t72[j]);
					let t79 = splat(t73[j]);
					let t80 = i7b686d80dd133358(l, lid0, splat(u32::MAX), t76, t77, t78, t79);
					t74[j] = vgetq_lane_u32::<0>(t80[0]);
				}
				t69 = regs2(t74);
			} else {
				let t81 = splat(32u32);
				t69 = i7b686d80dd133358(l, lid0, t61, t64, t81, t66, t68);
			}
			let t82 = bits(&t61);
			if t82.count_ones() <= 2 {
				let t83 = words4(x12);
				let t84 = words2(t69);
				let t85 = words2(x9);
				let mut t86 = t82;
				while t86 != 0 {
					let j = t86.trailing_zeros() as usize;
					t86 &= t86 - 1;
					let t87: *const u8 = ((t35.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t88: *const u8 = ((t62.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
					let t89 = splat64((((t83[8 + j] as u64) << 32 | t83[j] as u64) as usize as *const u8) as usize as u64);
					let t90 = splat(t84[j]);
					let t91 = splat(t85[j]);
					ia436286ec6331534(l, lid0, splat(u32::MAX), t89, t87, t88, t90, t91);
				}
			} else {
				i0d2cbff254c05351(l, lid0, t61, x12, t35.as_ptr() as *const u8, 0u32, t62.as_ptr() as *const u8, 0u32, t69, x9);
			}
		}
	}
}

/// `k0_relation`.
pub(super) unsafe fn i49da1b3b4a57f8cd(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: &mut R<4>, x3: &mut R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
	let t2: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	x4 = i56b04a9eaa99a841(l, lid0, live, t5, x1, 7u32);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x4, t6);
	let t8 = live & t7;
	if any(&t8) {
		let mut t9 = t8;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t9, x1, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
			let t10 = splat(3u32);
			res = bsl_r(t9, t10, res);
			live = live & !t9;
			t9 = t9 & live;
			if any(&t9) {
				let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t9 = t9 & t11;
			}
			if !any(&t9) { break; }
		}
	}
	if any(&live) {
		let t12: R<4>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = words2(x4);
			let mut t15 = [0u32; 16];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = splat64((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as usize as u64);
				let t18 = splat(t14[j]);
				let t19 = i2a9cac71882e0356(l, lid0, splat(u32::MAX), t17, t18);
				t15[j] = vgetq_lane_u32::<0>(t19[0]);
				t15[8 + j] = vgetq_lane_u32::<0>(t19[2]);
			}
			t12 = regs4(t15);
		} else {
			let t20: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
			let t21: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
			let t22 = cat_w(lo(t20), lo(t21));
			let t23 = splat64(x0b as usize as u64) + t22;
			let t24 = cat_w(lo(t23), hi(t23));
			t12 = i2a9cac71882e0356(l, lid0, live, t24, x4);
		}
		(*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0] = bsl_w(live, t12, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0]);
		res = bsl_r(live, t6, res);
		live = live & !live;
	}
	res
}

/// `rel_end`.
#[inline]
pub(super) unsafe fn i4a899bcd0288cc4e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ied1a1717c6a5b3c8(l, lid0, live, x0);
	let t1 = i250c2f09619b5fdb(l, lid0, live, x0, 0u64);
	res = t0 + t1;
	return res;
}

/// `kctx`.
pub(super) unsafe fn i4b04de308366e025(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> [[u8; 16]; 8] {
	let [mut x1_8, mut x1_12] = [Z2; 2];
	let mut x1_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1_0 = ld_u64(x0b as *const u8, t1, 64);
	let t2 = addrs_w(x1_0, live);
	let t3 = ix_on(live, t0);
	x1_8 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 64);
	let t4 = ix_on(live, t0);
	x1_12 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t4, 64);
	let mut t5 = [[0u8; 16]; 8];
	let t6 = words4(x1_0);
	let t7 = words2(x1_8);
	let t8 = words2(x1_12);
	for j in 0..8 { (t5[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t8[j]); }
	for j in 0..8 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `ukl_popcount64`.
#[inline]
pub(super) unsafe fn i4b09f1674e15d1ae(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = R(core::array::from_fn(|r| vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r + 2])))))));
	return res;
}

/// `text_unicode`.
pub(super) unsafe fn i4b2d999c3b5c68df(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = lda_u32(x1, live);
	let t0 = x0 + splat64(12u64);
	let t1 = lda_u32(t0, live);
	let t2 = clt_r(x2, t1);
	let t3 = addrs_w(x0, live);
	let t4 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
	let t5: R<2> = lo(x2);
	let t6 = t4 + cat_w(t5, Z2);
	let t7 = lda_u8(t6, live);
	let t8 = splat(123i32 as u32);
	let t9 = ceq_r(t7, t8);
	let t10 = t2 & t9;
	let t11 = live & t10;
	if any(&t11) {
		let t12 = splat(1u32);
		let t13 = x2 + t12;
		x3 = bsl_r(t11, t13, x3);
		x4 = bsl_r(t11, x3, x4);
		let mut t14 = t11;
		loop {
			let t15 = bits(&t14);
			if t15.count_ones() <= 2 {
				let mut t16 = t15;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					let t17 = words4(x0);
					let t18 = words2(x4);
					let mut x4_j: u32 = t18[j];
					loop {
						let mut t19: bool = x4_j < ((((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8).wrapping_add(12usize) as *const u32).read_unaligned();
						if t19 {
							t19 = ((((((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t19 { break; }
						let t20 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t21 = words2(x4);
					t21[j] = x4_j as u32;
					x4 = regs2(t21);
				}
				break;
			}
			let t22 = x0 + splat64(12u64);
			let t23: [usize; 8] = core::array::from_fn(|j| t3[j].wrapping_add(12u64 as u64 as usize));
			let t24 = ldj_u32(|j| (t23[j] as *const u8) as *const u8);
			let t25 = clt_r(x4, t24);
			let t26 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
			let t27: R<2> = lo(x4);
			let t28 = t26 + cat_w(t27, Z2);
			let t29 = lda_u8(t28, t14);
			let t30 = splat(125i32 as u32);
			let t31 = cne_r(t29, t30);
			let t32 = t25 & t31;
			t14 = t14 & t32;
			if !any(&t14) { break; }
			let t33 = t14 & live;
			let t34 = x4;
			x4 = x4 - t33;
		}
		let t35 = x0 + splat64(12u64);
		let t36: [usize; 8] = core::array::from_fn(|j| t3[j].wrapping_add(12u64 as u64 as usize));
		let t37 = ldj_u32(|j| (t36[j] as *const u8) as *const u8);
		let t38 = clt_r(x4, t37);
		let mut t39 = Z2;
		let t40 = t11 & t38;
		let t41 = t11 & !t38;
		{
			let t42 = x4 + t12;
			t39 = bsl_r(t40, t42, t39);
		}
		{
			t39 = bsl_r(t41, x4, t39);
		}
		x5 = bsl_r(t11, t39, x5);
	}
	let t43 = live & !t10;
	if any(&t43) {
		x3 = bsl_r(t43, x2, x3);
		let t44 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
		let t45 = x0 + splat64(12u64);
		let t46: [usize; 8] = core::array::from_fn(|j| t3[j].wrapping_add(12u64 as u64 as usize));
		let t47 = ldj_u32(|j| (t46[j] as *const u8) as *const u8);
		let t48: R<2>;
		let t49 = bits(&t43);
		if t49.count_ones() <= 2 {
			let t50 = words4(t44);
			let t51 = words2(x2);
			let t52 = words2(t47);
			let mut t53 = [0u32; 8];
			let mut t54 = t49;
			while t54 != 0 {
				let j = t54.trailing_zeros() as usize;
				t54 &= t54 - 1;
				let t55 = splat64((((t50[8 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8) as usize as u64);
				let t56 = splat(t51[j]);
				let t57 = splat(t52[j]);
				let t58 = ia06205cb649db67e(l, lid0, splat(u32::MAX), t55, t56, t57, 4u32);
				t53[j] = vgetq_lane_u32::<0>(t58[0]);
			}
			t48 = regs2(t53);
		} else {
			t48 = ia06205cb649db67e(l, lid0, t43, t44, x2, t47, 4u32);
		}
		x5 = bsl_r(t43, t48, x5);
		x4 = bsl_r(t43, t48, x4);
		let t59 = splat(4294967295u32);
		let t60 = ceq_r(x4, t59);
		let t61 = t43 & t60;
		{
			res = bsl_r(t61, t59, res);
			live = live & !t61;
		}
	}
	if any(&live) {
		let t62 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
		let t63: R<2>;
		let t64 = bits(&live);
		if t64.count_ones() <= 2 {
			let t65 = words4(t62);
			let t66 = words2(x3);
			let t67 = words2(x4);
			let mut t68 = [0u32; 8];
			let mut t69 = t64;
			while t69 != 0 {
				let j = t69.trailing_zeros() as usize;
				t69 &= t69 - 1;
				let t70 = splat64((((t65[8 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8) as usize as u64);
				let t71 = splat(t66[j]);
				let t72 = splat(t67[j]);
				let t73 = i3e28a35b8784092f(l, lid0, splat(u32::MAX), t70, t71, t72);
				t68[j] = vgetq_lane_u32::<0>(t73[0]);
			}
			t63 = regs2(t68);
		} else {
			t63 = i3e28a35b8784092f(l, lid0, live, t62, x3, x4);
		}
		x6 = t63;
		sta_u32(x1, live, x5);
		let t74 = splat(4294967295u32);
		let t75 = ceq_r(x6, t74);
		let t76 = live & t75;
		{
			res = bsl_r(t76, t74, res);
			live = live & !t76;
		}
		if any(&live) {
			let t77 = splat(55296u32);
			let t78 = cge_r(x6, t77);
			let t79 = splat(56320u32);
			let t80 = clt_r(x6, t79);
			let t81 = t78 & t80;
			let t82 = splat(1u32);
			let t83 = x5 + t82;
			let t84 = x0 + splat64(12u64);
			let t85: [usize; 8] = core::array::from_fn(|j| t3[j].wrapping_add(12u64 as u64 as usize));
			let t86 = ldj_u32(|j| (t85[j] as *const u8) as *const u8);
			let t87 = clt_r(t83, t86);
			let t88 = t81 & t87;
			let t89 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
			let t90: R<2> = lo(x5);
			let t91 = t89 + cat_w(t90, Z2);
			let t92 = lda_u8(t91, live);
			let t93 = splat(92i32 as u32);
			let t94 = ceq_r(t92, t93);
			let t95 = t88 & t94;
			let t96 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
			let t97 = x5 + t82;
			let t98: R<2> = lo(t97);
			let t99 = t96 + cat_w(t98, Z2);
			let t100 = lda_u8(t99, live);
			let t101 = splat(117i32 as u32);
			let t102 = ceq_r(t100, t101);
			let t103 = t95 & t102;
			let t104 = live & t103;
			if any(&t104) {
				let t105 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
				let t106 = splat(2u32);
				let t107 = x5 + t106;
				let t108 = x0 + splat64(12u64);
				let t109: [usize; 8] = core::array::from_fn(|j| t3[j].wrapping_add(12u64 as u64 as usize));
				let t110 = ldj_u32(|j| (t109[j] as *const u8) as *const u8);
				let t111: R<2>;
				let t112 = bits(&t104);
				if t112.count_ones() <= 2 {
					let t113 = words4(t105);
					let t114 = words2(t107);
					let t115 = words2(t110);
					let mut t116 = [0u32; 8];
					let mut t117 = t112;
					while t117 != 0 {
						let j = t117.trailing_zeros() as usize;
						t117 &= t117 - 1;
						let t118 = splat64((((t113[8 + j] as u64) << 32 | t113[j] as u64) as usize as *const u8) as usize as u64);
						let t119 = splat(t114[j]);
						let t120 = splat(t115[j]);
						let t121 = ia06205cb649db67e(l, lid0, splat(u32::MAX), t118, t119, t120, 4u32);
						t116[j] = vgetq_lane_u32::<0>(t121[0]);
					}
					t111 = regs2(t116);
				} else {
					t111 = ia06205cb649db67e(l, lid0, t104, t105, t107, t110, 4u32);
				}
				x7 = t111;
				let t122 = ceq_r(x7, t74);
				let mut t123 = Z2;
				let t124 = t104 & t122;
				let t125 = t104 & !t122;
				{
					t123 = bsl_r(t124, t74, t123);
				}
				if any(&t125) {
					let t126 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
					let t127 = x5 + t106;
					let t128: R<2>;
					let t129 = bits(&t125);
					if t129.count_ones() <= 2 {
						let t130 = words4(t126);
						let t131 = words2(t127);
						let t132 = words2(x7);
						let mut t133 = [0u32; 8];
						let mut t134 = t129;
						while t134 != 0 {
							let j = t134.trailing_zeros() as usize;
							t134 &= t134 - 1;
							let t135 = splat64((((t130[8 + j] as u64) << 32 | t130[j] as u64) as usize as *const u8) as usize as u64);
							let t136 = splat(t131[j]);
							let t137 = splat(t132[j]);
							let t138 = i3e28a35b8784092f(l, lid0, splat(u32::MAX), t135, t136, t137);
							t133[j] = vgetq_lane_u32::<0>(t138[0]);
						}
						t128 = regs2(t133);
					} else {
						t128 = i3e28a35b8784092f(l, lid0, t125, t126, t127, x7);
					}
					t123 = bsl_r(t125, t128, t123);
				}
				x8 = t123;
				let t139 = cge_r(x8, t79);
				let t140 = splat(57344u32);
				let t141 = clt_r(x8, t140);
				let t142 = t139 & t141;
				let t143 = t104 & t142;
				if any(&t143) {
					sta_u32(x1, t143, x7);
					let t144 = x6 - t77;
					let t145: R<2> = R(core::array::from_fn(|r| vshlq_u32(t144[r], vdupq_n_s32((10u32 & 31) as i32))));
					let t146 = splat(65536u32);
					let t147 = t146 + t145;
					let t148 = x8 - t79;
					let t149 = t147 + t148;
					res = bsl_r(t143, t149, res);
					live = live & !t143;
				}
			}
			if any(&live) {
				let t150: R<2>;
				let t151 = bits(&live);
				if t151.count_ones() <= 2 {
					let t152 = words2(x6);
					let mut t153 = [0u32; 8];
					let mut t154 = t151;
					while t154 != 0 {
						let j = t154.trailing_zeros() as usize;
						t154 &= t154 - 1;
						let t155 = splat(t152[j]);
						let t156 = i39de85c81bc55f60(l, lid0, splat(u32::MAX), t155);
						t153[j] = vgetq_lane_u32::<0>(t156[0]);
					}
					t150 = regs2(t153);
				} else {
					t150 = i39de85c81bc55f60(l, lid0, live, x6);
				}
				let mut t157 = Z2;
				let t158 = live & t150;
				let t159 = live & !t150;
				{
					t157 = bsl_r(t158, x6, t157);
				}
				{
					t157 = bsl_r(t159, t74, t157);
				}
				res = bsl_r(live, t157, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `order_open_items_inner`.
pub(super) unsafe fn i4bd897c91942b780(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = iaff57c858157707c(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `merge_open_items_n`.
#[inline]
pub(super) unsafe fn i4c4ae921d2e5a9dc(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `state_owner`.
pub(super) unsafe fn i4c5515736cf5a08c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4_32, mut x4_36, mut x4_40] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = i4f33b62979af996e(l, lid0, t0, x0, x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t0, t4);
		x4_32 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(32) as *const u8, t5, 64);
		let t6 = ix_on(t0, t4);
		x4_36 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(36) as *const u8, t6, 64);
		let t7 = ix_on(t0, t4);
		x4_40 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40) as *const u8, t7, 64);
		let t8 = cge_r(x2, x4_32);
		let t9 = t0 & t8;
		{
			let t10 = clt_r(x2, x4_36);
			let mut t11 = Z2;
			let t12 = t9 & t10;
			let t13 = t9 & !t10;
			{
				t11 = bsl_r(t12, x3, t11);
			}
			{
				t11 = bsl_r(t13, t1, t11);
			}
			res = bsl_r(t9, t11, res);
			live = live & !t9;
		}
		let t14 = t0 & live;
		if any(&t14) {
			x3 = x4_40;
		}
		let t15 = t0 & live;
		t0 = t0 & live;
	}
	if any(&live) {
		let t16 = splat(4294967295u32);
		res = bsl_r(live, t16, res);
		live = live & !live;
	}
	res
}

/// `cache_index_room`.
pub(super) unsafe fn i4c80674e5f009fa1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z2;
	let t0 = i664deaf38b72b8fe(l, lid0, live, x0);
	let t1 = splat(2u32);
	x1 = t1 * t0;
	let t2 = i22096ba073fa4f71(l, lid0, live, x0);
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = splat(16u32);
		let t7 = cgt_r(x1, t6);
		let mut t8 = Z2;
		let t9 = t4 & t7;
		let t10 = t4 & !t7;
		{
			t8 = bsl_r(t9, x1, t8);
		}
		{
			t8 = bsl_r(t10, t6, t8);
		}
		let t11 = splat(4u32);
		let t12 = t11 * t8;
		let t13 = splat(32u32);
		let t14 = t13 + t12;
		t3 = bsl_r(t4, t14, t3);
	}
	{
		let t15 = Z2;
		t3 = bsl_r(t5, t15, t3);
	}
	res = t3;
	return res;
}

/// `rr_of`.
pub(super) unsafe fn i4c8fadfa41542ed9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<4>, x4: R<4>, x5: R<4>) -> [[u8; 168]; 8] {
	let mut x6 = [[0u8; 168]; 8];
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 168]; 8] = [[0u8; 168]; 8];
	if !any(&live) { return res; }
	let t0 = x0 + x1;
	let t1 = iota(0u32);
	let t2 = words2(t1);
	stj_u64(live, t0, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 168));
	let t3 = x2 + x3;
	let t4 = words2(t1);
	stj_u64(live, t3, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t4[j] as usize * 168));
	let t5 = words2(t1);
	stj_u64(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t5[j] as usize * 168));
	let t6 = words2(t1);
	stj_u64(live, x5, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t6[j] as usize * 168));
	x7 = 0u32;
	loop {
		if !(x7 < 34u32) { break; }
		let t7 = x4 + splat64(352u32.wrapping_add(4u32.wrapping_mul(x7)) as u64);
		let t8 = lda_u32(t7, live);
		let t9 = words2(t1);
		stj_u32(live, t8, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t9[j] as usize * 168));
		let t10 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	for j in 0..8 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `layer_kills`.
pub(super) unsafe fn i4d41d030835182e7(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>) -> R<2> {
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
			icb5db07f631dced2(l, lid0, t41, t45, 1u32);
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

/// `text_same`.
pub(super) unsafe fn i4d80ccbcd239f669(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> R<2> {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i1f71eeb1ac36348e(l, lid0, live, x0);
	let t1 = i1f71eeb1ac36348e(l, lid0, live, x1);
	let mut t2 = live;
	loop {
		let t3 = splat(if true { u32::MAX } else { 0 });
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4: R<2>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = splat64(t0.as_ptr() as usize as u64);
				let t9 = i2c38be092f79a20e(l, lid0, splat(u32::MAX), t8);
				t6[j] = vgetq_lane_u32::<0>(t9[0]);
			}
			t4 = regs2(t6);
		} else {
			let t10 = splat64(t0.as_ptr() as usize as u64);
			t4 = i2c38be092f79a20e(l, lid0, t2, t10);
		}
		x4 = t4;
		let t11: R<2>;
		let t12 = bits(&t2);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 8];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = splat64(t1.as_ptr() as usize as u64);
				let t16 = i2c38be092f79a20e(l, lid0, splat(u32::MAX), t15);
				t13[j] = vgetq_lane_u32::<0>(t16[0]);
			}
			t11 = regs2(t13);
		} else {
			let t17 = splat64(t1.as_ptr() as usize as u64);
			t11 = i2c38be092f79a20e(l, lid0, t2, t17);
		}
		x5 = t11;
		let t18 = cne_r(x4, x5);
		let t19 = t2 & t18;
		{
			let t20 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t19, t20, res);
			live = live & !t19;
		}
		let t21 = t2 & live;
		if any(&t21) {
			let t22 = splat(0i32 as u32);
			let t23: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t22[r]))));
			let t24 = t21 & t23;
			{
				let t25 = splat((-1i32) as u32);
				let t26 = ceq_r(x4, t25);
				res = bsl_r(t24, t26, res);
				live = live & !t24;
			}
		}
		let t27 = t2 & live;
		t2 = t2 & live;
	}
	res
}

/// `consolidate_sketch_items_inner`.
pub(super) unsafe fn i4e44908ab43c1580(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i40f74f97c79241b1(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `rr_text`.
pub(super) unsafe fn i4e59c296b272ea83(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 24]; 8] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [Z2; 2];
	let mut x2_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	x2_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x2_0, live);
	let t1 = Z2;
	x2_8 = t1;
	x2_12 = t1;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	let t2 = addrs_w(x0, live);
	x2_0 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	let t3 = addrs_w(x2_0, live);
	let t4 = x0 + splat64(8u64);
	let t5: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t6 = ldj_u64(|j| (t5[j] as *const u8) as *const u8);
	let t7 = x0 + splat64(32u64);
	let t8: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	x2_8 = i034182bf913c0109(l, lid0, live, t6, t7, x1);
	let t9 = x0 + splat64(8u64);
	let t10: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	let t12 = x0 + splat64(32u64);
	let t13: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	x2_12 = i66814427849d11b5(l, lid0, live, t11, t12, x1);
	x2_16 = 0i32 != 0;
	let mut t14 = [[0u8; 24]; 8];
	let t15 = words4(x2_0);
	let t16 = words2(x2_8);
	let t17 = words2(x2_12);
	for j in 0..8 { (t14[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8); (t14[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t16[j]); (t14[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t17[j]); (t14[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t14[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t14[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t14[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `part_at`.
pub(super) unsafe fn i4e95350f6e635b18(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> [[u8; 24]; 8] {
	let [mut x2_0, mut x2_4, mut x2_8, mut x2_12, mut x2_16, mut x2_20] = [Z2; 6];
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t3, 64);
	let t5 = splat(4u32);
	let t6 = t5 * x1;
	let t7 = t4 + t6;
	let t8: R<2> = lo(t7);
	let t9 = t2 + cat_w(t8, Z2);
	x2_0 = lda_u32(t9, live);
	let t10 = ix_on(live, t0);
	let t11 = ld_u64(x0b as *const u8, t10, 64);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t12, 64);
	let t14 = splat(1u32);
	let t15 = x1 + t14;
	let t16 = t5 * t15;
	let t17 = t13 + t16;
	let t18: R<2> = lo(t17);
	let t19 = t11 + cat_w(t18, Z2);
	x2_4 = lda_u32(t19, live);
	let t20 = ix_on(live, t0);
	let t21 = ld_u64(x0b as *const u8, t20, 64);
	let t22 = ix_on(live, t0);
	let t23 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t22, 64);
	let t24 = t5 * x2_0;
	let t25 = t23 + t24;
	let t26: R<2> = lo(t25);
	let t27 = t21 + cat_w(t26, Z2);
	x2_8 = lda_u32(t27, live);
	let t28 = ix_on(live, t0);
	let t29 = ld_u64(x0b as *const u8, t28, 64);
	let t30 = ix_on(live, t0);
	let t31 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t30, 64);
	let t32 = t5 * x2_4;
	let t33 = t31 + t32;
	let t34: R<2> = lo(t33);
	let t35 = t29 + cat_w(t34, Z2);
	let t36 = lda_u32(t35, live);
	x2_12 = t36 - x2_8;
	let t37 = x2_4 - x2_0;
	x2_16 = t37 - x2_12;
	x2_20 = x2_0 - x2_8;
	let mut t38 = [[0u8; 24]; 8];
	let t39 = words2(x2_0);
	let t40 = words2(x2_4);
	let t41 = words2(x2_8);
	let t42 = words2(x2_12);
	let t43 = words2(x2_16);
	let t44 = words2(x2_20);
	for j in 0..8 { (t38[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t39[j]); (t38[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t40[j]); (t38[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t41[j]); (t38[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t42[j]); (t38[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t43[j]); (t38[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t44[j]); }
	for j in 0..8 { { res[j] = (((t38.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `layer_of`.
pub(super) unsafe fn i4f33b62979af996e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 64]; 8] {
	let mut x3_52: u32 = 0;
	let [mut x3_32, mut x3_36, mut x3_40, mut x3_44, mut x3_48] = [Z2; 5];
	let [mut x2, mut x3_0, mut x3_8, mut x3_16, mut x3_24, mut x3_56] = [Z4; 6];
	let mut live = k;
	let mut res: [[u8; 64]; 8] = [[0u8; 64]; 8];
	if !any(&live) { return res; }
	x2 = ia3e80698c8502d14(l, lid0, live, x0, x1);
	let t0 = addrs_w(x2, live);
	let t1 = x2 + splat64(336u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
	let t3 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	x3_0 = x2 + t3;
	let t4 = addrs_w(x3_0, live);
	let t5 = x2 + splat64(344u64);
	let t6: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
	let t7 = ldj_u64(|j| (t6[j] as *const u8) as *const u8);
	x3_8 = x2 + t7;
	let t8 = addrs_w(x3_8, live);
	let t9 = x2 + splat64(352u64);
	let t10: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	x3_16 = x2 + t11;
	let t12 = addrs_w(x3_16, live);
	x3_32 = ied1a1717c6a5b3c8(l, lid0, live, x3_0);
	x3_36 = i4a899bcd0288cc4e(l, lid0, live, x3_0);
	let t13 = x3_0 + splat64(4u64);
	let t14: [usize; 8] = core::array::from_fn(|j| t4[j].wrapping_add(4u64 as u64 as usize));
	let t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
	let t16 = splat(64u32);
	let t17 = t15 & t16;
	let t18 = Z2;
	let t19 = cne_r(t17, t18);
	let mut t20 = Z2;
	let t21 = live & t19;
	let t22 = live & !t19;
	{
		let t23 = x3_0 + splat64(208u64);
		let t24: [usize; 8] = core::array::from_fn(|j| t4[j].wrapping_add(208u64 as u64 as usize));
		let t25 = ldj_u32(|j| (t24[j] as *const u8) as *const u8);
		t20 = bsl_r(t21, t25, t20);
	}
	{
		let t26 = splat(4294967295u32);
		t20 = bsl_r(t22, t26, t20);
	}
	x3_40 = t20;
	let t27 = x2 + splat64(424u64);
	let t28: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(424u64 as u64 as usize));
	x3_44 = ldj_u32(|j| (t28[j] as *const u8) as *const u8);
	let t29 = x2 + splat64(428u64);
	let t30: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(428u64 as u64 as usize));
	x3_48 = ldj_u32(|j| (t30[j] as *const u8) as *const u8);
	let t31 = x2 + splat64(424u64);
	let t32: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(424u64 as u64 as usize));
	let t33 = t31 + splat64(48u64);
	let t34: [usize; 8] = core::array::from_fn(|j| t32[j].wrapping_add(48u64 as u64 as usize));
	x3_24 = t33;
	let t35 = addrs_w(x3_24, live);
	x3_56 = i2f5f39f1efc582e8(l, lid0, live, x0);
	let t36 = addrs_w(x3_56, live);
	let mut t37 = [[0u8; 64]; 8];
	let t38 = words4(x3_0);
	let t39 = words4(x3_8);
	let t40 = words4(x3_16);
	let t41 = words4(x3_24);
	let t42 = words2(x3_32);
	let t43 = words2(x3_36);
	let t44 = words2(x3_40);
	let t45 = words2(x3_44);
	let t46 = words2(x3_48);
	let t47 = words4(x3_56);
	for j in 0..8 { (t37[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t38[8 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(((t39[8 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t40[8 + j] as u64) << 32 | t40[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(24) as *mut *const u8).write_unaligned(((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t42[j]); (t37[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t43[j]); (t37[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t44[j]); (t37[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t45[j]); (t37[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t46[j]); (t37[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(x3_52); (t37[j].as_mut_ptr().add(56) as *mut *const u8).write_unaligned(((t47[8 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8); }
	for j in 0..8 { { res[j] = (((t37.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `runs_claim`.
pub(super) unsafe fn i4f68bfb41868674e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(332u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(336u64);
	x3 = i1e5b5188ef48fa5e(l, lid0, live, t1, x1);
	let t2 = x3 + x1;
	let t3 = cgt_r(t2, x2);
	let t4 = live & t3;
	if any(&t4) {
		let t5 = x0 + splat64(340u64);
		let t6 = x3 + x1;
		let t7 = cgt_r(x3, x2);
		let mut t8 = Z2;
		let t9 = t4 & t7;
		let t10 = t4 & !t7;
		{
			t8 = bsl_r(t9, x3, t8);
		}
		{
			t8 = bsl_r(t10, x2, t8);
		}
		let t11 = t6 - t8;
		let t12 = i53c6808f93654530(l, lid0, t4, t5, t11);
		let t13 = splat(4294967295u32);
		res = bsl_r(t4, t13, res);
		live = live & !t4;
	}
	if any(&live) {
		res = bsl_r(live, x3, res);
		live = live & !live;
	}
	res
}

/// `part_of`.
pub(super) unsafe fn i50752f940510488f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<4> {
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
		let t21 = id42bb18d0d495699(l, lid0, t8, x0b, x0i, t20, x3);
		t6 = bsl_w(t8, t21, t6);
	}
	res = t6;
	return res;
}

/// `span_set`.
pub(super) unsafe fn i50b1cfffbbf9ec63(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>, x4: u32) {
	let mut x5 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(!x4.wrapping_sub(1u32));
	let t1 = x1 & t0;
	x5 = cat_w(lo(t1), Z2);
	let t2 = Z2;
	let t3 = ceq_r(x3, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = splat(0i32 as u32);
		t4 = bsl_r(t5, t7, t4);
	}
	{
		let t8: R<2> = lo(x2);
		let t9 = cat_w(t8, Z2) - x5;
		let t10: u64 = (x4 as i64) as u64;
		let t11 = splat(t10 as u32);
		let t12 = splat((t10 >> 32) as u32);
		let (mut t13xl, mut t13xh, mut t13yl, mut t13yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
		vst1q_u32(t13xl.as_mut_ptr().add(0), t9[0]); vst1q_u32(t13xh.as_mut_ptr().add(0), t9[2]); vst1q_u32(t13yl.as_mut_ptr().add(0), t11[0]); vst1q_u32(t13yh.as_mut_ptr().add(0), t12[0]);
		vst1q_u32(t13xl.as_mut_ptr().add(4), t9[1]); vst1q_u32(t13xh.as_mut_ptr().add(4), t9[3]); vst1q_u32(t13yl.as_mut_ptr().add(4), t11[1]); vst1q_u32(t13yh.as_mut_ptr().add(4), t12[1]);
		for j in 0..8 { let q = (((t13xh[j] as u64) << 32 | t13xl[j] as u64) as i64).checked_div(((t13yh[j] as u64) << 32 | t13yl[j] as u64) as i64).unwrap_or(0) as u64; t13xl[j] = q as u32; t13xh[j] = (q >> 32) as u32; }
		let t14: R<2> = R([vld1q_u32(t13xl.as_ptr().add(0)), vld1q_u32(t13xl.as_ptr().add(4))]);
		let t15: R<2> = R([vld1q_u32(t13xh.as_ptr().add(0)), vld1q_u32(t13xh.as_ptr().add(4))]);
		let t16 = cat_w(t14, t15);
		let t17: R<2> = lo(t16);
		t4 = bsl_r(t6, t17, t4);
	}
	let t18: R<2> = lo(x1);
	let t19 = x0 + cat_w(t18, Z2);
	sta_u32(t19, live, t4);
	let t20 = splat(4u32);
	let t21 = x1 + t20;
	let t22: R<2> = lo(t21);
	let t23 = x0 + cat_w(t22, Z2);
	sta_u32(t23, live, x3);
}

/// `clif_f16_number`.
pub(super) unsafe fn i50d6e7488dd080b3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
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
			let t14 = splat64((((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8) as usize as u64);
			let t15 = splat64((((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8) as usize as u64);
			let t16 = splat(t11[j]);
			let t17 = icf2d0c9a2e609b67(l, lid0, splat(u32::MAX), t14, t15, 0u32, t16);
			t12[j] = vgetq_lane_u32::<0>(t17[0]);
			t12[8 + j] = vgetq_lane_u32::<0>(t17[2]);
		}
		t7 = regs4(t12);
		x5 = lo(t7);
		let t18 = x3 - x4;
		let t19: R<2>;
		let t20 = bits(&live);
		if t20.count_ones() <= 2 {
			let t21 = words4(x0);
			let t22 = words4(x1);
			let mut t23 = [0u32; 8];
			let mut t24 = t20;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = splat64((((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8) as usize as u64);
				let t26 = splat64((((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8) as usize as u64);
				let t27 = iac9fa283c5a82b22(l, lid0, splat(u32::MAX), t25, t26, 80u32);
				t23[j] = vgetq_lane_u32::<0>(t27[0]);
			}
			t19 = regs2(t23);
		} else {
			t19 = iac9fa283c5a82b22(l, lid0, live, x0, x1, 80u32);
		}
		let t28 = t18 * t19;
		let t29 = x4 + t28;
		let t30 = t29 + x5;
		res = bsl_r(live, t30, res);
		live = live & !live;
	}
	res
}

/// `intern_scan_inner`.
pub(super) unsafe fn i50db008c19b21dcc(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x19: u32 = 0;
	let mut x26: *const u8 = core::ptr::null();
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x34: u32 = 0;
	let mut x48: u32 = 0;
	let mut x49: u32 = 0;
	let mut x50: u32 = 0;
	let [mut x11, mut x13, mut x18, mut x20, mut x21, mut x31, mut x32, mut x33, mut x35, mut x36, mut x42, mut x43, mut x45, mut x46, mut x47, mut x56, mut x57, mut x29_0, mut x37_0, mut x38_0, mut x29_4, mut x29_8, mut x29_12, mut x29_16, mut x29_20, mut x29_24, mut x29_25, mut x29_26, mut x29_28] = [Z2; 29];
	let [mut x17, mut x22, mut x23, mut x24, mut x25, mut x30, mut x39, mut x40, mut x41, mut x44, mut x51, mut x52, mut x53, mut x54, mut x55] = [Z4; 15];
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
	let t20 = idec3918503443a98(l, lid0, splat(u32::MAX), arg0, arg1, arg2);
	let t21 = splat64(arg0 as usize as u64);
	let t22 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t23 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t21, t22);
	let t24 = if27bf974fa23f35c(l, lid0, splat(u32::MAX), t23);
	let t25 = splat64(arg0 as usize as u64);
	let t26 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t25, t26);
	let t27 = addrs_w(x17, splat(u32::MAX));
	let t28 = iota(0u32);
	let t29 = ld_u64((t20.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t28, 168);
	x18 = i0b3293532b113252(l, lid0, splat(u32::MAX), t29);
	let t30 = ld_u64((t20.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t28, 168);
	let t31 = splat(1u32);
	let t32 = x18 - t31;
	let t33 = ibef4860cc9073cb2(l, lid0, splat(u32::MAX), t30, t32);
	let t34 = i04ec4068530168dd(l, lid0, splat(u32::MAX), t33.as_ptr() as *const u8, 0u32);
	let t35 = i5efa6e2defe81bd8(l, lid0, splat(u32::MAX), t24.as_ptr() as *const u8, 0u32, t33.as_ptr() as *const u8, 0u32, t34);
	let t36 = splat(4294967295u32);
	let t37 = ceq_r(t35, t36);
	let mut t38 = Z2;
	let t39 = !t37;
	{
		t38 = bsl_r(t37, x18, t38);
	}
	{
		t38 = bsl_r(t39, t0, t38);
	}
	x20 = t38;
	let t40 = splat(2u32);
	let t41 = x20 + t40;
	let t42 = ib4d4ea5f521330a7(l, lid0, splat(u32::MAX), x17);
	let t43 = t40 * t42;
	x21 = t41 + t43;
	x22 = i94742e32ad37e98d(l, lid0, splat(u32::MAX), t24.as_ptr() as *const u8, 0u32, 0u32);
	x23 = i94742e32ad37e98d(l, lid0, splat(u32::MAX), t24.as_ptr() as *const u8, 0u32, 16u32);
	x24 = i94742e32ad37e98d(l, lid0, splat(u32::MAX), t24.as_ptr() as *const u8, 0u32, 24u32);
	let t44 = i94742e32ad37e98d(l, lid0, splat(u32::MAX), t24.as_ptr() as *const u8, 0u32, 48u32);
	let t45 = t44 + splat64(1u64);
	let t46 = splat(4u32);
	let (mut t47xl, mut t47xh, mut t47yl, mut t47yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
	vst1q_u32(t47xl.as_mut_ptr().add(0), t45[0]); vst1q_u32(t47xh.as_mut_ptr().add(0), t45[2]); vst1q_u32(t47yl.as_mut_ptr().add(0), t46[0]); vst1q_u32(t47yh.as_mut_ptr().add(0), Z);
	vst1q_u32(t47xl.as_mut_ptr().add(4), t45[1]); vst1q_u32(t47xh.as_mut_ptr().add(4), t45[3]); vst1q_u32(t47yl.as_mut_ptr().add(4), t46[1]); vst1q_u32(t47yh.as_mut_ptr().add(4), Z);
	for j in 0..8 { let q = (((t47xh[j] as u64) << 32 | t47xl[j] as u64) as u64).checked_div(((t47yh[j] as u64) << 32 | t47yl[j] as u64) as u64).unwrap_or(0) as u64; t47xl[j] = q as u32; t47xh[j] = (q >> 32) as u32; }
	let t48: R<2> = R([vld1q_u32(t47xl.as_ptr().add(0)), vld1q_u32(t47xl.as_ptr().add(4))]);
	let t49: R<2> = R([vld1q_u32(t47xh.as_ptr().add(0)), vld1q_u32(t47xh.as_ptr().add(4))]);
	let t50 = cat_w(t48, t49);
	x25 = t50 * splat64(3u64);
	x26 = arg8_x7.wrapping_add((2u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize);
	x27 = 0u32;
	let mut t51 = live;
	loop {
		let t52 = splat(x27);
		let t53 = clt_r(t52, x21);
		t51 = t51 & t53;
		if !any(&t51) { break; }
		x28 = x9.wrapping_add(x27);
		x29_24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x29_25 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x29_28 = t36;
		let t54 = iota(x28);
		let t55 = clt_r(t54, x21);
		let t56 = t51 & t55;
		if any(&t56) {
			let t57: R<2> = R(core::array::from_fn(|r| vmulq_u32(t28[r], vdupq_n_u32(168))));
			let t58: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t28[r], vdupq_n_u32(168))));
			let t59 = cat_w(lo(t57), lo(t58));
			let t60 = splat64((t20.as_ptr() as *const u8) as usize as u64) + t59;
			let t61 = cat_w(lo(t60), hi(t60));
			let t62 = ia0132737aa741174(l, lid0, t56, t61, x17, x20, t54);
			let t63 = ix_on(t56, t28);
			let t64 = ld_u32((t62.as_ptr() as *const u8) as *const u8, t63, 32);
			x29_0 = bsl_r(t56, t64, x29_0);
			let t65 = ix_on(t56, t28);
			let t66 = ld_u32((t62.as_ptr() as *const u8).wrapping_add(4) as *const u8, t65, 32);
			x29_4 = bsl_r(t56, t66, x29_4);
			let t67 = ix_on(t56, t28);
			let t68 = ld_u32((t62.as_ptr() as *const u8).wrapping_add(8) as *const u8, t67, 32);
			x29_8 = bsl_r(t56, t68, x29_8);
			let t69 = ix_on(t56, t28);
			let t70 = ld_u32((t62.as_ptr() as *const u8).wrapping_add(12) as *const u8, t69, 32);
			x29_12 = bsl_r(t56, t70, x29_12);
			let t71 = ix_on(t56, t28);
			let t72 = ld_u32((t62.as_ptr() as *const u8).wrapping_add(16) as *const u8, t71, 32);
			x29_16 = bsl_r(t56, t72, x29_16);
			let t73 = ix_on(t56, t28);
			let t74 = ld_u32((t62.as_ptr() as *const u8).wrapping_add(20) as *const u8, t73, 32);
			x29_20 = bsl_r(t56, t74, x29_20);
			let t75 = ix_on(t56, t28);
			let t76 = ld_u8((t62.as_ptr() as *const u8).wrapping_add(24) as *const u8, t75, 32);
			let t77 = tst_r(t76, t76);
			x29_24 = bsl_r(t56, t77, x29_24);
			let t78 = ix_on(t56, t28);
			let t79 = ld_u8((t62.as_ptr() as *const u8).wrapping_add(25) as *const u8, t78, 32);
			let t80 = tst_r(t79, t79);
			x29_25 = bsl_r(t56, t80, x29_25);
			let t81 = ix_on(t56, t28);
			let t82 = ld_u16((t62.as_ptr() as *const u8).wrapping_add(26) as *const u8, t81, 32);
			x29_26 = bsl_r(t56, t82, x29_26);
			let t83 = ix_on(t56, t28);
			let t84 = ld_u32((t62.as_ptr() as *const u8).wrapping_add(28) as *const u8, t83, 32);
			x29_28 = bsl_r(t56, t84, x29_28);
		}
		let mut t85 = Z4;
		let t86 = t51 & x29_24;
		let t87 = t51 & !x29_24;
		if any(&t86) {
			let mut t88 = [[0u8; 32]; 8];
			let t89 = words2(x29_0);
			let t90 = words2(x29_4);
			let t91 = words2(x29_8);
			let t92 = words2(x29_12);
			let t93 = words2(x29_16);
			let t94 = words2(x29_20);
			let t95 = words2(x29_24);
			let t96 = words2(x29_25);
			let t97 = words2(x29_26);
			let t98 = words2(x29_28);
			for j in 0..8 { (t88[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t89[j]); (t88[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t90[j]); (t88[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t91[j]); (t88[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t92[j]); (t88[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t93[j]); (t88[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t94[j]); (t88[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t95[j] != 0); (t88[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t96[j] != 0); (t88[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t97[j] as u16); (t88[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t98[j]); }
			let t99: R<4>;
			let t100 = bits(&t86);
			if t100.count_ones() <= 2 {
				let mut t101 = [0u32; 16];
				let mut t102 = t100;
				while t102 != 0 {
					let j = t102.trailing_zeros() as usize;
					t102 &= t102 - 1;
					let t103: *const u8 = ((t88.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t104 = i9dea96b08d7ce4b8(l, lid0, splat(u32::MAX), t103);
					t101[j] = vgetq_lane_u32::<0>(t104[0]);
					t101[8 + j] = vgetq_lane_u32::<0>(t104[2]);
				}
				t99 = regs4(t101);
			} else {
				t99 = i39052cfa49aa3a92(l, lid0, t86, t88.as_ptr() as *const u8, 0u32);
			}
			t85 = bsl_w(t86, t99, t85);
		}
		{
			let t105 = splat64(0u64);
			t85 = bsl_w(t87, t105, t85);
		}
		x30 = t85;
		let mut t106 = Z2;
		let t107 = t51 & x29_24;
		let t108 = t51 & !x29_24;
		if any(&t107) {
			let mut t109 = [[0u8; 32]; 8];
			let t110 = words2(x29_0);
			let t111 = words2(x29_4);
			let t112 = words2(x29_8);
			let t113 = words2(x29_12);
			let t114 = words2(x29_16);
			let t115 = words2(x29_20);
			let t116 = words2(x29_24);
			let t117 = words2(x29_25);
			let t118 = words2(x29_26);
			let t119 = words2(x29_28);
			for j in 0..8 { (t109[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t110[j]); (t109[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t111[j]); (t109[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t112[j]); (t109[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t113[j]); (t109[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t114[j]); (t109[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t115[j]); (t109[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t116[j] != 0); (t109[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t117[j] != 0); (t109[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t118[j] as u16); (t109[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t119[j]); }
			let t120: R<2>;
			let t121 = bits(&t107);
			if t121.count_ones() <= 2 {
				let t122 = words4(x30);
				let mut t123 = [0u32; 8];
				let mut t124 = t121;
				while t124 != 0 {
					let j = t124.trailing_zeros() as usize;
					t124 &= t124 - 1;
					let t125: *const u8 = ((t24.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					let t126: *const u8 = ((t109.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t127 = splat64((t122[8 + j] as u64) << 32 | t122[j] as u64);
					let t128 = i0c9df1e9f611f822(l, lid0, splat(u32::MAX), t125, t126, t127);
					t123[j] = vgetq_lane_u32::<0>(t128[0]);
				}
				t120 = regs2(t123);
			} else {
				t120 = ifc3460c32b5bc6b6(l, lid0, t107, t24.as_ptr() as *const u8, 0u32, t109.as_ptr() as *const u8, 0u32, x30);
			}
			t106 = bsl_r(t107, t120, t106);
		}
		{
			t106 = bsl_r(t108, t36, t106);
		}
		x31 = t106;
		let t129 = x29_24 & x29_25;
		let t130 = ceq_r(x31, t36);
		x32 = t129 & t130;
		let mut t131 = Z2;
		let t132 = t51 & x32;
		let t133 = t51 & !x32;
		{
			t131 = bsl_r(t132, t54, t131);
		}
		{
			t131 = bsl_r(t133, t36, t131);
		}
		if ((x9.wrapping_mul(2u32)) as u64) + 7 * ((2u32) as u64) <= u32::MAX as u64 {
			let t134 = (arg8_x7 as *mut u32).add(x9.wrapping_mul(2u32) as usize);
			let t135 = 2u32 as usize;
			stj_u32(t51, t131, |j| t134.add(j * t135) as *mut u8);
		} else {
			let t136: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(2u32))));
			let t137 = words2(t136);
			stj_u32(t51, t131, |j| (arg8_x7 as *mut u32).add(t137[j] as usize) as *mut u8);
		}
		let t138: R<2> = lo(x30);
		if ((x9.wrapping_mul(2u32).wrapping_add(1u32)) as u64) + 7 * ((2u32) as u64) <= u32::MAX as u64 {
			let t139 = (arg8_x7 as *mut u32).add(x9.wrapping_mul(2u32).wrapping_add(1u32) as usize);
			let t140 = 2u32 as usize;
			stj_u32(t51, t138, |j| t139.add(j * t140) as *mut u8);
		} else {
			let t141: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32).wrapping_add(1u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(2u32))));
			let t142 = words2(t141);
			stj_u32(t51, t138, |j| (arg8_x7 as *mut u32).add(t142[j] as usize) as *mut u8);
		}
		i07563fa947a53de0(l, lid0, t51);
		x33 = t36;
		x34 = 0u32;
		let mut t143 = t51;
		loop {
			let t144 = iota(x9);
			let t145 = splat(x34);
			let t146 = cgt_r(t144, t145);
			let t147 = x32 & t146;
			let t148 = ceq_r(x33, t36);
			let t149 = t147 & t148;
			t143 = t143 & t149;
			if !any(&t143) { break; }
			let mut t150 = splat(if (arg8_x7.wrapping_add((2u32.wrapping_mul(x34) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 4294967295u32 { u32::MAX } else { 0 });
			if ((((arg8_x7.wrapping_add(((((2u32).wrapping_mul(x34)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (4294967295u32))) {
				let t151: R<2> = lo(x30);
				let t152 = splat((arg8_x7.wrapping_add((2u32.wrapping_mul(x34).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t150 = ceq_r(t152, t151);
			}
			let t153 = t143 & t150;
			let mut t154: R<2> = t150;
			if any(&t153) {
				let t155: u32 = (arg8_x7.wrapping_add((2u32.wrapping_mul(x34) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				let t156: R<2> = R(core::array::from_fn(|r| vmulq_u32(t28[r], vdupq_n_u32(168))));
				let t157: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t28[r], vdupq_n_u32(168))));
				let t158 = cat_w(lo(t156), lo(t157));
				let t159 = splat64((t20.as_ptr() as *const u8) as usize as u64) + t158;
				let t160 = cat_w(lo(t159), hi(t159));
				let t161 = splat(t155);
				let t162 = ia0132737aa741174(l, lid0, t153, t160, x17, x20, t161);
				let mut t163 = [[0u8; 32]; 8];
				let t164 = words2(x29_0);
				let t165 = words2(x29_4);
				let t166 = words2(x29_8);
				let t167 = words2(x29_12);
				let t168 = words2(x29_16);
				let t169 = words2(x29_20);
				let t170 = words2(x29_24);
				let t171 = words2(x29_25);
				let t172 = words2(x29_26);
				let t173 = words2(x29_28);
				for j in 0..8 { (t163[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t164[j]); (t163[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t165[j]); (t163[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t166[j]); (t163[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t167[j]); (t163[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t168[j]); (t163[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t169[j]); (t163[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t170[j] != 0); (t163[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t171[j] != 0); (t163[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t172[j] as u16); (t163[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t173[j]); }
				let t174: R<2>;
				let t175 = bits(&t153);
				if t175.count_ones() <= 2 {
					let mut t176 = [0u32; 8];
					let mut t177 = t175;
					while t177 != 0 {
						let j = t177.trailing_zeros() as usize;
						t177 &= t177 - 1;
						let t178: *const u8 = ((t162.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t179: *const u8 = ((t163.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t180 = i4d80ccbcd239f669(l, lid0, splat(u32::MAX), t178, t179);
						t176[j] = vgetq_lane_u32::<0>(t180[0]);
					}
					t174 = regs2(t176);
				} else {
					t174 = i966d3c0847f26909(l, lid0, t153, t162.as_ptr() as *const u8, 0u32, t163.as_ptr() as *const u8, 0u32);
				}
				t154 = bsl_r(t153, t174, t154);
			}
			let t181 = t143 & t154;
			{
				let t182 = splat(x34);
				x33 = bsl_r(t181, t182, x33);
			}
			let t183 = t143 & live;
			let t184 = x34;
			x34 = x34.wrapping_add(1u32);
		}
		let t185 = ceq_r(x33, t36);
		x35 = x32 & t185;
		let mut t186 = Z2;
		let t187 = t51 & x35;
		let t188 = t51 & !x35;
		if any(&t187) {
			let mut t189 = [[0u8; 32]; 8];
			let t190 = words2(x29_0);
			let t191 = words2(x29_4);
			let t192 = words2(x29_8);
			let t193 = words2(x29_12);
			let t194 = words2(x29_16);
			let t195 = words2(x29_20);
			let t196 = words2(x29_24);
			let t197 = words2(x29_25);
			let t198 = words2(x29_26);
			let t199 = words2(x29_28);
			for j in 0..8 { (t189[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t190[j]); (t189[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t191[j]); (t189[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t192[j]); (t189[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t193[j]); (t189[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t194[j]); (t189[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t195[j]); (t189[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t196[j] != 0); (t189[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t197[j] != 0); (t189[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t198[j] as u16); (t189[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t199[j]); }
			let t200: R<2>;
			let t201 = bits(&t187);
			if t201.count_ones() <= 2 {
				let mut t202 = [0u32; 8];
				let mut t203 = t201;
				while t203 != 0 {
					let j = t203.trailing_zeros() as usize;
					t203 &= t203 - 1;
					let t204: *const u8 = ((t189.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t205 = i3df5aee45cd31748(l, lid0, splat(u32::MAX), t204);
					t202[j] = vgetq_lane_u32::<0>(t205[0]);
				}
				t200 = regs2(t202);
			} else {
				t200 = icf674ca988a35b2f(l, lid0, t187, t189.as_ptr() as *const u8, 0u32);
			}
			t186 = bsl_r(t187, t200, t186);
		}
		{
			t186 = bsl_r(t188, t0, t186);
		}
		x36 = t186;
		let mut t206 = Z2;
		let t207 = t51 & x35;
		let t208 = t51 & !x35;
		{
			t206 = bsl_r(t207, t31, t206);
		}
		{
			t206 = bsl_r(t208, t0, t206);
		}
		let t209 = i0f499d605d2cc203(l, lid0, t51, t206, x9, x10, arg8);
		let t210 = ix_on(t51, t28);
		x37_0 = ld_u32((t209.as_ptr() as *const u8) as *const u8, t210, 8);
		let t211 = i0f499d605d2cc203(l, lid0, t51, x36, x9, x10, arg8);
		let t212 = ix_on(t51, t28);
		x38_0 = ld_u32((t211.as_ptr() as *const u8) as *const u8, t212, 8);
		let t213: R<4>;
		let t214 = bits(&t51);
		if t214.count_ones() <= 2 {
			let mut t215 = [0u32; 16];
			let mut t216 = t214;
			while t216 != 0 {
				let j = t216.trailing_zeros() as usize;
				t216 &= t216 - 1;
				let t217: *const u8 = ((t24.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
				let t218 = id2dae77b81836d5d(l, lid0, splat(u32::MAX), t217, 32u32);
				let t219: u64 = t218;
				t215[j] = t219 as u32;
				t215[8 + j] = (t219 >> 32) as u32;
			}
			t213 = regs4(t215);
		} else {
			t213 = i94742e32ad37e98d(l, lid0, t51, t24.as_ptr() as *const u8, 0u32, 32u32);
		}
		x39 = t213;
		let t220: R<4>;
		let t221 = bits(&t51);
		if t221.count_ones() <= 2 {
			let mut t222 = [0u32; 16];
			let mut t223 = t221;
			while t223 != 0 {
				let j = t223.trailing_zeros() as usize;
				t223 &= t223 - 1;
				let t224: *const u8 = ((t24.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
				let t225 = id2dae77b81836d5d(l, lid0, splat(u32::MAX), t224, 40u32);
				let t226: u64 = t225;
				t222[j] = t226 as u32;
				t222[8 + j] = (t226 >> 32) as u32;
			}
			t220 = regs4(t222);
		} else {
			t220 = i94742e32ad37e98d(l, lid0, t51, t24.as_ptr() as *const u8, 0u32, 40u32);
		}
		x40 = t220;
		let t227: R<4>;
		let t228 = bits(&t51);
		if t228.count_ones() <= 2 {
			let mut t229 = [0u32; 16];
			let mut t230 = t228;
			while t230 != 0 {
				let j = t230.trailing_zeros() as usize;
				t230 &= t230 - 1;
				let t231: *const u8 = ((t24.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
				let t232 = id2dae77b81836d5d(l, lid0, splat(u32::MAX), t231, 56u32);
				let t233: u64 = t232;
				t229[j] = t233 as u32;
				t229[8 + j] = (t233 >> 32) as u32;
			}
			t227 = regs4(t229);
		} else {
			t227 = i94742e32ad37e98d(l, lid0, t51, t24.as_ptr() as *const u8, 0u32, 56u32);
		}
		x41 = t227;
		let t234: R<2> = lo(x37_0);
		let t235 = x39 + cat_w(t234, Z2);
		let t236 = lt64(t235, x23);
		let t237 = x35 & t236;
		let t238: R<2> = lo(x38_0);
		let t239 = x40 + cat_w(t238, Z2);
		let t240: R<2> = lo(x36);
		let t241 = t239 + cat_w(t240, Z2);
		let t242 = ge64(x24, t241);
		let t243 = t237 & t242;
		let t244: R<2> = lo(x37_0);
		let t245 = x41 + cat_w(t244, Z2);
		let t246 = lt64(t245, x25);
		x42 = t243 & t246;
		x43 = t36;
		let t247 = t51 & x42;
		if any(&t247) {
			let t248: R<4>;
			let t249 = bits(&t247);
			if t249.count_ones() <= 2 {
				let mut t250 = [0u32; 16];
				let mut t251 = t249;
				while t251 != 0 {
					let j = t251.trailing_zeros() as usize;
					t251 &= t251 - 1;
					let t252: *const u8 = ((t24.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					let t253 = i7cfc61b6699ca9a1(l, lid0, splat(u32::MAX), t252, 88u32, 1u32);
					let t254: u64 = t253;
					t250[j] = t254 as u32;
					t250[8 + j] = (t254 >> 32) as u32;
				}
				t248 = regs4(t250);
			} else {
				t248 = if0f44f51c8598e87(l, lid0, t247, t24.as_ptr() as *const u8, 0u32, 88u32, 1u32);
			}
			let t255 = t248 + x40;
			let t256: R<2> = lo(x38_0);
			x44 = t255 + cat_w(t256, Z2);
			x45 = x29_8;
			let mut t257 = t247;
			loop {
				let mut t258 = [[0u8; 32]; 8];
				let t259 = words2(x29_0);
				let t260 = words2(x29_4);
				let t261 = words2(x29_8);
				let t262 = words2(x29_12);
				let t263 = words2(x29_16);
				let t264 = words2(x29_20);
				let t265 = words2(x29_24);
				let t266 = words2(x29_25);
				let t267 = words2(x29_26);
				let t268 = words2(x29_28);
				for j in 0..8 { (t258[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t259[j]); (t258[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t260[j]); (t258[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t261[j]); (t258[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t262[j]); (t258[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t263[j]); (t258[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t264[j]); (t258[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t265[j] != 0); (t258[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t266[j] != 0); (t258[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t267[j] as u16); (t258[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t268[j]); }
				let t269 = t258.as_ptr() as *const u8;
				let t270 = i322123045216bc8b(l, lid0, t257, t269, 0u32, &mut x45, &mut x46);
				x47 = bsl_r(t257, t270, x47);
				let t271 = cne_r(t270, t0);
				let t272 = cne_r(x47, t36);
				let t273 = t271 & t272;
				t257 = t257 & t273;
				if !any(&t257) { break; }
				x48 = 0u32;
				let mut t274 = t257;
				loop {
					let t275 = splat(x48);
					let t276 = clt_r(t275, x47);
					t274 = t274 & t276;
					if !any(&t274) { break; }
					let t277: R<2> = R(core::array::from_fn(|r| vshlq_u32(x46[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x48) & 31) as i32)))));
					let t278: R<2> = R(core::array::from_fn(|r| vandq_u32(t277[r], vdupq_n_u32(255))));
					let t279 = ix_on(t274, t28);
					let t280 = ld_u64((t24.as_ptr() as *const u8) as *const u8, t279, 16);
					let t281 = x44 + splat64(1u64);
					let t282 = x44;
					x44 = bsl_w(t274, t281, x44);
					let t283 = t280 + t282;
					sta_u8(t283, t274, t278);
					let t284 = t274 & live;
					let t285 = x48;
					x48 = x48.wrapping_add(1u32);
				}
			}
			let t286: R<2> = lo(x38_0);
			let t287 = x40 + cat_w(t286, Z2);
			let t288: R<2> = lo(x36);
			let t289 = t287 + cat_w(t288, Z2);
			let t290 = ix_on(t247, t28);
			let t291 = ld_u64((t24.as_ptr() as *const u8) as *const u8, t290, 16);
			let t292: R<4>;
			let t293 = bits(&t247);
			if t293.count_ones() <= 2 {
				let mut t294 = [0u32; 16];
				let mut t295 = t293;
				while t295 != 0 {
					let j = t295.trailing_zeros() as usize;
					t295 &= t295 - 1;
					let t296: *const u8 = ((t24.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					let t297 = i7cfc61b6699ca9a1(l, lid0, splat(u32::MAX), t296, 64u32, 8u32);
					let t298: u64 = t297;
					t294[j] = t298 as u32;
					t294[8 + j] = (t298 >> 32) as u32;
				}
				t292 = regs4(t294);
			} else {
				t292 = if0f44f51c8598e87(l, lid0, t247, t24.as_ptr() as *const u8, 0u32, 64u32, 8u32);
			}
			let t299: R<2> = lo(x37_0);
			let t300 = x39 + cat_w(t299, Z2);
			let t301 = splat64(8u64) * t300;
			let t302 = t292 + t301;
			let t303 = t291 + t302;
			sta_u64(t303, t247, t289);
			let t304 = ix_on(t247, t28);
			let t305 = ld_u64((t24.as_ptr() as *const u8) as *const u8, t304, 16);
			let t306: R<4>;
			let t307 = bits(&t247);
			if t307.count_ones() <= 2 {
				let mut t308 = [0u32; 16];
				let mut t309 = t307;
				while t309 != 0 {
					let j = t309.trailing_zeros() as usize;
					t309 &= t309 - 1;
					let t310: *const u8 = ((t24.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					let t311 = i7cfc61b6699ca9a1(l, lid0, splat(u32::MAX), t310, 72u32, 8u32);
					let t312: u64 = t311;
					t308[j] = t312 as u32;
					t308[8 + j] = (t312 >> 32) as u32;
				}
				t306 = regs4(t308);
			} else {
				t306 = if0f44f51c8598e87(l, lid0, t247, t24.as_ptr() as *const u8, 0u32, 72u32, 8u32);
			}
			let t313: R<2> = lo(x37_0);
			let t314 = x39 + cat_w(t313, Z2);
			let t315 = splat64(8u64) * t314;
			let t316 = t306 + t315;
			let t317 = t305 + t316;
			sta_u64(t317, t247, x30);
			let t318 = x22 + x39;
			let t319: R<2> = lo(x37_0);
			let t320 = t318 + cat_w(t319, Z2);
			let t321: R<2> = lo(t320);
			x43 = bsl_r(t247, t321, x43);
		}
		let t322 = (x26 as *mut u32).add(x9 as usize);
		if all(&t51) {
			vst1q_u32(t322.add(0), x43[0]);
			vst1q_u32(t322.add(4), x43[1]);
		} else {
			stj_u32(t51, x43, |j| t322.add(j) as *mut u8);
		}
		let mut t323 = Z2;
		let t324 = t51 & x42;
		let t325 = t51 & !x42;
		{
			t323 = bsl_r(t324, t31, t323);
		}
		{
			t323 = bsl_r(t325, t0, t323);
		}
		x49 = i095ce40603a4dd25(l, lid0, t51, t323, x9, x10, arg8);
		let mut t326 = Z2;
		let t327 = t51 & x42;
		let t328 = t51 & !x42;
		{
			t326 = bsl_r(t327, x36, t326);
		}
		{
			t326 = bsl_r(t328, t0, t326);
		}
		x50 = i095ce40603a4dd25(l, lid0, t51, t326, x9, x10, arg8);
		i33c4e8cd5e2c45f5(l, lid0, t51);
		let t329 = iota(x9);
		let t330 = ceq_r(t329, t0);
		let t331 = splat(if x49 > 0u32 { u32::MAX } else { 0 });
		let t332 = t330 & t331;
		let t333 = t51 & t332;
		if any(&t333) {
			let t334: R<4>;
			let t335 = bits(&t333);
			if t335.count_ones() <= 2 {
				let mut t336 = [0u32; 16];
				let mut t337 = t335;
				while t337 != 0 {
					let j = t337.trailing_zeros() as usize;
					t337 &= t337 - 1;
					let t338: *const u8 = ((t24.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					let t339 = i7cfc61b6699ca9a1(l, lid0, splat(u32::MAX), t338, 80u32, 8u32);
					let t340: u64 = t339;
					t336[j] = t340 as u32;
					t336[8 + j] = (t340 >> 32) as u32;
				}
				t334 = regs4(t336);
			} else {
				t334 = if0f44f51c8598e87(l, lid0, t333, t24.as_ptr() as *const u8, 0u32, 80u32, 8u32);
			}
			x51 = t334;
			let t341: R<4>;
			let t342 = bits(&t333);
			if t342.count_ones() <= 2 {
				let mut t343 = [0u32; 16];
				let mut t344 = t342;
				while t344 != 0 {
					let j = t344.trailing_zeros() as usize;
					t344 &= t344 - 1;
					let t345: *const u8 = ((t24.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					let t346 = id2dae77b81836d5d(l, lid0, splat(u32::MAX), t345, 48u32);
					let t347: u64 = t346;
					t343[j] = t347 as u32;
					t343[8 + j] = (t347 >> 32) as u32;
				}
				t341 = regs4(t343);
			} else {
				t341 = i94742e32ad37e98d(l, lid0, t333, t24.as_ptr() as *const u8, 0u32, 48u32);
			}
			x52 = t341;
			x53 = x39;
			let mut t348 = t333;
			loop {
				let t349 = x39 + splat64(x49 as u64);
				let t350 = lt64(x53, t349);
				t348 = t348 & t350;
				if !any(&t348) { break; }
				let t351 = ix_on(t348, t28);
				let t352 = ld_u64((t24.as_ptr() as *const u8) as *const u8, t351, 16);
				let t353: R<4>;
				let t354 = bits(&t348);
				if t354.count_ones() <= 2 {
					let mut t355 = [0u32; 16];
					let mut t356 = t354;
					while t356 != 0 {
						let j = t356.trailing_zeros() as usize;
						t356 &= t356 - 1;
						let t357: *const u8 = ((t24.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
						let t358 = i7cfc61b6699ca9a1(l, lid0, splat(u32::MAX), t357, 72u32, 8u32);
						let t359: u64 = t358;
						t355[j] = t359 as u32;
						t355[8 + j] = (t359 >> 32) as u32;
					}
					t353 = regs4(t355);
				} else {
					t353 = if0f44f51c8598e87(l, lid0, t348, t24.as_ptr() as *const u8, 0u32, 72u32, 8u32);
				}
				let t360 = splat64(8u64) * x53;
				let t361 = t353 + t360;
				let t362 = t352 + t361;
				x54 = lda_u64(t362, t348);
				x55 = x54 & x52;
				loop {
					let t363 = ix_on(t348, t28);
					let t364 = ld_u64((t24.as_ptr() as *const u8) as *const u8, t363, 16);
					let t365 = splat64(8u64) * x55;
					let t366 = x51 + t365;
					let t367 = t364 + t366;
					let t368 = lda_u64(t367, t348);
					let t369 = ne64(t368, splat64(0u64));
					let t370 = t369 & t348;
					if !any(&t370) { break; }
					let t371 = x55 + splat64(1u64);
					x55 = t371 & x52;
				}
				let t372 = x54 & splat64(18446744069414584320u64);
				let t373 = x22 + x53;
				let t374 = t373 + splat64(1u64);
				let t375 = t372 | t374;
				let t376 = ix_on(t348, t28);
				let t377 = ld_u64((t24.as_ptr() as *const u8) as *const u8, t376, 16);
				let t378 = splat64(8u64) * x55;
				let t379 = x51 + t378;
				let t380 = t377 + t379;
				sta_u64(t380, t348, t375);
				let t381 = t348 & live;
				let t382 = x53 + splat64(1u64);
				let t383 = x53;
				x53 = bsl_w(t381, t382, x53);
			}
			let t384 = x41 + splat64(x49 as u64);
			let t385 = ix_on(t333, t28);
			let t386 = ld_u64((t24.as_ptr() as *const u8) as *const u8, t385, 16);
			let t387 = ix_on(t333, t28);
			let t388 = ld_u64((t24.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t387, 16);
			let t389 = t388 + splat64(56u64);
			let t390 = t386 + t389;
			sta_u64(t390, t333, t384);
			let t391 = x40 + splat64(x50 as u64);
			let t392 = ix_on(t333, t28);
			let t393 = ld_u64((t24.as_ptr() as *const u8) as *const u8, t392, 16);
			let t394 = ix_on(t333, t28);
			let t395 = ld_u64((t24.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t394, 16);
			let t396 = t395 + splat64(40u64);
			let t397 = t393 + t396;
			sta_u64(t397, t333, t391);
			let t398 = x39 + splat64(x49 as u64);
			let t399 = ix_on(t333, t28);
			let t400 = ld_u64((t24.as_ptr() as *const u8) as *const u8, t399, 16);
			let t401 = ix_on(t333, t28);
			let t402 = ld_u64((t24.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t401, 16);
			let t403 = t402 + splat64(32u64);
			let t404 = t400 + t403;
			sta_u64(t404, t333, t398);
		}
		i33c4e8cd5e2c45f5(l, lid0, t51);
		let t405 = cne_r(x29_28, t36);
		let t406 = x29_24 & t405;
		let t407 = t51 & t406;
		if any(&t407) {
			x56 = x31;
			let t408 = !x29_25;
			let t409 = ceq_r(x31, t36);
			let t410 = t408 & t409;
			let t411 = t407 & t410;
			if any(&t411) {
				let mut t412 = [[0u8; 32]; 8];
				let t413 = words2(x29_0);
				let t414 = words2(x29_4);
				let t415 = words2(x29_8);
				let t416 = words2(x29_12);
				let t417 = words2(x29_16);
				let t418 = words2(x29_20);
				let t419 = words2(x29_24);
				let t420 = words2(x29_25);
				let t421 = words2(x29_26);
				let t422 = words2(x29_28);
				for j in 0..8 { (t412[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t413[j]); (t412[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t414[j]); (t412[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t415[j]); (t412[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t416[j]); (t412[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t417[j]); (t412[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t418[j]); (t412[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t419[j] != 0); (t412[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t420[j] != 0); (t412[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t421[j] as u16); (t412[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t422[j]); }
				let t423: R<2>;
				let t424 = bits(&t411);
				if t424.count_ones() <= 2 {
					let t425 = words4(x30);
					let mut t426 = [0u32; 8];
					let mut t427 = t424;
					while t427 != 0 {
						let j = t427.trailing_zeros() as usize;
						t427 &= t427 - 1;
						let t428: *const u8 = ((t24.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
						let t429: *const u8 = ((t412.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t430 = splat64((t425[8 + j] as u64) << 32 | t425[j] as u64);
						let t431 = i0c9df1e9f611f822(l, lid0, splat(u32::MAX), t428, t429, t430);
						t426[j] = vgetq_lane_u32::<0>(t431[0]);
					}
					t423 = regs2(t426);
				} else {
					t423 = ifc3460c32b5bc6b6(l, lid0, t411, t24.as_ptr() as *const u8, 0u32, t412.as_ptr() as *const u8, 0u32, x30);
				}
				x57 = t423;
				let t432 = cne_r(x57, t36);
				let t433 = x22 + x39;
				let t434: R<2> = lo(x37_0);
				let t435 = t433 + cat_w(t434, Z2);
				let t436: R<2> = lo(x57);
				let t437 = lt64(cat_w(t436, Z2), t435);
				let t438 = t432 & t437;
				let mut t439 = Z2;
				let t440 = t411 & t438;
				let t441 = t411 & !t438;
				{
					t439 = bsl_r(t440, x57, t439);
				}
				{
					t439 = bsl_r(t441, t0, t439);
				}
				x56 = bsl_r(t411, t439, x56);
			}
			let t442 = t407 & !t410;
			if any(&t442) {
				let t443 = t442 & x35;
				{
					x56 = bsl_r(t443, x43, x56);
				}
				let t444 = t442 & !x35;
				if any(&t444) {
					let t445 = t444 & x32;
					if any(&t445) {
						let t446 = ix_on(t445, x33);
						let t447 = x26 as *const u32;
						let mut t448 = Z2;
						let t449 = words2(t446);
						t448 = ldj_u32(|j| t447.add(t449[j] as usize) as *const u8);
						x56 = bsl_r(t445, t448, x56);
					}
				}
			}
			let t450: R<2> = lo(x29_28);
			let t451 = x17 + cat_w(t450, Z2);
			sta_u32(t451, t407, x56);
		}
		i07563fa947a53de0(l, lid0, t51);
		let t452 = t51 & live;
		x27 = x27.wrapping_add(x10);
	}
}

/// `consolidate_open_items_inner`.
pub(super) unsafe fn i521604969a574977(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					t6 = id299990b2b7877f5(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `side_a`.
pub(super) unsafe fn i53473e6930dfeb65(l: &Launch, lid0: u32, k: R<2>, arg2: *const u8) -> [u8; 8] {
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 8] = [0u8; 8];
	if !any(&live) { return res; }
	x1_0 = 0u32;
	x1_4 = 0u32;
	x1_0 = (arg2 as *const u64).read_unaligned() as u32;
	x1_4 = (arg2.wrapping_add(8usize) as *const u64).read_unaligned() as u32;
	let mut t0 = [0u8; 8];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	res = (t0.as_ptr() as *const [u8; 8]).read_unaligned();
	return res;
}

/// `consolidate_open_inner`.
pub(super) unsafe fn i535710e11c0c616a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	i24c40516e951543a(l, lid0, t26.as_ptr() as *const u8, 0u32, x9, x10, arg8);
	let t30 = iota(x9);
	let t31 = cne_r(t30, t0);
	let t32 = !t31;
	let mut t33: R<2> = t31;
	if any(&t32) {
		let t34: R<2>;
		let t35 = bits(&t32);
		if t35.count_ones() <= 2 {
			let mut t36 = [0u32; 8];
			let mut t37 = t35;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38: *const u8 = ((t26.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
				let t39 = i736016fbe3cc6873(l, lid0, splat(u32::MAX), t38);
				t36[j] = if t39 { u32::MAX } else { 0 };
			}
			t34 = regs2(t36);
		} else {
			t34 = ie237a1a96c1a4737(l, lid0, t32, t26.as_ptr() as *const u8, 0u32);
		}
		t33 = bsl_r(t32, t34, t33);
	}
	{
		live = live & !t33;
	}
	if any(&live) {
		let t40 = splat64(arg0 as usize as u64);
		let t41 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t42 = i85bc70d2d1fc67db(l, lid0, live, t40, t41);
		let t43 = ix_on(live, t24);
		let t44 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t43, 40);
		let t45 = i57cae44a7d4446b8(l, lid0, live, t20.as_ptr() as *const u8, 0u32);
		let t46 = ix_on(live, t24);
		let t47 = ld_u32((t45.as_ptr() as *const u8) as *const u8, t46, 184);
		let t48 = i85c279888c4e1613(l, lid0, live, t26.as_ptr() as *const u8, 0u32);
		let t49 = t47 * t48;
		let t50 = iabc79fb61febd41e(l, lid0, live, t42, t44, t49);
		i8a937bf0ad69e8e5(l, lid0, live, t20.as_ptr() as *const u8, 0u32, t26.as_ptr() as *const u8, 0u32, x17, t50.as_ptr() as *const u8, 0u32, 3u32, arg5);
		let t51 = ia64281cdbdba3f28(l, lid0, live, arg5);
		if !(t51) {
			let t52 = i64bbb9076a6f9d24(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x17);
			i747f2d1e37c05c8d(l, lid0, live, x17, t52.as_ptr() as *const u8, 0u32, arg5);
		}
	}
}

/// `ukl_atomic_add`.
#[inline]
pub(super) unsafe fn i53c6808f93654530(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = words4(x0);
	let t1 = words2(x1);
	let mut t2 = [0u32; 8];
	let t3 = words2(live);
	for j in 0..8 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_add(t1[j] as u32, Relaxed) as u32; } }
	return res;
}

/// `named_blocks_named_blocks_items_inner`.
pub(super) unsafe fn i5426a8df008d5204(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					t6 = iea504be7be73463c(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `rr_sym_text`.
pub(super) unsafe fn i54706db59eccdb9f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(16u64);
	let t1 = lda_u64(t0, live);
	let t2 = i353a211a8494d5a8(l, lid0, live, x0, x1);
	let t3 = t1 + t2;
	res = lda_u32(t3, live);
	return res;
}

/// `ord_rank`.
pub(super) unsafe fn i549c86c0c47fe7be(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(!63u32);
	x3 = x2 & t0;
	let t1 = splat(64u32);
	let t2 = x3 + t1;
	let t3 = clt_r(t2, x1);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = x3 + t1;
		t4 = bsl_r(t5, t7, t4);
	}
	{
		t4 = bsl_r(t6, x1, t4);
	}
	x4 = t4;
	x5 = x3;
	x6 = x3;
	let mut t8 = live;
	loop {
		let t9 = clt_r(x6, x4);
		t8 = t8 & t9;
		if !any(&t8) { break; }
		let t10 = cne_r(x6, x2);
		let t11 = t8 & t10;
		let mut t12: R<2> = t10;
		if any(&t11) {
			let t13 = icf9a07ef09744fcb(l, lid0, t11, x0b, x0i, x6, x2);
			t12 = bsl_r(t11, t13, t12);
		}
		let mut t14 = Z2;
		let t15 = t8 & t12;
		let t16 = t8 & !t12;
		{
			let t17 = splat(1u32);
			t14 = bsl_r(t15, t17, t14);
		}
		{
			let t18 = Z2;
			t14 = bsl_r(t16, t18, t14);
		}
		let t19 = x5 + t14;
		x5 = bsl_r(t8, t19, x5);
		let t20 = t8 & live;
		let t21 = splat(1u32);
		let t22 = x6 + t21;
		let t23 = x6;
		x6 = t22;
	}
	res = x5;
	return res;
}

/// `consolidate_place_items_inner`.
pub(super) unsafe fn i549cdac94111c08a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = ie54d930e748092a1(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `phase_pscan`.
pub(super) unsafe fn i550b4578c8b86582(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1: R<4>, x2: u32, x3: u32, arg8: *const u8, arg5: *const u8) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x10, mut x11_0, mut x11_4] = [Z2; 5];
	let mut live = splat(u32::MAX);
	x6 = i64061235876550ca(l, lid0, splat(u32::MAX), x0b, x0i);
	let t0 = Z2;
	x7 = t0;
	x8 = 0u32;
	loop {
		let t1 = splat(x8);
		let t2 = clt_r(t1, x6);
		if !any(&t2) { break; }
		x9 = x2.wrapping_add(x8);
		let t3 = iota(x9);
		let t4 = clt_r(t3, x6);
		let mut t5 = Z2;
		let t6 = !t4;
		if any(&t4) {
			let t7 = iota(x0i);
			let t8 = ix_on(t4, t7);
			let t9 = ld_u64(x0b as *const u8, t8, 64);
			let t10 = ix_on(t4, t7);
			let t11 = ld_u32(x0b.wrapping_add(52u64 as usize) as *const u8, t10, 64);
			let t12: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t13 = t11 + t12;
			let t14: R<2> = lo(t13);
			let t15 = t9 + cat_w(t14, Z2);
			let t16 = lda_u32(t15, t4);
			t5 = bsl_r(t4, t16, t5);
		}
		{
			t5 = bsl_r(t6, t0, t5);
		}
		x10 = t5;
		let t17 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), x10, x2, x3, arg8);
		let t18 = iota(0u32);
		x11_0 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t18, 8);
		x11_4 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(4) as *const u8, t18, 8);
		let t19 = clt_r(t3, x6);
		if any(&t19) {
			let t20 = cne_r(x10, t0);
			let t21 = t19 & t20;
			if any(&t21) {
				let t22 = iota(x0i);
				let t23 = ix_on(t21, t22);
				let t24 = ld_u64(x0b as *const u8, t23, 64);
				let t25 = ix_on(t21, t22);
				let t26 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t25, 64);
				let t27 = x7 + x11_0;
				let t28 = splat(4u32);
				let t29 = t28 * t27;
				let t30 = t26 + t29;
				let t31: R<2> = lo(t30);
				let t32 = t24 + cat_w(t31, Z2);
				sta_u32(t32, t21, t3);
			}
			let t33 = x7 + x11_0;
			let t34 = t33 + x10;
			let t35 = splat(1u32);
			let t36 = t34 - t35;
			let t37 = iota(x0i);
			let t38 = ix_on(t19, t37);
			let t39 = ld_u64(x0b as *const u8, t38, 64);
			let t40 = ix_on(t19, t37);
			let t41 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t40, 64);
			let t42: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t43 = t41 + t42;
			let t44: R<2> = lo(t43);
			let t45 = t39 + cat_w(t44, Z2);
			sta_u32(t45, t19, t36);
		}
		x7 = x7 + x11_4;
		x8 = x8.wrapping_add(x3);
	}
	if (((x2) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 7))) {
		return;
	} else {
		let t46 = iota(x2);
		let t47 = cne_r(t46, t0);
		let t48 = live & t47;
		{
			live = live & !t48;
		}
		if any(&live) {
			let t49 = iota(x0i);
			let t50 = ix_on(live, t49);
			let t51 = ld_u64(x0b as *const u8, t50, 64);
			let t52 = ix_on(live, t49);
			let t53 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t52, 64);
			let t54 = splat(4u32);
			let t55 = t54 * x7;
			let t56 = t53 + t55;
			let t57: R<2> = lo(t56);
			let t58 = t51 + cat_w(t57, Z2);
			sta_u32(t58, live, x6);
			let t59 = ix_on(live, t49);
			let t60 = ld_u64(x0b as *const u8, t59, 64);
			let t61 = t60 + splat64(20u64);
			sta_u32(t61, live, x7);
			let t62 = ib5943c7806a6750c(l, lid0, live, x1);
			let t63 = i63954f021d009aab(l, lid0, live, x1, arg5, 1u32, t62, x7);
		}
	}
}

/// `n_add`.
#[inline]
pub(super) unsafe fn i5530df9743aa1ba0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(4usize) as *const u32).read_unaligned();
	return res;
}

