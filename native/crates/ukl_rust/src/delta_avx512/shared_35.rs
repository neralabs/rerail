//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_win`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i88e3c2c20244bd84(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>, x4: u32, x5: u32, x6b: *const u8, x6i: u32) -> R<1> {
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x2 as usize as u64);
	let t1 = Z1;
	let t2 = i5eb6b67aede8ef98(l, lid0, live, t0, x3, t1);
	let t3 = ix_on(live, t2);
	x7 = ld_u32(x2 as *const u8, t3, 1);
	let t4 = splat64(x0 as usize as u64);
	let t5 = splat(x4);
	x8 = i3268e3e4b94dcb0a(l, lid0, live, t4, x7, t5);
	let t6 = ib5adf6aca5ead13e(l, lid0, live, x0, x8);
	let t7: R<1> = R([vmvnq_u32(t6[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t7[0])]);
	let mut t9: R<1> = t7;
	if any(&t8) {
		let t10: R<1>;
		let t11 = bits(&t8);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = if14f6669d904bb9c(l, lid0, splat(u32::MAX), x0, t12[j]);
				t13[j] = t15;
			}
			t10 = core::mem::transmute::<[u32; 16], R<1>>(t13);
		} else {
			t10 = icd90e39e546fe129(l, lid0, t8, x0, x7);
		}
		let t16: R<1> = R([vceqq_u32(t10[0], t1[0])]);
		t9 = R([vbslq_u32(t8[0], t16[0], t9[0])]);
	}
	let t17: R<1> = R([vandq_u32(live[0], t9[0])]);
	{
		let t18 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t17[0], t18[0], res[0])]);
		live = R([vbicq_u32(live[0], t17[0])]);
	}
	if any(&live) {
		let t19: R<1>;
		let t20 = bits(&live);
		if t20.count_ones() <= 2 {
			let t21 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t22 = [0u32; 16];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = ica7d1e473efea0c4(l, lid0, splat(u32::MAX), x0, x1, x2, t21[j], x4, x5);
				t22[j] = vgetq_lane_u32::<0>(t24[0]);
			}
			t19 = core::mem::transmute::<[u32; 16], R<1>>(t22);
		} else {
			t19 = i94f0001a339ad276(l, lid0, live, x0, x1, x2, x3, x4, x5);
		}
		x9 = t19;
		let t25: R<1>;
		let t26 = bits(&live);
		if t26.count_ones() <= 2 {
			let t27 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
			let mut t28 = [0u32; 16];
			let mut t29 = t26;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = ibed3a4301505ee9e(l, lid0, splat(u32::MAX), t27[j]);
				t28[j] = if t30 { u32::MAX } else { 0 };
			}
			t25 = core::mem::transmute::<[u32; 16], R<1>>(t28);
		} else {
			t25 = ic1ed42fd1b467e8a(l, lid0, live, x9);
		}
		let t31: R<1> = R([vmvnq_u32(t25[0])]);
		let t32: R<1> = R([vandq_u32(live[0], t31[0])]);
		{
			let t33 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t32[0], t33[0], res[0])]);
			live = R([vbicq_u32(live[0], t32[0])]);
		}
		if any(&live) {
			let t34: R<1>;
			let t35 = bits(&live);
			if t35.count_ones() <= 2 {
				let t36 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t37 = [0u32; 16];
				let mut t38 = t35;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = iee1d838fefbc5380(l, lid0, splat(u32::MAX), x0, t36[j]);
					t37[j] = t39;
				}
				t34 = core::mem::transmute::<[u32; 16], R<1>>(t37);
			} else {
				let t40 = splat64(x0 as usize as u64);
				t34 = i3efa102eeb2d1d20(l, lid0, live, t40, x7);
			}
			let t41 = splat(36u32);
			let t42: R<1> = R([vaddq_u32(t34[0], t41[0])]);
			let t43 = ix_on(live, t42);
			x10 = ld_u32(x0 as *const u8, t43, 1);
			let t44: R<1>;
			let t45 = bits(&live);
			if t45.count_ones() <= 2 {
				let t46 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
				let mut t47 = [0u32; 16];
				let mut t48 = t45;
				while t48 != 0 {
					let j = t48.trailing_zeros() as usize;
					t48 &= t48 - 1;
					let t49 = i45f0b33370fd0a0b(l, lid0, splat(u32::MAX), x0, t46[j]);
					t47[j] = t49;
				}
				t44 = core::mem::transmute::<[u32; 16], R<1>>(t47);
			} else {
				let t50 = splat64(x0 as usize as u64);
				t44 = i7c06c1558ed043dc(l, lid0, live, t50, x8);
			}
			x11 = t44;
			let t51 = splat(255u32);
			let t52: R<1> = R([vandq_u32(x11[0], t51[0])]);
			x12 = R([vshlq_u32(t52[0], vdupq_n_s32(-2))]);
			let t53 = splat(24u32);
			let t54: R<1> = R([vmulq_u32(t53[0], x10[0])]);
			let t55 = splat(2560u32);
			let t56: R<1> = R([vaddq_u32(t55[0], t54[0])]);
			let t57 = splat(20u32);
			let t58: R<1> = R([vaddq_u32(t56[0], t57[0])]);
			let t59 = ix_on(live, t58);
			let t60 = ld_u32(x0 as *const u8, t59, 1);
			let t61 = splat(184u32);
			let t62: R<1> = R([vmulq_u32(t61[0], t60[0])]);
			let t63 = splat((x0.wrapping_add(584usize) as *const u32).read_unaligned());
			x13 = R([vaddq_u32(t63[0], t62[0])]);
			let t64: R<1>;
			let t65 = bits(&live);
			if t65.count_ones() <= 2 {
				let t66 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
				let mut t67 = [0u32; 16];
				let mut t68 = t65;
				while t68 != 0 {
					let j = t68.trailing_zeros() as usize;
					t68 &= t68 - 1;
					let t69 = idc400aaf1ce8a1b9(l, lid0, splat(u32::MAX), x0, t66[j]);
					t67[j] = t69;
				}
				t64 = core::mem::transmute::<[u32; 16], R<1>>(t67);
			} else {
				t64 = ib460a3ce23925dc0(l, lid0, live, x0, x8);
			}
			let t70 = iota(x6i);
			let t71 = words1(t70);
			stj_u32(live, t64, |j| (x6b as *mut u8).add(t71[j] as usize * 24));
			let t72: R<1>;
			let t73 = bits(&live);
			if t73.count_ones() <= 2 {
				let t74 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
				let mut t75 = [0u32; 16];
				let mut t76 = t73;
				while t76 != 0 {
					let j = t76.trailing_zeros() as usize;
					t76 &= t76 - 1;
					let t77 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x0, t74[j]);
					t75[j] = t77;
				}
				t72 = core::mem::transmute::<[u32; 16], R<1>>(t75);
			} else {
				let t78 = splat64(x0 as usize as u64);
				t72 = i6b371e870e33c626(l, lid0, live, t78, x8);
			}
			let t79 = splat(1u32);
			let t80: R<1> = R([vsubq_u32(t72[0], t79[0])]);
			let t81 = words1(t70);
			stj_u32(live, t80, |j| (x6b.wrapping_add(4u64 as usize) as *mut u8).add(t81[j] as usize * 24));
			let t82 = words1(t70);
			stj_u32(live, x11, |j| (x6b.wrapping_add(8u64 as usize) as *mut u8).add(t82[j] as usize * 24));
			let t83: R<1> = R([vsubq_u32(x11[0], t79[0])]);
			let t84: R<1> = R([vaddq_u32(t83[0], t1[0])]);
			let t85: R<1>;
			let t86 = bits(&live);
			if t86.count_ones() <= 2 {
				let t87 = core::mem::transmute::<R<1>, [u32; 16]>(t84);
				let mut t88 = [0u32; 16];
				let mut t89 = t86;
				while t89 != 0 {
					let j = t89.trailing_zeros() as usize;
					t89 &= t89 - 1;
					let t90 = ia84cdeba6a5c086c(l, lid0, splat(u32::MAX), x1, t87[j]);
					t88[j] = vgetq_lane_u32::<0>(t90[0]);
				}
				t85 = core::mem::transmute::<[u32; 16], R<1>>(t88);
			} else {
				let t91 = splat64(x1 as usize as u64);
				t85 = id498eff907f92423(l, lid0, live, t91, t84);
			}
			let t92 = words1(t70);
			stj_u32(live, t85, |j| (x6b.wrapping_add(12u64 as usize) as *mut u8).add(t92[j] as usize * 24));
			let t93 = words1(t70);
			stj_u32(live, x9, |j| (x6b.wrapping_add(16u64 as usize) as *mut u8).add(t93[j] as usize * 24));
			let t94: R<1> = R([vmulq_u32(t61[0], x12[0])]);
			let t95: R<1> = R([vaddq_u32(x13[0], t94[0])]);
			let t96 = splat(40u32);
			let t97: R<1> = R([vaddq_u32(t95[0], t96[0])]);
			let t98 = ix_on(live, t97);
			let t99 = ld_u32(x0 as *const u8, t98, 1);
			let t100 = words1(t70);
			stj_u32(live, t99, |j| (x6b.wrapping_add(20u64 as usize) as *mut u8).add(t100[j] as usize * 24));
			let t101 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t101[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wv_known`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8923314ba697ade8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1> = R([x1[0]]);
	let t1 = x0 + cat_w(t0, Z1);
	x2 = lda_u32(t1, live);
	let t2 = splat(2u32);
	let t3: R<1> = R([vceqq_u32(x2[0], t2[0])]);
	let t4 = splat(4u32);
	let t5: R<1> = R([vceqq_u32(x2[0], t4[0])]);
	let t6: R<1> = R([vorrq_u32(t3[0], t5[0])]);
	let t7 = splat(5u32);
	let t8: R<1> = R([vceqq_u32(x2[0], t7[0])]);
	res = R([vorrq_u32(t6[0], t8[0])]);
	return res;
}

/// `wv_run_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i893eebdda56c701f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>, x4: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i4f45542bc6df6184(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = splat(268435455u32);
	let t2: R<1> = R([vandq_u32(x3[0], t1[0])]);
	res = ida10d64194e4ab8c(l, lid0, live, t0, t2, x4);
	return res;
}

/// `phase_enckeys`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8940d52c41446947(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut x5: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x15, mut x16, mut x19] = [Z1; 8];
	let [mut x8, mut x9, mut x10, mut x11, mut x12, mut x17, mut x13_0, mut x14_0, mut x13_8, mut x14_8] = [Z2; 10];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(92u64 as usize) as *const u8, t1, 192);
	let t3 = iota(x1);
	let mut t4x = [0u32; 16];
	let mut t4y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(16 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(16 * r), t2[r]); }
	for j in 0..16 { t4x[j] = (t4x[j] as u32).checked_rem(t4y[j] as u32).unwrap_or(0) as u32; }
	x2 = R([vld1q_u32(t4x.as_ptr().add(0))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(92u64 as usize) as *const u8, t5, 192);
	let mut t7x = [0u32; 16];
	let mut t7y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t7x.as_mut_ptr().add(16 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(16 * r), t6[r]); }
	for j in 0..16 { t7x[j] = (t7x[j] as u32).checked_div(t7y[j] as u32).unwrap_or(0) as u32; }
	let t8: R<1> = R([vld1q_u32(t7x.as_ptr().add(0))]);
	x3 = R([vandq_u32(t8[0], vdupq_n_u32(1u32))]);
	let t9 = ix_on(live, t0);
	let t10 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(92u64 as usize) as *const u8, t9, 192);
	let mut t11x = [0u32; 16];
	let mut t11y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t11x.as_mut_ptr().add(16 * r), t3[r]); vst1q_u32(t11y.as_mut_ptr().add(16 * r), t10[r]); }
	for j in 0..16 { t11x[j] = (t11x[j] as u32).checked_div(t11y[j] as u32).unwrap_or(0) as u32; }
	let t12: R<1> = R([vld1q_u32(t11x.as_ptr().add(0))]);
	x4 = R([vshlq_u32(t12[0], vdupq_n_s32(-1))]);
	let t13 = i2a78c601d071267b(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, x4, x3);
	let t14 = splat(128u32);
	x6 = R([vmulq_u32(x2[0], t14[0])]);
	let t15 = iota(0u32);
	let t16 = ix_on(live, t15);
	let t17 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t16, 32);
	let t18: R<1> = R([vaddq_u32(x6[0], t14[0])]);
	x7 = i64966da535ac2d9c(l, lid0, live, t17, t18);
	let t19: R<1> = R([vcgeq_u32(x6[0], x7[0])]);
	let t20: R<1> = R([vandq_u32(live[0], t19[0])]);
	{
		live = R([vbicq_u32(live[0], t20[0])]);
	}
	if any(&live) {
		let t21 = Z1;
		x8 = i0a463f535510b744(l, lid0, live, x0b, x0i, t13.as_ptr() as *const u8, 0u32, t21);
		let t22 = ix_on(live, t15);
		let t23 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t22, 32);
		let t24 = splat(1u32);
		let t25: R<1> = R([vsubq_u32(t23[0], t24[0])]);
		let t26 = i0a463f535510b744(l, lid0, live, x0b, x0i, t13.as_ptr() as *const u8, 0u32, t25);
		let t27 = ix_on(live, t15);
		let t28 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t27, 32);
		x9 = i183e8f1f6f98dd0f(l, lid0, live, x8, t26, t28);
		x10 = splat64(9223372036854775807i64 as u64);
		x11 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
		let t29: R<1> = R([vcgtq_u32(x6[0], t21[0])]);
		let mut t30 = Z2;
		let t31: R<1> = R([vandq_u32(live[0], t29[0])]);
		let t32: R<1> = R([vbicq_u32(live[0], t29[0])]);
		if any(&t31) {
			let t33: R<1> = R([vsubq_u32(x6[0], t24[0])]);
			let t34 = i0a463f535510b744(l, lid0, t31, x0b, x0i, t13.as_ptr() as *const u8, 0u32, t33);
			t30 = R(core::array::from_fn(|r| vbslq_u32(t31[0], t34[r], t30[r])));
		}
		{
			let t35 = splat64(0i64 as u64);
			t30 = R(core::array::from_fn(|r| vbslq_u32(t32[0], t35[r], t30[r])));
		}
		x12 = t30;
		let t36 = i657546445d0f8f16(l, lid0, live);
		x13_0 = splat64((t36.as_ptr() as *const u64).read_unaligned());
		x13_8 = splat64((t36.as_ptr().wrapping_add(8) as *const i64).read_unaligned() as u64);
		let t37 = i80c55c8148687ae7(l, lid0, live);
		x14_0 = splat64((t37.as_ptr() as *const u64).read_unaligned());
		x14_8 = splat64((t37.as_ptr().wrapping_add(8) as *const i64).read_unaligned() as u64);
		x15 = t21;
		x16 = x6;
		let mut t38 = live;
		loop {
			let t39: R<1> = R([vcltq_u32(x16[0], x7[0])]);
			t38 = R([vandq_u32(t38[0], t39[0])]);
			if !any(&t38) { break; }
			x17 = i0a463f535510b744(l, lid0, t38, x0b, x0i, t13.as_ptr() as *const u8, 0u32, x16);
			let t40 = lt64s(x17, x10);
			let mut t41 = Z2;
			let t42: R<1> = R([vandq_u32(t38[0], t40[0])]);
			let t43: R<1> = R([vbicq_u32(t38[0], t40[0])]);
			{
				t41 = R(core::array::from_fn(|r| vbslq_u32(t42[0], x17[r], t41[r])));
			}
			{
				t41 = R(core::array::from_fn(|r| vbslq_u32(t43[0], x10[r], t41[r])));
			}
			x10 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t41[r], x10[r])));
			let t44 = lt64s(x11, x17);
			let mut t45 = Z2;
			let t46: R<1> = R([vandq_u32(t38[0], t44[0])]);
			let t47: R<1> = R([vbicq_u32(t38[0], t44[0])]);
			{
				t45 = R(core::array::from_fn(|r| vbslq_u32(t46[0], x17[r], t45[r])));
			}
			{
				t45 = R(core::array::from_fn(|r| vbslq_u32(t47[0], x11[r], t45[r])));
			}
			x11 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t45[r], x11[r])));
			let t48: R<1> = R([vceqq_u32(x16[0], t21[0])]);
			let t49 = ne64(x17, x12);
			let t50: R<1> = R([vorrq_u32(t48[0], t49[0])]);
			let mut t51 = Z1;
			let t52: R<1> = R([vandq_u32(t38[0], t50[0])]);
			let t53: R<1> = R([vbicq_u32(t38[0], t50[0])]);
			{
				t51 = R([vbslq_u32(t52[0], t24[0], t51[0])]);
			}
			{
				t51 = R([vbslq_u32(t53[0], t21[0], t51[0])]);
			}
			let t54: R<1> = R([vaddq_u32(x15[0], t51[0])]);
			x15 = R([vbslq_u32(t38[0], t54[0], x15[0])]);
			x12 = x17;
			let t55 = i5e7c29f44399daed(l, lid0, t38, x17, x8, x16, x9);
			let mut t56 = [[0u8; 16]; 16];
			let t57 = core::mem::transmute::<R<2>, [u32; 32]>(x13_0);
			let t58 = core::mem::transmute::<R<2>, [u32; 32]>(x13_8);
			for j in 0..16 { (t56[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t57[16 + j] as u64) << 32 | t57[j] as u64); (t56[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t58[16 + j] as u64) << 32 | t58[j] as u64) as i64); }
			let t59 = i76a092ae3b243bfd(l, lid0, t38, t56.as_ptr() as *const u8, 0u32, t55.as_ptr() as *const u8, 0u32);
			let t60 = ix_on(t38, t15);
			let t61 = ld_u64((t59.as_ptr() as *const u8) as *const u8, t60, 16);
			x13_0 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t61[r], x13_0[r])));
			let t62 = ix_on(t38, t15);
			let t63 = ld_u64((t59.as_ptr() as *const u8).wrapping_add(8) as *const u8, t62, 16);
			x13_8 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t63[r], x13_8[r])));
			let mut t64 = [[0u8; 16]; 16];
			let t65 = core::mem::transmute::<R<2>, [u32; 32]>(x14_0);
			let t66 = core::mem::transmute::<R<2>, [u32; 32]>(x14_8);
			for j in 0..16 { (t64[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t65[16 + j] as u64) << 32 | t65[j] as u64); (t64[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t66[16 + j] as u64) << 32 | t66[j] as u64) as i64); }
			let t67 = i651cdee9560b1fbb(l, lid0, t38, t64.as_ptr() as *const u8, 0u32, t55.as_ptr() as *const u8, 0u32);
			let t68 = ix_on(t38, t15);
			let t69 = ld_u64((t67.as_ptr() as *const u8) as *const u8, t68, 16);
			x14_0 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t69[r], x14_0[r])));
			let t70 = ix_on(t38, t15);
			let t71 = ld_u64((t67.as_ptr() as *const u8).wrapping_add(8) as *const u8, t70, 16);
			x14_8 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t71[r], x14_8[r])));
			let t72: R<1> = R([vandq_u32(t38[0], live[0])]);
			let t73: R<1> = R([vaddq_u32(x16[0], t24[0])]);
			let t74 = x16;
			x16 = t73;
		}
		x19 = ibb7674d75d83d8a0(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, x4, x3, x2);
		let t75 = ix_on(live, t0);
		let t76 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t75, 192);
		let t77: R<1> = R([x19[0]]);
		let t78 = t76 + cat_w(t77, Z1);
		sta_u64(t78, live, x10);
		let t79 = ix_on(live, t0);
		let t80 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t79, 192);
		let t81 = splat(8u32);
		let t82: R<1> = R([vaddq_u32(x19[0], t81[0])]);
		let t83: R<1> = R([t82[0]]);
		let t84 = t80 + cat_w(t83, Z1);
		sta_u64(t84, live, x11);
		let t85 = ix_on(live, t0);
		let t86 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t85, 192);
		let t87 = splat(16u32);
		let t88: R<1> = R([vaddq_u32(x19[0], t87[0])]);
		let t89: R<1> = R([t88[0]]);
		let t90 = t86 + cat_w(t89, Z1);
		sta_u64(t90, live, x13_0);
		let t91 = ix_on(live, t0);
		let t92 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t91, 192);
		let t93 = splat(24u32);
		let t94: R<1> = R([vaddq_u32(x19[0], t93[0])]);
		let t95: R<1> = R([t94[0]]);
		let t96 = t92 + cat_w(t95, Z1);
		sta_u64(t96, live, x13_8);
		let t97 = ix_on(live, t0);
		let t98 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t97, 192);
		let t99 = splat(32u32);
		let t100: R<1> = R([vaddq_u32(x19[0], t99[0])]);
		let t101: R<1> = R([t100[0]]);
		let t102 = t98 + cat_w(t101, Z1);
		sta_u64(t102, live, x14_0);
		let t103 = ix_on(live, t0);
		let t104 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t103, 192);
		let t105 = splat(40u32);
		let t106: R<1> = R([vaddq_u32(x19[0], t105[0])]);
		let t107: R<1> = R([t106[0]]);
		let t108 = t104 + cat_w(t107, Z1);
		sta_u64(t108, live, x14_8);
		let t109 = ix_on(live, t0);
		let t110 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t109, 192);
		let t111 = splat(56u32);
		let t112: R<1> = R([vaddq_u32(x19[0], t111[0])]);
		let t113: R<1> = R([t112[0]]);
		let t114 = t110 + cat_w(t113, Z1);
		sta_u32(t114, live, x15);
	}
}

/// `wv_seeds`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8969a1015fadead2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: u32) -> u32 {
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6 = (x2.wrapping_add(352usize) as *const u32).read_unaligned();
	let mut t0: bool = x5 != 3u32;
	if t0 {
		t0 = x5 != 5u32;
	}
	let mut t1: bool = t0;
	if t1 {
		t1 = x6 != 0u32;
	}
	let mut t2: bool = t1;
	if t2 {
		t2 = (x2.wrapping_add(356usize) as *const u32).read_unaligned() != 0u32;
	}
	if t2 {
		res = 0u32;
		return res;
	}
	if ((x5) == (5u32)) {
		let t3 = i95883d5f5c3defea(l, lid0, live, x2);
		res = (x0.wrapping_add(600usize) as *const u32).read_unaligned().wrapping_mul(t3);
		return res;
	}
	if ((x5) == (6u32)) {
		let t4: u32;
		if (((x4.wrapping_add(344usize) as *const u64).read_unaligned()) != (0u64)) {
			t4 = 0u32;
		} else {
			t4 = (x0.wrapping_add(576usize) as *const u32).read_unaligned();
		}
		res = t4;
		return res;
	}
	if ((x5) == (0u32)) {
		let t5 = iedeb8262966b3b5c(l, lid0, live, x1);
		res = (x0.wrapping_add(532usize) as *const u32).read_unaligned().wrapping_add((x0.wrapping_add(592usize) as *const u32).read_unaligned()).wrapping_mul(t5);
		return res;
	}
	if ((x5) == (1u32)) {
		res = (x0.wrapping_add(544usize) as *const u32).read_unaligned().wrapping_add((x0.wrapping_add(576usize) as *const u32).read_unaligned());
		return res;
	}
	let mut t6: bool = x5 == 2u32;
	if t6 {
		t6 = x6 >= 2u32;
	}
	let mut t7: bool = t6;
	if t7 {
		t7 = (x2.wrapping_add(364usize) as *const u32).read_unaligned() != 2u32;
	}
	if t7 {
		let t8 = iaf5fc2e7cff61c76(l, lid0, live, x0, x2);
		res = (x0.wrapping_add(568usize) as *const u32).read_unaligned().wrapping_sub(t8);
		return res;
	}
	if ((x5) == (2u32)) {
		let t9 = iaf5fc2e7cff61c76(l, lid0, live, x0, x2);
		res = (x0.wrapping_add(552usize) as *const u32).read_unaligned().wrapping_sub(t9).wrapping_add((x0.wrapping_add(576usize) as *const u32).read_unaligned());
		return res;
	}
	let mut t10: bool = x5 == 4u32;
	if t10 {
		t10 = (x2.wrapping_add(364usize) as *const u32).read_unaligned() == 0u32;
	}
	if t10 {
		res = 0u32;
		return res;
	}
	if ((x6) != (0u32)) {
		res = (x0.wrapping_add(560usize) as *const u32).read_unaligned().wrapping_mul((x3.wrapping_add(320usize) as *const u32).read_unaligned());
		return res;
	}
	let t11 = i95883d5f5c3defea(l, lid0, live, x2);
	res = (x0.wrapping_add(560usize) as *const u32).read_unaligned().wrapping_mul(t11);
	return res;
}

/// `clif_f16_get`.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i89862a7674892ff4(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: u32, x3: R<1>) -> R<2> {
	let [mut x4, mut x5] = [Z1; 2];
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	x4 = ie7b0a19cc4546f6b(l, lid0, live, x0, x1, x2);
	let t0: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	x5 = id5fca817e27ac488(l, lid0, live, x0, x1, 1u32.wrapping_add(x2), t0);
	x6 = i021962cfc8765814(l, lid0, live, x4);
	let t1 = splat(1023u32);
	let t2: R<1> = R([vandq_u32(x3[0], t1[0])]);
	let t3: R<1> = R([vmulq_u32(t2[0], x4[0])]);
	let t4 = id91c8f241d35c9b0(l, lid0, live, x0, x1, x5, t3, 8u32);
	x7 = t4 & x6;
	let t5 = eq64(x7, x6);
	let mut t6 = Z2;
	let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
	if any(&t7) {
		let t9: R<2>;
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t14 = [0u32; 32];
			let mut t15 = t10;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ibda2be0d5585d43e(l, lid0, ((t11[16 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, ((t12[16 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x2.wrapping_add(1u32), t13[j]);
				let t17: u64 = t16;
				t14[j] = t17 as u32;
				t14[16 + j] = (t17 >> 32) as u32;
			}
			t9 = core::mem::transmute::<[u32; 32], R<2>>(t14);
		} else {
			t9 = ib940b9b5d8b706a0(l, lid0, t7, x0, x1, x2.wrapping_add(1u32), x3);
		}
		t6 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t9[r], t6[r])));
	}
	{
		t6 = R(core::array::from_fn(|r| vbslq_u32(t8[0], x7[r], t6[r])));
	}
	res = t6;
	return res;
}

/// `wv_held_before`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8989df5b0d0f9b80(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>, x4: R<1>, x5: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat64(x1 as usize as u64);
	let t1 = i5fc9e3d704c246fd(l, lid0, live, t0, x5, 2u32);
	res = i2126f0f910b3a237(l, lid0, live, arg0, x2, x3, x4, t1);
	return res;
}

/// `ch_pv_arity`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i89d6708b91dc8cc6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2b: *const u8, x2i: u32, x3: R<1>) -> R<1> {
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4294967294u32);
	let t1: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = iota(x2i);
		let t4 = ix_on(t2, t3);
		let t5 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t4, 128);
		let t6: R<1>;
		let t7 = bits(&t2);
		if t7.count_ones() <= 2 {
			let t8 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t9 = core::mem::transmute::<R<1>, [u32; 16]>(t5);
			let mut t10 = [0u32; 16];
			let mut t11 = t7;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), ((t8[16 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j], 16u32);
				t10[j] = t12;
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t10);
		} else {
			t6 = ie9dee7158312ecf0(l, lid0, t2, x1, t5, 16u32);
		}
		let t13: R<1>;
		let t14 = bits(&t2);
		if t14.count_ones() <= 2 {
			let t15 = core::mem::transmute::<R<1>, [u32; 16]>(t6);
			let mut t16 = [0u32; 16];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = idcf82539536700f9(l, lid0, splat(u32::MAX), t15[j]);
				t16[j] = t18;
			}
			t13 = core::mem::transmute::<[u32; 16], R<1>>(t16);
		} else {
			t13 = i2b891e2335a1efd6(l, lid0, t2, t6);
		}
		res = R([vbslq_u32(t2[0], t13[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x4 = i3e6040d8e6068cfa(l, lid0, live, x0, x1, x2b, x2i, x3);
		let t19 = splat(4294967295u32);
		let t20: R<1> = R([vcneq_u32(x4[0], t19[0])]);
		let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
		if any(&t21) {
			let t22: R<1>;
			let t23 = bits(&t21);
			if t23.count_ones() <= 2 {
				let t24 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
				let t25 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut t26 = [0u32; 16];
				let mut t27 = t23;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), ((t24[16 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], 12u32);
					t26[j] = t28;
				}
				t22 = core::mem::transmute::<[u32; 16], R<1>>(t26);
			} else {
				t22 = ie9dee7158312ecf0(l, lid0, t21, x1, x4, 12u32);
			}
			let t29 = splat(1u32);
			let t30: R<1> = R([vaddq_u32(t22[0], t29[0])]);
			res = R([vbslq_u32(t21[0], t30[0], res[0])]);
			live = R([vbicq_u32(live[0], t21[0])]);
		}
		if any(&live) {
			let t31 = iota(x2i);
			let t32 = ix_on(live, t31);
			let t33 = ld_u64(x2b as *const u8, t32, 128);
			let t34 = ix_on(live, t31);
			let t35 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t34, 128);
			let t36 = i7d19448374910ed6(l, lid0, live, x0, x3);
			let t37 = i4482cd6f36c0d1a2(l, lid0, live, x0, x3);
			let t38 = ibecb21b3fae94846(l, lid0, live, x0, t33, t35, t36, t37);
			res = R([vbslq_u32(live[0], t38[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `consolidate_enckeys_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a3d8a2070828d12(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i56621dd61f351bb8(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i56621dd61f351bb8(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `sk_group_add_own`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a52a6466509979c(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, arg8: *const u8) {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x12: bool = false;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x11 = Z1;
	let [mut x10, mut x13] = [Z2; 2];
	let mut live = splat(u32::MAX);
	x6 = i089732c819d78a5d(l, lid0, splat(u32::MAX), x1);
	x7 = 0u32;
	loop {
		if !(x7 < x6) { break; }
		x8 = x3.wrapping_add(x7);
		x9 = (x0.wrapping_add(8usize) as *const u64).read_unaligned() as u32;
		let t0 = iota(x8);
		let t1 = splat(x6);
		let t2: R<1> = R([vcltq_u32(t0[0], t1[0])]);
		let mut t3 = Z2;
		let t4: R<1> = R([vmvnq_u32(t2[0])]);
		if any(&t2) {
			let t5 = splat(x2);
			let t6 = i53a66157b2824fb0(l, lid0, t2, x1, t0, t5);
			t3 = R(core::array::from_fn(|r| vbslq_u32(t2[0], t6[r], t3[r])));
		}
		{
			let t7 = splat64(0i64 as u64);
			t3 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t7[r], t3[r])));
		}
		x10 = t3;
		let mut t8 = splat(if x9 == 3u32 { u32::MAX } else { 0 });
		if !(((x9) == (3u32))) {
			let mut t9 = splat(if x9 == 1u32 { u32::MAX } else { 0 });
			if (((x9) == (1u32))) {
				let t10 = splat(x6);
				let t11: R<1> = R([vcgeq_u32(t0[0], t10[0])]);
				let t12: R<1> = R([vmvnq_u32(t11[0])]);
				let mut t13: R<1> = t11;
				if any(&t12) {
					let t14: R<1>;
					let t15 = bits(&t12);
					if t15.count_ones() <= 2 {
						let t16 = core::mem::transmute::<R<2>, [u32; 32]>(x10);
						let mut t17 = [0u32; 16];
						let mut t18 = t15;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19 = i59dd0bb06de017a5(l, lid0, splat(u32::MAX), x0, ((t16[16 + j] as u64) << 32 | t16[j] as u64) as i64);
							t17[j] = t19;
						}
						t14 = core::mem::transmute::<[u32; 16], R<1>>(t17);
					} else {
						t14 = ifc23fee657993e91(l, lid0, t12, x0, x10);
					}
					let t20 = splat(4294967295u32);
					let t21: R<1> = R([vcneq_u32(t14[0], t20[0])]);
					t13 = R([vbslq_u32(t12[0], t21[0], t13[0])]);
				}
				t9 = t13;
			}
			t8 = t9;
		}
		x11 = t8;
		let mut t22 = Z1;
		let t23: R<1> = R([vmvnq_u32(x11[0])]);
		{
			let t24 = splat(1u32);
			t22 = R([vbslq_u32(x11[0], t24[0], t22[0])]);
		}
		{
			let t25 = Z1;
			t22 = R([vbslq_u32(t23[0], t25[0], t22[0])]);
		}
		let t26 = i84c8f47fe652d41b(l, lid0, splat(u32::MAX), t22, x3, x4, arg8);
		let t27 = splat(t26);
		let t28 = i1f7bb67239c20698(l, lid0, splat(u32::MAX), t27, x3, arg8);
		x12 = t28 != 0u32;
		if x12 {
			let t29 = splat(x6);
			let t30: R<1> = R([vcltq_u32(t0[0], t29[0])]);
			let mut t31 = Z2;
			let t32: R<1> = R([vmvnq_u32(t30[0])]);
			if any(&t30) {
				let t33 = i67a33d1755c73771(l, lid0, t30, x0, x10);
				t31 = R(core::array::from_fn(|r| vbslq_u32(t30[0], t33[r], t31[r])));
			}
			{
				let t34 = splat64(0u64);
				t31 = R(core::array::from_fn(|r| vbslq_u32(t32[0], t34[r], t31[r])));
			}
			x13 = t31;
			let t35 = splat(65535u32);
			let t36: R<1> = R([vandq_u32(x13[0], t35[0])]);
			x14 = i1900aeba042390b3(l, lid0, splat(u32::MAX), t36, x3, x4, arg8);
			let t37 = shr64(x13, 16u64 as u32);
			let t38: R<1> = R([t37[0]]);
			x15 = i1900aeba042390b3(l, lid0, splat(u32::MAX), t38, x3, x4, arg8);
			let t39 = eq64(x13, splat64(1u64));
			let mut t40 = Z1;
			let t41: R<1> = R([vmvnq_u32(t39[0])]);
			{
				let t42 = splat(1u32);
				t40 = R([vbslq_u32(t39[0], t42[0], t40[0])]);
			}
			{
				let t43 = Z1;
				t40 = R([vbslq_u32(t41[0], t43[0], t40[0])]);
			}
			x16 = i1900aeba042390b3(l, lid0, splat(u32::MAX), t40, x3, x4, arg8);
			if (((x3) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x3) as u64) || ((0u32) as u64) > ((x3) as u64 + 15))) {
			} else {
				let t44 = iota(x3);
				let t45 = Z1;
				let t46: R<1> = R([vceqq_u32(t44[0], t45[0])]);
				let t47: R<1> = R([vandq_u32(live[0], t46[0])]);
				{
					let t48: u32;
					if (((x6).wrapping_sub(x7)) < (x4)) {
						t48 = x6.wrapping_sub(x7);
					} else {
						t48 = x4;
					}
					if any(&t47) { (x0 as *mut u64).write_unaligned((x0 as *const u64).read_unaligned().wrapping_add(t48 as u64)); }
					if ((x9) == (1u32)) {
						if any(&t47) { (x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add((x14 as u64).wrapping_add((x15 as u64).wrapping_shl(16u64 as u32)))); }
						if any(&t47) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(x16 as u64)); }
					}
				}
			}
		} else {
			let t49 = iota(x3);
			let t50 = Z1;
			let t51: R<1> = R([vceqq_u32(t49[0], t50[0])]);
			if any(&t51) {
				let t52: u32;
				if (((x6).wrapping_sub(x7)) < (x4)) {
					t52 = x6;
				} else {
					t52 = x7.wrapping_add(x4);
				}
				i4c61aa3c7d0f9cf3(l, lid0, t51, x0, x1, x2, x7, t52);
			}
		}
		i1524a186ede64168(l, lid0, splat(u32::MAX));
		x7 = x7.wrapping_add(x4);
	}
}

/// `delta_wide_grid`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a5db54fa690bdfb(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8) {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	x2 = i17446045e25d06db(l, lid0, arg5, x1);
	x3 = 0u32;
	x4 = 0u32;
	loop {
		if !(x4 < (x1.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
		(x2.wrapping_add((3u32.wrapping_add(x4) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
		x3 = x3.wrapping_add((arg5.wrapping_add((x4.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)).wrapping_add(137u32 & (!15u32)).wrapping_add(64u32).wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	(x2.wrapping_add((3u32.wrapping_add((x1.wrapping_add(8usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x2.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `delta_net_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a6b9dccd7edd325(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9] = [Z1; 4];
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x1i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t2, 80);
		let t4 = splat(x4);
		let t5: R<1> = R([vcltq_u32(t4[0], t3[0])]);
		t0 = R([vandq_u32(t0[0], t5[0])]);
		if !any(&t0) { break; }
		let t6 = splat(x4);
		let t7 = i81ec57fa4bfb0930(l, lid0, t0, x1b, x1i, x2, t6);
		let t8: R<2>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
			let t11 = core::mem::transmute::<R<2>, [u32; 32]>(t7);
			let mut t12 = [0u32; 32];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t10[16 + j] as u64) << 32 | t10[j] as u64, (t11[16 + j] as u64) << 32 | t11[j] as u64);
				let t15: u64 = t14;
				t12[j] = t15 as u32;
				t12[16 + j] = (t15 >> 32) as u32;
			}
			t8 = core::mem::transmute::<[u32; 32], R<2>>(t12);
		} else {
			let t16 = splat64(0u64);
			t8 = i9746db4fcee249a6(l, lid0, t0, t16, 0u32, x3, t7);
		}
		x3 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t8[r], x3[r])));
		let t17: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t18 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t19 = splat64(0u64);
	let t20 = splat64(24301u64);
	x3 = i9746db4fcee249a6(l, lid0, live, t19, 0u32, x3, t20);
	let t21 = iota(x0i);
	let t22 = ix_on(live, t21);
	let t23 = ld_u64(x0b as *const u8, t22, 80);
	x5 = i57147dbb4485bbdb(l, lid0, live, t23);
	let t24 = addrs_w(x5, live);
	let t25 = ix_on(live, t21);
	let t26 = ld_u64(x0b as *const u8, t25, 80);
	let t27 = t26 + splat64(632u64);
	x6 = lda_u32(t27, live);
	let t28: R<1> = R([x3[0]]);
	x7 = R([vandq_u32(t28[0], x6[0])]);
	let mut t29 = live;
	loop {
		let t30 = splat(if true { u32::MAX } else { 0 });
		t29 = R([vandq_u32(t29[0], t30[0])]);
		if !any(&t29) { break; }
		let t31: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t32: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t33 = cat_w(t31, t32);
		let t34 = x5 + t33;
		let t35: R<1>;
		let t36 = bits(&t29);
		if t36.count_ones() <= 2 {
			let t37 = core::mem::transmute::<R<2>, [u32; 32]>(t34);
			let mut t38 = [0u32; 16];
			let mut t39 = t36;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t37[16 + j] as u64) << 32 | t37[j] as u64) as u64 as usize as *const u8);
				t38[j] = t40;
			}
			t35 = core::mem::transmute::<[u32; 16], R<1>>(t38);
		} else {
			t35 = i37864869d0862691(l, lid0, t29, t34);
		}
		x8 = t35;
		let t41 = Z1;
		let t42: R<1> = R([vceqq_u32(x8[0], t41[0])]);
		let t43: R<1> = R([vandq_u32(t29[0], t42[0])]);
		{
			let t44 = splat(0i32 as u32);
			res = R([vbslq_u32(t43[0], t44[0], res[0])]);
			live = R([vbicq_u32(live[0], t43[0])]);
		}
		let t45: R<1> = R([vandq_u32(t29[0], live[0])]);
		if any(&t45) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t46 = t45;
			loop {
				let t47 = iota(x1i);
				let t48 = ix_on(t46, t47);
				let t49 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t48, 80);
				let t50 = splat(x10);
				let t51: R<1> = R([vcltq_u32(t50[0], t49[0])]);
				let t52: R<1> = R([vandq_u32(t51[0], x9[0])]);
				t46 = R([vandq_u32(t46[0], t52[0])]);
				if !any(&t46) { break; }
				let t53 = ix_on(t46, t21);
				let t54 = ld_u64(x0b as *const u8, t53, 80);
				let t55 = splat(1u32);
				let t56: R<1> = R([vsubq_u32(x8[0], t55[0])]);
				let t57: R<2>;
				let t58 = bits(&t46);
				if t58.count_ones() <= 2 {
					let t59 = core::mem::transmute::<R<2>, [u32; 32]>(t54);
					let t60 = core::mem::transmute::<R<1>, [u32; 16]>(t56);
					let mut t61 = [0u32; 32];
					let mut t62 = t58;
					while t62 != 0 {
						let j = t62.trailing_zeros() as usize;
						t62 &= t62 - 1;
						let t63 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t59[16 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t60[j], x10);
						let t64: u64 = t63 as u64;
						t61[j] = t64 as u32;
						t61[16 + j] = (t64 >> 32) as u32;
					}
					t57 = core::mem::transmute::<[u32; 32], R<2>>(t61);
				} else {
					let t65 = splat(x10);
					t57 = ida10d64194e4ab8c(l, lid0, t46, t54, t56, t65);
				}
				let t66 = splat(x10);
				let t67 = i81ec57fa4bfb0930(l, lid0, t46, x1b, x1i, x2, t66);
				let t68 = eq64(t57, t67);
				x9 = R([vbslq_u32(t46[0], t68[0], x9[0])]);
				let t69: R<1> = R([vandq_u32(t46[0], live[0])]);
				let t70 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t71: R<1> = R([vandq_u32(t45[0], x9[0])]);
			if any(&t71) {
				let t72 = ix_on(t71, t21);
				let t73 = ld_u64(x0b as *const u8, t72, 80);
				let t74: R<1>;
				let t75 = bits(&t71);
				if t75.count_ones() <= 2 {
					let t76 = core::mem::transmute::<R<2>, [u32; 32]>(t73);
					let t77 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
					let mut t78 = [0u32; 16];
					let mut t79 = t75;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i97e47de068cd17ae(l, lid0, splat(u32::MAX), ((t76[16 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8, t77[j]);
						t78[j] = t80 as u32;
					}
					t74 = core::mem::transmute::<[u32; 16], R<1>>(t78);
				} else {
					t74 = icf1759c879d72208(l, lid0, t71, t73, x7);
				}
				res = R([vbslq_u32(t71[0], t74[0], res[0])]);
				live = R([vbicq_u32(live[0], t71[0])]);
			}
		}
		let t81: R<1> = R([vandq_u32(t29[0], live[0])]);
		let t82 = splat(1u32);
		let t83: R<1> = R([vaddq_u32(x7[0], t82[0])]);
		x7 = R([vandq_u32(t83[0], x6[0])]);
		t29 = R([vandq_u32(t29[0], live[0])]);
	}
	res
}

/// `consolidate_open_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a736af0189a1ff8(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `sk_counter_add`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a9a5e70d8177ca8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: i64) {
	let mut x3 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	x3 = ie2ce9d5c0b08a4d6(l, lid0, live, x1);
	let t0 = ix_on(live, x3);
	let t1 = x0.wrapping_add(336usize) as *const u32;
	let mut t2 = Z1;
	let t3 = words1(t0);
	t2 = ldj_u32(|j| t1.add(t3[j] as usize) as *const u8);
	let t4 = i8fa391c66739d81b(l, lid0, live, x1);
	let t5 = splat(x2 as u32);
	let t6: R<1> = R([vmulq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vaddq_u32(t2[0], t6[0])]);
	let t8 = words1(x3);
	stj_u32(live, t7, |j| (x0.wrapping_add(336usize) as *mut u32).add(t8[j] as usize) as *mut u8);
}

/// `wave_seed_seed_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b03af649d2a7577(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let [mut x16, mut x17, mut x18, mut x19, mut x22] = [Z1; 5];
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		x15 = i50f14941f585e4f8(l, lid0, live, x13);
		let t11 = splat64(x13 as usize as u64);
		let t12 = Z1;
		x16 = i5eb6b67aede8ef98(l, lid0, live, t11, t0, t12);
		x18 = t12;
		x19 = t12;
		if ((x14) == (0u32)) {
			x20 = (x11.wrapping_add(532usize) as *const u32).read_unaligned();
			x21 = x20.wrapping_add((x11.wrapping_add(592usize) as *const u32).read_unaligned());
			let t13 = splat(x21);
			let mut t14x = [0u32; 16];
			let mut t14y = [0u32; 16];
			for r in 0..1 { vst1q_u32(t14x.as_mut_ptr().add(16 * r), t0[r]); vst1q_u32(t14y.as_mut_ptr().add(16 * r), t13[r]); }
			for j in 0..16 { t14x[j] = (t14x[j] as u32).checked_rem(t14y[j] as u32).unwrap_or(0) as u32; }
			x22 = R([vld1q_u32(t14x.as_ptr().add(0))]);
			let t15 = splat(x20);
			let t16: R<1> = R([vcltq_u32(x22[0], t15[0])]);
			let mut t17 = Z1;
			let t18: R<1> = R([vandq_u32(live[0], t16[0])]);
			let t19: R<1> = R([vbicq_u32(live[0], t16[0])]);
			if any(&t18) {
				let t20: R<1>;
				let t21 = bits(&t18);
				if t21.count_ones() <= 2 {
					let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x22);
					let mut t23 = [0u32; 16];
					let mut t24 = t21;
					while t24 != 0 {
						let j = t24.trailing_zeros() as usize;
						t24 &= t24 - 1;
						let t25 = if0fc942ef121545b(l, lid0, splat(u32::MAX), x11, 532u32, t22[j]);
						t23[j] = t25;
					}
					t20 = core::mem::transmute::<[u32; 16], R<1>>(t23);
				} else {
					t20 = i18020c1d9e92c5db(l, lid0, t18, x11, 532u32, x22);
				}
				t17 = R([vbslq_u32(t18[0], t20[0], t17[0])]);
			}
			if any(&t19) {
				let t26 = splat(x20);
				let t27: R<1> = R([vsubq_u32(x22[0], t26[0])]);
				let t28: R<1>;
				let t29 = bits(&t19);
				if t29.count_ones() <= 2 {
					let t30 = core::mem::transmute::<R<1>, [u32; 16]>(t27);
					let mut t31 = [0u32; 16];
					let mut t32 = t29;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = if0fc942ef121545b(l, lid0, splat(u32::MAX), x11, 592u32, t30[j]);
						t31[j] = t33;
					}
					t28 = core::mem::transmute::<[u32; 16], R<1>>(t31);
				} else {
					t28 = i18020c1d9e92c5db(l, lid0, t19, x11, 592u32, t27);
				}
				t17 = R([vbslq_u32(t19[0], t28[0], t17[0])]);
			}
			x17 = t17;
			let t34 = splat(x21);
			let mut t35x = [0u32; 16];
			let mut t35y = [0u32; 16];
			for r in 0..1 { vst1q_u32(t35x.as_mut_ptr().add(16 * r), t0[r]); vst1q_u32(t35y.as_mut_ptr().add(16 * r), t34[r]); }
			for j in 0..16 { t35x[j] = (t35x[j] as u32).checked_div(t35y[j] as u32).unwrap_or(0) as u32; }
			x18 = R([vld1q_u32(t35x.as_ptr().add(0))]);
		} else {
			if ((x14) == (1u32)) {
				x23 = (x11.wrapping_add(544usize) as *const u32).read_unaligned();
				let t36 = splat(x23);
				let t37: R<1> = R([vcltq_u32(t0[0], t36[0])]);
				let mut t38 = Z1;
				let t39: R<1> = R([vandq_u32(live[0], t37[0])]);
				let t40: R<1> = R([vbicq_u32(live[0], t37[0])]);
				if any(&t39) {
					let t41: R<1>;
					let t42 = bits(&t39);
					if t42.count_ones() <= 2 {
						let mut t43 = [0u32; 16];
						let mut t44 = t42;
						while t44 != 0 {
							let j = t44.trailing_zeros() as usize;
							t44 &= t44 - 1;
							let t45 = if0fc942ef121545b(l, lid0, splat(u32::MAX), x11, 544u32, x10.wrapping_add(j as u32));
							t43[j] = t45;
						}
						t41 = core::mem::transmute::<[u32; 16], R<1>>(t43);
					} else {
						t41 = i18020c1d9e92c5db(l, lid0, t39, x11, 544u32, t0);
					}
					t38 = R([vbslq_u32(t39[0], t41[0], t38[0])]);
				}
				if any(&t40) {
					let t46: R<1>;
					let t47 = bits(&t40);
					if t47.count_ones() <= 2 {
						let mut t48 = [0u32; 16];
						let mut t49 = t47;
						while t49 != 0 {
							let j = t49.trailing_zeros() as usize;
							t49 &= t49 - 1;
							let t50 = if0fc942ef121545b(l, lid0, splat(u32::MAX), x11, 576u32, x10.wrapping_sub(x23).wrapping_add(j as u32));
							t48[j] = t50;
						}
						t46 = core::mem::transmute::<[u32; 16], R<1>>(t48);
					} else {
						let t51 = iota(x10.wrapping_sub(x23));
						t46 = i18020c1d9e92c5db(l, lid0, t40, x11, 576u32, t51);
					}
					t38 = R([vbslq_u32(t40[0], t46[0], t38[0])]);
				}
				x17 = t38;
			} else {
				if ((x14) == (2u32)) {
					x24 = iaf5fc2e7cff61c76(l, lid0, live, x11, x12);
					x25 = (x11.wrapping_add(552usize) as *const u32).read_unaligned().wrapping_sub(x24);
					let t52 = splat(x25);
					let t53: R<1> = R([vcltq_u32(t0[0], t52[0])]);
					let mut t54 = Z1;
					let t55: R<1> = R([vandq_u32(live[0], t53[0])]);
					let t56: R<1> = R([vbicq_u32(live[0], t53[0])]);
					if any(&t55) {
						let t57: R<1>;
						let t58 = bits(&t55);
						if t58.count_ones() <= 2 {
							let mut t59 = [0u32; 16];
							let mut t60 = t58;
							while t60 != 0 {
								let j = t60.trailing_zeros() as usize;
								t60 &= t60 - 1;
								let t61 = if0fc942ef121545b(l, lid0, splat(u32::MAX), x11, 552u32, x10.wrapping_add(x24).wrapping_add(j as u32));
								t59[j] = t61;
							}
							t57 = core::mem::transmute::<[u32; 16], R<1>>(t59);
						} else {
							let t62 = iota(x10.wrapping_add(x24));
							t57 = i18020c1d9e92c5db(l, lid0, t55, x11, 552u32, t62);
						}
						t54 = R([vbslq_u32(t55[0], t57[0], t54[0])]);
					}
					if any(&t56) {
						let t63: R<1>;
						let t64 = bits(&t56);
						if t64.count_ones() <= 2 {
							let mut t65 = [0u32; 16];
							let mut t66 = t64;
							while t66 != 0 {
								let j = t66.trailing_zeros() as usize;
								t66 &= t66 - 1;
								let t67 = if0fc942ef121545b(l, lid0, splat(u32::MAX), x11, 576u32, x10.wrapping_sub(x25).wrapping_add(j as u32));
								t65[j] = t67;
							}
							t63 = core::mem::transmute::<[u32; 16], R<1>>(t65);
						} else {
							let t68 = iota(x10.wrapping_sub(x25));
							t63 = i18020c1d9e92c5db(l, lid0, t56, x11, 576u32, t68);
						}
						t54 = R([vbslq_u32(t56[0], t63[0], t54[0])]);
					}
					x17 = t54;
				} else {
					if ((x14) == (6u32)) {
						x17 = i18020c1d9e92c5db(l, lid0, live, x11, 576u32, t0);
					} else {
						if ((x14) == (5u32)) {
							x26 = (x11.wrapping_add(600usize) as *const u32).read_unaligned();
							let t69 = splat(x26);
							let mut t70x = [0u32; 16];
							let mut t70y = [0u32; 16];
							for r in 0..1 { vst1q_u32(t70x.as_mut_ptr().add(16 * r), t0[r]); vst1q_u32(t70y.as_mut_ptr().add(16 * r), t69[r]); }
							for j in 0..16 { t70x[j] = (t70x[j] as u32).checked_rem(t70y[j] as u32).unwrap_or(0) as u32; }
							let t71: R<1> = R([vld1q_u32(t70x.as_ptr().add(0))]);
							x17 = i18020c1d9e92c5db(l, lid0, live, x11, 600u32, t71);
							let t72 = splat(x26);
							let mut t73x = [0u32; 16];
							let mut t73y = [0u32; 16];
							for r in 0..1 { vst1q_u32(t73x.as_mut_ptr().add(16 * r), t0[r]); vst1q_u32(t73y.as_mut_ptr().add(16 * r), t72[r]); }
							for j in 0..16 { t73x[j] = (t73x[j] as u32).checked_div(t73y[j] as u32).unwrap_or(0) as u32; }
							x18 = R([vld1q_u32(t73x.as_ptr().add(0))]);
							let t74 = splat(8u32);
							let t75: R<1> = R([vmulq_u32(t74[0], x18[0])]);
							let t76 = splat(1u32);
							let t77: R<1> = R([vaddq_u32(t75[0], t76[0])]);
							let t78 = splat(4u32);
							let t79: R<1> = R([vmulq_u32(t78[0], t77[0])]);
							let t80 = splat(480u32);
							let t81: R<1> = R([vaddq_u32(t80[0], t79[0])]);
							let t82 = ix_on(live, t81);
							x19 = ld_u32(x12 as *const u8, t82, 1);
						} else {
							x27 = (x11.wrapping_add(560usize) as *const u32).read_unaligned();
							let t83 = splat(x27);
							let mut t84x = [0u32; 16];
							let mut t84y = [0u32; 16];
							for r in 0..1 { vst1q_u32(t84x.as_mut_ptr().add(16 * r), t0[r]); vst1q_u32(t84y.as_mut_ptr().add(16 * r), t83[r]); }
							for j in 0..16 { t84x[j] = (t84x[j] as u32).checked_rem(t84y[j] as u32).unwrap_or(0) as u32; }
							let t85: R<1> = R([vld1q_u32(t84x.as_ptr().add(0))]);
							x17 = i18020c1d9e92c5db(l, lid0, live, x11, 560u32, t85);
							let t86: R<1>;
							if (((x12.wrapping_add(352usize) as *const u32).read_unaligned()) != (0u32)) {
								let t87 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
								let t88 = splat(x27);
								let mut t89x = [0u32; 16];
								let mut t89y = [0u32; 16];
								for r in 0..1 { vst1q_u32(t89x.as_mut_ptr().add(16 * r), t0[r]); vst1q_u32(t89y.as_mut_ptr().add(16 * r), t88[r]); }
								for j in 0..16 { t89x[j] = (t89x[j] as u32).checked_div(t89y[j] as u32).unwrap_or(0) as u32; }
								let t90: R<1> = R([vld1q_u32(t89x.as_ptr().add(0))]);
								let t91 = splat(4u32);
								let t92: R<1> = R([vmulq_u32(t91[0], t90[0])]);
								let t93 = splat(384u32);
								let t94: R<1> = R([vaddq_u32(t93[0], t92[0])]);
								let t95 = ix_on(live, t94);
								t86 = ld_u32(t87 as *const u8, t95, 1);
							} else {
								let t96 = splat(x27);
								let mut t97x = [0u32; 16];
								let mut t97y = [0u32; 16];
								for r in 0..1 { vst1q_u32(t97x.as_mut_ptr().add(16 * r), t0[r]); vst1q_u32(t97y.as_mut_ptr().add(16 * r), t96[r]); }
								for j in 0..16 { t97x[j] = (t97x[j] as u32).checked_div(t97y[j] as u32).unwrap_or(0) as u32; }
								t86 = R([vld1q_u32(t97x.as_ptr().add(0))]);
							}
							x18 = t86;
							let t98 = splat(8u32);
							let t99: R<1> = R([vmulq_u32(t98[0], x18[0])]);
							let t100 = splat(1u32);
							let t101: R<1> = R([vaddq_u32(t99[0], t100[0])]);
							let t102 = splat(4u32);
							let t103: R<1> = R([vmulq_u32(t102[0], t101[0])]);
							let t104 = splat(480u32);
							let t105: R<1> = R([vaddq_u32(t104[0], t103[0])]);
							let t106 = ix_on(live, t105);
							x19 = ld_u32(x12 as *const u8, t106, 1);
						}
					}
				}
			}
		}
		x28 = 0u32;
		loop {
			if !(x28 < x15) { break; }
			let t107 = splat(4u32.wrapping_mul(x28));
			let t108: R<1> = R([vaddq_u32(x16[0], t107[0])]);
			let t109 = words1(t108);
			stj_u32(live, t12, |j| (x13 as *mut u8).add(t109[j] as usize * 1));
			let t110 = x28;
			x28 = x28.wrapping_add(1u32);
		}
		let t111: R<1> = R([vaddq_u32(x16[0], t12[0])]);
		let t112 = words1(t111);
		stj_u32(live, x17, |j| (x13 as *mut u8).add(t112[j] as usize * 1));
		let t113 = splat(4u32);
		let t114: R<1> = R([vaddq_u32(x16[0], t113[0])]);
		let t115 = words1(t114);
		stj_u32(live, x18, |j| (x13 as *mut u8).add(t115[j] as usize * 1));
		let t116 = splat(8u32);
		let t117: R<1> = R([vaddq_u32(x16[0], t116[0])]);
		let t118 = splat(1u32);
		let t119 = words1(t117);
		stj_u32(live, t118, |j| (x13 as *mut u8).add(t119[j] as usize * 1));
		if ((x15) > (4u32)) {
			let t120 = splat(16u32);
			let t121: R<1> = R([vaddq_u32(x16[0], t120[0])]);
			let t122 = words1(t121);
			stj_u32(live, x19, |j| (x13 as *mut u8).add(t122[j] as usize * 1));
		}
	}
}

/// `ch_rank_of`.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b07f8032fc373b4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: R<2>, x4: R<2>, x5: R<1>, x6: R<1>, x7: R<1>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x13 = [[0u8; 208]; 16];
	let mut x27 = [[0u8; 208]; 16];
	let mut x30 = [[0u8; 208]; 16];
	let mut x21: u32 = 0;
	let mut x26: u32 = 0;
	let mut x33: u32 = 0;
	let mut x38: u32 = 0;
	let [mut x9, mut x11, mut x12, mut x14, mut x20, mut x22, mut x23, mut x24, mut x25, mut x28, mut x29, mut x31, mut x34, mut x36, mut x37] = [Z1; 15];
	let [mut x8, mut x10, mut x15, mut x16, mut x17, mut x18, mut x19, mut x32, mut x35] = [Z2; 9];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	x8 = i8349fdfae9a40bd4(l, lid0, live, t0, x2);
	let t1 = splat64(x1 as usize as u64);
	let t2 = ie9dee7158312ecf0(l, lid0, live, t1, x2, 4u32);
	let t3 = splat(1u32);
	let t4: R<1> = R([vcneq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t4[0])]);
	let mut t6: R<1> = t4;
	if any(&t5) {
		let t7: R<1>;
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
			let mut t10 = [0u32; 16];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = idcf82539536700f9(l, lid0, splat(u32::MAX), t9[j]);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 16], R<1>>(t10);
		} else {
			t7 = i2b891e2335a1efd6(l, lid0, t5, x6);
		}
		let t13: R<1> = R([vcneq_u32(t7[0], t3[0])]);
		t6 = R([vbslq_u32(t5[0], t13[0], t6[0])]);
	}
	let t14: R<1> = R([vshlq_u32(t3[0], vreinterpretq_s32_u32(vandq_u32(x5[0], vdupq_n_u32(31))))]);
	let t15: R<1> = R([vsubq_u32(t14[0], t3[0])]);
	let t16: R<1> = R([vcneq_u32(x7[0], t15[0])]);
	let t17: R<1> = R([vorrq_u32(t6[0], t16[0])]);
	let t18: R<1> = R([vaddq_u32(x5[0], t3[0])]);
	let t19 = splat(16u32);
	let t20: R<1> = R([vcgeq_u32(t18[0], t19[0])]);
	let t21: R<1> = R([vorrq_u32(t17[0], t20[0])]);
	let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
	{
		let t23 = Z1;
		res = R([vbslq_u32(t22[0], t23[0], res[0])]);
		live = R([vbicq_u32(live[0], t22[0])]);
	}
	if any(&live) {
		let t24: R<1>;
		let t25 = bits(&live);
		if t25.count_ones() <= 2 {
			let t26 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
			let mut t27 = [0u32; 16];
			let mut t28 = t25;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = i614a24449e308072(l, lid0, splat(u32::MAX), t26[j]);
				t27[j] = t29;
			}
			t24 = core::mem::transmute::<[u32; 16], R<1>>(t27);
		} else {
			t24 = i3f9dd0dc5459cb1b(l, lid0, live, x6);
		}
		x9 = t24;
		let t30: R<2>;
		let t31 = bits(&live);
		if t31.count_ones() <= 2 {
			let t32 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let t33 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
			let mut t34 = [0u32; 32];
			let mut t35 = t31;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				let t36 = ic4ef5d8d53be0227(l, lid0, splat(u32::MAX), x1, t32[j], t33[j]);
				let t37: u64 = t36 as u64;
				t34[j] = t37 as u32;
				t34[16 + j] = (t37 >> 32) as u32;
			}
			t30 = core::mem::transmute::<[u32; 32], R<2>>(t34);
		} else {
			let t38 = splat64(x1 as usize as u64);
			t30 = i3fd641322d540b7c(l, lid0, live, t38, x2, x9);
		}
		x10 = t30;
		let t39 = splat(4294967295u32);
		x11 = t39;
		let t40 = Z1;
		x12 = t40;
		let t41 = i9e732bb0c433a34c(l, lid0, live, x0, x3, x4);
		let t42 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t42[j] != 0 { core::ptr::copy(((t41.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
		x14 = i73db4e1a9f328985(l, lid0, live, x13.as_mut_ptr() as *const u8, 0u32);
		let mut t43 = live;
		loop {
			let t44: R<1> = R([vcneq_u32(x14[0], t39[0])]);
			t43 = R([vandq_u32(t43[0], t44[0])]);
			if !any(&t43) { break; }
			let t45 = i7d19448374910ed6(l, lid0, t43, x0, x14);
			let t46 = eq64(t45, x8);
			let t47: R<1> = R([vandq_u32(t43[0], t46[0])]);
			let mut t48: R<1> = t46;
			if any(&t47) {
				let t49 = i4482cd6f36c0d1a2(l, lid0, t47, x0, x14);
				let t50 = ge64s(t49, splat64(0i64 as u64));
				t48 = R([vbslq_u32(t47[0], t50[0], t48[0])]);
			}
			let t51: R<1> = R([vandq_u32(t43[0], t48[0])]);
			let mut t52: R<1> = t48;
			if any(&t51) {
				let t53 = splat64(x1 as usize as u64);
				let t54 = ia70887a74dee8d3e(l, lid0, t51, x0, t53, x3, x4, x14, x10);
				t52 = R([vbslq_u32(t51[0], t54[0], t52[0])]);
			}
			let t55: R<1> = R([vandq_u32(t43[0], t52[0])]);
			{
				let t56 = x12;
				x12 = R([vsubq_u32(x12[0], t55[0])]);
				x11 = R([vbslq_u32(t55[0], x14[0], x11[0])]);
			}
			let t57: R<1> = R([vandq_u32(t43[0], live[0])]);
			x14 = i73db4e1a9f328985(l, lid0, t57, x13.as_mut_ptr() as *const u8, 0u32);
		}
		let t58: R<1> = R([vcneq_u32(x12[0], t3[0])]);
		let t59: R<1> = R([vandq_u32(live[0], t58[0])]);
		{
			res = R([vbslq_u32(t59[0], t40[0], res[0])]);
			live = R([vbicq_u32(live[0], t59[0])]);
		}
		if any(&live) {
			x15 = i4482cd6f36c0d1a2(l, lid0, live, x0, x11);
			let t60 = splat64(a0 as usize as u64);
			let t61 = splat(a1);
			let t62 = splat(4u32);
			let t63 = i35c2d45e0abb7129(l, lid0, live, t60, t61, x11, t62);
			let t64: R<2>;
			let t65 = bits(&live);
			if t65.count_ones() <= 2 {
				let mut t66 = [0u32; 32];
				let mut t67 = t65;
				while t67 != 0 {
					let j = t67.trailing_zeros() as usize;
					t67 &= t67 - 1;
					let t68 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 26u32);
					let t69: u64 = t68 as u64;
					t66[j] = t69 as u32;
					t66[16 + j] = (t69 >> 32) as u32;
				}
				t64 = core::mem::transmute::<[u32; 32], R<2>>(t66);
			} else {
				let t70 = i33c18fc931fb820f(l, lid0, live, x1, 26u32);
				t64 = splat64(t70 as u64);
			}
			let t71 = ne64(t63, t64);
			let t72: R<1> = R([vbicq_u32(live[0], t71[0])]);
			let mut t73: R<1> = t71;
			if any(&t72) {
				let t74 = ibecb21b3fae94846(l, lid0, t72, x0, x3, x4, x8, x15);
				let t75 = splat(2u32);
				let t76: R<1> = R([vcneq_u32(t74[0], t75[0])]);
				t73 = R([vbslq_u32(t72[0], t76[0], t73[0])]);
			}
			let t77 = ge64s(x15, splat64(64i64 as u64));
			let t78: R<1> = R([vorrq_u32(t73[0], t77[0])]);
			let t79: R<1> = R([vandq_u32(live[0], t78[0])]);
			{
				res = R([vbslq_u32(t79[0], t40[0], res[0])]);
				live = R([vbicq_u32(live[0], t79[0])]);
			}
			if any(&live) {
				let t80 = splat(5u32);
				x16 = i35c2d45e0abb7129(l, lid0, live, t60, t61, x11, t80);
				x20 = t39;
				x21 = 0u32;
				let mut t81 = live;
				loop {
					let t82: R<1> = R([vceqq_u32(x20[0], t39[0])]);
					let t83: R<1> = R([vandq_u32(vdupq_n_u32(if x21 < 6u32 { u32::MAX } else { 0 }), t82[0])]);
					t81 = R([vandq_u32(t81[0], t83[0])]);
					if !any(&t81) { break; }
					let t84: R<2>;
					let t85 = bits(&t81);
					if t85.count_ones() <= 2 {
						let mut t86 = [0u32; 32];
						let mut t87 = t85;
						while t87 != 0 {
							let j = t87.trailing_zeros() as usize;
							t87 &= t87 - 1;
							let t88 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x21));
							let t89: u64 = t88 as u64;
							t86[j] = t89 as u32;
							t86[16 + j] = (t89 >> 32) as u32;
						}
						t84 = core::mem::transmute::<[u32; 32], R<2>>(t86);
					} else {
						let t90 = i33c18fc931fb820f(l, lid0, t81, x1, 7u32.wrapping_add(x21));
						t84 = splat64(t90 as u64);
					}
					let t91 = ne64(t84, splat64(0i64 as u64));
					let t92: R<1> = R([vandq_u32(t81[0], t91[0])]);
					let mut t93: R<1> = t91;
					if any(&t92) {
						let t94: R<2>;
						let t95 = bits(&t92);
						if t95.count_ones() <= 2 {
							let mut t96 = [0u32; 32];
							let mut t97 = t95;
							while t97 != 0 {
								let j = t97.trailing_zeros() as usize;
								t97 &= t97 - 1;
								let t98 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x21));
								let t99: u64 = t98 as u64;
								t96[j] = t99 as u32;
								t96[16 + j] = (t99 >> 32) as u32;
							}
							t94 = core::mem::transmute::<[u32; 32], R<2>>(t96);
						} else {
							let t100 = i33c18fc931fb820f(l, lid0, t92, x1, 7u32.wrapping_add(x21));
							t94 = splat64(t100 as u64);
						}
						let t101 = eq64(t94, x16);
						t93 = R([vbslq_u32(t92[0], t101[0], t93[0])]);
					}
					let t102: R<1> = R([vandq_u32(t81[0], t93[0])]);
					{
						let t103 = splat(x21);
						x20 = R([vbslq_u32(t102[0], t103[0], x20[0])]);
					}
					let t104: R<1> = R([vandq_u32(t81[0], live[0])]);
					let t105 = x21;
					x21 = x21.wrapping_add(1u32);
				}
				let t106 = splat(2u32);
				let t107: R<1> = R([vcltq_u32(x20[0], t106[0])]);
				let t108: R<1> = R([vcgtq_u32(x20[0], t80[0])]);
				let t109: R<1> = R([vorrq_u32(t107[0], t108[0])]);
				let t110: R<1> = R([vandq_u32(live[0], t109[0])]);
				{
					res = R([vbslq_u32(t110[0], t40[0], res[0])]);
					live = R([vbicq_u32(live[0], t110[0])]);
				}
				if any(&live) {
					let t111 = splat64(x1 as usize as u64);
					x22 = i64bc1c7bca73450e(l, lid0, live, x0, t111, x3, x4, x11, t40, &mut x17);
					let t112 = splat64(x1 as usize as u64);
					x23 = i64bc1c7bca73450e(l, lid0, live, x0, t112, x3, x4, x11, t3, &mut x18);
					let t113: R<1> = R([vcneq_u32(x22[0], t3[0])]);
					let t114: R<1> = R([vcneq_u32(x23[0], t3[0])]);
					let t115: R<1> = R([vorrq_u32(t113[0], t114[0])]);
					let t116: R<1> = R([vandq_u32(live[0], t115[0])]);
					{
						res = R([vbslq_u32(t116[0], t40[0], res[0])]);
						live = R([vbicq_u32(live[0], t116[0])]);
					}
					if any(&live) {
						let t117 = eq64(x18, x10);
						let t118 = ne64(x17, x10);
						let t119: R<1> = R([vandq_u32(t117[0], t118[0])]);
						let t120: R<1> = R([vandq_u32(live[0], t119[0])]);
						if any(&t120) {
							let t121 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x24 = R([vbslq_u32(t120[0], t121[0], x24[0])]);
							x19 = R(core::array::from_fn(|r| vbslq_u32(t120[0], x17[r], x19[r])));
						}
						let t122: R<1> = R([vbicq_u32(live[0], t119[0])]);
						if any(&t122) {
							let t123 = eq64(x17, x10);
							let t124 = ne64(x18, x10);
							let t125: R<1> = R([vandq_u32(t123[0], t124[0])]);
							let t126: R<1> = R([vandq_u32(t122[0], t125[0])]);
							if any(&t126) {
								let t127 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								x24 = R([vbslq_u32(t126[0], t127[0], x24[0])]);
								x19 = R(core::array::from_fn(|r| vbslq_u32(t126[0], x18[r], x19[r])));
							}
							let t128: R<1> = R([vbicq_u32(t122[0], t125[0])]);
							{
								res = R([vbslq_u32(t128[0], t40[0], res[0])]);
								live = R([vbicq_u32(live[0], t128[0])]);
							}
						}
						if any(&live) {
							x25 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							x26 = 0u32;
							let mut t129 = live;
							loop {
								let t130 = splat(x26);
								let t131: R<1> = R([vcltq_u32(t130[0], x5[0])]);
								t129 = R([vandq_u32(t129[0], t131[0])]);
								if !any(&t129) { break; }
								let t132: R<2>;
								let t133 = bits(&t129);
								if t133.count_ones() <= 2 {
									let t134 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
									let mut t135 = [0u32; 32];
									let mut t136 = t133;
									while t136 != 0 {
										let j = t136.trailing_zeros() as usize;
										t136 &= t136 - 1;
										let t137 = ic4ef5d8d53be0227(l, lid0, splat(u32::MAX), x1, t134[j], x26);
										let t138: u64 = t137 as u64;
										t135[j] = t138 as u32;
										t135[16 + j] = (t138 >> 32) as u32;
									}
									t132 = core::mem::transmute::<[u32; 32], R<2>>(t135);
								} else {
									let t139 = splat64(x1 as usize as u64);
									let t140 = splat(x26);
									t132 = i3fd641322d540b7c(l, lid0, t129, t139, x2, t140);
								}
								let t141 = eq64(t132, x19);
								let t142: R<1> = R([vandq_u32(t129[0], t141[0])]);
								{
									res = R([vbslq_u32(t142[0], t40[0], res[0])]);
									live = R([vbicq_u32(live[0], t142[0])]);
								}
								let t143: R<1> = R([vandq_u32(t129[0], live[0])]);
								let t144 = x26;
								x26 = x26.wrapping_add(1u32);
								t129 = R([vandq_u32(t129[0], live[0])]);
							}
							if any(&live) {
								let t145 = i9e732bb0c433a34c(l, lid0, live, x0, x3, x4);
								let t146 = core::mem::transmute::<R<1>, [u32; 16]>(live);
								for j in 0..16 { if t146[j] != 0 { core::ptr::copy(((t145.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x27.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
								x28 = i73db4e1a9f328985(l, lid0, live, x27.as_mut_ptr() as *const u8, 0u32);
								let mut t147 = live;
								loop {
									let t148: R<1> = R([vcneq_u32(x28[0], t39[0])]);
									let t149: R<1> = R([vmvnq_u32(x25[0])]);
									let t150: R<1> = R([vandq_u32(t148[0], t149[0])]);
									t147 = R([vandq_u32(t147[0], t150[0])]);
									if !any(&t147) { break; }
									let t151 = i7d19448374910ed6(l, lid0, t147, x0, x28);
									let t152 = eq64(t151, x8);
									let t153: R<1> = R([vandq_u32(t147[0], t152[0])]);
									let mut t154: R<1> = t152;
									if any(&t153) {
										let t155 = i4482cd6f36c0d1a2(l, lid0, t153, x0, x28);
										let t156 = ge64s(t155, splat64(0i64 as u64));
										t154 = R([vbslq_u32(t153[0], t156[0], t154[0])]);
									}
									let t157: R<1> = R([vcneq_u32(x28[0], x11[0])]);
									let t158: R<1> = R([vandq_u32(t154[0], t157[0])]);
									let t159: R<1> = R([vandq_u32(t147[0], t158[0])]);
									let mut t160: R<1> = t158;
									if any(&t159) {
										let t161 = splat64(x1 as usize as u64);
										let t162 = i8f395e3b5ec9b59a(l, lid0, t159, x0, t161, x3, x4, x28, x19);
										t160 = R([vbslq_u32(t159[0], t162[0], t160[0])]);
									}
									x25 = R([vbslq_u32(t147[0], t160[0], x25[0])]);
									let t163: R<1> = R([vandq_u32(t147[0], live[0])]);
									x28 = i73db4e1a9f328985(l, lid0, t163, x27.as_mut_ptr() as *const u8, 0u32);
								}
								let t164: R<1> = R([vmvnq_u32(x25[0])]);
								let t165: R<1> = R([vandq_u32(live[0], t164[0])]);
								{
									res = R([vbslq_u32(t165[0], t40[0], res[0])]);
									live = R([vbicq_u32(live[0], t165[0])]);
								}
								if any(&live) {
									x29 = x5;
									let t166 = i9e732bb0c433a34c(l, lid0, live, x0, x3, x4);
									let t167 = core::mem::transmute::<R<1>, [u32; 16]>(live);
									for j in 0..16 { if t167[j] != 0 { core::ptr::copy(((t166.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x30.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
									x31 = i73db4e1a9f328985(l, lid0, live, x30.as_mut_ptr() as *const u8, 0u32);
									let mut t168 = live;
									loop {
										let t169: R<1> = R([vcneq_u32(x31[0], t39[0])]);
										t168 = R([vandq_u32(t168[0], t169[0])]);
										if !any(&t168) { break; }
										let mut t170 = Z1;
										let t171 = i7d19448374910ed6(l, lid0, t168, x0, x31);
										let t172 = ne64(t171, x8);
										let t173: R<1> = R([vbicq_u32(t168[0], t172[0])]);
										let mut t174: R<1> = t172;
										if any(&t173) {
											let t175 = i4482cd6f36c0d1a2(l, lid0, t173, x0, x31);
											let t176 = lt64s(t175, splat64(0i64 as u64));
											t174 = R([vbslq_u32(t173[0], t176[0], t174[0])]);
										}
										let t177: R<1> = R([vceqq_u32(x31[0], x11[0])]);
										let t178: R<1> = R([vorrq_u32(t174[0], t177[0])]);
										let t179: R<1> = R([vandq_u32(t168[0], t178[0])]);
										if any(&t179) {
											t170 = R([vorrq_u32(t170[0], t179[0])]);
										}
										let t180: R<1> = R([vbicq_u32(vandq_u32(t168[0], live[0]), t170[0])]);
										if any(&t180) {
											x32 = i35c2d45e0abb7129(l, lid0, t180, t60, t61, x31, t62);
											x33 = 0u32;
											let t181 = i4482cd6f36c0d1a2(l, lid0, t180, x0, x31);
											x34 = ibecb21b3fae94846(l, lid0, t180, x0, x3, x4, x8, t181);
											let mut t182 = t180;
											loop {
												let t183 = splat(x33);
												let t184: R<1> = R([vcltq_u32(t183[0], x34[0])]);
												t182 = R([vandq_u32(t182[0], t184[0])]);
												if !any(&t182) { break; }
												let t185 = splat64(x1 as usize as u64);
												let t186 = splat(x33);
												x36 = i64bc1c7bca73450e(l, lid0, t182, x0, t185, x3, x4, x31, t186, &mut x35);
												x37 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
												x38 = 0u32;
												let mut t187 = t182;
												loop {
													let t188 = splat(x38);
													let t189: R<1> = R([vcltq_u32(t188[0], x5[0])]);
													t187 = R([vandq_u32(t187[0], t189[0])]);
													if !any(&t187) { break; }
													let t190: R<1> = R([vbicq_u32(t187[0], x37[0])]);
													let mut t191: R<1> = x37;
													if any(&t190) {
														let t192: R<2>;
														let t193 = bits(&t190);
														if t193.count_ones() <= 2 {
															let t194 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
															let mut t195 = [0u32; 32];
															let mut t196 = t193;
															while t196 != 0 {
																let j = t196.trailing_zeros() as usize;
																t196 &= t196 - 1;
																let t197 = ic4ef5d8d53be0227(l, lid0, splat(u32::MAX), x1, t194[j], x38);
																let t198: u64 = t197 as u64;
																t195[j] = t198 as u32;
																t195[16 + j] = (t198 >> 32) as u32;
															}
															t192 = core::mem::transmute::<[u32; 32], R<2>>(t195);
														} else {
															let t199 = splat64(x1 as usize as u64);
															let t200 = splat(x38);
															t192 = i3fd641322d540b7c(l, lid0, t190, t199, x2, t200);
														}
														let t201 = eq64(t192, x35);
														t191 = R([vbslq_u32(t190[0], t201[0], t191[0])]);
													}
													x37 = R([vbslq_u32(t187[0], t191[0], x37[0])]);
													let t202: R<1> = R([vandq_u32(t187[0], live[0])]);
													let t203 = x38;
													x38 = x38.wrapping_add(1u32);
												}
												let t204 = splat(6u32);
												let t205: R<1> = R([vceqq_u32(x36[0], t204[0])]);
												let t206: R<1> = R([vandq_u32(t182[0], t205[0])]);
												let mut t207: R<1> = t205;
												if any(&t206) {
													let t208: R<2>;
													let t209 = bits(&t206);
													if t209.count_ones() <= 2 {
														let mut t210 = [0u32; 32];
														let mut t211 = t209;
														while t211 != 0 {
															let j = t211.trailing_zeros() as usize;
															t211 &= t211 - 1;
															let t212 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 24u32);
															let t213: u64 = t212 as u64;
															t210[j] = t213 as u32;
															t210[16 + j] = (t213 >> 32) as u32;
														}
														t208 = core::mem::transmute::<[u32; 32], R<2>>(t210);
													} else {
														let t214 = i33c18fc931fb820f(l, lid0, t206, x1, 24u32);
														t208 = splat64(t214 as u64);
													}
													let t215 = eq64(x32, t208);
													t207 = R([vbslq_u32(t206[0], t215[0], t207[0])]);
												}
												let t216: R<1> = R([vandq_u32(t182[0], t207[0])]);
												{
													let t217 = x29;
													x29 = R([vsubq_u32(x29[0], t216[0])]);
												}
												let t218: R<1> = R([vbicq_u32(t182[0], t207[0])]);
												if any(&t218) {
													let t219: R<1> = R([vceqq_u32(x36[0], t3[0])]);
													let t220 = ne64(x35, x19);
													let t221: R<1> = R([vandq_u32(t219[0], t220[0])]);
													let t222: R<1> = R([vmvnq_u32(x37[0])]);
													let t223: R<1> = R([vandq_u32(t221[0], t222[0])]);
													let t224: R<1> = R([vandq_u32(t218[0], t223[0])]);
													let mut t225: R<1> = t223;
													if any(&t224) {
														let t226 = splat64(x1 as usize as u64);
														let t227 = i8f395e3b5ec9b59a(l, lid0, t224, x0, t226, x3, x4, x31, x35);
														t225 = R([vbslq_u32(t224[0], t227[0], t225[0])]);
													}
													let t228: R<1> = R([vandq_u32(t218[0], t225[0])]);
													let mut t229: R<1> = t225;
													if any(&t228) {
														let t230 = if9fbed162e0ac85f(l, lid0, t228, x0, x1, x3, x4, x8, x11, x31, x33, x35);
														let t231: R<1> = R([vmvnq_u32(t230[0])]);
														t229 = R([vbslq_u32(t228[0], t231[0], t229[0])]);
													}
													let t232: R<1> = R([vandq_u32(t218[0], t229[0])]);
													{
														let t233 = x29;
														x29 = R([vsubq_u32(x29[0], t232[0])]);
													}
												}
												let t234: R<1> = R([vandq_u32(t182[0], live[0])]);
												let t235 = x33;
												x33 = x33.wrapping_add(1u32);
											}
										}
										let t236: R<1> = R([vandq_u32(t168[0], live[0])]);
										let t237 = i73db4e1a9f328985(l, lid0, t236, x30.as_mut_ptr() as *const u8, 0u32);
										x31 = R([vbslq_u32(t236[0], t237[0], x31[0])]);
									}
									let t238: R<1> = R([vcgtq_u32(x29[0], t19[0])]);
									let t239: R<1> = R([vandq_u32(live[0], t238[0])]);
									{
										res = R([vbslq_u32(t239[0], t40[0], res[0])]);
										live = R([vbicq_u32(live[0], t239[0])]);
									}
									if any(&live) {
										let t240 = splat(56u32);
										let t241: R<1> = R([vaddq_u32(x2[0], t240[0])]);
										let t242 = splat(8u32);
										let t243: R<1> = R([vmulq_u32(t242[0], x5[0])]);
										let t244: R<1> = R([vaddq_u32(t241[0], t243[0])]);
										let t245 = words1(t244);
										stj_u64(live, x19, |j| (x1 as *mut u8).add(t245[j] as usize * 1));
										let mut t246 = Z1;
										let t247: R<1> = R([vandq_u32(live[0], x24[0])]);
										let t248: R<1> = R([vbicq_u32(live[0], x24[0])]);
										{
											t246 = R([vbslq_u32(t247[0], t242[0], t246[0])]);
										}
										{
											t246 = R([vbslq_u32(t248[0], t40[0], t246[0])]);
										}
										let t249: R<1> = R([vorrq_u32(x20[0], t246[0])]);
										let t250: R<1> = R([x15[0]]);
										let t251: R<1> = R([vshlq_u32(t250[0], vdupq_n_s32((4u32 & 31) as i32))]);
										let t252: R<1> = R([vorrq_u32(t249[0], t251[0])]);
										let t253: R<1> = R([vshlq_u32(x9[0], vdupq_n_s32((10u32 & 31) as i32))]);
										let t254: R<1> = R([vorrq_u32(t252[0], t253[0])]);
										let t255: R<1> = R([vshlq_u32(x29[0], vdupq_n_s32((16u32 & 31) as i32))]);
										let t256: R<1> = R([vorrq_u32(t254[0], t255[0])]);
										res = R([vbslq_u32(live[0], t256[0], res[0])]);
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

/// `wv_xtrace`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b11bb50e65ad578(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10] = [Z1; 9];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(255u32);
	x2 = R([vandq_u32(x1[0], t0[0])]);
	let t1: R<1> = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	x3 = R([vandq_u32(t1[0], t0[0])]);
	let t2: R<1> = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t3: R<1> = R([vandq_u32(t2[0], t0[0])]);
	let t4 = splat(253u32);
	let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t6) {
		let t7 = iota(x0i);
		let t8 = ix_on(t6, t7);
		let t9 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(24u64 as usize) as *const u8, t8, 144);
		let t10 = ix_on(t6, t7);
		let t11 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t10, 144);
		let t12 = ix_on(t6, t7);
		let t13 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t12, 144);
		let t14 = ix_on(t6, t7);
		let t15 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t14, 144);
		let t16 = splat(4u32);
		let t17: R<1> = R([vaddq_u32(t16[0], x2[0])]);
		let t18: R<1>;
		let t19 = bits(&t6);
		if t19.count_ones() <= 2 {
			let t20 = core::mem::transmute::<R<2>, [u32; 32]>(t13);
			let t21 = core::mem::transmute::<R<1>, [u32; 16]>(t15);
			let t22 = core::mem::transmute::<R<1>, [u32; 16]>(t17);
			let mut t23 = [0u32; 16];
			let mut t24 = t19;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t20[16 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, t21[j], t22[j]);
				t23[j] = t25;
			}
			t18 = core::mem::transmute::<[u32; 16], R<1>>(t23);
		} else {
			t18 = i5eb6b67aede8ef98(l, lid0, t6, t13, t15, t17);
		}
		let t26: R<1> = R([t18[0]]);
		let t27 = t11 + cat_w(t26, Z1);
		let t28 = lda_u32(t27, t6);
		let t29: R<2>;
		let t30 = bits(&t6);
		if t30.count_ones() <= 2 {
			let t31 = core::mem::transmute::<R<2>, [u32; 32]>(t9);
			let t32 = core::mem::transmute::<R<1>, [u32; 16]>(t28);
			let mut t33 = [0u32; 32];
			let mut t34 = t30;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = i358eb926e38b5413(l, lid0, splat(u32::MAX), ((t31[16 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8, t32[j]);
				let t36: u64 = t35 as u64;
				t33[j] = t36 as u32;
				t33[16 + j] = (t36 >> 32) as u32;
			}
			t29 = core::mem::transmute::<[u32; 32], R<2>>(t33);
		} else {
			t29 = i161679ae21517bdb(l, lid0, t6, t9, t28);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t6[0], t29[r], res[r])));
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t37: R<1> = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
		let t38: R<1> = R([vandq_u32(t37[0], t0[0])]);
		let t39 = splat(252u32);
		let t40: R<1> = R([vceqq_u32(t38[0], t39[0])]);
		let t41: R<1> = R([vandq_u32(live[0], t40[0])]);
		if any(&t41) {
			let t42 = iota(x0i);
			let t43 = ix_on(t41, t42);
			let t44 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t43, 144);
			let t45 = ix_on(t41, t42);
			let t46 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t45, 144);
			let t47 = ix_on(t41, t42);
			let t48 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t47, 144);
			let t49 = splat(4u32);
			let t50: R<1> = R([vaddq_u32(t49[0], x2[0])]);
			let t51: R<1>;
			let t52 = bits(&t41);
			if t52.count_ones() <= 2 {
				let t53 = core::mem::transmute::<R<2>, [u32; 32]>(t46);
				let t54 = core::mem::transmute::<R<1>, [u32; 16]>(t48);
				let t55 = core::mem::transmute::<R<1>, [u32; 16]>(t50);
				let mut t56 = [0u32; 16];
				let mut t57 = t52;
				while t57 != 0 {
					let j = t57.trailing_zeros() as usize;
					t57 &= t57 - 1;
					let t58 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t53[16 + j] as u64) << 32 | t53[j] as u64) as usize as *const u8, t54[j], t55[j]);
					t56[j] = t58;
				}
				t51 = core::mem::transmute::<[u32; 16], R<1>>(t56);
			} else {
				t51 = i5eb6b67aede8ef98(l, lid0, t41, t46, t48, t50);
			}
			let t59: R<1> = R([t51[0]]);
			let t60 = t44 + cat_w(t59, Z1);
			let t61 = lda_u32(t60, t41);
			let t62 = cat_w(lo(t61), Z1);
			res = R(core::array::from_fn(|r| vbslq_u32(t41[0], t62[r], res[r])));
			live = R([vbicq_u32(live[0], t41[0])]);
		}
		if any(&live) {
			let t63 = iota(x0i);
			let t64 = ix_on(live, t63);
			let t65 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t64, 144);
			let t66 = ix_on(live, t63);
			let t67 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t66, 144);
			let t68 = ix_on(live, t63);
			let t69 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t68, 144);
			let t70 = ix_on(live, t63);
			let t71 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t70, 144);
			let t72: R<1>;
			let t73 = bits(&live);
			if t73.count_ones() <= 2 {
				let t74 = core::mem::transmute::<R<2>, [u32; 32]>(t69);
				let t75 = core::mem::transmute::<R<1>, [u32; 16]>(t71);
				let mut t76 = [0u32; 16];
				let mut t77 = t73;
				while t77 != 0 {
					let j = t77.trailing_zeros() as usize;
					t77 &= t77 - 1;
					let t78 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t74[16 + j] as u64) << 32 | t74[j] as u64) as usize as *const u8, t75[j], 0u32);
					t76[j] = t78;
				}
				t72 = core::mem::transmute::<[u32; 16], R<1>>(t76);
			} else {
				let t79 = Z1;
				t72 = i5eb6b67aede8ef98(l, lid0, live, t69, t71, t79);
			}
			let t80: R<1> = R([t72[0]]);
			let t81 = t67 + cat_w(t80, Z1);
			let t82 = lda_u32(t81, live);
			let t83: R<1>;
			let t84 = bits(&live);
			if t84.count_ones() <= 2 {
				let t85 = core::mem::transmute::<R<2>, [u32; 32]>(t65);
				let t86 = core::mem::transmute::<R<1>, [u32; 16]>(t82);
				let t87 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t88 = [0u32; 16];
				let mut t89 = t84;
				while t89 != 0 {
					let j = t89.trailing_zeros() as usize;
					t89 &= t89 - 1;
					let t90 = ia06e5af14cd1ace5(l, lid0, splat(u32::MAX), ((t85[16 + j] as u64) << 32 | t85[j] as u64) as usize as *const u8, t86[j], t87[j]);
					t88[j] = t90;
				}
				t83 = core::mem::transmute::<[u32; 16], R<1>>(t88);
			} else {
				t83 = ib74f3c9ac866c9c7(l, lid0, live, t65, t82, x2);
			}
			x4 = t83;
			let t91 = ix_on(live, t63);
			let t92 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t91, 144);
			let t93 = ix_on(live, t63);
			let t94 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t93, 144);
			let t95: R<1>;
			let t96 = bits(&live);
			if t96.count_ones() <= 2 {
				let t97 = core::mem::transmute::<R<2>, [u32; 32]>(t94);
				let t98 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut t99 = [0u32; 16];
				let mut t100 = t96;
				while t100 != 0 {
					let j = t100.trailing_zeros() as usize;
					t100 &= t100 - 1;
					let t101 = i45f0b33370fd0a0b(l, lid0, splat(u32::MAX), ((t97[16 + j] as u64) << 32 | t97[j] as u64) as usize as *const u8, t98[j]);
					t99[j] = t101;
				}
				t95 = core::mem::transmute::<[u32; 16], R<1>>(t99);
			} else {
				t95 = i7c06c1558ed043dc(l, lid0, live, t94, x4);
			}
			let t102: R<1>;
			let t103 = bits(&live);
			if t103.count_ones() <= 2 {
				let t104 = core::mem::transmute::<R<2>, [u32; 32]>(t92);
				let t105 = core::mem::transmute::<R<1>, [u32; 16]>(t95);
				let mut t106 = [0u32; 16];
				let mut t107 = t103;
				while t107 != 0 {
					let j = t107.trailing_zeros() as usize;
					t107 &= t107 - 1;
					let t108 = ia84cdeba6a5c086c(l, lid0, splat(u32::MAX), ((t104[16 + j] as u64) << 32 | t104[j] as u64) as usize as *const u8, t105[j]);
					t106[j] = vgetq_lane_u32::<0>(t108[0]);
				}
				t102 = core::mem::transmute::<[u32; 16], R<1>>(t106);
			} else {
				t102 = id498eff907f92423(l, lid0, live, t92, t95);
			}
			x5 = t102;
			let t109 = ix_on(live, t63);
			let t110 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t109, 144);
			let t111: R<1>;
			let t112 = bits(&live);
			if t112.count_ones() <= 2 {
				let t113 = core::mem::transmute::<R<2>, [u32; 32]>(t110);
				let t114 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut t115 = [0u32; 16];
				let mut t116 = t112;
				while t116 != 0 {
					let j = t116.trailing_zeros() as usize;
					t116 &= t116 - 1;
					let t117 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t113[16 + j] as u64) << 32 | t113[j] as u64) as usize as *const u8, t114[j]);
					t115[j] = t117;
				}
				t111 = core::mem::transmute::<[u32; 16], R<1>>(t115);
			} else {
				t111 = i4e7f85ed6c92bde8(l, lid0, live, t110, x4);
			}
			let t118 = splat(2u32);
			let t119: R<1> = R([vceqq_u32(t111[0], t118[0])]);
			let mut t120 = Z1;
			let t121: R<1> = R([vandq_u32(live[0], t119[0])]);
			let t122: R<1> = R([vbicq_u32(live[0], t119[0])]);
			if any(&t121) {
				let t123 = ix_on(t121, t63);
				let t124 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t123, 144);
				let t125: R<1>;
				let t126 = bits(&t121);
				if t126.count_ones() <= 2 {
					let t127 = core::mem::transmute::<R<2>, [u32; 32]>(t124);
					let t128 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let mut t129 = [0u32; 16];
					let mut t130 = t126;
					while t130 != 0 {
						let j = t130.trailing_zeros() as usize;
						t130 &= t130 - 1;
						let t131: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
						let t132 = i9485cf7ab08bfcc9(l, lid0, splat(u32::MAX), ((t127[16 + j] as u64) << 32 | t127[j] as u64) as usize as *const u8, t131, t128[j]);
						t129[j] = t132;
					}
					t125 = core::mem::transmute::<[u32; 16], R<1>>(t129);
				} else {
					t125 = i9de3ebb6eb66c3a8(l, lid0, t121, t124, x0b.wrapping_add(40u64 as usize), x0i, x5);
				}
				t120 = R([vbslq_u32(t121[0], t125[0], t120[0])]);
			}
			{
				let t133 = splat(4294967295u32);
				t120 = R([vbslq_u32(t122[0], t133[0], t120[0])]);
			}
			x6 = t120;
			let t134 = splat(4294967295u32);
			let t135: R<1> = R([vcneq_u32(x6[0], t134[0])]);
			let t136: R<1> = R([vandq_u32(live[0], t135[0])]);
			if any(&t136) {
				let t137 = ix_on(t136, t63);
				let t138 = ld_u64(x0b as *const u8, t137, 144);
				let t139: R<2>;
				let t140 = bits(&t136);
				if t140.count_ones() <= 2 {
					let t141 = core::mem::transmute::<R<2>, [u32; 32]>(t138);
					let t142 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
					let mut t143 = [0u32; 32];
					let mut t144 = t140;
					while t144 != 0 {
						let j = t144.trailing_zeros() as usize;
						t144 &= t144 - 1;
						let t145: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
						let t146 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), ((t141[16 + j] as u64) << 32 | t141[j] as u64) as usize as *const u8, t145, t142[j]);
						let t147: u64 = t146 as usize as u64;
						t143[j] = t147 as u32;
						t143[16 + j] = (t147 >> 32) as u32;
					}
					t139 = core::mem::transmute::<[u32; 32], R<2>>(t143);
				} else {
					t139 = i60f36124f4439fa2(l, lid0, t136, t138, x0b.wrapping_add(40u64 as usize), x0i, x6);
				}
				let t148 = ix_on(t136, t63);
				let t149 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t148, 144);
				let t150 = ix_on(t136, t63);
				let t151 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t150, 144);
				let t152 = ix_on(t136, t63);
				let t153 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t152, 144);
				let t154 = splat(4u32);
				let t155: R<1> = R([vaddq_u32(t154[0], x2[0])]);
				let t156: R<1>;
				let t157 = bits(&t136);
				if t157.count_ones() <= 2 {
					let t158 = core::mem::transmute::<R<2>, [u32; 32]>(t151);
					let t159 = core::mem::transmute::<R<1>, [u32; 16]>(t153);
					let t160 = core::mem::transmute::<R<1>, [u32; 16]>(t155);
					let mut t161 = [0u32; 16];
					let mut t162 = t157;
					while t162 != 0 {
						let j = t162.trailing_zeros() as usize;
						t162 &= t162 - 1;
						let t163 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t158[16 + j] as u64) << 32 | t158[j] as u64) as usize as *const u8, t159[j], t160[j]);
						t161[j] = t163;
					}
					t156 = core::mem::transmute::<[u32; 16], R<1>>(t161);
				} else {
					t156 = i5eb6b67aede8ef98(l, lid0, t136, t151, t153, t155);
				}
				let t164: R<1> = R([t156[0]]);
				let t165 = t149 + cat_w(t164, Z1);
				let t166 = lda_u32(t165, t136);
				let t167: R<2>;
				let t168 = bits(&t136);
				if t168.count_ones() <= 2 {
					let t169 = core::mem::transmute::<R<2>, [u32; 32]>(t139);
					let t170 = core::mem::transmute::<R<1>, [u32; 16]>(t166);
					let t171 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
					let mut t172 = [0u32; 32];
					let mut t173 = t168;
					while t173 != 0 {
						let j = t173.trailing_zeros() as usize;
						t173 &= t173 - 1;
						let t174 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t169[16 + j] as u64) << 32 | t169[j] as u64) as usize as *const u8, t170[j], t171[j]);
						let t175: u64 = t174 as u64;
						t172[j] = t175 as u32;
						t172[16 + j] = (t175 >> 32) as u32;
					}
					t167 = core::mem::transmute::<[u32; 32], R<2>>(t172);
				} else {
					t167 = ida10d64194e4ab8c(l, lid0, t136, t139, t166, x3);
				}
				res = R(core::array::from_fn(|r| vbslq_u32(t136[0], t167[r], res[r])));
				live = R([vbicq_u32(live[0], t136[0])]);
			}
			if any(&live) {
				let t176 = ix_on(live, t63);
				let t177 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t176, 144);
				let t178 = ix_on(live, t63);
				let t179 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t178, 144);
				let t180 = ix_on(live, t63);
				let t181 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t180, 144);
				let t182: R<1>;
				let t183 = bits(&live);
				if t183.count_ones() <= 2 {
					let t184 = core::mem::transmute::<R<2>, [u32; 32]>(t179);
					let t185 = core::mem::transmute::<R<1>, [u32; 16]>(t181);
					let mut t186 = [0u32; 16];
					let mut t187 = t183;
					while t187 != 0 {
						let j = t187.trailing_zeros() as usize;
						t187 &= t187 - 1;
						let t188 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t184[16 + j] as u64) << 32 | t184[j] as u64) as usize as *const u8, t185[j], 2u32);
						t186[j] = t188;
					}
					t182 = core::mem::transmute::<[u32; 16], R<1>>(t186);
				} else {
					t182 = i5eb6b67aede8ef98(l, lid0, live, t179, t181, t118);
				}
				let t189: R<1> = R([t182[0]]);
				let t190 = t177 + cat_w(t189, Z1);
				x7 = lda_u32(t190, live);
				let t191 = ix_on(live, t63);
				let t192 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t191, 144);
				let t193: R<1>;
				let t194 = bits(&live);
				if t194.count_ones() <= 2 {
					let t195 = core::mem::transmute::<R<2>, [u32; 32]>(t192);
					let t196 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut t197 = [0u32; 16];
					let mut t198 = t194;
					while t198 != 0 {
						let j = t198.trailing_zeros() as usize;
						t198 &= t198 - 1;
						let t199 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t195[16 + j] as u64) << 32 | t195[j] as u64) as usize as *const u8, t196[j]);
						t197[j] = t199;
					}
					t193 = core::mem::transmute::<[u32; 16], R<1>>(t197);
				} else {
					t193 = i4e7f85ed6c92bde8(l, lid0, live, t192, x4);
				}
				let t200: R<1> = R([vceqq_u32(t193[0], t118[0])]);
				let t201: R<1> = R([vandq_u32(live[0], t200[0])]);
				let mut t202: R<1> = t200;
				if any(&t201) {
					let t203 = ix_on(t201, t63);
					let t204 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t203, 144);
					let t205: R<1>;
					let t206 = bits(&t201);
					if t206.count_ones() <= 2 {
						let t207 = core::mem::transmute::<R<2>, [u32; 32]>(t204);
						let t208 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
						let mut t209 = [0u32; 16];
						let mut t210 = t206;
						while t210 != 0 {
							let j = t210.trailing_zeros() as usize;
							t210 &= t210 - 1;
							let t211 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t207[16 + j] as u64) << 32 | t207[j] as u64) as usize as *const u8, t208[j]);
							t209[j] = if t211 { u32::MAX } else { 0 };
						}
						t205 = core::mem::transmute::<[u32; 16], R<1>>(t209);
					} else {
						t205 = i9b718872bf565273(l, lid0, t201, t204, x4);
					}
					t202 = R([vbslq_u32(t201[0], t205[0], t202[0])]);
				}
				let t212: R<1> = R([vandq_u32(live[0], t202[0])]);
				{
					let t213: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x7[0])))]);
					x7 = R([vbslq_u32(t212[0], t213[0], x7[0])]);
				}
				let t214 = ix_on(live, t63);
				let t215 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t214, 144);
				let t216 = ix_on(live, t63);
				let t217 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t216, 144);
				let t218 = ix_on(live, t63);
				let t219 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t218, 144);
				let t220 = splat(4u32);
				let t221: R<1> = R([vaddq_u32(t220[0], x2[0])]);
				let t222: R<1>;
				let t223 = bits(&live);
				if t223.count_ones() <= 2 {
					let t224 = core::mem::transmute::<R<2>, [u32; 32]>(t217);
					let t225 = core::mem::transmute::<R<1>, [u32; 16]>(t219);
					let t226 = core::mem::transmute::<R<1>, [u32; 16]>(t221);
					let mut t227 = [0u32; 16];
					let mut t228 = t223;
					while t228 != 0 {
						let j = t228.trailing_zeros() as usize;
						t228 &= t228 - 1;
						let t229 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t224[16 + j] as u64) << 32 | t224[j] as u64) as usize as *const u8, t225[j], t226[j]);
						t227[j] = t229;
					}
					t222 = core::mem::transmute::<[u32; 16], R<1>>(t227);
				} else {
					t222 = i5eb6b67aede8ef98(l, lid0, live, t217, t219, t221);
				}
				let t230: R<1> = R([t222[0]]);
				let t231 = t215 + cat_w(t230, Z1);
				x8 = lda_u32(t231, live);
				let t232 = ix_on(live, t63);
				let t233 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t232, 144);
				let t234: R<1>;
				let t235 = bits(&live);
				if t235.count_ones() <= 2 {
					let t236 = core::mem::transmute::<R<2>, [u32; 32]>(t233);
					let t237 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let mut t238 = [0u32; 16];
					let mut t239 = t235;
					while t239 != 0 {
						let j = t239.trailing_zeros() as usize;
						t239 &= t239 - 1;
						let t240: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
						let t241 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), ((t236[16 + j] as u64) << 32 | t236[j] as u64) as usize as *const u8, t240, t237[j]);
						t238[j] = t241;
					}
					t234 = core::mem::transmute::<[u32; 16], R<1>>(t238);
				} else {
					t234 = ia3586671335efce3(l, lid0, live, t233, x0b.wrapping_add(40u64 as usize), x0i, x5);
				}
				x9 = t234;
				let t242 = splat(2147483648u32);
				let t243: R<1> = R([vandq_u32(x8[0], t242[0])]);
				let t244 = Z1;
				let t245: R<1> = R([vcneq_u32(t243[0], t244[0])]);
				let t246: R<1> = R([vcneq_u32(x9[0], t134[0])]);
				let t247: R<1> = R([vandq_u32(t245[0], t246[0])]);
				let t248: R<1> = R([vandq_u32(live[0], t247[0])]);
				if any(&t248) {
					let t249 = ix_on(t248, t63);
					let t250 = ld_u64(x0b as *const u8, t249, 144);
					let t251: R<2>;
					let t252 = bits(&t248);
					if t252.count_ones() <= 2 {
						let t253 = core::mem::transmute::<R<2>, [u32; 32]>(t250);
						let t254 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let t255 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
						let t256 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
						let mut t257 = [0u32; 32];
						let mut t258 = t252;
						while t258 != 0 {
							let j = t258.trailing_zeros() as usize;
							t258 &= t258 - 1;
							let t259: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
							let t260 = i303338d114a2f49b(l, lid0, splat(u32::MAX), ((t253[16 + j] as u64) << 32 | t253[j] as u64) as usize as *const u8, t259, t254[j], t255[j], t256[j]);
							let t261: u64 = t260 as u64;
							t257[j] = t261 as u32;
							t257[16 + j] = (t261 >> 32) as u32;
						}
						t251 = core::mem::transmute::<[u32; 32], R<2>>(t257);
					} else {
						t251 = ice0e6d5702059444(l, lid0, t248, t250, x0b.wrapping_add(40u64 as usize), x0i, x9, x8, x3);
					}
					res = R(core::array::from_fn(|r| vbslq_u32(t248[0], t251[r], res[r])));
					live = R([vbicq_u32(live[0], t248[0])]);
				}
				if any(&live) {
					let t262 = ix_on(live, t63);
					let t263 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t262, 144);
					let t264 = splat(12u32);
					let t265: R<1> = R([vaddq_u32(x4[0], t264[0])]);
					let t266: R<1> = R([t265[0]]);
					let t267 = t263 + cat_w(t266, Z1);
					let t268 = lda_u32(t267, live);
					let t269 = splat(536870912u32);
					let t270: R<1> = R([vandq_u32(t268[0], t269[0])]);
					let t271: R<1> = R([vcneq_u32(t270[0], t244[0])]);
					let t272 = splat(1073741824u32);
					let t273: R<1> = R([vandq_u32(x8[0], t272[0])]);
					let t274: R<1> = R([vcneq_u32(t273[0], t244[0])]);
					let t275: R<1> = R([vandq_u32(t271[0], t274[0])]);
					let t276: R<1> = R([vandq_u32(live[0], t275[0])]);
					if any(&t276) {
						let t277 = ix_on(t276, t63);
						let t278 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t277, 144);
						let t279: R<1>;
						let t280 = bits(&t276);
						if t280.count_ones() <= 2 {
							let t281 = core::mem::transmute::<R<2>, [u32; 32]>(t278);
							let t282 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
							let mut t283 = [0u32; 16];
							let mut t284 = t280;
							while t284 != 0 {
								let j = t284.trailing_zeros() as usize;
								t284 &= t284 - 1;
								let t285 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t281[16 + j] as u64) << 32 | t281[j] as u64) as usize as *const u8, t282[j]);
								t283[j] = t285;
							}
							t279 = core::mem::transmute::<[u32; 16], R<1>>(t283);
						} else {
							t279 = i6b371e870e33c626(l, lid0, t276, t278, x4);
						}
						let t286 = splat(1u32);
						let t287: R<1> = R([vsubq_u32(t279[0], t286[0])]);
						let t288: R<1> = R([vceqq_u32(x3[0], t287[0])]);
						let t289 = splat(2147483647u32);
						let t290: R<1> = R([vceqq_u32(x8[0], t289[0])]);
						let t291: R<1> = R([vorrq_u32(t288[0], t290[0])]);
						let t292: R<1> = R([vandq_u32(t276[0], t291[0])]);
						{
							let t293 = splat64(0i64 as u64);
							res = R(core::array::from_fn(|r| vbslq_u32(t292[0], t293[r], res[r])));
							live = R([vbicq_u32(live[0], t292[0])]);
						}
						let t294: R<1> = R([vandq_u32(t276[0], live[0])]);
						if any(&t294) {
							let t295: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x7[0])))]);
							x7 = R([vbslq_u32(t294[0], t295[0], x7[0])]);
							let t296 = splat(1073741823u32);
							let t297: R<1> = R([vandq_u32(x8[0], t296[0])]);
							x8 = R([vbslq_u32(t294[0], t297[0], x8[0])]);
						}
					}
					if any(&live) {
						let t298 = ix_on(live, t63);
						let t299 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t298, 144);
						let t300: R<1>;
						let t301 = bits(&live);
						if t301.count_ones() <= 2 {
							let t302 = core::mem::transmute::<R<2>, [u32; 32]>(t299);
							let t303 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
							let mut t304 = [0u32; 16];
							let mut t305 = t301;
							while t305 != 0 {
								let j = t305.trailing_zeros() as usize;
								t305 &= t305 - 1;
								let t306 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t302[16 + j] as u64) << 32 | t302[j] as u64) as usize as *const u8, t303[j]);
								t304[j] = t306;
							}
							t300 = core::mem::transmute::<[u32; 16], R<1>>(t304);
						} else {
							t300 = i4e7f85ed6c92bde8(l, lid0, live, t299, x4);
						}
						let t307: R<1>;
						let t308 = bits(&live);
						if t308.count_ones() <= 2 {
							let t309 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
							let t310 = core::mem::transmute::<R<1>, [u32; 16]>(t300);
							let t311 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
							let mut t312 = [0u32; 16];
							let mut t313 = t308;
							while t313 != 0 {
								let j = t313.trailing_zeros() as usize;
								t313 &= t313 - 1;
								let t314 = i754bee682957cf06(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t309[j], t310[j], t311[j] as i32);
								t312[j] = t314;
							}
							t307 = core::mem::transmute::<[u32; 16], R<1>>(t312);
						} else {
							t307 = ifb2ef948ef033061(l, lid0, live, x0b, x0i, x5, t300, x7);
						}
						x10 = t307;
						let t315 = ix_on(live, t63);
						let t316 = ld_u64(x0b as *const u8, t315, 144);
						let t317 = ix_on(live, t63);
						let t318 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t317, 144);
						let t319 = i207e83a83be27c4a(l, lid0, live, t316, t318, x5, x10, x8, x3);
						res = R(core::array::from_fn(|r| vbslq_u32(live[0], t319[r], res[r])));
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `k0_pass_keep_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b254ecccd4abdc5(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i00917cfcebd31fd7(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i00917cfcebd31fd7(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `layer_part_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b2711e692edbda9(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x0i);
	let t1 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t0, 80);
	let t2 = splat(4294967295u32);
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		let t7 = splat64(0i64 as u64);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t7[r], t4[r])));
	}
	if any(&t6) {
		let t8 = ix_on(t6, x0i);
		let t9 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t8, 80);
		let t10 = id81b0da1aaf04284(l, lid0, t6, x0b, x0i, x1, t9);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t10[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `own_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b3596c4c8a22e92(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3b: *const u8, x3i: u32, x4: R<1>) -> R<1> {
	let mut x7: u32 = 0;
	let mut x6 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ice2c97a2e3df69ac(l, lid0, live, x3b, x3i, x4);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x5 = id1e6d6f514178b21(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5: R<1> = R([vcneq_u32(x6[0], x2[0])]);
			t4 = R([vandq_u32(t4[0], t5[0])]);
			if !any(&t4) { break; }
			let t6 = i134db8613b1ab0de(l, lid0, t4, x0, x6);
			let t7 = ic04b0776209e4a54(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
			let t8: R<1> = R([vandq_u32(t4[0], t7[0])]);
			{
				let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t8[0], t9[0], res[0])]);
				live = R([vbicq_u32(live[0], t8[0])]);
			}
			let t10: R<1> = R([vandq_u32(t4[0], live[0])]);
			if any(&t10) {
				let t11 = iota(0u32);
				let t12 = ix_on(t10, t11);
				x6 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t12, 80);
			}
			let t13: R<1> = R([vandq_u32(t4[0], live[0])]);
			t4 = R([vandq_u32(t4[0], live[0])]);
		}
		if any(&live) {
			let t14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `chains_names_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b535e00c622cc29(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ib8ff27fd109c0e5d(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib8ff27fd109c0e5d(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `refuse`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b95d107efad8ea8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let t0 = ic79e5f9823173c29(l, lid0, live, a0.wrapping_add(8usize), 0u32, x1);
}

