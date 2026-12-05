//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `po_walk`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ddd64cf5e917ce1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, mut x2: R<2>, x3: R<1>, x4: &mut R<2>, x5: &mut R<1>, x6: *const u8, x7: bool, x8: &mut R<1>) -> R<1> {
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x28: u32 = 0;
	let mut x33: u32 = 0;
	let [mut x9, mut x13, mut x14, mut x17, mut x19, mut x21, mut x23, mut x24, mut x27, mut x29, mut x30, mut x31, mut x32, mut x22_40, mut x22_44] = [Z1; 15];
	let [mut x10, mut x11, mut x12, mut x15, mut x22_0, mut x22_8, mut x22_16, mut x22_24, mut x22_32] = [Z2; 9];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	x9 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t1, 64);
	let t2 = splat64(0u64);
	x10 = t2;
	x11 = splat64(65536u64);
	x12 = t2;
	let t3 = Z1;
	x13 = t3;
	x14 = t3;
	let t4 = ix_on(live, t0);
	let t5 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t4, 64);
	let t6 = splat(64u32);
	let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
	let mut t8 = Z2;
	let t9: R<1> = R([vandq_u32(live[0], t7[0])]);
	let t10: R<1> = R([vbicq_u32(live[0], t7[0])]);
	{
		let t11 = splat64(18446744073709551615u64);
		t8 = R(core::array::from_fn(|r| vbslq_u32(t9[0], t11[r], t8[r])));
	}
	if any(&t10) {
		let t12 = ix_on(t10, t0);
		let t13 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t12, 64);
		let t14: R<1> = R([t13[0]]);
		let t15 = shlv64(splat64(1u64), t14);
		let t16 = t15 - splat64(1u64);
		t8 = R(core::array::from_fn(|r| vbslq_u32(t10[0], t16[r], t8[r])));
	}
	x15 = t8;
	if x7 {
		x16 = 0u32;
		loop {
			if !(x16 < 64u32) { break; }
			let t17 = splat(88u32);
			let t18: R<1> = R([vaddq_u32(x9[0], t17[0])]);
			let t19 = splat(x16);
			let t20: R<1> = R([vaddq_u32(t18[0], t19[0])]);
			let t21 = splat(0u8 as u32);
			let t22 = words1(t20);
			stj_u8(live, t21, |j| (x6 as *mut u8).add(t22[j] as usize * 1));
			let t23 = splat(152u32);
			let t24: R<1> = R([vaddq_u32(x9[0], t23[0])]);
			let t25 = splat(4u32.wrapping_mul(x16));
			let t26: R<1> = R([vaddq_u32(t24[0], t25[0])]);
			let t27 = words1(t26);
			stj_u32(live, t3, |j| (x6 as *mut u8).add(t27[j] as usize * 1));
			let t28 = x16;
			x16 = x16.wrapping_add(1u32);
		}
	}
	let mut t29 = live;
	loop {
		let t30 = ne64(x2, x15);
		t29 = R([vandq_u32(t29[0], t30[0])]);
		if !any(&t29) { break; }
		let mut t31 = Z1;
		x17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x18 = 0u32;
		let mut t32 = t29;
		loop {
			let t33 = ix_on(t32, t0);
			let t34 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t33, 64);
			let t35 = splat(x18);
			let t36: R<1> = R([vcltq_u32(t35[0], t34[0])]);
			t32 = R([vandq_u32(t32[0], t36[0])]);
			if !any(&t32) { break; }
			let mut t37 = Z1;
			let t38 = shr64(x2, (x18 as u64) as u32);
			let t39 = splat(1u32);
			let t40: R<1> = R([vandq_u32(t38[0], t39[0])]);
			let t41 = ne64(cat_w(t40, Z1), splat64(0u64));
			let t42: R<1> = R([vandq_u32(t32[0], t41[0])]);
			if any(&t42) {
				t37 = R([vorrq_u32(t37[0], t42[0])]);
			}
			let t43: R<1> = R([vbicq_u32(vandq_u32(t32[0], live[0]), t37[0])]);
			if any(&t43) {
				let t44 = splat(x18);
				let t45 = i29fae1f0b2d2139a(l, lid0, t43, x0, x1b, x1i, t44, x2, &mut x19);
				let t46: R<1> = R([vceqq_u32(x19[0], t3[0])]);
				let t47: R<1> = R([vbicq_u32(t43[0], t46[0])]);
				let mut t48: R<1> = t46;
				if any(&t47) {
					let t49 = splat(x18);
					let t50 = i13efe7c061d4d514(l, lid0, t47, x0, x1b, x1i, t49, x2);
					let t51: R<1> = R([vmvnq_u32(t50[0])]);
					t48 = R([vbslq_u32(t47[0], t51[0], t48[0])]);
				}
				let t52: R<1> = R([vandq_u32(t43[0], t48[0])]);
				if any(&t52) {
					t37 = R([vorrq_u32(t37[0], t52[0])]);
				}
				let t53: R<1> = R([vbicq_u32(vandq_u32(t43[0], live[0]), t37[0])]);
				if any(&t53) {
					let t54 = splat(x18);
					let t55 = i81183a5f34f44bef(l, lid0, t53, x0, x1b, x1i, t54, x2);
					let t56 = iota(0u32);
					let t57 = ix_on(t53, t56);
					let t58 = ld_u32((t55.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t57, 48);
					let t59: R<1> = R([vceqq_u32(t58[0], t3[0])]);
					let t60: R<1> = R([vandq_u32(t53[0], t59[0])]);
					{
						let t61 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t60[0], t61[0], res[0])]);
						live = R([vbicq_u32(live[0], t60[0])]);
					}
					let t62: R<1> = R([vbicq_u32(vandq_u32(t53[0], live[0]), t37[0])]);
					if any(&t62) {
						let t63: R<2>;
						let t64 = bits(&t62);
						if t64.count_ones() <= 2 {
							let t65 = core::mem::transmute::<R<2>, [u32; 16]>(x10);
							let t66 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
							let mut t67 = [0u32; 16];
							let mut t68 = t64;
							while t68 != 0 {
								let j = t68.trailing_zeros() as usize;
								t68 &= t68 - 1;
								let t69: *const u8 = ((t55.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
								let t70 = if970ca69a8884664(l, lid0, splat(u32::MAX), t69, (t65[8 + j] as u64) << 32 | t65[j] as u64, (t66[8 + j] as u64) << 32 | t66[j] as u64);
								let t71: u64 = t70;
								t67[j] = t71 as u32;
								t67[8 + j] = (t71 >> 32) as u32;
							}
							t63 = core::mem::transmute::<[u32; 16], R<2>>(t67);
						} else {
							t63 = i85081aa5721dca26(l, lid0, t62, t55.as_ptr() as *const u8, 0u32, x10, x11);
						}
						x10 = R(core::array::from_fn(|r| vbslq_u32(t62[0], t63[r], x10[r])));
						let t72 = ix_on(t62, t56);
						let t73 = ld_u64((t55.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t72, 48);
						let t74: R<2>;
						let t75 = bits(&t62);
						if t75.count_ones() <= 2 {
							let t76 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
							let t77 = core::mem::transmute::<R<2>, [u32; 16]>(t73);
							let mut t78 = [0u32; 16];
							let mut t79 = t75;
							while t79 != 0 {
								let j = t79.trailing_zeros() as usize;
								t79 &= t79 - 1;
								let t80 = ib808d7228f9513aa(l, lid0, splat(u32::MAX), (t76[8 + j] as u64) << 32 | t76[j] as u64, (t77[8 + j] as u64) << 32 | t77[j] as u64);
								let t81: u64 = t80;
								t78[j] = t81 as u32;
								t78[8 + j] = (t81 >> 32) as u32;
							}
							t74 = core::mem::transmute::<[u32; 16], R<2>>(t78);
						} else {
							t74 = i20b42e3bc53d17de(l, lid0, t62, x11, t73);
						}
						x11 = R(core::array::from_fn(|r| vbslq_u32(t62[0], t74[r], x11[r])));
						if x7 {
							let t82 = ix_on(t62, t56);
							let t83 = ld_u32((t55.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t82, 48);
							let t84: R<1> = R([vandq_u32(t83[0], vdupq_n_u32(255))]);
							let t85 = splat(88u32);
							let t86: R<1> = R([vaddq_u32(x9[0], t85[0])]);
							let t87 = splat(x18);
							let t88: R<1> = R([vaddq_u32(t86[0], t87[0])]);
							let t89 = words1(t88);
							stj_u8(t62, t84, |j| (x6 as *mut u8).add(t89[j] as usize * 1));
							let t90 = ix_on(t62, t56);
							let t91 = ld_u64((t55.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t90, 48);
							let t92 = lt64(splat64(4294967295u64), t91);
							let mut t93 = Z1;
							let t94: R<1> = R([vandq_u32(t62[0], t92[0])]);
							let t95: R<1> = R([vbicq_u32(t62[0], t92[0])]);
							{
								let t96 = splat(4294967295u32);
								t93 = R([vbslq_u32(t94[0], t96[0], t93[0])]);
							}
							if any(&t95) {
								let t97 = ix_on(t95, t56);
								let t98 = ld_u64((t55.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t97, 48);
								let t99: R<1> = R([t98[0]]);
								t93 = R([vbslq_u32(t95[0], t99[0], t93[0])]);
							}
							let t100 = splat(152u32);
							let t101: R<1> = R([vaddq_u32(x9[0], t100[0])]);
							let t102 = splat(4u32.wrapping_mul(x18));
							let t103: R<1> = R([vaddq_u32(t101[0], t102[0])]);
							let t104 = words1(t103);
							stj_u32(t62, t93, |j| (x6 as *mut u8).add(t104[j] as usize * 1));
						}
						let t105 = x2 | splat64(1u64.wrapping_shl((x18 as u64) as u32));
						x2 = R(core::array::from_fn(|r| vbslq_u32(t62[0], t105[r], x2[r])));
						let t106 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x17 = R([vbslq_u32(t62[0], t106[0], x17[0])]);
					}
				}
			}
			let t107: R<1> = R([vandq_u32(t32[0], live[0])]);
			let t108 = x18;
			x18 = x18.wrapping_add(1u32);
			t32 = R([vandq_u32(t32[0], live[0])]);
		}
		let t109: R<1> = R([vbicq_u32(vandq_u32(t29[0], live[0]), t31[0])]);
		if any(&t109) {
			let t110: R<1> = R([vandq_u32(t109[0], x17[0])]);
			if any(&t110) {
				t31 = R([vorrq_u32(t31[0], t110[0])]);
			}
			let t111: R<1> = R([vbicq_u32(vandq_u32(t109[0], live[0]), t31[0])]);
			if any(&t111) {
				let t112 = splat(4294967295u32);
				x21 = t112;
				x22_0 = t2;
				x22_8 = t2;
				x22_16 = t2;
				x22_24 = t2;
				x22_32 = t2;
				x22_40 = t3;
				x22_44 = t3;
				x23 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x25 = 0u32;
				let mut t113 = t111;
				loop {
					let t114 = ix_on(t113, t0);
					let t115 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t114, 64);
					let t116 = splat(x25);
					let t117: R<1> = R([vcltq_u32(t116[0], t115[0])]);
					let t118: R<1> = R([vmvnq_u32(x24[0])]);
					let t119: R<1> = R([vandq_u32(t117[0], t118[0])]);
					t113 = R([vandq_u32(t113[0], t119[0])]);
					if !any(&t113) { break; }
					let t120 = shr64(x2, (x25 as u64) as u32);
					let t121 = splat(1u32);
					let t122: R<1> = R([vandq_u32(t120[0], t121[0])]);
					let t123 = eq64(cat_w(t122, Z1), splat64(0u64));
					let t124: R<1> = R([vandq_u32(t113[0], t123[0])]);
					let mut t125: R<1> = t123;
					if any(&t124) {
						let t126 = splat(x25);
						let t127 = i4101e55c92d2002a(l, lid0, t124, x0, x1b, x1i, t126);
						t125 = R([vbslq_u32(t124[0], t127[0], t125[0])]);
					}
					let t128: R<1> = R([vandq_u32(t113[0], t125[0])]);
					let mut t129: R<1> = t125;
					if any(&t128) {
						let t130 = splat(x25);
						let t131 = i67b29eecf24bf9e2(l, lid0, t128, x0, x1b, x1i, t130, x2);
						t129 = R([vbslq_u32(t128[0], t131[0], t129[0])]);
					}
					let t132: R<1> = R([vandq_u32(t113[0], t129[0])]);
					let mut t133: R<1> = t129;
					if any(&t132) {
						let t134 = splat(x25);
						let t135 = i13efe7c061d4d514(l, lid0, t132, x0, x1b, x1i, t134, x2);
						t133 = R([vbslq_u32(t132[0], t135[0], t133[0])]);
					}
					let t136: R<1> = R([vandq_u32(t113[0], t133[0])]);
					{
						let t137 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x24 = R([vbslq_u32(t136[0], t137[0], x24[0])]);
					}
					let t138: R<1> = R([vandq_u32(t113[0], live[0])]);
					let t139 = x25;
					x25 = x25.wrapping_add(1u32);
				}
				x26 = 0u32;
				let mut t140 = t111;
				loop {
					let t141 = splat(if x26 < 64u32 { u32::MAX } else { 0 });
					t140 = R([vandq_u32(t140[0], t141[0])]);
					if !any(&t140) { break; }
					let mut t142 = Z1;
					let t143 = splat(2u32);
					let t144: R<1> = R([vceqq_u32(x3[0], t143[0])]);
					let mut t145 = Z1;
					let t146: R<1> = R([vandq_u32(t140[0], t144[0])]);
					let t147: R<1> = R([vbicq_u32(t140[0], t144[0])]);
					if any(&t146) {
						let t148 = ix_on(t146, t0);
						let t149 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t148, 64);
						let t150 = splat(24u32);
						let t151: R<1> = R([vaddq_u32(x9[0], t150[0])]);
						let t152 = splat(x26);
						let t153: R<1> = R([vaddq_u32(t151[0], t152[0])]);
						let t154: R<1> = R([t153[0]]);
						let t155 = t149 + cat_w(t154, Z1);
						let t156 = lda_u8(t155, t146);
						t145 = R([vbslq_u32(t146[0], t156[0], t145[0])]);
					}
					{
						let t157 = splat(x26);
						t145 = R([vbslq_u32(t147[0], t157[0], t145[0])]);
					}
					x27 = t145;
					let t158 = ix_on(t140, t0);
					let t159 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t158, 64);
					let t160: R<1> = R([vcgeq_u32(x27[0], t159[0])]);
					let t161: R<1> = R([x27[0]]);
					let t162 = shrv64(x2, t161);
					let t163 = splat(1u32);
					let t164: R<1> = R([vandq_u32(t162[0], t163[0])]);
					let t165 = ne64(cat_w(t164, Z1), splat64(0u64));
					let t166: R<1> = R([vorrq_u32(t160[0], t165[0])]);
					let t167: R<1> = R([vbicq_u32(t140[0], t166[0])]);
					let mut t168: R<1> = t166;
					if any(&t167) {
						let t169 = i4101e55c92d2002a(l, lid0, t167, x0, x1b, x1i, x27);
						let t170: R<1> = R([vmvnq_u32(t169[0])]);
						t168 = R([vbslq_u32(t167[0], t170[0], t168[0])]);
					}
					let t171: R<1> = R([vbicq_u32(t140[0], t168[0])]);
					let mut t172: R<1> = t168;
					if any(&t171) {
						let t173 = i67b29eecf24bf9e2(l, lid0, t171, x0, x1b, x1i, x27, x2);
						let t174: R<1> = R([vmvnq_u32(t173[0])]);
						t172 = R([vbslq_u32(t171[0], t174[0], t172[0])]);
					}
					let t175: R<1> = R([vandq_u32(t140[0], t172[0])]);
					if any(&t175) {
						t142 = R([vorrq_u32(t142[0], t175[0])]);
					}
					let t176: R<1> = R([vbicq_u32(vandq_u32(t140[0], live[0]), t142[0])]);
					if any(&t176) {
						let t177: R<1> = R([vandq_u32(t176[0], x24[0])]);
						let mut t178: R<1> = x24;
						if any(&t177) {
							let t179 = i13efe7c061d4d514(l, lid0, t177, x0, x1b, x1i, x27, x2);
							let t180: R<1> = R([vmvnq_u32(t179[0])]);
							t178 = R([vbslq_u32(t177[0], t180[0], t178[0])]);
						}
						let t181: R<1> = R([vandq_u32(t176[0], t178[0])]);
						if any(&t181) {
							t142 = R([vorrq_u32(t142[0], t181[0])]);
						}
						let t182: R<1> = R([vbicq_u32(vandq_u32(t176[0], live[0]), t142[0])]);
						if any(&t182) {
							let t183 = i81183a5f34f44bef(l, lid0, t182, x0, x1b, x1i, x27, x2);
							let t184 = iota(0u32);
							let t185 = ix_on(t182, t184);
							let t186 = ld_u32((t183.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t185, 48);
							let t187: R<1> = R([vceqq_u32(t186[0], t3[0])]);
							let t188: R<1> = R([vandq_u32(t182[0], t187[0])]);
							{
								let t189 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								res = R([vbslq_u32(t188[0], t189[0], res[0])]);
								live = R([vbicq_u32(live[0], t188[0])]);
							}
							let t190: R<1> = R([vbicq_u32(vandq_u32(t182[0], live[0]), t142[0])]);
							if any(&t190) {
								let t191 = i29fae1f0b2d2139a(l, lid0, t190, x0, x1b, x1i, x27, x2, &mut x29);
								x30 = R([vcneq_u32(t191[0], t3[0])]);
								let t192: R<1> = R([vceqq_u32(x21[0], t112[0])]);
								let mut t193 = Z1;
								let t194: R<1> = R([vandq_u32(t190[0], t192[0])]);
								let t195: R<1> = R([vbicq_u32(t190[0], t192[0])]);
								{
									let t196 = splat(1i32 as u32);
									t193 = R([vbslq_u32(t194[0], t196[0], t193[0])]);
								}
								if any(&t195) {
									let t197: R<1> = R([vcneq_u32(x3[0], t163[0])]);
									let mut t198 = Z1;
									let t199: R<1> = R([vandq_u32(t195[0], t197[0])]);
									let t200: R<1> = R([vbicq_u32(t195[0], t197[0])]);
									{
										let t201 = splat(0i32 as u32);
										t198 = R([vbslq_u32(t199[0], t201[0], t198[0])]);
									}
									if any(&t200) {
										let t202: R<1> = R([vmvnq_u32(x23[0])]);
										let t203: R<1> = R([vandq_u32(x30[0], t202[0])]);
										let t204: R<1> = R([vbicq_u32(t200[0], t203[0])]);
										let mut t205: R<1> = t203;
										if any(&t204) {
											let t206: R<1> = R([vshrq_n_u32::<31>(x30[0])]);
											let t207: R<1> = R([vshrq_n_u32::<31>(x23[0])]);
											let t208: R<1> = R([vceqq_u32(t206[0], t207[0])]);
											let t209: R<1> = R([vandq_u32(t204[0], t208[0])]);
											let mut t210: R<1> = t208;
											if any(&t209) {
												let t211: R<2>;
												let t212 = bits(&t209);
												if t212.count_ones() <= 2 {
													let mut t213 = [0u32; 16];
													let mut t214 = t212;
													while t214 != 0 {
														let j = t214.trailing_zeros() as usize;
														t214 &= t214 - 1;
														let t215: *const u8 = ((t183.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
														let t216 = icdd56873006fd63e(l, lid0, splat(u32::MAX), t215);
														let t217: u64 = t216;
														t213[j] = t217 as u32;
														t213[8 + j] = (t217 >> 32) as u32;
													}
													t211 = core::mem::transmute::<[u32; 16], R<2>>(t213);
												} else {
													t211 = i8514cd365766357c(l, lid0, t209, t183.as_ptr() as *const u8, 0u32);
												}
												let mut t218 = [[0u8; 48]; 8];
												let t219 = core::mem::transmute::<R<2>, [u32; 16]>(x22_0);
												let t220 = core::mem::transmute::<R<2>, [u32; 16]>(x22_8);
												let t221 = core::mem::transmute::<R<2>, [u32; 16]>(x22_16);
												let t222 = core::mem::transmute::<R<2>, [u32; 16]>(x22_24);
												let t223 = core::mem::transmute::<R<2>, [u32; 16]>(x22_32);
												let t224 = core::mem::transmute::<R<1>, [u32; 8]>(x22_40);
												let t225 = core::mem::transmute::<R<1>, [u32; 8]>(x22_44);
												for j in 0..8 { (t218[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t219[8 + j] as u64) << 32 | t219[j] as u64); (t218[j].as_mut_ptr().add(8) as *mut u64).write_unaligned((t220[8 + j] as u64) << 32 | t220[j] as u64); (t218[j].as_mut_ptr().add(16) as *mut u64).write_unaligned((t221[8 + j] as u64) << 32 | t221[j] as u64); (t218[j].as_mut_ptr().add(24) as *mut u64).write_unaligned((t222[8 + j] as u64) << 32 | t222[j] as u64); (t218[j].as_mut_ptr().add(32) as *mut u64).write_unaligned((t223[8 + j] as u64) << 32 | t223[j] as u64); (t218[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t224[j]); (t218[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t225[j]); }
												let t226: R<2>;
												let t227 = bits(&t209);
												if t227.count_ones() <= 2 {
													let mut t228 = [0u32; 16];
													let mut t229 = t227;
													while t229 != 0 {
														let j = t229.trailing_zeros() as usize;
														t229 &= t229 - 1;
														let t230: *const u8 = ((t218.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
														let t231 = icdd56873006fd63e(l, lid0, splat(u32::MAX), t230);
														let t232: u64 = t231;
														t228[j] = t232 as u32;
														t228[8 + j] = (t232 >> 32) as u32;
													}
													t226 = core::mem::transmute::<[u32; 16], R<2>>(t228);
												} else {
													t226 = i8514cd365766357c(l, lid0, t209, t218.as_ptr() as *const u8, 0u32);
												}
												let t233 = lt64(t211, t226);
												t210 = R([vbslq_u32(t209[0], t233[0], t210[0])]);
											}
											t205 = R([vbslq_u32(t204[0], t210[0], t205[0])]);
										}
										let t234: R<1> = R([vshrq_n_u32::<31>(t205[0])]);
										t198 = R([vbslq_u32(t200[0], t234[0], t198[0])]);
									}
									t193 = R([vbslq_u32(t195[0], t198[0], t193[0])]);
								}
								x31 = R([vtstq_u32(t193[0], t193[0])]);
								let t235: R<1> = R([vandq_u32(t190[0], x31[0])]);
								if any(&t235) {
									x21 = R([vbslq_u32(t235[0], x27[0], x21[0])]);
									let t236 = ix_on(t235, t184);
									let t237 = ld_u64((t183.as_ptr() as *const u8) as *const u8, t236, 48);
									x22_0 = R(core::array::from_fn(|r| vbslq_u32(t235[0], t237[r], x22_0[r])));
									let t238 = ix_on(t235, t184);
									let t239 = ld_u64((t183.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t238, 48);
									x22_8 = R(core::array::from_fn(|r| vbslq_u32(t235[0], t239[r], x22_8[r])));
									let t240 = ix_on(t235, t184);
									let t241 = ld_u64((t183.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t240, 48);
									x22_16 = R(core::array::from_fn(|r| vbslq_u32(t235[0], t241[r], x22_16[r])));
									let t242 = ix_on(t235, t184);
									let t243 = ld_u64((t183.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t242, 48);
									x22_24 = R(core::array::from_fn(|r| vbslq_u32(t235[0], t243[r], x22_24[r])));
									let t244 = ix_on(t235, t184);
									let t245 = ld_u64((t183.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t244, 48);
									x22_32 = R(core::array::from_fn(|r| vbslq_u32(t235[0], t245[r], x22_32[r])));
									let t246 = ix_on(t235, t184);
									let t247 = ld_u32((t183.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t246, 48);
									x22_40 = R([vbslq_u32(t235[0], t247[0], x22_40[0])]);
									let t248 = ix_on(t235, t184);
									let t249 = ld_u32((t183.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t248, 48);
									x22_44 = R([vbslq_u32(t235[0], t249[0], x22_44[0])]);
									x23 = R([vbslq_u32(t235[0], x30[0], x23[0])]);
								}
							}
						}
					}
					let t250: R<1> = R([vandq_u32(t140[0], live[0])]);
					let t251 = x26;
					x26 = x26.wrapping_add(1u32);
					t140 = R([vandq_u32(t140[0], live[0])]);
				}
				let t252: R<1> = R([vbicq_u32(vandq_u32(t111[0], live[0]), t31[0])]);
				if any(&t252) {
					let t253: R<1> = R([vceqq_u32(x21[0], t112[0])]);
					let t254: R<1> = R([vandq_u32(t252[0], t253[0])]);
					{
						let t255 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t254[0], t255[0], res[0])]);
						live = R([vbicq_u32(live[0], t254[0])]);
					}
					let t256: R<1> = R([vbicq_u32(vandq_u32(t252[0], live[0]), t31[0])]);
					if any(&t256) {
						let t257: R<1> = R([vmvnq_u32(x23[0])]);
						let t258: R<1> = R([vandq_u32(t256[0], t257[0])]);
						{
							let t259 = x14;
							x14 = R([vsubq_u32(x14[0], t258[0])]);
						}
						let mut t260 = [[0u8; 48]; 8];
						let t261 = core::mem::transmute::<R<2>, [u32; 16]>(x22_0);
						let t262 = core::mem::transmute::<R<2>, [u32; 16]>(x22_8);
						let t263 = core::mem::transmute::<R<2>, [u32; 16]>(x22_16);
						let t264 = core::mem::transmute::<R<2>, [u32; 16]>(x22_24);
						let t265 = core::mem::transmute::<R<2>, [u32; 16]>(x22_32);
						let t266 = core::mem::transmute::<R<1>, [u32; 8]>(x22_40);
						let t267 = core::mem::transmute::<R<1>, [u32; 8]>(x22_44);
						for j in 0..8 { (t260[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t261[8 + j] as u64) << 32 | t261[j] as u64); (t260[j].as_mut_ptr().add(8) as *mut u64).write_unaligned((t262[8 + j] as u64) << 32 | t262[j] as u64); (t260[j].as_mut_ptr().add(16) as *mut u64).write_unaligned((t263[8 + j] as u64) << 32 | t263[j] as u64); (t260[j].as_mut_ptr().add(24) as *mut u64).write_unaligned((t264[8 + j] as u64) << 32 | t264[j] as u64); (t260[j].as_mut_ptr().add(32) as *mut u64).write_unaligned((t265[8 + j] as u64) << 32 | t265[j] as u64); (t260[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t266[j]); (t260[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t267[j]); }
						let t268: R<2>;
						let t269 = bits(&t256);
						if t269.count_ones() <= 2 {
							let t270 = core::mem::transmute::<R<2>, [u32; 16]>(x10);
							let t271 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
							let mut t272 = [0u32; 16];
							let mut t273 = t269;
							while t273 != 0 {
								let j = t273.trailing_zeros() as usize;
								t273 &= t273 - 1;
								let t274: *const u8 = ((t260.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
								let t275 = if970ca69a8884664(l, lid0, splat(u32::MAX), t274, (t270[8 + j] as u64) << 32 | t270[j] as u64, (t271[8 + j] as u64) << 32 | t271[j] as u64);
								let t276: u64 = t275;
								t272[j] = t276 as u32;
								t272[8 + j] = (t276 >> 32) as u32;
							}
							t268 = core::mem::transmute::<[u32; 16], R<2>>(t272);
						} else {
							t268 = i85081aa5721dca26(l, lid0, t256, t260.as_ptr() as *const u8, 0u32, x10, x11);
						}
						x10 = R(core::array::from_fn(|r| vbslq_u32(t256[0], t268[r], x10[r])));
						let t277: R<2>;
						let t278 = bits(&t256);
						if t278.count_ones() <= 2 {
							let t279 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
							let t280 = core::mem::transmute::<R<2>, [u32; 16]>(x22_8);
							let mut t281 = [0u32; 16];
							let mut t282 = t278;
							while t282 != 0 {
								let j = t282.trailing_zeros() as usize;
								t282 &= t282 - 1;
								let t283 = ib808d7228f9513aa(l, lid0, splat(u32::MAX), (t279[8 + j] as u64) << 32 | t279[j] as u64, (t280[8 + j] as u64) << 32 | t280[j] as u64);
								let t284: u64 = t283;
								t281[j] = t284 as u32;
								t281[8 + j] = (t284 >> 32) as u32;
							}
							t277 = core::mem::transmute::<[u32; 16], R<2>>(t281);
						} else {
							t277 = i20b42e3bc53d17de(l, lid0, t256, x11, x22_8);
						}
						x11 = R(core::array::from_fn(|r| vbslq_u32(t256[0], t277[r], x11[r])));
						if x7 {
							let t285: R<1> = R([vandq_u32(x22_40[0], vdupq_n_u32(255))]);
							let t286 = splat(88u32);
							let t287: R<1> = R([vaddq_u32(x9[0], t286[0])]);
							let t288: R<1> = R([vaddq_u32(t287[0], x21[0])]);
							let t289 = words1(t288);
							stj_u8(t256, t285, |j| (x6 as *mut u8).add(t289[j] as usize * 1));
							let t290 = lt64(splat64(4294967295u64), x22_24);
							let mut t291 = Z1;
							let t292: R<1> = R([vandq_u32(t256[0], t290[0])]);
							let t293: R<1> = R([vbicq_u32(t256[0], t290[0])]);
							{
								t291 = R([vbslq_u32(t292[0], t112[0], t291[0])]);
							}
							{
								let t294: R<1> = R([x22_24[0]]);
								t291 = R([vbslq_u32(t293[0], t294[0], t291[0])]);
							}
							let t295 = splat(152u32);
							let t296: R<1> = R([vaddq_u32(x9[0], t295[0])]);
							let t297 = splat(4u32);
							let t298: R<1> = R([vmulq_u32(t297[0], x21[0])]);
							let t299: R<1> = R([vaddq_u32(t296[0], t298[0])]);
							let t300 = words1(t299);
							stj_u32(t256, t291, |j| (x6 as *mut u8).add(t300[j] as usize * 1));
							let t301: R<1> = R([vandq_u32(x21[0], vdupq_n_u32(255))]);
							let t302 = splat(24u32);
							let t303: R<1> = R([vaddq_u32(x9[0], t302[0])]);
							let t304: R<1> = R([vaddq_u32(t303[0], x13[0])]);
							let t305 = words1(t304);
							stj_u8(t256, t301, |j| (x6 as *mut u8).add(t305[j] as usize * 1));
						}
						let t306: R<1> = R([x21[0]]);
						let t307 = shlv64(splat64(1u64), t306);
						let t308 = x12 | t307;
						x12 = R(core::array::from_fn(|r| vbslq_u32(t256[0], t308[r], x12[r])));
						let t309: R<1> = R([x21[0]]);
						let t310 = shlv64(splat64(1u64), t309);
						let t311 = x2 | t310;
						x2 = R(core::array::from_fn(|r| vbslq_u32(t256[0], t311[r], x2[r])));
						let t312 = x13;
						x13 = R([vsubq_u32(x13[0], t256[0])]);
					}
				}
			}
		}
		t29 = R([vandq_u32(t29[0], live[0])]);
	}
	if any(&live) {
		if x7 {
			x32 = R([vbslq_u32(live[0], x13[0], x32[0])]);
			x33 = 0u32;
			loop {
				if !(x33 < 64u32) { break; }
				let t313 = shr64(x12, (x33 as u64) as u32);
				let t314 = splat(1u32);
				let t315: R<1> = R([vandq_u32(t313[0], t314[0])]);
				let t316 = eq64(cat_w(t315, Z1), splat64(0u64));
				let t317: R<1> = R([vandq_u32(live[0], t316[0])]);
				{
					let t318 = splat(24u32);
					let t319: R<1> = R([vaddq_u32(x9[0], t318[0])]);
					let t320: R<1> = R([vaddq_u32(t319[0], x32[0])]);
					let t321 = splat((x33 as u8) as u32);
					let t322 = words1(t320);
					stj_u8(t317, t321, |j| (x6 as *mut u8).add(t322[j] as usize * 1));
					let t323 = x32;
					x32 = R([vsubq_u32(x32[0], t317[0])]);
				}
				let t324 = x33;
				x33 = x33.wrapping_add(1u32);
			}
		}
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], x10[r], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0].0[r])));
		(*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x14[0], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0].0[0])]);
		(*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x13[0], (*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0])]);
		let t325 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t325[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `src_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5de907d9de5c3174(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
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
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(t6);
			let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t12 = [0u32; 16];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 16], R<2>>(t12);
		} else {
			t7 = ida10d64194e4ab8c(l, lid0, t4, t6, x1, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t4[0], t7[r], res[r])));
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t16 = id475c174eb8b33b3(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], x4[0])]);
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 312);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t22, 312);
			let t24 = if51983b66f5be3e4(l, lid0, t18, t21, t23, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t24[r], t17[r])));
		}
		if any(&t19) {
			let t25 = i40203ab05b57a920(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t19[0], t25[r], t17[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `intern_hash_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e0ae8cd6d6e8ce2(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6_16: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6_16 = (x2.wrapping_add(16) as *const u64).read_unaligned();
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i0d692dfd4793cfb8(l, lid0, live, t0.wrapping_add(x6_16 as usize), 24u64);
	return res;
}

/// `runs_claim`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e3ec8b09dba24e5(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let [mut x2, mut x3] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(332u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(336u64);
	x3 = i71bb1b75f391f696(l, lid0, live, t1, x1);
	let t2: R<1> = R([vaddq_u32(x3[0], x1[0])]);
	let t3: R<1> = R([vcgtq_u32(t2[0], x2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = x0 + splat64(340u64);
		let t6: R<1> = R([vaddq_u32(x3[0], x1[0])]);
		let t7: R<1> = R([vcgtq_u32(x3[0], x2[0])]);
		let mut t8 = Z1;
		let t9: R<1> = R([vandq_u32(t4[0], t7[0])]);
		let t10: R<1> = R([vbicq_u32(t4[0], t7[0])]);
		{
			t8 = R([vbslq_u32(t9[0], x3[0], t8[0])]);
		}
		{
			t8 = R([vbslq_u32(t10[0], x2[0], t8[0])]);
		}
		let t11: R<1> = R([vsubq_u32(t6[0], t8[0])]);
		let t12 = i71bb1b75f391f696(l, lid0, t4, t5, t11);
		let t13 = splat(4294967295u32);
		res = R([vbslq_u32(t4[0], t13[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], x3[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ic_mask`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ea57dfc800e1234(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x0[0], t0[0])]);
	let mut t2 = Z2;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		let t5 = splat64(0u64);
		t2 = R(core::array::from_fn(|r| vbslq_u32(t3[0], t5[r], t2[r])));
	}
	{
		let t6 = splat(64u32);
		let t7: R<1> = R([vcgeq_u32(x0[0], t6[0])]);
		let mut t8 = Z2;
		let t9: R<1> = R([vandq_u32(t4[0], t7[0])]);
		let t10: R<1> = R([vbicq_u32(t4[0], t7[0])]);
		{
			let t11 = splat64(!0u64);
			t8 = R(core::array::from_fn(|r| vbslq_u32(t9[0], t11[r], t8[r])));
		}
		{
			let t12: R<1> = R([x0[0]]);
			let t13 = shlv64(splat64(1u64), t12);
			let t14 = t13 - splat64(1u64);
			t8 = R(core::array::from_fn(|r| vbslq_u32(t10[0], t14[r], t8[r])));
		}
		t2 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t8[r], t2[r])));
	}
	res = t2;
	return res;
}

/// `ft_at`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5eb6b67aede8ef98(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = if5adf496533b22be(l, lid0, live, x0);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2: R<1> = R([vaddq_u32(t1[0], x2[0])]);
	let t3 = splat(4u32);
	let t4: R<1> = R([vmulq_u32(t3[0], t2[0])]);
	let t5 = splat(384u32);
	res = R([vaddq_u32(t5[0], t4[0])]);
	return res;
}

/// `layer_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ed71a725af5884e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
    let a1: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a5: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	i468a533547b74c1d(l, lid0, live, a0, 1u32);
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
		t4 = i22e1dc45614ecf98(l, lid0, live, t7, t6, x2);
	} else {
		let t8 = splat(a3);
		let t9: R<1> = R([vsubq_u32(x1[0], t8[0])]);
		let t10 = splat64(a4 as usize as u64);
		t4 = i87ee83fcd475e0d9(l, lid0, live, t10, t9, x2);
	}
	res = t4;
	return res;
}

/// `src_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5eed9820243fe049(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((a0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = i4f183bad7316eb74(l, lid0, live, a0, x1, x2);
		res = splat64(t0 as u64);
		return res;
	}
	let t1 = splat(x1);
	let t2 = ie86d6d478482aed0(l, lid0, live, x0, t1, &mut x3, &mut x4);
	let mut t3 = Z2;
	let t4: R<1> = R([vandq_u32(live[0], x4[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], x4[0])]);
	if any(&t4) {
		let t6 = splat64(a1 as usize as u64);
		let t7 = splat(a2);
		let t8 = splat(x2);
		let t9 = ib0924c9f39b76cf0(l, lid0, t4, t6, t7, x3, t8);
		t3 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t9[r], t3[r])));
	}
	if any(&t5) {
		let t10 = splat(x2);
		let t11 = i6a8ac3039f40001b(l, lid0, t5, t2.as_ptr(), x3, t10);
		t3 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t11[r], t3[r])));
	}
	res = t3;
	return res;
}

/// `wv_find`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f06d0843fcce341(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: R<1>, x9: R<1>, x10: R<1>, x11: u32, x12: u32) -> R<1> {
	let mut x13: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x14, mut x16] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x13 = (x7.wrapping_add(320usize) as *const u32).read_unaligned().wrapping_sub(1u32);
	let t0 = if6df6be18ba9a357(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x8, x9, x10);
	let t1 = splat(x13);
	x14 = R([vandq_u32(t0[0], t1[0])]);
	x15 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if x15 <= x13 { u32::MAX } else { 0 });
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let t4 = splat(4u32);
		let t5: R<1> = R([vmulq_u32(t4[0], x14[0])]);
		let t6 = Z1;
		let t7: R<1> = R([vaddq_u32(t5[0], t6[0])]);
		let t8: R<1> = R([vmulq_u32(t4[0], t7[0])]);
		let t9 = splat(384u32);
		let t10: R<1> = R([vaddq_u32(t9[0], t8[0])]);
		let t11 = ix_on(t2, t10);
		x16 = ld_u32(x7 as *const u8, t11, 1);
		let t12: R<1> = R([vceqq_u32(x16[0], t6[0])]);
		let t13: R<1> = R([vandq_u32(t2[0], t12[0])]);
		{
			let t14 = splat(4294967295u32);
			res = R([vbslq_u32(t13[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		let t15: R<1> = R([vandq_u32(t2[0], live[0])]);
		if any(&t15) {
			let t16 = splat(1u32);
			let t17: R<1> = R([vsubq_u32(x16[0], t16[0])]);
			let t18 = ib4125ab0537eca63(l, lid0, t15, arg0, x1, x2, x3, x4, x5, x6, x8, x9, x10, t17, x11, x12);
			let t19: R<1> = R([vandq_u32(t15[0], t18[0])]);
			{
				res = R([vbslq_u32(t19[0], x14[0], res[0])]);
				live = R([vbicq_u32(live[0], t19[0])]);
			}
			let t20: R<1> = R([vandq_u32(t15[0], live[0])]);
			if any(&t20) {
				let t21: R<1> = R([vaddq_u32(x14[0], t16[0])]);
				let t22 = splat(x13);
				x14 = R([vandq_u32(t21[0], t22[0])]);
			}
		}
		let t23: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t24 = x15;
		x15 = x15.wrapping_add(1u32);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		let t25 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t25[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `gone_rel`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f24ed675e925d7d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(352usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `wave_filter_write_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f2edd7608986a7a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x13, mut x15, mut x17, mut x19, mut x20, mut x21, mut x22, mut x23] = [Z1; 8];
	let mut x18 = Z2;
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
		let t11 = splat64(x12 as usize as u64);
		let t12 = splat(3u32);
		let t13 = i5eb6b67aede8ef98(l, lid0, live, t11, t0, t12);
		let t14 = ix_on(live, t13);
		x13 = ld_u32(x12 as *const u8, t14, 1);
		x14 = (arg2 as *const u32).read_unaligned();
		let t15: R<1> = R([vshlq_u32(x13[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
		let t16 = splat(5u32);
		let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		{
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		if any(&live) {
			let t19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t20 = splat64(t19 as usize as u64);
			x15 = i171aaafebe1c889d(l, lid0, live, x11, t20, x12, t0, x14, 5u32);
			let t21 = splat(4294967295u32);
			let t22: R<1> = R([vceqq_u32(x15[0], t21[0])]);
			let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
			{
				live = R([vbicq_u32(live[0], t23[0])]);
			}
			if any(&live) {
				let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t26 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(18u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t27 = ie9b6294900e29a40(l, lid0, live, arg1, t24, t25, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned(), t26);
				x17 = id8f91d3b44be06f4(l, lid0, live, x11, x12, x10, x14);
				let mut t28 = Z2;
				let t29: R<1> = R([vandq_u32(live[0], x17[0])]);
				let t30: R<1> = R([vbicq_u32(live[0], x17[0])]);
				if any(&t29) {
					let t31: R<2>;
					let t32 = bits(&t29);
					if t32.count_ones() <= 2 {
						let mut t33 = [0u32; 16];
						let mut t34 = t32;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t36: u64 = t35 as usize as u64;
							t33[j] = t36 as u32;
							t33[8 + j] = (t36 >> 32) as u32;
						}
						t31 = core::mem::transmute::<[u32; 16], R<2>>(t33);
					} else {
						let t37 = i23fa898e87babca6(l, lid0, t29, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t31 = splat64(t37 as usize as u64);
					}
					t28 = R(core::array::from_fn(|r| vbslq_u32(t29[0], t31[r], t28[r])));
				}
				if any(&t30) {
					let t38: R<2>;
					let t39 = bits(&t30);
					if t39.count_ones() <= 2 {
						let mut t40 = [0u32; 16];
						let mut t41 = t39;
						while t41 != 0 {
							let j = t41.trailing_zeros() as usize;
							t41 &= t41 - 1;
							let t42 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t43: u64 = t42 as usize as u64;
							t40[j] = t43 as u32;
							t40[8 + j] = (t43 >> 32) as u32;
						}
						t38 = core::mem::transmute::<[u32; 16], R<2>>(t40);
					} else {
						let t44 = i23fa898e87babca6(l, lid0, t30, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t38 = splat64(t44 as usize as u64);
					}
					t28 = R(core::array::from_fn(|r| vbslq_u32(t30[0], t38[r], t28[r])));
				}
				x18 = t28;
				let t45 = addrs_w(x18, live);
				let t46 = splat(268435455u32);
				x19 = R([vandq_u32(x13[0], t46[0])]);
				let t47 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t48 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t49 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t50 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				x20 = i4b5f2d36ccbdc747(l, lid0, live, arg0, x11, t47, t48, t49, t50, t27.as_ptr(), x12, x10, x15, 5u32);
				let t51 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t52 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t53 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t54 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				x21 = ib4a4daa51a0e8c48(l, lid0, live, arg0, x11, t51, t52, t53, t54, t27.as_ptr(), x12, x10, x15, 5u32, x18, x19);
				x22 = R([vaddq_u32(x19[0], x21[0])]);
				let mut t55 = live;
				loop {
					let t56: R<1> = R([vaddq_u32(x19[0], x20[0])]);
					let t57: R<1> = R([vcltq_u32(x22[0], t56[0])]);
					t55 = R([vandq_u32(t55[0], t57[0])]);
					if !any(&t55) { break; }
					let t58 = bits(&t55);
					if t58.count_ones() <= 2 {
						let t59 = core::mem::transmute::<R<2>, [u32; 16]>(x18);
						let t60 = core::mem::transmute::<R<1>, [u32; 8]>(x22);
						let mut t61 = t58;
						while t61 != 0 {
							let j = t61.trailing_zeros() as usize;
							t61 &= t61 - 1;
							ia4d682d569154817(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t60[j]);
						}
					} else {
						i5ac83b123c673d8f(l, lid0, t55, x18, x22);
					}
					let t62: R<1> = R([vandq_u32(t55[0], live[0])]);
					let t63 = splat(1u32);
					let t64: R<1> = R([vaddq_u32(x22[0], t63[0])]);
					let t65 = x22;
					x22 = t64;
				}
				let mut t66: bool = 5u32 == 1u32;
				if !t66 {
					t66 = 5u32 == 2u32;
				}
				let t67: R<1> = R([vmvnq_u32(x17[0])]);
				let t68: R<1> = R([vandq_u32(vdupq_n_u32(if t66 { u32::MAX } else { 0 }), t67[0])]);
				let t69 = Z1;
				let t70: R<1> = R([vcneq_u32(x21[0], t69[0])]);
				let t71: R<1> = R([vandq_u32(t68[0], t70[0])]);
				let t72: R<1> = R([vandq_u32(live[0], t71[0])]);
				{
					let t73: R<2>;
					let t74 = bits(&t72);
					if t74.count_ones() <= 2 {
						let mut t75 = [0u32; 16];
						let mut t76 = t74;
						while t76 != 0 {
							let j = t76.trailing_zeros() as usize;
							t76 &= t76 - 1;
							let t77 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t78: u64 = t77 as usize as u64;
							t75[j] = t78 as u32;
							t75[8 + j] = (t78 >> 32) as u32;
						}
						t73 = core::mem::transmute::<[u32; 16], R<2>>(t75);
					} else {
						let t79 = i23fa898e87babca6(l, lid0, t72, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t73 = splat64(t79 as usize as u64);
					}
					i18dd5391171cd949(l, lid0, t72, t73, 328u32, x21);
				}
				let mut t80: bool = 5u32 == 1u32;
				if !t80 {
					t80 = 5u32 == 2u32;
				}
				let t81: R<1> = R([vmvnq_u32(x17[0])]);
				let t82: R<1> = R([vandq_u32(vdupq_n_u32(if t80 { u32::MAX } else { 0 }), t81[0])]);
				let t83: R<1> = R([vcneq_u32(x21[0], t69[0])]);
				let t84: R<1> = R([vandq_u32(t82[0], t83[0])]);
				let t85: R<1> = R([vandq_u32(live[0], t84[0])]);
				let mut t86: R<1> = t84;
				if any(&t85) {
					let t87: R<1>;
					let t88 = bits(&t85);
					if t88.count_ones() <= 2 {
						let t89 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
						let mut t90 = [0u32; 8];
						let mut t91 = t88;
						while t91 != 0 {
							let j = t91.trailing_zeros() as usize;
							t91 &= t91 - 1;
							let t92 = ice186aa41091bec4(l, lid0, splat(u32::MAX), x11, t89[j]);
							t90[j] = if t92 { u32::MAX } else { 0 };
						}
						t87 = core::mem::transmute::<[u32; 8], R<1>>(t90);
					} else {
						t87 = i7748aecea744287c(l, lid0, t85, x11, x15);
					}
					t86 = R([vbslq_u32(t85[0], t87[0], t86[0])]);
				}
				let t93: R<1> = R([vandq_u32(live[0], t86[0])]);
				{
					let t94: R<2>;
					let t95 = bits(&t93);
					if t95.count_ones() <= 2 {
						let mut t96 = [0u32; 16];
						let mut t97 = t95;
						while t97 != 0 {
							let j = t97.trailing_zeros() as usize;
							t97 &= t97 - 1;
							let t98 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t99: u64 = t98 as usize as u64;
							t96[j] = t99 as u32;
							t96[8 + j] = (t99 >> 32) as u32;
						}
						t94 = core::mem::transmute::<[u32; 16], R<2>>(t96);
					} else {
						let t100 = i23fa898e87babca6(l, lid0, t93, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t94 = splat64(t100 as usize as u64);
					}
					i18dd5391171cd949(l, lid0, t93, t94, 376u32, x21);
				}
				let t101: R<1> = R([vmvnq_u32(x17[0])]);
				let t102: R<1> = R([vandq_u32(vdupq_n_u32(if 5u32 == 2u32 { u32::MAX } else { 0 }), t101[0])]);
				let mut t103 = Z1;
				let t104: R<1> = R([vandq_u32(live[0], t102[0])]);
				let t105: R<1> = R([vbicq_u32(live[0], t102[0])]);
				if any(&t104) {
					let t106: R<2>;
					let t107 = bits(&t104);
					if t107.count_ones() <= 2 {
						let mut t108 = [0u32; 16];
						let mut t109 = t107;
						while t109 != 0 {
							let j = t109.trailing_zeros() as usize;
							t109 &= t109 - 1;
							let t110 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t111: u64 = t110 as usize as u64;
							t108[j] = t111 as u32;
							t108[8 + j] = (t111 >> 32) as u32;
						}
						t106 = core::mem::transmute::<[u32; 16], R<2>>(t108);
					} else {
						let t112 = i23fa898e87babca6(l, lid0, t104, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t106 = splat64(t112 as usize as u64);
					}
					let t113 = i87ac92df1d164a4c(l, lid0, t104, arg0, x11, t106, t27.as_ptr(), x12, x10, x15);
					t103 = R([vbslq_u32(t104[0], t113[0], t103[0])]);
				}
				{
					t103 = R([vbslq_u32(t105[0], t69[0], t103[0])]);
				}
				x23 = t103;
				let t114: R<1> = R([vcneq_u32(x23[0], t69[0])]);
				let t115: R<1> = R([vandq_u32(live[0], t114[0])]);
				{
					let t116: R<2>;
					let t117 = bits(&t115);
					if t117.count_ones() <= 2 {
						let mut t118 = [0u32; 16];
						let mut t119 = t117;
						while t119 != 0 {
							let j = t119.trailing_zeros() as usize;
							t119 &= t119 - 1;
							let t120 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t121: u64 = t120 as usize as u64;
							t118[j] = t121 as u32;
							t118[8 + j] = (t121 >> 32) as u32;
						}
						t116 = core::mem::transmute::<[u32; 16], R<2>>(t118);
					} else {
						let t122 = i23fa898e87babca6(l, lid0, t115, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t116 = splat64(t122 as usize as u64);
					}
					i18dd5391171cd949(l, lid0, t115, t116, 336u32, x23);
				}
			}
		}
	}
}

/// `ukl_sg_min`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f5b605a7e82c285(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = i4932fbab06ffa229(l, lid0, live, x0);
	return res;
}

/// `text_unicode`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f61983b17b05945(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: &mut R<1>) -> R<1> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 56);
	let t3: R<1> = R([vcltq_u32(x2[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6 = ix_on(t4, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 56);
		let t8: R<1> = R([x2[0]]);
		let t9 = t7 + cat_w(t8, Z1);
		let t10 = lda_u8(t9, t4);
		let t11 = splat(123i32 as u32);
		let t12: R<1> = R([vceqq_u32(t10[0], t11[0])]);
		t5 = R([vbslq_u32(t4[0], t12[0], t5[0])]);
	}
	let t13: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t13) {
		let t14 = splat(1u32);
		let t15: R<1> = R([vaddq_u32(x2[0], t14[0])]);
		x3 = R([vbslq_u32(t13[0], t15[0], x3[0])]);
		x4 = R([vbslq_u32(t13[0], x3[0], x4[0])]);
		let mut t16 = t13;
		loop {
			let t17 = bits(&t16);
			if t17.count_ones() <= 2 {
				let mut t18 = t17;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut x4_j: u32 = t19[j];
					loop {
						let mut t20: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(56)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t20 {
							t20 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(56)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t20 { break; }
						let t21 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t22 = words1(x4);
					t22[j] = x4_j as u32;
					x4 = regs1(t22);
				}
				break;
			}
			let t23 = ix_on(t16, t0);
			let t24 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t23, 56);
			let t25: R<1> = R([vcltq_u32(x4[0], t24[0])]);
			let t26: R<1> = R([vandq_u32(t16[0], t25[0])]);
			let mut t27: R<1> = t25;
			if any(&t26) {
				let t28 = ix_on(t26, t0);
				let t29 = ld_u64(x0b as *const u8, t28, 56);
				let t30: R<1> = R([x4[0]]);
				let t31 = t29 + cat_w(t30, Z1);
				let t32 = lda_u8(t31, t26);
				let t33 = splat(125i32 as u32);
				let t34: R<1> = R([vcneq_u32(t32[0], t33[0])]);
				t27 = R([vbslq_u32(t26[0], t34[0], t27[0])]);
			}
			t16 = R([vandq_u32(t16[0], t27[0])]);
			if !any(&t16) { break; }
			let t35: R<1> = R([vandq_u32(t16[0], live[0])]);
			let t36 = x4;
			x4 = R([vsubq_u32(x4[0], t35[0])]);
		}
		let t37 = ix_on(t13, t0);
		let t38 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t37, 56);
		let t39: R<1> = R([vcltq_u32(x4[0], t38[0])]);
		let mut t40 = Z1;
		let t41: R<1> = R([vandq_u32(t13[0], t39[0])]);
		let t42: R<1> = R([vbicq_u32(t13[0], t39[0])]);
		{
			let t43: R<1> = R([vaddq_u32(x4[0], t14[0])]);
			t40 = R([vbslq_u32(t41[0], t43[0], t40[0])]);
		}
		{
			t40 = R([vbslq_u32(t42[0], x4[0], t40[0])]);
		}
		x5 = R([vbslq_u32(t13[0], t40[0], x5[0])]);
	}
	let t44: R<1> = R([vbicq_u32(live[0], t5[0])]);
	if any(&t44) {
		x3 = R([vbslq_u32(t44[0], x2[0], x3[0])]);
		let t45 = ix_on(t44, t0);
		let t46 = ld_u64(x0b as *const u8, t45, 56);
		let t47 = ix_on(t44, t0);
		let t48 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t47, 56);
		let t49: R<1>;
		let t50 = bits(&t44);
		if t50.count_ones() <= 2 {
			let t51 = core::mem::transmute::<R<2>, [u32; 16]>(t46);
			let t52 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let t53 = core::mem::transmute::<R<1>, [u32; 8]>(t48);
			let mut t54 = [0u32; 8];
			let mut t55 = t50;
			while t55 != 0 {
				let j = t55.trailing_zeros() as usize;
				t55 &= t55 - 1;
				let t56 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), ((t51[8 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, t52[j], t53[j], 4u32);
				t54[j] = t56;
			}
			t49 = core::mem::transmute::<[u32; 8], R<1>>(t54);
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
		let t60 = ix_on(live, t0);
		let t61 = ld_u64(x0b as *const u8, t60, 56);
		let t62: R<1>;
		let t63 = bits(&live);
		if t63.count_ones() <= 2 {
			let t64 = core::mem::transmute::<R<2>, [u32; 16]>(t61);
			let t65 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let t66 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t67 = [0u32; 8];
			let mut t68 = t63;
			while t68 != 0 {
				let j = t68.trailing_zeros() as usize;
				t68 &= t68 - 1;
				let t69 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t64[8 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t65[j], t66[j]);
				t67[j] = t69;
			}
			t62 = core::mem::transmute::<[u32; 8], R<1>>(t67);
		} else {
			t62 = ibf118471dbc77c47(l, lid0, live, t61, x3, x4);
		}
		x6 = t62;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x5[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t70 = splat(4294967295u32);
		let t71: R<1> = R([vceqq_u32(x6[0], t70[0])]);
		let t72: R<1> = R([vandq_u32(live[0], t71[0])]);
		{
			res = R([vbslq_u32(t72[0], t70[0], res[0])]);
			live = R([vbicq_u32(live[0], t72[0])]);
		}
		if any(&live) {
			let t73 = splat(55296u32);
			let t74: R<1> = R([vcgeq_u32(x6[0], t73[0])]);
			let t75 = splat(56320u32);
			let t76: R<1> = R([vcltq_u32(x6[0], t75[0])]);
			let t77: R<1> = R([vandq_u32(t74[0], t76[0])]);
			let t78: R<1> = R([vandq_u32(live[0], t77[0])]);
			let mut t79: R<1> = t77;
			if any(&t78) {
				let t80 = splat(1u32);
				let t81: R<1> = R([vaddq_u32(x5[0], t80[0])]);
				let t82 = ix_on(t78, t0);
				let t83 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t82, 56);
				let t84: R<1> = R([vcltq_u32(t81[0], t83[0])]);
				t79 = R([vbslq_u32(t78[0], t84[0], t79[0])]);
			}
			let t85: R<1> = R([vandq_u32(live[0], t79[0])]);
			let mut t86: R<1> = t79;
			if any(&t85) {
				let t87 = ix_on(t85, t0);
				let t88 = ld_u64(x0b as *const u8, t87, 56);
				let t89: R<1> = R([x5[0]]);
				let t90 = t88 + cat_w(t89, Z1);
				let t91 = lda_u8(t90, t85);
				let t92 = splat(92i32 as u32);
				let t93: R<1> = R([vceqq_u32(t91[0], t92[0])]);
				t86 = R([vbslq_u32(t85[0], t93[0], t86[0])]);
			}
			let t94: R<1> = R([vandq_u32(live[0], t86[0])]);
			let mut t95: R<1> = t86;
			if any(&t94) {
				let t96 = ix_on(t94, t0);
				let t97 = ld_u64(x0b as *const u8, t96, 56);
				let t98 = splat(1u32);
				let t99: R<1> = R([vaddq_u32(x5[0], t98[0])]);
				let t100: R<1> = R([t99[0]]);
				let t101 = t97 + cat_w(t100, Z1);
				let t102 = lda_u8(t101, t94);
				let t103 = splat(117i32 as u32);
				let t104: R<1> = R([vceqq_u32(t102[0], t103[0])]);
				t95 = R([vbslq_u32(t94[0], t104[0], t95[0])]);
			}
			let t105: R<1> = R([vandq_u32(live[0], t95[0])]);
			if any(&t105) {
				let t106 = ix_on(t105, t0);
				let t107 = ld_u64(x0b as *const u8, t106, 56);
				let t108 = splat(2u32);
				let t109: R<1> = R([vaddq_u32(x5[0], t108[0])]);
				let t110 = ix_on(t105, t0);
				let t111 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t110, 56);
				let t112: R<1>;
				let t113 = bits(&t105);
				if t113.count_ones() <= 2 {
					let t114 = core::mem::transmute::<R<2>, [u32; 16]>(t107);
					let t115 = core::mem::transmute::<R<1>, [u32; 8]>(t109);
					let t116 = core::mem::transmute::<R<1>, [u32; 8]>(t111);
					let mut t117 = [0u32; 8];
					let mut t118 = t113;
					while t118 != 0 {
						let j = t118.trailing_zeros() as usize;
						t118 &= t118 - 1;
						let t119 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), ((t114[8 + j] as u64) << 32 | t114[j] as u64) as usize as *const u8, t115[j], t116[j], 4u32);
						t117[j] = t119;
					}
					t112 = core::mem::transmute::<[u32; 8], R<1>>(t117);
				} else {
					t112 = i10dfb54ebaf6a1b2(l, lid0, t105, t107, t109, t111, 4u32);
				}
				x7 = t112;
				let t120: R<1> = R([vceqq_u32(x7[0], t70[0])]);
				let mut t121 = Z1;
				let t122: R<1> = R([vandq_u32(t105[0], t120[0])]);
				let t123: R<1> = R([vbicq_u32(t105[0], t120[0])]);
				{
					t121 = R([vbslq_u32(t122[0], t70[0], t121[0])]);
				}
				if any(&t123) {
					let t124 = ix_on(t123, t0);
					let t125 = ld_u64(x0b as *const u8, t124, 56);
					let t126: R<1> = R([vaddq_u32(x5[0], t108[0])]);
					let t127: R<1>;
					let t128 = bits(&t123);
					if t128.count_ones() <= 2 {
						let t129 = core::mem::transmute::<R<2>, [u32; 16]>(t125);
						let t130 = core::mem::transmute::<R<1>, [u32; 8]>(t126);
						let t131 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let mut t132 = [0u32; 8];
						let mut t133 = t128;
						while t133 != 0 {
							let j = t133.trailing_zeros() as usize;
							t133 &= t133 - 1;
							let t134 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t129[8 + j] as u64) << 32 | t129[j] as u64) as usize as *const u8, t130[j], t131[j]);
							t132[j] = t134;
						}
						t127 = core::mem::transmute::<[u32; 8], R<1>>(t132);
					} else {
						t127 = ibf118471dbc77c47(l, lid0, t123, t125, t126, x7);
					}
					t121 = R([vbslq_u32(t123[0], t127[0], t121[0])]);
				}
				x8 = t121;
				let t135: R<1> = R([vcgeq_u32(x8[0], t75[0])]);
				let t136 = splat(57344u32);
				let t137: R<1> = R([vcltq_u32(x8[0], t136[0])]);
				let t138: R<1> = R([vandq_u32(t135[0], t137[0])]);
				let t139: R<1> = R([vandq_u32(t105[0], t138[0])]);
				if any(&t139) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t139[0], x7[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
					let t140: R<1> = R([vsubq_u32(x6[0], t73[0])]);
					let t141: R<1> = R([vshlq_u32(t140[0], vdupq_n_s32((10u32 & 31) as i32))]);
					let t142 = splat(65536u32);
					let t143: R<1> = R([vaddq_u32(t142[0], t141[0])]);
					let t144: R<1> = R([vsubq_u32(x8[0], t75[0])]);
					let t145: R<1> = R([vaddq_u32(t143[0], t144[0])]);
					res = R([vbslq_u32(t139[0], t145[0], res[0])]);
					live = R([vbicq_u32(live[0], t139[0])]);
				}
			}
			if any(&live) {
				let t146: R<1>;
				let t147 = bits(&live);
				if t147.count_ones() <= 2 {
					let t148 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let mut t149 = [0u32; 8];
					let mut t150 = t147;
					while t150 != 0 {
						let j = t150.trailing_zeros() as usize;
						t150 &= t150 - 1;
						let t151 = i79dee5d0bcb56b80(l, lid0, splat(u32::MAX), t148[j]);
						t149[j] = if t151 { u32::MAX } else { 0 };
					}
					t146 = core::mem::transmute::<[u32; 8], R<1>>(t149);
				} else {
					t146 = i917c19a67cad7346(l, lid0, live, x6);
				}
				let mut t152 = Z1;
				let t153: R<1> = R([vandq_u32(live[0], t146[0])]);
				let t154: R<1> = R([vbicq_u32(live[0], t146[0])]);
				{
					t152 = R([vbslq_u32(t153[0], x6[0], t152[0])]);
				}
				{
					t152 = R([vbslq_u32(t154[0], t70[0], t152[0])]);
				}
				res = R([vbslq_u32(live[0], t152[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `wv_head_col`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f7fee62ea718e28(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: u32) -> R<2> {
    let a0: *const u8 = (x5.wrapping_add(24usize) as *const *const u8).read_unaligned();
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
		let t8 = splat64(x4 as usize as u64);
		let t9 = id8a72fd9cba72a59(l, lid0, t7, arg0, x1, t8, x6, x7, x5);
		let t10: R<1>;
		let t11 = bits(&t7);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t12[j], x9);
				t13[j] = t15;
			}
			t10 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			let t16 = splat(x9);
			t10 = i76407ef7fb0397e1(l, lid0, t7, x8, t16);
		}
		let t17 = ie741ff199f34d301(l, lid0, t7, t9.as_ptr(), t10);
		res = R(core::array::from_fn(|r| vbslq_u32(t7[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], t7[0])]);
	}
	if any(&live) {
		let t18: R<1>;
		let t19 = bits(&live);
		if t19.count_ones() <= 2 {
			let t20 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
			let mut t21 = [0u32; 8];
			let mut t22 = t19;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x6, t20[j], 1u32);
				t21[j] = t23;
			}
			t18 = core::mem::transmute::<[u32; 8], R<1>>(t21);
		} else {
			let t24 = splat64(x6 as usize as u64);
			let t25 = splat(1u32);
			t18 = i5eb6b67aede8ef98(l, lid0, live, t24, x7, t25);
		}
		let t26 = ix_on(live, t18);
		x10 = ld_u32(x6 as *const u8, t26, 1);
		let t27 = splat64(x2 as usize as u64);
		let t28 = splat64(x3 as usize as u64);
		let t29 = ia795a6d08f19ba9c(l, lid0, live, arg0, t27, x10, t28, a0);
		let t30: R<2>;
		let t31 = bits(&live);
		if t31.count_ones() <= 2 {
			let t32 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
			let mut t33 = [0u32; 16];
			let mut t34 = t31;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x2, t32[j]);
				let t36: u64 = t35 as u64;
				t33[j] = t36 as u32;
				t33[8 + j] = (t36 >> 32) as u32;
			}
			t30 = core::mem::transmute::<[u32; 16], R<2>>(t33);
		} else {
			let t37 = splat64(x2 as usize as u64);
			t30 = i075147a08bfd61a8(l, lid0, live, t37, x10);
		}
		let t38: R<1>;
		let t39 = bits(&live);
		if t39.count_ones() <= 2 {
			let t40 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t41 = [0u32; 8];
			let mut t42 = t39;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				let t43 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t40[j], x9);
				t41[j] = t43;
			}
			t38 = core::mem::transmute::<[u32; 8], R<1>>(t41);
		} else {
			let t44 = splat(x9);
			t38 = i76407ef7fb0397e1(l, lid0, live, x8, t44);
		}
		let t45: R<2>;
		let t46 = bits(&live);
		if t46.count_ones() <= 2 {
			let t47 = core::mem::transmute::<R<2>, [u32; 16]>(t30);
			let t48 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
			let t49 = core::mem::transmute::<R<1>, [u32; 8]>(t38);
			let mut t50 = [0u32; 16];
			let mut t51 = t46;
			while t51 != 0 {
				let j = t51.trailing_zeros() as usize;
				t51 &= t51 - 1;
				let t52 = i5be08ecf2d074d8e(l, lid0, splat(u32::MAX), x1, t29.as_ptr(), ((t47[8 + j] as u64) << 32 | t47[j] as u64) as i64, x6, t48[j], t49[j]);
				t50[j] = vgetq_lane_u32::<0>(t52[0]);
				t50[8 + j] = vgetq_lane_u32::<0>(t52[1]);
			}
			t45 = core::mem::transmute::<[u32; 16], R<2>>(t50);
		} else {
			let t53 = splat64(t29.as_ptr() as usize as u64);
			t45 = i4608031718b744ef(l, lid0, live, x1, t53, t30, x6, x7, t38);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t45[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `order_fences_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5fc8e3d0a6306032(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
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
		let t11 = ic2162f4df4cdfd21(l, lid0, live, arg0, arg1, arg2);
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12: R<1>;
		if (4u32.wrapping_mul(64u32)) == 4u32 && ((x10.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t11.as_ptr().wrapping_add(120usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32.wrapping_mul(64u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t13 = (x12 as *const u8).add((x10.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t11.as_ptr().wrapping_add(120usize) as *const u32).read_unaligned()) as usize) * 1);
			t12 = R(core::array::from_fn(|r| vld1q_u32((t13 as *const u32).add(8 * r))));
		} else {
			let mut t14 = Z1;
			if ((x10.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t11.as_ptr().wrapping_add(120usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32.wrapping_mul(64u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t15 = (x12 as *const u8).add((x10.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t11.as_ptr().wrapping_add(120usize) as *const u32).read_unaligned()) as usize) * 1);
				let t16 = (4u32.wrapping_mul(64u32) as usize) * 1;
				t14 = ldj_u32(|j| t15.add(j * t16) as *const u8);
			} else {
				let t17: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t11.as_ptr().wrapping_add(120usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32.wrapping_mul(64u32)))]);
				let t18 = ix_on(live, t17);
				t14 = ld_u32(x12 as *const u8, t18, 1);
			}
			t12 = t14;
		}
		let t19: u32 = (t11.as_ptr().wrapping_add(80usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t20 = splat(t19);
		let t21 = i4e99dd696fd2ddd3(l, lid0, live, t11.as_ptr(), t12, t20);
		let t22: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add((t11.as_ptr().wrapping_add(124usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
		let t23 = words1(t22);
		stj_u64(live, t21, |j| (x12 as *mut u8).add(t23[j] as usize * 1));
	}
}

/// `rl`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5fc9e3d704c246fd(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(x2);
	let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
	let t4 = splat(4u32);
	let t5: R<1> = R([vmulq_u32(t4[0], t3[0])]);
	let t6 = splat(384u32);
	let t7: R<1> = R([vaddq_u32(t6[0], t5[0])]);
	let t8: R<1> = R([t7[0]]);
	let t9 = x0 + cat_w(t8, Z1);
	res = lda_u32(t9, live);
	return res;
}

/// `rx_group_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5fd39d7090fba360(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<1> {
	let mut x2 = [[0u8; 64]; 8];
	let mut x3 = [[0u8; 40]; 8];
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ice90d4f33d2062ed(l, lid0, live, x1b, x1i);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)), ((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *mut u8, 40); } }
	let t2 = Z1;
	let t3 = iota(0u32);
	let t4 = words1(t3);
	stj_u32(live, t2, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t4[j] as usize * 64));
	let t5 = words1(t3);
	stj_u32(live, t2, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t5[j] as usize * 64));
	let t6 = words1(t3);
	stj_u32(live, t2, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t6[j] as usize * 64));
	let t7 = splat(4294967295u32);
	let t8 = words1(t3);
	stj_u32(live, t7, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t8[j] as usize * 64));
	let t9 = splat(1u32);
	let t10 = words1(t3);
	stj_u32(live, t9, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t10[j] as usize * 64));
	let t11 = words1(t3);
	stj_u32(live, t2, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t11[j] as usize * 64));
	let t12 = ice90d4f33d2062ed(l, lid0, live, x0b, x0i);
	let t13 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t13[j] != 0 { core::ptr::copy(((t12.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *mut u8, 40); } }
	let t14: R<1> = R([vmulq_u32(t3[0], vdupq_n_u32(40))]);
	let t15: R<1> = R([vmulhiq_u32(t3[0], vdupq_n_u32(40))]);
	let t16 = cat_w(lo(t14), lo(t15));
	let t17 = splat64((x3.as_mut_ptr() as *const u8) as usize as u64) + t16;
	let t18 = cat_w(lo(t17), hi(t17));
	x4 = i1b547d04eb2a2a8d(l, lid0, live, t18);
	let mut t19 = live;
	loop {
		let t20 = splat(0i32 as u32);
		let t21: R<1> = R([vcgeq_s32(vreinterpretq_s32_u32(x4[0]), vreinterpretq_s32_u32(t20[0]))]);
		t19 = R([vandq_u32(t19[0], t21[0])]);
		if !any(&t19) { break; }
		let t22 = bits(&t19);
		if t22.count_ones() <= 2 {
			let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t24 = t22;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25: *const u8 = ((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
				i5fffd785e18cc83e(l, lid0, t25, t23[j], (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(24)));
			}
		} else {
			i7956eb64b5ff7882(l, lid0, t19, x2.as_mut_ptr() as *const u8, 0u32, x4, x1b, x1i);
		}
		let t26: R<1> = R([vandq_u32(t19[0], live[0])]);
		let t27: R<1>;
		let t28 = bits(&t26);
		if t28.count_ones() <= 2 {
			let mut t29 = [0u32; 8];
			let mut t30 = t28;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31: *const u8 = ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t32 = i3d2e7eeda0beb197(l, lid0, t31);
				t29[j] = t32 as u32;
			}
			t27 = core::mem::transmute::<[u32; 8], R<1>>(t29);
		} else {
			let t33: R<1> = R([vmulq_u32(t3[0], vdupq_n_u32(40))]);
			let t34: R<1> = R([vmulhiq_u32(t3[0], vdupq_n_u32(40))]);
			let t35 = cat_w(lo(t33), lo(t34));
			let t36 = splat64((x3.as_mut_ptr() as *const u8) as usize as u64) + t35;
			let t37 = cat_w(lo(t36), hi(t36));
			t27 = i1b547d04eb2a2a8d(l, lid0, t26, t37);
		}
		x4 = t27;
	}
	let t38 = ix_on(live, t3);
	res = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t38, 64);
	return res;
}

/// `consolidate_count_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5fd46182117becb4(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_12: u32 = 0;
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_44);
	x7_12 = (t2.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = x7_12;
	return res;
}

/// `rx_feed`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5fffd785e18cc83e(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: *const u8) {
	let mut x3: u32 = 0;
	let mut live = splat(u32::MAX);
	x3 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	if ((x3) == (0u32)) {
		i6a0881c79fbede19(l, lid0, x0, x1);
	} else {
		if ((x3) == (1u32)) {
			let mut t0: bool = x1 >= 48u32;
			if t0 {
				t0 = x1 <= 57u32;
			}
			(x0.wrapping_add(56usize) as *mut u32).write_unaligned((x0.wrapping_add(56usize) as *const u32).read_unaligned() | (t0 as u32));
			(x0.wrapping_add(40usize) as *mut u32).write_unaligned(0u32);
		} else {
			let mut t1: bool = x3 == 2u32;
			if t1 {
				t1 = x1 == 63u32;
			}
			if t1 {
				(x0.wrapping_add(40usize) as *mut u32).write_unaligned(3u32);
			} else {
				let mut t2: bool = x3 == 3u32;
				if t2 {
					t2 = x1 == 80u32;
				}
				if t2 {
					(x0.wrapping_add(40usize) as *mut u32).write_unaligned(4u32);
				} else {
					let mut t3: bool = x3 == 3u32;
					if !t3 {
						t3 = x3 == 4u32;
					}
					let mut t4: bool = t3;
					if t4 {
						t4 = x1 == 60u32;
					}
					if t4 {
						(x0.wrapping_add(40usize) as *mut u32).write_unaligned(5u32);
					} else {
						let mut t5: bool = x3 == 2u32;
						if !t5 {
							t5 = x3 == 3u32;
						}
						let mut t6: bool = t5;
						if !t6 {
							t6 = x3 == 4u32;
						}
						if t6 {
							i6a0881c79fbede19(l, lid0, x0, x1);
						} else {
							let mut t7: bool = x3 == 5u32;
							if t7 {
								let mut t8: bool = x1 == 61u32;
								if !t8 {
									t8 = x1 == 33u32;
								}
								let mut t9: bool = t8;
								if !t9 {
									t9 = x1 == 62u32;
								}
								t7 = t9;
							}
							if t7 {
								(x0.wrapping_add(40usize) as *mut u32).write_unaligned(0u32);
							} else {
								if ((x3) == (5u32)) {
									(x0.wrapping_add(40usize) as *mut u32).write_unaligned(6u32);
									let t10 = ie66b65b1283b46b7(l, lid0, splat(u32::MAX), x2);
									if true { core::ptr::copy(t10.as_ptr(), x0 as *mut u8, 40); }
									(x0.wrapping_add(60usize) as *mut u32).write_unaligned(1u32);
									iad4b15b7b1419271(l, lid0, x0, x1);
								} else {
									let mut t11: bool = x3 == 6u32;
									if t11 {
										t11 = x1 == 62u32;
									}
									if t11 {
										let mut t12: bool = (x0.wrapping_add(60usize) as *const u32).read_unaligned() != 0u32;
										if t12 {
											let t13 = i3d2e7eeda0beb197(l, lid0, x0);
											t12 = t13 == (-1i32);
										}
										let mut t14: bool = t12;
										if t14 {
											t14 = (x0.wrapping_add(52usize) as *const u32).read_unaligned() == 4294967295u32;
										}
										if t14 {
											(x0.wrapping_add(52usize) as *mut u32).write_unaligned((x0.wrapping_add(48usize) as *const u32).read_unaligned());
										}
										let t15 = (x0.wrapping_add(48usize) as *const u32).read_unaligned();
										(x0.wrapping_add(48usize) as *mut u32).write_unaligned((x0.wrapping_add(48usize) as *const u32).read_unaligned().wrapping_add(1u32));
										(x0.wrapping_add(40usize) as *mut u32).write_unaligned(0u32);
									} else {
										if ((x3) == (6u32)) {
											iad4b15b7b1419271(l, lid0, x0, x1);
										} else {
											let mut t16: bool = x3 == 7u32;
											if t16 {
												t16 = x1 == 94u32;
											}
											if t16 {
												(x0.wrapping_add(40usize) as *mut u32).write_unaligned(8u32);
											} else {
												let mut t17: bool = x3 == 7u32;
												if !t17 {
													t17 = x3 == 8u32;
												}
												let mut t18: bool = t17;
												if t18 {
													t18 = x1 == 93u32;
												}
												if t18 {
													(x0.wrapping_add(40usize) as *mut u32).write_unaligned(9u32);
												} else {
													if ((x3) == (10u32)) {
														let mut t19: bool = x1 >= 48u32;
														if t19 {
															t19 = x1 <= 57u32;
														}
														(x0.wrapping_add(56usize) as *mut u32).write_unaligned((x0.wrapping_add(56usize) as *const u32).read_unaligned() | (t19 as u32));
														(x0.wrapping_add(40usize) as *mut u32).write_unaligned(9u32);
													} else {
														i2b3e70f01b67af6f(l, lid0, x0, x1);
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

/// `px_at`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6014be497089977a(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x0[0])]);
	let t2 = splat(328u32);
	res = R([vaddq_u32(t2[0], t1[0])]);
	return res;
}

/// `atom_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6022464a0c2cfcca(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<2> {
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
	x3 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 56);
	let t3 = Z1;
	x6 = t3;
	let mut t4 = live;
	loop {
		let t5 = i65a962aba6f98ea9(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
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
					let t29 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
					let t30 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
					let mut t31 = [0u32; 16];
					let mut t32 = t28;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = ife2bf14dc6f25c97(l, lid0, splat(u32::MAX), (t29[8 + j] as u64) << 32 | t29[j] as u64, (t30[8 + j] as u64) << 32 | t30[j] as u64);
						let t34: u64 = t33;
						t31[j] = t34 as u32;
						t31[8 + j] = (t34 >> 32) as u32;
					}
					t27 = core::mem::transmute::<[u32; 16], R<2>>(t31);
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
			let t43 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t44 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let mut t45 = [0u32; 16];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = ife2bf14dc6f25c97(l, lid0, splat(u32::MAX), (t43[8 + j] as u64) << 32 | t43[j] as u64, (t44[8 + j] as u64) << 32 | t44[j] as u64);
				let t48: u64 = t47;
				t45[j] = t48 as u32;
				t45[8 + j] = (t48 >> 32) as u32;
			}
			t41 = core::mem::transmute::<[u32; 16], R<2>>(t45);
		} else {
			t41 = i611fd4470fc4c518(l, lid0, t40, x1, x2);
		}
		x1 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t41[r], x1[r])));
	}
	let t49 = cat_w(lo(x6), Z1);
	res = i611fd4470fc4c518(l, lid0, live, x1, t49);
	return res;
}

