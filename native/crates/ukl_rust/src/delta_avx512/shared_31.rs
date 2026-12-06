//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `runs_index`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fa3c6c48fa6423a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) {
	let mut x9: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x12, mut x14, mut x16, mut x18, mut x19, mut x21, mut x22, mut x24, mut x25] = [Z1; 14];
	let [mut x3, mut x4, mut x11, mut x15, mut x17, mut x20, mut x23] = [Z2; 7];
	let mut live = k;
	if !any(&live) { return; }
	x3 = ic0917ea9d36c2fe0(l, lid0, live, x0, x1);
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
			let t13 = core::mem::transmute::<R<2>, [u32; 32]>(t10);
			let mut t14 = [0u32; 16];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t13[16 + j] as u64) << 32 | t13[j] as u64) as u64 as usize as *const u8);
				t14[j] = t16;
			}
			t11 = core::mem::transmute::<[u32; 16], R<1>>(t14);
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
			let t26 = i7de927e637aaac8c(l, lid0, t19, t23, t17, t25);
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
				let t41 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let t42 = core::mem::transmute::<R<1>, [u32; 16]>(t38);
				let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t44 = [0u32; 16];
				let mut t45 = t40;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i796fff9e652aac03(l, lid0, splat(u32::MAX), ((t41[16 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, t42[j], t43[j]);
					t44[j] = if t46 { u32::MAX } else { 0 };
				}
				t39 = core::mem::transmute::<[u32; 16], R<1>>(t44);
			} else {
				t39 = i7fa74f03bba4ffd6(l, lid0, t34, x0, t38, x1);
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
			let t62 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t63 = [0u32; 16];
			let mut t64 = t61;
			while t64 != 0 {
				let j = t64.trailing_zeros() as usize;
				t64 &= t64 - 1;
				let t65 = i26a8d1968575724a(l, lid0, splat(u32::MAX), ((t62[16 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8);
				t63[j] = t65;
			}
			t60 = core::mem::transmute::<[u32; 16], R<1>>(t63);
		} else {
			t60 = i6cd760f636978dbc(l, lid0, t59, x0);
		}
		x10 = t60;
		let mut t66 = t59;
		loop {
			let t67 = splat(x9);
			let t68: R<1> = R([vcltq_u32(t67[0], x10[0])]);
			t66 = R([vandq_u32(t66[0], t68[0])]);
			if !any(&t66) { break; }
			let mut t69 = Z1;
			let t70 = x0 + splat64(648u32.wrapping_add(8u32.wrapping_mul(x9)) as u64);
			x11 = lda_u64(t70, t66);
			let t71 = eq64(x11, splat64(0u64));
			let t72: R<1> = R([vandq_u32(t66[0], t71[0])]);
			if any(&t72) {
				t69 = R([vorrq_u32(t69[0], t72[0])]);
			}
			let t73: R<1> = R([vbicq_u32(vandq_u32(t66[0], live[0]), t69[0])]);
			if any(&t73) {
				let t74 = x0 + x11;
				let t75: R<2>;
				let t76 = bits(&t73);
				if t76.count_ones() <= 2 {
					let t77 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
					let t78 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
					let mut t79 = [0u32; 32];
					let mut t80 = t76;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t77[16 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j], x9);
						let t82: u64 = t81 as u64;
						t79[j] = t82 as u32;
						t79[16 + j] = (t82 >> 32) as u32;
					}
					t75 = core::mem::transmute::<[u32; 32], R<2>>(t79);
				} else {
					let t83 = splat(x9);
					t75 = ida10d64194e4ab8c(l, lid0, t73, x0, x1, t83);
				}
				let t84: R<1>;
				let t85 = bits(&t73);
				if t85.count_ones() <= 2 {
					let t86 = core::mem::transmute::<R<2>, [u32; 32]>(t75);
					let t87 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let mut t88 = [0u32; 16];
					let mut t89 = t85;
					while t89 != 0 {
						let j = t89.trailing_zeros() as usize;
						t89 &= t89 - 1;
						let t90 = i87318ad3e22927be(l, lid0, splat(u32::MAX), ((t86[16 + j] as u64) << 32 | t86[j] as u64) as i64, t87[j]);
						t88[j] = t90;
					}
					t84 = core::mem::transmute::<[u32; 16], R<1>>(t88);
				} else {
					t84 = i3e5aa0d5c66006d2(l, lid0, t73, t75, x5);
				}
				let t91: R<1> = R([vshlq_n_u32::<2>(t84[0])]);
				let t92: R<1> = R([vshrq_n_u32::<30>(t84[0])]);
				let t93 = cat_w(t91, t92);
				let t94 = t74 + t93;
				let t95 = splat(1u32);
				let t96: R<1> = R([vaddq_u32(x1[0], t95[0])]);
				x12 = i18748cbb1bc0f8a0(l, lid0, t73, t94, t96);
				let t97: R<2>;
				let t98 = bits(&t73);
				if t98.count_ones() <= 2 {
					let t99 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
					let t100 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let mut t101 = [0u32; 32];
					let mut t102 = t98;
					while t102 != 0 {
						let j = t102.trailing_zeros() as usize;
						t102 &= t102 - 1;
						let t103 = i76770aa9d4fe605b(l, lid0, splat(u32::MAX), (t99[16 + j] as u64) << 32 | t99[j] as u64, t100[j]);
						let t104: u64 = t103;
						t101[j] = t104 as u32;
						t101[16 + j] = (t104 >> 32) as u32;
					}
					t97 = core::mem::transmute::<[u32; 32], R<2>>(t101);
				} else {
					t97 = ib078bf246a262a09(l, lid0, t73, x11, x5);
				}
				let t105: R<1> = R([vmulq_u32(t54[0], x1[0])]);
				let t106: R<1> = R([t105[0]]);
				let t107 = t97 + cat_w(t106, Z1);
				let t108 = x0 + t107;
				sta_u32(t108, t73, x12);
			}
			let t109: R<1> = R([vandq_u32(t66[0], live[0])]);
			let t110 = x9;
			x9 = x9.wrapping_add(1u32);
		}
	}
	let t111 = splat(0i32 as u32);
	let t112: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x2[0]), vreinterpretq_s32_u32(t111[0]))]);
	let t113: R<1> = R([vandq_u32(t112[0], live[0])]);
	if any(&t113) {
		x13 = 0u32;
		x14 = i6cd760f636978dbc(l, lid0, live, x0);
		let mut t114 = live;
		loop {
			let t115 = splat(x13);
			let t116: R<1> = R([vcltq_u32(t115[0], x14[0])]);
			t114 = R([vandq_u32(t114[0], t116[0])]);
			if !any(&t114) { break; }
			let t117: R<2>;
			let t118 = bits(&t114);
			if t118.count_ones() <= 2 {
				let t119 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let t120 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t121 = [0u32; 32];
				let mut t122 = t118;
				while t122 != 0 {
					let j = t122.trailing_zeros() as usize;
					t122 &= t122 - 1;
					let t123 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t119[16 + j] as u64) << 32 | t119[j] as u64) as usize as *const u8, t120[j], x13);
					let t124: u64 = t123 as u64;
					t121[j] = t124 as u32;
					t121[16 + j] = (t124 >> 32) as u32;
				}
				t117 = core::mem::transmute::<[u32; 32], R<2>>(t121);
			} else {
				let t125 = splat(x13);
				t117 = ida10d64194e4ab8c(l, lid0, t114, x0, x1, t125);
			}
			x15 = t117;
			let t126 = x0 + splat64(376u32.wrapping_add(x13) as u64);
			let t127 = lda_u8(t126, t114);
			let t128 = splat(1u32);
			x16 = R([vceqq_u32(t127[0], t128[0])]);
			x17 = x15 ^ splat64(9223372036854775808u64);
			let mut t129 = Z1;
			let t130: R<1> = R([vandq_u32(t114[0], x16[0])]);
			let t131: R<1> = R([vbicq_u32(t114[0], x16[0])]);
			{
				let t132: R<1> = R([x17[0]]);
				t129 = R([vbslq_u32(t130[0], t132[0], t129[0])]);
			}
			{
				let t133: R<1> = R([x15[0]]);
				let t134 = splat(2147483648u32);
				let t135: R<1> = R([veorq_u32(t133[0], t134[0])]);
				t129 = R([vbslq_u32(t131[0], t135[0], t129[0])]);
			}
			x18 = t129;
			let mut t136 = Z1;
			let t137: R<1> = R([vandq_u32(t114[0], x16[0])]);
			let t138: R<1> = R([vbicq_u32(t114[0], x16[0])]);
			{
				let t139 = shr64(x17, 32u64 as u32);
				let t140: R<1> = R([t139[0]]);
				t136 = R([vbslq_u32(t137[0], t140[0], t136[0])]);
			}
			{
				let t141 = Z1;
				t136 = R([vbslq_u32(t138[0], t141[0], t136[0])]);
			}
			x19 = t136;
			let t142 = x0 + splat64(776u64);
			x20 = t142 + splat64(16u32.wrapping_mul(x13) as u64);
			let t143 = addrs_w(x20, t114);
			let t144: R<1>;
			let t145 = bits(&t114);
			if t145.count_ones() <= 2 {
				let t146 = core::mem::transmute::<R<2>, [u32; 32]>(x20);
				let mut t147 = [0u32; 16];
				let mut t148 = t145;
				while t148 != 0 {
					let j = t148.trailing_zeros() as usize;
					t148 &= t148 - 1;
					let t149 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t146[16 + j] as u64) << 32 | t146[j] as u64) as usize as *const u8);
					t147[j] = t149;
				}
				t144 = core::mem::transmute::<[u32; 16], R<1>>(t147);
			} else {
				t144 = i37864869d0862691(l, lid0, t114, x20);
			}
			let t150: R<1> = R([vcltq_u32(x18[0], t144[0])]);
			let t151: R<1> = R([vandq_u32(t114[0], t150[0])]);
			{
				let t152 = icdbd8537707d5465(l, lid0, t151, x20, x18);
			}
			let t153 = x20 + splat64(1u64.wrapping_mul(4u64));
			let t154: [usize; 16] = core::array::from_fn(|j| t143[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
			let t155: R<1>;
			let t156 = bits(&t114);
			if t156.count_ones() <= 2 {
				let t157 = core::mem::transmute::<R<2>, [u32; 32]>(t153);
				let mut t158 = [0u32; 16];
				let mut t159 = t156;
				while t159 != 0 {
					let j = t159.trailing_zeros() as usize;
					t159 &= t159 - 1;
					let t160 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t157[16 + j] as u64) << 32 | t157[j] as u64) as u64 as usize as *const u8);
					t158[j] = t160;
				}
				t155 = core::mem::transmute::<[u32; 16], R<1>>(t158);
			} else {
				t155 = i37864869d0862691(l, lid0, t114, t153);
			}
			let t161: R<1> = R([vcgtq_u32(x18[0], t155[0])]);
			let t162: R<1> = R([vandq_u32(t114[0], t161[0])]);
			{
				let t163 = x20 + splat64(1u64.wrapping_mul(4u64));
				let t164: [usize; 16] = core::array::from_fn(|j| t143[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
				let t165 = if5155aa0a9a14fc5(l, lid0, t162, t163, x18);
			}
			let t166 = x20 + splat64(2u64.wrapping_mul(4u64));
			let t167: [usize; 16] = core::array::from_fn(|j| t143[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
			let t168: R<1>;
			let t169 = bits(&t114);
			if t169.count_ones() <= 2 {
				let t170 = core::mem::transmute::<R<2>, [u32; 32]>(t166);
				let mut t171 = [0u32; 16];
				let mut t172 = t169;
				while t172 != 0 {
					let j = t172.trailing_zeros() as usize;
					t172 &= t172 - 1;
					let t173 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t170[16 + j] as u64) << 32 | t170[j] as u64) as u64 as usize as *const u8);
					t171[j] = t173;
				}
				t168 = core::mem::transmute::<[u32; 16], R<1>>(t171);
			} else {
				t168 = i37864869d0862691(l, lid0, t114, t166);
			}
			let t174: R<1> = R([vcltq_u32(x19[0], t168[0])]);
			let t175: R<1> = R([vandq_u32(t114[0], t174[0])]);
			{
				let t176 = x20 + splat64(2u64.wrapping_mul(4u64));
				let t177: [usize; 16] = core::array::from_fn(|j| t143[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
				let t178 = icdbd8537707d5465(l, lid0, t175, t176, x19);
			}
			let t179 = x20 + splat64(3u64.wrapping_mul(4u64));
			let t180: [usize; 16] = core::array::from_fn(|j| t143[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
			let t181: R<1>;
			let t182 = bits(&t114);
			if t182.count_ones() <= 2 {
				let t183 = core::mem::transmute::<R<2>, [u32; 32]>(t179);
				let mut t184 = [0u32; 16];
				let mut t185 = t182;
				while t185 != 0 {
					let j = t185.trailing_zeros() as usize;
					t185 &= t185 - 1;
					let t186 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t183[16 + j] as u64) << 32 | t183[j] as u64) as u64 as usize as *const u8);
					t184[j] = t186;
				}
				t181 = core::mem::transmute::<[u32; 16], R<1>>(t184);
			} else {
				t181 = i37864869d0862691(l, lid0, t114, t179);
			}
			let t187: R<1> = R([vcgtq_u32(x19[0], t181[0])]);
			let t188: R<1> = R([vandq_u32(t114[0], t187[0])]);
			{
				let t189 = x20 + splat64(3u64.wrapping_mul(4u64));
				let t190: [usize; 16] = core::array::from_fn(|j| t143[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
				let t191 = if5155aa0a9a14fc5(l, lid0, t188, t189, x19);
			}
			let t192: R<1> = R([vandq_u32(t114[0], live[0])]);
			let t193 = x13;
			x13 = x13.wrapping_add(1u32);
		}
	}
	let t194 = if3dd915c981a8c52(l, lid0, live, x0);
	let t195: R<1> = R([vshlq_n_u32::<2>(x6[0])]);
	let t196: R<1> = R([vshrq_n_u32::<30>(x6[0])]);
	let t197 = cat_w(t195, t196);
	let t198 = t194 + t197;
	x21 = i0ea53484ad1218db(l, lid0, live, t198, x2);
	let t199: R<1> = R([vceqq_u32(x21[0], t111[0])]);
	let t200: R<1> = R([vcneq_u32(x2[0], t111[0])]);
	let t201: R<1> = R([vandq_u32(t199[0], t200[0])]);
	let mut t202 = Z1;
	let t203: R<1> = R([vandq_u32(live[0], t201[0])]);
	let t204: R<1> = R([vbicq_u32(live[0], t201[0])]);
	{
		let t205 = splat(1i32 as u32);
		t202 = R([vbslq_u32(t203[0], t205[0], t202[0])]);
	}
	{
		t202 = R([vbslq_u32(t204[0], t111[0], t202[0])]);
	}
	let t206: R<1> = R([vcneq_u32(x21[0], t111[0])]);
	let t207: R<1> = R([vaddq_u32(x21[0], x2[0])]);
	let t208: R<1> = R([vceqq_u32(t207[0], t111[0])]);
	let t209: R<1> = R([vandq_u32(t206[0], t208[0])]);
	let mut t210 = Z1;
	let t211: R<1> = R([vandq_u32(live[0], t209[0])]);
	let t212: R<1> = R([vbicq_u32(live[0], t209[0])]);
	{
		let t213 = splat(1i32 as u32);
		t210 = R([vbslq_u32(t211[0], t213[0], t210[0])]);
	}
	{
		t210 = R([vbslq_u32(t212[0], t111[0], t210[0])]);
	}
	x22 = R([vsubq_u32(t202[0], t210[0])]);
	let t214: R<1> = R([vcneq_u32(x22[0], t111[0])]);
	let t215: R<1> = R([vandq_u32(live[0], t214[0])]);
	{
		let t216 = x0 + splat64(644u64);
		let t217 = i0ea53484ad1218db(l, lid0, t215, t216, x22);
	}
	let t218 = sx64(x2);
	x23 = x3 * t218;
	let t219 = x0 + splat64(636u64);
	let t220: R<1> = R([x23[0]]);
	x24 = i0ea53484ad1218db(l, lid0, live, t219, t220);
	let t221: R<1> = R([x23[0]]);
	let t222: R<1> = R([vaddq_u32(x24[0], t221[0])]);
	let t223: R<1> = R([vcltq_u32(t222[0], x24[0])]);
	let mut t224 = Z1;
	let t225: R<1> = R([vandq_u32(live[0], t223[0])]);
	let t226: R<1> = R([vbicq_u32(live[0], t223[0])]);
	{
		let t227 = splat(1u32);
		t224 = R([vbslq_u32(t225[0], t227[0], t224[0])]);
	}
	{
		let t228 = Z1;
		t224 = R([vbslq_u32(t226[0], t228[0], t224[0])]);
	}
	x25 = t224;
	let t229 = x0 + splat64(640u64);
	let t230 = shr64(x23, 32u64 as u32);
	let t231: R<1> = R([t230[0]]);
	let t232: R<1> = R([vaddq_u32(t231[0], x25[0])]);
	let t233 = i0ea53484ad1218db(l, lid0, live, t229, t232);
}

/// `runs_same`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fa74f03bba4ffd6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3: u32 = 0;
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = 0u32;
	x4 = i6cd760f636978dbc(l, lid0, live, x0);
	let mut t0 = live;
	loop {
		let t1 = splat(x3);
		let t2: R<1> = R([vcltq_u32(t1[0], x4[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t6 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t7 = [0u32; 32];
			let mut t8 = t4;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t5[16 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j], x3);
				let t10: u64 = t9 as u64;
				t7[j] = t10 as u32;
				t7[16 + j] = (t10 >> 32) as u32;
			}
			t3 = core::mem::transmute::<[u32; 32], R<2>>(t7);
		} else {
			let t11 = splat(x3);
			t3 = ida10d64194e4ab8c(l, lid0, t0, x0, x1, t11);
		}
		let t12: R<2>;
		let t13 = bits(&t0);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t15 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t16 = [0u32; 32];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t14[16 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], x3);
				let t19: u64 = t18 as u64;
				t16[j] = t19 as u32;
				t16[16 + j] = (t19 >> 32) as u32;
			}
			t12 = core::mem::transmute::<[u32; 32], R<2>>(t16);
		} else {
			let t20 = splat(x3);
			t12 = ida10d64194e4ab8c(l, lid0, t0, x0, x2, t20);
		}
		let t21 = ne64(t3, t12);
		let t22: R<1> = R([vandq_u32(t0[0], t21[0])]);
		{
			let t23 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t22[0], t23[0], res[0])]);
			live = R([vbicq_u32(live[0], t22[0])]);
		}
		let t24: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t25 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t26[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `delta_net_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fab8bfc2cd8488b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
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
		let t7 = i034dcc8d62770ea2(l, lid0, t0, x1b, x1i, x2, t6);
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
				let t67 = i034dcc8d62770ea2(l, lid0, t46, x1b, x1i, x2, t66);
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

/// `ukl_stc_window`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fb008987893e92e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, mut x2: R<2>, x3: u32) {
	let mut x6: u64 = 0;
	let [mut x5, mut x7] = [Z1; 2];
	let mut x4 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0: R<2> = R([live[0], live[0]]);
	let t1 = x1 & t0;
	let t2 = splat64(x0 as usize as u64) + t1;
	let t3 = splat64(x0 as usize as u64) + x1;
	let t4 = splat(7u32);
	let t5: R<1> = R([vandq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([t5[0]]);
	x4 = t2 - cat_w(t6, Z1);
	let t7 = addrs_w(x4, live);
	let t8 = splat64(x0 as usize as u64) + x1;
	let t9: R<1> = R([vandq_u32(t8[0], t4[0])]);
	let t10 = splat(8u32);
	x5 = R([vmulq_u32(t9[0], t10[0])]);
	x6 = iff8cac079a8055fb(l, lid0, live, x3);
	x2 = x2 & splat64(x6);
	let t11 = ldj_u64(|j| (t7[j] as *const u8) as *const u8);
	let t12: R<1> = R([x5[0]]);
	let t13 = shlv64(splat64(x6), t12);
	let t14 = !t13;
	let t15 = t11 & t14;
	let t16: R<1> = R([x5[0]]);
	let t17 = shlv64(x2, t16);
	let t18 = t15 | t17;
	sta_u64(x4, live, t18);
	let t19 = Z1;
	let t20: R<1> = R([vcneq_u32(x5[0], t19[0])]);
	let t21 = splat(x3);
	let t22: R<1> = R([vaddq_u32(x5[0], t21[0])]);
	let t23 = splat(64u32);
	let t24: R<1> = R([vcgtq_u32(t22[0], t23[0])]);
	let t25: R<1> = R([vandq_u32(t20[0], t24[0])]);
	let t26: R<1> = R([vandq_u32(live[0], t25[0])]);
	{
		x7 = R([vsubq_u32(t23[0], x5[0])]);
		let t27 = x4 + splat64(1u64.wrapping_mul(8u64));
		let t28: [usize; 16] = core::array::from_fn(|j| t7[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		let t29 = ldj_u64(|j| (t28[j] as *const u8) as *const u8);
		let t30: R<1> = R([x7[0]]);
		let t31 = shrv64(splat64(x6), t30);
		let t32 = !t31;
		let t33 = t29 & t32;
		let t34: R<1> = R([x7[0]]);
		let t35 = shrv64(x2, t34);
		let t36 = t33 | t35;
		let t37 = x4 + splat64(1u64.wrapping_mul(8u64));
		let t38: [usize; 16] = core::array::from_fn(|j| t7[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		sta_u64(t37, t26, t36);
	}
}

/// `k0_args`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fb535615a49c792(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 36], x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>, x4: R<1>, x5: R<1>, x6: &mut R<1>) -> R<1> {
	let [mut x7, mut x8, mut x9] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x7 = splat(0i32 as u32);
	x8 = i3607b55ebfd80c30(l, lid0, live, &mut (*x0), x5);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x8[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let mut t3 = Z1;
		let t4 = i316e3fc25067b593(l, lid0, t0, &mut (*x0), x8);
		let t5: R<1> = R([vmvnq_u32(t4[0])]);
		let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
		if any(&t6) {
			t3 = R([vorrq_u32(t3[0], t6[0])]);
		}
		let t7: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t3[0])]);
		if any(&t7) {
			let t8 = sx64(x3);
			let t9 = sx64(x4);
			let t10 = x7;
			x7 = R([vsubq_u32(x7[0], t7[0])]);
			let t11 = sx64(t10);
			let t12 = cat_w(lo(x2), Z1);
			let t13 = cat_w(lo(x8), Z1);
			i62d8f00039284d42(l, lid0, t7, x1b, x1i, 2u32, (*x0)[22], t12, t8, t9, t11, t13);
			let mut t14 = t7;
			loop {
				x9 = if5f2b32aad121069(l, lid0, t14, &mut (*x0), x1b, x1i, x8, &mut (*x6));
				let t15: R<1> = R([vcneq_u32(x9[0], t1[0])]);
				let t16: R<1> = R([vandq_u32(t14[0], t15[0])]);
				{
					res = R([vbslq_u32(t16[0], x9[0], res[0])]);
					live = R([vbicq_u32(live[0], t16[0])]);
				}
				t14 = R([vandq_u32(t14[0], live[0])]);
				if any(&t14) {
					let t17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t14 = R([vandq_u32(t14[0], t17[0])]);
				}
				if !any(&t14) { break; }
			}
		}
		let t18: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t19 = i33a4646e4a5bf9d3(l, lid0, t18, &mut (*x0), x5, x8);
		x8 = R([vbslq_u32(t18[0], t19[0], x8[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t20 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t20[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `runs_index`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fbe4308d7227cd6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) {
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
			let t13 = core::mem::transmute::<R<2>, [u32; 32]>(t10);
			let mut t14 = [0u32; 16];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t13[16 + j] as u64) << 32 | t13[j] as u64) as u64 as usize as *const u8);
				t14[j] = t16;
			}
			t11 = core::mem::transmute::<[u32; 16], R<1>>(t14);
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
			let t26 = i7de927e637aaac8c(l, lid0, t19, t23, t17, t25);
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
				let t41 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let t42 = core::mem::transmute::<R<1>, [u32; 16]>(t38);
				let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t44 = [0u32; 16];
				let mut t45 = t40;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i796fff9e652aac03(l, lid0, splat(u32::MAX), ((t41[16 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, t42[j], t43[j]);
					t44[j] = if t46 { u32::MAX } else { 0 };
				}
				t39 = core::mem::transmute::<[u32; 16], R<1>>(t44);
			} else {
				t39 = i7fa74f03bba4ffd6(l, lid0, t34, x0, t38, x1);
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
			let t62 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t63 = [0u32; 16];
			let mut t64 = t61;
			while t64 != 0 {
				let j = t64.trailing_zeros() as usize;
				t64 &= t64 - 1;
				let t65 = i26a8d1968575724a(l, lid0, splat(u32::MAX), ((t62[16 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8);
				t63[j] = t65;
			}
			t60 = core::mem::transmute::<[u32; 16], R<1>>(t63);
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
					let t77 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
					let t78 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
					let mut t79 = [0u32; 32];
					let mut t80 = t76;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t77[16 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j], x9);
						let t82: u64 = t81 as u64;
						t79[j] = t82 as u32;
						t79[16 + j] = (t82 >> 32) as u32;
					}
					t75 = core::mem::transmute::<[u32; 32], R<2>>(t79);
				} else {
					let t83 = splat(x9);
					t75 = ida10d64194e4ab8c(l, lid0, t73, x0, x1, t83);
				}
				let t84: R<1>;
				let t85 = bits(&t73);
				if t85.count_ones() <= 2 {
					let t86 = core::mem::transmute::<R<2>, [u32; 32]>(t75);
					let t87 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let mut t88 = [0u32; 16];
					let mut t89 = t85;
					while t89 != 0 {
						let j = t89.trailing_zeros() as usize;
						t89 &= t89 - 1;
						let t90 = i87318ad3e22927be(l, lid0, splat(u32::MAX), ((t86[16 + j] as u64) << 32 | t86[j] as u64) as i64, t87[j]);
						t88[j] = t90;
					}
					t84 = core::mem::transmute::<[u32; 16], R<1>>(t88);
				} else {
					t84 = i3e5aa0d5c66006d2(l, lid0, t73, t75, x5);
				}
				let t91: R<1> = R([vshlq_n_u32::<2>(t84[0])]);
				let t92: R<1> = R([vshrq_n_u32::<30>(t84[0])]);
				let t93 = cat_w(t91, t92);
				let t94 = t74 + t93;
				let t95 = splat(1u32);
				let t96: R<1> = R([vaddq_u32(x1[0], t95[0])]);
				x12 = i18748cbb1bc0f8a0(l, lid0, t73, t94, t96);
				let t97: R<2>;
				let t98 = bits(&t73);
				if t98.count_ones() <= 2 {
					let t99 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
					let t100 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let mut t101 = [0u32; 32];
					let mut t102 = t98;
					while t102 != 0 {
						let j = t102.trailing_zeros() as usize;
						t102 &= t102 - 1;
						let t103 = i76770aa9d4fe605b(l, lid0, splat(u32::MAX), (t99[16 + j] as u64) << 32 | t99[j] as u64, t100[j]);
						let t104: u64 = t103;
						t101[j] = t104 as u32;
						t101[16 + j] = (t104 >> 32) as u32;
					}
					t97 = core::mem::transmute::<[u32; 32], R<2>>(t101);
				} else {
					t97 = ib078bf246a262a09(l, lid0, t73, x11, x5);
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
	let t112: R<1> = R([vandq_u32(t111[0], live[0])]);
	if any(&t112) {
		x13 = 0u32;
		x14 = i6cd760f636978dbc(l, lid0, live, x0);
		loop {
			let t113 = splat(x13);
			let t114: R<1> = R([vcltq_u32(t113[0], x14[0])]);
			let t115: R<1> = R([vandq_u32(t114[0], live[0])]);
			if !any(&t115) { break; }
			let t116 = splat(x13);
			x15 = ida10d64194e4ab8c(l, lid0, live, x0, x1, t116);
			let t117 = x0 + splat64(376u32.wrapping_add(x13) as u64);
			let t118 = lda_u8(t117, live);
			let t119 = splat(1u32);
			x16 = R([vceqq_u32(t118[0], t119[0])]);
			x17 = x15 ^ splat64(9223372036854775808u64);
			let mut t120 = Z1;
			let t121: R<1> = R([vandq_u32(live[0], x16[0])]);
			let t122: R<1> = R([vbicq_u32(live[0], x16[0])]);
			{
				let t123: R<1> = R([x17[0]]);
				t120 = R([vbslq_u32(t121[0], t123[0], t120[0])]);
			}
			{
				let t124: R<1> = R([x15[0]]);
				let t125 = splat(2147483648u32);
				let t126: R<1> = R([veorq_u32(t124[0], t125[0])]);
				t120 = R([vbslq_u32(t122[0], t126[0], t120[0])]);
			}
			x18 = t120;
			let mut t127 = Z1;
			let t128: R<1> = R([vandq_u32(live[0], x16[0])]);
			let t129: R<1> = R([vbicq_u32(live[0], x16[0])]);
			{
				let t130 = shr64(x17, 32u64 as u32);
				let t131: R<1> = R([t130[0]]);
				t127 = R([vbslq_u32(t128[0], t131[0], t127[0])]);
			}
			{
				let t132 = Z1;
				t127 = R([vbslq_u32(t129[0], t132[0], t127[0])]);
			}
			x19 = t127;
			let t133 = x0 + splat64(776u64);
			x20 = t133 + splat64(16u32.wrapping_mul(x13) as u64);
			let t134 = addrs_w(x20, live);
			let t135 = i37864869d0862691(l, lid0, live, x20);
			let t136: R<1> = R([vcltq_u32(x18[0], t135[0])]);
			let t137: R<1> = R([vandq_u32(live[0], t136[0])]);
			{
				let t138 = icdbd8537707d5465(l, lid0, t137, x20, x18);
			}
			let t139 = x20 + splat64(1u64.wrapping_mul(4u64));
			let t140: [usize; 16] = core::array::from_fn(|j| t134[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
			let t141 = i37864869d0862691(l, lid0, live, t139);
			let t142: R<1> = R([vcgtq_u32(x18[0], t141[0])]);
			let t143: R<1> = R([vandq_u32(live[0], t142[0])]);
			{
				let t144 = x20 + splat64(1u64.wrapping_mul(4u64));
				let t145: [usize; 16] = core::array::from_fn(|j| t134[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
				let t146 = if5155aa0a9a14fc5(l, lid0, t143, t144, x18);
			}
			let t147 = x20 + splat64(2u64.wrapping_mul(4u64));
			let t148: [usize; 16] = core::array::from_fn(|j| t134[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
			let t149 = i37864869d0862691(l, lid0, live, t147);
			let t150: R<1> = R([vcltq_u32(x19[0], t149[0])]);
			let t151: R<1> = R([vandq_u32(live[0], t150[0])]);
			{
				let t152 = x20 + splat64(2u64.wrapping_mul(4u64));
				let t153: [usize; 16] = core::array::from_fn(|j| t134[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
				let t154 = icdbd8537707d5465(l, lid0, t151, t152, x19);
			}
			let t155 = x20 + splat64(3u64.wrapping_mul(4u64));
			let t156: [usize; 16] = core::array::from_fn(|j| t134[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
			let t157 = i37864869d0862691(l, lid0, live, t155);
			let t158: R<1> = R([vcgtq_u32(x19[0], t157[0])]);
			let t159: R<1> = R([vandq_u32(live[0], t158[0])]);
			{
				let t160 = x20 + splat64(3u64.wrapping_mul(4u64));
				let t161: [usize; 16] = core::array::from_fn(|j| t134[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
				let t162 = if5155aa0a9a14fc5(l, lid0, t159, t160, x19);
			}
			let t163 = x13;
			x13 = x13.wrapping_add(1u32);
		}
	}
	let t164 = if3dd915c981a8c52(l, lid0, live, x0);
	let t165: R<1> = R([vshlq_n_u32::<2>(x6[0])]);
	let t166: R<1> = R([vshrq_n_u32::<30>(x6[0])]);
	let t167 = cat_w(t165, t166);
	let t168 = t164 + t167;
	x21 = i0ea53484ad1218db(l, lid0, live, t168, x2);
	let t169: R<1> = R([vceqq_u32(x21[0], t110[0])]);
	let t170: R<1> = R([vcneq_u32(x2[0], t110[0])]);
	let t171: R<1> = R([vandq_u32(t169[0], t170[0])]);
	let mut t172 = Z1;
	let t173: R<1> = R([vandq_u32(live[0], t171[0])]);
	let t174: R<1> = R([vbicq_u32(live[0], t171[0])]);
	{
		let t175 = splat(1i32 as u32);
		t172 = R([vbslq_u32(t173[0], t175[0], t172[0])]);
	}
	{
		t172 = R([vbslq_u32(t174[0], t110[0], t172[0])]);
	}
	let t176: R<1> = R([vcneq_u32(x21[0], t110[0])]);
	let t177: R<1> = R([vaddq_u32(x21[0], x2[0])]);
	let t178: R<1> = R([vceqq_u32(t177[0], t110[0])]);
	let t179: R<1> = R([vandq_u32(t176[0], t178[0])]);
	let mut t180 = Z1;
	let t181: R<1> = R([vandq_u32(live[0], t179[0])]);
	let t182: R<1> = R([vbicq_u32(live[0], t179[0])]);
	{
		let t183 = splat(1i32 as u32);
		t180 = R([vbslq_u32(t181[0], t183[0], t180[0])]);
	}
	{
		t180 = R([vbslq_u32(t182[0], t110[0], t180[0])]);
	}
	x22 = R([vsubq_u32(t172[0], t180[0])]);
	let t184: R<1> = R([vcneq_u32(x22[0], t110[0])]);
	let t185: R<1> = R([vandq_u32(live[0], t184[0])]);
	{
		let t186 = x0 + splat64(644u64);
		let t187 = i0ea53484ad1218db(l, lid0, t185, t186, x22);
	}
	let t188 = sx64(x2);
	x23 = x3 * t188;
	let t189 = x0 + splat64(636u64);
	let t190: R<1> = R([x23[0]]);
	x24 = i0ea53484ad1218db(l, lid0, live, t189, t190);
	let t191: R<1> = R([x23[0]]);
	let t192: R<1> = R([vaddq_u32(x24[0], t191[0])]);
	let t193: R<1> = R([vcltq_u32(t192[0], x24[0])]);
	let mut t194 = Z1;
	let t195: R<1> = R([vandq_u32(live[0], t193[0])]);
	let t196: R<1> = R([vbicq_u32(live[0], t193[0])]);
	{
		let t197 = splat(1u32);
		t194 = R([vbslq_u32(t195[0], t197[0], t194[0])]);
	}
	{
		let t198 = Z1;
		t194 = R([vbslq_u32(t196[0], t198[0], t194[0])]);
	}
	x25 = t194;
	let t199 = x0 + splat64(640u64);
	let t200 = shr64(x23, 32u64 as u32);
	let t201: R<1> = R([t200[0]]);
	let t202: R<1> = R([vaddq_u32(t201[0], x25[0])]);
	let t203 = i0ea53484ad1218db(l, lid0, live, t199, t202);
}

/// `phase_ixmarks`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fe3bd855e3da2f9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<1>, x4: u32) {
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x11, mut x12, mut x13] = [Z1; 8];
	let mut x9 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t1, 312);
	let t3 = iota(x4);
	let mut t4x = [0u32; 16];
	let mut t4y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(16 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(16 * r), t2[r]); }
	for j in 0..16 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t4x.as_ptr().add(0))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t5, 312);
	let mut t7x = [0u32; 16];
	let mut t7y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t7x.as_mut_ptr().add(16 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(16 * r), t6[r]); }
	for j in 0..16 { t7x[j] = (t7x[j] as u32).checked_rem(t7y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t7x.as_ptr().add(0))]);
	let t8 = ix_on(live, t0);
	let t9 = ld_u32(x2b as *const u8, t8, 312);
	let t10: R<1> = R([vcgeq_u32(x5[0], t9[0])]);
	let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
	{
		live = R([vbicq_u32(live[0], t11[0])]);
	}
	if any(&live) {
		x7 = i8f44aee08e46e8f5(l, lid0, live, x0, x2b, x2i, x5);
		let t12 = i72ab192a562ec65d(l, lid0, live, x0, x2b, x2i, x5);
		let t13: R<1> = R([vandq_u32(live[0], t12[0])]);
		{
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		if any(&live) {
			let t14 = iota(x1i);
			let t15 = ix_on(live, t14);
			let t16 = ld_u64(x1b as *const u8, t15, 104);
			let t17: R<1> = R([vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t18: R<1> = R([vaddq_u32(x3[0], t17[0])]);
			let t19: R<1> = R([t18[0]]);
			let t20 = t16 + cat_w(t19, Z1);
			x8 = lda_u32(t20, live);
			let t21 = ix_on(live, t14);
			let t22 = ld_u64(x1b as *const u8, t21, 104);
			let t23 = ix_on(live, t14);
			let t24 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t23, 104);
			let t25 = splat(8u32);
			let t26: R<1> = R([vmulq_u32(t25[0], x8[0])]);
			let t27: R<1> = R([vaddq_u32(t24[0], t26[0])]);
			let t28: R<1> = R([t27[0]]);
			let t29 = t22 + cat_w(t28, Z1);
			x9 = lda_u64(t29, live);
			let t30 = splat(32u32);
			let t31: R<1> = R([vaddq_u32(x7[0], t30[0])]);
			let t32 = splat64(x0 as usize as u64);
			let t33 = i9b1c3f4b861184ea(l, lid0, live, t32, t31, 4u32);
			let t34: R<1> = R([x9[0]]);
			let t35 = ix_on(live, t0);
			let t36 = ld_u32(x2b.wrapping_add(228u64 as usize) as *const u8, t35, 312);
			let t37 = splat(1u32);
			let t38: R<1> = R([vsubq_u32(t36[0], t37[0])]);
			let t39: R<1> = R([vandq_u32(t34[0], t38[0])]);
			let t40 = splat(4u32);
			let t41: R<1> = R([vmulq_u32(t40[0], t39[0])]);
			let t42: R<1> = R([vaddq_u32(t33[0], t41[0])]);
			let t43 = ix_on(live, t42);
			x10 = ld_u32(x0 as *const u8, t43, 1);
			let t44 = shr64(x9, 32u64 as u32);
			let t45: R<1> = R([t44[0]]);
			let t46 = splat(!1u32);
			x11 = R([vandq_u32(t45[0], t46[0])]);
			x12 = x6;
			let mut t47 = live;
			let mut t48 = Z1;
			loop {
				let t49: R<1> = R([vcgtq_u32(x12[0], x10[0])]);
				let t50: R<1> = R([vaddq_u32(x12[0], t25[0])]);
				let t51: R<1> = R([vcgtq_u32(t50[0], x6[0])]);
				let t52: R<1> = R([vandq_u32(t49[0], t51[0])]);
				t47 = R([vandq_u32(vbicq_u32(t47[0], t48[0]), t52[0])]);
				if !any(&t47) { break; }
				let mut t53 = Z1;
				let t54 = ix_on(t47, t14);
				let t55 = ld_u64(x1b as *const u8, t54, 104);
				let t56 = ix_on(t47, t0);
				let t57 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t56, 312);
				let t58: R<1> = R([vmulq_u32(x5[0], t57[0])]);
				let t59: R<1> = R([vaddq_u32(t58[0], x12[0])]);
				let t60: R<1> = R([vsubq_u32(t59[0], t37[0])]);
				let t61: R<1> = R([vmulq_u32(t40[0], t60[0])]);
				let t62: R<1> = R([vaddq_u32(x3[0], t61[0])]);
				let t63: R<1> = R([t62[0]]);
				let t64 = t55 + cat_w(t63, Z1);
				x13 = lda_u32(t64, t47);
				let t65 = ix_on(t47, t14);
				let t66 = ld_u64(x1b as *const u8, t65, 104);
				let t67 = ix_on(t47, t14);
				let t68 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t67, 104);
				let t69: R<1> = R([vmulq_u32(t25[0], x13[0])]);
				let t70: R<1> = R([vaddq_u32(t68[0], t69[0])]);
				let t71: R<1> = R([t70[0]]);
				let t72 = t66 + cat_w(t71, Z1);
				let t73 = lda_u64(t72, t47);
				let t74 = shr64(t73, 32u64 as u32);
				let t75: R<1> = R([t74[0]]);
				let t76 = splat(!1u32);
				let t77: R<1> = R([vandq_u32(t75[0], t76[0])]);
				let t78: R<1> = R([vcneq_u32(t77[0], x11[0])]);
				let t79: R<1> = R([vandq_u32(t47[0], t78[0])]);
				if any(&t79) {
					t53 = R([vorrq_u32(t53[0], t79[0])]);
				}
				let t80: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t47[0], live[0]), t48[0]), t53[0])]);
				if any(&t80) {
					let t81 = ix_on(t80, t0);
					let t82 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t81, 312);
					let mut t83x = [0u32; 16];
					let mut t83y = [0u32; 16];
					for r in 0..1 { vst1q_u32(t83x.as_mut_ptr().add(16 * r), x13[r]); vst1q_u32(t83y.as_mut_ptr().add(16 * r), t82[r]); }
					for j in 0..16 { t83x[j] = (t83x[j] as u32).checked_rem(t83y[j] as u32).unwrap_or(0) as u32; }
					let t84: R<1> = R([vld1q_u32(t83x.as_ptr().add(0))]);
					let t85 = ix_on(t80, t0);
					let t86 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t85, 312);
					let mut t87x = [0u32; 16];
					let mut t87y = [0u32; 16];
					for r in 0..1 { vst1q_u32(t87x.as_mut_ptr().add(16 * r), x8[r]); vst1q_u32(t87y.as_mut_ptr().add(16 * r), t86[r]); }
					for j in 0..16 { t87x[j] = (t87x[j] as u32).checked_rem(t87y[j] as u32).unwrap_or(0) as u32; }
					let t88: R<1> = R([vld1q_u32(t87x.as_ptr().add(0))]);
					let t89: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(312))]);
					let t90: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(312))]);
					let t91 = cat_w(lo(t89), lo(t90));
					let t92 = splat64(x2b.wrapping_add(56u64 as usize) as usize as u64) + t91;
					let t93 = cat_w(lo(t92), hi(t92));
					let t94: R<1> = R([vshlq_n_u32::<5>(x5[0])]);
					let t95: R<1> = R([vshrq_n_u32::<27>(x5[0])]);
					let t96 = cat_w(t94, t95);
					let t97 = t93 + t96;
					let t98: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(312))]);
					let t99: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(312))]);
					let t100 = cat_w(lo(t98), lo(t99));
					let t101 = splat64(x2b.wrapping_add(16u64 as usize) as usize as u64) + t100;
					let t102 = cat_w(lo(t101), hi(t101));
					let t103: R<1> = R([vshlq_n_u32::<2>(x5[0])]);
					let t104: R<1> = R([vshrq_n_u32::<30>(x5[0])]);
					let t105 = cat_w(t103, t104);
					let t106 = t102 + t105;
					let t107 = lda_u32(t106, t80);
					let t108 = ib2f43dd3e5992712(l, lid0, t80, x2b.wrapping_add(232u64 as usize), x2i, t84, t88, t97, t107);
					let t109: R<1> = R([vandq_u32(t80[0], t108[0])]);
					if any(&t109) {
						let t110 = splat(48u32);
						let t111: R<1> = R([vaddq_u32(x7[0], t110[0])]);
						let t112: R<1>;
						let t113 = bits(&t109);
						if t113.count_ones() <= 2 {
							let t114 = core::mem::transmute::<R<1>, [u32; 16]>(t111);
							let mut t115 = [0u32; 16];
							let mut t116 = t113;
							while t116 != 0 {
								let j = t116.trailing_zeros() as usize;
								t116 &= t116 - 1;
								let t117 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, t114[j], 4u32);
								t115[j] = t117;
							}
							t112 = core::mem::transmute::<[u32; 16], R<1>>(t115);
						} else {
							let t118 = splat64(x0 as usize as u64);
							t112 = i9b1c3f4b861184ea(l, lid0, t109, t118, t111, 4u32);
						}
						let t119: R<1> = R([vmulq_u32(t40[0], x6[0])]);
						let t120: R<1> = R([vaddq_u32(t112[0], t119[0])]);
						let t121 = ix_on(t109, t120);
						let t122 = ld_u32(x0 as *const u8, t121, 1);
						let t123: R<1> = R([vorrq_u32(t122[0], t37[0])]);
						let t124 = words1(t120);
						stj_u32(t109, t123, |j| (x0 as *mut u8).add(t124[j] as usize * 1));
					}
					t48 = R([vorrq_u32(t48[0], t80[0])]);
				}
				let t125: R<1> = R([vbicq_u32(vandq_u32(t47[0], live[0]), t48[0])]);
				let t126 = x12;
				x12 = R([vaddq_u32(x12[0], t125[0])]);
			}
		}
	}
}

/// `consolidate_encwords_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ffd64b22ebf86fd(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i2dedd807cbd4514d(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i2dedd807cbd4514d(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ic_bits`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i800022d4b7c7e079(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4] = [Z1; 2];
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = shr64(x1, 6u64 as u32);
	x3 = R([t0[0]]);
	let t1 = splat(63u32);
	x4 = R([vandq_u32(x1[0], t1[0])]);
	let t2 = splat(8u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = x0 + cat_w(t4, Z1);
	x5 = lda_u64(t5, live);
	let t6: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t7: R<1> = R([vaddq_u32(t6[0], t2[0])]);
	let t8: R<1> = R([t7[0]]);
	let t9 = x0 + cat_w(t8, Z1);
	x6 = lda_u64(t9, live);
	let t10: R<1> = R([x4[0]]);
	let t11 = shrv64(x5, t10);
	let t12 = shl64(x6, 1u64 as u32);
	let t13: R<1> = R([vsubq_u32(t1[0], x4[0])]);
	let t14: R<1> = R([t13[0]]);
	let t15 = shlv64(t12, t14);
	let t16 = t11 | t15;
	res = t16 & x2;
	return res;
}

/// `xt_full`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i801c678f97a6cd5d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<1>, x5b: *const u8, x5i: u32, x6: R<1>, x7: R<1>, x8: R<1>, x9: R<1>, x10: R<1>, x11: R<1>) -> [[u8; 120]; 16] {
	let mut x12 = [[0u8; 120]; 16];
	let mut live = k;
	let mut res: [[u8; 120]; 16] = [[0u8; 120]; 16];
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1 = words1(t0);
	stj_u64(live, x0, |j| ((x12.as_mut_ptr() as *const u8) as *mut u8).add(t1[j] as usize * 120));
	let t2 = words1(t0);
	stj_u64(live, x1, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t2[j] as usize * 120));
	let t3 = words1(t0);
	stj_u64(live, x2, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t3[j] as usize * 120));
	let t4 = words1(t0);
	stj_u64(live, x3, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t4[j] as usize * 120));
	let t5 = words1(t0);
	stj_u32(live, x4, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t5[j] as usize * 120));
	let t6 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t6[j] != 0 { core::ptr::copy((x5b as *const u8).wrapping_add((x5i.wrapping_add(j as u32) as usize).wrapping_mul(120)), ((x12.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120)) as *mut u8, 56); } }
	let t7 = words1(t0);
	stj_u32(live, x6, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t7[j] as usize * 120));
	let t8 = words1(t0);
	stj_u32(live, x7, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *mut u8).add(t8[j] as usize * 120));
	let t9 = words1(t0);
	stj_u32(live, x8, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t9[j] as usize * 120));
	let t10 = words1(t0);
	stj_u32(live, x9, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(108u64 as usize) as *mut u8).add(t10[j] as usize * 120));
	let t11 = words1(t0);
	stj_u32(live, x10, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t11[j] as usize * 120));
	let t12 = words1(t0);
	stj_u32(live, x11, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(116u64 as usize) as *mut u8).add(t12[j] as usize * 120));
	for j in 0..16 { { res[j] = (((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120)) as *const [u8; 120]).read_unaligned(); } }
	return res;
}

/// `rel_start`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i802454d4e888592b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	res = lda_u32(t0, live);
	return res;
}

/// `atom_hash`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i802901969627e010(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let [mut x1, mut x2] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x3 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 32);
	let t3 = Z1;
	x6 = t3;
	let mut t4 = live;
	loop {
		let t5 = ic32972c4114a8f9b(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
		x5 = t5;
		let t6: R<1> = R([vcneq_u32(t5[0], t3[0])]);
		let t7 = splat(4294967295u32);
		let t8: R<1> = R([vcneq_u32(x5[0], t7[0])]);
		let t9: R<1> = R([vandq_u32(t6[0], t8[0])]);
		t4 = R([vandq_u32(t4[0], t9[0])]);
		if !any(&t4) { break; }
		x7 = 0u32;
		let mut t10 = t4;
		loop {
			let t11 = splat(x7);
			let t12: R<1> = R([vcltq_u32(t11[0], x5[0])]);
			t10 = R([vandq_u32(t10[0], t12[0])]);
			if !any(&t10) { break; }
			let t13: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))]);
			let t14 = splat(255u32);
			let t15: R<1> = R([vandq_u32(t13[0], t14[0])]);
			let t16: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
			let t17 = splat(8u32);
			let t18: R<1> = R([vmulq_u32(t17[0], t16[0])]);
			let t19: R<1> = R([t15[0]]);
			let t20: R<1> = R([t18[0]]);
			let t21 = shlv64(cat_w(t19, Z1), t20);
			let t22 = x2 | t21;
			x2 = R(core::array::from_fn(|r| vbslq_u32(t10[0], t22[r], x2[r])));
			let t23: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
			let t24 = splat(7u32);
			let t25: R<1> = R([vceqq_u32(t23[0], t24[0])]);
			let t26: R<1> = R([vandq_u32(t10[0], t25[0])]);
			{
				let t27: R<2>;
				let t28 = bits(&t26);
				if t28.count_ones() <= 2 {
					let t29 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
					let t30 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
					let mut t31 = [0u32; 32];
					let mut t32 = t28;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = ife2bf14dc6f25c97(l, lid0, splat(u32::MAX), (t29[16 + j] as u64) << 32 | t29[j] as u64, (t30[16 + j] as u64) << 32 | t30[j] as u64);
						let t34: u64 = t33;
						t31[j] = t34 as u32;
						t31[16 + j] = (t34 >> 32) as u32;
					}
					t27 = core::mem::transmute::<[u32; 32], R<2>>(t31);
				} else {
					t27 = i611fd4470fc4c518(l, lid0, t26, x1, x2);
				}
				x1 = R(core::array::from_fn(|r| vbslq_u32(t26[0], t27[r], x1[r])));
				x2 = R(core::array::from_fn(|r| vbslq_u32(t26[0], t0[r], x2[r])));
			}
			let t35: R<1> = R([vandq_u32(t10[0], live[0])]);
			let t36 = x7;
			x7 = x7.wrapping_add(1u32);
			let t37 = x6;
			x6 = R([vsubq_u32(x6[0], t35[0])]);
		}
	}
	let t38: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
	let t39: R<1> = R([vcneq_u32(t38[0], t3[0])]);
	let t40: R<1> = R([vandq_u32(live[0], t39[0])]);
	{
		let t41: R<2>;
		let t42 = bits(&t40);
		if t42.count_ones() <= 2 {
			let t43 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t44 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let mut t45 = [0u32; 32];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = ife2bf14dc6f25c97(l, lid0, splat(u32::MAX), (t43[16 + j] as u64) << 32 | t43[j] as u64, (t44[16 + j] as u64) << 32 | t44[j] as u64);
				let t48: u64 = t47;
				t45[j] = t48 as u32;
				t45[16 + j] = (t48 >> 32) as u32;
			}
			t41 = core::mem::transmute::<[u32; 32], R<2>>(t45);
		} else {
			t41 = i611fd4470fc4c518(l, lid0, t40, x1, x2);
		}
		x1 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t41[r], x1[r])));
	}
	let t49 = cat_w(lo(x6), Z1);
	res = i611fd4470fc4c518(l, lid0, live, x1, t49);
	return res;
}

/// `wv_cell`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80422062e351790f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: i64, x3: u32, x4: u32, x5: u32) -> R<2> {
	let [mut x6, mut x7] = [Z1; 2];
	let mut x8 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((x5) == (0u32)) {
		res = splat64(x2 as u64);
		return res;
	}
	if ((x3) == (6u32)) {
		let t0: u32;
		if ((x5) == (1u32)) {
			t0 = 320u32;
		} else {
			t0 = 324u32;
		}
		res = splat64((((x1.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned() as i64) as u64);
		return res;
	}
	let mut t1: bool = x3 <= 1u32;
	if t1 {
		t1 = x5 == 2u32;
	}
	if t1 {
		let t2 = ib2b48bcbbde461c1(l, lid0, live, x1, x4);
		let t3 = splat(4u32);
		let t4: R<1> = R([vmulq_u32(t3[0], t2[0])]);
		let t5 = splat(608u32);
		let t6: R<1> = R([vaddq_u32(t5[0], t4[0])]);
		let t7 = ix_on(live, t6);
		let t8 = ld_u32(x0 as *const u8, t7, 1);
		res = cat_w(lo(t8), Z1);
		return res;
	}
	let mut t9: bool = x3 == 0u32;
	if t9 {
		t9 = x5 == 3u32;
	}
	if t9 {
		let t10 = i5e202994b1a6b4eb(l, lid0, live, (x1.wrapping_add(8usize) as *const *const u8).read_unaligned(), x1.wrapping_add(40usize), x4);
		res = cat_w(lo(t10), Z1);
		return res;
	}
	let mut t11: bool = x3 == 0u32;
	if t11 {
		t11 = x5 == 4u32;
	}
	if t11 {
		let t12 = i7ac1909f15436403(l, lid0, live, (x1.wrapping_add(8usize) as *const *const u8).read_unaligned(), x1.wrapping_add(40usize), x4);
		res = cat_w(lo(t12), Z1);
		return res;
	}
	let mut t13: bool = x3 == 2u32;
	if !t13 {
		t13 = x3 == 3u32;
	}
	let mut t14: bool = t13;
	if t14 {
		t14 = x5 == 1u32;
	}
	if t14 {
		x6 = i2d2a447adb8deb8b(l, lid0, live, x1, x4);
		let t15 = splat(4294967295u32);
		let t16: R<1> = R([vceqq_u32(x6[0], t15[0])]);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], t16[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], t16[0])]);
		{
			let t20 = splat64(((-1i32) as i64) as u64);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t20[r], t17[r])));
		}
		{
			let t21 = cat_w(lo(x6), Z1);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t19[0], t21[r], t17[r])));
		}
		res = t17;
		return res;
	}
	let mut t22: bool = x3 == 2u32;
	if t22 {
		t22 = x5 == 2u32;
	}
	if t22 {
		let t23 = i189c520515c550b7(l, lid0, live, x1, x4);
		let t24 = splat(111u32);
		let t25: R<1> = R([vaddq_u32(t24[0], t23[0])]);
		let t26 = splat(4u32);
		let t27: R<1> = R([vmulq_u32(t26[0], t25[0])]);
		let t28 = splat(608u32);
		let t29: R<1> = R([vaddq_u32(t28[0], t27[0])]);
		let t30 = ix_on(live, t29);
		let t31 = ld_u32(x0 as *const u8, t30, 1);
		res = cat_w(lo(t31), Z1);
		return res;
	}
	let mut t32: bool = x3 == 3u32;
	if t32 {
		t32 = x5 == 3u32;
	}
	if t32 {
		x7 = i2d2a447adb8deb8b(l, lid0, live, x1, x4);
		let t33 = splat(4294967295u32);
		let t34: R<1> = R([vceqq_u32(x7[0], t33[0])]);
		let mut t35 = Z2;
		let t36: R<1> = R([vandq_u32(live[0], t34[0])]);
		let t37: R<1> = R([vbicq_u32(live[0], t34[0])]);
		{
			let t38 = splat64(((-1i32) as i64) as u64);
			t35 = R(core::array::from_fn(|r| vbslq_u32(t36[0], t38[r], t35[r])));
		}
		if any(&t37) {
			let t39: R<2>;
			let t40 = bits(&t37);
			if t40.count_ones() <= 2 {
				let t41 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t42 = [0u32; 32];
				let mut t43 = t40;
				while t43 != 0 {
					let j = t43.trailing_zeros() as usize;
					t43 &= t43 - 1;
					let t44 = i2427d80b1d72f8b1(l, lid0, splat(u32::MAX), x1, t41[j], x4);
					t42[j] = vgetq_lane_u32::<0>(t44[0]);
					t42[16 + j] = vgetq_lane_u32::<0>(t44[1]);
				}
				t39 = core::mem::transmute::<[u32; 32], R<2>>(t42);
			} else {
				let t45 = splat64(x1 as usize as u64);
				let t46 = splat(x4);
				t39 = ia46e7fd041c8b358(l, lid0, t37, t45, x7, t46);
			}
			t35 = R(core::array::from_fn(|r| vbslq_u32(t37[0], t39[r], t35[r])));
		}
		res = t35;
		return res;
	}
	let mut t47: bool = x3 == 4u32;
	if t47 {
		t47 = x5 == 2u32;
	}
	if t47 {
		let t48 = i1cba9b614f67d330(l, lid0, live, x1, x4);
		res = splat64((t48 as i64) as u64);
		return res;
	}
	let mut t49: bool = x3 == 5u32;
	if t49 {
		t49 = x5 == 2u32;
	}
	if t49 {
		x8 = splat64(0i64 as u64);
		let t50 = splat64(x1 as usize as u64);
		let t51 = splat(x4);
		let t52 = ic49c27649fa5046c(l, lid0, live, t50, t51, &mut x8);
		let t53: R<1> = R([vandq_u32(live[0], t52[0])]);
		{
			res = R(core::array::from_fn(|r| vbslq_u32(t53[0], x8[r], res[r])));
			live = R([vbicq_u32(live[0], t53[0])]);
		}
		if any(&live) {
			let t54: R<1>;
			let t55 = bits(&live);
			if t55.count_ones() <= 2 {
				let mut t56 = [0u32; 16];
				let mut t57 = t55;
				while t57 != 0 {
					let j = t57.trailing_zeros() as usize;
					t57 &= t57 - 1;
					let t58 = i32bf6400d51ced76(l, lid0, splat(u32::MAX), x1, x4);
					t56[j] = t58;
				}
				t54 = core::mem::transmute::<[u32; 16], R<1>>(t56);
			} else {
				let t59 = i32bf6400d51ced76(l, lid0, live, x1, x4);
				t54 = splat(t59);
			}
			let t60 = cat_w(lo(t54), Z1);
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t60[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	if any(&live) {
		let t61 = splat64((x4 as i64) as u64);
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t61[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wn_vbytes`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i805cc8f6f1776887(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 8u32.wrapping_add(8u32.wrapping_mul(x0.wrapping_add(1u32))).wrapping_add(8u32);
	return res;
}

/// `probe_of_cols`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80785ae2f92c38d7(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>, x3: R<1>, x4: R<2>, x5: R<1>) -> [[u8; 208]; 16] {
	let mut x6 = [[0u8; 208]; 16];
	let mut live = k;
	let mut res: [[u8; 208]; 16] = [[0u8; 208]; 16];
	if !any(&live) { return res; }
	let t0 = i7c8a71a5198880cf(l, lid0, live, x0, x1);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t1[j] != 0 { core::ptr::copy(t0.as_ptr(), ((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	let t2 = iota(0u32);
	let t3 = words1(t2);
	stj_u32(live, x5, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t3[j] as usize * 208));
	let t4 = words1(t2);
	stj_u64(live, x2, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t4[j] as usize * 208));
	let t5 = words1(t2);
	stj_u32(live, x3, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(128u64 as usize) as *mut u8).add(t5[j] as usize * 208));
	let t6 = words1(t2);
	stj_u64(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t6[j] as usize * 208));
	let t7 = words1(t2);
	stj_u64(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(120u64 as usize) as *mut u8).add(t7[j] as usize * 208));
	for j in 0..16 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *const [u8; 208]).read_unaligned(); } }
	return res;
}

/// `layer_kills_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80798cef8da89bec(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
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
		let t9 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t8, 80);
		let t10: R<1>;
		let t11 = bits(&t6);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(t9);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i33913ec16f0e851f(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8);
				t13[j] = t15;
			}
			t10 = core::mem::transmute::<[u32; 16], R<1>>(t13);
		} else {
			t10 = i4ea0ba58beddf592(l, lid0, t6, t9);
		}
		let t16 = ix_on(t6, t0);
		let t17 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t16, 80);
		let t18: R<1>;
		let t19 = bits(&t6);
		if t19.count_ones() <= 2 {
			let t20 = core::mem::transmute::<R<2>, [u32; 32]>(t17);
			let mut t21 = [0u32; 16];
			let mut t22 = t19;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t20[16 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8);
				t21[j] = t23;
			}
			t18 = core::mem::transmute::<[u32; 16], R<1>>(t21);
		} else {
			t18 = i802454d4e888592b(l, lid0, t6, t17);
		}
		let t24: R<1> = R([vsubq_u32(t10[0], t18[0])]);
		t4 = R([vbslq_u32(t6[0], t24[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `probe_none`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i808dbb2f1da53745(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> [[u8; 208]; 16] {
	let mut x2 = [[0u8; 208]; 16];
	let mut live = k;
	let mut res: [[u8; 208]; 16] = [[0u8; 208]; 16];
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1 = words1(t0);
	stj_u64(live, x0, |j| ((x2.as_mut_ptr() as *const u8) as *mut u8).add(t1[j] as usize * 208));
	let t2 = words1(t0);
	stj_u32(live, x1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(140u64 as usize) as *mut u8).add(t2[j] as usize * 208));
	let t3 = splat(4294967295u32);
	let t4 = words1(t0);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(144u64 as usize) as *mut u8).add(t4[j] as usize * 208));
	let t5 = words1(t0);
	stj_u32(live, x1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(148u64 as usize) as *mut u8).add(t5[j] as usize * 208));
	let t6 = Z1;
	let t7 = words1(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t7[j] as usize * 208));
	let t8 = splat(2u32);
	let t9 = words1(t0);
	stj_u32(live, t8, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(152u64 as usize) as *mut u8).add(t9[j] as usize * 208));
	let t10 = words1(t0);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(156u64 as usize) as *mut u8).add(t10[j] as usize * 208));
	let t11 = words1(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(160u64 as usize) as *mut u8).add(t11[j] as usize * 208));
	let t12 = words1(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(164u64 as usize) as *mut u8).add(t12[j] as usize * 208));
	let t13 = words1(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(168u64 as usize) as *mut u8).add(t13[j] as usize * 208));
	let t14 = words1(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(172u64 as usize) as *mut u8).add(t14[j] as usize * 208));
	let t15 = splat64(0u64);
	let t16 = words1(t0);
	stj_u64(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(176u64 as usize) as *mut u8).add(t16[j] as usize * 208));
	let t17 = words1(t0);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *mut u8).add(t17[j] as usize * 208));
	let t18 = splat64(0i64 as u64);
	let t19 = words1(t0);
	stj_u64(live, t18, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(192u64 as usize) as *mut u8).add(t19[j] as usize * 208));
	let t20 = words1(t0);
	stj_u64(live, t18, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(200u64 as usize) as *mut u8).add(t20[j] as usize * 208));
	let t21 = words1(t0);
	stj_u64(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t21[j] as usize * 208));
	let t22 = words1(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(128u64 as usize) as *mut u8).add(t22[j] as usize * 208));
	let t23 = words1(t0);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(132u64 as usize) as *mut u8).add(t23[j] as usize * 208));
	let t24 = words1(t0);
	stj_u64(live, t18, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t24[j] as usize * 208));
	let t25 = words1(t0);
	stj_u64(live, t18, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t25[j] as usize * 208));
	let t26 = words1(t0);
	stj_u64(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t26[j] as usize * 208));
	let t27 = words1(t0);
	stj_u64(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(120u64 as usize) as *mut u8).add(t27[j] as usize * 208));
	for j in 0..16 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *const [u8; 208]).read_unaligned(); } }
	return res;
}

/// `i128_bottom`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80c55c8148687ae7(l: &Launch, lid0: u32, k: R<1>) -> [u8; 16] {
	let mut x0_0: u64 = 0;
	let mut x0_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x0_0 = 0u64;
	x0_8 = (-9223372036854775807i64).wrapping_sub(1i64);
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut u64).write_unaligned(x0_0);
	(t0.as_mut_ptr().add(8) as *mut i64).write_unaligned(x0_8);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `cache_hash`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80d297bd6c8e7a1c(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32, x2: &mut [R<1>; 4]) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = 0u32;
	loop {
		if !(x4 < x1) { break; }
		let t0 = (x4 as u64).wrapping_mul(4u64) as usize / 4;
		let t1: R<1> = R([(*x2)[t0][0]]);
		let t2 = shl64(cat_w(t1, Z1), (16u32.wrapping_mul(x4) as u64) as u32);
		x3 = x3 | t2;
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t4: u64 = (x1 as u64).wrapping_shl(40u64 as u32);
	let t5 = splat(t4 as u32);
	let t6 = splat((t4 >> 32) as u32);
	let t7: R<1> = R([veorq_u32(x0[0], t5[0])]);
	let t8 = cat_w(t7, lo(t6));
	x5 = t8 * splat64(11400714819323198485u64);
	let t9 = x3 * splat64(14029467366897019727u64);
	x5 = x5 ^ t9;
	let t10 = shr64(x5, 29u64 as u32);
	x5 = x5 ^ t10;
	let t11 = shr64(x5, 32u64 as u32);
	res = R([t11[0]]);
	return res;
}

/// `member_kills`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80dd6bec75ba22ca(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<1>) -> R<1> {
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
		let t7 = i15d5ebf7e0b2edb3(l, lid0, t5, x0b, x0i, x1b, x1i, x3);
		let t8 = splat(0i32 as u32);
		let t9: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t7[0]), vreinterpretq_s32_u32(t8[0]))]);
		let t10: R<1> = R([vshrq_n_u32::<31>(t9[0])]);
		t4 = R([vbslq_u32(t5[0], t10[0], t4[0])]);
	}
	if any(&t6) {
		let t11 = idbd867a245bca7d3(l, lid0, t6, x0b, x0i, x2, x3);
		let t12: R<1> = R([vshrq_n_u32::<31>(t11[0])]);
		t4 = R([vbslq_u32(t6[0], t12[0], t4[0])]);
	}
	res = R([vtstq_u32(t4[0], t4[0])]);
	return res;
}

/// `parts_put`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80ebbc824f838156(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: i64) {
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add((336u32.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *mut i64).write_unaligned(x2);
}

/// `ukl_popcount64`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i810d938260f55650(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = ((x0 as u64).count_ones() as u64) as u32;
	return res;
}

/// `chains_measure_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i810f9f7fd05ac893(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i22234bd87906f49c(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i22234bd87906f49c(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `cache_is_key`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i811c2976aac694ba(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: *const u8) -> bool {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = (x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned() != x2;
	if !t0 {
		t0 = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() != x3;
	}
	if t0 {
		res = 0i32 != 0;
		return res;
	}
	x5 = 0u32;
	't1: loop {
		if !(x5 < x3) { break; }
		let t2 = iedeb92724043aa38(l, lid0, live, x0, x1, x5);
		if ((t2) != ((x4.wrapping_add((((x5) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())) {
			res = 0i32 != 0;
			return res;
		}
		let t3 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = 1i32 != 0;
	return res;
}

/// `entry_col`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i812924939c0dbe85(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x1) as u64) as usize) as *const u16).read_unaligned() as u32;
	return res;
}

/// `ukl_ld_window`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i814a10425bec4c3e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: u32) -> u64 {
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u64).read_unaligned();
		return res;
	}
	if ((x2) == (4u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u32).read_unaligned() as u64;
		return res;
	}
	if ((x2) == (2u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u16).read_unaligned() as u64;
		return res;
	}
	if ((x2) == (1u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u8).read_unaligned() as u64;
		return res;
	}
	x3 = (x0.wrapping_add(x1 as usize) as usize).wrapping_sub((((((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32) as u64) as u64 as usize as *const u8) as usize) as *const u8;
	x4 = (((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32).wrapping_mul(8u32);
	x5 = (x3 as *const u64).read_unaligned().wrapping_shr((x4 as u64) as u32);
	let mut t0: bool = x4 != 0u32;
	if t0 {
		t0 = x4.wrapping_add(x2.wrapping_mul(8u32)) > 64u32;
	}
	let t1: u64;
	if t0 {
		t1 = x5 | (x3.wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u64).read_unaligned().wrapping_shl((64u32.wrapping_sub(x4) as u64) as u32);
	} else {
		t1 = x5;
	}
	res = t1;
	return res;
}

/// `delta_runs_shape_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8173ce7b6f0c2fdd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0: u32;
	if (((x1.wrapping_add(328usize) as *const u32).read_unaligned()) == (810440018u32)) {
		t0 = 344u32;
	} else {
		t0 = 432u32;
	}
	x2 = t0;
	x3 = 0u32;
	loop {
		if !(x3 < 128u32.checked_div(4u32).unwrap_or(0)) { break; }
		(x0.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x3)) as u64) as usize) as *mut u32).write_unaligned((x1.wrapping_add((x2.wrapping_add(4u32.wrapping_mul(x3)) as u64) as usize) as *const u32).read_unaligned());
		let t1 = x3;
		x3 = x3.wrapping_add(1u32);
	}
}

/// `sk_labels_begin`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81cd153d6211179d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add(48usize) as *mut u64).write_unaligned(128u64);
	x1 = 0u32;
	loop {
		if !(x1 < 128u32) { break; }
		(x0.wrapping_add(18768usize).wrapping_add((x1 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(-1i64);
		(x0.wrapping_add(18768usize).wrapping_add((x1 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(0i64);
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	(x0.wrapping_add(72usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(64usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(56usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(8usize) as *mut u64).write_unaligned(2u64);
	(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
}

/// `layer_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81ec57fa4bfb0930(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t1, 80);
	i08f10f040bc01b3c(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t3, 80);
	let t5: R<1> = R([vtstq_u32(t4[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t6) {
		let t7 = ix_on(t6, t0);
		let t8 = ld_u64(x0b as *const u8, t7, 80);
		let t9 = ix_on(t6, t0);
		let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 80);
		let t11: R<1> = R([vsubq_u32(x1[0], t10[0])]);
		let t12: R<2>;
		let t13 = bits(&t6);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 32]>(t8);
			let t15 = core::mem::transmute::<R<1>, [u32; 16]>(t11);
			let t16 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t17 = [0u32; 32];
			let mut t18 = t13;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t14[16 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], t16[j]);
				let t20: u64 = t19 as u64;
				t17[j] = t20 as u32;
				t17[16 + j] = (t20 >> 32) as u32;
			}
			t12 = core::mem::transmute::<[u32; 32], R<2>>(t17);
		} else {
			t12 = ida10d64194e4ab8c(l, lid0, t6, t8, t11, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t6[0], t12[r], res[r])));
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t21 = ix_on(live, t0);
		let t22 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t21, 80);
		let t23 = eq64(t22, splat64(0u64));
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25 = ix_on(t24, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 80);
			let t27: R<2>;
			let t28 = bits(&t24);
			if t28.count_ones() <= 2 {
				let t29 = core::mem::transmute::<R<2>, [u32; 32]>(t26);
				let t30 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t32 = [0u32; 32];
				let mut t33 = t28;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t29[16 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j], t31[j]);
					t32[j] = vgetq_lane_u32::<0>(t34[0]);
					t32[16 + j] = vgetq_lane_u32::<0>(t34[1]);
				}
				t27 = core::mem::transmute::<[u32; 32], R<2>>(t32);
			} else {
				t27 = ifcc406ae282bdf4e(l, lid0, t24, t26, x1, x2);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t24[0], t27[r], res[r])));
			live = R([vbicq_u32(live[0], t24[0])]);
		}
		if any(&live) {
			let t35 = ix_on(live, t0);
			let t36 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t35, 80);
			let t37 = splat(2u32);
			let t38: R<1> = R([vceqq_u32(t36[0], t37[0])]);
			let mut t39 = Z2;
			let t40: R<1> = R([vandq_u32(live[0], t38[0])]);
			let t41: R<1> = R([vbicq_u32(live[0], t38[0])]);
			if any(&t40) {
				let t42 = ix_on(t40, t0);
				let t43 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t42, 80);
				let t44 = ix_on(t40, t0);
				let t45 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t44, 80);
				let t46: R<1> = R([vsubq_u32(x1[0], t45[0])]);
				let t47: R<2>;
				let t48 = bits(&t40);
				if t48.count_ones() <= 2 {
					let t49 = core::mem::transmute::<R<2>, [u32; 32]>(t43);
					let t50 = core::mem::transmute::<R<1>, [u32; 16]>(t46);
					let t51 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t52 = [0u32; 32];
					let mut t53 = t48;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = i24e2a540df547c1d(l, lid0, splat(u32::MAX), ((t49[16 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j]);
						let t55: u64 = t54 as u64;
						t52[j] = t55 as u32;
						t52[16 + j] = (t55 >> 32) as u32;
					}
					t47 = core::mem::transmute::<[u32; 32], R<2>>(t52);
				} else {
					t47 = i6a907a1fd05b018b(l, lid0, t40, t43, t46, x2);
				}
				t39 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t47[r], t39[r])));
			}
			if any(&t41) {
				let t56 = ix_on(t41, t0);
				let t57 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t56, 80);
				let t58 = ix_on(t41, t0);
				let t59 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t58, 80);
				let t60: R<1> = R([vsubq_u32(x1[0], t59[0])]);
				let t61: R<2>;
				let t62 = bits(&t41);
				if t62.count_ones() <= 2 {
					let t63 = core::mem::transmute::<R<2>, [u32; 32]>(t57);
					let t64 = core::mem::transmute::<R<1>, [u32; 16]>(t60);
					let t65 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t66 = [0u32; 32];
					let mut t67 = t62;
					while t67 != 0 {
						let j = t67.trailing_zeros() as usize;
						t67 &= t67 - 1;
						let t68 = i9eed04bc3e56aedf(l, lid0, splat(u32::MAX), ((t63[16 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], t65[j]);
						let t69: u64 = t68 as u64;
						t66[j] = t69 as u32;
						t66[16 + j] = (t69 >> 32) as u32;
					}
					t61 = core::mem::transmute::<[u32; 32], R<2>>(t66);
				} else {
					t61 = i3875a2bc9f07d6cd(l, lid0, t41, t57, t60, x2);
				}
				t39 = R(core::array::from_fn(|r| vbslq_u32(t41[0], t61[r], t39[r])));
			}
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t39[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `phase_segments`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81f5ffec6deb2dde(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32) {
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
		let t26 = i18eceedcd03c0c38(l, lid0, t10, x0b, x0i, t18, t25);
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
			let t43 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t42, 48);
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
					let t65 = i18eceedcd03c0c38(l, lid0, t49, x0b, x0i, t57, t64);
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
				let t76 = core::mem::transmute::<R<1>, [u32; 16]>(t73);
				let mut t77 = [0u32; 16];
				let mut t78 = t75;
				while t78 != 0 {
					let j = t78.trailing_zeros() as usize;
					t78 &= t78 - 1;
					let t79 = i4752036b5c36a74a(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(48)), t76[j]);
					t77[j] = vgetq_lane_u32::<0>(t79[0]);
				}
				t74 = core::mem::transmute::<[u32; 16], R<1>>(t77);
			} else {
				t74 = i4716e285fbc4d670(l, lid0, t40, x0b, x0i, t73);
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
			ie9ed0d0cd7f4ebe6(l, lid0, t87, x1b, x1i, 1u32);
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

/// `consolidate_pscan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8218d03f8fa115ed(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ib4ac19c3be073c01(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib4ac19c3be073c01(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_compare`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8228aa2bb06dde08(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: i64, x2: i64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if ((x0) == (0u32)) {
		res = x1 == x2;
		return res;
	}
	if ((x0) == (1u32)) {
		res = x1 != x2;
		return res;
	}
	if ((x0) == (2u32)) {
		res = x1 < x2;
		return res;
	}
	if ((x0) == (3u32)) {
		res = x1 <= x2;
		return res;
	}
	if ((x0) == (4u32)) {
		res = x1 > x2;
		return res;
	}
	res = x1 >= x2;
	return res;
}

/// `uglycl_op`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i825bec3b01ac2181(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: u32 = match x0 { 4u32 => 0u32, 5u32 => 1u32, 6u32 => 2u32, 7u32 => 3u32, 8u32 => 4u32, 9u32 => 5u32, 10u32 => 6u32, 11u32 => 7u32, 12u32 => 8u32, 13u32 => 9u32, 14u32 => 10u32, 15u32 => 11u32, 16u32 => 12u32, 17u32 => 13u32, 18u32 => 14u32, _ => 15u32 };
	't1: {
		if t0 <= 0u32 {
			res = R([vaddq_u32(x1[0], x2[0])]);
			return res;
		}
		if t0 <= 1u32 {
			res = R([vsubq_u32(x1[0], x2[0])]);
			return res;
		}
		if t0 <= 2u32 {
			res = R([vmulq_u32(x1[0], x2[0])]);
			return res;
		}
		if t0 <= 3u32 {
			let t2 = Z1;
			let t3: R<1> = R([vceqq_u32(x2[0], t2[0])]);
			let mut t4 = Z1;
			let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
			let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
			{
				t4 = R([vbslq_u32(t5[0], t2[0], t4[0])]);
			}
			{
				let mut t7x = [0u32; 16];
				let mut t7y = [0u32; 16];
				for r in 0..1 { vst1q_u32(t7x.as_mut_ptr().add(16 * r), x1[r]); vst1q_u32(t7y.as_mut_ptr().add(16 * r), x2[r]); }
				for j in 0..16 { t7x[j] = (t7x[j] as u32).checked_div(t7y[j] as u32).unwrap_or(0) as u32; }
				let t8: R<1> = R([vld1q_u32(t7x.as_ptr().add(0))]);
				t4 = R([vbslq_u32(t6[0], t8[0], t4[0])]);
			}
			res = t4;
			return res;
		}
		if t0 <= 4u32 {
			let t9 = Z1;
			let t10: R<1> = R([vceqq_u32(x2[0], t9[0])]);
			let mut t11 = Z1;
			let t12: R<1> = R([vandq_u32(live[0], t10[0])]);
			let t13: R<1> = R([vbicq_u32(live[0], t10[0])]);
			{
				t11 = R([vbslq_u32(t12[0], t9[0], t11[0])]);
			}
			{
				let mut t14x = [0u32; 16];
				let mut t14y = [0u32; 16];
				for r in 0..1 { vst1q_u32(t14x.as_mut_ptr().add(16 * r), x1[r]); vst1q_u32(t14y.as_mut_ptr().add(16 * r), x2[r]); }
				for j in 0..16 { t14x[j] = (t14x[j] as u32).checked_div(t14y[j] as u32).unwrap_or(0) as u32; }
				let t15: R<1> = R([vld1q_u32(t14x.as_ptr().add(0))]);
				let mut t16x = [0u32; 16];
				let mut t16y = [0u32; 16];
				for r in 0..1 { vst1q_u32(t16x.as_mut_ptr().add(16 * r), x1[r]); vst1q_u32(t16y.as_mut_ptr().add(16 * r), x2[r]); }
				for j in 0..16 { t16x[j] = (t16x[j] as u32).checked_rem(t16y[j] as u32).unwrap_or(0) as u32; }
				let t17: R<1> = R([vld1q_u32(t16x.as_ptr().add(0))]);
				let t18: R<1> = R([vcneq_u32(t17[0], t9[0])]);
				let mut t19 = Z1;
				let t20: R<1> = R([vandq_u32(t13[0], t18[0])]);
				let t21: R<1> = R([vbicq_u32(t13[0], t18[0])]);
				{
					let t22 = splat(1u32);
					t19 = R([vbslq_u32(t20[0], t22[0], t19[0])]);
				}
				{
					t19 = R([vbslq_u32(t21[0], t9[0], t19[0])]);
				}
				let t23: R<1> = R([vaddq_u32(t15[0], t19[0])]);
				t11 = R([vbslq_u32(t13[0], t23[0], t11[0])]);
			}
			res = t11;
			return res;
		}
		if t0 <= 5u32 {
			let t24: R<1> = R([vcltq_u32(x1[0], x2[0])]);
			let mut t25 = Z1;
			let t26: R<1> = R([vandq_u32(live[0], t24[0])]);
			let t27: R<1> = R([vbicq_u32(live[0], t24[0])]);
			{
				t25 = R([vbslq_u32(t26[0], x1[0], t25[0])]);
			}
			{
				t25 = R([vbslq_u32(t27[0], x2[0], t25[0])]);
			}
			res = t25;
			return res;
		}
		if t0 <= 6u32 {
			let t28: R<1> = R([vcgtq_u32(x1[0], x2[0])]);
			let mut t29 = Z1;
			let t30: R<1> = R([vandq_u32(live[0], t28[0])]);
			let t31: R<1> = R([vbicq_u32(live[0], t28[0])]);
			{
				t29 = R([vbslq_u32(t30[0], x1[0], t29[0])]);
			}
			{
				t29 = R([vbslq_u32(t31[0], x2[0], t29[0])]);
			}
			res = t29;
			return res;
		}
		if t0 <= 7u32 {
			let t32: R<1> = R([vcltq_u32(x1[0], x2[0])]);
			let mut t33 = Z1;
			let t34: R<1> = R([vandq_u32(live[0], t32[0])]);
			let t35: R<1> = R([vbicq_u32(live[0], t32[0])]);
			{
				let t36 = splat(1u32);
				t33 = R([vbslq_u32(t34[0], t36[0], t33[0])]);
			}
			{
				let t37 = Z1;
				t33 = R([vbslq_u32(t35[0], t37[0], t33[0])]);
			}
			res = t33;
			return res;
		}
		if t0 <= 8u32 {
			let t38: R<1> = R([vcleq_u32(x1[0], x2[0])]);
			let mut t39 = Z1;
			let t40: R<1> = R([vandq_u32(live[0], t38[0])]);
			let t41: R<1> = R([vbicq_u32(live[0], t38[0])]);
			{
				let t42 = splat(1u32);
				t39 = R([vbslq_u32(t40[0], t42[0], t39[0])]);
			}
			{
				let t43 = Z1;
				t39 = R([vbslq_u32(t41[0], t43[0], t39[0])]);
			}
			res = t39;
			return res;
		}
		if t0 <= 9u32 {
			let t44: R<1> = R([vceqq_u32(x1[0], x2[0])]);
			let mut t45 = Z1;
			let t46: R<1> = R([vandq_u32(live[0], t44[0])]);
			let t47: R<1> = R([vbicq_u32(live[0], t44[0])]);
			{
				let t48 = splat(1u32);
				t45 = R([vbslq_u32(t46[0], t48[0], t45[0])]);
			}
			{
				let t49 = Z1;
				t45 = R([vbslq_u32(t47[0], t49[0], t45[0])]);
			}
			res = t45;
			return res;
		}
		if t0 <= 10u32 {
			let t50: R<1> = R([vcneq_u32(x1[0], x2[0])]);
			let mut t51 = Z1;
			let t52: R<1> = R([vandq_u32(live[0], t50[0])]);
			let t53: R<1> = R([vbicq_u32(live[0], t50[0])]);
			{
				let t54 = splat(1u32);
				t51 = R([vbslq_u32(t52[0], t54[0], t51[0])]);
			}
			{
				let t55 = Z1;
				t51 = R([vbslq_u32(t53[0], t55[0], t51[0])]);
			}
			res = t51;
			return res;
		}
		if t0 <= 11u32 {
			let t56: R<1> = R([vcgtq_u32(x1[0], x2[0])]);
			let mut t57 = Z1;
			let t58: R<1> = R([vandq_u32(live[0], t56[0])]);
			let t59: R<1> = R([vbicq_u32(live[0], t56[0])]);
			{
				let t60 = splat(1u32);
				t57 = R([vbslq_u32(t58[0], t60[0], t57[0])]);
			}
			{
				let t61 = Z1;
				t57 = R([vbslq_u32(t59[0], t61[0], t57[0])]);
			}
			res = t57;
			return res;
		}
		if t0 <= 12u32 {
			let t62: R<1> = R([vcgeq_u32(x1[0], x2[0])]);
			let mut t63 = Z1;
			let t64: R<1> = R([vandq_u32(live[0], t62[0])]);
			let t65: R<1> = R([vbicq_u32(live[0], t62[0])]);
			{
				let t66 = splat(1u32);
				t63 = R([vbslq_u32(t64[0], t66[0], t63[0])]);
			}
			{
				let t67 = Z1;
				t63 = R([vbslq_u32(t65[0], t67[0], t63[0])]);
			}
			res = t63;
			return res;
		}
		if t0 <= 13u32 {
			let t68 = Z1;
			let t69: R<1> = R([vcneq_u32(x1[0], t68[0])]);
			let t70: R<1> = R([vcneq_u32(x2[0], t68[0])]);
			let t71: R<1> = R([vandq_u32(t69[0], t70[0])]);
			let mut t72 = Z1;
			let t73: R<1> = R([vandq_u32(live[0], t71[0])]);
			let t74: R<1> = R([vbicq_u32(live[0], t71[0])]);
			{
				let t75 = splat(1u32);
				t72 = R([vbslq_u32(t73[0], t75[0], t72[0])]);
			}
			{
				t72 = R([vbslq_u32(t74[0], t68[0], t72[0])]);
			}
			res = t72;
			return res;
		}
		if t0 <= 14u32 {
			let t76 = Z1;
			let t77: R<1> = R([vcneq_u32(x1[0], t76[0])]);
			let t78: R<1> = R([vcneq_u32(x2[0], t76[0])]);
			let t79: R<1> = R([vorrq_u32(t77[0], t78[0])]);
			let mut t80 = Z1;
			let t81: R<1> = R([vandq_u32(live[0], t79[0])]);
			let t82: R<1> = R([vbicq_u32(live[0], t79[0])]);
			{
				let t83 = splat(1u32);
				t80 = R([vbslq_u32(t81[0], t83[0], t80[0])]);
			}
			{
				t80 = R([vbslq_u32(t82[0], t76[0], t80[0])]);
			}
			res = t80;
			return res;
		}
		if t0 <= 15u32 {
			res = Z1;
			return res;
		}
	}
	res
}

/// `order_passes_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82627ee0bf5faf88(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i0164eb24be01000b(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i0164eb24be01000b(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

