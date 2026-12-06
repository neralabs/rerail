//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_lower`.
pub(super) unsafe fn i8d2598ea850dfbc9(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<2>, x5: *const u8, x6: R<2>, x7: bool) -> R<2> {
	let mut x8 = [[0u8; 56]; 8];
	let mut x21: u32 = 0;
	let mut x28: u32 = 0;
	let mut x34: u32 = 0;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x41: u32 = 0;
	let mut x55: u32 = 0;
	let mut x63: u32 = 0;
	let mut x76: u32 = 0;
	let mut x84: u32 = 0;
	let [mut x11, mut x12, mut x14, mut x15, mut x19, mut x20, mut x22, mut x23, mut x24, mut x25, mut x27, mut x30, mut x31, mut x32, mut x33, mut x35, mut x36, mut x40, mut x42, mut x43, mut x48, mut x49, mut x50, mut x51, mut x52, mut x53, mut x54, mut x57, mut x58, mut x59, mut x60, mut x61, mut x62, mut x64, mut x65, mut x66, mut x67, mut x68, mut x70, mut x71, mut x72, mut x73, mut x74, mut x75, mut x78, mut x79, mut x80, mut x81, mut x82, mut x83, mut x86, mut x87, mut x88, mut x89] = [Z2; 54];
	let [mut x9, mut x10, mut x13, mut x16, mut x17, mut x18, mut x26, mut x29, mut x44, mut x45, mut x46, mut x47, mut x56, mut x69, mut x77, mut x85] = [Z4; 16];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(56))));
	let t2: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(56))));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	let t6 = i11dc131a4a7cfb35(l, lid0, live, x0, x1, x2, x3, t5);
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
		let t13 = ix_on(live, t0);
		let t14 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t13, 56);
		let t15 = Z2;
		let t16 = ceq_r(t14, t15);
		let t17 = live & t16;
		let mut t18: R<2> = t16;
		if any(&t17) {
			let t19 = ib360deddde8ce5f7(l, lid0, t17, x0, x1, x9, x10);
			t18 = bsl_r(t17, t19, t18);
		}
		x12 = t18;
		let t20: R<4>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let mut t22 = [0u32; 16];
			let mut t23 = t21;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24: *const u8 = ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
				let t25 = i2d6e256cceacb57e(l, lid0, x1, t24);
				let t26: u64 = t25 as u64;
				t22[j] = t26 as u32;
				t22[8 + j] = (t26 >> 32) as u32;
			}
			t20 = regs4(t22);
		} else {
			t20 = iefbdf98cc4056d93(l, lid0, live, x1, x8.as_mut_ptr() as *const u8, 0u32);
		}
		x13 = t20;
		x14 = ie756332fb99b4538(l, lid0, live, x0, x1, x8.as_mut_ptr() as *const u8, 0u32);
		let t27: R<2>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let mut t29 = [0u32; 8];
			let mut t30 = t28;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31: *const u8 = ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
				let t32 = i1faeeb107d76fb8c(l, lid0, x1, t31);
				t29[j] = t32;
			}
			t27 = regs2(t29);
		} else {
			t27 = i120fd7bd47484a35(l, lid0, live, x1, x8.as_mut_ptr() as *const u8, 0u32);
		}
		x15 = t27;
		let t33: R<4>;
		let t34 = bits(&live);
		if t34.count_ones() <= 2 {
			let mut t35 = [0u32; 16];
			let mut t36 = t34;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				let t37 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 26u32);
				let t38: u64 = t37 as u64;
				t35[j] = t38 as u32;
				t35[8 + j] = (t38 >> 32) as u32;
			}
			t33 = regs4(t35);
		} else {
			let t39 = i2d811dd0d40d6ed8(l, lid0, live, x1, 26u32);
			t33 = splat64(t39 as u64);
		}
		x16 = t33;
		let t40: R<4>;
		let t41 = bits(&live);
		if t41.count_ones() <= 2 {
			let mut t42 = [0u32; 16];
			let mut t43 = t41;
			while t43 != 0 {
				let j = t43.trailing_zeros() as usize;
				t43 &= t43 - 1;
				let t44 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 25u32);
				let t45: u64 = t44 as u64;
				t42[j] = t45 as u32;
				t42[8 + j] = (t45 >> 32) as u32;
			}
			t40 = regs4(t42);
		} else {
			let t46 = i2d811dd0d40d6ed8(l, lid0, live, x1, 25u32);
			t40 = splat64(t46 as u64);
		}
		x17 = t40;
		let t47: R<4>;
		let t48 = bits(&live);
		if t48.count_ones() <= 2 {
			let mut t49 = [0u32; 16];
			let mut t50 = t48;
			while t50 != 0 {
				let j = t50.trailing_zeros() as usize;
				t50 &= t50 - 1;
				let t51 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 27u32);
				let t52: u64 = t51 as u64;
				t49[j] = t52 as u32;
				t49[8 + j] = (t52 >> 32) as u32;
			}
			t47 = regs4(t49);
		} else {
			let t53 = i2d811dd0d40d6ed8(l, lid0, live, x1, 27u32);
			t47 = splat64(t53 as u64);
		}
		x18 = t47;
		let t54 = splat(4294967295u32);
		x19 = t54;
		x20 = t15;
		x21 = 0u32;
		let mut t55 = live;
		loop {
			let t56 = splat(x21);
			let t57 = clt_r(t56, x11);
			t55 = t55 & t57;
			if !any(&t55) { break; }
			let t58 = splat64(x1 as usize as u64);
			let t59 = splat(x21);
			let t60 = i105f36cc56f59e89(l, lid0, t55, x0, t58, x8.as_mut_ptr() as *const u8, 0u32, t59);
			let t61 = splat64(x1 as usize as u64);
			let t62 = if5b8ea083169c527(l, lid0, t55, x0, t61, x8.as_mut_ptr() as *const u8, 0u32, t60);
			let t63: R<2>;
			let t64 = bits(&t55);
			if t64.count_ones() <= 2 {
				let t65 = words4(t62);
				let mut t66 = [0u32; 8];
				let mut t67 = t64;
				while t67 != 0 {
					let j = t67.trailing_zeros() as usize;
					t67 &= t67 - 1;
					let t68 = icbed154f2bface7a(l, lid0, splat(u32::MAX), x1, ((t65[8 + j] as u64) << 32 | t65[j] as u64) as i64);
					t66[j] = if t68 { u32::MAX } else { 0 };
				}
				t63 = regs2(t66);
			} else {
				let t69 = splat64(x1 as usize as u64);
				t63 = i8b09ae887d7f6382(l, lid0, t55, t69, t62);
			}
			let t70 = !t63;
			let t71 = t55 & t70;
			if any(&t71) {
				let t72 = x20;
				x20 = x20 - t71;
				let t73 = ix_on(t71, t0);
				let t74 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t73, 56);
				let t75 = cgt_r(t74, t15);
				let t76 = ix_on(t71, t0);
				let t77 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t76, 56);
				let t78 = ceq_r(x20, t77);
				let t79 = t75 & t78;
				let t80 = t71 & t79;
				{
					let t81 = splat(x21);
					x19 = bsl_r(t80, t81, x19);
				}
			}
			let t82 = t55 & live;
			let t83 = x21;
			x21 = x21.wrapping_add(1u32);
		}
		let t84 = ix_on(live, t0);
		let t85 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t84, 56);
		let t86 = ceq_r(t85, t15);
		let t87 = !x12;
		let t88 = t86 & t87;
		let t89 = ix_on(live, t0);
		let t90 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t89, 56);
		let t91 = splat(1u32);
		let t92 = x20 + t91;
		let t93 = ceq_r(t90, t92);
		x22 = t88 & t93;
		let t94: R<2> = lo(x9);
		let t95 = x4 + t15;
		let t96 = words2(t95);
		stj_u32(live, t94, |j| (x1 as *mut u8).add(t96[j] as usize * 1));
		let t97: R<2> = lo(x10);
		let t98 = splat(4u32);
		let t99 = x4 + t98;
		let t100 = words2(t99);
		stj_u32(live, t97, |j| (x1 as *mut u8).add(t100[j] as usize * 1));
		let t101: R<2> = lo(x13);
		let t102 = splat(8u32);
		let t103 = x4 + t102;
		let t104 = words2(t103);
		stj_u32(live, t101, |j| (x1 as *mut u8).add(t104[j] as usize * 1));
		let t105 = i64f240ad09e85dbc(l, lid0, live, x0, x9);
		let t106 = splat(12u32);
		let t107 = x4 + t106;
		let t108 = words2(t107);
		stj_u32(live, t105, |j| (x1 as *mut u8).add(t108[j] as usize * 1));
		let t109 = splat(16u32);
		let t110 = x4 + t109;
		let t111 = words2(t110);
		stj_u32(live, x19, |j| (x1 as *mut u8).add(t111[j] as usize * 1));
		let t112 = ix_on(live, t0);
		let t113 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t112, 56);
		let t114 = ceq_r(t113, t91);
		let mut t115 = Z2;
		let t116 = live & t114;
		let t117 = live & !t114;
		{
			let t118 = splat(3u32);
			t115 = bsl_r(t116, t118, t115);
		}
		if any(&t117) {
			let t119 = ix_on(t117, t0);
			let t120 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t119, 56);
			let t121 = splat(2u32);
			let t122 = ceq_r(t120, t121);
			let mut t123 = Z2;
			let t124 = t117 & t122;
			let t125 = t117 & !t122;
			{
				t123 = bsl_r(t124, t98, t123);
			}
			{
				let mut t126 = Z2;
				let t127 = t125 & x12;
				let t128 = t125 & !x12;
				{
					t126 = bsl_r(t127, t15, t126);
				}
				{
					let mut t129 = Z2;
					let t130 = t128 & x22;
					let t131 = t128 & !x22;
					{
						t129 = bsl_r(t130, t121, t129);
					}
					{
						t129 = bsl_r(t131, t91, t129);
					}
					t126 = bsl_r(t128, t129, t126);
				}
				t123 = bsl_r(t125, t126, t123);
			}
			t115 = bsl_r(t117, t123, t115);
		}
		let t132 = splat(20u32);
		let t133 = x4 + t132;
		let t134 = words2(t133);
		stj_u32(live, t115, |j| (x1 as *mut u8).add(t134[j] as usize * 1));
		let mut t135 = Z2;
		let t136 = live & x22;
		let t137 = live & !x22;
		{
			t135 = bsl_r(t136, t91, t135);
		}
		{
			t135 = bsl_r(t137, t15, t135);
		}
		let t138 = x11 + t135;
		let t139 = splat(24u32);
		let t140 = x4 + t139;
		let t141 = words2(t140);
		stj_u32(live, t138, |j| (x1 as *mut u8).add(t141[j] as usize * 1));
		let t142 = splat(28u32);
		let t143 = x4 + t142;
		let t144 = words2(t143);
		stj_u32(live, t15, |j| (x1 as *mut u8).add(t144[j] as usize * 1));
		let t145 = splat(32u32);
		let t146 = x4 + t145;
		let t147 = words2(t146);
		stj_u32(live, x14, |j| (x1 as *mut u8).add(t147[j] as usize * 1));
		let t148 = splat(36u32);
		let t149 = x4 + t148;
		let t150 = words2(t149);
		stj_u32(live, x2, |j| (x1 as *mut u8).add(t150[j] as usize * 1));
		let t151 = splat(40u32);
		let t152 = x4 + t151;
		let t153 = words2(t152);
		stj_u32(live, x3, |j| (x1 as *mut u8).add(t153[j] as usize * 1));
		let t154 = splat(44u32);
		let t155 = x4 + t154;
		let t156 = words2(t155);
		stj_u32(live, t15, |j| (x1 as *mut u8).add(t156[j] as usize * 1));
		x23 = t106;
		x24 = t15;
		x25 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x26 = splat64(0u64);
		let t157 = live & x22;
		if any(&t157) {
			let t158 = t98 * x23;
			let t159 = x4 + t158;
			let t160 = splat(7u32);
			let t161 = words2(t159);
			stj_u32(t157, t160, |j| (x1 as *mut u8).add(t161[j] as usize * 1));
			let t162: R<2> = lo(x13);
			let t163 = x23 + t91;
			let t164 = t98 * t163;
			let t165 = x4 + t164;
			let t166 = words2(t165);
			stj_u32(t157, t162, |j| (x1 as *mut u8).add(t166[j] as usize * 1));
			let t167 = splat(2u32);
			let t168 = x23 + t167;
			let t169 = t98 * t168;
			let t170 = x4 + t169;
			let t171 = words2(t170);
			stj_u32(t157, x14, |j| (x1 as *mut u8).add(t171[j] as usize * 1));
			let t172 = splat(3u32);
			let t173 = x23 + t172;
			let t174 = t98 * t173;
			let t175 = x4 + t174;
			let t176 = splat(511u32);
			let t177 = words2(t175);
			stj_u32(t157, t176, |j| (x1 as *mut u8).add(t177[j] as usize * 1));
			let t178 = x23 + t98;
			let t179 = t98 * t178;
			let t180 = x4 + t179;
			let t181 = words2(t180);
			stj_u32(t157, t54, |j| (x1 as *mut u8).add(t181[j] as usize * 1));
			let t182 = splat(5u32);
			let t183 = x23 + t182;
			let t184 = t98 * t183;
			let t185 = x4 + t184;
			let t186 = words2(t185);
			stj_u32(t157, t54, |j| (x1 as *mut u8).add(t186[j] as usize * 1));
			let t187 = splat(6u32);
			let t188 = x23 + t187;
			let t189 = t98 * t188;
			let t190 = x4 + t189;
			let t191 = words2(t190);
			stj_u32(t157, t15, |j| (x1 as *mut u8).add(t191[j] as usize * 1));
			x27 = t15;
			x28 = 0u32;
			let mut t192 = t157;
			loop {
				let t193 = splat(x28);
				let t194 = clt_r(t193, x14);
				t192 = t192 & t194;
				if !any(&t192) { break; }
				let t195 = x8.as_mut_ptr() as *const u8;
				x30 = ifb258d5b1b3d8a49(l, lid0, t192, x0, x1, t195, 0u32, x28, &mut x29);
				x31 = t15;
				let t196 = x23 + t102;
				let t197 = splat(4u32.wrapping_mul(x28));
				x32 = t196 + t197;
				let t198 = t98 * x32;
				let t199 = x4 + t198;
				let t200 = words2(t199);
				stj_u32(t192, t15, |j| (x1 as *mut u8).add(t200[j] as usize * 1));
				let t201 = ceq_r(x30, t91);
				let t202 = t192 & t201;
				if any(&t202) {
					let t203: R<2>;
					let t204 = bits(&t202);
					if t204.count_ones() <= 2 {
						let t205 = words2(x4);
						let t206 = words2(x32);
						let t207 = words4(x29);
						let mut t208 = [0u32; 8];
						let mut t209 = t204;
						while t209 != 0 {
							let j = t209.trailing_zeros() as usize;
							t209 &= t209 - 1;
							let t210 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t205[j], t206[j], ((t207[8 + j] as u64) << 32 | t207[j] as u64) as i64);
							t208[j] = t210;
						}
						t203 = regs2(t208);
					} else {
						t203 = i54bcb1da4862f156(l, lid0, t202, x1, x4, x32, x29);
					}
					x33 = t203;
					let t211 = cne_r(x33, t54);
					let t212 = t202 & t211;
					if any(&t212) {
						x30 = bsl_r(t212, t172, x30);
						let t213 = x33 + t91;
						let t214 = t98 * t213;
						let t215 = x4 + t214;
						let t216 = ix_on(t212, t215);
						let t217 = ld_u32(x1 as *const u8, t216, 1);
						x31 = bsl_r(t212, t217, x31);
					}
					let t218 = t202 & !t211;
					{
						let t219: R<2>;
						let t220 = bits(&t218);
						if t220.count_ones() <= 2 {
							let mut t221 = [0u32; 8];
							let mut t222 = t220;
							while t222 != 0 {
								let j = t222.trailing_zeros() as usize;
								t222 &= t222 - 1;
								let t223 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 0u32, 254u32, x28);
								t221[j] = t223;
							}
							t219 = regs2(t221);
						} else {
							let t224 = i1810c14a5cd977f1(l, lid0, t218, 0u32, 254u32, x28);
							t219 = splat(t224);
						}
						x31 = bsl_r(t218, t219, x31);
					}
				}
				let t225 = t192 & !t201;
				if any(&t225) {
					let t226 = ceq_r(x30, t187);
					let t227 = t225 & t226;
					{
						res = bsl_r(t227, t187, res);
						live = live & !t227;
					}
					let t228 = t225 & !t226;
					if any(&t228) {
						let t229 = ceq_r(x30, t15);
						let t230 = t228 & t229;
						{
							res = bsl_r(t230, t102, res);
							live = live & !t230;
						}
					}
				}
				let t231 = t192 & live;
				if any(&t231) {
					let t232 = ceq_r(x30, t98);
					let t233 = ceq_r(x30, t182);
					let t234 = t232 | t233;
					let t235 = t231 & t234;
					{
						let t236 = splat(1u32.wrapping_shl(x28 as u32));
						let t237 = x27 | t236;
						x27 = bsl_r(t235, t237, x27);
					}
					let t238 = t98 * x32;
					let t239 = x4 + t238;
					let t240 = words2(t239);
					stj_u32(t231, x30, |j| (x1 as *mut u8).add(t240[j] as usize * 1));
					let t241 = x32 + t91;
					let t242 = t98 * t241;
					let t243 = x4 + t242;
					let t244 = words2(t243);
					stj_u32(t231, x31, |j| (x1 as *mut u8).add(t244[j] as usize * 1));
					let t245: R<2> = lo(x29);
					let t246 = x32 + t167;
					let t247 = t98 * t246;
					let t248 = x4 + t247;
					let t249 = words2(t248);
					stj_u32(t231, t245, |j| (x1 as *mut u8).add(t249[j] as usize * 1));
					let t250 = shr64(x29, 32u64 as u32);
					let t251: R<2> = lo(t250);
					let t252 = x32 + t172;
					let t253 = t98 * t252;
					let t254 = x4 + t253;
					let t255 = words2(t254);
					stj_u32(t231, t251, |j| (x1 as *mut u8).add(t255[j] as usize * 1));
				}
				let t256 = t192 & live;
				let t257 = x28;
				x28 = x28.wrapping_add(1u32);
				t192 = t192 & live;
			}
			let t258 = t157 & live;
			if any(&t258) {
				let t259 = x23 + t160;
				let t260 = t98 * t259;
				let t261 = x4 + t260;
				let t262 = words2(t261);
				stj_u32(t258, x27, |j| (x1 as *mut u8).add(t262[j] as usize * 1));
				let t263 = t98 * x14;
				let t264 = t102 + t263;
				let t265 = x23 + t264;
				x23 = bsl_r(t258, t265, x23);
				x24 = bsl_r(t258, t91, x24);
				let t266 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x25 = bsl_r(t258, t266, x25);
			}
		}
		if any(&live) {
			x34 = 0u32;
			let mut t267 = live;
			loop {
				let t268 = splat(x34);
				let t269 = clt_r(t268, x11);
				t267 = t267 & t269;
				if !any(&t267) { break; }
				let mut t270 = Z2;
				x35 = t54;
				let t271 = cne_r(x19, t54);
				let t272: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x34 == 0u32 { u32::MAX } else { 0 }), t271[r])));
				let t273 = t267 & t272;
				{
					x35 = bsl_r(t273, x19, x35);
				}
				let t274 = t267 & !t272;
				if any(&t274) {
					let t275 = cne_r(x19, t54);
					let t276: R<2> = R(core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if x34 > 0u32 { u32::MAX } else { 0 }), t275[r])));
					x36 = t276 | x22;
					x37 = 0u32;
					let mut t277 = t274;
					loop {
						let t278 = splat(x37);
						let t279 = clt_r(t278, x11);
						let t280 = ceq_r(x35, t54);
						let t281 = t279 & t280;
						let t282 = t281 & x36;
						t277 = t277 & t282;
						if !any(&t277) { break; }
						let t283 = shr64(x26, (x37 as u64) as u32);
						let t284 = lo(t283) & t91;
						let t285 = eq64(cat_w(t284, Z2), splat64(0u64));
						let t286 = t277 & t285;
						let mut t287: R<2> = t285;
						if any(&t286) {
							let t288 = i38affe890b6ef675(l, lid0, t286, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x4, x23, x37, x12, x22, x13);
							t287 = bsl_r(t286, t288, t287);
						}
						let t289 = t277 & t287;
						{
							let t290 = splat(x37);
							x35 = bsl_r(t289, t290, x35);
						}
						let t291 = t277 & live;
						let t292 = x37;
						x37 = x37.wrapping_add(1u32);
					}
					let t293 = ceq_r(x35, t54);
					let t294 = t274 & t293;
					if any(&t294) {
						x38 = 0u32;
						let mut t295 = t294;
						loop {
							let t296 = splat(x38);
							let t297 = clt_r(t296, x11);
							let t298 = ceq_r(x35, t54);
							let t299 = t297 & t298;
							t295 = t295 & t299;
							if !any(&t295) { break; }
							let t300 = shr64(x26, (x38 as u64) as u32);
							let t301 = lo(t300) & t91;
							let t302 = eq64(cat_w(t301, Z2), splat64(0u64));
							let t303 = t295 & t302;
							let mut t304: R<2> = t302;
							if any(&t303) {
								let t305 = splat(x38);
								let t306 = id25178ebb21e54da(l, lid0, t303, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, t305, x26, x4, x23);
								let t307 = !t306;
								t304 = bsl_r(t303, t307, t304);
							}
							let t308 = t295 & t304;
							{
								let t309 = splat(x38);
								x35 = bsl_r(t308, t309, x35);
							}
							let t310 = t295 & live;
							let t311 = x38;
							x38 = x38.wrapping_add(1u32);
						}
						x39 = 0u32;
						let mut t312 = t294;
						loop {
							let t313 = bits(&t312);
							if t313.count_ones() <= 2 {
								let mut t314 = t313;
								while t314 != 0 {
									let j = t314.trailing_zeros() as usize;
									t314 &= t314 - 1;
									let t315 = words2(x11);
									let mut x11_j: u32 = t315[j];
									let t316 = words4(x26);
									let mut x26_j: u64 = (t316[8 + j] as u64) << 32 | t316[j] as u64;
									let t317 = words2(x35);
									let mut x35_j: u32 = t317[j];
									let mut x39_j: u32 = x39;
									loop {
										let mut t318: bool = x39_j < x11_j;
										if t318 {
											t318 = x35_j == 4294967295u32;
										}
										if !t318 { break; }
										if (((((x26_j).wrapping_shr((((x39_j) as u64)) as u32)) & (1u64))) == (0u64)) {
											x35_j = x39_j;
										}
										let t319 = x39_j;
										x39_j = x39_j.wrapping_add(1u32);
									}
									let mut t320 = words2(x35);
									t320[j] = x35_j as u32;
									x35 = regs2(t320);
								}
								break;
							}
							let t321 = splat(x39);
							let t322 = clt_r(t321, x11);
							let t323 = ceq_r(x35, t54);
							let t324 = t322 & t323;
							t312 = t312 & t324;
							if !any(&t312) { break; }
							let t325 = shr64(x26, (x39 as u64) as u32);
							let t326 = lo(t325) & t91;
							let t327 = eq64(cat_w(t326, Z2), splat64(0u64));
							let t328 = t312 & t327;
							{
								let t329 = splat(x39);
								x35 = bsl_r(t328, t329, x35);
							}
							let t330 = t312 & live;
							let t331 = x39;
							x39 = x39.wrapping_add(1u32);
						}
						let mut t332 = splat(if x7 { u32::MAX } else { 0 });
						if (x7) {
							t332 = i9726bd7bc4a04782(l, lid0, t294, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x35);
						}
						let t333 = t294 & t332;
						if any(&t333) {
							x40 = t54;
							x41 = 0u32;
							let mut t334 = t333;
							loop {
								let t335 = ceq_r(x40, t54);
								let t336: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x41 < 64u32 { u32::MAX } else { 0 }), t335[r])));
								t334 = t334 & t336;
								if !any(&t334) { break; }
								let t337 = splat(x41);
								let t338 = x6 + t337;
								let t339 = ix_on(t334, t338);
								x42 = ld_u8(x5 as *const u8, t339, 1);
								let t340 = clt_r(x42, x11);
								let t341: R<2> = lo(x42);
								let t342 = shrv64(x26, t341);
								let t343 = lo(t342) & t91;
								let t344 = eq64(cat_w(t343, Z2), splat64(0u64));
								let t345 = t340 & t344;
								let t346 = t334 & t345;
								let mut t347: R<2> = t345;
								if any(&t346) {
									let t348 = i9726bd7bc4a04782(l, lid0, t346, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x42);
									t347 = bsl_r(t346, t348, t347);
								}
								let t349 = t334 & t347;
								let mut t350: R<2> = t347;
								if any(&t349) {
									let t351 = id25178ebb21e54da(l, lid0, t349, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x42, x26, x4, x23);
									let t352 = !t351;
									t350 = bsl_r(t349, t352, t350);
								}
								let t353 = t334 & t350;
								{
									x40 = bsl_r(t353, x42, x40);
								}
								let t354 = t334 & live;
								let t355 = x41;
								x41 = x41.wrapping_add(1u32);
							}
							let t356 = cne_r(x40, t54);
							let t357 = t333 & t356;
							{
								x35 = bsl_r(t357, x40, x35);
							}
						}
					}
				}
				let t358: R<2> = lo(x35);
				let t359 = shlv64(splat64(1u64), t358);
				let t360 = x26 | t359;
				x26 = bsl_w(t267, t360, x26);
				let t361 = splat64(x1 as usize as u64);
				x43 = i105f36cc56f59e89(l, lid0, t267, x0, t361, x8.as_mut_ptr() as *const u8, 0u32, x35);
				let t362 = splat64(x1 as usize as u64);
				let t363 = x8.as_mut_ptr() as *const u8;
				ia60fcf037ffa9099(l, lid0, t267, x0, t362, t363, 0u32, x43, &mut x44, &mut x45);
				let t364 = splat64(x1 as usize as u64);
				x46 = if5b8ea083169c527(l, lid0, t267, x0, t364, x8.as_mut_ptr() as *const u8, 0u32, x43);
				let t365 = splat64(x1 as usize as u64);
				x47 = i70eef726af2808da(l, lid0, t267, x0, t365, x8.as_mut_ptr() as *const u8, 0u32, x43);
				let t366 = splat64(x1 as usize as u64);
				x48 = ia4a9bd3923c9bf4c(l, lid0, t267, x0, t366, x8.as_mut_ptr() as *const u8, 0u32, x43);
				let t367 = eq64(x46, x18);
				let t368 = t267 & t367;
				if any(&t368) {
					x49 = x23;
					x50 = idadfd8d37cdb6fff(l, lid0, t368, x0, x1, x4, x23, x9, x10, x43, &mut x24, &mut x49);
					let t369 = cne_r(x50, t15);
					let t370 = t368 & t369;
					{
						res = bsl_r(t370, x50, res);
						live = live & !t370;
					}
					let t371: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t368[r], live[r]), t270[r])));
					if any(&t371) {
						x23 = bsl_r(t371, x49, x23);
						t270 = t270 | t371;
					}
				}
				let t372: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t267[r], live[r]), t270[r])));
				if any(&t372) {
					let t373 = cne_r(x19, t54);
					x51 = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x34 == 0u32 { u32::MAX } else { 0 }), t373[r])));
					let t374 = ceq_r(x19, t54);
					let t375 = eq64(x46, x16);
					let t376 = t374 | t375;
					let mut t377 = Z2;
					let t378 = t372 & t376;
					let t379 = t372 & !t376;
					{
						t377 = bsl_r(t378, t15, t377);
					}
					{
						let mut t380 = Z2;
						let t381 = t379 & x51;
						let t382 = t379 & !x51;
						{
							let t383 = splat(2u32);
							t380 = bsl_r(t381, t383, t380);
						}
						{
							let t384 = clt_r(x35, x19);
							let mut t385 = Z2;
							let t386 = t382 & t384;
							let t387 = t382 & !t384;
							{
								t385 = bsl_r(t386, t98, t385);
							}
							{
								let t388 = splat(3u32);
								t385 = bsl_r(t387, t388, t385);
							}
							t380 = bsl_r(t382, t385, t380);
						}
						t377 = bsl_r(t379, t380, t377);
					}
					x52 = t377;
					x53 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x54 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x55 = 0u32;
					let mut t389 = t372;
					loop {
						let t390 = splat(x55);
						let t391 = clt_r(t390, x48);
						t389 = t389 & t391;
						if !any(&t389) { break; }
						let t392 = splat64(x1 as usize as u64);
						let t393 = splat(x55);
						let t394 = x8.as_mut_ptr() as *const u8;
						x57 = ie59f55a0689a4924(l, lid0, t389, x0, t392, t394, 0u32, x43, t393, &mut x56);
						let t395 = ceq_r(x57, t15);
						let t396 = t389 & t395;
						{
							res = bsl_r(t396, t102, res);
							live = live & !t396;
						}
						let t397 = t389 & live;
						if any(&t397) {
							let t398 = ceq_r(x57, t91);
							let t399 = t397 & t398;
							let mut t400: R<2> = t398;
							if any(&t399) {
								let t401: R<2>;
								let t402 = bits(&t399);
								if t402.count_ones() <= 2 {
									let t403 = words2(x4);
									let t404 = words2(x23);
									let t405 = words4(x56);
									let mut t406 = [0u32; 8];
									let mut t407 = t402;
									while t407 != 0 {
										let j = t407.trailing_zeros() as usize;
										t407 &= t407 - 1;
										let t408 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t403[j], t404[j], ((t405[8 + j] as u64) << 32 | t405[j] as u64) as i64);
										t406[j] = t408;
									}
									t401 = regs2(t406);
								} else {
									t401 = i54bcb1da4862f156(l, lid0, t399, x1, x4, x23, x56);
								}
								let t409 = ceq_r(t401, t54);
								t400 = bsl_r(t399, t409, t400);
							}
							let t410 = t397 & t400;
							{
								let t411 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x53 = bsl_r(t410, t411, x53);
							}
							let t412 = splat(6u32);
							let t413 = ceq_r(x57, t412);
							let t414 = t397 & t413;
							{
								let t415 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x54 = bsl_r(t414, t415, x54);
							}
						}
						let t416 = t389 & live;
						let t417 = x55;
						x55 = x55.wrapping_add(1u32);
						t389 = t389 & live;
					}
					let t418: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t372[r], live[r]), t270[r])));
					if any(&t418) {
						let t419 = eq64(x46, x16);
						let mut t420 = Z2;
						let t421 = t418 & t419;
						let t422 = t418 & !t419;
						{
							t420 = bsl_r(t421, t54, t420);
						}
						if any(&t422) {
							let t423: R<2>;
							let t424 = bits(&t422);
							if t424.count_ones() <= 2 {
								let t425 = words4(x47);
								let t426 = words2(x48);
								let mut t427 = [0u32; 8];
								let mut t428 = t424;
								while t428 != 0 {
									let j = t428.trailing_zeros() as usize;
									t428 &= t428 - 1;
									let t429 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), x1, ((t425[8 + j] as u64) << 32 | t425[j] as u64) as i64, t426[j]);
									t427[j] = t429;
								}
								t423 = regs2(t427);
							} else {
								let t430 = splat64(x1 as usize as u64);
								t423 = iec951196566f6949(l, lid0, t422, t430, x47, x48);
							}
							t420 = bsl_r(t422, t423, t420);
						}
						x58 = t420;
						x61 = t15;
						let t431 = eq64(x46, x16);
						let t432 = t418 & t431;
						if any(&t432) {
							x62 = t54;
							x63 = 0u32;
							let mut t433 = t432;
							loop {
								let t434 = ceq_r(x62, t54);
								let t435: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x63 < 6u32 { u32::MAX } else { 0 }), t434[r])));
								t433 = t433 & t435;
								if !any(&t433) { break; }
								let t436: R<4>;
								let t437 = bits(&t433);
								if t437.count_ones() <= 2 {
									let mut t438 = [0u32; 16];
									let mut t439 = t437;
									while t439 != 0 {
										let j = t439.trailing_zeros() as usize;
										t439 &= t439 - 1;
										let t440 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x63));
										let t441: u64 = t440 as u64;
										t438[j] = t441 as u32;
										t438[8 + j] = (t441 >> 32) as u32;
									}
									t436 = regs4(t438);
								} else {
									let t442 = i2d811dd0d40d6ed8(l, lid0, t433, x1, 7u32.wrapping_add(x63));
									t436 = splat64(t442 as u64);
								}
								let t443 = ne64(t436, splat64(0i64 as u64));
								let t444 = t433 & t443;
								let mut t445: R<2> = t443;
								if any(&t444) {
									let t446: R<4>;
									let t447 = bits(&t444);
									if t447.count_ones() <= 2 {
										let mut t448 = [0u32; 16];
										let mut t449 = t447;
										while t449 != 0 {
											let j = t449.trailing_zeros() as usize;
											t449 &= t449 - 1;
											let t450 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x63));
											let t451: u64 = t450 as u64;
											t448[j] = t451 as u32;
											t448[8 + j] = (t451 >> 32) as u32;
										}
										t446 = regs4(t448);
									} else {
										let t452 = i2d811dd0d40d6ed8(l, lid0, t444, x1, 7u32.wrapping_add(x63));
										t446 = splat64(t452 as u64);
									}
									let t453 = eq64(t446, x47);
									t445 = bsl_r(t444, t453, t445);
								}
								let t454 = t433 & t445;
								{
									let t455 = splat(x63);
									x62 = bsl_r(t454, t455, x62);
								}
								let t456 = t433 & live;
								let t457 = x63;
								x63 = x63.wrapping_add(1u32);
							}
							let t458 = ceq_r(x62, t54);
							let t459 = t432 & t458;
							{
								let t460 = splat(7u32);
								res = bsl_r(t459, t460, res);
								live = live & !t459;
							}
							let t461: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t432[r], live[r]), t270[r])));
							if any(&t461) {
								let t462 = x53 | x54;
								let t463 = t461 & t462;
								{
									let t464 = splat(5u32);
									res = bsl_r(t463, t464, res);
									live = live & !t463;
								}
								let t465: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t461[r], live[r]), t270[r])));
								if any(&t465) {
									let t466 = splat(5u32);
									x59 = bsl_r(t465, t466, x59);
									x60 = bsl_r(t465, x62, x60);
								}
							}
						}
						let t467 = t418 & !t431;
						if any(&t467) {
							let t468 = eq64(x46, x17);
							let t469 = t467 & t468;
							if any(&t469) {
								let t470 = !x51;
								let t471 = t470 & x53;
								let t472 = t469 & t471;
								{
									res = bsl_r(t472, t98, res);
									live = live & !t472;
								}
								let t473: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t469[r], live[r]), t270[r])));
								if any(&t473) {
									let mut t474 = Z2;
									let t475 = t473 & x51;
									let t476 = t473 & !x51;
									{
										t474 = bsl_r(t475, t91, t474);
									}
									{
										t474 = bsl_r(t476, t98, t474);
									}
									x59 = bsl_r(t473, t474, x59);
									let t477 = ceq_r(x58, t54);
									let mut t478 = Z2;
									let t479 = t473 & t477;
									let t480 = t473 & !t477;
									{
										let t481 = splat(255u32);
										t478 = bsl_r(t479, t481, t478);
									}
									{
										t478 = bsl_r(t480, x58, t478);
									}
									x60 = bsl_r(t473, t478, x60);
									x61 = bsl_r(t473, t91, x61);
								}
							}
							let t482 = t467 & !t468;
							if any(&t482) {
								let t483 = !x12;
								let t484 = x54 & t483;
								let t485 = !x22;
								let t486 = t484 & t485;
								let t487 = x53 | t486;
								let t488 = t482 & !t487;
								let mut t489: R<2> = t487;
								if any(&t488) {
									let t490 = !x12;
									let t491 = t488 & t490;
									let mut t492: R<2> = t490;
									if any(&t491) {
										let t493 = eq64(x47, x13);
										let t494 = t491 & !t493;
										let mut t495: R<2> = t493;
										if any(&t494) {
											let t496 = i716b424fdf467c2e(l, lid0, t494, x0, x47);
											t495 = bsl_r(t494, t496, t495);
										}
										t492 = bsl_r(t491, t495, t492);
									}
									t489 = bsl_r(t488, t492, t489);
								}
								x64 = t489;
								let t497 = x64 & x25;
								let t498 = x51 | t497;
								let mut t499 = Z2;
								let t500 = t482 & t498;
								let t501 = t482 & !t498;
								{
									t499 = bsl_r(t500, t91, t499);
								}
								{
									let mut t502 = Z2;
									let t503 = t501 & x64;
									let t504 = t501 & !x64;
									{
										let t505 = splat(2u32);
										t502 = bsl_r(t503, t505, t502);
									}
									{
										let t506 = splat(3u32);
										t502 = bsl_r(t504, t506, t502);
									}
									t499 = bsl_r(t501, t502, t499);
								}
								x59 = bsl_r(t482, t499, x59);
								let t507 = ceq_r(x58, t54);
								let mut t508 = Z2;
								let t509 = t482 & t507;
								let t510 = t482 & !t507;
								{
									let t511 = splat(255u32);
									t508 = bsl_r(t509, t511, t508);
								}
								{
									t508 = bsl_r(t510, x58, t508);
								}
								x60 = bsl_r(t482, t508, x60);
							}
						}
						let t512: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t418[r], live[r]), t270[r])));
						if any(&t512) {
							x65 = t54;
							x66 = splat(255u32);
							let t513 = ceq_r(x59, t91);
							let t514 = splat(2u32);
							let t515 = ceq_r(x59, t514);
							let t516 = t513 | t515;
							let t517 = t512 & t516;
							if any(&t517) {
								let t518 = ceq_r(x58, t54);
								let mut t519 = Z2;
								let t520 = t517 & t518;
								let t521 = t517 & !t518;
								{
									t519 = bsl_r(t520, t54, t519);
								}
								if any(&t521) {
									let t522: R<2>;
									let t523 = bits(&t521);
									if t523.count_ones() <= 2 {
										let t524 = words2(x58);
										let mut t525 = [0u32; 8];
										let mut t526 = t523;
										while t526 != 0 {
											let j = t526.trailing_zeros() as usize;
											t526 &= t526 - 1;
											let t527 = icf4397005e52595b(l, lid0, splat(u32::MAX), t524[j]);
											t525[j] = t527;
										}
										t522 = regs2(t525);
									} else {
										t522 = i85d1fdb37ae7eb81(l, lid0, t521, x58);
									}
									t519 = bsl_r(t521, t522, t519);
								}
								x67 = t519;
								x68 = t54;
								let t528 = cne_r(x67, t54);
								let t529 = t517 & t528;
								if any(&t529) {
									let t530 = splat64(x1 as usize as u64);
									let t531 = x8.as_mut_ptr() as *const u8;
									let t532 = ie59f55a0689a4924(l, lid0, t529, x0, t530, t531, 0u32, x43, x67, &mut x69);
									let t533 = ceq_r(t532, t91);
									let t534 = t529 & t533;
									if any(&t534) {
										let t535: R<2>;
										let t536 = bits(&t534);
										if t536.count_ones() <= 2 {
											let t537 = words2(x4);
											let t538 = words2(x23);
											let t539 = words4(x69);
											let mut t540 = [0u32; 8];
											let mut t541 = t536;
											while t541 != 0 {
												let j = t541.trailing_zeros() as usize;
												t541 &= t541 - 1;
												let t542 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t537[j], t538[j], ((t539[8 + j] as u64) << 32 | t539[j] as u64) as i64);
												t540[j] = t542;
											}
											t535 = regs2(t540);
										} else {
											t535 = i54bcb1da4862f156(l, lid0, t534, x1, x4, x23, x69);
										}
										x70 = t535;
										let t543 = cne_r(x70, t54);
										let t544 = t534 & t543;
										if any(&t544) {
											let t545 = x70 + t91;
											let t546 = t98 * t545;
											let t547 = x4 + t546;
											let t548 = ix_on(t544, t547);
											x71 = ld_u32(x1 as *const u8, t548, 1);
											let t549: R<2>;
											let t550 = bits(&t544);
											if t550.count_ones() <= 2 {
												let t551 = words2(x71);
												let mut t552 = [0u32; 8];
												let mut t553 = t550;
												while t553 != 0 {
													let j = t553.trailing_zeros() as usize;
													t553 &= t553 - 1;
													let t554 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t551[j]);
													t552[j] = t554;
												}
												t549 = regs2(t552);
											} else {
												t549 = i08a8dcbf66ebc119(l, lid0, t544, x71);
											}
											let t555 = splat(6u32);
											let t556 = clt_r(t549, t555);
											let t557 = t544 & t556;
											let mut t558: R<2> = t556;
											if any(&t557) {
												let t559: R<2>;
												let t560 = bits(&t557);
												if t560.count_ones() <= 2 {
													let t561 = words2(x71);
													let mut t562 = [0u32; 8];
													let mut t563 = t560;
													while t563 != 0 {
														let j = t563.trailing_zeros() as usize;
														t563 &= t563 - 1;
														let t564 = i0e1cf35503f2806a(l, lid0, splat(u32::MAX), t561[j]);
														t562[j] = t564;
													}
													t559 = regs2(t562);
												} else {
													t559 = i573ef13bf854d876(l, lid0, t557, x71);
												}
												let t565: R<2>;
												let t566 = bits(&t557);
												if t566.count_ones() <= 2 {
													let t567 = words2(x71);
													let mut t568 = [0u32; 8];
													let mut t569 = t566;
													while t569 != 0 {
														let j = t569.trailing_zeros() as usize;
														t569 &= t569 - 1;
														let t570 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t567[j]);
														t568[j] = t570;
													}
													t565 = regs2(t568);
												} else {
													t565 = i08a8dcbf66ebc119(l, lid0, t557, x71);
												}
												let t571: R<2>;
												let t572 = bits(&t557);
												if t572.count_ones() <= 2 {
													let t573 = words2(t565);
													let mut t574 = [0u32; 8];
													let mut t575 = t572;
													while t575 != 0 {
														let j = t575.trailing_zeros() as usize;
														t575 &= t575 - 1;
														let t576 = icf4397005e52595b(l, lid0, splat(u32::MAX), t573[j]);
														t574[j] = t576;
													}
													t571 = regs2(t574);
												} else {
													t571 = i85d1fdb37ae7eb81(l, lid0, t557, t565);
												}
												let t577 = ceq_r(t559, t571);
												t558 = bsl_r(t557, t577, t558);
											}
											let t578 = t544 & t558;
											{
												x68 = bsl_r(t578, x71, x68);
											}
										}
									}
								}
								let t579 = cne_r(x68, t54);
								let t580 = t517 & t579;
								{
									let t581: R<2>;
									let t582 = bits(&t580);
									if t582.count_ones() <= 2 {
										let t583 = words2(x68);
										let mut t584 = [0u32; 8];
										let mut t585 = t582;
										while t585 != 0 {
											let j = t585.trailing_zeros() as usize;
											t585 &= t585 - 1;
											let t586 = ia7539ad540ac8326(l, lid0, splat(u32::MAX), t583[j]);
											t584[j] = t586;
										}
										t581 = regs2(t584);
									} else {
										t581 = ia483ae27748a776f(l, lid0, t580, x68);
									}
									x66 = bsl_r(t580, t581, x66);
								}
								let t587 = t517 & !t579;
								{
									let t588 = splat(6u32);
									let t589 = ceq_r(x58, t588);
									let t590 = x12 & t589;
									let t591 = !t590;
									let t592 = t591 | x51;
									let t593 = t587 & t592;
									{
										x65 = bsl_r(t593, x24, x65);
										x66 = bsl_r(t593, x24, x66);
										let t594 = x24;
										x24 = x24 - t593;
									}
								}
							}
							let t595 = splat64(x1 as usize as u64);
							x72 = ia9a266d3c9bdcd5d(l, lid0, t512, x0, t595, x8.as_mut_ptr() as *const u8, 0u32, x43);
							let t596 = ceq_r(x72, t54);
							let mut t597 = Z2;
							let t598 = t512 & t596;
							let t599 = t512 & !t596;
							{
								t597 = bsl_r(t598, t15, t597);
							}
							if any(&t599) {
								let t600: R<2>;
								let t601 = bits(&t599);
								if t601.count_ones() <= 2 {
									let t602 = words2(x72);
									let mut t603 = [0u32; 8];
									let mut t604 = t601;
									while t604 != 0 {
										let j = t604.trailing_zeros() as usize;
										t604 &= t604 - 1;
										let t605 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t602[j], 12u32);
										t603[j] = t605;
									}
									t600 = regs2(t603);
								} else {
									let t606 = splat64(x1 as usize as u64);
									t600 = i1d6107b802806e0e(l, lid0, t599, t606, x72, 12u32);
								}
								t597 = bsl_r(t599, t600, t597);
							}
							x73 = t597;
							let t607 = splat64(x1 as usize as u64);
							x74 = i298280097249a5bc(l, lid0, t512, x0, t607, x8.as_mut_ptr() as *const u8, 0u32, x43);
							let t608 = t98 * x23;
							let t609 = x4 + t608;
							let t610 = words2(t609);
							stj_u32(t512, x59, |j| (x1 as *mut u8).add(t610[j] as usize * 1));
							let t611: R<2> = lo(x47);
							let t612 = x23 + t91;
							let t613 = t98 * t612;
							let t614 = x4 + t613;
							let t615 = words2(t614);
							stj_u32(t512, t611, |j| (x1 as *mut u8).add(t615[j] as usize * 1));
							let t616 = x23 + t514;
							let t617 = t98 * t616;
							let t618 = x4 + t617;
							let t619 = words2(t618);
							stj_u32(t512, x48, |j| (x1 as *mut u8).add(t619[j] as usize * 1));
							let t620: R<2> = lo(x44);
							let t621 = x23 + t98;
							let t622 = t98 * t621;
							let t623 = x4 + t622;
							let t624 = words2(t623);
							stj_u32(t512, t620, |j| (x1 as *mut u8).add(t624[j] as usize * 1));
							let t625: R<2> = lo(x45);
							let t626 = splat(5u32);
							let t627 = x23 + t626;
							let t628 = t98 * t627;
							let t629 = x4 + t628;
							let t630 = words2(t629);
							stj_u32(t512, t625, |j| (x1 as *mut u8).add(t630[j] as usize * 1));
							let t631 = splat(6u32);
							let t632 = x23 + t631;
							let t633 = t98 * t632;
							let t634 = x4 + t633;
							let t635 = words2(t634);
							stj_u32(t512, x65, |j| (x1 as *mut u8).add(t635[j] as usize * 1));
							x75 = t15;
							x76 = 0u32;
							let mut t636 = t512;
							loop {
								let t637 = splat(x76);
								let t638 = clt_r(t637, x48);
								t636 = t636 & t638;
								if !any(&t636) { break; }
								let t639 = splat64(x1 as usize as u64);
								let t640 = splat(x76);
								let t641 = x8.as_mut_ptr() as *const u8;
								x78 = ie59f55a0689a4924(l, lid0, t636, x0, t639, t641, 0u32, x43, t640, &mut x77);
								x79 = t15;
								let t642 = x23 + t102;
								let t643 = splat(4u32.wrapping_mul(x76));
								x80 = t642 + t643;
								let t644 = t98 * x80;
								let t645 = x4 + t644;
								let t646 = words2(t645);
								stj_u32(t636, t15, |j| (x1 as *mut u8).add(t646[j] as usize * 1));
								let t647 = ceq_r(x78, t91);
								let t648 = t636 & t647;
								if any(&t648) {
									let t649: R<2>;
									let t650 = bits(&t648);
									if t650.count_ones() <= 2 {
										let t651 = words2(x4);
										let t652 = words2(x80);
										let t653 = words4(x77);
										let mut t654 = [0u32; 8];
										let mut t655 = t650;
										while t655 != 0 {
											let j = t655.trailing_zeros() as usize;
											t655 &= t655 - 1;
											let t656 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t651[j], t652[j], ((t653[8 + j] as u64) << 32 | t653[j] as u64) as i64);
											t654[j] = t656;
										}
										t649 = regs2(t654);
									} else {
										t649 = i54bcb1da4862f156(l, lid0, t648, x1, x4, x80, x77);
									}
									x81 = t649;
									let t657 = cne_r(x81, t54);
									let t658 = cge_r(x81, x23);
									let t659 = t657 & t658;
									let t660 = t648 & t659;
									if any(&t660) {
										let t661 = splat(3u32);
										x78 = bsl_r(t660, t661, x78);
										let t662 = x81 + t91;
										let t663 = t98 * t662;
										let t664 = x4 + t663;
										let t665 = ix_on(t660, t664);
										let t666 = ld_u32(x1 as *const u8, t665, 1);
										x79 = bsl_r(t660, t666, x79);
									}
									let t667 = t648 & !t659;
									if any(&t667) {
										let t668 = cne_r(x81, t54);
										let t669 = t667 & t668;
										if any(&t669) {
											x78 = bsl_r(t669, t514, x78);
											let t670 = x81 + t91;
											let t671 = t98 * t670;
											let t672 = x4 + t671;
											let t673 = ix_on(t669, t672);
											let t674 = ld_u32(x1 as *const u8, t673, 1);
											x79 = bsl_r(t669, t674, x79);
										}
										let t675 = t667 & !t668;
										{
											let t676 = cne_r(x58, t54);
											let t677 = x12 & t676;
											let t678 = splat(if x76 == 0u32 { u32::MAX } else { 0 });
											let t679 = t677 & t678;
											let t680 = t675 & t679;
											{
												let t681: R<2>;
												let t682 = bits(&t680);
												if t682.count_ones() <= 2 {
													let mut t683 = [0u32; 8];
													let mut t684 = t682;
													while t684 != 0 {
														let j = t684.trailing_zeros() as usize;
														t684 &= t684 - 1;
														let t685 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
														t683[j] = t685;
													}
													t681 = regs2(t683);
												} else {
													let t686 = i1810c14a5cd977f1(l, lid0, t680, 255u32, 255u32, 0u32);
													t681 = splat(t686);
												}
												x79 = bsl_r(t680, t681, x79);
											}
											let t687 = t675 & !t679;
											{
												let t688 = ceq_r(x58, t54);
												let mut t689 = Z2;
												let t690 = t687 & t688;
												let t691 = t687 & !t688;
												{
													let t692 = splat(254u32);
													t689 = bsl_r(t690, t692, t689);
												}
												{
													t689 = bsl_r(t691, x58, t689);
												}
												let t693: R<2>;
												let t694 = bits(&t687);
												if t694.count_ones() <= 2 {
													let t695 = words2(x66);
													let t696 = words2(t689);
													let mut t697 = [0u32; 8];
													let mut t698 = t694;
													while t698 != 0 {
														let j = t698.trailing_zeros() as usize;
														t698 &= t698 - 1;
														let t699 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), t695[j], t696[j], x76);
														t697[j] = t699;
													}
													t693 = regs2(t697);
												} else {
													t693 = ice59b9c68fba87dd(l, lid0, t687, x66, t689, x76);
												}
												x79 = bsl_r(t687, t693, x79);
											}
										}
									}
								}
								let t700 = ceq_r(x78, t514);
								let t701 = ceq_r(x78, t98);
								let t702 = t700 | t701;
								let t703 = ceq_r(x78, t626);
								let t704 = t702 | t703;
								let t705 = t636 & t704;
								{
									let t706 = splat(1u32.wrapping_shl(x76 as u32));
									let t707 = x75 | t706;
									x75 = bsl_r(t705, t707, x75);
								}
								let t708 = t98 * x80;
								let t709 = x4 + t708;
								let t710 = words2(t709);
								stj_u32(t636, x78, |j| (x1 as *mut u8).add(t710[j] as usize * 1));
								let t711 = x80 + t91;
								let t712 = t98 * t711;
								let t713 = x4 + t712;
								let t714 = words2(t713);
								stj_u32(t636, x79, |j| (x1 as *mut u8).add(t714[j] as usize * 1));
								let t715: R<2> = lo(x77);
								let t716 = x80 + t514;
								let t717 = t98 * t716;
								let t718 = x4 + t717;
								let t719 = words2(t718);
								stj_u32(t636, t715, |j| (x1 as *mut u8).add(t719[j] as usize * 1));
								let t720 = shr64(x77, 32u64 as u32);
								let t721: R<2> = lo(t720);
								let t722 = splat(3u32);
								let t723 = x80 + t722;
								let t724 = t98 * t723;
								let t725 = x4 + t724;
								let t726 = words2(t725);
								stj_u32(t636, t721, |j| (x1 as *mut u8).add(t726[j] as usize * 1));
								let t727 = t636 & live;
								let t728 = x76;
								x76 = x76.wrapping_add(1u32);
							}
							let t729: R<2> = R(core::array::from_fn(|r| vshlq_u32(t91[r], vreinterpretq_s32_u32(vandq_u32(x73[r], vdupq_n_u32(31))))));
							x82 = t729 - t91;
							let t730: R<2> = R(core::array::from_fn(|r| vshlq_u32(x52[r], vdupq_n_s32((8u32 & 31) as i32))));
							let t731 = x60 | t730;
							let t732: R<2> = R(core::array::from_fn(|r| vshlq_u32(x61[r], vdupq_n_s32((16u32 & 31) as i32))));
							let t733 = t731 | t732;
							let t734 = x75 & x82;
							let t735 = ceq_r(t734, x82);
							let t736 = x74 & t735;
							let mut t737 = Z2;
							let t738 = t512 & t736;
							let t739 = t512 & !t736;
							{
								let t740 = splat(536870912u32);
								t737 = bsl_r(t738, t740, t737);
							}
							{
								t737 = bsl_r(t739, t15, t737);
							}
							let t741 = t733 | t737;
							let t742 = splat(3u32);
							let t743 = x23 + t742;
							let t744 = t98 * t743;
							let t745 = x4 + t744;
							let t746 = words2(t745);
							stj_u32(t512, t741, |j| (x1 as *mut u8).add(t746[j] as usize * 1));
							let t747 = splat(7u32);
							let t748 = x23 + t747;
							let t749 = t98 * t748;
							let t750 = x4 + t749;
							let t751 = words2(t750);
							stj_u32(t512, x75, |j| (x1 as *mut u8).add(t751[j] as usize * 1));
							let t752 = t98 * x48;
							let t753 = t102 + t752;
							let t754 = x23 + t753;
							x23 = bsl_r(t512, t754, x23);
							let t755 = ne64(x46, x16);
							let t756 = t512 & t755;
							{
								let t757 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								x25 = bsl_r(t756, t757, x25);
							}
						}
					}
				}
				let t758 = t267 & live;
				let t759 = x34;
				x34 = x34.wrapping_add(1u32);
				t267 = t267 & live;
			}
			if any(&live) {
				let t760 = live & x22;
				if any(&t760) {
					let t761 = t98 * x23;
					let t762 = x4 + t761;
					let t763 = words2(t762);
					stj_u32(t760, t102, |j| (x1 as *mut u8).add(t763[j] as usize * 1));
					let t764: R<2> = lo(x13);
					let t765 = x23 + t91;
					let t766 = t98 * t765;
					let t767 = x4 + t766;
					let t768 = words2(t767);
					stj_u32(t760, t764, |j| (x1 as *mut u8).add(t768[j] as usize * 1));
					let t769 = splat(2u32);
					let t770 = x23 + t769;
					let t771 = t98 * t770;
					let t772 = x4 + t771;
					let t773 = words2(t772);
					stj_u32(t760, t15, |j| (x1 as *mut u8).add(t773[j] as usize * 1));
					let t774 = splat(3u32);
					let t775 = x23 + t774;
					let t776 = t98 * t775;
					let t777 = x4 + t776;
					let t778 = splat(255u32);
					let t779 = words2(t777);
					stj_u32(t760, t778, |j| (x1 as *mut u8).add(t779[j] as usize * 1));
					let t780 = x23 + t98;
					let t781 = t98 * t780;
					let t782 = x4 + t781;
					let t783 = words2(t782);
					stj_u32(t760, t54, |j| (x1 as *mut u8).add(t783[j] as usize * 1));
					let t784 = splat(5u32);
					let t785 = x23 + t784;
					let t786 = t98 * t785;
					let t787 = x4 + t786;
					let t788 = words2(t787);
					stj_u32(t760, t54, |j| (x1 as *mut u8).add(t788[j] as usize * 1));
					let t789 = splat(6u32);
					let t790 = x23 + t789;
					let t791 = t98 * t790;
					let t792 = x4 + t791;
					let t793 = words2(t792);
					stj_u32(t760, t54, |j| (x1 as *mut u8).add(t793[j] as usize * 1));
					let t794 = splat(7u32);
					let t795 = x23 + t794;
					let t796 = t98 * t795;
					let t797 = x4 + t796;
					let t798 = words2(t797);
					stj_u32(t760, t15, |j| (x1 as *mut u8).add(t798[j] as usize * 1));
					let t799 = x4 + t142;
					let t800 = words2(t799);
					stj_u32(t760, x24, |j| (x1 as *mut u8).add(t800[j] as usize * 1));
					res = bsl_r(t760, t15, res);
					live = live & !t760;
				}
				if any(&live) {
					let t801 = t98 * x23;
					let t802 = x4 + t801;
					let t803 = splat(6u32);
					let t804 = words2(t802);
					stj_u32(live, t803, |j| (x1 as *mut u8).add(t804[j] as usize * 1));
					let t805: R<2> = lo(x13);
					let t806 = x23 + t91;
					let t807 = t98 * t806;
					let t808 = x4 + t807;
					let t809 = words2(t808);
					stj_u32(live, t805, |j| (x1 as *mut u8).add(t809[j] as usize * 1));
					let t810 = splat(2u32);
					let t811 = x23 + t810;
					let t812 = t98 * t811;
					let t813 = x4 + t812;
					let t814 = words2(t813);
					stj_u32(live, x14, |j| (x1 as *mut u8).add(t814[j] as usize * 1));
					let t815 = splat(255u32);
					let t816 = t815 | x15;
					let t817 = splat(3u32);
					let t818 = x23 + t817;
					let t819 = t98 * t818;
					let t820 = x4 + t819;
					let t821 = words2(t820);
					stj_u32(live, t816, |j| (x1 as *mut u8).add(t821[j] as usize * 1));
					let t822 = x23 + t98;
					let t823 = t98 * t822;
					let t824 = x4 + t823;
					let t825 = words2(t824);
					stj_u32(live, t54, |j| (x1 as *mut u8).add(t825[j] as usize * 1));
					let t826 = splat(5u32);
					let t827 = x23 + t826;
					let t828 = t98 * t827;
					let t829 = x4 + t828;
					let t830 = words2(t829);
					stj_u32(live, t54, |j| (x1 as *mut u8).add(t830[j] as usize * 1));
					let t831 = x23 + t803;
					let t832 = t98 * t831;
					let t833 = x4 + t832;
					let t834 = words2(t833);
					stj_u32(live, t54, |j| (x1 as *mut u8).add(t834[j] as usize * 1));
					x83 = bsl_r(live, t15, x83);
					x84 = 0u32;
					let mut t835 = live;
					loop {
						let t836 = splat(x84);
						let t837 = clt_r(t836, x14);
						t835 = t835 & t837;
						if !any(&t835) { break; }
						let t838 = x8.as_mut_ptr() as *const u8;
						x86 = ifb258d5b1b3d8a49(l, lid0, t835, x0, x1, t838, 0u32, x84, &mut x85);
						x87 = t15;
						let t839 = x23 + t102;
						let t840 = splat(4u32.wrapping_mul(x84));
						x88 = t839 + t840;
						let t841 = ceq_r(x86, t91);
						let t842 = t835 & t841;
						if any(&t842) {
							let t843: R<2>;
							let t844 = bits(&t842);
							if t844.count_ones() <= 2 {
								let t845 = words2(x4);
								let t846 = words2(x23);
								let t847 = words4(x85);
								let mut t848 = [0u32; 8];
								let mut t849 = t844;
								while t849 != 0 {
									let j = t849.trailing_zeros() as usize;
									t849 &= t849 - 1;
									let t850 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t845[j], t846[j], ((t847[8 + j] as u64) << 32 | t847[j] as u64) as i64);
									t848[j] = t850;
								}
								t843 = regs2(t848);
							} else {
								t843 = i54bcb1da4862f156(l, lid0, t842, x1, x4, x23, x85);
							}
							x89 = t843;
							let t851 = ceq_r(x89, t54);
							let t852 = t842 & t851;
							{
								res = bsl_r(t852, t803, res);
								live = live & !t852;
							}
							let t853 = t842 & live;
							if any(&t853) {
								x86 = bsl_r(t853, t810, x86);
								let t854 = x89 + t91;
								let t855 = t98 * t854;
								let t856 = x4 + t855;
								let t857 = ix_on(t853, t856);
								let t858 = ld_u32(x1 as *const u8, t857, 1);
								x87 = bsl_r(t853, t858, x87);
							}
						}
						let t859 = t835 & !t841;
						if any(&t859) {
							let t860 = ceq_r(x86, t803);
							let t861 = t859 & t860;
							{
								res = bsl_r(t861, t803, res);
								live = live & !t861;
							}
							let t862 = t859 & !t860;
							if any(&t862) {
								let t863 = ceq_r(x86, t15);
								let t864 = t862 & t863;
								{
									res = bsl_r(t864, t102, res);
									live = live & !t864;
								}
							}
						}
						let t865 = t835 & live;
						if any(&t865) {
							let t866 = splat(1u32.wrapping_shl(x84 as u32));
							let t867 = x83 | t866;
							x83 = bsl_r(t865, t867, x83);
							let t868 = t98 * x88;
							let t869 = x4 + t868;
							let t870 = words2(t869);
							stj_u32(t865, x86, |j| (x1 as *mut u8).add(t870[j] as usize * 1));
							let t871 = x88 + t91;
							let t872 = t98 * t871;
							let t873 = x4 + t872;
							let t874 = words2(t873);
							stj_u32(t865, x87, |j| (x1 as *mut u8).add(t874[j] as usize * 1));
							let t875: R<2> = lo(x85);
							let t876 = x88 + t810;
							let t877 = t98 * t876;
							let t878 = x4 + t877;
							let t879 = words2(t878);
							stj_u32(t865, t875, |j| (x1 as *mut u8).add(t879[j] as usize * 1));
							let t880 = shr64(x85, 32u64 as u32);
							let t881: R<2> = lo(t880);
							let t882 = x88 + t817;
							let t883 = t98 * t882;
							let t884 = x4 + t883;
							let t885 = words2(t884);
							stj_u32(t865, t881, |j| (x1 as *mut u8).add(t885[j] as usize * 1));
						}
						let t886 = t835 & live;
						let t887 = x84;
						x84 = x84.wrapping_add(1u32);
						t835 = t835 & live;
					}
					if any(&live) {
						let t888 = splat(7u32);
						let t889 = x23 + t888;
						let t890 = t98 * t889;
						let t891 = x4 + t890;
						let t892 = words2(t891);
						stj_u32(live, x83, |j| (x1 as *mut u8).add(t892[j] as usize * 1));
						let t893 = x4 + t142;
						let t894 = words2(t893);
						stj_u32(live, x24, |j| (x1 as *mut u8).add(t894[j] as usize * 1));
						res = bsl_r(live, t15, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `consolidate_digests_items_inner`.
pub(super) unsafe fn i8d2c973021e3bdc6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i1b7e3059078c7ced(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i1b7e3059078c7ced(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `layer_part_rows`.
pub(super) unsafe fn i8d6c53234519eecb(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>) -> [[u8; 8]; 8] {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(48usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(60usize) as *const u32).read_unaligned();
    let a3: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let [mut x3, mut x2_0, mut x2_4] = [Z2; 3];
	let mut live = k;
	let mut res: [[u8; 8]; 8] = [[0u8; 8]; 8];
	if !any(&live) { return res; }
	let t0 = Z2;
	x2_0 = t0;
	x2_4 = t0;
	let t1 = splat(a0);
	x2_0 = t1;
	x2_4 = splat(a1);
	let mut t2: bool = a2 == 4294967295u32;
	if !t2 {
		t2 = a3;
	}
	if t2 {
		let mut t3 = [[0u8; 8]; 8];
		let t4 = words2(x2_0);
		let t5 = words2(x2_4);
		for j in 0..8 { (t3[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t4[j]); (t3[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t5[j]); }
		for j in 0..8 { { res[j] = (((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		return res;
	}
	x3 = ib2681b627c3889d7(l, lid0, live, x0, x1);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x3, t6);
	let t8 = live & t7;
	if any(&t8) {
		x2_4 = bsl_r(t8, x2_0, x2_4);
		let mut t9 = [[0u8; 8]; 8];
		let t10 = words2(x2_0);
		let t11 = words2(x2_4);
		for j in 0..8 { (t9[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t10[j]); (t9[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t11[j]); }
		let t12 = words2(t8);
		for j in 0..8 { if t12[j] != 0 { res[j] = (((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		live = live & !t8;
	}
	if any(&live) {
		let t13: R<4>;
		let t14 = bits(&live);
		if t14.count_ones() <= 2 {
			let t15 = words2(x3);
			let mut t16 = [0u32; 16];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a4, t15[j], 4u32);
				t16[j] = vgetq_lane_u32::<0>(t18[0]);
				t16[8 + j] = vgetq_lane_u32::<0>(t18[2]);
			}
			t13 = regs4(t16);
		} else {
			let t19 = splat64(a4 as usize as u64);
			let t20 = splat(4u32);
			t13 = iafb2cfadabd7f763(l, lid0, live, t19, x3, t20);
		}
		let t21: R<2> = lo(t13);
		x2_0 = t1 + t21;
		let t22: R<4>;
		let t23 = bits(&live);
		if t23.count_ones() <= 2 {
			let t24 = words2(x3);
			let mut t25 = [0u32; 16];
			let mut t26 = t23;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a4, t24[j], 2u32);
				t25[j] = vgetq_lane_u32::<0>(t27[0]);
				t25[8 + j] = vgetq_lane_u32::<0>(t27[2]);
			}
			t22 = regs4(t25);
		} else {
			let t28 = splat64(a4 as usize as u64);
			let t29 = splat(2u32);
			t22 = iafb2cfadabd7f763(l, lid0, live, t28, x3, t29);
		}
		let t30: R<2> = lo(t22);
		x2_4 = x2_0 + t30;
		let mut t31 = [[0u8; 8]; 8];
		let t32 = words2(x2_0);
		let t33 = words2(x2_4);
		for j in 0..8 { (t31[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t32[j]); (t31[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t33[j]); }
		let t34 = words2(live);
		for j in 0..8 { if t34[j] != 0 { res[j] = (((t31.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		live = live & !live;
	}
	res
}

/// `k0_pass_docs_items_inner`.
pub(super) unsafe fn i8d6ce934d88d7a2e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i260430ce61f49ef4(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i260430ce61f49ef4(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `sk_remove_rows`.
pub(super) unsafe fn i8da33265fb4a7f70(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut live = k;
	x8 = x6;
	loop {
		if !(x8 < x7) { break; }
		let t0 = i2a7d88ba22bba310(l, lid0, live, x3, x4, x8, 1u32);
		let t1: R<2> = lo(t0);
		let t2 = splat64(x1 as usize as u64);
		let t3 = splat(x2);
		let t4 = splat(x5);
		let t5 = iae61a24e5c3a5235(l, lid0, live, t2, t3, t1, t4);
		ie6e0bcc41fc15828(l, lid0, live, x0, t5, 1u64);
		let t6 = x8;
		x8 = x8.wrapping_add(1u32);
	}
}

/// `wv_given`.
pub(super) unsafe fn i8da594720d16e73f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<2>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x7, mut x8] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
	let t5 = id903ea0259d66032(l, lid0, live, t4, x2);
	x3 = i1a46d011370c78c3(l, lid0, live, t2, t5);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x3, t6);
	let t8 = live & !t7;
	let mut t9: R<2> = t7;
	if any(&t8) {
		let t10 = ix_on(t8, t0);
		let t11 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t10, 120);
		let t12 = ix_on(t8, t0);
		let t13 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t12, 120);
		let t14 = ix_on(t8, t0);
		let t15 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t14, 120);
		let t16: R<2>;
		let t17 = bits(&t8);
		if t17.count_ones() <= 2 {
			let t18 = words4(t13);
			let t19 = words2(t15);
			let mut t20 = [0u32; 8];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 1u32);
				t20[j] = t22;
			}
			t16 = regs2(t20);
		} else {
			let t23 = splat(1u32);
			t16 = i3440cf059c1b5924(l, lid0, t8, t13, t15, t23);
		}
		let t24: R<2> = lo(t16);
		let t25 = t11 + cat_w(t24, Z2);
		let t26 = lda_u32(t25, t8);
		let t27 = splat(8u32);
		let t28 = t27 * t26;
		let t29 = Z2;
		let t30 = t28 + t29;
		let t31 = splat(4u32);
		let t32 = t31 * t30;
		let t33 = splat(480u32);
		let t34 = t33 + t32;
		let t35 = ix_on(t8, t34);
		let t36 = ld_u32(x1 as *const u8, t35, 1);
		let t37 = cne_r(t36, x3);
		t9 = bsl_r(t8, t37, t9);
	}
	let t38 = live & !t9;
	let mut t39: R<2> = t9;
	if any(&t38) {
		let t40 = ix_on(t38, t0);
		let t41 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t40, 120);
		let t42 = ix_on(t38, t0);
		let t43 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t42, 120);
		let t44 = ix_on(t38, t0);
		let t45 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t44, 120);
		let t46: R<2>;
		let t47 = bits(&t38);
		if t47.count_ones() <= 2 {
			let t48 = words4(t43);
			let t49 = words2(t45);
			let mut t50 = [0u32; 8];
			let mut t51 = t47;
			while t51 != 0 {
				let j = t51.trailing_zeros() as usize;
				t51 &= t51 - 1;
				let t52 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], 1u32);
				t50[j] = t52;
			}
			t46 = regs2(t50);
		} else {
			let t53 = splat(1u32);
			t46 = i3440cf059c1b5924(l, lid0, t38, t43, t45, t53);
		}
		let t54: R<2> = lo(t46);
		let t55 = t41 + cat_w(t54, Z2);
		let t56 = lda_u32(t55, t38);
		let t57: R<2>;
		let t58 = bits(&t38);
		if t58.count_ones() <= 2 {
			let t59 = words2(t56);
			let mut t60 = [0u32; 8];
			let mut t61 = t58;
			while t61 != 0 {
				let j = t61.trailing_zeros() as usize;
				t61 &= t61 - 1;
				let t62: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
				let t63 = i2cc945b1e21eb147(l, lid0, splat(u32::MAX), t62, t59[j]);
				t60[j] = if t63 { u32::MAX } else { 0 };
			}
			t57 = regs2(t60);
		} else {
			t57 = i38c30a851a85f9f9(l, lid0, t38, x0b.wrapping_add(40u64 as usize), x0i, t56);
		}
		let t64 = !t57;
		t39 = bsl_r(t38, t64, t39);
	}
	let t65 = live & t39;
	{
		let t66 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t65, t66, res);
		live = live & !t65;
	}
	if any(&live) {
		let t67 = ix_on(live, t0);
		let t68 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t67, 120);
		let t69: R<2>;
		let t70 = bits(&live);
		if t70.count_ones() <= 2 {
			let t71 = words4(t68);
			let t72 = words2(x3);
			let mut t73 = [0u32; 8];
			let mut t74 = t70;
			while t74 != 0 {
				let j = t74.trailing_zeros() as usize;
				t74 &= t74 - 1;
				let t75 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t71[8 + j] as u64) << 32 | t71[j] as u64) as usize as *const u8, t72[j], 2u32);
				t73[j] = t75;
			}
			t69 = regs2(t73);
		} else {
			t69 = iac98e9ce7091c25a(l, lid0, live, t68, x3, 2u32);
		}
		x4 = t69;
		let t76 = ix_on(live, t0);
		let t77 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t76, 120);
		let t78 = ix_on(live, t0);
		let t79 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t78, 120);
		let t80 = ix_on(live, t0);
		let t81 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t80, 120);
		let t82: R<2>;
		let t83 = bits(&live);
		if t83.count_ones() <= 2 {
			let t84 = words4(t79);
			let t85 = words2(t81);
			let mut t86 = [0u32; 8];
			let mut t87 = t83;
			while t87 != 0 {
				let j = t87.trailing_zeros() as usize;
				t87 &= t87 - 1;
				let t88 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t84[8 + j] as u64) << 32 | t84[j] as u64) as usize as *const u8, t85[j], 4u32);
				t86[j] = t88;
			}
			t82 = regs2(t86);
		} else {
			let t89 = splat(4u32);
			t82 = i3440cf059c1b5924(l, lid0, live, t79, t81, t89);
		}
		let t90: R<2> = lo(t82);
		let t91 = t77 + cat_w(t90, Z2);
		x5 = lda_u32(t91, live);
		let t92 = ceq_r(x4, t6);
		let t93 = live & t92;
		{
			let t94 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t93, t94, res);
			live = live & !t93;
		}
		if any(&live) {
			x6 = 0u32;
			let mut t95 = live;
			loop {
				let t96 = ix_on(t95, t0);
				let t97 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t96, 120);
				let t98: R<2>;
				let t99 = bits(&t95);
				if t99.count_ones() <= 2 {
					let t100 = words4(t97);
					let t101 = words2(x2);
					let mut t102 = [0u32; 8];
					let mut t103 = t99;
					while t103 != 0 {
						let j = t103.trailing_zeros() as usize;
						t103 &= t103 - 1;
						let t104 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t100[8 + j] as u64) << 32 | t100[j] as u64) as usize as *const u8, t101[j]);
						t102[j] = t104;
					}
					t98 = regs2(t102);
				} else {
					t98 = icbe997ebadc373c4(l, lid0, t95, t97, x2);
				}
				let t105 = splat(x6);
				let t106 = clt_r(t105, t98);
				t95 = t95 & t106;
				if !any(&t95) { break; }
				let t107: R<2>;
				let t108 = bits(&t95);
				if t108.count_ones() <= 2 {
					let t109 = words2(x2);
					let mut t110 = [0u32; 8];
					let mut t111 = t108;
					while t111 != 0 {
						let j = t111.trailing_zeros() as usize;
						t111 &= t111 - 1;
						let t112 = i810d499c41928af9(l, lid0, splat(u32::MAX), t109[j], x6);
						t110[j] = t112;
					}
					t107 = regs2(t110);
				} else {
					let t113 = splat(x6);
					t107 = ia1359a0fdae0f49b(l, lid0, t95, x2, t113);
				}
				x7 = t107;
				let t114 = ix_on(t95, t0);
				let t115 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t114, 120);
				let t116: R<2> = lo(x7);
				let t117 = t115 + cat_w(t116, Z2);
				x8 = lda_u32(t117, t95);
				let t118 = splat(3u32);
				let t119 = ceq_r(x8, t118);
				let t120 = t95 & t119;
				let mut t121: R<2> = t119;
				if any(&t120) {
					let t122 = ix_on(t120, t0);
					let t123 = ld_u64(x0b as *const u8, t122, 120);
					let t124 = ix_on(t120, t0);
					let t125 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t124, 120);
					let t126 = splat(x6);
					let t127 = i475c2383d8ba51d9(l, lid0, t120, t123, t125, x3, x4, x5, t126);
					let t128 = ix_on(t120, t0);
					let t129 = ld_u64(x0b as *const u8, t128, 120);
					let t130 = ix_on(t120, t0);
					let t131 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t130, 120);
					let t132 = ix_on(t120, t0);
					let t133 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t132, 120);
					let t134 = splat(4u32);
					let t135 = x7 + t134;
					let t136: R<2> = lo(t135);
					let t137 = t133 + cat_w(t136, Z2);
					let t138 = lda_u32(t137, t120);
					let t139: R<2> = R(core::array::from_fn(|r| vshlq_u32(t138[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
					let t140 = splat(255u32);
					let t141 = t139 & t140;
					let t142 = i475c2383d8ba51d9(l, lid0, t120, t129, t131, x3, x4, x5, t141);
					let t143 = ne64(t127, t142);
					t121 = bsl_r(t120, t143, t121);
				}
				let t144 = t95 & t121;
				{
					let t145 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t144, t145, res);
					live = live & !t144;
				}
				let t146 = t95 & live;
				if any(&t146) {
					let t147 = splat(4u32);
					let t148 = ceq_r(x8, t147);
					let t149 = splat(5u32);
					let t150 = ceq_r(x8, t149);
					let t151 = t148 | t150;
					let t152 = t146 & t151;
					let mut t153: R<2> = t151;
					if any(&t152) {
						let t154 = ix_on(t152, t0);
						let t155 = ld_u64(x0b as *const u8, t154, 120);
						let t156 = ix_on(t152, t0);
						let t157 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t156, 120);
						let t158 = splat(x6);
						let t159 = i475c2383d8ba51d9(l, lid0, t152, t155, t157, x3, x4, x5, t158);
						let t160 = ix_on(t152, t0);
						let t161 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t160, 120);
						let t162: R<4>;
						let t163 = bits(&t152);
						if t163.count_ones() <= 2 {
							let t164 = words4(t161);
							let t165 = words2(x7);
							let mut t166 = [0u32; 16];
							let mut t167 = t163;
							while t167 != 0 {
								let j = t167.trailing_zeros() as usize;
								t167 &= t167 - 1;
								let t168 = i9c44fd97a340ad79(l, lid0, splat(u32::MAX), ((t164[8 + j] as u64) << 32 | t164[j] as u64) as usize as *const u8, t165[j]);
								let t169: u64 = t168 as u64;
								t166[j] = t169 as u32;
								t166[8 + j] = (t169 >> 32) as u32;
							}
							t162 = regs4(t166);
						} else {
							t162 = i4cd05dd80ba711de(l, lid0, t152, t161, x7);
						}
						let t170 = ne64(t159, t162);
						t153 = bsl_r(t152, t170, t153);
					}
					let t171 = t146 & t153;
					{
						let t172 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t171, t172, res);
						live = live & !t171;
					}
				}
				let t173 = t95 & live;
				let t174 = x6;
				x6 = x6.wrapping_add(1u32);
				t95 = t95 & live;
			}
			if any(&live) {
				let t175 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t175, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `wv_flips`.
pub(super) unsafe fn i8e05d5cb68fcc2c9(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>, x4: i32) -> R<2> {
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 120);
	let t3 = i263e13c2604cb973(l, lid0, live, t2, x1);
	let t4 = !t3;
	let t5 = live & t4;
	{
		let t6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t5, t6, res);
		live = live & !t5;
	}
	if any(&live) {
		let t7 = ix_on(live, t0);
		let t8 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t7, 120);
		let t9: u32;
		if ((x4) > (0i32)) {
			t9 = 3u32;
		} else {
			t9 = 2u32;
		}
		let t10: R<2>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = words4(t8);
			let t13 = words2(x2);
			let mut t14 = [0u32; 8];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j], t9);
				t14[j] = t16;
			}
			t10 = regs2(t14);
		} else {
			t10 = iac98e9ce7091c25a(l, lid0, live, t8, x2, t9);
		}
		x5 = t10;
		let t17 = ix_on(live, t0);
		let t18 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t17, 120);
		let t19: u32;
		if ((x4) > (0i32)) {
			t19 = 2u32;
		} else {
			t19 = 3u32;
		}
		let t20: R<2>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = words4(t18);
			let t23 = words2(x2);
			let mut t24 = [0u32; 8];
			let mut t25 = t21;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j], t19);
				t24[j] = t26;
			}
			t20 = regs2(t24);
		} else {
			t20 = iac98e9ce7091c25a(l, lid0, live, t18, x2, t19);
		}
		x6 = t20;
		let t27 = ic767d752fad3cf5e(l, lid0, live, x0b, x0i, x1, x2, x5, x3, x6);
		let t28 = splat(4294967295u32);
		let t29 = ceq_r(t27, t28);
		let t30 = live & t29;
		let mut t31: R<2> = t29;
		if any(&t30) {
			let t32 = ic767d752fad3cf5e(l, lid0, t30, x0b, x0i, x1, x2, x5, x3, x5);
			let t33 = ceq_r(t32, x3);
			t31 = bsl_r(t30, t33, t31);
		}
		res = bsl_r(live, t31, res);
		live = live & !live;
	}
	res
}

/// `reach`.
pub(super) unsafe fn i8e0c80718530827d(l: &Launch, lid0: u32, k: R<2>, arg5: *const u8, x1: u32, x2: u64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	if ((x2) <= ((((arg5.wrapping_add((((x1) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64))) {
		res = 1i32 != 0;
		return res;
	}
	let t0: u32;
	if ((x2) > (4294967295u64)) {
		t0 = 4294967295u32;
	} else {
		t0 = x2 as u32;
	}
	let t1 = i59d2daca6a742d06(l, lid0, live, arg5.wrapping_add((30u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize), t0);
	(arg5.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	res = 0i32 != 0;
	return res;
}

/// `wave_head_settle_items_n`.
#[inline]
pub(super) unsafe fn i8e130cc70f0c6372(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `clif_bloom_hash`.
pub(super) unsafe fn i8e2182a05471c889(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u64) -> u64 {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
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
	let mut x21: u64 = 0;
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut x24: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x3 = 0u32;
	x4 = 0u64;
	x3 = x1;
	x4 = x2;
	x5 = x4 as u32;
	x6 = x4.wrapping_shr(32u64 as u32) as u32;
	x7 = x6;
	x8 = x7.wrapping_mul(18446744072069020081u64 as u32);
	x9 = x5 ^ x8;
	x10 = x9.wrapping_shr(16u32 as u32);
	x11 = x9 ^ x10;
	x12 = x11.wrapping_mul(18446744071661406827u64 as u32);
	x13 = x12.wrapping_shr(13u32 as u32);
	x14 = x12 ^ x13;
	x15 = x14.wrapping_mul(18446744072681074229u64 as u32);
	x16 = x15.wrapping_shr(16u32 as u32);
	x17 = x15 ^ x16;
	x18 = x17.wrapping_mul(668265263u32);
	x19 = x18.wrapping_shr(15u32 as u32);
	x20 = x18 ^ x19;
	x21 = x17 as u64;
	x22 = x20 as u64;
	x23 = x22.wrapping_shl(32u64 as u32);
	x24 = x23 | x21;
	res = x24;
	return res;
}

/// `wave_source_write_inner`.
pub(super) unsafe fn i8e48769553fddb85(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x13, mut x15, mut x17, mut x19, mut x20, mut x21, mut x22, mut x23] = [Z2; 8];
	let mut x18 = Z4;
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
		let t11 = splat64(x12 as usize as u64);
		let t12 = splat(3u32);
		let t13 = i3440cf059c1b5924(l, lid0, live, t11, t0, t12);
		let t14 = ix_on(live, t13);
		x13 = ld_u32(x12 as *const u8, t14, 1);
		x14 = (arg2 as *const u32).read_unaligned();
		let t15: R<2> = R(core::array::from_fn(|r| vshlq_u32(x13[r], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))));
		let t16 = splat(1u32);
		let t17 = cne_r(t15, t16);
		let t18 = live & t17;
		{
			live = live & !t18;
		}
		if any(&live) {
			let t19 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = i5c42c030236a75e3(l, lid0, live, x11, t19, x12, x10, x14, 1u32);
			let t20 = splat(4294967295u32);
			let t21 = ceq_r(x15, t20);
			let t22 = live & t21;
			{
				live = live & !t22;
			}
			if any(&live) {
				let t23 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t24 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t25 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(18u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t26 = ibd9704073a446717(l, lid0, live, arg1, t23, t24, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned(), t25);
				x17 = i7e971682b1fe31dd(l, lid0, live, x11, x12, x10, x14);
				let mut t27 = Z4;
				let t28 = live & x17;
				let t29 = live & !x17;
				if any(&t28) {
					let t30: R<4>;
					let t31 = bits(&t28);
					if t31.count_ones() <= 2 {
						let mut t32 = [0u32; 16];
						let mut t33 = t31;
						while t33 != 0 {
							let j = t33.trailing_zeros() as usize;
							t33 &= t33 - 1;
							let t34 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t35: u64 = t34 as usize as u64;
							t32[j] = t35 as u32;
							t32[8 + j] = (t35 >> 32) as u32;
						}
						t30 = regs4(t32);
					} else {
						let t36 = if760e5411abc21d8(l, lid0, t28, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t30 = splat64(t36 as usize as u64);
					}
					t27 = bsl_w(t28, t30, t27);
				}
				if any(&t29) {
					let t37: R<4>;
					let t38 = bits(&t29);
					if t38.count_ones() <= 2 {
						let mut t39 = [0u32; 16];
						let mut t40 = t38;
						while t40 != 0 {
							let j = t40.trailing_zeros() as usize;
							t40 &= t40 - 1;
							let t41 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t42: u64 = t41 as usize as u64;
							t39[j] = t42 as u32;
							t39[8 + j] = (t42 >> 32) as u32;
						}
						t37 = regs4(t39);
					} else {
						let t43 = if760e5411abc21d8(l, lid0, t29, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t37 = splat64(t43 as usize as u64);
					}
					t27 = bsl_w(t29, t37, t27);
				}
				x18 = t27;
				let t44 = addrs_w(x18, live);
				let t45 = splat(268435455u32);
				x19 = x13 & t45;
				let t46 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t47 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t48 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t49 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				x20 = ida800cfd4682d4e6(l, lid0, live, arg0, x11, t46, t47, t48, t49, t26.as_ptr(), x12, x10, x15, 1u32);
				let t50 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t51 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t52 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t53 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				x21 = i5e439396dc33f9ea(l, lid0, live, arg0, x11, t50, t51, t52, t53, t26.as_ptr(), x12, x10, x15, 1u32, x18, x19);
				x22 = x19 + x21;
				let mut t54 = live;
				loop {
					let t55 = x19 + x20;
					let t56 = clt_r(x22, t55);
					t54 = t54 & t56;
					if !any(&t54) { break; }
					let t57 = bits(&t54);
					if t57.count_ones() <= 2 {
						let t58 = words4(x18);
						let t59 = words2(x22);
						let mut t60 = t57;
						while t60 != 0 {
							let j = t60.trailing_zeros() as usize;
							t60 &= t60 - 1;
							if95e4e6dd2e959f3(l, lid0, splat(u32::MAX), ((t58[8 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, t59[j]);
						}
					} else {
						i086009866102a0b9(l, lid0, t54, x18, x22);
					}
					let t61 = t54 & live;
					let t62 = x22 + t16;
					let t63 = x22;
					x22 = t62;
				}
				let mut t64: bool = 1u32 == 1u32;
				if !t64 {
					t64 = 1u32 == 2u32;
				}
				let t65 = !x17;
				let t66: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if t64 { u32::MAX } else { 0 }), t65[r])));
				let t67 = Z2;
				let t68 = cne_r(x21, t67);
				let t69 = t66 & t68;
				let t70 = live & t69;
				{
					let t71: R<4>;
					let t72 = bits(&t70);
					if t72.count_ones() <= 2 {
						let mut t73 = [0u32; 16];
						let mut t74 = t72;
						while t74 != 0 {
							let j = t74.trailing_zeros() as usize;
							t74 &= t74 - 1;
							let t75 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t76: u64 = t75 as usize as u64;
							t73[j] = t76 as u32;
							t73[8 + j] = (t76 >> 32) as u32;
						}
						t71 = regs4(t73);
					} else {
						let t77 = if760e5411abc21d8(l, lid0, t70, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t71 = splat64(t77 as usize as u64);
					}
					i7d58d311ce219c5e(l, lid0, t70, t71, 328u32, x21);
				}
				let mut t78: bool = 1u32 == 1u32;
				if !t78 {
					t78 = 1u32 == 2u32;
				}
				let t79 = !x17;
				let t80: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if t78 { u32::MAX } else { 0 }), t79[r])));
				let t81 = cne_r(x21, t67);
				let t82 = t80 & t81;
				let t83 = live & t82;
				let mut t84: R<2> = t82;
				if any(&t83) {
					let t85: R<2>;
					let t86 = bits(&t83);
					if t86.count_ones() <= 2 {
						let t87 = words2(x15);
						let mut t88 = [0u32; 8];
						let mut t89 = t86;
						while t89 != 0 {
							let j = t89.trailing_zeros() as usize;
							t89 &= t89 - 1;
							let t90 = i14e1b1f88298d9e3(l, lid0, splat(u32::MAX), x11, t87[j]);
							t88[j] = if t90 { u32::MAX } else { 0 };
						}
						t85 = regs2(t88);
					} else {
						t85 = i086fb20c1506afcf(l, lid0, t83, x11, x15);
					}
					t84 = bsl_r(t83, t85, t84);
				}
				let t91 = live & t84;
				{
					let t92: R<4>;
					let t93 = bits(&t91);
					if t93.count_ones() <= 2 {
						let mut t94 = [0u32; 16];
						let mut t95 = t93;
						while t95 != 0 {
							let j = t95.trailing_zeros() as usize;
							t95 &= t95 - 1;
							let t96 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t97: u64 = t96 as usize as u64;
							t94[j] = t97 as u32;
							t94[8 + j] = (t97 >> 32) as u32;
						}
						t92 = regs4(t94);
					} else {
						let t98 = if760e5411abc21d8(l, lid0, t91, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t92 = splat64(t98 as usize as u64);
					}
					i7d58d311ce219c5e(l, lid0, t91, t92, 376u32, x21);
				}
				let t99 = !x17;
				let t100: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if 1u32 == 2u32 { u32::MAX } else { 0 }), t99[r])));
				let mut t101 = Z2;
				let t102 = live & t100;
				let t103 = live & !t100;
				if any(&t102) {
					let t104: R<4>;
					let t105 = bits(&t102);
					if t105.count_ones() <= 2 {
						let mut t106 = [0u32; 16];
						let mut t107 = t105;
						while t107 != 0 {
							let j = t107.trailing_zeros() as usize;
							t107 &= t107 - 1;
							let t108 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t109: u64 = t108 as usize as u64;
							t106[j] = t109 as u32;
							t106[8 + j] = (t109 >> 32) as u32;
						}
						t104 = regs4(t106);
					} else {
						let t110 = if760e5411abc21d8(l, lid0, t102, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t104 = splat64(t110 as usize as u64);
					}
					let t111 = i534bcb8b7a5bc614(l, lid0, t102, arg0, x11, t104, t26.as_ptr(), x12, x10, x15);
					t101 = bsl_r(t102, t111, t101);
				}
				{
					t101 = bsl_r(t103, t67, t101);
				}
				x23 = t101;
				let t112 = cne_r(x23, t67);
				let t113 = live & t112;
				{
					let t114: R<4>;
					let t115 = bits(&t113);
					if t115.count_ones() <= 2 {
						let mut t116 = [0u32; 16];
						let mut t117 = t115;
						while t117 != 0 {
							let j = t117.trailing_zeros() as usize;
							t117 &= t117 - 1;
							let t118 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t119: u64 = t118 as usize as u64;
							t116[j] = t119 as u32;
							t116[8 + j] = (t119 >> 32) as u32;
						}
						t114 = regs4(t116);
					} else {
						let t120 = if760e5411abc21d8(l, lid0, t113, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t114 = splat64(t120 as usize as u64);
					}
					i7d58d311ce219c5e(l, lid0, t113, t114, 336u32, x23);
				}
			}
		}
	}
}

/// `kill_rank`.
pub(super) unsafe fn i8e4fe1c72b7f27c6(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32) -> R<2> {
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
			let t14: R<2>;
			let t15 = bits(&t12);
			if t15.count_ones() <= 2 {
				let t16 = words2(x6);
				let mut t17 = [0u32; 8];
				let mut t18 = t15;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = i7abf894af2b501d6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(16)), t16[j], x2.wrapping_add(j as u32));
					t17[j] = if t19 { u32::MAX } else { 0 };
				}
				t14 = regs2(t17);
			} else {
				t14 = i242d02716d9b09dc(l, lid0, t12, x0b, x0i, x6, t0);
			}
			t13 = bsl_r(t12, t14, t13);
		}
		let mut t20 = Z2;
		let t21 = t9 & t13;
		let t22 = t9 & !t13;
		{
			let t23 = splat(1u32);
			t20 = bsl_r(t21, t23, t20);
		}
		{
			let t24 = Z2;
			t20 = bsl_r(t22, t24, t20);
		}
		let t25 = x5 + t20;
		x5 = bsl_r(t9, t25, x5);
		let t26 = t9 & live;
		let t27 = splat(1u32);
		let t28 = x6 + t27;
		let t29 = x6;
		x6 = t28;
	}
	res = x5;
	return res;
}

/// `drop_parts_header_items_n`.
#[inline]
pub(super) unsafe fn i8e80a719c2a1b05b(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `delta_unfold`.
#[inline]
pub(super) unsafe fn i8e87dac208265c16(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = live & t0;
	{
		let t2 = x0 + splat64(2u64.wrapping_mul(4u64));
		let t3 = splat(x1);
		let t4 = i1e5b5188ef48fa5e(l, lid0, t1, t2, t3);
	}
}

/// `k0_args`.
pub(super) unsafe fn i8e88928ebc58f560(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 36], x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>, x6: &mut R<2>) -> R<2> {
	let [mut x7, mut x8, mut x9] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x7 = splat(0i32 as u32);
	x8 = id7b78e7d020d5b1a(l, lid0, live, &mut (*x0), x5);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x8, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let mut t3 = Z2;
		let t4 = i316d2a12fcf9c57d(l, lid0, t0, &mut (*x0), x8);
		let t5 = !t4;
		let t6 = t0 & t5;
		if any(&t6) {
			t3 = t3 | t6;
		}
		let t7: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t3[r])));
		if any(&t7) {
			let t8 = sx64(x3);
			let t9 = sx64(x4);
			let t10 = x7;
			x7 = x7 - t7;
			let t11 = sx64(t10);
			let t12 = cat_w(lo(x2), Z2);
			let t13 = cat_w(lo(x8), Z2);
			i291dc1c62342b9aa(l, lid0, t7, x1b, x1i, 2u32, (*x0)[22], t12, t8, t9, t11, t13);
			let mut t14 = t7;
			loop {
				x9 = i31473e0e80c748a9(l, lid0, t14, &mut (*x0), x1b, x1i, x8, &mut (*x6));
				let t15 = cne_r(x9, t1);
				let t16 = t14 & t15;
				{
					res = bsl_r(t16, x9, res);
					live = live & !t16;
				}
				t14 = t14 & live;
				if any(&t14) {
					let t17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t14 = t14 & t17;
				}
				if !any(&t14) { break; }
			}
		}
		let t18 = t0 & live;
		let t19 = i9c7fe64791786153(l, lid0, t18, &mut (*x0), x5, x8);
		x8 = bsl_r(t18, t19, x8);
		t0 = t0 & live;
	}
	if any(&live) {
		let t20 = splat(4294967295u32);
		res = bsl_r(live, t20, res);
		live = live & !live;
	}
	res
}

/// `enc_put`.
pub(super) unsafe fn i8ea6fdb270f5556f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32, arg5: *const u8) -> R<2> {
    let a0: u32 = (x3 as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(4usize) as *const u32).read_unaligned();
    let a2: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a3: u32 = (x3.wrapping_add(8usize) as *const u32).read_unaligned();
    let a4: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a5: i64 = (x3.wrapping_add(24usize) as *const i64).read_unaligned();
    let a6: i64 = (x3.wrapping_add(32usize) as *const i64).read_unaligned();
    let a7: i64 = (x3.wrapping_add(40usize) as *const i64).read_unaligned();
    let a8: u64 = (x3.wrapping_add(48usize) as *const u64).read_unaligned();
    let a9: u64 = (x3.wrapping_add(56usize) as *const u64).read_unaligned();
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	(x0.wrapping_add((x2.wrapping_add(0u32) as u64) as usize) as *mut u32).write_unaligned(a0);
	(x0.wrapping_add((x2.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(a1);
	(x0.wrapping_add((x2.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(a2);
	(x0.wrapping_add((x2.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(a3);
	(x0.wrapping_add((x2.wrapping_add(16u32) as u64) as usize) as *mut u32).write_unaligned(a4);
	(x0.wrapping_add((x2.wrapping_add(16u32).wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
	(x0.wrapping_add((x2.wrapping_add(24u32) as u64) as usize) as *mut i64).write_unaligned(a5);
	(x0.wrapping_add((x2.wrapping_add(32u32) as u64) as usize) as *mut i64).write_unaligned(a6);
	(x0.wrapping_add((x2.wrapping_add(40u32) as u64) as usize) as *mut i64).write_unaligned(a7);
	i44cba45c1a449cc7(l, lid0, live, x0, x2.wrapping_add(48u32), 0u32, 0u32, 8u32);
	i44cba45c1a449cc7(l, lid0, live, x0, x2.wrapping_add(56u32), 0u32, 0u32, 8u32);
	if ((a0) == (0u32)) {
		res = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	x9 = a8 as u32;
	x10 = a9 as u32;
	x11 = i8eac44cf4742a1ab(l, lid0, live, arg5, 1u32, 8u32.wrapping_mul(x9.wrapping_add(x10)), 8u32);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x11, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = bits(&live);
		if t4.count_ones() <= 2 {
			let t5 = words2(x11);
			let mut t6 = t4;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, x2.wrapping_add(48u32), t5[j], x9, 8u32);
			}
		} else {
			let t7 = splat(x2.wrapping_add(48u32));
			let t8 = splat(x9);
			i56bee6919b727b41(l, lid0, live, x0, t7, x11, t8, 8u32);
		}
		let t9 = bits(&live);
		if t9.count_ones() <= 2 {
			let mut t10 = t9;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				i4e0b5e16c8068612(l, lid0, splat(u32::MAX), x1, x2, x9, 0u32, x4, x5, x6, x7);
			}
		} else {
			i4e0b5e16c8068612(l, lid0, live, x1, x2, x9, 0u32, x4, x5, x6, x7);
		}
		if ((x10) == (0u32)) {
			let t11 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t11, res);
			live = live & !live;
		}
		if any(&live) {
			let t12 = splat(8u32.wrapping_mul(x9));
			let t13 = x11 + t12;
			let t14 = bits(&live);
			if t14.count_ones() <= 2 {
				let t15 = words2(t13);
				let mut t16 = t14;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, x2.wrapping_add(56u32), t15[j], x10, 8u32);
				}
			} else {
				let t17 = splat(x2.wrapping_add(56u32));
				let t18 = splat(x10);
				i56bee6919b727b41(l, lid0, live, x0, t17, t13, t18, 8u32);
			}
			let t19 = bits(&live);
			if t19.count_ones() <= 2 {
				let mut t20 = t19;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					i4e0b5e16c8068612(l, lid0, splat(u32::MAX), x1, x2, x10, 1u32, x4, x5, x6, x7);
				}
			} else {
				i4e0b5e16c8068612(l, lid0, live, x1, x2, x10, 1u32, x4, x5, x6, x7);
			}
			let t21 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t21, res);
			live = live & !live;
		}
	}
	res
}

/// `claim`.
pub(super) unsafe fn i8eac44cf4742a1ab(l: &Launch, lid0: u32, k: R<2>, arg5: *const u8, x1: u32, x2: u32, x3: u32) -> R<2> {
	let mut x4: *const u8 = core::ptr::null();
	let [mut x5, mut x6, mut x7] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = arg5.wrapping_add((60u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize);
	x5 = splat((x4 as *const u32).read_unaligned());
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = splat(x3);
		let t3 = x5 + t2;
		let t4 = splat(1u32);
		let t5 = t3 - t4;
		let t6 = splat(!x3.wrapping_sub(1u32));
		x6 = t5 & t6;
		let t7: R<2> = lo(x6);
		let t8 = splat64(((x2 as u64) as usize as *const u8) as usize as u64) + cat_w(t7, Z2);
		let t9 = cat_w(lo(t8), hi(t8));
		let t10 = i232d6db3e563b71e(l, lid0, t0, arg5, x1, t9);
		let t11 = !t10;
		let t12 = t0 & t11;
		{
			let t13 = splat(4294967295u32);
			res = bsl_r(t12, t13, res);
			live = live & !t12;
		}
		let t14 = t0 & live;
		if any(&t14) {
			let t15 = splat(x2);
			let t16 = x6 + t15;
			let t17 = splat64(x4 as usize as u64);
			x7 = ife9d57c6dc79fc4e(l, lid0, t14, t17, x5, t16);
			let t18 = ceq_r(x7, x5);
			let t19 = t14 & t18;
			{
				res = bsl_r(t19, x6, res);
				live = live & !t19;
			}
			let t20 = t14 & live;
			if any(&t20) {
				x5 = x7;
			}
		}
		let t21 = t0 & live;
		t0 = t0 & live;
	}
	res
}

/// `layer_entries`.
pub(super) unsafe fn i8eb4362199b4fe16(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if a0 {
		t0 = 0u32;
	} else {
		t0 = (a1.wrapping_add(36usize) as *const u32).read_unaligned();
	}
	res = t0;
	return res;
}

/// `change_rows_change_items_inner`.
pub(super) unsafe fn i8ec929c5516278a0(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i3beb80533c0f0d14(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i3beb80533c0f0d14(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `enc_choice`.
#[inline]
pub(super) unsafe fn i8ed4cd35410265be(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [u8; 64] {
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	let t0 = i5818e9d9f297462b(l, lid0, live, x0, x1);
	let t1 = ib4940f469f105292(l, lid0, live, t0.as_ptr(), 4294967295u32);
	let t2 = i3e465b6921b1ab87(l, lid0, live, t1.as_ptr());
	res = (t2.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `phase_ixoffs`.
pub(super) unsafe fn i8ed4fdab4c5b9d61(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) {
    let a0: u32 = (x2.wrapping_add(228usize) as *const u32).read_unaligned();
    let a1: u32 = (x2.wrapping_add(220usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a3: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut live = splat(u32::MAX);
	x5 = x4.checked_div(a0.wrapping_add(1u32)).unwrap_or(0);
	x6 = x4.checked_rem(a0.wrapping_add(1u32)).unwrap_or(0);
	x7 = i7742afe5b101574c(l, lid0, splat(u32::MAX), x0, x2, x5);
	let t0 = i484e05a42db164fa(l, lid0, splat(u32::MAX), x0, x2, x5);
	if t0 {
		return;
	}
	x8 = 0u32;
	x9 = a1;
	loop {
		if !(x8 < x9) { break; }
		x10 = x8.wrapping_add(x9).checked_div(2u32).unwrap_or(0);
		x11 = (a2.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x5.wrapping_mul(a1).wrapping_add(x10))) as u64) as usize) as *const u32).read_unaligned();
		if (((((((a2.wrapping_add((((a3).wrapping_add((8u32).wrapping_mul(x11))) as u64) as usize) as *const u64).read_unaligned()) as u32)) & ((a0).wrapping_sub(1u32)))) < (x6)) {
			x8 = x10.wrapping_add(1u32);
		} else {
			x9 = x10;
		}
	}
	let t1 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x0, x7.wrapping_add(32u32), 4u32);
	(x0.wrapping_add((t1.wrapping_add(4u32.wrapping_mul(x6)) as u64) as usize) as *mut u32).write_unaligned(x8);
}

/// `wv_rhead`.
pub(super) unsafe fn i8f09894f348f5fe2(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 120);
	let t3 = iac98e9ce7091c25a(l, lid0, live, t2, x1, 4u32);
	let t4 = splat(4294967295u32);
	let t5 = cne_r(t3, t4);
	let t6 = live & t5;
	if any(&t6) {
		let t7 = ix_on(t6, t0);
		let t8 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t7, 120);
		let t9: R<2>;
		let t10 = bits(&t6);
		if t10.count_ones() <= 2 {
			let t11 = words4(t8);
			let t12 = words2(x1);
			let mut t13 = [0u32; 8];
			let mut t14 = t10;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j], 2u32);
				t13[j] = t15;
			}
			t9 = regs2(t13);
		} else {
			t9 = iac98e9ce7091c25a(l, lid0, t6, t8, x1, 2u32);
		}
		res = bsl_r(t6, t9, res);
		live = live & !t6;
	}
	if any(&live) {
		let t16: R<2>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let mut t18 = [0u32; 8];
			let mut t19 = t17;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
				let t21 = ie1b68fc475318d13(l, lid0, splat(u32::MAX), t20);
				t18[j] = if t21 { u32::MAX } else { 0 };
			}
			t16 = regs2(t18);
		} else {
			t16 = id69bfeaa6e3fcff4(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
		}
		let t22 = !t16;
		let t23 = live & t22;
		if any(&t23) {
			let t24 = ix_on(t23, t0);
			let t25 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t24, 120);
			let t26: R<2>;
			let t27 = bits(&t23);
			if t27.count_ones() <= 2 {
				let t28 = words4(t25);
				let t29 = words2(x1);
				let mut t30 = [0u32; 8];
				let mut t31 = t27;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], 3u32);
					t30[j] = t32;
				}
				t26 = regs2(t30);
			} else {
				t26 = iac98e9ce7091c25a(l, lid0, t23, t25, x1, 3u32);
			}
			res = bsl_r(t23, t26, res);
			live = live & !t23;
		}
		if any(&live) {
			let t33 = ix_on(live, t0);
			let t34 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t33, 120);
			let t35: R<2>;
			let t36 = bits(&live);
			if t36.count_ones() <= 2 {
				let t37 = words4(t34);
				let t38 = words2(x1);
				let t39 = words2(x2);
				let t40 = words2(x3);
				let mut t41 = [0u32; 8];
				let mut t42 = t36;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = id36ce466eb85d1b0(l, lid0, splat(u32::MAX), ((t37[8 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8, t38[j], t39[j], t40[j] as i32);
					t41[j] = t43;
				}
				t35 = regs2(t41);
			} else {
				t35 = ibb919bbb73ddef64(l, lid0, live, t34, x1, x2, x3);
			}
			res = bsl_r(live, t35, res);
			live = live & !live;
		}
	}
	res
}

