//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `probe_open`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib881a4fd4a83f11c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) {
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
	let t3 = ibec9f87b41358bac(l, lid0, live, t2, x1);
	let t4 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t4[j] != 0 { core::ptr::copy(((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), (x0b.wrapping_add(16u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 80); } }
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
	let t23: R<1> = R([vbicq_u32(live[0], t22[0])]);
	let mut t24: R<1> = t22;
	if any(&t23) {
		let t25 = ix_on(t23, t0);
		let t26 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t25, 200);
		let t27 = Z1;
		let t28: R<1> = R([vceqq_u32(t26[0], t27[0])]);
		let t29: R<1> = R([vandq_u32(t23[0], t28[0])]);
		let mut t30: R<1> = t28;
		if any(&t29) {
			let t31 = ix_on(t29, t0);
			let t32 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t31, 200);
			let t33 = splat(4294967295u32);
			let t34: R<1> = R([vceqq_u32(t32[0], t33[0])]);
			t30 = R([vbslq_u32(t29[0], t34[0], t30[0])]);
		}
		t24 = R([vbslq_u32(t23[0], t30[0], t24[0])]);
	}
	let t35: R<1> = R([vandq_u32(live[0], t24[0])]);
	{
		live = R([vbicq_u32(live[0], t35[0])]);
	}
	if any(&live) {
		let t36 = ix_on(live, t6);
		let t37 = ld_u8((t3.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t36, 80);
		let t38: R<1> = R([vtstq_u32(t37[0], t37[0])]);
		let t39: R<1> = R([vandq_u32(live[0], t38[0])]);
		if any(&t39) {
			let t40 = ix_on(t39, t0);
			let t41 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t40, 200);
			let t42 = Z1;
			let t43: R<1> = R([vceqq_u32(t41[0], t42[0])]);
			let t44: R<1> = R([vandq_u32(t39[0], t43[0])]);
			{
				live = R([vbicq_u32(live[0], t44[0])]);
			}
			let t45: R<1> = R([vandq_u32(t39[0], live[0])]);
			if any(&t45) {
				let t46: R<1>;
				let t47 = bits(&t45);
				if t47.count_ones() <= 2 {
					let mut t48 = [0u32; 16];
					let mut t49 = t47;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
						t48[j] = t50;
					}
					t46 = core::mem::transmute::<[u32; 16], R<1>>(t48);
				} else {
					let t51: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
					let t52: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
					let t53 = cat_w(lo(t51), lo(t52));
					let t54 = splat64(x0b as usize as u64) + t53;
					let t55 = cat_w(lo(t54), hi(t54));
					t46 = i046cb95311d890c8(l, lid0, t45, t55, t42);
				}
				let t56 = splat(16u32);
				let t57: R<1> = R([vcltq_u32(t46[0], t56[0])]);
				let mut t58 = Z2;
				let t59: R<1> = R([vandq_u32(t45[0], t57[0])]);
				let t60: R<1> = R([vbicq_u32(t45[0], t57[0])]);
				if any(&t59) {
					let t61 = ix_on(t59, t6);
					let t62 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t61, 80);
					let t63: R<1>;
					let t64 = bits(&t59);
					if t64.count_ones() <= 2 {
						let mut t65 = [0u32; 16];
						let mut t66 = t64;
						while t66 != 0 {
							let j = t66.trailing_zeros() as usize;
							t66 &= t66 - 1;
							let t67 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							t65[j] = t67;
						}
						t63 = core::mem::transmute::<[u32; 16], R<1>>(t65);
					} else {
						let t68: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
						let t69: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
						let t70 = cat_w(lo(t68), lo(t69));
						let t71 = splat64(x0b as usize as u64) + t70;
						let t72 = cat_w(lo(t71), hi(t71));
						t63 = i046cb95311d890c8(l, lid0, t59, t72, t42);
					}
					let t73 = splat(8u32);
					let t74: R<1> = R([vmulq_u32(t73[0], t63[0])]);
					let t75 = splat(648u32);
					let t76: R<1> = R([vaddq_u32(t75[0], t74[0])]);
					let t77: R<1> = R([t76[0]]);
					let t78 = t62 + cat_w(t77, Z1);
					let t79 = lda_u64(t78, t59);
					t58 = R(core::array::from_fn(|r| vbslq_u32(t59[0], t79[r], t58[r])));
				}
				{
					let t80 = splat64(0u64);
					t58 = R(core::array::from_fn(|r| vbslq_u32(t60[0], t80[r], t58[r])));
				}
				x3 = t58;
				let t81 = eq64(x3, splat64(0u64));
				let t82: R<1> = R([vandq_u32(t45[0], t81[0])]);
				{
					live = R([vbicq_u32(live[0], t82[0])]);
				}
				let t83: R<1> = R([vandq_u32(t45[0], live[0])]);
				if any(&t83) {
					let t84 = ix_on(t83, t6);
					let t85 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t84, 80);
					let t86 = t85 + splat64(632u64);
					x4 = lda_u32(t86, t83);
					let t87 = splat(3u32);
					let t88 = words1(t0);
					stj_u32(t83, t87, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t88[j] as usize * 200));
					let t89: R<2>;
					let t90 = bits(&t83);
					if t90.count_ones() <= 2 {
						let t91 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
						let t92 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
						let mut t93 = [0u32; 32];
						let mut t94 = t90;
						while t94 != 0 {
							let j = t94.trailing_zeros() as usize;
							t94 &= t94 - 1;
							let t95 = i76770aa9d4fe605b(l, lid0, splat(u32::MAX), (t91[16 + j] as u64) << 32 | t91[j] as u64, t92[j]);
							let t96: u64 = t95;
							t93[j] = t96 as u32;
							t93[16 + j] = (t96 >> 32) as u32;
						}
						t89 = core::mem::transmute::<[u32; 32], R<2>>(t93);
					} else {
						t89 = ib078bf246a262a09(l, lid0, t83, x3, x4);
					}
					let t97 = words1(t0);
					stj_u64(t83, t89, |j| (x0b.wrapping_add(176u64 as usize) as *mut u8).add(t97[j] as usize * 200));
					let t98 = ix_on(t83, t6);
					let t99 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t98, 80);
					let t100: R<2>;
					let t101 = bits(&t83);
					if t101.count_ones() <= 2 {
						let mut t102 = [0u32; 32];
						let mut t103 = t101;
						while t103 != 0 {
							let j = t103.trailing_zeros() as usize;
							t103 &= t103 - 1;
							let t104 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							let t105: u64 = t104 as u64;
							t102[j] = t105 as u32;
							t102[16 + j] = (t105 >> 32) as u32;
						}
						t100 = core::mem::transmute::<[u32; 32], R<2>>(t102);
					} else {
						let t106: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
						let t107: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
						let t108 = cat_w(lo(t106), lo(t107));
						let t109 = splat64(x0b as usize as u64) + t108;
						let t110 = cat_w(lo(t109), hi(t109));
						t100 = ib7ea59d01a9d09cb(l, lid0, t83, t110, 0u32);
					}
					let t111: R<1>;
					let t112 = bits(&t83);
					if t112.count_ones() <= 2 {
						let t113 = core::mem::transmute::<R<2>, [u32; 32]>(t100);
						let t114 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
						let mut t115 = [0u32; 16];
						let mut t116 = t112;
						while t116 != 0 {
							let j = t116.trailing_zeros() as usize;
							t116 &= t116 - 1;
							let t117 = i87318ad3e22927be(l, lid0, splat(u32::MAX), ((t113[16 + j] as u64) << 32 | t113[j] as u64) as i64, t114[j]);
							t115[j] = t117;
						}
						t111 = core::mem::transmute::<[u32; 16], R<1>>(t115);
					} else {
						t111 = i3e5aa0d5c66006d2(l, lid0, t83, t100, x4);
					}
					let t118 = splat(4u32);
					let t119: R<1> = R([vmulq_u32(t118[0], t111[0])]);
					let t120: R<1> = R([t119[0]]);
					let t121 = x3 + cat_w(t120, Z1);
					let t122 = t99 + t121;
					let t123 = lda_u32(t122, t83);
					let t124 = words1(t0);
					stj_u32(t83, t123, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t124[j] as usize * 200));
					let t125 = words1(t0);
					stj_u32(t83, t42, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t125[j] as usize * 200));
					live = R([vbicq_u32(live[0], t83[0])]);
				}
			}
		}
		if any(&live) {
			let t126 = ix_on(live, t0);
			let t127 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t126, 200);
			let t128 = Z1;
			let t129: R<1> = R([vcneq_u32(t127[0], t128[0])]);
			let t130: R<1> = R([vandq_u32(live[0], t129[0])]);
			let mut t131: R<1> = t129;
			if any(&t130) {
				let t132: R<1>;
				let t133 = bits(&t130);
				if t133.count_ones() <= 2 {
					let t134 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
					let mut t135 = [0u32; 16];
					let mut t136 = t133;
					while t136 != 0 {
						let j = t136.trailing_zeros() as usize;
						t136 &= t136 - 1;
						let t137 = i97abe7a30354f859(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t134[j]);
						t135[j] = if t137 { u32::MAX } else { 0 };
					}
					t132 = core::mem::transmute::<[u32; 16], R<1>>(t135);
				} else {
					t132 = ifd59683f8bd56678(l, lid0, t130, x0b, x0i, x1);
				}
				let t138: R<1> = R([vmvnq_u32(t132[0])]);
				t131 = R([vbslq_u32(t130[0], t138[0], t131[0])]);
			}
			let t139: R<1> = R([vandq_u32(live[0], t131[0])]);
			if any(&t139) {
				let t140 = ix_on(t139, t0);
				let t141 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t140, 200);
				let t142 = words1(t0);
				stj_u32(t139, t141, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t142[j] as usize * 200));
				live = R([vbicq_u32(live[0], t139[0])]);
			}
			if any(&live) {
				let t143 = ib3cb0ef6f1dad12a(l, lid0, live, x0b, x0i, t3.as_ptr() as *const u8, 0u32);
				let t144: R<1> = R([vandq_u32(live[0], t143[0])]);
				{
					live = R([vbicq_u32(live[0], t144[0])]);
				}
				if any(&live) {
					let t145 = ix_on(live, t0);
					let t146 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t145, 200);
					let t147: R<1> = R([vceqq_u32(t146[0], t128[0])]);
					let t148: R<1> = R([vandq_u32(live[0], t147[0])]);
					{
						live = R([vbicq_u32(live[0], t148[0])]);
					}
					if any(&live) {
						x5 = t128;
						let mut t149 = live;
						loop {
							let t150 = ix_on(t149, t0);
							let t151 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t150, 200);
							let t152: R<1> = R([vcltq_u32(x5[0], t151[0])]);
							let t153: R<1> = R([vandq_u32(t149[0], t152[0])]);
							let mut t154: R<1> = t152;
							if any(&t153) {
								let t155 = ix_on(t153, t6);
								let t156 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t155, 80);
								let t157: R<1> = R([vcltq_u32(x5[0], t156[0])]);
								t154 = R([vbslq_u32(t153[0], t157[0], t154[0])]);
							}
							let t158: R<1> = R([vandq_u32(t149[0], t154[0])]);
							let mut t159: R<1> = t154;
							if any(&t158) {
								let t160 = ix_on(t158, t6);
								let t161 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t160, 80);
								let t162: R<1> = R([x5[0]]);
								let t163 = t161 + cat_w(t162, Z1);
								let t164 = lda_u8(t163, t158);
								let t165: R<1>;
								let t166 = bits(&t158);
								if t166.count_ones() <= 2 {
									let t167 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
									let mut t168 = [0u32; 16];
									let mut t169 = t166;
									while t169 != 0 {
										let j = t169.trailing_zeros() as usize;
										t169 &= t169 - 1;
										let t170 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t167[j]);
										t168[j] = t170;
									}
									t165 = core::mem::transmute::<[u32; 16], R<1>>(t168);
								} else {
									let t171: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
									let t172: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
									let t173 = cat_w(lo(t171), lo(t172));
									let t174 = splat64(x0b as usize as u64) + t173;
									let t175 = cat_w(lo(t174), hi(t174));
									t165 = i046cb95311d890c8(l, lid0, t158, t175, x5);
								}
								let t176: R<1> = R([vceqq_u32(t164[0], t165[0])]);
								t159 = R([vbslq_u32(t158[0], t176[0], t159[0])]);
							}
							t149 = R([vandq_u32(t149[0], t159[0])]);
							if !any(&t149) { break; }
							let t177 = x5;
							x5 = R([vsubq_u32(x5[0], t149[0])]);
						}
						x6 = 0u32;
						let mut t178 = live;
						loop {
							let mut t179 = splat(if x6 < 2u32 { u32::MAX } else { 0 });
							if (((x6) < (2u32))) {
								let t180 = ix_on(t178, t0);
								let t181 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t180, 200);
								t179 = R([vcltq_u32(x5[0], t181[0])]);
							}
							t178 = R([vandq_u32(t178[0], t179[0])]);
							if !any(&t178) { break; }
							let mut t182 = Z1;
							let mut t183 = splat(if x6 == 1u32 { u32::MAX } else { 0 });
							if (((x6) == (1u32))) {
								let t184 = ix_on(t178, t0);
								let t185 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t184, 200);
								let t186 = splat(1u32);
								t183 = R([vceqq_u32(t185[0], t186[0])]);
							}
							let t187: R<1> = R([vandq_u32(t178[0], t183[0])]);
							let mut t188: R<1> = t183;
							if any(&t187) {
								let t189 = ix_on(t187, t6);
								let t190 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t189, 80);
								let t191 = ne64(t190, splat64(0u64));
								t188 = R([vbslq_u32(t187[0], t191[0], t188[0])]);
							}
							let t192: R<1> = R([vandq_u32(t178[0], t188[0])]);
							let mut t193: R<1> = t188;
							if any(&t192) {
								let t194 = ix_on(t192, t6);
								let t195 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t194, 80);
								let t196: R<1> = R([vcneq_u32(t195[0], t16[0])]);
								t193 = R([vbslq_u32(t192[0], t196[0], t193[0])]);
							}
							let t197: R<1> = R([vandq_u32(t178[0], t193[0])]);
							if any(&t197) {
								let t198 = ix_on(t197, t6);
								let t199 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t198, 80);
								let t200: R<1>;
								let t201 = bits(&t197);
								if t201.count_ones() <= 2 {
									let mut t202 = [0u32; 16];
									let mut t203 = t201;
									while t203 != 0 {
										let j = t203.trailing_zeros() as usize;
										t203 &= t203 - 1;
										let t204 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
										t202[j] = t204;
									}
									t200 = core::mem::transmute::<[u32; 16], R<1>>(t202);
								} else {
									let t205: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
									let t206: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
									let t207 = cat_w(lo(t205), lo(t206));
									let t208 = splat64(x0b as usize as u64) + t207;
									let t209 = cat_w(lo(t208), hi(t208));
									t200 = i046cb95311d890c8(l, lid0, t197, t209, t128);
								}
								let t210: R<2>;
								let t211 = bits(&t197);
								if t211.count_ones() <= 2 {
									let t212 = core::mem::transmute::<R<2>, [u32; 32]>(t199);
									let t213 = core::mem::transmute::<R<1>, [u32; 16]>(t200);
									let mut t214 = [0u32; 32];
									let mut t215 = t211;
									while t215 != 0 {
										let j = t215.trailing_zeros() as usize;
										t215 &= t215 - 1;
										let t216 = i82c196956b6d4d35(l, lid0, splat(u32::MAX), ((t212[16 + j] as u64) << 32 | t212[j] as u64) as usize as *const u8, t213[j]);
										let t217: u64 = t216 as usize as u64;
										t214[j] = t217 as u32;
										t214[16 + j] = (t217 >> 32) as u32;
									}
									t210 = core::mem::transmute::<[u32; 32], R<2>>(t214);
								} else {
									t210 = i227c51ba3514b5aa(l, lid0, t197, t199, t200);
								}
								x7 = t210;
								let t218 = addrs_w(x7, t197);
								let t219 = ne64(x7, splat64(0u64));
								let t220: R<1> = R([vandq_u32(t197[0], t219[0])]);
								if any(&t220) {
									let t221: R<2>;
									let t222 = bits(&t220);
									if t222.count_ones() <= 2 {
										let mut t223 = [0u32; 32];
										let mut t224 = t222;
										while t224 != 0 {
											let j = t224.trailing_zeros() as usize;
											t224 &= t224 - 1;
											let t225 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
											let t226: u64 = t225 as u64;
											t223[j] = t226 as u32;
											t223[16 + j] = (t226 >> 32) as u32;
										}
										t221 = core::mem::transmute::<[u32; 32], R<2>>(t223);
									} else {
										let t227: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
										let t228: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
										let t229 = cat_w(lo(t227), lo(t228));
										let t230 = splat64(x0b as usize as u64) + t229;
										let t231 = cat_w(lo(t230), hi(t230));
										t221 = ib7ea59d01a9d09cb(l, lid0, t220, t231, 0u32);
									}
									let t232 = icba029c2629288b7(l, lid0, t220, x7, t221);
									let t233 = ix_on(t220, t6);
									let t234 = ld_u32((t232.as_ptr() as *const u8) as *const u8, t233, 8);
									x8_0 = R([vbslq_u32(t220[0], t234[0], x8_0[0])]);
									let t235 = ix_on(t220, t6);
									let t236 = ld_u32((t232.as_ptr() as *const u8).wrapping_add(4) as *const u8, t235, 8);
									x8_4 = R([vbslq_u32(t220[0], t236[0], x8_4[0])]);
									let t237 = splat(5u32);
									let t238 = words1(t0);
									stj_u32(t220, t237, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t238[j] as usize * 200));
									let t239 = x7 + splat64(136u64);
									let t240: [usize; 16] = core::array::from_fn(|j| t218[j].wrapping_add(136u64 as u64 as usize));
									let t241 = ix_on(t220, t6);
									let t242 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t241, 80);
									let t243 = t239 - t242;
									let t244: u64 = 1i64 as u64;
									let t245 = splat(t244 as u32);
									let t246 = splat((t244 >> 32) as u32);
									let (mut t247xl, mut t247xh, mut t247yl, mut t247yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
									vst1q_u32(t247xl.as_mut_ptr().add(0), t243[0]); vst1q_u32(t247xh.as_mut_ptr().add(0), t243[1]); vst1q_u32(t247yl.as_mut_ptr().add(0), t245[0]); vst1q_u32(t247yh.as_mut_ptr().add(0), t246[0]);
									for j in 0..16 { let q = (((t247xh[j] as u64) << 32 | t247xl[j] as u64) as i64).checked_div(((t247yh[j] as u64) << 32 | t247yl[j] as u64) as i64).unwrap_or(0) as u64; t247xl[j] = q as u32; t247xh[j] = (q >> 32) as u32; }
									let t248: R<1> = R([vld1q_u32(t247xl.as_ptr().add(0))]);
									let t249: R<1> = R([vld1q_u32(t247xh.as_ptr().add(0))]);
									let t250 = cat_w(t248, t249);
									let t251: R<1> = R([t250[0]]);
									let t252 = words1(t0);
									stj_u32(t220, t251, |j| (x0b.wrapping_add(172u64 as usize) as *mut u8).add(t252[j] as usize * 200));
									let t253 = words1(t0);
									stj_u32(t220, x8_0, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t253[j] as usize * 200));
									let t254 = words1(t0);
									stj_u32(t220, x8_4, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t254[j] as usize * 200));
									live = R([vbicq_u32(live[0], t220[0])]);
								}
							}
							let t255: R<1> = R([vbicq_u32(vandq_u32(t178[0], live[0]), t182[0])]);
							if any(&t255) {
								x9 = 0u32;
								let t256: R<1>;
								let t257 = bits(&t255);
								if t257.count_ones() <= 2 {
									let mut t258 = [0u32; 16];
									let mut t259 = t257;
									while t259 != 0 {
										let j = t259.trailing_zeros() as usize;
										t259 &= t259 - 1;
										let t260: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t261 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t260);
										t258[j] = t261;
									}
									t256 = core::mem::transmute::<[u32; 16], R<1>>(t258);
								} else {
									t256 = i1d154bedb7f4de09(l, lid0, t255, t3.as_ptr() as *const u8, 0u32);
								}
								x10 = t256;
								let mut t262 = t255;
								loop {
									let t263 = splat(x9);
									let t264: R<1> = R([vcltq_u32(t263[0], x10[0])]);
									t262 = R([vandq_u32(t262[0], t264[0])]);
									if !any(&t262) { break; }
									let mut t265 = Z1;
									let t266: R<2>;
									let t267 = bits(&t262);
									if t267.count_ones() <= 2 {
										let mut t268 = [0u32; 32];
										let mut t269 = t267;
										while t269 != 0 {
											let j = t269.trailing_zeros() as usize;
											t269 &= t269 - 1;
											let t270: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t271 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t270, x9);
											let t272: u64 = t271 as usize as u64;
											t268[j] = t272 as u32;
											t268[16 + j] = (t272 >> 32) as u32;
										}
										t266 = core::mem::transmute::<[u32; 32], R<2>>(t268);
									} else {
										t266 = i8c672693af5a6bcf(l, lid0, t262, t3.as_ptr() as *const u8, 0u32, x9);
									}
									x11 = t266;
									let t273 = addrs_w(x11, t262);
									let t274 = x11 + splat64(0u64);
									let t275: [usize; 16] = core::array::from_fn(|j| t273[j].wrapping_add(0u64 as u64 as usize));
									x12 = ldj_u32(|j| (t275[j] as *const u8) as *const u8);
									let t276 = x11 + splat64(4u64);
									let t277: [usize; 16] = core::array::from_fn(|j| t273[j].wrapping_add(4u64 as u64 as usize));
									x13 = ldj_u32(|j| (t277[j] as *const u8) as *const u8);
									let t278: R<1>;
									if ((x6) == (0u32)) {
										let t279: R<1> = R([vceqq_u32(x13[0], t16[0])]);
										let t280: R<1> = R([vandq_u32(t262[0], t279[0])]);
										let mut t281: R<1> = t279;
										if any(&t280) {
											let t282 = ix_on(t280, t0);
											let t283 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t282, 200);
											let t284: R<1> = R([vcgeq_u32(x12[0], t283[0])]);
											t281 = R([vbslq_u32(t280[0], t284[0], t281[0])]);
										}
										t278 = R([vshrq_n_u32::<31>(t281[0])]);
									} else {
										let t285: R<1> = R([vceqq_u32(x13[0], t128[0])]);
										let t286: R<1> = R([vandq_u32(t262[0], t285[0])]);
										let mut t287: R<1> = t285;
										if any(&t286) {
											let t288 = ix_on(t286, t0);
											let t289 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t288, 200);
											let t290: R<1> = R([vceqq_u32(x12[0], t289[0])]);
											t287 = R([vbslq_u32(t286[0], t290[0], t287[0])]);
										}
										t278 = R([vshrq_n_u32::<31>(t287[0])]);
									}
									x14 = R([vtstq_u32(t278[0], t278[0])]);
									x15 = 0u32;
									let mut t291 = t262;
									loop {
										let t292 = ix_on(t291, t0);
										let t293 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t292, 200);
										let t294 = splat(x15);
										let t295: R<1> = R([vcltq_u32(t294[0], t293[0])]);
										let t296: R<1> = R([vandq_u32(t295[0], x14[0])]);
										t291 = R([vandq_u32(t291[0], t296[0])]);
										if !any(&t291) { break; }
										let t297: R<1>;
										let t298 = bits(&t291);
										if t298.count_ones() <= 2 {
											let t299 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
											let mut t300 = [0u32; 16];
											let mut t301 = t298;
											while t301 != 0 {
												let j = t301.trailing_zeros() as usize;
												t301 &= t301 - 1;
												let t302 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t299[16 + j] as u64) << 32 | t299[j] as u64) as usize as *const u8, x15);
												t300[j] = t302;
											}
											t297 = core::mem::transmute::<[u32; 16], R<1>>(t300);
										} else {
											let t303 = splat(x15);
											t297 = i71630803d8011a34(l, lid0, t291, x11, t303);
										}
										let t304: R<1>;
										let t305 = bits(&t291);
										if t305.count_ones() <= 2 {
											let mut t306 = [0u32; 16];
											let mut t307 = t305;
											while t307 != 0 {
												let j = t307.trailing_zeros() as usize;
												t307 &= t307 - 1;
												let t308 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x15);
												t306[j] = t308;
											}
											t304 = core::mem::transmute::<[u32; 16], R<1>>(t306);
										} else {
											let t309: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
											let t310: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
											let t311 = cat_w(lo(t309), lo(t310));
											let t312 = splat64(x0b as usize as u64) + t311;
											let t313 = cat_w(lo(t312), hi(t312));
											let t314 = splat(x15);
											t304 = i046cb95311d890c8(l, lid0, t291, t313, t314);
										}
										let t315: R<1> = R([vceqq_u32(t297[0], t304[0])]);
										x14 = R([vbslq_u32(t291[0], t315[0], x14[0])]);
										let t316: R<1> = R([vandq_u32(t291[0], live[0])]);
										let t317 = x15;
										x15 = x15.wrapping_add(1u32);
									}
									let t318: R<1> = R([vmvnq_u32(x14[0])]);
									let t319: R<1> = R([vandq_u32(t262[0], t318[0])]);
									if any(&t319) {
										t265 = R([vorrq_u32(t265[0], t319[0])]);
									}
									let t320: R<1> = R([vbicq_u32(vandq_u32(t262[0], live[0]), t265[0])]);
									if any(&t320) {
										if ((x6) == (0u32)) {
											let t321 = splat(4u32);
											let t322 = words1(t0);
											stj_u32(t320, t321, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t322[j] as usize * 200));
											let t323: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
											let t324: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
											let t325 = cat_w(lo(t323), lo(t324));
											let t326 = splat64(x0b as usize as u64) + t325;
											let t327 = cat_w(lo(t326), hi(t326));
											i41a301ed77b7a40d(l, lid0, t320, t327, x11);
											live = R([vbicq_u32(live[0], t320[0])]);
										}
										let t328: R<1> = R([vbicq_u32(vandq_u32(t320[0], live[0]), t265[0])]);
										if any(&t328) {
											x16 = splat64(2611923443488327891u64);
											x17 = 0u32;
											let mut t329 = t328;
											loop {
												let t330 = ix_on(t329, t0);
												let t331 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t330, 200);
												let t332 = splat(x17);
												let t333: R<1> = R([vcltq_u32(t332[0], t331[0])]);
												t329 = R([vandq_u32(t329[0], t333[0])]);
												if !any(&t329) { break; }
												let t334 = ix_on(t329, t6);
												let t335 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t334, 80);
												let t336: R<2>;
												let t337 = bits(&t329);
												if t337.count_ones() <= 2 {
													let mut t338 = [0u32; 32];
													let mut t339 = t337;
													while t339 != 0 {
														let j = t339.trailing_zeros() as usize;
														t339 &= t339 - 1;
														let t340 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x17);
														let t341: u64 = t340 as u64;
														t338[j] = t341 as u32;
														t338[16 + j] = (t341 >> 32) as u32;
													}
													t336 = core::mem::transmute::<[u32; 32], R<2>>(t338);
												} else {
													let t342: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
													let t343: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
													let t344 = cat_w(lo(t342), lo(t343));
													let t345 = splat64(x0b as usize as u64) + t344;
													let t346 = cat_w(lo(t345), hi(t345));
													t336 = ib7ea59d01a9d09cb(l, lid0, t329, t346, x17);
												}
												let t347: R<2>;
												let t348 = bits(&t329);
												if t348.count_ones() <= 2 {
													let t349 = core::mem::transmute::<R<2>, [u32; 32]>(t335);
													let t350 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
													let t351 = core::mem::transmute::<R<2>, [u32; 32]>(t336);
													let mut t352 = [0u32; 32];
													let mut t353 = t348;
													while t353 != 0 {
														let j = t353.trailing_zeros() as usize;
														t353 &= t353 - 1;
														let t354 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), ((t349[16 + j] as u64) << 32 | t349[j] as u64) as usize as *const u8, 0u32, (t350[16 + j] as u64) << 32 | t350[j] as u64, (t351[16 + j] as u64) << 32 | t351[j] as u64);
														let t355: u64 = t354;
														t352[j] = t355 as u32;
														t352[16 + j] = (t355 >> 32) as u32;
													}
													t347 = core::mem::transmute::<[u32; 32], R<2>>(t352);
												} else {
													t347 = i9746db4fcee249a6(l, lid0, t329, t335, 0u32, x16, t336);
												}
												x16 = R(core::array::from_fn(|r| vbslq_u32(t329[0], t347[r], x16[r])));
												let t356: R<1> = R([vandq_u32(t329[0], live[0])]);
												let t357 = x17;
												x17 = x17.wrapping_add(1u32);
											}
											let t358 = ix_on(t328, t6);
											let t359 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t358, 80);
											let t360: R<2>;
											let t361 = bits(&t328);
											if t361.count_ones() <= 2 {
												let t362 = core::mem::transmute::<R<2>, [u32; 32]>(t359);
												let t363 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
												let mut t364 = [0u32; 32];
												let mut t365 = t361;
												while t365 != 0 {
													let j = t365.trailing_zeros() as usize;
													t365 &= t365 - 1;
													let t366 = i3d892b08e7df27b8(l, lid0, splat(u32::MAX), ((t362[16 + j] as u64) << 32 | t362[j] as u64) as usize as *const u8, 0u32, x9, (t363[16 + j] as u64) << 32 | t363[j] as u64);
													let t367: u64 = t366;
													t364[j] = t367 as u32;
													t364[16 + j] = (t367 >> 32) as u32;
												}
												t360 = core::mem::transmute::<[u32; 32], R<2>>(t364);
											} else {
												t360 = ic27d7adb93d375ca(l, lid0, t328, t359, 0u32, x9, x16);
											}
											x18 = t360;
											let t368 = splat(1u32);
											let t369 = words1(t0);
											stj_u32(t328, t368, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t369[j] as usize * 200));
											let t370 = splat(x9);
											let t371 = words1(t0);
											stj_u32(t328, t370, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t371[j] as usize * 200));
											let t372 = shr64(x18, 32u64 as u32);
											let t373: R<1> = R([t372[0]]);
											let t374 = words1(t0);
											stj_u32(t328, t373, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t374[j] as usize * 200));
											let t375 = ix_on(t328, t0);
											let t376 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t375, 200);
											let t377: R<1> = R([x18[0]]);
											let t378: R<1> = R([vaddq_u32(t376[0], t377[0])]);
											let t379 = words1(t0);
											stj_u32(t328, t378, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t379[j] as usize * 200));
											live = R([vbicq_u32(live[0], t328[0])]);
										}
									}
									let t380: R<1> = R([vandq_u32(t262[0], live[0])]);
									let t381 = x9;
									x9 = x9.wrapping_add(1u32);
									t262 = R([vandq_u32(t262[0], live[0])]);
								}
							}
							let t382: R<1> = R([vandq_u32(t178[0], live[0])]);
							let t383 = x6;
							x6 = x6.wrapping_add(1u32);
							t178 = R([vandq_u32(t178[0], live[0])]);
						}
						if any(&live) {
							let t384: R<1> = R([vceqq_u32(x5[0], t128[0])]);
							let t385: R<1> = R([vandq_u32(live[0], t384[0])]);
							{
								live = R([vbicq_u32(live[0], t385[0])]);
							}
							if any(&live) {
								let t386 = ix_on(live, t6);
								x19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t386, 80);
								let t387 = ix_on(live, t6);
								x20 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t387, 80);
								let mut t388 = live;
								loop {
									let t389: R<1> = R([vcltq_u32(x19[0], x20[0])]);
									t388 = R([vandq_u32(t388[0], t389[0])]);
									if !any(&t388) { break; }
									let t390: R<1> = R([vaddq_u32(x19[0], x20[0])]);
									x21 = R([vshlq_u32(t390[0], vdupq_n_s32(-1))]);
									let t391: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
									let t392: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
									let t393 = cat_w(lo(t391), lo(t392));
									let t394 = splat64(x0b as usize as u64) + t393;
									let t395 = cat_w(lo(t394), hi(t394));
									let t396 = i9a376e827a92c760(l, lid0, t388, t395, t3.as_ptr() as *const u8, 0u32, x21, x5);
									let t397 = splat(0i32 as u32);
									let t398: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t396[0]), vreinterpretq_s32_u32(t397[0]))]);
									let t399: R<1> = R([vandq_u32(t388[0], t398[0])]);
									{
										let t400 = splat(1u32);
										let t401: R<1> = R([vaddq_u32(x21[0], t400[0])]);
										x19 = R([vbslq_u32(t399[0], t401[0], x19[0])]);
									}
									let t402: R<1> = R([vbicq_u32(t388[0], t398[0])]);
									{
										x20 = R([vbslq_u32(t402[0], x21[0], x20[0])]);
									}
								}
								let t403 = words1(t0);
								stj_u32(live, t128, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t403[j] as usize * 200));
								let t404 = words1(t0);
								stj_u32(live, x5, |j| (x0b.wrapping_add(168u64 as usize) as *mut u8).add(t404[j] as usize * 200));
								let t405 = words1(t0);
								stj_u32(live, x19, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t405[j] as usize * 200));
							}
						}
					}
				}
			}
		}
	}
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

/// `sk_count`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8943c0a4bdd6006(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<2>, x4: &mut R<2>) -> R<1> {
	let mut x5 = [[0u8; 24]; 16];
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x11: u64 = 0;
	let mut x16: u64 = 0;
	let mut x18: u64 = 0;
	let mut x6 = Z1;
	let [mut x9, mut x10, mut x12, mut x13, mut x14, mut x15, mut x17, mut x19, mut x20] = [Z2; 9];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1 = words1(t0);
	stj_u64(live, x0, |j| ((x5.as_mut_ptr() as *const u8) as *mut u8).add(t1[j] as usize * 24));
	let t2 = words1(t0);
	stj_u32(live, x1, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t2[j] as usize * 24));
	let t3 = words1(t0);
	stj_u32(live, x2, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize) as *mut u8).add(t3[j] as usize * 24));
	let t4 = splat(if 1i32 != 0 { 1 } else { 0 });
	let t5 = words1(t0);
	stj_u8(live, t4, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t5[j] as usize * 24));
	let t6 = ic6e841ff9eba1675(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
	let t7 = splat(1u32);
	let t8: R<1> = R([vcneq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	{
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t9[0], t10[0], res[0])]);
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		x6 = ic6e841ff9eba1675(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
		let t11: R<2>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 32];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t16 = i5ad7abb50c6bcaf2(l, lid0, t15);
				let t17: u64 = t16;
				t13[j] = t17 as u32;
				t13[16 + j] = (t17 >> 32) as u32;
			}
			t11 = core::mem::transmute::<[u32; 32], R<2>>(t13);
		} else {
			t11 = i1420ba1b9add0390(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = 0u32;
		loop {
			if !(x7 < 256u32) { break; }
			let t18 = ic6e841ff9eba1675(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
			let t19 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		x8 = 0u32;
		loop {
			if !(x8 < 256u32) { break; }
			let t20: R<2>;
			let t21 = bits(&live);
			if t21.count_ones() <= 2 {
				let mut t22 = [0u32; 32];
				let mut t23 = t21;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
					let t25 = i5ad7abb50c6bcaf2(l, lid0, t24);
					let t26: u64 = t25;
					t22[j] = t26 as u32;
					t22[16 + j] = (t26 >> 32) as u32;
				}
				t20 = core::mem::transmute::<[u32; 32], R<2>>(t22);
			} else {
				t20 = i1420ba1b9add0390(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
			}
			let t27 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t28: R<2>;
		let t29 = bits(&live);
		if t29.count_ones() <= 2 {
			let mut t30 = [0u32; 32];
			let mut t31 = t29;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t33 = i5ad7abb50c6bcaf2(l, lid0, t32);
				let t34: u64 = t33;
				t30[j] = t34 as u32;
				t30[16 + j] = (t34 >> 32) as u32;
			}
			t28 = core::mem::transmute::<[u32; 32], R<2>>(t30);
		} else {
			t28 = i1420ba1b9add0390(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
		}
		x9 = t28;
		let t35 = splat64(0u64);
		x10 = t35;
		let t36 = ix_on(live, t0);
		let t37 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t36, 24);
		let t38: R<1> = R([vceqzq_u32(t37[0])]);
		let t39: R<1> = R([vandq_u32(live[0], t38[0])]);
		{
			let t40 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t39[0], t40[0], res[0])]);
			live = R([vbicq_u32(live[0], t39[0])]);
		}
		if any(&live) {
			let t41 = Z1;
			let t42: R<1> = R([vceqq_u32(x6[0], t41[0])]);
			let t43: R<1> = R([vandq_u32(live[0], t42[0])]);
			if any(&t43) {
				x11 = 0u64;
				let mut t44 = t43;
				loop {
					let t45 = lt64(splat64(x11), x9);
					let t46: R<1> = R([vandq_u32(t44[0], t45[0])]);
					let mut t47: R<1> = t45;
					if any(&t46) {
						let t48 = ix_on(t46, t0);
						let t49 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t48, 24);
						let t50: R<1> = R([vtstq_u32(t49[0], t49[0])]);
						t47 = R([vbslq_u32(t46[0], t50[0], t47[0])]);
					}
					t44 = R([vandq_u32(t44[0], t47[0])]);
					if !any(&t44) { break; }
					let t51: R<2>;
					let t52 = bits(&t44);
					if t52.count_ones() <= 2 {
						let mut t53 = [0u32; 32];
						let mut t54 = t52;
						while t54 != 0 {
							let j = t54.trailing_zeros() as usize;
							t54 &= t54 - 1;
							let t55: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
							let t56 = i5ad7abb50c6bcaf2(l, lid0, t55);
							let t57: u64 = t56;
							t53[j] = t57 as u32;
							t53[16 + j] = (t57 >> 32) as u32;
						}
						t51 = core::mem::transmute::<[u32; 32], R<2>>(t53);
					} else {
						t51 = i1420ba1b9add0390(l, lid0, t44, x5.as_mut_ptr() as *const u8, 0u32);
					}
					let t58: R<2>;
					let t59 = bits(&t44);
					if t59.count_ones() <= 2 {
						let t60 = core::mem::transmute::<R<2>, [u32; 32]>(t51);
						let mut t61 = [0u32; 32];
						let mut t62 = t59;
						while t62 != 0 {
							let j = t62.trailing_zeros() as usize;
							t62 &= t62 - 1;
							let t63 = icb1710e31fa870c1(l, lid0, splat(u32::MAX), (t60[16 + j] as u64) << 32 | t60[j] as u64);
							let t64: u64 = t63 as u64;
							t61[j] = t64 as u32;
							t61[16 + j] = (t64 >> 32) as u32;
						}
						t58 = core::mem::transmute::<[u32; 32], R<2>>(t61);
					} else {
						t58 = icf9216f333892545(l, lid0, t44, t51);
					}
					x12 = t58;
					let t65: R<2>;
					let t66 = bits(&t44);
					if t66.count_ones() <= 2 {
						let mut t67 = [0u32; 32];
						let mut t68 = t66;
						while t68 != 0 {
							let j = t68.trailing_zeros() as usize;
							t68 &= t68 - 1;
							let t69: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
							let t70 = i5ad7abb50c6bcaf2(l, lid0, t69);
							let t71: u64 = t70;
							t67[j] = t71 as u32;
							t67[16 + j] = (t71 >> 32) as u32;
						}
						t65 = core::mem::transmute::<[u32; 32], R<2>>(t67);
					} else {
						t65 = i1420ba1b9add0390(l, lid0, t44, x5.as_mut_ptr() as *const u8, 0u32);
					}
					x13 = t65;
					let t72 = eq64(x12, x3);
					let t73: R<1> = R([vandq_u32(t44[0], t72[0])]);
					{
						x10 = R(core::array::from_fn(|r| vbslq_u32(t73[0], x13[r], x10[r])));
					}
					let t74: R<1> = R([vandq_u32(t44[0], live[0])]);
					let t75 = x11;
					x11 = x11.wrapping_add(1u64);
				}
			}
			let t76: R<1> = R([vbicq_u32(live[0], t42[0])]);
			if any(&t76) {
				let t77: R<1> = R([vceqq_u32(x6[0], t7[0])]);
				let t78: R<1> = R([vandq_u32(t76[0], t77[0])]);
				if any(&t78) {
					let t79: R<2>;
					let t80 = bits(&t78);
					if t80.count_ones() <= 2 {
						let mut t81 = [0u32; 32];
						let mut t82 = t80;
						while t82 != 0 {
							let j = t82.trailing_zeros() as usize;
							t82 &= t82 - 1;
							let t83: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
							let t84 = i5ad7abb50c6bcaf2(l, lid0, t83);
							let t85: u64 = t84;
							t81[j] = t85 as u32;
							t81[16 + j] = (t85 >> 32) as u32;
						}
						t79 = core::mem::transmute::<[u32; 32], R<2>>(t81);
					} else {
						t79 = i1420ba1b9add0390(l, lid0, t78, x5.as_mut_ptr() as *const u8, 0u32);
					}
					let t86: R<2>;
					let t87 = bits(&t78);
					if t87.count_ones() <= 2 {
						let t88 = core::mem::transmute::<R<2>, [u32; 32]>(t79);
						let mut t89 = [0u32; 32];
						let mut t90 = t87;
						while t90 != 0 {
							let j = t90.trailing_zeros() as usize;
							t90 &= t90 - 1;
							let t91 = icb1710e31fa870c1(l, lid0, splat(u32::MAX), (t88[16 + j] as u64) << 32 | t88[j] as u64);
							let t92: u64 = t91 as u64;
							t89[j] = t92 as u32;
							t89[16 + j] = (t92 >> 32) as u32;
						}
						t86 = core::mem::transmute::<[u32; 32], R<2>>(t89);
					} else {
						t86 = icf9216f333892545(l, lid0, t78, t79);
					}
					x14 = t86;
					x15 = t35;
					x16 = 0u64;
					let mut t93 = t78;
					loop {
						let t94 = lt64(splat64(x16), x9);
						let t95: R<1> = R([vandq_u32(t93[0], t94[0])]);
						let mut t96: R<1> = t94;
						if any(&t95) {
							let t97 = ix_on(t95, t0);
							let t98 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t97, 24);
							let t99: R<1> = R([vtstq_u32(t98[0], t98[0])]);
							t96 = R([vbslq_u32(t95[0], t99[0], t96[0])]);
						}
						t93 = R([vandq_u32(t93[0], t96[0])]);
						if !any(&t93) { break; }
						let t100: R<2>;
						let t101 = bits(&t93);
						if t101.count_ones() <= 2 {
							let mut t102 = [0u32; 32];
							let mut t103 = t101;
							while t103 != 0 {
								let j = t103.trailing_zeros() as usize;
								t103 &= t103 - 1;
								let t104: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
								let t105 = i5ad7abb50c6bcaf2(l, lid0, t104);
								let t106: u64 = t105;
								t102[j] = t106 as u32;
								t102[16 + j] = (t106 >> 32) as u32;
							}
							t100 = core::mem::transmute::<[u32; 32], R<2>>(t102);
						} else {
							t100 = i1420ba1b9add0390(l, lid0, t93, x5.as_mut_ptr() as *const u8, 0u32);
						}
						x15 = x15 + t100;
						let t107: R<2>;
						let t108 = bits(&t93);
						if t108.count_ones() <= 2 {
							let mut t109 = [0u32; 32];
							let mut t110 = t108;
							while t110 != 0 {
								let j = t110.trailing_zeros() as usize;
								t110 &= t110 - 1;
								let t111: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
								let t112 = i5ad7abb50c6bcaf2(l, lid0, t111);
								let t113: u64 = t112;
								t109[j] = t113 as u32;
								t109[16 + j] = (t113 >> 32) as u32;
							}
							t107 = core::mem::transmute::<[u32; 32], R<2>>(t109);
						} else {
							t107 = i1420ba1b9add0390(l, lid0, t93, x5.as_mut_ptr() as *const u8, 0u32);
						}
						x17 = t107;
						let t114 = x14 + x15;
						let t115 = eq64(t114, x3);
						let t116: R<1> = R([vandq_u32(t93[0], t115[0])]);
						{
							x10 = R(core::array::from_fn(|r| vbslq_u32(t116[0], x17[r], x10[r])));
						}
						let t117: R<1> = R([vandq_u32(t93[0], live[0])]);
						let t118 = x16;
						x16 = x16.wrapping_add(1u64);
					}
				}
				let t119: R<1> = R([vbicq_u32(t76[0], t77[0])]);
				if any(&t119) {
					let t120 = splat(2u32);
					let t121: R<1> = R([vceqq_u32(x6[0], t120[0])]);
					let t122: R<1> = R([vandq_u32(t119[0], t121[0])]);
					if any(&t122) {
						x18 = 0u64;
						let mut t123 = t122;
						loop {
							let t124 = lt64(splat64(x18), x9);
							let t125: R<1> = R([vandq_u32(t123[0], t124[0])]);
							let mut t126: R<1> = t124;
							if any(&t125) {
								let t127 = ix_on(t125, t0);
								let t128 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t127, 24);
								let t129: R<1> = R([vtstq_u32(t128[0], t128[0])]);
								t126 = R([vbslq_u32(t125[0], t129[0], t126[0])]);
							}
							t123 = R([vandq_u32(t123[0], t126[0])]);
							if !any(&t123) { break; }
							let t130: R<2>;
							let t131 = bits(&t123);
							if t131.count_ones() <= 2 {
								let mut t132 = [0u32; 32];
								let mut t133 = t131;
								while t133 != 0 {
									let j = t133.trailing_zeros() as usize;
									t133 &= t133 - 1;
									let t134: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t135 = i5ad7abb50c6bcaf2(l, lid0, t134);
									let t136: u64 = t135;
									t132[j] = t136 as u32;
									t132[16 + j] = (t136 >> 32) as u32;
								}
								t130 = core::mem::transmute::<[u32; 32], R<2>>(t132);
							} else {
								t130 = i1420ba1b9add0390(l, lid0, t123, x5.as_mut_ptr() as *const u8, 0u32);
							}
							x19 = t130;
							let t137: R<2>;
							let t138 = bits(&t123);
							if t138.count_ones() <= 2 {
								let mut t139 = [0u32; 32];
								let mut t140 = t138;
								while t140 != 0 {
									let j = t140.trailing_zeros() as usize;
									t140 &= t140 - 1;
									let t141: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t142 = i5ad7abb50c6bcaf2(l, lid0, t141);
									let t143: u64 = t142;
									t139[j] = t143 as u32;
									t139[16 + j] = (t143 >> 32) as u32;
								}
								t137 = core::mem::transmute::<[u32; 32], R<2>>(t139);
							} else {
								t137 = i1420ba1b9add0390(l, lid0, t123, x5.as_mut_ptr() as *const u8, 0u32);
							}
							x20 = t137;
							let t144 = eq64(x19, x3);
							let t145: R<1> = R([vandq_u32(t123[0], t144[0])]);
							{
								x10 = R(core::array::from_fn(|r| vbslq_u32(t145[0], x20[r], x10[r])));
							}
							let t146: R<1> = R([vandq_u32(t123[0], live[0])]);
							let t147 = x18;
							x18 = x18.wrapping_add(1u64);
						}
					}
					let t148: R<1> = R([vbicq_u32(t119[0], t121[0])]);
					{
						let t149 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t148[0], t149[0], res[0])]);
						live = R([vbicq_u32(live[0], t148[0])]);
					}
				}
			}
			if any(&live) {
				let t150 = ix_on(live, t0);
				let t151 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t150, 24);
				let t152: R<1> = R([vceqzq_u32(t151[0])]);
				let t153: R<1> = R([vandq_u32(live[0], t152[0])]);
				{
					let t154 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t153[0], t154[0], res[0])]);
					live = R([vbicq_u32(live[0], t153[0])]);
				}
				if any(&live) {
					(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], x10[r], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0].0[r])));
					let t155 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(live[0], t155[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `own_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib89a334e5d813927(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: *const u8, x4: R<1>) -> R<1> {
	let mut x7: u32 = 0;
	let mut x6 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i0f3ec00602b02d89(l, lid0, live, x3, x4);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x5 = i6413513516dfe483(l, lid0, live, x3, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5: R<1> = R([vcneq_u32(x6[0], x2[0])]);
			t4 = R([vandq_u32(t4[0], t5[0])]);
			if !any(&t4) { break; }
			let t6 = ibd24a4e49c91b470(l, lid0, t4, x0, x6);
			let t7 = ie34710de0f76126b(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3, x5, x4);
			let t8: R<1> = R([vandq_u32(t4[0], t7[0])]);
			{
				let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t8[0], t9[0], res[0])]);
				live = R([vbicq_u32(live[0], t8[0])]);
			}
			let t10: R<1> = R([vandq_u32(t4[0], live[0])]);
			if any(&t10) {
				let t11 = iota(0u32);
				let t12 = ix_on(t10, t11);
				x6 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t12, 80);
			}
			let t13: R<1> = R([vandq_u32(t4[0], live[0])]);
			t4 = R([vandq_u32(t4[0], live[0])]);
		}
		if any(&live) {
			let t14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `rr_field`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8a2ebe8e18f327a(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 34], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i17ed4411d434992b(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(!2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	res = R([vshlq_u32(t2[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	return res;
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

/// `wv_room_entry`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9cac7c2e3f5523a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: &mut R<1>, x5: &mut R<1>) -> bool {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = ida1ddee9d697f8f3(l, lid0, live, x1, x2, 3u32);
	x6 = (x1.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned();
	let mut t1: bool = x6.wrapping_shr(28u32 as u32) != 9u32;
	if !t1 {
		t1 = (x6 & 268435455u32) == 0u32;
	}
	if t1 {
		res = 0i32 != 0;
		return res;
	}
	let t2 = ida1ddee9d697f8f3(l, lid0, live, x1, x2, 0u32);
	x7 = iefafc038501827ae(l, lid0, live, x0, (x1.wrapping_add((t2 as u64) as usize) as *const u32).read_unaligned(), x3);
	let t3 = ic848a1b9e59e9e96(l, lid0, live, x0, x7);
	let mut t4: bool = t3 != 9u32;
	if !t4 {
		let t5 = ic5dbd219deeb38f0(l, lid0, live, x0, x7);
		t4 = t5 == 4294967295u32;
	}
	if t4 {
		res = 0i32 != 0;
		return res;
	}
	let t6 = ic5dbd219deeb38f0(l, lid0, live, x0, x7);
	let t7 = splat(t6);
	(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t7[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
	let t8 = splat(4u32);
	let t9: R<1> = R([vaddq_u32(t8[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
	let t10 = splat64(x1 as usize as u64);
	let t11 = splat(x2);
	let t12 = i5eb6b67aede8ef98(l, lid0, live, t10, t11, t9);
	let t13 = ix_on(live, t12);
	let t14 = ld_u32(x1 as *const u8, t13, 1);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t14[0], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0].0[0])]);
	res = 1i32 != 0;
	return res;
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

/// `k0_doc`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9ef2fe30722fb3a(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>) -> [[u8; 176]; 16] {
	let mut live = k;
	let mut res: [[u8; 176]; 16] = [[0u8; 176]; 16];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x3[0])]);
	let t2 = splat(1u32);
	let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmulq_u32(t0[0], t3[0])]);
	let t5 = splat(352u32);
	let t6: R<1> = R([vaddq_u32(t5[0], t4[0])]);
	let t7 = ix_on(live, t6);
	let t8 = ld_u64(x1 as *const u8, t7, 1);
	let t9: R<1> = R([t8[0]]);
	let t10 = splat64(arg0 as usize as u64);
	let t11 = i9323889c22cc6d2a(l, lid0, live, t10, t9);
	let t12: R<1> = R([vmulq_u32(t0[0], x3[0])]);
	let t13 = splat(4u32);
	let t14: R<1> = R([vaddq_u32(t12[0], t13[0])]);
	let t15: R<1> = R([vmulq_u32(t0[0], t14[0])]);
	let t16: R<1> = R([vaddq_u32(t5[0], t15[0])]);
	let t17 = ix_on(live, t16);
	let t18 = ld_u64(x1 as *const u8, t17, 1);
	let t19: R<1> = R([vmulq_u32(t0[0], x3[0])]);
	let t20 = splat(2u32);
	let t21: R<1> = R([vaddq_u32(t19[0], t20[0])]);
	let t22: R<1> = R([vmulq_u32(t0[0], t21[0])]);
	let t23: R<1> = R([vaddq_u32(t5[0], t22[0])]);
	let t24 = ix_on(live, t23);
	let t25 = ld_u64(x1 as *const u8, t24, 1);
	let t26: R<1> = R([t25[0]]);
	let t27 = splat64(arg0 as usize as u64);
	let t28 = i9323889c22cc6d2a(l, lid0, live, t27, t26);
	let t29: R<1> = R([vmulq_u32(t0[0], x3[0])]);
	let t30 = splat(6u32);
	let t31: R<1> = R([vaddq_u32(t29[0], t30[0])]);
	let t32: R<1> = R([vmulq_u32(t0[0], t31[0])]);
	let t33: R<1> = R([vaddq_u32(t5[0], t32[0])]);
	let t34 = ix_on(live, t33);
	let t35 = ld_u64(x1 as *const u8, t34, 1);
	let t36: R<1> = R([vmulq_u32(t0[0], x3[0])]);
	let t37 = splat(7u32);
	let t38: R<1> = R([vaddq_u32(t36[0], t37[0])]);
	let t39: R<1> = R([vmulq_u32(t0[0], t38[0])]);
	let t40: R<1> = R([vaddq_u32(t5[0], t39[0])]);
	let t41 = ix_on(live, t40);
	let t42 = ld_u64(x1 as *const u8, t41, 1);
	let t43: R<1> = R([vmulq_u32(t0[0], x3[0])]);
	let t44 = splat(3u32);
	let t45: R<1> = R([vaddq_u32(t43[0], t44[0])]);
	let t46: R<1> = R([vmulq_u32(t0[0], t45[0])]);
	let t47: R<1> = R([vaddq_u32(t5[0], t46[0])]);
	let t48 = ix_on(live, t47);
	let t49 = ld_u64(x1 as *const u8, t48, 1);
	let t50: R<1> = R([t49[0]]);
	let t51 = splat64(arg0 as usize as u64);
	let t52 = i9323889c22cc6d2a(l, lid0, live, t51, t50);
	let t53 = ib8ac940540907e19(l, lid0, live, t11, t18, t28, t35, t42, t52, x2);
	for j in 0..16 { { res[j] = (((t53.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176)) as *const [u8; 176]).read_unaligned(); } }
	return res;
}

/// `fx_runs`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9ff796d2a6b1dca(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t3, 120);
	let t5: R<1> = R([vaddq_u32(t4[0], x2[0])]);
	let t6: R<1> = R([vshlq_n_u32::<2>(t5[0])]);
	let t7: R<1> = R([vshrq_n_u32::<30>(t5[0])]);
	let t8 = cat_w(t6, t7);
	let t9 = t2 + t8;
	let t10 = lda_u32(t9, live);
	res = i9323889c22cc6d2a(l, lid0, live, x0, t10);
	return res;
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

/// `wv_px_code`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba86900cb11503f5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> R<1> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x7, mut x8] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	let t0 = i15fcd1a59d87bbe6(l, lid0, live, x0, x3);
	x5 = iefafc038501827ae(l, lid0, live, x0, t0, x4);
	x6 = ic848a1b9e59e9e96(l, lid0, live, x0, x5);
	let t1 = i094ffa6fb960e195(l, lid0, live, x6);
	let mut t2: bool = t1;
	if !t2 {
		let t3 = i2eefbc2c77567abc(l, lid0, live, x0, x5);
		t2 = t3 != 255u32;
	}
	let mut t4: bool = t2;
	if !t4 {
		t4 = x6 == 7u32;
	}
	let mut t5: bool = t4;
	if !t5 {
		t5 = x6 == 5u32;
	}
	let mut t6: bool = t5;
	if !t6 {
		let t7 = if7097213ed0d2a53(l, lid0, live, x0, x5);
		t6 = t7 == 2u32;
	}
	if t6 {
		res = Z1;
		return res;
	}
	let t8 = i45f0b33370fd0a0b(l, lid0, live, x0, x5);
	x7 = ia84cdeba6a5c086c(l, lid0, live, x1, t8);
	let t9 = splat(4294967295u32);
	let t10: R<1> = R([vceqq_u32(x7[0], t9[0])]);
	let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
	{
		let t12 = Z1;
		res = R([vbslq_u32(t11[0], t12[0], res[0])]);
		live = R([vbicq_u32(live[0], t11[0])]);
	}
	if any(&live) {
		let t13: R<1>;
		let t14 = bits(&live);
		if t14.count_ones() <= 2 {
			let t15 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
			let mut t16 = [0u32; 16];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t15[j], 4u32);
				t16[j] = t18;
			}
			t13 = core::mem::transmute::<[u32; 16], R<1>>(t16);
		} else {
			let t19 = splat64(x1 as usize as u64);
			t13 = i5fc9e3d704c246fd(l, lid0, live, t19, x7, 4u32);
		}
		x8 = t13;
		let t20: R<1> = R([vceqq_u32(x8[0], t9[0])]);
		let t21: R<1> = R([vshlq_u32(x8[0], vdupq_n_s32(-3))]);
		let t22 = splat(x2);
		let t23: R<1> = R([vcneq_u32(t21[0], t22[0])]);
		let t24: R<1> = R([vorrq_u32(t20[0], t23[0])]);
		let t25: R<1> = R([vbicq_u32(live[0], t24[0])]);
		let mut t26: R<1> = t24;
		if any(&t25) {
			let t27: R<1>;
			let t28 = bits(&t25);
			if t28.count_ones() <= 2 {
				let t29 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
				let mut t30 = [0u32; 16];
				let mut t31 = t28;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), x1, t29[j]);
					t30[j] = if t32 { u32::MAX } else { 0 };
				}
				t27 = core::mem::transmute::<[u32; 16], R<1>>(t30);
			} else {
				let t33 = splat64(x1 as usize as u64);
				t27 = i34384edc517d1117(l, lid0, t25, t33, x8);
			}
			let t34: R<1> = R([vmvnq_u32(t27[0])]);
			t26 = R([vbslq_u32(t25[0], t34[0], t26[0])]);
		}
		let t35: R<1> = R([vandq_u32(live[0], t26[0])]);
		{
			let t36 = Z1;
			res = R([vbslq_u32(t35[0], t36[0], res[0])]);
			live = R([vbicq_u32(live[0], t35[0])]);
		}
		if any(&live) {
			let t37: R<1> = R([vandq_u32(x8[0], vdupq_n_u32(7u32))]);
			let t38: R<1>;
			let t39 = bits(&live);
			if t39.count_ones() <= 2 {
				let mut t40 = [0u32; 16];
				let mut t41 = t39;
				while t41 != 0 {
					let j = t41.trailing_zeros() as usize;
					t41 &= t41 - 1;
					let t42 = i019732591ee018c1(l, lid0, splat(u32::MAX), x0, x5);
					t40[j] = vgetq_lane_u32::<0>(t42[0]);
				}
				t38 = core::mem::transmute::<[u32; 16], R<1>>(t40);
			} else {
				t38 = i019732591ee018c1(l, lid0, live, x0, x5);
			}
			let t43: R<1> = R([vshlq_u32(t38[0], vdupq_n_s32((8u32 & 31) as i32))]);
			let t44: R<1> = R([vorrq_u32(t37[0], t43[0])]);
			let t45 = splat(1u32);
			let t46: R<1> = R([vaddq_u32(t44[0], t45[0])]);
			res = R([vbslq_u32(live[0], t46[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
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

/// `atom_is`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibacc57314ae169f9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: *const u8) -> R<1> {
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
		let t14 = i0d6f1f4e62b3818c(l, lid0, t13, x2, &mut x6, &mut x7);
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
			let t23: R<1> = R([vbicq_u32(t19[0], t22[0])]);
			let mut t24: R<1> = t22;
			if any(&t23) {
				let t25 = splat(x3);
				let t26: R<1> = R([vaddq_u32(t25[0], x4[0])]);
				let t27 = ix_on(t23, t26);
				let t28 = ld_u8(a1 as *const u8, t27, 1);
				let t29: R<1> = R([vshlq_u32(x7[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))]);
				let t30 = splat(255u32);
				let t31: R<1> = R([vandq_u32(t29[0], t30[0])]);
				let t32: R<1> = R([vcneq_u32(t28[0], t31[0])]);
				t24 = R([vbslq_u32(t23[0], t32[0], t24[0])]);
			}
			let t33: R<1> = R([vandq_u32(t24[0], t19[0])]);
			if any(&t33) {
				let t34 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t19[0], t34[0], res[0])]);
				live = R([vbicq_u32(live[0], t19[0])]);
			}
			let t35: R<1> = R([vandq_u32(t19[0], live[0])]);
			let t36 = x9;
			x9 = x9.wrapping_add(1u32);
			let t37 = x4;
			x4 = R([vsubq_u32(x4[0], t35[0])]);
			t19 = R([vandq_u32(t19[0], live[0])]);
		}
		t13 = R([vandq_u32(t13[0], live[0])]);
	}
	if any(&live) {
		let t38: R<1> = R([vceqq_u32(x8[0], t0[0])]);
		let t39: R<1> = R([vceqq_u32(x4[0], x5[0])]);
		let t40: R<1> = R([vandq_u32(t38[0], t39[0])]);
		res = R([vbslq_u32(live[0], t40[0], res[0])]);
		return res;
	}
	res
}

/// `k0_pass_scan_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibad3a0e16319cf32(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x24: [R<2>; 34] = [Z2; 34];
	let mut x28 = [[0u8; 152]; 16];
	let mut x29: [R<1>; 9] = [Z1; 9];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x37: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let [mut x25, mut x26, mut x27, mut x34, mut x36, mut x38, mut x35_0, mut x35_4] = [Z1; 8];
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
	x15 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = i57debe07090db760(l, lid0, splat(u32::MAX), arg0, arg2);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = iedeb8262966b3b5c(l, lid0, splat(u32::MAX), x16);
	x19 = iec67ed22902865fc(l, lid0, splat(u32::MAX), x15, x18);
	x20 = 4294967295u32;
	x21 = 0u32;
	loop {
		if !(x21 < x19) { break; }
		x22 = x9.wrapping_add(x21);
		let t15 = iota(x22);
		let t16 = splat(x19);
		let t17: R<1> = R([vcltq_u32(t15[0], t16[0])]);
		let mut t18: R<1> = t17;
		if any(&t17) {
			let t19: R<1>;
			let t20 = bits(&t17);
			if t20.count_ones() <= 2 {
				let mut t21 = [0u32; 16];
				let mut t22 = t20;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = i25b9200fcee4489d(l, lid0, splat(u32::MAX), x18);
					t21[j] = t23;
				}
				t19 = core::mem::transmute::<[u32; 16], R<1>>(t21);
			} else {
				let t24 = i25b9200fcee4489d(l, lid0, t17, x18);
				t19 = splat(t24);
			}
			let t25: R<1> = R([vmlaq_u32(vdupq_n_u32(x22.wrapping_mul(9u32).wrapping_add(0u32).wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(9u32.wrapping_mul(4u32)))]);
			let t26: R<1> = R([vaddq_u32(t19[0], t25[0])]);
			let t27 = ix_on(t17, t26);
			let t28 = ld_u32(x15 as *const u8, t27, 1);
			let t29 = splat(4294967295u32);
			let t30: R<1> = R([vceqq_u32(t28[0], t29[0])]);
			t18 = R([vbslq_u32(t17[0], t30[0], t18[0])]);
		}
		let mut t31 = Z1;
		let t32: R<1> = R([vmvnq_u32(t18[0])]);
		{
			t31 = R([vbslq_u32(t18[0], t15[0], t31[0])]);
		}
		{
			let t33 = splat(4294967295u32);
			t31 = R([vbslq_u32(t32[0], t33[0], t31[0])]);
		}
		x23 = i84c8f47fe652d41b(l, lid0, splat(u32::MAX), t31, x9, x10, arg8);
		let t34: u32;
		if ((x23) < (x20)) {
			t34 = x23;
		} else {
			t34 = x20;
		}
		x20 = t34;
		x21 = x21.wrapping_add(x10);
	}
	if ((x20) != (4294967295u32)) {
		if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
			return;
		} else {
			let t35 = iota(x9);
			let t36 = Z1;
			let t37: R<1> = R([vcneq_u32(t35[0], t36[0])]);
			let t38: R<1> = R([vandq_u32(live[0], t37[0])]);
			{
				live = R([vbicq_u32(live[0], t38[0])]);
			}
			if any(&live) {
				x26 = splat(4294967295u32);
				let t39 = splat(x20);
				x27 = ibdc43bb996a0b5c4(l, lid0, live, arg0, arg1, arg2, t39, &mut x24, &mut x25);
				let t40 = core::mem::transmute::<R<1>, [u32; 16]>(live);
				for j in 0..16 { if t40[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 152); } }
				let t41 = core::mem::transmute::<R<1>, [u32; 16]>(live);
				for j in 0..16 { if t41[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 36); } }
				let t42 = iota(0u32);
				let t43 = words1(t42);
				stj_u32(live, t36, |j| ((x28.as_mut_ptr() as *const u8) as *mut u8).add(t43[j] as usize * 152));
				let t44 = core::mem::transmute::<R<1>, [u32; 16]>(live);
				for j in 0..16 { if t44[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8).wrapping_add(36) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 36); } }
				let t45 = words1(t42);
				stj_u32(live, t36, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(36) as *mut u8).add(t45[j] as usize * 152));
				let t46 = core::mem::transmute::<R<1>, [u32; 16]>(live);
				for j in 0..16 { if t46[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8).wrapping_add(72) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 72); } }
				let t47 = splat64(0u64);
				let t48 = words1(t42);
				stj_u64(live, t47, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(72) as *mut u8).add(t48[j] as usize * 152));
				let t49 = splat(if 0i32 != 0 { 1 } else { 0 });
				let t50 = words1(t42);
				stj_u8(live, t49, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(144) as *mut u8).add(t50[j] as usize * 152));
				let t51 = splat(0i32 as u32);
				let t52 = words1(t42);
				stj_u32(live, t51, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(148) as *mut u8).add(t52[j] as usize * 152));
				let t53 = x28.as_mut_ptr() as *const u8;
				let t54 = i16436c9a62ca7a0f(l, lid0, live, &mut x24, t53, 0u32, x27, &mut x26);
				let t55 = bits(&live);
				if t55 != 0 {
				    let j = 31 - t55.leading_zeros() as usize;
				    (x15.wrapping_add(328usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t54)[j]);
				}
				let t56 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
				let t57 = bits(&live);
				if t57 != 0 { let j = 31 - t57.leading_zeros() as usize; (x15.wrapping_add(320usize) as *mut u64).write_unaligned((t56[j] as usize).wrapping_mul(1) as u64); }
				let t58 = bits(&live);
				if t58 != 0 {
				    let j = 31 - t58.leading_zeros() as usize;
				    (x15.wrapping_add(332usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x25)[j]);
				}
				let t59 = core::mem::transmute::<R<2>, [u32; 32]>(x24[22]);
				let t60 = bits(&live);
				if t60 != 0 { let j = 31 - t60.leading_zeros() as usize; (x15.wrapping_add(344usize) as *mut i64).write_unaligned(((t59[16 + j] as u64) << 32 | t59[j] as u64) as i64); }
				(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32);
				return;
			}
		}
	}
	if any(&live) {
		x30 = 0u32;
		loop {
			if !(x30 < 9u32) { break; }
			let t61 = x30 as usize;
			let t62 = Z1;
			x29[t61] = R([vbslq_u32(live[0], t62[0], x29[t61][0])]);
			let t63 = x30;
			x30 = x30.wrapping_add(1u32);
		}
		x31 = 0u32;
		loop {
			if !(x31 < x19) { break; }
			x32 = x9.wrapping_add(x31);
			x33 = 0u32;
			loop {
				if !(x33 < 9u32) { break; }
				let t64 = iota(x32);
				let t65 = splat(x19);
				let t66: R<1> = R([vcltq_u32(t64[0], t65[0])]);
				let mut t67 = Z1;
				let t68: R<1> = R([vandq_u32(live[0], t66[0])]);
				let t69: R<1> = R([vbicq_u32(live[0], t66[0])]);
				if any(&t68) {
					let t70: R<1>;
					let t71 = bits(&t68);
					if t71.count_ones() <= 2 {
						let mut t72 = [0u32; 16];
						let mut t73 = t71;
						while t73 != 0 {
							let j = t73.trailing_zeros() as usize;
							t73 &= t73 - 1;
							let t74 = i25b9200fcee4489d(l, lid0, splat(u32::MAX), x18);
							t72[j] = t74;
						}
						t70 = core::mem::transmute::<[u32; 16], R<1>>(t72);
					} else {
						let t75 = i25b9200fcee4489d(l, lid0, t68, x18);
						t70 = splat(t75);
					}
					let t76: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(9u32).wrapping_add(x33).wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(9u32.wrapping_mul(4u32)))]);
					let t77: R<1> = R([vaddq_u32(t70[0], t76[0])]);
					let t78 = ix_on(t68, t77);
					let t79 = ld_u32(x15 as *const u8, t78, 1);
					t67 = R([vbslq_u32(t68[0], t79[0], t67[0])]);
				}
				{
					let t80 = Z1;
					t67 = R([vbslq_u32(t69[0], t80[0], t67[0])]);
				}
				x34 = t67;
				let t81 = ic28e8299ae6df8b2(l, lid0, live, x34, x9, x10, arg8);
				let t82 = iota(0u32);
				let t83 = ix_on(live, t82);
				x35_0 = ld_u32((t81.as_ptr() as *const u8) as *const u8, t83, 8);
				let t84 = ix_on(live, t82);
				x35_4 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(4) as *const u8, t84, 8);
				let t85 = splat(x19);
				let t86: R<1> = R([vcltq_u32(t64[0], t85[0])]);
				let t87: R<1> = R([vandq_u32(live[0], t86[0])]);
				{
					let t88 = x33 as usize;
					let t89: R<1> = R([vaddq_u32(x29[t88][0], x35_0[0])]);
					let t90: R<1>;
					let t91 = bits(&t87);
					if t91.count_ones() <= 2 {
						let mut t92 = [0u32; 16];
						let mut t93 = t91;
						while t93 != 0 {
							let j = t93.trailing_zeros() as usize;
							t93 &= t93 - 1;
							let t94 = i25b9200fcee4489d(l, lid0, splat(u32::MAX), x18);
							t92[j] = t94;
						}
						t90 = core::mem::transmute::<[u32; 16], R<1>>(t92);
					} else {
						let t95 = i25b9200fcee4489d(l, lid0, t87, x18);
						t90 = splat(t95);
					}
					let t96: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(9u32).wrapping_add(x33).wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(9u32.wrapping_mul(4u32)))]);
					let t97: R<1> = R([vaddq_u32(t90[0], t96[0])]);
					let t98 = words1(t97);
					stj_u32(t87, t89, |j| (x15 as *mut u8).add(t98[j] as usize * 1));
				}
				let t99 = x33 as usize;
				let t100: R<1> = R([vaddq_u32(x29[t99][0], x35_4[0])]);
				x29[t99] = R([vbslq_u32(live[0], t100[0], x29[t99][0])]);
				let t101 = x33;
				x33 = x33.wrapping_add(1u32);
			}
			x31 = x31.wrapping_add(x10);
		}
		let t102 = iota(x9);
		let t103 = Z1;
		let t104: R<1> = R([vceqq_u32(t102[0], t103[0])]);
		let t105: R<1> = R([vandq_u32(live[0], t104[0])]);
		{
			x36 = t103;
			x37 = 0u32;
			loop {
				if !(x37 < 9u32) { break; }
				let t106 = x37 as usize;
				let t107: R<1> = R([vceqq_u32(x29[t106][0], t103[0])]);
				let mut t108 = Z1;
				let t109: R<1> = R([vandq_u32(t105[0], t107[0])]);
				let t110: R<1> = R([vbicq_u32(t105[0], t107[0])]);
				{
					t108 = R([vbslq_u32(t109[0], t103[0], t108[0])]);
				}
				if any(&t110) {
					let t111: R<2>;
					let t112 = bits(&t110);
					let mut t113 = [0u32; 32];
					let mut t114 = t112;
					while t114 != 0 {
						let j = t114.trailing_zeros() as usize;
						t114 &= t114 - 1;
						let t115: u32 = (arg1.wrapping_add((4u32.wrapping_add(x37) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
						let t116 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t115);
						let t117: u64 = t116 as usize as u64;
						t113[j] = t117 as u32;
						t113[16 + j] = (t117 >> 32) as u32;
					}
					t111 = core::mem::transmute::<[u32; 32], R<2>>(t113);
					let t118 = x37 as usize;
					let t119 = i5867f467bf142651(l, lid0, t110, t111, x29[t118]);
					t108 = R([vbslq_u32(t110[0], t119[0], t108[0])]);
				}
				x38 = t108;
				let t120 = bits(&t105);
				if t120 != 0 {
				    let j = 31 - t120.leading_zeros() as usize;
				    (arg8_x7.wrapping_add((x37 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x38)[j]);
				}
				let t121 = splat(4294967295u32);
				let t122: R<1> = R([vceqq_u32(x38[0], t121[0])]);
				let mut t123 = Z1;
				let t124: R<1> = R([vandq_u32(t105[0], t122[0])]);
				let t125: R<1> = R([vbicq_u32(t105[0], t122[0])]);
				{
					t123 = R([vbslq_u32(t124[0], t121[0], t123[0])]);
				}
				{
					let t126 = x37 as usize;
					let t127: R<1> = R([vaddq_u32(x38[0], x29[t126][0])]);
					t123 = R([vbslq_u32(t125[0], t127[0], t123[0])]);
				}
				let t128 = bits(&t105);
				if t128 != 0 {
				    let j = 31 - t128.leading_zeros() as usize;
				    (x15.wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x37)) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t123)[j]);
				}
				let t129: R<1> = R([vceqq_u32(x38[0], t121[0])]);
				let mut t130 = Z1;
				let t131: R<1> = R([vandq_u32(t105[0], t129[0])]);
				let t132: R<1> = R([vbicq_u32(t105[0], t129[0])]);
				{
					t130 = R([vbslq_u32(t131[0], t103[0], t130[0])]);
				}
				{
					let t133 = x37 as usize;
					t130 = R([vbslq_u32(t132[0], x29[t133][0], t130[0])]);
				}
				x36 = R([vaddq_u32(x36[0], t130[0])]);
				let t134 = x37;
				x37 = x37.wrapping_add(1u32);
			}
			let t135 = core::mem::transmute::<R<1>, [u32; 16]>(x36);
			let t136 = bits(&t105);
			if t136 != 0 { let j = 31 - t136.leading_zeros() as usize; (x15.wrapping_add(336usize) as *mut u64).write_unaligned((t135[j] as usize).wrapping_mul(1) as u64); }
		}
		i20df2760bcb5ce2d(l, lid0, live);
		x39 = x9;
		let mut t137 = live;
		loop {
			let t138 = iota(x39);
			let t139 = splat(x19);
			let t140: R<1> = R([vcltq_u32(t138[0], t139[0])]);
			t137 = R([vandq_u32(t137[0], t140[0])]);
			if !any(&t137) { break; }
			x40 = 0u32;
			loop {
				if !(x40 < 9u32) { break; }
				let t141: R<1>;
				if (((arg8_x7.wrapping_add((((x40) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
					t141 = splat(4294967295u32);
				} else {
					let t142: R<1>;
					let t143 = bits(&t137);
					if t143.count_ones() <= 2 {
						let mut t144 = [0u32; 16];
						let mut t145 = t143;
						while t145 != 0 {
							let j = t145.trailing_zeros() as usize;
							t145 &= t145 - 1;
							let t146 = i25b9200fcee4489d(l, lid0, splat(u32::MAX), x18);
							t144[j] = t146;
						}
						t142 = core::mem::transmute::<[u32; 16], R<1>>(t144);
					} else {
						let t147 = i25b9200fcee4489d(l, lid0, t137, x18);
						t142 = splat(t147);
					}
					let t148: R<1> = R([vmlaq_u32(vdupq_n_u32(x39.wrapping_mul(9u32).wrapping_add(x40).wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(9u32.wrapping_mul(4u32)))]);
					let t149: R<1> = R([vaddq_u32(t142[0], t148[0])]);
					let t150 = ix_on(t137, t149);
					let t151 = ld_u32(x15 as *const u8, t150, 1);
					let t152 = splat((arg8_x7.wrapping_add((x40 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t141 = R([vaddq_u32(t152[0], t151[0])]);
				}
				let t153: R<1>;
				let t154 = bits(&t137);
				if t154.count_ones() <= 2 {
					let mut t155 = [0u32; 16];
					let mut t156 = t154;
					while t156 != 0 {
						let j = t156.trailing_zeros() as usize;
						t156 &= t156 - 1;
						let t157 = i25b9200fcee4489d(l, lid0, splat(u32::MAX), x18);
						t155[j] = t157;
					}
					t153 = core::mem::transmute::<[u32; 16], R<1>>(t155);
				} else {
					let t158 = i25b9200fcee4489d(l, lid0, t137, x18);
					t153 = splat(t158);
				}
				let t159: R<1> = R([vmlaq_u32(vdupq_n_u32(x39.wrapping_mul(9u32).wrapping_add(x40).wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(9u32.wrapping_mul(4u32)))]);
				let t160: R<1> = R([vaddq_u32(t153[0], t159[0])]);
				let t161 = words1(t160);
				stj_u32(t137, t141, |j| (x15 as *mut u8).add(t161[j] as usize * 1));
				let t162 = x40;
				x40 = x40.wrapping_add(1u32);
			}
			let t163: R<1> = R([vandq_u32(t137[0], live[0])]);
			x39 = x39.wrapping_add(x10);
		}
	}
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

