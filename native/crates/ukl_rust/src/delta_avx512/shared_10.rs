//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `fx_checked_here`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i305fcb9d97111128(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 120);
	let t3 = splat(8u32);
	let t4: R<1> = R([vmulq_u32(t3[0], x1[0])]);
	let t5 = splat(5u32);
	let t6: R<1> = R([vaddq_u32(t4[0], t5[0])]);
	let t7 = splat(4u32);
	let t8: R<1> = R([vmulq_u32(t7[0], t6[0])]);
	let t9 = splat(480u32);
	let t10: R<1> = R([vaddq_u32(t9[0], t8[0])]);
	let t11: R<1> = R([t10[0]]);
	let t12 = t2 + cat_w(t11, Z1);
	x2 = lda_u32(t12, live);
	let t13 = ix_on(live, t0);
	let t14 = ld_u32(x0b.wrapping_add(52u64 as usize) as *const u8, t13, 120);
	let t15: R<1> = R([vceqq_u32(t14[0], t7[0])]);
	let t16: R<1> = R([vandq_u32(live[0], t15[0])]);
	let mut t17: R<1> = t15;
	if any(&t16) {
		let t18 = ix_on(t16, t0);
		let t19 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t18, 120);
		let t20 = splat(1u32);
		let t21: R<1> = R([vceqq_u32(t19[0], t20[0])]);
		t17 = R([vbslq_u32(t16[0], t21[0], t17[0])]);
	}
	let t22: R<1> = R([vandq_u32(live[0], t17[0])]);
	if any(&t22) {
		let t23 = splat(1u32);
		let t24: R<1> = R([vceqq_u32(x2[0], t23[0])]);
		let t25: R<1> = R([vandq_u32(t22[0], t24[0])]);
		let mut t26: R<1> = t24;
		if any(&t25) {
			let t27 = ix_on(t25, t0);
			let t28 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t27, 120);
			let t29: R<1> = R([vmulq_u32(t3[0], x1[0])]);
			let t30: R<1> = R([vaddq_u32(t29[0], t7[0])]);
			let t31: R<1> = R([vmulq_u32(t7[0], t30[0])]);
			let t32: R<1> = R([vaddq_u32(t9[0], t31[0])]);
			let t33: R<1> = R([t32[0]]);
			let t34 = t28 + cat_w(t33, Z1);
			let t35 = lda_u32(t34, t25);
			let t36 = ix_on(t25, t0);
			let t37 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t36, 120);
			let t38: R<1> = R([vceqq_u32(t35[0], t37[0])]);
			t26 = R([vbslq_u32(t25[0], t38[0], t26[0])]);
		}
		res = R([vbslq_u32(t22[0], t26[0], res[0])]);
		live = R([vbicq_u32(live[0], t22[0])]);
	}
	if any(&live) {
		let t39 = ix_on(live, t0);
		let t40 = ld_u32(x0b.wrapping_add(52u64 as usize) as *const u8, t39, 120);
		let t41: R<1> = R([vceqq_u32(t40[0], t7[0])]);
		let t42: R<1> = R([vandq_u32(t41[0], live[0])]);
		if any(&t42) {
			let t43 = splat(3u32);
			let t44: R<1> = R([vceqq_u32(x2[0], t43[0])]);
			res = R([vbslq_u32(live[0], t44[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
		if any(&live) {
			let t45 = Z1;
			let t46: R<1> = R([vceqq_u32(x2[0], t45[0])]);
			res = R([vbslq_u32(live[0], t46[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `merge_encsum_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i30d3db8d9022ddec(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_96: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
	let t5 = ice8caa1ae42aa2e5(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_96 = (t5.as_ptr().wrapping_add(96) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = x9_100.wrapping_mul(x9_96).wrapping_mul(6u32);
	}
	res = t7;
	return res;
}

/// `ch_name`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3101405974d17494(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(320u32.wrapping_add(4u32.wrapping_mul(x1)) as u64);
	let t1 = lda_u32(t0, live);
	res = cat_w(lo(t1), Z1);
	return res;
}

/// `n_out`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i31094903b6b44f74(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(0usize) as *const u32).read_unaligned();
	return res;
}

/// `text_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3142d10d34f7ec1c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: &mut R<1>, x2: &mut R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 56);
	let t3: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = Z1;
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 56);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
		let t9 = splat(1u32);
		let t10: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t10[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t11: R<1> = R([t8[0]]);
		let t12 = t7 + cat_w(t11, Z1);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 56);
		let t15: R<1> = R([vceqzq_u32(t14[0])]);
		let t16 = splat(92u32);
		let t17: R<1> = R([vcneq_u32(x3[0], t16[0])]);
		let t18: R<1> = R([vorrq_u32(t15[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		if any(&t19) {
			let t20 = splat(128u32);
			let t21: R<1> = R([vcltq_u32(x3[0], t20[0])]);
			let mut t22 = Z1;
			let t23: R<1> = R([vandq_u32(t19[0], t21[0])]);
			let t24: R<1> = R([vbicq_u32(t19[0], t21[0])]);
			{
				t22 = R([vbslq_u32(t23[0], t9[0], t22[0])]);
			}
			{
				let t25 = splat(224u32);
				let t26: R<1> = R([vcltq_u32(x3[0], t25[0])]);
				let mut t27 = Z1;
				let t28: R<1> = R([vandq_u32(t24[0], t26[0])]);
				let t29: R<1> = R([vbicq_u32(t24[0], t26[0])]);
				{
					let t30 = splat(2u32);
					t27 = R([vbslq_u32(t28[0], t30[0], t27[0])]);
				}
				{
					let t31 = splat(240u32);
					let t32: R<1> = R([vcltq_u32(x3[0], t31[0])]);
					let mut t33 = Z1;
					let t34: R<1> = R([vandq_u32(t29[0], t32[0])]);
					let t35: R<1> = R([vbicq_u32(t29[0], t32[0])]);
					{
						let t36 = splat(3u32);
						t33 = R([vbslq_u32(t34[0], t36[0], t33[0])]);
					}
					{
						let t37 = splat(4u32);
						t33 = R([vbslq_u32(t35[0], t37[0], t33[0])]);
					}
					t27 = R([vbslq_u32(t29[0], t33[0], t27[0])]);
				}
				t22 = R([vbslq_u32(t24[0], t27[0], t22[0])]);
			}
			x4 = t22;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t19[0], x3[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				let t39 = splat(x5);
				let t40: R<1> = R([vcltq_u32(t39[0], x4[0])]);
				let t41: R<1> = R([vandq_u32(t38[0], t40[0])]);
				let mut t42: R<1> = t40;
				if any(&t41) {
					let t43 = ix_on(t41, t0);
					let t44 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t43, 56);
					let t45: R<1> = R([vcltq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t44[0])]);
					t42 = R([vbslq_u32(t41[0], t45[0], t42[0])]);
				}
				t38 = R([vandq_u32(t38[0], t42[0])]);
				if !any(&t38) { break; }
				let t46 = ix_on(t38, t0);
				let t47 = ld_u64(x0b as *const u8, t46, 56);
				let t48 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t49: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t38[0], t49[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t50: R<1> = R([t48[0]]);
				let t51 = t47 + cat_w(t50, Z1);
				let t52 = lda_u8(t51, t38);
				let t53: R<1> = R([vshlq_u32(t52[0], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))]);
				let t54: R<1> = R([vorrq_u32((*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0], t53[0])]);
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t38[0], t54[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
				let t55: R<1> = R([vandq_u32(t38[0], live[0])]);
				let t56 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = R([vbslq_u32(t19[0], x4[0], res[0])]);
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			let t57 = ix_on(live, t0);
			let t58 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t57, 56);
			let t59: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t58[0])]);
			let t60: R<1> = R([vandq_u32(live[0], t59[0])]);
			if any(&t60) {
				let t61 = i7d881ea48724f194(l, lid0, t60, t16, &mut (*x2));
				res = R([vbslq_u32(t60[0], t61[0], res[0])]);
				live = R([vbicq_u32(live[0], t60[0])]);
			}
			if any(&live) {
				let t62 = ix_on(live, t0);
				let t63 = ld_u64(x0b as *const u8, t62, 56);
				let t64 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t65: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t65[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t66: R<1> = R([t64[0]]);
				let t67 = t63 + cat_w(t66, Z1);
				x6 = lda_u8(t67, live);
				let t68 = R([vdupq_n_u32(6)]);
				let t69: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(117u32)), vdupq_n_u32(5), t68[0])]);
				let t70: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(114u32)), vdupq_n_u32(4), t69[0])]);
				let t71: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(116u32)), vdupq_n_u32(3), t70[0])]);
				let t72: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(110u32)), vdupq_n_u32(2), t71[0])]);
				let t73: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(92u32)), vdupq_n_u32(1), t72[0])]);
				let t74: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(34u32)), Z, t73[0])]);
				let t75 = t74;
				't76: {
					let t77: R<1> = R([vandq_u32(live[0], vcleq_u32(t75[0], Z))]);
					if any(&t77) {
						let t78 = splat(34u32);
						let t79 = i7d881ea48724f194(l, lid0, t77, t78, &mut (*x2));
						res = R([vbslq_u32(t77[0], t79[0], res[0])]);
						live = R([vbicq_u32(live[0], t77[0])]);
					}
					let t80: R<1> = R([vandq_u32(live[0], vcleq_u32(t75[0], vdupq_n_u32(1)))]);
					if any(&t80) {
						let t81 = i7d881ea48724f194(l, lid0, t80, t16, &mut (*x2));
						res = R([vbslq_u32(t80[0], t81[0], res[0])]);
						live = R([vbicq_u32(live[0], t80[0])]);
					}
					let t82: R<1> = R([vandq_u32(live[0], vcleq_u32(t75[0], vdupq_n_u32(2)))]);
					if any(&t82) {
						let t83 = splat(10u32);
						let t84 = i7d881ea48724f194(l, lid0, t82, t83, &mut (*x2));
						res = R([vbslq_u32(t82[0], t84[0], res[0])]);
						live = R([vbicq_u32(live[0], t82[0])]);
					}
					let t85: R<1> = R([vandq_u32(live[0], vcleq_u32(t75[0], vdupq_n_u32(3)))]);
					if any(&t85) {
						let t86 = splat(9u32);
						let t87 = i7d881ea48724f194(l, lid0, t85, t86, &mut (*x2));
						res = R([vbslq_u32(t85[0], t87[0], res[0])]);
						live = R([vbicq_u32(live[0], t85[0])]);
					}
					let t88: R<1> = R([vandq_u32(live[0], vcleq_u32(t75[0], vdupq_n_u32(4)))]);
					if any(&t88) {
						let t89 = splat(13u32);
						let t90 = i7d881ea48724f194(l, lid0, t88, t89, &mut (*x2));
						res = R([vbslq_u32(t88[0], t90[0], res[0])]);
						live = R([vbicq_u32(live[0], t88[0])]);
					}
					let t91: R<1> = R([vandq_u32(live[0], vcleq_u32(t75[0], vdupq_n_u32(5)))]);
					if any(&t91) {
						let t92 = i6e576272425fa323(l, lid0, t91, x0b, x0i, &mut (*x1));
						x7 = R([vbslq_u32(t91[0], t92[0], x7[0])]);
						let t93 = splat(4294967295u32);
						let t94: R<1> = R([vceqq_u32(x7[0], t93[0])]);
						let mut t95 = Z1;
						let t96: R<1> = R([vandq_u32(t91[0], t94[0])]);
						let t97: R<1> = R([vbicq_u32(t91[0], t94[0])]);
						{
							t95 = R([vbslq_u32(t96[0], t93[0], t95[0])]);
						}
						if any(&t97) {
							let t98 = i7d881ea48724f194(l, lid0, t97, x7, &mut (*x2));
							t95 = R([vbslq_u32(t97[0], t98[0], t95[0])]);
						}
						res = R([vbslq_u32(t91[0], t95[0], res[0])]);
						live = R([vbicq_u32(live[0], t91[0])]);
					}
					let t99: R<1> = R([vandq_u32(live[0], vcleq_u32(t75[0], vdupq_n_u32(6)))]);
					if any(&t99) {
						let t100 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
						let t101: R<1> = R([vsubq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t99[0], t101[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
						let t102 = i7d881ea48724f194(l, lid0, t99, t16, &mut (*x2));
						res = R([vbslq_u32(t99[0], t102[0], res[0])]);
						live = R([vbicq_u32(live[0], t99[0])]);
					}
				}
			}
		}
	}
	res
}

/// `consolidate_sketch_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3149e8a67e01c707(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z1;
		let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<1>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 16];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
				t4 = t5;
			}
			let mut t10 = Z1;
			let t11: R<1> = R([vandq_u32(t3[0], t4[0])]);
			let t12: R<1> = R([vbicq_u32(t3[0], t4[0])]);
			{
				let t13 = splat(1u32);
				t10 = R([vbslq_u32(t11[0], t13[0], t10[0])]);
			}
			{
				t10 = R([vbslq_u32(t12[0], t1[0], t10[0])]);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = i25387e31e9d877d6(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	ic17f235260f14899(l, lid0, t15.as_ptr(), x17, t18, x13, x9, x10, arg8, arg8_x7, arg5);
}

/// `delta_work`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3190d2aeec91e013(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> *const u8 {
	let mut x1: u64 = 0;
	let mut x2: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	x1 = (x0 as *const u64).read_unaligned();
	x2 = x0.wrapping_add(8usize).wrapping_add(x1.wrapping_sub(1u64).wrapping_mul(32u64) as usize);
	let mut t0: bool = x1 != 0u64;
	if t0 {
		t0 = (x2 as *const u32).read_unaligned() == 4294967295u32;
	}
	let t1: *const u8;
	if t0 {
		t1 = (x2.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(320usize);
	} else {
		t1 = 0u64 as u64 as usize as *const u8;
	}
	res = t1;
	return res;
}

/// `src_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i319dbab33a37e43a(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 312);
	let t3 = ne64(t2, splat64(0u64));
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 312);
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 32]>(t6);
			let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t11 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t12 = [0u32; 32];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t9[16 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[16 + j] = (t15 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 32], R<2>>(t12);
		} else {
			t7 = ida10d64194e4ab8c(l, lid0, t4, t6, x1, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t4[0], t7[r], res[r])));
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t16 = ia66d6ef2c1d76293(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], x4[0])]);
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 312);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t22, 312);
			let t24 = ida951a5a039503cf(l, lid0, t18, t21, t23, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t24[r], t17[r])));
		}
		if any(&t19) {
			let t25 = i034dcc8d62770ea2(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t19[0], t25[r], t17[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `text_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i31dd6b68c6e0608e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>) -> R<1> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = addrs_w(x1, live);
	let t1 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
	let t2 = x0 + splat64(12u64);
	let t3 = lda_u32(t2, live);
	let t4: R<1> = R([vcgeq_u32(t1[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		let t6 = Z1;
		res = R([vbslq_u32(t5[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t7 = addrs_w(x0, live);
		let t8 = ldj_u64(|j| (t7[j] as *const u8) as *const u8);
		let t9 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
		let t10 = t9;
		let t11 = splat(1u32);
		let t12: R<1> = R([vaddq_u32(t9[0], t11[0])]);
		sta_u32(x1, live, t12);
		let t13: R<1> = R([t10[0]]);
		let t14 = t8 + cat_w(t13, Z1);
		x3 = lda_u8(t14, live);
		let t15 = x0 + splat64(16u64);
		let t16: [usize; 16] = core::array::from_fn(|j| t7[j].wrapping_add(16u64 as u64 as usize));
		let t17 = ldj_u8(|j| (t16[j] as *const u8) as *const u8);
		let t18: R<1> = R([vceqzq_u32(t17[0])]);
		let t19 = splat(92u32);
		let t20: R<1> = R([vcneq_u32(x3[0], t19[0])]);
		let t21: R<1> = R([vorrq_u32(t18[0], t20[0])]);
		let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
		if any(&t22) {
			let t23 = splat(128u32);
			let t24: R<1> = R([vcltq_u32(x3[0], t23[0])]);
			let mut t25 = Z1;
			let t26: R<1> = R([vandq_u32(t22[0], t24[0])]);
			let t27: R<1> = R([vbicq_u32(t22[0], t24[0])]);
			{
				t25 = R([vbslq_u32(t26[0], t11[0], t25[0])]);
			}
			{
				let t28 = splat(224u32);
				let t29: R<1> = R([vcltq_u32(x3[0], t28[0])]);
				let mut t30 = Z1;
				let t31: R<1> = R([vandq_u32(t27[0], t29[0])]);
				let t32: R<1> = R([vbicq_u32(t27[0], t29[0])]);
				{
					let t33 = splat(2u32);
					t30 = R([vbslq_u32(t31[0], t33[0], t30[0])]);
				}
				{
					let t34 = splat(240u32);
					let t35: R<1> = R([vcltq_u32(x3[0], t34[0])]);
					let mut t36 = Z1;
					let t37: R<1> = R([vandq_u32(t32[0], t35[0])]);
					let t38: R<1> = R([vbicq_u32(t32[0], t35[0])]);
					{
						let t39 = splat(3u32);
						t36 = R([vbslq_u32(t37[0], t39[0], t36[0])]);
					}
					{
						let t40 = splat(4u32);
						t36 = R([vbslq_u32(t38[0], t40[0], t36[0])]);
					}
					t30 = R([vbslq_u32(t32[0], t36[0], t30[0])]);
				}
				t25 = R([vbslq_u32(t27[0], t30[0], t25[0])]);
			}
			x4 = t25;
			sta_u32(x2, t22, x3);
			x5 = 1u32;
			let mut t41 = t22;
			loop {
				let t42 = splat(x5);
				let t43: R<1> = R([vcltq_u32(t42[0], x4[0])]);
				let t44: R<1> = R([vandq_u32(t41[0], t43[0])]);
				let mut t45: R<1> = t43;
				if any(&t44) {
					let t46 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
					let t47 = x0 + splat64(12u64);
					let t48: [usize; 16] = core::array::from_fn(|j| t7[j].wrapping_add(12u64 as u64 as usize));
					let t49 = ldj_u32(|j| (t48[j] as *const u8) as *const u8);
					let t50: R<1> = R([vcltq_u32(t46[0], t49[0])]);
					t45 = R([vbslq_u32(t44[0], t50[0], t45[0])]);
				}
				t41 = R([vandq_u32(t41[0], t45[0])]);
				if !any(&t41) { break; }
				let t51 = lda_u32(x2, t41);
				let t52 = ldj_u64(|j| (t7[j] as *const u8) as *const u8);
				let t53 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
				let t54 = t53;
				let t55: R<1> = R([vaddq_u32(t53[0], t11[0])]);
				sta_u32(x1, t41, t55);
				let t56: R<1> = R([t54[0]]);
				let t57 = t52 + cat_w(t56, Z1);
				let t58 = lda_u8(t57, t41);
				let t59: R<1> = R([vshlq_u32(t58[0], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))]);
				let t60: R<1> = R([vorrq_u32(t51[0], t59[0])]);
				sta_u32(x2, t41, t60);
				let t61: R<1> = R([vandq_u32(t41[0], live[0])]);
				let t62 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = R([vbslq_u32(t22[0], x4[0], res[0])]);
			live = R([vbicq_u32(live[0], t22[0])]);
		}
		if any(&live) {
			let t63 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
			let t64 = x0 + splat64(12u64);
			let t65: [usize; 16] = core::array::from_fn(|j| t7[j].wrapping_add(12u64 as u64 as usize));
			let t66 = ldj_u32(|j| (t65[j] as *const u8) as *const u8);
			let t67: R<1> = R([vcgeq_u32(t63[0], t66[0])]);
			let t68: R<1> = R([vandq_u32(live[0], t67[0])]);
			if any(&t68) {
				let t69: R<1>;
				let t70 = bits(&t68);
				if t70.count_ones() <= 2 {
					let t71 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
					let mut t72 = [0u32; 16];
					let mut t73 = t70;
					while t73 != 0 {
						let j = t73.trailing_zeros() as usize;
						t73 &= t73 - 1;
						let t74 = i9b105ead89b217ab(l, lid0, 92u32, ((t71[16 + j] as u64) << 32 | t71[j] as u64) as usize as *const u8);
						t72[j] = t74;
					}
					t69 = core::mem::transmute::<[u32; 16], R<1>>(t72);
				} else {
					t69 = i0502bd15824d4913(l, lid0, t68, t19, x2);
				}
				res = R([vbslq_u32(t68[0], t69[0], res[0])]);
				live = R([vbicq_u32(live[0], t68[0])]);
			}
			if any(&live) {
				let t75 = ldj_u64(|j| (t7[j] as *const u8) as *const u8);
				let t76 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
				let t77 = t76;
				let t78: R<1> = R([vaddq_u32(t76[0], t11[0])]);
				sta_u32(x1, live, t78);
				let t79: R<1> = R([t77[0]]);
				let t80 = t75 + cat_w(t79, Z1);
				x6 = lda_u8(t80, live);
				let t81 = R([vdupq_n_u32(6)]);
				let t82: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(117u32)), vdupq_n_u32(5), t81[0])]);
				let t83: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(114u32)), vdupq_n_u32(4), t82[0])]);
				let t84: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(116u32)), vdupq_n_u32(3), t83[0])]);
				let t85: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(110u32)), vdupq_n_u32(2), t84[0])]);
				let t86: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(92u32)), vdupq_n_u32(1), t85[0])]);
				let t87: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(34u32)), Z, t86[0])]);
				let t88 = t87;
				't89: {
					let t90: R<1> = R([vandq_u32(live[0], vcleq_u32(t88[0], Z))]);
					if any(&t90) {
						let t91: R<1>;
						let t92 = bits(&t90);
						if t92.count_ones() <= 2 {
							let t93 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
							let mut t94 = [0u32; 16];
							let mut t95 = t92;
							while t95 != 0 {
								let j = t95.trailing_zeros() as usize;
								t95 &= t95 - 1;
								let t96 = i9b105ead89b217ab(l, lid0, 34u32, ((t93[16 + j] as u64) << 32 | t93[j] as u64) as usize as *const u8);
								t94[j] = t96;
							}
							t91 = core::mem::transmute::<[u32; 16], R<1>>(t94);
						} else {
							let t97 = splat(34u32);
							t91 = i0502bd15824d4913(l, lid0, t90, t97, x2);
						}
						res = R([vbslq_u32(t90[0], t91[0], res[0])]);
						live = R([vbicq_u32(live[0], t90[0])]);
					}
					let t98: R<1> = R([vandq_u32(live[0], vcleq_u32(t88[0], vdupq_n_u32(1)))]);
					if any(&t98) {
						let t99: R<1>;
						let t100 = bits(&t98);
						if t100.count_ones() <= 2 {
							let t101 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
							let mut t102 = [0u32; 16];
							let mut t103 = t100;
							while t103 != 0 {
								let j = t103.trailing_zeros() as usize;
								t103 &= t103 - 1;
								let t104 = i9b105ead89b217ab(l, lid0, 92u32, ((t101[16 + j] as u64) << 32 | t101[j] as u64) as usize as *const u8);
								t102[j] = t104;
							}
							t99 = core::mem::transmute::<[u32; 16], R<1>>(t102);
						} else {
							t99 = i0502bd15824d4913(l, lid0, t98, t19, x2);
						}
						res = R([vbslq_u32(t98[0], t99[0], res[0])]);
						live = R([vbicq_u32(live[0], t98[0])]);
					}
					let t105: R<1> = R([vandq_u32(live[0], vcleq_u32(t88[0], vdupq_n_u32(2)))]);
					if any(&t105) {
						let t106: R<1>;
						let t107 = bits(&t105);
						if t107.count_ones() <= 2 {
							let t108 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
							let mut t109 = [0u32; 16];
							let mut t110 = t107;
							while t110 != 0 {
								let j = t110.trailing_zeros() as usize;
								t110 &= t110 - 1;
								let t111 = i9b105ead89b217ab(l, lid0, 10u32, ((t108[16 + j] as u64) << 32 | t108[j] as u64) as usize as *const u8);
								t109[j] = t111;
							}
							t106 = core::mem::transmute::<[u32; 16], R<1>>(t109);
						} else {
							let t112 = splat(10u32);
							t106 = i0502bd15824d4913(l, lid0, t105, t112, x2);
						}
						res = R([vbslq_u32(t105[0], t106[0], res[0])]);
						live = R([vbicq_u32(live[0], t105[0])]);
					}
					let t113: R<1> = R([vandq_u32(live[0], vcleq_u32(t88[0], vdupq_n_u32(3)))]);
					if any(&t113) {
						let t114: R<1>;
						let t115 = bits(&t113);
						if t115.count_ones() <= 2 {
							let t116 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
							let mut t117 = [0u32; 16];
							let mut t118 = t115;
							while t118 != 0 {
								let j = t118.trailing_zeros() as usize;
								t118 &= t118 - 1;
								let t119 = i9b105ead89b217ab(l, lid0, 9u32, ((t116[16 + j] as u64) << 32 | t116[j] as u64) as usize as *const u8);
								t117[j] = t119;
							}
							t114 = core::mem::transmute::<[u32; 16], R<1>>(t117);
						} else {
							let t120 = splat(9u32);
							t114 = i0502bd15824d4913(l, lid0, t113, t120, x2);
						}
						res = R([vbslq_u32(t113[0], t114[0], res[0])]);
						live = R([vbicq_u32(live[0], t113[0])]);
					}
					let t121: R<1> = R([vandq_u32(live[0], vcleq_u32(t88[0], vdupq_n_u32(4)))]);
					if any(&t121) {
						let t122: R<1>;
						let t123 = bits(&t121);
						if t123.count_ones() <= 2 {
							let t124 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
							let mut t125 = [0u32; 16];
							let mut t126 = t123;
							while t126 != 0 {
								let j = t126.trailing_zeros() as usize;
								t126 &= t126 - 1;
								let t127 = i9b105ead89b217ab(l, lid0, 13u32, ((t124[16 + j] as u64) << 32 | t124[j] as u64) as usize as *const u8);
								t125[j] = t127;
							}
							t122 = core::mem::transmute::<[u32; 16], R<1>>(t125);
						} else {
							let t128 = splat(13u32);
							t122 = i0502bd15824d4913(l, lid0, t121, t128, x2);
						}
						res = R([vbslq_u32(t121[0], t122[0], res[0])]);
						live = R([vbicq_u32(live[0], t121[0])]);
					}
					let t129: R<1> = R([vandq_u32(live[0], vcleq_u32(t88[0], vdupq_n_u32(5)))]);
					if any(&t129) {
						let t130: R<1>;
						let t131 = bits(&t129);
						if t131.count_ones() <= 2 {
							let t132 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
							let t133 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
							let mut t134 = [0u32; 16];
							let mut t135 = t131;
							while t135 != 0 {
								let j = t135.trailing_zeros() as usize;
								t135 &= t135 - 1;
								let t136 = i7e8ff1caf6def2b8(l, lid0, ((t132[16 + j] as u64) << 32 | t132[j] as u64) as usize as *const u8, ((t133[16 + j] as u64) << 32 | t133[j] as u64) as usize as *const u8);
								t134[j] = t136;
							}
							t130 = core::mem::transmute::<[u32; 16], R<1>>(t134);
						} else {
							t130 = i32c28d94a42cd4c6(l, lid0, t129, x0, x1);
						}
						x7 = R([vbslq_u32(t129[0], t130[0], x7[0])]);
						let t137 = splat(4294967295u32);
						let t138: R<1> = R([vceqq_u32(x7[0], t137[0])]);
						let mut t139 = Z1;
						let t140: R<1> = R([vandq_u32(t129[0], t138[0])]);
						let t141: R<1> = R([vbicq_u32(t129[0], t138[0])]);
						{
							t139 = R([vbslq_u32(t140[0], t137[0], t139[0])]);
						}
						if any(&t141) {
							let t142: R<1>;
							let t143 = bits(&t141);
							if t143.count_ones() <= 2 {
								let t144 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
								let t145 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
								let mut t146 = [0u32; 16];
								let mut t147 = t143;
								while t147 != 0 {
									let j = t147.trailing_zeros() as usize;
									t147 &= t147 - 1;
									let t148 = i9b105ead89b217ab(l, lid0, t144[j], ((t145[16 + j] as u64) << 32 | t145[j] as u64) as usize as *const u8);
									t146[j] = t148;
								}
								t142 = core::mem::transmute::<[u32; 16], R<1>>(t146);
							} else {
								t142 = i0502bd15824d4913(l, lid0, t141, x7, x2);
							}
							t139 = R([vbslq_u32(t141[0], t142[0], t139[0])]);
						}
						res = R([vbslq_u32(t129[0], t139[0], res[0])]);
						live = R([vbicq_u32(live[0], t129[0])]);
					}
					let t149: R<1> = R([vandq_u32(live[0], vcleq_u32(t88[0], vdupq_n_u32(6)))]);
					if any(&t149) {
						let t150 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
						let t151 = t150;
						let t152: R<1> = R([vsubq_u32(t150[0], t11[0])]);
						sta_u32(x1, t149, t152);
						let t153: R<1>;
						let t154 = bits(&t149);
						if t154.count_ones() <= 2 {
							let t155 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
							let mut t156 = [0u32; 16];
							let mut t157 = t154;
							while t157 != 0 {
								let j = t157.trailing_zeros() as usize;
								t157 &= t157 - 1;
								let t158 = i9b105ead89b217ab(l, lid0, 92u32, ((t155[16 + j] as u64) << 32 | t155[j] as u64) as usize as *const u8);
								t156[j] = t158;
							}
							t153 = core::mem::transmute::<[u32; 16], R<1>>(t156);
						} else {
							t153 = i0502bd15824d4913(l, lid0, t149, t19, x2);
						}
						res = R([vbslq_u32(t149[0], t153[0], res[0])]);
						live = R([vbicq_u32(live[0], t149[0])]);
					}
				}
			}
		}
	}
	res
}

/// `atom_is`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i31eb5273986c36db(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2b: *const u8, x2i: u32) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = if4f8b1f886891105(l, lid0, live, x0, 88u32, 1u32);
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x1[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		t2 = R([vbslq_u32(t3[0], t0[0], t2[0])]);
	}
	if any(&t4) {
		let t5 = splat(1u32);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7: R<1>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<1>, [u32; 16]>(t6);
			let mut t10 = [0u32; 16];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i8eaea66ddcbc26ce(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 16], R<1>>(t10);
		} else {
			t7 = ifdd4ef724b8c941a(l, lid0, t4, x0, t6);
		}
		t2 = R([vbslq_u32(t4[0], t7[0], t2[0])]);
	}
	x4 = t2;
	x5 = ifdd4ef724b8c941a(l, lid0, live, x0, x1);
	let t13 = iota(x2i);
	let t14 = ix_on(live, t13);
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t14, 24);
	let mut t15 = live;
	loop {
		let t16 = id9aa1f159d37aa1b(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = R([vbslq_u32(t15[0], t16[0], x8[0])]);
		let t17: R<1> = R([vcneq_u32(t16[0], t0[0])]);
		let t18 = splat(4294967295u32);
		let t19: R<1> = R([vcneq_u32(x8[0], t18[0])]);
		let t20: R<1> = R([vandq_u32(t17[0], t19[0])]);
		t15 = R([vandq_u32(t15[0], t20[0])]);
		if !any(&t15) { break; }
		x9 = 0u32;
		let mut t21 = t15;
		loop {
			let t22 = splat(x9);
			let t23: R<1> = R([vcltq_u32(t22[0], x8[0])]);
			t21 = R([vandq_u32(t21[0], t23[0])]);
			if !any(&t21) { break; }
			let t24: R<1> = R([vcgeq_u32(x4[0], x5[0])]);
			let t25: R<1> = R([vbicq_u32(t21[0], t24[0])]);
			let mut t26: R<1> = t24;
			if any(&t25) {
				let t27 = splat(x3);
				let t28: R<1> = R([vaddq_u32(t27[0], x4[0])]);
				let t29 = ix_on(t25, t28);
				let t30 = ld_u8(a0 as *const u8, t29, 1);
				let t31: R<1> = R([vshlq_u32(x7[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))]);
				let t32 = splat(255u32);
				let t33: R<1> = R([vandq_u32(t31[0], t32[0])]);
				let t34: R<1> = R([vcneq_u32(t30[0], t33[0])]);
				t26 = R([vbslq_u32(t25[0], t34[0], t26[0])]);
			}
			let t35: R<1> = R([vandq_u32(t21[0], t26[0])]);
			{
				let t36 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t35[0], t36[0], res[0])]);
				live = R([vbicq_u32(live[0], t35[0])]);
			}
			let t37: R<1> = R([vandq_u32(t21[0], live[0])]);
			let t38 = x9;
			x9 = x9.wrapping_add(1u32);
			let t39 = x4;
			x4 = R([vsubq_u32(x4[0], t37[0])]);
			t21 = R([vandq_u32(t21[0], live[0])]);
		}
		t15 = R([vandq_u32(t15[0], live[0])]);
	}
	if any(&live) {
		let t40: R<1> = R([vceqq_u32(x8[0], t0[0])]);
		let t41: R<1> = R([vceqq_u32(x4[0], x5[0])]);
		let t42: R<1> = R([vandq_u32(t40[0], t41[0])]);
		res = R([vbslq_u32(live[0], t42[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `drop_parts_header_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i32089b6bcaa5eb68(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i07c9c1b771c1a842(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<1>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 16];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
					t6 = R([vmvnq_u32(t7[0])]);
				}
				x10 = t6;
				let t12: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z1;
				let t14: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t15: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t14) {
					let t16: R<1>;
					let t17 = bits(&t14);
					if t17.count_ones() <= 2 {
						let mut t18 = [0u32; 16];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = i1258c1a83ec70fba(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i1258c1a83ec70fba(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					i64171258a33c2bed(l, lid0, x8, x3, t31[j]);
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

/// `delta_walk`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3209f188cf4be756(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = x0 + splat64(1u64.wrapping_mul(4u64));
		let t3 = splat(x1);
		let t4 = id4b06221d51aeabb(l, lid0, t1, t2, t3);
	}
}

/// `src_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i32571caae9dcbbe2(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 120);
	let t3 = ne64(t2, splat64(0u64));
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 120);
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 32]>(t6);
			let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t11 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t12 = [0u32; 32];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t9[16 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[16 + j] = (t15 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 32], R<2>>(t12);
		} else {
			t7 = ida10d64194e4ab8c(l, lid0, t4, t6, x1, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t4[0], t7[r], res[r])));
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t16 = id800e09c39d44451(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], x4[0])]);
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 120);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t22, 120);
			let t24 = i0f2cd3b1e331355e(l, lid0, t18, t21, t23, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t24[r], t17[r])));
		}
		if any(&t19) {
			let t25 = i81ec57fa4bfb0930(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t19[0], t25[r], t17[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_run_key`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3260fd05e2f746dc(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 120);
	x4 = i79be5bd5b616780b(l, lid0, live, t2, x1);
	x5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	x6 = 0u32;
	let mut t3 = live;
	loop {
		let t4 = ix_on(t3, t0);
		let t5 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t4, 120);
		let t6: R<1>;
		let t7 = bits(&t3);
		if t7.count_ones() <= 2 {
			let t8 = core::mem::transmute::<R<2>, [u32; 32]>(t5);
			let t9 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t10 = [0u32; 16];
			let mut t11 = t7;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t8[16 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j]);
				t10[j] = t12;
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t10);
		} else {
			t6 = i6b371e870e33c626(l, lid0, t3, t5, x1);
		}
		let t13 = splat(x6);
		let t14: R<1> = R([vcltq_u32(t13[0], t6[0])]);
		let t15: R<1> = R([vandq_u32(t14[0], x5[0])]);
		t3 = R([vandq_u32(t3[0], t15[0])]);
		if !any(&t3) { break; }
		let t16: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((x6 & 31) as i32)))]);
		let t17 = splat(1u32);
		let t18: R<1> = R([vandq_u32(t16[0], t17[0])]);
		let t19 = Z1;
		let t20: R<1> = R([vcneq_u32(t18[0], t19[0])]);
		let t21: R<1> = R([vandq_u32(t3[0], t20[0])]);
		if any(&t21) {
			let t22: R<2>;
			let t23 = bits(&t21);
			if t23.count_ones() <= 2 {
				let t24 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
				let t25 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut t26 = [0u32; 32];
				let mut t27 = t23;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t24[16 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], x6);
					let t29: u64 = t28 as u64;
					t26[j] = t29 as u32;
					t26[16 + j] = (t29 >> 32) as u32;
				}
				t22 = core::mem::transmute::<[u32; 32], R<2>>(t26);
			} else {
				let t30 = splat(x6);
				t22 = ida10d64194e4ab8c(l, lid0, t21, x2, x3, t30);
			}
			let t31: R<1>;
			let t32 = bits(&t21);
			if t32.count_ones() <= 2 {
				let t33 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t34 = [0u32; 16];
				let mut t35 = t32;
				while t35 != 0 {
					let j = t35.trailing_zeros() as usize;
					t35 &= t35 - 1;
					let t36 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t33[j], x6);
					t34[j] = t36;
				}
				t31 = core::mem::transmute::<[u32; 16], R<1>>(t34);
			} else {
				let t37 = splat(x6);
				t31 = i76407ef7fb0397e1(l, lid0, t21, x1, t37);
			}
			let t38 = i980a4da9a986ac37(l, lid0, t21, x0b, x0i, t31);
			let t39 = eq64(t22, t38);
			x5 = R([vbslq_u32(t21[0], t39[0], x5[0])]);
		}
		let t40: R<1> = R([vandq_u32(t3[0], live[0])]);
		let t41 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `semi_change_header_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i326a22a398cb88ff(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i07c9c1b771c1a842(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<1>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 16];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
					t6 = R([vmvnq_u32(t7[0])]);
				}
				x10 = t6;
				let t12: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z1;
				let t14: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t15: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t14) {
					let t16: R<1>;
					let t17 = bits(&t14);
					if t17.count_ones() <= 2 {
						let mut t18 = [0u32; 16];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = ib6dea6191f6242a9(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib6dea6191f6242a9(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					i64171258a33c2bed(l, lid0, x8, x3, t31[j]);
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

/// `po_search`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3282b94719d6ebb5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: *const u8, x4: R<1>, x5: *const u8) -> R<1> {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let mut x26: u32 = 0;
	let mut x29: u32 = 0;
	let mut x43: u32 = 0;
	let [mut x6, mut x8, mut x13, mut x14, mut x15, mut x19, mut x20, mut x22, mut x24, mut x25, mut x27, mut x28, mut x33, mut x34, mut x35, mut x36, mut x37, mut x39, mut x40, mut x41, mut x42] = [Z1; 21];
	let [mut x10, mut x11, mut x12, mut x16, mut x17, mut x18, mut x30, mut x31, mut x32, mut x38] = [Z2; 10];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	x6 = t0;
	x7 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = iota(x1i);
		let t3 = ix_on(t1, t2);
		let t4 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t3, 64);
		let t5 = splat(x7);
		let t6: R<1> = R([vcltq_u32(t5[0], t4[0])]);
		t1 = R([vandq_u32(t1[0], t6[0])]);
		if !any(&t1) { break; }
		let mut t7 = Z1;
		let t8 = shr64(x2, (x7 as u64) as u32);
		let t9 = splat(1u32);
		let t10: R<1> = R([vandq_u32(t8[0], t9[0])]);
		let t11 = ne64(cat_w(t10, Z1), splat64(0u64));
		let t12: R<1> = R([vbicq_u32(t1[0], t11[0])]);
		let mut t13: R<1> = t11;
		if any(&t12) {
			let t14 = splat(x7);
			let t15 = i8153ac04bbd9cb4d(l, lid0, t12, x0, x1b, x1i, t14);
			let t16: R<1> = R([vmvnq_u32(t15[0])]);
			t13 = R([vbslq_u32(t12[0], t16[0], t13[0])]);
		}
		let t17: R<1> = R([vandq_u32(t1[0], t13[0])]);
		if any(&t17) {
			t7 = R([vorrq_u32(t7[0], t17[0])]);
		}
		let t18: R<1> = R([vbicq_u32(vandq_u32(t1[0], live[0]), t7[0])]);
		if any(&t18) {
			let t19 = splat(12u32);
			let t20: R<1> = R([vceqq_u32(x6[0], t19[0])]);
			let t21: R<1> = R([vandq_u32(t18[0], t20[0])]);
			{
				let t22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t21[0], t22[0], res[0])]);
				live = R([vbicq_u32(live[0], t21[0])]);
			}
			let t23: R<1> = R([vbicq_u32(vandq_u32(t18[0], live[0]), t7[0])]);
			if any(&t23) {
				let t24 = splat(114688u32);
				let t25: R<1> = R([vaddq_u32(x4[0], t24[0])]);
				let t26: R<1> = R([vaddq_u32(t25[0], x6[0])]);
				let t27 = splat((x7 as u8) as u32);
				let t28 = words1(t26);
				stj_u8(t23, t27, |j| (x3 as *mut u8).add(t28[j] as usize * 1));
				let t29 = x6;
				x6 = R([vsubq_u32(x6[0], t23[0])]);
			}
		}
		let t30: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t31 = x7;
		x7 = x7.wrapping_add(1u32);
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	if any(&live) {
		let t32 = splat(2u32);
		let t33: R<1> = R([vcltq_u32(x6[0], t32[0])]);
		let t34: R<1> = R([vandq_u32(live[0], t33[0])]);
		{
			let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t34[0], t35[0], res[0])]);
			live = R([vbicq_u32(live[0], t34[0])]);
		}
		if any(&live) {
			let t36 = splat(1u32);
			x8 = R([vshlq_u32(t36[0], vreinterpretq_s32_u32(vandq_u32(x6[0], vdupq_n_u32(31))))]);
			x9 = 0u32;
			let mut t37 = live;
			loop {
				let t38 = splat(x9);
				let t39: R<1> = R([vcltq_u32(t38[0], x8[0])]);
				t37 = R([vandq_u32(t37[0], t39[0])]);
				if !any(&t37) { break; }
				let t40 = splat(24u32.wrapping_mul(x9));
				let t41: R<1> = R([vaddq_u32(x4[0], t40[0])]);
				let t42 = splat64(18446744073709551615u64);
				let t43 = words1(t41);
				stj_u64(t37, t42, |j| (x3 as *mut u8).add(t43[j] as usize * 1));
				let t44: R<1> = R([vandq_u32(t37[0], live[0])]);
				let t45 = x9;
				x9 = x9.wrapping_add(1u32);
			}
			x10 = x2;
			let t46 = splat64(0u64);
			x11 = t46;
			x12 = splat64(65536u64);
			let t47 = ie0cb473dcc519471(l, lid0, live, x0, x1b, x1i, &mut x10, &mut x11, &mut x12);
			let t48: R<1> = R([vmvnq_u32(t47[0])]);
			let t49: R<1> = R([vandq_u32(live[0], t48[0])]);
			{
				let t50 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t49[0], t50[0], res[0])]);
				live = R([vbicq_u32(live[0], t49[0])]);
			}
			if any(&live) {
				let t51: R<1>;
				let t52 = bits(&live);
				if t52.count_ones() <= 2 {
					let t53 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let t54 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
					let t55 = core::mem::transmute::<R<2>, [u32; 32]>(x10);
					let mut t56 = [0u32; 16];
					let mut t57 = t52;
					while t57 != 0 {
						let j = t57.trailing_zeros() as usize;
						t57 &= t57 - 1;
						let t58 = i9768bd297959f993(l, lid0, splat(u32::MAX), x3, t53[j], t54[j], (t55[16 + j] as u64) << 32 | t55[j] as u64);
						t56[j] = t58;
					}
					t51 = core::mem::transmute::<[u32; 16], R<1>>(t56);
				} else {
					t51 = i1374f4bac2504a9d(l, lid0, live, x3, x4, x6, x10);
				}
				x13 = t51;
				let t59 = splat(24u32);
				let t60: R<1> = R([vmulq_u32(t59[0], x13[0])]);
				let t61: R<1> = R([vaddq_u32(x4[0], t60[0])]);
				let t62 = words1(t61);
				stj_u64(live, x11, |j| (x3 as *mut u8).add(t62[j] as usize * 1));
				let t63: R<1> = R([vmulq_u32(t59[0], x13[0])]);
				let t64: R<1> = R([vaddq_u32(x4[0], t63[0])]);
				let t65 = splat(8u32);
				let t66: R<1> = R([vaddq_u32(t64[0], t65[0])]);
				let t67 = words1(t66);
				stj_u64(live, x12, |j| (x3 as *mut u8).add(t67[j] as usize * 1));
				let t68: R<1> = R([vmulq_u32(t59[0], x13[0])]);
				let t69: R<1> = R([vaddq_u32(x4[0], t68[0])]);
				let t70 = splat(16u32);
				let t71: R<1> = R([vaddq_u32(t69[0], t70[0])]);
				let t72 = words1(t71);
				stj_u64(live, x10, |j| (x3 as *mut u8).add(t72[j] as usize * 1));
				let t73 = splat(98304u32);
				let t74: R<1> = R([vaddq_u32(x4[0], t73[0])]);
				let t75 = splat(4u32);
				let t76: R<1> = R([vmulq_u32(t75[0], x13[0])]);
				let t77: R<1> = R([vaddq_u32(t74[0], t76[0])]);
				let t78 = splat(4294967295u32);
				let t79 = words1(t77);
				stj_u32(live, t78, |j| (x3 as *mut u8).add(t79[j] as usize * 1));
				x14 = R([vbslq_u32(live[0], x13[0], x14[0])]);
				let mut t80 = live;
				loop {
					let t81: R<1> = R([vcltq_u32(x14[0], x8[0])]);
					t80 = R([vandq_u32(t80[0], t81[0])]);
					if !any(&t80) { break; }
					let mut t82 = Z1;
					let t83: R<1> = R([vmulq_u32(t59[0], x14[0])]);
					x15 = R([vaddq_u32(x4[0], t83[0])]);
					let t84 = ix_on(t80, x15);
					x16 = ld_u64(x3 as *const u8, t84, 1);
					let t85 = eq64(x16, splat64(18446744073709551615u64));
					let t86: R<1> = R([vandq_u32(t80[0], t85[0])]);
					if any(&t86) {
						t82 = R([vorrq_u32(t82[0], t86[0])]);
					}
					let t87: R<1> = R([vbicq_u32(vandq_u32(t80[0], live[0]), t82[0])]);
					if any(&t87) {
						let t88: R<1> = R([vaddq_u32(x15[0], t65[0])]);
						let t89 = ix_on(t87, t88);
						x17 = ld_u64(x3 as *const u8, t89, 1);
						let t90: R<1> = R([vaddq_u32(x15[0], t70[0])]);
						let t91 = ix_on(t87, t90);
						x18 = ld_u64(x3 as *const u8, t91, 1);
						x19 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x20 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x21 = 0u32;
						let mut t92 = t87;
						loop {
							let t93 = splat(x21);
							let t94: R<1> = R([vcltq_u32(t93[0], x6[0])]);
							t92 = R([vandq_u32(t92[0], t94[0])]);
							if !any(&t92) { break; }
							let t95 = splat(114688u32);
							let t96: R<1> = R([vaddq_u32(x4[0], t95[0])]);
							let t97 = splat(x21);
							let t98: R<1> = R([vaddq_u32(t96[0], t97[0])]);
							let t99 = ix_on(t92, t98);
							x22 = ld_u8(x3 as *const u8, t99, 1);
							let t100: R<1> = R([vshlq_u32(x14[0], vnegq_s32(vdupq_n_s32((x21 & 31) as i32)))]);
							let t101: R<1> = R([vandq_u32(t100[0], t36[0])]);
							let t102: R<1> = R([vceqq_u32(t101[0], t0[0])]);
							let t103: R<1> = R([x22[0]]);
							let t104 = shrv64(x18, t103);
							let t105: R<1> = R([vandq_u32(t104[0], t36[0])]);
							let t106 = eq64(cat_w(t105, Z1), splat64(0u64));
							let t107: R<1> = R([vandq_u32(t102[0], t106[0])]);
							let t108: R<1> = R([vandq_u32(t92[0], t107[0])]);
							let mut t109: R<1> = t107;
							if any(&t108) {
								let t110 = idd5dfffe5a82259a(l, lid0, t108, x0, x1b, x1i, x22, x18);
								t109 = R([vbslq_u32(t108[0], t110[0], t109[0])]);
							}
							let t111: R<1> = R([vandq_u32(t92[0], t109[0])]);
							let mut t112: R<1> = t109;
							if any(&t111) {
								let t113 = i38edd641fe04a996(l, lid0, t111, x0, x1b, x1i, x22, x18);
								t112 = R([vbslq_u32(t111[0], t113[0], t112[0])]);
							}
							let t114: R<1> = R([vandq_u32(t92[0], t112[0])]);
							{
								let t115 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x19 = R([vbslq_u32(t114[0], t115[0], x19[0])]);
							}
							let t116: R<1> = R([vandq_u32(t92[0], live[0])]);
							let t117 = x21;
							x21 = x21.wrapping_add(1u32);
						}
						x23 = 0u32;
						let mut t118 = t87;
						loop {
							let t119 = splat(x23);
							let t120: R<1> = R([vcltq_u32(t119[0], x6[0])]);
							t118 = R([vandq_u32(t118[0], t120[0])]);
							if !any(&t118) { break; }
							let mut t121 = Z1;
							let t122 = splat(114688u32);
							let t123: R<1> = R([vaddq_u32(x4[0], t122[0])]);
							let t124 = splat(x23);
							let t125: R<1> = R([vaddq_u32(t123[0], t124[0])]);
							let t126 = ix_on(t118, t125);
							x24 = ld_u8(x3 as *const u8, t126, 1);
							let t127: R<1> = R([vshlq_u32(x14[0], vnegq_s32(vdupq_n_s32((x23 & 31) as i32)))]);
							let t128: R<1> = R([vandq_u32(t127[0], t36[0])]);
							let t129: R<1> = R([vcneq_u32(t128[0], t0[0])]);
							let t130: R<1> = R([x24[0]]);
							let t131 = shrv64(x18, t130);
							let t132: R<1> = R([vandq_u32(t131[0], t36[0])]);
							let t133 = ne64(cat_w(t132, Z1), splat64(0u64));
							let t134: R<1> = R([vorrq_u32(t129[0], t133[0])]);
							let t135: R<1> = R([vbicq_u32(t118[0], t134[0])]);
							let mut t136: R<1> = t134;
							if any(&t135) {
								let t137 = idd5dfffe5a82259a(l, lid0, t135, x0, x1b, x1i, x24, x18);
								let t138: R<1> = R([vmvnq_u32(t137[0])]);
								t136 = R([vbslq_u32(t135[0], t138[0], t136[0])]);
							}
							let t139: R<1> = R([vandq_u32(t118[0], t136[0])]);
							if any(&t139) {
								t121 = R([vorrq_u32(t121[0], t139[0])]);
							}
							let t140: R<1> = R([vbicq_u32(vandq_u32(t118[0], live[0]), t121[0])]);
							if any(&t140) {
								let t141: R<1> = R([vandq_u32(t140[0], x19[0])]);
								let mut t142: R<1> = x19;
								if any(&t141) {
									let t143 = i38edd641fe04a996(l, lid0, t141, x0, x1b, x1i, x24, x18);
									let t144: R<1> = R([vmvnq_u32(t143[0])]);
									t142 = R([vbslq_u32(t141[0], t144[0], t142[0])]);
								}
								let t145: R<1> = R([vandq_u32(t140[0], t142[0])]);
								if any(&t145) {
									t121 = R([vorrq_u32(t121[0], t145[0])]);
								}
								let t146: R<1> = R([vbicq_u32(vandq_u32(t140[0], live[0]), t121[0])]);
								if any(&t146) {
									let t147 = i5adaf564920fc3a5(l, lid0, t146, x0, x1b, x1i, x24, x18, &mut x25);
									let t148: R<1> = R([vcneq_u32(t147[0], t0[0])]);
									let t149: R<1> = R([vandq_u32(t146[0], t148[0])]);
									{
										let t150 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
										x20 = R([vbslq_u32(t149[0], t150[0], x20[0])]);
									}
								}
							}
							let t151: R<1> = R([vandq_u32(t118[0], live[0])]);
							let t152 = x23;
							x23 = x23.wrapping_add(1u32);
						}
						x26 = 0u32;
						let mut t153 = t87;
						loop {
							let t154 = splat(x26);
							let t155: R<1> = R([vcltq_u32(t154[0], x6[0])]);
							t153 = R([vandq_u32(t153[0], t155[0])]);
							if !any(&t153) { break; }
							let mut t156 = Z1;
							let t157 = splat(114688u32);
							let t158: R<1> = R([vaddq_u32(x4[0], t157[0])]);
							let t159 = splat(x26);
							let t160: R<1> = R([vaddq_u32(t158[0], t159[0])]);
							let t161 = ix_on(t153, t160);
							x27 = ld_u8(x3 as *const u8, t161, 1);
							let t162: R<1> = R([vshlq_u32(x14[0], vnegq_s32(vdupq_n_s32((x26 & 31) as i32)))]);
							let t163: R<1> = R([vandq_u32(t162[0], t36[0])]);
							let t164: R<1> = R([vcneq_u32(t163[0], t0[0])]);
							let t165: R<1> = R([x27[0]]);
							let t166 = shrv64(x18, t165);
							let t167: R<1> = R([vandq_u32(t166[0], t36[0])]);
							let t168 = ne64(cat_w(t167, Z1), splat64(0u64));
							let t169: R<1> = R([vorrq_u32(t164[0], t168[0])]);
							let t170: R<1> = R([vbicq_u32(t153[0], t169[0])]);
							let mut t171: R<1> = t169;
							if any(&t170) {
								let t172 = idd5dfffe5a82259a(l, lid0, t170, x0, x1b, x1i, x27, x18);
								let t173: R<1> = R([vmvnq_u32(t172[0])]);
								t171 = R([vbslq_u32(t170[0], t173[0], t171[0])]);
							}
							let t174: R<1> = R([vandq_u32(t153[0], t171[0])]);
							if any(&t174) {
								t156 = R([vorrq_u32(t156[0], t174[0])]);
							}
							let t175: R<1> = R([vbicq_u32(vandq_u32(t153[0], live[0]), t156[0])]);
							if any(&t175) {
								let t176: R<1> = R([vandq_u32(t175[0], x19[0])]);
								let mut t177: R<1> = x19;
								if any(&t176) {
									let t178 = i38edd641fe04a996(l, lid0, t176, x0, x1b, x1i, x27, x18);
									let t179: R<1> = R([vmvnq_u32(t178[0])]);
									t177 = R([vbslq_u32(t176[0], t179[0], t177[0])]);
								}
								let t180: R<1> = R([vandq_u32(t175[0], t177[0])]);
								if any(&t180) {
									t156 = R([vorrq_u32(t156[0], t180[0])]);
								}
								let t181: R<1> = R([vbicq_u32(vandq_u32(t175[0], live[0]), t156[0])]);
								if any(&t181) {
									let t182: R<1> = R([vandq_u32(t181[0], x20[0])]);
									let mut t183: R<1> = x20;
									if any(&t182) {
										let t184 = i5adaf564920fc3a5(l, lid0, t182, x0, x1b, x1i, x27, x18, &mut x28);
										let t185: R<1> = R([vceqq_u32(t184[0], t0[0])]);
										t183 = R([vbslq_u32(t182[0], t185[0], t183[0])]);
									}
									let t186: R<1> = R([vandq_u32(t181[0], t183[0])]);
									if any(&t186) {
										t156 = R([vorrq_u32(t156[0], t186[0])]);
									}
									let t187: R<1> = R([vbicq_u32(vandq_u32(t181[0], live[0]), t156[0])]);
									if any(&t187) {
										let t188 = i4ef5842a9418f69d(l, lid0, t187, x0, x1b, x1i, x27, x18);
										let t189 = iota(0u32);
										let t190 = ix_on(t187, t189);
										let t191 = ld_u32((t188.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t190, 48);
										let t192: R<1> = R([vceqq_u32(t191[0], t0[0])]);
										let t193: R<1> = R([vandq_u32(t187[0], t192[0])]);
										{
											let t194 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											res = R([vbslq_u32(t193[0], t194[0], res[0])]);
											live = R([vbicq_u32(live[0], t193[0])]);
										}
										let t195: R<1> = R([vbicq_u32(vandq_u32(t187[0], live[0]), t156[0])]);
										if any(&t195) {
											let t196: R<2>;
											let t197 = bits(&t195);
											if t197.count_ones() <= 2 {
												let t198 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
												let t199 = core::mem::transmute::<R<2>, [u32; 32]>(x17);
												let mut t200 = [0u32; 32];
												let mut t201 = t197;
												while t201 != 0 {
													let j = t201.trailing_zeros() as usize;
													t201 &= t201 - 1;
													let t202: *const u8 = ((t188.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
													let t203 = if970ca69a8884664(l, lid0, splat(u32::MAX), t202, (t198[16 + j] as u64) << 32 | t198[j] as u64, (t199[16 + j] as u64) << 32 | t199[j] as u64);
													let t204: u64 = t203;
													t200[j] = t204 as u32;
													t200[16 + j] = (t204 >> 32) as u32;
												}
												t196 = core::mem::transmute::<[u32; 32], R<2>>(t200);
											} else {
												t196 = ib96c0cc276989e1c(l, lid0, t195, t188.as_ptr() as *const u8, 0u32, x16, x17);
											}
											x30 = t196;
											let t205 = ix_on(t195, t189);
											let t206 = ld_u64((t188.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t205, 48);
											let t207: R<2>;
											let t208 = bits(&t195);
											if t208.count_ones() <= 2 {
												let t209 = core::mem::transmute::<R<2>, [u32; 32]>(x17);
												let t210 = core::mem::transmute::<R<2>, [u32; 32]>(t206);
												let mut t211 = [0u32; 32];
												let mut t212 = t208;
												while t212 != 0 {
													let j = t212.trailing_zeros() as usize;
													t212 &= t212 - 1;
													let t213 = ib808d7228f9513aa(l, lid0, splat(u32::MAX), (t209[16 + j] as u64) << 32 | t209[j] as u64, (t210[16 + j] as u64) << 32 | t210[j] as u64);
													let t214: u64 = t213;
													t211[j] = t214 as u32;
													t211[16 + j] = (t214 >> 32) as u32;
												}
												t207 = core::mem::transmute::<[u32; 32], R<2>>(t211);
											} else {
												t207 = ia210ed33ad3fda8d(l, lid0, t195, x17, t206);
											}
											x31 = t207;
											let t215: R<1> = R([x27[0]]);
											let t216 = shlv64(splat64(1u64), t215);
											x32 = x18 | t216;
											let t217 = ie0cb473dcc519471(l, lid0, t195, x0, x1b, x1i, &mut x32, &mut x30, &mut x31);
											let t218: R<1> = R([vmvnq_u32(t217[0])]);
											let t219: R<1> = R([vandq_u32(t195[0], t218[0])]);
											{
												let t220 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
												res = R([vbslq_u32(t219[0], t220[0], res[0])]);
												live = R([vbicq_u32(live[0], t219[0])]);
											}
											let t221: R<1> = R([vbicq_u32(vandq_u32(t195[0], live[0]), t156[0])]);
											if any(&t221) {
												let t222: R<1>;
												let t223 = bits(&t221);
												if t223.count_ones() <= 2 {
													let t224 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
													let t225 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
													let t226 = core::mem::transmute::<R<2>, [u32; 32]>(x32);
													let mut t227 = [0u32; 16];
													let mut t228 = t223;
													while t228 != 0 {
														let j = t228.trailing_zeros() as usize;
														t228 &= t228 - 1;
														let t229 = i9768bd297959f993(l, lid0, splat(u32::MAX), x3, t224[j], t225[j], (t226[16 + j] as u64) << 32 | t226[j] as u64);
														t227[j] = t229;
													}
													t222 = core::mem::transmute::<[u32; 16], R<1>>(t227);
												} else {
													t222 = i1374f4bac2504a9d(l, lid0, t221, x3, x4, x6, x32);
												}
												x33 = t222;
												let t230: R<1> = R([vmulq_u32(t59[0], x33[0])]);
												x34 = R([vaddq_u32(x4[0], t230[0])]);
												let t231 = ix_on(t221, x34);
												let t232 = ld_u64(x3 as *const u8, t231, 1);
												let t233 = lt64(x30, t232);
												let t234: R<1> = R([vandq_u32(t221[0], t233[0])]);
												{
													let t235 = words1(x34);
													stj_u64(t234, x30, |j| (x3 as *mut u8).add(t235[j] as usize * 1));
													let t236: R<1> = R([vaddq_u32(x34[0], t65[0])]);
													let t237 = words1(t236);
													stj_u64(t234, x31, |j| (x3 as *mut u8).add(t237[j] as usize * 1));
													let t238: R<1> = R([vaddq_u32(x34[0], t70[0])]);
													let t239 = words1(t238);
													stj_u64(t234, x32, |j| (x3 as *mut u8).add(t239[j] as usize * 1));
													let t240 = splat(x26.wrapping_shl(16u32 as u32));
													let t241: R<1> = R([vorrq_u32(x14[0], t240[0])]);
													let t242: R<1> = R([vaddq_u32(x4[0], t73[0])]);
													let t243: R<1> = R([vmulq_u32(t75[0], x33[0])]);
													let t244: R<1> = R([vaddq_u32(t242[0], t243[0])]);
													let t245 = words1(t244);
													stj_u32(t234, t241, |j| (x3 as *mut u8).add(t245[j] as usize * 1));
												}
											}
										}
									}
								}
							}
							let t246: R<1> = R([vandq_u32(t153[0], live[0])]);
							let t247 = x26;
							x26 = x26.wrapping_add(1u32);
							t153 = R([vandq_u32(t153[0], live[0])]);
						}
					}
					let t248: R<1> = R([vandq_u32(t80[0], live[0])]);
					let t249 = x14;
					x14 = R([vsubq_u32(x14[0], t248[0])]);
					t80 = R([vandq_u32(t80[0], live[0])]);
				}
				if any(&live) {
					x35 = R([vsubq_u32(x8[0], t36[0])]);
					let t250: R<1> = R([vmulq_u32(t59[0], x35[0])]);
					let t251: R<1> = R([vaddq_u32(x4[0], t250[0])]);
					let t252 = ix_on(live, t251);
					let t253 = ld_u64(x3 as *const u8, t252, 1);
					let t254 = eq64(t253, splat64(18446744073709551615u64));
					let t255: R<1> = R([vandq_u32(live[0], t254[0])]);
					{
						let t256 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t255[0], t256[0], res[0])]);
						live = R([vbicq_u32(live[0], t255[0])]);
					}
					if any(&live) {
						x36 = R([vbslq_u32(live[0], t0[0], x36[0])]);
						x37 = R([vbslq_u32(live[0], x35[0], x37[0])]);
						let mut t257 = live;
						loop {
							let t258 = bits(&t257);
							if t258.count_ones() <= 2 {
								let mut t259 = t258;
								while t259 != 0 {
									let j = t259.trailing_zeros() as usize;
									t259 &= t259 - 1;
									let t260 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let mut x4_j: u32 = t260[j];
									let t261 = core::mem::transmute::<R<1>, [u32; 16]>(x36);
									let mut x36_j: u32 = t261[j];
									let t262 = core::mem::transmute::<R<1>, [u32; 16]>(x37);
									let mut x37_j: u32 = t262[j];
									loop {
										if !((x3.wrapping_add((x4_j.wrapping_add(98304u32).wrapping_add(4u32.wrapping_mul(x37_j)) as u64) as usize) as *const u32).read_unaligned() != 4294967295u32) { break; }
										let t263 = x36_j;
										x36_j = x36_j.wrapping_add(1u32);
										x37_j = (x3.wrapping_add((x4_j.wrapping_add(98304u32).wrapping_add(4u32.wrapping_mul(x37_j)) as u64) as usize) as *const u32).read_unaligned() & 65535u32;
									}
									let mut t264 = words1(x36);
									t264[j] = x36_j as u32;
									x36 = regs1(t264);
									let mut t265 = words1(x37);
									t265[j] = x37_j as u32;
									x37 = regs1(t265);
								}
								break;
							}
							let t266: R<1> = R([vaddq_u32(x4[0], t73[0])]);
							let t267: R<1> = R([vmulq_u32(t75[0], x37[0])]);
							let t268: R<1> = R([vaddq_u32(t266[0], t267[0])]);
							let t269 = ix_on(t257, t268);
							let t270 = ld_u32(x3 as *const u8, t269, 1);
							let t271: R<1> = R([vcneq_u32(t270[0], t78[0])]);
							t257 = R([vandq_u32(t257[0], t271[0])]);
							if !any(&t257) { break; }
							let t272 = x36;
							x36 = R([vsubq_u32(x36[0], t257[0])]);
							let t273: R<1> = R([vandq_u32(t257[0], live[0])]);
							if any(&t273) {
								let t274: R<1> = R([vaddq_u32(x4[0], t73[0])]);
								let t275: R<1> = R([vmulq_u32(t75[0], x37[0])]);
								let t276: R<1> = R([vaddq_u32(t274[0], t275[0])]);
								let t277 = ix_on(t273, t276);
								let t278 = ld_u32(x3 as *const u8, t277, 1);
								let t279 = splat(65535u32);
								x37 = R([vandq_u32(t278[0], t279[0])]);
							}
						}
						x38 = R(core::array::from_fn(|r| vbslq_u32(live[0], t46[r], x38[r])));
						x39 = R([vbslq_u32(live[0], x36[0], x39[0])]);
						x40 = R([vbslq_u32(live[0], x35[0], x40[0])]);
						let mut t280 = live;
						loop {
							let t281: R<1> = R([vaddq_u32(x4[0], t73[0])]);
							let t282: R<1> = R([vmulq_u32(t75[0], x40[0])]);
							let t283: R<1> = R([vaddq_u32(t281[0], t282[0])]);
							let t284 = ix_on(t280, t283);
							let t285 = ld_u32(x3 as *const u8, t284, 1);
							let t286: R<1> = R([vcneq_u32(t285[0], t78[0])]);
							t280 = R([vandq_u32(t280[0], t286[0])]);
							if !any(&t280) { break; }
							let t287 = splat(114688u32);
							let t288: R<1> = R([vaddq_u32(x4[0], t287[0])]);
							let t289: R<1> = R([vaddq_u32(x4[0], t73[0])]);
							let t290: R<1> = R([vmulq_u32(t75[0], x40[0])]);
							let t291: R<1> = R([vaddq_u32(t289[0], t290[0])]);
							let t292 = ix_on(t280, t291);
							let t293 = ld_u32(x3 as *const u8, t292, 1);
							let t294: R<1> = R([vshlq_u32(t293[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
							let t295: R<1> = R([vaddq_u32(t288[0], t294[0])]);
							let t296 = ix_on(t280, t295);
							x41 = ld_u8(x3 as *const u8, t296, 1);
							let t297: R<1> = R([vsubq_u32(x39[0], t36[0])]);
							let t298 = x39;
							x39 = t297;
							let t299: R<1> = R([vandq_u32(x41[0], vdupq_n_u32(255))]);
							let t300 = iota(x1i);
							let t301 = ix_on(t280, t300);
							let t302 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t301, 64);
							let t303: R<1> = R([vaddq_u32(t302[0], t59[0])]);
							let t304: R<1> = R([vaddq_u32(t303[0], x39[0])]);
							let t305 = words1(t304);
							stj_u8(t280, t299, |j| (x5 as *mut u8).add(t305[j] as usize * 1));
							let t306: R<1> = R([x41[0]]);
							let t307 = shlv64(splat64(1u64), t306);
							let t308 = x38 | t307;
							x38 = R(core::array::from_fn(|r| vbslq_u32(t280[0], t308[r], x38[r])));
							let t309: R<1> = R([vandq_u32(t280[0], live[0])]);
							if any(&t309) {
								let t310: R<1> = R([vaddq_u32(x4[0], t73[0])]);
								let t311: R<1> = R([vmulq_u32(t75[0], x40[0])]);
								let t312: R<1> = R([vaddq_u32(t310[0], t311[0])]);
								let t313 = ix_on(t309, t312);
								let t314 = ld_u32(x3 as *const u8, t313, 1);
								let t315 = splat(65535u32);
								x40 = R([vandq_u32(t314[0], t315[0])]);
							}
						}
						x42 = R([vbslq_u32(live[0], x36[0], x42[0])]);
						x43 = 0u32;
						loop {
							if !(x43 < 64u32) { break; }
							let t316 = shr64(x38, (x43 as u64) as u32);
							let t317: R<1> = R([vandq_u32(t316[0], t36[0])]);
							let t318 = eq64(cat_w(t317, Z1), splat64(0u64));
							let t319: R<1> = R([vandq_u32(live[0], t318[0])]);
							if any(&t319) {
								let t320 = iota(x1i);
								let t321 = ix_on(t319, t320);
								let t322 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t321, 64);
								let t323: R<1> = R([vaddq_u32(t322[0], t59[0])]);
								let t324: R<1> = R([vaddq_u32(t323[0], x42[0])]);
								let t325 = splat((x43 as u8) as u32);
								let t326 = words1(t324);
								stj_u8(t319, t325, |j| (x5 as *mut u8).add(t326[j] as usize * 1));
								let t327 = x42;
								x42 = R([vsubq_u32(x42[0], t319[0])]);
							}
							let t328 = x43;
							x43 = x43.wrapping_add(1u32);
						}
						let t329 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(live[0], t329[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `wave_semi_count_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i32a412e47c58f2c2(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i07c9c1b771c1a842(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<1>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 16];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
					t6 = R([vmvnq_u32(t7[0])]);
				}
				x10 = t6;
				let t12: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z1;
				let t14: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t15: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t14) {
					let t16: R<1>;
					let t17 = bits(&t14);
					if t17.count_ones() <= 2 {
						let mut t18 = [0u32; 16];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = i37110869e29a0a31(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i37110869e29a0a31(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					i64171258a33c2bed(l, lid0, x8, x3, t31[j]);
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

/// `rr_sym_value`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i32bf6400d51ced76(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i1a98d90487dd19e9(l, lid0, live, x0, x1);
	res = ((x0.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(t0.wrapping_add(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `text_unicode`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i32c28d94a42cd4c6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>) -> R<1> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = lda_u32(x1, live);
	let t0 = x0 + splat64(12u64);
	let t1 = lda_u32(t0, live);
	let t2: R<1> = R([vcltq_u32(x2[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5 = lda_u64(x0, t3);
		let t6: R<1> = R([x2[0]]);
		let t7 = t5 + cat_w(t6, Z1);
		let t8 = lda_u8(t7, t3);
		let t9 = splat(123i32 as u32);
		let t10: R<1> = R([vceqq_u32(t8[0], t9[0])]);
		t4 = R([vbslq_u32(t3[0], t10[0], t4[0])]);
	}
	let t11: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t11) {
		let t12 = splat(1u32);
		let t13: R<1> = R([vaddq_u32(x2[0], t12[0])]);
		x3 = R([vbslq_u32(t11[0], t13[0], x3[0])]);
		x4 = R([vbslq_u32(t11[0], x3[0], x4[0])]);
		let mut t14 = t11;
		loop {
			let t15 = bits(&t14);
			if t15.count_ones() <= 2 {
				let mut t16 = t15;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					let t17 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
					let t18 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut x4_j: u32 = t18[j];
					loop {
						let mut t19: bool = x4_j < ((((t17[16 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8).wrapping_add(12usize) as *const u32).read_unaligned();
						if t19 {
							t19 = ((((((t17[16 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t19 { break; }
						let t20 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t21 = words1(x4);
					t21[j] = x4_j as u32;
					x4 = regs1(t21);
				}
				break;
			}
			let t22 = x0 + splat64(12u64);
			let t23 = lda_u32(t22, t14);
			let t24: R<1> = R([vcltq_u32(x4[0], t23[0])]);
			let t25: R<1> = R([vandq_u32(t14[0], t24[0])]);
			let mut t26: R<1> = t24;
			if any(&t25) {
				let t27 = lda_u64(x0, t25);
				let t28: R<1> = R([x4[0]]);
				let t29 = t27 + cat_w(t28, Z1);
				let t30 = lda_u8(t29, t25);
				let t31 = splat(125i32 as u32);
				let t32: R<1> = R([vcneq_u32(t30[0], t31[0])]);
				t26 = R([vbslq_u32(t25[0], t32[0], t26[0])]);
			}
			t14 = R([vandq_u32(t14[0], t26[0])]);
			if !any(&t14) { break; }
			let t33: R<1> = R([vandq_u32(t14[0], live[0])]);
			let t34 = x4;
			x4 = R([vsubq_u32(x4[0], t33[0])]);
		}
		let t35 = x0 + splat64(12u64);
		let t36 = lda_u32(t35, t11);
		let t37: R<1> = R([vcltq_u32(x4[0], t36[0])]);
		let mut t38 = Z1;
		let t39: R<1> = R([vandq_u32(t11[0], t37[0])]);
		let t40: R<1> = R([vbicq_u32(t11[0], t37[0])]);
		{
			let t41: R<1> = R([vaddq_u32(x4[0], t12[0])]);
			t38 = R([vbslq_u32(t39[0], t41[0], t38[0])]);
		}
		{
			t38 = R([vbslq_u32(t40[0], x4[0], t38[0])]);
		}
		x5 = R([vbslq_u32(t11[0], t38[0], x5[0])]);
	}
	let t42: R<1> = R([vbicq_u32(live[0], t4[0])]);
	if any(&t42) {
		x3 = R([vbslq_u32(t42[0], x2[0], x3[0])]);
		let t43 = addrs_w(x0, t42);
		let t44 = ldj_u64(|j| (t43[j] as *const u8) as *const u8);
		let t45 = x0 + splat64(12u64);
		let t46: [usize; 16] = core::array::from_fn(|j| t43[j].wrapping_add(12u64 as u64 as usize));
		let t47 = ldj_u32(|j| (t46[j] as *const u8) as *const u8);
		let t48: R<1>;
		let t49 = bits(&t42);
		if t49.count_ones() <= 2 {
			let t50 = core::mem::transmute::<R<2>, [u32; 32]>(t44);
			let t51 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let t52 = core::mem::transmute::<R<1>, [u32; 16]>(t47);
			let mut t53 = [0u32; 16];
			let mut t54 = t49;
			while t54 != 0 {
				let j = t54.trailing_zeros() as usize;
				t54 &= t54 - 1;
				let t55 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), ((t50[16 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8, t51[j], t52[j], 4u32);
				t53[j] = t55;
			}
			t48 = core::mem::transmute::<[u32; 16], R<1>>(t53);
		} else {
			t48 = i10dfb54ebaf6a1b2(l, lid0, t42, t44, x2, t47, 4u32);
		}
		x5 = R([vbslq_u32(t42[0], t48[0], x5[0])]);
		x4 = R([vbslq_u32(t42[0], t48[0], x4[0])]);
		let t56 = splat(4294967295u32);
		let t57: R<1> = R([vceqq_u32(x4[0], t56[0])]);
		let t58: R<1> = R([vandq_u32(t42[0], t57[0])]);
		{
			res = R([vbslq_u32(t58[0], t56[0], res[0])]);
			live = R([vbicq_u32(live[0], t58[0])]);
		}
	}
	if any(&live) {
		let t59 = addrs_w(x0, live);
		let t60 = ldj_u64(|j| (t59[j] as *const u8) as *const u8);
		let t61: R<1>;
		let t62 = bits(&live);
		if t62.count_ones() <= 2 {
			let t63 = core::mem::transmute::<R<2>, [u32; 32]>(t60);
			let t64 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let t65 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t66 = [0u32; 16];
			let mut t67 = t62;
			while t67 != 0 {
				let j = t67.trailing_zeros() as usize;
				t67 &= t67 - 1;
				let t68 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t63[16 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], t65[j]);
				t66[j] = t68;
			}
			t61 = core::mem::transmute::<[u32; 16], R<1>>(t66);
		} else {
			t61 = ibf118471dbc77c47(l, lid0, live, t60, x3, x4);
		}
		x6 = t61;
		sta_u32(x1, live, x5);
		let t69 = splat(4294967295u32);
		let t70: R<1> = R([vceqq_u32(x6[0], t69[0])]);
		let t71: R<1> = R([vandq_u32(live[0], t70[0])]);
		{
			res = R([vbslq_u32(t71[0], t69[0], res[0])]);
			live = R([vbicq_u32(live[0], t71[0])]);
		}
		if any(&live) {
			let t72 = splat(55296u32);
			let t73: R<1> = R([vcgeq_u32(x6[0], t72[0])]);
			let t74 = splat(56320u32);
			let t75: R<1> = R([vcltq_u32(x6[0], t74[0])]);
			let t76: R<1> = R([vandq_u32(t73[0], t75[0])]);
			let t77: R<1> = R([vandq_u32(live[0], t76[0])]);
			let mut t78: R<1> = t76;
			if any(&t77) {
				let t79 = splat(1u32);
				let t80: R<1> = R([vaddq_u32(x5[0], t79[0])]);
				let t81 = x0 + splat64(12u64);
				let t82: [usize; 16] = core::array::from_fn(|j| t59[j].wrapping_add(12u64 as u64 as usize));
				let t83 = ldj_u32(|j| (t82[j] as *const u8) as *const u8);
				let t84: R<1> = R([vcltq_u32(t80[0], t83[0])]);
				t78 = R([vbslq_u32(t77[0], t84[0], t78[0])]);
			}
			let t85: R<1> = R([vandq_u32(live[0], t78[0])]);
			let mut t86: R<1> = t78;
			if any(&t85) {
				let t87 = ldj_u64(|j| (t59[j] as *const u8) as *const u8);
				let t88: R<1> = R([x5[0]]);
				let t89 = t87 + cat_w(t88, Z1);
				let t90 = lda_u8(t89, t85);
				let t91 = splat(92i32 as u32);
				let t92: R<1> = R([vceqq_u32(t90[0], t91[0])]);
				t86 = R([vbslq_u32(t85[0], t92[0], t86[0])]);
			}
			let t93: R<1> = R([vandq_u32(live[0], t86[0])]);
			let mut t94: R<1> = t86;
			if any(&t93) {
				let t95 = ldj_u64(|j| (t59[j] as *const u8) as *const u8);
				let t96 = splat(1u32);
				let t97: R<1> = R([vaddq_u32(x5[0], t96[0])]);
				let t98: R<1> = R([t97[0]]);
				let t99 = t95 + cat_w(t98, Z1);
				let t100 = lda_u8(t99, t93);
				let t101 = splat(117i32 as u32);
				let t102: R<1> = R([vceqq_u32(t100[0], t101[0])]);
				t94 = R([vbslq_u32(t93[0], t102[0], t94[0])]);
			}
			let t103: R<1> = R([vandq_u32(live[0], t94[0])]);
			if any(&t103) {
				let t104 = ldj_u64(|j| (t59[j] as *const u8) as *const u8);
				let t105 = splat(2u32);
				let t106: R<1> = R([vaddq_u32(x5[0], t105[0])]);
				let t107 = x0 + splat64(12u64);
				let t108: [usize; 16] = core::array::from_fn(|j| t59[j].wrapping_add(12u64 as u64 as usize));
				let t109 = ldj_u32(|j| (t108[j] as *const u8) as *const u8);
				let t110: R<1>;
				let t111 = bits(&t103);
				if t111.count_ones() <= 2 {
					let t112 = core::mem::transmute::<R<2>, [u32; 32]>(t104);
					let t113 = core::mem::transmute::<R<1>, [u32; 16]>(t106);
					let t114 = core::mem::transmute::<R<1>, [u32; 16]>(t109);
					let mut t115 = [0u32; 16];
					let mut t116 = t111;
					while t116 != 0 {
						let j = t116.trailing_zeros() as usize;
						t116 &= t116 - 1;
						let t117 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), ((t112[16 + j] as u64) << 32 | t112[j] as u64) as usize as *const u8, t113[j], t114[j], 4u32);
						t115[j] = t117;
					}
					t110 = core::mem::transmute::<[u32; 16], R<1>>(t115);
				} else {
					t110 = i10dfb54ebaf6a1b2(l, lid0, t103, t104, t106, t109, 4u32);
				}
				x7 = t110;
				let t118: R<1> = R([vceqq_u32(x7[0], t69[0])]);
				let mut t119 = Z1;
				let t120: R<1> = R([vandq_u32(t103[0], t118[0])]);
				let t121: R<1> = R([vbicq_u32(t103[0], t118[0])]);
				{
					t119 = R([vbslq_u32(t120[0], t69[0], t119[0])]);
				}
				if any(&t121) {
					let t122 = ldj_u64(|j| (t59[j] as *const u8) as *const u8);
					let t123: R<1> = R([vaddq_u32(x5[0], t105[0])]);
					let t124: R<1>;
					let t125 = bits(&t121);
					if t125.count_ones() <= 2 {
						let t126 = core::mem::transmute::<R<2>, [u32; 32]>(t122);
						let t127 = core::mem::transmute::<R<1>, [u32; 16]>(t123);
						let t128 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
						let mut t129 = [0u32; 16];
						let mut t130 = t125;
						while t130 != 0 {
							let j = t130.trailing_zeros() as usize;
							t130 &= t130 - 1;
							let t131 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t126[16 + j] as u64) << 32 | t126[j] as u64) as usize as *const u8, t127[j], t128[j]);
							t129[j] = t131;
						}
						t124 = core::mem::transmute::<[u32; 16], R<1>>(t129);
					} else {
						t124 = ibf118471dbc77c47(l, lid0, t121, t122, t123, x7);
					}
					t119 = R([vbslq_u32(t121[0], t124[0], t119[0])]);
				}
				x8 = t119;
				let t132: R<1> = R([vcgeq_u32(x8[0], t74[0])]);
				let t133 = splat(57344u32);
				let t134: R<1> = R([vcltq_u32(x8[0], t133[0])]);
				let t135: R<1> = R([vandq_u32(t132[0], t134[0])]);
				let t136: R<1> = R([vandq_u32(t103[0], t135[0])]);
				if any(&t136) {
					sta_u32(x1, t136, x7);
					let t137: R<1> = R([vsubq_u32(x6[0], t72[0])]);
					let t138: R<1> = R([vshlq_u32(t137[0], vdupq_n_s32((10u32 & 31) as i32))]);
					let t139 = splat(65536u32);
					let t140: R<1> = R([vaddq_u32(t139[0], t138[0])]);
					let t141: R<1> = R([vsubq_u32(x8[0], t74[0])]);
					let t142: R<1> = R([vaddq_u32(t140[0], t141[0])]);
					res = R([vbslq_u32(t136[0], t142[0], res[0])]);
					live = R([vbicq_u32(live[0], t136[0])]);
				}
			}
			if any(&live) {
				let t143: R<1>;
				let t144 = bits(&live);
				if t144.count_ones() <= 2 {
					let t145 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
					let mut t146 = [0u32; 16];
					let mut t147 = t144;
					while t147 != 0 {
						let j = t147.trailing_zeros() as usize;
						t147 &= t147 - 1;
						let t148 = i79dee5d0bcb56b80(l, lid0, splat(u32::MAX), t145[j]);
						t146[j] = if t148 { u32::MAX } else { 0 };
					}
					t143 = core::mem::transmute::<[u32; 16], R<1>>(t146);
				} else {
					t143 = i917c19a67cad7346(l, lid0, live, x6);
				}
				let mut t149 = Z1;
				let t150: R<1> = R([vandq_u32(live[0], t143[0])]);
				let t151: R<1> = R([vbicq_u32(live[0], t143[0])]);
				{
					t149 = R([vbslq_u32(t150[0], x6[0], t149[0])]);
				}
				{
					t149 = R([vbslq_u32(t151[0], t69[0], t149[0])]);
				}
				res = R([vbslq_u32(live[0], t149[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `sk_label_slot`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i337f88015d92e9ce(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> R<1> {
	let mut x2: u32 = 0;
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = ((x0.wrapping_add(48usize) as *const u64).read_unaligned() as u32).wrapping_sub(1u32);
	let t0 = i2359ab7ea0ed9f54(l, lid0, live, x1);
	let t1: R<1> = R([t0[0]]);
	let t2 = splat(x2);
	x3 = R([vandq_u32(t1[0], t2[0])]);
	let mut t3 = live;
	loop {
		let t4 = bits(&t3);
		if t4.count_ones() <= 2 {
			let mut t5 = t4;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
				let mut x1_j: i64 = ((t6[16 + j] as u64) << 32 | t6[j] as u64) as i64;
				let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut x3_j: u32 = t7[j];
				loop {
					let mut t8: bool = (x0.wrapping_add(18768usize).wrapping_add((x3_j as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
					if t8 {
						t8 = (x0.wrapping_add(18768usize).wrapping_add((x3_j as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != x1_j;
					}
					if !t8 { break; }
					x3_j = x3_j.wrapping_add(1u32) & x2;
				}
				let mut t9 = words1(x3);
				t9[j] = x3_j as u32;
				x3 = regs1(t9);
			}
			break;
		}
		let t10 = ix_on(t3, x3);
		let t11 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t10, 16);
		let t12 = ne64(t11, splat64((-1i64) as u64));
		let t13: R<1> = R([vandq_u32(t3[0], t12[0])]);
		let mut t14: R<1> = t12;
		if any(&t13) {
			let t15 = ix_on(t13, x3);
			let t16 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t15, 16);
			let t17 = ne64(t16, x1);
			t14 = R([vbslq_u32(t13[0], t17[0], t14[0])]);
		}
		t3 = R([vandq_u32(t3[0], t14[0])]);
		if !any(&t3) { break; }
		let t18 = splat(1u32);
		let t19: R<1> = R([vaddq_u32(x3[0], t18[0])]);
		let t20 = splat(x2);
		let t21: R<1> = R([vandq_u32(t19[0], t20[0])]);
		x3 = R([vbslq_u32(t3[0], t21[0], x3[0])]);
	}
	res = x3;
	return res;
}

/// `rel_end`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33913ec16f0e851f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = ie713fe6cb41d6eb5(l, lid0, live, x0);
	let t1 = i59cdcb0c9f4abee9(l, lid0, live, x0, 0u32);
	res = t0.wrapping_add(t1);
	return res;
}

/// `ch_name`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33c18fc931fb820f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((320u32.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned() as i64;
	return res;
}

/// `reach`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33e515bd44c9eac0(l: &Launch, lid0: u32, k: R<1>, arg5: *const u8, x1: u32, x2: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ge64(splat64((arg5.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64), x2);
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t1[0], t2[0], res[0])]);
		live = R([vbicq_u32(live[0], t1[0])]);
	}
	if any(&live) {
		let t3 = lt64(splat64(4294967295u64), x2);
		let mut t4 = Z1;
		let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
		let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
		{
			let t7 = splat(4294967295u32);
			t4 = R([vbslq_u32(t5[0], t7[0], t4[0])]);
		}
		{
			let t8: R<1> = R([x2[0]]);
			t4 = R([vbslq_u32(t6[0], t8[0], t4[0])]);
		}
		let t9 = i00ebfe2efd1583b5(l, lid0, live, arg5.wrapping_add((30u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize), t4);
		if any(&live) { (arg5.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32); }
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t10[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_rhead`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33fb54cffa732130(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: R<1>) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(a0 as usize as u64);
	let t1 = i5fc9e3d704c246fd(l, lid0, live, t0, x1, 4u32);
	let t2 = splat(4294967295u32);
	let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5: R<1>;
		let t6 = bits(&t4);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t8 = [0u32; 16];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i096e30986a79374c(l, lid0, splat(u32::MAX), a0, t7[j], 2u32);
				t8[j] = t10;
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			t5 = i5fc9e3d704c246fd(l, lid0, t4, t0, x1, 2u32);
		}
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t11: R<1>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 16];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i1f502b1cead83b08(l, lid0, splat(u32::MAX), x0.wrapping_add(40usize));
				t13[j] = if t15 { u32::MAX } else { 0 };
			}
			t11 = core::mem::transmute::<[u32; 16], R<1>>(t13);
		} else {
			let t16 = i1f502b1cead83b08(l, lid0, live, x0.wrapping_add(40usize));
			t11 = splat(if t16 { u32::MAX } else { 0 });
		}
		let t17: R<1> = R([vmvnq_u32(t11[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		if any(&t18) {
			let t19: R<1>;
			let t20 = bits(&t18);
			if t20.count_ones() <= 2 {
				let t21 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t22 = [0u32; 16];
				let mut t23 = t20;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = i096e30986a79374c(l, lid0, splat(u32::MAX), a0, t21[j], 3u32);
					t22[j] = t24;
				}
				t19 = core::mem::transmute::<[u32; 16], R<1>>(t22);
			} else {
				t19 = i5fc9e3d704c246fd(l, lid0, t18, t0, x1, 3u32);
			}
			res = R([vbslq_u32(t18[0], t19[0], res[0])]);
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		if any(&live) {
			let t25: R<1>;
			let t26 = bits(&live);
			if t26.count_ones() <= 2 {
				let t27 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let t28 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let t29 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut t30 = [0u32; 16];
				let mut t31 = t26;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = i470b51067f3ebedb(l, lid0, splat(u32::MAX), a0, t27[j], t28[j], t29[j] as i32);
					t30[j] = t32;
				}
				t25 = core::mem::transmute::<[u32; 16], R<1>>(t30);
			} else {
				t25 = i4513f9771e8a7a63(l, lid0, live, t0, x1, x2, x3);
			}
			res = R([vbslq_u32(live[0], t25[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wave_join_count_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3420f5d7c8e21738(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i07c9c1b771c1a842(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<1>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 16];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
					t6 = R([vmvnq_u32(t7[0])]);
				}
				x10 = t6;
				let t12: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z1;
				let t14: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t15: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t14) {
					let t16: R<1>;
					let t17 = bits(&t14);
					if t17.count_ones() <= 2 {
						let mut t18 = [0u32; 16];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = ibcfd127bb8111ebb(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ibcfd127bb8111ebb(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					i64171258a33c2bed(l, lid0, x8, x3, t31[j]);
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

/// `wv_levelled`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34384edc517d1117(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(324u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(128u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x1[0])]);
	let t4: R<1> = R([vaddq_u32(t1[0], t3[0])]);
	let t5 = splat(8u32);
	let t6: R<1> = R([vaddq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = x0 + cat_w(t7, Z1);
	let t9 = lda_u32(t8, live);
	let t10 = Z1;
	res = R([vcneq_u32(t9[0], t10[0])]);
	return res;
}

/// `merge_encsum_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3447de3ff7d7bf28(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i07c9c1b771c1a842(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<1>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 16];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
					t6 = R([vmvnq_u32(t7[0])]);
				}
				x10 = t6;
				let t12: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z1;
				let t14: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t15: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t14) {
					let t16: R<1>;
					let t17 = bits(&t14);
					if t17.count_ones() <= 2 {
						let mut t18 = [0u32; 16];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = i30d3db8d9022ddec(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i30d3db8d9022ddec(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					i64171258a33c2bed(l, lid0, x8, x3, t31[j]);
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

/// `clif_bloom_may`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i345e5da101564836(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u64) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u8 = 0;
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
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut x24: u64 = 0;
	let mut x25: u8 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = 0u32;
	x4 = 0u64;
	x5 = 0u64;
	x6 = 0u32;
	x3 = x1;
	x4 = x2;
	x7 = (x0.wrapping_add((x3.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x5 = x7 as u64;
	x8 = (x5 == 0u64) as u8;
	if ((((x8) as i32)) != (0i32)) {
		x9 = 1u32;
		x10 = x9;
		x6 = x10;
	} else {
		x11 = x4.wrapping_shr(32u64 as u32) as u32;
		x12 = (x5 as u32).wrapping_add(18446744073709551615u64 as u32);
		x13 = x11 & x12;
		x14 = (x0.wrapping_add((x3 as u64) as usize) as *const u32).read_unaligned();
		x15 = (x14 as i32) as u32;
		x16 = x3.wrapping_add(0u32);
		x17 = x16 & (18446744073709551608u64 as u32);
		x18 = x15.wrapping_mul(8u32);
		x19 = x17.wrapping_add(x18);
		let t0: u32;
		if ((3u32) < (32u32)) {
			t0 = x13.wrapping_shl(3u32 as u32);
		} else {
			t0 = 0u32;
		}
		x20 = t0;
		x21 = x19.wrapping_add(x20);
		x22 = (x0.wrapping_add((x21 as u64) as usize) as *const u64).read_unaligned();
		x23 = i1338ada4d665977c(l, lid0, live, x0, x3, x4);
		x24 = x22 & x23;
		x25 = (x24 == x23) as u8;
		x26 = 1u32;
		x27 = 0u32;
		let t1: u32;
		if ((((x25) as i32)) != (0i32)) {
			t1 = x26;
		} else {
			t1 = x27;
		}
		x28 = t1;
		x29 = x28;
		x6 = x29;
	}
	res = x6;
	return res;
}

/// `i128_min`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3470b4516a8ab7c0(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [[u8; 16]; 16] {
	let mut live = k;
	let mut res: [[u8; 16]; 16] = [[0u8; 16]; 16];
	let t0 = ibca16843b44b88fc(l, lid0, live, x1b, x1i, x0b, x0i);
	let t1 = i04fd684fac7dfa1c(l, lid0, live, t0, x1b, x1i, x0b, x0i);
	for j in 0..16 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `clif_rows_len`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3475f7f6d2f9e02d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = 0u32;
	x2 = x1;
	x3 = (x0.wrapping_add((x2 as u64) as usize) as *const u32).read_unaligned();
	res = x3;
	return res;
}

