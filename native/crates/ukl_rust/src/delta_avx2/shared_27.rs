//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `text_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib57779e0cfac104c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: &mut R<1>, x2: &mut R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 32);
	let t3: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = Z1;
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 32);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
		let t9 = splat(1u32);
		let t10: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t10[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t11: R<1> = R([t8[0]]);
		let t12 = t7 + cat_w(t11, Z1);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 32);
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
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 32);
				let t43: R<1> = R([vcltq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t42[0])]);
				let t44: R<1> = R([vandq_u32(t40[0], t43[0])]);
				t38 = R([vandq_u32(t38[0], t44[0])]);
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 32);
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t48: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t38[0], t48[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t49: R<1> = R([t47[0]]);
				let t50 = t46 + cat_w(t49, Z1);
				let t51 = lda_u8(t50, t38);
				let t52: R<1> = R([vshlq_u32(t51[0], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))]);
				let t53: R<1> = R([vorrq_u32((*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0], t52[0])]);
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t38[0], t53[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
				let t54: R<1> = R([vandq_u32(t38[0], live[0])]);
				let t55 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = R([vbslq_u32(t19[0], x4[0], res[0])]);
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			let t56 = ix_on(live, t0);
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 32);
			let t58: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t57[0])]);
			let t59: R<1> = R([vandq_u32(live[0], t58[0])]);
			if any(&t59) {
				let t60 = i7d881ea48724f194(l, lid0, t59, t16, &mut (*x2));
				res = R([vbslq_u32(t59[0], t60[0], res[0])]);
				live = R([vbicq_u32(live[0], t59[0])]);
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 32);
				let t63 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t64: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t64[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t65: R<1> = R([t63[0]]);
				let t66 = t62 + cat_w(t65, Z1);
				x6 = lda_u8(t66, live);
				let t67 = R([vdupq_n_u32(6)]);
				let t68: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(117u32)), vdupq_n_u32(5), t67[0])]);
				let t69: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(114u32)), vdupq_n_u32(4), t68[0])]);
				let t70: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(116u32)), vdupq_n_u32(3), t69[0])]);
				let t71: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(110u32)), vdupq_n_u32(2), t70[0])]);
				let t72: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(92u32)), vdupq_n_u32(1), t71[0])]);
				let t73: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(34u32)), Z, t72[0])]);
				let t74 = t73;
				't75: {
					let t76: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], Z))]);
					if any(&t76) {
						let t77 = splat(34u32);
						let t78 = i7d881ea48724f194(l, lid0, t76, t77, &mut (*x2));
						res = R([vbslq_u32(t76[0], t78[0], res[0])]);
						live = R([vbicq_u32(live[0], t76[0])]);
					}
					let t79: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(1)))]);
					if any(&t79) {
						let t80 = i7d881ea48724f194(l, lid0, t79, t16, &mut (*x2));
						res = R([vbslq_u32(t79[0], t80[0], res[0])]);
						live = R([vbicq_u32(live[0], t79[0])]);
					}
					let t81: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(2)))]);
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = i7d881ea48724f194(l, lid0, t81, t82, &mut (*x2));
						res = R([vbslq_u32(t81[0], t83[0], res[0])]);
						live = R([vbicq_u32(live[0], t81[0])]);
					}
					let t84: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(3)))]);
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = i7d881ea48724f194(l, lid0, t84, t85, &mut (*x2));
						res = R([vbslq_u32(t84[0], t86[0], res[0])]);
						live = R([vbicq_u32(live[0], t84[0])]);
					}
					let t87: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(4)))]);
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = i7d881ea48724f194(l, lid0, t87, t88, &mut (*x2));
						res = R([vbslq_u32(t87[0], t89[0], res[0])]);
						live = R([vbicq_u32(live[0], t87[0])]);
					}
					let t90: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(5)))]);
					if any(&t90) {
						let t91 = iae11448cf724180d(l, lid0, t90, x0b, x0i, &mut (*x1));
						x7 = R([vbslq_u32(t90[0], t91[0], x7[0])]);
						let t92 = splat(4294967295u32);
						let t93: R<1> = R([vceqq_u32(x7[0], t92[0])]);
						let mut t94 = Z1;
						let t95: R<1> = R([vandq_u32(t90[0], t93[0])]);
						let t96: R<1> = R([vbicq_u32(t90[0], t93[0])]);
						{
							t94 = R([vbslq_u32(t95[0], t92[0], t94[0])]);
						}
						if any(&t96) {
							let t97 = i7d881ea48724f194(l, lid0, t96, x7, &mut (*x2));
							t94 = R([vbslq_u32(t96[0], t97[0], t94[0])]);
						}
						res = R([vbslq_u32(t90[0], t94[0], res[0])]);
						live = R([vbicq_u32(live[0], t90[0])]);
					}
					let t98: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(6)))]);
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
						let t100: R<1> = R([vsubq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t98[0], t100[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
						let t101 = i7d881ea48724f194(l, lid0, t98, t16, &mut (*x2));
						res = R([vbslq_u32(t98[0], t101[0], res[0])]);
						live = R([vbicq_u32(live[0], t98[0])]);
					}
				}
			}
		}
	}
	res
}

/// `sw_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib593f34075ff0641(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>) -> [[u8; 104]; 8] {
	let mut x3 = [[0u8; 104]; 8];
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x4_0, mut x4_8, mut x4_12] = [Z1; 8];
	let mut live = k;
	let mut res: [[u8; 104]; 8] = [[0u8; 104]; 8];
	if !any(&live) { return res; }
	let t0 = splat64(x0 as usize as u64);
	let t1 = iota(0u32);
	let t2 = words1(t1);
	stj_u64(live, t0, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 104));
	let t3 = i968918f44c0d92e5(l, lid0, live, x1b, x1i);
	let t4 = ix_on(live, t1);
	x4_0 = ld_u32((t3.as_ptr() as *const u8) as *const u8, t4, 216);
	let t5 = ix_on(live, t1);
	x4_8 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(8) as *const u8, t5, 216);
	let t6 = ix_on(live, t1);
	x4_12 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(12) as *const u8, t6, 216);
	let t7 = iota(x1i);
	let t8 = ix_on(live, t7);
	x5 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t8, 40);
	let t9: R<1> = R([vaddq_u32(x4_0[0], x4_8[0])]);
	x6 = R([vmulq_u32(t9[0], x2[0])]);
	let t10 = i90a502af94061c4f(l, lid0, live, 320u32);
	x7 = splat(t10.wrapping_add(4194304u32));
	let t11 = splat(64u32);
	let t12: R<1> = R([vaddq_u32(x5[0], t11[0])]);
	let t13 = splat(1u32);
	let t14: R<1> = R([vsubq_u32(t12[0], t13[0])]);
	x8 = R([vshlq_u32(t14[0], vdupq_n_s32(-6))]);
	let t15 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t15[j] as usize * 104));
	let t16 = splat(8u32);
	let t17: R<1> = R([vmulq_u32(t16[0], x5[0])]);
	let t18: R<1> = R([vaddq_u32(x7[0], t17[0])]);
	x7 = icf62698554079511(l, lid0, live, t18);
	let t19 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize) as *mut u8).add(t19[j] as usize * 104));
	let t20: R<1> = R([vaddq_u32(x8[0], t13[0])]);
	let t21: R<1> = R([vmulq_u32(t16[0], t20[0])]);
	let t22: R<1> = R([vaddq_u32(x7[0], t21[0])]);
	x7 = icf62698554079511(l, lid0, live, t22);
	let t23 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t23[j] as usize * 104));
	let t24 = i395bdb0745a0efda(l, lid0, live, x5);
	let t25 = splat(16u32);
	let t26: R<1> = R([vmulq_u32(t25[0], t24[0])]);
	let t27: R<1> = R([vaddq_u32(x7[0], t26[0])]);
	x7 = icf62698554079511(l, lid0, live, t27);
	let t28 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(20u64 as usize) as *mut u8).add(t28[j] as usize * 104));
	let t29: R<1> = R([vmulq_u32(t16[0], x6[0])]);
	let t30: R<1> = R([vaddq_u32(x7[0], t29[0])]);
	x7 = icf62698554079511(l, lid0, live, t30);
	let t31 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t31[j] as usize * 104));
	let t32 = splat(4u32);
	let t33: R<1> = R([vmulq_u32(t32[0], x6[0])]);
	let t34: R<1> = R([vaddq_u32(x7[0], t33[0])]);
	x7 = icf62698554079511(l, lid0, live, t34);
	let t35 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *mut u8).add(t35[j] as usize * 104));
	let t36: R<1> = R([vmulq_u32(t32[0], x6[0])]);
	let t37: R<1> = R([vaddq_u32(x7[0], t36[0])]);
	x7 = icf62698554079511(l, lid0, live, t37);
	let t38 = words1(t1);
	stj_u32(live, x2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t38[j] as usize * 104));
	let t39 = i19ec44f86206fddd(l, lid0, live, x1b, x1i);
	let t40 = words1(t1);
	stj_u32(live, t39, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(68u64 as usize) as *mut u8).add(t40[j] as usize * 104));
	let t41 = ix_on(live, t7);
	let t42 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t41, 40);
	let t43 = t42 + splat64(12u64);
	let t44 = lda_u32(t43, live);
	let t45 = words1(t1);
	stj_u32(live, t44, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t45[j] as usize * 104));
	let t46 = words1(t1);
	stj_u32(live, x4_12, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(76u64 as usize) as *mut u8).add(t46[j] as usize * 104));
	let t47 = words1(t1);
	stj_u32(live, x4_8, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *mut u8).add(t47[j] as usize * 104));
	let t48 = words1(t1);
	stj_u32(live, x4_0, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(84u64 as usize) as *mut u8).add(t48[j] as usize * 104));
	let t49 = splat(128u32);
	let t50: R<1> = R([vaddq_u32(x2[0], t49[0])]);
	let t51: R<1> = R([vsubq_u32(t50[0], t13[0])]);
	let t52: R<1> = R([vshlq_u32(t51[0], vdupq_n_s32(-7))]);
	let t53 = words1(t1);
	stj_u32(live, t52, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(88u64 as usize) as *mut u8).add(t53[j] as usize * 104));
	let t54: R<1> = R([vaddq_u32(x2[0], t49[0])]);
	let t55: R<1> = R([vshlq_u32(t54[0], vdupq_n_s32(-7))]);
	let t56 = words1(t1);
	stj_u32(live, t55, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *mut u8).add(t56[j] as usize * 104));
	let t57 = ix_on(live, t1);
	let t58 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *const u8, t57, 104);
	let t59 = splat(2u32);
	let t60: R<1> = R([vceqq_u32(t58[0], t59[0])]);
	let mut t61 = Z1;
	let t62: R<1> = R([vandq_u32(live[0], t60[0])]);
	let t63: R<1> = R([vbicq_u32(live[0], t60[0])]);
	{
		let t64 = splat(4096u32);
		let t65: R<1> = R([vaddq_u32(x2[0], t64[0])]);
		let t66: R<1> = R([vsubq_u32(t65[0], t13[0])]);
		let t67: R<1> = R([vshlq_u32(t66[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
		t61 = R([vbslq_u32(t62[0], t67[0], t61[0])]);
	}
	{
		t61 = R([vbslq_u32(t63[0], t13[0], t61[0])]);
	}
	let t68 = words1(t1);
	stj_u32(live, t61, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t68[j] as usize * 104));
	let t69 = ix_on(live, t1);
	let t70 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *const u8, t69, 104);
	let t71 = Z1;
	let t72: R<1> = R([vceqq_u32(t70[0], t71[0])]);
	let mut t73 = Z1;
	let t74: R<1> = R([vandq_u32(live[0], t72[0])]);
	let t75: R<1> = R([vbicq_u32(live[0], t72[0])]);
	{
		t73 = R([vbslq_u32(t74[0], t71[0], t73[0])]);
	}
	if any(&t75) {
		let t76 = ix_on(t75, t1);
		let t77 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(68u64 as usize) as *const u8, t76, 104);
		let t78 = ix_on(t75, t1);
		let t79 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8, t78, 104);
		let t80: R<1> = R([vmulq_u32(t59[0], t79[0])]);
		let t81: R<1> = R([vaddq_u32(t77[0], t80[0])]);
		t73 = R([vbslq_u32(t75[0], t81[0], t73[0])]);
	}
	let t82 = words1(t1);
	stj_u32(live, t73, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *mut u8).add(t82[j] as usize * 104));
	let t83 = ix_on(live, t1);
	let t84 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *const u8, t83, 104);
	let t85: R<1> = R([vceqq_u32(t84[0], t59[0])]);
	let mut t86 = Z1;
	let t87: R<1> = R([vandq_u32(live[0], t85[0])]);
	let t88: R<1> = R([vbicq_u32(live[0], t85[0])]);
	if any(&t87) {
		let t89 = ix_on(t87, t1);
		let t90 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(68u64 as usize) as *const u8, t89, 104);
		let t91: R<1> = R([vmulq_u32(t59[0], t90[0])]);
		let t92 = ix_on(t87, t1);
		let t93 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *const u8, t92, 104);
		let t94: R<1> = R([vmulq_u32(t91[0], t93[0])]);
		t86 = R([vbslq_u32(t87[0], t94[0], t86[0])]);
	}
	if any(&t88) {
		let t95 = ix_on(t88, t1);
		let t96 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(68u64 as usize) as *const u8, t95, 104);
		let t97: R<1> = R([vmulq_u32(t32[0], t96[0])]);
		let t98 = ix_on(t88, t1);
		let t99 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(76u64 as usize) as *const u8, t98, 104);
		let t100 = splat(6u32);
		let t101: R<1> = R([vmulq_u32(t100[0], t99[0])]);
		let t102: R<1> = R([vaddq_u32(t97[0], t101[0])]);
		t86 = R([vbslq_u32(t88[0], t102[0], t86[0])]);
	}
	x9 = t86;
	let t103 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(36u64 as usize) as *mut u8).add(t103[j] as usize * 104));
	let t104 = ix_on(live, t1);
	let t105 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t104, 104);
	let t106 = splat(384u32);
	let t107: R<1> = R([vmulq_u32(t106[0], t105[0])]);
	let t108 = ix_on(live, t1);
	let t109 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(88u64 as usize) as *const u8, t108, 104);
	let t110: R<1> = R([vmulq_u32(t107[0], t109[0])]);
	let t111: R<1> = R([vaddq_u32(x7[0], t110[0])]);
	x7 = icf62698554079511(l, lid0, live, t111);
	let t112 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t112[j] as usize * 104));
	let t113 = ix_on(live, t1);
	let t114 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t113, 104);
	let t115 = splat(768u32);
	let t116: R<1> = R([vmulq_u32(t115[0], t114[0])]);
	let t117 = ix_on(live, t1);
	let t118 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *const u8, t117, 104);
	let t119: R<1> = R([vmulq_u32(t116[0], t118[0])]);
	let t120: R<1> = R([vaddq_u32(x7[0], t119[0])]);
	x7 = icf62698554079511(l, lid0, live, t120);
	let t121 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t121[j] as usize * 104));
	let t122 = ix_on(live, t1);
	let t123 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(76u64 as usize) as *const u8, t122, 104);
	let t124: R<1> = R([vmulq_u32(t49[0], t123[0])]);
	let t125 = ix_on(live, t1);
	let t126 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t125, 104);
	let t127: R<1> = R([vmulq_u32(t124[0], t126[0])]);
	let t128: R<1> = R([vaddq_u32(x7[0], t127[0])]);
	x7 = icf62698554079511(l, lid0, live, t128);
	let t129 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t129[j] as usize * 104));
	let t130 = ix_on(live, t1);
	let t131 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(76u64 as usize) as *const u8, t130, 104);
	let t132 = splat(256u32);
	let t133: R<1> = R([vmulq_u32(t132[0], t131[0])]);
	let t134: R<1> = R([vaddq_u32(x7[0], t133[0])]);
	x7 = icf62698554079511(l, lid0, live, t134);
	let t135 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t135[j] as usize * 104));
	let t136 = ix_on(live, t1);
	let t137 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8, t136, 104);
	let t138: R<1> = R([vmulq_u32(t32[0], t137[0])]);
	let t139: R<1> = R([vaddq_u32(x2[0], t13[0])]);
	let t140: R<1> = R([vmulq_u32(t138[0], t139[0])]);
	let t141: R<1> = R([vaddq_u32(x7[0], t140[0])]);
	x7 = icf62698554079511(l, lid0, live, t141);
	let t142 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t142[j] as usize * 104));
	let t143 = ix_on(live, t1);
	let t144 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8, t143, 104);
	let t145: R<1> = R([vmulq_u32(t16[0], t144[0])]);
	let t146: R<1> = R([vmulq_u32(t145[0], x2[0])]);
	let t147: R<1> = R([vaddq_u32(x7[0], t146[0])]);
	x7 = icf62698554079511(l, lid0, live, t147);
	let t148 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t148[j] as usize * 104));
	let t149: R<1> = R([vaddq_u32(x7[0], t11[0])]);
	let t150 = splat(32u32);
	let t151: R<1> = R([vmulq_u32(t150[0], x9[0])]);
	let t152: R<1> = R([vaddq_u32(t149[0], t151[0])]);
	x7 = icf62698554079511(l, lid0, live, t152);
	let t153 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t153[j] as usize * 104));
	for j in 0..8 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(104)) as *const [u8; 104]).read_unaligned(); } }
	return res;
}

/// `ch_kf`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib596f4aa5a019139(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8) -> [u8; 40] {
    let a0: u64 = (x1 as *const u64).read_unaligned();
    let a1: u64 = (x1.wrapping_add(8usize) as *const u64).read_unaligned();
    let a2: u64 = (x1.wrapping_add(16usize) as *const u64).read_unaligned();
    let a3: u64 = (x1.wrapping_add(24usize) as *const u64).read_unaligned();
    let a4: u64 = (x1.wrapping_add(32usize) as *const u64).read_unaligned();
    let a5: u64 = (x1.wrapping_add(40usize) as *const u64).read_unaligned();
    let a6: u64 = (x1.wrapping_add(48usize) as *const u64).read_unaligned();
    let a7: u64 = (x1.wrapping_add(56usize) as *const u64).read_unaligned();
	let mut x2_0: *const u8 = core::ptr::null();
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: u32 = 0;
	let mut x2_24: u32 = 0;
	let mut x2_28: u32 = 0;
	let mut x2_32: u32 = 0;
	let mut x2_36: u32 = 0;
	let mut live = k;
	let mut res: [u8; 40] = [0u8; 40];
	if !any(&live) { return res; }
	x2_0 = arg0;
	x2_8 = if6753cef51633a2d(l, lid0, live, a0);
	x2_12 = if6753cef51633a2d(l, lid0, live, a1);
	x2_16 = if6753cef51633a2d(l, lid0, live, a2);
	x2_20 = if6753cef51633a2d(l, lid0, live, a3);
	x2_24 = if6753cef51633a2d(l, lid0, live, a4);
	x2_28 = if6753cef51633a2d(l, lid0, live, a5);
	x2_32 = if6753cef51633a2d(l, lid0, live, a6);
	x2_36 = if6753cef51633a2d(l, lid0, live, a7);
	let mut t0 = [0u8; 40];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x2_0);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t0.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t0.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
	(t0.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
	(t0.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
	(t0.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
	(t0.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
	res = (t0.as_ptr() as *const [u8; 40]).read_unaligned();
	return res;
}

/// `phase_segments`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5f6adfedac4650b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32) {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t3, 64);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t5, 64);
	x3 = i869658fcd4733343(l, lid0, live, t2, 12u32, t4, t6);
	let t7 = iota(x2);
	let t8 = Z1;
	let t9: R<1> = R([vcgtq_u32(t7[0], t8[0])]);
	let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
	let mut t11: R<1> = t9;
	if any(&t10) {
		let t12 = ix_on(t10, t0);
		let t13 = ld_u64(x1b as *const u8, t12, 64);
		let t14: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_sub(1u32).wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
		let t15: R<1> = R([vaddq_u32(x3[0], t14[0])]);
		let t16: R<1> = R([t15[0]]);
		let t17 = t13 + cat_w(t16, Z1);
		let t18 = lda_u32(t17, t10);
		let t19 = ix_on(t10, t0);
		let t20 = ld_u64(x1b as *const u8, t19, 64);
		let t21: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
		let t22: R<1> = R([vaddq_u32(x3[0], t21[0])]);
		let t23: R<1> = R([t22[0]]);
		let t24 = t20 + cat_w(t23, Z1);
		let t25 = lda_u32(t24, t10);
		let t26 = i233d0d84a711d64c(l, lid0, t10, x0b, x0i, t18, t25);
		let t27 = splat(0i32 as u32);
		let t28: R<1> = R([vceqq_u32(t26[0], t27[0])]);
		t11 = R([vbslq_u32(t10[0], t28[0], t11[0])]);
	}
	let t29: R<1> = R([vandq_u32(live[0], t11[0])]);
	if any(&t29) {
		let t30 = ix_on(t29, t0);
		let t31 = ld_u64(x1b as *const u8, t30, 64);
		let t32 = ix_on(t29, t0);
		let t33 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t32, 64);
		let t34: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
		let t35: R<1> = R([vaddq_u32(t33[0], t34[0])]);
		let t36: R<1> = R([t35[0]]);
		let t37 = t31 + cat_w(t36, Z1);
		let t38 = splat(0i32 as u32);
		sta_u32(t37, t29, t38);
		live = R([vbicq_u32(live[0], t29[0])]);
	}
	if any(&live) {
		let t39 = splat(0i32 as u32);
		x4 = t39;
		x5 = x2;
		let mut t40 = live;
		loop {
			let t41 = iota(x0i);
			let t42 = ix_on(t40, t41);
			let t43 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t42, 40);
			let t44 = iota(x5);
			let t45: R<1> = R([vcltq_u32(t44[0], t43[0])]);
			let t46: R<1> = R([vandq_u32(t40[0], t45[0])]);
			let mut t47: R<1> = t45;
			if any(&t46) {
				let t48: R<1> = R([vceqq_u32(t44[0], t7[0])]);
				let t49: R<1> = R([vbicq_u32(t46[0], t48[0])]);
				let mut t50: R<1> = t48;
				if any(&t49) {
					let t51 = ix_on(t49, t0);
					let t52 = ld_u64(x1b as *const u8, t51, 64);
					let t53: R<1> = R([vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
					let t54: R<1> = R([vaddq_u32(x3[0], t53[0])]);
					let t55: R<1> = R([t54[0]]);
					let t56 = t52 + cat_w(t55, Z1);
					let t57 = lda_u32(t56, t49);
					let t58 = ix_on(t49, t0);
					let t59 = ld_u64(x1b as *const u8, t58, 64);
					let t60: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
					let t61: R<1> = R([vaddq_u32(x3[0], t60[0])]);
					let t62: R<1> = R([t61[0]]);
					let t63 = t59 + cat_w(t62, Z1);
					let t64 = lda_u32(t63, t49);
					let t65 = i233d0d84a711d64c(l, lid0, t49, x0b, x0i, t57, t64);
					let t66: R<1> = R([vceqq_u32(t65[0], t39[0])]);
					t50 = R([vbslq_u32(t49[0], t66[0], t50[0])]);
				}
				t47 = R([vbslq_u32(t46[0], t50[0], t47[0])]);
			}
			t40 = R([vandq_u32(t40[0], t47[0])]);
			if !any(&t40) { break; }
			let t67 = ix_on(t40, t0);
			let t68 = ld_u64(x1b as *const u8, t67, 64);
			let t69: R<1> = R([vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t70: R<1> = R([vaddq_u32(x3[0], t69[0])]);
			let t71: R<1> = R([t70[0]]);
			let t72 = t68 + cat_w(t71, Z1);
			let t73 = lda_u32(t72, t40);
			let t74: R<1>;
			let t75 = bits(&t40);
			if t75.count_ones() <= 2 {
				let t76 = core::mem::transmute::<R<1>, [u32; 8]>(t73);
				let mut t77 = [0u32; 8];
				let mut t78 = t75;
				while t78 != 0 {
					let j = t78.trailing_zeros() as usize;
					t78 &= t78 - 1;
					let t79 = ic7957dd0db293cb5(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)), t76[j]);
					t77[j] = vgetq_lane_u32::<0>(t79[0]);
				}
				t74 = core::mem::transmute::<[u32; 8], R<1>>(t77);
			} else {
				t74 = i7d428888e7be5aa9(l, lid0, t40, x0b, x0i, t73);
			}
			let t80: R<1> = R([vaddq_u32(x4[0], t74[0])]);
			x4 = R([vbslq_u32(t40[0], t80[0], x4[0])]);
			let t81: R<1> = R([vandq_u32(t40[0], live[0])]);
			x5 = x5.wrapping_add(1u32);
		}
		let t82 = splat((-1i32) as u32);
		let t83: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x4[0]), vreinterpretq_s32_u32(t82[0]))]);
		let t84 = splat(1i32 as u32);
		let t85: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x4[0]), vreinterpretq_s32_u32(t84[0]))]);
		let t86: R<1> = R([vorrq_u32(t83[0], t85[0])]);
		let t87: R<1> = R([vandq_u32(live[0], t86[0])]);
		if any(&t87) {
			i6eb83b63942a8c28(l, lid0, t87, x1b, x1i, 1u32);
		}
		let t88 = splat((-1i32) as u32);
		let t89: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x4[0]), vreinterpretq_s32_u32(t88[0]))]);
		let mut t90 = Z1;
		let t91: R<1> = R([vandq_u32(live[0], t89[0])]);
		let t92: R<1> = R([vbicq_u32(live[0], t89[0])]);
		{
			let t93 = splat((-1i32) as u32);
			t90 = R([vbslq_u32(t91[0], t93[0], t90[0])]);
		}
		{
			let t94: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x4[0]), vreinterpretq_s32_u32(t84[0]))]);
			let mut t95 = Z1;
			let t96: R<1> = R([vandq_u32(t92[0], t94[0])]);
			let t97: R<1> = R([vbicq_u32(t92[0], t94[0])]);
			{
				t95 = R([vbslq_u32(t96[0], t84[0], t95[0])]);
			}
			{
				t95 = R([vbslq_u32(t97[0], x4[0], t95[0])]);
			}
			t90 = R([vbslq_u32(t92[0], t95[0], t90[0])]);
		}
		let t98 = ix_on(live, t0);
		let t99 = ld_u64(x1b as *const u8, t98, 64);
		let t100 = ix_on(live, t0);
		let t101 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t100, 64);
		let t102: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
		let t103: R<1> = R([vaddq_u32(t101[0], t102[0])]);
		let t104: R<1> = R([t103[0]]);
		let t105 = t99 + cat_w(t104, Z1);
		sta_u32(t105, live, t90);
	}
}

/// `ukl_stc_u64`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib64a245cad0a4117(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat64(x0 as usize as u64) + x1;
	let t1 = splat(7u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	let t3 = Z1;
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(vdupq_n_u32(if 1i32 != 0 { u32::MAX } else { 0 }), t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		let t7: R<2> = R([t6[0], t6[0]]);
		let t8 = x1 & t7;
		let t9 = splat64(x0 as usize as u64) + t8;
		sta_u64(t9, t6, x2);
	}
	let t10: R<1> = R([vbicq_u32(live[0], t5[0])]);
	{
		let t11 = bits(&t10);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t13 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				i61a0e71d612ff442(l, lid0, splat(u32::MAX), x0, (t12[8 + j] as u64) << 32 | t12[j] as u64, (t13[8 + j] as u64) << 32 | t13[j] as u64, 64u32);
			}
		} else {
			idc328a181d061374(l, lid0, t10, x0, x1, x2, 64u32);
		}
	}
}

/// `wv_head_col`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6650b48ead4fcf5(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: u32) -> R<2> {
	let mut x11: u32 = 0;
	let mut x10 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = Z1;
	let t2 = i5eb6b67aede8ef98(l, lid0, live, t0, x7, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x6 as *const u8, t3, 1);
	let t5 = ie87b9e27d1fb4d24(l, lid0, live, x1, t4);
	let t6: R<1> = R([vcneq_u32(t5[0], t1[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	if any(&t7) {
		let t8 = ic4b9949bdba1685f(l, lid0, t7, arg0, x1, x4, x6, x7, x5);
		let t9: R<1>;
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t12 = [0u32; 8];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t11[j], x9);
				t12[j] = t14;
			}
			t9 = core::mem::transmute::<[u32; 8], R<1>>(t12);
		} else {
			let t15 = splat(x9);
			t9 = i76407ef7fb0397e1(l, lid0, t7, x8, t15);
		}
		let t16 = ic56425e254b0ed52(l, lid0, t7, t8.as_ptr() as *const u8, 0u32, t9);
		res = R(core::array::from_fn(|r| vbslq_u32(t7[0], t16[r], res[r])));
		live = R([vbicq_u32(live[0], t7[0])]);
	}
	if any(&live) {
		let t17: R<1>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
			let mut t20 = [0u32; 8];
			let mut t21 = t18;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x6, t19[j], 1u32);
				t20[j] = t22;
			}
			t17 = core::mem::transmute::<[u32; 8], R<1>>(t20);
		} else {
			let t23 = splat64(x6 as usize as u64);
			let t24 = splat(1u32);
			t17 = i5eb6b67aede8ef98(l, lid0, live, t23, x7, t24);
		}
		let t25 = ix_on(live, t17);
		x10 = ld_u32(x6 as *const u8, t25, 1);
		let t26 = ie25ddbdbebf5c963(l, lid0, live, arg0, x2, x10, x3);
		let t27: R<2>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
			let mut t30 = [0u32; 16];
			let mut t31 = t28;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x2, t29[j]);
				let t33: u64 = t32 as u64;
				t30[j] = t33 as u32;
				t30[8 + j] = (t33 >> 32) as u32;
			}
			t27 = core::mem::transmute::<[u32; 16], R<2>>(t30);
		} else {
			t27 = iad27f547e8f12d89(l, lid0, live, x2, x10);
		}
		let t34: R<1>;
		let t35 = bits(&live);
		if t35.count_ones() <= 2 {
			let t36 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t37 = [0u32; 8];
			let mut t38 = t35;
			while t38 != 0 {
				let j = t38.trailing_zeros() as usize;
				t38 &= t38 - 1;
				let t39 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t36[j], x9);
				t37[j] = t39;
			}
			t34 = core::mem::transmute::<[u32; 8], R<1>>(t37);
		} else {
			let t40 = splat(x9);
			t34 = i76407ef7fb0397e1(l, lid0, live, x8, t40);
		}
		let t41: R<2>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = core::mem::transmute::<R<2>, [u32; 16]>(t27);
			let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
			let t45 = core::mem::transmute::<R<1>, [u32; 8]>(t34);
			let mut t46 = [0u32; 16];
			let mut t47 = t42;
			while t47 != 0 {
				let j = t47.trailing_zeros() as usize;
				t47 &= t47 - 1;
				let t48: *const u8 = ((t26.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
				let t49 = id7e2924bb77e2250(l, lid0, splat(u32::MAX), x1, t48, ((t43[8 + j] as u64) << 32 | t43[j] as u64) as i64, x6, t44[j], t45[j]);
				t46[j] = vgetq_lane_u32::<0>(t49[0]);
				t46[8 + j] = vgetq_lane_u32::<0>(t49[1]);
			}
			t41 = core::mem::transmute::<[u32; 16], R<2>>(t46);
		} else {
			let t50 = iota(0u32);
			let t51: R<1> = R([vmulq_u32(t50[0], vdupq_n_u32(168))]);
			let t52: R<1> = R([vmulhiq_u32(t50[0], vdupq_n_u32(168))]);
			let t53 = cat_w(lo(t51), lo(t52));
			let t54 = splat64((t26.as_ptr() as *const u8) as usize as u64) + t53;
			let t55 = cat_w(lo(t54), hi(t54));
			t41 = i5e3cab80d71b48eb(l, lid0, live, x1, t55, t27, x6, x7, t34);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t41[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rr_sym_value`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6ac208a007de605(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(16u64);
	let t1 = lda_u64(t0, live);
	let t2 = ie94bf0d23aeb4259(l, lid0, live, x0, x1);
	let t3 = t2 + splat64(4u64);
	let t4 = t1 + t3;
	res = lda_u32(t4, live);
	return res;
}

/// `clif_f16_slot`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6bcd47123af6601(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = ied1403fe4c287308(l, lid0, live, x0, x1, 0u32, x2);
	return res;
}

/// `replaced_one`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6c9aec54a6bd7b9(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: *const u8, x3: u32, x4: u32, x5: u32, x6: *const u8, x7: R<1>) -> R<1> {
	let mut x13 = [[0u8; 184]; 8];
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let [mut x8, mut x10, mut x14, mut x15, mut x16, mut x19] = [Z1; 6];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x2 as usize as u64);
	let t1 = iota(x3);
	let t2 = i1c16358baa90b734(l, lid0, live, t0, t1);
	let t3 = splat(0i32 as u32);
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		let t6 = Z1;
		res = R([vbslq_u32(t5[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t7: R<1>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let mut t9 = [0u32; 8];
			let mut t10 = t8;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32));
				t9[j] = t11 as u32;
			}
			t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
		} else {
			let t12 = splat64(x2 as usize as u64);
			t7 = i1c16358baa90b734(l, lid0, live, t12, t1);
		}
		let t13: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t7[0]), vreinterpretq_s32_u32(t3[0]))]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		if any(&t14) {
			let mut t15: bool = x1 == 4294967295u32;
			if !t15 {
				t15 = x5 == 0u32;
			}
			if t15 {
				let t16 = Z1;
				res = R([vbslq_u32(t14[0], t16[0], res[0])]);
				live = R([vbicq_u32(live[0], t14[0])]);
			}
			let t17: R<1> = R([vandq_u32(t14[0], live[0])]);
			if any(&t17) {
				x8 = Z1;
				let t18 = splat64(arg0 as usize as u64);
				let t19 = splat(x1);
				let t20 = splat64(x2 as usize as u64);
				let t21 = splat(x5);
				let t22 = i9f821c9e0220912e(l, lid0, t17, t18, t19, t20, t1, t21);
				x10 = i8fb7ca1be2b8b898(l, lid0, t17, t22.as_ptr() as *const u8, 0u32);
				let mut t23 = t17;
				loop {
					let t24 = splat(4294967295u32);
					let t25: R<1> = R([vcneq_u32(x10[0], t24[0])]);
					t23 = R([vandq_u32(t23[0], t25[0])]);
					if !any(&t23) { break; }
					let t26 = i0583c4d3ca82a96b(l, lid0, t23, arg0, x1, x10, x2, t1, x5);
					let t27: R<1> = R([vandq_u32(t23[0], t26[0])]);
					if any(&t27) {
						if ((x6) != (((0u64) as u64 as usize as *const u8))) {
							x11 = 0u32;
							loop {
								if !(x11 < x4) { break; }
								let t28: R<1> = R([vaddq_u32(x7[0], x8[0])]);
								let t29 = splat64(arg0 as usize as u64);
								let t30 = splat(x1);
								let t31 = splat(x11);
								let t32 = i726eb9c947aab882(l, lid0, t27, t29, t30, x10, t31);
								let t33 = bits(&t27);
								if t33.count_ones() <= 2 {
									let t34 = core::mem::transmute::<R<1>, [u32; 8]>(t28);
									let t35 = core::mem::transmute::<R<2>, [u32; 16]>(t32);
									let mut t36 = t33;
									while t36 != 0 {
										let j = t36.trailing_zeros() as usize;
										t36 &= t36 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t34[j], x11, ((t35[8 + j] as u64) << 32 | t35[j] as u64) as i64);
									}
								} else {
									let t37 = splat64(x6 as usize as u64);
									let t38 = splat(x11);
									ieada0311f9031904(l, lid0, t27, t37, t28, t38, t32);
								}
								let t39 = x11;
								x11 = x11.wrapping_add(1u32);
							}
							let t40: R<1> = R([vaddq_u32(x7[0], x8[0])]);
							let t41 = splat64(x6 as usize as u64);
							let t42 = splat((-1i32) as u32);
							i1795bd3a2d78c4bf(l, lid0, t27, t41, t40, t42);
						}
						let t43 = x8;
						x8 = R([vsubq_u32(x8[0], t27[0])]);
					}
					let t44: R<1> = R([vandq_u32(t23[0], live[0])]);
					x10 = i8fb7ca1be2b8b898(l, lid0, t44, t22.as_ptr() as *const u8, 0u32);
				}
				res = R([vbslq_u32(t17[0], x8[0], res[0])]);
				live = R([vbicq_u32(live[0], t17[0])]);
			}
		}
		if any(&live) {
			if ((x1) == (4294967295u32)) {
				if ((x6) != (((0u64) as u64 as usize as *const u8))) {
					x12 = 0u32;
					loop {
						if !(x12 < x4) { break; }
						let t45: R<2>;
						let t46 = bits(&live);
						if t46.count_ones() <= 2 {
							let mut t47 = [0u32; 16];
							let mut t48 = t46;
							while t48 != 0 {
								let j = t48.trailing_zeros() as usize;
								t48 &= t48 - 1;
								let t49 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32), x12);
								let t50: u64 = t49 as u64;
								t47[j] = t50 as u32;
								t47[8 + j] = (t50 >> 32) as u32;
							}
							t45 = core::mem::transmute::<[u32; 16], R<2>>(t47);
						} else {
							let t51 = splat64(x2 as usize as u64);
							let t52 = splat(x12);
							t45 = ida10d64194e4ab8c(l, lid0, live, t51, t1, t52);
						}
						let t53 = bits(&live);
						if t53.count_ones() <= 2 {
							let t54 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
							let t55 = core::mem::transmute::<R<2>, [u32; 16]>(t45);
							let mut t56 = t53;
							while t56 != 0 {
								let j = t56.trailing_zeros() as usize;
								t56 &= t56 - 1;
								ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t54[j], x12, ((t55[8 + j] as u64) << 32 | t55[j] as u64) as i64);
							}
						} else {
							let t57 = splat64(x6 as usize as u64);
							let t58 = splat(x12);
							ieada0311f9031904(l, lid0, live, t57, x7, t58, t45);
						}
						let t59 = x12;
						x12 = x12.wrapping_add(1u32);
					}
					let t60 = splat64(x6 as usize as u64);
					let t61 = splat(1i32 as u32);
					i1795bd3a2d78c4bf(l, lid0, live, t60, x7, t61);
				}
				let t62 = splat(1u32);
				res = R([vbslq_u32(live[0], t62[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
			if any(&live) {
				let t63 = splat64(arg0 as usize as u64);
				let t64 = splat(x1);
				let t65 = splat64(x2 as usize as u64);
				let t66 = splat(x5);
				let t67 = i9f821c9e0220912e(l, lid0, live, t63, t64, t65, t1, t66);
				let t68 = core::mem::transmute::<R<1>, [u32; 8]>(live);
				for j in 0..8 { if t68[j] != 0 { core::ptr::copy(((t67.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)), ((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)) as *mut u8, 184); } }
				x14 = i8fb7ca1be2b8b898(l, lid0, live, x13.as_mut_ptr() as *const u8, 0u32);
				let mut t69 = live;
				loop {
					let t70 = splat(4294967295u32);
					let t71: R<1> = R([vcneq_u32(x14[0], t70[0])]);
					t69 = R([vandq_u32(t69[0], t71[0])]);
					if !any(&t69) { break; }
					let t72 = i0583c4d3ca82a96b(l, lid0, t69, arg0, x1, x14, x2, t1, x4);
					let t73: R<1> = R([vandq_u32(t69[0], t72[0])]);
					{
						let t74 = Z1;
						res = R([vbslq_u32(t73[0], t74[0], res[0])]);
						live = R([vbicq_u32(live[0], t73[0])]);
					}
					let t75: R<1> = R([vandq_u32(t69[0], live[0])]);
					x14 = i8fb7ca1be2b8b898(l, lid0, t75, x13.as_mut_ptr() as *const u8, 0u32);
					t69 = R([vandq_u32(t69[0], live[0])]);
				}
				if any(&live) {
					x15 = Z1;
					if ((x5) > (0u32)) {
						let t76 = splat64(arg0 as usize as u64);
						let t77 = splat(x1);
						let t78 = splat64(x2 as usize as u64);
						let t79 = splat(x5);
						let t80 = i9f821c9e0220912e(l, lid0, live, t76, t77, t78, t1, t79);
						let t81 = core::mem::transmute::<R<1>, [u32; 8]>(live);
						for j in 0..8 { if t81[j] != 0 { core::ptr::copy(((t80.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)), ((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)) as *mut u8, 184); } }
						x16 = i8fb7ca1be2b8b898(l, lid0, live, x13.as_mut_ptr() as *const u8, 0u32);
						let mut t82 = live;
						loop {
							let t83 = splat(4294967295u32);
							let t84: R<1> = R([vcneq_u32(x16[0], t83[0])]);
							t82 = R([vandq_u32(t82[0], t84[0])]);
							if !any(&t82) { break; }
							let t85 = i0583c4d3ca82a96b(l, lid0, t82, arg0, x1, x16, x2, t1, x5);
							let t86: R<1> = R([vandq_u32(t82[0], t85[0])]);
							if any(&t86) {
								if ((x6) != (((0u64) as u64 as usize as *const u8))) {
									x17 = 0u32;
									loop {
										if !(x17 < x4) { break; }
										let t87: R<1> = R([vaddq_u32(x7[0], x15[0])]);
										let t88 = splat64(arg0 as usize as u64);
										let t89 = splat(x1);
										let t90 = splat(x17);
										let t91 = i726eb9c947aab882(l, lid0, t86, t88, t89, x16, t90);
										let t92 = bits(&t86);
										if t92.count_ones() <= 2 {
											let t93 = core::mem::transmute::<R<1>, [u32; 8]>(t87);
											let t94 = core::mem::transmute::<R<2>, [u32; 16]>(t91);
											let mut t95 = t92;
											while t95 != 0 {
												let j = t95.trailing_zeros() as usize;
												t95 &= t95 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t93[j], x17, ((t94[8 + j] as u64) << 32 | t94[j] as u64) as i64);
											}
										} else {
											let t96 = splat64(x6 as usize as u64);
											let t97 = splat(x17);
											ieada0311f9031904(l, lid0, t86, t96, t87, t97, t91);
										}
										let t98 = x17;
										x17 = x17.wrapping_add(1u32);
									}
									let t99: R<1> = R([vaddq_u32(x7[0], x15[0])]);
									let t100 = splat64(x6 as usize as u64);
									let t101 = splat((-1i32) as u32);
									i1795bd3a2d78c4bf(l, lid0, t86, t100, t99, t101);
								}
								let t102 = x15;
								x15 = R([vsubq_u32(x15[0], t86[0])]);
							}
							let t103: R<1> = R([vandq_u32(t82[0], live[0])]);
							x16 = i8fb7ca1be2b8b898(l, lid0, t103, x13.as_mut_ptr() as *const u8, 0u32);
						}
					} else {
						x18 = 0u32;
						let t104: R<1>;
						let t105 = bits(&live);
						if t105.count_ones() <= 2 {
							let mut t106 = [0u32; 8];
							let mut t107 = t105;
							while t107 != 0 {
								let j = t107.trailing_zeros() as usize;
								t107 &= t107 - 1;
								let t108 = iccbc2e91b7e306fc(l, lid0, splat(u32::MAX), arg0, x1);
								t106[j] = t108;
							}
							t104 = core::mem::transmute::<[u32; 8], R<1>>(t106);
						} else {
							let t109 = iccbc2e91b7e306fc(l, lid0, live, arg0, x1);
							t104 = splat(t109);
						}
						x19 = t104;
						loop {
							let t110 = splat(x18);
							let t111: R<1> = R([vcltq_u32(t110[0], x19[0])]);
							let t112: R<1> = R([vandq_u32(t111[0], live[0])]);
							if !any(&t112) { break; }
							let t113 = ibe49fed8773dc5ad(l, lid0, live, arg0, x1, x18);
							let t114: R<1> = R([vandq_u32(live[0], t113[0])]);
							if any(&t114) {
								if ((x6) != (((0u64) as u64 as usize as *const u8))) {
									x20 = 0u32;
									loop {
										if !(x20 < x4) { break; }
										let t115: R<1> = R([vaddq_u32(x7[0], x15[0])]);
										let t116 = i6c77ecc72b3b2191(l, lid0, t114, arg0, x1, x18, x20);
										let t117 = bits(&t114);
										if t117.count_ones() <= 2 {
											let t118 = core::mem::transmute::<R<1>, [u32; 8]>(t115);
											let t119 = core::mem::transmute::<R<2>, [u32; 16]>(t116);
											let mut t120 = t117;
											while t120 != 0 {
												let j = t120.trailing_zeros() as usize;
												t120 &= t120 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t118[j], x20, ((t119[8 + j] as u64) << 32 | t119[j] as u64) as i64);
											}
										} else {
											let t121 = splat64(x6 as usize as u64);
											let t122 = splat(x20);
											ieada0311f9031904(l, lid0, t114, t121, t115, t122, t116);
										}
										let t123 = x20;
										x20 = x20.wrapping_add(1u32);
									}
									let t124: R<1> = R([vaddq_u32(x7[0], x15[0])]);
									let t125 = splat64(x6 as usize as u64);
									let t126 = splat((-1i32) as u32);
									i1795bd3a2d78c4bf(l, lid0, t114, t125, t124, t126);
								}
								let t127 = x15;
								x15 = R([vsubq_u32(x15[0], t114[0])]);
							}
							let t128 = x18;
							x18 = x18.wrapping_add(1u32);
						}
					}
					if ((x6) != (((0u64) as u64 as usize as *const u8))) {
						x21 = 0u32;
						loop {
							if !(x21 < x4) { break; }
							let t129: R<1> = R([vaddq_u32(x7[0], x15[0])]);
							let t130: R<2>;
							let t131 = bits(&live);
							if t131.count_ones() <= 2 {
								let mut t132 = [0u32; 16];
								let mut t133 = t131;
								while t133 != 0 {
									let j = t133.trailing_zeros() as usize;
									t133 &= t133 - 1;
									let t134 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32), x21);
									let t135: u64 = t134 as u64;
									t132[j] = t135 as u32;
									t132[8 + j] = (t135 >> 32) as u32;
								}
								t130 = core::mem::transmute::<[u32; 16], R<2>>(t132);
							} else {
								let t136 = splat64(x2 as usize as u64);
								let t137 = splat(x21);
								t130 = ida10d64194e4ab8c(l, lid0, live, t136, t1, t137);
							}
							let t138 = bits(&live);
							if t138.count_ones() <= 2 {
								let t139 = core::mem::transmute::<R<1>, [u32; 8]>(t129);
								let t140 = core::mem::transmute::<R<2>, [u32; 16]>(t130);
								let mut t141 = t138;
								while t141 != 0 {
									let j = t141.trailing_zeros() as usize;
									t141 &= t141 - 1;
									ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t139[j], x21, ((t140[8 + j] as u64) << 32 | t140[j] as u64) as i64);
								}
							} else {
								let t142 = splat64(x6 as usize as u64);
								let t143 = splat(x21);
								ieada0311f9031904(l, lid0, live, t142, t129, t143, t130);
							}
							let t144 = x21;
							x21 = x21.wrapping_add(1u32);
						}
						let t145: R<1> = R([vaddq_u32(x7[0], x15[0])]);
						let t146 = splat64(x6 as usize as u64);
						let t147 = splat(1i32 as u32);
						i1795bd3a2d78c4bf(l, lid0, live, t146, t145, t147);
					}
					let t148 = splat(1u32);
					let t149: R<1> = R([vaddq_u32(x15[0], t148[0])]);
					res = R([vbslq_u32(live[0], t149[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `semi_change_header_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6dea6191f6242a9(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `k0_pass_stmts_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6eebf827d033cf1(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let [mut x20, mut x26, mut x27_0, mut x27_4] = [Z1; 4];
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
		let t1 = Z1;
		let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<1>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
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
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = i57debe07090db760(l, lid0, splat(u32::MAX), arg0, arg2);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = iedeb8262966b3b5c(l, lid0, splat(u32::MAX), x16);
	x19 = i6874341529fc457a(l, lid0, splat(u32::MAX), x15, x18);
	let t15 = ifaeaa7447b81b56f(l, lid0, splat(u32::MAX), x18);
	let t16: u32;
	if ((x19) > (0u32)) {
		t16 = x19;
	} else {
		t16 = 1u32;
	}
	let t17 = ia847df80af381a4b(l, lid0, splat(u32::MAX), arg5, 2u32, t15.wrapping_add(40u32.wrapping_mul(t16)) as u64);
	if !(t17) {
		return;
	}
	let t18 = Z1;
	x20 = t18;
	x21 = 0u32;
	loop {
		if !(x21 < x13) { break; }
		let t19 = splat((x15.wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x21)) as u64) as usize) as *const u32).read_unaligned());
		x20 = R([vaddq_u32(x20[0], t19[0])]);
		let t20 = x21;
		x21 = x21.wrapping_add(1u32);
	}
	let t21 = i0f3d26cd9a417fea(l, lid0, arg0, x16, x17, x13);
	x23 = i8c2e34f872a36041(l, lid0, arg0, x16, x13);
	x24 = 0u32;
	loop {
		if !(x24 < x23) { break; }
		x25 = x9.wrapping_add(x24);
		let t22 = iota(x25);
		let t23 = splat(x23);
		let t24: R<1> = R([vcltq_u32(t22[0], t23[0])]);
		let mut t25: R<1> = t24;
		if any(&t24) {
			let t26: R<1>;
			let t27 = bits(&t24);
			if t27.count_ones() <= 2 {
				let mut t28 = [0u32; 8];
				let mut t29 = t27;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = i98e3ad2f343f8c34(l, lid0, t21.as_ptr(), x25.wrapping_add(j as u32));
					t28[j] = vgetq_lane_u32::<0>(t30[0]);
				}
				t26 = core::mem::transmute::<[u32; 8], R<1>>(t28);
			} else {
				t26 = ib5666a7e303404ca(l, lid0, t24, t21.as_ptr(), x25);
			}
			t25 = R([vbslq_u32(t24[0], t26[0], t25[0])]);
		}
		x26 = t25;
		let mut t31 = Z1;
		let t32: R<1> = R([vmvnq_u32(x26[0])]);
		{
			let t33 = splat(1u32);
			t31 = R([vbslq_u32(x26[0], t33[0], t31[0])]);
		}
		{
			t31 = R([vbslq_u32(t32[0], t18[0], t31[0])]);
		}
		let t34 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), t31, x9, x10, arg8);
		let t35 = iota(0u32);
		x27_0 = ld_u32((t34.as_ptr() as *const u8) as *const u8, t35, 8);
		x27_4 = ld_u32((t34.as_ptr() as *const u8).wrapping_add(4) as *const u8, t35, 8);
		{
			let t36: R<1>;
			let t37 = bits(&x26);
			if t37.count_ones() <= 2 {
				let mut t38 = [0u32; 8];
				let mut t39 = t37;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = ifaeaa7447b81b56f(l, lid0, splat(u32::MAX), x18);
					t38[j] = t40;
				}
				t36 = core::mem::transmute::<[u32; 8], R<1>>(t38);
			} else {
				let t41 = ifaeaa7447b81b56f(l, lid0, x26, x18);
				t36 = splat(t41);
			}
			let t42: R<1>;
			let t43 = bits(&x26);
			if t43.count_ones() <= 2 {
				let mut t44 = [0u32; 8];
				let mut t45 = t43;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i6874341529fc457a(l, lid0, splat(u32::MAX), x15, x18);
					t44[j] = t46;
				}
				t42 = core::mem::transmute::<[u32; 8], R<1>>(t44);
			} else {
				let t47 = i6874341529fc457a(l, lid0, x26, x15, x18);
				t42 = splat(t47);
			}
			let t48 = splat(32u32);
			let t49: R<1> = R([vmulq_u32(t48[0], t42[0])]);
			let t50: R<1> = R([vaddq_u32(t36[0], t49[0])]);
			let t51: R<1> = R([vaddq_u32(x20[0], x27_0[0])]);
			let t52 = splat(2u32);
			let t53: R<1> = R([vmulq_u32(t52[0], t51[0])]);
			let t54: R<1> = R([vaddq_u32(t53[0], t18[0])]);
			let t55 = splat(4u32);
			let t56: R<1> = R([vmulq_u32(t55[0], t54[0])]);
			let t57: R<1> = R([vaddq_u32(t50[0], t56[0])]);
			let t58 = splat(x13);
			let t59 = words1(t57);
			stj_u32(x26, t58, |j| (x15 as *mut u8).add(t59[j] as usize * 1));
			let t60: R<1>;
			let t61 = bits(&x26);
			if t61.count_ones() <= 2 {
				let mut t62 = [0u32; 8];
				let mut t63 = t61;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64 = ifaeaa7447b81b56f(l, lid0, splat(u32::MAX), x18);
					t62[j] = t64;
				}
				t60 = core::mem::transmute::<[u32; 8], R<1>>(t62);
			} else {
				let t65 = ifaeaa7447b81b56f(l, lid0, x26, x18);
				t60 = splat(t65);
			}
			let t66: R<1>;
			let t67 = bits(&x26);
			if t67.count_ones() <= 2 {
				let mut t68 = [0u32; 8];
				let mut t69 = t67;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70 = i6874341529fc457a(l, lid0, splat(u32::MAX), x15, x18);
					t68[j] = t70;
				}
				t66 = core::mem::transmute::<[u32; 8], R<1>>(t68);
			} else {
				let t71 = i6874341529fc457a(l, lid0, x26, x15, x18);
				t66 = splat(t71);
			}
			let t72: R<1> = R([vmulq_u32(t48[0], t66[0])]);
			let t73: R<1> = R([vaddq_u32(t60[0], t72[0])]);
			let t74: R<1> = R([vaddq_u32(x20[0], x27_0[0])]);
			let t75: R<1> = R([vmulq_u32(t52[0], t74[0])]);
			let t76 = splat(1u32);
			let t77: R<1> = R([vaddq_u32(t75[0], t76[0])]);
			let t78: R<1> = R([vmulq_u32(t55[0], t77[0])]);
			let t79: R<1> = R([vaddq_u32(t73[0], t78[0])]);
			let t80 = words1(t79);
			stj_u32(x26, t22, |j| (x15 as *mut u8).add(t80[j] as usize * 1));
		}
		x20 = R([vaddq_u32(x20[0], x27_4[0])]);
		x24 = x24.wrapping_add(x10);
	}
}

/// `wv_first`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib71a3bf84a354104(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if ((x1) == (1u32)) {
		res = splat(x2);
		return res;
	}
	if ((x1) == (2u32)) {
		res = i4340704f39043bdc(l, lid0, live, x0, x2);
		return res;
	}
	if ((x1) == (3u32)) {
		res = Z1;
		return res;
	}
	res = splat(4294967295u32);
	return res;
}

/// `sk_vlen`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib74f182592f6f703(l: &Launch, lid0: u32, k: R<1>, mut x0: u64) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 1u32;
	loop {
		if !(x0 >= 128u64) { break; }
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
		x0 = x0.wrapping_shr(7u64 as u32);
	}
	res = x1;
	return res;
}

/// `phase_bloom_clear`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib772f7f6ddff1bdd(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) {
	let mut live = splat(u32::MAX);
	let t0 = i05d2dbd38ed457a9(l, lid0, splat(u32::MAX), (x2.wrapping_add(220usize) as *const u32).read_unaligned());
	let t1 = ib4adb661bec0d8ed(l, lid0, splat(u32::MAX), x1, (x0.wrapping_add(16usize) as *const *const u8).read_unaligned(), t0, x3);
	(x1.wrapping_add((t1 as u64) as usize) as *mut u64).write_unaligned(0u64);
}

/// `change_rows_header_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib77afdb687ff451a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
		} else {
			let t10 = i43961c6d73e6846f(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = R([vbslq_u32(t3[0], t5[0], t4[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		if ((((((arg2.wrapping_add(56usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg2.wrapping_add(8usize) as *const u64).read_unaligned() as u32);
			i8173ce7b6f0c2fdd(l, lid0, live, t11, t12);
			let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t14 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t13, (t14.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `rr_counted`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib7b113c1d8f6cff5(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = id5600cd83245ccad(l, lid0, live, x0, x1);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4: R<1>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t8 = [0u32; 8];
			let mut t9 = t5;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i2b2f8c7926160f8b(l, lid0, splat(u32::MAX), ((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, t7[j]);
				t8[j] = vgetq_lane_u32::<0>(t10[0]);
			}
			t4 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			t4 = i5d05aeab48c00782(l, lid0, t2, x0, x1);
		}
		let t11 = splat(51u32);
		let t12: R<1> = R([vcltq_u32(t4[0], t11[0])]);
		t3 = R([vbslq_u32(t2[0], t12[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `sk_labelled`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib7c24f594b631e17(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ge64s(x0, splat64(0i64 as u64));
	let t1 = lt64(x0, splat64(4294967296u64));
	res = R([vandq_u32(t0[0], t1[0])]);
	return res;
}

/// `wave_source_count_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib7e5f30d98672554(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let [mut x13, mut x15] = [Z1; 2];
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
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
		} else {
			let t10 = i43961c6d73e6846f(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = R([vbslq_u32(t3[0], t5[0], t4[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i0d700bd18d5b9dc8(l, lid0, live, x11, t11, x12, x10, (arg2 as *const u32).read_unaligned(), 1u32);
		let t12 = splat(4294967295u32);
		let t13: R<1> = R([vceqq_u32(x13[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		{
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		if any(&live) {
			let t15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t16 = i0b6ac3606c4febd2(l, lid0, live, arg1, t15, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned());
			let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t18 = ibe1c73c5b682d9e7(l, lid0, live, x11, t17, t16.as_ptr(), x12, x10, x13);
			let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
			if any(&t19) {
				let t20: R<1>;
				let t21 = bits(&t19);
				if t21.count_ones() <= 2 {
					let mut t22 = [0u32; 8];
					let mut t23 = t21;
					while t23 != 0 {
						let j = t23.trailing_zeros() as usize;
						t23 &= t23 - 1;
						let t24 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x12, x10.wrapping_add(j as u32), 3u32);
						t22[j] = t24;
					}
					t20 = core::mem::transmute::<[u32; 8], R<1>>(t22);
				} else {
					let t25 = splat64(x12 as usize as u64);
					let t26 = splat(3u32);
					t20 = i5eb6b67aede8ef98(l, lid0, t19, t25, t0, t26);
				}
				let t27 = splat(268435456u32);
				let t28 = words1(t20);
				stj_u32(t19, t27, |j| (x12 as *mut u8).add(t28[j] as usize * 1));
				let t29: R<2>;
				let t30 = bits(&t19);
				if t30.count_ones() <= 2 {
					let mut t31 = [0u32; 16];
					let mut t32 = t30;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t34: u64 = t33 as usize as u64;
						t31[j] = t34 as u32;
						t31[8 + j] = (t34 >> 32) as u32;
					}
					t29 = core::mem::transmute::<[u32; 16], R<2>>(t31);
				} else {
					let t35 = i23fa898e87babca6(l, lid0, t19, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t29 = splat64(t35 as usize as u64);
				}
				ia4197ab82e416702(l, lid0, t19, t29, arg5, 5u32);
				live = R([vbicq_u32(live[0], t19[0])]);
			}
			if any(&live) {
				let t36 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t37 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t38 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t39 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t40 = splat64(0u64);
				let t41 = Z1;
				x15 = if3fa2d7b7c329736(l, lid0, live, arg0, x11, t36, t37, t38, t39, t16.as_ptr(), x12, x10, x13, 1u32, t40, t41);
				let t42 = splat(268435456u32);
				let t43: R<1> = R([vorrq_u32(t42[0], x15[0])]);
				let t44 = splat64(x12 as usize as u64);
				let t45 = splat(3u32);
				let t46 = i5eb6b67aede8ef98(l, lid0, live, t44, t0, t45);
				let t47 = words1(t46);
				stj_u32(live, t43, |j| (x12 as *mut u8).add(t47[j] as usize * 1));
			}
		}
	}
}

