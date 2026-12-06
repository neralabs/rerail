//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `k0_shape`.
pub(super) unsafe fn i613626b314dac26a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: &mut R<2>) -> R<2> {
	let [mut x4, mut x5, mut x6, mut x7, mut x9, mut x10, mut x13, mut x14, mut x15, mut x16, mut x17] = [Z2; 11];
	let [mut x8, mut x11, mut x12] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	x4 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x5 = ld_u32(x0b.wrapping_add(276u64 as usize) as *const u8, t2, 288);
	let mut t3 = live;
	let mut t4 = Z2;
	loop {
		let t5 = Z2;
		let t6 = cgt_r(x5, t5);
		t3 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t3[r], t4[r]), t6[r])));
		if !any(&t3) { break; }
		let mut t7 = Z2;
		let t8 = ix_on(t3, t1);
		let t9 = ld_u64(x0b.wrapping_add(264u64 as usize) as *const u8, t8, 288);
		let t10 = ix_on(t3, t1);
		let t11 = ld_u32(x0b.wrapping_add(272u64 as usize) as *const u8, t10, 288);
		let t12: R<2>;
		let t13 = bits(&t3);
		if t13.count_ones() <= 2 {
			let t14 = words2(t11);
			let mut t15 = [0u32; 8];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = i447ab9bd3e9051b0(l, lid0, splat(u32::MAX), t14[j]);
				t15[j] = t17;
			}
			t12 = regs2(t15);
		} else {
			t12 = icec6dbe57a59c12f(l, lid0, t3, t11);
		}
		let t18 = ix_on(t3, t1);
		let t19 = ld_u64(x0b.wrapping_add(264u64 as usize) as *const u8, t18, 288);
		let t20 = ix_on(t3, t1);
		let t21 = ld_u32(x0b.wrapping_add(272u64 as usize) as *const u8, t20, 288);
		let t22: R<2>;
		let t23 = bits(&t3);
		if t23.count_ones() <= 2 {
			let t24 = words4(t19);
			let t25 = words2(t21);
			let mut t26 = [0u32; 8];
			let mut t27 = t23;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = i73aee4535311dec9(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j]);
				t26[j] = t28;
			}
			t22 = regs2(t26);
		} else {
			t22 = i6020f57824623ad6(l, lid0, t3, t19, t21);
		}
		let t29 = splat(36u32);
		let t30 = t29 * t22;
		let t31 = t12 + t30;
		let t32 = splat(1u32);
		let t33 = x5 - t32;
		let t34 = splat(2u32);
		let t35 = t34 * t33;
		let t36 = t35 + t5;
		let t37 = splat(4u32);
		let t38 = t37 * t36;
		let t39 = t31 + t38;
		let t40: R<2> = lo(t39);
		let t41 = t9 + cat_w(t40, Z2);
		let t42 = lda_u32(t41, t3);
		let t43 = ix_on(t3, t1);
		let t44 = ld_u32(x0b.wrapping_add(280u64 as usize) as *const u8, t43, 288);
		let t45 = cne_r(t42, t44);
		let t46 = t3 & t45;
		if any(&t46) {
			t4 = t4 | t46;
		}
		let t47: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t3[r], live[r]), t4[r]), t7[r])));
		if any(&t47) {
			let t48 = ix_on(t47, t1);
			let t49 = ld_u64(x0b.wrapping_add(264u64 as usize) as *const u8, t48, 288);
			let t50 = ix_on(t47, t1);
			let t51 = ld_u32(x0b.wrapping_add(272u64 as usize) as *const u8, t50, 288);
			let t52: R<2>;
			let t53 = bits(&t47);
			if t53.count_ones() <= 2 {
				let t54 = words2(t51);
				let mut t55 = [0u32; 8];
				let mut t56 = t53;
				while t56 != 0 {
					let j = t56.trailing_zeros() as usize;
					t56 &= t56 - 1;
					let t57 = i447ab9bd3e9051b0(l, lid0, splat(u32::MAX), t54[j]);
					t55[j] = t57;
				}
				t52 = regs2(t55);
			} else {
				t52 = icec6dbe57a59c12f(l, lid0, t47, t51);
			}
			let t58 = ix_on(t47, t1);
			let t59 = ld_u64(x0b.wrapping_add(264u64 as usize) as *const u8, t58, 288);
			let t60 = ix_on(t47, t1);
			let t61 = ld_u32(x0b.wrapping_add(272u64 as usize) as *const u8, t60, 288);
			let t62: R<2>;
			let t63 = bits(&t47);
			if t63.count_ones() <= 2 {
				let t64 = words4(t59);
				let t65 = words2(t61);
				let mut t66 = [0u32; 8];
				let mut t67 = t63;
				while t67 != 0 {
					let j = t67.trailing_zeros() as usize;
					t67 &= t67 - 1;
					let t68 = i73aee4535311dec9(l, lid0, splat(u32::MAX), ((t64[8 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t65[j]);
					t66[j] = t68;
				}
				t62 = regs2(t66);
			} else {
				t62 = i6020f57824623ad6(l, lid0, t47, t59, t61);
			}
			let t69 = t29 * t62;
			let t70 = t52 + t69;
			let t71 = x5 - t32;
			let t72 = t34 * t71;
			let t73 = t72 + t32;
			let t74 = t37 * t73;
			let t75 = t70 + t74;
			let t76: R<2> = lo(t75);
			let t77 = t49 + cat_w(t76, Z2);
			x6 = lda_u32(t77, t47);
			let t78: R<2>;
			let t79 = bits(&t47);
			if t79.count_ones() <= 2 {
				let t80 = words2(x6);
				let mut t81 = [0u32; 8];
				let mut t82 = t79;
				while t82 != 0 {
					let j = t82.trailing_zeros() as usize;
					t82 &= t82 - 1;
					let t83 = ib2f6d02c137666d5(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t80[j]);
					t81[j] = vgetq_lane_u32::<0>(t83[0]);
				}
				t78 = regs2(t81);
			} else {
				t78 = if7d7c8c84c58cc3a(l, lid0, t47, x0b, x0i, x6);
			}
			let t84 = t47 & t78;
			if any(&t84) {
				t7 = t7 | t84;
			}
			let t85: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t47[r], live[r]), t4[r]), t7[r])));
			if any(&t85) {
				let t86: R<2>;
				let t87 = bits(&t85);
				if t87.count_ones() <= 2 {
					let t88 = words2(x6);
					let mut t89 = [0u32; 8];
					let mut t90 = t87;
					while t90 != 0 {
						let j = t90.trailing_zeros() as usize;
						t90 &= t90 - 1;
						let t91 = ie30197174507ac87(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t88[j]);
						t89[j] = vgetq_lane_u32::<0>(t91[0]);
					}
					t86 = regs2(t89);
				} else {
					let t92: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(288))));
					let t93: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(288))));
					let t94 = cat_w(lo(t92), lo(t93));
					let t95 = splat64(x0b as usize as u64) + t94;
					let t96 = cat_w(lo(t95), hi(t95));
					t86 = icd83627117990083(l, lid0, t85, t96, x6);
				}
				let t97 = splat(21u32);
				let t98 = ceq_r(t86, t97);
				let t99 = t85 & t98;
				{
					x4 = bsl_r(t99, x6, x4);
				}
				t4 = t4 | t85;
			}
		}
		let t100: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t4[r])));
		let t101 = x5;
		x5 = x5 + t100;
	}
	let t102 = ceq_r(x4, t0);
	let mut t103 = Z2;
	let t104 = live & t102;
	let t105 = live & !t102;
	{
		t103 = bsl_r(t104, t0, t103);
	}
	if any(&t105) {
		let t106: R<2>;
		let t107 = bits(&t105);
		if t107.count_ones() <= 2 {
			let t108 = words2(x4);
			let mut t109 = [0u32; 8];
			let mut t110 = t107;
			while t110 != 0 {
				let j = t110.trailing_zeros() as usize;
				t110 &= t110 - 1;
				let t111 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t108[j], 26u32);
				t109[j] = vgetq_lane_u32::<0>(t111[0]);
			}
			t106 = regs2(t109);
		} else {
			let t112: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(288))));
			let t113: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(288))));
			let t114 = cat_w(lo(t112), lo(t113));
			let t115 = splat64(x0b as usize as u64) + t114;
			let t116 = cat_w(lo(t115), hi(t115));
			t106 = i52a52a764aff6ca5(l, lid0, t105, t116, x4, 26u32);
		}
		t103 = bsl_r(t105, t106, t103);
	}
	x7 = t103;
	let t117 = ceq_r(x7, t0);
	let t118 = live & t117;
	if any(&t118) {
		let mut t119 = t118;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t119, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
			let t120 = splat(14u32);
			res = bsl_r(t119, t120, res);
			live = live & !t119;
			t119 = t119 & live;
			if any(&t119) {
				let t121 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t119 = t119 & t121;
			}
			if !any(&t119) { break; }
		}
	}
	if any(&live) {
		let mut t122 = live;
		loop {
			x9 = i73fa7489af46464e(l, lid0, t122, x0b, x0i, x7, &mut x8, &mut (*x3));
			let t123 = cne_r(x9, t0);
			let t124 = t122 & t123;
			{
				res = bsl_r(t124, x9, res);
				live = live & !t124;
			}
			t122 = t122 & live;
			if any(&t122) {
				let t125 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t122 = t122 & t125;
			}
			if !any(&t122) { break; }
		}
		if any(&live) {
			let t126 = Z2;
			x10 = t126;
			let t127 = splat64(0i64 as u64);
			x11 = t127;
			x12 = t127;
			let t128: R<2>;
			let t129 = bits(&live);
			if t129.count_ones() <= 2 {
				let t130 = words2(x2);
				let mut t131 = [0u32; 8];
				let mut t132 = t129;
				while t132 != 0 {
					let j = t132.trailing_zeros() as usize;
					t132 &= t132 - 1;
					let t133 = i8c3dee87bf7742df(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t130[j]);
					t131[j] = vgetq_lane_u32::<0>(t133[0]);
				}
				t128 = regs2(t131);
			} else {
				let t134: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(288))));
				let t135: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(288))));
				let t136 = cat_w(lo(t134), lo(t135));
				let t137 = splat64(x0b as usize as u64) + t136;
				let t138 = cat_w(lo(t137), hi(t137));
				t128 = iea4eee967b6b08c6(l, lid0, live, t138, x2);
			}
			x13 = t128;
			let mut t139 = live;
			loop {
				let t140 = cne_r(x13, t0);
				t139 = t139 & t140;
				if !any(&t139) { break; }
				let mut t141 = Z2;
				let t142: R<2>;
				let t143 = bits(&t139);
				if t143.count_ones() <= 2 {
					let t144 = words2(x13);
					let mut t145 = [0u32; 8];
					let mut t146 = t143;
					while t146 != 0 {
						let j = t146.trailing_zeros() as usize;
						t146 &= t146 - 1;
						let t147 = ide0b91f5240ed81a(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t144[j]);
						t145[j] = vgetq_lane_u32::<0>(t147[0]);
					}
					t142 = regs2(t145);
				} else {
					let t148: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(288))));
					let t149: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(288))));
					let t150 = cat_w(lo(t148), lo(t149));
					let t151 = splat64(x0b as usize as u64) + t150;
					let t152 = cat_w(lo(t151), hi(t151));
					t142 = i2ec516cdbf5d05e8(l, lid0, t139, t152, x13);
				}
				let t153 = !t142;
				let t154 = t139 & !t153;
				let mut t155: R<2> = t153;
				if any(&t154) {
					let t156: R<2>;
					let t157 = bits(&t154);
					if t157.count_ones() <= 2 {
						let t158 = words2(x13);
						let mut t159 = [0u32; 8];
						let mut t160 = t157;
						while t160 != 0 {
							let j = t160.trailing_zeros() as usize;
							t160 &= t160 - 1;
							let t161 = i7da9cde435c5ddae(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t158[j]);
							t159[j] = vgetq_lane_u32::<0>(t161[0]);
						}
						t156 = regs2(t159);
					} else {
						let t162: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(288))));
						let t163: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(288))));
						let t164 = cat_w(lo(t162), lo(t163));
						let t165 = splat64(x0b as usize as u64) + t164;
						let t166 = cat_w(lo(t165), hi(t165));
						t156 = ifba2ebb051417312(l, lid0, t154, t166, x13);
					}
					let t167 = splat(12u32);
					let t168 = cne_r(t156, t167);
					t155 = bsl_r(t154, t168, t155);
				}
				let t169 = t139 & t155;
				if any(&t169) {
					t141 = t141 | t169;
				}
				let t170: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t139[r], live[r]), t141[r])));
				if any(&t170) {
					let t171: R<2>;
					let t172 = bits(&t170);
					if t172.count_ones() <= 2 {
						let t173 = words2(x13);
						let mut t174 = [0u32; 8];
						let mut t175 = t172;
						while t175 != 0 {
							let j = t175.trailing_zeros() as usize;
							t175 &= t175 - 1;
							let t176 = ie30197174507ac87(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t173[j]);
							t174[j] = vgetq_lane_u32::<0>(t176[0]);
						}
						t171 = regs2(t174);
					} else {
						let t177: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(288))));
						let t178: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(288))));
						let t179 = cat_w(lo(t177), lo(t178));
						let t180 = splat64(x0b as usize as u64) + t179;
						let t181 = cat_w(lo(t180), hi(t180));
						t171 = icd83627117990083(l, lid0, t170, t181, x13);
					}
					let t182 = splat(41u32);
					let t183 = cne_r(t171, t182);
					let t184 = t170 & t183;
					if any(&t184) {
						let mut t185 = t184;
						loop {
							(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t185, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
							let t186 = splat(15u32);
							res = bsl_r(t185, t186, res);
							live = live & !t185;
							t185 = t185 & live;
							if any(&t185) {
								let t187 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								t185 = t185 & t187;
							}
							if !any(&t185) { break; }
						}
					}
					let t188: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t170[r], live[r]), t141[r])));
					if any(&t188) {
						let t189 = ceq_r(x10, t126);
						let t190 = t188 & t189;
						{
							let t191: R<4>;
							let t192 = bits(&t190);
							if t192.count_ones() <= 2 {
								let t193 = words2(x13);
								let mut t194 = [0u32; 16];
								let mut t195 = t192;
								while t195 != 0 {
									let j = t195.trailing_zeros() as usize;
									t195 &= t195 - 1;
									let t196 = i64bc8b8e42ae5ebb(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t193[j]);
									let t197: u64 = t196 as u64;
									t194[j] = t197 as u32;
									t194[8 + j] = (t197 >> 32) as u32;
								}
								t191 = regs4(t194);
							} else {
								let t198: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(288))));
								let t199: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(288))));
								let t200 = cat_w(lo(t198), lo(t199));
								let t201 = splat64(x0b as usize as u64) + t200;
								let t202 = cat_w(lo(t201), hi(t201));
								t191 = i1191676f798a88c6(l, lid0, t190, t202, x13);
							}
							x11 = bsl_w(t190, t191, x11);
						}
						let t203 = splat(1u32);
						let t204 = ceq_r(x10, t203);
						let t205 = t188 & t204;
						{
							let t206: R<4>;
							let t207 = bits(&t205);
							if t207.count_ones() <= 2 {
								let t208 = words2(x13);
								let mut t209 = [0u32; 16];
								let mut t210 = t207;
								while t210 != 0 {
									let j = t210.trailing_zeros() as usize;
									t210 &= t210 - 1;
									let t211 = i64bc8b8e42ae5ebb(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t208[j]);
									let t212: u64 = t211 as u64;
									t209[j] = t212 as u32;
									t209[8 + j] = (t212 >> 32) as u32;
								}
								t206 = regs4(t209);
							} else {
								let t213: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(288))));
								let t214: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(288))));
								let t215 = cat_w(lo(t213), lo(t214));
								let t216 = splat64(x0b as usize as u64) + t215;
								let t217 = cat_w(lo(t216), hi(t216));
								t206 = i1191676f798a88c6(l, lid0, t205, t217, x13);
							}
							x12 = bsl_w(t205, t206, x12);
						}
						let t218 = x10;
						x10 = x10 - t188;
					}
				}
				let t219 = t139 & live;
				let t220: R<2>;
				let t221 = bits(&t219);
				if t221.count_ones() <= 2 {
					let t222 = words2(x2);
					let t223 = words2(x13);
					let mut t224 = [0u32; 8];
					let mut t225 = t221;
					while t225 != 0 {
						let j = t225.trailing_zeros() as usize;
						t225 &= t225 - 1;
						let t226 = ibde5ee060acccb09(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t222[j], t223[j]);
						t224[j] = vgetq_lane_u32::<0>(t226[0]);
					}
					t220 = regs2(t224);
				} else {
					let t227: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(288))));
					let t228: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(288))));
					let t229 = cat_w(lo(t227), lo(t228));
					let t230 = splat64(x0b as usize as u64) + t229;
					let t231 = cat_w(lo(t230), hi(t230));
					t220 = i2ee9ccd76df894b7(l, lid0, t219, t231, x2, x13);
				}
				x13 = bsl_r(t219, t220, x13);
				t139 = t139 & live;
			}
			if any(&live) {
				let t232 = ix_on(live, t1);
				let t233 = ld_u64(x0b.wrapping_add(232u64 as usize) as *const u8, t232, 288);
				let t234 = eq64(x12, t233);
				let t235 = ix_on(live, t1);
				let t236 = ld_u64(x0b.wrapping_add(232u64 as usize) as *const u8, t235, 288);
				let t237 = ne64(t236, splat64(0i64 as u64));
				let t238 = t234 & t237;
				let t239 = splat(3u32);
				let t240 = ceq_r(x10, t239);
				x14 = t238 & t240;
				let t241 = ix_on(live, t1);
				let t242 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t241, 288);
				let t243 = eq64(x12, t242);
				let t244 = ix_on(live, t1);
				let t245 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t244, 288);
				let t246 = ne64(t245, splat64(0i64 as u64));
				x15 = t243 & t246;
				let t247 = clt_r(x10, t239);
				let t248 = x14 | x15;
				let t249 = !t248;
				let t250 = t247 | t249;
				let t251 = live & t250;
				if any(&t251) {
					let mut t252 = t251;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t252, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
						let t253 = splat(15u32);
						res = bsl_r(t252, t253, res);
						live = live & !t252;
						t252 = t252 & live;
						if any(&t252) {
							let t254 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t252 = t252 & t254;
						}
						if !any(&t252) { break; }
					}
				}
				if any(&live) {
					x16 = bsl_r(live, t126, x16);
					let t255: R<2>;
					let t256 = bits(&live);
					if t256.count_ones() <= 2 {
						let t257 = words2(x2);
						let mut t258 = [0u32; 8];
						let mut t259 = t256;
						while t259 != 0 {
							let j = t259.trailing_zeros() as usize;
							t259 &= t259 - 1;
							let t260 = i8c3dee87bf7742df(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t257[j]);
							t258[j] = vgetq_lane_u32::<0>(t260[0]);
						}
						t255 = regs2(t258);
					} else {
						let t261: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(288))));
						let t262: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(288))));
						let t263 = cat_w(lo(t261), lo(t262));
						let t264 = splat64(x0b as usize as u64) + t263;
						let t265 = cat_w(lo(t264), hi(t264));
						t255 = iea4eee967b6b08c6(l, lid0, live, t265, x2);
					}
					x17 = bsl_r(live, t255, x17);
					let mut t266 = live;
					loop {
						let t267 = cne_r(x17, t0);
						t266 = t266 & t267;
						if !any(&t266) { break; }
						let mut t268 = Z2;
						let t269: R<2>;
						let t270 = bits(&t266);
						if t270.count_ones() <= 2 {
							let t271 = words2(x17);
							let mut t272 = [0u32; 8];
							let mut t273 = t270;
							while t273 != 0 {
								let j = t273.trailing_zeros() as usize;
								t273 &= t273 - 1;
								let t274 = ide0b91f5240ed81a(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t271[j]);
								t272[j] = vgetq_lane_u32::<0>(t274[0]);
							}
							t269 = regs2(t272);
						} else {
							let t275: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(288))));
							let t276: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(288))));
							let t277 = cat_w(lo(t275), lo(t276));
							let t278 = splat64(x0b as usize as u64) + t277;
							let t279 = cat_w(lo(t278), hi(t278));
							t269 = i2ec516cdbf5d05e8(l, lid0, t266, t279, x17);
						}
						let t280 = !t269;
						let t281 = t266 & !t280;
						let mut t282: R<2> = t280;
						if any(&t281) {
							let t283: R<2>;
							let t284 = bits(&t281);
							if t284.count_ones() <= 2 {
								let t285 = words2(x17);
								let mut t286 = [0u32; 8];
								let mut t287 = t284;
								while t287 != 0 {
									let j = t287.trailing_zeros() as usize;
									t287 &= t287 - 1;
									let t288 = i7da9cde435c5ddae(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t285[j]);
									t286[j] = vgetq_lane_u32::<0>(t288[0]);
								}
								t283 = regs2(t286);
							} else {
								let t289: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(288))));
								let t290: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(288))));
								let t291 = cat_w(lo(t289), lo(t290));
								let t292 = splat64(x0b as usize as u64) + t291;
								let t293 = cat_w(lo(t292), hi(t292));
								t283 = ifba2ebb051417312(l, lid0, t281, t293, x17);
							}
							let t294 = splat(12u32);
							let t295 = cne_r(t283, t294);
							t282 = bsl_r(t281, t295, t282);
						}
						let t296 = t266 & t282;
						if any(&t296) {
							t268 = t268 | t296;
						}
						let t297: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t266[r], live[r]), t268[r])));
						if any(&t297) {
							let t298 = splat(2u32);
							let t299 = cge_r(x16, t298);
							let t300 = t297 & t299;
							if any(&t300) {
								let t301 = ix_on(t300, t1);
								let t302 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t301, 288);
								let t303: R<4>;
								let t304 = bits(&t300);
								if t304.count_ones() <= 2 {
									let t305 = words2(x17);
									let mut t306 = [0u32; 16];
									let mut t307 = t304;
									while t307 != 0 {
										let j = t307.trailing_zeros() as usize;
										t307 &= t307 - 1;
										let t308 = i64bc8b8e42ae5ebb(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t305[j]);
										let t309: u64 = t308 as u64;
										t306[j] = t309 as u32;
										t306[8 + j] = (t309 >> 32) as u32;
									}
									t303 = regs4(t306);
								} else {
									let t310: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(288))));
									let t311: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(288))));
									let t312 = cat_w(lo(t310), lo(t311));
									let t313 = splat64(x0b as usize as u64) + t312;
									let t314 = cat_w(lo(t313), hi(t313));
									t303 = i1191676f798a88c6(l, lid0, t300, t314, x17);
								}
								let t315 = cat_w(lo(x2), Z2);
								i291dc1c62342b9aa(l, lid0, t300, x1b, x1i, 8u32, t302, x8, x11, x12, t303, t315);
							}
							let t316 = x16;
							x16 = x16 - t297;
						}
						let t317 = t266 & live;
						let t318: R<2>;
						let t319 = bits(&t317);
						if t319.count_ones() <= 2 {
							let t320 = words2(x2);
							let t321 = words2(x17);
							let mut t322 = [0u32; 8];
							let mut t323 = t319;
							while t323 != 0 {
								let j = t323.trailing_zeros() as usize;
								t323 &= t323 - 1;
								let t324 = ibde5ee060acccb09(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t320[j], t321[j]);
								t322[j] = vgetq_lane_u32::<0>(t324[0]);
							}
							t318 = regs2(t322);
						} else {
							let t325: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(288))));
							let t326: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(288))));
							let t327 = cat_w(lo(t325), lo(t326));
							let t328 = splat64(x0b as usize as u64) + t327;
							let t329 = cat_w(lo(t328), hi(t328));
							t318 = i2ee9ccd76df894b7(l, lid0, t317, t329, x2, x17);
						}
						x17 = bsl_r(t317, t318, x17);
					}
					res = bsl_r(live, t0, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `wv_outputs`.
pub(super) unsafe fn i615307f8df8d68da(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: R<2>, x10: u32, x11: R<4>, x12: R<2>) -> R<2> {
    let a0: *const u8 = (x6.wrapping_add(24usize) as *const *const u8).read_unaligned();
	let mut x13: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x14, mut x17, mut x18, mut x20, mut x21, mut x22, mut x23, mut x25, mut x26, mut x27] = [Z2; 10];
	let [mut x16, mut x19, mut x24] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = i57573a10148c7564(l, lid0, live, t0, x9);
	let t2 = i9bf1d2051ef4eca5(l, lid0, live, t1);
	let t3 = live & t2;
	if any(&t3) {
		let t4 = ne64(x11, splat64(0u64));
		let t5 = t3 & t4;
		{
			let t6 = bits(&t5);
			if t6.count_ones() <= 2 {
				let t7 = words4(x11);
				let t8 = words2(x12);
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					i801f0b8e448c8dac(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j], 1i32, 4294967295u32, 0u32);
				}
			} else {
				let t10 = splat64(x7 as usize as u64);
				let t11 = iota(x8);
				let t12 = splat(1i32 as u32);
				let t13 = splat(4294967295u32);
				let t14 = Z2;
				i3256699002eb6545(l, lid0, t5, t10, t11, x11, x12, t12, t13, t14);
			}
		}
		let t15 = splat(1u32);
		res = bsl_r(t3, t15, res);
		live = live & !t3;
	}
	if any(&live) {
		let t16 = splat64(x2 as usize as u64);
		let t17 = splat64(x3 as usize as u64);
		let t18 = splat64(x4 as usize as u64);
		let t19 = iota(x8);
		let t20 = ic9e0b200c947a430(l, lid0, live, arg0, x1, t16, t17, t18, x6, x7, t19);
		let t21: R<2>;
		let t22 = bits(&live);
		if t22.count_ones() <= 2 {
			let t23 = words2(x9);
			let mut t24 = [0u32; 8];
			let mut t25 = t22;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = id9212d51afb7cc21(l, lid0, x1, x7, x8.wrapping_add(j as u32), t23[j]);
				t24[j] = if t26 { u32::MAX } else { 0 };
			}
			t21 = regs2(t24);
		} else {
			t21 = i7e0b103437112f49(l, lid0, live, x1, x7, x8, x9);
		}
		let t27 = !t21;
		let t28 = live & t27;
		if any(&t28) {
			let t29 = i2891fc346f429a43(l, lid0, t28, t20.as_ptr() as *const u8, 0u32, x5, x9, x11, x12);
			res = bsl_r(t28, t29, res);
			live = live & !t28;
		}
		if any(&live) {
			let t30: R<2>;
			let t31 = bits(&live);
			if t31.count_ones() <= 2 {
				let mut t32 = [0u32; 8];
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 1u32);
					t32[j] = t34;
				}
				t30 = regs2(t32);
			} else {
				let t35 = splat64(x7 as usize as u64);
				let t36 = splat(1u32);
				t30 = i3440cf059c1b5924(l, lid0, live, t35, t19, t36);
			}
			let t37 = ix_on(live, t30);
			x14 = ld_u32(x7 as *const u8, t37, 1);
			let t38 = splat64(arg0 as usize as u64);
			let t39 = splat64(x2 as usize as u64);
			let t40 = splat64(x3 as usize as u64);
			let t41 = splat64(a0 as usize as u64);
			let t42 = i2ef820e611c53292(l, lid0, live, t38, t39, x14, t40, t41);
			let t43: R<4>;
			let t44 = bits(&live);
			if t44.count_ones() <= 2 {
				let t45 = words2(x14);
				let mut t46 = [0u32; 16];
				let mut t47 = t44;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = i3fb2d955a343f832(l, lid0, splat(u32::MAX), x2, t45[j]);
					let t49: u64 = t48 as u64;
					t46[j] = t49 as u32;
					t46[8 + j] = (t49 >> 32) as u32;
				}
				t43 = regs4(t46);
			} else {
				let t50 = splat64(x2 as usize as u64);
				t43 = ic5c2c3e00dec9560(l, lid0, live, t50, x14);
			}
			x16 = t43;
			let t51 = Z2;
			x17 = t51;
			let mut t52: bool = x10 == 1u32;
			if !t52 {
				t52 = x10 == 2u32;
			}
			if t52 {
				let t53: R<2>;
				let t54 = bits(&live);
				if t54.count_ones() <= 2 {
					let t55 = words2(x9);
					let mut t56 = [0u32; 8];
					let mut t57 = t54;
					while t57 != 0 {
						let j = t57.trailing_zeros() as usize;
						t57 &= t57 - 1;
						let t58 = ia8c1ceacce0f0c69(l, lid0, splat(u32::MAX), x1, t55[j]);
						t56[j] = t58;
					}
					t53 = regs2(t56);
				} else {
					let t59 = splat64(x1 as usize as u64);
					t53 = ic0feac778f5355a9(l, lid0, live, t59, x9);
				}
				x18 = t53;
				let t60 = iota(0u32);
				let t61: R<2> = R(core::array::from_fn(|r| vmulq_u32(t60[r], vdupq_n_u32(176))));
				let t62: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t60[r], vdupq_n_u32(176))));
				let t63 = cat_w(lo(t61), lo(t62));
				let t64 = splat64((t42.as_ptr() as *const u8) as usize as u64) + t63;
				let t65 = cat_w(lo(t64), hi(t64));
				x19 = ib7f1fe7e476a0962(l, lid0, live, t20.as_ptr() as *const u8, 0u32, t65, x16, x9);
				x20 = lo(x19);
				let t66 = shr64(x19, 32u64 as u32);
				x21 = lo(t66);
				let t67: R<2>;
				let t68 = bits(&live);
				if t68.count_ones() <= 2 {
					let t69 = words2(x21);
					let t70 = words2(x20);
					let mut t71 = [0u32; 8];
					let mut t72 = t68;
					while t72 != 0 {
						let j = t72.trailing_zeros() as usize;
						t72 &= t72 - 1;
						let t73: *const u8 = ((t42.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
						let t74 = i1ec0ee397c863d8b(l, lid0, splat(u32::MAX), t73, t69[j], t70[j]);
						t71[j] = vgetq_lane_u32::<0>(t74[0]);
					}
					t67 = regs2(t71);
				} else {
					t67 = i52ad3dd8484a4ae0(l, lid0, live, t42.as_ptr() as *const u8, 0u32, x21, x20);
				}
				x22 = t67;
				let mut t75 = live;
				loop {
					let t76 = splat(4294967295u32);
					let t77 = cne_r(x22, t76);
					t75 = t75 & t77;
					if !any(&t75) { break; }
					let t78: R<2> = R(core::array::from_fn(|r| vmulq_u32(t60[r], vdupq_n_u32(176))));
					let t79: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t60[r], vdupq_n_u32(176))));
					let t80 = cat_w(lo(t78), lo(t79));
					let t81 = splat64((t42.as_ptr() as *const u8) as usize as u64) + t80;
					let t82 = cat_w(lo(t81), hi(t81));
					let t83 = iaf293d1a08c5c788(l, lid0, t75, t20.as_ptr() as *const u8, 0u32, t82, x16, x9, x22);
					let t84 = t75 & t83;
					{
						let t85 = ne64(x11, splat64(0u64));
						let t86 = t84 & t85;
						{
							let t87 = x12 + x17;
							let t88 = bits(&t86);
							if t88.count_ones() <= 2 {
								let t89 = words4(x11);
								let t90 = words2(t87);
								let t91 = words2(x18);
								let t92 = words2(x22);
								let mut t93 = t88;
								while t93 != 0 {
									let j = t93.trailing_zeros() as usize;
									t93 &= t93 - 1;
									i801f0b8e448c8dac(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t89[8 + j] as u64) << 32 | t89[j] as u64) as usize as *const u8, t90[j], 1i32, t91[j], t92[j]);
								}
							} else {
								let t94 = splat64(x7 as usize as u64);
								let t95 = splat(1i32 as u32);
								i3256699002eb6545(l, lid0, t86, t94, t19, x11, t87, t95, x18, x22);
							}
						}
						let t96 = x17;
						x17 = x17 - t84;
					}
					let t97 = t75 & live;
					let t98: R<2>;
					let t99 = bits(&t97);
					if t99.count_ones() <= 2 {
						let t100 = words2(x21);
						let t101 = words2(x20);
						let t102 = words2(x22);
						let mut t103 = [0u32; 8];
						let mut t104 = t99;
						while t104 != 0 {
							let j = t104.trailing_zeros() as usize;
							t104 &= t104 - 1;
							let t105: *const u8 = ((t42.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t106 = i7a45d6160835bfb9(l, lid0, splat(u32::MAX), t105, t100[j], t101[j], t102[j]);
							t103[j] = vgetq_lane_u32::<0>(t106[0]);
						}
						t98 = regs2(t103);
					} else {
						let t107: R<2> = R(core::array::from_fn(|r| vmulq_u32(t60[r], vdupq_n_u32(176))));
						let t108: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t60[r], vdupq_n_u32(176))));
						let t109 = cat_w(lo(t107), lo(t108));
						let t110 = splat64((t42.as_ptr() as *const u8) as usize as u64) + t109;
						let t111 = cat_w(lo(t110), hi(t110));
						t98 = ic6695213fc4b67a3(l, lid0, t97, t111, x21, x20, x22);
					}
					x22 = t98;
				}
				res = bsl_r(live, x17, res);
				live = live & !live;
			}
			if any(&live) {
				if ((x10) == (3u32)) {
					x23 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					let t112 = iota(0u32);
					let t113: R<2> = R(core::array::from_fn(|r| vmulq_u32(t112[r], vdupq_n_u32(176))));
					let t114: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t112[r], vdupq_n_u32(176))));
					let t115 = cat_w(lo(t113), lo(t114));
					let t116 = splat64((t42.as_ptr() as *const u8) as usize as u64) + t115;
					let t117 = cat_w(lo(t116), hi(t116));
					x24 = ib7f1fe7e476a0962(l, lid0, live, t20.as_ptr() as *const u8, 0u32, t117, x16, x9);
					x25 = lo(x24);
					let t118 = shr64(x24, 32u64 as u32);
					x26 = lo(t118);
					let t119: R<2>;
					let t120 = bits(&live);
					if t120.count_ones() <= 2 {
						let t121 = words2(x26);
						let t122 = words2(x25);
						let mut t123 = [0u32; 8];
						let mut t124 = t120;
						while t124 != 0 {
							let j = t124.trailing_zeros() as usize;
							t124 &= t124 - 1;
							let t125: *const u8 = ((t42.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t126 = i1ec0ee397c863d8b(l, lid0, splat(u32::MAX), t125, t121[j], t122[j]);
							t123[j] = vgetq_lane_u32::<0>(t126[0]);
						}
						t119 = regs2(t123);
					} else {
						t119 = i52ad3dd8484a4ae0(l, lid0, live, t42.as_ptr() as *const u8, 0u32, x26, x25);
					}
					x27 = t119;
					let mut t127 = live;
					loop {
						let t128 = splat(4294967295u32);
						let t129 = cne_r(x27, t128);
						let t130 = !x23;
						let t131 = t129 & t130;
						t127 = t127 & t131;
						if !any(&t127) { break; }
						let t132: R<2> = R(core::array::from_fn(|r| vmulq_u32(t112[r], vdupq_n_u32(176))));
						let t133: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t112[r], vdupq_n_u32(176))));
						let t134 = cat_w(lo(t132), lo(t133));
						let t135 = splat64((t42.as_ptr() as *const u8) as usize as u64) + t134;
						let t136 = cat_w(lo(t135), hi(t135));
						let t137 = iaf293d1a08c5c788(l, lid0, t127, t20.as_ptr() as *const u8, 0u32, t136, x16, x9, x27);
						x23 = bsl_r(t127, t137, x23);
						let t138 = t127 & live;
						let t139: R<2>;
						let t140 = bits(&t138);
						if t140.count_ones() <= 2 {
							let t141 = words2(x26);
							let t142 = words2(x25);
							let t143 = words2(x27);
							let mut t144 = [0u32; 8];
							let mut t145 = t140;
							while t145 != 0 {
								let j = t145.trailing_zeros() as usize;
								t145 &= t145 - 1;
								let t146: *const u8 = ((t42.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
								let t147 = i7a45d6160835bfb9(l, lid0, splat(u32::MAX), t146, t141[j], t142[j], t143[j]);
								t144[j] = vgetq_lane_u32::<0>(t147[0]);
							}
							t139 = regs2(t144);
						} else {
							let t148: R<2> = R(core::array::from_fn(|r| vmulq_u32(t112[r], vdupq_n_u32(176))));
							let t149: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t112[r], vdupq_n_u32(176))));
							let t150 = cat_w(lo(t148), lo(t149));
							let t151 = splat64((t42.as_ptr() as *const u8) as usize as u64) + t150;
							let t152 = cat_w(lo(t151), hi(t151));
							t139 = ic6695213fc4b67a3(l, lid0, t138, t152, x26, x25, x27);
						}
						x27 = t139;
					}
					let t153: R<2>;
					let t154 = bits(&live);
					if t154.count_ones() <= 2 {
						let t155 = words2(x9);
						let mut t156 = [0u32; 8];
						let mut t157 = t154;
						while t157 != 0 {
							let j = t157.trailing_zeros() as usize;
							t157 &= t157 - 1;
							let t158 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), x1, t155[j]);
							t156[j] = if t158 { u32::MAX } else { 0 };
						}
						t153 = regs2(t156);
					} else {
						let t159 = splat64(x1 as usize as u64);
						t153 = i263e13c2604cb973(l, lid0, live, t159, x9);
					}
					let t160: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x23[r])));
					let t161: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t153[r])));
					let t162 = cne_r(t160, t161);
					let mut t163 = Z2;
					let t164 = live & t162;
					let t165 = live & !t162;
					{
						let t166 = splat(1u32);
						t163 = bsl_r(t164, t166, t163);
					}
					{
						t163 = bsl_r(t165, t51, t163);
					}
					x17 = t163;
				} else {
					let t167 = iota(0u32);
					let t168: R<2> = R(core::array::from_fn(|r| vmulq_u32(t167[r], vdupq_n_u32(176))));
					let t169: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t167[r], vdupq_n_u32(176))));
					let t170 = cat_w(lo(t168), lo(t169));
					let t171 = splat64((t42.as_ptr() as *const u8) as usize as u64) + t170;
					let t172 = cat_w(lo(t171), hi(t171));
					let t173 = i7c70bc25968f11c7(l, lid0, live, t20.as_ptr() as *const u8, 0u32, t172, x16, x9);
					let mut t174 = Z2;
					let t175 = live & t173;
					let t176 = live & !t173;
					{
						let t177 = splat(1u32);
						t174 = bsl_r(t175, t177, t174);
					}
					{
						t174 = bsl_r(t176, t51, t174);
					}
					x17 = t174;
				}
				let t178 = splat(1u32);
				let t179 = ceq_r(x17, t178);
				let t180 = ne64(x11, splat64(0u64));
				let t181 = t179 & t180;
				let t182 = live & t181;
				{
					let t183 = bits(&t182);
					if t183.count_ones() <= 2 {
						let t184 = words4(x11);
						let t185 = words2(x12);
						let mut t186 = t183;
						while t186 != 0 {
							let j = t186.trailing_zeros() as usize;
							t186 &= t186 - 1;
							i801f0b8e448c8dac(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t184[8 + j] as u64) << 32 | t184[j] as u64) as usize as *const u8, t185[j], 1i32, 4294967295u32, 0u32);
						}
					} else {
						let t187 = splat64(x7 as usize as u64);
						let t188 = splat(1i32 as u32);
						let t189 = splat(4294967295u32);
						i3256699002eb6545(l, lid0, t182, t187, t19, x11, x12, t188, t189, t51);
					}
				}
				res = bsl_r(live, x17, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `rr_sym_at`.
#[inline]
pub(super) unsafe fn i615bbdcd81715c06(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = 328u32.wrapping_add(8u32.wrapping_mul(x1)) as u64;
	return res;
}

/// `atoms_of`.
pub(super) unsafe fn i617288eb7810a06e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> [[u8; 16]; 8] {
	let mut x1_12: u32 = 0;
	let mut x1_8 = Z2;
	let mut x1_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	x1_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x1_0, live);
	x1_8 = Z2;
	x1_12 = 0u32;
	x1_0 = x0;
	let t1 = addrs_w(x1_0, live);
	let t2 = x0 + splat64(40u64);
	x1_8 = lda_u32(t2, live);
	let mut t3 = [[0u8; 16]; 8];
	let t4 = words4(x1_0);
	let t5 = words2(x1_8);
	for j in 0..8 { (t3[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t4[8 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8); (t3[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t5[j]); (t3[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12); }
	for j in 0..8 { { res[j] = (((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `anti_rows_anti_items_n`.
#[inline]
pub(super) unsafe fn i6174a72d52e355fc(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `po_group_walk`.
pub(super) unsafe fn i61895c1fc59b20cf(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<4>, x4: R<4>) -> R<4> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x10: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x5, mut x6, mut x11, mut x12, mut x13, mut x14, mut x17, mut x18, mut x19, mut x20] = [Z2; 10];
	let [mut x7, mut x8, mut x9, mut x16, mut x21, mut x22, mut x23, mut x24] = [Z4; 8];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x5 = i56d35e1a02ec3337(l, lid0, live, x0, x1b, x1i, x2);
	let t0 = Z2;
	x6 = t0;
	let t1 = i056f1316ac3f6f58(l, lid0, live, x0, x1b, x1i, x2);
	let t2 = live & t1;
	{
		let t3 = splat64(18446744073709551615u64);
		res = bsl_w(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4: R<2> = lo(x2);
		let t5 = shlv64(splat64(1u64), t4);
		x7 = x3 | t5;
		x8 = x4;
		let t6 = splat64(0u64);
		x9 = t6;
		x10 = 0u32;
		let mut t7 = live;
		loop {
			let t8 = iota(x1i);
			let t9 = ix_on(t7, t8);
			let t10 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t9, 128);
			let t11 = splat(x10);
			let t12 = clt_r(t11, t10);
			t7 = t7 & t12;
			if !any(&t7) { break; }
			let mut t13 = Z2;
			let t14 = splat(4294967295u32);
			x11 = t14;
			x12 = t14;
			x13 = t0;
			x14 = t0;
			let t15 = splat(x10);
			let t16 = ceq_r(t15, x2);
			let t17 = shr64(x3, (x10 as u64) as u32);
			let t18 = splat(1u32);
			let t19 = lo(t17) & t18;
			let t20 = ne64(cat_w(t19, Z2), splat64(0u64));
			let t21 = t16 | t20;
			let t22 = t7 & !t21;
			let mut t23: R<2> = t21;
			if any(&t22) {
				let t24 = splat(x10);
				let t25 = i60f1dc78cb417d69(l, lid0, t22, x0, x1b, x1i, t24);
				let t26 = !t25;
				t23 = bsl_r(t22, t26, t23);
			}
			let t27 = t7 & !t23;
			let mut t28: R<2> = t23;
			if any(&t27) {
				let t29 = splat(x10);
				let t30 = i056f1316ac3f6f58(l, lid0, t27, x0, x1b, x1i, t29);
				t28 = bsl_r(t27, t30, t28);
			}
			let t31 = t7 & !t28;
			let mut t32: R<2> = t28;
			if any(&t31) {
				let t33 = splat(x10);
				let t34 = i4579016d8ac9ffbf(l, lid0, t31, x0, x1b, x1i, t33, &mut x11, &mut x12);
				let t35 = ceq_r(t34, t14);
				t32 = bsl_r(t31, t35, t32);
			}
			let t36 = t7 & t32;
			if any(&t36) {
				t13 = t13 | t36;
			}
			let t37: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t7[r], live[r]), t13[r])));
			if any(&t37) {
				let t38 = splat(x10);
				let t39 = i3ad5e87615cef571(l, lid0, t37, x0, x1b, x1i, t38, x7, &mut x13);
				let t40 = ceq_r(x13, t0);
				let t41 = t37 & t40;
				if any(&t41) {
					t13 = t13 | t41;
				}
				let t42: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t37[r], live[r]), t13[r])));
				if any(&t42) {
					x15 = 0u32;
					let mut t43 = t42;
					loop {
						let t44 = splat(x15);
						let t45 = clt_r(t44, x5);
						t43 = t43 & t45;
						if !any(&t43) { break; }
						x16 = splat64(0i64 as u64);
						let t46 = ia4151bab9418d695(l, lid0, t43, x0, x1b, x1i, x2, x15, &mut x16);
						let t47 = ceq_r(t46, t18);
						let t48 = t43 & t47;
						let mut t49: R<2> = t47;
						if any(&t48) {
							let t50 = ia0daabd5d1522c3f(l, lid0, t48, x0, x1b, x1i, x16, x3);
							let t51 = !t50;
							t49 = bsl_r(t48, t51, t49);
						}
						let t52 = t43 & t49;
						let mut t53: R<2> = t49;
						if any(&t52) {
							let t54 = i509556976c32f4bc(l, lid0, t52, x0, x1b, x1i, x10, x16);
							let t55 = !t54;
							t53 = bsl_r(t52, t55, t53);
						}
						let t56 = t43 & t53;
						{
							x14 = bsl_r(t56, t18, x14);
						}
						let t57 = t43 & live;
						let t58 = x15;
						x15 = x15.wrapping_add(1u32);
					}
					let t59 = cne_r(x14, t0);
					let t60 = t42 & t59;
					if any(&t60) {
						t13 = t13 | t60;
					}
					let t61: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t42[r], live[r]), t13[r])));
					if any(&t61) {
						let t62 = cne_r(x12, t14);
						let mut t63 = Z2;
						let t64 = t61 & t62;
						let t65 = t61 & !t62;
						{
							t63 = bsl_r(t64, x12, t63);
						}
						{
							t63 = bsl_r(t65, x11, t63);
						}
						x17 = t63;
						let t66 = ceq_r(x17, t14);
						let t67 = t61 & t66;
						if any(&t67) {
							t13 = t13 | t67;
						}
						let t68: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t61[r], live[r]), t13[r])));
						if any(&t68) {
							let t69 = splat(x10);
							x18 = i3ad5e87615cef571(l, lid0, t68, x0, x1b, x1i, t69, x3, &mut x13);
							let t70 = ceq_r(x18, t0);
							let t71 = t68 & t70;
							if any(&t71) {
								t13 = t13 | t71;
							}
							let t72: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t68[r], live[r]), t13[r])));
							if any(&t72) {
								x19 = t0;
								x20 = t0;
								x21 = t6;
								let t73 = splat(x10);
								let t74 = i56d35e1a02ec3337(l, lid0, t72, x0, x1b, x1i, t73);
								x22 = ic6fe18415dee801c(l, lid0, t72, t74, x18, &mut x19);
								x23 = ib340fd9fe66808b6(l, lid0, t72, a0, x17, x22, x19, &mut x21);
								let t75: R<4>;
								let t76 = bits(&t72);
								if t76.count_ones() <= 2 {
									let t77 = words2(x17);
									let mut t78 = [0u32; 16];
									let mut t79 = t76;
									while t79 != 0 {
										let j = t79.trailing_zeros() as usize;
										t79 &= t79 - 1;
										let t80 = id2b0f0572c80bbc6(l, lid0, splat(u32::MAX), a0, t77[j], 0u64, 0u32);
										t78[j] = vgetq_lane_u32::<0>(t80[0]);
										t78[8 + j] = vgetq_lane_u32::<0>(t80[2]);
									}
									t75 = regs4(t78);
								} else {
									t75 = i977548d325894b7d(l, lid0, t72, a0, x17, t6, t0);
								}
								let t81 = splat(x10);
								x24 = i97888d01343faabd(l, lid0, t72, x0, x1b, x1i, t81, x17, x18, t75, &mut x20);
								let t82 = lt64(x24, x8);
								let t83 = t72 & t82;
								{
									x8 = bsl_w(t83, x24, x8);
								}
								let t84: R<4>;
								let t85 = bits(&t72);
								if t85.count_ones() <= 2 {
									let t86 = words4(x9);
									let t87 = words4(x23);
									let mut t88 = [0u32; 16];
									let mut t89 = t85;
									while t89 != 0 {
										let j = t89.trailing_zeros() as usize;
										t89 &= t89 - 1;
										let t90 = i3945503ec1602e5e(l, lid0, splat(u32::MAX), (t86[8 + j] as u64) << 32 | t86[j] as u64, (t87[8 + j] as u64) << 32 | t87[j] as u64);
										let t91: u64 = t90;
										t88[j] = t91 as u32;
										t88[8 + j] = (t91 >> 32) as u32;
									}
									t84 = regs4(t88);
								} else {
									t84 = i439aef31cc1a78b9(l, lid0, t72, x9, x23);
								}
								x9 = bsl_w(t72, t84, x9);
								x6 = bsl_r(t72, t18, x6);
							}
						}
					}
				}
			}
			let t92 = t7 & live;
			let t93 = x10;
			x10 = x10.wrapping_add(1u32);
		}
		let t94 = cne_r(x6, t0);
		let mut t95 = Z4;
		let t96 = live & t94;
		let t97 = live & !t94;
		if any(&t96) {
			let t98: R<4>;
			let t99 = bits(&t96);
			if t99.count_ones() <= 2 {
				let t100 = words4(x9);
				let mut t101 = [0u32; 16];
				let mut t102 = t99;
				while t102 != 0 {
					let j = t102.trailing_zeros() as usize;
					t102 &= t102 - 1;
					let t103 = ie97479e23b5acb05(l, lid0, splat(u32::MAX), (t100[8 + j] as u64) << 32 | t100[j] as u64, 65536u64);
					let t104: u64 = t103;
					t101[j] = t104 as u32;
					t101[8 + j] = (t104 >> 32) as u32;
				}
				t98 = regs4(t101);
			} else {
				let t105 = splat64(65536u64);
				t98 = ifa48334e9f5ddb03(l, lid0, t96, x9, t105);
			}
			let t106: R<4>;
			let t107 = bits(&t96);
			if t107.count_ones() <= 2 {
				let t108 = words4(x8);
				let t109 = words4(t98);
				let mut t110 = [0u32; 16];
				let mut t111 = t107;
				while t111 != 0 {
					let j = t111.trailing_zeros() as usize;
					t111 &= t111 - 1;
					let t112 = i3945503ec1602e5e(l, lid0, splat(u32::MAX), (t108[8 + j] as u64) << 32 | t108[j] as u64, (t109[8 + j] as u64) << 32 | t109[j] as u64);
					let t113: u64 = t112;
					t110[j] = t113 as u32;
					t110[8 + j] = (t113 >> 32) as u32;
				}
				t106 = regs4(t110);
			} else {
				t106 = i439aef31cc1a78b9(l, lid0, t96, x8, t98);
			}
			t95 = bsl_w(t96, t106, t95);
		}
		{
			let t114 = splat64(18446744073709551615u64);
			t95 = bsl_w(t97, t114, t95);
		}
		res = bsl_w(live, t95, res);
		live = live & !live;
	}
	res
}

/// `state_live`.
pub(super) unsafe fn i61af8727c4f7cec6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = ifa46a9c4b99a643c(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x3, t0);
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4 = splat64(x0 as usize as u64);
		let t5 = ief9a5e5d927dcf60(l, lid0, t2, t4, x3);
		let t6 = splat64(x0 as usize as u64);
		let t7 = splat(x1);
		let t8 = splat(x2);
		let t9 = i8f21f7a4087aa8cf(l, lid0, t2, t6, t7, x3, t5.as_ptr() as *const u8, 0u32, t8);
		t3 = bsl_r(t2, t9, t3);
	}
	res = t3;
	return res;
}

/// `consolidate_ranks_items_inner`.
pub(super) unsafe fn i61b7c7779f9ce11a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i7cd00b3c5731a7a7(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i7cd00b3c5731a7a7(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wave_semi_write_items_n`.
#[inline]
pub(super) unsafe fn i61be20f1050b4d30(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `consolidate_sketch_inner`.
pub(super) unsafe fn i61deb45ce1de0861(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = idd32b09375fe1f49(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i8011cc25480912c7(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	ide0d18340ee88087(l, lid0, t15.as_ptr(), x17, t18, x13, x9, x10, arg8, arg8_x7, arg5);
}

/// `ch_pv_keyed_at`.
pub(super) unsafe fn i61ea291e79137918(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2b: *const u8, x2i: u32, x3: R<2>, x4: R<2>, x5: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let [mut x6, mut x8] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(x1 as usize as u64);
	x6 = ia0f9e7cde2b8dff1(l, lid0, live, x0, t0, x2b, x2i, x3);
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(x6, t1);
	let t3 = live & t2;
	{
		let t4 = splat(2u32);
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		x7 = 0u32;
		let t5: R<2>;
		let t6 = bits(&live);
		if t6.count_ones() <= 2 {
			let t7 = words2(x6);
			let mut t8 = [0u32; 8];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t7[j], 12u32);
				t8[j] = t10;
			}
			t5 = regs2(t8);
		} else {
			let t11 = splat64(x1 as usize as u64);
			t5 = i1d6107b802806e0e(l, lid0, live, t11, x6, 12u32);
		}
		x8 = t5;
		let mut t12 = live;
		loop {
			let t13 = splat(x7);
			let t14 = clt_r(t13, x8);
			t12 = t12 & t14;
			if !any(&t12) { break; }
			let t15: R<4>;
			let t16 = bits(&t12);
			if t16.count_ones() <= 2 {
				let t17 = words2(x6);
				let mut t18 = [0u32; 16];
				let mut t19 = t16;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = i21f7a441c276fdfd(l, lid0, splat(u32::MAX), x1, t17[j], x7);
					let t21: u64 = t20 as u64;
					t18[j] = t21 as u32;
					t18[8 + j] = (t21 >> 32) as u32;
				}
				t15 = regs4(t18);
			} else {
				let t22 = splat64(x1 as usize as u64);
				let t23 = splat(x7);
				t15 = i7210498683b14960(l, lid0, t12, t22, x6, t23);
			}
			let t24: R<2>;
			let t25 = bits(&t12);
			if t25.count_ones() <= 2 {
				let t26 = words2(x4);
				let t27 = words2(x5);
				let t28 = words4(t15);
				let mut t29 = [0u32; 8];
				let mut t30 = t25;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					let t31 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t26[j], t27[j], ((t28[8 + j] as u64) << 32 | t28[j] as u64) as i64);
					t29[j] = t31;
				}
				t24 = regs2(t29);
			} else {
				t24 = i54bcb1da4862f156(l, lid0, t12, x1, x4, x5, t15);
			}
			let t32 = ceq_r(t24, t1);
			let t33 = t12 & t32;
			{
				let t34 = Z2;
				res = bsl_r(t33, t34, res);
				live = live & !t33;
			}
			let t35 = t12 & live;
			let t36 = x7;
			x7 = x7.wrapping_add(1u32);
			t12 = t12 & live;
		}
		if any(&live) {
			let t37 = splat(1u32);
			res = bsl_r(live, t37, res);
			live = live & !live;
		}
	}
	res
}

/// `wv_key_hash`.
pub(super) unsafe fn i61f6438d28732ad7(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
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
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = words2(x2);
				let mut x2_j: u32 = t4[j];
				let t5 = words2(x3);
				let mut x3_j: u32 = t5[j];
				let mut x4_j: u32 = x4;
				let t6 = words4(x5);
				let mut x5_j: u64 = (t6[8 + j] as u64) << 32 | t6[j] as u64;
				loop {
					if !(x4_j < x2_j) { break; }
					x5_j = ((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(128)).wrapping_add((x4_j as u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					x3_j = (x3_j ^ (x5_j as u32)).wrapping_mul(2246822519u32);
					x3_j = (x3_j ^ (x5_j.wrapping_shr(32u64 as u32) as u32)).wrapping_mul(3266489917u32);
					let t7 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t8 = words2(x3);
				t8[j] = x3_j as u32;
				x3 = regs2(t8);
				let mut t9 = words4(x5);
				t9[j] = x5_j as u32;
				t9[8 + j] = (x5_j as u64 >> 32) as u32;
				x5 = regs4(t9);
			}
			break;
		}
		let t10 = splat(x4);
		let t11 = clt_r(t10, x2);
		t1 = t1 & t11;
		if !any(&t1) { break; }
		let t12 = iota(x1i);
		let t13 = ix_on(t1, t12);
		x5 = ld_u64(x1b.wrapping_add((x4 as u64).wrapping_mul(8u64) as usize) as *const u8, t13, 128);
		let t14: R<2> = lo(x5);
		let t15 = x3 ^ t14;
		let t16 = splat(2246822519u32);
		let t17 = t15 * t16;
		x3 = bsl_r(t1, t17, x3);
		let t18 = shr64(x5, 32u64 as u32);
		let t19: R<2> = lo(t18);
		let t20 = x3 ^ t19;
		let t21 = splat(3266489917u32);
		let t22 = t20 * t21;
		x3 = bsl_r(t1, t22, x3);
		let t23 = t1 & live;
		let t24 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t25: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
	res = x3 ^ t25;
	return res;
}

/// `ukl_popcount32`.
#[inline]
pub(super) unsafe fn i61ffaba85f7e2bd3(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = R(core::array::from_fn(|r| vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r]))))));
	return res;
}

/// `seq_val`.
pub(super) unsafe fn i6243ec1188c272d6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> i64 {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x3 = i5947896566721dea(l, lid0, live, x0, x1, x2);
	let t0: i64;
	if ((a0) == (0u32)) {
		let t1 = if18d8ec6b48c95ed(l, lid0, live, x0, x1, x2, a1 >= 3u32);
		t0 = i71d15240d8745ba2(l, lid0, live, a1, x3, t1);
	} else {
		t0 = x3;
	}
	res = t0;
	return res;
}

/// `rr_string`.
pub(super) unsafe fn i626be88924628571(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<4>) -> R<2> {
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let [mut x3_8, mut x4_8, mut x3_12, mut x4_12] = [Z2; 4];
	let [mut x3_0, mut x4_0] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i9cbb27088d567736(l, lid0, live, x0, x1);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x3_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t2, 24);
	let t3 = addrs_w(x3_0, live);
	let t4 = ix_on(live, t1);
	x3_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 24);
	let t5 = ix_on(live, t1);
	x3_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 24);
	let t6 = icd83627117990083(l, lid0, live, x0, x1);
	let t7 = splat(46u32);
	let t8 = cne_r(t6, t7);
	let t9 = x3_12 - x3_8;
	let t10 = splat(2u32);
	let t11 = clt_r(t9, t10);
	let t12 = t8 | t11;
	let t13: R<2> = lo(x3_8);
	let t14 = x3_0 + cat_w(t13, Z2);
	let t15 = lda_u8(t14, live);
	let t16 = splat(34i32 as u32);
	let t17 = cne_r(t15, t16);
	let t18 = t12 | t17;
	let t19 = splat(1u32);
	let t20 = x3_12 - t19;
	let t21: R<2> = lo(t20);
	let t22 = x3_0 + cat_w(t21, Z2);
	let t23 = lda_u8(t22, live);
	let t24 = cne_r(t23, t16);
	let t25 = t18 | t24;
	let t26 = live & t25;
	{
		let t27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t26, t27, res);
		live = live & !t26;
	}
	if any(&live) {
		x4_0 = splat64((0usize as *const u8) as usize as u64);
		let t28 = addrs_w(x4_0, live);
		let t29 = Z2;
		x4_8 = t29;
		x4_12 = t29;
		x4_16 = false;
		x4_17 = 0u8;
		x4_18 = 0u16;
		x4_20 = 0u32;
		x4_0 = x3_0;
		let t30 = addrs_w(x4_0, live);
		x4_8 = x3_8 + t19;
		x4_12 = x3_12 - t19;
		x4_16 = 1i32 != 0;
		sta_u64(x2, live, x4_0);
		let t31 = x2 + splat64(8u64);
		sta_u32(t31, live, x4_8);
		let t32 = x2 + splat64(12u64);
		sta_u32(t32, live, x4_12);
		let t33 = x2 + splat64(16u64);
		let t34 = words4(t33);
		let t35 = words2(live);
		for j in 0..8 { if t35[j] != 0 { ((((t34[8 + j] as u64) << 32 | t34[j] as u64) as usize as *const u8) as *mut u8).write_unaligned(x4_16 as u8); } }
		let t36 = x2 + splat64(17u64);
		let t37 = splat(x4_17 as u32);
		sta_u8(t36, live, t37);
		let t38 = x2 + splat64(18u64);
		let t39 = splat(x4_18 as u32);
		sta_u16(t38, live, t39);
		let t40 = x2 + splat64(20u64);
		let t41 = splat(x4_20);
		sta_u32(t40, live, t41);
		let mut t42 = [[0u8; 24]; 8];
		let t43 = words4(x4_0);
		let t44 = words2(x4_8);
		let t45 = words2(x4_12);
		for j in 0..8 { (t42[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8); (t42[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t44[j]); (t42[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t45[j]); (t42[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x4_16); (t42[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x4_17); (t42[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x4_18); (t42[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20); }
		let t46: R<2>;
		let t47 = bits(&live);
		if t47.count_ones() <= 2 {
			let mut t48 = [0u32; 8];
			let mut t49 = t47;
			while t49 != 0 {
				let j = t49.trailing_zeros() as usize;
				t49 &= t49 - 1;
				let t50: *const u8 = ((t42.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t51 = i3e3c10c3adce7187(l, lid0, splat(u32::MAX), t50);
				t48[j] = vgetq_lane_u32::<0>(t51[0]);
			}
			t46 = regs2(t48);
		} else {
			t46 = i51fcfb813d3d8df5(l, lid0, live, t42.as_ptr() as *const u8, 0u32);
		}
		res = bsl_r(live, t46, res);
		live = live & !live;
	}
	res
}

/// `merge_digests_items_inner`.
pub(super) unsafe fn i6272a1201e6ffce3(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i9689f57f3c68710f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i9689f57f3c68710f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `packed_perm`.
pub(super) unsafe fn i628b15295eef7236(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> *const u8 {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0 = ie0ed307f4b175115(l, lid0, live, x0, 40u32, 8u32);
	x2 = x0.wrapping_add((t0 as u64) as usize);
	x3 = 0u32;
	x4 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	't1: loop {
		if !(x3 < x4) { break; }
		if (((x2.wrapping_add((((x3).wrapping_mul(200u32)) as u64) as usize).wrapping_add(0usize) as *const u32).read_unaligned()) == (x1)) {
			res = x2.wrapping_add((x3.wrapping_mul(200u32) as u64) as usize);
			return res;
		}
		let t2 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = 0u64 as u64 as usize as *const u8;
	return res;
}

