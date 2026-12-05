//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `probe_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22b83cefbc4407b8(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let [mut x1, mut x2, mut x3] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let mut t2 = Z1;
		let mut t3 = t0;
		loop {
			let t4 = iota(x0i);
			let t5 = ix_on(t3, t4);
			let t6 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t5, 200);
			let t7 = splat(3u32);
			let t8: R<1> = R([vceqq_u32(t6[0], t7[0])]);
			let t9: R<1> = R([vandq_u32(t3[0], t8[0])]);
			let mut t10: R<1> = t8;
			if any(&t9) {
				let t11 = ix_on(t9, t4);
				let t12 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t11, 200);
				let t13 = Z1;
				let t14: R<1> = R([vcneq_u32(t12[0], t13[0])]);
				t10 = R([vbslq_u32(t9[0], t14[0], t10[0])]);
			}
			t3 = R([vandq_u32(t3[0], t10[0])]);
			if !any(&t3) { break; }
			let mut t15 = Z1;
			let t16 = ix_on(t3, t4);
			let t17 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t16, 200);
			let t18 = splat(1u32);
			x1 = R([vsubq_u32(t17[0], t18[0])]);
			let t19 = ix_on(t3, t4);
			let t20 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t19, 200);
			x2 = R([vaddq_u32(t20[0], x1[0])]);
			let t21 = ix_on(t3, t4);
			let t22 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t21, 200);
			let t23 = ix_on(t3, t4);
			let t24 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t23, 200);
			let t25 = splat(4u32);
			let t26: R<1> = R([vmulq_u32(t25[0], x1[0])]);
			let t27: R<1> = R([t26[0]]);
			let t28 = t24 + cat_w(t27, Z1);
			let t29 = t22 + t28;
			let t30 = lda_u32(t29, t3);
			let t31 = words1(t4);
			stj_u32(t3, t30, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t31[j] as usize * 200));
			let t32 = ix_on(t3, t4);
			let t33 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t32, 200);
			let t34: R<1> = R([vmulq_u32(t4[0], vdupq_n_u32(200))]);
			let t35: R<1> = R([vmulhiq_u32(t4[0], vdupq_n_u32(200))]);
			let t36 = cat_w(lo(t34), lo(t35));
			let t37 = splat64(x0b as usize as u64) + t36;
			let t38 = cat_w(lo(t37), hi(t37));
			let t39 = ib276200924900654(l, lid0, t3, t38, x0b.wrapping_add(16u64 as usize), x0i, x2, t33);
			let t40 = splat(0i32 as u32);
			let t41: R<1> = R([vcneq_u32(t39[0], t40[0])]);
			let t42: R<1> = R([vbicq_u32(t3[0], t41[0])]);
			let mut t43: R<1> = t41;
			if any(&t42) {
				let t44: R<1> = R([vmulq_u32(t4[0], vdupq_n_u32(200))]);
				let t45: R<1> = R([vmulhiq_u32(t4[0], vdupq_n_u32(200))]);
				let t46 = cat_w(lo(t44), lo(t45));
				let t47 = splat64(x0b as usize as u64) + t46;
				let t48 = cat_w(lo(t47), hi(t47));
				let t49 = i2b6a2c35a91a1c11(l, lid0, t42, t48, x0b.wrapping_add(16u64 as usize), x0i, x2);
				t43 = R([vbslq_u32(t42[0], t49[0], t43[0])]);
			}
			let t50: R<1> = R([vandq_u32(t3[0], t43[0])]);
			if any(&t50) {
				t15 = R([vorrq_u32(t15[0], t50[0])]);
			}
			let t51: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t15[0])]);
			if any(&t51) {
				let t52 = ix_on(t51, t4);
				let t53 = ld_u64(x0b as *const u8, t52, 200);
				let t54 = ix_on(t51, t4);
				let t55 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t54, 200);
				let t56 = ix_on(t51, t4);
				let t57 = ld_u32(x0b.wrapping_add(144u64 as usize) as *const u8, t56, 200);
				let t58 = i59a07c437b9f869d(l, lid0, t51, t53, t55, t57, x0b.wrapping_add(16u64 as usize), x0i, x2);
				let t59: R<1> = R([vandq_u32(t51[0], t58[0])]);
				if any(&t59) {
					let t60 = ix_on(t59, t4);
					let t61 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t60, 200);
					i3209f188cf4be756(l, lid0, t59, t61, 1u32);
					res = R([vbslq_u32(t59[0], x2[0], res[0])]);
					live = R([vbicq_u32(live[0], t59[0])]);
				}
				let t62: R<1> = R([vbicq_u32(vandq_u32(t51[0], live[0]), t15[0])]);
				if any(&t62) {
					let t63 = ix_on(t62, t4);
					let t64 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t63, 200);
					i2582da0fffb99794(l, lid0, t62, t64, 1u32);
				}
			}
			t3 = R([vandq_u32(t3[0], live[0])]);
		}
		let t65: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t2[0])]);
		if any(&t65) {
			let mut t66 = t65;
			loop {
				let t67 = iota(x0i);
				let t68 = ix_on(t66, t67);
				let t69 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t68, 200);
				let t70 = ix_on(t66, t67);
				let t71 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t70, 200);
				let t72: R<1> = R([vcltq_u32(t69[0], t71[0])]);
				t66 = R([vandq_u32(t66[0], t72[0])]);
				if !any(&t66) { break; }
				let mut t73 = Z1;
				let t74 = ix_on(t66, t67);
				let t75 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t74, 200);
				let t76 = splat(1u32);
				let t77: R<1> = R([vceqq_u32(t75[0], t76[0])]);
				let mut t78 = Z1;
				let t79: R<1> = R([vandq_u32(t66[0], t77[0])]);
				let t80: R<1> = R([vbicq_u32(t66[0], t77[0])]);
				if any(&t79) {
					let t81 = ix_on(t79, t67);
					let t82 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t81, 200);
					let t83 = ix_on(t79, t67);
					let t84 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t83, 200);
					let t85 = ix_on(t79, t67);
					let t86 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t85, 200);
					let t87: R<1>;
					let t88 = bits(&t79);
					if t88.count_ones() <= 2 {
						let t89 = core::mem::transmute::<R<2>, [u32; 32]>(t82);
						let t90 = core::mem::transmute::<R<1>, [u32; 16]>(t84);
						let t91 = core::mem::transmute::<R<1>, [u32; 16]>(t86);
						let mut t92 = [0u32; 16];
						let mut t93 = t88;
						while t93 != 0 {
							let j = t93.trailing_zeros() as usize;
							t93 &= t93 - 1;
							let t94 = i865fa900732b7e2f(l, lid0, splat(u32::MAX), ((t89[16 + j] as u64) << 32 | t89[j] as u64) as usize as *const u8, 0u32, t90[j], t91[j]);
							t92[j] = t94;
						}
						t87 = core::mem::transmute::<[u32; 16], R<1>>(t92);
					} else {
						t87 = ibaa008ab1e0cd56f(l, lid0, t79, t82, 0u32, t84, t86);
					}
					t78 = R([vbslq_u32(t79[0], t87[0], t78[0])]);
				}
				if any(&t80) {
					let t95 = ix_on(t80, t67);
					let t96 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t95, 200);
					let t97 = splat(4u32);
					let t98: R<1> = R([vceqq_u32(t96[0], t97[0])]);
					let mut t99 = Z1;
					let t100: R<1> = R([vandq_u32(t80[0], t98[0])]);
					let t101: R<1> = R([vbicq_u32(t80[0], t98[0])]);
					if any(&t100) {
						let t102 = ix_on(t100, t67);
						let t103 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t102, 200);
						let t104: R<1>;
						let t105 = bits(&t100);
						if t105.count_ones() <= 2 {
							let t106 = core::mem::transmute::<R<1>, [u32; 16]>(t103);
							let mut t107 = [0u32; 16];
							let mut t108 = t105;
							while t108 != 0 {
								let j = t108.trailing_zeros() as usize;
								t108 &= t108 - 1;
								let t109 = i46bbd718f10b34e1(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t106[j]);
								t107[j] = t109;
							}
							t104 = core::mem::transmute::<[u32; 16], R<1>>(t107);
						} else {
							let t110: R<1> = R([vmulq_u32(t67[0], vdupq_n_u32(200))]);
							let t111: R<1> = R([vmulhiq_u32(t67[0], vdupq_n_u32(200))]);
							let t112 = cat_w(lo(t110), lo(t111));
							let t113 = splat64(x0b as usize as u64) + t112;
							let t114 = cat_w(lo(t113), hi(t113));
							t104 = i6f93f05bd9060bb2(l, lid0, t100, t114, t103);
						}
						t99 = R([vbslq_u32(t100[0], t104[0], t99[0])]);
					}
					if any(&t101) {
						let t115 = ix_on(t101, t67);
						let t116 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t115, 200);
						let t117 = splat(5u32);
						let t118: R<1> = R([vceqq_u32(t116[0], t117[0])]);
						let mut t119 = Z1;
						let t120: R<1> = R([vandq_u32(t101[0], t118[0])]);
						let t121: R<1> = R([vbicq_u32(t101[0], t118[0])]);
						if any(&t120) {
							let t122 = ix_on(t120, t67);
							let t123 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t122, 200);
							let t124 = ix_on(t120, t67);
							let t125 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(32u64 as usize) as *const u8, t124, 200);
							let t126 = ix_on(t120, t67);
							let t127 = ld_u32(x0b.wrapping_add(172u64 as usize) as *const u8, t126, 200);
							let t128: R<1> = R([t127[0]]);
							let t129 = t125 + cat_w(t128, Z1);
							let t130 = ix_on(t120, t67);
							let t131 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t130, 200);
							let t132: R<2>;
							let t133 = bits(&t120);
							if t133.count_ones() <= 2 {
								let t134 = core::mem::transmute::<R<2>, [u32; 32]>(t129);
								let t135 = core::mem::transmute::<R<1>, [u32; 16]>(t131);
								let mut t136 = [0u32; 32];
								let mut t137 = t133;
								while t137 != 0 {
									let j = t137.trailing_zeros() as usize;
									t137 &= t137 - 1;
									let t138 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t134[16 + j] as u64) << 32 | t134[j] as u64) as u64 as usize as *const u8, t135[j]);
									let t139: u64 = t138 as u64;
									t136[j] = t139 as u32;
									t136[16 + j] = (t139 >> 32) as u32;
								}
								t132 = core::mem::transmute::<[u32; 32], R<2>>(t136);
							} else {
								t132 = icfc42eae69312c46(l, lid0, t120, t129, t131);
							}
							let t140: R<1> = R([t132[0]]);
							let t141: R<1> = R([vaddq_u32(t123[0], t140[0])]);
							t119 = R([vbslq_u32(t120[0], t141[0], t119[0])]);
						}
						if any(&t121) {
							let t142 = ix_on(t121, t67);
							let t143 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t142, 200);
							t119 = R([vbslq_u32(t121[0], t143[0], t119[0])]);
						}
						t99 = R([vbslq_u32(t101[0], t119[0], t99[0])]);
					}
					t78 = R([vbslq_u32(t80[0], t99[0], t78[0])]);
				}
				x3 = t78;
				let t144 = ix_on(t66, t67);
				let t145 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t144, 200);
				let t146 = t145;
				let t147: R<1> = R([vaddq_u32(t145[0], t76[0])]);
				let t148 = words1(t67);
				stj_u32(t66, t147, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t148[j] as usize * 200));
				let t149 = ix_on(t66, t67);
				let t150 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t149, 200);
				let t151: R<1> = R([vcltq_u32(x3[0], t150[0])]);
				let t152: R<1> = R([vbicq_u32(t66[0], t151[0])]);
				let mut t153: R<1> = t151;
				if any(&t152) {
					let t154 = ix_on(t152, t67);
					let t155 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(48u64 as usize) as *const u8, t154, 200);
					let t156: R<1> = R([vcgeq_u32(x3[0], t155[0])]);
					t153 = R([vbslq_u32(t152[0], t156[0], t153[0])]);
				}
				let t157: R<1> = R([vandq_u32(t66[0], t153[0])]);
				if any(&t157) {
					t73 = R([vorrq_u32(t73[0], t157[0])]);
				}
				let t158: R<1> = R([vbicq_u32(vandq_u32(t66[0], live[0]), t73[0])]);
				if any(&t158) {
					let t159 = ix_on(t158, t67);
					let t160 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t159, 200);
					let t161 = Z1;
					let t162: R<1> = R([vceqq_u32(t160[0], t161[0])]);
					let t163: R<1> = R([vandq_u32(t158[0], t162[0])]);
					let mut t164: R<1> = t162;
					if any(&t163) {
						let t165 = ix_on(t163, t67);
						let t166 = ld_u32(x0b.wrapping_add(168u64 as usize) as *const u8, t165, 200);
						let t167: R<1> = R([vmulq_u32(t67[0], vdupq_n_u32(200))]);
						let t168: R<1> = R([vmulhiq_u32(t67[0], vdupq_n_u32(200))]);
						let t169 = cat_w(lo(t167), lo(t168));
						let t170 = splat64(x0b as usize as u64) + t169;
						let t171 = cat_w(lo(t170), hi(t170));
						let t172 = ib276200924900654(l, lid0, t163, t171, x0b.wrapping_add(16u64 as usize), x0i, x3, t166);
						let t173 = splat(0i32 as u32);
						let t174: R<1> = R([vcneq_u32(t172[0], t173[0])]);
						t164 = R([vbslq_u32(t163[0], t174[0], t164[0])]);
					}
					let t175: R<1> = R([vandq_u32(t158[0], t164[0])]);
					if any(&t175) {
						let t176 = ix_on(t175, t67);
						let t177 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t176, 200);
						let t178 = words1(t67);
						stj_u32(t175, t177, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t178[j] as usize * 200));
						t73 = R([vorrq_u32(t73[0], t175[0])]);
					}
					let t179: R<1> = R([vbicq_u32(vandq_u32(t158[0], live[0]), t73[0])]);
					if any(&t179) {
						let t180 = ix_on(t179, t67);
						let t181 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t180, 200);
						let t182: R<1> = R([vmulq_u32(t67[0], vdupq_n_u32(200))]);
						let t183: R<1> = R([vmulhiq_u32(t67[0], vdupq_n_u32(200))]);
						let t184 = cat_w(lo(t182), lo(t183));
						let t185 = splat64(x0b as usize as u64) + t184;
						let t186 = cat_w(lo(t185), hi(t185));
						let t187 = ib276200924900654(l, lid0, t179, t186, x0b.wrapping_add(16u64 as usize), x0i, x3, t181);
						let t188 = splat(0i32 as u32);
						let t189: R<1> = R([vcneq_u32(t187[0], t188[0])]);
						let t190: R<1> = R([vbicq_u32(t179[0], t189[0])]);
						let mut t191: R<1> = t189;
						if any(&t190) {
							let t192: R<1> = R([vmulq_u32(t67[0], vdupq_n_u32(200))]);
							let t193: R<1> = R([vmulhiq_u32(t67[0], vdupq_n_u32(200))]);
							let t194 = cat_w(lo(t192), lo(t193));
							let t195 = splat64(x0b as usize as u64) + t194;
							let t196 = cat_w(lo(t195), hi(t195));
							let t197 = i2b6a2c35a91a1c11(l, lid0, t190, t196, x0b.wrapping_add(16u64 as usize), x0i, x3);
							t191 = R([vbslq_u32(t190[0], t197[0], t191[0])]);
						}
						let t198: R<1> = R([vandq_u32(t179[0], t191[0])]);
						if any(&t198) {
							let t199 = ix_on(t198, t67);
							let t200 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t199, 200);
							i3209f188cf4be756(l, lid0, t198, t200, 1u32);
							t73 = R([vorrq_u32(t73[0], t198[0])]);
						}
						let t201: R<1> = R([vbicq_u32(vandq_u32(t179[0], live[0]), t73[0])]);
						if any(&t201) {
							let t202 = ix_on(t201, t67);
							let t203 = ld_u64(x0b as *const u8, t202, 200);
							let t204 = ix_on(t201, t67);
							let t205 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t204, 200);
							let t206 = ix_on(t201, t67);
							let t207 = ld_u32(x0b.wrapping_add(144u64 as usize) as *const u8, t206, 200);
							let t208 = i59a07c437b9f869d(l, lid0, t201, t203, t205, t207, x0b.wrapping_add(16u64 as usize), x0i, x3);
							let t209: R<1> = R([vandq_u32(t201[0], t208[0])]);
							if any(&t209) {
								let t210 = ix_on(t209, t67);
								let t211 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t210, 200);
								i3209f188cf4be756(l, lid0, t209, t211, 1u32);
								res = R([vbslq_u32(t209[0], x3[0], res[0])]);
								live = R([vbicq_u32(live[0], t209[0])]);
							}
							let t212: R<1> = R([vbicq_u32(vandq_u32(t201[0], live[0]), t73[0])]);
							if any(&t212) {
								let t213 = ix_on(t212, t67);
								let t214 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t213, 200);
								i2582da0fffb99794(l, lid0, t212, t214, 1u32);
							}
						}
					}
				}
				t66 = R([vandq_u32(t66[0], live[0])]);
			}
			let t215: R<1> = R([vbicq_u32(vandq_u32(t65[0], live[0]), t2[0])]);
			if any(&t215) {
				let t216 = iota(x0i);
				let t217 = ix_on(t215, t216);
				let t218 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t217, 200);
				let t219 = splat(4294967295u32);
				let t220: R<1> = R([vceqq_u32(t218[0], t219[0])]);
				let t221: R<1> = R([vandq_u32(t215[0], t220[0])]);
				{
					res = R([vbslq_u32(t221[0], t219[0], res[0])]);
					live = R([vbicq_u32(live[0], t221[0])]);
				}
				let t222: R<1> = R([vbicq_u32(vandq_u32(t215[0], live[0]), t2[0])]);
				if any(&t222) {
					let t223 = ix_on(t222, t216);
					let t224 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t223, 200);
					if1f8246af0055d1d(l, lid0, t222, x0b, x0i, t224);
				}
			}
		}
		let t225: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	res
}

/// `consolidate_segments_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22c321f317a24b5c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = id6527c2488aacb83(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i6d30d9ffd7f7b44d(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `clif_f16_width`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22e068d52b8a7e04(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 29], x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i3cd5bf6e32d1a0bd(l, lid0, live, x0, &mut (*x1), 16u32);
	let t1: R<1> = R([vshlq_u32(t0[0], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x2) & 31) as i32)))]);
	let t2 = splat(15u32);
	res = R([vandq_u32(t1[0], t2[0])]);
	return res;
}

/// `wv_map_entry`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22fad580749bb094(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2b: *const u8, x2i: u32, x3: R<1>, x4: &mut [R<2>; 16], x5: R<1>) -> R<1> {
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x10] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t1, 120);
	let t3 = t2 + splat64(360u64);
	x6 = lda_u32(t3, live);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(x6[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		res = R([vbslq_u32(t6[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t7 = splat(1u32);
		x7 = R([vsubq_u32(x6[0], t7[0])]);
		let t8 = i2f97b9ecdb8f40d5(l, lid0, live, x3, &mut (*x4), x5);
		x8 = R([vandq_u32(t8[0], x7[0])]);
		x9 = 0u32;
		let mut t9 = live;
		loop {
			let t10 = splat(x9);
			let t11: R<1> = R([vcleq_u32(t10[0], x7[0])]);
			t9 = R([vandq_u32(t9[0], t11[0])]);
			if !any(&t9) { break; }
			let t12 = ix_on(t9, t0);
			let t13 = ld_u64(x2b.wrapping_add(16u64 as usize) as *const u8, t12, 120);
			let t14 = splat(4u32);
			let t15: R<1> = R([vmulq_u32(t14[0], x8[0])]);
			let t16 = splat(328u32);
			let t17: R<1> = R([vaddq_u32(t16[0], t15[0])]);
			let t18: R<1> = R([t17[0]]);
			let t19 = t13 + cat_w(t18, Z1);
			x10 = lda_u32(t19, t9);
			let t20: R<1> = R([vceqq_u32(x10[0], t4[0])]);
			let t21: R<1> = R([vandq_u32(t9[0], t20[0])]);
			{
				res = R([vbslq_u32(t21[0], t4[0], res[0])]);
				live = R([vbicq_u32(live[0], t21[0])]);
			}
			let t22: R<1> = R([vandq_u32(t9[0], live[0])]);
			if any(&t22) {
				let t23: R<1> = R([vshlq_u32(x10[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
				let t24 = splat(7u32);
				let t25: R<1> = R([vandq_u32(t23[0], t24[0])]);
				let t26: R<1> = R([vceqq_u32(t25[0], x3[0])]);
				let t27: R<1> = R([vandq_u32(t22[0], t26[0])]);
				let mut t28: R<1> = t26;
				if any(&t27) {
					let t29 = i112db50a95c06f76(l, lid0, t27, x0, x1, x2b, x2i, x3, x10, &mut (*x4), x5);
					t28 = R([vbslq_u32(t27[0], t29[0], t28[0])]);
				}
				let t30: R<1> = R([vandq_u32(t22[0], t28[0])]);
				{
					res = R([vbslq_u32(t30[0], x10[0], res[0])]);
					live = R([vbicq_u32(live[0], t30[0])]);
				}
				let t31: R<1> = R([vandq_u32(t22[0], live[0])]);
				if any(&t31) {
					let t32: R<1> = R([vaddq_u32(x8[0], t7[0])]);
					x8 = R([vandq_u32(t32[0], x7[0])]);
				}
			}
			let t33: R<1> = R([vandq_u32(t9[0], live[0])]);
			let t34 = x9;
			x9 = x9.wrapping_add(1u32);
			t9 = R([vandq_u32(t9[0], live[0])]);
		}
		if any(&live) {
			res = R([vbslq_u32(live[0], t4[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `pl_kf`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i230c7944570ccdf1(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8) -> [u8; 48] {
    let a0: u64 = (x1 as *const u64).read_unaligned();
    let a1: u64 = (x1.wrapping_add(8usize) as *const u64).read_unaligned();
    let a2: u64 = (x1.wrapping_add(16usize) as *const u64).read_unaligned();
    let a3: u64 = (x1.wrapping_add(24usize) as *const u64).read_unaligned();
    let a4: u64 = (x1.wrapping_add(32usize) as *const u64).read_unaligned();
    let a5: u64 = (x1.wrapping_add(40usize) as *const u64).read_unaligned();
    let a6: u64 = (x1.wrapping_add(48usize) as *const u64).read_unaligned();
    let a7: u64 = (x1.wrapping_add(56usize) as *const u64).read_unaligned();
    let a8: u64 = (x1.wrapping_add(64usize) as *const u64).read_unaligned();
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
	let mut live = k;
	let mut res: [u8; 48] = [0u8; 48];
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
	x2_40 = if6753cef51633a2d(l, lid0, live, a8);
	let mut t0 = [0u8; 48];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x2_0);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t0.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t0.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
	(t0.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
	(t0.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
	(t0.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
	(t0.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
	(t0.as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40);
	(t0.as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44);
	res = (t0.as_ptr() as *const [u8; 48]).read_unaligned();
	return res;
}

/// `clif_f16_column`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i232915115eac4db6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i8efd9c99f6e4b838(l, lid0, live, x0, x1, 40u32);
	let t1 = icf82ceb38bc2948b(l, lid0, live, x0, x1, 0u32);
	x4 = x3.wrapping_mul(t0).wrapping_add(t1);
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t2 = i8efd9c99f6e4b838(l, lid0, live, x0, x1, 4u32);
	x5 = i5a8e63d4f8652547(l, lid0, live, t2.wrapping_sub(x3.wrapping_shl(10u32 as u32)), 1024u32);
	let t3 = icf82ceb38bc2948b(l, lid0, live, x0, x1, x2);
	res = x4.wrapping_add(x5.wrapping_mul(t3));
	return res;
}

/// `sk_hash`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2359ab7ea0ed9f54(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i524dbc1ccc23b93c(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u32, x0);
	return res;
}

/// `wv_xvalue`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i238841eeb165bd8b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(40usize).wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a5: *const u8 = (x0 as *const *const u8).read_unaligned();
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
		let t7 = splat(4u32);
		let t8: R<1> = R([vaddq_u32(t7[0], x2[0])]);
		let t9: R<1>;
		let t10 = bits(&t6);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<1>, [u32; 16]>(t8);
			let mut t12 = [0u32; 16];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), a1, a2, t11[j]);
				t12[j] = t14;
			}
			t9 = core::mem::transmute::<[u32; 16], R<1>>(t12);
		} else {
			let t15 = splat64(a1 as usize as u64);
			let t16 = splat(a2);
			t9 = i5eb6b67aede8ef98(l, lid0, t6, t15, t16, t8);
		}
		let t17 = ix_on(t6, t9);
		let t18 = ld_u32(a1 as *const u8, t17, 1);
		let t19: R<2>;
		let t20 = bits(&t6);
		if t20.count_ones() <= 2 {
			let t21 = core::mem::transmute::<R<1>, [u32; 16]>(t18);
			let mut t22 = [0u32; 32];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i358eb926e38b5413(l, lid0, splat(u32::MAX), a0, t21[j]);
				let t25: u64 = t24 as u64;
				t22[j] = t25 as u32;
				t22[16 + j] = (t25 >> 32) as u32;
			}
			t19 = core::mem::transmute::<[u32; 32], R<2>>(t22);
		} else {
			let t26 = splat64(a0 as usize as u64);
			t19 = i161679ae21517bdb(l, lid0, t6, t26, t18);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t6[0], t19[r], res[r])));
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t27: R<1>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let mut t29 = [0u32; 16];
			let mut t30 = t28;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), a1, a2, 0u32);
				t29[j] = t31;
			}
			t27 = core::mem::transmute::<[u32; 16], R<1>>(t29);
		} else {
			let t32 = ida1ddee9d697f8f3(l, lid0, live, a1, a2, 0u32);
			t27 = splat(t32);
		}
		let t33 = ix_on(live, t27);
		let t34 = ld_u32(a1 as *const u8, t33, 1);
		let t35: R<1>;
		let t36 = bits(&live);
		if t36.count_ones() <= 2 {
			let t37 = core::mem::transmute::<R<1>, [u32; 16]>(t34);
			let t38 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t39 = [0u32; 16];
			let mut t40 = t36;
			while t40 != 0 {
				let j = t40.trailing_zeros() as usize;
				t40 &= t40 - 1;
				let t41 = i9dffd2ab33210322(l, lid0, splat(u32::MAX), a3, t37[j], t38[j]);
				t39[j] = t41;
			}
			t35 = core::mem::transmute::<[u32; 16], R<1>>(t39);
		} else {
			let t42 = splat64(a3 as usize as u64);
			t35 = i21bfdb6cd051c4a6(l, lid0, live, t42, t34, x2);
		}
		x4 = t35;
		let t43: R<1>;
		let t44 = bits(&live);
		if t44.count_ones() <= 2 {
			let t45 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t46 = [0u32; 16];
			let mut t47 = t44;
			while t47 != 0 {
				let j = t47.trailing_zeros() as usize;
				t47 &= t47 - 1;
				let t48 = i45f0b33370fd0a0b(l, lid0, splat(u32::MAX), a3, t45[j]);
				t46[j] = t48;
			}
			t43 = core::mem::transmute::<[u32; 16], R<1>>(t46);
		} else {
			let t49 = splat64(a3 as usize as u64);
			t43 = i7c06c1558ed043dc(l, lid0, live, t49, x4);
		}
		let t50: R<1>;
		let t51 = bits(&live);
		if t51.count_ones() <= 2 {
			let t52 = core::mem::transmute::<R<1>, [u32; 16]>(t43);
			let mut t53 = [0u32; 16];
			let mut t54 = t51;
			while t54 != 0 {
				let j = t54.trailing_zeros() as usize;
				t54 &= t54 - 1;
				let t55 = ia84cdeba6a5c086c(l, lid0, splat(u32::MAX), a4, t52[j]);
				t53[j] = vgetq_lane_u32::<0>(t55[0]);
			}
			t50 = core::mem::transmute::<[u32; 16], R<1>>(t53);
		} else {
			let t56 = splat64(a4 as usize as u64);
			t50 = id498eff907f92423(l, lid0, live, t56, t43);
		}
		x5 = t50;
		let t57: R<1>;
		let t58 = bits(&live);
		if t58.count_ones() <= 2 {
			let t59 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t60 = [0u32; 16];
			let mut t61 = t58;
			while t61 != 0 {
				let j = t61.trailing_zeros() as usize;
				t61 &= t61 - 1;
				let t62 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), a3, t59[j]);
				t60[j] = t62;
			}
			t57 = core::mem::transmute::<[u32; 16], R<1>>(t60);
		} else {
			let t63 = splat64(a3 as usize as u64);
			t57 = i4e7f85ed6c92bde8(l, lid0, live, t63, x4);
		}
		let t64 = splat(2u32);
		let t65: R<1> = R([vceqq_u32(t57[0], t64[0])]);
		let mut t66 = Z1;
		let t67: R<1> = R([vandq_u32(live[0], t65[0])]);
		let t68: R<1> = R([vbicq_u32(live[0], t65[0])]);
		if any(&t67) {
			let t69: R<1>;
			let t70 = bits(&t67);
			if t70.count_ones() <= 2 {
				let t71 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t72 = [0u32; 16];
				let mut t73 = t70;
				while t73 != 0 {
					let j = t73.trailing_zeros() as usize;
					t73 &= t73 - 1;
					let t74 = i9485cf7ab08bfcc9(l, lid0, splat(u32::MAX), a4, x0.wrapping_add(40usize), t71[j]);
					t72[j] = t74;
				}
				t69 = core::mem::transmute::<[u32; 16], R<1>>(t72);
			} else {
				let t75 = splat64(a4 as usize as u64);
				t69 = i5c6150a3302bb63d(l, lid0, t67, t75, x0.wrapping_add(40usize), x5);
			}
			t66 = R([vbslq_u32(t67[0], t69[0], t66[0])]);
		}
		{
			let t76 = splat(4294967295u32);
			t66 = R([vbslq_u32(t68[0], t76[0], t66[0])]);
		}
		x6 = t66;
		let t77 = splat(4294967295u32);
		let t78: R<1> = R([vcneq_u32(x6[0], t77[0])]);
		let t79: R<1> = R([vandq_u32(live[0], t78[0])]);
		if any(&t79) {
			let t80: R<2>;
			let t81 = bits(&t79);
			if t81.count_ones() <= 2 {
				let t82 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let mut t83 = [0u32; 32];
				let mut t84 = t81;
				while t84 != 0 {
					let j = t84.trailing_zeros() as usize;
					t84 &= t84 - 1;
					let t85 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), a5, x0.wrapping_add(40usize), t82[j]);
					let t86: u64 = t85 as usize as u64;
					t83[j] = t86 as u32;
					t83[16 + j] = (t86 >> 32) as u32;
				}
				t80 = core::mem::transmute::<[u32; 32], R<2>>(t83);
			} else {
				let t87 = splat64(a5 as usize as u64);
				t80 = i47f9d3a0f3fe4c62(l, lid0, t79, t87, x0.wrapping_add(40usize), x6);
			}
			let t88 = splat(4u32);
			let t89: R<1> = R([vaddq_u32(t88[0], x2[0])]);
			let t90: R<1>;
			let t91 = bits(&t79);
			if t91.count_ones() <= 2 {
				let t92 = core::mem::transmute::<R<1>, [u32; 16]>(t89);
				let mut t93 = [0u32; 16];
				let mut t94 = t91;
				while t94 != 0 {
					let j = t94.trailing_zeros() as usize;
					t94 &= t94 - 1;
					let t95 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), a1, a2, t92[j]);
					t93[j] = t95;
				}
				t90 = core::mem::transmute::<[u32; 16], R<1>>(t93);
			} else {
				let t96 = splat64(a1 as usize as u64);
				let t97 = splat(a2);
				t90 = i5eb6b67aede8ef98(l, lid0, t79, t96, t97, t89);
			}
			let t98 = ix_on(t79, t90);
			let t99 = ld_u32(a1 as *const u8, t98, 1);
			let t100: R<2>;
			let t101 = bits(&t79);
			if t101.count_ones() <= 2 {
				let t102 = core::mem::transmute::<R<2>, [u32; 32]>(t80);
				let t103 = core::mem::transmute::<R<1>, [u32; 16]>(t99);
				let t104 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut t105 = [0u32; 32];
				let mut t106 = t101;
				while t106 != 0 {
					let j = t106.trailing_zeros() as usize;
					t106 &= t106 - 1;
					let t107 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t102[16 + j] as u64) << 32 | t102[j] as u64) as usize as *const u8, t103[j], t104[j]);
					let t108: u64 = t107 as u64;
					t105[j] = t108 as u32;
					t105[16 + j] = (t108 >> 32) as u32;
				}
				t100 = core::mem::transmute::<[u32; 32], R<2>>(t105);
			} else {
				t100 = ida10d64194e4ab8c(l, lid0, t79, t80, t99, x3);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t79[0], t100[r], res[r])));
			live = R([vbicq_u32(live[0], t79[0])]);
		}
		if any(&live) {
			let t109: R<1>;
			let t110 = bits(&live);
			if t110.count_ones() <= 2 {
				let mut t111 = [0u32; 16];
				let mut t112 = t110;
				while t112 != 0 {
					let j = t112.trailing_zeros() as usize;
					t112 &= t112 - 1;
					let t113 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), a1, a2, 2u32);
					t111[j] = t113;
				}
				t109 = core::mem::transmute::<[u32; 16], R<1>>(t111);
			} else {
				let t114 = ida1ddee9d697f8f3(l, lid0, live, a1, a2, 2u32);
				t109 = splat(t114);
			}
			let t115 = ix_on(live, t109);
			x7 = ld_u32(a1 as *const u8, t115, 1);
			let t116: R<1>;
			let t117 = bits(&live);
			if t117.count_ones() <= 2 {
				let t118 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut t119 = [0u32; 16];
				let mut t120 = t117;
				while t120 != 0 {
					let j = t120.trailing_zeros() as usize;
					t120 &= t120 - 1;
					let t121 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), a3, t118[j]);
					t119[j] = t121;
				}
				t116 = core::mem::transmute::<[u32; 16], R<1>>(t119);
			} else {
				let t122 = splat64(a3 as usize as u64);
				t116 = i4e7f85ed6c92bde8(l, lid0, live, t122, x4);
			}
			let t123: R<1> = R([vceqq_u32(t116[0], t64[0])]);
			let t124: R<1> = R([vandq_u32(live[0], t123[0])]);
			let mut t125: R<1> = t123;
			if any(&t124) {
				let t126: R<1>;
				let t127 = bits(&t124);
				if t127.count_ones() <= 2 {
					let t128 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut t129 = [0u32; 16];
					let mut t130 = t127;
					while t130 != 0 {
						let j = t130.trailing_zeros() as usize;
						t130 &= t130 - 1;
						let t131 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), a3, t128[j]);
						t129[j] = if t131 { u32::MAX } else { 0 };
					}
					t126 = core::mem::transmute::<[u32; 16], R<1>>(t129);
				} else {
					let t132 = splat64(a3 as usize as u64);
					t126 = i9b718872bf565273(l, lid0, t124, t132, x4);
				}
				t125 = R([vbslq_u32(t124[0], t126[0], t125[0])]);
			}
			let t133: R<1> = R([vandq_u32(live[0], t125[0])]);
			{
				let t134: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x7[0])))]);
				x7 = R([vbslq_u32(t133[0], t134[0], x7[0])]);
			}
			let t135 = splat(4u32);
			let t136: R<1> = R([vaddq_u32(t135[0], x2[0])]);
			let t137: R<1>;
			let t138 = bits(&live);
			if t138.count_ones() <= 2 {
				let t139 = core::mem::transmute::<R<1>, [u32; 16]>(t136);
				let mut t140 = [0u32; 16];
				let mut t141 = t138;
				while t141 != 0 {
					let j = t141.trailing_zeros() as usize;
					t141 &= t141 - 1;
					let t142 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), a1, a2, t139[j]);
					t140[j] = t142;
				}
				t137 = core::mem::transmute::<[u32; 16], R<1>>(t140);
			} else {
				let t143 = splat64(a1 as usize as u64);
				let t144 = splat(a2);
				t137 = i5eb6b67aede8ef98(l, lid0, live, t143, t144, t136);
			}
			let t145 = ix_on(live, t137);
			x8 = ld_u32(a1 as *const u8, t145, 1);
			let t146: R<1>;
			let t147 = bits(&live);
			if t147.count_ones() <= 2 {
				let t148 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t149 = [0u32; 16];
				let mut t150 = t147;
				while t150 != 0 {
					let j = t150.trailing_zeros() as usize;
					t150 &= t150 - 1;
					let t151 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), a4, x0.wrapping_add(40usize), t148[j]);
					t149[j] = t151;
				}
				t146 = core::mem::transmute::<[u32; 16], R<1>>(t149);
			} else {
				let t152 = splat64(a4 as usize as u64);
				t146 = ifeda5e1fd5dff5b0(l, lid0, live, t152, x0.wrapping_add(40usize), x5);
			}
			x9 = t146;
			let t153 = splat(2147483648u32);
			let t154: R<1> = R([vandq_u32(x8[0], t153[0])]);
			let t155 = Z1;
			let t156: R<1> = R([vcneq_u32(t154[0], t155[0])]);
			let t157: R<1> = R([vcneq_u32(x9[0], t77[0])]);
			let t158: R<1> = R([vandq_u32(t156[0], t157[0])]);
			let t159: R<1> = R([vandq_u32(live[0], t158[0])]);
			if any(&t159) {
				let t160: R<2>;
				let t161 = bits(&t159);
				if t161.count_ones() <= 2 {
					let t162 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
					let t163 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
					let t164 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
					let mut t165 = [0u32; 32];
					let mut t166 = t161;
					while t166 != 0 {
						let j = t166.trailing_zeros() as usize;
						t166 &= t166 - 1;
						let t167 = i303338d114a2f49b(l, lid0, splat(u32::MAX), a5, x0.wrapping_add(40usize), t162[j], t163[j], t164[j]);
						let t168: u64 = t167 as u64;
						t165[j] = t168 as u32;
						t165[16 + j] = (t168 >> 32) as u32;
					}
					t160 = core::mem::transmute::<[u32; 32], R<2>>(t165);
				} else {
					let t169 = splat64(a5 as usize as u64);
					t160 = i7a1e50be317dea3c(l, lid0, t159, t169, x0.wrapping_add(40usize), x9, x8, x3);
				}
				res = R(core::array::from_fn(|r| vbslq_u32(t159[0], t160[r], res[r])));
				live = R([vbicq_u32(live[0], t159[0])]);
			}
			if any(&live) {
				let t170: R<1>;
				let t171 = bits(&live);
				if t171.count_ones() <= 2 {
					let t172 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut t173 = [0u32; 16];
					let mut t174 = t171;
					while t174 != 0 {
						let j = t174.trailing_zeros() as usize;
						t174 &= t174 - 1;
						let t175 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), a3, t172[j]);
						t173[j] = t175;
					}
					t170 = core::mem::transmute::<[u32; 16], R<1>>(t173);
				} else {
					let t176 = splat64(a3 as usize as u64);
					t170 = i4e7f85ed6c92bde8(l, lid0, live, t176, x4);
				}
				let t177: R<1>;
				let t178 = bits(&live);
				if t178.count_ones() <= 2 {
					let t179 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let t180 = core::mem::transmute::<R<1>, [u32; 16]>(t170);
					let t181 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
					let mut t182 = [0u32; 16];
					let mut t183 = t178;
					while t183 != 0 {
						let j = t183.trailing_zeros() as usize;
						t183 &= t183 - 1;
						let t184 = i754bee682957cf06(l, lid0, splat(u32::MAX), x0, t179[j], t180[j], t181[j] as i32);
						t182[j] = t184;
					}
					t177 = core::mem::transmute::<[u32; 16], R<1>>(t182);
				} else {
					t177 = i33fb54cffa732130(l, lid0, live, x0, x5, t170, x7);
				}
				x10 = t177;
				let t185 = splat64(a5 as usize as u64);
				let t186 = splat64(a4 as usize as u64);
				let t187 = i689666e227234cb2(l, lid0, live, t185, t186, x5, x10, x8, x3);
				res = R(core::array::from_fn(|r| vbslq_u32(live[0], t187[r], res[r])));
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `enc_field_bits`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23cab893f6e9a37b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>, x3: R<1>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	let t0: R<1> = R([vshlq_n_u32::<6>(x3[0])]);
	let t1: R<1> = R([vshrq_n_u32::<26>(x3[0])]);
	x4 = cat_w(t0, t1);
	let t2 = x4 + splat64(64u64);
	let t3 = ge64(x0, t2);
	let t4: R<1> = R([x1[0]]);
	let t5 = x0 + cat_w(t4, Z1);
	let t6 = ge64(x4, t5);
	let t7: R<1> = R([vorrq_u32(t3[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	{
		let t9 = splat64(0u64);
		res = R(core::array::from_fn(|r| vbslq_u32(t8[0], t9[r], res[r])));
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t10 = ge64(x0, x4);
		let mut t11 = Z2;
		let t12: R<1> = R([vandq_u32(live[0], t10[0])]);
		let t13: R<1> = R([vbicq_u32(live[0], t10[0])]);
		{
			let t14 = x0 - x4;
			let t15: R<1> = R([t14[0]]);
			let t16: R<1> = R([t15[0]]);
			let t17 = shlv64(x2, t16);
			t11 = R(core::array::from_fn(|r| vbslq_u32(t12[0], t17[r], t11[r])));
		}
		{
			let t18 = x4 - x0;
			let t19: R<1> = R([t18[0]]);
			let t20: R<1> = R([t19[0]]);
			let t21 = shrv64(x2, t20);
			t11 = R(core::array::from_fn(|r| vbslq_u32(t13[0], t21[r], t11[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t11[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_bound`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23d02c3cd76ee021(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: R<1>, x10: u32) -> R<1> {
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
		let t5 = i415c3212da034478(l, lid0, t2, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t3, t4);
		res = R([vbslq_u32(t2[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t6: R<1>;
		let t7 = bits(&live);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 0u32);
				t8[j] = t10;
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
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
			let t18 = core::mem::transmute::<R<1>, [u32; 16]>(t15);
			let mut t19 = [0u32; 16];
			let mut t20 = t17;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i40d7fc972253f69e(l, lid0, splat(u32::MAX), x1, t18[j]);
				t19[j] = t21;
			}
			t16 = core::mem::transmute::<[u32; 16], R<1>>(t19);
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
					let t40 = i415c3212da034478(l, lid0, t38, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t39, t22);
					res = R([vbslq_u32(t38[0], t40[0], res[0])]);
					live = R([vbicq_u32(live[0], t38[0])]);
				}
				let t41: R<1> = R([vandq_u32(t32[0], live[0])]);
				if any(&t41) {
					let t42: R<1>;
					let t43 = bits(&t41);
					if t43.count_ones() <= 2 {
						let mut t44 = [0u32; 16];
						let mut t45 = t43;
						while t45 != 0 {
							let j = t45.trailing_zeros() as usize;
							t45 &= t45 - 1;
							let t46 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 1u32);
							t44[j] = t46;
						}
						t42 = core::mem::transmute::<[u32; 16], R<1>>(t44);
					} else {
						let t47 = splat64(x7 as usize as u64);
						let t48 = iota(x8);
						t42 = i5eb6b67aede8ef98(l, lid0, t41, t47, t48, t33);
					}
					let t49 = ix_on(t41, t42);
					x12 = ld_u32(x7 as *const u8, t49, 1);
					let t50 = i5aa889cdaaf7eb40(l, lid0, t41, arg0, x2, x12, x3, a0);
					let t51: R<2>;
					let t52 = bits(&t41);
					if t52.count_ones() <= 2 {
						let t53 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
						let mut t54 = [0u32; 32];
						let mut t55 = t52;
						while t55 != 0 {
							let j = t55.trailing_zeros() as usize;
							t55 &= t55 - 1;
							let t56 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x2, t53[j]);
							let t57: u64 = t56 as u64;
							t54[j] = t57 as u32;
							t54[16 + j] = (t57 >> 32) as u32;
						}
						t51 = core::mem::transmute::<[u32; 32], R<2>>(t54);
					} else {
						t51 = iad27f547e8f12d89(l, lid0, t41, x2, x12);
					}
					let t58: R<1>;
					let t59 = bits(&t41);
					if t59.count_ones() <= 2 {
						let t60 = core::mem::transmute::<R<2>, [u32; 32]>(t51);
						let t61 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let mut t62 = [0u32; 16];
						let mut t63 = t59;
						while t63 != 0 {
							let j = t63.trailing_zeros() as usize;
							t63 &= t63 - 1;
							let t64: *const u8 = ((t50.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t65 = i8ff8156ea2fb0ac9(l, lid0, x1, t64, ((t60[16 + j] as u64) << 32 | t60[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t61[j]);
							t62[j] = vgetq_lane_u32::<0>(t65[0]);
						}
						t58 = core::mem::transmute::<[u32; 16], R<1>>(t62);
					} else {
						let t66 = iota(0u32);
						let t67: R<1> = R([vmulq_u32(t66[0], vdupq_n_u32(176))]);
						let t68: R<1> = R([vmulhiq_u32(t66[0], vdupq_n_u32(176))]);
						let t69 = cat_w(lo(t67), lo(t68));
						let t70 = splat64((t50.as_ptr() as *const u8) as usize as u64) + t69;
						let t71 = cat_w(lo(t70), hi(t70));
						t58 = i5a04d7a6df6c4843(l, lid0, t41, x1, t71, t51, x7, x8, x9);
					}
					res = R([vbslq_u32(t41[0], t58[0], res[0])]);
					live = R([vbicq_u32(live[0], t41[0])]);
				}
			}
		}
		if any(&live) {
			let t72 = splat(1u32);
			let t73: R<1> = R([vceqq_u32(x11[0], t72[0])]);
			let t74: R<1> = R([vandq_u32(live[0], t73[0])]);
			if any(&t74) {
				let t75 = splat64(x4 as usize as u64);
				let t76 = iota(x8);
				let t77 = ia5cf6af0419e359e(l, lid0, t74, arg0, x1, t75, x7, t76, x6);
				let t78 = i90b7ad6bc78d1250(l, lid0, t74, t77.as_ptr() as *const u8, 0u32, x9);
				res = R([vbslq_u32(t74[0], t78[0], res[0])]);
				live = R([vbicq_u32(live[0], t74[0])]);
			}
			if any(&live) {
				let t79 = splat(2u32);
				let t80: R<1> = R([vceqq_u32(x11[0], t79[0])]);
				let t81: R<1> = R([vandq_u32(live[0], t80[0])]);
				if any(&t81) {
					x14 = t22;
					x15 = t22;
					let t82 = splat64(x4 as usize as u64);
					let t83 = iota(x8);
					let t84 = ia5cf6af0419e359e(l, lid0, t81, arg0, x1, t82, x7, t83, x6);
					let t85 = t84.as_ptr() as *const u8;
					let t86 = ifc4a15d0404055b4(l, lid0, t81, t85, 0u32, x9, &mut x14, &mut x15);
					res = R([vbslq_u32(t81[0], x14[0], res[0])]);
					live = R([vbicq_u32(live[0], t81[0])]);
				}
				if any(&live) {
					let t87 = splat(3u32);
					let t88: R<1> = R([vceqq_u32(x11[0], t87[0])]);
					let t89 = splat(4u32);
					let t90: R<1> = R([vceqq_u32(x11[0], t89[0])]);
					let t91: R<1> = R([vorrq_u32(t88[0], t90[0])]);
					let t92: R<1> = R([vandq_u32(live[0], t91[0])]);
					{
						res = R([vbslq_u32(t92[0], t72[0], res[0])]);
						live = R([vbicq_u32(live[0], t92[0])]);
					}
					if any(&live) {
						let t93 = splat64(0u64);
						let t94 = i415c3212da034478(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t93, t22);
						res = R([vbslq_u32(live[0], t94[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `clif_t_mask`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23d466352d98c3fc(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) >= (8u32)) {
		t0 = !0u64;
	} else {
		t0 = 1u64.wrapping_shl((x0.wrapping_mul(8u32) as u64) as u32).wrapping_sub(1u64);
	}
	res = t0;
	return res;
}

/// `ch_sj`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23e7bf80acfcc569(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(a0 as usize as u64);
	let t1 = splat(a1);
	let t2 = splat(3u32);
	res = ida951a5a039503cf(l, lid0, live, t0, t1, x1, t2);
	return res;
}

/// `atoms_find`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23f97d96a0505fb5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<2>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = ib4824771414547f4(l, lid0, live, x0, 0u32);
	let t0 = ib4824771414547f4(l, lid0, live, x0, 32u32);
	x4 = x3.wrapping_add(t0);
	x5 = ib4824771414547f4(l, lid0, live, x0, 48u32);
	x6 = if4f8b1f886891105(l, lid0, live, x0, 80u32, 8u32);
	let t1 = shr64(x2, 32u64 as u32);
	x7 = R([t1[0]]);
	let t2: R<1> = R([x2[0]]);
	let t3 = splat(x5);
	x8 = R([vandq_u32(t2[0], t3[0])]);
	let mut t4 = live;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t4 = R([vandq_u32(t4[0], t5[0])]);
		if !any(&t4) { break; }
		let t6 = splat(8u32);
		let t7: R<1> = R([vmulq_u32(t6[0], x8[0])]);
		let t8 = splat(x6);
		let t9: R<1> = R([vaddq_u32(t8[0], t7[0])]);
		let t10 = ix_on(t4, t9);
		x9 = ld_u32(a0 as *const u8, t10, 1);
		let t11 = Z1;
		let t12: R<1> = R([vceqq_u32(x9[0], t11[0])]);
		let t13: R<1> = R([vandq_u32(t4[0], t12[0])]);
		{
			let t14 = splat(4294967295u32);
			res = R([vbslq_u32(t13[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		let t15: R<1> = R([vandq_u32(t4[0], live[0])]);
		if any(&t15) {
			let t16 = splat(1u32);
			x10 = R([vsubq_u32(x9[0], t16[0])]);
			let t17: R<1> = R([vmulq_u32(t6[0], x8[0])]);
			let t18 = splat(x6);
			let t19: R<1> = R([vaddq_u32(t18[0], t17[0])]);
			let t20 = splat(4u32);
			let t21: R<1> = R([vaddq_u32(t19[0], t20[0])]);
			let t22 = ix_on(t15, t21);
			let t23 = ld_u32(a0 as *const u8, t22, 1);
			let t24: R<1> = R([vceqq_u32(t23[0], x7[0])]);
			let t25 = splat(x3);
			let t26: R<1> = R([vcgeq_u32(x10[0], t25[0])]);
			let t27: R<1> = R([vandq_u32(t24[0], t26[0])]);
			let t28 = splat(x4);
			let t29: R<1> = R([vcltq_u32(x10[0], t28[0])]);
			let t30: R<1> = R([vandq_u32(t27[0], t29[0])]);
			let t31: R<1> = R([vandq_u32(t15[0], t30[0])]);
			let mut t32: R<1> = t30;
			if any(&t31) {
				let t33 = splat(x3);
				let t34: R<1> = R([vsubq_u32(x10[0], t33[0])]);
				let t35: R<1>;
				let t36 = bits(&t31);
				if t36.count_ones() <= 2 {
					let t37 = core::mem::transmute::<R<1>, [u32; 16]>(t34);
					let mut t38 = [0u32; 16];
					let mut t39 = t36;
					while t39 != 0 {
						let j = t39.trailing_zeros() as usize;
						t39 &= t39 - 1;
						let t40 = i6b99e02ee02ffd4b(l, lid0, splat(u32::MAX), x0, t37[j], x1);
						t38[j] = vgetq_lane_u32::<0>(t40[0]);
					}
					t35 = core::mem::transmute::<[u32; 16], R<1>>(t38);
				} else {
					t35 = if086cd1c755c42e1(l, lid0, t31, x0, t34, x1);
				}
				t32 = R([vbslq_u32(t31[0], t35[0], t32[0])]);
			}
			let t41: R<1> = R([vandq_u32(t15[0], t32[0])]);
			{
				res = R([vbslq_u32(t41[0], x10[0], res[0])]);
				live = R([vbicq_u32(live[0], t41[0])]);
			}
		}
		let t42: R<1> = R([vandq_u32(t4[0], live[0])]);
		let t43 = splat(1u32);
		let t44: R<1> = R([vaddq_u32(x8[0], t43[0])]);
		let t45 = splat(x5);
		x8 = R([vandq_u32(t44[0], t45[0])]);
		t4 = R([vandq_u32(t4[0], live[0])]);
	}
	res
}

/// `blk`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23fa898e87babca6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0 = i063dfadfd87d1465(l, lid0, live, x0, x1);
	res = (t0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	return res;
}

/// `wv_index`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2427d80b1d72f8b1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let mut x4 = Z1;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = splat64(0i64 as u64);
	x4 = id95bbf101a5f5786(l, lid0, live, x0, x1);
	let mut t0 = live;
	let mut t1 = Z1;
	loop {
		let t2 = splat(4294967295u32);
		let t3: R<1> = R([vcneq_u32(x4[0], t2[0])]);
		t0 = R([vandq_u32(vbicq_u32(t0[0], t1[0]), t3[0])]);
		if !any(&t0) { break; }
		let t4 = splat(x2);
		let t5: R<1> = R([vceqq_u32(x4[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
		if any(&t6) {
			t1 = R([vorrq_u32(t1[0], t6[0])]);
		}
		let t7: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t1[0])]);
		if any(&t7) {
			let t8: R<1>;
			let t9 = bits(&t7);
			if t9.count_ones() <= 2 {
				let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut t11 = [0u32; 16];
				let mut t12 = t9;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					let t13 = i37b98ec467f6fefb(l, lid0, splat(u32::MAX), x0, t10[j]);
					t11[j] = vgetq_lane_u32::<0>(t13[0]);
				}
				t8 = core::mem::transmute::<[u32; 16], R<1>>(t11);
			} else {
				let t14 = splat64(x0 as usize as u64);
				t8 = i51349644ca46459e(l, lid0, t7, t14, x4);
			}
			let t15: R<1> = R([vandq_u32(t7[0], t8[0])]);
			{
				let t16 = x3 + splat64(1i64 as u64);
				let t17 = x3;
				x3 = R(core::array::from_fn(|r| vbslq_u32(t15[0], t16[r], x3[r])));
			}
		}
		let t18: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t1[0])]);
		let t19: R<1>;
		let t20 = bits(&t18);
		if t20.count_ones() <= 2 {
			let t21 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t22 = [0u32; 16];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i3f69060f908daa37(l, lid0, splat(u32::MAX), x0, x1, t21[j]);
				t22[j] = vgetq_lane_u32::<0>(t24[0]);
			}
			t19 = core::mem::transmute::<[u32; 16], R<1>>(t22);
		} else {
			let t25 = splat64(x0 as usize as u64);
			let t26 = splat(x1);
			t19 = i4cd3f952feb2586f(l, lid0, t18, t25, t26, x4);
		}
		x4 = t19;
	}
	res = x3;
	return res;
}

/// `ch_arity`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2435627b751929a8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x6 = [[0u8; 200]; 16];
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
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
	x7 = i22b83cefbc4407b8(l, lid0, live, x6.as_mut_ptr() as *const u8, 0u32);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4: R<1> = R([vcneq_u32(x7[0], t3[0])]);
		t2 = R([vandq_u32(t2[0], t4[0])]);
		if !any(&t2) { break; }
		let t5 = splat64(a1 as usize as u64);
		let t6 = splat(a0);
		let t7 = splat(2u32);
		let t8 = ida951a5a039503cf(l, lid0, t2, t5, t6, x7, t7);
		let t9 = eq64(t8, x3);
		let t10: R<1> = R([vandq_u32(t2[0], t9[0])]);
		let mut t11: R<1> = t9;
		if any(&t10) {
			let t12 = splat(3u32);
			let t13 = ida951a5a039503cf(l, lid0, t10, t5, t6, x7, t12);
			let t14 = eq64(t13, x4);
			t11 = R([vbslq_u32(t10[0], t14[0], t11[0])]);
		}
		let t15: R<1> = R([vandq_u32(t2[0], t11[0])]);
		{
			let t16 = x5;
			x5 = R([vsubq_u32(x5[0], t15[0])]);
		}
		let t17: R<1> = R([vandq_u32(t2[0], live[0])]);
		x7 = i22b83cefbc4407b8(l, lid0, t17, x6.as_mut_ptr() as *const u8, 0u32);
	}
	res = x5;
	return res;
}

/// `merge_sketch_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24a353961dbd38e6(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = icc6aaa53443cdadb(l, lid0, live, t0.as_ptr());
	}
	res = t4;
	return res;
}

/// `pcol_whole`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24b587b91393e73c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut x2 = Z1;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(0u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(8u64);
	x3 = icfc42eae69312c46(l, lid0, live, t1, x1);
	let t2 = Z1;
	let t3: R<1> = R([vceqq_u32(x2[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], x3[r], t4[r])));
	}
	if any(&t6) {
		let t7: R<1> = R([x2[0]]);
		let t8 = shlv64(x3, t7);
		let t9 = x0 + splat64(72u64);
		let t10: R<2>;
		let t11 = bits(&t6);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(t9);
			let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t14 = [0u32; 32];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as u64 as usize as *const u8, t13[j]);
				let t17: u64 = t16 as u64;
				t14[j] = t17 as u32;
				t14[16 + j] = (t17 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 32], R<2>>(t14);
		} else {
			t10 = icfc42eae69312c46(l, lid0, t6, t9, x1);
		}
		let t18 = t8 | t10;
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t18[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `ranged_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24e2a540df547c1d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: *const u8 = core::ptr::null();
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: i64 = 0;
	let mut x8: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	let t0 = idbd574e8f70b9cd0(l, lid0, live, x0, 8u32, 4u32);
	x3 = x0.wrapping_add((t0 as u64) as usize).wrapping_add((x2.wrapping_mul(24u32) as u64) as usize);
	let t1 = idbd574e8f70b9cd0(l, lid0, live, x3, 16u32, 8u32);
	x4 = x3.wrapping_add((t1 as u64) as usize);
	x5 = x1.wrapping_shr(12u32 as u32);
	x6 = x1 & 4095u32;
	if (((x3.wrapping_add(8usize) as *const u32).read_unaligned()) == (1u32)) {
		res = i69b7e33750a67faf(l, lid0, live, x4.wrapping_add((x5.wrapping_mul(64u32) as u64) as usize), x6);
		return res;
	}
	x7 = i69b7e33750a67faf(l, lid0, live, x4.wrapping_add((2u32.wrapping_mul(x5).wrapping_mul(64u32) as u64) as usize), x6);
	let t2: *const u8 = x4.wrapping_add((2u32.wrapping_mul(x5).wrapping_add(1u32).wrapping_mul(64u32) as u64) as usize);
	x8 = i69b7e33750a67faf(l, lid0, live, t2, x6);
	res = ((x7 as u64).wrapping_shl(((x3.wrapping_add(4usize) as *const u32).read_unaligned() as u64) as u32) | (x8 as u64)) as i64;
	return res;
}

/// `own_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24ea38e103f52e09(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
    let a0: bool = (x0.wrapping_add(24usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(20usize) as *const u32).read_unaligned();
    let a3: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a4: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if a0 {
		let t1: u32 = (a1.wrapping_add((a2.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
		t0 = i7a4e57f18eb1c468(l, lid0, live, x0.wrapping_add(32usize), t1, x2);
	} else {
		t0 = i7e5ffe48d8d65498(l, lid0, live, a3, a4, x1, x2);
	}
	res = t0;
	return res;
}

/// `clif_f16_end_stated`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2505a5f0729a1294(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i6fc9e7a31181365f(l, lid0, live, x0, x1, x2);
	let t1 = i64c15a4f7fd4d551(l, lid0, live, x0, x1, x2);
	res = R([vaddq_u32(t0[0], t1[0])]);
	return res;
}

/// `src_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25387e31e9d877d6(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: bool) -> [u8; 48] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x4_0: *const u8 = core::ptr::null();
	let mut x5_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x4_8: *const u8 = core::ptr::null();
	let mut x5_8: u32 = 0;
	let mut x4_16: *const u8 = core::ptr::null();
	let mut x4_24: *const u8 = core::ptr::null();
	let mut x4_32: u32 = 0;
	let mut x4_36: u32 = 0;
	let mut x4_40: u32 = 0;
	let mut x4_44: u32 = 0;
	let mut live = k;
	let mut res: [u8; 48] = [0u8; 48];
	if !any(&live) { return res; }
	x4_0 = arg0;
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x4_16 = t0.wrapping_add(432usize);
	if x3 {
		x4_8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x4_24 = x4_8.wrapping_add(344usize);
		x4_40 = (x2 as *const u32).read_unaligned();
		x4_44 = idb16c44b2d552bb4(l, lid0, live, x4_8);
		x4_32 = 4294967295u32;
		x4_36 = 0u32;
		let mut t1 = [0u8; 48];
		(t1.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0);
		(t1.as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x4_8);
		(t1.as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16);
		(t1.as_mut_ptr().add(24) as *mut *const u8).write_unaligned(x4_24);
		(t1.as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32);
		(t1.as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36);
		(t1.as_mut_ptr().add(40) as *mut u32).write_unaligned(x4_40);
		(t1.as_mut_ptr().add(44) as *mut u32).write_unaligned(x4_44);
		res = (t1.as_ptr() as *const [u8; 48]).read_unaligned();
		return res;
	}
	x5_0 = (x2 as *const u32).read_unaligned();
	x5_4 = (x2.wrapping_add(4) as *const u32).read_unaligned();
	x5_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x4_8 = 0u64 as u64 as usize as *const u8;
	x4_32 = x5_0;
	x4_36 = x5_4;
	x4_40 = x5_8;
	let t2 = i23fa898e87babca6(l, lid0, live, arg0, x5_0);
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, x5_0);
	let t4 = i9d717b69ec7f538a(l, lid0, live, t3);
	let t5: u32;
	if t4 {
		t5 = 344u32;
	} else {
		t5 = 432u32;
	}
	x4_24 = t2.wrapping_add((t5 as u64) as usize);
	x4_44 = 0u32;
	x6 = x5_0;
	x7 = 0u32;
	loop {
		if !(x7 < x5_4) { break; }
		let t6 = iccf92246b536d40a(l, lid0, live, arg0, x6);
		let t7 = iee711960cdf35c4e(l, lid0, live, t6.as_ptr());
		x4_44 = x4_44.wrapping_add((t6.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned().wrapping_sub((t6.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned()).wrapping_add(t7));
		x6 = (t6.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned();
		let t8 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let mut t9 = [0u8; 48];
	(t9.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0);
	(t9.as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x4_8);
	(t9.as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16);
	(t9.as_mut_ptr().add(24) as *mut *const u8).write_unaligned(x4_24);
	(t9.as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32);
	(t9.as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36);
	(t9.as_mut_ptr().add(40) as *mut u32).write_unaligned(x4_40);
	(t9.as_mut_ptr().add(44) as *mut u32).write_unaligned(x4_44);
	res = (t9.as_ptr() as *const [u8; 48]).read_unaligned();
	return res;
}

/// `by_cols`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i253e0dd0264d720e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(96usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x3 < a0 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2: u32 = (x0.wrapping_add(80usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t3 = splat(t2);
		x4 = i90696a57ba59257a(l, lid0, t0, x0, x1, t3);
		let t4: u32 = (x0.wrapping_add(80usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t5 = splat(t4);
		x5 = i90696a57ba59257a(l, lid0, t0, x0, x2, t5);
		let t6 = ne64(x4, x5);
		let t7: R<1> = R([vandq_u32(t0[0], t6[0])]);
		{
			let t8 = lt64s(x4, x5);
			res = R([vbslq_u32(t7[0], t8[0], res[0])]);
			live = R([vbicq_u32(live[0], t7[0])]);
		}
		let t9: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t10 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t11: R<1> = R([vcltq_u32(x1[0], x2[0])]);
		res = R([vbslq_u32(live[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `delta_unfold`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2582da0fffb99794(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = x0 + splat64(2u64.wrapping_mul(4u64));
		let t3 = splat(x1);
		let t4 = id4b06221d51aeabb(l, lid0, t1, t2, t3);
	}
}

/// `k0_pass_place_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25a9ab10e06d15ef(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i1bdd30460ccf37d5(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i1bdd30460ccf37d5(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `k0_places`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25b9200fcee4489d(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 420u32.wrapping_add(4u32.wrapping_mul(x0.wrapping_add(1u32)));
	return res;
}

/// `po_line`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25fbcebf518b9733(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: R<1>, x6: u64) {
	let mut x14: u32 = 0;
	let mut x38: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x35, mut x36, mut x37, mut x39] = [Z1; 24];
	let [mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x34] = [Z2; 7];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x5[0])]);
	let t2 = splat((x1.wrapping_add(488usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4 = ix_on(live, t3);
	x7 = ld_u32(x1 as *const u8, t4, 1);
	let t5 = splat(1704u32);
	let t6: R<1> = R([vmulq_u32(t5[0], x5[0])]);
	let t7 = splat(336u32);
	x8 = R([vaddq_u32(t7[0], t6[0])]);
	let t8 = splat(16u32);
	let t9: R<1> = R([vaddq_u32(x7[0], t8[0])]);
	let t10 = ix_on(live, t9);
	x9 = ld_u32(x1 as *const u8, t10, 1);
	let t11 = splat(20u32);
	let t12: R<1> = R([vaddq_u32(x7[0], t11[0])]);
	let t13 = ix_on(live, t12);
	x10 = ld_u32(x1 as *const u8, t13, 1);
	let t14 = splat(36u32);
	let t15: R<1> = R([vaddq_u32(x7[0], t14[0])]);
	let t16 = ix_on(live, t15);
	x11 = ld_u32(x1 as *const u8, t16, 1);
	let t17 = splat(40u32);
	let t18: R<1> = R([vaddq_u32(x7[0], t17[0])]);
	let t19 = ix_on(live, t18);
	x12 = ld_u32(x1 as *const u8, t19, 1);
	let t20 = splat(416u32);
	let t21: R<1> = R([vaddq_u32(x8[0], t20[0])]);
	let t22 = ix_on(live, t21);
	x13 = ld_u32(x2 as *const u8, t22, 1);
	let t23: R<1> = R([vaddq_u32(x8[0], t20[0])]);
	let t24 = Z1;
	let t25 = words1(t23);
	stj_u32(live, t24, |j| (x2 as *mut u8).add(t25[j] as usize * 1));
	let t26: R<1> = R([vceqq_u32(x10[0], t24[0])]);
	let t27: R<1> = R([vbicq_u32(live[0], t26[0])]);
	let mut t28: R<1> = t26;
	if any(&t27) {
		let t29: R<1> = R([vmulq_u32(t8[0], x11[0])]);
		let t30 = splat(2592u32);
		let t31: R<1> = R([vaddq_u32(t30[0], t29[0])]);
		let t32 = splat(12u32);
		let t33: R<1> = R([vaddq_u32(t31[0], t32[0])]);
		let t34 = ix_on(t27, t33);
		let t35 = ld_u32(x1 as *const u8, t34, 1);
		let t36: R<1> = R([vcneq_u32(t35[0], t24[0])]);
		t28 = R([vbslq_u32(t27[0], t36[0], t28[0])]);
	}
	let t37: R<1> = R([vandq_u32(live[0], t28[0])]);
	if any(&t37) {
		let t38: R<1> = R([vaddq_u32(x8[0], t8[0])]);
		let t39 = words1(t38);
		stj_u32(t37, t24, |j| (x2 as *mut u8).add(t39[j] as usize * 1));
		live = R([vbicq_u32(live[0], t37[0])]);
	}
	if any(&live) {
		let t40 = i0f93c12ee5728394(l, lid0, live, x0, x1, x3, x2, x5, x7);
		let t41 = splat(4294967295u32);
		let t42: R<1> = R([vceqq_u32(x9[0], t41[0])]);
		let mut t43 = Z2;
		let t44: R<1> = R([vandq_u32(live[0], t42[0])]);
		let t45: R<1> = R([vbicq_u32(live[0], t42[0])]);
		{
			let t46 = splat64(0u64);
			t43 = R(core::array::from_fn(|r| vbslq_u32(t44[0], t46[r], t43[r])));
		}
		{
			let t47: R<1> = R([x9[0]]);
			let t48 = shlv64(splat64(1u64), t47);
			t43 = R(core::array::from_fn(|r| vbslq_u32(t45[0], t48[r], t43[r])));
		}
		x15 = t43;
		let t49 = splat(420u32);
		let t50: R<1> = R([vaddq_u32(x8[0], t49[0])]);
		let t51 = ix_on(live, t50);
		let t52 = ld_u32(x2 as *const u8, t51, 1);
		x16 = cat_w(lo(t52), Z1);
		let t53 = eq64(x16, splat64(0u64));
		let t54: R<1> = R([vandq_u32(live[0], t53[0])]);
		{
			let t55 = splat64(1u64);
			x16 = R(core::array::from_fn(|r| vbslq_u32(t54[0], t55[r], x16[r])));
		}
		let t56 = splat64(0u64);
		x17 = t56;
		x18 = t56;
		x19 = t56;
		x20 = t56;
		x22 = t24;
		x23 = t24;
		x24 = t24;
		x25 = t24;
		x26 = t24;
		x27 = t24;
		x28 = t24;
		x29 = t24;
		if ((x6) != (0u64)) {
			i12e3a33a3a39847a(l, lid0, live, x2, x8, x6, x5);
			x21 = t0;
		} else {
			let t57 = t40.as_ptr() as *const u8;
			let t58 = 0i32 != 0;
			x30 = i59a12c22c0192eff(l, lid0, live, x0, t57, 0u32, x15, t24, &mut x18, &mut x26, x2, t58, &mut x23);
			let t59: R<1> = R([vandq_u32(live[0], x30[0])]);
			let mut t60: R<1> = x30;
			if any(&t59) {
				let t61 = splat(1u32);
				let t62 = t40.as_ptr() as *const u8;
				let t63 = 0i32 != 0;
				let t64 = i59a12c22c0192eff(l, lid0, t59, x0, t62, 0u32, x15, t61, &mut x19, &mut x27, x2, t63, &mut x24);
				t60 = R([vbslq_u32(t59[0], t64[0], t60[0])]);
			}
			x31 = t60;
			let t65: R<1> = R([vmvnq_u32(x30[0])]);
			let t66: R<1> = R([vmvnq_u32(x31[0])]);
			let t67: R<1> = R([vorrq_u32(t65[0], t66[0])]);
			let t68: R<1> = R([vandq_u32(live[0], t67[0])]);
			{
				let t69 = bits(&t68);
				if t69.count_ones() <= 2 {
					let t70 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
					let mut t71 = t69;
					while t71 != 0 {
						let j = t71.trailing_zeros() as usize;
						t71 &= t71 - 1;
						i36b8b2a33dc85f4b(l, lid0, splat(u32::MAX), x2, t70[j]);
					}
				} else {
					i552d74c646e1f3d0(l, lid0, t68, x2, x8);
				}
				x18 = R(core::array::from_fn(|r| vbslq_u32(t68[0], t56[r], x18[r])));
				let t72 = splat(3u32);
				x21 = R([vbslq_u32(t68[0], t72[0], x21[0])]);
			}
			let t73: R<1> = R([vbicq_u32(live[0], t67[0])]);
			if any(&t73) {
				let t74: R<1>;
				let t75 = bits(&t73);
				if t75.count_ones() <= 2 {
					let t76 = core::mem::transmute::<R<1>, [u32; 16]>(x27);
					let t77 = core::mem::transmute::<R<2>, [u32; 32]>(x19);
					let t78 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
					let t79 = core::mem::transmute::<R<2>, [u32; 32]>(x18);
					let mut t80 = [0u32; 16];
					let mut t81 = t75;
					while t81 != 0 {
						let j = t81.trailing_zeros() as usize;
						t81 &= t81 - 1;
						let t82 = ie92512bdf004e97e(l, lid0, splat(u32::MAX), t76[j], (t77[16 + j] as u64) << 32 | t77[j] as u64, t78[j], (t79[16 + j] as u64) << 32 | t79[j] as u64);
						t80[j] = if t82 { u32::MAX } else { 0 };
					}
					t74 = core::mem::transmute::<[u32; 16], R<1>>(t80);
				} else {
					t74 = i47a8a42b160e4bc0(l, lid0, t73, x27, x19, x26, x18);
				}
				x32 = t74;
				let mut t83 = Z1;
				let t84: R<1> = R([vandq_u32(t73[0], x32[0])]);
				let t85: R<1> = R([vbicq_u32(t73[0], x32[0])]);
				{
					let t86 = splat(1u32);
					t83 = R([vbslq_u32(t84[0], t86[0], t83[0])]);
				}
				{
					t83 = R([vbslq_u32(t85[0], t24[0], t83[0])]);
				}
				x33 = t83;
				let mut t87 = Z2;
				let t88: R<1> = R([vandq_u32(t73[0], x32[0])]);
				let t89: R<1> = R([vbicq_u32(t73[0], x32[0])]);
				{
					t87 = R(core::array::from_fn(|r| vbslq_u32(t88[0], x19[r], t87[r])));
				}
				{
					t87 = R(core::array::from_fn(|r| vbslq_u32(t89[0], x18[r], t87[r])));
				}
				x34 = t87;
				let mut t90 = Z1;
				let t91: R<1> = R([vandq_u32(t73[0], x32[0])]);
				let t92: R<1> = R([vbicq_u32(t73[0], x32[0])]);
				{
					t90 = R([vbslq_u32(t91[0], x27[0], t90[0])]);
				}
				{
					t90 = R([vbslq_u32(t92[0], x26[0], t90[0])]);
				}
				x35 = t90;
				let mut t93 = Z1;
				let t94: R<1> = R([vandq_u32(t73[0], x32[0])]);
				let t95: R<1> = R([vbicq_u32(t73[0], x32[0])]);
				{
					let t96 = splat(2u32);
					t93 = R([vbslq_u32(t94[0], t96[0], t93[0])]);
				}
				{
					let t97 = splat(1u32);
					t93 = R([vbslq_u32(t95[0], t97[0], t93[0])]);
				}
				x21 = R([vbslq_u32(t73[0], t93[0], x21[0])]);
				let t98 = splat(2u32);
				let t99: R<1> = R([vceqq_u32(x13[0], t98[0])]);
				let t100: R<1> = R([vbicq_u32(t73[0], t99[0])]);
				let mut t101: R<1> = t99;
				if any(&t100) {
					let t102 = shr64(x19, 16u64 as u32);
					let t103: R<2>;
					let t104 = bits(&t100);
					if t104.count_ones() <= 2 {
						let t105 = core::mem::transmute::<R<2>, [u32; 32]>(t102);
						let t106 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
						let mut t107 = [0u32; 32];
						let mut t108 = t104;
						while t108 != 0 {
							let j = t108.trailing_zeros() as usize;
							t108 &= t108 - 1;
							let t109 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t105[16 + j] as u64) << 32 | t105[j] as u64, (t106[16 + j] as u64) << 32 | t106[j] as u64);
							let t110: u64 = t109;
							t107[j] = t110 as u32;
							t107[16 + j] = (t110 >> 32) as u32;
						}
						t103 = core::mem::transmute::<[u32; 32], R<2>>(t107);
					} else {
						t103 = i10d091c8a05d7d02(l, lid0, t100, t102, x16);
					}
					let t111 = ge64(t103, splat64(250u64));
					t101 = R([vbslq_u32(t100[0], t111[0], t101[0])]);
				}
				let t112: R<1> = R([vandq_u32(t73[0], t101[0])]);
				let mut t113: R<1> = t101;
				if any(&t112) {
					let t114 = splat(114704u32);
					let t115: R<1> = R([vmulq_u32(t114[0], x5[0])]);
					let t116 = splat(320u32);
					let t117: R<1> = R([vaddq_u32(t116[0], t115[0])]);
					let t118 = i35bdf3e1fa57c4bc(l, lid0, t112, x0, t40.as_ptr() as *const u8, 0u32, x15, x4, t117, x2);
					t113 = R([vbslq_u32(t112[0], t118[0], t113[0])]);
				}
				let t119: R<1> = R([vandq_u32(t73[0], t113[0])]);
				let mut t120: R<1> = t113;
				if any(&t119) {
					let t121 = t40.as_ptr() as *const u8;
					let t122 = 0i32 != 0;
					let t123 = i59a12c22c0192eff(l, lid0, t119, x0, t121, 0u32, x15, t98, &mut x20, &mut x28, x2, t122, &mut x25);
					t120 = R([vbslq_u32(t119[0], t123[0], t120[0])]);
				}
				let t124: R<1> = R([vandq_u32(t73[0], t120[0])]);
				let mut t125: R<1> = t120;
				if any(&t124) {
					let t126: R<1>;
					let t127 = bits(&t124);
					if t127.count_ones() <= 2 {
						let t128 = core::mem::transmute::<R<1>, [u32; 16]>(x28);
						let t129 = core::mem::transmute::<R<2>, [u32; 32]>(x20);
						let t130 = core::mem::transmute::<R<1>, [u32; 16]>(x35);
						let t131 = core::mem::transmute::<R<2>, [u32; 32]>(x34);
						let mut t132 = [0u32; 16];
						let mut t133 = t127;
						while t133 != 0 {
							let j = t133.trailing_zeros() as usize;
							t133 &= t133 - 1;
							let t134 = ie92512bdf004e97e(l, lid0, splat(u32::MAX), t128[j], (t129[16 + j] as u64) << 32 | t129[j] as u64, t130[j], (t131[16 + j] as u64) << 32 | t131[j] as u64);
							t132[j] = if t134 { u32::MAX } else { 0 };
						}
						t126 = core::mem::transmute::<[u32; 16], R<1>>(t132);
					} else {
						t126 = i47a8a42b160e4bc0(l, lid0, t124, x28, x20, x35, x34);
					}
					t125 = R([vbslq_u32(t124[0], t126[0], t125[0])]);
				}
				let t135: R<1> = R([vandq_u32(t73[0], t125[0])]);
				{
					x33 = R([vbslq_u32(t135[0], t98[0], x33[0])]);
					let t136 = splat(5u32);
					x21 = R([vbslq_u32(t135[0], t136[0], x21[0])]);
				}
				let t137 = t40.as_ptr() as *const u8;
				let t138 = 1i32 != 0;
				let t139 = i59a12c22c0192eff(l, lid0, t73, x0, t137, 0u32, x15, x33, &mut x17, &mut x29, x2, t138, &mut x22);
			}
		}
		let t140 = shr64(x17, 16u64 as u32);
		let t141: R<1> = R([vaddq_u32(x8[0], t24[0])]);
		let t142 = words1(t141);
		stj_u64(live, t140, |j| (x2 as *mut u8).add(t142[j] as usize * 1));
		let t143 = shr64(x18, 16u64 as u32);
		let t144 = splat(8u32);
		let t145: R<1> = R([vaddq_u32(x8[0], t144[0])]);
		let t146 = words1(t145);
		stj_u64(live, t143, |j| (x2 as *mut u8).add(t146[j] as usize * 1));
		let t147: R<1> = R([vaddq_u32(x8[0], t8[0])]);
		let t148 = words1(t147);
		stj_u32(live, x21, |j| (x2 as *mut u8).add(t148[j] as usize * 1));
		let t149: R<1> = R([vaddq_u32(x8[0], t11[0])]);
		let t150 = words1(t149);
		stj_u32(live, x22, |j| (x2 as *mut u8).add(t150[j] as usize * 1));
		let t151 = splat(44u32);
		let t152: R<1> = R([vaddq_u32(x7[0], t151[0])]);
		let t153 = ix_on(live, t152);
		x36 = ld_u32(x1 as *const u8, t153, 1);
		let t154 = splat(48u32);
		x37 = R([vaddq_u32(x7[0], t154[0])]);
		x38 = 0u32;
		let mut t155 = live;
		loop {
			let t156 = bits(&t155);
			if t156.count_ones() <= 2 {
				let mut t157 = t156;
				while t157 != 0 {
					let j = t157.trailing_zeros() as usize;
					t157 &= t157 - 1;
					let t158 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
					let mut x7_j: u32 = t158[j];
					let t159 = core::mem::transmute::<R<1>, [u32; 16]>(x37);
					let mut x37_j: u32 = t159[j];
					let mut x38_j: u32 = x38;
					loop {
						if !(x38_j < (x1.wrapping_add((x7_j.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned()) { break; }
						x37_j = x37_j.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x1.wrapping_add((x37_j.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
						let t160 = x38_j;
						x38_j = x38_j.wrapping_add(1u32);
					}
					let mut t161 = words1(x37);
					t161[j] = x37_j as u32;
					x37 = regs1(t161);
				}
				break;
			}
			let t162 = splat(24u32);
			let t163: R<1> = R([vaddq_u32(x7[0], t162[0])]);
			let t164 = ix_on(t155, t163);
			let t165 = ld_u32(x1 as *const u8, t164, 1);
			let t166 = splat(x38);
			let t167: R<1> = R([vcltq_u32(t166[0], t165[0])]);
			t155 = R([vandq_u32(t155[0], t167[0])]);
			if !any(&t155) { break; }
			let t168: R<1> = R([vaddq_u32(x37[0], t144[0])]);
			let t169 = ix_on(t155, t168);
			let t170 = ld_u32(x1 as *const u8, t169, 1);
			let t171: R<1> = R([vmulq_u32(t0[0], t170[0])]);
			let t172: R<1> = R([vaddq_u32(t144[0], t171[0])]);
			let t173: R<1> = R([vmulq_u32(t0[0], t172[0])]);
			let t174: R<1> = R([vaddq_u32(x37[0], t173[0])]);
			x37 = R([vbslq_u32(t155[0], t174[0], x37[0])]);
			let t175: R<1> = R([vandq_u32(t155[0], live[0])]);
			let t176 = x38;
			x38 = x38.wrapping_add(1u32);
		}
		let t177 = splat(12u32);
		let t178: R<1> = R([vaddq_u32(x37[0], t177[0])]);
		let t179 = ix_on(live, t178);
		let t180 = ld_u32(x1 as *const u8, t179, 1);
		let t181 = splat(16777216u32);
		x39 = R([vandq_u32(t180[0], t181[0])]);
		let t182 = splat(24u32);
		let t183: R<1> = R([vaddq_u32(x8[0], t182[0])]);
		let t184 = i519830509bb002fd(l, lid0, live, x0, x1, x11, x12, x7, x2, t183, 1i32 != 0);
		let t185: R<1> = R([vcneq_u32(t184[0], t24[0])]);
		let t186: R<1> = R([vandq_u32(live[0], t185[0])]);
		if any(&t186) {
			let t187: R<1> = R([vaddq_u32(x8[0], t182[0])]);
			let t188 = i519830509bb002fd(l, lid0, t186, x0, x1, x11, x12, x7, x2, t187, 0i32 != 0);
			let t189: R<1> = R([vaddq_u32(x8[0], t8[0])]);
			let t190 = splat(3u32);
			let t191 = words1(t189);
			stj_u32(t186, t190, |j| (x2 as *mut u8).add(t191[j] as usize * 1));
		}
		let t192: R<1> = R([vaddq_u32(x7[0], t151[0])]);
		let t193 = words1(t192);
		stj_u32(live, x36, |j| (x1 as *mut u8).add(t193[j] as usize * 1));
		let t194: R<1> = R([vaddq_u32(x37[0], t177[0])]);
		let t195 = ix_on(live, t194);
		let t196 = ld_u32(x1 as *const u8, t195, 1);
		let t197: R<1> = R([vorrq_u32(t196[0], x39[0])]);
		let t198 = words1(t194);
		stj_u32(live, t197, |j| (x1 as *mut u8).add(t198[j] as usize * 1));
	}
}

/// `clif_f16_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i262ff3503ab42418(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = ibb63414ee8087003(l, lid0, live, x0, x1, x2);
	let t0 = i2505a5f0729a1294(l, lid0, live, x0, x1, x2);
	let t1 = i1ffe33dbef75b232(l, lid0, live, t0, x3);
	let t2 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t3 = lda_u32(t2, live);
	res = idac1e0f63776b4cc(l, lid0, live, t1, t3);
	return res;
}

/// `state_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i269422af079fb238(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = id7c2cb31262ff644(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4 = ibec9f87b41358bac(l, lid0, t2, x0, x3);
		let t5 = i82fa5cd08c210cfa(l, lid0, t2, x0, x1, x3, t4.as_ptr() as *const u8, 0u32, x2);
		t3 = R([vbslq_u32(t2[0], t5[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `runs_arity`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26a8d1968575724a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(344usize) as *const u32).read_unaligned();
	return res;
}

/// `k0_total`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26f7846fd6355819(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(420u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = x0 + cat_w(t4, Z1);
	res = lda_u32(t5, live);
	return res;
}

/// `consolidate_encsum_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26f826e548411a3b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = id6527c2488aacb83(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ib27b4457c0149f1e(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = id47e4bae4f3c2c62(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		i82108b1895bf7a76(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `rr_first`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i270dee02b6e87822(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(40u64);
	res = i3f6cf31972c6f5ce(l, lid0, live, t1, t2, x1);
	return res;
}

/// `rr_text`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i276c671bf3c0fa59(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> [[u8; 24]; 16] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [Z1; 2];
	let mut x2_0 = Z2;
	let mut live = k;
	let mut res: [[u8; 24]; 16] = [[0u8; 24]; 16];
	if !any(&live) { return res; }
	x2_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x2_0, live);
	let t1 = Z1;
	x2_8 = t1;
	x2_12 = t1;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	let t2 = addrs_w(x0, live);
	x2_0 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	let t3 = addrs_w(x2_0, live);
	let t4 = x0 + splat64(8u64);
	let t5: [usize; 16] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t6 = ldj_u64(|j| (t5[j] as *const u8) as *const u8);
	let t7 = x0 + splat64(40u64);
	let t8: [usize; 16] = core::array::from_fn(|j| t2[j].wrapping_add(40u64 as u64 as usize));
	x2_8 = ibb63414ee8087003(l, lid0, live, t6, t7, x1);
	let t9 = x0 + splat64(8u64);
	let t10: [usize; 16] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	let t12 = x0 + splat64(40u64);
	let t13: [usize; 16] = core::array::from_fn(|j| t2[j].wrapping_add(40u64 as u64 as usize));
	x2_12 = i262ff3503ab42418(l, lid0, live, t11, t12, x1);
	x2_16 = 0i32 != 0;
	let mut t14 = [[0u8; 24]; 16];
	let t15 = core::mem::transmute::<R<2>, [u32; 32]>(x2_0);
	let t16 = core::mem::transmute::<R<1>, [u32; 16]>(x2_8);
	let t17 = core::mem::transmute::<R<1>, [u32; 16]>(x2_12);
	for j in 0..16 { (t14[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t15[16 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8); (t14[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t16[j]); (t14[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t17[j]); (t14[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t14[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t14[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t14[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..16 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `state_owner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27be4764e6ca6a8d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x4_44: u32 = 0;
	let mut x4_48: u32 = 0;
	let mut x4_52: u32 = 0;
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = i9e24036e895ce2cd(l, lid0, t0, x0, x3);
		x4_44 = (t3.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
		x4_48 = (t3.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
		x4_52 = (t3.as_ptr().wrapping_add(52) as *const u32).read_unaligned();
		let t4 = splat(x4_44);
		let t5: R<1> = R([vcgeq_u32(x2[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
		{
			let t7 = splat(x4_48);
			let t8: R<1> = R([vcltq_u32(x2[0], t7[0])]);
			let mut t9 = Z1;
			let t10: R<1> = R([vandq_u32(t6[0], t8[0])]);
			let t11: R<1> = R([vbicq_u32(t6[0], t8[0])]);
			{
				t9 = R([vbslq_u32(t10[0], x3[0], t9[0])]);
			}
			{
				t9 = R([vbslq_u32(t11[0], t1[0], t9[0])]);
			}
			res = R([vbslq_u32(t6[0], t9[0], res[0])]);
			live = R([vbicq_u32(live[0], t6[0])]);
		}
		let t12: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t12) {
			x3 = splat(x4_52);
		}
		let t13: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t14 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t14[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wave_retract_write_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27eedb5dece57c90(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		x15 = i399624e73c3efb82(l, lid0, live, x11, x12, x10, x13, x14);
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
				x25 = i9323889c22cc6d2a(l, lid0, live, t67, t65);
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
					x28 = i0f2cd3b1e331355e(l, lid0, t69, t72, x19, x20, t73);
					let t74 = splat(x27.wrapping_add(1u32));
					let t75: R<1> = R([vcltq_u32(t74[0], x21[0])]);
					let t76: R<1> = R([vandq_u32(t69[0], t75[0])]);
					{
						let t77 = x27 as usize;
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
				ic2142cc483a2ab55(l, lid0, live, arg0, x11, t122, t120, x15, &mut x26, t116, t121, t119);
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

/// `phase_gone`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2820ba57d597b86f(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: *const u8, x3: u32) {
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
		let t34 = if452e7c827dbc174(l, lid0, live, x0b, x0i, x1b, x1i, x5_0);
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

