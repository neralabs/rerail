//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `probe_bound`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1ebfb0429dfb48e(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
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
		let t9 = i134db8613b1ab0de(l, lid0, t3, t8, x2);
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
						let t144: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
						let t145: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
						let t146 = cat_w(lo(t144), lo(t145));
						let t147 = splat64(x0b as usize as u64) + t146;
						let t148 = cat_w(lo(t147), hi(t147));
						t138 = id27b4dc403d27512(l, lid0, t136, t148, x4);
					}
					let t149: R<1> = R([vmvnq_u32(t138[0])]);
					t137 = R([vbslq_u32(t136[0], t149[0], t137[0])]);
				}
				let t150: R<1> = R([vandq_u32(t132[0], t137[0])]);
				if any(&t150) {
					t6 = R([vorrq_u32(t6[0], t150[0])]);
				}
				let t151: R<1> = R([vbicq_u32(vandq_u32(t132[0], live[0]), t6[0])]);
				if any(&t151) {
					let t152: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
					let t153: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
					let t154 = cat_w(lo(t152), lo(t153));
					let t155 = splat64(x0b as usize as u64) + t154;
					let t156 = cat_w(lo(t155), hi(t155));
					let t157 = i2b9c1a930fb9873c(l, lid0, t151, t156, t9.as_ptr() as *const u8, 0u32);
					let t158: R<1> = R([vandq_u32(t151[0], t157[0])]);
					if any(&t158) {
						let t159 = ix_on(t158, t1);
						let t160 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t159, 200);
						let t161 = ix_on(t158, t1);
						let t162 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t161, 200);
						let t163: R<1> = R([vsubq_u32(t160[0], t162[0])]);
						let t164: R<1> = R([vaddq_u32(x1[0], t163[0])]);
						x1 = R([vbslq_u32(t158[0], t164[0], x1[0])]);
						t6 = R([vorrq_u32(t6[0], t158[0])]);
					}
					let t165: R<1> = R([vbicq_u32(vandq_u32(t151[0], live[0]), t6[0])]);
					if any(&t165) {
						let t166 = ix_on(t165, t1);
						let t167 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t166, 200);
						let t168: R<1> = R([vceqq_u32(t167[0], t0[0])]);
						let t169: R<1> = R([vandq_u32(t165[0], t168[0])]);
						if any(&t169) {
							let t170: R<1> = R([vaddq_u32(x1[0], x5[0])]);
							x1 = R([vbslq_u32(t169[0], t170[0], x1[0])]);
							t6 = R([vorrq_u32(t6[0], t169[0])]);
						}
						let t171: R<1> = R([vbicq_u32(vandq_u32(t165[0], live[0]), t6[0])]);
						if any(&t171) {
							x10 = t0;
							let mut t172 = t171;
							loop {
								let t173 = ix_on(t172, t1);
								let t174 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t173, 200);
								let t175: R<1> = R([vcltq_u32(x10[0], t174[0])]);
								let t176 = ix_on(t172, t10);
								let t177 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t176, 80);
								let t178: R<1> = R([vcltq_u32(x10[0], t177[0])]);
								let t179: R<1> = R([vandq_u32(t175[0], t178[0])]);
								let t180: R<1> = R([vandq_u32(t172[0], t179[0])]);
								let mut t181: R<1> = t179;
								if any(&t180) {
									let t182 = ix_on(t180, t10);
									let t183 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t182, 80);
									let t184: R<1> = R([x10[0]]);
									let t185 = t183 + cat_w(t184, Z1);
									let t186 = lda_u8(t185, t180);
									let t187: R<1>;
									let t188 = bits(&t180);
									if t188.count_ones() <= 2 {
										let t189 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
										let mut t190 = [0u32; 16];
										let mut t191 = t188;
										while t191 != 0 {
											let j = t191.trailing_zeros() as usize;
											t191 &= t191 - 1;
											let t192 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t189[j]);
											t190[j] = t192;
										}
										t187 = core::mem::transmute::<[u32; 16], R<1>>(t190);
									} else {
										let t193: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
										let t194: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
										let t195 = cat_w(lo(t193), lo(t194));
										let t196 = splat64(x0b as usize as u64) + t195;
										let t197 = cat_w(lo(t196), hi(t196));
										t187 = i046cb95311d890c8(l, lid0, t180, t197, x10);
									}
									let t198: R<1> = R([vceqq_u32(t186[0], t187[0])]);
									t181 = R([vbslq_u32(t180[0], t198[0], t181[0])]);
								}
								t172 = R([vandq_u32(t172[0], t181[0])]);
								if !any(&t172) { break; }
								let t199 = x10;
								x10 = R([vsubq_u32(x10[0], t172[0])]);
							}
							let t200 = ix_on(t171, t1);
							let t201 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t200, 200);
							let t202: R<1> = R([vceqq_u32(x10[0], t201[0])]);
							let t203: R<1> = R([vandq_u32(t171[0], t202[0])]);
							if any(&t203) {
								let t204 = ix_on(t203, t10);
								x11 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t204, 80);
								let t205 = ix_on(t203, t10);
								x12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t205, 80);
								let mut t206 = t203;
								loop {
									let t207: R<1> = R([vcltq_u32(x11[0], x12[0])]);
									t206 = R([vandq_u32(t206[0], t207[0])]);
									if !any(&t206) { break; }
									let t208: R<1> = R([vaddq_u32(x11[0], x12[0])]);
									x13 = R([vshlq_u32(t208[0], vdupq_n_s32(-1))]);
									let t209: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
									let t210: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
									let t211 = cat_w(lo(t209), lo(t210));
									let t212 = splat64(x0b as usize as u64) + t211;
									let t213 = cat_w(lo(t212), hi(t212));
									let t214 = i9a376e827a92c760(l, lid0, t206, t213, t9.as_ptr() as *const u8, 0u32, x13, x10);
									let t215 = splat(0i32 as u32);
									let t216: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t214[0]), vreinterpretq_s32_u32(t215[0]))]);
									let t217: R<1> = R([vandq_u32(t206[0], t216[0])]);
									{
										let t218 = splat(1u32);
										let t219: R<1> = R([vaddq_u32(x13[0], t218[0])]);
										x11 = R([vbslq_u32(t217[0], t219[0], x11[0])]);
									}
									let t220: R<1> = R([vbicq_u32(t206[0], t216[0])]);
									{
										x12 = R([vbslq_u32(t220[0], x13[0], x12[0])]);
									}
								}
								x14 = x11;
								let t221 = ix_on(t203, t10);
								x12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t221, 80);
								let mut t222 = t203;
								loop {
									let t223: R<1> = R([vcltq_u32(x11[0], x12[0])]);
									t222 = R([vandq_u32(t222[0], t223[0])]);
									if !any(&t222) { break; }
									let t224: R<1> = R([vaddq_u32(x11[0], x12[0])]);
									x15 = R([vshlq_u32(t224[0], vdupq_n_s32(-1))]);
									let t225: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
									let t226: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
									let t227 = cat_w(lo(t225), lo(t226));
									let t228 = splat64(x0b as usize as u64) + t227;
									let t229 = cat_w(lo(t228), hi(t228));
									let t230 = i9a376e827a92c760(l, lid0, t222, t229, t9.as_ptr() as *const u8, 0u32, x15, x10);
									let t231 = splat(0i32 as u32);
									let t232: R<1> = R([vcleq_s32(vreinterpretq_s32_u32(t230[0]), vreinterpretq_s32_u32(t231[0]))]);
									let t233: R<1> = R([vandq_u32(t222[0], t232[0])]);
									{
										let t234 = splat(1u32);
										let t235: R<1> = R([vaddq_u32(x15[0], t234[0])]);
										x11 = R([vbslq_u32(t233[0], t235[0], x11[0])]);
									}
									let t236: R<1> = R([vbicq_u32(t222[0], t232[0])]);
									{
										x12 = R([vbslq_u32(t236[0], x15[0], x12[0])]);
									}
								}
								let t237: R<1> = R([vsubq_u32(x11[0], x14[0])]);
								let t238: R<1> = R([vaddq_u32(x1[0], t237[0])]);
								x1 = R([vbslq_u32(t203[0], t238[0], x1[0])]);
								t6 = R([vorrq_u32(t6[0], t203[0])]);
							}
							let t239: R<1> = R([vbicq_u32(vandq_u32(t171[0], live[0]), t6[0])]);
							if any(&t239) {
								x16 = t4;
								x17 = 0u32;
								let t240: R<1>;
								let t241 = bits(&t239);
								if t241.count_ones() <= 2 {
									let mut t242 = [0u32; 16];
									let mut t243 = t241;
									while t243 != 0 {
										let j = t243.trailing_zeros() as usize;
										t243 &= t243 - 1;
										let t244: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t245 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t244);
										t242[j] = t245;
									}
									t240 = core::mem::transmute::<[u32; 16], R<1>>(t242);
								} else {
									t240 = i1d154bedb7f4de09(l, lid0, t239, t9.as_ptr() as *const u8, 0u32);
								}
								x18 = t240;
								let mut t246 = t239;
								loop {
									let t247 = splat(x17);
									let t248: R<1> = R([vcltq_u32(t247[0], x18[0])]);
									let t249: R<1> = R([vceqq_u32(x16[0], t4[0])]);
									let t250: R<1> = R([vandq_u32(t248[0], t249[0])]);
									t246 = R([vandq_u32(t246[0], t250[0])]);
									if !any(&t246) { break; }
									let mut t251 = Z1;
									let t252: R<2>;
									let t253 = bits(&t246);
									if t253.count_ones() <= 2 {
										let mut t254 = [0u32; 32];
										let mut t255 = t253;
										while t255 != 0 {
											let j = t255.trailing_zeros() as usize;
											t255 &= t255 - 1;
											let t256: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t257 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t256, x17);
											let t258: u64 = t257 as usize as u64;
											t254[j] = t258 as u32;
											t254[16 + j] = (t258 >> 32) as u32;
										}
										t252 = core::mem::transmute::<[u32; 32], R<2>>(t254);
									} else {
										t252 = i8c672693af5a6bcf(l, lid0, t246, t9.as_ptr() as *const u8, 0u32, x17);
									}
									x19 = t252;
									let t259 = addrs_w(x19, t246);
									let t260 = x19 + splat64(4u64);
									let t261: [usize; 16] = core::array::from_fn(|j| t259[j].wrapping_add(4u64 as u64 as usize));
									let t262 = ldj_u32(|j| (t261[j] as *const u8) as *const u8);
									let t263 = splat(2u32);
									let t264: R<1> = R([vceqq_u32(t262[0], t263[0])]);
									let t265 = x19 + splat64(0u64);
									let t266: [usize; 16] = core::array::from_fn(|j| t259[j].wrapping_add(0u64 as u64 as usize));
									let t267 = ldj_u32(|j| (t266[j] as *const u8) as *const u8);
									let t268 = ix_on(t246, t1);
									let t269 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t268, 200);
									let t270: R<1> = R([vcgeq_u32(t267[0], t269[0])]);
									x20 = R([vandq_u32(t264[0], t270[0])]);
									x21 = 0u32;
									let mut t271 = t246;
									loop {
										let t272 = ix_on(t271, t1);
										let t273 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t272, 200);
										let t274 = splat(x21);
										let t275: R<1> = R([vcltq_u32(t274[0], t273[0])]);
										let t276: R<1> = R([vandq_u32(t275[0], x20[0])]);
										t271 = R([vandq_u32(t271[0], t276[0])]);
										if !any(&t271) { break; }
										let t277: R<1>;
										let t278 = bits(&t271);
										if t278.count_ones() <= 2 {
											let t279 = core::mem::transmute::<R<2>, [u32; 32]>(x19);
											let mut t280 = [0u32; 16];
											let mut t281 = t278;
											while t281 != 0 {
												let j = t281.trailing_zeros() as usize;
												t281 &= t281 - 1;
												let t282 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t279[16 + j] as u64) << 32 | t279[j] as u64) as usize as *const u8, x21);
												t280[j] = t282;
											}
											t277 = core::mem::transmute::<[u32; 16], R<1>>(t280);
										} else {
											let t283 = splat(x21);
											t277 = i71630803d8011a34(l, lid0, t271, x19, t283);
										}
										let t284: R<1>;
										let t285 = bits(&t271);
										if t285.count_ones() <= 2 {
											let mut t286 = [0u32; 16];
											let mut t287 = t285;
											while t287 != 0 {
												let j = t287.trailing_zeros() as usize;
												t287 &= t287 - 1;
												let t288 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x21);
												t286[j] = t288;
											}
											t284 = core::mem::transmute::<[u32; 16], R<1>>(t286);
										} else {
											let t289: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
											let t290: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
											let t291 = cat_w(lo(t289), lo(t290));
											let t292 = splat64(x0b as usize as u64) + t291;
											let t293 = cat_w(lo(t292), hi(t292));
											let t294 = splat(x21);
											t284 = i046cb95311d890c8(l, lid0, t271, t293, t294);
										}
										let t295: R<1> = R([vceqq_u32(t277[0], t284[0])]);
										x20 = R([vbslq_u32(t271[0], t295[0], x20[0])]);
										let t296: R<1> = R([vandq_u32(t271[0], live[0])]);
										let t297 = x21;
										x21 = x21.wrapping_add(1u32);
									}
									let t298: R<1> = R([vmvnq_u32(x20[0])]);
									let t299: R<1> = R([vandq_u32(t246[0], t298[0])]);
									if any(&t299) {
										t251 = R([vorrq_u32(t251[0], t299[0])]);
									}
									let t300: R<1> = R([vbicq_u32(vandq_u32(t246[0], live[0]), t251[0])]);
									if any(&t300) {
										let t301: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
										let t302: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
										let t303 = cat_w(lo(t301), lo(t302));
										let t304 = splat64(x0b as usize as u64) + t303;
										let t305 = cat_w(lo(t304), hi(t304));
										iefbd6f1376c69a03(l, lid0, t300, t305, x19);
										let t306 = ix_on(t300, t1);
										let t307 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t306, 200);
										let t308 = ix_on(t300, t1);
										let t309 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t308, 200);
										let t310: R<1> = R([vsubq_u32(t307[0], t309[0])]);
										x16 = R([vbslq_u32(t300[0], t310[0], x16[0])]);
									}
									let t311: R<1> = R([vandq_u32(t246[0], live[0])]);
									let t312 = x17;
									x17 = x17.wrapping_add(1u32);
								}
								let t313: R<1> = R([vceqq_u32(x16[0], t4[0])]);
								let t314 = ix_on(t239, t1);
								let t315 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t314, 200);
								let t316 = splat(1u32);
								let t317: R<1> = R([vceqq_u32(t315[0], t316[0])]);
								let t318: R<1> = R([vandq_u32(t313[0], t317[0])]);
								let t319 = ix_on(t239, t10);
								let t320 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t319, 80);
								let t321 = ne64(t320, splat64(0u64));
								let t322: R<1> = R([vandq_u32(t318[0], t321[0])]);
								let t323 = ix_on(t239, t10);
								let t324 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t323, 80);
								let t325 = splat(2u32);
								let t326: R<1> = R([vcneq_u32(t324[0], t325[0])]);
								let t327: R<1> = R([vandq_u32(t322[0], t326[0])]);
								let t328: R<1> = R([vandq_u32(t239[0], t327[0])]);
								if any(&t328) {
									let t329 = ix_on(t328, t10);
									let t330 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t329, 80);
									let t331: R<1>;
									let t332 = bits(&t328);
									if t332.count_ones() <= 2 {
										let mut t333 = [0u32; 16];
										let mut t334 = t332;
										while t334 != 0 {
											let j = t334.trailing_zeros() as usize;
											t334 &= t334 - 1;
											let t335 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
											t333[j] = t335;
										}
										t331 = core::mem::transmute::<[u32; 16], R<1>>(t333);
									} else {
										let t336: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
										let t337: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
										let t338 = cat_w(lo(t336), lo(t337));
										let t339 = splat64(x0b as usize as u64) + t338;
										let t340 = cat_w(lo(t339), hi(t339));
										t331 = i046cb95311d890c8(l, lid0, t328, t340, t0);
									}
									let t341: R<2>;
									let t342 = bits(&t328);
									if t342.count_ones() <= 2 {
										let t343 = core::mem::transmute::<R<2>, [u32; 32]>(t330);
										let t344 = core::mem::transmute::<R<1>, [u32; 16]>(t331);
										let mut t345 = [0u32; 32];
										let mut t346 = t342;
										while t346 != 0 {
											let j = t346.trailing_zeros() as usize;
											t346 &= t346 - 1;
											let t347 = i82c196956b6d4d35(l, lid0, splat(u32::MAX), ((t343[16 + j] as u64) << 32 | t343[j] as u64) as usize as *const u8, t344[j]);
											let t348: u64 = t347 as usize as u64;
											t345[j] = t348 as u32;
											t345[16 + j] = (t348 >> 32) as u32;
										}
										t341 = core::mem::transmute::<[u32; 32], R<2>>(t345);
									} else {
										t341 = i227c51ba3514b5aa(l, lid0, t328, t330, t331);
									}
									x22 = t341;
									let t349 = addrs_w(x22, t328);
									let t350 = ne64(x22, splat64(0u64));
									let t351: R<1> = R([vandq_u32(t328[0], t350[0])]);
									if any(&t351) {
										let t352: R<2>;
										let t353 = bits(&t351);
										if t353.count_ones() <= 2 {
											let mut t354 = [0u32; 32];
											let mut t355 = t353;
											while t355 != 0 {
												let j = t355.trailing_zeros() as usize;
												t355 &= t355 - 1;
												let t356 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
												let t357: u64 = t356 as u64;
												t354[j] = t357 as u32;
												t354[16 + j] = (t357 >> 32) as u32;
											}
											t352 = core::mem::transmute::<[u32; 32], R<2>>(t354);
										} else {
											let t358: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
											let t359: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
											let t360 = cat_w(lo(t358), lo(t359));
											let t361 = splat64(x0b as usize as u64) + t360;
											let t362 = cat_w(lo(t361), hi(t361));
											t352 = ib7ea59d01a9d09cb(l, lid0, t351, t362, 0u32);
										}
										let t363 = icba029c2629288b7(l, lid0, t351, x22, t352);
										let t364 = ix_on(t351, t10);
										let t365 = ld_u32((t363.as_ptr() as *const u8) as *const u8, t364, 8);
										x23_0 = R([vbslq_u32(t351[0], t365[0], x23_0[0])]);
										let t366 = ix_on(t351, t10);
										let t367 = ld_u32((t363.as_ptr() as *const u8).wrapping_add(4) as *const u8, t366, 8);
										x23_4 = R([vbslq_u32(t351[0], t367[0], x23_4[0])]);
										let t368: R<1> = R([vsubq_u32(x23_4[0], x23_0[0])]);
										x16 = R([vbslq_u32(t351[0], t368[0], x16[0])]);
									}
								}
								x24 = 0u32;
								let t369: R<1>;
								let t370 = bits(&t239);
								if t370.count_ones() <= 2 {
									let mut t371 = [0u32; 16];
									let mut t372 = t370;
									while t372 != 0 {
										let j = t372.trailing_zeros() as usize;
										t372 &= t372 - 1;
										let t373: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t374 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t373);
										t371[j] = t374;
									}
									t369 = core::mem::transmute::<[u32; 16], R<1>>(t371);
								} else {
									t369 = i1d154bedb7f4de09(l, lid0, t239, t9.as_ptr() as *const u8, 0u32);
								}
								x25 = t369;
								let mut t375 = t239;
								loop {
									let t376 = splat(x24);
									let t377: R<1> = R([vcltq_u32(t376[0], x25[0])]);
									let t378: R<1> = R([vceqq_u32(x16[0], t4[0])]);
									let t379: R<1> = R([vandq_u32(t377[0], t378[0])]);
									t375 = R([vandq_u32(t375[0], t379[0])]);
									if !any(&t375) { break; }
									let mut t380 = Z1;
									let t381: R<2>;
									let t382 = bits(&t375);
									if t382.count_ones() <= 2 {
										let mut t383 = [0u32; 32];
										let mut t384 = t382;
										while t384 != 0 {
											let j = t384.trailing_zeros() as usize;
											t384 &= t384 - 1;
											let t385: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t386 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t385, x24);
											let t387: u64 = t386 as usize as u64;
											t383[j] = t387 as u32;
											t383[16 + j] = (t387 >> 32) as u32;
										}
										t381 = core::mem::transmute::<[u32; 32], R<2>>(t383);
									} else {
										t381 = i8c672693af5a6bcf(l, lid0, t375, t9.as_ptr() as *const u8, 0u32, x24);
									}
									x26 = t381;
									let t388 = addrs_w(x26, t375);
									let t389 = x26 + splat64(4u64);
									let t390: [usize; 16] = core::array::from_fn(|j| t388[j].wrapping_add(4u64 as u64 as usize));
									let t391 = ldj_u32(|j| (t390[j] as *const u8) as *const u8);
									let t392: R<1> = R([vceqq_u32(t391[0], t0[0])]);
									let t393 = x26 + splat64(0u64);
									let t394: [usize; 16] = core::array::from_fn(|j| t388[j].wrapping_add(0u64 as u64 as usize));
									let t395 = ldj_u32(|j| (t394[j] as *const u8) as *const u8);
									let t396 = ix_on(t375, t1);
									let t397 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t396, 200);
									let t398: R<1> = R([vceqq_u32(t395[0], t397[0])]);
									x27 = R([vandq_u32(t392[0], t398[0])]);
									x28 = 0u32;
									let mut t399 = t375;
									loop {
										let t400 = ix_on(t399, t1);
										let t401 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t400, 200);
										let t402 = splat(x28);
										let t403: R<1> = R([vcltq_u32(t402[0], t401[0])]);
										let t404: R<1> = R([vandq_u32(t403[0], x27[0])]);
										t399 = R([vandq_u32(t399[0], t404[0])]);
										if !any(&t399) { break; }
										let t405: R<1>;
										let t406 = bits(&t399);
										if t406.count_ones() <= 2 {
											let t407 = core::mem::transmute::<R<2>, [u32; 32]>(x26);
											let mut t408 = [0u32; 16];
											let mut t409 = t406;
											while t409 != 0 {
												let j = t409.trailing_zeros() as usize;
												t409 &= t409 - 1;
												let t410 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t407[16 + j] as u64) << 32 | t407[j] as u64) as usize as *const u8, x28);
												t408[j] = t410;
											}
											t405 = core::mem::transmute::<[u32; 16], R<1>>(t408);
										} else {
											let t411 = splat(x28);
											t405 = i71630803d8011a34(l, lid0, t399, x26, t411);
										}
										let t412: R<1>;
										let t413 = bits(&t399);
										if t413.count_ones() <= 2 {
											let mut t414 = [0u32; 16];
											let mut t415 = t413;
											while t415 != 0 {
												let j = t415.trailing_zeros() as usize;
												t415 &= t415 - 1;
												let t416 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x28);
												t414[j] = t416;
											}
											t412 = core::mem::transmute::<[u32; 16], R<1>>(t414);
										} else {
											let t417: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
											let t418: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
											let t419 = cat_w(lo(t417), lo(t418));
											let t420 = splat64(x0b as usize as u64) + t419;
											let t421 = cat_w(lo(t420), hi(t420));
											let t422 = splat(x28);
											t412 = i046cb95311d890c8(l, lid0, t399, t421, t422);
										}
										let t423: R<1> = R([vceqq_u32(t405[0], t412[0])]);
										x27 = R([vbslq_u32(t399[0], t423[0], x27[0])]);
										let t424: R<1> = R([vandq_u32(t399[0], live[0])]);
										let t425 = x28;
										x28 = x28.wrapping_add(1u32);
									}
									let t426: R<1> = R([vmvnq_u32(x27[0])]);
									let t427: R<1> = R([vandq_u32(t375[0], t426[0])]);
									if any(&t427) {
										t380 = R([vorrq_u32(t380[0], t427[0])]);
									}
									let t428: R<1> = R([vbicq_u32(vandq_u32(t375[0], live[0]), t380[0])]);
									if any(&t428) {
										x29 = splat64(2611923443488327891u64);
										x30 = 0u32;
										let mut t429 = t428;
										loop {
											let t430 = ix_on(t429, t1);
											let t431 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t430, 200);
											let t432 = splat(x30);
											let t433: R<1> = R([vcltq_u32(t432[0], t431[0])]);
											t429 = R([vandq_u32(t429[0], t433[0])]);
											if !any(&t429) { break; }
											let t434 = ix_on(t429, t10);
											let t435 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t434, 80);
											let t436: R<2>;
											let t437 = bits(&t429);
											if t437.count_ones() <= 2 {
												let mut t438 = [0u32; 32];
												let mut t439 = t437;
												while t439 != 0 {
													let j = t439.trailing_zeros() as usize;
													t439 &= t439 - 1;
													let t440 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x30);
													let t441: u64 = t440 as u64;
													t438[j] = t441 as u32;
													t438[16 + j] = (t441 >> 32) as u32;
												}
												t436 = core::mem::transmute::<[u32; 32], R<2>>(t438);
											} else {
												let t442: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
												let t443: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
												let t444 = cat_w(lo(t442), lo(t443));
												let t445 = splat64(x0b as usize as u64) + t444;
												let t446 = cat_w(lo(t445), hi(t445));
												t436 = ib7ea59d01a9d09cb(l, lid0, t429, t446, x30);
											}
											let t447: R<2>;
											let t448 = bits(&t429);
											if t448.count_ones() <= 2 {
												let t449 = core::mem::transmute::<R<2>, [u32; 32]>(t435);
												let t450 = core::mem::transmute::<R<2>, [u32; 32]>(x29);
												let t451 = core::mem::transmute::<R<2>, [u32; 32]>(t436);
												let mut t452 = [0u32; 32];
												let mut t453 = t448;
												while t453 != 0 {
													let j = t453.trailing_zeros() as usize;
													t453 &= t453 - 1;
													let t454 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), ((t449[16 + j] as u64) << 32 | t449[j] as u64) as usize as *const u8, 0u32, (t450[16 + j] as u64) << 32 | t450[j] as u64, (t451[16 + j] as u64) << 32 | t451[j] as u64);
													let t455: u64 = t454;
													t452[j] = t455 as u32;
													t452[16 + j] = (t455 >> 32) as u32;
												}
												t447 = core::mem::transmute::<[u32; 32], R<2>>(t452);
											} else {
												t447 = i9746db4fcee249a6(l, lid0, t429, t435, 0u32, x29, t436);
											}
											x29 = R(core::array::from_fn(|r| vbslq_u32(t429[0], t447[r], x29[r])));
											let t456: R<1> = R([vandq_u32(t429[0], live[0])]);
											let t457 = x30;
											x30 = x30.wrapping_add(1u32);
										}
										let t458 = ix_on(t428, t10);
										let t459 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t458, 80);
										let t460: R<2>;
										let t461 = bits(&t428);
										if t461.count_ones() <= 2 {
											let t462 = core::mem::transmute::<R<2>, [u32; 32]>(t459);
											let t463 = core::mem::transmute::<R<2>, [u32; 32]>(x29);
											let mut t464 = [0u32; 32];
											let mut t465 = t461;
											while t465 != 0 {
												let j = t465.trailing_zeros() as usize;
												t465 &= t465 - 1;
												let t466 = i3d892b08e7df27b8(l, lid0, splat(u32::MAX), ((t462[16 + j] as u64) << 32 | t462[j] as u64) as usize as *const u8, 0u32, x24, (t463[16 + j] as u64) << 32 | t463[j] as u64);
												let t467: u64 = t466;
												t464[j] = t467 as u32;
												t464[16 + j] = (t467 >> 32) as u32;
											}
											t460 = core::mem::transmute::<[u32; 32], R<2>>(t464);
										} else {
											t460 = ic27d7adb93d375ca(l, lid0, t428, t459, 0u32, x24, x29);
										}
										let t468: R<1> = R([t460[0]]);
										x16 = R([vbslq_u32(t428[0], t468[0], x16[0])]);
									}
									let t469: R<1> = R([vandq_u32(t375[0], live[0])]);
									let t470 = x24;
									x24 = x24.wrapping_add(1u32);
								}
								let t471: R<1> = R([vceqq_u32(x16[0], t4[0])]);
								let mut t472 = Z1;
								let t473: R<1> = R([vandq_u32(t239[0], t471[0])]);
								let t474: R<1> = R([vbicq_u32(t239[0], t471[0])]);
								{
									t472 = R([vbslq_u32(t473[0], x5[0], t472[0])]);
								}
								{
									t472 = R([vbslq_u32(t474[0], x16[0], t472[0])]);
								}
								let t475: R<1> = R([vaddq_u32(x1[0], t472[0])]);
								x1 = R([vbslq_u32(t239[0], t475[0], x1[0])]);
							}
						}
					}
				}
			}
		}
		let t476: R<1> = R([vandq_u32(t3[0], live[0])]);
	}
	res = x1;
	return res;
}

/// `merge_enc_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1ef462593e5998a(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_88: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
	let t5 = i8529fe52b165be2c(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_88 = (t5.as_ptr().wrapping_add(88) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = x9_100.wrapping_mul(x9_88);
	}
	res = t7;
	return res;
}

/// `delta_sort_to`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1f0ea6a60d20ef6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<1>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(x1.wrapping_add(4u32) as u64);
	let t1 = lda_u32(t0, live);
	let t2 = Z1;
	let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		t4 = R([vbslq_u32(t5[0], x2[0], t4[0])]);
	}
	{
		t4 = R([vbslq_u32(t6[0], x3[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `clif_f16_end_stated`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib237630f2c2650c3(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = if5c15a5f41bac35a(l, lid0, live, x0, x1, x2);
	let t1 = i64c15a4f7fd4d551(l, lid0, live, x0, x1, x2);
	res = R([vaddq_u32(t0[0], t1[0])]);
	return res;
}

/// `wave_join_scan_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib23c8af41955c588(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `src_rank`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib23f82b674b10e68(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: u32) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	let t0 = iota(x2);
	let t1 = splat(!63u32);
	x3 = R([vandq_u32(t0[0], t1[0])]);
	let t2 = splat(64u32);
	let t3: R<1> = R([vaddq_u32(x3[0], t2[0])]);
	let t4: R<1> = R([vcltq_u32(t3[0], x1[0])]);
	let mut t5 = Z1;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t8: R<1> = R([vaddq_u32(x3[0], t2[0])]);
		t5 = R([vbslq_u32(t6[0], t8[0], t5[0])]);
	}
	{
		t5 = R([vbslq_u32(t7[0], x1[0], t5[0])]);
	}
	x4 = t5;
	x5 = x3;
	x6 = x3;
	let mut t9 = live;
	loop {
		let t10: R<1> = R([vcltq_u32(x6[0], x4[0])]);
		t9 = R([vandq_u32(t9[0], t10[0])]);
		if !any(&t9) { break; }
		let t11: R<1> = R([vcneq_u32(x6[0], t0[0])]);
		let t12: R<1> = R([vandq_u32(t9[0], t11[0])]);
		let mut t13: R<1> = t11;
		if any(&t12) {
			let t14 = i1e0a64b973fb2d51(l, lid0, t12, x0b, x0i, x6, t0);
			t13 = R([vbslq_u32(t12[0], t14[0], t13[0])]);
		}
		let mut t15 = Z1;
		let t16: R<1> = R([vandq_u32(t9[0], t13[0])]);
		let t17: R<1> = R([vbicq_u32(t9[0], t13[0])]);
		{
			let t18 = splat(1u32);
			t15 = R([vbslq_u32(t16[0], t18[0], t15[0])]);
		}
		{
			let t19 = Z1;
			t15 = R([vbslq_u32(t17[0], t19[0], t15[0])]);
		}
		let t20: R<1> = R([vaddq_u32(x5[0], t15[0])]);
		x5 = R([vbslq_u32(t9[0], t20[0], x5[0])]);
		let t21: R<1> = R([vandq_u32(t9[0], live[0])]);
		let t22 = splat(1u32);
		let t23: R<1> = R([vaddq_u32(x6[0], t22[0])]);
		let t24 = x6;
		x6 = t23;
	}
	res = x5;
	return res;
}

/// `consolidate_ranks_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib24dfdad8c44da5f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i52bef7f27a93e5d6(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i52bef7f27a93e5d6(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `runs_set`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib268247b768f5e80(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<2>) {
	let mut x4 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t2 = splat(472u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = x0 + cat_w(t4, Z1);
	x4 = lda_u64(t5, live);
	let t6 = splat(376u32);
	let t7: R<1> = R([vaddq_u32(t6[0], x2[0])]);
	let t8: R<1> = R([t7[0]]);
	let t9 = x0 + cat_w(t8, Z1);
	let t10 = lda_u8(t9, live);
	let t11 = Z1;
	let t12: R<1> = R([vcneq_u32(t10[0], t11[0])]);
	let t13: R<1> = R([vandq_u32(t12[0], live[0])]);
	if any(&t13) {
		let t14: R<1> = R([vmulq_u32(t0[0], x1[0])]);
		let t15: R<1> = R([t14[0]]);
		let t16 = x4 + cat_w(t15, Z1);
		let t17 = x0 + t16;
		sta_u64(t17, live, x3);
	} else {
		let t18: R<1> = R([x3[0]]);
		let t19 = splat(4u32);
		let t20: R<1> = R([vmulq_u32(t19[0], x1[0])]);
		let t21: R<1> = R([t20[0]]);
		let t22 = x4 + cat_w(t21, Z1);
		let t23 = x0 + t22;
		sta_u32(t23, live, t18);
	}
}

/// `probe_cmp`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib276200924900654(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2: R<1> = R([vcltq_u32(t1[0], x3[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<1>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t6 = [0u32; 16];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), ((t5[16 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = core::mem::transmute::<[u32; 16], R<1>>(t6);
		} else {
			let t9 = splat(x4);
			t3 = i046cb95311d890c8(l, lid0, t0, x0, t9);
		}
		x5 = if6376ba454eaeba6(l, lid0, t0, x1b, x1i, x2, t3);
		let t10: R<2>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t13 = [0u32; 32];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[16 + j] = (t16 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 32], R<2>>(t13);
		} else {
			t10 = ib7ea59d01a9d09cb(l, lid0, t0, x0, x4);
		}
		x6 = t10;
		let t17 = ne64(x5, x6);
		let t18: R<1> = R([vandq_u32(t0[0], t17[0])]);
		{
			let t19 = lt64s(x5, x6);
			let mut t20 = Z1;
			let t21: R<1> = R([vandq_u32(t18[0], t19[0])]);
			let t22: R<1> = R([vbicq_u32(t18[0], t19[0])]);
			{
				let t23 = splat((-1i32) as u32);
				t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
			}
			{
				let t24 = splat(1i32 as u32);
				t20 = R([vbslq_u32(t22[0], t24[0], t20[0])]);
			}
			res = R([vbslq_u32(t18[0], t20[0], res[0])]);
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		let t25: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t27 = splat(0i32 as u32);
		res = R([vbslq_u32(live[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `merge_encsum_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib2854ab7c4498b46(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i2c9bed2bcd406934(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ifaf1a6fbb6f826b8(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = i32aaf0d32a4883b4(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		i309c1cab34a7df9e(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `i128_sub`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib29e4f83c8341f90(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32) -> [[u8; 16]; 16] {
    let a0: u64 = (x0 as *const u64).read_unaligned();
    let a1: i64 = (x0.wrapping_add(8usize) as *const i64).read_unaligned();
	let [mut x2_0, mut x2_8] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 16]; 16] = [[0u8; 16]; 16];
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 16);
	x2_0 = splat64(a0) - t2;
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t3, 16);
	let t5 = splat64(a1 as u64) - t4;
	let t6 = ix_on(live, t0);
	let t7 = ld_u64(x1b as *const u8, t6, 16);
	let t8 = lt64(splat64(a0), t7);
	let mut t9 = Z1;
	let t10: R<1> = R([vandq_u32(live[0], t8[0])]);
	let t11: R<1> = R([vbicq_u32(live[0], t8[0])]);
	{
		let t12 = splat(1u32);
		t9 = R([vbslq_u32(t10[0], t12[0], t9[0])]);
	}
	{
		let t13 = Z1;
		t9 = R([vbslq_u32(t11[0], t13[0], t9[0])]);
	}
	let t14: R<1> = R([t9[0]]);
	x2_8 = t5 - cat_w(t14, Z1);
	let mut t15 = [[0u8; 16]; 16];
	let t16 = core::mem::transmute::<R<2>, [u32; 32]>(x2_0);
	let t17 = core::mem::transmute::<R<2>, [u32; 32]>(x2_8);
	for j in 0..16 { (t15[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t16[16 + j] as u64) << 32 | t16[j] as u64); (t15[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t17[16 + j] as u64) << 32 | t17[j] as u64) as i64); }
	for j in 0..16 { { res[j] = (((t15.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `drop_parts_drop_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib353c1c724f0e273(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x18 = [0u8; 5200];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: i64 = 0;
	let [mut x21, mut x24, mut x27, mut x28_0, mut x28_4] = [Z1; 5];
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
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const i64).read_unaligned();
	x16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x19 = i1a47a14b5a70c5b7(l, lid0, arg0, x15_0 as u32, x18.as_mut_ptr() as *const u8);
	x20 = i2f8ba3661375c634(l, lid0, x16);
	let t15 = Z1;
	x21 = t15;
	x22 = x9;
	loop {
		let t16 = iota(x22);
		let t17 = splat(x20);
		let t18: R<1> = R([vcltq_u32(t16[0], t17[0])]);
		if !all(&t18) { break; }
		let t19 = i76edd25a652fc16c(l, lid0, splat(u32::MAX), x16, x22);
		let t20 = i2982224e5442c4f3(l, lid0, splat(u32::MAX), x18.as_mut_ptr() as *const u8, x19, t19, 0u64 as u64 as usize as *const u8, t15, 0i32);
		x21 = R([vaddq_u32(x21[0], t20[0])]);
		x22 = x22.wrapping_add(x10);
	}
	let mut t21 = live;
	loop {
		let t22 = iota(x22);
		let t23 = splat(x20);
		let t24: R<1> = R([vcltq_u32(t22[0], t23[0])]);
		t21 = R([vandq_u32(t21[0], t24[0])]);
		if !any(&t21) { break; }
		let t25: R<2>;
		let t26 = bits(&t21);
		if t26.count_ones() <= 2 {
			let mut t27 = [0u32; 32];
			let mut t28 = t26;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = ic7474d6b40a5db1b(l, lid0, x16, x22.wrapping_add(j as u32));
				let t30: u64 = t29 as u64;
				t27[j] = t30 as u32;
				t27[16 + j] = (t30 >> 32) as u32;
			}
			t25 = core::mem::transmute::<[u32; 32], R<2>>(t27);
		} else {
			t25 = i76edd25a652fc16c(l, lid0, t21, x16, x22);
		}
		let t31 = i2982224e5442c4f3(l, lid0, t21, x18.as_mut_ptr() as *const u8, x19, t25, 0u64 as u64 as usize as *const u8, t15, 0i32);
		let t32: R<1> = R([vaddq_u32(x21[0], t31[0])]);
		x21 = R([vbslq_u32(t21[0], t32[0], x21[0])]);
		let t33: R<1> = R([vandq_u32(t21[0], live[0])]);
		x22 = x22.wrapping_add(x10);
	}
	let t34 = i1900aeba042390b3(l, lid0, splat(u32::MAX), x21, x9, x10, arg8);
	x21 = splat(t34);
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
	} else {
		let t35 = iota(x9);
		let t36: R<1> = R([vceqq_u32(t35[0], t15[0])]);
		let t37: R<1> = R([vandq_u32(live[0], t36[0])]);
		{
			let t38 = splat64(x17 as usize as u64);
			let t39 = i5867f467bf142651(l, lid0, t37, t38, x21);
			let t40 = bits(&t37);
			if t40 != 0 {
			    let j = 31 - t40.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t39)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x23 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x24 = t15;
	if ((x23) == (4294967295u32)) {
		return;
	}
	x25 = 0u32;
	loop {
		if !(x25 < x20) { break; }
		x26 = x9.wrapping_add(x25);
		let t41 = iota(x26);
		let t42 = splat(x20);
		let t43: R<1> = R([vcltq_u32(t41[0], t42[0])]);
		let mut t44 = Z1;
		let t45: R<1> = R([vmvnq_u32(t43[0])]);
		if any(&t43) {
			let t46: R<2>;
			let t47 = bits(&t43);
			if t47.count_ones() <= 2 {
				let mut t48 = [0u32; 32];
				let mut t49 = t47;
				while t49 != 0 {
					let j = t49.trailing_zeros() as usize;
					t49 &= t49 - 1;
					let t50 = ic7474d6b40a5db1b(l, lid0, x16, x26.wrapping_add(j as u32));
					let t51: u64 = t50 as u64;
					t48[j] = t51 as u32;
					t48[16 + j] = (t51 >> 32) as u32;
				}
				t46 = core::mem::transmute::<[u32; 32], R<2>>(t48);
			} else {
				t46 = i76edd25a652fc16c(l, lid0, t43, x16, x26);
			}
			let t52 = i2982224e5442c4f3(l, lid0, t43, x18.as_mut_ptr() as *const u8, x19, t46, 0u64 as u64 as usize as *const u8, t15, 0i32);
			t44 = R([vbslq_u32(t43[0], t52[0], t44[0])]);
		}
		{
			t44 = R([vbslq_u32(t45[0], t15[0], t44[0])]);
		}
		x27 = t44;
		let t53 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		let t54 = iota(0u32);
		x28_0 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t54, 8);
		x28_4 = ld_u32((t53.as_ptr() as *const u8).wrapping_add(4) as *const u8, t54, 8);
		let t55: R<1> = R([vcneq_u32(x27[0], t15[0])]);
		if any(&t55) {
			let t56: R<2>;
			let t57 = bits(&t55);
			if t57.count_ones() <= 2 {
				let mut t58 = [0u32; 32];
				let mut t59 = t57;
				while t59 != 0 {
					let j = t59.trailing_zeros() as usize;
					t59 &= t59 - 1;
					let t60 = ic7474d6b40a5db1b(l, lid0, x16, x26.wrapping_add(j as u32));
					let t61: u64 = t60 as u64;
					t58[j] = t61 as u32;
					t58[16 + j] = (t61 >> 32) as u32;
				}
				t56 = core::mem::transmute::<[u32; 32], R<2>>(t58);
			} else {
				t56 = i76edd25a652fc16c(l, lid0, t55, x16, x26);
			}
			let t62 = splat(x23);
			let t63: R<1> = R([vaddq_u32(t62[0], x24[0])]);
			let t64: R<1> = R([vaddq_u32(t63[0], x28_0[0])]);
			let t65 = i2982224e5442c4f3(l, lid0, t55, x18.as_mut_ptr() as *const u8, x19, t56, x17, t64, x15_8 as i32);
		}
		x24 = R([vaddq_u32(x24[0], x28_4[0])]);
		x25 = x25.wrapping_add(x10);
	}
}

/// `atom_is`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib3b9fd08be03e819(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: *const u8) -> R<1> {
    let a0: u32 = (x2.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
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
	x6 = splat(a0);
	let mut t13 = live;
	loop {
		let t14 = ibe52f8ac600b8d44(l, lid0, t13, x2, &mut x6, &mut x7);
		x8 = R([vbslq_u32(t13[0], t14[0], x8[0])]);
		let t15: R<1> = R([vcneq_u32(t14[0], t0[0])]);
		let t16 = splat(4294967295u32);
		let t17: R<1> = R([vcneq_u32(x8[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(t15[0], t17[0])]);
		t13 = R([vandq_u32(t13[0], t18[0])]);
		if !any(&t13) { break; }
		x9 = 0u32;
		let mut t19 = t13;
		loop {
			let t20 = splat(x9);
			let t21: R<1> = R([vcltq_u32(t20[0], x8[0])]);
			t19 = R([vandq_u32(t19[0], t21[0])]);
			if !any(&t19) { break; }
			let t22: R<1> = R([vcgeq_u32(x4[0], x5[0])]);
			let t23 = splat(x3);
			let t24: R<1> = R([vaddq_u32(t23[0], x4[0])]);
			let t25 = ix_on(t19, t24);
			let t26 = ld_u8(a1 as *const u8, t25, 1);
			let t27: R<1> = R([vshlq_u32(x7[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))]);
			let t28 = splat(255u32);
			let t29: R<1> = R([vandq_u32(t27[0], t28[0])]);
			let t30: R<1> = R([vcneq_u32(t26[0], t29[0])]);
			let t31: R<1> = R([vorrq_u32(t22[0], t30[0])]);
			let t32: R<1> = R([vandq_u32(t31[0], t19[0])]);
			if any(&t32) {
				let t33 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t19[0], t33[0], res[0])]);
				live = R([vbicq_u32(live[0], t19[0])]);
			}
			let t34: R<1> = R([vandq_u32(t19[0], live[0])]);
			let t35 = x9;
			x9 = x9.wrapping_add(1u32);
			let t36 = x4;
			x4 = R([vsubq_u32(x4[0], t34[0])]);
			t19 = R([vandq_u32(t19[0], live[0])]);
		}
		t13 = R([vandq_u32(t13[0], live[0])]);
	}
	if any(&live) {
		let t37: R<1> = R([vceqq_u32(x8[0], t0[0])]);
		let t38: R<1> = R([vceqq_u32(x4[0], x5[0])]);
		let t39: R<1> = R([vandq_u32(t37[0], t38[0])]);
		res = R([vbslq_u32(live[0], t39[0], res[0])]);
		return res;
	}
	res
}

/// `consolidate_xpasses_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib3c0f76c4a5458d5(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		let t6 = ia4a1ab86f8177c7b(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t5);
		let t7 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t8 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t9 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t10: u32 = (t7.as_ptr() as *const u32).read_unaligned().wrapping_add((t8.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t9);
		let t11 = ia4a1ab86f8177c7b(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, t10);
		t4 = t6.wrapping_add(t11);
	}
	res = t4;
	return res;
}

/// `consolidate_header_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib3c1bdbed2da17b5(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ib561f31ac89c0197(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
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

/// `wave_retract_scan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib3e90e67ec6e371b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iabf9c24c955fa955(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iabf9c24c955fa955(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `blob_find`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib45905a35e4c5484(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: &mut [R<2>; 4], x3: &mut [R<1>; 3]) -> R<1> {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = ia7073a4280ffd25b(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	x5 = i6cb0836d9d763abb(l, lid0, live, t1.as_ptr());
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4: R<1> = R([vcneq_u32(x5[0], t3[0])]);
		t2 = R([vandq_u32(t2[0], t4[0])]);
		if !any(&t2) { break; }
		let mut t5 = Z1;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t6 = t2;
		loop {
			let t7: R<1> = R([vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[0])]);
			t6 = R([vandq_u32(t6[0], t7[0])]);
			if !any(&t6) { break; }
			let t8 = splat(x7);
			let t9 = i3bf13aff7ca7e8c9(l, lid0, t6, x0, x1, x5, t8);
			let t10 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t11 = eq64(t9, (*x2)[t10]);
			x6 = R([vbslq_u32(t6[0], t11[0], x6[0])]);
			let t12: R<1> = R([vandq_u32(t6[0], live[0])]);
			let t13 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t14: R<1> = R([vmvnq_u32(x6[0])]);
		let t15: R<1> = R([vandq_u32(t2[0], t14[0])]);
		if any(&t15) {
			t5 = R([vorrq_u32(t5[0], t15[0])]);
		}
		let t16: R<1> = R([vbicq_u32(vandq_u32(t2[0], live[0]), t5[0])]);
		if any(&t16) {
			let t17 = splat(4u32);
			let t18 = i3bf13aff7ca7e8c9(l, lid0, t16, x0, x1, x5, t17);
			let t19: R<1> = R([t18[0]]);
			(*x3)[0] = R([vbslq_u32(t16[0], t19[0], (*x3)[0][0])]);
			let t20 = splat(5u32);
			let t21 = i3bf13aff7ca7e8c9(l, lid0, t16, x0, x1, x5, t20);
			let t22: R<1> = R([t21[0]]);
			(*x3)[1] = R([vbslq_u32(t16[0], t22[0], (*x3)[1][0])]);
			let t23 = splat(6u32);
			let t24 = i3bf13aff7ca7e8c9(l, lid0, t16, x0, x1, x5, t23);
			let t25: R<1> = R([t24[0]]);
			(*x3)[2] = R([vbslq_u32(t16[0], t25[0], (*x3)[2][0])]);
			let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t16[0], t26[0], res[0])]);
			live = R([vbicq_u32(live[0], t16[0])]);
		}
		let t27: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t28 = i6cb0836d9d763abb(l, lid0, t27, t1.as_ptr());
		x5 = R([vbslq_u32(t27[0], t28[0], x5[0])]);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t29[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_chain_at`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib46858e26e0899ab(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(((x0.wrapping_add(488usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `atoms_word`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4824771414547f4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add((a1.wrapping_add(x1) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `clif_f16_columns`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib498fee022009f6d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	res = ibec2856a1e328437(l, lid0, live, x0, x1, 20u32.wrapping_add(4u32.wrapping_mul(x2)));
	return res;
}

/// `bloom_word_at`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4adb661bec0d8ed(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i9868e50c257ca2a9(l, lid0, live, x1, x3.checked_div(x2).unwrap_or(0));
	x4 = (x0.wrapping_add((400u32.wrapping_add(8u32.wrapping_mul(t0)) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t1 = idbd574e8f70b9cd0(l, lid0, live, x0, x4, 8u32);
	res = t1.wrapping_add(8u32.wrapping_mul(x3.checked_rem(x2).unwrap_or(0)));
	return res;
}

/// `ch_bound`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4ba6d4e10d9f135(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: R<2>) -> R<1> {
	let mut x6: u32 = 0;
	let [mut x4, mut x5, mut x7] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = splat(12u32);
	let mut t0 = live;
	loop {
		let t1: R<1> = R([vcltq_u32(x4[0], x2[0])]);
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2 = splat(2u32);
		let t3: R<1> = R([vaddq_u32(x4[0], t2[0])]);
		let t4 = splat(4u32);
		let t5: R<1> = R([vmulq_u32(t4[0], t3[0])]);
		let t6: R<1> = R([vaddq_u32(x1[0], t5[0])]);
		let t7 = ix_on(t0, t6);
		x5 = ld_u32(x0 as *const u8, t7, 1);
		x6 = 0u32;
		let mut t8 = t0;
		loop {
			let t9 = splat(x6);
			let t10: R<1> = R([vcltq_u32(t9[0], x5[0])]);
			t8 = R([vandq_u32(t8[0], t10[0])]);
			if !any(&t8) { break; }
			let t11 = splat(8u32);
			let t12: R<1> = R([vaddq_u32(x4[0], t11[0])]);
			let t13 = splat(4u32.wrapping_mul(x6));
			x7 = R([vaddq_u32(t12[0], t13[0])]);
			let t14: R<1> = R([vcgeq_u32(x7[0], x2[0])]);
			let t15: R<1> = R([vandq_u32(t8[0], t14[0])]);
			{
				let t16 = splat(4294967295u32);
				res = R([vbslq_u32(t15[0], t16[0], res[0])]);
				live = R([vbicq_u32(live[0], t15[0])]);
			}
			let t17: R<1> = R([vandq_u32(t8[0], live[0])]);
			if any(&t17) {
				let t18: R<1> = R([vmulq_u32(t4[0], x7[0])]);
				let t19: R<1> = R([vaddq_u32(x1[0], t18[0])]);
				let t20 = ix_on(t17, t19);
				let t21 = ld_u32(x0 as *const u8, t20, 1);
				let t22 = splat(1u32);
				let t23: R<1> = R([vceqq_u32(t21[0], t22[0])]);
				let t24: R<1> = R([vandq_u32(t17[0], t23[0])]);
				let mut t25: R<1> = t23;
				if any(&t24) {
					let t26: R<1> = R([vaddq_u32(x7[0], t2[0])]);
					let t27: R<2>;
					let t28 = bits(&t24);
					if t28.count_ones() <= 2 {
						let t29 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
						let t30 = core::mem::transmute::<R<1>, [u32; 16]>(t26);
						let mut t31 = [0u32; 32];
						let mut t32 = t28;
						while t32 != 0 {
							let j = t32.trailing_zeros() as usize;
							t32 &= t32 - 1;
							let t33 = i0adfd6447a528047(l, lid0, splat(u32::MAX), x0, t29[j], t30[j]);
							let t34: u64 = t33 as u64;
							t31[j] = t34 as u32;
							t31[16 + j] = (t34 >> 32) as u32;
						}
						t27 = core::mem::transmute::<[u32; 32], R<2>>(t31);
					} else {
						t27 = i408024fafb680a6c(l, lid0, t24, x0, x1, t26);
					}
					let t35 = eq64(t27, x3);
					t25 = R([vbslq_u32(t24[0], t35[0], t25[0])]);
				}
				let t36: R<1> = R([vandq_u32(t17[0], t25[0])]);
				{
					res = R([vbslq_u32(t36[0], x7[0], res[0])]);
					live = R([vbicq_u32(live[0], t36[0])]);
				}
			}
			let t37: R<1> = R([vandq_u32(t8[0], live[0])]);
			let t38 = x6;
			x6 = x6.wrapping_add(1u32);
			t8 = R([vandq_u32(t8[0], live[0])]);
		}
		let t39: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t39) {
			let t40: R<1> = R([vmulq_u32(t4[0], x5[0])]);
			let t41 = splat(8u32);
			let t42: R<1> = R([vaddq_u32(t41[0], t40[0])]);
			x4 = R([vaddq_u32(x4[0], t42[0])]);
		}
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t43 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t43[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `chunk_rows`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4bfce1b1ede9047(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = 1u64.wrapping_shl((x1.wrapping_add(x0.checked_div(4u32).unwrap_or(0)).wrapping_sub(2u32) as u64) as u32);
	return res;
}

/// `wv_own_set_chain`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4d838bf73f2190d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let [mut x1, mut x2, mut x3, mut x4] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 88);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 88);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t5, 88);
	let t7 = Z1;
	let t8 = i5eb6b67aede8ef98(l, lid0, live, t4, t6, t7);
	let t9: R<1> = R([t8[0]]);
	let t10 = t2 + cat_w(t9, Z1);
	x1 = lda_u32(t10, live);
	let t11 = ix_on(live, t0);
	let t12 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t11, 88);
	let t13 = ix_on(live, t0);
	let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 88);
	let t15 = ix_on(live, t0);
	let t16 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t15, 88);
	let t17 = i8b008846a4031683(l, lid0, live, t16, x1);
	let t18 = splat(24u32);
	let t19: R<1> = R([vaddq_u32(t17[0], t18[0])]);
	let t20: R<1> = R([t19[0]]);
	let t21 = t14 + cat_w(t20, Z1);
	let t22 = lda_u32(t21, live);
	x2 = iec8b658c75863f83(l, lid0, live, t12, x1, t22);
	let t23 = ix_on(live, t0);
	let t24 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t23, 88);
	let t25 = ie3f59bb709e17b41(l, lid0, live, t24, x2);
	let t26 = splat(6u32);
	let t27: R<1> = R([vcneq_u32(t25[0], t26[0])]);
	let t28: R<1> = R([vbicq_u32(live[0], t27[0])]);
	let mut t29: R<1> = t27;
	if any(&t28) {
		let t30 = ix_on(t28, t0);
		let t31 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t30, 88);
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
		let t42 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t41, 88);
		let t43 = ix_on(live, t0);
		let t44 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t43, 88);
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
			let t65 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t64, 88);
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
					let t72: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t73 = icdb8a3469405e6fc(l, lid0, splat(u32::MAX), ((t68[16 + j] as u64) << 32 | t68[j] as u64) as usize as *const u8, t72, t69[j]);
					t70[j] = t73;
				}
				t66 = core::mem::transmute::<[u32; 16], R<1>>(t70);
			} else {
				t66 = ie2eafda16d6e3230(l, lid0, t63, t65, x0b.wrapping_add(40u64 as usize), x0i, x3);
			}
			t61 = R([vbslq_u32(t63[0], t66[0], t61[0])]);
		}
		x4 = t61;
		let t74: R<1> = R([vcneq_u32(x4[0], t59[0])]);
		let t75: R<1> = R([vandq_u32(live[0], t74[0])]);
		let mut t76: R<1> = t74;
		if any(&t75) {
			let t77 = ix_on(t75, t0);
			let t78 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t77, 88);
			let t79 = ix_on(t75, t0);
			let t80 = ld_u32(x0b.wrapping_add(40u64 as usize).wrapping_add(28u64 as usize) as *const u8, t79, 88);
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

/// `shape_ix_kind`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib506404988dba191(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(64u32.wrapping_add(x1.wrapping_mul(16u32)) as u64);
	res = lda_u32(t0, live);
	return res;
}

/// `chunks_hold`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib50a5158d0793bd1(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<2> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z2;
	x2 = R([vshlq_u32(x0[0], vdupq_n_s32(-2))]);
	let t0: R<1> = R([x2[0]]);
	let t1 = shlv64(splat64(1u64), t0);
	let t2 = t1 - splat64(1u64);
	let t3: R<1> = R([x1[0]]);
	let t4 = shlv64(t2, t3);
	let t5: R<1> = R([vandq_u32(x0[0], vdupq_n_u32(3u32))]);
	let t6 = i75b98f2d17020c08(l, lid0, live, x0, x1);
	let t7: R<1> = R([t5[0]]);
	let t8 = cat_w(t7, Z1) * t6;
	res = t4 + t8;
	return res;
}

/// `room_of_room_of_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib550417de00f533e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x19: [R<1>; 8] = [Z1; 8];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: *const u8 = core::ptr::null();
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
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
	x15 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x20 = 0u32;
	x21 = 0u32;
	loop {
		if !(x21 < 8u32) { break; }
		let t15 = (x21 as u64).wrapping_mul(4u64) as usize / 4;
		let t16 = Z1;
		x19[t15] = t16;
		let t17 = x21;
		x21 = x21.wrapping_add(1u32);
	}
	x22 = i2f8ba3661375c634(l, lid0, x16);
	x23 = x9;
	loop {
		let t18 = iota(x23);
		let t19 = splat(x22);
		let t20: R<1> = R([vcltq_u32(t18[0], t19[0])]);
		if !all(&t20) { break; }
		let t21 = i76edd25a652fc16c(l, lid0, splat(u32::MAX), x16, x23);
		let t22: R<1> = R([t21[0]]);
		let t23 = splat(u32::MAX);
		ia932ea93d56d8e5c(l, lid0, t23, x15, t22, &mut x19);
		x23 = x23.wrapping_add(x10);
	}
	let mut t24 = live;
	loop {
		let t25 = iota(x23);
		let t26 = splat(x22);
		let t27: R<1> = R([vcltq_u32(t25[0], t26[0])]);
		t24 = R([vandq_u32(t24[0], t27[0])]);
		if !any(&t24) { break; }
		let t28: R<2>;
		let t29 = bits(&t24);
		if t29.count_ones() <= 2 {
			let mut t30 = [0u32; 32];
			let mut t31 = t29;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = ic7474d6b40a5db1b(l, lid0, x16, x23.wrapping_add(j as u32));
				let t33: u64 = t32 as u64;
				t30[j] = t33 as u32;
				t30[16 + j] = (t33 >> 32) as u32;
			}
			t28 = core::mem::transmute::<[u32; 32], R<2>>(t30);
		} else {
			t28 = i76edd25a652fc16c(l, lid0, t24, x16, x23);
		}
		let t34: R<1> = R([t28[0]]);
		ia932ea93d56d8e5c(l, lid0, t24, x15, t34, &mut x19);
		let t35: R<1> = R([vandq_u32(t24[0], live[0])]);
		x23 = x23.wrapping_add(x10);
	}
	x20 = (x17.wrapping_add(344usize) as *const u64).read_unaligned() as u32;
	x24 = 0u32;
	loop {
		if !(x24 < 8u32) { break; }
		let t36 = (x24 as u64).wrapping_mul(4u64) as usize / 4;
		x25 = i1900aeba042390b3(l, lid0, splat(u32::MAX), x19[t36], x9, x10, arg8);
		if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
		} else {
			let t37 = iota(x9);
			let t38 = Z1;
			let t39: R<1> = R([vceqq_u32(t37[0], t38[0])]);
			let t40: R<1> = R([vandq_u32(live[0], t39[0])]);
			{
				if any(&t40) { (x18.wrapping_add((320u32.wrapping_add(8u32.wrapping_mul(x24)) as u64) as usize) as *mut u64).write_unaligned((x25 as u64).wrapping_add(x20 as u64)); }
			}
		}
		let t41 = x24;
		x24 = x24.wrapping_add(1u32);
	}
}

/// `consolidate_header_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib561f31ac89c0197(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `merge_rowsout_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib56309649d65f335(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i2c9bed2bcd406934(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ifaf1a6fbb6f826b8(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = iafa774092d0910a3(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t21: R<1> = R([vcltq_u32(t0[0], t20[0])]);
		let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
		if any(&t22) {
			i500df10002d6a083(l, lid0, t22, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
			i2ddc7f752d2f5ae6(l, lid0, t22, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
		}
		let t23 = i62c20ef25663bf5f(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t24 = ix_on(live, t13);
		let t25 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 216);
		let t26 = i62c20ef25663bf5f(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t13);
		let t28 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t27, 216);
		let t29: R<1> = R([vaddq_u32(t25[0], t28[0])]);
		let t30 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t31: R<1> = R([vmulq_u32(t29[0], t30[0])]);
		let t32: R<1> = R([vcltq_u32(t0[0], t31[0])]);
		let t33: R<1> = R([vandq_u32(live[0], t32[0])]);
		if any(&t33) {
			let t34 = i155971bb4d3d76a8(l, lid0, t33, t11.as_ptr() as *const u8, 0u32, x13);
			iad0fc2d4d1baf3af(l, lid0, t33, x13, t19.as_ptr() as *const u8, 0u32, t34.as_ptr() as *const u8, 0u32, x10);
		}
		let t35 = ix_on(live, t13);
		let t36 = ld_u64((t11.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t35, 40);
		let t37 = i74984a7de449e320(l, lid0, live, t36);
		let t38 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t39 = i385733f61a2e9b05(l, lid0, live, t38);
		let t40: R<1> = R([vmulq_u32(t37[0], t39[0])]);
		let t41: R<1> = R([vcltq_u32(t0[0], t40[0])]);
		let t42: R<1> = R([vandq_u32(live[0], t41[0])]);
		if any(&t42) {
			let t43 = i155971bb4d3d76a8(l, lid0, t42, t11.as_ptr() as *const u8, 0u32, x13);
			let t44 = bits(&t42);
			if t44.count_ones() <= 2 {
				let mut t45 = t44;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46: *const u8 = ((t11.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t47: *const u8 = ((t43.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(304));
					ib772f7f6ddff1bdd(l, lid0, t46, x13, t47, x10.wrapping_add(j as u32));
				}
			} else {
				i31b8ae5722c732c1(l, lid0, t42, t11.as_ptr() as *const u8, 0u32, x13, t43.as_ptr() as *const u8, 0u32, x10);
			}
		}
	}
}

/// `enc_stats`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib58a6508ce371302(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [u8; 88] {
	let mut x2 = [0u8; 88];
	let mut live = k;
	let mut res: [u8; 88] = [0u8; 88];
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	let t1 = ld_u64(x0 as *const u8, t0, 1);
	let t2 = core::mem::transmute::<R<2>, [u32; 32]>(t1);
	let t3 = bits(&live);
	if t3 != 0 { let j = 31 - t3.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8) as *mut i64).write_unaligned(((t2[16 + j] as u64) << 32 | t2[j] as u64) as i64); }
	let t4 = splat(8u32);
	let t5: R<1> = R([vaddq_u32(x1[0], t4[0])]);
	let t6 = ix_on(live, t5);
	let t7 = ld_u64(x0 as *const u8, t6, 1);
	let t8 = core::mem::transmute::<R<2>, [u32; 32]>(t7);
	let t9 = bits(&live);
	if t9 != 0 { let j = 31 - t9.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut i64).write_unaligned(((t8[16 + j] as u64) << 32 | t8[j] as u64) as i64); }
	let t10 = splat(16u32);
	let t11: R<1> = R([vaddq_u32(x1[0], t10[0])]);
	let t12 = ix_on(live, t11);
	let t13 = ld_u64(x0 as *const u8, t12, 1);
	let t14 = core::mem::transmute::<R<2>, [u32; 32]>(t13);
	let t15 = bits(&live);
	if t15 != 0 { let j = 31 - t15.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u64).write_unaligned((t14[16 + j] as u64) << 32 | t14[j] as u64); }
	let t16 = splat(24u32);
	let t17: R<1> = R([vaddq_u32(x1[0], t16[0])]);
	let t18 = ix_on(live, t17);
	let t19 = ld_u64(x0 as *const u8, t18, 1);
	let t20 = core::mem::transmute::<R<2>, [u32; 32]>(t19);
	let t21 = bits(&live);
	if t21 != 0 { let j = 31 - t21.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(40usize).wrapping_add(8usize) as *mut i64).write_unaligned(((t20[16 + j] as u64) << 32 | t20[j] as u64) as i64); }
	let t22 = splat(32u32);
	let t23: R<1> = R([vaddq_u32(x1[0], t22[0])]);
	let t24 = ix_on(live, t23);
	let t25 = ld_u64(x0 as *const u8, t24, 1);
	let t26 = core::mem::transmute::<R<2>, [u32; 32]>(t25);
	let t27 = bits(&live);
	if t27 != 0 { let j = 31 - t27.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u64).write_unaligned((t26[16 + j] as u64) << 32 | t26[j] as u64); }
	let t28 = splat(40u32);
	let t29: R<1> = R([vaddq_u32(x1[0], t28[0])]);
	let t30 = ix_on(live, t29);
	let t31 = ld_u64(x0 as *const u8, t30, 1);
	let t32 = core::mem::transmute::<R<2>, [u32; 32]>(t31);
	let t33 = bits(&live);
	if t33 != 0 { let j = 31 - t33.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add(8usize) as *mut i64).write_unaligned(((t32[16 + j] as u64) << 32 | t32[j] as u64) as i64); }
	let t34 = splat(48u32);
	let t35: R<1> = R([vaddq_u32(x1[0], t34[0])]);
	let t36 = ix_on(live, t35);
	let t37 = ld_u64(x0 as *const u8, t36, 1);
	let t38 = core::mem::transmute::<R<2>, [u32; 32]>(t37);
	let t39 = bits(&live);
	if t39 != 0 { let j = 31 - t39.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u64).write_unaligned((t38[16 + j] as u64) << 32 | t38[j] as u64); }
	let t40 = splat(56u32);
	let t41: R<1> = R([vaddq_u32(x1[0], t40[0])]);
	let t42 = ix_on(live, t41);
	let t43 = ld_u32(x0 as *const u8, t42, 1);
	let t44 = bits(&live);
	if t44 != 0 {
	    let j = 31 - t44.leading_zeros() as usize;
	    ((x2.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t43)[j]);
	}
	let t45 = splat(60u32);
	let t46: R<1> = R([vaddq_u32(x1[0], t45[0])]);
	let t47 = ix_on(live, t46);
	let t48 = ld_u32(x0 as *const u8, t47, 1);
	let t49 = bits(&live);
	if t49 != 0 {
	    let j = 31 - t49.leading_zeros() as usize;
	    ((x2.as_mut_ptr() as *const u8).wrapping_add(84usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t48)[j]);
	}
	let t50 = splat(64u32);
	let t51: R<1> = R([vaddq_u32(x1[0], t50[0])]);
	let t52 = ix_on(live, t51);
	let t53 = ld_u64(x0 as *const u8, t52, 1);
	let t54 = core::mem::transmute::<R<2>, [u32; 32]>(t53);
	let t55 = bits(&live);
	if t55 != 0 { let j = 31 - t55.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut i64).write_unaligned(((t54[16 + j] as u64) << 32 | t54[j] as u64) as i64); }
	let t56 = splat(72u32);
	let t57: R<1> = R([vaddq_u32(x1[0], t56[0])]);
	let t58 = ix_on(live, t57);
	let t59 = ld_u64(x0 as *const u8, t58, 1);
	let t60 = core::mem::transmute::<R<2>, [u32; 32]>(t59);
	let t61 = bits(&live);
	if t61 != 0 { let j = 31 - t61.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut i64).write_unaligned(((t60[16 + j] as u64) << 32 | t60[j] as u64) as i64); }
	let t62 = splat(80u32);
	let t63: R<1> = R([vaddq_u32(x1[0], t62[0])]);
	let t64 = ix_on(live, t63);
	let t65 = ld_u64(x0 as *const u8, t64, 1);
	let t66 = core::mem::transmute::<R<2>, [u32; 32]>(t65);
	let t67 = bits(&live);
	if t67 != 0 { let j = 31 - t67.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut i64).write_unaligned(((t66[16 + j] as u64) << 32 | t66[j] as u64) as i64); }
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 88]).read_unaligned();
	return res;
}

/// `ch_kf`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib596f4aa5a019139(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8) -> [u8; 40] {
    let a0: u64 = (x1 as *const u64).read_unaligned();
    let a1: u64 = (x1.wrapping_add(8usize) as *const u64).read_unaligned();
    let a2: u64 = (x1.wrapping_add(16usize) as *const u64).read_unaligned();
    let a3: u64 = (x1.wrapping_add(24usize) as *const u64).read_unaligned();
    let a4: u64 = (x1.wrapping_add(32usize) as *const u64).read_unaligned();
    let a5: u64 = (x1.wrapping_add(40usize) as *const u64).read_unaligned();
    let a6: u64 = (x1.wrapping_add(48usize) as *const u64).read_unaligned();
    let a7: u64 = (x1.wrapping_add(56usize) as *const u64).read_unaligned();
	let mut x2_0: *const u8 = core::ptr::null();
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: u32 = 0;
	let mut x2_24: u32 = 0;
	let mut x2_28: u32 = 0;
	let mut x2_32: u32 = 0;
	let mut x2_36: u32 = 0;
	let mut live = k;
	let mut res: [u8; 40] = [0u8; 40];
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
	let mut t0 = [0u8; 40];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x2_0);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t0.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t0.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
	(t0.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
	(t0.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
	(t0.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
	(t0.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
	res = (t0.as_ptr() as *const [u8; 40]).read_unaligned();
	return res;
}

