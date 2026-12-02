//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `layer_part`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17ca2dbdc74675fe(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<1> {
	let [mut x2, mut x3, mut x4, mut x5] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 80);
	x2 = i802454d4e888592b(l, lid0, live, t2);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 80);
	x3 = i4ea0ba58beddf592(l, lid0, live, t4);
	x4 = x3;
	let mut t5 = live;
	loop {
		let t6: R<1> = R([vcltq_u32(x2[0], x3[0])]);
		t5 = R([vandq_u32(t5[0], t6[0])]);
		if !any(&t5) { break; }
		let t7: R<1> = R([vaddq_u32(x2[0], x3[0])]);
		x5 = R([vshlq_u32(t7[0], vdupq_n_s32(-1))]);
		let t8 = ix_on(t5, t0);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 80);
		let t10: R<2>;
		let t11 = bits(&t5);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(t9);
			let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
			let mut t14 = [0u32; 32];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j], 0u32);
				t14[j] = vgetq_lane_u32::<0>(t16[0]);
				t14[16 + j] = vgetq_lane_u32::<0>(t16[1]);
			}
			t10 = core::mem::transmute::<[u32; 32], R<2>>(t14);
		} else {
			let t17 = Z1;
			t10 = ifcc406ae282bdf4e(l, lid0, t5, t9, x5, t17);
		}
		let t18 = lt64s(t10, x1);
		let t19: R<1> = R([vandq_u32(t5[0], t18[0])]);
		{
			let t20 = splat(1u32);
			let t21: R<1> = R([vaddq_u32(x5[0], t20[0])]);
			x2 = R([vbslq_u32(t19[0], t21[0], x2[0])]);
		}
		let t22: R<1> = R([vbicq_u32(t5[0], t18[0])]);
		{
			x3 = R([vbslq_u32(t22[0], x5[0], x3[0])]);
		}
	}
	let t23: R<1> = R([vcltq_u32(x2[0], x4[0])]);
	let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
	let mut t25: R<1> = t23;
	if any(&t24) {
		let t26 = ix_on(t24, t0);
		let t27 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t26, 80);
		let t28: R<2>;
		let t29 = bits(&t24);
		if t29.count_ones() <= 2 {
			let t30 = core::mem::transmute::<R<2>, [u32; 32]>(t27);
			let t31 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t32 = [0u32; 32];
			let mut t33 = t29;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t30[16 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j], 0u32);
				t32[j] = vgetq_lane_u32::<0>(t34[0]);
				t32[16 + j] = vgetq_lane_u32::<0>(t34[1]);
			}
			t28 = core::mem::transmute::<[u32; 32], R<2>>(t32);
		} else {
			let t35 = Z1;
			t28 = ifcc406ae282bdf4e(l, lid0, t24, t27, x2, t35);
		}
		let t36 = eq64(t28, x1);
		t25 = R([vbslq_u32(t24[0], t36[0], t25[0])]);
	}
	let mut t37 = Z1;
	let t38: R<1> = R([vandq_u32(live[0], t25[0])]);
	let t39: R<1> = R([vbicq_u32(live[0], t25[0])]);
	{
		t37 = R([vbslq_u32(t38[0], x2[0], t37[0])]);
	}
	{
		let t40 = splat(4294967295u32);
		t37 = R([vbslq_u32(t39[0], t40[0], t37[0])]);
	}
	res = t37;
	return res;
}

/// `wv_xoutputs`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18000daa91dd572a(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<1>, x3: *const u8, x4: R<1>) -> R<1> {
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 40);
	x5 = ie3f59bb709e17b41(l, lid0, live, t2, x2);
	let t3 = splat(1u32);
	let t4: R<1> = R([vceqq_u32(x5[0], t3[0])]);
	let t5 = splat(2u32);
	let t6: R<1> = R([vceqq_u32(x5[0], t5[0])]);
	let t7: R<1> = R([vorrq_u32(t4[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	if any(&t8) {
		let t9 = ifd7126f56c9d5acd(l, lid0, t8, x0b, x0i, x2, 0i32 != 0, x3, x4);
		res = R([vbslq_u32(t8[0], t9[0], res[0])]);
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t10 = splat(7u32);
		let t11: R<1> = R([vceqq_u32(x5[0], t10[0])]);
		let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
		if any(&t12) {
			let t13 = i00fb5f74e25d2c10(l, lid0, t12, x0b, x0i, x1, x2);
			let mut t14 = Z1;
			let t15: R<1> = R([vandq_u32(t12[0], t13[0])]);
			let t16: R<1> = R([vbicq_u32(t12[0], t13[0])]);
			{
				t14 = R([vbslq_u32(t15[0], t3[0], t14[0])]);
			}
			{
				let t17 = Z1;
				t14 = R([vbslq_u32(t16[0], t17[0], t14[0])]);
			}
			x6 = R([vbslq_u32(t12[0], t14[0], x6[0])]);
		}
		let t18: R<1> = R([vbicq_u32(live[0], t11[0])]);
		if any(&t18) {
			let t19 = splat(3u32);
			let t20: R<1> = R([vceqq_u32(x5[0], t19[0])]);
			let t21 = splat(4u32);
			let t22: R<1> = R([vceqq_u32(x5[0], t21[0])]);
			let t23: R<1> = R([vorrq_u32(t20[0], t22[0])]);
			let t24: R<1> = R([vandq_u32(t18[0], t23[0])]);
			if any(&t24) {
				let t25 = Z1;
				let t26 = ifd7126f56c9d5acd(l, lid0, t24, x0b, x0i, x2, 1i32 != 0, 0u64 as u64 as usize as *const u8, t25);
				let t27: R<1> = R([vcgtq_u32(t26[0], t25[0])]);
				let t28 = ix_on(t24, t0);
				let t29 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t28, 40);
				let t30: R<1>;
				let t31 = bits(&t24);
				if t31.count_ones() <= 2 {
					let t32 = core::mem::transmute::<R<2>, [u32; 32]>(t29);
					let t33 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t34 = [0u32; 16];
					let mut t35 = t31;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						let t36 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t32[16 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8, t33[j]);
						t34[j] = if t36 { u32::MAX } else { 0 };
					}
					t30 = core::mem::transmute::<[u32; 16], R<1>>(t34);
				} else {
					t30 = i9b718872bf565273(l, lid0, t24, t29, x2);
				}
				let t37: R<1> = R([vshrq_n_u32::<31>(t27[0])]);
				let t38: R<1> = R([vshrq_n_u32::<31>(t30[0])]);
				let t39: R<1> = R([vcneq_u32(t37[0], t38[0])]);
				let mut t40 = Z1;
				let t41: R<1> = R([vandq_u32(t24[0], t39[0])]);
				let t42: R<1> = R([vbicq_u32(t24[0], t39[0])]);
				{
					t40 = R([vbslq_u32(t41[0], t3[0], t40[0])]);
				}
				{
					t40 = R([vbslq_u32(t42[0], t25[0], t40[0])]);
				}
				x6 = R([vbslq_u32(t24[0], t40[0], x6[0])]);
			}
			let t43: R<1> = R([vbicq_u32(t18[0], t23[0])]);
			if any(&t43) {
				let t44 = ix_on(t43, t0);
				let t45 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t44, 40);
				let t46: R<1>;
				let t47 = bits(&t43);
				if t47.count_ones() <= 2 {
					let t48 = core::mem::transmute::<R<2>, [u32; 32]>(t45);
					let t49 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t50 = [0u32; 16];
					let mut t51 = t47;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52 = i2eefbc2c77567abc(l, lid0, splat(u32::MAX), ((t48[16 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j]);
						t50[j] = t52;
					}
					t46 = core::mem::transmute::<[u32; 16], R<1>>(t50);
				} else {
					t46 = i1501218a68f73c85(l, lid0, t43, t45, x2);
				}
				let t53: R<1>;
				let t54 = bits(&t43);
				if t54.count_ones() <= 2 {
					let t55 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t56 = [0u32; 16];
					let mut t57 = t54;
					while t57 != 0 {
						let j = t57.trailing_zeros() as usize;
						t57 &= t57 - 1;
						let t58 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t55[j], 0u32);
						t56[j] = t58;
					}
					t53 = core::mem::transmute::<[u32; 16], R<1>>(t56);
				} else {
					let t59 = Z1;
					t53 = i76407ef7fb0397e1(l, lid0, t43, x2, t59);
				}
				let t60 = iff2a110739d4bf7a(l, lid0, t43, x0b, x0i, t53);
				let t61: R<1>;
				let t62 = bits(&t43);
				if t62.count_ones() <= 2 {
					let t63 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t64 = [0u32; 16];
					let mut t65 = t62;
					while t65 != 0 {
						let j = t65.trailing_zeros() as usize;
						t65 &= t65 - 1;
						let t66 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t63[j], 1u32);
						t64[j] = t66;
					}
					t61 = core::mem::transmute::<[u32; 16], R<1>>(t64);
				} else {
					t61 = i76407ef7fb0397e1(l, lid0, t43, x2, t3);
				}
				let t67 = iff2a110739d4bf7a(l, lid0, t43, x0b, x0i, t61);
				let t68: R<1>;
				let t69 = bits(&t43);
				if t69.count_ones() <= 2 {
					let t70 = core::mem::transmute::<R<1>, [u32; 16]>(t46);
					let t71 = core::mem::transmute::<R<2>, [u32; 32]>(t60);
					let t72 = core::mem::transmute::<R<2>, [u32; 32]>(t67);
					let mut t73 = [0u32; 16];
					let mut t74 = t69;
					while t74 != 0 {
						let j = t74.trailing_zeros() as usize;
						t74 &= t74 - 1;
						let t75 = i8228aa2bb06dde08(l, lid0, splat(u32::MAX), t70[j], ((t71[16 + j] as u64) << 32 | t71[j] as u64) as i64, ((t72[16 + j] as u64) << 32 | t72[j] as u64) as i64);
						t73[j] = if t75 { u32::MAX } else { 0 };
					}
					t68 = core::mem::transmute::<[u32; 16], R<1>>(t73);
				} else {
					t68 = i567d57b89b0971a2(l, lid0, t43, t46, t60, t67);
				}
				let mut t76 = Z1;
				let t77: R<1> = R([vandq_u32(t43[0], t68[0])]);
				let t78: R<1> = R([vbicq_u32(t43[0], t68[0])]);
				{
					t76 = R([vbslq_u32(t77[0], t3[0], t76[0])]);
				}
				{
					let t79 = Z1;
					t76 = R([vbslq_u32(t78[0], t79[0], t76[0])]);
				}
				x6 = R([vbslq_u32(t43[0], t76[0], x6[0])]);
			}
		}
		let t80: R<1> = R([vceqq_u32(x6[0], t3[0])]);
		let t81 = splat(if x3 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 });
		let t82: R<1> = R([vandq_u32(t80[0], t81[0])]);
		let t83: R<1> = R([vandq_u32(live[0], t82[0])]);
		if any(&t83) {
			let t84 = ix_on(t83, t0);
			let t85 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t84, 40);
			let t86 = ix_on(t83, t0);
			let t87 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t86, 40);
			let t88 = bits(&t83);
			if t88.count_ones() <= 2 {
				let t89 = core::mem::transmute::<R<2>, [u32; 32]>(t85);
				let t90 = core::mem::transmute::<R<1>, [u32; 16]>(t87);
				let t91 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut t92 = t88;
				while t92 != 0 {
					let j = t92.trailing_zeros() as usize;
					t92 &= t92 - 1;
					i98747490a51aa722(l, lid0, splat(u32::MAX), ((t89[16 + j] as u64) << 32 | t89[j] as u64) as usize as *const u8, t90[j], x3, t91[j], 1i32, 4294967295u32, 0u32);
				}
			} else {
				let t93 = splat(4294967295u32);
				let t94 = Z1;
				ib34899c41a35db44(l, lid0, t83, t85, t87, x3, x4, 1i32, t93, t94);
			}
		}
		res = R([vbslq_u32(live[0], x6[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_list`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18020c1d9e92c5db(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t2 = splat((x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4 = ix_on(live, t3);
	res = ld_u32(x0 as *const u8, t4, 1);
	return res;
}

/// `enc_slope`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i183e8f1f6f98dd0f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<2> {
	let mut x4 = Z1;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x3_0, mut x3_8] = [Z2; 9];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(2u32);
	let t1: R<1> = R([vcltq_u32(x2[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat64(0i64 as u64);
		res = R(core::array::from_fn(|r| vbslq_u32(t2[0], t3[r], res[r])));
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = i1e400aeec2aaaa2b(l, lid0, live, x1);
		let t5 = i1e400aeec2aaaa2b(l, lid0, live, x0);
		let t6 = i37750850ca7a666a(l, lid0, live, t4.as_ptr() as *const u8, 0u32, t5.as_ptr() as *const u8, 0u32);
		let t7 = iota(0u32);
		let t8 = ix_on(live, t7);
		x3_0 = ld_u64((t6.as_ptr() as *const u8) as *const u8, t8, 16);
		let t9 = ix_on(live, t7);
		x3_8 = ld_u64((t6.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 16);
		x4 = lt64s(x3_8, splat64(0i64 as u64));
		let t10 = i0c3af27f6c67a55e(l, lid0, live, 0i64);
		let mut t11 = [[0u8; 16]; 16];
		let t12 = core::mem::transmute::<R<2>, [u32; 32]>(x3_0);
		let t13 = core::mem::transmute::<R<2>, [u32; 32]>(x3_8);
		for j in 0..16 { (t11[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t12[16 + j] as u64) << 32 | t12[j] as u64); (t11[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t13[16 + j] as u64) << 32 | t13[j] as u64) as i64); }
		let t14 = ib29e4f83c8341f90(l, lid0, live, t10.as_ptr(), t11.as_ptr() as *const u8, 0u32);
		let mut t15 = [[0u8; 16]; 16];
		let t16 = core::mem::transmute::<R<2>, [u32; 32]>(x3_0);
		let t17 = core::mem::transmute::<R<2>, [u32; 32]>(x3_8);
		for j in 0..16 { (t15[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t16[16 + j] as u64) << 32 | t16[j] as u64); (t15[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t17[16 + j] as u64) << 32 | t17[j] as u64) as i64); }
		let t18 = ibd10874c239b7478(l, lid0, live, x4, t14.as_ptr() as *const u8, 0u32, t15.as_ptr() as *const u8, 0u32);
		let t19 = ix_on(live, t7);
		x3_0 = ld_u64((t18.as_ptr() as *const u8) as *const u8, t19, 16);
		let t20 = ix_on(live, t7);
		x3_8 = ld_u64((t18.as_ptr() as *const u8).wrapping_add(8) as *const u8, t20, 16);
		let t21 = splat(1u32);
		let t22: R<1> = R([vsubq_u32(x2[0], t21[0])]);
		x5 = cat_w(lo(t22), Z1);
		x6 = shl64(x3_0, 16u64 as u32);
		x7 = shr64(x3_0, 48u64 as u32);
		let (mut t23xl, mut t23xh, mut t23yl, mut t23yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
		vst1q_u32(t23xl.as_mut_ptr().add(0), x7[0]); vst1q_u32(t23xh.as_mut_ptr().add(0), x7[1]); vst1q_u32(t23yl.as_mut_ptr().add(0), x5[0]); vst1q_u32(t23yh.as_mut_ptr().add(0), x5[1]);
		for j in 0..16 { let q = (((t23xh[j] as u64) << 32 | t23xl[j] as u64) as u64).checked_rem(((t23yh[j] as u64) << 32 | t23yl[j] as u64) as u64).unwrap_or(0) as u64; t23xl[j] = q as u32; t23xh[j] = (q >> 32) as u32; }
		let t24: R<1> = R([vld1q_u32(t23xl.as_ptr().add(0))]);
		let t25: R<1> = R([vld1q_u32(t23xh.as_ptr().add(0))]);
		x8 = cat_w(t24, t25);
		let t26 = shl64(x8, 32u64 as u32);
		let t27 = shr64(x6, 32u64 as u32);
		x9 = t26 | t27;
		let (mut t28xl, mut t28xh, mut t28yl, mut t28yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
		vst1q_u32(t28xl.as_mut_ptr().add(0), x9[0]); vst1q_u32(t28xh.as_mut_ptr().add(0), x9[1]); vst1q_u32(t28yl.as_mut_ptr().add(0), x5[0]); vst1q_u32(t28yh.as_mut_ptr().add(0), x5[1]);
		for j in 0..16 { let q = (((t28xh[j] as u64) << 32 | t28xl[j] as u64) as u64).checked_div(((t28yh[j] as u64) << 32 | t28yl[j] as u64) as u64).unwrap_or(0) as u64; t28xl[j] = q as u32; t28xh[j] = (q >> 32) as u32; }
		let t29: R<1> = R([vld1q_u32(t28xl.as_ptr().add(0))]);
		let t30: R<1> = R([vld1q_u32(t28xh.as_ptr().add(0))]);
		x10 = cat_w(t29, t30);
		let (mut t31xl, mut t31xh, mut t31yl, mut t31yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
		vst1q_u32(t31xl.as_mut_ptr().add(0), x9[0]); vst1q_u32(t31xh.as_mut_ptr().add(0), x9[1]); vst1q_u32(t31yl.as_mut_ptr().add(0), x5[0]); vst1q_u32(t31yh.as_mut_ptr().add(0), x5[1]);
		for j in 0..16 { let q = (((t31xh[j] as u64) << 32 | t31xl[j] as u64) as u64).checked_rem(((t31yh[j] as u64) << 32 | t31yl[j] as u64) as u64).unwrap_or(0) as u64; t31xl[j] = q as u32; t31xh[j] = (q >> 32) as u32; }
		let t32: R<1> = R([vld1q_u32(t31xl.as_ptr().add(0))]);
		let t33: R<1> = R([vld1q_u32(t31xh.as_ptr().add(0))]);
		x8 = cat_w(t32, t33);
		let t34 = shl64(x8, 32u64 as u32);
		let t35 = splat(4294967295u32);
		let t36: R<1> = R([vandq_u32(x6[0], t35[0])]);
		x9 = t34 | cat_w(t36, Z1);
		let t37 = shl64(x10, 32u64 as u32);
		let (mut t38xl, mut t38xh, mut t38yl, mut t38yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
		vst1q_u32(t38xl.as_mut_ptr().add(0), x9[0]); vst1q_u32(t38xh.as_mut_ptr().add(0), x9[1]); vst1q_u32(t38yl.as_mut_ptr().add(0), x5[0]); vst1q_u32(t38yh.as_mut_ptr().add(0), x5[1]);
		for j in 0..16 { let q = (((t38xh[j] as u64) << 32 | t38xl[j] as u64) as u64).checked_div(((t38yh[j] as u64) << 32 | t38yl[j] as u64) as u64).unwrap_or(0) as u64; t38xl[j] = q as u32; t38xh[j] = (q >> 32) as u32; }
		let t39: R<1> = R([vld1q_u32(t38xl.as_ptr().add(0))]);
		let t40: R<1> = R([vld1q_u32(t38xh.as_ptr().add(0))]);
		let t41 = cat_w(t39, t40);
		x11 = t37 | t41;
		let mut t42 = Z2;
		let t43: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t44: R<1> = R([vbicq_u32(live[0], x4[0])]);
		{
			let t45 = splat64(0u64) - x11;
			t42 = R(core::array::from_fn(|r| vbslq_u32(t43[0], t45[r], t42[r])));
		}
		{
			t42 = R(core::array::from_fn(|r| vbslq_u32(t44[0], x11[r], t42[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t42[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `k0_walk`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1848b547424ee2e7(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let mut x20: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x21, mut x22] = [Z1; 16];
	let [mut x4, mut x8] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
	let t2: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	x4 = cat_w(lo(t4), hi(t4));
	let t5 = addrs_w(x4, live);
	let t6 = i8617aed69e46bb67(l, lid0, live, x4, x2);
	let t7 = splat(21u32);
	let t8: R<1> = R([vcneq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	if any(&t9) {
		let mut t10 = t9;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t10[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
			let t11 = splat(4u32);
			res = R([vbslq_u32(t10[0], t11[0], res[0])]);
			live = R([vbicq_u32(live[0], t10[0])]);
			t10 = R([vandq_u32(t10[0], live[0])]);
			if any(&t10) {
				let t12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t10 = R([vandq_u32(t10[0], t12[0])]);
			}
			if !any(&t10) { break; }
		}
	}
	if any(&live) {
		let t13 = splat(4294967295u32);
		x5 = t13;
		let t14 = Z1;
		x6 = t14;
		let t15: R<1>;
		let t16 = bits(&live);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
			let t18 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t19 = [0u32; 16];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = if9959241832f8d67(l, lid0, splat(u32::MAX), ((t17[16 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j]);
				t19[j] = vgetq_lane_u32::<0>(t21[0]);
			}
			t15 = core::mem::transmute::<[u32; 16], R<1>>(t19);
		} else {
			t15 = i01db6121af90ccc3(l, lid0, live, x4, x2);
		}
		x7 = t15;
		let mut t22 = live;
		loop {
			let t23: R<1> = R([vcneq_u32(x7[0], t13[0])]);
			t22 = R([vandq_u32(t22[0], t23[0])]);
			if !any(&t22) { break; }
			let t24: R<1>;
			let t25 = bits(&t22);
			if t25.count_ones() <= 2 {
				let t26 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
				let t27 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t28 = [0u32; 16];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = i0b136280c447bdd3(l, lid0, splat(u32::MAX), ((t26[16 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = vgetq_lane_u32::<0>(t30[0]);
				}
				t24 = core::mem::transmute::<[u32; 16], R<1>>(t28);
			} else {
				t24 = i2ff77367b1c1ed89(l, lid0, t22, x4, x7);
			}
			let t31 = splat(26u32);
			let t32: R<1> = R([vceqq_u32(t24[0], t31[0])]);
			let t33: R<1> = R([vandq_u32(t22[0], t32[0])]);
			{
				let t34: R<1> = R([vceqq_u32(x6[0], t14[0])]);
				let mut t35 = Z1;
				let t36: R<1> = R([vandq_u32(t33[0], t34[0])]);
				let t37: R<1> = R([vbicq_u32(t33[0], t34[0])]);
				{
					t35 = R([vbslq_u32(t36[0], x7[0], t35[0])]);
				}
				{
					t35 = R([vbslq_u32(t37[0], x5[0], t35[0])]);
				}
				x5 = R([vbslq_u32(t33[0], t35[0], x5[0])]);
				let t38 = x6;
				x6 = R([vsubq_u32(x6[0], t33[0])]);
			}
			let t39: R<1> = R([vandq_u32(t22[0], live[0])]);
			let t40: R<1>;
			let t41 = bits(&t39);
			if t41.count_ones() <= 2 {
				let t42 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
				let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let t44 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t45 = [0u32; 16];
				let mut t46 = t41;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = if81dc6c6a4f55747(l, lid0, splat(u32::MAX), ((t42[16 + j] as u64) << 32 | t42[j] as u64) as usize as *const u8, t43[j], t44[j]);
					t45[j] = vgetq_lane_u32::<0>(t47[0]);
				}
				t40 = core::mem::transmute::<[u32; 16], R<1>>(t45);
			} else {
				t40 = i9aa1d53949db50ef(l, lid0, t39, x4, x2, x7);
			}
			x7 = t40;
		}
		let t48 = splat(1u32);
		let t49: R<1> = R([vcneq_u32(x6[0], t48[0])]);
		let t50: R<1> = R([vandq_u32(live[0], t49[0])]);
		if any(&t50) {
			let mut t51 = t50;
			loop {
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t51[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
				let t52 = splat(5u32);
				res = R([vbslq_u32(t51[0], t52[0], res[0])]);
				live = R([vbicq_u32(live[0], t51[0])]);
				t51 = R([vandq_u32(t51[0], live[0])]);
				if any(&t51) {
					let t53 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t51 = R([vandq_u32(t51[0], t53[0])]);
				}
				if !any(&t51) { break; }
			}
		}
		if any(&live) {
			let t54: R<1>;
			let t55 = bits(&live);
			if t55.count_ones() <= 2 {
				let t56 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
				let t57 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t58 = [0u32; 16];
				let mut t59 = t55;
				while t59 != 0 {
					let j = t59.trailing_zeros() as usize;
					t59 &= t59 - 1;
					let t60 = ie31ab69257be1706(l, lid0, splat(u32::MAX), ((t56[16 + j] as u64) << 32 | t56[j] as u64) as usize as *const u8, t57[j], 29u32);
					t58[j] = vgetq_lane_u32::<0>(t60[0]);
				}
				t54 = core::mem::transmute::<[u32; 16], R<1>>(t58);
			} else {
				t54 = ie4743477d8f67540(l, lid0, live, x4, x5, 29u32);
			}
			let t61: R<1> = R([vcneq_u32(t54[0], t13[0])]);
			let t62: R<1> = R([vandq_u32(live[0], t61[0])]);
			if any(&t62) {
				let mut t63 = t62;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t63[0], x5[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
					let t64 = splat(6u32);
					res = R([vbslq_u32(t63[0], t64[0], res[0])]);
					live = R([vbicq_u32(live[0], t63[0])]);
					t63 = R([vandq_u32(t63[0], live[0])]);
					if any(&t63) {
						let t65 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t63 = R([vandq_u32(t63[0], t65[0])]);
					}
					if !any(&t63) { break; }
				}
			}
			if any(&live) {
				let t66: R<1>;
				let t67 = bits(&live);
				if t67.count_ones() <= 2 {
					let t68 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
					let t69 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t70 = [0u32; 16];
					let mut t71 = t67;
					while t71 != 0 {
						let j = t71.trailing_zeros() as usize;
						t71 &= t71 - 1;
						let t72 = ie31ab69257be1706(l, lid0, splat(u32::MAX), ((t68[16 + j] as u64) << 32 | t68[j] as u64) as usize as *const u8, t69[j], 28u32);
						t70[j] = vgetq_lane_u32::<0>(t72[0]);
					}
					t66 = core::mem::transmute::<[u32; 16], R<1>>(t70);
				} else {
					t66 = ie4743477d8f67540(l, lid0, live, x4, x2, 28u32);
				}
				let t73: R<1> = R([vcneq_u32(t66[0], t13[0])]);
				let t74: R<1> = R([vandq_u32(live[0], t73[0])]);
				if any(&t74) {
					let mut t75 = t74;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t75[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
						let t76 = splat(7u32);
						res = R([vbslq_u32(t75[0], t76[0], res[0])]);
						live = R([vbicq_u32(live[0], t75[0])]);
						t75 = R([vandq_u32(t75[0], live[0])]);
						if any(&t75) {
							let t77 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t75 = R([vandq_u32(t75[0], t77[0])]);
						}
						if !any(&t75) { break; }
					}
				}
				if any(&live) {
					let mut t78 = live;
					loop {
						x9 = id094901ab8849f23(l, lid0, t78, x0b, x0i, x5, &mut x8, &mut (*x3));
						let t79: R<1> = R([vcneq_u32(x9[0], t13[0])]);
						let t80: R<1> = R([vandq_u32(t78[0], t79[0])]);
						{
							res = R([vbslq_u32(t80[0], x9[0], res[0])]);
							live = R([vbicq_u32(live[0], t80[0])]);
						}
						t78 = R([vandq_u32(t78[0], live[0])]);
						if any(&t78) {
							let t81 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t78 = R([vandq_u32(t78[0], t81[0])]);
						}
						if !any(&t78) { break; }
					}
					if any(&live) {
						let t82 = ix_on(live, t0);
						let t83 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t82, 200);
						let t84 = cat_w(lo(x2), Z1);
						let t85 = splat64(0i64 as u64);
						i84c3530f13082068(l, lid0, live, x1b, x1i, 0u32, t83, t84, x8, 0i64, t85, t85);
						let t86: R<1>;
						let t87 = bits(&live);
						if t87.count_ones() <= 2 {
							let t88 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
							let t89 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
							let mut t90 = [0u32; 16];
							let mut t91 = t87;
							while t91 != 0 {
								let j = t91.trailing_zeros() as usize;
								t91 &= t91 - 1;
								let t92 = ie31ab69257be1706(l, lid0, splat(u32::MAX), ((t88[16 + j] as u64) << 32 | t88[j] as u64) as usize as *const u8, t89[j], 30u32);
								t90[j] = vgetq_lane_u32::<0>(t92[0]);
							}
							t86 = core::mem::transmute::<[u32; 16], R<1>>(t90);
						} else {
							t86 = ie4743477d8f67540(l, lid0, live, x4, x5, 30u32);
						}
						x10 = t86;
						let t93: R<1> = R([vcneq_u32(x10[0], t13[0])]);
						let t94: R<1> = R([vandq_u32(live[0], t93[0])]);
						if any(&t94) {
							let mut t95 = t94;
							loop {
								let t96 = splat((-1i32) as u32);
								x11 = i92d4083ef203d264(l, lid0, t95, x0b, x0i, x1b, x1i, x2, t96, x10, &mut (*x3));
								let t97: R<1> = R([vcneq_u32(x11[0], t13[0])]);
								let t98: R<1> = R([vandq_u32(t95[0], t97[0])]);
								{
									res = R([vbslq_u32(t98[0], x11[0], res[0])]);
									live = R([vbicq_u32(live[0], t98[0])]);
								}
								t95 = R([vandq_u32(t95[0], live[0])]);
								if any(&t95) {
									let t99 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									t95 = R([vandq_u32(t95[0], t99[0])]);
								}
								if !any(&t95) { break; }
							}
						}
						if any(&live) {
							let t100: R<1>;
							let t101 = bits(&live);
							if t101.count_ones() <= 2 {
								let t102 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
								let t103 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
								let mut t104 = [0u32; 16];
								let mut t105 = t101;
								while t105 != 0 {
									let j = t105.trailing_zeros() as usize;
									t105 &= t105 - 1;
									let t106 = ie31ab69257be1706(l, lid0, splat(u32::MAX), ((t102[16 + j] as u64) << 32 | t102[j] as u64) as usize as *const u8, t103[j], 27u32);
									t104[j] = vgetq_lane_u32::<0>(t106[0]);
								}
								t100 = core::mem::transmute::<[u32; 16], R<1>>(t104);
							} else {
								t100 = ie4743477d8f67540(l, lid0, live, x4, x2, 27u32);
							}
							x12 = t100;
							let t107: R<1> = R([vceqq_u32(x12[0], t13[0])]);
							let t108: R<1> = R([vandq_u32(live[0], t107[0])]);
							{
								res = R([vbslq_u32(t108[0], t13[0], res[0])]);
								live = R([vbicq_u32(live[0], t108[0])]);
							}
							if any(&live) {
								let t109: R<1>;
								let t110 = bits(&live);
								if t110.count_ones() <= 2 {
									let t111 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
									let t112 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
									let mut t113 = [0u32; 16];
									let mut t114 = t110;
									while t114 != 0 {
										let j = t114.trailing_zeros() as usize;
										t114 &= t114 - 1;
										let t115 = ic53750207a546cbd(l, lid0, splat(u32::MAX), ((t111[16 + j] as u64) << 32 | t111[j] as u64) as usize as *const u8, t112[j]);
										t113[j] = vgetq_lane_u32::<0>(t115[0]);
									}
									t109 = core::mem::transmute::<[u32; 16], R<1>>(t113);
								} else {
									t109 = i8617aed69e46bb67(l, lid0, live, x4, x12);
								}
								let t116 = splat(23u32);
								let t117: R<1> = R([vcneq_u32(t109[0], t116[0])]);
								let t118: R<1> = R([vandq_u32(live[0], t117[0])]);
								if any(&t118) {
									let mut t119 = t118;
									loop {
										(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t119[0], x12[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
										let t120 = splat(8u32);
										res = R([vbslq_u32(t119[0], t120[0], res[0])]);
										live = R([vbicq_u32(live[0], t119[0])]);
										t119 = R([vandq_u32(t119[0], live[0])]);
										if any(&t119) {
											let t121 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t119 = R([vandq_u32(t119[0], t121[0])]);
										}
										if !any(&t119) { break; }
									}
								}
								if any(&live) {
									x13 = splat(0i32 as u32);
									let t122: R<1>;
									let t123 = bits(&live);
									if t123.count_ones() <= 2 {
										let t124 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
										let t125 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
										let mut t126 = [0u32; 16];
										let mut t127 = t123;
										while t127 != 0 {
											let j = t127.trailing_zeros() as usize;
											t127 &= t127 - 1;
											let t128 = if9959241832f8d67(l, lid0, splat(u32::MAX), ((t124[16 + j] as u64) << 32 | t124[j] as u64) as usize as *const u8, t125[j]);
											t126[j] = vgetq_lane_u32::<0>(t128[0]);
										}
										t122 = core::mem::transmute::<[u32; 16], R<1>>(t126);
									} else {
										t122 = i01db6121af90ccc3(l, lid0, live, x4, x12);
									}
									x14 = t122;
									let mut t129 = live;
									loop {
										let t130: R<1> = R([vcneq_u32(x14[0], t13[0])]);
										t129 = R([vandq_u32(t129[0], t130[0])]);
										if !any(&t129) { break; }
										let mut t131 = Z1;
										let t132: R<1>;
										let t133 = bits(&t129);
										if t133.count_ones() <= 2 {
											let t134 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
											let t135 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
											let mut t136 = [0u32; 16];
											let mut t137 = t133;
											while t137 != 0 {
												let j = t137.trailing_zeros() as usize;
												t137 &= t137 - 1;
												let t138 = i44cc0483fd77e7fd(l, lid0, splat(u32::MAX), ((t134[16 + j] as u64) << 32 | t134[j] as u64) as usize as *const u8, t135[j]);
												t136[j] = vgetq_lane_u32::<0>(t138[0]);
											}
											t132 = core::mem::transmute::<[u32; 16], R<1>>(t136);
										} else {
											t132 = i84ba200539be6069(l, lid0, t129, x4, x14);
										}
										let t139: R<1> = R([vmvnq_u32(t132[0])]);
										let t140: R<1> = R([vandq_u32(t129[0], t139[0])]);
										if any(&t140) {
											t131 = R([vorrq_u32(t131[0], t140[0])]);
										}
										let t141: R<1> = R([vbicq_u32(vandq_u32(t129[0], live[0]), t131[0])]);
										if any(&t141) {
											let t142: R<1>;
											let t143 = bits(&t141);
											if t143.count_ones() <= 2 {
												let t144 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
												let t145 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
												let mut t146 = [0u32; 16];
												let mut t147 = t143;
												while t147 != 0 {
													let j = t147.trailing_zeros() as usize;
													t147 &= t147 - 1;
													let t148 = ic53750207a546cbd(l, lid0, splat(u32::MAX), ((t144[16 + j] as u64) << 32 | t144[j] as u64) as usize as *const u8, t145[j]);
													t146[j] = vgetq_lane_u32::<0>(t148[0]);
												}
												t142 = core::mem::transmute::<[u32; 16], R<1>>(t146);
											} else {
												t142 = i8617aed69e46bb67(l, lid0, t141, x4, x14);
											}
											x15 = t142;
											let t149 = splat(25u32);
											let t150: R<1> = R([vceqq_u32(x15[0], t149[0])]);
											let t151: R<1> = R([vandq_u32(t141[0], t150[0])]);
											if any(&t151) {
												let mut t152 = t151;
												loop {
													let t153 = ix_on(t152, t0);
													let t154 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t153, 200);
													x16 = i0d27e34ebbb0f17d(l, lid0, t152, x0b, x0i, x1b, x1i, x2, x13, t154, x14, &mut (*x3));
													let t155: R<1> = R([vcneq_u32(x16[0], t13[0])]);
													let t156: R<1> = R([vandq_u32(t152[0], t155[0])]);
													{
														res = R([vbslq_u32(t156[0], x16[0], res[0])]);
														live = R([vbicq_u32(live[0], t156[0])]);
													}
													t152 = R([vandq_u32(t152[0], live[0])]);
													if any(&t152) {
														let t157 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t152 = R([vandq_u32(t152[0], t157[0])]);
													}
													if !any(&t152) { break; }
												}
											}
											let t158: R<1> = R([vbicq_u32(t141[0], t150[0])]);
											if any(&t158) {
												let t159 = splat(26u32);
												let t160: R<1> = R([vceqq_u32(x15[0], t159[0])]);
												let t161: R<1> = R([vandq_u32(t158[0], t160[0])]);
												if any(&t161) {
													let t162: R<1>;
													let t163 = bits(&t161);
													if t163.count_ones() <= 2 {
														let t164 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
														let t165 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
														let mut t166 = [0u32; 16];
														let mut t167 = t163;
														while t167 != 0 {
															let j = t167.trailing_zeros() as usize;
															t167 &= t167 - 1;
															let t168 = ie31ab69257be1706(l, lid0, splat(u32::MAX), ((t164[16 + j] as u64) << 32 | t164[j] as u64) as usize as *const u8, t165[j], 33u32);
															t166[j] = vgetq_lane_u32::<0>(t168[0]);
														}
														t162 = core::mem::transmute::<[u32; 16], R<1>>(t166);
													} else {
														t162 = ie4743477d8f67540(l, lid0, t161, x4, x14, 33u32);
													}
													x17 = t162;
													let t169: R<1> = R([vceqq_u32(x17[0], t13[0])]);
													let t170: R<1> = R([vandq_u32(t161[0], t169[0])]);
													if any(&t170) {
														let mut t171 = t170;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t171[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
															let t172 = splat(9u32);
															res = R([vbslq_u32(t171[0], t172[0], res[0])]);
															live = R([vbicq_u32(live[0], t171[0])]);
															t171 = R([vandq_u32(t171[0], live[0])]);
															if any(&t171) {
																let t173 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t171 = R([vandq_u32(t171[0], t173[0])]);
															}
															if !any(&t171) { break; }
														}
													}
													let t174: R<1> = R([vbicq_u32(vandq_u32(t161[0], live[0]), t131[0])]);
													if any(&t174) {
														let t175: R<1>;
														let t176 = bits(&t174);
														if t176.count_ones() <= 2 {
															let t177 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
															let t178 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
															let mut t179 = [0u32; 16];
															let mut t180 = t176;
															while t180 != 0 {
																let j = t180.trailing_zeros() as usize;
																t180 &= t180 - 1;
																let t181 = ic53750207a546cbd(l, lid0, splat(u32::MAX), ((t177[16 + j] as u64) << 32 | t177[j] as u64) as usize as *const u8, t178[j]);
																t179[j] = vgetq_lane_u32::<0>(t181[0]);
															}
															t175 = core::mem::transmute::<[u32; 16], R<1>>(t179);
														} else {
															t175 = i8617aed69e46bb67(l, lid0, t174, x4, x17);
														}
														let t182: R<1> = R([vcneq_u32(t175[0], t149[0])]);
														let t183: R<1> = R([vandq_u32(t174[0], t182[0])]);
														if any(&t183) {
															let mut t184 = t183;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t184[0], x17[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																let t185 = splat(10u32);
																res = R([vbslq_u32(t184[0], t185[0], res[0])]);
																live = R([vbicq_u32(live[0], t184[0])]);
																t184 = R([vandq_u32(t184[0], live[0])]);
																if any(&t184) {
																	let t186 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t184 = R([vandq_u32(t184[0], t186[0])]);
																}
																if !any(&t184) { break; }
															}
														}
														let t187: R<1> = R([vbicq_u32(vandq_u32(t174[0], live[0]), t131[0])]);
														if any(&t187) {
															let mut t188 = t187;
															loop {
																let t189 = ix_on(t188, t0);
																let t190 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t189, 200);
																x18 = i0d27e34ebbb0f17d(l, lid0, t188, x0b, x0i, x1b, x1i, x2, x13, t190, x17, &mut (*x3));
																let t191: R<1> = R([vcneq_u32(x18[0], t13[0])]);
																let t192: R<1> = R([vandq_u32(t188[0], t191[0])]);
																{
																	res = R([vbslq_u32(t192[0], x18[0], res[0])]);
																	live = R([vbicq_u32(live[0], t192[0])]);
																}
																t188 = R([vandq_u32(t188[0], live[0])]);
																if any(&t188) {
																	let t193 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t188 = R([vandq_u32(t188[0], t193[0])]);
																}
																if !any(&t188) { break; }
															}
														}
													}
												}
												let t194: R<1> = R([vbicq_u32(t158[0], t160[0])]);
												if any(&t194) {
													let t195 = splat(27u32);
													let t196: R<1> = R([vceqq_u32(x15[0], t195[0])]);
													let t197: R<1> = R([vandq_u32(t194[0], t196[0])]);
													if any(&t197) {
														let t198: R<1>;
														let t199 = bits(&t197);
														if t199.count_ones() <= 2 {
															let t200 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
															let t201 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
															let mut t202 = [0u32; 16];
															let mut t203 = t199;
															while t203 != 0 {
																let j = t203.trailing_zeros() as usize;
																t203 &= t203 - 1;
																let t204 = ie31ab69257be1706(l, lid0, splat(u32::MAX), ((t200[16 + j] as u64) << 32 | t200[j] as u64) as usize as *const u8, t201[j], 35u32);
																t202[j] = vgetq_lane_u32::<0>(t204[0]);
															}
															t198 = core::mem::transmute::<[u32; 16], R<1>>(t202);
														} else {
															t198 = ie4743477d8f67540(l, lid0, t197, x4, x14, 35u32);
														}
														x19 = t198;
														let t205: R<1> = R([vceqq_u32(x19[0], t13[0])]);
														let t206: R<1> = R([vandq_u32(t197[0], t205[0])]);
														if any(&t206) {
															let mut t207 = t206;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t207[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																let t208 = splat(11u32);
																res = R([vbslq_u32(t207[0], t208[0], res[0])]);
																live = R([vbicq_u32(live[0], t207[0])]);
																t207 = R([vandq_u32(t207[0], live[0])]);
																if any(&t207) {
																	let t209 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t207 = R([vandq_u32(t207[0], t209[0])]);
																}
																if !any(&t207) { break; }
															}
														}
														let t210: R<1> = R([vbicq_u32(vandq_u32(t197[0], live[0]), t131[0])]);
														if any(&t210) {
															let t211 = ix_on(t210, t0);
															let t212 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t211, 200);
															let t213 = sx64(x13);
															let t214 = ix_on(t210, t0);
															let t215 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t214, 200);
															let t216: R<2>;
															let t217 = bits(&t210);
															if t217.count_ones() <= 2 {
																let t218 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
																let mut t219 = [0u32; 32];
																let mut t220 = t217;
																while t220 != 0 {
																	let j = t220.trailing_zeros() as usize;
																	t220 &= t220 - 1;
																	let t221 = icd45087a90455ab4(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t218[j]);
																	let t222: u64 = t221 as u64;
																	t219[j] = t222 as u32;
																	t219[16 + j] = (t222 >> 32) as u32;
																}
																t216 = core::mem::transmute::<[u32; 32], R<2>>(t219);
															} else {
																t216 = ic5da7aa68a294e57(l, lid0, t210, x0b, x0i, x19);
															}
															let t223 = cat_w(lo(x2), Z1);
															i84c3530f13082068(l, lid0, t210, x1b, x1i, 1u32, t212, t223, t213, (-1i32) as i64, t215, t216);
															x20 = 0u32;
															let mut t224 = t210;
															loop {
																let t225 = splat(if x20 < 2u32 { u32::MAX } else { 0 });
																t224 = R([vandq_u32(t224[0], t225[0])]);
																if !any(&t224) { break; }
																let t226: u32;
																if ((x20) == (0u32)) {
																	t226 = 34u32;
																} else {
																	t226 = 36u32;
																}
																let t227: R<1>;
																let t228 = bits(&t224);
																if t228.count_ones() <= 2 {
																	let t229 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
																	let t230 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
																	let mut t231 = [0u32; 16];
																	let mut t232 = t228;
																	while t232 != 0 {
																		let j = t232.trailing_zeros() as usize;
																		t232 &= t232 - 1;
																		let t233 = ie31ab69257be1706(l, lid0, splat(u32::MAX), ((t229[16 + j] as u64) << 32 | t229[j] as u64) as usize as *const u8, t230[j], t226);
																		t231[j] = vgetq_lane_u32::<0>(t233[0]);
																	}
																	t227 = core::mem::transmute::<[u32; 16], R<1>>(t231);
																} else {
																	t227 = ie4743477d8f67540(l, lid0, t224, x4, x14, t226);
																}
																x21 = t227;
																let t234: R<1> = R([vceqq_u32(x21[0], t13[0])]);
																let t235: R<1> = R([vandq_u32(t224[0], t234[0])]);
																if any(&t235) {
																	let mut t236 = t235;
																	loop {
																		(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t236[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																		let t237 = splat(12u32);
																		res = R([vbslq_u32(t236[0], t237[0], res[0])]);
																		live = R([vbicq_u32(live[0], t236[0])]);
																		t236 = R([vandq_u32(t236[0], live[0])]);
																		if any(&t236) {
																			let t238 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t236 = R([vandq_u32(t236[0], t238[0])]);
																		}
																		if !any(&t236) { break; }
																	}
																}
																let t239: R<1> = R([vandq_u32(t224[0], live[0])]);
																if any(&t239) {
																	let t240 = ix_on(t239, t0);
																	let t241 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t240, 200);
																	let t242 = sx64(x13);
																	let t243 = cat_w(lo(x2), Z1);
																	let t244 = splat64((x20 as i64) as u64);
																	let t245 = cat_w(lo(x21), Z1);
																	i84c3530f13082068(l, lid0, t239, x1b, x1i, 2u32, t241, t243, t242, (-1i32) as i64, t244, t245);
																	let mut t246 = t239;
																	loop {
																		x22 = id870e2e8787cdbdc(l, lid0, t246, x0b, x0i, x1b, x1i, x21, &mut (*x3));
																		let t247: R<1> = R([vcneq_u32(x22[0], t13[0])]);
																		let t248: R<1> = R([vandq_u32(t246[0], t247[0])]);
																		{
																			res = R([vbslq_u32(t248[0], x22[0], res[0])]);
																			live = R([vbicq_u32(live[0], t248[0])]);
																		}
																		t246 = R([vandq_u32(t246[0], live[0])]);
																		if any(&t246) {
																			let t249 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t246 = R([vandq_u32(t246[0], t249[0])]);
																		}
																		if !any(&t246) { break; }
																	}
																}
																let t250: R<1> = R([vandq_u32(t224[0], live[0])]);
																let t251 = x20;
																x20 = x20.wrapping_add(1u32);
																t224 = R([vandq_u32(t224[0], live[0])]);
															}
														}
													}
													let t252: R<1> = R([vbicq_u32(t194[0], t196[0])]);
													if any(&t252) {
														let mut t253 = t252;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t253[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
															let t254 = splat(13u32);
															res = R([vbslq_u32(t253[0], t254[0], res[0])]);
															live = R([vbicq_u32(live[0], t253[0])]);
															t253 = R([vandq_u32(t253[0], live[0])]);
															if any(&t253) {
																let t255 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t253 = R([vandq_u32(t253[0], t255[0])]);
															}
															if !any(&t253) { break; }
														}
													}
												}
											}
											let t256: R<1> = R([vbicq_u32(vandq_u32(t141[0], live[0]), t131[0])]);
											if any(&t256) {
												let t257 = x13;
												x13 = R([vsubq_u32(x13[0], t256[0])]);
											}
										}
										let t258: R<1> = R([vandq_u32(t129[0], live[0])]);
										let t259: R<1>;
										let t260 = bits(&t258);
										if t260.count_ones() <= 2 {
											let t261 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
											let t262 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
											let t263 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
											let mut t264 = [0u32; 16];
											let mut t265 = t260;
											while t265 != 0 {
												let j = t265.trailing_zeros() as usize;
												t265 &= t265 - 1;
												let t266 = if81dc6c6a4f55747(l, lid0, splat(u32::MAX), ((t261[16 + j] as u64) << 32 | t261[j] as u64) as usize as *const u8, t262[j], t263[j]);
												t264[j] = vgetq_lane_u32::<0>(t266[0]);
											}
											t259 = core::mem::transmute::<[u32; 16], R<1>>(t264);
										} else {
											t259 = i9aa1d53949db50ef(l, lid0, t258, x4, x12, x14);
										}
										x14 = R([vbslq_u32(t258[0], t259[0], x14[0])]);
										t129 = R([vandq_u32(t129[0], live[0])]);
									}
									if any(&live) {
										res = R([vbslq_u32(live[0], t13[0], res[0])]);
										live = R([vbicq_u32(live[0], live[0])]);
									}
								}
							}
						}
					}
				}
			}
		}
	}
	res
}

/// `ukl_ld_window`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18532676ed254490(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: u32) -> R<2> {
	let mut x4 = Z1;
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		let t0 = x0 + x1;
		res = lda_u64(t0, live);
		return res;
	}
	if ((x2) == (4u32)) {
		let t1 = x0 + x1;
		let t2 = lda_u32(t1, live);
		res = cat_w(lo(t2), Z1);
		return res;
	}
	if ((x2) == (2u32)) {
		let t3 = x0 + x1;
		let t4 = lda_u16(t3, live);
		res = cat_w(lo(t4), Z1);
		return res;
	}
	if ((x2) == (1u32)) {
		let t5 = x0 + x1;
		let t6 = lda_u8(t5, live);
		res = cat_w(lo(t6), Z1);
		return res;
	}
	let t7 = x0 + x1;
	let t8 = x0 + x1;
	let t9 = splat(7u32);
	let t10: R<1> = R([vandq_u32(t8[0], t9[0])]);
	let t11: R<1> = R([t10[0]]);
	x3 = t7 - cat_w(t11, Z1);
	let t12 = addrs_w(x3, live);
	let t13 = x0 + x1;
	let t14: R<1> = R([vandq_u32(t13[0], t9[0])]);
	let t15 = splat(8u32);
	x4 = R([vmulq_u32(t14[0], t15[0])]);
	let t16 = ldj_u64(|j| (t12[j] as *const u8) as *const u8);
	let t17: R<1> = R([x4[0]]);
	x5 = shrv64(t16, t17);
	let t18 = Z1;
	let t19: R<1> = R([vcneq_u32(x4[0], t18[0])]);
	let t20 = splat(x2.wrapping_mul(8u32));
	let t21: R<1> = R([vaddq_u32(x4[0], t20[0])]);
	let t22 = splat(64u32);
	let t23: R<1> = R([vcgtq_u32(t21[0], t22[0])]);
	let t24: R<1> = R([vandq_u32(t19[0], t23[0])]);
	let mut t25 = Z2;
	let t26: R<1> = R([vandq_u32(live[0], t24[0])]);
	let t27: R<1> = R([vbicq_u32(live[0], t24[0])]);
	{
		let t28 = x3 + splat64(1u64.wrapping_mul(8u64));
		let t29: [usize; 16] = core::array::from_fn(|j| t12[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		let t30 = ldj_u64(|j| (t29[j] as *const u8) as *const u8);
		let t31: R<1> = R([vsubq_u32(t22[0], x4[0])]);
		let t32: R<1> = R([t31[0]]);
		let t33 = shlv64(t30, t32);
		let t34 = x5 | t33;
		t25 = R(core::array::from_fn(|r| vbslq_u32(t26[0], t34[r], t25[r])));
	}
	{
		t25 = R(core::array::from_fn(|r| vbslq_u32(t27[0], x5[r], t25[r])));
	}
	res = t25;
	return res;
}

/// `ukl_atomic_exchange`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18748cbb1bc0f8a0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
	let mut t2 = [0u32; 16];
	let t3 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[16 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).swap(t1[j] as u32, Relaxed) as u32; } }
	res = R([vld1q_u32(t2.as_ptr().add(0))]);
	return res;
}

/// `consolidate_passes_more`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i187f4dff89ab891d(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = if8f9aedd80c5c525(l, lid0, splat(u32::MAX), arg0, x1, x2, 1i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t1, x6_36);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i0ae9de9c8bf4cb17(l, lid0, x7_0, 12u32, x6_36);
	return res;
}

/// `enc_dict`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18a1b3b9a4907977(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [[u8; 64]; 16] {
    let a0: u32 = (x0.wrapping_add(84usize) as *const u32).read_unaligned();
    let a1: i64 = (x0 as *const i64).read_unaligned();
    let a2: bool = (x0.wrapping_add(88usize) as *const bool).read_unaligned();
    let a3: u32 = (x0.wrapping_add(160usize) as *const u32).read_unaligned();
    let a4: u64 = (x0.wrapping_add(240usize) as *const u64).read_unaligned();
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: u32 = 0;
	let mut x2_24: u32 = 0;
	let mut x2_28: u32 = 0;
	let mut x2_32: u32 = 0;
	let mut x2_36: u32 = 0;
	let mut x2_40: u32 = 0;
	let mut x2_44: u32 = 0;
	let [mut x3, mut x2_8, mut x2_12] = [Z1; 3];
	let [mut x4, mut x5, mut x2_48, mut x2_56] = [Z2; 4];
	let mut live = k;
	let mut res: [[u8; 64]; 16] = [[0u8; 64]; 16];
	if !any(&live) { return res; }
	let t0 = id5b56aa1e377c4f9(l, lid0, live, a0, a1);
	x2_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x2_4 = (t0.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	x2_8 = splat((t0.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
	x2_12 = splat((t0.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
	x2_16 = (t0.as_ptr().wrapping_add(16) as *const u32).read_unaligned();
	x2_20 = (t0.as_ptr().wrapping_add(20) as *const u32).read_unaligned();
	x2_24 = (t0.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
	x2_28 = (t0.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
	x2_32 = (t0.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
	x2_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	x2_40 = (t0.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
	x2_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	x2_48 = splat64((t0.as_ptr().wrapping_add(48) as *const u64).read_unaligned());
	x2_56 = splat64((t0.as_ptr().wrapping_add(56) as *const u64).read_unaligned());
	let t1 = splat(2u32);
	let t2: R<1> = R([vcltq_u32(x1[0], t1[0])]);
	let t3: R<1> = R([vorrq_u32(vdupq_n_u32(if a2 { u32::MAX } else { 0 }), t2[0])]);
	let t4: R<1> = R([vandq_u32(t3[0], live[0])]);
	if any(&t4) {
		let mut t5 = [[0u8; 64]; 16];
		let t6 = core::mem::transmute::<R<1>, [u32; 16]>(x2_8);
		let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x2_12);
		let t8 = core::mem::transmute::<R<2>, [u32; 32]>(x2_48);
		let t9 = core::mem::transmute::<R<2>, [u32; 32]>(x2_56);
		for j in 0..16 { (t5[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0); (t5[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t6[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16); (t5[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); (t5[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24); (t5[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28); (t5[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32); (t5[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36); (t5[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40); (t5[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44); (t5[j].as_mut_ptr().add(48) as *mut u64).write_unaligned((t8[16 + j] as u64) << 32 | t8[j] as u64); (t5[j].as_mut_ptr().add(56) as *mut u64).write_unaligned((t9[16 + j] as u64) << 32 | t9[j] as u64); }
		for j in 0..16 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
		return res;
	}
	let t10 = splat(1u32);
	let t11: R<1> = R([vsubq_u32(x1[0], t10[0])]);
	let t12 = cat_w(lo(t11), Z1);
	x3 = i36ce1f07c91d220a(l, lid0, live, t12);
	let t13 = splat64(a0 as u64);
	x4 = i2ce8e3cd9b29000f(l, lid0, live, t13, x3);
	let t14 = cat_w(lo(x1), Z1);
	let t15 = splat(a3);
	x5 = i2ce8e3cd9b29000f(l, lid0, live, t14, t15);
	let t16 = x4 + x5;
	let t17 = ge64(t16, splat64(a4));
	let t18: R<1> = R([vandq_u32(t17[0], live[0])]);
	if any(&t18) {
		let mut t19 = [[0u8; 64]; 16];
		let t20 = core::mem::transmute::<R<1>, [u32; 16]>(x2_8);
		let t21 = core::mem::transmute::<R<1>, [u32; 16]>(x2_12);
		let t22 = core::mem::transmute::<R<2>, [u32; 32]>(x2_48);
		let t23 = core::mem::transmute::<R<2>, [u32; 32]>(x2_56);
		for j in 0..16 { (t19[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0); (t19[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4); (t19[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t20[j]); (t19[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t21[j]); (t19[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16); (t19[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); (t19[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24); (t19[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28); (t19[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32); (t19[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36); (t19[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40); (t19[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44); (t19[j].as_mut_ptr().add(48) as *mut u64).write_unaligned((t22[16 + j] as u64) << 32 | t22[j] as u64); (t19[j].as_mut_ptr().add(56) as *mut u64).write_unaligned((t23[16 + j] as u64) << 32 | t23[j] as u64); }
		for j in 0..16 { { res[j] = (((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
		return res;
	}
	x2_0 = 5u32;
	x2_4 = a3;
	x2_8 = x3;
	x2_12 = x1;
	x2_48 = x4;
	x2_56 = x5;
	let mut t24 = [[0u8; 64]; 16];
	let t25 = core::mem::transmute::<R<1>, [u32; 16]>(x2_8);
	let t26 = core::mem::transmute::<R<1>, [u32; 16]>(x2_12);
	let t27 = core::mem::transmute::<R<2>, [u32; 32]>(x2_48);
	let t28 = core::mem::transmute::<R<2>, [u32; 32]>(x2_56);
	for j in 0..16 { (t24[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0); (t24[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4); (t24[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t25[j]); (t24[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t26[j]); (t24[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16); (t24[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); (t24[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24); (t24[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28); (t24[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32); (t24[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36); (t24[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40); (t24[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44); (t24[j].as_mut_ptr().add(48) as *mut u64).write_unaligned((t27[16 + j] as u64) << 32 | t27[j] as u64); (t24[j].as_mut_ptr().add(56) as *mut u64).write_unaligned((t28[16 + j] as u64) << 32 | t28[j] as u64); }
	for j in 0..16 { { res[j] = (((t24.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `clif_bloom_hash`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18bd3816eefd2f18(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u64) -> u64 {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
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
	let mut x21: u64 = 0;
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut x24: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x3 = 0u32;
	x4 = 0u64;
	x3 = x1;
	x4 = x2;
	x5 = x4 as u32;
	x6 = x4.wrapping_shr(32u64 as u32) as u32;
	x7 = x6;
	x8 = x7.wrapping_mul(18446744072069020081u64 as u32);
	x9 = x5 ^ x8;
	x10 = x9.wrapping_shr(16u32 as u32);
	x11 = x9 ^ x10;
	x12 = x11.wrapping_mul(18446744071661406827u64 as u32);
	x13 = x12.wrapping_shr(13u32 as u32);
	x14 = x12 ^ x13;
	x15 = x14.wrapping_mul(18446744072681074229u64 as u32);
	x16 = x15.wrapping_shr(16u32 as u32);
	x17 = x15 ^ x16;
	x18 = x17.wrapping_mul(668265263u32);
	x19 = x18.wrapping_shr(15u32 as u32);
	x20 = x18 ^ x19;
	x21 = x17 as u64;
	x22 = x20 as u64;
	x23 = x22.wrapping_shl(32u64 as u32);
	x24 = x23 | x21;
	res = x24;
	return res;
}

/// `ukl_tg_sum`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1900aeba042390b3(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32, x2: u32, arg8: *const u8) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x8 = Z1;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = x1 & 15u32;
	x5 = x1 >> 4;
	x6 = x2.checked_div(16u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		res = i608adf9e99f7af9a(l, lid0, live, x0);
		return res;
	}
	x7 = i608adf9e99f7af9a(l, lid0, live, x0);
	let t0 = iota(x4);
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		if any(&t3) { (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x7); }
	}
	i20df2760bcb5ce2d(l, lid0, live);
	x8 = t1;
	x9 = x4;
	let mut t4 = live;
	loop {
		let t5 = bits(&t4);
		if t5.count_ones() <= 2 {
			let mut t6 = t5;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
				let mut x8_j: u32 = t7[j];
				let mut x9_j: u32 = x9.wrapping_add(j as u32);
				loop {
					if !(x9_j < x6) { break; }
					x8_j = x8_j.wrapping_add((arg8.wrapping_add((x9_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					x9_j = x9_j.wrapping_add(16u32);
				}
				let mut t8 = words1(x8);
				t8[j] = x8_j as u32;
				x8 = regs1(t8);
			}
			break;
		}
		let t9 = iota(x9);
		let t10 = splat(x6);
		let t11: R<1> = R([vcltq_u32(t9[0], t10[0])]);
		t4 = R([vandq_u32(t4[0], t11[0])]);
		if !any(&t4) { break; }
		let mut t12: R<1>;
		if all(&t4) {
			let t13 = (arg8 as *const u32).add(x9 as usize);
			t12 = R([vld1q_u32(t13.add(0))]);
		} else {
			let t14 = ix_on(t4, t9);
			let t15 = arg8 as *const u32;
			let mut t16 = Z1;
			let t17 = words1(t14);
			t16 = ldj_u32(|j| t15.add(t17[j] as usize) as *const u8);
			t12 = t16;
		}
		let t18: R<1> = R([vaddq_u32(x8[0], t12[0])]);
		x8 = R([vbslq_u32(t4[0], t18[0], x8[0])]);
		let t19: R<1> = R([vandq_u32(t4[0], live[0])]);
		x9 = x9.wrapping_add(16u32);
	}
	x10 = i608adf9e99f7af9a(l, lid0, live, x8);
	i20df2760bcb5ce2d(l, lid0, live);
	res = x10;
	return res;
}

/// `merge_places_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i193e454b276edea4(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i45ec392597444c18(l, lid0, arg0);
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
							let t24 = i4345bc92ea12dbf9(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i4345bc92ea12dbf9(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `clif_f16_width`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1949ce74b563d1ed(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i8efd9c99f6e4b838(l, lid0, live, x0, x1, 16u32);
	res = t0.wrapping_shr(4u32.wrapping_mul(x2) as u32) & 15u32;
	return res;
}

/// `ukl_sg_sum_native`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i194c34ea0abe1df0(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = bits(&live);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(x0);
	let mut t2: u32 = 0;
	for j in 0..16 { if (t0 >> j) & 1 != 0 { let (r, x) = (t2, t1[j] as u32); t2 = r.wrapping_add(x); } }
	res = t2 as u32;
	return res;
}

/// `cache_sizes`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i19b9ecba5ac7d49b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let mut x2 = [0u8; 16];
	let mut live = k;
	let mut res = Z1;
	if any(&live) { core::ptr::write_bytes((x2.as_mut_ptr() as *const u8) as *mut u8, 0, 16); }
	((x2.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(0u32);
	res = i207ce0ed1e60dd61(l, lid0, live, x0, x1, 0u32, x2.as_mut_ptr() as *const u8);
	return res;
}

/// `merge_place_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i19db18e3ead7c2e1(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i45ec392597444c18(l, lid0, arg0);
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
							let t24 = id01084f3d128c4e7(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = id01084f3d128c4e7(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `src_arity`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i19ec44f86206fddd(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 40);
	let t3 = t2 + splat64(0u64);
	res = lda_u32(t3, live);
	return res;
}

/// `probe_cmp`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i19fd5b95db72231c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2: R<1> = R([vcltq_u32(t1[0], x3[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<1>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t6 = [0u32; 16];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), ((t5[16 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = core::mem::transmute::<[u32; 16], R<1>>(t6);
		} else {
			let t9 = splat(x4);
			t3 = i046cb95311d890c8(l, lid0, t0, x0, t9);
		}
		x5 = ic34a0ae1053db426(l, lid0, t0, x1, x2, t3);
		let t10: R<2>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t13 = [0u32; 32];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[16 + j] = (t16 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 32], R<2>>(t13);
		} else {
			t10 = i238eace50ba912d6(l, lid0, t0, x0, x4);
		}
		x6 = t10;
		let t17 = ne64(x5, x6);
		let t18: R<1> = R([vandq_u32(t0[0], t17[0])]);
		{
			let t19 = lt64s(x5, x6);
			let mut t20 = Z1;
			let t21: R<1> = R([vandq_u32(t18[0], t19[0])]);
			let t22: R<1> = R([vbicq_u32(t18[0], t19[0])]);
			{
				let t23 = splat((-1i32) as u32);
				t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
			}
			{
				let t24 = splat(1i32 as u32);
				t20 = R([vbslq_u32(t22[0], t24[0], t20[0])]);
			}
			res = R([vbslq_u32(t18[0], t20[0], res[0])]);
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		let t25: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t27 = splat(0i32 as u32);
		res = R([vbslq_u32(live[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `state_layers`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a47a14b5a70c5b7(l: &Launch, lid0: u32, arg0: *const u8, x1: u32, x2: *const u8) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x3 = 0u32;
	x4 = x1;
	loop {
		let mut t0: bool = x4 != 4294967295u32;
		if t0 {
			t0 = x3 < 65u32;
		}
		if !t0 { break; }
		let t1 = x3;
		x3 = x3.wrapping_add(1u32);
		let t2 = iccf92246b536d40a(l, lid0, splat(u32::MAX), arg0, x4);
		if true { core::ptr::copy(t2.as_ptr(), x2.wrapping_add((t1 as u64).wrapping_mul(80u64) as usize) as *mut u8, 80); }
		x4 = (x2.wrapping_add((x3.wrapping_sub(1u32) as u64).wrapping_mul(80u64) as usize).wrapping_add(52usize) as *const u32).read_unaligned();
	}
	res = x3;
	return res;
}

/// `rr_sym_at`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a98d90487dd19e9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = 328u32.wrapping_add(8u32.wrapping_mul(x1)) as u64;
	return res;
}

/// `sk_rho`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b82f67f19904546(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u32 {
	let mut x1: u64 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = x0.wrapping_shl(8u64 as u32) | 128u64;
	x2 = 0u32;
	loop {
		if !((x1 & 9223372036854775808u64) == 0u64) { break; }
		x1 = x1.wrapping_shl(1u64 as u32);
		let t0 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x2.wrapping_add(1u32);
	return res;
}

/// `wv_cell`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1bbcb10ecf4a725e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<1>, x4: R<1>, x5: R<1>) -> R<2> {
	let [mut x6, mut x7] = [Z1; 2];
	let mut x8 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x5[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		res = R(core::array::from_fn(|r| vbslq_u32(t2[0], x2[r], res[r])));
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t3 = splat(6u32);
		let t4: R<1> = R([vceqq_u32(x3[0], t3[0])]);
		let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
		{
			let t6 = x1 + splat64(16u64);
			let t7 = lda_u64(t6, t5);
			let t8 = splat(1u32);
			let t9: R<1> = R([vceqq_u32(x5[0], t8[0])]);
			let mut t10 = Z1;
			let t11: R<1> = R([vandq_u32(t5[0], t9[0])]);
			let t12: R<1> = R([vbicq_u32(t5[0], t9[0])]);
			{
				let t13 = splat(320u32);
				t10 = R([vbslq_u32(t11[0], t13[0], t10[0])]);
			}
			{
				let t14 = splat(324u32);
				t10 = R([vbslq_u32(t12[0], t14[0], t10[0])]);
			}
			let t15: R<1> = R([t10[0]]);
			let t16 = t7 + cat_w(t15, Z1);
			let t17 = lda_u32(t16, t5);
			let t18 = cat_w(lo(t17), Z1);
			res = R(core::array::from_fn(|r| vbslq_u32(t5[0], t18[r], res[r])));
			live = R([vbicq_u32(live[0], t5[0])]);
		}
		if any(&live) {
			let t19 = splat(1u32);
			let t20: R<1> = R([vcleq_u32(x3[0], t19[0])]);
			let t21 = splat(2u32);
			let t22: R<1> = R([vceqq_u32(x5[0], t21[0])]);
			let t23: R<1> = R([vandq_u32(t20[0], t22[0])]);
			let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
			if any(&t24) {
				let t25: R<1>;
				let t26 = bits(&t24);
				if t26.count_ones() <= 2 {
					let t27 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
					let t28 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut t29 = [0u32; 16];
					let mut t30 = t26;
					while t30 != 0 {
						let j = t30.trailing_zeros() as usize;
						t30 &= t30 - 1;
						let t31 = ic53750207a546cbd(l, lid0, splat(u32::MAX), ((t27[16 + j] as u64) << 32 | t27[j] as u64) as usize as *const u8, t28[j]);
						t29[j] = vgetq_lane_u32::<0>(t31[0]);
					}
					t25 = core::mem::transmute::<[u32; 16], R<1>>(t29);
				} else {
					t25 = i8617aed69e46bb67(l, lid0, t24, x1, x4);
				}
				let t32 = splat(4u32);
				let t33: R<1> = R([vmulq_u32(t32[0], t25[0])]);
				let t34 = splat(576u32);
				let t35: R<1> = R([vaddq_u32(t34[0], t33[0])]);
				let t36 = ix_on(t24, t35);
				let t37 = ld_u32(x0 as *const u8, t36, 1);
				let t38 = cat_w(lo(t37), Z1);
				res = R(core::array::from_fn(|r| vbslq_u32(t24[0], t38[r], res[r])));
				live = R([vbicq_u32(live[0], t24[0])]);
			}
			if any(&live) {
				let t39: R<1> = R([vceqq_u32(x3[0], t0[0])]);
				let t40 = splat(3u32);
				let t41: R<1> = R([vceqq_u32(x5[0], t40[0])]);
				let t42: R<1> = R([vandq_u32(t39[0], t41[0])]);
				let t43: R<1> = R([vandq_u32(live[0], t42[0])]);
				if any(&t43) {
					let t44 = x1 + splat64(8u64);
					let t45 = lda_u64(t44, t43);
					let t46 = x1 + splat64(32u64);
					let t47: R<1>;
					let t48 = bits(&t43);
					if t48.count_ones() <= 2 {
						let t49 = core::mem::transmute::<R<2>, [u32; 32]>(t45);
						let t50 = core::mem::transmute::<R<2>, [u32; 32]>(t46);
						let t51 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
						let mut t52 = [0u32; 16];
						let mut t53 = t48;
						while t53 != 0 {
							let j = t53.trailing_zeros() as usize;
							t53 &= t53 - 1;
							let t54 = i5e202994b1a6b4eb(l, lid0, splat(u32::MAX), ((t49[16 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, ((t50[16 + j] as u64) << 32 | t50[j] as u64) as u64 as usize as *const u8, t51[j]);
							t52[j] = vgetq_lane_u32::<0>(t54[0]);
						}
						t47 = core::mem::transmute::<[u32; 16], R<1>>(t52);
					} else {
						t47 = ibb63414ee8087003(l, lid0, t43, t45, t46, x4);
					}
					let t55 = cat_w(lo(t47), Z1);
					res = R(core::array::from_fn(|r| vbslq_u32(t43[0], t55[r], res[r])));
					live = R([vbicq_u32(live[0], t43[0])]);
				}
				if any(&live) {
					let t56: R<1> = R([vceqq_u32(x3[0], t0[0])]);
					let t57 = splat(4u32);
					let t58: R<1> = R([vceqq_u32(x5[0], t57[0])]);
					let t59: R<1> = R([vandq_u32(t56[0], t58[0])]);
					let t60: R<1> = R([vandq_u32(live[0], t59[0])]);
					if any(&t60) {
						let t61 = x1 + splat64(8u64);
						let t62 = lda_u64(t61, t60);
						let t63 = x1 + splat64(32u64);
						let t64: R<1>;
						let t65 = bits(&t60);
						if t65.count_ones() <= 2 {
							let t66 = core::mem::transmute::<R<2>, [u32; 32]>(t62);
							let t67 = core::mem::transmute::<R<2>, [u32; 32]>(t63);
							let t68 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
							let mut t69 = [0u32; 16];
							let mut t70 = t65;
							while t70 != 0 {
								let j = t70.trailing_zeros() as usize;
								t70 &= t70 - 1;
								let t71 = i7ac1909f15436403(l, lid0, splat(u32::MAX), ((t66[16 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, ((t67[16 + j] as u64) << 32 | t67[j] as u64) as u64 as usize as *const u8, t68[j]);
								t69[j] = vgetq_lane_u32::<0>(t71[0]);
							}
							t64 = core::mem::transmute::<[u32; 16], R<1>>(t69);
						} else {
							t64 = i262ff3503ab42418(l, lid0, t60, t62, t63, x4);
						}
						let t72 = cat_w(lo(t64), Z1);
						res = R(core::array::from_fn(|r| vbslq_u32(t60[0], t72[r], res[r])));
						live = R([vbicq_u32(live[0], t60[0])]);
					}
					if any(&live) {
						let t73: R<1> = R([vceqq_u32(x3[0], t21[0])]);
						let t74: R<1> = R([vceqq_u32(x3[0], t40[0])]);
						let t75: R<1> = R([vorrq_u32(t73[0], t74[0])]);
						let t76: R<1> = R([vceqq_u32(x5[0], t19[0])]);
						let t77: R<1> = R([vandq_u32(t75[0], t76[0])]);
						let t78: R<1> = R([vandq_u32(live[0], t77[0])]);
						if any(&t78) {
							let t79: R<1>;
							let t80 = bits(&t78);
							if t80.count_ones() <= 2 {
								let t81 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
								let t82 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
								let mut t83 = [0u32; 16];
								let mut t84 = t80;
								while t84 != 0 {
									let j = t84.trailing_zeros() as usize;
									t84 &= t84 - 1;
									let t85 = i047ccdaf7eab61d0(l, lid0, splat(u32::MAX), ((t81[16 + j] as u64) << 32 | t81[j] as u64) as usize as *const u8, t82[j]);
									t83[j] = vgetq_lane_u32::<0>(t85[0]);
								}
								t79 = core::mem::transmute::<[u32; 16], R<1>>(t83);
							} else {
								t79 = i0ca2361d5a8e49dd(l, lid0, t78, x1, x4);
							}
							x6 = t79;
							let t86 = splat(4294967295u32);
							let t87: R<1> = R([vceqq_u32(x6[0], t86[0])]);
							let mut t88 = Z2;
							let t89: R<1> = R([vandq_u32(t78[0], t87[0])]);
							let t90: R<1> = R([vbicq_u32(t78[0], t87[0])]);
							{
								let t91 = splat64(((-1i32) as i64) as u64);
								t88 = R(core::array::from_fn(|r| vbslq_u32(t89[0], t91[r], t88[r])));
							}
							{
								let t92 = cat_w(lo(x6), Z1);
								t88 = R(core::array::from_fn(|r| vbslq_u32(t90[0], t92[r], t88[r])));
							}
							res = R(core::array::from_fn(|r| vbslq_u32(t78[0], t88[r], res[r])));
							live = R([vbicq_u32(live[0], t78[0])]);
						}
						if any(&live) {
							let t93: R<1> = R([vceqq_u32(x3[0], t21[0])]);
							let t94: R<1> = R([vceqq_u32(x5[0], t21[0])]);
							let t95: R<1> = R([vandq_u32(t93[0], t94[0])]);
							let t96: R<1> = R([vandq_u32(live[0], t95[0])]);
							if any(&t96) {
								let t97: R<1>;
								let t98 = bits(&t96);
								if t98.count_ones() <= 2 {
									let t99 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
									let t100 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let mut t101 = [0u32; 16];
									let mut t102 = t98;
									while t102 != 0 {
										let j = t102.trailing_zeros() as usize;
										t102 &= t102 - 1;
										let t103 = i0b136280c447bdd3(l, lid0, splat(u32::MAX), ((t99[16 + j] as u64) << 32 | t99[j] as u64) as usize as *const u8, t100[j]);
										t101[j] = vgetq_lane_u32::<0>(t103[0]);
									}
									t97 = core::mem::transmute::<[u32; 16], R<1>>(t101);
								} else {
									t97 = i2ff77367b1c1ed89(l, lid0, t96, x1, x4);
								}
								let t104 = splat(111u32);
								let t105: R<1> = R([vaddq_u32(t104[0], t97[0])]);
								let t106: R<1> = R([vmulq_u32(t57[0], t105[0])]);
								let t107 = splat(576u32);
								let t108: R<1> = R([vaddq_u32(t107[0], t106[0])]);
								let t109 = ix_on(t96, t108);
								let t110 = ld_u32(x0 as *const u8, t109, 1);
								let t111 = cat_w(lo(t110), Z1);
								res = R(core::array::from_fn(|r| vbslq_u32(t96[0], t111[r], res[r])));
								live = R([vbicq_u32(live[0], t96[0])]);
							}
							if any(&live) {
								let t112: R<1> = R([vceqq_u32(x3[0], t40[0])]);
								let t113: R<1> = R([vceqq_u32(x5[0], t40[0])]);
								let t114: R<1> = R([vandq_u32(t112[0], t113[0])]);
								let t115: R<1> = R([vandq_u32(live[0], t114[0])]);
								if any(&t115) {
									let t116: R<1>;
									let t117 = bits(&t115);
									if t117.count_ones() <= 2 {
										let t118 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
										let t119 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
										let mut t120 = [0u32; 16];
										let mut t121 = t117;
										while t121 != 0 {
											let j = t121.trailing_zeros() as usize;
											t121 &= t121 - 1;
											let t122 = i047ccdaf7eab61d0(l, lid0, splat(u32::MAX), ((t118[16 + j] as u64) << 32 | t118[j] as u64) as usize as *const u8, t119[j]);
											t120[j] = vgetq_lane_u32::<0>(t122[0]);
										}
										t116 = core::mem::transmute::<[u32; 16], R<1>>(t120);
									} else {
										t116 = i0ca2361d5a8e49dd(l, lid0, t115, x1, x4);
									}
									x7 = t116;
									let t123 = splat(4294967295u32);
									let t124: R<1> = R([vceqq_u32(x7[0], t123[0])]);
									let mut t125 = Z2;
									let t126: R<1> = R([vandq_u32(t115[0], t124[0])]);
									let t127: R<1> = R([vbicq_u32(t115[0], t124[0])]);
									{
										let t128 = splat64(((-1i32) as i64) as u64);
										t125 = R(core::array::from_fn(|r| vbslq_u32(t126[0], t128[r], t125[r])));
									}
									if any(&t127) {
										let t129: R<2>;
										let t130 = bits(&t127);
										if t130.count_ones() <= 2 {
											let t131 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
											let t132 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
											let t133 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
											let mut t134 = [0u32; 32];
											let mut t135 = t130;
											while t135 != 0 {
												let j = t135.trailing_zeros() as usize;
												t135 &= t135 - 1;
												let t136 = i099ce4c0cde6c26c(l, lid0, splat(u32::MAX), ((t131[16 + j] as u64) << 32 | t131[j] as u64) as usize as *const u8, t132[j], t133[j]);
												t134[j] = vgetq_lane_u32::<0>(t136[0]);
												t134[16 + j] = vgetq_lane_u32::<0>(t136[1]);
											}
											t129 = core::mem::transmute::<[u32; 32], R<2>>(t134);
										} else {
											t129 = id0c4f8aefb42bb3a(l, lid0, t127, x1, x7, x4);
										}
										t125 = R(core::array::from_fn(|r| vbslq_u32(t127[0], t129[r], t125[r])));
									}
									res = R(core::array::from_fn(|r| vbslq_u32(t115[0], t125[r], res[r])));
									live = R([vbicq_u32(live[0], t115[0])]);
								}
								if any(&live) {
									let t137: R<1> = R([vceqq_u32(x3[0], t57[0])]);
									let t138: R<1> = R([vceqq_u32(x5[0], t21[0])]);
									let t139: R<1> = R([vandq_u32(t137[0], t138[0])]);
									let t140: R<1> = R([vandq_u32(live[0], t139[0])]);
									if any(&t140) {
										let t141: R<1>;
										let t142 = bits(&t140);
										if t142.count_ones() <= 2 {
											let t143 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
											let t144 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
											let mut t145 = [0u32; 16];
											let mut t146 = t142;
											while t146 != 0 {
												let j = t146.trailing_zeros() as usize;
												t146 &= t146 - 1;
												let t147 = i1cba9b614f67d330(l, lid0, splat(u32::MAX), ((t143[16 + j] as u64) << 32 | t143[j] as u64) as usize as *const u8, t144[j]);
												t145[j] = t147;
											}
											t141 = core::mem::transmute::<[u32; 16], R<1>>(t145);
										} else {
											t141 = id7ff4ee21ded30b0(l, lid0, t140, x1, x4);
										}
										let t148 = cat_w(lo(t141), Z1);
										res = R(core::array::from_fn(|r| vbslq_u32(t140[0], t148[r], res[r])));
										live = R([vbicq_u32(live[0], t140[0])]);
									}
									if any(&live) {
										let t149 = splat(5u32);
										let t150: R<1> = R([vceqq_u32(x3[0], t149[0])]);
										let t151: R<1> = R([vceqq_u32(x5[0], t21[0])]);
										let t152: R<1> = R([vandq_u32(t150[0], t151[0])]);
										let t153: R<1> = R([vandq_u32(live[0], t152[0])]);
										if any(&t153) {
											x8 = splat64(0i64 as u64);
											let t154 = i3f48bb5b4428981e(l, lid0, t153, x1, x4, &mut x8);
											let t155: R<1> = R([vandq_u32(t153[0], t154[0])]);
											{
												res = R(core::array::from_fn(|r| vbslq_u32(t155[0], x8[r], res[r])));
												live = R([vbicq_u32(live[0], t155[0])]);
											}
											let t156: R<1> = R([vandq_u32(t153[0], live[0])]);
											if any(&t156) {
												let t157: R<1>;
												let t158 = bits(&t156);
												if t158.count_ones() <= 2 {
													let t159 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
													let t160 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
													let mut t161 = [0u32; 16];
													let mut t162 = t158;
													while t162 != 0 {
														let j = t162.trailing_zeros() as usize;
														t162 &= t162 - 1;
														let t163 = i32bf6400d51ced76(l, lid0, splat(u32::MAX), ((t159[16 + j] as u64) << 32 | t159[j] as u64) as usize as *const u8, t160[j]);
														t161[j] = t163;
													}
													t157 = core::mem::transmute::<[u32; 16], R<1>>(t161);
												} else {
													t157 = ib6ac208a007de605(l, lid0, t156, x1, x4);
												}
												let t164 = cat_w(lo(t157), Z1);
												res = R(core::array::from_fn(|r| vbslq_u32(t156[0], t164[r], res[r])));
												live = R([vbicq_u32(live[0], t156[0])]);
											}
										}
										if any(&live) {
											let t165 = cat_w(lo(x4), Z1);
											res = R(core::array::from_fn(|r| vbslq_u32(live[0], t165[r], res[r])));
											live = R([vbicq_u32(live[0], live[0])]);
										}
									}
								}
							}
						}
					}
				}
			}
		}
	}
	res
}

/// `runs_sign`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c16358baa90b734(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(600u64);
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x1[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = t1 + cat_w(t4, Z1);
	let t6 = x0 + t5;
	res = lda_u32(t6, live);
	return res;
}

/// `layer_part_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c1d3c6607eb0156(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t1, 184);
	let t3 = splat(4294967295u32);
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let mut t5 = Z2;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t8 = splat64(0i64 as u64);
		t5 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t8[r], t5[r])));
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t9, 184);
		let t11 = i8ead7d10145e55ad(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t11[r], t5[r])));
	}
	res = t5;
	return res;
}

/// `runs_row_digest`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c5d84544a6fd7f4(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut x3: u32 = 0;
	let mut x4 = Z1;
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	x2 = splat64(2611923443488327891u64);
	x3 = 0u32;
	x4 = i6cd760f636978dbc(l, lid0, live, x0);
	loop {
		let t0 = splat(x3);
		let t1: R<1> = R([vcltq_u32(t0[0], x4[0])]);
		let t2: R<1> = R([vandq_u32(t1[0], live[0])]);
		if !any(&t2) { break; }
		let t3 = splat(x3);
		let t4 = ida10d64194e4ab8c(l, lid0, live, x0, x1, t3);
		let t5 = splat64(0u64);
		x2 = i9746db4fcee249a6(l, lid0, live, t5, 0u32, x2, t4);
		let t6 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	let t7 = splat64(0u64);
	let t8 = splat64(24301u64);
	res = i9746db4fcee249a6(l, lid0, live, t7, 0u32, x2, t8);
	return res;
}

/// `enc_end_field`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c9ed8de3e5281ed(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_n_u32::<6>(x0[0])]);
	let t1: R<1> = R([vshrq_n_u32::<26>(x0[0])]);
	let t2 = cat_w(t0, t1);
	let t3 = splat64((63u64 as usize as *const u8) as usize as u64) + t2;
	let (mut t4xl, mut t4xh, mut t4yl, mut t4yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
	vst1q_u32(t4xl.as_mut_ptr().add(0), t3[0]); vst1q_u32(t4xh.as_mut_ptr().add(0), t3[1]); vst1q_u32(t4yl.as_mut_ptr().add(0), x1[0]); vst1q_u32(t4yh.as_mut_ptr().add(0), Z);
	for j in 0..16 { let q = (((t4xh[j] as u64) << 32 | t4xl[j] as u64) as u64).checked_div(((t4yh[j] as u64) << 32 | t4yl[j] as u64) as u64).unwrap_or(0) as u64; t4xl[j] = q as u32; t4xh[j] = (q >> 32) as u32; }
	let t5: R<1> = R([vld1q_u32(t4xl.as_ptr().add(0))]);
	let t6: R<1> = R([vld1q_u32(t4xh.as_ptr().add(0))]);
	let t7 = cat_w(t5, t6);
	x3 = t7 + splat64(1u64);
	let t8: R<1> = R([x2[0]]);
	let t9 = lt64(x3, cat_w(t8, Z1));
	let mut t10 = Z1;
	let t11: R<1> = R([vandq_u32(live[0], t9[0])]);
	let t12: R<1> = R([vbicq_u32(live[0], t9[0])]);
	{
		let t13: R<1> = R([x3[0]]);
		t10 = R([vbslq_u32(t11[0], t13[0], t10[0])]);
	}
	{
		t10 = R([vbslq_u32(t12[0], x2[0], t10[0])]);
	}
	res = t10;
	return res;
}

/// `rr_sym_text`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1cba9b614f67d330(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i1a98d90487dd19e9(l, lid0, live, x0, x1);
	res = ((x0.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(t0 as usize) as *const u32).read_unaligned();
	return res;
}

/// `packed_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1cdefd69e402f11b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x6 = Z1;
	let [mut x3, mut x4, mut x5, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i3fc027e268e943d9(l, lid0, live, x0, x2);
	let t0 = addrs_w(x3, live);
	let t1 = x3 + splat64(4u64);
	let t2: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(4u64 as u64 as usize));
	let t3 = ldj_u32(|j| (t2[j] as *const u8) as *const u8);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t5[0], live[0])]);
	if any(&t6) {
		res = i3a18264d73fcaf14(l, lid0, live, x3, x1);
		return res;
	}
	let t7 = i3fc027e268e943d9(l, lid0, live, x0, t4);
	x4 = i3a18264d73fcaf14(l, lid0, live, t7, x1);
	let t8 = x3 + splat64(8u64);
	let t9: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x5 = i1232130a5d5eea34(l, lid0, live, t8, x1);
	let t10 = x3 + splat64(0u64);
	let t11: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(0u64 as u64 as usize));
	x6 = ldj_u32(|j| (t11[j] as *const u8) as *const u8);
	let t12: R<1> = R([vceqq_u32(x6[0], t4[0])]);
	let t13: R<1> = R([vandq_u32(t12[0], live[0])]);
	if any(&t13) {
		res = x5 + x4;
		return res;
	}
	let t14 = x3 + splat64(72u64);
	let t15: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(72u64 as u64 as usize));
	let t16 = i1232130a5d5eea34(l, lid0, live, t14, x1);
	let t17: R<1> = R([x6[0]]);
	let t18 = shlv64(splat64(1i64 as u64), t17);
	let t19 = t18 - splat64(1i64 as u64);
	let t20 = x4 & t19;
	x7 = t16 + t20;
	let t21: R<1> = R([x6[0]]);
	let t22 = sarv64(x4, t21);
	let t23 = x5 + t22;
	let t24: R<1> = R([x6[0]]);
	let t25 = shlv64(t23, t24);
	res = t25 | x7;
	return res;
}

/// `layer_entries`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d154bedb7f4de09(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		let t7 = Z1;
		t4 = R([vbslq_u32(t5[0], t7[0], t4[0])]);
	}
	if any(&t6) {
		let t8 = ix_on(t6, t0);
		let t9 = ld_u64(x0b as *const u8, t8, 80);
		let t10 = t9 + splat64(36u64);
		let t11 = lda_u32(t10, t6);
		t4 = R([vbslq_u32(t6[0], t11[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `consolidate_header_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d2c0aca06e1190b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(16u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 16];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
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
		let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i98c0c782d35841cc(l, lid0, live, t11, arg2.wrapping_add(0usize), 1u32);
	}
}

/// `cand_key`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d7aa11c9e45a758(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: R<1>, x5: &mut R<2>) -> R<1> {
    let a0: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut x6 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1: R<1> = R([vcltq_u32(x4[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	if any(&t3) {
		let t5 = i3d0b83fcc211cfae(l, lid0, t3, arg0, x1, x4);
		t2 = R([vbslq_u32(t3[0], t5[0], t2[0])]);
	}
	{
		let t6 = splat(4294967295u32);
		t2 = R([vbslq_u32(t4[0], t6[0], t2[0])]);
	}
	x6 = t2;
	let t7 = splat(4294967295u32);
	let t8: R<1> = R([vceqq_u32(x6[0], t7[0])]);
	let mut t9 = Z1;
	let t10: R<1> = R([vandq_u32(live[0], t8[0])]);
	let t11: R<1> = R([vbicq_u32(live[0], t8[0])]);
	{
		let t12 = splat(0i32 as u32);
		t9 = R([vbslq_u32(t10[0], t12[0], t9[0])]);
	}
	if any(&t11) {
		let t13 = i4d46299fc8ce2c20(l, lid0, t11, arg0, x2, x3, x6, &mut (*x5));
		t9 = R([vbslq_u32(t11[0], t13[0], t9[0])]);
	}
	res = t9;
	return res;
}

/// `text_unicode`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1da042293aaab877(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: &mut R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
	let t0 = splat(a0);
	let t1: R<1> = R([vcltq_u32(x2[0], t0[0])]);
	let t2 = ix_on(live, x2);
	let t3 = ld_u8(a1 as *const u8, t2, 1);
	let t4 = splat(123i32 as u32);
	let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t1[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	if any(&t7) {
		let t8 = splat(1u32);
		let t9: R<1> = R([vaddq_u32(x2[0], t8[0])]);
		x3 = R([vbslq_u32(t7[0], t9[0], x3[0])]);
		x4 = R([vbslq_u32(t7[0], x3[0], x4[0])]);
		let mut t10 = t7;
		loop {
			let t11 = bits(&t10);
			if t11.count_ones() <= 2 {
				let mut t12 = t11;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut x4_j: u32 = t13[j];
					loop {
						let mut t14: bool = x4_j < a0;
						if t14 {
							t14 = ((a1.wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t14 { break; }
						let t15 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t16 = words1(x4);
					t16[j] = x4_j as u32;
					x4 = regs1(t16);
				}
				break;
			}
			let t17: R<1> = R([vcltq_u32(x4[0], t0[0])]);
			let t18 = ix_on(t10, x4);
			let t19 = ld_u8(a1 as *const u8, t18, 1);
			let t20 = splat(125i32 as u32);
			let t21: R<1> = R([vcneq_u32(t19[0], t20[0])]);
			let t22: R<1> = R([vandq_u32(t17[0], t21[0])]);
			t10 = R([vandq_u32(t10[0], t22[0])]);
			if !any(&t10) { break; }
			let t23: R<1> = R([vandq_u32(t10[0], live[0])]);
			let t24 = x4;
			x4 = R([vsubq_u32(x4[0], t23[0])]);
		}
		let t25: R<1> = R([vcltq_u32(x4[0], t0[0])]);
		let mut t26 = Z1;
		let t27: R<1> = R([vandq_u32(t7[0], t25[0])]);
		let t28: R<1> = R([vbicq_u32(t7[0], t25[0])]);
		{
			let t29: R<1> = R([vaddq_u32(x4[0], t8[0])]);
			t26 = R([vbslq_u32(t27[0], t29[0], t26[0])]);
		}
		{
			t26 = R([vbslq_u32(t28[0], x4[0], t26[0])]);
		}
		x5 = R([vbslq_u32(t7[0], t26[0], x5[0])]);
	}
	let t30: R<1> = R([vbicq_u32(live[0], t6[0])]);
	if any(&t30) {
		x3 = R([vbslq_u32(t30[0], x2[0], x3[0])]);
		let t31: R<1>;
		let t32 = bits(&t30);
		if t32.count_ones() <= 2 {
			let t33 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t34 = [0u32; 16];
			let mut t35 = t32;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				let t36 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), a1, t33[j], a0, 4u32);
				t34[j] = t36;
			}
			t31 = core::mem::transmute::<[u32; 16], R<1>>(t34);
		} else {
			let t37 = splat64(a1 as usize as u64);
			t31 = i10dfb54ebaf6a1b2(l, lid0, t30, t37, x2, t0, 4u32);
		}
		x5 = R([vbslq_u32(t30[0], t31[0], x5[0])]);
		x4 = R([vbslq_u32(t30[0], t31[0], x4[0])]);
		let t38 = splat(4294967295u32);
		let t39: R<1> = R([vceqq_u32(x4[0], t38[0])]);
		let t40: R<1> = R([vandq_u32(t30[0], t39[0])]);
		{
			res = R([vbslq_u32(t40[0], t38[0], res[0])]);
			live = R([vbicq_u32(live[0], t40[0])]);
		}
	}
	if any(&live) {
		let t41: R<1>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let t44 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t45 = [0u32; 16];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), a1, t43[j], t44[j]);
				t45[j] = t47;
			}
			t41 = core::mem::transmute::<[u32; 16], R<1>>(t45);
		} else {
			let t48 = splat64(a1 as usize as u64);
			t41 = i44b6451f94dd9343(l, lid0, live, t48, x3, x4);
		}
		x6 = t41;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x5[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t49 = splat(4294967295u32);
		let t50: R<1> = R([vceqq_u32(x6[0], t49[0])]);
		let t51: R<1> = R([vandq_u32(live[0], t50[0])]);
		{
			res = R([vbslq_u32(t51[0], t49[0], res[0])]);
			live = R([vbicq_u32(live[0], t51[0])]);
		}
		if any(&live) {
			let t52 = splat(55296u32);
			let t53: R<1> = R([vcgeq_u32(x6[0], t52[0])]);
			let t54 = splat(56320u32);
			let t55: R<1> = R([vcltq_u32(x6[0], t54[0])]);
			let t56: R<1> = R([vandq_u32(t53[0], t55[0])]);
			let t57 = splat(1u32);
			let t58: R<1> = R([vaddq_u32(x5[0], t57[0])]);
			let t59: R<1> = R([vcltq_u32(t58[0], t0[0])]);
			let t60: R<1> = R([vandq_u32(t56[0], t59[0])]);
			let t61 = ix_on(live, x5);
			let t62 = ld_u8(a1 as *const u8, t61, 1);
			let t63 = splat(92i32 as u32);
			let t64: R<1> = R([vceqq_u32(t62[0], t63[0])]);
			let t65: R<1> = R([vandq_u32(t60[0], t64[0])]);
			let t66: R<1> = R([vaddq_u32(x5[0], t57[0])]);
			let t67 = ix_on(live, t66);
			let t68 = ld_u8(a1 as *const u8, t67, 1);
			let t69 = splat(117i32 as u32);
			let t70: R<1> = R([vceqq_u32(t68[0], t69[0])]);
			let t71: R<1> = R([vandq_u32(t65[0], t70[0])]);
			let t72: R<1> = R([vandq_u32(live[0], t71[0])]);
			if any(&t72) {
				let t73 = splat(2u32);
				let t74: R<1> = R([vaddq_u32(x5[0], t73[0])]);
				let t75: R<1>;
				let t76 = bits(&t72);
				if t76.count_ones() <= 2 {
					let t77 = core::mem::transmute::<R<1>, [u32; 16]>(t74);
					let mut t78 = [0u32; 16];
					let mut t79 = t76;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), a1, t77[j], a0, 4u32);
						t78[j] = t80;
					}
					t75 = core::mem::transmute::<[u32; 16], R<1>>(t78);
				} else {
					let t81 = splat64(a1 as usize as u64);
					t75 = i10dfb54ebaf6a1b2(l, lid0, t72, t81, t74, t0, 4u32);
				}
				x7 = t75;
				let t82: R<1> = R([vceqq_u32(x7[0], t49[0])]);
				let mut t83 = Z1;
				let t84: R<1> = R([vandq_u32(t72[0], t82[0])]);
				let t85: R<1> = R([vbicq_u32(t72[0], t82[0])]);
				{
					t83 = R([vbslq_u32(t84[0], t49[0], t83[0])]);
				}
				if any(&t85) {
					let t86: R<1> = R([vaddq_u32(x5[0], t73[0])]);
					let t87: R<1>;
					let t88 = bits(&t85);
					if t88.count_ones() <= 2 {
						let t89 = core::mem::transmute::<R<1>, [u32; 16]>(t86);
						let t90 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
						let mut t91 = [0u32; 16];
						let mut t92 = t88;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), a1, t89[j], t90[j]);
							t91[j] = t93;
						}
						t87 = core::mem::transmute::<[u32; 16], R<1>>(t91);
					} else {
						let t94 = splat64(a1 as usize as u64);
						t87 = i44b6451f94dd9343(l, lid0, t85, t94, t86, x7);
					}
					t83 = R([vbslq_u32(t85[0], t87[0], t83[0])]);
				}
				x8 = t83;
				let t95: R<1> = R([vcgeq_u32(x8[0], t54[0])]);
				let t96 = splat(57344u32);
				let t97: R<1> = R([vcltq_u32(x8[0], t96[0])]);
				let t98: R<1> = R([vandq_u32(t95[0], t97[0])]);
				let t99: R<1> = R([vandq_u32(t72[0], t98[0])]);
				if any(&t99) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t99[0], x7[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
					let t100: R<1> = R([vsubq_u32(x6[0], t52[0])]);
					let t101: R<1> = R([vshlq_u32(t100[0], vdupq_n_s32((10u32 & 31) as i32))]);
					let t102 = splat(65536u32);
					let t103: R<1> = R([vaddq_u32(t102[0], t101[0])]);
					let t104: R<1> = R([vsubq_u32(x8[0], t54[0])]);
					let t105: R<1> = R([vaddq_u32(t103[0], t104[0])]);
					res = R([vbslq_u32(t99[0], t105[0], res[0])]);
					live = R([vbicq_u32(live[0], t99[0])]);
				}
			}
			if any(&live) {
				let t106: R<1>;
				let t107 = bits(&live);
				if t107.count_ones() <= 2 {
					let t108 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
					let mut t109 = [0u32; 16];
					let mut t110 = t107;
					while t110 != 0 {
						let j = t110.trailing_zeros() as usize;
						t110 &= t110 - 1;
						let t111 = i79dee5d0bcb56b80(l, lid0, splat(u32::MAX), t108[j]);
						t109[j] = if t111 { u32::MAX } else { 0 };
					}
					t106 = core::mem::transmute::<[u32; 16], R<1>>(t109);
				} else {
					t106 = i917c19a67cad7346(l, lid0, live, x6);
				}
				let mut t112 = Z1;
				let t113: R<1> = R([vandq_u32(live[0], t106[0])]);
				let t114: R<1> = R([vbicq_u32(live[0], t106[0])]);
				{
					t112 = R([vbslq_u32(t113[0], x6[0], t112[0])]);
				}
				{
					t112 = R([vbslq_u32(t114[0], t49[0], t112[0])]);
				}
				res = R([vbslq_u32(live[0], t112[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `phase_open`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1db7c5ba0685cdba(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: u32, arg5: *const u8) {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x3.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut x10: [R<1>; 16] = [Z1; 16];
	let mut x12 = [0u8; 24];
	let mut x13 = [0u8; 8];
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let mut x18: bool = false;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x17_48: u32 = 0;
	let [mut x14, mut x15, mut x16, mut x21] = [Z1; 4];
	let mut live = k;
	if !any(&live) { return; }
	x6 = icc6aaa53443cdadb(l, lid0, live, x0);
	x7 = i31094903b6b44f74(l, lid0, live, x1);
	x8 = ibb398414e703c345(l, lid0, live, x1);
	x9 = x7.wrapping_sub(x8);
	x11 = 0u32;
	loop {
		if !(x11 < x6) { break; }
		let t0: u32;
		if (((((a0.wrapping_add((((32u32).wrapping_add(x11)) as u64) as usize) as *const u8).read_unaligned()) as u32)) == (1u32)) {
			t0 = 8u32;
		} else {
			t0 = 65540u32;
		}
		let t1 = (x11 as u64).wrapping_mul(4u64) as usize / 4;
		let t2 = splat(t0);
		x10[t1] = R([vbslq_u32(live[0], t2[0], x10[t1][0])]);
		let t3 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	if any(&live) { core::ptr::write_bytes((x12.as_mut_ptr() as *const u8) as *mut u8, 0, 24); }
	((x12.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(65540u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(8u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(4u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(4u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u32).write_unaligned(4u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u32).write_unaligned(4u32);
	if any(&live) { core::ptr::write_bytes((x13.as_mut_ptr() as *const u8) as *mut u8, 0, 8); }
	((x13.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(65540u32);
	((x13.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(4u32);
	let t4 = (a0.wrapping_add(48usize) as *const u8).read_unaligned() as u32;
	x14 = i3cede4d3b72c3629(l, lid0, live, x2, arg5, 1u32, &mut x10, x6, t4, x8);
	x15 = icc75d240d0822501(l, lid0, live, x2, arg5, 1u32, x12.as_mut_ptr() as *const u8, 6u32, 0u32, x7);
	x16 = icc75d240d0822501(l, lid0, live, x2, arg5, 1u32, x13.as_mut_ptr() as *const u8, 2u32, 0u32, x9);
	let t5 = splat(4294967295u32);
	let t6: R<1> = R([vceqq_u32(x14[0], t5[0])]);
	let t7: R<1> = R([vceqq_u32(x15[0], t5[0])]);
	let t8: R<1> = R([vorrq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vceqq_u32(x16[0], t5[0])]);
	let t10: R<1> = R([vorrq_u32(t8[0], t9[0])]);
	let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
	{
		live = R([vbicq_u32(live[0], t11[0])]);
	}
	if any(&live) {
		if ((a1) != (4294967295u32)) {
			let t12 = iccf92246b536d40a(l, lid0, live, a2, a1);
			x17_48 = (t12.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
			let t13 = i23fa898e87babca6(l, lid0, live, a2, a1);
			ic7a97ec65ebd02c0(l, lid0, live, x2, x14, a1, (t13.wrapping_add(336usize) as *const u64).read_unaligned() as u32, x17_48);
		}
		let t14 = i7e18a80d14e51ea7(l, lid0, live, x0);
		let t15 = i7b338fba2b1669bf(l, lid0, live, x2, arg5, 1u32, x14, (t14.as_ptr() as *const u32).read_unaligned(), 1i32 != 0);
		let t16: R<1> = R([vmvnq_u32(t15[0])]);
		let t17: R<1> = R([vbicq_u32(live[0], t16[0])]);
		let mut t18: R<1> = t16;
		if any(&t17) {
			let t19 = i7b338fba2b1669bf(l, lid0, t17, x2, arg5, 1u32, x15, 0u32, 0i32 != 0);
			let t20: R<1> = R([vmvnq_u32(t19[0])]);
			t18 = R([vbslq_u32(t17[0], t20[0], t18[0])]);
		}
		let t21: R<1> = R([vbicq_u32(live[0], t18[0])]);
		let mut t22: R<1> = t18;
		if any(&t21) {
			let t23 = i7b338fba2b1669bf(l, lid0, t21, x2, arg5, 1u32, x16, 0u32, 0i32 != 0);
			let t24: R<1> = R([vmvnq_u32(t23[0])]);
			t22 = R([vbslq_u32(t21[0], t24[0], t22[0])]);
		}
		let t25: R<1> = R([vandq_u32(live[0], t22[0])]);
		{
			live = R([vbicq_u32(live[0], t25[0])]);
		}
		if any(&live) {
			x18 = (a0.wrapping_add(12usize) as *const u32).read_unaligned() != 0u32;
			let mut t26 = splat(if !x18 { u32::MAX } else { 0 });
			if (!(x18)) {
				let t27 = splat(x8);
				let t28 = i02d7e72dc89d77a3(l, lid0, live, x2, arg5, 1u32, x14, t27);
				t26 = R([vmvnq_u32(t28[0])]);
			}
			let t29: R<1> = R([vbicq_u32(live[0], t26[0])]);
			let mut t30: R<1> = t26;
			if any(&t29) {
				let t31 = splat(x9);
				let t32 = i02d7e72dc89d77a3(l, lid0, t29, x2, arg5, 1u32, x16, t31);
				let t33: R<1> = R([vmvnq_u32(t32[0])]);
				t30 = R([vbslq_u32(t29[0], t33[0], t30[0])]);
			}
			let t34: R<1> = R([vandq_u32(live[0], t30[0])]);
			{
				live = R([vbicq_u32(live[0], t34[0])]);
			}
			if any(&live) {
				(x2.wrapping_add(320usize) as *mut u64).write_unaligned(240u64);
				(x2.wrapping_add(328usize) as *mut u32).write_unaligned(811155788u32);
				(x2.wrapping_add(332usize) as *mut u32).write_unaligned(1u32);
				let t35 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
				let t36 = bits(&live);
				if t36 != 0 { let j = 31 - t36.leading_zeros() as usize; (x2.wrapping_add(336usize) as *mut u64).write_unaligned((t35[j] as usize).wrapping_mul(1) as u64); }
				let t37 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
				let t38 = bits(&live);
				if t38 != 0 { let j = 31 - t38.leading_zeros() as usize; (x2.wrapping_add(344usize) as *mut u64).write_unaligned((t37[j] as usize).wrapping_mul(1) as u64); }
				let t39 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
				let t40 = bits(&live);
				if t40 != 0 { let j = 31 - t40.leading_zeros() as usize; (x2.wrapping_add(352usize) as *mut u64).write_unaligned((t39[j] as usize).wrapping_mul(1) as u64); }
				x19 = 360u32;
				loop {
					if !(x19 < 432u32) { break; }
					(x2.wrapping_add((x19 as u64) as usize) as *mut u32).write_unaligned(0u32);
					x19 = x19.wrapping_add(4u32);
				}
				x20 = 0u32;
				loop {
					if !(x20 < 128u32) { break; }
					(x2.wrapping_add((432u32.wrapping_add(x20) as u64) as usize) as *mut u32).write_unaligned((a0.wrapping_add((x20 as u64) as usize) as *const u32).read_unaligned());
					x20 = x20.wrapping_add(4u32);
				}
				if x18 {
					x21 = i9245b2e305742275(l, lid0, live, x0, x2, x8, arg5);
					let t41: R<1> = R([vceqq_u32(x21[0], t5[0])]);
					let t42: R<1> = R([vandq_u32(live[0], t41[0])]);
					{
						live = R([vbicq_u32(live[0], t42[0])]);
					}
					if any(&live) {
						let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
						let t44 = bits(&live);
						if t44 != 0 { let j = 31 - t44.leading_zeros() as usize; (x2.wrapping_add(392usize) as *mut u64).write_unaligned((t43[j] as usize).wrapping_mul(1) as u64); }
					}
				}
				if any(&live) {
					let t45 = i13d2d51d43a9d28e(l, lid0, live, arg5, x4, a3 as u64);
				}
			}
		}
	}
}

/// `src_less`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e0a64b973fb2d51(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = i6c559cb983991456(l, lid0, live, x0b, x0i, x1, x2);
	let t0 = splat(0i32 as u32);
	let t1: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x3[0]), vreinterpretq_s32_u32(t0[0]))]);
	let t2: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t3: R<1> = R([vcltq_u32(x1[0], x2[0])]);
	let t4: R<1> = R([vandq_u32(t2[0], t3[0])]);
	res = R([vorrq_u32(t1[0], t4[0])]);
	return res;
}

