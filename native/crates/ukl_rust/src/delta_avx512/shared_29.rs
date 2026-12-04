//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `phase_stats`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97f73142366e2b0a(l: &Launch, lid0: u32, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: u32, x4: u32, x5: u32, arg8_x6: *const u8) {
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x15] = [Z1; 7];
	let [mut x13, mut x14, mut x16] = [Z2; 3];
	let mut live = splat(u32::MAX);
	let t0 = Z1;
	x7 = t0;
	x8 = splat(x3);
	let mut t1 = live;
	loop {
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut x7_j: u32 = t4[j];
				let t5 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
				let mut x8_j: u32 = t5[j];
				loop {
					if !(x8_j >= ((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x7_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned().wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)) as usize as u64) as u64).wrapping_add(24u64).wrapping_add((x7_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned())) { break; }
					x8_j = x8_j.wrapping_sub(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x7_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned().wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)) as usize as u64) as u64).wrapping_add(24u64).wrapping_add((x7_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()));
					let t6 = x7_j;
					x7_j = x7_j.wrapping_add(1u32);
				}
				let mut t7 = words1(x7);
				t7[j] = x7_j as u32;
				x7 = regs1(t7);
				let mut t8 = words1(x8);
				t8[j] = x8_j as u32;
				x8 = regs1(t8);
			}
			break;
		}
		let t9 = iota(x2i);
		let t10: R<1> = R([vmulq_u32(t9[0], vdupq_n_u32(120))]);
		let t11: R<1> = R([vmulhiq_u32(t9[0], vdupq_n_u32(120))]);
		let t12 = cat_w(lo(t10), lo(t11));
		let t13 = splat64(x2b.wrapping_add(12u64 as usize) as usize as u64) + t12;
		let t14 = cat_w(lo(t13), hi(t13));
		let t15: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t16: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t17 = cat_w(t15, t16);
		let t18 = t14 + t17;
		let t19 = lda_u32(t18, t1);
		let t20: R<1> = R([vmulq_u32(t9[0], vdupq_n_u32(120))]);
		let t21: R<1> = R([vmulhiq_u32(t9[0], vdupq_n_u32(120))]);
		let t22 = cat_w(lo(t20), lo(t21));
		let t23 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t22;
		let t24 = cat_w(lo(t23), hi(t23));
		let t25: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t26: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t27 = cat_w(t25, t26);
		let t28 = t24 + t27;
		let t29 = lda_u32(t28, t1);
		let t30: R<1> = R([vmulq_u32(t19[0], t29[0])]);
		let t31: R<1> = R([vcgeq_u32(x8[0], t30[0])]);
		t1 = R([vandq_u32(t1[0], t31[0])]);
		if !any(&t1) { break; }
		let t32: R<1> = R([vmulq_u32(t9[0], vdupq_n_u32(120))]);
		let t33: R<1> = R([vmulhiq_u32(t9[0], vdupq_n_u32(120))]);
		let t34 = cat_w(lo(t32), lo(t33));
		let t35 = splat64(x2b.wrapping_add(12u64 as usize) as usize as u64) + t34;
		let t36 = cat_w(lo(t35), hi(t35));
		let t37: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t38: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t39 = cat_w(t37, t38);
		let t40 = t36 + t39;
		let t41 = lda_u32(t40, t1);
		let t42: R<1> = R([vmulq_u32(t9[0], vdupq_n_u32(120))]);
		let t43: R<1> = R([vmulhiq_u32(t9[0], vdupq_n_u32(120))]);
		let t44 = cat_w(lo(t42), lo(t43));
		let t45 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t44;
		let t46 = cat_w(lo(t45), hi(t45));
		let t47: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t48: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t49 = cat_w(t47, t48);
		let t50 = t46 + t49;
		let t51 = lda_u32(t50, t1);
		let t52: R<1> = R([vmulq_u32(t41[0], t51[0])]);
		let t53: R<1> = R([vsubq_u32(x8[0], t52[0])]);
		x8 = R([vbslq_u32(t1[0], t53[0], x8[0])]);
		let t54 = x7;
		x7 = R([vsubq_u32(x7[0], t1[0])]);
	}
	let t55 = iota(x2i);
	let t56: R<1> = R([vmulq_u32(t55[0], vdupq_n_u32(120))]);
	let t57: R<1> = R([vmulhiq_u32(t55[0], vdupq_n_u32(120))]);
	let t58 = cat_w(lo(t56), lo(t57));
	let t59 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t58;
	let t60 = cat_w(lo(t59), hi(t59));
	let t61: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
	let t62: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
	let t63 = cat_w(t61, t62);
	let t64 = t60 + t63;
	let t65 = lda_u32(t64, splat(u32::MAX));
	let mut t66x = [0u32; 16];
	let mut t66y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t66x.as_mut_ptr().add(16 * r), x8[r]); vst1q_u32(t66y.as_mut_ptr().add(16 * r), t65[r]); }
	for j in 0..16 { t66x[j] = (t66x[j] as u32).checked_div(t66y[j] as u32).unwrap_or(0) as u32; }
	x9 = R([vld1q_u32(t66x.as_ptr().add(0))]);
	let t67: R<1> = R([vmulq_u32(t55[0], vdupq_n_u32(120))]);
	let t68: R<1> = R([vmulhiq_u32(t55[0], vdupq_n_u32(120))]);
	let t69 = cat_w(lo(t67), lo(t68));
	let t70 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t69;
	let t71 = cat_w(lo(t70), hi(t70));
	let t72: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
	let t73: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
	let t74 = cat_w(t72, t73);
	let t75 = t71 + t74;
	let t76 = lda_u32(t75, splat(u32::MAX));
	let mut t77x = [0u32; 16];
	let mut t77y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t77x.as_mut_ptr().add(16 * r), x8[r]); vst1q_u32(t77y.as_mut_ptr().add(16 * r), t76[r]); }
	for j in 0..16 { t77x[j] = (t77x[j] as u32).checked_rem(t77y[j] as u32).unwrap_or(0) as u32; }
	x10 = R([vld1q_u32(t77x.as_ptr().add(0))]);
	let t78: R<1> = R([vceqq_u32(x7[0], t0[0])]);
	let mut t79 = Z1;
	let t80: R<1> = R([vmvnq_u32(t78[0])]);
	if any(&t78) {
		let t81: R<1>;
		let t82 = bits(&t78);
		if t82.count_ones() <= 2 {
			let mut t83 = [0u32; 16];
			let mut t84 = t82;
			while t84 != 0 {
				let j = t84.trailing_zeros() as usize;
				t84 &= t84 - 1;
				let t85: *const u8 = (x2b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120));
				let t86 = i089732c819d78a5d(l, lid0, splat(u32::MAX), t85);
				t83[j] = t86;
			}
			t81 = core::mem::transmute::<[u32; 16], R<1>>(t83);
		} else {
			t81 = ie664a4a234e76455(l, lid0, t78, x2b.wrapping_add(40u64 as usize), x2i);
		}
		t79 = R([vbslq_u32(t78[0], t81[0], t79[0])]);
	}
	if any(&t80) {
		let t87: R<1> = R([vmulq_u32(t55[0], vdupq_n_u32(120))]);
		let t88: R<1> = R([vmulhiq_u32(t55[0], vdupq_n_u32(120))]);
		let t89 = cat_w(lo(t87), lo(t88));
		let t90 = splat64(x2b as usize as u64) + t89;
		let t91 = cat_w(lo(t90), hi(t90));
		let t92: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t93: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t94 = cat_w(t92, t93);
		let t95 = t91 + t94;
		let t96 = lda_u32(t95, t80);
		let t97: R<1>;
		let t98 = bits(&t80);
		if t98.count_ones() <= 2 {
			let t99 = core::mem::transmute::<R<1>, [u32; 16]>(t96);
			let mut t100 = [0u32; 16];
			let mut t101 = t98;
			while t101 != 0 {
				let j = t101.trailing_zeros() as usize;
				t101 &= t101 - 1;
				let t102 = iae1f517d99912b43(l, lid0, splat(u32::MAX), x0, t99[j]);
				t100[j] = t102;
			}
			t97 = core::mem::transmute::<[u32; 16], R<1>>(t100);
		} else {
			let t103 = splat64(x0 as usize as u64);
			t97 = i3f17f166ad8bc938(l, lid0, t80, t103, t96);
		}
		t79 = R([vbslq_u32(t80[0], t97[0], t79[0])]);
	}
	x11 = t79;
	let t104 = splat(1u32);
	let t105: R<1> = R([vaddq_u32(x10[0], t104[0])]);
	let t106 = splat(1024u32);
	let t107: R<1> = R([vmulq_u32(t105[0], t106[0])]);
	let t108: R<1> = R([vcltq_u32(t107[0], x11[0])]);
	let mut t109 = Z1;
	let t110: R<1> = R([vmvnq_u32(t108[0])]);
	{
		let t111: R<1> = R([vaddq_u32(x10[0], t104[0])]);
		let t112: R<1> = R([vmulq_u32(t111[0], t106[0])]);
		t109 = R([vbslq_u32(t108[0], t112[0], t109[0])]);
	}
	{
		t109 = R([vbslq_u32(t110[0], x11[0], t109[0])]);
	}
	x12 = t109;
	x13 = splat64(9223372036854775807i64 as u64);
	x14 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
	let t113: R<1> = R([vmulq_u32(x10[0], t106[0])]);
	let t114 = iota(x4);
	x15 = R([vaddq_u32(t113[0], t114[0])]);
	let mut t115 = live;
	loop {
		let t116: R<1> = R([vcltq_u32(x15[0], x12[0])]);
		t115 = R([vandq_u32(t115[0], t116[0])]);
		if !any(&t115) { break; }
		let t117: R<1> = R([vceqq_u32(x7[0], t0[0])]);
		let mut t118 = Z2;
		let t119: R<1> = R([vandq_u32(t115[0], t117[0])]);
		let t120: R<1> = R([vbicq_u32(t115[0], t117[0])]);
		if any(&t119) {
			let t121 = id697704cb70d890c(l, lid0, t119, x2b.wrapping_add(40u64 as usize), x2i, x15, x9);
			t118 = R(core::array::from_fn(|r| vbslq_u32(t119[0], t121[r], t118[r])));
		}
		if any(&t120) {
			let t122: R<1> = R([vmulq_u32(t55[0], vdupq_n_u32(120))]);
			let t123: R<1> = R([vmulhiq_u32(t55[0], vdupq_n_u32(120))]);
			let t124 = cat_w(lo(t122), lo(t123));
			let t125 = splat64(x2b as usize as u64) + t124;
			let t126 = cat_w(lo(t125), hi(t125));
			let t127: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
			let t128: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
			let t129 = cat_w(t127, t128);
			let t130 = t126 + t129;
			let t131 = lda_u32(t130, t120);
			let t132: R<2>;
			let t133 = bits(&t120);
			if t133.count_ones() <= 2 {
				let t134 = core::mem::transmute::<R<1>, [u32; 16]>(t131);
				let t135 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
				let t136 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
				let mut t137 = [0u32; 32];
				let mut t138 = t133;
				while t138 != 0 {
					let j = t138.trailing_zeros() as usize;
					t138 &= t138 - 1;
					let t139 = i7e5ffe48d8d65498(l, lid0, splat(u32::MAX), x0, t134[j], t135[j], t136[j]);
					t137[j] = vgetq_lane_u32::<0>(t139[0]);
					t137[16 + j] = vgetq_lane_u32::<0>(t139[1]);
				}
				t132 = core::mem::transmute::<[u32; 32], R<2>>(t137);
			} else {
				let t140 = splat64(x0 as usize as u64);
				t132 = ic3bf9e2590c16834(l, lid0, t120, t140, t131, x15, x9);
			}
			t118 = R(core::array::from_fn(|r| vbslq_u32(t120[0], t132[r], t118[r])));
		}
		x16 = t118;
		let t141 = lt64s(x16, x13);
		let mut t142 = Z2;
		let t143: R<1> = R([vandq_u32(t115[0], t141[0])]);
		let t144: R<1> = R([vbicq_u32(t115[0], t141[0])]);
		{
			t142 = R(core::array::from_fn(|r| vbslq_u32(t143[0], x16[r], t142[r])));
		}
		{
			t142 = R(core::array::from_fn(|r| vbslq_u32(t144[0], x13[r], t142[r])));
		}
		x13 = R(core::array::from_fn(|r| vbslq_u32(t115[0], t142[r], x13[r])));
		let t145 = lt64s(x14, x16);
		let mut t146 = Z2;
		let t147: R<1> = R([vandq_u32(t115[0], t145[0])]);
		let t148: R<1> = R([vbicq_u32(t115[0], t145[0])]);
		{
			t146 = R(core::array::from_fn(|r| vbslq_u32(t147[0], x16[r], t146[r])));
		}
		{
			t146 = R(core::array::from_fn(|r| vbslq_u32(t148[0], x14[r], t146[r])));
		}
		x14 = R(core::array::from_fn(|r| vbslq_u32(t115[0], t146[r], x14[r])));
		let t149: R<1> = R([vandq_u32(t115[0], live[0])]);
		let t150 = splat(x5);
		x15 = R([vaddq_u32(x15[0], t150[0])]);
	}
	x13 = i4e10f74ab2c336b8(l, lid0, 1u32, x13, x4, x5, arg8_x6);
	x14 = i4e10f74ab2c336b8(l, lid0, 2u32, x14, x4, x5, arg8_x6);
	if (((x4) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 15))) {
		return;
	} else {
		let t151: R<1> = R([vcneq_u32(t114[0], t0[0])]);
		let t152: R<1> = R([vandq_u32(live[0], t151[0])]);
		{
			live = R([vbicq_u32(live[0], t152[0])]);
		}
		if any(&live) {
			let t153 = iota(x1i);
			let t154 = ix_on(live, t153);
			let t155 = ld_u64(x1b as *const u8, t154, 104);
			let t156 = ix_on(live, t153);
			let t157 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t156, 104);
			let t158 = splat(16u32.wrapping_mul(x3));
			let t159: R<1> = R([vaddq_u32(t157[0], t158[0])]);
			let t160: R<1> = R([t159[0]]);
			let t161 = t155 + cat_w(t160, Z1);
			sta_u64(t161, live, x13);
			let t162 = ix_on(live, t153);
			let t163 = ld_u64(x1b as *const u8, t162, 104);
			let t164 = ix_on(live, t153);
			let t165 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t164, 104);
			let t166 = splat(16u32.wrapping_mul(x3));
			let t167: R<1> = R([vaddq_u32(t165[0], t166[0])]);
			let t168 = splat(8u32);
			let t169: R<1> = R([vaddq_u32(t167[0], t168[0])]);
			let t170: R<1> = R([t169[0]]);
			let t171 = t163 + cat_w(t170, Z1);
			sta_u64(t171, live, x14);
		}
	}
}

/// `consolidate_passes_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9805b86797c35692(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let [mut x12_16, mut x12_20] = [Z1; 2];
	let mut x12_0 = Z2;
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
		let t11 = i20f84c9e63179739(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		let t17 = ix_on(live, t13);
		x12_0 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t17, 64);
		let t18 = addrs_w(x12_0, live);
		let t19 = ix_on(live, t13);
		x12_16 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16) as *const u8, t19, 64);
		let t20 = ix_on(live, t13);
		x12_20 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(20) as *const u8, t20, 64);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t21 = ix_on(live, t13);
		let t22 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t21, 48);
		i9e080d0ad6fe812d(l, lid0, live, t11.as_ptr() as *const u8, 0u32, x12_0, 12u32, x12_0, x12_16, x12_20, t22, x10);
	}
}

/// `bloom_x`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9868e50c257ca2a9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, mut x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = 0u32;
	't0: loop {
		if !(x2 < (x0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let t1 = i369924d78e255c9f(l, lid0, live, x0, x2);
		let mut t2: bool = t1 == 16u32;
		if t2 {
			let t3 = x1;
			x1 = x1.wrapping_sub(1u32);
			t2 = t3 == 0u32;
		}
		if t2 {
			res = x2;
			return res;
		}
		let t4 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = 4294967295u32;
	return res;
}

/// `clif_rel_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98735690a6c407b9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u64) -> R<2> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14: u64 = 0;
	let mut x15: u8 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u8 = 0;
	let mut x19: u8 = 0;
	let mut x20: u8 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u64 = 0;
	let mut x26: u32 = 0;
	let mut x27: u8 = 0;
	let mut x28: u8 = 0;
	let mut x29: u8 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x9, mut x37, mut x38, mut x42, mut x43] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x5 = 0u32;
	x6 = 0u32;
	x7 = 0u32;
	x8 = 0u32;
	x9 = splat64(0u64);
	x10 = 0u32;
	x11 = 0u32;
	x12 = 0u32;
	x13 = 0u64;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4 as u32;
	x14 = (x0.wrapping_add((x5.wrapping_add(144u32) as u64) as usize) as *const u64).read_unaligned();
	x15 = (x14 != 0u64) as u8;
	if ((((x15) as i32)) != (0i32)) {
		x16 = x5;
		x10 = x16;
		't0: loop {
			if !(1i32 != 0) { break; }
			't1: {
				x17 = (x0.wrapping_add((x10.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
				x13 = (x0.wrapping_add((x10.wrapping_add(144u32) as u64) as usize) as *const u64).read_unaligned();
				x18 = (x6 < x17) as u8;
				x19 = (x13 != 0u64) as u8;
				x20 = ((x18 as i32) & (x19 as i32)) as u8;
				if ((((x20) as i32)) != (0i32)) {
					x21 = (x0.wrapping_add((x10.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
					x22 = x21 & 64u32;
					let t2: u32;
					if ((x22) != (0u32)) {
						t2 = x8;
					} else {
						t2 = x10;
					}
					x23 = t2;
					x24 = x23.wrapping_add(x13 as u32);
					x25 = (x0.wrapping_add((x10.wrapping_add(152u32) as u64) as usize) as *const u64).read_unaligned();
					x26 = (x0.wrapping_add((x10.wrapping_add(160u32) as u64) as usize) as *const u32).read_unaligned();
					x27 = (x25 != 0u64) as u8;
					x28 = (x6 < x26) as u8;
					x29 = ((x27 as i32) & (x28 as i32)) as u8;
					x30 = x10.wrapping_add(x25 as u32);
					let t3: u32;
					if ((((x29) as i32)) != (0i32)) {
						t3 = x30;
					} else {
						t3 = x24;
					}
					x31 = t3;
					x32 = x31;
					x10 = x32;
					break 't1;
				} else {
					x33 = x10;
					x34 = x17;
					x11 = x33;
					x12 = x34;
					break 't0;
				}
			}
		}
		x35 = x6.wrapping_sub(x12);
		x36 = x11.wrapping_add(40u32);
		x37 = i5dc4dbab765c1694(l, lid0, live, x0, x36, x35, x7);
		x38 = x37;
		x9 = x38;
	} else {
		x39 = (x0.wrapping_add((x5.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
		x40 = x6.wrapping_sub(x39);
		x41 = x5.wrapping_add(40u32);
		x42 = i5dc4dbab765c1694(l, lid0, live, x0, x41, x40, x7);
		x43 = x42;
		x9 = x43;
	}
	res = x9;
	return res;
}

/// `wv_put`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98747490a51aa722(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: *const u8, x3: u32, x4: i32, x5: u32, x6: u32) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x7 = i50f14941f585e4f8(l, lid0, live, x0);
	x8 = ida1ddee9d697f8f3(l, lid0, live, x2, x3, 0u32);
	x9 = 0u32;
	loop {
		if !(x9 < x7) { break; }
		let t0: u32;
		if ((x9) == (3u32)) {
			t0 = 0u32;
		} else {
			let t1 = ida1ddee9d697f8f3(l, lid0, live, x0, x1, x9);
			t0 = (x0.wrapping_add((t1 as u64) as usize) as *const u32).read_unaligned();
		}
		(x2.wrapping_add((x8.wrapping_add(4u32.wrapping_mul(x9)) as u64) as usize) as *mut u32).write_unaligned(t0);
		let t2 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t3 = ida1ddee9d697f8f3(l, lid0, live, x0, x1, 2u32);
	(x2.wrapping_add((x8.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(((x0.wrapping_add((t3 as u64) as usize) as *const u32).read_unaligned() as i32).wrapping_mul(x4) as u32);
	if ((x5) != (4294967295u32)) {
		(x2.wrapping_add((x8.wrapping_add(4u32.wrapping_mul(4u32.wrapping_add(x5))) as u64) as usize) as *mut u32).write_unaligned(x6);
	}
}

/// `stat_items`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98854e79d964f87d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(12usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(24usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(24usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a4: u32 = (x0.wrapping_add(12usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a5: u32 = (x0.wrapping_add(24usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_mul(a1).wrapping_add(a2.wrapping_mul(a3)).wrapping_add(a4.wrapping_mul(a5));
	return res;
}

/// `delta_refer`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98c0c782d35841cc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg2_x1: *const u8, x2: u32) {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add(64usize) as *mut u32).write_unaligned(809911634u32);
	x3 = 0u32;
	x4 = 0u32;
	't0: loop {
		if !(x4 < x2) { break; }
		't1: {
			let mut t2: bool = (arg2_x1.wrapping_add((2u32.wrapping_mul(x4) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 4294967295u32;
			if !t2 {
				t2 = x3 >= 30u32;
			}
			if t2 {
				break 't1;
			}
			(x0.wrapping_add((72u32.wrapping_add(8u32.wrapping_mul(x3)) as u64) as usize) as *mut u32).write_unaligned((arg2_x1.wrapping_add((2u32.wrapping_mul(x4) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(x0.wrapping_add((76u32.wrapping_add(8u32.wrapping_mul(x3)) as u64) as usize) as *mut u32).write_unaligned((arg2_x1.wrapping_add((2u32.wrapping_mul(x4).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t3 = x3;
			x3 = x3.wrapping_add(1u32);
		}
		let t4 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	(x0.wrapping_add(68usize) as *mut u32).write_unaligned(x3);
}

/// `phase_gone`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9948c5883f741b27(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: *const u8, x3: u32) {
	let [mut x4, mut x6, mut x5_0, mut x5_16, mut x5_20] = [Z1; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x1b as *const u8, t3, 64);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t5, 64);
	let t7 = ix_on(live, t0);
	let t8 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t7, 64);
	let t9 = i869658fcd4733343(l, lid0, live, t4, 24u32, t6, t8);
	let t10: R<1> = R([vmlaq_u32(vdupq_n_u32(x3.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t11: R<1> = R([vaddq_u32(t9[0], t10[0])]);
	let t12: R<1> = R([t11[0]]);
	let t13 = t2 + cat_w(t12, Z1);
	x4 = lda_u32(t13, live);
	let t14 = ix_on(live, t0);
	let t15 = ld_u64(x1b as *const u8, t14, 64);
	let t16 = ix_on(live, t0);
	let t17 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t16, 64);
	let t18 = splat(4u32);
	let t19: R<1> = R([vmulq_u32(t18[0], x4[0])]);
	let t20: R<1> = R([vaddq_u32(t17[0], t19[0])]);
	let t21: R<1> = R([t20[0]]);
	let t22 = t15 + cat_w(t21, Z1);
	let t23 = lda_u32(t22, live);
	let t24 = i6c86c6ff5c793c7f(l, lid0, live, x1b, x1i, t23);
	let t25 = iota(0u32);
	let t26 = ix_on(live, t25);
	x5_0 = ld_u32((t24.as_ptr() as *const u8) as *const u8, t26, 24);
	let t27 = ix_on(live, t25);
	x5_16 = ld_u32((t24.as_ptr() as *const u8).wrapping_add(16) as *const u8, t27, 24);
	let t28 = ix_on(live, t25);
	x5_20 = ld_u32((t24.as_ptr() as *const u8).wrapping_add(20) as *const u8, t28, 24);
	let t29 = iota(x3);
	x6 = R([vsubq_u32(t29[0], x5_0[0])]);
	let t30: R<1> = R([vcgeq_u32(x6[0], x5_16[0])]);
	let t31: R<1> = R([vandq_u32(live[0], t30[0])]);
	{
		live = R([vbicq_u32(live[0], t31[0])]);
	}
	if any(&live) {
		let t32 = i5f24ed675e925d7d(l, lid0, live, x2);
		let t33: R<1> = R([vaddq_u32(x5_20[0], x6[0])]);
		let t34 = i3432fcb324aa684d(l, lid0, live, x0b, x0i, x1b, x1i, x5_0);
		let t35 = splat(t32);
		i86775277cdb3258d(l, lid0, live, x2, t35, t33, 0u32, t34);
		let t36 = i5f24ed675e925d7d(l, lid0, live, x2);
		let t37: R<1> = R([vaddq_u32(x5_20[0], x6[0])]);
		let t38 = ix_on(live, t0);
		let t39 = ld_u64(x1b as *const u8, t38, 64);
		let t40 = ix_on(live, t0);
		let t41 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t40, 64);
		let t42: R<1> = R([vmulq_u32(t18[0], x4[0])]);
		let t43: R<1> = R([vaddq_u32(t41[0], t42[0])]);
		let t44: R<1> = R([t43[0]]);
		let t45 = t39 + cat_w(t44, Z1);
		let t46 = lda_u32(t45, live);
		let t47 = splat(t36);
		let t48 = cat_w(lo(t46), Z1);
		i86775277cdb3258d(l, lid0, live, x2, t47, t37, 1u32, t48);
	}
}

/// `merge_passes_more`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99a9b593118a673c(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = i25387e31e9d877d6(l, lid0, splat(u32::MAX), arg0, x1, x2, 0i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t1, x6_44);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i0ae9de9c8bf4cb17(l, lid0, x7_0, 12u32, x6_44);
	return res;
}

/// `enc_sizes`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99ba57168d0dc66d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [u8; 248] {
    let a0: u32 = (x0.wrapping_add(84usize) as *const u32).read_unaligned();
    let a1: i64 = (x0 as *const i64).read_unaligned();
    let a2: i64 = (x0.wrapping_add(8usize) as *const i64).read_unaligned();
    let a3: u64 = (x0.wrapping_add(40usize) as *const u64).read_unaligned();
    let a4: i64 = (x0.wrapping_add(40usize).wrapping_add(8usize) as *const i64).read_unaligned();
    let a5: u32 = (x0.wrapping_add(80usize) as *const u32).read_unaligned();
    let a6: i64 = (x0.wrapping_add(16usize) as *const i64).read_unaligned();
    let a7: u64 = (x0.wrapping_add(72usize) as *const u64).read_unaligned();
	let mut x2 = [0u8; 248];
	let mut x3: u32 = 0;
	let mut x5: bool = false;
	let mut x6: u32 = 0;
	let mut x7: u64 = 0;
	let mut x4_0: u64 = 0;
	let mut x4_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 248] = [0u8; 248];
	if !any(&live) { return res; }
	if any(&live) { core::ptr::copy(x0, (x2.as_mut_ptr() as *const u8) as *mut u8, 88); }
	let mut t0: bool = a0 == 0u32;
	if !t0 {
		t0 = a1 == a2;
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(88usize) as *mut bool).write_unaligned(t0);
	let t1: i64;
	if ((a0) == (0u32)) {
		t1 = 0i64;
	} else {
		t1 = a1;
	}
	let t2 = id5b56aa1e377c4f9(l, lid0, live, a0, t1);
	if any(&live) { core::ptr::copy(t2.as_ptr(), (x2.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut u8, 64); }
	if ((x2.as_mut_ptr() as *const u8).wrapping_add(88usize) as *const bool).read_unaligned() {
		res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 248]).read_unaligned();
		return res;
	}
	x3 = a0;
	let t3 = i06f9887af9339b8b(l, lid0, live, x0.wrapping_add(56usize), x0.wrapping_add(40usize));
	x4_0 = (t3.as_ptr() as *const u64).read_unaligned();
	x4_8 = (t3.as_ptr().wrapping_add(8) as *const i64).read_unaligned();
	x5 = (a3 as i64).wrapping_shr(63i64 as u32) == a4;
	((x2.as_mut_ptr() as *const u8).wrapping_add(232usize) as *mut u64).write_unaligned(!0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut u32).write_unaligned(64u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut i64).write_unaligned(0i64);
	let mut t4: bool = x4_8 == 0i64;
	if t4 {
		t4 = x5;
	}
	if t4 {
		let t5 = i8e8c8f05a0dfba13(l, lid0, live, x4_0);
		((x2.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut u32).write_unaligned(t5);
		let t6 = i0923fb02808295b1(l, lid0, live, x3 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(176usize) as *const u32).read_unaligned());
		((x2.as_mut_ptr() as *const u8).wrapping_add(232usize) as *mut u64).write_unaligned(t6);
		((x2.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut i64).write_unaligned(a3 as i64);
	}
	let t7 = i8e8c8f05a0dfba13(l, lid0, live, (a2 as u64).wrapping_sub(a1 as u64));
	((x2.as_mut_ptr() as *const u8).wrapping_add(160usize) as *mut u32).write_unaligned(t7);
	let t8 = i0923fb02808295b1(l, lid0, live, x3 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(160usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(192usize) as *mut u64).write_unaligned(t8);
	let t9 = i8e8c8f05a0dfba13(l, lid0, live, x3 as u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(164usize) as *mut u32).write_unaligned(t9);
	let t10: u64;
	if ((a5) > (x1)) {
		t10 = (!0u64).checked_div(4u64).unwrap_or(0);
	} else {
		t10 = i0923fb02808295b1(l, lid0, live, a5 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(160usize) as *const u32).read_unaligned());
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(200usize) as *mut u64).write_unaligned(t10);
	let t11: u64;
	if ((a5) > (x1)) {
		t11 = (!0u64).checked_div(4u64).unwrap_or(0);
	} else {
		t11 = i0923fb02808295b1(l, lid0, live, a5 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(164usize) as *const u32).read_unaligned());
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(208usize) as *mut u64).write_unaligned(t11);
	x6 = x3.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32);
	let t12 = i8e8c8f05a0dfba13(l, lid0, live, (a6 as u64).wrapping_sub(a1 as u64));
	((x2.as_mut_ptr() as *const u8).wrapping_add(168usize) as *mut u32).write_unaligned(t12);
	let t13 = i8e8c8f05a0dfba13(l, lid0, live, a7);
	((x2.as_mut_ptr() as *const u8).wrapping_add(172usize) as *mut u32).write_unaligned(7u32.wrapping_add(t13));
	((x2.as_mut_ptr() as *const u8).wrapping_add(216usize) as *mut u64).write_unaligned(a7.checked_div(64u64).unwrap_or(0).wrapping_add(2u64));
	let t14 = i0923fb02808295b1(l, lid0, live, x6 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(168usize) as *const u32).read_unaligned());
	let t15 = i0923fb02808295b1(l, lid0, live, x6 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(172usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(224usize) as *mut u64).write_unaligned(t14.wrapping_add(t15));
	x7 = ((x2.as_mut_ptr() as *const u8).wrapping_add(192usize) as *const u64).read_unaligned();
	let t16: u64;
	if (((((x2.as_mut_ptr() as *const u8).wrapping_add(200usize) as *const u64).read_unaligned()).wrapping_add(((x2.as_mut_ptr() as *const u8).wrapping_add(208usize) as *const u64).read_unaligned())) < (x7)) {
		t16 = ((x2.as_mut_ptr() as *const u8).wrapping_add(200usize) as *const u64).read_unaligned().wrapping_add(((x2.as_mut_ptr() as *const u8).wrapping_add(208usize) as *const u64).read_unaligned());
	} else {
		t16 = x7;
	}
	x7 = t16;
	let t17: u64;
	if ((((x2.as_mut_ptr() as *const u8).wrapping_add(232usize) as *const u64).read_unaligned()) < (x7)) {
		t17 = ((x2.as_mut_ptr() as *const u8).wrapping_add(232usize) as *const u64).read_unaligned();
	} else {
		t17 = x7;
	}
	x7 = t17;
	let t18: u64;
	if (((((x2.as_mut_ptr() as *const u8).wrapping_add(216usize) as *const u64).read_unaligned()).wrapping_add(((x2.as_mut_ptr() as *const u8).wrapping_add(224usize) as *const u64).read_unaligned())) < (x7)) {
		t18 = ((x2.as_mut_ptr() as *const u8).wrapping_add(216usize) as *const u64).read_unaligned().wrapping_add(((x2.as_mut_ptr() as *const u8).wrapping_add(224usize) as *const u64).read_unaligned());
	} else {
		t18 = x7;
	}
	x7 = t18;
	((x2.as_mut_ptr() as *const u8).wrapping_add(240usize) as *mut u64).write_unaligned(x7);
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 248]).read_unaligned();
	return res;
}

/// `tot_b`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99c9e386671eeeeb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(48usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_add(2u32.wrapping_mul(x1).wrapping_add(x2).wrapping_mul(128u32));
	return res;
}

/// `wv_crows`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99d65954ff583573(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: i64 = 0;
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(x1).wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned() as i64;
	x3 = x2.wrapping_add(((x0.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(x1).wrapping_add(1u32))) as u64) as usize) as *const u32).read_unaligned() as i32) as i64);
	if ((x2) == (x3)) {
		res = 0u32;
		return res;
	}
	let t0: u32;
	if ((x2) > (0i64)) {
		t0 = 1u32;
	} else {
		t0 = 0u32;
	}
	let t1: u32;
	if ((x3) > (0i64)) {
		t1 = 1u32;
	} else {
		t1 = 0u32;
	}
	res = t0.wrapping_add(t1);
	return res;
}

/// `ch_arity`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99e731213a8d11a0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x6: u32 = 0;
	let [mut x5, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = Z1;
		return res;
	}
	x5 = Z1;
	let t0 = i974fd6e1d832a64c(l, lid0, live, a1, a0, 0u32, x1, 1u32, x2);
	x7 = i7ecf56055cb2881c(l, lid0, live, t0.as_ptr() as *const u8, 0u32);
	let mut t1 = live;
	loop {
		let t2 = splat(4294967295u32);
		let t3: R<1> = R([vcneq_u32(x7[0], t2[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4 = splat64(a1 as usize as u64);
		let t5 = splat(a0);
		let t6 = splat(2u32);
		let t7 = i35c2d45e0abb7129(l, lid0, t1, t4, t5, x7, t6);
		let t8 = eq64(t7, x3);
		let t9: R<1> = R([vandq_u32(t1[0], t8[0])]);
		let mut t10: R<1> = t8;
		if any(&t9) {
			let t11 = splat(3u32);
			let t12 = i35c2d45e0abb7129(l, lid0, t9, t4, t5, x7, t11);
			let t13 = eq64(t12, x4);
			t10 = R([vbslq_u32(t9[0], t13[0], t10[0])]);
		}
		let t14: R<1> = R([vandq_u32(t1[0], t10[0])]);
		{
			let t15 = x5;
			x5 = R([vsubq_u32(x5[0], t14[0])]);
		}
		let t16: R<1> = R([vandq_u32(t1[0], live[0])]);
		x7 = i7ecf56055cb2881c(l, lid0, t16, t0.as_ptr() as *const u8, 0u32);
	}
	res = x5;
	return res;
}

/// `ix_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99f166f8ee1450ae(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8) -> [[u8; 312]; 16] {
	let mut x2 = [[0u8; 312]; 16];
	let mut live = k;
	let mut res: [[u8; 312]; 16] = [[0u8; 312]; 16];
	if !any(&live) { return res; }
	let t0 = i73380b2fb1bbd127(l, lid0, live, x0b, x0i);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(216)), ((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(312)) as *mut u8, 216); } }
	let t2 = i5d1e6755a9f85b05(l, lid0, live, x1);
	let t3 = splat(t2);
	let t4 = iota(0u32);
	let t5 = words1(t4);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(216u64 as usize) as *mut u8).add(t5[j] as usize * 312));
	let t6 = ie3ca8e513f38f25e(l, lid0, live, x0b, x0i, x1);
	let t7 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t7[j] != 0 { core::ptr::copy(((t6.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x2.as_mut_ptr() as *const u8).wrapping_add(232u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(312)) as *mut u8, 80); } }
	let t8 = i6db13415e22d0687(l, lid0, live, (x2.as_mut_ptr() as *const u8).wrapping_add(232u64 as usize), 0u32);
	let t9 = words1(t4);
	stj_u32(live, t8, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(220u64 as usize) as *mut u8).add(t9[j] as usize * 312));
	let t10 = ix_on(live, t4);
	let t11 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(216u64 as usize) as *const u8, t10, 312);
	let t12 = splat(8u32);
	let t13: R<1> = R([vaddq_u32(t11[0], t12[0])]);
	let t14 = ix_on(live, t13);
	let t15 = ld_u32(x1 as *const u8, t14, 1);
	let t16 = words1(t4);
	stj_u32(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(224u64 as usize) as *mut u8).add(t16[j] as usize * 312));
	let t17 = splat(1u32);
	let t18 = words1(t4);
	stj_u32(live, t17, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(228u64 as usize) as *mut u8).add(t18[j] as usize * 312));
	let mut t19 = live;
	loop {
		let t20 = ix_on(t19, t4);
		let t21 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(228u64 as usize) as *const u8, t20, 312);
		let t22 = ix_on(t19, t4);
		let t23 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(220u64 as usize) as *const u8, t22, 312);
		let t24: R<1> = R([vcltq_u32(t21[0], t23[0])]);
		t19 = R([vandq_u32(t19[0], t24[0])]);
		if !any(&t19) { break; }
		let t25 = ix_on(t19, t4);
		let t26 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(228u64 as usize) as *const u8, t25, 312);
		let t27 = splat(2u32);
		let t28: R<1> = R([vmulq_u32(t26[0], t27[0])]);
		let t29 = words1(t4);
		stj_u32(t19, t28, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(228u64 as usize) as *mut u8).add(t29[j] as usize * 312));
	}
	for j in 0..16 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(312)) as *const [u8; 312]).read_unaligned(); } }
	return res;
}

/// `probe_cmp`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9a376e827a92c760(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>) -> R<1> {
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
		x5 = i81ec57fa4bfb0930(l, lid0, t0, x1b, x1i, x2, t3);
		let t10: R<2>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t13 = [0u32; 32];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[16 + j] = (t16 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 32], R<2>>(t13);
		} else {
			t10 = ib7ea59d01a9d09cb(l, lid0, t0, x0, x4);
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

/// `state_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9a3d9782dc05f988(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i27d9778aa045b7dc(l, lid0, live, x0, x1, x2);
	let t1 = id592e9fd1849dd25(l, lid0, live, x0, t0);
	res = i8da124ecc0d6ebc5(l, lid0, live, t1.as_ptr(), x2, x3);
	return res;
}

/// `wv_outputs`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9a844929e96b0e4d(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: R<1>, x10: u32, x11: R<2>, x12: R<1>) -> R<1> {
	let mut x14: u32 = 0;
	let [mut x13, mut x16, mut x17, mut x19, mut x20, mut x21, mut x22, mut x24, mut x25, mut x26] = [Z1; 10];
	let [mut x15, mut x18, mut x23] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = ie3f59bb709e17b41(l, lid0, live, t0, x9);
	let t2 = i432ee795c44c84ee(l, lid0, live, t1);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let t4 = ne64(x11, splat64(0u64));
		let t5: R<1> = R([vandq_u32(t3[0], t4[0])]);
		{
			let t6 = bits(&t5);
			if t6.count_ones() <= 2 {
				let t7 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
				let t8 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					i98747490a51aa722(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t7[16 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j], 1i32, 4294967295u32, 0u32);
				}
			} else {
				let t10 = splat64(x7 as usize as u64);
				let t11 = iota(x8);
				let t12 = splat(1i32 as u32);
				let t13 = splat(4294967295u32);
				let t14 = Z1;
				i530c0a62a65041a1(l, lid0, t5, t10, t11, x11, x12, t12, t13, t14);
			}
		}
		let t15 = splat(1u32);
		res = R([vbslq_u32(t3[0], t15[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t16: R<1>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let mut t18 = [0u32; 16];
			let mut t19 = t17;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 0u32);
				t18[j] = t20;
			}
			t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
		} else {
			let t21 = splat64(x7 as usize as u64);
			let t22 = iota(x8);
			let t23 = Z1;
			t16 = i5eb6b67aede8ef98(l, lid0, live, t21, t22, t23);
		}
		let t24 = ix_on(live, t16);
		let t25 = ld_u32(x7 as *const u8, t24, 1);
		let t26: R<1>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let t28 = core::mem::transmute::<R<1>, [u32; 16]>(t25);
			let mut t29 = [0u32; 16];
			let mut t30 = t27;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = i40d7fc972253f69e(l, lid0, splat(u32::MAX), x1, t28[j]);
				t29[j] = t31;
			}
			t26 = core::mem::transmute::<[u32; 16], R<1>>(t29);
		} else {
			t26 = ie87b9e27d1fb4d24(l, lid0, live, x1, t25);
		}
		let t32 = Z1;
		let t33: R<1> = R([vcneq_u32(t26[0], t32[0])]);
		let t34: R<1> = R([vandq_u32(live[0], t33[0])]);
		if any(&t34) {
			let t35 = iota(x8);
			let t36 = ic8e42795002328b7(l, lid0, t34, arg0, x1, x4, x7, t35, x6);
			let t37 = i5e079287a771bd80(l, lid0, t34, t36.as_ptr() as *const u8, 0u32, x5, x9, x11, x12);
			res = R([vbslq_u32(t34[0], t37[0], res[0])]);
			live = R([vbicq_u32(live[0], t34[0])]);
		}
		if any(&live) {
			let t38: R<1>;
			let t39 = bits(&live);
			if t39.count_ones() <= 2 {
				let mut t40 = [0u32; 16];
				let mut t41 = t39;
				while t41 != 0 {
					let j = t41.trailing_zeros() as usize;
					t41 &= t41 - 1;
					let t42 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 1u32);
					t40[j] = t42;
				}
				t38 = core::mem::transmute::<[u32; 16], R<1>>(t40);
			} else {
				let t43 = splat64(x7 as usize as u64);
				let t44 = iota(x8);
				let t45 = splat(1u32);
				t38 = i5eb6b67aede8ef98(l, lid0, live, t43, t44, t45);
			}
			let t46 = ix_on(live, t38);
			x13 = ld_u32(x7 as *const u8, t46, 1);
			let t47 = i0f4f9439a8f8e9c9(l, lid0, live, arg0, x2, x13, x3);
			let t48: R<2>;
			let t49 = bits(&live);
			if t49.count_ones() <= 2 {
				let t50 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
				let mut t51 = [0u32; 32];
				let mut t52 = t49;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x2, t50[j]);
					let t54: u64 = t53 as u64;
					t51[j] = t54 as u32;
					t51[16 + j] = (t54 >> 32) as u32;
				}
				t48 = core::mem::transmute::<[u32; 32], R<2>>(t51);
			} else {
				t48 = iad27f547e8f12d89(l, lid0, live, x2, x13);
			}
			x15 = t48;
			x16 = t32;
			let mut t55: bool = x10 == 1u32;
			if !t55 {
				t55 = x10 == 2u32;
			}
			if t55 {
				let t56: R<1>;
				let t57 = bits(&live);
				if t57.count_ones() <= 2 {
					let t58 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
					let mut t59 = [0u32; 16];
					let mut t60 = t57;
					while t60 != 0 {
						let j = t60.trailing_zeros() as usize;
						t60 &= t60 - 1;
						let t61 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), x1, t58[j]);
						t59[j] = t61;
					}
					t56 = core::mem::transmute::<[u32; 16], R<1>>(t59);
				} else {
					let t62 = splat64(x1 as usize as u64);
					t56 = iad5df55d7c5124bd(l, lid0, live, t62, x9);
				}
				x17 = t56;
				let t63: R<2>;
				let t64 = bits(&live);
				if t64.count_ones() <= 2 {
					let t65 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
					let t66 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
					let mut t67 = [0u32; 32];
					let mut t68 = t64;
					while t68 != 0 {
						let j = t68.trailing_zeros() as usize;
						t68 &= t68 - 1;
						let t69: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
						let t70 = i140bac435834a0e3(l, lid0, x1, t69, ((t65[16 + j] as u64) << 32 | t65[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t66[j]);
						t67[j] = vgetq_lane_u32::<0>(t70[0]);
						t67[16 + j] = vgetq_lane_u32::<0>(t70[1]);
					}
					t63 = core::mem::transmute::<[u32; 32], R<2>>(t67);
				} else {
					let t71 = iota(0u32);
					let t72: R<1> = R([vmulq_u32(t71[0], vdupq_n_u32(168))]);
					let t73: R<1> = R([vmulhiq_u32(t71[0], vdupq_n_u32(168))]);
					let t74 = cat_w(lo(t72), lo(t73));
					let t75 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t74;
					let t76 = cat_w(lo(t75), hi(t75));
					t63 = if15eec92dc387f5c(l, lid0, live, x1, t76, x15, x7, x8, x9);
				}
				x18 = t63;
				x19 = R([x18[0]]);
				let t77 = shr64(x18, 32u64 as u32);
				x20 = R([t77[0]]);
				let t78: R<1>;
				let t79 = bits(&live);
				if t79.count_ones() <= 2 {
					let t80 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
					let t81 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
					let mut t82 = [0u32; 16];
					let mut t83 = t79;
					while t83 != 0 {
						let j = t83.trailing_zeros() as usize;
						t83 &= t83 - 1;
						let t84: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
						let t85 = i76acb8dbef277f11(l, lid0, splat(u32::MAX), t84, t80[j], t81[j]);
						t82[j] = vgetq_lane_u32::<0>(t85[0]);
					}
					t78 = core::mem::transmute::<[u32; 16], R<1>>(t82);
				} else {
					let t86 = iota(0u32);
					let t87: R<1> = R([vmulq_u32(t86[0], vdupq_n_u32(168))]);
					let t88: R<1> = R([vmulhiq_u32(t86[0], vdupq_n_u32(168))]);
					let t89 = cat_w(lo(t87), lo(t88));
					let t90 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t89;
					let t91 = cat_w(lo(t90), hi(t90));
					t78 = i4233f30ef9952b84(l, lid0, live, t91, x20, x19);
				}
				x21 = t78;
				let mut t92 = live;
				loop {
					let t93 = splat(4294967295u32);
					let t94: R<1> = R([vcneq_u32(x21[0], t93[0])]);
					t92 = R([vandq_u32(t92[0], t94[0])]);
					if !any(&t92) { break; }
					let t95: R<1>;
					let t96 = bits(&t92);
					if t96.count_ones() <= 2 {
						let t97 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
						let t98 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let t99 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
						let mut t100 = [0u32; 16];
						let mut t101 = t96;
						while t101 != 0 {
							let j = t101.trailing_zeros() as usize;
							t101 &= t101 - 1;
							let t102: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t103 = i80ed2983b35b6e2b(l, lid0, x1, t102, ((t97[16 + j] as u64) << 32 | t97[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t98[j], t99[j]);
							t100[j] = vgetq_lane_u32::<0>(t103[0]);
						}
						t95 = core::mem::transmute::<[u32; 16], R<1>>(t100);
					} else {
						let t104 = iota(0u32);
						let t105: R<1> = R([vmulq_u32(t104[0], vdupq_n_u32(168))]);
						let t106: R<1> = R([vmulhiq_u32(t104[0], vdupq_n_u32(168))]);
						let t107 = cat_w(lo(t105), lo(t106));
						let t108 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t107;
						let t109 = cat_w(lo(t108), hi(t108));
						t95 = i039ab9986397a9a1(l, lid0, t92, x1, t109, x15, x7, x8, x9, x21);
					}
					let t110: R<1> = R([vandq_u32(t92[0], t95[0])]);
					{
						let t111 = ne64(x11, splat64(0u64));
						let t112: R<1> = R([vandq_u32(t110[0], t111[0])]);
						{
							let t113: R<1> = R([vaddq_u32(x12[0], x16[0])]);
							let t114 = bits(&t112);
							if t114.count_ones() <= 2 {
								let t115 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
								let t116 = core::mem::transmute::<R<1>, [u32; 16]>(t113);
								let t117 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
								let t118 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
								let mut t119 = t114;
								while t119 != 0 {
									let j = t119.trailing_zeros() as usize;
									t119 &= t119 - 1;
									i98747490a51aa722(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t115[16 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], 1i32, t117[j], t118[j]);
								}
							} else {
								let t120 = splat64(x7 as usize as u64);
								let t121 = iota(x8);
								let t122 = splat(1i32 as u32);
								i530c0a62a65041a1(l, lid0, t112, t120, t121, x11, t113, t122, x17, x21);
							}
						}
						let t123 = x16;
						x16 = R([vsubq_u32(x16[0], t110[0])]);
					}
					let t124: R<1> = R([vandq_u32(t92[0], live[0])]);
					let t125: R<1>;
					let t126 = bits(&t124);
					if t126.count_ones() <= 2 {
						let t127 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
						let t128 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
						let t129 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
						let mut t130 = [0u32; 16];
						let mut t131 = t126;
						while t131 != 0 {
							let j = t131.trailing_zeros() as usize;
							t131 &= t131 - 1;
							let t132: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t133 = i31efad080ea63b2f(l, lid0, splat(u32::MAX), t132, t127[j], t128[j], t129[j]);
							t130[j] = vgetq_lane_u32::<0>(t133[0]);
						}
						t125 = core::mem::transmute::<[u32; 16], R<1>>(t130);
					} else {
						let t134 = iota(0u32);
						let t135: R<1> = R([vmulq_u32(t134[0], vdupq_n_u32(168))]);
						let t136: R<1> = R([vmulhiq_u32(t134[0], vdupq_n_u32(168))]);
						let t137 = cat_w(lo(t135), lo(t136));
						let t138 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t137;
						let t139 = cat_w(lo(t138), hi(t138));
						t125 = iaa488a4acb8e10e9(l, lid0, t124, t139, x20, x19, x21);
					}
					x21 = t125;
				}
				res = R([vbslq_u32(live[0], x16[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
			if any(&live) {
				if ((x10) == (3u32)) {
					x22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					let t140: R<2>;
					let t141 = bits(&live);
					if t141.count_ones() <= 2 {
						let t142 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
						let t143 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let mut t144 = [0u32; 32];
						let mut t145 = t141;
						while t145 != 0 {
							let j = t145.trailing_zeros() as usize;
							t145 &= t145 - 1;
							let t146: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t147 = i140bac435834a0e3(l, lid0, x1, t146, ((t142[16 + j] as u64) << 32 | t142[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t143[j]);
							t144[j] = vgetq_lane_u32::<0>(t147[0]);
							t144[16 + j] = vgetq_lane_u32::<0>(t147[1]);
						}
						t140 = core::mem::transmute::<[u32; 32], R<2>>(t144);
					} else {
						let t148 = iota(0u32);
						let t149: R<1> = R([vmulq_u32(t148[0], vdupq_n_u32(168))]);
						let t150: R<1> = R([vmulhiq_u32(t148[0], vdupq_n_u32(168))]);
						let t151 = cat_w(lo(t149), lo(t150));
						let t152 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t151;
						let t153 = cat_w(lo(t152), hi(t152));
						t140 = if15eec92dc387f5c(l, lid0, live, x1, t153, x15, x7, x8, x9);
					}
					x23 = t140;
					x24 = R([x23[0]]);
					let t154 = shr64(x23, 32u64 as u32);
					x25 = R([t154[0]]);
					let t155: R<1>;
					let t156 = bits(&live);
					if t156.count_ones() <= 2 {
						let t157 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
						let t158 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
						let mut t159 = [0u32; 16];
						let mut t160 = t156;
						while t160 != 0 {
							let j = t160.trailing_zeros() as usize;
							t160 &= t160 - 1;
							let t161: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t162 = i76acb8dbef277f11(l, lid0, splat(u32::MAX), t161, t157[j], t158[j]);
							t159[j] = vgetq_lane_u32::<0>(t162[0]);
						}
						t155 = core::mem::transmute::<[u32; 16], R<1>>(t159);
					} else {
						let t163 = iota(0u32);
						let t164: R<1> = R([vmulq_u32(t163[0], vdupq_n_u32(168))]);
						let t165: R<1> = R([vmulhiq_u32(t163[0], vdupq_n_u32(168))]);
						let t166 = cat_w(lo(t164), lo(t165));
						let t167 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t166;
						let t168 = cat_w(lo(t167), hi(t167));
						t155 = i4233f30ef9952b84(l, lid0, live, t168, x25, x24);
					}
					x26 = t155;
					let mut t169 = live;
					let mut t170 = Z1;
					loop {
						let t171 = splat(4294967295u32);
						let t172: R<1> = R([vcneq_u32(x26[0], t171[0])]);
						t169 = R([vandq_u32(vbicq_u32(t169[0], t170[0]), t172[0])]);
						if !any(&t169) { break; }
						let t173: R<1>;
						let t174 = bits(&t169);
						if t174.count_ones() <= 2 {
							let t175 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
							let t176 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
							let t177 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
							let mut t178 = [0u32; 16];
							let mut t179 = t174;
							while t179 != 0 {
								let j = t179.trailing_zeros() as usize;
								t179 &= t179 - 1;
								let t180: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
								let t181 = i80ed2983b35b6e2b(l, lid0, x1, t180, ((t175[16 + j] as u64) << 32 | t175[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t176[j], t177[j]);
								t178[j] = vgetq_lane_u32::<0>(t181[0]);
							}
							t173 = core::mem::transmute::<[u32; 16], R<1>>(t178);
						} else {
							let t182 = iota(0u32);
							let t183: R<1> = R([vmulq_u32(t182[0], vdupq_n_u32(168))]);
							let t184: R<1> = R([vmulhiq_u32(t182[0], vdupq_n_u32(168))]);
							let t185 = cat_w(lo(t183), lo(t184));
							let t186 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t185;
							let t187 = cat_w(lo(t186), hi(t186));
							t173 = i039ab9986397a9a1(l, lid0, t169, x1, t187, x15, x7, x8, x9, x26);
						}
						let t188: R<1> = R([vandq_u32(t169[0], t173[0])]);
						if any(&t188) {
							let t189 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x22 = R([vbslq_u32(t188[0], t189[0], x22[0])]);
							t170 = R([vorrq_u32(t170[0], t188[0])]);
						}
						let t190: R<1> = R([vbicq_u32(vandq_u32(t169[0], live[0]), t170[0])]);
						let t191: R<1>;
						let t192 = bits(&t190);
						if t192.count_ones() <= 2 {
							let t193 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
							let t194 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
							let t195 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
							let mut t196 = [0u32; 16];
							let mut t197 = t192;
							while t197 != 0 {
								let j = t197.trailing_zeros() as usize;
								t197 &= t197 - 1;
								let t198: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
								let t199 = i31efad080ea63b2f(l, lid0, splat(u32::MAX), t198, t193[j], t194[j], t195[j]);
								t196[j] = vgetq_lane_u32::<0>(t199[0]);
							}
							t191 = core::mem::transmute::<[u32; 16], R<1>>(t196);
						} else {
							let t200 = iota(0u32);
							let t201: R<1> = R([vmulq_u32(t200[0], vdupq_n_u32(168))]);
							let t202: R<1> = R([vmulhiq_u32(t200[0], vdupq_n_u32(168))]);
							let t203 = cat_w(lo(t201), lo(t202));
							let t204 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t203;
							let t205 = cat_w(lo(t204), hi(t204));
							t191 = iaa488a4acb8e10e9(l, lid0, t190, t205, x25, x24, x26);
						}
						x26 = t191;
					}
					let t206: R<1>;
					let t207 = bits(&live);
					if t207.count_ones() <= 2 {
						let t208 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let mut t209 = [0u32; 16];
						let mut t210 = t207;
						while t210 != 0 {
							let j = t210.trailing_zeros() as usize;
							t210 &= t210 - 1;
							let t211 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), x1, t208[j]);
							t209[j] = if t211 { u32::MAX } else { 0 };
						}
						t206 = core::mem::transmute::<[u32; 16], R<1>>(t209);
					} else {
						let t212 = splat64(x1 as usize as u64);
						t206 = i9b718872bf565273(l, lid0, live, t212, x9);
					}
					let t213: R<1> = R([vshrq_n_u32::<31>(x22[0])]);
					let t214: R<1> = R([vshrq_n_u32::<31>(t206[0])]);
					let t215: R<1> = R([vcneq_u32(t213[0], t214[0])]);
					let mut t216 = Z1;
					let t217: R<1> = R([vandq_u32(live[0], t215[0])]);
					let t218: R<1> = R([vbicq_u32(live[0], t215[0])]);
					{
						let t219 = splat(1u32);
						t216 = R([vbslq_u32(t217[0], t219[0], t216[0])]);
					}
					{
						t216 = R([vbslq_u32(t218[0], t32[0], t216[0])]);
					}
					x16 = t216;
				} else {
					let t220: R<1>;
					let t221 = bits(&live);
					if t221.count_ones() <= 2 {
						let t222 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
						let t223 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let mut t224 = [0u32; 16];
						let mut t225 = t221;
						while t225 != 0 {
							let j = t225.trailing_zeros() as usize;
							t225 &= t225 - 1;
							let t226: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t227 = ie3311545432d75b0(l, lid0, x1, t226, ((t222[16 + j] as u64) << 32 | t222[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t223[j]);
							t224[j] = vgetq_lane_u32::<0>(t227[0]);
						}
						t220 = core::mem::transmute::<[u32; 16], R<1>>(t224);
					} else {
						let t228 = iota(0u32);
						let t229: R<1> = R([vmulq_u32(t228[0], vdupq_n_u32(168))]);
						let t230: R<1> = R([vmulhiq_u32(t228[0], vdupq_n_u32(168))]);
						let t231 = cat_w(lo(t229), lo(t230));
						let t232 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t231;
						let t233 = cat_w(lo(t232), hi(t232));
						t220 = i576086d3134f1a1a(l, lid0, live, x1, t233, x15, x7, x8, x9);
					}
					let mut t234 = Z1;
					let t235: R<1> = R([vandq_u32(live[0], t220[0])]);
					let t236: R<1> = R([vbicq_u32(live[0], t220[0])]);
					{
						let t237 = splat(1u32);
						t234 = R([vbslq_u32(t235[0], t237[0], t234[0])]);
					}
					{
						t234 = R([vbslq_u32(t236[0], t32[0], t234[0])]);
					}
					x16 = t234;
				}
				let t238 = splat(1u32);
				let t239: R<1> = R([vceqq_u32(x16[0], t238[0])]);
				let t240 = ne64(x11, splat64(0u64));
				let t241: R<1> = R([vandq_u32(t239[0], t240[0])]);
				let t242: R<1> = R([vandq_u32(live[0], t241[0])]);
				{
					let t243 = bits(&t242);
					if t243.count_ones() <= 2 {
						let t244 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
						let t245 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
						let mut t246 = t243;
						while t246 != 0 {
							let j = t246.trailing_zeros() as usize;
							t246 &= t246 - 1;
							i98747490a51aa722(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t244[16 + j] as u64) << 32 | t244[j] as u64) as usize as *const u8, t245[j], 1i32, 4294967295u32, 0u32);
						}
					} else {
						let t247 = splat64(x7 as usize as u64);
						let t248 = iota(x8);
						let t249 = splat(1i32 as u32);
						let t250 = splat(4294967295u32);
						i530c0a62a65041a1(l, lid0, t242, t247, t248, x11, x12, t249, t250, t32);
					}
				}
				res = R([vbslq_u32(live[0], x16[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `sk_page_add`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9a973df47c4d60b2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: u64) -> R<1> {
	let mut x3 = Z1;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = ifc23fee657993e91(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = ix_on(live, x3);
		let t5 = x0.wrapping_add(2384usize) as *const u32;
		let mut t6 = Z1;
		let t7 = words1(t4);
		t6 = ldj_u32(|j| t5.add(t7[j] as usize) as *const u8);
		x4 = cat_w(lo(t6), Z1);
		let t8 = eq64(x4, splat64(0u64));
		let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
		{
			let t10 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
			if any(&t9) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(1u64)); }
		}
		let t11 = splat64(2u64) * x4;
		let t12 = t11 * splat64(x2);
		let t13 = t12 + splat64(x2.wrapping_mul(x2));
		let t14 = splat64((x0.wrapping_add(40usize) as *const u64).read_unaligned()) + t13;
		let t15 = core::mem::transmute::<R<2>, [u32; 32]>(t14);
		let t16 = bits(&live);
		if t16 != 0 { let j = 31 - t16.leading_zeros() as usize; (x0.wrapping_add(40usize) as *mut u64).write_unaligned((t15[16 + j] as u64) << 32 | t15[j] as u64); }
		let t17 = ix_on(live, x3);
		let t18 = x0.wrapping_add(2384usize) as *const u32;
		let mut t19 = Z1;
		let t20 = words1(t17);
		t19 = ldj_u32(|j| t18.add(t20[j] as usize) as *const u8);
		let t21 = splat(x2 as u32);
		let t22: R<1> = R([vaddq_u32(t19[0], t21[0])]);
		let t23 = words1(x3);
		stj_u32(live, t22, |j| (x0.wrapping_add(2384usize) as *mut u32).add(t23[j] as usize) as *mut u8);
		let t24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t24[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `docs_of_docs_of_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9a9e9f2b2c80da33(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `rr_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9aa1d53949db50ef(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(32u64);
	x3 = id22ba007aeb83b19(l, lid0, live, t1, t2, x2);
	let t3 = x0 + splat64(8u64);
	let t4 = lda_u64(t3, live);
	let t5 = x0 + splat64(32u64);
	let t6 = id22ba007aeb83b19(l, lid0, live, t4, t5, x1);
	let t7: R<1> = R([vcltq_u32(x3[0], t6[0])]);
	let mut t8 = Z1;
	let t9: R<1> = R([vandq_u32(live[0], t7[0])]);
	let t10: R<1> = R([vbicq_u32(live[0], t7[0])]);
	{
		t8 = R([vbslq_u32(t9[0], x3[0], t8[0])]);
	}
	{
		let t11 = splat(4294967295u32);
		t8 = R([vbslq_u32(t10[0], t11[0], t8[0])]);
	}
	res = t8;
	return res;
}

/// `enc_end_field`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9aadf7d144cc37b5(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32, x2: u32) -> u32 {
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

/// `clif_f16_end_stated`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9aba771f305f991e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i4c39b7ff97783366(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = ifd7e6fb1a0319aa7(l, lid0, live, x0, &mut (*x1), x2);
	res = R([vaddq_u32(t0[0], t1[0])]);
	return res;
}

/// `probe_below`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b0579a3244d8e7c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(184u64);
	sta_u32(t0, live, x1);
	let t1 = x0 + splat64(192u64);
	sta_u64(t1, live, x2);
}

/// `span_at`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b1c3f4b861184ea(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(!x2.wrapping_sub(1u32));
	let t1: R<1> = R([vandq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([x1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5 = sx64(t4);
	let t6 = t5 * splat64((x2 as i64) as u64);
	let t7: R<1> = R([t1[0]]);
	let t8 = cat_w(t7, Z1) + t6;
	res = R([t8[0]]);
	return res;
}

/// `cand_id`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b27e162632a790b(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, mut x2: R<1>) -> R<1> {
    let a0: bool = (x1.wrapping_add(20usize) as *const bool).read_unaligned();
    let a1: u32 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a4: u32 = (x1 as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if a0 {
		res = x2;
		return res;
	}
	let t0 = splat(a1.wrapping_sub(a2));
	let t1: R<1> = R([vcltq_u32(x2[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(a2);
		let t4: R<1> = R([vaddq_u32(t3[0], x2[0])]);
		res = R([vbslq_u32(t2[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t5 = splat(a1.wrapping_sub(a2));
		x2 = R([vsubq_u32(x2[0], t5[0])]);
		x3 = a3;
		let mut t6 = live;
		loop {
			let mut t7: bool = x3 != a4;
			if t7 {
				t7 = x3 != 4294967295u32;
			}
			let t8 = splat(if t7 { u32::MAX } else { 0 });
			t6 = R([vandq_u32(t6[0], t8[0])]);
			if !any(&t6) { break; }
			let t9 = iccf92246b536d40a(l, lid0, t6, arg0, x3);
			let t10: R<1>;
			let t11 = bits(&t6);
			if t11.count_ones() <= 2 {
				let mut t12 = [0u32; 16];
				let mut t13 = t11;
				while t13 != 0 {
					let j = t13.trailing_zeros() as usize;
					t13 &= t13 - 1;
					let t14 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t9.as_ptr());
					t12[j] = t14;
				}
				t10 = core::mem::transmute::<[u32; 16], R<1>>(t12);
			} else {
				let t15 = ib1c631c7e82f2595(l, lid0, t6, t9.as_ptr());
				t10 = splat(t15);
			}
			x5 = t10;
			let t16: R<1> = R([vcltq_u32(x2[0], x5[0])]);
			let t17: R<1> = R([vandq_u32(t6[0], t16[0])]);
			if any(&t17) {
				let t18 = splat64(arg0 as usize as u64);
				x6 = iea5e9903751abb2e(l, lid0, t17, t18, t9.as_ptr(), x2);
				let t19 = splat(a2);
				let t20: R<1> = R([vcltq_u32(x6[0], t19[0])]);
				let mut t21 = Z1;
				let t22: R<1> = R([vandq_u32(t17[0], t20[0])]);
				let t23: R<1> = R([vbicq_u32(t17[0], t20[0])]);
				{
					t21 = R([vbslq_u32(t22[0], x6[0], t21[0])]);
				}
				{
					let t24 = splat(4294967295u32);
					t21 = R([vbslq_u32(t23[0], t24[0], t21[0])]);
				}
				res = R([vbslq_u32(t17[0], t21[0], res[0])]);
				live = R([vbicq_u32(live[0], t17[0])]);
			}
			let t25: R<1> = R([vandq_u32(t6[0], live[0])]);
			if any(&t25) {
				x2 = R([vsubq_u32(x2[0], x5[0])]);
				x3 = (t9.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned();
			}
			let t26: R<1> = R([vandq_u32(t6[0], live[0])]);
			t6 = R([vandq_u32(t6[0], live[0])]);
		}
		if any(&live) {
			let t27 = splat(4294967295u32);
			res = R([vbslq_u32(live[0], t27[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `state_serves`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b383bed230ac782(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: u64, x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	if ((x3) == (0u32)) {
		res = 0i32 != 0;
		return res;
	}
	x4 = x1;
	't0: loop {
		if !(x4 != 4294967295u32) { break; }
		let t1 = iccf92246b536d40a(l, lid0, live, arg0, x4);
		let t2 = ib057a6b042aa3e15(l, lid0, live, t1.as_ptr(), x2, x3);
		if !(t2) {
			res = 0i32 != 0;
			return res;
		}
		x4 = (t1.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned();
	}
	res = 1i32 != 0;
	return res;
}

/// `st_neg`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b718872bf565273(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(12u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5: R<1> = R([vshlq_u32(t4[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	let t6 = splat(1u32);
	let t7: R<1> = R([vandq_u32(t5[0], t6[0])]);
	let t8 = Z1;
	res = R([vcneq_u32(t7[0], t8[0])]);
	return res;
}

/// `enc_raw`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ba738eded492048(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b as *const u8, t1, 32);
	let t3 = Z1;
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		let t6 = ix_on(t5, t0);
		let t7 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t6, 32);
		let t8: R<1> = R([vaddq_u32(t7[0], x2[0])]);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t9, 32);
		let t11 = i41fc74cc41f83f38(l, lid0, t5, x0b, x0i, t8, t10);
		res = R(core::array::from_fn(|r| vbslq_u32(t5[0], t11[r], res[r])));
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t12 = ix_on(live, t0);
		let t13 = ld_u32(x1b as *const u8, t12, 32);
		let t14 = splat(1u32);
		let t15: R<1> = R([vceqq_u32(t13[0], t14[0])]);
		let t16: R<1> = R([vandq_u32(live[0], t15[0])]);
		if any(&t16) {
			let t17 = ix_on(t16, t0);
			let t18 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t17, 32);
			let t19: R<1>;
			let t20 = bits(&t16);
			if t20.count_ones() <= 2 {
				let t21 = core::mem::transmute::<R<1>, [u32; 16]>(t18);
				let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t23 = [0u32; 16];
				let mut t24 = t20;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i5214bf92d9ec2f69(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(192)), t21[j], t22[j]);
					t23[j] = t25;
				}
				t19 = core::mem::transmute::<[u32; 16], R<1>>(t23);
			} else {
				t19 = ib435e201e5ea1725(l, lid0, t16, x0b, x0i, t18, x2);
			}
			let t26 = iota(x0i);
			let t27 = ix_on(t16, t26);
			let t28 = ld_u64(x0b.wrapping_add(32u64 as usize).wrapping_add(16u64 as usize) as *const u8, t27, 192);
			let t29 = ix_on(t16, t0);
			let t30 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t29, 32);
			let t31: R<1>;
			let t32 = bits(&t16);
			if t32.count_ones() <= 2 {
				let t33 = core::mem::transmute::<R<2>, [u32; 32]>(t28);
				let t34 = core::mem::transmute::<R<1>, [u32; 16]>(t30);
				let mut t35 = [0u32; 16];
				let mut t36 = t32;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = i45ced1c6e7bab206(l, lid0, splat(u32::MAX), ((t33[16 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8, t34[j]);
					t35[j] = t37;
				}
				t31 = core::mem::transmute::<[u32; 16], R<1>>(t35);
			} else {
				t31 = icc902e6f7f316a22(l, lid0, t16, t28, t30);
			}
			let t38 = i41fc74cc41f83f38(l, lid0, t16, x0b, x0i, t19, t31);
			res = R(core::array::from_fn(|r| vbslq_u32(t16[0], t38[r], res[r])));
			live = R([vbicq_u32(live[0], t16[0])]);
		}
		if any(&live) {
			let t39 = ix_on(live, t0);
			let t40 = ld_u32(x1b as *const u8, t39, 32);
			let t41 = splat(2u32);
			let t42: R<1> = R([vceqq_u32(t40[0], t41[0])]);
			let t43: R<1> = R([vandq_u32(live[0], t42[0])]);
			if any(&t43) {
				let t44 = ix_on(t43, t0);
				let t45 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t44, 32);
				let t46: R<1>;
				let t47 = bits(&t43);
				if t47.count_ones() <= 2 {
					let t48 = core::mem::transmute::<R<1>, [u32; 16]>(t45);
					let t49 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t50 = [0u32; 16];
					let mut t51 = t47;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52 = i5214bf92d9ec2f69(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(192)), t48[j], t49[j]);
						t50[j] = t52;
					}
					t46 = core::mem::transmute::<[u32; 16], R<1>>(t50);
				} else {
					t46 = ib435e201e5ea1725(l, lid0, t43, x0b, x0i, t45, x2);
				}
				let t53 = cat_w(lo(t46), Z1);
				res = R(core::array::from_fn(|r| vbslq_u32(t43[0], t53[r], res[r])));
				live = R([vbicq_u32(live[0], t43[0])]);
			}
			if any(&live) {
				let t54 = ix_on(live, t0);
				let t55 = ld_u32(x1b as *const u8, t54, 32);
				let t56 = splat(3u32);
				let t57: R<1> = R([vceqq_u32(t55[0], t56[0])]);
				let t58: R<1> = R([vandq_u32(live[0], t57[0])]);
				if any(&t58) {
					let t59 = iota(x0i);
					let t60 = ix_on(t58, t59);
					let t61 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t60, 192);
					let t62 = ix_on(t58, t59);
					let t63 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(56u64 as usize) as *const u8, t62, 192);
					let t64 = ix_on(t58, t0);
					let t65 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t64, 32);
					let t66 = ix_on(t58, t59);
					let t67 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(64u64 as usize) as *const u8, t66, 192);
					let t68: R<1> = R([vmulq_u32(t65[0], t67[0])]);
					let t69: R<1> = R([vaddq_u32(t68[0], x2[0])]);
					let t70 = splat(8u32);
					let t71: R<1> = R([vmulq_u32(t70[0], t69[0])]);
					let t72: R<1> = R([vaddq_u32(t63[0], t71[0])]);
					let t73: R<1> = R([t72[0]]);
					let t74 = t61 + cat_w(t73, Z1);
					let t75 = lda_u64(t74, t58);
					res = R(core::array::from_fn(|r| vbslq_u32(t58[0], t75[r], res[r])));
					live = R([vbicq_u32(live[0], t58[0])]);
				}
				if any(&live) {
					let t76 = iota(x0i);
					let t77 = ix_on(live, t76);
					let t78 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t77, 192);
					let t79 = ix_on(live, t76);
					let t80 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(52u64 as usize) as *const u8, t79, 192);
					let t81 = ix_on(live, t0);
					let t82 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t81, 32);
					let t83 = ix_on(live, t76);
					let t84 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(64u64 as usize) as *const u8, t83, 192);
					let t85: R<1> = R([vaddq_u32(t84[0], t14[0])]);
					let t86: R<1> = R([vmulq_u32(t82[0], t85[0])]);
					let t87: R<1> = R([vaddq_u32(t86[0], x2[0])]);
					let t88 = splat(4u32);
					let t89: R<1> = R([vmulq_u32(t88[0], t87[0])]);
					let t90: R<1> = R([vaddq_u32(t80[0], t89[0])]);
					let t91: R<1> = R([t90[0]]);
					let t92 = t78 + cat_w(t91, Z1);
					let t93 = lda_u32(t92, live);
					let t94 = cat_w(lo(t93), Z1);
					res = R(core::array::from_fn(|r| vbslq_u32(live[0], t94[r], res[r])));
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `rec_b`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9be79de6207788fc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(92usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_add(2u32.wrapping_mul(x1).wrapping_add(x2).wrapping_mul(a1).wrapping_add(x3).wrapping_mul(64u32));
	return res;
}

/// `consolidate_encplan_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9c069435982ebc58(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i25387e31e9d877d6(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i69f60da5feb217b2(l, lid0, live, t12, (t11.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = ibb398414e703c345(l, lid0, live, t13.as_ptr());
		let t16 = ice8caa1ae42aa2e5(l, lid0, live, t14, t11.as_ptr(), t15);
		let t17 = id7694b18c1ef7a03(l, lid0, live, t11.as_ptr(), t13.as_ptr(), x13, t16.as_ptr());
		i08a9be1e85633c93(l, lid0, live, t17.as_ptr(), x13, arg5);
	}
}

/// `delta_guard_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9c7f79f08c233e85(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, arg2: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
    let a4: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
    let a5: u32 = (x1.wrapping_add(32usize) as *const u32).read_unaligned();
    let a6: u32 = (x1.wrapping_add(36usize) as *const u32).read_unaligned();
    let a7: u32 = (x1.wrapping_add(40usize) as *const u32).read_unaligned();
    let a8: u32 = (x1.wrapping_add(44usize) as *const u32).read_unaligned();
    let a9: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a10: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a11: u32 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x5 = [0u8; 32];
	let mut x6: bool = false;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x8 = Z1;
	let mut x4 = Z2;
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
			let t4: R<2>;
			let t5 = bits(&live);
			let mut t6 = [0u32; 32];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, a0);
				let t9: u64 = t8 as usize as u64;
				t6[j] = t9 as u32;
				t6[16 + j] = (t9 >> 32) as u32;
			}
			t4 = core::mem::transmute::<[u32; 32], R<2>>(t6);
			x4 = t4;
			let t10 = addrs_w(x4, live);
			if any(&live) { core::ptr::write_bytes((x5.as_mut_ptr() as *const u8) as *mut u8, 0, 32); }
			((x5.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(a1);
			((x5.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(a2);
			((x5.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(a3);
			((x5.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(a4);
			((x5.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u32).write_unaligned(a5);
			((x5.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u32).write_unaligned(a6);
			((x5.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u32).write_unaligned(a7);
			((x5.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u32).write_unaligned(a8);
			x6 = 1i32 != 0;
			x7 = 0u32;
			loop {
				let mut t11: bool = x7 < a9;
				if t11 {
					t11 = x7 < 8u32;
				}
				if !t11 { break; }
				let t12 = x4 + splat64(320u64);
				let t13: [usize; 16] = core::array::from_fn(|j| t10[j].wrapping_add(320u64 as u64 as usize));
				let t14 = t12 + splat64(4u32.wrapping_mul(((x5.as_mut_ptr() as *const u8).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64);
				let t15: [usize; 16] = core::array::from_fn(|j| t13[j].wrapping_add((4u32.wrapping_mul(((x5.as_mut_ptr() as *const u8).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64) as u64 as usize));
				let t16 = ldj_u32(|j| (t15[j] as *const u8) as *const u8);
				x8 = R([vcneq_u32(t16[0], t1[0])]);
				let t17: R<1> = R([vshrq_n_u32::<31>(x8[0])]);
				let t18 = splat(if (a10.wrapping_shr(x7 as u32) & 1u32) != 0u32 { 1 } else { 0 });
				let t19: R<1> = R([vceqq_u32(t17[0], t18[0])]);
				let t20: R<1> = R([vandq_u32(t19[0], live[0])]);
				if any(&t20) {
					x6 = 0i32 != 0;
				}
				let t21 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			if x6 {
				return;
			}
			x9 = 0u32;
			loop {
				if !(x9 < a11) { break; }
				x10 = 0u32;
				loop {
					if !(x10 < 32u32) { break; }
					(arg2.wrapping_add((x9.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)).wrapping_add(32u32).wrapping_add(x10) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
					let t22 = x10;
					x10 = x10.wrapping_add(1u32);
				}
				let t23 = x9;
				x9 = x9.wrapping_add(1u32);
			}
		}
	}
}

/// `ch_insert_patterns`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ccfd16e899a4b29(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: bool = false;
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
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(484usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add(480usize) as *const u32).read_unaligned();
	x4 = (x0.wrapping_add(488usize) as *const u32).read_unaligned();
	x5 = 0u32;
	x6 = 0u32;
	't0: loop {
		if !(x6 < x1) { break; }
		't1: {
			x7 = 1200u32.wrapping_add(16u32.wrapping_mul(x6));
			x8 = (x0.wrapping_add((x7 as u64) as usize) as *const u32).read_unaligned();
			x9 = (x0.wrapping_add((x7.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			if (((x0.wrapping_add((((x7).wrapping_add(12u32)) as u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
				break 't1;
			}
			x10 = iaf72914f51c62db3(l, lid0, live, x0, x1, x4, x6);
			x11 = 0u32;
			't2: loop {
				if !(x11 < x9) { break; }
				't3: {
					x12 = (x0.wrapping_add((x4.wrapping_add(4u32.wrapping_mul(x8.wrapping_add(x11))) as u64) as usize) as *const u32).read_unaligned();
					x13 = (x0.wrapping_add((x12.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
					x14 = x12.wrapping_add(48u32);
					let mut t4: bool = x10;
					if t4 {
						let t5 = i68a0a3359dc84a1c(l, lid0, live, x0, x12);
						t4 = t5 == 3u32;
					}
					if t4 {
						break 't3;
					}
					x15 = 0u32;
					loop {
						if !(x15 < x13) { break; }
						x16 = (x0.wrapping_add((x14 as u64) as usize) as *const u32).read_unaligned();
						x17 = (x0.wrapping_add((x14.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
						x18 = (x0.wrapping_add((x14.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
						x19 = (x0.wrapping_add((x14.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
						x20 = (x0.wrapping_add((x14.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned();
						let mut t6: bool = x16 != 5u32;
						if t6 {
							t6 = x16 != 7u32;
						}
						let mut t7: bool = t6;
						if t7 {
							t7 = (x19 & 255u32) == 255u32;
						}
						let mut t8: bool = t7;
						if t8 {
							t8 = x20 != 0u32;
						}
						let mut t9: bool = t8;
						if t9 {
							t9 = i764692aa7deb6730(l, lid0, live, x0, x2, x3, x17, x18 | x20.wrapping_shl(16u32 as u32));
						}
						if t9 {
							let t10 = x5;
							x5 = x5.wrapping_add(1u32);
						}
						x21 = 0u32;
						x22 = 0u32;
						loop {
							if !(x22 < x18) { break; }
							x23 = (x0.wrapping_add((x14.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x22)))) as u64) as usize) as *const u32).read_unaligned();
							let mut t11: bool = x23 == 1u32;
							if !t11 {
								t11 = x23 == 4u32;
							}
							let mut t12: bool = t11;
							if !t12 {
								t12 = x23 == 5u32;
							}
							if t12 {
								x21 = x21 | 1u32.wrapping_shl(x22 as u32);
							}
							let t13 = x22;
							x22 = x22.wrapping_add(1u32);
						}
						let mut t14: bool = x16 == 1u32;
						if t14 {
							t14 = (x19.wrapping_shr(16u32 as u32) & 1u32) != 0u32;
						}
						let mut t15: bool = t14;
						if t15 {
							t15 = (x19 & 255u32) == 255u32;
						}
						let mut t16: bool = t15;
						if t16 {
							t16 = x21 != 0u32;
						}
						let mut t17: bool = t16;
						if t17 {
							t17 = i764692aa7deb6730(l, lid0, live, x0, x2, x3, x17, x18 | x21.wrapping_shl(16u32 as u32));
						}
						if t17 {
							let t18 = x5;
							x5 = x5.wrapping_add(1u32);
						}
						x14 = x14.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x18))));
						let t19 = x15;
						x15 = x15.wrapping_add(1u32);
					}
				}
				let t20 = x11;
				x11 = x11.wrapping_add(1u32);
			}
		}
		let t21 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `phase_pstarts`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9cdeaafaa7465984(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2);
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vbicq_u32(live[0], t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5 = i3dd03e4afb4a63c0(l, lid0, t3, x0b, x0i, x1b, x1i, t0);
		let t6 = iota(x2.wrapping_sub(1u32));
		let t7 = i3dd03e4afb4a63c0(l, lid0, t3, x0b, x0i, x1b, x1i, t6);
		let t8 = ne64(t5, t7);
		t4 = R([vbslq_u32(t3[0], t8[0], t4[0])]);
	}
	let mut t9 = Z1;
	let t10: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t11: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t12 = splat(1u32);
		t9 = R([vbslq_u32(t10[0], t12[0], t9[0])]);
	}
	{
		t9 = R([vbslq_u32(t11[0], t1[0], t9[0])]);
	}
	let t13 = iota(x1i);
	let t14 = ix_on(live, t13);
	let t15 = ld_u64(x1b as *const u8, t14, 64);
	let t16 = ix_on(live, t13);
	let t17 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t16, 64);
	let t18: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t19: R<1> = R([vaddq_u32(t17[0], t18[0])]);
	let t20: R<1> = R([t19[0]]);
	let t21 = t15 + cat_w(t20, Z1);
	sta_u32(t21, live, t9);
}

/// `k0_doc`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9cfba28390378804(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>) -> [[u8; 168]; 16] {
	let mut live = k;
	let mut res: [[u8; 168]; 16] = [[0u8; 168]; 16];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x3[0])]);
	let t2 = splat(1u32);
	let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmulq_u32(t0[0], t3[0])]);
	let t5 = splat(352u32);
	let t6: R<1> = R([vaddq_u32(t5[0], t4[0])]);
	let t7 = ix_on(live, t6);
	let t8 = ld_u64(x1 as *const u8, t7, 1);
	let t9: R<1> = R([t8[0]]);
	let t10 = splat64(arg0 as usize as u64);
	let t11 = i24e21c856eda1733(l, lid0, live, t10, t9);
	let t12: R<1> = R([vmulq_u32(t0[0], x3[0])]);
	let t13 = splat(4u32);
	let t14: R<1> = R([vaddq_u32(t12[0], t13[0])]);
	let t15: R<1> = R([vmulq_u32(t0[0], t14[0])]);
	let t16: R<1> = R([vaddq_u32(t5[0], t15[0])]);
	let t17 = ix_on(live, t16);
	let t18 = ld_u64(x1 as *const u8, t17, 1);
	let t19: R<1> = R([vmulq_u32(t0[0], x3[0])]);
	let t20 = splat(2u32);
	let t21: R<1> = R([vaddq_u32(t19[0], t20[0])]);
	let t22: R<1> = R([vmulq_u32(t0[0], t21[0])]);
	let t23: R<1> = R([vaddq_u32(t5[0], t22[0])]);
	let t24 = ix_on(live, t23);
	let t25 = ld_u64(x1 as *const u8, t24, 1);
	let t26: R<1> = R([t25[0]]);
	let t27 = splat64(arg0 as usize as u64);
	let t28 = i24e21c856eda1733(l, lid0, live, t27, t26);
	let t29: R<1> = R([vmulq_u32(t0[0], x3[0])]);
	let t30 = splat(6u32);
	let t31: R<1> = R([vaddq_u32(t29[0], t30[0])]);
	let t32: R<1> = R([vmulq_u32(t0[0], t31[0])]);
	let t33: R<1> = R([vaddq_u32(t5[0], t32[0])]);
	let t34 = ix_on(live, t33);
	let t35 = ld_u64(x1 as *const u8, t34, 1);
	let t36: R<1> = R([vmulq_u32(t0[0], x3[0])]);
	let t37 = splat(7u32);
	let t38: R<1> = R([vaddq_u32(t36[0], t37[0])]);
	let t39: R<1> = R([vmulq_u32(t0[0], t38[0])]);
	let t40: R<1> = R([vaddq_u32(t5[0], t39[0])]);
	let t41 = ix_on(live, t40);
	let t42 = ld_u64(x1 as *const u8, t41, 1);
	let t43: R<1> = R([vmulq_u32(t0[0], x3[0])]);
	let t44 = splat(3u32);
	let t45: R<1> = R([vaddq_u32(t43[0], t44[0])]);
	let t46: R<1> = R([vmulq_u32(t0[0], t45[0])]);
	let t47: R<1> = R([vaddq_u32(t5[0], t46[0])]);
	let t48 = ix_on(live, t47);
	let t49 = ld_u64(x1 as *const u8, t48, 1);
	let t50: R<1> = R([t49[0]]);
	let t51 = splat64(arg0 as usize as u64);
	let t52 = i24e21c856eda1733(l, lid0, live, t51, t50);
	let t53 = iaaf06ca677bdc6b1(l, lid0, live, t11, t18, t28, t35, t42, t52, x2);
	for j in 0..16 { { res[j] = (((t53.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `is_delta`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d717b69ec7f538a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(328usize) as *const u32).read_unaligned() == 810440018u32;
	return res;
}

/// `state_owner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d7d5c5c7e3eed44(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4_44: u32 = 0;
	let mut x4_48: u32 = 0;
	let mut x4_52: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = x1;
	't0: loop {
		if !(x3 != 4294967295u32) { break; }
		let t1 = iccf92246b536d40a(l, lid0, live, x0, x3);
		x4_44 = (t1.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
		x4_48 = (t1.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
		x4_52 = (t1.as_ptr().wrapping_add(52) as *const u32).read_unaligned();
		if ((x2) >= (x4_44)) {
			let t2: u32;
			if ((x2) < (x4_48)) {
				t2 = x3;
			} else {
				t2 = 4294967295u32;
			}
			res = t2;
			return res;
		}
		x3 = x4_52;
	}
	res = 4294967295u32;
	return res;
}

/// `src_place_pass`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e080d0ad6fe812d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32, x3: R<2>, x4: R<1>, x5: R<1>, x6: R<1>, x7: u32) {
	let [mut x8, mut x9] = [Z1; 2];
	let mut live = k;
	if !any(&live) { return; }
	x8 = i869658fcd4733343(l, lid0, live, x1, x2, x4, x5);
	x9 = ib1f0ea6a60d20ef6(l, lid0, live, x1, x2, x4, x5);
	let t0: R<1> = R([vmlaq_u32(vdupq_n_u32(x7.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t1: R<1> = R([vaddq_u32(x8[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x3 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5 = x1 + splat64(x2 as u64);
	let t6 = lda_u32(t5, live);
	let t7 = ie7d27adc46644449(l, lid0, live, x0b, x0i, x3, x8, x6, t6, x7);
	let t8 = splat(4u32);
	let t9: R<1> = R([vmulq_u32(t8[0], t7[0])]);
	let t10: R<1> = R([vaddq_u32(x9[0], t9[0])]);
	let t11: R<1> = R([t10[0]]);
	let t12 = x3 + cat_w(t11, Z1);
	sta_u32(t12, live, t4);
}

/// `one_chunk`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e8c38cba9212e07(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 0u32;
	loop {
		let t0: u32;
		if ((x0) > (1u32)) {
			t0 = x0;
		} else {
			t0 = 1u32;
		}
		if !(1u32.wrapping_shl(x1 as u32) < t0) { break; }
		let t1 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	let t2: u32;
	if (((x1).wrapping_add(2u32)) > (4u32)) {
		t2 = x1.wrapping_add(2u32);
	} else {
		t2 = 4u32;
	}
	res = t2;
	return res;
}

/// `packed_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9eed04bc3e56aedf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: i64 = 0;
	let mut x5: i64 = 0;
	let mut x6: u32 = 0;
	let mut x7: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x3 = ic9c37b461257cb30(l, lid0, live, x0, x2);
	if (((x3.wrapping_add(4usize) as *const u32).read_unaligned()) == (0u32)) {
		res = iba4b1aab4d86ce52(l, lid0, live, x3, x1);
		return res;
	}
	let t0 = ic9c37b461257cb30(l, lid0, live, x0, 0u32);
	x4 = iba4b1aab4d86ce52(l, lid0, live, t0, x1);
	x5 = i69b7e33750a67faf(l, lid0, live, x3.wrapping_add(8usize), x1);
	x6 = (x3.wrapping_add(0usize) as *const u32).read_unaligned();
	if ((x6) == (0u32)) {
		res = x5.wrapping_add(x4);
		return res;
	}
	let t1 = i69b7e33750a67faf(l, lid0, live, x3.wrapping_add(72usize), x1);
	x7 = t1.wrapping_add(x4 & 1i64.wrapping_shl((x6 as i64) as u32).wrapping_sub(1i64));
	res = ((x5.wrapping_add(x4.wrapping_shr((x6 as i64) as u32)) as u64).wrapping_shl((x6 as u64) as u32) | (x7 as u64)) as i64;
	return res;
}

/// `sk_sign`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ef947b75eb11bf3(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	let t0: i32;
	if ((((x0) & (1u64))) == (0u64)) {
		t0 = 1i32;
	} else {
		t0 = -1i32;
	}
	res = t0;
	return res;
}

/// `semi_row`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f1277309803899a(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, arg2: *const u8, x2: bool, x3: R<1>, x4: &mut R<1>) -> R<1> {
	let mut x7: bool = false;
	let mut x5_0: u32 = 0;
	let mut x6_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x6_4: u32 = 0;
	let [mut x8, mut x9, mut x11, mut x12] = [Z1; 4];
	let mut x10 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iba981afb3b278e7a(l, lid0, live, arg2);
	x5_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x5_4 = (t0.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	let t1 = i4ecaf2ebb6448d25(l, lid0, live, arg2);
	x6_0 = (t1.as_ptr() as *const u32).read_unaligned();
	x6_4 = (t1.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	x7 = (arg2.wrapping_add(48usize) as *const u32).read_unaligned() != 0u32;
	let t2 = splat64(arg0 as usize as u64);
	let t3 = splat(x5_0);
	x8 = i86a88a7025391838(l, lid0, live, t2, t3, x3);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat(x5_4);
	x9 = i86a88a7025391838(l, lid0, live, t4, t5, x3);
	let t6: R<1> = R([vmvnq_u32(x9[0])]);
	let t7: R<1> = R([vandq_u32(x8[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	if any(&t8) {
		let t9 = splat(x5_0);
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t8[0], t9[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
		let mut t10 = splat(if !x2 { u32::MAX } else { 0 });
		if !(!(x2)) {
			let t11 = splat64(arg0 as usize as u64);
			let t12 = splat(x5_0);
			let t13 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
			let t14 = i694e1522b53c85dd(l, lid0, t8, t11, t12, x3, t13);
			let t15 = i2d4feccf90703bee(l, lid0, t8, arg0, x6_0, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), t14);
			let t16: R<1> = R([vshrq_n_u32::<31>(t15[0])]);
			let t17 = splat((x7 as i32) as u32);
			t10 = R([vcneq_u32(t16[0], t17[0])]);
		}
		let mut t18 = Z1;
		let t19: R<1> = R([vandq_u32(t8[0], t10[0])]);
		let t20: R<1> = R([vbicq_u32(t8[0], t10[0])]);
		{
			let t21 = splat((-1i32) as u32);
			t18 = R([vbslq_u32(t19[0], t21[0], t18[0])]);
		}
		{
			let t22 = splat(0i32 as u32);
			t18 = R([vbslq_u32(t20[0], t22[0], t18[0])]);
		}
		res = R([vbslq_u32(t8[0], t18[0], res[0])]);
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t23: R<1> = R([vmvnq_u32(x8[0])]);
		let t24: R<1> = R([vandq_u32(x9[0], t23[0])]);
		let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
		if any(&t25) {
			let t26 = splat(x5_4);
			(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t25[0], t26[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
			let mut t27 = splat(if !x2 { u32::MAX } else { 0 });
			if !(!(x2)) {
				let t28 = splat64(arg0 as usize as u64);
				let t29 = splat(x5_4);
				let t30 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
				let t31 = i694e1522b53c85dd(l, lid0, t25, t28, t29, x3, t30);
				let t32 = i2d4feccf90703bee(l, lid0, t25, arg0, x6_4, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), t31);
				let t33: R<1> = R([vshrq_n_u32::<31>(t32[0])]);
				let t34 = splat((x7 as i32) as u32);
				t27 = R([vcneq_u32(t33[0], t34[0])]);
			}
			let mut t35 = Z1;
			let t36: R<1> = R([vandq_u32(t25[0], t27[0])]);
			let t37: R<1> = R([vbicq_u32(t25[0], t27[0])]);
			{
				let t38 = splat(1i32 as u32);
				t35 = R([vbslq_u32(t36[0], t38[0], t35[0])]);
			}
			{
				let t39 = splat(0i32 as u32);
				t35 = R([vbslq_u32(t37[0], t39[0], t35[0])]);
			}
			res = R([vbslq_u32(t25[0], t35[0], res[0])]);
			live = R([vbicq_u32(live[0], t25[0])]);
		}
		if any(&live) {
			let t40: R<1> = R([vmvnq_u32(x8[0])]);
			let t41 = splat(if !x2 { u32::MAX } else { 0 });
			let t42: R<1> = R([vorrq_u32(t40[0], t41[0])]);
			let t43: R<1> = R([vandq_u32(live[0], t42[0])]);
			{
				let t44 = splat(0i32 as u32);
				res = R([vbslq_u32(t43[0], t44[0], res[0])]);
				live = R([vbicq_u32(live[0], t43[0])]);
			}
			if any(&live) {
				let t45 = splat(x5_4);
				(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t45[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
				let t46 = splat64(arg0 as usize as u64);
				let t47 = splat(x5_4);
				let t48 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
				x10 = i694e1522b53c85dd(l, lid0, live, t46, t47, x3, t48);
				x11 = i2d4feccf90703bee(l, lid0, live, arg0, x6_0, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), x10);
				x12 = i2d4feccf90703bee(l, lid0, live, arg0, x6_4, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), x10);
				let t49: R<1> = R([vshrq_n_u32::<31>(x12[0])]);
				let t50: R<1> = R([vshrq_n_u32::<31>(x11[0])]);
				let t51: R<1> = R([vceqq_u32(t49[0], t50[0])]);
				let t52: R<1> = R([vandq_u32(live[0], t51[0])]);
				{
					let t53 = splat(0i32 as u32);
					res = R([vbslq_u32(t52[0], t53[0], res[0])]);
					live = R([vbicq_u32(live[0], t52[0])]);
				}
				if any(&live) {
					let t54: R<1> = R([vshrq_n_u32::<31>(x12[0])]);
					let t55 = splat((x7 as i32) as u32);
					let t56: R<1> = R([vcneq_u32(t54[0], t55[0])]);
					let mut t57 = Z1;
					let t58: R<1> = R([vandq_u32(live[0], t56[0])]);
					let t59: R<1> = R([vbicq_u32(live[0], t56[0])]);
					{
						let t60 = splat(1i32 as u32);
						t57 = R([vbslq_u32(t58[0], t60[0], t57[0])]);
					}
					{
						let t61 = splat((-1i32) as u32);
						t57 = R([vbslq_u32(t59[0], t61[0], t57[0])]);
					}
					res = R([vbslq_u32(live[0], t57[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `work_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f1df5d194b99a0f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [[u8; 64]; 16] {
	let mut x2_0: *const u8 = core::ptr::null();
	let [mut x3, mut x2_8, mut x2_12, mut x2_16, mut x2_20, mut x2_24, mut x2_28, mut x2_32, mut x2_36, mut x2_40, mut x2_44, mut x2_48, mut x2_52, mut x2_56, mut x2_60] = [Z1; 15];
	let mut live = k;
	let mut res: [[u8; 64]; 16] = [[0u8; 64]; 16];
	if !any(&live) { return res; }
	let t0 = i90a502af94061c4f(l, lid0, live, 560u32);
	x2_0 = x0.wrapping_add((t0 as u64) as usize);
	x2_8 = x1;
	let t1 = splat(64u32);
	let t2: R<1> = R([vaddq_u32(x1[0], t1[0])]);
	let t3 = splat(1u32);
	let t4: R<1> = R([vsubq_u32(t2[0], t3[0])]);
	x2_12 = R([vshlq_u32(t4[0], vdupq_n_s32(-6))]);
	x3 = t1;
	x2_16 = x3;
	let t5 = splat(4u32);
	let t6: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t7: R<1> = R([vaddq_u32(x3[0], t6[0])]);
	x3 = icf62698554079511(l, lid0, live, t7);
	x2_20 = x3;
	let t8: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t9: R<1> = R([vaddq_u32(x3[0], t8[0])]);
	x3 = icf62698554079511(l, lid0, live, t9);
	x2_24 = x3;
	let t10: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t11: R<1> = R([vaddq_u32(x3[0], t10[0])]);
	x3 = icf62698554079511(l, lid0, live, t11);
	x2_28 = x3;
	let t12: R<1> = R([vaddq_u32(x2_12[0], t3[0])]);
	let t13: R<1> = R([vmulq_u32(t5[0], t12[0])]);
	let t14: R<1> = R([vaddq_u32(x3[0], t13[0])]);
	x3 = icf62698554079511(l, lid0, live, t14);
	x2_32 = x3;
	let t15: R<1> = R([vaddq_u32(x2_12[0], t3[0])]);
	let t16: R<1> = R([vmulq_u32(t5[0], t15[0])]);
	let t17: R<1> = R([vaddq_u32(x3[0], t16[0])]);
	x3 = icf62698554079511(l, lid0, live, t17);
	x2_36 = x3;
	let t18: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t19: R<1> = R([vaddq_u32(x3[0], t18[0])]);
	x3 = icf62698554079511(l, lid0, live, t19);
	x2_40 = x3;
	let t20: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t21: R<1> = R([vaddq_u32(x3[0], t20[0])]);
	x3 = icf62698554079511(l, lid0, live, t21);
	x2_44 = x3;
	let t22: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t23: R<1> = R([vaddq_u32(x3[0], t22[0])]);
	x3 = icf62698554079511(l, lid0, live, t23);
	x2_48 = x3;
	let t24: R<1> = R([vaddq_u32(x1[0], t3[0])]);
	let t25: R<1> = R([vmulq_u32(t5[0], t24[0])]);
	let t26: R<1> = R([vaddq_u32(x3[0], t25[0])]);
	x3 = icf62698554079511(l, lid0, live, t26);
	x2_52 = x3;
	let t27: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t28: R<1> = R([vaddq_u32(x3[0], t27[0])]);
	x3 = icf62698554079511(l, lid0, live, t28);
	x2_56 = x3;
	let t29: R<1> = R([vaddq_u32(x1[0], t3[0])]);
	let t30: R<1> = R([vmulq_u32(t5[0], t29[0])]);
	let t31: R<1> = R([vaddq_u32(x3[0], t30[0])]);
	x3 = icf62698554079511(l, lid0, live, t31);
	x2_60 = x3;
	let mut t32 = [[0u8; 64]; 16];
	let t33 = core::mem::transmute::<R<1>, [u32; 16]>(x2_8);
	let t34 = core::mem::transmute::<R<1>, [u32; 16]>(x2_12);
	let t35 = core::mem::transmute::<R<1>, [u32; 16]>(x2_16);
	let t36 = core::mem::transmute::<R<1>, [u32; 16]>(x2_20);
	let t37 = core::mem::transmute::<R<1>, [u32; 16]>(x2_24);
	let t38 = core::mem::transmute::<R<1>, [u32; 16]>(x2_28);
	let t39 = core::mem::transmute::<R<1>, [u32; 16]>(x2_32);
	let t40 = core::mem::transmute::<R<1>, [u32; 16]>(x2_36);
	let t41 = core::mem::transmute::<R<1>, [u32; 16]>(x2_40);
	let t42 = core::mem::transmute::<R<1>, [u32; 16]>(x2_44);
	let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x2_48);
	let t44 = core::mem::transmute::<R<1>, [u32; 16]>(x2_52);
	let t45 = core::mem::transmute::<R<1>, [u32; 16]>(x2_56);
	let t46 = core::mem::transmute::<R<1>, [u32; 16]>(x2_60);
	for j in 0..16 { (t32[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x2_0); (t32[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t33[j]); (t32[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t34[j]); (t32[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t35[j]); (t32[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t36[j]); (t32[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t37[j]); (t32[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t38[j]); (t32[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t39[j]); (t32[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t40[j]); (t32[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t41[j]); (t32[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t42[j]); (t32[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t43[j]); (t32[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t44[j]); (t32[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t45[j]); (t32[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t46[j]); }
	for j in 0..16 { { res[j] = (((t32.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `ic_data`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f64ced9b7cb9384(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	let t0 = idbd574e8f70b9cd0(l, lid0, live, x0, 48u32, 8u32);
	res = x0.wrapping_add((t0 as u64) as usize);
	return res;
}

/// `fx_lo`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f7bdbe58f46332b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 88);
	let t3 = splat(8u32);
	let t4: R<1> = R([vmulq_u32(t3[0], x1[0])]);
	let t5 = splat(384u32);
	let t6: R<1> = R([vaddq_u32(t5[0], t4[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = t2 + cat_w(t7, Z1);
	res = lda_u32(t8, live);
	return res;
}

/// `text_ascii`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ff7f83863c5fd9d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = i5a8e63d4f8652547(l, lid0, live, x1.wrapping_add(x3), x2);
	x5 = x1;
	't0: loop {
		if !(x5 < x4) { break; }
		if (((((x0.wrapping_add(((x5) as u64) as usize) as *const u8).read_unaligned()) as u32)) >= (128u32)) {
			res = 4294967295u32;
			return res;
		}
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `seq_val`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia03328262e046c91(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i9ba738eded492048(l, lid0, live, x0b, x0i, x1b, x1i, x2);
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b as *const u8, t1, 32);
	let t3 = Z1;
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let mut t5 = Z2;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	if any(&t6) {
		let t8 = ix_on(t6, t0);
		let t9 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t8, 32);
		let t10 = ix_on(t6, t0);
		let t11 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t10, 32);
		let t12 = splat(3u32);
		let t13: R<1> = R([vcgeq_u32(t11[0], t12[0])]);
		let t14 = ibe1f146320daeb4e(l, lid0, t6, x0b, x0i, x1b, x1i, x2, t13);
		let t15: R<2>;
		let t16 = bits(&t6);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<1>, [u32; 16]>(t9);
			let t18 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
			let t19 = core::mem::transmute::<R<2>, [u32; 32]>(t14);
			let mut t20 = [0u32; 32];
			let mut t21 = t16;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = iefb0112ff9c6b25b(l, lid0, splat(u32::MAX), t17[j], ((t18[16 + j] as u64) << 32 | t18[j] as u64) as i64, ((t19[16 + j] as u64) << 32 | t19[j] as u64) as i64);
				let t23: u64 = t22 as u64;
				t20[j] = t23 as u32;
				t20[16 + j] = (t23 >> 32) as u32;
			}
			t15 = core::mem::transmute::<[u32; 32], R<2>>(t20);
		} else {
			t15 = ie95de5869cc4d87b(l, lid0, t6, t9, x3, t14);
		}
		t5 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t15[r], t5[r])));
	}
	{
		t5 = R(core::array::from_fn(|r| vbslq_u32(t7[0], x3[r], t5[r])));
	}
	res = t5;
	return res;
}

/// `k0_pass_count_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia055505550a71d0d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11 = [[0u8; 200]; 16];
	let mut x15 = [[0u8; 136]; 16];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: *const u8 = core::ptr::null();
	let mut x19: *const u8 = core::ptr::null();
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let [mut x12, mut x13, mut x14, mut x16] = [Z1; 4];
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
		let t11 = splat(4294967295u32);
		x13 = t11;
		let t12 = x11.as_mut_ptr() as *const u8;
		x14 = ic8d0e22a2c5c15e8(l, lid0, live, arg0, arg1, arg2, t0, t12, 0u32, &mut x12);
		let t13 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t13[j] != 0 { core::ptr::write_bytes(((x15.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 136); } }
		let t14 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t14[j] != 0 { core::ptr::write_bytes(((x15.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t15 = Z1;
		let t16 = iota(0u32);
		let t17 = words1(t16);
		stj_u32(live, t15, |j| ((x15.as_mut_ptr() as *const u8) as *mut u8).add(t17[j] as usize * 136));
		let t18 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t18[j] != 0 { core::ptr::write_bytes(((x15.as_mut_ptr() as *const u8).wrapping_add(32) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t19 = words1(t16);
		stj_u32(live, t15, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t19[j] as usize * 136));
		let t20 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t20[j] != 0 { core::ptr::write_bytes(((x15.as_mut_ptr() as *const u8).wrapping_add(64) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 64); } }
		let t21 = splat64(0u64);
		let t22 = words1(t16);
		stj_u64(live, t21, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u8).add(t22[j] as usize * 136));
		let t23 = splat(if 0i32 != 0 { 1 } else { 0 });
		let t24 = words1(t16);
		stj_u8(live, t23, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u8).add(t24[j] as usize * 136));
		let t25 = splat(0i32 as u32);
		let t26 = words1(t16);
		stj_u32(live, t25, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u8).add(t26[j] as usize * 136));
		let t27 = x11.as_mut_ptr() as *const u8;
		let t28 = x15.as_mut_ptr() as *const u8;
		x16 = i951112aea2a5a020(l, lid0, live, t27, 0u32, t28, 0u32, x14, &mut x13);
		x17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x18 = i57debe07090db760(l, lid0, live, arg0, arg2);
		x19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x20 = iedeb8262966b3b5c(l, lid0, live, x18);
		x21 = 0u32;
		loop {
			if !(x21 < 8u32) { break; }
			let t29 = ix_on(live, t16);
			let t30 = ld_u32((x15.as_mut_ptr() as *const u8).wrapping_add((x21 as u64).wrapping_mul(4u64) as usize) as *const u8, t29, 136);
			let t31 = ifaeaa7447b81b56f(l, lid0, live, x20);
			let t32: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(x21).wrapping_mul(4u32).wrapping_add(t31)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
			let t33 = words1(t32);
			stj_u32(live, t30, |j| (x17 as *mut u8).add(t33[j] as usize * 1));
			let t34 = x21;
			x21 = x21.wrapping_add(1u32);
		}
		let t35: R<1> = R([vcneq_u32(x16[0], t11[0])]);
		let t36: R<1> = R([vandq_u32(live[0], t35[0])]);
		{
			let t37: R<1>;
			let t38 = bits(&t36);
			if t38.count_ones() <= 2 {
				let mut t39 = [0u32; 16];
				let mut t40 = t38;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					let t41 = ifaeaa7447b81b56f(l, lid0, splat(u32::MAX), x20);
					t39[j] = t41;
				}
				t37 = core::mem::transmute::<[u32; 16], R<1>>(t39);
			} else {
				let t42 = ifaeaa7447b81b56f(l, lid0, t36, x20);
				t37 = splat(t42);
			}
			let t43: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
			let t44: R<1> = R([vaddq_u32(t37[0], t43[0])]);
			let t45 = words1(t44);
			stj_u32(t36, t11, |j| (x17 as *mut u8).add(t45[j] as usize * 1));
		}
	}
}

