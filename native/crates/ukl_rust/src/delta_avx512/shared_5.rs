//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `probe_open`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i13d50705f4100e50(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) {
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
	let t3 = i134db8613b1ab0de(l, lid0, live, t2, x1);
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
					let mut t45 = [0u32; 16];
					let mut t46 = t44;
					while t46 != 0 {
						let j = t46.trailing_zeros() as usize;
						t46 &= t46 - 1;
						let t47 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
						t45[j] = t47;
					}
					t43 = core::mem::transmute::<[u32; 16], R<1>>(t45);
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
						let mut t62 = [0u32; 16];
						let mut t63 = t61;
						while t63 != 0 {
							let j = t63.trailing_zeros() as usize;
							t63 &= t63 - 1;
							let t64 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							t62[j] = t64;
						}
						t60 = core::mem::transmute::<[u32; 16], R<1>>(t62);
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
						let t88 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
						let t89 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
						let mut t90 = [0u32; 32];
						let mut t91 = t87;
						while t91 != 0 {
							let j = t91.trailing_zeros() as usize;
							t91 &= t91 - 1;
							let t92 = i76770aa9d4fe605b(l, lid0, splat(u32::MAX), (t88[16 + j] as u64) << 32 | t88[j] as u64, t89[j]);
							let t93: u64 = t92;
							t90[j] = t93 as u32;
							t90[16 + j] = (t93 >> 32) as u32;
						}
						t86 = core::mem::transmute::<[u32; 32], R<2>>(t90);
					} else {
						t86 = ib078bf246a262a09(l, lid0, t80, x3, x4);
					}
					let t94 = words1(t0);
					stj_u64(t80, t86, |j| (x0b.wrapping_add(176u64 as usize) as *mut u8).add(t94[j] as usize * 200));
					let t95 = ix_on(t80, t6);
					let t96 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t95, 80);
					let t97: R<2>;
					let t98 = bits(&t80);
					if t98.count_ones() <= 2 {
						let mut t99 = [0u32; 32];
						let mut t100 = t98;
						while t100 != 0 {
							let j = t100.trailing_zeros() as usize;
							t100 &= t100 - 1;
							let t101 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							let t102: u64 = t101 as u64;
							t99[j] = t102 as u32;
							t99[16 + j] = (t102 >> 32) as u32;
						}
						t97 = core::mem::transmute::<[u32; 32], R<2>>(t99);
					} else {
						let t103: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
						let t104: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
						let t105 = cat_w(lo(t103), lo(t104));
						let t106 = splat64(x0b as usize as u64) + t105;
						let t107 = cat_w(lo(t106), hi(t106));
						t97 = ib7ea59d01a9d09cb(l, lid0, t80, t107, 0u32);
					}
					let t108: R<1>;
					let t109 = bits(&t80);
					if t109.count_ones() <= 2 {
						let t110 = core::mem::transmute::<R<2>, [u32; 32]>(t97);
						let t111 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
						let mut t112 = [0u32; 16];
						let mut t113 = t109;
						while t113 != 0 {
							let j = t113.trailing_zeros() as usize;
							t113 &= t113 - 1;
							let t114 = i87318ad3e22927be(l, lid0, splat(u32::MAX), ((t110[16 + j] as u64) << 32 | t110[j] as u64) as i64, t111[j]);
							t112[j] = t114;
						}
						t108 = core::mem::transmute::<[u32; 16], R<1>>(t112);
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
					let t130 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
					let mut t131 = [0u32; 16];
					let mut t132 = t129;
					while t132 != 0 {
						let j = t132.trailing_zeros() as usize;
						t132 &= t132 - 1;
						let t133 = i97abe7a30354f859(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t130[j]);
						t131[j] = if t133 { u32::MAX } else { 0 };
					}
					t128 = core::mem::transmute::<[u32; 16], R<1>>(t131);
				} else {
					t128 = i6d663c2cb70139d7(l, lid0, t126, x0b, x0i, x1);
				}
				let t134: R<1> = R([vmvnq_u32(t128[0])]);
				t127 = R([vbslq_u32(t126[0], t134[0], t127[0])]);
			}
			let t135: R<1> = R([vandq_u32(live[0], t127[0])]);
			if any(&t135) {
				let t136 = ix_on(t135, t0);
				let t137 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t136, 200);
				let t138 = words1(t0);
				stj_u32(t135, t137, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t138[j] as usize * 200));
				live = R([vbicq_u32(live[0], t135[0])]);
			}
			if any(&live) {
				let t139 = ic079173d75dacccd(l, lid0, live, x0b, x0i, t3.as_ptr() as *const u8, 0u32);
				let t140: R<1> = R([vandq_u32(live[0], t139[0])]);
				{
					live = R([vbicq_u32(live[0], t140[0])]);
				}
				if any(&live) {
					let t141 = ix_on(live, t0);
					let t142 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t141, 200);
					let t143: R<1> = R([vceqq_u32(t142[0], t25[0])]);
					let t144: R<1> = R([vandq_u32(live[0], t143[0])]);
					{
						live = R([vbicq_u32(live[0], t144[0])]);
					}
					if any(&live) {
						x5 = t25;
						let mut t145 = live;
						loop {
							let t146 = ix_on(t145, t0);
							let t147 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t146, 200);
							let t148: R<1> = R([vcltq_u32(x5[0], t147[0])]);
							let t149 = ix_on(t145, t6);
							let t150 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t149, 80);
							let t151: R<1> = R([vcltq_u32(x5[0], t150[0])]);
							let t152: R<1> = R([vandq_u32(t148[0], t151[0])]);
							let t153: R<1> = R([vandq_u32(t145[0], t152[0])]);
							let mut t154: R<1> = t152;
							if any(&t153) {
								let t155 = ix_on(t153, t6);
								let t156 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t155, 80);
								let t157: R<1> = R([x5[0]]);
								let t158 = t156 + cat_w(t157, Z1);
								let t159 = lda_u8(t158, t153);
								let t160: R<1>;
								let t161 = bits(&t153);
								if t161.count_ones() <= 2 {
									let t162 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
									let mut t163 = [0u32; 16];
									let mut t164 = t161;
									while t164 != 0 {
										let j = t164.trailing_zeros() as usize;
										t164 &= t164 - 1;
										let t165 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t162[j]);
										t163[j] = t165;
									}
									t160 = core::mem::transmute::<[u32; 16], R<1>>(t163);
								} else {
									let t166: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
									let t167: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
									let t168 = cat_w(lo(t166), lo(t167));
									let t169 = splat64(x0b as usize as u64) + t168;
									let t170 = cat_w(lo(t169), hi(t169));
									t160 = i046cb95311d890c8(l, lid0, t153, t170, x5);
								}
								let t171: R<1> = R([vceqq_u32(t159[0], t160[0])]);
								t154 = R([vbslq_u32(t153[0], t171[0], t154[0])]);
							}
							t145 = R([vandq_u32(t145[0], t154[0])]);
							if !any(&t145) { break; }
							let t172 = x5;
							x5 = R([vsubq_u32(x5[0], t145[0])]);
						}
						x6 = 0u32;
						let mut t173 = live;
						loop {
							let mut t174 = splat(if x6 < 2u32 { u32::MAX } else { 0 });
							if (((x6) < (2u32))) {
								let t175 = ix_on(t173, t0);
								let t176 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t175, 200);
								t174 = R([vcltq_u32(x5[0], t176[0])]);
							}
							t173 = R([vandq_u32(t173[0], t174[0])]);
							if !any(&t173) { break; }
							let mut t177 = Z1;
							let mut t178 = splat(if x6 == 1u32 { u32::MAX } else { 0 });
							if (((x6) == (1u32))) {
								let t179 = ix_on(t173, t0);
								let t180 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t179, 200);
								let t181 = splat(1u32);
								t178 = R([vceqq_u32(t180[0], t181[0])]);
							}
							let t182 = ix_on(t173, t6);
							let t183 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t182, 80);
							let t184 = ne64(t183, splat64(0u64));
							let t185: R<1> = R([vandq_u32(t178[0], t184[0])]);
							let t186 = ix_on(t173, t6);
							let t187 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t186, 80);
							let t188: R<1> = R([vcneq_u32(t187[0], t16[0])]);
							let t189: R<1> = R([vandq_u32(t185[0], t188[0])]);
							let t190: R<1> = R([vandq_u32(t173[0], t189[0])]);
							if any(&t190) {
								let t191 = ix_on(t190, t6);
								let t192 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t191, 80);
								let t193: R<1>;
								let t194 = bits(&t190);
								if t194.count_ones() <= 2 {
									let mut t195 = [0u32; 16];
									let mut t196 = t194;
									while t196 != 0 {
										let j = t196.trailing_zeros() as usize;
										t196 &= t196 - 1;
										let t197 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
										t195[j] = t197;
									}
									t193 = core::mem::transmute::<[u32; 16], R<1>>(t195);
								} else {
									let t198: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
									let t199: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
									let t200 = cat_w(lo(t198), lo(t199));
									let t201 = splat64(x0b as usize as u64) + t200;
									let t202 = cat_w(lo(t201), hi(t201));
									t193 = i046cb95311d890c8(l, lid0, t190, t202, t25);
								}
								let t203: R<2>;
								let t204 = bits(&t190);
								if t204.count_ones() <= 2 {
									let t205 = core::mem::transmute::<R<2>, [u32; 32]>(t192);
									let t206 = core::mem::transmute::<R<1>, [u32; 16]>(t193);
									let mut t207 = [0u32; 32];
									let mut t208 = t204;
									while t208 != 0 {
										let j = t208.trailing_zeros() as usize;
										t208 &= t208 - 1;
										let t209 = i82c196956b6d4d35(l, lid0, splat(u32::MAX), ((t205[16 + j] as u64) << 32 | t205[j] as u64) as usize as *const u8, t206[j]);
										let t210: u64 = t209 as usize as u64;
										t207[j] = t210 as u32;
										t207[16 + j] = (t210 >> 32) as u32;
									}
									t203 = core::mem::transmute::<[u32; 32], R<2>>(t207);
								} else {
									t203 = i227c51ba3514b5aa(l, lid0, t190, t192, t193);
								}
								x7 = t203;
								let t211 = addrs_w(x7, t190);
								let t212 = ne64(x7, splat64(0u64));
								let t213: R<1> = R([vandq_u32(t190[0], t212[0])]);
								if any(&t213) {
									let t214: R<2>;
									let t215 = bits(&t213);
									if t215.count_ones() <= 2 {
										let mut t216 = [0u32; 32];
										let mut t217 = t215;
										while t217 != 0 {
											let j = t217.trailing_zeros() as usize;
											t217 &= t217 - 1;
											let t218 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
											let t219: u64 = t218 as u64;
											t216[j] = t219 as u32;
											t216[16 + j] = (t219 >> 32) as u32;
										}
										t214 = core::mem::transmute::<[u32; 32], R<2>>(t216);
									} else {
										let t220: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
										let t221: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
										let t222 = cat_w(lo(t220), lo(t221));
										let t223 = splat64(x0b as usize as u64) + t222;
										let t224 = cat_w(lo(t223), hi(t223));
										t214 = ib7ea59d01a9d09cb(l, lid0, t213, t224, 0u32);
									}
									let t225 = icba029c2629288b7(l, lid0, t213, x7, t214);
									let t226 = ix_on(t213, t6);
									let t227 = ld_u32((t225.as_ptr() as *const u8) as *const u8, t226, 8);
									x8_0 = R([vbslq_u32(t213[0], t227[0], x8_0[0])]);
									let t228 = ix_on(t213, t6);
									let t229 = ld_u32((t225.as_ptr() as *const u8).wrapping_add(4) as *const u8, t228, 8);
									x8_4 = R([vbslq_u32(t213[0], t229[0], x8_4[0])]);
									let t230 = splat(5u32);
									let t231 = words1(t0);
									stj_u32(t213, t230, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t231[j] as usize * 200));
									let t232 = x7 + splat64(136u64);
									let t233: [usize; 16] = core::array::from_fn(|j| t211[j].wrapping_add(136u64 as u64 as usize));
									let t234 = ix_on(t213, t6);
									let t235 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t234, 80);
									let t236 = t232 - t235;
									let t237: u64 = 1i64 as u64;
									let t238 = splat(t237 as u32);
									let t239 = splat((t237 >> 32) as u32);
									let (mut t240xl, mut t240xh, mut t240yl, mut t240yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
									vst1q_u32(t240xl.as_mut_ptr().add(0), t236[0]); vst1q_u32(t240xh.as_mut_ptr().add(0), t236[1]); vst1q_u32(t240yl.as_mut_ptr().add(0), t238[0]); vst1q_u32(t240yh.as_mut_ptr().add(0), t239[0]);
									for j in 0..16 { let q = (((t240xh[j] as u64) << 32 | t240xl[j] as u64) as i64).checked_div(((t240yh[j] as u64) << 32 | t240yl[j] as u64) as i64).unwrap_or(0) as u64; t240xl[j] = q as u32; t240xh[j] = (q >> 32) as u32; }
									let t241: R<1> = R([vld1q_u32(t240xl.as_ptr().add(0))]);
									let t242: R<1> = R([vld1q_u32(t240xh.as_ptr().add(0))]);
									let t243 = cat_w(t241, t242);
									let t244: R<1> = R([t243[0]]);
									let t245 = words1(t0);
									stj_u32(t213, t244, |j| (x0b.wrapping_add(172u64 as usize) as *mut u8).add(t245[j] as usize * 200));
									let t246 = words1(t0);
									stj_u32(t213, x8_0, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t246[j] as usize * 200));
									let t247 = words1(t0);
									stj_u32(t213, x8_4, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t247[j] as usize * 200));
									live = R([vbicq_u32(live[0], t213[0])]);
								}
							}
							let t248: R<1> = R([vbicq_u32(vandq_u32(t173[0], live[0]), t177[0])]);
							if any(&t248) {
								x9 = 0u32;
								let t249: R<1>;
								let t250 = bits(&t248);
								if t250.count_ones() <= 2 {
									let mut t251 = [0u32; 16];
									let mut t252 = t250;
									while t252 != 0 {
										let j = t252.trailing_zeros() as usize;
										t252 &= t252 - 1;
										let t253: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t254 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t253);
										t251[j] = t254;
									}
									t249 = core::mem::transmute::<[u32; 16], R<1>>(t251);
								} else {
									t249 = i1d154bedb7f4de09(l, lid0, t248, t3.as_ptr() as *const u8, 0u32);
								}
								x10 = t249;
								let mut t255 = t248;
								loop {
									let t256 = splat(x9);
									let t257: R<1> = R([vcltq_u32(t256[0], x10[0])]);
									t255 = R([vandq_u32(t255[0], t257[0])]);
									if !any(&t255) { break; }
									let mut t258 = Z1;
									let t259: R<2>;
									let t260 = bits(&t255);
									if t260.count_ones() <= 2 {
										let mut t261 = [0u32; 32];
										let mut t262 = t260;
										while t262 != 0 {
											let j = t262.trailing_zeros() as usize;
											t262 &= t262 - 1;
											let t263: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t264 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t263, x9);
											let t265: u64 = t264 as usize as u64;
											t261[j] = t265 as u32;
											t261[16 + j] = (t265 >> 32) as u32;
										}
										t259 = core::mem::transmute::<[u32; 32], R<2>>(t261);
									} else {
										t259 = i8c672693af5a6bcf(l, lid0, t255, t3.as_ptr() as *const u8, 0u32, x9);
									}
									x11 = t259;
									let t266 = addrs_w(x11, t255);
									let t267 = x11 + splat64(0u64);
									let t268: [usize; 16] = core::array::from_fn(|j| t266[j].wrapping_add(0u64 as u64 as usize));
									x12 = ldj_u32(|j| (t268[j] as *const u8) as *const u8);
									let t269 = x11 + splat64(4u64);
									let t270: [usize; 16] = core::array::from_fn(|j| t266[j].wrapping_add(4u64 as u64 as usize));
									x13 = ldj_u32(|j| (t270[j] as *const u8) as *const u8);
									let t271: R<1>;
									if ((x6) == (0u32)) {
										let t272: R<1> = R([vceqq_u32(x13[0], t16[0])]);
										let t273 = ix_on(t255, t0);
										let t274 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t273, 200);
										let t275: R<1> = R([vcgeq_u32(x12[0], t274[0])]);
										let t276: R<1> = R([vandq_u32(t272[0], t275[0])]);
										t271 = R([vshrq_n_u32::<31>(t276[0])]);
									} else {
										let t277: R<1> = R([vceqq_u32(x13[0], t25[0])]);
										let t278 = ix_on(t255, t0);
										let t279 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t278, 200);
										let t280: R<1> = R([vceqq_u32(x12[0], t279[0])]);
										let t281: R<1> = R([vandq_u32(t277[0], t280[0])]);
										t271 = R([vshrq_n_u32::<31>(t281[0])]);
									}
									x14 = R([vtstq_u32(t271[0], t271[0])]);
									x15 = 0u32;
									let mut t282 = t255;
									loop {
										let t283 = ix_on(t282, t0);
										let t284 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t283, 200);
										let t285 = splat(x15);
										let t286: R<1> = R([vcltq_u32(t285[0], t284[0])]);
										let t287: R<1> = R([vandq_u32(t286[0], x14[0])]);
										t282 = R([vandq_u32(t282[0], t287[0])]);
										if !any(&t282) { break; }
										let t288: R<1>;
										let t289 = bits(&t282);
										if t289.count_ones() <= 2 {
											let t290 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
											let mut t291 = [0u32; 16];
											let mut t292 = t289;
											while t292 != 0 {
												let j = t292.trailing_zeros() as usize;
												t292 &= t292 - 1;
												let t293 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t290[16 + j] as u64) << 32 | t290[j] as u64) as usize as *const u8, x15);
												t291[j] = t293;
											}
											t288 = core::mem::transmute::<[u32; 16], R<1>>(t291);
										} else {
											let t294 = splat(x15);
											t288 = i71630803d8011a34(l, lid0, t282, x11, t294);
										}
										let t295: R<1>;
										let t296 = bits(&t282);
										if t296.count_ones() <= 2 {
											let mut t297 = [0u32; 16];
											let mut t298 = t296;
											while t298 != 0 {
												let j = t298.trailing_zeros() as usize;
												t298 &= t298 - 1;
												let t299 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x15);
												t297[j] = t299;
											}
											t295 = core::mem::transmute::<[u32; 16], R<1>>(t297);
										} else {
											let t300: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
											let t301: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
											let t302 = cat_w(lo(t300), lo(t301));
											let t303 = splat64(x0b as usize as u64) + t302;
											let t304 = cat_w(lo(t303), hi(t303));
											let t305 = splat(x15);
											t295 = i046cb95311d890c8(l, lid0, t282, t304, t305);
										}
										let t306: R<1> = R([vceqq_u32(t288[0], t295[0])]);
										x14 = R([vbslq_u32(t282[0], t306[0], x14[0])]);
										let t307: R<1> = R([vandq_u32(t282[0], live[0])]);
										let t308 = x15;
										x15 = x15.wrapping_add(1u32);
									}
									let t309: R<1> = R([vmvnq_u32(x14[0])]);
									let t310: R<1> = R([vandq_u32(t255[0], t309[0])]);
									if any(&t310) {
										t258 = R([vorrq_u32(t258[0], t310[0])]);
									}
									let t311: R<1> = R([vbicq_u32(vandq_u32(t255[0], live[0]), t258[0])]);
									if any(&t311) {
										if ((x6) == (0u32)) {
											let t312 = splat(4u32);
											let t313 = words1(t0);
											stj_u32(t311, t312, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t313[j] as usize * 200));
											let t314: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
											let t315: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
											let t316 = cat_w(lo(t314), lo(t315));
											let t317 = splat64(x0b as usize as u64) + t316;
											let t318 = cat_w(lo(t317), hi(t317));
											icd2ffb5d024fa7d7(l, lid0, t311, t318, x11);
											live = R([vbicq_u32(live[0], t311[0])]);
										}
										let t319: R<1> = R([vbicq_u32(vandq_u32(t311[0], live[0]), t258[0])]);
										if any(&t319) {
											x16 = splat64(2611923443488327891u64);
											x17 = 0u32;
											let mut t320 = t319;
											loop {
												let t321 = ix_on(t320, t0);
												let t322 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t321, 200);
												let t323 = splat(x17);
												let t324: R<1> = R([vcltq_u32(t323[0], t322[0])]);
												t320 = R([vandq_u32(t320[0], t324[0])]);
												if !any(&t320) { break; }
												let t325 = ix_on(t320, t6);
												let t326 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t325, 80);
												let t327: R<2>;
												let t328 = bits(&t320);
												if t328.count_ones() <= 2 {
													let mut t329 = [0u32; 32];
													let mut t330 = t328;
													while t330 != 0 {
														let j = t330.trailing_zeros() as usize;
														t330 &= t330 - 1;
														let t331 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x17);
														let t332: u64 = t331 as u64;
														t329[j] = t332 as u32;
														t329[16 + j] = (t332 >> 32) as u32;
													}
													t327 = core::mem::transmute::<[u32; 32], R<2>>(t329);
												} else {
													let t333: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
													let t334: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
													let t335 = cat_w(lo(t333), lo(t334));
													let t336 = splat64(x0b as usize as u64) + t335;
													let t337 = cat_w(lo(t336), hi(t336));
													t327 = ib7ea59d01a9d09cb(l, lid0, t320, t337, x17);
												}
												let t338: R<2>;
												let t339 = bits(&t320);
												if t339.count_ones() <= 2 {
													let t340 = core::mem::transmute::<R<2>, [u32; 32]>(t326);
													let t341 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
													let t342 = core::mem::transmute::<R<2>, [u32; 32]>(t327);
													let mut t343 = [0u32; 32];
													let mut t344 = t339;
													while t344 != 0 {
														let j = t344.trailing_zeros() as usize;
														t344 &= t344 - 1;
														let t345 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), ((t340[16 + j] as u64) << 32 | t340[j] as u64) as usize as *const u8, 0u32, (t341[16 + j] as u64) << 32 | t341[j] as u64, (t342[16 + j] as u64) << 32 | t342[j] as u64);
														let t346: u64 = t345;
														t343[j] = t346 as u32;
														t343[16 + j] = (t346 >> 32) as u32;
													}
													t338 = core::mem::transmute::<[u32; 32], R<2>>(t343);
												} else {
													t338 = i9746db4fcee249a6(l, lid0, t320, t326, 0u32, x16, t327);
												}
												x16 = R(core::array::from_fn(|r| vbslq_u32(t320[0], t338[r], x16[r])));
												let t347: R<1> = R([vandq_u32(t320[0], live[0])]);
												let t348 = x17;
												x17 = x17.wrapping_add(1u32);
											}
											let t349 = ix_on(t319, t6);
											let t350 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t349, 80);
											let t351: R<2>;
											let t352 = bits(&t319);
											if t352.count_ones() <= 2 {
												let t353 = core::mem::transmute::<R<2>, [u32; 32]>(t350);
												let t354 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
												let mut t355 = [0u32; 32];
												let mut t356 = t352;
												while t356 != 0 {
													let j = t356.trailing_zeros() as usize;
													t356 &= t356 - 1;
													let t357 = i3d892b08e7df27b8(l, lid0, splat(u32::MAX), ((t353[16 + j] as u64) << 32 | t353[j] as u64) as usize as *const u8, 0u32, x9, (t354[16 + j] as u64) << 32 | t354[j] as u64);
													let t358: u64 = t357;
													t355[j] = t358 as u32;
													t355[16 + j] = (t358 >> 32) as u32;
												}
												t351 = core::mem::transmute::<[u32; 32], R<2>>(t355);
											} else {
												t351 = ic27d7adb93d375ca(l, lid0, t319, t350, 0u32, x9, x16);
											}
											x18 = t351;
											let t359 = splat(1u32);
											let t360 = words1(t0);
											stj_u32(t319, t359, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t360[j] as usize * 200));
											let t361 = splat(x9);
											let t362 = words1(t0);
											stj_u32(t319, t361, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t362[j] as usize * 200));
											let t363 = shr64(x18, 32u64 as u32);
											let t364: R<1> = R([t363[0]]);
											let t365 = words1(t0);
											stj_u32(t319, t364, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t365[j] as usize * 200));
											let t366 = ix_on(t319, t0);
											let t367 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t366, 200);
											let t368: R<1> = R([x18[0]]);
											let t369: R<1> = R([vaddq_u32(t367[0], t368[0])]);
											let t370 = words1(t0);
											stj_u32(t319, t369, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t370[j] as usize * 200));
											live = R([vbicq_u32(live[0], t319[0])]);
										}
									}
									let t371: R<1> = R([vandq_u32(t255[0], live[0])]);
									let t372 = x9;
									x9 = x9.wrapping_add(1u32);
									t255 = R([vandq_u32(t255[0], live[0])]);
								}
							}
							let t373: R<1> = R([vandq_u32(t173[0], live[0])]);
							let t374 = x6;
							x6 = x6.wrapping_add(1u32);
							t173 = R([vandq_u32(t173[0], live[0])]);
						}
						if any(&live) {
							let t375: R<1> = R([vceqq_u32(x5[0], t25[0])]);
							let t376: R<1> = R([vandq_u32(live[0], t375[0])]);
							{
								live = R([vbicq_u32(live[0], t376[0])]);
							}
							if any(&live) {
								let t377 = ix_on(live, t6);
								x19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t377, 80);
								let t378 = ix_on(live, t6);
								x20 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t378, 80);
								let mut t379 = live;
								loop {
									let t380: R<1> = R([vcltq_u32(x19[0], x20[0])]);
									t379 = R([vandq_u32(t379[0], t380[0])]);
									if !any(&t379) { break; }
									let t381: R<1> = R([vaddq_u32(x19[0], x20[0])]);
									x21 = R([vshlq_u32(t381[0], vdupq_n_s32(-1))]);
									let t382: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
									let t383: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
									let t384 = cat_w(lo(t382), lo(t383));
									let t385 = splat64(x0b as usize as u64) + t384;
									let t386 = cat_w(lo(t385), hi(t385));
									let t387 = i20874525e34f04d3(l, lid0, t379, t386, t3.as_ptr() as *const u8, 0u32, x21, x5);
									let t388 = splat(0i32 as u32);
									let t389: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t387[0]), vreinterpretq_s32_u32(t388[0]))]);
									let t390: R<1> = R([vandq_u32(t379[0], t389[0])]);
									{
										let t391 = splat(1u32);
										let t392: R<1> = R([vaddq_u32(x21[0], t391[0])]);
										x19 = R([vbslq_u32(t390[0], t392[0], x19[0])]);
									}
									let t393: R<1> = R([vbicq_u32(t379[0], t389[0])]);
									{
										x20 = R([vbslq_u32(t393[0], x21[0], x20[0])]);
									}
								}
								let t394 = words1(t0);
								stj_u32(live, t25, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t394[j] as usize * 200));
								let t395 = words1(t0);
								stj_u32(live, x5, |j| (x0b.wrapping_add(168u64 as usize) as *mut u8).add(t395[j] as usize * 200));
								let t396 = words1(t0);
								stj_u32(live, x19, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t396[j] as usize * 200));
							}
						}
					}
				}
			}
		}
	}
}

/// `refs_header_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i13ee118714a125b0(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ic9c5ec104d5cbdcc(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ic9c5ec104d5cbdcc(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `clif_f16_checkpoint`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i141517282d78dac9(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<2> {
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	x3 = ie7b0a19cc4546f6b(l, lid0, live, x0, x1, 3u32);
	let t0: R<1> = R([vshlq_u32(x2[0], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))]);
	x4 = id5fca817e27ac488(l, lid0, live, x0, x1, 4u32, t0);
	let t1 = splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32));
	let t2: R<1> = R([vandq_u32(x2[0], t1[0])]);
	let t3: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t4 = id91c8f241d35c9b0(l, lid0, live, x0, x1, x4, t3, 8u32);
	let t5 = i021962cfc8765814(l, lid0, live, x3);
	res = t4 & t5;
	return res;
}

/// `sk_varint`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1420ba1b9add0390(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut x2: u32 = 0;
	let mut x3 = Z1;
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x1 = t0;
	x2 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(if x2 < 64u32 { u32::MAX } else { 0 });
		t1 = R([vandq_u32(t1[0], t2[0])]);
		if !any(&t1) { break; }
		x3 = ic6e841ff9eba1675(l, lid0, t1, x0b, x0i);
		let t3 = splat(127u32);
		let t4: R<1> = R([vandq_u32(x3[0], t3[0])]);
		let t5: R<1> = R([t4[0]]);
		let t6 = shl64(cat_w(t5, Z1), (x2 as u64) as u32);
		x1 = x1 | t6;
		let t7 = splat(128u32);
		let t8: R<1> = R([vandq_u32(x3[0], t7[0])]);
		let t9 = Z1;
		let t10: R<1> = R([vceqq_u32(t8[0], t9[0])]);
		let t11: R<1> = R([vandq_u32(t1[0], t10[0])]);
		{
			res = R(core::array::from_fn(|r| vbslq_u32(t11[0], x1[r], res[r])));
			live = R([vbicq_u32(live[0], t11[0])]);
		}
		let t12: R<1> = R([vandq_u32(t1[0], live[0])]);
		x2 = x2.wrapping_add(7u32);
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	if any(&live) {
		let t13 = splat(if 0i32 != 0 { 1 } else { 0 });
		let t14 = iota(x0i);
		let t15 = words1(t14);
		stj_u8(live, t13, |j| (x0b.wrapping_add(16u64 as usize) as *mut u8).add(t15[j] as usize * 24));
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t0[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `k0_free_count`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1423e850b4f1c39f(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x2 = 0u32;
	x3 = (x0.wrapping_add(376usize) as *const u64).read_unaligned() as u32;
	loop {
		let mut t0: bool = x3 != 0u32;
		if t0 {
			t0 = x2 < x1;
		}
		let mut t1: bool = t0;
		if t1 {
			t1 = (x0.wrapping_add((x3.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned() == 9u32;
		}
		if !t1 { break; }
		let t2 = x2;
		x2 = x2.wrapping_add(1u32);
		x3 = (x0.wrapping_add((x3.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	}
	res = x2;
	return res;
}

/// `delta_runs_slots`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i146fdf561b41165f(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u64 {
	let mut x1: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x1 = 16u64;
	loop {
		if !(x1 < 2u64.wrapping_mul(x0)) { break; }
		x1 = x1.wrapping_mul(2u64);
	}
	res = x1;
	return res;
}

/// `st_view`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1501218a68f73c85(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(12u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5 = splat(255u32);
	res = R([vandq_u32(t4[0], t5[0])]);
	return res;
}

/// `ukl_tg_barrier_device`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1524a186ede64168(l: &Launch, lid0: u32, k: R<1>) {
	let mut live = k;
	if !any(&live) { return; }
}

/// `wv_map_entry`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i152e3a287aca7ef4(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: *const u8, x3: R<1>, x4b: *const u8, x4i: u32, x5: R<1>) -> R<1> {
    let a0: *const u8 = (x2.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x2.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x8, mut x10] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = (a0.wrapping_add(360usize) as *const u32).read_unaligned();
	if ((x6) == (0u32)) {
		res = Z1;
		return res;
	}
	x7 = x6.wrapping_sub(1u32);
	let t0 = i1834a27b3dbcfa12(l, lid0, live, x3, x4b, x4i, x5);
	let t1 = splat(x7);
	x8 = R([vandq_u32(t0[0], t1[0])]);
	x9 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if x9 <= x7 { u32::MAX } else { 0 });
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let t4 = splat(4u32);
		let t5: R<1> = R([vmulq_u32(t4[0], x8[0])]);
		let t6 = splat(328u32);
		let t7: R<1> = R([vaddq_u32(t6[0], t5[0])]);
		let t8 = ix_on(t2, t7);
		x10 = ld_u32(a1 as *const u8, t8, 1);
		let t9 = Z1;
		let t10: R<1> = R([vceqq_u32(x10[0], t9[0])]);
		let t11: R<1> = R([vandq_u32(t2[0], t10[0])]);
		{
			res = R([vbslq_u32(t11[0], t9[0], res[0])]);
			live = R([vbicq_u32(live[0], t11[0])]);
		}
		let t12: R<1> = R([vandq_u32(t2[0], live[0])]);
		if any(&t12) {
			let t13: R<1> = R([vshlq_u32(x10[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
			let t14 = splat(7u32);
			let t15: R<1> = R([vandq_u32(t13[0], t14[0])]);
			let t16: R<1> = R([vceqq_u32(t15[0], x3[0])]);
			let t17: R<1> = R([vandq_u32(t12[0], t16[0])]);
			let mut t18: R<1> = t16;
			if any(&t17) {
				let t19 = i45b0bff70b765791(l, lid0, t17, x0, x1, x2, x3, x10, x4b, x4i, x5);
				t18 = R([vbslq_u32(t17[0], t19[0], t18[0])]);
			}
			let t20: R<1> = R([vandq_u32(t12[0], t18[0])]);
			{
				res = R([vbslq_u32(t20[0], x10[0], res[0])]);
				live = R([vbicq_u32(live[0], t20[0])]);
			}
			let t21: R<1> = R([vandq_u32(t12[0], live[0])]);
			if any(&t21) {
				let t22 = splat(1u32);
				let t23: R<1> = R([vaddq_u32(x8[0], t22[0])]);
				let t24 = splat(x7);
				x8 = R([vandq_u32(t23[0], t24[0])]);
			}
		}
		let t25: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t26 = x9;
		x9 = x9.wrapping_add(1u32);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		let t27 = Z1;
		res = R([vbslq_u32(live[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `scan_marked`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i154086c9c65c061e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, mut x3: R<1>) -> R<1> {
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(2u32);
	let t1: R<1> = R([vaddq_u32(x2[0], t0[0])]);
	let t2: R<1> = R([vcltq_u32(x3[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5: R<1> = R([vaddq_u32(x2[0], t0[0])]);
		x3 = R([vsubq_u32(x3[0], t5[0])]);
		let t6: R<1> = R([vshlq_u32(x3[0], vdupq_n_s32(-1))]);
		let t7: R<2>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<1>, [u32; 16]>(t6);
			let mut t10 = [0u32; 32];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i1a98d90487dd19e9(l, lid0, splat(u32::MAX), x0, t9[j]);
				let t13: u64 = t12;
				t10[j] = t13 as u32;
				t10[16 + j] = (t13 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 32], R<2>>(t10);
		} else {
			let t14 = splat64(x0 as usize as u64);
			t7 = ie94bf0d23aeb4259(l, lid0, live, t14, t6);
		}
		let t15: R<1> = R([t7[0]]);
		let t16: R<1> = R([vandq_u32(x3[0], vdupq_n_u32(1u32))]);
		let t17 = splat(4u32);
		let t18: R<1> = R([vmulq_u32(t17[0], t16[0])]);
		let t19: R<1> = R([vaddq_u32(t15[0], t18[0])]);
		let t20 = ix_on(live, t19);
		x4 = ld_u32(x1 as *const u8, t20, 1);
		let t21: R<1> = R([vandq_u32(x3[0], vdupq_n_u32(1u32))]);
		let t22 = splat(1u32);
		let t23: R<1> = R([vceqq_u32(t21[0], t22[0])]);
		let mut t24 = Z1;
		let t25: R<1> = R([vandq_u32(live[0], t23[0])]);
		let t26: R<1> = R([vbicq_u32(live[0], t23[0])]);
		{
			let t27 = splat(4294967295u32);
			let t28: R<1> = R([vceqq_u32(x4[0], t27[0])]);
			let t29: R<1> = R([vshrq_n_u32::<31>(t28[0])]);
			t24 = R([vbslq_u32(t25[0], t29[0], t24[0])]);
		}
		{
			let t30 = splat(4294967295u32);
			let t31: R<1> = R([vceqq_u32(x4[0], t30[0])]);
			let t32 = splat(4294967294u32);
			let t33: R<1> = R([vceqq_u32(x4[0], t32[0])]);
			let t34: R<1> = R([vorrq_u32(t31[0], t33[0])]);
			let t35: R<1> = R([vshrq_n_u32::<31>(t34[0])]);
			t24 = R([vbslq_u32(t26[0], t35[0], t24[0])]);
		}
		let t36: R<1> = R([vtstq_u32(t24[0], t24[0])]);
		res = R([vbslq_u32(live[0], t36[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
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

/// `wv_bound`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i15c59696a5bae4b9(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: R<1>, x10: u32) -> R<1> {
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
		let t5 = id6ae623bd9ec6524(l, lid0, t2, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t3, t4);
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
					let t40 = id6ae623bd9ec6524(l, lid0, t38, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t39, t22);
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
					let t50 = ib8681efe2f9a178c(l, lid0, t41, arg0, x2, x12, x3, a0);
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
							let t65 = ia296ab6c4e0b1de3(l, lid0, x1, t64, ((t60[16 + j] as u64) << 32 | t60[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t61[j]);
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
						t58 = i747c96269c413fcb(l, lid0, t41, x1, t71, t51, x7, x8, x9);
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
				let t78 = if489e0bf7b7ed853(l, lid0, t74, t77.as_ptr() as *const u8, 0u32, x9);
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
					let t86 = ib39b8d58802b068c(l, lid0, t81, t85, 0u32, x9, &mut x14, &mut x15);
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
						let t94 = id6ae623bd9ec6524(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t93, t22);
						res = R([vbslq_u32(live[0], t94[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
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

/// `room_of_room_of_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1649b9b82d2b8ab2(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x19: [R<1>; 9] = [Z1; 9];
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
		if !(x21 < 9u32) { break; }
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
		i622a2942edaca56e(l, lid0, t23, x15, t22, &mut x19);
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
		i622a2942edaca56e(l, lid0, t24, x15, t34, &mut x19);
		let t35: R<1> = R([vandq_u32(t24[0], live[0])]);
		x23 = x23.wrapping_add(x10);
	}
	x20 = (x17.wrapping_add(344usize) as *const u64).read_unaligned() as u32;
	x24 = 0u32;
	loop {
		if !(x24 < 9u32) { break; }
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

/// `fx_own`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i173f440489d068de(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i5fc9e3d704c246fd(l, lid0, live, x0, x2, 4u32);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vshlq_u32(x3[0], vdupq_n_s32(-3))]);
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t4, 120);
	let t6: R<1> = R([vceqq_u32(t2[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(t1[0], t6[0])]);
	let mut t8 = Z1;
	let t9: R<1> = R([vandq_u32(live[0], t7[0])]);
	let t10: R<1> = R([vbicq_u32(live[0], t7[0])]);
	{
		let t11: R<1> = R([vandq_u32(x3[0], vdupq_n_u32(7u32))]);
		t8 = R([vbslq_u32(t9[0], t11[0], t8[0])]);
	}
	{
		t8 = R([vbslq_u32(t10[0], t0[0], t8[0])]);
	}
	res = t8;
	return res;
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

/// `text_ok`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i177fc53c00029a23(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let [mut x1, mut x2, mut x3] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 24);
	let mut t2 = live;
	loop {
		let t3 = i5dd5b04ed9453936(l, lid0, t2, x0b, x0i, &mut x1, &mut x2);
		x3 = t3;
		let t4 = Z1;
		let t5: R<1> = R([vcneq_u32(t3[0], t4[0])]);
		t2 = R([vandq_u32(t2[0], t5[0])]);
		if !any(&t2) { break; }
		let t6 = splat(4294967295u32);
		let t7: R<1> = R([vceqq_u32(x3[0], t6[0])]);
		let t8: R<1> = R([vandq_u32(t2[0], t7[0])]);
		{
			let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t8[0], t9[0], res[0])]);
			live = R([vbicq_u32(live[0], t8[0])]);
		}
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		let t10 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t10[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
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

/// `layer_serves`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17fc8fd2b6bee53b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x3, mut x6, mut x8, mut x9, mut x10] = [Z1; 5];
	let mut x7 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x2[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = iota(x0i);
		let t5 = ix_on(live, t4);
		let t6 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t5, 80);
		x3 = R([vcleq_u32(x2[0], t6[0])]);
		x4 = 0u32;
		let mut t7 = live;
		loop {
			let t8 = bits(&t7);
			if t8.count_ones() <= 2 {
				let mut t9 = t8;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
					let mut x1_j: u64 = (t10[16 + j] as u64) << 32 | t10[j] as u64;
					let t11 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut x2_j: u32 = t11[j];
					let t12 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
					let mut x3_j: bool = t12[j] != 0;
					let mut x4_j: u32 = x4;
					loop {
						let mut t13: bool = x4_j < x2_j;
						if t13 {
							t13 = x3_j;
						}
						if !t13 { break; }
						x3_j = ((((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(80)) as usize as u64) as u64).wrapping_add(24u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as u32) == ((x1_j.wrapping_shr((4u32.wrapping_mul(x4_j) as u64) as u32) as u32) & 15u32);
						let t14 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t15 = words1(x3);
					t15[j] = if x3_j { u32::MAX } else { 0 };
					x3 = regs1(t15);
				}
				break;
			}
			let t16 = splat(x4);
			let t17: R<1> = R([vcltq_u32(t16[0], x2[0])]);
			let t18: R<1> = R([vandq_u32(t17[0], x3[0])]);
			t7 = R([vandq_u32(t7[0], t18[0])]);
			if !any(&t7) { break; }
			let t19 = ix_on(t7, t4);
			let t20 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t19, 80);
			let t21 = t20 + splat64(x4 as u64);
			let t22 = lda_u8(t21, t7);
			let t23 = shr64(x1, (4u32.wrapping_mul(x4) as u64) as u32);
			let t24: R<1> = R([t23[0]]);
			let t25 = splat(15u32);
			let t26: R<1> = R([vandq_u32(t24[0], t25[0])]);
			let t27: R<1> = R([vceqq_u32(t22[0], t26[0])]);
			x3 = R([vbslq_u32(t7[0], t27[0], x3[0])]);
			let t28: R<1> = R([vandq_u32(t7[0], live[0])]);
			let t29 = x4;
			x4 = x4.wrapping_add(1u32);
		}
		let t30: R<1> = R([vandq_u32(live[0], x3[0])]);
		{
			let t31 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t30[0], t31[0], res[0])]);
			live = R([vbicq_u32(live[0], t30[0])]);
		}
		if any(&live) {
			let t32 = splat(1u32);
			let t33: R<1> = R([vceqq_u32(x2[0], t32[0])]);
			let t34 = ix_on(live, t4);
			let t35 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t34, 80);
			let t36 = ne64(t35, splat64(0u64));
			let t37: R<1> = R([vandq_u32(t33[0], t36[0])]);
			let t38 = ix_on(live, t4);
			let t39 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t38, 80);
			let t40 = splat(2u32);
			let t41: R<1> = R([vcneq_u32(t39[0], t40[0])]);
			let t42: R<1> = R([vandq_u32(t37[0], t41[0])]);
			let t43: R<1> = R([vandq_u32(live[0], t42[0])]);
			let mut t44: R<1> = t42;
			if any(&t43) {
				let t45 = ix_on(t43, t4);
				let t46 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t45, 80);
				let t47: R<1> = R([x1[0]]);
				let t48 = splat(15u32);
				let t49: R<1> = R([vandq_u32(t47[0], t48[0])]);
				let t50: R<2>;
				let t51 = bits(&t43);
				if t51.count_ones() <= 2 {
					let t52 = core::mem::transmute::<R<2>, [u32; 32]>(t46);
					let t53 = core::mem::transmute::<R<1>, [u32; 16]>(t49);
					let mut t54 = [0u32; 32];
					let mut t55 = t51;
					while t55 != 0 {
						let j = t55.trailing_zeros() as usize;
						t55 &= t55 - 1;
						let t56 = i82c196956b6d4d35(l, lid0, splat(u32::MAX), ((t52[16 + j] as u64) << 32 | t52[j] as u64) as usize as *const u8, t53[j]);
						let t57: u64 = t56 as usize as u64;
						t54[j] = t57 as u32;
						t54[16 + j] = (t57 >> 32) as u32;
					}
					t50 = core::mem::transmute::<[u32; 32], R<2>>(t54);
				} else {
					t50 = i227c51ba3514b5aa(l, lid0, t43, t46, t49);
				}
				let t58 = ne64(t50, splat64(0u64));
				t44 = R([vbslq_u32(t43[0], t58[0], t44[0])]);
			}
			let t59: R<1> = R([vandq_u32(live[0], t44[0])]);
			{
				let t60 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t59[0], t60[0], res[0])]);
				live = R([vbicq_u32(live[0], t59[0])]);
			}
			if any(&live) {
				x5 = 0u32;
				let t61: R<1>;
				let t62 = bits(&live);
				if t62.count_ones() <= 2 {
					let mut t63 = [0u32; 16];
					let mut t64 = t62;
					while t64 != 0 {
						let j = t64.trailing_zeros() as usize;
						t64 &= t64 - 1;
						let t65 = id58af15ebada9a13(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(80)));
						t63[j] = t65;
					}
					t61 = core::mem::transmute::<[u32; 16], R<1>>(t63);
				} else {
					t61 = i1d154bedb7f4de09(l, lid0, live, x0b, x0i);
				}
				x6 = t61;
				let mut t66 = live;
				loop {
					let t67 = splat(x5);
					let t68: R<1> = R([vcltq_u32(t67[0], x6[0])]);
					t66 = R([vandq_u32(t66[0], t68[0])]);
					if !any(&t66) { break; }
					let t69: R<2>;
					let t70 = bits(&t66);
					if t70.count_ones() <= 2 {
						let mut t71 = [0u32; 32];
						let mut t72 = t70;
						while t72 != 0 {
							let j = t72.trailing_zeros() as usize;
							t72 &= t72 - 1;
							let t73 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(80)), x5);
							let t74: u64 = t73 as usize as u64;
							t71[j] = t74 as u32;
							t71[16 + j] = (t74 >> 32) as u32;
						}
						t69 = core::mem::transmute::<[u32; 32], R<2>>(t71);
					} else {
						t69 = i8c672693af5a6bcf(l, lid0, t66, x0b, x0i, x5);
					}
					x7 = t69;
					let t75 = addrs_w(x7, t66);
					let t76 = x7 + splat64(0u64);
					let t77: [usize; 16] = core::array::from_fn(|j| t75[j].wrapping_add(0u64 as u64 as usize));
					x8 = ldj_u32(|j| (t77[j] as *const u8) as *const u8);
					let t78 = x7 + splat64(4u64);
					let t79: [usize; 16] = core::array::from_fn(|j| t75[j].wrapping_add(4u64 as u64 as usize));
					x9 = ldj_u32(|j| (t79[j] as *const u8) as *const u8);
					let t80: R<1> = R([vceqq_u32(x9[0], t40[0])]);
					let t81 = splat(3u32);
					let t82: R<1> = R([vceqq_u32(x9[0], t81[0])]);
					let t83: R<1> = R([vorrq_u32(t80[0], t82[0])]);
					let mut t84 = Z1;
					let t85: R<1> = R([vandq_u32(t66[0], t83[0])]);
					let t86: R<1> = R([vbicq_u32(t66[0], t83[0])]);
					{
						let t87: R<1> = R([vcgeq_u32(x8[0], x2[0])]);
						let t88: R<1> = R([vshrq_n_u32::<31>(t87[0])]);
						t84 = R([vbslq_u32(t85[0], t88[0], t84[0])]);
					}
					{
						let t89: R<1> = R([vceqq_u32(x9[0], t0[0])]);
						let t90: R<1> = R([vceqq_u32(x8[0], x2[0])]);
						let t91: R<1> = R([vandq_u32(t89[0], t90[0])]);
						let t92: R<1> = R([vshrq_n_u32::<31>(t91[0])]);
						t84 = R([vbslq_u32(t86[0], t92[0], t84[0])]);
					}
					x10 = R([vtstq_u32(t84[0], t84[0])]);
					x11 = 0u32;
					let mut t93 = t66;
					loop {
						let t94 = splat(x11);
						let t95: R<1> = R([vcltq_u32(t94[0], x2[0])]);
						let t96: R<1> = R([vandq_u32(t95[0], x10[0])]);
						t93 = R([vandq_u32(t93[0], t96[0])]);
						if !any(&t93) { break; }
						let t97: R<1>;
						let t98 = bits(&t93);
						if t98.count_ones() <= 2 {
							let t99 = core::mem::transmute::<R<2>, [u32; 32]>(x7);
							let mut t100 = [0u32; 16];
							let mut t101 = t98;
							while t101 != 0 {
								let j = t101.trailing_zeros() as usize;
								t101 &= t101 - 1;
								let t102 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t99[16 + j] as u64) << 32 | t99[j] as u64) as usize as *const u8, x11);
								t100[j] = t102;
							}
							t97 = core::mem::transmute::<[u32; 16], R<1>>(t100);
						} else {
							let t103 = splat(x11);
							t97 = i71630803d8011a34(l, lid0, t93, x7, t103);
						}
						let t104 = shr64(x1, (4u32.wrapping_mul(x11) as u64) as u32);
						let t105: R<1> = R([t104[0]]);
						let t106 = splat(15u32);
						let t107: R<1> = R([vandq_u32(t105[0], t106[0])]);
						let t108: R<1> = R([vceqq_u32(t97[0], t107[0])]);
						x10 = R([vbslq_u32(t93[0], t108[0], x10[0])]);
						let t109: R<1> = R([vandq_u32(t93[0], live[0])]);
						let t110 = x11;
						x11 = x11.wrapping_add(1u32);
					}
					let t111: R<1> = R([vandq_u32(t66[0], x10[0])]);
					{
						let t112 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t111[0], t112[0], res[0])]);
						live = R([vbicq_u32(live[0], t111[0])]);
					}
					let t113: R<1> = R([vandq_u32(t66[0], live[0])]);
					let t114 = x5;
					x5 = x5.wrapping_add(1u32);
					t66 = R([vandq_u32(t66[0], live[0])]);
				}
				if any(&live) {
					let t115 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(live[0], t115[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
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

/// `wv_pcol`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18615a5bb582f81a(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32) -> R<1> {
	let mut x2: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(100u64 as usize) as *const u8, t1, 120);
	let t3 = splat(4294967295u32);
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		res = R([vbslq_u32(t5[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		x2 = 0u32;
		let mut t6 = live;
		loop {
			let t7 = ix_on(t6, t0);
			let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 120);
			let t9 = ix_on(t6, t0);
			let t10 = ld_u32(x0b.wrapping_add(100u64 as usize) as *const u8, t9, 120);
			let t11: R<1>;
			let t12 = bits(&t6);
			if t12.count_ones() <= 2 {
				let t13 = core::mem::transmute::<R<2>, [u32; 32]>(t8);
				let t14 = core::mem::transmute::<R<1>, [u32; 16]>(t10);
				let mut t15 = [0u32; 16];
				let mut t16 = t12;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					let t17 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t13[16 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8, t14[j]);
					t15[j] = t17;
				}
				t11 = core::mem::transmute::<[u32; 16], R<1>>(t15);
			} else {
				t11 = i6b371e870e33c626(l, lid0, t6, t8, t10);
			}
			let t18 = splat(x2);
			let t19: R<1> = R([vcltq_u32(t18[0], t11[0])]);
			t6 = R([vandq_u32(t6[0], t19[0])]);
			if !any(&t6) { break; }
			let t20 = ix_on(t6, t0);
			let t21 = ld_u32(x0b.wrapping_add(100u64 as usize) as *const u8, t20, 120);
			let t22: R<1>;
			let t23 = bits(&t6);
			if t23.count_ones() <= 2 {
				let t24 = core::mem::transmute::<R<1>, [u32; 16]>(t21);
				let mut t25 = [0u32; 16];
				let mut t26 = t23;
				while t26 != 0 {
					let j = t26.trailing_zeros() as usize;
					t26 &= t26 - 1;
					let t27 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t24[j], x2);
					t25[j] = t27;
				}
				t22 = core::mem::transmute::<[u32; 16], R<1>>(t25);
			} else {
				let t28 = splat(x2);
				t22 = i76407ef7fb0397e1(l, lid0, t6, t21, t28);
			}
			x3 = t22;
			let t29 = ix_on(t6, t0);
			let t30 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t29, 120);
			let t31 = splat(4u32);
			let t32: R<1> = R([vaddq_u32(x3[0], t31[0])]);
			let t33: R<1> = R([t32[0]]);
			let t34 = t30 + cat_w(t33, Z1);
			x4 = lda_u32(t34, t6);
			let t35 = ix_on(t6, t0);
			let t36 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t35, 120);
			let t37: R<1> = R([x3[0]]);
			let t38 = t36 + cat_w(t37, Z1);
			let t39 = lda_u32(t38, t6);
			let t40 = splat(2u32);
			let t41: R<1> = R([vceqq_u32(t39[0], t40[0])]);
			let t42 = splat(255u32);
			let t43: R<1> = R([vandq_u32(x4[0], t42[0])]);
			let t44 = ix_on(t6, t0);
			let t45 = ld_u32(x0b.wrapping_add(116u64 as usize) as *const u8, t44, 120);
			let t46: R<1> = R([vceqq_u32(t43[0], t45[0])]);
			let t47: R<1> = R([vandq_u32(t41[0], t46[0])]);
			let t48: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
			let t49: R<1> = R([vandq_u32(t48[0], t42[0])]);
			let t50 = splat(x1);
			let t51: R<1> = R([vceqq_u32(t49[0], t50[0])]);
			let t52: R<1> = R([vandq_u32(t47[0], t51[0])]);
			let t53: R<1> = R([vandq_u32(t6[0], t52[0])]);
			{
				let t54 = splat(x2);
				res = R([vbslq_u32(t53[0], t54[0], res[0])]);
				live = R([vbicq_u32(live[0], t53[0])]);
			}
			let t55: R<1> = R([vandq_u32(t6[0], live[0])]);
			let t56 = x2;
			x2 = x2.wrapping_add(1u32);
			t6 = R([vandq_u32(t6[0], live[0])]);
		}
		if any(&live) {
			res = R([vbslq_u32(live[0], t3[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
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

/// `rl_cell`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i189034838530b6a4(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>, x3: R<1>, x4: R<1>, x5: R<1>) -> R<2> {
	let mut x7: [R<2>; 4] = [Z2; 4];
	let mut x9: [R<1>; 3] = [Z1; 3];
	let mut x8: u32 = 0;
	let mut x6 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = i7c5854f00846a4b7(l, lid0, live, x1, x2, x5);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x6[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = i35c2d45e0abb7129(l, lid0, t2, x0, x3, x4, x6);
		res = R(core::array::from_fn(|r| vbslq_u32(t2[0], t3[r], res[r])));
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x8 = 0u32;
		loop {
			if !(x8 < 4u32) { break; }
			let t4 = splat(11u32.wrapping_add(x8));
			let t5 = i35c2d45e0abb7129(l, lid0, live, x0, x3, x4, t4);
			let t6 = (x8 as u64).wrapping_mul(8u64) as usize / 8;
			x7[t6] = R(core::array::from_fn(|r| vbslq_u32(live[0], t5[r], x7[t6][r])));
			let t7 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t8: R<1>;
		let t9 = bits(&live);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t11 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t12 = [0u32; 16];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t10[16 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, t11[j], 6u32);
				t12[j] = t14;
			}
			t8 = core::mem::transmute::<[u32; 16], R<1>>(t12);
		} else {
			t8 = i5fc9e3d704c246fd(l, lid0, live, x1, x2, 6u32);
		}
		let t15 = icf2db51fb5edc70f(l, lid0, live, x0, t8, &mut x7, &mut x9);
		let t16: R<1> = R([vmvnq_u32(t15[0])]);
		let t17: R<1> = R([vandq_u32(live[0], t16[0])]);
		{
			let t18 = splat64(0i64 as u64);
			res = R(core::array::from_fn(|r| vbslq_u32(t17[0], t18[r], res[r])));
			live = R([vbicq_u32(live[0], t17[0])]);
		}
		if any(&live) {
			let t19: R<2>;
			let t20 = bits(&live);
			if t20.count_ones() <= 2 {
				let t21 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x9[0]);
				let mut t23 = [0u32; 32];
				let mut t24 = t20;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i23fa898e87babca6(l, lid0, splat(u32::MAX), ((t21[16 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, t22[j]);
					let t26: u64 = t25 as usize as u64;
					t23[j] = t26 as u32;
					t23[16 + j] = (t26 >> 32) as u32;
				}
				t19 = core::mem::transmute::<[u32; 32], R<2>>(t23);
			} else {
				t19 = i24e21c856eda1733(l, lid0, live, x0, x9[0]);
			}
			let t27 = splat(324u32);
			let t28: R<1> = R([vaddq_u32(x9[1][0], t27[0])]);
			let t29: R<1> = R([t28[0]]);
			let t30 = t19 + cat_w(t29, Z1);
			let t31 = lda_u32(t30, live);
			let t32 = cat_w(lo(t31), Z1);
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t32[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `ch_negates_own`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1892acaf9b159328(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x4 = i908827ea1b0c6400(l, lid0, live, x0, x2, x3);
	x5 = (x0.wrapping_add((x2.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((2528u32.wrapping_add(16u32.wrapping_mul(x3)) as u64) as usize) as *const u32).read_unaligned())) as u64) as usize) as *const u32).read_unaligned();
	x6 = x5.wrapping_add(48u32);
	x7 = 0u32;
	x8 = (x0.wrapping_add((x5.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	't0: loop {
		if !(x7 < x8) { break; }
		x9 = (x0.wrapping_add((x6.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
		x10 = (x0.wrapping_add((x6.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
		let mut t1: bool = (x10.wrapping_shr(16u32 as u32) & 1u32) != 0u32;
		if t1 {
			t1 = (x10 & 255u32) == 255u32;
		}
		let mut t2: bool = t1;
		if t2 {
			let mut t3: bool = x9 == x4;
			if !t3 {
				t3 = i117f5626ad8ee620(l, lid0, live, x0, x1, x2, x9, x4);
			}
			t2 = t3;
		}
		if t2 {
			res = 1i32 != 0;
			return res;
		}
		x6 = x6.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((x6.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	res = 0i32 != 0;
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

