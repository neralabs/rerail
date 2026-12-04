//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `consolidate_segments_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73e1d13887504bd3(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_36);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = x6_36;
	return res;
}

/// `wave_source_count_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73eb3fd03774fbb0(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `probe_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i740320eb72c95b90(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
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
			let t9 = ix_on(t3, t4);
			let t10 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t9, 200);
			let t11 = Z1;
			let t12: R<1> = R([vcneq_u32(t10[0], t11[0])]);
			let t13: R<1> = R([vandq_u32(t8[0], t12[0])]);
			t3 = R([vandq_u32(t3[0], t13[0])]);
			if !any(&t3) { break; }
			let mut t14 = Z1;
			let t15 = ix_on(t3, t4);
			let t16 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t15, 200);
			let t17 = splat(1u32);
			x1 = R([vsubq_u32(t16[0], t17[0])]);
			let t18 = ix_on(t3, t4);
			let t19 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t18, 200);
			x2 = R([vaddq_u32(t19[0], x1[0])]);
			let t20 = ix_on(t3, t4);
			let t21 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 200);
			let t22 = ix_on(t3, t4);
			let t23 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t22, 200);
			let t24 = splat(4u32);
			let t25: R<1> = R([vmulq_u32(t24[0], x1[0])]);
			let t26: R<1> = R([t25[0]]);
			let t27 = t23 + cat_w(t26, Z1);
			let t28 = t21 + t27;
			let t29 = lda_u32(t28, t3);
			let t30 = words1(t4);
			stj_u32(t3, t29, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t30[j] as usize * 200));
			let t31 = ix_on(t3, t4);
			let t32 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t31, 200);
			let t33: R<1> = R([vmulq_u32(t4[0], vdupq_n_u32(200))]);
			let t34: R<1> = R([vmulhiq_u32(t4[0], vdupq_n_u32(200))]);
			let t35 = cat_w(lo(t33), lo(t34));
			let t36 = splat64(x0b as usize as u64) + t35;
			let t37 = cat_w(lo(t36), hi(t36));
			let t38 = if6b13a3521e8319a(l, lid0, t3, t37, x0b.wrapping_add(16u64 as usize), x0i, x2, t32);
			let t39 = splat(0i32 as u32);
			let t40: R<1> = R([vcneq_u32(t38[0], t39[0])]);
			let t41: R<1> = R([vbicq_u32(t3[0], t40[0])]);
			let mut t42: R<1> = t40;
			if any(&t41) {
				let t43: R<1> = R([vmulq_u32(t4[0], vdupq_n_u32(200))]);
				let t44: R<1> = R([vmulhiq_u32(t4[0], vdupq_n_u32(200))]);
				let t45 = cat_w(lo(t43), lo(t44));
				let t46 = splat64(x0b as usize as u64) + t45;
				let t47 = cat_w(lo(t46), hi(t46));
				let t48 = i2b6e94be993eab93(l, lid0, t41, t47, x0b.wrapping_add(16u64 as usize), x0i, x2);
				t42 = R([vbslq_u32(t41[0], t48[0], t42[0])]);
			}
			let t49: R<1> = R([vandq_u32(t3[0], t42[0])]);
			if any(&t49) {
				t14 = R([vorrq_u32(t14[0], t49[0])]);
			}
			let t50: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t14[0])]);
			if any(&t50) {
				let t51 = ix_on(t50, t4);
				let t52 = ld_u64(x0b as *const u8, t51, 200);
				let t53 = ix_on(t50, t4);
				let t54 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t53, 200);
				let t55 = ix_on(t50, t4);
				let t56 = ld_u32(x0b.wrapping_add(144u64 as usize) as *const u8, t55, 200);
				let t57 = i8ebc6f0ae738cbff(l, lid0, t50, t52, t54, t56, x0b.wrapping_add(16u64 as usize), x0i, x2);
				let t58: R<1> = R([vandq_u32(t50[0], t57[0])]);
				if any(&t58) {
					let t59 = ix_on(t58, t4);
					let t60 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t59, 200);
					i7055dc65d8783df3(l, lid0, t58, t60, 1u32);
					res = R([vbslq_u32(t58[0], x2[0], res[0])]);
					live = R([vbicq_u32(live[0], t58[0])]);
				}
				let t61: R<1> = R([vbicq_u32(vandq_u32(t50[0], live[0]), t14[0])]);
				if any(&t61) {
					let t62 = ix_on(t61, t4);
					let t63 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t62, 200);
					i9205b4ae84eeac09(l, lid0, t61, t63, 1u32);
				}
			}
			t3 = R([vandq_u32(t3[0], live[0])]);
		}
		let t64: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t2[0])]);
		if any(&t64) {
			let mut t65 = t64;
			loop {
				let t66 = iota(x0i);
				let t67 = ix_on(t65, t66);
				let t68 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t67, 200);
				let t69 = ix_on(t65, t66);
				let t70 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t69, 200);
				let t71: R<1> = R([vcltq_u32(t68[0], t70[0])]);
				t65 = R([vandq_u32(t65[0], t71[0])]);
				if !any(&t65) { break; }
				let mut t72 = Z1;
				let t73 = ix_on(t65, t66);
				let t74 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t73, 200);
				let t75 = splat(1u32);
				let t76: R<1> = R([vceqq_u32(t74[0], t75[0])]);
				let mut t77 = Z1;
				let t78: R<1> = R([vandq_u32(t65[0], t76[0])]);
				let t79: R<1> = R([vbicq_u32(t65[0], t76[0])]);
				if any(&t78) {
					let t80 = ix_on(t78, t66);
					let t81 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t80, 200);
					let t82 = ix_on(t78, t66);
					let t83 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t82, 200);
					let t84 = ix_on(t78, t66);
					let t85 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t84, 200);
					let t86: R<1>;
					let t87 = bits(&t78);
					if t87.count_ones() <= 2 {
						let t88 = core::mem::transmute::<R<2>, [u32; 16]>(t81);
						let t89 = core::mem::transmute::<R<1>, [u32; 8]>(t83);
						let t90 = core::mem::transmute::<R<1>, [u32; 8]>(t85);
						let mut t91 = [0u32; 8];
						let mut t92 = t87;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = i865fa900732b7e2f(l, lid0, splat(u32::MAX), ((t88[8 + j] as u64) << 32 | t88[j] as u64) as usize as *const u8, 0u32, t89[j], t90[j]);
							t91[j] = t93;
						}
						t86 = core::mem::transmute::<[u32; 8], R<1>>(t91);
					} else {
						t86 = ibaa008ab1e0cd56f(l, lid0, t78, t81, 0u32, t83, t85);
					}
					t77 = R([vbslq_u32(t78[0], t86[0], t77[0])]);
				}
				if any(&t79) {
					let t94 = ix_on(t79, t66);
					let t95 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t94, 200);
					let t96 = splat(4u32);
					let t97: R<1> = R([vceqq_u32(t95[0], t96[0])]);
					let mut t98 = Z1;
					let t99: R<1> = R([vandq_u32(t79[0], t97[0])]);
					let t100: R<1> = R([vbicq_u32(t79[0], t97[0])]);
					if any(&t99) {
						let t101 = ix_on(t99, t66);
						let t102 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t101, 200);
						let t103: R<1>;
						let t104 = bits(&t99);
						if t104.count_ones() <= 2 {
							let t105 = core::mem::transmute::<R<1>, [u32; 8]>(t102);
							let mut t106 = [0u32; 8];
							let mut t107 = t104;
							while t107 != 0 {
								let j = t107.trailing_zeros() as usize;
								t107 &= t107 - 1;
								let t108 = i46bbd718f10b34e1(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t105[j]);
								t106[j] = t108;
							}
							t103 = core::mem::transmute::<[u32; 8], R<1>>(t106);
						} else {
							let t109: R<1> = R([vmulq_u32(t66[0], vdupq_n_u32(200))]);
							let t110: R<1> = R([vmulhiq_u32(t66[0], vdupq_n_u32(200))]);
							let t111 = cat_w(lo(t109), lo(t110));
							let t112 = splat64(x0b as usize as u64) + t111;
							let t113 = cat_w(lo(t112), hi(t112));
							t103 = i6f93f05bd9060bb2(l, lid0, t99, t113, t102);
						}
						t98 = R([vbslq_u32(t99[0], t103[0], t98[0])]);
					}
					if any(&t100) {
						let t114 = ix_on(t100, t66);
						let t115 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t114, 200);
						let t116 = splat(5u32);
						let t117: R<1> = R([vceqq_u32(t115[0], t116[0])]);
						let mut t118 = Z1;
						let t119: R<1> = R([vandq_u32(t100[0], t117[0])]);
						let t120: R<1> = R([vbicq_u32(t100[0], t117[0])]);
						if any(&t119) {
							let t121 = ix_on(t119, t66);
							let t122 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t121, 200);
							let t123 = ix_on(t119, t66);
							let t124 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(32u64 as usize) as *const u8, t123, 200);
							let t125 = ix_on(t119, t66);
							let t126 = ld_u32(x0b.wrapping_add(172u64 as usize) as *const u8, t125, 200);
							let t127: R<1> = R([t126[0]]);
							let t128 = t124 + cat_w(t127, Z1);
							let t129 = ix_on(t119, t66);
							let t130 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t129, 200);
							let t131: R<2>;
							let t132 = bits(&t119);
							if t132.count_ones() <= 2 {
								let t133 = core::mem::transmute::<R<2>, [u32; 16]>(t128);
								let t134 = core::mem::transmute::<R<1>, [u32; 8]>(t130);
								let mut t135 = [0u32; 16];
								let mut t136 = t132;
								while t136 != 0 {
									let j = t136.trailing_zeros() as usize;
									t136 &= t136 - 1;
									let t137 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t133[8 + j] as u64) << 32 | t133[j] as u64) as u64 as usize as *const u8, t134[j]);
									let t138: u64 = t137 as u64;
									t135[j] = t138 as u32;
									t135[8 + j] = (t138 >> 32) as u32;
								}
								t131 = core::mem::transmute::<[u32; 16], R<2>>(t135);
							} else {
								t131 = i2cab3e7538638aa3(l, lid0, t119, t128, t130);
							}
							let t139: R<1> = R([t131[0]]);
							let t140: R<1> = R([vaddq_u32(t122[0], t139[0])]);
							t118 = R([vbslq_u32(t119[0], t140[0], t118[0])]);
						}
						if any(&t120) {
							let t141 = ix_on(t120, t66);
							let t142 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t141, 200);
							t118 = R([vbslq_u32(t120[0], t142[0], t118[0])]);
						}
						t98 = R([vbslq_u32(t100[0], t118[0], t98[0])]);
					}
					t77 = R([vbslq_u32(t79[0], t98[0], t77[0])]);
				}
				x3 = t77;
				let t143 = ix_on(t65, t66);
				let t144 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t143, 200);
				let t145 = t144;
				let t146: R<1> = R([vaddq_u32(t144[0], t75[0])]);
				let t147 = words1(t66);
				stj_u32(t65, t146, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t147[j] as usize * 200));
				let t148 = ix_on(t65, t66);
				let t149 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t148, 200);
				let t150: R<1> = R([vcltq_u32(x3[0], t149[0])]);
				let t151 = ix_on(t65, t66);
				let t152 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(48u64 as usize) as *const u8, t151, 200);
				let t153: R<1> = R([vcgeq_u32(x3[0], t152[0])]);
				let t154: R<1> = R([vorrq_u32(t150[0], t153[0])]);
				let t155: R<1> = R([vandq_u32(t65[0], t154[0])]);
				if any(&t155) {
					t72 = R([vorrq_u32(t72[0], t155[0])]);
				}
				let t156: R<1> = R([vbicq_u32(vandq_u32(t65[0], live[0]), t72[0])]);
				if any(&t156) {
					let t157 = ix_on(t156, t66);
					let t158 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t157, 200);
					let t159 = Z1;
					let t160: R<1> = R([vceqq_u32(t158[0], t159[0])]);
					let t161: R<1> = R([vandq_u32(t156[0], t160[0])]);
					let mut t162: R<1> = t160;
					if any(&t161) {
						let t163 = ix_on(t161, t66);
						let t164 = ld_u32(x0b.wrapping_add(168u64 as usize) as *const u8, t163, 200);
						let t165: R<1> = R([vmulq_u32(t66[0], vdupq_n_u32(200))]);
						let t166: R<1> = R([vmulhiq_u32(t66[0], vdupq_n_u32(200))]);
						let t167 = cat_w(lo(t165), lo(t166));
						let t168 = splat64(x0b as usize as u64) + t167;
						let t169 = cat_w(lo(t168), hi(t168));
						let t170 = if6b13a3521e8319a(l, lid0, t161, t169, x0b.wrapping_add(16u64 as usize), x0i, x3, t164);
						let t171 = splat(0i32 as u32);
						let t172: R<1> = R([vcneq_u32(t170[0], t171[0])]);
						t162 = R([vbslq_u32(t161[0], t172[0], t162[0])]);
					}
					let t173: R<1> = R([vandq_u32(t156[0], t162[0])]);
					if any(&t173) {
						let t174 = ix_on(t173, t66);
						let t175 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t174, 200);
						let t176 = words1(t66);
						stj_u32(t173, t175, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t176[j] as usize * 200));
						t72 = R([vorrq_u32(t72[0], t173[0])]);
					}
					let t177: R<1> = R([vbicq_u32(vandq_u32(t156[0], live[0]), t72[0])]);
					if any(&t177) {
						let t178 = ix_on(t177, t66);
						let t179 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t178, 200);
						let t180: R<1> = R([vmulq_u32(t66[0], vdupq_n_u32(200))]);
						let t181: R<1> = R([vmulhiq_u32(t66[0], vdupq_n_u32(200))]);
						let t182 = cat_w(lo(t180), lo(t181));
						let t183 = splat64(x0b as usize as u64) + t182;
						let t184 = cat_w(lo(t183), hi(t183));
						let t185 = if6b13a3521e8319a(l, lid0, t177, t184, x0b.wrapping_add(16u64 as usize), x0i, x3, t179);
						let t186 = splat(0i32 as u32);
						let t187: R<1> = R([vcneq_u32(t185[0], t186[0])]);
						let t188: R<1> = R([vbicq_u32(t177[0], t187[0])]);
						let mut t189: R<1> = t187;
						if any(&t188) {
							let t190: R<1> = R([vmulq_u32(t66[0], vdupq_n_u32(200))]);
							let t191: R<1> = R([vmulhiq_u32(t66[0], vdupq_n_u32(200))]);
							let t192 = cat_w(lo(t190), lo(t191));
							let t193 = splat64(x0b as usize as u64) + t192;
							let t194 = cat_w(lo(t193), hi(t193));
							let t195 = i2b6e94be993eab93(l, lid0, t188, t194, x0b.wrapping_add(16u64 as usize), x0i, x3);
							t189 = R([vbslq_u32(t188[0], t195[0], t189[0])]);
						}
						let t196: R<1> = R([vandq_u32(t177[0], t189[0])]);
						if any(&t196) {
							let t197 = ix_on(t196, t66);
							let t198 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t197, 200);
							i7055dc65d8783df3(l, lid0, t196, t198, 1u32);
							t72 = R([vorrq_u32(t72[0], t196[0])]);
						}
						let t199: R<1> = R([vbicq_u32(vandq_u32(t177[0], live[0]), t72[0])]);
						if any(&t199) {
							let t200 = ix_on(t199, t66);
							let t201 = ld_u64(x0b as *const u8, t200, 200);
							let t202 = ix_on(t199, t66);
							let t203 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t202, 200);
							let t204 = ix_on(t199, t66);
							let t205 = ld_u32(x0b.wrapping_add(144u64 as usize) as *const u8, t204, 200);
							let t206 = i8ebc6f0ae738cbff(l, lid0, t199, t201, t203, t205, x0b.wrapping_add(16u64 as usize), x0i, x3);
							let t207: R<1> = R([vandq_u32(t199[0], t206[0])]);
							if any(&t207) {
								let t208 = ix_on(t207, t66);
								let t209 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t208, 200);
								i7055dc65d8783df3(l, lid0, t207, t209, 1u32);
								res = R([vbslq_u32(t207[0], x3[0], res[0])]);
								live = R([vbicq_u32(live[0], t207[0])]);
							}
							let t210: R<1> = R([vbicq_u32(vandq_u32(t199[0], live[0]), t72[0])]);
							if any(&t210) {
								let t211 = ix_on(t210, t66);
								let t212 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t211, 200);
								i9205b4ae84eeac09(l, lid0, t210, t212, 1u32);
							}
						}
					}
				}
				t65 = R([vandq_u32(t65[0], live[0])]);
			}
			let t213: R<1> = R([vbicq_u32(vandq_u32(t64[0], live[0]), t2[0])]);
			if any(&t213) {
				let t214 = iota(x0i);
				let t215 = ix_on(t213, t214);
				let t216 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t215, 200);
				let t217 = splat(4294967295u32);
				let t218: R<1> = R([vceqq_u32(t216[0], t217[0])]);
				let t219: R<1> = R([vandq_u32(t213[0], t218[0])]);
				{
					res = R([vbslq_u32(t219[0], t217[0], res[0])]);
					live = R([vbicq_u32(live[0], t219[0])]);
				}
				let t220: R<1> = R([vbicq_u32(vandq_u32(t213[0], live[0]), t2[0])]);
				if any(&t220) {
					let t221 = ix_on(t220, t214);
					let t222 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t221, 200);
					i9962053482d12646(l, lid0, t220, x0b, x0i, t222);
				}
			}
		}
		let t223: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	res
}

/// `reach`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74908a7f52f26a19(l: &Launch, lid0: u32, k: R<1>, arg5: *const u8, x1: u32, x2: R<2>) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = ge64(splat64((arg5.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64), x2);
	let t1: R<1> = R([vandq_u32(t0[0], live[0])]);
	if any(&t1) {
		res = 1i32 != 0;
		return res;
	}
	let t2 = lt64(splat64(4294967295u64), x2);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		let t6 = splat(4294967295u32);
		t3 = R([vbslq_u32(t4[0], t6[0], t3[0])]);
	}
	{
		let t7: R<1> = R([x2[0]]);
		t3 = R([vbslq_u32(t5[0], t7[0], t3[0])]);
	}
	let t8 = i00ebfe2efd1583b5(l, lid0, live, arg5.wrapping_add((30u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize), t3);
	(arg5.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	res = 0i32 != 0;
	return res;
}

/// `consolidate_header_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75118ede846f80fb(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ib561f31ac89c0197(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib561f31ac89c0197(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ch_derived`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i754acf1eb9c44677(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	x2 = 0u32;
	x3 = iccbc2e91b7e306fc(l, lid0, live, a1, a0);
	let mut t0 = live;
	loop {
		let t1 = splat(if x2 < x3 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2 = if325f35c9109947f(l, lid0, t0, a1, a0, x2);
		let t3: R<1> = R([vandq_u32(t0[0], t2[0])]);
		let mut t4: R<1> = t2;
		if any(&t3) {
			let t5 = i1308b33c4f685ea6(l, lid0, t3, a1, a0, x2, 2u32);
			let t6 = eq64(t5, x1);
			t4 = R([vbslq_u32(t3[0], t6[0], t4[0])]);
		}
		let t7: R<1> = R([vandq_u32(t0[0], t4[0])]);
		{
			let t8 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t7[0], t8[0], res[0])]);
			live = R([vbicq_u32(live[0], t7[0])]);
		}
		let t9: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t10 = x2;
		x2 = x2.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rl_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7565f67111ae4a23(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(320u64);
	res = lda_u32(t0, live);
	return res;
}

/// `member_kills`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i758579ce2a110a23(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<1>) -> R<1> {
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
		let t7 = i94c9c8dbe2b963e8(l, lid0, t5, x0b, x0i, x1b, x1i, x3);
		let t8 = splat(0i32 as u32);
		let t9: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t7[0]), vreinterpretq_s32_u32(t8[0]))]);
		let t10: R<1> = R([vshrq_n_u32::<31>(t9[0])]);
		t4 = R([vbslq_u32(t5[0], t10[0], t4[0])]);
	}
	if any(&t6) {
		let t11 = i295c6991b10672d2(l, lid0, t6, x0b, x0i, x2, x3);
		let t12: R<1> = R([vshrq_n_u32::<31>(t11[0])]);
		t4 = R([vbslq_u32(t6[0], t12[0], t4[0])]);
	}
	res = R([vtstq_u32(t4[0], t4[0])]);
	return res;
}

/// `chunk_rows`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75b98f2d17020c08(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<1> = R([vshlq_u32(x0[0], vdupq_n_s32(-2))]);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2 = splat(2u32);
	let t3: R<1> = R([vsubq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([t3[0]]);
	res = shlv64(splat64(1u64), t4);
	return res;
}

/// `consolidate_encruns_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75bfec6e262eb2f3(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i2e8a740feb0b898f(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = ia88c326129157283(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ib593f34075ff0641(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ibc991c97bc83e3d8(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		iece9fc655fd34998(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `probe_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7600f92382e8910c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> R<1> {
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
			let mut t4: bool = (x0.wrapping_add(152usize) as *const u32).read_unaligned() == 3u32;
			if t4 {
				t4 = (x0.wrapping_add(160usize) as *const u32).read_unaligned() != 0u32;
			}
			let t5 = splat(if t4 { u32::MAX } else { 0 });
			t3 = R([vandq_u32(t3[0], t5[0])]);
			if !any(&t3) { break; }
			let mut t6 = Z1;
			x1 = splat((x0.wrapping_add(160usize) as *const u32).read_unaligned().wrapping_sub(1u32));
			let t7 = splat((x0.wrapping_add(16usize).wrapping_add(44usize) as *const u32).read_unaligned());
			x2 = R([vaddq_u32(t7[0], x1[0])]);
			let t8 = splat(4u32);
			let t9: R<1> = R([vmulq_u32(t8[0], x1[0])]);
			let t10 = ix_on(t3, t9);
			let t11 = ld_u32((x0.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(176usize) as *const u64).read_unaligned() as usize as *const u8) as usize) as *const u8, t10, 1);
			let t12 = bits(&t3);
			if t12 != 0 {
			    let j = 31 - t12.leading_zeros() as usize;
			    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t11)[j]);
			}
			let t13 = splat64(x0 as usize as u64);
			let t14 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
			let t15 = idfc4a587615c9eb8(l, lid0, t3, t13, x0.wrapping_add(16usize), x2, t14);
			let t16 = splat(0i32 as u32);
			let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
			let t18: R<1> = R([vbicq_u32(t3[0], t17[0])]);
			let mut t19: R<1> = t17;
			if any(&t18) {
				let t20 = splat64(x0 as usize as u64);
				let t21 = ifffe04c621789f51(l, lid0, t18, t20, x0.wrapping_add(16usize), x2);
				t19 = R([vbslq_u32(t18[0], t21[0], t19[0])]);
			}
			let t22: R<1> = R([vandq_u32(t3[0], t19[0])]);
			if any(&t22) {
				t6 = R([vorrq_u32(t6[0], t22[0])]);
			}
			let t23: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t6[0])]);
			if any(&t23) {
				let t24 = splat64((x0 as *const *const u8).read_unaligned() as usize as u64);
				let t25 = splat((x0.wrapping_add(140usize) as *const u32).read_unaligned());
				let t26 = splat((x0.wrapping_add(144usize) as *const u32).read_unaligned());
				let t27 = i38c2d08b0ae806f5(l, lid0, t23, t24, t25, t26, x0.wrapping_add(16usize), x2);
				let t28: R<1> = R([vandq_u32(t23[0], t27[0])]);
				if any(&t28) {
					let t29: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
					id89a55d56a59255f(l, lid0, t28, t29, 1u32);
					res = R([vbslq_u32(t28[0], x2[0], res[0])]);
					live = R([vbicq_u32(live[0], t28[0])]);
				}
				let t30: R<1> = R([vbicq_u32(vandq_u32(t23[0], live[0]), t6[0])]);
				if any(&t30) {
					let t31: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
					i79a4f6a8f7e73c5f(l, lid0, t30, t31, 1u32);
				}
			}
			t3 = R([vandq_u32(t3[0], live[0])]);
		}
		let t32: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t2[0])]);
		if any(&t32) {
			let mut t33 = t32;
			loop {
				let t34 = splat(if (x0.wrapping_add(160usize) as *const u32).read_unaligned() < (x0.wrapping_add(164usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
				t33 = R([vandq_u32(t33[0], t34[0])]);
				if !any(&t33) { break; }
				let mut t35 = Z1;
				let t36: R<1>;
				if (((x0.wrapping_add(152usize) as *const u32).read_unaligned()) == (1u32)) {
					let t37: R<1>;
					let t38 = bits(&t33);
					if t38.count_ones() <= 2 {
						let mut t39 = [0u32; 8];
						let mut t40 = t38;
						while t40 != 0 {
							let j = t40.trailing_zeros() as usize;
							t40 &= t40 - 1;
							let t41 = i865fa900732b7e2f(l, lid0, splat(u32::MAX), (x0.wrapping_add(16usize) as *const *const u8).read_unaligned(), 0u32, (x0.wrapping_add(156usize) as *const u32).read_unaligned(), (x0.wrapping_add(160usize) as *const u32).read_unaligned());
							t39[j] = t41;
						}
						t37 = core::mem::transmute::<[u32; 8], R<1>>(t39);
					} else {
						let t42 = i865fa900732b7e2f(l, lid0, t33, (x0.wrapping_add(16usize) as *const *const u8).read_unaligned(), 0u32, (x0.wrapping_add(156usize) as *const u32).read_unaligned(), (x0.wrapping_add(160usize) as *const u32).read_unaligned());
						t37 = splat(t42);
					}
					t36 = t37;
				} else {
					let t43: R<1>;
					if (((x0.wrapping_add(152usize) as *const u32).read_unaligned()) == (4u32)) {
						let t44: R<1>;
						let t45 = bits(&t33);
						if t45.count_ones() <= 2 {
							let mut t46 = [0u32; 8];
							let mut t47 = t45;
							while t47 != 0 {
								let j = t47.trailing_zeros() as usize;
								t47 &= t47 - 1;
								let t48 = i46bbd718f10b34e1(l, lid0, splat(u32::MAX), x0, (x0.wrapping_add(160usize) as *const u32).read_unaligned());
								t46[j] = t48;
							}
							t44 = core::mem::transmute::<[u32; 8], R<1>>(t46);
						} else {
							let t49 = i46bbd718f10b34e1(l, lid0, t33, x0, (x0.wrapping_add(160usize) as *const u32).read_unaligned());
							t44 = splat(t49);
						}
						t43 = t44;
					} else {
						let t50: R<1>;
						if (((x0.wrapping_add(152usize) as *const u32).read_unaligned()) == (5u32)) {
							let t51: R<2>;
							let t52 = bits(&t33);
							if t52.count_ones() <= 2 {
								let mut t53 = [0u32; 16];
								let mut t54 = t52;
								while t54 != 0 {
									let j = t54.trailing_zeros() as usize;
									t54 &= t54 - 1;
									let t55: *const u8 = (x0.wrapping_add(16usize).wrapping_add(32usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(172usize) as *const u32).read_unaligned() as u64) as usize);
									let t56 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), t55, (x0.wrapping_add(160usize) as *const u32).read_unaligned());
									let t57: u64 = t56 as u64;
									t53[j] = t57 as u32;
									t53[8 + j] = (t57 >> 32) as u32;
								}
								t51 = core::mem::transmute::<[u32; 16], R<2>>(t53);
							} else {
								let t58: *const u8 = (x0.wrapping_add(16usize).wrapping_add(32usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(172usize) as *const u32).read_unaligned() as u64) as usize);
								let t59 = i69b7e33750a67faf(l, lid0, t33, t58, (x0.wrapping_add(160usize) as *const u32).read_unaligned());
								t51 = splat64(t59 as u64);
							}
							let t60: R<1> = R([t51[0]]);
							let t61 = splat((x0.wrapping_add(16usize).wrapping_add(44usize) as *const u32).read_unaligned());
							t50 = R([vaddq_u32(t61[0], t60[0])]);
						} else {
							t50 = splat((x0.wrapping_add(160usize) as *const u32).read_unaligned());
						}
						t43 = t50;
					}
					t36 = t43;
				}
				x3 = t36;
				let t62 = (x0.wrapping_add(160usize) as *const u32).read_unaligned();
				if any(&t33) { (x0.wrapping_add(160usize) as *mut u32).write_unaligned((x0.wrapping_add(160usize) as *const u32).read_unaligned().wrapping_add(1u32)); }
				let t63 = splat((x0.wrapping_add(16usize).wrapping_add(44usize) as *const u32).read_unaligned());
				let t64: R<1> = R([vcltq_u32(x3[0], t63[0])]);
				let t65 = splat((x0.wrapping_add(16usize).wrapping_add(48usize) as *const u32).read_unaligned());
				let t66: R<1> = R([vcgeq_u32(x3[0], t65[0])]);
				let t67: R<1> = R([vorrq_u32(t64[0], t66[0])]);
				let t68: R<1> = R([vandq_u32(t33[0], t67[0])]);
				if any(&t68) {
					t35 = R([vorrq_u32(t35[0], t68[0])]);
				}
				let t69: R<1> = R([vbicq_u32(vandq_u32(t33[0], live[0]), t35[0])]);
				if any(&t69) {
					let mut t70 = splat(if (x0.wrapping_add(152usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if ((((x0.wrapping_add(152usize) as *const u32).read_unaligned()) == (0u32))) {
						let t71 = splat64(x0 as usize as u64);
						let t72 = splat((x0.wrapping_add(168usize) as *const u32).read_unaligned());
						let t73 = idfc4a587615c9eb8(l, lid0, t69, t71, x0.wrapping_add(16usize), x3, t72);
						let t74 = splat(0i32 as u32);
						t70 = R([vcneq_u32(t73[0], t74[0])]);
					}
					let t75: R<1> = R([vandq_u32(t69[0], t70[0])]);
					if any(&t75) {
						if any(&t75) { (x0.wrapping_add(160usize) as *mut u32).write_unaligned((x0.wrapping_add(164usize) as *const u32).read_unaligned()); }
						t35 = R([vorrq_u32(t35[0], t75[0])]);
					}
					let t76: R<1> = R([vbicq_u32(vandq_u32(t69[0], live[0]), t35[0])]);
					if any(&t76) {
						let t77 = splat64(x0 as usize as u64);
						let t78 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
						let t79 = idfc4a587615c9eb8(l, lid0, t76, t77, x0.wrapping_add(16usize), x3, t78);
						let t80 = splat(0i32 as u32);
						let t81: R<1> = R([vcneq_u32(t79[0], t80[0])]);
						let t82: R<1> = R([vbicq_u32(t76[0], t81[0])]);
						let mut t83: R<1> = t81;
						if any(&t82) {
							let t84 = splat64(x0 as usize as u64);
							let t85 = ifffe04c621789f51(l, lid0, t82, t84, x0.wrapping_add(16usize), x3);
							t83 = R([vbslq_u32(t82[0], t85[0], t83[0])]);
						}
						let t86: R<1> = R([vandq_u32(t76[0], t83[0])]);
						if any(&t86) {
							let t87: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
							id89a55d56a59255f(l, lid0, t86, t87, 1u32);
							t35 = R([vorrq_u32(t35[0], t86[0])]);
						}
						let t88: R<1> = R([vbicq_u32(vandq_u32(t76[0], live[0]), t35[0])]);
						if any(&t88) {
							let t89 = splat64((x0 as *const *const u8).read_unaligned() as usize as u64);
							let t90 = splat((x0.wrapping_add(140usize) as *const u32).read_unaligned());
							let t91 = splat((x0.wrapping_add(144usize) as *const u32).read_unaligned());
							let t92 = i38c2d08b0ae806f5(l, lid0, t88, t89, t90, t91, x0.wrapping_add(16usize), x3);
							let t93: R<1> = R([vandq_u32(t88[0], t92[0])]);
							if any(&t93) {
								let t94: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
								id89a55d56a59255f(l, lid0, t93, t94, 1u32);
								res = R([vbslq_u32(t93[0], x3[0], res[0])]);
								live = R([vbicq_u32(live[0], t93[0])]);
							}
							let t95: R<1> = R([vbicq_u32(vandq_u32(t88[0], live[0]), t35[0])]);
							if any(&t95) {
								let t96: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
								i79a4f6a8f7e73c5f(l, lid0, t95, t96, 1u32);
							}
						}
					}
				}
				t33 = R([vandq_u32(t33[0], live[0])]);
			}
			let t97: R<1> = R([vbicq_u32(vandq_u32(t32[0], live[0]), t2[0])]);
			if any(&t97) {
				if (((x0.wrapping_add(148usize) as *const u32).read_unaligned()) == (4294967295u32)) {
					let t98 = splat(4294967295u32);
					res = R([vbslq_u32(t97[0], t98[0], res[0])]);
					live = R([vbicq_u32(live[0], t97[0])]);
				}
				let t99: R<1> = R([vbicq_u32(vandq_u32(t97[0], live[0]), t2[0])]);
				if any(&t99) {
					i8ca92eecdd98b43a(l, lid0, t99, x0, (x0.wrapping_add(148usize) as *const u32).read_unaligned());
				}
			}
		}
		let t100: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	res
}

/// `house_word`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i762bee3b00dd7ed0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if (40u32) == 8u32 && ((x1.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add((8u32).wrapping_mul(x2))) as u64) + 7 * ((40u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x0 as *const u8).add((x1.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(8u32.wrapping_mul(x2)) as usize) * 1);
		let t2 = vld2q_u32((t1 as *const u32).add(0));
		t0 = R([t2.0, t2.1]);
	} else {
		let mut t3 = Z2;
		if ((x1.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add((8u32).wrapping_mul(x2))) as u64) + 7 * ((40u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t4 = (x0 as *const u8).add((x1.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(8u32.wrapping_mul(x2)) as usize) * 1);
			let t5 = (40u32 as usize) * 1;
			t3 = ldj_u64(|j| t4.add(j * t5) as *const u8);
		} else {
			let t6: R<1> = R([vmlaq_u32(vdupq_n_u32(x1.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(8u32.wrapping_mul(x2))), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(40u32))]);
			let t7 = ix_on(live, t6);
			t3 = ld_u64(x0 as *const u8, t7, 1);
		}
		t0 = t3;
	}
	res = t0;
	return res;
}

/// `st_col`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76407ef7fb0397e1(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(8u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4: R<1> = R([vmulq_u32(t0[0], t3[0])]);
	res = R([vaddq_u32(x0[0], t4[0])]);
	return res;
}

/// `ch_pattern_insert`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i764692aa7deb6730(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) -> bool {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = ie46e91091797adb7(l, lid0, live, x3, x4);
	x5 = t0 & x2.wrapping_sub(1u32);
	't1: loop {
		if !true { break; }
		x6 = x1.wrapping_add(8u32.wrapping_mul(x5));
		x7 = (x0.wrapping_add((x6 as u64) as usize) as *const u32).read_unaligned();
		x8 = (x0.wrapping_add((x6.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
		if ((x7) == (0u32)) {
			(x0.wrapping_add((x6 as u64) as usize) as *mut u32).write_unaligned(x3);
			(x0.wrapping_add((x6.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(x4);
			res = 1i32 != 0;
			return res;
		}
		let mut t2: bool = x7 == x3;
		if t2 {
			t2 = x8 == x4;
		}
		if t2 {
			res = 0i32 != 0;
			return res;
		}
		x5 = x5.wrapping_add(1u32) & x2.wrapping_sub(1u32);
	}
	res
}

/// `delta_key_next_at`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76770aa9d4fe605b(l: &Launch, lid0: u32, k: R<1>, x0: u64, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = i6d83eb77cf3ec40b(l, lid0, live, x0.wrapping_add(4u64.wrapping_mul((x1 as u64).wrapping_add(1u64))));
	return res;
}

/// `probe_open`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i768103076ddd5971(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) {
	let mut x2: u32 = 0;
	let mut x6: u32 = 0;
	let mut x9: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x4, mut x5, mut x10, mut x12, mut x13, mut x14, mut x19, mut x20, mut x21, mut x8_0, mut x8_4] = [Z1; 11];
	let [mut x3, mut x7, mut x11, mut x16, mut x18] = [Z2; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 200);
	let t3 = i8606449c724b172b(l, lid0, live, t2, x1);
	let t4 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t4[j] != 0 { core::ptr::copy(((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), (x0b.wrapping_add(16u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 80); } }
	let t5 = words1(t0);
	stj_u32(live, x1, |j| (x0b.wrapping_add(144u64 as usize) as *mut u8).add(t5[j] as usize * 200));
	let t6 = iota(0u32);
	let t7 = ix_on(live, t6);
	let t8 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t7, 80);
	let t9 = words1(t0);
	stj_u32(live, t8, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t9[j] as usize * 200));
	let t10 = ix_on(live, t6);
	let t11 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t10, 80);
	let t12 = words1(t0);
	stj_u32(live, t11, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t12[j] as usize * 200));
	let t13 = ix_on(live, t6);
	let t14 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t13, 80);
	let t15 = words1(t0);
	stj_u32(live, t14, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t15[j] as usize * 200));
	let t16 = splat(2u32);
	let t17 = words1(t0);
	stj_u32(live, t16, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t17[j] as usize * 200));
	let t18 = ix_on(live, t6);
	let t19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t18, 80);
	let t20 = ix_on(live, t6);
	let t21 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t20, 80);
	let t22: R<1> = R([vceqq_u32(t19[0], t21[0])]);
	let t23 = ix_on(live, t0);
	let t24 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t23, 200);
	let t25 = Z1;
	let t26: R<1> = R([vceqq_u32(t24[0], t25[0])]);
	let t27 = ix_on(live, t0);
	let t28 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t27, 200);
	let t29 = splat(4294967295u32);
	let t30: R<1> = R([vceqq_u32(t28[0], t29[0])]);
	let t31: R<1> = R([vandq_u32(t26[0], t30[0])]);
	let t32: R<1> = R([vorrq_u32(t22[0], t31[0])]);
	let t33: R<1> = R([vandq_u32(live[0], t32[0])]);
	{
		live = R([vbicq_u32(live[0], t33[0])]);
	}
	if any(&live) {
		let t34 = ix_on(live, t6);
		let t35 = ld_u8((t3.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t34, 80);
		let t36: R<1> = R([vtstq_u32(t35[0], t35[0])]);
		let t37: R<1> = R([vandq_u32(live[0], t36[0])]);
		if any(&t37) {
			let t38 = ix_on(t37, t0);
			let t39 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t38, 200);
			let t40: R<1> = R([vceqq_u32(t39[0], t25[0])]);
			let t41: R<1> = R([vandq_u32(t37[0], t40[0])]);
			{
				live = R([vbicq_u32(live[0], t41[0])]);
			}
			let t42: R<1> = R([vandq_u32(t37[0], live[0])]);
			if any(&t42) {
				let t43: R<1>;
				let t44 = bits(&t42);
				if t44.count_ones() <= 2 {
					let mut t45 = [0u32; 8];
					let mut t46 = t44;
					while t46 != 0 {
						let j = t46.trailing_zeros() as usize;
						t46 &= t46 - 1;
						let t47 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
						t45[j] = t47;
					}
					t43 = core::mem::transmute::<[u32; 8], R<1>>(t45);
				} else {
					let t48: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
					let t49: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
					let t50 = cat_w(lo(t48), lo(t49));
					let t51 = splat64(x0b as usize as u64) + t50;
					let t52 = cat_w(lo(t51), hi(t51));
					t43 = i046cb95311d890c8(l, lid0, t42, t52, t25);
				}
				let t53 = splat(16u32);
				let t54: R<1> = R([vcltq_u32(t43[0], t53[0])]);
				let mut t55 = Z2;
				let t56: R<1> = R([vandq_u32(t42[0], t54[0])]);
				let t57: R<1> = R([vbicq_u32(t42[0], t54[0])]);
				if any(&t56) {
					let t58 = ix_on(t56, t6);
					let t59 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t58, 80);
					let t60: R<1>;
					let t61 = bits(&t56);
					if t61.count_ones() <= 2 {
						let mut t62 = [0u32; 8];
						let mut t63 = t61;
						while t63 != 0 {
							let j = t63.trailing_zeros() as usize;
							t63 &= t63 - 1;
							let t64 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							t62[j] = t64;
						}
						t60 = core::mem::transmute::<[u32; 8], R<1>>(t62);
					} else {
						let t65: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
						let t66: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
						let t67 = cat_w(lo(t65), lo(t66));
						let t68 = splat64(x0b as usize as u64) + t67;
						let t69 = cat_w(lo(t68), hi(t68));
						t60 = i046cb95311d890c8(l, lid0, t56, t69, t25);
					}
					let t70 = splat(8u32);
					let t71: R<1> = R([vmulq_u32(t70[0], t60[0])]);
					let t72 = splat(648u32);
					let t73: R<1> = R([vaddq_u32(t72[0], t71[0])]);
					let t74: R<1> = R([t73[0]]);
					let t75 = t59 + cat_w(t74, Z1);
					let t76 = lda_u64(t75, t56);
					t55 = R(core::array::from_fn(|r| vbslq_u32(t56[0], t76[r], t55[r])));
				}
				{
					let t77 = splat64(0u64);
					t55 = R(core::array::from_fn(|r| vbslq_u32(t57[0], t77[r], t55[r])));
				}
				x3 = t55;
				let t78 = eq64(x3, splat64(0u64));
				let t79: R<1> = R([vandq_u32(t42[0], t78[0])]);
				{
					live = R([vbicq_u32(live[0], t79[0])]);
				}
				let t80: R<1> = R([vandq_u32(t42[0], live[0])]);
				if any(&t80) {
					let t81 = ix_on(t80, t6);
					let t82 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t81, 80);
					let t83 = t82 + splat64(632u64);
					x4 = lda_u32(t83, t80);
					let t84 = splat(3u32);
					let t85 = words1(t0);
					stj_u32(t80, t84, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t85[j] as usize * 200));
					let t86: R<2>;
					let t87 = bits(&t80);
					if t87.count_ones() <= 2 {
						let t88 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
						let t89 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
						let mut t90 = [0u32; 16];
						let mut t91 = t87;
						while t91 != 0 {
							let j = t91.trailing_zeros() as usize;
							t91 &= t91 - 1;
							let t92 = i76770aa9d4fe605b(l, lid0, splat(u32::MAX), (t88[8 + j] as u64) << 32 | t88[j] as u64, t89[j]);
							let t93: u64 = t92;
							t90[j] = t93 as u32;
							t90[8 + j] = (t93 >> 32) as u32;
						}
						t86 = core::mem::transmute::<[u32; 16], R<2>>(t90);
					} else {
						t86 = i37f75ddbc29308b4(l, lid0, t80, x3, x4);
					}
					let t94 = words1(t0);
					stj_u64(t80, t86, |j| (x0b.wrapping_add(176u64 as usize) as *mut u8).add(t94[j] as usize * 200));
					let t95 = ix_on(t80, t6);
					let t96 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t95, 80);
					let t97: R<2>;
					let t98 = bits(&t80);
					if t98.count_ones() <= 2 {
						let mut t99 = [0u32; 16];
						let mut t100 = t98;
						while t100 != 0 {
							let j = t100.trailing_zeros() as usize;
							t100 &= t100 - 1;
							let t101 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							let t102: u64 = t101 as u64;
							t99[j] = t102 as u32;
							t99[8 + j] = (t102 >> 32) as u32;
						}
						t97 = core::mem::transmute::<[u32; 16], R<2>>(t99);
					} else {
						let t103: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
						let t104: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
						let t105 = cat_w(lo(t103), lo(t104));
						let t106 = splat64(x0b as usize as u64) + t105;
						let t107 = cat_w(lo(t106), hi(t106));
						t97 = ib450a0b110bca58b(l, lid0, t80, t107, 0u32);
					}
					let t108: R<1>;
					let t109 = bits(&t80);
					if t109.count_ones() <= 2 {
						let t110 = core::mem::transmute::<R<2>, [u32; 16]>(t97);
						let t111 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
						let mut t112 = [0u32; 8];
						let mut t113 = t109;
						while t113 != 0 {
							let j = t113.trailing_zeros() as usize;
							t113 &= t113 - 1;
							let t114 = i87318ad3e22927be(l, lid0, splat(u32::MAX), ((t110[8 + j] as u64) << 32 | t110[j] as u64) as i64, t111[j]);
							t112[j] = t114;
						}
						t108 = core::mem::transmute::<[u32; 8], R<1>>(t112);
					} else {
						t108 = i3e5aa0d5c66006d2(l, lid0, t80, t97, x4);
					}
					let t115 = splat(4u32);
					let t116: R<1> = R([vmulq_u32(t115[0], t108[0])]);
					let t117: R<1> = R([t116[0]]);
					let t118 = x3 + cat_w(t117, Z1);
					let t119 = t96 + t118;
					let t120 = lda_u32(t119, t80);
					let t121 = words1(t0);
					stj_u32(t80, t120, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t121[j] as usize * 200));
					let t122 = words1(t0);
					stj_u32(t80, t25, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t122[j] as usize * 200));
					live = R([vbicq_u32(live[0], t80[0])]);
				}
			}
		}
		if any(&live) {
			let t123 = ix_on(live, t0);
			let t124 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t123, 200);
			let t125: R<1> = R([vcneq_u32(t124[0], t25[0])]);
			let t126: R<1> = R([vandq_u32(live[0], t125[0])]);
			let mut t127: R<1> = t125;
			if any(&t126) {
				let t128: R<1>;
				let t129 = bits(&t126);
				if t129.count_ones() <= 2 {
					let t130 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
					let mut t131 = [0u32; 8];
					let mut t132 = t129;
					while t132 != 0 {
						let j = t132.trailing_zeros() as usize;
						t132 &= t132 - 1;
						let t133 = i97abe7a30354f859(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t130[j]);
						t131[j] = if t133 { u32::MAX } else { 0 };
					}
					t128 = core::mem::transmute::<[u32; 8], R<1>>(t131);
				} else {
					let t134: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
					let t135: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
					let t136 = cat_w(lo(t134), lo(t135));
					let t137 = splat64(x0b as usize as u64) + t136;
					let t138 = cat_w(lo(t137), hi(t137));
					t128 = ica8b8c72f8ba672b(l, lid0, t126, t138, x1);
				}
				let t139: R<1> = R([vmvnq_u32(t128[0])]);
				t127 = R([vbslq_u32(t126[0], t139[0], t127[0])]);
			}
			let t140: R<1> = R([vandq_u32(live[0], t127[0])]);
			if any(&t140) {
				let t141 = ix_on(t140, t0);
				let t142 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t141, 200);
				let t143 = words1(t0);
				stj_u32(t140, t142, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t143[j] as usize * 200));
				live = R([vbicq_u32(live[0], t140[0])]);
			}
			if any(&live) {
				let t144: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
				let t145: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
				let t146 = cat_w(lo(t144), lo(t145));
				let t147 = splat64(x0b as usize as u64) + t146;
				let t148 = cat_w(lo(t147), hi(t147));
				let t149 = i4fccdc4613b1329a(l, lid0, live, t148, t3.as_ptr() as *const u8, 0u32);
				let t150: R<1> = R([vandq_u32(live[0], t149[0])]);
				{
					live = R([vbicq_u32(live[0], t150[0])]);
				}
				if any(&live) {
					let t151 = ix_on(live, t0);
					let t152 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t151, 200);
					let t153: R<1> = R([vceqq_u32(t152[0], t25[0])]);
					let t154: R<1> = R([vandq_u32(live[0], t153[0])]);
					{
						live = R([vbicq_u32(live[0], t154[0])]);
					}
					if any(&live) {
						x5 = t25;
						let mut t155 = live;
						loop {
							let t156 = ix_on(t155, t0);
							let t157 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t156, 200);
							let t158: R<1> = R([vcltq_u32(x5[0], t157[0])]);
							let t159 = ix_on(t155, t6);
							let t160 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t159, 80);
							let t161: R<1> = R([vcltq_u32(x5[0], t160[0])]);
							let t162: R<1> = R([vandq_u32(t158[0], t161[0])]);
							let t163: R<1> = R([vandq_u32(t155[0], t162[0])]);
							let mut t164: R<1> = t162;
							if any(&t163) {
								let t165 = ix_on(t163, t6);
								let t166 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t165, 80);
								let t167: R<1> = R([x5[0]]);
								let t168 = t166 + cat_w(t167, Z1);
								let t169 = lda_u8(t168, t163);
								let t170: R<1>;
								let t171 = bits(&t163);
								if t171.count_ones() <= 2 {
									let t172 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
									let mut t173 = [0u32; 8];
									let mut t174 = t171;
									while t174 != 0 {
										let j = t174.trailing_zeros() as usize;
										t174 &= t174 - 1;
										let t175 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t172[j]);
										t173[j] = t175;
									}
									t170 = core::mem::transmute::<[u32; 8], R<1>>(t173);
								} else {
									let t176: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
									let t177: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
									let t178 = cat_w(lo(t176), lo(t177));
									let t179 = splat64(x0b as usize as u64) + t178;
									let t180 = cat_w(lo(t179), hi(t179));
									t170 = i046cb95311d890c8(l, lid0, t163, t180, x5);
								}
								let t181: R<1> = R([vceqq_u32(t169[0], t170[0])]);
								t164 = R([vbslq_u32(t163[0], t181[0], t164[0])]);
							}
							t155 = R([vandq_u32(t155[0], t164[0])]);
							if !any(&t155) { break; }
							let t182 = x5;
							x5 = R([vsubq_u32(x5[0], t155[0])]);
						}
						x6 = 0u32;
						let mut t183 = live;
						loop {
							let mut t184 = splat(if x6 < 2u32 { u32::MAX } else { 0 });
							if (((x6) < (2u32))) {
								let t185 = ix_on(t183, t0);
								let t186 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t185, 200);
								t184 = R([vcltq_u32(x5[0], t186[0])]);
							}
							t183 = R([vandq_u32(t183[0], t184[0])]);
							if !any(&t183) { break; }
							let mut t187 = Z1;
							let mut t188 = splat(if x6 == 1u32 { u32::MAX } else { 0 });
							if (((x6) == (1u32))) {
								let t189 = ix_on(t183, t0);
								let t190 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t189, 200);
								let t191 = splat(1u32);
								t188 = R([vceqq_u32(t190[0], t191[0])]);
							}
							let t192 = ix_on(t183, t6);
							let t193 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t192, 80);
							let t194 = ne64(t193, splat64(0u64));
							let t195: R<1> = R([vandq_u32(t188[0], t194[0])]);
							let t196 = ix_on(t183, t6);
							let t197 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t196, 80);
							let t198: R<1> = R([vcneq_u32(t197[0], t16[0])]);
							let t199: R<1> = R([vandq_u32(t195[0], t198[0])]);
							let t200: R<1> = R([vandq_u32(t183[0], t199[0])]);
							if any(&t200) {
								let t201 = ix_on(t200, t6);
								let t202 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t201, 80);
								let t203: R<1>;
								let t204 = bits(&t200);
								if t204.count_ones() <= 2 {
									let mut t205 = [0u32; 8];
									let mut t206 = t204;
									while t206 != 0 {
										let j = t206.trailing_zeros() as usize;
										t206 &= t206 - 1;
										let t207 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
										t205[j] = t207;
									}
									t203 = core::mem::transmute::<[u32; 8], R<1>>(t205);
								} else {
									let t208: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
									let t209: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
									let t210 = cat_w(lo(t208), lo(t209));
									let t211 = splat64(x0b as usize as u64) + t210;
									let t212 = cat_w(lo(t211), hi(t211));
									t203 = i046cb95311d890c8(l, lid0, t200, t212, t25);
								}
								let t213: R<2>;
								let t214 = bits(&t200);
								if t214.count_ones() <= 2 {
									let t215 = core::mem::transmute::<R<2>, [u32; 16]>(t202);
									let t216 = core::mem::transmute::<R<1>, [u32; 8]>(t203);
									let mut t217 = [0u32; 16];
									let mut t218 = t214;
									while t218 != 0 {
										let j = t218.trailing_zeros() as usize;
										t218 &= t218 - 1;
										let t219 = i82c196956b6d4d35(l, lid0, splat(u32::MAX), ((t215[8 + j] as u64) << 32 | t215[j] as u64) as usize as *const u8, t216[j]);
										let t220: u64 = t219 as usize as u64;
										t217[j] = t220 as u32;
										t217[8 + j] = (t220 >> 32) as u32;
									}
									t213 = core::mem::transmute::<[u32; 16], R<2>>(t217);
								} else {
									t213 = i041a820f3f3153ad(l, lid0, t200, t202, t203);
								}
								x7 = t213;
								let t221 = addrs_w(x7, t200);
								let t222 = ne64(x7, splat64(0u64));
								let t223: R<1> = R([vandq_u32(t200[0], t222[0])]);
								if any(&t223) {
									let t224: R<2>;
									let t225 = bits(&t223);
									if t225.count_ones() <= 2 {
										let mut t226 = [0u32; 16];
										let mut t227 = t225;
										while t227 != 0 {
											let j = t227.trailing_zeros() as usize;
											t227 &= t227 - 1;
											let t228 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
											let t229: u64 = t228 as u64;
											t226[j] = t229 as u32;
											t226[8 + j] = (t229 >> 32) as u32;
										}
										t224 = core::mem::transmute::<[u32; 16], R<2>>(t226);
									} else {
										let t230: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
										let t231: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
										let t232 = cat_w(lo(t230), lo(t231));
										let t233 = splat64(x0b as usize as u64) + t232;
										let t234 = cat_w(lo(t233), hi(t233));
										t224 = ib450a0b110bca58b(l, lid0, t223, t234, 0u32);
									}
									let t235 = i76916c19f6a6947e(l, lid0, t223, x7, t224);
									let t236 = ix_on(t223, t6);
									let t237 = ld_u32((t235.as_ptr() as *const u8) as *const u8, t236, 8);
									x8_0 = R([vbslq_u32(t223[0], t237[0], x8_0[0])]);
									let t238 = ix_on(t223, t6);
									let t239 = ld_u32((t235.as_ptr() as *const u8).wrapping_add(4) as *const u8, t238, 8);
									x8_4 = R([vbslq_u32(t223[0], t239[0], x8_4[0])]);
									let t240 = splat(5u32);
									let t241 = words1(t0);
									stj_u32(t223, t240, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t241[j] as usize * 200));
									let t242 = x7 + splat64(136u64);
									let t243: [usize; 8] = core::array::from_fn(|j| t221[j].wrapping_add(136u64 as u64 as usize));
									let t244 = ix_on(t223, t6);
									let t245 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t244, 80);
									let t246 = t242 - t245;
									let t247: u64 = 1i64 as u64;
									let t248 = splat(t247 as u32);
									let t249 = splat((t247 >> 32) as u32);
									let (mut t250xl, mut t250xh, mut t250yl, mut t250yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
									vst1q_u32(t250xl.as_mut_ptr().add(0), t246[0]); vst1q_u32(t250xh.as_mut_ptr().add(0), t246[1]); vst1q_u32(t250yl.as_mut_ptr().add(0), t248[0]); vst1q_u32(t250yh.as_mut_ptr().add(0), t249[0]);
									for j in 0..8 { let q = (((t250xh[j] as u64) << 32 | t250xl[j] as u64) as i64).checked_div(((t250yh[j] as u64) << 32 | t250yl[j] as u64) as i64).unwrap_or(0) as u64; t250xl[j] = q as u32; t250xh[j] = (q >> 32) as u32; }
									let t251: R<1> = R([vld1q_u32(t250xl.as_ptr().add(0))]);
									let t252: R<1> = R([vld1q_u32(t250xh.as_ptr().add(0))]);
									let t253 = cat_w(t251, t252);
									let t254: R<1> = R([t253[0]]);
									let t255 = words1(t0);
									stj_u32(t223, t254, |j| (x0b.wrapping_add(172u64 as usize) as *mut u8).add(t255[j] as usize * 200));
									let t256 = words1(t0);
									stj_u32(t223, x8_0, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t256[j] as usize * 200));
									let t257 = words1(t0);
									stj_u32(t223, x8_4, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t257[j] as usize * 200));
									live = R([vbicq_u32(live[0], t223[0])]);
								}
							}
							let t258: R<1> = R([vbicq_u32(vandq_u32(t183[0], live[0]), t187[0])]);
							if any(&t258) {
								x9 = 0u32;
								let t259: R<1>;
								let t260 = bits(&t258);
								if t260.count_ones() <= 2 {
									let mut t261 = [0u32; 8];
									let mut t262 = t260;
									while t262 != 0 {
										let j = t262.trailing_zeros() as usize;
										t262 &= t262 - 1;
										let t263: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t264 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t263);
										t261[j] = t264;
									}
									t259 = core::mem::transmute::<[u32; 8], R<1>>(t261);
								} else {
									t259 = i1d154bedb7f4de09(l, lid0, t258, t3.as_ptr() as *const u8, 0u32);
								}
								x10 = t259;
								let mut t265 = t258;
								loop {
									let t266 = splat(x9);
									let t267: R<1> = R([vcltq_u32(t266[0], x10[0])]);
									t265 = R([vandq_u32(t265[0], t267[0])]);
									if !any(&t265) { break; }
									let mut t268 = Z1;
									let t269: R<2>;
									let t270 = bits(&t265);
									if t270.count_ones() <= 2 {
										let mut t271 = [0u32; 16];
										let mut t272 = t270;
										while t272 != 0 {
											let j = t272.trailing_zeros() as usize;
											t272 &= t272 - 1;
											let t273: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t274 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t273, x9);
											let t275: u64 = t274 as usize as u64;
											t271[j] = t275 as u32;
											t271[8 + j] = (t275 >> 32) as u32;
										}
										t269 = core::mem::transmute::<[u32; 16], R<2>>(t271);
									} else {
										t269 = i8c672693af5a6bcf(l, lid0, t265, t3.as_ptr() as *const u8, 0u32, x9);
									}
									x11 = t269;
									let t276 = addrs_w(x11, t265);
									let t277 = x11 + splat64(0u64);
									let t278: [usize; 8] = core::array::from_fn(|j| t276[j].wrapping_add(0u64 as u64 as usize));
									x12 = ldj_u32(|j| (t278[j] as *const u8) as *const u8);
									let t279 = x11 + splat64(4u64);
									let t280: [usize; 8] = core::array::from_fn(|j| t276[j].wrapping_add(4u64 as u64 as usize));
									x13 = ldj_u32(|j| (t280[j] as *const u8) as *const u8);
									let t281: R<1>;
									if ((x6) == (0u32)) {
										let t282: R<1> = R([vceqq_u32(x13[0], t16[0])]);
										let t283 = ix_on(t265, t0);
										let t284 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t283, 200);
										let t285: R<1> = R([vcgeq_u32(x12[0], t284[0])]);
										let t286: R<1> = R([vandq_u32(t282[0], t285[0])]);
										t281 = R([vshrq_n_u32::<31>(t286[0])]);
									} else {
										let t287: R<1> = R([vceqq_u32(x13[0], t25[0])]);
										let t288 = ix_on(t265, t0);
										let t289 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t288, 200);
										let t290: R<1> = R([vceqq_u32(x12[0], t289[0])]);
										let t291: R<1> = R([vandq_u32(t287[0], t290[0])]);
										t281 = R([vshrq_n_u32::<31>(t291[0])]);
									}
									x14 = R([vtstq_u32(t281[0], t281[0])]);
									x15 = 0u32;
									let mut t292 = t265;
									loop {
										let t293 = ix_on(t292, t0);
										let t294 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t293, 200);
										let t295 = splat(x15);
										let t296: R<1> = R([vcltq_u32(t295[0], t294[0])]);
										let t297: R<1> = R([vandq_u32(t296[0], x14[0])]);
										t292 = R([vandq_u32(t292[0], t297[0])]);
										if !any(&t292) { break; }
										let t298: R<1>;
										let t299 = bits(&t292);
										if t299.count_ones() <= 2 {
											let t300 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
											let mut t301 = [0u32; 8];
											let mut t302 = t299;
											while t302 != 0 {
												let j = t302.trailing_zeros() as usize;
												t302 &= t302 - 1;
												let t303 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t300[8 + j] as u64) << 32 | t300[j] as u64) as usize as *const u8, x15);
												t301[j] = t303;
											}
											t298 = core::mem::transmute::<[u32; 8], R<1>>(t301);
										} else {
											let t304 = splat(x15);
											t298 = i71630803d8011a34(l, lid0, t292, x11, t304);
										}
										let t305: R<1>;
										let t306 = bits(&t292);
										if t306.count_ones() <= 2 {
											let mut t307 = [0u32; 8];
											let mut t308 = t306;
											while t308 != 0 {
												let j = t308.trailing_zeros() as usize;
												t308 &= t308 - 1;
												let t309 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x15);
												t307[j] = t309;
											}
											t305 = core::mem::transmute::<[u32; 8], R<1>>(t307);
										} else {
											let t310: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
											let t311: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
											let t312 = cat_w(lo(t310), lo(t311));
											let t313 = splat64(x0b as usize as u64) + t312;
											let t314 = cat_w(lo(t313), hi(t313));
											let t315 = splat(x15);
											t305 = i046cb95311d890c8(l, lid0, t292, t314, t315);
										}
										let t316: R<1> = R([vceqq_u32(t298[0], t305[0])]);
										x14 = R([vbslq_u32(t292[0], t316[0], x14[0])]);
										let t317: R<1> = R([vandq_u32(t292[0], live[0])]);
										let t318 = x15;
										x15 = x15.wrapping_add(1u32);
									}
									let t319: R<1> = R([vmvnq_u32(x14[0])]);
									let t320: R<1> = R([vandq_u32(t265[0], t319[0])]);
									if any(&t320) {
										t268 = R([vorrq_u32(t268[0], t320[0])]);
									}
									let t321: R<1> = R([vbicq_u32(vandq_u32(t265[0], live[0]), t268[0])]);
									if any(&t321) {
										if ((x6) == (0u32)) {
											let t322 = splat(4u32);
											let t323 = words1(t0);
											stj_u32(t321, t322, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t323[j] as usize * 200));
											let t324: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
											let t325: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
											let t326 = cat_w(lo(t324), lo(t325));
											let t327 = splat64(x0b as usize as u64) + t326;
											let t328 = cat_w(lo(t327), hi(t327));
											iaa884c4a758c8f56(l, lid0, t321, t328, x11);
											live = R([vbicq_u32(live[0], t321[0])]);
										}
										let t329: R<1> = R([vbicq_u32(vandq_u32(t321[0], live[0]), t268[0])]);
										if any(&t329) {
											x16 = splat64(2611923443488327891u64);
											x17 = 0u32;
											let mut t330 = t329;
											loop {
												let t331 = ix_on(t330, t0);
												let t332 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t331, 200);
												let t333 = splat(x17);
												let t334: R<1> = R([vcltq_u32(t333[0], t332[0])]);
												t330 = R([vandq_u32(t330[0], t334[0])]);
												if !any(&t330) { break; }
												let t335 = ix_on(t330, t6);
												let t336 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t335, 80);
												let t337: R<2>;
												let t338 = bits(&t330);
												if t338.count_ones() <= 2 {
													let mut t339 = [0u32; 16];
													let mut t340 = t338;
													while t340 != 0 {
														let j = t340.trailing_zeros() as usize;
														t340 &= t340 - 1;
														let t341 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x17);
														let t342: u64 = t341 as u64;
														t339[j] = t342 as u32;
														t339[8 + j] = (t342 >> 32) as u32;
													}
													t337 = core::mem::transmute::<[u32; 16], R<2>>(t339);
												} else {
													let t343: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
													let t344: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
													let t345 = cat_w(lo(t343), lo(t344));
													let t346 = splat64(x0b as usize as u64) + t345;
													let t347 = cat_w(lo(t346), hi(t346));
													t337 = ib450a0b110bca58b(l, lid0, t330, t347, x17);
												}
												let t348: R<2>;
												let t349 = bits(&t330);
												if t349.count_ones() <= 2 {
													let t350 = core::mem::transmute::<R<2>, [u32; 16]>(t336);
													let t351 = core::mem::transmute::<R<2>, [u32; 16]>(x16);
													let t352 = core::mem::transmute::<R<2>, [u32; 16]>(t337);
													let mut t353 = [0u32; 16];
													let mut t354 = t349;
													while t354 != 0 {
														let j = t354.trailing_zeros() as usize;
														t354 &= t354 - 1;
														let t355 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), ((t350[8 + j] as u64) << 32 | t350[j] as u64) as usize as *const u8, 0u32, (t351[8 + j] as u64) << 32 | t351[j] as u64, (t352[8 + j] as u64) << 32 | t352[j] as u64);
														let t356: u64 = t355;
														t353[j] = t356 as u32;
														t353[8 + j] = (t356 >> 32) as u32;
													}
													t348 = core::mem::transmute::<[u32; 16], R<2>>(t353);
												} else {
													t348 = i9746db4fcee249a6(l, lid0, t330, t336, 0u32, x16, t337);
												}
												x16 = R(core::array::from_fn(|r| vbslq_u32(t330[0], t348[r], x16[r])));
												let t357: R<1> = R([vandq_u32(t330[0], live[0])]);
												let t358 = x17;
												x17 = x17.wrapping_add(1u32);
											}
											let t359 = ix_on(t329, t6);
											let t360 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t359, 80);
											let t361: R<2>;
											let t362 = bits(&t329);
											if t362.count_ones() <= 2 {
												let t363 = core::mem::transmute::<R<2>, [u32; 16]>(t360);
												let t364 = core::mem::transmute::<R<2>, [u32; 16]>(x16);
												let mut t365 = [0u32; 16];
												let mut t366 = t362;
												while t366 != 0 {
													let j = t366.trailing_zeros() as usize;
													t366 &= t366 - 1;
													let t367 = i3d892b08e7df27b8(l, lid0, splat(u32::MAX), ((t363[8 + j] as u64) << 32 | t363[j] as u64) as usize as *const u8, 0u32, x9, (t364[8 + j] as u64) << 32 | t364[j] as u64);
													let t368: u64 = t367;
													t365[j] = t368 as u32;
													t365[8 + j] = (t368 >> 32) as u32;
												}
												t361 = core::mem::transmute::<[u32; 16], R<2>>(t365);
											} else {
												t361 = ic27d7adb93d375ca(l, lid0, t329, t360, 0u32, x9, x16);
											}
											x18 = t361;
											let t369 = splat(1u32);
											let t370 = words1(t0);
											stj_u32(t329, t369, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t370[j] as usize * 200));
											let t371 = splat(x9);
											let t372 = words1(t0);
											stj_u32(t329, t371, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t372[j] as usize * 200));
											let t373 = shr64(x18, 32u64 as u32);
											let t374: R<1> = R([t373[0]]);
											let t375 = words1(t0);
											stj_u32(t329, t374, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t375[j] as usize * 200));
											let t376 = ix_on(t329, t0);
											let t377 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t376, 200);
											let t378: R<1> = R([x18[0]]);
											let t379: R<1> = R([vaddq_u32(t377[0], t378[0])]);
											let t380 = words1(t0);
											stj_u32(t329, t379, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t380[j] as usize * 200));
											live = R([vbicq_u32(live[0], t329[0])]);
										}
									}
									let t381: R<1> = R([vandq_u32(t265[0], live[0])]);
									let t382 = x9;
									x9 = x9.wrapping_add(1u32);
									t265 = R([vandq_u32(t265[0], live[0])]);
								}
							}
							let t383: R<1> = R([vandq_u32(t183[0], live[0])]);
							let t384 = x6;
							x6 = x6.wrapping_add(1u32);
							t183 = R([vandq_u32(t183[0], live[0])]);
						}
						if any(&live) {
							let t385: R<1> = R([vceqq_u32(x5[0], t25[0])]);
							let t386: R<1> = R([vandq_u32(live[0], t385[0])]);
							{
								live = R([vbicq_u32(live[0], t386[0])]);
							}
							if any(&live) {
								let t387 = ix_on(live, t6);
								x19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t387, 80);
								let t388 = ix_on(live, t6);
								x20 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t388, 80);
								let mut t389 = live;
								loop {
									let t390: R<1> = R([vcltq_u32(x19[0], x20[0])]);
									t389 = R([vandq_u32(t389[0], t390[0])]);
									if !any(&t389) { break; }
									let t391: R<1> = R([vaddq_u32(x19[0], x20[0])]);
									x21 = R([vshlq_u32(t391[0], vdupq_n_s32(-1))]);
									let t392: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
									let t393: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
									let t394 = cat_w(lo(t392), lo(t393));
									let t395 = splat64(x0b as usize as u64) + t394;
									let t396 = cat_w(lo(t395), hi(t395));
									let t397 = i086b432f25f1b3e0(l, lid0, t389, t396, t3.as_ptr() as *const u8, 0u32, x21, x5);
									let t398 = splat(0i32 as u32);
									let t399: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t397[0]), vreinterpretq_s32_u32(t398[0]))]);
									let t400: R<1> = R([vandq_u32(t389[0], t399[0])]);
									{
										let t401 = splat(1u32);
										let t402: R<1> = R([vaddq_u32(x21[0], t401[0])]);
										x19 = R([vbslq_u32(t400[0], t402[0], x19[0])]);
									}
									let t403: R<1> = R([vbicq_u32(t389[0], t399[0])]);
									{
										x20 = R([vbslq_u32(t403[0], x21[0], x20[0])]);
									}
								}
								let t404 = words1(t0);
								stj_u32(live, t25, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t404[j] as usize * 200));
								let t405 = words1(t0);
								stj_u32(live, x5, |j| (x0b.wrapping_add(168u64 as usize) as *mut u8).add(t405[j] as usize * 200));
								let t406 = words1(t0);
								stj_u32(live, x19, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t406[j] as usize * 200));
							}
						}
					}
				}
			}
		}
	}
}

/// `perm_span`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76916c19f6a6947e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>) -> [[u8; 8]; 8] {
	let [mut x4, mut x5_0, mut x5_4] = [Z1; 3];
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 8]; 8] = [[0u8; 8]; 8];
	if !any(&live) { return res; }
	x2 = x0 + splat64(8u64);
	let t0 = addrs_w(x2, live);
	x3 = x0 + splat64(72u64);
	let t1 = addrs_w(x3, live);
	x4 = i5383e6322176828e(l, lid0, live, x2, x1);
	let t2 = Z1;
	x5_0 = t2;
	x5_4 = t2;
	x5_0 = t2;
	x5_4 = t2;
	let t3 = i2e9b44fd035b876b(l, lid0, live, x2);
	let t4: R<1> = R([vcltq_u32(x4[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	let mut t6: R<1> = t4;
	if any(&t5) {
		let t7: R<2>;
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t11 = [0u32; 16];
			let mut t12 = t8;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
				let t14: u64 = t13 as u64;
				t11[j] = t14 as u32;
				t11[8 + j] = (t14 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 16], R<2>>(t11);
		} else {
			t7 = i2cab3e7538638aa3(l, lid0, t5, x2, x4);
		}
		let t15 = eq64(t7, x1);
		t6 = R([vbslq_u32(t5[0], t15[0], t6[0])]);
	}
	let t16: R<1> = R([vandq_u32(live[0], t6[0])]);
	{
		let t17: R<2>;
		let t18 = bits(&t16);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
			let t20 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t21 = [0u32; 16];
			let mut t22 = t18;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t20[j]);
				let t24: u64 = t23 as u64;
				t21[j] = t24 as u32;
				t21[8 + j] = (t24 >> 32) as u32;
			}
			t17 = core::mem::transmute::<[u32; 16], R<2>>(t21);
		} else {
			t17 = i2cab3e7538638aa3(l, lid0, t16, x3, x4);
		}
		let t25: R<1> = R([t17[0]]);
		x5_0 = R([vbslq_u32(t16[0], t25[0], x5_0[0])]);
		let t26 = splat(1u32);
		let t27: R<1> = R([vaddq_u32(x4[0], t26[0])]);
		let t28: R<2>;
		let t29 = bits(&t16);
		if t29.count_ones() <= 2 {
			let t30 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
			let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t27);
			let mut t32 = [0u32; 16];
			let mut t33 = t29;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j]);
				let t35: u64 = t34 as u64;
				t32[j] = t35 as u32;
				t32[8 + j] = (t35 >> 32) as u32;
			}
			t28 = core::mem::transmute::<[u32; 16], R<2>>(t32);
		} else {
			t28 = i2cab3e7538638aa3(l, lid0, t16, x3, t27);
		}
		let t36: R<1> = R([t28[0]]);
		x5_4 = R([vbslq_u32(t16[0], t36[0], x5_4[0])]);
	}
	let mut t37 = [[0u8; 8]; 8];
	let t38 = core::mem::transmute::<R<1>, [u32; 8]>(x5_0);
	let t39 = core::mem::transmute::<R<1>, [u32; 8]>(x5_4);
	for j in 0..8 { (t37[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t38[j]); (t37[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t39[j]); }
	for j in 0..8 { { res[j] = (((t37.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `clif_f16_start_stated`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7695187dc5b9870f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<1> {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u64 = 0;
	let mut x8: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut x12: u32 = 0;
	let mut x11 = Z2;
	let mut live = k;
	let mut res = Z1;
	x3 = x2.wrapping_shr(3u32 as u32);
	x4 = if2b148b56e0cd067(l, lid0, live, x0, x1, x3);
	x5 = x3.wrapping_mul(8u32);
	x6 = x2.wrapping_sub(x5);
	if ((x6) == (0u32)) {
		res = splat(x4 as u32);
		return res;
	}
	let t0 = i1949ce74b563d1ed(l, lid0, live, x0, x1, 1u32);
	if ((t0) == (1u32)) {
		let t1 = i232915115eac4db6(l, lid0, live, x0, x1, 2u32, x5.wrapping_shr(10u32 as u32));
		x7 = ifdf990ae77f4e02b(l, lid0, live, x0, x1, t1, x5 & 1023u32, 8u32);
		x8 = (!0u64).wrapping_shr((7u32.wrapping_sub(x6).wrapping_mul(8u32) as u64) as u32) & (!255u64);
		x7 = x7 & x8;
		x9 = !x7;
		x10 = (!((x9 & 9187201950435737471u64).wrapping_add(9187201950435737471u64) | x9)) & 9259542123273814144u64;
		if ((((x10) & (x8))) == (0u64)) {
			x7 = (x7 & 71777214294589695u64).wrapping_add(x7.wrapping_shr(8u64 as u32) & 71777214294589695u64);
			x7 = (x7 & 281470681808895u64).wrapping_add(x7.wrapping_shr(16u64 as u32) & 281470681808895u64);
			x7 = (x7 & 4294967295u64).wrapping_add(x7.wrapping_shr(32u64 as u32));
			res = splat(x4.wrapping_add(x7) as u32);
			return res;
		}
	}
	x11 = splat64(x4);
	x12 = x5.wrapping_add(1u32);
	loop {
		if !(x12 <= x2) { break; }
		let t2 = ied1403fe4c287308(l, lid0, live, x0, x1, 1u32, x12);
		x11 = x11 + t2;
		let t3 = x12;
		x12 = x12.wrapping_add(1u32);
	}
	res = R([x11[0]]);
	return res;
}

/// `wv_xemit`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i769826eddbef118a(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>, x4: R<2>, x5: R<1>, x6: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ne64(x4, splat64(0u64));
	let t1: R<1> = R([vandq_u32(t0[0], live[0])]);
	if any(&t1) {
		let t2 = iota(x0i);
		let t3 = ix_on(live, t2);
		let t4 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 88);
		let t5 = ix_on(live, t2);
		let t6 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t5, 88);
		let t7: R<1> = R([vaddq_u32(x5[0], x6[0])]);
		let t8 = ix_on(live, t2);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 88);
		let t10 = iad5df55d7c5124bd(l, lid0, live, t9, x1);
		i69f38b0511cbefe1(l, lid0, live, t4, t6, x4, t7, x3, t10, x2);
	}
	let t11 = splat(1u32);
	res = R([vaddq_u32(x6[0], t11[0])]);
	return res;
}

/// `cache_col`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76a13cc84f2dae8f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	res = ld_u16(x0.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x2) as u64) as usize) as *const u8, t0, 1);
	return res;
}

/// `rr_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76e260b73685eb2f(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	x3 = i7e14300fb725c4d4(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<2>; 21])), x2);
	let t1 = (*x0)[1];
	let t2 = i7e14300fb725c4d4(l, lid0, live, t1, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<2>; 21])), x1);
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

/// `semi_change_header_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76efa7ea1bf850af(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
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
		if ((((((arg2.wrapping_add(56usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg2.wrapping_add(8usize) as *const u64).read_unaligned() as u32);
			i8173ce7b6f0c2fdd(l, lid0, live, t11, t12);
			let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t14 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t13, (t14.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(56usize) as *const u32).read_unaligned()).wrapping_shr((1u32) as u32)) & (1u32))) != 0) {
			let t15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t15.wrapping_add(344usize) as *mut u32).write_unaligned(1u32);
			let t16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t16.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t17.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t18 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t18.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t19.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t20 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t20.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t21 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t21.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t22 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t22.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t23 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t23.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t24.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t25.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t26 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t26.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t27 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t27.wrapping_add(392usize) as *mut u32).write_unaligned(0u32);
			let t28 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t28.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t29 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t29.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t30 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t30.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t31 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t31.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t32 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t32.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t33 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t33.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t34 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t34.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t35 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t35.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t36 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t36.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t37 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t37.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t38 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t38.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t39 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t39.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t40 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t40.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t41 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t41.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t42 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t42.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t43 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t43.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t44 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t44.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t45 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t45.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t46 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t46.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t47 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t48 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t47, (t48.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `member_kills`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i772a7e8b89bc42c8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<1>) -> R<1> {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1>;
	if a0 {
		let t1 = icd8658e789d06b21(l, lid0, live, x0, x1b, x1i, x3);
		let t2 = splat(0i32 as u32);
		let t3: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t1[0]), vreinterpretq_s32_u32(t2[0]))]);
		t0 = R([vshrq_n_u32::<31>(t3[0])]);
	} else {
		let t4 = ic5af1c098e64a06c(l, lid0, live, x0, x2, x3);
		t0 = R([vshrq_n_u32::<31>(t4[0])]);
	}
	res = R([vtstq_u32(t0[0], t0[0])]);
	return res;
}

/// `wave_head_claim_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i772b18e05e609fa0(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x36 = [[0u8; 128]; 8];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x28: u32 = 0;
	let mut x32: u32 = 0;
	let [mut x19, mut x20, mut x23, mut x24, mut x25, mut x26, mut x27, mut x30, mut x31, mut x33, mut x34, mut x35, mut x37, mut x38] = [Z1; 14];
	let mut x29 = Z2;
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
		let t15 = ld_u32(x15 as *const u8, t14, 1);
		let t16: R<1> = R([vshlq_u32(t15[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
		let t17 = splat(6u32);
		let t18: R<1> = R([vcneq_u32(t16[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		{
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			x17 = (arg2 as *const u32).read_unaligned();
			x18 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
			x19 = iaab80d2482503645(l, lid0, live, x11, x14, x15, t0, x17);
			let t20 = splat64(x15 as usize as u64);
			let t21 = Z1;
			let t22 = i5eb6b67aede8ef98(l, lid0, live, t20, t0, t21);
			let t23 = ix_on(live, t22);
			let t24 = ld_u32(x15 as *const u8, t23, 1);
			let t25 = splat64(x11 as usize as u64);
			let t26 = splat(x17);
			x20 = if5c1a8d9aa4812fb(l, lid0, live, t25, t24, t26);
			x21 = (x16.wrapping_add(320usize) as *const u32).read_unaligned().wrapping_sub(1u32);
			let t27 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t28 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t29 = i556270d6317fc0ac(l, lid0, live, arg1, t27, t28, 5u32, x18, 2u32);
			let t30 = splat64(x15 as usize as u64);
			let t31 = splat(2u32);
			let t32 = i5eb6b67aede8ef98(l, lid0, live, t30, t0, t31);
			let t33 = ix_on(live, t32);
			x23 = ld_u32(x15 as *const u8, t33, 1);
			let t34 = i1dfa2587f22159a6(l, lid0, live, x11, x14, x15, t0, x17);
			let t35 = splat(4294967295u32);
			x24 = R([vcneq_u32(t34[0], t35[0])]);
			x25 = i3c9670dfa41a49a7(l, lid0, live, x11, x14, x15, t0, x17, x18);
			let t36 = if99aacb7f3facd95(l, lid0, live, arg0, x11, x12, x13, x14, t29.as_ptr(), x15, t0, x20, x25);
			let t37 = splat(x21);
			x26 = R([vandq_u32(t36[0], t37[0])]);
			x27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			x28 = 0u32;
			let mut t38 = live;
			let mut t39 = Z1;
			loop {
				let t40 = splat(if x28 <= x21 { u32::MAX } else { 0 });
				t38 = R([vandq_u32(vbicq_u32(t38[0], t39[0]), t40[0])]);
				if !any(&t38) { break; }
				let t41 = splat(16u32);
				let t42: R<1> = R([vmulq_u32(t41[0], x26[0])]);
				let t43: R<1> = R([t42[0]]);
				let t44 = splat64(x16.wrapping_add(384usize) as usize as u64) + cat_w(t43, Z1);
				x29 = cat_w(lo(t44), hi(t44));
				let t45 = addrs_w(x29, t38);
				let t46: R<1>;
				let t47 = bits(&t38);
				if t47.count_ones() <= 2 {
					let t48 = core::mem::transmute::<R<2>, [u32; 16]>(x29);
					let mut t49 = [0u32; 8];
					let mut t50 = t47;
					while t50 != 0 {
						let j = t50.trailing_zeros() as usize;
						t50 &= t50 - 1;
						let t51 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8);
						t49[j] = t51;
					}
					t46 = core::mem::transmute::<[u32; 8], R<1>>(t49);
				} else {
					t46 = i37864869d0862691(l, lid0, t38, x29);
				}
				x30 = t46;
				let t52: R<1> = R([vceqq_u32(x30[0], t21[0])]);
				let t53: R<1> = R([vandq_u32(t38[0], t52[0])]);
				{
					let t54 = iota(x10.wrapping_add(1u32));
					let t55 = ifa235788f3a6c942(l, lid0, t53, x29, t21, t54);
					x30 = R([vbslq_u32(t53[0], t55[0], x30[0])]);
				}
				let t56: R<1> = R([vceqq_u32(x30[0], t21[0])]);
				let t57: R<1> = R([vandq_u32(t38[0], t56[0])]);
				if any(&t57) {
					let t58 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					x27 = R([vbslq_u32(t57[0], t58[0], x27[0])]);
					let t59: R<1>;
					let t60 = bits(&t57);
					if t60.count_ones() <= 2 {
						let t61 = core::mem::transmute::<R<1>, [u32; 8]>(x26);
						let mut t62 = [0u32; 8];
						let mut t63 = t60;
						while t63 != 0 {
							let j = t63.trailing_zeros() as usize;
							t63 &= t63 - 1;
							let t64 = ia9eea6f7ff942b5a(l, lid0, splat(u32::MAX), x16, t61[j]);
							t62[j] = t64;
						}
						t59 = core::mem::transmute::<[u32; 8], R<1>>(t62);
					} else {
						t59 = ibd061457d81b382a(l, lid0, t57, x16, x26);
					}
					x31 = t59;
					x32 = 0u32;
					let mut t65 = t57;
					loop {
						let t66: R<1>;
						let t67 = bits(&t65);
						if t67.count_ones() <= 2 {
							let t68 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
							let mut t69 = [0u32; 8];
							let mut t70 = t67;
							while t70 != 0 {
								let j = t70.trailing_zeros() as usize;
								t70 &= t70 - 1;
								let t71 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x11, t68[j]);
								t69[j] = t71;
							}
							t66 = core::mem::transmute::<[u32; 8], R<1>>(t69);
						} else {
							let t72 = splat64(x11 as usize as u64);
							t66 = i6b371e870e33c626(l, lid0, t65, t72, x20);
						}
						let t73 = splat(x32);
						let t74: R<1> = R([vcltq_u32(t73[0], t66[0])]);
						t65 = R([vandq_u32(t65[0], t74[0])]);
						if !any(&t65) { break; }
						let t75 = ic34c4b328d05a898(l, lid0, t65, arg0, x11, x12, x13, x14, t29.as_ptr(), x15, t0, x20, x32);
						let t76 = splat(8u32.wrapping_mul(x32));
						let t77: R<1> = R([vaddq_u32(x31[0], t76[0])]);
						let t78 = words1(t77);
						stj_u64(t65, t75, |j| (x16 as *mut u8).add(t78[j] as usize * 1));
						let t79: R<1> = R([vandq_u32(t65[0], live[0])]);
						let t80 = x32;
						x32 = x32.wrapping_add(1u32);
					}
					t39 = R([vorrq_u32(t39[0], t57[0])]);
				}
				let t81: R<1> = R([vbicq_u32(vandq_u32(t38[0], live[0]), t39[0])]);
				if any(&t81) {
					let t82 = splat(1u32);
					let t83: R<1> = R([vsubq_u32(x30[0], t82[0])]);
					let t84 = i7a17bda62edc985b(l, lid0, t81, arg0, x11, x12, x13, x14, t29.as_ptr(), x15, t0, x20, x25, t83, x17, x18);
					let t85: R<1> = R([vandq_u32(t81[0], t84[0])]);
					if any(&t85) {
						t39 = R([vorrq_u32(t39[0], t85[0])]);
					}
					let t86: R<1> = R([vbicq_u32(vandq_u32(t81[0], live[0]), t39[0])]);
					if any(&t86) {
						let t87: R<1> = R([vaddq_u32(x26[0], t82[0])]);
						let t88 = splat(x21);
						let t89: R<1> = R([vandq_u32(t87[0], t88[0])]);
						x26 = R([vbslq_u32(t86[0], t89[0], x26[0])]);
					}
				}
				let t90: R<1> = R([vbicq_u32(vandq_u32(t38[0], live[0]), t39[0])]);
				let t91 = x28;
				x28 = x28.wrapping_add(1u32);
			}
			let t92: R<1> = R([vandq_u32(live[0], x24[0])]);
			{
				let t93 = splat(4u32);
				let t94: R<1> = R([vmulq_u32(t93[0], x26[0])]);
				let t95 = splat(1u32);
				let t96: R<1> = R([vaddq_u32(t94[0], t95[0])]);
				let t97: R<1> = R([vmulq_u32(t93[0], t96[0])]);
				let t98: R<1> = R([t97[0]]);
				let t99 = splat64(x16.wrapping_add(384usize) as usize as u64) + cat_w(t98, Z1);
				let t100 = cat_w(lo(t99), hi(t99));
				let t101 = i6f740536c8e71488(l, lid0, t92, t100, x23);
				x33 = R([vbslq_u32(t92[0], x27[0], x33[0])]);
			}
			let t102: R<1> = R([vbicq_u32(live[0], x24[0])]);
			if any(&t102) {
				let t103 = splat(2147483647u32);
				x34 = R([vandq_u32(x25[0], t103[0])]);
				let t104 = splat(x18.wrapping_mul(8u32));
				let t105: R<1> = R([vaddq_u32(t104[0], x34[0])]);
				let t106: R<1>;
				let t107 = bits(&t102);
				if t107.count_ones() <= 2 {
					let t108 = core::mem::transmute::<R<1>, [u32; 8]>(t105);
					let mut t109 = [0u32; 8];
					let mut t110 = t107;
					while t110 != 0 {
						let j = t110.trailing_zeros() as usize;
						t110 &= t110 - 1;
						let t111 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), x14, t108[j]);
						t109[j] = if t111 { u32::MAX } else { 0 };
					}
					t106 = core::mem::transmute::<[u32; 8], R<1>>(t109);
				} else {
					let t112 = splat64(x14 as usize as u64);
					t106 = i34384edc517d1117(l, lid0, t102, t112, t105);
				}
				x35 = t106;
				let t113: R<1> = R([vandq_u32(t102[0], x35[0])]);
				if any(&t113) {
					let t114 = splat(4u32);
					let t115: R<1> = R([vmulq_u32(t114[0], x26[0])]);
					let t116: R<1> = R([vaddq_u32(t115[0], t31[0])]);
					let t117: R<1> = R([vmulq_u32(t114[0], t116[0])]);
					let t118 = id6d04225855ebe67(l, lid0, t113, arg0, x11, x14, t29.as_ptr(), x15, x10);
					let t119: R<1> = R([t118[0]]);
					let t120: R<1> = R([vsubq_u32(t35[0], t119[0])]);
					let t121: R<1> = R([t117[0]]);
					let t122 = splat64(x16.wrapping_add(384usize) as usize as u64) + cat_w(t121, Z1);
					let t123 = cat_w(lo(t122), hi(t122));
					let t124 = i44b6f6fa60418a4c(l, lid0, t113, t123, t120);
				}
				let t125: R<1> = R([vmvnq_u32(x27[0])]);
				let t126: R<1> = R([vandq_u32(t102[0], t125[0])]);
				{
					let t127 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x33 = R([vbslq_u32(t126[0], t127[0], x33[0])]);
				}
				let t128: R<1> = R([vbicq_u32(t102[0], t125[0])]);
				if any(&t128) {
					let t129 = splat(if (t29.as_ptr().wrapping_add(32usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
					let t130: R<1> = R([vandq_u32(x35[0], t129[0])]);
					let t131: R<1> = R([vandq_u32(t128[0], t130[0])]);
					if any(&t131) {
						x37 = ib38abe462174c184(l, lid0, t131, arg0, x11, x12, x13, x14, t29.as_ptr(), x15, t0, x20, x36.as_mut_ptr() as *const u8, 0u32);
						let t132 = splat64(arg0 as usize as u64);
						let t133 = splat64(x14 as usize as u64);
						x38 = i2c2229c19a955a65(l, lid0, t131, t132, t133, t29.as_ptr(), x34, x36.as_mut_ptr() as *const u8, 0u32, x37);
						let t134 = splat(0i32 as u32);
						let t135: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x23[0]), vreinterpretq_s32_u32(t134[0]))]);
						let t136: R<1> = R([vandq_u32(t131[0], t135[0])]);
						{
							let t137: R<1> = R([vceqq_u32(x38[0], t21[0])]);
							x33 = R([vbslq_u32(t136[0], t137[0], x33[0])]);
						}
						let t138: R<1> = R([vbicq_u32(t131[0], t135[0])]);
						if any(&t138) {
							let t139: R<1> = R([vceqq_u32(x38[0], t21[0])]);
							let t140: R<1> = R([vandq_u32(t138[0], t139[0])]);
							if any(&t140) {
								let t141: R<1> = R([vceqq_u32(x19[0], t35[0])]);
								let t142: R<1> = R([vbicq_u32(t140[0], t141[0])]);
								let mut t143: R<1> = t141;
								if any(&t142) {
									let t144 = id551aee7ca9441a6(l, lid0, t142, arg0, x14, x16, x26, x37, x19);
									let t145: R<1> = R([vceqq_u32(t144[0], t35[0])]);
									t143 = R([vbslq_u32(t142[0], t145[0], t143[0])]);
								}
								x33 = R([vbslq_u32(t140[0], t143[0], x33[0])]);
							}
							let t146: R<1> = R([vbicq_u32(t138[0], t139[0])]);
							if any(&t146) {
								let t147 = splat(2147483648u32);
								let t148: R<1> = R([vandq_u32(x38[0], t147[0])]);
								let t149: R<1> = R([vceqq_u32(t148[0], t21[0])]);
								let t150: R<1> = R([vandq_u32(t146[0], t149[0])]);
								let mut t151: R<1> = t149;
								if any(&t150) {
									let t152: R<2>;
									let t153 = bits(&t150);
									if t153.count_ones() <= 2 {
										let t154 = core::mem::transmute::<R<1>, [u32; 8]>(x34);
										let mut t155 = [0u32; 16];
										let mut t156 = t153;
										while t156 != 0 {
											let j = t156.trailing_zeros() as usize;
											t156 &= t156 - 1;
											let t157 = ib6fb8de835a43ea0(l, lid0, splat(u32::MAX), arg0, t29.as_ptr(), t154[j]);
											let t158: u64 = t157 as usize as u64;
											t155[j] = t158 as u32;
											t155[8 + j] = (t158 >> 32) as u32;
										}
										t152 = core::mem::transmute::<[u32; 16], R<2>>(t155);
									} else {
										let t159 = splat64(arg0 as usize as u64);
										t152 = i4f1e80375c560e64(l, lid0, t150, t159, t29.as_ptr(), x34);
									}
									let t160 = splat(268435455u32);
									let t161: R<1> = R([vandq_u32(x38[0], t160[0])]);
									let t162 = splat(1u32);
									let t163: R<1> = R([vsubq_u32(t161[0], t162[0])]);
									let t164: R<1>;
									let t165 = bits(&t150);
									if t165.count_ones() <= 2 {
										let t166 = core::mem::transmute::<R<2>, [u32; 16]>(t152);
										let t167 = core::mem::transmute::<R<1>, [u32; 8]>(t163);
										let mut t168 = [0u32; 8];
										let mut t169 = t165;
										while t169 != 0 {
											let j = t169.trailing_zeros() as usize;
											t169 &= t169 - 1;
											let t170 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t166[8 + j] as u64) << 32 | t166[j] as u64) as usize as *const u8, t167[j]);
											t168[j] = t170 as u32;
										}
										t164 = core::mem::transmute::<[u32; 8], R<1>>(t168);
									} else {
										t164 = i1c16358baa90b734(l, lid0, t150, t152, t163);
									}
									let t171: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t164[0]), vreinterpretq_s32_u32(t134[0]))]);
									t151 = R([vbslq_u32(t150[0], t171[0], t151[0])]);
								}
								x33 = R([vbslq_u32(t146[0], t151[0], x33[0])]);
							}
						}
					}
					let t172: R<1> = R([vbicq_u32(t128[0], t130[0])]);
					if any(&t172) {
						let t173: R<1> = R([vceqq_u32(x19[0], t35[0])]);
						let t174: R<1> = R([vbicq_u32(t172[0], t173[0])]);
						let mut t175: R<1> = t173;
						if any(&t174) {
							let t176: R<1>;
							let t177 = bits(&t174);
							if t177.count_ones() <= 2 {
								let t178 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
								let mut t179 = [0u32; 8];
								let mut t180 = t177;
								while t180 != 0 {
									let j = t180.trailing_zeros() as usize;
									t180 &= t180 - 1;
									let t181 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x11, t178[j]);
									t179[j] = t181;
								}
								t176 = core::mem::transmute::<[u32; 8], R<1>>(t179);
							} else {
								let t182 = splat64(x11 as usize as u64);
								t176 = i6b371e870e33c626(l, lid0, t174, t182, x20);
							}
							let t183 = id551aee7ca9441a6(l, lid0, t174, arg0, x14, x16, x26, t176, x19);
							let t184: R<1> = R([vcneq_u32(t183[0], t35[0])]);
							let t185 = splat(0i32 as u32);
							let t186: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x23[0]), vreinterpretq_s32_u32(t185[0]))]);
							let t187: R<1> = R([vshrq_n_u32::<31>(t184[0])]);
							let t188: R<1> = R([vshrq_n_u32::<31>(t186[0])]);
							let t189: R<1> = R([vceqq_u32(t187[0], t188[0])]);
							t175 = R([vbslq_u32(t174[0], t189[0], t175[0])]);
						}
						x33 = R([vbslq_u32(t172[0], t175[0], x33[0])]);
					}
				}
			}
			let t190: R<1> = R([vmvnq_u32(x33[0])]);
			let t191: R<1> = R([vandq_u32(live[0], t190[0])]);
			{
				let t192: R<1>;
				let t193 = bits(&t191);
				if t193.count_ones() <= 2 {
					let mut t194 = [0u32; 8];
					let mut t195 = t193;
					while t195 != 0 {
						let j = t195.trailing_zeros() as usize;
						t195 &= t195 - 1;
						let t196 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x10.wrapping_add(j as u32), 3u32);
						t194[j] = t196;
					}
					t192 = core::mem::transmute::<[u32; 8], R<1>>(t194);
				} else {
					let t197 = splat64(x15 as usize as u64);
					t192 = i5eb6b67aede8ef98(l, lid0, t191, t197, t0, t12);
				}
				let t198 = splat(1879048191u32);
				let t199 = words1(t192);
				stj_u32(t191, t198, |j| (x15 as *mut u8).add(t199[j] as usize * 1));
			}
		}
	}
}

/// `merge_segments_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i772f3d6848db3081(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		ib5f6adfedac4650b(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
	}
}

