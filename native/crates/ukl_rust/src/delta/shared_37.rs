//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `k0_regex`.
pub(super) unsafe fn ibc8121d916fe8c22(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<4>, x6: R<2>, x7: &mut R<2>) -> R<2> {
	let mut x13 = [[0u8; 24]; 8];
	let [mut x9, mut x10, mut x11, mut x12, mut x14, mut x15, mut x16, mut x17, mut x18] = [Z2; 9];
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(296))));
	let t2: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(296))));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	x8 = cat_w(lo(t4), hi(t4));
	let t5 = addrs_w(x8, live);
	x9 = i52a52a764aff6ca5(l, lid0, live, x8, x4, 30u32);
	let t6 = Z2;
	x10 = t6;
	let t7 = splat(4294967295u32);
	x11 = t7;
	let t8 = cne_r(x9, t7);
	let t9 = live & t8;
	if any(&t9) {
		let t10: R<2>;
		let t11 = bits(&t9);
		if t11.count_ones() <= 2 {
			let t12 = words4(x8);
			let t13 = words2(x9);
			let mut t14 = [0u32; 8];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i8c3dee87bf7742df(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j]);
				t14[j] = vgetq_lane_u32::<0>(t16[0]);
			}
			t10 = regs2(t14);
		} else {
			t10 = iea4eee967b6b08c6(l, lid0, t9, x8, x9);
		}
		x12 = t10;
		let mut t17 = t9;
		loop {
			let t18 = cne_r(x12, t7);
			t17 = t17 & t18;
			if !any(&t17) { break; }
			let t19: R<2>;
			let t20 = bits(&t17);
			if t20.count_ones() <= 2 {
				let t21 = words4(x8);
				let t22 = words2(x12);
				let mut t23 = [0u32; 8];
				let mut t24 = t20;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = ide0b91f5240ed81a(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, t22[j]);
					t23[j] = vgetq_lane_u32::<0>(t25[0]);
				}
				t19 = regs2(t23);
			} else {
				t19 = i2ec516cdbf5d05e8(l, lid0, t17, x8, x12);
			}
			let t26 = t17 & t19;
			{
				let t27 = ceq_r(x10, t6);
				let t28 = t26 & t27;
				{
					x11 = bsl_r(t28, x12, x11);
				}
				let t29 = x10;
				x10 = x10 - t26;
			}
			let t30 = t17 & live;
			let t31: R<2>;
			let t32 = bits(&t30);
			if t32.count_ones() <= 2 {
				let t33 = words4(x8);
				let t34 = words2(x9);
				let t35 = words2(x12);
				let mut t36 = [0u32; 8];
				let mut t37 = t32;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38 = ibde5ee060acccb09(l, lid0, splat(u32::MAX), ((t33[8 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8, t34[j], t35[j]);
					t36[j] = vgetq_lane_u32::<0>(t38[0]);
				}
				t31 = regs2(t36);
			} else {
				t31 = i2ee9ccd76df894b7(l, lid0, t30, x8, x9, x12);
			}
			x12 = t31;
		}
	}
	let t39 = ne64(x5, splat64(0i64 as u64));
	let t40 = live & t39;
	let mut t41: R<2> = t39;
	if any(&t40) {
		let t42 = ix_on(t40, t0);
		let t43 = ld_u64(x0b.wrapping_add(264u64 as usize) as *const u8, t42, 296);
		let t44 = eq64(x5, t43);
		let t45 = t40 & !t44;
		let mut t46: R<2> = t44;
		if any(&t45) {
			let t47 = ix_on(t45, t0);
			let t48 = ld_u64(x0b.wrapping_add(256u64 as usize) as *const u8, t47, 296);
			let t49 = eq64(x5, t48);
			let t50 = splat(3u32);
			let t51 = ceq_r(x10, t50);
			let t52 = t49 & t51;
			t46 = bsl_r(t45, t52, t46);
		}
		t41 = bsl_r(t40, t46, t41);
	}
	let t53 = live & t41;
	if any(&t53) {
		let mut t54 = t53;
		loop {
			(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t54, x4, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
			let t55 = splat(19u32);
			res = bsl_r(t54, t55, res);
			live = live & !t54;
			t54 = t54 & live;
			if any(&t54) {
				let t56 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t54 = t54 & t56;
			}
			if !any(&t54) { break; }
		}
	}
	if any(&live) {
		let t57 = ceq_r(x11, t7);
		let t58 = live & !t57;
		let mut t59: R<2> = t57;
		if any(&t58) {
			let t60: R<2>;
			let t61 = bits(&t58);
			if t61.count_ones() <= 2 {
				let t62 = words4(x8);
				let t63 = words2(x11);
				let mut t64 = [0u32; 8];
				let mut t65 = t61;
				while t65 != 0 {
					let j = t65.trailing_zeros() as usize;
					t65 &= t65 - 1;
					let t66: *const u8 = ((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
					let t67 = i5d8f2ef0a7c5d675(l, lid0, ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t66);
					t64[j] = vgetq_lane_u32::<0>(t67[0]);
				}
				t60 = regs2(t64);
			} else {
				let t68 = iota(0u32);
				let t69: R<2> = R(core::array::from_fn(|r| vmulq_u32(t68[r], vdupq_n_u32(24))));
				let t70: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t68[r], vdupq_n_u32(24))));
				let t71 = cat_w(lo(t69), lo(t70));
				let t72 = splat64((x13.as_mut_ptr() as *const u8) as usize as u64) + t71;
				let t73 = cat_w(lo(t72), hi(t72));
				t60 = i7d77d83421986c31(l, lid0, t58, x8, x11, t73);
			}
			let t74 = !t60;
			t59 = bsl_r(t58, t74, t59);
		}
		let t75 = !x6;
		let t76 = t59 | t75;
		let t77 = eq64(x5, splat64(0i64 as u64));
		let t78 = t76 | t77;
		let t79 = live & !t78;
		let mut t80: R<2> = t78;
		if any(&t79) {
			let t81 = ix_on(t79, t0);
			let t82 = ld_u64(x0b.wrapping_add(248u64 as usize) as *const u8, t81, 296);
			let t83 = ne64(x5, t82);
			let t84 = t79 & t83;
			let mut t85: R<2> = t83;
			if any(&t84) {
				let t86 = ix_on(t84, t0);
				let t87 = ld_u64(x0b.wrapping_add(256u64 as usize) as *const u8, t86, 296);
				let t88 = ne64(x5, t87);
				t85 = bsl_r(t84, t88, t85);
			}
			t80 = bsl_r(t79, t85, t80);
		}
		let t89 = live & t80;
		{
			res = bsl_r(t89, t7, res);
			live = live & !t89;
		}
		if any(&live) {
			let t90 = x8 + splat64(8u64);
			let t91: [usize; 8] = core::array::from_fn(|j| t5[j].wrapping_add(8u64 as u64 as usize));
			let t92 = ldj_u64(|j| (t91[j] as *const u8) as *const u8);
			let t93 = x8 + splat64(40u64);
			let t94: [usize; 8] = core::array::from_fn(|j| t5[j].wrapping_add(40u64 as u64 as usize));
			let t95: R<2>;
			let t96 = bits(&live);
			if t96.count_ones() <= 2 {
				let t97 = words4(t92);
				let t98 = words4(t93);
				let t99 = words2(x2);
				let mut t100 = [0u32; 8];
				let mut t101 = t96;
				while t101 != 0 {
					let j = t101.trailing_zeros() as usize;
					t101 &= t101 - 1;
					let t102 = i9996e38d7b608f9f(l, lid0, splat(u32::MAX), ((t97[8 + j] as u64) << 32 | t97[j] as u64) as usize as *const u8, ((t98[8 + j] as u64) << 32 | t98[j] as u64) as u64 as usize as *const u8, t99[j]);
					t100[j] = vgetq_lane_u32::<0>(t102[0]);
				}
				t95 = regs2(t100);
			} else {
				t95 = if01c0561c98fa0d0(l, lid0, live, t92, t93, x2);
			}
			x14 = t95;
			let t103 = splat(1u32);
			x15 = x2 + t103;
			let mut t104 = live;
			loop {
				let t105 = clt_r(x15, x14);
				t104 = t104 & t105;
				if !any(&t104) { break; }
				let mut t106 = Z2;
				let t107: R<2>;
				let t108 = bits(&t104);
				if t108.count_ones() <= 2 {
					let t109 = words4(x8);
					let t110 = words2(x15);
					let mut t111 = [0u32; 8];
					let mut t112 = t108;
					while t112 != 0 {
						let j = t112.trailing_zeros() as usize;
						t112 &= t112 - 1;
						let t113 = ie30197174507ac87(l, lid0, splat(u32::MAX), ((t109[8 + j] as u64) << 32 | t109[j] as u64) as usize as *const u8, t110[j]);
						t111[j] = vgetq_lane_u32::<0>(t113[0]);
					}
					t107 = regs2(t111);
				} else {
					t107 = icd83627117990083(l, lid0, t104, x8, x15);
				}
				let t114 = splat(42u32);
				let t115 = cne_r(t107, t114);
				let t116 = t104 & t115;
				if any(&t116) {
					t106 = t106 | t116;
				}
				let t117: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t104[r], live[r]), t106[r])));
				if any(&t117) {
					let t118 = i9cbb27088d567736(l, lid0, t117, x8, x15);
					let t119: R<2>;
					let t120 = bits(&t117);
					if t120.count_ones() <= 2 {
						let mut t121 = [0u32; 8];
						let mut t122 = t120;
						while t122 != 0 {
							let j = t122.trailing_zeros() as usize;
							t122 &= t122 - 1;
							let t123: *const u8 = ((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
							let t124: *const u8 = ((t118.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
							let t125 = ic6f89ae06232784d(l, lid0, t123, t124);
							t121[j] = vgetq_lane_u32::<0>(t125[0]);
						}
						t119 = regs2(t121);
					} else {
						t119 = ied7be00b2388a17b(l, lid0, t117, x13.as_mut_ptr() as *const u8, 0u32, t118.as_ptr() as *const u8, 0u32);
					}
					x16 = t119;
					let t126 = ceq_r(x16, t7);
					let t127 = t117 & t126;
					if any(&t127) {
						t106 = t106 | t127;
					}
					let t128: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t117[r], live[r]), t106[r])));
					if any(&t128) {
						x17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x18 = x2 + t103;
						let mut t129 = t128;
						loop {
							let t130 = clt_r(x18, x15);
							let t131 = !x17;
							let t132 = t130 & t131;
							t129 = t129 & t132;
							if !any(&t129) { break; }
							let t133: R<2>;
							let t134 = bits(&t129);
							if t134.count_ones() <= 2 {
								let t135 = words4(x8);
								let t136 = words2(x18);
								let mut t137 = [0u32; 8];
								let mut t138 = t134;
								while t138 != 0 {
									let j = t138.trailing_zeros() as usize;
									t138 &= t138 - 1;
									let t139 = ie30197174507ac87(l, lid0, splat(u32::MAX), ((t135[8 + j] as u64) << 32 | t135[j] as u64) as usize as *const u8, t136[j]);
									t137[j] = vgetq_lane_u32::<0>(t139[0]);
								}
								t133 = regs2(t137);
							} else {
								t133 = icd83627117990083(l, lid0, t129, x8, x18);
							}
							let t140 = ceq_r(t133, t114);
							let t141 = t129 & t140;
							let mut t142: R<2> = t140;
							if any(&t141) {
								let t143: R<4>;
								let t144 = bits(&t141);
								if t144.count_ones() <= 2 {
									let t145 = words2(x18);
									let mut t146 = [0u32; 16];
									let mut t147 = t144;
									while t147 != 0 {
										let j = t147.trailing_zeros() as usize;
										t147 &= t147 - 1;
										let t148 = i64bc8b8e42ae5ebb(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(296)), t145[j]);
										let t149: u64 = t148 as u64;
										t146[j] = t149 as u32;
										t146[8 + j] = (t149 >> 32) as u32;
									}
									t143 = regs4(t146);
								} else {
									let t150: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(296))));
									let t151: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(296))));
									let t152 = cat_w(lo(t150), lo(t151));
									let t153 = splat64(x0b as usize as u64) + t152;
									let t154 = cat_w(lo(t153), hi(t153));
									t143 = i1191676f798a88c6(l, lid0, t141, t154, x18);
								}
								let t155: R<4>;
								let t156 = bits(&t141);
								if t156.count_ones() <= 2 {
									let t157 = words2(x15);
									let mut t158 = [0u32; 16];
									let mut t159 = t156;
									while t159 != 0 {
										let j = t159.trailing_zeros() as usize;
										t159 &= t159 - 1;
										let t160 = i64bc8b8e42ae5ebb(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(296)), t157[j]);
										let t161: u64 = t160 as u64;
										t158[j] = t161 as u32;
										t158[8 + j] = (t161 >> 32) as u32;
									}
									t155 = regs4(t158);
								} else {
									let t162: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(296))));
									let t163: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(296))));
									let t164 = cat_w(lo(t162), lo(t163));
									let t165 = splat64(x0b as usize as u64) + t164;
									let t166 = cat_w(lo(t165), hi(t165));
									t155 = i1191676f798a88c6(l, lid0, t141, t166, x15);
								}
								let t167 = eq64(t143, t155);
								t142 = bsl_r(t141, t167, t142);
							}
							x17 = bsl_r(t129, t142, x17);
							let t168 = t129 & live;
							let t169 = x18;
							x18 = x18 - t168;
						}
						let t170 = !x17;
						let t171 = t128 & t170;
						if any(&t171) {
							let t172 = ix_on(t171, t0);
							let t173 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t172, 296);
							let t174 = sx64(x3);
							let t175 = x10 + x16;
							let t176 = cat_w(lo(x2), Z2);
							let t177 = splat64(((-1i32) as i64) as u64);
							let t178 = cat_w(lo(t175), Z2);
							let t179 = cat_w(lo(x15), Z2);
							i72022d2461ad8206(l, lid0, t171, x1b, x1i, 2u32, t173, t176, t174, t177, t178, t179);
						}
					}
				}
				let t180 = t104 & live;
				let t181 = x15;
				x15 = x15 - t180;
			}
			res = bsl_r(live, t7, res);
			live = live & !live;
		}
	}
	res
}

/// `r64`.
#[inline]
pub(super) unsafe fn ibcacd1d7ecc3da61(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(63u32);
	let t1 = x0 + t0;
	let t2 = splat(!63u32);
	res = t1 & t2;
	return res;
}

/// `rr_sym_text`.
#[inline]
pub(super) unsafe fn ibcebd4335fe795a0(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 37], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i96f826137506f9e5(l, lid0, live, &mut (*x0), x1);
	let t1 = (*x0)[2] + t0;
	res = lda_u32(t1, live);
	return res;
}

/// `po_joins`.
pub(super) unsafe fn ibd539d20589d16cd(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	x3 = id06cf0b47b578b64(l, lid0, live, x0, x1b, x1i, x2);
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = i655228825d41843c(l, lid0, live, t2, 29u32);
	let t4 = ne64(x3, t3);
	let t5 = live & t4;
	let mut t6: R<2> = t4;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x1b as *const u8, t7, 64);
		let t9: R<4>;
		let t10 = bits(&t5);
		if t10.count_ones() <= 2 {
			let t11 = words4(t8);
			let mut t12 = [0u32; 16];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, 28u32);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t9 = regs4(t12);
		} else {
			t9 = i655228825d41843c(l, lid0, t5, t8, 28u32);
		}
		let t16 = ne64(x3, t9);
		t6 = bsl_r(t5, t16, t6);
	}
	let t17 = live & t6;
	let mut t18: R<2> = t6;
	if any(&t17) {
		let t19 = ix_on(t17, t0);
		let t20 = ld_u64(x1b as *const u8, t19, 64);
		let t21: R<4>;
		let t22 = bits(&t17);
		if t22.count_ones() <= 2 {
			let t23 = words4(t20);
			let mut t24 = [0u32; 16];
			let mut t25 = t22;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, 30u32);
				let t27: u64 = t26 as u64;
				t24[j] = t27 as u32;
				t24[8 + j] = (t27 >> 32) as u32;
			}
			t21 = regs4(t24);
		} else {
			t21 = i655228825d41843c(l, lid0, t17, t20, 30u32);
		}
		let t28 = ne64(x3, t21);
		t18 = bsl_r(t17, t28, t18);
	}
	res = t18;
	return res;
}

/// `enc_slope`.
pub(super) unsafe fn ibd7d757c3beef502(l: &Launch, lid0: u32, k: R<2>, x0: i64, x1: i64, x2: u32) -> i64 {
	let mut x4: bool = false;
	let mut x5: u64 = 0;
	let mut x6: u64 = 0;
	let mut x7: u64 = 0;
	let mut x8: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x3_0: u64 = 0;
	let mut x3_8: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	if ((x2) < (2u32)) {
		res = 0i64;
		return res;
	}
	let t0 = ic5cb638050d1e405(l, lid0, live, x1);
	let t1 = ic5cb638050d1e405(l, lid0, live, x0);
	let t2 = i15aca34bda10e412(l, lid0, live, t0.as_ptr(), t1.as_ptr());
	x3_0 = (t2.as_ptr() as *const u64).read_unaligned();
	x3_8 = (t2.as_ptr().wrapping_add(8) as *const i64).read_unaligned();
	x4 = x3_8 < 0i64;
	let t3 = ic5cb638050d1e405(l, lid0, live, 0i64);
	let mut t4 = [0u8; 16];
	(t4.as_mut_ptr().add(0) as *mut u64).write_unaligned(x3_0);
	(t4.as_mut_ptr().add(8) as *mut i64).write_unaligned(x3_8);
	let t5 = i15aca34bda10e412(l, lid0, live, t3.as_ptr(), t4.as_ptr());
	let mut t6 = [0u8; 16];
	(t6.as_mut_ptr().add(0) as *mut u64).write_unaligned(x3_0);
	(t6.as_mut_ptr().add(8) as *mut i64).write_unaligned(x3_8);
	let t7 = i20c3674eb50ee109(l, lid0, live, x4, t5.as_ptr(), t6.as_ptr());
	x3_0 = (t7.as_ptr() as *const u64).read_unaligned();
	x3_8 = (t7.as_ptr().wrapping_add(8) as *const i64).read_unaligned();
	x5 = x2.wrapping_sub(1u32) as u64;
	x6 = x3_0.wrapping_shl(16u64 as u32);
	x7 = x3_0.wrapping_shr(48u64 as u32);
	x8 = x7.checked_rem(x5).unwrap_or(0);
	x9 = x8.wrapping_shl(32u64 as u32) | x6.wrapping_shr(32u64 as u32);
	x10 = x9.checked_div(x5).unwrap_or(0);
	x8 = x9.checked_rem(x5).unwrap_or(0);
	x9 = x8.wrapping_shl(32u64 as u32) | (x6 & 4294967295u64);
	x11 = x10.wrapping_shl(32u64 as u32) | x9.checked_div(x5).unwrap_or(0);
	let t8: i64;
	if x4 {
		t8 = 0u64.wrapping_sub(x11) as i64;
	} else {
		t8 = x11 as i64;
	}
	res = t8;
	return res;
}

/// `fx_of`.
pub(super) unsafe fn ibd9704073a446717(l: &Launch, lid0: u32, k: R<2>, arg1: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32, x6: *const u8) -> [u8; 56] {
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x7_8: *const u8 = core::ptr::null();
	let mut x7_16: *const u8 = core::ptr::null();
	let mut x7_24: *const u8 = core::ptr::null();
	let mut x7_32: u32 = 0;
	let mut x7_36: u32 = 0;
	let mut x7_40: u32 = 0;
	let mut x7_44: u32 = 0;
	let mut x7_48: u32 = 0;
	let mut x7_52: u32 = 0;
	let mut live = k;
	let mut res: [u8; 56] = [0u8; 56];
	if !any(&live) { return res; }
	x7_0 = arg1;
	x7_8 = x1;
	x7_16 = x2;
	x7_24 = x6;
	x7_32 = x3;
	x7_36 = x4;
	x7_40 = (x1.wrapping_add(352usize) as *const u32).read_unaligned();
	x7_44 = (x1.wrapping_add(364usize) as *const u32).read_unaligned();
	x7_48 = (x1.wrapping_add(368usize) as *const u32).read_unaligned();
	x7_52 = x5;
	let mut t0 = [0u8; 56];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x7_0);
	(t0.as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x7_8);
	(t0.as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x7_16);
	(t0.as_mut_ptr().add(24) as *mut *const u8).write_unaligned(x7_24);
	(t0.as_mut_ptr().add(32) as *mut u32).write_unaligned(x7_32);
	(t0.as_mut_ptr().add(36) as *mut u32).write_unaligned(x7_36);
	(t0.as_mut_ptr().add(40) as *mut u32).write_unaligned(x7_40);
	(t0.as_mut_ptr().add(44) as *mut u32).write_unaligned(x7_44);
	(t0.as_mut_ptr().add(48) as *mut u32).write_unaligned(x7_48);
	(t0.as_mut_ptr().add(52) as *mut u32).write_unaligned(x7_52);
	res = (t0.as_ptr() as *const [u8; 56]).read_unaligned();
	return res;
}

/// `ungiven_one`.
pub(super) unsafe fn ibdd215d9a4fac9d9(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: *const u8, x6: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x8 = Z2;
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat(x1);
	let t2 = iota(x2);
	let t3 = i0f379aecdfbc43ea(l, lid0, live, t0, t1, t2);
	let t4 = !t3;
	let t5 = live & t4;
	{
		let t6 = Z2;
		res = bsl_r(t5, t6, res);
		live = live & !t5;
	}
	if any(&live) {
		x7 = 0u32;
		let t7: R<2>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let mut t9 = [0u32; 8];
			let mut t10 = t8;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = ib982d6185cf64269(l, lid0, splat(u32::MAX), x3);
				t9[j] = t11;
			}
			t7 = regs2(t9);
		} else {
			let t12 = ib982d6185cf64269(l, lid0, live, x3);
			t7 = splat(t12);
		}
		x8 = t7;
		let mut t13 = live;
		loop {
			let t14 = splat(x7);
			let t15 = clt_r(t14, x8);
			t13 = t13 & t15;
			if !any(&t13) { break; }
			let t16: R<2>;
			let t17 = bits(&t13);
			if t17.count_ones() <= 2 {
				let mut t18 = [0u32; 8];
				let mut t19 = t17;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), x3, x7);
					t18[j] = t20 as u32;
				}
				t16 = regs2(t18);
			} else {
				let t21 = i529b6981f76f2f69(l, lid0, t13, x3, x7);
				t16 = splat(t21 as u32);
			}
			let t22 = splat(0i32 as u32);
			let t23: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(t16[r]), vreinterpretq_s32_u32(t22[r]))));
			let t24 = t13 & t23;
			let mut t25: R<2> = t23;
			if any(&t24) {
				let t26 = splat(x7);
				let t27 = ia7ebee7026bf952a(l, lid0, t24, arg0, x1, t2, x3, t26, x4);
				t25 = bsl_r(t24, t27, t25);
			}
			let t28 = t13 & t25;
			{
				let t29 = Z2;
				res = bsl_r(t28, t29, res);
				live = live & !t28;
			}
			let t30 = t13 & live;
			let t31 = x7;
			x7 = x7.wrapping_add(1u32);
			t13 = t13 & live;
		}
		if any(&live) {
			if ((x5) != (((0u64) as u64 as usize as *const u8))) {
				x9 = 0u32;
				loop {
					if !(x9 < x4) { break; }
					let t32 = splat64(arg0 as usize as u64);
					let t33 = splat(x1);
					let t34 = splat(x9);
					let t35 = i78e6e122052598cd(l, lid0, live, t32, t33, t2, t34);
					let t36 = bits(&live);
					if t36.count_ones() <= 2 {
						let t37 = words2(x6);
						let t38 = words4(t35);
						let mut t39 = t36;
						while t39 != 0 {
							let j = t39.trailing_zeros() as usize;
							t39 &= t39 - 1;
							ia8276a87e970ddf6(l, lid0, splat(u32::MAX), x5, t37[j], x9, ((t38[8 + j] as u64) << 32 | t38[j] as u64) as i64);
						}
					} else {
						let t40 = splat64(x5 as usize as u64);
						let t41 = splat(x9);
						i7c9459bd73b0d288(l, lid0, live, t40, x6, t41, t35);
					}
					let t42 = x9;
					x9 = x9.wrapping_add(1u32);
				}
				let t43 = splat64(x5 as usize as u64);
				let t44 = splat((-1i32) as u32);
				ifdb3816370b19eb4(l, lid0, live, t43, x6, t44);
			}
			let t45 = splat(1u32);
			res = bsl_r(live, t45, res);
			live = live & !live;
		}
	}
	res
}

/// `clif_rel_get`.
pub(super) unsafe fn ibddd6bdb488dd3d3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<2>, x3: R<2>, x4: u64) -> R<4> {
	let mut x5: u32 = 0;
	let mut x8: u32 = 0;
	let mut x16: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x6, mut x7, mut x10, mut x11, mut x12, mut x15, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x39, mut x40] = [Z2; 27];
	let [mut x9, mut x13, mut x14, mut x25, mut x37, mut x38, mut x42, mut x43] = [Z4; 8];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x5 = 0u32;
	let t0 = Z2;
	x6 = t0;
	x7 = t0;
	x8 = 0u32;
	let t1 = splat64(0u64);
	x9 = t1;
	x10 = t0;
	x11 = t0;
	x12 = t0;
	x13 = t1;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4 as u32;
	let t2 = x0 + splat64(x5.wrapping_add(144u32) as u64);
	x14 = lda_u64(t2, live);
	let t3 = ne64(x14, splat64(0u64));
	x15 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t3[r])));
	let t4 = splat(0i32 as u32);
	let t5 = cne_r(x15, t4);
	let t6 = t5 & live;
	if any(&t6) {
		x16 = x5;
		x10 = splat(x16);
		't7: loop {
			if !(1i32 != 0) { break; }
			't8: {
				let t9 = splat(8u32);
				let t10 = x10 + t9;
				let t11: R<2> = lo(t10);
				let t12 = x0 + cat_w(t11, Z2);
				x17 = lda_u32(t12, live);
				let t13 = splat(144u32);
				let t14 = x10 + t13;
				let t15: R<2> = lo(t14);
				let t16 = x0 + cat_w(t15, Z2);
				x13 = lda_u64(t16, live);
				let t17 = clt_r(x6, x17);
				x18 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t17[r])));
				let t18 = ne64(x13, splat64(0u64));
				x19 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t18[r])));
				let t19 = x18 & x19;
				x20 = R(core::array::from_fn(|r| vandq_u32(t19[r], vdupq_n_u32(255))));
				let t20 = cne_r(x20, t4);
				let t21 = t20 & live;
				if any(&t21) {
					let t22 = splat(4u32);
					let t23 = x10 + t22;
					let t24: R<2> = lo(t23);
					let t25 = x0 + cat_w(t24, Z2);
					x21 = lda_u32(t25, live);
					let t26 = splat(64u32);
					x22 = x21 & t26;
					let t27 = cne_r(x22, t0);
					let mut t28 = Z2;
					let t29 = live & t27;
					let t30 = live & !t27;
					{
						let t31 = splat(x8);
						t28 = bsl_r(t29, t31, t28);
					}
					{
						t28 = bsl_r(t30, x10, t28);
					}
					x23 = t28;
					let t32: R<2> = lo(x13);
					x24 = x23 + t32;
					let t33 = splat(152u32);
					let t34 = x10 + t33;
					let t35: R<2> = lo(t34);
					let t36 = x0 + cat_w(t35, Z2);
					x25 = lda_u64(t36, live);
					let t37 = splat(160u32);
					let t38 = x10 + t37;
					let t39: R<2> = lo(t38);
					let t40 = x0 + cat_w(t39, Z2);
					x26 = lda_u32(t40, live);
					let t41 = ne64(x25, splat64(0u64));
					x27 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t41[r])));
					let t42 = clt_r(x6, x26);
					x28 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t42[r])));
					let t43 = x27 & x28;
					x29 = R(core::array::from_fn(|r| vandq_u32(t43[r], vdupq_n_u32(255))));
					let t44: R<2> = lo(x25);
					x30 = x10 + t44;
					let t45 = cne_r(x29, t4);
					let mut t46 = Z2;
					let t47 = live & t45;
					let t48 = live & !t45;
					{
						t46 = bsl_r(t47, x30, t46);
					}
					{
						t46 = bsl_r(t48, x24, t46);
					}
					x31 = t46;
					x32 = x31;
					x10 = x32;
					break 't8;
				} else {
					x33 = x10;
					x34 = x17;
					x11 = x33;
					x12 = x34;
					break 't7;
				}
			}
		}
		x35 = x6 - x12;
		let t49 = splat(40u32);
		x36 = x11 + t49;
		x37 = id99151583d553e8f(l, lid0, live, x0, x36, x35, x7);
		x38 = x37;
		x9 = x38;
	} else {
		let t50 = x0 + splat64(x5.wrapping_add(8u32) as u64);
		x39 = lda_u32(t50, live);
		x40 = x6 - x39;
		x41 = x5.wrapping_add(40u32);
		let t51 = splat(x41);
		x42 = id99151583d553e8f(l, lid0, live, x0, t51, x40, x7);
		x43 = x42;
		x9 = x43;
	}
	res = x9;
	return res;
}

/// `rr_next`.
pub(super) unsafe fn ibde5ee060acccb09(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i9996e38d7b608f9f(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x2);
	let t0 = i9996e38d7b608f9f(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x1);
	let t1 = clt_r(x3, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		t2 = bsl_r(t3, x3, t2);
	}
	{
		let t5 = splat(4294967295u32);
		t2 = bsl_r(t4, t5, t2);
	}
	res = t2;
	return res;
}

/// `text_unicode`.
pub(super) unsafe fn ibe77d7236265a11a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 32);
	let t3 = clt_r(x2, t2);
	let t4 = live & t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6 = ix_on(t4, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 32);
		let t8: R<2> = lo(x2);
		let t9 = t7 + cat_w(t8, Z2);
		let t10 = lda_u8(t9, t4);
		let t11 = splat(123i32 as u32);
		let t12 = ceq_r(t10, t11);
		t5 = bsl_r(t4, t12, t5);
	}
	let t13 = live & t5;
	if any(&t13) {
		let t14 = splat(1u32);
		let t15 = x2 + t14;
		x3 = bsl_r(t13, t15, x3);
		x4 = bsl_r(t13, x3, x4);
		let mut t16 = t13;
		loop {
			let t17 = bits(&t16);
			if t17.count_ones() <= 2 {
				let mut t18 = t17;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = words2(x4);
					let mut x4_j: u32 = t19[j];
					loop {
						let mut t20: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(32)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t20 {
							t20 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(32)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t20 { break; }
						let t21 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t22 = words2(x4);
					t22[j] = x4_j as u32;
					x4 = regs2(t22);
				}
				break;
			}
			let t23 = ix_on(t16, t0);
			let t24 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t23, 32);
			let t25 = clt_r(x4, t24);
			let t26 = t16 & t25;
			let mut t27: R<2> = t25;
			if any(&t26) {
				let t28 = ix_on(t26, t0);
				let t29 = ld_u64(x0b as *const u8, t28, 32);
				let t30: R<2> = lo(x4);
				let t31 = t29 + cat_w(t30, Z2);
				let t32 = lda_u8(t31, t26);
				let t33 = splat(125i32 as u32);
				let t34 = cne_r(t32, t33);
				t27 = bsl_r(t26, t34, t27);
			}
			t16 = t16 & t27;
			if !any(&t16) { break; }
			let t35 = t16 & live;
			let t36 = x4;
			x4 = x4 - t35;
		}
		let t37 = ix_on(t13, t0);
		let t38 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t37, 32);
		let t39 = clt_r(x4, t38);
		let mut t40 = Z2;
		let t41 = t13 & t39;
		let t42 = t13 & !t39;
		{
			let t43 = x4 + t14;
			t40 = bsl_r(t41, t43, t40);
		}
		{
			t40 = bsl_r(t42, x4, t40);
		}
		x5 = bsl_r(t13, t40, x5);
	}
	let t44 = live & !t5;
	if any(&t44) {
		x3 = bsl_r(t44, x2, x3);
		let t45 = ix_on(t44, t0);
		let t46 = ld_u64(x0b as *const u8, t45, 32);
		let t47 = ix_on(t44, t0);
		let t48 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t47, 32);
		let t49: R<2>;
		let t50 = bits(&t44);
		if t50.count_ones() <= 2 {
			let t51 = words4(t46);
			let t52 = words2(x2);
			let t53 = words2(t48);
			let mut t54 = [0u32; 8];
			let mut t55 = t50;
			while t55 != 0 {
				let j = t55.trailing_zeros() as usize;
				t55 &= t55 - 1;
				let t56 = i4d6d972c4caa7c28(l, lid0, splat(u32::MAX), ((t51[8 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, t52[j], t53[j], 4u32);
				t54[j] = t56;
			}
			t49 = regs2(t54);
		} else {
			t49 = ia06205cb649db67e(l, lid0, t44, t46, x2, t48, 4u32);
		}
		x5 = bsl_r(t44, t49, x5);
		x4 = bsl_r(t44, t49, x4);
		let t57 = splat(4294967295u32);
		let t58 = ceq_r(x4, t57);
		let t59 = t44 & t58;
		{
			res = bsl_r(t59, t57, res);
			live = live & !t59;
		}
	}
	if any(&live) {
		let t60 = ix_on(live, t0);
		let t61 = ld_u64(x0b as *const u8, t60, 32);
		let t62: R<2>;
		let t63 = bits(&live);
		if t63.count_ones() <= 2 {
			let t64 = words4(t61);
			let t65 = words2(x3);
			let t66 = words2(x4);
			let mut t67 = [0u32; 8];
			let mut t68 = t63;
			while t68 != 0 {
				let j = t68.trailing_zeros() as usize;
				t68 &= t68 - 1;
				let t69 = i9a2495a57453add1(l, lid0, splat(u32::MAX), ((t64[8 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t65[j], t66[j]);
				t67[j] = t69;
			}
			t62 = regs2(t67);
		} else {
			t62 = i9d202145cd399286(l, lid0, live, t61, x3, x4);
		}
		x6 = t62;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t70 = splat(4294967295u32);
		let t71 = ceq_r(x6, t70);
		let t72 = live & t71;
		{
			res = bsl_r(t72, t70, res);
			live = live & !t72;
		}
		if any(&live) {
			let t73 = splat(55296u32);
			let t74 = cge_r(x6, t73);
			let t75 = splat(56320u32);
			let t76 = clt_r(x6, t75);
			let t77 = t74 & t76;
			let t78 = live & t77;
			let mut t79: R<2> = t77;
			if any(&t78) {
				let t80 = splat(1u32);
				let t81 = x5 + t80;
				let t82 = ix_on(t78, t0);
				let t83 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t82, 32);
				let t84 = clt_r(t81, t83);
				t79 = bsl_r(t78, t84, t79);
			}
			let t85 = live & t79;
			let mut t86: R<2> = t79;
			if any(&t85) {
				let t87 = ix_on(t85, t0);
				let t88 = ld_u64(x0b as *const u8, t87, 32);
				let t89: R<2> = lo(x5);
				let t90 = t88 + cat_w(t89, Z2);
				let t91 = lda_u8(t90, t85);
				let t92 = splat(92i32 as u32);
				let t93 = ceq_r(t91, t92);
				t86 = bsl_r(t85, t93, t86);
			}
			let t94 = live & t86;
			let mut t95: R<2> = t86;
			if any(&t94) {
				let t96 = ix_on(t94, t0);
				let t97 = ld_u64(x0b as *const u8, t96, 32);
				let t98 = splat(1u32);
				let t99 = x5 + t98;
				let t100: R<2> = lo(t99);
				let t101 = t97 + cat_w(t100, Z2);
				let t102 = lda_u8(t101, t94);
				let t103 = splat(117i32 as u32);
				let t104 = ceq_r(t102, t103);
				t95 = bsl_r(t94, t104, t95);
			}
			let t105 = live & t95;
			if any(&t105) {
				let t106 = ix_on(t105, t0);
				let t107 = ld_u64(x0b as *const u8, t106, 32);
				let t108 = splat(2u32);
				let t109 = x5 + t108;
				let t110 = ix_on(t105, t0);
				let t111 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t110, 32);
				let t112: R<2>;
				let t113 = bits(&t105);
				if t113.count_ones() <= 2 {
					let t114 = words4(t107);
					let t115 = words2(t109);
					let t116 = words2(t111);
					let mut t117 = [0u32; 8];
					let mut t118 = t113;
					while t118 != 0 {
						let j = t118.trailing_zeros() as usize;
						t118 &= t118 - 1;
						let t119 = i4d6d972c4caa7c28(l, lid0, splat(u32::MAX), ((t114[8 + j] as u64) << 32 | t114[j] as u64) as usize as *const u8, t115[j], t116[j], 4u32);
						t117[j] = t119;
					}
					t112 = regs2(t117);
				} else {
					t112 = ia06205cb649db67e(l, lid0, t105, t107, t109, t111, 4u32);
				}
				x7 = t112;
				let t120 = ceq_r(x7, t70);
				let mut t121 = Z2;
				let t122 = t105 & t120;
				let t123 = t105 & !t120;
				{
					t121 = bsl_r(t122, t70, t121);
				}
				if any(&t123) {
					let t124 = ix_on(t123, t0);
					let t125 = ld_u64(x0b as *const u8, t124, 32);
					let t126 = x5 + t108;
					let t127: R<2>;
					let t128 = bits(&t123);
					if t128.count_ones() <= 2 {
						let t129 = words4(t125);
						let t130 = words2(t126);
						let t131 = words2(x7);
						let mut t132 = [0u32; 8];
						let mut t133 = t128;
						while t133 != 0 {
							let j = t133.trailing_zeros() as usize;
							t133 &= t133 - 1;
							let t134 = i9a2495a57453add1(l, lid0, splat(u32::MAX), ((t129[8 + j] as u64) << 32 | t129[j] as u64) as usize as *const u8, t130[j], t131[j]);
							t132[j] = t134;
						}
						t127 = regs2(t132);
					} else {
						t127 = i9d202145cd399286(l, lid0, t123, t125, t126, x7);
					}
					t121 = bsl_r(t123, t127, t121);
				}
				x8 = t121;
				let t135 = cge_r(x8, t75);
				let t136 = splat(57344u32);
				let t137 = clt_r(x8, t136);
				let t138 = t135 & t137;
				let t139 = t105 & t138;
				if any(&t139) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t139, x7, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
					let t140 = x6 - t73;
					let t141: R<2> = R(core::array::from_fn(|r| vshlq_u32(t140[r], vdupq_n_s32((10u32 & 31) as i32))));
					let t142 = splat(65536u32);
					let t143 = t142 + t141;
					let t144 = x8 - t75;
					let t145 = t143 + t144;
					res = bsl_r(t139, t145, res);
					live = live & !t139;
				}
			}
			if any(&live) {
				let t146: R<2>;
				let t147 = bits(&live);
				if t147.count_ones() <= 2 {
					let t148 = words2(x6);
					let mut t149 = [0u32; 8];
					let mut t150 = t147;
					while t150 != 0 {
						let j = t150.trailing_zeros() as usize;
						t150 &= t150 - 1;
						let t151 = i7a843731b7f7d17b(l, lid0, splat(u32::MAX), t148[j]);
						t149[j] = if t151 { u32::MAX } else { 0 };
					}
					t146 = regs2(t149);
				} else {
					t146 = i39de85c81bc55f60(l, lid0, live, x6);
				}
				let mut t152 = Z2;
				let t153 = live & t146;
				let t154 = live & !t146;
				{
					t152 = bsl_r(t153, x6, t152);
				}
				{
					t152 = bsl_r(t154, t70, t152);
				}
				res = bsl_r(live, t152, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `rec_b`.
pub(super) unsafe fn ibea17162546cb275(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t1, 192);
	let t3 = splat(2u32);
	let t4 = t3 * x1;
	let t5 = t4 + x2;
	let t6 = ix_on(live, t0);
	let t7 = ld_u32(x0b.wrapping_add(92u64 as usize) as *const u8, t6, 192);
	let t8 = t5 * t7;
	let t9 = t8 + x3;
	let t10 = splat(64u32);
	let t11 = t9 * t10;
	res = t2 + t11;
	return res;
}

/// `phase_ixplace`.
pub(super) unsafe fn ibf05fa951f3c5007(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<2>, x4: u32) {
	let [mut x5, mut x6, mut x7, mut x8, mut x9] = [Z2; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t1, 312);
	let t3 = iota(x4);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t4x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t4x.as_ptr().add(0)), vld1q_u32(t4x.as_ptr().add(4))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t5, 312);
	let mut t7x = [0u32; 8];
	let mut t7y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t7x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(4 * r), t6[r]); }
	for j in 0..8 { t7x[j] = (t7x[j] as u32).checked_rem(t7y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t7x.as_ptr().add(0)), vld1q_u32(t7x.as_ptr().add(4))]);
	let t8 = ix_on(live, t0);
	let t9 = ld_u32(x2b as *const u8, t8, 312);
	let t10 = cge_r(x5, t9);
	let t11 = live & t10;
	{
		live = live & !t11;
	}
	if any(&live) {
		x7 = i2363d4b5ee35b12f(l, lid0, live, x0, x2b, x2i, x5);
		let t12 = iota(x1i);
		let t13 = ix_on(live, t12);
		let t14 = ld_u64(x1b as *const u8, t13, 104);
		let t15: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
		let t16 = x3 + t15;
		let t17: R<2> = lo(t16);
		let t18 = t14 + cat_w(t17, Z2);
		x8 = lda_u32(t18, live);
		let t19 = ix_on(live, t0);
		let t20 = ld_u32(x2b.wrapping_add(4u64 as usize) as *const u8, t19, 312);
		let t21 = cge_r(x5, t20);
		let t22 = live & t21;
		if any(&t22) {
			let t23 = ix_on(t22, t0);
			let t24 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t23, 312);
			let mut t25x = [0u32; 8];
			let mut t25y = [0u32; 8];
			for r in 0..2 { vst1q_u32(t25x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t25y.as_mut_ptr().add(4 * r), t24[r]); }
			for j in 0..8 { t25x[j] = (t25x[j] as u32).checked_rem(t25y[j] as u32).unwrap_or(0) as u32; }
			x9 = R([vld1q_u32(t25x.as_ptr().add(0)), vld1q_u32(t25x.as_ptr().add(4))]);
			let t26 = ix_on(t22, t0);
			let t27 = ld_u32(x2b.wrapping_add(224u64 as usize) as *const u8, t26, 312);
			let t28 = t27 + x9;
			let t29 = splat(40u32);
			let t30 = x7 + t29;
			let t31: R<2>;
			let t32 = bits(&t22);
			if t32.count_ones() <= 2 {
				let t33 = words2(t30);
				let mut t34 = [0u32; 8];
				let mut t35 = t32;
				while t35 != 0 {
					let j = t35.trailing_zeros() as usize;
					t35 &= t35 - 1;
					let t36 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x0, t33[j], 4u32);
					t34[j] = t36;
				}
				t31 = regs2(t34);
			} else {
				let t37 = splat64(x0 as usize as u64);
				t31 = i1c43e472eaa43ec5(l, lid0, t22, t37, t30, 4u32);
			}
			let t38 = splat(4u32);
			let t39 = t38 * x6;
			let t40 = t31 + t39;
			let t41 = words2(t40);
			stj_u32(t22, t28, |j| (x0 as *mut u8).add(t41[j] as usize * 1));
			let t42 = splat(72u32);
			let t43 = x7 + t42;
			let t44: R<2>;
			let t45 = bits(&t22);
			if t45.count_ones() <= 2 {
				let t46 = words2(t43);
				let mut t47 = [0u32; 8];
				let mut t48 = t45;
				while t48 != 0 {
					let j = t48.trailing_zeros() as usize;
					t48 &= t48 - 1;
					let t49 = i73dce52077d13813(l, lid0, splat(u32::MAX), x0, t46[j]);
					t47[j] = t49;
				}
				t44 = regs2(t47);
			} else {
				let t50 = splat64(x0 as usize as u64);
				t44 = ie9d32d32f2cbad6b(l, lid0, t22, t50, t43);
			}
			let t51 = Z2;
			let t52 = cne_r(t44, t51);
			let t53 = t22 & t52;
			if any(&t53) {
				let t54: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(312))));
				let t55: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(312))));
				let t56 = cat_w(lo(t54), lo(t55));
				let t57 = splat64(x2b.wrapping_add(56u64 as usize) as usize as u64) + t56;
				let t58 = cat_w(lo(t57), hi(t57));
				let t59: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x5[r])));
				let t60: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x5[r])));
				let t61 = cat_w(t59, t60);
				let t62 = t58 + t61;
				let t63: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(312))));
				let t64: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(312))));
				let t65 = cat_w(lo(t63), lo(t64));
				let t66 = splat64(x2b.wrapping_add(16u64 as usize) as usize as u64) + t65;
				let t67 = cat_w(lo(t66), hi(t66));
				let t68: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x5[r])));
				let t69: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x5[r])));
				let t70 = cat_w(t68, t69);
				let t71 = t67 + t70;
				let t72 = lda_u32(t71, t53);
				let t73 = i9db4fcff398bb2df(l, lid0, t53, x2b.wrapping_add(232u64 as usize), x2i, x9, t62, t72);
				let t74: R<2> = R(core::array::from_fn(|r| vandq_u32(t73[r], vdupq_n_u32(255))));
				let t75 = x7 + t42;
				let t76: R<2>;
				let t77 = bits(&t53);
				if t77.count_ones() <= 2 {
					let t78 = words2(t75);
					let mut t79 = [0u32; 8];
					let mut t80 = t77;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x0, t78[j], 1u32);
						t79[j] = t81;
					}
					t76 = regs2(t79);
				} else {
					let t82 = splat64(x0 as usize as u64);
					t76 = i1c43e472eaa43ec5(l, lid0, t53, t82, t75, 1u32);
				}
				let t83: R<2> = lo(t76);
				let t84 = splat64(x0 as usize as u64) + cat_w(t83, Z2);
				let t85 = cat_w(lo(t84), hi(t84));
				let t86: R<2> = lo(x6);
				let t87 = t85 + cat_w(t86, Z2);
				sta_u8(t87, t53, t74);
			}
			let t88 = splat(56u32);
			let t89 = x7 + t88;
			let t90: R<2>;
			let t91 = bits(&t22);
			if t91.count_ones() <= 2 {
				let t92 = words2(t89);
				let mut t93 = [0u32; 8];
				let mut t94 = t91;
				while t94 != 0 {
					let j = t94.trailing_zeros() as usize;
					t94 &= t94 - 1;
					let t95 = i73dce52077d13813(l, lid0, splat(u32::MAX), x0, t92[j]);
					t93[j] = t95;
				}
				t90 = regs2(t93);
			} else {
				let t96 = splat64(x0 as usize as u64);
				t90 = ie9d32d32f2cbad6b(l, lid0, t22, t96, t89);
			}
			let t97 = cne_r(t90, t51);
			let t98: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(63u32))));
			let t99 = ceq_r(t98, t51);
			let t100 = t97 & t99;
			let t101 = t22 & t100;
			if any(&t101) {
				let t102: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(312))));
				let t103: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(312))));
				let t104 = cat_w(lo(t102), lo(t103));
				let t105 = splat64(x2b.wrapping_add(56u64 as usize) as usize as u64) + t104;
				let t106 = cat_w(lo(t105), hi(t105));
				let t107: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x5[r])));
				let t108: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x5[r])));
				let t109 = cat_w(t107, t108);
				let t110 = t106 + t109;
				let t111 = t110 + splat64(0u64.wrapping_mul(4u64));
				let t112 = lda_u32(t111, t101);
				let t113 = if6a353ef6075ef4d(l, lid0, t101, x2b.wrapping_add(232u64 as usize), x2i, x9, t112);
				let t114 = x7 + t88;
				let t115: R<2>;
				let t116 = bits(&t101);
				if t116.count_ones() <= 2 {
					let t117 = words2(t114);
					let mut t118 = [0u32; 8];
					let mut t119 = t116;
					while t119 != 0 {
						let j = t119.trailing_zeros() as usize;
						t119 &= t119 - 1;
						let t120 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x0, t117[j], 8u32);
						t118[j] = t120;
					}
					t115 = regs2(t118);
				} else {
					let t121 = splat64(x0 as usize as u64);
					t115 = i1c43e472eaa43ec5(l, lid0, t101, t121, t114, 8u32);
				}
				let t122: R<2> = R(core::array::from_fn(|r| vshlq_u32(x6[r], vdupq_n_s32(-6))));
				let t123 = splat(8u32);
				let t124 = t123 * t122;
				let t125 = t115 + t124;
				let t126 = words2(t125);
				stj_u64(t101, t113, |j| (x0 as *mut u8).add(t126[j] as usize * 1));
			}
			live = live & !t22;
		}
		if any(&live) {
			let t127 = i102e6ccedea24673(l, lid0, live, x0, x2b, x2i, x5);
			let t128 = live & t127;
			{
				live = live & !t128;
			}
			if any(&live) {
				let t129 = ix_on(live, t0);
				let t130 = ld_u32(x2b.wrapping_add(224u64 as usize) as *const u8, t129, 312);
				let t131 = ix_on(live, t0);
				let t132 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t131, 312);
				let mut t133x = [0u32; 8];
				let mut t133y = [0u32; 8];
				for r in 0..2 { vst1q_u32(t133x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t133y.as_mut_ptr().add(4 * r), t132[r]); }
				for j in 0..8 { t133x[j] = (t133x[j] as u32).checked_rem(t133y[j] as u32).unwrap_or(0) as u32; }
				let t134: R<2> = R([vld1q_u32(t133x.as_ptr().add(0)), vld1q_u32(t133x.as_ptr().add(4))]);
				let t135 = t130 + t134;
				let t136 = splat(40u32);
				let t137 = x7 + t136;
				let t138 = splat64(x0 as usize as u64);
				let t139 = i1c43e472eaa43ec5(l, lid0, live, t138, t137, 4u32);
				let t140 = splat(4u32);
				let t141 = t140 * x6;
				let t142 = t139 + t141;
				let t143 = words2(t142);
				stj_u32(live, t135, |j| (x0 as *mut u8).add(t143[j] as usize * 1));
				let t144 = ix_on(live, t12);
				let t145 = ld_u64(x1b as *const u8, t144, 104);
				let t146 = ix_on(live, t12);
				let t147 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t146, 104);
				let t148 = splat(8u32);
				let t149 = t148 * x8;
				let t150 = t147 + t149;
				let t151: R<2> = lo(t150);
				let t152 = t145 + cat_w(t151, Z2);
				let t153 = lda_u64(t152, live);
				let t154 = shr64(t153, 32u64 as u32);
				let t155: R<2> = lo(t154);
				let t156 = splat(!1u32);
				let t157 = t155 & t156;
				let t158 = splat(48u32);
				let t159 = x7 + t158;
				let t160 = splat64(x0 as usize as u64);
				let t161 = i1c43e472eaa43ec5(l, lid0, live, t160, t159, 4u32);
				let t162 = t140 * x6;
				let t163 = t161 + t162;
				let t164 = words2(t163);
				stj_u32(live, t157, |j| (x0 as *mut u8).add(t164[j] as usize * 1));
			}
		}
	}
}

/// `clif_f16_width`.
#[inline]
pub(super) unsafe fn ibf12e0dfc47d0513(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = iac9fa283c5a82b22(l, lid0, live, x0, x1, 16u32);
	let t1: R<2> = R(core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x2) & 31) as i32)))));
	let t2 = splat(15u32);
	res = t1 & t2;
	return res;
}

/// `layer_get`.
pub(super) unsafe fn ibf8fc4f6b8ebd9bd(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(72u64);
	let t1 = lda_u64(t0, live);
	i44c231b308580042(l, lid0, live, t1, 1u32);
	let t2 = x0 + splat64(64u64);
	let t3 = lda_u8(t2, live);
	let t4 = tst_r(t3, t3);
	let t5 = live & t4;
	if any(&t5) {
		let t6 = addrs_w(x0, t5);
		let t7 = ldj_u64(|j| (t6[j] as *const u8) as *const u8);
		let t8 = x0 + splat64(44u64);
		let t9: [usize; 8] = core::array::from_fn(|j| t6[j].wrapping_add(44u64 as u64 as usize));
		let t10 = ldj_u32(|j| (t9[j] as *const u8) as *const u8);
		let t11 = x1 - t10;
		let t12: R<4>;
		let t13 = bits(&t5);
		if t13.count_ones() <= 2 {
			let t14 = words4(t7);
			let t15 = words2(t11);
			let t16 = words2(x2);
			let mut t17 = [0u32; 16];
			let mut t18 = t13;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], t16[j]);
				let t20: u64 = t19 as u64;
				t17[j] = t20 as u32;
				t17[8 + j] = (t20 >> 32) as u32;
			}
			t12 = regs4(t17);
		} else {
			t12 = i1c5ec8f209decd30(l, lid0, t5, t7, t11, x2);
		}
		res = bsl_w(t5, t12, res);
		live = live & !t5;
	}
	if any(&live) {
		let t21 = x0 + splat64(32u64);
		let t22 = lda_u64(t21, live);
		let t23 = eq64(t22, splat64(0u64));
		let t24 = live & t23;
		if any(&t24) {
			let t25 = lda_u64(x0, t24);
			let t26: R<4>;
			let t27 = bits(&t24);
			if t27.count_ones() <= 2 {
				let t28 = words4(t25);
				let t29 = words2(x1);
				let t30 = words2(x2);
				let mut t31 = [0u32; 16];
				let mut t32 = t27;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], t30[j]);
					t31[j] = vgetq_lane_u32::<0>(t33[0]);
					t31[8 + j] = vgetq_lane_u32::<0>(t33[2]);
				}
				t26 = regs4(t31);
			} else {
				t26 = iafb2cfadabd7f763(l, lid0, t24, t25, x1, x2);
			}
			res = bsl_w(t24, t26, res);
			live = live & !t24;
		}
		if any(&live) {
			let t34 = x0 + splat64(40u64);
			let t35 = lda_u32(t34, live);
			let t36 = splat(2u32);
			let t37 = ceq_r(t35, t36);
			let mut t38 = Z4;
			let t39 = live & t37;
			let t40 = live & !t37;
			if any(&t39) {
				let t41 = x0 + splat64(32u64);
				let t42 = lda_u64(t41, t39);
				let t43 = x0 + splat64(44u64);
				let t44 = lda_u32(t43, t39);
				let t45 = x1 - t44;
				let t46: R<4>;
				let t47 = bits(&t39);
				if t47.count_ones() <= 2 {
					let t48 = words4(t42);
					let t49 = words2(t45);
					let t50 = words2(x2);
					let mut t51 = [0u32; 16];
					let mut t52 = t47;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = ifd4caa56b51b686f(l, lid0, splat(u32::MAX), ((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], t50[j]);
						let t54: u64 = t53 as u64;
						t51[j] = t54 as u32;
						t51[8 + j] = (t54 >> 32) as u32;
					}
					t46 = regs4(t51);
				} else {
					t46 = i80d994ca27dbd6c7(l, lid0, t39, t42, t45, x2);
				}
				t38 = bsl_w(t39, t46, t38);
			}
			if any(&t40) {
				let t55 = x0 + splat64(32u64);
				let t56 = lda_u64(t55, t40);
				let t57 = x0 + splat64(44u64);
				let t58 = lda_u32(t57, t40);
				let t59 = x1 - t58;
				let t60: R<4>;
				let t61 = bits(&t40);
				if t61.count_ones() <= 2 {
					let t62 = words4(t56);
					let t63 = words2(t59);
					let t64 = words2(x2);
					let mut t65 = [0u32; 16];
					let mut t66 = t61;
					while t66 != 0 {
						let j = t66.trailing_zeros() as usize;
						t66 &= t66 - 1;
						let t67 = i725d74c5282a2592(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t64[j]);
						let t68: u64 = t67 as u64;
						t65[j] = t68 as u32;
						t65[8 + j] = (t68 >> 32) as u32;
					}
					t60 = regs4(t65);
				} else {
					t60 = i65892bd76409583f(l, lid0, t40, t56, t59, x2);
				}
				t38 = bsl_w(t40, t60, t38);
			}
			res = bsl_w(live, t38, res);
			live = live & !live;
		}
	}
	res
}

/// `uglycl_op`.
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

/// `wave_head_header_inner`.
pub(super) unsafe fn ic00a98f02e07ff60(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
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
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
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
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x11 = (t11.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(0u32)));
			x12 = 0u32;
			loop {
				if !(x12 < 32u32) { break; }
				let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t13.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x12)) as u64) as usize) as *mut u32).write_unaligned((t12.wrapping_add((x11.wrapping_add(4u32.wrapping_mul(x12)) as u64) as usize) as *const u32).read_unaligned());
				let t14 = x12;
				x12 = x12.wrapping_add(1u32);
			}
			let t15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t16 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t15, (t16.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((1u32) as u32)) & (1u32))) != 0) {
			let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x13 = (t17.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(1u32)));
			x14 = 0u32;
			loop {
				if !(x14 < 32u32) { break; }
				let t18 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t19 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t19.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x14)) as u64) as usize) as *mut u32).write_unaligned((t18.wrapping_add((x13.wrapping_add(4u32.wrapping_mul(x14)) as u64) as usize) as *const u32).read_unaligned());
				let t20 = x14;
				x14 = x14.wrapping_add(1u32);
			}
			let t21 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t22 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t21, (t22.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((2u32) as u32)) & (1u32))) != 0) {
			let t23 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = (t23.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(2u32)));
			x16 = 0u32;
			loop {
				if !(x16 < 32u32) { break; }
				let t24 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t25 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t25.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x16)) as u64) as usize) as *mut u32).write_unaligned((t24.wrapping_add((x15.wrapping_add(4u32.wrapping_mul(x16)) as u64) as usize) as *const u32).read_unaligned());
				let t26 = x16;
				x16 = x16.wrapping_add(1u32);
			}
			let t27 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t28 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t27, (t28.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((3u32) as u32)) & (1u32))) != 0) {
			let t29 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x17 = (t29.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(3u32)));
			x18 = 0u32;
			loop {
				if !(x18 < 32u32) { break; }
				let t30 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t31 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t31.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x18)) as u64) as usize) as *mut u32).write_unaligned((t30.wrapping_add((x17.wrapping_add(4u32.wrapping_mul(x18)) as u64) as usize) as *const u32).read_unaligned());
				let t32 = x18;
				x18 = x18.wrapping_add(1u32);
			}
			let t33 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t34 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t33, (t34.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((4u32) as u32)) & (1u32))) != 0) {
			let t35 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x19 = (t35.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(4u32)));
			x20 = 0u32;
			loop {
				if !(x20 < 32u32) { break; }
				let t36 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t37 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t37.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as usize) as *mut u32).write_unaligned((t36.wrapping_add((x19.wrapping_add(4u32.wrapping_mul(x20)) as u64) as usize) as *const u32).read_unaligned());
				let t38 = x20;
				x20 = x20.wrapping_add(1u32);
			}
			let t39 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t40 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t39, (t40.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((5u32) as u32)) & (1u32))) != 0) {
			let t41 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x21 = (t41.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(5u32)));
			x22 = 0u32;
			loop {
				if !(x22 < 32u32) { break; }
				let t42 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t43 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t43.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x22)) as u64) as usize) as *mut u32).write_unaligned((t42.wrapping_add((x21.wrapping_add(4u32.wrapping_mul(x22)) as u64) as usize) as *const u32).read_unaligned());
				let t44 = x22;
				x22 = x22.wrapping_add(1u32);
			}
			let t45 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t46 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t45, (t46.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((6u32) as u32)) & (1u32))) != 0) {
			let t47 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x23 = (t47.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(6u32)));
			x24 = 0u32;
			loop {
				if !(x24 < 32u32) { break; }
				let t48 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t49 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t49.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x24)) as u64) as usize) as *mut u32).write_unaligned((t48.wrapping_add((x23.wrapping_add(4u32.wrapping_mul(x24)) as u64) as usize) as *const u32).read_unaligned());
				let t50 = x24;
				x24 = x24.wrapping_add(1u32);
			}
			let t51 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t52 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t51, (t52.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((7u32) as u32)) & (1u32))) != 0) {
			let t53 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x25 = (t53.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(7u32)));
			x26 = 0u32;
			loop {
				if !(x26 < 32u32) { break; }
				let t54 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t55 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t55.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x26)) as u64) as usize) as *mut u32).write_unaligned((t54.wrapping_add((x25.wrapping_add(4u32.wrapping_mul(x26)) as u64) as usize) as *const u32).read_unaligned());
				let t56 = x26;
				x26 = x26.wrapping_add(1u32);
			}
			let t57 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t58 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t57, (t58.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `layer_get`.
pub(super) unsafe fn ic01afdb743c16e98(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(72u64);
	let t1 = lda_u64(t0, live);
	ieed7a9f8320a919b(l, lid0, live, t1, 1u32);
	let t2 = x0 + splat64(64u64);
	let t3 = lda_u8(t2, live);
	let t4 = tst_r(t3, t3);
	let t5 = live & t4;
	if any(&t5) {
		let t6 = addrs_w(x0, t5);
		let t7 = ldj_u64(|j| (t6[j] as *const u8) as *const u8);
		let t8 = x0 + splat64(44u64);
		let t9: [usize; 8] = core::array::from_fn(|j| t6[j].wrapping_add(44u64 as u64 as usize));
		let t10 = ldj_u32(|j| (t9[j] as *const u8) as *const u8);
		let t11 = x1 - t10;
		let t12: R<4>;
		let t13 = bits(&t5);
		if t13.count_ones() <= 2 {
			let t14 = words4(t7);
			let t15 = words2(t11);
			let t16 = words2(x2);
			let mut t17 = [0u32; 16];
			let mut t18 = t13;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], t16[j]);
				let t20: u64 = t19 as u64;
				t17[j] = t20 as u32;
				t17[8 + j] = (t20 >> 32) as u32;
			}
			t12 = regs4(t17);
		} else {
			t12 = i1c5ec8f209decd30(l, lid0, t5, t7, t11, x2);
		}
		res = bsl_w(t5, t12, res);
		live = live & !t5;
	}
	if any(&live) {
		let t21 = x0 + splat64(32u64);
		let t22 = lda_u64(t21, live);
		let t23 = eq64(t22, splat64(0u64));
		let t24 = live & t23;
		if any(&t24) {
			let t25 = lda_u64(x0, t24);
			let t26: R<4>;
			let t27 = bits(&t24);
			if t27.count_ones() <= 2 {
				let t28 = words4(t25);
				let t29 = words2(x1);
				let t30 = words2(x2);
				let mut t31 = [0u32; 16];
				let mut t32 = t27;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], t30[j]);
					t31[j] = vgetq_lane_u32::<0>(t33[0]);
					t31[8 + j] = vgetq_lane_u32::<0>(t33[2]);
				}
				t26 = regs4(t31);
			} else {
				t26 = iafb2cfadabd7f763(l, lid0, t24, t25, x1, x2);
			}
			res = bsl_w(t24, t26, res);
			live = live & !t24;
		}
		if any(&live) {
			let t34 = x0 + splat64(40u64);
			let t35 = lda_u32(t34, live);
			let t36 = splat(2u32);
			let t37 = ceq_r(t35, t36);
			let mut t38 = Z4;
			let t39 = live & t37;
			let t40 = live & !t37;
			if any(&t39) {
				let t41 = x0 + splat64(32u64);
				let t42 = lda_u64(t41, t39);
				let t43 = x0 + splat64(44u64);
				let t44 = lda_u32(t43, t39);
				let t45 = x1 - t44;
				let t46: R<4>;
				let t47 = bits(&t39);
				if t47.count_ones() <= 2 {
					let t48 = words4(t42);
					let t49 = words2(t45);
					let t50 = words2(x2);
					let mut t51 = [0u32; 16];
					let mut t52 = t47;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = ifd4caa56b51b686f(l, lid0, splat(u32::MAX), ((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], t50[j]);
						let t54: u64 = t53 as u64;
						t51[j] = t54 as u32;
						t51[8 + j] = (t54 >> 32) as u32;
					}
					t46 = regs4(t51);
				} else {
					t46 = i80d994ca27dbd6c7(l, lid0, t39, t42, t45, x2);
				}
				t38 = bsl_w(t39, t46, t38);
			}
			if any(&t40) {
				let t55 = x0 + splat64(32u64);
				let t56 = lda_u64(t55, t40);
				let t57 = x0 + splat64(44u64);
				let t58 = lda_u32(t57, t40);
				let t59 = x1 - t58;
				let t60: R<4>;
				let t61 = bits(&t40);
				if t61.count_ones() <= 2 {
					let t62 = words4(t56);
					let t63 = words2(t59);
					let t64 = words2(x2);
					let mut t65 = [0u32; 16];
					let mut t66 = t61;
					while t66 != 0 {
						let j = t66.trailing_zeros() as usize;
						t66 &= t66 - 1;
						let t67 = i725d74c5282a2592(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t64[j]);
						let t68: u64 = t67 as u64;
						t65[j] = t68 as u32;
						t65[8 + j] = (t68 >> 32) as u32;
					}
					t60 = regs4(t65);
				} else {
					t60 = i65892bd76409583f(l, lid0, t40, t56, t59, x2);
				}
				t38 = bsl_w(t40, t60, t38);
			}
			res = bsl_w(live, t38, res);
			live = live & !live;
		}
	}
	res
}

/// `wv_held_in`.
pub(super) unsafe fn ic07e8cda5745deae(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<2>) -> R<2> {
	let mut x5 = [[0u8; 200]; 8];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x4, t0);
	let t2 = live & t1;
	{
		res = bsl_r(t2, t0, res);
		live = live & !t2;
	}
	if any(&live) {
		let t3: R<2>;
		let t4 = bits(&live);
		if t4.count_ones() <= 2 {
			let t5 = words2(x2);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i13babbf6d7dbc257(l, lid0, splat(u32::MAX), x1, t5[j]);
				t6[j] = t8;
			}
			t3 = regs2(t6);
		} else {
			t3 = i398b978bd722342d(l, lid0, live, x1, x2);
		}
		let t9 = i886022cadc64afd3(l, lid0, live, arg0, x4, x1, t3, x3);
		let t10 = words2(live);
		for j in 0..8 { if t10[j] != 0 { core::ptr::copy(((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
		let t11 = ia1e5bde1aff41bb7(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
		res = bsl_r(live, t11, res);
		live = live & !live;
	}
	res
}

/// `intern_hash_items_inner`.
pub(super) unsafe fn ic0993c457b854ac2(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ib89fb683a8e2a432(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib89fb683a8e2a432(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `probe_val`.
pub(super) unsafe fn ic0ae91276da04f33(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	if (((x0.wrapping_add(8usize) as *const *const u8).read_unaligned()) == (((0u64) as u64 as usize as *const u8))) {
		let t0: i64;
		if ((x1) == (0u32)) {
			t0 = (x0.wrapping_add(96usize) as *const i64).read_unaligned();
		} else {
			t0 = (x0.wrapping_add(104usize) as *const i64).read_unaligned();
		}
		res = t0;
		return res;
	}
	if (((x0.wrapping_add(132usize) as *const u32).read_unaligned()) != (4294967295u32)) {
		res = ((x0.wrapping_add(8usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(132usize) as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *const i64).read_unaligned();
		return res;
	}
	let t1: u32 = ((x0.wrapping_add(120usize) as *const u64).read_unaligned().wrapping_shr((4u32.wrapping_mul(x1) as u64) as u32) as u32) & 15u32;
	res = i6f40dc79b0e1cf37(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), (x0.wrapping_add(128usize) as *const u32).read_unaligned(), t1);
	return res;
}

/// `wv_index`.
pub(super) unsafe fn ic0e49eca936385c4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<4> {
	let mut x4 = Z2;
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z4;
	x3 = splat64(0i64 as u64);
	x4 = i8c3dee87bf7742df(l, lid0, live, x0, x1);
	let mut t0 = live;
	let mut t1 = Z2;
	loop {
		let t2 = splat(4294967295u32);
		let t3 = cne_r(x4, t2);
		t0 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t0[r], t1[r]), t3[r])));
		if !any(&t0) { break; }
		let t4 = splat(x2);
		let t5 = ceq_r(x4, t4);
		let t6 = t0 & t5;
		if any(&t6) {
			t1 = t1 | t6;
		}
		let t7: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t1[r])));
		if any(&t7) {
			let t8: R<2>;
			let t9 = bits(&t7);
			if t9.count_ones() <= 2 {
				let t10 = words2(x4);
				let mut t11 = [0u32; 8];
				let mut t12 = t9;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					let t13 = ide0b91f5240ed81a(l, lid0, splat(u32::MAX), x0, t10[j]);
					t11[j] = vgetq_lane_u32::<0>(t13[0]);
				}
				t8 = regs2(t11);
			} else {
				let t14 = splat64(x0 as usize as u64);
				t8 = i2ec516cdbf5d05e8(l, lid0, t7, t14, x4);
			}
			let t15 = t7 & t8;
			{
				let t16 = x3 + splat64(1i64 as u64);
				let t17 = x3;
				x3 = bsl_w(t15, t16, x3);
			}
		}
		let t18: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t1[r])));
		let t19: R<2>;
		let t20 = bits(&t18);
		if t20.count_ones() <= 2 {
			let t21 = words2(x4);
			let mut t22 = [0u32; 8];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = ibde5ee060acccb09(l, lid0, splat(u32::MAX), x0, x1, t21[j]);
				t22[j] = vgetq_lane_u32::<0>(t24[0]);
			}
			t19 = regs2(t22);
		} else {
			let t25 = splat64(x0 as usize as u64);
			let t26 = splat(x1);
			t19 = i2ee9ccd76df894b7(l, lid0, t18, t25, t26, x4);
		}
		x4 = t19;
	}
	res = x3;
	return res;
}

/// `ch_reads_from`.
pub(super) unsafe fn ic0f7c4606b1d1be4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = (x0.wrapping_add((x1.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	x6 = 0u32;
	loop {
		if !(x6 < x5) { break; }
		x7 = x1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x6))));
		x8 = (x0.wrapping_add((x7.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
		let mut t0: bool = (x0.wrapping_add((x7 as u64) as usize) as *const u32).read_unaligned() == 2u32;
		if t0 {
			let t1 = ia7539ad540ac8326(l, lid0, live, x8);
			t0 = t1 == x2;
		}
		if t0 {
			let t2: u32;
			if ((x3) != (0u32)) {
				t2 = x6;
			} else {
				t2 = i0e1cf35503f2806a(l, lid0, live, x8);
			}
			x4 = x4 | 1u32.wrapping_shl(t2 as u32);
		}
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `st_adds`.
pub(super) unsafe fn ic0feac778f5355a9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(24u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	res = lda_u32(t3, live);
	return res;
}

/// `delta_group_scan`.
pub(super) unsafe fn ic154ae909c0be582(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32, arg8: *const u8) -> R<2> {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x6, mut x9, mut x10_0, mut x10_4] = [Z2; 4];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0 = Z2;
	x6 = t0;
	x7 = 0u32;
	loop {
		if !(x7 < x2) { break; }
		x8 = x3.wrapping_add(x7);
		let t1 = iota(x8);
		let t2 = splat(x2);
		let t3 = clt_r(t1, t2);
		let mut t4 = Z2;
		let t5 = !t3;
		if any(&t3) {
			let t6: R<2>;
			if (4u32) == 4u32 && ((x8.wrapping_mul(4u32).wrapping_add(x1)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t3) {
				let t7 = (x0 as *const u8).add((x8.wrapping_mul(4u32).wrapping_add(x1) as usize) * 1);
				t6 = R(core::array::from_fn(|r| vld1q_u32((t7 as *const u32).add(4 * r))));
			} else {
				let mut t8 = Z2;
				if ((x8.wrapping_mul(4u32).wrapping_add(x1)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t3) {
					let t9 = (x0 as *const u8).add((x8.wrapping_mul(4u32).wrapping_add(x1) as usize) * 1);
					let t10 = (4u32 as usize) * 1;
					t8 = ldj_u32(|j| t9.add(j * t10) as *const u8);
				} else {
					let t11: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(4u32).wrapping_add(x1)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
					let t12 = ix_on(t3, t11);
					t8 = ld_u32(x0 as *const u8, t12, 1);
				}
				t6 = t8;
			}
			t4 = bsl_r(t3, t6, t4);
		}
		{
			t4 = bsl_r(t5, t0, t4);
		}
		x9 = t4;
		let t13 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), x9, x3, x4, arg8);
		let t14 = iota(0u32);
		x10_0 = ld_u32((t13.as_ptr() as *const u8) as *const u8, t14, 8);
		x10_4 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(4) as *const u8, t14, 8);
		if (((x8) as u64 + 7) <= u32::MAX as u64 && ((x8) as u64) >= ((x2) as u64)) {
		} else if ((x8) as u64 + 7) < ((x2) as u64) {
			let t15 = x6 + x10_0;
			let t16: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(4u32).wrapping_add(x1)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t17 = words2(t16);
			stjf_u32(t15, |j| (x0 as *mut u8).add(t17[j] as usize * 1));
		} else {
			let t18 = splat(x2);
			let t19 = clt_r(t1, t18);
			let t20 = live & t19;
			{
				let t21 = x6 + x10_0;
				let t22: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(4u32).wrapping_add(x1)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
				let t23 = words2(t22);
				stj_u32(t20, t21, |j| (x0 as *mut u8).add(t23[j] as usize * 1));
			}
		}
		x6 = x6 + x10_4;
		x7 = x7.wrapping_add(x4);
	}
	res = x6;
	return res;
}

/// `consolidate_count_items_n`.
pub(super) unsafe fn ic1dd3c241c787206(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_12: u32 = 0;
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, x6_44);
	x7_12 = (t2.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = x7_12;
	return res;
}

/// `wv_xoutputs`.
pub(super) unsafe fn ic1ea230994a16754(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<2>, x3: R<4>, x4: R<2>) -> R<2> {
	let [mut x5, mut x6, mut x7, mut x8] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 120);
	x5 = i57573a10148c7564(l, lid0, live, t2, x2);
	let t3 = Z2;
	x7 = t3;
	let t4 = splat(2u32);
	let t5 = ceq_r(x5, t4);
	let mut t6 = Z2;
	let t7 = live & t5;
	let t8 = live & !t5;
	if any(&t7) {
		let t9 = i413db7b18b690995(l, lid0, t7, x0b, x0i, x2, &mut x6, &mut x7);
		t6 = bsl_r(t7, t9, t6);
	}
	{
		let t10 = splat(4294967295u32);
		t6 = bsl_r(t8, t10, t6);
	}
	x8 = t6;
	let t11 = splat(4294967295u32);
	let t12 = cne_r(x8, t11);
	let t13 = live & t12;
	if any(&t13) {
		let t14 = i69158c71649335c5(l, lid0, t13, x0b, x0i, x2, x8, x3, x4);
		res = bsl_r(t13, t14, res);
		live = live & !t13;
	}
	if any(&live) {
		let t15 = splat(1u32);
		let t16 = ceq_r(x5, t15);
		let t17 = ceq_r(x5, t4);
		let t18 = t16 | t17;
		let t19 = live & t18;
		if any(&t19) {
			let t20 = iab462c2d264ae7bd(l, lid0, t19, x0b, x0i, x2, 0i32 != 0, x3, x4);
			res = bsl_r(t19, t20, res);
			live = live & !t19;
		}
		if any(&live) {
			let t21 = splat(7u32);
			let t22 = ceq_r(x5, t21);
			let t23 = live & t22;
			if any(&t23) {
				let t24 = i9e906fb89f170cbf(l, lid0, t23, x0b, x0i, x1, x2);
				let mut t25 = Z2;
				let t26 = t23 & t24;
				let t27 = t23 & !t24;
				{
					t25 = bsl_r(t26, t15, t25);
				}
				{
					t25 = bsl_r(t27, t3, t25);
				}
				x6 = bsl_r(t23, t25, x6);
			}
			let t28 = live & !t22;
			if any(&t28) {
				let t29 = splat(4u32);
				let t30 = ceq_r(x5, t29);
				let t31 = t28 & t30;
				let mut t32: R<2> = t30;
				if any(&t31) {
					let t33 = ix_on(t31, t0);
					let t34 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t33, 120);
					let t35: R<2>;
					let t36 = bits(&t31);
					if t36.count_ones() <= 2 {
						let t37 = words4(t34);
						let t38 = words2(x2);
						let mut t39 = [0u32; 8];
						let mut t40 = t36;
						while t40 != 0 {
							let j = t40.trailing_zeros() as usize;
							t40 &= t40 - 1;
							let t41 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t37[8 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8, t38[j]);
							t39[j] = t41;
						}
						t35 = regs2(t39);
					} else {
						t35 = i781c451ddbdf025e(l, lid0, t31, t34, x2);
					}
					let t42 = ceq_r(t35, t29);
					t32 = bsl_r(t31, t42, t32);
				}
				let t43 = t28 & t32;
				if any(&t43) {
					let t44 = i627c7ed91d3a5d33(l, lid0, t43, x0b, x0i, x2, 0u32);
					let t45 = !t44;
					let t46 = t43 & t45;
					let mut t47: R<2> = t45;
					if any(&t46) {
						let t48 = i627c7ed91d3a5d33(l, lid0, t46, x0b, x0i, x2, 1u32);
						let t49 = !t48;
						t47 = bsl_r(t46, t49, t47);
					}
					let mut t50 = Z2;
					let t51 = t43 & t47;
					let t52 = t43 & !t47;
					{
						t50 = bsl_r(t51, t15, t50);
					}
					{
						t50 = bsl_r(t52, t3, t50);
					}
					x6 = bsl_r(t43, t50, x6);
				}
				let t53 = t28 & !t32;
				if any(&t53) {
					let t54 = splat(3u32);
					let t55 = ceq_r(x5, t54);
					let t56 = ceq_r(x5, t29);
					let t57 = t55 | t56;
					let t58 = t53 & t57;
					if any(&t58) {
						let t59 = splat64(0u64);
						let t60 = iab462c2d264ae7bd(l, lid0, t58, x0b, x0i, x2, 1i32 != 0, t59, t3);
						let t61 = cgt_r(t60, t3);
						let t62 = ix_on(t58, t0);
						let t63 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t62, 120);
						let t64: R<2>;
						let t65 = bits(&t58);
						if t65.count_ones() <= 2 {
							let t66 = words4(t63);
							let t67 = words2(x2);
							let mut t68 = [0u32; 8];
							let mut t69 = t65;
							while t69 != 0 {
								let j = t69.trailing_zeros() as usize;
								t69 &= t69 - 1;
								let t70 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), ((t66[8 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, t67[j]);
								t68[j] = if t70 { u32::MAX } else { 0 };
							}
							t64 = regs2(t68);
						} else {
							t64 = i263e13c2604cb973(l, lid0, t58, t63, x2);
						}
						let t71: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t61[r])));
						let t72: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t64[r])));
						let t73 = cne_r(t71, t72);
						let mut t74 = Z2;
						let t75 = t58 & t73;
						let t76 = t58 & !t73;
						{
							t74 = bsl_r(t75, t15, t74);
						}
						{
							t74 = bsl_r(t76, t3, t74);
						}
						x6 = bsl_r(t58, t74, x6);
					}
					let t77 = t53 & !t57;
					if any(&t77) {
						let t78 = ix_on(t77, t0);
						let t79 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t78, 120);
						let t80: R<2>;
						let t81 = bits(&t77);
						if t81.count_ones() <= 2 {
							let t82 = words4(t79);
							let t83 = words2(x2);
							let mut t84 = [0u32; 8];
							let mut t85 = t81;
							while t85 != 0 {
								let j = t85.trailing_zeros() as usize;
								t85 &= t85 - 1;
								let t86 = ifb066e14d7cc12e7(l, lid0, splat(u32::MAX), ((t82[8 + j] as u64) << 32 | t82[j] as u64) as usize as *const u8, t83[j]);
								t84[j] = t86;
							}
							t80 = regs2(t84);
						} else {
							t80 = i64766a7a4af7cd88(l, lid0, t77, t79, x2);
						}
						let t87: R<2>;
						let t88 = bits(&t77);
						if t88.count_ones() <= 2 {
							let t89 = words2(x2);
							let mut t90 = [0u32; 8];
							let mut t91 = t88;
							while t91 != 0 {
								let j = t91.trailing_zeros() as usize;
								t91 &= t91 - 1;
								let t92 = i810d499c41928af9(l, lid0, splat(u32::MAX), t89[j], 0u32);
								t90[j] = t92;
							}
							t87 = regs2(t90);
						} else {
							t87 = ia1359a0fdae0f49b(l, lid0, t77, x2, t3);
						}
						let t93 = i2b68f9dc0741a3a9(l, lid0, t77, x0b, x0i, t87);
						let t94: R<2>;
						let t95 = bits(&t77);
						if t95.count_ones() <= 2 {
							let t96 = words2(x2);
							let mut t97 = [0u32; 8];
							let mut t98 = t95;
							while t98 != 0 {
								let j = t98.trailing_zeros() as usize;
								t98 &= t98 - 1;
								let t99 = i810d499c41928af9(l, lid0, splat(u32::MAX), t96[j], 1u32);
								t97[j] = t99;
							}
							t94 = regs2(t97);
						} else {
							t94 = ia1359a0fdae0f49b(l, lid0, t77, x2, t15);
						}
						let t100 = i2b68f9dc0741a3a9(l, lid0, t77, x0b, x0i, t94);
						let t101: R<2>;
						let t102 = bits(&t77);
						if t102.count_ones() <= 2 {
							let t103 = words2(t80);
							let t104 = words4(t93);
							let t105 = words4(t100);
							let mut t106 = [0u32; 8];
							let mut t107 = t102;
							while t107 != 0 {
								let j = t107.trailing_zeros() as usize;
								t107 &= t107 - 1;
								let t108 = i0cb4574049686a9f(l, lid0, splat(u32::MAX), t103[j], ((t104[8 + j] as u64) << 32 | t104[j] as u64) as i64, ((t105[8 + j] as u64) << 32 | t105[j] as u64) as i64);
								t106[j] = if t108 { u32::MAX } else { 0 };
							}
							t101 = regs2(t106);
						} else {
							t101 = i3c463b17d7d43b4e(l, lid0, t77, t80, t93, t100);
						}
						let mut t109 = Z2;
						let t110 = t77 & t101;
						let t111 = t77 & !t101;
						{
							t109 = bsl_r(t110, t15, t109);
						}
						{
							t109 = bsl_r(t111, t3, t109);
						}
						x6 = bsl_r(t77, t109, x6);
					}
				}
			}
			let t112 = ceq_r(x6, t15);
			let t113 = ne64(x3, splat64(0u64));
			let t114 = t112 & t113;
			let t115 = live & t114;
			if any(&t115) {
				let t116 = ix_on(t115, t0);
				let t117 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t116, 120);
				let t118 = ix_on(t115, t0);
				let t119 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t118, 120);
				let t120 = bits(&t115);
				if t120.count_ones() <= 2 {
					let t121 = words4(t117);
					let t122 = words2(t119);
					let t123 = words4(x3);
					let t124 = words2(x4);
					let mut t125 = t120;
					while t125 != 0 {
						let j = t125.trailing_zeros() as usize;
						t125 &= t125 - 1;
						i801f0b8e448c8dac(l, lid0, splat(u32::MAX), ((t121[8 + j] as u64) << 32 | t121[j] as u64) as usize as *const u8, t122[j], ((t123[8 + j] as u64) << 32 | t123[j] as u64) as usize as *const u8, t124[j], 1i32, 4294967295u32, 0u32);
					}
				} else {
					let t126 = splat(1i32 as u32);
					i3256699002eb6545(l, lid0, t115, t117, t119, x3, x4, t126, t11, t3);
				}
			}
			res = bsl_r(live, x6, res);
			live = live & !live;
		}
	}
	res
}

/// `square_map_inner`.
pub(super) unsafe fn ic219430cf365e86e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u64 = 0;
	let mut x14 = Z4;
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
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = (x11.wrapping_add(328usize) as *const u64).read_unaligned();
		(x12.wrapping_add(320usize) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(x13)));
		(x12.wrapping_add(328usize) as *mut u64).write_unaligned(x13);
		let t11 = (x11.wrapping_add(336usize) as *const u8).add((x10 as usize) * 8);
		let mut t12: R<4>;
		if all(&live) {
			let t13 = vld2q_u32((t11 as *const u32).add(0));
			let t14 = vld2q_u32((t11 as *const u32).add(8));
			t12 = R([t13.0, t14.0, t13.1, t14.1]);
		} else {
			let t15 = ix_on(live, t0);
			t12 = ld_u64(x11.wrapping_add(336usize) as *const u8, t15, 8);
		}
		x14 = t12;
		let t16 = x14 * x14;
		let t17 = t16 * x14;
		let t18 = (x12.wrapping_add(336usize) as *const u8).add((x10 as usize) * 8);
		if all(&live) {
			vst2q_u32((t18 as *mut u32).add(0), uint32x4x2_t(t17[0], t17[2]));
			vst2q_u32((t18 as *mut u32).add(8), uint32x4x2_t(t17[1], t17[3]));
		} else {
			stj_u64(live, t17, |j| (t18 as *mut u64).add(j) as *mut u8);
		}
	}
}

/// `fx_rounds_own`.
pub(super) unsafe fn ic2282a990aecf9d6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: R<2>) -> R<2> {
    let a0: u32 = (x1.wrapping_add(40usize) as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i2d64cac5f5fe05c4(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x3, t0);
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4 = splat(if a0 != 0u32 { u32::MAX } else { 0 });
		t3 = bsl_r(t2, t4, t3);
	}
	let t5 = live & t3;
	let mut t6: R<2> = t3;
	if any(&t5) {
		let t7 = splat(a1.wrapping_mul(8u32));
		let t8 = t7 + x3;
		let t9: R<2>;
		let t10 = bits(&t5);
		if t10.count_ones() <= 2 {
			let t11 = words4(x0);
			let t12 = words2(t8);
			let mut t13 = [0u32; 8];
			let mut t14 = t10;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j]);
				t13[j] = if t15 { u32::MAX } else { 0 };
			}
			t9 = regs2(t13);
		} else {
			t9 = i8012ae76150c141c(l, lid0, t5, x0, t8);
		}
		t6 = bsl_r(t5, t9, t6);
	}
	let mut t16 = Z2;
	let t17 = live & t6;
	let t18 = live & !t6;
	{
		t16 = bsl_r(t17, x3, t16);
	}
	{
		t16 = bsl_r(t18, t0, t16);
	}
	res = t16;
	return res;
}

/// `probe_of_key`.
pub(super) unsafe fn ic27bb40d7428c150(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<4>, x3: R<2>, x4: R<2>) -> [[u8; 200]; 8] {
	let mut x6: u32 = 0;
	let mut x5 = Z4;
	let mut live = k;
	let mut res: [[u8; 200]; 8] = [[0u8; 200]; 8];
	x5 = splat64(0u64);
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = words2(x4);
				let mut x4_j: u32 = t3[j];
				let t4 = words4(x5);
				let mut x5_j: u64 = (t4[8 + j] as u64) << 32 | t4[j] as u64;
				let mut x6_j: u32 = x6;
				loop {
					if !(x6_j < x4_j) { break; }
					x5_j = x5_j | (x6_j as u64).wrapping_shl((4u32.wrapping_mul(x6_j) as u64) as u32);
					let t5 = x6_j;
					x6_j = x6_j.wrapping_add(1u32);
				}
				let mut t6 = words4(x5);
				t6[j] = x5_j as u32;
				t6[8 + j] = (x5_j as u64 >> 32) as u32;
				x5 = regs4(t6);
			}
			break;
		}
		let t7 = splat(x6);
		let t8 = clt_r(t7, x4);
		t0 = t0 & t8;
		if !any(&t0) { break; }
		let t9 = x5 | splat64((x6 as u64).wrapping_shl((4u32.wrapping_mul(x6) as u64) as u32));
		x5 = bsl_w(t0, t9, x5);
		let t10 = t0 & live;
		let t11 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t12 = i86d8492df373d500(l, lid0, live, x0, x1, x2, x3, x5, x4);
	for j in 0..8 { { res[j] = (((t12.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `rows_init`.
pub(super) unsafe fn ic288c42f8643e00b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: &mut R<2>, x4: u32, x5: R<2>) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		if !(x6 < x4) { break; }
		let t0 = x6 as usize;
		let t1 = splat(255u32);
		let t2 = (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[t0] & t1;
		let t3 = splat(x6.wrapping_mul(776u32));
		let t4 = x2 + t3;
		let t5 = Z2;
		let t6 = t4 + t5;
		let t7 = words2(t6);
		stj_u32(live, t2, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
		let t8 = x6 as usize;
		let t9 = splat(65540u32);
		let t10 = ceq_r((*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[t8], t9);
		let mut t11 = Z2;
		let t12 = live & t10;
		let t13 = live & !t10;
		{
			let t14 = splat((-2147483648i32) as u32);
			t11 = bsl_r(t12, t14, t11);
		}
		{
			let t15 = splat(0i32 as u32);
			t11 = bsl_r(t13, t15, t11);
		}
		let t16 = splat(x6.wrapping_mul(776u32));
		let t17 = x2 + t16;
		let t18 = splat(4u32);
		let t19 = t17 + t18;
		let t20 = words2(t19);
		stj_u32(live, t11, |j| (x0 as *mut u8).add(t20[j] as usize * 1));
		let t21 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t22 = splat(8u32);
	let t23 = x1 + t22;
	let t24 = words2(t23);
	stj_u32(live, x5, |j| (x0 as *mut u8).add(t24[j] as usize * 1));
	let t25 = splat(20u32);
	let t26 = x1 + t25;
	let t27 = splat(x4);
	let t28 = words2(t26);
	stj_u32(live, t27, |j| (x0 as *mut u8).add(t28[j] as usize * 1));
	let t29 = splat(24u32);
	let t30 = x1 + t29;
	let t31 = splat(x4);
	i56bee6919b727b41(l, lid0, live, x0, t30, x2, t31, 8u32);
}

/// `wv_mode`.
pub(super) unsafe fn ic2abbc6f3f2bd250(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<4>, x3: *const u8, x4: u32, x5: R<2>) -> R<4> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10] = [Z2; 5];
	let [mut x11, mut x12] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	let t0 = splat64(x0 as usize as u64);
	x6 = i64766a7a4af7cd88(l, lid0, live, t0, x5);
	x7 = i8948885df89372e9(l, lid0, live, x1);
	let t1 = Z2;
	x8 = ia1359a0fdae0f49b(l, lid0, live, x5, t1);
	let t2 = splat64(x0 as usize as u64);
	let t3 = i6fc59f1b4ef46230(l, lid0, live, t2, x8);
	let t4 = live & t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6: R<4>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let t8 = words4(x1);
			let t9 = words4(x2);
			let t10 = words2(x8);
			let mut t11 = [0u32; 16];
			let mut t12 = t7;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i0c51d6f7f200e446(l, lid0, splat(u32::MAX), x0, ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, ((t9[8 + j] as u64) << 32 | t9[j] as u64) as i64, x3, x4.wrapping_add(j as u32), t10[j]);
				t11[j] = vgetq_lane_u32::<0>(t13[0]);
				t11[8 + j] = vgetq_lane_u32::<0>(t13[2]);
			}
			t6 = regs4(t11);
		} else {
			let t14 = iota(x4);
			t6 = iead073cef3f67566(l, lid0, t4, x0, x1, x2, x3, t14, x8);
		}
		let t15 = ne64(t6, x2);
		t5 = bsl_r(t4, t15, t5);
	}
	let t16 = live & t5;
	{
		let t17 = splat64(0u64.wrapping_shl(32u64 as u32));
		res = bsl_w(t16, t17, res);
		live = live & !t16;
	}
	if any(&live) {
		let t18 = splat(6u32);
		let t19 = ceq_r(x6, t18);
		let t20 = live & t19;
		{
			let t21 = splat64(1u64.wrapping_shl(32u64 as u32));
			res = bsl_w(t20, t21, res);
			live = live & !t20;
		}
		if any(&live) {
			let t22 = splat(2u32);
			let t23 = ceq_r(x6, t22);
			let mut t24 = Z2;
			let t25 = live & t23;
			let t26 = live & !t23;
			{
				let t27 = splat(3u32);
				t24 = bsl_r(t25, t27, t24);
			}
			{
				let t28 = splat(3u32);
				let t29 = ceq_r(x6, t28);
				let mut t30 = Z2;
				let t31 = t26 & t29;
				let t32 = t26 & !t29;
				{
					t30 = bsl_r(t31, t22, t30);
				}
				{
					let t33 = splat(1u32);
					t30 = bsl_r(t32, t33, t30);
				}
				t24 = bsl_r(t26, t30, t24);
			}
			let t34: R<2>;
			let t35 = bits(&live);
			if t35.count_ones() <= 2 {
				let t36 = words2(x5);
				let t37 = words2(t24);
				let mut t38 = [0u32; 8];
				let mut t39 = t35;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = i810d499c41928af9(l, lid0, splat(u32::MAX), t36[j], t37[j]);
					t38[j] = t40;
				}
				t34 = regs2(t38);
			} else {
				t34 = ia1359a0fdae0f49b(l, lid0, live, x5, t24);
			}
			x9 = t34;
			let t41: R<2>;
			let t42 = bits(&live);
			if t42.count_ones() <= 2 {
				let t43 = words2(x5);
				let mut t44 = [0u32; 8];
				let mut t45 = t42;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i810d499c41928af9(l, lid0, splat(u32::MAX), t43[j], 1u32);
					t44[j] = t46;
				}
				t41 = regs2(t44);
			} else {
				let t47 = splat(1u32);
				t41 = ia1359a0fdae0f49b(l, lid0, live, x5, t47);
			}
			x10 = t41;
			let t48: R<2>;
			let t49 = bits(&live);
			if t49.count_ones() <= 2 {
				let t50 = words2(x9);
				let mut t51 = [0u32; 8];
				let mut t52 = t49;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = ib45829c242896b34(l, lid0, splat(u32::MAX), x0, t50[j]);
					t51[j] = if t53 { u32::MAX } else { 0 };
				}
				t48 = regs2(t51);
			} else {
				let t54 = splat64(x0 as usize as u64);
				t48 = i6fc59f1b4ef46230(l, lid0, live, t54, x9);
			}
			let t55 = live & t48;
			if any(&t55) {
				let t56: R<4>;
				let t57 = bits(&t55);
				if t57.count_ones() <= 2 {
					let t58 = words4(x1);
					let t59 = words4(x2);
					let t60 = words2(x9);
					let mut t61 = [0u32; 16];
					let mut t62 = t57;
					while t62 != 0 {
						let j = t62.trailing_zeros() as usize;
						t62 &= t62 - 1;
						let t63 = i0c51d6f7f200e446(l, lid0, splat(u32::MAX), x0, ((t58[8 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, ((t59[8 + j] as u64) << 32 | t59[j] as u64) as i64, x3, x4.wrapping_add(j as u32), t60[j]);
						t61[j] = vgetq_lane_u32::<0>(t63[0]);
						t61[8 + j] = vgetq_lane_u32::<0>(t63[2]);
					}
					t56 = regs4(t61);
				} else {
					let t64 = iota(x4);
					t56 = iead073cef3f67566(l, lid0, t55, x0, x1, x2, x3, t64, x9);
				}
				x11 = t56;
				let t65 = lt64s(x11, splat64(0i64 as u64));
				let t66: R<2> = lo(x7);
				let t67 = ge64s(x11, cat_w(t66, Z2));
				let t68 = t65 | t67;
				let t69 = t55 & t68;
				{
					let t70 = splat64(0u64.wrapping_shl(32u64 as u32));
					res = bsl_w(t69, t70, res);
					live = live & !t69;
				}
				let t71 = t55 & live;
				if any(&t71) {
					let t72 = splat64(1u64.wrapping_shl(32u64 as u32)) | x11;
					res = bsl_w(t71, t72, res);
					live = live & !t71;
				}
			}
			if any(&live) {
				let t73 = ceq_r(x6, t22);
				let t74 = splat(3u32);
				let t75 = ceq_r(x6, t74);
				let t76 = t73 | t75;
				let t77 = live & t76;
				let mut t78: R<2> = t76;
				if any(&t77) {
					let t79: R<2>;
					let t80 = bits(&t77);
					if t80.count_ones() <= 2 {
						let t81 = words2(x10);
						let mut t82 = [0u32; 8];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = ib45829c242896b34(l, lid0, splat(u32::MAX), x0, t81[j]);
							t82[j] = if t84 { u32::MAX } else { 0 };
						}
						t79 = regs2(t82);
					} else {
						let t85 = splat64(x0 as usize as u64);
						t79 = i6fc59f1b4ef46230(l, lid0, t77, t85, x10);
					}
					t78 = bsl_r(t77, t79, t78);
				}
				let t86 = live & t78;
				if any(&t86) {
					let t87: R<4>;
					let t88 = bits(&t86);
					if t88.count_ones() <= 2 {
						let t89 = words4(x1);
						let t90 = words4(x2);
						let t91 = words2(x10);
						let mut t92 = [0u32; 16];
						let mut t93 = t88;
						while t93 != 0 {
							let j = t93.trailing_zeros() as usize;
							t93 &= t93 - 1;
							let t94 = i0c51d6f7f200e446(l, lid0, splat(u32::MAX), x0, ((t89[8 + j] as u64) << 32 | t89[j] as u64) as usize as *const u8, ((t90[8 + j] as u64) << 32 | t90[j] as u64) as i64, x3, x4.wrapping_add(j as u32), t91[j]);
							t92[j] = vgetq_lane_u32::<0>(t94[0]);
							t92[8 + j] = vgetq_lane_u32::<0>(t94[2]);
						}
						t87 = regs4(t92);
					} else {
						let t95 = iota(x4);
						t87 = iead073cef3f67566(l, lid0, t86, x0, x1, x2, x3, t95, x10);
					}
					x12 = t87;
					let t96 = lt64s(x12, splat64(0i64 as u64));
					let t97: R<2> = lo(x7);
					let t98 = ge64s(x12, cat_w(t97, Z2));
					let t99 = t96 | t98;
					let t100 = t86 & t99;
					{
						let t101 = splat64(0u64.wrapping_shl(32u64 as u32));
						res = bsl_w(t100, t101, res);
						live = live & !t100;
					}
					let t102 = t86 & live;
					if any(&t102) {
						let t103 = splat64(2u64.wrapping_shl(32u64 as u32)) | x12;
						res = bsl_w(t102, t103, res);
						live = live & !t102;
					}
				}
				if any(&live) {
					let t104 = ceq_r(x7, t1);
					let mut t105 = Z2;
					let t106 = live & t104;
					let t107 = live & !t104;
					{
						t105 = bsl_r(t106, t1, t105);
					}
					{
						t105 = bsl_r(t107, t74, t105);
					}
					let t108: R<2> = lo(t105);
					let t109 = shl64(cat_w(t108, Z2), 32u64 as u32);
					res = bsl_w(live, t109, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `xt_of`.
#[inline]
pub(super) unsafe fn ic2cecc68645f5f82(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: R<4>, x3: *const u8, x4: R<2>, x5b: *const u8, x5i: u32) -> [[u8; 120]; 8] {
	let mut live = k;
	let mut res: [[u8; 120]; 8] = [[0u8; 120]; 8];
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat64(x1 as usize as u64);
	let t2 = splat64(x3 as usize as u64);
	let t3 = splat(4294967295u32);
	let t4 = Z2;
	let t5 = i58996f2dfd8eb505(l, lid0, live, t0, t1, x2, t2, x4, x5b, x5i, t3, t3, t4, t4, t4, t3);
	for j in 0..8 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120)) as *const [u8; 120]).read_unaligned(); } }
	return res;
}

/// `runs_first`.
pub(super) unsafe fn ic2cfa652d24348c0(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i225409e879c226f2(l, lid0, live, x0);
	let t1 = i7cb0a6d71b7d99ed(l, lid0, live, x0, x1);
	let t2: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t1[r])));
	let t3: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t1[r])));
	let t4 = cat_w(t2, t3);
	let t5 = t0 + t4;
	let t6 = ib6e985dd9d3ad122(l, lid0, live, t5);
	let t7 = splat(1u32);
	let t8 = x1 + t7;
	res = ceq_r(t6, t8);
	return res;
}

/// `kill_place`.
pub(super) unsafe fn ic2e6caaa621da007(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>, x3: R<2>, x4: R<2>, x5: u32) -> R<2> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z2; 10];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	x6 = x4 * t0;
	let t1 = iota(x5);
	let mut t2x = [0u32; 8];
	let mut t2y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t2x.as_mut_ptr().add(4 * r), t1[r]); vst1q_u32(t2y.as_mut_ptr().add(4 * r), x6[r]); }
	for j in 0..8 { t2x[j] = (t2x[j] as u32).checked_div(t2y[j] as u32).unwrap_or(0) as u32; }
	let t3: R<2> = R([vld1q_u32(t2x.as_ptr().add(0)), vld1q_u32(t2x.as_ptr().add(4))]);
	x7 = t3 * x6;
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t4x.as_mut_ptr().add(4 * r), t1[r]); vst1q_u32(t4y.as_mut_ptr().add(4 * r), x4[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	let t5: R<2> = R([vld1q_u32(t4x.as_ptr().add(0)), vld1q_u32(t4x.as_ptr().add(4))]);
	x8 = t5 * x4;
	let t6: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
	let t7 = x2 + t6;
	let t8: R<2> = lo(t7);
	let t9 = x1 + cat_w(t8, Z2);
	x9 = lda_u32(t9, live);
	let t10 = t1 - x8;
	x10 = x7 + t10;
	let t11 = x3 - x7;
	let t12 = clt_r(t11, x6);
	let mut t13 = Z2;
	let t14 = live & t12;
	let t15 = live & !t12;
	{
		t13 = bsl_r(t14, x3, t13);
	}
	{
		let t16 = x7 + x6;
		t13 = bsl_r(t15, t16, t13);
	}
	x11 = t13;
	x12 = x7;
	let mut t17 = live;
	loop {
		let t18 = clt_r(x12, x11);
		t17 = t17 & t18;
		if !any(&t17) { break; }
		let mut t19 = Z2;
		let t20 = ceq_r(x12, x8);
		let t21 = t17 & t20;
		if any(&t21) {
			t19 = t19 | t21;
		}
		let t22: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t17[r], live[r]), t19[r])));
		if any(&t22) {
			x13 = x12;
			let t23 = x11 - x12;
			let t24 = clt_r(t23, x4);
			let mut t25 = Z2;
			let t26 = t22 & t24;
			let t27 = t22 & !t24;
			{
				t25 = bsl_r(t26, x11, t25);
			}
			{
				let t28 = x12 + x4;
				t25 = bsl_r(t27, t28, t25);
			}
			x14 = t25;
			let mut t29 = t22;
			loop {
				let t30 = clt_r(x13, x14);
				t29 = t29 & t30;
				if !any(&t29) { break; }
				let t31 = x13 + x14;
				x15 = R(core::array::from_fn(|r| vshlq_u32(t31[r], vdupq_n_s32(-1))));
				let t32 = splat(4u32);
				let t33 = t32 * x15;
				let t34 = x2 + t33;
				let t35: R<2> = lo(t34);
				let t36 = x1 + cat_w(t35, Z2);
				let t37 = lda_u32(t36, t29);
				let t38: R<2>;
				let t39 = bits(&t29);
				if t39.count_ones() <= 2 {
					let t40 = words2(t37);
					let t41 = words2(x9);
					let mut t42 = [0u32; 8];
					let mut t43 = t39;
					while t43 != 0 {
						let j = t43.trailing_zeros() as usize;
						t43 &= t43 - 1;
						let t44 = i7abf894af2b501d6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(16)), t40[j], t41[j]);
						t42[j] = if t44 { u32::MAX } else { 0 };
					}
					t38 = regs2(t42);
				} else {
					t38 = i242d02716d9b09dc(l, lid0, t29, x0b, x0i, t37, x9);
				}
				let t45 = t29 & t38;
				{
					let t46 = splat(1u32);
					let t47 = x15 + t46;
					x13 = bsl_r(t45, t47, x13);
				}
				let t48 = t29 & !t38;
				{
					x14 = bsl_r(t48, x15, x14);
				}
			}
			let t49 = x13 - x12;
			let t50 = x10 + t49;
			x10 = bsl_r(t22, t50, x10);
		}
		let t51 = t17 & live;
		let t52 = x12 + x4;
		x12 = bsl_r(t51, t52, x12);
	}
	res = x10;
	return res;
}

/// `consolidate_digests_inner`.
pub(super) unsafe fn ic316517276a82d16(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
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
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z2;
		let t2 = ceq_r(t0, t1);
		let t3 = live & t2;
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<2>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = regs2(t7);
				t4 = t5;
			}
			let mut t10 = Z2;
			let t11 = t3 & t4;
			let t12 = t3 & !t4;
			{
				let t13 = splat(1u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				t10 = bsl_r(t12, t1, t10);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t10)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = i57a1c2a52ee79454(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = iota(0u32);
	let t18 = ld_u32((t15.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t17, 48);
	let t19 = ia57580007c500a69(l, lid0, splat(u32::MAX), t16, t18);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = i85c279888c4e1613(l, lid0, splat(u32::MAX), t19.as_ptr() as *const u8, 0u32);
	let t22 = i31dbde9244ca8182(l, lid0, splat(u32::MAX), t20, t15.as_ptr() as *const u8, 0u32, t21);
	i3254a7edea5467c1(l, lid0, t15.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

