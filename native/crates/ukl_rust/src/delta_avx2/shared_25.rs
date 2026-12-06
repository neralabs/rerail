//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `runs_index`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i697a1fbef7f4797d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) {
	let mut x9: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x12, mut x14, mut x16, mut x18, mut x19, mut x21, mut x22, mut x24, mut x25] = [Z1; 14];
	let [mut x3, mut x4, mut x11, mut x15, mut x17, mut x20, mut x23] = [Z2; 7];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i1c5d84544a6fd7f4(l, lid0, live, x0, x1);
	i072aa7279677628a(l, lid0, live);
	x4 = i57147dbb4485bbdb(l, lid0, live, x0);
	let t0 = addrs_w(x4, live);
	let t1 = x0 + splat64(632u64);
	x5 = lda_u32(t1, live);
	let t2: R<1> = R([x3[0]]);
	x6 = R([vandq_u32(t2[0], x5[0])]);
	x7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	let mut t3 = live;
	let mut t4 = Z1;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t3 = R([vandq_u32(vbicq_u32(t3[0], t4[0]), t5[0])]);
		if !any(&t3) { break; }
		let mut t6 = Z1;
		let t7: R<1> = R([vshlq_n_u32::<2>(x6[0])]);
		let t8: R<1> = R([vshrq_n_u32::<30>(x6[0])]);
		let t9 = cat_w(t7, t8);
		let t10 = x4 + t9;
		let t11: R<1>;
		let t12 = bits(&t3);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<2>, [u32; 16]>(t10);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as u64 as usize as *const u8);
				t14[j] = t16;
			}
			t11 = core::mem::transmute::<[u32; 8], R<1>>(t14);
		} else {
			t11 = i37864869d0862691(l, lid0, t3, t10);
		}
		x8 = t11;
		let t17 = Z1;
		let t18: R<1> = R([vceqq_u32(x8[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(t3[0], t18[0])]);
		if any(&t19) {
			let t20: R<1> = R([vshlq_n_u32::<2>(x6[0])]);
			let t21: R<1> = R([vshrq_n_u32::<30>(x6[0])]);
			let t22 = cat_w(t20, t21);
			let t23 = x4 + t22;
			let t24 = splat(1u32);
			let t25: R<1> = R([vaddq_u32(x1[0], t24[0])]);
			let t26 = ifa235788f3a6c942(l, lid0, t19, t23, t17, t25);
			x8 = R([vbslq_u32(t19[0], t26[0], x8[0])]);
			let t27: R<1> = R([vceqq_u32(x8[0], t17[0])]);
			let t28: R<1> = R([vandq_u32(t19[0], t27[0])]);
			if any(&t28) {
				let t29 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				x7 = R([vbslq_u32(t28[0], t29[0], x7[0])]);
				t4 = R([vorrq_u32(t4[0], t28[0])]);
			}
			let t30: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t19[0], live[0]), t4[0]), t6[0])]);
			if any(&t30) {
				let t31 = splat(4294967295u32);
				let t32: R<1> = R([vceqq_u32(x8[0], t31[0])]);
				let t33: R<1> = R([vandq_u32(t30[0], t32[0])]);
				if any(&t33) {
					t6 = R([vorrq_u32(t6[0], t33[0])]);
				}
			}
		}
		let t34: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t3[0], live[0]), t4[0]), t6[0])]);
		if any(&t34) {
			let t35 = bits(&t34);
			if t35.count_ones() <= 2 {
				let mut t36 = t35;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					i072aa7279677628a(l, lid0, splat(u32::MAX));
				}
			} else {
				i072aa7279677628a(l, lid0, t34);
			}
			let t37 = splat(1u32);
			let t38: R<1> = R([vsubq_u32(x8[0], t37[0])]);
			let t39: R<1>;
			let t40 = bits(&t34);
			if t40.count_ones() <= 2 {
				let t41 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t42 = core::mem::transmute::<R<1>, [u32; 8]>(t38);
				let t43 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t44 = [0u32; 8];
				let mut t45 = t40;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i796fff9e652aac03(l, lid0, splat(u32::MAX), ((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, t42[j], t43[j]);
					t44[j] = if t46 { u32::MAX } else { 0 };
				}
				t39 = core::mem::transmute::<[u32; 8], R<1>>(t44);
			} else {
				t39 = i39d22d4a3cbc8516(l, lid0, t34, x0, t38, x1);
			}
			let t47: R<1> = R([vandq_u32(t34[0], t39[0])]);
			if any(&t47) {
				t4 = R([vorrq_u32(t4[0], t47[0])]);
			}
			let t48: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t34[0], live[0]), t4[0]), t6[0])]);
			if any(&t48) {
				let t49: R<1> = R([vaddq_u32(x6[0], t37[0])]);
				let t50: R<1> = R([vandq_u32(t49[0], x5[0])]);
				x6 = R([vbslq_u32(t48[0], t50[0], x6[0])]);
			}
		}
		let t51: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t4[0])]);
	}
	let t52 = x0 + splat64(608u64);
	let t53 = lda_u64(t52, live);
	let t54 = splat(4u32);
	let t55: R<1> = R([vmulq_u32(t54[0], x1[0])]);
	let t56: R<1> = R([t55[0]]);
	let t57 = t53 + cat_w(t56, Z1);
	let t58 = x0 + t57;
	sta_u32(t58, live, x6);
	let t59: R<1> = R([vandq_u32(live[0], x7[0])]);
	if any(&t59) {
		x9 = 0u32;
		let t60: R<1>;
		let t61 = bits(&t59);
		if t61.count_ones() <= 2 {
			let t62 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t63 = [0u32; 8];
			let mut t64 = t61;
			while t64 != 0 {
				let j = t64.trailing_zeros() as usize;
				t64 &= t64 - 1;
				let t65 = i26a8d1968575724a(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8);
				t63[j] = t65;
			}
			t60 = core::mem::transmute::<[u32; 8], R<1>>(t63);
		} else {
			t60 = i6cd760f636978dbc(l, lid0, t59, x0);
		}
		x10 = t60;
		loop {
			let t66 = splat(x9);
			let t67: R<1> = R([vcltq_u32(t66[0], x10[0])]);
			let t68: R<1> = R([vandq_u32(t67[0], t59[0])]);
			if !any(&t68) { break; }
			let mut t69 = Z1;
			let t70 = x0 + splat64(648u32.wrapping_add(8u32.wrapping_mul(x9)) as u64);
			x11 = lda_u64(t70, t59);
			let t71 = eq64(x11, splat64(0u64));
			let t72: R<1> = R([vandq_u32(t71[0], t59[0])]);
			if any(&t72) {
				t69 = R([vorrq_u32(t69[0], t59[0])]);
			}
			let t73: R<1> = R([vbicq_u32(vandq_u32(t59[0], live[0]), t69[0])]);
			if any(&t73) {
				let t74 = x0 + x11;
				let t75: R<2>;
				let t76 = bits(&t73);
				if t76.count_ones() <= 2 {
					let t77 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
					let t78 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
					let mut t79 = [0u32; 16];
					let mut t80 = t76;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j], x9);
						let t82: u64 = t81 as u64;
						t79[j] = t82 as u32;
						t79[8 + j] = (t82 >> 32) as u32;
					}
					t75 = core::mem::transmute::<[u32; 16], R<2>>(t79);
				} else {
					let t83 = splat(x9);
					t75 = ida10d64194e4ab8c(l, lid0, t73, x0, x1, t83);
				}
				let t84: R<1>;
				let t85 = bits(&t73);
				if t85.count_ones() <= 2 {
					let t86 = core::mem::transmute::<R<2>, [u32; 16]>(t75);
					let t87 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
					let mut t88 = [0u32; 8];
					let mut t89 = t85;
					while t89 != 0 {
						let j = t89.trailing_zeros() as usize;
						t89 &= t89 - 1;
						let t90 = i87318ad3e22927be(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as i64, t87[j]);
						t88[j] = t90;
					}
					t84 = core::mem::transmute::<[u32; 8], R<1>>(t88);
				} else {
					t84 = i3e5aa0d5c66006d2(l, lid0, t73, t75, x5);
				}
				let t91: R<1> = R([vshlq_n_u32::<2>(t84[0])]);
				let t92: R<1> = R([vshrq_n_u32::<30>(t84[0])]);
				let t93 = cat_w(t91, t92);
				let t94 = t74 + t93;
				let t95 = splat(1u32);
				let t96: R<1> = R([vaddq_u32(x1[0], t95[0])]);
				x12 = ie38ad06321b9039b(l, lid0, t73, t94, t96);
				let t97: R<2>;
				let t98 = bits(&t73);
				if t98.count_ones() <= 2 {
					let t99 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
					let t100 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
					let mut t101 = [0u32; 16];
					let mut t102 = t98;
					while t102 != 0 {
						let j = t102.trailing_zeros() as usize;
						t102 &= t102 - 1;
						let t103 = i76770aa9d4fe605b(l, lid0, splat(u32::MAX), (t99[8 + j] as u64) << 32 | t99[j] as u64, t100[j]);
						let t104: u64 = t103;
						t101[j] = t104 as u32;
						t101[8 + j] = (t104 >> 32) as u32;
					}
					t97 = core::mem::transmute::<[u32; 16], R<2>>(t101);
				} else {
					t97 = i37f75ddbc29308b4(l, lid0, t73, x11, x5);
				}
				let t105: R<1> = R([vmulq_u32(t54[0], x1[0])]);
				let t106: R<1> = R([t105[0]]);
				let t107 = t97 + cat_w(t106, Z1);
				let t108 = x0 + t107;
				sta_u32(t108, t73, x12);
			}
			let t109 = x9;
			x9 = x9.wrapping_add(1u32);
		}
	}
	let t110 = splat(0i32 as u32);
	let t111: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x2[0]), vreinterpretq_s32_u32(t110[0]))]);
	let t112: R<1> = R([vandq_u32(live[0], t111[0])]);
	{
		x13 = 0u32;
		let t113: R<1>;
		let t114 = bits(&t112);
		if t114.count_ones() <= 2 {
			let t115 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t116 = [0u32; 8];
			let mut t117 = t114;
			while t117 != 0 {
				let j = t117.trailing_zeros() as usize;
				t117 &= t117 - 1;
				let t118 = i26a8d1968575724a(l, lid0, splat(u32::MAX), ((t115[8 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8);
				t116[j] = t118;
			}
			t113 = core::mem::transmute::<[u32; 8], R<1>>(t116);
		} else {
			t113 = i6cd760f636978dbc(l, lid0, t112, x0);
		}
		x14 = t113;
		loop {
			let t119 = splat(x13);
			let t120: R<1> = R([vcltq_u32(t119[0], x14[0])]);
			let t121: R<1> = R([vandq_u32(t120[0], t112[0])]);
			if !any(&t121) { break; }
			let t122: R<2>;
			let t123 = bits(&t112);
			if t123.count_ones() <= 2 {
				let t124 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t125 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t126 = [0u32; 16];
				let mut t127 = t123;
				while t127 != 0 {
					let j = t127.trailing_zeros() as usize;
					t127 &= t127 - 1;
					let t128 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t124[8 + j] as u64) << 32 | t124[j] as u64) as usize as *const u8, t125[j], x13);
					let t129: u64 = t128 as u64;
					t126[j] = t129 as u32;
					t126[8 + j] = (t129 >> 32) as u32;
				}
				t122 = core::mem::transmute::<[u32; 16], R<2>>(t126);
			} else {
				let t130 = splat(x13);
				t122 = ida10d64194e4ab8c(l, lid0, t112, x0, x1, t130);
			}
			x15 = t122;
			let t131 = x0 + splat64(376u32.wrapping_add(x13) as u64);
			let t132 = lda_u8(t131, t112);
			let t133 = splat(1u32);
			x16 = R([vceqq_u32(t132[0], t133[0])]);
			x17 = x15 ^ splat64(9223372036854775808u64);
			let mut t134 = Z1;
			let t135: R<1> = R([vandq_u32(t112[0], x16[0])]);
			let t136: R<1> = R([vbicq_u32(t112[0], x16[0])]);
			{
				let t137: R<1> = R([x17[0]]);
				t134 = R([vbslq_u32(t135[0], t137[0], t134[0])]);
			}
			{
				let t138: R<1> = R([x15[0]]);
				let t139 = splat(2147483648u32);
				let t140: R<1> = R([veorq_u32(t138[0], t139[0])]);
				t134 = R([vbslq_u32(t136[0], t140[0], t134[0])]);
			}
			x18 = t134;
			let mut t141 = Z1;
			let t142: R<1> = R([vandq_u32(t112[0], x16[0])]);
			let t143: R<1> = R([vbicq_u32(t112[0], x16[0])]);
			{
				let t144 = shr64(x17, 32u64 as u32);
				let t145: R<1> = R([t144[0]]);
				t141 = R([vbslq_u32(t142[0], t145[0], t141[0])]);
			}
			{
				let t146 = Z1;
				t141 = R([vbslq_u32(t143[0], t146[0], t141[0])]);
			}
			x19 = t141;
			let t147 = x0 + splat64(776u64);
			x20 = t147 + splat64(16u32.wrapping_mul(x13) as u64);
			let t148 = addrs_w(x20, t112);
			let t149: R<1>;
			let t150 = bits(&t112);
			if t150.count_ones() <= 2 {
				let t151 = core::mem::transmute::<R<2>, [u32; 16]>(x20);
				let mut t152 = [0u32; 8];
				let mut t153 = t150;
				while t153 != 0 {
					let j = t153.trailing_zeros() as usize;
					t153 &= t153 - 1;
					let t154 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t151[8 + j] as u64) << 32 | t151[j] as u64) as usize as *const u8);
					t152[j] = t154;
				}
				t149 = core::mem::transmute::<[u32; 8], R<1>>(t152);
			} else {
				t149 = i37864869d0862691(l, lid0, t112, x20);
			}
			let t155: R<1> = R([vcltq_u32(x18[0], t149[0])]);
			let t156: R<1> = R([vandq_u32(t112[0], t155[0])]);
			{
				let t157 = ief8cf77f0f135748(l, lid0, t156, x20, x18);
			}
			let t158 = x20 + splat64(1u64.wrapping_mul(4u64));
			let t159: [usize; 8] = core::array::from_fn(|j| t148[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
			let t160: R<1>;
			let t161 = bits(&t112);
			if t161.count_ones() <= 2 {
				let t162 = core::mem::transmute::<R<2>, [u32; 16]>(t158);
				let mut t163 = [0u32; 8];
				let mut t164 = t161;
				while t164 != 0 {
					let j = t164.trailing_zeros() as usize;
					t164 &= t164 - 1;
					let t165 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t162[8 + j] as u64) << 32 | t162[j] as u64) as u64 as usize as *const u8);
					t163[j] = t165;
				}
				t160 = core::mem::transmute::<[u32; 8], R<1>>(t163);
			} else {
				t160 = i37864869d0862691(l, lid0, t112, t158);
			}
			let t166: R<1> = R([vcgtq_u32(x18[0], t160[0])]);
			let t167: R<1> = R([vandq_u32(t112[0], t166[0])]);
			{
				let t168 = x20 + splat64(1u64.wrapping_mul(4u64));
				let t169: [usize; 8] = core::array::from_fn(|j| t148[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
				let t170 = i44b6f6fa60418a4c(l, lid0, t167, t168, x18);
			}
			let t171 = x20 + splat64(2u64.wrapping_mul(4u64));
			let t172: [usize; 8] = core::array::from_fn(|j| t148[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
			let t173: R<1>;
			let t174 = bits(&t112);
			if t174.count_ones() <= 2 {
				let t175 = core::mem::transmute::<R<2>, [u32; 16]>(t171);
				let mut t176 = [0u32; 8];
				let mut t177 = t174;
				while t177 != 0 {
					let j = t177.trailing_zeros() as usize;
					t177 &= t177 - 1;
					let t178 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t175[8 + j] as u64) << 32 | t175[j] as u64) as u64 as usize as *const u8);
					t176[j] = t178;
				}
				t173 = core::mem::transmute::<[u32; 8], R<1>>(t176);
			} else {
				t173 = i37864869d0862691(l, lid0, t112, t171);
			}
			let t179: R<1> = R([vcltq_u32(x19[0], t173[0])]);
			let t180: R<1> = R([vandq_u32(t112[0], t179[0])]);
			{
				let t181 = x20 + splat64(2u64.wrapping_mul(4u64));
				let t182: [usize; 8] = core::array::from_fn(|j| t148[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
				let t183 = ief8cf77f0f135748(l, lid0, t180, t181, x19);
			}
			let t184 = x20 + splat64(3u64.wrapping_mul(4u64));
			let t185: [usize; 8] = core::array::from_fn(|j| t148[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
			let t186: R<1>;
			let t187 = bits(&t112);
			if t187.count_ones() <= 2 {
				let t188 = core::mem::transmute::<R<2>, [u32; 16]>(t184);
				let mut t189 = [0u32; 8];
				let mut t190 = t187;
				while t190 != 0 {
					let j = t190.trailing_zeros() as usize;
					t190 &= t190 - 1;
					let t191 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t188[8 + j] as u64) << 32 | t188[j] as u64) as u64 as usize as *const u8);
					t189[j] = t191;
				}
				t186 = core::mem::transmute::<[u32; 8], R<1>>(t189);
			} else {
				t186 = i37864869d0862691(l, lid0, t112, t184);
			}
			let t192: R<1> = R([vcgtq_u32(x19[0], t186[0])]);
			let t193: R<1> = R([vandq_u32(t112[0], t192[0])]);
			{
				let t194 = x20 + splat64(3u64.wrapping_mul(4u64));
				let t195: [usize; 8] = core::array::from_fn(|j| t148[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
				let t196 = i44b6f6fa60418a4c(l, lid0, t193, t194, x19);
			}
			let t197 = x13;
			x13 = x13.wrapping_add(1u32);
		}
	}
	let t198 = if3dd915c981a8c52(l, lid0, live, x0);
	let t199: R<1> = R([vshlq_n_u32::<2>(x6[0])]);
	let t200: R<1> = R([vshrq_n_u32::<30>(x6[0])]);
	let t201 = cat_w(t199, t200);
	let t202 = t198 + t201;
	x21 = i71bb1b75f391f696(l, lid0, live, t202, x2);
	let t203: R<1> = R([vceqq_u32(x21[0], t110[0])]);
	let t204: R<1> = R([vcneq_u32(x2[0], t110[0])]);
	let t205: R<1> = R([vandq_u32(t203[0], t204[0])]);
	let mut t206 = Z1;
	let t207: R<1> = R([vandq_u32(live[0], t205[0])]);
	let t208: R<1> = R([vbicq_u32(live[0], t205[0])]);
	{
		let t209 = splat(1i32 as u32);
		t206 = R([vbslq_u32(t207[0], t209[0], t206[0])]);
	}
	{
		t206 = R([vbslq_u32(t208[0], t110[0], t206[0])]);
	}
	let t210: R<1> = R([vcneq_u32(x21[0], t110[0])]);
	let t211: R<1> = R([vaddq_u32(x21[0], x2[0])]);
	let t212: R<1> = R([vceqq_u32(t211[0], t110[0])]);
	let t213: R<1> = R([vandq_u32(t210[0], t212[0])]);
	let mut t214 = Z1;
	let t215: R<1> = R([vandq_u32(live[0], t213[0])]);
	let t216: R<1> = R([vbicq_u32(live[0], t213[0])]);
	{
		let t217 = splat(1i32 as u32);
		t214 = R([vbslq_u32(t215[0], t217[0], t214[0])]);
	}
	{
		t214 = R([vbslq_u32(t216[0], t110[0], t214[0])]);
	}
	x22 = R([vsubq_u32(t206[0], t214[0])]);
	let t218: R<1> = R([vcneq_u32(x22[0], t110[0])]);
	let t219: R<1> = R([vandq_u32(live[0], t218[0])]);
	{
		let t220 = x0 + splat64(644u64);
		let t221 = i71bb1b75f391f696(l, lid0, t219, t220, x22);
	}
	let t222 = sx64(x2);
	x23 = x3 * t222;
	let t223 = x0 + splat64(636u64);
	let t224: R<1> = R([x23[0]]);
	x24 = i71bb1b75f391f696(l, lid0, live, t223, t224);
	let t225: R<1> = R([x23[0]]);
	let t226: R<1> = R([vaddq_u32(x24[0], t225[0])]);
	let t227: R<1> = R([vcltq_u32(t226[0], x24[0])]);
	let mut t228 = Z1;
	let t229: R<1> = R([vandq_u32(live[0], t227[0])]);
	let t230: R<1> = R([vbicq_u32(live[0], t227[0])]);
	{
		let t231 = splat(1u32);
		t228 = R([vbslq_u32(t229[0], t231[0], t228[0])]);
	}
	{
		let t232 = Z1;
		t228 = R([vbslq_u32(t230[0], t232[0], t228[0])]);
	}
	x25 = t228;
	let t233 = x0 + splat64(640u64);
	let t234 = shr64(x23, 32u64 as u32);
	let t235: R<1> = R([t234[0]]);
	let t236: R<1> = R([vaddq_u32(t235[0], x25[0])]);
	let t237 = i71bb1b75f391f696(l, lid0, live, t233, t236);
}

/// `ic_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69b7e33750a67faf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> i64 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: i64 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: *const u8 = core::ptr::null();
	let mut x11: u32 = 0;
	let mut x12: u64 = 0;
	let mut x13: u64 = 0;
	let mut x14: u64 = 0;
	let mut x15: u32 = 0;
	let mut x16: u64 = 0;
	let mut x17: u64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(0usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add(4usize) as *const u32).read_unaligned();
	x4 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	x5 = (x0.wrapping_add(24usize) as *const i64).read_unaligned();
	if ((x2) == (0u32)) {
		res = x5;
		return res;
	}
	if ((x2) == (1u32)) {
		let t0 = i9f64ced9b7cb9384(l, lid0, live, x0);
		let t1 = i889334a4d0167dda(l, lid0, live, x3);
		let t2 = i8c3f977d400ef2df(l, lid0, live, t0, (x1 as u64).wrapping_mul(x3 as u64), t1);
		res = x5.wrapping_add(t2 as i64);
		return res;
	}
	if ((x2) == (2u32)) {
		x6 = 0u32;
		x7 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
		loop {
			if !(x7.wrapping_sub(x6) > 1u32) { break; }
			x8 = x6.wrapping_add(x7).checked_div(2u32).unwrap_or(0);
			let t3 = i17b04bd68410dd2f(l, lid0, live, x0, x8);
			if ((t3) <= (x1)) {
				x6 = x8;
			} else {
				x7 = x8;
			}
		}
		let t4 = i9f64ced9b7cb9384(l, lid0, live, x0);
		let t5 = i889334a4d0167dda(l, lid0, live, x3);
		let t6 = i8c3f977d400ef2df(l, lid0, live, t4, (x6 as u64).wrapping_mul(x3 as u64), t5);
		res = x5.wrapping_add(t6 as i64);
		return res;
	}
	if ((x2) == (3u32)) {
		let t7: u64;
		if ((x3) == (0u32)) {
			t7 = 0u64;
		} else {
			let t8 = i9f64ced9b7cb9384(l, lid0, live, x0);
			let t9 = i889334a4d0167dda(l, lid0, live, x3);
			t7 = i8c3f977d400ef2df(l, lid0, live, t8, (x1 as u64).wrapping_mul(x3 as u64), t9);
		}
		x9 = t7;
		let t10 = ib8e16e74bc527b71(l, lid0, live, x1, (x0.wrapping_add(32usize) as *const i64).read_unaligned());
		res = x5.wrapping_add(t10).wrapping_add((x0.wrapping_add(40usize) as *const i64).read_unaligned()).wrapping_add(x9 as i64);
		return res;
	}
	if ((x2) == (4u32)) {
		x10 = ibe3b12774145c74b(l, lid0, live, x0);
		x11 = x1.wrapping_shr(7u32 as u32);
		let t11 = i0923fb02808295b1(l, lid0, live, (x0.wrapping_add(16usize) as *const u32).read_unaligned() as u64, x3);
		x12 = t11.wrapping_mul(64u64);
		let t12 = i889334a4d0167dda(l, lid0, live, x3);
		x13 = i8c3f977d400ef2df(l, lid0, live, x10, (x11 as u64).wrapping_mul(x3 as u64), t12);
		let t13 = i889334a4d0167dda(l, lid0, live, x4);
		x14 = i8c3f977d400ef2df(l, lid0, live, x10, x12.wrapping_add((x11 as u64).wrapping_mul(x4 as u64)), t13);
		x15 = (x14 & 127u64) as u32;
		let t14 = i9f64ced9b7cb9384(l, lid0, live, x0);
		let t15 = i889334a4d0167dda(l, lid0, live, x15);
		let t16: u64 = x14.wrapping_shr(7u64 as u32).wrapping_add(((x1 & 127u32) as u64).wrapping_mul(x15 as u64));
		x16 = i8c3f977d400ef2df(l, lid0, live, t14, t16, t15);
		res = x5.wrapping_add(x13 as i64).wrapping_add(x16 as i64);
		return res;
	}
	let t17 = i9f64ced9b7cb9384(l, lid0, live, x0);
	let t18 = i889334a4d0167dda(l, lid0, live, x4);
	x17 = i8c3f977d400ef2df(l, lid0, live, t17, (x1 as u64).wrapping_mul(x4 as u64), t18);
	let t19 = ibe3b12774145c74b(l, lid0, live, x0);
	let t20 = i889334a4d0167dda(l, lid0, live, x3);
	let t21 = i8c3f977d400ef2df(l, lid0, live, t19, x17.wrapping_mul(x3 as u64), t20);
	res = x5.wrapping_add(t21 as i64);
	return res;
}

/// `wv_put`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69f38b0511cbefe1(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>, x3: R<1>, x4: R<1>, x5: R<1>, x6: R<1>) {
	let mut x9: u32 = 0;
	let [mut x7, mut x8] = [Z1; 2];
	let mut live = k;
	if !any(&live) { return; }
	x7 = if5adf496533b22be(l, lid0, live, x0);
	let t0 = Z1;
	x8 = i5eb6b67aede8ef98(l, lid0, live, x2, x3, t0);
	x9 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x9);
		let t3: R<1> = R([vcltq_u32(t2[0], x7[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4: R<1>;
		if ((x9) == (3u32)) {
			t4 = t0;
		} else {
			let t5: R<1>;
			let t6 = bits(&t1);
			if t6.count_ones() <= 2 {
				let t7 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t8 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t9 = [0u32; 8];
				let mut t10 = t6;
				while t10 != 0 {
					let j = t10.trailing_zeros() as usize;
					t10 &= t10 - 1;
					let t11 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j], x9);
					t9[j] = t11;
				}
				t5 = core::mem::transmute::<[u32; 8], R<1>>(t9);
			} else {
				let t12 = splat(x9);
				t5 = i5eb6b67aede8ef98(l, lid0, t1, x0, x1, t12);
			}
			let t13: R<1> = R([t5[0]]);
			let t14 = x0 + cat_w(t13, Z1);
			t4 = lda_u32(t14, t1);
		}
		let t15 = splat(4u32.wrapping_mul(x9));
		let t16: R<1> = R([vaddq_u32(x8[0], t15[0])]);
		let t17: R<1> = R([t16[0]]);
		let t18 = x2 + cat_w(t17, Z1);
		sta_u32(t18, t1, t4);
		let t19: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t20 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t21 = splat(2u32);
	let t22 = i5eb6b67aede8ef98(l, lid0, live, x0, x1, t21);
	let t23: R<1> = R([t22[0]]);
	let t24 = x0 + cat_w(t23, Z1);
	let t25 = lda_u32(t24, live);
	let t26: R<1> = R([vmulq_u32(t25[0], x4[0])]);
	let t27 = splat(8u32);
	let t28: R<1> = R([vaddq_u32(x8[0], t27[0])]);
	let t29: R<1> = R([t28[0]]);
	let t30 = x2 + cat_w(t29, Z1);
	sta_u32(t30, live, t26);
	let t31 = splat(4294967295u32);
	let t32: R<1> = R([vcneq_u32(x5[0], t31[0])]);
	let t33: R<1> = R([vandq_u32(live[0], t32[0])]);
	{
		let t34 = splat(4u32);
		let t35: R<1> = R([vaddq_u32(t34[0], x5[0])]);
		let t36: R<1> = R([vmulq_u32(t34[0], t35[0])]);
		let t37: R<1> = R([vaddq_u32(x8[0], t36[0])]);
		let t38: R<1> = R([t37[0]]);
		let t39 = x2 + cat_w(t38, Z1);
		sta_u32(t39, t33, x6);
	}
}

/// `work_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69f60da5feb217b2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [u8; 64] {
	let mut x3: u32 = 0;
	let mut x2_0: *const u8 = core::ptr::null();
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: u32 = 0;
	let mut x2_24: u32 = 0;
	let mut x2_28: u32 = 0;
	let mut x2_32: u32 = 0;
	let mut x2_36: u32 = 0;
	let mut x2_40: u32 = 0;
	let mut x2_44: u32 = 0;
	let mut x2_48: u32 = 0;
	let mut x2_52: u32 = 0;
	let mut x2_56: u32 = 0;
	let mut x2_60: u32 = 0;
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	if !any(&live) { return res; }
	let t0 = i90a502af94061c4f(l, lid0, live, 560u32);
	x2_0 = x0.wrapping_add((t0 as u64) as usize);
	x2_8 = x1;
	x2_12 = x1.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	x3 = 64u32;
	x2_16 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_20 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_24 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_28 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x2_12.wrapping_add(1u32))));
	x2_32 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x2_12.wrapping_add(1u32))));
	x2_36 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_40 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_44 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_48 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1.wrapping_add(1u32))));
	x2_52 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_56 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1.wrapping_add(1u32))));
	x2_60 = x3;
	let mut t1 = [0u8; 64];
	(t1.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x2_0);
	(t1.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t1.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t1.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t1.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
	(t1.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
	(t1.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
	(t1.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
	(t1.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
	(t1.as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40);
	(t1.as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44);
	(t1.as_mut_ptr().add(48) as *mut u32).write_unaligned(x2_48);
	(t1.as_mut_ptr().add(52) as *mut u32).write_unaligned(x2_52);
	(t1.as_mut_ptr().add(56) as *mut u32).write_unaligned(x2_56);
	(t1.as_mut_ptr().add(60) as *mut u32).write_unaligned(x2_60);
	res = (t1.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `rx_feed`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a0009e4afa1b264(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: *const u8) {
	let mut x3 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x3 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t1, 64);
	let t2 = Z1;
	let t3: R<1> = R([vceqq_u32(x3[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = bits(&t4);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				i6a0881c79fbede19(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(64)), t6[j]);
			}
		} else {
			i8cad07a7111cfa37(l, lid0, t4, x0b, x0i, x1);
		}
	}
	let t8: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t8) {
		let t9 = splat(1u32);
		let t10: R<1> = R([vceqq_u32(x3[0], t9[0])]);
		let t11: R<1> = R([vandq_u32(t8[0], t10[0])]);
		if any(&t11) {
			let t12 = ix_on(t11, t0);
			let t13 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t12, 64);
			let t14 = splat(48u32);
			let t15: R<1> = R([vcgeq_u32(x1[0], t14[0])]);
			let t16 = splat(57u32);
			let t17: R<1> = R([vcleq_u32(x1[0], t16[0])]);
			let t18: R<1> = R([vandq_u32(t15[0], t17[0])]);
			let t19: R<1> = R([vshrq_n_u32::<31>(t18[0])]);
			let t20: R<1> = R([vorrq_u32(t13[0], t19[0])]);
			let t21 = words1(t0);
			stj_u32(t11, t20, |j| (x0b.wrapping_add(56u64 as usize) as *mut u8).add(t21[j] as usize * 64));
			let t22 = words1(t0);
			stj_u32(t11, t2, |j| (x0b.wrapping_add(40u64 as usize) as *mut u8).add(t22[j] as usize * 64));
		}
		let t23: R<1> = R([vbicq_u32(t8[0], t10[0])]);
		if any(&t23) {
			let t24 = splat(2u32);
			let t25: R<1> = R([vceqq_u32(x3[0], t24[0])]);
			let t26 = splat(63u32);
			let t27: R<1> = R([vceqq_u32(x1[0], t26[0])]);
			let t28: R<1> = R([vandq_u32(t25[0], t27[0])]);
			let t29: R<1> = R([vandq_u32(t23[0], t28[0])]);
			{
				let t30 = splat(3u32);
				let t31 = words1(t0);
				stj_u32(t29, t30, |j| (x0b.wrapping_add(40u64 as usize) as *mut u8).add(t31[j] as usize * 64));
			}
			let t32: R<1> = R([vbicq_u32(t23[0], t28[0])]);
			if any(&t32) {
				let t33 = splat(3u32);
				let t34: R<1> = R([vceqq_u32(x3[0], t33[0])]);
				let t35 = splat(80u32);
				let t36: R<1> = R([vceqq_u32(x1[0], t35[0])]);
				let t37: R<1> = R([vandq_u32(t34[0], t36[0])]);
				let t38: R<1> = R([vandq_u32(t32[0], t37[0])]);
				{
					let t39 = splat(4u32);
					let t40 = words1(t0);
					stj_u32(t38, t39, |j| (x0b.wrapping_add(40u64 as usize) as *mut u8).add(t40[j] as usize * 64));
				}
				let t41: R<1> = R([vbicq_u32(t32[0], t37[0])]);
				if any(&t41) {
					let t42: R<1> = R([vceqq_u32(x3[0], t33[0])]);
					let t43 = splat(4u32);
					let t44: R<1> = R([vceqq_u32(x3[0], t43[0])]);
					let t45: R<1> = R([vorrq_u32(t42[0], t44[0])]);
					let t46 = splat(60u32);
					let t47: R<1> = R([vceqq_u32(x1[0], t46[0])]);
					let t48: R<1> = R([vandq_u32(t45[0], t47[0])]);
					let t49: R<1> = R([vandq_u32(t41[0], t48[0])]);
					{
						let t50 = splat(5u32);
						let t51 = words1(t0);
						stj_u32(t49, t50, |j| (x0b.wrapping_add(40u64 as usize) as *mut u8).add(t51[j] as usize * 64));
					}
					let t52: R<1> = R([vbicq_u32(t41[0], t48[0])]);
					if any(&t52) {
						let t53: R<1> = R([vceqq_u32(x3[0], t24[0])]);
						let t54: R<1> = R([vceqq_u32(x3[0], t33[0])]);
						let t55: R<1> = R([vorrq_u32(t53[0], t54[0])]);
						let t56: R<1> = R([vceqq_u32(x3[0], t43[0])]);
						let t57: R<1> = R([vorrq_u32(t55[0], t56[0])]);
						let t58: R<1> = R([vandq_u32(t52[0], t57[0])]);
						{
							let t59 = bits(&t58);
							if t59.count_ones() <= 2 {
								let t60 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
								let mut t61 = t59;
								while t61 != 0 {
									let j = t61.trailing_zeros() as usize;
									t61 &= t61 - 1;
									i6a0881c79fbede19(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(64)), t60[j]);
								}
							} else {
								i8cad07a7111cfa37(l, lid0, t58, x0b, x0i, x1);
							}
						}
						let t62: R<1> = R([vbicq_u32(t52[0], t57[0])]);
						if any(&t62) {
							let t63 = splat(5u32);
							let t64: R<1> = R([vceqq_u32(x3[0], t63[0])]);
							let t65 = splat(61u32);
							let t66: R<1> = R([vceqq_u32(x1[0], t65[0])]);
							let t67 = splat(33u32);
							let t68: R<1> = R([vceqq_u32(x1[0], t67[0])]);
							let t69: R<1> = R([vorrq_u32(t66[0], t68[0])]);
							let t70 = splat(62u32);
							let t71: R<1> = R([vceqq_u32(x1[0], t70[0])]);
							let t72: R<1> = R([vorrq_u32(t69[0], t71[0])]);
							let t73: R<1> = R([vandq_u32(t64[0], t72[0])]);
							let t74: R<1> = R([vandq_u32(t62[0], t73[0])]);
							{
								let t75 = words1(t0);
								stj_u32(t74, t2, |j| (x0b.wrapping_add(40u64 as usize) as *mut u8).add(t75[j] as usize * 64));
							}
							let t76: R<1> = R([vbicq_u32(t62[0], t73[0])]);
							if any(&t76) {
								let t77: R<1> = R([vceqq_u32(x3[0], t63[0])]);
								let t78: R<1> = R([vandq_u32(t76[0], t77[0])]);
								if any(&t78) {
									let t79 = splat(6u32);
									let t80 = words1(t0);
									stj_u32(t78, t79, |j| (x0b.wrapping_add(40u64 as usize) as *mut u8).add(t80[j] as usize * 64));
									let t81 = ie66b65b1283b46b7(l, lid0, t78, x2);
									let t82 = core::mem::transmute::<R<1>, [u32; 8]>(t78);
									for j in 0..8 { if t82[j] != 0 { core::ptr::copy(t81.as_ptr(), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *mut u8, 40); } }
									let t83 = words1(t0);
									stj_u32(t78, t9, |j| (x0b.wrapping_add(60u64 as usize) as *mut u8).add(t83[j] as usize * 64));
									let t84 = bits(&t78);
									if t84.count_ones() <= 2 {
										let t85 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
										let mut t86 = t84;
										while t86 != 0 {
											let j = t86.trailing_zeros() as usize;
											t86 &= t86 - 1;
											iad4b15b7b1419271(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(64)), t85[j]);
										}
									} else {
										i1b33f729c510a071(l, lid0, t78, x0b, x0i, x1);
									}
								}
								let t87: R<1> = R([vbicq_u32(t76[0], t77[0])]);
								if any(&t87) {
									let t88 = splat(6u32);
									let t89: R<1> = R([vceqq_u32(x3[0], t88[0])]);
									let t90: R<1> = R([vceqq_u32(x1[0], t70[0])]);
									let t91: R<1> = R([vandq_u32(t89[0], t90[0])]);
									let t92: R<1> = R([vandq_u32(t87[0], t91[0])]);
									if any(&t92) {
										let t93 = ix_on(t92, t0);
										let t94 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t93, 64);
										let t95: R<1> = R([vcneq_u32(t94[0], t2[0])]);
										let t96: R<1> = R([vandq_u32(t92[0], t95[0])]);
										let mut t97: R<1> = t95;
										if any(&t96) {
											let t98: R<1>;
											let t99 = bits(&t96);
											if t99.count_ones() <= 2 {
												let mut t100 = [0u32; 8];
												let mut t101 = t99;
												while t101 != 0 {
													let j = t101.trailing_zeros() as usize;
													t101 &= t101 - 1;
													let t102 = i3d2e7eeda0beb197(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(64)));
													t100[j] = t102 as u32;
												}
												t98 = core::mem::transmute::<[u32; 8], R<1>>(t100);
											} else {
												let t103: R<1> = R([vshlq_n_u32::<6>(t0[0])]);
												let t104: R<1> = R([vshrq_n_u32::<26>(t0[0])]);
												let t105 = cat_w(t103, t104);
												let t106 = splat64(x0b as usize as u64) + t105;
												let t107 = cat_w(lo(t106), hi(t106));
												t98 = i1b547d04eb2a2a8d(l, lid0, t96, t107);
											}
											let t108 = splat((-1i32) as u32);
											let t109: R<1> = R([vceqq_u32(t98[0], t108[0])]);
											t97 = R([vbslq_u32(t96[0], t109[0], t97[0])]);
										}
										let t110: R<1> = R([vandq_u32(t92[0], t97[0])]);
										let mut t111: R<1> = t97;
										if any(&t110) {
											let t112 = ix_on(t110, t0);
											let t113 = ld_u32(x0b.wrapping_add(52u64 as usize) as *const u8, t112, 64);
											let t114 = splat(4294967295u32);
											let t115: R<1> = R([vceqq_u32(t113[0], t114[0])]);
											t111 = R([vbslq_u32(t110[0], t115[0], t111[0])]);
										}
										let t116: R<1> = R([vandq_u32(t92[0], t111[0])]);
										if any(&t116) {
											let t117 = ix_on(t116, t0);
											let t118 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t117, 64);
											let t119 = words1(t0);
											stj_u32(t116, t118, |j| (x0b.wrapping_add(52u64 as usize) as *mut u8).add(t119[j] as usize * 64));
										}
										let t120 = ix_on(t92, t0);
										let t121 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t120, 64);
										let t122 = t121;
										let t123: R<1> = R([vaddq_u32(t121[0], t9[0])]);
										let t124 = words1(t0);
										stj_u32(t92, t123, |j| (x0b.wrapping_add(48u64 as usize) as *mut u8).add(t124[j] as usize * 64));
										let t125 = words1(t0);
										stj_u32(t92, t2, |j| (x0b.wrapping_add(40u64 as usize) as *mut u8).add(t125[j] as usize * 64));
									}
									let t126: R<1> = R([vbicq_u32(t87[0], t91[0])]);
									if any(&t126) {
										let t127: R<1> = R([vceqq_u32(x3[0], t88[0])]);
										let t128: R<1> = R([vandq_u32(t126[0], t127[0])]);
										if any(&t128) {
											let t129 = bits(&t128);
											if t129.count_ones() <= 2 {
												let t130 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
												let mut t131 = t129;
												while t131 != 0 {
													let j = t131.trailing_zeros() as usize;
													t131 &= t131 - 1;
													iad4b15b7b1419271(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(64)), t130[j]);
												}
											} else {
												i1b33f729c510a071(l, lid0, t128, x0b, x0i, x1);
											}
										}
										let t132: R<1> = R([vbicq_u32(t126[0], t127[0])]);
										if any(&t132) {
											let t133 = splat(7u32);
											let t134: R<1> = R([vceqq_u32(x3[0], t133[0])]);
											let t135 = splat(94u32);
											let t136: R<1> = R([vceqq_u32(x1[0], t135[0])]);
											let t137: R<1> = R([vandq_u32(t134[0], t136[0])]);
											let t138: R<1> = R([vandq_u32(t132[0], t137[0])]);
											{
												let t139 = splat(8u32);
												let t140 = words1(t0);
												stj_u32(t138, t139, |j| (x0b.wrapping_add(40u64 as usize) as *mut u8).add(t140[j] as usize * 64));
											}
											let t141: R<1> = R([vbicq_u32(t132[0], t137[0])]);
											if any(&t141) {
												let t142: R<1> = R([vceqq_u32(x3[0], t133[0])]);
												let t143 = splat(8u32);
												let t144: R<1> = R([vceqq_u32(x3[0], t143[0])]);
												let t145: R<1> = R([vorrq_u32(t142[0], t144[0])]);
												let t146 = splat(93u32);
												let t147: R<1> = R([vceqq_u32(x1[0], t146[0])]);
												let t148: R<1> = R([vandq_u32(t145[0], t147[0])]);
												let t149: R<1> = R([vandq_u32(t141[0], t148[0])]);
												{
													let t150 = splat(9u32);
													let t151 = words1(t0);
													stj_u32(t149, t150, |j| (x0b.wrapping_add(40u64 as usize) as *mut u8).add(t151[j] as usize * 64));
												}
												let t152: R<1> = R([vbicq_u32(t141[0], t148[0])]);
												if any(&t152) {
													let t153 = splat(10u32);
													let t154: R<1> = R([vceqq_u32(x3[0], t153[0])]);
													let t155: R<1> = R([vandq_u32(t152[0], t154[0])]);
													if any(&t155) {
														let t156 = ix_on(t155, t0);
														let t157 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t156, 64);
														let t158 = splat(48u32);
														let t159: R<1> = R([vcgeq_u32(x1[0], t158[0])]);
														let t160 = splat(57u32);
														let t161: R<1> = R([vcleq_u32(x1[0], t160[0])]);
														let t162: R<1> = R([vandq_u32(t159[0], t161[0])]);
														let t163: R<1> = R([vshrq_n_u32::<31>(t162[0])]);
														let t164: R<1> = R([vorrq_u32(t157[0], t163[0])]);
														let t165 = words1(t0);
														stj_u32(t155, t164, |j| (x0b.wrapping_add(56u64 as usize) as *mut u8).add(t165[j] as usize * 64));
														let t166 = splat(9u32);
														let t167 = words1(t0);
														stj_u32(t155, t166, |j| (x0b.wrapping_add(40u64 as usize) as *mut u8).add(t167[j] as usize * 64));
													}
													let t168: R<1> = R([vbicq_u32(t152[0], t154[0])]);
													if any(&t168) {
														let t169 = bits(&t168);
														if t169.count_ones() <= 2 {
															let t170 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
															let mut t171 = t169;
															while t171 != 0 {
																let j = t171.trailing_zeros() as usize;
																t171 &= t171 - 1;
																i2b3e70f01b67af6f(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(64)), t170[j]);
															}
														} else {
															iadc59b9be19bd09d(l, lid0, t168, x0b, x0i, x1);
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
				}
			}
		}
	}
}

/// `rx_out`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a0881c79fbede19(l: &Launch, lid0: u32, x0: *const u8, x1: u32) {
	let mut live = splat(u32::MAX);
	if ((x1) == (92u32)) {
		(x0.wrapping_add(40usize) as *mut u32).write_unaligned(1u32);
	} else {
		if ((x1) == (91u32)) {
			(x0.wrapping_add(44usize) as *mut u32).write_unaligned(1u32);
			(x0.wrapping_add(40usize) as *mut u32).write_unaligned(7u32);
		} else {
			if ((x1) == (40u32)) {
				(x0.wrapping_add(40usize) as *mut u32).write_unaligned(2u32);
			} else {
				(x0.wrapping_add(40usize) as *mut u32).write_unaligned(0u32);
			}
		}
	}
}

/// `cache_slots_at`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a300a9cb5326aca(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add(360usize) as *const u64).read_unaligned() as u32).wrapping_add(32u32);
	return res;
}

/// `enc_pick`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a3b36628f030456(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> [u8; 64] {
    let a0: bool = (x0.wrapping_add(88usize) as *const bool).read_unaligned();
    let a1: u32 = (x0.wrapping_add(84usize) as *const u32).read_unaligned();
    let a2: i64 = (x0 as *const i64).read_unaligned();
    let a3: u64 = (x0.wrapping_add(200usize) as *const u64).read_unaligned();
    let a4: u64 = (x0.wrapping_add(208usize) as *const u64).read_unaligned();
    let a5: u64 = (x0.wrapping_add(216usize) as *const u64).read_unaligned();
    let a6: u64 = (x0.wrapping_add(224usize) as *const u64).read_unaligned();
    let a7: u64 = (x0.wrapping_add(192usize) as *const u64).read_unaligned();
    let a8: u64 = (x0.wrapping_add(232usize) as *const u64).read_unaligned();
    let a9: u64 = (x0.wrapping_add(240usize) as *const u64).read_unaligned();
    let a10: u32 = (x0.wrapping_add(168usize) as *const u32).read_unaligned();
    let a11: u32 = (x0.wrapping_add(172usize) as *const u32).read_unaligned();
    let a12: u32 = (x0.wrapping_add(160usize) as *const u32).read_unaligned();
    let a13: u32 = (x0.wrapping_add(164usize) as *const u32).read_unaligned();
    let a14: u32 = (x0.wrapping_add(80usize) as *const u32).read_unaligned();
    let a15: u32 = (x0.wrapping_add(176usize) as *const u32).read_unaligned();
    let a16: i64 = (x0.wrapping_add(24usize) as *const i64).read_unaligned();
    let a17: i64 = (x0.wrapping_add(32usize) as *const i64).read_unaligned();
    let a18: i64 = (x0.wrapping_add(184usize) as *const i64).read_unaligned();
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut x4: u64 = 0;
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut x1_8: u32 = 0;
	let mut x1_12: u32 = 0;
	let mut x1_16: u32 = 0;
	let mut x1_20: u32 = 0;
	let mut x1_24: i64 = 0;
	let mut x1_32: i64 = 0;
	let mut x1_40: i64 = 0;
	let mut x1_48: u64 = 0;
	let mut x1_56: u64 = 0;
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	if !any(&live) { return res; }
	if a0 {
		res = (x0.wrapping_add(96usize) as *const [u8; 64]).read_unaligned();
		return res;
	}
	let t0 = id5b56aa1e377c4f9(l, lid0, live, a1, a2);
	x1_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x1_4 = (t0.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	x1_8 = (t0.as_ptr().wrapping_add(8) as *const u32).read_unaligned();
	x1_12 = (t0.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
	x1_16 = (t0.as_ptr().wrapping_add(16) as *const u32).read_unaligned();
	x1_20 = (t0.as_ptr().wrapping_add(20) as *const u32).read_unaligned();
	x1_24 = (t0.as_ptr().wrapping_add(24) as *const i64).read_unaligned();
	x1_32 = (t0.as_ptr().wrapping_add(32) as *const i64).read_unaligned();
	x1_40 = (t0.as_ptr().wrapping_add(40) as *const i64).read_unaligned();
	x1_48 = (t0.as_ptr().wrapping_add(48) as *const u64).read_unaligned();
	x1_56 = (t0.as_ptr().wrapping_add(56) as *const u64).read_unaligned();
	x2 = a3.wrapping_add(a4);
	x3 = a5.wrapping_add(a6);
	x4 = a7;
	let t1: u64;
	if ((x2) < (x4)) {
		t1 = x2;
	} else {
		t1 = x4;
	}
	x4 = t1;
	let t2: u64;
	if ((a8) < (x4)) {
		t2 = a8;
	} else {
		t2 = x4;
	}
	x4 = t2;
	let mut t3: bool = a9 == x3;
	if t3 {
		t3 = a9 < x4;
	}
	if t3 {
		x1_0 = 4u32;
		x1_4 = a10;
		x1_8 = a11;
		x1_12 = a1.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32);
		x1_48 = a5;
		x1_56 = a6;
		let mut t4 = [0u8; 64];
		(t4.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
		(t4.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
		(t4.as_mut_ptr().add(8) as *mut u32).write_unaligned(x1_8);
		(t4.as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12);
		(t4.as_mut_ptr().add(16) as *mut u32).write_unaligned(x1_16);
		(t4.as_mut_ptr().add(20) as *mut u32).write_unaligned(x1_20);
		(t4.as_mut_ptr().add(24) as *mut i64).write_unaligned(x1_24);
		(t4.as_mut_ptr().add(32) as *mut i64).write_unaligned(x1_32);
		(t4.as_mut_ptr().add(40) as *mut i64).write_unaligned(x1_40);
		(t4.as_mut_ptr().add(48) as *mut u64).write_unaligned(x1_48);
		(t4.as_mut_ptr().add(56) as *mut u64).write_unaligned(x1_56);
		res = (t4.as_ptr() as *const [u8; 64]).read_unaligned();
		return res;
	}
	if ((a9) == (x2)) {
		x1_0 = 2u32;
		x1_4 = a12;
		x1_8 = a13;
		x1_12 = a14;
		x1_48 = a3;
		x1_56 = a4;
		let mut t5 = [0u8; 64];
		(t5.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
		(t5.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
		(t5.as_mut_ptr().add(8) as *mut u32).write_unaligned(x1_8);
		(t5.as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12);
		(t5.as_mut_ptr().add(16) as *mut u32).write_unaligned(x1_16);
		(t5.as_mut_ptr().add(20) as *mut u32).write_unaligned(x1_20);
		(t5.as_mut_ptr().add(24) as *mut i64).write_unaligned(x1_24);
		(t5.as_mut_ptr().add(32) as *mut i64).write_unaligned(x1_32);
		(t5.as_mut_ptr().add(40) as *mut i64).write_unaligned(x1_40);
		(t5.as_mut_ptr().add(48) as *mut u64).write_unaligned(x1_48);
		(t5.as_mut_ptr().add(56) as *mut u64).write_unaligned(x1_56);
		res = (t5.as_ptr() as *const [u8; 64]).read_unaligned();
		return res;
	}
	let mut t6: bool = a9 == a8;
	if t6 {
		t6 = a8 < a7;
	}
	if t6 {
		x1_0 = 3u32;
		x1_4 = a15;
		x1_24 = a16;
		x1_32 = a17;
		x1_40 = a18;
		x1_48 = a8;
		let mut t7 = [0u8; 64];
		(t7.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
		(t7.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
		(t7.as_mut_ptr().add(8) as *mut u32).write_unaligned(x1_8);
		(t7.as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12);
		(t7.as_mut_ptr().add(16) as *mut u32).write_unaligned(x1_16);
		(t7.as_mut_ptr().add(20) as *mut u32).write_unaligned(x1_20);
		(t7.as_mut_ptr().add(24) as *mut i64).write_unaligned(x1_24);
		(t7.as_mut_ptr().add(32) as *mut i64).write_unaligned(x1_32);
		(t7.as_mut_ptr().add(40) as *mut i64).write_unaligned(x1_40);
		(t7.as_mut_ptr().add(48) as *mut u64).write_unaligned(x1_48);
		(t7.as_mut_ptr().add(56) as *mut u64).write_unaligned(x1_56);
		res = (t7.as_ptr() as *const [u8; 64]).read_unaligned();
		return res;
	}
	x1_0 = 1u32;
	x1_4 = a12;
	x1_48 = a7;
	let mut t8 = [0u8; 64];
	(t8.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t8.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	(t8.as_mut_ptr().add(8) as *mut u32).write_unaligned(x1_8);
	(t8.as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12);
	(t8.as_mut_ptr().add(16) as *mut u32).write_unaligned(x1_16);
	(t8.as_mut_ptr().add(20) as *mut u32).write_unaligned(x1_20);
	(t8.as_mut_ptr().add(24) as *mut i64).write_unaligned(x1_24);
	(t8.as_mut_ptr().add(32) as *mut i64).write_unaligned(x1_32);
	(t8.as_mut_ptr().add(40) as *mut i64).write_unaligned(x1_40);
	(t8.as_mut_ptr().add(48) as *mut u64).write_unaligned(x1_48);
	(t8.as_mut_ptr().add(56) as *mut u64).write_unaligned(x1_56);
	res = (t8.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `wv_mix`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a7b18f3f38f0fb7(l: &Launch, lid0: u32, k: R<1>, mut x0: R<1>, x1: R<2>) -> R<1> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z1;
	x2 = x1;
	let t0: R<1> = R([x2[0]]);
	let t1: R<1> = R([veorq_u32(x0[0], t0[0])]);
	let t2 = splat(2246822519u32);
	x0 = R([vmulq_u32(t1[0], t2[0])]);
	let t3 = shr64(x2, 32u64 as u32);
	let t4: R<1> = R([t3[0]]);
	let t5: R<1> = R([veorq_u32(x0[0], t4[0])]);
	let t6 = splat(3266489917u32);
	res = R([vmulq_u32(t5[0], t6[0])]);
	return res;
}

/// `layer_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a8ac3039f40001b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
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
		res = i8662c43f4e55a1aa(l, lid0, live, t3, x1, x2);
		return res;
	}
	let t4: R<2>;
	if ((a5) == (2u32)) {
		let t5 = splat(a3);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7 = splat64(a4 as usize as u64);
		t4 = id9af1314c936e648(l, lid0, live, t7, t6, x2);
	} else {
		let t8 = splat(a3);
		let t9: R<1> = R([vsubq_u32(x1[0], t8[0])]);
		let t10 = splat64(a4 as usize as u64);
		t4 = i19f055e2d0d50a2b(l, lid0, live, t10, t9, x2);
	}
	res = t4;
	return res;
}

/// `merge_place_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a9f360d4f36206d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = ifbbe90139f8bcd0b(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = iota(0u32);
	let t18 = ld_u32((t15.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t17, 48);
	let t19 = ia88c326129157283(l, lid0, splat(u32::MAX), t16, t18);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i41426eeb777b68fc(l, lid0, t15.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, x17, x13, x9, x10, arg8);
}

/// `merge_count_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6aef8238780f02f9(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x16_0: *const u8 = core::ptr::null();
	let mut x16_24: u32 = 0;
	let mut x16_28: u32 = 0;
	let mut x16_32: u32 = 0;
	let mut x15_44: u32 = 0;
	let mut x22 = Z1;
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
	let t15 = i25387e31e9d877d6(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	x15_44 = (t15.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t16, x15_44);
	x16_0 = (t17.as_ptr() as *const *const u8).read_unaligned();
	x16_24 = (t17.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
	x16_28 = (t17.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
	x16_32 = (t17.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = 0u32;
	x19 = 0u32;
	x20 = 0u32;
	loop {
		if !(x20 < 64u32) { break; }
		x21 = x9.wrapping_add(x13.wrapping_mul(64u32).wrapping_add(x20));
		let t18 = iota(x9.wrapping_add(x20));
		let t19 = splat(64u32);
		let t20: R<1> = R([vcltq_u32(t18[0], t19[0])]);
		let mut t21: R<1> = t20;
		if any(&t20) {
			let t22 = iota(x21);
			let t23 = splat(x15_44);
			let t24: R<1> = R([vcltq_u32(t22[0], t23[0])]);
			t21 = R([vbslq_u32(t20[0], t24[0], t21[0])]);
		}
		let mut t25 = Z1;
		let t26: R<1> = R([vmvnq_u32(t21[0])]);
		if any(&t21) {
			let t27: R<1>;
			if (4u32) == 4u32 && ((x21.wrapping_mul(4u32).wrapping_add(x16_24)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t21) {
				let t28 = (x16_0 as *const u8).add((x21.wrapping_mul(4u32).wrapping_add(x16_24) as usize) * 1);
				t27 = R(core::array::from_fn(|r| vld1q_u32((t28 as *const u32).add(8 * r))));
			} else {
				let mut t29 = Z1;
				if ((x21.wrapping_mul(4u32).wrapping_add(x16_24)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t21) {
					let t30 = (x16_0 as *const u8).add((x21.wrapping_mul(4u32).wrapping_add(x16_24) as usize) * 1);
					let t31 = (4u32 as usize) * 1;
					t29 = ldj_u32(|j| t30.add(j * t31) as *const u8);
				} else {
					let t32: R<1> = R([vmlaq_u32(vdupq_n_u32(x21.wrapping_mul(4u32).wrapping_add(x16_24)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
					let t33 = ix_on(t21, t32);
					t29 = ld_u32(x16_0 as *const u8, t33, 1);
				}
				t27 = t29;
			}
			t25 = R([vbslq_u32(t21[0], t27[0], t25[0])]);
		}
		{
			let t34 = splat(0i32 as u32);
			t25 = R([vbslq_u32(t26[0], t34[0], t25[0])]);
		}
		x22 = t25;
		let t35 = splat(0i32 as u32);
		let t36: R<1> = R([vcneq_u32(x22[0], t35[0])]);
		let mut t37 = Z1;
		let t38: R<1> = R([vmvnq_u32(t36[0])]);
		{
			let t39 = splat(1u32);
			t37 = R([vbslq_u32(t36[0], t39[0], t37[0])]);
		}
		{
			let t40 = Z1;
			t37 = R([vbslq_u32(t38[0], t40[0], t37[0])]);
		}
		let t41 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), t37, x9, x10, arg8);
		x18 = x18.wrapping_add(t41);
		let t42: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x22[0]), vreinterpretq_s32_u32(t35[0]))]);
		let mut t43 = Z1;
		let t44: R<1> = R([vmvnq_u32(t42[0])]);
		{
			let t45 = splat(1u32);
			t43 = R([vbslq_u32(t42[0], t45[0], t43[0])]);
		}
		{
			let t46 = Z1;
			t43 = R([vbslq_u32(t44[0], t46[0], t43[0])]);
		}
		let t47 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), t43, x9, x10, arg8);
		x19 = x19.wrapping_add(t47);
		x20 = x20.wrapping_add(x10);
	}
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t48 = iota(x9);
		let t49 = Z1;
		let t50: R<1> = R([vceqq_u32(t48[0], t49[0])]);
		let t51: R<1> = R([vandq_u32(live[0], t50[0])]);
		{
			if any(&t51) { (x16_0.wrapping_add((x16_28.wrapping_add(4u32.wrapping_mul(x13)) as u64) as usize) as *mut u32).write_unaligned(x18); }
			if any(&t51) { (x16_0.wrapping_add((x16_32.wrapping_add(4u32.wrapping_mul(x13)) as u64) as usize) as *mut u32).write_unaligned(x19); }
		}
	}
}

/// `rr_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b002a890f52fc94(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 37], x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	x3 = if579f7a353de45e4(l, lid0, live, t0, &mut (*((*x0)[5..].as_mut_ptr() as *mut [R<2>; 32])), x2);
	let t1 = (*x0)[1];
	let t2 = if579f7a353de45e4(l, lid0, live, t1, &mut (*((*x0)[5..].as_mut_ptr() as *mut [R<2>; 32])), x1);
	let t3: R<1> = R([vcltq_u32(x3[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		t4 = R([vbslq_u32(t5[0], x3[0], t4[0])]);
	}
	{
		let t7 = splat(4294967295u32);
		t4 = R([vbslq_u32(t6[0], t7[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `st_arity`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b371e870e33c626(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	res = lda_u32(t3, live);
	return res;
}

/// `wave_head_write_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b46f4625296de94(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x39 = [[0u8; 128]; 8];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x25: u32 = 0;
	let mut x31: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x43: u32 = 0;
	let [mut x17, mut x20, mut x21, mut x22, mut x23, mut x24, mut x26, mut x27, mut x32, mut x36, mut x37, mut x38, mut x41] = [Z1; 13];
	let [mut x28, mut x29, mut x30, mut x33, mut x40, mut x42] = [Z2; 6];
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
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = splat64(x15 as usize as u64);
		let t12 = splat(3u32);
		let t13 = i5eb6b67aede8ef98(l, lid0, live, t11, t0, t12);
		let t14 = ix_on(live, t13);
		x17 = ld_u32(x15 as *const u8, t14, 1);
		let t15: R<1> = R([vshlq_u32(x17[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
		let t16 = splat(6u32);
		let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		{
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		if any(&live) {
			x18 = (arg2 as *const u32).read_unaligned();
			x19 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
			x20 = iaab80d2482503645(l, lid0, live, x11, x14, x15, t0, x18);
			x21 = i59f27088b8cc8d38(l, lid0, live, x11, x14, x15, t0, x18, x19);
			let t19 = ic1ed42fd1b467e8a(l, lid0, live, x21);
			let t20: R<1> = R([vmvnq_u32(t19[0])]);
			let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
			{
				live = R([vbicq_u32(live[0], t21[0])]);
			}
			if any(&live) {
				let t22 = splat64(x15 as usize as u64);
				let t23 = Z1;
				let t24 = i5eb6b67aede8ef98(l, lid0, live, t22, t0, t23);
				let t25 = ix_on(live, t24);
				let t26 = ld_u32(x15 as *const u8, t25, 1);
				let t27 = splat64(x11 as usize as u64);
				let t28 = splat(x18);
				x22 = if5c1a8d9aa4812fb(l, lid0, live, t27, t26, t28);
				let t29 = splat(268435455u32);
				x23 = R([vandq_u32(x17[0], t29[0])]);
				let t30 = splat64(x11 as usize as u64);
				x24 = i6b371e870e33c626(l, lid0, live, t30, x22);
				let t31 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t32 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t33 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t34 = ie9b6294900e29a40(l, lid0, live, arg1, t31, t32, 5u32, x19, 2u32, t33);
				let t35 = splat(x19.wrapping_mul(8u32));
				let t36: R<1> = R([vaddq_u32(t35[0], x21[0])]);
				let t37 = splat64(x14 as usize as u64);
				x26 = i34384edc517d1117(l, lid0, live, t37, t36);
				let t38 = i1dfa2587f22159a6(l, lid0, live, x11, x14, x15, t0, x18);
				let t39 = splat(4294967295u32);
				let t40: R<1> = R([vcneq_u32(t38[0], t39[0])]);
				let t41: R<1> = R([vandq_u32(live[0], t40[0])]);
				if any(&t41) {
					x27 = i931ef1aeca9da961(l, lid0, t41, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, x16, x10, x18, x19);
					let t42: R<1> = R([vceqq_u32(x27[0], t39[0])]);
					let t43: R<1> = R([vandq_u32(t41[0], t42[0])]);
					{
						live = R([vbicq_u32(live[0], t43[0])]);
					}
					let t44: R<1> = R([vandq_u32(t41[0], live[0])]);
					if any(&t44) {
						let t45 = splat(4u32);
						let t46: R<1> = R([vmulq_u32(t45[0], x27[0])]);
						let t47 = splat(2u32);
						let t48: R<1> = R([vaddq_u32(t46[0], t47[0])]);
						let t49: R<1> = R([vmulq_u32(t45[0], t48[0])]);
						let t50 = splat(384u32);
						let t51: R<1> = R([vaddq_u32(t50[0], t49[0])]);
						let t52 = ix_on(t44, t51);
						let t53 = ld_u32(x16 as *const u8, t52, 1);
						x28 = cat_w(lo(t53), Z1);
						let t54: R<1> = R([vmulq_u32(t45[0], x27[0])]);
						let t55 = splat(1u32);
						let t56: R<1> = R([vaddq_u32(t54[0], t55[0])]);
						let t57: R<1> = R([vmulq_u32(t45[0], t56[0])]);
						let t58: R<1> = R([vaddq_u32(t50[0], t57[0])]);
						let t59 = ix_on(t44, t58);
						let t60 = ld_u32(x16 as *const u8, t59, 1);
						let t61 = sx64(t60);
						x29 = x28 + t61;
						let t62: R<1> = R([vcneq_u32(x23[0], t29[0])]);
						let t63 = splat(268435454u32);
						let t64: R<1> = R([vcneq_u32(x23[0], t63[0])]);
						let t65: R<1> = R([vandq_u32(t62[0], t64[0])]);
						let t66: R<1> = R([vandq_u32(t44[0], t65[0])]);
						if any(&t66) {
							let t67 = splat(5u32);
							let t68: R<1> = R([vaddq_u32(t67[0], x21[0])]);
							let t69 = ix_on(t66, t68);
							let t70 = arg1 as *const u32;
							let mut t71 = Z1;
							let t72 = words1(t69);
							t71 = ldj_u32(|j| t70.add(t72[j] as usize) as *const u8);
							let t73: R<2>;
							let t74 = bits(&t66);
							if t74.count_ones() <= 2 {
								let t75 = core::mem::transmute::<R<1>, [u32; 8]>(t71);
								let mut t76 = [0u32; 16];
								let mut t77 = t74;
								while t77 != 0 {
									let j = t77.trailing_zeros() as usize;
									t77 &= t77 - 1;
									let t78 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t75[j]);
									let t79: u64 = t78 as usize as u64;
									t76[j] = t79 as u32;
									t76[8 + j] = (t79 >> 32) as u32;
								}
								t73 = core::mem::transmute::<[u32; 16], R<2>>(t76);
							} else {
								let t80 = splat64(arg0 as usize as u64);
								t73 = icec95f702faee30a(l, lid0, t66, t80, t71);
							}
							x30 = t73;
							let t81 = addrs_w(x30, t66);
							x31 = 0u32;
							let mut t82 = t66;
							loop {
								let t83 = splat(x31);
								let t84: R<1> = R([vcltq_u32(t83[0], x24[0])]);
								t82 = R([vandq_u32(t82[0], t84[0])]);
								if !any(&t82) { break; }
								let t85 = ib0b5e7c40b3ea7af(l, lid0, t82, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, x31);
								let t86 = bits(&t82);
								if t86.count_ones() <= 2 {
									let t87 = core::mem::transmute::<R<2>, [u32; 16]>(x30);
									let t88 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
									let t89 = core::mem::transmute::<R<2>, [u32; 16]>(t85);
									let mut t90 = t86;
									while t90 != 0 {
										let j = t90.trailing_zeros() as usize;
										t90 &= t90 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t87[8 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, t88[j], x31, ((t89[8 + j] as u64) << 32 | t89[j] as u64) as i64);
									}
								} else {
									let t91 = splat(x31);
									ieada0311f9031904(l, lid0, t82, x30, x23, t91, t85);
								}
								let t92: R<1> = R([vandq_u32(t82[0], live[0])]);
								let t93 = x31;
								x31 = x31.wrapping_add(1u32);
							}
							let t94: R<1> = R([vandq_u32(t66[0], x26[0])]);
							if any(&t94) {
								let t95 = i5883857b90b03408(l, lid0, t94, arg0, x11, x14, t34.as_ptr(), x15, x10);
								let t96 = bits(&t94);
								if t96.count_ones() <= 2 {
									let t97 = core::mem::transmute::<R<2>, [u32; 16]>(x30);
									let t98 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
									let t99 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
									let t100 = core::mem::transmute::<R<2>, [u32; 16]>(t95);
									let mut t101 = t96;
									while t101 != 0 {
										let j = t101.trailing_zeros() as usize;
										t101 &= t101 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t97[8 + j] as u64) << 32 | t97[j] as u64) as usize as *const u8, t98[j], t99[j], ((t100[8 + j] as u64) << 32 | t100[j] as u64) as i64);
									}
								} else {
									ieada0311f9031904(l, lid0, t94, x30, x23, x24, t95);
								}
							}
							let t102 = eq64(x28, splat64(0i64 as u64));
							let mut t103 = Z1;
							let t104: R<1> = R([vandq_u32(t66[0], t102[0])]);
							let t105: R<1> = R([vbicq_u32(t66[0], t102[0])]);
							{
								let t106 = splat(1i32 as u32);
								t103 = R([vbslq_u32(t104[0], t106[0], t103[0])]);
							}
							{
								let t107 = splat((-1i32) as u32);
								t103 = R([vbslq_u32(t105[0], t107[0], t103[0])]);
							}
							iaee5656c67a2d849(l, lid0, t66, x30, x23, t103);
						}
						let t108: R<1> = R([vmulq_u32(t45[0], x27[0])]);
						let t109: R<1> = R([vaddq_u32(t108[0], t12[0])]);
						let t110: R<1> = R([vmulq_u32(t45[0], t109[0])]);
						let t111: R<1> = R([vaddq_u32(t50[0], t110[0])]);
						let t112 = ix_on(t44, t111);
						x32 = ld_u32(x16 as *const u8, t112, 1);
						let t113 = eq64(x28, x29);
						let t114: R<1> = R([vceqq_u32(x32[0], t29[0])]);
						let t115: R<1> = R([vorrq_u32(t113[0], t114[0])]);
						let t116: R<1> = R([vandq_u32(t44[0], t115[0])]);
						{
							live = R([vbicq_u32(live[0], t116[0])]);
						}
						let t117: R<1> = R([vandq_u32(t44[0], live[0])]);
						if any(&t117) {
							let t118: R<1>;
							let t119 = bits(&t117);
							if t119.count_ones() <= 2 {
								let mut t120 = [0u32; 8];
								let mut t121 = t119;
								while t121 != 0 {
									let j = t121.trailing_zeros() as usize;
									t121 &= t121 - 1;
									let t122 = i40475e6f4363a50f(l, lid0, splat(u32::MAX), x11, x14, x15, x10.wrapping_add(j as u32), x18);
									t120[j] = vgetq_lane_u32::<0>(t122[0]);
								}
								t118 = core::mem::transmute::<[u32; 8], R<1>>(t120);
							} else {
								t118 = if32fd5c7eb1b1666(l, lid0, t117, x11, x14, x15, x10, x18);
							}
							let t123 = splat(5u32);
							let t124: R<1> = R([vaddq_u32(t123[0], t118[0])]);
							let t125 = ix_on(t117, t124);
							let t126 = arg1 as *const u32;
							let mut t127 = Z1;
							let t128 = words1(t125);
							t127 = ldj_u32(|j| t126.add(t128[j] as usize) as *const u8);
							let t129: R<2>;
							let t130 = bits(&t117);
							if t130.count_ones() <= 2 {
								let t131 = core::mem::transmute::<R<1>, [u32; 8]>(t127);
								let mut t132 = [0u32; 16];
								let mut t133 = t130;
								while t133 != 0 {
									let j = t133.trailing_zeros() as usize;
									t133 &= t133 - 1;
									let t134 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t131[j]);
									let t135: u64 = t134 as usize as u64;
									t132[j] = t135 as u32;
									t132[8 + j] = (t135 >> 32) as u32;
								}
								t129 = core::mem::transmute::<[u32; 16], R<2>>(t132);
							} else {
								let t136 = splat64(arg0 as usize as u64);
								t129 = icec95f702faee30a(l, lid0, t117, t136, t127);
							}
							x33 = t129;
							let t137 = addrs_w(x33, t117);
							let t138 = lt64s(splat64(0i64 as u64), x28);
							let t139: R<1> = R([vandq_u32(t117[0], t138[0])]);
							if any(&t139) {
								x34 = 0u32;
								let mut t140 = t139;
								loop {
									let t141 = splat(x34);
									let t142: R<1> = R([vcltq_u32(t141[0], x24[0])]);
									t140 = R([vandq_u32(t140[0], t142[0])]);
									if !any(&t140) { break; }
									let t143 = ib0b5e7c40b3ea7af(l, lid0, t140, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, x34);
									let t144 = bits(&t140);
									if t144.count_ones() <= 2 {
										let t145 = core::mem::transmute::<R<2>, [u32; 16]>(x33);
										let t146 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
										let t147 = core::mem::transmute::<R<2>, [u32; 16]>(t143);
										let mut t148 = t144;
										while t148 != 0 {
											let j = t148.trailing_zeros() as usize;
											t148 &= t148 - 1;
											ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t145[8 + j] as u64) << 32 | t145[j] as u64) as usize as *const u8, t146[j], x34, ((t147[8 + j] as u64) << 32 | t147[j] as u64) as i64);
										}
									} else {
										let t149 = splat(x34);
										ieada0311f9031904(l, lid0, t140, x33, x32, t149, t143);
									}
									let t150: R<1> = R([vandq_u32(t140[0], live[0])]);
									let t151 = x34;
									x34 = x34.wrapping_add(1u32);
								}
								let t152 = bits(&t139);
								if t152.count_ones() <= 2 {
									let t153 = core::mem::transmute::<R<2>, [u32; 16]>(x33);
									let t154 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
									let t155 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
									let t156 = core::mem::transmute::<R<2>, [u32; 16]>(x28);
									let mut t157 = t152;
									while t157 != 0 {
										let j = t157.trailing_zeros() as usize;
										t157 &= t157 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t153[8 + j] as u64) << 32 | t153[j] as u64) as usize as *const u8, t154[j], t155[j], ((t156[8 + j] as u64) << 32 | t156[j] as u64) as i64);
									}
								} else {
									ieada0311f9031904(l, lid0, t139, x33, x32, x24, x28);
								}
								let t158 = splat((-1i32) as u32);
								iaee5656c67a2d849(l, lid0, t139, x33, x32, t158);
								let t159 = x32;
								x32 = R([vsubq_u32(x32[0], t139[0])]);
							}
							let t160 = lt64s(splat64(0i64 as u64), x29);
							let t161: R<1> = R([vandq_u32(t117[0], t160[0])]);
							if any(&t161) {
								x35 = 0u32;
								let mut t162 = t161;
								loop {
									let t163 = splat(x35);
									let t164: R<1> = R([vcltq_u32(t163[0], x24[0])]);
									t162 = R([vandq_u32(t162[0], t164[0])]);
									if !any(&t162) { break; }
									let t165 = ib0b5e7c40b3ea7af(l, lid0, t162, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, x35);
									let t166 = bits(&t162);
									if t166.count_ones() <= 2 {
										let t167 = core::mem::transmute::<R<2>, [u32; 16]>(x33);
										let t168 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
										let t169 = core::mem::transmute::<R<2>, [u32; 16]>(t165);
										let mut t170 = t166;
										while t170 != 0 {
											let j = t170.trailing_zeros() as usize;
											t170 &= t170 - 1;
											ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t167[8 + j] as u64) << 32 | t167[j] as u64) as usize as *const u8, t168[j], x35, ((t169[8 + j] as u64) << 32 | t169[j] as u64) as i64);
										}
									} else {
										let t171 = splat(x35);
										ieada0311f9031904(l, lid0, t162, x33, x32, t171, t165);
									}
									let t172: R<1> = R([vandq_u32(t162[0], live[0])]);
									let t173 = x35;
									x35 = x35.wrapping_add(1u32);
								}
								let t174 = bits(&t161);
								if t174.count_ones() <= 2 {
									let t175 = core::mem::transmute::<R<2>, [u32; 16]>(x33);
									let t176 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
									let t177 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
									let t178 = core::mem::transmute::<R<2>, [u32; 16]>(x29);
									let mut t179 = t174;
									while t179 != 0 {
										let j = t179.trailing_zeros() as usize;
										t179 &= t179 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t175[8 + j] as u64) << 32 | t175[j] as u64) as usize as *const u8, t176[j], t177[j], ((t178[8 + j] as u64) << 32 | t178[j] as u64) as i64);
									}
								} else {
									ieada0311f9031904(l, lid0, t161, x33, x32, x24, x29);
								}
								let t180 = splat(1i32 as u32);
								iaee5656c67a2d849(l, lid0, t161, x33, x32, t180);
							}
							live = R([vbicq_u32(live[0], t117[0])]);
						}
					}
				}
				if any(&live) {
					let t181: R<1> = R([vceqq_u32(x23[0], t29[0])]);
					let t182: R<1> = R([vandq_u32(live[0], t181[0])]);
					{
						live = R([vbicq_u32(live[0], t182[0])]);
					}
					if any(&live) {
						let t183 = splat64(x15 as usize as u64);
						let t184 = splat(2u32);
						let t185 = i5eb6b67aede8ef98(l, lid0, live, t183, t0, t184);
						let t186 = ix_on(live, t185);
						x36 = ld_u32(x15 as *const u8, t186, 1);
						let t187 = i3c9670dfa41a49a7(l, lid0, live, x11, x14, x15, t0, x18, x19);
						x37 = i5f06d0843fcce341(l, lid0, live, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, x16, t0, x22, t187, x18, x19);
						let t188: R<1> = R([vandq_u32(live[0], x26[0])]);
						let mut t189: R<1> = x26;
						if any(&t188) {
							let t190 = splat(if (t34.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
							t189 = R([vbslq_u32(t188[0], t190[0], t189[0])]);
						}
						x38 = t189;
						let t191: R<1> = R([vandq_u32(live[0], x38[0])]);
						if any(&t191) {
							let t192 = i83cb3079a6444c86(l, lid0, t191, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, x39.as_mut_ptr() as *const u8, 0u32);
						}
						let t193 = splat(0i32 as u32);
						let t194: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x36[0]), vreinterpretq_s32_u32(t193[0]))]);
						let t195: R<1> = R([vandq_u32(live[0], t194[0])]);
						if any(&t195) {
							let t196: R<2>;
							let t197 = bits(&t195);
							if t197.count_ones() <= 2 {
								let mut t198 = [0u32; 16];
								let mut t199 = t197;
								while t199 != 0 {
									let j = t199.trailing_zeros() as usize;
									t199 &= t199 - 1;
									let t200 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t201: u64 = t200 as usize as u64;
									t198[j] = t201 as u32;
									t198[8 + j] = (t201 >> 32) as u32;
								}
								t196 = core::mem::transmute::<[u32; 16], R<2>>(t198);
							} else {
								let t202 = i23fa898e87babca6(l, lid0, t195, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
								t196 = splat64(t202 as usize as u64);
							}
							x40 = t196;
							let t203 = addrs_w(x40, t195);
							x41 = ifcc1472b02c95cf2(l, lid0, t195, arg0, x14, x16, x37, x24, x20);
							let t204 = splat(8u32);
							let t205: R<1> = R([vmulq_u32(t204[0], x23[0])]);
							let t206: R<1> = R([vaddq_u32(t205[0], t23[0])]);
							let t207 = splat(4u32);
							let t208: R<1> = R([vmulq_u32(t207[0], t206[0])]);
							let t209 = splat(480u32);
							let t210: R<1> = R([vaddq_u32(t209[0], t208[0])]);
							let t211: R<1> = R([t210[0]]);
							let t212 = x40 + cat_w(t211, Z1);
							sta_u32(t212, t195, x20);
							let t213: R<1> = R([vmulq_u32(t204[0], x23[0])]);
							let t214 = splat(1u32);
							let t215: R<1> = R([vaddq_u32(t213[0], t214[0])]);
							let t216: R<1> = R([vmulq_u32(t207[0], t215[0])]);
							let t217: R<1> = R([vaddq_u32(t209[0], t216[0])]);
							let t218: R<1> = R([t217[0]]);
							let t219 = x40 + cat_w(t218, Z1);
							sta_u32(t219, t195, x41);
							let t220: R<1> = R([vmulq_u32(t204[0], x23[0])]);
							let t221: R<1> = R([vaddq_u32(t220[0], t184[0])]);
							let t222: R<1> = R([vmulq_u32(t207[0], t221[0])]);
							let t223: R<1> = R([vaddq_u32(t209[0], t222[0])]);
							let t224: R<1> = R([t223[0]]);
							let t225 = x40 + cat_w(t224, Z1);
							sta_u32(t225, t195, t23);
							let t226: R<1> = R([vmulq_u32(t204[0], x23[0])]);
							let t227: R<1> = R([vaddq_u32(t226[0], t12[0])]);
							let t228: R<1> = R([vmulq_u32(t207[0], t227[0])]);
							let t229: R<1> = R([vaddq_u32(t209[0], t228[0])]);
							let t230: R<1> = R([t229[0]]);
							let t231 = x40 + cat_w(t230, Z1);
							sta_u32(t231, t195, t29);
							let mut t232 = Z1;
							let t233: R<1> = R([vandq_u32(t195[0], x38[0])]);
							let t234: R<1> = R([vbicq_u32(t195[0], x38[0])]);
							if any(&t233) {
								let t235: R<1>;
								let t236 = bits(&t233);
								if t236.count_ones() <= 2 {
									let t237 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
									let mut t238 = [0u32; 8];
									let mut t239 = t236;
									while t239 != 0 {
										let j = t239.trailing_zeros() as usize;
										t239 &= t239 - 1;
										let t240 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, t237[j], 2u32);
										t238[j] = t240;
									}
									t235 = core::mem::transmute::<[u32; 8], R<1>>(t238);
								} else {
									let t241 = splat64(x14 as usize as u64);
									t235 = i5fc9e3d704c246fd(l, lid0, t233, t241, x20, 2u32);
								}
								let t242: R<1>;
								let t243 = bits(&t233);
								if t243.count_ones() <= 2 {
									let t244 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
									let mut t245 = [0u32; 8];
									let mut t246 = t243;
									while t246 != 0 {
										let j = t246.trailing_zeros() as usize;
										t246 &= t246 - 1;
										let t247 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, t244[j], 1u32);
										t245[j] = t247;
									}
									t242 = core::mem::transmute::<[u32; 8], R<1>>(t245);
								} else {
									let t248 = splat64(x14 as usize as u64);
									t242 = i5fc9e3d704c246fd(l, lid0, t233, t248, x20, 1u32);
								}
								let t249: R<1> = R([vsubq_u32(t242[0], t214[0])]);
								let t250 = splat64(arg0 as usize as u64);
								let t251 = if51983b66f5be3e4(l, lid0, t233, t250, t235, x41, t249);
								let t252: R<1> = R([t251[0]]);
								t232 = R([vbslq_u32(t233[0], t252[0], t232[0])]);
							}
							{
								t232 = R([vbslq_u32(t234[0], t23[0], t232[0])]);
							}
							let t253: R<1> = R([vmulq_u32(t204[0], x23[0])]);
							let t254: R<1> = R([vaddq_u32(t253[0], t207[0])]);
							let t255: R<1> = R([vmulq_u32(t207[0], t254[0])]);
							let t256: R<1> = R([vaddq_u32(t209[0], t255[0])]);
							let t257: R<1> = R([t256[0]]);
							let t258 = x40 + cat_w(t257, Z1);
							sta_u32(t258, t195, t232);
							let mut t259 = Z1;
							let t260: R<1> = R([vandq_u32(t195[0], x38[0])]);
							let t261: R<1> = R([vbicq_u32(t195[0], x38[0])]);
							{
								t259 = R([vbslq_u32(t260[0], t214[0], t259[0])]);
							}
							{
								t259 = R([vbslq_u32(t261[0], t23[0], t259[0])]);
							}
							let t262: R<1> = R([vmulq_u32(t204[0], x23[0])]);
							let t263 = splat(5u32);
							let t264: R<1> = R([vaddq_u32(t262[0], t263[0])]);
							let t265: R<1> = R([vmulq_u32(t207[0], t264[0])]);
							let t266: R<1> = R([vaddq_u32(t209[0], t265[0])]);
							let t267: R<1> = R([t266[0]]);
							let t268 = x40 + cat_w(t267, Z1);
							sta_u32(t268, t195, t259);
							let t269: R<1> = R([vmulq_u32(t204[0], x23[0])]);
							let t270: R<1> = R([vaddq_u32(t269[0], t16[0])]);
							let t271: R<1> = R([vmulq_u32(t207[0], t270[0])]);
							let t272: R<1> = R([vaddq_u32(t209[0], t271[0])]);
							let t273: R<1> = R([t272[0]]);
							let t274 = x40 + cat_w(t273, Z1);
							sta_u32(t274, t195, t23);
							let t275: R<1> = R([vmulq_u32(t204[0], x23[0])]);
							let t276 = splat(7u32);
							let t277: R<1> = R([vaddq_u32(t275[0], t276[0])]);
							let t278: R<1> = R([vmulq_u32(t207[0], t277[0])]);
							let t279: R<1> = R([vaddq_u32(t209[0], t278[0])]);
							let t280: R<1> = R([t279[0]]);
							let t281 = x40 + cat_w(t280, Z1);
							sta_u32(t281, t195, t23);
							let t282: R<1> = R([vandq_u32(t195[0], x38[0])]);
							if any(&t282) {
								let t283: R<2>;
								let t284 = bits(&t282);
								if t284.count_ones() <= 2 {
									let mut t285 = [0u32; 16];
									let mut t286 = t284;
									while t286 != 0 {
										let j = t286.trailing_zeros() as usize;
										t286 &= t286 - 1;
										let t287 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t288: u64 = t287 as usize as u64;
										t285[j] = t288 as u32;
										t285[8 + j] = (t288 >> 32) as u32;
									}
									t283 = core::mem::transmute::<[u32; 16], R<2>>(t285);
								} else {
									let t289 = i23fa898e87babca6(l, lid0, t282, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t283 = splat64(t289 as usize as u64);
								}
								let t290: R<1> = R([vshlq_u32(x21[0], vdupq_n_s32((28u32 & 31) as i32))]);
								let t291 = splat(2147483648u32);
								let t292: R<1> = R([vorrq_u32(t291[0], t290[0])]);
								let t293: R<1> = R([vaddq_u32(x23[0], t214[0])]);
								let t294: R<1> = R([vorrq_u32(t292[0], t293[0])]);
								let t295 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								ifa1d225c9a10dd12(l, lid0, t282, arg0, x14, t34.as_ptr(), t283, x21, x39.as_mut_ptr() as *const u8, 0u32, x24, t295, t294);
							}
							live = R([vbicq_u32(live[0], t195[0])]);
						}
						if any(&live) {
							let t296 = splat(5u32);
							let t297: R<1> = R([vaddq_u32(t296[0], x21[0])]);
							let t298 = ix_on(live, t297);
							let t299 = arg1 as *const u32;
							let mut t300 = Z1;
							let t301 = words1(t298);
							t300 = ldj_u32(|j| t299.add(t301[j] as usize) as *const u8);
							let t302 = splat64(arg0 as usize as u64);
							x42 = icec95f702faee30a(l, lid0, live, t302, t300);
							let t303 = addrs_w(x42, live);
							x43 = 0u32;
							let mut t304 = live;
							loop {
								let t305 = splat(x43);
								let t306: R<1> = R([vcltq_u32(t305[0], x24[0])]);
								t304 = R([vandq_u32(t304[0], t306[0])]);
								if !any(&t304) { break; }
								let t307 = ib0b5e7c40b3ea7af(l, lid0, t304, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, x43);
								let t308 = bits(&t304);
								if t308.count_ones() <= 2 {
									let t309 = core::mem::transmute::<R<2>, [u32; 16]>(x42);
									let t310 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
									let t311 = core::mem::transmute::<R<2>, [u32; 16]>(t307);
									let mut t312 = t308;
									while t312 != 0 {
										let j = t312.trailing_zeros() as usize;
										t312 &= t312 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t309[8 + j] as u64) << 32 | t309[j] as u64) as usize as *const u8, t310[j], x43, ((t311[8 + j] as u64) << 32 | t311[j] as u64) as i64);
									}
								} else {
									let t313 = splat(x43);
									ieada0311f9031904(l, lid0, t304, x42, x23, t313, t307);
								}
								let t314: R<1> = R([vandq_u32(t304[0], live[0])]);
								let t315 = x43;
								x43 = x43.wrapping_add(1u32);
							}
							let t316: R<1> = R([vandq_u32(live[0], x26[0])]);
							if any(&t316) {
								let t317 = splat(4u32);
								let t318: R<1> = R([vmulq_u32(t317[0], x37[0])]);
								let t319: R<1> = R([vaddq_u32(t318[0], t184[0])]);
								let t320: R<1> = R([vmulq_u32(t317[0], t319[0])]);
								let t321 = splat(384u32);
								let t322: R<1> = R([vaddq_u32(t321[0], t320[0])]);
								let t323 = ix_on(t316, t322);
								let t324 = ld_u32(x16 as *const u8, t323, 1);
								let t325: R<1> = R([vsubq_u32(t39[0], t324[0])]);
								let t326 = bits(&t316);
								if t326.count_ones() <= 2 {
									let t327 = core::mem::transmute::<R<2>, [u32; 16]>(x42);
									let t328 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
									let t329 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
									let t330 = core::mem::transmute::<R<1>, [u32; 8]>(t325);
									let mut t331 = t326;
									while t331 != 0 {
										let j = t331.trailing_zeros() as usize;
										t331 &= t331 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t327[8 + j] as u64) << 32 | t327[j] as u64) as usize as *const u8, t328[j], t329[j], ((t330[j] as usize).wrapping_mul(1) as u64) as i64);
									}
								} else {
									let t332 = cat_w(lo(t325), Z1);
									ieada0311f9031904(l, lid0, t316, x42, x23, x24, t332);
								}
							}
							iaee5656c67a2d849(l, lid0, live, x42, x23, x36);
							let t333: R<1> = R([vandq_u32(live[0], x38[0])]);
							if any(&t333) {
								let t334: R<2>;
								let t335 = bits(&t333);
								if t335.count_ones() <= 2 {
									let mut t336 = [0u32; 16];
									let mut t337 = t335;
									while t337 != 0 {
										let j = t337.trailing_zeros() as usize;
										t337 &= t337 - 1;
										let t338 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t339: u64 = t338 as usize as u64;
										t336[j] = t339 as u32;
										t336[8 + j] = (t339 >> 32) as u32;
									}
									t334 = core::mem::transmute::<[u32; 16], R<2>>(t336);
								} else {
									let t340 = i23fa898e87babca6(l, lid0, t333, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t334 = splat64(t340 as usize as u64);
								}
								let t341 = ifcc1472b02c95cf2(l, lid0, t333, arg0, x14, x16, x37, x24, x20);
								let t342: R<1> = R([vcneq_u32(t341[0], t39[0])]);
								let t343: R<1> = R([vshlq_u32(x21[0], vdupq_n_s32((28u32 & 31) as i32))]);
								let t344 = splat(1u32);
								let t345: R<1> = R([vaddq_u32(x23[0], t344[0])]);
								let t346: R<1> = R([vorrq_u32(t343[0], t345[0])]);
								ifa1d225c9a10dd12(l, lid0, t333, arg0, x14, t34.as_ptr(), t334, x21, x39.as_mut_ptr() as *const u8, 0u32, x24, t342, t346);
							}
							let t347: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x36[0]), vreinterpretq_s32_u32(t193[0]))]);
							let t348: R<1> = R([vandq_u32(x38[0], t347[0])]);
							let t349: R<1> = R([vandq_u32(live[0], t348[0])]);
							{
								let t350: R<2>;
								let t351 = bits(&t349);
								if t351.count_ones() <= 2 {
									let mut t352 = [0u32; 16];
									let mut t353 = t351;
									while t353 != 0 {
										let j = t353.trailing_zeros() as usize;
										t353 &= t353 - 1;
										let t354 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t355: u64 = t354 as usize as u64;
										t352[j] = t355 as u32;
										t352[8 + j] = (t355 >> 32) as u32;
									}
									t350 = core::mem::transmute::<[u32; 16], R<2>>(t352);
								} else {
									let t356 = i23fa898e87babca6(l, lid0, t349, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t350 = splat64(t356 as usize as u64);
								}
								let t357: R<2>;
								let t358 = bits(&t349);
								if t358.count_ones() <= 2 {
									let mut t359 = [0u32; 16];
									let mut t360 = t358;
									while t360 != 0 {
										let j = t360.trailing_zeros() as usize;
										t360 &= t360 - 1;
										let t361 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t362: u64 = t361 as usize as u64;
										t359[j] = t362 as u32;
										t359[8 + j] = (t362 >> 32) as u32;
									}
									t357 = core::mem::transmute::<[u32; 16], R<2>>(t359);
								} else {
									let t363 = i23fa898e87babca6(l, lid0, t349, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t357 = splat64(t363 as usize as u64);
								}
								let t364 = t357 + splat64(360u64);
								let t365 = lda_u32(t364, t349);
								i48841945a05f40a5(l, lid0, t349, t350, t365, x21, x42, x23);
							}
						}
					}
				}
			}
		}
	}
}

/// `col_val`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b87902b078cd66c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5 = splat(12u32);
	let t6: R<1> = R([vaddq_u32(x1[0], t5[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = x0 + cat_w(t7, Z1);
	let t9 = lda_u32(t8, live);
	let t10: R<1> = R([t9[0]]);
	let t11 = shl64(cat_w(t10, Z1), 32u64 as u32);
	let t12: R<1> = R([t4[0]]);
	res = cat_w(t12, Z1) | t11;
	return res;
}

/// `ukl_tg_min`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6bb0a54df7032608(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32, x2: u32, arg8: *const u8) -> u32 {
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
	x4 = x1 & 7u32;
	x5 = x1 >> 3;
	x6 = x2.checked_div(8u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		res = i5f5b605a7e82c285(l, lid0, live, x0);
		return res;
	}
	x7 = i5f5b605a7e82c285(l, lid0, live, x0);
	let t0 = iota(x4);
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		if any(&t3) { (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x7); }
	}
	i20df2760bcb5ce2d(l, lid0, live);
	x8 = splat(4294967295u32);
	x9 = x4;
	let mut t4 = live;
	loop {
		let t5 = bits(&t4);
		if t5.count_ones() <= 2 {
			let mut t6 = t5;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
				let mut x8_j: u32 = t7[j];
				let mut x9_j: u32 = x9.wrapping_add(j as u32);
				loop {
					if !(x9_j < x6) { break; }
					let t8: u32;
					if (((arg8.wrapping_add((((x9_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) < (x8_j)) {
						t8 = (arg8.wrapping_add((x9_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
					} else {
						t8 = x8_j;
					}
					x8_j = t8;
					x9_j = x9_j.wrapping_add(8u32);
				}
				let mut t9 = words1(x8);
				t9[j] = x8_j as u32;
				x8 = regs1(t9);
			}
			break;
		}
		let t10 = iota(x9);
		let t11 = splat(x6);
		let t12: R<1> = R([vcltq_u32(t10[0], t11[0])]);
		t4 = R([vandq_u32(t4[0], t12[0])]);
		if !any(&t4) { break; }
		let mut t13: R<1>;
		if all(&t4) {
			let t14 = (arg8 as *const u32).add(x9 as usize);
			t13 = R([vld1q_u32(t14.add(0))]);
		} else {
			let t15 = ix_on(t4, t10);
			let t16 = arg8 as *const u32;
			let mut t17 = Z1;
			let t18 = words1(t15);
			t17 = ldj_u32(|j| t16.add(t18[j] as usize) as *const u8);
			t13 = t17;
		}
		let t19: R<1> = R([vcltq_u32(t13[0], x8[0])]);
		let mut t20 = Z1;
		let t21: R<1> = R([vandq_u32(t4[0], t19[0])]);
		let t22: R<1> = R([vbicq_u32(t4[0], t19[0])]);
		if any(&t21) {
			let mut t23: R<1>;
			if all(&t21) {
				let t24 = (arg8 as *const u32).add(x9 as usize);
				t23 = R([vld1q_u32(t24.add(0))]);
			} else {
				let t25 = ix_on(t21, t10);
				let t26 = arg8 as *const u32;
				let mut t27 = Z1;
				let t28 = words1(t25);
				t27 = ldj_u32(|j| t26.add(t28[j] as usize) as *const u8);
				t23 = t27;
			}
			t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
		}
		{
			t20 = R([vbslq_u32(t22[0], x8[0], t20[0])]);
		}
		x8 = R([vbslq_u32(t4[0], t20[0], x8[0])]);
		let t29: R<1> = R([vandq_u32(t4[0], live[0])]);
		x9 = x9.wrapping_add(8u32);
	}
	x10 = i5f5b605a7e82c285(l, lid0, live, x8);
	i20df2760bcb5ce2d(l, lid0, live);
	res = x10;
	return res;
}

/// `atoms_set`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6bb0d06247a0251e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) {
	let mut live = k;
	if !any(&live) { return; }
	((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(8usize) as *const u32).read_unaligned().wrapping_add(x1) as u64) as usize) as *mut u64).write_unaligned(x2 as u64);
}

/// `clif_rows_at`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6bdd66583a7949f5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: u32) -> R<1> {
	let mut x6: u32 = 0;
	let [mut x4, mut x5, mut x7, mut x8, mut x9] = [Z1; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	x4 = t0;
	x5 = t0;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = splat(8u32);
	let t2: R<1> = R([vaddq_u32(x4[0], t1[0])]);
	let t3 = ix_on(live, t2);
	x7 = ld_u32(x0 as *const u8, t3, 1);
	let t4 = splat64(x0 as usize as u64);
	let t5 = splat(x6);
	x8 = i4d811ae6bb673851(l, lid0, live, t4, x4, t5);
	x9 = icfaa2b786918e018(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `ukl_ld_window`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6bed5d03545171b9(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: u32) -> R<2> {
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
		let t29: [usize; 8] = core::array::from_fn(|j| t12[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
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

/// `consolidate_passes_more`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c657faeab41b8e6(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = i25387e31e9d877d6(l, lid0, splat(u32::MAX), arg0, x1, x2, 1i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t1, x6_44);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i0ae9de9c8bf4cb17(l, lid0, x7_0, 12u32, x6_44);
	return res;
}

/// `wv_bound`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c70da7e5e23f4eb(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: R<1>, x10: u32) -> R<1> {
    let a0: *const u8 = (x6.wrapping_add(24usize) as *const *const u8).read_unaligned();
	let mut x13: u32 = 0;
	let [mut x11, mut x12, mut x14, mut x15] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	x11 = ie3f59bb709e17b41(l, lid0, live, t0, x9);
	let t1 = i432ee795c44c84ee(l, lid0, live, x11);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = splat64(0u64);
		let t4 = Z1;
		let t5 = ic9fb15247d1fdb79(l, lid0, t2, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t3, t4);
		res = R([vbslq_u32(t2[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t6: R<1>;
		let t7 = bits(&live);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 0u32);
				t8[j] = t10;
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			let t11 = splat64(x7 as usize as u64);
			let t12 = iota(x8);
			let t13 = Z1;
			t6 = i5eb6b67aede8ef98(l, lid0, live, t11, t12, t13);
		}
		let t14 = ix_on(live, t6);
		let t15 = ld_u32(x7 as *const u8, t14, 1);
		let t16: R<1>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<1>, [u32; 8]>(t15);
			let mut t19 = [0u32; 8];
			let mut t20 = t17;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i40d7fc972253f69e(l, lid0, splat(u32::MAX), x1, t18[j]);
				t19[j] = t21;
			}
			t16 = core::mem::transmute::<[u32; 8], R<1>>(t19);
		} else {
			t16 = ie87b9e27d1fb4d24(l, lid0, live, x1, t15);
		}
		let t22 = Z1;
		let t23: R<1> = R([vceqq_u32(t16[0], t22[0])]);
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25 = splat(3u32);
			let t26: R<1> = R([vceqq_u32(x11[0], t25[0])]);
			let t27 = splat(4u32);
			let t28: R<1> = R([vceqq_u32(x11[0], t27[0])]);
			let t29: R<1> = R([vorrq_u32(t26[0], t28[0])]);
			let t30: R<1> = R([vandq_u32(t24[0], t29[0])]);
			{
				let t31 = splat(1u32);
				res = R([vbslq_u32(t30[0], t31[0], res[0])]);
				live = R([vbicq_u32(live[0], t30[0])]);
			}
			let t32: R<1> = R([vandq_u32(t24[0], live[0])]);
			if any(&t32) {
				let t33 = splat(1u32);
				let t34: R<1> = R([vcneq_u32(x11[0], t33[0])]);
				let t35 = splat(2u32);
				let t36: R<1> = R([vcneq_u32(x11[0], t35[0])]);
				let t37: R<1> = R([vandq_u32(t34[0], t36[0])]);
				let t38: R<1> = R([vandq_u32(t32[0], t37[0])]);
				if any(&t38) {
					let t39 = splat64(0u64);
					let t40 = ic9fb15247d1fdb79(l, lid0, t38, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t39, t22);
					res = R([vbslq_u32(t38[0], t40[0], res[0])]);
					live = R([vbicq_u32(live[0], t38[0])]);
				}
				let t41: R<1> = R([vandq_u32(t32[0], live[0])]);
				if any(&t41) {
					let t42: R<1>;
					let t43 = bits(&t41);
					if t43.count_ones() <= 2 {
						let mut t44 = [0u32; 8];
						let mut t45 = t43;
						while t45 != 0 {
							let j = t45.trailing_zeros() as usize;
							t45 &= t45 - 1;
							let t46 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 1u32);
							t44[j] = t46;
						}
						t42 = core::mem::transmute::<[u32; 8], R<1>>(t44);
					} else {
						let t47 = splat64(x7 as usize as u64);
						let t48 = iota(x8);
						t42 = i5eb6b67aede8ef98(l, lid0, t41, t47, t48, t33);
					}
					let t49 = ix_on(t41, t42);
					x12 = ld_u32(x7 as *const u8, t49, 1);
					let t50 = splat64(x2 as usize as u64);
					let t51 = splat64(x3 as usize as u64);
					let t52 = if965850cd8c73849(l, lid0, t41, arg0, t50, x12, t51, a0);
					let t53: R<2>;
					let t54 = bits(&t41);
					if t54.count_ones() <= 2 {
						let t55 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
						let mut t56 = [0u32; 16];
						let mut t57 = t54;
						while t57 != 0 {
							let j = t57.trailing_zeros() as usize;
							t57 &= t57 - 1;
							let t58 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x2, t55[j]);
							let t59: u64 = t58 as u64;
							t56[j] = t59 as u32;
							t56[8 + j] = (t59 >> 32) as u32;
						}
						t53 = core::mem::transmute::<[u32; 16], R<2>>(t56);
					} else {
						let t60 = splat64(x2 as usize as u64);
						t53 = i075147a08bfd61a8(l, lid0, t41, t60, x12);
					}
					let t61: R<1>;
					let t62 = bits(&t41);
					if t62.count_ones() <= 2 {
						let t63 = core::mem::transmute::<R<2>, [u32; 16]>(t53);
						let t64 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
						let mut t65 = [0u32; 8];
						let mut t66 = t62;
						while t66 != 0 {
							let j = t66.trailing_zeros() as usize;
							t66 &= t66 - 1;
							let t67: *const u8 = ((t52.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t68 = i26abf3c251746bfe(l, lid0, x1, t67, ((t63[8 + j] as u64) << 32 | t63[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t64[j]);
							t65[j] = vgetq_lane_u32::<0>(t68[0]);
						}
						t61 = core::mem::transmute::<[u32; 8], R<1>>(t65);
					} else {
						let t69 = iota(0u32);
						let t70: R<1> = R([vmulq_u32(t69[0], vdupq_n_u32(176))]);
						let t71: R<1> = R([vmulhiq_u32(t69[0], vdupq_n_u32(176))]);
						let t72 = cat_w(lo(t70), lo(t71));
						let t73 = splat64((t52.as_ptr() as *const u8) as usize as u64) + t72;
						let t74 = cat_w(lo(t73), hi(t73));
						t61 = i94ece5c3f42112d4(l, lid0, t41, x1, t74, t53, x7, x8, x9);
					}
					res = R([vbslq_u32(t41[0], t61[0], res[0])]);
					live = R([vbicq_u32(live[0], t41[0])]);
				}
			}
		}
		if any(&live) {
			let t75 = splat(1u32);
			let t76: R<1> = R([vceqq_u32(x11[0], t75[0])]);
			let t77: R<1> = R([vandq_u32(live[0], t76[0])]);
			if any(&t77) {
				let t78 = splat64(x4 as usize as u64);
				let t79 = iota(x8);
				let t80 = ib4277bccd8f0705b(l, lid0, t77, arg0, x1, t78, x7, t79, x6);
				let t81 = iff52c081f07cdcc8(l, lid0, t77, t80.as_ptr() as *const u8, 0u32, x9);
				res = R([vbslq_u32(t77[0], t81[0], res[0])]);
				live = R([vbicq_u32(live[0], t77[0])]);
			}
			if any(&live) {
				let t82 = splat(2u32);
				let t83: R<1> = R([vceqq_u32(x11[0], t82[0])]);
				let t84: R<1> = R([vandq_u32(live[0], t83[0])]);
				if any(&t84) {
					x14 = t22;
					x15 = t22;
					let t85 = splat64(x4 as usize as u64);
					let t86 = iota(x8);
					let t87 = ib4277bccd8f0705b(l, lid0, t84, arg0, x1, t85, x7, t86, x6);
					let t88 = t87.as_ptr() as *const u8;
					let t89 = i3857961c75c46049(l, lid0, t84, t88, 0u32, x9, &mut x14, &mut x15);
					res = R([vbslq_u32(t84[0], x14[0], res[0])]);
					live = R([vbicq_u32(live[0], t84[0])]);
				}
				if any(&live) {
					let t90 = splat(3u32);
					let t91: R<1> = R([vceqq_u32(x11[0], t90[0])]);
					let t92 = splat(4u32);
					let t93: R<1> = R([vceqq_u32(x11[0], t92[0])]);
					let t94: R<1> = R([vorrq_u32(t91[0], t93[0])]);
					let t95: R<1> = R([vandq_u32(live[0], t94[0])]);
					{
						res = R([vbslq_u32(t95[0], t75[0], res[0])]);
						live = R([vbicq_u32(live[0], t95[0])]);
					}
					if any(&live) {
						let t96 = splat64(0u64);
						let t97 = ic9fb15247d1fdb79(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t96, t22);
						res = R([vbslq_u32(live[0], t97[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `fr_len`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c8e98bfafafbb28(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(320usize) as *const u32).read_unaligned();
	return res;
}

/// `runs_arity`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6cd760f636978dbc(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(344u64);
	res = lda_u32(t0, live);
	return res;
}

/// `span_len`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6cd9c82ced3f1e84(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `enc_stats`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ce02311172e468e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [u8; 88] {
	let mut x2 = [0u8; 88];
	let mut live = k;
	let mut res: [u8; 88] = [0u8; 88];
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	let t1 = ld_u64(x0 as *const u8, t0, 1);
	let t2 = core::mem::transmute::<R<2>, [u32; 16]>(t1);
	let t3 = bits(&live);
	if t3 != 0 { let j = 31 - t3.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8) as *mut i64).write_unaligned(((t2[8 + j] as u64) << 32 | t2[j] as u64) as i64); }
	let t4 = splat(8u32);
	let t5: R<1> = R([vaddq_u32(x1[0], t4[0])]);
	let t6 = ix_on(live, t5);
	let t7 = ld_u64(x0 as *const u8, t6, 1);
	let t8 = core::mem::transmute::<R<2>, [u32; 16]>(t7);
	let t9 = bits(&live);
	if t9 != 0 { let j = 31 - t9.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut i64).write_unaligned(((t8[8 + j] as u64) << 32 | t8[j] as u64) as i64); }
	let t10 = splat(16u32);
	let t11: R<1> = R([vaddq_u32(x1[0], t10[0])]);
	let t12 = ix_on(live, t11);
	let t13 = ld_u64(x0 as *const u8, t12, 1);
	let t14 = core::mem::transmute::<R<2>, [u32; 16]>(t13);
	let t15 = bits(&live);
	if t15 != 0 { let j = 31 - t15.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u64).write_unaligned((t14[8 + j] as u64) << 32 | t14[j] as u64); }
	let t16 = splat(24u32);
	let t17: R<1> = R([vaddq_u32(x1[0], t16[0])]);
	let t18 = ix_on(live, t17);
	let t19 = ld_u64(x0 as *const u8, t18, 1);
	let t20 = core::mem::transmute::<R<2>, [u32; 16]>(t19);
	let t21 = bits(&live);
	if t21 != 0 { let j = 31 - t21.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(40usize).wrapping_add(8usize) as *mut i64).write_unaligned(((t20[8 + j] as u64) << 32 | t20[j] as u64) as i64); }
	let t22 = splat(32u32);
	let t23: R<1> = R([vaddq_u32(x1[0], t22[0])]);
	let t24 = ix_on(live, t23);
	let t25 = ld_u64(x0 as *const u8, t24, 1);
	let t26 = core::mem::transmute::<R<2>, [u32; 16]>(t25);
	let t27 = bits(&live);
	if t27 != 0 { let j = 31 - t27.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u64).write_unaligned((t26[8 + j] as u64) << 32 | t26[j] as u64); }
	let t28 = splat(40u32);
	let t29: R<1> = R([vaddq_u32(x1[0], t28[0])]);
	let t30 = ix_on(live, t29);
	let t31 = ld_u64(x0 as *const u8, t30, 1);
	let t32 = core::mem::transmute::<R<2>, [u32; 16]>(t31);
	let t33 = bits(&live);
	if t33 != 0 { let j = 31 - t33.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add(8usize) as *mut i64).write_unaligned(((t32[8 + j] as u64) << 32 | t32[j] as u64) as i64); }
	let t34 = splat(48u32);
	let t35: R<1> = R([vaddq_u32(x1[0], t34[0])]);
	let t36 = ix_on(live, t35);
	let t37 = ld_u64(x0 as *const u8, t36, 1);
	let t38 = core::mem::transmute::<R<2>, [u32; 16]>(t37);
	let t39 = bits(&live);
	if t39 != 0 { let j = 31 - t39.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u64).write_unaligned((t38[8 + j] as u64) << 32 | t38[j] as u64); }
	let t40 = splat(56u32);
	let t41: R<1> = R([vaddq_u32(x1[0], t40[0])]);
	let t42 = ix_on(live, t41);
	let t43 = ld_u32(x0 as *const u8, t42, 1);
	let t44 = bits(&live);
	if t44 != 0 {
	    let j = 31 - t44.leading_zeros() as usize;
	    ((x2.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t43)[j]);
	}
	let t45 = splat(60u32);
	let t46: R<1> = R([vaddq_u32(x1[0], t45[0])]);
	let t47 = ix_on(live, t46);
	let t48 = ld_u32(x0 as *const u8, t47, 1);
	let t49 = bits(&live);
	if t49 != 0 {
	    let j = 31 - t49.leading_zeros() as usize;
	    ((x2.as_mut_ptr() as *const u8).wrapping_add(84usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t48)[j]);
	}
	let t50 = splat(64u32);
	let t51: R<1> = R([vaddq_u32(x1[0], t50[0])]);
	let t52 = ix_on(live, t51);
	let t53 = ld_u64(x0 as *const u8, t52, 1);
	let t54 = core::mem::transmute::<R<2>, [u32; 16]>(t53);
	let t55 = bits(&live);
	if t55 != 0 { let j = 31 - t55.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut i64).write_unaligned(((t54[8 + j] as u64) << 32 | t54[j] as u64) as i64); }
	let t56 = splat(72u32);
	let t57: R<1> = R([vaddq_u32(x1[0], t56[0])]);
	let t58 = ix_on(live, t57);
	let t59 = ld_u64(x0 as *const u8, t58, 1);
	let t60 = core::mem::transmute::<R<2>, [u32; 16]>(t59);
	let t61 = bits(&live);
	if t61 != 0 { let j = 31 - t61.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut i64).write_unaligned(((t60[8 + j] as u64) << 32 | t60[j] as u64) as i64); }
	let t62 = splat(80u32);
	let t63: R<1> = R([vaddq_u32(x1[0], t62[0])]);
	let t64 = ix_on(live, t63);
	let t65 = ld_u64(x0 as *const u8, t64, 1);
	let t66 = core::mem::transmute::<R<2>, [u32; 16]>(t65);
	let t67 = bits(&live);
	if t67 != 0 { let j = 31 - t67.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut i64).write_unaligned(((t66[8 + j] as u64) << 32 | t66[j] as u64) as i64); }
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 88]).read_unaligned();
	return res;
}

/// `kill_place_pass`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d2ac677a6df5281(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32, x3: R<2>, x4: R<1>, x5: R<1>, x6: R<1>, x7: u32) {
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
	let t7 = i4f9e61dfcd7fe5fe(l, lid0, live, x0b, x0i, x3, x8, x6, t6, x7);
	let t8 = splat(4u32);
	let t9: R<1> = R([vmulq_u32(t8[0], t7[0])]);
	let t10: R<1> = R([vaddq_u32(x9[0], t9[0])]);
	let t11: R<1> = R([t10[0]]);
	let t12 = x3 + cat_w(t11, Z1);
	sta_u32(t12, live, t4);
}

/// `i128_lt`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d678aecc7ab6084(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 88);
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t4, 16);
	let t6 = lt64s(t2, t5);
	let t7: R<1> = R([vbicq_u32(live[0], t6[0])]);
	let mut t8: R<1> = t6;
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t9, 88);
		let t11 = ix_on(t7, t3);
		let t12 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t11, 16);
		let t13 = eq64(t10, t12);
		let t14 = ix_on(t7, t0);
		let t15 = ld_u64(x0b as *const u8, t14, 88);
		let t16 = ix_on(t7, t3);
		let t17 = ld_u64(x1b as *const u8, t16, 16);
		let t18 = lt64(t15, t17);
		let t19: R<1> = R([vandq_u32(t13[0], t18[0])]);
		t8 = R([vbslq_u32(t7[0], t19[0], t8[0])]);
	}
	res = t8;
	return res;
}

/// `delta_r64`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d83eb77cf3ec40b(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = x0.wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
	return res;
}

/// `i128_min`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6da425032787ca5d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> [u8; 16] {
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	let t0 = i51f172e069326144(l, lid0, live, x1, x0);
	let t1 = i39424e0107048d74(l, lid0, live, t0, x1, x0);
	res = (t1.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

