//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `probe_bound`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1590062edf0d5569(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut x3: u32 = 0;
	let mut x17: u32 = 0;
	let mut x21: u32 = 0;
	let mut x24: u32 = 0;
	let mut x28: u32 = 0;
	let mut x30: u32 = 0;
	let [mut x1, mut x2, mut x4, mut x5, mut x7, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x18, mut x20, mut x25, mut x27, mut x23_0, mut x23_4] = [Z1; 19];
	let [mut x6, mut x8, mut x19, mut x22, mut x26, mut x29] = [Z2; 6];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	x1 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x2 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t2, 200);
	let mut t3 = live;
	loop {
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vcneq_u32(x2[0], t4[0])]);
		t3 = R([vandq_u32(t3[0], t5[0])]);
		if !any(&t3) { break; }
		let mut t6 = Z1;
		let t7 = ix_on(t3, t1);
		let t8 = ld_u64(x0b as *const u8, t7, 200);
		let t9 = ibec9f87b41358bac(l, lid0, t3, t8, x2);
		x4 = x2;
		let t10 = iota(0u32);
		let t11 = ix_on(t3, t10);
		let t12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t11, 80);
		let t13 = ix_on(t3, t10);
		let t14 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t13, 80);
		x5 = R([vsubq_u32(t12[0], t14[0])]);
		let t15 = ix_on(t3, t10);
		let t16 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t15, 80);
		x2 = R([vbslq_u32(t3[0], t16[0], x2[0])]);
		let t17 = core::mem::transmute::<R<1>, [u32; 16]>(t3);
		for j in 0..16 { if t17[j] != 0 { core::ptr::copy(((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), (x0b.wrapping_add(16u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 80); } }
		let t18: R<1> = R([vceqq_u32(x5[0], t0[0])]);
		let t19: R<1> = R([vandq_u32(t3[0], t18[0])]);
		if any(&t19) {
			t6 = R([vorrq_u32(t6[0], t19[0])]);
		}
		let t20: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t6[0])]);
		if any(&t20) {
			let t21 = ix_on(t20, t10);
			let t22 = ld_u8((t9.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t21, 80);
			let t23: R<1> = R([vtstq_u32(t22[0], t22[0])]);
			let t24: R<1> = R([vandq_u32(t20[0], t23[0])]);
			if any(&t24) {
				let t25 = ix_on(t24, t1);
				let t26 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t25, 200);
				let t27: R<1> = R([vcneq_u32(t26[0], t0[0])]);
				let mut t28 = Z2;
				let t29: R<1> = R([vandq_u32(t24[0], t27[0])]);
				let t30: R<1> = R([vbicq_u32(t24[0], t27[0])]);
				if any(&t29) {
					let t31 = ix_on(t29, t10);
					let t32 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t31, 80);
					let t33: R<1>;
					let t34 = bits(&t29);
					if t34.count_ones() <= 2 {
						let mut t35 = [0u32; 16];
						let mut t36 = t34;
						while t36 != 0 {
							let j = t36.trailing_zeros() as usize;
							t36 &= t36 - 1;
							let t37 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							t35[j] = t37;
						}
						t33 = core::mem::transmute::<[u32; 16], R<1>>(t35);
					} else {
						let t38: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
						let t39: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
						let t40 = cat_w(lo(t38), lo(t39));
						let t41 = splat64(x0b as usize as u64) + t40;
						let t42 = cat_w(lo(t41), hi(t41));
						t33 = i046cb95311d890c8(l, lid0, t29, t42, t0);
					}
					let t43 = splat(8u32);
					let t44: R<1> = R([vmulq_u32(t43[0], t33[0])]);
					let t45 = splat(648u32);
					let t46: R<1> = R([vaddq_u32(t45[0], t44[0])]);
					let t47: R<1> = R([t46[0]]);
					let t48 = t32 + cat_w(t47, Z1);
					let t49 = lda_u64(t48, t29);
					t28 = R(core::array::from_fn(|r| vbslq_u32(t29[0], t49[r], t28[r])));
				}
				{
					let t50 = splat64(0u64);
					t28 = R(core::array::from_fn(|r| vbslq_u32(t30[0], t50[r], t28[r])));
				}
				x6 = t28;
				let t51 = eq64(x6, splat64(0u64));
				let t52: R<1> = R([vandq_u32(t24[0], t51[0])]);
				if any(&t52) {
					let t53: R<1> = R([vaddq_u32(x1[0], x5[0])]);
					x1 = R([vbslq_u32(t52[0], t53[0], x1[0])]);
					t6 = R([vorrq_u32(t6[0], t52[0])]);
				}
				let t54: R<1> = R([vbicq_u32(vandq_u32(t24[0], live[0]), t6[0])]);
				if any(&t54) {
					let t55 = ix_on(t54, t10);
					let t56 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t55, 80);
					let t57 = t56 + splat64(632u64);
					x7 = lda_u32(t57, t54);
					let t58: R<2>;
					let t59 = bits(&t54);
					if t59.count_ones() <= 2 {
						let t60 = core::mem::transmute::<R<2>, [u32; 32]>(x6);
						let t61 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
						let mut t62 = [0u32; 32];
						let mut t63 = t59;
						while t63 != 0 {
							let j = t63.trailing_zeros() as usize;
							t63 &= t63 - 1;
							let t64 = i76770aa9d4fe605b(l, lid0, splat(u32::MAX), (t60[16 + j] as u64) << 32 | t60[j] as u64, t61[j]);
							let t65: u64 = t64;
							t62[j] = t65 as u32;
							t62[16 + j] = (t65 >> 32) as u32;
						}
						t58 = core::mem::transmute::<[u32; 32], R<2>>(t62);
					} else {
						t58 = ib078bf246a262a09(l, lid0, t54, x6, x7);
					}
					x8 = t58;
					let t66 = ix_on(t54, t10);
					let t67 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t66, 80);
					let t68: R<2>;
					let t69 = bits(&t54);
					if t69.count_ones() <= 2 {
						let mut t70 = [0u32; 32];
						let mut t71 = t69;
						while t71 != 0 {
							let j = t71.trailing_zeros() as usize;
							t71 &= t71 - 1;
							let t72 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							let t73: u64 = t72 as u64;
							t70[j] = t73 as u32;
							t70[16 + j] = (t73 >> 32) as u32;
						}
						t68 = core::mem::transmute::<[u32; 32], R<2>>(t70);
					} else {
						let t74: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
						let t75: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
						let t76 = cat_w(lo(t74), lo(t75));
						let t77 = splat64(x0b as usize as u64) + t76;
						let t78 = cat_w(lo(t77), hi(t77));
						t68 = ib7ea59d01a9d09cb(l, lid0, t54, t78, 0u32);
					}
					let t79: R<1>;
					let t80 = bits(&t54);
					if t80.count_ones() <= 2 {
						let t81 = core::mem::transmute::<R<2>, [u32; 32]>(t68);
						let t82 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
						let mut t83 = [0u32; 16];
						let mut t84 = t80;
						while t84 != 0 {
							let j = t84.trailing_zeros() as usize;
							t84 &= t84 - 1;
							let t85 = i87318ad3e22927be(l, lid0, splat(u32::MAX), ((t81[16 + j] as u64) << 32 | t81[j] as u64) as i64, t82[j]);
							t83[j] = t85;
						}
						t79 = core::mem::transmute::<[u32; 16], R<1>>(t83);
					} else {
						t79 = i3e5aa0d5c66006d2(l, lid0, t54, t68, x7);
					}
					let t86 = splat(4u32);
					let t87: R<1> = R([vmulq_u32(t86[0], t79[0])]);
					let t88: R<1> = R([t87[0]]);
					let t89 = x6 + cat_w(t88, Z1);
					let t90 = t67 + t89;
					x9 = lda_u32(t90, t54);
					let mut t91 = t54;
					loop {
						let t92: R<1> = R([vcneq_u32(x9[0], t0[0])]);
						t91 = R([vandq_u32(t91[0], t92[0])]);
						if !any(&t91) { break; }
						let t93 = ix_on(t91, t10);
						let t94 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t93, 80);
						let t95: R<1> = R([vaddq_u32(t94[0], x9[0])]);
						let t96 = splat(1u32);
						let t97: R<1> = R([vsubq_u32(t95[0], t96[0])]);
						let t98 = ix_on(t91, t1);
						let t99 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t98, 200);
						let t100: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
						let t101: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
						let t102 = cat_w(lo(t100), lo(t101));
						let t103 = splat64(x0b as usize as u64) + t102;
						let t104 = cat_w(lo(t103), hi(t103));
						let t105 = i9a376e827a92c760(l, lid0, t91, t104, t9.as_ptr() as *const u8, 0u32, t97, t99);
						let t106 = splat(0i32 as u32);
						let t107: R<1> = R([vceqq_u32(t105[0], t106[0])]);
						let t108: R<1> = R([vandq_u32(t91[0], t107[0])]);
						let mut t109: R<1> = t107;
						if any(&t108) {
							let t110 = ix_on(t108, t10);
							let t111 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t110, 80);
							let t112: R<1> = R([vaddq_u32(t111[0], x9[0])]);
							let t113: R<1> = R([vsubq_u32(t112[0], t96[0])]);
							let t114: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
							let t115: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
							let t116 = cat_w(lo(t114), lo(t115));
							let t117 = splat64(x0b as usize as u64) + t116;
							let t118 = cat_w(lo(t117), hi(t117));
							let t119 = i4288c11ed0003171(l, lid0, t108, t118, t9.as_ptr() as *const u8, 0u32, t113);
							let t120: R<1> = R([vmvnq_u32(t119[0])]);
							t109 = R([vbslq_u32(t108[0], t120[0], t109[0])]);
						}
						let t121: R<1> = R([vandq_u32(t91[0], t109[0])]);
						{
							let t122 = x1;
							x1 = R([vsubq_u32(x1[0], t121[0])]);
						}
						let t123: R<1> = R([vandq_u32(t91[0], live[0])]);
						if any(&t123) {
							let t124 = ix_on(t123, t10);
							let t125 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t124, 80);
							let t126: R<1> = R([vsubq_u32(x9[0], t96[0])]);
							let t127: R<1> = R([vmulq_u32(t86[0], t126[0])]);
							let t128: R<1> = R([t127[0]]);
							let t129 = x8 + cat_w(t128, Z1);
							let t130 = t125 + t129;
							let t131 = lda_u32(t130, t123);
							x9 = R([vbslq_u32(t123[0], t131[0], x9[0])]);
						}
					}
					t6 = R([vorrq_u32(t6[0], t54[0])]);
				}
			}
			let t132: R<1> = R([vbicq_u32(vandq_u32(t20[0], live[0]), t6[0])]);
			if any(&t132) {
				let t133 = ix_on(t132, t1);
				let t134 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t133, 200);
				let t135: R<1> = R([vcneq_u32(t134[0], t0[0])]);
				let t136: R<1> = R([vandq_u32(t132[0], t135[0])]);
				let mut t137: R<1> = t135;
				if any(&t136) {
					let t138: R<1>;
					let t139 = bits(&t136);
					if t139.count_ones() <= 2 {
						let t140 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
						let mut t141 = [0u32; 16];
						let mut t142 = t139;
						while t142 != 0 {
							let j = t142.trailing_zeros() as usize;
							t142 &= t142 - 1;
							let t143 = i97abe7a30354f859(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t140[j]);
							t141[j] = if t143 { u32::MAX } else { 0 };
						}
						t138 = core::mem::transmute::<[u32; 16], R<1>>(t141);
					} else {
						t138 = ifd59683f8bd56678(l, lid0, t136, x0b, x0i, x4);
					}
					let t144: R<1> = R([vmvnq_u32(t138[0])]);
					t137 = R([vbslq_u32(t136[0], t144[0], t137[0])]);
				}
				let t145: R<1> = R([vandq_u32(t132[0], t137[0])]);
				if any(&t145) {
					t6 = R([vorrq_u32(t6[0], t145[0])]);
				}
				let t146: R<1> = R([vbicq_u32(vandq_u32(t132[0], live[0]), t6[0])]);
				if any(&t146) {
					let t147 = ib3cb0ef6f1dad12a(l, lid0, t146, x0b, x0i, t9.as_ptr() as *const u8, 0u32);
					let t148: R<1> = R([vandq_u32(t146[0], t147[0])]);
					if any(&t148) {
						let t149 = ix_on(t148, t1);
						let t150 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t149, 200);
						let t151 = ix_on(t148, t1);
						let t152 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t151, 200);
						let t153: R<1> = R([vsubq_u32(t150[0], t152[0])]);
						let t154: R<1> = R([vaddq_u32(x1[0], t153[0])]);
						x1 = R([vbslq_u32(t148[0], t154[0], x1[0])]);
						t6 = R([vorrq_u32(t6[0], t148[0])]);
					}
					let t155: R<1> = R([vbicq_u32(vandq_u32(t146[0], live[0]), t6[0])]);
					if any(&t155) {
						let t156 = ix_on(t155, t1);
						let t157 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t156, 200);
						let t158: R<1> = R([vceqq_u32(t157[0], t0[0])]);
						let t159: R<1> = R([vandq_u32(t155[0], t158[0])]);
						if any(&t159) {
							let t160: R<1> = R([vaddq_u32(x1[0], x5[0])]);
							x1 = R([vbslq_u32(t159[0], t160[0], x1[0])]);
							t6 = R([vorrq_u32(t6[0], t159[0])]);
						}
						let t161: R<1> = R([vbicq_u32(vandq_u32(t155[0], live[0]), t6[0])]);
						if any(&t161) {
							x10 = t0;
							let mut t162 = t161;
							loop {
								let t163 = ix_on(t162, t1);
								let t164 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t163, 200);
								let t165: R<1> = R([vcltq_u32(x10[0], t164[0])]);
								let t166: R<1> = R([vandq_u32(t162[0], t165[0])]);
								let mut t167: R<1> = t165;
								if any(&t166) {
									let t168 = ix_on(t166, t10);
									let t169 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t168, 80);
									let t170: R<1> = R([vcltq_u32(x10[0], t169[0])]);
									t167 = R([vbslq_u32(t166[0], t170[0], t167[0])]);
								}
								let t171: R<1> = R([vandq_u32(t162[0], t167[0])]);
								let mut t172: R<1> = t167;
								if any(&t171) {
									let t173 = ix_on(t171, t10);
									let t174 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t173, 80);
									let t175: R<1> = R([x10[0]]);
									let t176 = t174 + cat_w(t175, Z1);
									let t177 = lda_u8(t176, t171);
									let t178: R<1>;
									let t179 = bits(&t171);
									if t179.count_ones() <= 2 {
										let t180 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
										let mut t181 = [0u32; 16];
										let mut t182 = t179;
										while t182 != 0 {
											let j = t182.trailing_zeros() as usize;
											t182 &= t182 - 1;
											let t183 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t180[j]);
											t181[j] = t183;
										}
										t178 = core::mem::transmute::<[u32; 16], R<1>>(t181);
									} else {
										let t184: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
										let t185: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
										let t186 = cat_w(lo(t184), lo(t185));
										let t187 = splat64(x0b as usize as u64) + t186;
										let t188 = cat_w(lo(t187), hi(t187));
										t178 = i046cb95311d890c8(l, lid0, t171, t188, x10);
									}
									let t189: R<1> = R([vceqq_u32(t177[0], t178[0])]);
									t172 = R([vbslq_u32(t171[0], t189[0], t172[0])]);
								}
								t162 = R([vandq_u32(t162[0], t172[0])]);
								if !any(&t162) { break; }
								let t190 = x10;
								x10 = R([vsubq_u32(x10[0], t162[0])]);
							}
							let t191 = ix_on(t161, t1);
							let t192 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t191, 200);
							let t193: R<1> = R([vceqq_u32(x10[0], t192[0])]);
							let t194: R<1> = R([vandq_u32(t161[0], t193[0])]);
							if any(&t194) {
								let t195 = ix_on(t194, t10);
								x11 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t195, 80);
								let t196 = ix_on(t194, t10);
								x12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t196, 80);
								let mut t197 = t194;
								loop {
									let t198: R<1> = R([vcltq_u32(x11[0], x12[0])]);
									t197 = R([vandq_u32(t197[0], t198[0])]);
									if !any(&t197) { break; }
									let t199: R<1> = R([vaddq_u32(x11[0], x12[0])]);
									x13 = R([vshlq_u32(t199[0], vdupq_n_s32(-1))]);
									let t200: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
									let t201: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
									let t202 = cat_w(lo(t200), lo(t201));
									let t203 = splat64(x0b as usize as u64) + t202;
									let t204 = cat_w(lo(t203), hi(t203));
									let t205 = i9a376e827a92c760(l, lid0, t197, t204, t9.as_ptr() as *const u8, 0u32, x13, x10);
									let t206 = splat(0i32 as u32);
									let t207: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t205[0]), vreinterpretq_s32_u32(t206[0]))]);
									let t208: R<1> = R([vandq_u32(t197[0], t207[0])]);
									{
										let t209 = splat(1u32);
										let t210: R<1> = R([vaddq_u32(x13[0], t209[0])]);
										x11 = R([vbslq_u32(t208[0], t210[0], x11[0])]);
									}
									let t211: R<1> = R([vbicq_u32(t197[0], t207[0])]);
									{
										x12 = R([vbslq_u32(t211[0], x13[0], x12[0])]);
									}
								}
								x14 = x11;
								let t212 = ix_on(t194, t10);
								x12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t212, 80);
								let mut t213 = t194;
								loop {
									let t214: R<1> = R([vcltq_u32(x11[0], x12[0])]);
									t213 = R([vandq_u32(t213[0], t214[0])]);
									if !any(&t213) { break; }
									let t215: R<1> = R([vaddq_u32(x11[0], x12[0])]);
									x15 = R([vshlq_u32(t215[0], vdupq_n_s32(-1))]);
									let t216: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
									let t217: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
									let t218 = cat_w(lo(t216), lo(t217));
									let t219 = splat64(x0b as usize as u64) + t218;
									let t220 = cat_w(lo(t219), hi(t219));
									let t221 = i9a376e827a92c760(l, lid0, t213, t220, t9.as_ptr() as *const u8, 0u32, x15, x10);
									let t222 = splat(0i32 as u32);
									let t223: R<1> = R([vcleq_s32(vreinterpretq_s32_u32(t221[0]), vreinterpretq_s32_u32(t222[0]))]);
									let t224: R<1> = R([vandq_u32(t213[0], t223[0])]);
									{
										let t225 = splat(1u32);
										let t226: R<1> = R([vaddq_u32(x15[0], t225[0])]);
										x11 = R([vbslq_u32(t224[0], t226[0], x11[0])]);
									}
									let t227: R<1> = R([vbicq_u32(t213[0], t223[0])]);
									{
										x12 = R([vbslq_u32(t227[0], x15[0], x12[0])]);
									}
								}
								let t228: R<1> = R([vsubq_u32(x11[0], x14[0])]);
								let t229: R<1> = R([vaddq_u32(x1[0], t228[0])]);
								x1 = R([vbslq_u32(t194[0], t229[0], x1[0])]);
								t6 = R([vorrq_u32(t6[0], t194[0])]);
							}
							let t230: R<1> = R([vbicq_u32(vandq_u32(t161[0], live[0]), t6[0])]);
							if any(&t230) {
								x16 = t4;
								x17 = 0u32;
								let t231: R<1>;
								let t232 = bits(&t230);
								if t232.count_ones() <= 2 {
									let mut t233 = [0u32; 16];
									let mut t234 = t232;
									while t234 != 0 {
										let j = t234.trailing_zeros() as usize;
										t234 &= t234 - 1;
										let t235: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t236 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t235);
										t233[j] = t236;
									}
									t231 = core::mem::transmute::<[u32; 16], R<1>>(t233);
								} else {
									t231 = i1d154bedb7f4de09(l, lid0, t230, t9.as_ptr() as *const u8, 0u32);
								}
								x18 = t231;
								let mut t237 = t230;
								loop {
									let t238 = splat(x17);
									let t239: R<1> = R([vcltq_u32(t238[0], x18[0])]);
									let t240: R<1> = R([vceqq_u32(x16[0], t4[0])]);
									let t241: R<1> = R([vandq_u32(t239[0], t240[0])]);
									t237 = R([vandq_u32(t237[0], t241[0])]);
									if !any(&t237) { break; }
									let mut t242 = Z1;
									let t243: R<2>;
									let t244 = bits(&t237);
									if t244.count_ones() <= 2 {
										let mut t245 = [0u32; 32];
										let mut t246 = t244;
										while t246 != 0 {
											let j = t246.trailing_zeros() as usize;
											t246 &= t246 - 1;
											let t247: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t248 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t247, x17);
											let t249: u64 = t248 as usize as u64;
											t245[j] = t249 as u32;
											t245[16 + j] = (t249 >> 32) as u32;
										}
										t243 = core::mem::transmute::<[u32; 32], R<2>>(t245);
									} else {
										t243 = i8c672693af5a6bcf(l, lid0, t237, t9.as_ptr() as *const u8, 0u32, x17);
									}
									x19 = t243;
									let t250 = addrs_w(x19, t237);
									let t251 = x19 + splat64(4u64);
									let t252: [usize; 16] = core::array::from_fn(|j| t250[j].wrapping_add(4u64 as u64 as usize));
									let t253 = ldj_u32(|j| (t252[j] as *const u8) as *const u8);
									let t254 = splat(2u32);
									let t255: R<1> = R([vceqq_u32(t253[0], t254[0])]);
									let t256: R<1> = R([vandq_u32(t237[0], t255[0])]);
									let mut t257: R<1> = t255;
									if any(&t256) {
										let t258 = x19 + splat64(0u64);
										let t259: [usize; 16] = core::array::from_fn(|j| t250[j].wrapping_add(0u64 as u64 as usize));
										let t260 = ldj_u32(|j| (t259[j] as *const u8) as *const u8);
										let t261 = ix_on(t256, t1);
										let t262 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t261, 200);
										let t263: R<1> = R([vcgeq_u32(t260[0], t262[0])]);
										t257 = R([vbslq_u32(t256[0], t263[0], t257[0])]);
									}
									x20 = t257;
									x21 = 0u32;
									let mut t264 = t237;
									loop {
										let t265 = ix_on(t264, t1);
										let t266 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t265, 200);
										let t267 = splat(x21);
										let t268: R<1> = R([vcltq_u32(t267[0], t266[0])]);
										let t269: R<1> = R([vandq_u32(t268[0], x20[0])]);
										t264 = R([vandq_u32(t264[0], t269[0])]);
										if !any(&t264) { break; }
										let t270: R<1>;
										let t271 = bits(&t264);
										if t271.count_ones() <= 2 {
											let t272 = core::mem::transmute::<R<2>, [u32; 32]>(x19);
											let mut t273 = [0u32; 16];
											let mut t274 = t271;
											while t274 != 0 {
												let j = t274.trailing_zeros() as usize;
												t274 &= t274 - 1;
												let t275 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t272[16 + j] as u64) << 32 | t272[j] as u64) as usize as *const u8, x21);
												t273[j] = t275;
											}
											t270 = core::mem::transmute::<[u32; 16], R<1>>(t273);
										} else {
											let t276 = splat(x21);
											t270 = i71630803d8011a34(l, lid0, t264, x19, t276);
										}
										let t277: R<1>;
										let t278 = bits(&t264);
										if t278.count_ones() <= 2 {
											let mut t279 = [0u32; 16];
											let mut t280 = t278;
											while t280 != 0 {
												let j = t280.trailing_zeros() as usize;
												t280 &= t280 - 1;
												let t281 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x21);
												t279[j] = t281;
											}
											t277 = core::mem::transmute::<[u32; 16], R<1>>(t279);
										} else {
											let t282: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
											let t283: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
											let t284 = cat_w(lo(t282), lo(t283));
											let t285 = splat64(x0b as usize as u64) + t284;
											let t286 = cat_w(lo(t285), hi(t285));
											let t287 = splat(x21);
											t277 = i046cb95311d890c8(l, lid0, t264, t286, t287);
										}
										let t288: R<1> = R([vceqq_u32(t270[0], t277[0])]);
										x20 = R([vbslq_u32(t264[0], t288[0], x20[0])]);
										let t289: R<1> = R([vandq_u32(t264[0], live[0])]);
										let t290 = x21;
										x21 = x21.wrapping_add(1u32);
									}
									let t291: R<1> = R([vmvnq_u32(x20[0])]);
									let t292: R<1> = R([vandq_u32(t237[0], t291[0])]);
									if any(&t292) {
										t242 = R([vorrq_u32(t242[0], t292[0])]);
									}
									let t293: R<1> = R([vbicq_u32(vandq_u32(t237[0], live[0]), t242[0])]);
									if any(&t293) {
										let t294: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
										let t295: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
										let t296 = cat_w(lo(t294), lo(t295));
										let t297 = splat64(x0b as usize as u64) + t296;
										let t298 = cat_w(lo(t297), hi(t297));
										i41a301ed77b7a40d(l, lid0, t293, t298, x19);
										let t299 = ix_on(t293, t1);
										let t300 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t299, 200);
										let t301 = ix_on(t293, t1);
										let t302 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t301, 200);
										let t303: R<1> = R([vsubq_u32(t300[0], t302[0])]);
										x16 = R([vbslq_u32(t293[0], t303[0], x16[0])]);
									}
									let t304: R<1> = R([vandq_u32(t237[0], live[0])]);
									let t305 = x17;
									x17 = x17.wrapping_add(1u32);
								}
								let t306: R<1> = R([vceqq_u32(x16[0], t4[0])]);
								let t307: R<1> = R([vandq_u32(t230[0], t306[0])]);
								let mut t308: R<1> = t306;
								if any(&t307) {
									let t309 = ix_on(t307, t1);
									let t310 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t309, 200);
									let t311 = splat(1u32);
									let t312: R<1> = R([vceqq_u32(t310[0], t311[0])]);
									t308 = R([vbslq_u32(t307[0], t312[0], t308[0])]);
								}
								let t313: R<1> = R([vandq_u32(t230[0], t308[0])]);
								let mut t314: R<1> = t308;
								if any(&t313) {
									let t315 = ix_on(t313, t10);
									let t316 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t315, 80);
									let t317 = ne64(t316, splat64(0u64));
									t314 = R([vbslq_u32(t313[0], t317[0], t314[0])]);
								}
								let t318: R<1> = R([vandq_u32(t230[0], t314[0])]);
								let mut t319: R<1> = t314;
								if any(&t318) {
									let t320 = ix_on(t318, t10);
									let t321 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t320, 80);
									let t322 = splat(2u32);
									let t323: R<1> = R([vcneq_u32(t321[0], t322[0])]);
									t319 = R([vbslq_u32(t318[0], t323[0], t319[0])]);
								}
								let t324: R<1> = R([vandq_u32(t230[0], t319[0])]);
								if any(&t324) {
									let t325 = ix_on(t324, t10);
									let t326 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t325, 80);
									let t327: R<1>;
									let t328 = bits(&t324);
									if t328.count_ones() <= 2 {
										let mut t329 = [0u32; 16];
										let mut t330 = t328;
										while t330 != 0 {
											let j = t330.trailing_zeros() as usize;
											t330 &= t330 - 1;
											let t331 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
											t329[j] = t331;
										}
										t327 = core::mem::transmute::<[u32; 16], R<1>>(t329);
									} else {
										let t332: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
										let t333: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
										let t334 = cat_w(lo(t332), lo(t333));
										let t335 = splat64(x0b as usize as u64) + t334;
										let t336 = cat_w(lo(t335), hi(t335));
										t327 = i046cb95311d890c8(l, lid0, t324, t336, t0);
									}
									let t337: R<2>;
									let t338 = bits(&t324);
									if t338.count_ones() <= 2 {
										let t339 = core::mem::transmute::<R<2>, [u32; 32]>(t326);
										let t340 = core::mem::transmute::<R<1>, [u32; 16]>(t327);
										let mut t341 = [0u32; 32];
										let mut t342 = t338;
										while t342 != 0 {
											let j = t342.trailing_zeros() as usize;
											t342 &= t342 - 1;
											let t343 = i82c196956b6d4d35(l, lid0, splat(u32::MAX), ((t339[16 + j] as u64) << 32 | t339[j] as u64) as usize as *const u8, t340[j]);
											let t344: u64 = t343 as usize as u64;
											t341[j] = t344 as u32;
											t341[16 + j] = (t344 >> 32) as u32;
										}
										t337 = core::mem::transmute::<[u32; 32], R<2>>(t341);
									} else {
										t337 = i227c51ba3514b5aa(l, lid0, t324, t326, t327);
									}
									x22 = t337;
									let t345 = addrs_w(x22, t324);
									let t346 = ne64(x22, splat64(0u64));
									let t347: R<1> = R([vandq_u32(t324[0], t346[0])]);
									if any(&t347) {
										let t348: R<2>;
										let t349 = bits(&t347);
										if t349.count_ones() <= 2 {
											let mut t350 = [0u32; 32];
											let mut t351 = t349;
											while t351 != 0 {
												let j = t351.trailing_zeros() as usize;
												t351 &= t351 - 1;
												let t352 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
												let t353: u64 = t352 as u64;
												t350[j] = t353 as u32;
												t350[16 + j] = (t353 >> 32) as u32;
											}
											t348 = core::mem::transmute::<[u32; 32], R<2>>(t350);
										} else {
											let t354: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
											let t355: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
											let t356 = cat_w(lo(t354), lo(t355));
											let t357 = splat64(x0b as usize as u64) + t356;
											let t358 = cat_w(lo(t357), hi(t357));
											t348 = ib7ea59d01a9d09cb(l, lid0, t347, t358, 0u32);
										}
										let t359 = icba029c2629288b7(l, lid0, t347, x22, t348);
										let t360 = ix_on(t347, t10);
										let t361 = ld_u32((t359.as_ptr() as *const u8) as *const u8, t360, 8);
										x23_0 = R([vbslq_u32(t347[0], t361[0], x23_0[0])]);
										let t362 = ix_on(t347, t10);
										let t363 = ld_u32((t359.as_ptr() as *const u8).wrapping_add(4) as *const u8, t362, 8);
										x23_4 = R([vbslq_u32(t347[0], t363[0], x23_4[0])]);
										let t364: R<1> = R([vsubq_u32(x23_4[0], x23_0[0])]);
										x16 = R([vbslq_u32(t347[0], t364[0], x16[0])]);
									}
								}
								x24 = 0u32;
								let t365: R<1>;
								let t366 = bits(&t230);
								if t366.count_ones() <= 2 {
									let mut t367 = [0u32; 16];
									let mut t368 = t366;
									while t368 != 0 {
										let j = t368.trailing_zeros() as usize;
										t368 &= t368 - 1;
										let t369: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t370 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t369);
										t367[j] = t370;
									}
									t365 = core::mem::transmute::<[u32; 16], R<1>>(t367);
								} else {
									t365 = i1d154bedb7f4de09(l, lid0, t230, t9.as_ptr() as *const u8, 0u32);
								}
								x25 = t365;
								let mut t371 = t230;
								loop {
									let t372 = splat(x24);
									let t373: R<1> = R([vcltq_u32(t372[0], x25[0])]);
									let t374: R<1> = R([vceqq_u32(x16[0], t4[0])]);
									let t375: R<1> = R([vandq_u32(t373[0], t374[0])]);
									t371 = R([vandq_u32(t371[0], t375[0])]);
									if !any(&t371) { break; }
									let mut t376 = Z1;
									let t377: R<2>;
									let t378 = bits(&t371);
									if t378.count_ones() <= 2 {
										let mut t379 = [0u32; 32];
										let mut t380 = t378;
										while t380 != 0 {
											let j = t380.trailing_zeros() as usize;
											t380 &= t380 - 1;
											let t381: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t382 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t381, x24);
											let t383: u64 = t382 as usize as u64;
											t379[j] = t383 as u32;
											t379[16 + j] = (t383 >> 32) as u32;
										}
										t377 = core::mem::transmute::<[u32; 32], R<2>>(t379);
									} else {
										t377 = i8c672693af5a6bcf(l, lid0, t371, t9.as_ptr() as *const u8, 0u32, x24);
									}
									x26 = t377;
									let t384 = addrs_w(x26, t371);
									let t385 = x26 + splat64(4u64);
									let t386: [usize; 16] = core::array::from_fn(|j| t384[j].wrapping_add(4u64 as u64 as usize));
									let t387 = ldj_u32(|j| (t386[j] as *const u8) as *const u8);
									let t388: R<1> = R([vceqq_u32(t387[0], t0[0])]);
									let t389: R<1> = R([vandq_u32(t371[0], t388[0])]);
									let mut t390: R<1> = t388;
									if any(&t389) {
										let t391 = x26 + splat64(0u64);
										let t392: [usize; 16] = core::array::from_fn(|j| t384[j].wrapping_add(0u64 as u64 as usize));
										let t393 = ldj_u32(|j| (t392[j] as *const u8) as *const u8);
										let t394 = ix_on(t389, t1);
										let t395 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t394, 200);
										let t396: R<1> = R([vceqq_u32(t393[0], t395[0])]);
										t390 = R([vbslq_u32(t389[0], t396[0], t390[0])]);
									}
									x27 = t390;
									x28 = 0u32;
									let mut t397 = t371;
									loop {
										let t398 = ix_on(t397, t1);
										let t399 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t398, 200);
										let t400 = splat(x28);
										let t401: R<1> = R([vcltq_u32(t400[0], t399[0])]);
										let t402: R<1> = R([vandq_u32(t401[0], x27[0])]);
										t397 = R([vandq_u32(t397[0], t402[0])]);
										if !any(&t397) { break; }
										let t403: R<1>;
										let t404 = bits(&t397);
										if t404.count_ones() <= 2 {
											let t405 = core::mem::transmute::<R<2>, [u32; 32]>(x26);
											let mut t406 = [0u32; 16];
											let mut t407 = t404;
											while t407 != 0 {
												let j = t407.trailing_zeros() as usize;
												t407 &= t407 - 1;
												let t408 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t405[16 + j] as u64) << 32 | t405[j] as u64) as usize as *const u8, x28);
												t406[j] = t408;
											}
											t403 = core::mem::transmute::<[u32; 16], R<1>>(t406);
										} else {
											let t409 = splat(x28);
											t403 = i71630803d8011a34(l, lid0, t397, x26, t409);
										}
										let t410: R<1>;
										let t411 = bits(&t397);
										if t411.count_ones() <= 2 {
											let mut t412 = [0u32; 16];
											let mut t413 = t411;
											while t413 != 0 {
												let j = t413.trailing_zeros() as usize;
												t413 &= t413 - 1;
												let t414 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x28);
												t412[j] = t414;
											}
											t410 = core::mem::transmute::<[u32; 16], R<1>>(t412);
										} else {
											let t415: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
											let t416: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
											let t417 = cat_w(lo(t415), lo(t416));
											let t418 = splat64(x0b as usize as u64) + t417;
											let t419 = cat_w(lo(t418), hi(t418));
											let t420 = splat(x28);
											t410 = i046cb95311d890c8(l, lid0, t397, t419, t420);
										}
										let t421: R<1> = R([vceqq_u32(t403[0], t410[0])]);
										x27 = R([vbslq_u32(t397[0], t421[0], x27[0])]);
										let t422: R<1> = R([vandq_u32(t397[0], live[0])]);
										let t423 = x28;
										x28 = x28.wrapping_add(1u32);
									}
									let t424: R<1> = R([vmvnq_u32(x27[0])]);
									let t425: R<1> = R([vandq_u32(t371[0], t424[0])]);
									if any(&t425) {
										t376 = R([vorrq_u32(t376[0], t425[0])]);
									}
									let t426: R<1> = R([vbicq_u32(vandq_u32(t371[0], live[0]), t376[0])]);
									if any(&t426) {
										x29 = splat64(2611923443488327891u64);
										x30 = 0u32;
										let mut t427 = t426;
										loop {
											let t428 = ix_on(t427, t1);
											let t429 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t428, 200);
											let t430 = splat(x30);
											let t431: R<1> = R([vcltq_u32(t430[0], t429[0])]);
											t427 = R([vandq_u32(t427[0], t431[0])]);
											if !any(&t427) { break; }
											let t432 = ix_on(t427, t10);
											let t433 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t432, 80);
											let t434: R<2>;
											let t435 = bits(&t427);
											if t435.count_ones() <= 2 {
												let mut t436 = [0u32; 32];
												let mut t437 = t435;
												while t437 != 0 {
													let j = t437.trailing_zeros() as usize;
													t437 &= t437 - 1;
													let t438 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x30);
													let t439: u64 = t438 as u64;
													t436[j] = t439 as u32;
													t436[16 + j] = (t439 >> 32) as u32;
												}
												t434 = core::mem::transmute::<[u32; 32], R<2>>(t436);
											} else {
												let t440: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
												let t441: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
												let t442 = cat_w(lo(t440), lo(t441));
												let t443 = splat64(x0b as usize as u64) + t442;
												let t444 = cat_w(lo(t443), hi(t443));
												t434 = ib7ea59d01a9d09cb(l, lid0, t427, t444, x30);
											}
											let t445: R<2>;
											let t446 = bits(&t427);
											if t446.count_ones() <= 2 {
												let t447 = core::mem::transmute::<R<2>, [u32; 32]>(t433);
												let t448 = core::mem::transmute::<R<2>, [u32; 32]>(x29);
												let t449 = core::mem::transmute::<R<2>, [u32; 32]>(t434);
												let mut t450 = [0u32; 32];
												let mut t451 = t446;
												while t451 != 0 {
													let j = t451.trailing_zeros() as usize;
													t451 &= t451 - 1;
													let t452 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), ((t447[16 + j] as u64) << 32 | t447[j] as u64) as usize as *const u8, 0u32, (t448[16 + j] as u64) << 32 | t448[j] as u64, (t449[16 + j] as u64) << 32 | t449[j] as u64);
													let t453: u64 = t452;
													t450[j] = t453 as u32;
													t450[16 + j] = (t453 >> 32) as u32;
												}
												t445 = core::mem::transmute::<[u32; 32], R<2>>(t450);
											} else {
												t445 = i9746db4fcee249a6(l, lid0, t427, t433, 0u32, x29, t434);
											}
											x29 = R(core::array::from_fn(|r| vbslq_u32(t427[0], t445[r], x29[r])));
											let t454: R<1> = R([vandq_u32(t427[0], live[0])]);
											let t455 = x30;
											x30 = x30.wrapping_add(1u32);
										}
										let t456 = ix_on(t426, t10);
										let t457 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t456, 80);
										let t458: R<2>;
										let t459 = bits(&t426);
										if t459.count_ones() <= 2 {
											let t460 = core::mem::transmute::<R<2>, [u32; 32]>(t457);
											let t461 = core::mem::transmute::<R<2>, [u32; 32]>(x29);
											let mut t462 = [0u32; 32];
											let mut t463 = t459;
											while t463 != 0 {
												let j = t463.trailing_zeros() as usize;
												t463 &= t463 - 1;
												let t464 = i3d892b08e7df27b8(l, lid0, splat(u32::MAX), ((t460[16 + j] as u64) << 32 | t460[j] as u64) as usize as *const u8, 0u32, x24, (t461[16 + j] as u64) << 32 | t461[j] as u64);
												let t465: u64 = t464;
												t462[j] = t465 as u32;
												t462[16 + j] = (t465 >> 32) as u32;
											}
											t458 = core::mem::transmute::<[u32; 32], R<2>>(t462);
										} else {
											t458 = ic27d7adb93d375ca(l, lid0, t426, t457, 0u32, x24, x29);
										}
										let t466: R<1> = R([t458[0]]);
										x16 = R([vbslq_u32(t426[0], t466[0], x16[0])]);
									}
									let t467: R<1> = R([vandq_u32(t371[0], live[0])]);
									let t468 = x24;
									x24 = x24.wrapping_add(1u32);
								}
								let t469: R<1> = R([vceqq_u32(x16[0], t4[0])]);
								let mut t470 = Z1;
								let t471: R<1> = R([vandq_u32(t230[0], t469[0])]);
								let t472: R<1> = R([vbicq_u32(t230[0], t469[0])]);
								{
									t470 = R([vbslq_u32(t471[0], x5[0], t470[0])]);
								}
								{
									t470 = R([vbslq_u32(t472[0], x16[0], t470[0])]);
								}
								let t473: R<1> = R([vaddq_u32(x1[0], t470[0])]);
								x1 = R([vbslq_u32(t230[0], t473[0], x1[0])]);
							}
						}
					}
				}
			}
		}
		let t474: R<1> = R([vandq_u32(t3[0], live[0])]);
	}
	res = x1;
	return res;
}

/// `wv_xknown`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i15ad8600c0a066a8(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: u32) -> R<1> {
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(x2);
	x3 = i76407ef7fb0397e1(l, lid0, live, x1, t0);
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	let t3 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 120);
	let t4: R<1> = R([x3[0]]);
	let t5 = t3 + cat_w(t4, Z1);
	x4 = lda_u32(t5, live);
	let t6 = splat(1u32);
	let t7: R<1> = R([vceqq_u32(x4[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	if any(&t8) {
		let t9: R<1>;
		let t10 = bits(&t8);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 16];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i67e485777fad1ad7(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), x2);
				t11[j] = vgetq_lane_u32::<0>(t13[0]);
			}
			t9 = core::mem::transmute::<[u32; 16], R<1>>(t11);
		} else {
			t9 = i4775d4214f1b6c33(l, lid0, t8, x0b, x0i, x2);
		}
		let t14 = splat(4294967295u32);
		let t15: R<1> = R([vcneq_u32(t9[0], t14[0])]);
		res = R([vbslq_u32(t8[0], t15[0], res[0])]);
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t16 = splat(2u32);
		let t17: R<1> = R([vceqq_u32(x4[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		let mut t19: R<1> = t17;
		if any(&t18) {
			let t20 = ix_on(t18, t1);
			let t21 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 120);
			let t22 = splat(4u32);
			let t23: R<1> = R([vaddq_u32(x3[0], t22[0])]);
			let t24: R<1> = R([t23[0]]);
			let t25 = t21 + cat_w(t24, Z1);
			let t26 = lda_u32(t25, t18);
			let t27 = splat(255u32);
			let t28: R<1> = R([vandq_u32(t26[0], t27[0])]);
			let t29 = ix_on(t18, t1);
			let t30 = ld_u32(x0b.wrapping_add(96u64 as usize) as *const u8, t29, 120);
			let t31: R<1> = R([vceqq_u32(t28[0], t30[0])]);
			t19 = R([vbslq_u32(t18[0], t31[0], t19[0])]);
		}
		let t32: R<1> = R([vandq_u32(live[0], t19[0])]);
		{
			let t33 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t32[0], t33[0], res[0])]);
			live = R([vbicq_u32(live[0], t32[0])]);
		}
		if any(&live) {
			let t34 = ix_on(live, t1);
			let t35 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t34, 120);
			let t36: R<1>;
			let t37 = bits(&live);
			if t37.count_ones() <= 2 {
				let t38 = core::mem::transmute::<R<2>, [u32; 32]>(t35);
				let t39 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut t40 = [0u32; 16];
				let mut t41 = t37;
				while t41 != 0 {
					let j = t41.trailing_zeros() as usize;
					t41 &= t41 - 1;
					let t42 = id042711a209e12bd(l, lid0, splat(u32::MAX), ((t38[16 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8, t39[j]);
					t40[j] = if t42 { u32::MAX } else { 0 };
				}
				t36 = core::mem::transmute::<[u32; 16], R<1>>(t40);
			} else {
				t36 = i8923314ba697ade8(l, lid0, live, t35, x3);
			}
			res = R([vbslq_u32(live[0], t36[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `delta_sort_start`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i15b47feaab53df79(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add((x1 as u64) as usize) as *mut u32).write_unaligned(64u32);
	(x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
}

/// `ch_reads_none`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i15b9cca403967a14(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let t0 = i33c18fc931fb820f(l, lid0, live, x0, 29u32);
	let mut t1: bool = x1 == t0;
	if !t1 {
		let t2 = i33c18fc931fb820f(l, lid0, live, x0, 30u32);
		t1 = x1 == t2;
	}
	res = t1;
	return res;
}

/// `names_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i15e70bee7a428087(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [[u8; 56]; 16] {
	let mut x3 = [[0u8; 56]; 16];
	let mut x2 = Z1;
	let mut live = k;
	let mut res: [[u8; 56]; 16] = [[0u8; 56]; 16];
	if !any(&live) { return res; }
	let t0 = splat64(x0 as usize as u64);
	x2 = i35bdedd5006cfd63(l, lid0, live, t0, x1);
	let t1 = splat64(x0 as usize as u64);
	let t2 = id61a2bf01e4b8082(l, lid0, live, t1, x1);
	let t3 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t3[j] != 0 { core::ptr::copy(((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *mut u8, 24); } }
	let t4 = splat(41u32);
	let t5: R<1> = R([vceqq_u32(x2[0], t4[0])]);
	let t6 = splat(42u32);
	let t7: R<1> = R([vceqq_u32(x2[0], t6[0])]);
	let t8: R<1> = R([vorrq_u32(t5[0], t7[0])]);
	let t9: R<1> = R([vshrq_n_u32::<31>(t8[0])]);
	let t10 = iota(0u32);
	let t11 = words1(t10);
	stj_u8(live, t9, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(49u64 as usize) as *mut u8).add(t11[j] as usize * 56));
	let t12 = ix_on(live, t10);
	let t13 = ld_u8((x3.as_mut_ptr() as *const u8).wrapping_add(49u64 as usize) as *const u8, t12, 56);
	let t14: R<1> = R([vtstq_u32(t13[0], t13[0])]);
	let t15: R<1> = R([vbicq_u32(live[0], t14[0])]);
	let mut t16: R<1> = t14;
	if any(&t15) {
		let t17 = splat(51u32);
		let t18: R<1> = R([vcgeq_u32(x2[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(t15[0], t18[0])]);
		let mut t20: R<1> = t18;
		if any(&t19) {
			let t21: R<1>;
			let t22 = bits(&t19);
			if t22.count_ones() <= 2 {
				let t23 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t24 = [0u32; 16];
				let mut t25 = t22;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = ia0ae08ff58b733a9(l, lid0, splat(u32::MAX), x0, t23[j]);
					t24[j] = vgetq_lane_u32::<0>(t26[0]);
				}
				t21 = core::mem::transmute::<[u32; 16], R<1>>(t24);
			} else {
				t21 = ia608377546c19acd(l, lid0, t19, x0, x1);
			}
			t20 = R([vbslq_u32(t19[0], t21[0], t20[0])]);
		}
		t16 = R([vbslq_u32(t15[0], t20[0], t16[0])]);
	}
	let t27: R<1> = R([vshrq_n_u32::<31>(t16[0])]);
	let t28 = words1(t10);
	stj_u8(live, t27, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t28[j] as usize * 56));
	let t29 = splat64(x0 as usize as u64);
	let t30: R<1> = R([vmulq_u32(t10[0], vdupq_n_u32(56))]);
	let t31: R<1> = R([vmulhiq_u32(t10[0], vdupq_n_u32(56))]);
	let t32 = cat_w(lo(t30), lo(t31));
	let t33 = splat64((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t32;
	let t34 = cat_w(lo(t33), hi(t33));
	let t35 = i3a9f004332962551(l, lid0, live, t29, x1, t34);
	let t36: R<1> = R([vshrq_n_u32::<31>(t35[0])]);
	let t37 = words1(t10);
	stj_u8(live, t36, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(50u64 as usize) as *mut u8).add(t37[j] as usize * 56));
	for j in 0..16 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *const [u8; 56]).read_unaligned(); } }
	return res;
}

/// `wv_px_chain`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i15fcd1a59d87bbe6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(520usize) as *const u32).read_unaligned();
	let t0: u32;
	if ((x1) < (x2)) {
		t0 = if0fc942ef121545b(l, lid0, live, x0, 520u32, x1);
	} else {
		t0 = if0fc942ef121545b(l, lid0, live, x0, 528u32, x1.wrapping_sub(x2));
	}
	res = t0;
	return res;
}

/// `wv_room_value`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i161679ae21517bdb(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(384u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = x0 + cat_w(t4, Z1);
	res = lda_u64(t5, live);
	return res;
}

/// `ukl_tg_exclusive_sum_u64`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i16636c0fa9e87949(l: &Launch, lid0: u32, x0: R<2>, x1: u32, x2: u32, arg8_x3: *const u8) -> [[u8; 16]; 16] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14_8: u64 = 0;
	let [mut x7, mut x9, mut x14_0] = [Z2; 3];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 16]; 16] = [[0u8; 16]; 16];
	x4 = x1 & 15u32;
	x5 = x1 >> 4;
	x6 = x2.checked_div(16u32).unwrap_or(0);
	x7 = x0;
	x8 = 1u32;
	loop {
		if !(x8 < 16u32) { break; }
		x9 = i72b9daacfd9152c7(l, lid0, x7, x8);
		if ((x4) as u64 + 15) < ((x8) as u64) {
		} else if (((x4) as u64 + 15) <= u32::MAX as u64 && ((x4) as u64) >= ((x8) as u64)) {
			x7 = x7 + x9;
		} else {
			let t0 = iota(x4);
			let t1 = splat(x8);
			let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
			let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
			{
				let t4 = x7 + x9;
				x7 = R(core::array::from_fn(|r| vbslq_u32(t3[0], t4[r], x7[r])));
			}
		}
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	if (((x4) as u64 + 15) <= u32::MAX as u64 && (((15u32) as u64) < ((x4) as u64) || ((15u32) as u64) > ((x4) as u64 + 15))) {
	} else {
		let t5 = iota(x4);
		let t6 = splat(15u32);
		let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
		let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
		{
			let t9: R<1> = R([x7[0]]);
			let t10 = bits(&t8);
			if t10 != 0 {
			    let j = 31 - t10.leading_zeros() as usize;
			    (arg8_x3.wrapping_add((2u32.wrapping_mul(x5) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t9)[j]);
			}
			let t11 = shr64(x7, 32u64 as u32);
			let t12: R<1> = R([t11[0]]);
			let t13 = bits(&t8);
			if t13 != 0 {
			    let j = 31 - t13.leading_zeros() as usize;
			    (arg8_x3.wrapping_add((2u32.wrapping_mul(x5).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t12)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x10 = 0u64;
	x11 = 0u64;
	x12 = 0u32;
	loop {
		if !(x12 < x6) { break; }
		x13 = ((arg8_x3.wrapping_add((2u32.wrapping_mul(x12).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8_x3.wrapping_add((2u32.wrapping_mul(x12) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
		let t14: u64;
		if ((x12) < (x5)) {
			t14 = x13;
		} else {
			t14 = 0u64;
		}
		x10 = x10.wrapping_add(t14);
		x11 = x11.wrapping_add(x13);
		let t15 = x12;
		x12 = x12.wrapping_add(1u32);
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	let t16 = splat64(x10) + x7;
	x14_0 = t16 - x0;
	x14_8 = x11;
	let mut t17 = [[0u8; 16]; 16];
	let t18 = core::mem::transmute::<R<2>, [u32; 32]>(x14_0);
	for j in 0..16 { (t17[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t18[16 + j] as u64) << 32 | t18[j] as u64); (t17[j].as_mut_ptr().add(8) as *mut u64).write_unaligned(x14_8); }
	for j in 0..16 { { res[j] = (((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `member_kill`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i16d7575f0738669f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: *const u8, x2: R<1>) -> R<1> {
    let a0: bool = (x1.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x1.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a3: u32 = (x1.wrapping_add(52usize) as *const u32).read_unaligned();
    let a4: u32 = (x1.wrapping_add(56usize) as *const u32).read_unaligned();
	let mut x3 = [[0u8; 200]; 16];
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if !(a0) {
		let t0 = ie713fe6cb41d6eb5(l, lid0, live, a1);
		let t1 = splat(t0);
		let t2: R<1> = R([vaddq_u32(t1[0], x2[0])]);
		let t3 = splat64(a1 as usize as u64);
		let t4 = splat(1u32);
		let t5 = ifcc406ae282bdf4e(l, lid0, live, t3, t2, t4);
		res = R([t5[0]]);
		return res;
	}
	let t6 = splat64(a2 as usize as u64);
	let t7 = i2af5ae17bf97d19d(l, lid0, live, t6, x2);
	let t8: R<1> = R([vmvnq_u32(t7[0])]);
	let t9: R<1> = R([vbicq_u32(live[0], t8[0])]);
	let mut t10: R<1> = t8;
	if any(&t9) {
		let t11: R<1>;
		let t12 = bits(&t9);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t14 = [0u32; 16];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ia71573b6ad53452b(l, lid0, splat(u32::MAX), a2, t13[j]);
				t14[j] = t16 as u32;
			}
			t11 = core::mem::transmute::<[u32; 16], R<1>>(t14);
		} else {
			t11 = i04388703f7e34912(l, lid0, t9, t6, x2);
		}
		let t17 = splat(0i32 as u32);
		let t18: R<1> = R([vcgeq_s32(vreinterpretq_s32_u32(t11[0]), vreinterpretq_s32_u32(t17[0]))]);
		t10 = R([vbslq_u32(t9[0], t18[0], t10[0])]);
	}
	let t19: R<1> = R([vandq_u32(live[0], t10[0])]);
	{
		let t20 = splat(4294967295u32);
		res = R([vbslq_u32(t19[0], t20[0], res[0])]);
		live = R([vbicq_u32(live[0], t19[0])]);
	}
	if any(&live) {
		let t21 = splat(a3);
		let t22 = splat(a4);
		let t23 = i3adde24757dddff6(l, lid0, live, x0, t21, t6, x2, t22);
		let t24 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t24[j] != 0 { core::ptr::copy(((t23.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
		x4 = i22b83cefbc4407b8(l, lid0, live, x3.as_mut_ptr() as *const u8, 0u32);
		let mut t25 = live;
		loop {
			let t26 = splat(4294967295u32);
			let t27: R<1> = R([vcneq_u32(x4[0], t26[0])]);
			t25 = R([vandq_u32(t25[0], t27[0])]);
			if !any(&t25) { break; }
			x5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x6 = 0u32;
			let mut t28 = t25;
			loop {
				let t29: R<1> = R([vandq_u32(vdupq_n_u32(if x6 < a4 { u32::MAX } else { 0 }), x5[0])]);
				t28 = R([vandq_u32(t28[0], t29[0])]);
				if !any(&t28) { break; }
				let t30 = splat(x6);
				let t31 = if6376ba454eaeba6(l, lid0, t28, (x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize), 0u32, x4, t30);
				let t32: R<2>;
				let t33 = bits(&t28);
				if t33.count_ones() <= 2 {
					let t34 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t35 = [0u32; 32];
					let mut t36 = t33;
					while t36 != 0 {
						let j = t36.trailing_zeros() as usize;
						t36 &= t36 - 1;
						let t37 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), a2, t34[j], x6);
						let t38: u64 = t37 as u64;
						t35[j] = t38 as u32;
						t35[16 + j] = (t38 >> 32) as u32;
					}
					t32 = core::mem::transmute::<[u32; 32], R<2>>(t35);
				} else {
					let t39 = splat(x6);
					t32 = ida10d64194e4ab8c(l, lid0, t28, t6, x2, t39);
				}
				let t40 = eq64(t31, t32);
				x5 = R([vbslq_u32(t28[0], t40[0], x5[0])]);
				let t41: R<1> = R([vandq_u32(t28[0], live[0])]);
				let t42 = x6;
				x6 = x6.wrapping_add(1u32);
			}
			let t43: R<1> = R([vandq_u32(t25[0], x5[0])]);
			{
				res = R([vbslq_u32(t43[0], x4[0], res[0])]);
				live = R([vbicq_u32(live[0], t43[0])]);
			}
			let t44: R<1> = R([vandq_u32(t25[0], live[0])]);
			x4 = i22b83cefbc4407b8(l, lid0, t44, x3.as_mut_ptr() as *const u8, 0u32);
			t25 = R([vandq_u32(t25[0], live[0])]);
		}
		if any(&live) {
			let t45 = splat(4294967295u32);
			res = R([vbslq_u32(live[0], t45[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `ukl_tg_exclusive_max`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i16fe01d6e29a032a(l: &Launch, lid0: u32, x0: R<1>, x1: u32, x2: u32, arg8: *const u8) -> [[u8; 8]; 16] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15_4: u32 = 0;
	let [mut x7, mut x9, mut x10, mut x15_0] = [Z1; 4];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 8]; 16] = [[0u8; 8]; 16];
	x4 = x1 & 15u32;
	x5 = x1 >> 4;
	x6 = x2.checked_div(16u32).unwrap_or(0);
	x7 = x0;
	x8 = 1u32;
	loop {
		if !(x8 < 16u32) { break; }
		x9 = icf257d22f1f2ed3a(l, lid0, splat(u32::MAX), x7, x8);
		let t0: R<1> = R([vcgtq_u32(x9[0], x7[0])]);
		let t1 = iota(x4);
		let t2 = splat(x8);
		let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(t3[0], t0[0])]);
		{
			x7 = R([vbslq_u32(t4[0], x9[0], x7[0])]);
		}
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	x10 = icf257d22f1f2ed3a(l, lid0, splat(u32::MAX), x7, 1u32);
	if (((x4) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 15))) {
	} else {
		let t5 = iota(x4);
		let t6 = Z1;
		let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
		let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
		{
			x10 = R([vbslq_u32(t8[0], t6[0], x10[0])]);
		}
	}
	if (((x4) as u64 + 15) <= u32::MAX as u64 && (((15u32) as u64) < ((x4) as u64) || ((15u32) as u64) > ((x4) as u64 + 15))) {
	} else {
		let t9 = iota(x4);
		let t10 = splat(15u32);
		let t11: R<1> = R([vceqq_u32(t9[0], t10[0])]);
		let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
		{
			let t13 = bits(&t12);
			if t13 != 0 {
			    let j = 31 - t13.leading_zeros() as usize;
			    (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x7)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x11 = 0u32;
	x12 = 0u32;
	x13 = 0u32;
	loop {
		if !(x13 < x6) { break; }
		x14 = (arg8.wrapping_add((x13 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let mut t14: bool = x13 < x5;
		if t14 {
			t14 = x14 > x11;
		}
		if t14 {
			x11 = x14;
		}
		if ((x14) > (x12)) {
			x12 = x14;
		}
		let t15 = x13;
		x13 = x13.wrapping_add(1u32);
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	let t16 = splat(x11);
	let t17: R<1> = R([vcgtq_u32(t16[0], x10[0])]);
	let mut t18 = Z1;
	let t19: R<1> = R([vmvnq_u32(t17[0])]);
	{
		let t20 = splat(x11);
		t18 = R([vbslq_u32(t17[0], t20[0], t18[0])]);
	}
	{
		t18 = R([vbslq_u32(t19[0], x10[0], t18[0])]);
	}
	x15_0 = t18;
	x15_4 = x12;
	let mut t21 = [[0u8; 8]; 16];
	let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x15_0);
	for j in 0..16 { (t21[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t22[j]); (t21[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x15_4); }
	for j in 0..16 { { res[j] = (((t21.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `anti_rows_header_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17353eb9127ef998(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = idce2665280f603ee(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = idce2665280f603ee(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `delta_wide`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17446045e25d06db(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8) -> *const u8 {
    let a0: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: *const u8 = core::ptr::null();
	res = arg5.wrapping_add((a0.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize).wrapping_add((a1.wrapping_mul(36u32) as u64).wrapping_mul(4u64) as usize);
	return res;
}

/// `probe_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i174924a40c335ae5(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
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
			let t39 = i672bc18f4d284085(l, lid0, t3, t38, x0b.wrapping_add(16u64 as usize), x0i, x2, t33);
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
				let t49 = ic54a42bbc41437b8(l, lid0, t42, t48, x0b.wrapping_add(16u64 as usize), x0i, x2);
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
				let t58 = i2077de2560901ced(l, lid0, t51, t53, t55, t57, x0b.wrapping_add(16u64 as usize), x0i, x2);
				let t59: R<1> = R([vandq_u32(t51[0], t58[0])]);
				if any(&t59) {
					let t60 = ix_on(t59, t4);
					let t61 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t60, 200);
					i17ff651b8f259c45(l, lid0, t59, t61, 1u32);
					res = R([vbslq_u32(t59[0], x2[0], res[0])]);
					live = R([vbicq_u32(live[0], t59[0])]);
				}
				let t62: R<1> = R([vbicq_u32(vandq_u32(t51[0], live[0]), t15[0])]);
				if any(&t62) {
					let t63 = ix_on(t62, t4);
					let t64 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t63, 200);
					id54911228c41f58f(l, lid0, t62, t64, 1u32);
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
						let t172 = i672bc18f4d284085(l, lid0, t163, t171, x0b.wrapping_add(16u64 as usize), x0i, x3, t166);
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
						let t187 = i672bc18f4d284085(l, lid0, t179, t186, x0b.wrapping_add(16u64 as usize), x0i, x3, t181);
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
							let t197 = ic54a42bbc41437b8(l, lid0, t190, t196, x0b.wrapping_add(16u64 as usize), x0i, x3);
							t191 = R([vbslq_u32(t190[0], t197[0], t191[0])]);
						}
						let t198: R<1> = R([vandq_u32(t179[0], t191[0])]);
						if any(&t198) {
							let t199 = ix_on(t198, t67);
							let t200 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t199, 200);
							i17ff651b8f259c45(l, lid0, t198, t200, 1u32);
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
							let t208 = i2077de2560901ced(l, lid0, t201, t203, t205, t207, x0b.wrapping_add(16u64 as usize), x0i, x3);
							let t209: R<1> = R([vandq_u32(t201[0], t208[0])]);
							if any(&t209) {
								let t210 = ix_on(t209, t67);
								let t211 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t210, 200);
								i17ff651b8f259c45(l, lid0, t209, t211, 1u32);
								res = R([vbslq_u32(t209[0], x3[0], res[0])]);
								live = R([vbicq_u32(live[0], t209[0])]);
							}
							let t212: R<1> = R([vbicq_u32(vandq_u32(t201[0], live[0]), t73[0])]);
							if any(&t212) {
								let t213 = ix_on(t212, t67);
								let t214 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t213, 200);
								id54911228c41f58f(l, lid0, t212, t214, 1u32);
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
					ib881a4fd4a83f11c(l, lid0, t222, x0b, x0i, t224);
				}
			}
		}
		let t225: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	res
}

/// `wave_map_scan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17a1d7658e802398(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i496d369d5d4343ca(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i496d369d5d4343ca(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ic_run_start`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17b04bd68410dd2f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let t0: u32;
	if ((x1) >= ((x0.wrapping_add(16usize) as *const u32).read_unaligned())) {
		t0 = ic222c997abfacc75(l, lid0, live, x0);
	} else {
		let t1 = ibe3b12774145c74b(l, lid0, live, x0);
		let t2 = i889334a4d0167dda(l, lid0, live, x2);
		let t3 = i8c3f977d400ef2df(l, lid0, live, t1, (x1 as u64).wrapping_mul(x2 as u64), t2);
		t0 = t3 as u32;
	}
	res = t0;
	return res;
}

/// `layer_part`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17ca2dbdc74675fe(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<1> {
	let [mut x2, mut x3, mut x4, mut x5] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 80);
	x2 = i802454d4e888592b(l, lid0, live, t2);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 80);
	x3 = i4ea0ba58beddf592(l, lid0, live, t4);
	x4 = x3;
	let mut t5 = live;
	loop {
		let t6: R<1> = R([vcltq_u32(x2[0], x3[0])]);
		t5 = R([vandq_u32(t5[0], t6[0])]);
		if !any(&t5) { break; }
		let t7: R<1> = R([vaddq_u32(x2[0], x3[0])]);
		x5 = R([vshlq_u32(t7[0], vdupq_n_s32(-1))]);
		let t8 = ix_on(t5, t0);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 80);
		let t10: R<2>;
		let t11 = bits(&t5);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(t9);
			let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
			let mut t14 = [0u32; 32];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j], 0u32);
				t14[j] = vgetq_lane_u32::<0>(t16[0]);
				t14[16 + j] = vgetq_lane_u32::<0>(t16[1]);
			}
			t10 = core::mem::transmute::<[u32; 32], R<2>>(t14);
		} else {
			let t17 = Z1;
			t10 = ifcc406ae282bdf4e(l, lid0, t5, t9, x5, t17);
		}
		let t18 = lt64s(t10, x1);
		let t19: R<1> = R([vandq_u32(t5[0], t18[0])]);
		{
			let t20 = splat(1u32);
			let t21: R<1> = R([vaddq_u32(x5[0], t20[0])]);
			x2 = R([vbslq_u32(t19[0], t21[0], x2[0])]);
		}
		let t22: R<1> = R([vbicq_u32(t5[0], t18[0])]);
		{
			x3 = R([vbslq_u32(t22[0], x5[0], x3[0])]);
		}
	}
	let t23: R<1> = R([vcltq_u32(x2[0], x4[0])]);
	let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
	let mut t25: R<1> = t23;
	if any(&t24) {
		let t26 = ix_on(t24, t0);
		let t27 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t26, 80);
		let t28: R<2>;
		let t29 = bits(&t24);
		if t29.count_ones() <= 2 {
			let t30 = core::mem::transmute::<R<2>, [u32; 32]>(t27);
			let t31 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t32 = [0u32; 32];
			let mut t33 = t29;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t30[16 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j], 0u32);
				t32[j] = vgetq_lane_u32::<0>(t34[0]);
				t32[16 + j] = vgetq_lane_u32::<0>(t34[1]);
			}
			t28 = core::mem::transmute::<[u32; 32], R<2>>(t32);
		} else {
			let t35 = Z1;
			t28 = ifcc406ae282bdf4e(l, lid0, t24, t27, x2, t35);
		}
		let t36 = eq64(t28, x1);
		t25 = R([vbslq_u32(t24[0], t36[0], t25[0])]);
	}
	let mut t37 = Z1;
	let t38: R<1> = R([vandq_u32(live[0], t25[0])]);
	let t39: R<1> = R([vbicq_u32(live[0], t25[0])]);
	{
		t37 = R([vbslq_u32(t38[0], x2[0], t37[0])]);
	}
	{
		let t40 = splat(4294967295u32);
		t37 = R([vbslq_u32(t39[0], t40[0], t37[0])]);
	}
	res = t37;
	return res;
}

/// `delta_walk`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17ff651b8f259c45(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = x0 + splat64(1u64.wrapping_mul(4u64));
		let t3 = splat(x1);
		let t4 = i0ea53484ad1218db(l, lid0, t1, t2, t3);
	}
}

/// `wv_list`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18020c1d9e92c5db(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t2 = splat((x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4 = ix_on(live, t3);
	res = ld_u32(x0 as *const u8, t4, 1);
	return res;
}

/// `atom_is`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i183308c0229e483f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2b: *const u8, x2i: u32) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = if4f8b1f886891105(l, lid0, live, x0, 88u32, 1u32);
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x1[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		t2 = R([vbslq_u32(t3[0], t0[0], t2[0])]);
	}
	if any(&t4) {
		let t5 = splat(1u32);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7: R<1>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<1>, [u32; 16]>(t6);
			let mut t10 = [0u32; 16];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i8eaea66ddcbc26ce(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 16], R<1>>(t10);
		} else {
			t7 = ifdd4ef724b8c941a(l, lid0, t4, x0, t6);
		}
		t2 = R([vbslq_u32(t4[0], t7[0], t2[0])]);
	}
	x4 = t2;
	x5 = ifdd4ef724b8c941a(l, lid0, live, x0, x1);
	let t13 = iota(x2i);
	let t14 = ix_on(live, t13);
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t14, 56);
	let mut t15 = live;
	loop {
		let t16 = i3142d10d34f7ec1c(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = R([vbslq_u32(t15[0], t16[0], x8[0])]);
		let t17: R<1> = R([vcneq_u32(t16[0], t0[0])]);
		let t18 = splat(4294967295u32);
		let t19: R<1> = R([vcneq_u32(x8[0], t18[0])]);
		let t20: R<1> = R([vandq_u32(t17[0], t19[0])]);
		t15 = R([vandq_u32(t15[0], t20[0])]);
		if !any(&t15) { break; }
		x9 = 0u32;
		let mut t21 = t15;
		loop {
			let t22 = splat(x9);
			let t23: R<1> = R([vcltq_u32(t22[0], x8[0])]);
			t21 = R([vandq_u32(t21[0], t23[0])]);
			if !any(&t21) { break; }
			let t24: R<1> = R([vcgeq_u32(x4[0], x5[0])]);
			let t25: R<1> = R([vbicq_u32(t21[0], t24[0])]);
			let mut t26: R<1> = t24;
			if any(&t25) {
				let t27 = splat(x3);
				let t28: R<1> = R([vaddq_u32(t27[0], x4[0])]);
				let t29 = ix_on(t25, t28);
				let t30 = ld_u8(a0 as *const u8, t29, 1);
				let t31: R<1> = R([vshlq_u32(x7[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))]);
				let t32 = splat(255u32);
				let t33: R<1> = R([vandq_u32(t31[0], t32[0])]);
				let t34: R<1> = R([vcneq_u32(t30[0], t33[0])]);
				t26 = R([vbslq_u32(t25[0], t34[0], t26[0])]);
			}
			let t35: R<1> = R([vandq_u32(t21[0], t26[0])]);
			{
				let t36 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t35[0], t36[0], res[0])]);
				live = R([vbicq_u32(live[0], t35[0])]);
			}
			let t37: R<1> = R([vandq_u32(t21[0], live[0])]);
			let t38 = x9;
			x9 = x9.wrapping_add(1u32);
			let t39 = x4;
			x4 = R([vsubq_u32(x4[0], t37[0])]);
			t21 = R([vandq_u32(t21[0], live[0])]);
		}
		t15 = R([vandq_u32(t15[0], live[0])]);
	}
	if any(&live) {
		let t40: R<1> = R([vceqq_u32(x8[0], t0[0])]);
		let t41: R<1> = R([vceqq_u32(x4[0], x5[0])]);
		let t42: R<1> = R([vandq_u32(t40[0], t41[0])]);
		res = R([vbslq_u32(live[0], t42[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_key_hash`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1834a27b3dbcfa12(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x3 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(2654435769u32);
	x3 = R([veorq_u32(t0[0], x0[0])]);
	x4 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut x2_j: u32 = t4[j];
				let t5 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut x3_j: u32 = t5[j];
				let mut x4_j: u32 = x4;
				let t6 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
				let mut x5_j: u64 = (t6[16 + j] as u64) << 32 | t6[j] as u64;
				loop {
					if !(x4_j < x2_j) { break; }
					x5_j = ((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(128)).wrapping_add((x4_j as u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					x3_j = (x3_j ^ (x5_j as u32)).wrapping_mul(2246822519u32);
					x3_j = (x3_j ^ (x5_j.wrapping_shr(32u64 as u32) as u32)).wrapping_mul(3266489917u32);
					let t7 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t8 = words1(x3);
				t8[j] = x3_j as u32;
				x3 = regs1(t8);
				let mut t9 = words2(x5);
				t9[j] = x5_j as u32;
				t9[16 + j] = (x5_j as u64 >> 32) as u32;
				x5 = regs2(t9);
			}
			break;
		}
		let t10 = splat(x4);
		let t11: R<1> = R([vcltq_u32(t10[0], x2[0])]);
		t1 = R([vandq_u32(t1[0], t11[0])]);
		if !any(&t1) { break; }
		let t12 = iota(x1i);
		let t13 = ix_on(t1, t12);
		x5 = ld_u64(x1b.wrapping_add((x4 as u64).wrapping_mul(8u64) as usize) as *const u8, t13, 128);
		let t14: R<1> = R([x5[0]]);
		let t15: R<1> = R([veorq_u32(x3[0], t14[0])]);
		let t16 = splat(2246822519u32);
		let t17: R<1> = R([vmulq_u32(t15[0], t16[0])]);
		x3 = R([vbslq_u32(t1[0], t17[0], x3[0])]);
		let t18 = shr64(x5, 32u64 as u32);
		let t19: R<1> = R([t18[0]]);
		let t20: R<1> = R([veorq_u32(x3[0], t19[0])]);
		let t21 = splat(3266489917u32);
		let t22: R<1> = R([vmulq_u32(t20[0], t21[0])]);
		x3 = R([vbslq_u32(t1[0], t22[0], x3[0])]);
		let t23: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t24 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t25: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
	res = R([veorq_u32(x3[0], t25[0])]);
	return res;
}

/// `enc_slope`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i183e8f1f6f98dd0f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<2> {
	let mut x4 = Z1;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x3_0, mut x3_8] = [Z2; 9];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(2u32);
	let t1: R<1> = R([vcltq_u32(x2[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat64(0i64 as u64);
		res = R(core::array::from_fn(|r| vbslq_u32(t2[0], t3[r], res[r])));
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = i1e400aeec2aaaa2b(l, lid0, live, x1);
		let t5 = i1e400aeec2aaaa2b(l, lid0, live, x0);
		let t6 = i37750850ca7a666a(l, lid0, live, t4.as_ptr() as *const u8, 0u32, t5.as_ptr() as *const u8, 0u32);
		let t7 = iota(0u32);
		let t8 = ix_on(live, t7);
		x3_0 = ld_u64((t6.as_ptr() as *const u8) as *const u8, t8, 16);
		let t9 = ix_on(live, t7);
		x3_8 = ld_u64((t6.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 16);
		x4 = lt64s(x3_8, splat64(0i64 as u64));
		let t10 = i0c3af27f6c67a55e(l, lid0, live, 0i64);
		let mut t11 = [[0u8; 16]; 16];
		let t12 = core::mem::transmute::<R<2>, [u32; 32]>(x3_0);
		let t13 = core::mem::transmute::<R<2>, [u32; 32]>(x3_8);
		for j in 0..16 { (t11[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t12[16 + j] as u64) << 32 | t12[j] as u64); (t11[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t13[16 + j] as u64) << 32 | t13[j] as u64) as i64); }
		let t14 = ib29e4f83c8341f90(l, lid0, live, t10.as_ptr(), t11.as_ptr() as *const u8, 0u32);
		let mut t15 = [[0u8; 16]; 16];
		let t16 = core::mem::transmute::<R<2>, [u32; 32]>(x3_0);
		let t17 = core::mem::transmute::<R<2>, [u32; 32]>(x3_8);
		for j in 0..16 { (t15[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t16[16 + j] as u64) << 32 | t16[j] as u64); (t15[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t17[16 + j] as u64) << 32 | t17[j] as u64) as i64); }
		let t18 = ibd10874c239b7478(l, lid0, live, x4, t14.as_ptr() as *const u8, 0u32, t15.as_ptr() as *const u8, 0u32);
		let t19 = ix_on(live, t7);
		x3_0 = ld_u64((t18.as_ptr() as *const u8) as *const u8, t19, 16);
		let t20 = ix_on(live, t7);
		x3_8 = ld_u64((t18.as_ptr() as *const u8).wrapping_add(8) as *const u8, t20, 16);
		let t21 = splat(1u32);
		let t22: R<1> = R([vsubq_u32(x2[0], t21[0])]);
		x5 = cat_w(lo(t22), Z1);
		x6 = shl64(x3_0, 16u64 as u32);
		x7 = shr64(x3_0, 48u64 as u32);
		let (mut t23xl, mut t23xh, mut t23yl, mut t23yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
		vst1q_u32(t23xl.as_mut_ptr().add(0), x7[0]); vst1q_u32(t23xh.as_mut_ptr().add(0), x7[1]); vst1q_u32(t23yl.as_mut_ptr().add(0), x5[0]); vst1q_u32(t23yh.as_mut_ptr().add(0), x5[1]);
		for j in 0..16 { let q = (((t23xh[j] as u64) << 32 | t23xl[j] as u64) as u64).checked_rem(((t23yh[j] as u64) << 32 | t23yl[j] as u64) as u64).unwrap_or(0) as u64; t23xl[j] = q as u32; t23xh[j] = (q >> 32) as u32; }
		let t24: R<1> = R([vld1q_u32(t23xl.as_ptr().add(0))]);
		let t25: R<1> = R([vld1q_u32(t23xh.as_ptr().add(0))]);
		x8 = cat_w(t24, t25);
		let t26 = shl64(x8, 32u64 as u32);
		let t27 = shr64(x6, 32u64 as u32);
		x9 = t26 | t27;
		let (mut t28xl, mut t28xh, mut t28yl, mut t28yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
		vst1q_u32(t28xl.as_mut_ptr().add(0), x9[0]); vst1q_u32(t28xh.as_mut_ptr().add(0), x9[1]); vst1q_u32(t28yl.as_mut_ptr().add(0), x5[0]); vst1q_u32(t28yh.as_mut_ptr().add(0), x5[1]);
		for j in 0..16 { let q = (((t28xh[j] as u64) << 32 | t28xl[j] as u64) as u64).checked_div(((t28yh[j] as u64) << 32 | t28yl[j] as u64) as u64).unwrap_or(0) as u64; t28xl[j] = q as u32; t28xh[j] = (q >> 32) as u32; }
		let t29: R<1> = R([vld1q_u32(t28xl.as_ptr().add(0))]);
		let t30: R<1> = R([vld1q_u32(t28xh.as_ptr().add(0))]);
		x10 = cat_w(t29, t30);
		let (mut t31xl, mut t31xh, mut t31yl, mut t31yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
		vst1q_u32(t31xl.as_mut_ptr().add(0), x9[0]); vst1q_u32(t31xh.as_mut_ptr().add(0), x9[1]); vst1q_u32(t31yl.as_mut_ptr().add(0), x5[0]); vst1q_u32(t31yh.as_mut_ptr().add(0), x5[1]);
		for j in 0..16 { let q = (((t31xh[j] as u64) << 32 | t31xl[j] as u64) as u64).checked_rem(((t31yh[j] as u64) << 32 | t31yl[j] as u64) as u64).unwrap_or(0) as u64; t31xl[j] = q as u32; t31xh[j] = (q >> 32) as u32; }
		let t32: R<1> = R([vld1q_u32(t31xl.as_ptr().add(0))]);
		let t33: R<1> = R([vld1q_u32(t31xh.as_ptr().add(0))]);
		x8 = cat_w(t32, t33);
		let t34 = shl64(x8, 32u64 as u32);
		let t35 = splat(4294967295u32);
		let t36: R<1> = R([vandq_u32(x6[0], t35[0])]);
		x9 = t34 | cat_w(t36, Z1);
		let t37 = shl64(x10, 32u64 as u32);
		let (mut t38xl, mut t38xh, mut t38yl, mut t38yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
		vst1q_u32(t38xl.as_mut_ptr().add(0), x9[0]); vst1q_u32(t38xh.as_mut_ptr().add(0), x9[1]); vst1q_u32(t38yl.as_mut_ptr().add(0), x5[0]); vst1q_u32(t38yh.as_mut_ptr().add(0), x5[1]);
		for j in 0..16 { let q = (((t38xh[j] as u64) << 32 | t38xl[j] as u64) as u64).checked_div(((t38yh[j] as u64) << 32 | t38yl[j] as u64) as u64).unwrap_or(0) as u64; t38xl[j] = q as u32; t38xh[j] = (q >> 32) as u32; }
		let t39: R<1> = R([vld1q_u32(t38xl.as_ptr().add(0))]);
		let t40: R<1> = R([vld1q_u32(t38xh.as_ptr().add(0))]);
		let t41 = cat_w(t39, t40);
		x11 = t37 | t41;
		let mut t42 = Z2;
		let t43: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t44: R<1> = R([vbicq_u32(live[0], x4[0])]);
		{
			let t45 = splat64(0u64) - x11;
			t42 = R(core::array::from_fn(|r| vbslq_u32(t43[0], t45[r], t42[r])));
		}
		{
			t42 = R(core::array::from_fn(|r| vbslq_u32(t44[0], x11[r], t42[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t42[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ukl_ld_window`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18532676ed254490(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: u32) -> R<2> {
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
		let t29: [usize; 16] = core::array::from_fn(|j| t12[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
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

/// `ukl_atomic_exchange`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18748cbb1bc0f8a0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
	let mut t2 = [0u32; 16];
	let t3 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[16 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).swap(t1[j] as u32, Relaxed) as u32; } }
	res = R([vld1q_u32(t2.as_ptr().add(0))]);
	return res;
}

/// `rr_field`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i189c520515c550b7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = if2f2803e12d54078(l, lid0, live, x0, x1);
	let t1 = splat(!2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	res = R([vshlq_u32(t2[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	return res;
}

/// `enc_dict`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18a1b3b9a4907977(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [[u8; 64]; 16] {
    let a0: u32 = (x0.wrapping_add(84usize) as *const u32).read_unaligned();
    let a1: i64 = (x0 as *const i64).read_unaligned();
    let a2: bool = (x0.wrapping_add(88usize) as *const bool).read_unaligned();
    let a3: u32 = (x0.wrapping_add(160usize) as *const u32).read_unaligned();
    let a4: u64 = (x0.wrapping_add(240usize) as *const u64).read_unaligned();
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: u32 = 0;
	let mut x2_24: u32 = 0;
	let mut x2_28: u32 = 0;
	let mut x2_32: u32 = 0;
	let mut x2_36: u32 = 0;
	let mut x2_40: u32 = 0;
	let mut x2_44: u32 = 0;
	let [mut x3, mut x2_8, mut x2_12] = [Z1; 3];
	let [mut x4, mut x5, mut x2_48, mut x2_56] = [Z2; 4];
	let mut live = k;
	let mut res: [[u8; 64]; 16] = [[0u8; 64]; 16];
	if !any(&live) { return res; }
	let t0 = id5b56aa1e377c4f9(l, lid0, live, a0, a1);
	x2_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x2_4 = (t0.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	x2_8 = splat((t0.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
	x2_12 = splat((t0.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
	x2_16 = (t0.as_ptr().wrapping_add(16) as *const u32).read_unaligned();
	x2_20 = (t0.as_ptr().wrapping_add(20) as *const u32).read_unaligned();
	x2_24 = (t0.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
	x2_28 = (t0.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
	x2_32 = (t0.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
	x2_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	x2_40 = (t0.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
	x2_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	x2_48 = splat64((t0.as_ptr().wrapping_add(48) as *const u64).read_unaligned());
	x2_56 = splat64((t0.as_ptr().wrapping_add(56) as *const u64).read_unaligned());
	let t1 = splat(2u32);
	let t2: R<1> = R([vcltq_u32(x1[0], t1[0])]);
	let t3: R<1> = R([vorrq_u32(vdupq_n_u32(if a2 { u32::MAX } else { 0 }), t2[0])]);
	let t4: R<1> = R([vandq_u32(t3[0], live[0])]);
	if any(&t4) {
		let mut t5 = [[0u8; 64]; 16];
		let t6 = core::mem::transmute::<R<1>, [u32; 16]>(x2_8);
		let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x2_12);
		let t8 = core::mem::transmute::<R<2>, [u32; 32]>(x2_48);
		let t9 = core::mem::transmute::<R<2>, [u32; 32]>(x2_56);
		for j in 0..16 { (t5[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0); (t5[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t6[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16); (t5[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); (t5[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24); (t5[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28); (t5[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32); (t5[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36); (t5[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40); (t5[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44); (t5[j].as_mut_ptr().add(48) as *mut u64).write_unaligned((t8[16 + j] as u64) << 32 | t8[j] as u64); (t5[j].as_mut_ptr().add(56) as *mut u64).write_unaligned((t9[16 + j] as u64) << 32 | t9[j] as u64); }
		for j in 0..16 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
		return res;
	}
	let t10 = splat(1u32);
	let t11: R<1> = R([vsubq_u32(x1[0], t10[0])]);
	let t12 = cat_w(lo(t11), Z1);
	x3 = i36ce1f07c91d220a(l, lid0, live, t12);
	let t13 = splat64(a0 as u64);
	x4 = i2ce8e3cd9b29000f(l, lid0, live, t13, x3);
	let t14 = cat_w(lo(x1), Z1);
	let t15 = splat(a3);
	x5 = i2ce8e3cd9b29000f(l, lid0, live, t14, t15);
	let t16 = x4 + x5;
	let t17 = ge64(t16, splat64(a4));
	let t18: R<1> = R([vandq_u32(t17[0], live[0])]);
	if any(&t18) {
		let mut t19 = [[0u8; 64]; 16];
		let t20 = core::mem::transmute::<R<1>, [u32; 16]>(x2_8);
		let t21 = core::mem::transmute::<R<1>, [u32; 16]>(x2_12);
		let t22 = core::mem::transmute::<R<2>, [u32; 32]>(x2_48);
		let t23 = core::mem::transmute::<R<2>, [u32; 32]>(x2_56);
		for j in 0..16 { (t19[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0); (t19[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4); (t19[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t20[j]); (t19[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t21[j]); (t19[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16); (t19[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); (t19[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24); (t19[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28); (t19[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32); (t19[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36); (t19[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40); (t19[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44); (t19[j].as_mut_ptr().add(48) as *mut u64).write_unaligned((t22[16 + j] as u64) << 32 | t22[j] as u64); (t19[j].as_mut_ptr().add(56) as *mut u64).write_unaligned((t23[16 + j] as u64) << 32 | t23[j] as u64); }
		for j in 0..16 { { res[j] = (((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
		return res;
	}
	x2_0 = 5u32;
	x2_4 = a3;
	x2_8 = x3;
	x2_12 = x1;
	x2_48 = x4;
	x2_56 = x5;
	let mut t24 = [[0u8; 64]; 16];
	let t25 = core::mem::transmute::<R<1>, [u32; 16]>(x2_8);
	let t26 = core::mem::transmute::<R<1>, [u32; 16]>(x2_12);
	let t27 = core::mem::transmute::<R<2>, [u32; 32]>(x2_48);
	let t28 = core::mem::transmute::<R<2>, [u32; 32]>(x2_56);
	for j in 0..16 { (t24[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0); (t24[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4); (t24[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t25[j]); (t24[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t26[j]); (t24[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16); (t24[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); (t24[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24); (t24[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28); (t24[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32); (t24[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36); (t24[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40); (t24[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44); (t24[j].as_mut_ptr().add(48) as *mut u64).write_unaligned((t27[16 + j] as u64) << 32 | t27[j] as u64); (t24[j].as_mut_ptr().add(56) as *mut u64).write_unaligned((t28[16 + j] as u64) << 32 | t28[j] as u64); }
	for j in 0..16 { { res[j] = (((t24.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `clif_bloom_hash`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18bd3816eefd2f18(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u64) -> u64 {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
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
	let mut x21: u64 = 0;
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut x24: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x3 = 0u32;
	x4 = 0u64;
	x3 = x1;
	x4 = x2;
	x5 = x4 as u32;
	x6 = x4.wrapping_shr(32u64 as u32) as u32;
	x7 = x6;
	x8 = x7.wrapping_mul(18446744072069020081u64 as u32);
	x9 = x5 ^ x8;
	x10 = x9.wrapping_shr(16u32 as u32);
	x11 = x9 ^ x10;
	x12 = x11.wrapping_mul(18446744071661406827u64 as u32);
	x13 = x12.wrapping_shr(13u32 as u32);
	x14 = x12 ^ x13;
	x15 = x14.wrapping_mul(18446744072681074229u64 as u32);
	x16 = x15.wrapping_shr(16u32 as u32);
	x17 = x15 ^ x16;
	x18 = x17.wrapping_mul(668265263u32);
	x19 = x18.wrapping_shr(15u32 as u32);
	x20 = x18 ^ x19;
	x21 = x17 as u64;
	x22 = x20 as u64;
	x23 = x22.wrapping_shl(32u64 as u32);
	x24 = x23 | x21;
	res = x24;
	return res;
}

/// `ukl_tg_sum`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1900aeba042390b3(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32, x2: u32, arg8: *const u8) -> u32 {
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
	x4 = x1 & 15u32;
	x5 = x1 >> 4;
	x6 = x2.checked_div(16u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		res = i608adf9e99f7af9a(l, lid0, live, x0);
		return res;
	}
	x7 = i608adf9e99f7af9a(l, lid0, live, x0);
	let t0 = iota(x4);
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		if any(&t3) { (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x7); }
	}
	i20df2760bcb5ce2d(l, lid0, live);
	x8 = t1;
	x9 = x4;
	let mut t4 = live;
	loop {
		let t5 = bits(&t4);
		if t5.count_ones() <= 2 {
			let mut t6 = t5;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
				let mut x8_j: u32 = t7[j];
				let mut x9_j: u32 = x9.wrapping_add(j as u32);
				loop {
					if !(x9_j < x6) { break; }
					x8_j = x8_j.wrapping_add((arg8.wrapping_add((x9_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					x9_j = x9_j.wrapping_add(16u32);
				}
				let mut t8 = words1(x8);
				t8[j] = x8_j as u32;
				x8 = regs1(t8);
			}
			break;
		}
		let t9 = iota(x9);
		let t10 = splat(x6);
		let t11: R<1> = R([vcltq_u32(t9[0], t10[0])]);
		t4 = R([vandq_u32(t4[0], t11[0])]);
		if !any(&t4) { break; }
		let mut t12: R<1>;
		if all(&t4) {
			let t13 = (arg8 as *const u32).add(x9 as usize);
			t12 = R([vld1q_u32(t13.add(0))]);
		} else {
			let t14 = ix_on(t4, t9);
			let t15 = arg8 as *const u32;
			let mut t16 = Z1;
			let t17 = words1(t14);
			t16 = ldj_u32(|j| t15.add(t17[j] as usize) as *const u8);
			t12 = t16;
		}
		let t18: R<1> = R([vaddq_u32(x8[0], t12[0])]);
		x8 = R([vbslq_u32(t4[0], t18[0], x8[0])]);
		let t19: R<1> = R([vandq_u32(t4[0], live[0])]);
		x9 = x9.wrapping_add(16u32);
	}
	x10 = i608adf9e99f7af9a(l, lid0, live, x8);
	i20df2760bcb5ce2d(l, lid0, live);
	res = x10;
	return res;
}

/// `layer_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i19422a87c97119bc(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut x2 = Z1;
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(336u64);
	let t1 = lda_u64(t0, live);
	x1 = x0 + t1;
	let t2 = addrs_w(x1, live);
	let t3 = x0 + splat64(444u64);
	x2 = lda_u32(t3, live);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(x2[0], t4[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t5[0])]);
	let mut t7: R<1> = t5;
	if any(&t6) {
		let t8 = x0 + splat64(392u64);
		let t9 = lda_u64(t8, t6);
		let t10 = eq64(t9, splat64(0u64));
		t7 = R([vbslq_u32(t6[0], t10[0], t7[0])]);
	}
	let t11: R<1> = R([vandq_u32(live[0], t7[0])]);
	if any(&t11) {
		let t12: R<1>;
		let t13 = bits(&t11);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let mut t15 = [0u32; 16];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = i33913ec16f0e851f(l, lid0, splat(u32::MAX), ((t14[16 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8);
				t15[j] = t17;
			}
			t12 = core::mem::transmute::<[u32; 16], R<1>>(t15);
		} else {
			t12 = i4ea0ba58beddf592(l, lid0, t11, x1);
		}
		res = R([vbslq_u32(t11[0], t12[0], res[0])]);
		live = R([vbicq_u32(live[0], t11[0])]);
	}
	if any(&live) {
		let t18: R<1>;
		let t19 = bits(&live);
		if t19.count_ones() <= 2 {
			let t20 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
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
			t18 = i802454d4e888592b(l, lid0, live, x1);
		}
		let t24 = x0 + splat64(392u64);
		let t25 = lda_u64(t24, live);
		let t26 = x0 + t25;
		let t27 = splat(2u32);
		let t28: R<1> = R([vceqq_u32(x2[0], t27[0])]);
		let mut t29 = Z1;
		let t30: R<1> = R([vandq_u32(live[0], t28[0])]);
		let t31: R<1> = R([vbicq_u32(live[0], t28[0])]);
		{
			let t32 = splat(4u32);
			t29 = R([vbslq_u32(t30[0], t32[0], t29[0])]);
		}
		{
			let t33 = splat(4u32);
			t29 = R([vbslq_u32(t31[0], t33[0], t29[0])]);
		}
		let t34: R<1> = R([t29[0]]);
		let t35 = t26 + cat_w(t34, Z1);
		let t36 = lda_u32(t35, live);
		let t37: R<1> = R([vaddq_u32(t18[0], t36[0])]);
		res = R([vbslq_u32(live[0], t37[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_f16_width`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1949ce74b563d1ed(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i8efd9c99f6e4b838(l, lid0, live, x0, x1, 16u32);
	res = t0.wrapping_shr(4u32.wrapping_mul(x2) as u32) & 15u32;
	return res;
}

/// `ukl_sg_sum_native`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i194c34ea0abe1df0(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = bits(&live);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(x0);
	let mut t2: u32 = 0;
	for j in 0..16 { if (t0 >> j) & 1 != 0 { let (r, x) = (t2, t1[j] as u32); t2 = r.wrapping_add(x); } }
	res = t2 as u32;
	return res;
}

