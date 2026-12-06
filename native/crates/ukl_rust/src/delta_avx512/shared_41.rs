//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `runs_index`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8755ce07427f821(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) {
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
	let t113: R<1> = R([vandq_u32(live[0], t112[0])]);
	{
		x13 = 0u32;
		let t114: R<1>;
		let t115 = bits(&t113);
		if t115.count_ones() <= 2 {
			let t116 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t117 = [0u32; 16];
			let mut t118 = t115;
			while t118 != 0 {
				let j = t118.trailing_zeros() as usize;
				t118 &= t118 - 1;
				let t119 = i26a8d1968575724a(l, lid0, splat(u32::MAX), ((t116[16 + j] as u64) << 32 | t116[j] as u64) as usize as *const u8);
				t117[j] = t119;
			}
			t114 = core::mem::transmute::<[u32; 16], R<1>>(t117);
		} else {
			t114 = i6cd760f636978dbc(l, lid0, t113, x0);
		}
		x14 = t114;
		let mut t120 = t113;
		loop {
			let t121 = splat(x13);
			let t122: R<1> = R([vcltq_u32(t121[0], x14[0])]);
			t120 = R([vandq_u32(t120[0], t122[0])]);
			if !any(&t120) { break; }
			let t123: R<2>;
			let t124 = bits(&t120);
			if t124.count_ones() <= 2 {
				let t125 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let t126 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t127 = [0u32; 32];
				let mut t128 = t124;
				while t128 != 0 {
					let j = t128.trailing_zeros() as usize;
					t128 &= t128 - 1;
					let t129 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t125[16 + j] as u64) << 32 | t125[j] as u64) as usize as *const u8, t126[j], x13);
					let t130: u64 = t129 as u64;
					t127[j] = t130 as u32;
					t127[16 + j] = (t130 >> 32) as u32;
				}
				t123 = core::mem::transmute::<[u32; 32], R<2>>(t127);
			} else {
				let t131 = splat(x13);
				t123 = ida10d64194e4ab8c(l, lid0, t120, x0, x1, t131);
			}
			x15 = t123;
			let t132 = x0 + splat64(376u32.wrapping_add(x13) as u64);
			let t133 = lda_u8(t132, t120);
			let t134 = splat(1u32);
			x16 = R([vceqq_u32(t133[0], t134[0])]);
			x17 = x15 ^ splat64(9223372036854775808u64);
			let mut t135 = Z1;
			let t136: R<1> = R([vandq_u32(t120[0], x16[0])]);
			let t137: R<1> = R([vbicq_u32(t120[0], x16[0])]);
			{
				let t138: R<1> = R([x17[0]]);
				t135 = R([vbslq_u32(t136[0], t138[0], t135[0])]);
			}
			{
				let t139: R<1> = R([x15[0]]);
				let t140 = splat(2147483648u32);
				let t141: R<1> = R([veorq_u32(t139[0], t140[0])]);
				t135 = R([vbslq_u32(t137[0], t141[0], t135[0])]);
			}
			x18 = t135;
			let mut t142 = Z1;
			let t143: R<1> = R([vandq_u32(t120[0], x16[0])]);
			let t144: R<1> = R([vbicq_u32(t120[0], x16[0])]);
			{
				let t145 = shr64(x17, 32u64 as u32);
				let t146: R<1> = R([t145[0]]);
				t142 = R([vbslq_u32(t143[0], t146[0], t142[0])]);
			}
			{
				let t147 = Z1;
				t142 = R([vbslq_u32(t144[0], t147[0], t142[0])]);
			}
			x19 = t142;
			let t148 = x0 + splat64(776u64);
			x20 = t148 + splat64(16u32.wrapping_mul(x13) as u64);
			let t149 = addrs_w(x20, t120);
			let t150: R<1>;
			let t151 = bits(&t120);
			if t151.count_ones() <= 2 {
				let t152 = core::mem::transmute::<R<2>, [u32; 32]>(x20);
				let mut t153 = [0u32; 16];
				let mut t154 = t151;
				while t154 != 0 {
					let j = t154.trailing_zeros() as usize;
					t154 &= t154 - 1;
					let t155 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t152[16 + j] as u64) << 32 | t152[j] as u64) as usize as *const u8);
					t153[j] = t155;
				}
				t150 = core::mem::transmute::<[u32; 16], R<1>>(t153);
			} else {
				t150 = i37864869d0862691(l, lid0, t120, x20);
			}
			let t156: R<1> = R([vcltq_u32(x18[0], t150[0])]);
			let t157: R<1> = R([vandq_u32(t120[0], t156[0])]);
			{
				let t158 = icdbd8537707d5465(l, lid0, t157, x20, x18);
			}
			let t159 = x20 + splat64(1u64.wrapping_mul(4u64));
			let t160: [usize; 16] = core::array::from_fn(|j| t149[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
			let t161: R<1>;
			let t162 = bits(&t120);
			if t162.count_ones() <= 2 {
				let t163 = core::mem::transmute::<R<2>, [u32; 32]>(t159);
				let mut t164 = [0u32; 16];
				let mut t165 = t162;
				while t165 != 0 {
					let j = t165.trailing_zeros() as usize;
					t165 &= t165 - 1;
					let t166 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t163[16 + j] as u64) << 32 | t163[j] as u64) as u64 as usize as *const u8);
					t164[j] = t166;
				}
				t161 = core::mem::transmute::<[u32; 16], R<1>>(t164);
			} else {
				t161 = i37864869d0862691(l, lid0, t120, t159);
			}
			let t167: R<1> = R([vcgtq_u32(x18[0], t161[0])]);
			let t168: R<1> = R([vandq_u32(t120[0], t167[0])]);
			{
				let t169 = x20 + splat64(1u64.wrapping_mul(4u64));
				let t170: [usize; 16] = core::array::from_fn(|j| t149[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
				let t171 = if5155aa0a9a14fc5(l, lid0, t168, t169, x18);
			}
			let t172 = x20 + splat64(2u64.wrapping_mul(4u64));
			let t173: [usize; 16] = core::array::from_fn(|j| t149[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
			let t174: R<1>;
			let t175 = bits(&t120);
			if t175.count_ones() <= 2 {
				let t176 = core::mem::transmute::<R<2>, [u32; 32]>(t172);
				let mut t177 = [0u32; 16];
				let mut t178 = t175;
				while t178 != 0 {
					let j = t178.trailing_zeros() as usize;
					t178 &= t178 - 1;
					let t179 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t176[16 + j] as u64) << 32 | t176[j] as u64) as u64 as usize as *const u8);
					t177[j] = t179;
				}
				t174 = core::mem::transmute::<[u32; 16], R<1>>(t177);
			} else {
				t174 = i37864869d0862691(l, lid0, t120, t172);
			}
			let t180: R<1> = R([vcltq_u32(x19[0], t174[0])]);
			let t181: R<1> = R([vandq_u32(t120[0], t180[0])]);
			{
				let t182 = x20 + splat64(2u64.wrapping_mul(4u64));
				let t183: [usize; 16] = core::array::from_fn(|j| t149[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
				let t184 = icdbd8537707d5465(l, lid0, t181, t182, x19);
			}
			let t185 = x20 + splat64(3u64.wrapping_mul(4u64));
			let t186: [usize; 16] = core::array::from_fn(|j| t149[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
			let t187: R<1>;
			let t188 = bits(&t120);
			if t188.count_ones() <= 2 {
				let t189 = core::mem::transmute::<R<2>, [u32; 32]>(t185);
				let mut t190 = [0u32; 16];
				let mut t191 = t188;
				while t191 != 0 {
					let j = t191.trailing_zeros() as usize;
					t191 &= t191 - 1;
					let t192 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t189[16 + j] as u64) << 32 | t189[j] as u64) as u64 as usize as *const u8);
					t190[j] = t192;
				}
				t187 = core::mem::transmute::<[u32; 16], R<1>>(t190);
			} else {
				t187 = i37864869d0862691(l, lid0, t120, t185);
			}
			let t193: R<1> = R([vcgtq_u32(x19[0], t187[0])]);
			let t194: R<1> = R([vandq_u32(t120[0], t193[0])]);
			{
				let t195 = x20 + splat64(3u64.wrapping_mul(4u64));
				let t196: [usize; 16] = core::array::from_fn(|j| t149[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
				let t197 = if5155aa0a9a14fc5(l, lid0, t194, t195, x19);
			}
			let t198: R<1> = R([vandq_u32(t120[0], live[0])]);
			let t199 = x13;
			x13 = x13.wrapping_add(1u32);
		}
	}
	let t200 = if3dd915c981a8c52(l, lid0, live, x0);
	let t201: R<1> = R([vshlq_n_u32::<2>(x6[0])]);
	let t202: R<1> = R([vshrq_n_u32::<30>(x6[0])]);
	let t203 = cat_w(t201, t202);
	let t204 = t200 + t203;
	x21 = i0ea53484ad1218db(l, lid0, live, t204, x2);
	let t205: R<1> = R([vceqq_u32(x21[0], t111[0])]);
	let t206: R<1> = R([vcneq_u32(x2[0], t111[0])]);
	let t207: R<1> = R([vandq_u32(t205[0], t206[0])]);
	let mut t208 = Z1;
	let t209: R<1> = R([vandq_u32(live[0], t207[0])]);
	let t210: R<1> = R([vbicq_u32(live[0], t207[0])]);
	{
		let t211 = splat(1i32 as u32);
		t208 = R([vbslq_u32(t209[0], t211[0], t208[0])]);
	}
	{
		t208 = R([vbslq_u32(t210[0], t111[0], t208[0])]);
	}
	let t212: R<1> = R([vcneq_u32(x21[0], t111[0])]);
	let t213: R<1> = R([vaddq_u32(x21[0], x2[0])]);
	let t214: R<1> = R([vceqq_u32(t213[0], t111[0])]);
	let t215: R<1> = R([vandq_u32(t212[0], t214[0])]);
	let mut t216 = Z1;
	let t217: R<1> = R([vandq_u32(live[0], t215[0])]);
	let t218: R<1> = R([vbicq_u32(live[0], t215[0])]);
	{
		let t219 = splat(1i32 as u32);
		t216 = R([vbslq_u32(t217[0], t219[0], t216[0])]);
	}
	{
		t216 = R([vbslq_u32(t218[0], t111[0], t216[0])]);
	}
	x22 = R([vsubq_u32(t208[0], t216[0])]);
	let t220: R<1> = R([vcneq_u32(x22[0], t111[0])]);
	let t221: R<1> = R([vandq_u32(live[0], t220[0])]);
	{
		let t222 = x0 + splat64(644u64);
		let t223 = i0ea53484ad1218db(l, lid0, t221, t222, x22);
	}
	let t224 = sx64(x2);
	x23 = x3 * t224;
	let t225 = x0 + splat64(636u64);
	let t226: R<1> = R([x23[0]]);
	x24 = i0ea53484ad1218db(l, lid0, live, t225, t226);
	let t227: R<1> = R([x23[0]]);
	let t228: R<1> = R([vaddq_u32(x24[0], t227[0])]);
	let t229: R<1> = R([vcltq_u32(t228[0], x24[0])]);
	let mut t230 = Z1;
	let t231: R<1> = R([vandq_u32(live[0], t229[0])]);
	let t232: R<1> = R([vbicq_u32(live[0], t229[0])]);
	{
		let t233 = splat(1u32);
		t230 = R([vbslq_u32(t231[0], t233[0], t230[0])]);
	}
	{
		let t234 = Z1;
		t230 = R([vbslq_u32(t232[0], t234[0], t230[0])]);
	}
	x25 = t230;
	let t235 = x0 + splat64(640u64);
	let t236 = shr64(x23, 32u64 as u32);
	let t237: R<1> = R([t236[0]]);
	let t238: R<1> = R([vaddq_u32(t237[0], x25[0])]);
	let t239 = i0ea53484ad1218db(l, lid0, live, t235, t238);
}

/// `delta_instance`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib87c6892dfcb26ac(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8, x2: u32) -> u32 {
    let a0: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = i17446045e25d06db(l, lid0, arg5, x1);
	x3 = t0.wrapping_add(3u64.wrapping_mul(4u64) as usize);
	if ((x2) >= ((x3.wrapping_add((((a0) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())) {
		res = 4294967295u32;
		return res;
	}
	x4 = 0u32;
	loop {
		if !((x3.wrapping_add((x4.wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() <= x2) { break; }
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `merge_ranges_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib88f21ea54cbea67(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iff71cd70d00991e6(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iff71cd70d00991e6(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wave_retract_write_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib894fe9323330653(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x26: [R<2>; 16] = [Z2; 16];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x27: u32 = 0;
	let mut x29: u32 = 0;
	let [mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24] = [Z1; 10];
	let [mut x25, mut x28] = [Z2; 2];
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
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x14 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		x15 = id3a2ffa85827d6bc(l, lid0, live, x11, x12, x10, x13, x14);
		let t11: R<1>;
		if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t12 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
			t11 = R(core::array::from_fn(|r| vld1q_u32((t12 as *const u32).add(16 * r))));
		} else {
			let mut t13 = Z1;
			if ((x10.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t14 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
				let t15 = (8u32.wrapping_mul(4u32) as usize) * 1;
				t13 = ldj_u32(|j| t14.add(j * t15) as *const u8);
			} else {
				let t16: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
				let t17 = ix_on(live, t16);
				t13 = ld_u32(x12 as *const u8, t17, 1);
			}
			t11 = t13;
		}
		x16 = t11;
		let t18 = splat(4294967295u32);
		let t19: R<1> = R([vceqq_u32(x15[0], t18[0])]);
		let t20 = splat(268435455u32);
		let t21: R<1> = R([vceqq_u32(x16[0], t20[0])]);
		let t22: R<1> = R([vorrq_u32(t19[0], t21[0])]);
		let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
		{
			live = R([vbicq_u32(live[0], t23[0])]);
		}
		if any(&live) {
			let t24: R<1>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t25 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
				t24 = R(core::array::from_fn(|r| vld1q_u32((t25 as *const u32).add(16 * r))));
			} else {
				let mut t26 = Z1;
				if ((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t27 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
					let t28 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t26 = ldj_u32(|j| t27.add(j * t28) as *const u8);
				} else {
					let t29: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
					let t30 = ix_on(live, t29);
					t26 = ld_u32(x12 as *const u8, t30, 1);
				}
				t24 = t26;
			}
			x17 = t24;
			let t31: R<1>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t32 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
				t31 = R(core::array::from_fn(|r| vld1q_u32((t32 as *const u32).add(16 * r))));
			} else {
				let mut t33 = Z1;
				if ((x10.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t34 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
					let t35 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t33 = ldj_u32(|j| t34.add(j * t35) as *const u8);
				} else {
					let t36: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
					let t37 = ix_on(live, t36);
					t33 = ld_u32(x12 as *const u8, t37, 1);
				}
				t31 = t33;
			}
			x18 = t31;
			let t38 = splat64(x11 as usize as u64);
			x19 = i5fc9e3d704c246fd(l, lid0, live, t38, x18, 2u32);
			let t39: R<1>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t40 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
				t39 = R(core::array::from_fn(|r| vld1q_u32((t40 as *const u32).add(16 * r))));
			} else {
				let mut t41 = Z1;
				if ((x10.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t42 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
					let t43 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t41 = ldj_u32(|j| t42.add(j * t43) as *const u8);
				} else {
					let t44: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
					let t45 = ix_on(live, t44);
					t41 = ld_u32(x12 as *const u8, t45, 1);
				}
				t39 = t41;
			}
			x20 = t39;
			let t46 = splat64(x11 as usize as u64);
			x21 = i5fc9e3d704c246fd(l, lid0, live, t46, x18, 1u32);
			x22 = i1b84dd4e4cb489a6(l, lid0, live, x17);
			x23 = ib927e19b631d6c14(l, lid0, live, x17);
			let t47 = splat(7u32);
			let t48: R<1> = R([vceqq_u32(x17[0], t47[0])]);
			let mut t49 = Z1;
			let t50: R<1> = R([vandq_u32(live[0], t48[0])]);
			let t51: R<1> = R([vbicq_u32(live[0], t48[0])]);
			if any(&t50) {
				let t52: R<1>;
				if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(6u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t50) {
					let t53 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(6u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
					t52 = R(core::array::from_fn(|r| vld1q_u32((t53 as *const u32).add(16 * r))));
				} else {
					let mut t54 = Z1;
					if ((x10.wrapping_mul(8u32).wrapping_add(6u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t50) {
						let t55 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(6u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
						let t56 = (8u32.wrapping_mul(4u32) as usize) * 1;
						t54 = ldj_u32(|j| t55.add(j * t56) as *const u8);
					} else {
						let t57: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(6u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
						let t58 = ix_on(t50, t57);
						t54 = ld_u32(x12 as *const u8, t58, 1);
					}
					t52 = t54;
				}
				t49 = R([vbslq_u32(t50[0], t52[0], t49[0])]);
			}
			{
				t49 = R([vbslq_u32(t51[0], x16[0], t49[0])]);
			}
			x24 = t49;
			let t59: R<1> = R([vceqq_u32(x24[0], t20[0])]);
			let t60: R<1> = R([vandq_u32(live[0], t59[0])]);
			{
				live = R([vbicq_u32(live[0], t60[0])]);
			}
			if any(&live) {
				let t61 = splat(2u32);
				let t62: R<1> = R([vaddq_u32(t61[0], x15[0])]);
				let t63 = ix_on(live, t62);
				let t64 = arg1 as *const u32;
				let mut t65 = Z1;
				let t66 = words1(t63);
				t65 = ldj_u32(|j| t64.add(t66[j] as usize) as *const u8);
				let t67 = splat64(arg0 as usize as u64);
				x25 = i24e21c856eda1733(l, lid0, live, t67, t65);
				let t68 = addrs_w(x25, live);
				x27 = 0u32;
				let mut t69 = live;
				loop {
					let t70 = splat(x27);
					let t71: R<1> = R([vcltq_u32(t70[0], x21[0])]);
					t69 = R([vandq_u32(t69[0], t71[0])]);
					if !any(&t69) { break; }
					let t72 = splat64(arg0 as usize as u64);
					let t73 = splat(x27);
					x28 = i82db13a05fa554d4(l, lid0, t69, t72, x19, x20, t73);
					let t74 = splat(x27.wrapping_add(1u32));
					let t75: R<1> = R([vcltq_u32(t74[0], x21[0])]);
					let t76: R<1> = R([vandq_u32(t69[0], t75[0])]);
					{
						let t77 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
						x26[t77] = R(core::array::from_fn(|r| vbslq_u32(t76[0], x28[r], x26[t77][r])));
					}
					let t78: R<1> = R([vandq_u32(t69[0], x22[0])]);
					{
						let t79 = bits(&t78);
						if t79.count_ones() <= 2 {
							let t80 = core::mem::transmute::<R<2>, [u32; 32]>(x25);
							let t81 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
							let t82 = core::mem::transmute::<R<2>, [u32; 32]>(x28);
							let mut t83 = t79;
							while t83 != 0 {
								let j = t83.trailing_zeros() as usize;
								t83 &= t83 - 1;
								ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t80[16 + j] as u64) << 32 | t80[j] as u64) as usize as *const u8, t81[j], x27, ((t82[16 + j] as u64) << 32 | t82[j] as u64) as i64);
							}
						} else {
							let t84 = splat(x27);
							ieada0311f9031904(l, lid0, t78, x25, x16, t84, x28);
						}
					}
					let t85: R<1> = R([vandq_u32(t69[0], x23[0])]);
					if any(&t85) {
						let t86 = splat(x27.wrapping_add(1u32));
						let t87: R<1> = R([vceqq_u32(t86[0], x21[0])]);
						let mut t88 = Z2;
						let t89: R<1> = R([vandq_u32(t85[0], t87[0])]);
						let t90: R<1> = R([vbicq_u32(t85[0], t87[0])]);
						if any(&t89) {
							let t91: R<1>;
							if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t89) {
								let t92 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
								t91 = R(core::array::from_fn(|r| vld1q_u32((t92 as *const u32).add(16 * r))));
							} else {
								let mut t93 = Z1;
								if ((x10.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t89) {
									let t94 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
									let t95 = (8u32.wrapping_mul(4u32) as usize) * 1;
									t93 = ldj_u32(|j| t94.add(j * t95) as *const u8);
								} else {
									let t96: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
									let t97 = ix_on(t89, t96);
									t93 = ld_u32(x12 as *const u8, t97, 1);
								}
								t91 = t93;
							}
							let t98: R<1> = R([vsubq_u32(t18[0], t91[0])]);
							let t99 = cat_w(lo(t98), Z1);
							t88 = R(core::array::from_fn(|r| vbslq_u32(t89[0], t99[r], t88[r])));
						}
						{
							t88 = R(core::array::from_fn(|r| vbslq_u32(t90[0], x28[r], t88[r])));
						}
						let t100 = bits(&t85);
						if t100.count_ones() <= 2 {
							let t101 = core::mem::transmute::<R<2>, [u32; 32]>(x25);
							let t102 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
							let t103 = core::mem::transmute::<R<2>, [u32; 32]>(t88);
							let mut t104 = t100;
							while t104 != 0 {
								let j = t104.trailing_zeros() as usize;
								t104 &= t104 - 1;
								ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t101[16 + j] as u64) << 32 | t101[j] as u64) as usize as *const u8, t102[j], x27, ((t103[16 + j] as u64) << 32 | t103[j] as u64) as i64);
							}
						} else {
							let t105 = splat(x27);
							ieada0311f9031904(l, lid0, t85, x25, x24, t105, t88);
						}
					}
					let t106: R<1> = R([vandq_u32(t69[0], live[0])]);
					let t107 = x27;
					x27 = x27.wrapping_add(1u32);
				}
				let t108: R<1> = R([vandq_u32(live[0], x22[0])]);
				{
					let t109 = splat((-1i32) as u32);
					i08f29643d6b14a44(l, lid0, t108, x25, x16, t109);
				}
				let t110: R<1> = R([vandq_u32(live[0], x23[0])]);
				{
					let t111 = splat(1i32 as u32);
					i08f29643d6b14a44(l, lid0, t110, x25, x24, t111);
				}
				if ((x14) != (4u32)) {
					return;
				}
				let t112 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t113 = ie9b6294900e29a40(l, lid0, live, arg1, x12, t112, 2u32, x13, x14, 0u64 as u64 as usize as *const u8);
				let t114 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t115 = splat(1u32);
				let t116: R<1> = R([vsubq_u32(x21[0], t115[0])]);
				let t117: R<1> = R([vshlq_u32(x15[0], vdupq_n_s32((28u32 & 31) as i32))]);
				let t118: R<1> = R([vaddq_u32(x24[0], t115[0])]);
				let t119: R<1> = R([vorrq_u32(t117[0], t118[0])]);
				let t120 = splat64(t114 as usize as u64);
				let t121 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				let t122 = t113.as_ptr();
				i3ad08d48206bfb0e(l, lid0, live, arg0, x11, t122, t120, x15, &mut x26, t116, t121, t119);
				let mut t123 = Z1;
				let t124: R<1> = R([vandq_u32(live[0], x23[0])]);
				let t125: R<1> = R([vbicq_u32(live[0], x23[0])]);
				{
					let t126 = splat(4u32);
					t123 = R([vbslq_u32(t124[0], t126[0], t123[0])]);
				}
				{
					let t127 = splat(3u32);
					t123 = R([vbslq_u32(t125[0], t127[0], t123[0])]);
				}
				let t128: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
				let t129 = words1(t128);
				stj_u32(live, t123, |j| (x12 as *mut u8).add(t129[j] as usize * 1));
				let t130: R<1> = R([vandq_u32(live[0], x23[0])]);
				{
					let t131: R<2>;
					let t132 = bits(&t130);
					if t132.count_ones() <= 2 {
						let mut t133 = [0u32; 32];
						let mut t134 = t132;
						while t134 != 0 {
							let j = t134.trailing_zeros() as usize;
							t134 &= t134 - 1;
							let t135 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t136: u64 = t135 as usize as u64;
							t133[j] = t136 as u32;
							t133[16 + j] = (t136 >> 32) as u32;
						}
						t131 = core::mem::transmute::<[u32; 32], R<2>>(t133);
					} else {
						let t137 = i23fa898e87babca6(l, lid0, t130, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t131 = splat64(t137 as usize as u64);
					}
					let t138 = splat((x12.wrapping_add(360usize) as *const u32).read_unaligned());
					i09ea9922e79d706e(l, lid0, t130, t131, t138, x15, x25, x24);
				}
			}
		}
	}
}

/// `enc_put`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8a92c807cc63848(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3b: *const u8, x3i: u32, x4: R<1>, x5: u32, x6: R<1>, x7: u32, arg5: *const u8) -> R<1> {
	let [mut x9, mut x10, mut x11] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x3i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x3b as *const u8, t1, 64);
	let t3 = Z1;
	let t4: R<1> = R([vaddq_u32(x2[0], t3[0])]);
	let t5 = words1(t4);
	stj_u32(live, t2, |j| (x0 as *mut u8).add(t5[j] as usize * 1));
	let t6 = ix_on(live, t0);
	let t7 = ld_u32(x3b.wrapping_add(4u64 as usize) as *const u8, t6, 64);
	let t8 = splat(4u32);
	let t9: R<1> = R([vaddq_u32(x2[0], t8[0])]);
	let t10 = words1(t9);
	stj_u32(live, t7, |j| (x0 as *mut u8).add(t10[j] as usize * 1));
	let t11 = ix_on(live, t0);
	let t12 = ld_u32(x3b.wrapping_add(16u64 as usize) as *const u8, t11, 64);
	let t13 = splat(8u32);
	let t14: R<1> = R([vaddq_u32(x2[0], t13[0])]);
	let t15 = words1(t14);
	stj_u32(live, t12, |j| (x0 as *mut u8).add(t15[j] as usize * 1));
	let t16 = ix_on(live, t0);
	let t17 = ld_u32(x3b.wrapping_add(8u64 as usize) as *const u8, t16, 64);
	let t18 = splat(12u32);
	let t19: R<1> = R([vaddq_u32(x2[0], t18[0])]);
	let t20 = words1(t19);
	stj_u32(live, t17, |j| (x0 as *mut u8).add(t20[j] as usize * 1));
	let t21 = ix_on(live, t0);
	let t22 = ld_u32(x3b.wrapping_add(12u64 as usize) as *const u8, t21, 64);
	let t23 = splat(16u32);
	let t24: R<1> = R([vaddq_u32(x2[0], t23[0])]);
	let t25 = words1(t24);
	stj_u32(live, t22, |j| (x0 as *mut u8).add(t25[j] as usize * 1));
	let t26: R<1> = R([vaddq_u32(x2[0], t23[0])]);
	let t27: R<1> = R([vaddq_u32(t26[0], t8[0])]);
	let t28 = words1(t27);
	stj_u32(live, t3, |j| (x0 as *mut u8).add(t28[j] as usize * 1));
	let t29 = ix_on(live, t0);
	let t30 = ld_u64(x3b.wrapping_add(24u64 as usize) as *const u8, t29, 64);
	let t31 = splat(24u32);
	let t32: R<1> = R([vaddq_u32(x2[0], t31[0])]);
	let t33 = words1(t32);
	stj_u64(live, t30, |j| (x0 as *mut u8).add(t33[j] as usize * 1));
	let t34 = ix_on(live, t0);
	let t35 = ld_u64(x3b.wrapping_add(32u64 as usize) as *const u8, t34, 64);
	let t36 = splat(32u32);
	let t37: R<1> = R([vaddq_u32(x2[0], t36[0])]);
	let t38 = words1(t37);
	stj_u64(live, t35, |j| (x0 as *mut u8).add(t38[j] as usize * 1));
	let t39 = ix_on(live, t0);
	let t40 = ld_u64(x3b.wrapping_add(40u64 as usize) as *const u8, t39, 64);
	let t41 = splat(40u32);
	let t42: R<1> = R([vaddq_u32(x2[0], t41[0])]);
	let t43 = words1(t42);
	stj_u64(live, t40, |j| (x0 as *mut u8).add(t43[j] as usize * 1));
	let t44 = splat(48u32);
	let t45: R<1> = R([vaddq_u32(x2[0], t44[0])]);
	ie9bd61efa50485c8(l, lid0, live, x0, t45, t3, t3, 8u32);
	let t46 = splat(56u32);
	let t47: R<1> = R([vaddq_u32(x2[0], t46[0])]);
	ie9bd61efa50485c8(l, lid0, live, x0, t47, t3, t3, 8u32);
	let t48 = ix_on(live, t0);
	let t49 = ld_u32(x3b as *const u8, t48, 64);
	let t50: R<1> = R([vceqq_u32(t49[0], t3[0])]);
	let t51: R<1> = R([vandq_u32(t50[0], live[0])]);
	if any(&t51) {
		res = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t52 = ix_on(live, t0);
	let t53 = ld_u64(x3b.wrapping_add(48u64 as usize) as *const u8, t52, 64);
	x9 = R([t53[0]]);
	let t54 = ix_on(live, t0);
	let t55 = ld_u64(x3b.wrapping_add(56u64 as usize) as *const u8, t54, 64);
	x10 = R([t55[0]]);
	let t56: R<1> = R([vaddq_u32(x9[0], x10[0])]);
	let t57: R<1> = R([vmulq_u32(t13[0], t56[0])]);
	x11 = i59c3730dd6eb9d73(l, lid0, live, arg5, 1u32, t57, t13);
	let t58 = splat(4294967295u32);
	let t59: R<1> = R([vceqq_u32(x11[0], t58[0])]);
	let t60: R<1> = R([vandq_u32(live[0], t59[0])]);
	{
		let t61 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t60[0], t61[0], res[0])]);
		live = R([vbicq_u32(live[0], t60[0])]);
	}
	if any(&live) {
		let t62: R<1> = R([vaddq_u32(x2[0], t44[0])]);
		let t63 = bits(&live);
		if t63.count_ones() <= 2 {
			let t64 = core::mem::transmute::<R<1>, [u32; 16]>(t62);
			let t65 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
			let t66 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
			let mut t67 = t63;
			while t67 != 0 {
				let j = t67.trailing_zeros() as usize;
				t67 &= t67 - 1;
				i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x0, t64[j], t65[j], t66[j], 8u32);
			}
		} else {
			ie9bd61efa50485c8(l, lid0, live, x0, t62, x11, x9, 8u32);
		}
		let t68 = bits(&live);
		if t68.count_ones() <= 2 {
			let t69 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let t70 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
			let t71 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let t72 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
			let mut t73 = t68;
			while t73 != 0 {
				let j = t73.trailing_zeros() as usize;
				t73 &= t73 - 1;
				icd6fecdc31029bc9(l, lid0, splat(u32::MAX), x1, t69[j], t70[j], 0u32, t71[j], x5, t72[j], x7);
			}
		} else {
			ib9db659f05db2968(l, lid0, live, x1, x2, x9, 0u32, x4, x5, x6, x7);
		}
		let t74: R<1> = R([vceqq_u32(x10[0], t3[0])]);
		let t75: R<1> = R([vandq_u32(t74[0], live[0])]);
		if any(&t75) {
			let t76 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t76[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
		if any(&live) {
			let t77: R<1> = R([vaddq_u32(x2[0], t46[0])]);
			let t78: R<1> = R([vmulq_u32(t13[0], x9[0])]);
			let t79: R<1> = R([vaddq_u32(x11[0], t78[0])]);
			let t80 = bits(&live);
			if t80.count_ones() <= 2 {
				let t81 = core::mem::transmute::<R<1>, [u32; 16]>(t77);
				let t82 = core::mem::transmute::<R<1>, [u32; 16]>(t79);
				let t83 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
				let mut t84 = t80;
				while t84 != 0 {
					let j = t84.trailing_zeros() as usize;
					t84 &= t84 - 1;
					i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x0, t81[j], t82[j], t83[j], 8u32);
				}
			} else {
				ie9bd61efa50485c8(l, lid0, live, x0, t77, t79, x10, 8u32);
			}
			let t85 = bits(&live);
			if t85.count_ones() <= 2 {
				let t86 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let t87 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
				let t88 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let t89 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let mut t90 = t85;
				while t90 != 0 {
					let j = t90.trailing_zeros() as usize;
					t90 &= t90 - 1;
					icd6fecdc31029bc9(l, lid0, splat(u32::MAX), x1, t86[j], t87[j], 1u32, t88[j], x5, t89[j], x7);
				}
			} else {
				ib9db659f05db2968(l, lid0, live, x1, x2, x10, 1u32, x4, x5, x6, x7);
			}
			let t91 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t91[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wave_source_write_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8ac136404b55f68(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `rr_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8ac940540907e19(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>, x6: *const u8) -> [[u8; 176]; 16] {
	let mut x7 = [[0u8; 176]; 16];
	let mut live = k;
	let mut res: [[u8; 176]; 16] = [[0u8; 176]; 16];
	if !any(&live) { return res; }
	let t0 = x0 + x1;
	let t1 = iota(0u32);
	let t2 = words1(t1);
	stj_u64(live, t0, |j| ((x7.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 176));
	let t3 = x2 + x3;
	let t4 = words1(t1);
	stj_u64(live, t3, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t4[j] as usize * 176));
	let t5 = words1(t1);
	stj_u64(live, x5, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t5[j] as usize * 176));
	let t6 = splat64(x6 as usize as u64);
	let t7 = words1(t1);
	stj_u64(live, t6, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t7[j] as usize * 176));
	let t8 = splat64(0u64);
	let t9 = words1(t1);
	stj_u64(live, t8, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t9[j] as usize * 176));
	let t10 = ix_on(live, t1);
	let t11 = ld_u64((x7.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t10, 176);
	let t12: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(176))]);
	let t13: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(176))]);
	let t14 = cat_w(lo(t12), lo(t13));
	let t15 = splat64((x7.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as usize as u64) + t14;
	let t16 = cat_w(lo(t15), hi(t15));
	ifbc44c644352c743(l, lid0, live, t11, x4, t16);
	for j in 0..16 { { res[j] = (((x7.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176)) as *const [u8; 176]).read_unaligned(); } }
	return res;
}

/// `ic_line`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8e16e74bc527b71(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: i64) -> i64 {
	let mut x2: u64 = 0;
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	x2 = (x0 as u64).wrapping_mul((x1 as u32) as u64);
	x3 = (x0 as i64).wrapping_mul(x1.wrapping_shr(32i64 as u32));
	res = (x3 as u64).wrapping_shl(16u64 as u32).wrapping_add(x2.wrapping_shr(16u64 as u32)) as i64;
	return res;
}

/// `parts_rel`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8f6ffb1bfcd4b89(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(344usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `chains_names_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8ff27fd109c0e5d(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_own_set_chain`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9068438b861d9ba(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let [mut x1, mut x2, mut x3, mut x4] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 120);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t5, 120);
	let t7 = Z1;
	let t8 = i5eb6b67aede8ef98(l, lid0, live, t4, t6, t7);
	let t9: R<1> = R([t8[0]]);
	let t10 = t2 + cat_w(t9, Z1);
	x1 = lda_u32(t10, live);
	let t11 = ix_on(live, t0);
	let t12 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t11, 120);
	let t13 = ix_on(live, t0);
	let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 120);
	let t15 = ix_on(live, t0);
	let t16 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t15, 120);
	let t17 = i3efa102eeb2d1d20(l, lid0, live, t16, x1);
	let t18 = splat(24u32);
	let t19: R<1> = R([vaddq_u32(t17[0], t18[0])]);
	let t20: R<1> = R([t19[0]]);
	let t21 = t14 + cat_w(t20, Z1);
	let t22 = lda_u32(t21, live);
	x2 = i3268e3e4b94dcb0a(l, lid0, live, t12, x1, t22);
	let t23 = ix_on(live, t0);
	let t24 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t23, 120);
	let t25 = ie3f59bb709e17b41(l, lid0, live, t24, x2);
	let t26 = splat(6u32);
	let t27: R<1> = R([vcneq_u32(t25[0], t26[0])]);
	let t28: R<1> = R([vbicq_u32(live[0], t27[0])]);
	let mut t29: R<1> = t27;
	if any(&t28) {
		let t30 = ix_on(t28, t0);
		let t31 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t30, 120);
		let t32: R<1>;
		let t33 = bits(&t28);
		if t33.count_ones() <= 2 {
			let t34 = core::mem::transmute::<R<2>, [u32; 32]>(t31);
			let t35 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t36 = [0u32; 16];
			let mut t37 = t33;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = if0ed75b927b07bcc(l, lid0, splat(u32::MAX), ((t34[16 + j] as u64) << 32 | t34[j] as u64) as usize as *const u8, t35[j]);
				t36[j] = if t38 { u32::MAX } else { 0 };
			}
			t32 = core::mem::transmute::<[u32; 16], R<1>>(t36);
		} else {
			t32 = ie8d2e14df6c802c5(l, lid0, t28, t31, x2);
		}
		t29 = R([vbslq_u32(t28[0], t32[0], t29[0])]);
	}
	let t39: R<1> = R([vandq_u32(live[0], t29[0])]);
	{
		let t40 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t39[0], t40[0], res[0])]);
		live = R([vbicq_u32(live[0], t39[0])]);
	}
	if any(&live) {
		let t41 = ix_on(live, t0);
		let t42 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t41, 120);
		let t43 = ix_on(live, t0);
		let t44 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t43, 120);
		let t45: R<1>;
		let t46 = bits(&live);
		if t46.count_ones() <= 2 {
			let t47 = core::mem::transmute::<R<2>, [u32; 32]>(t44);
			let t48 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t49 = [0u32; 16];
			let mut t50 = t46;
			while t50 != 0 {
				let j = t50.trailing_zeros() as usize;
				t50 &= t50 - 1;
				let t51 = i45f0b33370fd0a0b(l, lid0, splat(u32::MAX), ((t47[16 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8, t48[j]);
				t49[j] = t51;
			}
			t45 = core::mem::transmute::<[u32; 16], R<1>>(t49);
		} else {
			t45 = i7c06c1558ed043dc(l, lid0, live, t44, x2);
		}
		let t52: R<1>;
		let t53 = bits(&live);
		if t53.count_ones() <= 2 {
			let t54 = core::mem::transmute::<R<2>, [u32; 32]>(t42);
			let t55 = core::mem::transmute::<R<1>, [u32; 16]>(t45);
			let mut t56 = [0u32; 16];
			let mut t57 = t53;
			while t57 != 0 {
				let j = t57.trailing_zeros() as usize;
				t57 &= t57 - 1;
				let t58 = ia84cdeba6a5c086c(l, lid0, splat(u32::MAX), ((t54[16 + j] as u64) << 32 | t54[j] as u64) as usize as *const u8, t55[j]);
				t56[j] = vgetq_lane_u32::<0>(t58[0]);
			}
			t52 = core::mem::transmute::<[u32; 16], R<1>>(t56);
		} else {
			t52 = id498eff907f92423(l, lid0, live, t42, t45);
		}
		x3 = t52;
		let t59 = splat(4294967295u32);
		let t60: R<1> = R([vceqq_u32(x3[0], t59[0])]);
		let mut t61 = Z1;
		let t62: R<1> = R([vandq_u32(live[0], t60[0])]);
		let t63: R<1> = R([vbicq_u32(live[0], t60[0])]);
		{
			t61 = R([vbslq_u32(t62[0], t59[0], t61[0])]);
		}
		if any(&t63) {
			let t64 = ix_on(t63, t0);
			let t65 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t64, 120);
			let t66: R<1>;
			let t67 = bits(&t63);
			if t67.count_ones() <= 2 {
				let t68 = core::mem::transmute::<R<2>, [u32; 32]>(t65);
				let t69 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut t70 = [0u32; 16];
				let mut t71 = t67;
				while t71 != 0 {
					let j = t71.trailing_zeros() as usize;
					t71 &= t71 - 1;
					let t72: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t73 = i9485cf7ab08bfcc9(l, lid0, splat(u32::MAX), ((t68[16 + j] as u64) << 32 | t68[j] as u64) as usize as *const u8, t72, t69[j]);
					t70[j] = t73;
				}
				t66 = core::mem::transmute::<[u32; 16], R<1>>(t70);
			} else {
				t66 = i173f440489d068de(l, lid0, t63, t65, x0b.wrapping_add(40u64 as usize), x0i, x3);
			}
			t61 = R([vbslq_u32(t63[0], t66[0], t61[0])]);
		}
		x4 = t61;
		let t74: R<1> = R([vcneq_u32(x4[0], t59[0])]);
		let t75: R<1> = R([vandq_u32(live[0], t74[0])]);
		let mut t76: R<1> = t74;
		if any(&t75) {
			let t77 = ix_on(t75, t0);
			let t78 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t77, 120);
			let t79 = ix_on(t75, t0);
			let t80 = ld_u32(x0b.wrapping_add(40u64 as usize).wrapping_add(36u64 as usize) as *const u8, t79, 120);
			let t81 = splat(8u32);
			let t82: R<1> = R([vmulq_u32(t80[0], t81[0])]);
			let t83: R<1> = R([vaddq_u32(t82[0], x4[0])]);
			let t84: R<1>;
			let t85 = bits(&t75);
			if t85.count_ones() <= 2 {
				let t86 = core::mem::transmute::<R<2>, [u32; 32]>(t78);
				let t87 = core::mem::transmute::<R<1>, [u32; 16]>(t83);
				let mut t88 = [0u32; 16];
				let mut t89 = t85;
				while t89 != 0 {
					let j = t89.trailing_zeros() as usize;
					t89 &= t89 - 1;
					let t90 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), ((t86[16 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, t87[j]);
					t88[j] = if t90 { u32::MAX } else { 0 };
				}
				t84 = core::mem::transmute::<[u32; 16], R<1>>(t88);
			} else {
				t84 = i34384edc517d1117(l, lid0, t75, t78, t83);
			}
			t76 = R([vbslq_u32(t75[0], t84[0], t76[0])]);
		}
		res = R([vbslq_u32(live[0], t76[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `k0_pass_count_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib925f73564c8b293(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11 = [[0u8; 288]; 16];
	let mut x15 = [[0u8; 152]; 16];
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
		x14 = ibcf0a954b55e32d3(l, lid0, live, arg0, arg1, arg2, t0, t12, 0u32, &mut x12);
		let t13 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t13[j] != 0 { core::ptr::write_bytes(((x15.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 152); } }
		let t14 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t14[j] != 0 { core::ptr::write_bytes(((x15.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 36); } }
		let t15 = Z1;
		let t16 = iota(0u32);
		let t17 = words1(t16);
		stj_u32(live, t15, |j| ((x15.as_mut_ptr() as *const u8) as *mut u8).add(t17[j] as usize * 152));
		let t18 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t18[j] != 0 { core::ptr::write_bytes(((x15.as_mut_ptr() as *const u8).wrapping_add(36) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 36); } }
		let t19 = words1(t16);
		stj_u32(live, t15, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(36) as *mut u8).add(t19[j] as usize * 152));
		let t20 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t20[j] != 0 { core::ptr::write_bytes(((x15.as_mut_ptr() as *const u8).wrapping_add(72) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 72); } }
		let t21 = splat64(0u64);
		let t22 = words1(t16);
		stj_u64(live, t21, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(72) as *mut u8).add(t22[j] as usize * 152));
		let t23 = splat(if 0i32 != 0 { 1 } else { 0 });
		let t24 = words1(t16);
		stj_u8(live, t23, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(144) as *mut u8).add(t24[j] as usize * 152));
		let t25 = splat(0i32 as u32);
		let t26 = words1(t16);
		stj_u32(live, t25, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(148) as *mut u8).add(t26[j] as usize * 152));
		let t27 = x11.as_mut_ptr() as *const u8;
		let t28 = x15.as_mut_ptr() as *const u8;
		x16 = i31714865dd98e774(l, lid0, live, t27, 0u32, t28, 0u32, x14, &mut x13);
		x17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x18 = i57debe07090db760(l, lid0, live, arg0, arg2);
		x19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x20 = iedeb8262966b3b5c(l, lid0, live, x18);
		x21 = 0u32;
		loop {
			if !(x21 < 9u32) { break; }
			let t29 = ix_on(live, t16);
			let t30 = ld_u32((x15.as_mut_ptr() as *const u8).wrapping_add((x21 as u64).wrapping_mul(4u64) as usize) as *const u8, t29, 152);
			let t31 = iabd999a9a86e77a5(l, lid0, live, x20);
			let t32: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(9u32).wrapping_add(x21).wrapping_mul(4u32).wrapping_add(t31)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(9u32.wrapping_mul(4u32)))]);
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
					let t41 = iabd999a9a86e77a5(l, lid0, splat(u32::MAX), x20);
					t39[j] = t41;
				}
				t37 = core::mem::transmute::<[u32; 16], R<1>>(t39);
			} else {
				let t42 = iabd999a9a86e77a5(l, lid0, t36, x20);
				t37 = splat(t42);
			}
			let t43: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(9u32).wrapping_add(0u32).wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(9u32.wrapping_mul(4u32)))]);
			let t44: R<1> = R([vaddq_u32(t37[0], t43[0])]);
			let t45 = words1(t44);
			stj_u32(t36, t11, |j| (x17 as *mut u8).add(t45[j] as usize * 1));
		}
	}
}

/// `wv_up`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib927e19b631d6c14(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(6u32);
	let t1: R<1> = R([vceqq_u32(x0[0], t0[0])]);
	let t2 = splat(7u32);
	let t3: R<1> = R([vceqq_u32(x0[0], t2[0])]);
	res = R([vorrq_u32(t1[0], t3[0])]);
	return res;
}

/// `clif_f16_side`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib940b9b5d8b706a0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: u32, x3: R<1>) -> R<2> {
	let mut x16: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x24, mut x25, mut x26] = [Z1; 18];
	let [mut x17, mut x20, mut x21, mut x22] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	x4 = ibec2856a1e328437(l, lid0, live, x0, x1, 44u32.wrapping_add(4u32.wrapping_mul(x2)));
	x5 = ibec2856a1e328437(l, lid0, live, x0, x1, 60u32.wrapping_add(4u32.wrapping_mul(x2)));
	x6 = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(x6[0], t0[0])]);
	let t2 = id91c8f241d35c9b0(l, lid0, live, x0, x1, x5, t1, 4u32);
	x7 = R([t2[0]]);
	let t3: R<1> = R([vmulq_u32(x6[0], t0[0])]);
	let t4: R<1> = R([vaddq_u32(t3[0], t0[0])]);
	let t5 = id91c8f241d35c9b0(l, lid0, live, x0, x1, x5, t4, 4u32);
	x8 = R([t5[0]]);
	let t6 = ibec2856a1e328437(l, lid0, live, x0, x1, 4u32);
	let t7 = splat(255u32);
	let t8: R<1> = R([vaddq_u32(t6[0], t7[0])]);
	x9 = R([vshlq_u32(t8[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t9: R<1> = R([vmulq_u32(x6[0], t0[0])]);
	let t10: R<1> = R([vsubq_u32(x9[0], t9[0])]);
	x10 = idac1e0f63776b4cc(l, lid0, live, t0, t10);
	let t11: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t12 = splat(3u32);
	x11 = R([vandq_u32(t11[0], t12[0])]);
	let t13 = Z1;
	let t14: R<1> = R([vceqq_u32(x11[0], t13[0])]);
	let mut t15 = Z1;
	let t16: R<1> = R([vandq_u32(live[0], t14[0])]);
	let t17: R<1> = R([vbicq_u32(live[0], t14[0])]);
	{
		t15 = R([vbslq_u32(t16[0], t13[0], t15[0])]);
	}
	if any(&t17) {
		let t18 = splat(1u32);
		let t19: R<1> = R([vsubq_u32(x11[0], t18[0])]);
		let t20 = splat(2u32);
		let t21: R<1> = R([vmulq_u32(t20[0], t19[0])]);
		let t22: R<1> = R([vaddq_u32(x7[0], t21[0])]);
		let t23: R<1>;
		let t24 = bits(&t17);
		if t24.count_ones() <= 2 {
			let t25 = core::mem::transmute::<R<1>, [u32; 16]>(t22);
			let t26 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t27 = [0u32; 16];
			let mut t28 = t24;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = i5a8e63d4f8652547(l, lid0, splat(u32::MAX), t25[j], t26[j]);
				t27[j] = t29;
			}
			t23 = core::mem::transmute::<[u32; 16], R<1>>(t27);
		} else {
			t23 = idac1e0f63776b4cc(l, lid0, t17, t22, x8);
		}
		let t30: R<2>;
		let t31 = bits(&t17);
		if t31.count_ones() <= 2 {
			let t32 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t33 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t34 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let t35 = core::mem::transmute::<R<1>, [u32; 16]>(t23);
			let mut t36 = [0u32; 32];
			let mut t37 = t31;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = ifdf990ae77f4e02b(l, lid0, splat(u32::MAX), ((t32[16 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8, ((t33[16 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8, t34[j], t35[j], 2u32);
				let t39: u64 = t38;
				t36[j] = t39 as u32;
				t36[16 + j] = (t39 >> 32) as u32;
			}
			t30 = core::mem::transmute::<[u32; 32], R<2>>(t36);
		} else {
			t30 = id91c8f241d35c9b0(l, lid0, t17, x0, x1, x4, t23, 2u32);
		}
		let t40: R<1> = R([t30[0]]);
		t15 = R([vbslq_u32(t17[0], t40[0], t15[0])]);
	}
	x12 = t15;
	let t41 = splat(2u32);
	let t42: R<1> = R([vmulq_u32(t41[0], x11[0])]);
	let t43: R<1> = R([vaddq_u32(x7[0], t42[0])]);
	let t44 = idac1e0f63776b4cc(l, lid0, live, t43, x8);
	let t45 = id91c8f241d35c9b0(l, lid0, live, x0, x1, x4, t44, 2u32);
	x13 = R([t45[0]]);
	let t46: R<1> = R([vmulq_u32(t41[0], x10[0])]);
	x14 = R([vaddq_u32(x7[0], t46[0])]);
	x15 = R([vandq_u32(x3[0], t7[0])]);
	x16 = 9259542123273814144u64;
	let t47: R<1> = R([x15[0]]);
	x17 = cat_w(t47, Z1) * splat64(72340172838076673u64);
	x18 = x12;
	x19 = x12;
	let mut t48 = live;
	loop {
		let t49: R<1> = R([vcltq_u32(x19[0], x13[0])]);
		t48 = R([vandq_u32(t48[0], t49[0])]);
		if !any(&t48) { break; }
		let t50: R<1> = R([vaddq_u32(x14[0], x19[0])]);
		let t51: R<1>;
		let t52 = bits(&t48);
		if t52.count_ones() <= 2 {
			let t53 = core::mem::transmute::<R<1>, [u32; 16]>(t50);
			let t54 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t55 = [0u32; 16];
			let mut t56 = t52;
			while t56 != 0 {
				let j = t56.trailing_zeros() as usize;
				t56 &= t56 - 1;
				let t57 = i5a8e63d4f8652547(l, lid0, splat(u32::MAX), t53[j], t54[j]);
				t55[j] = t57;
			}
			t51 = core::mem::transmute::<[u32; 16], R<1>>(t55);
		} else {
			t51 = idac1e0f63776b4cc(l, lid0, t48, t50, x8);
		}
		let t58: R<2>;
		let t59 = bits(&t48);
		if t59.count_ones() <= 2 {
			let t60 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t61 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t62 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let t63 = core::mem::transmute::<R<1>, [u32; 16]>(t51);
			let mut t64 = [0u32; 32];
			let mut t65 = t59;
			while t65 != 0 {
				let j = t65.trailing_zeros() as usize;
				t65 &= t65 - 1;
				let t66 = ifdf990ae77f4e02b(l, lid0, splat(u32::MAX), ((t60[16 + j] as u64) << 32 | t60[j] as u64) as usize as *const u8, ((t61[16 + j] as u64) << 32 | t61[j] as u64) as usize as *const u8, t62[j], t63[j], 8u32);
				let t67: u64 = t66;
				t64[j] = t67 as u32;
				t64[16 + j] = (t67 >> 32) as u32;
			}
			t58 = core::mem::transmute::<[u32; 32], R<2>>(t64);
		} else {
			t58 = id91c8f241d35c9b0(l, lid0, t48, x0, x1, x4, t51, 8u32);
		}
		x20 = t58;
		let t68 = x20 | splat64(x16);
		let t69 = x17 & splat64(!x16);
		x21 = t68 - t69;
		let t70: R<2> = R(core::array::from_fn(|r| vmvnq_u32(x20[r])));
		let t71 = t70 & x17;
		let t72 = x20 ^ x17;
		let t73 = !t72;
		let t74 = !x21;
		let t75 = t73 & t74;
		let t76 = t71 | t75;
		x22 = splat64(x16) & t76;
		x23 = R([vsubq_u32(x13[0], x19[0])]);
		let t77 = splat(8u32);
		let t78: R<1> = R([vcgeq_u32(x23[0], t77[0])]);
		let mut t79 = Z2;
		let t80: R<1> = R([vandq_u32(t48[0], t78[0])]);
		let t81: R<1> = R([vbicq_u32(t48[0], t78[0])]);
		{
			t79 = R(core::array::from_fn(|r| vbslq_u32(t80[0], x22[r], t79[r])));
		}
		{
			let t82: R<1> = R([vmulq_u32(t77[0], x23[0])]);
			let t83: R<1> = R([t82[0]]);
			let t84 = shlv64(splat64(1u64), t83);
			let t85 = t84 - splat64(1u64);
			let t86 = x22 & t85;
			t79 = R(core::array::from_fn(|r| vbslq_u32(t81[0], t86[r], t79[r])));
		}
		let t87: R<1>;
		let t88 = bits(&t48);
		if t88.count_ones() <= 2 {
			let t89 = core::mem::transmute::<R<2>, [u32; 32]>(t79);
			let mut t90 = [0u32; 16];
			let mut t91 = t88;
			while t91 != 0 {
				let j = t91.trailing_zeros() as usize;
				t91 &= t91 - 1;
				let t92 = i810d938260f55650(l, lid0, splat(u32::MAX), (t89[16 + j] as u64) << 32 | t89[j] as u64);
				t90[j] = t92;
			}
			t87 = core::mem::transmute::<[u32; 16], R<1>>(t90);
		} else {
			t87 = i20c3911fd564d54f(l, lid0, t48, t79);
		}
		let t93: R<1> = R([vaddq_u32(x18[0], t87[0])]);
		x18 = R([vbslq_u32(t48[0], t93[0], x18[0])]);
		let t94: R<1> = R([vandq_u32(t48[0], live[0])]);
		x19 = R([vaddq_u32(x19[0], t77[0])]);
	}
	x12 = x18;
	let t95 = ibec2856a1e328437(l, lid0, live, x0, x1, 16u32);
	let t96: R<1> = R([vshlq_u32(t95[0], vnegq_s32(vdupq_n_s32(((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) & 31) as i32)))]);
	let t97 = splat(15u32);
	x24 = R([vandq_u32(t96[0], t97[0])]);
	let t98 = splat(1u32);
	let t99: R<1> = R([vsubq_u32(x10[0], t98[0])]);
	let t100: R<1> = R([vmulq_u32(t41[0], t99[0])]);
	let t101: R<1> = R([vaddq_u32(x7[0], t100[0])]);
	let t102 = idac1e0f63776b4cc(l, lid0, live, t101, x8);
	let t103 = id91c8f241d35c9b0(l, lid0, live, x0, x1, x4, t102, 2u32);
	x25 = R([t103[0]]);
	let t104: R<1> = R([vaddq_u32(x14[0], x25[0])]);
	let t105: R<1> = R([vmulq_u32(x12[0], x24[0])]);
	let t106: R<1> = R([vaddq_u32(t104[0], t105[0])]);
	x26 = idac1e0f63776b4cc(l, lid0, live, t106, x8);
	let t107 = id91c8f241d35c9b0(l, lid0, live, x0, x1, x4, x26, 8u32);
	let t108 = i021962cfc8765814(l, lid0, live, x24);
	res = t107 & t108;
	return res;
}

/// `house_hash_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib969cad30dabc045(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = id6cb6480bc2e3961(l, lid0, live, x1, arg0, x2);
	res = idb16c44b2d552bb4(l, lid0, live, t0);
	return res;
}

/// `po_added`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib96c0cc276989e1c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 48);
	let t3 = splat64(65536u64);
	let t4 = i10d091c8a05d7d02(l, lid0, live, t2, t3);
	let t5 = ix_on(live, t0);
	let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 48);
	let t7 = ifb0ed58d024ed8fa(l, lid0, live, t4, t6);
	let t8 = ia210ed33ad3fda8d(l, lid0, live, x2, t7);
	let t9 = ifb0ed58d024ed8fa(l, lid0, live, x1, t8);
	let t10 = ix_on(live, t0);
	let t11 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t10, 48);
	let t12 = i10d091c8a05d7d02(l, lid0, live, t11, t3);
	res = ifb0ed58d024ed8fa(l, lid0, live, t9, t12);
	return res;
}

/// `wv_run_bucket`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9bf09e982cf1cc3(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x4, mut x6, mut x7, mut x9, mut x10] = [Z1; 5];
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(8u64 as usize) as *const u8, t1, 120);
	let t3 = t2 + splat64(360u64);
	x4 = lda_u32(t3, live);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(x4[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		let t7 = splat(4294967295u32);
		res = R([vbslq_u32(t6[0], t7[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t8 = ix_on(live, t0);
		x5 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t8, 120);
		let t9 = addrs_w(x5, live);
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 120);
		let t12: R<1>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 32]>(t11);
			let t15 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t16 = [0u32; 16];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i019732591ee018c1(l, lid0, splat(u32::MAX), ((t14[16 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = vgetq_lane_u32::<0>(t18[0]);
			}
			t12 = core::mem::transmute::<[u32; 16], R<1>>(t16);
		} else {
			t12 = i79be5bd5b616780b(l, lid0, live, t11, x1);
		}
		x6 = t12;
		let t19 = splat(4294967295u32);
		x7 = t19;
		x8 = 0u32;
		let t20: R<1>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t23 = [0u32; 16];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t22[j]);
				t23[j] = t25;
			}
			t20 = core::mem::transmute::<[u32; 16], R<1>>(t23);
		} else {
			t20 = i6014be497089977a(l, lid0, live, x4);
		}
		let t26: R<1> = R([t20[0]]);
		let t27 = x5 + cat_w(t26, Z1);
		x9 = lda_u32(t27, live);
		let mut t28 = live;
		loop {
			let t29 = splat(x8);
			let t30: R<1> = R([vcltq_u32(t29[0], x9[0])]);
			let t31: R<1> = R([vceqq_u32(x7[0], t19[0])]);
			let t32: R<1> = R([vandq_u32(t30[0], t31[0])]);
			t28 = R([vandq_u32(t28[0], t32[0])]);
			if !any(&t28) { break; }
			let t33: R<1>;
			let t34 = bits(&t28);
			if t34.count_ones() <= 2 {
				let t35 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
				let t36 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut t37 = [0u32; 16];
				let mut t38 = t34;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t35[16 + j] as u64) << 32 | t35[j] as u64) as usize as *const u8, t36[j], x8, 0u32);
					t37[j] = t39;
				}
				t33 = core::mem::transmute::<[u32; 16], R<1>>(t37);
			} else {
				let t40 = splat(x8);
				t33 = i7eaadaf05cc83777(l, lid0, t28, x5, x4, t40, 0u32);
			}
			let t41: R<1> = R([vceqq_u32(t33[0], x2[0])]);
			let t42: R<1> = R([vandq_u32(t28[0], t41[0])]);
			let mut t43: R<1> = t41;
			if any(&t42) {
				let t44: R<1>;
				let t45 = bits(&t42);
				if t45.count_ones() <= 2 {
					let t46 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
					let t47 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut t48 = [0u32; 16];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t46[16 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], x8, 1u32);
						t48[j] = t50;
					}
					t44 = core::mem::transmute::<[u32; 16], R<1>>(t48);
				} else {
					let t51 = splat(x8);
					t44 = i7eaadaf05cc83777(l, lid0, t42, x5, x4, t51, 1u32);
				}
				let t52: R<1> = R([vceqq_u32(t44[0], x6[0])]);
				t43 = R([vbslq_u32(t42[0], t52[0], t43[0])]);
			}
			let t53: R<1> = R([vandq_u32(t28[0], t43[0])]);
			{
				let t54 = splat(x8);
				x7 = R([vbslq_u32(t53[0], t54[0], x7[0])]);
			}
			let t55: R<1> = R([vandq_u32(t28[0], live[0])]);
			let t56 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t57: R<1> = R([vceqq_u32(x7[0], t19[0])]);
		let t58: R<1> = R([vandq_u32(live[0], t57[0])]);
		{
			res = R([vbslq_u32(t58[0], t19[0], res[0])]);
			live = R([vbicq_u32(live[0], t58[0])]);
		}
		if any(&live) {
			let t59: R<1> = R([vshlq_u32(x6[0], vdupq_n_s32((8u32 & 31) as i32))]);
			let t60: R<1> = R([vorrq_u32(x2[0], t59[0])]);
			let t61 = splat(2654435769u32);
			x10 = R([veorq_u32(t61[0], t60[0])]);
			x11 = 0u32;
			let mut t62 = live;
			loop {
				let t63 = ix_on(t62, t0);
				let t64 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t63, 120);
				let t65: R<1>;
				let t66 = bits(&t62);
				if t66.count_ones() <= 2 {
					let t67 = core::mem::transmute::<R<2>, [u32; 32]>(t64);
					let t68 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
					let mut t69 = [0u32; 16];
					let mut t70 = t66;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						let t71 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t67[16 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, t68[j]);
						t69[j] = t71;
					}
					t65 = core::mem::transmute::<[u32; 16], R<1>>(t69);
				} else {
					t65 = i6b371e870e33c626(l, lid0, t62, t64, x1);
				}
				let t72 = splat(x11);
				let t73: R<1> = R([vcltq_u32(t72[0], t65[0])]);
				t62 = R([vandq_u32(t62[0], t73[0])]);
				if !any(&t62) { break; }
				let t74: R<1> = R([vshlq_u32(x6[0], vnegq_s32(vdupq_n_s32((x11 & 31) as i32)))]);
				let t75 = splat(1u32);
				let t76: R<1> = R([vandq_u32(t74[0], t75[0])]);
				let t77: R<1> = R([vcneq_u32(t76[0], t4[0])]);
				let t78: R<1> = R([vandq_u32(t62[0], t77[0])]);
				if any(&t78) {
					let t79: R<1>;
					let t80 = bits(&t78);
					if t80.count_ones() <= 2 {
						let t81 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
						let mut t82 = [0u32; 16];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t81[j], x11);
							t82[j] = t84;
						}
						t79 = core::mem::transmute::<[u32; 16], R<1>>(t82);
					} else {
						let t85 = splat(x11);
						t79 = i76407ef7fb0397e1(l, lid0, t78, x1, t85);
					}
					let t86 = i67078d79da4380e0(l, lid0, t78, x0b, x0i, t79);
					let t87: R<1>;
					let t88 = bits(&t78);
					if t88.count_ones() <= 2 {
						let t89 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
						let t90 = core::mem::transmute::<R<2>, [u32; 32]>(t86);
						let mut t91 = [0u32; 16];
						let mut t92 = t88;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = i2051413a3e6cf3cc(l, lid0, splat(u32::MAX), t89[j], ((t90[16 + j] as u64) << 32 | t90[j] as u64) as i64);
							t91[j] = t93;
						}
						t87 = core::mem::transmute::<[u32; 16], R<1>>(t91);
					} else {
						t87 = i6a7b18f3f38f0fb7(l, lid0, t78, x10, t86);
					}
					x10 = R([vbslq_u32(t78[0], t87[0], x10[0])]);
				}
				let t94: R<1> = R([vandq_u32(t62[0], live[0])]);
				let t95 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t96: R<1> = R([vshlq_u32(x10[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
			x10 = R([veorq_u32(x10[0], t96[0])]);
			let t97: R<1>;
			let t98 = bits(&live);
			if t98.count_ones() <= 2 {
				let t99 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
				let t100 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let t101 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t102 = [0u32; 16];
				let mut t103 = t98;
				while t103 != 0 {
					let j = t103.trailing_zeros() as usize;
					t103 &= t103 - 1;
					let t104 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t99[16 + j] as u64) << 32 | t99[j] as u64) as usize as *const u8, t100[j], t101[j], 4u32);
					t102[j] = t104;
				}
				t97 = core::mem::transmute::<[u32; 16], R<1>>(t102);
			} else {
				t97 = i7eaadaf05cc83777(l, lid0, live, x5, x4, x7, 4u32);
			}
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t97[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
			let t105: R<1>;
			let t106 = bits(&live);
			if t106.count_ones() <= 2 {
				let t107 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
				let t108 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let t109 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t110 = [0u32; 16];
				let mut t111 = t106;
				while t111 != 0 {
					let j = t111.trailing_zeros() as usize;
					t111 &= t111 - 1;
					let t112 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t107[16 + j] as u64) << 32 | t107[j] as u64) as usize as *const u8, t108[j], t109[j], 3u32);
					t110[j] = t112;
				}
				t105 = core::mem::transmute::<[u32; 16], R<1>>(t110);
			} else {
				t105 = i7eaadaf05cc83777(l, lid0, live, x5, x4, x7, 3u32);
			}
			let t113: R<1>;
			let t114 = bits(&live);
			if t114.count_ones() <= 2 {
				let t115 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
				let t116 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let t117 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t118 = [0u32; 16];
				let mut t119 = t114;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					let t120 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t115[16 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], t117[j], 2u32);
					t118[j] = t120;
				}
				t113 = core::mem::transmute::<[u32; 16], R<1>>(t118);
			} else {
				t113 = i7eaadaf05cc83777(l, lid0, live, x5, x4, x7, 2u32);
			}
			let t121 = splat(1u32);
			let t122: R<1> = R([vsubq_u32(t113[0], t121[0])]);
			let t123: R<1> = R([vandq_u32(x10[0], t122[0])]);
			let t124 = splat(4u32);
			let t125: R<1> = R([vmulq_u32(t124[0], t123[0])]);
			let t126: R<1> = R([vaddq_u32(t105[0], t125[0])]);
			res = R([vbslq_u32(live[0], t126[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wv_same`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9c1b6de82a39a4f(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: R<1>, x10: R<1>, x11: u32, x12: u32) -> R<1> {
	let mut x15: u32 = 0;
	let [mut x13, mut x14] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = Z1;
	let t2 = i5eb6b67aede8ef98(l, lid0, live, t0, x10, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x6 as *const u8, t3, 1);
	let t5 = splat64(x1 as usize as u64);
	let t6 = splat(x11);
	x13 = i3268e3e4b94dcb0a(l, lid0, live, t5, t4, t6);
	let t7 = i4b94b54b316fe396(l, lid0, live, x1, x4, x6, x10, x11, x12);
	let t8: R<1> = R([vceqq_u32(t7[0], x9[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	let mut t10: R<1> = t8;
	if any(&t9) {
		let t11: R<1>;
		let t12 = bits(&t9);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
			let mut t14 = [0u32; 16];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i0a7eb0a490c131f0(l, lid0, splat(u32::MAX), x1, t13[j]);
				t14[j] = t16;
			}
			t11 = core::mem::transmute::<[u32; 16], R<1>>(t14);
		} else {
			t11 = ifbdf1c5eaa55e07d(l, lid0, t9, x1, x13);
		}
		let t17: R<1>;
		let t18 = bits(&t9);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t20 = [0u32; 16];
			let mut t21 = t18;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i0a7eb0a490c131f0(l, lid0, splat(u32::MAX), x1, t19[j]);
				t20[j] = t22;
			}
			t17 = core::mem::transmute::<[u32; 16], R<1>>(t20);
		} else {
			t17 = ifbdf1c5eaa55e07d(l, lid0, t9, x1, x8);
		}
		let t23: R<1> = R([vceqq_u32(t11[0], t17[0])]);
		t10 = R([vbslq_u32(t9[0], t23[0], t10[0])]);
	}
	x14 = t10;
	x15 = 0u32;
	let mut t24 = live;
	loop {
		let t25: R<1>;
		let t26 = bits(&t24);
		if t26.count_ones() <= 2 {
			let t27 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t28 = [0u32; 16];
			let mut t29 = t26;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i0a7eb0a490c131f0(l, lid0, splat(u32::MAX), x1, t27[j]);
				t28[j] = t30;
			}
			t25 = core::mem::transmute::<[u32; 16], R<1>>(t28);
		} else {
			t25 = ifbdf1c5eaa55e07d(l, lid0, t24, x1, x8);
		}
		let t31 = splat(x15);
		let t32: R<1> = R([vcltq_u32(t31[0], t25[0])]);
		let t33: R<1> = R([vandq_u32(t32[0], x14[0])]);
		t24 = R([vandq_u32(t24[0], t33[0])]);
		if !any(&t24) { break; }
		let t34 = splat(x15);
		let t35 = ibbbae3c54b3d59bc(l, lid0, t24, arg0, x1, x2, x3, x4, x5, x6, x7, x8, t34);
		let t36 = splat(x15);
		let t37 = ibbbae3c54b3d59bc(l, lid0, t24, arg0, x1, x2, x3, x4, x5, x6, x10, x13, t36);
		let t38 = eq64(t35, t37);
		x14 = R([vbslq_u32(t24[0], t38[0], x14[0])]);
		let t39: R<1> = R([vandq_u32(t24[0], live[0])]);
		let t40 = x15;
		x15 = x15.wrapping_add(1u32);
	}
	res = x14;
	return res;
}

/// `wv_map_set`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9d5b216d719ee80(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<2>, x4: R<1>, x5b: *const u8, x5i: u32, x6: R<1>, x7: R<1>, x8: R<1>) {
    let a0: *const u8 = (x2.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x10, mut x13, mut x14] = [Z1; 3];
	let mut x12 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x9 = (a0.wrapping_add(360usize) as *const u32).read_unaligned().wrapping_sub(1u32);
	let t0 = i1834a27b3dbcfa12(l, lid0, live, x4, x5b, x5i, x6);
	let t1 = splat(x9);
	x10 = R([vandq_u32(t0[0], t1[0])]);
	x11 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if x11 <= x9 { u32::MAX } else { 0 });
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let mut t4 = Z1;
		let t5 = x3 + splat64(328u64);
		let t6 = splat(4u32);
		let t7: R<1> = R([vmulq_u32(t6[0], x10[0])]);
		let t8: R<1> = R([t7[0]]);
		x12 = t5 + cat_w(t8, Z1);
		let t9 = addrs_w(x12, t2);
		let t10: R<1> = R([vandq_u32(t2[0], x7[0])]);
		if any(&t10) {
			let t11: R<1>;
			let t12 = bits(&t10);
			if t12.count_ones() <= 2 {
				let t13 = core::mem::transmute::<R<2>, [u32; 32]>(x12);
				let mut t14 = [0u32; 16];
				let mut t15 = t12;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t13[16 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8);
					t14[j] = t16;
				}
				t11 = core::mem::transmute::<[u32; 16], R<1>>(t14);
			} else {
				t11 = i37864869d0862691(l, lid0, t10, x12);
			}
			x13 = t11;
			let t17: R<1> = R([vshlq_u32(x13[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
			let t18 = splat(7u32);
			let t19: R<1> = R([vandq_u32(t17[0], t18[0])]);
			let t20: R<1> = R([vceqq_u32(t19[0], x4[0])]);
			let t21: R<1> = R([vandq_u32(t10[0], t20[0])]);
			let mut t22: R<1> = t20;
			if any(&t21) {
				let t23 = splat64(arg0 as usize as u64);
				let t24 = splat64(x1 as usize as u64);
				let t25 = i91be53edf0be92e2(l, lid0, t21, t23, t24, x2, x4, x13, x5b, x5i, x6);
				t22 = R([vbslq_u32(t21[0], t25[0], t22[0])]);
			}
			let t26: R<1> = R([vandq_u32(t10[0], t22[0])]);
			if any(&t26) {
				let t27 = bits(&t26);
				if t27.count_ones() <= 2 {
					let t28 = core::mem::transmute::<R<2>, [u32; 32]>(x12);
					let t29 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
					let mut t30 = t27;
					while t30 != 0 {
						let j = t30.trailing_zeros() as usize;
						t30 &= t30 - 1;
						i71baa845be572bd0(l, lid0, splat(u32::MAX), ((t28[16 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j]);
					}
				} else {
					icd6747b5aa9dac9c(l, lid0, t26, x12, x8);
				}
				live = R([vbicq_u32(live[0], t26[0])]);
			}
		}
		let t31: R<1> = R([vbicq_u32(t2[0], x7[0])]);
		if any(&t31) {
			let t32 = Z1;
			x14 = i7de927e637aaac8c(l, lid0, t31, x12, t32, x8);
			let t33 = splat(4294967295u32);
			let t34: R<1> = R([vceqq_u32(x14[0], t33[0])]);
			let t35: R<1> = R([vandq_u32(t31[0], t34[0])]);
			if any(&t35) {
				t4 = R([vorrq_u32(t4[0], t35[0])]);
			}
			let t36: R<1> = R([vbicq_u32(vandq_u32(t31[0], live[0]), t4[0])]);
			if any(&t36) {
				let t37: R<1> = R([vceqq_u32(x14[0], t32[0])]);
				let t38: R<1> = R([vandq_u32(t36[0], t37[0])]);
				{
					live = R([vbicq_u32(live[0], t38[0])]);
				}
			}
		}
		let t39: R<1> = R([vbicq_u32(vandq_u32(t2[0], live[0]), t4[0])]);
		if any(&t39) {
			let t40 = splat(1u32);
			let t41: R<1> = R([vaddq_u32(x10[0], t40[0])]);
			let t42 = splat(x9);
			let t43: R<1> = R([vandq_u32(t41[0], t42[0])]);
			x10 = R([vbslq_u32(t39[0], t43[0], x10[0])]);
		}
		let t44: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t45 = x11;
		x11 = x11.wrapping_add(1u32);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
}

/// `enc_region`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9db659f05db2968(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: u32, x4: R<1>, x5: u32, x6: R<1>, x7: u32) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x8 = ((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned() as u64) as usize) as *const u32).read_unaligned();
	x9 = (x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(64u32).wrapping_add(x8.wrapping_mul(32u32));
	let t0 = bits(&live);
	if t0 != 0 {
	    let j = 31 - t0.leading_zeros() as usize;
	    ((x0 as *const *const u8).read_unaligned().wrapping_add((x9 as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x1)[j]);
	}
	let t1 = bits(&live);
	if t1 != 0 {
	    let j = 31 - t1.leading_zeros() as usize;
	    ((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x2)[j]);
	}
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned());
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(x3);
	let t2 = bits(&live);
	if t2 != 0 {
	    let j = 31 - t2.leading_zeros() as usize;
	    ((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(16u32) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x4)[j]);
	}
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(20u32) as u64) as usize) as *mut u32).write_unaligned(x5);
	let t3 = bits(&live);
	if t3 != 0 {
	    let j = 31 - t3.leading_zeros() as usize;
	    ((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x6)[j]);
	}
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(x7);
	((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned() as u64) as usize) as *mut u32).write_unaligned(x8.wrapping_add(1u32));
	let t4 = splat(((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned());
	let t5: R<1> = R([vaddq_u32(t4[0], x2[0])]);
	let t6 = bits(&live);
	if t6 != 0 {
	    let j = 31 - t6.leading_zeros() as usize;
	    ((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t5)[j]);
	}
}

/// `rg_next`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9e2100fcd583f28(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = x1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((x1.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
	return res;
}

/// `sk_end_few`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9f6c71a14ba195f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: u64) {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x3 = x1 & splat64((!4096i64.wrapping_sub(1i64)) as u64);
	x4 = (x0.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
	x5 = ib7c24f594b631e17(l, lid0, live, x1);
	x6 = ib7c24f594b631e17(l, lid0, live, x1);
	x7 = 0u32;
	loop {
		if !(x7 < x4) { break; }
		let t0 = ge64s(splat64((x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64), x3);
		let t1: R<1> = R([vandq_u32(x5[0], t0[0])]);
		let t2 = splat64((x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64) - x3;
		let t3 = lt64s(t2, splat64(4096i64 as u64));
		x5 = R([vandq_u32(t1[0], t3[0])]);
		let t4: R<1> = R([vandq_u32(live[0], x6[0])]);
		let mut t5: R<1> = x6;
		if any(&t4) {
			let t6: R<1>;
			let t7 = bits(&t4);
			if t7.count_ones() <= 2 {
				let mut t8 = [0u32; 16];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t11 = i0811a12302195364(l, lid0, splat(u32::MAX), t10);
					t8[j] = if t11 { u32::MAX } else { 0 };
				}
				t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
			} else {
				let t12: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
				let t13 = i0811a12302195364(l, lid0, t4, t12);
				t6 = splat(if t13 { u32::MAX } else { 0 });
			}
			t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
		}
		x6 = t5;
		let t14 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let t15: R<1> = R([vandq_u32(live[0], x5[0])]);
	if any(&t15) {
		x8 = 0u32;
		loop {
			if !(x8 < 4096u32) { break; }
			if any(&t15) { (x0.wrapping_add(2384usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32); }
			let t16 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t17 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
		let t18 = bits(&t15);
		if t18 != 0 { let j = 31 - t18.leading_zeros() as usize; (x0.wrapping_add(24usize) as *mut i64).write_unaligned(((t17[16 + j] as u64) << 32 | t17[j] as u64) as i64); }
		if any(&t15) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned(0u64); }
		if any(&t15) { (x0.wrapping_add(40usize) as *mut u64).write_unaligned(0u64); }
		x9 = 0u32;
		loop {
			if !(x9 < x4) { break; }
			let t19: u32;
			if (((x0.wrapping_add(1360usize).wrapping_add((((x9) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) > (0i64)) {
				t19 = 1u32;
			} else {
				t19 = 0u32;
			}
			if any(&t15) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(t19 as u64)); }
			let t20 = splat64((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64) - x3;
			let t21: R<1> = R([t20[0]]);
			let t22 = splat((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u32);
			let t23 = words1(t21);
			stj_u32(t15, t22, |j| (x0.wrapping_add(2384usize) as *mut u32).add(t23[j] as usize) as *mut u8);
			if any(&t15) { (x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64).wrapping_mul((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64))); }
			let t24 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t25: R<1>;
		let t26 = bits(&t15);
		if t26.count_ones() <= 2 {
			let t27 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let mut t28 = [0u32; 16];
			let mut t29 = t26;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i6872a027d986fbe8(l, lid0, splat(u32::MAX), x0, ((t27[16 + j] as u64) << 32 | t27[j] as u64) as i64, x2);
				t28[j] = if t30 { u32::MAX } else { 0 };
			}
			t25 = core::mem::transmute::<[u32; 16], R<1>>(t28);
		} else {
			t25 = i9a973df47c4d60b2(l, lid0, t15, x0, x1, x2);
		}
		if any(&t15) { (x0.wrapping_add(8usize) as *mut u64).write_unaligned(1u64); }
		if any(&t15) { (x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64); }
	}
	let t31: R<1> = R([vbicq_u32(live[0], x5[0])]);
	if any(&t31) {
		let t32: R<1> = R([vandq_u32(t31[0], x6[0])]);
		if any(&t32) {
			let t33 = bits(&t32);
			if t33.count_ones() <= 2 {
				let mut t34 = t33;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					i81cd153d6211179d(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				i81cd153d6211179d(l, lid0, t32, x0);
			}
			x10 = 0u32;
			loop {
				if !(x10 < x4) { break; }
				let t35 = bits(&t32);
				if t35.count_ones() <= 2 {
					let mut t36 = t35;
					while t36 != 0 {
						let j = t36.trailing_zeros() as usize;
						t36 &= t36 - 1;
						let t37: i64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
						let t38: u64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
						i35b2ba8b658743f1(l, lid0, splat(u32::MAX), x0, t37, t38);
					}
				} else {
					let t39: i64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t40: u64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					i35b2ba8b658743f1(l, lid0, t32, x0, t39, t40);
				}
				let t41 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t42: R<1>;
			let t43 = bits(&t32);
			if t43.count_ones() <= 2 {
				let t44 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
				let mut t45 = [0u32; 16];
				let mut t46 = t43;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = id4f92de0a7d7b1fd(l, lid0, splat(u32::MAX), x0, ((t44[16 + j] as u64) << 32 | t44[j] as u64) as i64, x2);
					t45[j] = if t47 { u32::MAX } else { 0 };
				}
				t42 = core::mem::transmute::<[u32; 16], R<1>>(t45);
			} else {
				t42 = iad8f16fdb2e20327(l, lid0, t32, x0, x1, x2);
			}
		}
		let t48: R<1> = R([vbicq_u32(t31[0], x6[0])]);
		if any(&t48) {
			let t49 = bits(&t48);
			if t49.count_ones() <= 2 {
				let mut t50 = t49;
				while t50 != 0 {
					let j = t50.trailing_zeros() as usize;
					t50 &= t50 - 1;
					i799eab891560be4c(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				i799eab891560be4c(l, lid0, t48, x0);
			}
			x11 = 0u32;
			loop {
				if !(x11 < x4) { break; }
				let t51 = bits(&t48);
				if t51.count_ones() <= 2 {
					let mut t52 = t51;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53: i64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
						let t54: u64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
						i5762d2261d77eb42(l, lid0, splat(u32::MAX), x0, t53, t54);
					}
				} else {
					let t55: i64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t56: u64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					i5762d2261d77eb42(l, lid0, t48, x0, t55, t56);
				}
				let t57 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t58 = bits(&t48);
			if t58.count_ones() <= 2 {
				let t59 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
				let mut t60 = t58;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					i5762d2261d77eb42(l, lid0, splat(u32::MAX), x0, ((t59[16 + j] as u64) << 32 | t59[j] as u64) as i64, x2);
				}
			} else {
				i7d180aa8a3427080(l, lid0, t48, x0, x1, x2);
			}
			let t61 = bits(&t48);
			if t61.count_ones() <= 2 {
				let mut t62 = t61;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					id69a61805849c379(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				id69a61805849c379(l, lid0, t48, x0);
			}
		}
	}
}

/// `pcol_whole`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba4b1aab4d86ce52(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> i64 {
	let mut x2: u32 = 0;
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(0usize) as *const u32).read_unaligned();
	x3 = i69b7e33750a67faf(l, lid0, live, x0.wrapping_add(8usize), x1);
	let t0: i64;
	if ((x2) == (0u32)) {
		t0 = x3;
	} else {
		let t1 = i69b7e33750a67faf(l, lid0, live, x0.wrapping_add(72usize), x1);
		t0 = ((x3 as u64).wrapping_shl((x2 as u64) as u32) | (t1 as u64)) as i64;
	}
	res = t0;
	return res;
}

/// `side_a`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba981afb3b278e7a(l: &Launch, lid0: u32, k: R<1>, arg2: *const u8) -> [u8; 8] {
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 8] = [0u8; 8];
	if !any(&live) { return res; }
	x1_0 = 0u32;
	x1_4 = 0u32;
	x1_0 = (arg2 as *const u64).read_unaligned() as u32;
	x1_4 = (arg2.wrapping_add(8usize) as *const u64).read_unaligned() as u32;
	let mut t0 = [0u8; 8];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	res = (t0.as_ptr() as *const [u8; 8]).read_unaligned();
	return res;
}

/// `clif_rel_group_row`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibaa008ab1e0cd56f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25] = [Z1; 19];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = 0u32;
	let t0 = Z1;
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = x0 + splat64(x4.wrapping_add(112u32) as u64);
	x7 = lda_u32(t1, live);
	x8 = x7;
	x9 = x4.wrapping_add(112u32);
	x10 = x9 & (18446744073709551608u64 as u32);
	let t2 = splat(8u32);
	x11 = R([vmulq_u32(x8[0], t2[0])]);
	let t3 = splat(x10);
	x12 = R([vaddq_u32(t3[0], x11[0])]);
	x13 = x5;
	let t4 = splat(120u32);
	x14 = R([vmulq_u32(x13[0], t4[0])]);
	x15 = R([vaddq_u32(x12[0], x14[0])]);
	let t5 = splat(40u32);
	let t6: R<1> = R([vaddq_u32(x15[0], t5[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = x0 + cat_w(t7, Z1);
	x16 = lda_u32(t8, live);
	x17 = x16;
	x18 = R([vaddq_u32(x15[0], t5[0])]);
	let t9 = splat(18446744073709551612u64 as u32);
	x19 = R([vandq_u32(x18[0], t9[0])]);
	let t10 = splat(4u32);
	x20 = R([vmulq_u32(x17[0], t10[0])]);
	x21 = R([vaddq_u32(x19[0], x20[0])]);
	x22 = x6;
	x23 = R([vmulq_u32(x22[0], t10[0])]);
	x24 = R([vaddq_u32(x21[0], x23[0])]);
	let t11: R<1> = R([x24[0]]);
	let t12 = x0 + cat_w(t11, Z1);
	x25 = lda_u32(t12, live);
	res = x25;
	return res;
}

/// `sk_group_steps`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibabe63f1d019ea4c(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: *const u8, x3: u32, mut x4: R<1>, x5: u32, x6: u32, arg8: *const u8) -> R<1> {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x8, mut x11, mut x13, mut x12_0, mut x14_0, mut x12_4, mut x14_4] = [Z1; 7];
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	let t0 = Z1;
	x8 = t0;
	x9 = 0u32;
	loop {
		if !(x9 < x1) { break; }
		x10 = x5.wrapping_add(x9);
		let t1 = iota(x10);
		let t2 = splat(x1);
		let t3: R<1> = R([vcltq_u32(t1[0], t2[0])]);
		let mut t4 = Z1;
		let t5: R<1> = R([vmvnq_u32(t3[0])]);
		if any(&t3) {
			let mut t6: R<1>;
			if all(&t3) {
				let t7 = (x0 as *const u32).add(x10 as usize);
				t6 = R([vld1q_u32(t7.add(0))]);
			} else {
				let t8 = ix_on(t3, t1);
				let t9 = x0 as *const u32;
				let mut t10 = Z1;
				let t11 = words1(t8);
				t10 = ldj_u32(|j| t9.add(t11[j] as usize) as *const u8);
				t6 = t10;
			}
			t4 = R([vbslq_u32(t3[0], t6[0], t4[0])]);
		}
		{
			t4 = R([vbslq_u32(t5[0], t0[0], t4[0])]);
		}
		x11 = t4;
		let t12: R<1> = R([vcneq_u32(x11[0], t0[0])]);
		let mut t13 = Z1;
		let t14: R<1> = R([vmvnq_u32(t12[0])]);
		{
			let t15 = iota(x10.wrapping_add(1u32));
			t13 = R([vbslq_u32(t12[0], t15[0], t13[0])]);
		}
		{
			t13 = R([vbslq_u32(t14[0], t0[0], t13[0])]);
		}
		let t16 = i16fe01d6e29a032a(l, lid0, t13, x5, x6, arg8);
		let t17 = iota(0u32);
		x12_0 = ld_u32((t16.as_ptr() as *const u8) as *const u8, t17, 8);
		x12_4 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(4) as *const u8, t17, 8);
		let t18: R<1> = R([vcneq_u32(x12_0[0], t0[0])]);
		let mut t19 = Z1;
		let t20: R<1> = R([vmvnq_u32(t18[0])]);
		{
			let t21 = splat(1u32);
			let t22: R<1> = R([vsubq_u32(x12_0[0], t21[0])]);
			t19 = R([vbslq_u32(t18[0], t22[0], t19[0])]);
		}
		{
			t19 = R([vbslq_u32(t20[0], x8[0], t19[0])]);
		}
		x13 = t19;
		let t23: R<1> = R([vcneq_u32(x11[0], t0[0])]);
		let mut t24 = Z1;
		let t25: R<1> = R([vmvnq_u32(t23[0])]);
		if any(&t23) {
			let t26: R<1> = R([vsubq_u32(t1[0], x13[0])]);
			let t27: R<1>;
			let t28 = bits(&t23);
			if t28.count_ones() <= 2 {
				let t29 = core::mem::transmute::<R<1>, [u32; 16]>(t26);
				let mut t30 = [0u32; 16];
				let mut t31 = t28;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = ib74f182592f6f703(l, lid0, splat(u32::MAX), (t29[j] as usize).wrapping_mul(1) as u64);
					t30[j] = t32;
				}
				t27 = core::mem::transmute::<[u32; 16], R<1>>(t30);
			} else {
				let t33 = cat_w(lo(t26), Z1);
				t27 = i90dca857219f549d(l, lid0, t23, t33);
			}
			let t34: R<1>;
			let t35 = bits(&t23);
			if t35.count_ones() <= 2 {
				let t36 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
				let mut t37 = [0u32; 16];
				let mut t38 = t35;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = ib74f182592f6f703(l, lid0, splat(u32::MAX), (t36[j] as usize).wrapping_mul(1) as u64);
					t37[j] = t39;
				}
				t34 = core::mem::transmute::<[u32; 16], R<1>>(t37);
			} else {
				let t40 = cat_w(lo(x11), Z1);
				t34 = i90dca857219f549d(l, lid0, t23, t40);
			}
			let t41: R<1> = R([vaddq_u32(t27[0], t34[0])]);
			t24 = R([vbslq_u32(t23[0], t41[0], t24[0])]);
		}
		{
			t24 = R([vbslq_u32(t25[0], t0[0], t24[0])]);
		}
		let t42 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), t24, x5, x6, arg8);
		x14_0 = ld_u32((t42.as_ptr() as *const u8) as *const u8, t17, 8);
		x14_4 = ld_u32((t42.as_ptr() as *const u8).wrapping_add(4) as *const u8, t17, 8);
		let t43: R<1> = R([vcneq_u32(x11[0], t0[0])]);
		let t44: R<1> = R([vandq_u32(vdupq_n_u32(if x2 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t43[0])]);
		{
			let t45 = splat(x3);
			let t46: R<1> = R([vaddq_u32(t45[0], x4[0])]);
			let t47: R<1> = R([vaddq_u32(t46[0], x14_0[0])]);
			let t48: R<1> = R([vsubq_u32(t1[0], x13[0])]);
			let t49: R<1>;
			let t50 = bits(&t44);
			if t50.count_ones() <= 2 {
				let t51 = core::mem::transmute::<R<1>, [u32; 16]>(t47);
				let t52 = core::mem::transmute::<R<1>, [u32; 16]>(t48);
				let mut t53 = [0u32; 16];
				let mut t54 = t50;
				while t54 != 0 {
					let j = t54.trailing_zeros() as usize;
					t54 &= t54 - 1;
					let t55 = ic5de1b2bef998174(l, lid0, x2, t51[j], (t52[j] as usize).wrapping_mul(1) as u64);
					t53[j] = t55;
				}
				t49 = core::mem::transmute::<[u32; 16], R<1>>(t53);
			} else {
				let t56 = cat_w(lo(t48), Z1);
				t49 = iea1ff49f07fdfdc2(l, lid0, t44, x2, t47, t56);
			}
			let t57: R<1>;
			let t58 = bits(&t44);
			if t58.count_ones() <= 2 {
				let t59 = core::mem::transmute::<R<1>, [u32; 16]>(t49);
				let t60 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
				let mut t61 = [0u32; 16];
				let mut t62 = t58;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63 = ic5de1b2bef998174(l, lid0, x2, t59[j], (t60[j] as usize).wrapping_mul(1) as u64);
					t61[j] = t63;
				}
				t57 = core::mem::transmute::<[u32; 16], R<1>>(t61);
			} else {
				let t64 = cat_w(lo(x11), Z1);
				t57 = iea1ff49f07fdfdc2(l, lid0, t44, x2, t49, t64);
			}
		}
		x4 = R([vaddq_u32(x4[0], x14_4[0])]);
		let t65: R<1> = R([vcneq_u32(x12_4[0], t0[0])]);
		if any(&t65) {
			let t66 = splat(1u32);
			x8 = R([vsubq_u32(x12_4[0], t66[0])]);
		}
		x9 = x9.wrapping_add(x6);
	}
	res = x4;
	return res;
}

/// `ord_a0`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb116806632ad0f2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(108usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(120usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(132usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = iedb8ce0982f937db(l, lid0, live, a0);
	let t1: u32;
	if (((t0).checked_rem(2u32).unwrap_or(0)) == (0u32)) {
		t1 = a1;
	} else {
		t1 = a2;
	}
	res = t1;
	return res;
}

/// `wave_gate_lowest_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb1353e84546f949(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let mut t0: bool = (x6.wrapping_add(352usize) as *const u32).read_unaligned() != 0u32;
	if t0 {
		t0 = (x6.wrapping_add(356usize) as *const u32).read_unaligned() == 0u32;
	}
	let mut t1: bool = t0;
	if t1 {
		t1 = (x6.wrapping_add(364usize) as *const u32).read_unaligned() == 1u32;
	}
	x7 = t1;
	let mut t2: bool = (x2 as *const u32).read_unaligned() == 4u32;
	if t2 {
		t2 = x7;
	}
	let t3: u32;
	if t2 {
		t3 = i95883d5f5c3defea(l, lid0, live, x6);
	} else {
		t3 = 0u32;
	}
	res = t3;
	return res;
}

/// `rr_entry`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb1ab5256856a476(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 36], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	let t1 = id00e45be9b52b4ff(l, lid0, live, t0, &mut (*((*x0)[5..].as_mut_ptr() as *mut [R<2>; 31])), x1);
	let t2 = splat(4u32);
	let t3: R<1> = R([vmulq_u32(t2[0], t1[0])]);
	let t4 = splat(336u32);
	let t5: R<1> = R([vaddq_u32(t4[0], t3[0])]);
	let t6: R<1> = R([t5[0]]);
	let t7 = (*x0)[3] + cat_w(t6, Z1);
	res = lda_u32(t7, live);
	return res;
}

/// `ch_is_agg`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb1f684c5def415d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<1>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(a0 as usize as u64);
	let t1 = splat(a1);
	let t2 = splat(4u32);
	let t3 = i35c2d45e0abb7129(l, lid0, live, t0, t1, x2, t2);
	let t4 = i3101405974d17494(l, lid0, live, x1, 28u32);
	res = eq64(t3, t4);
	return res;
}

/// `ic_runs`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb3056cac68f2731(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(56u32);
	let t1 = i9b1c3f4b861184ea(l, lid0, live, x0, t0, 8u32);
	let t2: R<1> = R([t1[0]]);
	res = x0 + cat_w(t2, Z1);
	return res;
}

/// `n_add`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb398414e703c345(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(4usize) as *const u32).read_unaligned();
	return res;
}

/// `clif_f16_start`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb63414ee8087003(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i6fc9e7a31181365f(l, lid0, live, x0, x1, x2);
	let t1 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t2 = lda_u32(t1, live);
	res = idac1e0f63776b4cc(l, lid0, live, t0, t2);
	return res;
}

/// `rec_b`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb7674d75d83d8a0(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t1, 192);
	let t3 = splat(2u32);
	let t4: R<1> = R([vmulq_u32(t3[0], x1[0])]);
	let t5: R<1> = R([vaddq_u32(t4[0], x2[0])]);
	let t6 = ix_on(live, t0);
	let t7 = ld_u32(x0b.wrapping_add(92u64 as usize) as *const u8, t6, 192);
	let t8: R<1> = R([vmulq_u32(t5[0], t7[0])]);
	let t9: R<1> = R([vaddq_u32(t8[0], x3[0])]);
	let t10 = splat(64u32);
	let t11: R<1> = R([vmulq_u32(t9[0], t10[0])]);
	res = R([vaddq_u32(t2[0], t11[0])]);
	return res;
}

