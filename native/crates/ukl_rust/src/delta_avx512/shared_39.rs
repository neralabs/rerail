//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `probe_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4212d2e419de5ad(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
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
			let t6 = ld_u32(x0b.wrapping_add(316u64 as usize) as *const u8, t5, 352);
			let t7 = splat(3u32);
			let t8: R<1> = R([vceqq_u32(t6[0], t7[0])]);
			let t9 = ix_on(t3, t4);
			let t10 = ld_u32(x0b.wrapping_add(324u64 as usize) as *const u8, t9, 352);
			let t11 = Z1;
			let t12: R<1> = R([vcneq_u32(t10[0], t11[0])]);
			let t13: R<1> = R([vandq_u32(t8[0], t12[0])]);
			t3 = R([vandq_u32(t3[0], t13[0])]);
			if !any(&t3) { break; }
			let mut t14 = Z1;
			let t15 = ix_on(t3, t4);
			let t16 = ld_u32(x0b.wrapping_add(324u64 as usize) as *const u8, t15, 352);
			let t17 = splat(1u32);
			x1 = R([vsubq_u32(t16[0], t17[0])]);
			let t18 = ix_on(t3, t4);
			let t19 = ld_u32(x0b.wrapping_add(184u64 as usize).wrapping_add(44u64 as usize) as *const u8, t18, 352);
			x2 = R([vaddq_u32(t19[0], x1[0])]);
			let t20 = ix_on(t3, t4);
			let t21 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t20, 352);
			let t22 = ix_on(t3, t4);
			let t23 = ld_u64(x0b.wrapping_add(344u64 as usize) as *const u8, t22, 352);
			let t24 = splat(4u32);
			let t25: R<1> = R([vmulq_u32(t24[0], x1[0])]);
			let t26: R<1> = R([t25[0]]);
			let t27 = t23 + cat_w(t26, Z1);
			let t28 = t21 + t27;
			let t29 = lda_u32(t28, t3);
			let t30 = words1(t4);
			stj_u32(t3, t29, |j| (x0b.wrapping_add(324u64 as usize) as *mut u8).add(t30[j] as usize * 352));
			let t31 = ix_on(t3, t4);
			let t32 = ld_u32(x0b.wrapping_add(300u64 as usize) as *const u8, t31, 352);
			let t33: R<1> = R([vmulq_u32(t4[0], vdupq_n_u32(352))]);
			let t34: R<1> = R([vmulhiq_u32(t4[0], vdupq_n_u32(352))]);
			let t35 = cat_w(lo(t33), lo(t34));
			let t36 = splat64(x0b as usize as u64) + t35;
			let t37 = cat_w(lo(t36), hi(t36));
			let t38 = ib26abbc0b7722b63(l, lid0, t3, t37, x0b.wrapping_add(184u64 as usize), x0i, x2, t32);
			let t39 = splat(0i32 as u32);
			let t40: R<1> = R([vcneq_u32(t38[0], t39[0])]);
			let t41: R<1> = R([vandq_u32(t3[0], t40[0])]);
			if any(&t41) {
				t14 = R([vorrq_u32(t14[0], t41[0])]);
			}
			let t42: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t14[0])]);
			if any(&t42) {
				let t43 = ix_on(t42, t4);
				let t44 = ld_u32(x0b.wrapping_add(304u64 as usize) as *const u8, t43, 352);
				let t45 = ix_on(t42, t4);
				let t46 = ld_u32(x0b.wrapping_add(308u64 as usize) as *const u8, t45, 352);
				let t47 = ia868cdbc9ed06d34(l, lid0, t42, x0b, x0i, t44, t46, x0b.wrapping_add(184u64 as usize), x0i, x2);
				let t48: R<1> = R([vandq_u32(t42[0], t47[0])]);
				{
					res = R([vbslq_u32(t48[0], x2[0], res[0])]);
					live = R([vbicq_u32(live[0], t48[0])]);
				}
			}
			t3 = R([vandq_u32(t3[0], live[0])]);
		}
		let t49: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t2[0])]);
		if any(&t49) {
			let mut t50 = t49;
			loop {
				let t51 = iota(x0i);
				let t52 = ix_on(t50, t51);
				let t53 = ld_u32(x0b.wrapping_add(324u64 as usize) as *const u8, t52, 352);
				let t54 = ix_on(t50, t51);
				let t55 = ld_u32(x0b.wrapping_add(328u64 as usize) as *const u8, t54, 352);
				let t56: R<1> = R([vcltq_u32(t53[0], t55[0])]);
				t50 = R([vandq_u32(t50[0], t56[0])]);
				if !any(&t50) { break; }
				let mut t57 = Z1;
				let t58 = ix_on(t50, t51);
				let t59 = ld_u32(x0b.wrapping_add(316u64 as usize) as *const u8, t58, 352);
				let t60 = splat(1u32);
				let t61: R<1> = R([vceqq_u32(t59[0], t60[0])]);
				let mut t62 = Z1;
				let t63: R<1> = R([vandq_u32(t50[0], t61[0])]);
				let t64: R<1> = R([vbicq_u32(t50[0], t61[0])]);
				if any(&t63) {
					let t65 = ix_on(t63, t51);
					let t66 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t65, 352);
					let t67 = ix_on(t63, t51);
					let t68 = ld_u32(x0b.wrapping_add(320u64 as usize) as *const u8, t67, 352);
					let t69 = ix_on(t63, t51);
					let t70 = ld_u32(x0b.wrapping_add(324u64 as usize) as *const u8, t69, 352);
					let t71: R<1>;
					let t72 = bits(&t63);
					if t72.count_ones() <= 2 {
						let t73 = core::mem::transmute::<R<2>, [u32; 32]>(t66);
						let t74 = core::mem::transmute::<R<1>, [u32; 16]>(t68);
						let t75 = core::mem::transmute::<R<1>, [u32; 16]>(t70);
						let mut t76 = [0u32; 16];
						let mut t77 = t72;
						while t77 != 0 {
							let j = t77.trailing_zeros() as usize;
							t77 &= t77 - 1;
							let t78 = i68a7b422a8f795be(l, lid0, ((t73[16 + j] as u64) << 32 | t73[j] as u64) as usize as *const u8, 0u32, t74[j], t75[j]);
							t76[j] = t78;
						}
						t71 = core::mem::transmute::<[u32; 16], R<1>>(t76);
					} else {
						t71 = ibaa008ab1e0cd56f(l, lid0, t63, t66, 0u32, t68, t70);
					}
					t62 = R([vbslq_u32(t63[0], t71[0], t62[0])]);
				}
				if any(&t64) {
					let t79 = ix_on(t64, t51);
					let t80 = ld_u32(x0b.wrapping_add(316u64 as usize) as *const u8, t79, 352);
					let t81 = splat(4u32);
					let t82: R<1> = R([vceqq_u32(t80[0], t81[0])]);
					let mut t83 = Z1;
					let t84: R<1> = R([vandq_u32(t64[0], t82[0])]);
					let t85: R<1> = R([vbicq_u32(t64[0], t82[0])]);
					if any(&t84) {
						let t86 = ix_on(t84, t51);
						let t87 = ld_u32(x0b.wrapping_add(324u64 as usize) as *const u8, t86, 352);
						let t88: R<1>;
						let t89 = bits(&t84);
						if t89.count_ones() <= 2 {
							let t90 = core::mem::transmute::<R<1>, [u32; 16]>(t87);
							let mut t91 = [0u32; 16];
							let mut t92 = t89;
							while t92 != 0 {
								let j = t92.trailing_zeros() as usize;
								t92 &= t92 - 1;
								let t93 = i1dd72983f03d3477(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352)), t90[j]);
								t91[j] = t93;
							}
							t88 = core::mem::transmute::<[u32; 16], R<1>>(t91);
						} else {
							let t94: R<1> = R([vmulq_u32(t51[0], vdupq_n_u32(352))]);
							let t95: R<1> = R([vmulhiq_u32(t51[0], vdupq_n_u32(352))]);
							let t96 = cat_w(lo(t94), lo(t95));
							let t97 = splat64(x0b as usize as u64) + t96;
							let t98 = cat_w(lo(t97), hi(t97));
							t88 = ib6d0a4613eea13f2(l, lid0, t84, t98, t87);
						}
						t83 = R([vbslq_u32(t84[0], t88[0], t83[0])]);
					}
					if any(&t85) {
						let t99 = ix_on(t85, t51);
						let t100 = ld_u32(x0b.wrapping_add(316u64 as usize) as *const u8, t99, 352);
						let t101 = splat(5u32);
						let t102: R<1> = R([vceqq_u32(t100[0], t101[0])]);
						let mut t103 = Z1;
						let t104: R<1> = R([vandq_u32(t85[0], t102[0])]);
						let t105: R<1> = R([vbicq_u32(t85[0], t102[0])]);
						if any(&t104) {
							let t106 = ix_on(t104, t51);
							let t107 = ld_u32(x0b.wrapping_add(184u64 as usize).wrapping_add(44u64 as usize) as *const u8, t106, 352);
							let t108 = ix_on(t104, t51);
							let t109 = ld_u64(x0b.wrapping_add(184u64 as usize).wrapping_add(32u64 as usize) as *const u8, t108, 352);
							let t110 = ix_on(t104, t51);
							let t111 = ld_u32(x0b.wrapping_add(336u64 as usize) as *const u8, t110, 352);
							let t112: R<1> = R([t111[0]]);
							let t113 = t109 + cat_w(t112, Z1);
							let t114 = ix_on(t104, t51);
							let t115 = ld_u32(x0b.wrapping_add(324u64 as usize) as *const u8, t114, 352);
							let t116: R<2>;
							let t117 = bits(&t104);
							if t117.count_ones() <= 2 {
								let t118 = core::mem::transmute::<R<2>, [u32; 32]>(t113);
								let t119 = core::mem::transmute::<R<1>, [u32; 16]>(t115);
								let mut t120 = [0u32; 32];
								let mut t121 = t117;
								while t121 != 0 {
									let j = t121.trailing_zeros() as usize;
									t121 &= t121 - 1;
									let t122 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t118[16 + j] as u64) << 32 | t118[j] as u64) as u64 as usize as *const u8, t119[j]);
									let t123: u64 = t122 as u64;
									t120[j] = t123 as u32;
									t120[16 + j] = (t123 >> 32) as u32;
								}
								t116 = core::mem::transmute::<[u32; 32], R<2>>(t120);
							} else {
								t116 = icfc42eae69312c46(l, lid0, t104, t113, t115);
							}
							let t124: R<1> = R([t116[0]]);
							let t125: R<1> = R([vaddq_u32(t107[0], t124[0])]);
							t103 = R([vbslq_u32(t104[0], t125[0], t103[0])]);
						}
						if any(&t105) {
							let t126 = ix_on(t105, t51);
							let t127 = ld_u32(x0b.wrapping_add(324u64 as usize) as *const u8, t126, 352);
							t103 = R([vbslq_u32(t105[0], t127[0], t103[0])]);
						}
						t83 = R([vbslq_u32(t85[0], t103[0], t83[0])]);
					}
					t62 = R([vbslq_u32(t64[0], t83[0], t62[0])]);
				}
				x3 = t62;
				let t128 = ix_on(t50, t51);
				let t129 = ld_u32(x0b.wrapping_add(324u64 as usize) as *const u8, t128, 352);
				let t130 = t129;
				let t131: R<1> = R([vaddq_u32(t129[0], t60[0])]);
				let t132 = words1(t51);
				stj_u32(t50, t131, |j| (x0b.wrapping_add(324u64 as usize) as *mut u8).add(t132[j] as usize * 352));
				let t133 = ix_on(t50, t51);
				let t134 = ld_u32(x0b.wrapping_add(184u64 as usize).wrapping_add(44u64 as usize) as *const u8, t133, 352);
				let t135: R<1> = R([vcltq_u32(x3[0], t134[0])]);
				let t136 = ix_on(t50, t51);
				let t137 = ld_u32(x0b.wrapping_add(184u64 as usize).wrapping_add(48u64 as usize) as *const u8, t136, 352);
				let t138: R<1> = R([vcgeq_u32(x3[0], t137[0])]);
				let t139: R<1> = R([vorrq_u32(t135[0], t138[0])]);
				let t140: R<1> = R([vandq_u32(t50[0], t139[0])]);
				if any(&t140) {
					t57 = R([vorrq_u32(t57[0], t140[0])]);
				}
				let t141: R<1> = R([vbicq_u32(vandq_u32(t50[0], live[0]), t57[0])]);
				if any(&t141) {
					let t142 = ix_on(t141, t51);
					let t143 = ld_u32(x0b.wrapping_add(316u64 as usize) as *const u8, t142, 352);
					let t144 = Z1;
					let t145: R<1> = R([vceqq_u32(t143[0], t144[0])]);
					let t146: R<1> = R([vandq_u32(t141[0], t145[0])]);
					let mut t147: R<1> = t145;
					if any(&t146) {
						let t148 = ix_on(t146, t51);
						let t149 = ld_u32(x0b.wrapping_add(332u64 as usize) as *const u8, t148, 352);
						let t150: R<1> = R([vmulq_u32(t51[0], vdupq_n_u32(352))]);
						let t151: R<1> = R([vmulhiq_u32(t51[0], vdupq_n_u32(352))]);
						let t152 = cat_w(lo(t150), lo(t151));
						let t153 = splat64(x0b as usize as u64) + t152;
						let t154 = cat_w(lo(t153), hi(t153));
						let t155 = ib26abbc0b7722b63(l, lid0, t146, t154, x0b.wrapping_add(184u64 as usize), x0i, x3, t149);
						let t156 = splat(0i32 as u32);
						let t157: R<1> = R([vcneq_u32(t155[0], t156[0])]);
						t147 = R([vbslq_u32(t146[0], t157[0], t147[0])]);
					}
					let t158: R<1> = R([vandq_u32(t141[0], t147[0])]);
					if any(&t158) {
						let t159 = ix_on(t158, t51);
						let t160 = ld_u32(x0b.wrapping_add(328u64 as usize) as *const u8, t159, 352);
						let t161 = words1(t51);
						stj_u32(t158, t160, |j| (x0b.wrapping_add(324u64 as usize) as *mut u8).add(t161[j] as usize * 352));
						t57 = R([vorrq_u32(t57[0], t158[0])]);
					}
					let t162: R<1> = R([vbicq_u32(vandq_u32(t141[0], live[0]), t57[0])]);
					if any(&t162) {
						let t163 = ix_on(t162, t51);
						let t164 = ld_u32(x0b.wrapping_add(300u64 as usize) as *const u8, t163, 352);
						let t165: R<1> = R([vmulq_u32(t51[0], vdupq_n_u32(352))]);
						let t166: R<1> = R([vmulhiq_u32(t51[0], vdupq_n_u32(352))]);
						let t167 = cat_w(lo(t165), lo(t166));
						let t168 = splat64(x0b as usize as u64) + t167;
						let t169 = cat_w(lo(t168), hi(t168));
						let t170 = ib26abbc0b7722b63(l, lid0, t162, t169, x0b.wrapping_add(184u64 as usize), x0i, x3, t164);
						let t171 = splat(0i32 as u32);
						let t172: R<1> = R([vcneq_u32(t170[0], t171[0])]);
						let t173: R<1> = R([vandq_u32(t162[0], t172[0])]);
						if any(&t173) {
							t57 = R([vorrq_u32(t57[0], t173[0])]);
						}
						let t174: R<1> = R([vbicq_u32(vandq_u32(t162[0], live[0]), t57[0])]);
						if any(&t174) {
							let t175 = ix_on(t174, t51);
							let t176 = ld_u32(x0b.wrapping_add(304u64 as usize) as *const u8, t175, 352);
							let t177 = ix_on(t174, t51);
							let t178 = ld_u32(x0b.wrapping_add(308u64 as usize) as *const u8, t177, 352);
							let t179 = ia868cdbc9ed06d34(l, lid0, t174, x0b, x0i, t176, t178, x0b.wrapping_add(184u64 as usize), x0i, x3);
							let t180: R<1> = R([vandq_u32(t174[0], t179[0])]);
							{
								res = R([vbslq_u32(t180[0], x3[0], res[0])]);
								live = R([vbicq_u32(live[0], t180[0])]);
							}
						}
					}
				}
				t50 = R([vandq_u32(t50[0], live[0])]);
			}
			let t181: R<1> = R([vbicq_u32(vandq_u32(t49[0], live[0]), t2[0])]);
			if any(&t181) {
				let t182 = iota(x0i);
				let t183 = ix_on(t181, t182);
				let t184 = ld_u32(x0b.wrapping_add(312u64 as usize) as *const u8, t183, 352);
				let t185 = splat(4294967295u32);
				let t186: R<1> = R([vceqq_u32(t184[0], t185[0])]);
				let t187: R<1> = R([vandq_u32(t181[0], t186[0])]);
				{
					res = R([vbslq_u32(t187[0], t185[0], res[0])]);
					live = R([vbicq_u32(live[0], t187[0])]);
				}
				let t188: R<1> = R([vbicq_u32(vandq_u32(t181[0], live[0]), t2[0])]);
				if any(&t188) {
					let t189 = ix_on(t188, t182);
					let t190 = ld_u32(x0b.wrapping_add(312u64 as usize) as *const u8, t189, 352);
					if15800d1ee332c39(l, lid0, t188, x0b, x0i, t190);
				}
			}
		}
		let t191: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	res
}

/// `xctx`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic42a3f0c99f426b3(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: *const u8) -> [[u8; 280]; 16] {
	let mut x3 = [[0u8; 280]; 16];
	let mut live = k;
	let mut res: [[u8; 280]; 16] = [[0u8; 280]; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 104);
	let t3 = iota(0u32);
	let t4 = words1(t3);
	stj_u64(live, t2, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t4[j] as usize * 280));
	let t5 = splat64(x2 as usize as u64);
	let t6 = words1(t3);
	stj_u64(live, t5, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t6[j] as usize * 280));
	let t7 = ix_on(live, t0);
	let t8 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t7, 104);
	let t9 = words1(t3);
	stj_u32(live, t8, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t9[j] as usize * 280));
	let t10 = iota(x1i);
	let t11 = ix_on(live, t10);
	let t12 = ld_u32(x1b.wrapping_add(220u64 as usize) as *const u8, t11, 472);
	let t13 = words1(t3);
	stj_u32(live, t12, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(20u64 as usize) as *mut u8).add(t13[j] as usize * 280));
	let t14 = ix_on(live, t10);
	let t15 = ld_u32(x1b.wrapping_add(228u64 as usize) as *const u8, t14, 472);
	let t16 = splat(1u32);
	let t17: R<1> = R([vsubq_u32(t15[0], t16[0])]);
	let t18 = words1(t3);
	stj_u32(live, t17, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t18[j] as usize * 280));
	let t19 = ix_on(live, t10);
	let t20 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t19, 472);
	let t21 = words1(t3);
	stj_u32(live, t20, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *mut u8).add(t21[j] as usize * 280));
	let t22 = ix_on(live, t10);
	let t23 = ld_u32(x1b as *const u8, t22, 472);
	let t24 = words1(t3);
	stj_u32(live, t23, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t24[j] as usize * 280));
	let t25 = ix_on(live, t10);
	let t26 = ld_u32(x1b.wrapping_add(216u64 as usize) as *const u8, t25, 472);
	let t27 = splat(112u32);
	let t28: R<1> = R([vaddq_u32(t26[0], t27[0])]);
	let t29 = splat64(x2 as usize as u64);
	let t30 = i9b1c3f4b861184ea(l, lid0, live, t29, t28, 8u32);
	let t31 = words1(t3);
	stj_u32(live, t30, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(36u64 as usize) as *mut u8).add(t31[j] as usize * 280));
	let t32 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t32[j] != 0 { core::ptr::copy((x1b.wrapping_add(232u64 as usize) as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(472)), ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(280)) as *mut u8, 240); } }
	for j in 0..16 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(280)) as *const [u8; 280]).read_unaligned(); } }
	return res;
}

/// `k0_item`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic434a43c36757c35(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg1: *const u8, arg2: *const u8, x3: R<1>, x4b: *const u8, x4i: u32, x5: &mut R<1>) -> R<1> {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = i3263a9b19f7c8ac8(l, lid0, live, x0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = id0760d95519e7ff2(l, lid0, live, x0, arg2);
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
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
	let t12 = i6be0f6d0390ecd79(l, lid0, live, x0, x7, x8, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
	let t13 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t13[j] != 0 { core::ptr::copy(((t12.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)), (x4b as *const u8).wrapping_add((x4i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 168); } }
	let t14 = iad27f547e8f12d89(l, lid0, live, x7, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
	let t15 = iota(x4i);
	let t16 = words1(t15);
	stj_u64(live, t14, |j| (x4b.wrapping_add(168u64 as usize) as *mut u8).add(t16[j] as usize * 200));
	let t17 = splat64(((x6.wrapping_add(384usize) as *const u32).read_unaligned() as i64) as u64);
	let t18 = words1(t15);
	stj_u64(live, t17, |j| (x4b.wrapping_add(176u64 as usize) as *mut u8).add(t18[j] as usize * 200));
	let t19 = splat64(((x6.wrapping_add(388usize) as *const u32).read_unaligned() as i64) as u64);
	let t20 = words1(t15);
	stj_u64(live, t19, |j| (x4b.wrapping_add(184u64 as usize) as *mut u8).add(t20[j] as usize * 200));
	let t21 = splat64(((x6.wrapping_add(392usize) as *const u32).read_unaligned() as i64) as u64);
	let t22 = words1(t15);
	stj_u64(live, t21, |j| (x4b.wrapping_add(192u64 as usize) as *mut u8).add(t22[j] as usize * 200));
	let t23 = ifaeaa7447b81b56f(l, lid0, live, x9);
	let t24 = i6874341529fc457a(l, lid0, live, x6, x9);
	let t25: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t26 = splat(1u32);
	let t27: R<1> = R([vaddq_u32(t25[0], t26[0])]);
	let t28: R<1> = R([vmulq_u32(t6[0], t27[0])]);
	let t29 = splat(t23.wrapping_add(32u32.wrapping_mul(t24)));
	let t30: R<1> = R([vaddq_u32(t29[0], t28[0])]);
	let t31 = ix_on(live, t30);
	res = ld_u32(x6 as *const u8, t31, 1);
	return res;
}

/// `wv_owner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4560c54a33318fc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat64(x0 as usize as u64);
	let t1 = ie3f59bb709e17b41(l, lid0, live, t0, x1);
	let t2 = i432ee795c44c84ee(l, lid0, live, t1);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		let t6 = splat(5u32);
		t3 = R([vbslq_u32(t4[0], t6[0], t3[0])]);
	}
	if any(&t5) {
		let t7: R<1>;
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t10 = [0u32; 16];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ic848a1b9e59e9e96(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 16], R<1>>(t10);
		} else {
			let t13 = splat64(x0 as usize as u64);
			t7 = ie3f59bb709e17b41(l, lid0, t5, t13, x1);
		}
		let t14: R<1>;
		let t15 = bits(&t5);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<1>, [u32; 16]>(t7);
			let mut t17 = [0u32; 16];
			let mut t18 = t15;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = id46bae68a696b38f(l, lid0, splat(u32::MAX), t16[j]);
				t17[j] = t19;
			}
			t14 = core::mem::transmute::<[u32; 16], R<1>>(t17);
		} else {
			t14 = if6b32ef2b360713a(l, lid0, t5, t7);
		}
		t3 = R([vbslq_u32(t5[0], t14[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `semi_key`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic456652784bd4934(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: R<1>, x4: &mut R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = 1i32 != 0;
	let t1 = iccfa373ce87741b5(l, lid0, live, x0, x1, x2, t0, x3, &mut (*x4));
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(1i32 as u32);
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = 0i32 != 0;
		let t5 = iccfa373ce87741b5(l, lid0, live, x0, x1, x2, t4, x3, &mut (*x4));
		let mut t6 = Z1;
		let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
		let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
		{
			let t9 = splat((-1i32) as u32);
			t6 = R([vbslq_u32(t7[0], t9[0], t6[0])]);
		}
		{
			let t10 = splat(0i32 as u32);
			t6 = R([vbslq_u32(t8[0], t10[0], t6[0])]);
		}
		res = R([vbslq_u32(live[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wave_filter_count_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic46e51618a7b31fd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `delta_runs_cap`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `cands_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4a317e659b8c503(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8) -> [[u8; 24]; 16] {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_21: u8 = 0;
	let mut x2_22: u16 = 0;
	let [mut x3, mut x4, mut x2_16, mut x2_20] = [Z1; 4];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 24]; 16] = [[0u8; 24]; 16];
	x2_0 = a0;
	x2_4 = a1;
	x2_8 = iec237eb39d5132c3(l, lid0, splat(u32::MAX), x0, a0);
	x2_12 = iec237eb39d5132c3(l, lid0, splat(u32::MAX), x0, a1);
	x3 = splat(a1);
	x4 = Z1;
	loop {
		let t0 = splat(4294967295u32);
		let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
		let t2 = splat(a0);
		let t3: R<1> = R([vcneq_u32(x3[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t4) { break; }
		let t5 = i964b9c0816f26332(l, lid0, splat(u32::MAX), x0, x3);
		let t6 = iaa12a17f2374d4ed(l, lid0, splat(u32::MAX), t5.as_ptr() as *const u8, 0u32);
		x4 = R([vaddq_u32(x4[0], t6[0])]);
		let t7 = iota(0u32);
		x3 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t7, 80);
	}
	let t8 = splat(a0);
	let t9: R<1> = R([vcneq_u32(x3[0], t8[0])]);
	x2_20 = R([vorrq_u32(vdupq_n_u32(if a0 == 4294967295u32 { u32::MAX } else { 0 }), t9[0])]);
	let mut t10 = Z1;
	let t11: R<1> = R([vmvnq_u32(x2_20[0])]);
	{
		let t12: u32;
		if ((x2_8) > (x2_12)) {
			t12 = x2_8;
		} else {
			t12 = x2_12;
		}
		let t13 = splat(t12);
		t10 = R([vbslq_u32(x2_20[0], t13[0], t10[0])]);
	}
	{
		let t14 = splat(x2_12.wrapping_sub(x2_8));
		let t15: R<1> = R([vaddq_u32(t14[0], x4[0])]);
		t10 = R([vbslq_u32(t11[0], t15[0], t10[0])]);
	}
	x2_16 = t10;
	let mut t16 = [[0u8; 24]; 16];
	let t17 = core::mem::transmute::<R<1>, [u32; 16]>(x2_16);
	let t18 = core::mem::transmute::<R<1>, [u32; 16]>(x2_20);
	for j in 0..16 { (t16[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0); (t16[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4); (t16[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8); (t16[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12); (t16[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t17[j]); (t16[j].as_mut_ptr().add(20) as *mut bool).write_unaligned(t18[j] != 0); (t16[j].as_mut_ptr().add(21) as *mut u8).write_unaligned(x2_21); (t16[j].as_mut_ptr().add(22) as *mut u16).write_unaligned(x2_22); }
	for j in 0..16 { { res[j] = (((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `consolidate_rowsout_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4e6a95c9174756f(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 16];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 16], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 16];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = ia8287d3bfa20040e(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = ia8287d3bfa20040e(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					idc2664276807d1d5(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `wv_holds`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4ed4784330e0ae0(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: i64, x3: *const u8, x4: u32, x5: u32) -> R<1> {
	let mut x8: u32 = 0;
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	let t0 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), x5, 0u32);
	x6 = idf6fe127fe965306(l, lid0, splat(u32::MAX), x0, x1, x2, x3, x4, t0);
	let t1 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), x5, 1u32);
	x7 = idf6fe127fe965306(l, lid0, splat(u32::MAX), x0, x1, x2, x3, x4, t1);
	x8 = i2eefbc2c77567abc(l, lid0, splat(u32::MAX), x0, x5);
	if ((x8) == (0u32)) {
		res = eq64(x6, x7);
		return res;
	}
	if ((x8) == (1u32)) {
		res = ne64(x6, x7);
		return res;
	}
	if ((x8) == (2u32)) {
		res = lt64s(x6, x7);
		return res;
	}
	if ((x8) == (3u32)) {
		res = ge64s(x7, x6);
		return res;
	}
	if ((x8) == (4u32)) {
		res = lt64s(x7, x6);
		return res;
	}
	res = ge64s(x6, x7);
	return res;
}

/// `clif_f16_start`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4fb956e740a84c8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i3c347fbd6da91de9(l, lid0, live, x0, x1, x2, x3);
	let t1 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t2 = lda_u32(t1, live);
	res = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 16>(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t0)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t2)))));
	return res;
}

/// `sk_clear_form`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic51006b3beebfbb2(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0: u32;
	if (((x3).wrapping_sub(x2)) >= (2u32)) {
		t0 = (x1.wrapping_add((x2.wrapping_add(1u32) as u64) as usize) as *const u8).read_unaligned() as u32;
	} else {
		t0 = 4294967295u32;
	}
	x6 = t0;
	if ((x6) == (1u32)) {
		x7 = x4;
		loop {
			let t1 = iota(x7);
			let t2 = splat(4096u32);
			let t3: R<1> = R([vcltq_u32(t1[0], t2[0])]);
			if !all(&t3) { break; }
			let t4 = Z1;
			let t5 = (x0.wrapping_add(2384usize) as *mut u32).add(x7 as usize);
			vst1q_u32(t5.add(0), t4[0]);
			x7 = x7.wrapping_add(x5);
		}
		let mut t6 = live;
		loop {
			let t7 = iota(x7);
			let t8 = splat(4096u32);
			let t9: R<1> = R([vcltq_u32(t7[0], t8[0])]);
			t6 = R([vandq_u32(t6[0], t9[0])]);
			if !any(&t6) { break; }
			let t10 = Z1;
			let t11 = (x0.wrapping_add(2384usize) as *mut u32).add(x7 as usize);
			if all(&t6) {
				vst1q_u32(t11.add(0), t10[0]);
			} else {
				stj_u32(t6, t10, |j| t11.add(j) as *mut u8);
			}
			let t12: R<1> = R([vandq_u32(t6[0], live[0])]);
			x7 = x7.wrapping_add(x5);
		}
	}
	if ((x6) == (3u32)) {
		x8 = x4;
		loop {
			let t13 = iota(x8);
			let t14 = splat(8192u32);
			let t15: R<1> = R([vcltq_u32(t13[0], t14[0])]);
			if !all(&t15) { break; }
			let t16 = Z1;
			let t17 = (x0.wrapping_add(51536usize) as *mut u32).add(x8 as usize);
			vst1q_u32(t17.add(0), t16[0]);
			x8 = x8.wrapping_add(x5);
		}
		let mut t18 = live;
		loop {
			let t19 = iota(x8);
			let t20 = splat(8192u32);
			let t21: R<1> = R([vcltq_u32(t19[0], t20[0])]);
			t18 = R([vandq_u32(t18[0], t21[0])]);
			if !any(&t18) { break; }
			let t22 = Z1;
			let t23 = (x0.wrapping_add(51536usize) as *mut u32).add(x8 as usize);
			if all(&t18) {
				vst1q_u32(t23.add(0), t22[0]);
			} else {
				stj_u32(t18, t22, |j| t23.add(j) as *mut u8);
			}
			let t24: R<1> = R([vandq_u32(t18[0], live[0])]);
			x8 = x8.wrapping_add(x5);
		}
	}
}

/// `merge_sketch_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic52bf0efba5c3ecb(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x33 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i4c2ae06c35142095(l, lid0, arg5, ph, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x35 = x29.wrapping_sub(x34);
	if (((x30) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 15))) {
	} else {
		let t1 = iota(x30);
		let t2 = Z1;
		let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			let mut t5 = splat(if x35 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x35) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t6: R<1>;
				let t7 = bits(&t4);
				let mut t8 = [0u32; 16];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
				t5 = t6;
			}
			let mut t11 = Z1;
			let t12: R<1> = R([vandq_u32(t4[0], t5[0])]);
			let t13: R<1> = R([vbicq_u32(t4[0], t5[0])]);
			{
				let t14 = splat(1u32);
				t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
			}
			{
				t11 = R([vbslq_u32(t13[0], t2[0], t11[0])]);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t11)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x36 = (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	let t16 = i04413c2151f27d1a(l, lid0, splat(u32::MAX), t0.as_ptr(), arg1, arg2, 0i32 != 0);
	let t17 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t17, (t16.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x39 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i47e61e9a914797c8(l, lid0, t16.as_ptr(), x39, t19, x35, x30, x31, shared, shared_x28, arg5);
}

/// `wave_join_write_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic599644c891460b7(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let mut x38: u32 = 0;
	let [mut x35, mut x37] = [Z1; 2];
	let mut x39 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(16u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		x33 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = splat64(x34 as usize as u64);
		let t13 = splat(3u32);
		let t14 = i5eb6b67aede8ef98(l, lid0, live, t12, t1, t13);
		let t15 = ix_on(live, t14);
		x35 = ld_u32(x34 as *const u8, t15, 1);
		x36 = (arg2 as *const u32).read_unaligned();
		let t16: R<1> = R([vshlq_u32(x35[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
		let t17 = splat(2u32);
		let t18: R<1> = R([vcneq_u32(t16[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		{
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			let t20 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x37 = i658c08ff96545426(l, lid0, live, x33, t20, x34, x32, x36, 2u32);
			let t21 = splat(4294967295u32);
			let t22: R<1> = R([vceqq_u32(x37[0], t21[0])]);
			let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
			{
				live = R([vbicq_u32(live[0], t23[0])]);
			}
			if any(&live) {
				let t24 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t25 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t26 = i556270d6317fc0ac(l, lid0, live, arg1, t24, t25, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
				let t27 = i73dc56f703b16cdf(l, lid0, live, x33, x34, x32, x36);
				let mut t28 = Z2;
				let t29: R<1> = R([vandq_u32(live[0], t27[0])]);
				let t30: R<1> = R([vbicq_u32(live[0], t27[0])]);
				if any(&t29) {
					let t31: R<2>;
					let t32 = bits(&t29);
					if t32.count_ones() <= 2 {
						let mut t33 = [0u32; 32];
						let mut t34 = t32;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t36: u64 = t35 as usize as u64;
							t33[j] = t36 as u32;
							t33[16 + j] = (t36 >> 32) as u32;
						}
						t31 = core::mem::transmute::<[u32; 32], R<2>>(t33);
					} else {
						let t37 = i3263a9b19f7c8ac8(l, lid0, t29, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t31 = splat64(t37 as usize as u64);
					}
					t28 = R(core::array::from_fn(|r| vbslq_u32(t29[0], t31[r], t28[r])));
				}
				if any(&t30) {
					let t38: R<2>;
					let t39 = bits(&t30);
					if t39.count_ones() <= 2 {
						let mut t40 = [0u32; 32];
						let mut t41 = t39;
						while t41 != 0 {
							let j = t41.trailing_zeros() as usize;
							t41 &= t41 - 1;
							let t42 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t43: u64 = t42 as usize as u64;
							t40[j] = t43 as u32;
							t40[16 + j] = (t43 >> 32) as u32;
						}
						t38 = core::mem::transmute::<[u32; 32], R<2>>(t40);
					} else {
						let t44 = i3263a9b19f7c8ac8(l, lid0, t30, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t38 = splat64(t44 as usize as u64);
					}
					t28 = R(core::array::from_fn(|r| vbslq_u32(t30[0], t38[r], t28[r])));
				}
				x39 = t28;
				let t45 = addrs_w(x39, live);
				let t46 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t47 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t48 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t49 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t50 = splat(268435455u32);
				let t51: R<1> = R([vandq_u32(x35[0], t50[0])]);
				let t52 = i1e410ff41a00678a(l, lid0, live, t0.as_ptr(), x33, t46, t47, t48, t49, t26.as_ptr(), x34, x32, x37, 2u32, x39, t51);
			}
		}
	}
}

/// `px_word`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5c4b77ac9088e54(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i0bd1cdfa0cb3bdb2(l, lid0, live, x1);
	res = (x0.wrapping_add((t0.wrapping_add(4u32).wrapping_add(4u32.wrapping_mul(5u32.wrapping_mul(x2).wrapping_add(x3))) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `k0_text`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5da7aa68a294e57(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = iota(x0i);
	let t1: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
	let t2: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	let t6 = id7ff4ee21ded30b0(l, lid0, live, t5, x1);
	res = cat_w(lo(t6), Z1);
	return res;
}

/// `st_adds`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5dbd219deeb38f0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `sk_vput`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5de1b2bef998174(l: &Launch, lid0: u32, x0: *const u8, mut x1: u32, mut x2: u64) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	loop {
		if !(x2 >= 128u64) { break; }
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
		(x0.wrapping_add((t0 as u64) as usize) as *mut u8).write_unaligned((x2 | 128u64) as u8);
		x2 = x2.wrapping_shr(7u64 as u32);
	}
	let t1 = x1;
	x1 = x1.wrapping_add(1u32);
	(x0.wrapping_add((t1 as u64) as usize) as *mut u8).write_unaligned(x2 as u8);
	res = x1;
	return res;
}

/// `rr_lang_names`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic639b04a99bb38ef(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	return res;
}

/// `ic_line`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6522407b9f492f1(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<2>) -> R<2> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0: R<1> = R([x1[0]]);
	let t1: R<1> = R([x0[0]]);
	let t2: R<1> = R([t0[0]]);
	x2 = cat_w(t1, Z1) * cat_w(t2, Z1);
	let t3 = sar64(x1, 32i64 as u32);
	let t4: R<1> = R([x0[0]]);
	x3 = cat_w(t4, Z1) * t3;
	let t5 = shl64(x3, 16u64 as u32);
	let t6 = shr64(x2, 16u64 as u32);
	res = t5 + t6;
	return res;
}

/// `clif_f17_size`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6a2901441011803(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> R<1> {
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res = Z1;
	x4 = i766c683189b45e5c(l, lid0, live, x0, x1, x2, x3);
	let t0 = i5d4294b8775fbfc3(l, lid0, live, x0, x1, x2, x4.wrapping_shr(32u64 as u32) as u32, x4 as u32, 0u32, 1u32, x3);
	res = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_max::<u32, _, _, _, 16>(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t0)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(1u32))));
	return res;
}

/// `merge_ranks_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6fdd7639737e950(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 16];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 16], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 16];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i6d97c1afa317e68c(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i6d97c1afa317e68c(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					idc2664276807d1d5(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `parts_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7474d6b40a5db1b(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> i64 {
	let mut live = splat(u32::MAX);
	let mut res: i64 = 0;
	res = (x0.wrapping_add((336u32.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *const i64).read_unaligned();
	return res;
}

/// `ukl_sg_shuffle_xor`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic75f83983a7ac625(l: &Launch, lid0: u32, x0: R<1>, x1: u32) -> R<1> {
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	let t0 = core::mem::transmute::<R<1>, [u32; 16]>(x0);
	let t1 = splat(x1 & 15u32);
	let t2 = core::mem::transmute::<R<1>, [u32; 16]>(t1);
	let mut t3 = [0u32; 16];
	for j in 0..16 { let v: u32 = match Some((j ^ t2[j] as usize) & 15) { Some(s) if (65535u32 >> s) & 1 != 0 => t0[s], Some(_) if !false => 0, _ => 0 }; t3[j] = v; }
	res = core::mem::transmute::<[u32; 16], R<1>>(t3);
	return res;
}

/// `ch_view_arity`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic77ae4622f2e0427(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) == (0u32)) {
		t0 = 5u32;
	} else {
		let mut t1: bool = x0 == 2u32;
		if !t1 {
			t1 = x0 == 3u32;
		}
		let t2: u32;
		if t1 {
			t2 = 4u32;
		} else {
			t2 = 3u32;
		}
		t0 = t2;
	}
	res = t0;
	return res;
}

/// `clif_f16_parent_step`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7956eb5b967544b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u64 {
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if ((x3) == (0u32)) {
		res = 4294967295u64;
		return res;
	}
	x4 = x3.wrapping_sub(1u32);
	x5 = i08b3c78d323831cc(l, lid0, live, x0, x1, x2, x4);
	if ((((x5) & (1u64))) == (0u64)) {
		res = x4 as u64;
		return res;
	}
	x6 = x5.wrapping_shr(2u64 as u32) as u32;
	if (((x6).wrapping_sub(1u32)) >= (x3)) {
		res = 4294967295u64;
		return res;
	}
	x7 = x3.wrapping_sub(x6);
	if ((((x5) & (2u64))) != (0u64)) {
		res = x7 as u64;
		return res;
	}
	if ((x7) == (0u32)) {
		res = 4294967295u64;
		return res;
	}
	res = 1u64.wrapping_shl(32u64 as u32) | (x7 as u64);
	return res;
}

/// `rel_continue_far`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7a97ec65ebd02c0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32, x3: u32, x4: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2 = splat(x4);
	let t3 = words1(t1);
	stj_u32(live, t2, |j| (x0 as *mut u8).add(t3[j] as usize * 1));
	let t4 = splat(208u32);
	let t5: R<1> = R([vaddq_u32(x1[0], t4[0])]);
	let t6 = splat(x2);
	let t7 = words1(t5);
	stj_u32(live, t6, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
	let t8 = splat(144u32);
	let t9: R<1> = R([vaddq_u32(x1[0], t8[0])]);
	let t10 = splat64((x3 as i64) as u64);
	let t11 = words1(t9);
	stj_u64(live, t10, |j| (x0 as *mut u8).add(t11[j] as usize * 1));
	let t12 = splat(4u32);
	let t13: R<1> = R([vaddq_u32(x1[0], t12[0])]);
	let t14 = ix_on(live, t13);
	let t15 = ld_u32(x0 as *const u8, t14, 1);
	let t16 = splat(82u32);
	let t17: R<1> = R([vorrq_u32(t15[0], t16[0])]);
	let t18 = words1(t13);
	stj_u32(live, t17, |j| (x0 as *mut u8).add(t18[j] as usize * 1));
}

/// `delta_work`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7ae15ec4983db47(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<2> {
	let [mut x1, mut x2] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 352);
	x1 = lda_u64(t2, live);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 352);
	let t5 = t4 + splat64(8u64);
	let t6 = x1 - splat64(1u64);
	let t7 = t6 * splat64(32u64);
	x2 = t5 + t7;
	let t8 = addrs_w(x2, live);
	let t9 = eq64(x1, splat64(0u64));
	let t10 = ldj_u32(|j| (t8[j] as *const u8) as *const u8);
	let t11 = splat(4294967295u32);
	let t12: R<1> = R([vcneq_u32(t10[0], t11[0])]);
	let t13: R<1> = R([vorrq_u32(t9[0], t12[0])]);
	let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
	{
		let t15 = splat64(0u64);
		res = R(core::array::from_fn(|r| vbslq_u32(t14[0], t15[r], res[r])));
		live = R([vbicq_u32(live[0], t14[0])]);
	}
	if any(&live) {
		let t16 = ix_on(live, t0);
		let t17 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t16, 352);
		let t18 = t17 + splat64(0u64.wrapping_mul(4u64));
		let t19 = lda_u32(t18, live);
		let t20 = x2 + splat64(16u64);
		let t21: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
		let t22 = ldj_u64(|j| (t21[j] as *const u8) as *const u8);
		let t23 = shr64(t22, 32u64 as u32);
		let t24: R<1> = R([t23[0]]);
		let t25: R<1> = R([vceqq_u32(t19[0], t24[0])]);
		let mut t26 = Z2;
		let t27: R<1> = R([vandq_u32(live[0], t25[0])]);
		let t28: R<1> = R([vbicq_u32(live[0], t25[0])]);
		if any(&t27) {
			let t29 = ix_on(t27, t0);
			let t30 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t29, 352);
			let t31 = ix_on(t27, t0);
			let t32 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t31, 352);
			let t33 = t32 + splat64(1u64.wrapping_mul(4u64));
			let t34 = lda_u32(t33, t27);
			let t35: R<1> = R([t34[0]]);
			let t36 = t30 - cat_w(t35, Z1);
			t26 = R(core::array::from_fn(|r| vbslq_u32(t27[0], t36[r], t26[r])));
		}
		if any(&t28) {
			let t37 = ix_on(t28, t0);
			let t38 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t37, 352);
			let t39 = t38 + splat64(0u64.wrapping_mul(4u64));
			let t40 = lda_u32(t39, t28);
			let t41 = Z1;
			let t42: R<1> = R([vceqq_u32(t40[0], t41[0])]);
			let mut t43 = Z2;
			let t44: R<1> = R([vandq_u32(t28[0], t42[0])]);
			let t45: R<1> = R([vbicq_u32(t28[0], t42[0])]);
			{
				let t46 = splat64(0u64);
				t43 = R(core::array::from_fn(|r| vbslq_u32(t44[0], t46[r], t43[r])));
			}
			if any(&t45) {
				let t47 = ix_on(t45, t0);
				let t48 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t47, 352);
				let t49 = t48 + splat64(2u64.wrapping_mul(4u64));
				let t50 = lda_u32(t49, t45);
				let t51 = x2 + splat64(16u64);
				let t52: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
				let t53 = ldj_u64(|j| (t52[j] as *const u8) as *const u8);
				let t54 = shr64(t53, 32u64 as u32);
				let t55: R<1> = R([t54[0]]);
				let t56: R<1> = R([vceqq_u32(t50[0], t55[0])]);
				let mut t57 = Z2;
				let t58: R<1> = R([vandq_u32(t45[0], t56[0])]);
				let t59: R<1> = R([vbicq_u32(t45[0], t56[0])]);
				if any(&t58) {
					let t60 = ix_on(t58, t0);
					let t61 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(8u64 as usize) as *const u8, t60, 352);
					let t62 = ix_on(t58, t0);
					let t63 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t62, 352);
					let t64 = t63 + splat64(3u64.wrapping_mul(4u64));
					let t65 = lda_u32(t64, t58);
					let t66: R<1> = R([t65[0]]);
					let t67 = t61 - cat_w(t66, Z1);
					t57 = R(core::array::from_fn(|r| vbslq_u32(t58[0], t67[r], t57[r])));
				}
				if any(&t59) {
					let t68 = ix_on(t59, t0);
					let t69 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t68, 352);
					let t70 = t69 + splat64(2u64.wrapping_mul(4u64));
					let t71 = lda_u32(t70, t59);
					let t72: R<1> = R([vceqq_u32(t71[0], t41[0])]);
					let mut t73 = Z2;
					let t74: R<1> = R([vandq_u32(t59[0], t72[0])]);
					let t75: R<1> = R([vbicq_u32(t59[0], t72[0])]);
					{
						let t76 = splat64(0u64);
						t73 = R(core::array::from_fn(|r| vbslq_u32(t74[0], t76[r], t73[r])));
					}
					if any(&t75) {
						let t77 = ix_on(t75, t0);
						let t78 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t77, 352);
						let t79 = t78 + splat64(4u64.wrapping_mul(4u64));
						let t80 = lda_u32(t79, t75);
						let t81 = x2 + splat64(16u64);
						let t82: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
						let t83 = ldj_u64(|j| (t82[j] as *const u8) as *const u8);
						let t84 = shr64(t83, 32u64 as u32);
						let t85: R<1> = R([t84[0]]);
						let t86: R<1> = R([vceqq_u32(t80[0], t85[0])]);
						let mut t87 = Z2;
						let t88: R<1> = R([vandq_u32(t75[0], t86[0])]);
						let t89: R<1> = R([vbicq_u32(t75[0], t86[0])]);
						if any(&t88) {
							let t90 = ix_on(t88, t0);
							let t91 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(16u64 as usize) as *const u8, t90, 352);
							let t92 = ix_on(t88, t0);
							let t93 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t92, 352);
							let t94 = t93 + splat64(5u64.wrapping_mul(4u64));
							let t95 = lda_u32(t94, t88);
							let t96: R<1> = R([t95[0]]);
							let t97 = t91 - cat_w(t96, Z1);
							t87 = R(core::array::from_fn(|r| vbslq_u32(t88[0], t97[r], t87[r])));
						}
						if any(&t89) {
							let t98 = ix_on(t89, t0);
							let t99 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t98, 352);
							let t100 = t99 + splat64(4u64.wrapping_mul(4u64));
							let t101 = lda_u32(t100, t89);
							let t102: R<1> = R([vceqq_u32(t101[0], t41[0])]);
							let mut t103 = Z2;
							let t104: R<1> = R([vandq_u32(t89[0], t102[0])]);
							let t105: R<1> = R([vbicq_u32(t89[0], t102[0])]);
							{
								let t106 = splat64(0u64);
								t103 = R(core::array::from_fn(|r| vbslq_u32(t104[0], t106[r], t103[r])));
							}
							if any(&t105) {
								let t107 = ix_on(t105, t0);
								let t108 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t107, 352);
								let t109 = t108 + splat64(6u64.wrapping_mul(4u64));
								let t110 = lda_u32(t109, t105);
								let t111 = x2 + splat64(16u64);
								let t112: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
								let t113 = ldj_u64(|j| (t112[j] as *const u8) as *const u8);
								let t114 = shr64(t113, 32u64 as u32);
								let t115: R<1> = R([t114[0]]);
								let t116: R<1> = R([vceqq_u32(t110[0], t115[0])]);
								let mut t117 = Z2;
								let t118: R<1> = R([vandq_u32(t105[0], t116[0])]);
								let t119: R<1> = R([vbicq_u32(t105[0], t116[0])]);
								if any(&t118) {
									let t120 = ix_on(t118, t0);
									let t121 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(24u64 as usize) as *const u8, t120, 352);
									let t122 = ix_on(t118, t0);
									let t123 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t122, 352);
									let t124 = t123 + splat64(7u64.wrapping_mul(4u64));
									let t125 = lda_u32(t124, t118);
									let t126: R<1> = R([t125[0]]);
									let t127 = t121 - cat_w(t126, Z1);
									t117 = R(core::array::from_fn(|r| vbslq_u32(t118[0], t127[r], t117[r])));
								}
								if any(&t119) {
									let t128 = ix_on(t119, t0);
									let t129 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t128, 352);
									let t130 = t129 + splat64(6u64.wrapping_mul(4u64));
									let t131 = lda_u32(t130, t119);
									let t132: R<1> = R([vceqq_u32(t131[0], t41[0])]);
									let mut t133 = Z2;
									let t134: R<1> = R([vandq_u32(t119[0], t132[0])]);
									let t135: R<1> = R([vbicq_u32(t119[0], t132[0])]);
									{
										let t136 = splat64(0u64);
										t133 = R(core::array::from_fn(|r| vbslq_u32(t134[0], t136[r], t133[r])));
									}
									if any(&t135) {
										let t137 = ix_on(t135, t0);
										let t138 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t137, 352);
										let t139 = t138 + splat64(8u64.wrapping_mul(4u64));
										let t140 = lda_u32(t139, t135);
										let t141 = x2 + splat64(16u64);
										let t142: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
										let t143 = ldj_u64(|j| (t142[j] as *const u8) as *const u8);
										let t144 = shr64(t143, 32u64 as u32);
										let t145: R<1> = R([t144[0]]);
										let t146: R<1> = R([vceqq_u32(t140[0], t145[0])]);
										let mut t147 = Z2;
										let t148: R<1> = R([vandq_u32(t135[0], t146[0])]);
										let t149: R<1> = R([vbicq_u32(t135[0], t146[0])]);
										if any(&t148) {
											let t150 = ix_on(t148, t0);
											let t151 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(32u64 as usize) as *const u8, t150, 352);
											let t152 = ix_on(t148, t0);
											let t153 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t152, 352);
											let t154 = t153 + splat64(9u64.wrapping_mul(4u64));
											let t155 = lda_u32(t154, t148);
											let t156: R<1> = R([t155[0]]);
											let t157 = t151 - cat_w(t156, Z1);
											t147 = R(core::array::from_fn(|r| vbslq_u32(t148[0], t157[r], t147[r])));
										}
										if any(&t149) {
											let t158 = ix_on(t149, t0);
											let t159 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t158, 352);
											let t160 = t159 + splat64(8u64.wrapping_mul(4u64));
											let t161 = lda_u32(t160, t149);
											let t162: R<1> = R([vceqq_u32(t161[0], t41[0])]);
											let mut t163 = Z2;
											let t164: R<1> = R([vandq_u32(t149[0], t162[0])]);
											let t165: R<1> = R([vbicq_u32(t149[0], t162[0])]);
											{
												let t166 = splat64(0u64);
												t163 = R(core::array::from_fn(|r| vbslq_u32(t164[0], t166[r], t163[r])));
											}
											if any(&t165) {
												let t167 = ix_on(t165, t0);
												let t168 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t167, 352);
												let t169 = t168 + splat64(10u64.wrapping_mul(4u64));
												let t170 = lda_u32(t169, t165);
												let t171 = x2 + splat64(16u64);
												let t172: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
												let t173 = ldj_u64(|j| (t172[j] as *const u8) as *const u8);
												let t174 = shr64(t173, 32u64 as u32);
												let t175: R<1> = R([t174[0]]);
												let t176: R<1> = R([vceqq_u32(t170[0], t175[0])]);
												let mut t177 = Z2;
												let t178: R<1> = R([vandq_u32(t165[0], t176[0])]);
												let t179: R<1> = R([vbicq_u32(t165[0], t176[0])]);
												if any(&t178) {
													let t180 = ix_on(t178, t0);
													let t181 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(40u64 as usize) as *const u8, t180, 352);
													let t182 = ix_on(t178, t0);
													let t183 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t182, 352);
													let t184 = t183 + splat64(11u64.wrapping_mul(4u64));
													let t185 = lda_u32(t184, t178);
													let t186: R<1> = R([t185[0]]);
													let t187 = t181 - cat_w(t186, Z1);
													t177 = R(core::array::from_fn(|r| vbslq_u32(t178[0], t187[r], t177[r])));
												}
												if any(&t179) {
													let t188 = ix_on(t179, t0);
													let t189 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t188, 352);
													let t190 = t189 + splat64(10u64.wrapping_mul(4u64));
													let t191 = lda_u32(t190, t179);
													let t192: R<1> = R([vceqq_u32(t191[0], t41[0])]);
													let mut t193 = Z2;
													let t194: R<1> = R([vandq_u32(t179[0], t192[0])]);
													let t195: R<1> = R([vbicq_u32(t179[0], t192[0])]);
													{
														let t196 = splat64(0u64);
														t193 = R(core::array::from_fn(|r| vbslq_u32(t194[0], t196[r], t193[r])));
													}
													if any(&t195) {
														let t197 = ix_on(t195, t0);
														let t198 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t197, 352);
														let t199 = t198 + splat64(12u64.wrapping_mul(4u64));
														let t200 = lda_u32(t199, t195);
														let t201 = x2 + splat64(16u64);
														let t202: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
														let t203 = ldj_u64(|j| (t202[j] as *const u8) as *const u8);
														let t204 = shr64(t203, 32u64 as u32);
														let t205: R<1> = R([t204[0]]);
														let t206: R<1> = R([vceqq_u32(t200[0], t205[0])]);
														let mut t207 = Z2;
														let t208: R<1> = R([vandq_u32(t195[0], t206[0])]);
														let t209: R<1> = R([vbicq_u32(t195[0], t206[0])]);
														if any(&t208) {
															let t210 = ix_on(t208, t0);
															let t211 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(48u64 as usize) as *const u8, t210, 352);
															let t212 = ix_on(t208, t0);
															let t213 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t212, 352);
															let t214 = t213 + splat64(13u64.wrapping_mul(4u64));
															let t215 = lda_u32(t214, t208);
															let t216: R<1> = R([t215[0]]);
															let t217 = t211 - cat_w(t216, Z1);
															t207 = R(core::array::from_fn(|r| vbslq_u32(t208[0], t217[r], t207[r])));
														}
														if any(&t209) {
															let t218 = ix_on(t209, t0);
															let t219 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t218, 352);
															let t220 = t219 + splat64(12u64.wrapping_mul(4u64));
															let t221 = lda_u32(t220, t209);
															let t222: R<1> = R([vceqq_u32(t221[0], t41[0])]);
															let mut t223 = Z2;
															let t224: R<1> = R([vandq_u32(t209[0], t222[0])]);
															let t225: R<1> = R([vbicq_u32(t209[0], t222[0])]);
															{
																let t226 = splat64(0u64);
																t223 = R(core::array::from_fn(|r| vbslq_u32(t224[0], t226[r], t223[r])));
															}
															if any(&t225) {
																let t227 = ix_on(t225, t0);
																let t228 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t227, 352);
																let t229 = t228 + splat64(14u64.wrapping_mul(4u64));
																let t230 = lda_u32(t229, t225);
																let t231 = x2 + splat64(16u64);
																let t232: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																let t233 = ldj_u64(|j| (t232[j] as *const u8) as *const u8);
																let t234 = shr64(t233, 32u64 as u32);
																let t235: R<1> = R([t234[0]]);
																let t236: R<1> = R([vceqq_u32(t230[0], t235[0])]);
																let mut t237 = Z2;
																let t238: R<1> = R([vandq_u32(t225[0], t236[0])]);
																let t239: R<1> = R([vbicq_u32(t225[0], t236[0])]);
																if any(&t238) {
																	let t240 = ix_on(t238, t0);
																	let t241 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(56u64 as usize) as *const u8, t240, 352);
																	let t242 = ix_on(t238, t0);
																	let t243 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t242, 352);
																	let t244 = t243 + splat64(15u64.wrapping_mul(4u64));
																	let t245 = lda_u32(t244, t238);
																	let t246: R<1> = R([t245[0]]);
																	let t247 = t241 - cat_w(t246, Z1);
																	t237 = R(core::array::from_fn(|r| vbslq_u32(t238[0], t247[r], t237[r])));
																}
																if any(&t239) {
																	let t248 = ix_on(t239, t0);
																	let t249 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t248, 352);
																	let t250 = t249 + splat64(14u64.wrapping_mul(4u64));
																	let t251 = lda_u32(t250, t239);
																	let t252: R<1> = R([vceqq_u32(t251[0], t41[0])]);
																	let mut t253 = Z2;
																	let t254: R<1> = R([vandq_u32(t239[0], t252[0])]);
																	let t255: R<1> = R([vbicq_u32(t239[0], t252[0])]);
																	{
																		let t256 = splat64(0u64);
																		t253 = R(core::array::from_fn(|r| vbslq_u32(t254[0], t256[r], t253[r])));
																	}
																	if any(&t255) {
																		let t257 = ix_on(t255, t0);
																		let t258 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t257, 352);
																		let t259 = t258 + splat64(16u64.wrapping_mul(4u64));
																		let t260 = lda_u32(t259, t255);
																		let t261 = x2 + splat64(16u64);
																		let t262: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																		let t263 = ldj_u64(|j| (t262[j] as *const u8) as *const u8);
																		let t264 = shr64(t263, 32u64 as u32);
																		let t265: R<1> = R([t264[0]]);
																		let t266: R<1> = R([vceqq_u32(t260[0], t265[0])]);
																		let mut t267 = Z2;
																		let t268: R<1> = R([vandq_u32(t255[0], t266[0])]);
																		let t269: R<1> = R([vbicq_u32(t255[0], t266[0])]);
																		if any(&t268) {
																			let t270 = ix_on(t268, t0);
																			let t271 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(64u64 as usize) as *const u8, t270, 352);
																			let t272 = ix_on(t268, t0);
																			let t273 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t272, 352);
																			let t274 = t273 + splat64(17u64.wrapping_mul(4u64));
																			let t275 = lda_u32(t274, t268);
																			let t276: R<1> = R([t275[0]]);
																			let t277 = t271 - cat_w(t276, Z1);
																			t267 = R(core::array::from_fn(|r| vbslq_u32(t268[0], t277[r], t267[r])));
																		}
																		if any(&t269) {
																			let t278 = ix_on(t269, t0);
																			let t279 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t278, 352);
																			let t280 = t279 + splat64(16u64.wrapping_mul(4u64));
																			let t281 = lda_u32(t280, t269);
																			let t282: R<1> = R([vceqq_u32(t281[0], t41[0])]);
																			let mut t283 = Z2;
																			let t284: R<1> = R([vandq_u32(t269[0], t282[0])]);
																			let t285: R<1> = R([vbicq_u32(t269[0], t282[0])]);
																			{
																				let t286 = splat64(0u64);
																				t283 = R(core::array::from_fn(|r| vbslq_u32(t284[0], t286[r], t283[r])));
																			}
																			if any(&t285) {
																				let t287 = ix_on(t285, t0);
																				let t288 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t287, 352);
																				let t289 = t288 + splat64(18u64.wrapping_mul(4u64));
																				let t290 = lda_u32(t289, t285);
																				let t291 = x2 + splat64(16u64);
																				let t292: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																				let t293 = ldj_u64(|j| (t292[j] as *const u8) as *const u8);
																				let t294 = shr64(t293, 32u64 as u32);
																				let t295: R<1> = R([t294[0]]);
																				let t296: R<1> = R([vceqq_u32(t290[0], t295[0])]);
																				let mut t297 = Z2;
																				let t298: R<1> = R([vandq_u32(t285[0], t296[0])]);
																				let t299: R<1> = R([vbicq_u32(t285[0], t296[0])]);
																				if any(&t298) {
																					let t300 = ix_on(t298, t0);
																					let t301 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(72u64 as usize) as *const u8, t300, 352);
																					let t302 = ix_on(t298, t0);
																					let t303 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t302, 352);
																					let t304 = t303 + splat64(19u64.wrapping_mul(4u64));
																					let t305 = lda_u32(t304, t298);
																					let t306: R<1> = R([t305[0]]);
																					let t307 = t301 - cat_w(t306, Z1);
																					t297 = R(core::array::from_fn(|r| vbslq_u32(t298[0], t307[r], t297[r])));
																				}
																				if any(&t299) {
																					let t308 = ix_on(t299, t0);
																					let t309 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t308, 352);
																					let t310 = t309 + splat64(18u64.wrapping_mul(4u64));
																					let t311 = lda_u32(t310, t299);
																					let t312: R<1> = R([vceqq_u32(t311[0], t41[0])]);
																					let mut t313 = Z2;
																					let t314: R<1> = R([vandq_u32(t299[0], t312[0])]);
																					let t315: R<1> = R([vbicq_u32(t299[0], t312[0])]);
																					{
																						let t316 = splat64(0u64);
																						t313 = R(core::array::from_fn(|r| vbslq_u32(t314[0], t316[r], t313[r])));
																					}
																					if any(&t315) {
																						let t317 = ix_on(t315, t0);
																						let t318 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t317, 352);
																						let t319 = t318 + splat64(20u64.wrapping_mul(4u64));
																						let t320 = lda_u32(t319, t315);
																						let t321 = x2 + splat64(16u64);
																						let t322: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																						let t323 = ldj_u64(|j| (t322[j] as *const u8) as *const u8);
																						let t324 = shr64(t323, 32u64 as u32);
																						let t325: R<1> = R([t324[0]]);
																						let t326: R<1> = R([vceqq_u32(t320[0], t325[0])]);
																						let mut t327 = Z2;
																						let t328: R<1> = R([vandq_u32(t315[0], t326[0])]);
																						let t329: R<1> = R([vbicq_u32(t315[0], t326[0])]);
																						if any(&t328) {
																							let t330 = ix_on(t328, t0);
																							let t331 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(80u64 as usize) as *const u8, t330, 352);
																							let t332 = ix_on(t328, t0);
																							let t333 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t332, 352);
																							let t334 = t333 + splat64(21u64.wrapping_mul(4u64));
																							let t335 = lda_u32(t334, t328);
																							let t336: R<1> = R([t335[0]]);
																							let t337 = t331 - cat_w(t336, Z1);
																							t327 = R(core::array::from_fn(|r| vbslq_u32(t328[0], t337[r], t327[r])));
																						}
																						if any(&t329) {
																							let t338 = ix_on(t329, t0);
																							let t339 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t338, 352);
																							let t340 = t339 + splat64(20u64.wrapping_mul(4u64));
																							let t341 = lda_u32(t340, t329);
																							let t342: R<1> = R([vceqq_u32(t341[0], t41[0])]);
																							let mut t343 = Z2;
																							let t344: R<1> = R([vandq_u32(t329[0], t342[0])]);
																							let t345: R<1> = R([vbicq_u32(t329[0], t342[0])]);
																							{
																								let t346 = splat64(0u64);
																								t343 = R(core::array::from_fn(|r| vbslq_u32(t344[0], t346[r], t343[r])));
																							}
																							if any(&t345) {
																								let t347 = ix_on(t345, t0);
																								let t348 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t347, 352);
																								let t349 = t348 + splat64(22u64.wrapping_mul(4u64));
																								let t350 = lda_u32(t349, t345);
																								let t351 = x2 + splat64(16u64);
																								let t352: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																								let t353 = ldj_u64(|j| (t352[j] as *const u8) as *const u8);
																								let t354 = shr64(t353, 32u64 as u32);
																								let t355: R<1> = R([t354[0]]);
																								let t356: R<1> = R([vceqq_u32(t350[0], t355[0])]);
																								let mut t357 = Z2;
																								let t358: R<1> = R([vandq_u32(t345[0], t356[0])]);
																								let t359: R<1> = R([vbicq_u32(t345[0], t356[0])]);
																								if any(&t358) {
																									let t360 = ix_on(t358, t0);
																									let t361 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(88u64 as usize) as *const u8, t360, 352);
																									let t362 = ix_on(t358, t0);
																									let t363 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t362, 352);
																									let t364 = t363 + splat64(23u64.wrapping_mul(4u64));
																									let t365 = lda_u32(t364, t358);
																									let t366: R<1> = R([t365[0]]);
																									let t367 = t361 - cat_w(t366, Z1);
																									t357 = R(core::array::from_fn(|r| vbslq_u32(t358[0], t367[r], t357[r])));
																								}
																								if any(&t359) {
																									let t368 = ix_on(t359, t0);
																									let t369 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t368, 352);
																									let t370 = t369 + splat64(22u64.wrapping_mul(4u64));
																									let t371 = lda_u32(t370, t359);
																									let t372: R<1> = R([vceqq_u32(t371[0], t41[0])]);
																									let mut t373 = Z2;
																									let t374: R<1> = R([vandq_u32(t359[0], t372[0])]);
																									let t375: R<1> = R([vbicq_u32(t359[0], t372[0])]);
																									{
																										let t376 = splat64(0u64);
																										t373 = R(core::array::from_fn(|r| vbslq_u32(t374[0], t376[r], t373[r])));
																									}
																									if any(&t375) {
																										let t377 = ix_on(t375, t0);
																										let t378 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t377, 352);
																										let t379 = t378 + splat64(24u64.wrapping_mul(4u64));
																										let t380 = lda_u32(t379, t375);
																										let t381 = x2 + splat64(16u64);
																										let t382: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																										let t383 = ldj_u64(|j| (t382[j] as *const u8) as *const u8);
																										let t384 = shr64(t383, 32u64 as u32);
																										let t385: R<1> = R([t384[0]]);
																										let t386: R<1> = R([vceqq_u32(t380[0], t385[0])]);
																										let mut t387 = Z2;
																										let t388: R<1> = R([vandq_u32(t375[0], t386[0])]);
																										let t389: R<1> = R([vbicq_u32(t375[0], t386[0])]);
																										if any(&t388) {
																											let t390 = ix_on(t388, t0);
																											let t391 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(96u64 as usize) as *const u8, t390, 352);
																											let t392 = ix_on(t388, t0);
																											let t393 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t392, 352);
																											let t394 = t393 + splat64(25u64.wrapping_mul(4u64));
																											let t395 = lda_u32(t394, t388);
																											let t396: R<1> = R([t395[0]]);
																											let t397 = t391 - cat_w(t396, Z1);
																											t387 = R(core::array::from_fn(|r| vbslq_u32(t388[0], t397[r], t387[r])));
																										}
																										if any(&t389) {
																											let t398 = ix_on(t389, t0);
																											let t399 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t398, 352);
																											let t400 = t399 + splat64(24u64.wrapping_mul(4u64));
																											let t401 = lda_u32(t400, t389);
																											let t402: R<1> = R([vceqq_u32(t401[0], t41[0])]);
																											let mut t403 = Z2;
																											let t404: R<1> = R([vandq_u32(t389[0], t402[0])]);
																											let t405: R<1> = R([vbicq_u32(t389[0], t402[0])]);
																											{
																												let t406 = splat64(0u64);
																												t403 = R(core::array::from_fn(|r| vbslq_u32(t404[0], t406[r], t403[r])));
																											}
																											if any(&t405) {
																												let t407 = ix_on(t405, t0);
																												let t408 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t407, 352);
																												let t409 = t408 + splat64(26u64.wrapping_mul(4u64));
																												let t410 = lda_u32(t409, t405);
																												let t411 = x2 + splat64(16u64);
																												let t412: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																												let t413 = ldj_u64(|j| (t412[j] as *const u8) as *const u8);
																												let t414 = shr64(t413, 32u64 as u32);
																												let t415: R<1> = R([t414[0]]);
																												let t416: R<1> = R([vceqq_u32(t410[0], t415[0])]);
																												let mut t417 = Z2;
																												let t418: R<1> = R([vandq_u32(t405[0], t416[0])]);
																												let t419: R<1> = R([vbicq_u32(t405[0], t416[0])]);
																												if any(&t418) {
																													let t420 = ix_on(t418, t0);
																													let t421 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(104u64 as usize) as *const u8, t420, 352);
																													let t422 = ix_on(t418, t0);
																													let t423 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t422, 352);
																													let t424 = t423 + splat64(27u64.wrapping_mul(4u64));
																													let t425 = lda_u32(t424, t418);
																													let t426: R<1> = R([t425[0]]);
																													let t427 = t421 - cat_w(t426, Z1);
																													t417 = R(core::array::from_fn(|r| vbslq_u32(t418[0], t427[r], t417[r])));
																												}
																												if any(&t419) {
																													let t428 = ix_on(t419, t0);
																													let t429 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t428, 352);
																													let t430 = t429 + splat64(26u64.wrapping_mul(4u64));
																													let t431 = lda_u32(t430, t419);
																													let t432: R<1> = R([vceqq_u32(t431[0], t41[0])]);
																													let mut t433 = Z2;
																													let t434: R<1> = R([vandq_u32(t419[0], t432[0])]);
																													let t435: R<1> = R([vbicq_u32(t419[0], t432[0])]);
																													{
																														let t436 = splat64(0u64);
																														t433 = R(core::array::from_fn(|r| vbslq_u32(t434[0], t436[r], t433[r])));
																													}
																													if any(&t435) {
																														let t437 = ix_on(t435, t0);
																														let t438 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t437, 352);
																														let t439 = t438 + splat64(28u64.wrapping_mul(4u64));
																														let t440 = lda_u32(t439, t435);
																														let t441 = x2 + splat64(16u64);
																														let t442: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																														let t443 = ldj_u64(|j| (t442[j] as *const u8) as *const u8);
																														let t444 = shr64(t443, 32u64 as u32);
																														let t445: R<1> = R([t444[0]]);
																														let t446: R<1> = R([vceqq_u32(t440[0], t445[0])]);
																														let mut t447 = Z2;
																														let t448: R<1> = R([vandq_u32(t435[0], t446[0])]);
																														let t449: R<1> = R([vbicq_u32(t435[0], t446[0])]);
																														if any(&t448) {
																															let t450 = ix_on(t448, t0);
																															let t451 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(112u64 as usize) as *const u8, t450, 352);
																															let t452 = ix_on(t448, t0);
																															let t453 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t452, 352);
																															let t454 = t453 + splat64(29u64.wrapping_mul(4u64));
																															let t455 = lda_u32(t454, t448);
																															let t456: R<1> = R([t455[0]]);
																															let t457 = t451 - cat_w(t456, Z1);
																															t447 = R(core::array::from_fn(|r| vbslq_u32(t448[0], t457[r], t447[r])));
																														}
																														if any(&t449) {
																															let t458 = ix_on(t449, t0);
																															let t459 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t458, 352);
																															let t460 = t459 + splat64(28u64.wrapping_mul(4u64));
																															let t461 = lda_u32(t460, t449);
																															let t462: R<1> = R([vceqq_u32(t461[0], t41[0])]);
																															let mut t463 = Z2;
																															let t464: R<1> = R([vandq_u32(t449[0], t462[0])]);
																															let t465: R<1> = R([vbicq_u32(t449[0], t462[0])]);
																															{
																																let t466 = splat64(0u64);
																																t463 = R(core::array::from_fn(|r| vbslq_u32(t464[0], t466[r], t463[r])));
																															}
																															if any(&t465) {
																																let t467 = ix_on(t465, t0);
																																let t468 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t467, 352);
																																let t469 = t468 + splat64(30u64.wrapping_mul(4u64));
																																let t470 = lda_u32(t469, t465);
																																let t471 = x2 + splat64(16u64);
																																let t472: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																let t473 = ldj_u64(|j| (t472[j] as *const u8) as *const u8);
																																let t474 = shr64(t473, 32u64 as u32);
																																let t475: R<1> = R([t474[0]]);
																																let t476: R<1> = R([vceqq_u32(t470[0], t475[0])]);
																																let mut t477 = Z2;
																																let t478: R<1> = R([vandq_u32(t465[0], t476[0])]);
																																let t479: R<1> = R([vbicq_u32(t465[0], t476[0])]);
																																if any(&t478) {
																																	let t480 = ix_on(t478, t0);
																																	let t481 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(120u64 as usize) as *const u8, t480, 352);
																																	let t482 = ix_on(t478, t0);
																																	let t483 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t482, 352);
																																	let t484 = t483 + splat64(31u64.wrapping_mul(4u64));
																																	let t485 = lda_u32(t484, t478);
																																	let t486: R<1> = R([t485[0]]);
																																	let t487 = t481 - cat_w(t486, Z1);
																																	t477 = R(core::array::from_fn(|r| vbslq_u32(t478[0], t487[r], t477[r])));
																																}
																																if any(&t479) {
																																	let t488 = ix_on(t479, t0);
																																	let t489 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t488, 352);
																																	let t490 = t489 + splat64(30u64.wrapping_mul(4u64));
																																	let t491 = lda_u32(t490, t479);
																																	let t492: R<1> = R([vceqq_u32(t491[0], t41[0])]);
																																	let mut t493 = Z2;
																																	let t494: R<1> = R([vandq_u32(t479[0], t492[0])]);
																																	let t495: R<1> = R([vbicq_u32(t479[0], t492[0])]);
																																	{
																																		let t496 = splat64(0u64);
																																		t493 = R(core::array::from_fn(|r| vbslq_u32(t494[0], t496[r], t493[r])));
																																	}
																																	if any(&t495) {
																																		let t497 = ix_on(t495, t0);
																																		let t498 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t497, 352);
																																		let t499 = t498 + splat64(32u64.wrapping_mul(4u64));
																																		let t500 = lda_u32(t499, t495);
																																		let t501 = x2 + splat64(16u64);
																																		let t502: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																		let t503 = ldj_u64(|j| (t502[j] as *const u8) as *const u8);
																																		let t504 = shr64(t503, 32u64 as u32);
																																		let t505: R<1> = R([t504[0]]);
																																		let t506: R<1> = R([vceqq_u32(t500[0], t505[0])]);
																																		let mut t507 = Z2;
																																		let t508: R<1> = R([vandq_u32(t495[0], t506[0])]);
																																		let t509: R<1> = R([vbicq_u32(t495[0], t506[0])]);
																																		if any(&t508) {
																																			let t510 = ix_on(t508, t0);
																																			let t511 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(128u64 as usize) as *const u8, t510, 352);
																																			let t512 = ix_on(t508, t0);
																																			let t513 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t512, 352);
																																			let t514 = t513 + splat64(33u64.wrapping_mul(4u64));
																																			let t515 = lda_u32(t514, t508);
																																			let t516: R<1> = R([t515[0]]);
																																			let t517 = t511 - cat_w(t516, Z1);
																																			t507 = R(core::array::from_fn(|r| vbslq_u32(t508[0], t517[r], t507[r])));
																																		}
																																		if any(&t509) {
																																			let t518 = ix_on(t509, t0);
																																			let t519 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t518, 352);
																																			let t520 = t519 + splat64(32u64.wrapping_mul(4u64));
																																			let t521 = lda_u32(t520, t509);
																																			let t522: R<1> = R([vceqq_u32(t521[0], t41[0])]);
																																			let mut t523 = Z2;
																																			let t524: R<1> = R([vandq_u32(t509[0], t522[0])]);
																																			let t525: R<1> = R([vbicq_u32(t509[0], t522[0])]);
																																			{
																																				let t526 = splat64(0u64);
																																				t523 = R(core::array::from_fn(|r| vbslq_u32(t524[0], t526[r], t523[r])));
																																			}
																																			if any(&t525) {
																																				let t527 = ix_on(t525, t0);
																																				let t528 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t527, 352);
																																				let t529 = t528 + splat64(34u64.wrapping_mul(4u64));
																																				let t530 = lda_u32(t529, t525);
																																				let t531 = x2 + splat64(16u64);
																																				let t532: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																				let t533 = ldj_u64(|j| (t532[j] as *const u8) as *const u8);
																																				let t534 = shr64(t533, 32u64 as u32);
																																				let t535: R<1> = R([t534[0]]);
																																				let t536: R<1> = R([vceqq_u32(t530[0], t535[0])]);
																																				let mut t537 = Z2;
																																				let t538: R<1> = R([vandq_u32(t525[0], t536[0])]);
																																				let t539: R<1> = R([vbicq_u32(t525[0], t536[0])]);
																																				if any(&t538) {
																																					let t540 = ix_on(t538, t0);
																																					let t541 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(136u64 as usize) as *const u8, t540, 352);
																																					let t542 = ix_on(t538, t0);
																																					let t543 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t542, 352);
																																					let t544 = t543 + splat64(35u64.wrapping_mul(4u64));
																																					let t545 = lda_u32(t544, t538);
																																					let t546: R<1> = R([t545[0]]);
																																					let t547 = t541 - cat_w(t546, Z1);
																																					t537 = R(core::array::from_fn(|r| vbslq_u32(t538[0], t547[r], t537[r])));
																																				}
																																				if any(&t539) {
																																					let t548 = ix_on(t539, t0);
																																					let t549 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t548, 352);
																																					let t550 = t549 + splat64(34u64.wrapping_mul(4u64));
																																					let t551 = lda_u32(t550, t539);
																																					let t552: R<1> = R([vceqq_u32(t551[0], t41[0])]);
																																					let mut t553 = Z2;
																																					let t554: R<1> = R([vandq_u32(t539[0], t552[0])]);
																																					let t555: R<1> = R([vbicq_u32(t539[0], t552[0])]);
																																					{
																																						let t556 = splat64(0u64);
																																						t553 = R(core::array::from_fn(|r| vbslq_u32(t554[0], t556[r], t553[r])));
																																					}
																																					if any(&t555) {
																																						let t557 = ix_on(t555, t0);
																																						let t558 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t557, 352);
																																						let t559 = t558 + splat64(36u64.wrapping_mul(4u64));
																																						let t560 = lda_u32(t559, t555);
																																						let t561 = x2 + splat64(16u64);
																																						let t562: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																						let t563 = ldj_u64(|j| (t562[j] as *const u8) as *const u8);
																																						let t564 = shr64(t563, 32u64 as u32);
																																						let t565: R<1> = R([t564[0]]);
																																						let t566: R<1> = R([vceqq_u32(t560[0], t565[0])]);
																																						let mut t567 = Z2;
																																						let t568: R<1> = R([vandq_u32(t555[0], t566[0])]);
																																						let t569: R<1> = R([vbicq_u32(t555[0], t566[0])]);
																																						if any(&t568) {
																																							let t570 = ix_on(t568, t0);
																																							let t571 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(144u64 as usize) as *const u8, t570, 352);
																																							let t572 = ix_on(t568, t0);
																																							let t573 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t572, 352);
																																							let t574 = t573 + splat64(37u64.wrapping_mul(4u64));
																																							let t575 = lda_u32(t574, t568);
																																							let t576: R<1> = R([t575[0]]);
																																							let t577 = t571 - cat_w(t576, Z1);
																																							t567 = R(core::array::from_fn(|r| vbslq_u32(t568[0], t577[r], t567[r])));
																																						}
																																						if any(&t569) {
																																							let t578 = ix_on(t569, t0);
																																							let t579 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t578, 352);
																																							let t580 = t579 + splat64(36u64.wrapping_mul(4u64));
																																							let t581 = lda_u32(t580, t569);
																																							let t582: R<1> = R([vceqq_u32(t581[0], t41[0])]);
																																							let mut t583 = Z2;
																																							let t584: R<1> = R([vandq_u32(t569[0], t582[0])]);
																																							let t585: R<1> = R([vbicq_u32(t569[0], t582[0])]);
																																							{
																																								let t586 = splat64(0u64);
																																								t583 = R(core::array::from_fn(|r| vbslq_u32(t584[0], t586[r], t583[r])));
																																							}
																																							if any(&t585) {
																																								let t587 = ix_on(t585, t0);
																																								let t588 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t587, 352);
																																								let t589 = t588 + splat64(38u64.wrapping_mul(4u64));
																																								let t590 = lda_u32(t589, t585);
																																								let t591 = x2 + splat64(16u64);
																																								let t592: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																								let t593 = ldj_u64(|j| (t592[j] as *const u8) as *const u8);
																																								let t594 = shr64(t593, 32u64 as u32);
																																								let t595: R<1> = R([t594[0]]);
																																								let t596: R<1> = R([vceqq_u32(t590[0], t595[0])]);
																																								let mut t597 = Z2;
																																								let t598: R<1> = R([vandq_u32(t585[0], t596[0])]);
																																								let t599: R<1> = R([vbicq_u32(t585[0], t596[0])]);
																																								if any(&t598) {
																																									let t600 = ix_on(t598, t0);
																																									let t601 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(152u64 as usize) as *const u8, t600, 352);
																																									let t602 = ix_on(t598, t0);
																																									let t603 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t602, 352);
																																									let t604 = t603 + splat64(39u64.wrapping_mul(4u64));
																																									let t605 = lda_u32(t604, t598);
																																									let t606: R<1> = R([t605[0]]);
																																									let t607 = t601 - cat_w(t606, Z1);
																																									t597 = R(core::array::from_fn(|r| vbslq_u32(t598[0], t607[r], t597[r])));
																																								}
																																								if any(&t599) {
																																									let t608 = ix_on(t599, t0);
																																									let t609 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t608, 352);
																																									let t610 = t609 + splat64(38u64.wrapping_mul(4u64));
																																									let t611 = lda_u32(t610, t599);
																																									let t612: R<1> = R([vceqq_u32(t611[0], t41[0])]);
																																									let mut t613 = Z2;
																																									let t614: R<1> = R([vandq_u32(t599[0], t612[0])]);
																																									let t615: R<1> = R([vbicq_u32(t599[0], t612[0])]);
																																									{
																																										let t616 = splat64(0u64);
																																										t613 = R(core::array::from_fn(|r| vbslq_u32(t614[0], t616[r], t613[r])));
																																									}
																																									{
																																										let t617 = splat64(0u64);
																																										t613 = R(core::array::from_fn(|r| vbslq_u32(t615[0], t617[r], t613[r])));
																																									}
																																									t597 = R(core::array::from_fn(|r| vbslq_u32(t599[0], t613[r], t597[r])));
																																								}
																																								t583 = R(core::array::from_fn(|r| vbslq_u32(t585[0], t597[r], t583[r])));
																																							}
																																							t567 = R(core::array::from_fn(|r| vbslq_u32(t569[0], t583[r], t567[r])));
																																						}
																																						t553 = R(core::array::from_fn(|r| vbslq_u32(t555[0], t567[r], t553[r])));
																																					}
																																					t537 = R(core::array::from_fn(|r| vbslq_u32(t539[0], t553[r], t537[r])));
																																				}
																																				t523 = R(core::array::from_fn(|r| vbslq_u32(t525[0], t537[r], t523[r])));
																																			}
																																			t507 = R(core::array::from_fn(|r| vbslq_u32(t509[0], t523[r], t507[r])));
																																		}
																																		t493 = R(core::array::from_fn(|r| vbslq_u32(t495[0], t507[r], t493[r])));
																																	}
																																	t477 = R(core::array::from_fn(|r| vbslq_u32(t479[0], t493[r], t477[r])));
																																}
																																t463 = R(core::array::from_fn(|r| vbslq_u32(t465[0], t477[r], t463[r])));
																															}
																															t447 = R(core::array::from_fn(|r| vbslq_u32(t449[0], t463[r], t447[r])));
																														}
																														t433 = R(core::array::from_fn(|r| vbslq_u32(t435[0], t447[r], t433[r])));
																													}
																													t417 = R(core::array::from_fn(|r| vbslq_u32(t419[0], t433[r], t417[r])));
																												}
																												t403 = R(core::array::from_fn(|r| vbslq_u32(t405[0], t417[r], t403[r])));
																											}
																											t387 = R(core::array::from_fn(|r| vbslq_u32(t389[0], t403[r], t387[r])));
																										}
																										t373 = R(core::array::from_fn(|r| vbslq_u32(t375[0], t387[r], t373[r])));
																									}
																									t357 = R(core::array::from_fn(|r| vbslq_u32(t359[0], t373[r], t357[r])));
																								}
																								t343 = R(core::array::from_fn(|r| vbslq_u32(t345[0], t357[r], t343[r])));
																							}
																							t327 = R(core::array::from_fn(|r| vbslq_u32(t329[0], t343[r], t327[r])));
																						}
																						t313 = R(core::array::from_fn(|r| vbslq_u32(t315[0], t327[r], t313[r])));
																					}
																					t297 = R(core::array::from_fn(|r| vbslq_u32(t299[0], t313[r], t297[r])));
																				}
																				t283 = R(core::array::from_fn(|r| vbslq_u32(t285[0], t297[r], t283[r])));
																			}
																			t267 = R(core::array::from_fn(|r| vbslq_u32(t269[0], t283[r], t267[r])));
																		}
																		t253 = R(core::array::from_fn(|r| vbslq_u32(t255[0], t267[r], t253[r])));
																	}
																	t237 = R(core::array::from_fn(|r| vbslq_u32(t239[0], t253[r], t237[r])));
																}
																t223 = R(core::array::from_fn(|r| vbslq_u32(t225[0], t237[r], t223[r])));
															}
															t207 = R(core::array::from_fn(|r| vbslq_u32(t209[0], t223[r], t207[r])));
														}
														t193 = R(core::array::from_fn(|r| vbslq_u32(t195[0], t207[r], t193[r])));
													}
													t177 = R(core::array::from_fn(|r| vbslq_u32(t179[0], t193[r], t177[r])));
												}
												t163 = R(core::array::from_fn(|r| vbslq_u32(t165[0], t177[r], t163[r])));
											}
											t147 = R(core::array::from_fn(|r| vbslq_u32(t149[0], t163[r], t147[r])));
										}
										t133 = R(core::array::from_fn(|r| vbslq_u32(t135[0], t147[r], t133[r])));
									}
									t117 = R(core::array::from_fn(|r| vbslq_u32(t119[0], t133[r], t117[r])));
								}
								t103 = R(core::array::from_fn(|r| vbslq_u32(t105[0], t117[r], t103[r])));
							}
							t87 = R(core::array::from_fn(|r| vbslq_u32(t89[0], t103[r], t87[r])));
						}
						t73 = R(core::array::from_fn(|r| vbslq_u32(t75[0], t87[r], t73[r])));
					}
					t57 = R(core::array::from_fn(|r| vbslq_u32(t59[0], t73[r], t57[r])));
				}
				t43 = R(core::array::from_fn(|r| vbslq_u32(t45[0], t57[r], t43[r])));
			}
			t26 = R(core::array::from_fn(|r| vbslq_u32(t28[0], t43[r], t26[r])));
		}
		let t618 = x2 + splat64(16u64);
		let t619: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
		let t620 = ldj_u64(|j| (t619[j] as *const u8) as *const u8);
		let t621: R<1> = R([t620[0]]);
		let t622: R<1> = R([t621[0]]);
		let t623 = t26 + cat_w(t622, Z1);
		let t624 = t623 + splat64(320u64);
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t624[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

