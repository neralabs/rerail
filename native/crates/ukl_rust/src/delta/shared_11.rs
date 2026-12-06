//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_lower`.
pub(super) unsafe fn i3ce5ca92d3ed72e5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<2>, x5: *const u8, x6: R<2>, x7: bool) -> R<2> {
	let mut x8 = [[0u8; 56]; 8];
	let mut x21: u32 = 0;
	let mut x29: u32 = 0;
	let mut x35: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x42: u32 = 0;
	let mut x56: u32 = 0;
	let mut x64: u32 = 0;
	let mut x77: u32 = 0;
	let mut x85: u32 = 0;
	let [mut x11, mut x12, mut x14, mut x15, mut x19, mut x20, mut x22, mut x23, mut x24, mut x25, mut x26, mut x28, mut x31, mut x32, mut x33, mut x34, mut x36, mut x37, mut x41, mut x43, mut x44, mut x49, mut x50, mut x51, mut x52, mut x53, mut x54, mut x55, mut x58, mut x59, mut x60, mut x61, mut x62, mut x63, mut x65, mut x66, mut x67, mut x68, mut x69, mut x71, mut x72, mut x73, mut x74, mut x75, mut x76, mut x79, mut x80, mut x81, mut x82, mut x83, mut x84, mut x87, mut x88, mut x89, mut x90] = [Z2; 55];
	let [mut x9, mut x10, mut x13, mut x16, mut x17, mut x18, mut x27, mut x30, mut x45, mut x46, mut x47, mut x48, mut x57, mut x70, mut x78, mut x86] = [Z4; 16];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(56))));
	let t2: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(56))));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	let t6 = id9aed9c14c9db3ca(l, lid0, live, x0, x1, x2, x3, t5);
	let t7 = !t6;
	let t8 = live & t7;
	{
		let t9 = Z2;
		res = bsl_r(t8, t9, res);
		live = live & !t8;
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		x9 = ld_u64((x8.as_mut_ptr() as *const u8) as *const u8, t10, 56);
		let t11 = ix_on(live, t0);
		x10 = ld_u64((x8.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t11, 56);
		let t12 = ix_on(live, t0);
		x11 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t12, 56);
		x12 = ib360deddde8ce5f7(l, lid0, live, x0, x1, x9, x10);
		let t13: R<4>;
		let t14 = bits(&live);
		if t14.count_ones() <= 2 {
			let mut t15 = [0u32; 16];
			let mut t16 = t14;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17: *const u8 = ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
				let t18 = ide2c36c4db0d1a54(l, lid0, x1, t17);
				let t19: u64 = t18 as u64;
				t15[j] = t19 as u32;
				t15[8 + j] = (t19 >> 32) as u32;
			}
			t13 = regs4(t15);
		} else {
			t13 = i51c9a20baecd7001(l, lid0, live, x1, x8.as_mut_ptr() as *const u8, 0u32);
		}
		x13 = t13;
		x14 = ie756332fb99b4538(l, lid0, live, x0, x1, x8.as_mut_ptr() as *const u8, 0u32);
		let t20: R<2>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let mut t22 = [0u32; 8];
			let mut t23 = t21;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24: *const u8 = ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
				let t25 = i1faeeb107d76fb8c(l, lid0, x1, t24);
				t22[j] = t25;
			}
			t20 = regs2(t22);
		} else {
			t20 = i120fd7bd47484a35(l, lid0, live, x1, x8.as_mut_ptr() as *const u8, 0u32);
		}
		x15 = t20;
		let t26: R<4>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let mut t28 = [0u32; 16];
			let mut t29 = t27;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 26u32);
				let t31: u64 = t30 as u64;
				t28[j] = t31 as u32;
				t28[8 + j] = (t31 >> 32) as u32;
			}
			t26 = regs4(t28);
		} else {
			let t32 = i2d811dd0d40d6ed8(l, lid0, live, x1, 26u32);
			t26 = splat64(t32 as u64);
		}
		x16 = t26;
		let t33: R<4>;
		let t34 = bits(&live);
		if t34.count_ones() <= 2 {
			let mut t35 = [0u32; 16];
			let mut t36 = t34;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				let t37 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 25u32);
				let t38: u64 = t37 as u64;
				t35[j] = t38 as u32;
				t35[8 + j] = (t38 >> 32) as u32;
			}
			t33 = regs4(t35);
		} else {
			let t39 = i2d811dd0d40d6ed8(l, lid0, live, x1, 25u32);
			t33 = splat64(t39 as u64);
		}
		x17 = t33;
		let t40: R<4>;
		let t41 = bits(&live);
		if t41.count_ones() <= 2 {
			let mut t42 = [0u32; 16];
			let mut t43 = t41;
			while t43 != 0 {
				let j = t43.trailing_zeros() as usize;
				t43 &= t43 - 1;
				let t44 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 27u32);
				let t45: u64 = t44 as u64;
				t42[j] = t45 as u32;
				t42[8 + j] = (t45 >> 32) as u32;
			}
			t40 = regs4(t42);
		} else {
			let t46 = i2d811dd0d40d6ed8(l, lid0, live, x1, 27u32);
			t40 = splat64(t46 as u64);
		}
		x18 = t40;
		let t47 = splat(4294967295u32);
		x19 = t47;
		let t48 = Z2;
		x20 = t48;
		x21 = 0u32;
		let mut t49 = live;
		loop {
			let t50 = splat(x21);
			let t51 = clt_r(t50, x11);
			t49 = t49 & t51;
			if !any(&t49) { break; }
			let t52 = splat64(x1 as usize as u64);
			let t53 = splat(x21);
			let t54 = ibf5c35ea65c5f29a(l, lid0, t49, x0, t52, x8.as_mut_ptr() as *const u8, 0u32, t53);
			let t55 = splat64(x1 as usize as u64);
			let t56 = if5b8ea083169c527(l, lid0, t49, x0, t55, x8.as_mut_ptr() as *const u8, 0u32, t54);
			let t57: R<2>;
			let t58 = bits(&t49);
			if t58.count_ones() <= 2 {
				let t59 = words4(t56);
				let mut t60 = [0u32; 8];
				let mut t61 = t58;
				while t61 != 0 {
					let j = t61.trailing_zeros() as usize;
					t61 &= t61 - 1;
					let t62 = icbed154f2bface7a(l, lid0, splat(u32::MAX), x1, ((t59[8 + j] as u64) << 32 | t59[j] as u64) as i64);
					t60[j] = if t62 { u32::MAX } else { 0 };
				}
				t57 = regs2(t60);
			} else {
				let t63 = splat64(x1 as usize as u64);
				t57 = i8b09ae887d7f6382(l, lid0, t49, t63, t56);
			}
			let t64 = !t57;
			let t65 = t49 & t64;
			if any(&t65) {
				let t66 = x20;
				x20 = x20 - t65;
				let t67 = ix_on(t65, t0);
				let t68 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t67, 56);
				let t69 = cgt_r(t68, t48);
				let t70 = ix_on(t65, t0);
				let t71 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t70, 56);
				let t72 = ceq_r(x20, t71);
				let t73 = t69 & t72;
				let t74 = t65 & t73;
				{
					let t75 = splat(x21);
					x19 = bsl_r(t74, t75, x19);
				}
			}
			let t76 = t49 & live;
			let t77 = x21;
			x21 = x21.wrapping_add(1u32);
		}
		let t78 = ix_on(live, t0);
		let t79 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t78, 56);
		let t80 = ceq_r(t79, t48);
		let t81 = !x12;
		let t82 = t80 & t81;
		let t83 = ix_on(live, t0);
		let t84 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t83, 56);
		let t85 = splat(1u32);
		let t86 = x20 + t85;
		let t87 = ceq_r(t84, t86);
		x22 = t82 & t87;
		let t88: R<2> = lo(x9);
		let t89 = x4 + t48;
		let t90 = words2(t89);
		stj_u32(live, t88, |j| (x1 as *mut u8).add(t90[j] as usize * 1));
		let t91: R<2> = lo(x10);
		let t92 = splat(4u32);
		let t93 = x4 + t92;
		let t94 = words2(t93);
		stj_u32(live, t91, |j| (x1 as *mut u8).add(t94[j] as usize * 1));
		let t95: R<2> = lo(x13);
		let t96 = splat(8u32);
		let t97 = x4 + t96;
		let t98 = words2(t97);
		stj_u32(live, t95, |j| (x1 as *mut u8).add(t98[j] as usize * 1));
		let t99 = i64f240ad09e85dbc(l, lid0, live, x0, x9);
		let t100 = splat(12u32);
		let t101 = x4 + t100;
		let t102 = words2(t101);
		stj_u32(live, t99, |j| (x1 as *mut u8).add(t102[j] as usize * 1));
		let t103 = splat(16u32);
		let t104 = x4 + t103;
		let t105 = words2(t104);
		stj_u32(live, x19, |j| (x1 as *mut u8).add(t105[j] as usize * 1));
		let mut t106 = Z2;
		let t107 = live & x12;
		let t108 = live & !x12;
		{
			t106 = bsl_r(t107, t48, t106);
		}
		{
			let mut t109 = Z2;
			let t110 = t108 & x22;
			let t111 = t108 & !x22;
			{
				let t112 = splat(2u32);
				t109 = bsl_r(t110, t112, t109);
			}
			{
				t109 = bsl_r(t111, t85, t109);
			}
			t106 = bsl_r(t108, t109, t106);
		}
		x23 = t106;
		let t113 = ix_on(live, t0);
		let t114 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t113, 56);
		let t115 = ceq_r(t114, t85);
		let t116 = live & t115;
		{
			let mut t117 = Z2;
			let t118 = t116 & x12;
			let t119 = t116 & !x12;
			{
				let t120 = splat(5u32);
				t117 = bsl_r(t118, t120, t117);
			}
			{
				let t121 = splat(3u32);
				t117 = bsl_r(t119, t121, t117);
			}
			x23 = bsl_r(t116, t117, x23);
		}
		let t122 = ix_on(live, t0);
		let t123 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t122, 56);
		let t124 = splat(2u32);
		let t125 = ceq_r(t123, t124);
		let t126 = live & t125;
		{
			let mut t127 = Z2;
			let t128 = t126 & x12;
			let t129 = t126 & !x12;
			{
				let t130 = splat(6u32);
				t127 = bsl_r(t128, t130, t127);
			}
			{
				t127 = bsl_r(t129, t92, t127);
			}
			x23 = bsl_r(t126, t127, x23);
		}
		let t131 = splat(20u32);
		let t132 = x4 + t131;
		let t133 = words2(t132);
		stj_u32(live, x23, |j| (x1 as *mut u8).add(t133[j] as usize * 1));
		let mut t134 = Z2;
		let t135 = live & x22;
		let t136 = live & !x22;
		{
			t134 = bsl_r(t135, t85, t134);
		}
		{
			t134 = bsl_r(t136, t48, t134);
		}
		let t137 = x11 + t134;
		let t138 = splat(24u32);
		let t139 = x4 + t138;
		let t140 = words2(t139);
		stj_u32(live, t137, |j| (x1 as *mut u8).add(t140[j] as usize * 1));
		let t141 = splat(28u32);
		let t142 = x4 + t141;
		let t143 = words2(t142);
		stj_u32(live, t48, |j| (x1 as *mut u8).add(t143[j] as usize * 1));
		let t144 = splat(32u32);
		let t145 = x4 + t144;
		let t146 = words2(t145);
		stj_u32(live, x14, |j| (x1 as *mut u8).add(t146[j] as usize * 1));
		let t147 = splat(36u32);
		let t148 = x4 + t147;
		let t149 = words2(t148);
		stj_u32(live, x2, |j| (x1 as *mut u8).add(t149[j] as usize * 1));
		let t150 = splat(40u32);
		let t151 = x4 + t150;
		let t152 = words2(t151);
		stj_u32(live, x3, |j| (x1 as *mut u8).add(t152[j] as usize * 1));
		let t153 = splat(44u32);
		let t154 = x4 + t153;
		let t155 = words2(t154);
		stj_u32(live, t48, |j| (x1 as *mut u8).add(t155[j] as usize * 1));
		x24 = t100;
		x25 = t48;
		x26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x27 = splat64(0u64);
		let t156 = live & x22;
		if any(&t156) {
			let t157 = t92 * x24;
			let t158 = x4 + t157;
			let t159 = splat(7u32);
			let t160 = words2(t158);
			stj_u32(t156, t159, |j| (x1 as *mut u8).add(t160[j] as usize * 1));
			let t161: R<2> = lo(x13);
			let t162 = x24 + t85;
			let t163 = t92 * t162;
			let t164 = x4 + t163;
			let t165 = words2(t164);
			stj_u32(t156, t161, |j| (x1 as *mut u8).add(t165[j] as usize * 1));
			let t166 = x24 + t124;
			let t167 = t92 * t166;
			let t168 = x4 + t167;
			let t169 = words2(t168);
			stj_u32(t156, x14, |j| (x1 as *mut u8).add(t169[j] as usize * 1));
			let t170 = splat(3u32);
			let t171 = x24 + t170;
			let t172 = t92 * t171;
			let t173 = x4 + t172;
			let t174 = splat(511u32);
			let t175 = words2(t173);
			stj_u32(t156, t174, |j| (x1 as *mut u8).add(t175[j] as usize * 1));
			let t176 = x24 + t92;
			let t177 = t92 * t176;
			let t178 = x4 + t177;
			let t179 = words2(t178);
			stj_u32(t156, t47, |j| (x1 as *mut u8).add(t179[j] as usize * 1));
			let t180 = splat(5u32);
			let t181 = x24 + t180;
			let t182 = t92 * t181;
			let t183 = x4 + t182;
			let t184 = words2(t183);
			stj_u32(t156, t47, |j| (x1 as *mut u8).add(t184[j] as usize * 1));
			let t185 = splat(6u32);
			let t186 = x24 + t185;
			let t187 = t92 * t186;
			let t188 = x4 + t187;
			let t189 = words2(t188);
			stj_u32(t156, t48, |j| (x1 as *mut u8).add(t189[j] as usize * 1));
			x28 = t48;
			x29 = 0u32;
			let mut t190 = t156;
			loop {
				let t191 = splat(x29);
				let t192 = clt_r(t191, x14);
				t190 = t190 & t192;
				if !any(&t190) { break; }
				let t193 = x8.as_mut_ptr() as *const u8;
				x31 = ifb258d5b1b3d8a49(l, lid0, t190, x0, x1, t193, 0u32, x29, &mut x30);
				x32 = t48;
				let t194 = x24 + t96;
				let t195 = splat(4u32.wrapping_mul(x29));
				x33 = t194 + t195;
				let t196 = t92 * x33;
				let t197 = x4 + t196;
				let t198 = words2(t197);
				stj_u32(t190, t48, |j| (x1 as *mut u8).add(t198[j] as usize * 1));
				let t199 = ceq_r(x31, t85);
				let t200 = t190 & t199;
				if any(&t200) {
					let t201: R<2>;
					let t202 = bits(&t200);
					if t202.count_ones() <= 2 {
						let t203 = words2(x4);
						let t204 = words2(x33);
						let t205 = words4(x30);
						let mut t206 = [0u32; 8];
						let mut t207 = t202;
						while t207 != 0 {
							let j = t207.trailing_zeros() as usize;
							t207 &= t207 - 1;
							let t208 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t203[j], t204[j], ((t205[8 + j] as u64) << 32 | t205[j] as u64) as i64);
							t206[j] = t208;
						}
						t201 = regs2(t206);
					} else {
						t201 = i54bcb1da4862f156(l, lid0, t200, x1, x4, x33, x30);
					}
					x34 = t201;
					let t209 = cne_r(x34, t47);
					let t210 = t200 & t209;
					if any(&t210) {
						x31 = bsl_r(t210, t170, x31);
						let t211 = x34 + t85;
						let t212 = t92 * t211;
						let t213 = x4 + t212;
						let t214 = ix_on(t210, t213);
						let t215 = ld_u32(x1 as *const u8, t214, 1);
						x32 = bsl_r(t210, t215, x32);
					}
					let t216 = t200 & !t209;
					{
						let t217: R<2>;
						let t218 = bits(&t216);
						if t218.count_ones() <= 2 {
							let mut t219 = [0u32; 8];
							let mut t220 = t218;
							while t220 != 0 {
								let j = t220.trailing_zeros() as usize;
								t220 &= t220 - 1;
								let t221 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 0u32, 254u32, x29);
								t219[j] = t221;
							}
							t217 = regs2(t219);
						} else {
							let t222 = i1810c14a5cd977f1(l, lid0, t216, 0u32, 254u32, x29);
							t217 = splat(t222);
						}
						x32 = bsl_r(t216, t217, x32);
					}
				}
				let t223 = t190 & !t199;
				if any(&t223) {
					let t224 = ceq_r(x31, t185);
					let t225 = t223 & t224;
					{
						res = bsl_r(t225, t185, res);
						live = live & !t225;
					}
					let t226 = t223 & !t224;
					if any(&t226) {
						let t227 = ceq_r(x31, t48);
						let t228 = t226 & t227;
						{
							res = bsl_r(t228, t96, res);
							live = live & !t228;
						}
					}
				}
				let t229 = t190 & live;
				if any(&t229) {
					let t230 = ceq_r(x31, t92);
					let t231 = ceq_r(x31, t180);
					let t232 = t230 | t231;
					let t233 = t229 & t232;
					{
						let t234 = splat(1u32.wrapping_shl(x29 as u32));
						let t235 = x28 | t234;
						x28 = bsl_r(t233, t235, x28);
					}
					let t236 = t92 * x33;
					let t237 = x4 + t236;
					let t238 = words2(t237);
					stj_u32(t229, x31, |j| (x1 as *mut u8).add(t238[j] as usize * 1));
					let t239 = x33 + t85;
					let t240 = t92 * t239;
					let t241 = x4 + t240;
					let t242 = words2(t241);
					stj_u32(t229, x32, |j| (x1 as *mut u8).add(t242[j] as usize * 1));
					let t243: R<2> = lo(x30);
					let t244 = x33 + t124;
					let t245 = t92 * t244;
					let t246 = x4 + t245;
					let t247 = words2(t246);
					stj_u32(t229, t243, |j| (x1 as *mut u8).add(t247[j] as usize * 1));
					let t248 = shr64(x30, 32u64 as u32);
					let t249: R<2> = lo(t248);
					let t250 = x33 + t170;
					let t251 = t92 * t250;
					let t252 = x4 + t251;
					let t253 = words2(t252);
					stj_u32(t229, t249, |j| (x1 as *mut u8).add(t253[j] as usize * 1));
				}
				let t254 = t190 & live;
				let t255 = x29;
				x29 = x29.wrapping_add(1u32);
				t190 = t190 & live;
			}
			let t256 = t156 & live;
			if any(&t256) {
				let t257 = x24 + t159;
				let t258 = t92 * t257;
				let t259 = x4 + t258;
				let t260 = words2(t259);
				stj_u32(t256, x28, |j| (x1 as *mut u8).add(t260[j] as usize * 1));
				let t261 = t92 * x14;
				let t262 = t96 + t261;
				let t263 = x24 + t262;
				x24 = bsl_r(t256, t263, x24);
				x25 = bsl_r(t256, t85, x25);
				let t264 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x26 = bsl_r(t256, t264, x26);
			}
		}
		if any(&live) {
			x35 = 0u32;
			let mut t265 = live;
			loop {
				let t266 = splat(x35);
				let t267 = clt_r(t266, x11);
				t265 = t265 & t267;
				if !any(&t265) { break; }
				let mut t268 = Z2;
				x36 = t47;
				let t269 = cne_r(x19, t47);
				let t270: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x35 == 0u32 { u32::MAX } else { 0 }), t269[r])));
				let t271 = t265 & t270;
				{
					x36 = bsl_r(t271, x19, x36);
				}
				let t272 = t265 & !t270;
				if any(&t272) {
					let t273 = cne_r(x19, t47);
					let t274: R<2> = R(core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if x35 > 0u32 { u32::MAX } else { 0 }), t273[r])));
					x37 = t274 | x22;
					x38 = 0u32;
					let mut t275 = t272;
					loop {
						let t276 = splat(x38);
						let t277 = clt_r(t276, x11);
						let t278 = ceq_r(x36, t47);
						let t279 = t277 & t278;
						let t280 = t279 & x37;
						t275 = t275 & t280;
						if !any(&t275) { break; }
						let t281 = shr64(x27, (x38 as u64) as u32);
						let t282 = lo(t281) & t85;
						let t283 = eq64(cat_w(t282, Z2), splat64(0u64));
						let t284 = t275 & t283;
						let mut t285: R<2> = t283;
						if any(&t284) {
							let t286 = i688b802bf6f0d391(l, lid0, t284, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x4, x24, x38, x12, x22, x13);
							t285 = bsl_r(t284, t286, t285);
						}
						let t287 = t275 & t285;
						{
							let t288 = splat(x38);
							x36 = bsl_r(t287, t288, x36);
						}
						let t289 = t275 & live;
						let t290 = x38;
						x38 = x38.wrapping_add(1u32);
					}
					let t291 = ceq_r(x36, t47);
					let t292 = t272 & t291;
					if any(&t292) {
						x39 = 0u32;
						let mut t293 = t292;
						loop {
							let t294 = splat(x39);
							let t295 = clt_r(t294, x11);
							let t296 = ceq_r(x36, t47);
							let t297 = t295 & t296;
							t293 = t293 & t297;
							if !any(&t293) { break; }
							let t298 = shr64(x27, (x39 as u64) as u32);
							let t299 = lo(t298) & t85;
							let t300 = eq64(cat_w(t299, Z2), splat64(0u64));
							let t301 = t293 & t300;
							let mut t302: R<2> = t300;
							if any(&t301) {
								let t303 = splat(x39);
								let t304 = i14ce50b5449b24fb(l, lid0, t301, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, t303, x27, x4, x24);
								let t305 = !t304;
								t302 = bsl_r(t301, t305, t302);
							}
							let t306 = t293 & t302;
							{
								let t307 = splat(x39);
								x36 = bsl_r(t306, t307, x36);
							}
							let t308 = t293 & live;
							let t309 = x39;
							x39 = x39.wrapping_add(1u32);
						}
						x40 = 0u32;
						let mut t310 = t292;
						loop {
							let t311 = bits(&t310);
							if t311.count_ones() <= 2 {
								let mut t312 = t311;
								while t312 != 0 {
									let j = t312.trailing_zeros() as usize;
									t312 &= t312 - 1;
									let t313 = words2(x11);
									let mut x11_j: u32 = t313[j];
									let t314 = words4(x27);
									let mut x27_j: u64 = (t314[8 + j] as u64) << 32 | t314[j] as u64;
									let t315 = words2(x36);
									let mut x36_j: u32 = t315[j];
									let mut x40_j: u32 = x40;
									loop {
										let mut t316: bool = x40_j < x11_j;
										if t316 {
											t316 = x36_j == 4294967295u32;
										}
										if !t316 { break; }
										if (((((x27_j).wrapping_shr((((x40_j) as u64)) as u32)) & (1u64))) == (0u64)) {
											x36_j = x40_j;
										}
										let t317 = x40_j;
										x40_j = x40_j.wrapping_add(1u32);
									}
									let mut t318 = words2(x36);
									t318[j] = x36_j as u32;
									x36 = regs2(t318);
								}
								break;
							}
							let t319 = splat(x40);
							let t320 = clt_r(t319, x11);
							let t321 = ceq_r(x36, t47);
							let t322 = t320 & t321;
							t310 = t310 & t322;
							if !any(&t310) { break; }
							let t323 = shr64(x27, (x40 as u64) as u32);
							let t324 = lo(t323) & t85;
							let t325 = eq64(cat_w(t324, Z2), splat64(0u64));
							let t326 = t310 & t325;
							{
								let t327 = splat(x40);
								x36 = bsl_r(t326, t327, x36);
							}
							let t328 = t310 & live;
							let t329 = x40;
							x40 = x40.wrapping_add(1u32);
						}
						let mut t330 = splat(if x7 { u32::MAX } else { 0 });
						if (x7) {
							t330 = ib529c0c554a33167(l, lid0, t292, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x36);
						}
						let t331 = t292 & t330;
						if any(&t331) {
							x41 = t47;
							x42 = 0u32;
							let mut t332 = t331;
							loop {
								let t333 = ceq_r(x41, t47);
								let t334: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x42 < 64u32 { u32::MAX } else { 0 }), t333[r])));
								t332 = t332 & t334;
								if !any(&t332) { break; }
								let t335 = splat(x42);
								let t336 = x6 + t335;
								let t337 = ix_on(t332, t336);
								x43 = ld_u8(x5 as *const u8, t337, 1);
								let t338 = clt_r(x43, x11);
								let t339: R<2> = lo(x43);
								let t340 = shrv64(x27, t339);
								let t341 = lo(t340) & t85;
								let t342 = eq64(cat_w(t341, Z2), splat64(0u64));
								let t343 = t338 & t342;
								let t344 = t332 & t343;
								let mut t345: R<2> = t343;
								if any(&t344) {
									let t346 = ib529c0c554a33167(l, lid0, t344, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x43);
									t345 = bsl_r(t344, t346, t345);
								}
								let t347 = t332 & t345;
								let mut t348: R<2> = t345;
								if any(&t347) {
									let t349 = i14ce50b5449b24fb(l, lid0, t347, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x43, x27, x4, x24);
									let t350 = !t349;
									t348 = bsl_r(t347, t350, t348);
								}
								let t351 = t332 & t348;
								{
									x41 = bsl_r(t351, x43, x41);
								}
								let t352 = t332 & live;
								let t353 = x42;
								x42 = x42.wrapping_add(1u32);
							}
							let t354 = cne_r(x41, t47);
							let t355 = t331 & t354;
							{
								x36 = bsl_r(t355, x41, x36);
							}
						}
					}
				}
				let t356: R<2> = lo(x36);
				let t357 = shlv64(splat64(1u64), t356);
				let t358 = x27 | t357;
				x27 = bsl_w(t265, t358, x27);
				let t359 = splat64(x1 as usize as u64);
				x44 = ibf5c35ea65c5f29a(l, lid0, t265, x0, t359, x8.as_mut_ptr() as *const u8, 0u32, x36);
				let t360 = splat64(x1 as usize as u64);
				let t361 = x8.as_mut_ptr() as *const u8;
				ia60fcf037ffa9099(l, lid0, t265, x0, t360, t361, 0u32, x44, &mut x45, &mut x46);
				let t362 = splat64(x1 as usize as u64);
				x47 = if5b8ea083169c527(l, lid0, t265, x0, t362, x8.as_mut_ptr() as *const u8, 0u32, x44);
				let t363 = splat64(x1 as usize as u64);
				x48 = ib1f6a2e6c8f086ca(l, lid0, t265, x0, t363, x8.as_mut_ptr() as *const u8, 0u32, x44);
				let t364 = splat64(x1 as usize as u64);
				x49 = ia4a9bd3923c9bf4c(l, lid0, t265, x0, t364, x8.as_mut_ptr() as *const u8, 0u32, x44);
				let t365 = eq64(x47, x18);
				let t366 = t265 & t365;
				if any(&t366) {
					x50 = x24;
					x51 = idadfd8d37cdb6fff(l, lid0, t366, x0, x1, x4, x24, x9, x10, x44, &mut x25, &mut x50);
					let t367 = cne_r(x51, t48);
					let t368 = t366 & t367;
					{
						res = bsl_r(t368, x51, res);
						live = live & !t368;
					}
					let t369: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t366[r], live[r]), t268[r])));
					if any(&t369) {
						x24 = bsl_r(t369, x50, x24);
						t268 = t268 | t369;
					}
				}
				let t370: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t265[r], live[r]), t268[r])));
				if any(&t370) {
					let t371 = cne_r(x19, t47);
					x52 = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x35 == 0u32 { u32::MAX } else { 0 }), t371[r])));
					let t372 = ceq_r(x19, t47);
					let t373 = eq64(x47, x16);
					let t374 = t372 | t373;
					let mut t375 = Z2;
					let t376 = t370 & t374;
					let t377 = t370 & !t374;
					{
						t375 = bsl_r(t376, t48, t375);
					}
					{
						let mut t378 = Z2;
						let t379 = t377 & x52;
						let t380 = t377 & !x52;
						{
							t378 = bsl_r(t379, t124, t378);
						}
						{
							let t381 = clt_r(x36, x19);
							let mut t382 = Z2;
							let t383 = t380 & t381;
							let t384 = t380 & !t381;
							{
								t382 = bsl_r(t383, t92, t382);
							}
							{
								let t385 = splat(3u32);
								t382 = bsl_r(t384, t385, t382);
							}
							t378 = bsl_r(t380, t382, t378);
						}
						t375 = bsl_r(t377, t378, t375);
					}
					x53 = t375;
					x54 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x55 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x56 = 0u32;
					let mut t386 = t370;
					loop {
						let t387 = splat(x56);
						let t388 = clt_r(t387, x49);
						t386 = t386 & t388;
						if !any(&t386) { break; }
						let t389 = splat64(x1 as usize as u64);
						let t390 = splat(x56);
						let t391 = x8.as_mut_ptr() as *const u8;
						x58 = i7962c6eeff60a577(l, lid0, t386, x0, t389, t391, 0u32, x44, t390, &mut x57);
						let t392 = ceq_r(x58, t48);
						let t393 = t386 & t392;
						{
							res = bsl_r(t393, t96, res);
							live = live & !t393;
						}
						let t394 = t386 & live;
						if any(&t394) {
							let t395 = ceq_r(x58, t85);
							let t396 = t394 & t395;
							let mut t397: R<2> = t395;
							if any(&t396) {
								let t398: R<2>;
								let t399 = bits(&t396);
								if t399.count_ones() <= 2 {
									let t400 = words2(x4);
									let t401 = words2(x24);
									let t402 = words4(x57);
									let mut t403 = [0u32; 8];
									let mut t404 = t399;
									while t404 != 0 {
										let j = t404.trailing_zeros() as usize;
										t404 &= t404 - 1;
										let t405 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t400[j], t401[j], ((t402[8 + j] as u64) << 32 | t402[j] as u64) as i64);
										t403[j] = t405;
									}
									t398 = regs2(t403);
								} else {
									t398 = i54bcb1da4862f156(l, lid0, t396, x1, x4, x24, x57);
								}
								let t406 = ceq_r(t398, t47);
								t397 = bsl_r(t396, t406, t397);
							}
							let t407 = t394 & t397;
							{
								let t408 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x54 = bsl_r(t407, t408, x54);
							}
							let t409 = splat(6u32);
							let t410 = ceq_r(x58, t409);
							let t411 = t394 & t410;
							{
								let t412 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x55 = bsl_r(t411, t412, x55);
							}
						}
						let t413 = t386 & live;
						let t414 = x56;
						x56 = x56.wrapping_add(1u32);
						t386 = t386 & live;
					}
					let t415: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t370[r], live[r]), t268[r])));
					if any(&t415) {
						let t416 = eq64(x47, x16);
						let mut t417 = Z2;
						let t418 = t415 & t416;
						let t419 = t415 & !t416;
						{
							t417 = bsl_r(t418, t47, t417);
						}
						if any(&t419) {
							let t420: R<2>;
							let t421 = bits(&t419);
							if t421.count_ones() <= 2 {
								let t422 = words4(x48);
								let t423 = words2(x49);
								let mut t424 = [0u32; 8];
								let mut t425 = t421;
								while t425 != 0 {
									let j = t425.trailing_zeros() as usize;
									t425 &= t425 - 1;
									let t426 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), x1, ((t422[8 + j] as u64) << 32 | t422[j] as u64) as i64, t423[j]);
									t424[j] = t426;
								}
								t420 = regs2(t424);
							} else {
								let t427 = splat64(x1 as usize as u64);
								t420 = iec951196566f6949(l, lid0, t419, t427, x48, x49);
							}
							t417 = bsl_r(t419, t420, t417);
						}
						x59 = t417;
						x62 = t48;
						let t428 = eq64(x47, x16);
						let t429 = t415 & t428;
						if any(&t429) {
							x63 = t47;
							x64 = 0u32;
							let mut t430 = t429;
							loop {
								let t431 = ceq_r(x63, t47);
								let t432: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x64 < 6u32 { u32::MAX } else { 0 }), t431[r])));
								t430 = t430 & t432;
								if !any(&t430) { break; }
								let t433: R<4>;
								let t434 = bits(&t430);
								if t434.count_ones() <= 2 {
									let mut t435 = [0u32; 16];
									let mut t436 = t434;
									while t436 != 0 {
										let j = t436.trailing_zeros() as usize;
										t436 &= t436 - 1;
										let t437 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x64));
										let t438: u64 = t437 as u64;
										t435[j] = t438 as u32;
										t435[8 + j] = (t438 >> 32) as u32;
									}
									t433 = regs4(t435);
								} else {
									let t439 = i2d811dd0d40d6ed8(l, lid0, t430, x1, 7u32.wrapping_add(x64));
									t433 = splat64(t439 as u64);
								}
								let t440 = ne64(t433, splat64(0i64 as u64));
								let t441 = t430 & t440;
								let mut t442: R<2> = t440;
								if any(&t441) {
									let t443: R<4>;
									let t444 = bits(&t441);
									if t444.count_ones() <= 2 {
										let mut t445 = [0u32; 16];
										let mut t446 = t444;
										while t446 != 0 {
											let j = t446.trailing_zeros() as usize;
											t446 &= t446 - 1;
											let t447 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x64));
											let t448: u64 = t447 as u64;
											t445[j] = t448 as u32;
											t445[8 + j] = (t448 >> 32) as u32;
										}
										t443 = regs4(t445);
									} else {
										let t449 = i2d811dd0d40d6ed8(l, lid0, t441, x1, 7u32.wrapping_add(x64));
										t443 = splat64(t449 as u64);
									}
									let t450 = eq64(t443, x48);
									t442 = bsl_r(t441, t450, t442);
								}
								let t451 = t430 & t442;
								{
									let t452 = splat(x64);
									x63 = bsl_r(t451, t452, x63);
								}
								let t453 = t430 & live;
								let t454 = x64;
								x64 = x64.wrapping_add(1u32);
							}
							let t455 = ceq_r(x63, t47);
							let t456 = t429 & t455;
							{
								let t457 = splat(7u32);
								res = bsl_r(t456, t457, res);
								live = live & !t456;
							}
							let t458: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t429[r], live[r]), t268[r])));
							if any(&t458) {
								let t459 = x54 | x55;
								let t460 = t458 & t459;
								{
									let t461 = splat(5u32);
									res = bsl_r(t460, t461, res);
									live = live & !t460;
								}
								let t462: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t458[r], live[r]), t268[r])));
								if any(&t462) {
									let t463 = splat(5u32);
									x60 = bsl_r(t462, t463, x60);
									x61 = bsl_r(t462, x63, x61);
								}
							}
						}
						let t464 = t415 & !t428;
						if any(&t464) {
							let t465 = eq64(x47, x17);
							let t466 = t464 & t465;
							if any(&t466) {
								let t467 = !x52;
								let t468 = t467 & x54;
								let t469 = t466 & t468;
								{
									res = bsl_r(t469, t92, res);
									live = live & !t469;
								}
								let t470: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t466[r], live[r]), t268[r])));
								if any(&t470) {
									let mut t471 = Z2;
									let t472 = t470 & x52;
									let t473 = t470 & !x52;
									{
										t471 = bsl_r(t472, t85, t471);
									}
									{
										t471 = bsl_r(t473, t92, t471);
									}
									x60 = bsl_r(t470, t471, x60);
									let t474 = ceq_r(x59, t47);
									let mut t475 = Z2;
									let t476 = t470 & t474;
									let t477 = t470 & !t474;
									{
										let t478 = splat(255u32);
										t475 = bsl_r(t476, t478, t475);
									}
									{
										t475 = bsl_r(t477, x59, t475);
									}
									x61 = bsl_r(t470, t475, x61);
									x62 = bsl_r(t470, t85, x62);
								}
							}
							let t479 = t464 & !t465;
							if any(&t479) {
								let t480 = !x12;
								let t481 = x55 & t480;
								let t482 = !x22;
								let t483 = t481 & t482;
								let t484 = x54 | t483;
								let t485 = t479 & !t484;
								let mut t486: R<2> = t484;
								if any(&t485) {
									let t487 = !x12;
									let t488 = t485 & t487;
									let mut t489: R<2> = t487;
									if any(&t488) {
										let t490 = eq64(x48, x13);
										let t491 = t488 & !t490;
										let mut t492: R<2> = t490;
										if any(&t491) {
											let t493 = i716b424fdf467c2e(l, lid0, t491, x0, x48);
											t492 = bsl_r(t491, t493, t492);
										}
										t489 = bsl_r(t488, t492, t489);
									}
									t486 = bsl_r(t485, t489, t486);
								}
								x65 = t486;
								let t494 = x65 & x26;
								let t495 = x52 | t494;
								let mut t496 = Z2;
								let t497 = t479 & t495;
								let t498 = t479 & !t495;
								{
									t496 = bsl_r(t497, t85, t496);
								}
								{
									let mut t499 = Z2;
									let t500 = t498 & x65;
									let t501 = t498 & !x65;
									{
										t499 = bsl_r(t500, t124, t499);
									}
									{
										let t502 = splat(3u32);
										t499 = bsl_r(t501, t502, t499);
									}
									t496 = bsl_r(t498, t499, t496);
								}
								x60 = bsl_r(t479, t496, x60);
								let t503 = ceq_r(x59, t47);
								let mut t504 = Z2;
								let t505 = t479 & t503;
								let t506 = t479 & !t503;
								{
									let t507 = splat(255u32);
									t504 = bsl_r(t505, t507, t504);
								}
								{
									t504 = bsl_r(t506, x59, t504);
								}
								x61 = bsl_r(t479, t504, x61);
							}
						}
						let t508: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t415[r], live[r]), t268[r])));
						if any(&t508) {
							x66 = t47;
							x67 = splat(255u32);
							let t509 = ceq_r(x60, t85);
							let t510 = ceq_r(x60, t124);
							let t511 = t509 | t510;
							let t512 = t508 & t511;
							if any(&t512) {
								let t513 = ceq_r(x59, t47);
								let mut t514 = Z2;
								let t515 = t512 & t513;
								let t516 = t512 & !t513;
								{
									t514 = bsl_r(t515, t47, t514);
								}
								if any(&t516) {
									let t517: R<2>;
									let t518 = bits(&t516);
									if t518.count_ones() <= 2 {
										let t519 = words2(x59);
										let mut t520 = [0u32; 8];
										let mut t521 = t518;
										while t521 != 0 {
											let j = t521.trailing_zeros() as usize;
											t521 &= t521 - 1;
											let t522 = icf4397005e52595b(l, lid0, splat(u32::MAX), t519[j]);
											t520[j] = t522;
										}
										t517 = regs2(t520);
									} else {
										t517 = i85d1fdb37ae7eb81(l, lid0, t516, x59);
									}
									t514 = bsl_r(t516, t517, t514);
								}
								x68 = t514;
								x69 = t47;
								let t523 = cne_r(x68, t47);
								let t524 = t512 & t523;
								if any(&t524) {
									let t525 = splat64(x1 as usize as u64);
									let t526 = x8.as_mut_ptr() as *const u8;
									let t527 = i7962c6eeff60a577(l, lid0, t524, x0, t525, t526, 0u32, x44, x68, &mut x70);
									let t528 = ceq_r(t527, t85);
									let t529 = t524 & t528;
									if any(&t529) {
										let t530: R<2>;
										let t531 = bits(&t529);
										if t531.count_ones() <= 2 {
											let t532 = words2(x4);
											let t533 = words2(x24);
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
											t530 = i54bcb1da4862f156(l, lid0, t529, x1, x4, x24, x70);
										}
										x71 = t530;
										let t538 = cne_r(x71, t47);
										let t539 = t529 & t538;
										if any(&t539) {
											let t540 = x71 + t85;
											let t541 = t92 * t540;
											let t542 = x4 + t541;
											let t543 = ix_on(t539, t542);
											x72 = ld_u32(x1 as *const u8, t543, 1);
											let t544: R<2>;
											let t545 = bits(&t539);
											if t545.count_ones() <= 2 {
												let t546 = words2(x72);
												let mut t547 = [0u32; 8];
												let mut t548 = t545;
												while t548 != 0 {
													let j = t548.trailing_zeros() as usize;
													t548 &= t548 - 1;
													let t549 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t546[j]);
													t547[j] = t549;
												}
												t544 = regs2(t547);
											} else {
												t544 = i08a8dcbf66ebc119(l, lid0, t539, x72);
											}
											let t550 = splat(6u32);
											let t551 = clt_r(t544, t550);
											let t552 = t539 & t551;
											let mut t553: R<2> = t551;
											if any(&t552) {
												let t554: R<2>;
												let t555 = bits(&t552);
												if t555.count_ones() <= 2 {
													let t556 = words2(x72);
													let mut t557 = [0u32; 8];
													let mut t558 = t555;
													while t558 != 0 {
														let j = t558.trailing_zeros() as usize;
														t558 &= t558 - 1;
														let t559 = i0e1cf35503f2806a(l, lid0, splat(u32::MAX), t556[j]);
														t557[j] = t559;
													}
													t554 = regs2(t557);
												} else {
													t554 = i573ef13bf854d876(l, lid0, t552, x72);
												}
												let t560: R<2>;
												let t561 = bits(&t552);
												if t561.count_ones() <= 2 {
													let t562 = words2(x72);
													let mut t563 = [0u32; 8];
													let mut t564 = t561;
													while t564 != 0 {
														let j = t564.trailing_zeros() as usize;
														t564 &= t564 - 1;
														let t565 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t562[j]);
														t563[j] = t565;
													}
													t560 = regs2(t563);
												} else {
													t560 = i08a8dcbf66ebc119(l, lid0, t552, x72);
												}
												let t566: R<2>;
												let t567 = bits(&t552);
												if t567.count_ones() <= 2 {
													let t568 = words2(t560);
													let mut t569 = [0u32; 8];
													let mut t570 = t567;
													while t570 != 0 {
														let j = t570.trailing_zeros() as usize;
														t570 &= t570 - 1;
														let t571 = icf4397005e52595b(l, lid0, splat(u32::MAX), t568[j]);
														t569[j] = t571;
													}
													t566 = regs2(t569);
												} else {
													t566 = i85d1fdb37ae7eb81(l, lid0, t552, t560);
												}
												let t572 = ceq_r(t554, t566);
												t553 = bsl_r(t552, t572, t553);
											}
											let t573 = t539 & t553;
											{
												x69 = bsl_r(t573, x72, x69);
											}
										}
									}
								}
								let t574 = cne_r(x69, t47);
								let t575 = t512 & t574;
								{
									let t576: R<2>;
									let t577 = bits(&t575);
									if t577.count_ones() <= 2 {
										let t578 = words2(x69);
										let mut t579 = [0u32; 8];
										let mut t580 = t577;
										while t580 != 0 {
											let j = t580.trailing_zeros() as usize;
											t580 &= t580 - 1;
											let t581 = ia7539ad540ac8326(l, lid0, splat(u32::MAX), t578[j]);
											t579[j] = t581;
										}
										t576 = regs2(t579);
									} else {
										t576 = ia483ae27748a776f(l, lid0, t575, x69);
									}
									x67 = bsl_r(t575, t576, x67);
								}
								let t582 = t512 & !t574;
								{
									let t583 = splat(6u32);
									let t584 = ceq_r(x59, t583);
									let t585 = x12 & t584;
									let t586 = !t585;
									let t587 = t586 | x52;
									let t588 = t582 & t587;
									{
										x66 = bsl_r(t588, x25, x66);
										x67 = bsl_r(t588, x25, x67);
										let t589 = x25;
										x25 = x25 - t588;
									}
								}
							}
							let t590 = splat64(x1 as usize as u64);
							x73 = ia9a266d3c9bdcd5d(l, lid0, t508, x0, t590, x8.as_mut_ptr() as *const u8, 0u32, x44);
							let t591 = ceq_r(x73, t47);
							let mut t592 = Z2;
							let t593 = t508 & t591;
							let t594 = t508 & !t591;
							{
								t592 = bsl_r(t593, t48, t592);
							}
							if any(&t594) {
								let t595: R<2>;
								let t596 = bits(&t594);
								if t596.count_ones() <= 2 {
									let t597 = words2(x73);
									let mut t598 = [0u32; 8];
									let mut t599 = t596;
									while t599 != 0 {
										let j = t599.trailing_zeros() as usize;
										t599 &= t599 - 1;
										let t600 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t597[j], 12u32);
										t598[j] = t600;
									}
									t595 = regs2(t598);
								} else {
									let t601 = splat64(x1 as usize as u64);
									t595 = i1d6107b802806e0e(l, lid0, t594, t601, x73, 12u32);
								}
								t592 = bsl_r(t594, t595, t592);
							}
							x74 = t592;
							let t602 = splat64(x1 as usize as u64);
							x75 = i298280097249a5bc(l, lid0, t508, x0, t602, x8.as_mut_ptr() as *const u8, 0u32, x44);
							let t603 = t92 * x24;
							let t604 = x4 + t603;
							let t605 = words2(t604);
							stj_u32(t508, x60, |j| (x1 as *mut u8).add(t605[j] as usize * 1));
							let t606: R<2> = lo(x48);
							let t607 = x24 + t85;
							let t608 = t92 * t607;
							let t609 = x4 + t608;
							let t610 = words2(t609);
							stj_u32(t508, t606, |j| (x1 as *mut u8).add(t610[j] as usize * 1));
							let t611 = x24 + t124;
							let t612 = t92 * t611;
							let t613 = x4 + t612;
							let t614 = words2(t613);
							stj_u32(t508, x49, |j| (x1 as *mut u8).add(t614[j] as usize * 1));
							let t615: R<2> = lo(x45);
							let t616 = x24 + t92;
							let t617 = t92 * t616;
							let t618 = x4 + t617;
							let t619 = words2(t618);
							stj_u32(t508, t615, |j| (x1 as *mut u8).add(t619[j] as usize * 1));
							let t620: R<2> = lo(x46);
							let t621 = splat(5u32);
							let t622 = x24 + t621;
							let t623 = t92 * t622;
							let t624 = x4 + t623;
							let t625 = words2(t624);
							stj_u32(t508, t620, |j| (x1 as *mut u8).add(t625[j] as usize * 1));
							let t626 = splat(6u32);
							let t627 = x24 + t626;
							let t628 = t92 * t627;
							let t629 = x4 + t628;
							let t630 = words2(t629);
							stj_u32(t508, x66, |j| (x1 as *mut u8).add(t630[j] as usize * 1));
							x76 = t48;
							x77 = 0u32;
							let mut t631 = t508;
							loop {
								let t632 = splat(x77);
								let t633 = clt_r(t632, x49);
								t631 = t631 & t633;
								if !any(&t631) { break; }
								let t634 = splat64(x1 as usize as u64);
								let t635 = splat(x77);
								let t636 = x8.as_mut_ptr() as *const u8;
								x79 = i7962c6eeff60a577(l, lid0, t631, x0, t634, t636, 0u32, x44, t635, &mut x78);
								x80 = t48;
								let t637 = x24 + t96;
								let t638 = splat(4u32.wrapping_mul(x77));
								x81 = t637 + t638;
								let t639 = t92 * x81;
								let t640 = x4 + t639;
								let t641 = words2(t640);
								stj_u32(t631, t48, |j| (x1 as *mut u8).add(t641[j] as usize * 1));
								let t642 = ceq_r(x79, t85);
								let t643 = t631 & t642;
								if any(&t643) {
									let t644: R<2>;
									let t645 = bits(&t643);
									if t645.count_ones() <= 2 {
										let t646 = words2(x4);
										let t647 = words2(x81);
										let t648 = words4(x78);
										let mut t649 = [0u32; 8];
										let mut t650 = t645;
										while t650 != 0 {
											let j = t650.trailing_zeros() as usize;
											t650 &= t650 - 1;
											let t651 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t646[j], t647[j], ((t648[8 + j] as u64) << 32 | t648[j] as u64) as i64);
											t649[j] = t651;
										}
										t644 = regs2(t649);
									} else {
										t644 = i54bcb1da4862f156(l, lid0, t643, x1, x4, x81, x78);
									}
									x82 = t644;
									let t652 = cne_r(x82, t47);
									let t653 = cge_r(x82, x24);
									let t654 = t652 & t653;
									let t655 = t643 & t654;
									if any(&t655) {
										let t656 = splat(3u32);
										x79 = bsl_r(t655, t656, x79);
										let t657 = x82 + t85;
										let t658 = t92 * t657;
										let t659 = x4 + t658;
										let t660 = ix_on(t655, t659);
										let t661 = ld_u32(x1 as *const u8, t660, 1);
										x80 = bsl_r(t655, t661, x80);
									}
									let t662 = t643 & !t654;
									if any(&t662) {
										let t663 = cne_r(x82, t47);
										let t664 = t662 & t663;
										if any(&t664) {
											x79 = bsl_r(t664, t124, x79);
											let t665 = x82 + t85;
											let t666 = t92 * t665;
											let t667 = x4 + t666;
											let t668 = ix_on(t664, t667);
											let t669 = ld_u32(x1 as *const u8, t668, 1);
											x80 = bsl_r(t664, t669, x80);
										}
										let t670 = t662 & !t663;
										{
											let t671 = cne_r(x59, t47);
											let t672 = x12 & t671;
											let t673 = splat(if x77 == 0u32 { u32::MAX } else { 0 });
											let t674 = t672 & t673;
											let t675 = t670 & t674;
											{
												let t676: R<2>;
												let t677 = bits(&t675);
												if t677.count_ones() <= 2 {
													let mut t678 = [0u32; 8];
													let mut t679 = t677;
													while t679 != 0 {
														let j = t679.trailing_zeros() as usize;
														t679 &= t679 - 1;
														let t680 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
														t678[j] = t680;
													}
													t676 = regs2(t678);
												} else {
													let t681 = i1810c14a5cd977f1(l, lid0, t675, 255u32, 255u32, 0u32);
													t676 = splat(t681);
												}
												x80 = bsl_r(t675, t676, x80);
											}
											let t682 = t670 & !t674;
											{
												let t683 = ceq_r(x59, t47);
												let mut t684 = Z2;
												let t685 = t682 & t683;
												let t686 = t682 & !t683;
												{
													let t687 = splat(254u32);
													t684 = bsl_r(t685, t687, t684);
												}
												{
													t684 = bsl_r(t686, x59, t684);
												}
												let t688: R<2>;
												let t689 = bits(&t682);
												if t689.count_ones() <= 2 {
													let t690 = words2(x67);
													let t691 = words2(t684);
													let mut t692 = [0u32; 8];
													let mut t693 = t689;
													while t693 != 0 {
														let j = t693.trailing_zeros() as usize;
														t693 &= t693 - 1;
														let t694 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), t690[j], t691[j], x77);
														t692[j] = t694;
													}
													t688 = regs2(t692);
												} else {
													t688 = ice59b9c68fba87dd(l, lid0, t682, x67, t684, x77);
												}
												x80 = bsl_r(t682, t688, x80);
											}
										}
									}
								}
								let t695 = ceq_r(x79, t124);
								let t696 = ceq_r(x79, t92);
								let t697 = t695 | t696;
								let t698 = ceq_r(x79, t621);
								let t699 = t697 | t698;
								let t700 = t631 & t699;
								{
									let t701 = splat(1u32.wrapping_shl(x77 as u32));
									let t702 = x76 | t701;
									x76 = bsl_r(t700, t702, x76);
								}
								let t703 = t92 * x81;
								let t704 = x4 + t703;
								let t705 = words2(t704);
								stj_u32(t631, x79, |j| (x1 as *mut u8).add(t705[j] as usize * 1));
								let t706 = x81 + t85;
								let t707 = t92 * t706;
								let t708 = x4 + t707;
								let t709 = words2(t708);
								stj_u32(t631, x80, |j| (x1 as *mut u8).add(t709[j] as usize * 1));
								let t710: R<2> = lo(x78);
								let t711 = x81 + t124;
								let t712 = t92 * t711;
								let t713 = x4 + t712;
								let t714 = words2(t713);
								stj_u32(t631, t710, |j| (x1 as *mut u8).add(t714[j] as usize * 1));
								let t715 = shr64(x78, 32u64 as u32);
								let t716: R<2> = lo(t715);
								let t717 = splat(3u32);
								let t718 = x81 + t717;
								let t719 = t92 * t718;
								let t720 = x4 + t719;
								let t721 = words2(t720);
								stj_u32(t631, t716, |j| (x1 as *mut u8).add(t721[j] as usize * 1));
								let t722 = t631 & live;
								let t723 = x77;
								x77 = x77.wrapping_add(1u32);
							}
							let t724: R<2> = R(core::array::from_fn(|r| vshlq_u32(t85[r], vreinterpretq_s32_u32(vandq_u32(x74[r], vdupq_n_u32(31))))));
							x83 = t724 - t85;
							let t725: R<2> = R(core::array::from_fn(|r| vshlq_u32(x53[r], vdupq_n_s32((8u32 & 31) as i32))));
							let t726 = x61 | t725;
							let t727: R<2> = R(core::array::from_fn(|r| vshlq_u32(x62[r], vdupq_n_s32((16u32 & 31) as i32))));
							let t728 = t726 | t727;
							let t729 = x76 & x83;
							let t730 = ceq_r(t729, x83);
							let t731 = ceq_r(x53, t124);
							let t732 = t730 | t731;
							let t733 = x75 & t732;
							let mut t734 = Z2;
							let t735 = t508 & t733;
							let t736 = t508 & !t733;
							{
								let t737 = splat(536870912u32);
								t734 = bsl_r(t735, t737, t734);
							}
							{
								t734 = bsl_r(t736, t48, t734);
							}
							let t738 = t728 | t734;
							let t739 = splat(3u32);
							let t740 = x24 + t739;
							let t741 = t92 * t740;
							let t742 = x4 + t741;
							let t743 = words2(t742);
							stj_u32(t508, t738, |j| (x1 as *mut u8).add(t743[j] as usize * 1));
							let t744 = splat(7u32);
							let t745 = x24 + t744;
							let t746 = t92 * t745;
							let t747 = x4 + t746;
							let t748 = words2(t747);
							stj_u32(t508, x76, |j| (x1 as *mut u8).add(t748[j] as usize * 1));
							let t749 = t92 * x49;
							let t750 = t96 + t749;
							let t751 = x24 + t750;
							x24 = bsl_r(t508, t751, x24);
							let t752 = ne64(x47, x16);
							let t753 = t508 & t752;
							{
								let t754 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								x26 = bsl_r(t753, t754, x26);
							}
						}
					}
				}
				let t755 = t265 & live;
				let t756 = x35;
				x35 = x35.wrapping_add(1u32);
				t265 = t265 & live;
			}
			if any(&live) {
				let t757 = live & x22;
				if any(&t757) {
					let t758 = t92 * x24;
					let t759 = x4 + t758;
					let t760 = words2(t759);
					stj_u32(t757, t96, |j| (x1 as *mut u8).add(t760[j] as usize * 1));
					let t761: R<2> = lo(x13);
					let t762 = x24 + t85;
					let t763 = t92 * t762;
					let t764 = x4 + t763;
					let t765 = words2(t764);
					stj_u32(t757, t761, |j| (x1 as *mut u8).add(t765[j] as usize * 1));
					let t766 = x24 + t124;
					let t767 = t92 * t766;
					let t768 = x4 + t767;
					let t769 = words2(t768);
					stj_u32(t757, t48, |j| (x1 as *mut u8).add(t769[j] as usize * 1));
					let t770 = splat(3u32);
					let t771 = x24 + t770;
					let t772 = t92 * t771;
					let t773 = x4 + t772;
					let t774 = splat(255u32);
					let t775 = words2(t773);
					stj_u32(t757, t774, |j| (x1 as *mut u8).add(t775[j] as usize * 1));
					let t776 = x24 + t92;
					let t777 = t92 * t776;
					let t778 = x4 + t777;
					let t779 = words2(t778);
					stj_u32(t757, t47, |j| (x1 as *mut u8).add(t779[j] as usize * 1));
					let t780 = splat(5u32);
					let t781 = x24 + t780;
					let t782 = t92 * t781;
					let t783 = x4 + t782;
					let t784 = words2(t783);
					stj_u32(t757, t47, |j| (x1 as *mut u8).add(t784[j] as usize * 1));
					let t785 = splat(6u32);
					let t786 = x24 + t785;
					let t787 = t92 * t786;
					let t788 = x4 + t787;
					let t789 = words2(t788);
					stj_u32(t757, t47, |j| (x1 as *mut u8).add(t789[j] as usize * 1));
					let t790 = splat(7u32);
					let t791 = x24 + t790;
					let t792 = t92 * t791;
					let t793 = x4 + t792;
					let t794 = words2(t793);
					stj_u32(t757, t48, |j| (x1 as *mut u8).add(t794[j] as usize * 1));
					let t795 = x4 + t141;
					let t796 = words2(t795);
					stj_u32(t757, x25, |j| (x1 as *mut u8).add(t796[j] as usize * 1));
					res = bsl_r(t757, t48, res);
					live = live & !t757;
				}
				if any(&live) {
					let t797 = t92 * x24;
					let t798 = x4 + t797;
					let t799 = splat(6u32);
					let t800 = words2(t798);
					stj_u32(live, t799, |j| (x1 as *mut u8).add(t800[j] as usize * 1));
					let t801: R<2> = lo(x13);
					let t802 = x24 + t85;
					let t803 = t92 * t802;
					let t804 = x4 + t803;
					let t805 = words2(t804);
					stj_u32(live, t801, |j| (x1 as *mut u8).add(t805[j] as usize * 1));
					let t806 = x24 + t124;
					let t807 = t92 * t806;
					let t808 = x4 + t807;
					let t809 = words2(t808);
					stj_u32(live, x14, |j| (x1 as *mut u8).add(t809[j] as usize * 1));
					let t810 = splat(255u32);
					let t811 = t810 | x15;
					let t812 = splat(3u32);
					let t813 = x24 + t812;
					let t814 = t92 * t813;
					let t815 = x4 + t814;
					let t816 = words2(t815);
					stj_u32(live, t811, |j| (x1 as *mut u8).add(t816[j] as usize * 1));
					let t817 = x24 + t92;
					let t818 = t92 * t817;
					let t819 = x4 + t818;
					let t820 = words2(t819);
					stj_u32(live, t47, |j| (x1 as *mut u8).add(t820[j] as usize * 1));
					let t821 = splat(5u32);
					let t822 = x24 + t821;
					let t823 = t92 * t822;
					let t824 = x4 + t823;
					let t825 = words2(t824);
					stj_u32(live, t47, |j| (x1 as *mut u8).add(t825[j] as usize * 1));
					let t826 = x24 + t799;
					let t827 = t92 * t826;
					let t828 = x4 + t827;
					let t829 = words2(t828);
					stj_u32(live, t47, |j| (x1 as *mut u8).add(t829[j] as usize * 1));
					x84 = bsl_r(live, t48, x84);
					x85 = 0u32;
					let mut t830 = live;
					loop {
						let t831 = splat(x85);
						let t832 = clt_r(t831, x14);
						t830 = t830 & t832;
						if !any(&t830) { break; }
						let t833 = x8.as_mut_ptr() as *const u8;
						x87 = ifb258d5b1b3d8a49(l, lid0, t830, x0, x1, t833, 0u32, x85, &mut x86);
						x88 = t48;
						let t834 = x24 + t96;
						let t835 = splat(4u32.wrapping_mul(x85));
						x89 = t834 + t835;
						let t836 = ceq_r(x87, t85);
						let t837 = t830 & t836;
						if any(&t837) {
							let t838: R<2>;
							let t839 = bits(&t837);
							if t839.count_ones() <= 2 {
								let t840 = words2(x4);
								let t841 = words2(x24);
								let t842 = words4(x86);
								let mut t843 = [0u32; 8];
								let mut t844 = t839;
								while t844 != 0 {
									let j = t844.trailing_zeros() as usize;
									t844 &= t844 - 1;
									let t845 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t840[j], t841[j], ((t842[8 + j] as u64) << 32 | t842[j] as u64) as i64);
									t843[j] = t845;
								}
								t838 = regs2(t843);
							} else {
								t838 = i54bcb1da4862f156(l, lid0, t837, x1, x4, x24, x86);
							}
							x90 = t838;
							let t846 = ceq_r(x90, t47);
							let t847 = t837 & t846;
							{
								res = bsl_r(t847, t799, res);
								live = live & !t847;
							}
							let t848 = t837 & live;
							if any(&t848) {
								x87 = bsl_r(t848, t124, x87);
								let t849 = x90 + t85;
								let t850 = t92 * t849;
								let t851 = x4 + t850;
								let t852 = ix_on(t848, t851);
								let t853 = ld_u32(x1 as *const u8, t852, 1);
								x88 = bsl_r(t848, t853, x88);
							}
						}
						let t854 = t830 & !t836;
						if any(&t854) {
							let t855 = ceq_r(x87, t799);
							let t856 = t854 & t855;
							{
								res = bsl_r(t856, t799, res);
								live = live & !t856;
							}
							let t857 = t854 & !t855;
							if any(&t857) {
								let t858 = ceq_r(x87, t48);
								let t859 = t857 & t858;
								{
									res = bsl_r(t859, t96, res);
									live = live & !t859;
								}
							}
						}
						let t860 = t830 & live;
						if any(&t860) {
							let t861 = splat(1u32.wrapping_shl(x85 as u32));
							let t862 = x84 | t861;
							x84 = bsl_r(t860, t862, x84);
							let t863 = t92 * x89;
							let t864 = x4 + t863;
							let t865 = words2(t864);
							stj_u32(t860, x87, |j| (x1 as *mut u8).add(t865[j] as usize * 1));
							let t866 = x89 + t85;
							let t867 = t92 * t866;
							let t868 = x4 + t867;
							let t869 = words2(t868);
							stj_u32(t860, x88, |j| (x1 as *mut u8).add(t869[j] as usize * 1));
							let t870: R<2> = lo(x86);
							let t871 = x89 + t124;
							let t872 = t92 * t871;
							let t873 = x4 + t872;
							let t874 = words2(t873);
							stj_u32(t860, t870, |j| (x1 as *mut u8).add(t874[j] as usize * 1));
							let t875 = shr64(x86, 32u64 as u32);
							let t876: R<2> = lo(t875);
							let t877 = x89 + t812;
							let t878 = t92 * t877;
							let t879 = x4 + t878;
							let t880 = words2(t879);
							stj_u32(t860, t876, |j| (x1 as *mut u8).add(t880[j] as usize * 1));
						}
						let t881 = t830 & live;
						let t882 = x85;
						x85 = x85.wrapping_add(1u32);
						t830 = t830 & live;
					}
					if any(&live) {
						let t883 = splat(7u32);
						let t884 = x24 + t883;
						let t885 = t92 * t884;
						let t886 = x4 + t885;
						let t887 = words2(t886);
						stj_u32(live, x84, |j| (x1 as *mut u8).add(t887[j] as usize * 1));
						let t888 = x4 + t141;
						let t889 = words2(t888);
						stj_u32(live, x25, |j| (x1 as *mut u8).add(t889[j] as usize * 1));
						res = bsl_r(live, t48, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `layer_part_of`.
pub(super) unsafe fn i3ce62223eb65716c(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t1, 80);
	let t3 = splat(4294967295u32);
	let t4 = ceq_r(t2, t3);
	let mut t5 = Z4;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		let t8 = splat64(0i64 as u64);
		t5 = bsl_w(t6, t8, t5);
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t9, 80);
		let t11 = id32b86ce211559fa(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = bsl_w(t7, t11, t5);
	}
	res = t5;
	return res;
}

/// `ch_range_candidate`.
pub(super) unsafe fn i3d1f530a7b38cab8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25dfb0cd1e3e9af8(l, lid0, live, x0, x1);
	if !(t0) {
		res = 0u32;
		return res;
	}
	x3 = ib9586f6cc7133904(l, lid0, live, x0, x1);
	x6 = 1u32;
	't1: loop {
		let mut t2: bool = x6 <= x2;
		if t2 {
			t2 = x6 <= 7u32;
		}
		if !t2 { break; }
		if (((x0.wrapping_add(((x3) as u64) as usize) as *const u32).read_unaligned()) != (5u32)) {
			res = 0u32;
			return res;
		}
		let t3 = splat64(x0 as usize as u64);
		let t4 = splat(x1);
		let t5 = splat(x3);
		let t6 = i3da48f1230a6f698(l, lid0, live, t3, t4, t5, &mut x4, &mut x5);
		if t6 {
			res = x6;
			return res;
		}
		x3 = ib9586f6cc7133904(l, lid0, live, x0, x3);
		let t7 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = 0u32;
	return res;
}

/// `enc_resid`.
pub(super) unsafe fn i3d2399c3f172273a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<4>) -> [[u8; 16]; 8] {
	let [mut x4_0, mut x5_0, mut x6_0, mut x4_8, mut x5_8, mut x6_8] = [Z4; 6];
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	let t0 = i0caa3a6fe68377b0(l, lid0, live, x1);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x4_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t2, 16);
	let t3 = ix_on(live, t1);
	x4_8 = ld_u64((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t3, 16);
	let t4 = i4e9a4694a0dd4863(l, lid0, live, x2, x3);
	let t5 = ix_on(live, t1);
	x5_0 = ld_u64((t4.as_ptr() as *const u8) as *const u8, t5, 16);
	let t6 = ix_on(live, t1);
	x5_8 = ld_u64((t4.as_ptr() as *const u8).wrapping_add(8) as *const u8, t6, 16);
	x6_0 = x4_0 + x5_0;
	let t7 = x4_8 + x5_8;
	let t8 = lt64(x6_0, x4_0);
	let mut t9 = Z2;
	let t10 = live & t8;
	let t11 = live & !t8;
	{
		let t12 = splat(1u32);
		t9 = bsl_r(t10, t12, t9);
	}
	{
		let t13 = Z2;
		t9 = bsl_r(t11, t13, t9);
	}
	let t14: R<2> = lo(t9);
	x6_8 = t7 + cat_w(t14, Z2);
	let t15 = i0caa3a6fe68377b0(l, lid0, live, x0);
	let mut t16 = [[0u8; 16]; 8];
	let t17 = words4(x6_0);
	let t18 = words4(x6_8);
	for j in 0..8 { (t16[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t17[8 + j] as u64) << 32 | t17[j] as u64); (t16[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t18[8 + j] as u64) << 32 | t18[j] as u64) as i64); }
	let t19 = i7e40a0e4af61aa62(l, lid0, live, t15.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32);
	for j in 0..8 { { res[j] = (((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `wv_find`.
pub(super) unsafe fn i3d27cc067aac80e8(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: R<2>, x9: R<2>, x10: R<2>, x11: u32, x12: u32) -> R<2> {
	let mut x13: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x14, mut x16] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x13 = (x7.wrapping_add(320usize) as *const u32).read_unaligned().wrapping_sub(1u32);
	let t0 = i4b40d37aee642f66(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x8, x9, x10);
	let t1 = splat(x13);
	x14 = t0 & t1;
	x15 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if x15 <= x13 { u32::MAX } else { 0 });
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4 = splat(4u32);
		let t5 = t4 * x14;
		let t6 = Z2;
		let t7 = t5 + t6;
		let t8 = t4 * t7;
		let t9 = splat(384u32);
		let t10 = t9 + t8;
		let t11 = ix_on(t2, t10);
		x16 = ld_u32(x7 as *const u8, t11, 1);
		let t12 = ceq_r(x16, t6);
		let t13 = t2 & t12;
		{
			let t14 = splat(4294967295u32);
			res = bsl_r(t13, t14, res);
			live = live & !t13;
		}
		let t15 = t2 & live;
		if any(&t15) {
			let t16 = splat(1u32);
			let t17 = x16 - t16;
			let t18 = i29151afbe9bf074e(l, lid0, t15, arg0, x1, x2, x3, x4, x5, x6, x8, x9, x10, t17, x11, x12);
			let t19 = t15 & t18;
			{
				res = bsl_r(t19, x14, res);
				live = live & !t19;
			}
			let t20 = t15 & live;
			if any(&t20) {
				let t21 = x14 + t16;
				let t22 = splat(x13);
				x14 = t21 & t22;
			}
		}
		let t23 = t2 & live;
		let t24 = x15;
		x15 = x15.wrapping_add(1u32);
		t2 = t2 & live;
	}
	if any(&live) {
		let t25 = splat(4294967295u32);
		res = bsl_r(live, t25, res);
		live = live & !live;
	}
	res
}

/// `k0_pass_docs_inner`.
pub(super) unsafe fn i3d775659f50567f1(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x27: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let [mut x22, mut x24, mut x26, mut x28] = [Z2; 4];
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
	x15 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = ib13af61765e5a2b3(l, lid0, splat(u32::MAX), arg0, arg2);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i6416d751ff0676a5(l, lid0, splat(u32::MAX), x16);
	let t15 = i447ab9bd3e9051b0(l, lid0, splat(u32::MAX), x18);
	let t16 = i8e0c80718530827d(l, lid0, splat(u32::MAX), arg5, 2u32, t15 as u64);
	if !(t16) {
		return;
	}
	let t17 = iota(x9);
	let t18 = Z2;
	let t19 = ceq_r(t17, t18);
	let t20: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x13 == 0u32 { u32::MAX } else { 0 }), t19[r])));
	if any(&t20) {
		let t21: R<4>;
		let t22 = bits(&t20);
		let mut t23 = [0u32; 16];
		let mut t24 = t22;
		while t24 != 0 {
			let j = t24.trailing_zeros() as usize;
			t24 &= t24 - 1;
			let t25 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t26: u64 = t25 as usize as u64;
			t23[j] = t26 as u32;
			t23[8 + j] = (t26 >> 32) as u32;
		}
		t21 = regs4(t23);
		let t27 = i617288eb7810a06e(l, lid0, t20, t21);
		x20 = 0u32;
		loop {
			if !(x20 < 8u32) { break; }
			let t28: R<2>;
			let t29 = bits(&t20);
			let mut t30 = [0u32; 8];
			let mut t31 = t29;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = i5f254c85d9d175fc(l, lid0, splat(u32::MAX), x17);
				t30[j] = t32;
			}
			t28 = regs2(t30);
			let t33 = splat(4u32);
			let t34 = t28 - t33;
			let t35 = splat(8u32);
			let t36 = t34 - t35;
			let t37 = splat(x20);
			let t38 = t36 + t37;
			let t39 = i2e3e7e94b9cf091a(l, lid0, t20, x17, t38);
			let t40: R<4>;
			let t41 = bits(&t20);
			let mut t42 = [0u32; 16];
			let mut t43 = t41;
			while t43 != 0 {
				let j = t43.trailing_zeros() as usize;
				t43 &= t43 - 1;
				let t44: *const u8 = ((t39.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t45 = i4dba60c571212b6a(l, lid0, splat(u32::MAX), t44);
				t42[j] = vgetq_lane_u32::<0>(t45[0]);
				t42[8 + j] = vgetq_lane_u32::<0>(t45[2]);
			}
			t40 = regs4(t42);
			let t46: R<2>;
			let t47 = bits(&t20);
			let t48 = words4(t40);
			let mut t49 = [0u32; 8];
			let mut t50 = t47;
			while t50 != 0 {
				let j = t50.trailing_zeros() as usize;
				t50 &= t50 - 1;
				let t51: *const u8 = ((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
				let t52: *const u8 = ((t39.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t53 = i4b62cc365a9eee01(l, lid0, splat(u32::MAX), t51, t52, (t48[8 + j] as u64) << 32 | t48[j] as u64);
				t49[j] = vgetq_lane_u32::<0>(t53[0]);
			}
			t46 = regs2(t49);
			x22 = t46;
			let t54 = splat(4294967295u32);
			let t55 = ceq_r(x22, t54);
			let mut t56 = Z2;
			let t57 = t20 & t55;
			let t58 = t20 & !t55;
			{
				t56 = bsl_r(t57, t18, t56);
			}
			{
				t56 = bsl_r(t58, x22, t56);
			}
			let t59: u32;
			if ((x20) == (7u32)) {
				t59 = 8u32;
			} else {
				let t60: u32;
				if ((x20) == (6u32)) {
					t60 = 6u32;
				} else {
					t60 = x20.wrapping_add(3u32).checked_rem(6u32).unwrap_or(0);
				}
				t59 = t60;
			}
			let t61 = bits(&t20);
			if t61 != 0 {
			    let j = 31 - t61.leading_zeros() as usize;
			    (x15.wrapping_add((388u32.wrapping_add(4u32.wrapping_mul(t59)) as u64) as usize) as *mut u32).write_unaligned(words2(t56)[j]);
			}
			let t62 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		let t63 = ib316ba7b47acd3cf(l, lid0, t20, x17, 104u32);
		let t64: R<4>;
		let t65 = bits(&t20);
		let mut t66 = [0u32; 16];
		let mut t67 = t65;
		while t67 != 0 {
			let j = t67.trailing_zeros() as usize;
			t67 &= t67 - 1;
			let t68 = i4dba60c571212b6a(l, lid0, splat(u32::MAX), t63.as_ptr());
			t66[j] = vgetq_lane_u32::<0>(t68[0]);
			t66[8 + j] = vgetq_lane_u32::<0>(t68[2]);
		}
		t64 = regs4(t66);
		let t69: R<2>;
		let t70 = bits(&t20);
		let t71 = words4(t64);
		let mut t72 = [0u32; 8];
		let mut t73 = t70;
		while t73 != 0 {
			let j = t73.trailing_zeros() as usize;
			t73 &= t73 - 1;
			let t74: *const u8 = ((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
			let t75 = i4b62cc365a9eee01(l, lid0, splat(u32::MAX), t74, t63.as_ptr(), (t71[8 + j] as u64) << 32 | t71[j] as u64);
			t72[j] = vgetq_lane_u32::<0>(t75[0]);
		}
		t69 = regs2(t72);
		x24 = t69;
		let t76 = splat(4294967295u32);
		let t77 = ceq_r(x24, t76);
		let mut t78 = Z2;
		let t79 = t20 & t77;
		let t80 = t20 & !t77;
		{
			t78 = bsl_r(t79, t18, t78);
		}
		{
			t78 = bsl_r(t80, x24, t78);
		}
		let t81 = bits(&t20);
		if t81 != 0 {
		    let j = 31 - t81.leading_zeros() as usize;
		    (x15.wrapping_add(424usize) as *mut u32).write_unaligned(words2(t78)[j]);
		}
		let t82: R<2>;
		let t83 = bits(&t20);
		let mut t84 = [0u32; 8];
		let mut t85 = t83;
		while t85 != 0 {
			let j = t85.trailing_zeros() as usize;
			t85 &= t85 - 1;
			let t86 = i5f254c85d9d175fc(l, lid0, splat(u32::MAX), x17);
			t84[j] = t86;
		}
		t82 = regs2(t84);
		let t87 = splat(33u32);
		let t88 = t82 - t87;
		let t89 = splat(7u32);
		let t90 = t88 + t89;
		let t91 = i2e3e7e94b9cf091a(l, lid0, t20, x17, t90);
		let t92: R<4>;
		let t93 = bits(&t20);
		let mut t94 = [0u32; 16];
		let mut t95 = t93;
		while t95 != 0 {
			let j = t95.trailing_zeros() as usize;
			t95 &= t95 - 1;
			let t96: *const u8 = ((t91.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
			let t97 = i4dba60c571212b6a(l, lid0, splat(u32::MAX), t96);
			t94[j] = vgetq_lane_u32::<0>(t97[0]);
			t94[8 + j] = vgetq_lane_u32::<0>(t97[2]);
		}
		t92 = regs4(t94);
		let t98: R<2>;
		let t99 = bits(&t20);
		let t100 = words4(t92);
		let mut t101 = [0u32; 8];
		let mut t102 = t99;
		while t102 != 0 {
			let j = t102.trailing_zeros() as usize;
			t102 &= t102 - 1;
			let t103: *const u8 = ((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
			let t104: *const u8 = ((t91.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
			let t105 = i4b62cc365a9eee01(l, lid0, splat(u32::MAX), t103, t104, (t100[8 + j] as u64) << 32 | t100[j] as u64);
			t101[j] = vgetq_lane_u32::<0>(t105[0]);
		}
		t98 = regs2(t101);
		x26 = t98;
		let t106 = ceq_r(x26, t76);
		let mut t107 = Z2;
		let t108 = t20 & t106;
		let t109 = t20 & !t106;
		{
			t107 = bsl_r(t108, t18, t107);
		}
		{
			t107 = bsl_r(t109, x26, t107);
		}
		let t110 = bits(&t20);
		if t110 != 0 {
		    let j = 31 - t110.leading_zeros() as usize;
		    (x15.wrapping_add(416usize) as *mut u32).write_unaligned(words2(t107)[j]);
		}
	}
	let t111 = ib28306d6ee9446db(l, lid0, arg0, x16, x17, x13);
	x28 = t18;
	x29 = i7e1e5d25ad7f6620(l, lid0, arg0, x16, x13);
	x30 = x9;
	loop {
		let t112 = iota(x30);
		let t113 = splat(x29);
		let t114 = clt_r(t112, t113);
		if !all(&t114) { break; }
		let t115 = i741d2d3e57ad0b95(l, lid0, splat(u32::MAX), t111.as_ptr(), x30);
		let mut t116 = Z2;
		let t117 = !t115;
		{
			let t118 = splat(1u32);
			t116 = bsl_r(t115, t118, t116);
		}
		{
			t116 = bsl_r(t117, t18, t116);
		}
		x28 = x28 + t116;
		x30 = x30.wrapping_add(x10);
	}
	let mut t119 = live;
	loop {
		let t120 = iota(x30);
		let t121 = splat(x29);
		let t122 = clt_r(t120, t121);
		t119 = t119 & t122;
		if !any(&t119) { break; }
		let t123: R<2>;
		let t124 = bits(&t119);
		if t124.count_ones() <= 2 {
			let mut t125 = [0u32; 8];
			let mut t126 = t124;
			while t126 != 0 {
				let j = t126.trailing_zeros() as usize;
				t126 &= t126 - 1;
				let t127 = iec229073dafd6695(l, lid0, t111.as_ptr(), x30.wrapping_add(j as u32));
				t125[j] = vgetq_lane_u32::<0>(t127[0]);
			}
			t123 = regs2(t125);
		} else {
			t123 = i741d2d3e57ad0b95(l, lid0, t119, t111.as_ptr(), x30);
		}
		let mut t128 = Z2;
		let t129 = t119 & t123;
		let t130 = t119 & !t123;
		{
			let t131 = splat(1u32);
			t128 = bsl_r(t129, t131, t128);
		}
		{
			t128 = bsl_r(t130, t18, t128);
		}
		let t132 = x28 + t128;
		x28 = bsl_r(t119, t132, x28);
		let t133 = t119 & live;
		x30 = x30.wrapping_add(x10);
	}
	let t134 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x28, x9, x10, arg8);
	x28 = splat(t134);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t135 = ceq_r(t17, t18);
		let t136 = live & t135;
		{
			let t137 = bits(&t136);
			if t137 != 0 {
			    let j = 31 - t137.leading_zeros() as usize;
			    (x15.wrapping_add((428u32.wrapping_add(4u32.wrapping_mul(x13)) as u64) as usize) as *mut u32).write_unaligned(words2(x28)[j]);
			}
		}
	}
}

/// `blk`.
#[inline]
pub(super) unsafe fn i3d841357b9cedabc(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = i851c09288cf0ff52(l, lid0, live, x0, x1);
	let t1 = t0 + splat64(16u64);
	res = lda_u64(t1, live);
	return res;
}

/// `rg_read`.
pub(super) unsafe fn i3da48f1230a6f698(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: &mut R<2>, x4: &mut R<2>) -> bool {
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14] = [Z2; 10];
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = splat(24u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	x5 = lda_u32(t3, live);
	let t4 = splat(4294967295u32);
	let t5 = ceq_r(x5, t4);
	let t6: R<2> = lo(x2);
	let t7 = x0 + cat_w(t6, Z2);
	let t8 = lda_u32(t7, live);
	let t9 = splat(5u32);
	let t10 = cne_r(t8, t9);
	let t11 = t5 | t10;
	let t12 = live & !t11;
	let mut t13: R<2> = t11;
	if any(&t12) {
		let t14 = splat(12u32);
		let t15 = x2 + t14;
		let t16: R<2> = lo(t15);
		let t17 = x0 + cat_w(t16, Z2);
		let t18 = lda_u32(t17, t12);
		let t19 = splat(255u32);
		let t20 = t18 & t19;
		let t21: R<2>;
		let t22 = bits(&t12);
		if t22.count_ones() <= 2 {
			let t23 = words2(t20);
			let mut t24 = [0u32; 8];
			let mut t25 = t22;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i0ef2788898beeb2c(l, lid0, splat(u32::MAX), t23[j]);
				t24[j] = if t26 { u32::MAX } else { 0 };
			}
			t21 = regs2(t24);
		} else {
			t21 = i5b6a124eac26a4bf(l, lid0, t12, t20);
		}
		let t27 = !t21;
		t13 = bsl_r(t12, t27, t13);
	}
	let t28 = t13 & live;
	if any(&t28) {
		res = 0i32 != 0;
		return res;
	}
	let t29 = splat(32u32);
	x6 = x2 + t29;
	let t30 = splat(16u32);
	x7 = x6 + t30;
	let t31: R<2> = lo(x6);
	let t32 = x0 + cat_w(t31, Z2);
	let t33 = lda_u32(t32, live);
	let t34 = splat(2u32);
	let t35 = ceq_r(t33, t34);
	let t36 = splat(4u32);
	let t37 = x6 + t36;
	let t38: R<2> = lo(t37);
	let t39 = x0 + cat_w(t38, Z2);
	let t40 = lda_u32(t39, live);
	let t41 = splat(255u32);
	let t42 = t40 & t41;
	let t43 = ceq_r(t42, x5);
	x8 = t35 & t43;
	let t44: R<2> = lo(x7);
	let t45 = x0 + cat_w(t44, Z2);
	let t46 = lda_u32(t45, live);
	let t47 = ceq_r(t46, t34);
	let t48 = x7 + t36;
	let t49: R<2> = lo(t48);
	let t50 = x0 + cat_w(t49, Z2);
	let t51 = lda_u32(t50, live);
	let t52 = t51 & t41;
	let t53 = ceq_r(t52, x5);
	x9 = t47 & t53;
	let t54: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x8[r])));
	let t55: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x9[r])));
	let t56 = ceq_r(t54, t55);
	let t57 = t56 & live;
	if any(&t57) {
		res = 0i32 != 0;
		return res;
	}
	let mut t58 = Z2;
	let t59 = live & x8;
	let t60 = live & !x8;
	{
		t58 = bsl_r(t59, x6, t58);
	}
	{
		t58 = bsl_r(t60, x7, t58);
	}
	x10 = t58;
	let mut t61 = Z2;
	let t62 = live & x8;
	let t63 = live & !x8;
	{
		t61 = bsl_r(t62, x7, t61);
	}
	{
		t61 = bsl_r(t63, x6, t61);
	}
	x11 = t61;
	let t64: R<2> = lo(x11);
	let t65 = x0 + cat_w(t64, Z2);
	x12 = lda_u32(t65, live);
	let t66 = ceq_r(x12, t36);
	let t67 = ceq_r(x12, t9);
	let t68 = t66 | t67;
	let t69 = ceq_r(x12, t34);
	let t70 = x11 + t36;
	let t71: R<2> = lo(t70);
	let t72 = x0 + cat_w(t71, Z2);
	let t73 = lda_u32(t72, live);
	let t74 = t73 & t41;
	let t75 = cne_r(t74, x5);
	let t76 = t69 & t75;
	x13 = t68 | t76;
	let t77 = x10 + t36;
	let t78: R<2> = lo(t77);
	let t79 = x0 + cat_w(t78, Z2);
	let t80 = lda_u32(t79, live);
	let t81: R<2> = R(core::array::from_fn(|r| vshlq_u32(t80[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	x14 = t81 & t41;
	let t82 = !x13;
	let t83 = splat(8u32);
	let t84 = x1 + t83;
	let t85: R<2> = lo(t84);
	let t86 = x0 + cat_w(t85, Z2);
	let t87 = lda_u32(t86, live);
	let t88 = cge_r(x14, t87);
	let t89 = t82 | t88;
	let t90 = t89 & live;
	if any(&t90) {
		res = 0i32 != 0;
		return res;
	}
	let t91 = t36 * x14;
	let t92 = t83 + t91;
	let t93 = t36 * t92;
	let t94 = x1 + t93;
	let t95: R<2> = lo(t94);
	let t96 = x0 + cat_w(t95, Z2);
	let t97 = lda_u32(t96, live);
	let t98 = splat(1u32);
	let t99 = cne_r(t97, t98);
	let t100 = splat(28u32);
	let t101 = x1 + t100;
	let t102: R<2> = lo(t101);
	let t103 = x0 + cat_w(t102, Z2);
	let t104 = lda_u32(t103, live);
	let t105: R<2> = R(core::array::from_fn(|r| vshlq_u32(t104[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(x14[r], vdupq_n_u32(31)))))));
	let t106 = t105 & t98;
	let t107 = Z2;
	let t108 = cne_r(t106, t107);
	let t109 = t99 | t108;
	let t110 = t109 & live;
	if any(&t110) {
		res = 0i32 != 0;
		return res;
	}
	let mut t111 = Z2;
	let t112 = live & x8;
	let t113 = live & !x8;
	{
		t111 = bsl_r(t112, t107, t111);
	}
	{
		t111 = bsl_r(t113, t98, t111);
	}
	(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(live, t111, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
	(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = bsl_r(live, x14, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
	res = 1i32 != 0;
	return res;
}

/// `probe_outside`.
pub(super) unsafe fn i3e0103b4f7f30eb7(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(184u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(4294967295u32);
	let t3 = ceq_r(t1, t2);
	let t4 = live & t3;
	{
		let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = x0 + splat64(184u64);
		let t7 = lda_u32(t6, live);
		x3 = i28cd41d04e698da9(l, lid0, live, x1b, x1i, x2, t7);
		let t8 = x0 + splat64(192u64);
		let t9 = lda_u64(t8, live);
		let t10 = lt64s(x3, t9);
		let t11 = x0 + splat64(200u64);
		let t12 = lda_u64(t11, live);
		let t13 = lt64s(t12, x3);
		let t14 = t10 | t13;
		res = bsl_r(live, t14, res);
		live = live & !live;
	}
	res
}

/// `text_hex`.
pub(super) unsafe fn i3e28a35b8784092f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, mut x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = clt_r(x1, x2);
	let t1: R<2> = lo(x1);
	let t2 = x0 + cat_w(t1, Z2);
	let t3 = lda_u8(t2, live);
	let t4 = splat(43i32 as u32);
	let t5 = ceq_r(t3, t4);
	let t6 = t0 & t5;
	let t7 = live & t6;
	{
		let t8 = x1;
		x1 = x1 - t7;
	}
	let t9 = ceq_r(x1, x2);
	let t10 = live & t9;
	{
		let t11 = splat(4294967295u32);
		res = bsl_r(t10, t11, res);
		live = live & !t10;
	}
	if any(&live) {
		x3 = splat64(0u64);
		let mut t12 = live;
		loop {
			let t13 = clt_r(x1, x2);
			t12 = t12 & t13;
			if !any(&t12) { break; }
			let t14: R<2> = lo(x1);
			let t15 = x0 + cat_w(t14, Z2);
			x4 = lda_u8(t15, t12);
			let t16 = splat(48u32);
			let t17 = x4 - t16;
			let t18 = splat(10u32);
			let t19 = clt_r(t17, t18);
			let mut t20 = Z2;
			let t21 = t12 & t19;
			let t22 = t12 & !t19;
			{
				let t23 = x4 - t16;
				t20 = bsl_r(t21, t23, t20);
			}
			{
				let t24 = splat(32u32);
				let t25 = x4 | t24;
				let t26 = splat(97u32);
				let t27 = t25 - t26;
				let t28 = splat(6u32);
				let t29 = clt_r(t27, t28);
				let mut t30 = Z2;
				let t31 = t22 & t29;
				let t32 = t22 & !t29;
				{
					let t33 = x4 | t24;
					let t34 = t33 - t26;
					let t35 = t34 + t18;
					t30 = bsl_r(t31, t35, t30);
				}
				{
					let t36 = splat(16u32);
					t30 = bsl_r(t32, t36, t30);
				}
				t20 = bsl_r(t22, t30, t20);
			}
			x5 = t20;
			let t37 = splat(16u32);
			let t38 = ceq_r(x5, t37);
			let t39 = t12 & t38;
			{
				let t40 = splat(4294967295u32);
				res = bsl_r(t39, t40, res);
				live = live & !t39;
			}
			let t41 = t12 & live;
			if any(&t41) {
				let t42 = x3 * splat64(16u64);
				let t43: R<2> = lo(x5);
				let t44 = t42 + cat_w(t43, Z2);
				x3 = bsl_w(t41, t44, x3);
				let t45 = lt64(splat64(4294967295u64), x3);
				let t46 = t41 & t45;
				{
					let t47 = splat(4294967295u32);
					res = bsl_r(t46, t47, res);
					live = live & !t46;
				}
			}
			let t48 = t12 & live;
			let t49 = splat(1u32);
			let t50 = x1 + t49;
			let t51 = x1;
			x1 = t50;
			t12 = t12 & live;
		}
		if any(&live) {
			let t52: R<2> = lo(x3);
			res = bsl_r(live, t52, res);
			live = live & !live;
		}
	}
	res
}

/// `text_ok`.
pub(super) unsafe fn i3e3c10c3adce7187(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> R<2> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let [mut x1, mut x2, mut x3] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x1 = splat(a0);
	let mut t0 = live;
	loop {
		let t1 = idfd99ab8a85b85a5(l, lid0, t0, x0, &mut x1, &mut x2);
		x3 = t1;
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		t0 = t0 & t3;
		if !any(&t0) { break; }
		let t4 = splat(4294967295u32);
		let t5 = ceq_r(x3, t4);
		let t6 = t0 & t5;
		{
			let t7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t6, t7, res);
			live = live & !t6;
		}
		t0 = t0 & live;
	}
	if any(&live) {
		let t8 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t8, res);
		live = live & !live;
	}
	res
}

/// `consolidate_pscan_inner`.
pub(super) unsafe fn i3e435310a91e2ea2(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = idd32b09375fe1f49(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i8011cc25480912c7(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t17.as_ptr());
	let t20 = i7f6576c8cc8f6078(l, lid0, splat(u32::MAX), t18, t15.as_ptr(), t19);
	ic988f166beb94338(l, lid0, t17.as_ptr(), x17, x9, x10, arg8, arg5);
	ie6dc338a1aad12d7(l, lid0, t17.as_ptr(), t20.as_ptr(), x9, x10, arg8_x7);
}

/// `enc_pick`.
pub(super) unsafe fn i3e465b6921b1ab87(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> [u8; 64] {
    let a0: bool = (x0.wrapping_add(88usize) as *const bool).read_unaligned();
    let a1: u32 = (x0.wrapping_add(84usize) as *const u32).read_unaligned();
    let a2: i64 = (x0 as *const i64).read_unaligned();
    let a3: u64 = (x0.wrapping_add(200usize) as *const u64).read_unaligned();
    let a4: u64 = (x0.wrapping_add(208usize) as *const u64).read_unaligned();
    let a5: u64 = (x0.wrapping_add(216usize) as *const u64).read_unaligned();
    let a6: u64 = (x0.wrapping_add(224usize) as *const u64).read_unaligned();
    let a7: u64 = (x0.wrapping_add(192usize) as *const u64).read_unaligned();
    let a8: u64 = (x0.wrapping_add(232usize) as *const u64).read_unaligned();
    let a9: u64 = (x0.wrapping_add(240usize) as *const u64).read_unaligned();
    let a10: u32 = (x0.wrapping_add(168usize) as *const u32).read_unaligned();
    let a11: u32 = (x0.wrapping_add(172usize) as *const u32).read_unaligned();
    let a12: u32 = (x0.wrapping_add(160usize) as *const u32).read_unaligned();
    let a13: u32 = (x0.wrapping_add(164usize) as *const u32).read_unaligned();
    let a14: u32 = (x0.wrapping_add(80usize) as *const u32).read_unaligned();
    let a15: u32 = (x0.wrapping_add(176usize) as *const u32).read_unaligned();
    let a16: i64 = (x0.wrapping_add(24usize) as *const i64).read_unaligned();
    let a17: i64 = (x0.wrapping_add(32usize) as *const i64).read_unaligned();
    let a18: i64 = (x0.wrapping_add(184usize) as *const i64).read_unaligned();
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut x4: u64 = 0;
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut x1_8: u32 = 0;
	let mut x1_12: u32 = 0;
	let mut x1_16: u32 = 0;
	let mut x1_20: u32 = 0;
	let mut x1_24: i64 = 0;
	let mut x1_32: i64 = 0;
	let mut x1_40: i64 = 0;
	let mut x1_48: u64 = 0;
	let mut x1_56: u64 = 0;
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	if !any(&live) { return res; }
	if a0 {
		res = (x0.wrapping_add(96usize) as *const [u8; 64]).read_unaligned();
		return res;
	}
	let t0 = i1c37e5db077bc1a4(l, lid0, live, a1, a2);
	x1_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x1_4 = (t0.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	x1_8 = (t0.as_ptr().wrapping_add(8) as *const u32).read_unaligned();
	x1_12 = (t0.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
	x1_16 = (t0.as_ptr().wrapping_add(16) as *const u32).read_unaligned();
	x1_20 = (t0.as_ptr().wrapping_add(20) as *const u32).read_unaligned();
	x1_24 = (t0.as_ptr().wrapping_add(24) as *const i64).read_unaligned();
	x1_32 = (t0.as_ptr().wrapping_add(32) as *const i64).read_unaligned();
	x1_40 = (t0.as_ptr().wrapping_add(40) as *const i64).read_unaligned();
	x1_48 = (t0.as_ptr().wrapping_add(48) as *const u64).read_unaligned();
	x1_56 = (t0.as_ptr().wrapping_add(56) as *const u64).read_unaligned();
	x2 = a3.wrapping_add(a4);
	x3 = a5.wrapping_add(a6);
	x4 = a7;
	let t1: u64;
	if ((x2) < (x4)) {
		t1 = x2;
	} else {
		t1 = x4;
	}
	x4 = t1;
	let t2: u64;
	if ((a8) < (x4)) {
		t2 = a8;
	} else {
		t2 = x4;
	}
	x4 = t2;
	let mut t3: bool = a9 == x3;
	if t3 {
		t3 = a9 < x4;
	}
	if t3 {
		x1_0 = 4u32;
		x1_4 = a10;
		x1_8 = a11;
		x1_12 = a1.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32);
		x1_48 = a5;
		x1_56 = a6;
		let mut t4 = [0u8; 64];
		(t4.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
		(t4.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
		(t4.as_mut_ptr().add(8) as *mut u32).write_unaligned(x1_8);
		(t4.as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12);
		(t4.as_mut_ptr().add(16) as *mut u32).write_unaligned(x1_16);
		(t4.as_mut_ptr().add(20) as *mut u32).write_unaligned(x1_20);
		(t4.as_mut_ptr().add(24) as *mut i64).write_unaligned(x1_24);
		(t4.as_mut_ptr().add(32) as *mut i64).write_unaligned(x1_32);
		(t4.as_mut_ptr().add(40) as *mut i64).write_unaligned(x1_40);
		(t4.as_mut_ptr().add(48) as *mut u64).write_unaligned(x1_48);
		(t4.as_mut_ptr().add(56) as *mut u64).write_unaligned(x1_56);
		res = (t4.as_ptr() as *const [u8; 64]).read_unaligned();
		return res;
	}
	if ((a9) == (x2)) {
		x1_0 = 2u32;
		x1_4 = a12;
		x1_8 = a13;
		x1_12 = a14;
		x1_48 = a3;
		x1_56 = a4;
		let mut t5 = [0u8; 64];
		(t5.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
		(t5.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
		(t5.as_mut_ptr().add(8) as *mut u32).write_unaligned(x1_8);
		(t5.as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12);
		(t5.as_mut_ptr().add(16) as *mut u32).write_unaligned(x1_16);
		(t5.as_mut_ptr().add(20) as *mut u32).write_unaligned(x1_20);
		(t5.as_mut_ptr().add(24) as *mut i64).write_unaligned(x1_24);
		(t5.as_mut_ptr().add(32) as *mut i64).write_unaligned(x1_32);
		(t5.as_mut_ptr().add(40) as *mut i64).write_unaligned(x1_40);
		(t5.as_mut_ptr().add(48) as *mut u64).write_unaligned(x1_48);
		(t5.as_mut_ptr().add(56) as *mut u64).write_unaligned(x1_56);
		res = (t5.as_ptr() as *const [u8; 64]).read_unaligned();
		return res;
	}
	let mut t6: bool = a9 == a8;
	if t6 {
		t6 = a8 < a7;
	}
	if t6 {
		x1_0 = 3u32;
		x1_4 = a15;
		x1_24 = a16;
		x1_32 = a17;
		x1_40 = a18;
		x1_48 = a8;
		let mut t7 = [0u8; 64];
		(t7.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
		(t7.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
		(t7.as_mut_ptr().add(8) as *mut u32).write_unaligned(x1_8);
		(t7.as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12);
		(t7.as_mut_ptr().add(16) as *mut u32).write_unaligned(x1_16);
		(t7.as_mut_ptr().add(20) as *mut u32).write_unaligned(x1_20);
		(t7.as_mut_ptr().add(24) as *mut i64).write_unaligned(x1_24);
		(t7.as_mut_ptr().add(32) as *mut i64).write_unaligned(x1_32);
		(t7.as_mut_ptr().add(40) as *mut i64).write_unaligned(x1_40);
		(t7.as_mut_ptr().add(48) as *mut u64).write_unaligned(x1_48);
		(t7.as_mut_ptr().add(56) as *mut u64).write_unaligned(x1_56);
		res = (t7.as_ptr() as *const [u8; 64]).read_unaligned();
		return res;
	}
	x1_0 = 1u32;
	x1_4 = a12;
	x1_48 = a7;
	let mut t8 = [0u8; 64];
	(t8.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t8.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	(t8.as_mut_ptr().add(8) as *mut u32).write_unaligned(x1_8);
	(t8.as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12);
	(t8.as_mut_ptr().add(16) as *mut u32).write_unaligned(x1_16);
	(t8.as_mut_ptr().add(20) as *mut u32).write_unaligned(x1_20);
	(t8.as_mut_ptr().add(24) as *mut i64).write_unaligned(x1_24);
	(t8.as_mut_ptr().add(32) as *mut i64).write_unaligned(x1_32);
	(t8.as_mut_ptr().add(40) as *mut i64).write_unaligned(x1_40);
	(t8.as_mut_ptr().add(48) as *mut u64).write_unaligned(x1_48);
	(t8.as_mut_ptr().add(56) as *mut u64).write_unaligned(x1_56);
	res = (t8.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `po_line_of`.
pub(super) unsafe fn i3e5d20ebe3d02d08(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: R<2>, x5: R<2>) -> [[u8; 128]; 8] {
	let mut x6 = [[0u8; 128]; 8];
	let mut live = k;
	let mut res: [[u8; 128]; 8] = [[0u8; 128]; 8];
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = iota(0u32);
	let t2 = words2(t1);
	stj_u64(live, t0, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 128));
	let t3 = splat64(x2 as usize as u64);
	let t4 = words2(t1);
	stj_u64(live, t3, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t4[j] as usize * 128));
	let t5 = splat64(x3 as usize as u64);
	let t6 = words2(t1);
	stj_u64(live, t5, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t6[j] as usize * 128));
	let t7 = ix_on(live, x5);
	let t8 = ld_u32(x1 as *const u8, t7, 1);
	let t9 = sx64(t8);
	let t10 = words2(t1);
	stj_u64(live, t9, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t10[j] as usize * 128));
	let t11 = splat(4u32);
	let t12 = x5 + t11;
	let t13 = ix_on(live, t12);
	let t14 = ld_u32(x1 as *const u8, t13, 1);
	let t15 = sx64(t14);
	let t16 = words2(t1);
	stj_u64(live, t15, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t16[j] as usize * 128));
	let t17 = splat(20u32);
	let t18 = x5 + t17;
	let t19 = ix_on(live, t18);
	let t20 = ld_u32(x1 as *const u8, t19, 1);
	let t21 = splat(2u32);
	let t22 = ceq_r(t20, t21);
	let mut t23 = Z2;
	let t24 = live & t22;
	let t25 = live & !t22;
	{
		let t26 = splat(1u32);
		t23 = bsl_r(t24, t26, t23);
	}
	{
		let t27 = Z2;
		t23 = bsl_r(t25, t27, t23);
	}
	let t28 = words2(t1);
	stj_u32(live, t23, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t28[j] as usize * 128));
	let t29 = splat(1704u32);
	let t30 = t29 * x4;
	let t31 = splat(336u32);
	let t32 = t31 + t30;
	let t33 = words2(t1);
	stj_u32(live, t32, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t33[j] as usize * 128));
	let t34 = words2(t1);
	stj_u32(live, x5, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t34[j] as usize * 128));
	let t35 = splat(36u32);
	let t36 = x5 + t35;
	let t37 = ix_on(live, t36);
	let t38 = ld_u32(x1 as *const u8, t37, 1);
	let t39 = splat(40u32);
	let t40 = x5 + t39;
	let t41 = ix_on(live, t40);
	let t42 = ld_u32(x1 as *const u8, t41, 1);
	let t43: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<7>(t1[r])));
	let t44: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<25>(t1[r])));
	let t45 = cat_w(t43, t44);
	let t46 = splat64((x6.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as usize as u64) + t45;
	let t47 = cat_w(lo(t46), hi(t46));
	let t48 = id9aed9c14c9db3ca(l, lid0, live, x0, x1, t38, t42, t47);
	let mut t49 = Z2;
	let t50 = live & t48;
	let t51 = live & !t48;
	{
		let t52 = splat(1u32);
		t49 = bsl_r(t50, t52, t49);
	}
	{
		let t53 = Z2;
		t49 = bsl_r(t51, t53, t49);
	}
	let t54 = words2(t1);
	stj_u32(live, t49, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t54[j] as usize * 128));
	let t55 = ix_on(live, t1);
	let t56 = ld_u32((x6.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t55, 128);
	let t57 = Z2;
	let t58 = cne_r(t56, t57);
	let mut t59 = Z2;
	let t60 = live & t58;
	let t61 = live & !t58;
	if any(&t60) {
		let t62 = ix_on(t60, t1);
		let t63 = ld_u32((x6.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize).wrapping_add(48u64 as usize) as *const u8, t62, 128);
		t59 = bsl_r(t60, t63, t59);
	}
	{
		t59 = bsl_r(t61, t57, t59);
	}
	let t64 = words2(t1);
	stj_u32(live, t59, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t64[j] as usize * 128));
	let t65 = ix_on(live, t1);
	let t66 = ld_u32((x6.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t65, 128);
	let t67 = cne_r(t66, t57);
	let mut t68 = Z4;
	let t69 = live & t67;
	let t70 = live & !t67;
	if any(&t69) {
		let t71: R<4>;
		let t72 = bits(&t69);
		if t72.count_ones() <= 2 {
			let mut t73 = [0u32; 16];
			let mut t74 = t72;
			while t74 != 0 {
				let j = t74.trailing_zeros() as usize;
				t74 &= t74 - 1;
				let t75: *const u8 = ((x6.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128));
				let t76 = ide2c36c4db0d1a54(l, lid0, x1, t75);
				let t77: u64 = t76 as u64;
				t73[j] = t77 as u32;
				t73[8 + j] = (t77 >> 32) as u32;
			}
			t71 = regs4(t73);
		} else {
			t71 = i30e8ca3a6bda87ab(l, lid0, t69, x1, (x6.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize), 0u32);
		}
		t68 = bsl_w(t69, t71, t68);
	}
	{
		let t78 = splat64(0i64 as u64);
		t68 = bsl_w(t70, t78, t68);
	}
	let t79 = words2(t1);
	stj_u64(live, t68, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t79[j] as usize * 128));
	for j in 0..8 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128)) as *const [u8; 128]).read_unaligned(); } }
	return res;
}

/// `wv_held_before`.
#[inline]
pub(super) unsafe fn i3e6373a40b3ddb4a(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<2>, x4: R<2>, x5: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(x1 as usize as u64);
	let t1 = iac98e9ce7091c25a(l, lid0, live, t0, x5, 2u32);
	res = i085c362a2c90aa67(l, lid0, live, arg0, x2, x3, x4, t1);
	return res;
}

/// `clif_rel_group`.
pub(super) unsafe fn i3e811829acc2f529(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u64) -> u64 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u64 = 0;
	let mut x19: u8 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
	let mut x22: u32 = 0;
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
	let mut x34: u32 = 0;
	let mut x35: u64 = 0;
	let mut x36: u64 = 0;
	let mut x37: u64 = 0;
	let mut x38: u64 = 0;
	let mut x39: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x7 = 0u32;
	x8 = 0u64;
	x4 = x1;
	x5 = x2;
	x6 = x3 as u32;
	x9 = (x0.wrapping_add((x4.wrapping_add(112u32) as u64) as usize) as *const u32).read_unaligned();
	x10 = (x9 as i32) as u32;
	x11 = x4.wrapping_add(112u32);
	x12 = x11 & (18446744073709551608u64 as u32);
	x13 = x10.wrapping_mul(8u32);
	x14 = x12.wrapping_add(x13);
	x15 = x5;
	x16 = x15.wrapping_mul(120u32);
	x7 = x14.wrapping_add(x16);
	x17 = (x0.wrapping_add((x7.wrapping_add(36u32) as u64) as usize) as *const u32).read_unaligned();
	x18 = x17 as u64;
	x19 = (x18 == 0u64) as u8;
	if ((((x19) as i32)) != (0i32)) {
		x20 = 0u64;
		x21 = x20;
		x8 = x21;
	} else {
		x22 = (x0.wrapping_add((x7.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
		x23 = x6 & x22;
		x24 = (x0.wrapping_add((x7.wrapping_add(32u32) as u64) as usize) as *const u32).read_unaligned();
		x25 = (x24 as i32) as u32;
		x26 = x7.wrapping_add(32u32);
		x27 = x26 & (18446744073709551612u64 as u32);
		x28 = x25.wrapping_mul(4u32);
		x29 = x27.wrapping_add(x28);
		let t0: u32;
		if ((2u32) < (32u32)) {
			t0 = x23.wrapping_shl(2u32 as u32);
		} else {
			t0 = 0u32;
		}
		x30 = t0;
		x31 = x29.wrapping_add(x30);
		x32 = (x0.wrapping_add((x31 as u64) as usize) as *const u32).read_unaligned();
		x33 = (x0.wrapping_add((x31.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
		x34 = x33.wrapping_sub(x32);
		x35 = x32 as u64;
		x36 = x35.wrapping_shl(32u64 as u32);
		x37 = x34 as u64;
		x38 = x36 | x37;
		x39 = x38;
		x8 = x39;
	}
	res = x8;
	return res;
}

