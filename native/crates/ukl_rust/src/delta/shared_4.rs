//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_lower`.
pub(super) unsafe fn i143d4dda513b0795(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<2>, x5: *const u8, x6: R<2>, x7: bool) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x18: bool = false;
	let mut x29: u32 = 0;
	let mut x36: u32 = 0;
	let mut x39: u32 = 0;
	let mut x41: u32 = 0;
	let mut x43: u32 = 0;
	let mut x56: u32 = 0;
	let mut x65: u32 = 0;
	let mut x76: u32 = 0;
	let mut x84: u32 = 0;
	let [mut x11, mut x14, mut x15, mut x16, mut x17, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x28, mut x30, mut x32, mut x33, mut x34, mut x35, mut x37, mut x38, mut x40, mut x44, mut x46, mut x51, mut x52, mut x53, mut x54, mut x55, mut x57, mut x59, mut x60, mut x61, mut x62, mut x63, mut x64, mut x66, mut x67, mut x68, mut x69, mut x70, mut x71, mut x73, mut x74, mut x75, mut x77, mut x79, mut x80, mut x81, mut x82, mut x83, mut x85, mut x87, mut x88, mut x89, mut x90] = [Z2; 54];
	let [mut x8, mut x9, mut x10, mut x12, mut x13, mut x19, mut x20, mut x27, mut x31, mut x42, mut x45, mut x47, mut x48, mut x49, mut x50, mut x58, mut x72, mut x78, mut x86] = [Z4; 19];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iec62c99b447070c7(l, lid0, live, x0, x2);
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
		let t7 = Z2;
		x8 = ib22974c45b223b2c(l, lid0, live, t5, t6, x2, t7);
		let t8 = splat(1u32);
		x9 = ib22974c45b223b2c(l, lid0, live, t5, t6, x2, t8);
		let t9 = splat(2u32);
		x10 = ib22974c45b223b2c(l, lid0, live, t5, t6, x2, t9);
		x11 = i5ca8f7f1b616a4a1(l, lid0, live, x0, x1, x8, x9);
		let t10: R<4>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let mut t12 = [0u32; 16];
			let mut t13 = t11;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 23u32);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t10 = regs4(t12);
		} else {
			let t16 = i2d811dd0d40d6ed8(l, lid0, live, x1, 23u32);
			t10 = splat64(t16 as u64);
		}
		x12 = t10;
		let t17: R<4>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let mut t19 = [0u32; 16];
			let mut t20 = t18;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 22u32);
				let t22: u64 = t21 as u64;
				t19[j] = t22 as u32;
				t19[8 + j] = (t22 >> 32) as u32;
			}
			t17 = regs4(t19);
		} else {
			let t23 = i2d811dd0d40d6ed8(l, lid0, live, x1, 22u32);
			t17 = splat64(t23 as u64);
		}
		x13 = t17;
		x14 = t1;
		x15 = t1;
		x16 = t7;
		x17 = t7;
		x18 = 1i32 != 0;
		let t24 = splat64(0i64 as u64);
		x19 = t24;
		x20 = t24;
		x21 = ic5e006752864de91(l, lid0, live, x0, x8, x9, 1i32 != 0, t24, t24);
		let mut t25 = live;
		loop {
			let t26 = cne_r(x21, t1);
			t25 = t25 & t26;
			if !any(&t25) { break; }
			x19 = i13051206617fb895(l, lid0, t25, x0, x21);
			x20 = i01879d3765351561(l, lid0, t25, x0, x21);
			x18 = 0i32 != 0;
			let t27 = splat(a2);
			let t28 = splat(4u32);
			let t29 = ib22974c45b223b2c(l, lid0, t25, t5, t27, x21, t28);
			let t30 = ne64(t29, x12);
			let t31 = t25 & t30;
			{
				let t32 = x17;
				x17 = x17 - t31;
				let t33 = cgt_r(x3, t7);
				let t34 = ceq_r(x17, x3);
				let t35 = t33 & t34;
				let t36 = t31 & t35;
				{
					x14 = bsl_r(t36, x21, x14);
					x15 = bsl_r(t36, x16, x15);
				}
			}
			let t37 = x16;
			x16 = x16 - t25;
			let t38 = t25 & live;
			x21 = ic5e006752864de91(l, lid0, t38, x0, x8, x9, x18, x19, x20);
		}
		let t39 = !x11;
		let t40 = x17 + t8;
		let t41 = ceq_r(x3, t40);
		x22 = t39 & t41;
		let t42 = splat64(((-1i32) as i64) as u64);
		let t43 = splat64(((-1i32) as i64) as u64);
		x23 = i0c81ca542bd82f83(l, lid0, live, x0, x8, x9, t42, t43);
		let t44: R<2> = lo(x8);
		let t45 = x4 + t7;
		let t46 = words2(t45);
		stj_u32(live, t44, |j| (x1 as *mut u8).add(t46[j] as usize * 1));
		let t47: R<2> = lo(x9);
		let t48 = splat(4u32);
		let t49 = x4 + t48;
		let t50 = words2(t49);
		stj_u32(live, t47, |j| (x1 as *mut u8).add(t50[j] as usize * 1));
		let t51: R<2> = lo(x10);
		let t52 = splat(8u32);
		let t53 = x4 + t52;
		let t54 = words2(t53);
		stj_u32(live, t51, |j| (x1 as *mut u8).add(t54[j] as usize * 1));
		let t55 = i56da840f40612e81(l, lid0, live, x0, x8);
		let t56 = splat(12u32);
		let t57 = x4 + t56;
		let t58 = words2(t57);
		stj_u32(live, t55, |j| (x1 as *mut u8).add(t58[j] as usize * 1));
		let t59 = splat(16u32);
		let t60 = x4 + t59;
		let t61 = words2(t60);
		stj_u32(live, x15, |j| (x1 as *mut u8).add(t61[j] as usize * 1));
		let mut t62 = Z2;
		let t63 = live & x11;
		let t64 = live & !x11;
		{
			t62 = bsl_r(t63, t7, t62);
		}
		{
			let mut t65 = Z2;
			let t66 = t64 & x22;
			let t67 = t64 & !x22;
			{
				t65 = bsl_r(t66, t9, t65);
			}
			{
				t65 = bsl_r(t67, t8, t65);
			}
			t62 = bsl_r(t64, t65, t62);
		}
		let t68 = splat(20u32);
		let t69 = x4 + t68;
		let t70 = words2(t69);
		stj_u32(live, t62, |j| (x1 as *mut u8).add(t70[j] as usize * 1));
		let mut t71 = Z2;
		let t72 = live & x22;
		let t73 = live & !x22;
		{
			t71 = bsl_r(t72, t8, t71);
		}
		{
			t71 = bsl_r(t73, t7, t71);
		}
		let t74 = x16 + t71;
		let t75 = splat(24u32);
		let t76 = x4 + t75;
		let t77 = words2(t76);
		stj_u32(live, t74, |j| (x1 as *mut u8).add(t77[j] as usize * 1));
		let t78 = splat(28u32);
		let t79 = x4 + t78;
		let t80 = words2(t79);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t80[j] as usize * 1));
		let t81 = splat(32u32);
		let t82 = x4 + t81;
		let t83 = words2(t82);
		stj_u32(live, x23, |j| (x1 as *mut u8).add(t83[j] as usize * 1));
		let t84 = splat(36u32);
		let t85 = x4 + t84;
		let t86 = words2(t85);
		stj_u32(live, x2, |j| (x1 as *mut u8).add(t86[j] as usize * 1));
		let t87 = splat(40u32);
		let t88 = x4 + t87;
		let t89 = words2(t88);
		stj_u32(live, x3, |j| (x1 as *mut u8).add(t89[j] as usize * 1));
		let t90 = splat(44u32);
		let t91 = x4 + t90;
		let t92 = words2(t91);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t92[j] as usize * 1));
		x24 = t56;
		x25 = t7;
		x26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x27 = splat64(0u64);
		let t93 = live & x22;
		if any(&t93) {
			let t94 = t48 * x24;
			let t95 = x4 + t94;
			let t96 = splat(7u32);
			let t97 = words2(t95);
			stj_u32(t93, t96, |j| (x1 as *mut u8).add(t97[j] as usize * 1));
			let t98: R<2> = lo(x10);
			let t99 = x24 + t8;
			let t100 = t48 * t99;
			let t101 = x4 + t100;
			let t102 = words2(t101);
			stj_u32(t93, t98, |j| (x1 as *mut u8).add(t102[j] as usize * 1));
			let t103 = x24 + t9;
			let t104 = t48 * t103;
			let t105 = x4 + t104;
			let t106 = words2(t105);
			stj_u32(t93, x23, |j| (x1 as *mut u8).add(t106[j] as usize * 1));
			let t107 = splat(3u32);
			let t108 = x24 + t107;
			let t109 = t48 * t108;
			let t110 = x4 + t109;
			let t111 = splat(511u32);
			let t112 = words2(t110);
			stj_u32(t93, t111, |j| (x1 as *mut u8).add(t112[j] as usize * 1));
			let t113 = x24 + t48;
			let t114 = t48 * t113;
			let t115 = x4 + t114;
			let t116 = words2(t115);
			stj_u32(t93, t1, |j| (x1 as *mut u8).add(t116[j] as usize * 1));
			let t117 = splat(5u32);
			let t118 = x24 + t117;
			let t119 = t48 * t118;
			let t120 = x4 + t119;
			let t121 = words2(t120);
			stj_u32(t93, t1, |j| (x1 as *mut u8).add(t121[j] as usize * 1));
			let t122 = splat(6u32);
			let t123 = x24 + t122;
			let t124 = t48 * t123;
			let t125 = x4 + t124;
			let t126 = words2(t125);
			stj_u32(t93, t7, |j| (x1 as *mut u8).add(t126[j] as usize * 1));
			x28 = t7;
			x29 = 0u32;
			let mut t127 = t93;
			loop {
				let t128 = splat(x29);
				let t129 = clt_r(t128, x23);
				t127 = t127 & t129;
				if !any(&t127) { break; }
				let t130 = splat64(((-1i32) as i64) as u64);
				let t131 = splat64(((-1i32) as i64) as u64);
				let t132 = splat(x29);
				x30 = i56ad833411b3f4b2(l, lid0, t127, x0, x8, x9, t130, t131, t132);
				let t133 = ceq_r(x30, t1);
				let t134 = t127 & t133;
				{
					res = bsl_r(t134, t52, res);
					live = live & !t134;
				}
				let t135 = t127 & live;
				if any(&t135) {
					let t136 = cat_w(lo(x30), Z2);
					x32 = iff197201f43448af(l, lid0, t135, x0, x8, t136, &mut x31);
					x33 = t7;
					let t137 = x24 + t52;
					let t138 = splat(4u32.wrapping_mul(x29));
					x34 = t137 + t138;
					let t139 = t48 * x34;
					let t140 = x4 + t139;
					let t141 = words2(t140);
					stj_u32(t135, t7, |j| (x1 as *mut u8).add(t141[j] as usize * 1));
					let t142 = ceq_r(x32, t8);
					let t143 = t135 & t142;
					if any(&t143) {
						let t144: R<2>;
						let t145 = bits(&t143);
						if t145.count_ones() <= 2 {
							let t146 = words2(x4);
							let t147 = words2(x34);
							let t148 = words4(x31);
							let mut t149 = [0u32; 8];
							let mut t150 = t145;
							while t150 != 0 {
								let j = t150.trailing_zeros() as usize;
								t150 &= t150 - 1;
								let t151 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t146[j], t147[j], ((t148[8 + j] as u64) << 32 | t148[j] as u64) as i64);
								t149[j] = t151;
							}
							t144 = regs2(t149);
						} else {
							t144 = i54bcb1da4862f156(l, lid0, t143, x1, x4, x34, x31);
						}
						x35 = t144;
						let t152 = cne_r(x35, t1);
						let t153 = t143 & t152;
						if any(&t153) {
							x32 = bsl_r(t153, t107, x32);
							let t154 = x35 + t8;
							let t155 = t48 * t154;
							let t156 = x4 + t155;
							let t157 = ix_on(t153, t156);
							let t158 = ld_u32(x1 as *const u8, t157, 1);
							x33 = bsl_r(t153, t158, x33);
						}
						let t159 = t143 & !t152;
						{
							let t160: R<2>;
							let t161 = bits(&t159);
							if t161.count_ones() <= 2 {
								let mut t162 = [0u32; 8];
								let mut t163 = t161;
								while t163 != 0 {
									let j = t163.trailing_zeros() as usize;
									t163 &= t163 - 1;
									let t164 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 0u32, 254u32, x29);
									t162[j] = t164;
								}
								t160 = regs2(t162);
							} else {
								let t165 = i1810c14a5cd977f1(l, lid0, t159, 0u32, 254u32, x29);
								t160 = splat(t165);
							}
							x33 = bsl_r(t159, t160, x33);
						}
					}
					let t166 = t135 & !t142;
					if any(&t166) {
						let t167 = ceq_r(x32, t122);
						let t168 = t166 & t167;
						{
							res = bsl_r(t168, t122, res);
							live = live & !t168;
						}
						let t169 = t166 & !t167;
						if any(&t169) {
							let t170 = ceq_r(x32, t7);
							let t171 = t169 & t170;
							{
								res = bsl_r(t171, t52, res);
								live = live & !t171;
							}
						}
					}
					let t172 = t135 & live;
					if any(&t172) {
						let t173 = ceq_r(x32, t48);
						let t174 = ceq_r(x32, t117);
						let t175 = t173 | t174;
						let t176 = t172 & t175;
						{
							let t177 = splat(1u32.wrapping_shl(x29 as u32));
							let t178 = x28 | t177;
							x28 = bsl_r(t176, t178, x28);
						}
						let t179 = t48 * x34;
						let t180 = x4 + t179;
						let t181 = words2(t180);
						stj_u32(t172, x32, |j| (x1 as *mut u8).add(t181[j] as usize * 1));
						let t182 = x34 + t8;
						let t183 = t48 * t182;
						let t184 = x4 + t183;
						let t185 = words2(t184);
						stj_u32(t172, x33, |j| (x1 as *mut u8).add(t185[j] as usize * 1));
						let t186: R<2> = lo(x31);
						let t187 = x34 + t9;
						let t188 = t48 * t187;
						let t189 = x4 + t188;
						let t190 = words2(t189);
						stj_u32(t172, t186, |j| (x1 as *mut u8).add(t190[j] as usize * 1));
						let t191 = shr64(x31, 32u64 as u32);
						let t192: R<2> = lo(t191);
						let t193 = x34 + t107;
						let t194 = t48 * t193;
						let t195 = x4 + t194;
						let t196 = words2(t195);
						stj_u32(t172, t192, |j| (x1 as *mut u8).add(t196[j] as usize * 1));
					}
				}
				let t197 = t127 & live;
				let t198 = x29;
				x29 = x29.wrapping_add(1u32);
				t127 = t127 & live;
			}
			let t199 = t93 & live;
			if any(&t199) {
				let t200 = x24 + t96;
				let t201 = t48 * t200;
				let t202 = x4 + t201;
				let t203 = words2(t202);
				stj_u32(t199, x28, |j| (x1 as *mut u8).add(t203[j] as usize * 1));
				let t204 = t48 * x23;
				let t205 = t52 + t204;
				let t206 = x24 + t205;
				x24 = bsl_r(t199, t206, x24);
				x25 = bsl_r(t199, t8, x25);
				let t207 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x26 = bsl_r(t199, t207, x26);
			}
		}
		if any(&live) {
			x36 = 0u32;
			let mut t208 = live;
			loop {
				let t209 = splat(x36);
				let t210 = clt_r(t209, x16);
				t208 = t208 & t210;
				if !any(&t208) { break; }
				x37 = t1;
				let t211 = cne_r(x14, t1);
				let t212: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x36 == 0u32 { u32::MAX } else { 0 }), t211[r])));
				let t213 = t208 & t212;
				{
					x37 = bsl_r(t213, x15, x37);
				}
				let t214 = t208 & !t212;
				if any(&t214) {
					let t215 = cne_r(x14, t1);
					let t216: R<2> = R(core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if x36 > 0u32 { u32::MAX } else { 0 }), t215[r])));
					x38 = t216 | x22;
					x39 = 0u32;
					let mut t217 = t214;
					loop {
						let t218 = splat(x39);
						let t219 = clt_r(t218, x16);
						let t220 = ceq_r(x37, t1);
						let t221 = t219 & t220;
						let t222 = t221 & x38;
						t217 = t217 & t222;
						if !any(&t217) { break; }
						let t223 = shr64(x27, (x39 as u64) as u32);
						let t224 = lo(t223) & t8;
						let t225 = eq64(cat_w(t224, Z2), splat64(0u64));
						let t226 = t217 & t225;
						let mut t227: R<2> = t225;
						if any(&t226) {
							let t228 = splat(x39);
							let t229 = i872f4f810860ad31(l, lid0, t226, x0, x8, x9, t228);
							let t230 = i9cc48d84269b1364(l, lid0, t226, x0, x1, x4, x24, x8, x9, t229, x11, x22, x10);
							t227 = bsl_r(t226, t230, t227);
						}
						let t231 = t217 & t227;
						{
							let t232 = splat(x39);
							x37 = bsl_r(t231, t232, x37);
						}
						let t233 = t217 & live;
						let t234 = x39;
						x39 = x39.wrapping_add(1u32);
					}
					x40 = cne_r(x37, t1);
					x41 = 0u32;
					let mut t235 = t214;
					loop {
						let t236 = bits(&t235);
						if t236.count_ones() <= 2 {
							let mut t237 = t236;
							while t237 != 0 {
								let j = t237.trailing_zeros() as usize;
								t237 &= t237 - 1;
								let t238 = words2(x16);
								let mut x16_j: u32 = t238[j];
								let t239 = words4(x27);
								let mut x27_j: u64 = (t239[8 + j] as u64) << 32 | t239[j] as u64;
								let t240 = words2(x37);
								let mut x37_j: u32 = t240[j];
								let mut x41_j: u32 = x41;
								loop {
									let mut t241: bool = x41_j < x16_j;
									if t241 {
										t241 = x37_j == 4294967295u32;
									}
									if !t241 { break; }
									if (((((x27_j).wrapping_shr((((x41_j) as u64)) as u32)) & (1u64))) == (0u64)) {
										x37_j = x41_j;
									}
									let t242 = x41_j;
									x41_j = x41_j.wrapping_add(1u32);
								}
								let mut t243 = words2(x37);
								t243[j] = x37_j as u32;
								x37 = regs2(t243);
							}
							break;
						}
						let t244 = splat(x41);
						let t245 = clt_r(t244, x16);
						let t246 = ceq_r(x37, t1);
						let t247 = t245 & t246;
						t235 = t235 & t247;
						if !any(&t235) { break; }
						let t248 = shr64(x27, (x41 as u64) as u32);
						let t249 = lo(t248) & t8;
						let t250 = eq64(cat_w(t249, Z2), splat64(0u64));
						let t251 = t235 & t250;
						{
							let t252 = splat(x41);
							x37 = bsl_r(t251, t252, x37);
						}
						let t253 = t235 & live;
						let t254 = x41;
						x41 = x41.wrapping_add(1u32);
					}
					let t255 = cne_r(x37, t1);
					let t256 = splat(if x7 { u32::MAX } else { 0 });
					let t257 = t255 & t256;
					let t258 = !x40;
					let t259 = t257 & t258;
					let t260 = t214 & t259;
					if any(&t260) {
						let t261 = i872f4f810860ad31(l, lid0, t260, x0, x8, x9, x37);
						let t262 = splat(a2);
						x42 = ib22974c45b223b2c(l, lid0, t260, t5, t262, t261, t48);
						let t263 = ne64(x42, x12);
						let t264 = ne64(x42, x13);
						let t265 = t263 & t264;
						let t266 = t260 & t265;
						if any(&t266) {
							x37 = bsl_r(t266, t1, x37);
							x43 = 0u32;
							let mut t267 = t266;
							loop {
								let t268 = ceq_r(x37, t1);
								let t269: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x43 < 64u32 { u32::MAX } else { 0 }), t268[r])));
								t267 = t267 & t269;
								if !any(&t267) { break; }
								let t270 = splat(x43);
								let t271 = x6 + t270;
								let t272 = ix_on(t267, t271);
								x44 = ld_u8(x5 as *const u8, t272, 1);
								let t273 = clt_r(x44, x16);
								let mut t274 = Z4;
								let t275 = t267 & t273;
								let t276 = t267 & !t273;
								if any(&t275) {
									let t277 = i872f4f810860ad31(l, lid0, t275, x0, x8, x9, x44);
									let t278 = ib22974c45b223b2c(l, lid0, t275, t5, t262, t277, t48);
									t274 = bsl_w(t275, t278, t274);
								}
								{
									t274 = bsl_w(t276, x12, t274);
								}
								x45 = t274;
								let t279 = clt_r(x44, x16);
								let t280: R<2> = lo(x44);
								let t281 = shrv64(x27, t280);
								let t282 = lo(t281) & t8;
								let t283 = eq64(cat_w(t282, Z2), splat64(0u64));
								let t284 = t279 & t283;
								let t285 = ne64(x45, x12);
								let t286 = t284 & t285;
								let t287 = ne64(x45, x13);
								let t288 = t286 & t287;
								let t289 = t267 & t288;
								{
									x37 = bsl_r(t289, x44, x37);
								}
								let t290 = t267 & live;
								let t291 = x43;
								x43 = x43.wrapping_add(1u32);
							}
						}
					}
				}
				let t292: R<2> = lo(x37);
				let t293 = shlv64(splat64(1u64), t292);
				x27 = x27 | t293;
				x46 = i872f4f810860ad31(l, lid0, t208, x0, x8, x9, x37);
				x47 = i13051206617fb895(l, lid0, t208, x0, x46);
				x48 = i01879d3765351561(l, lid0, t208, x0, x46);
				let t294 = splat(a2);
				x49 = ib22974c45b223b2c(l, lid0, t208, t5, t294, x46, t48);
				let t295 = splat(5u32);
				x50 = ib22974c45b223b2c(l, lid0, t208, t5, t294, x46, t295);
				x51 = i0c81ca542bd82f83(l, lid0, t208, x0, x8, x9, x47, x48);
				let t296 = cne_r(x14, t1);
				x52 = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x36 == 0u32 { u32::MAX } else { 0 }), t296[r])));
				let t297 = ceq_r(x14, t1);
				let t298 = eq64(x49, x12);
				let t299 = t297 | t298;
				let mut t300 = Z2;
				let t301 = t208 & t299;
				let t302 = t208 & !t299;
				{
					t300 = bsl_r(t301, t7, t300);
				}
				{
					let mut t303 = Z2;
					let t304 = t302 & x52;
					let t305 = t302 & !x52;
					{
						t303 = bsl_r(t304, t9, t303);
					}
					{
						let t306 = clt_r(x37, x15);
						let mut t307 = Z2;
						let t308 = t305 & t306;
						let t309 = t305 & !t306;
						{
							t307 = bsl_r(t308, t48, t307);
						}
						{
							let t310 = splat(3u32);
							t307 = bsl_r(t309, t310, t307);
						}
						t303 = bsl_r(t305, t307, t303);
					}
					t300 = bsl_r(t302, t303, t300);
				}
				x53 = t300;
				x54 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x55 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x56 = 0u32;
				let mut t311 = t208;
				loop {
					let t312 = splat(x56);
					let t313 = clt_r(t312, x51);
					t311 = t311 & t313;
					if !any(&t311) { break; }
					let t314 = splat(x56);
					x57 = i56ad833411b3f4b2(l, lid0, t311, x0, x8, x9, x47, x48, t314);
					let t315 = ceq_r(x57, t1);
					let t316 = t311 & t315;
					{
						res = bsl_r(t316, t52, res);
						live = live & !t316;
					}
					let t317 = t311 & live;
					if any(&t317) {
						let t318 = cat_w(lo(x57), Z2);
						x59 = iff197201f43448af(l, lid0, t317, x0, x8, t318, &mut x58);
						let t319 = ceq_r(x59, t7);
						let t320 = t317 & t319;
						{
							res = bsl_r(t320, t52, res);
							live = live & !t320;
						}
						let t321 = t317 & live;
						if any(&t321) {
							let t322 = ceq_r(x59, t8);
							let t323 = t321 & t322;
							let mut t324: R<2> = t322;
							if any(&t323) {
								let t325: R<2>;
								let t326 = bits(&t323);
								if t326.count_ones() <= 2 {
									let t327 = words2(x4);
									let t328 = words2(x24);
									let t329 = words4(x58);
									let mut t330 = [0u32; 8];
									let mut t331 = t326;
									while t331 != 0 {
										let j = t331.trailing_zeros() as usize;
										t331 &= t331 - 1;
										let t332 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t327[j], t328[j], ((t329[8 + j] as u64) << 32 | t329[j] as u64) as i64);
										t330[j] = t332;
									}
									t325 = regs2(t330);
								} else {
									t325 = i54bcb1da4862f156(l, lid0, t323, x1, x4, x24, x58);
								}
								let t333 = ceq_r(t325, t1);
								t324 = bsl_r(t323, t333, t324);
							}
							let t334 = t321 & t324;
							{
								let t335 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x54 = bsl_r(t334, t335, x54);
							}
							let t336 = splat(6u32);
							let t337 = ceq_r(x59, t336);
							let t338 = t321 & t337;
							{
								let t339 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x55 = bsl_r(t338, t339, x55);
							}
						}
					}
					let t340 = t311 & live;
					let t341 = x56;
					x56 = x56.wrapping_add(1u32);
					t311 = t311 & live;
				}
				let t342 = t208 & live;
				if any(&t342) {
					let t343 = eq64(x49, x12);
					let mut t344 = Z2;
					let t345 = t342 & t343;
					let t346 = t342 & !t343;
					{
						t344 = bsl_r(t345, t1, t344);
					}
					if any(&t346) {
						let t347: R<2>;
						let t348 = bits(&t346);
						if t348.count_ones() <= 2 {
							let t349 = words4(x50);
							let t350 = words2(x51);
							let mut t351 = [0u32; 8];
							let mut t352 = t348;
							while t352 != 0 {
								let j = t352.trailing_zeros() as usize;
								t352 &= t352 - 1;
								let t353 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), x1, ((t349[8 + j] as u64) << 32 | t349[j] as u64) as i64, t350[j]);
								t351[j] = t353;
							}
							t347 = regs2(t351);
						} else {
							let t354 = splat64(x1 as usize as u64);
							t347 = iec951196566f6949(l, lid0, t346, t354, x50, x51);
						}
						t344 = bsl_r(t346, t347, t344);
					}
					x60 = t344;
					x63 = t7;
					let t355 = eq64(x49, x12);
					let t356 = t342 & t355;
					if any(&t356) {
						x64 = t1;
						x65 = 0u32;
						let mut t357 = t356;
						loop {
							let t358 = ceq_r(x64, t1);
							let t359: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x65 < 6u32 { u32::MAX } else { 0 }), t358[r])));
							t357 = t357 & t359;
							if !any(&t357) { break; }
							let t360: R<4>;
							let t361 = bits(&t357);
							if t361.count_ones() <= 2 {
								let mut t362 = [0u32; 16];
								let mut t363 = t361;
								while t363 != 0 {
									let j = t363.trailing_zeros() as usize;
									t363 &= t363 - 1;
									let t364 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x65));
									let t365: u64 = t364 as u64;
									t362[j] = t365 as u32;
									t362[8 + j] = (t365 >> 32) as u32;
								}
								t360 = regs4(t362);
							} else {
								let t366 = i2d811dd0d40d6ed8(l, lid0, t357, x1, 7u32.wrapping_add(x65));
								t360 = splat64(t366 as u64);
							}
							let t367 = ne64(t360, splat64(0i64 as u64));
							let t368 = t357 & t367;
							let mut t369: R<2> = t367;
							if any(&t368) {
								let t370: R<4>;
								let t371 = bits(&t368);
								if t371.count_ones() <= 2 {
									let mut t372 = [0u32; 16];
									let mut t373 = t371;
									while t373 != 0 {
										let j = t373.trailing_zeros() as usize;
										t373 &= t373 - 1;
										let t374 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x65));
										let t375: u64 = t374 as u64;
										t372[j] = t375 as u32;
										t372[8 + j] = (t375 >> 32) as u32;
									}
									t370 = regs4(t372);
								} else {
									let t376 = i2d811dd0d40d6ed8(l, lid0, t368, x1, 7u32.wrapping_add(x65));
									t370 = splat64(t376 as u64);
								}
								let t377 = eq64(t370, x50);
								t369 = bsl_r(t368, t377, t369);
							}
							let t378 = t357 & t369;
							{
								let t379 = splat(x65);
								x64 = bsl_r(t378, t379, x64);
							}
							let t380 = t357 & live;
							let t381 = x65;
							x65 = x65.wrapping_add(1u32);
						}
						let t382 = ceq_r(x64, t1);
						let t383 = t356 & t382;
						{
							let t384 = splat(7u32);
							res = bsl_r(t383, t384, res);
							live = live & !t383;
						}
						let t385 = t356 & live;
						if any(&t385) {
							let t386 = x54 | x55;
							let t387 = t385 & t386;
							{
								res = bsl_r(t387, t295, res);
								live = live & !t387;
							}
							let t388 = t385 & live;
							if any(&t388) {
								x61 = bsl_r(t388, t295, x61);
								x62 = bsl_r(t388, x64, x62);
							}
						}
					}
					let t389 = t342 & !t355;
					if any(&t389) {
						let t390 = eq64(x49, x13);
						let t391 = t389 & t390;
						if any(&t391) {
							let t392 = !x52;
							let t393 = t392 & x54;
							let t394 = t391 & t393;
							{
								res = bsl_r(t394, t48, res);
								live = live & !t394;
							}
							let t395 = t391 & live;
							if any(&t395) {
								let mut t396 = Z2;
								let t397 = t395 & x52;
								let t398 = t395 & !x52;
								{
									t396 = bsl_r(t397, t8, t396);
								}
								{
									t396 = bsl_r(t398, t48, t396);
								}
								x61 = bsl_r(t395, t396, x61);
								let t399 = ceq_r(x60, t1);
								let mut t400 = Z2;
								let t401 = t395 & t399;
								let t402 = t395 & !t399;
								{
									let t403 = splat(255u32);
									t400 = bsl_r(t401, t403, t400);
								}
								{
									t400 = bsl_r(t402, x60, t400);
								}
								x62 = bsl_r(t395, t400, x62);
								x63 = bsl_r(t395, t8, x63);
							}
						}
						let t404 = t389 & !t390;
						if any(&t404) {
							let t405 = !x11;
							let t406 = x55 & t405;
							let t407 = !x22;
							let t408 = t406 & t407;
							let t409 = x54 | t408;
							let t410 = t404 & !t409;
							let mut t411: R<2> = t409;
							if any(&t410) {
								let t412 = !x11;
								let t413 = t410 & t412;
								let mut t414: R<2> = t412;
								if any(&t413) {
									let t415 = eq64(x50, x10);
									let t416 = t413 & !t415;
									let mut t417: R<2> = t415;
									if any(&t416) {
										let t418 = i716b424fdf467c2e(l, lid0, t416, x0, x50);
										t417 = bsl_r(t416, t418, t417);
									}
									t414 = bsl_r(t413, t417, t414);
								}
								t411 = bsl_r(t410, t414, t411);
							}
							x66 = t411;
							let t419 = x66 & x26;
							let t420 = x52 | t419;
							let mut t421 = Z2;
							let t422 = t404 & t420;
							let t423 = t404 & !t420;
							{
								t421 = bsl_r(t422, t8, t421);
							}
							{
								let mut t424 = Z2;
								let t425 = t423 & x66;
								let t426 = t423 & !x66;
								{
									t424 = bsl_r(t425, t9, t424);
								}
								{
									let t427 = splat(3u32);
									t424 = bsl_r(t426, t427, t424);
								}
								t421 = bsl_r(t423, t424, t421);
							}
							x61 = bsl_r(t404, t421, x61);
							let t428 = ceq_r(x60, t1);
							let mut t429 = Z2;
							let t430 = t404 & t428;
							let t431 = t404 & !t428;
							{
								let t432 = splat(255u32);
								t429 = bsl_r(t430, t432, t429);
							}
							{
								t429 = bsl_r(t431, x60, t429);
							}
							x62 = bsl_r(t404, t429, x62);
						}
					}
					let t433 = t342 & live;
					if any(&t433) {
						x67 = t1;
						x68 = splat(255u32);
						let t434 = ceq_r(x61, t8);
						let t435 = ceq_r(x61, t9);
						let t436 = t434 | t435;
						let t437 = t433 & t436;
						if any(&t437) {
							let t438 = ceq_r(x60, t1);
							let mut t439 = Z2;
							let t440 = t437 & t438;
							let t441 = t437 & !t438;
							{
								t439 = bsl_r(t440, t1, t439);
							}
							if any(&t441) {
								let t442: R<2>;
								let t443 = bits(&t441);
								if t443.count_ones() <= 2 {
									let t444 = words2(x60);
									let mut t445 = [0u32; 8];
									let mut t446 = t443;
									while t446 != 0 {
										let j = t446.trailing_zeros() as usize;
										t446 &= t446 - 1;
										let t447 = icf4397005e52595b(l, lid0, splat(u32::MAX), t444[j]);
										t445[j] = t447;
									}
									t442 = regs2(t445);
								} else {
									t442 = i85d1fdb37ae7eb81(l, lid0, t441, x60);
								}
								t439 = bsl_r(t441, t442, t439);
							}
							x69 = t439;
							x70 = t1;
							let t448 = cne_r(x69, t1);
							let t449 = t437 & t448;
							if any(&t449) {
								x71 = i56ad833411b3f4b2(l, lid0, t449, x0, x8, x9, x47, x48, x69);
								let t450 = cne_r(x71, t1);
								let t451 = t449 & t450;
								let mut t452: R<2> = t450;
								if any(&t451) {
									let t453 = cat_w(lo(x71), Z2);
									let t454 = iff197201f43448af(l, lid0, t451, x0, x8, t453, &mut x72);
									let t455 = ceq_r(t454, t8);
									t452 = bsl_r(t451, t455, t452);
								}
								let t456 = t449 & t452;
								if any(&t456) {
									let t457: R<2>;
									let t458 = bits(&t456);
									if t458.count_ones() <= 2 {
										let t459 = words2(x4);
										let t460 = words2(x24);
										let t461 = words4(x72);
										let mut t462 = [0u32; 8];
										let mut t463 = t458;
										while t463 != 0 {
											let j = t463.trailing_zeros() as usize;
											t463 &= t463 - 1;
											let t464 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t459[j], t460[j], ((t461[8 + j] as u64) << 32 | t461[j] as u64) as i64);
											t462[j] = t464;
										}
										t457 = regs2(t462);
									} else {
										t457 = i54bcb1da4862f156(l, lid0, t456, x1, x4, x24, x72);
									}
									x73 = t457;
									let t465 = cne_r(x73, t1);
									let t466 = t456 & t465;
									if any(&t466) {
										let t467 = x73 + t8;
										let t468 = t48 * t467;
										let t469 = x4 + t468;
										let t470 = ix_on(t466, t469);
										x74 = ld_u32(x1 as *const u8, t470, 1);
										let t471: R<2>;
										let t472 = bits(&t466);
										if t472.count_ones() <= 2 {
											let t473 = words2(x74);
											let mut t474 = [0u32; 8];
											let mut t475 = t472;
											while t475 != 0 {
												let j = t475.trailing_zeros() as usize;
												t475 &= t475 - 1;
												let t476 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t473[j]);
												t474[j] = t476;
											}
											t471 = regs2(t474);
										} else {
											t471 = i08a8dcbf66ebc119(l, lid0, t466, x74);
										}
										let t477 = splat(6u32);
										let t478 = clt_r(t471, t477);
										let t479 = t466 & t478;
										let mut t480: R<2> = t478;
										if any(&t479) {
											let t481: R<2>;
											let t482 = bits(&t479);
											if t482.count_ones() <= 2 {
												let t483 = words2(x74);
												let mut t484 = [0u32; 8];
												let mut t485 = t482;
												while t485 != 0 {
													let j = t485.trailing_zeros() as usize;
													t485 &= t485 - 1;
													let t486 = i0e1cf35503f2806a(l, lid0, splat(u32::MAX), t483[j]);
													t484[j] = t486;
												}
												t481 = regs2(t484);
											} else {
												t481 = i573ef13bf854d876(l, lid0, t479, x74);
											}
											let t487: R<2>;
											let t488 = bits(&t479);
											if t488.count_ones() <= 2 {
												let t489 = words2(x74);
												let mut t490 = [0u32; 8];
												let mut t491 = t488;
												while t491 != 0 {
													let j = t491.trailing_zeros() as usize;
													t491 &= t491 - 1;
													let t492 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t489[j]);
													t490[j] = t492;
												}
												t487 = regs2(t490);
											} else {
												t487 = i08a8dcbf66ebc119(l, lid0, t479, x74);
											}
											let t493: R<2>;
											let t494 = bits(&t479);
											if t494.count_ones() <= 2 {
												let t495 = words2(t487);
												let mut t496 = [0u32; 8];
												let mut t497 = t494;
												while t497 != 0 {
													let j = t497.trailing_zeros() as usize;
													t497 &= t497 - 1;
													let t498 = icf4397005e52595b(l, lid0, splat(u32::MAX), t495[j]);
													t496[j] = t498;
												}
												t493 = regs2(t496);
											} else {
												t493 = i85d1fdb37ae7eb81(l, lid0, t479, t487);
											}
											let t499 = ceq_r(t481, t493);
											t480 = bsl_r(t479, t499, t480);
										}
										let t500 = t466 & t480;
										{
											x70 = bsl_r(t500, x74, x70);
										}
									}
								}
							}
							let t501 = cne_r(x70, t1);
							let t502 = t437 & t501;
							{
								let t503: R<2>;
								let t504 = bits(&t502);
								if t504.count_ones() <= 2 {
									let t505 = words2(x70);
									let mut t506 = [0u32; 8];
									let mut t507 = t504;
									while t507 != 0 {
										let j = t507.trailing_zeros() as usize;
										t507 &= t507 - 1;
										let t508 = ia7539ad540ac8326(l, lid0, splat(u32::MAX), t505[j]);
										t506[j] = t508;
									}
									t503 = regs2(t506);
								} else {
									t503 = ia483ae27748a776f(l, lid0, t502, x70);
								}
								x68 = bsl_r(t502, t503, x68);
							}
							let t509 = t437 & !t501;
							{
								let t510 = splat(6u32);
								let t511 = ceq_r(x60, t510);
								let t512 = x11 & t511;
								let t513 = !t512;
								let t514 = t513 | x52;
								let t515 = t509 & t514;
								{
									x67 = bsl_r(t515, x25, x67);
									x68 = bsl_r(t515, x25, x68);
									let t516 = x25;
									x25 = x25 - t515;
								}
							}
						}
						let t517 = t48 * x24;
						let t518 = x4 + t517;
						let t519 = words2(t518);
						stj_u32(t433, x61, |j| (x1 as *mut u8).add(t519[j] as usize * 1));
						let t520: R<2> = lo(x50);
						let t521 = x24 + t8;
						let t522 = t48 * t521;
						let t523 = x4 + t522;
						let t524 = words2(t523);
						stj_u32(t433, t520, |j| (x1 as *mut u8).add(t524[j] as usize * 1));
						let t525 = x24 + t9;
						let t526 = t48 * t525;
						let t527 = x4 + t526;
						let t528 = words2(t527);
						stj_u32(t433, x51, |j| (x1 as *mut u8).add(t528[j] as usize * 1));
						let t529: R<2> = R(core::array::from_fn(|r| vshlq_u32(x53[r], vdupq_n_s32((8u32 & 31) as i32))));
						let t530 = x62 | t529;
						let t531: R<2> = R(core::array::from_fn(|r| vshlq_u32(x63[r], vdupq_n_s32((16u32 & 31) as i32))));
						let t532 = t530 | t531;
						let t533 = splat(3u32);
						let t534 = x24 + t533;
						let t535 = t48 * t534;
						let t536 = x4 + t535;
						let t537 = words2(t536);
						stj_u32(t433, t532, |j| (x1 as *mut u8).add(t537[j] as usize * 1));
						let t538: R<2> = lo(x47);
						let t539 = x24 + t48;
						let t540 = t48 * t539;
						let t541 = x4 + t540;
						let t542 = words2(t541);
						stj_u32(t433, t538, |j| (x1 as *mut u8).add(t542[j] as usize * 1));
						let t543: R<2> = lo(x48);
						let t544 = x24 + t295;
						let t545 = t48 * t544;
						let t546 = x4 + t545;
						let t547 = words2(t546);
						stj_u32(t433, t543, |j| (x1 as *mut u8).add(t547[j] as usize * 1));
						let t548 = splat(6u32);
						let t549 = x24 + t548;
						let t550 = t48 * t549;
						let t551 = x4 + t550;
						let t552 = words2(t551);
						stj_u32(t433, x67, |j| (x1 as *mut u8).add(t552[j] as usize * 1));
						x75 = t7;
						x76 = 0u32;
						let mut t553 = t433;
						loop {
							let t554 = splat(x76);
							let t555 = clt_r(t554, x51);
							t553 = t553 & t555;
							if !any(&t553) { break; }
							let t556 = splat(x76);
							x77 = i56ad833411b3f4b2(l, lid0, t553, x0, x8, x9, x47, x48, t556);
							let t557 = cat_w(lo(x77), Z2);
							x79 = iff197201f43448af(l, lid0, t553, x0, x8, t557, &mut x78);
							x80 = t7;
							let t558 = x24 + t52;
							let t559 = splat(4u32.wrapping_mul(x76));
							x81 = t558 + t559;
							let t560 = t48 * x81;
							let t561 = x4 + t560;
							let t562 = words2(t561);
							stj_u32(t553, t7, |j| (x1 as *mut u8).add(t562[j] as usize * 1));
							let t563 = ceq_r(x79, t8);
							let t564 = t553 & t563;
							if any(&t564) {
								let t565: R<2>;
								let t566 = bits(&t564);
								if t566.count_ones() <= 2 {
									let t567 = words2(x4);
									let t568 = words2(x81);
									let t569 = words4(x78);
									let mut t570 = [0u32; 8];
									let mut t571 = t566;
									while t571 != 0 {
										let j = t571.trailing_zeros() as usize;
										t571 &= t571 - 1;
										let t572 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t567[j], t568[j], ((t569[8 + j] as u64) << 32 | t569[j] as u64) as i64);
										t570[j] = t572;
									}
									t565 = regs2(t570);
								} else {
									t565 = i54bcb1da4862f156(l, lid0, t564, x1, x4, x81, x78);
								}
								x82 = t565;
								let t573 = cne_r(x82, t1);
								let t574 = cge_r(x82, x24);
								let t575 = t573 & t574;
								let t576 = t564 & t575;
								if any(&t576) {
									x79 = bsl_r(t576, t533, x79);
									let t577 = x82 + t8;
									let t578 = t48 * t577;
									let t579 = x4 + t578;
									let t580 = ix_on(t576, t579);
									let t581 = ld_u32(x1 as *const u8, t580, 1);
									x80 = bsl_r(t576, t581, x80);
								}
								let t582 = t564 & !t575;
								if any(&t582) {
									let t583 = cne_r(x82, t1);
									let t584 = t582 & t583;
									if any(&t584) {
										x79 = bsl_r(t584, t9, x79);
										let t585 = x82 + t8;
										let t586 = t48 * t585;
										let t587 = x4 + t586;
										let t588 = ix_on(t584, t587);
										let t589 = ld_u32(x1 as *const u8, t588, 1);
										x80 = bsl_r(t584, t589, x80);
									}
									let t590 = t582 & !t583;
									{
										let t591 = cne_r(x60, t1);
										let t592 = x11 & t591;
										let t593 = splat(if x76 == 0u32 { u32::MAX } else { 0 });
										let t594 = t592 & t593;
										let t595 = t590 & t594;
										{
											let t596: R<2>;
											let t597 = bits(&t595);
											if t597.count_ones() <= 2 {
												let mut t598 = [0u32; 8];
												let mut t599 = t597;
												while t599 != 0 {
													let j = t599.trailing_zeros() as usize;
													t599 &= t599 - 1;
													let t600 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
													t598[j] = t600;
												}
												t596 = regs2(t598);
											} else {
												let t601 = i1810c14a5cd977f1(l, lid0, t595, 255u32, 255u32, 0u32);
												t596 = splat(t601);
											}
											x80 = bsl_r(t595, t596, x80);
										}
										let t602 = t590 & !t594;
										{
											let t603 = ceq_r(x60, t1);
											let mut t604 = Z2;
											let t605 = t602 & t603;
											let t606 = t602 & !t603;
											{
												let t607 = splat(254u32);
												t604 = bsl_r(t605, t607, t604);
											}
											{
												t604 = bsl_r(t606, x60, t604);
											}
											let t608: R<2>;
											let t609 = bits(&t602);
											if t609.count_ones() <= 2 {
												let t610 = words2(x68);
												let t611 = words2(t604);
												let mut t612 = [0u32; 8];
												let mut t613 = t609;
												while t613 != 0 {
													let j = t613.trailing_zeros() as usize;
													t613 &= t613 - 1;
													let t614 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), t610[j], t611[j], x76);
													t612[j] = t614;
												}
												t608 = regs2(t612);
											} else {
												t608 = ice59b9c68fba87dd(l, lid0, t602, x68, t604, x76);
											}
											x80 = bsl_r(t602, t608, x80);
										}
									}
								}
							}
							let t615 = ceq_r(x79, t9);
							let t616 = ceq_r(x79, t48);
							let t617 = t615 | t616;
							let t618 = ceq_r(x79, t295);
							let t619 = t617 | t618;
							let t620 = t553 & t619;
							{
								let t621 = splat(1u32.wrapping_shl(x76 as u32));
								let t622 = x75 | t621;
								x75 = bsl_r(t620, t622, x75);
							}
							let t623 = t48 * x81;
							let t624 = x4 + t623;
							let t625 = words2(t624);
							stj_u32(t553, x79, |j| (x1 as *mut u8).add(t625[j] as usize * 1));
							let t626 = x81 + t8;
							let t627 = t48 * t626;
							let t628 = x4 + t627;
							let t629 = words2(t628);
							stj_u32(t553, x80, |j| (x1 as *mut u8).add(t629[j] as usize * 1));
							let t630: R<2> = lo(x78);
							let t631 = x81 + t9;
							let t632 = t48 * t631;
							let t633 = x4 + t632;
							let t634 = words2(t633);
							stj_u32(t553, t630, |j| (x1 as *mut u8).add(t634[j] as usize * 1));
							let t635 = shr64(x78, 32u64 as u32);
							let t636: R<2> = lo(t635);
							let t637 = x81 + t533;
							let t638 = t48 * t637;
							let t639 = x4 + t638;
							let t640 = words2(t639);
							stj_u32(t553, t636, |j| (x1 as *mut u8).add(t640[j] as usize * 1));
							let t641 = t553 & live;
							let t642 = x76;
							x76 = x76.wrapping_add(1u32);
						}
						let t643 = splat(7u32);
						let t644 = x24 + t643;
						let t645 = t48 * t644;
						let t646 = x4 + t645;
						let t647 = words2(t646);
						stj_u32(t433, x75, |j| (x1 as *mut u8).add(t647[j] as usize * 1));
						let t648 = t48 * x51;
						let t649 = t52 + t648;
						let t650 = x24 + t649;
						x24 = bsl_r(t433, t650, x24);
						let t651 = ne64(x49, x12);
						let t652 = t433 & t651;
						{
							let t653 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							x26 = bsl_r(t652, t653, x26);
						}
					}
				}
				let t654 = t208 & live;
				let t655 = x36;
				x36 = x36.wrapping_add(1u32);
				t208 = t208 & live;
			}
			if any(&live) {
				let t656 = live & x22;
				if any(&t656) {
					let t657 = t48 * x24;
					let t658 = x4 + t657;
					let t659 = words2(t658);
					stj_u32(t656, t52, |j| (x1 as *mut u8).add(t659[j] as usize * 1));
					let t660: R<2> = lo(x10);
					let t661 = x24 + t8;
					let t662 = t48 * t661;
					let t663 = x4 + t662;
					let t664 = words2(t663);
					stj_u32(t656, t660, |j| (x1 as *mut u8).add(t664[j] as usize * 1));
					let t665 = x24 + t9;
					let t666 = t48 * t665;
					let t667 = x4 + t666;
					let t668 = words2(t667);
					stj_u32(t656, t7, |j| (x1 as *mut u8).add(t668[j] as usize * 1));
					let t669 = splat(3u32);
					let t670 = x24 + t669;
					let t671 = t48 * t670;
					let t672 = x4 + t671;
					let t673 = splat(255u32);
					let t674 = words2(t672);
					stj_u32(t656, t673, |j| (x1 as *mut u8).add(t674[j] as usize * 1));
					let t675 = x24 + t48;
					let t676 = t48 * t675;
					let t677 = x4 + t676;
					let t678 = words2(t677);
					stj_u32(t656, t1, |j| (x1 as *mut u8).add(t678[j] as usize * 1));
					let t679 = splat(5u32);
					let t680 = x24 + t679;
					let t681 = t48 * t680;
					let t682 = x4 + t681;
					let t683 = words2(t682);
					stj_u32(t656, t1, |j| (x1 as *mut u8).add(t683[j] as usize * 1));
					let t684 = splat(6u32);
					let t685 = x24 + t684;
					let t686 = t48 * t685;
					let t687 = x4 + t686;
					let t688 = words2(t687);
					stj_u32(t656, t1, |j| (x1 as *mut u8).add(t688[j] as usize * 1));
					let t689 = splat(7u32);
					let t690 = x24 + t689;
					let t691 = t48 * t690;
					let t692 = x4 + t691;
					let t693 = words2(t692);
					stj_u32(t656, t7, |j| (x1 as *mut u8).add(t693[j] as usize * 1));
					let t694 = x4 + t78;
					let t695 = words2(t694);
					stj_u32(t656, x25, |j| (x1 as *mut u8).add(t695[j] as usize * 1));
					res = bsl_r(t656, t7, res);
					live = live & !t656;
				}
				if any(&live) {
					let t696 = t48 * x24;
					let t697 = x4 + t696;
					let t698 = splat(6u32);
					let t699 = words2(t697);
					stj_u32(live, t698, |j| (x1 as *mut u8).add(t699[j] as usize * 1));
					let t700: R<2> = lo(x10);
					let t701 = x24 + t8;
					let t702 = t48 * t701;
					let t703 = x4 + t702;
					let t704 = words2(t703);
					stj_u32(live, t700, |j| (x1 as *mut u8).add(t704[j] as usize * 1));
					let t705 = x24 + t9;
					let t706 = t48 * t705;
					let t707 = x4 + t706;
					let t708 = words2(t707);
					stj_u32(live, x23, |j| (x1 as *mut u8).add(t708[j] as usize * 1));
					let t709 = splat(3u32);
					let t710 = x24 + t709;
					let t711 = t48 * t710;
					let t712 = x4 + t711;
					let t713 = splat(255u32);
					let t714 = words2(t712);
					stj_u32(live, t713, |j| (x1 as *mut u8).add(t714[j] as usize * 1));
					let t715 = x24 + t48;
					let t716 = t48 * t715;
					let t717 = x4 + t716;
					let t718 = words2(t717);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t718[j] as usize * 1));
					let t719 = splat(5u32);
					let t720 = x24 + t719;
					let t721 = t48 * t720;
					let t722 = x4 + t721;
					let t723 = words2(t722);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t723[j] as usize * 1));
					let t724 = x24 + t698;
					let t725 = t48 * t724;
					let t726 = x4 + t725;
					let t727 = words2(t726);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t727[j] as usize * 1));
					x83 = t7;
					x84 = 0u32;
					let mut t728 = live;
					loop {
						let t729 = splat(x84);
						let t730 = clt_r(t729, x23);
						t728 = t728 & t730;
						if !any(&t728) { break; }
						let t731 = splat64(((-1i32) as i64) as u64);
						let t732 = splat64(((-1i32) as i64) as u64);
						let t733 = splat(x84);
						x85 = i56ad833411b3f4b2(l, lid0, t728, x0, x8, x9, t731, t732, t733);
						let t734 = ceq_r(x85, t1);
						let t735 = t728 & t734;
						{
							res = bsl_r(t735, t52, res);
							live = live & !t735;
						}
						let t736 = t728 & live;
						if any(&t736) {
							let t737 = cat_w(lo(x85), Z2);
							x87 = iff197201f43448af(l, lid0, t736, x0, x8, t737, &mut x86);
							x88 = t7;
							let t738 = x24 + t52;
							let t739 = splat(4u32.wrapping_mul(x84));
							x89 = t738 + t739;
							let t740 = ceq_r(x87, t8);
							let t741 = t736 & t740;
							if any(&t741) {
								let t742: R<2>;
								let t743 = bits(&t741);
								if t743.count_ones() <= 2 {
									let t744 = words2(x4);
									let t745 = words2(x24);
									let t746 = words4(x86);
									let mut t747 = [0u32; 8];
									let mut t748 = t743;
									while t748 != 0 {
										let j = t748.trailing_zeros() as usize;
										t748 &= t748 - 1;
										let t749 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t744[j], t745[j], ((t746[8 + j] as u64) << 32 | t746[j] as u64) as i64);
										t747[j] = t749;
									}
									t742 = regs2(t747);
								} else {
									t742 = i54bcb1da4862f156(l, lid0, t741, x1, x4, x24, x86);
								}
								x90 = t742;
								let t750 = ceq_r(x90, t1);
								let t751 = t741 & t750;
								{
									res = bsl_r(t751, t698, res);
									live = live & !t751;
								}
								let t752 = t741 & live;
								if any(&t752) {
									x87 = bsl_r(t752, t9, x87);
									let t753 = x90 + t8;
									let t754 = t48 * t753;
									let t755 = x4 + t754;
									let t756 = ix_on(t752, t755);
									let t757 = ld_u32(x1 as *const u8, t756, 1);
									x88 = bsl_r(t752, t757, x88);
								}
							}
							let t758 = t736 & !t740;
							if any(&t758) {
								let t759 = ceq_r(x87, t698);
								let t760 = t758 & t759;
								{
									res = bsl_r(t760, t698, res);
									live = live & !t760;
								}
								let t761 = t758 & !t759;
								if any(&t761) {
									let t762 = ceq_r(x87, t7);
									let t763 = t761 & t762;
									{
										res = bsl_r(t763, t52, res);
										live = live & !t763;
									}
								}
							}
							let t764 = t736 & live;
							if any(&t764) {
								let t765 = splat(1u32.wrapping_shl(x84 as u32));
								let t766 = x83 | t765;
								x83 = bsl_r(t764, t766, x83);
								let t767 = t48 * x89;
								let t768 = x4 + t767;
								let t769 = words2(t768);
								stj_u32(t764, x87, |j| (x1 as *mut u8).add(t769[j] as usize * 1));
								let t770 = x89 + t8;
								let t771 = t48 * t770;
								let t772 = x4 + t771;
								let t773 = words2(t772);
								stj_u32(t764, x88, |j| (x1 as *mut u8).add(t773[j] as usize * 1));
								let t774: R<2> = lo(x86);
								let t775 = x89 + t9;
								let t776 = t48 * t775;
								let t777 = x4 + t776;
								let t778 = words2(t777);
								stj_u32(t764, t774, |j| (x1 as *mut u8).add(t778[j] as usize * 1));
								let t779 = shr64(x86, 32u64 as u32);
								let t780: R<2> = lo(t779);
								let t781 = x89 + t709;
								let t782 = t48 * t781;
								let t783 = x4 + t782;
								let t784 = words2(t783);
								stj_u32(t764, t780, |j| (x1 as *mut u8).add(t784[j] as usize * 1));
							}
						}
						let t785 = t728 & live;
						let t786 = x84;
						x84 = x84.wrapping_add(1u32);
						t728 = t728 & live;
					}
					if any(&live) {
						let t787 = splat(7u32);
						let t788 = x24 + t787;
						let t789 = t48 * t788;
						let t790 = x4 + t789;
						let t791 = words2(t790);
						stj_u32(live, x83, |j| (x1 as *mut u8).add(t791[j] as usize * 1));
						let t792 = x4 + t78;
						let t793 = words2(t792);
						stj_u32(live, x25, |j| (x1 as *mut u8).add(t793[j] as usize * 1));
						res = bsl_r(live, t7, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `probe_past`.
pub(super) unsafe fn i145fa368077975ce(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(184u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(4294967295u32);
	let t3 = cne_r(t1, t2);
	let t4 = live & t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6 = x0 + splat64(184u64);
		let t7 = lda_u32(t6, t4);
		let t8 = iafd14c18336caf38(l, lid0, t4, x1, x2, t7);
		let t9 = x0 + splat64(192u64);
		let t10 = lda_u64(t9, t4);
		let t11 = ge64s(t8, t10);
		t5 = bsl_r(t4, t11, t5);
	}
	res = t5;
	return res;
}

/// `refuse`.
#[inline]
pub(super) unsafe fn i146bee5e3689b34e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut live = k;
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(8u64);
	let t4 = Z2;
	let t5 = splat(x1);
	let t6 = i141511a9b46e88c6(l, lid0, live, t3, t4, t5);
}

/// `po_search`.
pub(super) unsafe fn i1472e656420ec4e1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<4>, x3: *const u8, x4: R<2>, x5: *const u8) -> R<2> {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x20: u32 = 0;
	let mut x23: u32 = 0;
	let mut x26: u32 = 0;
	let mut x40: u32 = 0;
	let [mut x6, mut x8, mut x13, mut x14, mut x15, mut x19, mut x21, mut x22, mut x24, mut x25, mut x30, mut x31, mut x32, mut x33, mut x34, mut x36, mut x37, mut x38, mut x39] = [Z2; 19];
	let [mut x10, mut x11, mut x12, mut x16, mut x17, mut x18, mut x27, mut x28, mut x29, mut x35] = [Z4; 10];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	x6 = t0;
	x7 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = iota(x1i);
		let t3 = ix_on(t1, t2);
		let t4 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t3, 56);
		let t5 = splat(x7);
		let t6 = clt_r(t5, t4);
		t1 = t1 & t6;
		if !any(&t1) { break; }
		let mut t7 = Z2;
		let t8 = shr64(x2, (x7 as u64) as u32);
		let t9 = splat(1u32);
		let t10 = lo(t8) & t9;
		let t11 = ne64(cat_w(t10, Z2), splat64(0u64));
		let t12 = t1 & !t11;
		let mut t13: R<2> = t11;
		if any(&t12) {
			let t14 = splat(x7);
			let t15 = ibe32150a698959e2(l, lid0, t12, x0, x1b, x1i, t14);
			let t16 = !t15;
			t13 = bsl_r(t12, t16, t13);
		}
		let t17 = t1 & t13;
		if any(&t17) {
			t7 = t7 | t17;
		}
		let t18: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t1[r], live[r]), t7[r])));
		if any(&t18) {
			let t19 = splat(12u32);
			let t20 = ceq_r(x6, t19);
			let t21 = t18 & t20;
			{
				let t22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t21, t22, res);
				live = live & !t21;
			}
			let t23: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t18[r], live[r]), t7[r])));
			if any(&t23) {
				let t24 = splat(114688u32);
				let t25 = x4 + t24;
				let t26 = t25 + x6;
				let t27 = splat((x7 as u8) as u32);
				let t28 = words2(t26);
				stj_u8(t23, t27, |j| (x3 as *mut u8).add(t28[j] as usize * 1));
				let t29 = x6;
				x6 = x6 - t23;
			}
		}
		let t30 = t1 & live;
		let t31 = x7;
		x7 = x7.wrapping_add(1u32);
		t1 = t1 & live;
	}
	if any(&live) {
		let t32 = splat(2u32);
		let t33 = clt_r(x6, t32);
		let t34 = live & t33;
		{
			let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t34, t35, res);
			live = live & !t34;
		}
		if any(&live) {
			let t36 = splat(1u32);
			x8 = R(core::array::from_fn(|r| vshlq_u32(t36[r], vreinterpretq_s32_u32(vandq_u32(x6[r], vdupq_n_u32(31))))));
			x9 = 0u32;
			let mut t37 = live;
			loop {
				let t38 = splat(x9);
				let t39 = clt_r(t38, x8);
				t37 = t37 & t39;
				if !any(&t37) { break; }
				let t40 = splat(24u32.wrapping_mul(x9));
				let t41 = x4 + t40;
				let t42 = splat64(18446744073709551615u64);
				let t43 = words2(t41);
				stj_u64(t37, t42, |j| (x3 as *mut u8).add(t43[j] as usize * 1));
				let t44 = t37 & live;
				let t45 = x9;
				x9 = x9.wrapping_add(1u32);
			}
			x10 = x2;
			let t46 = splat64(0u64);
			x11 = t46;
			x12 = splat64(65536u64);
			let t47 = i316bdf9df5c3c392(l, lid0, live, x0, x1b, x1i, &mut x10, &mut x11, &mut x12);
			let t48 = !t47;
			let t49 = live & t48;
			{
				let t50 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t49, t50, res);
				live = live & !t49;
			}
			if any(&live) {
				let t51: R<2>;
				let t52 = bits(&live);
				if t52.count_ones() <= 2 {
					let t53 = words2(x4);
					let t54 = words2(x6);
					let t55 = words4(x10);
					let mut t56 = [0u32; 8];
					let mut t57 = t52;
					while t57 != 0 {
						let j = t57.trailing_zeros() as usize;
						t57 &= t57 - 1;
						let t58 = if1cf36945f8fbd4c(l, lid0, splat(u32::MAX), x3, t53[j], t54[j], (t55[8 + j] as u64) << 32 | t55[j] as u64);
						t56[j] = t58;
					}
					t51 = regs2(t56);
				} else {
					t51 = i33edcec6add2c627(l, lid0, live, x3, x4, x6, x10);
				}
				x13 = t51;
				let t59 = splat(24u32);
				let t60 = t59 * x13;
				let t61 = x4 + t60;
				let t62 = words2(t61);
				stj_u64(live, x11, |j| (x3 as *mut u8).add(t62[j] as usize * 1));
				let t63 = t59 * x13;
				let t64 = x4 + t63;
				let t65 = splat(8u32);
				let t66 = t64 + t65;
				let t67 = words2(t66);
				stj_u64(live, x12, |j| (x3 as *mut u8).add(t67[j] as usize * 1));
				let t68 = t59 * x13;
				let t69 = x4 + t68;
				let t70 = splat(16u32);
				let t71 = t69 + t70;
				let t72 = words2(t71);
				stj_u64(live, x10, |j| (x3 as *mut u8).add(t72[j] as usize * 1));
				let t73 = splat(98304u32);
				let t74 = x4 + t73;
				let t75 = splat(4u32);
				let t76 = t75 * x13;
				let t77 = t74 + t76;
				let t78 = splat(4294967295u32);
				let t79 = words2(t77);
				stj_u32(live, t78, |j| (x3 as *mut u8).add(t79[j] as usize * 1));
				x14 = bsl_r(live, x13, x14);
				let mut t80 = live;
				loop {
					let t81 = clt_r(x14, x8);
					t80 = t80 & t81;
					if !any(&t80) { break; }
					let mut t82 = Z2;
					let t83 = t59 * x14;
					x15 = x4 + t83;
					let t84 = ix_on(t80, x15);
					x16 = ld_u64(x3 as *const u8, t84, 1);
					let t85 = eq64(x16, splat64(18446744073709551615u64));
					let t86 = t80 & t85;
					if any(&t86) {
						t82 = t82 | t86;
					}
					let t87: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t80[r], live[r]), t82[r])));
					if any(&t87) {
						let t88 = x15 + t65;
						let t89 = ix_on(t87, t88);
						x17 = ld_u64(x3 as *const u8, t89, 1);
						let t90 = x15 + t70;
						let t91 = ix_on(t87, t90);
						x18 = ld_u64(x3 as *const u8, t91, 1);
						x19 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x20 = 0u32;
						let mut t92 = t87;
						loop {
							let t93 = splat(x20);
							let t94 = clt_r(t93, x6);
							t92 = t92 & t94;
							if !any(&t92) { break; }
							let mut t95 = Z2;
							let t96 = splat(114688u32);
							let t97 = x4 + t96;
							let t98 = splat(x20);
							let t99 = t97 + t98;
							let t100 = ix_on(t92, t99);
							x21 = ld_u8(x3 as *const u8, t100, 1);
							let t101: R<2> = R(core::array::from_fn(|r| vshlq_u32(x14[r], vnegq_s32(vdupq_n_s32((x20 & 31) as i32)))));
							let t102 = t101 & t36;
							let t103 = cne_r(t102, t0);
							let t104: R<2> = lo(x21);
							let t105 = shrv64(x18, t104);
							let t106 = lo(t105) & t36;
							let t107 = ne64(cat_w(t106, Z2), splat64(0u64));
							let t108 = t103 | t107;
							let t109 = t92 & t108;
							if any(&t109) {
								t95 = t95 | t109;
							}
							let t110: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t92[r], live[r]), t95[r])));
							if any(&t110) {
								let t111 = i1f159347d21fb71c(l, lid0, t110, x0, x1b, x1i, x21, x18, &mut x22);
								let t112 = cne_r(t111, t0);
								let t113 = t110 & t112;
								{
									let t114 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
									x19 = bsl_r(t113, t114, x19);
								}
							}
							let t115 = t92 & live;
							let t116 = x20;
							x20 = x20.wrapping_add(1u32);
						}
						x23 = 0u32;
						let mut t117 = t87;
						loop {
							let t118 = splat(x23);
							let t119 = clt_r(t118, x6);
							t117 = t117 & t119;
							if !any(&t117) { break; }
							let mut t120 = Z2;
							let t121 = splat(114688u32);
							let t122 = x4 + t121;
							let t123 = splat(x23);
							let t124 = t122 + t123;
							let t125 = ix_on(t117, t124);
							x24 = ld_u8(x3 as *const u8, t125, 1);
							let t126: R<2> = R(core::array::from_fn(|r| vshlq_u32(x14[r], vnegq_s32(vdupq_n_s32((x23 & 31) as i32)))));
							let t127 = t126 & t36;
							let t128 = cne_r(t127, t0);
							let t129: R<2> = lo(x24);
							let t130 = shrv64(x18, t129);
							let t131 = lo(t130) & t36;
							let t132 = ne64(cat_w(t131, Z2), splat64(0u64));
							let t133 = t128 | t132;
							let t134 = t117 & t133;
							if any(&t134) {
								t120 = t120 | t134;
							}
							let t135: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t117[r], live[r]), t120[r])));
							if any(&t135) {
								let t136 = t135 & x19;
								let mut t137: R<2> = x19;
								if any(&t136) {
									let t138 = i1f159347d21fb71c(l, lid0, t136, x0, x1b, x1i, x24, x18, &mut x25);
									let t139 = ceq_r(t138, t0);
									t137 = bsl_r(t136, t139, t137);
								}
								let t140 = t135 & t137;
								if any(&t140) {
									t120 = t120 | t140;
								}
								let t141: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t135[r], live[r]), t120[r])));
								if any(&t141) {
									let t142 = i8686bff89cf966cd(l, lid0, t141, x0, x1b, x1i, x24, x18);
									let t143 = iota(0u32);
									let t144 = ix_on(t141, t143);
									let t145 = ld_u32((t142.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t144, 48);
									let t146 = ceq_r(t145, t0);
									let t147 = t141 & t146;
									{
										let t148 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
										res = bsl_r(t147, t148, res);
										live = live & !t147;
									}
									let t149: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t141[r], live[r]), t120[r])));
									if any(&t149) {
										let t150: R<4>;
										let t151 = bits(&t149);
										if t151.count_ones() <= 2 {
											let t152 = words4(x16);
											let t153 = words4(x17);
											let mut t154 = [0u32; 16];
											let mut t155 = t151;
											while t155 != 0 {
												let j = t155.trailing_zeros() as usize;
												t155 &= t155 - 1;
												let t156: *const u8 = ((t142.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
												let t157 = i025dfe3168e63efa(l, lid0, splat(u32::MAX), t156, (t152[8 + j] as u64) << 32 | t152[j] as u64, (t153[8 + j] as u64) << 32 | t153[j] as u64);
												let t158: u64 = t157;
												t154[j] = t158 as u32;
												t154[8 + j] = (t158 >> 32) as u32;
											}
											t150 = regs4(t154);
										} else {
											t150 = i4f63b893f0b2e6ea(l, lid0, t149, t142.as_ptr() as *const u8, 0u32, x16, x17);
										}
										x27 = t150;
										let t159 = ix_on(t149, t143);
										let t160 = ld_u64((t142.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t159, 48);
										let t161: R<4>;
										let t162 = bits(&t149);
										if t162.count_ones() <= 2 {
											let t163 = words4(x17);
											let t164 = words4(t160);
											let mut t165 = [0u32; 16];
											let mut t166 = t162;
											while t166 != 0 {
												let j = t166.trailing_zeros() as usize;
												t166 &= t166 - 1;
												let t167 = i99c9379ce0cd9f77(l, lid0, splat(u32::MAX), (t163[8 + j] as u64) << 32 | t163[j] as u64, (t164[8 + j] as u64) << 32 | t164[j] as u64);
												let t168: u64 = t167;
												t165[j] = t168 as u32;
												t165[8 + j] = (t168 >> 32) as u32;
											}
											t161 = regs4(t165);
										} else {
											t161 = i616d0a8b86b7a04e(l, lid0, t149, x17, t160);
										}
										x28 = t161;
										let t169: R<2> = lo(x24);
										let t170 = shlv64(splat64(1u64), t169);
										x29 = x18 | t170;
										let t171 = i316bdf9df5c3c392(l, lid0, t149, x0, x1b, x1i, &mut x29, &mut x27, &mut x28);
										let t172 = !t171;
										let t173 = t149 & t172;
										{
											let t174 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											res = bsl_r(t173, t174, res);
											live = live & !t173;
										}
										let t175: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t149[r], live[r]), t120[r])));
										if any(&t175) {
											let t176: R<2>;
											let t177 = bits(&t175);
											if t177.count_ones() <= 2 {
												let t178 = words2(x4);
												let t179 = words2(x6);
												let t180 = words4(x29);
												let mut t181 = [0u32; 8];
												let mut t182 = t177;
												while t182 != 0 {
													let j = t182.trailing_zeros() as usize;
													t182 &= t182 - 1;
													let t183 = if1cf36945f8fbd4c(l, lid0, splat(u32::MAX), x3, t178[j], t179[j], (t180[8 + j] as u64) << 32 | t180[j] as u64);
													t181[j] = t183;
												}
												t176 = regs2(t181);
											} else {
												t176 = i33edcec6add2c627(l, lid0, t175, x3, x4, x6, x29);
											}
											x30 = t176;
											let t184 = t59 * x30;
											x31 = x4 + t184;
											let t185 = ix_on(t175, x31);
											let t186 = ld_u64(x3 as *const u8, t185, 1);
											let t187 = lt64(x27, t186);
											let t188 = t175 & t187;
											{
												let t189 = words2(x31);
												stj_u64(t188, x27, |j| (x3 as *mut u8).add(t189[j] as usize * 1));
												let t190 = x31 + t65;
												let t191 = words2(t190);
												stj_u64(t188, x28, |j| (x3 as *mut u8).add(t191[j] as usize * 1));
												let t192 = x31 + t70;
												let t193 = words2(t192);
												stj_u64(t188, x29, |j| (x3 as *mut u8).add(t193[j] as usize * 1));
												let t194 = splat(x23.wrapping_shl(16u32 as u32));
												let t195 = x14 | t194;
												let t196 = x4 + t73;
												let t197 = t75 * x30;
												let t198 = t196 + t197;
												let t199 = words2(t198);
												stj_u32(t188, t195, |j| (x3 as *mut u8).add(t199[j] as usize * 1));
											}
										}
									}
								}
							}
							let t200 = t117 & live;
							let t201 = x23;
							x23 = x23.wrapping_add(1u32);
							t117 = t117 & live;
						}
					}
					let t202 = t80 & live;
					let t203 = x14;
					x14 = x14 - t202;
					t80 = t80 & live;
				}
				if any(&live) {
					x32 = x8 - t36;
					let t204 = t59 * x32;
					let t205 = x4 + t204;
					let t206 = ix_on(live, t205);
					let t207 = ld_u64(x3 as *const u8, t206, 1);
					let t208 = eq64(t207, splat64(18446744073709551615u64));
					let t209 = live & t208;
					{
						let t210 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t209, t210, res);
						live = live & !t209;
					}
					if any(&live) {
						x33 = bsl_r(live, t0, x33);
						x34 = bsl_r(live, x32, x34);
						let mut t211 = live;
						loop {
							let t212 = bits(&t211);
							if t212.count_ones() <= 2 {
								let mut t213 = t212;
								while t213 != 0 {
									let j = t213.trailing_zeros() as usize;
									t213 &= t213 - 1;
									let t214 = words2(x4);
									let mut x4_j: u32 = t214[j];
									let t215 = words2(x33);
									let mut x33_j: u32 = t215[j];
									let t216 = words2(x34);
									let mut x34_j: u32 = t216[j];
									loop {
										if !((x3.wrapping_add((x4_j.wrapping_add(98304u32).wrapping_add(4u32.wrapping_mul(x34_j)) as u64) as usize) as *const u32).read_unaligned() != 4294967295u32) { break; }
										let t217 = x33_j;
										x33_j = x33_j.wrapping_add(1u32);
										x34_j = (x3.wrapping_add((x4_j.wrapping_add(98304u32).wrapping_add(4u32.wrapping_mul(x34_j)) as u64) as usize) as *const u32).read_unaligned() & 65535u32;
									}
									let mut t218 = words2(x33);
									t218[j] = x33_j as u32;
									x33 = regs2(t218);
									let mut t219 = words2(x34);
									t219[j] = x34_j as u32;
									x34 = regs2(t219);
								}
								break;
							}
							let t220 = x4 + t73;
							let t221 = t75 * x34;
							let t222 = t220 + t221;
							let t223 = ix_on(t211, t222);
							let t224 = ld_u32(x3 as *const u8, t223, 1);
							let t225 = cne_r(t224, t78);
							t211 = t211 & t225;
							if !any(&t211) { break; }
							let t226 = x33;
							x33 = x33 - t211;
							let t227 = t211 & live;
							if any(&t227) {
								let t228 = x4 + t73;
								let t229 = t75 * x34;
								let t230 = t228 + t229;
								let t231 = ix_on(t227, t230);
								let t232 = ld_u32(x3 as *const u8, t231, 1);
								let t233 = splat(65535u32);
								x34 = t232 & t233;
							}
						}
						x35 = bsl_w(live, t46, x35);
						x36 = bsl_r(live, x33, x36);
						x37 = bsl_r(live, x32, x37);
						let mut t234 = live;
						loop {
							let t235 = x4 + t73;
							let t236 = t75 * x37;
							let t237 = t235 + t236;
							let t238 = ix_on(t234, t237);
							let t239 = ld_u32(x3 as *const u8, t238, 1);
							let t240 = cne_r(t239, t78);
							t234 = t234 & t240;
							if !any(&t234) { break; }
							let t241 = splat(114688u32);
							let t242 = x4 + t241;
							let t243 = x4 + t73;
							let t244 = t75 * x37;
							let t245 = t243 + t244;
							let t246 = ix_on(t234, t245);
							let t247 = ld_u32(x3 as *const u8, t246, 1);
							let t248: R<2> = R(core::array::from_fn(|r| vshlq_u32(t247[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
							let t249 = t242 + t248;
							let t250 = ix_on(t234, t249);
							x38 = ld_u8(x3 as *const u8, t250, 1);
							let t251 = x36 - t36;
							let t252 = x36;
							x36 = t251;
							let t253: R<2> = R(core::array::from_fn(|r| vandq_u32(x38[r], vdupq_n_u32(255))));
							let t254 = iota(x1i);
							let t255 = ix_on(t234, t254);
							let t256 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t255, 56);
							let t257 = t256 + t59;
							let t258 = t257 + x36;
							let t259 = words2(t258);
							stj_u8(t234, t253, |j| (x5 as *mut u8).add(t259[j] as usize * 1));
							let t260: R<2> = lo(x38);
							let t261 = shlv64(splat64(1u64), t260);
							let t262 = x35 | t261;
							x35 = bsl_w(t234, t262, x35);
							let t263 = t234 & live;
							if any(&t263) {
								let t264 = x4 + t73;
								let t265 = t75 * x37;
								let t266 = t264 + t265;
								let t267 = ix_on(t263, t266);
								let t268 = ld_u32(x3 as *const u8, t267, 1);
								let t269 = splat(65535u32);
								x37 = t268 & t269;
							}
						}
						x39 = bsl_r(live, x33, x39);
						x40 = 0u32;
						loop {
							if !(x40 < 64u32) { break; }
							let t270 = shr64(x35, (x40 as u64) as u32);
							let t271 = lo(t270) & t36;
							let t272 = eq64(cat_w(t271, Z2), splat64(0u64));
							let t273 = live & t272;
							if any(&t273) {
								let t274 = iota(x1i);
								let t275 = ix_on(t273, t274);
								let t276 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t275, 56);
								let t277 = t276 + t59;
								let t278 = t277 + x39;
								let t279 = splat((x40 as u8) as u32);
								let t280 = words2(t278);
								stj_u8(t273, t279, |j| (x5 as *mut u8).add(t280[j] as usize * 1));
								let t281 = x39;
								x39 = x39 - t273;
							}
							let t282 = x40;
							x40 = x40.wrapping_add(1u32);
						}
						let t283 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(live, t283, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `semi_change_header_inner`.
pub(super) unsafe fn i148d731f91f8796d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		if ((((((arg2.wrapping_add(56usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg2.wrapping_add(8usize) as *const u64).read_unaligned() as u32);
			i73421e08a0bddd8a(l, lid0, live, t11, t12);
			let t13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t14 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t13, (t14.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(56usize) as *const u32).read_unaligned()).wrapping_shr((1u32) as u32)) & (1u32))) != 0) {
			let t15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t15.wrapping_add(344usize) as *mut u32).write_unaligned(1u32);
			let t16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t16.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t17.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t18 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t18.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t19 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t19.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t20 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t20.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t21 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t21.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t22 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t22.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t23 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t23.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t24 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t24.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t25 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t25.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t26 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t26.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t27 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t27.wrapping_add(392usize) as *mut u32).write_unaligned(0u32);
			let t28 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t28.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t29 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t29.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t30 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t30.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t31 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t31.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t32 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t32.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t33 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t33.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t34 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t34.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t35 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t35.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t36 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t36.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t37 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t37.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t38 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t38.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t39 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t39.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t40 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t40.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t41 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t41.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t42 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t42.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t43 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t43.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t44 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t44.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t45 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t45.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t46 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t46.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t47 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t48 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t47, (t48.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `ukl_sg_shuffle_up_u64`.
pub(super) unsafe fn i149db4536e109112(l: &Launch, lid0: u32, x0: R<4>, x1: u32) -> R<4> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z4;
	let t0: R<2> = lo(x0);
	x2 = if6a0d53e184e9146(l, lid0, splat(u32::MAX), t0, x1);
	let t1 = shr64(x0, 32u64 as u32);
	let t2: R<2> = lo(t1);
	x3 = if6a0d53e184e9146(l, lid0, splat(u32::MAX), t2, x1);
	let t3: R<2> = lo(x3);
	let t4 = shl64(cat_w(t3, Z2), 32u64 as u32);
	let t5: R<2> = lo(x2);
	res = t4 | cat_w(t5, Z2);
	return res;
}

/// `ix_rank`.
pub(super) unsafe fn i14b5bebec700f947(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	let t0 = iota(x2);
	let t1 = splat(!63u32);
	x3 = t0 & t1;
	let t2 = splat(64u32);
	let t3 = x3 + t2;
	let t4 = clt_r(t3, x1);
	let mut t5 = Z2;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		let t8 = x3 + t2;
		t5 = bsl_r(t6, t8, t5);
	}
	{
		t5 = bsl_r(t7, x1, t5);
	}
	x4 = t5;
	x5 = x3;
	x6 = x3;
	let mut t9 = live;
	loop {
		let t10 = clt_r(x6, x4);
		t9 = t9 & t10;
		if !any(&t9) { break; }
		let t11 = cne_r(x6, t0);
		let t12 = t9 & t11;
		let mut t13: R<2> = t11;
		if any(&t12) {
			let t14 = ief548923cab9670d(l, lid0, t12, x0b, x0i, x6, t0);
			t13 = bsl_r(t12, t14, t13);
		}
		let mut t15 = Z2;
		let t16 = t9 & t13;
		let t17 = t9 & !t13;
		{
			let t18 = splat(1u32);
			t15 = bsl_r(t16, t18, t15);
		}
		{
			let t19 = Z2;
			t15 = bsl_r(t17, t19, t15);
		}
		let t20 = x5 + t15;
		x5 = bsl_r(t9, t20, x5);
		let t21 = t9 & live;
		let t22 = splat(1u32);
		let t23 = x6 + t22;
		let t24 = x6;
		x6 = t23;
	}
	res = x5;
	return res;
}

/// `sk_byte`.
pub(super) unsafe fn i1553032534d0b7f9(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 24);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t3, 24);
	let t5 = cge_r(t2, t4);
	let t6 = live & t5;
	if any(&t6) {
		let t7 = splat(if 0i32 != 0 { 1 } else { 0 });
		let t8 = words2(t0);
		stj_u8(t6, t7, |j| (x0b.wrapping_add(16u64 as usize) as *mut u8).add(t8[j] as usize * 24));
		let t9 = splat(0u8 as u32);
		res = bsl_r(t6, t9, res);
		live = live & !t6;
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b as *const u8, t10, 24);
		let t12 = ix_on(live, t0);
		let t13 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t12, 24);
		let t14 = t13;
		let t15 = splat(1u32);
		let t16 = t13 + t15;
		let t17 = words2(t0);
		stj_u32(live, t16, |j| (x0b.wrapping_add(8u64 as usize) as *mut u8).add(t17[j] as usize * 24));
		let t18: R<2> = lo(t14);
		let t19 = t11 + cat_w(t18, Z2);
		let t20 = lda_u8(t19, live);
		res = bsl_r(live, t20, res);
		live = live & !live;
	}
	res
}

/// `rel_start`.
#[inline]
pub(super) unsafe fn i155e2e3d3c310fd2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	return res;
}

/// `enc_dict_limit`.
pub(super) unsafe fn i15a3dc5b36c3c512(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u64 {
    let a0: bool = (x0.wrapping_add(88usize) as *const bool).read_unaligned();
    let a1: u32 = (x0.wrapping_add(160usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(84usize) as *const u32).read_unaligned();
    let a3: u64 = (x0.wrapping_add(240usize) as *const u64).read_unaligned();
	let mut x1: u64 = 0;
	let mut x2: u32 = 0;
	let mut x3: u64 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	if a0 {
		res = 0u64;
		return res;
	}
	x1 = 0u64;
	x2 = 1u32;
	't0: loop {
		let t1: u32;
		if ((a1) < (32u32)) {
			t1 = a1;
		} else {
			t1 = 32u32;
		}
		if !(x2 < t1) { break; }
		't2: {
			x3 = ic5274842bcb4f6c2(l, lid0, live, a2 as u64, x2);
			if ((x3) >= (a3)) {
				break 't2;
			}
			x4 = a3.wrapping_sub(x3).wrapping_sub(1u64).wrapping_mul(64u64).checked_div(a1 as u64).unwrap_or(0);
			x5 = 1u64.wrapping_shl((x2 as u64) as u32);
			let t3: u64;
			if ((x5) < (x4)) {
				t3 = x5;
			} else {
				t3 = x4;
			}
			x4 = t3;
			let t4: u64;
			if ((x4) > (x1)) {
				t4 = x4;
			} else {
				t4 = x1;
			}
			x1 = t4;
		}
		let t5 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x1;
	return res;
}

/// `i128_sub`.
pub(super) unsafe fn i15aca34bda10e412(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> [u8; 16] {
    let a0: u64 = (x0 as *const u64).read_unaligned();
    let a1: u64 = (x1 as *const u64).read_unaligned();
    let a2: i64 = (x0.wrapping_add(8usize) as *const i64).read_unaligned();
    let a3: i64 = (x1.wrapping_add(8usize) as *const i64).read_unaligned();
	let mut x2_0: u64 = 0;
	let mut x2_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x2_0 = a0.wrapping_sub(a1);
	let t0: u32;
	if ((a0) < (a1)) {
		t0 = 1u32;
	} else {
		t0 = 0u32;
	}
	x2_8 = (a2 as u64).wrapping_sub(a3 as u64).wrapping_sub(t0 as u64) as i64;
	let mut t1 = [0u8; 16];
	(t1.as_mut_ptr().add(0) as *mut u64).write_unaligned(x2_0);
	(t1.as_mut_ptr().add(8) as *mut i64).write_unaligned(x2_8);
	res = (t1.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `src_cmp`.
pub(super) unsafe fn i15eea40582f20336(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let [mut x6, mut x7] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = 0u32;
	x4 = i2d0516deba327b22(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat(x3);
		let t2 = clt_r(t1, x4);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t0, t3);
		let t5 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t4, 48);
		let t6 = t5 + splat64(48u32.wrapping_add(x3) as u64);
		x5 = lda_u8(t6, t0);
		x6 = ie4a0f46a45b6f16d(l, lid0, t0, x0b, x0i, x1, x5);
		x7 = ie4a0f46a45b6f16d(l, lid0, t0, x0b, x0i, x2, x5);
		let t7 = ne64(x6, x7);
		let t8 = t0 & t7;
		{
			let t9 = lt64s(x6, x7);
			let mut t10 = Z2;
			let t11 = t8 & t9;
			let t12 = t8 & !t9;
			{
				let t13 = splat((-1i32) as u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				let t14 = splat(1i32 as u32);
				t10 = bsl_r(t12, t14, t10);
			}
			res = bsl_r(t8, t10, res);
			live = live & !t8;
		}
		let t15 = t0 & live;
		let t16 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t17 = splat(0i32 as u32);
		res = bsl_r(live, t17, res);
		live = live & !live;
	}
	res
}

/// `ch_reaches`.
pub(super) unsafe fn i165aac099f28d54b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) -> bool {
	let mut x5: u32 = 0;
	let mut x6: bool = false;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: bool = false;
	let mut x11: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x5 = 0u32;
	loop {
		if !(x5 < x1) { break; }
		let t0 = id3090f9738a4a3e7(l, lid0, live, x0, x5);
		(x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x5)).wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t0 & (!4u32));
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	x6 = 1i32 != 0;
	't2: loop {
		if !x6 { break; }
		x6 = 0i32 != 0;
		x7 = 0u32;
		't3: loop {
			if !(x7 < x1) { break; }
			't4: {
				let t5 = i3a357f98df726ba0(l, lid0, live, x0, x7);
				let mut t6: bool = !t5;
				if !t6 {
					let t7 = id3090f9738a4a3e7(l, lid0, live, x0, x7);
					t6 = (t7 & 4u32) != 0u32;
				}
				if t6 {
					break 't4;
				}
				x8 = i11e4c49613bc6079(l, lid0, live, x0, x2, x7);
				x9 = 0u32;
				't8: loop {
					if !(x9 < x1) { break; }
					't9: {
						let t10 = i3a357f98df726ba0(l, lid0, live, x0, x9);
						let mut t11: bool = !t10;
						if !t11 {
							let t12 = i11e4c49613bc6079(l, lid0, live, x0, x2, x9);
							let mut t13: bool = t12 != x3;
							if t13 {
								let t14 = id3090f9738a4a3e7(l, lid0, live, x0, x9);
								t13 = (t14 & 4u32) == 0u32;
							}
							t11 = t13;
						}
						let mut t15: bool = t11;
						if !t15 {
							let t16 = i2edbf01039f4435c(l, lid0, live, x0, x2, x9, x8);
							t15 = !t16;
						}
						if t15 {
							break 't9;
						}
						let t17 = id3090f9738a4a3e7(l, lid0, live, x0, x7);
						(x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x7)).wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t17 | 4u32);
						x6 = 1i32 != 0;
						break 't8;
					}
					let t18 = x9;
					x9 = x9.wrapping_add(1u32);
				}
			}
			let t19 = x7;
			x7 = x7.wrapping_add(1u32);
		}
	}
	x10 = 0i32 != 0;
	x11 = 0u32;
	loop {
		if !(x11 < x1) { break; }
		let t20 = id3090f9738a4a3e7(l, lid0, live, x0, x11);
		let mut t21: bool = (t20 & 4u32) != 0u32;
		if t21 {
			let t22 = i11e4c49613bc6079(l, lid0, live, x0, x2, x11);
			t21 = t22 == x4;
		}
		if t21 {
			x10 = 1i32 != 0;
		}
		let t23 = id3090f9738a4a3e7(l, lid0, live, x0, x11);
		(x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x11)).wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t23 & (!4u32));
		let t24 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	res = x10;
	return res;
}

/// `wv_mode`.
pub(super) unsafe fn i16609a38401722cc(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<4>, x3: *const u8, x4: u32, x5: R<2>) -> R<4> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10] = [Z2; 5];
	let [mut x11, mut x12] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	let t0 = splat64(x0 as usize as u64);
	x6 = i64766a7a4af7cd88(l, lid0, live, t0, x5);
	x7 = i8f20f1e01d651a90(l, lid0, live, x1);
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
				let t13 = id8ca0cc452a728e2(l, lid0, splat(u32::MAX), x0, ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, ((t9[8 + j] as u64) << 32 | t9[j] as u64) as i64, x3, x4.wrapping_add(j as u32), t10[j]);
				t11[j] = vgetq_lane_u32::<0>(t13[0]);
				t11[8 + j] = vgetq_lane_u32::<0>(t13[2]);
			}
			t6 = regs4(t11);
		} else {
			let t14 = iota(x4);
			t6 = i93e420f144ec6cbe(l, lid0, t4, x0, x1, x2, x3, t14, x8);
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
						let t63 = id8ca0cc452a728e2(l, lid0, splat(u32::MAX), x0, ((t58[8 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, ((t59[8 + j] as u64) << 32 | t59[j] as u64) as i64, x3, x4.wrapping_add(j as u32), t60[j]);
						t61[j] = vgetq_lane_u32::<0>(t63[0]);
						t61[8 + j] = vgetq_lane_u32::<0>(t63[2]);
					}
					t56 = regs4(t61);
				} else {
					let t64 = iota(x4);
					t56 = i93e420f144ec6cbe(l, lid0, t55, x0, x1, x2, x3, t64, x9);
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
							let t94 = id8ca0cc452a728e2(l, lid0, splat(u32::MAX), x0, ((t89[8 + j] as u64) << 32 | t89[j] as u64) as usize as *const u8, ((t90[8 + j] as u64) << 32 | t90[j] as u64) as i64, x3, x4.wrapping_add(j as u32), t91[j]);
							t92[j] = vgetq_lane_u32::<0>(t94[0]);
							t92[8 + j] = vgetq_lane_u32::<0>(t94[2]);
						}
						t87 = regs4(t92);
					} else {
						let t95 = iota(x4);
						t87 = i93e420f144ec6cbe(l, lid0, t86, x0, x1, x2, x3, t95, x10);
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

/// `consolidate_ranks_inner`.
pub(super) unsafe fn i168296a607aeaeb3(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i7761051ecbad1227(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i31dbde9244ca8182(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ix_on(live, t13);
		let t21 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t20, 64);
		let t22 = t21 + splat64(20u64);
		let t23 = lda_u32(t22, live);
		let t24 = clt_r(t0, t23);
		let t25 = live & t24;
		if any(&t25) {
			id21142a358a56325(l, lid0, t25, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, x13, x10);
		}
		let t26 = i64061235876550ca(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t27 = clt_r(t0, t26);
		let t28 = live & t27;
		if any(&t28) {
			let t29 = ix_on(t28, t13);
			let t30 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t29, 64);
			let t31 = ix_on(t28, t13);
			let t32 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t31, 64);
			let t33 = i4b04de308366e025(l, lid0, t28, t16.as_ptr() as *const u8, 0u32);
			let t34: R<2>;
			let t35 = bits(&t28);
			if t35.count_ones() <= 2 {
				let mut t36 = [0u32; 8];
				let mut t37 = t35;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t39 = i09079509f58307b1(l, lid0, splat(u32::MAX), t38);
					t36[j] = t39;
				}
				t34 = regs2(t36);
			} else {
				t34 = i64061235876550ca(l, lid0, t28, t16.as_ptr() as *const u8, 0u32);
			}
			let t40: R<2>;
			let t41 = bits(&t28);
			if t41.count_ones() <= 2 {
				let t42 = words2(t34);
				let mut t43 = [0u32; 8];
				let mut t44 = t41;
				while t44 != 0 {
					let j = t44.trailing_zeros() as usize;
					t44 &= t44 - 1;
					let t45: *const u8 = ((t33.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					let t46 = i60602e4611bc1d82(l, lid0, t45, t42[j], x10.wrapping_add(j as u32));
					t43[j] = t46;
				}
				t40 = regs2(t43);
			} else {
				t40 = i8e4fe1c72b7f27c6(l, lid0, t28, t33.as_ptr() as *const u8, 0u32, t34, x10);
			}
			let t47 = splat(4u32);
			let t48 = t47 * t40;
			let t49 = t32 + t48;
			let t50: R<2> = lo(t49);
			let t51 = t30 + cat_w(t50, Z2);
			sta_u32(t51, t28, t0);
		}
		let t52 = if71359aadf1d9fd1(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t53 = ix_on(live, t13);
		let t54 = ld_u32((t52.as_ptr() as *const u8) as *const u8, t53, 216);
		let t55 = if71359aadf1d9fd1(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t56 = ix_on(live, t13);
		let t57 = ld_u32((t55.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t56, 216);
		let t58 = t54 + t57;
		let t59 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t60 = t58 * t59;
		let t61 = clt_r(t0, t60);
		let t62 = live & t61;
		if any(&t62) {
			let t63 = ix_on(t62, t13);
			let t64 = ld_u64((t19.as_ptr() as *const u8) as *const u8, t63, 104);
			let t65 = ix_on(t62, t13);
			let t66 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t65, 104);
			let t67 = i4367f4c19bc20b8b(l, lid0, t62, t11.as_ptr() as *const u8, 0u32, x13);
			let t68 = if794bd387916a327(l, lid0, t62, t19.as_ptr() as *const u8, 0u32, t67.as_ptr() as *const u8, 0u32, x13);
			let t69 = if71359aadf1d9fd1(l, lid0, t62, t11.as_ptr() as *const u8, 0u32);
			let t70 = ix_on(t62, t13);
			let t71 = ld_u32((t69.as_ptr() as *const u8) as *const u8, t70, 216);
			let t72 = if71359aadf1d9fd1(l, lid0, t62, t11.as_ptr() as *const u8, 0u32);
			let t73 = ix_on(t62, t13);
			let t74 = ld_u32((t72.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t73, 216);
			let t75 = t71 + t74;
			let t76: R<2>;
			let t77 = bits(&t62);
			if t77.count_ones() <= 2 {
				let mut t78 = [0u32; 8];
				let mut t79 = t77;
				while t79 != 0 {
					let j = t79.trailing_zeros() as usize;
					t79 &= t79 - 1;
					let t80: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t81 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t80);
					t78[j] = t81;
				}
				t76 = regs2(t78);
			} else {
				t76 = i85c279888c4e1613(l, lid0, t62, t16.as_ptr() as *const u8, 0u32);
			}
			let t82 = t75 * t76;
			let t83 = i14b5bebec700f947(l, lid0, t62, t68.as_ptr() as *const u8, 0u32, t82, x10);
			let t84 = splat(4u32);
			let t85 = t84 * t83;
			let t86 = t66 + t85;
			let t87: R<2> = lo(t86);
			let t88 = t64 + cat_w(t87, Z2);
			sta_u32(t88, t62, t0);
		}
	}
}

/// `square_map_items_inner`.
pub(super) unsafe fn i168de03560d97eb3(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i9914edf5b12eebbf(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i9914edf5b12eebbf(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `src_get`.
pub(super) unsafe fn i16b62ff72a2e68b5(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 312);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = live & t3;
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 312);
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
		let t16 = i60b7cd42badab747(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z4;
		let t18 = live & x4;
		let t19 = live & !x4;
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 312);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t22, 312);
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

/// `delta_wide`.
#[inline]
pub(super) unsafe fn i17446045e25d06db(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8) -> *const u8 {
    let a0: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: *const u8 = core::ptr::null();
	res = arg5.wrapping_add((a0.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize).wrapping_add((a1.wrapping_mul(36u32) as u64).wrapping_mul(4u64) as usize);
	return res;
}

/// `live_row`.
pub(super) unsafe fn i1744a54ee659c3b4(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z2; 2];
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
		let t3 = iota(x0i);
		let t4 = ix_on(t0, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 48);
		let t6 = ief9a5e5d927dcf60(l, lid0, t0, t5, x3);
		x5 = i0844feb087392b53(l, lid0, t0, x0b, x0i, t6.as_ptr() as *const u8, 0u32, x2);
		let t7 = cne_r(x5, t1);
		let t8 = t0 & t7;
		let mut t9: R<2> = t7;
		if any(&t8) {
			let t10 = ix_on(t8, t3);
			let t11 = ld_u64(x0b as *const u8, t10, 48);
			let t12 = ifb4fe82a4a368ba3(l, lid0, t8, t11, x1, x5);
			t9 = bsl_r(t8, t12, t9);
		}
		let t13 = t0 & t9;
		{
			res = bsl_r(t13, x5, res);
			live = live & !t13;
		}
		let t14 = t0 & live;
		if any(&t14) {
			let t15 = iota(0u32);
			let t16 = ix_on(t14, t15);
			x3 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t16, 80);
		}
		let t17 = t0 & live;
		t0 = t0 & live;
	}
	if any(&live) {
		let t18 = splat(4294967295u32);
		res = bsl_r(live, t18, res);
		live = live & !live;
	}
	res
}

/// `fx_removing`.
pub(super) unsafe fn i174c3a1e110f54bb(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> bool {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = a0 == 2u32;
	if t0 {
		t0 = a1 == 1u32;
	}
	let mut t1: bool = t0;
	if t1 {
		t1 = a2 != 0u32;
	}
	res = t1;
	return res;
}

/// `rr_extra`.
#[inline]
pub(super) unsafe fn i176c03e5c862d92c(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ie6b064f2456bffec(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(2147483648u32);
	let t2 = t0 & t1;
	let t3 = Z2;
	res = cne_r(t2, t3);
	return res;
}

/// `phase_open`.
pub(super) unsafe fn i17ae5b67f67d7b6e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: u32, arg5: *const u8) {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x3.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut x10: [R<2>; 16] = [Z2; 16];
	let mut x12 = [0u8; 24];
	let mut x13 = [0u8; 8];
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let mut x18: bool = false;
	let mut x19: u32 = 0;
	let mut x17_48: u32 = 0;
	let [mut x14, mut x15, mut x16, mut x20] = [Z2; 4];
	let mut live = k;
	if !any(&live) { return; }
	x6 = i20fd5c7dce12d036(l, lid0, live, x0);
	x7 = i09079509f58307b1(l, lid0, live, x1);
	x8 = i5530df9743aa1ba0(l, lid0, live, x1);
	x9 = x7.wrapping_sub(x8);
	x11 = 0u32;
	loop {
		if !(x11 < x6) { break; }
		let t0: u32;
		if (((((a0.wrapping_add((((32u32).wrapping_add(x11)) as u64) as usize) as *const u8).read_unaligned()) as u32)) == (1u32)) {
			t0 = 8u32;
		} else {
			t0 = 65540u32;
		}
		let t1 = (x11 as u64).wrapping_mul(4u64) as usize / 4;
		let t2 = splat(t0);
		x10[t1] = bsl_r(live, t2, x10[t1]);
		let t3 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	if any(&live) { core::ptr::write_bytes((x12.as_mut_ptr() as *const u8) as *mut u8, 0, 24); }
	((x12.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(65540u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(8u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(4u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(4u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u32).write_unaligned(4u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u32).write_unaligned(4u32);
	if any(&live) { core::ptr::write_bytes((x13.as_mut_ptr() as *const u8) as *mut u8, 0, 8); }
	((x13.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(65540u32);
	((x13.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(4u32);
	let t4 = (a0.wrapping_add(48usize) as *const u8).read_unaligned() as u32;
	x14 = ia5437d59422c5b55(l, lid0, live, x2, arg5, 1u32, &mut x10, x6, t4, x8);
	x15 = i5ee4cb4d69e8beb0(l, lid0, live, x2, arg5, 1u32, x12.as_mut_ptr() as *const u8, 6u32, 0u32, x7);
	x16 = i5ee4cb4d69e8beb0(l, lid0, live, x2, arg5, 1u32, x13.as_mut_ptr() as *const u8, 2u32, 0u32, x9);
	let t5 = splat(4294967295u32);
	let t6 = ceq_r(x14, t5);
	let t7 = ceq_r(x15, t5);
	let t8 = t6 | t7;
	let t9 = ceq_r(x16, t5);
	let t10 = t8 | t9;
	let t11 = live & t10;
	{
		live = live & !t11;
	}
	if any(&live) {
		if ((a1) != (4294967295u32)) {
			let t12 = i73e42819266dde6d(l, lid0, live, a2, a1);
			x17_48 = (t12.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
			let t13 = if760e5411abc21d8(l, lid0, live, a2, a1);
			ieb6d1902bf2cca7e(l, lid0, live, x2, x14, a1, (t13.wrapping_add(336usize) as *const u64).read_unaligned() as u32, x17_48);
		}
		let t14 = i506ec0c0a150216d(l, lid0, live, x0);
		let t15 = i8a5a805716a06496(l, lid0, live, x2, arg5, 1u32, x14, (t14.as_ptr() as *const u32).read_unaligned(), 1i32 != 0);
		let t16 = !t15;
		let t17 = live & !t16;
		let mut t18: R<2> = t16;
		if any(&t17) {
			let t19 = i8a5a805716a06496(l, lid0, t17, x2, arg5, 1u32, x15, 0u32, 0i32 != 0);
			let t20 = !t19;
			t18 = bsl_r(t17, t20, t18);
		}
		let t21 = live & !t18;
		let mut t22: R<2> = t18;
		if any(&t21) {
			let t23 = i8a5a805716a06496(l, lid0, t21, x2, arg5, 1u32, x16, 0u32, 0i32 != 0);
			let t24 = !t23;
			t22 = bsl_r(t21, t24, t22);
		}
		let t25 = live & t22;
		{
			live = live & !t25;
		}
		if any(&live) {
			x18 = (a0.wrapping_add(12usize) as *const u32).read_unaligned() != 0u32;
			let mut t26 = splat(if !x18 { u32::MAX } else { 0 });
			if (!(x18)) {
				let t27 = splat(x8);
				let t28 = ia6eaced31a0ae74d(l, lid0, live, x2, arg5, 1u32, x14, t27);
				t26 = !t28;
			}
			let t29 = live & !t26;
			let mut t30: R<2> = t26;
			if any(&t29) {
				let t31 = splat(x9);
				let t32 = ia6eaced31a0ae74d(l, lid0, t29, x2, arg5, 1u32, x16, t31);
				let t33 = !t32;
				t30 = bsl_r(t29, t33, t30);
			}
			let t34 = live & t30;
			{
				live = live & !t34;
			}
			if any(&live) {
				(x2.wrapping_add(320usize) as *mut u64).write_unaligned(240u64);
				(x2.wrapping_add(328usize) as *mut u32).write_unaligned(811155788u32);
				(x2.wrapping_add(332usize) as *mut u32).write_unaligned(1u32);
				let t35 = words2(x14);
				let t36 = bits(&live);
				if t36 != 0 { let j = 31 - t36.leading_zeros() as usize; (x2.wrapping_add(336usize) as *mut u64).write_unaligned((t35[j] as usize).wrapping_mul(1) as u64); }
				let t37 = words2(x15);
				let t38 = bits(&live);
				if t38 != 0 { let j = 31 - t38.leading_zeros() as usize; (x2.wrapping_add(344usize) as *mut u64).write_unaligned((t37[j] as usize).wrapping_mul(1) as u64); }
				let t39 = words2(x16);
				let t40 = bits(&live);
				if t40 != 0 { let j = 31 - t40.leading_zeros() as usize; (x2.wrapping_add(352usize) as *mut u64).write_unaligned((t39[j] as usize).wrapping_mul(1) as u64); }
				x19 = 360u32;
				loop {
					if !(x19 < 432u32) { break; }
					(x2.wrapping_add((x19 as u64) as usize) as *mut u32).write_unaligned(0u32);
					x19 = x19.wrapping_add(4u32);
				}
				if x18 {
					x20 = ib360c80d6a32a7e3(l, lid0, live, x0, x2, x8, arg5);
					let t41 = ceq_r(x20, t5);
					let t42 = live & t41;
					{
						live = live & !t42;
					}
					if any(&live) {
						let t43 = words2(x20);
						let t44 = bits(&live);
						if t44 != 0 { let j = 31 - t44.leading_zeros() as usize; (x2.wrapping_add(392usize) as *mut u64).write_unaligned((t43[j] as usize).wrapping_mul(1) as u64); }
					}
				}
				if any(&live) {
					let t45 = i8e0c80718530827d(l, lid0, live, arg5, x4, a3 as u64);
				}
			}
		}
	}
}

/// `refs_header_items_n`.
#[inline]
pub(super) unsafe fn i17c745d6183412e9(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

