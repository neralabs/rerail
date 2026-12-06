//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_chain_words`.
#[inline]
pub(super) unsafe fn i8f0df5d41c39d9b6(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 12u32.wrapping_add(8u32.wrapping_mul(x0.wrapping_add(1u32))).wrapping_add(4u32.wrapping_mul(x1.wrapping_add(x2)));
	return res;
}

/// `own_live`.
pub(super) unsafe fn i8f21f7a4087aa8cf(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3b: *const u8, x3i: u32, x4: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i97aba4e36655b56f(l, lid0, live, x3b, x3i, x4);
	let t1 = !t0;
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x5 = ib1e2701c2bff8491(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5 = cne_r(x6, x2);
			t4 = t4 & t5;
			if !any(&t4) { break; }
			let t6 = ief9a5e5d927dcf60(l, lid0, t4, x0, x6);
			let t7 = i33345a86d4d350b1(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
			let t8 = t4 & t7;
			{
				let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t8, t9, res);
				live = live & !t8;
			}
			let t10 = t4 & live;
			if any(&t10) {
				let t11 = iota(0u32);
				let t12 = ix_on(t10, t11);
				x6 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t12, 80);
			}
			let t13 = t4 & live;
			t4 = t4 & live;
		}
		if any(&live) {
			let t14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t14, res);
			live = live & !live;
		}
	}
	res
}

/// `ic_mask`.
pub(super) unsafe fn i8f3062660cf2841b(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = Z2;
	let t1 = ceq_r(x0, t0);
	let mut t2 = Z4;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = splat64(0u64);
		t2 = bsl_w(t3, t5, t2);
	}
	{
		let t6 = splat(64u32);
		let t7 = cge_r(x0, t6);
		let mut t8 = Z4;
		let t9 = t4 & t7;
		let t10 = t4 & !t7;
		{
			let t11 = splat64(!0u64);
			t8 = bsl_w(t9, t11, t8);
		}
		{
			let t12: R<2> = lo(x0);
			let t13 = shlv64(splat64(1u64), t12);
			let t14 = t13 - splat64(1u64);
			t8 = bsl_w(t10, t14, t8);
		}
		t2 = bsl_w(t4, t8, t2);
	}
	res = t2;
	return res;
}

/// `wv_key_lowest`.
pub(super) unsafe fn i8f384938dc1d71f6(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>) -> R<2> {
	let mut x15 = [[0u8; 208]; 8];
	let mut x11: u32 = 0;
	let mut x19: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x12, mut x13, mut x16, mut x17, mut x18, mut x20, mut x21] = [Z2; 10];
	let [mut x9, mut x10, mut x14] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x5, t0);
	let t2 = live & t1;
	{
		res = bsl_r(t2, t0, res);
		live = live & !t2;
	}
	if any(&live) {
		let t3 = Z2;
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
			let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 120);
			let t9: R<2>;
			let t10 = bits(&t5);
			if t10.count_ones() <= 2 {
				let t11 = words4(t8);
				let t12 = words2(x1);
				let mut t13 = [0u32; 8];
				let mut t14 = t10;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j]);
					t13[j] = t15;
				}
				t9 = regs2(t13);
			} else {
				t9 = icbe997ebadc373c4(l, lid0, t5, t8, x1);
			}
			let t16 = splat(x11);
			let t17 = clt_r(t16, t9);
			let t18 = splat(2u32);
			let t19 = clt_r(x6, t18);
			let t20 = t17 & t19;
			t5 = t5 & t20;
			if !any(&t5) { break; }
			let mut t21 = Z2;
			let t22 = ix_on(t5, t6);
			let t23 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t22, 120);
			let t24: R<2>;
			let t25 = bits(&t5);
			if t25.count_ones() <= 2 {
				let t26 = words4(t23);
				let t27 = words2(x2);
				let mut t28 = [0u32; 8];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = ia512dc333bf3c837(l, lid0, splat(u32::MAX), ((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j], x11);
					t28[j] = t30;
				}
				t24 = regs2(t28);
			} else {
				let t31 = splat(x11);
				t24 = i193d88961943e24a(l, lid0, t5, t23, x2, t31);
			}
			x12 = t24;
			let t32 = ix_on(t5, t6);
			let t33 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t32, 120);
			let t34: R<2>;
			let t35 = bits(&t5);
			if t35.count_ones() <= 2 {
				let t36 = words2(x1);
				let mut t37 = [0u32; 8];
				let mut t38 = t35;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = i810d499c41928af9(l, lid0, splat(u32::MAX), t36[j], x11);
					t37[j] = t39;
				}
				t34 = regs2(t37);
			} else {
				let t40 = splat(x11);
				t34 = ia1359a0fdae0f49b(l, lid0, t5, x1, t40);
			}
			let t41: R<2> = lo(t34);
			let t42 = t33 + cat_w(t41, Z2);
			x13 = lda_u32(t42, t5);
			let t43 = ceq_r(x12, t0);
			let t44 = splat(1u32);
			let t45 = cne_r(x13, t44);
			let t46 = splat(4u32);
			let t47 = cne_r(x13, t46);
			let t48 = t45 & t47;
			let t49 = splat(5u32);
			let t50 = cne_r(x13, t49);
			let t51 = t48 & t50;
			let t52 = t43 | t51;
			let t53 = t5 & t52;
			if any(&t53) {
				t21 = t21 | t53;
			}
			let t54: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t5[r], live[r]), t21[r])));
			if any(&t54) {
				let t55 = ceq_r(x13, t44);
				let mut t56 = Z4;
				let t57 = t54 & t55;
				let t58 = t54 & !t55;
				if any(&t57) {
					let t59 = ix_on(t57, t6);
					let t60 = ld_u64(x0b as *const u8, t59, 120);
					let t61 = ix_on(t57, t6);
					let t62 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t61, 120);
					let t63 = splat(x11);
					let t64 = iea76f0c8991c66be(l, lid0, t57, t60, t62, x2, x3, x4, t63);
					t56 = bsl_w(t57, t64, t56);
				}
				if any(&t58) {
					let t65 = ix_on(t58, t6);
					let t66 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t65, 120);
					let t67: R<2>;
					let t68 = bits(&t58);
					if t68.count_ones() <= 2 {
						let t69 = words2(x1);
						let mut t70 = [0u32; 8];
						let mut t71 = t68;
						while t71 != 0 {
							let j = t71.trailing_zeros() as usize;
							t71 &= t71 - 1;
							let t72 = i810d499c41928af9(l, lid0, splat(u32::MAX), t69[j], x11);
							t70[j] = t72;
						}
						t67 = regs2(t70);
					} else {
						let t73 = splat(x11);
						t67 = ia1359a0fdae0f49b(l, lid0, t58, x1, t73);
					}
					let t74: R<4>;
					let t75 = bits(&t58);
					if t75.count_ones() <= 2 {
						let t76 = words4(t66);
						let t77 = words2(t67);
						let mut t78 = [0u32; 16];
						let mut t79 = t75;
						while t79 != 0 {
							let j = t79.trailing_zeros() as usize;
							t79 &= t79 - 1;
							let t80 = i9c44fd97a340ad79(l, lid0, splat(u32::MAX), ((t76[8 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8, t77[j]);
							let t81: u64 = t80 as u64;
							t78[j] = t81 as u32;
							t78[8 + j] = (t81 >> 32) as u32;
						}
						t74 = regs4(t78);
					} else {
						t74 = i4cd05dd80ba711de(l, lid0, t58, t66, t67);
					}
					t56 = bsl_w(t58, t74, t56);
				}
				x14 = t56;
				let t82 = ceq_r(x6, t3);
				let t83 = t54 & t82;
				{
					x7 = bsl_r(t83, x12, x7);
					x9 = bsl_w(t83, x14, x9);
				}
				let t84 = t54 & !t82;
				{
					x8 = bsl_r(t84, x12, x8);
					x10 = bsl_w(t84, x14, x10);
				}
				let t85 = x6;
				x6 = x6 - t54;
			}
			let t86 = t5 & live;
			let t87 = x11;
			x11 = x11.wrapping_add(1u32);
		}
		let t88 = iota(x0i);
		let t89 = ix_on(live, t88);
		let t90 = ld_u64(x0b as *const u8, t89, 120);
		let t91 = i4adc73ec7020fc0b(l, lid0, live, t90, x5);
		let t92 = words2(live);
		for j in 0..8 { if t92[j] != 0 { core::ptr::copy(((t91.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x15.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
		let t93 = iota(0u32);
		let t94 = words2(t93);
		stj_u32(live, x6, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t94[j] as usize * 208));
		let t95: R<2> = lo(x8);
		let t96 = shl64(cat_w(t95, Z2), 4u64 as u32);
		let t97: R<2> = lo(x7);
		let t98 = cat_w(t97, Z2) | t96;
		let t99 = words2(t93);
		stj_u64(live, t98, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t99[j] as usize * 208));
		let t100 = words2(t93);
		stj_u64(live, x9, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t100[j] as usize * 208));
		let t101 = words2(t93);
		stj_u64(live, x10, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t101[j] as usize * 208));
		x16 = t0;
		x17 = i57f635dfcafdb72d(l, lid0, live, x15.as_mut_ptr() as *const u8, 0u32);
		let mut t102 = live;
		loop {
			let t103 = cne_r(x17, t0);
			t102 = t102 & t103;
			if !any(&t102) { break; }
			let mut t104 = Z2;
			let t105 = cge_r(x17, x16);
			let t106 = t102 & t105;
			if any(&t106) {
				t104 = t104 | t106;
			}
			let t107: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t102[r], live[r]), t104[r])));
			if any(&t107) {
				x18 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				x19 = 0u32;
				let mut t108 = t107;
				loop {
					let t109 = ix_on(t108, t88);
					let t110 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t109, 120);
					let t111: R<2>;
					let t112 = bits(&t108);
					if t112.count_ones() <= 2 {
						let t113 = words4(t110);
						let t114 = words2(x1);
						let mut t115 = [0u32; 8];
						let mut t116 = t112;
						while t116 != 0 {
							let j = t116.trailing_zeros() as usize;
							t116 &= t116 - 1;
							let t117 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t113[8 + j] as u64) << 32 | t113[j] as u64) as usize as *const u8, t114[j]);
							t115[j] = t117;
						}
						t111 = regs2(t115);
					} else {
						t111 = icbe997ebadc373c4(l, lid0, t108, t110, x1);
					}
					let t118 = splat(x19);
					let t119 = clt_r(t118, t111);
					let t120 = t119 & x18;
					t108 = t108 & t120;
					if !any(&t108) { break; }
					let t121: R<2>;
					let t122 = bits(&t108);
					if t122.count_ones() <= 2 {
						let t123 = words2(x1);
						let mut t124 = [0u32; 8];
						let mut t125 = t122;
						while t125 != 0 {
							let j = t125.trailing_zeros() as usize;
							t125 &= t125 - 1;
							let t126 = i810d499c41928af9(l, lid0, splat(u32::MAX), t123[j], x19);
							t124[j] = t126;
						}
						t121 = regs2(t124);
					} else {
						let t127 = splat(x19);
						t121 = ia1359a0fdae0f49b(l, lid0, t108, x1, t127);
					}
					x20 = t121;
					let t128 = ix_on(t108, t88);
					let t129 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t128, 120);
					let t130: R<2> = lo(x20);
					let t131 = t129 + cat_w(t130, Z2);
					x21 = lda_u32(t131, t108);
					let t132 = splat(3u32);
					let t133 = ceq_r(x21, t132);
					let t134 = t108 & t133;
					if any(&t134) {
						let t135 = ix_on(t134, t88);
						let t136 = ld_u64(x0b as *const u8, t135, 120);
						let t137 = ix_on(t134, t88);
						let t138 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t137, 120);
						let t139 = splat(x19);
						let t140 = iea76f0c8991c66be(l, lid0, t134, t136, t138, x2, x5, x17, t139);
						let t141 = ix_on(t134, t88);
						let t142 = ld_u64(x0b as *const u8, t141, 120);
						let t143 = ix_on(t134, t88);
						let t144 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t143, 120);
						let t145 = ix_on(t134, t88);
						let t146 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t145, 120);
						let t147 = splat(4u32);
						let t148 = x20 + t147;
						let t149: R<2> = lo(t148);
						let t150 = t146 + cat_w(t149, Z2);
						let t151 = lda_u32(t150, t134);
						let t152: R<2> = R(core::array::from_fn(|r| vshlq_u32(t151[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
						let t153 = splat(255u32);
						let t154 = t152 & t153;
						let t155 = iea76f0c8991c66be(l, lid0, t134, t142, t144, x2, x5, x17, t154);
						let t156 = eq64(t140, t155);
						x18 = bsl_r(t134, t156, x18);
					}
					let t157 = t108 & !t133;
					if any(&t157) {
						let t158 = splat(4u32);
						let t159 = ceq_r(x21, t158);
						let t160 = splat(5u32);
						let t161 = ceq_r(x21, t160);
						let t162 = t159 | t161;
						let t163 = t157 & t162;
						if any(&t163) {
							let t164 = ix_on(t163, t88);
							let t165 = ld_u64(x0b as *const u8, t164, 120);
							let t166 = ix_on(t163, t88);
							let t167 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t166, 120);
							let t168 = splat(x19);
							let t169 = iea76f0c8991c66be(l, lid0, t163, t165, t167, x2, x5, x17, t168);
							let t170 = ix_on(t163, t88);
							let t171 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t170, 120);
							let t172: R<4>;
							let t173 = bits(&t163);
							if t173.count_ones() <= 2 {
								let t174 = words4(t171);
								let t175 = words2(x20);
								let mut t176 = [0u32; 16];
								let mut t177 = t173;
								while t177 != 0 {
									let j = t177.trailing_zeros() as usize;
									t177 &= t177 - 1;
									let t178 = i9c44fd97a340ad79(l, lid0, splat(u32::MAX), ((t174[8 + j] as u64) << 32 | t174[j] as u64) as usize as *const u8, t175[j]);
									let t179: u64 = t178 as u64;
									t176[j] = t179 as u32;
									t176[8 + j] = (t179 >> 32) as u32;
								}
								t172 = regs4(t176);
							} else {
								t172 = i4cd05dd80ba711de(l, lid0, t163, t171, x20);
							}
							let t180 = eq64(t169, t172);
							x18 = bsl_r(t163, t180, x18);
						}
						let t181 = t157 & !t162;
						if any(&t181) {
							let t182 = splat(1u32);
							let t183 = ceq_r(x21, t182);
							let t184 = t181 & t183;
							if any(&t184) {
								let t185 = ix_on(t184, t88);
								let t186 = ld_u64(x0b as *const u8, t185, 120);
								let t187 = ix_on(t184, t88);
								let t188 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t187, 120);
								let t189 = splat(x19);
								let t190 = iea76f0c8991c66be(l, lid0, t184, t186, t188, x2, x5, x17, t189);
								let t191 = ix_on(t184, t88);
								let t192 = ld_u64(x0b as *const u8, t191, 120);
								let t193 = ix_on(t184, t88);
								let t194 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t193, 120);
								let t195 = splat(x19);
								let t196 = iea76f0c8991c66be(l, lid0, t184, t192, t194, x2, x3, x4, t195);
								let t197 = eq64(t190, t196);
								x18 = bsl_r(t184, t197, x18);
							}
						}
					}
					let t198 = t108 & live;
					let t199 = x19;
					x19 = x19.wrapping_add(1u32);
				}
				let t200 = t107 & x18;
				{
					x16 = bsl_r(t200, x17, x16);
				}
			}
			let t201 = t102 & live;
			let t202 = i57f635dfcafdb72d(l, lid0, t201, x15.as_mut_ptr() as *const u8, 0u32);
			x17 = bsl_r(t201, t202, x17);
		}
		res = bsl_r(live, x16, res);
		live = live & !live;
	}
	res
}

/// `probe_may`.
pub(super) unsafe fn i8f440a4f0255d90c(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x10: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x5, mut x7, mut x9] = [Z2; 3];
	let [mut x2, mut x3, mut x8, mut x11, mut x12] = [Z4; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 208);
	x2 = i09ae6b003498f218(l, lid0, live, t2, x1);
	let t3 = addrs_w(x2, live);
	let t4 = x2 + splat64(432u64);
	let t5: [usize; 8] = core::array::from_fn(|j| t3[j].wrapping_add(432u64 as u64 as usize));
	x3 = t4;
	let t6 = addrs_w(x3, live);
	x4 = 0u32;
	let t7 = x3 + splat64(24u64);
	let t8: [usize; 8] = core::array::from_fn(|j| t6[j].wrapping_add(24u64 as u64 as usize));
	x5 = ldj_u32(|j| (t8[j] as *const u8) as *const u8);
	let mut t9 = live;
	loop {
		let t10 = splat(x4);
		let t11 = clt_r(t10, x5);
		t9 = t9 & t11;
		if !any(&t9) { break; }
		let mut t12 = Z2;
		x6 = 64u32.wrapping_add(x4.wrapping_mul(16u32));
		let t13 = x3 + splat64(x6.wrapping_add(4u32) as u64);
		let t14: [usize; 8] = core::array::from_fn(|j| t6[j].wrapping_add((x6.wrapping_add(4u32) as u64) as u64 as usize));
		x7 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
		let t15 = x2 + splat64(400u32.wrapping_add(8u32.wrapping_mul(x4)) as u64);
		let t16: [usize; 8] = core::array::from_fn(|j| t3[j].wrapping_add((400u32.wrapping_add(8u32.wrapping_mul(x4)) as u64) as u64 as usize));
		x8 = ldj_u64(|j| (t16[j] as *const u8) as *const u8);
		let t17 = x3 + splat64(x6 as u64);
		let t18: [usize; 8] = core::array::from_fn(|j| t6[j].wrapping_add((x6 as u64) as u64 as usize));
		let t19 = ldj_u32(|j| (t18[j] as *const u8) as *const u8);
		let t20 = splat(16u32);
		let t21 = t19 & t20;
		let t22 = Z2;
		let t23 = cne_r(t21, t22);
		let t24 = ix_on(t9, t0);
		let t25 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t24, 208);
		let t26 = ceq_r(x7, t25);
		let t27 = t23 & t26;
		let t28 = ne64(x8, splat64(0u64));
		x9 = t27 & t28;
		x10 = 0u32;
		let mut t29 = t9;
		loop {
			let t30 = splat(x10);
			let t31 = clt_r(t30, x7);
			let t32 = t31 & x9;
			t29 = t29 & t32;
			if !any(&t29) { break; }
			let t33 = x3 + splat64(x6.wrapping_add(8u32).wrapping_add(x10) as u64);
			let t34: [usize; 8] = core::array::from_fn(|j| t6[j].wrapping_add((x6.wrapping_add(8u32).wrapping_add(x10) as u64) as u64 as usize));
			let t35 = ldj_u8(|j| (t34[j] as *const u8) as *const u8);
			let t36: R<2>;
			let t37 = bits(&t29);
			if t37.count_ones() <= 2 {
				let mut t38 = [0u32; 8];
				let mut t39 = t37;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), x10);
					t38[j] = t40;
				}
				t36 = regs2(t38);
			} else {
				let t41: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
				let t42: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
				let t43 = cat_w(lo(t41), lo(t42));
				let t44 = splat64(x0b as usize as u64) + t43;
				let t45 = cat_w(lo(t44), hi(t44));
				let t46 = splat(x10);
				t36 = icf0024cbfeca44f8(l, lid0, t29, t45, t46);
			}
			let t47 = ceq_r(t35, t36);
			x9 = bsl_r(t29, t47, x9);
			let t48 = t29 & live;
			let t49 = x10;
			x10 = x10.wrapping_add(1u32);
		}
		let t50 = !x9;
		let t51 = t9 & t50;
		if any(&t51) {
			t12 = t12 | t51;
		}
		let t52: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t9[r], live[r]), t12[r])));
		if any(&t52) {
			let t53: R<4>;
			let t54 = bits(&t52);
			if t54.count_ones() <= 2 {
				let mut t55 = [0u32; 16];
				let mut t56 = t54;
				while t56 != 0 {
					let j = t56.trailing_zeros() as usize;
					t56 &= t56 - 1;
					let t57 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
					let t58: u64 = t57 as u64;
					t55[j] = t58 as u32;
					t55[8 + j] = (t58 >> 32) as u32;
				}
				t53 = regs4(t55);
			} else {
				let t59: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
				let t60: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
				let t61 = cat_w(lo(t59), lo(t60));
				let t62 = splat64(x0b as usize as u64) + t61;
				let t63 = cat_w(lo(t62), hi(t62));
				t53 = i67f0783701390ef3(l, lid0, t52, t63, 0u32);
			}
			x11 = t53;
			let t64 = ix_on(t52, t0);
			let t65 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t64, 208);
			let t66 = splat(1u32);
			let t67 = cgt_r(t65, t66);
			let t68 = t52 & t67;
			if any(&t68) {
				x12 = splat64(2611923443488327891u64);
				x13 = 0u32;
				let mut t69 = t68;
				loop {
					let t70 = ix_on(t69, t0);
					let t71 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t70, 208);
					let t72 = splat(x13);
					let t73 = clt_r(t72, t71);
					t69 = t69 & t73;
					if !any(&t69) { break; }
					let t74: R<4>;
					let t75 = bits(&t69);
					if t75.count_ones() <= 2 {
						let mut t76 = [0u32; 16];
						let mut t77 = t75;
						while t77 != 0 {
							let j = t77.trailing_zeros() as usize;
							t77 &= t77 - 1;
							let t78 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), x13);
							let t79: u64 = t78 as u64;
							t76[j] = t79 as u32;
							t76[8 + j] = (t79 >> 32) as u32;
						}
						t74 = regs4(t76);
					} else {
						let t80: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
						let t81: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
						let t82 = cat_w(lo(t80), lo(t81));
						let t83 = splat64(x0b as usize as u64) + t82;
						let t84 = cat_w(lo(t83), hi(t83));
						t74 = i67f0783701390ef3(l, lid0, t69, t84, x13);
					}
					let t85: R<4>;
					let t86 = bits(&t69);
					if t86.count_ones() <= 2 {
						let t87 = words4(x12);
						let t88 = words4(t74);
						let mut t89 = [0u32; 16];
						let mut t90 = t86;
						while t90 != 0 {
							let j = t90.trailing_zeros() as usize;
							t90 &= t90 - 1;
							let t91 = i643aab572f1ef094(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t87[8 + j] as u64) << 32 | t87[j] as u64, (t88[8 + j] as u64) << 32 | t88[j] as u64);
							let t92: u64 = t91;
							t89[j] = t92 as u32;
							t89[8 + j] = (t92 >> 32) as u32;
						}
						t85 = regs4(t89);
					} else {
						let t93 = splat64(0u64);
						t85 = icc0936314fd6ce59(l, lid0, t69, t93, 0u32, x12, t74);
					}
					x12 = bsl_w(t69, t85, x12);
					let t94 = t69 & live;
					let t95 = x13;
					x13 = x13.wrapping_add(1u32);
				}
				let t96: R<4>;
				let t97 = bits(&t68);
				if t97.count_ones() <= 2 {
					let t98 = words4(x12);
					let mut t99 = [0u32; 16];
					let mut t100 = t97;
					while t100 != 0 {
						let j = t100.trailing_zeros() as usize;
						t100 &= t100 - 1;
						let t101 = i643aab572f1ef094(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t98[8 + j] as u64) << 32 | t98[j] as u64, 24301u64);
						let t102: u64 = t101;
						t99[j] = t102 as u32;
						t99[8 + j] = (t102 >> 32) as u32;
					}
					t96 = regs4(t99);
				} else {
					let t103 = splat64(0u64);
					let t104 = splat64(24301u64);
					t96 = icc0936314fd6ce59(l, lid0, t68, t103, 0u32, x12, t104);
				}
				x11 = bsl_w(t68, t96, x11);
			}
			let t105: R<2> = lo(x8);
			let t106: R<4>;
			let t107 = bits(&t52);
			if t107.count_ones() <= 2 {
				let t108 = words4(x11);
				let mut t109 = [0u32; 16];
				let mut t110 = t107;
				while t110 != 0 {
					let j = t110.trailing_zeros() as usize;
					t110 &= t110 - 1;
					let t111 = i8e2182a05471c889(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t108[8 + j] as u64) << 32 | t108[j] as u64);
					let t112: u64 = t111;
					t109[j] = t112 as u32;
					t109[8 + j] = (t112 >> 32) as u32;
				}
				t106 = regs4(t109);
			} else {
				t106 = i25de595641eb1ce0(l, lid0, t52, 0u64 as u64 as usize as *const u8, 0u32, x11);
			}
			let t113: R<2>;
			let t114 = bits(&t52);
			if t114.count_ones() <= 2 {
				let t115 = words4(x2);
				let t116 = words2(t105);
				let t117 = words4(t106);
				let mut t118 = [0u32; 8];
				let mut t119 = t114;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					let t120 = idd8e6923d9c78178(l, lid0, splat(u32::MAX), ((t115[8 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], (t117[8 + j] as u64) << 32 | t117[j] as u64);
					t118[j] = t120;
				}
				t113 = regs2(t118);
			} else {
				t113 = i3a94647ffd1fbc72(l, lid0, t52, x2, t105, t106);
			}
			let t121 = ceq_r(t113, t22);
			let t122 = t52 & t121;
			{
				let t123 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t122, t123, res);
				live = live & !t122;
			}
		}
		let t124 = t9 & live;
		let t125 = x4;
		x4 = x4.wrapping_add(1u32);
		t9 = t9 & live;
	}
	if any(&live) {
		let t126 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t126, res);
		live = live & !live;
	}
	res
}

/// `house_header_items_n`.
#[inline]
pub(super) unsafe fn i8fbfa98e84f40bab(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `bloom_word_at`.
pub(super) unsafe fn i90030c83b6b4079c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0x = [0u32; 8];
	let mut t0y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t0x.as_mut_ptr().add(4 * r), x3[r]); vst1q_u32(t0y.as_mut_ptr().add(4 * r), x2[r]); }
	for j in 0..8 { t0x[j] = (t0x[j] as u32).checked_div(t0y[j] as u32).unwrap_or(0) as u32; }
	let t1: R<2> = R([vld1q_u32(t0x.as_ptr().add(0)), vld1q_u32(t0x.as_ptr().add(4))]);
	let t2 = i5845be1e213cca04(l, lid0, live, x1, t1);
	let t3 = splat(8u32);
	let t4 = t3 * t2;
	let t5 = splat(400u32);
	let t6 = t5 + t4;
	let t7 = ix_on(live, t6);
	let t8 = ld_u64(x0 as *const u8, t7, 1);
	x4 = lo(t8);
	let t9 = splat64(x0 as usize as u64);
	let t10 = i1c43e472eaa43ec5(l, lid0, live, t9, x4, 8u32);
	let mut t11x = [0u32; 8];
	let mut t11y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t11x.as_mut_ptr().add(4 * r), x3[r]); vst1q_u32(t11y.as_mut_ptr().add(4 * r), x2[r]); }
	for j in 0..8 { t11x[j] = (t11x[j] as u32).checked_rem(t11y[j] as u32).unwrap_or(0) as u32; }
	let t12: R<2> = R([vld1q_u32(t11x.as_ptr().add(0)), vld1q_u32(t11x.as_ptr().add(4))]);
	let t13 = t3 * t12;
	res = t10 + t13;
	return res;
}

/// `ch_measure`.
pub(super) unsafe fn i901d7e478c3401ff(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x7: bool = false;
	let mut x27: u32 = 0;
	let mut x29: u32 = 0;
	let [mut x3, mut x6, mut x8, mut x9, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x28, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36] = [Z2; 26];
	let [mut x4, mut x5, mut x10, mut x11, mut x14] = [Z4; 5];
	let mut live = k;
	if !any(&live) { return; }
	x3 = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(24u32).wrapping_add(2560u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(24u32))));
	let t0 = Z2;
	let t1 = words2(x3);
	stj_u32(live, t0, |j| (x1 as *mut u8).add(t1[j] as usize * 1));
	let t2 = splat(4u32);
	let t3 = x3 + t2;
	let t4 = words2(t3);
	stj_u32(live, t0, |j| (x1 as *mut u8).add(t4[j] as usize * 1));
	let t5 = splat(8u32);
	let t6 = x3 + t5;
	let t7 = words2(t6);
	stj_u32(live, t0, |j| (x1 as *mut u8).add(t7[j] as usize * 1));
	let t8 = splat(12u32);
	let t9 = x3 + t8;
	let t10 = words2(t9);
	stj_u32(live, t0, |j| (x1 as *mut u8).add(t10[j] as usize * 1));
	let t11 = iota(x2);
	let t12 = iec62c99b447070c7(l, lid0, live, x0, t11);
	let t13 = splat(4294967295u32);
	let t14 = ceq_r(t12, t13);
	let t15 = live & t14;
	{
		live = live & !t15;
	}
	if any(&live) {
		let t16 = splat64(a0 as usize as u64);
		let t17 = splat(a1);
		x4 = ib22974c45b223b2c(l, lid0, live, t16, t17, t11, t0);
		let t18 = splat(1u32);
		x5 = ib22974c45b223b2c(l, lid0, live, t16, t17, t11, t18);
		x6 = ib360deddde8ce5f7(l, lid0, live, x0, x1, x4, x5);
		x7 = 1i32 != 0;
		x8 = t0;
		x9 = t0;
		let t19 = splat64(0i64 as u64);
		x10 = t19;
		x11 = t19;
		x12 = i7dbdae0436ccd8e1(l, lid0, live, x0, x4, x5, 1i32 != 0, t19, t19);
		let mut t20 = live;
		loop {
			let t21 = cne_r(x12, t13);
			t20 = t20 & t21;
			if !any(&t20) { break; }
			let mut t22 = Z2;
			x10 = i13051206617fb895(l, lid0, t20, x0, x12);
			x11 = i01879d3765351561(l, lid0, t20, x0, x12);
			x7 = 0i32 != 0;
			x13 = icfb3d2082cf714c9(l, lid0, t20, x0, x4, x5, x10, x11);
			let t23 = splat(a2);
			x14 = ib22974c45b223b2c(l, lid0, t20, t16, t23, x12, t2);
			let t24 = x8;
			x8 = x8 - t20;
			let t25 = splat(16u32);
			let t26 = cgt_r(x13, t25);
			let t27 = ceq_r(x9, t0);
			let t28 = t26 & t27;
			let t29 = t20 & t28;
			{
				let t30 = splat(2u32);
				x9 = bsl_r(t29, t30, x9);
			}
			let t31: R<4>;
			let t32 = bits(&t20);
			if t32.count_ones() <= 2 {
				let mut t33 = [0u32; 16];
				let mut t34 = t32;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 27u32);
					let t36: u64 = t35 as u64;
					t33[j] = t36 as u32;
					t33[8 + j] = (t36 >> 32) as u32;
				}
				t31 = regs4(t33);
			} else {
				let t37 = i2d811dd0d40d6ed8(l, lid0, t20, x1, 27u32);
				t31 = splat64(t37 as u64);
			}
			let t38 = eq64(x14, t31);
			let t39 = t20 & t38;
			if any(&t39) {
				let t40 = splat(5u32);
				let t41 = ib22974c45b223b2c(l, lid0, t39, t16, t23, x12, t40);
				let t42 = ceq_r(x13, t0);
				let mut t43 = Z2;
				let t44 = t39 & t42;
				let t45 = t39 & !t42;
				{
					t43 = bsl_r(t44, t0, t43);
				}
				{
					let t46 = x13 - t18;
					t43 = bsl_r(t45, t46, t43);
				}
				let t47: R<2>;
				let t48 = bits(&t39);
				if t48.count_ones() <= 2 {
					let t49 = words4(t41);
					let t50 = words2(t43);
					let mut t51 = [0u32; 8];
					let mut t52 = t48;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = i207aba98f9cea33c(l, lid0, splat(u32::MAX), x1, ((t49[8 + j] as u64) << 32 | t49[j] as u64) as i64, t50[j]);
						t51[j] = t53;
					}
					t47 = regs2(t51);
				} else {
					let t54 = splat64(x1 as usize as u64);
					t47 = i0248f7468e0d64f3(l, lid0, t39, t54, t41, t43);
				}
				let t55 = ceq_r(t47, t13);
				let t56 = ceq_r(x9, t0);
				let t57 = t55 & t56;
				let t58 = t39 & t57;
				{
					let t59 = splat(10u32);
					x9 = bsl_r(t58, t59, x9);
				}
				t22 = t22 | t39;
			}
			let t60: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t20[r], live[r]), t22[r])));
			if any(&t60) {
				let t61: R<4>;
				let t62 = bits(&t60);
				if t62.count_ones() <= 2 {
					let mut t63 = [0u32; 16];
					let mut t64 = t62;
					while t64 != 0 {
						let j = t64.trailing_zeros() as usize;
						t64 &= t64 - 1;
						let t65 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 26u32);
						let t66: u64 = t65 as u64;
						t63[j] = t66 as u32;
						t63[8 + j] = (t66 >> 32) as u32;
					}
					t61 = regs4(t63);
				} else {
					let t67 = i2d811dd0d40d6ed8(l, lid0, t60, x1, 26u32);
					t61 = splat64(t67 as u64);
				}
				let t68 = eq64(x14, t61);
				let t69 = t60 & !t68;
				let mut t70: R<2> = t68;
				if any(&t69) {
					let t71: R<4>;
					let t72 = bits(&t69);
					if t72.count_ones() <= 2 {
						let mut t73 = [0u32; 16];
						let mut t74 = t72;
						while t74 != 0 {
							let j = t74.trailing_zeros() as usize;
							t74 &= t74 - 1;
							let t75 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 28u32);
							let t76: u64 = t75 as u64;
							t73[j] = t76 as u32;
							t73[8 + j] = (t76 >> 32) as u32;
						}
						t71 = regs4(t73);
					} else {
						let t77 = i2d811dd0d40d6ed8(l, lid0, t69, x1, 28u32);
						t71 = splat64(t77 as u64);
					}
					let t78 = eq64(x14, t71);
					t70 = bsl_r(t69, t78, t70);
				}
				let t79 = t60 & t70;
				if any(&t79) {
					t22 = t22 | t79;
				}
				let t80: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t60[r], live[r]), t22[r])));
				if any(&t80) {
					let t81 = splat(5u32);
					let t82 = ib22974c45b223b2c(l, lid0, t80, t16, t23, x12, t81);
					let t83: R<2>;
					let t84 = bits(&t80);
					if t84.count_ones() <= 2 {
						let t85 = words4(t82);
						let t86 = words2(x13);
						let mut t87 = [0u32; 8];
						let mut t88 = t84;
						while t88 != 0 {
							let j = t88.trailing_zeros() as usize;
							t88 &= t88 - 1;
							let t89 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), x1, ((t85[8 + j] as u64) << 32 | t85[j] as u64) as i64, t86[j]);
							t87[j] = t89;
						}
						t83 = regs2(t87);
					} else {
						let t90 = splat64(x1 as usize as u64);
						t83 = iec951196566f6949(l, lid0, t80, t90, t82, x13);
					}
					x15 = t83;
					let t91 = cne_r(x15, t13);
					let t92 = !x6;
					let t93 = t91 & t92;
					let t94 = splat(6u32);
					let t95 = cne_r(x15, t94);
					let t96 = t93 & t95;
					let t97 = ceq_r(x9, t0);
					let t98 = t96 & t97;
					let t99 = t80 & t98;
					{
						let t100 = splat(3u32);
						x9 = bsl_r(t99, t100, x9);
					}
				}
			}
			let t101 = t20 & live;
			let t102 = i7dbdae0436ccd8e1(l, lid0, t101, x0, x4, x5, x7, x10, x11);
			x12 = bsl_r(t101, t102, x12);
		}
		let t103 = splat64(((-1i32) as i64) as u64);
		let t104 = splat64(((-1i32) as i64) as u64);
		x16 = icfb3d2082cf714c9(l, lid0, live, x0, x4, x5, t103, t104);
		let t105 = splat(16u32);
		let t106 = x3 + t105;
		let t107 = ix_on(live, t106);
		x17 = ld_u32(x1 as *const u8, t107, 1);
		let t108 = splat(20u32);
		let t109 = x3 + t108;
		let t110 = ix_on(live, t109);
		let t111 = ld_u32(x1 as *const u8, t110, 1);
		let t112 = splat(168u32);
		let t113 = t112 * t111;
		let t114 = splat((x1.wrapping_add(584usize) as *const u32).read_unaligned());
		x18 = t114 + t113;
		let t115 = splat(64u32);
		let t116 = cgt_r(x8, t115);
		let t117 = live & t116;
		{
			x9 = bsl_r(t117, t18, x9);
		}
		let t118 = live & !t116;
		{
			let t119 = cgt_r(x16, t105);
			let t120 = ceq_r(x9, t0);
			let t121 = t119 & t120;
			let t122 = t118 & t121;
			{
				let t123 = splat(2u32);
				x9 = bsl_r(t122, t123, x9);
			}
			let t124 = t118 & !t121;
			{
				let t125 = cgt_r(x17, t0);
				let t126 = t125 & x6;
				let t127 = ceq_r(x9, t0);
				let t128 = t126 & t127;
				let t129 = t124 & t128;
				{
					x9 = bsl_r(t129, t8, x9);
				}
			}
		}
		let t130 = ceq_r(x9, t0);
		let t131 = cgt_r(x17, t0);
		let t132 = t130 & t131;
		let t133 = live & t132;
		if any(&t133) {
			let t134 = ic5540c893457f7f8(l, lid0, t133, x0, x1, x18, x17, x4, x5);
			x9 = bsl_r(t133, t134, x9);
		}
		let t135 = cne_r(x9, t0);
		let t136 = live & t135;
		if any(&t136) {
			let t137 = x3 + t8;
			let t138 = words2(t137);
			stj_u32(t136, x9, |j| (x1 as *mut u8).add(t138[j] as usize * 1));
			live = live & !t136;
		}
		if any(&live) {
			x22 = i9bc1f5c6163307f6(l, lid0, live, x0, x1, x4, x5, 0u32, t0, x18, x17, &mut x19, &mut x20, &mut x21);
			let t139 = live & x6;
			if any(&t139) {
				let t140: R<2>;
				let t141 = bits(&t139);
				if t141.count_ones() <= 2 {
					let t142 = words2(x22);
					let t143 = words2(x19);
					let t144 = words2(x16);
					let mut t145 = [0u32; 8];
					let mut t146 = t141;
					while t146 != 0 {
						let j = t146.trailing_zeros() as usize;
						t146 &= t146 - 1;
						let t147 = i8f0df5d41c39d9b6(l, lid0, splat(u32::MAX), t142[j], t143[j], t144[j]);
						t145[j] = t147;
					}
					t140 = regs2(t145);
				} else {
					t140 = i9c0780329f40aa36(l, lid0, t139, x22, x19, x16);
				}
				let t148 = words2(x3);
				stj_u32(t139, t140, |j| (x1 as *mut u8).add(t148[j] as usize * 1));
				let t149 = x3 + t2;
				let t150 = words2(t149);
				stj_u32(t139, t18, |j| (x1 as *mut u8).add(t150[j] as usize * 1));
				let t151: R<2> = R(core::array::from_fn(|r| vshlq_u32(x20[r], vdupq_n_s32((16u32 & 31) as i32))));
				let t152 = x22 | t151;
				let t153 = x3 + t5;
				let t154 = words2(t153);
				stj_u32(t139, t152, |j| (x1 as *mut u8).add(t154[j] as usize * 1));
				live = live & !t139;
			}
			if any(&live) {
				let t155 = x22 + t18;
				x23 = i9c0780329f40aa36(l, lid0, live, t155, x19, x16);
				let t156 = splat(2u32);
				x24 = t156 + x21;
				x25 = x22 + t18;
				x26 = x20;
				x27 = 0u32;
				let mut t157 = live;
				loop {
					let t158 = splat(x27);
					let t159 = clt_r(t158, x17);
					t157 = t157 & t159;
					if !any(&t157) { break; }
					let mut t160 = Z2;
					let t161 = splat(168u32.wrapping_mul(x27));
					x28 = x18 + t161;
					x29 = 1u32;
					loop {
						if !(x29 <= 2u32) { break; }
						let mut t162 = Z2;
						let t163: R<2>;
						if ((x29) == (1u32)) {
							let t164: R<2>;
							let t165 = bits(&t157);
							if t165.count_ones() <= 2 {
								let t166 = words2(x28);
								let mut t167 = [0u32; 8];
								let mut t168 = t165;
								while t168 != 0 {
									let j = t168.trailing_zeros() as usize;
									t168 &= t168 - 1;
									let t169 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t166[j], 32u32);
									t167[j] = t169;
								}
								t164 = regs2(t167);
							} else {
								let t170 = splat64(x1 as usize as u64);
								t164 = i1d6107b802806e0e(l, lid0, t157, t170, x28, 32u32);
							}
							t163 = t164;
						} else {
							let t171: R<2>;
							let t172 = bits(&t157);
							if t172.count_ones() <= 2 {
								let t173 = words2(x28);
								let mut t174 = [0u32; 8];
								let mut t175 = t172;
								while t175 != 0 {
									let j = t175.trailing_zeros() as usize;
									t175 &= t175 - 1;
									let t176 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t173[j], 36u32);
									t174[j] = t176;
								}
								t171 = regs2(t174);
							} else {
								let t177 = splat64(x1 as usize as u64);
								t171 = i1d6107b802806e0e(l, lid0, t157, t177, x28, 36u32);
							}
							t163 = t171;
						}
						x30 = t163;
						let t178: R<2>;
						if ((x29) == (1u32)) {
							let t179: R<2>;
							let t180 = bits(&t157);
							if t180.count_ones() <= 2 {
								let t181 = words2(x28);
								let mut t182 = [0u32; 8];
								let mut t183 = t180;
								while t183 != 0 {
									let j = t183.trailing_zeros() as usize;
									t183 &= t183 - 1;
									let t184 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t181[j], 16u32);
									t182[j] = t184;
								}
								t179 = regs2(t182);
							} else {
								let t185 = splat64(x1 as usize as u64);
								t179 = i1d6107b802806e0e(l, lid0, t157, t185, x28, 16u32);
							}
							let t186: R<2>;
							let t187 = bits(&t157);
							if t187.count_ones() <= 2 {
								let t188 = words2(t179);
								let mut t189 = [0u32; 8];
								let mut t190 = t187;
								while t190 != 0 {
									let j = t190.trailing_zeros() as usize;
									t190 &= t190 - 1;
									let t191 = iad66f4e48ed3ecd0(l, lid0, splat(u32::MAX), t188[j]);
									t189[j] = t191;
								}
								t186 = regs2(t189);
							} else {
								t186 = i61ffaba85f7e2bd3(l, lid0, t157, t179);
							}
							t178 = t186;
						} else {
							let t192: R<2>;
							let t193 = bits(&t157);
							if t193.count_ones() <= 2 {
								let t194 = words2(x28);
								let mut t195 = [0u32; 8];
								let mut t196 = t193;
								while t196 != 0 {
									let j = t196.trailing_zeros() as usize;
									t196 &= t196 - 1;
									let t197 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t194[j], 12u32);
									t195[j] = t197;
								}
								t192 = regs2(t195);
							} else {
								let t198 = splat64(x1 as usize as u64);
								t192 = i1d6107b802806e0e(l, lid0, t157, t198, x28, 12u32);
							}
							t178 = t192 + t18;
						}
						x31 = t178;
						let t199 = ceq_r(x30, t0);
						let t200 = t157 & t199;
						if any(&t200) {
							t162 = t162 | t200;
						}
						let t201: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t157[r], live[r]), t162[r])));
						if any(&t201) {
							x35 = i9bc1f5c6163307f6(l, lid0, t201, x0, x1, x4, x5, x29, x28, x18, x17, &mut x32, &mut x33, &mut x34);
							let t202: R<2>;
							let t203 = bits(&t201);
							if t203.count_ones() <= 2 {
								let t204 = words2(x35);
								let t205 = words2(x32);
								let t206 = words2(x31);
								let mut t207 = [0u32; 8];
								let mut t208 = t203;
								while t208 != 0 {
									let j = t208.trailing_zeros() as usize;
									t208 &= t208 - 1;
									let t209 = i8f0df5d41c39d9b6(l, lid0, splat(u32::MAX), t204[j], t205[j], t206[j]);
									t207[j] = t209;
								}
								t202 = regs2(t207);
							} else {
								t202 = i9c0780329f40aa36(l, lid0, t201, x35, x32, x31);
							}
							x36 = t202;
							let t210 = cgt_r(x36, x23);
							let t211 = t201 & t210;
							{
								x23 = bsl_r(t211, x36, x23);
							}
							let t212 = cgt_r(x35, x25);
							let t213 = t201 & t212;
							{
								x25 = bsl_r(t213, x35, x25);
							}
							let t214 = cgt_r(x33, x26);
							let t215 = t201 & t214;
							{
								x26 = bsl_r(t215, x33, x26);
							}
							let t216 = x24 + x30;
							x24 = bsl_r(t201, t216, x24);
						}
						let t217 = x29;
						x29 = x29.wrapping_add(1u32);
					}
					let t218 = t157 & live;
					let t219 = x27;
					x27 = x27.wrapping_add(1u32);
				}
				let t220 = words2(x3);
				stj_u32(live, x23, |j| (x1 as *mut u8).add(t220[j] as usize * 1));
				let t221 = x3 + t2;
				let t222 = words2(t221);
				stj_u32(live, x24, |j| (x1 as *mut u8).add(t222[j] as usize * 1));
				let t223: R<2> = R(core::array::from_fn(|r| vshlq_u32(x26[r], vdupq_n_s32((16u32 & 31) as i32))));
				let t224 = x25 | t223;
				let t225 = x3 + t5;
				let t226 = words2(t225);
				stj_u32(live, t224, |j| (x1 as *mut u8).add(t226[j] as usize * 1));
			}
		}
	}
}

/// `wv_xfits`.
pub(super) unsafe fn i903a3c66284ba1ea(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let mut x6 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x0i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 120);
		let t4: R<2>;
		let t5 = bits(&t0);
		if t5.count_ones() <= 2 {
			let t6 = words4(t3);
			let t7 = words2(x1);
			let mut t8 = [0u32; 8];
			let mut t9 = t5;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, t7[j]);
				t8[j] = t10;
			}
			t4 = regs2(t8);
		} else {
			t4 = icbe997ebadc373c4(l, lid0, t0, t3, x1);
		}
		let t11 = splat(x5);
		let t12 = clt_r(t11, t4);
		t0 = t0 & t12;
		if !any(&t0) { break; }
		let t13: R<2>;
		let t14 = bits(&t0);
		if t14.count_ones() <= 2 {
			let t15 = words2(x1);
			let mut t16 = [0u32; 8];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i810d499c41928af9(l, lid0, splat(u32::MAX), t15[j], x5);
				t16[j] = t18;
			}
			t13 = regs2(t16);
		} else {
			let t19 = splat(x5);
			t13 = ia1359a0fdae0f49b(l, lid0, t0, x1, t19);
		}
		x6 = t13;
		let t20 = ix_on(t0, t1);
		let t21 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 120);
		let t22: R<2> = lo(x6);
		let t23 = t21 + cat_w(t22, Z2);
		let t24 = lda_u32(t23, t0);
		let t25 = splat(3u32);
		let t26 = ceq_r(t24, t25);
		let t27 = t0 & t26;
		if any(&t27) {
			let t28 = ix_on(t27, t1);
			let t29 = ld_u64(x0b as *const u8, t28, 120);
			let t30 = ix_on(t27, t1);
			let t31 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t30, 120);
			let t32 = splat(x5);
			let t33 = i475c2383d8ba51d9(l, lid0, t27, t29, t31, x2, x3, x4, t32);
			let t34 = ix_on(t27, t1);
			let t35 = ld_u64(x0b as *const u8, t34, 120);
			let t36 = ix_on(t27, t1);
			let t37 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t36, 120);
			let t38 = ix_on(t27, t1);
			let t39 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t38, 120);
			let t40 = splat(4u32);
			let t41 = x6 + t40;
			let t42: R<2> = lo(t41);
			let t43 = t39 + cat_w(t42, Z2);
			let t44 = lda_u32(t43, t27);
			let t45: R<2> = R(core::array::from_fn(|r| vshlq_u32(t44[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
			let t46 = splat(255u32);
			let t47 = t45 & t46;
			let t48 = i475c2383d8ba51d9(l, lid0, t27, t35, t37, x2, x3, x4, t47);
			let t49 = ne64(t33, t48);
			let t50 = t27 & t49;
			{
				let t51 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t50, t51, res);
				live = live & !t50;
			}
		}
		let t52 = t0 & !t26;
		if any(&t52) {
			let t53: R<2>;
			let t54 = bits(&t52);
			if t54.count_ones() <= 2 {
				let t55 = words2(x1);
				let mut t56 = [0u32; 8];
				let mut t57 = t54;
				while t57 != 0 {
					let j = t57.trailing_zeros() as usize;
					t57 &= t57 - 1;
					let t58 = i7c395f9954614df1(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t55[j], x5);
					t56[j] = vgetq_lane_u32::<0>(t58[0]);
				}
				t53 = regs2(t56);
			} else {
				t53 = i815c852c082d6460(l, lid0, t52, x0b, x0i, x1, x5);
			}
			let t59 = t52 & t53;
			let mut t60: R<2> = t53;
			if any(&t59) {
				let t61 = ix_on(t59, t1);
				let t62 = ld_u64(x0b as *const u8, t61, 120);
				let t63 = ix_on(t59, t1);
				let t64 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t63, 120);
				let t65 = splat(x5);
				let t66 = i475c2383d8ba51d9(l, lid0, t59, t62, t64, x2, x3, x4, t65);
				let t67 = ie03f187181d9109e(l, lid0, t59, x0b, x0i, x1, x5);
				let t68 = ne64(t66, t67);
				t60 = bsl_r(t59, t68, t60);
			}
			let t69 = t52 & t60;
			{
				let t70 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t69, t70, res);
				live = live & !t69;
			}
		}
		let t71 = t0 & live;
		let t72 = x5;
		x5 = x5.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t73 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t73, res);
		live = live & !live;
	}
	res
}

/// `order_passes_again_inner`.
pub(super) unsafe fn i90568f5ea64dd352(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			x7 = 0u32;
			't4: loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				't5: {
					x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if !((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
						let t7: R<2>;
						let t8 = bits(&live);
						let mut t9 = [0u32; 8];
						let mut t10 = t8;
						while t10 != 0 {
							let j = t10.trailing_zeros() as usize;
							t10 &= t10 - 1;
							let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
							t9[j] = if t11 { u32::MAX } else { 0 };
						}
						t7 = regs2(t9);
						t6 = t7;
					}
					let t12 = t6 & live;
					if any(&t12) {
						let t13 = bits(&live);
						let mut t14 = t13;
						while t14 != 0 {
							let j = t14.trailing_zeros() as usize;
							t14 &= t14 - 1;
							if86a1b14a932516f(l, lid0, x8, x3, 0u32);
						}
						break 't5;
					}
					let t15: R<2>;
					let t16 = bits(&live);
					let mut t17 = [0u32; 8];
					let mut t18 = t16;
					while t18 != 0 {
						let j = t18.trailing_zeros() as usize;
						t18 &= t18 - 1;
						let t19: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t20: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t21: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t22: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23 = i4756511ec015e010(l, lid0, arg0, t19, t20, x3, t21, t22);
						t17[j] = if t23 { u32::MAX } else { 0 };
					}
					t15 = regs2(t17);
					x10 = t15;
					let mut t24 = Z2;
					let t25 = live & x10;
					let t26 = live & !x10;
					{
						let t27 = splat(1u32);
						t24 = bsl_r(t25, t27, t24);
					}
					{
						t24 = bsl_r(t26, t1, t24);
					}
					let t28 = bits(&live);
					if t28 != 0 {
					    let j = 31 - t28.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t24)[j]);
					}
					let t29 = x10 & live;
					if any(&t29) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t30 = Z2;
					let t31 = live & x10;
					let t32 = live & !x10;
					if any(&t31) {
						let t33: R<2>;
						let t34 = bits(&t31);
						if t34.count_ones() <= 2 {
							let mut t35 = [0u32; 8];
							let mut t36 = t34;
							while t36 != 0 {
								let j = t36.trailing_zeros() as usize;
								t36 &= t36 - 1;
								let t37: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t38: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t39: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t40: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41 = ie3a42947ca1a5272(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = regs2(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = ie3a42947ca1a5272(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
							t33 = splat(t46);
						}
						t30 = bsl_r(t31, t33, t30);
					}
					{
						t30 = bsl_r(t32, t1, t30);
					}
					let t47 = bits(&live);
					let t48 = words2(t30);
					let mut t49 = t47;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						if86a1b14a932516f(l, lid0, x8, x3, t48[j]);
					}
				}
				let t50 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t51 = bits(&live);
			let mut t52 = t51;
			while t52 != 0 {
				let j = t52.trailing_zeros() as usize;
				t52 &= t52 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `merge_open_items_inner`.
pub(super) unsafe fn i906e547c494d9d9a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					ie526d3dee86cc62b(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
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
							let t24 = i4c4ae921d2e5a9dc(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i4c4ae921d2e5a9dc(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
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

/// `parts_seal`.
pub(super) unsafe fn i907c2facb54ef97c(l: &Launch, lid0: u32, x0: *const u8, mut x1: R<2>, x2: u32, x3: u32, arg8: *const u8) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x5, mut x8, mut x9, mut x10, mut x11, mut x12, mut x15, mut x19, mut x20_0, mut x20_4] = [Z2; 10];
	let [mut x13, mut x14, mut x18] = [Z4; 3];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0 = ie582e0d07ffefe09(l, lid0, splat(u32::MAX), x1, x2, arg8);
	x1 = splat(t0);
	let t1 = splat(1u32);
	x5 = t1;
	let mut t2 = live;
	loop {
		let t3 = bits(&t2);
		if t3.count_ones() <= 2 {
			let mut t4 = t3;
			while t4 != 0 {
				let j = t4.trailing_zeros() as usize;
				t4 &= t4 - 1;
				let t5 = words2(x1);
				let mut x1_j: u32 = t5[j];
				let t6 = words2(x5);
				let mut x5_j: u32 = t6[j];
				loop {
					if !(x5_j < x1_j) { break; }
					x5_j = x5_j.wrapping_shl(1u32 as u32);
				}
				let mut t7 = words2(x5);
				t7[j] = x5_j as u32;
				x5 = regs2(t7);
			}
			break;
		}
		let t8 = clt_r(x5, x1);
		t2 = t2 & t8;
		if !any(&t2) { break; }
		let t9: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vdupq_n_s32((1u32 & 31) as i32))));
		x5 = bsl_r(t2, t9, x5);
	}
	x6 = 2u32;
	let mut t10 = live;
	loop {
		let t11 = splat(x6);
		let t12 = cle_r(t11, x5);
		t10 = t10 & t12;
		if !any(&t10) { break; }
		let mut t13 = Z2;
		x7 = x6.wrapping_shr(1u32 as u32);
		't14: loop {
			if !(x7 > 0u32) { break; }
			let t15 = iota(x2);
			x8 = bsl_r(t10, t15, x8);
			let mut t16 = t10;
			loop {
				let t17: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vdupq_n_s32(-1))));
				let t18 = clt_r(x8, t17);
				t16 = t16 & t18;
				if !any(&t16) { break; }
				let mut t19 = Z2;
				let t20 = splat(x7);
				let mut t21x = [0u32; 8];
				let mut t21y = [0u32; 8];
				for r in 0..2 { vst1q_u32(t21x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t21y.as_mut_ptr().add(4 * r), t20[r]); }
				for j in 0..8 { t21x[j] = (t21x[j] as u32).checked_div(t21y[j] as u32).unwrap_or(0) as u32; }
				x9 = R([vld1q_u32(t21x.as_ptr().add(0)), vld1q_u32(t21x.as_ptr().add(4))]);
				let t22 = splat(x7);
				let mut t23x = [0u32; 8];
				let mut t23y = [0u32; 8];
				for r in 0..2 { vst1q_u32(t23x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t23y.as_mut_ptr().add(4 * r), t22[r]); }
				for j in 0..8 { t23x[j] = (t23x[j] as u32).checked_rem(t23y[j] as u32).unwrap_or(0) as u32; }
				x10 = R([vld1q_u32(t23x.as_ptr().add(0)), vld1q_u32(t23x.as_ptr().add(4))]);
				let t24: R<2>;
				if ((x7) == ((x6).wrapping_shr((1u32) as u32))) {
					let t25 = splat(x6);
					let t26 = x9 * t25;
					t24 = t26 + x10;
				} else {
					let t27 = splat(2u32);
					let t28 = x9 * t27;
					let t29 = splat(x7);
					let t30 = t28 * t29;
					t24 = t30 + x10;
				}
				x11 = t24;
				let t31: R<2>;
				if ((x7) == ((x6).wrapping_shr((1u32) as u32))) {
					let t32 = splat(x6);
					let t33 = x9 * t32;
					let t34 = splat(x6);
					let t35 = t33 + t34;
					let t36 = t35 - t1;
					t31 = t36 - x10;
				} else {
					let t37 = splat(x7);
					t31 = x11 + t37;
				}
				x12 = t31;
				let t38 = cge_r(x12, x1);
				let t39 = t16 & t38;
				if any(&t39) {
					t19 = t19 | t39;
				}
				let t40: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t16[r], live[r]), t19[r])));
				if any(&t40) {
					let t41 = splat(8u32);
					let t42 = t41 * x11;
					let t43 = splat(336u32);
					let t44 = t43 + t42;
					let t45 = ix_on(t40, t44);
					x13 = ld_u64(x0 as *const u8, t45, 1);
					let t46 = t41 * x12;
					let t47 = t43 + t46;
					let t48 = ix_on(t40, t47);
					x14 = ld_u64(x0 as *const u8, t48, 1);
					let t49 = lt64s(x14, x13);
					let t50 = t40 & t49;
					{
						let t51 = t41 * x11;
						let t52 = t43 + t51;
						let t53 = words2(t52);
						stj_u64(t50, x14, |j| (x0 as *mut u8).add(t53[j] as usize * 1));
						let t54 = t41 * x12;
						let t55 = t43 + t54;
						let t56 = words2(t55);
						stj_u64(t50, x13, |j| (x0 as *mut u8).add(t56[j] as usize * 1));
					}
				}
				let t57 = t16 & live;
				let t58 = splat(x3);
				let t59 = x8 + t58;
				x8 = bsl_r(t57, t59, x8);
			}
			i33c4e8cd5e2c45f5(l, lid0, t10);
			x7 = x7.wrapping_shr(1u32 as u32);
		}
		let t60 = t10 & live;
		x6 = x6.wrapping_shl(1u32 as u32);
	}
	let t61 = Z2;
	x15 = t61;
	x16 = 0u32;
	let mut t62 = live;
	loop {
		let t63 = splat(x16);
		let t64 = clt_r(t63, x1);
		t62 = t62 & t64;
		if !any(&t62) { break; }
		x17 = x2.wrapping_add(x16);
		let t65 = iota(x17);
		let t66 = clt_r(t65, x1);
		let mut t67 = Z4;
		let t68 = t62 & t66;
		let t69 = t62 & !t66;
		if any(&t68) {
			let t70: R<4>;
			if (8u32) == 8u32 && ((x17.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t68) {
				let t71 = (x0 as *const u8).add((x17.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
				let t72 = vld2q_u32((t71 as *const u32).add(0));
				let t73 = vld2q_u32((t71 as *const u32).add(8));
				t70 = R([t72.0, t73.0, t72.1, t73.1]);
			} else {
				let mut t74 = Z4;
				if ((x17.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t68) {
					let t75 = (x0 as *const u8).add((x17.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
					let t76 = (8u32 as usize) * 1;
					t74 = ldj_u64(|j| t75.add(j * t76) as *const u8);
				} else {
					let t77: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x17.wrapping_mul(8u32).wrapping_add(336u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
					let t78 = ix_on(t68, t77);
					t74 = ld_u64(x0 as *const u8, t78, 1);
				}
				t70 = t74;
			}
			t67 = bsl_w(t68, t70, t67);
		}
		{
			let t79 = splat64(0i64 as u64);
			t67 = bsl_w(t69, t79, t67);
		}
		x18 = t67;
		let t80 = clt_r(t65, x1);
		let t81: R<4>;
		if (8u32) == 8u32 && ((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t62) {
			let t82 = (x0 as *const u8).add((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
			let t83 = vld2q_u32((t82 as *const u32).add(0));
			let t84 = vld2q_u32((t82 as *const u32).add(8));
			t81 = R([t83.0, t84.0, t83.1, t84.1]);
		} else {
			let mut t85 = Z4;
			if ((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t62) {
				let t86 = (x0 as *const u8).add((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
				let t87 = (8u32 as usize) * 1;
				t85 = ldj_u64(|j| t86.add(j * t87) as *const u8);
			} else {
				let t88: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
				let t89 = ix_on(t62, t88);
				t85 = ld_u64(x0 as *const u8, t89, 1);
			}
			t81 = t85;
		}
		let t90 = ne64(t81, x18);
		let t91 = ceq_r(t65, t61);
		let t92 = t91 | t90;
		x19 = t80 & t92;
		let mut t93 = Z2;
		let t94 = t62 & x19;
		let t95 = t62 & !x19;
		{
			t93 = bsl_r(t94, t1, t93);
		}
		{
			t93 = bsl_r(t95, t61, t93);
		}
		let t96 = i0f499d605d2cc203(l, lid0, t62, t93, x2, x3, arg8);
		let t97 = iota(0u32);
		let t98 = ix_on(t62, t97);
		x20_0 = ld_u32((t96.as_ptr() as *const u8) as *const u8, t98, 8);
		let t99 = ix_on(t62, t97);
		x20_4 = ld_u32((t96.as_ptr() as *const u8).wrapping_add(4) as *const u8, t99, 8);
		i33c4e8cd5e2c45f5(l, lid0, t62);
		let t100 = t62 & x19;
		{
			let t101 = x15 + x20_0;
			let t102 = splat(8u32);
			let t103 = t102 * t101;
			let t104 = splat(336u32);
			let t105 = t104 + t103;
			let t106 = words2(t105);
			stj_u64(t100, x18, |j| (x0 as *mut u8).add(t106[j] as usize * 1));
		}
		let t107 = x15 + x20_4;
		x15 = bsl_r(t62, t107, x15);
		i33c4e8cd5e2c45f5(l, lid0, t62);
		let t108 = t62 & live;
		x16 = x16.wrapping_add(x3);
	}
	if (((x2) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 7))) {
	} else {
		let t109 = iota(x2);
		let t110 = ceq_r(t109, t61);
		let t111 = live & t110;
		{
			let t112 = splat(8u32);
			let t113 = t112 * x15;
			let t114 = splat(16u32);
			let t115 = t114 + t113;
			let t116 = words2(t115);
			let t117 = bits(&t111);
			if t117 != 0 { let j = 31 - t117.leading_zeros() as usize; (x0.wrapping_add(320usize) as *mut u64).write_unaligned((t116[j] as usize).wrapping_mul(1) as u64); }
			let t118 = words2(x15);
			let t119 = bits(&t111);
			if t119 != 0 { let j = 31 - t119.leading_zeros() as usize; (x0.wrapping_add(328usize) as *mut u64).write_unaligned((t118[j] as usize).wrapping_mul(1) as u64); }
		}
	}
	res = x15;
	return res;
}

/// `wv_key_hash`.
pub(super) unsafe fn i9092d42e56992cec(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: &mut [R<4>; 16], x2: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x3 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(2654435769u32);
	x3 = t0 ^ x0;
	x4 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x4);
		let t3 = clt_r(t2, x2);
		t1 = t1 & t3;
		if !any(&t1) { break; }
		let t4 = (x4 as u64).wrapping_mul(8u64) as usize / 8;
		x5 = (*x1)[t4];
		let t5: R<2> = lo(x5);
		let t6 = x3 ^ t5;
		let t7 = splat(2246822519u32);
		let t8 = t6 * t7;
		x3 = bsl_r(t1, t8, x3);
		let t9 = shr64(x5, 32u64 as u32);
		let t10: R<2> = lo(t9);
		let t11 = x3 ^ t10;
		let t12 = splat(3266489917u32);
		let t13 = t11 * t12;
		x3 = bsl_r(t1, t13, x3);
		let t14 = t1 & live;
		let t15 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t16: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
	res = x3 ^ t16;
	return res;
}

/// `consolidate_encsum_items_n`.
pub(super) unsafe fn i90b50608b272300f(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_96: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
	let t5 = i7f6576c8cc8f6078(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_96 = (t5.as_ptr().wrapping_add(96) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = x9_100.wrapping_mul(x9_96).wrapping_mul(6u32);
	}
	res = t7;
	return res;
}

/// `layer_kills_n`.
pub(super) unsafe fn i90ec3571dd8c45c9(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if a0 {
		t0 = 0u32;
	} else {
		let t1 = i75e0822080ef6781(l, lid0, live, a1);
		let t2 = i155e2e3d3c310fd2(l, lid0, live, a1);
		t0 = t1.wrapping_sub(t2);
	}
	res = t0;
	return res;
}

/// `consolidate_seal_inner`.
pub(super) unsafe fn i90f1291b5782bbe2(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		let t11 = idd32b09375fe1f49(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i8011cc25480912c7(l, lid0, live, t12, (t11.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let mut t14: bool = 1i32 != 0;
		if t14 {
			t14 = ((t11.as_ptr().wrapping_add(8usize) as *const *const u8).read_unaligned().wrapping_add(340usize) as *const u32).read_unaligned() != 0u32;
		}
		if t14 {
			i6e6ec539398cf4ef(l, lid0, live, t13.as_ptr(), 5u32);
		}
		let t15 = i736016fbe3cc6873(l, lid0, live, t13.as_ptr());
		if !(t15) {
			i54bfba3838f86ed2(l, lid0, live, t11.as_ptr(), x13);
		}
		let t16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		ie694459689eb8cf9(l, lid0, live, t11.as_ptr(), t13.as_ptr(), x13, t16);
		let t17 = i736016fbe3cc6873(l, lid0, live, t13.as_ptr());
		if !(t17) {
			(arg5.wrapping_add(93u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x13.wrapping_add(320usize) as *const u64).read_unaligned() as u32);
		}
		let t18 = i736016fbe3cc6873(l, lid0, live, t13.as_ptr());
		if t18 {
			(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | ((t13.as_ptr() as *const *const u8).read_unaligned().wrapping_add(8usize) as *const u32).read_unaligned());
		}
	}
}

/// `chains_finish_inner`.
pub(super) unsafe fn i91232710b73d71fb(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: bool = false;
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x46: bool = false;
	let mut x47: u32 = 0;
	let mut x48: u32 = 0;
	let mut x49: u32 = 0;
	let mut x50: u32 = 0;
	let mut x51: u32 = 0;
	let mut x52: u32 = 0;
	let mut x53: u32 = 0;
	let mut x54: u32 = 0;
	let mut x55: u32 = 0;
	let mut x56: u32 = 0;
	let mut x57: u32 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let mut x60: u32 = 0;
	let mut x61: u32 = 0;
	let mut x62: u32 = 0;
	let mut x63: u32 = 0;
	let mut x64: u32 = 0;
	let mut x65: u32 = 0;
	let mut x66: u32 = 0;
	let mut x67: u32 = 0;
	let mut x70: bool = false;
	let mut x71: u32 = 0;
	let mut x72: u32 = 0;
	let mut x73: u32 = 0;
	let mut x74: u32 = 0;
	let mut x75: u32 = 0;
	let mut x76: u32 = 0;
	let mut x77: u32 = 0;
	let mut x78: u32 = 0;
	let mut x79: u32 = 0;
	let mut x11_8: u32 = 0;
	let [mut x18, mut x22, mut x68, mut x69] = [Z2; 4];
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
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		let t11 = i75f67c85c0cc976a(l, lid0, live, arg0, arg2);
		x11_8 = (t11.as_ptr().wrapping_add(8) as *const u32).read_unaligned();
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i96dd00cb5a01aa24(l, lid0, live, arg0, arg2);
		x14 = (x12.wrapping_add(520usize) as *const u32).read_unaligned();
		x15 = (x12.wrapping_add(536usize) as *const u32).read_unaligned();
		x16 = 0u32;
		x17 = 0u32;
		x18 = Z2;
		x19 = 0u32;
		x20 = 0u32;
		x21 = 0u32;
		x22 = splat(0i32 as u32);
		x23 = 0u32;
		x24 = 0u32;
		x25 = 0u32;
		x26 = 0u32;
		x27 = 0u32;
		x28 = 0u32;
		x29 = 0u32;
		x30 = 0u32;
		loop {
			if !(x30 < x13) { break; }
			x31 = 2560u32.wrapping_add(24u32.wrapping_mul(x30));
			x32 = (x12.wrapping_add((x31 as u64) as usize) as *const u32).read_unaligned();
			x33 = (x12.wrapping_add((x31.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			x34 = 0i32 != 0;
			let mut t12: bool = (x12.wrapping_add((x31.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() == 0u32;
			if t12 {
				t12 = x33 > 0u32;
			}
			if t12 {
				x35 = (x12.wrapping_add((x14.wrapping_add(4u32.wrapping_mul(x32)) as u64) as usize) as *const u32).read_unaligned();
				let mut t13: bool = (x12.wrapping_add((x35.wrapping_add(20u32) as u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t13 {
					t13 = i188f16e2bc4f3c5b(l, lid0, live, x12, x35);
				}
				x34 = t13;
			}
			let t14: u32;
			if x34 {
				t14 = 1u32;
			} else {
				t14 = 0u32;
			}
			(x12.wrapping_add((x31.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t14);
			let t15 = x30;
			x30 = x30.wrapping_add(1u32);
		}
		x36 = 0u32;
		loop {
			if !(x36 < x13) { break; }
			x37 = 2560u32.wrapping_add(24u32.wrapping_mul(x36));
			let mut t16: bool = ((x12.wrapping_add((x37.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() & 1u32) != 0u32;
			if t16 {
				t16 = i691e65d7e52b9842(l, lid0, live, x12, x13, x14, x36);
			}
			if t16 {
				(x12.wrapping_add((x37.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned((x12.wrapping_add((x37.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() | 2u32);
			}
			let t17 = x36;
			x36 = x36.wrapping_add(1u32);
		}
		x38 = 0u32;
		loop {
			if !(x38 < x13) { break; }
			x39 = 2560u32.wrapping_add(24u32.wrapping_mul(x38));
			let t18 = i43c2095acf818910(l, lid0, live, x12, x38);
			let mut t19: bool = t18;
			if t19 {
				t19 = i1122107bf5d953fa(l, lid0, live, x12, x13, x14, x38);
			}
			if t19 {
				(x12.wrapping_add((x39.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned((x12.wrapping_add((x39.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() | 8u32);
			}
			let t20 = i43c2095acf818910(l, lid0, live, x12, x38);
			let mut t21 = splat(if t20 { u32::MAX } else { 0 });
			if (t20) {
				t21 = i65c0762538c1b8d4(l, lid0, live, x12, x13, x14, x38);
			}
			let t22 = t21 & live;
			if any(&t22) {
				(x12.wrapping_add((x39.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned((x12.wrapping_add((x39.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() | 16u32);
			}
			let t23 = x38;
			x38 = x38.wrapping_add(1u32);
		}
		x40 = 0u32;
		loop {
			if !(x40 < x13) { break; }
			x41 = 2560u32.wrapping_add(24u32.wrapping_mul(x40));
			if (((((x12.wrapping_add((((x41).wrapping_add(8u32)) as u64) as usize) as *const u32).read_unaligned()) & (8u32))) != (0u32)) {
				(x12.wrapping_add((x41.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(9u32);
			} else {
				if (((((x12.wrapping_add((((x41).wrapping_add(8u32)) as u64) as usize) as *const u32).read_unaligned()) & (16u32))) != (0u32)) {
					(x12.wrapping_add((x41.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(13u32);
				}
			}
			let t24 = x40;
			x40 = x40.wrapping_add(1u32);
		}
		x42 = 0u32;
		't25: loop {
			if !(x42 < x13) { break; }
			't26: {
				x43 = 2560u32.wrapping_add(24u32.wrapping_mul(x42));
				x44 = (x12.wrapping_add((x43 as u64) as usize) as *const u32).read_unaligned();
				x45 = (x12.wrapping_add((x43.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
				if (((x12.wrapping_add((((x43).wrapping_add(12u32)) as u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
					break 't26;
				}
				x46 = i66ef5801d7cb51ee(l, lid0, live, x12, x13, x14, x42);
				x47 = 0u32;
				't27: loop {
					if !(x47 < x45) { break; }
					't28: {
						x48 = (x12.wrapping_add((x14.wrapping_add(4u32.wrapping_mul(x44.wrapping_add(x47))) as u64) as usize) as *const u32).read_unaligned();
						x49 = i3e4275cbb4a6f69b(l, lid0, live, x12, x48);
						let mut t29: bool = x46;
						if t29 {
							t29 = x49 == 3u32;
						}
						if t29 {
							break 't28;
						}
						if ((x49) == (0u32)) {
							let t30 = x23;
							x23 = x23.wrapping_add(1u32);
						} else {
							if ((x49) == (1u32)) {
								let t31 = x24;
								x24 = x24.wrapping_add(1u32);
							} else {
								if ((x49) == (2u32)) {
									let t32 = x25;
									x25 = x25.wrapping_add(1u32);
								} else {
									if ((x49) == (3u32)) {
										let t33 = x26;
										x26 = x26.wrapping_add(1u32);
									} else {
										if ((x49) == (4u32)) {
											let t34 = x27;
											x27 = x27.wrapping_add(1u32);
										} else {
											let t35 = x28;
											x28 = x28.wrapping_add(1u32);
										}
									}
								}
							}
						}
						let mut t36: bool = x49 == 2u32;
						if t36 {
							t36 = ia9b1b3b3b64cb4d9(l, lid0, live, x12, x13, x14, x48);
						}
						if t36 {
							let t37 = x29;
							x29 = x29.wrapping_add(1u32);
						}
					}
					let t38 = x47;
					x47 = x47.wrapping_add(1u32);
				}
			}
			let t39 = x42;
			x42 = x42.wrapping_add(1u32);
		}
		x50 = x15;
		x51 = x50.wrapping_add(4u32.wrapping_mul(x23));
		x52 = x51.wrapping_add(4u32.wrapping_mul(x24));
		x53 = x52.wrapping_add(4u32.wrapping_mul(x25));
		x54 = x53.wrapping_add(4u32.wrapping_mul(x26));
		x55 = x54.wrapping_add(4u32.wrapping_mul(x27));
		x56 = 0u32;
		x57 = 0u32;
		x58 = x29;
		x59 = 0u32;
		x60 = 0u32;
		x61 = 0u32;
		x62 = 0u32;
		x63 = 0u32;
		't40: loop {
			if !(x63 < x13) { break; }
			't41: {
				x64 = 2560u32.wrapping_add(24u32.wrapping_mul(x63));
				x65 = (x12.wrapping_add((x64 as u64) as usize) as *const u32).read_unaligned();
				x66 = (x12.wrapping_add((x64.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
				x67 = (x12.wrapping_add((x64.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
				if ((x67) != (0u32)) {
					let t42 = x16;
					x16 = x16.wrapping_add(1u32);
					let t43 = idf479d7f8e343e6f(l, lid0, live, arg0, x11_8, x63, 0u32);
					x68 = lo(t43);
					let t44 = idf479d7f8e343e6f(l, lid0, live, arg0, x11_8, x63, 1u32);
					x69 = lo(t44);
					let t45: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x68[r]), vreinterpretq_s32_u32(x22[r]))));
					let t46: R<2> = R(core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if x17 == 0u32 { u32::MAX } else { 0 }), t45[r])));
					let t47 = ceq_r(x68, x22);
					let t48 = clt_r(x69, x18);
					let t49 = t47 & t48;
					let t50 = t46 | t49;
					let t51 = t50 & live;
					if any(&t51) {
						x22 = x68;
						x18 = x69;
						x17 = x67;
					}
					break 't41;
				}
				x70 = i66ef5801d7cb51ee(l, lid0, live, x12, x13, x14, x63);
				x71 = 0u32;
				't52: loop {
					if !(x71 < x66) { break; }
					't53: {
						x72 = (x12.wrapping_add((x14.wrapping_add(4u32.wrapping_mul(x65.wrapping_add(x71))) as u64) as usize) as *const u32).read_unaligned();
						x73 = (x12.wrapping_add((x72.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
						x74 = x72.wrapping_add(48u32);
						x75 = i3e4275cbb4a6f69b(l, lid0, live, x12, x72);
						let mut t54: bool = x70;
						if t54 {
							t54 = x75 == 3u32;
						}
						if t54 {
							break 't53;
						}
						x76 = (x12.wrapping_add((x72.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
						x77 = 4294967295u32;
						x78 = 0u32;
						loop {
							let mut t55: bool = x78 < 8u32;
							if t55 {
								t55 = x77 == 4294967295u32;
							}
							if !t55 { break; }
							let mut t56: bool = x76 != 0u32;
							if t56 {
								t56 = (x12.wrapping_add((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(x78))) as u64) as usize) as *const u32).read_unaligned() == x76;
							}
							if t56 {
								x77 = x78;
							}
							let t57 = x78;
							x78 = x78.wrapping_add(1u32);
						}
						(x12.wrapping_add((x72.wrapping_add(44u32) as u64) as usize) as *mut u32).write_unaligned(x77);
						let mut t58: bool = x77 == 4294967295u32;
						if t58 {
							t58 = x75 == 0u32;
						}
						if t58 {
							let t59 = x20;
							x20 = x20.wrapping_add(1u32);
						}
						if (((x12.wrapping_add((((x72).wrapping_add(28u32)) as u64) as usize) as *const u32).read_unaligned()) > (x19)) {
							x19 = (x12.wrapping_add((x72.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned();
						}
						let t60 = iecadff7adeef9ac8(l, lid0, live, x12, x72);
						x21 = x21.wrapping_add(t60);
						if ((x75) == (0u32)) {
							let t61 = x56;
							x56 = x56.wrapping_add(1u32);
							(x12.wrapping_add((x50.wrapping_add(4u32.wrapping_mul(t61)) as u64) as usize) as *mut u32).write_unaligned(x65.wrapping_add(x71));
						} else {
							if ((x75) == (1u32)) {
								let t62 = x57;
								x57 = x57.wrapping_add(1u32);
								(x12.wrapping_add((x51.wrapping_add(4u32.wrapping_mul(t62)) as u64) as usize) as *mut u32).write_unaligned(x65.wrapping_add(x71));
							} else {
								let mut t63: bool = x75 == 2u32;
								if t63 {
									t63 = ia9b1b3b3b64cb4d9(l, lid0, live, x12, x13, x14, x72);
								}
								if t63 {
									let t64 = x62;
									x62 = x62.wrapping_add(1u32);
									(x12.wrapping_add((x52.wrapping_add(4u32.wrapping_mul(t64)) as u64) as usize) as *mut u32).write_unaligned(x65.wrapping_add(x71));
								} else {
									if ((x75) == (2u32)) {
										let t65 = x58;
										x58 = x58.wrapping_add(1u32);
										(x12.wrapping_add((x52.wrapping_add(4u32.wrapping_mul(t65)) as u64) as usize) as *mut u32).write_unaligned(x65.wrapping_add(x71));
									} else {
										if ((x75) == (3u32)) {
											let t66 = x59;
											x59 = x59.wrapping_add(1u32);
											(x12.wrapping_add((x53.wrapping_add(4u32.wrapping_mul(t66)) as u64) as usize) as *mut u32).write_unaligned(x65.wrapping_add(x71));
										} else {
											if ((x75) == (4u32)) {
												let t67 = x60;
												x60 = x60.wrapping_add(1u32);
												(x12.wrapping_add((x54.wrapping_add(4u32.wrapping_mul(t67)) as u64) as usize) as *mut u32).write_unaligned(x65.wrapping_add(x71));
											} else {
												let t68 = x61;
												x61 = x61.wrapping_add(1u32);
												(x12.wrapping_add((x55.wrapping_add(4u32.wrapping_mul(t68)) as u64) as usize) as *mut u32).write_unaligned(x65.wrapping_add(x71));
											}
										}
									}
								}
							}
						}
						x79 = 0u32;
						loop {
							if !(x79 < x73) { break; }
							x74 = x74.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x12.wrapping_add((x74.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
							let t69 = x79;
							x79 = x79.wrapping_add(1u32);
						}
						let mut t70: bool = x75 < 4u32;
						if t70 {
							t70 = x70;
						}
						let mut t71: bool = t70;
						if !t71 {
							let mut t72: bool = x75 >= 4u32;
							if t72 {
								t72 = i756c09c73ead1561(l, lid0, live, x12, x72);
							}
							t71 = t72;
						}
						if t71 {
							(x12.wrapping_add((x74.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned((x12.wrapping_add((x74.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() | 16777216u32);
						}
					}
					let t73 = x71;
					x71 = x71.wrapping_add(1u32);
				}
			}
			let t74 = x63;
			x63 = x63.wrapping_add(1u32);
		}
		let t75 = i66a62a0305d93440(l, lid0, live, x12, x13);
		(x12.wrapping_add(508usize) as *mut u32).write_unaligned(t75);
		(x12.wrapping_add(492usize) as *mut u32).write_unaligned(x16);
		(x12.wrapping_add(528usize) as *mut u32).write_unaligned(x19);
		(x12.wrapping_add(532usize) as *mut u32).write_unaligned(x23);
		(x12.wrapping_add(536usize) as *mut u32).write_unaligned(x50);
		(x12.wrapping_add(544usize) as *mut u32).write_unaligned(x24);
		(x12.wrapping_add(548usize) as *mut u32).write_unaligned(x51);
		(x12.wrapping_add(552usize) as *mut u32).write_unaligned(x25);
		(x12.wrapping_add(556usize) as *mut u32).write_unaligned(x52);
		(x12.wrapping_add(560usize) as *mut u32).write_unaligned(x26);
		(x12.wrapping_add(564usize) as *mut u32).write_unaligned(x53);
		(x12.wrapping_add(540usize) as *mut u32).write_unaligned(x20);
		(x12.wrapping_add(568usize) as *mut u32).write_unaligned(x29);
		(x12.wrapping_add(572usize) as *mut u32).write_unaligned(x21);
		(x12.wrapping_add(576usize) as *mut u32).write_unaligned(x27.wrapping_add(x28));
		(x12.wrapping_add(580usize) as *mut u32).write_unaligned(x54);
		if ((x17) != (0u32)) {
			(x12.wrapping_add(496usize) as *mut u32).write_unaligned(x17);
			let t76 = bits(&live);
			if t76 != 0 {
			    let j = 31 - t76.leading_zeros() as usize;
			    (x12.wrapping_add(500usize) as *mut u32).write_unaligned(words2(x22)[j]);
			}
			let t77 = bits(&live);
			if t77 != 0 {
			    let j = 31 - t77.leading_zeros() as usize;
			    (x12.wrapping_add(504usize) as *mut u32).write_unaligned(words2(x18)[j]);
			}
		}
		(arg5.wrapping_add(103u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x12.wrapping_add(524usize) as *const u32).read_unaligned().wrapping_sub(320u32));
		if ((x16) != (0u32)) {
			(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | x17);
		}
	}
}

/// `ch_shared`.
pub(super) unsafe fn i91666255e24c37ca(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<4>, x3: R<4>, x4: R<4>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x5 = [[0u8; 208]; 8];
	let mut x6 = Z2;
	let mut x7 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t0 = i56a767b4ec2b84cf(l, lid0, live, a1, a0, 0u32, x1, 1u32, x2);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	x6 = i57f635dfcafdb72d(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4 = cne_r(x6, t3);
		t2 = t2 & t4;
		if !any(&t2) { break; }
		let t5 = splat64(a1 as usize as u64);
		let t6 = splat(a0);
		let t7 = splat(2u32);
		let t8 = ib22974c45b223b2c(l, lid0, t2, t5, t6, x6, t7);
		let t9 = ne64(t8, x3);
		let t10 = t2 & t9;
		let mut t11: R<2> = t9;
		if any(&t10) {
			let t12 = splat(5u32);
			let t13 = ib22974c45b223b2c(l, lid0, t10, t5, t6, x6, t12);
			let t14 = ic09a6fd44be45b2f(l, lid0, t10, x0, x1, t13, &mut x7);
			let t15 = splat(1u32);
			let t16 = ceq_r(t14, t15);
			t11 = bsl_r(t10, t16, t11);
		}
		let t17 = eq64(x7, x4);
		let t18 = t11 & t17;
		let t19 = t2 & t18;
		{
			let t20 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t19, t20, res);
			live = live & !t19;
		}
		let t21 = t2 & live;
		x6 = i57f635dfcafdb72d(l, lid0, t21, x5.as_mut_ptr() as *const u8, 0u32);
		t2 = t2 & live;
	}
	if any(&live) {
		let t22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t22, res);
		live = live & !live;
	}
	res
}

/// `ranged_get`.
pub(super) unsafe fn i91acf286741762a4(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let [mut x5, mut x6] = [Z2; 2];
	let [mut x3, mut x4, mut x7, mut x8] = [Z4; 4];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = i1c43e472eaa43ec5(l, lid0, live, x0, t0, 4u32);
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = splat(24u32);
	let t5 = x2 * t4;
	let t6: R<2> = lo(t5);
	x3 = t3 + cat_w(t6, Z2);
	let t7 = addrs_w(x3, live);
	let t8 = splat(16u32);
	let t9 = i1c43e472eaa43ec5(l, lid0, live, x3, t8, 8u32);
	let t10: R<2> = lo(t9);
	x4 = x3 + cat_w(t10, Z2);
	let t11 = addrs_w(x4, live);
	x5 = R(core::array::from_fn(|r| vshlq_u32(x1[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
	let t12 = splat(4095u32);
	x6 = x1 & t12;
	let t13 = x3 + splat64(8u64);
	let t14: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(8u64 as u64 as usize));
	let t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
	let t16 = splat(1u32);
	let t17 = ceq_r(t15, t16);
	let t18 = t17 & live;
	if any(&t18) {
		let t19 = splat(64u32);
		let t20 = x5 * t19;
		let t21: R<2> = lo(t20);
		let t22 = x4 + cat_w(t21, Z2);
		res = i9429ea1a8ac414d9(l, lid0, live, t22, x6);
		return res;
	}
	let t23 = splat(2u32);
	let t24 = t23 * x5;
	let t25 = splat(64u32);
	let t26 = t24 * t25;
	let t27: R<2> = lo(t26);
	let t28 = x4 + cat_w(t27, Z2);
	x7 = i9429ea1a8ac414d9(l, lid0, live, t28, x6);
	let t29 = t23 * x5;
	let t30 = t29 + t16;
	let t31 = t30 * t25;
	let t32: R<2> = lo(t31);
	let t33 = x4 + cat_w(t32, Z2);
	x8 = i9429ea1a8ac414d9(l, lid0, live, t33, x6);
	let t34 = x3 + splat64(4u64);
	let t35: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(4u64 as u64 as usize));
	let t36 = ldj_u32(|j| (t35[j] as *const u8) as *const u8);
	let t37: R<2> = lo(t36);
	let t38 = shlv64(x7, t37);
	res = t38 | x8;
	return res;
}

/// `ukl_popcount64`.
#[inline]
pub(super) unsafe fn i91cfb0dcbc0b2d23(l: &Launch, lid0: u32, k: R<2>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = ((x0 as u64).count_ones() as u64) as u32;
	return res;
}

/// `wv_cell`.
pub(super) unsafe fn i91d14f89f450aa66(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: i64, x3: u32, x4: u32, x5: u32) -> R<4> {
	let [mut x6, mut x7] = [Z2; 2];
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	if ((x5) == (0u32)) {
		res = splat64(x2 as u64);
		return res;
	}
	if ((x3) == (6u32)) {
		let t0: u32;
		if ((x5) == (1u32)) {
			t0 = 320u32;
		} else {
			t0 = 324u32;
		}
		res = splat64((((x1.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned() as i64) as u64);
		return res;
	}
	let mut t1: bool = x3 <= 1u32;
	if t1 {
		t1 = x5 == 2u32;
	}
	if t1 {
		let t2 = ie30197174507ac87(l, lid0, live, x1, x4);
		let t3 = splat(4u32);
		let t4 = t3 * t2;
		let t5 = splat(608u32);
		let t6 = t5 + t4;
		let t7 = ix_on(live, t6);
		let t8 = ld_u32(x0 as *const u8, t7, 1);
		res = cat_w(lo(t8), Z2);
		return res;
	}
	let mut t9: bool = x3 == 0u32;
	if t9 {
		t9 = x5 == 3u32;
	}
	if t9 {
		let t10 = ia509dae4e5390207(l, lid0, live, (x1.wrapping_add(8usize) as *const *const u8).read_unaligned(), x1.wrapping_add(40usize), x4);
		res = cat_w(lo(t10), Z2);
		return res;
	}
	let mut t11: bool = x3 == 0u32;
	if t11 {
		t11 = x5 == 4u32;
	}
	if t11 {
		let t12 = i311ec5eee0046483(l, lid0, live, (x1.wrapping_add(8usize) as *const *const u8).read_unaligned(), x1.wrapping_add(40usize), x4);
		res = cat_w(lo(t12), Z2);
		return res;
	}
	let mut t13: bool = x3 == 2u32;
	if !t13 {
		t13 = x3 == 3u32;
	}
	let mut t14: bool = t13;
	if t14 {
		t14 = x5 == 1u32;
	}
	if t14 {
		x6 = ia8755e6bcf41cdcd(l, lid0, live, x1, x4);
		let t15 = splat(4294967295u32);
		let t16 = ceq_r(x6, t15);
		let mut t17 = Z4;
		let t18 = live & t16;
		let t19 = live & !t16;
		{
			let t20 = splat64(((-1i32) as i64) as u64);
			t17 = bsl_w(t18, t20, t17);
		}
		{
			let t21 = cat_w(lo(x6), Z2);
			t17 = bsl_w(t19, t21, t17);
		}
		res = t17;
		return res;
	}
	let mut t22: bool = x3 == 2u32;
	if t22 {
		t22 = x5 == 2u32;
	}
	if t22 {
		let t23 = i7da9cde435c5ddae(l, lid0, live, x1, x4);
		let t24 = splat(111u32);
		let t25 = t24 + t23;
		let t26 = splat(4u32);
		let t27 = t26 * t25;
		let t28 = splat(608u32);
		let t29 = t28 + t27;
		let t30 = ix_on(live, t29);
		let t31 = ld_u32(x0 as *const u8, t30, 1);
		res = cat_w(lo(t31), Z2);
		return res;
	}
	let mut t32: bool = x3 == 3u32;
	if t32 {
		t32 = x5 == 3u32;
	}
	if t32 {
		x7 = ia8755e6bcf41cdcd(l, lid0, live, x1, x4);
		let t33 = splat(4294967295u32);
		let t34 = ceq_r(x7, t33);
		let mut t35 = Z4;
		let t36 = live & t34;
		let t37 = live & !t34;
		{
			let t38 = splat64(((-1i32) as i64) as u64);
			t35 = bsl_w(t36, t38, t35);
		}
		if any(&t37) {
			let t39: R<4>;
			let t40 = bits(&t37);
			if t40.count_ones() <= 2 {
				let t41 = words2(x7);
				let mut t42 = [0u32; 16];
				let mut t43 = t40;
				while t43 != 0 {
					let j = t43.trailing_zeros() as usize;
					t43 &= t43 - 1;
					let t44 = ic0e49eca936385c4(l, lid0, splat(u32::MAX), x1, t41[j], x4);
					t42[j] = vgetq_lane_u32::<0>(t44[0]);
					t42[8 + j] = vgetq_lane_u32::<0>(t44[2]);
				}
				t39 = regs4(t42);
			} else {
				let t45 = splat64(x1 as usize as u64);
				let t46 = splat(x4);
				t39 = i06a3e71774780acc(l, lid0, t37, t45, x7, t46);
			}
			t35 = bsl_w(t37, t39, t35);
		}
		res = t35;
		return res;
	}
	let mut t47: bool = x3 == 4u32;
	if t47 {
		t47 = x5 == 2u32;
	}
	if t47 {
		let t48 = i70eaec09a0f80a70(l, lid0, live, x1, x4);
		res = splat64((t48 as i64) as u64);
		return res;
	}
	let mut t49: bool = x3 == 5u32;
	if t49 {
		t49 = x5 == 2u32;
	}
	if t49 {
		x8 = splat64(0i64 as u64);
		let t50 = splat64(x1 as usize as u64);
		let t51 = splat(x4);
		let t52 = i991c053b1fe4dcf9(l, lid0, live, t50, t51, &mut x8);
		let t53 = live & t52;
		{
			res = bsl_w(t53, x8, res);
			live = live & !t53;
		}
		if any(&live) {
			let t54: R<2>;
			let t55 = bits(&live);
			if t55.count_ones() <= 2 {
				let mut t56 = [0u32; 8];
				let mut t57 = t55;
				while t57 != 0 {
					let j = t57.trailing_zeros() as usize;
					t57 &= t57 - 1;
					let t58 = i4cc6d9b977b01ede(l, lid0, splat(u32::MAX), x1, x4);
					t56[j] = t58;
				}
				t54 = regs2(t56);
			} else {
				let t59 = i4cc6d9b977b01ede(l, lid0, live, x1, x4);
				t54 = splat(t59);
			}
			let t60 = cat_w(lo(t54), Z2);
			res = bsl_w(live, t60, res);
			live = live & !live;
		}
	}
	if any(&live) {
		let t61 = splat64((x4 as i64) as u64);
		res = bsl_w(live, t61, res);
		live = live & !live;
	}
	res
}

/// `merge_enckeys_items_inner`.
pub(super) unsafe fn i920de29881e68284(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					ie526d3dee86cc62b(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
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
							let t24 = id0b6469bcced0963(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = id0b6469bcced0963(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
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

/// `xt_full`.
pub(super) unsafe fn i926b6ac31b2c1475(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<4>, x4: R<2>, x5b: *const u8, x5i: u32, x6: R<2>, x7: R<2>, x8: R<2>, x9: R<2>, x10: R<2>, x11: R<2>) -> [[u8; 120]; 8] {
	let mut x12 = [[0u8; 120]; 8];
	let mut live = k;
	let mut res: [[u8; 120]; 8] = [[0u8; 120]; 8];
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1 = words2(t0);
	stj_u64(live, x0, |j| ((x12.as_mut_ptr() as *const u8) as *mut u8).add(t1[j] as usize * 120));
	let t2 = words2(t0);
	stj_u64(live, x1, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t2[j] as usize * 120));
	let t3 = words2(t0);
	stj_u64(live, x2, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t3[j] as usize * 120));
	let t4 = words2(t0);
	stj_u64(live, x3, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t4[j] as usize * 120));
	let t5 = words2(t0);
	stj_u32(live, x4, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t5[j] as usize * 120));
	let t6 = words2(live);
	for j in 0..8 { if t6[j] != 0 { core::ptr::copy((x5b as *const u8).wrapping_add((x5i.wrapping_add(j as u32) as usize).wrapping_mul(120)), ((x12.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120)) as *mut u8, 56); } }
	let t7 = words2(t0);
	stj_u32(live, x6, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t7[j] as usize * 120));
	let t8 = words2(t0);
	stj_u32(live, x7, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *mut u8).add(t8[j] as usize * 120));
	let t9 = words2(t0);
	stj_u32(live, x8, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t9[j] as usize * 120));
	let t10 = words2(t0);
	stj_u32(live, x9, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(108u64 as usize) as *mut u8).add(t10[j] as usize * 120));
	let t11 = words2(t0);
	stj_u32(live, x10, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t11[j] as usize * 120));
	let t12 = words2(t0);
	stj_u32(live, x11, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(116u64 as usize) as *mut u8).add(t12[j] as usize * 120));
	for j in 0..8 { { res[j] = (((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120)) as *const [u8; 120]).read_unaligned(); } }
	return res;
}

/// `semi_change_header_items_inner`.
pub(super) unsafe fn i92c243ddf066f15c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					ie526d3dee86cc62b(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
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
							let t24 = i975f6b0f4212e18c(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i975f6b0f4212e18c(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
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

/// `atom_hash`.
pub(super) unsafe fn i92e04dbaf0be5e16(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<4> {
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let [mut x1, mut x2] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x3 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 32);
	let t3 = Z2;
	x6 = t3;
	let mut t4 = live;
	loop {
		let t5 = i65d3f2a85b7d1d24(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
		x5 = t5;
		let t6 = cne_r(t5, t3);
		let t7 = splat(4294967295u32);
		let t8 = cne_r(x5, t7);
		let t9 = t6 & t8;
		t4 = t4 & t9;
		if !any(&t4) { break; }
		x7 = 0u32;
		let mut t10 = t4;
		loop {
			let t11 = splat(x7);
			let t12 = clt_r(t11, x5);
			t10 = t10 & t12;
			if !any(&t10) { break; }
			let t13: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))));
			let t14 = splat(255u32);
			let t15 = t13 & t14;
			let t16: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t17 = splat(8u32);
			let t18 = t17 * t16;
			let t19: R<2> = lo(t15);
			let t20: R<2> = lo(t18);
			let t21 = shlv64(cat_w(t19, Z2), t20);
			let t22 = x2 | t21;
			x2 = bsl_w(t10, t22, x2);
			let t23: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t24 = splat(7u32);
			let t25 = ceq_r(t23, t24);
			let t26 = t10 & t25;
			{
				let t27: R<4>;
				let t28 = bits(&t26);
				if t28.count_ones() <= 2 {
					let t29 = words4(x1);
					let t30 = words4(x2);
					let mut t31 = [0u32; 16];
					let mut t32 = t28;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = i7d91501c8582fa84(l, lid0, splat(u32::MAX), (t29[8 + j] as u64) << 32 | t29[j] as u64, (t30[8 + j] as u64) << 32 | t30[j] as u64);
						let t34: u64 = t33;
						t31[j] = t34 as u32;
						t31[8 + j] = (t34 >> 32) as u32;
					}
					t27 = regs4(t31);
				} else {
					t27 = i0a4e63736ece0b4f(l, lid0, t26, x1, x2);
				}
				x1 = bsl_w(t26, t27, x1);
				x2 = bsl_w(t26, t0, x2);
			}
			let t35 = t10 & live;
			let t36 = x7;
			x7 = x7.wrapping_add(1u32);
			let t37 = x6;
			x6 = x6 - t35;
		}
	}
	let t38: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
	let t39 = cne_r(t38, t3);
	let t40 = live & t39;
	{
		let t41: R<4>;
		let t42 = bits(&t40);
		if t42.count_ones() <= 2 {
			let t43 = words4(x1);
			let t44 = words4(x2);
			let mut t45 = [0u32; 16];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = i7d91501c8582fa84(l, lid0, splat(u32::MAX), (t43[8 + j] as u64) << 32 | t43[j] as u64, (t44[8 + j] as u64) << 32 | t44[j] as u64);
				let t48: u64 = t47;
				t45[j] = t48 as u32;
				t45[8 + j] = (t48 >> 32) as u32;
			}
			t41 = regs4(t45);
		} else {
			t41 = i0a4e63736ece0b4f(l, lid0, t40, x1, x2);
		}
		x1 = bsl_w(t40, t41, x1);
	}
	let t49 = cat_w(lo(x6), Z2);
	res = i0a4e63736ece0b4f(l, lid0, live, x1, t49);
	return res;
}

