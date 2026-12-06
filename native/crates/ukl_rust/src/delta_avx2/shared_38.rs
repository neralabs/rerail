//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `probe_bound`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibea317e3e766ec9a(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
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
		let t9 = i8606449c724b172b(l, lid0, t3, t8, x2);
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
		let t17 = core::mem::transmute::<R<1>, [u32; 8]>(t3);
		for j in 0..8 { if t17[j] != 0 { core::ptr::copy(((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), (x0b.wrapping_add(16u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 80); } }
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
						let mut t35 = [0u32; 8];
						let mut t36 = t34;
						while t36 != 0 {
							let j = t36.trailing_zeros() as usize;
							t36 &= t36 - 1;
							let t37 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							t35[j] = t37;
						}
						t33 = core::mem::transmute::<[u32; 8], R<1>>(t35);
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
						let t60 = core::mem::transmute::<R<2>, [u32; 16]>(x6);
						let t61 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let mut t62 = [0u32; 16];
						let mut t63 = t59;
						while t63 != 0 {
							let j = t63.trailing_zeros() as usize;
							t63 &= t63 - 1;
							let t64 = i76770aa9d4fe605b(l, lid0, splat(u32::MAX), (t60[8 + j] as u64) << 32 | t60[j] as u64, t61[j]);
							let t65: u64 = t64;
							t62[j] = t65 as u32;
							t62[8 + j] = (t65 >> 32) as u32;
						}
						t58 = core::mem::transmute::<[u32; 16], R<2>>(t62);
					} else {
						t58 = i37f75ddbc29308b4(l, lid0, t54, x6, x7);
					}
					x8 = t58;
					let t66 = ix_on(t54, t10);
					let t67 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t66, 80);
					let t68: R<2>;
					let t69 = bits(&t54);
					if t69.count_ones() <= 2 {
						let mut t70 = [0u32; 16];
						let mut t71 = t69;
						while t71 != 0 {
							let j = t71.trailing_zeros() as usize;
							t71 &= t71 - 1;
							let t72 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							let t73: u64 = t72 as u64;
							t70[j] = t73 as u32;
							t70[8 + j] = (t73 >> 32) as u32;
						}
						t68 = core::mem::transmute::<[u32; 16], R<2>>(t70);
					} else {
						let t74: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
						let t75: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
						let t76 = cat_w(lo(t74), lo(t75));
						let t77 = splat64(x0b as usize as u64) + t76;
						let t78 = cat_w(lo(t77), hi(t77));
						t68 = ib450a0b110bca58b(l, lid0, t54, t78, 0u32);
					}
					let t79: R<1>;
					let t80 = bits(&t54);
					if t80.count_ones() <= 2 {
						let t81 = core::mem::transmute::<R<2>, [u32; 16]>(t68);
						let t82 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let mut t83 = [0u32; 8];
						let mut t84 = t80;
						while t84 != 0 {
							let j = t84.trailing_zeros() as usize;
							t84 &= t84 - 1;
							let t85 = i87318ad3e22927be(l, lid0, splat(u32::MAX), ((t81[8 + j] as u64) << 32 | t81[j] as u64) as i64, t82[j]);
							t83[j] = t85;
						}
						t79 = core::mem::transmute::<[u32; 8], R<1>>(t83);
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
						let t105 = i485640264fbfc78d(l, lid0, t91, t104, t9.as_ptr() as *const u8, 0u32, t97, t99);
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
							let t119 = if46f2e325768bb54(l, lid0, t108, t118, t9.as_ptr() as *const u8, 0u32, t113);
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
						let t140 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
						let mut t141 = [0u32; 8];
						let mut t142 = t139;
						while t142 != 0 {
							let j = t142.trailing_zeros() as usize;
							t142 &= t142 - 1;
							let t143 = i97abe7a30354f859(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t140[j]);
							t141[j] = if t143 { u32::MAX } else { 0 };
						}
						t138 = core::mem::transmute::<[u32; 8], R<1>>(t141);
					} else {
						t138 = i6582315689fbd772(l, lid0, t136, x0b, x0i, x4);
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
					let t147 = icef8ce02a2856851(l, lid0, t146, x0b, x0i, t9.as_ptr() as *const u8, 0u32);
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
								let t166 = ix_on(t162, t10);
								let t167 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t166, 80);
								let t168: R<1> = R([vcltq_u32(x10[0], t167[0])]);
								let t169: R<1> = R([vandq_u32(t165[0], t168[0])]);
								let t170: R<1> = R([vandq_u32(t162[0], t169[0])]);
								let mut t171: R<1> = t169;
								if any(&t170) {
									let t172 = ix_on(t170, t10);
									let t173 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t172, 80);
									let t174: R<1> = R([x10[0]]);
									let t175 = t173 + cat_w(t174, Z1);
									let t176 = lda_u8(t175, t170);
									let t177: R<1>;
									let t178 = bits(&t170);
									if t178.count_ones() <= 2 {
										let t179 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
										let mut t180 = [0u32; 8];
										let mut t181 = t178;
										while t181 != 0 {
											let j = t181.trailing_zeros() as usize;
											t181 &= t181 - 1;
											let t182 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t179[j]);
											t180[j] = t182;
										}
										t177 = core::mem::transmute::<[u32; 8], R<1>>(t180);
									} else {
										let t183: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
										let t184: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
										let t185 = cat_w(lo(t183), lo(t184));
										let t186 = splat64(x0b as usize as u64) + t185;
										let t187 = cat_w(lo(t186), hi(t186));
										t177 = i046cb95311d890c8(l, lid0, t170, t187, x10);
									}
									let t188: R<1> = R([vceqq_u32(t176[0], t177[0])]);
									t171 = R([vbslq_u32(t170[0], t188[0], t171[0])]);
								}
								t162 = R([vandq_u32(t162[0], t171[0])]);
								if !any(&t162) { break; }
								let t189 = x10;
								x10 = R([vsubq_u32(x10[0], t162[0])]);
							}
							let t190 = ix_on(t161, t1);
							let t191 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t190, 200);
							let t192: R<1> = R([vceqq_u32(x10[0], t191[0])]);
							let t193: R<1> = R([vandq_u32(t161[0], t192[0])]);
							if any(&t193) {
								let t194 = ix_on(t193, t10);
								x11 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t194, 80);
								let t195 = ix_on(t193, t10);
								x12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t195, 80);
								let mut t196 = t193;
								loop {
									let t197: R<1> = R([vcltq_u32(x11[0], x12[0])]);
									t196 = R([vandq_u32(t196[0], t197[0])]);
									if !any(&t196) { break; }
									let t198: R<1> = R([vaddq_u32(x11[0], x12[0])]);
									x13 = R([vshlq_u32(t198[0], vdupq_n_s32(-1))]);
									let t199: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
									let t200: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
									let t201 = cat_w(lo(t199), lo(t200));
									let t202 = splat64(x0b as usize as u64) + t201;
									let t203 = cat_w(lo(t202), hi(t202));
									let t204 = i485640264fbfc78d(l, lid0, t196, t203, t9.as_ptr() as *const u8, 0u32, x13, x10);
									let t205 = splat(0i32 as u32);
									let t206: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t204[0]), vreinterpretq_s32_u32(t205[0]))]);
									let t207: R<1> = R([vandq_u32(t196[0], t206[0])]);
									{
										let t208 = splat(1u32);
										let t209: R<1> = R([vaddq_u32(x13[0], t208[0])]);
										x11 = R([vbslq_u32(t207[0], t209[0], x11[0])]);
									}
									let t210: R<1> = R([vbicq_u32(t196[0], t206[0])]);
									{
										x12 = R([vbslq_u32(t210[0], x13[0], x12[0])]);
									}
								}
								x14 = x11;
								let t211 = ix_on(t193, t10);
								x12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t211, 80);
								let mut t212 = t193;
								loop {
									let t213: R<1> = R([vcltq_u32(x11[0], x12[0])]);
									t212 = R([vandq_u32(t212[0], t213[0])]);
									if !any(&t212) { break; }
									let t214: R<1> = R([vaddq_u32(x11[0], x12[0])]);
									x15 = R([vshlq_u32(t214[0], vdupq_n_s32(-1))]);
									let t215: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
									let t216: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
									let t217 = cat_w(lo(t215), lo(t216));
									let t218 = splat64(x0b as usize as u64) + t217;
									let t219 = cat_w(lo(t218), hi(t218));
									let t220 = i485640264fbfc78d(l, lid0, t212, t219, t9.as_ptr() as *const u8, 0u32, x15, x10);
									let t221 = splat(0i32 as u32);
									let t222: R<1> = R([vcleq_s32(vreinterpretq_s32_u32(t220[0]), vreinterpretq_s32_u32(t221[0]))]);
									let t223: R<1> = R([vandq_u32(t212[0], t222[0])]);
									{
										let t224 = splat(1u32);
										let t225: R<1> = R([vaddq_u32(x15[0], t224[0])]);
										x11 = R([vbslq_u32(t223[0], t225[0], x11[0])]);
									}
									let t226: R<1> = R([vbicq_u32(t212[0], t222[0])]);
									{
										x12 = R([vbslq_u32(t226[0], x15[0], x12[0])]);
									}
								}
								let t227: R<1> = R([vsubq_u32(x11[0], x14[0])]);
								let t228: R<1> = R([vaddq_u32(x1[0], t227[0])]);
								x1 = R([vbslq_u32(t193[0], t228[0], x1[0])]);
								t6 = R([vorrq_u32(t6[0], t193[0])]);
							}
							let t229: R<1> = R([vbicq_u32(vandq_u32(t161[0], live[0]), t6[0])]);
							if any(&t229) {
								x16 = t4;
								x17 = 0u32;
								let t230: R<1>;
								let t231 = bits(&t229);
								if t231.count_ones() <= 2 {
									let mut t232 = [0u32; 8];
									let mut t233 = t231;
									while t233 != 0 {
										let j = t233.trailing_zeros() as usize;
										t233 &= t233 - 1;
										let t234: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t235 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t234);
										t232[j] = t235;
									}
									t230 = core::mem::transmute::<[u32; 8], R<1>>(t232);
								} else {
									t230 = i1d154bedb7f4de09(l, lid0, t229, t9.as_ptr() as *const u8, 0u32);
								}
								x18 = t230;
								let mut t236 = t229;
								loop {
									let t237 = splat(x17);
									let t238: R<1> = R([vcltq_u32(t237[0], x18[0])]);
									let t239: R<1> = R([vceqq_u32(x16[0], t4[0])]);
									let t240: R<1> = R([vandq_u32(t238[0], t239[0])]);
									t236 = R([vandq_u32(t236[0], t240[0])]);
									if !any(&t236) { break; }
									let mut t241 = Z1;
									let t242: R<2>;
									let t243 = bits(&t236);
									if t243.count_ones() <= 2 {
										let mut t244 = [0u32; 16];
										let mut t245 = t243;
										while t245 != 0 {
											let j = t245.trailing_zeros() as usize;
											t245 &= t245 - 1;
											let t246: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t247 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t246, x17);
											let t248: u64 = t247 as usize as u64;
											t244[j] = t248 as u32;
											t244[8 + j] = (t248 >> 32) as u32;
										}
										t242 = core::mem::transmute::<[u32; 16], R<2>>(t244);
									} else {
										t242 = i8c672693af5a6bcf(l, lid0, t236, t9.as_ptr() as *const u8, 0u32, x17);
									}
									x19 = t242;
									let t249 = addrs_w(x19, t236);
									let t250 = x19 + splat64(4u64);
									let t251: [usize; 8] = core::array::from_fn(|j| t249[j].wrapping_add(4u64 as u64 as usize));
									let t252 = ldj_u32(|j| (t251[j] as *const u8) as *const u8);
									let t253 = splat(2u32);
									let t254: R<1> = R([vceqq_u32(t252[0], t253[0])]);
									let t255 = x19 + splat64(0u64);
									let t256: [usize; 8] = core::array::from_fn(|j| t249[j].wrapping_add(0u64 as u64 as usize));
									let t257 = ldj_u32(|j| (t256[j] as *const u8) as *const u8);
									let t258 = ix_on(t236, t1);
									let t259 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t258, 200);
									let t260: R<1> = R([vcgeq_u32(t257[0], t259[0])]);
									x20 = R([vandq_u32(t254[0], t260[0])]);
									x21 = 0u32;
									let mut t261 = t236;
									loop {
										let t262 = ix_on(t261, t1);
										let t263 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t262, 200);
										let t264 = splat(x21);
										let t265: R<1> = R([vcltq_u32(t264[0], t263[0])]);
										let t266: R<1> = R([vandq_u32(t265[0], x20[0])]);
										t261 = R([vandq_u32(t261[0], t266[0])]);
										if !any(&t261) { break; }
										let t267: R<1>;
										let t268 = bits(&t261);
										if t268.count_ones() <= 2 {
											let t269 = core::mem::transmute::<R<2>, [u32; 16]>(x19);
											let mut t270 = [0u32; 8];
											let mut t271 = t268;
											while t271 != 0 {
												let j = t271.trailing_zeros() as usize;
												t271 &= t271 - 1;
												let t272 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t269[8 + j] as u64) << 32 | t269[j] as u64) as usize as *const u8, x21);
												t270[j] = t272;
											}
											t267 = core::mem::transmute::<[u32; 8], R<1>>(t270);
										} else {
											let t273 = splat(x21);
											t267 = i71630803d8011a34(l, lid0, t261, x19, t273);
										}
										let t274: R<1>;
										let t275 = bits(&t261);
										if t275.count_ones() <= 2 {
											let mut t276 = [0u32; 8];
											let mut t277 = t275;
											while t277 != 0 {
												let j = t277.trailing_zeros() as usize;
												t277 &= t277 - 1;
												let t278 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x21);
												t276[j] = t278;
											}
											t274 = core::mem::transmute::<[u32; 8], R<1>>(t276);
										} else {
											let t279: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
											let t280: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
											let t281 = cat_w(lo(t279), lo(t280));
											let t282 = splat64(x0b as usize as u64) + t281;
											let t283 = cat_w(lo(t282), hi(t282));
											let t284 = splat(x21);
											t274 = i046cb95311d890c8(l, lid0, t261, t283, t284);
										}
										let t285: R<1> = R([vceqq_u32(t267[0], t274[0])]);
										x20 = R([vbslq_u32(t261[0], t285[0], x20[0])]);
										let t286: R<1> = R([vandq_u32(t261[0], live[0])]);
										let t287 = x21;
										x21 = x21.wrapping_add(1u32);
									}
									let t288: R<1> = R([vmvnq_u32(x20[0])]);
									let t289: R<1> = R([vandq_u32(t236[0], t288[0])]);
									if any(&t289) {
										t241 = R([vorrq_u32(t241[0], t289[0])]);
									}
									let t290: R<1> = R([vbicq_u32(vandq_u32(t236[0], live[0]), t241[0])]);
									if any(&t290) {
										let t291: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
										let t292: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
										let t293 = cat_w(lo(t291), lo(t292));
										let t294 = splat64(x0b as usize as u64) + t293;
										let t295 = cat_w(lo(t294), hi(t294));
										i2bf616801962a084(l, lid0, t290, t295, x19);
										let t296 = ix_on(t290, t1);
										let t297 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t296, 200);
										let t298 = ix_on(t290, t1);
										let t299 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t298, 200);
										let t300: R<1> = R([vsubq_u32(t297[0], t299[0])]);
										x16 = R([vbslq_u32(t290[0], t300[0], x16[0])]);
									}
									let t301: R<1> = R([vandq_u32(t236[0], live[0])]);
									let t302 = x17;
									x17 = x17.wrapping_add(1u32);
								}
								let t303: R<1> = R([vceqq_u32(x16[0], t4[0])]);
								let t304 = ix_on(t229, t1);
								let t305 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t304, 200);
								let t306 = splat(1u32);
								let t307: R<1> = R([vceqq_u32(t305[0], t306[0])]);
								let t308: R<1> = R([vandq_u32(t303[0], t307[0])]);
								let t309 = ix_on(t229, t10);
								let t310 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t309, 80);
								let t311 = ne64(t310, splat64(0u64));
								let t312: R<1> = R([vandq_u32(t308[0], t311[0])]);
								let t313 = ix_on(t229, t10);
								let t314 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t313, 80);
								let t315 = splat(2u32);
								let t316: R<1> = R([vcneq_u32(t314[0], t315[0])]);
								let t317: R<1> = R([vandq_u32(t312[0], t316[0])]);
								let t318: R<1> = R([vandq_u32(t229[0], t317[0])]);
								if any(&t318) {
									let t319 = ix_on(t318, t10);
									let t320 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t319, 80);
									let t321: R<1>;
									let t322 = bits(&t318);
									if t322.count_ones() <= 2 {
										let mut t323 = [0u32; 8];
										let mut t324 = t322;
										while t324 != 0 {
											let j = t324.trailing_zeros() as usize;
											t324 &= t324 - 1;
											let t325 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
											t323[j] = t325;
										}
										t321 = core::mem::transmute::<[u32; 8], R<1>>(t323);
									} else {
										let t326: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
										let t327: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
										let t328 = cat_w(lo(t326), lo(t327));
										let t329 = splat64(x0b as usize as u64) + t328;
										let t330 = cat_w(lo(t329), hi(t329));
										t321 = i046cb95311d890c8(l, lid0, t318, t330, t0);
									}
									let t331: R<2>;
									let t332 = bits(&t318);
									if t332.count_ones() <= 2 {
										let t333 = core::mem::transmute::<R<2>, [u32; 16]>(t320);
										let t334 = core::mem::transmute::<R<1>, [u32; 8]>(t321);
										let mut t335 = [0u32; 16];
										let mut t336 = t332;
										while t336 != 0 {
											let j = t336.trailing_zeros() as usize;
											t336 &= t336 - 1;
											let t337 = i82c196956b6d4d35(l, lid0, splat(u32::MAX), ((t333[8 + j] as u64) << 32 | t333[j] as u64) as usize as *const u8, t334[j]);
											let t338: u64 = t337 as usize as u64;
											t335[j] = t338 as u32;
											t335[8 + j] = (t338 >> 32) as u32;
										}
										t331 = core::mem::transmute::<[u32; 16], R<2>>(t335);
									} else {
										t331 = i041a820f3f3153ad(l, lid0, t318, t320, t321);
									}
									x22 = t331;
									let t339 = addrs_w(x22, t318);
									let t340 = ne64(x22, splat64(0u64));
									let t341: R<1> = R([vandq_u32(t318[0], t340[0])]);
									if any(&t341) {
										let t342: R<2>;
										let t343 = bits(&t341);
										if t343.count_ones() <= 2 {
											let mut t344 = [0u32; 16];
											let mut t345 = t343;
											while t345 != 0 {
												let j = t345.trailing_zeros() as usize;
												t345 &= t345 - 1;
												let t346 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
												let t347: u64 = t346 as u64;
												t344[j] = t347 as u32;
												t344[8 + j] = (t347 >> 32) as u32;
											}
											t342 = core::mem::transmute::<[u32; 16], R<2>>(t344);
										} else {
											let t348: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
											let t349: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
											let t350 = cat_w(lo(t348), lo(t349));
											let t351 = splat64(x0b as usize as u64) + t350;
											let t352 = cat_w(lo(t351), hi(t351));
											t342 = ib450a0b110bca58b(l, lid0, t341, t352, 0u32);
										}
										let t353 = i76916c19f6a6947e(l, lid0, t341, x22, t342);
										let t354 = ix_on(t341, t10);
										let t355 = ld_u32((t353.as_ptr() as *const u8) as *const u8, t354, 8);
										x23_0 = R([vbslq_u32(t341[0], t355[0], x23_0[0])]);
										let t356 = ix_on(t341, t10);
										let t357 = ld_u32((t353.as_ptr() as *const u8).wrapping_add(4) as *const u8, t356, 8);
										x23_4 = R([vbslq_u32(t341[0], t357[0], x23_4[0])]);
										let t358: R<1> = R([vsubq_u32(x23_4[0], x23_0[0])]);
										x16 = R([vbslq_u32(t341[0], t358[0], x16[0])]);
									}
								}
								x24 = 0u32;
								let t359: R<1>;
								let t360 = bits(&t229);
								if t360.count_ones() <= 2 {
									let mut t361 = [0u32; 8];
									let mut t362 = t360;
									while t362 != 0 {
										let j = t362.trailing_zeros() as usize;
										t362 &= t362 - 1;
										let t363: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t364 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t363);
										t361[j] = t364;
									}
									t359 = core::mem::transmute::<[u32; 8], R<1>>(t361);
								} else {
									t359 = i1d154bedb7f4de09(l, lid0, t229, t9.as_ptr() as *const u8, 0u32);
								}
								x25 = t359;
								let mut t365 = t229;
								loop {
									let t366 = splat(x24);
									let t367: R<1> = R([vcltq_u32(t366[0], x25[0])]);
									let t368: R<1> = R([vceqq_u32(x16[0], t4[0])]);
									let t369: R<1> = R([vandq_u32(t367[0], t368[0])]);
									t365 = R([vandq_u32(t365[0], t369[0])]);
									if !any(&t365) { break; }
									let mut t370 = Z1;
									let t371: R<2>;
									let t372 = bits(&t365);
									if t372.count_ones() <= 2 {
										let mut t373 = [0u32; 16];
										let mut t374 = t372;
										while t374 != 0 {
											let j = t374.trailing_zeros() as usize;
											t374 &= t374 - 1;
											let t375: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t376 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t375, x24);
											let t377: u64 = t376 as usize as u64;
											t373[j] = t377 as u32;
											t373[8 + j] = (t377 >> 32) as u32;
										}
										t371 = core::mem::transmute::<[u32; 16], R<2>>(t373);
									} else {
										t371 = i8c672693af5a6bcf(l, lid0, t365, t9.as_ptr() as *const u8, 0u32, x24);
									}
									x26 = t371;
									let t378 = addrs_w(x26, t365);
									let t379 = x26 + splat64(4u64);
									let t380: [usize; 8] = core::array::from_fn(|j| t378[j].wrapping_add(4u64 as u64 as usize));
									let t381 = ldj_u32(|j| (t380[j] as *const u8) as *const u8);
									let t382: R<1> = R([vceqq_u32(t381[0], t0[0])]);
									let t383 = x26 + splat64(0u64);
									let t384: [usize; 8] = core::array::from_fn(|j| t378[j].wrapping_add(0u64 as u64 as usize));
									let t385 = ldj_u32(|j| (t384[j] as *const u8) as *const u8);
									let t386 = ix_on(t365, t1);
									let t387 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t386, 200);
									let t388: R<1> = R([vceqq_u32(t385[0], t387[0])]);
									x27 = R([vandq_u32(t382[0], t388[0])]);
									x28 = 0u32;
									let mut t389 = t365;
									loop {
										let t390 = ix_on(t389, t1);
										let t391 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t390, 200);
										let t392 = splat(x28);
										let t393: R<1> = R([vcltq_u32(t392[0], t391[0])]);
										let t394: R<1> = R([vandq_u32(t393[0], x27[0])]);
										t389 = R([vandq_u32(t389[0], t394[0])]);
										if !any(&t389) { break; }
										let t395: R<1>;
										let t396 = bits(&t389);
										if t396.count_ones() <= 2 {
											let t397 = core::mem::transmute::<R<2>, [u32; 16]>(x26);
											let mut t398 = [0u32; 8];
											let mut t399 = t396;
											while t399 != 0 {
												let j = t399.trailing_zeros() as usize;
												t399 &= t399 - 1;
												let t400 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t397[8 + j] as u64) << 32 | t397[j] as u64) as usize as *const u8, x28);
												t398[j] = t400;
											}
											t395 = core::mem::transmute::<[u32; 8], R<1>>(t398);
										} else {
											let t401 = splat(x28);
											t395 = i71630803d8011a34(l, lid0, t389, x26, t401);
										}
										let t402: R<1>;
										let t403 = bits(&t389);
										if t403.count_ones() <= 2 {
											let mut t404 = [0u32; 8];
											let mut t405 = t403;
											while t405 != 0 {
												let j = t405.trailing_zeros() as usize;
												t405 &= t405 - 1;
												let t406 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x28);
												t404[j] = t406;
											}
											t402 = core::mem::transmute::<[u32; 8], R<1>>(t404);
										} else {
											let t407: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
											let t408: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
											let t409 = cat_w(lo(t407), lo(t408));
											let t410 = splat64(x0b as usize as u64) + t409;
											let t411 = cat_w(lo(t410), hi(t410));
											let t412 = splat(x28);
											t402 = i046cb95311d890c8(l, lid0, t389, t411, t412);
										}
										let t413: R<1> = R([vceqq_u32(t395[0], t402[0])]);
										x27 = R([vbslq_u32(t389[0], t413[0], x27[0])]);
										let t414: R<1> = R([vandq_u32(t389[0], live[0])]);
										let t415 = x28;
										x28 = x28.wrapping_add(1u32);
									}
									let t416: R<1> = R([vmvnq_u32(x27[0])]);
									let t417: R<1> = R([vandq_u32(t365[0], t416[0])]);
									if any(&t417) {
										t370 = R([vorrq_u32(t370[0], t417[0])]);
									}
									let t418: R<1> = R([vbicq_u32(vandq_u32(t365[0], live[0]), t370[0])]);
									if any(&t418) {
										x29 = splat64(2611923443488327891u64);
										x30 = 0u32;
										let mut t419 = t418;
										loop {
											let t420 = ix_on(t419, t1);
											let t421 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t420, 200);
											let t422 = splat(x30);
											let t423: R<1> = R([vcltq_u32(t422[0], t421[0])]);
											t419 = R([vandq_u32(t419[0], t423[0])]);
											if !any(&t419) { break; }
											let t424 = ix_on(t419, t10);
											let t425 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t424, 80);
											let t426: R<2>;
											let t427 = bits(&t419);
											if t427.count_ones() <= 2 {
												let mut t428 = [0u32; 16];
												let mut t429 = t427;
												while t429 != 0 {
													let j = t429.trailing_zeros() as usize;
													t429 &= t429 - 1;
													let t430 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x30);
													let t431: u64 = t430 as u64;
													t428[j] = t431 as u32;
													t428[8 + j] = (t431 >> 32) as u32;
												}
												t426 = core::mem::transmute::<[u32; 16], R<2>>(t428);
											} else {
												let t432: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
												let t433: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
												let t434 = cat_w(lo(t432), lo(t433));
												let t435 = splat64(x0b as usize as u64) + t434;
												let t436 = cat_w(lo(t435), hi(t435));
												t426 = ib450a0b110bca58b(l, lid0, t419, t436, x30);
											}
											let t437: R<2>;
											let t438 = bits(&t419);
											if t438.count_ones() <= 2 {
												let t439 = core::mem::transmute::<R<2>, [u32; 16]>(t425);
												let t440 = core::mem::transmute::<R<2>, [u32; 16]>(x29);
												let t441 = core::mem::transmute::<R<2>, [u32; 16]>(t426);
												let mut t442 = [0u32; 16];
												let mut t443 = t438;
												while t443 != 0 {
													let j = t443.trailing_zeros() as usize;
													t443 &= t443 - 1;
													let t444 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), ((t439[8 + j] as u64) << 32 | t439[j] as u64) as usize as *const u8, 0u32, (t440[8 + j] as u64) << 32 | t440[j] as u64, (t441[8 + j] as u64) << 32 | t441[j] as u64);
													let t445: u64 = t444;
													t442[j] = t445 as u32;
													t442[8 + j] = (t445 >> 32) as u32;
												}
												t437 = core::mem::transmute::<[u32; 16], R<2>>(t442);
											} else {
												t437 = i9746db4fcee249a6(l, lid0, t419, t425, 0u32, x29, t426);
											}
											x29 = R(core::array::from_fn(|r| vbslq_u32(t419[0], t437[r], x29[r])));
											let t446: R<1> = R([vandq_u32(t419[0], live[0])]);
											let t447 = x30;
											x30 = x30.wrapping_add(1u32);
										}
										let t448 = ix_on(t418, t10);
										let t449 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t448, 80);
										let t450: R<2>;
										let t451 = bits(&t418);
										if t451.count_ones() <= 2 {
											let t452 = core::mem::transmute::<R<2>, [u32; 16]>(t449);
											let t453 = core::mem::transmute::<R<2>, [u32; 16]>(x29);
											let mut t454 = [0u32; 16];
											let mut t455 = t451;
											while t455 != 0 {
												let j = t455.trailing_zeros() as usize;
												t455 &= t455 - 1;
												let t456 = i3d892b08e7df27b8(l, lid0, splat(u32::MAX), ((t452[8 + j] as u64) << 32 | t452[j] as u64) as usize as *const u8, 0u32, x24, (t453[8 + j] as u64) << 32 | t453[j] as u64);
												let t457: u64 = t456;
												t454[j] = t457 as u32;
												t454[8 + j] = (t457 >> 32) as u32;
											}
											t450 = core::mem::transmute::<[u32; 16], R<2>>(t454);
										} else {
											t450 = ic27d7adb93d375ca(l, lid0, t418, t449, 0u32, x24, x29);
										}
										let t458: R<1> = R([t450[0]]);
										x16 = R([vbslq_u32(t418[0], t458[0], x16[0])]);
									}
									let t459: R<1> = R([vandq_u32(t365[0], live[0])]);
									let t460 = x24;
									x24 = x24.wrapping_add(1u32);
								}
								let t461: R<1> = R([vceqq_u32(x16[0], t4[0])]);
								let mut t462 = Z1;
								let t463: R<1> = R([vandq_u32(t229[0], t461[0])]);
								let t464: R<1> = R([vbicq_u32(t229[0], t461[0])]);
								{
									t462 = R([vbslq_u32(t463[0], x5[0], t462[0])]);
								}
								{
									t462 = R([vbslq_u32(t464[0], x16[0], t462[0])]);
								}
								let t465: R<1> = R([vaddq_u32(x1[0], t462[0])]);
								x1 = R([vbslq_u32(t229[0], t465[0], x1[0])]);
							}
						}
					}
				}
			}
		}
		let t466: R<1> = R([vandq_u32(t3[0], live[0])]);
	}
	res = x1;
	return res;
}

/// `clif_f16_view`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibec2856a1e328437(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x1 + splat64((x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	res = lda_u32(t0, live);
	return res;
}

/// `enc_choice`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf3bacc6b75ed409(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [u8; 64] {
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	let t0 = i39241de8744e7968(l, lid0, live, x0, x1);
	let t1 = i99ba57168d0dc66d(l, lid0, live, t0.as_ptr(), 4294967295u32);
	let t2 = i6a3b36628f030456(l, lid0, live, t1.as_ptr());
	res = (t2.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `house_probe_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf507ee4798dca31(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i4e08250c9b31b211(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i4e08250c9b31b211(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ch_rule_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf5e303eb96b96e9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0 = splat(if a0 == 4294967295u32 { u32::MAX } else { 0 });
	if !(((a0) == (4294967295u32))) {
		let t1 = iccbc2e91b7e306fc(l, lid0, live, a1, a0);
		let t2 = splat(t1);
		t0 = R([vcgeq_u32(x1[0], t2[0])]);
	}
	let t3: R<1> = R([vbicq_u32(live[0], t0[0])]);
	let mut t4: R<1> = t0;
	if any(&t3) {
		let t5 = splat64(a1 as usize as u64);
		let t6 = splat(a0);
		let t7 = i528d0ba5eb22eeb9(l, lid0, t3, t5, t6, x1);
		let t8: R<1> = R([vmvnq_u32(t7[0])]);
		t4 = R([vbslq_u32(t3[0], t8[0], t4[0])]);
	}
	let t9: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		let t10 = splat(4294967295u32);
		res = R([vbslq_u32(t9[0], t10[0], res[0])]);
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], x1[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `uglycl_op`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibfa86a326b842668(l: &Launch, lid0: u32, x0: u32, x1: u32, x2: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0: u32 = match x0 { 4u32 => 0u32, 5u32 => 1u32, 6u32 => 2u32, 7u32 => 3u32, 8u32 => 4u32, 9u32 => 5u32, 10u32 => 6u32, 11u32 => 7u32, 12u32 => 8u32, 13u32 => 9u32, 14u32 => 10u32, 15u32 => 11u32, 16u32 => 12u32, 17u32 => 13u32, 18u32 => 14u32, _ => 15u32 };
	't1: {
		if t0 <= 0u32 {
			res = x1.wrapping_add(x2);
			return res;
		}
		if t0 <= 1u32 {
			res = x1.wrapping_sub(x2);
			return res;
		}
		if t0 <= 2u32 {
			res = x1.wrapping_mul(x2);
			return res;
		}
		if t0 <= 3u32 {
			let t2: u32;
			if ((x2) == (0u32)) {
				t2 = 0u32;
			} else {
				t2 = x1.checked_div(x2).unwrap_or(0);
			}
			res = t2;
			return res;
		}
		if t0 <= 4u32 {
			let t3: u32;
			if ((x2) == (0u32)) {
				t3 = 0u32;
			} else {
				let t4: u32;
				if (((x1).checked_rem(x2).unwrap_or(0)) != (0u32)) {
					t4 = 1u32;
				} else {
					t4 = 0u32;
				}
				t3 = x1.checked_div(x2).unwrap_or(0).wrapping_add(t4);
			}
			res = t3;
			return res;
		}
		if t0 <= 5u32 {
			let t5: u32;
			if ((x1) < (x2)) {
				t5 = x1;
			} else {
				t5 = x2;
			}
			res = t5;
			return res;
		}
		if t0 <= 6u32 {
			let t6: u32;
			if ((x1) > (x2)) {
				t6 = x1;
			} else {
				t6 = x2;
			}
			res = t6;
			return res;
		}
		if t0 <= 7u32 {
			let t7: u32;
			if ((x1) < (x2)) {
				t7 = 1u32;
			} else {
				t7 = 0u32;
			}
			res = t7;
			return res;
		}
		if t0 <= 8u32 {
			let t8: u32;
			if ((x1) <= (x2)) {
				t8 = 1u32;
			} else {
				t8 = 0u32;
			}
			res = t8;
			return res;
		}
		if t0 <= 9u32 {
			let t9: u32;
			if ((x1) == (x2)) {
				t9 = 1u32;
			} else {
				t9 = 0u32;
			}
			res = t9;
			return res;
		}
		if t0 <= 10u32 {
			let t10: u32;
			if ((x1) != (x2)) {
				t10 = 1u32;
			} else {
				t10 = 0u32;
			}
			res = t10;
			return res;
		}
		if t0 <= 11u32 {
			let t11: u32;
			if ((x1) > (x2)) {
				t11 = 1u32;
			} else {
				t11 = 0u32;
			}
			res = t11;
			return res;
		}
		if t0 <= 12u32 {
			let t12: u32;
			if ((x1) >= (x2)) {
				t12 = 1u32;
			} else {
				t12 = 0u32;
			}
			res = t12;
			return res;
		}
		if t0 <= 13u32 {
			let mut t13: bool = x1 != 0u32;
			if t13 {
				t13 = x2 != 0u32;
			}
			let t14: u32;
			if t13 {
				t14 = 1u32;
			} else {
				t14 = 0u32;
			}
			res = t14;
			return res;
		}
		if t0 <= 14u32 {
			let mut t15: bool = x1 != 0u32;
			if !t15 {
				t15 = x2 != 0u32;
			}
			let t16: u32;
			if t15 {
				t16 = 1u32;
			} else {
				t16 = 0u32;
			}
			res = t16;
			return res;
		}
		if t0 <= 15u32 {
			res = 0u32;
			return res;
		}
	}
	res
}

/// `merge_enc_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibfcc17e37e3c79c1(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = ia9208c479d1500b2(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia88c326129157283(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i437c2f88c596cfdc(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = iafca8c0ebc765a3d(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		ia219746c9a5b6bb0(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `tot_a`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibfccb36ed2b0fad9(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t1, 192);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(96u64 as usize) as *const u8, t3, 192);
	let t5: R<1> = R([vmulq_u32(x1[0], t4[0])]);
	let t6: R<1> = R([vaddq_u32(t5[0], x2[0])]);
	let t7 = splat(6u32);
	let t8: R<1> = R([vmulq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vaddq_u32(t8[0], x3[0])]);
	let t10 = splat(128u32);
	let t11: R<1> = R([vmulq_u32(t9[0], t10[0])]);
	res = R([vaddq_u32(t2[0], t11[0])]);
	return res;
}

/// `shape_ix_col`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic011848b981a63cb(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	let t1: R<1> = R([vmulq_u32(x1[0], t0[0])]);
	let t2 = splat(64u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4 = splat(8u32);
	let t5: R<1> = R([vaddq_u32(t3[0], t4[0])]);
	let t6 = splat(x2);
	let t7: R<1> = R([vaddq_u32(t5[0], t6[0])]);
	let t8: R<1> = R([t7[0]]);
	let t9 = x0 + cat_w(t8, Z1);
	res = lda_u8(t9, live);
	return res;
}

/// `k0_pass_stmts_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic04cec135e87abd5(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iaa8c180823c6c972(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iaa8c180823c6c972(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `merge_xpasses_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic0b95d69085cbc58(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i457c7858b0ccd4dc(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i457c7858b0ccd4dc(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `blob_find`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic0ec229e99c10d4a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: &mut [R<2>; 4], x3: &mut [R<1>; 3]) -> R<1> {
	let mut x4 = [[0u8; 200]; 8];
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = i1b10311cb0d47a03(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	let t2 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t2[j] != 0 { core::ptr::copy(((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
	x5 = i47bcc84841f33d29(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
	let mut t3 = live;
	loop {
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vcneq_u32(x5[0], t4[0])]);
		t3 = R([vandq_u32(t3[0], t5[0])]);
		if !any(&t3) { break; }
		let mut t6 = Z1;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t7 = t3;
		loop {
			let t8: R<1> = R([vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[0])]);
			t7 = R([vandq_u32(t7[0], t8[0])]);
			if !any(&t7) { break; }
			let t9 = splat(x7);
			let t10 = ie66e47c31f67939d(l, lid0, t7, x0, x1, x5, t9);
			let t11 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t12 = eq64(t10, (*x2)[t11]);
			x6 = R([vbslq_u32(t7[0], t12[0], x6[0])]);
			let t13: R<1> = R([vandq_u32(t7[0], live[0])]);
			let t14 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t15: R<1> = R([vmvnq_u32(x6[0])]);
		let t16: R<1> = R([vandq_u32(t3[0], t15[0])]);
		if any(&t16) {
			t6 = R([vorrq_u32(t6[0], t16[0])]);
		}
		let t17: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t6[0])]);
		if any(&t17) {
			let t18 = splat(4u32);
			let t19 = ie66e47c31f67939d(l, lid0, t17, x0, x1, x5, t18);
			let t20: R<1> = R([t19[0]]);
			(*x3)[0] = R([vbslq_u32(t17[0], t20[0], (*x3)[0][0])]);
			let t21 = splat(5u32);
			let t22 = ie66e47c31f67939d(l, lid0, t17, x0, x1, x5, t21);
			let t23: R<1> = R([t22[0]]);
			(*x3)[1] = R([vbslq_u32(t17[0], t23[0], (*x3)[1][0])]);
			let t24 = splat(6u32);
			let t25 = ie66e47c31f67939d(l, lid0, t17, x0, x1, x5, t24);
			let t26: R<1> = R([t25[0]]);
			(*x3)[2] = R([vbslq_u32(t17[0], t26[0], (*x3)[2][0])]);
			let t27 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t17[0], t27[0], res[0])]);
			live = R([vbicq_u32(live[0], t17[0])]);
		}
		let t28: R<1> = R([vandq_u32(t3[0], live[0])]);
		let t29 = i47bcc84841f33d29(l, lid0, t28, x4.as_mut_ptr() as *const u8, 0u32);
		x5 = R([vbslq_u32(t28[0], t29[0], x5[0])]);
		t3 = R([vandq_u32(t3[0], live[0])]);
	}
	if any(&live) {
		let t30 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t30[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rel_claim_rows`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic121fe5739a21196(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg5: *const u8, x2: u32, x3: R<1>, x4: R<1>) -> R<1> {
	let mut x11: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x13, mut x14] = [Z1; 9];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	x5 = R([vaddq_u32(x3[0], t0[0])]);
	let t1 = splat(8u32);
	let t2: R<1> = R([vaddq_u32(x5[0], t1[0])]);
	let t3 = ix_on(live, t2);
	x6 = ld_u32(x0 as *const u8, t3, 1);
	let t4 = splat(20u32);
	let t5: R<1> = R([vaddq_u32(x5[0], t4[0])]);
	let t6 = ix_on(live, t5);
	x7 = ld_u32(x0 as *const u8, t6, 1);
	let t7 = splat(24u32);
	let t8: R<1> = R([vaddq_u32(x5[0], t7[0])]);
	let t9 = splat64(x0 as usize as u64);
	x8 = i9b1c3f4b861184ea(l, lid0, live, t9, t8, 8u32);
	let t10 = splat(12u32);
	let t11: R<1> = R([vaddq_u32(x5[0], t10[0])]);
	let t12 = ix_on(live, t11);
	x9 = ld_u32(x0 as *const u8, t12, 1);
	let mut t13 = live;
	loop {
		let t14: R<2>;
		let t15 = bits(&t13);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
			let t17 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
			let mut t18 = [0u32; 16];
			let mut t19 = t15;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = i0574360066bd113d(l, lid0, splat(u32::MAX), t16[j], t17[j]);
				let t21: u64 = t20;
				t18[j] = t21 as u32;
				t18[8 + j] = (t21 >> 32) as u32;
			}
			t14 = core::mem::transmute::<[u32; 16], R<2>>(t18);
		} else {
			t14 = ib50a5158d0793bd1(l, lid0, t13, x9, x6);
		}
		let t22: R<1> = R([x4[0]]);
		let t23 = lt64(t14, cat_w(t22, Z1));
		t13 = R([vandq_u32(t13[0], t23[0])]);
		if !any(&t13) { break; }
		let t24: R<2>;
		let t25 = bits(&t13);
		if t25.count_ones() <= 2 {
			let t26 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
			let t27 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
			let mut t28 = [0u32; 16];
			let mut t29 = t25;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = ib4bfce1b1ede9047(l, lid0, splat(u32::MAX), t26[j], t27[j]);
				let t31: u64 = t30;
				t28[j] = t31 as u32;
				t28[8 + j] = (t31 >> 32) as u32;
			}
			t24 = core::mem::transmute::<[u32; 16], R<2>>(t28);
		} else {
			t24 = i75b98f2d17020c08(l, lid0, t13, x9, x6);
		}
		x10 = R([t24[0]]);
		x11 = 0u32;
		let mut t32 = t13;
		loop {
			let t33 = splat(x11);
			let t34: R<1> = R([vcltq_u32(t33[0], x7[0])]);
			t32 = R([vandq_u32(t32[0], t34[0])]);
			if !any(&t32) { break; }
			let t35 = splat(x11.wrapping_mul(776u32));
			x12 = R([vaddq_u32(x8[0], t35[0])]);
			let t36 = Z1;
			let t37: R<1> = R([vaddq_u32(x12[0], t36[0])]);
			let t38 = ix_on(t32, t37);
			let t39 = ld_u32(x0 as *const u8, t38, 1);
			x13 = R([vmulq_u32(x10[0], t39[0])]);
			let t40 = splat(16384u32);
			let t41: R<1> = R([vcgeq_u32(x13[0], t40[0])]);
			let mut t42 = Z1;
			let t43: R<1> = R([vandq_u32(t32[0], t41[0])]);
			let t44: R<1> = R([vbicq_u32(t32[0], t41[0])]);
			{
				t42 = R([vbslq_u32(t43[0], t40[0], t42[0])]);
			}
			{
				let t45 = splat(64u32);
				t42 = R([vbslq_u32(t44[0], t45[0], t42[0])]);
			}
			x14 = i54fb8c1b97ac96db(l, lid0, t32, arg5, x2, x13, t42);
			let t46 = splat(4294967295u32);
			let t47: R<1> = R([vceqq_u32(x14[0], t46[0])]);
			let t48: R<1> = R([vandq_u32(t32[0], t47[0])]);
			{
				let t49 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t48[0], t49[0], res[0])]);
				live = R([vbicq_u32(live[0], t48[0])]);
			}
			let t50: R<1> = R([vandq_u32(t32[0], live[0])]);
			if any(&t50) {
				let t51: R<1> = R([x14[0]]);
				let t52: R<1> = R([x12[0]]);
				let t53 = cat_w(t51, Z1) - cat_w(t52, Z1);
				let t54: R<1> = R([vaddq_u32(x12[0], t1[0])]);
				let t55: R<1> = R([vmulq_u32(t1[0], x9[0])]);
				let t56: R<1> = R([vaddq_u32(t54[0], t55[0])]);
				let t57 = words1(t56);
				stj_u64(t50, t53, |j| (x0 as *mut u8).add(t57[j] as usize * 1));
			}
			let t58: R<1> = R([vandq_u32(t32[0], live[0])]);
			let t59 = x11;
			x11 = x11.wrapping_add(1u32);
			t32 = R([vandq_u32(t32[0], live[0])]);
		}
		let t60: R<1> = R([vandq_u32(t13[0], live[0])]);
		if any(&t60) {
			let t61 = splat(1u32);
			let t62: R<1> = R([vaddq_u32(x9[0], t61[0])]);
			let t63: R<1> = R([vaddq_u32(x5[0], t10[0])]);
			let t64 = words1(t63);
			stj_u32(t60, t62, |j| (x0 as *mut u8).add(t64[j] as usize * 1));
			let t65: R<1> = R([vaddq_u32(x9[0], t61[0])]);
			let t66: R<2>;
			let t67 = bits(&t60);
			if t67.count_ones() <= 2 {
				let t68 = core::mem::transmute::<R<1>, [u32; 8]>(t65);
				let t69 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t70 = [0u32; 16];
				let mut t71 = t67;
				while t71 != 0 {
					let j = t71.trailing_zeros() as usize;
					t71 &= t71 - 1;
					let t72 = i0574360066bd113d(l, lid0, splat(u32::MAX), t68[j], t69[j]);
					let t73: u64 = t72;
					t70[j] = t73 as u32;
					t70[8 + j] = (t73 >> 32) as u32;
				}
				t66 = core::mem::transmute::<[u32; 16], R<2>>(t70);
			} else {
				t66 = ib50a5158d0793bd1(l, lid0, t60, t65, x6);
			}
			let t74: R<1> = R([t66[0]]);
			let t75 = splat(4u32);
			let t76: R<1> = R([vaddq_u32(x5[0], t75[0])]);
			let t77 = words1(t76);
			stj_u32(t60, t74, |j| (x0 as *mut u8).add(t77[j] as usize * 1));
		}
		let t78: R<1> = R([vandq_u32(t13[0], live[0])]);
		let t79 = splat(1u32);
		let t80: R<1> = R([vaddq_u32(x9[0], t79[0])]);
		let t81 = x9;
		x9 = t80;
		t13 = R([vandq_u32(t13[0], live[0])]);
	}
	if any(&live) {
		let t82 = Z1;
		let t83: R<1> = R([vaddq_u32(x5[0], t82[0])]);
		let t84 = ix_on(live, t83);
		let t85 = ld_u32(x0 as *const u8, t84, 1);
		let t86: R<1> = R([vaddq_u32(t85[0], x4[0])]);
		let t87 = words1(t83);
		stj_u32(live, t86, |j| (x0 as *mut u8).add(t87[j] as usize * 1));
		let t88 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t88[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rr_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1436fe7db4e6b6f(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 36], x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	x3 = i69a44e433973f62c(l, lid0, live, t0, &mut (*((*x0)[5..].as_mut_ptr() as *mut [R<2>; 31])), x2);
	let t1 = (*x0)[1];
	let t2 = i69a44e433973f62c(l, lid0, live, t1, &mut (*((*x0)[5..].as_mut_ptr() as *mut [R<2>; 31])), x1);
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

/// `wave_source_write_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic15986c5605d588b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ib8ac136404b55f68(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib8ac136404b55f68(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `scan_item`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic171945e7a3207a3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>, mut x4: R<1>) -> [[u8; 32]; 8] {
	let mut x12 = [[0u8; 56]; 8];
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x5_26: u16 = 0;
	let [mut x8, mut x9, mut x10, mut x11, mut x5_0, mut x5_4, mut x5_8, mut x5_12, mut x5_16, mut x5_20, mut x5_24, mut x5_25, mut x5_28] = [Z1; 13];
	let mut live = k;
	let mut res: [[u8; 32]; 8] = [[0u8; 32]; 8];
	if !any(&live) { return res; }
	x5_24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	x5_25 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	let t0 = splat(4294967295u32);
	x5_28 = t0;
	let t1: R<1> = R([vcltq_u32(x4[0], x3[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = ia6b5768d1d484c62(l, lid0, t2, (x0.wrapping_add(24usize) as *const *const u8).read_unaligned(), x4);
		let t4 = iota(0u32);
		let t5 = ix_on(t2, t4);
		let t6 = ld_u32((t3.as_ptr() as *const u8) as *const u8, t5, 24);
		x5_0 = R([vbslq_u32(t2[0], t6[0], x5_0[0])]);
		let t7 = ix_on(t2, t4);
		let t8 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(4) as *const u8, t7, 24);
		x5_4 = R([vbslq_u32(t2[0], t8[0], x5_4[0])]);
		let t9 = ix_on(t2, t4);
		let t10 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 24);
		x5_8 = R([vbslq_u32(t2[0], t10[0], x5_8[0])]);
		let t11 = ix_on(t2, t4);
		let t12 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(12) as *const u8, t11, 24);
		x5_12 = R([vbslq_u32(t2[0], t12[0], x5_12[0])]);
		let t13 = ix_on(t2, t4);
		let t14 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(16) as *const u8, t13, 24);
		x5_16 = R([vbslq_u32(t2[0], t14[0], x5_16[0])]);
		let t15 = ix_on(t2, t4);
		let t16 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(20) as *const u8, t15, 24);
		x5_20 = R([vbslq_u32(t2[0], t16[0], x5_20[0])]);
		let mut t17 = [[0u8; 32]; 8];
		let t18 = core::mem::transmute::<R<1>, [u32; 8]>(x5_0);
		let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x5_4);
		let t20 = core::mem::transmute::<R<1>, [u32; 8]>(x5_8);
		let t21 = core::mem::transmute::<R<1>, [u32; 8]>(x5_12);
		let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x5_16);
		let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x5_20);
		let t24 = core::mem::transmute::<R<1>, [u32; 8]>(x5_24);
		let t25 = core::mem::transmute::<R<1>, [u32; 8]>(x5_25);
		let t26 = core::mem::transmute::<R<1>, [u32; 8]>(x5_28);
		for j in 0..8 { (t17[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t18[j]); (t17[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t19[j]); (t17[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t20[j]); (t17[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t21[j]); (t17[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t22[j]); (t17[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t23[j]); (t17[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t24[j] != 0); (t17[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t25[j] != 0); (t17[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x5_26); (t17[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t26[j]); }
		let t27 = core::mem::transmute::<R<1>, [u32; 8]>(t2);
		for j in 0..8 { if t27[j] != 0 { res[j] = (((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x4 = R([vsubq_u32(x4[0], x3[0])]);
		x6 = (x2.wrapping_add(320usize) as *const u32).read_unaligned();
		x7 = (x2.wrapping_add(324usize) as *const u32).read_unaligned();
		let t28 = Z1;
		let t29: R<1> = R([vceqq_u32(x4[0], t28[0])]);
		let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
		if any(&t30) {
			let t31 = i6e79adbd32c800ab(l, lid0, t30, x2, 328u32, 328u32.wrapping_add(x6));
			let t32 = splat((t31.as_ptr() as *const u32).read_unaligned());
			x5_0 = R([vbslq_u32(t30[0], t32[0], x5_0[0])]);
			let t33 = splat((t31.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
			x5_4 = R([vbslq_u32(t30[0], t33[0], x5_4[0])]);
			let t34 = splat((t31.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
			x5_8 = R([vbslq_u32(t30[0], t34[0], x5_8[0])]);
			let t35 = splat((t31.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
			x5_12 = R([vbslq_u32(t30[0], t35[0], x5_12[0])]);
			let t36 = splat((t31.as_ptr().wrapping_add(16) as *const u32).read_unaligned());
			x5_16 = R([vbslq_u32(t30[0], t36[0], x5_16[0])]);
			let t37 = splat((t31.as_ptr().wrapping_add(20) as *const u32).read_unaligned());
			x5_20 = R([vbslq_u32(t30[0], t37[0], x5_20[0])]);
			let t38 = splat(320u32);
			x5_28 = R([vbslq_u32(t30[0], t38[0], x5_28[0])]);
			let mut t39 = [[0u8; 32]; 8];
			let t40 = core::mem::transmute::<R<1>, [u32; 8]>(x5_0);
			let t41 = core::mem::transmute::<R<1>, [u32; 8]>(x5_4);
			let t42 = core::mem::transmute::<R<1>, [u32; 8]>(x5_8);
			let t43 = core::mem::transmute::<R<1>, [u32; 8]>(x5_12);
			let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x5_16);
			let t45 = core::mem::transmute::<R<1>, [u32; 8]>(x5_20);
			let t46 = core::mem::transmute::<R<1>, [u32; 8]>(x5_24);
			let t47 = core::mem::transmute::<R<1>, [u32; 8]>(x5_25);
			let t48 = core::mem::transmute::<R<1>, [u32; 8]>(x5_28);
			for j in 0..8 { (t39[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t40[j]); (t39[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t41[j]); (t39[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t42[j]); (t39[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t43[j]); (t39[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t44[j]); (t39[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t45[j]); (t39[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t46[j] != 0); (t39[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t47[j] != 0); (t39[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x5_26); (t39[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t48[j]); }
			let t49 = core::mem::transmute::<R<1>, [u32; 8]>(t30);
			for j in 0..8 { if t49[j] != 0 { res[j] = (((t39.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t30[0])]);
		}
		if any(&live) {
			let t50 = splat(1u32);
			let t51: R<1> = R([vceqq_u32(x4[0], t50[0])]);
			let t52: R<1> = R([vandq_u32(live[0], t51[0])]);
			if any(&t52) {
				let t53 = i6e79adbd32c800ab(l, lid0, t52, x2, 328u32.wrapping_add(x6), 328u32.wrapping_add(x6).wrapping_add(x7));
				let t54 = splat((t53.as_ptr() as *const u32).read_unaligned());
				x5_0 = R([vbslq_u32(t52[0], t54[0], x5_0[0])]);
				let t55 = splat((t53.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
				x5_4 = R([vbslq_u32(t52[0], t55[0], x5_4[0])]);
				let t56 = splat((t53.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
				x5_8 = R([vbslq_u32(t52[0], t56[0], x5_8[0])]);
				let t57 = splat((t53.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
				x5_12 = R([vbslq_u32(t52[0], t57[0], x5_12[0])]);
				let t58 = splat((t53.as_ptr().wrapping_add(16) as *const u32).read_unaligned());
				x5_16 = R([vbslq_u32(t52[0], t58[0], x5_16[0])]);
				let t59 = splat((t53.as_ptr().wrapping_add(20) as *const u32).read_unaligned());
				x5_20 = R([vbslq_u32(t52[0], t59[0], x5_20[0])]);
				let t60 = splat(324u32);
				x5_28 = R([vbslq_u32(t52[0], t60[0], x5_28[0])]);
				let mut t61 = [[0u8; 32]; 8];
				let t62 = core::mem::transmute::<R<1>, [u32; 8]>(x5_0);
				let t63 = core::mem::transmute::<R<1>, [u32; 8]>(x5_4);
				let t64 = core::mem::transmute::<R<1>, [u32; 8]>(x5_8);
				let t65 = core::mem::transmute::<R<1>, [u32; 8]>(x5_12);
				let t66 = core::mem::transmute::<R<1>, [u32; 8]>(x5_16);
				let t67 = core::mem::transmute::<R<1>, [u32; 8]>(x5_20);
				let t68 = core::mem::transmute::<R<1>, [u32; 8]>(x5_24);
				let t69 = core::mem::transmute::<R<1>, [u32; 8]>(x5_25);
				let t70 = core::mem::transmute::<R<1>, [u32; 8]>(x5_28);
				for j in 0..8 { (t61[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t62[j]); (t61[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t63[j]); (t61[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t64[j]); (t61[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t65[j]); (t61[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t66[j]); (t61[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t67[j]); (t61[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t68[j] != 0); (t61[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t69[j] != 0); (t61[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x5_26); (t61[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t70[j]); }
				let t71 = core::mem::transmute::<R<1>, [u32; 8]>(t52);
				for j in 0..8 { if t71[j] != 0 { res[j] = (((t61.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
				live = R([vbicq_u32(live[0], t52[0])]);
			}
			if any(&live) {
				let t72 = splat(2u32);
				let t73: R<1> = R([vsubq_u32(x4[0], t72[0])]);
				x8 = R([vshlq_u32(t73[0], vdupq_n_s32(-1))]);
				let t74: R<2>;
				let t75 = bits(&live);
				if t75.count_ones() <= 2 {
					let t76 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
					let mut t77 = [0u32; 16];
					let mut t78 = t75;
					while t78 != 0 {
						let j = t78.trailing_zeros() as usize;
						t78 &= t78 - 1;
						let t79 = i1a98d90487dd19e9(l, lid0, splat(u32::MAX), x0, t76[j]);
						let t80: u64 = t79;
						t77[j] = t80 as u32;
						t77[8 + j] = (t80 >> 32) as u32;
					}
					t74 = core::mem::transmute::<[u32; 16], R<2>>(t77);
				} else {
					let t81 = splat64(x0 as usize as u64);
					t74 = ie94bf0d23aeb4259(l, lid0, live, t81, x8);
				}
				x9 = R([t74[0]]);
				let t82: R<1> = R([vsubq_u32(x4[0], t72[0])]);
				let t83: R<1> = R([vandq_u32(t82[0], vdupq_n_u32(1u32))]);
				let t84 = splat(4u32);
				let t85: R<1> = R([vmulq_u32(t84[0], t83[0])]);
				let t86: R<1> = R([vaddq_u32(x9[0], t85[0])]);
				let t87 = ix_on(live, t86);
				x10 = ld_u32(x1 as *const u8, t87, 1);
				let t88: R<1> = R([vsubq_u32(x4[0], t72[0])]);
				let t89: R<1> = R([vandq_u32(t88[0], vdupq_n_u32(1u32))]);
				x11 = R([vceqq_u32(t89[0], t50[0])]);
				let mut t90 = Z1;
				let t91: R<1> = R([vandq_u32(live[0], x11[0])]);
				let t92: R<1> = R([vbicq_u32(live[0], x11[0])]);
				{
					t90 = R([vbslq_u32(t91[0], t84[0], t90[0])]);
				}
				{
					t90 = R([vbslq_u32(t92[0], t28[0], t90[0])]);
				}
				x5_28 = R([vaddq_u32(x9[0], t90[0])]);
				let mut t93 = Z1;
				let t94: R<1> = R([vandq_u32(live[0], x11[0])]);
				let t95: R<1> = R([vbicq_u32(live[0], x11[0])]);
				{
					let t96: R<1> = R([vceqq_u32(x10[0], t0[0])]);
					let t97: R<1> = R([vshrq_n_u32::<31>(t96[0])]);
					t93 = R([vbslq_u32(t94[0], t97[0], t93[0])]);
				}
				{
					let t98: R<1> = R([vceqq_u32(x10[0], t0[0])]);
					let t99 = splat(4294967294u32);
					let t100: R<1> = R([vceqq_u32(x10[0], t99[0])]);
					let t101: R<1> = R([vorrq_u32(t98[0], t100[0])]);
					let t102: R<1> = R([vshrq_n_u32::<31>(t101[0])]);
					t93 = R([vbslq_u32(t95[0], t102[0], t93[0])]);
				}
				x5_24 = R([vtstq_u32(t93[0], t93[0])]);
				let t103: R<1> = R([vmvnq_u32(x5_24[0])]);
				let t104: R<1> = R([vandq_u32(live[0], t103[0])]);
				if any(&t104) {
					let t105 = i6e79adbd32c800ab(l, lid0, t104, x1, 0u32, 0u32);
					let t106 = splat((t105.as_ptr() as *const u32).read_unaligned());
					x5_0 = R([vbslq_u32(t104[0], t106[0], x5_0[0])]);
					let t107 = splat((t105.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
					x5_4 = R([vbslq_u32(t104[0], t107[0], x5_4[0])]);
					let t108 = splat((t105.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
					x5_8 = R([vbslq_u32(t104[0], t108[0], x5_8[0])]);
					let t109 = splat((t105.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
					x5_12 = R([vbslq_u32(t104[0], t109[0], x5_12[0])]);
					let t110 = splat((t105.as_ptr().wrapping_add(16) as *const u32).read_unaligned());
					x5_16 = R([vbslq_u32(t104[0], t110[0], x5_16[0])]);
					let t111 = splat((t105.as_ptr().wrapping_add(20) as *const u32).read_unaligned());
					x5_20 = R([vbslq_u32(t104[0], t111[0], x5_20[0])]);
					let mut t112 = [[0u8; 32]; 8];
					let t113 = core::mem::transmute::<R<1>, [u32; 8]>(x5_0);
					let t114 = core::mem::transmute::<R<1>, [u32; 8]>(x5_4);
					let t115 = core::mem::transmute::<R<1>, [u32; 8]>(x5_8);
					let t116 = core::mem::transmute::<R<1>, [u32; 8]>(x5_12);
					let t117 = core::mem::transmute::<R<1>, [u32; 8]>(x5_16);
					let t118 = core::mem::transmute::<R<1>, [u32; 8]>(x5_20);
					let t119 = core::mem::transmute::<R<1>, [u32; 8]>(x5_24);
					let t120 = core::mem::transmute::<R<1>, [u32; 8]>(x5_25);
					let t121 = core::mem::transmute::<R<1>, [u32; 8]>(x5_28);
					for j in 0..8 { (t112[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t113[j]); (t112[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t114[j]); (t112[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t115[j]); (t112[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t116[j]); (t112[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t117[j]); (t112[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t118[j]); (t112[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t119[j] != 0); (t112[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t120[j] != 0); (t112[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x5_26); (t112[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t121[j]); }
					let t122 = core::mem::transmute::<R<1>, [u32; 8]>(t104);
					for j in 0..8 { if t122[j] != 0 { res[j] = (((t112.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
					live = R([vbicq_u32(live[0], t104[0])]);
				}
				if any(&live) {
					let t123 = i02c6446cafed1c2e(l, lid0, live, x0, x8);
					let t124 = core::mem::transmute::<R<1>, [u32; 8]>(live);
					for j in 0..8 { if t124[j] != 0 { core::ptr::copy(((t123.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)), ((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *mut u8, 56); } }
					let mut t125 = Z1;
					let t126: R<1> = R([vandq_u32(live[0], x11[0])]);
					let t127: R<1> = R([vbicq_u32(live[0], x11[0])]);
					if any(&t126) {
						let t128 = iota(0u32);
						let t129 = ix_on(t126, t128);
						let t130 = ld_u8((x12.as_mut_ptr() as *const u8).wrapping_add(50u64 as usize) as *const u8, t129, 56);
						t125 = R([vbslq_u32(t126[0], t130[0], t125[0])]);
					}
					if any(&t127) {
						let t131 = iota(0u32);
						let t132 = ix_on(t127, t131);
						let t133 = ld_u8((x12.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t132, 56);
						t125 = R([vbslq_u32(t127[0], t133[0], t125[0])]);
					}
					x5_24 = R([vtstq_u32(t125[0], t125[0])]);
					let t134: R<1> = R([vceqq_u32(x10[0], t0[0])]);
					x5_25 = R([vorrq_u32(x11[0], t134[0])]);
					let mut t135 = Z2;
					let t136: R<1> = R([vandq_u32(live[0], x11[0])]);
					let t137: R<1> = R([vbicq_u32(live[0], x11[0])]);
					{
						let t138 = iota(0u32);
						let t139: R<1> = R([vmulq_u32(t138[0], vdupq_n_u32(56))]);
						let t140: R<1> = R([vmulhiq_u32(t138[0], vdupq_n_u32(56))]);
						let t141 = cat_w(lo(t139), lo(t140));
						let t142 = splat64((x12.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t141;
						let t143 = cat_w(lo(t142), hi(t142));
						t135 = R(core::array::from_fn(|r| vbslq_u32(t136[0], t143[r], t135[r])));
					}
					{
						let t144 = iota(0u32);
						let t145: R<1> = R([vmulq_u32(t144[0], vdupq_n_u32(56))]);
						let t146: R<1> = R([vmulhiq_u32(t144[0], vdupq_n_u32(56))]);
						let t147 = cat_w(lo(t145), lo(t146));
						let t148 = splat64((x12.as_mut_ptr() as *const u8) as usize as u64) + t147;
						let t149 = cat_w(lo(t148), hi(t148));
						t135 = R(core::array::from_fn(|r| vbslq_u32(t137[0], t149[r], t135[r])));
					}
					x5_0 = lda_u32(t135, live);
					let t150 = t135 + splat64(4u64);
					x5_4 = lda_u32(t150, live);
					let t151 = t135 + splat64(8u64);
					x5_8 = lda_u32(t151, live);
					let t152 = t135 + splat64(12u64);
					x5_12 = lda_u32(t152, live);
					let t153 = t135 + splat64(16u64);
					x5_16 = lda_u32(t153, live);
					let t154 = t135 + splat64(20u64);
					x5_20 = lda_u32(t154, live);
					let mut t155 = [[0u8; 32]; 8];
					let t156 = core::mem::transmute::<R<1>, [u32; 8]>(x5_0);
					let t157 = core::mem::transmute::<R<1>, [u32; 8]>(x5_4);
					let t158 = core::mem::transmute::<R<1>, [u32; 8]>(x5_8);
					let t159 = core::mem::transmute::<R<1>, [u32; 8]>(x5_12);
					let t160 = core::mem::transmute::<R<1>, [u32; 8]>(x5_16);
					let t161 = core::mem::transmute::<R<1>, [u32; 8]>(x5_20);
					let t162 = core::mem::transmute::<R<1>, [u32; 8]>(x5_24);
					let t163 = core::mem::transmute::<R<1>, [u32; 8]>(x5_25);
					let t164 = core::mem::transmute::<R<1>, [u32; 8]>(x5_28);
					for j in 0..8 { (t155[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t156[j]); (t155[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t157[j]); (t155[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t158[j]); (t155[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t159[j]); (t155[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t160[j]); (t155[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t161[j]); (t155[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t162[j] != 0); (t155[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t163[j] != 0); (t155[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x5_26); (t155[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t164[j]); }
					let t165 = core::mem::transmute::<R<1>, [u32; 8]>(live);
					for j in 0..8 { if t165[j] != 0 { res[j] = (((t155.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `intern_place`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1abf1badf47cabd(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32, x5: u32, x6: u32) {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x7: u32 = 0;
	let mut live = splat(u32::MAX);
	if ((x3) == (0u32)) {
		return;
	}
	x7 = x2;
	loop {
		if !(x7 < x2.wrapping_add(x3)) { break; }
		let t0 = if4f8b1f886891105(l, lid0, splat(u32::MAX), x0, 72u32, 8u32);
		let t1: u64 = (a0.wrapping_add((t0.wrapping_add(8u32.wrapping_mul(x7)) as u64) as usize) as *const u64).read_unaligned();
		icfec4711ccae5f52(l, lid0, splat(u32::MAX), x0, x1.wrapping_add(x7), t1);
		let t2 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	i6bb0d06247a0251e(l, lid0, splat(u32::MAX), x0, 56u32, x4.wrapping_add(x3));
	i6bb0d06247a0251e(l, lid0, splat(u32::MAX), x0, 40u32, x5.wrapping_add(x6));
	i6bb0d06247a0251e(l, lid0, splat(u32::MAX), x0, 32u32, x2.wrapping_add(x3));
}

/// `wv_writes`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1ed42fd1b467e8a(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x0[0], t0[0])]);
	let t2 = splat(4294967294u32);
	let t3: R<1> = R([vcneq_u32(x0[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(t1[0], t3[0])]);
	let t5 = splat(4294967293u32);
	let t6: R<1> = R([vcneq_u32(x0[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(t4[0], t6[0])]);
	let t8 = splat(4294967292u32);
	let t9: R<1> = R([vcneq_u32(x0[0], t8[0])]);
	res = R([vandq_u32(t7[0], t9[0])]);
	return res;
}

/// `ord_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2162f4df4cdfd21(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8) -> [u8; 144] {
	let mut x5 = [0u8; 144];
	let mut x4: *const u8 = core::ptr::null();
	let mut x6: u32 = 0;
	let mut x3_0: u64 = 0;
	let mut x3_8: u32 = 0;
	let mut x3_12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 144] = [0u8; 144];
	if !any(&live) { return res; }
	x3_0 = (x2 as *const u64).read_unaligned();
	x3_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x3_12 = (x2.wrapping_add(12) as *const u32).read_unaligned();
	x4 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t0 = iccf92246b536d40a(l, lid0, live, arg0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x5.as_mut_ptr() as *const u8) as *mut u8, 80); }
	((x5.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut u32).write_unaligned(x3_8);
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t1: u32;
		if ((x6) < (x3_8)) {
			t1 = (x3_0.wrapping_shr((16u32.wrapping_mul(x6) as u64) as u32) as u32) & 65535u32;
		} else {
			t1 = 0u32;
		}
		((x5.as_mut_ptr() as *const u8).wrapping_add(80usize).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t1);
		let t2 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	((x5.as_mut_ptr() as *const u8).wrapping_add(104usize) as *mut u32).write_unaligned(x3_12);
	let t3 = ie7fef533ff36bfe2(l, lid0, live, x4, x3_12, x5.as_mut_ptr() as *const u8);
	((x5.as_mut_ptr() as *const u8).wrapping_add(136usize) as *mut bool).write_unaligned(t3 != 4294967295u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(108usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(48usize) as *const u32).read_unaligned().wrapping_sub(((x5.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned()));
	((x5.as_mut_ptr() as *const u8).wrapping_add(112usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(108usize) as *const u32).read_unaligned().wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0));
	((x5.as_mut_ptr() as *const u8).wrapping_add(116usize) as *mut u32).write_unaligned(384u32.wrapping_add((x4.wrapping_add(352usize) as *const u64).read_unaligned() as u32));
	((x5.as_mut_ptr() as *const u8).wrapping_add(120usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned().wrapping_add(32u32));
	((x5.as_mut_ptr() as *const u8).wrapping_add(124usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(120usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(((x5.as_mut_ptr() as *const u8).wrapping_add(108usize) as *const u32).read_unaligned()).wrapping_add(7u32) & (!7u32)));
	((x5.as_mut_ptr() as *const u8).wrapping_add(128usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(124usize) as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(((x5.as_mut_ptr() as *const u8).wrapping_add(112usize) as *const u32).read_unaligned())));
	((x5.as_mut_ptr() as *const u8).wrapping_add(132usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(128usize) as *const u32).read_unaligned().wrapping_add(16u32));
	res = ((x5.as_mut_ptr() as *const u8) as *const [u8; 144]).read_unaligned();
	return res;
}

/// `ic_len`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic222c997abfacc75(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	return res;
}

/// `wave_gate_gate_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic231b790186eee6d(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `rr_lang_fns_at`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic23796f2525c91f5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = (x0.wrapping_add(328usize) as *const u32).read_unaligned();
	x2 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	x3 = 336u32.wrapping_add(4u32.wrapping_mul(x1));
	res = x3.wrapping_add(4u32.wrapping_mul(x2)).wrapping_add((x0.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x2.wrapping_sub(1u32))) as u64) as usize) as *const u32).read_unaligned()).wrapping_add(3u32) & (!3u32);
	return res;
}

/// `atoms_append`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic26131c7e7afed9b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<2>) -> u32 {
    let a0: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x6, mut x10, mut x11, mut x12] = [Z1; 4];
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = ib4824771414547f4(l, lid0, live, x0, 32u32);
	x4 = ib4824771414547f4(l, lid0, live, x0, 40u32);
	x5 = ib4824771414547f4(l, lid0, live, x0, 48u32);
	x6 = idd064f70cb3cdea1(l, lid0, live, x1);
	x7 = ib4824771414547f4(l, lid0, live, x0, 56u32);
	let t0 = ib4824771414547f4(l, lid0, live, x0, 16u32);
	let mut t1 = splat(if x3 >= t0 { u32::MAX } else { 0 });
	if !(((x3) >= (t0))) {
		let t2 = splat(x4);
		let t3: R<1> = R([vaddq_u32(t2[0], x6[0])]);
		let t4 = ib4824771414547f4(l, lid0, live, x0, 24u32);
		let t5 = splat(t4);
		t1 = R([vcgtq_u32(t3[0], t5[0])]);
	}
	let t6 = splat(if x7 >= x5.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32) { u32::MAX } else { 0 });
	let t7: R<1> = R([vorrq_u32(t1[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(t7[0], live[0])]);
	if any(&t8) {
		res = 4294967295u32;
		return res;
	}
	let t9 = ib4824771414547f4(l, lid0, live, x0, 0u32);
	x8 = t9.wrapping_add(x3);
	let t10 = if4f8b1f886891105(l, lid0, live, x0, 88u32, 1u32);
	x9 = t10.wrapping_add(x4);
	x10 = splat(a0);
	let mut t11 = live;
	loop {
		let t12 = idc7d0578fbe271c7(l, lid0, t11, x1, &mut x10, &mut x11);
		x12 = t12;
		let t13 = Z1;
		let t14: R<1> = R([vcneq_u32(t12[0], t13[0])]);
		let t15 = splat(4294967295u32);
		let t16: R<1> = R([vcneq_u32(x12[0], t15[0])]);
		let t17: R<1> = R([vandq_u32(t14[0], t16[0])]);
		t11 = R([vandq_u32(t11[0], t17[0])]);
		if !any(&t11) { break; }
		x13 = 0u32;
		loop {
			let t18 = splat(x13);
			let t19: R<1> = R([vcltq_u32(t18[0], x12[0])]);
			let t20: R<1> = R([vandq_u32(t19[0], t11[0])]);
			if !any(&t20) { break; }
			let t21: R<1> = R([vshlq_u32(x11[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x13) & 31) as i32)))]);
			let t22: R<1> = R([vandq_u32(t21[0], vdupq_n_u32(255))]);
			let t23 = x9;
			x9 = x9.wrapping_add(1u32);
			let t24 = core::mem::transmute::<R<1>, [u32; 8]>(t22);
			let t25 = bits(&t11);
			if t25 != 0 { let j = 31 - t25.leading_zeros() as usize; ((x0 as *const *const u8).read_unaligned().wrapping_add((t23 as u64) as usize) as *mut u8).write_unaligned(t24[j] as u8); }
			let t26 = x13;
			x13 = x13.wrapping_add(1u32);
		}
	}
	let t27 = splat(x4);
	let t28: R<1> = R([vaddq_u32(t27[0], x6[0])]);
	let t29 = if4f8b1f886891105(l, lid0, live, x0, 64u32, 8u32);
	let t30 = core::mem::transmute::<R<1>, [u32; 8]>(t28);
	let t31 = bits(&live);
	if t31 != 0 { let j = 31 - t31.leading_zeros() as usize; ((x0 as *const *const u8).read_unaligned().wrapping_add((t29.wrapping_add(8u32.wrapping_mul(x3)) as u64) as usize) as *mut u64).write_unaligned((t30[j] as usize).wrapping_mul(1) as u64); }
	let t32 = if4f8b1f886891105(l, lid0, live, x0, 72u32, 8u32);
	let t33 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
	let t34 = bits(&live);
	if t34 != 0 { let j = 31 - t34.leading_zeros() as usize; ((x0 as *const *const u8).read_unaligned().wrapping_add((t32.wrapping_add(8u32.wrapping_mul(x3)) as u64) as usize) as *mut u64).write_unaligned((t33[8 + j] as u64) << 32 | t33[j] as u64); }
	i6bb0d06247a0251e(l, lid0, live, x0, 56u32, x7.wrapping_add(1u32));
	if6cda26ab58397d6(l, lid0, live, x0, x8, x2);
	let t35 = splat(x4);
	let t36: R<1> = R([vaddq_u32(t35[0], x6[0])]);
	i9fd3e3c9393cea65(l, lid0, live, x0, 40u32, t36);
	i6bb0d06247a0251e(l, lid0, live, x0, 32u32, x3.wrapping_add(1u32));
	res = x8;
	return res;
}

/// `clif_rel_group`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic27d7adb93d375ca(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: u32, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
	let [mut x6, mut x7, mut x9, mut x10, mut x13, mut x14, mut x17, mut x19, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34] = [Z1; 21];
	let [mut x8, mut x18, mut x35, mut x36, mut x37, mut x38, mut x39] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	let t0 = Z1;
	x6 = t0;
	x7 = t0;
	x8 = splat64(0u64);
	x4 = x1;
	x5 = x2;
	x6 = R([x3[0]]);
	let t1 = x0 + splat64(x4.wrapping_add(112u32) as u64);
	x9 = lda_u32(t1, live);
	x10 = x9;
	x11 = x4.wrapping_add(112u32);
	x12 = x11 & (18446744073709551608u64 as u32);
	let t2 = splat(8u32);
	x13 = R([vmulq_u32(x10[0], t2[0])]);
	let t3 = splat(x12);
	x14 = R([vaddq_u32(t3[0], x13[0])]);
	x15 = x5;
	x16 = x15.wrapping_mul(120u32);
	let t4 = splat(x16);
	x7 = R([vaddq_u32(x14[0], t4[0])]);
	let t5 = splat(36u32);
	let t6: R<1> = R([vaddq_u32(x7[0], t5[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = x0 + cat_w(t7, Z1);
	x17 = lda_u32(t8, live);
	x18 = cat_w(lo(x17), Z1);
	let t9 = eq64(x18, splat64(0u64));
	x19 = R([vshrq_n_u32::<31>(t9[0])]);
	let t10 = splat(0i32 as u32);
	let t11: R<1> = R([vcneq_u32(x19[0], t10[0])]);
	let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
	{
		x20 = 0u64;
		x21 = x20;
		let t13 = splat64(x21);
		x8 = R(core::array::from_fn(|r| vbslq_u32(t12[0], t13[r], x8[r])));
	}
	let t14: R<1> = R([vbicq_u32(live[0], t11[0])]);
	{
		let t15 = splat(24u32);
		let t16: R<1> = R([vaddq_u32(x7[0], t15[0])]);
		let t17: R<1> = R([t16[0]]);
		let t18 = x0 + cat_w(t17, Z1);
		x22 = lda_u32(t18, t14);
		x23 = R([vandq_u32(x6[0], x22[0])]);
		let t19 = splat(32u32);
		let t20: R<1> = R([vaddq_u32(x7[0], t19[0])]);
		let t21: R<1> = R([t20[0]]);
		let t22 = x0 + cat_w(t21, Z1);
		x24 = lda_u32(t22, t14);
		x25 = x24;
		x26 = R([vaddq_u32(x7[0], t19[0])]);
		let t23 = splat(18446744073709551612u64 as u32);
		x27 = R([vandq_u32(x26[0], t23[0])]);
		let t24 = splat(4u32);
		x28 = R([vmulq_u32(x25[0], t24[0])]);
		x29 = R([vaddq_u32(x27[0], x28[0])]);
		let t25: R<1>;
		if ((2u32) < (32u32)) {
			t25 = R([vshlq_u32(x23[0], vdupq_n_s32((2u32 & 31) as i32))]);
		} else {
			t25 = t0;
		}
		x30 = t25;
		x31 = R([vaddq_u32(x29[0], x30[0])]);
		let t26: R<1> = R([x31[0]]);
		let t27 = x0 + cat_w(t26, Z1);
		x32 = lda_u32(t27, t14);
		let t28: R<1> = R([vaddq_u32(x31[0], t24[0])]);
		let t29: R<1> = R([t28[0]]);
		let t30 = x0 + cat_w(t29, Z1);
		x33 = lda_u32(t30, t14);
		x34 = R([vsubq_u32(x33[0], x32[0])]);
		x35 = cat_w(lo(x32), Z1);
		x36 = shl64(x35, 32u64 as u32);
		x37 = cat_w(lo(x34), Z1);
		x38 = x36 | x37;
		x39 = x38;
		x8 = R(core::array::from_fn(|r| vbslq_u32(t14[0], x39[r], x8[r])));
	}
	res = x8;
	return res;
}

/// `chains_place_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2d0a0315839dc95(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = i66cbcdea38c251b5(l, lid0, live, arg0, x2);
	return res;
}

