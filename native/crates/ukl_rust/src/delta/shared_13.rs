//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `rr_string`.
pub(super) unsafe fn if668ac1f789198df(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2b: *const u8, x2i: u32) -> R<8> {
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let [mut x3_8, mut x4_8, mut x3_12, mut x4_12] = [Z8; 4];
	let [mut x3_0, mut x4_0] = [Z16; 2];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i7d3a71430473f38c(l, lid0, live, x0, x1);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x3_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t2, 24);
	let t3 = addrs_w(x3_0, live);
	let t4 = ix_on(live, t1);
	x3_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 24);
	let t5 = ix_on(live, t1);
	x3_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 24);
	let t6 = ia06d7e7037d79df0(l, lid0, live, x0, x1);
	let t7 = splat(46u32);
	let t8 = cne_r(t6, t7);
	let t9 = x3_12 - x3_8;
	let t10 = splat(2u32);
	let t11 = clt_r(t9, t10);
	let t12 = t8 | t11;
	let t13: R<8> = lo(x3_8);
	let t14 = x3_0 + cat_w(t13, Z8);
	let t15 = lda_u8(t14, live);
	let t16 = splat(34i32 as u32);
	let t17 = cne_r(t15, t16);
	let t18 = t12 | t17;
	let t19 = splat(1u32);
	let t20 = x3_12 - t19;
	let t21: R<8> = lo(t20);
	let t22 = x3_0 + cat_w(t21, Z8);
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
		let t29 = Z8;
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
		let t32 = words8(t31);
		stj_u64(live, x4_0, |j| (x2b as *mut u8).add(t32[j] as usize * 56));
		let t33 = words8(t31);
		stj_u32(live, x4_8, |j| (x2b.wrapping_add(8) as *mut u8).add(t33[j] as usize * 56));
		let t34 = words8(t31);
		stj_u32(live, x4_12, |j| (x2b.wrapping_add(12) as *mut u8).add(t34[j] as usize * 56));
		let t35 = splat(if x4_16 { 1 } else { 0 });
		let t36 = words8(t31);
		stj_u8(live, t35, |j| (x2b.wrapping_add(16) as *mut u8).add(t36[j] as usize * 56));
		let t37 = splat(x4_17 as u32);
		let t38 = words8(t31);
		stj_u8(live, t37, |j| (x2b.wrapping_add(17) as *mut u8).add(t38[j] as usize * 56));
		let t39 = splat(x4_18 as u32);
		let t40 = words8(t31);
		stj_u16(live, t39, |j| (x2b.wrapping_add(18) as *mut u8).add(t40[j] as usize * 56));
		let t41 = splat(x4_20);
		let t42 = words8(t31);
		stj_u32(live, t41, |j| (x2b.wrapping_add(20) as *mut u8).add(t42[j] as usize * 56));
		let mut t43 = [[0u8; 24]; 32];
		let t44 = words16(x4_0);
		let t45 = words8(x4_8);
		let t46 = words8(x4_12);
		for j in 0..32 { (t43[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t44[32 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8); (t43[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t45[j]); (t43[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t46[j]); (t43[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x4_16); (t43[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x4_17); (t43[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x4_18); (t43[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20); }
		let t47 = i489ce089cc686289(l, lid0, live, t43.as_ptr() as *const u8, 0u32);
		res = bsl_r(live, t47, res);
		live = live & !live;
	}
	res
}

/// `intern_scan_inner`.
pub(super) unsafe fn if683d27aa661ec3e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let [mut x11, mut x13, mut x18, mut x20, mut x21, mut x31, mut x32, mut x33, mut x35, mut x36, mut x42, mut x43, mut x45, mut x46, mut x47, mut x56, mut x57, mut x29_0, mut x37_0, mut x38_0, mut x29_4, mut x29_8, mut x29_12, mut x29_16, mut x29_20, mut x29_24, mut x29_25, mut x29_26, mut x29_28] = [Z8; 29];
	let [mut x17, mut x22, mut x23, mut x24, mut x25, mut x30, mut x39, mut x40, mut x41, mut x44, mut x51, mut x52, mut x53, mut x54, mut x55] = [Z16; 15];
	let mut live = splat(u32::MAX);
	let t0 = Z8;
	x11 = t0;
	x12 = i8bb35fefc50dc938(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<8> = t6;
			if any(&t7) {
				let t9 = iac1e5aade7120a4a(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z8;
			let t12 = t4 & t8;
			let t13 = t4 & !t8;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t0, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = i4c85675332523968(l, lid0, splat(u32::MAX), arg0, arg1, arg2);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = ia9128b6d8edd236c(l, lid0, splat(u32::MAX), t19);
	let t21 = splat64(arg0 as usize as u64);
	let t22 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t21, t22);
	let t23 = addrs_w(x17, splat(u32::MAX));
	let t24 = iota(0u32);
	let t25 = ld_u64((t16.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t24, 168);
	x18 = ifbb8f552ae6be899(l, lid0, splat(u32::MAX), t25);
	let t26 = ld_u64((t16.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t24, 168);
	let t27 = splat(1u32);
	let t28 = x18 - t27;
	let t29 = i686cc659cedf39ca(l, lid0, splat(u32::MAX), t26, t28);
	let t30 = i11fe9d432f1e9877(l, lid0, splat(u32::MAX), t29.as_ptr() as *const u8, 0u32);
	let t31 = ief7fe23a36253239(l, lid0, splat(u32::MAX), t20.as_ptr() as *const u8, 0u32, t29.as_ptr() as *const u8, 0u32, t30);
	let t32 = splat(4294967295u32);
	let t33 = ceq_r(t31, t32);
	let mut t34 = Z8;
	let t35 = !t33;
	{
		t34 = bsl_r(t33, x18, t34);
	}
	{
		t34 = bsl_r(t35, t0, t34);
	}
	x20 = t34;
	let t36 = splat(2u32);
	let t37 = x20 + t36;
	let t38 = ib5a69d77eab126c2(l, lid0, splat(u32::MAX), x17);
	let t39 = t36 * t38;
	x21 = t37 + t39;
	x22 = i5dd8f9e2a914685b(l, lid0, splat(u32::MAX), t20.as_ptr() as *const u8, 0u32, 0u32);
	x23 = i5dd8f9e2a914685b(l, lid0, splat(u32::MAX), t20.as_ptr() as *const u8, 0u32, 16u32);
	x24 = i5dd8f9e2a914685b(l, lid0, splat(u32::MAX), t20.as_ptr() as *const u8, 0u32, 24u32);
	let t40 = i5dd8f9e2a914685b(l, lid0, splat(u32::MAX), t20.as_ptr() as *const u8, 0u32, 48u32);
	let t41 = t40 + splat64(1u64);
	let t42 = splat(4u32);
	let (mut t43xl, mut t43xh, mut t43yl, mut t43yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
	vst1q_u32(t43xl.as_mut_ptr().add(0), t41[0]); vst1q_u32(t43xh.as_mut_ptr().add(0), t41[8]); vst1q_u32(t43yl.as_mut_ptr().add(0), t42[0]); vst1q_u32(t43yh.as_mut_ptr().add(0), Z);
	vst1q_u32(t43xl.as_mut_ptr().add(4), t41[1]); vst1q_u32(t43xh.as_mut_ptr().add(4), t41[9]); vst1q_u32(t43yl.as_mut_ptr().add(4), t42[1]); vst1q_u32(t43yh.as_mut_ptr().add(4), Z);
	vst1q_u32(t43xl.as_mut_ptr().add(8), t41[2]); vst1q_u32(t43xh.as_mut_ptr().add(8), t41[10]); vst1q_u32(t43yl.as_mut_ptr().add(8), t42[2]); vst1q_u32(t43yh.as_mut_ptr().add(8), Z);
	vst1q_u32(t43xl.as_mut_ptr().add(12), t41[3]); vst1q_u32(t43xh.as_mut_ptr().add(12), t41[11]); vst1q_u32(t43yl.as_mut_ptr().add(12), t42[3]); vst1q_u32(t43yh.as_mut_ptr().add(12), Z);
	vst1q_u32(t43xl.as_mut_ptr().add(16), t41[4]); vst1q_u32(t43xh.as_mut_ptr().add(16), t41[12]); vst1q_u32(t43yl.as_mut_ptr().add(16), t42[4]); vst1q_u32(t43yh.as_mut_ptr().add(16), Z);
	vst1q_u32(t43xl.as_mut_ptr().add(20), t41[5]); vst1q_u32(t43xh.as_mut_ptr().add(20), t41[13]); vst1q_u32(t43yl.as_mut_ptr().add(20), t42[5]); vst1q_u32(t43yh.as_mut_ptr().add(20), Z);
	vst1q_u32(t43xl.as_mut_ptr().add(24), t41[6]); vst1q_u32(t43xh.as_mut_ptr().add(24), t41[14]); vst1q_u32(t43yl.as_mut_ptr().add(24), t42[6]); vst1q_u32(t43yh.as_mut_ptr().add(24), Z);
	vst1q_u32(t43xl.as_mut_ptr().add(28), t41[7]); vst1q_u32(t43xh.as_mut_ptr().add(28), t41[15]); vst1q_u32(t43yl.as_mut_ptr().add(28), t42[7]); vst1q_u32(t43yh.as_mut_ptr().add(28), Z);
	for j in 0..32 { let q = (((t43xh[j] as u64) << 32 | t43xl[j] as u64) as u64).checked_div(((t43yh[j] as u64) << 32 | t43yl[j] as u64) as u64).unwrap_or(0) as u64; t43xl[j] = q as u32; t43xh[j] = (q >> 32) as u32; }
	let t44: R<8> = R([vld1q_u32(t43xl.as_ptr().add(0)), vld1q_u32(t43xl.as_ptr().add(4)), vld1q_u32(t43xl.as_ptr().add(8)), vld1q_u32(t43xl.as_ptr().add(12)), vld1q_u32(t43xl.as_ptr().add(16)), vld1q_u32(t43xl.as_ptr().add(20)), vld1q_u32(t43xl.as_ptr().add(24)), vld1q_u32(t43xl.as_ptr().add(28))]);
	let t45: R<8> = R([vld1q_u32(t43xh.as_ptr().add(0)), vld1q_u32(t43xh.as_ptr().add(4)), vld1q_u32(t43xh.as_ptr().add(8)), vld1q_u32(t43xh.as_ptr().add(12)), vld1q_u32(t43xh.as_ptr().add(16)), vld1q_u32(t43xh.as_ptr().add(20)), vld1q_u32(t43xh.as_ptr().add(24)), vld1q_u32(t43xh.as_ptr().add(28))]);
	let t46 = cat_w(t44, t45);
	x25 = t46 * splat64(3u64);
	x26 = arg8_x7.wrapping_add((2u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize);
	x27 = 0u32;
	let mut t47 = live;
	loop {
		let t48 = splat(x27);
		let t49 = clt_r(t48, x21);
		t47 = t47 & t49;
		if !any(&t47) { break; }
		x28 = x9.wrapping_add(x27);
		x29_24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x29_25 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x29_28 = t32;
		let t50 = iota(x28);
		let t51 = clt_r(t50, x21);
		let t52 = t47 & t51;
		if any(&t52) {
			let t53: R<8> = R(core::array::from_fn(|r| vmulq_u32(t24[r], vdupq_n_u32(168))));
			let t54: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t24[r], vdupq_n_u32(168))));
			let t55 = cat_w(lo(t53), lo(t54));
			let t56 = splat64((t16.as_ptr() as *const u8) as usize as u64) + t55;
			let t57 = cat_w(lo(t56), hi(t56));
			let t58 = ib1c754098395e628(l, lid0, t52, t57, x17, x20, t50);
			let t59 = ix_on(t52, t24);
			let t60 = ld_u32((t58.as_ptr() as *const u8) as *const u8, t59, 32);
			x29_0 = bsl_r(t52, t60, x29_0);
			let t61 = ix_on(t52, t24);
			let t62 = ld_u32((t58.as_ptr() as *const u8).wrapping_add(4) as *const u8, t61, 32);
			x29_4 = bsl_r(t52, t62, x29_4);
			let t63 = ix_on(t52, t24);
			let t64 = ld_u32((t58.as_ptr() as *const u8).wrapping_add(8) as *const u8, t63, 32);
			x29_8 = bsl_r(t52, t64, x29_8);
			let t65 = ix_on(t52, t24);
			let t66 = ld_u32((t58.as_ptr() as *const u8).wrapping_add(12) as *const u8, t65, 32);
			x29_12 = bsl_r(t52, t66, x29_12);
			let t67 = ix_on(t52, t24);
			let t68 = ld_u32((t58.as_ptr() as *const u8).wrapping_add(16) as *const u8, t67, 32);
			x29_16 = bsl_r(t52, t68, x29_16);
			let t69 = ix_on(t52, t24);
			let t70 = ld_u32((t58.as_ptr() as *const u8).wrapping_add(20) as *const u8, t69, 32);
			x29_20 = bsl_r(t52, t70, x29_20);
			let t71 = ix_on(t52, t24);
			let t72 = ld_u8((t58.as_ptr() as *const u8).wrapping_add(24) as *const u8, t71, 32);
			let t73 = tst_r(t72, t72);
			x29_24 = bsl_r(t52, t73, x29_24);
			let t74 = ix_on(t52, t24);
			let t75 = ld_u8((t58.as_ptr() as *const u8).wrapping_add(25) as *const u8, t74, 32);
			let t76 = tst_r(t75, t75);
			x29_25 = bsl_r(t52, t76, x29_25);
			let t77 = ix_on(t52, t24);
			let t78 = ld_u16((t58.as_ptr() as *const u8).wrapping_add(26) as *const u8, t77, 32);
			x29_26 = bsl_r(t52, t78, x29_26);
			let t79 = ix_on(t52, t24);
			let t80 = ld_u32((t58.as_ptr() as *const u8).wrapping_add(28) as *const u8, t79, 32);
			x29_28 = bsl_r(t52, t80, x29_28);
		}
		let mut t81 = Z16;
		let t82 = t47 & x29_24;
		let t83 = t47 & !x29_24;
		if any(&t82) {
			let mut t84 = [[0u8; 32]; 32];
			let t85 = words8(x29_0);
			let t86 = words8(x29_4);
			let t87 = words8(x29_8);
			let t88 = words8(x29_12);
			let t89 = words8(x29_16);
			let t90 = words8(x29_20);
			let t91 = words8(x29_24);
			let t92 = words8(x29_25);
			let t93 = words8(x29_26);
			let t94 = words8(x29_28);
			for j in 0..32 { (t84[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t85[j]); (t84[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t86[j]); (t84[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t87[j]); (t84[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t88[j]); (t84[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t89[j]); (t84[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t90[j]); (t84[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t91[j] != 0); (t84[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t92[j] != 0); (t84[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t93[j] as u16); (t84[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t94[j]); }
			let t95: R<16>;
			let t96 = bits(&t82);
			if t96.count_ones() <= 2 {
				let mut t97 = [0u32; 64];
				let mut t98 = t96;
				while t98 != 0 {
					let j = t98.trailing_zeros() as usize;
					t98 &= t98 - 1;
					let t99: *const u8 = ((t84.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t100 = id561084fa03c8082(l, lid0, splat(u32::MAX), t99);
					t97[j] = vgetq_lane_u32::<0>(t100[0]);
					t97[32 + j] = vgetq_lane_u32::<0>(t100[8]);
				}
				t95 = regs16(t97);
			} else {
				t95 = idbe05e31f5bbf80a(l, lid0, t82, t84.as_ptr() as *const u8, 0u32);
			}
			t81 = bsl_w(t82, t95, t81);
		}
		{
			let t101 = splat64(0u64);
			t81 = bsl_w(t83, t101, t81);
		}
		x30 = t81;
		let mut t102 = Z8;
		let t103 = t47 & x29_24;
		let t104 = t47 & !x29_24;
		if any(&t103) {
			let mut t105 = [[0u8; 32]; 32];
			let t106 = words8(x29_0);
			let t107 = words8(x29_4);
			let t108 = words8(x29_8);
			let t109 = words8(x29_12);
			let t110 = words8(x29_16);
			let t111 = words8(x29_20);
			let t112 = words8(x29_24);
			let t113 = words8(x29_25);
			let t114 = words8(x29_26);
			let t115 = words8(x29_28);
			for j in 0..32 { (t105[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t106[j]); (t105[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t107[j]); (t105[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t108[j]); (t105[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t109[j]); (t105[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t110[j]); (t105[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t111[j]); (t105[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t112[j] != 0); (t105[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t113[j] != 0); (t105[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t114[j] as u16); (t105[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t115[j]); }
			let t116: R<8>;
			let t117 = bits(&t103);
			if t117.count_ones() <= 2 {
				let t118 = words16(x30);
				let mut t119 = [0u32; 32];
				let mut t120 = t117;
				while t120 != 0 {
					let j = t120.trailing_zeros() as usize;
					t120 &= t120 - 1;
					let t121: *const u8 = ((t20.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					let t122: *const u8 = ((t105.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t123 = splat64((t118[32 + j] as u64) << 32 | t118[j] as u64);
					let t124 = i1c54c3ed3edc5c92(l, lid0, splat(u32::MAX), t121, t122, t123);
					t119[j] = vgetq_lane_u32::<0>(t124[0]);
				}
				t116 = regs8(t119);
			} else {
				t116 = ifcec327548abfdbe(l, lid0, t103, t20.as_ptr() as *const u8, 0u32, t105.as_ptr() as *const u8, 0u32, x30);
			}
			t102 = bsl_r(t103, t116, t102);
		}
		{
			t102 = bsl_r(t104, t32, t102);
		}
		x31 = t102;
		let t125 = x29_24 & x29_25;
		let t126 = ceq_r(x31, t32);
		x32 = t125 & t126;
		let mut t127 = Z8;
		let t128 = t47 & x32;
		let t129 = t47 & !x32;
		{
			t127 = bsl_r(t128, t50, t127);
		}
		{
			t127 = bsl_r(t129, t32, t127);
		}
		if ((x9.wrapping_mul(2u32)) as u64) + 31 * ((2u32) as u64) <= u32::MAX as u64 {
			let t130 = (arg8_x7 as *mut u32).add(x9.wrapping_mul(2u32) as usize);
			let t131 = 2u32 as usize;
			stj_u32(t47, t127, |j| t130.add(j * t131) as *mut u8);
		} else {
			let t132: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(2u32))));
			let t133 = words8(t132);
			stj_u32(t47, t127, |j| (arg8_x7 as *mut u32).add(t133[j] as usize) as *mut u8);
		}
		let t134: R<8> = lo(x30);
		if ((x9.wrapping_mul(2u32).wrapping_add(1u32)) as u64) + 31 * ((2u32) as u64) <= u32::MAX as u64 {
			let t135 = (arg8_x7 as *mut u32).add(x9.wrapping_mul(2u32).wrapping_add(1u32) as usize);
			let t136 = 2u32 as usize;
			stj_u32(t47, t134, |j| t135.add(j * t136) as *mut u8);
		} else {
			let t137: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32).wrapping_add(1u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(2u32))));
			let t138 = words8(t137);
			stj_u32(t47, t134, |j| (arg8_x7 as *mut u32).add(t138[j] as usize) as *mut u8);
		}
		i69f5de72baf24582(l, lid0, t47);
		x33 = t32;
		x34 = 0u32;
		let mut t139 = t47;
		loop {
			let t140 = iota(x9);
			let t141 = splat(x34);
			let t142 = cgt_r(t140, t141);
			let t143 = x32 & t142;
			let t144 = ceq_r(x33, t32);
			let t145 = t143 & t144;
			t139 = t139 & t145;
			if !any(&t139) { break; }
			let mut t146 = splat(if (arg8_x7.wrapping_add((2u32.wrapping_mul(x34) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 4294967295u32 { u32::MAX } else { 0 });
			if ((((arg8_x7.wrapping_add(((((2u32).wrapping_mul(x34)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (4294967295u32))) {
				let t147: R<8> = lo(x30);
				let t148 = splat((arg8_x7.wrapping_add((2u32.wrapping_mul(x34).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t146 = ceq_r(t148, t147);
			}
			let t149 = t139 & t146;
			let mut t150: R<8> = t146;
			if any(&t149) {
				let t151: u32 = (arg8_x7.wrapping_add((2u32.wrapping_mul(x34) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				let t152: R<8> = R(core::array::from_fn(|r| vmulq_u32(t24[r], vdupq_n_u32(168))));
				let t153: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t24[r], vdupq_n_u32(168))));
				let t154 = cat_w(lo(t152), lo(t153));
				let t155 = splat64((t16.as_ptr() as *const u8) as usize as u64) + t154;
				let t156 = cat_w(lo(t155), hi(t155));
				let t157 = splat(t151);
				let t158 = ib1c754098395e628(l, lid0, t149, t156, x17, x20, t157);
				let mut t159 = [[0u8; 32]; 32];
				let t160 = words8(x29_0);
				let t161 = words8(x29_4);
				let t162 = words8(x29_8);
				let t163 = words8(x29_12);
				let t164 = words8(x29_16);
				let t165 = words8(x29_20);
				let t166 = words8(x29_24);
				let t167 = words8(x29_25);
				let t168 = words8(x29_26);
				let t169 = words8(x29_28);
				for j in 0..32 { (t159[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t160[j]); (t159[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t161[j]); (t159[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t162[j]); (t159[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t163[j]); (t159[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t164[j]); (t159[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t165[j]); (t159[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t166[j] != 0); (t159[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t167[j] != 0); (t159[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t168[j] as u16); (t159[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t169[j]); }
				let t170 = i7685b14c3dcdcb98(l, lid0, t149, t158.as_ptr() as *const u8, 0u32, t159.as_ptr() as *const u8, 0u32);
				t150 = bsl_r(t149, t170, t150);
			}
			let t171 = t139 & t150;
			{
				let t172 = splat(x34);
				x33 = bsl_r(t171, t172, x33);
			}
			let t173 = t139 & live;
			let t174 = x34;
			x34 = x34.wrapping_add(1u32);
		}
		let t175 = ceq_r(x33, t32);
		x35 = x32 & t175;
		let mut t176 = Z8;
		let t177 = t47 & x35;
		let t178 = t47 & !x35;
		if any(&t177) {
			let mut t179 = [[0u8; 32]; 32];
			let t180 = words8(x29_0);
			let t181 = words8(x29_4);
			let t182 = words8(x29_8);
			let t183 = words8(x29_12);
			let t184 = words8(x29_16);
			let t185 = words8(x29_20);
			let t186 = words8(x29_24);
			let t187 = words8(x29_25);
			let t188 = words8(x29_26);
			let t189 = words8(x29_28);
			for j in 0..32 { (t179[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t180[j]); (t179[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t181[j]); (t179[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t182[j]); (t179[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t183[j]); (t179[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t184[j]); (t179[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t185[j]); (t179[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t186[j] != 0); (t179[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t187[j] != 0); (t179[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t188[j] as u16); (t179[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t189[j]); }
			let t190: R<8>;
			let t191 = bits(&t177);
			if t191.count_ones() <= 2 {
				let mut t192 = [0u32; 32];
				let mut t193 = t191;
				while t193 != 0 {
					let j = t193.trailing_zeros() as usize;
					t193 &= t193 - 1;
					let t194: *const u8 = ((t179.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t195 = ie0f958a38a2bd032(l, lid0, splat(u32::MAX), t194);
					t192[j] = vgetq_lane_u32::<0>(t195[0]);
				}
				t190 = regs8(t192);
			} else {
				t190 = id00182bdb0f1b000(l, lid0, t177, t179.as_ptr() as *const u8, 0u32);
			}
			t176 = bsl_r(t177, t190, t176);
		}
		{
			t176 = bsl_r(t178, t0, t176);
		}
		x36 = t176;
		let mut t196 = Z8;
		let t197 = t47 & x35;
		let t198 = t47 & !x35;
		{
			t196 = bsl_r(t197, t27, t196);
		}
		{
			t196 = bsl_r(t198, t0, t196);
		}
		let t199 = i3ebf1609fc7aaec5(l, lid0, t47, t196, x9, x10, arg8);
		let t200 = ix_on(t47, t24);
		x37_0 = ld_u32((t199.as_ptr() as *const u8) as *const u8, t200, 8);
		let t201 = i3ebf1609fc7aaec5(l, lid0, t47, x36, x9, x10, arg8);
		let t202 = ix_on(t47, t24);
		x38_0 = ld_u32((t201.as_ptr() as *const u8) as *const u8, t202, 8);
		x39 = i5dd8f9e2a914685b(l, lid0, t47, t20.as_ptr() as *const u8, 0u32, 32u32);
		x40 = i5dd8f9e2a914685b(l, lid0, t47, t20.as_ptr() as *const u8, 0u32, 40u32);
		x41 = i5dd8f9e2a914685b(l, lid0, t47, t20.as_ptr() as *const u8, 0u32, 56u32);
		let t203: R<8> = lo(x37_0);
		let t204 = x39 + cat_w(t203, Z8);
		let t205 = lt64(t204, x23);
		let t206 = x35 & t205;
		let t207: R<8> = lo(x38_0);
		let t208 = x40 + cat_w(t207, Z8);
		let t209: R<8> = lo(x36);
		let t210 = t208 + cat_w(t209, Z8);
		let t211 = ge64(x24, t210);
		let t212 = t206 & t211;
		let t213: R<8> = lo(x37_0);
		let t214 = x41 + cat_w(t213, Z8);
		let t215 = lt64(t214, x25);
		x42 = t212 & t215;
		x43 = t32;
		let t216 = t47 & x42;
		if any(&t216) {
			let t217 = ie2300e61e20da63e(l, lid0, t216, t20.as_ptr() as *const u8, 0u32, 88u32, 1u32);
			let t218 = t217 + x40;
			let t219: R<8> = lo(x38_0);
			x44 = t218 + cat_w(t219, Z8);
			x45 = x29_8;
			let mut t220 = t216;
			loop {
				let mut t221 = [[0u8; 32]; 32];
				let t222 = words8(x29_0);
				let t223 = words8(x29_4);
				let t224 = words8(x29_8);
				let t225 = words8(x29_12);
				let t226 = words8(x29_16);
				let t227 = words8(x29_20);
				let t228 = words8(x29_24);
				let t229 = words8(x29_25);
				let t230 = words8(x29_26);
				let t231 = words8(x29_28);
				for j in 0..32 { (t221[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t222[j]); (t221[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t223[j]); (t221[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t224[j]); (t221[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t225[j]); (t221[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t226[j]); (t221[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t227[j]); (t221[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t228[j] != 0); (t221[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t229[j] != 0); (t221[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t230[j] as u16); (t221[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t231[j]); }
				let t232 = t221.as_ptr() as *const u8;
				let t233 = ia50c3f816e6aca9e(l, lid0, t220, t232, 0u32, &mut x45, &mut x46);
				x47 = bsl_r(t220, t233, x47);
				let t234 = cne_r(t233, t0);
				let t235 = cne_r(x47, t32);
				let t236 = t234 & t235;
				t220 = t220 & t236;
				if !any(&t220) { break; }
				x48 = 0u32;
				let mut t237 = t220;
				loop {
					let t238 = splat(x48);
					let t239 = clt_r(t238, x47);
					t237 = t237 & t239;
					if !any(&t237) { break; }
					let t240: R<8> = R(core::array::from_fn(|r| vshlq_u32(x46[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x48) & 31) as i32)))));
					let t241: R<8> = R(core::array::from_fn(|r| vandq_u32(t240[r], vdupq_n_u32(255))));
					let t242 = ix_on(t237, t24);
					let t243 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t242, 16);
					let t244 = x44 + splat64(1u64);
					let t245 = x44;
					x44 = bsl_w(t237, t244, x44);
					let t246 = t243 + t245;
					sta_u8(t246, t237, t241);
					let t247 = t237 & live;
					let t248 = x48;
					x48 = x48.wrapping_add(1u32);
				}
			}
			let t249: R<8> = lo(x38_0);
			let t250 = x40 + cat_w(t249, Z8);
			let t251: R<8> = lo(x36);
			let t252 = t250 + cat_w(t251, Z8);
			let t253 = ix_on(t216, t24);
			let t254 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t253, 16);
			let t255 = ie2300e61e20da63e(l, lid0, t216, t20.as_ptr() as *const u8, 0u32, 64u32, 8u32);
			let t256: R<8> = lo(x37_0);
			let t257 = x39 + cat_w(t256, Z8);
			let t258 = splat64(8u64) * t257;
			let t259 = t255 + t258;
			let t260 = t254 + t259;
			sta_u64(t260, t216, t252);
			let t261 = ix_on(t216, t24);
			let t262 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t261, 16);
			let t263 = ie2300e61e20da63e(l, lid0, t216, t20.as_ptr() as *const u8, 0u32, 72u32, 8u32);
			let t264: R<8> = lo(x37_0);
			let t265 = x39 + cat_w(t264, Z8);
			let t266 = splat64(8u64) * t265;
			let t267 = t263 + t266;
			let t268 = t262 + t267;
			sta_u64(t268, t216, x30);
			let t269 = x22 + x39;
			let t270: R<8> = lo(x37_0);
			let t271 = t269 + cat_w(t270, Z8);
			let t272: R<8> = lo(t271);
			x43 = bsl_r(t216, t272, x43);
		}
		let t273 = (x26 as *mut u32).add(x9 as usize);
		if all(&t47) {
			vst1q_u32(t273.add(0), x43[0]);
			vst1q_u32(t273.add(4), x43[1]);
			vst1q_u32(t273.add(8), x43[2]);
			vst1q_u32(t273.add(12), x43[3]);
			vst1q_u32(t273.add(16), x43[4]);
			vst1q_u32(t273.add(20), x43[5]);
			vst1q_u32(t273.add(24), x43[6]);
			vst1q_u32(t273.add(28), x43[7]);
		} else {
			stj_u32(t47, x43, |j| t273.add(j) as *mut u8);
		}
		let mut t274 = Z8;
		let t275 = t47 & x42;
		let t276 = t47 & !x42;
		{
			t274 = bsl_r(t275, t27, t274);
		}
		{
			t274 = bsl_r(t276, t0, t274);
		}
		x49 = i72356638ef934b81(l, lid0, t47, t274, x9, x10, arg8);
		let mut t277 = Z8;
		let t278 = t47 & x42;
		let t279 = t47 & !x42;
		{
			t277 = bsl_r(t278, x36, t277);
		}
		{
			t277 = bsl_r(t279, t0, t277);
		}
		x50 = i72356638ef934b81(l, lid0, t47, t277, x9, x10, arg8);
		ibee3cd598e607d4b(l, lid0, t47);
		let t280 = iota(x9);
		let t281 = ceq_r(t280, t0);
		let t282 = splat(if x49 > 0u32 { u32::MAX } else { 0 });
		let t283 = t281 & t282;
		let t284 = t47 & t283;
		if any(&t284) {
			x51 = ie2300e61e20da63e(l, lid0, t284, t20.as_ptr() as *const u8, 0u32, 80u32, 8u32);
			x52 = i5dd8f9e2a914685b(l, lid0, t284, t20.as_ptr() as *const u8, 0u32, 48u32);
			x53 = x39;
			let mut t285 = t284;
			loop {
				let t286 = x39 + splat64(x49 as u64);
				let t287 = lt64(x53, t286);
				t285 = t285 & t287;
				if !any(&t285) { break; }
				let t288 = ix_on(t285, t24);
				let t289 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t288, 16);
				let t290 = ie2300e61e20da63e(l, lid0, t285, t20.as_ptr() as *const u8, 0u32, 72u32, 8u32);
				let t291 = splat64(8u64) * x53;
				let t292 = t290 + t291;
				let t293 = t289 + t292;
				x54 = lda_u64(t293, t285);
				x55 = x54 & x52;
				loop {
					let t294 = ix_on(t285, t24);
					let t295 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t294, 16);
					let t296 = splat64(8u64) * x55;
					let t297 = x51 + t296;
					let t298 = t295 + t297;
					let t299 = lda_u64(t298, t285);
					let t300 = ne64(t299, splat64(0u64));
					let t301 = t300 & t285;
					if !any(&t301) { break; }
					let t302 = x55 + splat64(1u64);
					x55 = t302 & x52;
				}
				let t303 = x54 & splat64(18446744069414584320u64);
				let t304 = x22 + x53;
				let t305 = t304 + splat64(1u64);
				let t306 = t303 | t305;
				let t307 = ix_on(t285, t24);
				let t308 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t307, 16);
				let t309 = splat64(8u64) * x55;
				let t310 = x51 + t309;
				let t311 = t308 + t310;
				sta_u64(t311, t285, t306);
				let t312 = t285 & live;
				let t313 = x53 + splat64(1u64);
				let t314 = x53;
				x53 = bsl_w(t312, t313, x53);
			}
			let t315 = x41 + splat64(x49 as u64);
			let t316 = ix_on(t284, t24);
			let t317 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t316, 16);
			let t318 = ix_on(t284, t24);
			let t319 = ld_u64((t20.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t318, 16);
			let t320 = t319 + splat64(56u64);
			let t321 = t317 + t320;
			sta_u64(t321, t284, t315);
			let t322 = x40 + splat64(x50 as u64);
			let t323 = ix_on(t284, t24);
			let t324 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t323, 16);
			let t325 = ix_on(t284, t24);
			let t326 = ld_u64((t20.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t325, 16);
			let t327 = t326 + splat64(40u64);
			let t328 = t324 + t327;
			sta_u64(t328, t284, t322);
			let t329 = x39 + splat64(x49 as u64);
			let t330 = ix_on(t284, t24);
			let t331 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t330, 16);
			let t332 = ix_on(t284, t24);
			let t333 = ld_u64((t20.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t332, 16);
			let t334 = t333 + splat64(32u64);
			let t335 = t331 + t334;
			sta_u64(t335, t284, t329);
		}
		ibee3cd598e607d4b(l, lid0, t47);
		let t336 = cne_r(x29_28, t32);
		let t337 = x29_24 & t336;
		let t338 = t47 & t337;
		if any(&t338) {
			x56 = x31;
			let t339 = !x29_25;
			let t340 = ceq_r(x31, t32);
			let t341 = t339 & t340;
			let t342 = t338 & t341;
			if any(&t342) {
				let mut t343 = [[0u8; 32]; 32];
				let t344 = words8(x29_0);
				let t345 = words8(x29_4);
				let t346 = words8(x29_8);
				let t347 = words8(x29_12);
				let t348 = words8(x29_16);
				let t349 = words8(x29_20);
				let t350 = words8(x29_24);
				let t351 = words8(x29_25);
				let t352 = words8(x29_26);
				let t353 = words8(x29_28);
				for j in 0..32 { (t343[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t344[j]); (t343[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t345[j]); (t343[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t346[j]); (t343[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t347[j]); (t343[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t348[j]); (t343[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t349[j]); (t343[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t350[j] != 0); (t343[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t351[j] != 0); (t343[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t352[j] as u16); (t343[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t353[j]); }
				x57 = ifcec327548abfdbe(l, lid0, t342, t20.as_ptr() as *const u8, 0u32, t343.as_ptr() as *const u8, 0u32, x30);
				let t354 = cne_r(x57, t32);
				let t355 = x22 + x39;
				let t356: R<8> = lo(x37_0);
				let t357 = t355 + cat_w(t356, Z8);
				let t358: R<8> = lo(x57);
				let t359 = lt64(cat_w(t358, Z8), t357);
				let t360 = t354 & t359;
				let mut t361 = Z8;
				let t362 = t342 & t360;
				let t363 = t342 & !t360;
				{
					t361 = bsl_r(t362, x57, t361);
				}
				{
					t361 = bsl_r(t363, t0, t361);
				}
				x56 = bsl_r(t342, t361, x56);
			}
			let t364 = t338 & !t341;
			if any(&t364) {
				let t365 = t364 & x35;
				{
					x56 = bsl_r(t365, x43, x56);
				}
				let t366 = t364 & !x35;
				if any(&t366) {
					let t367 = t366 & x32;
					if any(&t367) {
						let t368 = ix_on(t367, x33);
						let t369 = x26 as *const u32;
						let mut t370 = Z8;
						let t371 = words8(t368);
						t370 = ldj_u32(|j| t369.add(t371[j] as usize) as *const u8);
						x56 = bsl_r(t367, t370, x56);
					}
				}
			}
			let t372: R<8> = lo(x29_28);
			let t373 = x17 + cat_w(t372, Z8);
			sta_u32(t373, t338, x56);
		}
		i69f5de72baf24582(l, lid0, t47);
		let t374 = t47 & live;
		x27 = x27.wrapping_add(x10);
	}
}

/// `merge_seal_items_inner`.
pub(super) unsafe fn if6849515c14ec6f6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z8;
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
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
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
					t6 = i4e95873017438a75(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `merge_segments_inner`.
pub(super) unsafe fn if6d18c379b4cad77(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x7, mut x9] = [Z8; 2];
	let mut x12 = Z16;
	let mut live = splat(u32::MAX);
	x7 = Z8;
	let t0 = gid0 >> 5;
	x8 = i8bb35fefc50dc938(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(32u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<8> = t5;
	if any(&t6) {
		let t8 = iac1e5aade7120a4a(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t10 = ie5864b40441d90c9(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = id82e3f7ba45cd0d0(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = icbb0833934d4103a(l, lid0, live, t13, t16);
		let t18 = splat64(arg0 as usize as u64);
		let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = id82e3f7ba45cd0d0(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		id8587fb2a02ca10e(l, lid0, live, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x9);
	}
}

/// `consolidate_ranges_inner`.
pub(super) unsafe fn if7c3e47621a00a97(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9] = [Z8; 2];
	let mut x12 = Z16;
	let mut live = splat(u32::MAX);
	x7 = Z8;
	let t0 = gid0 >> 5;
	x8 = i8bb35fefc50dc938(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(32u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<8> = t5;
	if any(&t6) {
		let t8 = iac1e5aade7120a4a(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t10 = ie5864b40441d90c9(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = id82e3f7ba45cd0d0(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = icbb0833934d4103a(l, lid0, live, t13, t16);
		let t18 = splat64(arg0 as usize as u64);
		let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = id82e3f7ba45cd0d0(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		let t21 = splat64(arg0 as usize as u64);
		let t22 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = id82e3f7ba45cd0d0(l, lid0, live, t21, t22);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
		let t26 = if446495c980f9979(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t14);
		let t28 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = if641a39680684fdd(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t30 = t28 * t29;
		let t31 = i23ab1fbdaf8fc6fa(l, lid0, live, t23, t25, t30);
		let t32 = id3e580d9edf3d164(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t33 = splat(8u32);
		let t34 = t32 + t33;
		let t35 = clt_r(x9, t34);
		let t36 = live & t35;
		if any(&t36) {
			let t37 = id3e580d9edf3d164(l, lid0, t36, t10.as_ptr() as *const u8, 0u32);
			let t38 = i95f354e845394004(l, lid0, t36, x12, t37);
			if5114494c755a9fb(l, lid0, t36, x12, t31.as_ptr() as *const u8, 0u32, t38.as_ptr() as *const u8, 0u32, x9);
		}
		let t39 = if446495c980f9979(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t40 = ix_on(live, t14);
		let t41 = ld_u32((t39.as_ptr() as *const u8) as *const u8, t40, 184);
		let t42 = if641a39680684fdd(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t43 = t41 * t42;
		let t44 = clt_r(x9, t43);
		let t45 = live & t44;
		if any(&t45) {
			let t46 = i208733703cf6c2c5(l, lid0, t45, t10.as_ptr() as *const u8, 0u32, x12);
			let t47 = ix_on(t45, t14);
			let t48 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t47, 64);
			let t49 = ix_on(t45, t14);
			let t50 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t49, 40);
			let t51 = ix_on(t45, t14);
			let t52 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t51, 40);
			let t53 = ifcdb611415f47ad9(l, lid0, t45, t48, t1, t50, t52);
			i6355af2bdfeaf555(l, lid0, t45, x12, t31.as_ptr() as *const u8, 0u32, t46.as_ptr() as *const u8, 0u32, t53, x9);
		}
	}
}

/// `clif_col_sealed`.
#[inline(never)]
pub(super) unsafe fn if87e5695d2ffb6c0(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>) -> R<16> {
	let mut x28: u64 = 0;
	let mut x32: u64 = 0;
	let mut x64: u64 = 0;
	let mut x65: u64 = 0;
	let mut x85: u64 = 0;
	let mut x89: u64 = 0;
	let mut x97: u64 = 0;
	let mut x98: u64 = 0;
	let mut x140: u64 = 0;
	let mut x144: u64 = 0;
	let mut x182: u64 = 0;
	let mut x186: u64 = 0;
	let mut x234: u64 = 0;
	let mut x238: u64 = 0;
	let [mut x4, mut x6, mut x27, mut x31, mut x33, mut x35, mut x40, mut x56, mut x63, mut x83, mut x84, mut x88, mut x90, mut x92, mut x100, mut x116, mut x137, mut x138, mut x143, mut x159, mut x180, mut x185, mut x188, mut x190, mut x237] = [Z8; 25];
	let [mut x3, mut x5, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x29, mut x30, mut x34, mut x36, mut x37, mut x38, mut x39, mut x41, mut x42, mut x43, mut x44, mut x45, mut x46, mut x47, mut x48, mut x49, mut x50, mut x51, mut x52, mut x53, mut x54, mut x55, mut x57, mut x58, mut x59, mut x60, mut x61, mut x62, mut x66, mut x67, mut x68, mut x69, mut x70, mut x71, mut x72, mut x73, mut x74, mut x75, mut x76, mut x77, mut x78, mut x79, mut x80, mut x81, mut x82, mut x86, mut x87, mut x91, mut x93, mut x94, mut x95, mut x96, mut x99, mut x101, mut x102, mut x103, mut x104, mut x105, mut x106, mut x107, mut x108, mut x109, mut x110, mut x111, mut x112, mut x113, mut x114, mut x115, mut x117, mut x118, mut x119, mut x120, mut x121, mut x122, mut x123, mut x124, mut x125, mut x126, mut x127, mut x128, mut x129, mut x130, mut x131, mut x132, mut x133, mut x134, mut x135, mut x136, mut x139, mut x141, mut x142, mut x145, mut x146, mut x147, mut x148, mut x149, mut x150, mut x151, mut x152, mut x153, mut x154, mut x155, mut x156, mut x157, mut x158, mut x160, mut x161, mut x162, mut x163, mut x164, mut x165, mut x166, mut x167, mut x168, mut x169, mut x170, mut x171, mut x172, mut x173, mut x174, mut x175, mut x176, mut x177, mut x178, mut x179, mut x181, mut x183, mut x184, mut x187, mut x189, mut x191, mut x192, mut x193, mut x194, mut x195, mut x196, mut x197, mut x198, mut x199, mut x200, mut x201, mut x202, mut x203, mut x204, mut x205, mut x206, mut x207, mut x208, mut x209, mut x210, mut x211, mut x212, mut x213, mut x214, mut x215, mut x216, mut x217, mut x218, mut x219, mut x220, mut x221, mut x222, mut x223, mut x224, mut x225, mut x226, mut x227, mut x228, mut x229, mut x230, mut x231, mut x232, mut x233, mut x235, mut x236, mut x239, mut x240, mut x241, mut x242, mut x243, mut x244, mut x245, mut x246, mut x247, mut x248, mut x249, mut x250, mut x251, mut x252, mut x253, mut x254, mut x255, mut x256, mut x257, mut x258] = [Z16; 217];
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x3 = t0;
	let t1 = Z8;
	x4 = t1;
	x5 = t0;
	x6 = t1;
	x7 = t0;
	x8 = t0;
	x9 = t0;
	x10 = t0;
	x11 = t0;
	x12 = t0;
	x13 = t0;
	x14 = t0;
	x15 = t0;
	x16 = t0;
	x17 = t0;
	x18 = t0;
	x19 = t0;
	x20 = t0;
	x21 = t0;
	x22 = t0;
	x23 = t0;
	x24 = t0;
	x25 = t0;
	x26 = t0;
	x3 = x1;
	x4 = x2;
	x5 = cat_w(lo(x4), Z8);
	let t2 = x0 + x3;
	x6 = lda_u32(t2, live);
	let t3 = x3 + splat64(4u64);
	let t4 = x0 + t3;
	x27 = lda_u32(t4, live);
	x7 = cat_w(lo(x27), Z8);
	let t5 = x3 + splat64(24u64);
	let t6 = x0 + t5;
	x8 = lda_u64(t6, live);
	x28 = 1u64;
	let t7: R<8> = lo(x7);
	let t8 = splat(63u32);
	let t9 = t7 & t8;
	let t10: R<8> = lo(t9);
	x29 = shlv64(splat64(x28), t10);
	x30 = x29 + splat64(18446744073709551615u64);
	let t11 = ge64(x7, splat64(64u64));
	x31 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t11[r])));
	x32 = 18446744073709551615u64;
	let t12 = splat(0i32 as u32);
	let t13 = cne_r(x31, t12);
	let mut t14 = Z16;
	let t15 = live & t13;
	let t16 = live & !t13;
	{
		let t17 = splat64(x32);
		t14 = bsl_w(t15, t17, t14);
	}
	{
		t14 = bsl_w(t16, x30, t14);
	}
	x9 = t14;
	let t18 = ceq_r(x6, t1);
	x33 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t18[r])));
	let t19 = cne_r(x33, t12);
	let t20 = live & t19;
	if any(&t20) {
		x34 = x8;
		x10 = bsl_w(t20, x34, x10);
	}
	let t21 = live & !t19;
	if any(&t21) {
		let t22 = x3 + splat64(48u64);
		let t23 = x0 + t22;
		x35 = lda_u32(t23, t21);
		x36 = sx64(x35);
		x37 = x3 + splat64(48u64);
		x38 = x37 & splat64(18446744073709551608u64);
		x39 = x36 * splat64(8u64);
		x11 = x38 + x39;
		let t24 = splat(1u32);
		let t25 = ceq_r(x6, t24);
		x40 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t25[r])));
		let t26 = cne_r(x40, t12);
		let t27 = t21 & t26;
		if any(&t27) {
			x41 = x5 * x7;
			x42 = shr64(x41, 6u64 as u32);
			let t28 = lo(x41) & t8;
			x43 = cat_w(lo(t28), Z8);
			x44 = shl64(x42, 3u64 as u32);
			x45 = x11 + x44;
			let t29 = x0 + x45;
			x46 = lda_u64(t29, t27);
			let t30 = x45 + splat64(8u64);
			let t31 = x0 + t30;
			x47 = lda_u64(t31, t27);
			let t32: R<8> = lo(x43);
			let t33 = t32 & t8;
			let t34: R<8> = lo(t33);
			x48 = shrv64(x46, t34);
			x49 = shl64(x47, 1u64 as u32);
			x50 = splat64(63u64) - x43;
			let t35: R<8> = lo(x50);
			let t36 = t35 & t8;
			let t37: R<8> = lo(t36);
			x51 = shlv64(x49, t37);
			x52 = x48 | x51;
			x53 = x52 & x9;
			x54 = x8 + x53;
			x55 = x54;
			x12 = bsl_w(t27, x55, x12);
		}
		let t38 = t21 & !t26;
		if any(&t38) {
			let t39 = splat(3u32);
			let t40 = ceq_r(x6, t39);
			x56 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t40[r])));
			let t41 = cne_r(x56, t12);
			let t42 = t38 & t41;
			if any(&t42) {
				let t43 = x3 + splat64(32u64);
				let t44 = x0 + t43;
				x57 = lda_u64(t44, t42);
				let t45 = x3 + splat64(40u64);
				let t46 = x0 + t45;
				x14 = lda_u64(t46, t42);
				x58 = sar64(x57, 16i64 as u32);
				let t47 = splat(65535u32);
				let t48 = lo(x57) & t47;
				x59 = cat_w(lo(t48), Z8);
				x60 = x5 * x58;
				x61 = x5 * x59;
				x62 = shr64(x61, 16u64 as u32);
				x15 = x60 + x62;
				let t49 = eq64(x7, splat64(0u64));
				x63 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t49[r])));
				x16 = x5 * x7;
				let t50 = cne_r(x63, t12);
				let t51 = t42 & t50;
				{
					x64 = 0u64;
					x65 = x64;
					let t52 = splat64(x65);
					x17 = bsl_w(t51, t52, x17);
				}
				let t53 = t42 & !t50;
				{
					x66 = shr64(x16, 6u64 as u32);
					let t54 = lo(x16) & t8;
					x67 = cat_w(lo(t54), Z8);
					x68 = shl64(x66, 3u64 as u32);
					x69 = x11 + x68;
					let t55 = x0 + x69;
					x70 = lda_u64(t55, t53);
					let t56 = x69 + splat64(8u64);
					let t57 = x0 + t56;
					x71 = lda_u64(t57, t53);
					let t58: R<8> = lo(x67);
					let t59 = t58 & t8;
					let t60: R<8> = lo(t59);
					x72 = shrv64(x70, t60);
					x73 = shl64(x71, 1u64 as u32);
					x74 = splat64(63u64) - x67;
					let t61: R<8> = lo(x74);
					let t62 = t61 & t8;
					let t63: R<8> = lo(t62);
					x75 = shlv64(x73, t63);
					x76 = x72 | x75;
					x77 = x76 & x9;
					x78 = x77;
					x17 = bsl_w(t53, x78, x17);
				}
				x79 = x8 + x15;
				x80 = x79 + x14;
				x81 = x80 + x17;
				x82 = x81;
				x13 = bsl_w(t42, x82, x13);
			}
			let t64 = t38 & !t41;
			if any(&t64) {
				let t65 = splat(2u32);
				let t66 = ceq_r(x6, t65);
				x83 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t66[r])));
				let t67 = cne_r(x83, t12);
				let t68 = t64 & t67;
				if any(&t68) {
					let t69 = x3 + splat64(12u64);
					let t70 = x0 + t69;
					x84 = lda_u32(t70, t68);
					x19 = cat_w(lo(x84), Z8);
					x85 = 1u64;
					let t71: R<8> = lo(x19);
					let t72 = t71 & t8;
					let t73: R<8> = lo(t72);
					x86 = shlv64(splat64(x85), t73);
					x87 = x86 + splat64(18446744073709551615u64);
					let t74 = ge64(x19, splat64(64u64));
					x88 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t74[r])));
					x89 = 18446744073709551615u64;
					let t75 = cne_r(x88, t12);
					let mut t76 = Z16;
					let t77 = t68 & t75;
					let t78 = t68 & !t75;
					{
						let t79 = splat64(x89);
						t76 = bsl_w(t77, t79, t76);
					}
					{
						t76 = bsl_w(t78, x87, t76);
					}
					x20 = t76;
					let t80 = x3 + splat64(16u64);
					let t81 = x0 + t80;
					x90 = lda_u32(t81, t68);
					x91 = cat_w(lo(x90), Z8);
					let t82 = x3 + splat64(56u64);
					let t83 = x0 + t82;
					x92 = lda_u32(t83, t68);
					x93 = sx64(x92);
					x94 = x3 + splat64(56u64);
					x95 = x94 & splat64(18446744073709551608u64);
					x96 = x93 * splat64(8u64);
					x21 = x95 + x96;
					x97 = 0u64;
					x98 = x97;
					x99 = x91;
					x22 = splat64(x98);
					x23 = x99;
					let mut t84 = t68;
					let mut t85 = Z8;
					loop {
						let t86 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						t84 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t84[r], t85[r]), t86[r])));
						if !any(&t84) { break; }
						let mut t87 = Z8;
						x25 = x23 - x22;
						let t88 = lt64(splat64(1u64), x25);
						x100 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t88[r])));
						let t89 = cne_r(x100, t12);
						let t90 = t84 & t89;
						if any(&t90) {
							x101 = shr64(x25, 1u64 as u32);
							x102 = x22 + x101;
							x103 = x102 * x19;
							x104 = shr64(x103, 6u64 as u32);
							let t91 = lo(x103) & t8;
							x105 = cat_w(lo(t91), Z8);
							x106 = shl64(x104, 3u64 as u32);
							x107 = x21 + x106;
							let t92 = x0 + x107;
							x108 = lda_u64(t92, t90);
							let t93 = x107 + splat64(8u64);
							let t94 = x0 + t93;
							x109 = lda_u64(t94, t90);
							let t95: R<8> = lo(x105);
							let t96 = t95 & t8;
							let t97: R<8> = lo(t96);
							x110 = shrv64(x108, t97);
							x111 = shl64(x109, 1u64 as u32);
							x112 = splat64(63u64) - x105;
							let t98: R<8> = lo(x112);
							let t99 = t98 & t8;
							let t100: R<8> = lo(t99);
							x113 = shlv64(x111, t100);
							x114 = x110 | x113;
							x115 = x114 & x20;
							let t101 = ge64(x5, x115);
							x116 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t101[r])));
							let t102 = cne_r(x116, t12);
							let mut t103 = Z16;
							let t104 = t90 & t102;
							let t105 = t90 & !t102;
							{
								t103 = bsl_w(t104, x102, t103);
							}
							{
								t103 = bsl_w(t105, x22, t103);
							}
							x117 = t103;
							let t106 = cne_r(x116, t12);
							let mut t107 = Z16;
							let t108 = t90 & t106;
							let t109 = t90 & !t106;
							{
								t107 = bsl_w(t108, x23, t107);
							}
							{
								t107 = bsl_w(t109, x102, t107);
							}
							x118 = t107;
							x119 = x117;
							x120 = x118;
							x22 = bsl_w(t90, x119, x22);
							x23 = bsl_w(t90, x120, x23);
							t87 = t87 | t90;
						}
						let t110 = t84 & !t89;
						if any(&t110) {
							x121 = x22;
							x24 = bsl_w(t110, x121, x24);
							t85 = t85 | t110;
						}
					}
					x122 = x24 * x7;
					x123 = shr64(x122, 6u64 as u32);
					let t111 = lo(x122) & t8;
					x124 = cat_w(lo(t111), Z8);
					x125 = shl64(x123, 3u64 as u32);
					x126 = x11 + x125;
					let t112 = x0 + x126;
					x127 = lda_u64(t112, t68);
					let t113 = x126 + splat64(8u64);
					let t114 = x0 + t113;
					x128 = lda_u64(t114, t68);
					let t115: R<8> = lo(x124);
					let t116 = t115 & t8;
					let t117: R<8> = lo(t116);
					x129 = shrv64(x127, t117);
					x130 = shl64(x128, 1u64 as u32);
					x131 = splat64(63u64) - x124;
					let t118: R<8> = lo(x131);
					let t119 = t118 & t8;
					let t120: R<8> = lo(t119);
					x132 = shlv64(x130, t120);
					x133 = x129 | x132;
					x134 = x133 & x9;
					x135 = x8 + x134;
					x136 = x135;
					x18 = bsl_w(t68, x136, x18);
				}
				let t121 = t64 & !t67;
				if any(&t121) {
					let t122 = splat(5u32);
					let t123 = ceq_r(x6, t122);
					x137 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t123[r])));
					let t124 = cne_r(x137, t12);
					let t125 = t121 & t124;
					{
						let t126 = x3 + splat64(12u64);
						let t127 = x0 + t126;
						x138 = lda_u32(t127, t125);
						x139 = cat_w(lo(x138), Z8);
						x140 = 1u64;
						let t128: R<8> = lo(x139);
						let t129 = t128 & t8;
						let t130: R<8> = lo(t129);
						x141 = shlv64(splat64(x140), t130);
						x142 = x141 + splat64(18446744073709551615u64);
						let t131 = ge64(x139, splat64(64u64));
						x143 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t131[r])));
						x144 = 18446744073709551615u64;
						let t132 = cne_r(x143, t12);
						let mut t133 = Z16;
						let t134 = t125 & t132;
						let t135 = t125 & !t132;
						{
							let t136 = splat64(x144);
							t133 = bsl_w(t134, t136, t133);
						}
						{
							t133 = bsl_w(t135, x142, t133);
						}
						x145 = t133;
						x146 = x5 * x139;
						x147 = shr64(x146, 6u64 as u32);
						let t137 = lo(x146) & t8;
						x148 = cat_w(lo(t137), Z8);
						x149 = shl64(x147, 3u64 as u32);
						x150 = x11 + x149;
						let t138 = x0 + x150;
						x151 = lda_u64(t138, t125);
						let t139 = x150 + splat64(8u64);
						let t140 = x0 + t139;
						x152 = lda_u64(t140, t125);
						let t141: R<8> = lo(x148);
						let t142 = t141 & t8;
						let t143: R<8> = lo(t142);
						x153 = shrv64(x151, t143);
						x154 = shl64(x152, 1u64 as u32);
						x155 = splat64(63u64) - x148;
						let t144: R<8> = lo(x155);
						let t145 = t144 & t8;
						let t146: R<8> = lo(t145);
						x156 = shlv64(x154, t146);
						x157 = x153 | x156;
						x158 = x157 & x145;
						let t147 = x3 + splat64(56u64);
						let t148 = x0 + t147;
						x159 = lda_u32(t148, t125);
						x160 = sx64(x159);
						x161 = x3 + splat64(56u64);
						x162 = x161 & splat64(18446744073709551608u64);
						x163 = x160 * splat64(8u64);
						x164 = x162 + x163;
						x165 = x158 * x7;
						x166 = shr64(x165, 6u64 as u32);
						let t149 = lo(x165) & t8;
						x167 = cat_w(lo(t149), Z8);
						x168 = shl64(x166, 3u64 as u32);
						x169 = x164 + x168;
						let t150 = x0 + x169;
						x170 = lda_u64(t150, t125);
						let t151 = x169 + splat64(8u64);
						let t152 = x0 + t151;
						x171 = lda_u64(t152, t125);
						let t153: R<8> = lo(x167);
						let t154 = t153 & t8;
						let t155: R<8> = lo(t154);
						x172 = shrv64(x170, t155);
						x173 = shl64(x171, 1u64 as u32);
						x174 = splat64(63u64) - x167;
						let t156: R<8> = lo(x174);
						let t157 = t156 & t8;
						let t158: R<8> = lo(t157);
						x175 = shlv64(x173, t158);
						x176 = x172 | x175;
						x177 = x176 & x9;
						x178 = x8 + x177;
						x179 = x178;
						x26 = bsl_w(t125, x179, x26);
					}
					let t159 = t121 & !t124;
					{
						let t160 = x3 + splat64(12u64);
						let t161 = x0 + t160;
						x180 = lda_u32(t161, t159);
						x181 = cat_w(lo(x180), Z8);
						x182 = 1u64;
						let t162: R<8> = lo(x181);
						let t163 = t162 & t8;
						let t164: R<8> = lo(t163);
						x183 = shlv64(splat64(x182), t164);
						x184 = x183 + splat64(18446744073709551615u64);
						let t165 = ge64(x181, splat64(64u64));
						x185 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t165[r])));
						x186 = 18446744073709551615u64;
						let t166 = cne_r(x185, t12);
						let mut t167 = Z16;
						let t168 = t159 & t166;
						let t169 = t159 & !t166;
						{
							let t170 = splat64(x186);
							t167 = bsl_w(t168, t170, t167);
						}
						{
							t167 = bsl_w(t169, x184, t167);
						}
						x187 = t167;
						let t171 = x3 + splat64(16u64);
						let t172 = x0 + t171;
						x188 = lda_u32(t172, t159);
						x189 = cat_w(lo(x188), Z8);
						let t173 = x3 + splat64(56u64);
						let t174 = x0 + t173;
						x190 = lda_u32(t174, t159);
						x191 = sx64(x190);
						x192 = x3 + splat64(56u64);
						x193 = x192 & splat64(18446744073709551608u64);
						x194 = x191 * splat64(8u64);
						x195 = x193 + x194;
						x196 = x189 * x7;
						x197 = x196 + splat64(63u64);
						x198 = shr64(x197, 6u64 as u32);
						x199 = x198 + splat64(1u64);
						x200 = shl64(x199, 6u64 as u32);
						x201 = shr64(x5, 7u64 as u32);
						x202 = x201 * x7;
						x203 = shr64(x202, 6u64 as u32);
						let t175 = lo(x202) & t8;
						x204 = cat_w(lo(t175), Z8);
						x205 = shl64(x203, 3u64 as u32);
						x206 = x195 + x205;
						let t176 = x0 + x206;
						x207 = lda_u64(t176, t159);
						let t177 = x206 + splat64(8u64);
						let t178 = x0 + t177;
						x208 = lda_u64(t178, t159);
						let t179: R<8> = lo(x204);
						let t180 = t179 & t8;
						let t181: R<8> = lo(t180);
						x209 = shrv64(x207, t181);
						x210 = shl64(x208, 1u64 as u32);
						x211 = splat64(63u64) - x204;
						let t182: R<8> = lo(x211);
						let t183 = t182 & t8;
						let t184: R<8> = lo(t183);
						x212 = shlv64(x210, t184);
						x213 = x209 | x212;
						x214 = x213 & x9;
						x215 = x201 * x181;
						x216 = x200 + x215;
						x217 = shr64(x216, 6u64 as u32);
						let t185 = lo(x216) & t8;
						x218 = cat_w(lo(t185), Z8);
						x219 = shl64(x217, 3u64 as u32);
						x220 = x195 + x219;
						let t186 = x0 + x220;
						x221 = lda_u64(t186, t159);
						let t187 = x220 + splat64(8u64);
						let t188 = x0 + t187;
						x222 = lda_u64(t188, t159);
						let t189: R<8> = lo(x218);
						let t190 = t189 & t8;
						let t191: R<8> = lo(t190);
						x223 = shrv64(x221, t191);
						x224 = shl64(x222, 1u64 as u32);
						x225 = splat64(63u64) - x218;
						let t192: R<8> = lo(x225);
						let t193 = t192 & t8;
						let t194: R<8> = lo(t193);
						x226 = shlv64(x224, t194);
						x227 = x223 | x226;
						x228 = x227 & x187;
						let t195 = splat(127u32);
						let t196 = lo(x228) & t195;
						x229 = cat_w(lo(t196), Z8);
						x230 = shr64(x228, 7u64 as u32);
						let t197 = lo(x5) & t195;
						x231 = cat_w(lo(t197), Z8);
						x232 = x231 * x229;
						x233 = x230 + x232;
						x234 = 1u64;
						let t198: R<8> = lo(x229);
						let t199 = t198 & t8;
						let t200: R<8> = lo(t199);
						x235 = shlv64(splat64(x234), t200);
						x236 = x235 + splat64(18446744073709551615u64);
						let t201 = ge64(x229, splat64(64u64));
						x237 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t201[r])));
						x238 = 18446744073709551615u64;
						let t202 = cne_r(x237, t12);
						let mut t203 = Z16;
						let t204 = t159 & t202;
						let t205 = t159 & !t202;
						{
							let t206 = splat64(x238);
							t203 = bsl_w(t204, t206, t203);
						}
						{
							t203 = bsl_w(t205, x236, t203);
						}
						x239 = t203;
						x240 = shr64(x233, 6u64 as u32);
						let t207 = lo(x233) & t8;
						x241 = cat_w(lo(t207), Z8);
						x242 = shl64(x240, 3u64 as u32);
						x243 = x11 + x242;
						let t208 = x0 + x243;
						x244 = lda_u64(t208, t159);
						let t209 = x243 + splat64(8u64);
						let t210 = x0 + t209;
						x245 = lda_u64(t210, t159);
						let t211: R<8> = lo(x241);
						let t212 = t211 & t8;
						let t213: R<8> = lo(t212);
						x246 = shrv64(x244, t213);
						x247 = shl64(x245, 1u64 as u32);
						x248 = splat64(63u64) - x241;
						let t214: R<8> = lo(x248);
						let t215 = t214 & t8;
						let t216: R<8> = lo(t215);
						x249 = shlv64(x247, t216);
						x250 = x246 | x249;
						x251 = x250 & x239;
						x252 = x8 + x214;
						x253 = x252 + x251;
						x254 = x253;
						x26 = bsl_w(t159, x254, x26);
					}
					x255 = x26;
					x18 = bsl_w(t121, x255, x18);
				}
				x256 = x18;
				x13 = bsl_w(t64, x256, x13);
			}
			x257 = x13;
			x12 = bsl_w(t38, x257, x12);
		}
		x258 = x12;
		x10 = bsl_w(t21, x258, x10);
	}
	res = x10;
	return res;
}

/// `ukl_atomic_cas`.
#[inline]
pub(super) unsafe fn if89a68afe26cb527(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = words16(x0);
	let t1 = words8(x1);
	let t2 = words8(x2);
	let mut t3 = [0u32; 32];
	let t4 = words8(live);
	for j in 0..32 { if t4[j] != 0 { t3[j] = AtomicU32::from_ptr((((t0[32 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).compare_exchange(t1[j] as u32, t2[j] as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	return res;
}

/// `merge_sketch_inner`.
pub(super) unsafe fn if8f176b9c1a3f00c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x11, mut x13] = [Z8; 2];
	let mut x17 = Z16;
	let mut live = splat(u32::MAX);
	let t0 = Z8;
	x11 = t0;
	x12 = i8bb35fefc50dc938(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<8> = t6;
			if any(&t7) {
				let t9 = iac1e5aade7120a4a(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z8;
			let t12 = t4 & t8;
			let t13 = t4 & !t8;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t0, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = i44672e7a7c238691(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t22 = icbb0833934d4103a(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	let t26 = splat64(arg0 as usize as u64);
	let t27 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t28 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t26, t27);
	i626e310c68e8b527(l, lid0, t16.as_ptr() as *const u8, 0u32, x17, t28, x13, x9, x10, arg8, arg8_x7, arg5);
}

/// `merge_passes_items_n`.
pub(super) unsafe fn if92cded19cb8c3f2(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x6_36 = Z8;
	let [mut x8, mut x7_0] = [Z16; 2];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i44672e7a7c238691(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i14dcb7a8e787edf1(l, lid0, live, t3, t4);
	let t6 = icbb0833934d4103a(l, lid0, live, t5, x6_36);
	let t7 = ix_on(live, t1);
	x7_0 = ld_u64((t6.as_ptr() as *const u8) as *const u8, t7, 64);
	let t8 = addrs_w(x7_0, live);
	let t9 = splat64(arg0 as usize as u64);
	let t10 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t9, t10);
	let t11 = addrs_w(x8, live);
	let t12 = splat(12u32);
	res = ia844d1631f17b13c(l, lid0, live, x7_0, t12, x6_36);
	return res;
}

/// `state_get`.
#[inline]
pub(super) unsafe fn if997e35f7f32224f(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>, x3: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	let t0 = i86af7edfb500cca5(l, lid0, live, x0, x1, x2);
	let t1 = id5833010f269c4c7(l, lid0, live, x0, t0);
	res = i92927a6d26b0b6ca(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `order_fences_items_inner`.
pub(super) unsafe fn ifb42300e6a07ed29(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z8;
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
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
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
					let t11 = ib22ed4803fc78e2b(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `rr_lang_names`.
#[inline]
pub(super) unsafe fn ifbb8f552ae6be899(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(332u64);
	res = lda_u32(t0, live);
	return res;
}

/// `order_passes_again_inner`.
pub(super) unsafe fn ifc0a54bd7a7bab4b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z8;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z8;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			x7 = 0u32;
			't4: loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				't5: {
					x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32;
					if !t6 {
						t6 = iac1e5aade7120a4a(l, lid0, live, x9);
					}
					if t6 {
						i9d87fe6f1590986e(l, lid0, live, x8, x3, t1);
						break 't5;
					}
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x10 = i494b7870e2a755c9(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let mut t11 = Z8;
					let t12 = live & x10;
					let t13 = live & !x10;
					{
						let t14 = splat(1u32);
						t11 = bsl_r(t12, t14, t11);
					}
					{
						t11 = bsl_r(t13, t1, t11);
					}
					let t15 = bits(&live);
					if t15 != 0 {
					    let j = 31 - t15.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
					}
					let t16 = x10 & live;
					if any(&t16) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t17 = Z8;
					let t18 = live & x10;
					let t19 = live & !x10;
					if any(&t18) {
						let t20: R<8>;
						let t21 = bits(&t18);
						if t21.count_ones() <= 2 {
							let mut t22 = [0u32; 32];
							let mut t23 = t21;
							while t23 != 0 {
								let j = t23.trailing_zeros() as usize;
								t23 &= t23 - 1;
								let t24: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t25: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t26: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t27: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t28 = ie06fb9201616d5a8(l, lid0, splat(u32::MAX), arg0, t24, t25, x3, t26, t27);
								t22[j] = vgetq_lane_u32::<0>(t28[0]);
							}
							t20 = regs8(t22);
						} else {
							let t29: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t30: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t31: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t32: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							t20 = ie06fb9201616d5a8(l, lid0, t18, arg0, t29, t30, x3, t31, t32);
						}
						t17 = bsl_r(t18, t20, t17);
					}
					{
						t17 = bsl_r(t19, t1, t17);
					}
					i9d87fe6f1590986e(l, lid0, live, x8, x3, t17);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `delta_sort_from`.
pub(super) unsafe fn ifcdb611415f47ad9(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>, x3: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = x1 + t0;
	let t2: R<8> = lo(t1);
	let t3 = x0 + cat_w(t2, Z8);
	let t4 = lda_u32(t3, live);
	let t5 = Z8;
	let t6 = cne_r(t4, t5);
	let mut t7 = Z8;
	let t8 = live & t6;
	let t9 = live & !t6;
	{
		t7 = bsl_r(t8, x3, t7);
	}
	{
		t7 = bsl_r(t9, x2, t7);
	}
	res = t7;
	return res;
}

/// `cand_id`.
pub(super) unsafe fn ifce72b98f3ab01f2(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, mut x2: R<8>) -> R<8> {
    let a0: bool = (x1.wrapping_add(20usize) as *const bool).read_unaligned();
    let a1: u32 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a4: u32 = (x1 as *const u32).read_unaligned();
	let [mut x3, mut x5, mut x6, mut x7, mut x4_40] = [Z8; 5];
	let mut x4_16 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	if a0 {
		res = x2;
		return res;
	}
	let t0 = splat(a1.wrapping_sub(a2));
	let t1 = clt_r(x2, t0);
	let t2 = live & t1;
	{
		let t3 = splat(a2);
		let t4 = t3 + x2;
		res = bsl_r(t2, t4, res);
		live = live & !t2;
	}
	if any(&live) {
		let t5 = splat(a1.wrapping_sub(a2));
		x2 = x2 - t5;
		x3 = splat(a3);
		let mut t6 = live;
		loop {
			let t7 = splat(a4);
			let t8 = cne_r(x3, t7);
			let t9 = splat(4294967295u32);
			let t10 = cne_r(x3, t9);
			let t11 = t8 & t10;
			t6 = t6 & t11;
			if !any(&t6) { break; }
			let t12 = splat64(arg0 as usize as u64);
			let t13 = id5833010f269c4c7(l, lid0, t6, t12, x3);
			let t14 = iota(0u32);
			let t15 = ix_on(t6, t14);
			x4_16 = ld_u64((t13.as_ptr() as *const u8).wrapping_add(16) as *const u8, t15, 64);
			let t16 = addrs_w(x4_16, t6);
			let t17 = ix_on(t6, t14);
			x4_40 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(40) as *const u8, t17, 64);
			x5 = if47e88e206054137(l, lid0, t6, x4_16);
			let t18 = i5c582d5f67deb08d(l, lid0, t6, x4_16);
			x6 = t18 - x5;
			let t19 = clt_r(x2, x6);
			let t20 = t6 & t19;
			if any(&t20) {
				let t21 = x5 + x2;
				let t22 = splat(1u32);
				let t23 = i9f4b759c72a7bdff(l, lid0, t20, x4_16, t21, t22);
				x7 = lo(t23);
				let t24 = splat(a2);
				let t25 = clt_r(x7, t24);
				let mut t26 = Z8;
				let t27 = t20 & t25;
				let t28 = t20 & !t25;
				{
					t26 = bsl_r(t27, x7, t26);
				}
				{
					t26 = bsl_r(t28, t9, t26);
				}
				res = bsl_r(t20, t26, res);
				live = live & !t20;
			}
			let t29 = t6 & live;
			if any(&t29) {
				x2 = x2 - x6;
				x3 = x4_40;
			}
			let t30 = t6 & live;
			t6 = t6 & live;
		}
		if any(&live) {
			let t31 = splat(4294967295u32);
			res = bsl_r(live, t31, res);
			live = live & !live;
		}
	}
	res
}

/// `atoms_find`.
pub(super) unsafe fn ifcec327548abfdbe(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<16>) -> R<8> {
	let mut x10 = Z8;
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9] = [Z16; 7];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x3 = i5dd8f9e2a914685b(l, lid0, live, x0b, x0i, 0u32);
	let t0 = i5dd8f9e2a914685b(l, lid0, live, x0b, x0i, 32u32);
	x4 = x3 + t0;
	x5 = i5dd8f9e2a914685b(l, lid0, live, x0b, x0i, 48u32);
	x6 = ie2300e61e20da63e(l, lid0, live, x0b, x0i, 80u32, 8u32);
	x7 = x2 & splat64(18446744069414584320u64);
	x8 = x2 & x5;
	let mut t1 = live;
	loop {
		let t2 = splat(if true { u32::MAX } else { 0 });
		t1 = t1 & t2;
		if !any(&t1) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t1, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 16);
		let t6 = splat64(8u64) * x8;
		let t7 = x6 + t6;
		let t8 = t5 + t7;
		x9 = lda_u64(t8, t1);
		let t9 = eq64(x9, splat64(0u64));
		let t10 = t1 & t9;
		{
			let t11 = splat(4294967295u32);
			res = bsl_r(t10, t11, res);
			live = live & !t10;
		}
		let t12 = t1 & live;
		if any(&t12) {
			let t13: R<8> = lo(x9);
			let t14 = splat(1u32);
			x10 = t13 - t14;
			let t15 = x9 & splat64(18446744069414584320u64);
			let t16 = eq64(t15, x7);
			let t17: R<8> = lo(x10);
			let t18 = ge64(cat_w(t17, Z8), x3);
			let t19 = t16 & t18;
			let t20: R<8> = lo(x10);
			let t21 = lt64(cat_w(t20, Z8), x4);
			let t22 = t19 & t21;
			let t23 = t12 & t22;
			let mut t24: R<8> = t22;
			if any(&t23) {
				let t25: R<8> = lo(x10);
				let t26 = cat_w(t25, Z8) - x3;
				let t27 = ic3994835ec5175d1(l, lid0, t23, x0b, x0i, t26, x1b, x1i);
				t24 = bsl_r(t23, t27, t24);
			}
			let t28 = t12 & t24;
			{
				res = bsl_r(t28, x10, res);
				live = live & !t28;
			}
		}
		let t29 = t1 & live;
		let t30 = x8 + splat64(1u64);
		x8 = t30 & x5;
		t1 = t1 & live;
	}
	res
}

/// `semi_row`.
pub(super) unsafe fn ifd650e6168e014b1(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg2: *const u8, x2: bool, x3: R<8>, x4: &mut R<8>) -> R<8> {
	let mut x7: bool = false;
	let mut x5_0: u32 = 0;
	let mut x6_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x6_4: u32 = 0;
	let [mut x8, mut x9, mut x11, mut x12] = [Z8; 4];
	let mut x10 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i1342fd8d5b74d6d7(l, lid0, live, arg2);
	x5_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x5_4 = (t0.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	let t1 = iaf8bcdaacbd8d65e(l, lid0, live, arg2);
	x6_0 = (t1.as_ptr() as *const u32).read_unaligned();
	x6_4 = (t1.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	x7 = (arg2.wrapping_add(48usize) as *const u32).read_unaligned() != 0u32;
	let t2 = splat64(arg0 as usize as u64);
	let t3 = splat(x5_0);
	x8 = i1de6765a1ff50949(l, lid0, live, t2, t3, x3);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat(x5_4);
	x9 = i1de6765a1ff50949(l, lid0, live, t4, t5, x3);
	let t6 = !x9;
	let t7 = x8 & t6;
	let t8 = live & t7;
	if any(&t8) {
		let t9 = splat(x5_0);
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<8>; 1]))[0] = bsl_r(t8, t9, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<8>; 1]))[0]);
		let mut t10 = splat(if !x2 { u32::MAX } else { 0 });
		if !(!(x2)) {
			let t11 = splat64(arg0 as usize as u64);
			let t12 = splat(x5_0);
			let t13 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
			let t14 = ie5b13a7fdd4a6bc4(l, lid0, t8, t11, t12, x3, t13);
			let t15 = i3e9a5fc5dfa110d9(l, lid0, t8, arg0, x6_0, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), t14);
			let t16: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t15[r])));
			let t17 = splat((x7 as i32) as u32);
			t10 = cne_r(t16, t17);
		}
		let mut t18 = Z8;
		let t19 = t8 & t10;
		let t20 = t8 & !t10;
		{
			let t21 = splat((-1i32) as u32);
			t18 = bsl_r(t19, t21, t18);
		}
		{
			let t22 = splat(0i32 as u32);
			t18 = bsl_r(t20, t22, t18);
		}
		res = bsl_r(t8, t18, res);
		live = live & !t8;
	}
	if any(&live) {
		let t23 = !x8;
		let t24 = x9 & t23;
		let t25 = live & t24;
		if any(&t25) {
			let t26 = splat(x5_4);
			(*(core::ptr::addr_of_mut!(*x4) as *mut [R<8>; 1]))[0] = bsl_r(t25, t26, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<8>; 1]))[0]);
			let mut t27 = splat(if !x2 { u32::MAX } else { 0 });
			if !(!(x2)) {
				let t28 = splat64(arg0 as usize as u64);
				let t29 = splat(x5_4);
				let t30 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
				let t31 = ie5b13a7fdd4a6bc4(l, lid0, t25, t28, t29, x3, t30);
				let t32 = i3e9a5fc5dfa110d9(l, lid0, t25, arg0, x6_4, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), t31);
				let t33: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t32[r])));
				let t34 = splat((x7 as i32) as u32);
				t27 = cne_r(t33, t34);
			}
			let mut t35 = Z8;
			let t36 = t25 & t27;
			let t37 = t25 & !t27;
			{
				let t38 = splat(1i32 as u32);
				t35 = bsl_r(t36, t38, t35);
			}
			{
				let t39 = splat(0i32 as u32);
				t35 = bsl_r(t37, t39, t35);
			}
			res = bsl_r(t25, t35, res);
			live = live & !t25;
		}
		if any(&live) {
			let t40 = !x8;
			let t41 = splat(if !x2 { u32::MAX } else { 0 });
			let t42 = t40 | t41;
			let t43 = live & t42;
			{
				let t44 = splat(0i32 as u32);
				res = bsl_r(t43, t44, res);
				live = live & !t43;
			}
			if any(&live) {
				let t45 = splat(x5_4);
				(*(core::ptr::addr_of_mut!(*x4) as *mut [R<8>; 1]))[0] = bsl_r(live, t45, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<8>; 1]))[0]);
				let t46 = splat64(arg0 as usize as u64);
				let t47 = splat(x5_4);
				let t48 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
				x10 = ie5b13a7fdd4a6bc4(l, lid0, live, t46, t47, x3, t48);
				x11 = i3e9a5fc5dfa110d9(l, lid0, live, arg0, x6_0, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), x10);
				x12 = i3e9a5fc5dfa110d9(l, lid0, live, arg0, x6_4, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), x10);
				let t49: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x12[r])));
				let t50: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x11[r])));
				let t51 = ceq_r(t49, t50);
				let t52 = live & t51;
				{
					let t53 = splat(0i32 as u32);
					res = bsl_r(t52, t53, res);
					live = live & !t52;
				}
				if any(&live) {
					let t54: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x12[r])));
					let t55 = splat((x7 as i32) as u32);
					let t56 = cne_r(t54, t55);
					let mut t57 = Z8;
					let t58 = live & t56;
					let t59 = live & !t56;
					{
						let t60 = splat(1i32 as u32);
						t57 = bsl_r(t58, t60, t57);
					}
					{
						let t61 = splat((-1i32) as u32);
						t57 = bsl_r(t59, t61, t57);
					}
					res = bsl_r(live, t57, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `due_to_merge`.
pub(super) unsafe fn ifdc9a3995d76556d(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<16>) -> R<16> {
	let mut x5 = Z8;
	let [mut x3, mut x4, mut x6, mut x7] = [Z16; 4];
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	x3 = x2;
	x4 = splat64(1u64);
	x5 = x1;
	let mut t0 = live;
	let mut t1 = Z8;
	loop {
		let t2 = splat(4294967295u32);
		let t3 = cne_r(x5, t2);
		t0 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t0[r], t1[r]), t3[r])));
		if !any(&t0) { break; }
		x6 = id82e3f7ba45cd0d0(l, lid0, t0, x0, x5);
		let t4 = addrs_w(x6, t0);
		let t5 = x6 + splat64(360u64);
		let t6: [usize; 32] = core::array::from_fn(|j| t4[j].wrapping_add(360u64 as u64 as usize));
		let t7 = ldj_u32(|j| (t6[j] as *const u8) as *const u8);
		let t8 = x6 + splat64(364u64);
		let t9: [usize; 32] = core::array::from_fn(|j| t4[j].wrapping_add(364u64 as u64 as usize));
		let t10 = ldj_u32(|j| (t9[j] as *const u8) as *const u8);
		let t11: R<8> = lo(t7);
		let t12: R<8> = lo(t10);
		x7 = cat_w(t11, Z8) + cat_w(t12, Z8);
		let t13 = splat64(2u64) * x3;
		let t14 = ge64(x7, t13);
		let t15 = t0 & t14;
		if any(&t15) {
			t1 = t1 | t15;
		}
		let t16: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t1[r])));
		if any(&t16) {
			x3 = x3 + x7;
			let t17 = x4 + splat64(1u64);
			let t18 = x4;
			x4 = bsl_w(t16, t17, x4);
			let t19 = i3ab814a9fa019e6a(l, lid0, t16, x0, x5);
			let t20 = iota(0u32);
			let t21 = ix_on(t16, t20);
			x5 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t21, 64);
		}
		let t22: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t1[r])));
	}
	res = x4;
	return res;
}

/// `cand_id`.
pub(super) unsafe fn ife2fde5377374ec4(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1b: *const u8, x1i: u32, mut x2: R<8>) -> R<8> {
	let [mut x3, mut x5, mut x6, mut x7, mut x4_40] = [Z8; 5];
	let mut x4_16 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x1b.wrapping_add(20u64 as usize) as *const u8, t1, 24);
	let t3 = tst_r(t2, t2);
	let t4 = t3 & live;
	if any(&t4) {
		res = x2;
		return res;
	}
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t5, 24);
	let t7 = ix_on(live, t0);
	let t8 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t7, 24);
	let t9 = t6 - t8;
	let t10 = clt_r(x2, t9);
	let t11 = live & t10;
	if any(&t11) {
		let t12 = ix_on(t11, t0);
		let t13 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t12, 24);
		let t14 = t13 + x2;
		res = bsl_r(t11, t14, res);
		live = live & !t11;
	}
	if any(&live) {
		let t15 = ix_on(live, t0);
		let t16 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t15, 24);
		let t17 = ix_on(live, t0);
		let t18 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t17, 24);
		let t19 = t16 - t18;
		x2 = x2 - t19;
		let t20 = ix_on(live, t0);
		x3 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t20, 24);
		let mut t21 = live;
		loop {
			let t22 = ix_on(t21, t0);
			let t23 = ld_u32(x1b as *const u8, t22, 24);
			let t24 = cne_r(x3, t23);
			let t25 = splat(4294967295u32);
			let t26 = cne_r(x3, t25);
			let t27 = t24 & t26;
			t21 = t21 & t27;
			if !any(&t21) { break; }
			let t28 = splat64(arg0 as usize as u64);
			let t29 = id5833010f269c4c7(l, lid0, t21, t28, x3);
			let t30 = iota(0u32);
			let t31 = ix_on(t21, t30);
			x4_16 = ld_u64((t29.as_ptr() as *const u8).wrapping_add(16) as *const u8, t31, 64);
			let t32 = addrs_w(x4_16, t21);
			let t33 = ix_on(t21, t30);
			x4_40 = ld_u32((t29.as_ptr() as *const u8).wrapping_add(40) as *const u8, t33, 64);
			x5 = if47e88e206054137(l, lid0, t21, x4_16);
			let t34 = i5c582d5f67deb08d(l, lid0, t21, x4_16);
			x6 = t34 - x5;
			let t35 = clt_r(x2, x6);
			let t36 = t21 & t35;
			if any(&t36) {
				let t37 = x5 + x2;
				let t38 = splat(1u32);
				let t39 = i9f4b759c72a7bdff(l, lid0, t36, x4_16, t37, t38);
				x7 = lo(t39);
				let t40 = ix_on(t36, t0);
				let t41 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t40, 24);
				let t42 = clt_r(x7, t41);
				let mut t43 = Z8;
				let t44 = t36 & t42;
				let t45 = t36 & !t42;
				{
					t43 = bsl_r(t44, x7, t43);
				}
				{
					t43 = bsl_r(t45, t25, t43);
				}
				res = bsl_r(t36, t43, res);
				live = live & !t36;
			}
			let t46 = t21 & live;
			if any(&t46) {
				x2 = x2 - x6;
				x3 = x4_40;
			}
			let t47 = t21 & live;
			t21 = t21 & live;
		}
		if any(&live) {
			let t48 = splat(4294967295u32);
			res = bsl_r(live, t48, res);
			live = live & !live;
		}
	}
	res
}

/// `text_unicode`.
pub(super) unsafe fn ifecdce525be43ee6(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: &mut R<8>) -> R<8> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z8; 7];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 24);
	let t3 = clt_r(x2, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 24);
	let t6: R<8> = lo(x2);
	let t7 = t5 + cat_w(t6, Z8);
	let t8 = lda_u8(t7, live);
	let t9 = splat(123i32 as u32);
	let t10 = ceq_r(t8, t9);
	let t11 = t3 & t10;
	let t12 = live & t11;
	if any(&t12) {
		let t13 = splat(1u32);
		let t14 = x2 + t13;
		x3 = bsl_r(t12, t14, x3);
		x4 = bsl_r(t12, x3, x4);
		let mut t15 = t12;
		loop {
			let t16 = bits(&t15);
			if t16.count_ones() <= 2 {
				let mut t17 = t16;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = words8(x4);
					let mut x4_j: u32 = t18[j];
					loop {
						let mut t19: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(24)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t19 {
							t19 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(24)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t19 { break; }
						let t20 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t21 = words8(x4);
					t21[j] = x4_j as u32;
					x4 = regs8(t21);
				}
				break;
			}
			let t22 = ix_on(t15, t0);
			let t23 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t22, 24);
			let t24 = clt_r(x4, t23);
			let t25 = ix_on(t15, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 24);
			let t27: R<8> = lo(x4);
			let t28 = t26 + cat_w(t27, Z8);
			let t29 = lda_u8(t28, t15);
			let t30 = splat(125i32 as u32);
			let t31 = cne_r(t29, t30);
			let t32 = t24 & t31;
			t15 = t15 & t32;
			if !any(&t15) { break; }
			let t33 = t15 & live;
			let t34 = x4;
			x4 = x4 - t33;
		}
		let t35 = ix_on(t12, t0);
		let t36 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t35, 24);
		let t37 = clt_r(x4, t36);
		let mut t38 = Z8;
		let t39 = t12 & t37;
		let t40 = t12 & !t37;
		{
			let t41 = x4 + t13;
			t38 = bsl_r(t39, t41, t38);
		}
		{
			t38 = bsl_r(t40, x4, t38);
		}
		x5 = bsl_r(t12, t38, x5);
	}
	let t42 = live & !t11;
	if any(&t42) {
		x3 = bsl_r(t42, x2, x3);
		let t43 = ix_on(t42, t0);
		let t44 = ld_u64(x0b as *const u8, t43, 24);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t45, 24);
		let t47 = i6338a85874ec2438(l, lid0, t42, t44, x2, t46, 4u32);
		x5 = bsl_r(t42, t47, x5);
		x4 = bsl_r(t42, t47, x4);
		let t48 = splat(4294967295u32);
		let t49 = ceq_r(x4, t48);
		let t50 = t42 & t49;
		{
			res = bsl_r(t50, t48, res);
			live = live & !t50;
		}
	}
	if any(&live) {
		let t51 = ix_on(live, t0);
		let t52 = ld_u64(x0b as *const u8, t51, 24);
		x6 = icf91308ea8f8bc07(l, lid0, live, t52, x3, x4);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0]);
		let t53 = splat(4294967295u32);
		let t54 = ceq_r(x6, t53);
		let t55 = live & t54;
		{
			res = bsl_r(t55, t53, res);
			live = live & !t55;
		}
		if any(&live) {
			let t56 = splat(55296u32);
			let t57 = cge_r(x6, t56);
			let t58 = splat(56320u32);
			let t59 = clt_r(x6, t58);
			let t60 = t57 & t59;
			let t61 = splat(1u32);
			let t62 = x5 + t61;
			let t63 = ix_on(live, t0);
			let t64 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t63, 24);
			let t65 = clt_r(t62, t64);
			let t66 = t60 & t65;
			let t67 = ix_on(live, t0);
			let t68 = ld_u64(x0b as *const u8, t67, 24);
			let t69: R<8> = lo(x5);
			let t70 = t68 + cat_w(t69, Z8);
			let t71 = lda_u8(t70, live);
			let t72 = splat(92i32 as u32);
			let t73 = ceq_r(t71, t72);
			let t74 = t66 & t73;
			let t75 = ix_on(live, t0);
			let t76 = ld_u64(x0b as *const u8, t75, 24);
			let t77 = x5 + t61;
			let t78: R<8> = lo(t77);
			let t79 = t76 + cat_w(t78, Z8);
			let t80 = lda_u8(t79, live);
			let t81 = splat(117i32 as u32);
			let t82 = ceq_r(t80, t81);
			let t83 = t74 & t82;
			let t84 = live & t83;
			if any(&t84) {
				let t85 = ix_on(t84, t0);
				let t86 = ld_u64(x0b as *const u8, t85, 24);
				let t87 = splat(2u32);
				let t88 = x5 + t87;
				let t89 = ix_on(t84, t0);
				let t90 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t89, 24);
				x7 = i6338a85874ec2438(l, lid0, t84, t86, t88, t90, 4u32);
				let t91 = ceq_r(x7, t53);
				let mut t92 = Z8;
				let t93 = t84 & t91;
				let t94 = t84 & !t91;
				{
					t92 = bsl_r(t93, t53, t92);
				}
				if any(&t94) {
					let t95 = ix_on(t94, t0);
					let t96 = ld_u64(x0b as *const u8, t95, 24);
					let t97 = x5 + t87;
					let t98: R<8>;
					let t99 = bits(&t94);
					if t99.count_ones() <= 2 {
						let t100 = words16(t96);
						let t101 = words8(t97);
						let t102 = words8(x7);
						let mut t103 = [0u32; 32];
						let mut t104 = t99;
						while t104 != 0 {
							let j = t104.trailing_zeros() as usize;
							t104 &= t104 - 1;
							let t105 = splat64((((t100[32 + j] as u64) << 32 | t100[j] as u64) as usize as *const u8) as usize as u64);
							let t106 = splat(t101[j]);
							let t107 = splat(t102[j]);
							let t108 = icf91308ea8f8bc07(l, lid0, splat(u32::MAX), t105, t106, t107);
							t103[j] = vgetq_lane_u32::<0>(t108[0]);
						}
						t98 = regs8(t103);
					} else {
						t98 = icf91308ea8f8bc07(l, lid0, t94, t96, t97, x7);
					}
					t92 = bsl_r(t94, t98, t92);
				}
				x8 = t92;
				let t109 = cge_r(x8, t58);
				let t110 = splat(57344u32);
				let t111 = clt_r(x8, t110);
				let t112 = t109 & t111;
				let t113 = t84 & t112;
				if any(&t113) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] = bsl_r(t113, x7, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0]);
					let t114 = x6 - t56;
					let t115: R<8> = R(core::array::from_fn(|r| vshlq_u32(t114[r], vdupq_n_s32((10u32 & 31) as i32))));
					let t116 = splat(65536u32);
					let t117 = t116 + t115;
					let t118 = x8 - t58;
					let t119 = t117 + t118;
					res = bsl_r(t113, t119, res);
					live = live & !t113;
				}
			}
			if any(&live) {
				let t120 = i013be842b569b9f4(l, lid0, live, x6);
				let mut t121 = Z8;
				let t122 = live & t120;
				let t123 = live & !t120;
				{
					t121 = bsl_r(t122, x6, t121);
				}
				{
					t121 = bsl_r(t123, t53, t121);
				}
				res = bsl_r(live, t121, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `kept_of`.
pub(super) unsafe fn ifee31252a6f6012c(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<16>, x5: R<8>, x6: *const u8, x7: R<8>, x8: R<16>, x9: R<8>, x10: u32) -> R<8> {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x12, mut x13] = [Z8; 2];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i11adeac4ce794e32(l, lid0, live, arg0, a0, x2, x4);
	x12 = Z8;
	let t1 = iota(0u32);
	let t2: R<8> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(112))));
	let t3: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(112))));
	let t4 = cat_w(lo(t2), lo(t3));
	let t5 = splat64((t0.as_ptr() as *const u8) as usize as u64) + t4;
	let t6 = cat_w(lo(t5), hi(t5));
	x13 = i8d9a87fda95932f7(l, lid0, live, t6);
	let mut t7 = live;
	loop {
		let t8 = splat(4294967295u32);
		let t9 = cne_r(x13, t8);
		t7 = t7 & t9;
		if !any(&t7) { break; }
		let mut t10 = Z8;
		let t11 = i468c11b62b365352(l, lid0, t7, arg0, x1, x13);
		let t12 = !t11;
		let t13 = t7 & t12;
		if any(&t13) {
			t10 = t10 | t13;
		}
		let t14: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t7[r], live[r]), t10[r])));
		if any(&t14) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x14 = 0u32;
				loop {
					if !(x14 < x3) { break; }
					let t15 = x7 + x12;
					let t16 = splat64(arg0 as usize as u64);
					let t17 = splat(a0);
					let t18 = splat(x14);
					let t19 = ie5b13a7fdd4a6bc4(l, lid0, t14, t16, t17, x13, t18);
					let t20 = splat64(x6 as usize as u64);
					i06021d0416643402(l, lid0, t14, t20, t15, x14, t19);
					let t21 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t22 = x7 + x12;
				let t23 = splat64(x6 as usize as u64);
				i60a6117cd69cc18e(l, lid0, t14, t23, t22, x5);
			}
			let t24 = ne64(x8, splat64(0u64));
			let t25 = splat(x10);
			let t26 = ceq_r(x5, t25);
			let t27 = t24 & t26;
			let t28 = t14 & t27;
			{
				let t29 = x9 + x12;
				id4c2b826c05cae72(l, lid0, t28, x8, t29, x4);
			}
			let t30 = x12;
			x12 = x12 - t14;
		}
		let t31 = t7 & live;
		let t32: R<8> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(112))));
		let t33: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(112))));
		let t34 = cat_w(lo(t32), lo(t33));
		let t35 = splat64((t0.as_ptr() as *const u8) as usize as u64) + t34;
		let t36 = cat_w(lo(t35), hi(t35));
		let t37 = i8d9a87fda95932f7(l, lid0, t31, t36);
		x13 = bsl_r(t31, t37, x13);
	}
	res = x12;
	return res;
}

/// `k0_pass_count_inner`.
pub(super) unsafe fn ifef0c91676e78f8e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x10 = [[0u8; 200]; 32];
	let mut x14 = [[0u8; 136]; 32];
	let mut x8: u32 = 0;
	let mut x20: u32 = 0;
	let [mut x7, mut x9, mut x11, mut x12, mut x13, mut x15, mut x19] = [Z8; 7];
	let [mut x16, mut x17, mut x18] = [Z16; 3];
	let mut live = splat(u32::MAX);
	let t0 = Z8;
	x7 = t0;
	let t1 = gid0 >> 5;
	x8 = i8bb35fefc50dc938(l, lid0, arg5, x3, t1, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t2 = splat(32u32);
	let t3 = x7 * t2;
	let t4 = iota(gid0);
	x9 = t4 - t3;
	let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t6 = cge_r(x9, t5);
	let t7 = !t6;
	let mut t8: R<8> = t6;
	if any(&t7) {
		let t9 = iac1e5aade7120a4a(l, lid0, t7, arg5);
		let t10 = splat(if t9 { u32::MAX } else { 0 });
		t8 = bsl_r(t7, t10, t8);
	}
	{
		live = live & !t8;
	}
	if any(&live) {
		let t11 = splat(4294967295u32);
		x12 = t11;
		let t12 = x10.as_mut_ptr() as *const u8;
		x13 = i64b6f5e169c0a942(l, lid0, live, arg0, arg1, arg2, x9, t12, 0u32, &mut x11);
		let t13 = words8(live);
		for j in 0..32 { if t13[j] != 0 { core::ptr::write_bytes(((x14.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 136); } }
		let t14 = words8(live);
		for j in 0..32 { if t14[j] != 0 { core::ptr::write_bytes(((x14.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t15 = iota(0u32);
		let t16 = words8(t15);
		stj_u32(live, t0, |j| ((x14.as_mut_ptr() as *const u8) as *mut u8).add(t16[j] as usize * 136));
		let t17 = words8(live);
		for j in 0..32 { if t17[j] != 0 { core::ptr::write_bytes(((x14.as_mut_ptr() as *const u8).wrapping_add(32) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t18 = words8(t15);
		stj_u32(live, t0, |j| ((x14.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t18[j] as usize * 136));
		let t19 = words8(live);
		for j in 0..32 { if t19[j] != 0 { core::ptr::write_bytes(((x14.as_mut_ptr() as *const u8).wrapping_add(64) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 64); } }
		let t20 = splat64(0u64);
		let t21 = words8(t15);
		stj_u64(live, t20, |j| ((x14.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u8).add(t21[j] as usize * 136));
		let t22 = splat(if 0i32 != 0 { 1 } else { 0 });
		let t23 = words8(t15);
		stj_u8(live, t22, |j| ((x14.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u8).add(t23[j] as usize * 136));
		let t24 = splat(0i32 as u32);
		let t25 = words8(t15);
		stj_u32(live, t24, |j| ((x14.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u8).add(t25[j] as usize * 136));
		let t26 = x10.as_mut_ptr() as *const u8;
		let t27 = x14.as_mut_ptr() as *const u8;
		x15 = i180de119cff8ff18(l, lid0, live, t26, 0u32, t27, 0u32, x13, &mut x12);
		let t28 = splat64(arg0 as usize as u64);
		let t29 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = id82e3f7ba45cd0d0(l, lid0, live, t28, t29);
		let t30 = addrs_w(x16, live);
		x17 = ib831eafee33f462d(l, lid0, live, arg0, arg2);
		let t31 = addrs_w(x17, live);
		let t32 = splat64(arg0 as usize as u64);
		let t33 = splat((arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x18 = id82e3f7ba45cd0d0(l, lid0, live, t32, t33);
		let t34 = addrs_w(x18, live);
		x19 = i5666b9a2c516bdc8(l, lid0, live, x17);
		x20 = 0u32;
		loop {
			if !(x20 < 8u32) { break; }
			let t35 = ix_on(live, t15);
			let t36 = ld_u32((x14.as_mut_ptr() as *const u8).wrapping_add((x20 as u64).wrapping_mul(4u64) as usize) as *const u8, t35, 136);
			let t37 = i2e6e3deea1f06701(l, lid0, live, x19);
			let t38 = splat(8u32);
			let t39 = t38 * x9;
			let t40 = splat(x20);
			let t41 = t39 + t40;
			let t42 = splat(4u32);
			let t43 = t42 * t41;
			let t44 = t37 + t43;
			let t45: R<8> = lo(t44);
			let t46 = x16 + cat_w(t45, Z8);
			sta_u32(t46, live, t36);
			let t47 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		let t48 = cne_r(x15, t11);
		let t49 = live & t48;
		{
			let t50 = i2e6e3deea1f06701(l, lid0, t49, x19);
			let t51 = splat(8u32);
			let t52 = t51 * x9;
			let t53 = t52 + t0;
			let t54 = splat(4u32);
			let t55 = t54 * t53;
			let t56 = t50 + t55;
			let t57: R<8> = lo(t56);
			let t58 = x16 + cat_w(t57, Z8);
			sta_u32(t58, t49, t11);
		}
	}
}

/// `replace_rows_replace_items_n`.
#[inline]
pub(super) unsafe fn iff1ba919eb12487c(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `k0_pass_place_items_inner`.
pub(super) unsafe fn iff2adf111535e233(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z8;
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
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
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
					let t11 = i2f612c3872f74583(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `span_at`.
pub(super) unsafe fn iffbd4ad78b670a46(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = splat(!x2.wrapping_sub(1u32));
	let t1 = x1 & t0;
	let t2: R<8> = lo(x1);
	let t3 = x0 + cat_w(t2, Z8);
	let t4 = lda_u32(t3, live);
	let t5 = sx64(t4);
	let t6 = t5 * splat64((x2 as i64) as u64);
	let t7: R<8> = lo(t1);
	let t8 = cat_w(t7, Z8) + t6;
	res = lo(t8);
	return res;
}

/// `cache_slots`.
pub(super) unsafe fn iffcfced099be1765(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let mut x1 = Z8;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(360u64);
	let t1 = lda_u64(t0, live);
	x1 = lo(t1);
	let t2 = Z8;
	let t3 = ceq_r(x1, t2);
	let mut t4 = Z8;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		t4 = bsl_r(t5, t2, t4);
	}
	{
		let t7 = splat(24u32);
		let t8 = x1 + t7;
		let t9: R<8> = lo(t8);
		let t10 = x0 + cat_w(t9, Z8);
		let t11 = lda_u32(t10, t6);
		t4 = bsl_r(t6, t11, t4);
	}
	res = t4;
	return res;
}

/// `k0_pass_keep_items_n`.
#[inline]
pub(super) unsafe fn iffe53c5015efba94(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `atom_hash`.
pub(super) unsafe fn ifff0e55fca281248(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32) -> R<16> {
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z8; 4];
	let [mut x1, mut x2] = [Z16; 2];
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x3 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 56);
	let t3 = Z8;
	x6 = t3;
	let mut t4 = live;
	loop {
		let t5 = i947ec0273188337e(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
		x5 = t5;
		let t6 = cne_r(t5, t3);
		let t7 = splat(4294967295u32);
		let t8 = cne_r(x5, t7);
		let t9 = t6 & t8;
		t4 = t4 & t9;
		if !any(&t4) { break; }
		x7 = 0u32;
		let mut t10 = t4;
		loop {
			let t11 = splat(x7);
			let t12 = clt_r(t11, x5);
			t10 = t10 & t12;
			if !any(&t10) { break; }
			let t13: R<8> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))));
			let t14 = splat(255u32);
			let t15 = t13 & t14;
			let t16: R<8> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t17 = splat(8u32);
			let t18 = t17 * t16;
			let t19: R<8> = lo(t15);
			let t20: R<8> = lo(t18);
			let t21 = shlv64(cat_w(t19, Z8), t20);
			let t22 = x2 | t21;
			x2 = bsl_w(t10, t22, x2);
			let t23: R<8> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t24 = splat(7u32);
			let t25 = ceq_r(t23, t24);
			let t26 = t10 & t25;
			{
				let t27 = id26a7ef4e4c5e229(l, lid0, t26, x1, x2);
				x1 = bsl_w(t26, t27, x1);
				x2 = bsl_w(t26, t0, x2);
			}
			let t28 = t10 & live;
			let t29 = x7;
			x7 = x7.wrapping_add(1u32);
			let t30 = x6;
			x6 = x6 - t28;
		}
	}
	let t31: R<8> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
	let t32 = cne_r(t31, t3);
	let t33 = live & t32;
	{
		let t34 = id26a7ef4e4c5e229(l, lid0, t33, x1, x2);
		x1 = bsl_w(t33, t34, x1);
	}
	let t35 = cat_w(lo(x6), Z8);
	res = id26a7ef4e4c5e229(l, lid0, live, x1, t35);
	return res;
}

