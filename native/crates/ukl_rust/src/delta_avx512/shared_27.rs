//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `probe_open`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73d32fbe91465145(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) {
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
	let t2 = ld_u64(x0b as *const u8, t1, 208);
	let t3 = i134db8613b1ab0de(l, lid0, live, t2, x1);
	let t4 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t4[j] != 0 { core::ptr::copy(((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), (x0b.wrapping_add(16u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 80); } }
	let t5 = words1(t0);
	stj_u32(live, x1, |j| (x0b.wrapping_add(144u64 as usize) as *mut u8).add(t5[j] as usize * 208));
	let t6 = iota(0u32);
	let t7 = ix_on(live, t6);
	let t8 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t7, 80);
	let t9 = words1(t0);
	stj_u32(live, t8, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t9[j] as usize * 208));
	let t10 = ix_on(live, t6);
	let t11 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t10, 80);
	let t12 = words1(t0);
	stj_u32(live, t11, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t12[j] as usize * 208));
	let t13 = ix_on(live, t6);
	let t14 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t13, 80);
	let t15 = words1(t0);
	stj_u32(live, t14, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t15[j] as usize * 208));
	let t16 = splat(2u32);
	let t17 = words1(t0);
	stj_u32(live, t16, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t17[j] as usize * 208));
	let t18 = ix_on(live, t6);
	let t19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t18, 80);
	let t20 = ix_on(live, t6);
	let t21 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t20, 80);
	let t22: R<1> = R([vceqq_u32(t19[0], t21[0])]);
	let t23 = ix_on(live, t0);
	let t24 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t23, 208);
	let t25 = Z1;
	let t26: R<1> = R([vceqq_u32(t24[0], t25[0])]);
	let t27 = ix_on(live, t0);
	let t28 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t27, 208);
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
			let t39 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t38, 208);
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
						let t47 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
						t45[j] = t47;
					}
					t43 = core::mem::transmute::<[u32; 16], R<1>>(t45);
				} else {
					let t48: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(208))]);
					let t49: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(208))]);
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
							let t64 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
							t62[j] = t64;
						}
						t60 = core::mem::transmute::<[u32; 16], R<1>>(t62);
					} else {
						let t65: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(208))]);
						let t66: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(208))]);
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
					stj_u32(t80, t84, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t85[j] as usize * 208));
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
					stj_u64(t80, t86, |j| (x0b.wrapping_add(176u64 as usize) as *mut u8).add(t94[j] as usize * 208));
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
							let t101 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
							let t102: u64 = t101 as u64;
							t99[j] = t102 as u32;
							t99[16 + j] = (t102 >> 32) as u32;
						}
						t97 = core::mem::transmute::<[u32; 32], R<2>>(t99);
					} else {
						let t103: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(208))]);
						let t104: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(208))]);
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
					stj_u32(t80, t120, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t121[j] as usize * 208));
					let t122 = words1(t0);
					stj_u32(t80, t25, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t122[j] as usize * 208));
					live = R([vbicq_u32(live[0], t80[0])]);
				}
			}
		}
		if any(&live) {
			let t123 = ix_on(live, t0);
			let t124 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t123, 208);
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
						let t133 = i97abe7a30354f859(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t130[j]);
						t131[j] = if t133 { u32::MAX } else { 0 };
					}
					t128 = core::mem::transmute::<[u32; 16], R<1>>(t131);
				} else {
					t128 = i3dba5ff9119875df(l, lid0, t126, x0b, x0i, x1);
				}
				let t134: R<1> = R([vmvnq_u32(t128[0])]);
				t127 = R([vbslq_u32(t126[0], t134[0], t127[0])]);
			}
			let t135: R<1> = R([vandq_u32(live[0], t127[0])]);
			if any(&t135) {
				let t136 = ix_on(t135, t0);
				let t137 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t136, 208);
				let t138 = words1(t0);
				stj_u32(t135, t137, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t138[j] as usize * 208));
				live = R([vbicq_u32(live[0], t135[0])]);
			}
			if any(&live) {
				let t139 = i7bfd12cd3cbafc76(l, lid0, live, x0b, x0i, t3.as_ptr() as *const u8, 0u32);
				let t140: R<1> = R([vandq_u32(live[0], t139[0])]);
				{
					live = R([vbicq_u32(live[0], t140[0])]);
				}
				if any(&live) {
					let t141 = ix_on(live, t0);
					let t142 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t141, 208);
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
							let t147 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t146, 208);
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
										let t165 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t162[j]);
										t163[j] = t165;
									}
									t160 = core::mem::transmute::<[u32; 16], R<1>>(t163);
								} else {
									let t166: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(208))]);
									let t167: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(208))]);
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
								let t176 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t175, 208);
								t174 = R([vcltq_u32(x5[0], t176[0])]);
							}
							t173 = R([vandq_u32(t173[0], t174[0])]);
							if !any(&t173) { break; }
							let mut t177 = Z1;
							let mut t178 = splat(if x6 == 1u32 { u32::MAX } else { 0 });
							if (((x6) == (1u32))) {
								let t179 = ix_on(t173, t0);
								let t180 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t179, 208);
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
										let t197 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
										t195[j] = t197;
									}
									t193 = core::mem::transmute::<[u32; 16], R<1>>(t195);
								} else {
									let t198: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(208))]);
									let t199: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(208))]);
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
											let t218 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
											let t219: u64 = t218 as u64;
											t216[j] = t219 as u32;
											t216[16 + j] = (t219 >> 32) as u32;
										}
										t214 = core::mem::transmute::<[u32; 32], R<2>>(t216);
									} else {
										let t220: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(208))]);
										let t221: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(208))]);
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
									stj_u32(t213, t230, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t231[j] as usize * 208));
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
									stj_u32(t213, t244, |j| (x0b.wrapping_add(172u64 as usize) as *mut u8).add(t245[j] as usize * 208));
									let t246 = words1(t0);
									stj_u32(t213, x8_0, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t246[j] as usize * 208));
									let t247 = words1(t0);
									stj_u32(t213, x8_4, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t247[j] as usize * 208));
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
										let t274 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t273, 208);
										let t275: R<1> = R([vcgeq_u32(x12[0], t274[0])]);
										let t276: R<1> = R([vandq_u32(t272[0], t275[0])]);
										t271 = R([vshrq_n_u32::<31>(t276[0])]);
									} else {
										let t277: R<1> = R([vceqq_u32(x13[0], t25[0])]);
										let t278 = ix_on(t255, t0);
										let t279 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t278, 208);
										let t280: R<1> = R([vceqq_u32(x12[0], t279[0])]);
										let t281: R<1> = R([vandq_u32(t277[0], t280[0])]);
										t271 = R([vshrq_n_u32::<31>(t281[0])]);
									}
									x14 = R([vtstq_u32(t271[0], t271[0])]);
									x15 = 0u32;
									let mut t282 = t255;
									loop {
										let t283 = ix_on(t282, t0);
										let t284 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t283, 208);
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
												let t299 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), x15);
												t297[j] = t299;
											}
											t295 = core::mem::transmute::<[u32; 16], R<1>>(t297);
										} else {
											let t300: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(208))]);
											let t301: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(208))]);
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
											stj_u32(t311, t312, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t313[j] as usize * 208));
											let t314: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(208))]);
											let t315: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(208))]);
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
												let t322 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t321, 208);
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
														let t331 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), x17);
														let t332: u64 = t331 as u64;
														t329[j] = t332 as u32;
														t329[16 + j] = (t332 >> 32) as u32;
													}
													t327 = core::mem::transmute::<[u32; 32], R<2>>(t329);
												} else {
													let t333: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(208))]);
													let t334: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(208))]);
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
											stj_u32(t319, t359, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t360[j] as usize * 208));
											let t361 = splat(x9);
											let t362 = words1(t0);
											stj_u32(t319, t361, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t362[j] as usize * 208));
											let t363 = shr64(x18, 32u64 as u32);
											let t364: R<1> = R([t363[0]]);
											let t365 = words1(t0);
											stj_u32(t319, t364, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t365[j] as usize * 208));
											let t366 = ix_on(t319, t0);
											let t367 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t366, 208);
											let t368: R<1> = R([x18[0]]);
											let t369: R<1> = R([vaddq_u32(t367[0], t368[0])]);
											let t370 = words1(t0);
											stj_u32(t319, t369, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t370[j] as usize * 208));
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
									let t382: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(208))]);
									let t383: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(208))]);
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
								stj_u32(live, t25, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t394[j] as usize * 208));
								let t395 = words1(t0);
								stj_u32(live, x5, |j| (x0b.wrapping_add(168u64 as usize) as *mut u8).add(t395[j] as usize * 208));
								let t396 = words1(t0);
								stj_u32(live, x19, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t396[j] as usize * 208));
							}
						}
					}
				}
			}
		}
	}
}

/// `ch_insert_patterns`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73d71893faf8a852(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: bool = false;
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
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let [mut x26, mut x27, mut x28] = [Z1; 3];
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(516usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add(512usize) as *const u32).read_unaligned();
	x4 = (x0.wrapping_add(520usize) as *const u32).read_unaligned();
	x5 = 0u32;
	x6 = 0u32;
	't0: loop {
		if !(x6 < x1) { break; }
		't1: {
			x7 = 2560u32.wrapping_add(24u32.wrapping_mul(x6));
			x8 = (x0.wrapping_add((x7 as u64) as usize) as *const u32).read_unaligned();
			x9 = (x0.wrapping_add((x7.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			if (((x0.wrapping_add((((x7).wrapping_add(12u32)) as u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
				break 't1;
			}
			x10 = i4a13cdeecdf789cf(l, lid0, live, x0, x1, x4, x6);
			x11 = i60a2dbc96efbf7d7(l, lid0, live, x0, x4, x6);
			x12 = 0u32;
			't2: loop {
				if !(x12 < x9) { break; }
				't3: {
					x13 = (x0.wrapping_add((x4.wrapping_add(4u32.wrapping_mul(x8.wrapping_add(x12))) as u64) as usize) as *const u32).read_unaligned();
					x14 = (x0.wrapping_add((x13.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
					x15 = x13.wrapping_add(48u32);
					let mut t4: bool = x10;
					if t4 {
						let t5 = i6d479a6bd74eba6a(l, lid0, live, x0, x13);
						t4 = t5 == 3u32;
					}
					if t4 {
						break 't3;
					}
					if08d1e8b0f31b9c4(l, lid0, live, x0, x1, x4, x11, x13);
					i0b2abb4c495a2a9c(l, lid0, live, x0, x13);
					x16 = 0u32;
					't6: loop {
						if !(x16 < x14) { break; }
						x17 = (x0.wrapping_add((x15 as u64) as usize) as *const u32).read_unaligned();
						x18 = (x0.wrapping_add((x15.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
						x19 = (x0.wrapping_add((x15.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
						x20 = (x0.wrapping_add((x15.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
						x21 = (x0.wrapping_add((x15.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned();
						let mut t7: bool = x17 == 2u32;
						if t7 {
							t7 = (x20 & 33423360u32) != 0u32;
						}
						if t7 {
							x22 = (x0.wrapping_add((x15.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
							x23 = i5b5ab549180cda2f(l, lid0, live, x0, x15);
							x24 = 0u32;
							't8: loop {
								if !(x24 < 8u32) { break; }
								if (((((x20).wrapping_shr(((17u32).wrapping_add(x24)) as u32)) & (1u32))) != (0u32)) {
									let t9 = id9dd9710a31bb56e(l, lid0, live, x0, x23, x22, 1u32);
									x25 = (x0.wrapping_add((x23.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned() & (!t9);
									let mut t10: bool = x25 != 0u32;
									if t10 {
										let t11: u32 = (x0.wrapping_add((x23.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() | x25.wrapping_shl(16u32 as u32);
										t10 = i764692aa7deb6730(l, lid0, live, x0, x2, x3, (x0.wrapping_add((x23.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned(), t11);
									}
									if t10 {
										let t12 = x5;
										x5 = x5.wrapping_add(1u32);
									}
								}
								if (((((x20) & (33423360u32))).wrapping_shr((((17u32).wrapping_add(x24)).wrapping_add(1u32)) as u32)) == (0u32)) {
									break 't8;
								}
								x23 = i5b5ab549180cda2f(l, lid0, live, x0, x23);
								let t13 = x24;
								x24 = x24.wrapping_add(1u32);
							}
						}
						let t14 = splat64(x0 as usize as u64);
						let t15 = splat(x15);
						let t16 = i4a4ab5efa5f0832e(l, lid0, live, t14, t15, &mut x26, &mut x27, &mut x28);
						let t17: u32;
						if t16 {
							let t18 = splat(1u32);
							let t19: R<1> = R([vaddq_u32(x28[0], t18[0])]);
							let t20 = (bits(&live).trailing_zeros() as usize).min(15);
							let t21 = core::mem::transmute::<R<1>, [u32; 16]>(t19);
							t17 = { let j = t20; t21[j] };
						} else {
							t17 = 0u32;
						}
						x29 = t17;
						let mut t22: bool = x17 != 5u32;
						if t22 {
							t22 = x17 != 7u32;
						}
						let mut t23: bool = t22;
						if t23 {
							t23 = x17 != 9u32;
						}
						let mut t24: bool = t23;
						if t24 {
							t24 = (x20 & 255u32) == 255u32;
						}
						let mut t25: bool = t24;
						if t25 {
							let mut t26: bool = x21 != 0u32;
							if !t26 {
								t26 = x29 != 0u32;
							}
							t25 = t26;
						}
						let mut t27: bool = t25;
						if t27 {
							t27 = i764692aa7deb6730(l, lid0, live, x0, x2, x3, x18, (x19 | x29.wrapping_shl(8u32 as u32)) | x21.wrapping_shl(16u32 as u32));
						}
						if t27 {
							let t28 = x5;
							x5 = x5.wrapping_add(1u32);
						}
						x30 = 0u32;
						x31 = 0u32;
						loop {
							if !(x31 < x19) { break; }
							x32 = (x0.wrapping_add((x15.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x31)))) as u64) as usize) as *const u32).read_unaligned();
							let mut t29: bool = x32 == 1u32;
							if !t29 {
								t29 = x32 == 4u32;
							}
							let mut t30: bool = t29;
							if !t30 {
								t30 = x32 == 5u32;
							}
							if t30 {
								x30 = x30 | 1u32.wrapping_shl(x31 as u32);
							}
							let t31 = x31;
							x31 = x31.wrapping_add(1u32);
						}
						let mut t32: bool = x17 == 1u32;
						if t32 {
							t32 = (x20.wrapping_shr(16u32 as u32) & 1u32) != 0u32;
						}
						let mut t33: bool = t32;
						if t33 {
							t33 = (x20 & 255u32) == 255u32;
						}
						let mut t34: bool = t33;
						if t34 {
							t34 = x30 != 0u32;
						}
						let mut t35: bool = t34;
						if t35 {
							t35 = i764692aa7deb6730(l, lid0, live, x0, x2, x3, x18, x19 | x30.wrapping_shl(16u32 as u32));
						}
						if t35 {
							let t36 = x5;
							x5 = x5.wrapping_add(1u32);
						}
						x15 = x15.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x19))));
						let t37 = x16;
						x16 = x16.wrapping_add(1u32);
					}
				}
				let t38 = x12;
				x12 = x12.wrapping_add(1u32);
			}
		}
		let t39 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `probe_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73db4e1a9f328985(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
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
			let t6 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t5, 208);
			let t7 = splat(3u32);
			let t8: R<1> = R([vceqq_u32(t6[0], t7[0])]);
			let t9 = ix_on(t3, t4);
			let t10 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t9, 208);
			let t11 = Z1;
			let t12: R<1> = R([vcneq_u32(t10[0], t11[0])]);
			let t13: R<1> = R([vandq_u32(t8[0], t12[0])]);
			t3 = R([vandq_u32(t3[0], t13[0])]);
			if !any(&t3) { break; }
			let mut t14 = Z1;
			let t15 = ix_on(t3, t4);
			let t16 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t15, 208);
			let t17 = splat(1u32);
			x1 = R([vsubq_u32(t16[0], t17[0])]);
			let t18 = ix_on(t3, t4);
			let t19 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t18, 208);
			x2 = R([vaddq_u32(t19[0], x1[0])]);
			let t20 = ix_on(t3, t4);
			let t21 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 208);
			let t22 = ix_on(t3, t4);
			let t23 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t22, 208);
			let t24 = splat(4u32);
			let t25: R<1> = R([vmulq_u32(t24[0], x1[0])]);
			let t26: R<1> = R([t25[0]]);
			let t27 = t23 + cat_w(t26, Z1);
			let t28 = t21 + t27;
			let t29 = lda_u32(t28, t3);
			let t30 = words1(t4);
			stj_u32(t3, t29, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t30[j] as usize * 208));
			let t31 = ix_on(t3, t4);
			let t32 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t31, 208);
			let t33: R<1> = R([vmulq_u32(t4[0], vdupq_n_u32(208))]);
			let t34: R<1> = R([vmulhiq_u32(t4[0], vdupq_n_u32(208))]);
			let t35 = cat_w(lo(t33), lo(t34));
			let t36 = splat64(x0b as usize as u64) + t35;
			let t37 = cat_w(lo(t36), hi(t36));
			let t38 = ibd9324792f64ff4f(l, lid0, t3, t37, x0b.wrapping_add(16u64 as usize), x0i, x2, t32);
			let t39 = splat(0i32 as u32);
			let t40: R<1> = R([vcneq_u32(t38[0], t39[0])]);
			let t41: R<1> = R([vbicq_u32(t3[0], t40[0])]);
			let mut t42: R<1> = t40;
			if any(&t41) {
				let t43: R<1> = R([vmulq_u32(t4[0], vdupq_n_u32(208))]);
				let t44: R<1> = R([vmulhiq_u32(t4[0], vdupq_n_u32(208))]);
				let t45 = cat_w(lo(t43), lo(t44));
				let t46 = splat64(x0b as usize as u64) + t45;
				let t47 = cat_w(lo(t46), hi(t46));
				let t48 = i9e01ca13784cd96d(l, lid0, t41, t47, x0b.wrapping_add(16u64 as usize), x0i, x2);
				t42 = R([vbslq_u32(t41[0], t48[0], t42[0])]);
			}
			let t49: R<1> = R([vandq_u32(t3[0], t42[0])]);
			if any(&t49) {
				t14 = R([vorrq_u32(t14[0], t49[0])]);
			}
			let t50: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t14[0])]);
			if any(&t50) {
				let t51 = ix_on(t50, t4);
				let t52 = ld_u64(x0b as *const u8, t51, 208);
				let t53 = ix_on(t50, t4);
				let t54 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t53, 208);
				let t55 = ix_on(t50, t4);
				let t56 = ld_u32(x0b.wrapping_add(144u64 as usize) as *const u8, t55, 208);
				let t57 = ifddab2a79b03268b(l, lid0, t50, t52, t54, t56, x0b.wrapping_add(16u64 as usize), x0i, x2);
				let t58: R<1> = R([vandq_u32(t50[0], t57[0])]);
				if any(&t58) {
					let t59 = ix_on(t58, t4);
					let t60 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t59, 208);
					i3209f188cf4be756(l, lid0, t58, t60, 1u32);
					res = R([vbslq_u32(t58[0], x2[0], res[0])]);
					live = R([vbicq_u32(live[0], t58[0])]);
				}
				let t61: R<1> = R([vbicq_u32(vandq_u32(t50[0], live[0]), t14[0])]);
				if any(&t61) {
					let t62 = ix_on(t61, t4);
					let t63 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t62, 208);
					i2582da0fffb99794(l, lid0, t61, t63, 1u32);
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
				let t68 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t67, 208);
				let t69 = ix_on(t65, t66);
				let t70 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t69, 208);
				let t71: R<1> = R([vcltq_u32(t68[0], t70[0])]);
				t65 = R([vandq_u32(t65[0], t71[0])]);
				if !any(&t65) { break; }
				let mut t72 = Z1;
				let t73 = ix_on(t65, t66);
				let t74 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t73, 208);
				let t75 = splat(1u32);
				let t76: R<1> = R([vceqq_u32(t74[0], t75[0])]);
				let mut t77 = Z1;
				let t78: R<1> = R([vandq_u32(t65[0], t76[0])]);
				let t79: R<1> = R([vbicq_u32(t65[0], t76[0])]);
				if any(&t78) {
					let t80 = ix_on(t78, t66);
					let t81 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t80, 208);
					let t82 = ix_on(t78, t66);
					let t83 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t82, 208);
					let t84 = ix_on(t78, t66);
					let t85 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t84, 208);
					let t86: R<1>;
					let t87 = bits(&t78);
					if t87.count_ones() <= 2 {
						let t88 = core::mem::transmute::<R<2>, [u32; 32]>(t81);
						let t89 = core::mem::transmute::<R<1>, [u32; 16]>(t83);
						let t90 = core::mem::transmute::<R<1>, [u32; 16]>(t85);
						let mut t91 = [0u32; 16];
						let mut t92 = t87;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = i865fa900732b7e2f(l, lid0, splat(u32::MAX), ((t88[16 + j] as u64) << 32 | t88[j] as u64) as usize as *const u8, 0u32, t89[j], t90[j]);
							t91[j] = t93;
						}
						t86 = core::mem::transmute::<[u32; 16], R<1>>(t91);
					} else {
						t86 = ibaa008ab1e0cd56f(l, lid0, t78, t81, 0u32, t83, t85);
					}
					t77 = R([vbslq_u32(t78[0], t86[0], t77[0])]);
				}
				if any(&t79) {
					let t94 = ix_on(t79, t66);
					let t95 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t94, 208);
					let t96 = splat(4u32);
					let t97: R<1> = R([vceqq_u32(t95[0], t96[0])]);
					let mut t98 = Z1;
					let t99: R<1> = R([vandq_u32(t79[0], t97[0])]);
					let t100: R<1> = R([vbicq_u32(t79[0], t97[0])]);
					if any(&t99) {
						let t101 = ix_on(t99, t66);
						let t102 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t101, 208);
						let t103: R<1>;
						let t104 = bits(&t99);
						if t104.count_ones() <= 2 {
							let t105 = core::mem::transmute::<R<1>, [u32; 16]>(t102);
							let mut t106 = [0u32; 16];
							let mut t107 = t104;
							while t107 != 0 {
								let j = t107.trailing_zeros() as usize;
								t107 &= t107 - 1;
								let t108 = i46bbd718f10b34e1(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t105[j]);
								t106[j] = t108;
							}
							t103 = core::mem::transmute::<[u32; 16], R<1>>(t106);
						} else {
							let t109: R<1> = R([vmulq_u32(t66[0], vdupq_n_u32(208))]);
							let t110: R<1> = R([vmulhiq_u32(t66[0], vdupq_n_u32(208))]);
							let t111 = cat_w(lo(t109), lo(t110));
							let t112 = splat64(x0b as usize as u64) + t111;
							let t113 = cat_w(lo(t112), hi(t112));
							t103 = i6f93f05bd9060bb2(l, lid0, t99, t113, t102);
						}
						t98 = R([vbslq_u32(t99[0], t103[0], t98[0])]);
					}
					if any(&t100) {
						let t114 = ix_on(t100, t66);
						let t115 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t114, 208);
						let t116 = splat(5u32);
						let t117: R<1> = R([vceqq_u32(t115[0], t116[0])]);
						let mut t118 = Z1;
						let t119: R<1> = R([vandq_u32(t100[0], t117[0])]);
						let t120: R<1> = R([vbicq_u32(t100[0], t117[0])]);
						if any(&t119) {
							let t121 = ix_on(t119, t66);
							let t122 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t121, 208);
							let t123 = ix_on(t119, t66);
							let t124 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(32u64 as usize) as *const u8, t123, 208);
							let t125 = ix_on(t119, t66);
							let t126 = ld_u32(x0b.wrapping_add(172u64 as usize) as *const u8, t125, 208);
							let t127: R<1> = R([t126[0]]);
							let t128 = t124 + cat_w(t127, Z1);
							let t129 = ix_on(t119, t66);
							let t130 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t129, 208);
							let t131: R<2>;
							let t132 = bits(&t119);
							if t132.count_ones() <= 2 {
								let t133 = core::mem::transmute::<R<2>, [u32; 32]>(t128);
								let t134 = core::mem::transmute::<R<1>, [u32; 16]>(t130);
								let mut t135 = [0u32; 32];
								let mut t136 = t132;
								while t136 != 0 {
									let j = t136.trailing_zeros() as usize;
									t136 &= t136 - 1;
									let t137 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t133[16 + j] as u64) << 32 | t133[j] as u64) as u64 as usize as *const u8, t134[j]);
									let t138: u64 = t137 as u64;
									t135[j] = t138 as u32;
									t135[16 + j] = (t138 >> 32) as u32;
								}
								t131 = core::mem::transmute::<[u32; 32], R<2>>(t135);
							} else {
								t131 = icfc42eae69312c46(l, lid0, t119, t128, t130);
							}
							let t139: R<1> = R([t131[0]]);
							let t140: R<1> = R([vaddq_u32(t122[0], t139[0])]);
							t118 = R([vbslq_u32(t119[0], t140[0], t118[0])]);
						}
						if any(&t120) {
							let t141 = ix_on(t120, t66);
							let t142 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t141, 208);
							t118 = R([vbslq_u32(t120[0], t142[0], t118[0])]);
						}
						t98 = R([vbslq_u32(t100[0], t118[0], t98[0])]);
					}
					t77 = R([vbslq_u32(t79[0], t98[0], t77[0])]);
				}
				x3 = t77;
				let t143 = ix_on(t65, t66);
				let t144 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t143, 208);
				let t145 = t144;
				let t146: R<1> = R([vaddq_u32(t144[0], t75[0])]);
				let t147 = words1(t66);
				stj_u32(t65, t146, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t147[j] as usize * 208));
				let t148 = ix_on(t65, t66);
				let t149 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t148, 208);
				let t150: R<1> = R([vcltq_u32(x3[0], t149[0])]);
				let t151 = ix_on(t65, t66);
				let t152 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(48u64 as usize) as *const u8, t151, 208);
				let t153: R<1> = R([vcgeq_u32(x3[0], t152[0])]);
				let t154: R<1> = R([vorrq_u32(t150[0], t153[0])]);
				let t155: R<1> = R([vandq_u32(t65[0], t154[0])]);
				if any(&t155) {
					t72 = R([vorrq_u32(t72[0], t155[0])]);
				}
				let t156: R<1> = R([vbicq_u32(vandq_u32(t65[0], live[0]), t72[0])]);
				if any(&t156) {
					let t157 = ix_on(t156, t66);
					let t158 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t157, 208);
					let t159 = Z1;
					let t160: R<1> = R([vceqq_u32(t158[0], t159[0])]);
					let t161: R<1> = R([vandq_u32(t156[0], t160[0])]);
					let mut t162: R<1> = t160;
					if any(&t161) {
						let t163 = ix_on(t161, t66);
						let t164 = ld_u32(x0b.wrapping_add(168u64 as usize) as *const u8, t163, 208);
						let t165: R<1> = R([vmulq_u32(t66[0], vdupq_n_u32(208))]);
						let t166: R<1> = R([vmulhiq_u32(t66[0], vdupq_n_u32(208))]);
						let t167 = cat_w(lo(t165), lo(t166));
						let t168 = splat64(x0b as usize as u64) + t167;
						let t169 = cat_w(lo(t168), hi(t168));
						let t170 = ibd9324792f64ff4f(l, lid0, t161, t169, x0b.wrapping_add(16u64 as usize), x0i, x3, t164);
						let t171 = splat(0i32 as u32);
						let t172: R<1> = R([vcneq_u32(t170[0], t171[0])]);
						t162 = R([vbslq_u32(t161[0], t172[0], t162[0])]);
					}
					let t173: R<1> = R([vandq_u32(t156[0], t162[0])]);
					if any(&t173) {
						let t174 = ix_on(t173, t66);
						let t175 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t174, 208);
						let t176 = words1(t66);
						stj_u32(t173, t175, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t176[j] as usize * 208));
						t72 = R([vorrq_u32(t72[0], t173[0])]);
					}
					let t177: R<1> = R([vbicq_u32(vandq_u32(t156[0], live[0]), t72[0])]);
					if any(&t177) {
						let t178 = ix_on(t177, t66);
						let t179 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t178, 208);
						let t180: R<1> = R([vmulq_u32(t66[0], vdupq_n_u32(208))]);
						let t181: R<1> = R([vmulhiq_u32(t66[0], vdupq_n_u32(208))]);
						let t182 = cat_w(lo(t180), lo(t181));
						let t183 = splat64(x0b as usize as u64) + t182;
						let t184 = cat_w(lo(t183), hi(t183));
						let t185 = ibd9324792f64ff4f(l, lid0, t177, t184, x0b.wrapping_add(16u64 as usize), x0i, x3, t179);
						let t186 = splat(0i32 as u32);
						let t187: R<1> = R([vcneq_u32(t185[0], t186[0])]);
						let t188: R<1> = R([vbicq_u32(t177[0], t187[0])]);
						let mut t189: R<1> = t187;
						if any(&t188) {
							let t190: R<1> = R([vmulq_u32(t66[0], vdupq_n_u32(208))]);
							let t191: R<1> = R([vmulhiq_u32(t66[0], vdupq_n_u32(208))]);
							let t192 = cat_w(lo(t190), lo(t191));
							let t193 = splat64(x0b as usize as u64) + t192;
							let t194 = cat_w(lo(t193), hi(t193));
							let t195 = i9e01ca13784cd96d(l, lid0, t188, t194, x0b.wrapping_add(16u64 as usize), x0i, x3);
							t189 = R([vbslq_u32(t188[0], t195[0], t189[0])]);
						}
						let t196: R<1> = R([vandq_u32(t177[0], t189[0])]);
						if any(&t196) {
							let t197 = ix_on(t196, t66);
							let t198 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t197, 208);
							i3209f188cf4be756(l, lid0, t196, t198, 1u32);
							t72 = R([vorrq_u32(t72[0], t196[0])]);
						}
						let t199: R<1> = R([vbicq_u32(vandq_u32(t177[0], live[0]), t72[0])]);
						if any(&t199) {
							let t200 = ix_on(t199, t66);
							let t201 = ld_u64(x0b as *const u8, t200, 208);
							let t202 = ix_on(t199, t66);
							let t203 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t202, 208);
							let t204 = ix_on(t199, t66);
							let t205 = ld_u32(x0b.wrapping_add(144u64 as usize) as *const u8, t204, 208);
							let t206 = ifddab2a79b03268b(l, lid0, t199, t201, t203, t205, x0b.wrapping_add(16u64 as usize), x0i, x3);
							let t207: R<1> = R([vandq_u32(t199[0], t206[0])]);
							if any(&t207) {
								let t208 = ix_on(t207, t66);
								let t209 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t208, 208);
								i3209f188cf4be756(l, lid0, t207, t209, 1u32);
								res = R([vbslq_u32(t207[0], x3[0], res[0])]);
								live = R([vbicq_u32(live[0], t207[0])]);
							}
							let t210: R<1> = R([vbicq_u32(vandq_u32(t199[0], live[0]), t72[0])]);
							if any(&t210) {
								let t211 = ix_on(t210, t66);
								let t212 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t211, 208);
								i2582da0fffb99794(l, lid0, t210, t212, 1u32);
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
				let t216 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t215, 208);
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
					let t222 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t221, 208);
					i73d32fbe91465145(l, lid0, t220, x0b, x0i, t222);
				}
			}
		}
		let t223: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	res
}

/// `wave_source_count_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73eb3fd03774fbb0(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `wv_rwalk`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i746ce0a589942106(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: bool, x3: R<2>, x4: R<1>, x5: bool) -> R<1> {
	let mut x16 = [[0u8; 208]; 16];
	let mut x30 = [[0u8; 208]; 16];
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut x40: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x17, mut x18, mut x19, mut x20, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x31, mut x33, mut x34, mut x35, mut x38, mut x39] = [Z1; 28];
	let [mut x21, mut x32] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 144);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 144);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x1);
	x6 = id498eff907f92423(l, lid0, live, t2, t5);
	let t6 = Z1;
	x7 = t6;
	let t7: R<1>;
	if x5 {
		let t8 = ix_on(live, t0);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 144);
		let t10 = i6b371e870e33c626(l, lid0, live, t9, x1);
		let t11 = splat(1u32);
		t7 = R([vsubq_u32(t10[0], t11[0])]);
	} else {
		t7 = splat(4294967295u32);
	}
	x8 = t7;
	let t12 = splat(4294967295u32);
	let t13: R<1> = R([vceqq_u32(x6[0], t12[0])]);
	let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
	{
		res = R([vbslq_u32(t14[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t14[0])]);
	}
	if any(&live) {
		let t15 = ix_on(live, t0);
		let t16 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t15, 144);
		let t17: R<1>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<2>, [u32; 32]>(t16);
			let t20 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t21 = [0u32; 16];
			let mut t22 = t18;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t19[16 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t20[j]);
				t21[j] = t23;
			}
			t17 = core::mem::transmute::<[u32; 16], R<1>>(t21);
		} else {
			t17 = i4e7f85ed6c92bde8(l, lid0, live, t16, x1);
		}
		let t24 = splat(2u32);
		let t25: R<1> = R([vcneq_u32(t17[0], t24[0])]);
		let t26: R<1> = R([vandq_u32(live[0], t25[0])]);
		if any(&t26) {
			let t27 = ix_on(t26, t0);
			let t28 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t27, 144);
			let t29: R<1>;
			let t30 = bits(&t26);
			if t30.count_ones() <= 2 {
				let t31 = core::mem::transmute::<R<2>, [u32; 32]>(t28);
				let t32 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t33 = [0u32; 16];
				let mut t34 = t30;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t31[16 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8, t32[j]);
					t33[j] = t35;
				}
				t29 = core::mem::transmute::<[u32; 16], R<1>>(t33);
			} else {
				t29 = i4e7f85ed6c92bde8(l, lid0, t26, t28, x1);
			}
			let t36 = ix_on(t26, t0);
			let t37 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t36, 144);
			let t38 = ix_on(t26, t0);
			let t39 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t38, 144);
			let t40 = ix_on(t26, t0);
			let t41 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t40, 144);
			let t42: R<1>;
			let t43 = bits(&t26);
			if t43.count_ones() <= 2 {
				let t44 = core::mem::transmute::<R<2>, [u32; 32]>(t39);
				let t45 = core::mem::transmute::<R<1>, [u32; 16]>(t41);
				let mut t46 = [0u32; 16];
				let mut t47 = t43;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t44[16 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j], 2u32);
					t46[j] = t48;
				}
				t42 = core::mem::transmute::<[u32; 16], R<1>>(t46);
			} else {
				t42 = i5eb6b67aede8ef98(l, lid0, t26, t39, t41, t24);
			}
			let t49: R<1> = R([t42[0]]);
			let t50 = t37 + cat_w(t49, Z1);
			let t51 = lda_u32(t50, t26);
			let t52: R<1>;
			let t53 = bits(&t26);
			if t53.count_ones() <= 2 {
				let t54 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let t55 = core::mem::transmute::<R<1>, [u32; 16]>(t29);
				let t56 = core::mem::transmute::<R<1>, [u32; 16]>(t51);
				let mut t57 = [0u32; 16];
				let mut t58 = t53;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					let t59 = i754bee682957cf06(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t54[j], t55[j], t56[j] as i32);
					t57[j] = t59;
				}
				t52 = core::mem::transmute::<[u32; 16], R<1>>(t57);
			} else {
				t52 = ifb2ef948ef033061(l, lid0, t26, x0b, x0i, x6, t29, t51);
			}
			x9 = t52;
			let t60 = ix_on(t26, t0);
			let t61 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t60, 144);
			let t62: R<1>;
			let t63 = bits(&t26);
			if t63.count_ones() <= 2 {
				let t64 = core::mem::transmute::<R<2>, [u32; 32]>(t61);
				let t65 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let mut t66 = [0u32; 16];
				let mut t67 = t63;
				while t67 != 0 {
					let j = t67.trailing_zeros() as usize;
					t67 &= t67 - 1;
					let t68: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
					let t69 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), ((t64[16 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t68, t65[j]);
					t66[j] = t69;
				}
				t62 = core::mem::transmute::<[u32; 16], R<1>>(t66);
			} else {
				t62 = ia3586671335efce3(l, lid0, t26, t61, x0b.wrapping_add(40u64 as usize), x0i, x6);
			}
			x10 = t62;
			let t70: R<1> = R([vceqq_u32(x9[0], t12[0])]);
			let t71: R<1> = R([vandq_u32(t26[0], t70[0])]);
			if any(&t71) {
				let t72: R<1> = R([vcneq_u32(x10[0], t12[0])]);
				let mut t73 = Z1;
				let t74: R<1> = R([vandq_u32(t71[0], t72[0])]);
				let t75: R<1> = R([vbicq_u32(t71[0], t72[0])]);
				if any(&t74) {
					let t76 = i009674e73a7f62bb(l, lid0, t74, x0b, x0i, x1, x10, x2, x3, x4, t6);
					t73 = R([vbslq_u32(t74[0], t76[0], t73[0])]);
				}
				{
					t73 = R([vbslq_u32(t75[0], t6[0], t73[0])]);
				}
				res = R([vbslq_u32(t71[0], t73[0], res[0])]);
				live = R([vbicq_u32(live[0], t71[0])]);
			}
			let t77: R<1> = R([vandq_u32(t26[0], live[0])]);
			if any(&t77) {
				let t78 = ix_on(t77, t0);
				let t79 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t78, 144);
				let t80: R<1>;
				let t81 = bits(&t77);
				if t81.count_ones() <= 2 {
					let t82 = core::mem::transmute::<R<2>, [u32; 32]>(t79);
					let t83 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
					let mut t84 = [0u32; 16];
					let mut t85 = t81;
					while t85 != 0 {
						let j = t85.trailing_zeros() as usize;
						t85 &= t85 - 1;
						let t86 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t82[16 + j] as u64) << 32 | t82[j] as u64) as usize as *const u8, t83[j]);
						t84[j] = t86;
					}
					t80 = core::mem::transmute::<[u32; 16], R<1>>(t84);
				} else {
					t80 = i4e7f85ed6c92bde8(l, lid0, t77, t79, x1);
				}
				let t87 = splat(4u32);
				x11 = R([vceqq_u32(t80[0], t87[0])]);
				let t88 = ix_on(t77, t0);
				let t89 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t88, 144);
				let t90: R<1>;
				let t91 = bits(&t77);
				if t91.count_ones() <= 2 {
					let t92 = core::mem::transmute::<R<2>, [u32; 32]>(t89);
					let t93 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
					let mut t94 = [0u32; 16];
					let mut t95 = t91;
					while t95 != 0 {
						let j = t95.trailing_zeros() as usize;
						t95 &= t95 - 1;
						let t96 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t92[16 + j] as u64) << 32 | t92[j] as u64) as usize as *const u8, t93[j], 2u32);
						t94[j] = t96;
					}
					t90 = core::mem::transmute::<[u32; 16], R<1>>(t94);
				} else {
					t90 = i5fc9e3d704c246fd(l, lid0, t77, t89, x6, 2u32);
				}
				x12 = t90;
				let t97: R<1> = R([vceqq_u32(x12[0], t12[0])]);
				let t98: R<1> = R([vandq_u32(x11[0], t97[0])]);
				let t99: R<1> = R([vandq_u32(t77[0], t98[0])]);
				{
					res = R([vbslq_u32(t99[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t99[0])]);
				}
				let t100: R<1> = R([vandq_u32(t77[0], live[0])]);
				if any(&t100) {
					let mut t101 = Z1;
					let t102: R<1> = R([vandq_u32(t100[0], x11[0])]);
					let t103: R<1> = R([vbicq_u32(t100[0], x11[0])]);
					if any(&t102) {
						let t104 = ix_on(t102, t0);
						let t105 = ld_u64(x0b as *const u8, t104, 144);
						let t106: R<1>;
						let t107 = bits(&t102);
						if t107.count_ones() <= 2 {
							let t108 = core::mem::transmute::<R<2>, [u32; 32]>(t105);
							let t109 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
							let mut t110 = [0u32; 16];
							let mut t111 = t107;
							while t111 != 0 {
								let j = t111.trailing_zeros() as usize;
								t111 &= t111 - 1;
								let t112 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t108[16 + j] as u64) << 32 | t108[j] as u64) as usize as *const u8, t109[j]);
								t110[j] = vgetq_lane_u32::<0>(t112[0]);
							}
							t106 = core::mem::transmute::<[u32; 16], R<1>>(t110);
						} else {
							t106 = i1076c85d08a18ff8(l, lid0, t102, t105, x12);
						}
						t101 = R([vbslq_u32(t102[0], t106[0], t101[0])]);
					}
					{
						t101 = R([vbslq_u32(t103[0], t6[0], t101[0])]);
					}
					x13 = t101;
					let t113 = ix_on(t100, t0);
					let t114 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t113, 144);
					let t115: R<1>;
					let t116 = bits(&t100);
					if t116.count_ones() <= 2 {
						let t117 = core::mem::transmute::<R<2>, [u32; 32]>(t114);
						let t118 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
						let mut t119 = [0u32; 16];
						let mut t120 = t116;
						while t120 != 0 {
							let j = t120.trailing_zeros() as usize;
							t120 &= t120 - 1;
							let t121: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
							let t122 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), ((t117[16 + j] as u64) << 32 | t117[j] as u64) as usize as *const u8, t121, t118[j]);
							t119[j] = t122;
						}
						t115 = core::mem::transmute::<[u32; 16], R<1>>(t119);
					} else {
						t115 = ia3586671335efce3(l, lid0, t100, t114, x0b.wrapping_add(40u64 as usize), x0i, x6);
					}
					x14 = t115;
					let t123 = ix_on(t100, t0);
					let t124 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t123, 144);
					let t125: R<1>;
					let t126 = bits(&t100);
					if t126.count_ones() <= 2 {
						let t127 = core::mem::transmute::<R<2>, [u32; 32]>(t124);
						let t128 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
						let mut t129 = [0u32; 16];
						let mut t130 = t126;
						while t130 != 0 {
							let j = t130.trailing_zeros() as usize;
							t130 &= t130 - 1;
							let t131 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t127[16 + j] as u64) << 32 | t127[j] as u64) as usize as *const u8, t128[j]);
							t129[j] = t131;
						}
						t125 = core::mem::transmute::<[u32; 16], R<1>>(t129);
					} else {
						t125 = i4e7f85ed6c92bde8(l, lid0, t100, t124, x1);
					}
					let t132 = splat(3u32);
					let t133: R<1> = R([vceqq_u32(t125[0], t132[0])]);
					let t134: R<1> = R([vandq_u32(t100[0], t133[0])]);
					let mut t135: R<1> = t133;
					if any(&t134) {
						let t136 = ix_on(t134, t0);
						let t137 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t136, 144);
						let t138 = ix_on(t134, t0);
						let t139 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t138, 144);
						let t140 = ix_on(t134, t0);
						let t141 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t140, 144);
						let t142: R<1>;
						let t143 = bits(&t134);
						if t143.count_ones() <= 2 {
							let t144 = core::mem::transmute::<R<2>, [u32; 32]>(t139);
							let t145 = core::mem::transmute::<R<1>, [u32; 16]>(t141);
							let mut t146 = [0u32; 16];
							let mut t147 = t143;
							while t147 != 0 {
								let j = t147.trailing_zeros() as usize;
								t147 &= t147 - 1;
								let t148 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t144[16 + j] as u64) << 32 | t144[j] as u64) as usize as *const u8, t145[j], 2u32);
								t146[j] = t148;
							}
							t142 = core::mem::transmute::<[u32; 16], R<1>>(t146);
						} else {
							t142 = i5eb6b67aede8ef98(l, lid0, t134, t139, t141, t24);
						}
						let t149: R<1> = R([t142[0]]);
						let t150 = t137 + cat_w(t149, Z1);
						let t151 = lda_u32(t150, t134);
						let t152 = splat(0i32 as u32);
						let t153: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t151[0]), vreinterpretq_s32_u32(t152[0]))]);
						t135 = R([vbslq_u32(t134[0], t153[0], t135[0])]);
					}
					x15 = t135;
					let t154 = i812dae20d3ab98a9(l, lid0, t100, x0b, x0i, x1, x6, x9);
					let t155 = core::mem::transmute::<R<1>, [u32; 16]>(t100);
					for j in 0..16 { if t155[j] != 0 { core::ptr::copy(((t154.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x16.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
					i96d1e0de7cb84be8(l, lid0, t100, x0b, x0i, x16.as_mut_ptr() as *const u8, 0u32, x1, x6, x14);
					x17 = i73db4e1a9f328985(l, lid0, t100, x16.as_mut_ptr() as *const u8, 0u32);
					let mut t156 = t100;
					loop {
						let t157: R<1> = R([vcneq_u32(x17[0], t12[0])]);
						t156 = R([vandq_u32(t156[0], t157[0])]);
						if !any(&t156) { break; }
						let mut t158 = Z1;
						let t159: R<1> = R([vandq_u32(t156[0], x11[0])]);
						let mut t160: R<1> = x11;
						if any(&t159) {
							let t161: R<1> = R([vcgeq_u32(x17[0], x13[0])]);
							let t162: R<1> = R([vbicq_u32(t159[0], t161[0])]);
							let mut t163: R<1> = t161;
							if any(&t162) {
								let t164 = ix_on(t162, t0);
								let t165 = ld_u64(x0b as *const u8, t164, 144);
								let t166 = i7bc7563cee853aa9(l, lid0, t162, t165, x12, x17);
								let t167: R<1> = R([vmvnq_u32(t166[0])]);
								t163 = R([vbslq_u32(t162[0], t167[0], t163[0])]);
							}
							t160 = R([vbslq_u32(t159[0], t163[0], t160[0])]);
						}
						let t168: R<1> = R([vandq_u32(t156[0], t160[0])]);
						if any(&t168) {
							t158 = R([vorrq_u32(t158[0], t168[0])]);
						}
						let t169: R<1> = R([vbicq_u32(vandq_u32(t156[0], live[0]), t158[0])]);
						if any(&t169) {
							let t170 = i2d8cc27614846449(l, lid0, t169, x0b, x0i, x1, x6, x9, x17);
							let t171: R<1> = R([vmvnq_u32(t170[0])]);
							let t172: R<1> = R([vandq_u32(t169[0], t171[0])]);
							if any(&t172) {
								t158 = R([vorrq_u32(t158[0], t172[0])]);
							}
							let t173: R<1> = R([vbicq_u32(vandq_u32(t169[0], live[0]), t158[0])]);
							if any(&t173) {
								let t174: R<1> = R([vcneq_u32(x14[0], t12[0])]);
								let t175: R<1> = R([vandq_u32(t173[0], t174[0])]);
								let mut t176: R<1> = t174;
								if any(&t175) {
									let t177 = ix_on(t175, t0);
									let t178 = ld_u64(x0b as *const u8, t177, 144);
									let t179 = ix_on(t175, t0);
									let t180 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t179, 144);
									let t181 = ib8f5bea5a68c8932(l, lid0, t175, t178, t180, x0b.wrapping_add(40u64 as usize), x0i, x6, x14, x9, x17, x15);
									let t182: R<1> = R([vmvnq_u32(t181[0])]);
									t176 = R([vbslq_u32(t175[0], t182[0], t176[0])]);
								}
								let t183: R<1> = R([vandq_u32(t173[0], t176[0])]);
								if any(&t183) {
									t158 = R([vorrq_u32(t158[0], t183[0])]);
								}
								let t184: R<1> = R([vbicq_u32(vandq_u32(t173[0], live[0]), t158[0])]);
								if any(&t184) {
									let t185: R<1>;
									let t186 = bits(&t184);
									if t186.count_ones() <= 2 {
										let t187 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
										let t188 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
										let t189 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
										let t190 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
										let t191 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
										let mut t192 = [0u32; 16];
										let mut t193 = t186;
										while t193 != 0 {
											let j = t193.trailing_zeros() as usize;
											t193 &= t193 - 1;
											let t194 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t187[j], t188[j], 1i32, ((t189[16 + j] as u64) << 32 | t189[j] as u64) as usize as *const u8, t190[j], t191[j]);
											t192[j] = t194;
										}
										t185 = core::mem::transmute::<[u32; 16], R<1>>(t192);
									} else {
										let t195 = splat(1i32 as u32);
										t185 = i87a2579a8ffd56c5(l, lid0, t184, x0b, x0i, x1, x17, t195, x3, x4, x7);
									}
									x7 = R([vbslq_u32(t184[0], t185[0], x7[0])]);
									if x2 {
										res = R([vbslq_u32(t184[0], x7[0], res[0])]);
										live = R([vbicq_u32(live[0], t184[0])]);
									}
								}
							}
						}
						let t196: R<1> = R([vandq_u32(t156[0], live[0])]);
						let t197 = i73db4e1a9f328985(l, lid0, t196, x16.as_mut_ptr() as *const u8, 0u32);
						x17 = R([vbslq_u32(t196[0], t197[0], x17[0])]);
						t156 = R([vandq_u32(t156[0], live[0])]);
					}
					let t198: R<1> = R([vandq_u32(t100[0], live[0])]);
					if any(&t198) {
						let t199: R<1> = R([vcneq_u32(x14[0], t12[0])]);
						let mut t200 = Z1;
						let t201: R<1> = R([vandq_u32(t198[0], t199[0])]);
						let t202: R<1> = R([vbicq_u32(t198[0], t199[0])]);
						if any(&t201) {
							let t203 = i009674e73a7f62bb(l, lid0, t201, x0b, x0i, x1, x14, x2, x3, x4, x7);
							t200 = R([vbslq_u32(t201[0], t203[0], t200[0])]);
						}
						{
							t200 = R([vbslq_u32(t202[0], x7[0], t200[0])]);
						}
						res = R([vbslq_u32(t198[0], t200[0], res[0])]);
						live = R([vbicq_u32(live[0], t198[0])]);
					}
				}
			}
		}
		if any(&live) {
			let t204 = ix_on(live, t0);
			let t205 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t204, 144);
			let t206: R<1>;
			let t207 = bits(&live);
			if t207.count_ones() <= 2 {
				let t208 = core::mem::transmute::<R<2>, [u32; 32]>(t205);
				let t209 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let mut t210 = [0u32; 16];
				let mut t211 = t207;
				while t211 != 0 {
					let j = t211.trailing_zeros() as usize;
					t211 &= t211 - 1;
					let t212: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
					let t213 = i9485cf7ab08bfcc9(l, lid0, splat(u32::MAX), ((t208[16 + j] as u64) << 32 | t208[j] as u64) as usize as *const u8, t212, t209[j]);
					t210[j] = t213;
				}
				t206 = core::mem::transmute::<[u32; 16], R<1>>(t210);
			} else {
				t206 = i9de3ebb6eb66c3a8(l, lid0, live, t205, x0b.wrapping_add(40u64 as usize), x0i, x6);
			}
			x18 = t206;
			let t214: R<1> = R([vcneq_u32(x18[0], t12[0])]);
			let t215: R<1> = R([vandq_u32(live[0], t214[0])]);
			if any(&t215) {
				let t216: R<1>;
				let t217 = bits(&t215);
				if t217.count_ones() <= 2 {
					let t218 = core::mem::transmute::<R<1>, [u32; 16]>(x18);
					let mut t219 = [0u32; 16];
					let mut t220 = t217;
					while t220 != 0 {
						let j = t220.trailing_zeros() as usize;
						t220 &= t220 - 1;
						let t221: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
						let t222 = i652e6620f433241a(l, lid0, splat(u32::MAX), t221, t218[j]);
						t219[j] = t222;
					}
					t216 = core::mem::transmute::<[u32; 16], R<1>>(t219);
				} else {
					t216 = i6690f53b58199138(l, lid0, t215, x0b.wrapping_add(40u64 as usize), x0i, x18);
				}
				x19 = t216;
				let t223: R<1>;
				let t224 = bits(&t215);
				if t224.count_ones() <= 2 {
					let t225 = core::mem::transmute::<R<1>, [u32; 16]>(x18);
					let mut t226 = [0u32; 16];
					let mut t227 = t224;
					while t227 != 0 {
						let j = t227.trailing_zeros() as usize;
						t227 &= t227 - 1;
						let t228: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
						let t229 = i7081941516efe9cd(l, lid0, splat(u32::MAX), t228, t225[j]);
						t226[j] = t229;
					}
					t223 = core::mem::transmute::<[u32; 16], R<1>>(t226);
				} else {
					t223 = id5eba206e02f9d0a(l, lid0, t215, x0b.wrapping_add(40u64 as usize), x0i, x18);
				}
				x20 = t223;
				let t230: R<1> = R([vcgeq_u32(x19[0], x20[0])]);
				let t231: R<1> = R([vandq_u32(t215[0], t230[0])]);
				{
					res = R([vbslq_u32(t231[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t231[0])]);
				}
				let t232: R<1> = R([vandq_u32(t215[0], live[0])]);
				if any(&t232) {
					let t233 = ix_on(t232, t0);
					let t234 = ld_u64(x0b as *const u8, t233, 144);
					let t235: R<2>;
					let t236 = bits(&t232);
					if t236.count_ones() <= 2 {
						let t237 = core::mem::transmute::<R<2>, [u32; 32]>(t234);
						let t238 = core::mem::transmute::<R<1>, [u32; 16]>(x18);
						let mut t239 = [0u32; 32];
						let mut t240 = t236;
						while t240 != 0 {
							let j = t240.trailing_zeros() as usize;
							t240 &= t240 - 1;
							let t241: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
							let t242 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), ((t237[16 + j] as u64) << 32 | t237[j] as u64) as usize as *const u8, t241, t238[j]);
							let t243: u64 = t242 as usize as u64;
							t239[j] = t243 as u32;
							t239[16 + j] = (t243 >> 32) as u32;
						}
						t235 = core::mem::transmute::<[u32; 32], R<2>>(t239);
					} else {
						t235 = i60f36124f4439fa2(l, lid0, t232, t234, x0b.wrapping_add(40u64 as usize), x0i, x18);
					}
					x21 = t235;
					let t244 = addrs_w(x21, t232);
					x22 = x19;
					let mut t245 = t232;
					loop {
						let t246: R<1> = R([vcltq_u32(x22[0], x20[0])]);
						t245 = R([vandq_u32(t245[0], t246[0])]);
						if !any(&t245) { break; }
						let mut t247 = Z1;
						let t248 = ix_on(t245, t0);
						let t249 = ld_u64(x0b as *const u8, t248, 144);
						let t250: R<2>;
						let t251 = bits(&t245);
						if t251.count_ones() <= 2 {
							let t252 = core::mem::transmute::<R<2>, [u32; 32]>(t249);
							let mut t253 = [0u32; 32];
							let mut t254 = t251;
							while t254 != 0 {
								let j = t254.trailing_zeros() as usize;
								t254 &= t254 - 1;
								let t255 = i3190d2aeec91e013(l, lid0, splat(u32::MAX), ((t252[16 + j] as u64) << 32 | t252[j] as u64) as usize as *const u8);
								let t256: u64 = t255 as usize as u64;
								t253[j] = t256 as u32;
								t253[16 + j] = (t256 >> 32) as u32;
							}
							t250 = core::mem::transmute::<[u32; 32], R<2>>(t253);
						} else {
							t250 = i524ceb8a82eb5d04(l, lid0, t245, t249);
						}
						i3209f188cf4be756(l, lid0, t245, t250, 1u32);
						let t257 = ic65a026c2c5dcf52(l, lid0, t245, x0b, x0i, x1, x21, x22);
						let t258: R<1> = R([vmvnq_u32(t257[0])]);
						let t259: R<1> = R([vandq_u32(t245[0], t258[0])]);
						if any(&t259) {
							t247 = R([vorrq_u32(t247[0], t259[0])]);
						}
						let t260: R<1> = R([vbicq_u32(vandq_u32(t245[0], live[0]), t247[0])]);
						if any(&t260) {
							let t261: R<1>;
							let t262 = bits(&t260);
							if t262.count_ones() <= 2 {
								let t263 = core::mem::transmute::<R<2>, [u32; 32]>(x21);
								let t264 = core::mem::transmute::<R<1>, [u32; 16]>(x22);
								let mut t265 = [0u32; 16];
								let mut t266 = t262;
								while t266 != 0 {
									let j = t266.trailing_zeros() as usize;
									t266 &= t266 - 1;
									let t267 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t263[16 + j] as u64) << 32 | t263[j] as u64) as usize as *const u8, t264[j]);
									t265[j] = t267 as u32;
								}
								t261 = core::mem::transmute::<[u32; 16], R<1>>(t265);
							} else {
								t261 = i1c16358baa90b734(l, lid0, t260, x21, x22);
							}
							let t268: R<1>;
							let t269 = bits(&t260);
							if t269.count_ones() <= 2 {
								let t270 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
								let t271 = core::mem::transmute::<R<1>, [u32; 16]>(x22);
								let t272 = core::mem::transmute::<R<1>, [u32; 16]>(t261);
								let t273 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
								let t274 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
								let t275 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
								let mut t276 = [0u32; 16];
								let mut t277 = t269;
								while t277 != 0 {
									let j = t277.trailing_zeros() as usize;
									t277 &= t277 - 1;
									let t278 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t270[j], t271[j], t272[j] as i32, ((t273[16 + j] as u64) << 32 | t273[j] as u64) as usize as *const u8, t274[j], t275[j]);
									t276[j] = t278;
								}
								t268 = core::mem::transmute::<[u32; 16], R<1>>(t276);
							} else {
								t268 = i87a2579a8ffd56c5(l, lid0, t260, x0b, x0i, x1, x22, t261, x3, x4, x7);
							}
							x7 = R([vbslq_u32(t260[0], t268[0], x7[0])]);
							if x2 {
								res = R([vbslq_u32(t260[0], x7[0], res[0])]);
								live = R([vbicq_u32(live[0], t260[0])]);
							}
						}
						let t279: R<1> = R([vandq_u32(t245[0], live[0])]);
						let t280 = x22;
						x22 = R([vsubq_u32(x22[0], t279[0])]);
						t245 = R([vandq_u32(t245[0], live[0])]);
					}
					let t281: R<1> = R([vandq_u32(t232[0], live[0])]);
					if any(&t281) {
						res = R([vbslq_u32(t281[0], x7[0], res[0])]);
						live = R([vbicq_u32(live[0], t281[0])]);
					}
				}
			}
			if any(&live) {
				let t282: R<1>;
				let t283 = bits(&live);
				if t283.count_ones() <= 2 {
					let mut t284 = [0u32; 16];
					let mut t285 = t283;
					while t285 != 0 {
						let j = t285.trailing_zeros() as usize;
						t285 &= t285 - 1;
						let t286: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
						let t287 = i1f502b1cead83b08(l, lid0, splat(u32::MAX), t286);
						t284[j] = if t287 { u32::MAX } else { 0 };
					}
					t282 = core::mem::transmute::<[u32; 16], R<1>>(t284);
				} else {
					t282 = i880963914f6e299e(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t288: R<1> = R([vmvnq_u32(t282[0])]);
				let t289: R<1> = R([vandq_u32(live[0], t288[0])]);
				{
					res = R([vbslq_u32(t289[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t289[0])]);
				}
				if any(&live) {
					let t290 = ix_on(live, t0);
					let t291 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t290, 144);
					let t292: R<1>;
					let t293 = bits(&live);
					if t293.count_ones() <= 2 {
						let t294 = core::mem::transmute::<R<2>, [u32; 32]>(t291);
						let t295 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
						let mut t296 = [0u32; 16];
						let mut t297 = t293;
						while t297 != 0 {
							let j = t297.trailing_zeros() as usize;
							t297 &= t297 - 1;
							let t298 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t294[16 + j] as u64) << 32 | t294[j] as u64) as usize as *const u8, t295[j], 2u32);
							t296[j] = t298;
						}
						t292 = core::mem::transmute::<[u32; 16], R<1>>(t296);
					} else {
						t292 = i5fc9e3d704c246fd(l, lid0, live, t291, x6, 2u32);
					}
					x23 = R([vbslq_u32(live[0], t292[0], x23[0])]);
					let t299 = ix_on(live, t0);
					let t300 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t299, 144);
					let t301: R<1>;
					let t302 = bits(&live);
					if t302.count_ones() <= 2 {
						let t303 = core::mem::transmute::<R<2>, [u32; 32]>(t300);
						let t304 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
						let mut t305 = [0u32; 16];
						let mut t306 = t302;
						while t306 != 0 {
							let j = t306.trailing_zeros() as usize;
							t306 &= t306 - 1;
							let t307 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t303[16 + j] as u64) << 32 | t303[j] as u64) as usize as *const u8, t304[j], 3u32);
							t305[j] = t307;
						}
						t301 = core::mem::transmute::<[u32; 16], R<1>>(t305);
					} else {
						t301 = i5fc9e3d704c246fd(l, lid0, live, t300, x6, 3u32);
					}
					x24 = t301;
					let t308 = ix_on(live, t0);
					let t309 = ld_u64(x0b as *const u8, t308, 144);
					let t310: R<1>;
					let t311 = bits(&live);
					if t311.count_ones() <= 2 {
						let t312 = core::mem::transmute::<R<2>, [u32; 32]>(t309);
						let t313 = core::mem::transmute::<R<1>, [u32; 16]>(x23);
						let mut t314 = [0u32; 16];
						let mut t315 = t311;
						while t315 != 0 {
							let j = t315.trailing_zeros() as usize;
							t315 &= t315 - 1;
							let t316 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t312[16 + j] as u64) << 32 | t312[j] as u64) as usize as *const u8, t313[j]);
							t314[j] = vgetq_lane_u32::<0>(t316[0]);
						}
						t310 = core::mem::transmute::<[u32; 16], R<1>>(t314);
					} else {
						t310 = i1076c85d08a18ff8(l, lid0, live, t309, x23);
					}
					x25 = t310;
					let t317 = ix_on(live, t0);
					let t318 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t317, 144);
					let t319: R<1>;
					let t320 = bits(&live);
					if t320.count_ones() <= 2 {
						let t321 = core::mem::transmute::<R<2>, [u32; 32]>(t318);
						let t322 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
						let mut t323 = [0u32; 16];
						let mut t324 = t320;
						while t324 != 0 {
							let j = t324.trailing_zeros() as usize;
							t324 &= t324 - 1;
							let t325 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t321[16 + j] as u64) << 32 | t321[j] as u64) as usize as *const u8, t322[j]);
							t323[j] = if t325 { u32::MAX } else { 0 };
						}
						t319 = core::mem::transmute::<[u32; 16], R<1>>(t323);
					} else {
						t319 = i9b718872bf565273(l, lid0, live, t318, x1);
					}
					let mut t326 = Z1;
					let t327: R<1> = R([vandq_u32(live[0], t319[0])]);
					let t328: R<1> = R([vbicq_u32(live[0], t319[0])]);
					{
						let t329 = splat((-1i32) as u32);
						t326 = R([vbslq_u32(t327[0], t329[0], t326[0])]);
					}
					{
						let t330 = splat(1i32 as u32);
						t326 = R([vbslq_u32(t328[0], t330[0], t326[0])]);
					}
					x26 = t326;
					let t331: R<1>;
					let t332 = bits(&live);
					if t332.count_ones() <= 2 {
						let mut t333 = [0u32; 16];
						let mut t334 = t332;
						while t334 != 0 {
							let j = t334.trailing_zeros() as usize;
							t334 &= t334 - 1;
							let t335 = ia9bb32a5b1fddf7b(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)));
							t333[j] = vgetq_lane_u32::<0>(t335[0]);
						}
						t331 = core::mem::transmute::<[u32; 16], R<1>>(t333);
					} else {
						t331 = i3131f3cc69fa35dd(l, lid0, live, x0b, x0i);
					}
					x27 = R([vbslq_u32(live[0], t331[0], x27[0])]);
					let t336: R<1>;
					let t337 = bits(&live);
					if t337.count_ones() <= 2 {
						let t338 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
						let t339 = core::mem::transmute::<R<1>, [u32; 16]>(x27);
						let mut t340 = [0u32; 16];
						let mut t341 = t337;
						while t341 != 0 {
							let j = t341.trailing_zeros() as usize;
							t341 &= t341 - 1;
							let t342: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
							let t343 = if9baf0ef4d8a2ea8(l, lid0, splat(u32::MAX), t342, t338[j] as i32, t339[j] != 0);
							t340[j] = if t343 { u32::MAX } else { 0 };
						}
						t336 = core::mem::transmute::<[u32; 16], R<1>>(t340);
					} else {
						t336 = i66fbb463a08bfaf3(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x26, x27);
					}
					x28 = t336;
					let t344: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x26[0])))]);
					let t345: R<1>;
					let t346 = bits(&live);
					if t346.count_ones() <= 2 {
						let t347 = core::mem::transmute::<R<1>, [u32; 16]>(t344);
						let t348 = core::mem::transmute::<R<1>, [u32; 16]>(x27);
						let mut t349 = [0u32; 16];
						let mut t350 = t346;
						while t350 != 0 {
							let j = t350.trailing_zeros() as usize;
							t350 &= t350 - 1;
							let t351: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
							let t352 = if9baf0ef4d8a2ea8(l, lid0, splat(u32::MAX), t351, t347[j] as i32, t348[j] != 0);
							t349[j] = if t352 { u32::MAX } else { 0 };
						}
						t345 = core::mem::transmute::<[u32; 16], R<1>>(t349);
					} else {
						t345 = i66fbb463a08bfaf3(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t344, x27);
					}
					x29 = t345;
					let t353: R<1> = R([vceqq_u32(x24[0], t12[0])]);
					let t354: R<1> = R([vandq_u32(live[0], t353[0])]);
					if any(&t354) {
						let t355: R<1> = R([vceqq_u32(x23[0], t12[0])]);
						let t356: R<1> = R([vmvnq_u32(x29[0])]);
						let t357: R<1> = R([vorrq_u32(t355[0], t356[0])]);
						let t358: R<1> = R([vandq_u32(t354[0], t357[0])]);
						{
							res = R([vbslq_u32(t358[0], t6[0], res[0])]);
							live = R([vbicq_u32(live[0], t358[0])]);
						}
						let t359: R<1> = R([vandq_u32(t354[0], live[0])]);
						if any(&t359) {
							let t360 = ix_on(t359, t0);
							let t361 = ld_u64(x0b as *const u8, t360, 144);
							let t362 = i808dbb2f1da53745(l, lid0, t359, t361, x23);
							let t363 = core::mem::transmute::<R<1>, [u32; 16]>(t359);
							for j in 0..16 { if t363[j] != 0 { core::ptr::copy(((t362.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x30.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							x31 = i73db4e1a9f328985(l, lid0, t359, x30.as_mut_ptr() as *const u8, 0u32);
							let mut t364 = t359;
							loop {
								let t365: R<1> = R([vcneq_u32(x31[0], t12[0])]);
								t364 = R([vandq_u32(t364[0], t365[0])]);
								if !any(&t364) { break; }
								let mut t366 = Z1;
								let t367 = i1040417396d2dc6f(l, lid0, t364, x0b, x0i, x1, x6, x23, x31, x8);
								let t368: R<1> = R([vmvnq_u32(t367[0])]);
								let t369: R<1> = R([vbicq_u32(t364[0], t368[0])]);
								let mut t370: R<1> = t368;
								if any(&t369) {
									let t371 = i0dbe5508a4e1a303(l, lid0, t369, x0b, x0i, x1, x6, x31, -1i32);
									let t372: R<1> = R([vmvnq_u32(t371[0])]);
									t370 = R([vbslq_u32(t369[0], t372[0], t370[0])]);
								}
								let t373: R<1> = R([vandq_u32(t364[0], t370[0])]);
								if any(&t373) {
									t366 = R([vorrq_u32(t366[0], t373[0])]);
								}
								let t374: R<1> = R([vbicq_u32(vandq_u32(t364[0], live[0]), t366[0])]);
								if any(&t374) {
									let t375: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x26[0])))]);
									let t376 = i98a2f17c4d997a6e(l, lid0, t374, x0b, x0i, x1, x6, x5, x31, t375, x23, x3, x4, x7);
									x7 = R([vbslq_u32(t374[0], t376[0], x7[0])]);
									let t377: R<1> = R([vcgtq_u32(x7[0], t6[0])]);
									let t378: R<1> = R([vandq_u32(vdupq_n_u32(if x2 { u32::MAX } else { 0 }), t377[0])]);
									let t379: R<1> = R([vandq_u32(t374[0], t378[0])]);
									{
										res = R([vbslq_u32(t379[0], x7[0], res[0])]);
										live = R([vbicq_u32(live[0], t379[0])]);
									}
								}
								let t380: R<1> = R([vandq_u32(t364[0], live[0])]);
								let t381 = i73db4e1a9f328985(l, lid0, t380, x30.as_mut_ptr() as *const u8, 0u32);
								x31 = R([vbslq_u32(t380[0], t381[0], x31[0])]);
								t364 = R([vandq_u32(t364[0], live[0])]);
							}
							let t382: R<1> = R([vandq_u32(t359[0], live[0])]);
							if any(&t382) {
								res = R([vbslq_u32(t382[0], x7[0], res[0])]);
								live = R([vbicq_u32(live[0], t382[0])]);
							}
						}
					}
					if any(&live) {
						let t383 = ix_on(live, t0);
						let t384 = ld_u64(x0b as *const u8, t383, 144);
						let t385: R<2>;
						let t386 = bits(&live);
						if t386.count_ones() <= 2 {
							let t387 = core::mem::transmute::<R<2>, [u32; 32]>(t384);
							let mut t388 = [0u32; 32];
							let mut t389 = t386;
							while t389 != 0 {
								let j = t389.trailing_zeros() as usize;
								t389 &= t389 - 1;
								let t390 = i3190d2aeec91e013(l, lid0, splat(u32::MAX), ((t387[16 + j] as u64) << 32 | t387[j] as u64) as usize as *const u8);
								let t391: u64 = t390 as usize as u64;
								t388[j] = t391 as u32;
								t388[16 + j] = (t391 >> 32) as u32;
							}
							t385 = core::mem::transmute::<[u32; 32], R<2>>(t388);
						} else {
							t385 = i524ceb8a82eb5d04(l, lid0, live, t384);
						}
						x32 = t385;
						let t392 = addrs_w(x32, live);
						x33 = R([vbslq_u32(live[0], x25[0], x33[0])]);
						let mut t393 = Z1;
						let t394: R<1> = R([vandq_u32(live[0], x28[0])]);
						let t395: R<1> = R([vbicq_u32(live[0], x28[0])]);
						if any(&t394) {
							let t396 = ix_on(t394, t0);
							let t397 = ld_u64(x0b as *const u8, t396, 144);
							let t398: R<1>;
							let t399 = bits(&t394);
							if t399.count_ones() <= 2 {
								let t400 = core::mem::transmute::<R<2>, [u32; 32]>(t397);
								let t401 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
								let mut t402 = [0u32; 16];
								let mut t403 = t399;
								while t403 != 0 {
									let j = t403.trailing_zeros() as usize;
									t403 &= t403 - 1;
									let t404 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t400[16 + j] as u64) << 32 | t400[j] as u64) as usize as *const u8, t401[j]);
									t402[j] = vgetq_lane_u32::<0>(t404[0]);
								}
								t398 = core::mem::transmute::<[u32; 16], R<1>>(t402);
							} else {
								t398 = i1076c85d08a18ff8(l, lid0, t394, t397, x24);
							}
							t393 = R([vbslq_u32(t394[0], t398[0], t393[0])]);
						}
						{
							t393 = R([vbslq_u32(t395[0], x25[0], t393[0])]);
						}
						x34 = R([vbslq_u32(live[0], t393[0], x34[0])]);
						let mut t405 = live;
						loop {
							let t406: R<1> = R([vcltq_u32(x33[0], x34[0])]);
							t405 = R([vandq_u32(t405[0], t406[0])]);
							if !any(&t405) { break; }
							let mut t407 = Z1;
							i3209f188cf4be756(l, lid0, t405, x32, 1u32);
							let t408 = ix_on(t405, t0);
							let t409 = ld_u64(x0b as *const u8, t408, 144);
							let t410 = i7bc7563cee853aa9(l, lid0, t405, t409, x24, x33);
							let t411: R<1> = R([vmvnq_u32(t410[0])]);
							let t412: R<1> = R([vbicq_u32(t405[0], t411[0])]);
							let mut t413: R<1> = t411;
							if any(&t412) {
								let t414 = i1040417396d2dc6f(l, lid0, t412, x0b, x0i, x1, x6, x24, x33, x8);
								let t415: R<1> = R([vmvnq_u32(t414[0])]);
								t413 = R([vbslq_u32(t412[0], t415[0], t413[0])]);
							}
							let t416: R<1> = R([vbicq_u32(t405[0], t413[0])]);
							let mut t417: R<1> = t413;
							if any(&t416) {
								let t418 = i0dbe5508a4e1a303(l, lid0, t416, x0b, x0i, x1, x6, x33, 1i32);
								let t419: R<1> = R([vmvnq_u32(t418[0])]);
								t417 = R([vbslq_u32(t416[0], t419[0], t417[0])]);
							}
							let t420: R<1> = R([vandq_u32(t405[0], t417[0])]);
							if any(&t420) {
								t407 = R([vorrq_u32(t407[0], t420[0])]);
							}
							let t421: R<1> = R([vbicq_u32(vandq_u32(t405[0], live[0]), t407[0])]);
							if any(&t421) {
								let t422 = i98a2f17c4d997a6e(l, lid0, t421, x0b, x0i, x1, x6, x5, x33, x26, x24, x3, x4, x7);
								x7 = R([vbslq_u32(t421[0], t422[0], x7[0])]);
								let t423: R<1> = R([vcgtq_u32(x7[0], t6[0])]);
								let t424: R<1> = R([vandq_u32(vdupq_n_u32(if x2 { u32::MAX } else { 0 }), t423[0])]);
								let t425: R<1> = R([vandq_u32(t421[0], t424[0])]);
								{
									res = R([vbslq_u32(t425[0], x7[0], res[0])]);
									live = R([vbicq_u32(live[0], t425[0])]);
								}
							}
							let t426: R<1> = R([vandq_u32(t405[0], live[0])]);
							let t427 = x33;
							x33 = R([vsubq_u32(x33[0], t426[0])]);
							t405 = R([vandq_u32(t405[0], live[0])]);
						}
						if any(&live) {
							let t428: R<1> = R([vceqq_u32(x23[0], t12[0])]);
							let t429: R<1> = R([vmvnq_u32(x29[0])]);
							let t430: R<1> = R([vorrq_u32(t428[0], t429[0])]);
							let t431: R<1> = R([vandq_u32(live[0], t430[0])]);
							{
								res = R([vbslq_u32(t431[0], x7[0], res[0])]);
								live = R([vbicq_u32(live[0], t431[0])]);
							}
							if any(&live) {
								x35 = R([vbslq_u32(live[0], x24[0], x35[0])]);
								let mut t432 = live;
								loop {
									let t433: R<1> = R([vcneq_u32(x35[0], t12[0])]);
									let t434: R<1> = R([vcneq_u32(x35[0], x23[0])]);
									let t435: R<1> = R([vandq_u32(t433[0], t434[0])]);
									t432 = R([vandq_u32(t432[0], t435[0])]);
									if !any(&t432) { break; }
									let t436 = ix_on(t432, t0);
									let t437 = ld_u64(x0b as *const u8, t436, 144);
									let t438 = i134db8613b1ab0de(l, lid0, t432, t437, x35);
									let t439 = iota(0u32);
									let t440 = ix_on(t432, t439);
									let t441 = ld_u32((t438.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t440, 80);
									x35 = R([vbslq_u32(t432[0], t441[0], x35[0])]);
								}
								let t442: R<1> = R([vceqq_u32(x35[0], x23[0])]);
								let t443: R<1> = R([vandq_u32(live[0], t442[0])]);
								if any(&t443) {
									x35 = x24;
									let mut t444 = t443;
									loop {
										let t445: R<1> = R([vcneq_u32(x35[0], x23[0])]);
										t444 = R([vandq_u32(t444[0], t445[0])]);
										if !any(&t444) { break; }
										let mut t446 = Z1;
										let t447 = ix_on(t444, t0);
										let t448 = ld_u64(x0b as *const u8, t447, 144);
										let t449 = i134db8613b1ab0de(l, lid0, t444, t448, x35);
										x37 = 0u32;
										let t450: R<1>;
										let t451 = bits(&t444);
										if t451.count_ones() <= 2 {
											let mut t452 = [0u32; 16];
											let mut t453 = t451;
											while t453 != 0 {
												let j = t453.trailing_zeros() as usize;
												t453 &= t453 - 1;
												let t454: *const u8 = ((t449.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
												let t455 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t454);
												t452[j] = t455;
											}
											t450 = core::mem::transmute::<[u32; 16], R<1>>(t452);
										} else {
											t450 = i042de1e4b481dca5(l, lid0, t444, t449.as_ptr() as *const u8, 0u32);
										}
										x38 = t450;
										let mut t456 = t444;
										loop {
											let t457 = splat(x37);
											let t458: R<1> = R([vcltq_u32(t457[0], x38[0])]);
											t456 = R([vandq_u32(t456[0], t458[0])]);
											if !any(&t456) { break; }
											let mut t459 = Z1;
											i3209f188cf4be756(l, lid0, t456, x32, 1u32);
											let t460 = ix_on(t456, t0);
											let t461 = ld_u64(x0b as *const u8, t460, 144);
											let t462 = splat(x37);
											x39 = i7231b2e1624b4914(l, lid0, t456, t461, t449.as_ptr() as *const u8, 0u32, t462);
											let t463: R<1> = R([vceqq_u32(x39[0], t12[0])]);
											let t464: R<1> = R([vcgeq_u32(x39[0], x25[0])]);
											let t465: R<1> = R([vorrq_u32(t463[0], t464[0])]);
											let t466: R<1> = R([vbicq_u32(t456[0], t465[0])]);
											let mut t467: R<1> = t465;
											if any(&t466) {
												let t468 = ix_on(t466, t0);
												let t469 = ld_u64(x0b as *const u8, t468, 144);
												let t470 = iota(0u32);
												let t471 = ix_on(t466, t470);
												let t472 = ld_u32((t449.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t471, 80);
												let t473 = i7bc7563cee853aa9(l, lid0, t466, t469, t472, x39);
												let t474: R<1> = R([vmvnq_u32(t473[0])]);
												t467 = R([vbslq_u32(t466[0], t474[0], t467[0])]);
											}
											let t475: R<1> = R([vbicq_u32(t456[0], t467[0])]);
											let mut t476: R<1> = t467;
											if any(&t475) {
												let t477 = i1040417396d2dc6f(l, lid0, t475, x0b, x0i, x1, x6, x23, x39, x8);
												let t478: R<1> = R([vmvnq_u32(t477[0])]);
												t476 = R([vbslq_u32(t475[0], t478[0], t476[0])]);
											}
											let t479: R<1> = R([vbicq_u32(t456[0], t476[0])]);
											let mut t480: R<1> = t476;
											if any(&t479) {
												let t481 = i0dbe5508a4e1a303(l, lid0, t479, x0b, x0i, x1, x6, x39, -1i32);
												let t482: R<1> = R([vmvnq_u32(t481[0])]);
												t480 = R([vbslq_u32(t479[0], t482[0], t480[0])]);
											}
											let t483: R<1> = R([vandq_u32(t456[0], t480[0])]);
											if any(&t483) {
												t459 = R([vorrq_u32(t459[0], t483[0])]);
											}
											let t484: R<1> = R([vbicq_u32(vandq_u32(t456[0], live[0]), t459[0])]);
											if any(&t484) {
												let t485: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x26[0])))]);
												let t486 = i98a2f17c4d997a6e(l, lid0, t484, x0b, x0i, x1, x6, x5, x39, t485, x23, x3, x4, x7);
												x7 = R([vbslq_u32(t484[0], t486[0], x7[0])]);
												let t487: R<1> = R([vcgtq_u32(x7[0], t6[0])]);
												let t488: R<1> = R([vandq_u32(vdupq_n_u32(if x2 { u32::MAX } else { 0 }), t487[0])]);
												let t489: R<1> = R([vandq_u32(t484[0], t488[0])]);
												{
													res = R([vbslq_u32(t489[0], x7[0], res[0])]);
													live = R([vbicq_u32(live[0], t489[0])]);
												}
											}
											let t490: R<1> = R([vandq_u32(t456[0], live[0])]);
											let t491 = x37;
											x37 = x37.wrapping_add(1u32);
											t456 = R([vandq_u32(t456[0], live[0])]);
										}
										let t492: R<1> = R([vbicq_u32(vandq_u32(t444[0], live[0]), t446[0])]);
										if any(&t492) {
											let t493 = iota(0u32);
											let t494 = ix_on(t492, t493);
											let t495 = ld_u32((t449.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t494, 80);
											x35 = R([vbslq_u32(t492[0], t495[0], x35[0])]);
										}
										let t496: R<1> = R([vandq_u32(t444[0], live[0])]);
										t444 = R([vandq_u32(t444[0], live[0])]);
									}
									let t497: R<1> = R([vandq_u32(t443[0], live[0])]);
									if any(&t497) {
										res = R([vbslq_u32(t497[0], x7[0], res[0])]);
										live = R([vbicq_u32(live[0], t497[0])]);
									}
								}
								if any(&live) {
									x40 = 0u32;
									let mut t498 = live;
									loop {
										let t499 = splat(x40);
										let t500: R<1> = R([vcltq_u32(t499[0], x25[0])]);
										t498 = R([vandq_u32(t498[0], t500[0])]);
										if !any(&t498) { break; }
										let mut t501 = Z1;
										i3209f188cf4be756(l, lid0, t498, x32, 1u32);
										let t502 = ix_on(t498, t0);
										let t503 = ld_u64(x0b as *const u8, t502, 144);
										let t504 = splat(x40);
										let t505 = i7bc7563cee853aa9(l, lid0, t498, t503, x23, t504);
										let t506: R<1> = R([vmvnq_u32(t505[0])]);
										let t507: R<1> = R([vbicq_u32(t498[0], t506[0])]);
										let mut t508: R<1> = t506;
										if any(&t507) {
											let t509 = ix_on(t507, t0);
											let t510 = ld_u64(x0b as *const u8, t509, 144);
											let t511 = splat(x40);
											let t512 = i7bc7563cee853aa9(l, lid0, t507, t510, x24, t511);
											t508 = R([vbslq_u32(t507[0], t512[0], t508[0])]);
										}
										let t513: R<1> = R([vbicq_u32(t498[0], t508[0])]);
										let mut t514: R<1> = t508;
										if any(&t513) {
											let t515 = splat(x40);
											let t516 = i1040417396d2dc6f(l, lid0, t513, x0b, x0i, x1, x6, x23, t515, x8);
											let t517: R<1> = R([vmvnq_u32(t516[0])]);
											t514 = R([vbslq_u32(t513[0], t517[0], t514[0])]);
										}
										let t518: R<1> = R([vbicq_u32(t498[0], t514[0])]);
										let mut t519: R<1> = t514;
										if any(&t518) {
											let t520 = splat(x40);
											let t521 = i0dbe5508a4e1a303(l, lid0, t518, x0b, x0i, x1, x6, t520, -1i32);
											let t522: R<1> = R([vmvnq_u32(t521[0])]);
											t519 = R([vbslq_u32(t518[0], t522[0], t519[0])]);
										}
										let t523: R<1> = R([vandq_u32(t498[0], t519[0])]);
										if any(&t523) {
											t501 = R([vorrq_u32(t501[0], t523[0])]);
										}
										let t524: R<1> = R([vbicq_u32(vandq_u32(t498[0], live[0]), t501[0])]);
										if any(&t524) {
											let t525: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x26[0])))]);
											let t526 = splat(x40);
											let t527 = i98a2f17c4d997a6e(l, lid0, t524, x0b, x0i, x1, x6, x5, t526, t525, x23, x3, x4, x7);
											x7 = R([vbslq_u32(t524[0], t527[0], x7[0])]);
											let t528: R<1> = R([vcgtq_u32(x7[0], t6[0])]);
											let t529: R<1> = R([vandq_u32(vdupq_n_u32(if x2 { u32::MAX } else { 0 }), t528[0])]);
											let t530: R<1> = R([vandq_u32(t524[0], t529[0])]);
											{
												res = R([vbslq_u32(t530[0], x7[0], res[0])]);
												live = R([vbicq_u32(live[0], t530[0])]);
											}
										}
										let t531: R<1> = R([vandq_u32(t498[0], live[0])]);
										let t532 = x40;
										x40 = x40.wrapping_add(1u32);
										t498 = R([vandq_u32(t498[0], live[0])]);
									}
									if any(&live) {
										res = R([vbslq_u32(live[0], x7[0], res[0])]);
										live = R([vbicq_u32(live[0], live[0])]);
									}
								}
							}
						}
					}
				}
			}
		}
	}
	res
}

/// `reach`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `blooms_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74984a7de449e320(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut x2: u32 = 0;
	let mut x1 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	x1 = t0;
	x2 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = x0 + splat64(24u64);
		let t3 = lda_u32(t2, t1);
		let t4 = splat(x2);
		let t5: R<1> = R([vcltq_u32(t4[0], t3[0])]);
		t1 = R([vandq_u32(t1[0], t5[0])]);
		if !any(&t1) { break; }
		let t6: R<1>;
		let t7 = bits(&t1);
		if t7.count_ones() <= 2 {
			let t8 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t9 = [0u32; 16];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i369924d78e255c9f(l, lid0, splat(u32::MAX), ((t8[16 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, x2);
				t9[j] = t11;
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t9);
		} else {
			t6 = ib506404988dba191(l, lid0, t1, x0, x2);
		}
		let t12 = splat(16u32);
		let t13: R<1> = R([vceqq_u32(t6[0], t12[0])]);
		let mut t14 = Z1;
		let t15: R<1> = R([vandq_u32(t1[0], t13[0])]);
		let t16: R<1> = R([vbicq_u32(t1[0], t13[0])]);
		{
			let t17 = splat(1u32);
			t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
		}
		{
			t14 = R([vbslq_u32(t16[0], t0[0], t14[0])]);
		}
		let t18: R<1> = R([vaddq_u32(x1[0], t14[0])]);
		x1 = R([vbslq_u32(t1[0], t18[0], x1[0])]);
		let t19: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t20 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x1;
	return res;
}

/// `sk_remove_rows`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74aff7b66d15116a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut live = k;
	x8 = x6;
	loop {
		if !(x8 < x7) { break; }
		let t0 = i7e5ffe48d8d65498(l, lid0, live, x3, x4, x8, 1u32);
		let t1: R<1> = R([t0[0]]);
		let t2 = splat64(x1 as usize as u64);
		let t3 = splat(x2);
		let t4 = splat(x5);
		let t5 = if5bd2c2d1f477fb0(l, lid0, live, t2, t3, t1, t4);
		icb48c6b4cc3cff73(l, lid0, live, x0, t5, 1u64);
		let t6 = x8;
		x8 = x8.wrapping_add(1u32);
	}
}

/// `wv_room_entry`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74fb9a59877cc00d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: &mut R<1>, x5: &mut R<1>) -> bool {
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
	x7 = i6c26bb9a131a7cc4(l, lid0, live, x0, (x1.wrapping_add((t2 as u64) as usize) as *const u32).read_unaligned(), x3);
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

