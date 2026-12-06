//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_key_lowest`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i753d344fdf56ec41(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>, x4: R<1>, x5: R<1>) -> R<1> {
	let mut x15 = [[0u8; 208]; 16];
	let mut x11: u32 = 0;
	let mut x19: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x12, mut x13, mut x16, mut x17, mut x18, mut x20, mut x21] = [Z1; 10];
	let [mut x9, mut x10, mut x14] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x5[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		res = R([vbslq_u32(t2[0], t0[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t3 = Z1;
		x6 = t3;
		x7 = t3;
		x8 = t3;
		let t4 = splat64(0i64 as u64);
		x9 = t4;
		x10 = t4;
		x11 = 0u32;
		let mut t5 = live;
		loop {
			let t6 = iota(x0i);
			let t7 = ix_on(t5, t6);
			let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 144);
			let t9: R<1>;
			let t10 = bits(&t5);
			if t10.count_ones() <= 2 {
				let t11 = core::mem::transmute::<R<2>, [u32; 32]>(t8);
				let t12 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t13 = [0u32; 16];
				let mut t14 = t10;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t11[16 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j]);
					t13[j] = t15;
				}
				t9 = core::mem::transmute::<[u32; 16], R<1>>(t13);
			} else {
				t9 = i6b371e870e33c626(l, lid0, t5, t8, x1);
			}
			let t16 = splat(x11);
			let t17: R<1> = R([vcltq_u32(t16[0], t9[0])]);
			let t18 = splat(2u32);
			let t19: R<1> = R([vcltq_u32(x6[0], t18[0])]);
			let t20: R<1> = R([vandq_u32(t17[0], t19[0])]);
			t5 = R([vandq_u32(t5[0], t20[0])]);
			if !any(&t5) { break; }
			let mut t21 = Z1;
			let t22 = ix_on(t5, t6);
			let t23 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t22, 144);
			let t24: R<1>;
			let t25 = bits(&t5);
			if t25.count_ones() <= 2 {
				let t26 = core::mem::transmute::<R<2>, [u32; 32]>(t23);
				let t27 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t28 = [0u32; 16];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = ie84852a50376faf2(l, lid0, splat(u32::MAX), ((t26[16 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j], x11);
					t28[j] = t30;
				}
				t24 = core::mem::transmute::<[u32; 16], R<1>>(t28);
			} else {
				let t31 = splat(x11);
				t24 = i7c5854f00846a4b7(l, lid0, t5, t23, x2, t31);
			}
			x12 = t24;
			let t32 = ix_on(t5, t6);
			let t33 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t32, 144);
			let t34: R<1>;
			let t35 = bits(&t5);
			if t35.count_ones() <= 2 {
				let t36 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t37 = [0u32; 16];
				let mut t38 = t35;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t36[j], x11);
					t37[j] = t39;
				}
				t34 = core::mem::transmute::<[u32; 16], R<1>>(t37);
			} else {
				let t40 = splat(x11);
				t34 = i76407ef7fb0397e1(l, lid0, t5, x1, t40);
			}
			let t41: R<1> = R([t34[0]]);
			let t42 = t33 + cat_w(t41, Z1);
			x13 = lda_u32(t42, t5);
			let t43: R<1> = R([vceqq_u32(x12[0], t0[0])]);
			let t44 = splat(1u32);
			let t45: R<1> = R([vcneq_u32(x13[0], t44[0])]);
			let t46 = splat(4u32);
			let t47: R<1> = R([vcneq_u32(x13[0], t46[0])]);
			let t48: R<1> = R([vandq_u32(t45[0], t47[0])]);
			let t49 = splat(5u32);
			let t50: R<1> = R([vcneq_u32(x13[0], t49[0])]);
			let t51: R<1> = R([vandq_u32(t48[0], t50[0])]);
			let t52: R<1> = R([vorrq_u32(t43[0], t51[0])]);
			let t53: R<1> = R([vandq_u32(t5[0], t52[0])]);
			if any(&t53) {
				t21 = R([vorrq_u32(t21[0], t53[0])]);
			}
			let t54: R<1> = R([vbicq_u32(vandq_u32(t5[0], live[0]), t21[0])]);
			if any(&t54) {
				let t55: R<1> = R([vceqq_u32(x13[0], t44[0])]);
				let mut t56 = Z2;
				let t57: R<1> = R([vandq_u32(t54[0], t55[0])]);
				let t58: R<1> = R([vbicq_u32(t54[0], t55[0])]);
				if any(&t57) {
					let t59 = ix_on(t57, t6);
					let t60 = ld_u64(x0b as *const u8, t59, 144);
					let t61 = ix_on(t57, t6);
					let t62 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t61, 144);
					let t63 = splat(x11);
					let t64 = i207e83a83be27c4a(l, lid0, t57, t60, t62, x2, x3, x4, t63);
					t56 = R(core::array::from_fn(|r| vbslq_u32(t57[0], t64[r], t56[r])));
				}
				if any(&t58) {
					let t65 = ix_on(t58, t6);
					let t66 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t65, 144);
					let t67: R<1>;
					let t68 = bits(&t58);
					if t68.count_ones() <= 2 {
						let t69 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
						let mut t70 = [0u32; 16];
						let mut t71 = t68;
						while t71 != 0 {
							let j = t71.trailing_zeros() as usize;
							t71 &= t71 - 1;
							let t72 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t69[j], x11);
							t70[j] = t72;
						}
						t67 = core::mem::transmute::<[u32; 16], R<1>>(t70);
					} else {
						let t73 = splat(x11);
						t67 = i76407ef7fb0397e1(l, lid0, t58, x1, t73);
					}
					let t74: R<2>;
					let t75 = bits(&t58);
					if t75.count_ones() <= 2 {
						let t76 = core::mem::transmute::<R<2>, [u32; 32]>(t66);
						let t77 = core::mem::transmute::<R<1>, [u32; 16]>(t67);
						let mut t78 = [0u32; 32];
						let mut t79 = t75;
						while t79 != 0 {
							let j = t79.trailing_zeros() as usize;
							t79 &= t79 - 1;
							let t80 = idc02e0ed499a2234(l, lid0, splat(u32::MAX), ((t76[16 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8, t77[j]);
							let t81: u64 = t80 as u64;
							t78[j] = t81 as u32;
							t78[16 + j] = (t81 >> 32) as u32;
						}
						t74 = core::mem::transmute::<[u32; 32], R<2>>(t78);
					} else {
						t74 = i6b87902b078cd66c(l, lid0, t58, t66, t67);
					}
					t56 = R(core::array::from_fn(|r| vbslq_u32(t58[0], t74[r], t56[r])));
				}
				x14 = t56;
				let t82: R<1> = R([vceqq_u32(x6[0], t3[0])]);
				let t83: R<1> = R([vandq_u32(t54[0], t82[0])]);
				{
					x7 = R([vbslq_u32(t83[0], x12[0], x7[0])]);
					x9 = R(core::array::from_fn(|r| vbslq_u32(t83[0], x14[r], x9[r])));
				}
				let t84: R<1> = R([vbicq_u32(t54[0], t82[0])]);
				{
					x8 = R([vbslq_u32(t84[0], x12[0], x8[0])]);
					x10 = R(core::array::from_fn(|r| vbslq_u32(t84[0], x14[r], x10[r])));
				}
				let t85 = x6;
				x6 = R([vsubq_u32(x6[0], t54[0])]);
			}
			let t86: R<1> = R([vandq_u32(t5[0], live[0])]);
			let t87 = x11;
			x11 = x11.wrapping_add(1u32);
		}
		let t88 = iota(x0i);
		let t89 = ix_on(live, t88);
		let t90 = ld_u64(x0b as *const u8, t89, 144);
		let t91 = i808dbb2f1da53745(l, lid0, live, t90, x5);
		let t92 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t92[j] != 0 { core::ptr::copy(((t91.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x15.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
		let t93 = iota(0u32);
		let t94 = words1(t93);
		stj_u32(live, x6, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t94[j] as usize * 208));
		let t95: R<1> = R([x8[0]]);
		let t96 = shl64(cat_w(t95, Z1), 4u64 as u32);
		let t97: R<1> = R([x7[0]]);
		let t98 = cat_w(t97, Z1) | t96;
		let t99 = words1(t93);
		stj_u64(live, t98, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t99[j] as usize * 208));
		let t100 = words1(t93);
		stj_u64(live, x9, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t100[j] as usize * 208));
		let t101 = words1(t93);
		stj_u64(live, x10, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t101[j] as usize * 208));
		x16 = t0;
		x17 = i73db4e1a9f328985(l, lid0, live, x15.as_mut_ptr() as *const u8, 0u32);
		let mut t102 = live;
		loop {
			let t103: R<1> = R([vcneq_u32(x17[0], t0[0])]);
			t102 = R([vandq_u32(t102[0], t103[0])]);
			if !any(&t102) { break; }
			let mut t104 = Z1;
			let t105: R<1> = R([vcgeq_u32(x17[0], x16[0])]);
			let t106: R<1> = R([vandq_u32(t102[0], t105[0])]);
			if any(&t106) {
				t104 = R([vorrq_u32(t104[0], t106[0])]);
			}
			let t107: R<1> = R([vbicq_u32(vandq_u32(t102[0], live[0]), t104[0])]);
			if any(&t107) {
				x18 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				x19 = 0u32;
				let mut t108 = t107;
				loop {
					let t109 = ix_on(t108, t88);
					let t110 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t109, 144);
					let t111: R<1>;
					let t112 = bits(&t108);
					if t112.count_ones() <= 2 {
						let t113 = core::mem::transmute::<R<2>, [u32; 32]>(t110);
						let t114 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
						let mut t115 = [0u32; 16];
						let mut t116 = t112;
						while t116 != 0 {
							let j = t116.trailing_zeros() as usize;
							t116 &= t116 - 1;
							let t117 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t113[16 + j] as u64) << 32 | t113[j] as u64) as usize as *const u8, t114[j]);
							t115[j] = t117;
						}
						t111 = core::mem::transmute::<[u32; 16], R<1>>(t115);
					} else {
						t111 = i6b371e870e33c626(l, lid0, t108, t110, x1);
					}
					let t118 = splat(x19);
					let t119: R<1> = R([vcltq_u32(t118[0], t111[0])]);
					let t120: R<1> = R([vandq_u32(t119[0], x18[0])]);
					t108 = R([vandq_u32(t108[0], t120[0])]);
					if !any(&t108) { break; }
					let t121: R<1>;
					let t122 = bits(&t108);
					if t122.count_ones() <= 2 {
						let t123 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
						let mut t124 = [0u32; 16];
						let mut t125 = t122;
						while t125 != 0 {
							let j = t125.trailing_zeros() as usize;
							t125 &= t125 - 1;
							let t126 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t123[j], x19);
							t124[j] = t126;
						}
						t121 = core::mem::transmute::<[u32; 16], R<1>>(t124);
					} else {
						let t127 = splat(x19);
						t121 = i76407ef7fb0397e1(l, lid0, t108, x1, t127);
					}
					x20 = t121;
					let t128 = ix_on(t108, t88);
					let t129 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t128, 144);
					let t130: R<1> = R([x20[0]]);
					let t131 = t129 + cat_w(t130, Z1);
					x21 = lda_u32(t131, t108);
					let t132 = splat(3u32);
					let t133: R<1> = R([vceqq_u32(x21[0], t132[0])]);
					let t134: R<1> = R([vandq_u32(t108[0], t133[0])]);
					if any(&t134) {
						let t135 = ix_on(t134, t88);
						let t136 = ld_u64(x0b as *const u8, t135, 144);
						let t137 = ix_on(t134, t88);
						let t138 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t137, 144);
						let t139 = splat(x19);
						let t140 = i207e83a83be27c4a(l, lid0, t134, t136, t138, x2, x5, x17, t139);
						let t141 = ix_on(t134, t88);
						let t142 = ld_u64(x0b as *const u8, t141, 144);
						let t143 = ix_on(t134, t88);
						let t144 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t143, 144);
						let t145 = ix_on(t134, t88);
						let t146 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t145, 144);
						let t147 = splat(4u32);
						let t148: R<1> = R([vaddq_u32(x20[0], t147[0])]);
						let t149: R<1> = R([t148[0]]);
						let t150 = t146 + cat_w(t149, Z1);
						let t151 = lda_u32(t150, t134);
						let t152: R<1> = R([vshlq_u32(t151[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
						let t153 = splat(255u32);
						let t154: R<1> = R([vandq_u32(t152[0], t153[0])]);
						let t155 = i207e83a83be27c4a(l, lid0, t134, t142, t144, x2, x5, x17, t154);
						let t156 = eq64(t140, t155);
						x18 = R([vbslq_u32(t134[0], t156[0], x18[0])]);
					}
					let t157: R<1> = R([vbicq_u32(t108[0], t133[0])]);
					if any(&t157) {
						let t158 = splat(4u32);
						let t159: R<1> = R([vceqq_u32(x21[0], t158[0])]);
						let t160 = splat(5u32);
						let t161: R<1> = R([vceqq_u32(x21[0], t160[0])]);
						let t162: R<1> = R([vorrq_u32(t159[0], t161[0])]);
						let t163: R<1> = R([vandq_u32(t157[0], t162[0])]);
						if any(&t163) {
							let t164 = ix_on(t163, t88);
							let t165 = ld_u64(x0b as *const u8, t164, 144);
							let t166 = ix_on(t163, t88);
							let t167 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t166, 144);
							let t168 = splat(x19);
							let t169 = i207e83a83be27c4a(l, lid0, t163, t165, t167, x2, x5, x17, t168);
							let t170 = ix_on(t163, t88);
							let t171 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t170, 144);
							let t172: R<2>;
							let t173 = bits(&t163);
							if t173.count_ones() <= 2 {
								let t174 = core::mem::transmute::<R<2>, [u32; 32]>(t171);
								let t175 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
								let mut t176 = [0u32; 32];
								let mut t177 = t173;
								while t177 != 0 {
									let j = t177.trailing_zeros() as usize;
									t177 &= t177 - 1;
									let t178 = idc02e0ed499a2234(l, lid0, splat(u32::MAX), ((t174[16 + j] as u64) << 32 | t174[j] as u64) as usize as *const u8, t175[j]);
									let t179: u64 = t178 as u64;
									t176[j] = t179 as u32;
									t176[16 + j] = (t179 >> 32) as u32;
								}
								t172 = core::mem::transmute::<[u32; 32], R<2>>(t176);
							} else {
								t172 = i6b87902b078cd66c(l, lid0, t163, t171, x20);
							}
							let t180 = eq64(t169, t172);
							x18 = R([vbslq_u32(t163[0], t180[0], x18[0])]);
						}
						let t181: R<1> = R([vbicq_u32(t157[0], t162[0])]);
						if any(&t181) {
							let t182 = splat(1u32);
							let t183: R<1> = R([vceqq_u32(x21[0], t182[0])]);
							let t184: R<1> = R([vandq_u32(t181[0], t183[0])]);
							if any(&t184) {
								let t185 = ix_on(t184, t88);
								let t186 = ld_u64(x0b as *const u8, t185, 144);
								let t187 = ix_on(t184, t88);
								let t188 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t187, 144);
								let t189 = splat(x19);
								let t190 = i207e83a83be27c4a(l, lid0, t184, t186, t188, x2, x5, x17, t189);
								let t191 = ix_on(t184, t88);
								let t192 = ld_u64(x0b as *const u8, t191, 144);
								let t193 = ix_on(t184, t88);
								let t194 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t193, 144);
								let t195 = splat(x19);
								let t196 = i207e83a83be27c4a(l, lid0, t184, t192, t194, x2, x3, x4, t195);
								let t197 = eq64(t190, t196);
								x18 = R([vbslq_u32(t184[0], t197[0], x18[0])]);
							}
						}
					}
					let t198: R<1> = R([vandq_u32(t108[0], live[0])]);
					let t199 = x19;
					x19 = x19.wrapping_add(1u32);
				}
				let t200: R<1> = R([vandq_u32(t107[0], x18[0])]);
				{
					x16 = R([vbslq_u32(t200[0], x17[0], x16[0])]);
				}
			}
			let t201: R<1> = R([vandq_u32(t102[0], live[0])]);
			let t202 = i73db4e1a9f328985(l, lid0, t201, x15.as_mut_ptr() as *const u8, 0u32);
			x17 = R([vbslq_u32(t201[0], t202[0], x17[0])]);
		}
		res = R([vbslq_u32(live[0], x16[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_rhead`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i754bee682957cf06(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: i32) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i096e30986a79374c(l, lid0, live, a0, x1, 4u32);
	if ((t0) != (4294967295u32)) {
		res = i096e30986a79374c(l, lid0, live, a0, x1, 2u32);
		return res;
	}
	let t1 = i1f502b1cead83b08(l, lid0, live, x0.wrapping_add(40usize));
	if !(t1) {
		res = i096e30986a79374c(l, lid0, live, a0, x1, 3u32);
		return res;
	}
	res = i470b51067f3ebedb(l, lid0, live, a0, x1, x2, x3);
	return res;
}

/// `rl_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7565f67111ae4a23(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(320u64);
	res = lda_u32(t0, live);
	return res;
}

/// `row_blob`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i757eb8f60fd845cd(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: *const u8, x3: R<1>, x4: u32, x5: &mut [R<1>; 3]) -> R<1> {
	let mut x6: [R<2>; 4] = [Z2; 4];
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x7 = 0u32;
	loop {
		if !(x7 < 4u32) { break; }
		let t0 = splat64(x2 as usize as u64);
		let t1 = splat(x4.wrapping_add(x7));
		let t2 = ida10d64194e4ab8c(l, lid0, live, t0, x3, t1);
		let t3 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
		x6[t3] = R(core::array::from_fn(|r| vbslq_u32(live[0], t2[r], x6[t3][r])));
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let t5 = splat64(arg0 as usize as u64);
	let t6 = splat(x1);
	res = i5bb5e7c796812763(l, lid0, live, t5, t6, &mut x6, &mut (*x5));
	return res;
}

/// `wv_wsettle`.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7593ea5e89ad55b0(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: R<2>, x9: R<1>, x10: R<1>, x11: R<1>, x12b: *const u8, x12i: u32, x13: u32, x14: u32, x15: u32) -> R<1> {
	let [mut x16, mut x17, mut x18, mut x20, mut x21, mut x22, mut x25] = [Z1; 7];
	let [mut x19, mut x23, mut x24] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x16 = i64463e228f406e83(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, x9, x10, x11, x14, x15);
	let t0 = iota(x12i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x12b.wrapping_add(4u64 as usize) as *const u8, t1, 24);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x12b.wrapping_add(16u64 as usize) as *const u8, t3, 24);
	x17 = ie81fed4384b6b53a(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, x9, x10, t2, t4, x14, x15);
	let t5 = ix_on(live, t0);
	x18 = ld_u32(x12b.wrapping_add(4u64 as usize) as *const u8, t5, 24);
	x19 = ifdb59531ac9b4893(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x9, x10, x18);
	let t6 = ibd061457d81b382a(l, lid0, live, x7, x16);
	let t7 = splat(1u32);
	let t8: R<1> = R([vaddq_u32(x18[0], t7[0])]);
	let t9: R<1> = R([vaddq_u32(t8[0], t7[0])]);
	let t10 = splat(8u32);
	let t11: R<1> = R([vmulq_u32(t10[0], t9[0])]);
	let t12: R<1> = R([vaddq_u32(t6[0], t11[0])]);
	let t13 = cat_w(lo(x17), Z1);
	let t14 = words1(t12);
	stj_u64(live, t13, |j| (x7 as *mut u8).add(t14[j] as usize * 1));
	let t15 = splat64(x6 as usize as u64);
	let t16 = splat(3u32);
	let t17 = i5eb6b67aede8ef98(l, lid0, live, t15, x9, t16);
	let t18 = splat(1879048190u32);
	let t19 = words1(t17);
	stj_u32(live, t18, |j| (x6 as *mut u8).add(t19[j] as usize * 1));
	let t20 = i2566268ce603d243(l, lid0, live, x7, x17);
	let t21: R<1> = R([vaddq_u32(x18[0], t7[0])]);
	let t22: R<1> = R([vmulq_u32(t10[0], t21[0])]);
	let t23: R<1> = R([vaddq_u32(t20[0], t22[0])]);
	let t24 = ix_on(live, t23);
	let t25 = ld_u64(x7 as *const u8, t24, 1);
	let t26 = shr64(t25, 32u64 as u32);
	x20 = R([t26[0]]);
	let t27 = splat(4u32);
	let t28: R<1> = R([vmulq_u32(t27[0], x16[0])]);
	let t29: R<1> = R([vaddq_u32(t28[0], t7[0])]);
	let t30: R<1> = R([vmulq_u32(t27[0], t29[0])]);
	let t31 = splat(384u32);
	let t32: R<1> = R([vaddq_u32(t31[0], t30[0])]);
	let t33 = ix_on(live, t32);
	x21 = ld_u32(x7 as *const u8, t33, 1);
	let t34 = Z1;
	let t35: R<1> = R([vcgtq_u32(x20[0], t34[0])]);
	let t36: R<1> = R([vandq_u32(vdupq_n_u32(if x13 != 5u32 { u32::MAX } else { 0 }), t35[0])]);
	let t37: R<1> = R([vandq_u32(live[0], t36[0])]);
	let mut t38: R<1> = t36;
	if any(&t37) {
		let t39 = ix_on(t37, t0);
		let t40 = ld_u32(x12b as *const u8, t39, 24);
		let t41: R<1>;
		let t42 = bits(&t37);
		if t42.count_ones() <= 2 {
			let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
			let mut t44 = [0u32; 16];
			let mut t45 = t42;
			while t45 != 0 {
				let j = t45.trailing_zeros() as usize;
				t45 &= t45 - 1;
				let t46 = i0e792f2cc39c296f(l, lid0, splat(u32::MAX), x7, t43[j]);
				t44[j] = t46;
			}
			t41 = core::mem::transmute::<[u32; 16], R<1>>(t44);
		} else {
			t41 = i2566268ce603d243(l, lid0, t37, x7, x17);
		}
		let t47: R<1> = R([vaddq_u32(x18[0], t16[0])]);
		let t48: R<1> = R([vmulq_u32(t10[0], t47[0])]);
		let t49: R<1> = R([vaddq_u32(t41[0], t48[0])]);
		let t50 = ix_on(t37, t49);
		let t51 = ld_u64(x7 as *const u8, t50, 1);
		let t52: R<1>;
		let t53 = bits(&t37);
		if t53.count_ones() <= 2 {
			let t54 = core::mem::transmute::<R<1>, [u32; 16]>(t40);
			let t55 = core::mem::transmute::<R<2>, [u32; 32]>(t51);
			let t56 = core::mem::transmute::<R<2>, [u32; 32]>(x19);
			let mut t57 = [0u32; 16];
			let mut t58 = t53;
			while t58 != 0 {
				let j = t58.trailing_zeros() as usize;
				t58 &= t58 - 1;
				let t59 = i683642ad3f58906b(l, lid0, splat(u32::MAX), t54[j], ((t55[16 + j] as u64) << 32 | t55[j] as u64) as i64, ((t56[16 + j] as u64) << 32 | t56[j] as u64) as i64);
				t57[j] = if t59 { u32::MAX } else { 0 };
			}
			t52 = core::mem::transmute::<[u32; 16], R<1>>(t57);
		} else {
			t52 = ibc9696348bf0613f(l, lid0, t37, t40, t51, x19);
		}
		t38 = R([vbslq_u32(t37[0], t52[0], t38[0])]);
	}
	let t60: R<1> = R([vandq_u32(live[0], t38[0])]);
	if any(&t60) {
		let t61: R<1>;
		let t62 = bits(&t60);
		if t62.count_ones() <= 2 {
			let t63 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
			let mut t64 = [0u32; 16];
			let mut t65 = t62;
			while t65 != 0 {
				let j = t65.trailing_zeros() as usize;
				t65 &= t65 - 1;
				let t66 = i8785c2347cffe6bc(l, lid0, splat(u32::MAX), x7, t63[j], 2u32);
				t64[j] = t66;
			}
			t61 = core::mem::transmute::<[u32; 16], R<1>>(t64);
		} else {
			t61 = i3454b666cfa3062e(l, lid0, t60, x7, x17, 2u32);
		}
		let t67: R<1> = R([t61[0]]);
		let t68 = splat64(x7 as usize as u64) + cat_w(t67, Z1);
		let t69 = cat_w(lo(t68), hi(t68));
		let t70 = id4b06221d51aeabb(l, lid0, t60, t69, x21);
		let t71: R<1> = R([vmulq_u32(t27[0], x16[0])]);
		let t72 = splat(2u32);
		let t73: R<1> = R([vaddq_u32(t71[0], t72[0])]);
		let t74: R<1> = R([vmulq_u32(t27[0], t73[0])]);
		let t75: R<1> = R([vaddq_u32(t31[0], t74[0])]);
		let t76 = words1(t75);
		stj_u32(t60, t34, |j| (x7 as *mut u8).add(t76[j] as usize * 1));
		let t77: R<1> = R([vmulq_u32(t27[0], x16[0])]);
		let t78: R<1> = R([vaddq_u32(t77[0], t7[0])]);
		let t79: R<1> = R([vmulq_u32(t27[0], t78[0])]);
		let t80: R<1> = R([vaddq_u32(t31[0], t79[0])]);
		let t81 = words1(t80);
		stj_u32(t60, t34, |j| (x7 as *mut u8).add(t81[j] as usize * 1));
		let t82 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t60[0], t82[0], res[0])]);
		live = R([vbicq_u32(live[0], t60[0])]);
	}
	if any(&live) {
		let t83: R<1>;
		let t84 = bits(&live);
		if t84.count_ones() <= 2 {
			let mut t85 = [0u32; 16];
			let mut t86 = t84;
			while t86 != 0 {
				let j = t86.trailing_zeros() as usize;
				t86 &= t86 - 1;
				let t87 = ifdc3e647ce911520(l, lid0, splat(u32::MAX), x13);
				t85[j] = if t87 { u32::MAX } else { 0 };
			}
			t83 = core::mem::transmute::<[u32; 16], R<1>>(t85);
		} else {
			let t88 = ifdc3e647ce911520(l, lid0, live, x13);
			t83 = splat(if t88 { u32::MAX } else { 0 });
		}
		let t89 = splat(if x13 != 5u32 { u32::MAX } else { 0 });
		let t90: R<1> = R([vandq_u32(t83[0], t89[0])]);
		let mut t91 = Z1;
		let t92: R<1> = R([vandq_u32(live[0], t90[0])]);
		let t93: R<1> = R([vbicq_u32(live[0], t90[0])]);
		if any(&t92) {
			let t94: R<1>;
			let t95 = bits(&t92);
			if t95.count_ones() <= 2 {
				let t96 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
				let mut t97 = [0u32; 16];
				let mut t98 = t95;
				while t98 != 0 {
					let j = t98.trailing_zeros() as usize;
					t98 &= t98 - 1;
					let t99 = i0e792f2cc39c296f(l, lid0, splat(u32::MAX), x7, t96[j]);
					t97[j] = t99;
				}
				t94 = core::mem::transmute::<[u32; 16], R<1>>(t97);
			} else {
				t94 = i2566268ce603d243(l, lid0, t92, x7, x17);
			}
			let t100 = ix_on(t92, t0);
			let t101 = ld_u32(x12b.wrapping_add(8u64 as usize) as *const u8, t100, 24);
			let t102: R<1>;
			let t103 = bits(&t92);
			if t103.count_ones() <= 2 {
				let t104 = core::mem::transmute::<R<2>, [u32; 32]>(x8);
				let t105 = core::mem::transmute::<R<1>, [u32; 16]>(t94);
				let t106 = core::mem::transmute::<R<1>, [u32; 16]>(t101);
				let t107 = core::mem::transmute::<R<1>, [u32; 16]>(x18);
				let t108 = core::mem::transmute::<R<2>, [u32; 32]>(x19);
				let mut t109 = [0u32; 16];
				let mut t110 = t103;
				while t110 != 0 {
					let j = t110.trailing_zeros() as usize;
					t110 &= t110 - 1;
					let t111 = ic7eabcbec12d9eb2(l, lid0, ((t104[16 + j] as u64) << 32 | t104[j] as u64) as usize as *const u8, x7, t105[j], t106[j], t107[j], ((t108[16 + j] as u64) << 32 | t108[j] as u64) as i64);
					t109[j] = vgetq_lane_u32::<0>(t111[0]);
				}
				t102 = core::mem::transmute::<[u32; 16], R<1>>(t109);
			} else {
				t102 = i673b64811a02beb8(l, lid0, t92, x8, x7, t94, t101, x18, x19);
			}
			t91 = R([vbslq_u32(t92[0], t102[0], t91[0])]);
		}
		{
			let t112 = splat(4294967295u32);
			t91 = R([vbslq_u32(t93[0], t112[0], t91[0])]);
		}
		x22 = t91;
		let t113 = splat(4294967295u32);
		let t114: R<1> = R([vcneq_u32(x22[0], t113[0])]);
		let mut t115 = Z2;
		let t116: R<1> = R([vandq_u32(live[0], t114[0])]);
		let t117: R<1> = R([vbicq_u32(live[0], t114[0])]);
		if any(&t116) {
			let t118: R<1> = R([vaddq_u32(x22[0], t10[0])]);
			let t119: R<1>;
			let t120 = bits(&t116);
			if t120.count_ones() <= 2 {
				let t121 = core::mem::transmute::<R<2>, [u32; 32]>(x8);
				let mut t122 = [0u32; 16];
				let mut t123 = t120;
				while t123 != 0 {
					let j = t123.trailing_zeros() as usize;
					t123 &= t123 - 1;
					let t124 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), ((t121[16 + j] as u64) << 32 | t121[j] as u64) as usize as *const u8, 0u32);
					t122[j] = t124;
				}
				t119 = core::mem::transmute::<[u32; 16], R<1>>(t122);
			} else {
				t119 = i5f297755dbfa6683(l, lid0, t116, x8, 0u32);
			}
			let t125: R<1> = R([vaddq_u32(t119[0], t7[0])]);
			let t126: R<1> = R([vmulq_u32(t10[0], t125[0])]);
			let t127: R<1> = R([vaddq_u32(t118[0], t126[0])]);
			let t128: R<1> = R([t127[0]]);
			let t129 = x8 + cat_w(t128, Z1);
			let t130 = lda_u32(t129, t116);
			let t131 = cat_w(lo(t130), Z1);
			t115 = R(core::array::from_fn(|r| vbslq_u32(t116[0], t131[r], t115[r])));
		}
		{
			let t132 = splat64(0i64 as u64);
			t115 = R(core::array::from_fn(|r| vbslq_u32(t117[0], t132[r], t115[r])));
		}
		x23 = t115;
		let t133 = sx64(x21);
		x24 = x23 + t133;
		let t134 = lt64s(x24, splat64(0i64 as u64));
		let t135: R<1> = R([vandq_u32(live[0], t134[0])]);
		{
			let t136 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t135[0], t136[0], res[0])]);
			live = R([vbicq_u32(live[0], t135[0])]);
		}
		if any(&live) {
			let t137: R<1> = R([x23[0]]);
			let t138: R<1> = R([vmulq_u32(t27[0], x16[0])]);
			let t139 = splat(2u32);
			let t140: R<1> = R([vaddq_u32(t138[0], t139[0])]);
			let t141: R<1> = R([vmulq_u32(t27[0], t140[0])]);
			let t142: R<1> = R([vaddq_u32(t31[0], t141[0])]);
			let t143 = words1(t142);
			stj_u32(live, t137, |j| (x7 as *mut u8).add(t143[j] as usize * 1));
			let t144: R<1> = R([vcneq_u32(x22[0], t113[0])]);
			let t145 = lt64s(splat64(0i64 as u64), x23);
			let t146: R<1> = R([vandq_u32(t144[0], t145[0])]);
			let t147: R<1> = R([vandq_u32(live[0], t146[0])]);
			{
				let t148: R<1> = R([x24[0]]);
				let t149: R<1> = R([vaddq_u32(x22[0], t10[0])]);
				let t150: R<1>;
				let t151 = bits(&t147);
				if t151.count_ones() <= 2 {
					let t152 = core::mem::transmute::<R<2>, [u32; 32]>(x8);
					let mut t153 = [0u32; 16];
					let mut t154 = t151;
					while t154 != 0 {
						let j = t154.trailing_zeros() as usize;
						t154 &= t154 - 1;
						let t155 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), ((t152[16 + j] as u64) << 32 | t152[j] as u64) as usize as *const u8, 0u32);
						t153[j] = t155;
					}
					t150 = core::mem::transmute::<[u32; 16], R<1>>(t153);
				} else {
					t150 = i5f297755dbfa6683(l, lid0, t147, x8, 0u32);
				}
				let t156: R<1> = R([vaddq_u32(t150[0], t7[0])]);
				let t157: R<1> = R([vmulq_u32(t10[0], t156[0])]);
				let t158: R<1> = R([vaddq_u32(t149[0], t157[0])]);
				let t159: R<1> = R([t158[0]]);
				let t160 = x8 + cat_w(t159, Z1);
				sta_u32(t160, t147, t148);
			}
			let t161 = eq64(x23, splat64(0i64 as u64));
			let t162 = lt64s(splat64(0i64 as u64), x24);
			let t163: R<1> = R([vandq_u32(t161[0], t162[0])]);
			let t164: R<1> = R([vandq_u32(live[0], t163[0])]);
			{
				let t165: R<1>;
				let t166 = bits(&t164);
				if t166.count_ones() <= 2 {
					let t167 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
					let mut t168 = [0u32; 16];
					let mut t169 = t166;
					while t169 != 0 {
						let j = t169.trailing_zeros() as usize;
						t169 &= t169 - 1;
						let t170 = i8785c2347cffe6bc(l, lid0, splat(u32::MAX), x7, t167[j], 1u32);
						t168[j] = t170;
					}
					t165 = core::mem::transmute::<[u32; 16], R<1>>(t168);
				} else {
					t165 = i3454b666cfa3062e(l, lid0, t164, x7, x17, 1u32);
				}
				let t171: R<1> = R([t165[0]]);
				let t172 = splat64(x7 as usize as u64) + cat_w(t171, Z1);
				let t173 = cat_w(lo(t172), hi(t172));
				let t174 = id4b06221d51aeabb(l, lid0, t164, t173, t7);
				let t175: R<1>;
				let t176 = bits(&t164);
				if t176.count_ones() <= 2 {
					let t177 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
					let mut t178 = [0u32; 16];
					let mut t179 = t176;
					while t179 != 0 {
						let j = t179.trailing_zeros() as usize;
						t179 &= t179 - 1;
						let t180 = i8785c2347cffe6bc(l, lid0, splat(u32::MAX), x7, t177[j], 3u32);
						t178[j] = t180;
					}
					t175 = core::mem::transmute::<[u32; 16], R<1>>(t178);
				} else {
					t175 = i3454b666cfa3062e(l, lid0, t164, x7, x17, 3u32);
				}
				let t181: R<1> = R([vaddq_u32(x16[0], t7[0])]);
				let t182: R<1> = R([t175[0]]);
				let t183 = splat64(x7 as usize as u64) + cat_w(t182, Z1);
				let t184 = cat_w(lo(t183), hi(t183));
				x25 = i18748cbb1bc0f8a0(l, lid0, t164, t184, t181);
				let t185: R<1>;
				let t186 = bits(&t164);
				if t186.count_ones() <= 2 {
					let t187 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
					let mut t188 = [0u32; 16];
					let mut t189 = t186;
					while t189 != 0 {
						let j = t189.trailing_zeros() as usize;
						t189 &= t189 - 1;
						let t190 = ia9eea6f7ff942b5a(l, lid0, splat(u32::MAX), x7, t187[j]);
						t188[j] = t190;
					}
					t185 = core::mem::transmute::<[u32; 16], R<1>>(t188);
				} else {
					t185 = ibd061457d81b382a(l, lid0, t164, x7, x16);
				}
				let t191: R<1> = R([vaddq_u32(x18[0], t7[0])]);
				let t192: R<1> = R([vaddq_u32(t191[0], t34[0])]);
				let t193: R<1> = R([vmulq_u32(t10[0], t192[0])]);
				let t194: R<1> = R([vaddq_u32(t185[0], t193[0])]);
				let t195 = cat_w(lo(x25), Z1);
				let t196 = words1(t194);
				stj_u64(t164, t195, |j| (x7 as *mut u8).add(t196[j] as usize * 1));
				let t197: R<1>;
				let t198 = bits(&t164);
				if t198.count_ones() <= 2 {
					let t199 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
					let mut t200 = [0u32; 16];
					let mut t201 = t198;
					while t201 != 0 {
						let j = t201.trailing_zeros() as usize;
						t201 &= t201 - 1;
						let t202 = i0e792f2cc39c296f(l, lid0, splat(u32::MAX), x7, t199[j]);
						t200[j] = t202;
					}
					t197 = core::mem::transmute::<[u32; 16], R<1>>(t200);
				} else {
					t197 = i2566268ce603d243(l, lid0, t164, x7, x17);
				}
				let t203 = splat(5u32);
				let t204: R<1> = R([vaddq_u32(x18[0], t203[0])]);
				let t205: R<1> = R([vmulq_u32(t10[0], t204[0])]);
				let t206: R<1> = R([t197[0]]);
				let t207 = splat64(x7 as usize as u64) + cat_w(t206, Z1);
				let t208 = cat_w(lo(t207), hi(t207));
				let t209: R<1> = R([t205[0]]);
				let t210 = t208 + cat_w(t209, Z1);
				let t211 = id4b06221d51aeabb(l, lid0, t164, t210, t7);
			}
			let t212: R<1> = R([vbicq_u32(live[0], t163[0])]);
			{
				let t213 = lt64s(splat64(0i64 as u64), x23);
				let t214 = eq64(x24, splat64(0i64 as u64));
				let t215: R<1> = R([vandq_u32(t213[0], t214[0])]);
				let t216: R<1> = R([vandq_u32(t212[0], t215[0])]);
				{
					let t217: R<1>;
					let t218 = bits(&t216);
					if t218.count_ones() <= 2 {
						let t219 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
						let mut t220 = [0u32; 16];
						let mut t221 = t218;
						while t221 != 0 {
							let j = t221.trailing_zeros() as usize;
							t221 &= t221 - 1;
							let t222 = i8785c2347cffe6bc(l, lid0, splat(u32::MAX), x7, t219[j], 1u32);
							t220[j] = t222;
						}
						t217 = core::mem::transmute::<[u32; 16], R<1>>(t220);
					} else {
						t217 = i3454b666cfa3062e(l, lid0, t216, x7, x17, 1u32);
					}
					let t223: R<1> = R([t217[0]]);
					let t224 = splat64(x7 as usize as u64) + cat_w(t223, Z1);
					let t225 = cat_w(lo(t224), hi(t224));
					let t226 = id4b06221d51aeabb(l, lid0, t216, t225, t113);
				}
			}
			let t227 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t227[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `po_range`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75997040b474595f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<2>, x4: &mut R<1>) -> R<1> {
	let mut x9: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x11, mut x15, mut x16, mut x17] = [Z1; 8];
	let [mut x10, mut x13, mut x14] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 128);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x1b as *const u8, t3, 128);
	let t5 = ic3406835ba700319(l, lid0, live, x0, t4, x1b.wrapping_add(72u64 as usize), x1i, x2);
	let t6 = icb83e7a82f756777(l, lid0, live, x0, t2, x1b.wrapping_add(72u64 as usize), x1i, t5);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	let mut t8: R<1> = t6;
	if any(&t7) {
		let t9 = i2ae3f88b9baa0d1d(l, lid0, t7, x0, x1b, x1i, x2, x3);
		let t10 = splat(1u32);
		let t11: R<1> = R([vceqq_u32(t9[0], t10[0])]);
		t8 = R([vbslq_u32(t7[0], t11[0], t8[0])]);
	}
	x8 = t8;
	let t12 = ic3bcbd9097c69576(l, lid0, live, x0, x1b, x1i, x2);
	let t13: R<1> = R([vmvnq_u32(t12[0])]);
	let t14: R<1> = R([vorrq_u32(t13[0], x8[0])]);
	let t15: R<1> = R([vbicq_u32(live[0], t14[0])]);
	let mut t16: R<1> = t14;
	if any(&t15) {
		let t17 = i569da5beb552cc80(l, lid0, t15, x0, x1b, x1i, x2, x3, &mut x5);
		let t18: R<1>;
		let t19 = bits(&t15);
		if t19.count_ones() <= 2 {
			let t20 = core::mem::transmute::<R<1>, [u32; 16]>(t17);
			let mut t21 = [0u32; 16];
			let mut t22 = t19;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = idcf82539536700f9(l, lid0, splat(u32::MAX), t20[j]);
				t21[j] = t23;
			}
			t18 = core::mem::transmute::<[u32; 16], R<1>>(t21);
		} else {
			t18 = i2b891e2335a1efd6(l, lid0, t15, t17);
		}
		let t24 = splat(2u32);
		let t25: R<1> = R([vcgtq_u32(t18[0], t24[0])]);
		t16 = R([vbslq_u32(t15[0], t25[0], t16[0])]);
	}
	let t26: R<1> = R([vandq_u32(live[0], t16[0])]);
	{
		let t27 = splat(4294967295u32);
		res = R([vbslq_u32(t26[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], t26[0])]);
	}
	if any(&live) {
		let t28 = i67c2478c65729145(l, lid0, live, x0, x1b, x1i, x2, &mut x6, &mut x7);
		let t29 = splat(4294967295u32);
		let t30: R<1> = R([vceqq_u32(t28[0], t29[0])]);
		let t31: R<1> = R([vceqq_u32(x7[0], t29[0])]);
		let t32: R<1> = R([vceqq_u32(x6[0], t29[0])]);
		let t33: R<1> = R([vandq_u32(t31[0], t32[0])]);
		let t34: R<1> = R([vorrq_u32(t30[0], t33[0])]);
		let t35: R<1> = R([vbicq_u32(live[0], t34[0])]);
		let mut t36: R<1> = t34;
		if any(&t35) {
			let t37 = id9c78fd3977dd7af(l, lid0, t35, x0, x1b, x1i, x2);
			t36 = R([vbslq_u32(t35[0], t37[0], t36[0])]);
		}
		let t38: R<1> = R([vandq_u32(live[0], t36[0])]);
		{
			res = R([vbslq_u32(t38[0], t29[0], res[0])]);
			live = R([vbicq_u32(live[0], t38[0])]);
		}
		if any(&live) {
			x9 = 0u32;
			let mut t39 = live;
			loop {
				let t40 = ix_on(t39, t0);
				let t41 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t40, 128);
				let t42 = splat(x9);
				let t43: R<1> = R([vcltq_u32(t42[0], t41[0])]);
				t39 = R([vandq_u32(t39[0], t43[0])]);
				if !any(&t39) { break; }
				let mut t44 = Z1;
				let t45 = shr64(x3, (x9 as u64) as u32);
				let t46 = splat(1u32);
				let t47: R<1> = R([vandq_u32(t45[0], t46[0])]);
				let t48 = ne64(cat_w(t47, Z1), splat64(0u64));
				let t49: R<1> = R([vbicq_u32(t39[0], t48[0])]);
				let mut t50: R<1> = t48;
				if any(&t49) {
					let t51 = splat(x9);
					let t52 = ia79dc6525d93f785(l, lid0, t49, x0, x1b, x1i, t51);
					let t53 = ix_on(t49, t0);
					let t54 = ld_u64(x1b as *const u8, t53, 128);
					let t55: R<2>;
					let t56 = bits(&t49);
					if t56.count_ones() <= 2 {
						let t57 = core::mem::transmute::<R<2>, [u32; 32]>(t54);
						let mut t58 = [0u32; 32];
						let mut t59 = t56;
						while t59 != 0 {
							let j = t59.trailing_zeros() as usize;
							t59 &= t59 - 1;
							let t60 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), ((t57[16 + j] as u64) << 32 | t57[j] as u64) as usize as *const u8, 26u32);
							let t61: u64 = t60 as u64;
							t58[j] = t61 as u32;
							t58[16 + j] = (t61 >> 32) as u32;
						}
						t55 = core::mem::transmute::<[u32; 32], R<2>>(t58);
					} else {
						t55 = i3101405974d17494(l, lid0, t49, t54, 26u32);
					}
					let t62 = ne64(t52, t55);
					t50 = R([vbslq_u32(t49[0], t62[0], t50[0])]);
				}
				let t63: R<1> = R([vbicq_u32(t39[0], t50[0])]);
				let mut t64: R<1> = t50;
				if any(&t63) {
					let t65 = splat(x9);
					let t66 = ibf8e5319919cdf3e(l, lid0, t63, x0, x1b, x1i, t65);
					let t67 = splat(2u32);
					let t68: R<1> = R([vcneq_u32(t66[0], t67[0])]);
					t64 = R([vbslq_u32(t63[0], t68[0], t64[0])]);
				}
				let t69: R<1> = R([vandq_u32(t39[0], t64[0])]);
				if any(&t69) {
					t44 = R([vorrq_u32(t44[0], t69[0])]);
				}
				let t70: R<1> = R([vbicq_u32(vandq_u32(t39[0], live[0]), t44[0])]);
				if any(&t70) {
					let t71 = splat(x9);
					x10 = i30aa23f4c62f9355(l, lid0, t70, x0, x1b, x1i, t71);
					x11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x12 = 2u32;
					loop {
						if !(x12 < 6u32) { break; }
						let t72: R<1> = R([vbicq_u32(t70[0], x11[0])]);
						let mut t73: R<1> = x11;
						if any(&t72) {
							let t74 = ix_on(t72, t0);
							let t75 = ld_u64(x1b as *const u8, t74, 128);
							let t76: R<2>;
							let t77 = bits(&t72);
							if t77.count_ones() <= 2 {
								let t78 = core::mem::transmute::<R<2>, [u32; 32]>(t75);
								let mut t79 = [0u32; 32];
								let mut t80 = t77;
								while t80 != 0 {
									let j = t80.trailing_zeros() as usize;
									t80 &= t80 - 1;
									let t81 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), ((t78[16 + j] as u64) << 32 | t78[j] as u64) as usize as *const u8, 7u32.wrapping_add(x12));
									let t82: u64 = t81 as u64;
									t79[j] = t82 as u32;
									t79[16 + j] = (t82 >> 32) as u32;
								}
								t76 = core::mem::transmute::<[u32; 32], R<2>>(t79);
							} else {
								t76 = i3101405974d17494(l, lid0, t72, t75, 7u32.wrapping_add(x12));
							}
							let t83 = ne64(t76, splat64(0i64 as u64));
							let t84: R<1> = R([vandq_u32(t72[0], t83[0])]);
							let mut t85: R<1> = t83;
							if any(&t84) {
								let t86 = ix_on(t84, t0);
								let t87 = ld_u64(x1b as *const u8, t86, 128);
								let t88: R<2>;
								let t89 = bits(&t84);
								if t89.count_ones() <= 2 {
									let t90 = core::mem::transmute::<R<2>, [u32; 32]>(t87);
									let mut t91 = [0u32; 32];
									let mut t92 = t89;
									while t92 != 0 {
										let j = t92.trailing_zeros() as usize;
										t92 &= t92 - 1;
										let t93 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), ((t90[16 + j] as u64) << 32 | t90[j] as u64) as usize as *const u8, 7u32.wrapping_add(x12));
										let t94: u64 = t93 as u64;
										t91[j] = t94 as u32;
										t91[16 + j] = (t94 >> 32) as u32;
									}
									t88 = core::mem::transmute::<[u32; 32], R<2>>(t91);
								} else {
									t88 = i3101405974d17494(l, lid0, t84, t87, 7u32.wrapping_add(x12));
								}
								let t95 = eq64(t88, x10);
								t85 = R([vbslq_u32(t84[0], t95[0], t85[0])]);
							}
							t73 = R([vbslq_u32(t72[0], t85[0], t73[0])]);
						}
						x11 = t73;
						let t96 = x12;
						x12 = x12.wrapping_add(1u32);
					}
					let t97: R<1> = R([vmvnq_u32(x11[0])]);
					let t98: R<1> = R([vandq_u32(t70[0], t97[0])]);
					if any(&t98) {
						t44 = R([vorrq_u32(t44[0], t98[0])]);
					}
					let t99: R<1> = R([vbicq_u32(vandq_u32(t70[0], live[0]), t44[0])]);
					if any(&t99) {
						let t100 = splat(x9);
						x15 = iecc8cf5aa9996767(l, lid0, t99, x0, x1b, x1i, t100, 0u32, &mut x13);
						let t101 = splat(x9);
						x16 = iecc8cf5aa9996767(l, lid0, t99, x0, x1b, x1i, t101, 1u32, &mut x14);
						let t102: R<1> = R([vceqq_u32(x15[0], t46[0])]);
						let t103: R<1> = R([vandq_u32(t99[0], t102[0])]);
						let mut t104: R<1> = t102;
						if any(&t103) {
							let t105 = i3605d7808095a6b7(l, lid0, t103, x0, x1b, x1i, x16, x14, x3);
							t104 = R([vbslq_u32(t103[0], t105[0], t104[0])]);
						}
						let mut t106 = Z1;
						let t107: R<1> = R([vandq_u32(t99[0], t104[0])]);
						let t108: R<1> = R([vbicq_u32(t99[0], t104[0])]);
						if any(&t107) {
							let t109 = ib77b1365879897e7(l, lid0, t107, x0, x1b, x1i, x2, x13, x3);
							t106 = R([vbslq_u32(t107[0], t109[0], t106[0])]);
						}
						{
							t106 = R([vbslq_u32(t108[0], t29[0], t106[0])]);
						}
						x17 = t106;
						let t110: R<1> = R([vceqq_u32(x17[0], t29[0])]);
						let t111: R<1> = R([vceqq_u32(x16[0], t46[0])]);
						let t112: R<1> = R([vandq_u32(t110[0], t111[0])]);
						let t113: R<1> = R([vandq_u32(t99[0], t112[0])]);
						let mut t114: R<1> = t112;
						if any(&t113) {
							let t115 = i3605d7808095a6b7(l, lid0, t113, x0, x1b, x1i, x15, x13, x3);
							t114 = R([vbslq_u32(t113[0], t115[0], t114[0])]);
						}
						let t116: R<1> = R([vandq_u32(t99[0], t114[0])]);
						if any(&t116) {
							let t117 = ib77b1365879897e7(l, lid0, t116, x0, x1b, x1i, x2, x14, x3);
							x17 = R([vbslq_u32(t116[0], t117[0], x17[0])]);
						}
						let t118: R<1> = R([vcneq_u32(x17[0], t29[0])]);
						let t119: R<1> = R([vandq_u32(t99[0], t118[0])]);
						if any(&t119) {
							(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t119[0], x17[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
							let t120 = splat(x9);
							res = R([vbslq_u32(t119[0], t120[0], res[0])]);
							live = R([vbicq_u32(live[0], t119[0])]);
						}
					}
				}
				let t121: R<1> = R([vandq_u32(t39[0], live[0])]);
				let t122 = x9;
				x9 = x9.wrapping_add(1u32);
				t39 = R([vandq_u32(t39[0], live[0])]);
			}
			if any(&live) {
				res = R([vbslq_u32(live[0], t29[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `chunk_rows`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `wv_head_col`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75fb370e7473151a(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(x2 as usize as u64);
	let t1 = splat64(x3 as usize as u64);
	let t2 = splat64(x4 as usize as u64);
	let t3 = i0888ba981e9036b3(l, lid0, live, arg0, x1, t0, t1, t2, x5, x6, x7);
	let t4 = i76407ef7fb0397e1(l, lid0, live, x8, x9);
	res = i14408eb9c42c0a45(l, lid0, live, t3.as_ptr() as *const u8, 0u32, t4);
	return res;
}

/// `st_col`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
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
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `drop_parts_header_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7648485110443d8e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg2.wrapping_add(0usize) as *const u64).read_unaligned() as u32);
			i8173ce7b6f0c2fdd(l, lid0, live, t11, t12);
			let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t14 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t13, (t14.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `wave_head_size_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7655c9409a478075(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x23: *const u8 = core::ptr::null();
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let [mut x15, mut x20, mut x21, mut x22] = [Z1; 4];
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = 0u32;
		x14 = 16u32;
		let t11 = Z1;
		x15 = t11;
		x16 = 0u32;
		x17 = 0u32;
		x18 = (arg2 as *const u32).read_unaligned();
		x19 = 0u32;
		let mut t12 = live;
		loop {
			let t13: R<1>;
			let t14 = bits(&t12);
			if t14.count_ones() <= 2 {
				let mut t15 = [0u32; 16];
				let mut t16 = t14;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					let t17 = i6c8e98bfafafbb28(l, lid0, splat(u32::MAX), x11);
					t15[j] = t17;
				}
				t13 = core::mem::transmute::<[u32; 16], R<1>>(t15);
			} else {
				let t18 = i6c8e98bfafafbb28(l, lid0, t12, x11);
				t13 = splat(t18);
			}
			let t19 = splat(x19);
			let t20: R<1> = R([vcltq_u32(t19[0], t13[0])]);
			t12 = R([vandq_u32(t12[0], t20[0])]);
			if !any(&t12) { break; }
			let t21: R<1>;
			let t22 = bits(&t12);
			if t22.count_ones() <= 2 {
				let mut t23 = [0u32; 16];
				let mut t24 = t22;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x11, x19, 3u32);
					t23[j] = t25;
				}
				t21 = core::mem::transmute::<[u32; 16], R<1>>(t23);
			} else {
				let t26 = ida1ddee9d697f8f3(l, lid0, t12, x11, x19, 3u32);
				t21 = splat(t26);
			}
			let t27 = ix_on(t12, t21);
			let t28 = ld_u32(x11 as *const u8, t27, 1);
			let t29: R<1> = R([vshlq_u32(t28[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
			let t30 = splat(6u32);
			let t31: R<1> = R([vceqq_u32(t29[0], t30[0])]);
			let t32: R<1> = R([vandq_u32(t31[0], t12[0])]);
			if any(&t32) {
				let t33: R<1>;
				let t34 = bits(&t12);
				if t34.count_ones() <= 2 {
					let mut t35 = [0u32; 16];
					let mut t36 = t34;
					while t36 != 0 {
						let j = t36.trailing_zeros() as usize;
						t36 &= t36 - 1;
						let t37 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x11, x19, 0u32);
						t35[j] = t37;
					}
					t33 = core::mem::transmute::<[u32; 16], R<1>>(t35);
				} else {
					let t38 = ida1ddee9d697f8f3(l, lid0, t12, x11, x19, 0u32);
					t33 = splat(t38);
				}
				let t39 = ix_on(t12, t33);
				let t40 = ld_u32(x11 as *const u8, t39, 1);
				let t41: R<1>;
				let t42 = bits(&t12);
				if t42.count_ones() <= 2 {
					let t43 = core::mem::transmute::<R<1>, [u32; 16]>(t40);
					let mut t44 = [0u32; 16];
					let mut t45 = t42;
					while t45 != 0 {
						let j = t45.trailing_zeros() as usize;
						t45 &= t45 - 1;
						let t46 = i6c26bb9a131a7cc4(l, lid0, splat(u32::MAX), x12, t43[j], x18);
						t44[j] = t46;
					}
					t41 = core::mem::transmute::<[u32; 16], R<1>>(t44);
				} else {
					let t47 = splat64(x12 as usize as u64);
					let t48 = splat(x18);
					t41 = i0fd1b167d49e3a0e(l, lid0, t12, t47, t40, t48);
				}
				x20 = t41;
				let t49: R<1>;
				let t50 = bits(&t12);
				if t50.count_ones() <= 2 {
					let t51 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
					let mut t52 = [0u32; 16];
					let mut t53 = t50;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x12, t51[j]);
						t52[j] = t54;
					}
					t49 = core::mem::transmute::<[u32; 16], R<1>>(t52);
				} else {
					let t55 = splat64(x12 as usize as u64);
					t49 = i6b371e870e33c626(l, lid0, t12, t55, x20);
				}
				x21 = t49;
				let t56 = x13;
				x13 = x13.wrapping_add(1u32);
				let t57: R<1>;
				let t58 = bits(&t12);
				if t58.count_ones() <= 2 {
					let t59 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
					let mut t60 = [0u32; 16];
					let mut t61 = t58;
					while t61 != 0 {
						let j = t61.trailing_zeros() as usize;
						t61 &= t61 - 1;
						let t62 = ibd14fec1350702d3(l, lid0, splat(u32::MAX), x12, t59[j]);
						t60[j] = if t62 { u32::MAX } else { 0 };
					}
					t57 = core::mem::transmute::<[u32; 16], R<1>>(t60);
				} else {
					t57 = ib5adf6aca5ead13e(l, lid0, t12, x12, x20);
				}
				let t63: R<1> = R([vandq_u32(t57[0], t12[0])]);
				if any(&t63) {
					let t64 = x16;
					x16 = x16.wrapping_add(1u32);
					let t65 = splat(2u32);
					let t66: R<1> = R([vaddq_u32(x21[0], t65[0])]);
					let t67: R<1> = R([vcgtq_u32(t66[0], x15[0])]);
					let t68: R<1> = R([vandq_u32(t67[0], t12[0])]);
					if any(&t68) {
						let t69: R<1> = R([vaddq_u32(x21[0], t65[0])]);
						x15 = R([vbslq_u32(t12[0], t69[0], x15[0])]);
					}
					let t70 = splat(1u32);
					let t71: R<1> = R([vsubq_u32(x21[0], t70[0])]);
					let t72 = splat(11u32);
					let t73: R<1> = R([vaddq_u32(t71[0], t72[0])]);
					let t74: R<1> = R([vcgtq_u32(t73[0], x15[0])]);
					let t75: R<1> = R([vandq_u32(t74[0], t12[0])]);
					if any(&t75) {
						let t76: R<1> = R([vsubq_u32(x21[0], t70[0])]);
						let t77: R<1> = R([vaddq_u32(t76[0], t72[0])]);
						x15 = R([vbslq_u32(t12[0], t77[0], x15[0])]);
					}
				} else {
					let t78: R<1> = R([vcgtq_u32(x21[0], x15[0])]);
					let t79: R<1> = R([vandq_u32(t78[0], t12[0])]);
					if any(&t79) {
						x15 = R([vbslq_u32(t12[0], x21[0], x15[0])]);
					}
				}
			}
			let t80: R<1> = R([vandq_u32(t12[0], live[0])]);
			let t81 = x19;
			x19 = x19.wrapping_add(1u32);
		}
		loop {
			if !(x14 < 2u32.wrapping_mul(x13)) { break; }
			x14 = x14.wrapping_mul(2u32);
		}
		if ((x16) > (0u32)) {
			x17 = i3613f6bb128e645b(l, lid0, live, 2u32.wrapping_mul(x16));
		}
		let t82 = splat(8u32);
		let t83: R<1> = R([vmulq_u32(t82[0], x15[0])]);
		let t84 = splat(x14);
		let t85: R<1> = R([vmulq_u32(t83[0], t84[0])]);
		let t86 = splat(384u32.wrapping_add(16u32.wrapping_mul(x14)));
		x22 = R([vaddq_u32(t86[0], t85[0])]);
		let t87: R<1> = R([vmulq_u32(t82[0], x15[0])]);
		let t88 = splat(16u32);
		let t89: R<1> = R([vaddq_u32(t88[0], t87[0])]);
		let t90 = splat(x17);
		let t91: R<1> = R([vmulq_u32(t90[0], t89[0])]);
		let t92: R<1> = R([vaddq_u32(x22[0], t91[0])]);
		let t93 = cat_w(lo(t92), Z1);
		let t94 = i74908a7f52f26a19(l, lid0, live, arg5, 4u32, t93);
		if !(t94) {
			return;
		}
		x23 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		(x23.wrapping_add(320usize) as *mut u32).write_unaligned(x14);
		let t95 = bits(&live);
		if t95 != 0 {
		    let j = 31 - t95.leading_zeros() as usize;
		    (x23.wrapping_add(324usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x15)[j]);
		}
		(x23.wrapping_add(328usize) as *mut u32).write_unaligned(x17);
		x24 = 0u32;
		loop {
			if !(x24 < 4u32.wrapping_mul(x14)) { break; }
			(x23.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(x24)) as u64) as usize) as *mut u32).write_unaligned(0u32);
			let t96 = x24;
			x24 = x24.wrapping_add(1u32);
		}
		x25 = 0u32;
		loop {
			if !(x25 < 4u32.wrapping_mul(x17)) { break; }
			let t97 = splat(4u32.wrapping_mul(x25));
			let t98: R<1> = R([vaddq_u32(x22[0], t97[0])]);
			let t99 = words1(t98);
			stj_u32(live, t11, |j| (x23 as *mut u8).add(t99[j] as usize * 1));
			let t100 = x25;
			x25 = x25.wrapping_add(1u32);
		}
	}
}

/// `delta_key_next_at`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76770aa9d4fe605b(l: &Launch, lid0: u32, k: R<1>, x0: u64, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = i6d83eb77cf3ec40b(l, lid0, live, x0.wrapping_add(4u64.wrapping_mul((x1 as u64).wrapping_add(1u64))));
	return res;
}

/// `bloom_word_at`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76862d642ca070be(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0x = [0u32; 16];
	let mut t0y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t0x.as_mut_ptr().add(16 * r), x3[r]); vst1q_u32(t0y.as_mut_ptr().add(16 * r), x2[r]); }
	for j in 0..16 { t0x[j] = (t0x[j] as u32).checked_div(t0y[j] as u32).unwrap_or(0) as u32; }
	let t1: R<1> = R([vld1q_u32(t0x.as_ptr().add(0))]);
	let t2 = i2e7ff3d92a83bab7(l, lid0, live, x1, t1);
	let t3 = splat(8u32);
	let t4: R<1> = R([vmulq_u32(t3[0], t2[0])]);
	let t5 = splat(400u32);
	let t6: R<1> = R([vaddq_u32(t5[0], t4[0])]);
	let t7 = ix_on(live, t6);
	let t8 = ld_u64(x0 as *const u8, t7, 1);
	x4 = R([t8[0]]);
	let t9 = splat64(x0 as usize as u64);
	let t10 = i9b1c3f4b861184ea(l, lid0, live, t9, x4, 8u32);
	let mut t11x = [0u32; 16];
	let mut t11y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t11x.as_mut_ptr().add(16 * r), x3[r]); vst1q_u32(t11y.as_mut_ptr().add(16 * r), x2[r]); }
	for j in 0..16 { t11x[j] = (t11x[j] as u32).checked_rem(t11y[j] as u32).unwrap_or(0) as u32; }
	let t12: R<1> = R([vld1q_u32(t11x.as_ptr().add(0))]);
	let t13: R<1> = R([vmulq_u32(t3[0], t12[0])]);
	res = R([vaddq_u32(t10[0], t13[0])]);
	return res;
}

/// `i128_min`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76a092ae3b243bfd(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [[u8; 16]; 16] {
	let mut live = k;
	let mut res: [[u8; 16]; 16] = [[0u8; 16]; 16];
	let t0 = i372f517e2ef7337d(l, lid0, live, x1b, x1i, x0b, x0i);
	let t1 = ibd10874c239b7478(l, lid0, live, t0, x1b, x1i, x0b, x0i);
	for j in 0..16 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `cache_col`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76a13cc84f2dae8f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	res = ld_u16(x0.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x2) as u64) as usize) as *const u8, t0, 1);
	return res;
}

/// `parts_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76edd25a652fc16c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if (8u32) == 8u32 && ((x1.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 15 * ((8u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x0 as *const u8).add((x1.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
		let t2 = vld2q_u32((t1 as *const u32).add(0));
		t0 = R([t2.0, t2.1]);
	} else {
		let mut t3 = Z2;
		if ((x1.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 15 * ((8u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t4 = (x0 as *const u8).add((x1.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
			let t5 = (8u32 as usize) * 1;
			t3 = ldj_u64(|j| t4.add(j * t5) as *const u8);
		} else {
			let t6: R<1> = R([vmlaq_u32(vdupq_n_u32(x1.wrapping_mul(8u32).wrapping_add(336u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
			let t7 = ix_on(live, t6);
			t3 = ld_u64(x0 as *const u8, t7, 1);
		}
		t0 = t3;
	}
	res = t0;
	return res;
}

/// `probe_open`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i77198ffb282118ed(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) {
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
				let t139 = i35bdc6390cf422d5(l, lid0, live, x0b, x0i, t3.as_ptr() as *const u8, 0u32);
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
											iefbd6f1376c69a03(l, lid0, t311, t318, x11);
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
									let t387 = i9a376e827a92c760(l, lid0, t379, t386, t3.as_ptr() as *const u8, 0u32, x21, x5);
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

/// `state_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i772f3d19c48ebc54(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ic4a258fd651f7426(l, lid0, live, x0, x1, x2);
	let t1 = ie8835a0165756e3e(l, lid0, live, x0, t0);
	res = i034dcc8d62770ea2(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `wave_seed_seed_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i778347b77055d0e1(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i171ea249febf099e(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i171ea249febf099e(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_holds`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i779920ffd25a6f2a(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut x7 = Z1;
	let [mut x4, mut x5, mut x6] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 144);
	let t2 = addrs_w(x4, live);
	let t3 = Z1;
	let t4 = i76407ef7fb0397e1(l, lid0, live, x3, t3);
	x5 = i63bace2a0b662150(l, lid0, live, x0b, x0i, x1, x2, t4);
	let t5 = splat(1u32);
	let t6 = i76407ef7fb0397e1(l, lid0, live, x3, t5);
	x6 = i63bace2a0b662150(l, lid0, live, x0b, x0i, x1, x2, t6);
	x7 = i1501218a68f73c85(l, lid0, live, x4, x3);
	let t7: R<1> = R([vceqq_u32(x7[0], t3[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	{
		let t9 = eq64(x5, x6);
		res = R([vbslq_u32(t8[0], t9[0], res[0])]);
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t10: R<1> = R([vceqq_u32(x7[0], t5[0])]);
		let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
		{
			let t12 = ne64(x5, x6);
			res = R([vbslq_u32(t11[0], t12[0], res[0])]);
			live = R([vbicq_u32(live[0], t11[0])]);
		}
		if any(&live) {
			let t13 = splat(2u32);
			let t14: R<1> = R([vceqq_u32(x7[0], t13[0])]);
			let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
			{
				let t16 = lt64s(x5, x6);
				res = R([vbslq_u32(t15[0], t16[0], res[0])]);
				live = R([vbicq_u32(live[0], t15[0])]);
			}
			if any(&live) {
				let t17 = splat(3u32);
				let t18: R<1> = R([vceqq_u32(x7[0], t17[0])]);
				let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
				{
					let t20 = ge64s(x6, x5);
					res = R([vbslq_u32(t19[0], t20[0], res[0])]);
					live = R([vbicq_u32(live[0], t19[0])]);
				}
				if any(&live) {
					let t21 = splat(4u32);
					let t22: R<1> = R([vceqq_u32(x7[0], t21[0])]);
					let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
					{
						let t24 = lt64s(x6, x5);
						res = R([vbslq_u32(t23[0], t24[0], res[0])]);
						live = R([vbicq_u32(live[0], t23[0])]);
					}
					if any(&live) {
						let t25 = ge64s(x5, x6);
						res = R([vbslq_u32(live[0], t25[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `kill_less`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i77a8abf871356497(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> bool {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x3 = (a0.wrapping_add((a1.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	x4 = (a0.wrapping_add((a1.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned();
	if ((x3) != (x4)) {
		res = x3 < x4;
		return res;
	}
	x5 = (a0.wrapping_add((a2.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	x6 = (a0.wrapping_add((a2.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned();
	if ((x5) != (x6)) {
		res = x5 < x6;
		return res;
	}
	res = x1 < x2;
	return res;
}

/// `house_hash_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i77e57e22ad86a4ad(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ib969cad30dabc045(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib969cad30dabc045(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `consolidate_ranks_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i780af98f4d5f0ef7(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = id8b14a66ad014a15(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = id8b14a66ad014a15(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

