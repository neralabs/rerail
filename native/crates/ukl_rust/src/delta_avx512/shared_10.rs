//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `probe_order`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i789a1d3ddf9b0156(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>) {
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
	let (mut t6xl, mut t6xh, mut t6yl, mut t6yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
	vst1q_u32(t6xl.as_mut_ptr().add(0), t2[0]); vst1q_u32(t6xh.as_mut_ptr().add(0), t2[1]); vst1q_u32(t6yl.as_mut_ptr().add(0), t4[0]); vst1q_u32(t6yh.as_mut_ptr().add(0), t5[0]);
	for j in 0..16 { let q = (((t6xh[j] as u64) << 32 | t6xl[j] as u64) as i64).checked_div(((t6yh[j] as u64) << 32 | t6yl[j] as u64) as i64).unwrap_or(0) as u64; t6xl[j] = q as u32; t6xh[j] = (q >> 32) as u32; }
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
	let t16 = x0 + splat64(144u64);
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
			let t23 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let t24 = core::mem::transmute::<R<1>, [u32; 16]>(t20);
			let mut t25 = [0u32; 16];
			let mut t26 = t22;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), ((t23[16 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j], 8u32);
				t25[j] = t27;
			}
			t21 = core::mem::transmute::<[u32; 16], R<1>>(t25);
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
					let t40 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
					let mut t41 = [0u32; 32];
					let mut t42 = t39;
					while t42 != 0 {
						let j = t42.trailing_zeros() as usize;
						t42 &= t42 - 1;
						let t43 = i1a674052d9b5babd(l, lid0, splat(u32::MAX), ((t40[16 + j] as u64) << 32 | t40[j] as u64) as usize as *const u8, 0u32);
						let t44: u64 = t43 as u64;
						t41[j] = t44 as u32;
						t41[16 + j] = (t44 >> 32) as u32;
					}
					t38 = core::mem::transmute::<[u32; 32], R<2>>(t41);
				} else {
					t38 = i7fd281b648b688c8(l, lid0, t30, x0, 0u32);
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
					let t59 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
					let mut t60 = [0u32; 32];
					let mut t61 = t58;
					while t61 != 0 {
						let j = t61.trailing_zeros() as usize;
						t61 &= t61 - 1;
						let t62 = i1a674052d9b5babd(l, lid0, splat(u32::MAX), ((t59[16 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, 0u32);
						let t63: u64 = t62 as u64;
						t60[j] = t63 as u32;
						t60[16 + j] = (t63 >> 32) as u32;
					}
					t57 = core::mem::transmute::<[u32; 32], R<2>>(t60);
				} else {
					t57 = i7fd281b648b688c8(l, lid0, t49, x0, 0u32);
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
	let t84 = x0 + splat64(108u64);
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
				let t94 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let mut t95 = [0u32; 32];
				let mut t96 = t93;
				while t96 != 0 {
					let j = t96.trailing_zeros() as usize;
					t96 &= t96 - 1;
					let t97 = i1a674052d9b5babd(l, lid0, splat(u32::MAX), ((t94[16 + j] as u64) << 32 | t94[j] as u64) as usize as *const u8, x14);
					let t98: u64 = t97 as u64;
					t95[j] = t98 as u32;
					t95[16 + j] = (t98 >> 32) as u32;
				}
				t92 = core::mem::transmute::<[u32; 32], R<2>>(t95);
			} else {
				t92 = i7fd281b648b688c8(l, lid0, t89, x0, x14);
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
			let t106 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let t107 = core::mem::transmute::<R<1>, [u32; 16]>(t103);
			let mut t108 = [0u32; 16];
			let mut t109 = t105;
			while t109 != 0 {
				let j = t109.trailing_zeros() as usize;
				t109 &= t109 - 1;
				let t110 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), ((t106[16 + j] as u64) << 32 | t106[j] as u64) as usize as *const u8, t107[j], 1u32);
				t108[j] = t110;
			}
			t104 = core::mem::transmute::<[u32; 16], R<1>>(t108);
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
				let t122 = ic4aec72ada818304(l, lid0, t120, x0, x18, x11);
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
						let t137 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
						let mut x2_j: *const u8 = ((t137[16 + j] as u64) << 32 | t137[j] as u64) as usize as *const u8;
						let t138 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
						let mut x7_j: u32 = t138[j];
						let t139 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
						let mut x15_j: u32 = t139[j];
						let t140 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
						let mut x16_j: u32 = t140[j];
						let t141 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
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
					let t159 = ic4aec72ada818304(l, lid0, t156, x0, t158, x11);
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
		let t163 = x0 + splat64(132u64);
		sta_u32(t163, t88, x17);
		let t164 = x0 + splat64(136u64);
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
			let t168 = x0 + splat64(108u64);
			let t169 = lda_u32(t168, t165);
			let t170 = ic4aec72ada818304(l, lid0, t165, x0, x20, t169);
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
				let t181 = x0 + splat64(108u64);
				let t182 = lda_u32(t181, t179);
				let t183 = ic4aec72ada818304(l, lid0, t179, x0, x21, t182);
				let t184 = splat(0i32 as u32);
				let t185: R<1> = R([vceqq_u32(t183[0], t184[0])]);
				t180 = R([vbslq_u32(t179[0], t185[0], t180[0])]);
			}
			t177 = R([vandq_u32(t177[0], t180[0])]);
			if !any(&t177) { break; }
			let t186 = x21;
			x21 = R([vsubq_u32(x21[0], t177[0])]);
		}
		let t187 = x0 + splat64(132u64);
		sta_u32(t187, live, x6);
		let t188 = x0 + splat64(136u64);
		sta_u32(t188, live, x21);
	}
}

/// `intern_scan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i789cad75866df28f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ibd03912201acf7ca(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ibd03912201acf7ca(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `phase_ixplace`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i78bf1a6305390b1a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<1>, x4: u32) {
	let [mut x5, mut x6, mut x7, mut x8, mut x9] = [Z1; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(212u64 as usize) as *const u8, t1, 224);
	let t3 = iota(x4);
	let mut t4x = [0u32; 16];
	let mut t4y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(16 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(16 * r), t2[r]); }
	for j in 0..16 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t4x.as_ptr().add(0))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x2b.wrapping_add(212u64 as usize) as *const u8, t5, 224);
	let mut t7x = [0u32; 16];
	let mut t7y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t7x.as_mut_ptr().add(16 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(16 * r), t6[r]); }
	for j in 0..16 { t7x[j] = (t7x[j] as u32).checked_rem(t7y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t7x.as_ptr().add(0))]);
	x7 = i48fb66cf124d0b2a(l, lid0, live, x0, x2b, x2i, x5);
	let t8 = iota(x1i);
	let t9 = ix_on(live, t8);
	let t10 = ld_u64(x1b as *const u8, t9, 40);
	let t11: R<1> = R([vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t12: R<1> = R([vaddq_u32(x3[0], t11[0])]);
	let t13: R<1> = R([t12[0]]);
	let t14 = t10 + cat_w(t13, Z1);
	x8 = lda_u32(t14, live);
	let t15 = ix_on(live, t0);
	let t16 = ld_u32(x2b.wrapping_add(4u64 as usize) as *const u8, t15, 224);
	let t17: R<1> = R([vcgeq_u32(x5[0], t16[0])]);
	let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
	if any(&t18) {
		let t19 = ix_on(t18, t0);
		let t20 = ld_u32(x2b.wrapping_add(212u64 as usize) as *const u8, t19, 224);
		let mut t21x = [0u32; 16];
		let mut t21y = [0u32; 16];
		for r in 0..1 { vst1q_u32(t21x.as_mut_ptr().add(16 * r), x8[r]); vst1q_u32(t21y.as_mut_ptr().add(16 * r), t20[r]); }
		for j in 0..16 { t21x[j] = (t21x[j] as u32).checked_rem(t21y[j] as u32).unwrap_or(0) as u32; }
		x9 = R([vld1q_u32(t21x.as_ptr().add(0))]);
		let t22 = ix_on(t18, t0);
		let t23 = ld_u32(x2b.wrapping_add(216u64 as usize) as *const u8, t22, 224);
		let t24: R<1> = R([vaddq_u32(t23[0], x9[0])]);
		let t25 = splat(40u32);
		let t26: R<1> = R([vaddq_u32(x7[0], t25[0])]);
		let t27: R<1>;
		let t28 = bits(&t18);
		if t28.count_ones() <= 2 {
			let t29 = core::mem::transmute::<R<1>, [u32; 16]>(t26);
			let mut t30 = [0u32; 16];
			let mut t31 = t28;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, t29[j], 4u32);
				t30[j] = t32;
			}
			t27 = core::mem::transmute::<[u32; 16], R<1>>(t30);
		} else {
			let t33 = splat64(x0 as usize as u64);
			t27 = i9b1c3f4b861184ea(l, lid0, t18, t33, t26, 4u32);
		}
		let t34 = splat(4u32);
		let t35: R<1> = R([vmulq_u32(t34[0], x6[0])]);
		let t36: R<1> = R([vaddq_u32(t27[0], t35[0])]);
		let t37 = words1(t36);
		stj_u32(t18, t24, |j| (x0 as *mut u8).add(t37[j] as usize * 1));
		let t38 = splat(72u32);
		let t39: R<1> = R([vaddq_u32(x7[0], t38[0])]);
		let t40: R<1>;
		let t41 = bits(&t18);
		if t41.count_ones() <= 2 {
			let t42 = core::mem::transmute::<R<1>, [u32; 16]>(t39);
			let mut t43 = [0u32; 16];
			let mut t44 = t41;
			while t44 != 0 {
				let j = t44.trailing_zeros() as usize;
				t44 &= t44 - 1;
				let t45 = i6cd9c82ced3f1e84(l, lid0, splat(u32::MAX), x0, t42[j]);
				t43[j] = t45;
			}
			t40 = core::mem::transmute::<[u32; 16], R<1>>(t43);
		} else {
			let t46 = splat64(x0 as usize as u64);
			t40 = ia794f45399d118eb(l, lid0, t18, t46, t39);
		}
		let t47 = Z1;
		let t48: R<1> = R([vcneq_u32(t40[0], t47[0])]);
		let t49: R<1> = R([vandq_u32(t18[0], t48[0])]);
		if any(&t49) {
			let t50 = ix_on(t49, t0);
			let t51 = ld_u32(x2b.wrapping_add(208u64 as usize) as *const u8, t50, 224);
			let t52: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(224))]);
			let t53: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(224))]);
			let t54 = cat_w(lo(t52), lo(t53));
			let t55 = splat64(x2b.wrapping_add(48u64 as usize) as usize as u64) + t54;
			let t56 = cat_w(lo(t55), hi(t55));
			let t57: R<1> = R([vshlq_n_u32::<5>(x5[0])]);
			let t58: R<1> = R([vshrq_n_u32::<27>(x5[0])]);
			let t59 = cat_w(t57, t58);
			let t60 = t56 + t59;
			let t61: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(224))]);
			let t62: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(224))]);
			let t63 = cat_w(lo(t61), lo(t62));
			let t64 = splat64(x2b.wrapping_add(8u64 as usize) as usize as u64) + t63;
			let t65 = cat_w(lo(t64), hi(t64));
			let t66: R<1> = R([vshlq_n_u32::<2>(x5[0])]);
			let t67: R<1> = R([vshrq_n_u32::<30>(x5[0])]);
			let t68 = cat_w(t66, t67);
			let t69 = t65 + t68;
			let t70 = lda_u32(t69, t49);
			let t71: R<1>;
			let t72 = bits(&t49);
			if t72.count_ones() <= 2 {
				let t73 = core::mem::transmute::<R<1>, [u32; 16]>(t51);
				let t74 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
				let t75 = core::mem::transmute::<R<2>, [u32; 32]>(t60);
				let t76 = core::mem::transmute::<R<1>, [u32; 16]>(t70);
				let mut t77 = [0u32; 16];
				let mut t78 = t72;
				while t78 != 0 {
					let j = t78.trailing_zeros() as usize;
					t78 &= t78 - 1;
					let t79 = icb09aebe85957f5f(l, lid0, splat(u32::MAX), x0, t73[j], t74[j], ((t75[16 + j] as u64) << 32 | t75[j] as u64) as u64 as usize as *const u8, t76[j]);
					t77[j] = vgetq_lane_u32::<0>(t79[0]);
				}
				t71 = core::mem::transmute::<[u32; 16], R<1>>(t77);
			} else {
				t71 = i4f339804fbc3438f(l, lid0, t49, x0, t51, x9, t60, t70);
			}
			let t80: R<1> = R([vandq_u32(t71[0], vdupq_n_u32(255))]);
			let t81: R<1> = R([vaddq_u32(x7[0], t38[0])]);
			let t82: R<1>;
			let t83 = bits(&t49);
			if t83.count_ones() <= 2 {
				let t84 = core::mem::transmute::<R<1>, [u32; 16]>(t81);
				let mut t85 = [0u32; 16];
				let mut t86 = t83;
				while t86 != 0 {
					let j = t86.trailing_zeros() as usize;
					t86 &= t86 - 1;
					let t87 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, t84[j], 1u32);
					t85[j] = t87;
				}
				t82 = core::mem::transmute::<[u32; 16], R<1>>(t85);
			} else {
				let t88 = splat64(x0 as usize as u64);
				t82 = i9b1c3f4b861184ea(l, lid0, t49, t88, t81, 1u32);
			}
			let t89: R<1> = R([t82[0]]);
			let t90 = splat64(x0 as usize as u64) + cat_w(t89, Z1);
			let t91 = cat_w(lo(t90), hi(t90));
			let t92: R<1> = R([x6[0]]);
			let t93 = t91 + cat_w(t92, Z1);
			sta_u8(t93, t49, t80);
		}
		let t94 = splat(56u32);
		let t95: R<1> = R([vaddq_u32(x7[0], t94[0])]);
		let t96: R<1>;
		let t97 = bits(&t18);
		if t97.count_ones() <= 2 {
			let t98 = core::mem::transmute::<R<1>, [u32; 16]>(t95);
			let mut t99 = [0u32; 16];
			let mut t100 = t97;
			while t100 != 0 {
				let j = t100.trailing_zeros() as usize;
				t100 &= t100 - 1;
				let t101 = i6cd9c82ced3f1e84(l, lid0, splat(u32::MAX), x0, t98[j]);
				t99[j] = t101;
			}
			t96 = core::mem::transmute::<[u32; 16], R<1>>(t99);
		} else {
			let t102 = splat64(x0 as usize as u64);
			t96 = ia794f45399d118eb(l, lid0, t18, t102, t95);
		}
		let t103: R<1> = R([vcneq_u32(t96[0], t47[0])]);
		let t104: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(63u32))]);
		let t105: R<1> = R([vceqq_u32(t104[0], t47[0])]);
		let t106: R<1> = R([vandq_u32(t103[0], t105[0])]);
		let t107: R<1> = R([vandq_u32(t18[0], t106[0])]);
		if any(&t107) {
			let t108 = ix_on(t107, t0);
			let t109 = ld_u32(x2b.wrapping_add(208u64 as usize) as *const u8, t108, 224);
			let t110: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(224))]);
			let t111: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(224))]);
			let t112 = cat_w(lo(t110), lo(t111));
			let t113 = splat64(x2b.wrapping_add(48u64 as usize) as usize as u64) + t112;
			let t114 = cat_w(lo(t113), hi(t113));
			let t115: R<1> = R([vshlq_n_u32::<5>(x5[0])]);
			let t116: R<1> = R([vshrq_n_u32::<27>(x5[0])]);
			let t117 = cat_w(t115, t116);
			let t118 = t114 + t117;
			let t119 = t118 + splat64(0u64.wrapping_mul(4u64));
			let t120 = lda_u32(t119, t107);
			let t121: R<2>;
			let t122 = bits(&t107);
			if t122.count_ones() <= 2 {
				let t123 = core::mem::transmute::<R<1>, [u32; 16]>(t109);
				let t124 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
				let t125 = core::mem::transmute::<R<1>, [u32; 16]>(t120);
				let mut t126 = [0u32; 32];
				let mut t127 = t122;
				while t127 != 0 {
					let j = t127.trailing_zeros() as usize;
					t127 &= t127 - 1;
					let t128 = i7e5ffe48d8d65498(l, lid0, splat(u32::MAX), x0, t123[j], t124[j], t125[j]);
					t126[j] = vgetq_lane_u32::<0>(t128[0]);
					t126[16 + j] = vgetq_lane_u32::<0>(t128[1]);
				}
				t121 = core::mem::transmute::<[u32; 32], R<2>>(t126);
			} else {
				let t129 = splat64(x0 as usize as u64);
				t121 = ic3bf9e2590c16834(l, lid0, t107, t129, t109, x9, t120);
			}
			let t130: R<1> = R([vaddq_u32(x7[0], t94[0])]);
			let t131: R<1>;
			let t132 = bits(&t107);
			if t132.count_ones() <= 2 {
				let t133 = core::mem::transmute::<R<1>, [u32; 16]>(t130);
				let mut t134 = [0u32; 16];
				let mut t135 = t132;
				while t135 != 0 {
					let j = t135.trailing_zeros() as usize;
					t135 &= t135 - 1;
					let t136 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, t133[j], 8u32);
					t134[j] = t136;
				}
				t131 = core::mem::transmute::<[u32; 16], R<1>>(t134);
			} else {
				let t137 = splat64(x0 as usize as u64);
				t131 = i9b1c3f4b861184ea(l, lid0, t107, t137, t130, 8u32);
			}
			let t138: R<1> = R([vshlq_u32(x6[0], vdupq_n_s32(-6))]);
			let t139 = splat(8u32);
			let t140: R<1> = R([vmulq_u32(t139[0], t138[0])]);
			let t141: R<1> = R([vaddq_u32(t131[0], t140[0])]);
			let t142 = words1(t141);
			stj_u64(t107, t121, |j| (x0 as *mut u8).add(t142[j] as usize * 1));
		}
		live = R([vbicq_u32(live[0], t18[0])]);
	}
	if any(&live) {
		let t143 = i016c4d1cf2e2fd5e(l, lid0, live, x0, x2b, x2i, x5);
		let t144: R<1> = R([vandq_u32(live[0], t143[0])]);
		{
			live = R([vbicq_u32(live[0], t144[0])]);
		}
		if any(&live) {
			let t145 = ix_on(live, t0);
			let t146 = ld_u32(x2b.wrapping_add(216u64 as usize) as *const u8, t145, 224);
			let t147 = ix_on(live, t0);
			let t148 = ld_u32(x2b.wrapping_add(212u64 as usize) as *const u8, t147, 224);
			let mut t149x = [0u32; 16];
			let mut t149y = [0u32; 16];
			for r in 0..1 { vst1q_u32(t149x.as_mut_ptr().add(16 * r), x8[r]); vst1q_u32(t149y.as_mut_ptr().add(16 * r), t148[r]); }
			for j in 0..16 { t149x[j] = (t149x[j] as u32).checked_rem(t149y[j] as u32).unwrap_or(0) as u32; }
			let t150: R<1> = R([vld1q_u32(t149x.as_ptr().add(0))]);
			let t151: R<1> = R([vaddq_u32(t146[0], t150[0])]);
			let t152 = splat(40u32);
			let t153: R<1> = R([vaddq_u32(x7[0], t152[0])]);
			let t154 = splat64(x0 as usize as u64);
			let t155 = i9b1c3f4b861184ea(l, lid0, live, t154, t153, 4u32);
			let t156 = splat(4u32);
			let t157: R<1> = R([vmulq_u32(t156[0], x6[0])]);
			let t158: R<1> = R([vaddq_u32(t155[0], t157[0])]);
			let t159 = words1(t158);
			stj_u32(live, t151, |j| (x0 as *mut u8).add(t159[j] as usize * 1));
			let t160 = ix_on(live, t8);
			let t161 = ld_u64(x1b as *const u8, t160, 40);
			let t162 = ix_on(live, t8);
			let t163 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t162, 40);
			let t164 = splat(8u32);
			let t165: R<1> = R([vmulq_u32(t164[0], x8[0])]);
			let t166: R<1> = R([vaddq_u32(t163[0], t165[0])]);
			let t167: R<1> = R([t166[0]]);
			let t168 = t161 + cat_w(t167, Z1);
			let t169 = lda_u64(t168, live);
			let t170 = shr64(t169, 32u64 as u32);
			let t171: R<1> = R([t170[0]]);
			let t172 = splat(!1u32);
			let t173: R<1> = R([vandq_u32(t171[0], t172[0])]);
			let t174 = splat(48u32);
			let t175: R<1> = R([vaddq_u32(x7[0], t174[0])]);
			let t176 = splat64(x0 as usize as u64);
			let t177 = i9b1c3f4b861184ea(l, lid0, live, t176, t175, 4u32);
			let t178: R<1> = R([vmulq_u32(t156[0], x6[0])]);
			let t179: R<1> = R([vaddq_u32(t177[0], t178[0])]);
			let t180 = words1(t179);
			stj_u32(live, t173, |j| (x0 as *mut u8).add(t180[j] as usize * 1));
		}
	}
}

/// `layer_part_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i78c25c68c12734c0(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x0i);
	let t1 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t0, 64);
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
		let t9 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t8, 64);
		let t10 = i709e787f9b16a837(l, lid0, t6, x0b, x0i, x1, t9);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t10[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `sk_atomic_add`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i78d3567123ae05ac(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>, x1: R<1>) {
	let mut live = k;
	let t0: R<1> = R([vshlq_n_u32::<2>(x0i[0])]);
	let t1: R<1> = R([vshrq_n_u32::<30>(x0i[0])]);
	let t2 = cat_w(t0, t1);
	let t3 = splat64(x0b as usize as u64) + t2;
	let t4 = cat_w(lo(t3), hi(t3));
	let t5 = id4b06221d51aeabb(l, lid0, live, t4, x1);
}

/// `clif_f16_parent`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i790b600dfc47173c(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32) -> R<1> {
	let mut x3 = Z2;
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	x3 = ic395575d6c67cf6b(l, lid0, splat(u32::MAX), x0, x1, x2);
	let mut t0 = live;
	loop {
		let t1 = x3 & splat64(1u64.wrapping_shl(32u64 as u32));
		let t2 = ne64(t1, splat64(0u64));
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<1> = R([x3[0]]);
		let t4: R<2>;
		let t5 = bits(&t0);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<1>, [u32; 16]>(t3);
			let mut t7 = [0u32; 32];
			let mut t8 = t5;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ic395575d6c67cf6b(l, lid0, splat(u32::MAX), x0, x1, t6[j]);
				t7[j] = vgetq_lane_u32::<0>(t9[0]);
				t7[16 + j] = vgetq_lane_u32::<0>(t9[1]);
			}
			t4 = core::mem::transmute::<[u32; 32], R<2>>(t7);
		} else {
			t4 = iaabaea796936f5c8(l, lid0, t0, x0, x1, t3);
		}
		x3 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t4[r], x3[r])));
	}
	res = R([x3[0]]);
	return res;
}

/// `runs_same`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i796fff9e652aac03(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	x3 = 0u32;
	x4 = i26a8d1968575724a(l, lid0, live, x0);
	't0: loop {
		if !(x3 < x4) { break; }
		let t1 = i4f183bad7316eb74(l, lid0, live, x0, x1, x3);
		let t2 = i4f183bad7316eb74(l, lid0, live, x0, x2, x3);
		if ((t1) != (t2)) {
			res = 0i32 != 0;
			return res;
		}
		let t3 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = 1i32 != 0;
	return res;
}

/// `sk_ranks_begin`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i799eab891560be4c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x1 = 0u32;
	loop {
		if !(x1 < 8192u32) { break; }
		(x0.wrapping_add(51536usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
	}
}

/// `merge_seal_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79a0d27d34ec198d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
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
		let t11 = i8d374ed90ec60160(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i44d0312f3f0ca9ca(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let mut t14: bool = 0i32 != 0;
		if t14 {
			t14 = ((t11.as_ptr().wrapping_add(8usize) as *const *const u8).read_unaligned().wrapping_add(340usize) as *const u32).read_unaligned() != 0u32;
		}
		if t14 {
			i8b95d107efad8ea8(l, lid0, live, t13.as_ptr(), 5u32);
		}
		let t15 = if9cb0dc09e4ef856(l, lid0, live, t13.as_ptr());
		if !(t15) {
			i5166cead32f7f180(l, lid0, live, t11.as_ptr(), x13);
		}
		ibbf2bbddc1826bab(l, lid0, live, t11.as_ptr(), t13.as_ptr(), x13, 0u64 as u64 as usize as *const u8);
		let t16 = if9cb0dc09e4ef856(l, lid0, live, t13.as_ptr());
		if !(t16) {
			(arg5.wrapping_add(93u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x13.wrapping_add(320usize) as *const u64).read_unaligned() as u32);
		}
		let t17 = if9cb0dc09e4ef856(l, lid0, live, t13.as_ptr());
		if t17 {
			(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | ((t13.as_ptr() as *const *const u8).read_unaligned().wrapping_add(8usize) as *const u32).read_unaligned());
		}
	}
}

/// `text_char`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79dee5d0bcb56b80(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 < 55296u32;
	if !t0 {
		let mut t1: bool = x0 >= 57344u32;
		if t1 {
			t1 = x0 <= 1114111u32;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `rr_lang_name`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a65648a5ac5d0ec(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [u8; 24] {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6_0: *const u8 = core::ptr::null();
	let mut x6_8: u32 = 0;
	let mut x6_12: u32 = 0;
	let mut x6_16: bool = false;
	let mut x6_17: u8 = 0;
	let mut x6_18: u16 = 0;
	let mut x6_20: u32 = 0;
	let mut live = k;
	let mut res: [u8; 24] = [0u8; 24];
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(328usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	x4 = 336u32.wrapping_add(4u32.wrapping_mul(x2));
	x5 = x4.wrapping_add(4u32.wrapping_mul(x3));
	x6_0 = 0usize as *const u8;
	x6_8 = 0u32;
	x6_12 = 0u32;
	x6_16 = false;
	x6_17 = 0u8;
	x6_18 = 0u16;
	x6_20 = 0u32;
	x6_0 = x0;
	let t0: u32;
	if ((x1) > (0u32)) {
		t0 = (x0.wrapping_add((x4.wrapping_add(4u32.wrapping_mul(x1.wrapping_sub(1u32))) as u64) as usize) as *const u32).read_unaligned();
	} else {
		t0 = 0u32;
	}
	x6_8 = x5.wrapping_add(t0);
	x6_12 = x5.wrapping_add((x0.wrapping_add((x4.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned());
	x6_16 = 0i32 != 0;
	let mut t1 = [0u8; 24];
	(t1.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x6_0);
	(t1.as_mut_ptr().add(8) as *mut u32).write_unaligned(x6_8);
	(t1.as_mut_ptr().add(12) as *mut u32).write_unaligned(x6_12);
	(t1.as_mut_ptr().add(16) as *mut bool).write_unaligned(x6_16);
	(t1.as_mut_ptr().add(17) as *mut u8).write_unaligned(x6_17);
	(t1.as_mut_ptr().add(18) as *mut u16).write_unaligned(x6_18);
	(t1.as_mut_ptr().add(20) as *mut u32).write_unaligned(x6_20);
	res = (t1.as_ptr() as *const [u8; 24]).read_unaligned();
	return res;
}

/// `rel_open`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b338fba2b1669bf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg5: *const u8, x2: u32, x3: R<1>, x4: u32, x5: bool) -> R<1> {
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x6, mut x7, mut x9, mut x10, mut x13] = [Z1; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	let t1: R<1> = R([vaddq_u32(x3[0], t0[0])]);
	let t2 = ix_on(live, t1);
	x6 = ld_u32(x0 as *const u8, t2, 1);
	let t3 = splat(1u32);
	let t4: R<1> = R([vcgtq_u32(x6[0], t3[0])]);
	let mut t5 = Z1;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		t5 = R([vbslq_u32(t6[0], x6[0], t5[0])]);
	}
	{
		t5 = R([vbslq_u32(t7[0], t3[0], t5[0])]);
	}
	x7 = t5;
	let t8: u32;
	if ((x4) > (16u32)) {
		t8 = x4;
	} else {
		t8 = 16u32;
	}
	x8 = t8;
	let t9 = splat(16u32);
	let t10: R<1> = R([vmulq_u32(t9[0], x7[0])]);
	let t11 = splat(8u32);
	x9 = i59c3730dd6eb9d73(l, lid0, live, arg5, x2, t10, t11);
	x10 = i13aaad50c5777d28(l, lid0, live, arg5, x2, 120u32.wrapping_mul(x8), 8u32);
	let t12 = splat(4294967295u32);
	let t13: R<1> = R([vceqq_u32(x9[0], t12[0])]);
	let t14: R<1> = R([vceqq_u32(x10[0], t12[0])]);
	let t15: R<1> = R([vorrq_u32(t13[0], t14[0])]);
	let t16: R<1> = R([vandq_u32(live[0], t15[0])]);
	{
		let t17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t16[0], t17[0], res[0])]);
		live = R([vbicq_u32(live[0], t16[0])]);
	}
	if any(&live) {
		x11 = 0u32;
		let mut t18 = live;
		loop {
			let t19 = splat(x11);
			let t20: R<1> = R([vcltq_u32(t19[0], x6[0])]);
			t18 = R([vandq_u32(t18[0], t20[0])]);
			if !any(&t18) { break; }
			let t21 = splat(16u32.wrapping_mul(x11));
			let t22: R<1> = R([vaddq_u32(x9[0], t21[0])]);
			let t23 = splat64(9223372036854775807i64 as u64);
			let t24 = words1(t22);
			stj_u64(t18, t23, |j| (x0 as *mut u8).add(t24[j] as usize * 1));
			let t25 = splat(16u32.wrapping_mul(x11));
			let t26: R<1> = R([vaddq_u32(x9[0], t25[0])]);
			let t27: R<1> = R([vaddq_u32(t26[0], t11[0])]);
			let t28 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
			let t29 = words1(t27);
			stj_u64(t18, t28, |j| (x0 as *mut u8).add(t29[j] as usize * 1));
			let t30: R<1> = R([vandq_u32(t18[0], live[0])]);
			let t31 = x11;
			x11 = x11.wrapping_add(1u32);
		}
		x12 = 0u32;
		loop {
			if !(x12 < 120u32.wrapping_mul(x8)) { break; }
			let t32 = splat(x12);
			let t33: R<1> = R([vaddq_u32(x10[0], t32[0])]);
			let t34 = splat64(0u64);
			let t35 = words1(t33);
			stj_u64(live, t34, |j| (x0 as *mut u8).add(t35[j] as usize * 1));
			x12 = x12.wrapping_add(8u32);
		}
		let t36 = splat(120u32);
		let t37: R<1> = R([vaddq_u32(x3[0], t36[0])]);
		let t38 = bits(&live);
		if t38.count_ones() <= 2 {
			let t39 = core::mem::transmute::<R<1>, [u32; 16]>(t37);
			let t40 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
			let t41 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
			let mut t42 = t38;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x0, t39[j], t40[j], t41[j], 8u32);
			}
		} else {
			ie9bd61efa50485c8(l, lid0, live, x0, t37, x9, x6, 8u32);
		}
		let t43 = splat(112u32);
		let t44: R<1> = R([vaddq_u32(x3[0], t43[0])]);
		let t45 = bits(&live);
		if t45.count_ones() <= 2 {
			let t46 = core::mem::transmute::<R<1>, [u32; 16]>(t44);
			let t47 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
			let mut t48 = t45;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x0, t46[j], t47[j], x8, 8u32);
			}
		} else {
			let t49 = splat(x8);
			ie9bd61efa50485c8(l, lid0, live, x0, t44, x10, t49, 8u32);
		}
		if x5 {
			let t50: R<1> = R([vmulq_u32(t11[0], x7[0])]);
			x13 = i59c3730dd6eb9d73(l, lid0, live, arg5, x2, t50, t11);
			let t51: R<1> = R([vceqq_u32(x13[0], t12[0])]);
			let t52: R<1> = R([vandq_u32(live[0], t51[0])]);
			{
				let t53 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t52[0], t53[0], res[0])]);
				live = R([vbicq_u32(live[0], t52[0])]);
			}
			if any(&live) {
				x14 = 0u32;
				let mut t54 = live;
				loop {
					let t55 = splat(x14);
					let t56: R<1> = R([vcltq_u32(t55[0], x7[0])]);
					t54 = R([vandq_u32(t54[0], t56[0])]);
					if !any(&t54) { break; }
					let t57 = splat(8u32.wrapping_mul(x14));
					let t58: R<1> = R([vaddq_u32(x13[0], t57[0])]);
					let t59 = splat64(0u64);
					let t60 = words1(t58);
					stj_u64(t54, t59, |j| (x0 as *mut u8).add(t60[j] as usize * 1));
					let t61: R<1> = R([vandq_u32(t54[0], live[0])]);
					let t62 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t63 = splat(216u32);
				let t64: R<1> = R([vaddq_u32(x3[0], t63[0])]);
				let t65: R<1> = R([vmulq_u32(t11[0], x6[0])]);
				let t66 = bits(&live);
				if t66.count_ones() <= 2 {
					let t67 = core::mem::transmute::<R<1>, [u32; 16]>(t64);
					let t68 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
					let t69 = core::mem::transmute::<R<1>, [u32; 16]>(t65);
					let mut t70 = t66;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x0, t67[j], t68[j], t69[j], 1u32);
					}
				} else {
					ie9bd61efa50485c8(l, lid0, live, x0, t64, x13, t65, 1u32);
				}
			}
		}
		if any(&live) {
			let t71 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t71[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `state_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b361b6d2e17a7db(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(x1);
	x3 = i9eacd32fbdaa9e75(l, lid0, live, x0, t0, x2);
	let t1 = splat(4294967295u32);
	let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5 = splat64(x0 as usize as u64);
		let t6 = i3d8be41e1c7a0368(l, lid0, t3, t5, x3);
		let t7 = splat64(x0 as usize as u64);
		let t8 = splat(x1);
		let t9 = if2fa367a6ddacc52(l, lid0, t3, t7, t8, x3, t6.as_ptr() as *const u8, 0u32, x2);
		t4 = R([vbslq_u32(t3[0], t9[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `probe_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ba12824795cf857(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: u32, x3: R<2>) -> [[u8; 160]; 16] {
	let mut x4 = [[0u8; 160]; 16];
	let mut live = k;
	let mut res: [[u8; 160]; 16] = [[0u8; 160]; 16];
	if !any(&live) { return res; }
	let t0 = i2a150c57ad8e41e4(l, lid0, live, arg0, x1);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t1[j] != 0 { core::ptr::copy(t0.as_ptr(), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(160)) as *mut u8, 160); } }
	let t2 = splat(1u32);
	let t3 = iota(0u32);
	let t4 = words1(t3);
	stj_u32(live, t2, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(108u64 as usize) as *mut u8).add(t4[j] as usize * 160));
	let t5 = splat64(x2 as u64);
	let t6 = words1(t3);
	stj_u64(live, t5, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(88u64 as usize) as *mut u8).add(t6[j] as usize * 160));
	let t7 = words1(t3);
	stj_u64(live, x3, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *mut u8).add(t7[j] as usize * 160));
	for j in 0..16 { { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(160)) as *const [u8; 160]).read_unaligned(); } }
	return res;
}

/// `bi_kept`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c14100629d6512d(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: R<1>) -> R<1> {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ia7bb7539bf7609c8(l, lid0, live, arg0, a0, x2);
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	let mut t2: R<1> = t0;
	if any(&t1) {
		let t3 = ia7bb7539bf7609c8(l, lid0, t1, arg0, a1, x2);
		t2 = R([vbslq_u32(t1[0], t3[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `runs_keys`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c3f3de696de4968(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	res = x0.wrapping_add((x0.wrapping_add(616usize) as *const u64).read_unaligned() as usize);
	return res;
}

/// `text_unicode`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c76c7b0229cf34c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<1> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	x2 = ld_u32(x1b as *const u8, t1, 40);
	let t2 = iota(x0i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t3, 40);
	let t5: R<1> = R([vcltq_u32(x2[0], t4[0])]);
	let t6 = ix_on(live, t2);
	let t7 = ld_u64(x0b as *const u8, t6, 40);
	let t8: R<1> = R([x2[0]]);
	let t9 = t7 + cat_w(t8, Z1);
	let t10 = lda_u8(t9, live);
	let t11 = splat(123i32 as u32);
	let t12: R<1> = R([vceqq_u32(t10[0], t11[0])]);
	let t13: R<1> = R([vandq_u32(t5[0], t12[0])]);
	let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
	if any(&t14) {
		let t15 = splat(1u32);
		let t16: R<1> = R([vaddq_u32(x2[0], t15[0])]);
		x3 = R([vbslq_u32(t14[0], t16[0], x3[0])]);
		x4 = R([vbslq_u32(t14[0], x3[0], x4[0])]);
		let mut t17 = t14;
		loop {
			let t18 = bits(&t17);
			if t18.count_ones() <= 2 {
				let mut t19 = t18;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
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
					let mut t23 = words1(x4);
					t23[j] = x4_j as u32;
					x4 = regs1(t23);
				}
				break;
			}
			let t24 = ix_on(t17, t2);
			let t25 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t24, 40);
			let t26: R<1> = R([vcltq_u32(x4[0], t25[0])]);
			let t27 = ix_on(t17, t2);
			let t28 = ld_u64(x0b as *const u8, t27, 40);
			let t29: R<1> = R([x4[0]]);
			let t30 = t28 + cat_w(t29, Z1);
			let t31 = lda_u8(t30, t17);
			let t32 = splat(125i32 as u32);
			let t33: R<1> = R([vcneq_u32(t31[0], t32[0])]);
			let t34: R<1> = R([vandq_u32(t26[0], t33[0])]);
			t17 = R([vandq_u32(t17[0], t34[0])]);
			if !any(&t17) { break; }
			let t35: R<1> = R([vandq_u32(t17[0], live[0])]);
			let t36 = x4;
			x4 = R([vsubq_u32(x4[0], t35[0])]);
		}
		let t37 = ix_on(t14, t2);
		let t38 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t37, 40);
		let t39: R<1> = R([vcltq_u32(x4[0], t38[0])]);
		let mut t40 = Z1;
		let t41: R<1> = R([vandq_u32(t14[0], t39[0])]);
		let t42: R<1> = R([vbicq_u32(t14[0], t39[0])]);
		{
			let t43: R<1> = R([vaddq_u32(x4[0], t15[0])]);
			t40 = R([vbslq_u32(t41[0], t43[0], t40[0])]);
		}
		{
			t40 = R([vbslq_u32(t42[0], x4[0], t40[0])]);
		}
		x5 = R([vbslq_u32(t14[0], t40[0], x5[0])]);
	}
	let t44: R<1> = R([vbicq_u32(live[0], t13[0])]);
	if any(&t44) {
		x3 = R([vbslq_u32(t44[0], x2[0], x3[0])]);
		let t45 = ix_on(t44, t2);
		let t46 = ld_u64(x0b as *const u8, t45, 40);
		let t47 = ix_on(t44, t2);
		let t48 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t47, 40);
		let t49: R<1>;
		let t50 = bits(&t44);
		if t50.count_ones() <= 2 {
			let t51 = core::mem::transmute::<R<2>, [u32; 32]>(t46);
			let t52 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let t53 = core::mem::transmute::<R<1>, [u32; 16]>(t48);
			let mut t54 = [0u32; 16];
			let mut t55 = t50;
			while t55 != 0 {
				let j = t55.trailing_zeros() as usize;
				t55 &= t55 - 1;
				let t56 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), ((t51[16 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, t52[j], t53[j], 4u32);
				t54[j] = t56;
			}
			t49 = core::mem::transmute::<[u32; 16], R<1>>(t54);
		} else {
			t49 = i10dfb54ebaf6a1b2(l, lid0, t44, t46, x2, t48, 4u32);
		}
		x5 = R([vbslq_u32(t44[0], t49[0], x5[0])]);
		x4 = R([vbslq_u32(t44[0], t49[0], x4[0])]);
		let t57 = splat(4294967295u32);
		let t58: R<1> = R([vceqq_u32(x4[0], t57[0])]);
		let t59: R<1> = R([vandq_u32(t44[0], t58[0])]);
		{
			res = R([vbslq_u32(t59[0], t57[0], res[0])]);
			live = R([vbicq_u32(live[0], t59[0])]);
		}
	}
	if any(&live) {
		let t60 = ix_on(live, t2);
		let t61 = ld_u64(x0b as *const u8, t60, 40);
		let t62: R<1>;
		let t63 = bits(&live);
		if t63.count_ones() <= 2 {
			let t64 = core::mem::transmute::<R<2>, [u32; 32]>(t61);
			let t65 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let t66 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t67 = [0u32; 16];
			let mut t68 = t63;
			while t68 != 0 {
				let j = t68.trailing_zeros() as usize;
				t68 &= t68 - 1;
				let t69 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t64[16 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t65[j], t66[j]);
				t67[j] = t69;
			}
			t62 = core::mem::transmute::<[u32; 16], R<1>>(t67);
		} else {
			t62 = i44b6451f94dd9343(l, lid0, live, t61, x3, x4);
		}
		x6 = t62;
		let t70 = words1(t0);
		stj_u32(live, x5, |j| (x1b as *mut u8).add(t70[j] as usize * 40));
		let t71 = splat(4294967295u32);
		let t72: R<1> = R([vceqq_u32(x6[0], t71[0])]);
		let t73: R<1> = R([vandq_u32(live[0], t72[0])]);
		{
			res = R([vbslq_u32(t73[0], t71[0], res[0])]);
			live = R([vbicq_u32(live[0], t73[0])]);
		}
		if any(&live) {
			let t74 = splat(55296u32);
			let t75: R<1> = R([vcgeq_u32(x6[0], t74[0])]);
			let t76 = splat(56320u32);
			let t77: R<1> = R([vcltq_u32(x6[0], t76[0])]);
			let t78: R<1> = R([vandq_u32(t75[0], t77[0])]);
			let t79 = splat(1u32);
			let t80: R<1> = R([vaddq_u32(x5[0], t79[0])]);
			let t81 = ix_on(live, t2);
			let t82 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t81, 40);
			let t83: R<1> = R([vcltq_u32(t80[0], t82[0])]);
			let t84: R<1> = R([vandq_u32(t78[0], t83[0])]);
			let t85 = ix_on(live, t2);
			let t86 = ld_u64(x0b as *const u8, t85, 40);
			let t87: R<1> = R([x5[0]]);
			let t88 = t86 + cat_w(t87, Z1);
			let t89 = lda_u8(t88, live);
			let t90 = splat(92i32 as u32);
			let t91: R<1> = R([vceqq_u32(t89[0], t90[0])]);
			let t92: R<1> = R([vandq_u32(t84[0], t91[0])]);
			let t93 = ix_on(live, t2);
			let t94 = ld_u64(x0b as *const u8, t93, 40);
			let t95: R<1> = R([vaddq_u32(x5[0], t79[0])]);
			let t96: R<1> = R([t95[0]]);
			let t97 = t94 + cat_w(t96, Z1);
			let t98 = lda_u8(t97, live);
			let t99 = splat(117i32 as u32);
			let t100: R<1> = R([vceqq_u32(t98[0], t99[0])]);
			let t101: R<1> = R([vandq_u32(t92[0], t100[0])]);
			let t102: R<1> = R([vandq_u32(live[0], t101[0])]);
			if any(&t102) {
				let t103 = ix_on(t102, t2);
				let t104 = ld_u64(x0b as *const u8, t103, 40);
				let t105 = splat(2u32);
				let t106: R<1> = R([vaddq_u32(x5[0], t105[0])]);
				let t107 = ix_on(t102, t2);
				let t108 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t107, 40);
				let t109: R<1>;
				let t110 = bits(&t102);
				if t110.count_ones() <= 2 {
					let t111 = core::mem::transmute::<R<2>, [u32; 32]>(t104);
					let t112 = core::mem::transmute::<R<1>, [u32; 16]>(t106);
					let t113 = core::mem::transmute::<R<1>, [u32; 16]>(t108);
					let mut t114 = [0u32; 16];
					let mut t115 = t110;
					while t115 != 0 {
						let j = t115.trailing_zeros() as usize;
						t115 &= t115 - 1;
						let t116 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), ((t111[16 + j] as u64) << 32 | t111[j] as u64) as usize as *const u8, t112[j], t113[j], 4u32);
						t114[j] = t116;
					}
					t109 = core::mem::transmute::<[u32; 16], R<1>>(t114);
				} else {
					t109 = i10dfb54ebaf6a1b2(l, lid0, t102, t104, t106, t108, 4u32);
				}
				x7 = t109;
				let t117: R<1> = R([vceqq_u32(x7[0], t71[0])]);
				let mut t118 = Z1;
				let t119: R<1> = R([vandq_u32(t102[0], t117[0])]);
				let t120: R<1> = R([vbicq_u32(t102[0], t117[0])]);
				{
					t118 = R([vbslq_u32(t119[0], t71[0], t118[0])]);
				}
				if any(&t120) {
					let t121 = ix_on(t120, t2);
					let t122 = ld_u64(x0b as *const u8, t121, 40);
					let t123: R<1> = R([vaddq_u32(x5[0], t105[0])]);
					let t124: R<1>;
					let t125 = bits(&t120);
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
						t124 = i44b6451f94dd9343(l, lid0, t120, t122, t123, x7);
					}
					t118 = R([vbslq_u32(t120[0], t124[0], t118[0])]);
				}
				x8 = t118;
				let t132: R<1> = R([vcgeq_u32(x8[0], t76[0])]);
				let t133 = splat(57344u32);
				let t134: R<1> = R([vcltq_u32(x8[0], t133[0])]);
				let t135: R<1> = R([vandq_u32(t132[0], t134[0])]);
				let t136: R<1> = R([vandq_u32(t102[0], t135[0])]);
				if any(&t136) {
					let t137 = words1(t0);
					stj_u32(t136, x7, |j| (x1b as *mut u8).add(t137[j] as usize * 40));
					let t138: R<1> = R([vsubq_u32(x6[0], t74[0])]);
					let t139: R<1> = R([vshlq_u32(t138[0], vdupq_n_s32((10u32 & 31) as i32))]);
					let t140 = splat(65536u32);
					let t141: R<1> = R([vaddq_u32(t140[0], t139[0])]);
					let t142: R<1> = R([vsubq_u32(x8[0], t76[0])]);
					let t143: R<1> = R([vaddq_u32(t141[0], t142[0])]);
					res = R([vbslq_u32(t136[0], t143[0], res[0])]);
					live = R([vbicq_u32(live[0], t136[0])]);
				}
			}
			if any(&live) {
				let t144: R<1>;
				let t145 = bits(&live);
				if t145.count_ones() <= 2 {
					let t146 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
					let mut t147 = [0u32; 16];
					let mut t148 = t145;
					while t148 != 0 {
						let j = t148.trailing_zeros() as usize;
						t148 &= t148 - 1;
						let t149 = i79dee5d0bcb56b80(l, lid0, splat(u32::MAX), t146[j]);
						t147[j] = if t149 { u32::MAX } else { 0 };
					}
					t144 = core::mem::transmute::<[u32; 16], R<1>>(t147);
				} else {
					t144 = i917c19a67cad7346(l, lid0, live, x6);
				}
				let mut t150 = Z1;
				let t151: R<1> = R([vandq_u32(live[0], t144[0])]);
				let t152: R<1> = R([vbicq_u32(live[0], t144[0])]);
				{
					t150 = R([vbslq_u32(t151[0], x6[0], t150[0])]);
				}
				{
					t150 = R([vbslq_u32(t152[0], t71[0], t150[0])]);
				}
				res = R([vbslq_u32(live[0], t150[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `ix_entry`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c81137562a3e568(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>) -> R<1> {
    let a0: u32 = (x1.wrapping_add(208usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = idbd574e8f70b9cd0(l, lid0, live, x0, a0.wrapping_add(112u32), 8u32);
	let t1 = splat(120u32);
	let t2: R<1> = R([vmulq_u32(x2[0], t1[0])]);
	let t3 = splat(t0);
	res = R([vaddq_u32(t3[0], t2[0])]);
	return res;
}

/// `k0_item`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c9ec9d5ae3688e5(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: R<1>, x4: &mut [R<2>; 25], x5: &mut R<1>) -> R<1> {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i57debe07090db760(l, lid0, live, arg0, arg2);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = iedeb8262966b3b5c(l, lid0, live, x7);
	let t0 = ifaeaa7447b81b56f(l, lid0, live, x9);
	let t1 = i6874341529fc457a(l, lid0, live, x6, x9);
	let t2 = splat(2u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t4 = Z1;
	let t5: R<1> = R([vaddq_u32(t3[0], t4[0])]);
	let t6 = splat(4u32);
	let t7: R<1> = R([vmulq_u32(t6[0], t5[0])]);
	let t8 = splat(t0.wrapping_add(32u32.wrapping_mul(t1)));
	let t9: R<1> = R([vaddq_u32(t8[0], t7[0])]);
	let t10 = ix_on(live, t9);
	let t11 = ld_u32(x6 as *const u8, t10, 1);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t11[0], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0].0[0])]);
	let t12 = icc216d22b187f4fa(l, lid0, live, arg0, x7, x8, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
	let t13 = iota(0u32);
	let t14 = ix_on(live, t13);
	let t15 = ld_u64((t12.as_ptr() as *const u8) as *const u8, t14, 168);
	(*x4)[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t15[r], (*x4)[0][r])));
	let t16 = ix_on(live, t13);
	let t17 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(8) as *const u8, t16, 168);
	(*x4)[1] = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], (*x4)[1][r])));
	let t18 = ix_on(live, t13);
	let t19 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(16) as *const u8, t18, 168);
	(*x4)[2] = R(core::array::from_fn(|r| vbslq_u32(live[0], t19[r], (*x4)[2][r])));
	let t20 = ix_on(live, t13);
	let t21 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(24) as *const u8, t20, 168);
	(*x4)[3] = R(core::array::from_fn(|r| vbslq_u32(live[0], t21[r], (*x4)[3][r])));
	let t22 = ix_on(live, t13);
	let t23 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(32) as *const u8, t22, 168);
	(*x4)[4] = R(core::array::from_fn(|r| vbslq_u32(live[0], t23[r], (*x4)[4][r])));
	let t24 = ix_on(live, t13);
	let t25 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(40) as *const u8, t24, 168);
	(*x4)[5] = R(core::array::from_fn(|r| vbslq_u32(live[0], t25[r], (*x4)[5][r])));
	let t26 = ix_on(live, t13);
	let t27 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(48) as *const u8, t26, 168);
	(*x4)[6] = R(core::array::from_fn(|r| vbslq_u32(live[0], t27[r], (*x4)[6][r])));
	let t28 = ix_on(live, t13);
	let t29 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(56) as *const u8, t28, 168);
	(*x4)[7] = R(core::array::from_fn(|r| vbslq_u32(live[0], t29[r], (*x4)[7][r])));
	let t30 = ix_on(live, t13);
	let t31 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(64) as *const u8, t30, 168);
	(*x4)[8] = R(core::array::from_fn(|r| vbslq_u32(live[0], t31[r], (*x4)[8][r])));
	let t32 = ix_on(live, t13);
	let t33 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(72) as *const u8, t32, 168);
	(*x4)[9] = R(core::array::from_fn(|r| vbslq_u32(live[0], t33[r], (*x4)[9][r])));
	let t34 = ix_on(live, t13);
	let t35 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(80) as *const u8, t34, 168);
	(*x4)[10] = R(core::array::from_fn(|r| vbslq_u32(live[0], t35[r], (*x4)[10][r])));
	let t36 = ix_on(live, t13);
	let t37 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(88) as *const u8, t36, 168);
	(*x4)[11] = R(core::array::from_fn(|r| vbslq_u32(live[0], t37[r], (*x4)[11][r])));
	let t38 = ix_on(live, t13);
	let t39 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(96) as *const u8, t38, 168);
	(*x4)[12] = R(core::array::from_fn(|r| vbslq_u32(live[0], t39[r], (*x4)[12][r])));
	let t40 = ix_on(live, t13);
	let t41 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(104) as *const u8, t40, 168);
	(*x4)[13] = R(core::array::from_fn(|r| vbslq_u32(live[0], t41[r], (*x4)[13][r])));
	let t42 = ix_on(live, t13);
	let t43 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(112) as *const u8, t42, 168);
	(*x4)[14] = R(core::array::from_fn(|r| vbslq_u32(live[0], t43[r], (*x4)[14][r])));
	let t44 = ix_on(live, t13);
	let t45 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(120) as *const u8, t44, 168);
	(*x4)[15] = R(core::array::from_fn(|r| vbslq_u32(live[0], t45[r], (*x4)[15][r])));
	let t46 = ix_on(live, t13);
	let t47 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(128) as *const u8, t46, 168);
	(*x4)[16] = R(core::array::from_fn(|r| vbslq_u32(live[0], t47[r], (*x4)[16][r])));
	let t48 = ix_on(live, t13);
	let t49 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(136) as *const u8, t48, 168);
	(*x4)[17] = R(core::array::from_fn(|r| vbslq_u32(live[0], t49[r], (*x4)[17][r])));
	let t50 = ix_on(live, t13);
	let t51 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(144) as *const u8, t50, 168);
	(*x4)[18] = R(core::array::from_fn(|r| vbslq_u32(live[0], t51[r], (*x4)[18][r])));
	let t52 = ix_on(live, t13);
	let t53 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(152) as *const u8, t52, 168);
	(*x4)[19] = R(core::array::from_fn(|r| vbslq_u32(live[0], t53[r], (*x4)[19][r])));
	let t54 = ix_on(live, t13);
	let t55 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(160) as *const u8, t54, 168);
	(*x4)[20] = R(core::array::from_fn(|r| vbslq_u32(live[0], t55[r], (*x4)[20][r])));
	let t56 = iad27f547e8f12d89(l, lid0, live, x7, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
	(*x4)[21] = R(core::array::from_fn(|r| vbslq_u32(live[0], t56[r], (*x4)[21][r])));
	let t57 = splat64(((x6.wrapping_add(384usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[22] = R(core::array::from_fn(|r| vbslq_u32(live[0], t57[r], (*x4)[22][r])));
	let t58 = splat64(((x6.wrapping_add(388usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[23] = R(core::array::from_fn(|r| vbslq_u32(live[0], t58[r], (*x4)[23][r])));
	let t59 = splat64(((x6.wrapping_add(392usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[24] = R(core::array::from_fn(|r| vbslq_u32(live[0], t59[r], (*x4)[24][r])));
	let t60 = ifaeaa7447b81b56f(l, lid0, live, x9);
	let t61 = i6874341529fc457a(l, lid0, live, x6, x9);
	let t62: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t63 = splat(1u32);
	let t64: R<1> = R([vaddq_u32(t62[0], t63[0])]);
	let t65: R<1> = R([vmulq_u32(t6[0], t64[0])]);
	let t66 = splat(t60.wrapping_add(32u32.wrapping_mul(t61)));
	let t67: R<1> = R([vaddq_u32(t66[0], t65[0])]);
	let t68 = ix_on(live, t67);
	res = ld_u32(x6 as *const u8, t68, 1);
	return res;
}

/// `sk_rank_put`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d180aa8a3427080(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: u64) {
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x3 = i2359ab7ea0ed9f54(l, lid0, live, x1);
	let t0 = i5aa00a19c3fbfef0(l, lid0, live, x3);
	let t1 = ie4bbd2ef4cb219d2(l, lid0, live, x3);
	let t2 = if322c36acae7367f(l, lid0, live, t0, t1);
	let t3 = ix_on(live, t2);
	let t4 = x0.wrapping_add(51536usize) as *const u32;
	let mut t5 = Z1;
	let t6 = words1(t3);
	t5 = ldj_u32(|j| t4.add(t6[j] as usize) as *const u8);
	let t7 = splat(x2 as u32);
	let t8: R<1> = R([vaddq_u32(t5[0], t7[0])]);
	let t9 = words1(t2);
	stj_u32(live, t8, |j| (x0.wrapping_add(51536usize) as *mut u32).add(t9[j] as usize) as *mut u8);
}

/// `row_before`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d7b818268a8f4b4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2b: *const u8, x2i: R<1>, x3: R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x4 < a0 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		x5 = (a1.wrapping_add((x4 as u64) as usize) as *const u8).read_unaligned() as u32;
		let t2 = splat(x5);
		x6 = i0d508f3fbeb4a3ab(l, lid0, t0, x0, x1, t2);
		let t3 = splat(x5);
		x7 = i709e787f9b16a837(l, lid0, t0, x2b, x2i, x3, t3);
		let t4 = ne64(x6, x7);
		let t5: R<1> = R([vandq_u32(t0[0], t4[0])]);
		{
			let t6 = lt64s(x6, x7);
			res = R([vbslq_u32(t5[0], t6[0], res[0])]);
			live = R([vbicq_u32(live[0], t5[0])]);
		}
		let t7: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t8 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t9[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `text_utf8`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d881ea48724f194(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: &mut R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1: R<1> = R([vcltq_u32(x0[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t2[0], x0[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t3 = splat(1u32);
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = splat(2048u32);
		let t5: R<1> = R([vcltq_u32(x0[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
		if any(&t6) {
			let t7: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
			let t8 = splat(192u32);
			let t9: R<1> = R([vorrq_u32(t8[0], t7[0])]);
			let t10 = splat(63u32);
			let t11: R<1> = R([vandq_u32(x0[0], t10[0])]);
			let t12: R<1> = R([vorrq_u32(t0[0], t11[0])]);
			let t13: R<1> = R([vshlq_u32(t12[0], vdupq_n_s32((8u32 & 31) as i32))]);
			let t14: R<1> = R([vorrq_u32(t9[0], t13[0])]);
			(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t6[0], t14[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
			let t15 = splat(2u32);
			res = R([vbslq_u32(t6[0], t15[0], res[0])]);
			live = R([vbicq_u32(live[0], t6[0])]);
		}
		if any(&live) {
			let t16 = splat(65536u32);
			let t17: R<1> = R([vcltq_u32(x0[0], t16[0])]);
			let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
			if any(&t18) {
				let t19: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
				let t20 = splat(224u32);
				let t21: R<1> = R([vorrq_u32(t20[0], t19[0])]);
				let t22: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
				let t23 = splat(63u32);
				let t24: R<1> = R([vandq_u32(t22[0], t23[0])]);
				let t25: R<1> = R([vorrq_u32(t0[0], t24[0])]);
				let t26: R<1> = R([vshlq_u32(t25[0], vdupq_n_s32((8u32 & 31) as i32))]);
				let t27: R<1> = R([vorrq_u32(t21[0], t26[0])]);
				let t28: R<1> = R([vandq_u32(x0[0], t23[0])]);
				let t29: R<1> = R([vorrq_u32(t0[0], t28[0])]);
				let t30: R<1> = R([vshlq_u32(t29[0], vdupq_n_s32((16u32 & 31) as i32))]);
				let t31: R<1> = R([vorrq_u32(t27[0], t30[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t18[0], t31[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t32 = splat(3u32);
				res = R([vbslq_u32(t18[0], t32[0], res[0])]);
				live = R([vbicq_u32(live[0], t18[0])]);
			}
			if any(&live) {
				let t33: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32)))]);
				let t34 = splat(240u32);
				let t35: R<1> = R([vorrq_u32(t34[0], t33[0])]);
				let t36: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
				let t37 = splat(63u32);
				let t38: R<1> = R([vandq_u32(t36[0], t37[0])]);
				let t39: R<1> = R([vorrq_u32(t0[0], t38[0])]);
				let t40: R<1> = R([vshlq_u32(t39[0], vdupq_n_s32((8u32 & 31) as i32))]);
				let t41: R<1> = R([vorrq_u32(t35[0], t40[0])]);
				let t42: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
				let t43: R<1> = R([vandq_u32(t42[0], t37[0])]);
				let t44: R<1> = R([vorrq_u32(t0[0], t43[0])]);
				let t45: R<1> = R([vshlq_u32(t44[0], vdupq_n_s32((16u32 & 31) as i32))]);
				let t46: R<1> = R([vorrq_u32(t41[0], t45[0])]);
				let t47: R<1> = R([vandq_u32(x0[0], t37[0])]);
				let t48: R<1> = R([vorrq_u32(t0[0], t47[0])]);
				let t49: R<1> = R([vshlq_u32(t48[0], vdupq_n_s32((24u32 & 31) as i32))]);
				let t50: R<1> = R([vorrq_u32(t46[0], t49[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t50[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t51 = splat(4u32);
				res = R([vbslq_u32(live[0], t51[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `clif_rows_at`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7dbd28fc899b0f43(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = (x0.wrapping_add((x4.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	x8 = icfa297f5b042d1cb(l, lid0, live, x0, x4, x6);
	x9 = i5c06cd8fdc5c23b4(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `clif_f16_number`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7dd8094e76f362e4(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<1>) -> R<1> {
	let [mut x3, mut x4, mut x5] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x2[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	let t1 = i11147e2cfb25aaf0(l, lid0, live, x0, &mut (*x1), 0u32, t0);
	let t2 = splat(1023u32);
	let t3: R<1> = R([vandq_u32(x2[0], t2[0])]);
	let t4 = ic78b82b75579f94e(l, lid0, live, x0, &mut (*x1), t1, t3, 1u32);
	x3 = R([t4[0]]);
	x4 = i8b1d068e472eaaf5(l, lid0, live, x0, &mut (*x1), 76u32);
	let t5: R<1> = R([vcltq_u32(x3[0], x4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		res = R([vbslq_u32(t6[0], x3[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t7 = i54b9f244462bc013(l, lid0, live, x0, &mut (*x1), 0u32, x2);
		x5 = R([t7[0]]);
		let t8: R<1> = R([vsubq_u32(x3[0], x4[0])]);
		let t9 = i8b1d068e472eaaf5(l, lid0, live, x0, &mut (*x1), 80u32);
		let t10: R<1> = R([vmulq_u32(t8[0], t9[0])]);
		let t11: R<1> = R([vaddq_u32(x4[0], t10[0])]);
		let t12: R<1> = R([vaddq_u32(t11[0], x5[0])]);
		res = R([vbslq_u32(live[0], t12[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ukl_atomic_cas`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7de927e637aaac8c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
	let t2 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
	let mut t3 = [0u32; 16];
	let t4 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t4[j] != 0 { t3[j] = AtomicU32::from_ptr((((t0[16 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).compare_exchange(t1[j] as u32, t2[j] as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	res = R([vld1q_u32(t3.as_ptr().add(0))]);
	return res;
}

/// `k0_walk`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7dfeb24f9ae6d9ee(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1b: *const u8, x1i: u32, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let mut x4: *const u8 = core::ptr::null();
	let mut x20: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x21, mut x22] = [Z1; 16];
	let mut x8 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i48ac1d62708cd6e7(l, lid0, live, &mut (*x0), x2);
	let t1 = splat(21u32);
	let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let mut t4 = t3;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t4[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
			let t5 = splat(4u32);
			res = R([vbslq_u32(t4[0], t5[0], res[0])]);
			live = R([vbicq_u32(live[0], t4[0])]);
			t4 = R([vandq_u32(t4[0], live[0])]);
			if any(&t4) {
				let t6 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t4 = R([vandq_u32(t4[0], t6[0])]);
			}
			if !any(&t4) { break; }
		}
	}
	if any(&live) {
		let t7 = splat(4294967295u32);
		x5 = t7;
		let t8 = Z1;
		x6 = t8;
		x7 = ie19e89d2597f780d(l, lid0, live, &mut (*x0), x2);
		let mut t9 = live;
		loop {
			let t10: R<1> = R([vcneq_u32(x7[0], t7[0])]);
			t9 = R([vandq_u32(t9[0], t10[0])]);
			if !any(&t9) { break; }
			let t11 = i3fb7dcb080539139(l, lid0, t9, &mut (*x0), x7);
			let t12 = splat(26u32);
			let t13: R<1> = R([vceqq_u32(t11[0], t12[0])]);
			let t14: R<1> = R([vandq_u32(t9[0], t13[0])]);
			{
				let t15: R<1> = R([vceqq_u32(x6[0], t8[0])]);
				let mut t16 = Z1;
				let t17: R<1> = R([vandq_u32(t14[0], t15[0])]);
				let t18: R<1> = R([vbicq_u32(t14[0], t15[0])]);
				{
					t16 = R([vbslq_u32(t17[0], x7[0], t16[0])]);
				}
				{
					t16 = R([vbslq_u32(t18[0], x5[0], t16[0])]);
				}
				x5 = R([vbslq_u32(t14[0], t16[0], x5[0])]);
				let t19 = x6;
				x6 = R([vsubq_u32(x6[0], t14[0])]);
			}
			let t20: R<1> = R([vandq_u32(t9[0], live[0])]);
			x7 = i503ec0dac976738b(l, lid0, t20, &mut (*x0), x2, x7);
		}
		let t21 = splat(1u32);
		let t22: R<1> = R([vcneq_u32(x6[0], t21[0])]);
		let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
		if any(&t23) {
			let mut t24 = t23;
			loop {
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t24[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
				let t25 = splat(5u32);
				res = R([vbslq_u32(t24[0], t25[0], res[0])]);
				live = R([vbicq_u32(live[0], t24[0])]);
				t24 = R([vandq_u32(t24[0], live[0])]);
				if any(&t24) {
					let t26 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t24 = R([vandq_u32(t24[0], t26[0])]);
				}
				if !any(&t24) { break; }
			}
		}
		if any(&live) {
			let t27 = id092bc5219ac56b3(l, lid0, live, &mut (*x0), x5, 29u32);
			let t28: R<1> = R([vcneq_u32(t27[0], t7[0])]);
			let t29: R<1> = R([vandq_u32(live[0], t28[0])]);
			if any(&t29) {
				let mut t30 = t29;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t30[0], x5[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
					let t31 = splat(6u32);
					res = R([vbslq_u32(t30[0], t31[0], res[0])]);
					live = R([vbicq_u32(live[0], t30[0])]);
					t30 = R([vandq_u32(t30[0], live[0])]);
					if any(&t30) {
						let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t30 = R([vandq_u32(t30[0], t32[0])]);
					}
					if !any(&t30) { break; }
				}
			}
			if any(&live) {
				let t33 = id092bc5219ac56b3(l, lid0, live, &mut (*x0), x2, 28u32);
				let t34: R<1> = R([vcneq_u32(t33[0], t7[0])]);
				let t35: R<1> = R([vandq_u32(live[0], t34[0])]);
				if any(&t35) {
					let mut t36 = t35;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t36[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
						let t37 = splat(7u32);
						res = R([vbslq_u32(t36[0], t37[0], res[0])]);
						live = R([vbicq_u32(live[0], t36[0])]);
						t36 = R([vandq_u32(t36[0], live[0])]);
						if any(&t36) {
							let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t36 = R([vandq_u32(t36[0], t38[0])]);
						}
						if !any(&t36) { break; }
					}
				}
				if any(&live) {
					let mut t39 = live;
					loop {
						x9 = i38f59717401ff75a(l, lid0, t39, &mut (*x0), x5, &mut x8, &mut (*x3));
						let t40: R<1> = R([vcneq_u32(x9[0], t7[0])]);
						let t41: R<1> = R([vandq_u32(t39[0], t40[0])]);
						{
							res = R([vbslq_u32(t41[0], x9[0], res[0])]);
							live = R([vbicq_u32(live[0], t41[0])]);
						}
						t39 = R([vandq_u32(t39[0], live[0])]);
						if any(&t39) {
							let t42 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t39 = R([vandq_u32(t39[0], t42[0])]);
						}
						if !any(&t39) { break; }
					}
					if any(&live) {
						let t43 = cat_w(lo(x2), Z1);
						let t44 = splat64(0i64 as u64);
						i84c3530f13082068(l, lid0, live, x1b, x1i, 0u32, (*x0)[21], t43, x8, 0i64, t44, t44);
						x10 = id092bc5219ac56b3(l, lid0, live, &mut (*x0), x5, 30u32);
						let t45: R<1> = R([vcneq_u32(x10[0], t7[0])]);
						let t46: R<1> = R([vandq_u32(live[0], t45[0])]);
						if any(&t46) {
							let mut t47 = t46;
							loop {
								let t48 = splat((-1i32) as u32);
								x11 = i1faadb7a3cd1b98a(l, lid0, t47, &mut (*x0), x1b, x1i, x2, t48, x10, &mut (*x3));
								let t49: R<1> = R([vcneq_u32(x11[0], t7[0])]);
								let t50: R<1> = R([vandq_u32(t47[0], t49[0])]);
								{
									res = R([vbslq_u32(t50[0], x11[0], res[0])]);
									live = R([vbicq_u32(live[0], t50[0])]);
								}
								t47 = R([vandq_u32(t47[0], live[0])]);
								if any(&t47) {
									let t51 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									t47 = R([vandq_u32(t47[0], t51[0])]);
								}
								if !any(&t47) { break; }
							}
						}
						if any(&live) {
							x12 = id092bc5219ac56b3(l, lid0, live, &mut (*x0), x2, 27u32);
							let t52: R<1> = R([vceqq_u32(x12[0], t7[0])]);
							let t53: R<1> = R([vandq_u32(live[0], t52[0])]);
							{
								res = R([vbslq_u32(t53[0], t7[0], res[0])]);
								live = R([vbicq_u32(live[0], t53[0])]);
							}
							if any(&live) {
								let t54 = i48ac1d62708cd6e7(l, lid0, live, &mut (*x0), x12);
								let t55 = splat(23u32);
								let t56: R<1> = R([vcneq_u32(t54[0], t55[0])]);
								let t57: R<1> = R([vandq_u32(live[0], t56[0])]);
								if any(&t57) {
									let mut t58 = t57;
									loop {
										(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t58[0], x12[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
										let t59 = splat(8u32);
										res = R([vbslq_u32(t58[0], t59[0], res[0])]);
										live = R([vbicq_u32(live[0], t58[0])]);
										t58 = R([vandq_u32(t58[0], live[0])]);
										if any(&t58) {
											let t60 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t58 = R([vandq_u32(t58[0], t60[0])]);
										}
										if !any(&t58) { break; }
									}
								}
								if any(&live) {
									x13 = splat(0i32 as u32);
									x14 = ie19e89d2597f780d(l, lid0, live, &mut (*x0), x12);
									let mut t61 = live;
									loop {
										let t62: R<1> = R([vcneq_u32(x14[0], t7[0])]);
										t61 = R([vandq_u32(t61[0], t62[0])]);
										if !any(&t61) { break; }
										let mut t63 = Z1;
										let t64 = i724363eeb1150a66(l, lid0, t61, &mut (*x0), x14);
										let t65: R<1> = R([vmvnq_u32(t64[0])]);
										let t66: R<1> = R([vandq_u32(t61[0], t65[0])]);
										if any(&t66) {
											t63 = R([vorrq_u32(t63[0], t66[0])]);
										}
										let t67: R<1> = R([vbicq_u32(vandq_u32(t61[0], live[0]), t63[0])]);
										if any(&t67) {
											x15 = i48ac1d62708cd6e7(l, lid0, t67, &mut (*x0), x14);
											let t68 = splat(25u32);
											let t69: R<1> = R([vceqq_u32(x15[0], t68[0])]);
											let t70: R<1> = R([vandq_u32(t67[0], t69[0])]);
											if any(&t70) {
												let mut t71 = t70;
												loop {
													let t72 = (*x0)[22];
													x16 = i7f617508766748d7(l, lid0, t71, &mut (*x0), x1b, x1i, x2, x13, t72, x14, &mut (*x3));
													let t73: R<1> = R([vcneq_u32(x16[0], t7[0])]);
													let t74: R<1> = R([vandq_u32(t71[0], t73[0])]);
													{
														res = R([vbslq_u32(t74[0], x16[0], res[0])]);
														live = R([vbicq_u32(live[0], t74[0])]);
													}
													t71 = R([vandq_u32(t71[0], live[0])]);
													if any(&t71) {
														let t75 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t71 = R([vandq_u32(t71[0], t75[0])]);
													}
													if !any(&t71) { break; }
												}
											}
											let t76: R<1> = R([vbicq_u32(t67[0], t69[0])]);
											if any(&t76) {
												let t77 = splat(26u32);
												let t78: R<1> = R([vceqq_u32(x15[0], t77[0])]);
												let t79: R<1> = R([vandq_u32(t76[0], t78[0])]);
												if any(&t79) {
													x17 = id092bc5219ac56b3(l, lid0, t79, &mut (*x0), x14, 33u32);
													let t80: R<1> = R([vceqq_u32(x17[0], t7[0])]);
													let t81: R<1> = R([vandq_u32(t79[0], t80[0])]);
													if any(&t81) {
														let mut t82 = t81;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t82[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
															let t83 = splat(9u32);
															res = R([vbslq_u32(t82[0], t83[0], res[0])]);
															live = R([vbicq_u32(live[0], t82[0])]);
															t82 = R([vandq_u32(t82[0], live[0])]);
															if any(&t82) {
																let t84 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t82 = R([vandq_u32(t82[0], t84[0])]);
															}
															if !any(&t82) { break; }
														}
													}
													let t85: R<1> = R([vbicq_u32(vandq_u32(t79[0], live[0]), t63[0])]);
													if any(&t85) {
														let t86 = i48ac1d62708cd6e7(l, lid0, t85, &mut (*x0), x17);
														let t87: R<1> = R([vcneq_u32(t86[0], t68[0])]);
														let t88: R<1> = R([vandq_u32(t85[0], t87[0])]);
														if any(&t88) {
															let mut t89 = t88;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t89[0], x17[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																let t90 = splat(10u32);
																res = R([vbslq_u32(t89[0], t90[0], res[0])]);
																live = R([vbicq_u32(live[0], t89[0])]);
																t89 = R([vandq_u32(t89[0], live[0])]);
																if any(&t89) {
																	let t91 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t89 = R([vandq_u32(t89[0], t91[0])]);
																}
																if !any(&t89) { break; }
															}
														}
														let t92: R<1> = R([vbicq_u32(vandq_u32(t85[0], live[0]), t63[0])]);
														if any(&t92) {
															let mut t93 = t92;
															loop {
																let t94 = (*x0)[23];
																x18 = i7f617508766748d7(l, lid0, t93, &mut (*x0), x1b, x1i, x2, x13, t94, x17, &mut (*x3));
																let t95: R<1> = R([vcneq_u32(x18[0], t7[0])]);
																let t96: R<1> = R([vandq_u32(t93[0], t95[0])]);
																{
																	res = R([vbslq_u32(t96[0], x18[0], res[0])]);
																	live = R([vbicq_u32(live[0], t96[0])]);
																}
																t93 = R([vandq_u32(t93[0], live[0])]);
																if any(&t93) {
																	let t97 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t93 = R([vandq_u32(t93[0], t97[0])]);
																}
																if !any(&t93) { break; }
															}
														}
													}
												}
												let t98: R<1> = R([vbicq_u32(t76[0], t78[0])]);
												if any(&t98) {
													let t99 = splat(27u32);
													let t100: R<1> = R([vceqq_u32(x15[0], t99[0])]);
													let t101: R<1> = R([vandq_u32(t98[0], t100[0])]);
													if any(&t101) {
														x19 = id092bc5219ac56b3(l, lid0, t101, &mut (*x0), x14, 35u32);
														let t102: R<1> = R([vceqq_u32(x19[0], t7[0])]);
														let t103: R<1> = R([vandq_u32(t101[0], t102[0])]);
														if any(&t103) {
															let mut t104 = t103;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t104[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																let t105 = splat(11u32);
																res = R([vbslq_u32(t104[0], t105[0], res[0])]);
																live = R([vbicq_u32(live[0], t104[0])]);
																t104 = R([vandq_u32(t104[0], live[0])]);
																if any(&t104) {
																	let t106 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t104 = R([vandq_u32(t104[0], t106[0])]);
																}
																if !any(&t104) { break; }
															}
														}
														let t107: R<1> = R([vbicq_u32(vandq_u32(t101[0], live[0]), t63[0])]);
														if any(&t107) {
															let t108 = sx64(x13);
															let t109 = ie8a881b8ff706423(l, lid0, t107, &mut (*x0), x19);
															let t110 = cat_w(lo(x2), Z1);
															i84c3530f13082068(l, lid0, t107, x1b, x1i, 1u32, (*x0)[21], t110, t108, (-1i32) as i64, (*x0)[24], t109);
															x20 = 0u32;
															let mut t111 = t107;
															loop {
																let t112 = splat(if x20 < 2u32 { u32::MAX } else { 0 });
																t111 = R([vandq_u32(t111[0], t112[0])]);
																if !any(&t111) { break; }
																let t113: u32;
																if ((x20) == (0u32)) {
																	t113 = 34u32;
																} else {
																	t113 = 36u32;
																}
																x21 = id092bc5219ac56b3(l, lid0, t111, &mut (*x0), x14, t113);
																let t114: R<1> = R([vceqq_u32(x21[0], t7[0])]);
																let t115: R<1> = R([vandq_u32(t111[0], t114[0])]);
																if any(&t115) {
																	let mut t116 = t115;
																	loop {
																		(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t116[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																		let t117 = splat(12u32);
																		res = R([vbslq_u32(t116[0], t117[0], res[0])]);
																		live = R([vbicq_u32(live[0], t116[0])]);
																		t116 = R([vandq_u32(t116[0], live[0])]);
																		if any(&t116) {
																			let t118 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t116 = R([vandq_u32(t116[0], t118[0])]);
																		}
																		if !any(&t116) { break; }
																	}
																}
																let t119: R<1> = R([vandq_u32(t111[0], live[0])]);
																if any(&t119) {
																	let t120 = sx64(x13);
																	let t121 = cat_w(lo(x2), Z1);
																	let t122 = splat64((x20 as i64) as u64);
																	let t123 = cat_w(lo(x21), Z1);
																	i84c3530f13082068(l, lid0, t119, x1b, x1i, 2u32, (*x0)[21], t121, t120, (-1i32) as i64, t122, t123);
																	let mut t124 = t119;
																	loop {
																		x22 = ia88bb6e1ad3c722a(l, lid0, t124, &mut (*x0), x1b, x1i, x21, &mut (*x3));
																		let t125: R<1> = R([vcneq_u32(x22[0], t7[0])]);
																		let t126: R<1> = R([vandq_u32(t124[0], t125[0])]);
																		{
																			res = R([vbslq_u32(t126[0], x22[0], res[0])]);
																			live = R([vbicq_u32(live[0], t126[0])]);
																		}
																		t124 = R([vandq_u32(t124[0], live[0])]);
																		if any(&t124) {
																			let t127 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t124 = R([vandq_u32(t124[0], t127[0])]);
																		}
																		if !any(&t124) { break; }
																	}
																}
																let t128: R<1> = R([vandq_u32(t111[0], live[0])]);
																let t129 = x20;
																x20 = x20.wrapping_add(1u32);
																t111 = R([vandq_u32(t111[0], live[0])]);
															}
														}
													}
													let t130: R<1> = R([vbicq_u32(t98[0], t100[0])]);
													if any(&t130) {
														let mut t131 = t130;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t131[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
															let t132 = splat(13u32);
															res = R([vbslq_u32(t131[0], t132[0], res[0])]);
															live = R([vbicq_u32(live[0], t131[0])]);
															t131 = R([vandq_u32(t131[0], live[0])]);
															if any(&t131) {
																let t133 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t131 = R([vandq_u32(t131[0], t133[0])]);
															}
															if !any(&t131) { break; }
														}
													}
												}
											}
											let t134: R<1> = R([vbicq_u32(vandq_u32(t67[0], live[0]), t63[0])]);
											if any(&t134) {
												let t135 = x13;
												x13 = R([vsubq_u32(x13[0], t134[0])]);
											}
										}
										let t136: R<1> = R([vandq_u32(t61[0], live[0])]);
										let t137 = i503ec0dac976738b(l, lid0, t136, &mut (*x0), x12, x14);
										x14 = R([vbslq_u32(t136[0], t137[0], x14[0])]);
										t61 = R([vandq_u32(t61[0], live[0])]);
									}
									if any(&live) {
										res = R([vbslq_u32(live[0], t7[0], res[0])]);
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

/// `merge_passes_more`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e2ef3ebefac13f8(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = i8d374ed90ec60160(l, lid0, splat(u32::MAX), arg0, x1, x2, 0i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i44d0312f3f0ca9ca(l, lid0, splat(u32::MAX), t1, x6_36);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i0ae9de9c8bf4cb17(l, lid0, x7_0, 12u32, x6_36);
	return res;
}

/// `own_same`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e4b655707ba4814(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: *const u8, x5: u32) -> R<1> {
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x6 < x5 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2: R<2>;
		let t3 = bits(&t0);
		if t3.count_ones() <= 2 {
			let mut t4 = [0u32; 32];
			let mut t5 = t3;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = i7e5ffe48d8d65498(l, lid0, splat(u32::MAX), x0, x1, x2, (x4.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t4[j] = vgetq_lane_u32::<0>(t6[0]);
				t4[16 + j] = vgetq_lane_u32::<0>(t6[1]);
			}
			t2 = core::mem::transmute::<[u32; 32], R<2>>(t4);
		} else {
			t2 = i7e5ffe48d8d65498(l, lid0, t0, x0, x1, x2, (x4.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		}
		let t7: R<2>;
		let t8 = bits(&t0);
		if t8.count_ones() <= 2 {
			let mut t9 = [0u32; 32];
			let mut t10 = t8;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i7e5ffe48d8d65498(l, lid0, splat(u32::MAX), x0, x1, x3, (x4.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t9[j] = vgetq_lane_u32::<0>(t11[0]);
				t9[16 + j] = vgetq_lane_u32::<0>(t11[1]);
			}
			t7 = core::mem::transmute::<[u32; 32], R<2>>(t9);
		} else {
			t7 = i7e5ffe48d8d65498(l, lid0, t0, x0, x1, x3, (x4.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		}
		let t12 = ne64(t2, t7);
		let t13: R<1> = R([vandq_u32(t0[0], t12[0])]);
		{
			let t14 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t13[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		let t15: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t16 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t17 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t17[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rel_own`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e5ffe48d8d65498(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i5dc4dbab765c1694(l, lid0, live, x0, x1.wrapping_add(40u32), x2, x3);
	return res;
}

/// `consolidate_pscan_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e6cde8a5ad28b6e(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i8d374ed90ec60160(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i44d0312f3f0ca9ca(l, lid0, live, t1, x6_36);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = 1u32;
	}
	res = t4;
	return res;
}

/// `consolidate_place_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ebc995184f6413f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = i8d374ed90ec60160(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i44d0312f3f0ca9ca(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	ib217abe3c5bd623f(l, lid0, t15.as_ptr(), t17.as_ptr(), x17, x13, x9, x10, arg8);
}

/// `consolidate_segments_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7edcf2d8004f4d96(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i8d374ed90ec60160(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i44d0312f3f0ca9ca(l, lid0, live, t1, x6_36);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = x6_36;
	return res;
}

/// `k0_atom`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f617508766748d7(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>, x4: R<2>, x5: R<1>, x6: &mut R<1>) -> R<1> {
	let [mut x8, mut x9] = [Z1; 2];
	let mut x7 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		x8 = i38f59717401ff75a(l, lid0, t0, &mut (*x0), x5, &mut x7, &mut (*x6));
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x8[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(t0[0], t2[0])]);
		{
			res = R([vbslq_u32(t3[0], x8[0], res[0])]);
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		t0 = R([vandq_u32(t0[0], live[0])]);
		if any(&t0) {
			let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			t0 = R([vandq_u32(t0[0], t4[0])]);
		}
		if !any(&t0) { break; }
	}
	if any(&live) {
		let t5 = sx64(x3);
		let t6 = cat_w(lo(x2), Z1);
		i84c3530f13082068(l, lid0, live, x1b, x1i, 1u32, (*x0)[21], t6, t5, (-1i32) as i64, x4, x7);
		x9 = id092bc5219ac56b3(l, lid0, live, &mut (*x0), x5, 30u32);
		let t7 = splat(4294967295u32);
		let t8: R<1> = R([vceqq_u32(x9[0], t7[0])]);
		let mut t9 = Z1;
		let t10: R<1> = R([vandq_u32(live[0], t8[0])]);
		let t11: R<1> = R([vbicq_u32(live[0], t8[0])]);
		{
			t9 = R([vbslq_u32(t10[0], t7[0], t9[0])]);
		}
		if any(&t11) {
			let t12 = i1faadb7a3cd1b98a(l, lid0, t11, &mut (*x0), x1b, x1i, x2, x3, x9, &mut (*x6));
			t9 = R([vbslq_u32(t11[0], t12[0], t9[0])]);
		}
		res = R([vbslq_u32(live[0], t9[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

