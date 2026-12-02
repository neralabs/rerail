//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `probe_open`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ace00337e73c95f(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) {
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
	let t2 = ld_u64(x0b as *const u8, t1, 184);
	let t3 = i8606449c724b172b(l, lid0, live, t2, x1);
	let t4 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t4[j] != 0 { core::ptr::copy(((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), (x0b.wrapping_add(16u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)) as *mut u8, 80); } }
	let t5 = words1(t0);
	stj_u32(live, x1, |j| (x0b.wrapping_add(140u64 as usize) as *mut u8).add(t5[j] as usize * 184));
	let t6 = iota(0u32);
	let t7 = ix_on(live, t6);
	let t8 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t7, 80);
	let t9 = words1(t0);
	stj_u32(live, t8, |j| (x0b.wrapping_add(144u64 as usize) as *mut u8).add(t9[j] as usize * 184));
	let t10 = ix_on(live, t6);
	let t11 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t10, 80);
	let t12 = words1(t0);
	stj_u32(live, t11, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t12[j] as usize * 184));
	let t13 = ix_on(live, t6);
	let t14 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t13, 80);
	let t15 = words1(t0);
	stj_u32(live, t14, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t15[j] as usize * 184));
	let t16 = splat(2u32);
	let t17 = words1(t0);
	stj_u32(live, t16, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t17[j] as usize * 184));
	let t18 = ix_on(live, t6);
	let t19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t18, 80);
	let t20 = ix_on(live, t6);
	let t21 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t20, 80);
	let t22: R<1> = R([vceqq_u32(t19[0], t21[0])]);
	let t23 = ix_on(live, t0);
	let t24 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t23, 184);
	let t25 = Z1;
	let t26: R<1> = R([vceqq_u32(t24[0], t25[0])]);
	let t27: R<1> = R([vorrq_u32(t22[0], t26[0])]);
	let t28: R<1> = R([vandq_u32(live[0], t27[0])]);
	{
		live = R([vbicq_u32(live[0], t28[0])]);
	}
	if any(&live) {
		let t29 = ix_on(live, t6);
		let t30 = ld_u8((t3.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t29, 80);
		let t31: R<1> = R([vtstq_u32(t30[0], t30[0])]);
		let t32: R<1> = R([vandq_u32(live[0], t31[0])]);
		if any(&t32) {
			let t33: R<1>;
			let t34 = bits(&t32);
			if t34.count_ones() <= 2 {
				let mut t35 = [0u32; 8];
				let mut t36 = t34;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)), 0u32);
					t35[j] = t37;
				}
				t33 = core::mem::transmute::<[u32; 8], R<1>>(t35);
			} else {
				let t38: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(184))]);
				let t39: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(184))]);
				let t40 = cat_w(lo(t38), lo(t39));
				let t41 = splat64(x0b as usize as u64) + t40;
				let t42 = cat_w(lo(t41), hi(t41));
				t33 = i046cb95311d890c8(l, lid0, t32, t42, t25);
			}
			let t43 = splat(16u32);
			let t44: R<1> = R([vcltq_u32(t33[0], t43[0])]);
			let mut t45 = Z2;
			let t46: R<1> = R([vandq_u32(t32[0], t44[0])]);
			let t47: R<1> = R([vbicq_u32(t32[0], t44[0])]);
			if any(&t46) {
				let t48 = ix_on(t46, t6);
				let t49 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t48, 80);
				let t50: R<1>;
				let t51 = bits(&t46);
				if t51.count_ones() <= 2 {
					let mut t52 = [0u32; 8];
					let mut t53 = t51;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)), 0u32);
						t52[j] = t54;
					}
					t50 = core::mem::transmute::<[u32; 8], R<1>>(t52);
				} else {
					let t55: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(184))]);
					let t56: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(184))]);
					let t57 = cat_w(lo(t55), lo(t56));
					let t58 = splat64(x0b as usize as u64) + t57;
					let t59 = cat_w(lo(t58), hi(t58));
					t50 = i046cb95311d890c8(l, lid0, t46, t59, t25);
				}
				let t60 = splat(8u32);
				let t61: R<1> = R([vmulq_u32(t60[0], t50[0])]);
				let t62 = splat(648u32);
				let t63: R<1> = R([vaddq_u32(t62[0], t61[0])]);
				let t64: R<1> = R([t63[0]]);
				let t65 = t49 + cat_w(t64, Z1);
				let t66 = lda_u64(t65, t46);
				t45 = R(core::array::from_fn(|r| vbslq_u32(t46[0], t66[r], t45[r])));
			}
			{
				let t67 = splat64(0u64);
				t45 = R(core::array::from_fn(|r| vbslq_u32(t47[0], t67[r], t45[r])));
			}
			x3 = t45;
			let t68 = eq64(x3, splat64(0u64));
			let t69: R<1> = R([vandq_u32(t32[0], t68[0])]);
			{
				live = R([vbicq_u32(live[0], t69[0])]);
			}
			let t70: R<1> = R([vandq_u32(t32[0], live[0])]);
			if any(&t70) {
				let t71 = ix_on(t70, t6);
				let t72 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t71, 80);
				let t73 = t72 + splat64(632u64);
				x4 = lda_u32(t73, t70);
				let t74 = splat(3u32);
				let t75 = words1(t0);
				stj_u32(t70, t74, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t75[j] as usize * 184));
				let t76: R<2>;
				let t77 = bits(&t70);
				if t77.count_ones() <= 2 {
					let t78 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
					let t79 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut t80 = [0u32; 16];
					let mut t81 = t77;
					while t81 != 0 {
						let j = t81.trailing_zeros() as usize;
						t81 &= t81 - 1;
						let t82 = i76770aa9d4fe605b(l, lid0, splat(u32::MAX), (t78[8 + j] as u64) << 32 | t78[j] as u64, t79[j]);
						let t83: u64 = t82;
						t80[j] = t83 as u32;
						t80[8 + j] = (t83 >> 32) as u32;
					}
					t76 = core::mem::transmute::<[u32; 16], R<2>>(t80);
				} else {
					t76 = i37f75ddbc29308b4(l, lid0, t70, x3, x4);
				}
				let t84 = words1(t0);
				stj_u64(t70, t76, |j| (x0b.wrapping_add(176u64 as usize) as *mut u8).add(t84[j] as usize * 184));
				let t85 = ix_on(t70, t6);
				let t86 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t85, 80);
				let t87: R<2>;
				let t88 = bits(&t70);
				if t88.count_ones() <= 2 {
					let mut t89 = [0u32; 16];
					let mut t90 = t88;
					while t90 != 0 {
						let j = t90.trailing_zeros() as usize;
						t90 &= t90 - 1;
						let t91 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)), 0u32);
						let t92: u64 = t91 as u64;
						t89[j] = t92 as u32;
						t89[8 + j] = (t92 >> 32) as u32;
					}
					t87 = core::mem::transmute::<[u32; 16], R<2>>(t89);
				} else {
					let t93: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(184))]);
					let t94: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(184))]);
					let t95 = cat_w(lo(t93), lo(t94));
					let t96 = splat64(x0b as usize as u64) + t95;
					let t97 = cat_w(lo(t96), hi(t96));
					t87 = i0482d33391214f16(l, lid0, t70, t97, 0u32);
				}
				let t98: R<1>;
				let t99 = bits(&t70);
				if t99.count_ones() <= 2 {
					let t100 = core::mem::transmute::<R<2>, [u32; 16]>(t87);
					let t101 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut t102 = [0u32; 8];
					let mut t103 = t99;
					while t103 != 0 {
						let j = t103.trailing_zeros() as usize;
						t103 &= t103 - 1;
						let t104 = i87318ad3e22927be(l, lid0, splat(u32::MAX), ((t100[8 + j] as u64) << 32 | t100[j] as u64) as i64, t101[j]);
						t102[j] = t104;
					}
					t98 = core::mem::transmute::<[u32; 8], R<1>>(t102);
				} else {
					t98 = i3e5aa0d5c66006d2(l, lid0, t70, t87, x4);
				}
				let t105 = splat(4u32);
				let t106: R<1> = R([vmulq_u32(t105[0], t98[0])]);
				let t107: R<1> = R([t106[0]]);
				let t108 = x3 + cat_w(t107, Z1);
				let t109 = t86 + t108;
				let t110 = lda_u32(t109, t70);
				let t111 = words1(t0);
				stj_u32(t70, t110, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t111[j] as usize * 184));
				let t112 = words1(t0);
				stj_u32(t70, t25, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t112[j] as usize * 184));
				live = R([vbicq_u32(live[0], t70[0])]);
			}
		}
		if any(&live) {
			let t113 = i2432eb5b09be58e9(l, lid0, live, x0b, x0i, x1);
			let t114: R<1> = R([vmvnq_u32(t113[0])]);
			let t115: R<1> = R([vandq_u32(live[0], t114[0])]);
			if any(&t115) {
				let t116 = ix_on(t115, t0);
				let t117 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t116, 184);
				let t118 = words1(t0);
				stj_u32(t115, t117, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t118[j] as usize * 184));
				live = R([vbicq_u32(live[0], t115[0])]);
			}
			if any(&live) {
				x5 = t25;
				let mut t119 = live;
				loop {
					let t120 = ix_on(t119, t0);
					let t121 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t120, 184);
					let t122: R<1> = R([vcltq_u32(x5[0], t121[0])]);
					let t123 = ix_on(t119, t6);
					let t124 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t123, 80);
					let t125: R<1> = R([vcltq_u32(x5[0], t124[0])]);
					let t126: R<1> = R([vandq_u32(t122[0], t125[0])]);
					let t127: R<1> = R([vandq_u32(t119[0], t126[0])]);
					let mut t128: R<1> = t126;
					if any(&t127) {
						let t129 = ix_on(t127, t6);
						let t130 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t129, 80);
						let t131: R<1> = R([x5[0]]);
						let t132 = t130 + cat_w(t131, Z1);
						let t133 = lda_u8(t132, t127);
						let t134: R<1>;
						let t135 = bits(&t127);
						if t135.count_ones() <= 2 {
							let t136 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
							let mut t137 = [0u32; 8];
							let mut t138 = t135;
							while t138 != 0 {
								let j = t138.trailing_zeros() as usize;
								t138 &= t138 - 1;
								let t139 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)), t136[j]);
								t137[j] = t139;
							}
							t134 = core::mem::transmute::<[u32; 8], R<1>>(t137);
						} else {
							let t140: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(184))]);
							let t141: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(184))]);
							let t142 = cat_w(lo(t140), lo(t141));
							let t143 = splat64(x0b as usize as u64) + t142;
							let t144 = cat_w(lo(t143), hi(t143));
							t134 = i046cb95311d890c8(l, lid0, t127, t144, x5);
						}
						let t145: R<1> = R([vceqq_u32(t133[0], t134[0])]);
						t128 = R([vbslq_u32(t127[0], t145[0], t128[0])]);
					}
					t119 = R([vandq_u32(t119[0], t128[0])]);
					if !any(&t119) { break; }
					let t146 = x5;
					x5 = R([vsubq_u32(x5[0], t119[0])]);
				}
				x6 = 0u32;
				let mut t147 = live;
				loop {
					let mut t148 = splat(if x6 < 2u32 { u32::MAX } else { 0 });
					if (((x6) < (2u32))) {
						let t149 = ix_on(t147, t0);
						let t150 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t149, 184);
						t148 = R([vcltq_u32(x5[0], t150[0])]);
					}
					t147 = R([vandq_u32(t147[0], t148[0])]);
					if !any(&t147) { break; }
					let mut t151 = Z1;
					let mut t152 = splat(if x6 == 1u32 { u32::MAX } else { 0 });
					if (((x6) == (1u32))) {
						let t153 = ix_on(t147, t0);
						let t154 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t153, 184);
						let t155 = splat(1u32);
						t152 = R([vceqq_u32(t154[0], t155[0])]);
					}
					let t156 = ix_on(t147, t6);
					let t157 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t156, 80);
					let t158 = ne64(t157, splat64(0u64));
					let t159: R<1> = R([vandq_u32(t152[0], t158[0])]);
					let t160 = ix_on(t147, t6);
					let t161 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t160, 80);
					let t162: R<1> = R([vcneq_u32(t161[0], t16[0])]);
					let t163: R<1> = R([vandq_u32(t159[0], t162[0])]);
					let t164: R<1> = R([vandq_u32(t147[0], t163[0])]);
					if any(&t164) {
						let t165 = ix_on(t164, t6);
						let t166 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t165, 80);
						let t167: R<1>;
						let t168 = bits(&t164);
						if t168.count_ones() <= 2 {
							let mut t169 = [0u32; 8];
							let mut t170 = t168;
							while t170 != 0 {
								let j = t170.trailing_zeros() as usize;
								t170 &= t170 - 1;
								let t171 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)), 0u32);
								t169[j] = t171;
							}
							t167 = core::mem::transmute::<[u32; 8], R<1>>(t169);
						} else {
							let t172: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(184))]);
							let t173: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(184))]);
							let t174 = cat_w(lo(t172), lo(t173));
							let t175 = splat64(x0b as usize as u64) + t174;
							let t176 = cat_w(lo(t175), hi(t175));
							t167 = i046cb95311d890c8(l, lid0, t164, t176, t25);
						}
						let t177: R<2>;
						let t178 = bits(&t164);
						if t178.count_ones() <= 2 {
							let t179 = core::mem::transmute::<R<2>, [u32; 16]>(t166);
							let t180 = core::mem::transmute::<R<1>, [u32; 8]>(t167);
							let mut t181 = [0u32; 16];
							let mut t182 = t178;
							while t182 != 0 {
								let j = t182.trailing_zeros() as usize;
								t182 &= t182 - 1;
								let t183 = i82c196956b6d4d35(l, lid0, splat(u32::MAX), ((t179[8 + j] as u64) << 32 | t179[j] as u64) as usize as *const u8, t180[j]);
								let t184: u64 = t183 as usize as u64;
								t181[j] = t184 as u32;
								t181[8 + j] = (t184 >> 32) as u32;
							}
							t177 = core::mem::transmute::<[u32; 16], R<2>>(t181);
						} else {
							t177 = i041a820f3f3153ad(l, lid0, t164, t166, t167);
						}
						x7 = t177;
						let t185 = addrs_w(x7, t164);
						let t186 = ne64(x7, splat64(0u64));
						let t187: R<1> = R([vandq_u32(t164[0], t186[0])]);
						if any(&t187) {
							let t188: R<2>;
							let t189 = bits(&t187);
							if t189.count_ones() <= 2 {
								let mut t190 = [0u32; 16];
								let mut t191 = t189;
								while t191 != 0 {
									let j = t191.trailing_zeros() as usize;
									t191 &= t191 - 1;
									let t192 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)), 0u32);
									let t193: u64 = t192 as u64;
									t190[j] = t193 as u32;
									t190[8 + j] = (t193 >> 32) as u32;
								}
								t188 = core::mem::transmute::<[u32; 16], R<2>>(t190);
							} else {
								let t194: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(184))]);
								let t195: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(184))]);
								let t196 = cat_w(lo(t194), lo(t195));
								let t197 = splat64(x0b as usize as u64) + t196;
								let t198 = cat_w(lo(t197), hi(t197));
								t188 = i0482d33391214f16(l, lid0, t187, t198, 0u32);
							}
							let t199 = i76916c19f6a6947e(l, lid0, t187, x7, t188);
							let t200 = ix_on(t187, t6);
							let t201 = ld_u32((t199.as_ptr() as *const u8) as *const u8, t200, 8);
							x8_0 = R([vbslq_u32(t187[0], t201[0], x8_0[0])]);
							let t202 = ix_on(t187, t6);
							let t203 = ld_u32((t199.as_ptr() as *const u8).wrapping_add(4) as *const u8, t202, 8);
							x8_4 = R([vbslq_u32(t187[0], t203[0], x8_4[0])]);
							let t204 = splat(5u32);
							let t205 = words1(t0);
							stj_u32(t187, t204, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t205[j] as usize * 184));
							let t206 = x7 + splat64(136u64);
							let t207: [usize; 8] = core::array::from_fn(|j| t185[j].wrapping_add(136u64 as u64 as usize));
							let t208 = ix_on(t187, t6);
							let t209 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t208, 80);
							let t210 = t206 - t209;
							let t211: u64 = 1i64 as u64;
							let t212 = splat(t211 as u32);
							let t213 = splat((t211 >> 32) as u32);
							let (mut t214xl, mut t214xh, mut t214yl, mut t214yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
							vst1q_u32(t214xl.as_mut_ptr().add(0), t210[0]); vst1q_u32(t214xh.as_mut_ptr().add(0), t210[1]); vst1q_u32(t214yl.as_mut_ptr().add(0), t212[0]); vst1q_u32(t214yh.as_mut_ptr().add(0), t213[0]);
							for j in 0..8 { let q = (((t214xh[j] as u64) << 32 | t214xl[j] as u64) as i64).checked_div(((t214yh[j] as u64) << 32 | t214yl[j] as u64) as i64).unwrap_or(0) as u64; t214xl[j] = q as u32; t214xh[j] = (q >> 32) as u32; }
							let t215: R<1> = R([vld1q_u32(t214xl.as_ptr().add(0))]);
							let t216: R<1> = R([vld1q_u32(t214xh.as_ptr().add(0))]);
							let t217 = cat_w(t215, t216);
							let t218: R<1> = R([t217[0]]);
							let t219 = words1(t0);
							stj_u32(t187, t218, |j| (x0b.wrapping_add(168u64 as usize) as *mut u8).add(t219[j] as usize * 184));
							let t220 = words1(t0);
							stj_u32(t187, x8_0, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t220[j] as usize * 184));
							let t221 = words1(t0);
							stj_u32(t187, x8_4, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t221[j] as usize * 184));
							live = R([vbicq_u32(live[0], t187[0])]);
						}
					}
					let t222: R<1> = R([vbicq_u32(vandq_u32(t147[0], live[0]), t151[0])]);
					if any(&t222) {
						x9 = 0u32;
						let t223: R<1>;
						let t224 = bits(&t222);
						if t224.count_ones() <= 2 {
							let mut t225 = [0u32; 8];
							let mut t226 = t224;
							while t226 != 0 {
								let j = t226.trailing_zeros() as usize;
								t226 &= t226 - 1;
								let t227: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
								let t228 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t227);
								t225[j] = t228;
							}
							t223 = core::mem::transmute::<[u32; 8], R<1>>(t225);
						} else {
							t223 = i1d154bedb7f4de09(l, lid0, t222, t3.as_ptr() as *const u8, 0u32);
						}
						x10 = t223;
						let mut t229 = t222;
						loop {
							let t230 = splat(x9);
							let t231: R<1> = R([vcltq_u32(t230[0], x10[0])]);
							t229 = R([vandq_u32(t229[0], t231[0])]);
							if !any(&t229) { break; }
							let mut t232 = Z1;
							let t233: R<2>;
							let t234 = bits(&t229);
							if t234.count_ones() <= 2 {
								let mut t235 = [0u32; 16];
								let mut t236 = t234;
								while t236 != 0 {
									let j = t236.trailing_zeros() as usize;
									t236 &= t236 - 1;
									let t237: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
									let t238 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t237, x9);
									let t239: u64 = t238 as usize as u64;
									t235[j] = t239 as u32;
									t235[8 + j] = (t239 >> 32) as u32;
								}
								t233 = core::mem::transmute::<[u32; 16], R<2>>(t235);
							} else {
								t233 = i8c672693af5a6bcf(l, lid0, t229, t3.as_ptr() as *const u8, 0u32, x9);
							}
							x11 = t233;
							let t240 = addrs_w(x11, t229);
							let t241 = x11 + splat64(0u64);
							let t242: [usize; 8] = core::array::from_fn(|j| t240[j].wrapping_add(0u64 as u64 as usize));
							x12 = ldj_u32(|j| (t242[j] as *const u8) as *const u8);
							let t243 = x11 + splat64(4u64);
							let t244: [usize; 8] = core::array::from_fn(|j| t240[j].wrapping_add(4u64 as u64 as usize));
							x13 = ldj_u32(|j| (t244[j] as *const u8) as *const u8);
							let t245: R<1>;
							if ((x6) == (0u32)) {
								let t246: R<1> = R([vceqq_u32(x13[0], t16[0])]);
								let t247 = ix_on(t229, t0);
								let t248 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t247, 184);
								let t249: R<1> = R([vcgeq_u32(x12[0], t248[0])]);
								let t250: R<1> = R([vandq_u32(t246[0], t249[0])]);
								t245 = R([vshrq_n_u32::<31>(t250[0])]);
							} else {
								let t251: R<1> = R([vceqq_u32(x13[0], t25[0])]);
								let t252 = ix_on(t229, t0);
								let t253 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t252, 184);
								let t254: R<1> = R([vceqq_u32(x12[0], t253[0])]);
								let t255: R<1> = R([vandq_u32(t251[0], t254[0])]);
								t245 = R([vshrq_n_u32::<31>(t255[0])]);
							}
							x14 = R([vtstq_u32(t245[0], t245[0])]);
							x15 = 0u32;
							let mut t256 = t229;
							loop {
								let t257 = ix_on(t256, t0);
								let t258 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t257, 184);
								let t259 = splat(x15);
								let t260: R<1> = R([vcltq_u32(t259[0], t258[0])]);
								let t261: R<1> = R([vandq_u32(t260[0], x14[0])]);
								t256 = R([vandq_u32(t256[0], t261[0])]);
								if !any(&t256) { break; }
								let t262: R<1>;
								let t263 = bits(&t256);
								if t263.count_ones() <= 2 {
									let t264 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
									let mut t265 = [0u32; 8];
									let mut t266 = t263;
									while t266 != 0 {
										let j = t266.trailing_zeros() as usize;
										t266 &= t266 - 1;
										let t267 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t264[8 + j] as u64) << 32 | t264[j] as u64) as usize as *const u8, x15);
										t265[j] = t267;
									}
									t262 = core::mem::transmute::<[u32; 8], R<1>>(t265);
								} else {
									t262 = i9004e70e911332b5(l, lid0, t256, x11, x15);
								}
								let t268: R<1>;
								let t269 = bits(&t256);
								if t269.count_ones() <= 2 {
									let mut t270 = [0u32; 8];
									let mut t271 = t269;
									while t271 != 0 {
										let j = t271.trailing_zeros() as usize;
										t271 &= t271 - 1;
										let t272 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)), x15);
										t270[j] = t272;
									}
									t268 = core::mem::transmute::<[u32; 8], R<1>>(t270);
								} else {
									let t273: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(184))]);
									let t274: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(184))]);
									let t275 = cat_w(lo(t273), lo(t274));
									let t276 = splat64(x0b as usize as u64) + t275;
									let t277 = cat_w(lo(t276), hi(t276));
									let t278 = splat(x15);
									t268 = i046cb95311d890c8(l, lid0, t256, t277, t278);
								}
								let t279: R<1> = R([vceqq_u32(t262[0], t268[0])]);
								x14 = R([vbslq_u32(t256[0], t279[0], x14[0])]);
								let t280: R<1> = R([vandq_u32(t256[0], live[0])]);
								let t281 = x15;
								x15 = x15.wrapping_add(1u32);
							}
							let t282: R<1> = R([vmvnq_u32(x14[0])]);
							let t283: R<1> = R([vandq_u32(t229[0], t282[0])]);
							if any(&t283) {
								t232 = R([vorrq_u32(t232[0], t283[0])]);
							}
							let t284: R<1> = R([vbicq_u32(vandq_u32(t229[0], live[0]), t232[0])]);
							if any(&t284) {
								if ((x6) == (0u32)) {
									let t285 = splat(4u32);
									let t286 = words1(t0);
									stj_u32(t284, t285, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t286[j] as usize * 184));
									let t287: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(184))]);
									let t288: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(184))]);
									let t289 = cat_w(lo(t287), lo(t288));
									let t290 = splat64(x0b as usize as u64) + t289;
									let t291 = cat_w(lo(t290), hi(t290));
									i9d7706b14bce48e2(l, lid0, t284, t291, x11);
									live = R([vbicq_u32(live[0], t284[0])]);
								}
								let t292: R<1> = R([vbicq_u32(vandq_u32(t284[0], live[0]), t232[0])]);
								if any(&t292) {
									x16 = splat64(2611923443488327891u64);
									x17 = 0u32;
									let mut t293 = t292;
									loop {
										let t294 = ix_on(t293, t0);
										let t295 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t294, 184);
										let t296 = splat(x17);
										let t297: R<1> = R([vcltq_u32(t296[0], t295[0])]);
										t293 = R([vandq_u32(t293[0], t297[0])]);
										if !any(&t293) { break; }
										let t298 = ix_on(t293, t6);
										let t299 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t298, 80);
										let t300: R<2>;
										let t301 = bits(&t293);
										if t301.count_ones() <= 2 {
											let mut t302 = [0u32; 16];
											let mut t303 = t301;
											while t303 != 0 {
												let j = t303.trailing_zeros() as usize;
												t303 &= t303 - 1;
												let t304 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)), x17);
												let t305: u64 = t304 as u64;
												t302[j] = t305 as u32;
												t302[8 + j] = (t305 >> 32) as u32;
											}
											t300 = core::mem::transmute::<[u32; 16], R<2>>(t302);
										} else {
											let t306: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(184))]);
											let t307: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(184))]);
											let t308 = cat_w(lo(t306), lo(t307));
											let t309 = splat64(x0b as usize as u64) + t308;
											let t310 = cat_w(lo(t309), hi(t309));
											t300 = i0482d33391214f16(l, lid0, t293, t310, x17);
										}
										let t311: R<2>;
										let t312 = bits(&t293);
										if t312.count_ones() <= 2 {
											let t313 = core::mem::transmute::<R<2>, [u32; 16]>(t299);
											let t314 = core::mem::transmute::<R<2>, [u32; 16]>(x16);
											let t315 = core::mem::transmute::<R<2>, [u32; 16]>(t300);
											let mut t316 = [0u32; 16];
											let mut t317 = t312;
											while t317 != 0 {
												let j = t317.trailing_zeros() as usize;
												t317 &= t317 - 1;
												let t318 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), ((t313[8 + j] as u64) << 32 | t313[j] as u64) as usize as *const u8, 0u32, (t314[8 + j] as u64) << 32 | t314[j] as u64, (t315[8 + j] as u64) << 32 | t315[j] as u64);
												let t319: u64 = t318;
												t316[j] = t319 as u32;
												t316[8 + j] = (t319 >> 32) as u32;
											}
											t311 = core::mem::transmute::<[u32; 16], R<2>>(t316);
										} else {
											t311 = i9746db4fcee249a6(l, lid0, t293, t299, 0u32, x16, t300);
										}
										x16 = R(core::array::from_fn(|r| vbslq_u32(t293[0], t311[r], x16[r])));
										let t320: R<1> = R([vandq_u32(t293[0], live[0])]);
										let t321 = x17;
										x17 = x17.wrapping_add(1u32);
									}
									let t322 = ix_on(t292, t6);
									let t323 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t322, 80);
									let t324: R<2>;
									let t325 = bits(&t292);
									if t325.count_ones() <= 2 {
										let t326 = core::mem::transmute::<R<2>, [u32; 16]>(t323);
										let t327 = core::mem::transmute::<R<2>, [u32; 16]>(x16);
										let mut t328 = [0u32; 16];
										let mut t329 = t325;
										while t329 != 0 {
											let j = t329.trailing_zeros() as usize;
											t329 &= t329 - 1;
											let t330 = i3d892b08e7df27b8(l, lid0, splat(u32::MAX), ((t326[8 + j] as u64) << 32 | t326[j] as u64) as usize as *const u8, 0u32, x9, (t327[8 + j] as u64) << 32 | t327[j] as u64);
											let t331: u64 = t330;
											t328[j] = t331 as u32;
											t328[8 + j] = (t331 >> 32) as u32;
										}
										t324 = core::mem::transmute::<[u32; 16], R<2>>(t328);
									} else {
										t324 = ic27d7adb93d375ca(l, lid0, t292, t323, 0u32, x9, x16);
									}
									x18 = t324;
									let t332 = splat(1u32);
									let t333 = words1(t0);
									stj_u32(t292, t332, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t333[j] as usize * 184));
									let t334 = splat(x9);
									let t335 = words1(t0);
									stj_u32(t292, t334, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t335[j] as usize * 184));
									let t336 = shr64(x18, 32u64 as u32);
									let t337: R<1> = R([t336[0]]);
									let t338 = words1(t0);
									stj_u32(t292, t337, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t338[j] as usize * 184));
									let t339 = ix_on(t292, t0);
									let t340 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t339, 184);
									let t341: R<1> = R([x18[0]]);
									let t342: R<1> = R([vaddq_u32(t340[0], t341[0])]);
									let t343 = words1(t0);
									stj_u32(t292, t342, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t343[j] as usize * 184));
									live = R([vbicq_u32(live[0], t292[0])]);
								}
							}
							let t344: R<1> = R([vandq_u32(t229[0], live[0])]);
							let t345 = x9;
							x9 = x9.wrapping_add(1u32);
							t229 = R([vandq_u32(t229[0], live[0])]);
						}
					}
					let t346: R<1> = R([vandq_u32(t147[0], live[0])]);
					let t347 = x6;
					x6 = x6.wrapping_add(1u32);
					t147 = R([vandq_u32(t147[0], live[0])]);
				}
				if any(&live) {
					let t348: R<1> = R([vceqq_u32(x5[0], t25[0])]);
					let t349: R<1> = R([vandq_u32(live[0], t348[0])]);
					{
						live = R([vbicq_u32(live[0], t349[0])]);
					}
					if any(&live) {
						let t350 = ix_on(live, t6);
						x19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t350, 80);
						let t351 = ix_on(live, t6);
						x20 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t351, 80);
						let mut t352 = live;
						loop {
							let t353: R<1> = R([vcltq_u32(x19[0], x20[0])]);
							t352 = R([vandq_u32(t352[0], t353[0])]);
							if !any(&t352) { break; }
							let t354: R<1> = R([vaddq_u32(x19[0], x20[0])]);
							x21 = R([vshlq_u32(t354[0], vdupq_n_s32(-1))]);
							let t355: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(184))]);
							let t356: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(184))]);
							let t357 = cat_w(lo(t355), lo(t356));
							let t358 = splat64(x0b as usize as u64) + t357;
							let t359 = cat_w(lo(t358), hi(t358));
							let t360 = i23c98e95319e4c9a(l, lid0, t352, t359, t3.as_ptr() as *const u8, 0u32, x21, x5);
							let t361 = splat(0i32 as u32);
							let t362: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t360[0]), vreinterpretq_s32_u32(t361[0]))]);
							let t363: R<1> = R([vandq_u32(t352[0], t362[0])]);
							{
								let t364 = splat(1u32);
								let t365: R<1> = R([vaddq_u32(x21[0], t364[0])]);
								x19 = R([vbslq_u32(t363[0], t365[0], x19[0])]);
							}
							let t366: R<1> = R([vbicq_u32(t352[0], t362[0])]);
							{
								x20 = R([vbslq_u32(t366[0], x21[0], x20[0])]);
							}
						}
						let t367 = words1(t0);
						stj_u32(live, t25, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t367[j] as usize * 184));
						let t368 = words1(t0);
						stj_u32(live, x5, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t368[j] as usize * 184));
						let t369 = words1(t0);
						stj_u32(live, x19, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t369[j] as usize * 184));
					}
				}
			}
		}
	}
}

/// `ix_rank`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ad87c1796635ff3(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: u32) -> R<1> {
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
			let t14 = iba3a8a242a32a3e5(l, lid0, t12, x0b, x0i, x6, t0);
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

/// `wv_put`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b1b6576f9fb4500(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: *const u8, x3: R<1>, x4: i32, x5: R<1>, x6: R<1>) {
	let mut x9: u32 = 0;
	let [mut x7, mut x8] = [Z1; 2];
	let mut live = k;
	if !any(&live) { return; }
	x7 = if5adf496533b22be(l, lid0, live, x0);
	let t0 = splat64(x2 as usize as u64);
	let t1 = Z1;
	x8 = i5eb6b67aede8ef98(l, lid0, live, t0, x3, t1);
	x9 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(x9);
		let t4: R<1> = R([vcltq_u32(t3[0], x7[0])]);
		t2 = R([vandq_u32(t2[0], t4[0])]);
		if !any(&t2) { break; }
		let t5: R<1>;
		if ((x9) == (3u32)) {
			t5 = t1;
		} else {
			let t6: R<1>;
			let t7 = bits(&t2);
			if t7.count_ones() <= 2 {
				let t8 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t9 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t10 = [0u32; 8];
				let mut t11 = t7;
				while t11 != 0 {
					let j = t11.trailing_zeros() as usize;
					t11 &= t11 - 1;
					let t12 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j], x9);
					t10[j] = t12;
				}
				t6 = core::mem::transmute::<[u32; 8], R<1>>(t10);
			} else {
				let t13 = splat(x9);
				t6 = i5eb6b67aede8ef98(l, lid0, t2, x0, x1, t13);
			}
			let t14: R<1> = R([t6[0]]);
			let t15 = x0 + cat_w(t14, Z1);
			t5 = lda_u32(t15, t2);
		}
		let t16 = splat(4u32.wrapping_mul(x9));
		let t17: R<1> = R([vaddq_u32(x8[0], t16[0])]);
		let t18 = words1(t17);
		stj_u32(t2, t5, |j| (x2 as *mut u8).add(t18[j] as usize * 1));
		let t19: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t20 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t21 = splat(2u32);
	let t22 = i5eb6b67aede8ef98(l, lid0, live, x0, x1, t21);
	let t23: R<1> = R([t22[0]]);
	let t24 = x0 + cat_w(t23, Z1);
	let t25 = lda_u32(t24, live);
	let t26 = splat(x4 as u32);
	let t27: R<1> = R([vmulq_u32(t25[0], t26[0])]);
	let t28 = splat(8u32);
	let t29: R<1> = R([vaddq_u32(x8[0], t28[0])]);
	let t30 = words1(t29);
	stj_u32(live, t27, |j| (x2 as *mut u8).add(t30[j] as usize * 1));
	let t31 = splat(4294967295u32);
	let t32: R<1> = R([vcneq_u32(x5[0], t31[0])]);
	let t33: R<1> = R([vandq_u32(live[0], t32[0])]);
	{
		let t34 = splat(4u32);
		let t35: R<1> = R([vaddq_u32(t34[0], x5[0])]);
		let t36: R<1> = R([vmulq_u32(t34[0], t35[0])]);
		let t37: R<1> = R([vaddq_u32(x8[0], t36[0])]);
		let t38 = words1(t37);
		stj_u32(t33, x6, |j| (x2 as *mut u8).add(t38[j] as usize * 1));
	}
}

/// `span_at`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b1c3f4b861184ea(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(!x2.wrapping_sub(1u32));
	let t1: R<1> = R([vandq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([x1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5 = sx64(t4);
	let t6 = t5 * splat64((x2 as i64) as u64);
	let t7: R<1> = R([t1[0]]);
	let t8 = cat_w(t7, Z1) + t6;
	res = R([t8[0]]);
	return res;
}

/// `text_len`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b26401d099d4eb7(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let [mut x1, mut x2, mut x3, mut x4] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 32);
	let t2 = Z1;
	x4 = t2;
	let mut t3 = live;
	loop {
		let t4 = ib57779e0cfac104c(l, lid0, t3, x0b, x0i, &mut x1, &mut x2);
		x3 = t4;
		let t5: R<1> = R([vcneq_u32(t4[0], t2[0])]);
		let t6 = splat(4294967295u32);
		let t7: R<1> = R([vcneq_u32(x3[0], t6[0])]);
		let t8: R<1> = R([vandq_u32(t5[0], t7[0])]);
		t3 = R([vandq_u32(t3[0], t8[0])]);
		if !any(&t3) { break; }
		let t9: R<1> = R([vaddq_u32(x4[0], x3[0])]);
		x4 = R([vbslq_u32(t3[0], t9[0], x4[0])]);
	}
	res = x4;
	return res;
}

/// `st_neg`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b718872bf565273(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(12u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5: R<1> = R([vshlq_u32(t4[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	let t6 = splat(1u32);
	let t7: R<1> = R([vandq_u32(t5[0], t6[0])]);
	let t8 = Z1;
	res = R([vcneq_u32(t7[0], t8[0])]);
	return res;
}

/// `rec_b`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9be79de6207788fc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(92usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_add(2u32.wrapping_mul(x1).wrapping_add(x2).wrapping_mul(a1).wrapping_add(x3).wrapping_mul(64u32));
	return res;
}

/// `rows_init`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9c3098a79334c569(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: &mut [R<1>; 16], x4: u32, x5: R<1>) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		if !(x6 < x4) { break; }
		let t0 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t1 = splat(255u32);
		let t2: R<1> = R([vandq_u32((*x3)[t0][0], t1[0])]);
		let t3 = splat(x6.wrapping_mul(776u32));
		let t4: R<1> = R([vaddq_u32(x2[0], t3[0])]);
		let t5 = Z1;
		let t6: R<1> = R([vaddq_u32(t4[0], t5[0])]);
		let t7 = words1(t6);
		stj_u32(live, t2, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
		let t8 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t9 = splat(65540u32);
		let t10: R<1> = R([vceqq_u32((*x3)[t8][0], t9[0])]);
		let mut t11 = Z1;
		let t12: R<1> = R([vandq_u32(live[0], t10[0])]);
		let t13: R<1> = R([vbicq_u32(live[0], t10[0])]);
		{
			let t14 = splat((-2147483648i32) as u32);
			t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
		}
		{
			let t15 = splat(0i32 as u32);
			t11 = R([vbslq_u32(t13[0], t15[0], t11[0])]);
		}
		let t16 = splat(x6.wrapping_mul(776u32));
		let t17: R<1> = R([vaddq_u32(x2[0], t16[0])]);
		let t18 = splat(4u32);
		let t19: R<1> = R([vaddq_u32(t17[0], t18[0])]);
		let t20 = words1(t19);
		stj_u32(live, t11, |j| (x0 as *mut u8).add(t20[j] as usize * 1));
		let t21 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t22 = splat(8u32);
	let t23: R<1> = R([vaddq_u32(x1[0], t22[0])]);
	let t24 = words1(t23);
	stj_u32(live, x5, |j| (x0 as *mut u8).add(t24[j] as usize * 1));
	let t25 = splat(20u32);
	let t26: R<1> = R([vaddq_u32(x1[0], t25[0])]);
	let t27 = splat(x4);
	let t28 = words1(t26);
	stj_u32(live, t27, |j| (x0 as *mut u8).add(t28[j] as usize * 1));
	let t29 = splat(24u32);
	let t30: R<1> = R([vaddq_u32(x1[0], t29[0])]);
	let t31 = splat(x4);
	i2fda202160dbcb07(l, lid0, live, x0, t30, x2, t31, 8u32);
}

/// `src_item`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9c48cbfc344f5def(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, mut x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> [[u8; 80]; 8] {
	let mut x4 = [[0u8; 80]; 8];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 304);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 304);
	let t5 = i8606449c724b172b(l, lid0, live, t2, t4);
	let t6 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
	x5 = 0u32;
	let mut t7 = live;
	loop {
		let t8 = splat(if true { u32::MAX } else { 0 });
		t7 = R([vandq_u32(t7[0], t8[0])]);
		if !any(&t7) { break; }
		let t9 = iota(0u32);
		let t10 = ix_on(t7, t9);
		let t11 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t10, 80);
		let t12 = ix_on(t7, t9);
		let t13 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t12, 80);
		x6 = R([vsubq_u32(t11[0], t13[0])]);
		let t14: R<1>;
		let t15 = bits(&t7);
		if t15.count_ones() <= 2 {
			let mut t16 = [0u32; 8];
			let mut t17 = t15;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t19 = iee711960cdf35c4e(l, lid0, splat(u32::MAX), t18);
				t16[j] = t19;
			}
			t14 = core::mem::transmute::<[u32; 8], R<1>>(t16);
		} else {
			t14 = i509417f24d424a76(l, lid0, t7, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t14;
		let t20: R<1> = R([vaddq_u32(x6[0], x7[0])]);
		let t21: R<1> = R([vcltq_u32(x1[0], t20[0])]);
		let t22 = ix_on(t7, t0);
		let t23 = ld_u32(x0b.wrapping_add(28u64 as usize) as *const u8, t22, 304);
		let t24 = splat(x5.wrapping_add(1u32));
		let t25: R<1> = R([vceqq_u32(t24[0], t23[0])]);
		let t26: R<1> = R([vorrq_u32(t21[0], t25[0])]);
		let t27: R<1> = R([vandq_u32(t7[0], t26[0])]);
		if any(&t27) {
			let t28: R<1> = R([vcgeq_u32(x1[0], x6[0])]);
			(*x3) = R([vbslq_u32(t27[0], t28[0], (*x3)[0])]);
			let mut t29 = Z1;
			let t30: R<1> = R([vandq_u32(t27[0], (*x3)[0])]);
			let t31: R<1> = R([vbicq_u32(t27[0], (*x3)[0])]);
			if any(&t30) {
				let t32 = ix_on(t30, t9);
				let t33 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t32, 80);
				let t34 = ix_on(t30, t9);
				let t35 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t34, 80);
				let t36: R<1>;
				let t37 = bits(&t30);
				if t37.count_ones() <= 2 {
					let t38 = core::mem::transmute::<R<2>, [u32; 16]>(t35);
					let mut t39 = [0u32; 8];
					let mut t40 = t37;
					while t40 != 0 {
						let j = t40.trailing_zeros() as usize;
						t40 &= t40 - 1;
						let t41 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t38[8 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8);
						t39[j] = t41;
					}
					t36 = core::mem::transmute::<[u32; 8], R<1>>(t39);
				} else {
					t36 = i802454d4e888592b(l, lid0, t30, t35);
				}
				let t42: R<1> = R([vaddq_u32(t36[0], x1[0])]);
				let t43: R<1> = R([vsubq_u32(t42[0], x6[0])]);
				let t44: R<2>;
				let t45 = bits(&t30);
				if t45.count_ones() <= 2 {
					let t46 = core::mem::transmute::<R<2>, [u32; 16]>(t33);
					let t47 = core::mem::transmute::<R<1>, [u32; 8]>(t43);
					let mut t48 = [0u32; 16];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], 1u32);
						t48[j] = vgetq_lane_u32::<0>(t50[0]);
						t48[8 + j] = vgetq_lane_u32::<0>(t50[1]);
					}
					t44 = core::mem::transmute::<[u32; 16], R<2>>(t48);
				} else {
					let t51 = splat(1u32);
					t44 = i8662c43f4e55a1aa(l, lid0, t30, t33, t43, t51);
				}
				let t52: R<1> = R([t44[0]]);
				t29 = R([vbslq_u32(t30[0], t52[0], t29[0])]);
			}
			if any(&t31) {
				let t53 = ix_on(t31, t9);
				let t54 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t53, 80);
				let t55: R<1> = R([vaddq_u32(t54[0], x1[0])]);
				t29 = R([vbslq_u32(t31[0], t55[0], t29[0])]);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t27[0], t29[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			let t56 = core::mem::transmute::<R<1>, [u32; 8]>(t27);
			for j in 0..8 { if t56[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t27[0])]);
		}
		let t57: R<1> = R([vandq_u32(t7[0], live[0])]);
		if any(&t57) {
			let t58: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x1 = R([vsubq_u32(x1[0], t58[0])]);
			let t59 = ix_on(t57, t0);
			let t60 = ld_u64(x0b as *const u8, t59, 304);
			let t61 = ix_on(t57, t9);
			let t62 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t61, 80);
			let t63 = i8606449c724b172b(l, lid0, t57, t60, t62);
			let t64 = core::mem::transmute::<R<1>, [u32; 8]>(t57);
			for j in 0..8 { if t64[j] != 0 { core::ptr::copy(((t63.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t65: R<1> = R([vandq_u32(t7[0], live[0])]);
		let t66 = x5;
		x5 = x5.wrapping_add(1u32);
		t7 = R([vandq_u32(t7[0], live[0])]);
	}
	res
}

/// `is_delta`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d717b69ec7f538a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(328usize) as *const u32).read_unaligned() == 810440018u32;
	return res;
}

/// `chains_names_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d7218ba16acd9c7(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let mut x19: u32 = 0;
	let [mut x16, mut x18] = [Z1; 2];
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = i2854445ffed4a333(l, lid0, live, t11);
		x14 = 0u32;
		loop {
			if !(x14 < 24u32) { break; }
			let t13 = ic639b04a99bb38ef(l, lid0, live, x12);
			let t14 = i7a65648a5ac5d0ec(l, lid0, live, x12, t13.wrapping_sub(24u32).wrapping_add(x14));
			let t15 = i6e49747e05149fcb(l, lid0, live, t14.as_ptr());
			x16 = idcf3ff116d802510(l, lid0, live, t12.as_ptr(), t14.as_ptr(), t15);
			let t16 = splat(4294967295u32);
			let t17: R<1> = R([vceqq_u32(x16[0], t16[0])]);
			let mut t18 = Z1;
			let t19: R<1> = R([vandq_u32(live[0], t17[0])]);
			let t20: R<1> = R([vbicq_u32(live[0], t17[0])]);
			{
				let t21 = Z1;
				t18 = R([vbslq_u32(t19[0], t21[0], t18[0])]);
			}
			{
				t18 = R([vbslq_u32(t20[0], x16[0], t18[0])]);
			}
			let t22 = bits(&live);
			if t22 != 0 {
			    let j = 31 - t22.leading_zeros() as usize;
			    (x11.wrapping_add((320u32.wrapping_add(4u32.wrapping_mul(x14)) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t18)[j]);
			}
			let t23 = x14;
			x14 = x14.wrapping_add(1u32);
		}
		x17 = 0u32;
		loop {
			if !(x17 < 156u32) { break; }
			let t24 = splat(4294967295u32);
			x18 = t24;
			let mut t25: bool = x17 != 0u32;
			if t25 {
				t25 = x17 != 111u32;
			}
			if t25 {
				let t26: u32;
				if ((x17) < (111u32)) {
					t26 = x17.wrapping_sub(1u32);
				} else {
					t26 = x17.wrapping_sub(2u32);
				}
				let t27 = i7a65648a5ac5d0ec(l, lid0, live, x12, t26);
				let t28 = i6e49747e05149fcb(l, lid0, live, t27.as_ptr());
				x18 = idcf3ff116d802510(l, lid0, live, t12.as_ptr(), t27.as_ptr(), t28);
			}
			let t29: R<1> = R([vceqq_u32(x18[0], t24[0])]);
			let mut t30 = Z1;
			let t31: R<1> = R([vandq_u32(live[0], t29[0])]);
			let t32: R<1> = R([vbicq_u32(live[0], t29[0])]);
			{
				let t33 = Z1;
				t30 = R([vbslq_u32(t31[0], t33[0], t30[0])]);
			}
			{
				t30 = R([vbslq_u32(t32[0], x18[0], t30[0])]);
			}
			let t34 = bits(&live);
			if t34 != 0 {
			    let j = 31 - t34.leading_zeros() as usize;
			    (x11.wrapping_add((576u32.wrapping_add(4u32.wrapping_mul(x17)) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t30)[j]);
			}
			let t35 = x17;
			x17 = x17.wrapping_add(1u32);
		}
		(x11.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(472usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(476usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(480usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(496usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(500usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(508usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(512usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(520usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(528usize) as *mut u32).write_unaligned(0u32);
	}
}

/// `probe_order`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d7706b14bce48e2(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>) {
	let mut x14: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21] = [Z1; 17];
	let [mut x2, mut x13] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(16u64);
	x2 = lda_u64(t0, live);
	let t1 = addrs_w(x2, live);
	let t2 = x1 - x2;
	let t3: u64 = 1i64 as u64;
	let t4 = splat(t3 as u32);
	let t5 = splat((t3 >> 32) as u32);
	let (mut t6xl, mut t6xh, mut t6yl, mut t6yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
	vst1q_u32(t6xl.as_mut_ptr().add(0), t2[0]); vst1q_u32(t6xh.as_mut_ptr().add(0), t2[1]); vst1q_u32(t6yl.as_mut_ptr().add(0), t4[0]); vst1q_u32(t6yh.as_mut_ptr().add(0), t5[0]);
	for j in 0..8 { let q = (((t6xh[j] as u64) << 32 | t6xl[j] as u64) as i64).checked_div(((t6yh[j] as u64) << 32 | t6yl[j] as u64) as i64).unwrap_or(0) as u64; t6xl[j] = q as u32; t6xh[j] = (q >> 32) as u32; }
	let t7: R<1> = R([vld1q_u32(t6xl.as_ptr().add(0))]);
	let t8: R<1> = R([vld1q_u32(t6xh.as_ptr().add(0))]);
	let t9 = cat_w(t7, t8);
	x3 = R([t9[0]]);
	let t10 = splat(40u32);
	let t11: R<1> = R([vaddq_u32(x3[0], t10[0])]);
	x4 = ia794f45399d118eb(l, lid0, live, x2, t11);
	let t12 = splat(56u32);
	let t13: R<1> = R([vaddq_u32(x3[0], t12[0])]);
	x5 = ia794f45399d118eb(l, lid0, live, x2, t13);
	let t14: R<1> = R([vaddq_u32(x3[0], t10[0])]);
	let t15 = i9b1c3f4b861184ea(l, lid0, live, x2, t14, 4u32);
	let t16 = x0 + splat64(168u64);
	sta_u32(t16, live, t15);
	let t17 = Z1;
	x6 = t17;
	x7 = x4;
	let t18: R<1> = R([vcneq_u32(x5[0], t17[0])]);
	let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
	{
		let t20: R<1> = R([vaddq_u32(x3[0], t12[0])]);
		let t21: R<1>;
		let t22 = bits(&t19);
		if t22.count_ones() <= 2 {
			let t23 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let t24 = core::mem::transmute::<R<1>, [u32; 8]>(t20);
			let mut t25 = [0u32; 8];
			let mut t26 = t22;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j], 8u32);
				t25[j] = t27;
			}
			t21 = core::mem::transmute::<[u32; 8], R<1>>(t25);
		} else {
			t21 = i9b1c3f4b861184ea(l, lid0, t19, x2, t20, 8u32);
		}
		x8 = t21;
		x9 = t17;
		let mut t28 = t19;
		loop {
			let t29: R<1> = R([vcltq_u32(x9[0], x5[0])]);
			let t30: R<1> = R([vandq_u32(t28[0], t29[0])]);
			let mut t31: R<1> = t29;
			if any(&t30) {
				let t32 = splat(8u32);
				let t33: R<1> = R([vmulq_u32(t32[0], x9[0])]);
				let t34: R<1> = R([vaddq_u32(x8[0], t33[0])]);
				let t35: R<1> = R([t34[0]]);
				let t36 = x2 + cat_w(t35, Z1);
				let t37 = lda_u64(t36, t30);
				let t38: R<2>;
				let t39 = bits(&t30);
				if t39.count_ones() <= 2 {
					let t40 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
					let mut t41 = [0u32; 16];
					let mut t42 = t39;
					while t42 != 0 {
						let j = t42.trailing_zeros() as usize;
						t42 &= t42 - 1;
						let t43 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), ((t40[8 + j] as u64) << 32 | t40[j] as u64) as usize as *const u8, 0u32);
						let t44: u64 = t43 as u64;
						t41[j] = t44 as u32;
						t41[8 + j] = (t44 >> 32) as u32;
					}
					t38 = core::mem::transmute::<[u32; 16], R<2>>(t41);
				} else {
					t38 = i0482d33391214f16(l, lid0, t30, x0, 0u32);
				}
				let t45 = lt64s(t37, t38);
				t31 = R([vbslq_u32(t30[0], t45[0], t31[0])]);
			}
			t28 = R([vandq_u32(t28[0], t31[0])]);
			if !any(&t28) { break; }
			let t46 = x9;
			x9 = R([vsubq_u32(x9[0], t28[0])]);
		}
		x10 = x9;
		let mut t47 = t19;
		loop {
			let t48: R<1> = R([vcltq_u32(x10[0], x5[0])]);
			let t49: R<1> = R([vandq_u32(t47[0], t48[0])]);
			let mut t50: R<1> = t48;
			if any(&t49) {
				let t51 = splat(8u32);
				let t52: R<1> = R([vmulq_u32(t51[0], x10[0])]);
				let t53: R<1> = R([vaddq_u32(x8[0], t52[0])]);
				let t54: R<1> = R([t53[0]]);
				let t55 = x2 + cat_w(t54, Z1);
				let t56 = lda_u64(t55, t49);
				let t57: R<2>;
				let t58 = bits(&t49);
				if t58.count_ones() <= 2 {
					let t59 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
					let mut t60 = [0u32; 16];
					let mut t61 = t58;
					while t61 != 0 {
						let j = t61.trailing_zeros() as usize;
						t61 &= t61 - 1;
						let t62 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, 0u32);
						let t63: u64 = t62 as u64;
						t60[j] = t63 as u32;
						t60[8 + j] = (t63 >> 32) as u32;
					}
					t57 = core::mem::transmute::<[u32; 16], R<2>>(t60);
				} else {
					t57 = i0482d33391214f16(l, lid0, t49, x0, 0u32);
				}
				let t64 = eq64(t56, t57);
				t50 = R([vbslq_u32(t49[0], t64[0], t50[0])]);
			}
			t47 = R([vandq_u32(t47[0], t50[0])]);
			if !any(&t47) { break; }
			let t65 = x10;
			x10 = R([vsubq_u32(x10[0], t47[0])]);
		}
		let t66: R<1> = R([vcgtq_u32(x9[0], t17[0])]);
		let mut t67 = Z1;
		let t68: R<1> = R([vandq_u32(t19[0], t66[0])]);
		let t69: R<1> = R([vbicq_u32(t19[0], t66[0])]);
		{
			let t70 = splat(1u32);
			let t71: R<1> = R([vsubq_u32(x9[0], t70[0])]);
			t67 = R([vbslq_u32(t68[0], t71[0], t67[0])]);
		}
		{
			t67 = R([vbslq_u32(t69[0], t17[0], t67[0])]);
		}
		let t72 = splat(64u32);
		let t73: R<1> = R([vmulq_u32(t67[0], t72[0])]);
		x6 = R([vbslq_u32(t19[0], t73[0], x6[0])]);
		let t74: R<1> = R([vmulq_u32(x10[0], t72[0])]);
		let t75: R<1> = R([vcltq_u32(t74[0], x4[0])]);
		let mut t76 = Z1;
		let t77: R<1> = R([vandq_u32(t19[0], t75[0])]);
		let t78: R<1> = R([vbicq_u32(t19[0], t75[0])]);
		{
			let t79: R<1> = R([vmulq_u32(x10[0], t72[0])]);
			t76 = R([vbslq_u32(t77[0], t79[0], t76[0])]);
		}
		{
			t76 = R([vbslq_u32(t78[0], x4[0], t76[0])]);
		}
		x7 = R([vbslq_u32(t19[0], t76[0], x7[0])]);
	}
	let t80 = x1 + splat64(0u64);
	x11 = lda_u32(t80, live);
	let t81 = splat(72u32);
	let t82: R<1> = R([vaddq_u32(x3[0], t81[0])]);
	x12 = ia794f45399d118eb(l, lid0, live, x2, t82);
	let t83: R<1> = R([vcneq_u32(x12[0], t17[0])]);
	let t84 = x0 + splat64(132u64);
	let t85 = lda_u32(t84, live);
	let t86: R<1> = R([vcgeq_u32(t85[0], x11[0])]);
	let t87: R<1> = R([vandq_u32(t83[0], t86[0])]);
	let t88: R<1> = R([vandq_u32(live[0], t87[0])]);
	if any(&t88) {
		x13 = splat64(2685821657736338717u64);
		x14 = 0u32;
		let mut t89 = t88;
		loop {
			let t90 = splat(x14);
			let t91: R<1> = R([vcltq_u32(t90[0], x11[0])]);
			t89 = R([vandq_u32(t89[0], t91[0])]);
			if !any(&t89) { break; }
			let t92: R<2>;
			let t93 = bits(&t89);
			if t93.count_ones() <= 2 {
				let t94 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let mut t95 = [0u32; 16];
				let mut t96 = t93;
				while t96 != 0 {
					let j = t96.trailing_zeros() as usize;
					t96 &= t96 - 1;
					let t97 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), ((t94[8 + j] as u64) << 32 | t94[j] as u64) as usize as *const u8, x14);
					let t98: u64 = t97 as u64;
					t95[j] = t98 as u32;
					t95[8 + j] = (t98 >> 32) as u32;
				}
				t92 = core::mem::transmute::<[u32; 16], R<2>>(t95);
			} else {
				t92 = i0482d33391214f16(l, lid0, t89, x0, x14);
			}
			let t99 = x13 ^ t92;
			let t100 = t99 * splat64(15485907386658061715u64);
			x13 = R(core::array::from_fn(|r| vbslq_u32(t89[0], t100[r], x13[r])));
			let t101: R<1> = R([vandq_u32(t89[0], live[0])]);
			let t102 = x14;
			x14 = x14.wrapping_add(1u32);
		}
		let t103: R<1> = R([vaddq_u32(x3[0], t81[0])]);
		let t104: R<1>;
		let t105 = bits(&t88);
		if t105.count_ones() <= 2 {
			let t106 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let t107 = core::mem::transmute::<R<1>, [u32; 8]>(t103);
			let mut t108 = [0u32; 8];
			let mut t109 = t105;
			while t109 != 0 {
				let j = t109.trailing_zeros() as usize;
				t109 &= t109 - 1;
				let t110 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), ((t106[8 + j] as u64) << 32 | t106[j] as u64) as usize as *const u8, t107[j], 1u32);
				t108[j] = t110;
			}
			t104 = core::mem::transmute::<[u32; 8], R<1>>(t108);
		} else {
			t104 = i9b1c3f4b861184ea(l, lid0, t88, x2, t103, 1u32);
		}
		x15 = t104;
		let t111 = shr64(x13, 56u64 as u32);
		x16 = R([t111[0]]);
		x17 = x7;
		x18 = x6;
		let mut t112 = t88;
		let mut t113 = Z1;
		loop {
			let t114: R<1> = R([vcltq_u32(x18[0], x7[0])]);
			t112 = R([vandq_u32(vbicq_u32(t112[0], t113[0]), t114[0])]);
			if !any(&t112) { break; }
			let t115: R<1> = R([vaddq_u32(x15[0], x18[0])]);
			let t116: R<1> = R([t115[0]]);
			let t117 = x2 + cat_w(t116, Z1);
			let t118 = lda_u8(t117, t112);
			let t119: R<1> = R([vceqq_u32(t118[0], x16[0])]);
			let t120: R<1> = R([vandq_u32(t112[0], t119[0])]);
			let mut t121: R<1> = t119;
			if any(&t120) {
				let t122 = ic819e417fc938f07(l, lid0, t120, x0, x18, x11);
				let t123 = splat(0i32 as u32);
				let t124: R<1> = R([vceqq_u32(t122[0], t123[0])]);
				t121 = R([vbslq_u32(t120[0], t124[0], t121[0])]);
			}
			let t125: R<1> = R([vandq_u32(t112[0], t121[0])]);
			if any(&t125) {
				x17 = R([vbslq_u32(t125[0], x18[0], x17[0])]);
				t113 = R([vorrq_u32(t113[0], t125[0])]);
			}
			let t126: R<1> = R([vbicq_u32(vandq_u32(t112[0], live[0]), t113[0])]);
			let t127 = splat(1u32);
			let t128: R<1> = R([vaddq_u32(x18[0], t127[0])]);
			let t129 = x18;
			x18 = t128;
		}
		x19 = x17;
		let t130: R<1> = R([vcltq_u32(x17[0], x7[0])]);
		let t131: R<1> = R([vandq_u32(t88[0], t130[0])]);
		{
			let t132 = splat(1u32);
			let t133: R<1> = R([vaddq_u32(x17[0], t132[0])]);
			x19 = R([vbslq_u32(t131[0], t133[0], x19[0])]);
			let mut t134 = t131;
			loop {
				let t135 = bits(&t134);
				if t135.count_ones() <= 2 {
					let mut t136 = t135;
					while t136 != 0 {
						let j = t136.trailing_zeros() as usize;
						t136 &= t136 - 1;
						let t137 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
						let mut x2_j: *const u8 = ((t137[8 + j] as u64) << 32 | t137[j] as u64) as usize as *const u8;
						let t138 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let mut x7_j: u32 = t138[j];
						let t139 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
						let mut x15_j: u32 = t139[j];
						let t140 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
						let mut x16_j: u32 = t140[j];
						let t141 = core::mem::transmute::<R<1>, [u32; 8]>(x19);
						let mut x19_j: u32 = t141[j];
						loop {
							let mut t142: bool = x19_j < x7_j;
							if t142 {
								t142 = ((x2_j.wrapping_add((x15_j.wrapping_add(x19_j) as u64) as usize) as *const u8).read_unaligned() as u32) == x16_j;
							}
							if !t142 { break; }
							let t143 = x19_j;
							x19_j = x19_j.wrapping_add(1u32);
						}
						let mut t144 = words1(x19);
						t144[j] = x19_j as u32;
						x19 = regs1(t144);
					}
					break;
				}
				let t145: R<1> = R([vcltq_u32(x19[0], x7[0])]);
				let t146: R<1> = R([vaddq_u32(x15[0], x19[0])]);
				let t147: R<1> = R([t146[0]]);
				let t148 = x2 + cat_w(t147, Z1);
				let t149 = lda_u8(t148, t134);
				let t150: R<1> = R([vceqq_u32(t149[0], x16[0])]);
				let t151: R<1> = R([vandq_u32(t145[0], t150[0])]);
				t134 = R([vandq_u32(t134[0], t151[0])]);
				if !any(&t134) { break; }
				let t152 = x19;
				x19 = R([vsubq_u32(x19[0], t134[0])]);
			}
			let mut t153 = t131;
			loop {
				let t154: R<1> = R([vaddq_u32(x17[0], t132[0])]);
				let t155: R<1> = R([vcgtq_u32(x19[0], t154[0])]);
				let t156: R<1> = R([vandq_u32(t153[0], t155[0])]);
				let mut t157: R<1> = t155;
				if any(&t156) {
					let t158: R<1> = R([vsubq_u32(x19[0], t132[0])]);
					let t159 = ic819e417fc938f07(l, lid0, t156, x0, t158, x11);
					let t160 = splat(0i32 as u32);
					let t161: R<1> = R([vcneq_u32(t159[0], t160[0])]);
					t157 = R([vbslq_u32(t156[0], t161[0], t157[0])]);
				}
				t153 = R([vandq_u32(t153[0], t157[0])]);
				if !any(&t153) { break; }
				let t162 = x19;
				x19 = R([vaddq_u32(x19[0], t153[0])]);
			}
		}
		let t163 = x0 + splat64(156u64);
		sta_u32(t163, t88, x17);
		let t164 = x0 + splat64(160u64);
		sta_u32(t164, t88, x19);
		live = R([vbicq_u32(live[0], t88[0])]);
	}
	if any(&live) {
		let mut t165 = live;
		loop {
			let t166: R<1> = R([vcltq_u32(x6[0], x7[0])]);
			t165 = R([vandq_u32(t165[0], t166[0])]);
			if !any(&t165) { break; }
			let t167: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x20 = R([vshlq_u32(t167[0], vdupq_n_s32(-1))]);
			let t168 = x0 + splat64(132u64);
			let t169 = lda_u32(t168, t165);
			let t170 = ic819e417fc938f07(l, lid0, t165, x0, x20, t169);
			let t171 = splat(0i32 as u32);
			let t172: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t170[0]), vreinterpretq_s32_u32(t171[0]))]);
			let t173: R<1> = R([vandq_u32(t165[0], t172[0])]);
			{
				let t174 = splat(1u32);
				let t175: R<1> = R([vaddq_u32(x20[0], t174[0])]);
				x6 = R([vbslq_u32(t173[0], t175[0], x6[0])]);
			}
			let t176: R<1> = R([vbicq_u32(t165[0], t172[0])]);
			{
				x7 = R([vbslq_u32(t176[0], x20[0], x7[0])]);
			}
		}
		x21 = x6;
		let mut t177 = live;
		loop {
			let t178: R<1> = R([vcltq_u32(x21[0], x4[0])]);
			let t179: R<1> = R([vandq_u32(t177[0], t178[0])]);
			let mut t180: R<1> = t178;
			if any(&t179) {
				let t181 = x0 + splat64(132u64);
				let t182 = lda_u32(t181, t179);
				let t183 = ic819e417fc938f07(l, lid0, t179, x0, x21, t182);
				let t184 = splat(0i32 as u32);
				let t185: R<1> = R([vceqq_u32(t183[0], t184[0])]);
				t180 = R([vbslq_u32(t179[0], t185[0], t180[0])]);
			}
			t177 = R([vandq_u32(t177[0], t180[0])]);
			if !any(&t177) { break; }
			let t186 = x21;
			x21 = R([vsubq_u32(x21[0], t177[0])]);
		}
		let t187 = x0 + splat64(156u64);
		sta_u32(t187, live, x6);
		let t188 = x0 + splat64(160u64);
		sta_u32(t188, live, x21);
	}
}

/// `state_owner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d7d5c5c7e3eed44(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4_44: u32 = 0;
	let mut x4_48: u32 = 0;
	let mut x4_52: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = x1;
	't0: loop {
		if !(x3 != 4294967295u32) { break; }
		let t1 = iccf92246b536d40a(l, lid0, live, x0, x3);
		x4_44 = (t1.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
		x4_48 = (t1.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
		x4_52 = (t1.as_ptr().wrapping_add(52) as *const u32).read_unaligned();
		if ((x2) >= (x4_44)) {
			let t2: u32;
			if ((x2) < (x4_48)) {
				t2 = x3;
			} else {
				t2 = 4294967295u32;
			}
			res = t2;
			return res;
		}
		x3 = x4_52;
	}
	res = 4294967295u32;
	return res;
}

/// `kept_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9dd17b204f2b3d44(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<2>, x5: R<1>, x6: *const u8, x7: R<1>, x8: *const u8, x9: R<1>, x10: u32) -> R<1> {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x12, mut x13] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat(a0);
	let t2 = iaf1bfe97c0d8c77c(l, lid0, live, t0, t1, x2, x4);
	x12 = Z1;
	x13 = i76542f9f7af866e6(l, lid0, live, t2.as_ptr() as *const u8, 0u32);
	let mut t3 = live;
	loop {
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vcneq_u32(x13[0], t4[0])]);
		t3 = R([vandq_u32(t3[0], t5[0])]);
		if !any(&t3) { break; }
		let mut t6 = Z1;
		let t7 = i7e300b3693a53b33(l, lid0, t3, arg0, x1, x13);
		let t8: R<1> = R([vmvnq_u32(t7[0])]);
		let t9: R<1> = R([vandq_u32(t3[0], t8[0])]);
		if any(&t9) {
			t6 = R([vorrq_u32(t6[0], t9[0])]);
		}
		let t10: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t6[0])]);
		if any(&t10) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x14 = 0u32;
				loop {
					if !(x14 < x3) { break; }
					let t11: R<1> = R([vaddq_u32(x7[0], x12[0])]);
					let t12 = splat64(arg0 as usize as u64);
					let t13 = splat(x14);
					let t14 = iec7d8b25d6ee4b51(l, lid0, t10, t12, t1, x13, t13);
					let t15 = bits(&t10);
					if t15.count_ones() <= 2 {
						let t16 = core::mem::transmute::<R<1>, [u32; 8]>(t11);
						let t17 = core::mem::transmute::<R<2>, [u32; 16]>(t14);
						let mut t18 = t15;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t16[j], x14, ((t17[8 + j] as u64) << 32 | t17[j] as u64) as i64);
						}
					} else {
						let t19 = splat64(x6 as usize as u64);
						if2cccd7e64f25353(l, lid0, t10, t19, t11, x14, t14);
					}
					let t20 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t21: R<1> = R([vaddq_u32(x7[0], x12[0])]);
				let t22 = splat64(x6 as usize as u64);
				i7180a5603ce6cfe3(l, lid0, t10, t22, t21, x5);
			}
			let t23 = splat(x10);
			let t24: R<1> = R([vceqq_u32(x5[0], t23[0])]);
			let t25: R<1> = R([vandq_u32(vdupq_n_u32(if x8 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t24[0])]);
			let t26: R<1> = R([vandq_u32(t25[0], t10[0])]);
			if any(&t26) {
				let t27: R<1> = R([vaddq_u32(x9[0], x12[0])]);
				let t28 = bits(&t10);
				if t28.count_ones() <= 2 {
					let t29 = core::mem::transmute::<R<1>, [u32; 8]>(t27);
					let t30 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
					let mut t31 = t28;
					while t31 != 0 {
						let j = t31.trailing_zeros() as usize;
						t31 &= t31 - 1;
						i80ebbc824f838156(l, lid0, splat(u32::MAX), x8, t29[j], ((t30[8 + j] as u64) << 32 | t30[j] as u64) as i64);
					}
				} else {
					idd78f41517331159(l, lid0, t10, x8, t27, x4);
				}
			}
			let t32 = x12;
			x12 = R([vsubq_u32(x12[0], t10[0])]);
		}
		let t33: R<1> = R([vandq_u32(t3[0], live[0])]);
		let t34 = i76542f9f7af866e6(l, lid0, t33, t2.as_ptr() as *const u8, 0u32);
		x13 = R([vbslq_u32(t33[0], t34[0], x13[0])]);
	}
	res = x12;
	return res;
}

/// `ow_same`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e6c931d04aff286(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<2>, x4: R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x5);
		let t2: R<1> = R([vcltq_u32(t1[0], x4[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = x3 + splat64((x5 as u64).wrapping_mul(4u64));
		let t4 = lda_u32(t3, t0);
		let t5 = i3ffa2bb7ab8ecc95(l, lid0, t0, x0b, x0i, x1, t4);
		let t6 = x3 + splat64((x5 as u64).wrapping_mul(4u64));
		let t7 = lda_u32(t6, t0);
		let t8 = i3ffa2bb7ab8ecc95(l, lid0, t0, x0b, x0i, x2, t7);
		let t9 = ne64(t5, t8);
		let t10: R<1> = R([vandq_u32(t0[0], t9[0])]);
		{
			let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t10[0], t11[0], res[0])]);
			live = R([vbicq_u32(live[0], t10[0])]);
		}
		let t12: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t13 = x5;
		x5 = x5.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t14[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `one_chunk`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e8c38cba9212e07(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 0u32;
	loop {
		let t0: u32;
		if ((x0) > (1u32)) {
			t0 = x0;
		} else {
			t0 = 1u32;
		}
		if !(1u32.wrapping_shl(x1 as u32) < t0) { break; }
		let t1 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	let t2: u32;
	if (((x1).wrapping_add(2u32)) > (4u32)) {
		t2 = x1.wrapping_add(2u32);
	} else {
		t2 = 4u32;
	}
	res = t2;
	return res;
}

/// `packed_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9eed04bc3e56aedf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: i64 = 0;
	let mut x5: i64 = 0;
	let mut x6: u32 = 0;
	let mut x7: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x3 = ic9c37b461257cb30(l, lid0, live, x0, x2);
	if (((x3.wrapping_add(4usize) as *const u32).read_unaligned()) == (0u32)) {
		res = iba4b1aab4d86ce52(l, lid0, live, x3, x1);
		return res;
	}
	let t0 = ic9c37b461257cb30(l, lid0, live, x0, 0u32);
	x4 = iba4b1aab4d86ce52(l, lid0, live, t0, x1);
	x5 = i69b7e33750a67faf(l, lid0, live, x3.wrapping_add(8usize), x1);
	x6 = (x3.wrapping_add(0usize) as *const u32).read_unaligned();
	if ((x6) == (0u32)) {
		res = x5.wrapping_add(x4);
		return res;
	}
	let t1 = i69b7e33750a67faf(l, lid0, live, x3.wrapping_add(72usize), x1);
	x7 = t1.wrapping_add(x4 & 1i64.wrapping_shl((x6 as i64) as u32).wrapping_sub(1i64));
	res = ((x5.wrapping_add(x4.wrapping_shr((x6 as i64) as u32)) as u64).wrapping_shl((x6 as u64) as u32) | (x7 as u64)) as i64;
	return res;
}

/// `sk_sign`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ef947b75eb11bf3(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	let t0: i32;
	if ((((x0) & (1u64))) == (0u64)) {
		t0 = 1i32;
	} else {
		t0 = -1i32;
	}
	res = t0;
	return res;
}

/// `row_is`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f4a00b5f101dfef(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x5 = Z1;
	let mut live = k;
	let mut res = Z1;
	x4 = 0u32;
	x5 = i19ec44f86206fddd(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2: R<1> = R([vcltq_u32(t1[0], x5[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = splat(x4);
		let t4 = ie6dfbb56dc12d7be(l, lid0, t0, x1b, x1i, x2, t3);
		let t5 = splat(x4);
		let t6 = i218fe4c6db533ea3(l, lid0, t0, x0b, x0i, x3, t5);
		let t7 = ne64(t4, t6);
		let t8: R<1> = R([vandq_u32(t0[0], t7[0])]);
		{
			let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t8[0], t9[0], res[0])]);
			live = R([vbicq_u32(live[0], t8[0])]);
		}
		let t10: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t11 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t12 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t12[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ic_data`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f64ced9b7cb9384(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	let t0 = idbd574e8f70b9cd0(l, lid0, live, x0, 48u32, 8u32);
	res = x0.wrapping_add((t0 as u64) as usize);
	return res;
}

/// `probe_of_key`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f821c9e0220912e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>, x3: R<1>, x4: R<1>) -> [[u8; 184]; 8] {
	let mut x5: u64 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 184]; 8] = [[0u8; 184]; 8];
	x5 = 0u64;
	x6 = 0u32;
	loop {
		let t0 = splat(x6);
		let t1: R<1> = R([vcltq_u32(t0[0], x4[0])]);
		let t2: R<1> = R([vandq_u32(t1[0], live[0])]);
		if !any(&t2) { break; }
		x5 = x5 | (x6 as u64).wrapping_shl((4u32.wrapping_mul(x6) as u64) as u32);
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t4 = splat64(x5);
	let t5 = if54aa8cdba571914(l, lid0, live, x0, x1, x2, x3, t4, x4);
	for j in 0..8 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)) as *const [u8; 184]).read_unaligned(); } }
	return res;
}

/// `k0_atom`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f8a216f473c6249(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>, x4: R<2>, x5: R<1>, x6: &mut R<1>) -> R<1> {
	let [mut x8, mut x9] = [Z1; 2];
	let mut x7 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		x8 = ibfe3dd6f31930ba6(l, lid0, t0, &mut (*x0), x5, &mut x7, &mut (*x6));
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x8[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(t0[0], t2[0])]);
		{
			res = R([vbslq_u32(t3[0], x8[0], res[0])]);
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		t0 = R([vandq_u32(t0[0], live[0])]);
		if any(&t0) {
			let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			t0 = R([vandq_u32(t0[0], t4[0])]);
		}
		if !any(&t0) { break; }
	}
	if any(&live) {
		let t5 = sx64(x3);
		let t6 = cat_w(lo(x2), Z1);
		i92e0c9e468d6c446(l, lid0, live, x1b, x1i, 1u32, (*x0)[21], t6, t5, (-1i32) as i64, x4, x7);
		x9 = i3ee1ea622b494770(l, lid0, live, &mut (*x0), x5, 30u32);
		let t7 = splat(4294967295u32);
		let t8: R<1> = R([vceqq_u32(x9[0], t7[0])]);
		let mut t9 = Z1;
		let t10: R<1> = R([vandq_u32(live[0], t8[0])]);
		let t11: R<1> = R([vbicq_u32(live[0], t8[0])]);
		{
			t9 = R([vbslq_u32(t10[0], t7[0], t9[0])]);
		}
		if any(&t11) {
			let t12 = icbbfdada59c40a42(l, lid0, t11, &mut (*x0), x1b, x1i, x2, x3, x9, &mut (*x6));
			t9 = R([vbslq_u32(t11[0], t12[0], t9[0])]);
		}
		res = R([vbslq_u32(live[0], t9[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rr_view`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ff34fe92a98e1b5(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2b: *const u8, x2i: u32) {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6, mut x8] = [Z1; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(36u64);
	x3 = lda_u8(t0, live);
	let t1 = x0 + splat64(37u64);
	x4 = lda_u8(t1, live);
	let t2 = x0 + splat64(38u64);
	x5 = lda_u8(t2, live);
	let t3: R<1> = R([vshlq_u32(x4[0], vdupq_n_s32((4u32 & 31) as i32))]);
	let t4: R<1> = R([vorrq_u32(x3[0], t3[0])]);
	let t5: R<1> = R([vshlq_u32(x5[0], vdupq_n_s32((8u32 & 31) as i32))]);
	let t6: R<1> = R([vorrq_u32(t4[0], t5[0])]);
	let t7 = x0 + splat64(10u64);
	let t8 = lda_u8(t7, live);
	let t9: R<1> = R([vshlq_u32(t8[0], vdupq_n_s32((12u32 & 31) as i32))]);
	x6 = R([vorrq_u32(t6[0], t9[0])]);
	x7 = 0u32;
	loop {
		if !(x7 < 4u32) { break; }
		let t10 = x0 + splat64(32u32.wrapping_add(x7) as u64);
		let t11 = lda_u8(t10, live);
		let t12: R<1> = R([vshlq_u32(t11[0], vdupq_n_s32((16u32.wrapping_add(4u32.wrapping_mul(x7)) & 31) as i32))]);
		x6 = R([vorrq_u32(x6[0], t12[0])]);
		let t13 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x8 = i0802e85d949ee57f(l, lid0, live, x0, 84u64);
	x9 = 0u32;
	loop {
		if !(x9 < 34u32) { break; }
		let t14 = Z1;
		let t15 = iota(x2i);
		let t16 = words1(t15);
		stj_u32(live, t14, |j| (x2b.wrapping_add((x9 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t16[j] as usize * 168));
		let t17 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t18 = i0802e85d949ee57f(l, lid0, live, x0, 24u64);
	let t19 = iota(x2i);
	let t20 = words1(t19);
	stj_u32(live, t18, |j| (x2b.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u8).add(t20[j] as usize * 168));
	let t21 = splat(16u32);
	let t22 = words1(t19);
	stj_u32(live, t21, |j| (x2b.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *mut u8).add(t22[j] as usize * 168));
	let t23 = words1(t19);
	stj_u32(live, x6, |j| (x2b.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *mut u8).add(t23[j] as usize * 168));
	let t24 = i0802e85d949ee57f(l, lid0, live, x0, 44u64);
	let t25 = words1(t19);
	stj_u32(live, t24, |j| (x2b.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *mut u8).add(t25[j] as usize * 168));
	let t26 = splat(1u32);
	let t27 = words1(t19);
	stj_u32(live, t26, |j| (x2b.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *mut u8).add(t27[j] as usize * 168));
	let t28: R<1> = R([vaddq_u32(t26[0], x3[0])]);
	let t29 = words1(t19);
	stj_u32(live, t28, |j| (x2b.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *mut u8).add(t29[j] as usize * 168));
	let t30: R<1> = R([vaddq_u32(t26[0], x3[0])]);
	let t31: R<1> = R([vaddq_u32(t30[0], x4[0])]);
	let t32 = words1(t19);
	stj_u32(live, t31, |j| (x2b.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *mut u8).add(t32[j] as usize * 168));
	let t33: R<1> = R([vaddq_u32(t26[0], x3[0])]);
	let t34: R<1> = R([vaddq_u32(t33[0], x4[0])]);
	let t35: R<1> = R([vaddq_u32(t34[0], x5[0])]);
	let t36 = words1(t19);
	stj_u32(live, t35, |j| (x2b.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *mut u8).add(t36[j] as usize * 168));
	let t37 = i0802e85d949ee57f(l, lid0, live, x0, 40u64);
	let t38 = words1(t19);
	stj_u32(live, t37, |j| (x2b.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *mut u8).add(t38[j] as usize * 168));
	x10 = 0u32;
	loop {
		if !(x10 < 8u32) { break; }
		let t39 = i0802e85d949ee57f(l, lid0, live, x0, 48u32.wrapping_add(4u32.wrapping_mul(x10)) as u64);
		let t40 = words1(t19);
		stj_u32(live, t39, |j| (x2b.wrapping_add((11u32.wrapping_add(x10) as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t40[j] as usize * 168));
		let t41 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	let t42 = splat(255u32);
	let t43 = words1(t19);
	stj_u32(live, t42, |j| (x2b.wrapping_add(19u64.wrapping_mul(4u64) as usize) as *mut u8).add(t43[j] as usize * 168));
	let t44 = splat(14641u32);
	let t45 = words1(t19);
	stj_u32(live, t44, |j| (x2b.wrapping_add(20u64.wrapping_mul(4u64) as usize) as *mut u8).add(t45[j] as usize * 168));
	let t46 = i0802e85d949ee57f(l, lid0, live, x0, 16u64);
	let t47 = words1(t19);
	stj_u32(live, t46, |j| (x2b.wrapping_add(23u64.wrapping_mul(4u64) as usize) as *mut u8).add(t47[j] as usize * 168));
	let t48 = i0802e85d949ee57f(l, lid0, live, x0, 80u64);
	let t49 = words1(t19);
	stj_u32(live, t48, |j| (x2b.wrapping_add(24u64.wrapping_mul(4u64) as usize) as *mut u8).add(t49[j] as usize * 168));
	let t50 = i0802e85d949ee57f(l, lid0, live, x0, 12u64);
	let t51: R<1> = R([vaddq_u32(t50[0], t26[0])]);
	let t52 = words1(t19);
	stj_u32(live, t51, |j| (x2b.wrapping_add(25u64.wrapping_mul(4u64) as usize) as *mut u8).add(t52[j] as usize * 168));
	let t53: R<1> = R([x8[0]]);
	let t54 = lt64(cat_w(t53, Z1), x1);
	let mut t55 = Z1;
	let t56: R<1> = R([vandq_u32(live[0], t54[0])]);
	let t57: R<1> = R([vbicq_u32(live[0], t54[0])]);
	{
		let t58 = splat(7u32);
		let t59: R<1> = R([vaddq_u32(x8[0], t58[0])]);
		let t60: R<1> = R([vshlq_u32(t59[0], vdupq_n_s32(-3))]);
		let t61 = splat(8u32);
		let t62: R<1> = R([vmulq_u32(t60[0], t61[0])]);
		t55 = R([vbslq_u32(t56[0], t62[0], t55[0])]);
	}
	{
		let t63 = Z1;
		t55 = R([vbslq_u32(t57[0], t63[0], t55[0])]);
	}
	let t64 = words1(t19);
	stj_u32(live, t55, |j| (x2b.wrapping_add(30u64.wrapping_mul(4u64) as usize) as *mut u8).add(t64[j] as usize * 168));
}

/// `text_ascii`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ff7f83863c5fd9d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = i5a8e63d4f8652547(l, lid0, live, x1.wrapping_add(x3), x2);
	x5 = x1;
	't0: loop {
		if !(x5 < x4) { break; }
		if (((((x0.wrapping_add(((x5) as u64) as usize) as *const u8).read_unaligned()) as u32)) >= (128u32)) {
			res = 4294967295u32;
			return res;
		}
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `sk_group_steps`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia01531419c4b9ef8(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: *const u8, x3: u32, mut x4: R<1>, x5: u32, x6: u32, arg8: *const u8) -> R<1> {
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
		let t16 = i3623d47dbc186c85(l, lid0, t13, x5, x6, arg8);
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
				let t29 = core::mem::transmute::<R<1>, [u32; 8]>(t26);
				let mut t30 = [0u32; 8];
				let mut t31 = t28;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = ib74f182592f6f703(l, lid0, splat(u32::MAX), (t29[j] as usize).wrapping_mul(1) as u64);
					t30[j] = t32;
				}
				t27 = core::mem::transmute::<[u32; 8], R<1>>(t30);
			} else {
				let t33 = cat_w(lo(t26), Z1);
				t27 = ibbee39a3eaa4acd2(l, lid0, t23, t33);
			}
			let t34: R<1>;
			let t35 = bits(&t23);
			if t35.count_ones() <= 2 {
				let t36 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
				let mut t37 = [0u32; 8];
				let mut t38 = t35;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = ib74f182592f6f703(l, lid0, splat(u32::MAX), (t36[j] as usize).wrapping_mul(1) as u64);
					t37[j] = t39;
				}
				t34 = core::mem::transmute::<[u32; 8], R<1>>(t37);
			} else {
				let t40 = cat_w(lo(x11), Z1);
				t34 = ibbee39a3eaa4acd2(l, lid0, t23, t40);
			}
			let t41: R<1> = R([vaddq_u32(t27[0], t34[0])]);
			t24 = R([vbslq_u32(t23[0], t41[0], t24[0])]);
		}
		{
			t24 = R([vbslq_u32(t25[0], t0[0], t24[0])]);
		}
		let t42 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), t24, x5, x6, arg8);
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
				let t51 = core::mem::transmute::<R<1>, [u32; 8]>(t47);
				let t52 = core::mem::transmute::<R<1>, [u32; 8]>(t48);
				let mut t53 = [0u32; 8];
				let mut t54 = t50;
				while t54 != 0 {
					let j = t54.trailing_zeros() as usize;
					t54 &= t54 - 1;
					let t55 = ic5de1b2bef998174(l, lid0, x2, t51[j], (t52[j] as usize).wrapping_mul(1) as u64);
					t53[j] = t55;
				}
				t49 = core::mem::transmute::<[u32; 8], R<1>>(t53);
			} else {
				let t56 = cat_w(lo(t48), Z1);
				t49 = iea1ff49f07fdfdc2(l, lid0, t44, x2, t47, t56);
			}
			let t57: R<1>;
			let t58 = bits(&t44);
			if t58.count_ones() <= 2 {
				let t59 = core::mem::transmute::<R<1>, [u32; 8]>(t49);
				let t60 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
				let mut t61 = [0u32; 8];
				let mut t62 = t58;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63 = ic5de1b2bef998174(l, lid0, x2, t59[j], (t60[j] as usize).wrapping_mul(1) as u64);
					t61[j] = t63;
				}
				t57 = core::mem::transmute::<[u32; 8], R<1>>(t61);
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

/// `enc_raw`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0335f3e23d43ac0(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b as *const u8, t1, 32);
	let t3 = Z1;
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		let t6 = ix_on(t5, t0);
		let t7 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t6, 32);
		let t8: R<1> = R([vaddq_u32(t7[0], x2[0])]);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t9, 32);
		let t11 = i7c8e829337d31e9c(l, lid0, t5, x0b, x0i, t8, t10);
		res = R(core::array::from_fn(|r| vbslq_u32(t5[0], t11[r], res[r])));
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t12 = ix_on(live, t0);
		let t13 = ld_u32(x1b as *const u8, t12, 32);
		let t14 = splat(1u32);
		let t15: R<1> = R([vceqq_u32(t13[0], t14[0])]);
		let t16: R<1> = R([vandq_u32(live[0], t15[0])]);
		if any(&t16) {
			let t17 = ix_on(t16, t0);
			let t18 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t17, 32);
			let t19: R<1>;
			let t20 = bits(&t16);
			if t20.count_ones() <= 2 {
				let t21 = core::mem::transmute::<R<1>, [u32; 8]>(t18);
				let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t23 = [0u32; 8];
				let mut t24 = t20;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = idf0e54a19bd5efd7(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)), t21[j], t22[j]);
					t23[j] = t25;
				}
				t19 = core::mem::transmute::<[u32; 8], R<1>>(t23);
			} else {
				t19 = i15d30632f339c270(l, lid0, t16, x0b, x0i, t18, x2);
			}
			let t26 = iota(x0i);
			let t27 = ix_on(t16, t26);
			let t28 = ld_u64(x0b.wrapping_add(32u64 as usize).wrapping_add(16u64 as usize) as *const u8, t27, 184);
			let t29 = ix_on(t16, t0);
			let t30 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t29, 32);
			let t31: R<1>;
			let t32 = bits(&t16);
			if t32.count_ones() <= 2 {
				let t33 = core::mem::transmute::<R<2>, [u32; 16]>(t28);
				let t34 = core::mem::transmute::<R<1>, [u32; 8]>(t30);
				let mut t35 = [0u32; 8];
				let mut t36 = t32;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = i45ced1c6e7bab206(l, lid0, splat(u32::MAX), ((t33[8 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8, t34[j]);
					t35[j] = t37;
				}
				t31 = core::mem::transmute::<[u32; 8], R<1>>(t35);
			} else {
				t31 = i501176d0a0a78123(l, lid0, t16, t28, t30);
			}
			let t38 = i7c8e829337d31e9c(l, lid0, t16, x0b, x0i, t19, t31);
			res = R(core::array::from_fn(|r| vbslq_u32(t16[0], t38[r], res[r])));
			live = R([vbicq_u32(live[0], t16[0])]);
		}
		if any(&live) {
			let t39 = ix_on(live, t0);
			let t40 = ld_u32(x1b as *const u8, t39, 32);
			let t41 = splat(2u32);
			let t42: R<1> = R([vceqq_u32(t40[0], t41[0])]);
			let t43: R<1> = R([vandq_u32(live[0], t42[0])]);
			if any(&t43) {
				let t44 = ix_on(t43, t0);
				let t45 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t44, 32);
				let t46: R<1>;
				let t47 = bits(&t43);
				if t47.count_ones() <= 2 {
					let t48 = core::mem::transmute::<R<1>, [u32; 8]>(t45);
					let t49 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t50 = [0u32; 8];
					let mut t51 = t47;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52 = idf0e54a19bd5efd7(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)), t48[j], t49[j]);
						t50[j] = t52;
					}
					t46 = core::mem::transmute::<[u32; 8], R<1>>(t50);
				} else {
					t46 = i15d30632f339c270(l, lid0, t43, x0b, x0i, t45, x2);
				}
				let t53 = cat_w(lo(t46), Z1);
				res = R(core::array::from_fn(|r| vbslq_u32(t43[0], t53[r], res[r])));
				live = R([vbicq_u32(live[0], t43[0])]);
			}
			if any(&live) {
				let t54 = ix_on(live, t0);
				let t55 = ld_u32(x1b as *const u8, t54, 32);
				let t56 = splat(3u32);
				let t57: R<1> = R([vceqq_u32(t55[0], t56[0])]);
				let t58: R<1> = R([vandq_u32(live[0], t57[0])]);
				if any(&t58) {
					let t59 = iota(x0i);
					let t60 = ix_on(t58, t59);
					let t61 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t60, 184);
					let t62 = ix_on(t58, t59);
					let t63 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(56u64 as usize) as *const u8, t62, 184);
					let t64 = ix_on(t58, t0);
					let t65 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t64, 32);
					let t66 = ix_on(t58, t59);
					let t67 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(64u64 as usize) as *const u8, t66, 184);
					let t68: R<1> = R([vmulq_u32(t65[0], t67[0])]);
					let t69: R<1> = R([vaddq_u32(t68[0], x2[0])]);
					let t70 = splat(8u32);
					let t71: R<1> = R([vmulq_u32(t70[0], t69[0])]);
					let t72: R<1> = R([vaddq_u32(t63[0], t71[0])]);
					let t73: R<1> = R([t72[0]]);
					let t74 = t61 + cat_w(t73, Z1);
					let t75 = lda_u64(t74, t58);
					res = R(core::array::from_fn(|r| vbslq_u32(t58[0], t75[r], res[r])));
					live = R([vbicq_u32(live[0], t58[0])]);
				}
				if any(&live) {
					let t76 = iota(x0i);
					let t77 = ix_on(live, t76);
					let t78 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t77, 184);
					let t79 = ix_on(live, t76);
					let t80 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(52u64 as usize) as *const u8, t79, 184);
					let t81 = ix_on(live, t0);
					let t82 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t81, 32);
					let t83 = ix_on(live, t76);
					let t84 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(64u64 as usize) as *const u8, t83, 184);
					let t85: R<1> = R([vaddq_u32(t84[0], t14[0])]);
					let t86: R<1> = R([vmulq_u32(t82[0], t85[0])]);
					let t87: R<1> = R([vaddq_u32(t86[0], x2[0])]);
					let t88 = splat(4u32);
					let t89: R<1> = R([vmulq_u32(t88[0], t87[0])]);
					let t90: R<1> = R([vaddq_u32(t80[0], t89[0])]);
					let t91: R<1> = R([t90[0]]);
					let t92 = t78 + cat_w(t91, Z1);
					let t93 = lda_u32(t92, live);
					let t94 = cat_w(lo(t93), Z1);
					res = R(core::array::from_fn(|r| vbslq_u32(live[0], t94[r], res[r])));
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `merge_sketch_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia07175662836e525(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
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

/// `i128_lt`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia093cc804de6ba16(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 16);
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t4, 88);
	let t6 = lt64s(t2, t5);
	let t7 = ix_on(live, t0);
	let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 16);
	let t9 = ix_on(live, t3);
	let t10 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t9, 88);
	let t11 = eq64(t8, t10);
	let t12 = ix_on(live, t0);
	let t13 = ld_u64(x0b as *const u8, t12, 16);
	let t14 = ix_on(live, t3);
	let t15 = ld_u64(x1b as *const u8, t14, 88);
	let t16 = lt64(t13, t15);
	let t17: R<1> = R([vandq_u32(t11[0], t16[0])]);
	res = R([vorrq_u32(t6[0], t17[0])]);
	return res;
}

/// `by_pos`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia09bbbf3a58217a3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32) -> R<1> {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1: R<1> = R([vaddq_u32(t0[0], x1[0])]);
	let t2 = iota(x2.wrapping_add(a0));
	res = i19643f5bde274112(l, lid0, live, x0, t1, t2);
	return res;
}

/// `phase_stats`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia10fb468e451b7fb(l: &Launch, lid0: u32, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: u32, x4: u32, x5: u32, arg8_x6: *const u8) {
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x15] = [Z1; 7];
	let [mut x13, mut x14, mut x16] = [Z2; 3];
	let mut live = splat(u32::MAX);
	let t0 = Z1;
	x7 = t0;
	x8 = splat(x3);
	let mut t1 = live;
	loop {
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut x7_j: u32 = t4[j];
				let t5 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
				let mut x8_j: u32 = t5[j];
				loop {
					if !(x8_j >= ((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(112)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x7_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned().wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(112)) as usize as u64) as u64).wrapping_add(24u64).wrapping_add((x7_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned())) { break; }
					x8_j = x8_j.wrapping_sub(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(112)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x7_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned().wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(112)) as usize as u64) as u64).wrapping_add(24u64).wrapping_add((x7_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()));
					let t6 = x7_j;
					x7_j = x7_j.wrapping_add(1u32);
				}
				let mut t7 = words1(x7);
				t7[j] = x7_j as u32;
				x7 = regs1(t7);
				let mut t8 = words1(x8);
				t8[j] = x8_j as u32;
				x8 = regs1(t8);
			}
			break;
		}
		let t9 = iota(x2i);
		let t10: R<1> = R([vmulq_u32(t9[0], vdupq_n_u32(112))]);
		let t11: R<1> = R([vmulhiq_u32(t9[0], vdupq_n_u32(112))]);
		let t12 = cat_w(lo(t10), lo(t11));
		let t13 = splat64(x2b.wrapping_add(12u64 as usize) as usize as u64) + t12;
		let t14 = cat_w(lo(t13), hi(t13));
		let t15: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t16: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t17 = cat_w(t15, t16);
		let t18 = t14 + t17;
		let t19 = lda_u32(t18, t1);
		let t20: R<1> = R([vmulq_u32(t9[0], vdupq_n_u32(112))]);
		let t21: R<1> = R([vmulhiq_u32(t9[0], vdupq_n_u32(112))]);
		let t22 = cat_w(lo(t20), lo(t21));
		let t23 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t22;
		let t24 = cat_w(lo(t23), hi(t23));
		let t25: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t26: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t27 = cat_w(t25, t26);
		let t28 = t24 + t27;
		let t29 = lda_u32(t28, t1);
		let t30: R<1> = R([vmulq_u32(t19[0], t29[0])]);
		let t31: R<1> = R([vcgeq_u32(x8[0], t30[0])]);
		t1 = R([vandq_u32(t1[0], t31[0])]);
		if !any(&t1) { break; }
		let t32: R<1> = R([vmulq_u32(t9[0], vdupq_n_u32(112))]);
		let t33: R<1> = R([vmulhiq_u32(t9[0], vdupq_n_u32(112))]);
		let t34 = cat_w(lo(t32), lo(t33));
		let t35 = splat64(x2b.wrapping_add(12u64 as usize) as usize as u64) + t34;
		let t36 = cat_w(lo(t35), hi(t35));
		let t37: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t38: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t39 = cat_w(t37, t38);
		let t40 = t36 + t39;
		let t41 = lda_u32(t40, t1);
		let t42: R<1> = R([vmulq_u32(t9[0], vdupq_n_u32(112))]);
		let t43: R<1> = R([vmulhiq_u32(t9[0], vdupq_n_u32(112))]);
		let t44 = cat_w(lo(t42), lo(t43));
		let t45 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t44;
		let t46 = cat_w(lo(t45), hi(t45));
		let t47: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t48: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t49 = cat_w(t47, t48);
		let t50 = t46 + t49;
		let t51 = lda_u32(t50, t1);
		let t52: R<1> = R([vmulq_u32(t41[0], t51[0])]);
		let t53: R<1> = R([vsubq_u32(x8[0], t52[0])]);
		x8 = R([vbslq_u32(t1[0], t53[0], x8[0])]);
		let t54 = x7;
		x7 = R([vsubq_u32(x7[0], t1[0])]);
	}
	let t55 = iota(x2i);
	let t56: R<1> = R([vmulq_u32(t55[0], vdupq_n_u32(112))]);
	let t57: R<1> = R([vmulhiq_u32(t55[0], vdupq_n_u32(112))]);
	let t58 = cat_w(lo(t56), lo(t57));
	let t59 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t58;
	let t60 = cat_w(lo(t59), hi(t59));
	let t61: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
	let t62: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
	let t63 = cat_w(t61, t62);
	let t64 = t60 + t63;
	let t65 = lda_u32(t64, splat(u32::MAX));
	let mut t66x = [0u32; 8];
	let mut t66y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t66x.as_mut_ptr().add(8 * r), x8[r]); vst1q_u32(t66y.as_mut_ptr().add(8 * r), t65[r]); }
	for j in 0..8 { t66x[j] = (t66x[j] as u32).checked_div(t66y[j] as u32).unwrap_or(0) as u32; }
	x9 = R([vld1q_u32(t66x.as_ptr().add(0))]);
	let t67: R<1> = R([vmulq_u32(t55[0], vdupq_n_u32(112))]);
	let t68: R<1> = R([vmulhiq_u32(t55[0], vdupq_n_u32(112))]);
	let t69 = cat_w(lo(t67), lo(t68));
	let t70 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t69;
	let t71 = cat_w(lo(t70), hi(t70));
	let t72: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
	let t73: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
	let t74 = cat_w(t72, t73);
	let t75 = t71 + t74;
	let t76 = lda_u32(t75, splat(u32::MAX));
	let mut t77x = [0u32; 8];
	let mut t77y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t77x.as_mut_ptr().add(8 * r), x8[r]); vst1q_u32(t77y.as_mut_ptr().add(8 * r), t76[r]); }
	for j in 0..8 { t77x[j] = (t77x[j] as u32).checked_rem(t77y[j] as u32).unwrap_or(0) as u32; }
	x10 = R([vld1q_u32(t77x.as_ptr().add(0))]);
	let t78: R<1> = R([vceqq_u32(x7[0], t0[0])]);
	let mut t79 = Z1;
	let t80: R<1> = R([vmvnq_u32(t78[0])]);
	if any(&t78) {
		let t81: R<1>;
		let t82 = bits(&t78);
		if t82.count_ones() <= 2 {
			let mut t83 = [0u32; 8];
			let mut t84 = t82;
			while t84 != 0 {
				let j = t84.trailing_zeros() as usize;
				t84 &= t84 - 1;
				let t85: *const u8 = (x2b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(112));
				let t86 = i089732c819d78a5d(l, lid0, splat(u32::MAX), t85);
				t83[j] = t86;
			}
			t81 = core::mem::transmute::<[u32; 8], R<1>>(t83);
		} else {
			t81 = ia5e750d6807113d9(l, lid0, t78, x2b.wrapping_add(40u64 as usize), x2i);
		}
		t79 = R([vbslq_u32(t78[0], t81[0], t79[0])]);
	}
	if any(&t80) {
		let t87: R<1> = R([vmulq_u32(t55[0], vdupq_n_u32(112))]);
		let t88: R<1> = R([vmulhiq_u32(t55[0], vdupq_n_u32(112))]);
		let t89 = cat_w(lo(t87), lo(t88));
		let t90 = splat64(x2b as usize as u64) + t89;
		let t91 = cat_w(lo(t90), hi(t90));
		let t92: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t93: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t94 = cat_w(t92, t93);
		let t95 = t91 + t94;
		let t96 = lda_u32(t95, t80);
		let t97: R<1>;
		let t98 = bits(&t80);
		if t98.count_ones() <= 2 {
			let t99 = core::mem::transmute::<R<1>, [u32; 8]>(t96);
			let mut t100 = [0u32; 8];
			let mut t101 = t98;
			while t101 != 0 {
				let j = t101.trailing_zeros() as usize;
				t101 &= t101 - 1;
				let t102 = iae1f517d99912b43(l, lid0, splat(u32::MAX), x0, t99[j]);
				t100[j] = t102;
			}
			t97 = core::mem::transmute::<[u32; 8], R<1>>(t100);
		} else {
			let t103 = splat64(x0 as usize as u64);
			t97 = i3f17f166ad8bc938(l, lid0, t80, t103, t96);
		}
		t79 = R([vbslq_u32(t80[0], t97[0], t79[0])]);
	}
	x11 = t79;
	let t104 = splat(1u32);
	let t105: R<1> = R([vaddq_u32(x10[0], t104[0])]);
	let t106 = splat(1024u32);
	let t107: R<1> = R([vmulq_u32(t105[0], t106[0])]);
	let t108: R<1> = R([vcltq_u32(t107[0], x11[0])]);
	let mut t109 = Z1;
	let t110: R<1> = R([vmvnq_u32(t108[0])]);
	{
		let t111: R<1> = R([vaddq_u32(x10[0], t104[0])]);
		let t112: R<1> = R([vmulq_u32(t111[0], t106[0])]);
		t109 = R([vbslq_u32(t108[0], t112[0], t109[0])]);
	}
	{
		t109 = R([vbslq_u32(t110[0], x11[0], t109[0])]);
	}
	x12 = t109;
	x13 = splat64(9223372036854775807i64 as u64);
	x14 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
	let t113: R<1> = R([vmulq_u32(x10[0], t106[0])]);
	let t114 = iota(x4);
	x15 = R([vaddq_u32(t113[0], t114[0])]);
	let mut t115 = live;
	loop {
		let t116: R<1> = R([vcltq_u32(x15[0], x12[0])]);
		t115 = R([vandq_u32(t115[0], t116[0])]);
		if !any(&t115) { break; }
		let t117: R<1> = R([vceqq_u32(x7[0], t0[0])]);
		let mut t118 = Z2;
		let t119: R<1> = R([vandq_u32(t115[0], t117[0])]);
		let t120: R<1> = R([vbicq_u32(t115[0], t117[0])]);
		if any(&t119) {
			let t121 = i1f30bd1ec63b4a69(l, lid0, t119, x2b.wrapping_add(40u64 as usize), x2i, x15, x9);
			t118 = R(core::array::from_fn(|r| vbslq_u32(t119[0], t121[r], t118[r])));
		}
		if any(&t120) {
			let t122: R<1> = R([vmulq_u32(t55[0], vdupq_n_u32(112))]);
			let t123: R<1> = R([vmulhiq_u32(t55[0], vdupq_n_u32(112))]);
			let t124 = cat_w(lo(t122), lo(t123));
			let t125 = splat64(x2b as usize as u64) + t124;
			let t126 = cat_w(lo(t125), hi(t125));
			let t127: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
			let t128: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
			let t129 = cat_w(t127, t128);
			let t130 = t126 + t129;
			let t131 = lda_u32(t130, t120);
			let t132: R<2>;
			let t133 = bits(&t120);
			if t133.count_ones() <= 2 {
				let t134 = core::mem::transmute::<R<1>, [u32; 8]>(t131);
				let t135 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
				let t136 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
				let mut t137 = [0u32; 16];
				let mut t138 = t133;
				while t138 != 0 {
					let j = t138.trailing_zeros() as usize;
					t138 &= t138 - 1;
					let t139 = i7a883994139c7412(l, lid0, splat(u32::MAX), x0, t134[j], t135[j], t136[j]);
					t137[j] = vgetq_lane_u32::<0>(t139[0]);
					t137[8 + j] = vgetq_lane_u32::<0>(t139[1]);
				}
				t132 = core::mem::transmute::<[u32; 16], R<2>>(t137);
			} else {
				let t140 = splat64(x0 as usize as u64);
				t132 = i5d27fc58b0be2896(l, lid0, t120, t140, t131, x15, x9);
			}
			t118 = R(core::array::from_fn(|r| vbslq_u32(t120[0], t132[r], t118[r])));
		}
		x16 = t118;
		let t141 = lt64s(x16, x13);
		let mut t142 = Z2;
		let t143: R<1> = R([vandq_u32(t115[0], t141[0])]);
		let t144: R<1> = R([vbicq_u32(t115[0], t141[0])]);
		{
			t142 = R(core::array::from_fn(|r| vbslq_u32(t143[0], x16[r], t142[r])));
		}
		{
			t142 = R(core::array::from_fn(|r| vbslq_u32(t144[0], x13[r], t142[r])));
		}
		x13 = R(core::array::from_fn(|r| vbslq_u32(t115[0], t142[r], x13[r])));
		let t145 = lt64s(x14, x16);
		let mut t146 = Z2;
		let t147: R<1> = R([vandq_u32(t115[0], t145[0])]);
		let t148: R<1> = R([vbicq_u32(t115[0], t145[0])]);
		{
			t146 = R(core::array::from_fn(|r| vbslq_u32(t147[0], x16[r], t146[r])));
		}
		{
			t146 = R(core::array::from_fn(|r| vbslq_u32(t148[0], x14[r], t146[r])));
		}
		x14 = R(core::array::from_fn(|r| vbslq_u32(t115[0], t146[r], x14[r])));
		let t149: R<1> = R([vandq_u32(t115[0], live[0])]);
		let t150 = splat(x5);
		x15 = R([vaddq_u32(x15[0], t150[0])]);
	}
	x13 = i70a8d59bf6217c2c(l, lid0, 1u32, x13, x4, x5, arg8_x6);
	x14 = i70a8d59bf6217c2c(l, lid0, 2u32, x14, x4, x5, arg8_x6);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
		return;
	} else {
		let t151: R<1> = R([vcneq_u32(t114[0], t0[0])]);
		let t152: R<1> = R([vandq_u32(live[0], t151[0])]);
		{
			live = R([vbicq_u32(live[0], t152[0])]);
		}
		if any(&live) {
			let t153 = iota(x1i);
			let t154 = ix_on(live, t153);
			let t155 = ld_u64(x1b as *const u8, t154, 104);
			let t156 = ix_on(live, t153);
			let t157 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t156, 104);
			let t158 = splat(16u32.wrapping_mul(x3));
			let t159: R<1> = R([vaddq_u32(t157[0], t158[0])]);
			let t160: R<1> = R([t159[0]]);
			let t161 = t155 + cat_w(t160, Z1);
			sta_u64(t161, live, x13);
			let t162 = ix_on(live, t153);
			let t163 = ld_u64(x1b as *const u8, t162, 104);
			let t164 = ix_on(live, t153);
			let t165 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t164, 104);
			let t166 = splat(16u32.wrapping_mul(x3));
			let t167: R<1> = R([vaddq_u32(t165[0], t166[0])]);
			let t168 = splat(8u32);
			let t169: R<1> = R([vaddq_u32(t167[0], t168[0])]);
			let t170: R<1> = R([t169[0]]);
			let t171 = t163 + cat_w(t170, Z1);
			sta_u64(t171, live, x14);
		}
	}
}

/// `consolidate_open_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia20ef13614f362ab(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i45ec392597444c18(l, lid0, arg0);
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
							let t24 = i8a736af0189a1ff8(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i8a736af0189a1ff8(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `text_ascii`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia20f4848a2810d42(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: u32) -> R<1> {
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(x3);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	x4 = idac1e0f63776b4cc(l, lid0, live, t1, x2);
	x5 = x1;
	let mut t2 = live;
	loop {
		let t3: R<1> = R([vcltq_u32(x5[0], x4[0])]);
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let t4: R<1> = R([x5[0]]);
		let t5 = x0 + cat_w(t4, Z1);
		let t6 = lda_u8(t5, t2);
		let t7 = splat(128u32);
		let t8: R<1> = R([vcgeq_u32(t6[0], t7[0])]);
		let t9: R<1> = R([vandq_u32(t8[0], t2[0])]);
		if any(&t9) {
			let t10 = splat(4294967295u32);
			res = R([vbslq_u32(t2[0], t10[0], res[0])]);
			live = R([vbicq_u32(live[0], t2[0])]);
		}
		let t11: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t12 = splat(1u32);
		let t13: R<1> = R([vaddq_u32(x5[0], t12[0])]);
		let t14 = x5;
		x5 = t13;
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], x4[0], res[0])]);
		return res;
	}
	res
}

/// `sk_atomic_register`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia246852991200223(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) {
	let [mut x4, mut x5, mut x6] = [Z1; 3];
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(!3u32);
	let t1: R<1> = R([vandq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = splat64(x0.wrapping_add(80usize) as usize as u64) + cat_w(t2, Z1);
	x3 = cat_w(lo(t3), hi(t3));
	let t4 = addrs_w(x3, live);
	let t5 = splat(3u32);
	let t6: R<1> = R([vandq_u32(x1[0], t5[0])]);
	let t7 = splat(8u32);
	x4 = R([vmulq_u32(t7[0], t6[0])]);
	x5 = ldj_u32(|j| (t4[j] as *const u8) as *const u8);
	let mut t8 = live;
	loop {
		let t9 = splat(if true { u32::MAX } else { 0 });
		t8 = R([vandq_u32(t8[0], t9[0])]);
		if !any(&t8) { break; }
		let t10: R<1> = R([vshlq_u32(x5[0], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(x4[0], vdupq_n_u32(31)))))]);
		let t11 = splat(255u32);
		let t12: R<1> = R([vandq_u32(t10[0], t11[0])]);
		let t13: R<1> = R([vcgeq_u32(t12[0], x2[0])]);
		let t14: R<1> = R([vandq_u32(t8[0], t13[0])]);
		{
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		let t15: R<1> = R([vandq_u32(t8[0], live[0])]);
		if any(&t15) {
			let t16: R<1> = R([vshlq_u32(t11[0], vreinterpretq_s32_u32(vandq_u32(x4[0], vdupq_n_u32(31))))]);
			let t17: R<1> = R([vmvnq_u32(t16[0])]);
			let t18: R<1> = R([vandq_u32(x5[0], t17[0])]);
			let t19: R<1> = R([vshlq_u32(x2[0], vreinterpretq_s32_u32(vandq_u32(x4[0], vdupq_n_u32(31))))]);
			let t20: R<1> = R([vorrq_u32(t18[0], t19[0])]);
			x6 = ifa235788f3a6c942(l, lid0, t15, x3, x5, t20);
			let t21: R<1> = R([vceqq_u32(x6[0], x5[0])]);
			let t22: R<1> = R([vandq_u32(t15[0], t21[0])]);
			{
				live = R([vbicq_u32(live[0], t22[0])]);
			}
			let t23: R<1> = R([vandq_u32(t15[0], live[0])]);
			if any(&t23) {
				x5 = x6;
			}
		}
		let t24: R<1> = R([vandq_u32(t8[0], live[0])]);
		t8 = R([vandq_u32(t8[0], live[0])]);
	}
}

