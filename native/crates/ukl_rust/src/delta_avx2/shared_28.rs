//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `probe_order`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic25a30dcb1ea70bc(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>) {
	let mut x14: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21] = [Z1; 17];
	let [mut x2, mut x13] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(16u64);
	x2 = lda_u64(t0, live);
	let t1 = addrs_w(x2, live);
	let t2 = x1 - x2;
	let t3: u64 = 1i64 as u64;
	let t4 = splat(t3 as u32);
	let t5 = splat((t3 >> 32) as u32);
	let (mut t6xl, mut t6xh, mut t6yl, mut t6yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
	vst1q_u32(t6xl.as_mut_ptr().add(0), t2[0]); vst1q_u32(t6xh.as_mut_ptr().add(0), t2[1]); vst1q_u32(t6yl.as_mut_ptr().add(0), t4[0]); vst1q_u32(t6yh.as_mut_ptr().add(0), t5[0]);
	for j in 0..8 { let q = (((t6xh[j] as u64) << 32 | t6xl[j] as u64) as i64).checked_div(((t6yh[j] as u64) << 32 | t6yl[j] as u64) as i64).unwrap_or(0) as u64; t6xl[j] = q as u32; t6xh[j] = (q >> 32) as u32; }
	let t7: R<1> = R([vld1q_u32(t6xl.as_ptr().add(0))]);
	let t8: R<1> = R([vld1q_u32(t6xh.as_ptr().add(0))]);
	let t9 = cat_w(t7, t8);
	x3 = R([t9[0]]);
	let t10 = splat(40u32);
	let t11: R<1> = R([vaddq_u32(x3[0], t10[0])]);
	x4 = ia794f45399d118eb(l, lid0, live, x2, t11);
	let t12 = splat(56u32);
	let t13: R<1> = R([vaddq_u32(x3[0], t12[0])]);
	x5 = ia794f45399d118eb(l, lid0, live, x2, t13);
	let t14: R<1> = R([vaddq_u32(x3[0], t10[0])]);
	let t15 = i9b1c3f4b861184ea(l, lid0, live, x2, t14, 4u32);
	let t16 = x0 + splat64(168u64);
	sta_u32(t16, live, t15);
	let t17 = Z1;
	x6 = t17;
	x7 = x4;
	let t18: R<1> = R([vcneq_u32(x5[0], t17[0])]);
	let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
	{
		let t20: R<1> = R([vaddq_u32(x3[0], t12[0])]);
		let t21: R<1>;
		let t22 = bits(&t19);
		if t22.count_ones() <= 2 {
			let t23 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let t24 = core::mem::transmute::<R<1>, [u32; 8]>(t20);
			let mut t25 = [0u32; 8];
			let mut t26 = t22;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j], 8u32);
				t25[j] = t27;
			}
			t21 = core::mem::transmute::<[u32; 8], R<1>>(t25);
		} else {
			t21 = i9b1c3f4b861184ea(l, lid0, t19, x2, t20, 8u32);
		}
		x8 = t21;
		x9 = t17;
		let mut t28 = t19;
		loop {
			let t29: R<1> = R([vcltq_u32(x9[0], x5[0])]);
			let t30: R<1> = R([vandq_u32(t28[0], t29[0])]);
			let mut t31: R<1> = t29;
			if any(&t30) {
				let t32 = splat(8u32);
				let t33: R<1> = R([vmulq_u32(t32[0], x9[0])]);
				let t34: R<1> = R([vaddq_u32(x8[0], t33[0])]);
				let t35: R<1> = R([t34[0]]);
				let t36 = x2 + cat_w(t35, Z1);
				let t37 = lda_u64(t36, t30);
				let t38: R<2>;
				let t39 = bits(&t30);
				if t39.count_ones() <= 2 {
					let t40 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
					let mut t41 = [0u32; 16];
					let mut t42 = t39;
					while t42 != 0 {
						let j = t42.trailing_zeros() as usize;
						t42 &= t42 - 1;
						let t43 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), ((t40[8 + j] as u64) << 32 | t40[j] as u64) as usize as *const u8, 0u32);
						let t44: u64 = t43 as u64;
						t41[j] = t44 as u32;
						t41[8 + j] = (t44 >> 32) as u32;
					}
					t38 = core::mem::transmute::<[u32; 16], R<2>>(t41);
				} else {
					t38 = i0482d33391214f16(l, lid0, t30, x0, 0u32);
				}
				let t45 = lt64s(t37, t38);
				t31 = R([vbslq_u32(t30[0], t45[0], t31[0])]);
			}
			t28 = R([vandq_u32(t28[0], t31[0])]);
			if !any(&t28) { break; }
			let t46 = x9;
			x9 = R([vsubq_u32(x9[0], t28[0])]);
		}
		x10 = x9;
		let mut t47 = t19;
		loop {
			let t48: R<1> = R([vcltq_u32(x10[0], x5[0])]);
			let t49: R<1> = R([vandq_u32(t47[0], t48[0])]);
			let mut t50: R<1> = t48;
			if any(&t49) {
				let t51 = splat(8u32);
				let t52: R<1> = R([vmulq_u32(t51[0], x10[0])]);
				let t53: R<1> = R([vaddq_u32(x8[0], t52[0])]);
				let t54: R<1> = R([t53[0]]);
				let t55 = x2 + cat_w(t54, Z1);
				let t56 = lda_u64(t55, t49);
				let t57: R<2>;
				let t58 = bits(&t49);
				if t58.count_ones() <= 2 {
					let t59 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
					let mut t60 = [0u32; 16];
					let mut t61 = t58;
					while t61 != 0 {
						let j = t61.trailing_zeros() as usize;
						t61 &= t61 - 1;
						let t62 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, 0u32);
						let t63: u64 = t62 as u64;
						t60[j] = t63 as u32;
						t60[8 + j] = (t63 >> 32) as u32;
					}
					t57 = core::mem::transmute::<[u32; 16], R<2>>(t60);
				} else {
					t57 = i0482d33391214f16(l, lid0, t49, x0, 0u32);
				}
				let t64 = eq64(t56, t57);
				t50 = R([vbslq_u32(t49[0], t64[0], t50[0])]);
			}
			t47 = R([vandq_u32(t47[0], t50[0])]);
			if !any(&t47) { break; }
			let t65 = x10;
			x10 = R([vsubq_u32(x10[0], t47[0])]);
		}
		let t66: R<1> = R([vcgtq_u32(x9[0], t17[0])]);
		let mut t67 = Z1;
		let t68: R<1> = R([vandq_u32(t19[0], t66[0])]);
		let t69: R<1> = R([vbicq_u32(t19[0], t66[0])]);
		{
			let t70 = splat(1u32);
			let t71: R<1> = R([vsubq_u32(x9[0], t70[0])]);
			t67 = R([vbslq_u32(t68[0], t71[0], t67[0])]);
		}
		{
			t67 = R([vbslq_u32(t69[0], t17[0], t67[0])]);
		}
		let t72 = splat(64u32);
		let t73: R<1> = R([vmulq_u32(t67[0], t72[0])]);
		x6 = R([vbslq_u32(t19[0], t73[0], x6[0])]);
		let t74: R<1> = R([vmulq_u32(x10[0], t72[0])]);
		let t75: R<1> = R([vcltq_u32(t74[0], x4[0])]);
		let mut t76 = Z1;
		let t77: R<1> = R([vandq_u32(t19[0], t75[0])]);
		let t78: R<1> = R([vbicq_u32(t19[0], t75[0])]);
		{
			let t79: R<1> = R([vmulq_u32(x10[0], t72[0])]);
			t76 = R([vbslq_u32(t77[0], t79[0], t76[0])]);
		}
		{
			t76 = R([vbslq_u32(t78[0], x4[0], t76[0])]);
		}
		x7 = R([vbslq_u32(t19[0], t76[0], x7[0])]);
	}
	let t80 = x1 + splat64(0u64);
	x11 = lda_u32(t80, live);
	let t81 = splat(72u32);
	let t82: R<1> = R([vaddq_u32(x3[0], t81[0])]);
	x12 = ia794f45399d118eb(l, lid0, live, x2, t82);
	let t83: R<1> = R([vcneq_u32(x12[0], t17[0])]);
	let t84 = x0 + splat64(132u64);
	let t85 = lda_u32(t84, live);
	let t86: R<1> = R([vcgeq_u32(t85[0], x11[0])]);
	let t87: R<1> = R([vandq_u32(t83[0], t86[0])]);
	let t88: R<1> = R([vandq_u32(live[0], t87[0])]);
	if any(&t88) {
		x13 = splat64(2685821657736338717u64);
		x14 = 0u32;
		let mut t89 = t88;
		loop {
			let t90 = splat(x14);
			let t91: R<1> = R([vcltq_u32(t90[0], x11[0])]);
			t89 = R([vandq_u32(t89[0], t91[0])]);
			if !any(&t89) { break; }
			let t92: R<2>;
			let t93 = bits(&t89);
			if t93.count_ones() <= 2 {
				let t94 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let mut t95 = [0u32; 16];
				let mut t96 = t93;
				while t96 != 0 {
					let j = t96.trailing_zeros() as usize;
					t96 &= t96 - 1;
					let t97 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), ((t94[8 + j] as u64) << 32 | t94[j] as u64) as usize as *const u8, x14);
					let t98: u64 = t97 as u64;
					t95[j] = t98 as u32;
					t95[8 + j] = (t98 >> 32) as u32;
				}
				t92 = core::mem::transmute::<[u32; 16], R<2>>(t95);
			} else {
				t92 = i0482d33391214f16(l, lid0, t89, x0, x14);
			}
			let t99 = x13 ^ t92;
			let t100 = t99 * splat64(15485907386658061715u64);
			x13 = R(core::array::from_fn(|r| vbslq_u32(t89[0], t100[r], x13[r])));
			let t101: R<1> = R([vandq_u32(t89[0], live[0])]);
			let t102 = x14;
			x14 = x14.wrapping_add(1u32);
		}
		let t103: R<1> = R([vaddq_u32(x3[0], t81[0])]);
		let t104: R<1>;
		let t105 = bits(&t88);
		if t105.count_ones() <= 2 {
			let t106 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let t107 = core::mem::transmute::<R<1>, [u32; 8]>(t103);
			let mut t108 = [0u32; 8];
			let mut t109 = t105;
			while t109 != 0 {
				let j = t109.trailing_zeros() as usize;
				t109 &= t109 - 1;
				let t110 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), ((t106[8 + j] as u64) << 32 | t106[j] as u64) as usize as *const u8, t107[j], 1u32);
				t108[j] = t110;
			}
			t104 = core::mem::transmute::<[u32; 8], R<1>>(t108);
		} else {
			t104 = i9b1c3f4b861184ea(l, lid0, t88, x2, t103, 1u32);
		}
		x15 = t104;
		let t111 = shr64(x13, 56u64 as u32);
		x16 = R([t111[0]]);
		x17 = x7;
		x18 = x6;
		let mut t112 = t88;
		let mut t113 = Z1;
		loop {
			let t114: R<1> = R([vcltq_u32(x18[0], x7[0])]);
			t112 = R([vandq_u32(vbicq_u32(t112[0], t113[0]), t114[0])]);
			if !any(&t112) { break; }
			let t115: R<1> = R([vaddq_u32(x15[0], x18[0])]);
			let t116: R<1> = R([t115[0]]);
			let t117 = x2 + cat_w(t116, Z1);
			let t118 = lda_u8(t117, t112);
			let t119: R<1> = R([vceqq_u32(t118[0], x16[0])]);
			let t120: R<1> = R([vandq_u32(t112[0], t119[0])]);
			let mut t121: R<1> = t119;
			if any(&t120) {
				let t122 = id07baca385558193(l, lid0, t120, x0, x18, x11);
				let t123 = splat(0i32 as u32);
				let t124: R<1> = R([vceqq_u32(t122[0], t123[0])]);
				t121 = R([vbslq_u32(t120[0], t124[0], t121[0])]);
			}
			let t125: R<1> = R([vandq_u32(t112[0], t121[0])]);
			if any(&t125) {
				x17 = R([vbslq_u32(t125[0], x18[0], x17[0])]);
				t113 = R([vorrq_u32(t113[0], t125[0])]);
			}
			let t126: R<1> = R([vbicq_u32(vandq_u32(t112[0], live[0]), t113[0])]);
			let t127 = splat(1u32);
			let t128: R<1> = R([vaddq_u32(x18[0], t127[0])]);
			let t129 = x18;
			x18 = t128;
		}
		x19 = x17;
		let t130: R<1> = R([vcltq_u32(x17[0], x7[0])]);
		let t131: R<1> = R([vandq_u32(t88[0], t130[0])]);
		{
			let t132 = splat(1u32);
			let t133: R<1> = R([vaddq_u32(x17[0], t132[0])]);
			x19 = R([vbslq_u32(t131[0], t133[0], x19[0])]);
			let mut t134 = t131;
			loop {
				let t135 = bits(&t134);
				if t135.count_ones() <= 2 {
					let mut t136 = t135;
					while t136 != 0 {
						let j = t136.trailing_zeros() as usize;
						t136 &= t136 - 1;
						let t137 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
						let mut x2_j: *const u8 = ((t137[8 + j] as u64) << 32 | t137[j] as u64) as usize as *const u8;
						let t138 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let mut x7_j: u32 = t138[j];
						let t139 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
						let mut x15_j: u32 = t139[j];
						let t140 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
						let mut x16_j: u32 = t140[j];
						let t141 = core::mem::transmute::<R<1>, [u32; 8]>(x19);
						let mut x19_j: u32 = t141[j];
						loop {
							let mut t142: bool = x19_j < x7_j;
							if t142 {
								t142 = ((x2_j.wrapping_add((x15_j.wrapping_add(x19_j) as u64) as usize) as *const u8).read_unaligned() as u32) == x16_j;
							}
							if !t142 { break; }
							let t143 = x19_j;
							x19_j = x19_j.wrapping_add(1u32);
						}
						let mut t144 = words1(x19);
						t144[j] = x19_j as u32;
						x19 = regs1(t144);
					}
					break;
				}
				let t145: R<1> = R([vcltq_u32(x19[0], x7[0])]);
				let t146: R<1> = R([vaddq_u32(x15[0], x19[0])]);
				let t147: R<1> = R([t146[0]]);
				let t148 = x2 + cat_w(t147, Z1);
				let t149 = lda_u8(t148, t134);
				let t150: R<1> = R([vceqq_u32(t149[0], x16[0])]);
				let t151: R<1> = R([vandq_u32(t145[0], t150[0])]);
				t134 = R([vandq_u32(t134[0], t151[0])]);
				if !any(&t134) { break; }
				let t152 = x19;
				x19 = R([vsubq_u32(x19[0], t134[0])]);
			}
			let mut t153 = t131;
			loop {
				let t154: R<1> = R([vaddq_u32(x17[0], t132[0])]);
				let t155: R<1> = R([vcgtq_u32(x19[0], t154[0])]);
				let t156: R<1> = R([vandq_u32(t153[0], t155[0])]);
				let mut t157: R<1> = t155;
				if any(&t156) {
					let t158: R<1> = R([vsubq_u32(x19[0], t132[0])]);
					let t159 = id07baca385558193(l, lid0, t156, x0, t158, x11);
					let t160 = splat(0i32 as u32);
					let t161: R<1> = R([vcneq_u32(t159[0], t160[0])]);
					t157 = R([vbslq_u32(t156[0], t161[0], t157[0])]);
				}
				t153 = R([vandq_u32(t153[0], t157[0])]);
				if !any(&t153) { break; }
				let t162 = x19;
				x19 = R([vaddq_u32(x19[0], t153[0])]);
			}
		}
		let t163 = x0 + splat64(156u64);
		sta_u32(t163, t88, x17);
		let t164 = x0 + splat64(160u64);
		sta_u32(t164, t88, x19);
		live = R([vbicq_u32(live[0], t88[0])]);
	}
	if any(&live) {
		let mut t165 = live;
		loop {
			let t166: R<1> = R([vcltq_u32(x6[0], x7[0])]);
			t165 = R([vandq_u32(t165[0], t166[0])]);
			if !any(&t165) { break; }
			let t167: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x20 = R([vshlq_u32(t167[0], vdupq_n_s32(-1))]);
			let t168 = x0 + splat64(132u64);
			let t169 = lda_u32(t168, t165);
			let t170 = id07baca385558193(l, lid0, t165, x0, x20, t169);
			let t171 = splat(0i32 as u32);
			let t172: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t170[0]), vreinterpretq_s32_u32(t171[0]))]);
			let t173: R<1> = R([vandq_u32(t165[0], t172[0])]);
			{
				let t174 = splat(1u32);
				let t175: R<1> = R([vaddq_u32(x20[0], t174[0])]);
				x6 = R([vbslq_u32(t173[0], t175[0], x6[0])]);
			}
			let t176: R<1> = R([vbicq_u32(t165[0], t172[0])]);
			{
				x7 = R([vbslq_u32(t176[0], x20[0], x7[0])]);
			}
		}
		x21 = x6;
		let mut t177 = live;
		loop {
			let t178: R<1> = R([vcltq_u32(x21[0], x4[0])]);
			let t179: R<1> = R([vandq_u32(t177[0], t178[0])]);
			let mut t180: R<1> = t178;
			if any(&t179) {
				let t181 = x0 + splat64(132u64);
				let t182 = lda_u32(t181, t179);
				let t183 = id07baca385558193(l, lid0, t179, x0, x21, t182);
				let t184 = splat(0i32 as u32);
				let t185: R<1> = R([vceqq_u32(t183[0], t184[0])]);
				t180 = R([vbslq_u32(t179[0], t185[0], t180[0])]);
			}
			t177 = R([vandq_u32(t177[0], t180[0])]);
			if !any(&t177) { break; }
			let t186 = x21;
			x21 = R([vsubq_u32(x21[0], t177[0])]);
		}
		let t187 = x0 + splat64(156u64);
		sta_u32(t187, live, x6);
		let t188 = x0 + splat64(160u64);
		sta_u32(t188, live, x21);
	}
}

/// `merge_count_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic25fa3b83edf6f0d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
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
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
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
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = i32319b82c34dcdb2(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i32319b82c34dcdb2(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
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

/// `clif_rel_group`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic27d7adb93d375ca(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: u32, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
	let [mut x6, mut x7, mut x9, mut x10, mut x13, mut x14, mut x17, mut x19, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34] = [Z1; 21];
	let [mut x8, mut x18, mut x35, mut x36, mut x37, mut x38, mut x39] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	let t0 = Z1;
	x6 = t0;
	x7 = t0;
	x8 = splat64(0u64);
	x4 = x1;
	x5 = x2;
	x6 = R([x3[0]]);
	let t1 = x0 + splat64(x4.wrapping_add(112u32) as u64);
	x9 = lda_u32(t1, live);
	x10 = x9;
	x11 = x4.wrapping_add(112u32);
	x12 = x11 & (18446744073709551608u64 as u32);
	let t2 = splat(8u32);
	x13 = R([vmulq_u32(x10[0], t2[0])]);
	let t3 = splat(x12);
	x14 = R([vaddq_u32(t3[0], x13[0])]);
	x15 = x5;
	x16 = x15.wrapping_mul(120u32);
	let t4 = splat(x16);
	x7 = R([vaddq_u32(x14[0], t4[0])]);
	let t5 = splat(36u32);
	let t6: R<1> = R([vaddq_u32(x7[0], t5[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = x0 + cat_w(t7, Z1);
	x17 = lda_u32(t8, live);
	x18 = cat_w(lo(x17), Z1);
	let t9 = eq64(x18, splat64(0u64));
	x19 = R([vshrq_n_u32::<31>(t9[0])]);
	let t10 = splat(0i32 as u32);
	let t11: R<1> = R([vcneq_u32(x19[0], t10[0])]);
	let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
	{
		x20 = 0u64;
		x21 = x20;
		let t13 = splat64(x21);
		x8 = R(core::array::from_fn(|r| vbslq_u32(t12[0], t13[r], x8[r])));
	}
	let t14: R<1> = R([vbicq_u32(live[0], t11[0])]);
	{
		let t15 = splat(24u32);
		let t16: R<1> = R([vaddq_u32(x7[0], t15[0])]);
		let t17: R<1> = R([t16[0]]);
		let t18 = x0 + cat_w(t17, Z1);
		x22 = lda_u32(t18, t14);
		x23 = R([vandq_u32(x6[0], x22[0])]);
		let t19 = splat(32u32);
		let t20: R<1> = R([vaddq_u32(x7[0], t19[0])]);
		let t21: R<1> = R([t20[0]]);
		let t22 = x0 + cat_w(t21, Z1);
		x24 = lda_u32(t22, t14);
		x25 = x24;
		x26 = R([vaddq_u32(x7[0], t19[0])]);
		let t23 = splat(18446744073709551612u64 as u32);
		x27 = R([vandq_u32(x26[0], t23[0])]);
		let t24 = splat(4u32);
		x28 = R([vmulq_u32(x25[0], t24[0])]);
		x29 = R([vaddq_u32(x27[0], x28[0])]);
		let t25: R<1>;
		if ((2u32) < (32u32)) {
			t25 = R([vshlq_u32(x23[0], vdupq_n_s32((2u32 & 31) as i32))]);
		} else {
			t25 = t0;
		}
		x30 = t25;
		x31 = R([vaddq_u32(x29[0], x30[0])]);
		let t26: R<1> = R([x31[0]]);
		let t27 = x0 + cat_w(t26, Z1);
		x32 = lda_u32(t27, t14);
		let t28: R<1> = R([vaddq_u32(x31[0], t24[0])]);
		let t29: R<1> = R([t28[0]]);
		let t30 = x0 + cat_w(t29, Z1);
		x33 = lda_u32(t30, t14);
		x34 = R([vsubq_u32(x33[0], x32[0])]);
		x35 = cat_w(lo(x32), Z1);
		x36 = shl64(x35, 32u64 as u32);
		x37 = cat_w(lo(x34), Z1);
		x38 = x36 | x37;
		x39 = x38;
		x8 = R(core::array::from_fn(|r| vbslq_u32(t14[0], x39[r], x8[r])));
	}
	res = x8;
	return res;
}

/// `chains_place_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2d0a0315839dc95(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = i66cbcdea38c251b5(l, lid0, live, arg0, x2);
	return res;
}

/// `consolidate_encsum_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2dedba77fd211e6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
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
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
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
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = id668ddb0980a4300(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = id668ddb0980a4300(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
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

/// `blooms_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2fb3db72f4cba9e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = 0u32;
	x2 = 0u32;
	loop {
		if !(x2 < (x0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let t0 = i369924d78e255c9f(l, lid0, live, x0, x2);
		let t1: u32;
		if ((t0) == (16u32)) {
			t1 = 1u32;
		} else {
			t1 = 0u32;
		}
		x1 = x1.wrapping_add(t1);
		let t2 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x1;
	return res;
}

/// `member_kills`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic35c51273f281402(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<1>) -> R<1> {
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
	if any(&t5) {
		let t7 = ib5260a8b9d41cc80(l, lid0, t5, x0b, x0i, x1b, x1i, x3);
		let t8 = splat(0i32 as u32);
		let t9: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t7[0]), vreinterpretq_s32_u32(t8[0]))]);
		let t10: R<1> = R([vshrq_n_u32::<31>(t9[0])]);
		t4 = R([vbslq_u32(t5[0], t10[0], t4[0])]);
	}
	if any(&t6) {
		let t11 = i80bbb10da8387740(l, lid0, t6, x0b, x0i, x2, x3);
		let t12: R<1> = R([vshrq_n_u32::<31>(t11[0])]);
		t4 = R([vbslq_u32(t6[0], t12[0], t4[0])]);
	}
	res = R([vtstq_u32(t4[0], t4[0])]);
	return res;
}

/// `kill_place_pass`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic391731326a70e7b(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = splat(u32::MAX);
	x8 = ied48224a11c59d7f(l, lid0, splat(u32::MAX), x1, x2, x4, x5);
	x9 = icbb71b0266e4bfc8(l, lid0, splat(u32::MAX), x1, x2, x4, x5);
	let t0 = i0e2a76dc9c2b1481(l, lid0, x0, x3, x8, x6, (x1.wrapping_add((x2 as u64) as usize) as *const u32).read_unaligned(), x7);
	(x3.wrapping_add((x9.wrapping_add(4u32.wrapping_mul(t0)) as u64) as usize) as *mut u32).write_unaligned((x3.wrapping_add((x8.wrapping_add(4u32.wrapping_mul(x7)) as u64) as usize) as *const u32).read_unaligned());
}

/// `wv_fits`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic39340ef26c056a6(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: i64, x3: *const u8, x4: u32, x5: u32, x6: u32) -> R<1> {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	x7 = i2eefbc2c77567abc(l, lid0, splat(u32::MAX), x0, x5);
	x8 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x0, x5);
	let t0 = i7fefdd5928f98e54(l, lid0, splat(u32::MAX), x1, x7, x6);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	{
		let t2 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t1[0], t2[0], res[0])]);
		live = R([vbicq_u32(live[0], t1[0])]);
	}
	if any(&live) {
		x9 = 0u32;
		let mut t3 = live;
		loop {
			let t4 = splat(if x9 < x8 { u32::MAX } else { 0 });
			t3 = R([vandq_u32(t3[0], t4[0])]);
			if !any(&t3) { break; }
			let mut t5 = Z1;
			let t6: R<1>;
			let t7 = bits(&t3);
			if t7.count_ones() <= 2 {
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), x5, x9);
					t8[j] = t10;
				}
				t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
			} else {
				let t11 = ifc74e0efb45e3bd0(l, lid0, t3, x5, x9);
				t6 = splat(t11);
			}
			x10 = t6;
			let t12 = ix_on(t3, x10);
			let t13 = ld_u32(x0 as *const u8, t12, 1);
			let t14 = splat(3u32);
			let t15: R<1> = R([vceqq_u32(t13[0], t14[0])]);
			let t16: R<1> = R([vandq_u32(t3[0], t15[0])]);
			if any(&t16) {
				let t17: R<2>;
				let t18 = bits(&t16);
				if t18.count_ones() <= 2 {
					let mut t19 = [0u32; 16];
					let mut t20 = t18;
					while t20 != 0 {
						let j = t20.trailing_zeros() as usize;
						t20 &= t20 - 1;
						let t21 = id3b2e2deb7d46235(l, lid0, splat(u32::MAX), x0, x1, x2, x7, x6, x9);
						t19[j] = vgetq_lane_u32::<0>(t21[0]);
						t19[8 + j] = vgetq_lane_u32::<0>(t21[1]);
					}
					t17 = core::mem::transmute::<[u32; 16], R<2>>(t19);
				} else {
					t17 = id3b2e2deb7d46235(l, lid0, t16, x0, x1, x2, x7, x6, x9);
				}
				let t22 = splat(4u32);
				let t23: R<1> = R([vaddq_u32(x10[0], t22[0])]);
				let t24 = ix_on(t16, t23);
				let t25 = ld_u32(x0 as *const u8, t24, 1);
				let t26: R<1> = R([vshlq_u32(t25[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
				let t27 = splat(255u32);
				let t28: R<1> = R([vandq_u32(t26[0], t27[0])]);
				let t29: R<2>;
				let t30 = bits(&t16);
				if t30.count_ones() <= 2 {
					let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t28);
					let mut t32 = [0u32; 16];
					let mut t33 = t30;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						let t34 = id3b2e2deb7d46235(l, lid0, splat(u32::MAX), x0, x1, x2, x7, x6, t31[j]);
						t32[j] = vgetq_lane_u32::<0>(t34[0]);
						t32[8 + j] = vgetq_lane_u32::<0>(t34[1]);
					}
					t29 = core::mem::transmute::<[u32; 16], R<2>>(t32);
				} else {
					let t35 = splat64(x1 as usize as u64);
					let t36 = splat64(x2 as u64);
					let t37 = splat(x7);
					let t38 = splat(x6);
					t29 = i2a83bf50f7d9a59d(l, lid0, t16, x0, t35, t36, t37, t38, t28);
				}
				let t39 = ne64(t17, t29);
				let t40: R<1> = R([vandq_u32(t16[0], t39[0])]);
				{
					let t41 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t40[0], t41[0], res[0])]);
					live = R([vbicq_u32(live[0], t40[0])]);
				}
				let t42: R<1> = R([vbicq_u32(vandq_u32(t16[0], live[0]), t5[0])]);
				if any(&t42) {
					t5 = R([vorrq_u32(t5[0], t42[0])]);
				}
			}
			let t43: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t5[0])]);
			if any(&t43) {
				let t44: R<1>;
				let t45 = bits(&t43);
				if t45.count_ones() <= 2 {
					let t46 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
					let mut t47 = [0u32; 8];
					let mut t48 = t45;
					while t48 != 0 {
						let j = t48.trailing_zeros() as usize;
						t48 &= t48 - 1;
						let t49 = id042711a209e12bd(l, lid0, splat(u32::MAX), x0, t46[j]);
						t47[j] = if t49 { u32::MAX } else { 0 };
					}
					t44 = core::mem::transmute::<[u32; 8], R<1>>(t47);
				} else {
					let t50 = splat64(x0 as usize as u64);
					t44 = i8923314ba697ade8(l, lid0, t43, t50, x10);
				}
				let t51: R<1> = R([vandq_u32(t43[0], t44[0])]);
				let mut t52: R<1> = t44;
				if any(&t51) {
					let t53: R<2>;
					let t54 = bits(&t51);
					if t54.count_ones() <= 2 {
						let mut t55 = [0u32; 16];
						let mut t56 = t54;
						while t56 != 0 {
							let j = t56.trailing_zeros() as usize;
							t56 &= t56 - 1;
							let t57 = id3b2e2deb7d46235(l, lid0, splat(u32::MAX), x0, x1, x2, x7, x6, x9);
							t55[j] = vgetq_lane_u32::<0>(t57[0]);
							t55[8 + j] = vgetq_lane_u32::<0>(t57[1]);
						}
						t53 = core::mem::transmute::<[u32; 16], R<2>>(t55);
					} else {
						t53 = id3b2e2deb7d46235(l, lid0, t51, x0, x1, x2, x7, x6, x9);
					}
					let t58: R<2>;
					let t59 = bits(&t51);
					if t59.count_ones() <= 2 {
						let t60 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
						let mut t61 = [0u32; 16];
						let mut t62 = t59;
						while t62 != 0 {
							let j = t62.trailing_zeros() as usize;
							t62 &= t62 - 1;
							let t63 = id7e2924bb77e2250(l, lid0, splat(u32::MAX), x0, x1, x2, x3, x4, t60[j]);
							t61[j] = vgetq_lane_u32::<0>(t63[0]);
							t61[8 + j] = vgetq_lane_u32::<0>(t63[1]);
						}
						t58 = core::mem::transmute::<[u32; 16], R<2>>(t61);
					} else {
						let t64 = splat64(x1 as usize as u64);
						let t65 = splat64(x2 as u64);
						let t66 = splat(x4);
						t58 = i5e3cab80d71b48eb(l, lid0, t51, x0, t64, t65, x3, t66, x10);
					}
					let t67 = ne64(t53, t58);
					t52 = R([vbslq_u32(t51[0], t67[0], t52[0])]);
				}
				let t68: R<1> = R([vandq_u32(t43[0], t52[0])]);
				{
					let t69 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t68[0], t69[0], res[0])]);
					live = R([vbicq_u32(live[0], t68[0])]);
				}
			}
			let t70: R<1> = R([vandq_u32(t3[0], live[0])]);
			let t71 = x9;
			x9 = x9.wrapping_add(1u32);
			t3 = R([vandq_u32(t3[0], live[0])]);
		}
		if any(&live) {
			let t72 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t72[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `ch_lower`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3968fa4307b7189(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<1>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x15: bool = false;
	let mut x28: u32 = 0;
	let mut x35: u32 = 0;
	let mut x46: u32 = 0;
	let mut x55: u32 = 0;
	let mut x65: u32 = 0;
	let mut x73: u32 = 0;
	let [mut x8, mut x11, mut x12, mut x13, mut x14, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x27, mut x29, mut x31, mut x32, mut x33, mut x34, mut x36, mut x41, mut x42, mut x43, mut x44, mut x45, mut x47, mut x49, mut x50, mut x51, mut x52, mut x53, mut x54, mut x56, mut x57, mut x58, mut x59, mut x60, mut x62, mut x63, mut x64, mut x66, mut x68, mut x69, mut x70, mut x71, mut x72, mut x74, mut x76, mut x77, mut x78, mut x79] = [Z1; 50];
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x16, mut x17, mut x25, mut x26, mut x30, mut x37, mut x38, mut x39, mut x40, mut x48, mut x61, mut x67, mut x75] = [Z2; 18];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i3da385f39f390f6a(l, lid0, live, x0, x2);
	let t1 = splat(4294967295u32);
	let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = Z1;
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = splat64(a0 as usize as u64);
		let t6 = splat(a1);
		let t7 = iota(x2);
		let t8 = Z1;
		x5 = ie66e47c31f67939d(l, lid0, live, t5, t6, t7, t8);
		let t9 = splat(1u32);
		x6 = ie66e47c31f67939d(l, lid0, live, t5, t6, t7, t9);
		let t10 = splat(2u32);
		x7 = ie66e47c31f67939d(l, lid0, live, t5, t6, t7, t10);
		x8 = i2b7c2cc4089ad482(l, lid0, live, x0, x1, x5, x6);
		let t11: R<2>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 16];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 23u32);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t11 = core::mem::transmute::<[u32; 16], R<2>>(t13);
		} else {
			let t17 = i33c18fc931fb820f(l, lid0, live, x1, 23u32);
			t11 = splat64(t17 as u64);
		}
		x9 = t11;
		let t18: R<2>;
		let t19 = bits(&live);
		if t19.count_ones() <= 2 {
			let mut t20 = [0u32; 16];
			let mut t21 = t19;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 22u32);
				let t23: u64 = t22 as u64;
				t20[j] = t23 as u32;
				t20[8 + j] = (t23 >> 32) as u32;
			}
			t18 = core::mem::transmute::<[u32; 16], R<2>>(t20);
		} else {
			let t24 = i33c18fc931fb820f(l, lid0, live, x1, 22u32);
			t18 = splat64(t24 as u64);
		}
		x10 = t18;
		x11 = t1;
		x12 = t1;
		x13 = t8;
		x14 = t8;
		x15 = 1i32 != 0;
		let t25 = splat64(0i64 as u64);
		x16 = t25;
		x17 = t25;
		let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x18 = i272c73b78eed0b26(l, lid0, live, x0, x5, x6, t26, t25, t25);
		let mut t27 = live;
		loop {
			let t28: R<1> = R([vcneq_u32(x18[0], t1[0])]);
			t27 = R([vandq_u32(t27[0], t28[0])]);
			if !any(&t27) { break; }
			x16 = i28f2cc2fe7408237(l, lid0, t27, x0, x18);
			x17 = ia88efc4e3f2d8073(l, lid0, t27, x0, x18);
			x15 = 0i32 != 0;
			let t29 = splat(a2);
			let t30 = splat(4u32);
			let t31 = ie66e47c31f67939d(l, lid0, t27, t5, t29, x18, t30);
			let t32 = ne64(t31, x9);
			let t33: R<1> = R([vandq_u32(t27[0], t32[0])]);
			{
				let t34 = x14;
				x14 = R([vsubq_u32(x14[0], t33[0])]);
				let t35 = splat(x3);
				let t36: R<1> = R([vceqq_u32(x14[0], t35[0])]);
				let t37: R<1> = R([vandq_u32(vdupq_n_u32(if x3 > 0u32 { u32::MAX } else { 0 }), t36[0])]);
				let t38: R<1> = R([vandq_u32(t33[0], t37[0])]);
				{
					x11 = R([vbslq_u32(t38[0], x18[0], x11[0])]);
					x12 = R([vbslq_u32(t38[0], x13[0], x12[0])]);
				}
			}
			let t39 = x13;
			x13 = R([vsubq_u32(x13[0], t27[0])]);
			let t40: R<1> = R([vandq_u32(t27[0], live[0])]);
			let t41 = splat(if x15 { u32::MAX } else { 0 });
			x18 = i272c73b78eed0b26(l, lid0, t40, x0, x5, x6, t41, x16, x17);
		}
		let t42: R<1> = R([vmvnq_u32(x8[0])]);
		let t43: R<1> = R([vaddq_u32(x14[0], t9[0])]);
		let t44 = splat(x3);
		let t45: R<1> = R([vceqq_u32(t44[0], t43[0])]);
		x19 = R([vandq_u32(t42[0], t45[0])]);
		let t46 = splat64(((-1i32) as i64) as u64);
		let t47 = splat64(((-1i32) as i64) as u64);
		x20 = i6466b69ba5a2cf9c(l, lid0, live, x0, x5, x6, t46, t47);
		let t48: R<1> = R([x5[0]]);
		let t49: R<1> = R([vaddq_u32(x4[0], t8[0])]);
		let t50 = words1(t49);
		stj_u32(live, t48, |j| (x1 as *mut u8).add(t50[j] as usize * 1));
		let t51: R<1> = R([x6[0]]);
		let t52 = splat(4u32);
		let t53: R<1> = R([vaddq_u32(x4[0], t52[0])]);
		let t54 = words1(t53);
		stj_u32(live, t51, |j| (x1 as *mut u8).add(t54[j] as usize * 1));
		let t55: R<1> = R([x7[0]]);
		let t56 = splat(8u32);
		let t57: R<1> = R([vaddq_u32(x4[0], t56[0])]);
		let t58 = words1(t57);
		stj_u32(live, t55, |j| (x1 as *mut u8).add(t58[j] as usize * 1));
		let t59 = i5ffb4b256a841601(l, lid0, live, x0, x5);
		let t60 = splat(12u32);
		let t61: R<1> = R([vaddq_u32(x4[0], t60[0])]);
		let t62 = words1(t61);
		stj_u32(live, t59, |j| (x1 as *mut u8).add(t62[j] as usize * 1));
		let t63 = splat(16u32);
		let t64: R<1> = R([vaddq_u32(x4[0], t63[0])]);
		let t65 = words1(t64);
		stj_u32(live, x12, |j| (x1 as *mut u8).add(t65[j] as usize * 1));
		let mut t66 = Z1;
		let t67: R<1> = R([vandq_u32(live[0], x8[0])]);
		let t68: R<1> = R([vbicq_u32(live[0], x8[0])]);
		{
			t66 = R([vbslq_u32(t67[0], t8[0], t66[0])]);
		}
		{
			let mut t69 = Z1;
			let t70: R<1> = R([vandq_u32(t68[0], x19[0])]);
			let t71: R<1> = R([vbicq_u32(t68[0], x19[0])]);
			{
				t69 = R([vbslq_u32(t70[0], t10[0], t69[0])]);
			}
			{
				t69 = R([vbslq_u32(t71[0], t9[0], t69[0])]);
			}
			t66 = R([vbslq_u32(t68[0], t69[0], t66[0])]);
		}
		let t72 = splat(20u32);
		let t73: R<1> = R([vaddq_u32(x4[0], t72[0])]);
		let t74 = words1(t73);
		stj_u32(live, t66, |j| (x1 as *mut u8).add(t74[j] as usize * 1));
		let mut t75 = Z1;
		let t76: R<1> = R([vandq_u32(live[0], x19[0])]);
		let t77: R<1> = R([vbicq_u32(live[0], x19[0])]);
		{
			t75 = R([vbslq_u32(t76[0], t9[0], t75[0])]);
		}
		{
			t75 = R([vbslq_u32(t77[0], t8[0], t75[0])]);
		}
		let t78: R<1> = R([vaddq_u32(x13[0], t75[0])]);
		let t79 = splat(24u32);
		let t80: R<1> = R([vaddq_u32(x4[0], t79[0])]);
		let t81 = words1(t80);
		stj_u32(live, t78, |j| (x1 as *mut u8).add(t81[j] as usize * 1));
		let t82 = splat(28u32);
		let t83: R<1> = R([vaddq_u32(x4[0], t82[0])]);
		let t84 = words1(t83);
		stj_u32(live, t8, |j| (x1 as *mut u8).add(t84[j] as usize * 1));
		let t85 = splat(32u32);
		let t86: R<1> = R([vaddq_u32(x4[0], t85[0])]);
		let t87 = words1(t86);
		stj_u32(live, x20, |j| (x1 as *mut u8).add(t87[j] as usize * 1));
		let t88 = splat(36u32);
		let t89: R<1> = R([vaddq_u32(x4[0], t88[0])]);
		let t90 = words1(t89);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t90[j] as usize * 1));
		let t91 = splat(40u32);
		let t92: R<1> = R([vaddq_u32(x4[0], t91[0])]);
		let t93 = splat(x3);
		let t94 = words1(t92);
		stj_u32(live, t93, |j| (x1 as *mut u8).add(t94[j] as usize * 1));
		let t95 = splat(44u32);
		let t96: R<1> = R([vaddq_u32(x4[0], t95[0])]);
		let t97 = words1(t96);
		stj_u32(live, t8, |j| (x1 as *mut u8).add(t97[j] as usize * 1));
		x21 = t60;
		x22 = t8;
		x23 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x25 = t25;
		x26 = t25;
		let t98: R<1> = R([vandq_u32(live[0], x19[0])]);
		if any(&t98) {
			let t99: R<1> = R([vmulq_u32(t52[0], x21[0])]);
			let t100: R<1> = R([vaddq_u32(x4[0], t99[0])]);
			let t101 = splat(7u32);
			let t102 = words1(t100);
			stj_u32(t98, t101, |j| (x1 as *mut u8).add(t102[j] as usize * 1));
			let t103: R<1> = R([x7[0]]);
			let t104: R<1> = R([vaddq_u32(x21[0], t9[0])]);
			let t105: R<1> = R([vmulq_u32(t52[0], t104[0])]);
			let t106: R<1> = R([vaddq_u32(x4[0], t105[0])]);
			let t107 = words1(t106);
			stj_u32(t98, t103, |j| (x1 as *mut u8).add(t107[j] as usize * 1));
			let t108: R<1> = R([vaddq_u32(x21[0], t10[0])]);
			let t109: R<1> = R([vmulq_u32(t52[0], t108[0])]);
			let t110: R<1> = R([vaddq_u32(x4[0], t109[0])]);
			let t111 = words1(t110);
			stj_u32(t98, x20, |j| (x1 as *mut u8).add(t111[j] as usize * 1));
			let t112 = splat(3u32);
			let t113: R<1> = R([vaddq_u32(x21[0], t112[0])]);
			let t114: R<1> = R([vmulq_u32(t52[0], t113[0])]);
			let t115: R<1> = R([vaddq_u32(x4[0], t114[0])]);
			let t116 = splat(511u32);
			let t117 = words1(t115);
			stj_u32(t98, t116, |j| (x1 as *mut u8).add(t117[j] as usize * 1));
			let t118: R<1> = R([vaddq_u32(x21[0], t52[0])]);
			let t119: R<1> = R([vmulq_u32(t52[0], t118[0])]);
			let t120: R<1> = R([vaddq_u32(x4[0], t119[0])]);
			let t121 = words1(t120);
			stj_u32(t98, t1, |j| (x1 as *mut u8).add(t121[j] as usize * 1));
			let t122 = splat(5u32);
			let t123: R<1> = R([vaddq_u32(x21[0], t122[0])]);
			let t124: R<1> = R([vmulq_u32(t52[0], t123[0])]);
			let t125: R<1> = R([vaddq_u32(x4[0], t124[0])]);
			let t126 = words1(t125);
			stj_u32(t98, t1, |j| (x1 as *mut u8).add(t126[j] as usize * 1));
			let t127 = splat(6u32);
			let t128: R<1> = R([vaddq_u32(x21[0], t127[0])]);
			let t129: R<1> = R([vmulq_u32(t52[0], t128[0])]);
			let t130: R<1> = R([vaddq_u32(x4[0], t129[0])]);
			let t131 = words1(t130);
			stj_u32(t98, t8, |j| (x1 as *mut u8).add(t131[j] as usize * 1));
			x27 = t8;
			x28 = 0u32;
			let mut t132 = t98;
			loop {
				let t133 = splat(x28);
				let t134: R<1> = R([vcltq_u32(t133[0], x20[0])]);
				t132 = R([vandq_u32(t132[0], t134[0])]);
				if !any(&t132) { break; }
				let t135 = splat64(((-1i32) as i64) as u64);
				let t136 = splat64(((-1i32) as i64) as u64);
				let t137 = splat(x28);
				x29 = i707f797609f85360(l, lid0, t132, x0, x5, x6, t135, t136, t137);
				let t138: R<1> = R([vceqq_u32(x29[0], t1[0])]);
				let t139: R<1> = R([vandq_u32(t132[0], t138[0])]);
				{
					res = R([vbslq_u32(t139[0], t56[0], res[0])]);
					live = R([vbicq_u32(live[0], t139[0])]);
				}
				let t140: R<1> = R([vandq_u32(t132[0], live[0])]);
				if any(&t140) {
					let t141 = cat_w(lo(x29), Z1);
					x31 = ib0360fdc4e1853a7(l, lid0, t140, x0, x5, t141, &mut x30);
					x32 = t8;
					let t142: R<1> = R([vaddq_u32(x21[0], t56[0])]);
					let t143 = splat(4u32.wrapping_mul(x28));
					x33 = R([vaddq_u32(t142[0], t143[0])]);
					let t144: R<1> = R([vmulq_u32(t52[0], x33[0])]);
					let t145: R<1> = R([vaddq_u32(x4[0], t144[0])]);
					let t146 = words1(t145);
					stj_u32(t140, t8, |j| (x1 as *mut u8).add(t146[j] as usize * 1));
					let t147: R<1> = R([vceqq_u32(x31[0], t9[0])]);
					let t148: R<1> = R([vandq_u32(t140[0], t147[0])]);
					if any(&t148) {
						let t149: R<1>;
						let t150 = bits(&t148);
						if t150.count_ones() <= 2 {
							let t151 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
							let t152 = core::mem::transmute::<R<1>, [u32; 8]>(x33);
							let t153 = core::mem::transmute::<R<2>, [u32; 16]>(x30);
							let mut t154 = [0u32; 8];
							let mut t155 = t150;
							while t155 != 0 {
								let j = t155.trailing_zeros() as usize;
								t155 &= t155 - 1;
								let t156 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t151[j], t152[j], ((t153[8 + j] as u64) << 32 | t153[j] as u64) as i64);
								t154[j] = t156;
							}
							t149 = core::mem::transmute::<[u32; 8], R<1>>(t154);
						} else {
							t149 = i942dc814623c258a(l, lid0, t148, x1, x4, x33, x30);
						}
						x34 = t149;
						let t157: R<1> = R([vcneq_u32(x34[0], t1[0])]);
						let t158: R<1> = R([vandq_u32(t148[0], t157[0])]);
						if any(&t158) {
							x31 = R([vbslq_u32(t158[0], t112[0], x31[0])]);
							let t159: R<1> = R([vaddq_u32(x34[0], t9[0])]);
							let t160: R<1> = R([vmulq_u32(t52[0], t159[0])]);
							let t161: R<1> = R([vaddq_u32(x4[0], t160[0])]);
							let t162 = ix_on(t158, t161);
							let t163 = ld_u32(x1 as *const u8, t162, 1);
							x32 = R([vbslq_u32(t158[0], t163[0], x32[0])]);
						}
						let t164: R<1> = R([vbicq_u32(t148[0], t157[0])]);
						{
							let t165: R<1>;
							let t166 = bits(&t164);
							if t166.count_ones() <= 2 {
								let mut t167 = [0u32; 8];
								let mut t168 = t166;
								while t168 != 0 {
									let j = t168.trailing_zeros() as usize;
									t168 &= t168 - 1;
									let t169 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 0u32, 254u32, x28);
									t167[j] = t169;
								}
								t165 = core::mem::transmute::<[u32; 8], R<1>>(t167);
							} else {
								let t170 = ia74b283322bfa4b0(l, lid0, t164, 0u32, 254u32, x28);
								t165 = splat(t170);
							}
							x32 = R([vbslq_u32(t164[0], t165[0], x32[0])]);
						}
					}
					let t171: R<1> = R([vbicq_u32(t140[0], t147[0])]);
					if any(&t171) {
						let t172: R<1> = R([vceqq_u32(x31[0], t127[0])]);
						let t173: R<1> = R([vandq_u32(t171[0], t172[0])]);
						{
							res = R([vbslq_u32(t173[0], t127[0], res[0])]);
							live = R([vbicq_u32(live[0], t173[0])]);
						}
						let t174: R<1> = R([vbicq_u32(t171[0], t172[0])]);
						if any(&t174) {
							let t175: R<1> = R([vceqq_u32(x31[0], t8[0])]);
							let t176: R<1> = R([vandq_u32(t174[0], t175[0])]);
							{
								res = R([vbslq_u32(t176[0], t56[0], res[0])]);
								live = R([vbicq_u32(live[0], t176[0])]);
							}
						}
					}
					let t177: R<1> = R([vandq_u32(t140[0], live[0])]);
					if any(&t177) {
						let t178: R<1> = R([vceqq_u32(x31[0], t52[0])]);
						let t179: R<1> = R([vceqq_u32(x31[0], t122[0])]);
						let t180: R<1> = R([vorrq_u32(t178[0], t179[0])]);
						let t181: R<1> = R([vandq_u32(t177[0], t180[0])]);
						{
							let t182 = splat(1u32.wrapping_shl(x28 as u32));
							let t183: R<1> = R([vorrq_u32(x27[0], t182[0])]);
							x27 = R([vbslq_u32(t181[0], t183[0], x27[0])]);
						}
						let t184: R<1> = R([vmulq_u32(t52[0], x33[0])]);
						let t185: R<1> = R([vaddq_u32(x4[0], t184[0])]);
						let t186 = words1(t185);
						stj_u32(t177, x31, |j| (x1 as *mut u8).add(t186[j] as usize * 1));
						let t187: R<1> = R([vaddq_u32(x33[0], t9[0])]);
						let t188: R<1> = R([vmulq_u32(t52[0], t187[0])]);
						let t189: R<1> = R([vaddq_u32(x4[0], t188[0])]);
						let t190 = words1(t189);
						stj_u32(t177, x32, |j| (x1 as *mut u8).add(t190[j] as usize * 1));
						let t191: R<1> = R([x30[0]]);
						let t192: R<1> = R([vaddq_u32(x33[0], t10[0])]);
						let t193: R<1> = R([vmulq_u32(t52[0], t192[0])]);
						let t194: R<1> = R([vaddq_u32(x4[0], t193[0])]);
						let t195 = words1(t194);
						stj_u32(t177, t191, |j| (x1 as *mut u8).add(t195[j] as usize * 1));
						let t196 = shr64(x30, 32u64 as u32);
						let t197: R<1> = R([t196[0]]);
						let t198: R<1> = R([vaddq_u32(x33[0], t112[0])]);
						let t199: R<1> = R([vmulq_u32(t52[0], t198[0])]);
						let t200: R<1> = R([vaddq_u32(x4[0], t199[0])]);
						let t201 = words1(t200);
						stj_u32(t177, t197, |j| (x1 as *mut u8).add(t201[j] as usize * 1));
					}
				}
				let t202: R<1> = R([vandq_u32(t132[0], live[0])]);
				let t203 = x28;
				x28 = x28.wrapping_add(1u32);
				t132 = R([vandq_u32(t132[0], live[0])]);
			}
			let t204: R<1> = R([vandq_u32(t98[0], live[0])]);
			if any(&t204) {
				let t205: R<1> = R([vaddq_u32(x21[0], t101[0])]);
				let t206: R<1> = R([vmulq_u32(t52[0], t205[0])]);
				let t207: R<1> = R([vaddq_u32(x4[0], t206[0])]);
				let t208 = words1(t207);
				stj_u32(t204, x27, |j| (x1 as *mut u8).add(t208[j] as usize * 1));
				let t209: R<1> = R([vmulq_u32(t52[0], x20[0])]);
				let t210: R<1> = R([vaddq_u32(t56[0], t209[0])]);
				let t211: R<1> = R([vaddq_u32(x21[0], t210[0])]);
				x21 = R([vbslq_u32(t204[0], t211[0], x21[0])]);
				x22 = R([vbslq_u32(t204[0], t9[0], x22[0])]);
				let t212 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x24 = R([vbslq_u32(t204[0], t212[0], x24[0])]);
			}
		}
		if any(&live) {
			x35 = 0u32;
			let mut t213 = live;
			loop {
				let t214 = splat(x35);
				let t215: R<1> = R([vcltq_u32(t214[0], x13[0])]);
				t213 = R([vandq_u32(t213[0], t215[0])]);
				if !any(&t213) { break; }
				let t216: R<1> = R([vcneq_u32(x11[0], t1[0])]);
				let t217: R<1> = R([vandq_u32(vdupq_n_u32(if x35 == 0u32 { u32::MAX } else { 0 }), t216[0])]);
				let t218: R<1> = R([vandq_u32(t213[0], t217[0])]);
				{
					x36 = R([vbslq_u32(t218[0], x11[0], x36[0])]);
				}
				let t219: R<1> = R([vbicq_u32(t213[0], t217[0])]);
				if any(&t219) {
					let t220 = i272c73b78eed0b26(l, lid0, t219, x0, x5, x6, x23, x25, x26);
					x36 = R([vbslq_u32(t219[0], t220[0], x36[0])]);
					let t221: R<1> = R([vceqq_u32(x36[0], x11[0])]);
					let t222: R<1> = R([vandq_u32(t219[0], t221[0])]);
					if any(&t222) {
						let t223 = i28f2cc2fe7408237(l, lid0, t222, x0, x36);
						x25 = R(core::array::from_fn(|r| vbslq_u32(t222[0], t223[r], x25[r])));
						let t224 = ia88efc4e3f2d8073(l, lid0, t222, x0, x36);
						x26 = R(core::array::from_fn(|r| vbslq_u32(t222[0], t224[r], x26[r])));
						let t225 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x23 = R([vbslq_u32(t222[0], t225[0], x23[0])]);
						let t226 = i272c73b78eed0b26(l, lid0, t222, x0, x5, x6, x23, x25, x26);
						x36 = R([vbslq_u32(t222[0], t226[0], x36[0])]);
					}
					let t227 = i28f2cc2fe7408237(l, lid0, t219, x0, x36);
					x25 = R(core::array::from_fn(|r| vbslq_u32(t219[0], t227[r], x25[r])));
					let t228 = ia88efc4e3f2d8073(l, lid0, t219, x0, x36);
					x26 = R(core::array::from_fn(|r| vbslq_u32(t219[0], t228[r], x26[r])));
					let t229 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x23 = R([vbslq_u32(t219[0], t229[0], x23[0])]);
				}
				x37 = i28f2cc2fe7408237(l, lid0, t213, x0, x36);
				x38 = ia88efc4e3f2d8073(l, lid0, t213, x0, x36);
				let t230 = splat(a2);
				x39 = ie66e47c31f67939d(l, lid0, t213, t5, t230, x36, t52);
				let t231 = splat(5u32);
				x40 = ie66e47c31f67939d(l, lid0, t213, t5, t230, x36, t231);
				x41 = i6466b69ba5a2cf9c(l, lid0, t213, x0, x5, x6, x37, x38);
				let t232: R<1> = R([vcneq_u32(x11[0], t1[0])]);
				x42 = R([vandq_u32(vdupq_n_u32(if x35 == 0u32 { u32::MAX } else { 0 }), t232[0])]);
				let t233: R<1> = R([vceqq_u32(x11[0], t1[0])]);
				let t234 = eq64(x39, x9);
				let t235: R<1> = R([vorrq_u32(t233[0], t234[0])]);
				let mut t236 = Z1;
				let t237: R<1> = R([vandq_u32(t213[0], t235[0])]);
				let t238: R<1> = R([vbicq_u32(t213[0], t235[0])]);
				{
					t236 = R([vbslq_u32(t237[0], t8[0], t236[0])]);
				}
				{
					let mut t239 = Z1;
					let t240: R<1> = R([vandq_u32(t238[0], x42[0])]);
					let t241: R<1> = R([vbicq_u32(t238[0], x42[0])]);
					{
						t239 = R([vbslq_u32(t240[0], t10[0], t239[0])]);
					}
					{
						let t242 = splat(3u32);
						t239 = R([vbslq_u32(t241[0], t242[0], t239[0])]);
					}
					t236 = R([vbslq_u32(t238[0], t239[0], t236[0])]);
				}
				x43 = t236;
				x44 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x45 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x46 = 0u32;
				let mut t243 = t213;
				loop {
					let t244 = splat(x46);
					let t245: R<1> = R([vcltq_u32(t244[0], x41[0])]);
					t243 = R([vandq_u32(t243[0], t245[0])]);
					if !any(&t243) { break; }
					let t246 = splat(x46);
					x47 = i707f797609f85360(l, lid0, t243, x0, x5, x6, x37, x38, t246);
					let t247: R<1> = R([vceqq_u32(x47[0], t1[0])]);
					let t248: R<1> = R([vandq_u32(t243[0], t247[0])]);
					{
						res = R([vbslq_u32(t248[0], t56[0], res[0])]);
						live = R([vbicq_u32(live[0], t248[0])]);
					}
					let t249: R<1> = R([vandq_u32(t243[0], live[0])]);
					if any(&t249) {
						let t250 = cat_w(lo(x47), Z1);
						x49 = ib0360fdc4e1853a7(l, lid0, t249, x0, x5, t250, &mut x48);
						let t251: R<1> = R([vceqq_u32(x49[0], t8[0])]);
						let t252: R<1> = R([vandq_u32(t249[0], t251[0])]);
						{
							res = R([vbslq_u32(t252[0], t56[0], res[0])]);
							live = R([vbicq_u32(live[0], t252[0])]);
						}
						let t253: R<1> = R([vandq_u32(t249[0], live[0])]);
						if any(&t253) {
							let t254: R<1> = R([vceqq_u32(x49[0], t9[0])]);
							let t255: R<1> = R([vandq_u32(t253[0], t254[0])]);
							let mut t256: R<1> = t254;
							if any(&t255) {
								let t257: R<1>;
								let t258 = bits(&t255);
								if t258.count_ones() <= 2 {
									let t259 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
									let t260 = core::mem::transmute::<R<1>, [u32; 8]>(x21);
									let t261 = core::mem::transmute::<R<2>, [u32; 16]>(x48);
									let mut t262 = [0u32; 8];
									let mut t263 = t258;
									while t263 != 0 {
										let j = t263.trailing_zeros() as usize;
										t263 &= t263 - 1;
										let t264 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t259[j], t260[j], ((t261[8 + j] as u64) << 32 | t261[j] as u64) as i64);
										t262[j] = t264;
									}
									t257 = core::mem::transmute::<[u32; 8], R<1>>(t262);
								} else {
									t257 = i942dc814623c258a(l, lid0, t255, x1, x4, x21, x48);
								}
								let t265: R<1> = R([vceqq_u32(t257[0], t1[0])]);
								t256 = R([vbslq_u32(t255[0], t265[0], t256[0])]);
							}
							let t266: R<1> = R([vandq_u32(t253[0], t256[0])]);
							{
								let t267 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x44 = R([vbslq_u32(t266[0], t267[0], x44[0])]);
							}
							let t268 = splat(6u32);
							let t269: R<1> = R([vceqq_u32(x49[0], t268[0])]);
							let t270: R<1> = R([vandq_u32(t253[0], t269[0])]);
							{
								let t271 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x45 = R([vbslq_u32(t270[0], t271[0], x45[0])]);
							}
						}
					}
					let t272: R<1> = R([vandq_u32(t243[0], live[0])]);
					let t273 = x46;
					x46 = x46.wrapping_add(1u32);
					t243 = R([vandq_u32(t243[0], live[0])]);
				}
				let t274: R<1> = R([vandq_u32(t213[0], live[0])]);
				if any(&t274) {
					let t275 = eq64(x39, x9);
					let mut t276 = Z1;
					let t277: R<1> = R([vandq_u32(t274[0], t275[0])]);
					let t278: R<1> = R([vbicq_u32(t274[0], t275[0])]);
					{
						t276 = R([vbslq_u32(t277[0], t1[0], t276[0])]);
					}
					if any(&t278) {
						let t279: R<1>;
						let t280 = bits(&t278);
						if t280.count_ones() <= 2 {
							let t281 = core::mem::transmute::<R<2>, [u32; 16]>(x40);
							let t282 = core::mem::transmute::<R<1>, [u32; 8]>(x41);
							let mut t283 = [0u32; 8];
							let mut t284 = t280;
							while t284 != 0 {
								let j = t284.trailing_zeros() as usize;
								t284 &= t284 - 1;
								let t285 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), x1, ((t281[8 + j] as u64) << 32 | t281[j] as u64) as i64, t282[j]);
								t283[j] = t285;
							}
							t279 = core::mem::transmute::<[u32; 8], R<1>>(t283);
						} else {
							t279 = i21085499b6ed55be(l, lid0, t278, x1, x40, x41);
						}
						t276 = R([vbslq_u32(t278[0], t279[0], t276[0])]);
					}
					x50 = t276;
					x53 = t8;
					let t286 = eq64(x39, x9);
					let t287: R<1> = R([vandq_u32(t274[0], t286[0])]);
					if any(&t287) {
						x54 = t1;
						x55 = 0u32;
						let mut t288 = t287;
						loop {
							let t289: R<1> = R([vceqq_u32(x54[0], t1[0])]);
							let t290: R<1> = R([vandq_u32(vdupq_n_u32(if x55 < 6u32 { u32::MAX } else { 0 }), t289[0])]);
							t288 = R([vandq_u32(t288[0], t290[0])]);
							if !any(&t288) { break; }
							let t291: R<2>;
							let t292 = bits(&t288);
							if t292.count_ones() <= 2 {
								let mut t293 = [0u32; 16];
								let mut t294 = t292;
								while t294 != 0 {
									let j = t294.trailing_zeros() as usize;
									t294 &= t294 - 1;
									let t295 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x55));
									let t296: u64 = t295 as u64;
									t293[j] = t296 as u32;
									t293[8 + j] = (t296 >> 32) as u32;
								}
								t291 = core::mem::transmute::<[u32; 16], R<2>>(t293);
							} else {
								let t297 = i33c18fc931fb820f(l, lid0, t288, x1, 7u32.wrapping_add(x55));
								t291 = splat64(t297 as u64);
							}
							let t298 = ne64(t291, splat64(0i64 as u64));
							let t299: R<1> = R([vandq_u32(t288[0], t298[0])]);
							let mut t300: R<1> = t298;
							if any(&t299) {
								let t301: R<2>;
								let t302 = bits(&t299);
								if t302.count_ones() <= 2 {
									let mut t303 = [0u32; 16];
									let mut t304 = t302;
									while t304 != 0 {
										let j = t304.trailing_zeros() as usize;
										t304 &= t304 - 1;
										let t305 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x55));
										let t306: u64 = t305 as u64;
										t303[j] = t306 as u32;
										t303[8 + j] = (t306 >> 32) as u32;
									}
									t301 = core::mem::transmute::<[u32; 16], R<2>>(t303);
								} else {
									let t307 = i33c18fc931fb820f(l, lid0, t299, x1, 7u32.wrapping_add(x55));
									t301 = splat64(t307 as u64);
								}
								let t308 = eq64(t301, x40);
								t300 = R([vbslq_u32(t299[0], t308[0], t300[0])]);
							}
							let t309: R<1> = R([vandq_u32(t288[0], t300[0])]);
							{
								let t310 = splat(x55);
								x54 = R([vbslq_u32(t309[0], t310[0], x54[0])]);
							}
							let t311: R<1> = R([vandq_u32(t288[0], live[0])]);
							let t312 = x55;
							x55 = x55.wrapping_add(1u32);
						}
						let t313: R<1> = R([vceqq_u32(x54[0], t1[0])]);
						let t314: R<1> = R([vandq_u32(t287[0], t313[0])]);
						{
							let t315 = splat(7u32);
							res = R([vbslq_u32(t314[0], t315[0], res[0])]);
							live = R([vbicq_u32(live[0], t314[0])]);
						}
						let t316: R<1> = R([vandq_u32(t287[0], live[0])]);
						if any(&t316) {
							let t317: R<1> = R([vorrq_u32(x44[0], x45[0])]);
							let t318: R<1> = R([vandq_u32(t316[0], t317[0])]);
							{
								res = R([vbslq_u32(t318[0], t231[0], res[0])]);
								live = R([vbicq_u32(live[0], t318[0])]);
							}
							let t319: R<1> = R([vandq_u32(t316[0], live[0])]);
							if any(&t319) {
								x51 = R([vbslq_u32(t319[0], t231[0], x51[0])]);
								x52 = R([vbslq_u32(t319[0], x54[0], x52[0])]);
							}
						}
					}
					let t320: R<1> = R([vbicq_u32(t274[0], t286[0])]);
					if any(&t320) {
						let t321 = eq64(x39, x10);
						let t322: R<1> = R([vandq_u32(t320[0], t321[0])]);
						if any(&t322) {
							let t323: R<1> = R([vmvnq_u32(x42[0])]);
							let t324: R<1> = R([vandq_u32(t323[0], x44[0])]);
							let t325: R<1> = R([vandq_u32(t322[0], t324[0])]);
							{
								res = R([vbslq_u32(t325[0], t52[0], res[0])]);
								live = R([vbicq_u32(live[0], t325[0])]);
							}
							let t326: R<1> = R([vandq_u32(t322[0], live[0])]);
							if any(&t326) {
								let mut t327 = Z1;
								let t328: R<1> = R([vandq_u32(t326[0], x42[0])]);
								let t329: R<1> = R([vbicq_u32(t326[0], x42[0])]);
								{
									t327 = R([vbslq_u32(t328[0], t9[0], t327[0])]);
								}
								{
									t327 = R([vbslq_u32(t329[0], t52[0], t327[0])]);
								}
								x51 = R([vbslq_u32(t326[0], t327[0], x51[0])]);
								let t330: R<1> = R([vceqq_u32(x50[0], t1[0])]);
								let mut t331 = Z1;
								let t332: R<1> = R([vandq_u32(t326[0], t330[0])]);
								let t333: R<1> = R([vbicq_u32(t326[0], t330[0])]);
								{
									let t334 = splat(255u32);
									t331 = R([vbslq_u32(t332[0], t334[0], t331[0])]);
								}
								{
									t331 = R([vbslq_u32(t333[0], x50[0], t331[0])]);
								}
								x52 = R([vbslq_u32(t326[0], t331[0], x52[0])]);
								x53 = R([vbslq_u32(t326[0], t9[0], x53[0])]);
							}
						}
						let t335: R<1> = R([vbicq_u32(t320[0], t321[0])]);
						if any(&t335) {
							let t336: R<1> = R([vandq_u32(x44[0], x24[0])]);
							let t337: R<1> = R([vorrq_u32(x42[0], t336[0])]);
							let mut t338 = Z1;
							let t339: R<1> = R([vandq_u32(t335[0], t337[0])]);
							let t340: R<1> = R([vbicq_u32(t335[0], t337[0])]);
							{
								t338 = R([vbslq_u32(t339[0], t9[0], t338[0])]);
							}
							{
								let mut t341 = Z1;
								let t342: R<1> = R([vandq_u32(t340[0], x44[0])]);
								let t343: R<1> = R([vbicq_u32(t340[0], x44[0])]);
								{
									t341 = R([vbslq_u32(t342[0], t10[0], t341[0])]);
								}
								{
									let t344 = splat(3u32);
									t341 = R([vbslq_u32(t343[0], t344[0], t341[0])]);
								}
								t338 = R([vbslq_u32(t340[0], t341[0], t338[0])]);
							}
							x51 = R([vbslq_u32(t335[0], t338[0], x51[0])]);
							let t345: R<1> = R([vceqq_u32(x50[0], t1[0])]);
							let mut t346 = Z1;
							let t347: R<1> = R([vandq_u32(t335[0], t345[0])]);
							let t348: R<1> = R([vbicq_u32(t335[0], t345[0])]);
							{
								let t349 = splat(255u32);
								t346 = R([vbslq_u32(t347[0], t349[0], t346[0])]);
							}
							{
								t346 = R([vbslq_u32(t348[0], x50[0], t346[0])]);
							}
							x52 = R([vbslq_u32(t335[0], t346[0], x52[0])]);
						}
					}
					let t350: R<1> = R([vandq_u32(t274[0], live[0])]);
					if any(&t350) {
						x56 = t1;
						x57 = splat(255u32);
						let t351: R<1> = R([vceqq_u32(x51[0], t9[0])]);
						let t352: R<1> = R([vceqq_u32(x51[0], t10[0])]);
						let t353: R<1> = R([vorrq_u32(t351[0], t352[0])]);
						let t354: R<1> = R([vandq_u32(t350[0], t353[0])]);
						if any(&t354) {
							let t355: R<1> = R([vceqq_u32(x50[0], t1[0])]);
							let mut t356 = Z1;
							let t357: R<1> = R([vandq_u32(t354[0], t355[0])]);
							let t358: R<1> = R([vbicq_u32(t354[0], t355[0])]);
							{
								t356 = R([vbslq_u32(t357[0], t1[0], t356[0])]);
							}
							if any(&t358) {
								let t359: R<1>;
								let t360 = bits(&t358);
								if t360.count_ones() <= 2 {
									let t361 = core::mem::transmute::<R<1>, [u32; 8]>(x50);
									let mut t362 = [0u32; 8];
									let mut t363 = t360;
									while t363 != 0 {
										let j = t363.trailing_zeros() as usize;
										t363 &= t363 - 1;
										let t364 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t361[j]);
										t362[j] = t364;
									}
									t359 = core::mem::transmute::<[u32; 8], R<1>>(t362);
								} else {
									t359 = i353605ab1b6da8e1(l, lid0, t358, x50);
								}
								t356 = R([vbslq_u32(t358[0], t359[0], t356[0])]);
							}
							x58 = t356;
							x59 = t1;
							let t365: R<1> = R([vcneq_u32(x58[0], t1[0])]);
							let t366: R<1> = R([vandq_u32(t354[0], t365[0])]);
							if any(&t366) {
								x60 = i707f797609f85360(l, lid0, t366, x0, x5, x6, x37, x38, x58);
								let t367: R<1> = R([vcneq_u32(x60[0], t1[0])]);
								let t368: R<1> = R([vandq_u32(t366[0], t367[0])]);
								let mut t369: R<1> = t367;
								if any(&t368) {
									let t370 = cat_w(lo(x60), Z1);
									let t371 = ib0360fdc4e1853a7(l, lid0, t368, x0, x5, t370, &mut x61);
									let t372: R<1> = R([vceqq_u32(t371[0], t9[0])]);
									t369 = R([vbslq_u32(t368[0], t372[0], t369[0])]);
								}
								let t373: R<1> = R([vandq_u32(t366[0], t369[0])]);
								if any(&t373) {
									let t374: R<1>;
									let t375 = bits(&t373);
									if t375.count_ones() <= 2 {
										let t376 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
										let t377 = core::mem::transmute::<R<1>, [u32; 8]>(x21);
										let t378 = core::mem::transmute::<R<2>, [u32; 16]>(x61);
										let mut t379 = [0u32; 8];
										let mut t380 = t375;
										while t380 != 0 {
											let j = t380.trailing_zeros() as usize;
											t380 &= t380 - 1;
											let t381 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t376[j], t377[j], ((t378[8 + j] as u64) << 32 | t378[j] as u64) as i64);
											t379[j] = t381;
										}
										t374 = core::mem::transmute::<[u32; 8], R<1>>(t379);
									} else {
										t374 = i942dc814623c258a(l, lid0, t373, x1, x4, x21, x61);
									}
									x62 = t374;
									let t382: R<1> = R([vcneq_u32(x62[0], t1[0])]);
									let t383: R<1> = R([vandq_u32(t373[0], t382[0])]);
									if any(&t383) {
										let t384: R<1> = R([vaddq_u32(x62[0], t9[0])]);
										let t385: R<1> = R([vmulq_u32(t52[0], t384[0])]);
										let t386: R<1> = R([vaddq_u32(x4[0], t385[0])]);
										let t387 = ix_on(t383, t386);
										x63 = ld_u32(x1 as *const u8, t387, 1);
										let t388: R<1>;
										let t389 = bits(&t383);
										if t389.count_ones() <= 2 {
											let t390 = core::mem::transmute::<R<1>, [u32; 8]>(x63);
											let mut t391 = [0u32; 8];
											let mut t392 = t389;
											while t392 != 0 {
												let j = t392.trailing_zeros() as usize;
												t392 &= t392 - 1;
												let t393 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t390[j]);
												t391[j] = t393;
											}
											t388 = core::mem::transmute::<[u32; 8], R<1>>(t391);
										} else {
											t388 = i417e6678c131dda1(l, lid0, t383, x63);
										}
										let t394 = splat(6u32);
										let t395: R<1> = R([vcltq_u32(t388[0], t394[0])]);
										let t396: R<1> = R([vandq_u32(t383[0], t395[0])]);
										let mut t397: R<1> = t395;
										if any(&t396) {
											let t398: R<1>;
											let t399 = bits(&t396);
											if t399.count_ones() <= 2 {
												let t400 = core::mem::transmute::<R<1>, [u32; 8]>(x63);
												let mut t401 = [0u32; 8];
												let mut t402 = t399;
												while t402 != 0 {
													let j = t402.trailing_zeros() as usize;
													t402 &= t402 - 1;
													let t403 = iacc2235152d60125(l, lid0, splat(u32::MAX), t400[j]);
													t401[j] = t403;
												}
												t398 = core::mem::transmute::<[u32; 8], R<1>>(t401);
											} else {
												t398 = i8befe95a94bef25a(l, lid0, t396, x63);
											}
											let t404: R<1>;
											let t405 = bits(&t396);
											if t405.count_ones() <= 2 {
												let t406 = core::mem::transmute::<R<1>, [u32; 8]>(x63);
												let mut t407 = [0u32; 8];
												let mut t408 = t405;
												while t408 != 0 {
													let j = t408.trailing_zeros() as usize;
													t408 &= t408 - 1;
													let t409 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t406[j]);
													t407[j] = t409;
												}
												t404 = core::mem::transmute::<[u32; 8], R<1>>(t407);
											} else {
												t404 = i417e6678c131dda1(l, lid0, t396, x63);
											}
											let t410: R<1>;
											let t411 = bits(&t396);
											if t411.count_ones() <= 2 {
												let t412 = core::mem::transmute::<R<1>, [u32; 8]>(t404);
												let mut t413 = [0u32; 8];
												let mut t414 = t411;
												while t414 != 0 {
													let j = t414.trailing_zeros() as usize;
													t414 &= t414 - 1;
													let t415 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t412[j]);
													t413[j] = t415;
												}
												t410 = core::mem::transmute::<[u32; 8], R<1>>(t413);
											} else {
												t410 = i353605ab1b6da8e1(l, lid0, t396, t404);
											}
											let t416: R<1> = R([vceqq_u32(t398[0], t410[0])]);
											t397 = R([vbslq_u32(t396[0], t416[0], t397[0])]);
										}
										let t417: R<1> = R([vandq_u32(t383[0], t397[0])]);
										{
											x59 = R([vbslq_u32(t417[0], x63[0], x59[0])]);
										}
									}
								}
							}
							let t418: R<1> = R([vcneq_u32(x59[0], t1[0])]);
							let t419: R<1> = R([vandq_u32(t354[0], t418[0])]);
							{
								let t420: R<1>;
								let t421 = bits(&t419);
								if t421.count_ones() <= 2 {
									let t422 = core::mem::transmute::<R<1>, [u32; 8]>(x59);
									let mut t423 = [0u32; 8];
									let mut t424 = t421;
									while t424 != 0 {
										let j = t424.trailing_zeros() as usize;
										t424 &= t424 - 1;
										let t425 = i7e6f951f51af87ab(l, lid0, splat(u32::MAX), t422[j]);
										t423[j] = t425;
									}
									t420 = core::mem::transmute::<[u32; 8], R<1>>(t423);
								} else {
									t420 = iede3aa064b7dd162(l, lid0, t419, x59);
								}
								x57 = R([vbslq_u32(t419[0], t420[0], x57[0])]);
							}
							let t426: R<1> = R([vbicq_u32(t354[0], t418[0])]);
							{
								let t427 = splat(6u32);
								let t428: R<1> = R([vceqq_u32(x50[0], t427[0])]);
								let t429: R<1> = R([vandq_u32(x8[0], t428[0])]);
								let t430: R<1> = R([vmvnq_u32(t429[0])]);
								let t431: R<1> = R([vorrq_u32(t430[0], x42[0])]);
								let t432: R<1> = R([vandq_u32(t426[0], t431[0])]);
								{
									x56 = R([vbslq_u32(t432[0], x22[0], x56[0])]);
									x57 = R([vbslq_u32(t432[0], x22[0], x57[0])]);
									let t433 = x22;
									x22 = R([vsubq_u32(x22[0], t432[0])]);
								}
							}
						}
						let t434: R<1> = R([vmulq_u32(t52[0], x21[0])]);
						let t435: R<1> = R([vaddq_u32(x4[0], t434[0])]);
						let t436 = words1(t435);
						stj_u32(t350, x51, |j| (x1 as *mut u8).add(t436[j] as usize * 1));
						let t437: R<1> = R([x40[0]]);
						let t438: R<1> = R([vaddq_u32(x21[0], t9[0])]);
						let t439: R<1> = R([vmulq_u32(t52[0], t438[0])]);
						let t440: R<1> = R([vaddq_u32(x4[0], t439[0])]);
						let t441 = words1(t440);
						stj_u32(t350, t437, |j| (x1 as *mut u8).add(t441[j] as usize * 1));
						let t442: R<1> = R([vaddq_u32(x21[0], t10[0])]);
						let t443: R<1> = R([vmulq_u32(t52[0], t442[0])]);
						let t444: R<1> = R([vaddq_u32(x4[0], t443[0])]);
						let t445 = words1(t444);
						stj_u32(t350, x41, |j| (x1 as *mut u8).add(t445[j] as usize * 1));
						let t446: R<1> = R([vshlq_u32(x43[0], vdupq_n_s32((8u32 & 31) as i32))]);
						let t447: R<1> = R([vorrq_u32(x52[0], t446[0])]);
						let t448: R<1> = R([vshlq_u32(x53[0], vdupq_n_s32((16u32 & 31) as i32))]);
						let t449: R<1> = R([vorrq_u32(t447[0], t448[0])]);
						let t450 = splat(3u32);
						let t451: R<1> = R([vaddq_u32(x21[0], t450[0])]);
						let t452: R<1> = R([vmulq_u32(t52[0], t451[0])]);
						let t453: R<1> = R([vaddq_u32(x4[0], t452[0])]);
						let t454 = words1(t453);
						stj_u32(t350, t449, |j| (x1 as *mut u8).add(t454[j] as usize * 1));
						let t455: R<1> = R([x37[0]]);
						let t456: R<1> = R([vaddq_u32(x21[0], t52[0])]);
						let t457: R<1> = R([vmulq_u32(t52[0], t456[0])]);
						let t458: R<1> = R([vaddq_u32(x4[0], t457[0])]);
						let t459 = words1(t458);
						stj_u32(t350, t455, |j| (x1 as *mut u8).add(t459[j] as usize * 1));
						let t460: R<1> = R([x38[0]]);
						let t461: R<1> = R([vaddq_u32(x21[0], t231[0])]);
						let t462: R<1> = R([vmulq_u32(t52[0], t461[0])]);
						let t463: R<1> = R([vaddq_u32(x4[0], t462[0])]);
						let t464 = words1(t463);
						stj_u32(t350, t460, |j| (x1 as *mut u8).add(t464[j] as usize * 1));
						let t465 = splat(6u32);
						let t466: R<1> = R([vaddq_u32(x21[0], t465[0])]);
						let t467: R<1> = R([vmulq_u32(t52[0], t466[0])]);
						let t468: R<1> = R([vaddq_u32(x4[0], t467[0])]);
						let t469 = words1(t468);
						stj_u32(t350, x56, |j| (x1 as *mut u8).add(t469[j] as usize * 1));
						x64 = t8;
						x65 = 0u32;
						let mut t470 = t350;
						loop {
							let t471 = splat(x65);
							let t472: R<1> = R([vcltq_u32(t471[0], x41[0])]);
							t470 = R([vandq_u32(t470[0], t472[0])]);
							if !any(&t470) { break; }
							let t473 = splat(x65);
							x66 = i707f797609f85360(l, lid0, t470, x0, x5, x6, x37, x38, t473);
							let t474 = cat_w(lo(x66), Z1);
							x68 = ib0360fdc4e1853a7(l, lid0, t470, x0, x5, t474, &mut x67);
							x69 = t8;
							let t475: R<1> = R([vaddq_u32(x21[0], t56[0])]);
							let t476 = splat(4u32.wrapping_mul(x65));
							x70 = R([vaddq_u32(t475[0], t476[0])]);
							let t477: R<1> = R([vmulq_u32(t52[0], x70[0])]);
							let t478: R<1> = R([vaddq_u32(x4[0], t477[0])]);
							let t479 = words1(t478);
							stj_u32(t470, t8, |j| (x1 as *mut u8).add(t479[j] as usize * 1));
							let t480: R<1> = R([vceqq_u32(x68[0], t9[0])]);
							let t481: R<1> = R([vandq_u32(t470[0], t480[0])]);
							if any(&t481) {
								let t482: R<1>;
								let t483 = bits(&t481);
								if t483.count_ones() <= 2 {
									let t484 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
									let t485 = core::mem::transmute::<R<1>, [u32; 8]>(x70);
									let t486 = core::mem::transmute::<R<2>, [u32; 16]>(x67);
									let mut t487 = [0u32; 8];
									let mut t488 = t483;
									while t488 != 0 {
										let j = t488.trailing_zeros() as usize;
										t488 &= t488 - 1;
										let t489 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t484[j], t485[j], ((t486[8 + j] as u64) << 32 | t486[j] as u64) as i64);
										t487[j] = t489;
									}
									t482 = core::mem::transmute::<[u32; 8], R<1>>(t487);
								} else {
									t482 = i942dc814623c258a(l, lid0, t481, x1, x4, x70, x67);
								}
								x71 = t482;
								let t490: R<1> = R([vcneq_u32(x71[0], t1[0])]);
								let t491: R<1> = R([vcgeq_u32(x71[0], x21[0])]);
								let t492: R<1> = R([vandq_u32(t490[0], t491[0])]);
								let t493: R<1> = R([vandq_u32(t481[0], t492[0])]);
								if any(&t493) {
									x68 = R([vbslq_u32(t493[0], t450[0], x68[0])]);
									let t494: R<1> = R([vaddq_u32(x71[0], t9[0])]);
									let t495: R<1> = R([vmulq_u32(t52[0], t494[0])]);
									let t496: R<1> = R([vaddq_u32(x4[0], t495[0])]);
									let t497 = ix_on(t493, t496);
									let t498 = ld_u32(x1 as *const u8, t497, 1);
									x69 = R([vbslq_u32(t493[0], t498[0], x69[0])]);
								}
								let t499: R<1> = R([vbicq_u32(t481[0], t492[0])]);
								if any(&t499) {
									let t500: R<1> = R([vcneq_u32(x71[0], t1[0])]);
									let t501: R<1> = R([vandq_u32(t499[0], t500[0])]);
									if any(&t501) {
										x68 = R([vbslq_u32(t501[0], t10[0], x68[0])]);
										let t502: R<1> = R([vaddq_u32(x71[0], t9[0])]);
										let t503: R<1> = R([vmulq_u32(t52[0], t502[0])]);
										let t504: R<1> = R([vaddq_u32(x4[0], t503[0])]);
										let t505 = ix_on(t501, t504);
										let t506 = ld_u32(x1 as *const u8, t505, 1);
										x69 = R([vbslq_u32(t501[0], t506[0], x69[0])]);
									}
									let t507: R<1> = R([vbicq_u32(t499[0], t500[0])]);
									{
										let t508: R<1> = R([vcneq_u32(x50[0], t1[0])]);
										let t509: R<1> = R([vandq_u32(x8[0], t508[0])]);
										let t510 = splat(if x65 == 0u32 { u32::MAX } else { 0 });
										let t511: R<1> = R([vandq_u32(t509[0], t510[0])]);
										let t512: R<1> = R([vandq_u32(t507[0], t511[0])]);
										{
											let t513: R<1>;
											let t514 = bits(&t512);
											if t514.count_ones() <= 2 {
												let mut t515 = [0u32; 8];
												let mut t516 = t514;
												while t516 != 0 {
													let j = t516.trailing_zeros() as usize;
													t516 &= t516 - 1;
													let t517 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
													t515[j] = t517;
												}
												t513 = core::mem::transmute::<[u32; 8], R<1>>(t515);
											} else {
												let t518 = ia74b283322bfa4b0(l, lid0, t512, 255u32, 255u32, 0u32);
												t513 = splat(t518);
											}
											x69 = R([vbslq_u32(t512[0], t513[0], x69[0])]);
										}
										let t519: R<1> = R([vbicq_u32(t507[0], t511[0])]);
										{
											let t520: R<1> = R([vceqq_u32(x50[0], t1[0])]);
											let mut t521 = Z1;
											let t522: R<1> = R([vandq_u32(t519[0], t520[0])]);
											let t523: R<1> = R([vbicq_u32(t519[0], t520[0])]);
											{
												let t524 = splat(254u32);
												t521 = R([vbslq_u32(t522[0], t524[0], t521[0])]);
											}
											{
												t521 = R([vbslq_u32(t523[0], x50[0], t521[0])]);
											}
											let t525: R<1>;
											let t526 = bits(&t519);
											if t526.count_ones() <= 2 {
												let t527 = core::mem::transmute::<R<1>, [u32; 8]>(x57);
												let t528 = core::mem::transmute::<R<1>, [u32; 8]>(t521);
												let mut t529 = [0u32; 8];
												let mut t530 = t526;
												while t530 != 0 {
													let j = t530.trailing_zeros() as usize;
													t530 &= t530 - 1;
													let t531 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), t527[j], t528[j], x65);
													t529[j] = t531;
												}
												t525 = core::mem::transmute::<[u32; 8], R<1>>(t529);
											} else {
												t525 = i0ccbb6aa19eaf48c(l, lid0, t519, x57, t521, x65);
											}
											x69 = R([vbslq_u32(t519[0], t525[0], x69[0])]);
										}
									}
								}
							}
							let t532: R<1> = R([vceqq_u32(x68[0], t10[0])]);
							let t533: R<1> = R([vceqq_u32(x68[0], t52[0])]);
							let t534: R<1> = R([vorrq_u32(t532[0], t533[0])]);
							let t535: R<1> = R([vceqq_u32(x68[0], t231[0])]);
							let t536: R<1> = R([vorrq_u32(t534[0], t535[0])]);
							let t537: R<1> = R([vandq_u32(t470[0], t536[0])]);
							{
								let t538 = splat(1u32.wrapping_shl(x65 as u32));
								let t539: R<1> = R([vorrq_u32(x64[0], t538[0])]);
								x64 = R([vbslq_u32(t537[0], t539[0], x64[0])]);
							}
							let t540: R<1> = R([vmulq_u32(t52[0], x70[0])]);
							let t541: R<1> = R([vaddq_u32(x4[0], t540[0])]);
							let t542 = words1(t541);
							stj_u32(t470, x68, |j| (x1 as *mut u8).add(t542[j] as usize * 1));
							let t543: R<1> = R([vaddq_u32(x70[0], t9[0])]);
							let t544: R<1> = R([vmulq_u32(t52[0], t543[0])]);
							let t545: R<1> = R([vaddq_u32(x4[0], t544[0])]);
							let t546 = words1(t545);
							stj_u32(t470, x69, |j| (x1 as *mut u8).add(t546[j] as usize * 1));
							let t547: R<1> = R([x67[0]]);
							let t548: R<1> = R([vaddq_u32(x70[0], t10[0])]);
							let t549: R<1> = R([vmulq_u32(t52[0], t548[0])]);
							let t550: R<1> = R([vaddq_u32(x4[0], t549[0])]);
							let t551 = words1(t550);
							stj_u32(t470, t547, |j| (x1 as *mut u8).add(t551[j] as usize * 1));
							let t552 = shr64(x67, 32u64 as u32);
							let t553: R<1> = R([t552[0]]);
							let t554: R<1> = R([vaddq_u32(x70[0], t450[0])]);
							let t555: R<1> = R([vmulq_u32(t52[0], t554[0])]);
							let t556: R<1> = R([vaddq_u32(x4[0], t555[0])]);
							let t557 = words1(t556);
							stj_u32(t470, t553, |j| (x1 as *mut u8).add(t557[j] as usize * 1));
							let t558: R<1> = R([vandq_u32(t470[0], live[0])]);
							let t559 = x65;
							x65 = x65.wrapping_add(1u32);
						}
						let t560 = splat(7u32);
						let t561: R<1> = R([vaddq_u32(x21[0], t560[0])]);
						let t562: R<1> = R([vmulq_u32(t52[0], t561[0])]);
						let t563: R<1> = R([vaddq_u32(x4[0], t562[0])]);
						let t564 = words1(t563);
						stj_u32(t350, x64, |j| (x1 as *mut u8).add(t564[j] as usize * 1));
						let t565: R<1> = R([vmulq_u32(t52[0], x41[0])]);
						let t566: R<1> = R([vaddq_u32(t56[0], t565[0])]);
						let t567: R<1> = R([vaddq_u32(x21[0], t566[0])]);
						x21 = R([vbslq_u32(t350[0], t567[0], x21[0])]);
						let t568 = ne64(x39, x9);
						let t569: R<1> = R([vandq_u32(t350[0], t568[0])]);
						{
							let t570 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							x24 = R([vbslq_u32(t569[0], t570[0], x24[0])]);
						}
					}
				}
				let t571: R<1> = R([vandq_u32(t213[0], live[0])]);
				let t572 = x35;
				x35 = x35.wrapping_add(1u32);
				t213 = R([vandq_u32(t213[0], live[0])]);
			}
			if any(&live) {
				let t573: R<1> = R([vandq_u32(live[0], x19[0])]);
				if any(&t573) {
					let t574: R<1> = R([vmulq_u32(t52[0], x21[0])]);
					let t575: R<1> = R([vaddq_u32(x4[0], t574[0])]);
					let t576 = words1(t575);
					stj_u32(t573, t56, |j| (x1 as *mut u8).add(t576[j] as usize * 1));
					let t577: R<1> = R([x7[0]]);
					let t578: R<1> = R([vaddq_u32(x21[0], t9[0])]);
					let t579: R<1> = R([vmulq_u32(t52[0], t578[0])]);
					let t580: R<1> = R([vaddq_u32(x4[0], t579[0])]);
					let t581 = words1(t580);
					stj_u32(t573, t577, |j| (x1 as *mut u8).add(t581[j] as usize * 1));
					let t582: R<1> = R([vaddq_u32(x21[0], t10[0])]);
					let t583: R<1> = R([vmulq_u32(t52[0], t582[0])]);
					let t584: R<1> = R([vaddq_u32(x4[0], t583[0])]);
					let t585 = words1(t584);
					stj_u32(t573, t8, |j| (x1 as *mut u8).add(t585[j] as usize * 1));
					let t586 = splat(3u32);
					let t587: R<1> = R([vaddq_u32(x21[0], t586[0])]);
					let t588: R<1> = R([vmulq_u32(t52[0], t587[0])]);
					let t589: R<1> = R([vaddq_u32(x4[0], t588[0])]);
					let t590 = splat(255u32);
					let t591 = words1(t589);
					stj_u32(t573, t590, |j| (x1 as *mut u8).add(t591[j] as usize * 1));
					let t592: R<1> = R([vaddq_u32(x21[0], t52[0])]);
					let t593: R<1> = R([vmulq_u32(t52[0], t592[0])]);
					let t594: R<1> = R([vaddq_u32(x4[0], t593[0])]);
					let t595 = words1(t594);
					stj_u32(t573, t1, |j| (x1 as *mut u8).add(t595[j] as usize * 1));
					let t596 = splat(5u32);
					let t597: R<1> = R([vaddq_u32(x21[0], t596[0])]);
					let t598: R<1> = R([vmulq_u32(t52[0], t597[0])]);
					let t599: R<1> = R([vaddq_u32(x4[0], t598[0])]);
					let t600 = words1(t599);
					stj_u32(t573, t1, |j| (x1 as *mut u8).add(t600[j] as usize * 1));
					let t601 = splat(6u32);
					let t602: R<1> = R([vaddq_u32(x21[0], t601[0])]);
					let t603: R<1> = R([vmulq_u32(t52[0], t602[0])]);
					let t604: R<1> = R([vaddq_u32(x4[0], t603[0])]);
					let t605 = words1(t604);
					stj_u32(t573, t1, |j| (x1 as *mut u8).add(t605[j] as usize * 1));
					let t606 = splat(7u32);
					let t607: R<1> = R([vaddq_u32(x21[0], t606[0])]);
					let t608: R<1> = R([vmulq_u32(t52[0], t607[0])]);
					let t609: R<1> = R([vaddq_u32(x4[0], t608[0])]);
					let t610 = words1(t609);
					stj_u32(t573, t8, |j| (x1 as *mut u8).add(t610[j] as usize * 1));
					let t611: R<1> = R([vaddq_u32(x4[0], t82[0])]);
					let t612 = words1(t611);
					stj_u32(t573, x22, |j| (x1 as *mut u8).add(t612[j] as usize * 1));
					res = R([vbslq_u32(t573[0], t8[0], res[0])]);
					live = R([vbicq_u32(live[0], t573[0])]);
				}
				if any(&live) {
					let t613: R<1> = R([vmulq_u32(t52[0], x21[0])]);
					let t614: R<1> = R([vaddq_u32(x4[0], t613[0])]);
					let t615 = splat(6u32);
					let t616 = words1(t614);
					stj_u32(live, t615, |j| (x1 as *mut u8).add(t616[j] as usize * 1));
					let t617: R<1> = R([x7[0]]);
					let t618: R<1> = R([vaddq_u32(x21[0], t9[0])]);
					let t619: R<1> = R([vmulq_u32(t52[0], t618[0])]);
					let t620: R<1> = R([vaddq_u32(x4[0], t619[0])]);
					let t621 = words1(t620);
					stj_u32(live, t617, |j| (x1 as *mut u8).add(t621[j] as usize * 1));
					let t622: R<1> = R([vaddq_u32(x21[0], t10[0])]);
					let t623: R<1> = R([vmulq_u32(t52[0], t622[0])]);
					let t624: R<1> = R([vaddq_u32(x4[0], t623[0])]);
					let t625 = words1(t624);
					stj_u32(live, x20, |j| (x1 as *mut u8).add(t625[j] as usize * 1));
					let t626 = splat(3u32);
					let t627: R<1> = R([vaddq_u32(x21[0], t626[0])]);
					let t628: R<1> = R([vmulq_u32(t52[0], t627[0])]);
					let t629: R<1> = R([vaddq_u32(x4[0], t628[0])]);
					let t630 = splat(255u32);
					let t631 = words1(t629);
					stj_u32(live, t630, |j| (x1 as *mut u8).add(t631[j] as usize * 1));
					let t632: R<1> = R([vaddq_u32(x21[0], t52[0])]);
					let t633: R<1> = R([vmulq_u32(t52[0], t632[0])]);
					let t634: R<1> = R([vaddq_u32(x4[0], t633[0])]);
					let t635 = words1(t634);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t635[j] as usize * 1));
					let t636 = splat(5u32);
					let t637: R<1> = R([vaddq_u32(x21[0], t636[0])]);
					let t638: R<1> = R([vmulq_u32(t52[0], t637[0])]);
					let t639: R<1> = R([vaddq_u32(x4[0], t638[0])]);
					let t640 = words1(t639);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t640[j] as usize * 1));
					let t641: R<1> = R([vaddq_u32(x21[0], t615[0])]);
					let t642: R<1> = R([vmulq_u32(t52[0], t641[0])]);
					let t643: R<1> = R([vaddq_u32(x4[0], t642[0])]);
					let t644 = words1(t643);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t644[j] as usize * 1));
					x72 = t8;
					x73 = 0u32;
					let mut t645 = live;
					loop {
						let t646 = splat(x73);
						let t647: R<1> = R([vcltq_u32(t646[0], x20[0])]);
						t645 = R([vandq_u32(t645[0], t647[0])]);
						if !any(&t645) { break; }
						let t648 = splat64(((-1i32) as i64) as u64);
						let t649 = splat64(((-1i32) as i64) as u64);
						let t650 = splat(x73);
						x74 = i707f797609f85360(l, lid0, t645, x0, x5, x6, t648, t649, t650);
						let t651: R<1> = R([vceqq_u32(x74[0], t1[0])]);
						let t652: R<1> = R([vandq_u32(t645[0], t651[0])]);
						{
							res = R([vbslq_u32(t652[0], t56[0], res[0])]);
							live = R([vbicq_u32(live[0], t652[0])]);
						}
						let t653: R<1> = R([vandq_u32(t645[0], live[0])]);
						if any(&t653) {
							let t654 = cat_w(lo(x74), Z1);
							x76 = ib0360fdc4e1853a7(l, lid0, t653, x0, x5, t654, &mut x75);
							x77 = t8;
							let t655: R<1> = R([vaddq_u32(x21[0], t56[0])]);
							let t656 = splat(4u32.wrapping_mul(x73));
							x78 = R([vaddq_u32(t655[0], t656[0])]);
							let t657: R<1> = R([vceqq_u32(x76[0], t9[0])]);
							let t658: R<1> = R([vandq_u32(t653[0], t657[0])]);
							if any(&t658) {
								let t659: R<1>;
								let t660 = bits(&t658);
								if t660.count_ones() <= 2 {
									let t661 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
									let t662 = core::mem::transmute::<R<1>, [u32; 8]>(x21);
									let t663 = core::mem::transmute::<R<2>, [u32; 16]>(x75);
									let mut t664 = [0u32; 8];
									let mut t665 = t660;
									while t665 != 0 {
										let j = t665.trailing_zeros() as usize;
										t665 &= t665 - 1;
										let t666 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t661[j], t662[j], ((t663[8 + j] as u64) << 32 | t663[j] as u64) as i64);
										t664[j] = t666;
									}
									t659 = core::mem::transmute::<[u32; 8], R<1>>(t664);
								} else {
									t659 = i942dc814623c258a(l, lid0, t658, x1, x4, x21, x75);
								}
								x79 = t659;
								let t667: R<1> = R([vceqq_u32(x79[0], t1[0])]);
								let t668: R<1> = R([vandq_u32(t658[0], t667[0])]);
								{
									res = R([vbslq_u32(t668[0], t615[0], res[0])]);
									live = R([vbicq_u32(live[0], t668[0])]);
								}
								let t669: R<1> = R([vandq_u32(t658[0], live[0])]);
								if any(&t669) {
									x76 = R([vbslq_u32(t669[0], t10[0], x76[0])]);
									let t670: R<1> = R([vaddq_u32(x79[0], t9[0])]);
									let t671: R<1> = R([vmulq_u32(t52[0], t670[0])]);
									let t672: R<1> = R([vaddq_u32(x4[0], t671[0])]);
									let t673 = ix_on(t669, t672);
									let t674 = ld_u32(x1 as *const u8, t673, 1);
									x77 = R([vbslq_u32(t669[0], t674[0], x77[0])]);
								}
							}
							let t675: R<1> = R([vbicq_u32(t653[0], t657[0])]);
							if any(&t675) {
								let t676: R<1> = R([vceqq_u32(x76[0], t615[0])]);
								let t677: R<1> = R([vandq_u32(t675[0], t676[0])]);
								{
									res = R([vbslq_u32(t677[0], t615[0], res[0])]);
									live = R([vbicq_u32(live[0], t677[0])]);
								}
								let t678: R<1> = R([vbicq_u32(t675[0], t676[0])]);
								if any(&t678) {
									let t679: R<1> = R([vceqq_u32(x76[0], t8[0])]);
									let t680: R<1> = R([vandq_u32(t678[0], t679[0])]);
									{
										res = R([vbslq_u32(t680[0], t56[0], res[0])]);
										live = R([vbicq_u32(live[0], t680[0])]);
									}
								}
							}
							let t681: R<1> = R([vandq_u32(t653[0], live[0])]);
							if any(&t681) {
								let t682 = splat(1u32.wrapping_shl(x73 as u32));
								let t683: R<1> = R([vorrq_u32(x72[0], t682[0])]);
								x72 = R([vbslq_u32(t681[0], t683[0], x72[0])]);
								let t684: R<1> = R([vmulq_u32(t52[0], x78[0])]);
								let t685: R<1> = R([vaddq_u32(x4[0], t684[0])]);
								let t686 = words1(t685);
								stj_u32(t681, x76, |j| (x1 as *mut u8).add(t686[j] as usize * 1));
								let t687: R<1> = R([vaddq_u32(x78[0], t9[0])]);
								let t688: R<1> = R([vmulq_u32(t52[0], t687[0])]);
								let t689: R<1> = R([vaddq_u32(x4[0], t688[0])]);
								let t690 = words1(t689);
								stj_u32(t681, x77, |j| (x1 as *mut u8).add(t690[j] as usize * 1));
								let t691: R<1> = R([x75[0]]);
								let t692: R<1> = R([vaddq_u32(x78[0], t10[0])]);
								let t693: R<1> = R([vmulq_u32(t52[0], t692[0])]);
								let t694: R<1> = R([vaddq_u32(x4[0], t693[0])]);
								let t695 = words1(t694);
								stj_u32(t681, t691, |j| (x1 as *mut u8).add(t695[j] as usize * 1));
								let t696 = shr64(x75, 32u64 as u32);
								let t697: R<1> = R([t696[0]]);
								let t698: R<1> = R([vaddq_u32(x78[0], t626[0])]);
								let t699: R<1> = R([vmulq_u32(t52[0], t698[0])]);
								let t700: R<1> = R([vaddq_u32(x4[0], t699[0])]);
								let t701 = words1(t700);
								stj_u32(t681, t697, |j| (x1 as *mut u8).add(t701[j] as usize * 1));
							}
						}
						let t702: R<1> = R([vandq_u32(t645[0], live[0])]);
						let t703 = x73;
						x73 = x73.wrapping_add(1u32);
						t645 = R([vandq_u32(t645[0], live[0])]);
					}
					if any(&live) {
						let t704 = splat(7u32);
						let t705: R<1> = R([vaddq_u32(x21[0], t704[0])]);
						let t706: R<1> = R([vmulq_u32(t52[0], t705[0])]);
						let t707: R<1> = R([vaddq_u32(x4[0], t706[0])]);
						let t708 = words1(t707);
						stj_u32(live, x72, |j| (x1 as *mut u8).add(t708[j] as usize * 1));
						let t709: R<1> = R([vaddq_u32(x4[0], t82[0])]);
						let t710 = words1(t709);
						stj_u32(live, x22, |j| (x1 as *mut u8).add(t710[j] as usize * 1));
						res = R([vbslq_u32(live[0], t8[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `layer_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3ca8016af313954(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
    let a1: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a5: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	i1f5086f597907bbb(l, lid0, live, a0, 1u32);
	if a1 {
		let t0 = splat(a3);
		let t1: R<1> = R([vsubq_u32(x1[0], t0[0])]);
		let t2 = splat64(a2 as usize as u64);
		res = ida10d64194e4ab8c(l, lid0, live, t2, t1, x2);
		return res;
	}
	if ((a4) == (((0u64) as u64 as usize as *const u8))) {
		let t3 = splat64(a2 as usize as u64);
		res = ib56d9c7a0af815c3(l, lid0, live, t3, x1, x2);
		return res;
	}
	let t4: i64;
	if ((a5) == (2u32)) {
		let t5 = splat(a3);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7 = splat64(a4 as usize as u64);
		let t8 = iffeb2d142d338bd9(l, lid0, live, t7, t6, x2);
		let t9 = (bits(&live).trailing_zeros() as usize).min(7);
		let t10 = core::mem::transmute::<R<2>, [u32; 16]>(t8);
		t4 = { let j = t9; (((t10[8 + j] as u64) << 32 | t10[j] as u64) as i64) };
	} else {
		let t11 = splat(a3);
		let t12: R<1> = R([vsubq_u32(x1[0], t11[0])]);
		let t13 = splat64(a4 as usize as u64);
		let t14 = ibc739953c5838145(l, lid0, live, t13, t12, x2);
		let t15 = (bits(&live).trailing_zeros() as usize).min(7);
		let t16 = core::mem::transmute::<R<2>, [u32; 16]>(t14);
		t4 = { let j = t15; (((t16[8 + j] as u64) << 32 | t16[j] as u64) as i64) };
	}
	res = splat64(t4 as u64);
	return res;
}

/// `atom_is`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3cbac88e427dff6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: *const u8) -> R<1> {
    let a0: u32 = (x2.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x6, mut x7, mut x8] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = if4f8b1f886891105(l, lid0, live, x0, 88u32, 1u32);
	let t0: u32;
	if ((x1) == (0u32)) {
		t0 = 0u32;
	} else {
		t0 = i8eaea66ddcbc26ce(l, lid0, live, x0, x1.wrapping_sub(1u32));
	}
	x4 = splat(t0);
	x5 = i8eaea66ddcbc26ce(l, lid0, live, x0, x1);
	x6 = splat(a0);
	let mut t1 = live;
	loop {
		let t2 = i40fa696889852631(l, lid0, t1, x2, &mut x6, &mut x7);
		x8 = R([vbslq_u32(t1[0], t2[0], x8[0])]);
		let t3 = Z1;
		let t4: R<1> = R([vcneq_u32(t2[0], t3[0])]);
		let t5 = splat(4294967295u32);
		let t6: R<1> = R([vcneq_u32(x8[0], t5[0])]);
		let t7: R<1> = R([vandq_u32(t4[0], t6[0])]);
		t1 = R([vandq_u32(t1[0], t7[0])]);
		if !any(&t1) { break; }
		x9 = 0u32;
		let mut t8 = t1;
		loop {
			let t9 = splat(x9);
			let t10: R<1> = R([vcltq_u32(t9[0], x8[0])]);
			t8 = R([vandq_u32(t8[0], t10[0])]);
			if !any(&t8) { break; }
			let t11 = splat(x5);
			let t12: R<1> = R([vcgeq_u32(x4[0], t11[0])]);
			let t13 = splat(x3);
			let t14: R<1> = R([vaddq_u32(t13[0], x4[0])]);
			let t15 = ix_on(t8, t14);
			let t16 = ld_u8(a1 as *const u8, t15, 1);
			let t17: R<1> = R([vshlq_u32(x7[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))]);
			let t18 = splat(255u32);
			let t19: R<1> = R([vandq_u32(t17[0], t18[0])]);
			let t20: R<1> = R([vcneq_u32(t16[0], t19[0])]);
			let t21: R<1> = R([vorrq_u32(t12[0], t20[0])]);
			let t22: R<1> = R([vandq_u32(t8[0], t21[0])]);
			{
				let t23 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t22[0], t23[0], res[0])]);
				live = R([vbicq_u32(live[0], t22[0])]);
			}
			let t24: R<1> = R([vandq_u32(t8[0], live[0])]);
			let t25 = x9;
			x9 = x9.wrapping_add(1u32);
			let t26 = x4;
			x4 = R([vsubq_u32(x4[0], t24[0])]);
			t8 = R([vandq_u32(t8[0], live[0])]);
		}
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	if any(&live) {
		let t27 = Z1;
		let t28: R<1> = R([vceqq_u32(x8[0], t27[0])]);
		let t29 = splat(x5);
		let t30: R<1> = R([vceqq_u32(x4[0], t29[0])]);
		let t31: R<1> = R([vandq_u32(t28[0], t30[0])]);
		res = R([vbslq_u32(live[0], t31[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `atom_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3d8fb38c4db8bb7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> R<2> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let [mut x1, mut x2] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	x3 = splat(a0);
	let t1 = Z1;
	x6 = t1;
	let mut t2 = live;
	loop {
		let t3 = i40fa696889852631(l, lid0, t2, x0, &mut x3, &mut x4);
		x5 = t3;
		let t4: R<1> = R([vcneq_u32(t3[0], t1[0])]);
		let t5 = splat(4294967295u32);
		let t6: R<1> = R([vcneq_u32(x5[0], t5[0])]);
		let t7: R<1> = R([vandq_u32(t4[0], t6[0])]);
		t2 = R([vandq_u32(t2[0], t7[0])]);
		if !any(&t2) { break; }
		x7 = 0u32;
		let mut t8 = t2;
		loop {
			let t9 = splat(x7);
			let t10: R<1> = R([vcltq_u32(t9[0], x5[0])]);
			t8 = R([vandq_u32(t8[0], t10[0])]);
			if !any(&t8) { break; }
			let t11: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))]);
			let t12 = splat(255u32);
			let t13: R<1> = R([vandq_u32(t11[0], t12[0])]);
			let t14: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
			let t15 = splat(8u32);
			let t16: R<1> = R([vmulq_u32(t15[0], t14[0])]);
			let t17: R<1> = R([t13[0]]);
			let t18: R<1> = R([t16[0]]);
			let t19 = shlv64(cat_w(t17, Z1), t18);
			let t20 = x2 | t19;
			x2 = R(core::array::from_fn(|r| vbslq_u32(t8[0], t20[r], x2[r])));
			let t21: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
			let t22 = splat(7u32);
			let t23: R<1> = R([vceqq_u32(t21[0], t22[0])]);
			let t24: R<1> = R([vandq_u32(t8[0], t23[0])]);
			{
				let t25: R<2>;
				let t26 = bits(&t24);
				if t26.count_ones() <= 2 {
					let t27 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
					let t28 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
					let mut t29 = [0u32; 16];
					let mut t30 = t26;
					while t30 != 0 {
						let j = t30.trailing_zeros() as usize;
						t30 &= t30 - 1;
						let t31 = ife2bf14dc6f25c97(l, lid0, splat(u32::MAX), (t27[8 + j] as u64) << 32 | t27[j] as u64, (t28[8 + j] as u64) << 32 | t28[j] as u64);
						let t32: u64 = t31;
						t29[j] = t32 as u32;
						t29[8 + j] = (t32 >> 32) as u32;
					}
					t25 = core::mem::transmute::<[u32; 16], R<2>>(t29);
				} else {
					t25 = i611fd4470fc4c518(l, lid0, t24, x1, x2);
				}
				x1 = R(core::array::from_fn(|r| vbslq_u32(t24[0], t25[r], x1[r])));
				x2 = R(core::array::from_fn(|r| vbslq_u32(t24[0], t0[r], x2[r])));
			}
			let t33: R<1> = R([vandq_u32(t8[0], live[0])]);
			let t34 = x7;
			x7 = x7.wrapping_add(1u32);
			let t35 = x6;
			x6 = R([vsubq_u32(x6[0], t33[0])]);
		}
	}
	let t36: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
	let t37: R<1> = R([vcneq_u32(t36[0], t1[0])]);
	let t38: R<1> = R([vandq_u32(live[0], t37[0])]);
	{
		let t39: R<2>;
		let t40 = bits(&t38);
		if t40.count_ones() <= 2 {
			let t41 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t42 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let mut t43 = [0u32; 16];
			let mut t44 = t40;
			while t44 != 0 {
				let j = t44.trailing_zeros() as usize;
				t44 &= t44 - 1;
				let t45 = ife2bf14dc6f25c97(l, lid0, splat(u32::MAX), (t41[8 + j] as u64) << 32 | t41[j] as u64, (t42[8 + j] as u64) << 32 | t42[j] as u64);
				let t46: u64 = t45;
				t43[j] = t46 as u32;
				t43[8 + j] = (t46 >> 32) as u32;
			}
			t39 = core::mem::transmute::<[u32; 16], R<2>>(t43);
		} else {
			t39 = i611fd4470fc4c518(l, lid0, t38, x1, x2);
		}
		x1 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t39[r], x1[r])));
	}
	let t47 = cat_w(lo(x6), Z1);
	res = i611fd4470fc4c518(l, lid0, live, x1, t47);
	return res;
}

/// `merge_sort_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3f721b477decfce(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let mut x12_16 = Z1;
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
		let t11 = i2e8a740feb0b898f(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = ia88c326129157283(l, lid0, live, t12, t15);
		let t17 = ix_on(live, t13);
		x12_0 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t17, 64);
		let t18 = addrs_w(x12_0, live);
		let t19 = ix_on(live, t13);
		x12_16 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16) as *const u8, t19, 64);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t20 = ix_on(live, t13);
		let t21 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
		let t22 = ibbbc1e7aec479a33(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t21, x10);
		let t23 = splat(4u32);
		let t24: R<1> = R([vmulq_u32(t23[0], t22[0])]);
		let t25: R<1> = R([vaddq_u32(x12_16[0], t24[0])]);
		let t26: R<1> = R([t25[0]]);
		let t27 = x12_0 + cat_w(t26, Z1);
		sta_u32(t27, live, t0);
	}
}

/// `clif_f16_ld`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic446c714f591ebb4(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<1>, x3: R<1>, x4: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = if247f00e12432f3f(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `delta_runs_cap`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic48bd467b4119623(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u64 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(344usize) as *const u32).read_unaligned();
	x3 = 0u64;
	x4 = x1;
	loop {
		if !(x3 < x4) { break; }
		x5 = x3.wrapping_add(x4.wrapping_sub(x3).wrapping_add(1u64).checked_div(2u64).unwrap_or(0));
		let t0 = i2d39d3493fc836ce(l, lid0, live, x0, x2, x5);
		if (((320u64).wrapping_add((t0).wrapping_sub(320u64))) <= (x1)) {
			x3 = x5;
		} else {
			x4 = x5.wrapping_sub(1u64);
		}
	}
	res = x3 as u32;
	return res;
}

