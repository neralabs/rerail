//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `po_walk`.
pub(super) unsafe fn ia32277099c2695af(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, mut x2: R<4>, x3: R<2>, x4: &mut R<4>, x5: *const u8, x6: bool, x7: &mut R<2>) -> R<2> {
	let mut x14: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let mut x22: u32 = 0;
	let mut x24: u32 = 0;
	let mut x29: u32 = 0;
	let [mut x8, mut x12, mut x15, mut x17, mut x19, mut x21, mut x23, mut x25, mut x26, mut x27, mut x28, mut x20_24, mut x20_28] = [Z2; 13];
	let [mut x9, mut x10, mut x11, mut x13, mut x20_0, mut x20_8, mut x20_16] = [Z4; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	x8 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t1, 56);
	let t2 = splat64(0u64);
	x9 = t2;
	x10 = splat64(65536u64);
	x11 = t2;
	let t3 = Z2;
	x12 = t3;
	let t4 = ix_on(live, t0);
	let t5 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t4, 56);
	let t6 = splat(64u32);
	let t7 = ceq_r(t5, t6);
	let mut t8 = Z4;
	let t9 = live & t7;
	let t10 = live & !t7;
	{
		let t11 = splat64(18446744073709551615u64);
		t8 = bsl_w(t9, t11, t8);
	}
	if any(&t10) {
		let t12 = ix_on(t10, t0);
		let t13 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t12, 56);
		let t14: R<2> = lo(t13);
		let t15 = shlv64(splat64(1u64), t14);
		let t16 = t15 - splat64(1u64);
		t8 = bsl_w(t10, t16, t8);
	}
	x13 = t8;
	if x6 {
		x14 = 0u32;
		loop {
			if !(x14 < 64u32) { break; }
			let t17 = splat(88u32);
			let t18 = x8 + t17;
			let t19 = splat(x14);
			let t20 = t18 + t19;
			let t21 = splat(0u8 as u32);
			let t22 = words2(t20);
			stj_u8(live, t21, |j| (x5 as *mut u8).add(t22[j] as usize * 1));
			let t23 = splat(152u32);
			let t24 = x8 + t23;
			let t25 = splat(4u32.wrapping_mul(x14));
			let t26 = t24 + t25;
			let t27 = words2(t26);
			stj_u32(live, t3, |j| (x5 as *mut u8).add(t27[j] as usize * 1));
			let t28 = x14;
			x14 = x14.wrapping_add(1u32);
		}
	}
	let mut t29 = live;
	loop {
		let t30 = ne64(x2, x13);
		t29 = t29 & t30;
		if !any(&t29) { break; }
		let mut t31 = Z2;
		x15 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x16 = 0u32;
		let mut t32 = t29;
		loop {
			let t33 = ix_on(t32, t0);
			let t34 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t33, 56);
			let t35 = splat(x16);
			let t36 = clt_r(t35, t34);
			t32 = t32 & t36;
			if !any(&t32) { break; }
			let mut t37 = Z2;
			let t38 = shr64(x2, (x16 as u64) as u32);
			let t39 = splat(1u32);
			let t40 = lo(t38) & t39;
			let t41 = ne64(cat_w(t40, Z2), splat64(0u64));
			let t42 = t32 & t41;
			if any(&t42) {
				t37 = t37 | t42;
			}
			let t43: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t32[r], live[r]), t37[r])));
			if any(&t43) {
				let t44 = splat(x16);
				let t45 = i1f159347d21fb71c(l, lid0, t43, x0, x1b, x1i, t44, x2, &mut x17);
				let t46 = ceq_r(x17, t3);
				let t47 = t43 & t46;
				if any(&t47) {
					t37 = t37 | t47;
				}
				let t48: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t43[r], live[r]), t37[r])));
				if any(&t48) {
					let t49 = splat(x16);
					let t50 = i97a6a96c36fc9dee(l, lid0, t48, x0, x1b, x1i, t49, x2);
					let t51 = iota(0u32);
					let t52 = ix_on(t48, t51);
					let t53 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t52, 32);
					let t54 = ceq_r(t53, t3);
					let t55 = t48 & t54;
					{
						let t56 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t55, t56, res);
						live = live & !t55;
					}
					let t57: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t48[r], live[r]), t37[r])));
					if any(&t57) {
						let t58: R<4>;
						let t59 = bits(&t57);
						if t59.count_ones() <= 2 {
							let mut t60 = [0u32; 16];
							let mut t61 = t59;
							while t61 != 0 {
								let j = t61.trailing_zeros() as usize;
								t61 &= t61 - 1;
								let t62: *const u8 = ((t50.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
								let t63 = i0f346e06f7b28e1a(l, lid0, splat(u32::MAX), t62);
								let t64: u64 = t63;
								t60[j] = t64 as u32;
								t60[8 + j] = (t64 >> 32) as u32;
							}
							t58 = regs4(t60);
						} else {
							t58 = i0521a93081ec90bc(l, lid0, t57, t50.as_ptr() as *const u8, 0u32);
						}
						let t65: R<4>;
						let t66 = bits(&t57);
						if t66.count_ones() <= 2 {
							let t67 = words4(x10);
							let t68 = words4(t58);
							let mut t69 = [0u32; 16];
							let mut t70 = t66;
							while t70 != 0 {
								let j = t70.trailing_zeros() as usize;
								t70 &= t70 - 1;
								let t71 = i99c9379ce0cd9f77(l, lid0, splat(u32::MAX), (t67[8 + j] as u64) << 32 | t67[j] as u64, (t68[8 + j] as u64) << 32 | t68[j] as u64);
								let t72: u64 = t71;
								t69[j] = t72 as u32;
								t69[8 + j] = (t72 >> 32) as u32;
							}
							t65 = regs4(t69);
						} else {
							t65 = i616d0a8b86b7a04e(l, lid0, t57, x10, t58);
						}
						let t73: R<4>;
						let t74 = bits(&t57);
						if t74.count_ones() <= 2 {
							let t75 = words4(x9);
							let t76 = words4(t65);
							let mut t77 = [0u32; 16];
							let mut t78 = t74;
							while t78 != 0 {
								let j = t78.trailing_zeros() as usize;
								t78 &= t78 - 1;
								let t79 = i3945503ec1602e5e(l, lid0, splat(u32::MAX), (t75[8 + j] as u64) << 32 | t75[j] as u64, (t76[8 + j] as u64) << 32 | t76[j] as u64);
								let t80: u64 = t79;
								t77[j] = t80 as u32;
								t77[8 + j] = (t80 >> 32) as u32;
							}
							t73 = regs4(t77);
						} else {
							t73 = i439aef31cc1a78b9(l, lid0, t57, x9, t65);
						}
						x9 = bsl_w(t57, t73, x9);
						let t81 = ix_on(t57, t51);
						let t82 = ld_u64((t50.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t81, 32);
						let t83: R<4>;
						let t84 = bits(&t57);
						if t84.count_ones() <= 2 {
							let t85 = words4(x10);
							let t86 = words4(t82);
							let mut t87 = [0u32; 16];
							let mut t88 = t84;
							while t88 != 0 {
								let j = t88.trailing_zeros() as usize;
								t88 &= t88 - 1;
								let t89 = i99c9379ce0cd9f77(l, lid0, splat(u32::MAX), (t85[8 + j] as u64) << 32 | t85[j] as u64, (t86[8 + j] as u64) << 32 | t86[j] as u64);
								let t90: u64 = t89;
								t87[j] = t90 as u32;
								t87[8 + j] = (t90 >> 32) as u32;
							}
							t83 = regs4(t87);
						} else {
							t83 = i616d0a8b86b7a04e(l, lid0, t57, x10, t82);
						}
						x10 = bsl_w(t57, t83, x10);
						if x6 {
							let t91 = ix_on(t57, t51);
							let t92 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t91, 32);
							let t93: R<2> = R(core::array::from_fn(|r| vandq_u32(t92[r], vdupq_n_u32(255))));
							let t94 = splat(88u32);
							let t95 = x8 + t94;
							let t96 = splat(x16);
							let t97 = t95 + t96;
							let t98 = words2(t97);
							stj_u8(t57, t93, |j| (x5 as *mut u8).add(t98[j] as usize * 1));
							let t99 = ix_on(t57, t51);
							let t100 = ld_u64((t50.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t99, 32);
							let t101 = lt64(splat64(4294967295u64), t100);
							let mut t102 = Z2;
							let t103 = t57 & t101;
							let t104 = t57 & !t101;
							{
								let t105 = splat(4294967295u32);
								t102 = bsl_r(t103, t105, t102);
							}
							if any(&t104) {
								let t106 = ix_on(t104, t51);
								let t107 = ld_u64((t50.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t106, 32);
								let t108: R<2> = lo(t107);
								t102 = bsl_r(t104, t108, t102);
							}
							let t109 = splat(152u32);
							let t110 = x8 + t109;
							let t111 = splat(4u32.wrapping_mul(x16));
							let t112 = t110 + t111;
							let t113 = words2(t112);
							stj_u32(t57, t102, |j| (x5 as *mut u8).add(t113[j] as usize * 1));
						}
						let t114 = x2 | splat64(1u64.wrapping_shl((x16 as u64) as u32));
						x2 = bsl_w(t57, t114, x2);
						let t115 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x15 = bsl_r(t57, t115, x15);
					}
				}
			}
			let t116 = t32 & live;
			let t117 = x16;
			x16 = x16.wrapping_add(1u32);
			t32 = t32 & live;
		}
		let t118: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t29[r], live[r]), t31[r])));
		if any(&t118) {
			let t119 = t118 & x15;
			if any(&t119) {
				t31 = t31 | t119;
			}
			let t120: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t118[r], live[r]), t31[r])));
			if any(&t120) {
				let t121 = splat(4294967295u32);
				x19 = t121;
				x20_0 = t2;
				x20_8 = t2;
				x20_16 = t2;
				x20_24 = t3;
				x20_28 = t3;
				x21 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x22 = 0u32;
				let mut t122 = t120;
				loop {
					let t123 = splat(if x22 < 64u32 { u32::MAX } else { 0 });
					t122 = t122 & t123;
					if !any(&t122) { break; }
					let mut t124 = Z2;
					let t125 = splat(2u32);
					let t126 = ceq_r(x3, t125);
					let mut t127 = Z2;
					let t128 = t122 & t126;
					let t129 = t122 & !t126;
					if any(&t128) {
						let t130 = ix_on(t128, t0);
						let t131 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t130, 56);
						let t132 = splat(24u32);
						let t133 = x8 + t132;
						let t134 = splat(x22);
						let t135 = t133 + t134;
						let t136: R<2> = lo(t135);
						let t137 = t131 + cat_w(t136, Z2);
						let t138 = lda_u8(t137, t128);
						t127 = bsl_r(t128, t138, t127);
					}
					{
						let t139 = splat(x22);
						t127 = bsl_r(t129, t139, t127);
					}
					x23 = t127;
					let t140 = ix_on(t122, t0);
					let t141 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t140, 56);
					let t142 = cge_r(x23, t141);
					let t143: R<2> = lo(x23);
					let t144 = shrv64(x2, t143);
					let t145 = splat(1u32);
					let t146 = lo(t144) & t145;
					let t147 = ne64(cat_w(t146, Z2), splat64(0u64));
					let t148 = t142 | t147;
					let t149 = t122 & !t148;
					let mut t150: R<2> = t148;
					if any(&t149) {
						let t151 = ibe32150a698959e2(l, lid0, t149, x0, x1b, x1i, x23);
						let t152 = !t151;
						t150 = bsl_r(t149, t152, t150);
					}
					let t153 = t122 & t150;
					if any(&t153) {
						t124 = t124 | t153;
					}
					let t154: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t122[r], live[r]), t124[r])));
					if any(&t154) {
						let t155 = i97a6a96c36fc9dee(l, lid0, t154, x0, x1b, x1i, x23, x2);
						let t156 = iota(0u32);
						let t157 = ix_on(t154, t156);
						let t158 = ld_u32((t155.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t157, 32);
						let t159 = ceq_r(t158, t3);
						let t160 = t154 & t159;
						{
							let t161 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							res = bsl_r(t160, t161, res);
							live = live & !t160;
						}
						let t162: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t154[r], live[r]), t124[r])));
						if any(&t162) {
							let t163 = i1f159347d21fb71c(l, lid0, t162, x0, x1b, x1i, x23, x2, &mut x25);
							x26 = cne_r(t163, t3);
							let t164 = ceq_r(x19, t121);
							let mut t165 = Z2;
							let t166 = t162 & t164;
							let t167 = t162 & !t164;
							{
								let t168 = splat(1i32 as u32);
								t165 = bsl_r(t166, t168, t165);
							}
							if any(&t167) {
								let t169 = cne_r(x3, t145);
								let mut t170 = Z2;
								let t171 = t167 & t169;
								let t172 = t167 & !t169;
								{
									let t173 = splat(0i32 as u32);
									t170 = bsl_r(t171, t173, t170);
								}
								if any(&t172) {
									let t174 = !x21;
									let t175 = x26 & t174;
									let t176 = t172 & !t175;
									let mut t177: R<2> = t175;
									if any(&t176) {
										let t178: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x26[r])));
										let t179: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x21[r])));
										let t180 = ceq_r(t178, t179);
										let t181 = t176 & t180;
										let mut t182: R<2> = t180;
										if any(&t181) {
											let t183: R<4>;
											let t184 = bits(&t181);
											if t184.count_ones() <= 2 {
												let mut t185 = [0u32; 16];
												let mut t186 = t184;
												while t186 != 0 {
													let j = t186.trailing_zeros() as usize;
													t186 &= t186 - 1;
													let t187: *const u8 = ((t155.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
													let t188 = i0f346e06f7b28e1a(l, lid0, splat(u32::MAX), t187);
													let t189: u64 = t188;
													t185[j] = t189 as u32;
													t185[8 + j] = (t189 >> 32) as u32;
												}
												t183 = regs4(t185);
											} else {
												t183 = i0521a93081ec90bc(l, lid0, t181, t155.as_ptr() as *const u8, 0u32);
											}
											let mut t190 = [[0u8; 32]; 8];
											let t191 = words4(x20_0);
											let t192 = words4(x20_8);
											let t193 = words4(x20_16);
											let t194 = words2(x20_24);
											let t195 = words2(x20_28);
											for j in 0..8 { (t190[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t191[8 + j] as u64) << 32 | t191[j] as u64); (t190[j].as_mut_ptr().add(8) as *mut u64).write_unaligned((t192[8 + j] as u64) << 32 | t192[j] as u64); (t190[j].as_mut_ptr().add(16) as *mut u64).write_unaligned((t193[8 + j] as u64) << 32 | t193[j] as u64); (t190[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t194[j]); (t190[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t195[j]); }
											let t196: R<4>;
											let t197 = bits(&t181);
											if t197.count_ones() <= 2 {
												let mut t198 = [0u32; 16];
												let mut t199 = t197;
												while t199 != 0 {
													let j = t199.trailing_zeros() as usize;
													t199 &= t199 - 1;
													let t200: *const u8 = ((t190.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
													let t201 = i0f346e06f7b28e1a(l, lid0, splat(u32::MAX), t200);
													let t202: u64 = t201;
													t198[j] = t202 as u32;
													t198[8 + j] = (t202 >> 32) as u32;
												}
												t196 = regs4(t198);
											} else {
												t196 = i0521a93081ec90bc(l, lid0, t181, t190.as_ptr() as *const u8, 0u32);
											}
											let t203 = lt64(t183, t196);
											t182 = bsl_r(t181, t203, t182);
										}
										t177 = bsl_r(t176, t182, t177);
									}
									let t204: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t177[r])));
									t170 = bsl_r(t172, t204, t170);
								}
								t165 = bsl_r(t167, t170, t165);
							}
							x27 = tst_r(t165, t165);
							let t205 = t162 & x27;
							if any(&t205) {
								x19 = bsl_r(t205, x23, x19);
								let t206 = ix_on(t205, t156);
								let t207 = ld_u64((t155.as_ptr() as *const u8) as *const u8, t206, 32);
								x20_0 = bsl_w(t205, t207, x20_0);
								let t208 = ix_on(t205, t156);
								let t209 = ld_u64((t155.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t208, 32);
								x20_8 = bsl_w(t205, t209, x20_8);
								let t210 = ix_on(t205, t156);
								let t211 = ld_u64((t155.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t210, 32);
								x20_16 = bsl_w(t205, t211, x20_16);
								let t212 = ix_on(t205, t156);
								let t213 = ld_u32((t155.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t212, 32);
								x20_24 = bsl_r(t205, t213, x20_24);
								let t214 = ix_on(t205, t156);
								let t215 = ld_u32((t155.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t214, 32);
								x20_28 = bsl_r(t205, t215, x20_28);
								x21 = bsl_r(t205, x26, x21);
							}
						}
					}
					let t216 = t122 & live;
					let t217 = x22;
					x22 = x22.wrapping_add(1u32);
					t122 = t122 & live;
				}
				let t218: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t120[r], live[r]), t31[r])));
				if any(&t218) {
					let t219 = ceq_r(x19, t121);
					let t220 = t218 & t219;
					{
						let t221 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t220, t221, res);
						live = live & !t220;
					}
					let t222: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t218[r], live[r]), t31[r])));
					if any(&t222) {
						let mut t223 = [[0u8; 32]; 8];
						let t224 = words4(x20_0);
						let t225 = words4(x20_8);
						let t226 = words4(x20_16);
						let t227 = words2(x20_24);
						let t228 = words2(x20_28);
						for j in 0..8 { (t223[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t224[8 + j] as u64) << 32 | t224[j] as u64); (t223[j].as_mut_ptr().add(8) as *mut u64).write_unaligned((t225[8 + j] as u64) << 32 | t225[j] as u64); (t223[j].as_mut_ptr().add(16) as *mut u64).write_unaligned((t226[8 + j] as u64) << 32 | t226[j] as u64); (t223[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t227[j]); (t223[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t228[j]); }
						let t229: R<4>;
						let t230 = bits(&t222);
						if t230.count_ones() <= 2 {
							let mut t231 = [0u32; 16];
							let mut t232 = t230;
							while t232 != 0 {
								let j = t232.trailing_zeros() as usize;
								t232 &= t232 - 1;
								let t233: *const u8 = ((t223.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
								let t234 = i0f346e06f7b28e1a(l, lid0, splat(u32::MAX), t233);
								let t235: u64 = t234;
								t231[j] = t235 as u32;
								t231[8 + j] = (t235 >> 32) as u32;
							}
							t229 = regs4(t231);
						} else {
							t229 = i0521a93081ec90bc(l, lid0, t222, t223.as_ptr() as *const u8, 0u32);
						}
						let t236: R<4>;
						let t237 = bits(&t222);
						if t237.count_ones() <= 2 {
							let t238 = words4(x10);
							let t239 = words4(t229);
							let mut t240 = [0u32; 16];
							let mut t241 = t237;
							while t241 != 0 {
								let j = t241.trailing_zeros() as usize;
								t241 &= t241 - 1;
								let t242 = i99c9379ce0cd9f77(l, lid0, splat(u32::MAX), (t238[8 + j] as u64) << 32 | t238[j] as u64, (t239[8 + j] as u64) << 32 | t239[j] as u64);
								let t243: u64 = t242;
								t240[j] = t243 as u32;
								t240[8 + j] = (t243 >> 32) as u32;
							}
							t236 = regs4(t240);
						} else {
							t236 = i616d0a8b86b7a04e(l, lid0, t222, x10, t229);
						}
						let t244: R<4>;
						let t245 = bits(&t222);
						if t245.count_ones() <= 2 {
							let t246 = words4(x9);
							let t247 = words4(t236);
							let mut t248 = [0u32; 16];
							let mut t249 = t245;
							while t249 != 0 {
								let j = t249.trailing_zeros() as usize;
								t249 &= t249 - 1;
								let t250 = i3945503ec1602e5e(l, lid0, splat(u32::MAX), (t246[8 + j] as u64) << 32 | t246[j] as u64, (t247[8 + j] as u64) << 32 | t247[j] as u64);
								let t251: u64 = t250;
								t248[j] = t251 as u32;
								t248[8 + j] = (t251 >> 32) as u32;
							}
							t244 = regs4(t248);
						} else {
							t244 = i439aef31cc1a78b9(l, lid0, t222, x9, t236);
						}
						x9 = bsl_w(t222, t244, x9);
						let t252: R<4>;
						let t253 = bits(&t222);
						if t253.count_ones() <= 2 {
							let t254 = words4(x10);
							let t255 = words4(x20_8);
							let mut t256 = [0u32; 16];
							let mut t257 = t253;
							while t257 != 0 {
								let j = t257.trailing_zeros() as usize;
								t257 &= t257 - 1;
								let t258 = i99c9379ce0cd9f77(l, lid0, splat(u32::MAX), (t254[8 + j] as u64) << 32 | t254[j] as u64, (t255[8 + j] as u64) << 32 | t255[j] as u64);
								let t259: u64 = t258;
								t256[j] = t259 as u32;
								t256[8 + j] = (t259 >> 32) as u32;
							}
							t252 = regs4(t256);
						} else {
							t252 = i616d0a8b86b7a04e(l, lid0, t222, x10, x20_8);
						}
						x10 = bsl_w(t222, t252, x10);
						if x6 {
							let t260: R<2> = R(core::array::from_fn(|r| vandq_u32(x20_24[r], vdupq_n_u32(255))));
							let t261 = splat(88u32);
							let t262 = x8 + t261;
							let t263 = t262 + x19;
							let t264 = words2(t263);
							stj_u8(t222, t260, |j| (x5 as *mut u8).add(t264[j] as usize * 1));
							let t265 = lt64(splat64(4294967295u64), x20_16);
							let mut t266 = Z2;
							let t267 = t222 & t265;
							let t268 = t222 & !t265;
							{
								t266 = bsl_r(t267, t121, t266);
							}
							{
								let t269: R<2> = lo(x20_16);
								t266 = bsl_r(t268, t269, t266);
							}
							let t270 = splat(152u32);
							let t271 = x8 + t270;
							let t272 = splat(4u32);
							let t273 = t272 * x19;
							let t274 = t271 + t273;
							let t275 = words2(t274);
							stj_u32(t222, t266, |j| (x5 as *mut u8).add(t275[j] as usize * 1));
							let t276: R<2> = R(core::array::from_fn(|r| vandq_u32(x19[r], vdupq_n_u32(255))));
							let t277 = splat(24u32);
							let t278 = x8 + t277;
							let t279 = t278 + x12;
							let t280 = words2(t279);
							stj_u8(t222, t276, |j| (x5 as *mut u8).add(t280[j] as usize * 1));
						}
						let t281: R<2> = lo(x19);
						let t282 = shlv64(splat64(1u64), t281);
						let t283 = x11 | t282;
						x11 = bsl_w(t222, t283, x11);
						let t284: R<2> = lo(x19);
						let t285 = shlv64(splat64(1u64), t284);
						let t286 = x2 | t285;
						x2 = bsl_w(t222, t286, x2);
						let t287 = x12;
						x12 = x12 - t222;
					}
				}
			}
		}
		t29 = t29 & live;
	}
	if any(&live) {
		if x6 {
			x28 = bsl_r(live, x12, x28);
			x29 = 0u32;
			loop {
				if !(x29 < 64u32) { break; }
				let t288 = shr64(x11, (x29 as u64) as u32);
				let t289 = splat(1u32);
				let t290 = lo(t288) & t289;
				let t291 = eq64(cat_w(t290, Z2), splat64(0u64));
				let t292 = live & t291;
				{
					let t293 = splat(24u32);
					let t294 = x8 + t293;
					let t295 = t294 + x28;
					let t296 = splat((x29 as u8) as u32);
					let t297 = words2(t295);
					stj_u8(t292, t296, |j| (x5 as *mut u8).add(t297[j] as usize * 1));
					let t298 = x28;
					x28 = x28 - t292;
				}
				let t299 = x29;
				x29 = x29.wrapping_add(1u32);
			}
		}
		let t300 = shr64(x9, 16u64 as u32);
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0] = bsl_w(live, t300, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
		(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(live, x12, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
		let t301 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t301, res);
		live = live & !live;
	}
	res
}

/// `packed_get`.
pub(super) unsafe fn ia385fc427766afcc(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x6 = Z2;
	let [mut x3, mut x4, mut x5, mut x7] = [Z4; 4];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x3 = i22ce7e368ed25e52(l, lid0, live, x0, x2);
	let t0 = addrs_w(x3, live);
	let t1 = x3 + splat64(4u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(4u64 as u64 as usize));
	let t3 = ldj_u32(|j| (t2[j] as *const u8) as *const u8);
	let t4 = Z2;
	let t5 = ceq_r(t3, t4);
	let t6 = t5 & live;
	if any(&t6) {
		res = i8c6329187d1b822f(l, lid0, live, x3, x1);
		return res;
	}
	let t7 = i22ce7e368ed25e52(l, lid0, live, x0, t4);
	x4 = i8c6329187d1b822f(l, lid0, live, t7, x1);
	let t8 = x3 + splat64(8u64);
	let t9: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x5 = ib2eedb7de6deb8a6(l, lid0, live, t8, x1);
	let t10 = x3 + splat64(0u64);
	let t11: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(0u64 as u64 as usize));
	x6 = ldj_u32(|j| (t11[j] as *const u8) as *const u8);
	let t12 = ceq_r(x6, t4);
	let t13 = t12 & live;
	if any(&t13) {
		res = x5 + x4;
		return res;
	}
	let t14 = x3 + splat64(72u64);
	let t15: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(72u64 as u64 as usize));
	let t16 = ib2eedb7de6deb8a6(l, lid0, live, t14, x1);
	let t17: R<2> = lo(x6);
	let t18 = shlv64(splat64(1i64 as u64), t17);
	let t19 = t18 - splat64(1i64 as u64);
	let t20 = x4 & t19;
	x7 = t16 + t20;
	let t21: R<2> = lo(x6);
	let t22 = sarv64(x4, t21);
	let t23 = x5 + t22;
	let t24: R<2> = lo(x6);
	let t25 = shlv64(t23, t24);
	res = t25 | x7;
	return res;
}

/// `blob_find`.
pub(super) unsafe fn ia3dc214a11c1333e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: &mut [R<4>; 4], x3: &mut [R<2>; 3]) -> R<2> {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = i83a36e73de56c0f6(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	x5 = i840139ea1bf638e4(l, lid0, live, t1.as_ptr() as *const u8, 0u32);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4 = cne_r(x5, t3);
		t2 = t2 & t4;
		if !any(&t2) { break; }
		let mut t5 = Z2;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t6 = t2;
		loop {
			let t7: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[r])));
			t6 = t6 & t7;
			if !any(&t6) { break; }
			let t8 = splat(x7);
			let t9 = ia4c7ba2e38eb0621(l, lid0, t6, x0, x1, x5, t8);
			let t10 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t11 = eq64(t9, (*x2)[t10]);
			x6 = bsl_r(t6, t11, x6);
			let t12 = t6 & live;
			let t13 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t14 = !x6;
		let t15 = t2 & t14;
		if any(&t15) {
			t5 = t5 | t15;
		}
		let t16: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t2[r], live[r]), t5[r])));
		if any(&t16) {
			let t17 = splat(4u32);
			let t18 = ia4c7ba2e38eb0621(l, lid0, t16, x0, x1, x5, t17);
			let t19: R<2> = lo(t18);
			(*x3)[0] = bsl_r(t16, t19, (*x3)[0]);
			let t20 = splat(5u32);
			let t21 = ia4c7ba2e38eb0621(l, lid0, t16, x0, x1, x5, t20);
			let t22: R<2> = lo(t21);
			(*x3)[1] = bsl_r(t16, t22, (*x3)[1]);
			let t23 = splat(6u32);
			let t24 = ia4c7ba2e38eb0621(l, lid0, t16, x0, x1, x5, t23);
			let t25: R<2> = lo(t24);
			(*x3)[2] = bsl_r(t16, t25, (*x3)[2]);
			let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t16, t26, res);
			live = live & !t16;
		}
		let t27 = t2 & live;
		let t28 = i840139ea1bf638e4(l, lid0, t27, t1.as_ptr() as *const u8, 0u32);
		x5 = bsl_r(t27, t28, x5);
		t2 = t2 & live;
	}
	if any(&live) {
		let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t29, res);
		live = live & !live;
	}
	res
}

/// `layer_entry`.
pub(super) unsafe fn ia40b53429d39a233(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 80);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 80);
	let t5 = splat(112u32);
	let t6 = i1c43e472eaa43ec5(l, lid0, live, t4, t5, 8u32);
	let t7: R<2> = lo(t6);
	let t8 = t2 + cat_w(t7, Z2);
	res = t8 + splat64(x1.wrapping_mul(120u32) as u64);
	return res;
}

/// `cache_slots_at`.
#[inline]
pub(super) unsafe fn ia472937c579aa773(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add(360usize) as *const u64).read_unaligned() as u32).wrapping_add(32u32);
	return res;
}

/// `ix_ordered`.
pub(super) unsafe fn ia47522eff0b360e3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = id4a696b29b2932fe(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = splat(4u32);
	let t2 = t0 + t1;
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x0 as *const u8, t3, 1);
	let t5 = Z2;
	res = cne_r(t4, t5);
	return res;
}

/// `ch_loc_fcol`.
#[inline]
pub(super) unsafe fn ia483ae27748a776f(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(255u32);
	res = x0 & t0;
	return res;
}

/// `k0_places`.
#[inline]
pub(super) unsafe fn ia4ac07dfdbc72a06(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 400u32.wrapping_add(4u32.wrapping_mul(x0.wrapping_add(1u32)));
	return res;
}

/// `sk_group_steps`.
pub(super) unsafe fn ia4c3a1814736d2f9(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: *const u8, x3: u32, mut x4: R<2>, x5: u32, x6: u32, arg8: *const u8) -> R<2> {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x8, mut x11, mut x13, mut x12_0, mut x14_0, mut x12_4, mut x14_4] = [Z2; 7];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0 = Z2;
	x8 = t0;
	x9 = 0u32;
	loop {
		if !(x9 < x1) { break; }
		x10 = x5.wrapping_add(x9);
		let t1 = iota(x10);
		let t2 = splat(x1);
		let t3 = clt_r(t1, t2);
		let mut t4 = Z2;
		let t5 = !t3;
		if any(&t3) {
			let mut t6: R<2>;
			if all(&t3) {
				let t7 = (x0 as *const u32).add(x10 as usize);
				t6 = R([vld1q_u32(t7.add(0)), vld1q_u32(t7.add(4))]);
			} else {
				let t8 = ix_on(t3, t1);
				let t9 = x0 as *const u32;
				let mut t10 = Z2;
				let t11 = words2(t8);
				t10 = ldj_u32(|j| t9.add(t11[j] as usize) as *const u8);
				t6 = t10;
			}
			t4 = bsl_r(t3, t6, t4);
		}
		{
			t4 = bsl_r(t5, t0, t4);
		}
		x11 = t4;
		let t12 = cne_r(x11, t0);
		let mut t13 = Z2;
		let t14 = !t12;
		{
			let t15 = iota(x10.wrapping_add(1u32));
			t13 = bsl_r(t12, t15, t13);
		}
		{
			t13 = bsl_r(t14, t0, t13);
		}
		let t16 = i0b37bc2e7fa0b135(l, lid0, t13, x5, x6, arg8);
		let t17 = iota(0u32);
		x12_0 = ld_u32((t16.as_ptr() as *const u8) as *const u8, t17, 8);
		x12_4 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(4) as *const u8, t17, 8);
		let t18 = cne_r(x12_0, t0);
		let mut t19 = Z2;
		let t20 = !t18;
		{
			let t21 = splat(1u32);
			let t22 = x12_0 - t21;
			t19 = bsl_r(t18, t22, t19);
		}
		{
			t19 = bsl_r(t20, x8, t19);
		}
		x13 = t19;
		let t23 = cne_r(x11, t0);
		let mut t24 = Z2;
		let t25 = !t23;
		if any(&t23) {
			let t26 = t1 - x13;
			let t27: R<2>;
			let t28 = bits(&t23);
			if t28.count_ones() <= 2 {
				let t29 = words2(t26);
				let mut t30 = [0u32; 8];
				let mut t31 = t28;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), (t29[j] as usize).wrapping_mul(1) as u64);
					t30[j] = t32;
				}
				t27 = regs2(t30);
			} else {
				let t33 = cat_w(lo(t26), Z2);
				t27 = iccde66a80b979156(l, lid0, t23, t33);
			}
			let t34: R<2>;
			let t35 = bits(&t23);
			if t35.count_ones() <= 2 {
				let t36 = words2(x11);
				let mut t37 = [0u32; 8];
				let mut t38 = t35;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), (t36[j] as usize).wrapping_mul(1) as u64);
					t37[j] = t39;
				}
				t34 = regs2(t37);
			} else {
				let t40 = cat_w(lo(x11), Z2);
				t34 = iccde66a80b979156(l, lid0, t23, t40);
			}
			let t41 = t27 + t34;
			t24 = bsl_r(t23, t41, t24);
		}
		{
			t24 = bsl_r(t25, t0, t24);
		}
		let t42 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t24, x5, x6, arg8);
		x14_0 = ld_u32((t42.as_ptr() as *const u8) as *const u8, t17, 8);
		x14_4 = ld_u32((t42.as_ptr() as *const u8).wrapping_add(4) as *const u8, t17, 8);
		let t43 = cne_r(x11, t0);
		let t44: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x2 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t43[r])));
		{
			let t45 = splat(x3);
			let t46 = t45 + x4;
			let t47 = t46 + x14_0;
			let t48 = t1 - x13;
			let t49: R<2>;
			let t50 = bits(&t44);
			if t50.count_ones() <= 2 {
				let t51 = words2(t47);
				let t52 = words2(t48);
				let mut t53 = [0u32; 8];
				let mut t54 = t50;
				while t54 != 0 {
					let j = t54.trailing_zeros() as usize;
					t54 &= t54 - 1;
					let t55 = ic5de1b2bef998174(l, lid0, x2, t51[j], (t52[j] as usize).wrapping_mul(1) as u64);
					t53[j] = t55;
				}
				t49 = regs2(t53);
			} else {
				let t56 = cat_w(lo(t48), Z2);
				t49 = i6bfa34284e90deaa(l, lid0, t44, x2, t47, t56);
			}
			let t57: R<2>;
			let t58 = bits(&t44);
			if t58.count_ones() <= 2 {
				let t59 = words2(t49);
				let t60 = words2(x11);
				let mut t61 = [0u32; 8];
				let mut t62 = t58;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63 = ic5de1b2bef998174(l, lid0, x2, t59[j], (t60[j] as usize).wrapping_mul(1) as u64);
					t61[j] = t63;
				}
				t57 = regs2(t61);
			} else {
				let t64 = cat_w(lo(x11), Z2);
				t57 = i6bfa34284e90deaa(l, lid0, t44, x2, t49, t64);
			}
		}
		x4 = x4 + x14_4;
		let t65 = cne_r(x12_4, t0);
		if any(&t65) {
			let t66 = splat(1u32);
			x8 = x12_4 - t66;
		}
		x9 = x9.wrapping_add(x6);
	}
	res = x4;
	return res;
}

/// `state_get`.
#[inline]
pub(super) unsafe fn ia4c7ba2e38eb0621(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i38679ee84258c964(l, lid0, live, x0, x1, x2);
	let t1 = ief9a5e5d927dcf60(l, lid0, live, x0, t0);
	res = i28cd41d04e698da9(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `consolidate_pscan_items_inner`.
pub(super) unsafe fn ia4f9064cac07406c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i202a31c412207ae6(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i202a31c412207ae6(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `clif_f16_side`.
pub(super) unsafe fn ia506212ae8d56a3e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: u32, x3: R<2>) -> R<4> {
	let mut x16: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x24, mut x25, mut x26] = [Z2; 18];
	let [mut x17, mut x20, mut x21, mut x22] = [Z4; 4];
	let mut live = k;
	let mut res = Z4;
	let t0 = 44u32.wrapping_add(4u32.wrapping_mul(x2));
	x4 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), t0);
	let t1 = 60u32.wrapping_add(4u32.wrapping_mul(x2));
	x5 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), t1);
	x6 = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t2 = splat(4u32);
	let t3 = x6 * t2;
	let t4 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), x5, t3, 4u32);
	x7 = lo(t4);
	let t5 = x6 * t2;
	let t6 = t5 + t2;
	let t7 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), x5, t6, 4u32);
	x8 = lo(t7);
	let t8 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), 4u32);
	let t9 = splat(255u32);
	let t10 = t8 + t9;
	x9 = R(core::array::from_fn(|r| vshlq_u32(t10[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t11 = x6 * t2;
	let t12 = x9 - t11;
	x10 = if09668606600aa7b(l, lid0, live, t2, t12);
	let t13: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t14 = splat(3u32);
	x11 = t13 & t14;
	let t15 = Z2;
	let t16 = ceq_r(x11, t15);
	let mut t17 = Z2;
	let t18 = live & t16;
	let t19 = live & !t16;
	{
		t17 = bsl_r(t18, t15, t17);
	}
	if any(&t19) {
		let t20 = splat(1u32);
		let t21 = x11 - t20;
		let t22 = splat(2u32);
		let t23 = t22 * t21;
		let t24 = x7 + t23;
		let t25: R<2>;
		let t26 = bits(&t19);
		if t26.count_ones() <= 2 {
			let t27 = words2(t24);
			let t28 = words2(x8);
			let mut t29 = [0u32; 8];
			let mut t30 = t26;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = i27dadecff22edf84(l, lid0, splat(u32::MAX), t27[j], t28[j]);
				t29[j] = t31;
			}
			t25 = regs2(t29);
		} else {
			t25 = if09668606600aa7b(l, lid0, t19, t24, x8);
		}
		let t32 = i7156d73922a7b8ca(l, lid0, t19, x0, &mut (*x1), x4, t25, 2u32);
		let t33: R<2> = lo(t32);
		t17 = bsl_r(t19, t33, t17);
	}
	x12 = t17;
	let t34 = splat(2u32);
	let t35 = t34 * x11;
	let t36 = x7 + t35;
	let t37 = if09668606600aa7b(l, lid0, live, t36, x8);
	let t38 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), x4, t37, 2u32);
	x13 = lo(t38);
	let t39 = t34 * x10;
	x14 = x7 + t39;
	x15 = x3 & t9;
	x16 = 9259542123273814144u64;
	let t40: R<2> = lo(x15);
	x17 = cat_w(t40, Z2) * splat64(72340172838076673u64);
	x18 = x12;
	x19 = x12;
	let mut t41 = live;
	loop {
		let t42 = clt_r(x19, x13);
		t41 = t41 & t42;
		if !any(&t41) { break; }
		let t43 = x14 + x19;
		let t44: R<2>;
		let t45 = bits(&t41);
		if t45.count_ones() <= 2 {
			let t46 = words2(t43);
			let t47 = words2(x8);
			let mut t48 = [0u32; 8];
			let mut t49 = t45;
			while t49 != 0 {
				let j = t49.trailing_zeros() as usize;
				t49 &= t49 - 1;
				let t50 = i27dadecff22edf84(l, lid0, splat(u32::MAX), t46[j], t47[j]);
				t48[j] = t50;
			}
			t44 = regs2(t48);
		} else {
			t44 = if09668606600aa7b(l, lid0, t41, t43, x8);
		}
		x20 = i7156d73922a7b8ca(l, lid0, t41, x0, &mut (*x1), x4, t44, 8u32);
		let t51 = x20 | splat64(x16);
		let t52 = x17 & splat64(!x16);
		x21 = t51 - t52;
		let t53: R<4> = R(core::array::from_fn(|r| vmvnq_u32(x20[r])));
		let t54 = t53 & x17;
		let t55 = x20 ^ x17;
		let t56 = !t55;
		let t57 = !x21;
		let t58 = t56 & t57;
		let t59 = t54 | t58;
		x22 = splat64(x16) & t59;
		x23 = x13 - x19;
		let t60 = splat(8u32);
		let t61 = cge_r(x23, t60);
		let mut t62 = Z4;
		let t63 = t41 & t61;
		let t64 = t41 & !t61;
		{
			t62 = bsl_w(t63, x22, t62);
		}
		{
			let t65 = t60 * x23;
			let t66: R<2> = lo(t65);
			let t67 = shlv64(splat64(1u64), t66);
			let t68 = t67 - splat64(1u64);
			let t69 = x22 & t68;
			t62 = bsl_w(t64, t69, t62);
		}
		let t70: R<2>;
		let t71 = bits(&t41);
		if t71.count_ones() <= 2 {
			let t72 = words4(t62);
			let mut t73 = [0u32; 8];
			let mut t74 = t71;
			while t74 != 0 {
				let j = t74.trailing_zeros() as usize;
				t74 &= t74 - 1;
				let t75 = i91cfb0dcbc0b2d23(l, lid0, splat(u32::MAX), (t72[8 + j] as u64) << 32 | t72[j] as u64);
				t73[j] = t75;
			}
			t70 = regs2(t73);
		} else {
			t70 = i4b09f1674e15d1ae(l, lid0, t41, t62);
		}
		let t76 = x18 + t70;
		x18 = bsl_r(t41, t76, x18);
		let t77 = t41 & live;
		x19 = x19 + t60;
	}
	x12 = x18;
	let t78 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), 16u32);
	let t79: R<2> = R(core::array::from_fn(|r| vshlq_u32(t78[r], vnegq_s32(vdupq_n_s32(((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) & 31) as i32)))));
	let t80 = splat(15u32);
	x24 = t79 & t80;
	let t81 = splat(1u32);
	let t82 = x10 - t81;
	let t83 = t34 * t82;
	let t84 = x7 + t83;
	let t85 = if09668606600aa7b(l, lid0, live, t84, x8);
	let t86 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), x4, t85, 2u32);
	x25 = lo(t86);
	let t87 = x14 + x25;
	let t88 = x12 * x24;
	let t89 = t87 + t88;
	x26 = if09668606600aa7b(l, lid0, live, t89, x8);
	let t90 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), x4, x26, 8u32);
	let t91 = icaf6156530ff21ea(l, lid0, live, x24);
	res = t90 & t91;
	return res;
}

/// `clif_f16_start`.
#[inline]
pub(super) unsafe fn ia509dae4e5390207(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i9fa008b4f0859a74(l, lid0, live, x0, x1, x2);
	let t1: u32 = (x1.wrapping_add((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	let t2 = splat(t1);
	res = if09668606600aa7b(l, lid0, live, t0, t2);
	return res;
}

/// `wv_same`.
pub(super) unsafe fn ia50ac5de61692620(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<2>, x8: R<2>, x9: R<2>, x10: R<2>, x11: u32, x12: u32) -> R<2> {
	let mut x15: u32 = 0;
	let [mut x13, mut x14] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = Z2;
	let t2 = i3440cf059c1b5924(l, lid0, live, t0, x10, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x6 as *const u8, t3, 1);
	let t5 = splat64(x1 as usize as u64);
	let t6 = splat(x11);
	x13 = i72803df6c5acb82f(l, lid0, live, t5, t4, t6);
	let t7 = i7c63572b443c778e(l, lid0, live, x1, x4, x6, x10, x11, x12);
	let t8 = ceq_r(t7, x9);
	let t9 = live & t8;
	let mut t10: R<2> = t8;
	if any(&t9) {
		let t11: R<2>;
		let t12 = bits(&t9);
		if t12.count_ones() <= 2 {
			let t13 = words2(x13);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x1, t13[j]);
				t14[j] = t16;
			}
			t11 = regs2(t14);
		} else {
			let t17 = splat64(x1 as usize as u64);
			t11 = icbe997ebadc373c4(l, lid0, t9, t17, x13);
		}
		let t18: R<2>;
		let t19 = bits(&t9);
		if t19.count_ones() <= 2 {
			let t20 = words2(x8);
			let mut t21 = [0u32; 8];
			let mut t22 = t19;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x1, t20[j]);
				t21[j] = t23;
			}
			t18 = regs2(t21);
		} else {
			let t24 = splat64(x1 as usize as u64);
			t18 = icbe997ebadc373c4(l, lid0, t9, t24, x8);
		}
		let t25 = ceq_r(t11, t18);
		t10 = bsl_r(t9, t25, t10);
	}
	x14 = t10;
	x15 = 0u32;
	let mut t26 = live;
	loop {
		let t27: R<2>;
		let t28 = bits(&t26);
		if t28.count_ones() <= 2 {
			let t29 = words2(x8);
			let mut t30 = [0u32; 8];
			let mut t31 = t28;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x1, t29[j]);
				t30[j] = t32;
			}
			t27 = regs2(t30);
		} else {
			let t33 = splat64(x1 as usize as u64);
			t27 = icbe997ebadc373c4(l, lid0, t26, t33, x8);
		}
		let t34 = splat(x15);
		let t35 = clt_r(t34, t27);
		let t36 = t35 & x14;
		t26 = t26 & t36;
		if !any(&t26) { break; }
		let t37 = i9d66d8b18bf48ee3(l, lid0, t26, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x15);
		let t38 = i9d66d8b18bf48ee3(l, lid0, t26, arg0, x1, x2, x3, x4, x5, x6, x10, x13, x15);
		let t39 = eq64(t37, t38);
		x14 = bsl_r(t26, t39, x14);
		let t40 = t26 & live;
		let t41 = x15;
		x15 = x15.wrapping_add(1u32);
	}
	res = x14;
	return res;
}

/// `consolidate_encsum_items_inner`.
pub(super) unsafe fn ia50b7d5cf19b662e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iee6b86e364718b53(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iee6b86e364718b53(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `rl_col`.
pub(super) unsafe fn ia512dc333bf3c837(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i4e5e03d51a50f3d7(l, lid0, live, x0, x1, 5u32);
	if ((t0) != (1u32)) {
		res = x2;
		return res;
	}
	let t1: u32;
	if ((x2) == (0u32)) {
		t1 = 0u32;
	} else {
		let t2: u32;
		if ((x2) == (1u32)) {
			t2 = 1u32;
		} else {
			t2 = 4294967295u32;
		}
		t1 = t2;
	}
	res = t1;
	return res;
}

/// `consolidate_digests_inner`.
pub(super) unsafe fn ia513324bcca4fef5(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = i2d77f76d95ae4c9c(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = iota(0u32);
	let t18 = ld_u32((t15.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t17, 40);
	let t19 = ia57580007c500a69(l, lid0, splat(u32::MAX), t16, t18);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = i85c279888c4e1613(l, lid0, splat(u32::MAX), t19.as_ptr() as *const u8, 0u32);
	let t22 = i7ecc7e43b0d5e686(l, lid0, splat(u32::MAX), t20, t15.as_ptr() as *const u8, 0u32, t21);
	i8bd42ea3748d04fa(l, lid0, t15.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `wv_value`.
pub(super) unsafe fn ia519125b93980335(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<4>, x3: *const u8, x4: R<2>, x5: R<2>) -> R<4> {
	let [mut x6, mut x7, mut x8, mut x9] = [Z2; 4];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(255u32);
	x6 = x5 & t0;
	let t1: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	x7 = t1 & t0;
	let t2: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	x8 = t2 & t0;
	let t3 = ceq_r(x7, t0);
	let t4 = live & t3;
	{
		res = bsl_w(t4, x2, res);
		live = live & !t4;
	}
	if any(&live) {
		let t5 = splat(6u32);
		let t6 = ceq_r(x7, t5);
		let t7 = ceq_r(x6, t0);
		let t8 = t6 | t7;
		let mut t9 = Z2;
		let t10 = live & t8;
		let t11 = live & !t8;
		{
			let t12 = Z2;
			t9 = bsl_r(t10, t12, t9);
		}
		if any(&t11) {
			let t13 = splat(4u32);
			let t14 = t13 + x6;
			let t15: R<2>;
			let t16 = bits(&t11);
			if t16.count_ones() <= 2 {
				let t17 = words2(x4);
				let t18 = words2(t14);
				let mut t19 = [0u32; 8];
				let mut t20 = t16;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					let t21 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x3, t17[j], t18[j]);
					t19[j] = t21;
				}
				t15 = regs2(t19);
			} else {
				let t22 = splat64(x3 as usize as u64);
				t15 = i3440cf059c1b5924(l, lid0, t11, t22, x4, t14);
			}
			let t23 = ix_on(t11, t15);
			let t24 = ld_u32(x3 as *const u8, t23, 1);
			t9 = bsl_r(t11, t24, t9);
		}
		x9 = t9;
		let t25: R<4>;
		let t26 = bits(&live);
		if t26.count_ones() <= 2 {
			let t27 = words4(x1);
			let t28 = words4(x2);
			let t29 = words2(x7);
			let t30 = words2(x9);
			let t31 = words2(x8);
			let mut t32 = [0u32; 16];
			let mut t33 = t26;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = ib4fd1cc397b0ff6f(l, lid0, splat(u32::MAX), x0, ((t27[8 + j] as u64) << 32 | t27[j] as u64) as usize as *const u8, ((t28[8 + j] as u64) << 32 | t28[j] as u64) as i64, t29[j], t30[j], t31[j]);
				t32[j] = vgetq_lane_u32::<0>(t34[0]);
				t32[8 + j] = vgetq_lane_u32::<0>(t34[2]);
			}
			t25 = regs4(t32);
		} else {
			t25 = i1ac3ad522856c133(l, lid0, live, x0, x1, x2, x7, x9, x8);
		}
		res = bsl_w(live, t25, res);
		live = live & !live;
	}
	res
}

/// `consolidate_encruns_items_n`.
pub(super) unsafe fn ia51f9b9dc17e53ad(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_80: u32 = 0;
	let mut x9_88: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i967e50dd4d3dab34(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
	let t5 = i2fe4c665d2f99699(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_80 = (t5.as_ptr().wrapping_add(80) as *const u32).read_unaligned();
	x9_88 = (t5.as_ptr().wrapping_add(88) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		let t8: u32;
		if ((x9_88) > (1u32)) {
			t8 = x9_88;
		} else {
			t8 = 1u32;
		}
		t7 = x9_80.wrapping_mul(t8);
	}
	res = t7;
	return res;
}

/// `rel_create`.
pub(super) unsafe fn ia5437d59422c5b55(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, arg5: *const u8, x2: u32, x3: &mut [R<2>; 16], x4: u32, x5: u32, x6: u32) -> R<2> {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x8, mut x10] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x7 = 256u32.wrapping_add(x4.wrapping_add(1u32).wrapping_mul(776u32));
	x8 = i8eac44cf4742a1ab(l, lid0, live, arg5, x2, x7, 64u32);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x8, t0);
	let t2 = live & t1;
	{
		res = bsl_r(t2, t0, res);
		live = live & !t2;
	}
	if any(&live) {
		x9 = 0u32;
		loop {
			if !(x9 < x7) { break; }
			let t3 = splat(x9);
			let t4 = x8 + t3;
			let t5 = splat64(0u64);
			let t6 = words2(t4);
			stj_u64(live, t5, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
			x9 = x9.wrapping_add(8u32);
		}
		let t7 = Z2;
		let t8 = x8 + t7;
		let t9 = splat(x4);
		let t10 = words2(t8);
		stj_u32(live, t9, |j| (x0 as *mut u8).add(t10[j] as usize * 1));
		let t11 = splat(208u32);
		let t12 = x8 + t11;
		let t13 = words2(t12);
		stj_u32(live, t0, |j| (x0 as *mut u8).add(t13[j] as usize * 1));
		let t14: u32;
		if ((x5) == (4294967295u32)) {
			t14 = 0u32;
		} else {
			t14 = x5;
		}
		let t15 = splat((t14 as u16) as u32);
		let t16 = words2(x8);
		stj_u16(live, t15, |j| (x0.wrapping_add(16u64 as usize) as *mut u8).add(t16[j] as usize * 1));
		let t17: u32;
		if ((x5) == (4294967295u32)) {
			t17 = 0u32;
		} else {
			t17 = 1u32;
		}
		let t18 = splat(32u32);
		let t19 = x8 + t18;
		let t20 = splat(t17);
		let t21 = words2(t19);
		stj_u32(live, t20, |j| (x0 as *mut u8).add(t21[j] as usize * 1));
		let t22 = splat(40u32);
		let t23 = x8 + t22;
		let t24 = splat(256u32);
		let t25 = x8 + t24;
		let t26: R<2>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let mut t28 = [0u32; 8];
			let mut t29 = t27;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i423a09ceaa830246(l, lid0, splat(u32::MAX), x6);
				t28[j] = t30;
			}
			t26 = regs2(t28);
		} else {
			let t31 = i423a09ceaa830246(l, lid0, live, x6);
			t26 = splat(t31);
		}
		i24194648bf26ce5b(l, lid0, live, x0, t23, t25, &mut (*x3), x4, t26);
		x10 = t7;
		x10 = splat(4u32);
		let t32 = splat(72u32);
		let t33 = x8 + t32;
		let t34 = x8 + t24;
		let t35 = splat(x4.wrapping_mul(776u32));
		let t36 = t34 + t35;
		let t37 = splat(6u32);
		i65137e85482f52db(l, lid0, live, x0, t33, t36, &mut x10, 1u32, t37);
		res = bsl_r(live, x8, res);
		live = live & !live;
	}
	res
}

/// `text_unicode`.
pub(super) unsafe fn ia54a9013a1cc19ff(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 32);
	let t3 = clt_r(x2, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 32);
	let t6: R<2> = lo(x2);
	let t7 = t5 + cat_w(t6, Z2);
	let t8 = lda_u8(t7, live);
	let t9 = splat(123i32 as u32);
	let t10 = ceq_r(t8, t9);
	let t11 = t3 & t10;
	let t12 = live & t11;
	if any(&t12) {
		let t13 = splat(1u32);
		let t14 = x2 + t13;
		x3 = bsl_r(t12, t14, x3);
		x4 = bsl_r(t12, x3, x4);
		let mut t15 = t12;
		loop {
			let t16 = bits(&t15);
			if t16.count_ones() <= 2 {
				let mut t17 = t16;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = words2(x4);
					let mut x4_j: u32 = t18[j];
					loop {
						let mut t19: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(32)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t19 {
							t19 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(32)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t19 { break; }
						let t20 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t21 = words2(x4);
					t21[j] = x4_j as u32;
					x4 = regs2(t21);
				}
				break;
			}
			let t22 = ix_on(t15, t0);
			let t23 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t22, 32);
			let t24 = clt_r(x4, t23);
			let t25 = ix_on(t15, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 32);
			let t27: R<2> = lo(x4);
			let t28 = t26 + cat_w(t27, Z2);
			let t29 = lda_u8(t28, t15);
			let t30 = splat(125i32 as u32);
			let t31 = cne_r(t29, t30);
			let t32 = t24 & t31;
			t15 = t15 & t32;
			if !any(&t15) { break; }
			let t33 = t15 & live;
			let t34 = x4;
			x4 = x4 - t33;
		}
		let t35 = ix_on(t12, t0);
		let t36 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t35, 32);
		let t37 = clt_r(x4, t36);
		let mut t38 = Z2;
		let t39 = t12 & t37;
		let t40 = t12 & !t37;
		{
			let t41 = x4 + t13;
			t38 = bsl_r(t39, t41, t38);
		}
		{
			t38 = bsl_r(t40, x4, t38);
		}
		x5 = bsl_r(t12, t38, x5);
	}
	let t42 = live & !t11;
	if any(&t42) {
		x3 = bsl_r(t42, x2, x3);
		let t43 = ix_on(t42, t0);
		let t44 = ld_u64(x0b as *const u8, t43, 32);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t45, 32);
		let t47: R<2>;
		let t48 = bits(&t42);
		if t48.count_ones() <= 2 {
			let t49 = words4(t44);
			let t50 = words2(x2);
			let t51 = words2(t46);
			let mut t52 = [0u32; 8];
			let mut t53 = t48;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				let t54 = i4d6d972c4caa7c28(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j], 4u32);
				t52[j] = t54;
			}
			t47 = regs2(t52);
		} else {
			t47 = ia06205cb649db67e(l, lid0, t42, t44, x2, t46, 4u32);
		}
		x5 = bsl_r(t42, t47, x5);
		x4 = bsl_r(t42, t47, x4);
		let t55 = splat(4294967295u32);
		let t56 = ceq_r(x4, t55);
		let t57 = t42 & t56;
		{
			res = bsl_r(t57, t55, res);
			live = live & !t57;
		}
	}
	if any(&live) {
		let t58 = ix_on(live, t0);
		let t59 = ld_u64(x0b as *const u8, t58, 32);
		let t60: R<2>;
		let t61 = bits(&live);
		if t61.count_ones() <= 2 {
			let t62 = words4(t59);
			let t63 = words2(x3);
			let t64 = words2(x4);
			let mut t65 = [0u32; 8];
			let mut t66 = t61;
			while t66 != 0 {
				let j = t66.trailing_zeros() as usize;
				t66 &= t66 - 1;
				let t67 = i9a2495a57453add1(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t64[j]);
				t65[j] = t67;
			}
			t60 = regs2(t65);
		} else {
			t60 = i3e28a35b8784092f(l, lid0, live, t59, x3, x4);
		}
		x6 = t60;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t68 = splat(4294967295u32);
		let t69 = ceq_r(x6, t68);
		let t70 = live & t69;
		{
			res = bsl_r(t70, t68, res);
			live = live & !t70;
		}
		if any(&live) {
			let t71 = splat(55296u32);
			let t72 = cge_r(x6, t71);
			let t73 = splat(56320u32);
			let t74 = clt_r(x6, t73);
			let t75 = t72 & t74;
			let t76 = splat(1u32);
			let t77 = x5 + t76;
			let t78 = ix_on(live, t0);
			let t79 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t78, 32);
			let t80 = clt_r(t77, t79);
			let t81 = t75 & t80;
			let t82 = ix_on(live, t0);
			let t83 = ld_u64(x0b as *const u8, t82, 32);
			let t84: R<2> = lo(x5);
			let t85 = t83 + cat_w(t84, Z2);
			let t86 = lda_u8(t85, live);
			let t87 = splat(92i32 as u32);
			let t88 = ceq_r(t86, t87);
			let t89 = t81 & t88;
			let t90 = ix_on(live, t0);
			let t91 = ld_u64(x0b as *const u8, t90, 32);
			let t92 = x5 + t76;
			let t93: R<2> = lo(t92);
			let t94 = t91 + cat_w(t93, Z2);
			let t95 = lda_u8(t94, live);
			let t96 = splat(117i32 as u32);
			let t97 = ceq_r(t95, t96);
			let t98 = t89 & t97;
			let t99 = live & t98;
			if any(&t99) {
				let t100 = ix_on(t99, t0);
				let t101 = ld_u64(x0b as *const u8, t100, 32);
				let t102 = splat(2u32);
				let t103 = x5 + t102;
				let t104 = ix_on(t99, t0);
				let t105 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t104, 32);
				let t106: R<2>;
				let t107 = bits(&t99);
				if t107.count_ones() <= 2 {
					let t108 = words4(t101);
					let t109 = words2(t103);
					let t110 = words2(t105);
					let mut t111 = [0u32; 8];
					let mut t112 = t107;
					while t112 != 0 {
						let j = t112.trailing_zeros() as usize;
						t112 &= t112 - 1;
						let t113 = i4d6d972c4caa7c28(l, lid0, splat(u32::MAX), ((t108[8 + j] as u64) << 32 | t108[j] as u64) as usize as *const u8, t109[j], t110[j], 4u32);
						t111[j] = t113;
					}
					t106 = regs2(t111);
				} else {
					t106 = ia06205cb649db67e(l, lid0, t99, t101, t103, t105, 4u32);
				}
				x7 = t106;
				let t114 = ceq_r(x7, t68);
				let mut t115 = Z2;
				let t116 = t99 & t114;
				let t117 = t99 & !t114;
				{
					t115 = bsl_r(t116, t68, t115);
				}
				if any(&t117) {
					let t118 = ix_on(t117, t0);
					let t119 = ld_u64(x0b as *const u8, t118, 32);
					let t120 = x5 + t102;
					let t121: R<2>;
					let t122 = bits(&t117);
					if t122.count_ones() <= 2 {
						let t123 = words4(t119);
						let t124 = words2(t120);
						let t125 = words2(x7);
						let mut t126 = [0u32; 8];
						let mut t127 = t122;
						while t127 != 0 {
							let j = t127.trailing_zeros() as usize;
							t127 &= t127 - 1;
							let t128 = i9a2495a57453add1(l, lid0, splat(u32::MAX), ((t123[8 + j] as u64) << 32 | t123[j] as u64) as usize as *const u8, t124[j], t125[j]);
							t126[j] = t128;
						}
						t121 = regs2(t126);
					} else {
						t121 = i3e28a35b8784092f(l, lid0, t117, t119, t120, x7);
					}
					t115 = bsl_r(t117, t121, t115);
				}
				x8 = t115;
				let t129 = cge_r(x8, t73);
				let t130 = splat(57344u32);
				let t131 = clt_r(x8, t130);
				let t132 = t129 & t131;
				let t133 = t99 & t132;
				if any(&t133) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t133, x7, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
					let t134 = x6 - t71;
					let t135: R<2> = R(core::array::from_fn(|r| vshlq_u32(t134[r], vdupq_n_s32((10u32 & 31) as i32))));
					let t136 = splat(65536u32);
					let t137 = t136 + t135;
					let t138 = x8 - t73;
					let t139 = t137 + t138;
					res = bsl_r(t133, t139, res);
					live = live & !t133;
				}
			}
			if any(&live) {
				let t140: R<2>;
				let t141 = bits(&live);
				if t141.count_ones() <= 2 {
					let t142 = words2(x6);
					let mut t143 = [0u32; 8];
					let mut t144 = t141;
					while t144 != 0 {
						let j = t144.trailing_zeros() as usize;
						t144 &= t144 - 1;
						let t145 = i7a843731b7f7d17b(l, lid0, splat(u32::MAX), t142[j]);
						t143[j] = if t145 { u32::MAX } else { 0 };
					}
					t140 = regs2(t143);
				} else {
					t140 = i39de85c81bc55f60(l, lid0, live, x6);
				}
				let mut t146 = Z2;
				let t147 = live & t140;
				let t148 = live & !t140;
				{
					t146 = bsl_r(t147, x6, t146);
				}
				{
					t146 = bsl_r(t148, t68, t146);
				}
				res = bsl_r(live, t146, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn ia55bd3c1762dd6cb(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<2> {
	let [mut x3, mut x5, mut x6, mut x12] = [Z2; 4];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z4; 6];
	let mut live = k;
	let mut res = Z2;
	x3 = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))));
	x4 = ic227eeac31c379bc(l, lid0, live, x0, &mut (*x1), x3);
	let t0 = splat(8u32);
	x5 = x3 * t0;
	x6 = x2 - x5;
	let t1 = Z2;
	let t2 = ceq_r(x6, t1);
	let t3 = live & t2;
	{
		let t4: R<2> = lo(x4);
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = i34c2528f203ceb3f(l, lid0, live, x0, &mut (*x1), 1u32);
		let t6 = splat(1u32);
		let t7 = ceq_r(t5, t6);
		let t8 = live & t7;
		if any(&t8) {
			let t9: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
			let t10 = i27659de0b5698625(l, lid0, t8, x0, &mut (*x1), 2u32, t9);
			let t11 = splat(1023u32);
			let t12 = x5 & t11;
			x7 = i7156d73922a7b8ca(l, lid0, t8, x0, &mut (*x1), t10, t12, 8u32);
			let t13 = splat(7u32);
			let t14 = t13 - x6;
			let t15 = t14 * t0;
			let t16: R<2> = lo(t15);
			let t17 = shrv64(splat64(!0u64), t16);
			x8 = t17 & splat64(!255u64);
			x7 = x7 & x8;
			x9 = R(core::array::from_fn(|r| vmvnq_u32(x7[r])));
			let t18 = x9 & splat64(9187201950435737471u64);
			let t19 = t18 + splat64(9187201950435737471u64);
			let t20 = t19 | x9;
			let t21 = !t20;
			x10 = t21 & splat64(9259542123273814144u64);
			let t22 = x10 & x8;
			let t23 = eq64(t22, splat64(0u64));
			let t24 = t8 & t23;
			if any(&t24) {
				let t25 = x7 & splat64(71777214294589695u64);
				let t26 = shr64(x7, 8u64 as u32);
				let t27 = t26 & splat64(71777214294589695u64);
				let t28 = t25 + t27;
				x7 = bsl_w(t24, t28, x7);
				let t29 = x7 & splat64(281470681808895u64);
				let t30 = shr64(x7, 16u64 as u32);
				let t31 = t30 & splat64(281470681808895u64);
				let t32 = t29 + t31;
				x7 = bsl_w(t24, t32, x7);
				let t33 = splat(4294967295u32);
				let t34 = lo(x7) & t33;
				let t35 = shr64(x7, 32u64 as u32);
				let t36 = cat_w(t34, Z2) + t35;
				x7 = bsl_w(t24, t36, x7);
				let t37 = x4 + x7;
				let t38: R<2> = lo(t37);
				res = bsl_r(t24, t38, res);
				live = live & !t24;
			}
		}
		if any(&live) {
			x11 = x4;
			x12 = x5 + t6;
			let mut t39 = live;
			loop {
				let t40 = cle_r(x12, x2);
				t39 = t39 & t40;
				if !any(&t39) { break; }
				let t41 = ia743c294800091de(l, lid0, t39, x0, &mut (*x1), 1u32, x12);
				let t42 = x11 + t41;
				x11 = bsl_w(t39, t42, x11);
				let t43 = t39 & live;
				let t44 = x12 + t6;
				let t45 = x12;
				x12 = t44;
			}
			let t46: R<2> = lo(x11);
			res = bsl_r(live, t46, res);
			live = live & !live;
		}
	}
	res
}

/// `clif_f16_end_stated`.
#[inline]
pub(super) unsafe fn ia56642b7aee7f135(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ia179677e1ebaf64a(l, lid0, live, x0, x1, x2);
	let t1 = i3450803694a4acbb(l, lid0, live, x0, x1, x2);
	res = t0 + t1;
	return res;
}

/// `chains_count_inner`.
pub(super) unsafe fn ia56f7d77d43a51ed(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_add(1u32).wrapping_mul(16u32).wrapping_add(1200u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(16u32))));
		let t12 = cat_w(lo(t11), Z2);
		let t13 = i232d6db3e563b71e(l, lid0, live, arg5, 10u32, t12);
		let t14 = !t13;
		let t15 = live & t14;
		{
			live = live & !t15;
		}
		if any(&live) {
			let t16 = iad38485758c57298(l, lid0, live, arg0, arg2);
			let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia5f570dbbd360e15(l, lid0, live, t16.as_ptr(), t17, x10);
		}
	}
}

/// `work_of`.
pub(super) unsafe fn ia57580007c500a69(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> [[u8; 64]; 8] {
	let mut x2_0: *const u8 = core::ptr::null();
	let [mut x3, mut x2_8, mut x2_12, mut x2_16, mut x2_20, mut x2_24, mut x2_28, mut x2_32, mut x2_36, mut x2_40, mut x2_44, mut x2_48, mut x2_52, mut x2_56, mut x2_60] = [Z2; 15];
	let mut live = k;
	let mut res: [[u8; 64]; 8] = [[0u8; 64]; 8];
	if !any(&live) { return res; }
	let t0 = id485d043f084d5f2(l, lid0, live, 560u32);
	x2_0 = x0.wrapping_add((t0 as u64) as usize);
	x2_8 = x1;
	let t1 = splat(64u32);
	let t2 = x1 + t1;
	let t3 = splat(1u32);
	let t4 = t2 - t3;
	x2_12 = R(core::array::from_fn(|r| vshlq_u32(t4[r], vdupq_n_s32(-6))));
	x3 = t1;
	x2_16 = x3;
	let t5 = splat(4u32);
	let t6 = t5 * x1;
	let t7 = x3 + t6;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t7);
	x2_20 = x3;
	let t8 = t5 * x1;
	let t9 = x3 + t8;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t9);
	x2_24 = x3;
	let t10 = t5 * x1;
	let t11 = x3 + t10;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t11);
	x2_28 = x3;
	let t12 = x2_12 + t3;
	let t13 = t5 * t12;
	let t14 = x3 + t13;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t14);
	x2_32 = x3;
	let t15 = x2_12 + t3;
	let t16 = t5 * t15;
	let t17 = x3 + t16;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t17);
	x2_36 = x3;
	let t18 = t5 * x1;
	let t19 = x3 + t18;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t19);
	x2_40 = x3;
	let t20 = t5 * x1;
	let t21 = x3 + t20;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t21);
	x2_44 = x3;
	let t22 = t5 * x1;
	let t23 = x3 + t22;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t23);
	x2_48 = x3;
	let t24 = x1 + t3;
	let t25 = t5 * t24;
	let t26 = x3 + t25;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t26);
	x2_52 = x3;
	let t27 = t5 * x1;
	let t28 = x3 + t27;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t28);
	x2_56 = x3;
	let t29 = x1 + t3;
	let t30 = t5 * t29;
	let t31 = x3 + t30;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t31);
	x2_60 = x3;
	let mut t32 = [[0u8; 64]; 8];
	let t33 = words2(x2_8);
	let t34 = words2(x2_12);
	let t35 = words2(x2_16);
	let t36 = words2(x2_20);
	let t37 = words2(x2_24);
	let t38 = words2(x2_28);
	let t39 = words2(x2_32);
	let t40 = words2(x2_36);
	let t41 = words2(x2_40);
	let t42 = words2(x2_44);
	let t43 = words2(x2_48);
	let t44 = words2(x2_52);
	let t45 = words2(x2_56);
	let t46 = words2(x2_60);
	for j in 0..8 { (t32[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x2_0); (t32[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t33[j]); (t32[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t34[j]); (t32[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t35[j]); (t32[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t36[j]); (t32[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t37[j]); (t32[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t38[j]); (t32[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t39[j]); (t32[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t40[j]); (t32[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t41[j]); (t32[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t42[j]); (t32[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t43[j]); (t32[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t44[j]); (t32[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t45[j]); (t32[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t46[j]); }
	for j in 0..8 { { res[j] = (((t32.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `ch_pattern_insert`.
pub(super) unsafe fn ia5b9de273040220f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) -> bool {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = i5ed37f2b5d2ace2c(l, lid0, live, x3, x4);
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

/// `st_neg`.
#[inline]
pub(super) unsafe fn ia5d73a627542e81d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned().wrapping_shr(16u32 as u32) & 1u32) != 0u32;
	return res;
}

/// `ch_measure`.
pub(super) unsafe fn ia5f570dbbd360e15(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x7: bool = false;
	let [mut x3, mut x6, mut x8, mut x9, mut x10, mut x11, mut x12, mut x15, mut x16, mut x17, mut x18, mut x19] = [Z2; 12];
	let [mut x4, mut x5, mut x13, mut x14] = [Z4; 4];
	let mut live = k;
	if !any(&live) { return; }
	x3 = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(16u32).wrapping_add(1200u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(16u32))));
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
		x6 = i5ca8f7f1b616a4a1(l, lid0, live, x0, x1, x4, x5);
		x7 = 1i32 != 0;
		x8 = t0;
		x9 = t0;
		x10 = t0;
		x11 = t0;
		x12 = t0;
		let t19 = splat64(0i64 as u64);
		x13 = t19;
		x14 = t19;
		x15 = ic5e006752864de91(l, lid0, live, x0, x4, x5, 1i32 != 0, t19, t19);
		let mut t20 = live;
		loop {
			let t21 = cne_r(x15, t13);
			t20 = t20 & t21;
			if !any(&t20) { break; }
			let mut t22 = Z2;
			x13 = i13051206617fb895(l, lid0, t20, x0, x15);
			x14 = i01879d3765351561(l, lid0, t20, x0, x15);
			x7 = 0i32 != 0;
			x16 = i0c81ca542bd82f83(l, lid0, t20, x0, x4, x5, x13, x14);
			let t23 = x8;
			x8 = x8 - t20;
			let t24 = x9 + x16;
			x9 = bsl_r(t20, t24, x9);
			let t25 = splat(16u32);
			let t26 = cgt_r(x16, t25);
			let t27 = ceq_r(x11, t0);
			let t28 = t26 & t27;
			let t29 = t20 & t28;
			{
				let t30 = splat(2u32);
				x11 = bsl_r(t29, t30, x11);
			}
			let t31 = splat(a2);
			let t32 = ib22974c45b223b2c(l, lid0, t20, t16, t31, x15, t2);
			let t33: R<4>;
			let t34 = bits(&t20);
			if t34.count_ones() <= 2 {
				let mut t35 = [0u32; 16];
				let mut t36 = t34;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 23u32);
					let t38: u64 = t37 as u64;
					t35[j] = t38 as u32;
					t35[8 + j] = (t38 >> 32) as u32;
				}
				t33 = regs4(t35);
			} else {
				let t39 = i2d811dd0d40d6ed8(l, lid0, t20, x1, 23u32);
				t33 = splat64(t39 as u64);
			}
			let t40 = eq64(t32, t33);
			let t41 = t20 & t40;
			if any(&t41) {
				t22 = t22 | t41;
			}
			let t42: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t20[r], live[r]), t22[r])));
			if any(&t42) {
				let t43 = x12;
				x12 = x12 - t42;
				let t44 = splat(5u32);
				let t45 = ib22974c45b223b2c(l, lid0, t42, t16, t31, x15, t44);
				let t46: R<2>;
				let t47 = bits(&t42);
				if t47.count_ones() <= 2 {
					let t48 = words4(t45);
					let t49 = words2(x16);
					let mut t50 = [0u32; 8];
					let mut t51 = t47;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), x1, ((t48[8 + j] as u64) << 32 | t48[j] as u64) as i64, t49[j]);
						t50[j] = t52;
					}
					t46 = regs2(t50);
				} else {
					let t53 = splat64(x1 as usize as u64);
					t46 = iec951196566f6949(l, lid0, t42, t53, t45, x16);
				}
				x17 = t46;
				let t54 = ceq_r(x17, t13);
				let t55 = t42 & t54;
				{
					let t56 = x10;
					x10 = x10 - t55;
				}
				let t57 = t42 & !t54;
				{
					let t58 = !x6;
					let t59 = splat(6u32);
					let t60 = cne_r(x17, t59);
					let t61 = t58 & t60;
					let t62 = ceq_r(x11, t0);
					let t63 = t61 & t62;
					let t64 = t57 & t63;
					{
						let t65 = splat(3u32);
						x11 = bsl_r(t64, t65, x11);
					}
				}
			}
			let t66 = t20 & live;
			let t67 = ic5e006752864de91(l, lid0, t66, x0, x4, x5, x7, x13, x14);
			x15 = bsl_r(t66, t67, x15);
		}
		let t68 = splat64(((-1i32) as i64) as u64);
		let t69 = splat64(((-1i32) as i64) as u64);
		x18 = i0c81ca542bd82f83(l, lid0, live, x0, x4, x5, t68, t69);
		let t70 = splat(64u32);
		let t71 = cgt_r(x8, t70);
		let t72 = live & t71;
		{
			x11 = bsl_r(t72, t18, x11);
		}
		let t73 = live & !t71;
		{
			let t74 = splat(16u32);
			let t75 = cgt_r(x18, t74);
			let t76 = ceq_r(x11, t0);
			let t77 = t75 & t76;
			let t78 = t73 & t77;
			{
				let t79 = splat(2u32);
				x11 = bsl_r(t78, t79, x11);
			}
		}
		let t80 = cne_r(x11, t0);
		let t81 = live & t80;
		if any(&t81) {
			let t82 = x3 + t8;
			let t83 = words2(t82);
			stj_u32(t81, x11, |j| (x1 as *mut u8).add(t83[j] as usize * 1));
			live = live & !t81;
		}
		if any(&live) {
			let mut t84 = Z2;
			let t85 = live & x6;
			let t86 = live & !x6;
			{
				t84 = bsl_r(t85, t0, t84);
			}
			{
				t84 = bsl_r(t86, t18, t84);
			}
			x19 = t84;
			let t87 = x8 + x19;
			let t88 = t87 + t18;
			let t89 = t5 * t88;
			let t90 = t8 + t89;
			let t91 = x9 + x18;
			let t92 = t2 * t91;
			let t93 = t90 + t92;
			let t94 = words2(x3);
			stj_u32(live, t93, |j| (x1 as *mut u8).add(t94[j] as usize * 1));
			let mut t95 = Z2;
			let t96 = live & x6;
			let t97 = live & !x6;
			{
				t95 = bsl_r(t96, t18, t95);
			}
			{
				let t98 = splat(2u32);
				let t99 = t98 + x12;
				t95 = bsl_r(t97, t99, t95);
			}
			let t100 = x3 + t2;
			let t101 = words2(t100);
			stj_u32(live, t95, |j| (x1 as *mut u8).add(t101[j] as usize * 1));
			let t102 = x8 + x19;
			let t103: R<2> = R(core::array::from_fn(|r| vshlq_u32(x10[r], vdupq_n_s32((16u32 & 31) as i32))));
			let t104 = t102 | t103;
			let t105 = x3 + t5;
			let t106 = words2(t105);
			stj_u32(live, t104, |j| (x1 as *mut u8).add(t106[j] as usize * 1));
		}
	}
}

/// `consolidate_encplan_items_n`.
pub(super) unsafe fn ia61986b628d5315f(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i967e50dd4d3dab34(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
	let t5 = i2fe4c665d2f99699(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		let t8: u32;
		if ((x9_100) != (0u32)) {
			t8 = 1u32;
		} else {
			t8 = 0u32;
		}
		t7 = t8;
	}
	res = t7;
	return res;
}

/// `plan_order_order_items_n`.
pub(super) unsafe fn ia624ded2ce07d113(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if (((x2.wrapping_add(72usize) as *const u64).read_unaligned()) != (0u64)) {
		let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		res = (t0.wrapping_add(320usize) as *const u32).read_unaligned();
		return res;
	}
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = (t1.wrapping_add(452usize) as *const u32).read_unaligned();
	return res;
}

/// `delta_stopped`.
#[inline]
pub(super) unsafe fn ia64281cdbdba3f28(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = (x0.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	if !t0 {
		t0 = (x0.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	}
	res = t0;
	return res;
}

/// `state_owner`.
pub(super) unsafe fn ia684d7ad60807054(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4_44, mut x4_48, mut x4_52] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = i65a42414a609f36e(l, lid0, t0, x0, x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t0, t4);
		x4_44 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44) as *const u8, t5, 80);
		let t6 = ix_on(t0, t4);
		x4_48 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48) as *const u8, t6, 80);
		let t7 = ix_on(t0, t4);
		x4_52 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52) as *const u8, t7, 80);
		let t8 = cge_r(x2, x4_44);
		let t9 = t0 & t8;
		{
			let t10 = clt_r(x2, x4_48);
			let mut t11 = Z2;
			let t12 = t9 & t10;
			let t13 = t9 & !t10;
			{
				t11 = bsl_r(t12, x3, t11);
			}
			{
				t11 = bsl_r(t13, t1, t11);
			}
			res = bsl_r(t9, t11, res);
			live = live & !t9;
		}
		let t14 = t0 & live;
		if any(&t14) {
			x3 = x4_52;
		}
		let t15 = t0 & live;
		t0 = t0 & live;
	}
	if any(&live) {
		let t16 = splat(4294967295u32);
		res = bsl_r(live, t16, res);
		live = live & !live;
	}
	res
}

/// `intern_hash_inner`.
pub(super) unsafe fn ia6a42b7efad94ce9(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x16: *const u8 = core::ptr::null();
	let [mut x14, mut x15] = [Z2; 2];
	let mut x17 = Z4;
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
		let t11 = id12e0f33fa70c5af(l, lid0, live, arg0, arg1, arg2);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ifcad5b58eb78c146(l, lid0, live, t12);
		let t14 = i67fda9d9118b5184(l, lid0, live, t11.as_ptr(), t0);
		let t15 = Z2;
		x14 = t15;
		x15 = t15;
		let t16 = iota(0u32);
		let t17 = ix_on(live, t16);
		let t18 = ld_u8((t14.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t17, 56);
		let t19 = tst_r(t18, t18);
		let t20 = live & t19;
		if any(&t20) {
			let t21: R<4>;
			let t22 = bits(&t20);
			if t22.count_ones() <= 2 {
				let mut t23 = [0u32; 16];
				let mut t24 = t22;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25: *const u8 = ((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
					let t26 = i4dba60c571212b6a(l, lid0, splat(u32::MAX), t25);
					t23[j] = vgetq_lane_u32::<0>(t26[0]);
					t23[8 + j] = vgetq_lane_u32::<0>(t26[2]);
				}
				t21 = regs4(t23);
			} else {
				t21 = if13bdf5cd46a871b(l, lid0, t20, t14.as_ptr() as *const u8, 0u32);
			}
			let t27: R<2>;
			let t28 = bits(&t20);
			if t28.count_ones() <= 2 {
				let t29 = words4(t21);
				let mut t30 = [0u32; 8];
				let mut t31 = t28;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32: *const u8 = ((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
					let t33 = i4b62cc365a9eee01(l, lid0, splat(u32::MAX), t13.as_ptr(), t32, (t29[8 + j] as u64) << 32 | t29[j] as u64);
					t30[j] = vgetq_lane_u32::<0>(t33[0]);
				}
				t27 = regs2(t30);
			} else {
				t27 = i3c61aab5cc6e7272(l, lid0, t20, t13.as_ptr(), t14.as_ptr() as *const u8, 0u32, t21);
			}
			x14 = bsl_r(t20, t27, x14);
			let t34 = splat(4294967295u32);
			let t35 = ceq_r(x14, t34);
			let t36 = t20 & t35;
			if any(&t36) {
				let t37 = ix_on(t36, t16);
				let t38 = ld_u8((t14.as_ptr() as *const u8).wrapping_add(49u64 as usize) as *const u8, t37, 56);
				let t39 = tst_r(t38, t38);
				let mut t40 = Z2;
				let t41 = t36 & t39;
				let t42 = t36 & !t39;
				{
					t40 = bsl_r(t41, t34, t40);
				}
				{
					let t43 = splat(4294967294u32);
					t40 = bsl_r(t42, t43, t40);
				}
				x14 = bsl_r(t36, t40, x14);
			}
		}
		let t44 = ix_on(live, t16);
		let t45 = ld_u8((t14.as_ptr() as *const u8).wrapping_add(50u64 as usize) as *const u8, t44, 56);
		let t46 = tst_r(t45, t45);
		let t47 = live & t46;
		if any(&t47) {
			let t48: R<4>;
			let t49 = bits(&t47);
			if t49.count_ones() <= 2 {
				let mut t50 = [0u32; 16];
				let mut t51 = t49;
				while t51 != 0 {
					let j = t51.trailing_zeros() as usize;
					t51 &= t51 - 1;
					let t52: *const u8 = ((t14.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
					let t53 = i4dba60c571212b6a(l, lid0, splat(u32::MAX), t52);
					t50[j] = vgetq_lane_u32::<0>(t53[0]);
					t50[8 + j] = vgetq_lane_u32::<0>(t53[2]);
				}
				t48 = regs4(t50);
			} else {
				t48 = if13bdf5cd46a871b(l, lid0, t47, (t14.as_ptr() as *const u8).wrapping_add(24u64 as usize), 0u32);
			}
			let t54: R<2>;
			let t55 = bits(&t47);
			if t55.count_ones() <= 2 {
				let t56 = words4(t48);
				let mut t57 = [0u32; 8];
				let mut t58 = t55;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					let t59: *const u8 = ((t14.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
					let t60 = i4b62cc365a9eee01(l, lid0, splat(u32::MAX), t13.as_ptr(), t59, (t56[8 + j] as u64) << 32 | t56[j] as u64);
					t57[j] = vgetq_lane_u32::<0>(t60[0]);
				}
				t54 = regs2(t57);
			} else {
				t54 = i3c61aab5cc6e7272(l, lid0, t47, t13.as_ptr(), (t14.as_ptr() as *const u8).wrapping_add(24u64 as usize), 0u32, t48);
			}
			x15 = bsl_r(t47, t54, x15);
			let t61 = splat(4294967295u32);
			let t62 = ceq_r(x15, t61);
			let t63 = t47 & t62;
			{
				x15 = bsl_r(t63, t61, x15);
			}
		}
		x16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t64 = splat64(t11.as_ptr() as usize as u64);
		x17 = icfb064eb423a1332(l, lid0, live, t64, t0);
		let t65 = cat_w(live, live);
		let t66 = x17 & t65;
		let t67 = splat64(x16 as usize as u64) + t66;
		sta_u32(t67, live, x14);
		let t68 = x17 + splat64(4u64);
		let t69 = cat_w(live, live);
		let t70 = t68 & t69;
		let t71 = splat64(x16 as usize as u64) + t70;
		sta_u32(t71, live, x15);
	}
}

/// `wv_run_bound`.
pub(super) unsafe fn ia6d3b6a1b5fd3a2a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x7] = [Z2; 4];
	let mut x6 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ie81b143e3568787d(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
	let t1 = live & t0;
	{
		let t2 = Z2;
		res = bsl_r(t1, t2, res);
		live = live & !t1;
	}
	if any(&live) {
		let t3 = Z2;
		x3 = t3;
		x4 = id5f4e78aff4733a4(l, lid0, live, x0b, x0i, x1, x2, &mut x3);
		x5 = t3;
		let t4 = splat(4294967295u32);
		let t5 = ceq_r(x4, t4);
		let t6 = live & t5;
		{
			res = bsl_r(t6, t3, res);
			live = live & !t6;
		}
		if any(&live) {
			let t7 = iota(x0i);
			let t8 = ix_on(live, t7);
			let t9 = ld_u64(x0b as *const u8, t8, 88);
			let t10: R<4>;
			let t11 = bits(&live);
			if t11.count_ones() <= 2 {
				let t12 = words4(t9);
				let t13 = words2(x2);
				let mut t14 = [0u32; 16];
				let mut t15 = t11;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t17 = i1ad727a5708afe63(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t16, t13[j]);
					let t18: u64 = t17 as usize as u64;
					t14[j] = t18 as u32;
					t14[8 + j] = (t18 >> 32) as u32;
				}
				t10 = regs4(t14);
			} else {
				t10 = ie66122626463e28e(l, lid0, live, t9, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x6 = t10;
			let t19 = addrs_w(x6, live);
			let t20 = ix_on(live, t7);
			let t21 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t20, 88);
			let t22: R<2> = lo(x4);
			let t23 = t21 + cat_w(t22, Z2);
			x7 = lda_u32(t23, live);
			let mut t24 = live;
			loop {
				let t25 = cne_r(x7, t3);
				t24 = t24 & t25;
				if !any(&t24) { break; }
				let t26 = splat(1u32);
				let t27 = x7 - t26;
				let t28 = ie761fd6def1dae0b(l, lid0, t24, x0b, x0i, x1, x6, t27);
				let t29 = t24 & t28;
				{
					let t30 = x5;
					x5 = x5 - t29;
				}
				let t31 = t24 & live;
				if any(&t31) {
					let t32 = ix_on(t31, t7);
					let t33 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t32, 88);
					let t34 = x7 - t26;
					let t35 = splat(4u32);
					let t36 = t35 * t34;
					let t37 = x3 + t36;
					let t38: R<2> = lo(t37);
					let t39 = t33 + cat_w(t38, Z2);
					x7 = lda_u32(t39, t31);
				}
			}
			res = bsl_r(live, x5, res);
			live = live & !live;
		}
	}
	res
}

/// `ukl_stc_window`.
pub(super) unsafe fn ia6dfdb76760e17b9(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, mut x2: R<4>, x3: u32) {
	let mut x6: u64 = 0;
	let [mut x5, mut x7] = [Z2; 2];
	let mut x4 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = cat_w(live, live);
	let t1 = x1 & t0;
	let t2 = splat64(x0 as usize as u64) + t1;
	let t3 = splat64(x0 as usize as u64) + x1;
	let t4 = splat(7u32);
	let t5 = lo(t3) & t4;
	let t6: R<2> = lo(t5);
	x4 = t2 - cat_w(t6, Z2);
	let t7 = addrs_w(x4, live);
	let t8 = splat64(x0 as usize as u64) + x1;
	let t9 = lo(t8) & t4;
	let t10 = splat(8u32);
	x5 = t9 * t10;
	x6 = i344bf3fe82f86c8c(l, lid0, live, x3);
	x2 = x2 & splat64(x6);
	let t11 = ldj_u64(|j| (t7[j] as *const u8) as *const u8);
	let t12: R<2> = lo(x5);
	let t13 = shlv64(splat64(x6), t12);
	let t14 = !t13;
	let t15 = t11 & t14;
	let t16: R<2> = lo(x5);
	let t17 = shlv64(x2, t16);
	let t18 = t15 | t17;
	sta_u64(x4, live, t18);
	let t19 = Z2;
	let t20 = cne_r(x5, t19);
	let t21 = splat(x3);
	let t22 = x5 + t21;
	let t23 = splat(64u32);
	let t24 = cgt_r(t22, t23);
	let t25 = t20 & t24;
	let t26 = live & t25;
	{
		x7 = t23 - x5;
		let t27 = x4 + splat64(1u64.wrapping_mul(8u64));
		let t28: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		let t29 = ldj_u64(|j| (t28[j] as *const u8) as *const u8);
		let t30: R<2> = lo(x7);
		let t31 = shrv64(splat64(x6), t30);
		let t32 = !t31;
		let t33 = t29 & t32;
		let t34: R<2> = lo(x7);
		let t35 = shrv64(x2, t34);
		let t36 = t33 | t35;
		let t37 = x4 + splat64(1u64.wrapping_mul(8u64));
		let t38: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		sta_u64(t37, t26, t36);
	}
}

/// `rel_claim_rows`.
pub(super) unsafe fn ia6eaced31a0ae74d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, arg5: *const u8, x2: u32, x3: R<2>, x4: R<2>) -> R<2> {
	let mut x11: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x13, mut x14] = [Z2; 9];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	x5 = x3 + t0;
	let t1 = splat(8u32);
	let t2 = x5 + t1;
	let t3 = ix_on(live, t2);
	x6 = ld_u32(x0 as *const u8, t3, 1);
	let t4 = splat(20u32);
	let t5 = x5 + t4;
	let t6 = ix_on(live, t5);
	x7 = ld_u32(x0 as *const u8, t6, 1);
	let t7 = splat(24u32);
	let t8 = x5 + t7;
	let t9 = splat64(x0 as usize as u64);
	x8 = i1c43e472eaa43ec5(l, lid0, live, t9, t8, 8u32);
	let t10 = splat(12u32);
	let t11 = x5 + t10;
	let t12 = ix_on(live, t11);
	x9 = ld_u32(x0 as *const u8, t12, 1);
	let mut t13 = live;
	loop {
		let t14: R<4>;
		let t15 = bits(&t13);
		if t15.count_ones() <= 2 {
			let t16 = words2(x9);
			let t17 = words2(x6);
			let mut t18 = [0u32; 16];
			let mut t19 = t15;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = icf1c6ce9c599e276(l, lid0, splat(u32::MAX), t16[j], t17[j]);
				let t21: u64 = t20;
				t18[j] = t21 as u32;
				t18[8 + j] = (t21 >> 32) as u32;
			}
			t14 = regs4(t18);
		} else {
			t14 = ic32376666e416898(l, lid0, t13, x9, x6);
		}
		let t22: R<2> = lo(x4);
		let t23 = lt64(t14, cat_w(t22, Z2));
		t13 = t13 & t23;
		if !any(&t13) { break; }
		let t24: R<4>;
		let t25 = bits(&t13);
		if t25.count_ones() <= 2 {
			let t26 = words2(x9);
			let t27 = words2(x6);
			let mut t28 = [0u32; 16];
			let mut t29 = t25;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = iee58707c3c356a0e(l, lid0, splat(u32::MAX), t26[j], t27[j]);
				let t31: u64 = t30;
				t28[j] = t31 as u32;
				t28[8 + j] = (t31 >> 32) as u32;
			}
			t24 = regs4(t28);
		} else {
			t24 = i7854d5b16008f027(l, lid0, t13, x9, x6);
		}
		x10 = lo(t24);
		x11 = 0u32;
		let mut t32 = t13;
		loop {
			let t33 = splat(x11);
			let t34 = clt_r(t33, x7);
			t32 = t32 & t34;
			if !any(&t32) { break; }
			let t35 = splat(x11.wrapping_mul(776u32));
			x12 = x8 + t35;
			let t36 = Z2;
			let t37 = x12 + t36;
			let t38 = ix_on(t32, t37);
			let t39 = ld_u32(x0 as *const u8, t38, 1);
			x13 = x10 * t39;
			let t40 = splat(16384u32);
			let t41 = cge_r(x13, t40);
			let mut t42 = Z2;
			let t43 = t32 & t41;
			let t44 = t32 & !t41;
			{
				t42 = bsl_r(t43, t40, t42);
			}
			{
				let t45 = splat(64u32);
				t42 = bsl_r(t44, t45, t42);
			}
			x14 = i9768c76b245be2e4(l, lid0, t32, arg5, x2, x13, t42);
			let t46 = splat(4294967295u32);
			let t47 = ceq_r(x14, t46);
			let t48 = t32 & t47;
			{
				let t49 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t48, t49, res);
				live = live & !t48;
			}
			let t50 = t32 & live;
			if any(&t50) {
				let t51: R<2> = lo(x14);
				let t52: R<2> = lo(x12);
				let t53 = cat_w(t51, Z2) - cat_w(t52, Z2);
				let t54 = x12 + t1;
				let t55 = t1 * x9;
				let t56 = t54 + t55;
				let t57 = words2(t56);
				stj_u64(t50, t53, |j| (x0 as *mut u8).add(t57[j] as usize * 1));
			}
			let t58 = t32 & live;
			let t59 = x11;
			x11 = x11.wrapping_add(1u32);
			t32 = t32 & live;
		}
		let t60 = t13 & live;
		if any(&t60) {
			let t61 = splat(1u32);
			let t62 = x9 + t61;
			let t63 = x5 + t10;
			let t64 = words2(t63);
			stj_u32(t60, t62, |j| (x0 as *mut u8).add(t64[j] as usize * 1));
			let t65 = x9 + t61;
			let t66: R<4>;
			let t67 = bits(&t60);
			if t67.count_ones() <= 2 {
				let t68 = words2(t65);
				let t69 = words2(x6);
				let mut t70 = [0u32; 16];
				let mut t71 = t67;
				while t71 != 0 {
					let j = t71.trailing_zeros() as usize;
					t71 &= t71 - 1;
					let t72 = icf1c6ce9c599e276(l, lid0, splat(u32::MAX), t68[j], t69[j]);
					let t73: u64 = t72;
					t70[j] = t73 as u32;
					t70[8 + j] = (t73 >> 32) as u32;
				}
				t66 = regs4(t70);
			} else {
				t66 = ic32376666e416898(l, lid0, t60, t65, x6);
			}
			let t74: R<2> = lo(t66);
			let t75 = splat(4u32);
			let t76 = x5 + t75;
			let t77 = words2(t76);
			stj_u32(t60, t74, |j| (x0 as *mut u8).add(t77[j] as usize * 1));
		}
		let t78 = t13 & live;
		let t79 = splat(1u32);
		let t80 = x9 + t79;
		let t81 = x9;
		x9 = t80;
		t13 = t13 & live;
	}
	if any(&live) {
		let t82 = Z2;
		let t83 = x5 + t82;
		let t84 = ix_on(live, t83);
		let t85 = ld_u32(x0 as *const u8, t84, 1);
		let t86 = t85 + x4;
		let t87 = words2(t83);
		stj_u32(live, t86, |j| (x0 as *mut u8).add(t87[j] as usize * 1));
		let t88 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t88, res);
		live = live & !live;
	}
	res
}

/// `k0_is_statement`.
pub(super) unsafe fn ia6f2b339628e867c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1);
	let t1 = Z2;
	let t2 = cne_r(t0, t1);
	let t3 = live & t2;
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
				let t9 = ib8e24ae35c41914d(l, lid0, splat(u32::MAX), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1.wrapping_add(j as u32));
				t7[j] = vgetq_lane_u32::<0>(t9[0]);
			}
			t5 = regs2(t7);
		} else {
			let t10 = splat64((x0.wrapping_add(8usize) as *const *const u8).read_unaligned() as usize as u64);
			let t11 = splat64(x0.wrapping_add(32usize) as usize as u64);
			t5 = i1c8cc5d5b29e0c7f(l, lid0, t3, t10, t11, t0);
		}
		let t12 = ceq_r(t5, t1);
		t4 = bsl_r(t3, t12, t4);
	}
	let t13 = live & t4;
	let mut t14: R<2> = t4;
	if any(&t13) {
		let t15: R<2>;
		let t16 = bits(&t13);
		if t16.count_ones() <= 2 {
			let mut t17 = [0u32; 8];
			let mut t18 = t16;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i634a554b1170625f(l, lid0, splat(u32::MAX), x0, x1.wrapping_add(j as u32));
				t17[j] = vgetq_lane_u32::<0>(t19[0]);
			}
			t15 = regs2(t17);
		} else {
			let t20 = splat64(x0 as usize as u64);
			t15 = i221d7c11e4a5eef4(l, lid0, t13, t20, t0);
		}
		t14 = bsl_r(t13, t15, t14);
	}
	res = t14;
	return res;
}

/// `merge_enckeys_inner`.
pub(super) unsafe fn ia708a7ab6cc99eb8(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i2d77f76d95ae4c9c(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i7ecc7e43b0d5e686(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ieca51bb6970e45be(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		i917bab49f9923772(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `clif_f16_get`.
#[inline(never)]
pub(super) unsafe fn ia743c294800091de(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: u32, x3: R<2>) -> R<4> {
	let [mut x4, mut x5] = [Z2; 2];
	let [mut x6, mut x7] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	x4 = i34c2528f203ceb3f(l, lid0, live, x0, &mut (*x1), x2);
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t1 = 1u32.wrapping_add(x2);
	x5 = i27659de0b5698625(l, lid0, live, x0, &mut (*x1), t1, t0);
	x6 = icaf6156530ff21ea(l, lid0, live, x4);
	let t2 = splat(1023u32);
	let t3 = x3 & t2;
	let t4 = t3 * x4;
	let t5 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), x5, t4, 8u32);
	x7 = t5 & x6;
	let t6 = eq64(x7, x6);
	let mut t7 = Z4;
	let t8 = live & t6;
	let t9 = live & !t6;
	if any(&t8) {
		let t10 = x2.wrapping_add(1u32);
		let t11 = ia506212ae8d56a3e(l, lid0, t8, x0, &mut (*x1), t10, x3);
		t7 = bsl_w(t8, t11, t7);
	}
	{
		t7 = bsl_w(t9, x7, t7);
	}
	res = t7;
	return res;
}

/// `ch_loc_fcol`.
#[inline]
pub(super) unsafe fn ia7539ad540ac8326(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0 & 255u32;
	return res;
}

/// `sk_hash`.
#[inline]
pub(super) unsafe fn ia759442367c80db3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = i25de595641eb1ce0(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u32, x0);
	return res;
}

/// `src_get`.
pub(super) unsafe fn ia78280320ec4f4eb(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 304);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = live & t3;
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 304);
		let t7: R<4>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = words4(t6);
			let t10 = words2(x1);
			let t11 = words2(x2);
			let mut t12 = [0u32; 16];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t7 = regs4(t12);
		} else {
			t7 = i1c5ec8f209decd30(l, lid0, t4, t6, x1, x2);
		}
		res = bsl_w(t4, t7, res);
		live = live & !t4;
	}
	if any(&live) {
		let t16 = i5ad35f916d811bd9(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z4;
		let t18 = live & x4;
		let t19 = live & !x4;
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 304);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t22, 304);
			let t24 = ib22974c45b223b2c(l, lid0, t18, t21, t23, x3, x2);
			t17 = bsl_w(t18, t24, t17);
		}
		if any(&t19) {
			let t25 = id32b86ce211559fa(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = bsl_w(t19, t25, t17);
		}
		res = bsl_w(live, t17, res);
		live = live & !live;
	}
	res
}

/// `wv_up`.
#[inline]
pub(super) unsafe fn ia7a2c4b5a3498501(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(6u32);
	let t1 = ceq_r(x0, t0);
	let t2 = splat(7u32);
	let t3 = ceq_r(x0, t2);
	res = t1 | t3;
	return res;
}

/// `layer_part_of`.
pub(super) unsafe fn ia7d1c2351fb6f194(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: R<2>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x0i);
	let t1 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t0, 80);
	let t2 = splat(4294967295u32);
	let t3 = ceq_r(t1, t2);
	let mut t4 = Z4;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = splat64(0i64 as u64);
		t4 = bsl_w(t5, t7, t4);
	}
	if any(&t6) {
		let t8 = ix_on(t6, x0i);
		let t9 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t8, 80);
		let t10 = i86d79f21cbc1c474(l, lid0, t6, x0b, x0i, x1, t9);
		t4 = bsl_w(t6, t10, t4);
	}
	res = t4;
	return res;
}

/// `house_word`.
pub(super) unsafe fn ia800141171dd07c5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0: R<4>;
	if (40u32) == 8u32 && ((x1.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add((8u32).wrapping_mul(x2))) as u64) + 7 * ((40u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x0 as *const u8).add((x1.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(8u32.wrapping_mul(x2)) as usize) * 1);
		let t2 = vld2q_u32((t1 as *const u32).add(0));
		let t3 = vld2q_u32((t1 as *const u32).add(8));
		t0 = R([t2.0, t3.0, t2.1, t3.1]);
	} else {
		let mut t4 = Z4;
		if ((x1.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add((8u32).wrapping_mul(x2))) as u64) + 7 * ((40u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t5 = (x0 as *const u8).add((x1.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(8u32.wrapping_mul(x2)) as usize) * 1);
			let t6 = (40u32 as usize) * 1;
			t4 = ldj_u64(|j| t5.add(j * t6) as *const u8);
		} else {
			let t7: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(8u32.wrapping_mul(x2))), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(40u32))));
			let t8 = ix_on(live, t7);
			t4 = ld_u64(x0 as *const u8, t8, 1);
		}
		t0 = t4;
	}
	res = t0;
	return res;
}

/// `runs_set`.
#[inline]
pub(super) unsafe fn ia8276a87e970ddf6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: i64) {
	let mut x4: u64 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x4 = (x0.wrapping_add((472u32.wrapping_add(8u32.wrapping_mul(x2)) as u64) as usize) as *const u64).read_unaligned();
	if (((((x0.wrapping_add((((376u32).wrapping_add(x2)) as u64) as usize) as *const u8).read_unaligned()) as u32)) != (0u32)) {
		(x0.wrapping_add(x4.wrapping_add(8u32.wrapping_mul(x1) as u64) as usize) as *mut i64).write_unaligned(x3);
	} else {
		(x0.wrapping_add(x4.wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *mut i32).write_unaligned(x3 as i32);
	}
}

