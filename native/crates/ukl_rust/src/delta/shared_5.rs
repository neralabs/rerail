//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_lower`.
pub(super) unsafe fn i1a1e5bbdbebbb6e0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<2>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x15: bool = false;
	let mut x26: u32 = 0;
	let mut x33: u32 = 0;
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut x48: u32 = 0;
	let mut x57: u32 = 0;
	let mut x68: u32 = 0;
	let mut x76: u32 = 0;
	let [mut x8, mut x11, mut x12, mut x13, mut x14, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x25, mut x27, mut x29, mut x30, mut x31, mut x32, mut x34, mut x35, mut x38, mut x43, mut x44, mut x45, mut x46, mut x47, mut x49, mut x51, mut x52, mut x53, mut x54, mut x55, mut x56, mut x58, mut x59, mut x60, mut x61, mut x62, mut x63, mut x65, mut x66, mut x67, mut x69, mut x71, mut x72, mut x73, mut x74, mut x75, mut x77, mut x79, mut x80, mut x81, mut x82] = [Z2; 52];
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x16, mut x17, mut x24, mut x28, mut x39, mut x40, mut x41, mut x42, mut x50, mut x64, mut x70, mut x78] = [Z4; 17];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i387df36babf3e81f(l, lid0, live, x0, x2);
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(t0, t1);
	let t3 = live & t2;
	{
		let t4 = Z2;
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = splat64(a0 as usize as u64);
		let t6 = splat(a1);
		let t7 = iota(x2);
		let t8 = Z2;
		x5 = ib22974c45b223b2c(l, lid0, live, t5, t6, t7, t8);
		let t9 = splat(1u32);
		x6 = ib22974c45b223b2c(l, lid0, live, t5, t6, t7, t9);
		let t10 = splat(2u32);
		x7 = ib22974c45b223b2c(l, lid0, live, t5, t6, t7, t10);
		x8 = i80082ea18b38e496(l, lid0, live, x0, x1, x5, x6);
		let t11: R<4>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 16];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 23u32);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t11 = regs4(t13);
		} else {
			let t17 = i2d811dd0d40d6ed8(l, lid0, live, x1, 23u32);
			t11 = splat64(t17 as u64);
		}
		x9 = t11;
		let t18: R<4>;
		let t19 = bits(&live);
		if t19.count_ones() <= 2 {
			let mut t20 = [0u32; 16];
			let mut t21 = t19;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 22u32);
				let t23: u64 = t22 as u64;
				t20[j] = t23 as u32;
				t20[8 + j] = (t23 >> 32) as u32;
			}
			t18 = regs4(t20);
		} else {
			let t24 = i2d811dd0d40d6ed8(l, lid0, live, x1, 22u32);
			t18 = splat64(t24 as u64);
		}
		x10 = t18;
		x11 = t1;
		x12 = t1;
		x13 = t8;
		x14 = t8;
		x15 = 1i32 != 0;
		let t25 = splat64(0i64 as u64);
		x16 = t25;
		x17 = t25;
		x18 = ic5e006752864de91(l, lid0, live, x0, x5, x6, 1i32 != 0, t25, t25);
		let mut t26 = live;
		loop {
			let t27 = cne_r(x18, t1);
			t26 = t26 & t27;
			if !any(&t26) { break; }
			x16 = i13051206617fb895(l, lid0, t26, x0, x18);
			x17 = i01879d3765351561(l, lid0, t26, x0, x18);
			x15 = 0i32 != 0;
			let t28 = splat(a2);
			let t29 = splat(4u32);
			let t30 = ib22974c45b223b2c(l, lid0, t26, t5, t28, x18, t29);
			let t31 = ne64(t30, x9);
			let t32 = t26 & t31;
			{
				let t33 = x14;
				x14 = x14 - t32;
				let t34 = splat(x3);
				let t35 = ceq_r(x14, t34);
				let t36: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x3 > 0u32 { u32::MAX } else { 0 }), t35[r])));
				let t37 = t32 & t36;
				{
					x11 = bsl_r(t37, x18, x11);
					x12 = bsl_r(t37, x13, x12);
				}
			}
			let t38 = x13;
			x13 = x13 - t26;
			let t39 = t26 & live;
			x18 = ic5e006752864de91(l, lid0, t39, x0, x5, x6, x15, x16, x17);
		}
		let t40 = !x8;
		let t41 = x14 + t9;
		let t42 = splat(x3);
		let t43 = ceq_r(t42, t41);
		x19 = t40 & t43;
		let t44 = splat64(((-1i32) as i64) as u64);
		let t45 = splat64(((-1i32) as i64) as u64);
		x20 = i0c81ca542bd82f83(l, lid0, live, x0, x5, x6, t44, t45);
		let t46: R<2> = lo(x5);
		let t47 = x4 + t8;
		let t48 = words2(t47);
		stj_u32(live, t46, |j| (x1 as *mut u8).add(t48[j] as usize * 1));
		let t49: R<2> = lo(x6);
		let t50 = splat(4u32);
		let t51 = x4 + t50;
		let t52 = words2(t51);
		stj_u32(live, t49, |j| (x1 as *mut u8).add(t52[j] as usize * 1));
		let t53: R<2> = lo(x7);
		let t54 = splat(8u32);
		let t55 = x4 + t54;
		let t56 = words2(t55);
		stj_u32(live, t53, |j| (x1 as *mut u8).add(t56[j] as usize * 1));
		let t57 = i56da840f40612e81(l, lid0, live, x0, x5);
		let t58 = splat(12u32);
		let t59 = x4 + t58;
		let t60 = words2(t59);
		stj_u32(live, t57, |j| (x1 as *mut u8).add(t60[j] as usize * 1));
		let t61 = splat(16u32);
		let t62 = x4 + t61;
		let t63 = words2(t62);
		stj_u32(live, x12, |j| (x1 as *mut u8).add(t63[j] as usize * 1));
		let mut t64 = Z2;
		let t65 = live & x8;
		let t66 = live & !x8;
		{
			t64 = bsl_r(t65, t8, t64);
		}
		{
			let mut t67 = Z2;
			let t68 = t66 & x19;
			let t69 = t66 & !x19;
			{
				t67 = bsl_r(t68, t10, t67);
			}
			{
				t67 = bsl_r(t69, t9, t67);
			}
			t64 = bsl_r(t66, t67, t64);
		}
		let t70 = splat(20u32);
		let t71 = x4 + t70;
		let t72 = words2(t71);
		stj_u32(live, t64, |j| (x1 as *mut u8).add(t72[j] as usize * 1));
		let mut t73 = Z2;
		let t74 = live & x19;
		let t75 = live & !x19;
		{
			t73 = bsl_r(t74, t9, t73);
		}
		{
			t73 = bsl_r(t75, t8, t73);
		}
		let t76 = x13 + t73;
		let t77 = splat(24u32);
		let t78 = x4 + t77;
		let t79 = words2(t78);
		stj_u32(live, t76, |j| (x1 as *mut u8).add(t79[j] as usize * 1));
		let t80 = splat(28u32);
		let t81 = x4 + t80;
		let t82 = words2(t81);
		stj_u32(live, t8, |j| (x1 as *mut u8).add(t82[j] as usize * 1));
		let t83 = splat(32u32);
		let t84 = x4 + t83;
		let t85 = words2(t84);
		stj_u32(live, x20, |j| (x1 as *mut u8).add(t85[j] as usize * 1));
		let t86 = splat(36u32);
		let t87 = x4 + t86;
		let t88 = words2(t87);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t88[j] as usize * 1));
		let t89 = splat(40u32);
		let t90 = x4 + t89;
		let t91 = splat(x3);
		let t92 = words2(t90);
		stj_u32(live, t91, |j| (x1 as *mut u8).add(t92[j] as usize * 1));
		let t93 = splat(44u32);
		let t94 = x4 + t93;
		let t95 = words2(t94);
		stj_u32(live, t8, |j| (x1 as *mut u8).add(t95[j] as usize * 1));
		x21 = t58;
		x22 = t8;
		x23 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x24 = splat64(0u64);
		let t96 = live & x19;
		if any(&t96) {
			let t97 = t50 * x21;
			let t98 = x4 + t97;
			let t99 = splat(7u32);
			let t100 = words2(t98);
			stj_u32(t96, t99, |j| (x1 as *mut u8).add(t100[j] as usize * 1));
			let t101: R<2> = lo(x7);
			let t102 = x21 + t9;
			let t103 = t50 * t102;
			let t104 = x4 + t103;
			let t105 = words2(t104);
			stj_u32(t96, t101, |j| (x1 as *mut u8).add(t105[j] as usize * 1));
			let t106 = x21 + t10;
			let t107 = t50 * t106;
			let t108 = x4 + t107;
			let t109 = words2(t108);
			stj_u32(t96, x20, |j| (x1 as *mut u8).add(t109[j] as usize * 1));
			let t110 = splat(3u32);
			let t111 = x21 + t110;
			let t112 = t50 * t111;
			let t113 = x4 + t112;
			let t114 = splat(511u32);
			let t115 = words2(t113);
			stj_u32(t96, t114, |j| (x1 as *mut u8).add(t115[j] as usize * 1));
			let t116 = x21 + t50;
			let t117 = t50 * t116;
			let t118 = x4 + t117;
			let t119 = words2(t118);
			stj_u32(t96, t1, |j| (x1 as *mut u8).add(t119[j] as usize * 1));
			let t120 = splat(5u32);
			let t121 = x21 + t120;
			let t122 = t50 * t121;
			let t123 = x4 + t122;
			let t124 = words2(t123);
			stj_u32(t96, t1, |j| (x1 as *mut u8).add(t124[j] as usize * 1));
			let t125 = splat(6u32);
			let t126 = x21 + t125;
			let t127 = t50 * t126;
			let t128 = x4 + t127;
			let t129 = words2(t128);
			stj_u32(t96, t8, |j| (x1 as *mut u8).add(t129[j] as usize * 1));
			x25 = t8;
			x26 = 0u32;
			let mut t130 = t96;
			loop {
				let t131 = splat(x26);
				let t132 = clt_r(t131, x20);
				t130 = t130 & t132;
				if !any(&t130) { break; }
				let t133 = splat64(((-1i32) as i64) as u64);
				let t134 = splat64(((-1i32) as i64) as u64);
				let t135 = splat(x26);
				x27 = i56ad833411b3f4b2(l, lid0, t130, x0, x5, x6, t133, t134, t135);
				let t136 = ceq_r(x27, t1);
				let t137 = t130 & t136;
				{
					res = bsl_r(t137, t54, res);
					live = live & !t137;
				}
				let t138 = t130 & live;
				if any(&t138) {
					let t139 = cat_w(lo(x27), Z2);
					x29 = iff197201f43448af(l, lid0, t138, x0, x5, t139, &mut x28);
					x30 = t8;
					let t140 = x21 + t54;
					let t141 = splat(4u32.wrapping_mul(x26));
					x31 = t140 + t141;
					let t142 = t50 * x31;
					let t143 = x4 + t142;
					let t144 = words2(t143);
					stj_u32(t138, t8, |j| (x1 as *mut u8).add(t144[j] as usize * 1));
					let t145 = ceq_r(x29, t9);
					let t146 = t138 & t145;
					if any(&t146) {
						let t147: R<2>;
						let t148 = bits(&t146);
						if t148.count_ones() <= 2 {
							let t149 = words2(x4);
							let t150 = words2(x31);
							let t151 = words4(x28);
							let mut t152 = [0u32; 8];
							let mut t153 = t148;
							while t153 != 0 {
								let j = t153.trailing_zeros() as usize;
								t153 &= t153 - 1;
								let t154 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t149[j], t150[j], ((t151[8 + j] as u64) << 32 | t151[j] as u64) as i64);
								t152[j] = t154;
							}
							t147 = regs2(t152);
						} else {
							t147 = i54bcb1da4862f156(l, lid0, t146, x1, x4, x31, x28);
						}
						x32 = t147;
						let t155 = cne_r(x32, t1);
						let t156 = t146 & t155;
						if any(&t156) {
							x29 = bsl_r(t156, t110, x29);
							let t157 = x32 + t9;
							let t158 = t50 * t157;
							let t159 = x4 + t158;
							let t160 = ix_on(t156, t159);
							let t161 = ld_u32(x1 as *const u8, t160, 1);
							x30 = bsl_r(t156, t161, x30);
						}
						let t162 = t146 & !t155;
						{
							let t163: R<2>;
							let t164 = bits(&t162);
							if t164.count_ones() <= 2 {
								let mut t165 = [0u32; 8];
								let mut t166 = t164;
								while t166 != 0 {
									let j = t166.trailing_zeros() as usize;
									t166 &= t166 - 1;
									let t167 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 0u32, 254u32, x26);
									t165[j] = t167;
								}
								t163 = regs2(t165);
							} else {
								let t168 = i1810c14a5cd977f1(l, lid0, t162, 0u32, 254u32, x26);
								t163 = splat(t168);
							}
							x30 = bsl_r(t162, t163, x30);
						}
					}
					let t169 = t138 & !t145;
					if any(&t169) {
						let t170 = ceq_r(x29, t125);
						let t171 = t169 & t170;
						{
							res = bsl_r(t171, t125, res);
							live = live & !t171;
						}
						let t172 = t169 & !t170;
						if any(&t172) {
							let t173 = ceq_r(x29, t8);
							let t174 = t172 & t173;
							{
								res = bsl_r(t174, t54, res);
								live = live & !t174;
							}
						}
					}
					let t175 = t138 & live;
					if any(&t175) {
						let t176 = ceq_r(x29, t50);
						let t177 = ceq_r(x29, t120);
						let t178 = t176 | t177;
						let t179 = t175 & t178;
						{
							let t180 = splat(1u32.wrapping_shl(x26 as u32));
							let t181 = x25 | t180;
							x25 = bsl_r(t179, t181, x25);
						}
						let t182 = t50 * x31;
						let t183 = x4 + t182;
						let t184 = words2(t183);
						stj_u32(t175, x29, |j| (x1 as *mut u8).add(t184[j] as usize * 1));
						let t185 = x31 + t9;
						let t186 = t50 * t185;
						let t187 = x4 + t186;
						let t188 = words2(t187);
						stj_u32(t175, x30, |j| (x1 as *mut u8).add(t188[j] as usize * 1));
						let t189: R<2> = lo(x28);
						let t190 = x31 + t10;
						let t191 = t50 * t190;
						let t192 = x4 + t191;
						let t193 = words2(t192);
						stj_u32(t175, t189, |j| (x1 as *mut u8).add(t193[j] as usize * 1));
						let t194 = shr64(x28, 32u64 as u32);
						let t195: R<2> = lo(t194);
						let t196 = x31 + t110;
						let t197 = t50 * t196;
						let t198 = x4 + t197;
						let t199 = words2(t198);
						stj_u32(t175, t195, |j| (x1 as *mut u8).add(t199[j] as usize * 1));
					}
				}
				let t200 = t130 & live;
				let t201 = x26;
				x26 = x26.wrapping_add(1u32);
				t130 = t130 & live;
			}
			let t202 = t96 & live;
			if any(&t202) {
				let t203 = x21 + t99;
				let t204 = t50 * t203;
				let t205 = x4 + t204;
				let t206 = words2(t205);
				stj_u32(t202, x25, |j| (x1 as *mut u8).add(t206[j] as usize * 1));
				let t207 = t50 * x20;
				let t208 = t54 + t207;
				let t209 = x21 + t208;
				x21 = bsl_r(t202, t209, x21);
				x22 = bsl_r(t202, t9, x22);
				let t210 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x23 = bsl_r(t202, t210, x23);
			}
		}
		if any(&live) {
			x33 = 0u32;
			let mut t211 = live;
			loop {
				let t212 = splat(x33);
				let t213 = clt_r(t212, x13);
				t211 = t211 & t213;
				if !any(&t211) { break; }
				x34 = t1;
				let t214 = cne_r(x11, t1);
				let t215: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x33 == 0u32 { u32::MAX } else { 0 }), t214[r])));
				let t216 = t211 & t215;
				{
					x34 = bsl_r(t216, x12, x34);
				}
				let t217 = t211 & !t215;
				if any(&t217) {
					let t218 = cne_r(x11, t1);
					let t219: R<2> = R(core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if x33 > 0u32 { u32::MAX } else { 0 }), t218[r])));
					x35 = t219 | x19;
					x36 = 0u32;
					let mut t220 = t217;
					loop {
						let t221 = splat(x36);
						let t222 = clt_r(t221, x13);
						let t223 = ceq_r(x34, t1);
						let t224 = t222 & t223;
						let t225 = t224 & x35;
						t220 = t220 & t225;
						if !any(&t220) { break; }
						let t226 = shr64(x24, (x36 as u64) as u32);
						let t227 = lo(t226) & t9;
						let t228 = eq64(cat_w(t227, Z2), splat64(0u64));
						let t229 = t220 & t228;
						let mut t230: R<2> = t228;
						if any(&t229) {
							let t231 = splat(x36);
							let t232 = i872f4f810860ad31(l, lid0, t229, x0, x5, x6, t231);
							let t233 = i9cc48d84269b1364(l, lid0, t229, x0, x1, x4, x21, x5, x6, t232, x8, x19, x7);
							t230 = bsl_r(t229, t233, t230);
						}
						let t234 = t220 & t230;
						{
							let t235 = splat(x36);
							x34 = bsl_r(t234, t235, x34);
						}
						let t236 = t220 & live;
						let t237 = x36;
						x36 = x36.wrapping_add(1u32);
					}
					x37 = 0u32;
					let mut t238 = t217;
					loop {
						let t239 = bits(&t238);
						if t239.count_ones() <= 2 {
							let mut t240 = t239;
							while t240 != 0 {
								let j = t240.trailing_zeros() as usize;
								t240 &= t240 - 1;
								let t241 = words2(x13);
								let mut x13_j: u32 = t241[j];
								let t242 = words4(x24);
								let mut x24_j: u64 = (t242[8 + j] as u64) << 32 | t242[j] as u64;
								let t243 = words2(x34);
								let mut x34_j: u32 = t243[j];
								let mut x37_j: u32 = x37;
								loop {
									let mut t244: bool = x37_j < x13_j;
									if t244 {
										t244 = x34_j == 4294967295u32;
									}
									if !t244 { break; }
									if (((((x24_j).wrapping_shr((((x37_j) as u64)) as u32)) & (1u64))) == (0u64)) {
										x34_j = x37_j;
									}
									let t245 = x37_j;
									x37_j = x37_j.wrapping_add(1u32);
								}
								let mut t246 = words2(x34);
								t246[j] = x34_j as u32;
								x34 = regs2(t246);
							}
							break;
						}
						let t247 = splat(x37);
						let t248 = clt_r(t247, x13);
						let t249 = ceq_r(x34, t1);
						let t250 = t248 & t249;
						t238 = t238 & t250;
						if !any(&t238) { break; }
						let t251 = shr64(x24, (x37 as u64) as u32);
						let t252 = lo(t251) & t9;
						let t253 = eq64(cat_w(t252, Z2), splat64(0u64));
						let t254 = t238 & t253;
						{
							let t255 = splat(x37);
							x34 = bsl_r(t254, t255, x34);
						}
						let t256 = t238 & live;
						let t257 = x37;
						x37 = x37.wrapping_add(1u32);
					}
				}
				let t258: R<2> = lo(x34);
				let t259 = shlv64(splat64(1u64), t258);
				x24 = x24 | t259;
				x38 = i872f4f810860ad31(l, lid0, t211, x0, x5, x6, x34);
				x39 = i13051206617fb895(l, lid0, t211, x0, x38);
				x40 = i01879d3765351561(l, lid0, t211, x0, x38);
				let t260 = splat(a2);
				x41 = ib22974c45b223b2c(l, lid0, t211, t5, t260, x38, t50);
				let t261 = splat(5u32);
				x42 = ib22974c45b223b2c(l, lid0, t211, t5, t260, x38, t261);
				x43 = i0c81ca542bd82f83(l, lid0, t211, x0, x5, x6, x39, x40);
				let t262 = cne_r(x11, t1);
				x44 = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x33 == 0u32 { u32::MAX } else { 0 }), t262[r])));
				let t263 = ceq_r(x11, t1);
				let t264 = eq64(x41, x9);
				let t265 = t263 | t264;
				let mut t266 = Z2;
				let t267 = t211 & t265;
				let t268 = t211 & !t265;
				{
					t266 = bsl_r(t267, t8, t266);
				}
				{
					let mut t269 = Z2;
					let t270 = t268 & x44;
					let t271 = t268 & !x44;
					{
						t269 = bsl_r(t270, t10, t269);
					}
					{
						let t272 = clt_r(x34, x12);
						let mut t273 = Z2;
						let t274 = t271 & t272;
						let t275 = t271 & !t272;
						{
							t273 = bsl_r(t274, t50, t273);
						}
						{
							let t276 = splat(3u32);
							t273 = bsl_r(t275, t276, t273);
						}
						t269 = bsl_r(t271, t273, t269);
					}
					t266 = bsl_r(t268, t269, t266);
				}
				x45 = t266;
				x46 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x47 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x48 = 0u32;
				let mut t277 = t211;
				loop {
					let t278 = splat(x48);
					let t279 = clt_r(t278, x43);
					t277 = t277 & t279;
					if !any(&t277) { break; }
					let t280 = splat(x48);
					x49 = i56ad833411b3f4b2(l, lid0, t277, x0, x5, x6, x39, x40, t280);
					let t281 = ceq_r(x49, t1);
					let t282 = t277 & t281;
					{
						res = bsl_r(t282, t54, res);
						live = live & !t282;
					}
					let t283 = t277 & live;
					if any(&t283) {
						let t284 = cat_w(lo(x49), Z2);
						x51 = iff197201f43448af(l, lid0, t283, x0, x5, t284, &mut x50);
						let t285 = ceq_r(x51, t8);
						let t286 = t283 & t285;
						{
							res = bsl_r(t286, t54, res);
							live = live & !t286;
						}
						let t287 = t283 & live;
						if any(&t287) {
							let t288 = ceq_r(x51, t9);
							let t289 = t287 & t288;
							let mut t290: R<2> = t288;
							if any(&t289) {
								let t291: R<2>;
								let t292 = bits(&t289);
								if t292.count_ones() <= 2 {
									let t293 = words2(x4);
									let t294 = words2(x21);
									let t295 = words4(x50);
									let mut t296 = [0u32; 8];
									let mut t297 = t292;
									while t297 != 0 {
										let j = t297.trailing_zeros() as usize;
										t297 &= t297 - 1;
										let t298 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t293[j], t294[j], ((t295[8 + j] as u64) << 32 | t295[j] as u64) as i64);
										t296[j] = t298;
									}
									t291 = regs2(t296);
								} else {
									t291 = i54bcb1da4862f156(l, lid0, t289, x1, x4, x21, x50);
								}
								let t299 = ceq_r(t291, t1);
								t290 = bsl_r(t289, t299, t290);
							}
							let t300 = t287 & t290;
							{
								let t301 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x46 = bsl_r(t300, t301, x46);
							}
							let t302 = splat(6u32);
							let t303 = ceq_r(x51, t302);
							let t304 = t287 & t303;
							{
								let t305 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x47 = bsl_r(t304, t305, x47);
							}
						}
					}
					let t306 = t277 & live;
					let t307 = x48;
					x48 = x48.wrapping_add(1u32);
					t277 = t277 & live;
				}
				let t308 = t211 & live;
				if any(&t308) {
					let t309 = eq64(x41, x9);
					let mut t310 = Z2;
					let t311 = t308 & t309;
					let t312 = t308 & !t309;
					{
						t310 = bsl_r(t311, t1, t310);
					}
					if any(&t312) {
						let t313: R<2>;
						let t314 = bits(&t312);
						if t314.count_ones() <= 2 {
							let t315 = words4(x42);
							let t316 = words2(x43);
							let mut t317 = [0u32; 8];
							let mut t318 = t314;
							while t318 != 0 {
								let j = t318.trailing_zeros() as usize;
								t318 &= t318 - 1;
								let t319 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), x1, ((t315[8 + j] as u64) << 32 | t315[j] as u64) as i64, t316[j]);
								t317[j] = t319;
							}
							t313 = regs2(t317);
						} else {
							t313 = ia7d0f0f6849ad5f8(l, lid0, t312, x1, x42, x43);
						}
						t310 = bsl_r(t312, t313, t310);
					}
					x52 = t310;
					x55 = t8;
					let t320 = eq64(x41, x9);
					let t321 = t308 & t320;
					if any(&t321) {
						x56 = t1;
						x57 = 0u32;
						let mut t322 = t321;
						loop {
							let t323 = ceq_r(x56, t1);
							let t324: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x57 < 6u32 { u32::MAX } else { 0 }), t323[r])));
							t322 = t322 & t324;
							if !any(&t322) { break; }
							let t325: R<4>;
							let t326 = bits(&t322);
							if t326.count_ones() <= 2 {
								let mut t327 = [0u32; 16];
								let mut t328 = t326;
								while t328 != 0 {
									let j = t328.trailing_zeros() as usize;
									t328 &= t328 - 1;
									let t329 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x57));
									let t330: u64 = t329 as u64;
									t327[j] = t330 as u32;
									t327[8 + j] = (t330 >> 32) as u32;
								}
								t325 = regs4(t327);
							} else {
								let t331 = i2d811dd0d40d6ed8(l, lid0, t322, x1, 7u32.wrapping_add(x57));
								t325 = splat64(t331 as u64);
							}
							let t332 = ne64(t325, splat64(0i64 as u64));
							let t333 = t322 & t332;
							let mut t334: R<2> = t332;
							if any(&t333) {
								let t335: R<4>;
								let t336 = bits(&t333);
								if t336.count_ones() <= 2 {
									let mut t337 = [0u32; 16];
									let mut t338 = t336;
									while t338 != 0 {
										let j = t338.trailing_zeros() as usize;
										t338 &= t338 - 1;
										let t339 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x57));
										let t340: u64 = t339 as u64;
										t337[j] = t340 as u32;
										t337[8 + j] = (t340 >> 32) as u32;
									}
									t335 = regs4(t337);
								} else {
									let t341 = i2d811dd0d40d6ed8(l, lid0, t333, x1, 7u32.wrapping_add(x57));
									t335 = splat64(t341 as u64);
								}
								let t342 = eq64(t335, x42);
								t334 = bsl_r(t333, t342, t334);
							}
							let t343 = t322 & t334;
							{
								let t344 = splat(x57);
								x56 = bsl_r(t343, t344, x56);
							}
							let t345 = t322 & live;
							let t346 = x57;
							x57 = x57.wrapping_add(1u32);
						}
						let t347 = ceq_r(x56, t1);
						let t348 = t321 & t347;
						{
							let t349 = splat(7u32);
							res = bsl_r(t348, t349, res);
							live = live & !t348;
						}
						let t350 = t321 & live;
						if any(&t350) {
							let t351 = x46 | x47;
							let t352 = t350 & t351;
							{
								res = bsl_r(t352, t261, res);
								live = live & !t352;
							}
							let t353 = t350 & live;
							if any(&t353) {
								x53 = bsl_r(t353, t261, x53);
								x54 = bsl_r(t353, x56, x54);
							}
						}
					}
					let t354 = t308 & !t320;
					if any(&t354) {
						let t355 = eq64(x41, x10);
						let t356 = t354 & t355;
						if any(&t356) {
							let t357 = !x44;
							let t358 = t357 & x46;
							let t359 = t356 & t358;
							{
								res = bsl_r(t359, t50, res);
								live = live & !t359;
							}
							let t360 = t356 & live;
							if any(&t360) {
								let mut t361 = Z2;
								let t362 = t360 & x44;
								let t363 = t360 & !x44;
								{
									t361 = bsl_r(t362, t9, t361);
								}
								{
									t361 = bsl_r(t363, t50, t361);
								}
								x53 = bsl_r(t360, t361, x53);
								let t364 = ceq_r(x52, t1);
								let mut t365 = Z2;
								let t366 = t360 & t364;
								let t367 = t360 & !t364;
								{
									let t368 = splat(255u32);
									t365 = bsl_r(t366, t368, t365);
								}
								{
									t365 = bsl_r(t367, x52, t365);
								}
								x54 = bsl_r(t360, t365, x54);
								x55 = bsl_r(t360, t9, x55);
							}
						}
						let t369 = t354 & !t355;
						if any(&t369) {
							let t370 = !x8;
							let t371 = x47 & t370;
							let t372 = !x19;
							let t373 = t371 & t372;
							let t374 = x46 | t373;
							let t375 = t369 & !t374;
							let mut t376: R<2> = t374;
							if any(&t375) {
								let t377 = !x8;
								let t378 = t375 & t377;
								let mut t379: R<2> = t377;
								if any(&t378) {
									let t380 = eq64(x42, x7);
									let t381 = t378 & !t380;
									let mut t382: R<2> = t380;
									if any(&t381) {
										let t383 = i716b424fdf467c2e(l, lid0, t381, x0, x42);
										t382 = bsl_r(t381, t383, t382);
									}
									t379 = bsl_r(t378, t382, t379);
								}
								t376 = bsl_r(t375, t379, t376);
							}
							x58 = t376;
							let t384 = x58 & x23;
							let t385 = x44 | t384;
							let mut t386 = Z2;
							let t387 = t369 & t385;
							let t388 = t369 & !t385;
							{
								t386 = bsl_r(t387, t9, t386);
							}
							{
								let mut t389 = Z2;
								let t390 = t388 & x58;
								let t391 = t388 & !x58;
								{
									t389 = bsl_r(t390, t10, t389);
								}
								{
									let t392 = splat(3u32);
									t389 = bsl_r(t391, t392, t389);
								}
								t386 = bsl_r(t388, t389, t386);
							}
							x53 = bsl_r(t369, t386, x53);
							let t393 = ceq_r(x52, t1);
							let mut t394 = Z2;
							let t395 = t369 & t393;
							let t396 = t369 & !t393;
							{
								let t397 = splat(255u32);
								t394 = bsl_r(t395, t397, t394);
							}
							{
								t394 = bsl_r(t396, x52, t394);
							}
							x54 = bsl_r(t369, t394, x54);
						}
					}
					let t398 = t308 & live;
					if any(&t398) {
						x59 = t1;
						x60 = splat(255u32);
						let t399 = ceq_r(x53, t9);
						let t400 = ceq_r(x53, t10);
						let t401 = t399 | t400;
						let t402 = t398 & t401;
						if any(&t402) {
							let t403 = ceq_r(x52, t1);
							let mut t404 = Z2;
							let t405 = t402 & t403;
							let t406 = t402 & !t403;
							{
								t404 = bsl_r(t405, t1, t404);
							}
							if any(&t406) {
								let t407: R<2>;
								let t408 = bits(&t406);
								if t408.count_ones() <= 2 {
									let t409 = words2(x52);
									let mut t410 = [0u32; 8];
									let mut t411 = t408;
									while t411 != 0 {
										let j = t411.trailing_zeros() as usize;
										t411 &= t411 - 1;
										let t412 = icf4397005e52595b(l, lid0, splat(u32::MAX), t409[j]);
										t410[j] = t412;
									}
									t407 = regs2(t410);
								} else {
									t407 = i85d1fdb37ae7eb81(l, lid0, t406, x52);
								}
								t404 = bsl_r(t406, t407, t404);
							}
							x61 = t404;
							x62 = t1;
							let t413 = cne_r(x61, t1);
							let t414 = t402 & t413;
							if any(&t414) {
								x63 = i56ad833411b3f4b2(l, lid0, t414, x0, x5, x6, x39, x40, x61);
								let t415 = cne_r(x63, t1);
								let t416 = t414 & t415;
								let mut t417: R<2> = t415;
								if any(&t416) {
									let t418 = cat_w(lo(x63), Z2);
									let t419 = iff197201f43448af(l, lid0, t416, x0, x5, t418, &mut x64);
									let t420 = ceq_r(t419, t9);
									t417 = bsl_r(t416, t420, t417);
								}
								let t421 = t414 & t417;
								if any(&t421) {
									let t422: R<2>;
									let t423 = bits(&t421);
									if t423.count_ones() <= 2 {
										let t424 = words2(x4);
										let t425 = words2(x21);
										let t426 = words4(x64);
										let mut t427 = [0u32; 8];
										let mut t428 = t423;
										while t428 != 0 {
											let j = t428.trailing_zeros() as usize;
											t428 &= t428 - 1;
											let t429 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t424[j], t425[j], ((t426[8 + j] as u64) << 32 | t426[j] as u64) as i64);
											t427[j] = t429;
										}
										t422 = regs2(t427);
									} else {
										t422 = i54bcb1da4862f156(l, lid0, t421, x1, x4, x21, x64);
									}
									x65 = t422;
									let t430 = cne_r(x65, t1);
									let t431 = t421 & t430;
									if any(&t431) {
										let t432 = x65 + t9;
										let t433 = t50 * t432;
										let t434 = x4 + t433;
										let t435 = ix_on(t431, t434);
										x66 = ld_u32(x1 as *const u8, t435, 1);
										let t436: R<2>;
										let t437 = bits(&t431);
										if t437.count_ones() <= 2 {
											let t438 = words2(x66);
											let mut t439 = [0u32; 8];
											let mut t440 = t437;
											while t440 != 0 {
												let j = t440.trailing_zeros() as usize;
												t440 &= t440 - 1;
												let t441 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t438[j]);
												t439[j] = t441;
											}
											t436 = regs2(t439);
										} else {
											t436 = i08a8dcbf66ebc119(l, lid0, t431, x66);
										}
										let t442 = splat(6u32);
										let t443 = clt_r(t436, t442);
										let t444 = t431 & t443;
										let mut t445: R<2> = t443;
										if any(&t444) {
											let t446: R<2>;
											let t447 = bits(&t444);
											if t447.count_ones() <= 2 {
												let t448 = words2(x66);
												let mut t449 = [0u32; 8];
												let mut t450 = t447;
												while t450 != 0 {
													let j = t450.trailing_zeros() as usize;
													t450 &= t450 - 1;
													let t451 = i0e1cf35503f2806a(l, lid0, splat(u32::MAX), t448[j]);
													t449[j] = t451;
												}
												t446 = regs2(t449);
											} else {
												t446 = i573ef13bf854d876(l, lid0, t444, x66);
											}
											let t452: R<2>;
											let t453 = bits(&t444);
											if t453.count_ones() <= 2 {
												let t454 = words2(x66);
												let mut t455 = [0u32; 8];
												let mut t456 = t453;
												while t456 != 0 {
													let j = t456.trailing_zeros() as usize;
													t456 &= t456 - 1;
													let t457 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t454[j]);
													t455[j] = t457;
												}
												t452 = regs2(t455);
											} else {
												t452 = i08a8dcbf66ebc119(l, lid0, t444, x66);
											}
											let t458: R<2>;
											let t459 = bits(&t444);
											if t459.count_ones() <= 2 {
												let t460 = words2(t452);
												let mut t461 = [0u32; 8];
												let mut t462 = t459;
												while t462 != 0 {
													let j = t462.trailing_zeros() as usize;
													t462 &= t462 - 1;
													let t463 = icf4397005e52595b(l, lid0, splat(u32::MAX), t460[j]);
													t461[j] = t463;
												}
												t458 = regs2(t461);
											} else {
												t458 = i85d1fdb37ae7eb81(l, lid0, t444, t452);
											}
											let t464 = ceq_r(t446, t458);
											t445 = bsl_r(t444, t464, t445);
										}
										let t465 = t431 & t445;
										{
											x62 = bsl_r(t465, x66, x62);
										}
									}
								}
							}
							let t466 = cne_r(x62, t1);
							let t467 = t402 & t466;
							{
								let t468: R<2>;
								let t469 = bits(&t467);
								if t469.count_ones() <= 2 {
									let t470 = words2(x62);
									let mut t471 = [0u32; 8];
									let mut t472 = t469;
									while t472 != 0 {
										let j = t472.trailing_zeros() as usize;
										t472 &= t472 - 1;
										let t473 = ia7539ad540ac8326(l, lid0, splat(u32::MAX), t470[j]);
										t471[j] = t473;
									}
									t468 = regs2(t471);
								} else {
									t468 = ia483ae27748a776f(l, lid0, t467, x62);
								}
								x60 = bsl_r(t467, t468, x60);
							}
							let t474 = t402 & !t466;
							{
								let t475 = splat(6u32);
								let t476 = ceq_r(x52, t475);
								let t477 = x8 & t476;
								let t478 = !t477;
								let t479 = t478 | x44;
								let t480 = t474 & t479;
								{
									x59 = bsl_r(t480, x22, x59);
									x60 = bsl_r(t480, x22, x60);
									let t481 = x22;
									x22 = x22 - t480;
								}
							}
						}
						let t482 = t50 * x21;
						let t483 = x4 + t482;
						let t484 = words2(t483);
						stj_u32(t398, x53, |j| (x1 as *mut u8).add(t484[j] as usize * 1));
						let t485: R<2> = lo(x42);
						let t486 = x21 + t9;
						let t487 = t50 * t486;
						let t488 = x4 + t487;
						let t489 = words2(t488);
						stj_u32(t398, t485, |j| (x1 as *mut u8).add(t489[j] as usize * 1));
						let t490 = x21 + t10;
						let t491 = t50 * t490;
						let t492 = x4 + t491;
						let t493 = words2(t492);
						stj_u32(t398, x43, |j| (x1 as *mut u8).add(t493[j] as usize * 1));
						let t494: R<2> = R(core::array::from_fn(|r| vshlq_u32(x45[r], vdupq_n_s32((8u32 & 31) as i32))));
						let t495 = x54 | t494;
						let t496: R<2> = R(core::array::from_fn(|r| vshlq_u32(x55[r], vdupq_n_s32((16u32 & 31) as i32))));
						let t497 = t495 | t496;
						let t498 = splat(3u32);
						let t499 = x21 + t498;
						let t500 = t50 * t499;
						let t501 = x4 + t500;
						let t502 = words2(t501);
						stj_u32(t398, t497, |j| (x1 as *mut u8).add(t502[j] as usize * 1));
						let t503: R<2> = lo(x39);
						let t504 = x21 + t50;
						let t505 = t50 * t504;
						let t506 = x4 + t505;
						let t507 = words2(t506);
						stj_u32(t398, t503, |j| (x1 as *mut u8).add(t507[j] as usize * 1));
						let t508: R<2> = lo(x40);
						let t509 = x21 + t261;
						let t510 = t50 * t509;
						let t511 = x4 + t510;
						let t512 = words2(t511);
						stj_u32(t398, t508, |j| (x1 as *mut u8).add(t512[j] as usize * 1));
						let t513 = splat(6u32);
						let t514 = x21 + t513;
						let t515 = t50 * t514;
						let t516 = x4 + t515;
						let t517 = words2(t516);
						stj_u32(t398, x59, |j| (x1 as *mut u8).add(t517[j] as usize * 1));
						x67 = t8;
						x68 = 0u32;
						let mut t518 = t398;
						loop {
							let t519 = splat(x68);
							let t520 = clt_r(t519, x43);
							t518 = t518 & t520;
							if !any(&t518) { break; }
							let t521 = splat(x68);
							x69 = i56ad833411b3f4b2(l, lid0, t518, x0, x5, x6, x39, x40, t521);
							let t522 = cat_w(lo(x69), Z2);
							x71 = iff197201f43448af(l, lid0, t518, x0, x5, t522, &mut x70);
							x72 = t8;
							let t523 = x21 + t54;
							let t524 = splat(4u32.wrapping_mul(x68));
							x73 = t523 + t524;
							let t525 = t50 * x73;
							let t526 = x4 + t525;
							let t527 = words2(t526);
							stj_u32(t518, t8, |j| (x1 as *mut u8).add(t527[j] as usize * 1));
							let t528 = ceq_r(x71, t9);
							let t529 = t518 & t528;
							if any(&t529) {
								let t530: R<2>;
								let t531 = bits(&t529);
								if t531.count_ones() <= 2 {
									let t532 = words2(x4);
									let t533 = words2(x73);
									let t534 = words4(x70);
									let mut t535 = [0u32; 8];
									let mut t536 = t531;
									while t536 != 0 {
										let j = t536.trailing_zeros() as usize;
										t536 &= t536 - 1;
										let t537 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t532[j], t533[j], ((t534[8 + j] as u64) << 32 | t534[j] as u64) as i64);
										t535[j] = t537;
									}
									t530 = regs2(t535);
								} else {
									t530 = i54bcb1da4862f156(l, lid0, t529, x1, x4, x73, x70);
								}
								x74 = t530;
								let t538 = cne_r(x74, t1);
								let t539 = cge_r(x74, x21);
								let t540 = t538 & t539;
								let t541 = t529 & t540;
								if any(&t541) {
									x71 = bsl_r(t541, t498, x71);
									let t542 = x74 + t9;
									let t543 = t50 * t542;
									let t544 = x4 + t543;
									let t545 = ix_on(t541, t544);
									let t546 = ld_u32(x1 as *const u8, t545, 1);
									x72 = bsl_r(t541, t546, x72);
								}
								let t547 = t529 & !t540;
								if any(&t547) {
									let t548 = cne_r(x74, t1);
									let t549 = t547 & t548;
									if any(&t549) {
										x71 = bsl_r(t549, t10, x71);
										let t550 = x74 + t9;
										let t551 = t50 * t550;
										let t552 = x4 + t551;
										let t553 = ix_on(t549, t552);
										let t554 = ld_u32(x1 as *const u8, t553, 1);
										x72 = bsl_r(t549, t554, x72);
									}
									let t555 = t547 & !t548;
									{
										let t556 = cne_r(x52, t1);
										let t557 = x8 & t556;
										let t558 = splat(if x68 == 0u32 { u32::MAX } else { 0 });
										let t559 = t557 & t558;
										let t560 = t555 & t559;
										{
											let t561: R<2>;
											let t562 = bits(&t560);
											if t562.count_ones() <= 2 {
												let mut t563 = [0u32; 8];
												let mut t564 = t562;
												while t564 != 0 {
													let j = t564.trailing_zeros() as usize;
													t564 &= t564 - 1;
													let t565 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
													t563[j] = t565;
												}
												t561 = regs2(t563);
											} else {
												let t566 = i1810c14a5cd977f1(l, lid0, t560, 255u32, 255u32, 0u32);
												t561 = splat(t566);
											}
											x72 = bsl_r(t560, t561, x72);
										}
										let t567 = t555 & !t559;
										{
											let t568 = ceq_r(x52, t1);
											let mut t569 = Z2;
											let t570 = t567 & t568;
											let t571 = t567 & !t568;
											{
												let t572 = splat(254u32);
												t569 = bsl_r(t570, t572, t569);
											}
											{
												t569 = bsl_r(t571, x52, t569);
											}
											let t573: R<2>;
											let t574 = bits(&t567);
											if t574.count_ones() <= 2 {
												let t575 = words2(x60);
												let t576 = words2(t569);
												let mut t577 = [0u32; 8];
												let mut t578 = t574;
												while t578 != 0 {
													let j = t578.trailing_zeros() as usize;
													t578 &= t578 - 1;
													let t579 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), t575[j], t576[j], x68);
													t577[j] = t579;
												}
												t573 = regs2(t577);
											} else {
												t573 = ice59b9c68fba87dd(l, lid0, t567, x60, t569, x68);
											}
											x72 = bsl_r(t567, t573, x72);
										}
									}
								}
							}
							let t580 = ceq_r(x71, t10);
							let t581 = ceq_r(x71, t50);
							let t582 = t580 | t581;
							let t583 = ceq_r(x71, t261);
							let t584 = t582 | t583;
							let t585 = t518 & t584;
							{
								let t586 = splat(1u32.wrapping_shl(x68 as u32));
								let t587 = x67 | t586;
								x67 = bsl_r(t585, t587, x67);
							}
							let t588 = t50 * x73;
							let t589 = x4 + t588;
							let t590 = words2(t589);
							stj_u32(t518, x71, |j| (x1 as *mut u8).add(t590[j] as usize * 1));
							let t591 = x73 + t9;
							let t592 = t50 * t591;
							let t593 = x4 + t592;
							let t594 = words2(t593);
							stj_u32(t518, x72, |j| (x1 as *mut u8).add(t594[j] as usize * 1));
							let t595: R<2> = lo(x70);
							let t596 = x73 + t10;
							let t597 = t50 * t596;
							let t598 = x4 + t597;
							let t599 = words2(t598);
							stj_u32(t518, t595, |j| (x1 as *mut u8).add(t599[j] as usize * 1));
							let t600 = shr64(x70, 32u64 as u32);
							let t601: R<2> = lo(t600);
							let t602 = x73 + t498;
							let t603 = t50 * t602;
							let t604 = x4 + t603;
							let t605 = words2(t604);
							stj_u32(t518, t601, |j| (x1 as *mut u8).add(t605[j] as usize * 1));
							let t606 = t518 & live;
							let t607 = x68;
							x68 = x68.wrapping_add(1u32);
						}
						let t608 = splat(7u32);
						let t609 = x21 + t608;
						let t610 = t50 * t609;
						let t611 = x4 + t610;
						let t612 = words2(t611);
						stj_u32(t398, x67, |j| (x1 as *mut u8).add(t612[j] as usize * 1));
						let t613 = t50 * x43;
						let t614 = t54 + t613;
						let t615 = x21 + t614;
						x21 = bsl_r(t398, t615, x21);
						let t616 = ne64(x41, x9);
						let t617 = t398 & t616;
						{
							let t618 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							x23 = bsl_r(t617, t618, x23);
						}
					}
				}
				let t619 = t211 & live;
				let t620 = x33;
				x33 = x33.wrapping_add(1u32);
				t211 = t211 & live;
			}
			if any(&live) {
				let t621 = live & x19;
				if any(&t621) {
					let t622 = t50 * x21;
					let t623 = x4 + t622;
					let t624 = words2(t623);
					stj_u32(t621, t54, |j| (x1 as *mut u8).add(t624[j] as usize * 1));
					let t625: R<2> = lo(x7);
					let t626 = x21 + t9;
					let t627 = t50 * t626;
					let t628 = x4 + t627;
					let t629 = words2(t628);
					stj_u32(t621, t625, |j| (x1 as *mut u8).add(t629[j] as usize * 1));
					let t630 = x21 + t10;
					let t631 = t50 * t630;
					let t632 = x4 + t631;
					let t633 = words2(t632);
					stj_u32(t621, t8, |j| (x1 as *mut u8).add(t633[j] as usize * 1));
					let t634 = splat(3u32);
					let t635 = x21 + t634;
					let t636 = t50 * t635;
					let t637 = x4 + t636;
					let t638 = splat(255u32);
					let t639 = words2(t637);
					stj_u32(t621, t638, |j| (x1 as *mut u8).add(t639[j] as usize * 1));
					let t640 = x21 + t50;
					let t641 = t50 * t640;
					let t642 = x4 + t641;
					let t643 = words2(t642);
					stj_u32(t621, t1, |j| (x1 as *mut u8).add(t643[j] as usize * 1));
					let t644 = splat(5u32);
					let t645 = x21 + t644;
					let t646 = t50 * t645;
					let t647 = x4 + t646;
					let t648 = words2(t647);
					stj_u32(t621, t1, |j| (x1 as *mut u8).add(t648[j] as usize * 1));
					let t649 = splat(6u32);
					let t650 = x21 + t649;
					let t651 = t50 * t650;
					let t652 = x4 + t651;
					let t653 = words2(t652);
					stj_u32(t621, t1, |j| (x1 as *mut u8).add(t653[j] as usize * 1));
					let t654 = splat(7u32);
					let t655 = x21 + t654;
					let t656 = t50 * t655;
					let t657 = x4 + t656;
					let t658 = words2(t657);
					stj_u32(t621, t8, |j| (x1 as *mut u8).add(t658[j] as usize * 1));
					let t659 = x4 + t80;
					let t660 = words2(t659);
					stj_u32(t621, x22, |j| (x1 as *mut u8).add(t660[j] as usize * 1));
					res = bsl_r(t621, t8, res);
					live = live & !t621;
				}
				if any(&live) {
					let t661 = t50 * x21;
					let t662 = x4 + t661;
					let t663 = splat(6u32);
					let t664 = words2(t662);
					stj_u32(live, t663, |j| (x1 as *mut u8).add(t664[j] as usize * 1));
					let t665: R<2> = lo(x7);
					let t666 = x21 + t9;
					let t667 = t50 * t666;
					let t668 = x4 + t667;
					let t669 = words2(t668);
					stj_u32(live, t665, |j| (x1 as *mut u8).add(t669[j] as usize * 1));
					let t670 = x21 + t10;
					let t671 = t50 * t670;
					let t672 = x4 + t671;
					let t673 = words2(t672);
					stj_u32(live, x20, |j| (x1 as *mut u8).add(t673[j] as usize * 1));
					let t674 = splat(3u32);
					let t675 = x21 + t674;
					let t676 = t50 * t675;
					let t677 = x4 + t676;
					let t678 = splat(255u32);
					let t679 = words2(t677);
					stj_u32(live, t678, |j| (x1 as *mut u8).add(t679[j] as usize * 1));
					let t680 = x21 + t50;
					let t681 = t50 * t680;
					let t682 = x4 + t681;
					let t683 = words2(t682);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t683[j] as usize * 1));
					let t684 = splat(5u32);
					let t685 = x21 + t684;
					let t686 = t50 * t685;
					let t687 = x4 + t686;
					let t688 = words2(t687);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t688[j] as usize * 1));
					let t689 = x21 + t663;
					let t690 = t50 * t689;
					let t691 = x4 + t690;
					let t692 = words2(t691);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t692[j] as usize * 1));
					x75 = t8;
					x76 = 0u32;
					let mut t693 = live;
					loop {
						let t694 = splat(x76);
						let t695 = clt_r(t694, x20);
						t693 = t693 & t695;
						if !any(&t693) { break; }
						let t696 = splat64(((-1i32) as i64) as u64);
						let t697 = splat64(((-1i32) as i64) as u64);
						let t698 = splat(x76);
						x77 = i56ad833411b3f4b2(l, lid0, t693, x0, x5, x6, t696, t697, t698);
						let t699 = ceq_r(x77, t1);
						let t700 = t693 & t699;
						{
							res = bsl_r(t700, t54, res);
							live = live & !t700;
						}
						let t701 = t693 & live;
						if any(&t701) {
							let t702 = cat_w(lo(x77), Z2);
							x79 = iff197201f43448af(l, lid0, t701, x0, x5, t702, &mut x78);
							x80 = t8;
							let t703 = x21 + t54;
							let t704 = splat(4u32.wrapping_mul(x76));
							x81 = t703 + t704;
							let t705 = ceq_r(x79, t9);
							let t706 = t701 & t705;
							if any(&t706) {
								let t707: R<2>;
								let t708 = bits(&t706);
								if t708.count_ones() <= 2 {
									let t709 = words2(x4);
									let t710 = words2(x21);
									let t711 = words4(x78);
									let mut t712 = [0u32; 8];
									let mut t713 = t708;
									while t713 != 0 {
										let j = t713.trailing_zeros() as usize;
										t713 &= t713 - 1;
										let t714 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t709[j], t710[j], ((t711[8 + j] as u64) << 32 | t711[j] as u64) as i64);
										t712[j] = t714;
									}
									t707 = regs2(t712);
								} else {
									t707 = i54bcb1da4862f156(l, lid0, t706, x1, x4, x21, x78);
								}
								x82 = t707;
								let t715 = ceq_r(x82, t1);
								let t716 = t706 & t715;
								{
									res = bsl_r(t716, t663, res);
									live = live & !t716;
								}
								let t717 = t706 & live;
								if any(&t717) {
									x79 = bsl_r(t717, t10, x79);
									let t718 = x82 + t9;
									let t719 = t50 * t718;
									let t720 = x4 + t719;
									let t721 = ix_on(t717, t720);
									let t722 = ld_u32(x1 as *const u8, t721, 1);
									x80 = bsl_r(t717, t722, x80);
								}
							}
							let t723 = t701 & !t705;
							if any(&t723) {
								let t724 = ceq_r(x79, t663);
								let t725 = t723 & t724;
								{
									res = bsl_r(t725, t663, res);
									live = live & !t725;
								}
								let t726 = t723 & !t724;
								if any(&t726) {
									let t727 = ceq_r(x79, t8);
									let t728 = t726 & t727;
									{
										res = bsl_r(t728, t54, res);
										live = live & !t728;
									}
								}
							}
							let t729 = t701 & live;
							if any(&t729) {
								let t730 = splat(1u32.wrapping_shl(x76 as u32));
								let t731 = x75 | t730;
								x75 = bsl_r(t729, t731, x75);
								let t732 = t50 * x81;
								let t733 = x4 + t732;
								let t734 = words2(t733);
								stj_u32(t729, x79, |j| (x1 as *mut u8).add(t734[j] as usize * 1));
								let t735 = x81 + t9;
								let t736 = t50 * t735;
								let t737 = x4 + t736;
								let t738 = words2(t737);
								stj_u32(t729, x80, |j| (x1 as *mut u8).add(t738[j] as usize * 1));
								let t739: R<2> = lo(x78);
								let t740 = x81 + t10;
								let t741 = t50 * t740;
								let t742 = x4 + t741;
								let t743 = words2(t742);
								stj_u32(t729, t739, |j| (x1 as *mut u8).add(t743[j] as usize * 1));
								let t744 = shr64(x78, 32u64 as u32);
								let t745: R<2> = lo(t744);
								let t746 = x81 + t674;
								let t747 = t50 * t746;
								let t748 = x4 + t747;
								let t749 = words2(t748);
								stj_u32(t729, t745, |j| (x1 as *mut u8).add(t749[j] as usize * 1));
							}
						}
						let t750 = t693 & live;
						let t751 = x76;
						x76 = x76.wrapping_add(1u32);
						t693 = t693 & live;
					}
					if any(&live) {
						let t752 = splat(7u32);
						let t753 = x21 + t752;
						let t754 = t50 * t753;
						let t755 = x4 + t754;
						let t756 = words2(t755);
						stj_u32(live, x75, |j| (x1 as *mut u8).add(t756[j] as usize * 1));
						let t757 = x4 + t80;
						let t758 = words2(t757);
						stj_u32(live, x22, |j| (x1 as *mut u8).add(t758[j] as usize * 1));
						res = bsl_r(live, t8, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `chains_names_items_inner`.
pub(super) unsafe fn i1a1f824f07bb4a0c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ie72d2c5fae4a2480(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie72d2c5fae4a2480(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `layer_kills`.
pub(super) unsafe fn i1a23bb16be0aab74(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<2>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = ib2681b627c3889d7(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4: R<2>;
		let t5 = bits(&live);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), a0);
				t6[j] = t8;
			}
			t4 = regs2(t6);
		} else {
			let t9 = i155e2e3d3c310fd2(l, lid0, live, a0);
			t4 = splat(t9);
		}
		let t10: R<4>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = words2(x3);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a1, t12[j], 5u32);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
				t13[8 + j] = vgetq_lane_u32::<0>(t15[2]);
			}
			t10 = regs4(t13);
		} else {
			let t16 = splat64(a1 as usize as u64);
			let t17 = splat(5u32);
			t10 = iafb2cfadabd7f763(l, lid0, live, t16, x3, t17);
		}
		let t18: R<2> = lo(t10);
		x4 = t4 + t18;
		let t19: R<4>;
		let t20 = bits(&live);
		if t20.count_ones() <= 2 {
			let t21 = words2(x3);
			let mut t22 = [0u32; 16];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a1, t21[j], 3u32);
				t22[j] = vgetq_lane_u32::<0>(t24[0]);
				t22[8 + j] = vgetq_lane_u32::<0>(t24[2]);
			}
			t19 = regs4(t22);
		} else {
			let t25 = splat64(a1 as usize as u64);
			let t26 = splat(3u32);
			t19 = iafb2cfadabd7f763(l, lid0, live, t25, x3, t26);
		}
		x5 = lo(t19);
		x6 = x4;
		x7 = x4 + x5;
		let mut t27 = live;
		loop {
			let t28 = clt_r(x6, x7);
			t27 = t27 & t28;
			if !any(&t27) { break; }
			let t29 = x6 + x7;
			x8 = R(core::array::from_fn(|r| vshlq_u32(t29[r], vdupq_n_s32(-1))));
			i2dbb1acd05ccc691(l, lid0, t27, a2, 1u32);
			let t30: R<4>;
			let t31 = bits(&t27);
			if t31.count_ones() <= 2 {
				let t32 = words2(x8);
				let mut t33 = [0u32; 16];
				let mut t34 = t31;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a0, t32[j], 1u32);
					t33[j] = vgetq_lane_u32::<0>(t35[0]);
					t33[8 + j] = vgetq_lane_u32::<0>(t35[2]);
				}
				t30 = regs4(t33);
			} else {
				let t36 = splat64(a0 as usize as u64);
				let t37 = splat(1u32);
				t30 = iafb2cfadabd7f763(l, lid0, t27, t36, x8, t37);
			}
			let t38: R<2> = lo(t30);
			let t39 = clt_r(t38, x2);
			let t40 = t27 & t39;
			{
				let t41 = splat(1u32);
				let t42 = x8 + t41;
				x6 = bsl_r(t40, t42, x6);
			}
			let t43 = t27 & !t39;
			{
				x7 = bsl_r(t43, x8, x7);
			}
		}
		let t44 = x4 + x5;
		let t45 = clt_r(x6, t44);
		let t46 = live & t45;
		let mut t47: R<2> = t45;
		if any(&t46) {
			let t48: R<4>;
			let t49 = bits(&t46);
			if t49.count_ones() <= 2 {
				let t50 = words2(x6);
				let mut t51 = [0u32; 16];
				let mut t52 = t49;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a0, t50[j], 1u32);
					t51[j] = vgetq_lane_u32::<0>(t53[0]);
					t51[8 + j] = vgetq_lane_u32::<0>(t53[2]);
				}
				t48 = regs4(t51);
			} else {
				let t54 = splat64(a0 as usize as u64);
				let t55 = splat(1u32);
				t48 = iafb2cfadabd7f763(l, lid0, t46, t54, x6, t55);
			}
			let t56: R<2> = lo(t48);
			let t57 = ceq_r(t56, x2);
			t47 = bsl_r(t46, t57, t47);
		}
		res = bsl_r(live, t47, res);
		live = live & !live;
	}
	res
}

/// `wv_cout`.
#[inline]
pub(super) unsafe fn i1a370c53a8c05385(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = iota(x3);
	let t1 = i37d536e85cd75f23(l, lid0, live, x0, x1, x2, t0, x4);
	let t2 = splat64(x1 as usize as u64);
	let t3 = iac98e9ce7091c25a(l, lid0, live, t2, t1, 4u32);
	res = R(core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(7u32))));
	return res;
}

/// `rl_find`.
pub(super) unsafe fn i1a46d011370c78c3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	let t0 = Z2;
	let t1 = ceq_r(x1, t0);
	let t2 = live & t1;
	{
		let t3 = splat(4294967295u32);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x2 = 0u32;
		let mut t4 = live;
		loop {
			let t5: R<2>;
			let t6 = bits(&t4);
			if t6.count_ones() <= 2 {
				let t7 = words4(x0);
				let mut t8 = [0u32; 8];
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i5970ec8cf571d498(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8);
					t8[j] = t10;
				}
				t5 = regs2(t8);
			} else {
				t5 = i9edaac871c6884e8(l, lid0, t4, x0);
			}
			let t11 = splat(x2);
			let t12 = clt_r(t11, t5);
			t4 = t4 & t12;
			if !any(&t4) { break; }
			let t13: R<2>;
			let t14 = bits(&t4);
			if t14.count_ones() <= 2 {
				let t15 = words4(x0);
				let mut t16 = [0u32; 8];
				let mut t17 = t14;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8, x2, 0u32);
					t16[j] = t18;
				}
				t13 = regs2(t16);
			} else {
				let t19 = splat(x2);
				t13 = iac98e9ce7091c25a(l, lid0, t4, x0, t19, 0u32);
			}
			let t20 = ceq_r(t13, x1);
			let t21 = t4 & t20;
			{
				let t22 = splat(x2);
				res = bsl_r(t21, t22, res);
				live = live & !t21;
			}
			let t23 = t4 & live;
			let t24 = x2;
			x2 = x2.wrapping_add(1u32);
			t4 = t4 & live;
		}
		if any(&live) {
			let t25 = splat(4294967295u32);
			res = bsl_r(live, t25, res);
			live = live & !live;
		}
	}
	res
}

/// `k0_start`.
pub(super) unsafe fn i1a4cb9d486c9f4c4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: R<2>, x4: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(x2);
	let t1 = ceq_r(x3, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = splat((x0.wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *const u32).read_unaligned());
		t2 = bsl_r(t3, t5, t2);
	}
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x1);
				t8[j] = t10;
			}
			t6 = regs2(t8);
		} else {
			let t11 = ia4ac07dfdbc72a06(l, lid0, t4, x1);
			t6 = splat(t11);
		}
		let t12 = splat(8u32);
		let t13 = t12 * x3;
		let t14 = splat(x4);
		let t15 = t13 + t14;
		let t16 = splat(4u32);
		let t17 = t16 * t15;
		let t18 = t6 + t17;
		let t19 = ix_on(t4, t18);
		let t20 = ld_u32(x0 as *const u8, t19, 1);
		t2 = bsl_r(t4, t20, t2);
	}
	res = t2;
	return res;
}

/// `wv_xwalk`.
pub(super) unsafe fn i1a59f80233379df0(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: bool, x3: R<4>, x4: R<2>) -> R<2> {
	let mut x14: u32 = 0;
	let mut x28: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x38: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x29, mut x31, mut x32, mut x33, mut x36, mut x37] = [Z2; 27];
	let [mut x19, mut x30] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 88);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 88);
	let t5 = id903ea0259d66032(l, lid0, live, t4, x1);
	x5 = i1a46d011370c78c3(l, lid0, live, t2, t5);
	let t6 = Z2;
	x6 = t6;
	let t7 = splat(4294967295u32);
	let t8 = ceq_r(x5, t7);
	let t9 = live & t8;
	{
		res = bsl_r(t9, t6, res);
		live = live & !t9;
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 88);
		let t12: R<2>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = words4(t11);
			let t15 = words2(x1);
			let mut t16 = [0u32; 8];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = t18;
			}
			t12 = regs2(t16);
		} else {
			t12 = i781c451ddbdf025e(l, lid0, live, t11, x1);
		}
		let t19 = splat(2u32);
		let t20 = cne_r(t12, t19);
		let t21 = live & t20;
		if any(&t21) {
			let t22 = ix_on(t21, t0);
			let t23 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t22, 88);
			let t24: R<2>;
			let t25 = bits(&t21);
			if t25.count_ones() <= 2 {
				let t26 = words4(t23);
				let t27 = words2(x1);
				let mut t28 = [0u32; 8];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = t30;
				}
				t24 = regs2(t28);
			} else {
				t24 = i781c451ddbdf025e(l, lid0, t21, t23, x1);
			}
			let t31 = ix_on(t21, t0);
			let t32 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t31, 88);
			let t33 = ix_on(t21, t0);
			let t34 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t33, 88);
			let t35 = ix_on(t21, t0);
			let t36 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t35, 88);
			let t37: R<2>;
			let t38 = bits(&t21);
			if t38.count_ones() <= 2 {
				let t39 = words4(t34);
				let t40 = words2(t36);
				let mut t41 = [0u32; 8];
				let mut t42 = t38;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t39[8 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8, t40[j], 2u32);
					t41[j] = t43;
				}
				t37 = regs2(t41);
			} else {
				t37 = i3440cf059c1b5924(l, lid0, t21, t34, t36, t19);
			}
			let t44: R<2> = lo(t37);
			let t45 = t32 + cat_w(t44, Z2);
			let t46 = lda_u32(t45, t21);
			let t47: R<2>;
			let t48 = bits(&t21);
			if t48.count_ones() <= 2 {
				let t49 = words2(x5);
				let t50 = words2(t24);
				let t51 = words2(t46);
				let mut t52 = [0u32; 8];
				let mut t53 = t48;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = i3603d14c3a3e6d86(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t49[j], t50[j], t51[j] as i32);
					t52[j] = t54;
				}
				t47 = regs2(t52);
			} else {
				t47 = i8e04424586032415(l, lid0, t21, x0b, x0i, x5, t24, t46);
			}
			x7 = t47;
			let t55 = ix_on(t21, t0);
			let t56 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t55, 88);
			let t57: R<2>;
			let t58 = bits(&t21);
			if t58.count_ones() <= 2 {
				let t59 = words4(t56);
				let t60 = words2(x5);
				let mut t61 = [0u32; 8];
				let mut t62 = t58;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t64 = i2a5caffcd67de917(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t63, t60[j]);
					t61[j] = t64;
				}
				t57 = regs2(t61);
			} else {
				t57 = ie2683c70c839e9cc(l, lid0, t21, t56, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x8 = t57;
			let t65 = ceq_r(x7, t7);
			let t66 = t21 & t65;
			if any(&t66) {
				let t67 = cne_r(x8, t7);
				let mut t68 = Z2;
				let t69 = t66 & t67;
				let t70 = t66 & !t67;
				if any(&t69) {
					let t71 = ifdaa4f6ff86b7f67(l, lid0, t69, x0b, x0i, x1, x8, x2, x3, x4, t6);
					t68 = bsl_r(t69, t71, t68);
				}
				{
					t68 = bsl_r(t70, t6, t68);
				}
				res = bsl_r(t66, t68, res);
				live = live & !t66;
			}
			let t72 = t21 & live;
			if any(&t72) {
				let t73 = ix_on(t72, t0);
				let t74 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t73, 88);
				let t75: R<2>;
				let t76 = bits(&t72);
				if t76.count_ones() <= 2 {
					let t77 = words4(t74);
					let t78 = words2(x1);
					let mut t79 = [0u32; 8];
					let mut t80 = t76;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j]);
						t79[j] = t81;
					}
					t75 = regs2(t79);
				} else {
					t75 = i781c451ddbdf025e(l, lid0, t72, t74, x1);
				}
				let t82 = splat(4u32);
				x9 = ceq_r(t75, t82);
				let t83 = ix_on(t72, t0);
				let t84 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t83, 88);
				let t85: R<2>;
				let t86 = bits(&t72);
				if t86.count_ones() <= 2 {
					let t87 = words4(t84);
					let t88 = words2(x5);
					let mut t89 = [0u32; 8];
					let mut t90 = t86;
					while t90 != 0 {
						let j = t90.trailing_zeros() as usize;
						t90 &= t90 - 1;
						let t91 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t87[8 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, t88[j], 2u32);
						t89[j] = t91;
					}
					t85 = regs2(t89);
				} else {
					t85 = iac98e9ce7091c25a(l, lid0, t72, t84, x5, 2u32);
				}
				x10 = t85;
				let t92 = ceq_r(x10, t7);
				let t93 = x9 & t92;
				let t94 = t72 & t93;
				{
					res = bsl_r(t94, t6, res);
					live = live & !t94;
				}
				let t95 = t72 & live;
				if any(&t95) {
					let mut t96 = Z2;
					let t97 = t95 & x9;
					let t98 = t95 & !x9;
					if any(&t97) {
						let t99 = ix_on(t97, t0);
						let t100 = ld_u64(x0b as *const u8, t99, 88);
						let t101: R<2>;
						let t102 = bits(&t97);
						if t102.count_ones() <= 2 {
							let t103 = words4(t100);
							let t104 = words2(x10);
							let mut t105 = [0u32; 8];
							let mut t106 = t102;
							while t106 != 0 {
								let j = t106.trailing_zeros() as usize;
								t106 &= t106 - 1;
								let t107 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t103[8 + j] as u64) << 32 | t103[j] as u64) as usize as *const u8, t104[j]);
								t105[j] = vgetq_lane_u32::<0>(t107[0]);
							}
							t101 = regs2(t105);
						} else {
							t101 = icc4964c5f18c2c5d(l, lid0, t97, t100, x10);
						}
						t96 = bsl_r(t97, t101, t96);
					}
					{
						t96 = bsl_r(t98, t6, t96);
					}
					x11 = t96;
					let t108 = ix_on(t95, t0);
					let t109 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t108, 88);
					let t110: R<2>;
					let t111 = bits(&t95);
					if t111.count_ones() <= 2 {
						let t112 = words4(t109);
						let t113 = words2(x5);
						let mut t114 = [0u32; 8];
						let mut t115 = t111;
						while t115 != 0 {
							let j = t115.trailing_zeros() as usize;
							t115 &= t115 - 1;
							let t116: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t117 = i2a5caffcd67de917(l, lid0, splat(u32::MAX), ((t112[8 + j] as u64) << 32 | t112[j] as u64) as usize as *const u8, t116, t113[j]);
							t114[j] = t117;
						}
						t110 = regs2(t114);
					} else {
						t110 = ie2683c70c839e9cc(l, lid0, t95, t109, x0b.wrapping_add(40u64 as usize), x0i, x5);
					}
					x12 = t110;
					let t118 = ix_on(t95, t0);
					let t119 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t118, 88);
					let t120: R<2>;
					let t121 = bits(&t95);
					if t121.count_ones() <= 2 {
						let t122 = words4(t119);
						let t123 = words2(x1);
						let mut t124 = [0u32; 8];
						let mut t125 = t121;
						while t125 != 0 {
							let j = t125.trailing_zeros() as usize;
							t125 &= t125 - 1;
							let t126 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t122[8 + j] as u64) << 32 | t122[j] as u64) as usize as *const u8, t123[j]);
							t124[j] = t126;
						}
						t120 = regs2(t124);
					} else {
						t120 = i781c451ddbdf025e(l, lid0, t95, t119, x1);
					}
					let t127 = splat(3u32);
					let t128 = ceq_r(t120, t127);
					let t129 = t95 & t128;
					let mut t130: R<2> = t128;
					if any(&t129) {
						let t131 = ix_on(t129, t0);
						let t132 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t131, 88);
						let t133 = ix_on(t129, t0);
						let t134 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t133, 88);
						let t135 = ix_on(t129, t0);
						let t136 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t135, 88);
						let t137: R<2>;
						let t138 = bits(&t129);
						if t138.count_ones() <= 2 {
							let t139 = words4(t134);
							let t140 = words2(t136);
							let mut t141 = [0u32; 8];
							let mut t142 = t138;
							while t142 != 0 {
								let j = t142.trailing_zeros() as usize;
								t142 &= t142 - 1;
								let t143 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t139[8 + j] as u64) << 32 | t139[j] as u64) as usize as *const u8, t140[j], 2u32);
								t141[j] = t143;
							}
							t137 = regs2(t141);
						} else {
							t137 = i3440cf059c1b5924(l, lid0, t129, t134, t136, t19);
						}
						let t144: R<2> = lo(t137);
						let t145 = t132 + cat_w(t144, Z2);
						let t146 = lda_u32(t145, t129);
						let t147 = splat(0i32 as u32);
						let t148: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t146[r]), vreinterpretq_s32_u32(t147[r]))));
						t130 = bsl_r(t129, t148, t130);
					}
					x13 = t130;
					let t149 = i7276ddc3f84b493f(l, lid0, t95, x0b, x0i, x1, x5, x7);
					let t150 = bits(&t95);
					if t150.count_ones() <= 2 {
						let t151 = words2(x5);
						let t152 = words2(x12);
						let mut t153 = t150;
						while t153 != 0 {
							let j = t153.trailing_zeros() as usize;
							t153 &= t153 - 1;
							let t154: *const u8 = ((t149.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
							i7bd63c3f12c00107(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t154, t151[j], t152[j]);
						}
					} else {
						let t155 = iota(0u32);
						let t156: R<2> = R(core::array::from_fn(|r| vmulq_u32(t155[r], vdupq_n_u32(200))));
						let t157: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t155[r], vdupq_n_u32(200))));
						let t158 = cat_w(lo(t156), lo(t157));
						let t159 = splat64((t149.as_ptr() as *const u8) as usize as u64) + t158;
						let t160 = cat_w(lo(t159), hi(t159));
						i6b5c6028d9e8cefb(l, lid0, t95, x0b, x0i, t160, x5, x12);
					}
					x15 = i840139ea1bf638e4(l, lid0, t95, t149.as_ptr() as *const u8, 0u32);
					let mut t161 = t95;
					loop {
						let t162 = cne_r(x15, t7);
						t161 = t161 & t162;
						if !any(&t161) { break; }
						let mut t163 = Z2;
						let t164 = t161 & x9;
						let mut t165: R<2> = x9;
						if any(&t164) {
							let t166 = cge_r(x15, x11);
							let t167 = t164 & !t166;
							let mut t168: R<2> = t166;
							if any(&t167) {
								let t169 = ix_on(t167, t0);
								let t170 = ld_u64(x0b as *const u8, t169, 88);
								let t171 = ifd16ebe0544f57d1(l, lid0, t167, t170, x10, x15);
								let t172 = !t171;
								t168 = bsl_r(t167, t172, t168);
							}
							t165 = bsl_r(t164, t168, t165);
						}
						let t173 = t161 & t165;
						if any(&t173) {
							t163 = t163 | t173;
						}
						let t174: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t161[r], live[r]), t163[r])));
						if any(&t174) {
							let t175 = i80ae316e508abd98(l, lid0, t174, x0b, x0i, x1, x5, x7, x15);
							let t176 = !t175;
							let t177 = t174 & t176;
							if any(&t177) {
								t163 = t163 | t177;
							}
							let t178: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t174[r], live[r]), t163[r])));
							if any(&t178) {
								let t179 = cne_r(x12, t7);
								let t180 = t178 & t179;
								let mut t181: R<2> = t179;
								if any(&t180) {
									let t182 = ix_on(t180, t0);
									let t183 = ld_u64(x0b as *const u8, t182, 88);
									let t184 = ix_on(t180, t0);
									let t185 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t184, 88);
									let t186 = i6e4c7b54fd6805c9(l, lid0, t180, t183, t185, x0b.wrapping_add(40u64 as usize), x0i, x5, x12, x7, x15, x13);
									let t187 = !t186;
									t181 = bsl_r(t180, t187, t181);
								}
								let t188 = t178 & t181;
								if any(&t188) {
									t163 = t163 | t188;
								}
								let t189: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t178[r], live[r]), t163[r])));
								if any(&t189) {
									let t190: R<2>;
									let t191 = bits(&t189);
									if t191.count_ones() <= 2 {
										let t192 = words2(x1);
										let t193 = words2(x15);
										let t194 = words4(x3);
										let t195 = words2(x4);
										let t196 = words2(x6);
										let mut t197 = [0u32; 8];
										let mut t198 = t191;
										while t198 != 0 {
											let j = t198.trailing_zeros() as usize;
											t198 &= t198 - 1;
											let t199 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t192[j], t193[j], 1i32, ((t194[8 + j] as u64) << 32 | t194[j] as u64) as usize as *const u8, t195[j], t196[j]);
											t197[j] = t199;
										}
										t190 = regs2(t197);
									} else {
										let t200 = splat(1i32 as u32);
										t190 = i4bf9c5552f1e3c80(l, lid0, t189, x0b, x0i, x1, x15, t200, x3, x4, x6);
									}
									x6 = bsl_r(t189, t190, x6);
									if x2 {
										res = bsl_r(t189, x6, res);
										live = live & !t189;
									}
								}
							}
						}
						let t201 = t161 & live;
						let t202 = i840139ea1bf638e4(l, lid0, t201, t149.as_ptr() as *const u8, 0u32);
						x15 = bsl_r(t201, t202, x15);
						t161 = t161 & live;
					}
					let t203 = t95 & live;
					if any(&t203) {
						let t204 = cne_r(x12, t7);
						let mut t205 = Z2;
						let t206 = t203 & t204;
						let t207 = t203 & !t204;
						if any(&t206) {
							let t208 = ifdaa4f6ff86b7f67(l, lid0, t206, x0b, x0i, x1, x12, x2, x3, x4, x6);
							t205 = bsl_r(t206, t208, t205);
						}
						{
							t205 = bsl_r(t207, x6, t205);
						}
						res = bsl_r(t203, t205, res);
						live = live & !t203;
					}
				}
			}
		}
		if any(&live) {
			let t209 = ix_on(live, t0);
			let t210 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t209, 88);
			let t211: R<2>;
			let t212 = bits(&live);
			if t212.count_ones() <= 2 {
				let t213 = words4(t210);
				let t214 = words2(x5);
				let mut t215 = [0u32; 8];
				let mut t216 = t212;
				while t216 != 0 {
					let j = t216.trailing_zeros() as usize;
					t216 &= t216 - 1;
					let t217: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t218 = i7c39b2c8a27be3d3(l, lid0, splat(u32::MAX), ((t213[8 + j] as u64) << 32 | t213[j] as u64) as usize as *const u8, t217, t214[j]);
					t215[j] = t218;
				}
				t211 = regs2(t215);
			} else {
				t211 = iefb6063232ccadc4(l, lid0, live, t210, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x16 = t211;
			let t219 = cne_r(x16, t7);
			let t220 = live & t219;
			if any(&t220) {
				let t221: R<2>;
				let t222 = bits(&t220);
				if t222.count_ones() <= 2 {
					let t223 = words2(x16);
					let mut t224 = [0u32; 8];
					let mut t225 = t222;
					while t225 != 0 {
						let j = t225.trailing_zeros() as usize;
						t225 &= t225 - 1;
						let t226: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t227 = i96e579cacd6ed857(l, lid0, splat(u32::MAX), t226, t223[j]);
						t224[j] = t227;
					}
					t221 = regs2(t224);
				} else {
					t221 = id2bda353cec2ecde(l, lid0, t220, x0b.wrapping_add(40u64 as usize), x0i, x16);
				}
				x17 = t221;
				let t228: R<2>;
				let t229 = bits(&t220);
				if t229.count_ones() <= 2 {
					let t230 = words2(x16);
					let mut t231 = [0u32; 8];
					let mut t232 = t229;
					while t232 != 0 {
						let j = t232.trailing_zeros() as usize;
						t232 &= t232 - 1;
						let t233: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t234 = i630fa43a8988e92a(l, lid0, splat(u32::MAX), t233, t230[j]);
						t231[j] = t234;
					}
					t228 = regs2(t231);
				} else {
					t228 = id2acff592ca82b37(l, lid0, t220, x0b.wrapping_add(40u64 as usize), x0i, x16);
				}
				x18 = t228;
				let t235 = cge_r(x17, x18);
				let t236 = t220 & t235;
				{
					res = bsl_r(t236, t6, res);
					live = live & !t236;
				}
				let t237 = t220 & live;
				if any(&t237) {
					let t238 = ix_on(t237, t0);
					let t239 = ld_u64(x0b as *const u8, t238, 88);
					let t240: R<4>;
					let t241 = bits(&t237);
					if t241.count_ones() <= 2 {
						let t242 = words4(t239);
						let t243 = words2(x16);
						let mut t244 = [0u32; 16];
						let mut t245 = t241;
						while t245 != 0 {
							let j = t245.trailing_zeros() as usize;
							t245 &= t245 - 1;
							let t246: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t247 = i1ad727a5708afe63(l, lid0, splat(u32::MAX), ((t242[8 + j] as u64) << 32 | t242[j] as u64) as usize as *const u8, t246, t243[j]);
							let t248: u64 = t247 as usize as u64;
							t244[j] = t248 as u32;
							t244[8 + j] = (t248 >> 32) as u32;
						}
						t240 = regs4(t244);
					} else {
						t240 = ie66122626463e28e(l, lid0, t237, t239, x0b.wrapping_add(40u64 as usize), x0i, x16);
					}
					x19 = t240;
					let t249 = addrs_w(x19, t237);
					x20 = x17;
					let mut t250 = t237;
					loop {
						let t251 = clt_r(x20, x18);
						t250 = t250 & t251;
						if !any(&t250) { break; }
						let mut t252 = Z2;
						let t253 = ix_on(t250, t0);
						let t254 = ld_u64(x0b as *const u8, t253, 88);
						let t255: R<4>;
						let t256 = bits(&t250);
						if t256.count_ones() <= 2 {
							let t257 = words4(t254);
							let mut t258 = [0u32; 16];
							let mut t259 = t256;
							while t259 != 0 {
								let j = t259.trailing_zeros() as usize;
								t259 &= t259 - 1;
								let t260 = id5db5c6602de181a(l, lid0, splat(u32::MAX), ((t257[8 + j] as u64) << 32 | t257[j] as u64) as usize as *const u8);
								let t261: u64 = t260 as usize as u64;
								t258[j] = t261 as u32;
								t258[8 + j] = (t261 >> 32) as u32;
							}
							t255 = regs4(t258);
						} else {
							t255 = i2f5f39f1efc582e8(l, lid0, t250, t254);
						}
						i2d4adda9c378ce6a(l, lid0, t250, t255, 1u32);
						let t262 = if76d06749069cfd4(l, lid0, t250, x0b, x0i, x1, x19, x20);
						let t263 = !t262;
						let t264 = t250 & t263;
						if any(&t264) {
							t252 = t252 | t264;
						}
						let t265: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t250[r], live[r]), t252[r])));
						if any(&t265) {
							let t266: R<2>;
							let t267 = bits(&t265);
							if t267.count_ones() <= 2 {
								let t268 = words4(x19);
								let t269 = words2(x20);
								let mut t270 = [0u32; 8];
								let mut t271 = t267;
								while t271 != 0 {
									let j = t271.trailing_zeros() as usize;
									t271 &= t271 - 1;
									let t272 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t268[8 + j] as u64) << 32 | t268[j] as u64) as usize as *const u8, t269[j]);
									t270[j] = t272 as u32;
								}
								t266 = regs2(t270);
							} else {
								t266 = i3a9a1e2bf6fa96be(l, lid0, t265, x19, x20);
							}
							let t273: R<2>;
							let t274 = bits(&t265);
							if t274.count_ones() <= 2 {
								let t275 = words2(x1);
								let t276 = words2(x20);
								let t277 = words2(t266);
								let t278 = words4(x3);
								let t279 = words2(x4);
								let t280 = words2(x6);
								let mut t281 = [0u32; 8];
								let mut t282 = t274;
								while t282 != 0 {
									let j = t282.trailing_zeros() as usize;
									t282 &= t282 - 1;
									let t283 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t275[j], t276[j], t277[j] as i32, ((t278[8 + j] as u64) << 32 | t278[j] as u64) as usize as *const u8, t279[j], t280[j]);
									t281[j] = t283;
								}
								t273 = regs2(t281);
							} else {
								t273 = i4bf9c5552f1e3c80(l, lid0, t265, x0b, x0i, x1, x20, t266, x3, x4, x6);
							}
							x6 = bsl_r(t265, t273, x6);
							if x2 {
								res = bsl_r(t265, x6, res);
								live = live & !t265;
							}
						}
						let t284 = t250 & live;
						let t285 = x20;
						x20 = x20 - t284;
						t250 = t250 & live;
					}
					let t286 = t237 & live;
					if any(&t286) {
						res = bsl_r(t286, x6, res);
						live = live & !t286;
					}
				}
			}
			if any(&live) {
				let t287: R<2>;
				let t288 = bits(&live);
				if t288.count_ones() <= 2 {
					let mut t289 = [0u32; 8];
					let mut t290 = t288;
					while t290 != 0 {
						let j = t290.trailing_zeros() as usize;
						t290 &= t290 - 1;
						let t291: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t292 = i42e73497ad22bcfd(l, lid0, splat(u32::MAX), t291);
						t289[j] = if t292 { u32::MAX } else { 0 };
					}
					t287 = regs2(t289);
				} else {
					t287 = i794d36bde36f8a6e(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t293 = !t287;
				let t294 = live & t293;
				{
					res = bsl_r(t294, t6, res);
					live = live & !t294;
				}
				if any(&live) {
					let t295 = ix_on(live, t0);
					let t296 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t295, 88);
					let t297: R<2>;
					let t298 = bits(&live);
					if t298.count_ones() <= 2 {
						let t299 = words4(t296);
						let t300 = words2(x5);
						let mut t301 = [0u32; 8];
						let mut t302 = t298;
						while t302 != 0 {
							let j = t302.trailing_zeros() as usize;
							t302 &= t302 - 1;
							let t303 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t299[8 + j] as u64) << 32 | t299[j] as u64) as usize as *const u8, t300[j], 2u32);
							t301[j] = t303;
						}
						t297 = regs2(t301);
					} else {
						t297 = iac98e9ce7091c25a(l, lid0, live, t296, x5, 2u32);
					}
					x21 = bsl_r(live, t297, x21);
					let t304 = ix_on(live, t0);
					let t305 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t304, 88);
					let t306: R<2>;
					let t307 = bits(&live);
					if t307.count_ones() <= 2 {
						let t308 = words4(t305);
						let t309 = words2(x5);
						let mut t310 = [0u32; 8];
						let mut t311 = t307;
						while t311 != 0 {
							let j = t311.trailing_zeros() as usize;
							t311 &= t311 - 1;
							let t312 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t308[8 + j] as u64) << 32 | t308[j] as u64) as usize as *const u8, t309[j], 3u32);
							t310[j] = t312;
						}
						t306 = regs2(t310);
					} else {
						t306 = iac98e9ce7091c25a(l, lid0, live, t305, x5, 3u32);
					}
					x22 = t306;
					let t313 = ix_on(live, t0);
					let t314 = ld_u64(x0b as *const u8, t313, 88);
					let t315: R<2>;
					let t316 = bits(&live);
					if t316.count_ones() <= 2 {
						let t317 = words4(t314);
						let t318 = words2(x21);
						let mut t319 = [0u32; 8];
						let mut t320 = t316;
						while t320 != 0 {
							let j = t320.trailing_zeros() as usize;
							t320 &= t320 - 1;
							let t321 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t317[8 + j] as u64) << 32 | t317[j] as u64) as usize as *const u8, t318[j]);
							t319[j] = vgetq_lane_u32::<0>(t321[0]);
						}
						t315 = regs2(t319);
					} else {
						t315 = icc4964c5f18c2c5d(l, lid0, live, t314, x21);
					}
					x23 = t315;
					let t322 = ix_on(live, t0);
					let t323 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t322, 88);
					let t324: R<2>;
					let t325 = bits(&live);
					if t325.count_ones() <= 2 {
						let t326 = words4(t323);
						let t327 = words2(x1);
						let mut t328 = [0u32; 8];
						let mut t329 = t325;
						while t329 != 0 {
							let j = t329.trailing_zeros() as usize;
							t329 &= t329 - 1;
							let t330 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), ((t326[8 + j] as u64) << 32 | t326[j] as u64) as usize as *const u8, t327[j]);
							t328[j] = if t330 { u32::MAX } else { 0 };
						}
						t324 = regs2(t328);
					} else {
						t324 = i263e13c2604cb973(l, lid0, live, t323, x1);
					}
					let mut t331 = Z2;
					let t332 = live & t324;
					let t333 = live & !t324;
					{
						let t334 = splat((-1i32) as u32);
						t331 = bsl_r(t332, t334, t331);
					}
					{
						let t335 = splat(1i32 as u32);
						t331 = bsl_r(t333, t335, t331);
					}
					x24 = t331;
					let t336: R<2>;
					let t337 = bits(&live);
					if t337.count_ones() <= 2 {
						let mut t338 = [0u32; 8];
						let mut t339 = t337;
						while t339 != 0 {
							let j = t339.trailing_zeros() as usize;
							t339 &= t339 - 1;
							let t340 = ife18e799b38e75b0(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)));
							t338[j] = vgetq_lane_u32::<0>(t340[0]);
						}
						t336 = regs2(t338);
					} else {
						t336 = i48b4841372ac79e4(l, lid0, live, x0b, x0i);
					}
					x25 = bsl_r(live, t336, x25);
					let t341: R<2>;
					let t342 = bits(&live);
					if t342.count_ones() <= 2 {
						let t343 = words2(x24);
						let t344 = words2(x25);
						let mut t345 = [0u32; 8];
						let mut t346 = t342;
						while t346 != 0 {
							let j = t346.trailing_zeros() as usize;
							t346 &= t346 - 1;
							let t347: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t348 = i3bf1a4d00f9b7fff(l, lid0, splat(u32::MAX), t347, t343[j] as i32, t344[j] != 0);
							t345[j] = if t348 { u32::MAX } else { 0 };
						}
						t341 = regs2(t345);
					} else {
						t341 = icf08129370bd50b9(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x24, x25);
					}
					x26 = t341;
					let t349: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
					let t350: R<2>;
					let t351 = bits(&live);
					if t351.count_ones() <= 2 {
						let t352 = words2(t349);
						let t353 = words2(x25);
						let mut t354 = [0u32; 8];
						let mut t355 = t351;
						while t355 != 0 {
							let j = t355.trailing_zeros() as usize;
							t355 &= t355 - 1;
							let t356: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t357 = i3bf1a4d00f9b7fff(l, lid0, splat(u32::MAX), t356, t352[j] as i32, t353[j] != 0);
							t354[j] = if t357 { u32::MAX } else { 0 };
						}
						t350 = regs2(t354);
					} else {
						t350 = icf08129370bd50b9(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t349, x25);
					}
					x27 = t350;
					let t358 = ceq_r(x22, t7);
					let t359 = live & t358;
					if any(&t359) {
						let t360 = ceq_r(x21, t7);
						let t361 = !x27;
						let t362 = t360 | t361;
						let t363 = t359 & t362;
						{
							res = bsl_r(t363, t6, res);
							live = live & !t363;
						}
						let t364 = t359 & live;
						if any(&t364) {
							let t365 = ix_on(t364, t0);
							let t366 = ld_u64(x0b as *const u8, t365, 88);
							let t367 = i861fa077bfc2d100(l, lid0, t364, t366, x21);
							x29 = i840139ea1bf638e4(l, lid0, t364, t367.as_ptr() as *const u8, 0u32);
							let mut t368 = t364;
							loop {
								let t369 = cne_r(x29, t7);
								t368 = t368 & t369;
								if !any(&t368) { break; }
								let mut t370 = Z2;
								let t371 = i80ae316e508abd98(l, lid0, t368, x0b, x0i, x1, x5, x21, x29);
								let t372 = !t371;
								let t373 = t368 & !t372;
								let mut t374: R<2> = t372;
								if any(&t373) {
									let t375 = i3573e3529697c732(l, lid0, t373, x0b, x0i, x1, x5, x29, -1i32);
									let t376 = !t375;
									t374 = bsl_r(t373, t376, t374);
								}
								let t377 = t368 & t374;
								if any(&t377) {
									t370 = t370 | t377;
								}
								let t378: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t368[r], live[r]), t370[r])));
								if any(&t378) {
									let t379: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
									let t380: R<2>;
									let t381 = bits(&t378);
									if t381.count_ones() <= 2 {
										let t382 = words2(x1);
										let t383 = words2(x29);
										let t384 = words2(t379);
										let t385 = words4(x3);
										let t386 = words2(x4);
										let t387 = words2(x6);
										let mut t388 = [0u32; 8];
										let mut t389 = t381;
										while t389 != 0 {
											let j = t389.trailing_zeros() as usize;
											t389 &= t389 - 1;
											let t390 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t382[j], t383[j], t384[j] as i32, ((t385[8 + j] as u64) << 32 | t385[j] as u64) as usize as *const u8, t386[j], t387[j]);
											t388[j] = t390;
										}
										t380 = regs2(t388);
									} else {
										t380 = i4bf9c5552f1e3c80(l, lid0, t378, x0b, x0i, x1, x29, t379, x3, x4, x6);
									}
									x6 = bsl_r(t378, t380, x6);
									if x2 {
										res = bsl_r(t378, x6, res);
										live = live & !t378;
									}
								}
								let t391 = t368 & live;
								let t392 = i840139ea1bf638e4(l, lid0, t391, t367.as_ptr() as *const u8, 0u32);
								x29 = bsl_r(t391, t392, x29);
								t368 = t368 & live;
							}
							let t393 = t364 & live;
							if any(&t393) {
								res = bsl_r(t393, x6, res);
								live = live & !t393;
							}
						}
					}
					if any(&live) {
						let t394 = ix_on(live, t0);
						let t395 = ld_u64(x0b as *const u8, t394, 88);
						let t396: R<4>;
						let t397 = bits(&live);
						if t397.count_ones() <= 2 {
							let t398 = words4(t395);
							let mut t399 = [0u32; 16];
							let mut t400 = t397;
							while t400 != 0 {
								let j = t400.trailing_zeros() as usize;
								t400 &= t400 - 1;
								let t401 = id5db5c6602de181a(l, lid0, splat(u32::MAX), ((t398[8 + j] as u64) << 32 | t398[j] as u64) as usize as *const u8);
								let t402: u64 = t401 as usize as u64;
								t399[j] = t402 as u32;
								t399[8 + j] = (t402 >> 32) as u32;
							}
							t396 = regs4(t399);
						} else {
							t396 = i2f5f39f1efc582e8(l, lid0, live, t395);
						}
						x30 = t396;
						let t403 = addrs_w(x30, live);
						x31 = bsl_r(live, x23, x31);
						let mut t404 = Z2;
						let t405 = live & x26;
						let t406 = live & !x26;
						if any(&t405) {
							let t407 = ix_on(t405, t0);
							let t408 = ld_u64(x0b as *const u8, t407, 88);
							let t409: R<2>;
							let t410 = bits(&t405);
							if t410.count_ones() <= 2 {
								let t411 = words4(t408);
								let t412 = words2(x22);
								let mut t413 = [0u32; 8];
								let mut t414 = t410;
								while t414 != 0 {
									let j = t414.trailing_zeros() as usize;
									t414 &= t414 - 1;
									let t415 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t411[8 + j] as u64) << 32 | t411[j] as u64) as usize as *const u8, t412[j]);
									t413[j] = vgetq_lane_u32::<0>(t415[0]);
								}
								t409 = regs2(t413);
							} else {
								t409 = icc4964c5f18c2c5d(l, lid0, t405, t408, x22);
							}
							t404 = bsl_r(t405, t409, t404);
						}
						{
							t404 = bsl_r(t406, x23, t404);
						}
						x32 = bsl_r(live, t404, x32);
						let mut t416 = live;
						loop {
							let t417 = clt_r(x31, x32);
							t416 = t416 & t417;
							if !any(&t416) { break; }
							let mut t418 = Z2;
							i2d4adda9c378ce6a(l, lid0, t416, x30, 1u32);
							let t419 = ix_on(t416, t0);
							let t420 = ld_u64(x0b as *const u8, t419, 88);
							let t421 = ifd16ebe0544f57d1(l, lid0, t416, t420, x22, x31);
							let t422 = !t421;
							let t423 = t416 & !t422;
							let mut t424: R<2> = t422;
							if any(&t423) {
								let t425 = i80ae316e508abd98(l, lid0, t423, x0b, x0i, x1, x5, x22, x31);
								let t426 = !t425;
								t424 = bsl_r(t423, t426, t424);
							}
							let t427 = t416 & !t424;
							let mut t428: R<2> = t424;
							if any(&t427) {
								let t429 = i3573e3529697c732(l, lid0, t427, x0b, x0i, x1, x5, x31, 1i32);
								let t430 = !t429;
								t428 = bsl_r(t427, t430, t428);
							}
							let t431 = t416 & t428;
							if any(&t431) {
								t418 = t418 | t431;
							}
							let t432: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t416[r], live[r]), t418[r])));
							if any(&t432) {
								let t433: R<2>;
								let t434 = bits(&t432);
								if t434.count_ones() <= 2 {
									let t435 = words2(x1);
									let t436 = words2(x31);
									let t437 = words2(x24);
									let t438 = words4(x3);
									let t439 = words2(x4);
									let t440 = words2(x6);
									let mut t441 = [0u32; 8];
									let mut t442 = t434;
									while t442 != 0 {
										let j = t442.trailing_zeros() as usize;
										t442 &= t442 - 1;
										let t443 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t435[j], t436[j], t437[j] as i32, ((t438[8 + j] as u64) << 32 | t438[j] as u64) as usize as *const u8, t439[j], t440[j]);
										t441[j] = t443;
									}
									t433 = regs2(t441);
								} else {
									t433 = i4bf9c5552f1e3c80(l, lid0, t432, x0b, x0i, x1, x31, x24, x3, x4, x6);
								}
								x6 = bsl_r(t432, t433, x6);
								if x2 {
									res = bsl_r(t432, x6, res);
									live = live & !t432;
								}
							}
							let t444 = t416 & live;
							let t445 = x31;
							x31 = x31 - t444;
							t416 = t416 & live;
						}
						if any(&live) {
							let t446 = ceq_r(x21, t7);
							let t447 = !x27;
							let t448 = t446 | t447;
							let t449 = live & t448;
							{
								res = bsl_r(t449, x6, res);
								live = live & !t449;
							}
							if any(&live) {
								x33 = bsl_r(live, x22, x33);
								let mut t450 = live;
								loop {
									let t451 = cne_r(x33, t7);
									let t452 = cne_r(x33, x21);
									let t453 = t451 & t452;
									t450 = t450 & t453;
									if !any(&t450) { break; }
									let t454 = ix_on(t450, t0);
									let t455 = ld_u64(x0b as *const u8, t454, 88);
									let t456 = ief9a5e5d927dcf60(l, lid0, t450, t455, x33);
									let t457 = iota(0u32);
									let t458 = ix_on(t450, t457);
									let t459 = ld_u32((t456.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t458, 80);
									x33 = bsl_r(t450, t459, x33);
								}
								let t460 = ceq_r(x33, x21);
								let t461 = live & t460;
								if any(&t461) {
									x33 = x22;
									let mut t462 = t461;
									loop {
										let t463 = cne_r(x33, x21);
										t462 = t462 & t463;
										if !any(&t462) { break; }
										let mut t464 = Z2;
										let t465 = ix_on(t462, t0);
										let t466 = ld_u64(x0b as *const u8, t465, 88);
										let t467 = ief9a5e5d927dcf60(l, lid0, t462, t466, x33);
										x35 = 0u32;
										let t468: R<2>;
										let t469 = bits(&t462);
										if t469.count_ones() <= 2 {
											let mut t470 = [0u32; 8];
											let mut t471 = t469;
											while t471 != 0 {
												let j = t471.trailing_zeros() as usize;
												t471 &= t471 - 1;
												let t472: *const u8 = ((t467.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
												let t473 = i81b359a77dc94dac(l, lid0, splat(u32::MAX), t472);
												t470[j] = t473;
											}
											t468 = regs2(t470);
										} else {
											t468 = i3236d08c000a06c2(l, lid0, t462, t467.as_ptr() as *const u8, 0u32);
										}
										x36 = t468;
										let mut t474 = t462;
										loop {
											let t475 = splat(x35);
											let t476 = clt_r(t475, x36);
											t474 = t474 & t476;
											if !any(&t474) { break; }
											let mut t477 = Z2;
											i2d4adda9c378ce6a(l, lid0, t474, x30, 1u32);
											let t478 = ix_on(t474, t0);
											let t479 = ld_u64(x0b as *const u8, t478, 88);
											let t480 = splat(x35);
											x37 = ib40858c6cd8936f6(l, lid0, t474, t479, t467.as_ptr() as *const u8, 0u32, t480);
											let t481 = ceq_r(x37, t7);
											let t482 = cge_r(x37, x23);
											let t483 = t481 | t482;
											let t484 = t474 & !t483;
											let mut t485: R<2> = t483;
											if any(&t484) {
												let t486 = ix_on(t484, t0);
												let t487 = ld_u64(x0b as *const u8, t486, 88);
												let t488 = iota(0u32);
												let t489 = ix_on(t484, t488);
												let t490 = ld_u32((t467.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t489, 80);
												let t491 = ifd16ebe0544f57d1(l, lid0, t484, t487, t490, x37);
												let t492 = !t491;
												t485 = bsl_r(t484, t492, t485);
											}
											let t493 = t474 & !t485;
											let mut t494: R<2> = t485;
											if any(&t493) {
												let t495 = i80ae316e508abd98(l, lid0, t493, x0b, x0i, x1, x5, x21, x37);
												let t496 = !t495;
												t494 = bsl_r(t493, t496, t494);
											}
											let t497 = t474 & !t494;
											let mut t498: R<2> = t494;
											if any(&t497) {
												let t499 = i3573e3529697c732(l, lid0, t497, x0b, x0i, x1, x5, x37, -1i32);
												let t500 = !t499;
												t498 = bsl_r(t497, t500, t498);
											}
											let t501 = t474 & t498;
											if any(&t501) {
												t477 = t477 | t501;
											}
											let t502: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t474[r], live[r]), t477[r])));
											if any(&t502) {
												let t503: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
												let t504: R<2>;
												let t505 = bits(&t502);
												if t505.count_ones() <= 2 {
													let t506 = words2(x1);
													let t507 = words2(x37);
													let t508 = words2(t503);
													let t509 = words4(x3);
													let t510 = words2(x4);
													let t511 = words2(x6);
													let mut t512 = [0u32; 8];
													let mut t513 = t505;
													while t513 != 0 {
														let j = t513.trailing_zeros() as usize;
														t513 &= t513 - 1;
														let t514 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t506[j], t507[j], t508[j] as i32, ((t509[8 + j] as u64) << 32 | t509[j] as u64) as usize as *const u8, t510[j], t511[j]);
														t512[j] = t514;
													}
													t504 = regs2(t512);
												} else {
													t504 = i4bf9c5552f1e3c80(l, lid0, t502, x0b, x0i, x1, x37, t503, x3, x4, x6);
												}
												x6 = bsl_r(t502, t504, x6);
												if x2 {
													res = bsl_r(t502, x6, res);
													live = live & !t502;
												}
											}
											let t515 = t474 & live;
											let t516 = x35;
											x35 = x35.wrapping_add(1u32);
											t474 = t474 & live;
										}
										let t517: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t462[r], live[r]), t464[r])));
										if any(&t517) {
											let t518 = iota(0u32);
											let t519 = ix_on(t517, t518);
											let t520 = ld_u32((t467.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t519, 80);
											x33 = bsl_r(t517, t520, x33);
										}
										let t521 = t462 & live;
										t462 = t462 & live;
									}
									let t522 = t461 & live;
									if any(&t522) {
										res = bsl_r(t522, x6, res);
										live = live & !t522;
									}
								}
								if any(&live) {
									x38 = 0u32;
									let mut t523 = live;
									loop {
										let t524 = splat(x38);
										let t525 = clt_r(t524, x23);
										t523 = t523 & t525;
										if !any(&t523) { break; }
										let mut t526 = Z2;
										i2d4adda9c378ce6a(l, lid0, t523, x30, 1u32);
										let t527 = ix_on(t523, t0);
										let t528 = ld_u64(x0b as *const u8, t527, 88);
										let t529 = splat(x38);
										let t530 = ifd16ebe0544f57d1(l, lid0, t523, t528, x21, t529);
										let t531 = !t530;
										let t532 = t523 & !t531;
										let mut t533: R<2> = t531;
										if any(&t532) {
											let t534 = ix_on(t532, t0);
											let t535 = ld_u64(x0b as *const u8, t534, 88);
											let t536 = splat(x38);
											let t537 = ifd16ebe0544f57d1(l, lid0, t532, t535, x22, t536);
											t533 = bsl_r(t532, t537, t533);
										}
										let t538 = t523 & !t533;
										let mut t539: R<2> = t533;
										if any(&t538) {
											let t540 = splat(x38);
											let t541 = i80ae316e508abd98(l, lid0, t538, x0b, x0i, x1, x5, x21, t540);
											let t542 = !t541;
											t539 = bsl_r(t538, t542, t539);
										}
										let t543 = t523 & !t539;
										let mut t544: R<2> = t539;
										if any(&t543) {
											let t545 = splat(x38);
											let t546 = i3573e3529697c732(l, lid0, t543, x0b, x0i, x1, x5, t545, -1i32);
											let t547 = !t546;
											t544 = bsl_r(t543, t547, t544);
										}
										let t548 = t523 & t544;
										if any(&t548) {
											t526 = t526 | t548;
										}
										let t549: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t523[r], live[r]), t526[r])));
										if any(&t549) {
											let t550: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
											let t551: R<2>;
											let t552 = bits(&t549);
											if t552.count_ones() <= 2 {
												let t553 = words2(x1);
												let t554 = words2(t550);
												let t555 = words4(x3);
												let t556 = words2(x4);
												let t557 = words2(x6);
												let mut t558 = [0u32; 8];
												let mut t559 = t552;
												while t559 != 0 {
													let j = t559.trailing_zeros() as usize;
													t559 &= t559 - 1;
													let t560 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t553[j], x38, t554[j] as i32, ((t555[8 + j] as u64) << 32 | t555[j] as u64) as usize as *const u8, t556[j], t557[j]);
													t558[j] = t560;
												}
												t551 = regs2(t558);
											} else {
												let t561 = splat(x38);
												t551 = i4bf9c5552f1e3c80(l, lid0, t549, x0b, x0i, x1, t561, t550, x3, x4, x6);
											}
											x6 = bsl_r(t549, t551, x6);
											if x2 {
												res = bsl_r(t549, x6, res);
												live = live & !t549;
											}
										}
										let t562 = t523 & live;
										let t563 = x38;
										x38 = x38.wrapping_add(1u32);
										t523 = t523 & live;
									}
									if any(&live) {
										res = bsl_r(live, x6, res);
										live = live & !live;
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

/// `wv_cell`.
pub(super) unsafe fn i1ac3ad522856c133(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<4>, x3: R<2>, x4: R<2>, x5: R<2>) -> R<4> {
	let [mut x6, mut x7] = [Z2; 2];
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = Z2;
	let t1 = ceq_r(x5, t0);
	let t2 = live & t1;
	{
		res = bsl_w(t2, x2, res);
		live = live & !t2;
	}
	if any(&live) {
		let t3 = splat(6u32);
		let t4 = ceq_r(x3, t3);
		let t5 = live & t4;
		{
			let t6 = x1 + splat64(16u64);
			let t7 = lda_u64(t6, t5);
			let t8 = splat(1u32);
			let t9 = ceq_r(x5, t8);
			let mut t10 = Z2;
			let t11 = t5 & t9;
			let t12 = t5 & !t9;
			{
				let t13 = splat(320u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				let t14 = splat(324u32);
				t10 = bsl_r(t12, t14, t10);
			}
			let t15: R<2> = lo(t10);
			let t16 = t7 + cat_w(t15, Z2);
			let t17 = lda_u32(t16, t5);
			let t18 = cat_w(lo(t17), Z2);
			res = bsl_w(t5, t18, res);
			live = live & !t5;
		}
		if any(&live) {
			let t19 = splat(1u32);
			let t20 = cle_r(x3, t19);
			let t21 = splat(2u32);
			let t22 = ceq_r(x5, t21);
			let t23 = t20 & t22;
			let t24 = live & t23;
			if any(&t24) {
				let t25: R<2>;
				let t26 = bits(&t24);
				if t26.count_ones() <= 2 {
					let t27 = words4(x1);
					let t28 = words2(x4);
					let mut t29 = [0u32; 8];
					let mut t30 = t26;
					while t30 != 0 {
						let j = t30.trailing_zeros() as usize;
						t30 &= t30 - 1;
						let t31 = i9e044b8f013a640e(l, lid0, splat(u32::MAX), ((t27[8 + j] as u64) << 32 | t27[j] as u64) as usize as *const u8, t28[j]);
						t29[j] = vgetq_lane_u32::<0>(t31[0]);
					}
					t25 = regs2(t29);
				} else {
					t25 = id0fda6ac88ec5cb5(l, lid0, t24, x1, x4);
				}
				let t32 = splat(4u32);
				let t33 = t32 * t25;
				let t34 = splat(576u32);
				let t35 = t34 + t33;
				let t36 = ix_on(t24, t35);
				let t37 = ld_u32(x0 as *const u8, t36, 1);
				let t38 = cat_w(lo(t37), Z2);
				res = bsl_w(t24, t38, res);
				live = live & !t24;
			}
			if any(&live) {
				let t39 = ceq_r(x3, t0);
				let t40 = splat(3u32);
				let t41 = ceq_r(x5, t40);
				let t42 = t39 & t41;
				let t43 = live & t42;
				if any(&t43) {
					let t44 = x1 + splat64(8u64);
					let t45 = lda_u64(t44, t43);
					let t46 = x1 + splat64(32u64);
					let t47: R<2>;
					let t48 = bits(&t43);
					if t48.count_ones() <= 2 {
						let t49 = words4(t45);
						let t50 = words4(t46);
						let t51 = words2(x4);
						let mut t52 = [0u32; 8];
						let mut t53 = t48;
						while t53 != 0 {
							let j = t53.trailing_zeros() as usize;
							t53 &= t53 - 1;
							let t54 = ia509dae4e5390207(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, ((t50[8 + j] as u64) << 32 | t50[j] as u64) as u64 as usize as *const u8, t51[j]);
							t52[j] = vgetq_lane_u32::<0>(t54[0]);
						}
						t47 = regs2(t52);
					} else {
						t47 = id421588afdbe737e(l, lid0, t43, t45, t46, x4);
					}
					let t55 = cat_w(lo(t47), Z2);
					res = bsl_w(t43, t55, res);
					live = live & !t43;
				}
				if any(&live) {
					let t56 = ceq_r(x3, t0);
					let t57 = splat(4u32);
					let t58 = ceq_r(x5, t57);
					let t59 = t56 & t58;
					let t60 = live & t59;
					if any(&t60) {
						let t61 = x1 + splat64(8u64);
						let t62 = lda_u64(t61, t60);
						let t63 = x1 + splat64(32u64);
						let t64: R<2>;
						let t65 = bits(&t60);
						if t65.count_ones() <= 2 {
							let t66 = words4(t62);
							let t67 = words4(t63);
							let t68 = words2(x4);
							let mut t69 = [0u32; 8];
							let mut t70 = t65;
							while t70 != 0 {
								let j = t70.trailing_zeros() as usize;
								t70 &= t70 - 1;
								let t71 = i311ec5eee0046483(l, lid0, splat(u32::MAX), ((t66[8 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, ((t67[8 + j] as u64) << 32 | t67[j] as u64) as u64 as usize as *const u8, t68[j]);
								t69[j] = vgetq_lane_u32::<0>(t71[0]);
							}
							t64 = regs2(t69);
						} else {
							t64 = ief8c10e3a5df0f8b(l, lid0, t60, t62, t63, x4);
						}
						let t72 = cat_w(lo(t64), Z2);
						res = bsl_w(t60, t72, res);
						live = live & !t60;
					}
					if any(&live) {
						let t73 = ceq_r(x3, t21);
						let t74 = ceq_r(x3, t40);
						let t75 = t73 | t74;
						let t76 = ceq_r(x5, t19);
						let t77 = t75 & t76;
						let t78 = live & t77;
						if any(&t78) {
							let t79: R<2>;
							let t80 = bits(&t78);
							if t80.count_ones() <= 2 {
								let t81 = words4(x1);
								let t82 = words2(x4);
								let mut t83 = [0u32; 8];
								let mut t84 = t80;
								while t84 != 0 {
									let j = t84.trailing_zeros() as usize;
									t84 &= t84 - 1;
									let t85 = iee7b516e4ee9501a(l, lid0, splat(u32::MAX), ((t81[8 + j] as u64) << 32 | t81[j] as u64) as usize as *const u8, t82[j]);
									t83[j] = vgetq_lane_u32::<0>(t85[0]);
								}
								t79 = regs2(t83);
							} else {
								t79 = i623436407e2e9fea(l, lid0, t78, x1, x4);
							}
							x6 = t79;
							let t86 = splat(4294967295u32);
							let t87 = ceq_r(x6, t86);
							let mut t88 = Z4;
							let t89 = t78 & t87;
							let t90 = t78 & !t87;
							{
								let t91 = splat64(((-1i32) as i64) as u64);
								t88 = bsl_w(t89, t91, t88);
							}
							{
								let t92 = cat_w(lo(x6), Z2);
								t88 = bsl_w(t90, t92, t88);
							}
							res = bsl_w(t78, t88, res);
							live = live & !t78;
						}
						if any(&live) {
							let t93 = ceq_r(x3, t21);
							let t94 = ceq_r(x5, t21);
							let t95 = t93 & t94;
							let t96 = live & t95;
							if any(&t96) {
								let t97: R<2>;
								let t98 = bits(&t96);
								if t98.count_ones() <= 2 {
									let t99 = words4(x1);
									let t100 = words2(x4);
									let mut t101 = [0u32; 8];
									let mut t102 = t98;
									while t102 != 0 {
										let j = t102.trailing_zeros() as usize;
										t102 &= t102 - 1;
										let t103 = i3c2be5ec5c907793(l, lid0, splat(u32::MAX), ((t99[8 + j] as u64) << 32 | t99[j] as u64) as usize as *const u8, t100[j]);
										t101[j] = vgetq_lane_u32::<0>(t103[0]);
									}
									t97 = regs2(t101);
								} else {
									t97 = i13b170812632ec14(l, lid0, t96, x1, x4);
								}
								let t104 = splat(111u32);
								let t105 = t104 + t97;
								let t106 = t57 * t105;
								let t107 = splat(576u32);
								let t108 = t107 + t106;
								let t109 = ix_on(t96, t108);
								let t110 = ld_u32(x0 as *const u8, t109, 1);
								let t111 = cat_w(lo(t110), Z2);
								res = bsl_w(t96, t111, res);
								live = live & !t96;
							}
							if any(&live) {
								let t112 = ceq_r(x3, t40);
								let t113 = ceq_r(x5, t40);
								let t114 = t112 & t113;
								let t115 = live & t114;
								if any(&t115) {
									let t116: R<2>;
									let t117 = bits(&t115);
									if t117.count_ones() <= 2 {
										let t118 = words4(x1);
										let t119 = words2(x4);
										let mut t120 = [0u32; 8];
										let mut t121 = t117;
										while t121 != 0 {
											let j = t121.trailing_zeros() as usize;
											t121 &= t121 - 1;
											let t122 = iee7b516e4ee9501a(l, lid0, splat(u32::MAX), ((t118[8 + j] as u64) << 32 | t118[j] as u64) as usize as *const u8, t119[j]);
											t120[j] = vgetq_lane_u32::<0>(t122[0]);
										}
										t116 = regs2(t120);
									} else {
										t116 = i623436407e2e9fea(l, lid0, t115, x1, x4);
									}
									x7 = t116;
									let t123 = splat(4294967295u32);
									let t124 = ceq_r(x7, t123);
									let mut t125 = Z4;
									let t126 = t115 & t124;
									let t127 = t115 & !t124;
									{
										let t128 = splat64(((-1i32) as i64) as u64);
										t125 = bsl_w(t126, t128, t125);
									}
									if any(&t127) {
										let t129: R<4>;
										let t130 = bits(&t127);
										if t130.count_ones() <= 2 {
											let t131 = words4(x1);
											let t132 = words2(x7);
											let t133 = words2(x4);
											let mut t134 = [0u32; 16];
											let mut t135 = t130;
											while t135 != 0 {
												let j = t135.trailing_zeros() as usize;
												t135 &= t135 - 1;
												let t136 = i6326a9adae438cab(l, lid0, splat(u32::MAX), ((t131[8 + j] as u64) << 32 | t131[j] as u64) as usize as *const u8, t132[j], t133[j]);
												t134[j] = vgetq_lane_u32::<0>(t136[0]);
												t134[8 + j] = vgetq_lane_u32::<0>(t136[2]);
											}
											t129 = regs4(t134);
										} else {
											t129 = i37a820d267120c9f(l, lid0, t127, x1, x7, x4);
										}
										t125 = bsl_w(t127, t129, t125);
									}
									res = bsl_w(t115, t125, res);
									live = live & !t115;
								}
								if any(&live) {
									let t137 = ceq_r(x3, t57);
									let t138 = ceq_r(x5, t21);
									let t139 = t137 & t138;
									let t140 = live & t139;
									if any(&t140) {
										let t141: R<2>;
										let t142 = bits(&t140);
										if t142.count_ones() <= 2 {
											let t143 = words4(x1);
											let t144 = words2(x4);
											let mut t145 = [0u32; 8];
											let mut t146 = t142;
											while t146 != 0 {
												let j = t146.trailing_zeros() as usize;
												t146 &= t146 - 1;
												let t147 = i70eaec09a0f80a70(l, lid0, splat(u32::MAX), ((t143[8 + j] as u64) << 32 | t143[j] as u64) as usize as *const u8, t144[j]);
												t145[j] = t147;
											}
											t141 = regs2(t145);
										} else {
											t141 = i39548da37fca9810(l, lid0, t140, x1, x4);
										}
										let t148 = cat_w(lo(t141), Z2);
										res = bsl_w(t140, t148, res);
										live = live & !t140;
									}
									if any(&live) {
										let t149 = splat(5u32);
										let t150 = ceq_r(x3, t149);
										let t151 = ceq_r(x5, t21);
										let t152 = t150 & t151;
										let t153 = live & t152;
										if any(&t153) {
											x8 = splat64(0i64 as u64);
											let t154 = i3f6a4dc3382e1806(l, lid0, t153, x1, x4, &mut x8);
											let t155 = t153 & t154;
											{
												res = bsl_w(t155, x8, res);
												live = live & !t155;
											}
											let t156 = t153 & live;
											if any(&t156) {
												let t157: R<2>;
												let t158 = bits(&t156);
												if t158.count_ones() <= 2 {
													let t159 = words4(x1);
													let t160 = words2(x4);
													let mut t161 = [0u32; 8];
													let mut t162 = t158;
													while t162 != 0 {
														let j = t162.trailing_zeros() as usize;
														t162 &= t162 - 1;
														let t163 = i4cc6d9b977b01ede(l, lid0, splat(u32::MAX), ((t159[8 + j] as u64) << 32 | t159[j] as u64) as usize as *const u8, t160[j]);
														t161[j] = t163;
													}
													t157 = regs2(t161);
												} else {
													t157 = i407c215275aceecd(l, lid0, t156, x1, x4);
												}
												let t164 = cat_w(lo(t157), Z2);
												res = bsl_w(t156, t164, res);
												live = live & !t156;
											}
										}
										if any(&live) {
											let t165 = cat_w(lo(x4), Z2);
											res = bsl_w(live, t165, res);
											live = live & !live;
										}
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

/// `fx_runs`.
#[inline]
pub(super) unsafe fn i1ad727a5708afe63(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> *const u8 {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0: u32 = (a0.wrapping_add((a1.wrapping_add(x2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	res = if760e5411abc21d8(l, lid0, live, x0, t0);
	return res;
}

/// `rr_leaf`.
pub(super) unsafe fn i1b3bbe736d8b756b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ic5c78929f8acc955(l, lid0, live, x0, x1);
	let t1 = !t0;
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4: R<2>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ie34c4b48ba7d2636(l, lid0, splat(u32::MAX), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
				t6[j] = vgetq_lane_u32::<0>(t8[0]);
			}
			t4 = regs2(t6);
		} else {
			t4 = ie34c4b48ba7d2636(l, lid0, t2, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
		}
		let t9 = splat(4294967295u32);
		let t10 = ceq_r(t4, t9);
		t3 = bsl_r(t2, t10, t3);
	}
	res = t3;
	return res;
}

/// `enc_clear`.
#[inline]
pub(super) unsafe fn i1b62d6e41644d4df(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) {
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = 0u32;
	loop {
		if !(x3 < x2) { break; }
		(x0.wrapping_add((x1.wrapping_add(x3) as u64) as usize) as *mut u32).write_unaligned(0u32);
		x3 = x3.wrapping_add(4u32);
	}
}

/// `fr_stride`.
#[inline]
pub(super) unsafe fn i1b770397930c0f71(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(324u64);
	res = lda_u32(t0, live);
	return res;
}

